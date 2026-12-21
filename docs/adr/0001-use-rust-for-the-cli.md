# 0001 Use Rust for the ManyEyes CLI

## Decision

Build and install the CLI with Cargo. The maintainer can work more
comfortably in Rust, and the CLI can run from a compiled binary without
a Node.js runtime. Build-from-source installations need Rust and a C
compiler for the bundled Tree-sitter grammar.

Keep the Agent Skill and CLI commands shared across Claude Code and
Codex. Keep existing JSON assessment schemas and Markdown reports.
Use Tree-sitter to corroborate static imports in saved graph evidence.

Dependency-cruiser remains optional and requires Node.js and npm for
approved setup and verification. The pinned analyzer recipe is embedded
in the CLI.

## Context

The initial benchmark selected TypeScript and npm for their distribution
and analyzer ecosystem fit. That was the choice when the benchmark ran.
This decision replaces it for future ManyEyes work.
