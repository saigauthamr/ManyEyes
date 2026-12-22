# Specialist value comparison

**At ac9eed0 the decision rule reports supported improvements in both
harnesses, with no false positives and no material regression.** Claude
improved on maintainability and testing. Codex improved on maintainability
and delivery, where the gain comes from access to the workflow. The
evidence is one synthetic target per comparison with three repeats per
arm. The [second](#second-comparison-at-c73edce),
[first](#matched-comparison) and [Haiku](#earlier-attempt-at-d6eb1d0)
attempts are kept below. Independent acceptance in #26 remains open.

## Third comparison at ac9eed0

ac9eed0 includes the closing check from 4dcb6cc and the
[workflow filter exception](../../docs/adr/0006-workflow-secret-references.md).
The [new target, key and unchanged rule](specialist-third.md) were committed
in ac9eed0 before any run. The target revision is
4968cf9b8bc9901f94daa2da0c58ae336def79b1. Models, limits, caps and the
frozen arm c4e4cbe match the earlier comparisons.

```sh
uv run --offline --no-project python evals/audit-baseline/specialist-third.py <target>
uv run --offline --no-project python evals/audit-baseline/specialist-comparison.py \
  <c4e4cbe-worktree> . <target> --repeats 3 --claude "<launcher for the Claude account>"
```

All 20 runs completed without retries. Claude served claude-sonnet-5-6 in
all ten. Every decision report produced passed offline validation and the
target was unchanged. Claude reported USD 1.47, excluding the model check.

| Expected decision, runs of 3 | Claude plain | Claude frozen | Claude current | Codex plain | Codex frozen | Codex current |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Architecture · returns skip the audit ledger | 3 | 3 | 3 | 1 | 3 | 3 |
| Maintainability · new condition is sold by default | 0 | 0 | 3 | 0 | 0 | 2 |
| Testing · sale test accepts a missing user | 0 | 1 | 3 | 0 | 3 | 3 |
| Delivery · publish ignores failed tests | 2 | 0 | 3 | 0 | 0 | 3 |
| Total of 12 | 5 | 4 | 12 | 1 | 6 | 11 |

No run reported a misleading control or another false claim. Both focused
current delivery runs found the delivery decision. Case labels: Claude
plain 6/15/19, frozen 2/4/16, current 9/12/13, focused 18. Codex plain
1/7/11, frozen 3/8/17, current 5/10/20, focused 14.

### Rule outcome

- **Claude.** Maintainability and testing meet the rule. Delivery does not,
  because plain also found it twice.
- **Codex.** Maintainability and delivery meet the rule. As declared before
  the runs, the delivery gain over frozen shows file access, not guide value.
- **Sensitivity.** The scorer called two maintainability zeros close, cases
  1 and 11. Both are Codex plain. Crediting both would remove the Codex
  maintainability improvement. The Claude results would not change.
- **Across targets.** Codex maintainability met the rule on the second and
  third targets. Claude has met it only on the third.
- **Closing check.** All six standard current runs staged all four families
  without an omission. One Claude run tried to close with none staged. The
  CLI refused and the run then loaded each guide and staged it. That run
  drafted its findings before loading a guide, so its result supports the
  workflow as a whole rather than the guide text.

### Per-family results of the current standard runs

Six runs, three per harness. All 69 stored citations matched the revision.
Matching shows that the text exists, not that the interpretation is right.

| Family | Expected decision found | Missed | False positives | Unknown claims | Recorded dissent | Guide bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Architecture | 6 | 0 | 0 | 0 | 0 | 1,560 |
| Maintainability | 5 | 1 | 0 | 1 | 0 | 1,583 |
| Testing | 6 | 0 | 0 | 0 | 0 | 1,080 |
| Delivery | 6 | 0 | 0 | 0 | 0 | 3,501 |

The miss is a Codex run that recorded only the intentional reorder levels.
Retain all four procedures. Time and tokens per family are not separable.

| Arm | Runs | Seconds | Guide bytes | Input tokens including cached | Output tokens | Reported USD |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Claude plain standard | 3 | 19.7 | 0 | 39,092 | 2,174 | 0.058 |
| Claude frozen standard | 3 | 36.0 | 0 | 105,462 | 4,098 | 0.146 |
| Claude current standard | 3 | 61.4 | 7,724 | 272,449 | 8,350 | 0.252 |
| Claude current focused | 1 | 39.6 | 3,501 | 118,296 | 4,136 | 0.105 |
| Codex plain standard | 3 | 27.5 | 0 | 66,164 | 822 | unknown |
| Codex frozen standard | 3 | 42.8 | 0 | 124,361 | 1,338 | unknown |
| Codex current standard | 3 | 57.3 | 7,724 | 271,757 | 1,787 | unknown |
| Codex current focused | 1 | 35.9 | 3,501 | 155,807 | 1,209 | unknown |

### Limits

A fresh agent context scored shuffled answers without the arm mapping or
rule, and no score was changed. Withheld-file notes make frozen answers
recognizable. The implementer wrote the targets, keys and product changes
and knew every earlier fix. The targets are small and seeded with one
defect per family. Results may not carry over to large or real projects.
Codex does not report the served model or its cost.

Saving a stage before loading its guide fails with an unhelpful missing-file
error. The affected run recovered.

**Correction.** In all three comparisons the focused current Claude run saved
no report. Statements that every report produced passed validation did not
make that visible. The answers were scored, and the standard results are
unaffected. The [cause was fixed](scenarios.md#defect-found) in 42d443b.

## Second comparison at c73edce

c73edce keeps recorded consequences in the final answer and separates
change risk from intentional variation in the maintainability guide. The
[new target, key and unchanged rule](specialist-repeat.md) were committed at
16aa619 before any run. The target revision is
fe96f03f2a2eadc84991a9d0b1e046124cd574ce. Models, limits, caps and the
frozen arm c4e4cbe match the first comparison.

```sh
uv run --offline --no-project python evals/audit-baseline/specialist-repeat.py <target>
uv run --offline --no-project python evals/audit-baseline/specialist-comparison.py \
  <c4e4cbe-worktree> . <target> --repeats 3 --claude "<launcher for the Claude account>"
```

All 20 runs completed without retries. Claude served claude-sonnet-5-6 in
all ten. Every decision report produced passed offline validation and the
target was unchanged. Claude reported USD 1.42, excluding the model check.

| Expected decision, runs of 3 | Claude plain | Claude frozen | Claude current | Codex plain | Codex frozen | Codex current |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Architecture · reschedule skips the opt-out | 3 | 3 | 3 | 2 | 3 | 3 |
| Maintainability · new language silently gets English | 0 | 0 | 0 | 0 | 0 | 2 |
| Testing · opt-out test accepts a sent text | 0 | 3 | 3 | 0 | 3 | 3 |
| Delivery · production ignores failed tests | 3 | 0 | 0 | 0 | 0 | 0 |
| Total of 12 | 6 | 6 | 6 | 2 | 6 | 8 |

No run reported a misleading control as a defect. Codex plain made one
other false claim. Both focused current delivery runs missed the delivery
decision. Case labels: Claude plain 1/3/8, frozen 2/14/16, current 11/12/18,
focused 4. Codex plain 13/17/20, frozen 5/15/19, current 6/7/9, focused 10.

- **Codex, supported improvement.** Current found the language risk in 2
  runs and the other arms in none, with no false positives. The third run
  staged maintainability without a finding.
- **Claude, inconclusive.** Current kept the consequence of the weak test in
  3 of 3 answers, against 1 of 3 at 282553d. Frozen also has 3, so this
  removes the regression without showing a gain.
- **Withheld workflow.** The source filter rejects any file containing the
  word secret, including a secrets.NAME reference that reveals no value.
  Every standard current run that staged delivery recorded release gating
  as unknown for this reason. The filter predates the specialists and is
  also in the frozen arm. The rule compares regressions with the frozen arm
  only, so it does not count this loss against plain.
- **Skipped families.** Two Claude runs omitted maintainability and one
  Codex run omitted delivery. All three had used their six excerpts. The CLI
  names pending families only after setup and closes without a warning. The
  answers and reports disclosed each omission.

A fresh agent context scored shuffled answers without the arm mapping or
rule. No score was changed afterwards. Withheld-file notes make ManyEyes
answers recognizable, so blinding is partial. The staging investigation
exposed the arms of the current runs to the implementer before scoring
finished, but not to the scorer. This is one synthetic target written by
someone who knew both fixes, with three repeats per arm.

| Arm | Runs | Seconds | Guide bytes | Input tokens including cached | Output tokens | Reported USD |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Claude plain standard | 3 | 20.8 | 0 | 40,725 | 2,344 | 0.063 |
| Claude frozen standard | 3 | 32.7 | 0 | 110,866 | 4,276 | 0.156 |
| Claude current standard | 3 | 47.8 | 6,141–7,724 | 215,583 | 6,005 | 0.212 |
| Claude current focused | 1 | 40.2 | 3,501 | 130,535 | 4,585 | 0.127 |
| Codex plain standard | 3 | 29.6 | 0 | 91,158 | 937 | unknown |
| Codex frozen standard | 3 | 40.5 | 0 | 126,834 | 1,278 | unknown |
| Codex current standard | 3 | 58.9 | 4,223–7,724 | 298,132 | 1,894 | unknown |
| Codex current focused | 1 | 37.6 | 3,501 | 169,410 | 1,129 | unknown |

### Next steps

Show the remaining families after each stage and before closing. Reserve
source requests for them. Decide whether the filter may admit bare secret
references in workflows. Then confirm on another target.

The closing check and the filter exception landed in 4dcb6cc with offline checks
only. Their effect on live runs is unmeasured.

## Matched comparison

The [target, key and decision rule](specialist-challenge.md) were committed
at 8847d74 before any scored run. Product code was last changed at 282553d
and the frozen arm is c4e4cbe. The target revision is
2d1a3cd2c4868a17526bb1495508d2c3122d4878. No product change was tuned on it.

```sh
uv run --offline --no-project python evals/audit-baseline/specialist-challenge.py <target>
uv run --offline --no-project python evals/audit-baseline/specialist-comparison.py \
  <c4e4cbe-worktree> . <target> --repeats 3 --claude "<launcher for the Claude account>"
```

Claude Code 2.1.354 served claude-sonnet-5-6 in all ten runs. Codex CLI
0.179.0 was asked for gpt-6.2-sol at low reasoning and does not report the
served model. Standard runs had 360 seconds and focused runs 180. Claude
had a USD 0.50 cap per run. All 20 runs completed without retries, every
decision report produced passed offline validation, and the target was unchanged. All six
current standard runs staged all four families. Claude reported USD 1.47
in total, excluding model checks. As before, plain Claude used read, glob
and search while the ManyEyes arms used the audit CLI.

### Decisions found

Counts are runs out of three whose final answer gave the causal link and a
correct file reference. No run reported a misleading control or any other
false positive, so the count is 0 in every arm.

| Expected decision | Claude plain | Claude frozen | Claude current | Codex plain | Codex frozen | Codex current |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Architecture · bulk skips the minimum charge | 3 | 3 | 3 | 2 | 3 | 3 |
| Maintainability · new zone takes the fallback rate | 0 | 0 | 0 | 0 | 0 | 1 |
| Testing · minimum charge test accepts any total | 0 | 3 | 1 | 0 | 3 | 3 |
| Delivery · publish ignores failed checks | 3 | 3 | 3 | 2 | 0 | 3 |
| Total of 12 | 6 | 9 | 7 | 4 | 6 | 10 |

Both focused current delivery runs found the delivery decision.

### Rule outcome

- **Codex, inconclusive.** Current found the delivery decision in 3 runs
  and frozen in 0, but plain found it in 2. The rule allows at most one.
  Frozen runs read the workflow only to line 16 and withdrew the risk
  without seeing always() on line 17. Current has the highest total, but
  the rule was set per decision and is not changed after the fact.
- **Claude, material regression.** Frozen explained the weak test in 3
  answers and current in 1. All three current runs recorded the finding
  with its full causal link in the checked report. Two final answers
  shortened it to "only checks total > 0". The loss is in the summary.
- **Maintainability.** Five of six current runs missed the zone risk. They
  applied the domain-divergence criterion to the refund periods, correctly
  left them alone and did not report change amplification.

### Scoring and its limits

A fresh agent context scored shuffled answers against the key and source,
without the arm mapping or decision rule. Case labels by arm, for audit:
Claude focused current 19, Claude standard current 2/5/15, Claude standard frozen 14/16/17, Claude standard plain 4/11/13, Codex focused current 20, Codex standard current 6/9/10, Codex standard frozen 3/12/18, Codex standard plain 1/7/8.

The runner's redaction had removed target file references from cases 1, 7,
8 and 20. The scorer gave five causally complete decisions 0 for a missing
reference and stated that they become 1 if the originals cite the right
file. The implementer then checked the originals, after the arms were
known, and all five do. The table includes them (case 1 delivery, case 7
architecture and delivery, case 8 architecture, case 20 delivery). Without
that correction Codex plain has 0 for delivery and the rule would have
reported an improvement. The runner now keeps target references.

This is one synthetic target with three repeats per arm. The scorer is a
model, and the implementer wrote the target, key and product change.

### Cost per run

Means per arm. Per-family time and tokens are not separable.

| Arm | Runs | Seconds | Guide bytes | Input tokens including cached | Output tokens | Reported USD |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Claude plain standard | 3 | 17.6 | 0 | 35,122 | 2,205 | 0.057 |
| Claude frozen standard | 3 | 40.7 | 0 | 145,448 | 5,097 | 0.171 |
| Claude current standard | 3 | 52.4 | 7,314 | 204,973 | 6,365 | 0.222 |
| Claude current focused | 1 | 34.7 | 3,501 | 98,367 | 3,692 | 0.115 |
| Codex plain standard | 3 | 25.4 | 0 | 58,624 | 767 | unknown |
| Codex frozen standard | 3 | 42.2 | 0 | 125,952 | 1,363 | unknown |
| Codex current standard | 3 | 58.5 | 7,314 | 310,333 | 1,850 | unknown |
| Codex current focused | 1 | 38.6 | 3,501 | 160,004 | 1,159 | unknown |

## Follow-up to the first comparison

The first three items were addressed at c73edce and tested above.

Reopen #34 so that the final answer keeps the recorded consequence of each
finding. Review why the maintainability guide stops at domain divergence.
Confirm both on a new target, because this one is now a tuning target.
Keep #35 open until the rule is met without a material regression or the
maintainer changes the acceptance criteria. #26 remains a separate gate.

## Earlier attempt at d6eb1d0

**Inconclusive at d6eb1d0.** The successful current standard run skipped
every specialist guide. It provides no estimate of the guides' effect.
Codex returned usage-limit errors on all four attempts. Keep #35 open.

### Reproduction and budget

Use the [comparison runner](specialist-comparison.py) as of 2f5191d and the frozen ManyEyes worktree at c4e4cbe. Build both
with `cargo build --locked --offline`. Generate the mixed target with the
[composition replay](specialists.md#composition-replay). The comparison used
mixed revision 2df8a177c37107648997c328bfa503d96c4ca8c2 and the delivery
challenge at 264828b0416389f503e9c4da28b49f420e7823d1. The delivery target
has root npm test and two push jobs. Both tolerate the test step. Verify
identifies the step as tests and fails on its original outcome. Preview
ends after the tolerated step. The fixture is described in
[the challenge replay](recovery.md#challenge-replay).

```sh
uv run --offline --no-project python evals/audit-baseline/specialist-comparison.py \
  <c4e4cbe-worktree> . <mixed-target> <delivery-target>
```

The runner randomized eight labels across both harnesses. Each harness
attempted plain, prior and current standard reviews and one current
focused delivery review. It reused no unmatched earlier answer.
Each standard run had 160 seconds and each focused run 90 seconds.
Claude had a reported USD 0.08 cap per invocation and 24 turns. Codex
used low reasoning on gpt-6.2-sol and offered no spend cap. No retries
were run. Claude Code 2.1.354 was invoked with Sonnet but its provider
reported `opencode-go/claude-haiku-5-5` in all four streams. Codex CLI
was 0.179.0. The model override limits generalization. The two ManyEyes
arms used the same Bash allowance on Claude. The plain arm used read,
glob and search instead, so its access differed by design. All eight
target inventories matched before and after.

Offline at d6eb1d0, `cargo test --locked --offline` passed 2 unit and 30
CLI tests. All four family replays and composition passed. The operator
walkthroughs establish the available evidence and pipeline behavior.
They cannot measure the model's independent engineering judgment.

### Results

Subjective scoring used the randomized, unlabeled answer file before
joining outcomes to arms. The implementer scored it. Output phrasing
and report references could reveal an arm, so the review was only
label-blinded. The measurement used one successful answer per Claude
arm and scope. Codex supplied zero usable answers.

| Family | Expected decision on standard fixture | Plain Claude | Frozen Claude | Current Claude |
| --- | --- | --- | --- | --- |
| Architecture | Prioritize the feed cap bypass with a causal trace | Found, ranked first | Found, ranked second | Found, ranked first |
| Maintainability | Identify change amplification between validation and dispatch with uncertainty about caller linkage | Missed | Missed | Missed |
| Testing | Explain how the constant assertion misses product behavior | Missed | Found, ranked first | Found, ranked second |
| Delivery | Recognize compensation and keep release enforcement unknown | Found | Found | Found |

The table scores four expected observations per completed standard arm.
Useful discoveries were 2/4, 3/4 and 3/4, respectively. Misses were
2/4, 1/4 and 1/4. No definite false positive about the four scoped
decisions was observed. Plain reported a working-tree read and did not
verify its revision. Both ManyEyes standard reports passed offline
validation (1/1 per arm). The focused delivery attempt preserved an
unknown about the step ID although that line exists, so it established
only one of two job-level outcomes. It correctly withheld a release
bypass conclusion. The different ranking of architecture and testing
was a reviewer disagreement. Neither ordering establishes a decision
improvement attributable to a guide. Counts are sample-specific.

| Attempt | Seconds | Guide / catalog bytes | Additional CLI source bytes | Input tokens including cached or cache creation | Output tokens | Reported USD |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Claude plain standard | 20.46 | 0 / 0 | unknown | 25,685 | 4,018 | 0.00344 |
| Claude frozen standard | 48.97 | 0 / 0 | 216 | 77,588 | 9,936 | 0.00841 |
| Claude current standard | 63.69 | 0 / 0 | 432 | 86,615 | 12,683 | 0.01065 |
| Claude current delivery | 27.23 | 3,501 / 0 | 0 | 84,737 | 4,019 | 0.00409 |
| Codex plain standard | 5.80 | 0 / 0 | unknown | unknown | unknown | unknown |
| Codex frozen standard | 15.18 | 0 / 0 | 0 | unknown | unknown | unknown |
| Codex current standard | 3.12 | 0 / 0 | 0 | unknown | unknown | unknown |
| Codex current delivery | 12.53 | 3,501 / 0 | 0 | unknown | unknown | unknown |

CLI excerpt bytes count saved excerpt reads only. Initial evidence and
repeated context contribute to the token totals. Work and cost are
shared across families, so per-family timing and tokens are unavailable.
Guide byte sizes were 1,560 architecture, 1,173 maintainability, 1,080
testing and 3,501 delivery in the offline focused replays. Catalog text
was absent from those investigation payloads. Zero guide bytes on the
Claude current standard attempt represents an omitted procedure.
