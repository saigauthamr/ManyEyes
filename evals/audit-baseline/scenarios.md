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

## Still open

- A04 was exercised by declining. A partial selection was not.
- Codex was not repeated on these revisions.
