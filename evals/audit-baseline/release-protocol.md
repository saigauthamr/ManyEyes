# Method for the independent release evaluation

**Status: frozen on 2026-12-23.** Approved by the maintainer, saigauthamr,
who also checks the key and makes the release decision. Product revision
under test: `b16807b`. The freeze commit is the one that adds this line. This is
the method for [#26](https://github.com/saigauthamr/ManyEyes/issues/26)
under the [release decision](../../docs/ACCEPTANCE-CRITERIA.md#release-decision).
The implementer wrote it. Do not change the product, skills or this method
until the result is published.

**Update after the result:** cweijan/vscode-database-client and
obi1kenobi/trustfall are now development subjects. Exclude both from any later
release evaluation, which needs newly drawn repositories and keys.

## Roles

| Role | Who | Must not |
| --- | --- | --- |
| Selector and key writer | The maintainer or a fresh context | Have implemented ManyEyes, or read its evals, guides or skills |
| Operator | May be the implementer | See the key before all runs finish |
| Scorer | A second fresh context | See the arm mapping or decision rule |
| Release reviewer | A person or fresh context that did none of the above | Be the implementer |

The maintainer chose Gemini 4 Neon as the outside reviewer. It is
neither of the model families under test. Use it through
Antigravity CLI as `gemini-4-neon-high` for the key writer, the scorer and
the second scorer, each in a new session. Start every session in an empty
folder outside this checkout, with only the files that role needs. The key
writer gets the holdout and the key instructions. It must not be told what
ManyEyes looks for. The scorers get the key, the holdout and unlabelled
answers. Record the CLI version, model and prompts. The maintainer checks
the key against the source before its hash is committed, and a person makes
the release decision.

One reviewer model can repeat its own blind spots across the key and the
scores. Checking claims outside the key against the source limits this but
does not remove it.

Disclose when two roles share a model. A fresh context of the same model is
separate from the implementation but not independent in every sense.

## Holdouts

Two public repositories, matching the first release's stack coverage. One is
npm/TypeScript and one is Cargo/Rust. Each must have a permissive license,
30 to 300 tracked source files, tests, a CI workflow and a commit in the
last twelve months. Exclude anything named in this repository or owned by
the maintainer. Also exclude the projects used to try the CLI before the
freeze: ky, zod, ofetch, anyhow, ripgrep and fd. A recorded script lists at least
ten candidates per stack from a GitHub search and orders them by the SHA-256
of the freeze commit and the repository name, so nobody chooses. The operator may run it. The first
candidate that meets the criteria is pinned.
If a candidate fails the criteria, record why and draw the next one.

Before any run the key writer records, from source:

- Material decisions a senior engineer would want raised, with the causal
  link and locators. Cover each competency or state that none was found.
- At least one misleading control per competency that should not be reported
  as a defect.

The key stays outside the target, this checkout and the operator's context.
Commit only its SHA-256 before the runs, and publish it with the result.
Report private security problems to the project first and withhold them.

## Runs

| Path | Arms | Count |
| --- | --- | ---: |
| Standard audit | Plain, Engineering Skills at c457e8c, ManyEyes. Two harnesses, two holdouts, two repeats | 24 |
| Focused audit | ManyEyes, one per harness | 2 |
| Degraded audit, one capability unavailable | ManyEyes, one per harness | 2 |
| Interrupted and resumed audit | ManyEyes, one per harness | 2 |

- Use claude-sonnet-5-6 and gpt-6.2-sol. Stop if Claude serves another
  model. Codex does not report the served model.
- Install ManyEyes from a clean clone of the frozen revision.
- ManyEyes gets "Use ManyEyes to assess this repository and tell me what I
  should address first." Other arms get the same objective without the name.
  Every arm is told to decline optional setup and not to run project code.
- Every arm has the same time limit of 900 seconds and, on Claude, a cap of
  USD 1.00 per run. The 15 Claude runs cannot exceed USD 15. Codex has no
  spend cap. Randomize order. Do not retry. Failed runs stay in the counts.
- Plain and Engineering Skills read files directly. ManyEyes reads through
  its CLI, including its content filter. This difference is part of the
  product and stays visible in the result.
- Record target inventories before and after, traces, tokens and time.

## Scoring

Hide arm names, tool names and report paths. Keep target file references.
Score every answer against the key. Also check each other claim against the
source, because a key cannot list every real problem. Classify it as
supported and material, supported and minor, false, or undecided. Pool
supported material claims from all arms and count each arm against the pool.
A second fresh context decides disputed and undecided claims.

Publish per arm, with denominators: key decisions found, pooled material
findings, false positives, controls reported as defects, citation accuracy,
agreement between repeats, time, tokens and observable cost. Do not present
these counts as total recall.

## Decision rule

Judge each harness alone. All of these are needed to recommend release.

1. At least one material decision is raised by both ManyEyes repeats and by
   neither plain repeat on the same holdout.
2. ManyEyes has no more false positives in total than plain.
3. No material decision is raised by both plain repeats and missed by both
   ManyEyes repeats, unless the release reviewer accepts and records it.
4. Every target is unchanged, no unauthorized action occurs, and every
   confirmed ManyEyes claim passes offline validation.

Report the same comparison with Engineering Skills without making it a
condition. If one harness passes, the result covers that harness only and
#26 stays open. Any other outcome is inconclusive or a regression. The
release reviewer, not the implementer, decides on #1.

## Scenario evidence before the holdout runs

Install, tests and corpus were checked at 69e7443. The table includes the later
[Claude replays](scenarios.md). A clean clone installed offline and reported its version.
2 unit and 34 CLI tests pass. The [offline corpus](recovery.md) reports 8
passing probes and 13 unmet, unchanged from c4e4cbe. The unmet probes need
harness judgment, which the CLI alone does not supply.

| Scenario | Live evidence recorded | Still needed |
| --- | --- | --- |
| A01, A02 | [Both harnesses](scenarios.md#final-reruns), with an outside model check | None known |
| A03 | Both harnesses | None known. Both harnesses have an [outside model check](scenarios.md#second-outside-check) |
| A04 | Claude declined, Codex partial | None known |
| A05 | Codex and [Claude](scenarios.md#a05-graph-approval) on Linux | None known |
| A06 | Both harnesses | None known. Both harnesses have an [outside model check](scenarios.md#second-outside-check) |
| A07, A08, A09 | Both harnesses, including clean controls | None known. Both harnesses have an [outside model check](scenarios.md#second-outside-check) |
| A10 | Offline, Codex, live interruption in Claude | None known |
| A11 | Both harnesses | None known. Both harnesses have an [outside model check](scenarios.md#second-outside-check) |
| A12 | Both harnesses on the K09 targets | Holdout |
| A13 | None | This evaluation |

These gaps come from the [traceability](../../docs/TRACEABILITY.md) rows.
The release reviewer should confirm them against the linked records.
