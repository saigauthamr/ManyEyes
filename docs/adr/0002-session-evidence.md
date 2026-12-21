# 0002 Limit automatic evidence reuse to a private report directory

R04 needs discovery without trusting files planted in the subject or a
shared temporary directory. Use the existing external report root when
private to the session user. Index only the latest evidence per subject
and capability, never grants. Bind the index to the worktree, revision,
criterion scope, input identity, producer and payload. Use a fresh audit
directory for each run. Report files and the private index share one
trust boundary. A digest detects accidental or unilateral modification,
but cannot authenticate a malicious writer with access to both.

Keep explicit legacy inputs and their existing validation. A report
without compatible provenance cannot silently satisfy a capability.
Do not scan home directories, run project discovery commands or assume
that an available executable works. Treat Cargo workspace membership
and JS/TS dependency resolution as separate capabilities.

## Local interchange

The Unix CLI looks only under an owner-private TMPDIR. The repository
identifier is the `repository` value from readiness.json. Trusted adapters
can place `.manyeyes-<repository>-cargo.json` and
`.manyeyes-<repository>-graph.json` there. Each record contains
`schemaVersion` 1, `repository`, `revision`, `scope` ("committed workspace"),
`coverage` ("complete"), `analyzer`, `version`, `configuration` and `digest`
(lowercase SHA-256 of compact serde_json serialization of the payload).
The CLI copies accepted inputs to the audit directory for resume.

| Payload field | Analyzer | Version | Configuration |
| --- | --- | --- | --- |
| metadata | cargo | 1.x.y | metadata --offline --no-deps --format-version 1 |
| graph | dependency-cruiser | 18.9.1 | --no-config |

These records rely on a trusted producer for attribution and declared
completeness. The consumer checks structure and provenance and separately
corroborates graph edges. Cargo metadata represents declared membership,
not a successful build. It cannot establish test effectiveness. A partial
or incompatible record leaves the capability open. The initial resolver
does not install an adapter or run Cargo. With no adapter the default
audit identifies both gaps and can proceed with reduced coverage.
