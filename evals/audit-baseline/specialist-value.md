# Specialist value comparison

**No supported improvement at 282553d, with one material regression on
Claude.** Codex is inconclusive. Keep #35 open. The earlier
[Haiku attempt](#earlier-attempt-at-d6eb1d0) is kept below.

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

## Follow-up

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
