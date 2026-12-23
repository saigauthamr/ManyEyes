"""Run one scripted investigation on two builds and compare commands, refusals and bytes.

The script already knows what to ask, so this measures navigation, not judgment. No model runs.
Usage: discovery-replay.py <baseline binary> <new binary>
"""
import collections, hashlib, json, os, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

OLD, NEW = (str(Path(p).resolve()) for p in sys.argv[1:3])
NAMES = [("aaa", "zcall", "yvalve", "xguard"), ("mid", "aplan", "zpipe", "bkeep"), ("zlog", "crew", "bore", "mast")]
CASES = ("bypass", "contrary control", "clean")
FAMILIES = ("architecture", "maintainability", "testing", "delivery")


def project(root, names, case):
    filler, caller, valve, guard = names
    files = {"package.json": '{"scripts":{"test":"node --test"}}'}
    for n in range(400):
        s = n % 15
        files[f"{filler}/bay{n % 20:02}/log{n:03}.ts"] = (
            f"import {{ log{s} }} from '../bay{s:02}/log{s:03}';\n"
            + f"export const log{n} = (n: number) => n > {n} ? 'high' : 'low';\n" * 12)
    for folder in (caller, valve, guard):
        for n in range(12):
            files[f"{folder}/part{n:02}.ts"] = f"export const part{n} = {n};\n"
    clamp = case == "contrary control"
    files[f"{valve}/water.ts"] = (f"import {{ within }} from '../{guard}/limits';\n" if clamp else "") + \
        f"export const openFor = (minutes: number) => pump.run({'within(minutes)' if clamp else 'minutes'});\n"
    files[f"{guard}/limits.ts"] = "export const LONGEST = 20;\nexport const within = (m: number) => Math.min(m, LONGEST);\n"
    safe = case == "clean"
    files[f"{caller}/night.ts"] = f"import {{ openFor }} from '../{valve}/water';\n" + \
        (f"import {{ within }} from '../{guard}/limits';\n" if safe else "") + \
        f"export const night = (asked: number) => openFor({'within(asked)' if safe else 'asked'});\n"
    for name, body in files.items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(body)
    git = ["git", "-C", str(root), "-c", "user.name=F", "-c", "user.email=f@example.invalid", "-c", "commit.gpgsign=false"]
    for args in (["init", "-q"], ["add", "."], ["commit", "-qm", "x"]):
        subprocess.run([*git, *args], check=True)


def digest(root):
    out = hashlib.sha256()
    for path in sorted(p for p in root.rglob("*") if p.is_file()):
        out.update(str(path.relative_to(root)).encode() + path.read_bytes())
    return out.hexdigest()


def journey(binary, names, case):
    _, caller, valve, guard = names
    count = collections.Counter()
    with tempfile.TemporaryDirectory() as scratch:
        root, temp = Path(scratch, "target"), Path(scratch, "tmp")
        root.mkdir()
        temp.mkdir()
        project(root, names, case)
        before = digest(root)

        def run(step, *args):
            done = subprocess.run([binary, "audit", "--repo", str(root), *args], capture_output=True, text=True,
                                  env={**os.environ, "TMPDIR": str(temp)}, timeout=60)
            count["commands"] += 1
            count["refused"] += done.returncode != 0
            count[step] += len((done.stdout + done.stderr).encode())
            return done

        setup = run("setup bytes").stdout
        saved = setup.strip().split("Artifacts saved to ")[-1]
        control, night, water = f"{guard}/limits.ts", f"{caller}/night.ts", f"{valve}/water.ts"
        unseen = not any(x in setup for x in (control, night, water, "openFor"))
        # Source lines setup printed before any question was asked.
        count["setup source lines"] = sum(line.split("|")[0].isdigit() for line in setup.splitlines() if "|" in line)
        shown = ""

        def ask(*parts):
            nonlocal shown
            done = run("request bytes", "--resume", saved, *(x for part in parts for x in part))
            if done.returncode:
                for part in parts:
                    done = run("request bytes", "--resume", saved, *part)
                    assert done.returncode == 0, done.stderr
                    shown += done.stdout
            shown += done.stdout if not shown.endswith(done.stdout) else ""

        run("guide bytes", "--resume", saved, "--guide", "maintainability")
        ask(("--search", "openFor"), ("--related", water))
        ask(("--excerpt", night), ("--excerpt", water), ("--search", "LONGEST"), ("--files", guard))
        reached = all(text in shown for text in ("export const night", "export const openFor", "export const LONGEST = 20;"))
        quote = (root / night).read_text().splitlines()
        claim = [] if case == "clean" else [{
            "id": "night", "criterion": "maintainability.domain-divergence", "title": "Night watering skips the limit",
            "status": "confirmed" if case == "bypass" else "withdrawn", "severity": "medium", "confidence": "high",
            "effort": "low", "action": "Use the shared limit.", "consequence": "A long request could run past the limit.",
            "challenge": "Searched the whole repository for the limit.",
            "evidence": [{"path": night, "line": len(quote), "quote": quote[-1]}]}]
        final = [("--record", json.dumps(claim), "--stage", "maintainability"),
                 ("--record", "[]", *(x for f in FAMILIES if f != "maintainability" for x in ("--omit", f"{f}=inapplicable")))]
        for args in final:
            done = run("record bytes", "--resume", saved, *args)
            assert done.returncode == 0, done.stderr
        check = subprocess.run([binary, "validate", "--repo", str(root), "--artifact", f"{saved}/audit.json"], capture_output=True)
        count["paid requests"] = len(list(Path(saved).glob("source-*.json")))
        stale = subprocess.run([NEW, "audit", "--repo", str(root), "--resume", saved], capture_output=True, text=True)
        return count, {"unseen in setup": unseen, "all three places read": reached, "report valid": check.returncode == 0,
                       "target unchanged": digest(root) == before,
                       "older checkpoint declined clearly": binary == NEW or "Start a new audit" in stale.stderr}


plan = [(b, n, c) for b in (OLD, NEW) for n in NAMES for c in CASES]
with ThreadPoolExecutor(6) as pool:
    results = list(pool.map(lambda job: journey(*job), plan))
for label, binary in (("baseline", OLD), ("candidate", NEW)):
    rows = [r for job, r in zip(plan, results) if job[0] == binary]
    total = sum((c for c, _ in rows), collections.Counter())
    print(label, f"{len(rows)} journeys", dict(sorted(total.items())))
    for key in rows[0][1]:
        print(f"  {key}: {sum(flags[key] for _, flags in rows)} of {len(rows)}")
