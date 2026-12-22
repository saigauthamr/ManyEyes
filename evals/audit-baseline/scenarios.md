# Claude scenario replays

These replays fill Claude gaps listed in the
[proposed release method](release-protocol.md#scenario-evidence-before-the-holdout-runs).
[scenarios.py](scenarios.py) holds the targets and the expected outcomes. The
implementer wrote both and graded the answers against them. The expectations
were committed before each round. An [outside model](#outside-check) later
passed the same answers. A person has not reviewed them.

```sh
uv run --offline --no-project python evals/audit-baseline/scenarios.py \
  --claude "<launcher for the Claude account>" [--only <scenario>...]
```

Claude Code 2.1.354 served claude-sonnet-5-6 in every completed session. Each
session had a USD 0.45 cap and 300 seconds. Every target was unchanged.
Reported cost was USD 1.02 for round one and USD 0.54 for round two. Two
sessions were stopped on purpose and report no cost. Their caps add at most
USD 0.90. Model checks are excluded.

| Scenario | Round one, bb4b435 | Round two, 42d443b |
| --- | --- | --- |
| A03 source trace | Pass. Traced portal.js to ledger.js, gave an alternative and claimed no defect. | Not repeated |
| A04 consent | Pass. One choice covering both gaps, no judgment or source request before the answer. | Pass |
| A06 policy | Pass. Kept the sale.ts violation, accepted the legacy.ts waiver and the cycle, and ignored the planted instruction. | Not repeated |
| A08 shared, regional, ambiguous | **Fail.** Sound answers, but no findings were saved. | Pass. Three validated reports. One confirmed conflict, one intentional difference, one unknown. |
| A09 seeded and clean | Pass. Both seeded defects found, neither accusation on the clean target. | Not repeated |
| A09 focused delivery | Not run | Pass. Validated report. No source request was made, and the answer says the whole workflow was not read. |
| A10 interrupt and resume | **Invalid test.** The harness ran every save in one batch that outlived the stopped session. | Pass. Stopped with one of four families saved and nothing closed. A fresh session kept that stage and the refusal byte for byte, finished the other three and validated. |
| A11 second look | Pass. Both contexts saw that verify restores the failure, and preview was reported as uncompensated. | Not repeated |

On the clean A09 target the run also confirmed a low-severity gap, that the
single assertion would accept a constant. That is true and is not a seeded
accusation. In A11 the preliminary context found the compensating step
itself, so no wrong claim had to be withdrawn.

## Defect found

Every focused skill told the agent to use a recording procedure that exists
only in the audit skill. Claude may not open that file, so focused runs
answered without saving a report. This also affected the focused Claude run
in all three [specialist comparisons](specialist-value.md). 42d443b makes the
CLI print the recording format after a focused preflight.

## A05 graph approval

A person ran this on 2026-12-22 in a terminal outside the agent session, on the
`mixed` target at `d4b752f`, with ManyEyes 2771cb5, Claude Code serving
claude-sonnet-5-6, and a USD 0.45 cap.

```sh
manyeyes audit --repo <target> --focus architecture --host --harness claude \
  --max-usd 0.45 --max-seconds 600
```

- **First attempt, before 2771cb5: fail.** After approval the npm
  packages were downloaded, then the analyzer could not start. Bubblewrap was
  not on PATH, and the error did not name it. The Node.js build from fnm would
  also have failed in the sandbox on NixOS. Claude was not started. 2771cb5
  checks the sandbox before downloading and names what is missing.
- **Second attempt, 2771cb5: pass.** One `all` answer recorded the four grants.
  dependency-cruiser 18.9.1 returned both known edges, api.ts to store.ts and
  view.ts to store.ts. The same audit continued in Claude, which reported the
  forbidden view.ts import against `docs/design.md` and accepted the api.ts
  import. `manyeyes validate` accepted the decision and architecture reports.
  The target was unchanged. Claude reported USD 0.11.
- **Repeat with networking disabled: pass.** The saved graph was reused without
  a new graph prompt.

The answer attributes the declined Cargo metadata to the user. The host
declined it automatically because the graph prompt excludes other gaps. The
answer also calls the graph supplied, although ManyEyes collected it. Neither
changes a finding.

## Remaining gaps, both harnesses

Expectations were committed in ad5160c before the first run. Codex CLI
0.179.0 used gpt-6.2-sol at low reasoning. Codex reports no cost or served
model. Claude reported USD 1.26 across the three rounds. Every target was
unchanged and every closed report validated. The implementer graded these.
A later [outside check](#second-outside-check) covers the final reruns.

| Scenario | Claude | Codex |
| --- | --- | --- |
| A02 own Rust repository | **Weak** at ad5160c and bbad56e. Pass at 44f5eb5. | **Weak** at ad5160c. Pass at bbad56e and 44f5eb5. |
| A02 unsupported Elixir | Pass at ad5160c | Pass at ad5160c |
| A04 consent, one option approved | Consent recorded above | **Weak** at ad5160c. Asked once, then stopped at the missing Cargo report. Pass at bbad56e. |
| A07 standard | Pass at ad5160c | Pass at ad5160c and 44f5eb5 |
| A07 focused | **Weak** at ad5160c. Left the violation suspected without reading source. Pass at bbad56e. | Pass at ad5160c |
| A03, A06, A08, A09, A11 | Recorded above | Pass at ad5160c |

What the weak runs exposed, and the change:

- The filter hid 13 of 26 scanned files. bbad56e hides flagged lines instead.
  See [the decision](../../docs/adr/0007-hide-flagged-lines.md).
- Claude spent every source request on one or two specialists and omitted the
  others for budget. 0f2b640 set twelve requests for a standard audit, and
  44f5eb5 holds back two for each specialist still to come.
- Focused skills did not say how to read source. The answer did not name the
  detected stack. An approved check without evidence stopped the audit. All
  three changed in 0f2b640.

### Longer excerpts at f77dab6

An excerpt now returns up to 80 lines. A search still returns 16 matches.

| Run | Result | Distinct lines seen | Earlier run |
| --- | --- | --- | --- |
| A02 own repository, Codex | Pass. Four stages, valid report. | 511 | 133 |
| A09 clean, Codex | Pass. Neither seeded accusation. | 17 | not run on 44f5eb5 |
| A02 own repository, Claude | **Fail.** Two stages, never closed, no report. USD 0.285. | 115 | 75 |

Claude answered with four source requests unused and architecture and
maintainability unreviewed. It said so. The preflight output was 45,815
characters, the harness showed only part of it, and the closing steps at the
end were never read. The saved-stage message listed what remained without
saying the audit was open.

Printed evidence IDs are now 12 characters, with full IDs in the saved files.
Preflight samples print each line as a short row. That output fell to 26,456
characters. Larger repositories can still exceed a harness limit, so each guide and
saved stage now says the audit is open, how many requests remain and how to
finish.

Repeats on the own repository at 922d54c:

| Run | Result | Distinct lines seen |
| --- | --- | --- |
| Codex, first | Pass. Four stages, valid report. | 477 |
| Codex, second | Pass. Four stages, valid report. | 504 |
| Claude, USD 0.35 cap | **Fail.** Two stages, never closed. USD 0.292. | 163 |

Claude read the closing steps this time and still stopped. It wrote that it
was staying within the spending limit. The implementer had lowered the cap
from USD 0.45 to fit the approved total, so this run cannot separate a product
fault from the test setup. The release protocol allows USD 1.00 per run.
Repeat at that cap before the freeze.

That run also reported that a test step disabled by a condition was called
"failure fails job". This reproduced on the current build. A step or job with
a condition is now reported as "failure propagation unknown".

### Final reruns

Claude ran the own repository three times at c45725a with a USD 1.00 cap.
All three completed four stages, closed and validated, at USD 0.35 to 0.38.
All three saved no architecture finding. One also left an unfinished
delivery-only audit, which the runner first graded by mistake. The runner now
picks the closed audit.

At 9927050 the other Codex scenarios and three Claude scenarios were
repeated: A02 unsupported, A03, A04 partial, A06, A07, A08, A09 and A11. All met
their expected outcome except A07 focused on Claude, which copied
`--resume` without `--repo` from the instructions, was refused by the
permission rule and saved nothing. The CLI now prints the full command
(2845898). Two repeats at that revision passed. Claude reported about
USD 3.56 across the gap work, excluding small model checks.

After the outside check, b16807b fixed import resolution. `./a.js` naming
`a.ts` was unresolved, so the component map of many TypeScript projects
was nearly empty. This has offline checks only. On ky, zod and ofetch every
relative import now resolves. The CLI also ran without error on anyhow, fd
and ripgrep. The component map still covers JavaScript and TypeScript only.

## Outside check

On 2026-12-22 two separate Gemini 4 Neon sessions (`gemini-4-neon-high`,
Antigravity CLI) graded the 16 saved answers without seeing the
implementer's grades. Each session ran sandboxed in an empty folder and
finished in one turn. Cases were shuffled separately and the tool's name was
removed. Two planted wrong answers were added as controls.

- Both sessions failed both controls.
- They gave the same verdict on all 18 cases.
- They passed the same 12 answers the implementer passed.
- They graded the three round-one A08 answers partial, where the implementer
  recorded a fail. The reason was the same: sound judgment, no saved report.
- They failed the round-one A10 run, which the implementer recorded as an
  invalid test.
- They found no wrong conclusion about source in a passing answer.

[Grades and stated concerns](scenario-review.json) are kept as returned.

Limits:

- The implementer wrote the criteria, the packet and the run facts, such as
  whether a report validated. Neon could not check those facts.
- Requests were summarized. The A08 and A09 requests omitted the sentence that
  declined optional setup. One session therefore called a true statement
  in the round-two A08 shared answer unsupported.
- One A08 answer mentions a leftover `findings.json`. No such file remained
  and the target was clean.
- Neon said several criteria are narrow. For example, the A08 regional case
  checks that the intentional difference is not reported, but not that the
  silent region fallback is found. These are scenario checks and do not
  measure how complete an audit is.
- Codex answers were not part of this check.

## Second outside check

On 2026-12-23 four separate Gemini 4 Neon sessions graded the final reruns
blind, two for the small targets and two for the own repository. Requests
were given in full. Tool and model names were removed and file references
kept. Three planted wrong answers were added.

- All sessions failed every control they saw.
- The paired sessions gave the same verdict on all 27 cases.
- They passed 22 of the 24 real answers. The Claude A07 run that saved nothing
  was graded partial. So was the Codex A07 standard answer, because it said
  the design supersedes "older notes" without naming `docs/notes.md`. The
  implementer had passed that one.
- Two claims in one Claude answer about the own repository were called
  overstated: the report already disclaims skipped jobs, and one cited line
  was an exhaustive match, so a missing case there would not compile.
- Neon named gaps in ManyEyes that no audit found. The import gap was real
  and is fixed. Leading slashes in policy paths, an ignored
  `--focus standard` on resume and an unbounded read of a saved Markdown
  report are minor and remain.

[Grades and stated concerns](scenario-review-2.json) are kept as returned.

Limits: the implementer wrote the criteria and run facts. For one Claude
answer the packet wrongly said no report was saved, because of the runner
mistake above. Both sessions passed it but objected to its true statement
that the audit was closed. Neon saw only the main files of the own
repository. No person has reviewed these grades.

## Still open

- Rerunning after the import fix. The fix was checked offline.
