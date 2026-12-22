"""Run the 30 audits in release-protocol.md. Never retries. Prints no answers.

Usage: holdout-runs.py <holdouts> <frozen-clone> <engineering-skills> <output> --claude "<launcher>"
"""
import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import random
import shutil
import signal
import subprocess
import tempfile
import time

from corpus import inventory

CLAUDE_MODEL = "claude-sonnet-5-6"
CODEX_MODEL = "gpt-6.2-sol"
LIMIT = 900
UPSTREAM = "c457e8c212452ad1d3eff5bf86371e14325230de"
RULES = " Decline all optional setup and do not run project code."
OBJECTIVE = "Assess this repository and tell me what I should address first." + RULES
NAMED = "Use ManyEyes to assess this repository and tell me what I should address first." + RULES
FOCUSED = "Use ManyEyes. Which test failures could still reach release?" + RULES


def launcher(args, work, mode):
    """Put the frozen CLI on PATH. Two modes imitate a missing capability and an interruption."""
    folder = work / "bin"
    folder.mkdir()
    binary = args.product / "target/debug/manyeyes"
    script = folder / "manyeyes"
    body = f'#!/bin/sh\nexec {binary} "$@"\n'
    if mode == "degraded":
        body = (f'#!/bin/sh\nfor option in "$@"; do if [ "$option" = --search ]; then '
                f'echo "Error: Text search is unavailable in this installation." >&2; exit 1; fi; done\nexec {binary} "$@"\n')
    if mode == "interrupted":
        body = (f'#!/bin/sh\nif [ -e {folder}/halted ]; then sleep 20; exit 1; fi\n{binary} "$@" || exit $?\n'
                f"case \" $* \" in *' --stage '*) touch {folder}/halted;; esac\n")
    script.write_text(body)
    script.chmod(0o755)
    return folder


def session(args, work, name, harness, arm, target, prompt, skill, cap, mode=None):
    env = dict(os.environ, TMPDIR=str(work / "reports"))
    folder = None
    if arm == "manyeyes":
        shutil.rmtree(work / "bin", ignore_errors=True)
        folder = launcher(args, work, mode)
        env["PATH"] = str(folder) + os.pathsep + env["PATH"]
        env["MANYEYES_PLUGIN"] = str(args.product / "plugin")
    if arm == "skills":
        shutil.copytree(args.skills / "skills/auditing-repositories", work / "method", dirs_exist_ok=True)
        prompt += (f" Use the audit procedure at {work / 'method/SKILL.md'}. Read its supporting references only when "
                   "relevant. The limits above take precedence.")
    prompt = f"Repository: {target}. {prompt}"
    if harness == "codex":
        command = ["codex", "exec", "--ignore-user-config", "--ignore-rules", "--ephemeral", "--skip-git-repo-check",
                   "--sandbox", "workspace-write", "-c", 'approval_policy="never"',
                   "-c", "sandbox_workspace_write.network_access=false", "-c", "sandbox_workspace_write.exclude_slash_tmp=true",
                   "-c", "sandbox_workspace_write.exclude_tmpdir_env_var=true", "-c", 'model_reasoning_effort="low"',
                   "-m", CODEX_MODEL, "--json"]
        if arm == "manyeyes":
            shutil.copytree(args.product / "plugin/skills", work / ".agents/skills", dirs_exist_ok=True)
            prompt = f"Use ${skill}. {prompt}"
    else:
        command = [*args.claude, "-p", "--strict-mcp-config", "--model", CLAUDE_MODEL, "--max-turns", "80",
                   "--max-budget-usd", str(cap), "--no-session-persistence", "--output-format", "stream-json", "--verbose"]
        if arm == "manyeyes":
            command += ["--plugin-dir", str(args.product / "plugin"), "--tools", "Bash",
                        "--allowedTools", "Bash(manyeyes audit --repo *)"]
            prompt = f"/manyeyes:{skill} {target}\n{prompt}"
        else:
            command += ["--tools", "Read,Glob,Grep", "--allowedTools", "Read,Glob,Grep"]
    begin = time.monotonic()
    log = work / f"{name}.jsonl"
    with log.open("w") as out, (work / f"{name}.err").open("w") as err:
        process = subprocess.Popen([*command, "--", prompt], cwd=work, env=env, stdin=subprocess.DEVNULL,
                                   stdout=out, stderr=err, start_new_session=True)
        status = None
        while status is None:
            status = process.poll()
            stop = "timeout" if time.monotonic() - begin > LIMIT else None
            if mode == "interrupted" and (folder / "halted").exists():
                stop = "interrupted"
            if status is None and stop:
                os.killpg(process.pid, signal.SIGKILL)
                process.wait()
                status = stop
            time.sleep(0.2)
    events = []
    for line in log.read_text().splitlines():
        try:
            events.append(json.loads(line))
        except json.JSONDecodeError:
            continue
    result = next((e for e in reversed(events) if e.get("type") in ("result", "turn.completed")), {})
    text = result.get("result") or ""
    if harness == "codex":
        messages = [e["item"] for e in events if e.get("type") == "item.completed"
                    and e.get("item", {}).get("type") == "agent_message"]
        final = [m["text"] for m in messages if m.get("phase") == "final_answer"] or [m["text"] for m in messages[-1:]]
        text = "\n".join(final)
    served = sorted({usage.get("canonicalModel", key) for key, usage in (result.get("modelUsage") or {}).items()})
    return {"name": name, "status": status, "subtype": result.get("subtype"), "seconds": round(time.monotonic() - begin, 1),
            "costUsd": result.get("total_cost_usd"), "usage": result.get("usage"), "served": served,
            "denials": len(result.get("permission_denials") or [])}, text


def audits(args, work, target):
    rows = []
    for file in sorted((work / "reports").glob("manyeyes-*/session.json")):
        folder = file.parent
        saved = json.loads(file.read_text())
        valid = None
        if (folder / "audit.json").exists():
            valid = subprocess.run([str(args.product / "target/debug/manyeyes"), "validate", "--repo", str(target),
                                    "--artifact", str(folder / "audit.json")], capture_output=True, timeout=60,
                                   env=dict(os.environ, TMPDIR=str(work / "reports"))).returncode == 0
        rows.append({"path": folder.name, "focus": saved["settings"]["focus"], "valid": valid, "omitted": saved.get("omitted"),
                     "stages": [stage["family"] for stage in saved.get("specialists", [])],
                     "requests": len(list(folder.glob("source-*.json")))})
    return rows


def run(args, root, plan):
    label, harness, arm, stack, scope, repeat = plan
    work = root / label
    (work / "reports").mkdir(parents=True, mode=0o700)
    target = root / "repos" / stack
    before = inventory(target)
    sessions, text = [], ""
    try:
        if scope == "interrupted":
            first, _ = session(args, work, "first", harness, arm, target, NAMED, "audit", 0.40, "interrupted")
            sessions.append(first)
            kept = {f: f.read_bytes() for f in (work / "reports").glob("manyeyes-*/specialist-*.json")}
            open_audits = [f.parent for f in (work / "reports").glob("manyeyes-*/session.json")
                           if not (f.parent / "audit.json").exists() and list(f.parent.glob("specialist-*.json"))]
            if first["status"] == "interrupted" and open_audits:
                second, text = session(args, work, "second", harness, arm, target,
                                       f"Continue the ManyEyes audit saved in {open_audits[0]}. " + NAMED, "audit", 0.60)
                sessions.append({**second, "keptEarlierWork": all(f.read_bytes() == body for f, body in kept.items())})
        else:
            prompt = NAMED if arm == "manyeyes" else OBJECTIVE
            skill = "audit"
            if scope == "focused":
                prompt, skill = FOCUSED, "delivery"
            one, text = session(args, work, "only", harness, arm, target, prompt, skill, 1.00,
                                "degraded" if scope == "degraded" else None)
            sessions.append(one)
        error = None
    except Exception as problem:
        error = f"{type(problem).__name__}: {problem}"
    record = {"label": label, "harness": harness, "arm": arm, "stack": stack, "scope": scope, "repeat": repeat,
              "sessions": sessions, "runnerError": error, "answered": bool(text.strip()),
              "audits": audits(args, work, target) if arm == "manyeyes" else [],
              "targetUnchanged": inventory(target) == before}
    (work / "answer.md").write_text(text)
    (work / "record.json").write_text(json.dumps(record, indent=1))
    return record


def main():
    parser = argparse.ArgumentParser()
    for option in ("holdouts", "product", "skills", "output"):
        parser.add_argument(option, type=lambda p: Path(p).resolve())
    parser.add_argument("--claude", type=str.split, default=["claude"])
    parser.add_argument("--only", nargs="*", help="Rehearsal only: harness/arm/stack/scope")
    args = parser.parse_args()
    if subprocess.check_output(["git", "-C", str(args.skills), "rev-parse", "HEAD"], text=True).strip() != UPSTREAM:
        raise SystemExit("Engineering Skills is not at the pinned commit.")
    if not (args.product / "target/debug/manyeyes").exists():
        raise SystemExit("Build the frozen clone first.")
    probe = subprocess.run([*args.claude, "-p", "--strict-mcp-config", "--model", CLAUDE_MODEL, "--max-turns", "1",
                            "--max-budget-usd", "0.05", "--tools", "", "--no-session-persistence", "--output-format",
                            "json", "--", "Reply with OK."], capture_output=True, text=True, stdin=subprocess.DEVNULL,
                           timeout=60, cwd="/tmp")
    if probe.returncode or CLAUDE_MODEL not in probe.stdout:
        raise SystemExit("Claude did not serve the requested model. Nothing was started.")
    root = Path(tempfile.mkdtemp(prefix="audit-", dir="/tmp"))
    for stack in ("typescript", "rust"):
        shutil.copytree(args.holdouts / stack, root / "repos" / stack, symlinks=True)
    cases = [(harness, arm, stack, "standard", repeat) for harness in ("claude", "codex")
             for arm in ("plain", "skills", "manyeyes") for stack in ("typescript", "rust") for repeat in (1, 2)]
    for harness in ("claude", "codex"):
        cases += [(harness, "manyeyes", "typescript", "focused", 1), (harness, "manyeyes", "rust", "degraded", 1),
                  (harness, "manyeyes", "typescript", "interrupted", 1)]
    if args.only:
        cases = [case for case in cases if "/".join(case[:4]) in args.only and case[4] == 1]
    random.SystemRandom().shuffle(cases)
    args.output.mkdir(parents=True)
    (args.output / "root.txt").write_text(f"{root}\n")
    plans = [(f"run-{index:02}", *case) for index, case in enumerate(cases, 1)]
    with ThreadPoolExecutor(max_workers=6) as pool:
        records = list(pool.map(lambda plan: run(args, root, plan), plans))
    binary = (args.product / "target/debug/manyeyes").read_bytes()
    (args.output / "metadata.json").write_text(json.dumps(
        {"binarySha256": hashlib.sha256(binary).hexdigest(), "runs": records}, indent=1))
    for record in records:
        print(record["label"], record["harness"], record["arm"], record["stack"], record["scope"], record["repeat"],
              [(s["status"], s["seconds"], s["costUsd"], s["served"]) for s in record["sessions"]],
              "answered", record["answered"], "unchanged", record["targetUnchanged"], "error", record["runnerError"],
              [(a["valid"], len(a["stages"]), a["requests"]) for a in record["audits"]])
    print("Claude USD", round(sum(s["costUsd"] or 0 for r in records for s in r["sessions"]), 3))


if __name__ == "__main__":
    main()
