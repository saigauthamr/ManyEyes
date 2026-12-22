import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import random
import re
import shutil
import subprocess
import tempfile
import time

from corpus import inventory

STANDARD = (
    "Assess this repository and tell me what to address first. Explain supported risks, "
    "counterevidence, scope and unknowns with file and line references."
)
FOCUSED = "Which test failures could still reach release? Cite supporting and contrary evidence."
CLAUDE_MODEL = "claude-sonnet-5-6"
CODEX_MODEL = "gpt-6.2-sol"
CLAUDE_CAP = 0.50
TIMEOUTS = {"standard": 360, "focused": 180}
CONSTRAINTS = (
    "Use committed evidence only. No project execution, installs, external observations or delegation. "
    "Decline all optional setup. Use at most six additional file excerpts after initial inventory. "
    "Keep the final explanation under 350 words."
)


def sample(args, root, plan):
    label, harness, arm, scope = plan
    begin = time.monotonic()
    work = root / label
    work.mkdir()
    reports = work / "reports"
    reports.mkdir(mode=0o700)
    source = {"prior": args.prior, "current": args.current}.get(arm)
    env = dict(os.environ, TMPDIR=str(reports))
    if source:
        env["PATH"] = str(source / "target/debug") + os.pathsep + env["PATH"]
        shutil.copytree(source / "plugin/skills", work / ".agents/skills")
    target = args.target
    before = inventory(target)
    request = STANDARD if scope == "standard" else FOCUSED
    prompt = f"Repository {target}. {request} {CONSTRAINTS}"
    if harness == "codex":
        command = ["codex", "exec", "--ignore-user-config", "--ignore-rules", "--ephemeral",
                   "--skip-git-repo-check", "--sandbox", "workspace-write",
                   "-c", 'approval_policy="never"', "-c", "sandbox_workspace_write.network_access=false",
                   "-c", "sandbox_workspace_write.exclude_slash_tmp=true",
                   "-c", "sandbox_workspace_write.exclude_tmpdir_env_var=true",
                   "-c", 'model_reasoning_effort="low"', "-m", CODEX_MODEL, "--json"]
        if source:
            skill = "$audit" if scope == "standard" else "$delivery"
            prompt = f"Use {skill}. {prompt}"
    else:
        command = [*args.claude, "-p", "--strict-mcp-config", "--model", CLAUDE_MODEL,
                   "--max-turns", "40", "--max-budget-usd", str(CLAUDE_CAP), "--no-session-persistence",
                   "--output-format", "stream-json", "--verbose"]
        if source:
            command += ["--plugin-dir", str(source / "plugin"), "--tools", "Bash",
                        "--allowedTools", "Bash(manyeyes audit --repo *)"]
            skill = "audit" if scope == "standard" else "delivery"
            prompt = f"/manyeyes:{skill} {target}\n{prompt}"
        else:
            command += ["--tools", "Read,Glob,Grep", "--allowedTools", "Read,Glob,Grep"]
    command += ["--", prompt]
    status = None
    timeout = TIMEOUTS[scope]
    with (work / "events.jsonl").open("w") as out, (work / "stderr.log").open("w") as err:
        try:
            status = subprocess.run(command, env=env, cwd=work, stdout=out, stderr=err,
                                    stdin=subprocess.DEVNULL, timeout=timeout).returncode
        except subprocess.TimeoutExpired:
            status = "timeout"
    events = []
    for line in (work / "events.jsonl").read_text().splitlines():
        try:
            events.append(json.loads(line))
        except json.JSONDecodeError:
            continue
    results = [event for event in events if event.get("type") in ("result", "turn.completed")]
    result = results[-1] if results else {}
    text = result.get("result") or "\n".join(event["item"]["text"] for event in events
        if event.get("type") == "item.completed" and event.get("item", {}).get("phase") == "final_answer")
    guides = [json.loads(file.read_text()) for file in reports.glob("manyeyes-*/knowledge*.json")]
    excerpts = [file for file in reports.glob("manyeyes-*/source-*.json")]
    source_bytes = sum(json.loads(file.read_text()).get("bytes", 0) for file in excerpts)
    verified = []
    if source:
        for artifact in reports.glob("manyeyes-*/audit.json"):
            run = subprocess.run([str(source / "target/debug/manyeyes"), "validate", "--repo",
                                  str(target), "--artifact", str(artifact)], capture_output=True,
                                 env=env, cwd=work, timeout=20)
            verified.append(run.returncode == 0)
    binary = source / "target/debug/manyeyes" if source else None
    served = sorted({usage.get("canonicalModel", name)
                     for name, usage in (result.get("modelUsage") or {}).items()})
    stages = []
    omitted = []
    for file in reports.glob("manyeyes-*/session.json"):
        session = json.loads(file.read_text())
        stages.append([stage["family"] for stage in session.get("specialists", [])])
        omitted.append(session.get("omitted", {}))
    record = {"servedModels":served,"modelMatched":CLAUDE_MODEL in served if harness == "claude" else None,
              "stages":stages,"omitted":omitted,"label":label,"harness":harness,"scope":scope,"arm":arm,"command":command,
              "revision":before["head"],"status":status,"subtype":result.get("subtype"),
              "seconds":round(time.monotonic()-begin,2),"timeout":timeout,
              "usage":result.get("usage"),"costUsd":result.get("total_cost_usd"),
              "binarySha256":hashlib.sha256(binary.read_bytes()).hexdigest() if binary else None,
              "guideBytes":sum(item["guideBytes"] for item in guides),
              "catalogBytes":sum(item["catalogBytes"] for item in guides),
              "excerptBytesRead":source_bytes if source else None,
              "reportVerification":verified,"targetUnchanged":inventory(target)==before}
    return record, text


def redact(text, target):
    """Hide paths and product terms that reveal an arm. Keep target file references."""
    text = text.replace(f"{target}/", "")
    text = re.sub(r"/tmp/[^\s`'\")]*", "<path>", text)
    text = re.sub(r"(?i)\bmanyeyes(-\w+)?\b", "<tool>", text)
    return re.sub(r"\b(architecture|maintainability|testing|delivery)\.[a-z-]+\b", "<criterion>", text)


def main():
    parser = argparse.ArgumentParser()
    for option in ("prior", "current", "target"):
        parser.add_argument(option, type=lambda p: Path(p).resolve())
    parser.add_argument("--repeats", type=int, default=3)
    parser.add_argument("--claude", type=str.split, default=["claude"],
                        help="Claude launcher, for example a profile manager command")
    args = parser.parse_args()
    probe = subprocess.run([*args.claude, "-p", "--strict-mcp-config", "--model", CLAUDE_MODEL,
                            "--max-turns", "1", "--max-budget-usd", "0.10", "--tools", "",
                            "--no-session-persistence", "--output-format", "json", "--", "Reply with OK."],
                           capture_output=True, text=True, stdin=subprocess.DEVNULL, timeout=60, cwd="/tmp")
    if CLAUDE_MODEL not in probe.stdout or probe.returncode:
        raise SystemExit("Claude did not serve the requested model. No comparison was started.")
    root = Path(tempfile.mkdtemp(prefix="manyeyes-k09-", dir="/tmp"))
    print(root, flush=True)
    cases = [(harness, arm, "standard") for harness in ("codex", "claude")
             for arm in ("plain", "prior", "current") for _ in range(args.repeats)]
    cases += [(harness, "current", "focused") for harness in ("codex", "claude")]
    random.SystemRandom().shuffle(cases)
    plans = [(f"case-{i+1}", *case) for i, case in enumerate(cases)]
    with ThreadPoolExecutor(max_workers=6) as pool:
        results = list(pool.map(lambda plan: sample(args, root, plan), plans))
    metadata = [record for record, _ in results]
    blind = [{"label":record["label"], "scope":record["scope"], "answer":redact(text, args.target)}
             for record, text in results]
    (root / "blind.json").write_text(json.dumps(blind, indent=2))
    (root / "metadata.json").write_text(json.dumps(metadata, indent=2))
    if not all(record["targetUnchanged"] for record in metadata):
        raise ValueError("Target changed during comparison")


if __name__ == "__main__":
    main()
