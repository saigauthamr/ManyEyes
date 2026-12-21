# Audit baseline results

Pilot on 2026-12-21. Claude Code 2.1.347 resolved the requested `sonnet`
alias to `opencode-go/claude-haiku-5-5` in every run. Codex CLI 0.177.4 used
`gpt-6.2-sol` with low reasoning effort. The models were held constant
within each harness. Compare treatments within a harness.

Both arms had a 160-second wall limit and a five-issue output cap.
Claude also had a 20-turn and $0.30 limit. Claude could use Read, Grep
and Glob. Codex could use read-only shell inspection with approvals
disabled. Four runs could overlap. Input counts include cache reads and
Claude cache creation. The USD column is the CLI-reported estimate.
Codex did not report a dollar amount.

| Subject | Harness | Treatment | Rubric hits | Seconds | Input tokens | Output tokens | USD |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: |
| Seeded | Claude Code | Plain | S1, S2 | 20.55 | 17,559 | 3,474 | 0.002075 |
| Seeded | Claude Code | Skill | S1, S2 | 69.91 | 60,926 | 13,733 | 0.009428 |
| Clean | Claude Code | Plain | 0 seeded false alarms | 23.37 | 24,276 | 4,482 | 0.002681 |
| Clean | Claude Code | Skill | 0 seeded false alarms | 43.80 | 39,518 | 8,901 | 0.006747 |
| Real | Claude Code | Plain | R1, R2 | 32.30 | 30,108 | 6,394 | 0.004172 |
| Real | Claude Code | Skill | R1, R2 | 60.58 | 70,474 | 12,955 | 0.009904 |
| Seeded | Codex | Plain | S1, S2 | 23.37 | 67,991 | 578 | — |
| Seeded | Codex | Skill | S1, S2 | 34.90 | 86,200 | 1,160 | — |
| Clean | Codex | Plain | 0 seeded false alarms | 23.62 | 67,869 | 595 | — |
| Clean | Codex | Skill | 0 seeded false alarms | 33.06 | 85,366 | 1,093 | — |
| Real | Codex | Plain | R1, R2 | 21.53 | 70,519 | 702 | — |
| Real | Codex | Skill | R1, R2 | 42.57 | 115,321 | 1,548 | — |

All 12 runs returned reports and all 12 target file inventories and
digests matched before and after. All treated runs inspected the methodology.
No run missed a rubric observation. Both arms cited the correct files and
relevant blocks for the expected observations. The plain Codex report
linked to the test step on the preceding line of the CI bypass.

Clean-control results are limited to the two planted behaviors.
Both plain and skill reports found real but low-priority observations
outside the rubric. For example, an open-ended runtime range had one
tested major, and the constant assertion used only an exact multiple
of 60. The Claude skill report also called missing lint a confirmed
issue and said errors reach the default branch even though hosted
settings were unknown. The plain Claude report on the real subject
similarly asserted a failed check blocks merges without evidence of
required checks. Those consequences are unsupported. The Codex skill
report added a separately supported real-project observation about the
absence of tests through the published package entry point.

The skill improved explicit coverage and applicability reporting in
Claude and yielded some additional useful observations in Codex. It
also increased elapsed time in every pair. Across the three subjects,
elapsed time summed to 2.29× the plain runs for Claude and 1.61× for
Codex. The study is one run per cell, with a tiny corpus and unblinded
scoring. It does not establish overall precision, recall or a causal
estimate of the cost increase. The real repository may be familiar
to the models. The files were staged without Git history, so this
pilot cannot evaluate history-based checks. An initial harness smoke
batch had invocation errors with untrusted directories and variadic
CLI arguments. The table comes from a fresh full batch after correcting
those arguments.

## Decision

Keep Engineering Skills as a benchmark and reference. Start ManyEyes
with a small set of focused criteria, explicit coverage states and
checkable evidence rather than loading the full audit procedure for
every assessment. Use the upstream design as a reference for stable
criterion IDs, applicability and verification steps. Its additional
methodology yielded no extra hits on the fixed rubric in this pilot.
Track any later direct adaptation by source revision and follow the
license guidance in the [benchmark README](README.md).

Treat a workflow declaration, hosted enforcement and a successful
execution as separate observations. The benchmark shows why the
walking skeleton should require a checkable source locator and record
the absence of hosted evidence explicitly. Test tool preflight and
independent review separately on larger fixtures before attributing an
accuracy advantage to them.

## Larger repository comparison

A follow-up paired two private repository snapshots, a Java backend and an
Angular frontend, on Codex CLI 0.177.4 with `gpt-6.2-sol`. Both arms
used the same pinned revisions, static scope, five-finding cap and 210-second
limit. The treatment loaded the same pinned Engineering Skills procedure.
Private source, repository identifiers and raw findings were kept local.

| Subject | Plain seconds | Skill seconds | Plain input/output tokens | Skill input/output tokens |
| --- | ---: | ---: | ---: | ---: |
| Backend | ~72 | 75 | 271,173 / 2,841 | 313,745 / 2,897 |
| Frontend | ~70 | 62 | 334,592 / 2,440 | 257,038 / 2,320 |

Plain wall times are estimates from log creation and final write. Skill
times were measured with the wall clock. All runs completed and source
snapshots matched. Models reported token usage but no dollar cost.

Each arm found a shared smoke-test selection gap on the backend and
shared gaps in test-command coverage and runtime declarations on the
frontend. The skill arm identified additional build and test wiring
observations. Source inspection confirmed, for example, one diagnostic
test that records a failed condition without failing and a production
compiler check missing from the daily development configuration.
The plain arm found useful lifecycle and coverage gaps that the skill
arm omitted. It also misattributed a transitive Node engine requirement
to the direct package. Inspection corrected that claim before it reached
the reviewed report. This is a cross-arm comparison of observations,
without an exhaustive ground truth or blinded scoring.

The larger run supports keeping the structured criteria as a reference
and measuring them selectively. It also strengthens the case for
validating claims about resolved dependencies and command enforcement
against repository evidence. The skill's effect on runtime and usage
varied across the two subjects.
