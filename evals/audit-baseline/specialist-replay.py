import argparse
import json
from pathlib import Path
import subprocess
import tempfile

from corpus import CASES, ENV, build, git, inventory


ARCH = {
    "package.json": '{"name":"orders","type":"module","private":true}',
    "tsconfig.json": '{}',
    "entry.ts": 'import { cart } from "./web/cart";\nimport { feed } from "./web/feed";\nexport const request = (kind: string, n: number) => kind === "cart" ? cart(n) : feed(n);',
    "web/cart.ts": 'import { quote } from "../service";\nexport const cart = (n: number) => quote(n);',
    "web/feed.ts": 'import { base } from "../store";\nexport const feed = (n: number) => base(n);',
    "service.ts": 'import { base } from "./store";\nexport const quote = (n: number) => Math.min(base(n), 20);',
    "store.ts": 'export const base = (n: number) => 2 * n;',
    "docs/design.md": 'Both request consumers must go through service.ts so the per-request cap is enforced. Service may read store.ts directly.',
}


def architecture(target, variant):
    target.mkdir()
    git(target, "init", "-q", "-b", "main", "--template=")
    files = ARCH.copy()
    if variant == "approved":
        files["docs/design.md"] += "\nAccepted exception: web/feed.ts only may return uncapped totals through 2099-01-01 while the wholesale feed migrates."
    elif variant == "ambiguous":
        files["docs/design.md"] = "The cart and feed return quotes. Feed policy is pending."
    for name, body in files.items():
        path = target / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(body + "\n")
    git(target, "add", ".")
    git(target, "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid",
        "commit", "-qm", "Architecture control")


def cli_run(binary, folder, *args):
    process = subprocess.run([str(binary), *args], text=True, cwd=folder,
                             env=dict(ENV, TMPDIR=str(folder)), capture_output=True, timeout=30)
    if process.returncode:
        raise ValueError(process.stdout + process.stderr)
    return process.stdout


def replay_architecture(binary, root, variant):
    target = root / variant
    architecture(target, variant)
    before = inventory(target)
    records = []
    findings = {
        "required": ("confirmed", "Feed misses the shared cap",
                     "A request of 11 predicts feed 22 and cart 20.",
                     "Route feed through quote and regression-test the over-cap boundary."),
        "approved": ("strength", "The feed exception is scoped",
                     "The feed bypass is explicitly allowed during migration.",
                     "Preserve the temporary exception and schedule end-of-waiver verification."),
        "ambiguous": ("unknown", "Feed cap applicability unknown",
                      "The divergence is visible but the feed policy is pending.",
                      "Confirm feed intent before changing its contract."),
    }
    status, title, consequence, action = findings[variant]
    for focus in ("architecture", "standard"):
        session = root / f"{variant}-{focus}"
        session.mkdir()
        result = cli_run(binary, session, "audit", "--repo", str(target), "--focus", focus,
                         "--setup", "decline")
        audit = Path(result.split("Artifacts saved to ")[-1].strip())
        resume = ("audit", "--repo", str(target), "--resume", str(audit))
        if focus == "standard":
            cli_run(binary, session, *resume, "--guide", "architecture")
        route = json.loads((audit / ("knowledge.json" if focus == "architecture" else
                                    "knowledge-architecture.json")).read_text())
        locators = []
        for path in ARCH:
            if path.endswith((".ts", ".md")):
                output = cli_run(binary, session, *resume, "--excerpt", path)
                evidence = json.loads(output)
                locators.extend(evidence["evidence"])
        records.append((route, locators))
        (session / "source.json").write_text(json.dumps(locators, indent=2))
        citations = [{"path": row["path"], "line": row["line"], "quote": row["untrustedText"]}
                     for row in locators]
        claims = [{"id": "feed-cap", "title": title, "status": status, "severity": "medium",
                   "confidence": "high", "effort": "low", "action": action,
                   "consequence": consequence,
                   "challenge": "Check the sanctioned service adapter, feed scope and migration waiver.",
                   "evidence": citations}]
        cli_run(binary, session, *resume, "--record", json.dumps(claims))
        cli_run(binary, session, "validate", "--repo", str(target), "--artifact", str(audit / "audit.json"))
        checked = json.loads((audit / "challenge.json").read_text())
        assert checked["claims"][0]["status"] == status
    assert records[0] == records[1]
    assert inventory(target) == before
    return {"revision": before["head"], "route": records[0][0], "evidence": records[0][1]}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("binary", type=Path)
    parser.add_argument("family", choices=["architecture"])
    args = parser.parse_args()
    root = Path(tempfile.mkdtemp(prefix="manyeyes-specialist-", dir="/tmp"))
    print(root)
    results = {variant: replay_architecture(args.binary.resolve(), root, variant)
               for variant in ("required", "approved", "ambiguous")}
    (root / "summary.json").write_text(json.dumps(results, indent=2))
    for variant, result in results.items():
        print(variant, result["revision"], len(result["evidence"]), "source lines",
              result["route"]["guideBytes"], "guide bytes")


if __name__ == "__main__":
    main()
