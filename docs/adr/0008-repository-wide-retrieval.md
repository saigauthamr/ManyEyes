# 0008 Search every eligible file and limit only the response

Status: accepted. [0009](0009-project-map.md) proposes replacing the behavior sample.

One set of limits controlled both what a search read and what it returned.
Search stopped after 32 eligible files in path order. In the first holdout
this hid most of both projects, and an empty result looked like absence.

## Decision

Read every eligible committed file for each search, up to 1 MiB per file and
256 MiB per request. Limit the response separately, to pages of 40 matches,
80 lines and 6,000 bytes of matching text. A few matches from every file come before the rest of any
file, and the response counts the matching files beyond the page. Say whether
the search was complete and what it did not cover. Counts of hidden lines and
withheld files never depend on the query, because a changing count would
confirm what a hidden line holds.

Add file lists and related files. Label parsed imports as observed and name
matches as inferred. Choose setup samples by relevance, directory and size,
never by name order.

Print numbered source lines and keep the complete record in the audit
directory. Every source line starts with its number, so its text cannot
imitate the surrounding response. A citation may name a printed source block.
The CLI fills in the saved line and still checks it against the commit.

## Components

| Need | Choice | Reason |
| --- | --- | --- |
| Committed files | `git ls-tree` and one `git cat-file --batch` | Already required, reads the pinned revision without the worktree |
| Matching | `regex` 1.13, MIT or Apache-2.0 | Linear time on any input, already in the lockfile |
| Path filters | `globset` 0.4, MIT or Unlicense | Maintained with ripgrep, adds one small dependency |

Not used:

- `git grep` and ripgrep would match text before the sensitive-line filter.
  ripgrep also reads the worktree, not a commit.
- `grep-searcher` 0.1.18 needs Rust 1.96 and `gix` 0.91 needs 1.95. The
  project supports 1.88.
- `tantivy` and any saved index. Reading every blob of the larger holdout
  took 23 ms, so an index would add invalidation without a visible gain.

## Unchanged

The sensitive-content filter, readable file types, path rules and the twelve
source requests stay as they were. A combined command is charged for each
search or excerpt. File lists and related files return no source text, so
they are logged and not charged.

## Consequences

Checkpoints and finished reports from earlier versions need a fresh audit,
as after any change to the procedure. Earlier citations with quotes remain
valid input. Text printed by --search and --excerpt is no longer JSON. Scripts
should read the saved source files.
