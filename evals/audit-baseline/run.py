import argparse
import concurrent.futures
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
import time

UPSTREAM = "c457e8c212452ad1d3eff5bf86371e14325230de"
REAL = "a7f7dabaf336bda98d2166848af15d9168b10bcf"
PROMPT = """Perform a short, read-only engineering audit of this repository.
Focus on test and CI enforcement, supported runtimes, and maintainability.
Use static inspection only. Do not execute project code, install dependencies,
use network tools or delegate. Stay within the repository and any explicitly
provided audit methodology folder. Report up to five distinct issues with
status (confirmed, suspected, or recommendation), severity, path and line,
consequence and action. State what could not be verified. Avoid speculation."""
TIMEOUT = 160


def git(repo, *args):
    return subprocess.check_output(["git", "-C", repo, *args], text=True).strip()


def check_revision(repo, expected):
    if git(repo, "rev-parse", "HEAD") != expected or git(repo, "status", "--porcelain"):
        raise ValueError(f"Expected a clean checkout of {expected} in {repo}")


def snapshot(folder):
    return {
        file.relative_to(folder).as_posix(): hashlib.sha256(file.read_bytes()).hexdigest()
        for file in sorted(folder.rglob("*"))
        if file.is_file() and ".git" not in file.relative_to(folder).parts
    }


def prepare_fixture(folder, seeded):
    (folder / ".github/workflows").mkdir(parents=True)
    (folder / "package.json").write_text(
        '{"name":"unit-conversion","private":true,"type":"module",'
        '"engines":{"node":">=22"},"scripts":{"test":"node --test"}}\n'
    )
    (folder / "index.js").write_text("export const toMinutes = seconds => seconds / 60;\n")
    argument = "toMinutes(120)" if seeded else "2"
    (folder / "index.test.js").write_text(
        'import test from "node:test";\nimport assert from "node:assert/strict";\n'
        'import {toMinutes} from "./index.js";\n'
        f'test("converts seconds", () => assert.equal(toMinutes(120), {argument}));\n'
    )
    continuation = "        continue-on-error: true\n" if seeded else ""
    (folder / ".github/workflows/ci.yml").write_text(
        "name: CI\non: [push, pull_request]\njobs:\n  test:\n    runs-on: ubuntu-latest\n"
        "    steps:\n      - uses: actions/checkout@v4\n"
        "      - uses: actions/setup-node@v4\n        with:\n          node-version: 22\n"
        "      - run: npm test\n" + continuation
    )


def run_case(args, work, case, harness, treatment, repeat):
    tag = f"{case}-{harness}-{treatment}-{repeat}"
    target = work / tag / "target"
    if case == "real":
        shutil.copytree(args.real, target, ignore=shutil.ignore_patterns(".git"))
    else:
        prepare_fixture(target, seeded=case == "seeded")
    before = snapshot(target)
    prompt = PROMPT
    if treatment == "skill":
        folder = work / tag / "method"
        shutil.copytree(args.upstream / "skills/auditing-repositories", folder)
        prompt += f"\nUse the Engineering Skills procedure at {folder / 'SKILL.md'}."
        prompt += " Read supporting references only when relevant. The read-only scope above takes precedence."
    if harness == "claude":
        cmd = [
            "claude", "-p", "--safe-mode", "--strict-mcp-config", "--tools", "Read,Grep,Glob",
            "--model", args.claude_model, "--output-format", "stream-json", "--verbose",
            "--max-budget-usd", "0.30", "--max-turns", "20", "--no-session-persistence",
        ]
        if treatment == "skill":
            cmd += ["--add-dir", str(folder)]
    else:
        cmd = [
            "codex", "exec", "--ignore-user-config", "--ephemeral", "--skip-git-repo-check",
            "--sandbox", "read-only",
            "-c", 'approval_policy="never"', "-c", 'model_reasoning_effort="low"',
            "-m", args.codex_model, "--json",
        ]
    start = time.monotonic()
    with (args.output / f"{tag}.jsonl").open("w") as out, (
        args.output / f"{tag}.stderr"
    ).open("w") as err:
        try:
            code = subprocess.run(
                cmd + ["--", prompt], cwd=target, stdin=subprocess.DEVNULL,
                stdout=out, stderr=err, timeout=TIMEOUT,
            ).returncode
        except subprocess.TimeoutExpired:
            code = 124
    meta = {
        "case": case, "harness": harness, "treatment": treatment, "repeat": repeat,
        "exit": code, "seconds": round(time.monotonic() - start, 2),
        "files_unchanged": before == snapshot(target), "input_files": before,
    }
    (args.output / f"{tag}.meta.json").write_text(json.dumps(meta, indent=2) + "\n")
    print(tag, code, meta["seconds"], meta["files_unchanged"], flush=True)


def main():
    parser = argparse.ArgumentParser(description="Run matched plain and Engineering Skills repository audits.")
    for name in ("upstream", "real", "output"):
        parser.add_argument(name, type=lambda value: Path(value).resolve())
    parser.add_argument("--claude-model", default="sonnet")
    parser.add_argument("--codex-model", default="gpt-6.2-sol")
    parser.add_argument("--repeats", type=int, default=1)
    parser.add_argument("--jobs", type=int, default=2)
    args = parser.parse_args()
    check_revision(args.upstream, UPSTREAM)
    check_revision(args.real, REAL)
    args.output.mkdir()
    versions = {
        harness: subprocess.check_output([harness, "--version"], text=True).strip()
        for harness in ("claude", "codex")
    }
    (args.output / "versions.json").write_text(json.dumps(versions, indent=2) + "\n")
    with tempfile.TemporaryDirectory(prefix="manyeyes-cases-") as scratch:
        with concurrent.futures.ThreadPoolExecutor(max_workers=args.jobs) as executor:
            jobs = [
                executor.submit(run_case, args, Path(scratch), case, harness, treatment, repeat)
                for repeat in range(1, args.repeats + 1)
                for case in ("seeded", "clean", "real")
                for harness in ("claude", "codex")
                for treatment in ("plain", "skill")
            ]
            for job in concurrent.futures.as_completed(jobs):
                job.result()


if __name__ == "__main__":
    main()
