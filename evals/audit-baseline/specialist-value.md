# Specialist value comparison

**Inconclusive at d6eb1d0.** The successful current standard run skipped
every specialist guide. It provides no estimate of the guides' effect.
Codex returned usage-limit errors on all four attempts. Keep #35 open.

## Reproduction and budget

Use the retained [comparison runner](specialist-comparison.py) from the
current checkout and the frozen ManyEyes worktree at c4e4cbe. Build both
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

## Results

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

## Follow-up

Keep the four guides and evidence plumbing available. #34 was reopened
for the skipped guides. A later standard Claude run at 282553d
[staged all four families](specialists.md#claude-composition-replay).
That run had no matched prior or plain arm and followed changes made on
the same fixture, so it is excluded from the results above and supports
no claim about guide value. When Codex usage is available and
additional live spend is approved, repeat the bounded comparison with
resolved model identities and a scorer who has not seen the arm mapping.
Keep #35 open until a supported decision improvement is reproducible or
the maintainer explicitly changes the acceptance criteria. #26 remains
a separate holdout gate.
