# Discovery variant, offline evidence

[Issue #41](https://github.com/saigauthamr/ManyEyes/issues/41), 23 December 2026.
Baseline `1e52ac0`, candidate product code `e4a77a0`. No model runs, scoring or
holdout audits. These checks cover navigation and output. They say nothing
about whether agents will find more problems.

## Reproduced on the baseline

| Request | Result on `1e52ac0` |
| --- | --- |
| Search with a read, search with a file list, list with related files, two lists | Refused by the option parser |
| The same read twice in one command | Saved once, but logged and admitted as two requests |
| `--files --in <directory>` | `--in` ignored without notice, whole repository listed |
| Setup | Up to four decision lines from each of 16 files chosen without a question |

## Changes

| Commit | Change |
| --- | --- |
| `96665bc` | Up to eight searches, reads, file lists and related files in one command. The whole command is checked before anything is read. Each distinct paid request counts once and lists stay free. `--guide`, `--record` and setup options stay separate, and refusals explain what to do. |
| `b2d7c96` | A [project map](../../docs/adr/0009-project-map.md) of paths and counts replaces chosen decision lines. Test lines print only with a detected lead. |
| `e4a77a0` | Each guide opens with one broad question and lists searches and reads already made in the audit. |

The content filter, readable scope, twelve-request allowance, two-request stage
reservation, specialist criteria, verdict rules and report code are unchanged.

## Scripted journeys

[discovery-replay.py](discovery-replay.py) runs the same steps on both builds:
three sets of directory names, each with a real bypass, a contrary control in
another directory and a clean case. Each project has 440 files. The script
tries combined commands first and sends the parts separately if refused.

| Total of 9 journeys | Baseline | Candidate |
| --- | ---: | ---: |
| Commands | 108 | 54 |
| Refused | 18 | 0 |
| Paid requests | 36 | 36 |
| Setup bytes | 101,511 | 67,044 |
| Source lines chosen by setup | 576 | 0 |
| Guide bytes | 20,070 | 26,145 |
| Search, read and list bytes | 16,761 | 13,134 |
| Record and report bytes | 27,637 | 25,525 |
| **All printed bytes** | **165,979** | **131,848** |
| Relevant files or names absent from setup | 3 | 9 |
| Caller, operation and control all read | 9 | 9 |
| Valid report, target unchanged | 9 | 9 |

Without attempts to combine, the baseline needs 90 commands. Setup on this
repository fell from 24,886 to 20,378 bytes. These are bytes, not tokens.

## Checks

`cargo test --locked --offline` passes 2 unit and 55 CLI tests, and all five
[specialist replays](specialist-replay.py) pass. New tests cover mixed and
repeated requests, 13 refused combinations that read and change nothing, a spent
allowance, hidden lines, a killed command, output size, a map that ignores name
order, and discovery beyond setup in renamed projects with a real problem and a
clean case. Clippy reports the same 15 warnings on both builds with Rust 1.99.
Rust 1.88, the oldest supported version, was not tested.

One old test for the behavior sample was replaced. An assertion that delivery
audits lack that sample was removed, because every focus now prints the map.

## Limits

- The script knows what to search for. Agents may still not search broadly.
- In 6 of 9 baseline journeys the old sample happened to show a relevant file
  or name. The map no longer gives such chance hints. This could lower results
  if agents relied on them.
- Guides print more: about 680 bytes for each load here, more once earlier
  results are listed.
- Unleaded test lines are now on disk only, so testing reviews may need an
  extra request.
- Entry points and components are guesses from names and four manifest types.
  Imports are still parsed for JavaScript and TypeScript only.
- Eight full excerpts can print over 100 KB, as before. Some harnesses cut long
  output.
- Repeating a request from an earlier command is free in the count, but is still
  refused once the allowance is spent.
- In `requests.jsonl`, `charged` now counts new saved requests, so it is 0 for a
  refused command. `asked` holds the number of each kind.
- Checkpoints and reports from earlier builds need a fresh audit. The candidate
  says so. The saved holdout searches were not replayed.

## Reproduce

```bash
cargo test --locked --offline
for f in architecture maintainability testing delivery composition; do
  python3 evals/audit-baseline/specialist-replay.py target/debug/manyeyes "$f"
done
python3 evals/audit-baseline/discovery-replay.py <build of 1e52ac0> target/debug/manyeyes
```
