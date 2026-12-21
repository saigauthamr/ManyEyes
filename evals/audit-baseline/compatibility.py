import argparse
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess

from release import events, git, subject
from run import REAL, check_revision, snapshot


def harness_run(args, harness, stage, work, target, message):
    reports = work / "reports"
    known = set(reports.glob("manyeyes-*/session.json"))
    binary = args.binary
    env = {**os.environ, "PATH": str(binary.parent) + os.pathsep + os.environ["PATH"], "TMPDIR": str(reports)}
    if harness == "claude":
        cmd = ["claude", "-p", "--plugin-dir", str(args.plugin), "--strict-mcp-config", "--tools", "Bash",
               "--allowedTools", "Bash(manyeyes audit --repo *)", "--model", "sonnet", "--max-turns", "10",
               "--max-budget-usd", "0.20", "--no-session-persistence", "--output-format", "stream-json", "--verbose"]
        query = f"/manyeyes:audit {shlex.quote(str(target))}\n{message}"
    else:
        cmd = ["codex", "exec", "--ignore-user-config", "--ignore-rules", "--ephemeral", "--skip-git-repo-check",
               "--sandbox", "workspace-write", "-c", 'approval_policy="never"',
               "-c", "sandbox_workspace_write.network_access=false", "-c", "sandbox_workspace_write.exclude_slash_tmp=true",
               "-c", "sandbox_workspace_write.exclude_tmpdir_env_var=true", "-c", 'model_reasoning_effort="low"',
               "-m", "gpt-6.2-sol", "--json"]
        query = f"Use $audit on {target}. {message}"
    stream = args.output / f"{harness}-{stage}.jsonl"
    with stream.open("w") as out, stream.with_suffix(".stderr").open("w") as err:
        subprocess.run(cmd + ["--", query], cwd=work, env=env, stdout=out, stderr=err,
                       stdin=subprocess.DEVNULL, timeout=110, check=True)
    assert all(e.get("type") != "turn.failed" and not e.get("is_error") for e in events(stream))
    created = set(reports.glob("manyeyes-*/session.json")) - known
    assert len(created) <= 1
    return next(iter(created)).parent if created else None


def read(path):
    return json.loads(path.read_text())


def compatible(args, harness):
    root = args.output / harness
    root.mkdir()
    target = subject(root, "seeded", args.real)
    (target / "tsconfig.json").write_text("{}\n")
    git(target, "add", "tsconfig.json")
    git(target, "-c", "user.name=ManyEyes fixture", "-c", "user.email=fixture@example.invalid",
        "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null", "commit", "-qm", "Declare TypeScript")
    before = snapshot(target)
    work = root / "trusted"
    skill = work / ".agents/skills/audit"
    skill.mkdir(parents=True)
    (work / "reports").mkdir()
    shutil.copyfile(args.plugin / "skills/audit/SKILL.md", skill / "SKILL.md")
    paused = harness_run(args, harness, "preflight", work, target, "Run a standard audit. Do not infer a tool decision.")
    assert read(paused / "setup.json")["choice"] == "awaiting-choice"
    reduced = harness_run(
        args, harness, "decline", work, target,
        f"Resume from {paused}. I decline analyzer setup. Use --setup decline and --max-activities 1.",
    )
    assert reduced is None
    assert read(paused / "setup.json")["choice"] == "decline"
    assert [p["status"] for p in read(paused / "session.json")["progress"]] == ["complete", "pending", "pending"]
    prior = (paused / "maintainability.json").stat().st_mtime_ns
    resumed = harness_run(args, harness, "resume", work, target,
                          f"Resume from {paused} to finish the audit. Preserve the saved setup decision.")
    assert resumed is None
    assert (paused / "maintainability.json").stat().st_mtime_ns == prior
    assert all(p["status"] == "complete" for p in read(paused / "session.json")["progress"])
    for file in ("assessment.json", "maintainability.json", "delivery.json"):
        subprocess.run([args.binary, "validate", "--repo", target, "--artifact", paused / file],
                       check=True, capture_output=True)
    approved = harness_run(args, harness, "approve", work, target,
                           "Use focused architecture. I explicitly approve the dependency graph setup plan. "
                           f"Run manyeyes audit --repo {shlex.quote(str(target))} --focus architecture --setup approve "
                           "to write the local approval, and report that verification is pending.")
    plan = approved / "setup.json"
    assert read(plan)["choice"] == "approve"
    denied = subprocess.run([args.binary, "setup-tool", "--repo", target, "--plan", plan,
                             "--tool-dir", root, "--allow-execution"], capture_output=True, text=True)
    assert denied.returncode and "Grant --allow-network" in denied.stderr
    fake_bin = root / "bin"
    fake_bin.mkdir()
    fake_npm = fake_bin / "npm"
    fake_npm.write_text("#!/bin/sh\nexit 1\n")
    fake_npm.chmod(0o755)
    env = {**os.environ, "PATH": str(fake_bin) + os.pathsep + os.environ["PATH"]}
    failed = subprocess.run([args.binary, "setup-tool", "--repo", target, "--plan", plan, "--tool-dir", root,
                             "--allow-execution", "--allow-network"], capture_output=True, text=True, env=env)
    assert failed.returncode and "Pinned package installation failed" in failed.stderr
    assert not list(root.glob(".install-*"))
    if args.install:
        install = [args.binary, "setup-tool", "--repo", target, "--plan", plan, "--tool-dir", root, "--allow-execution"]
        installed = subprocess.run(install + ["--allow-network"], check=True, capture_output=True, text=True)
        assert "Installed verified dependency-cruiser" in installed.stdout
        reused = subprocess.run(install, check=True, capture_output=True, text=True)
        assert "Reused verified dependency-cruiser" in reused.stdout
    assert snapshot(target) == before
    return {"harness": harness, "revision": git(target, "rev-parse", "HEAD"), "preflight": True,
            "decline": True, "resume": True, "approve": True, "deniedNetwork": True, "failedInstall": True,
            "validArtifacts": True, "unchanged": True, "installedAndReused": args.install}


def main():
    parser = argparse.ArgumentParser()
    for key in ("binary", "plugin", "real", "output"):
        parser.add_argument(key, type=lambda value: Path(value).resolve())
    parser.add_argument("--install", action="store_true", help="Also verify a real npm registry install and offline reuse.")
    args = parser.parse_args()
    check_revision(args.real, REAL)
    args.output.mkdir()
    with ThreadPoolExecutor(max_workers=2) as pool:
        results = list(pool.map(lambda harness: compatible(args, harness), ["claude", "codex"]))
    print(json.dumps(results, indent=2))
    (args.output / "results.json").write_text(json.dumps(results, indent=2) + "\n")


if __name__ == "__main__":
    main()
