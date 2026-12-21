# ManyEyes

ManyEyes is an MIT-licensed engineering assessment project. The first
working slice checks whether a Git revision declares an npm test command.
It records a source location and leaves test execution, enforcement and
quality unknown.

## Try the Claude Code audit

Use Node.js 22.18 or newer, npm, Git and a working Claude Code installation.
From the ManyEyes checkout, install the CLI in a local directory and load
its plugin into a trusted session. These commands are for a POSIX shell.

```bash
npm ci
install_dir="$(mktemp -d)"
npm pack --pack-destination "$install_dir"
npm install --prefix "$install_dir" --offline --ignore-scripts "$install_dir"/manyeyes-*.tgz
mkdir "$install_dir/session"
cd "$install_dir/session"
PATH="$install_dir/node_modules/.bin:$PATH" claude \
  --plugin-dir "$install_dir/node_modules/manyeyes/plugin" \
  --strict-mcp-config --tools Bash \
  --allowedTools 'Bash(manyeyes audit --repo *)'
```

In Claude Code, run `/manyeyes:audit /absolute/path/to/repo` with the
target outside the trusted session directory. The CLI reads the committed
root manifest from Git without invoking project commands. Uncommitted
changes are outside this assessment. The stated target must be a locally
readable Git worktree with a committed revision.

The command prints the scope, result, revision and local report directory.
The default report directory is under the system temporary directory.
Export a copy if you want to keep it beyond system cleanup. To verify the
JSON and Markdown against the recorded revision, run:

```bash
"$install_dir/node_modules/.bin/manyeyes" validate \
  --repo /absolute/path/to/repo --artifact /path/to/assessment.json
```

If the temporary directory falls inside the target, choose a directory
outside the target through the system's temporary directory setting.
If the Claude session cannot grant the one audit command, run the same
installed `manyeyes audit --repo /absolute/path/to/repo` command directly.

## Verify locally

`npm test` exercises the compiled CLI with Git fixtures, including a
committed untrusted instruction, an untracked file, an unknown result and
an attempt to place artifacts inside the target. See the
[audit benchmark](evals/audit-baseline/results.md) for the methodology
comparison that informed this design.
