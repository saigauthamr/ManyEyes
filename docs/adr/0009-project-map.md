# 0009 Start from a project map, not chosen source lines

Status: proposed, for the experiment in #41

Setup printed up to four decision lines from each of 16 files. The files were
picked by size and directory, without a question in mind. In the retrieval
recovery experiment most direct reads still went to files that setup had
named, so the sample steered the investigation.

## Decision

Replace the behavior sample with a map of paths and counts: components found
by manifest, likely entry points, test directories, workflows, the ownership
file and the main directories. Print a fixed number of rows for each part,
count the rest, and name the free command that lists them. Larger components
come first, so names decide order only between equals. State what cannot be
read.

Print test lines only when a parser found a lead, such as a possible
self-comparison. Other sampled test lines stay in `quality.json`. Workflow
control lines, test command chains, runtime declarations, policy evidence and
the JS/TS import map are printed as before.

Every focus prints the map. It uses one activity, as the behavior sample did.

## Consequences

- The map reads names and package manifests. A role taken from a name is a
  guess, and the output says so.
- Agents see less source before their first request. Whether they then choose
  better source is unknown until a paid run tests it.
- `behavior.json` is replaced by `map.json`. Checkpoints and finished reports
  from earlier builds need a fresh audit, as after any procedure change.
