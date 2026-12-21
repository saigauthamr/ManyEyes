# v0.1 traceability and gap register

[Issue #1](https://github.com/saigauthamr/ManyEyes/issues/1) remains the product specification. The baseline is [3d86f1b](https://github.com/saigauthamr/ManyEyes/tree/3d86f1bd9bddc548b651b0b299bc65092cfbeae8). The implementation in #2–#13 remains useful infrastructure. The table maps every original story number to recovery work and a public acceptance scenario. Missing means the developer cannot obtain the intended outcome. Partial means related behavior exists. Both require acceptance evidence.

## Reproduction at baseline

Run `cargo test --locked --offline` after fetching the locked crates. Run `target/debug/manyeyes audit --repo "$PWD"` from a built checkout against the pinned revision. The observed baseline passed 12 Rust integration tests. The standard self-audit scheduled maintainability, npm declaration and delivery. It reported missing policy relationships and no root package.json, missed the Rust project and provided no prioritized engineering decision. Treat this as a failing product case. The [prior cross-harness evidence](../evals/audit-baseline/release-results.md) describes the exact scope that passed.

## Existing assets to preserve

| Earlier tickets | Useful behavior | Limits to retain in reporting |
| --- | --- | --- |
| #2, #13 | Reproducible baseline, live harness journeys, paired controls | The repeated trial measures one narrow npm delivery question. |
| #3, #4 | Portable audit invocation, Git snapshot and external artifacts | Tested Linux versions only. Packaging and permission behavior vary. |
| #5–#7 | Setup choices, isolated cache, integrity-pinned analyzer and probe | Recording consent, installing and collecting target evidence are distinct. |
| #8–#10 | Source corroboration, JSON policy comparisons, CI step interpretation | Supplied or narrowly recognized evidence limits conclusions. |
| #11, #12 | Activity checkpoints, citation and dependency checks | Host usage is unmetered. A matching line alone cannot prove an engineering interpretation. |

## Capability status

| Work and owner issue | Stories in #1 | Baseline | Observed gap | Acceptance |
| --- | --- | --- | --- | --- |
| [R01 · Pin a no-configuration acceptance corpus and reproduce the current gaps](https://github.com/saigauthamr/ManyEyes/issues/14) | 24, 25 | Offline baseline verified | [Run and limitations](../evals/audit-baseline/recovery.md) at cb7f2ac against 3d86f1b and eight synthetic targets. `cargo build --locked --offline && uv run --offline --no-project python evals/audit-baseline/corpus.py` reproduced 20 unmet probes out of 22. All nine regenerated unchanged and rejected empty reports. | [A01](ACCEPTANCE-CRITERIA.md#a01) · CLI only, live acceptance open |
| [R02 · Discover the project and propose a bounded audit from one request](https://github.com/saigauthamr/ManyEyes/issues/15) | 1, 2, 3, 23 | CLI verified | [e0882e5 focused test](https://github.com/saigauthamr/ManyEyes/blob/e0882e598656c8a1b3f770d6f9647f19f28e4346/tests/cli.rs#L139) · `cargo test --locked --offline` 13 passed. [A01 command](../evals/audit-baseline/recovery.md) passed Rust discovery without root npm noise, mixed exclusions, unsupported inventory and hostile integrity. 15 other probes unmet. | [A02](ACCEPTANCE-CRITERIA.md#a02) · committed paths only, dirty state unknown, 1 MiB listing limit, workspace membership unverified. |
| [R03 · Give the harness bounded source evidence and a reusable investigation procedure](https://github.com/saigauthamr/ManyEyes/issues/16) | 2, 3, 19, 23 | Focused replay verified | [7dd3119 replay fixture and denials](https://github.com/saigauthamr/ManyEyes/blob/7dd3119ef0346be05d05b5bf58bed39bccfa345a/tests/cli.rs#L175) · `cargo test --locked --offline` 14 passed. [Codex trace](../evals/audit-baseline/recovery.md#focused-source-replay) followed submission through two files. | [A03](ACCEPTANCE-CRITERIA.md#a03) · pattern filtering is heuristic, CLI request caps only. Claude replay outstanding. |
| [R04 · Resolve evidence and material tool gaps across the detected stack](https://github.com/saigauthamr/ManyEyes/issues/17) | 5, 6, 7, 8, 9, 12, 14 | CLI preflight verified | [7572d21 public tests](https://github.com/saigauthamr/ManyEyes/blob/7572d21c00ae46ec14d965aa67d497f26fb3cba6/tests/cli.rs#L533) · `cargo test --locked --offline` 17 passed, including private declaration reuse, independent provenance rejection, partial graph, Cargo report and one mixed choice retained on resume. | [A04](ACCEPTANCE-CRITERIA.md#a04) · [Unix private session trust](adr/0002-session-evidence.md), adapter-supplied graph and Cargo records. Fresh collection and live consent unverified. |
| [R05 · Finish approved graph collection and return to the same audit](https://github.com/saigauthamr/ManyEyes/issues/18) | 8, 9, 10, 11, 12, 13, 14, 16 | Partial | src/tool.rs verifies a synthetic graph. src/session.rs schedules architecture only for an existing graph. The skill stops after consent. | [A05](ACCEPTANCE-CRITERIA.md#a05) · open |
| [R06 · Apply existing standards and exceptions without translating them to JSON](https://github.com/saigauthamr/ManyEyes/issues/19) | 3, 4, 17, 19 | Partial | src/checks.rs reads two dedicated JSON files. No existing design records or business constraints are interpreted. | [A06](ACCEPTANCE-CRITERIA.md#a06) · open |
| [R07 · Reconstruct architecture and investigate boundary violations](https://github.com/saigauthamr/ManyEyes/issues/20) | 2, 4, 16, 19 | Partial | src/checks.rs corroborates saved relative imports against declared rules. It does not derive a system map or investigate design impact. | [A07](ACCEPTANCE-CRITERIA.md#a07) · open |
| [R08 · Discover divergent business behavior in application source](https://github.com/saigauthamr/ManyEyes/issues/21) | 2, 17, 19, 21 | Partial | src/checks.rs compares explicitly identified JSON values. It cannot discover duplicated source implementations. | [A08](ACCEPTANCE-CRITERIA.md#a08) · open |
| [R09 · Investigate test effectiveness and delivery beyond command declarations](https://github.com/saigauthamr/ManyEyes/issues/22) | 2, 18, 19 | Partial | src/delivery.rs recognizes direct npm steps in GitHub Actions. src/checks.rs verifies a declaration, not assertion quality. | [A09](ACCEPTANCE-CRITERIA.md#a09) · open |
| [R10 · Bound investigation cost and make resumed evidence trustworthy](https://github.com/saigauthamr/ManyEyes/issues/23) | 5, 6, 13, 14, 15, 23 | Partial | src/session.rs checkpoints activity counts and digests. No end-to-end time or model limits. Resume rejects an entire run on input changes. | [A10](ACCEPTANCE-CRITERIA.md#a10) · open |
| [R11 · Challenge material findings and preserve independent disagreement](https://github.com/saigauthamr/ManyEyes/issues/24) | 19, 20, 21, 23 | Partial | src/review.rs checks supplied claims and literal quotations. The audit workflow does not generate and challenge conclusions. | [A11](ACCEPTANCE-CRITERIA.md#a11) · open |
| [R12 · Deliver one prioritized engineering report through the audit entry point](https://github.com/saigauthamr/ManyEyes/issues/25) | 1, 2, 19, 20, 21, 22, 23 | Missing | src/main.rs writes per-activity reports. A separate review command requires an external claim sheet. | [A12](ACCEPTANCE-CRITERIA.md#a12) · open |
| [R13 · Independently verify the complete audit on held-out repositories](https://github.com/saigauthamr/ManyEyes/issues/26) | 1, 2, 23, 24, 25 | Partial | evals/audit-baseline/release-results.md verifies a narrow workflow classification task. It cannot establish general engineering quality. | [A13](ACCEPTANCE-CRITERIA.md#a13) · open |

## Updating evidence

Keep the baseline column historical. Replace “open” in the acceptance column with a link to a dated record containing revision, public invocation, fixture provenance, expected and actual outcomes, side effects, limitations and reviewer. Preserve failures. A completed implementation may leave acceptance open. Resolve open questions about product scope with the maintainer. Record the independent decision on #1 only after reviewing every row.

## Deferred by design

The [roadmap](ROADMAP.md) tracks future workflows, additional harnesses, continuous comparison, maturity grading and supervised execution. The [competency map](COMPETENCIES.md) records additional engineering disciplines. They are outside this v0.1 gate. New work should extend the same evidence model and avoid coupling the framework to repository audits.
