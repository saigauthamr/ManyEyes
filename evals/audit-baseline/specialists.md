# Specialist comparison baseline

## Reuse decisions

Use these sources as references and write original guides. No upstream
text, code, diagrams or fixtures were imported. References identify the
exact files and governing terms. Recheck those terms before incorporating
any additional file. The release holdouts remain reserved for #26.

| Family and candidate | Fit, maturity and cost | Decision and terms for any future reuse |
| --- | --- | --- |
| Architecture · C4-PlantUML [3][4] | Released diagram library with examples and tests. Readable component vocabulary, but a drawn edge cannot prove a runtime dependency. Templates add a rendering dependency and require version upkeep. | Reference map conventions. MIT requires preserving copyright and license if copied. |
| Architecture · ArchUnit [5][6] | Published JVM library with composable tests for dependencies and cycles. Useful executable rules for Java bytecode. Requires build artifacts and a Java toolchain. | Reference checks and consider integration for Java. Apache-2.0 requires preserving applicable notices and marking modified files. |
| Maintainability · Google review standard [1][2] | Established reviewer handbook. Balances code health and delivery, but leaves behavioral equivalence and migration cost to the investigator. A small reference, with no runtime dependency. | Reference the decision principle. CC BY 3.0 requires credit and applicable license and modification information for redistributed adaptations. |
| All four · Engineering Skills criteria [7][8] | Released audit with stable IDs, applicability and linked guides. Useful as a benchmark arm. Bundling it would couple ManyEyes to another catalog and require tracking separate prose terms. | Reference and compare. Markdown is CC BY 4.0. Any adaptation must credit MatiDegli, link the source and license, and identify modifications. MIT applies separately to code. |
| Testing · Stryker introduction [9][10] | Worked mutation example makes escape behavior concrete. The example is a teaching reference. Integration would require language-specific execution grants, tooling and extra runtime. | Reference the counterexample method. Apache-2.0 repository license. Preserve applicable notices with any future reuse. |
| Testing · Testing Library guiding principles [11][12] | Published docs and short guidance connecting tests to user behavior. Most applicable to UI. Gives a portable check on intent, with no need to install the library. | Reference as a test design principle. MIT copyright and license must accompany copied substantial portions. |
| Delivery · GitHub Actions workflow syntax [13][14] | Platform reference covers step and job failure semantics. Directly useful when inputs match the host. Conditions, reusable workflows and branch settings still require separate evidence. Track platform and version. | Reference current semantics at the pinned revision. CC BY 4.0 requires attribution, license and change identification for redistributed adaptation. |
| Delivery · npm package.json reference [15][16] | CLI documentation explains advisory engines and package declarations. Small, useful companion to workflow semantics. Lockfile and actual runtime still determine applicability. | Reference package behavior. Artistic-2.0 governs npm application materials under the repository license. Review exact distribution terms before copying. |

Original ManyEyes material is needed for bounded evidence selection,
causal checks, decision trade-offs, authority, coverage and cross-stack
fallbacks. A catalog entry, diagram, reported mutant or CI declaration alone
cannot establish an engineering consequence.

## Frozen offline invocation

From a refreshed ManyEyes checkout, use a detached worktree at
`c4e4cbeec1d68caf13e0e9c3e0d7902f22ec3347`. With the locked crates
already cached, run inside that worktree:

```sh
cargo build --locked --offline
uv run --offline --no-project python evals/audit-baseline/corpus.py
```

Observed exit 1 with 13 unmet probes and 8 explicit passes. All nine targets
regenerated at their expected revisions and passed integrity checks. No
model or paid API ran. The runner writes commands, output, file inventories
and timings under the printed temporary directory. Comparison uses the
existing [replays](../audit-baseline/recovery.md) for what the prior skill
has already demonstrated with a harness. Offline CLI misses cannot be
counted as harness misses.

## Four investigation walkthroughs

| Question | Symptom, causal check and control on the frozen evidence | Existing behavior and proposed delta |
| --- | --- | --- |
| Which boundary change should the team make first? | In mixed, the import from web/src/view.ts:1 reaches web/src/store.ts:1 directly. docs/design.md:1 assigns this access to api.ts. web/src/api.ts:1 also reaches storage, but that edge belongs to the allowed adapter. Routing view through the adapter preserves the predicted price of 8 while allowing future policy in one place. Without the design document this is a dependency observation, with intent unknown. [3][5] | CLI notices package structure. Prior harness already found the crossing. Require identifying the permitted adapter and showing which change would otherwise need coordinated edits. |
| Should US and EU billing share the grace period? | batch.js:3 chooses invoice.js:1 or renew.js:1. At day 8, US charges and EU waits. Shared README.md:1 makes that delay a bug. Regional README.md:1 makes precisely the same output intended. Local correction costs one predicate and a boundary test. A common policy is justified only if the rules share ownership and change together. [1][7] | Prior replay already found the drift and spared the regional control. Require the scope decision and change cost to survive review, including the non-US dispatch assumption. |
| Would the tests catch a broken conversion? | Seeded index.test.js:4 compares the same computation twice. Substitute a constant zero in reasoning only. Both operands become zero, so the wrong conversion passes that assertion. The clean control compares against 2 and would reject zero. It still leaves fractional values untested. [9][11] | CLI flags the comparison and earlier harness showed the counterexample. Require naming the selected behavior, one plausible fault and the separate facts of selection and execution. |
| Which test failures could reach a release? | Seeded .github/workflows/ci.yml:12 tolerates failure of the npm test at line 11. Clean removes the tolerance. Also inspect the prior challenge case: verify tolerates the step, but .github/workflows/ci.yml:11–12 checks the original outcome and fails the job. Preview lacks that corrective gate. This evidence establishes conditional job behavior. Merge and deployment controls are unknown. [13][15] | CLI classified the step. Prior harness found the later check. Require following the actual result to its downstream consumers before claiming release impact. |

## Comparison rubric frozen before tuning

Use identical snapshots, request, model, grants, scope, budget and evidence
access for the prior and specialist workflows. Use both a positive and a
misleading control per family. Keep labels and answers out of the subject
and investigator context. Offline replay is acceptable for measuring
routing and evidence access. Score a recorded engineering judgment only
if its actual evidence and reasoning are available. Keep any synthetic
case separate from the independent release holdout.

For each case record denominators and observed counts for correct causal
conclusions, missed positives, false positives, valid locators, correctly
preserved unknowns and decisions improved. Count a decision improvement
only when a supported result changes the action or its priority, with a
credible competing explanation addressed. Track duration, guide bytes,
source bytes, tool calls, input and output tokens if metered, and cost if
observed. Report unknown values explicitly. Compare against prior answers
before attributing gains to a guide. Use independent scoring when available
and leave inconclusive gains open.

## Catalog replay

At 0603e31, installed using `cargo install --locked --offline --path .
--root <private-root> --debug --target-dir target`. The installed
`manyeyes knowledge list` returned 1,071 bytes of compact metadata.
`manyeyes knowledge show delivery.failure-propagation` selected 2,390
guide bytes across the criterion and shared evidence reference.

Ran `manyeyes audit --repo <target> --focus testing` on the challenge
fixture at 264828b0416389f503e9c4da28b49f420e7823d1, then used the same
audit with `--resume <directory> --excerpt .github/workflows/ci.yml --line 7`.
Both jobs appear to tolerate the test step failure. Lines 8–12 identify
verify's explicit outcome check followed by a failing command. Preview
ends at line 18 without a corrective gate. A failing test can therefore
leave preview green, while verify still predicts failure. Whether either
job gates releases remains unknown. Target status stayed clean. No
project code or model ran. The fixture and analysis path are exercised by
`cargo test --locked --offline discovers_delivery_guide`.

## Delivery routing replay

At 02d4f6e, installed the skills from plugin/skills outside the target
using the README layout. Tried `$delivery` and release-only `$audit` in
Codex 0.179.0, and `/manyeyes:delivery` and release-only
`/manyeyes:audit` in Claude 2.1.354 with Sonnet. All routes selected
`manyeyes audit --repo <target> --focus delivery` on the catalog
fixture. Each recorded shared.evidence v1 (308 bytes) and
delivery.failure-propagation v1 (2,082 bytes). The model received zero
catalog-list bytes and no unrelated guides. No review agents were launched.

100 second caps applied. Claude had a USD 0.25 cap per invocation.
Three paths reached the conclusion that verify restores job failure
and preview can remain green. Hosted enforcement was unknown, and Git
status stayed clean. The initial direct Claude attempt reached the
six-turn cap after discovery. It reported USD 0.00293. The nine-turn
retry completed at USD 0.00225 and withheld judgment on verify because
its one excerpt began after the corrective gate. Routed Claude reported
USD 0.00397. Codex direct used 93,795 input tokens (72,547 cached) and
939 output tokens. Routed used 76,808 input (55,769 cached) and 816 output.
Codex monetary cost unavailable. This tested discovery and investigation,
with the prompts stopping after a bounded explanation.

`cargo test --locked --offline` verified that resume preserves the
selected criterion, rejects scope changes and approval when no setup is
offered, ignores a target-provided delivery skill, rejects unavailable
trusted guides, and excludes an unrelated 16 KB guide from the payload.

## Architecture walkthrough

At 22056d2 run `uv run --offline --no-project python
evals/audit-baseline/specialist-replay.py target/debug/manyeyes architecture`.
The command asks the public focused audit and standard audit for the same
architecture evidence after graph refusal. The focused route and standard
`--guide architecture` returned identical IDs, versions and 1,560 guide
bytes for each target. Source IDs matched across routes. The walkthrough
records the conclusions manually and validates all six reports offline.

- bda6ea0e requires both consumers to honor the cap at docs/design.md:1.
  entry.ts:3 dispatches a quantity of 11 to either web/cart.ts or
  web/feed.ts. Cart reaches service.ts:2 and returns 20. Feed reaches
  store.ts:1 directly and returns 22. Service is the permitted adapter.
  Route the feed through it and add an over-cap test. This changes the
  feed contract for large quantities and costs one import and call change.
  Duplicating the cap would make future changes touch two consumers.
- 26ab223e has the same values. The scoped waiver at docs/design.md:2
  permits only the feed bypass through 2099-01-01 for migration. Preserve
  it and put a check at expiry. Cart does not inherit the waiver.
- c3d81f1d has the same edges but leaves feed policy pending. Keep
  divergence observed and violation unknown.

Git integrity matched in all cases. Results are static, limited to the
sample and operator reasoning. No graph install, runtime call or paid
harness run was used.

## Maintainability walkthrough

At 0c39c7c, run the specialist replay command with `maintainability`.
On 1b9a5db2, entry.js:3 sends the same eastern item at day four to two
different predicates. live.js:1 requires more than four days. queued.js:1
includes day four. README.md:1 requires both to wait. Change queued.js and
cover both paths at the boundary. This is one predicate edit and a
regression test. A shared function would couple both callers, which is
only worthwhile if the policy and ownership stay shared.

On e59d9fb1, contracts explicitly differ. Preserve both. On e144f3c7,
the timing contract is pending. Report the observed difference without
confirming a defect. On dd94a3fe, there are no numeric threshold
comparisons. Adding batch to accept.js:1 alone passes validation but
routes it to queued at entry.js:3. Add a dispatch contract test and an
explicit handler. One shared handler map would prevent drift but changes
how both callers discover supported modes.

The focused and standard routes loaded the same 1,173 guide bytes and
identical locators per case. The replay recorded and validated eight
operator-reviewed reports. All four targets stayed intact.

## Testing walkthrough

At eea83b4, run the specialist replay with `testing`. Shape fixture
de8e0261 has an npm test wrapper in package.json and a Cargo integration
test at tests/shape.rs:2. quote.js:1 and src/lib.rs:1 both return a value
of 6 for quantity two. Returning a constant positive value instead still
satisfies shape.test.js:3 and the Rust Some assertion. Add the expected
value and zero-quantity cases. In control 77e5454b, contract.test.js:3–4
and tests/contract.rs:2 already enforce both results if selected. Keep
those tests and obtain a trusted runner trace before claiming execution.

The separate root npm pretest marker never appeared. Target integrity
matched, and no project test was invoked. Each focused and standard
route loaded the same 1,080 bytes from shared and testing guides and
validated source locators for the recorded verdict. The test suite
also rejects target scripts as an execution authority.

## Release path walkthrough

At 90451b0, run the specialist replay with `delivery`. On 80c960d6,
.github/workflows/release.yml:8 selects app, line 11 invokes npm test
and app/package.json traces it to the check wrapper. Line 12 tolerates
failure, but lines 13–14 inspect the outcome and exit unsuccessfully.
Line 16 makes release depend on verify. On 007465ef the guard is absent.
That branch can advance to release on a failing test command under the
declared workflow. Restore the guard or remove tolerance, then inspect
one trusted failing run. Hosted execution, merge and deploy authority
remain unknown. The root-only CLI delivery summary cannot resolve the
nested command. The conclusion uses the actual workflow and manifest.

On 12cd1e40, app/package-lock.json names renderer 2.0.0 as the Node 22
constraint. app/package.json declares Node 20 for the app. README.md
explains the potential legitimate split between build and consumers.
With no workflow or hosted result, verify the build and published
artifact runtimes before proposing a version change. The CLI suite
rejects stale hosted observations and preserves missing merge settings.

Six saved reports validated offline with consistent criterion versions
and source locators. Targets stayed intact and no hosted access occurred.

## Composition replay

At 2808b4a, run the specialist replay with `composition`. On mixed target
2df8a177c37107648997c328bfa503d96c4ca8c2 the initial audit offered graph
setup. Decline was retained in the same checkpoint. The replay loaded an
architecture guide, saved its contribution, then resumed in a fresh CLI
process. It reused the component evidence without rewriting it and
preserved the completed stage. Subsequent stages used the same checkpoint.
The validated decision report grouped the over-cap feed output with its
bypass, kept the bad assertion separate and withdrew the claim that verify
stays green. The later outcome guard remains visible alongside uncertainty
about hosted controls. An edited specialist contribution fails validation.

One 150-second Codex 0.179.0 run used `$audit`, declined all optional
setup and was limited to six source excerpts. From the same target and
one standard request, it staged all four families and recorded a checked
report. It prioritized the feed bypass, grouped the shared change risk,
kept the ineffective test distinct, and treated missing checkout as
suspected while recognizing the corrective gate. The offline validator
accepted all locators and verdicts. The target stayed clean. Usage was
261,553 input tokens including 232,837 cached and 1,869 output. Model
monetary cost unavailable. No additional reviewer was requested.

## Claude composition replay

The [value comparison](specialist-value.md) showed a standard Claude audit
finishing without any guide. The CLI never named the pending stages and
the report omitted the gap. After preflight a standard audit now lists the
pending families and the next command. The decision report and the
`unstaged` field of audit.json name each family without a contribution.
`cargo test --locked --offline` passed 2 unit and 31 CLI tests at 282553d,
including waiting, focused and zero-budget controls that omit the handoff.
All four family replays and composition passed.

Two live runs used the standard prompt, limits and command from the
[comparison runner](specialist-comparison.py) on mixed target
2df8a177c37107648997c328bfa503d96c4ca8c2. Claude Code 2.1.354 was
invoked with Sonnet and reported `opencode-go/claude-haiku-5-5`.

| Run | Stages saved | Checked result | Seconds | Input tokens including cached or cache creation | Output tokens | Reported USD |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| Uncommitted first handoff | Architecture, testing, delivery | Inconclusive. Report disclosed maintainability as missing. | 80.29 | 215,939 | 17,122 | 0.01560 |
| 282553d | All four | Reduced. One confirmed P1 action, six unresolved, one withdrawn. | 88.39 | 395,386 | 18,350 | 0.01833 |

The first run treated the unknown from the declared-value check as the
maintainability verdict and filed coverage limits as dissent, which made
its claims disputed. The check now states its scope and the skill defines
dissent. Verdict rules did not change. The second run loaded each guide
immediately before its stage on one checkpoint, for 7,314 guide bytes in
total, equal to the four focused payloads. It kept the declined setup,
used one of six excerpts, validated offline and left the target clean.

Residual limits. This is one passing run on the fixture that exposed the
problem, so it shows staging works and gives no reliability estimate.
The feed bypass was requested as confirmed but returned disputed because
the reviewer cited a comparison line as counterevidence. The report
therefore gave it no priority action. Staging stays an instruction that
the CLI discloses and does not enforce.

## Sources

[1] [google/eng-practices/review/reviewer/standard.md](https://github.com/google/eng-practices/blob/3bb3ec25b3b0199f4940b1aa75f0ac5c5753301c/review/reviewer/standard.md)
[2] [google/eng-practices/LICENSE](https://github.com/google/eng-practices/blob/3bb3ec25b3b0199f4940b1aa75f0ac5c5753301c/LICENSE)
[3] [plantuml-stdlib/C4-PlantUML/README.md](https://github.com/plantuml-stdlib/C4-PlantUML/blob/f998c46833daac592f3283ff08d7b8cd7e1558fb/README.md)
[4] [plantuml-stdlib/C4-PlantUML/LICENSE](https://github.com/plantuml-stdlib/C4-PlantUML/blob/f998c46833daac592f3283ff08d7b8cd7e1558fb/LICENSE)
[5] [TNG/ArchUnit/README.md](https://github.com/TNG/ArchUnit/blob/1a5365927197c44ff5d144cbcb94a4f4f0554d57/README.md)
[6] [TNG/ArchUnit/LICENSE](https://github.com/TNG/ArchUnit/blob/1a5365927197c44ff5d144cbcb94a4f4f0554d57/LICENSE)
[7] [MatiDegli/engineering-skills/skills/auditing-repositories/references/criteria.md](https://github.com/MatiDegli/engineering-skills/blob/c457e8c212452ad1d3eff5bf86371e14325230de/skills/auditing-repositories/references/criteria.md)
[8] [MatiDegli/engineering-skills/LICENSE-CONTENT](https://github.com/MatiDegli/engineering-skills/blob/c457e8c212452ad1d3eff5bf86371e14325230de/LICENSE-CONTENT)
[9] [stryker-mutator/stryker-mutator.github.io/blog/2017-01-17-introduction-to-mutation-testing.mdx](https://github.com/stryker-mutator/stryker-mutator.github.io/blob/d601d9b410e73f4c223403767737a2c1f93343bf/blog/2017-01-17-introduction-to-mutation-testing.mdx)
[10] [stryker-mutator/stryker-mutator.github.io/LICENSE](https://github.com/stryker-mutator/stryker-mutator.github.io/blob/d601d9b410e73f4c223403767737a2c1f93343bf/LICENSE)
[11] [testing-library/testing-library-docs/docs/guiding-principles.mdx](https://github.com/testing-library/testing-library-docs/blob/db5ce1e4dabd4c5bd65d51b7fa7e87e5dd05c52c/docs/guiding-principles.mdx)
[12] [testing-library/testing-library-docs/LICENSE](https://github.com/testing-library/testing-library-docs/blob/db5ce1e4dabd4c5bd65d51b7fa7e87e5dd05c52c/LICENSE)
[13] [github/docs/content/actions/reference/workflows-and-actions/workflow-syntax.md](https://github.com/github/docs/blob/c31498743de93403add24bf4f5ffcfe7812433c4/content/actions/reference/workflows-and-actions/workflow-syntax.md)
[14] [github/docs/LICENSE](https://github.com/github/docs/blob/c31498743de93403add24bf4f5ffcfe7812433c4/LICENSE)
[15] [npm/cli/docs/lib/content/configuring-npm/package-json.md](https://github.com/npm/cli/blob/7acc37758c66bd6c7fb04d80e21b61c2e886a71a/docs/lib/content/configuring-npm/package-json.md)
[16] [npm/cli/LICENSE](https://github.com/npm/cli/blob/7acc37758c66bd6c7fb04d80e21b61c2e886a71a/LICENSE)
