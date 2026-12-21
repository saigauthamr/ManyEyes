# ManyEyes audit baseline

This pilot compares a plain audit prompt with the same prompt plus the
Engineering Skills audit procedure. Each harness sees the same three subject
snapshots in both arms. The seeded and clean subjects differ only in a test
assertion and CI failure handling. The real subject is a small, public JavaScript
package. The runner leaves the comparison rubric outside the working copies.

## Run

Requires Git, uv, Claude Code and Codex with working model access. Use clean
clones of the pinned public repositories below. The runner checks their commit
and worktree before launching. It stages each subject separately and excludes
Git history. No project builds, test suites, dependencies or hooks are needed.
The prompt constrains the work to static inspection.

```bash
git clone https://github.com/MatiDegli/engineering-skills.git /tmp/manyeyes-engineering-skills
git -C /tmp/manyeyes-engineering-skills checkout --detach c457e8c212452ad1d3eff5bf86371e14325230de
git clone https://github.com/sindresorhus/escape-string-regexp.git /tmp/manyeyes-real-project
git -C /tmp/manyeyes-real-project checkout --detach a7f7dabaf336bda98d2166848af15d9168b10bcf
uv run --no-project python evals/audit-baseline/run.py \
  /tmp/manyeyes-engineering-skills /tmp/manyeyes-real-project /tmp/manyeyes-run
```

The output directory must be new. The runner keeps per-run JSON event streams,
errors, file digests, elapsed time and exit status. Use the report and command
events to check evidence, procedure use and source integrity. Apply the
[scoring rubric](rubric.md) to the results. For a larger comparison, repeat runs,
shuffle treatment order and blind the reviewer to the arm.

## Reuse and distribution

The pinned [Engineering Skills source](https://github.com/MatiDegli/engineering-skills/tree/c457e8c212452ad1d3eff5bf86371e14325230de)
licenses Markdown, including the skill and references, under CC BY 4.0, and
other files under MIT. This corrects the initial repository-level MIT summary.
The runner references upstream checkouts and does not redistribute the material.
If ManyEyes adapts the prose, credit the upstream creator, identify changes,
link the source and license, and preserve notices. If it copies MIT code or
fixtures, preserve the copyright and license text.

Start with an npm-distributed TypeScript CLI targeting a supported Node LTS.
This fits the first integration with dependency-cruiser and allows a local
installation that shares a runtime with the TypeScript analysis pilot. Test
installation on a clean machine in the Claude Code walking skeleton. Reopen
distribution if Node setup makes a basic audit difficult. Keep assessment
artifacts and skills usable independently of the CLI language. This choice
comes from distribution and ecosystem fit. The audit comparison measures
assessment behavior.
