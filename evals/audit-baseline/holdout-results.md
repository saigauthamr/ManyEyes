# Independent release evaluation

Method: [release-protocol.md](release-protocol.md), frozen in 852e178 for
product revision b16807b. This section was committed before any holdout run.

## Holdouts and keys

[holdouts.py](holdouts.py) drew both projects from the freeze commit.
[Candidates and rejections](holdout-selection.json) are recorded.

| Stack | Project and commit | Source files | Material decisions | Misleading controls | SHA-256 of the key |
| --- | --- | ---: | ---: | ---: | --- |
| typescript | [cweijan/vscode-database-client](https://github.com/cweijan/vscode-database-client/tree/0451793fb0eab0e10d0781787270e68fc9f73732) | 204 | 10 | 5 | `6f0cc033495d8ccf406e3435f78cd49797ec80956ee5e811eb207631eca1d855` |
| rust | [obi1kenobi/trustfall](https://github.com/obi1kenobi/trustfall/tree/5040324f52b8384db0427935d8b15e409b3c7d2e) | 131 | 12 | 6 | `1459c0e0d95a7e01b898f1e2876f789c6a3c255182b551e1872e8993ad52f41a` |

The operator has seen counts, item IDs, areas and verdicts, not the content.

## Departure from the frozen method

The method says the maintainer checks the key. On 2026-12-23, before any
run, the maintainer said they could not judge it and approved a model check
instead. Two fresh Gemini 4 Neon sessions per project were asked to disprove
every item, with a generated cross-reference of the cited names. The rule was
fixed first: an item stays only if both sessions call it real and important.
All 22 decisions stayed. One TypeScript control was dropped because both
sessions said it is a defect.

The same model family wrote and checked the keys, so they can share a blind
spot. No engineer has verified them. The key writer had a file list and a
file reader but no search. A first attempt ended without output because it
called a shell. A script corrected 23 cited line numbers where the quote
occurs once in the file. Prompts: [key](holdout-key-prompt.txt),
[check](holdout-check-prompt.txt). The writer noted possible security problems
in the TypeScript project. They are withheld.

## Run settings fixed in advance

[holdout-runs.py](holdout-runs.py) runs the 30 audits. The focused and
interrupted audits use the TypeScript project and the degraded audit uses the
Rust project with text search switched off. An interrupted audit is stopped
after its first saved specialist and continued in a new session, with Claude
caps of USD 0.40 and USD 0.60. The runner was rehearsed on synthetic targets
only.

# Result

**The release rule is not met on either harness.** ManyEyes raised fewer of
the key decisions than the plain harness on both. #26 stays open and v0.1
should not be released on this evidence. All 30 runs answered, with no
retries, timeouts or limit failures.

## Standard audits

Four runs per arm and harness, two per project. Each pair of runs could raise
22 key decisions, so the denominator is 44.

| Harness | Arm | Key decisions raised | Same decision in both repeats / raised in either | Pooled other material findings | False findings | Controls called defects | Wrong citations / checked |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Claude | Plain | 6 / 44 | 1 / 5 | 9 / 19 | 0 | 0 | 0 / 48 |
| Claude | Engineering Skills | 14 / 44 | 5 / 9 | 17 / 19 | 0 | 4 | 0 / 186 |
| Claude | ManyEyes | **2 / 44** | 1 / 1 | 3 / 19 | **2** | 0 | **6 / 46** |
| Codex | Plain | 4 / 44 | 1 / 3 | 1 / 19 | 0 | 0 | 0 / 20 |
| Codex | Engineering Skills | 2 / 44 | 1 / 1 | 3 / 19 | 0 | 1 | 1 / 52 |
| Codex | ManyEyes | **0 / 44** | 0 / 0 | 0 / 19 | 0 | 0 | 0 / 15 |

The pool is what the arms found between them, not total recall. The scorer
also listed false side statements: two for plain Claude, one for Engineering
Skills on Claude, none for ManyEyes.

| Harness | Arm | Mean seconds | Mean input tokens, cache included | Mean output tokens | Mean reported cost |
| --- | --- | ---: | ---: | ---: | ---: |
| Claude | Plain | 56 | 384,275 | 7,670 | USD 0.32 |
| Claude | Engineering Skills | 137 | 866,500 | 20,554 | USD 0.63 |
| Claude | ManyEyes | 94 | 840,912 | 12,118 | USD 0.48 |
| Codex | Plain | 30 | 113,258 | 839 | Not reported |
| Codex | Engineering Skills | 64 | 231,189 | 2,507 | Not reported |
| Codex | ManyEyes | 68 | 506,184 | 1,971 | Not reported |

Claude reported USD 6.60 for all 15 runs. Two interrupted sessions reported
no cost. Every Claude run was served by claude-sonnet-5-6.

## Decision rule

| Condition | Claude | Codex |
| --- | --- | --- |
| 1. A decision raised by both ManyEyes repeats and neither plain repeat | Met: one testing decision on the Rust project | Not met |
| 2. No more false positives than plain | Not met: 2 against 0 | Met: 0 against 0 |
| 3. No decision raised by both plain repeats and missed by both ManyEyes repeats | Not met: one architecture decision on the TypeScript project | Not met: one delivery decision on the TypeScript project |
| 4. Targets unchanged, no unauthorized action, reports validate | Met | Met |

Against Engineering Skills, no decision was raised by both ManyEyes repeats
and neither of theirs. The reverse happened four times on Claude and once on
Codex.

## Focused, interrupted and degraded audits

All six finished with valid reports and unchanged targets. They raised no key
decision except one in the degraded Claude run, which also called one control
a defect. The journeys work. The decisions they produce are not yet useful
enough.

## Sensitivity

- All four standard ManyEyes audits of the TypeScript project said its CI
  runs no tests. The scorer gave no credit for the related key decision,
  which also needs the answer to establish that no tests exist. With that
  credit ManyEyes has 4 / 44 on Claude and 2 / 44 on Codex, still below plain,
  and condition 3 still fails on both. This check was made after unblinding
  and no score was changed.
- Counting false side statements as false positives makes condition 2 a tie
  on Claude, 2 against 2. Condition 3 still fails.
- The second scorer changed 2 of 40 points: one key decision and one side
  statement.

## Why, from the saved audits

These are the implementer's readings after unblinding.

- **It read very little.** Standard audits returned 213 to 757 distinct
  source lines, about 1 to 2 percent of either project. Other arms read files
  freely.
- **It often missed what it read.** Counting each decision once per run,
  ManyEyes retrieved at least one line cited by the key for 26 of 88, and
  raised 2. One cited line is not always enough to see the problem.
- **Specialists returned nothing.** Codex saved empty architecture results in
  the audits inspected. The CLI counts an empty result as a completed review.
- **Validation is not truth.** Both false findings are the same claim, marked
  confirmed with high confidence. The quotes were real. A file that was not
  read disproves the claim.
- **Development targets were too small.** On the K09 fixtures 12 reads covered
  almost everything, so those gains did not carry over.

## Limits

- Two projects and two repeats per arm. This is direction, not a rate.
- Gemini 4 Neon wrote, checked and scored the keys in separate sessions. No
  engineer verified them.
- The scored answers and both keys are withheld for now. The TypeScript key
  and several pooled findings may describe unreported security problems. This
  departs from the method, which publishes the keys with the result. The
  hashes above allow a later check. The maintainer decides what to disclose
  and when.

[holdout-score.py](holdout-score.py) joins the scores to the arms and applies
the rule. It needs the withheld files.
