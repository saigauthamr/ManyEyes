# 0007 Hide flagged lines instead of whole files

Status: accepted

The source filter withheld a whole file when one line contained a word such
as token, password or instructions. On this repository it hid 13 of the 26
files a search scanned, including the main test file. An approximation of the filter hid
16 percent of files in the median of 20 published Rust packages and 83
percent in the worst. About one percent of lines contained a flagged word.

The maintainer approved a narrower rule on 2026-12-22. A flagged line hides
itself and the next line. When a flagged line opens a YAML block scalar, the
whole block is hidden. Excerpts list hidden line numbers and searches count
hidden lines without showing them. Citations of hidden lines are rejected.

A file stays hidden as a whole when it contains a private key block, a
recognized access key format, or hidden or bidirectional control characters.
Path exclusions are unchanged. Workflow forms approved in
[0006](0006-workflow-secret-references.md) remain readable. Any other
sensitive line in a workflow now hides only that line and the next.

A secret that is neither on nor next to a flagged line, and has no recognized
format, can reach the model provider and the saved report. The earlier rule
had the same limit for files without a flagged word. This rule exposes more
files to it.
