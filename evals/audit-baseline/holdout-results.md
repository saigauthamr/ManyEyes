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
