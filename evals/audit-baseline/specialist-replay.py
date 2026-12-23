import argparse
import json
from pathlib import Path
import subprocess
import tempfile

from corpus import ENV, git, inventory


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


def create_target(target, files, family):
    target.mkdir()
    git(target, "init", "-q", "-b", "main", "--template=")
    for name, body in files.items():
        path = target / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(body + "\n")
    git(target, "add", ".")
    git(target, "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid",
        "commit", "-qm", f"{family} control")


def cli_run(binary, folder, *args):
    process = subprocess.run([str(binary), *args], text=True, cwd=folder,
                             env=dict(ENV, TMPDIR=str(folder)), capture_output=True, timeout=30)
    if process.returncode:
        raise ValueError(process.stdout + process.stderr)
    return process.stdout


def architecture(variant):
    files = ARCH.copy()
    if variant == "approved":
        files["docs/design.md"] += "\nAccepted exception: web/feed.ts only may return uncapped totals through 2099-01-01 while the wholesale feed migrates."
    elif variant == "ambiguous":
        files["docs/design.md"] = "The cart and feed return quotes. Feed policy is pending."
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
    return files, [findings[variant]], ["--setup", "decline"]


def maintainability(variant):
    files = {
        "package.json": '{"name":"dispatch","private":true}',
        "live.js": 'export const live = item => item.region === "east" && item.days > 4;',
        "queued.js": 'export const queued = item => item.region === "east" && item.days >= 4;',
        "entry.js": 'import { live } from "./live.js";\nimport { queued } from "./queued.js";\nexport const request = item => item.kind === "live" ? live(item) : queued(item);',
        "accept.js": 'export const supported = kind => ["live", "queued"].includes(kind);',
        "README.md": "For eastern items both paths accept only after four days.",
    }
    finding = ("confirmed", "Queued accepts one day too early",
               "At day four for an eastern item, live denies and queued accepts.",
               "Change the queued boundary and add an end-to-end regression test.")
    if variant == "regional":
        files["README.md"] = "The eastern live contract accepts after four days. The eastern queued contract accepts from day four."
        finding = ("strength", "Different contracts are preserved", "Day four is intentionally different.",
                   "Retain the separate predicates. Test both boundaries.")
    elif variant == "ambiguous":
        files["README.md"] = "Live and queued paths have different owners. Timing terms are pending."
        finding = ("unknown", "Timing intent is unconfirmed", "Day four differs under the same region.",
                   "Confirm shared timing terms before aligning implementations.")
    risk = ("recommendation", "Adding a mode spans validation and dispatch",
            "Adding batch only to the allow-list routes it silently through queued.",
            "Add an explicit dispatch case and a contract test, or derive validation from the handler map.")
    if variant == "dispatch":
        files["live.js"] = 'export const live = item => item.approved;'
        files["queued.js"] = 'export const queued = item => item.ready;'
        files["README.md"] = "Live and queued use separate contracts. The next release will add batch processing."
        return files, [risk], []
    return files, [finding, risk], []


def testing(variant):
    files = {
        "package.json": '{"name":"quotes","type":"module","scripts":{"test":"npm run verify","verify":"node --test","pretest":"touch EXECUTED"}}',
        "quote.js": 'export const price = qty => qty < 1 ? null : qty * 3;',
        "shape.test.js": 'import assert from "node:assert/strict";\nimport { price } from "./quote.js";\nassert.equal(typeof price(2), "number");',
        "Cargo.toml": '[package]\nname = "quote"\nversion = "0.1.0"\nedition = "2024"',
        "src/lib.rs": 'pub fn price(qty: u32) -> Option<u32> { if qty == 0 { None } else { Some(qty * 3) } }',
        "tests/shape.rs": '#[test]\nfn positive_has_price() { assert!(quote::price(2).is_some()); }',
    }
    if variant == "compensated":
        files["contract.test.js"] = 'import assert from "node:assert/strict";\nimport { price } from "./quote.js";\nassert.equal(price(2), 6);\nassert.equal(price(0), null);'
        files["tests/contract.rs"] = '#[test]\nfn contract() { assert_eq!(quote::price(2), Some(6)); assert_eq!(quote::price(0), None); }'
        finding = ("strength", "Shape checks are compensated by contract tests",
                   "The positive value and zero boundary would reject a constant positive result if the tests are selected.",
                   "Keep the contract tests and inspect a trusted run for their selection.")
    else:
        finding = ("confirmed", "Shape assertions accept a wrong price",
                   "A constant positive result would survive both the numeric type and Some checks.",
                   "Assert 6 for quantity two and verify zero returns no price in both runners.")
    return files, [finding], []


def delivery(variant):
    files = {
        "package.json": '{"name":"release","private":true}',
        "app/package.json": '{"name":"app","engines":{"node":">=20"},"scripts":{"test":"npm run check","check":"node --test"}}',
        "app/package-lock.json": '{"lockfileVersion":3,"packages":{"":{"engines":{"node":">=20"}},"node_modules/renderer":{"version":"2.0.0","engines":{"node":">=22"}}}}',
        "README.md": "The delivered artifact must pass checks. Node 20 remains supported for consumers, but the renderer is only used at build time.",
    }
    if variant in ("guarded", "unguarded"):
        check = "\n      - if: steps.tests.outcome == 'failure'\n        run: exit 1" if variant == "guarded" else ""
        files[".github/workflows/release.yml"] = (
            "name: Release\non: [push]\njobs:\n  verify:\n    runs-on: ubuntu-latest\n    defaults:\n"
            "      run:\n        working-directory: app\n    steps:\n      - id: tests\n"
            f"        run: npm test\n        continue-on-error: true{check}\n  release:\n"
            "    needs: verify\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo publish"
        )
        if check:
            finding = ("strength", "Release depends on the corrective gate",
                       "A nonzero test outcome makes verify fail, which prevents the dependent job under default conditions.",
                       "Preserve the gate and obtain a revision-bound negative workflow run.")
        else:
            finding = ("confirmed", "Tolerated test failure can reach release",
                       "npm test resolves to the app wrapper and can fail without blocking the dependent job.",
                       "Remove tolerance or add an outcome check before release. Verify with a negative run.")
    else:
        finding = ("unknown", "No workflow establishes release runtime",
                   "The locked renderer requires Node 22. The root app supports Node 20 and its build-only renderer can justify a newer CI runtime.",
                   "Check the build runtime and packaging. Pin a compatible runner or dependency only if the declared policy requires it.")
    return files, [finding], []


def excerpt(binary, session, resume, audit, path, line=1):
    """Read a file through the CLI and return the saved record behind the printed text."""
    cli_run(binary, session, *resume, "--excerpt", path, "--line", str(line))
    for file in audit.glob("source-*.json"):
        saved = json.loads(file.read_text())
        if saved["request"]["excerpt"] == path and saved["request"]["line"] == line:
            return saved
    raise AssertionError(f"No saved excerpt for {path}")


def replay(binary, root, family, make, variant):
    target = root / variant
    files, findings, options = make(variant)
    create_target(target, files, family)
    before = inventory(target)
    records = []
    for focus in (family, "standard"):
        session = root / f"{variant}-{focus}"
        session.mkdir()
        result = cli_run(binary, session, "audit", "--repo", str(target), "--focus", focus,
                         *options)
        audit = Path(result.split("Artifacts saved to ")[-1].strip())
        resume = ("audit", "--repo", str(target), "--resume", str(audit))
        if focus == "standard":
            # Settle the other specialists first, which releases the source requests held back for them.
            for other in ("architecture", "maintainability", "testing", "delivery"):
                if other != family:
                    cli_run(binary, session, *resume, "--guide", other)
                    cli_run(binary, session, *resume, "--record", "[]", "--stage", other)
            cli_run(binary, session, *resume, "--guide", family)
        route = json.loads((audit / ("knowledge.json" if focus == family else
                                    f"knowledge-{family}.json")).read_text())
        locators = []
        for path in files:
            if path.endswith((".ts", ".md", ".js", ".rs", ".toml", ".yml", ".json")):
                evidence = excerpt(binary, session, resume, audit, path)
                locators.extend(evidence["evidence"])
                if len(evidence["evidence"]) == 80 and path.endswith(".yml"):
                    locators.extend(excerpt(binary, session, resume, audit, path, 81)["evidence"])
        records.append((route, locators))
        (session / "source.json").write_text(json.dumps(locators, indent=2))
        citations = [{"path": row["path"], "line": row["line"], "quote": row["untrustedText"]}
                     for row in locators]
        claims = [{"id": f"claim-{index}", "title": title, "status": status, "severity": "medium",
                   "confidence": "high", "effort": "low", "action": action,
                   "consequence": consequence,
                   "challenge": "Check the alternate route and whether a documented exception or independent contract applies.",
                   "evidence": citations}
                  for index, (status, title, consequence, action) in enumerate(findings)]
        omit = [f"--omit={family}=inapplicable"] if focus == "standard" else []
        cli_run(binary, session, *resume, "--record", json.dumps(claims), *omit)
        cli_run(binary, session, "validate", "--repo", str(target), "--artifact", str(audit / "audit.json"))
        checked = json.loads((audit / "challenge.json").read_text())
        assert [row["status"] for row in checked["claims"]] == [finding[0] for finding in findings]
    assert records[0] == records[1]
    assert inventory(target) == before
    return {"revision": before["head"], "route": records[0][0], "evidence": records[0][1]}


def composition_target(target):
    files = dict(ARCH)
    files["package.json"] = '{"name":"quotes","type":"module","scripts":{"test":"node --test"}}'
    files["Cargo.toml"] = '[package]\nname = "quote_support"\nversion = "0.1.0"\nedition = "2024"'
    files["src/lib.rs"] = 'pub fn normalize(cent: u32) -> u32 { cent }'
    files["check.test.js"] = 'import assert from "node:assert/strict";\nassert.equal(typeof 22, "number");'
    files["accept.js"] = 'export const validates = kind => ["cart", "feed"].includes(kind);'
    files[".github/workflows/release.yml"] = (
        "name: Release\non: [push]\njobs:\n  verify:\n    runs-on: ubuntu-latest\n    steps:\n"
        "      - id: tests\n        run: npm test\n        continue-on-error: true\n"
        "      - if: steps.tests.outcome == 'failure'\n        run: exit 1"
    )
    create_target(target, files, "composition")


def compose(binary, root):
    target = root / "target"
    composition_target(target)
    before = inventory(target)
    session = root / "session"
    session.mkdir()
    scopes = [
        ("architecture", "architecture.propagation", "cap", "confirmed",
         "Feed bypasses the cap", "At quantity 11 feed returns 22 while cart returns 20.",
         "Route the feed through quote.", ["entry.ts", "web/cart.ts", "web/feed.ts", "service.ts", "store.ts", "docs/design.md"], None),
        ("maintainability", "maintainability.change-amplification", "dispatch", "recommendation",
         "Mode support is edited in two places", "A valid new mode would fall through to feed unless dispatch is updated.",
         "Keep the allow-list and supported handlers together.", ["accept.js", "entry.ts"], None),
        ("testing", "testing.assertion-oracle", "coverage", "confirmed",
         "The missing cap can escape the test", "The test checks a constant and never observes either request path.",
         "Assert the capped result of the real request in a test.", ["check.test.js", "entry.ts"], None),
        ("delivery", "delivery.release-path", "green", "withdrawn",
         "Verify can stay green after failed tests", "The subsequent condition restores job failure.",
         "Preserve the restoring gate. Confirm actual release enforcement separately.", [".github/workflows/release.yml"], None),
    ]
    started = cli_run(binary, session, "audit", "--repo", str(target))
    audit = Path(started.split("Artifacts saved to ")[-1].strip())
    resume = ("audit", "--repo", str(target), "--resume", str(audit))
    cli_run(binary, session, *resume, "--setup", "decline")
    stamp = (audit / "components.json").stat().st_mtime_ns
    for family, criterion, name, status, title, consequence, action, paths, cause in scopes:
        cli_run(binary, session, *resume, "--guide", family)
        citations = []
        for path in paths:
            evidence = excerpt(binary, session, resume, audit, path)
            citations.extend({"path": row["path"], "line": row["line"], "quote": row["untrustedText"]}
                             for row in evidence["evidence"])
        claim = {"id": name, "criterion": criterion, "title": title, "status": status,
                 "severity": "medium", "confidence": "high", "effort": "low",
                 "action": action, "consequence": consequence,
                 "challenge": "Check the other caller and any compensating path before finalizing.",
                 "evidence": citations}
        if cause:
            claim["cause"] = cause
        if name == "green":
            claim["counterevidence"] = citations[-2:]
            claim["dissent"] = ["Hosted release settings are unobserved."]
        claims=[claim]
        if family == "architecture":
            claims.append(dict(claim, id="feed-output", cause="cap",
                               title="Feed returns more than cart on equivalent input"))
        cli_run(binary, session, *resume, "--record", json.dumps(claims), "--stage", family)
        if family == "architecture":
            again = cli_run(binary, session, *resume)
            assert "Reused completed specialist architecture" in again
            assert (audit / "components.json").stat().st_mtime_ns == stamp
            assert json.loads((audit / "setup.json").read_text())["choice"] == "decline"
    cli_run(binary, session, *resume, "--record", "[]")
    cli_run(binary, session, "validate", "--repo", str(target), "--artifact", str(audit / "audit.json"))
    final = json.loads((audit / "audit.json").read_text())
    assert final["review"]["groups"][0]["symptoms"] == ["feed-output"]
    assert final["review"]["claims"][-1]["status"] == "withdrawn"
    assert len(final["specialists"]) == 4 and inventory(target) == before
    print(audit, final["state"], final["revision"])


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("binary", type=Path)
    families = {"architecture": (architecture, ("required", "approved", "ambiguous")),
                "maintainability": (maintainability, ("shared", "regional", "ambiguous", "dispatch")),
                "testing": (testing, ("shape", "compensated")),
                "delivery": (delivery, ("guarded", "unguarded", "runtime"))}
    parser.add_argument("family", choices=[*families, "composition"])
    args = parser.parse_args()
    root = Path(tempfile.mkdtemp(prefix="manyeyes-specialist-", dir="/tmp"))
    print(root)
    if args.family == "composition":
        compose(args.binary.resolve(), root)
        return
    make, variants = families[args.family]
    results = {variant: replay(args.binary.resolve(), root, args.family, make, variant)
               for variant in variants}
    (root / "summary.json").write_text(json.dumps(results, indent=2))
    for variant, result in results.items():
        print(variant, result["revision"], len(result["evidence"]), "source lines",
              result["route"]["guideBytes"], "guide bytes")


if __name__ == "__main__":
    main()
