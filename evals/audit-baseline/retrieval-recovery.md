# Retrieval recovery after the first holdout

Offline work for [#36](https://github.com/saigauthamr/ManyEyes/issues/36) to
[#40](https://github.com/saigauthamr/ManyEyes/issues/40). No paid model ran.
The [holdout scores](holdout-results.md) are unchanged and v0.1 remains
unreleased. Baseline: product b16807b, unchanged at 8bd28d7. Tested revision:
3a09158.

## Diagnosis

A failure analysis of the saved runs put 70 of 86 missed decisions before the
agent had the evidence. The other 16 had relevant evidence on screen, and 9 of
those are uncertain. No finding was lost in validation or synthesis. The
implementer made these classifications after unblinding. The full analysis
stays private because it refers to withheld answer keys.

| Cause | Change |
| --- | --- |
| Search read 32 files in path order | Search reads every eligible file and states its coverage |
| Agents saw only paths named by setup | File lists, path filters and related files |
| Setup samples followed path order | Samples chosen by relevance, directory and size |
| Most output was packaging | Numbered source lines, short stage receipts, shared guides printed once |
| Quotes with tabs were rejected | Quotations are checked separately from prose, and errors name the citation |

The [decision record](../../docs/adr/0008-repository-wide-retrieval.md)
explains the components and what stayed the same.

## Retrieval, 43 saved searches

Each search ran again on the same pinned revisions. The reference is a
separate Python port of the source filter in
[retrieval-replay.py](retrieval-replay.py).

| | Before | After |
| --- | ---: | ---: |
| Complete, with matches | 18 | 33 |
| Partial | 7 | 0 |
| Empty although eligible matches exist | 8 | 0 |
| Correctly empty | 10 | 10 |
| Searchable files, TypeScript and Rust | 32 and 32 | 336 and 257 |
| Median time | 370 ms | 44 ms |

All 43 results equal the reference line for line. The diagnosis counted 20
complete and 15 partial because it compared with every committed line,
including those outside the readable scope.

For 9 of the 22 key decisions no cited file was inside the old search window.
Now every decision has at least one searchable cited file, and 18 have all of
them.

**The false finding.** Searching for the method name that was on screen in
both runs now returns the code that contradicts it. The old search returned
only the calling line. This shows the evidence can be found, not that an agent
will look for it.

**Scale.** On a synthetic repository with 6,000 small files and 300 MiB of
source, a search took 2.8 seconds, reported itself incomplete and named the 46
files past the local limit. Narrowed searches completed.

## Context, 12 saved full audits

The same requests, guides and findings were replayed on both builds.

| Printed bytes | Before | After | Less |
| --- | ---: | ---: | ---: |
| Setup | 426,678 | 239,814 | 44% |
| Guides | 140,532 | 115,728 | 18% |
| Searches | 36,457 | 25,352 | 30% |
| Reads | 994,256 | 222,109 | 78% |
| Stage receipts | 143,988 | 30,095 | 79% |
| Final report | 113,343 | 91,785 | 19% |
| **Total** | **1,855,254** | **724,883** | **61%** |

- All verdicts are the same on both builds.
- Across all 102 saved reads, every source line shown before is still shown.
  Source is 80% of read output, up from 18%. For searches it is 33%, up from 7%.
- Setup prints 25 KB on the Rust project and 14 KB on the TypeScript one,
  down from 43 KB and 28 KB.
- These are bytes, not tokens. A real audit may ask for different things.

## Checks

2 unit tests, 50 CLI tests and all five specialist replays pass. The new
fixtures cover name order, nested packages, large and generated files,
duplicate names, a control in another directory, true absence, hidden content,
hostile text, combined requests, forged source blocks and quotations. One old
test expected 16 matches per search and was replaced. Other old tests now read
the saved record instead of printed JSON.

## Remaining limits

- **Unreadable by rule:** file types such as `.vue`, `.sh` and `.ron`, hidden
  paths, names with spaces or brackets, files over 1 MiB and flagged lines.
  Searches count them. 8 of 118 cited key locations are affected.
- **Callers:** imports are parsed for JavaScript and TypeScript only. Other
  languages get name matches, labelled as inferred.
- **Allowance:** twelve requests may still be too few. It is now logged, not
  changed.
- **Not addressed:** reasoning, narrow criteria, fixed stages, and `confirmed`
  findings whose deciding value was never traced.
- **Unknown:** whether agents use the new options, and whether they then find
  more.

## Next experiment, awaiting approval

The offline evidence justifies one small paid run. It asks whether fixing
retrieval alone recovers findings.

- **Runs:** 8 ManyEyes standard audits. Both used holdouts, two repeats, Claude
  Sonnet 5.6 and Codex, with the holdout's prompts, limits and allowance.
- **Scoring:** a fresh blind scorer gets the new answers mixed with the saved
  ManyEyes and plain answers, using the same keys.
- **Cost:** about USD 2 on Claude at the earlier mean of USD 0.48, capped at
  USD 1.00 per run and USD 4.10 in total with a model check. Codex reports no
  cost.
- **Stop** if the served model is wrong, if any of the first two runs cannot
  close or validate, or at the cost ceiling. No product change between runs.
- **Read the result:** if ManyEyes reaches plain's 6 and 4 of 44, keep the
  architecture and improve guidance. If more key evidence is shown but findings
  do not rise, test reasoning next. If evidence shown does not rise, agents are
  not using the tools.

Both used holdouts are now development subjects. They cannot support a release
decision. That needs new, unseen repositories.
