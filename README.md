# ManyEyes

ManyEyes is an MIT-licensed engineering assessment project. Its Rust CLI
checks committed repository evidence and records what it can verify.
It can inspect npm test declarations, compare declared business policies,
and evaluate a saved dependency graph against architecture rules.

**Status: assessment infrastructure prototype.** The broader v0.1
assessment journey is still in development. See the
[vision](docs/VISION.md), [requirements](docs/PRODUCT-REQUIREMENTS.md),
[architecture](docs/ARCHITECTURE.md), [competencies](docs/COMPETENCIES.md),
[assessment methodology](docs/ASSESSMENT-METHODOLOGY.md),
[acceptance scenarios](docs/ACCEPTANCE-CRITERIA.md),
[gap register](docs/TRACEABILITY.md) and [roadmap](docs/ROADMAP.md).

## Install the audit CLI

To build from source, use Rust 1.88 or newer, Cargo, a C compiler for the
TypeScript grammar, and Git. Run these commands from the ManyEyes
checkout in a POSIX shell. Choose a session outside the repository you
plan to audit.

```bash
manyeyes_source="$PWD"
install_dir="$(mktemp -d)"
cargo install --locked --path "$manyeyes_source" --root "$install_dir"
export PATH="$install_dir/bin:$PATH"
mkdir "$install_dir/session"
cd "$install_dir/session"
```

## Run with Claude Code

Keep the same shell from installation.

```bash
claude \
  --plugin-dir "$manyeyes_source/plugin" \
  --strict-mcp-config --tools Bash \
  --allowedTools 'Bash(manyeyes audit --repo *)'
```

In Claude Code, run `/manyeyes:audit /absolute/path/to/repo` or
`/manyeyes:delivery /absolute/path/to/repo` for release gates.

## Run with Codex

From the same trusted session directory, copy the shared skill into
the location Codex scans. Both harnesses use the same skill and CLI.
Keep the target outside the session and any other writable roots.

```bash
mkdir -p .agents/skills
mkdir -m 700 reports
cp -R "$manyeyes_source/plugin/skills/." .agents/skills/
TMPDIR="$PWD/reports" \
  codex exec --ignore-user-config --ignore-rules --ephemeral --skip-git-repo-check \
  --sandbox workspace-write \
  -c 'approval_policy="never"' \
  -c 'sandbox_workspace_write.network_access=false' \
  -c 'sandbox_workspace_write.exclude_slash_tmp=true' \
  -c 'sandbox_workspace_write.exclude_tmpdir_env_var=true' \
  'Use $audit on /absolute/path/to/repo'
```

The workspace sandbox allows the CLI to write reports in the trusted
session. The two temporary path exclusions prevent the sandbox from
granting write access to additional temporary directories. This setup
was verified with Codex CLI 0.177.4 on Linux. If it cannot run in your
environment, use the installed CLI directly from the trusted session.
Use `$delivery` in place of `$audit` for release gates. A release-only
request through the audit skill uses the same delivery focus. The CLI
records criterion IDs, versions and guide bytes in knowledge.json.

## Apply standards and exceptions

Name mandatory Markdown documents and explicitly authorized exceptions
in your request. The CLI accepts repeated `--standard <external.md>` and
`--exception <external.md>` options on the initial audit. Local Markdown
and structured rules remain project evidence. A project exception can
qualify a local rule. Only an explicitly authorized, current exception
matching the component and rule may waive a mandatory standard.

The harness explains applicability and contradictions using guidance.json
and source citations. The CLI records provenance and excerpts. It samples
up to eight supplied and eight committed Markdown documents, 64 KiB and
24 eligible lines per document, starting with those named like rules or
decisions. Withheld lines and omissions indicate incomplete coverage. Changing supplied content requires a fresh assessment.

Source excerpts hide each line that contains a sensitive or instructional
term, and the line after it. Hidden line numbers are listed. A file with a
private key, a recognized access key or hidden control characters is
withheld whole. A secret elsewhere in a file can still be shown, so do not
audit a repository that contains live credentials. Files under `.github/workflows` may contain bare
`${{ secrets.NAME }}` references, which reveal a name but no value. The
exact lines `NODE_AUTH_TOKEN: ${{ secrets.NAME }}`, `id-token: write` and
`secrets: inherit` are also readable. Other sensitive workflow lines
are hidden. See the [reference](docs/adr/0006-workflow-secret-references.md)
and [line](docs/adr/0007-hide-flagged-lines.md) decisions.

## Discover investigation criteria

Run `manyeyes knowledge list` to see IDs, versions, applicability,
evidence requirements and support status. Run
`manyeyes knowledge show delivery.failure-propagation` to load that guide
and its shared evidence reference. The published binary embeds the catalog.
Adding a criterion means adding a versioned entry in knowledge/catalog.json,
pinning its sources and running the checks. Reference IDs resolve only to
other catalog entries. They cannot read files from the audited project.

For a standard audit, the skill loads each applicable family by calling
`manyeyes audit --repo PATH --resume DIRECTORY --guide FAMILY`. The
investigator records one checked contribution at a time. The checkpoint
retains those findings and their criterion versions for the final report.
Each guide opens with one broad search question and lists the searches and
reads this audit already made, so a later family can reuse them for free.
After each contribution the CLI names the families that remain. It refuses
to close the audit until each one has a stage or a stated reason, given as
`--omit FAMILY=inapplicable` or `--omit FAMILY=budget`. The report repeats
the reason. The CLI cannot check whether the reason is true.
Resume verifies the input, catalog and contribution digests before reuse.
If an earlier version's checkpoint cannot be resumed, start a fresh audit
and keep the prior report directory.

## Search and navigate the source

Setup prints a short project map: components with file counts, likely entry
points, test directories, workflows, the main directories and what cannot be
read. It names paths only and does not choose source for the investigator. Test
lines without a detected lead stay in `quality.json`. See the
[decision](docs/adr/0009-project-map.md).

After preflight the investigator can look anywhere in the readable scope. Add these
options to `manyeyes audit --repo PATH --resume DIRECTORY`:

| Option | Result |
| --- | --- |
| `--files [DIRECTORY or GLOB]` | Directories first, then file names |
| `--related FILE` | Parsed JS/TS importers, and inferred mentions in any language |
| `--search TEXT` | Matches from every readable file. Narrow with `--in`, `--word`, `--ignore-case` or `--regex`, add `--context 0-5`, continue with `--page N` |
| `--excerpt FILE:LINE` | Up to 80 lines |

Repeat or mix these options to send up to eight requests in one command. Each
distinct search or excerpt counts once against the twelve source requests of a
standard audit. File lists and related files do not. The whole command is
checked first, so an invalid part or a spent allowance reads and counts
nothing. `--guide` and `--record` change the audit and need their own command.
A search
says whether it was complete and what it left out, such as hidden lines,
unsupported file types and files over 1 MiB. A finding can cite the source ID
printed with a result instead of repeating the line. Complete results stay in
the audit directory, and `requests.jsonl` records request counts, refusals
and sizes. See the [decision](docs/adr/0008-repository-wide-retrieval.md).

## Trace component boundaries

After preflight, standard and architecture audits save a source sample in
`components.json`. The built-in parser checks direct relative imports and
re-exports in every readable JS/TS file, up to 32 MiB. A large project is
summarized by directory and the file keeps every edge. Ambiguous
destinations remain unresolved. The sample can support a bounded trace
when graph collection is declined. The harness checks the entry point,
responsibilities, permitted cycles, intent and change impact. A sampled
edge alone cannot establish a boundary violation.

## Approve graph collection in the same audit

For a fresh graph, start the audit in the trusted terminal outside the
target and before entering the sandbox. Use the installed CLI and skill
from above. On Linux this path requires Bubblewrap with user namespaces,
npm and a supported Node.js runtime that works inside the namespace.
After approval, ManyEyes checks both before it downloads anything. On NixOS,
use a Node.js build from Nix. Builds from fnm or nvm cannot start there.
Use a private report directory inside the trusted session.

```bash
mkdir -p -m 700 reports
TMPDIR="$PWD/reports" manyeyes audit --repo /absolute/path/to/repo --host --harness codex
```

For Claude Code export `MANYEYES_PLUGIN="$manyeyes_source/plugin"` and use
`--harness claude`. Omit the harness option to stay in the CLI. To continue
a waiting checkpoint, include `--resume /absolute/path/to/checkpoint`.
Read the scope before entering `all` in the trusted terminal. The four
grants cover temporary installation, npm network access, an isolated
TypeScript probe and offline source analysis. Withhold any one to continue
without a graph, or enter `pause`. Only approve from a trusted shell with
trusted tools on PATH. Never pipe target or model output into this prompt.

The helper excludes project configuration and links, limits source copies
to 256 files and 8 MiB, and discards the installation after collection.
It saves graph-input.json alongside the audit and resumes automatically.
The same private report root supports offline reuse. Failed or incomplete
collection stays unknown. Retry with fresh grants, supply a verified graph
in a new audit, or resume with `--setup decline`. See the [isolation
decision](docs/adr/0003-hosted-graph-collection.md).

## Read and verify the result

Ask for a standard audit from the installed skill, or start with
`manyeyes audit --repo PATH --host --harness codex`. After investigation,
the skill records challenged findings and ManyEyes writes a prioritized
`synthesis.md` and matching `audit.json` in the audit directory. The report
links evidence, preserves withdrawn and disputed claims, and calls out
unknowns. Empty or inconclusive results establish no confirmed coverage.
Paused or failed activities leave a checkpoint for resume.

Run `manyeyes validate --repo PATH --artifact DIRECTORY/audit.json` to
check the report offline. Keep the audit directory and its referenced
external inputs. Validation checks the revision, recorded inputs, cited
lines, derived verdicts and rendered report. Engineering interpretations
remain reviewer judgments.

The CLI reads the committed root manifest from Git without invoking project
commands. Uncommitted changes are outside this assessment. The target must
be a locally readable Git worktree with a committed revision.

Every audit prints its readiness summary first and saves it in
`readiness.json`. The standard mode checks the test declaration and flags
dependency graph coverage for repositories with a committed TypeScript
configuration, including nested packages. Cargo workspace metadata and
graph gaps appear together. A focused testing audit can recheck and reuse an earlier
assessment:

```bash
manyeyes audit \
  --repo /absolute/path/to/repo --focus testing --reuse /path/to/assessment.json
```

On Unix, set `TMPDIR` to a private session directory owned by you (mode
0700) to reuse indexed npm declarations automatically. A shared temporary
directory disables discovery. Keep the index and reports together. See
[evidence provenance](docs/adr/0002-session-evidence.md) for the trust model.
Other explicit assessments are rechecked against Git.

Reuse requires the same committed revision, scope, schema, criterion and
Git evidence. A later commit makes a saved assessment stale for this
purpose. Matching evidence for an immutable commit needs no wall-clock
expiry. Missing or rejected testing evidence falls back to Git inspection.

Use `--focus architecture` to see the dependency graph prerequisite.
If dependency-cruiser is installed, ManyEyes reports that it found an
executable. When preflight finds a material gap, it describes setup and pauses.
Rerun with `--setup approve`, `--setup select --select dependency-graph`,
`--setup decline` or `--setup pause`. The run records the choice in
`setup.json` and its effect on coverage in `coverage.md`. Approval
leaves the analyzer pending verification. A focused architecture run
ends after readiness, while a standard audit can report the test
declaration after a choice.

The core audit and saved-graph checks require no Node.js installation.
To set up a pinned dependency-cruiser installation, use Node.js 22,
24, or 26 and newer with npm, as well as the approved
`setup.json` and choose an existing private tool directory outside
the target:

```bash
manyeyes setup-tool --repo /absolute/path/to/repo --plan /path/to/setup.json \
  --tool-dir /path/to/private/tool-cache --allow-execution --allow-network
```

First-time setup fetches integrity-pinned packages from the public npm
registry with lifecycle scripts disabled. Verification runs the tool
against a synthetic two-file graph outside the target. Omit
`--allow-network` to reuse and verify a compatible cached installation
without downloading packages. Retry a failed install only with the
same explicit grants.

### Assess a saved dependency graph

Supply a trusted dependency-cruiser JSON result from the target's current
committed revision. Wrap the raw graph in a JSON object with
`schemaVersion: 1`, the full Git `revision`, `analyzer: "dependency-cruiser"`,
and `graph` containing the raw object. Keep the graph outside the target.
Use `manyeyes audit --repo PATH --focus architecture --graph PATH` or omit
the focus to include the standard assessment.

The target's committed `manyeyes.architecture.json` can declare rules
using `id`, `from`, `to` and a `decision` of `allow` or `deny`.
Paths match a file or directory prefix. An exact file-to-file allow
is an exception to broader deny rules. Other overlapping allow and
deny rules are reported as conflicts. Edges without rules have unknown
intent. The report checks static relative imports against committed source
and records skipped graph entries. Graph completeness stays unverified.

Verify both architecture artifacts with
`manyeyes validate --repo PATH --graph GRAPH --artifact architecture.json`.

### Compare declared business policies

Use `--focus maintainability` or the standard audit to compare policy
values declared in committed JSON. In `manyeyes.maintainability.json`,
list `comparisons` with an `id`, a `relationship` of `shared`,
`independent` or `unknown`, and `left` and `right` locations with a
repository-relative JSON `path` and JSON `pointer`.

A shared relationship lets ManyEyes establish whether the values agree.
An independent relationship excludes the pair, and missing intent or
source evidence produces an unknown result. This check does not infer
business intent from superficial code similarity.

### Trace test checks in delivery

A standard or focused testing audit follows a declared root npm test
command into direct `npm test` or `npm run test` steps in committed GitHub
Actions workflows. The delivery report distinguishes failures that fail
the job, failures the workflow tolerates, and effects that depend on an
expression or explicit shell. It records merge enforcement as unknown
unless you supply settings for the check.

To include saved hosted observations, pass `--delivery-evidence PATH`.
The JSON file lives outside the target and includes `schemaVersion: 1`,
the audited `revision`, and an `observations` array. Each entry identifies
the `workflow` path, `job` key and zero-based `step` index. Provide
`runId` and `conclusion` for a saved step result, or `branch`, `check`
and boolean `required` for saved enforcement settings. Validate
`delivery.json` with the same `--delivery-evidence` file when used.
ManyEyes does not query hosted systems or run project scripts.

The command prints the scope, result, revision and local report directory.
The default report directory is under the system temporary directory.
Export a copy if you want to keep it beyond system cleanup. To verify the
JSON and Markdown against the recorded revision, run:

```bash
manyeyes validate \
  --repo /absolute/path/to/repo --artifact /path/to/assessment.json
```

If the temporary directory falls inside the target, choose a directory
outside the target through the system's temporary directory setting.
If the harness cannot run the audit command, run the same
installed `manyeyes audit --repo /absolute/path/to/repo` command directly.

## Pause and resume

Keep the output directory. It holds `session.json`, the setup choice,
and completed assessment artifacts. Resume using that directory and the
same repository:

```bash
manyeyes audit --repo /absolute/path/to/repo --resume /path/to/audit-directory
```

Add a setup choice when continuing a paused preflight. Saved approvals and
refusals stay in effect for that revision. Resume does not grant network
or execution access. A changed commit or changed graph or delivery input
requires a new audit. ManyEyes checks completed artifact digests before
reusing them.

Default limits are 180 seconds and 12 new activities per invocation.
Use `--max-seconds N` and `--max-activities N` to change them. The time
limit includes discovery, approval, tools and any harness launched here.
The activity count covers host collection, checks, samples and a launched
harness session. Zero saves or inspects preflight only. Use a new invocation
to continue with a fresh budget. On Unix, timeouts and cancellation stop
managed tool process groups. Detached processes are outside this guarantee.

The CLI cannot enforce a token limit or meter a separately started model.
Claude host runs default to a USD 0.50 cap, adjustable with `--max-usd`.
Codex rejects a requested dollar limit before work and offers the time
and activity limits instead. The host reuses saved successful synthesis.
Checkpoint v2 checks the procedure, settings and completed output digests.
For older or changed checkpoints start a fresh audit without `--resume`.
The original directory remains available. These checks assume a trusted
session and do not authenticate an attacker who can replace all records.

## Review findings and check citations

The audit skill challenges consequences and records its own findings
through the resumed audit. Review `judgments.json` and `challenge.json`
for evidence, counterevidence, withdrawn premises and unresolved dissent.
The default is a single-context check. For an important uncertainty add
`--second-look` with `--host --harness codex` or `--host --harness claude`.
This requests a separate preliminary context before synthesis, subject
to the remaining time and activity count. Two model calls can increase
usage. The Claude cap is divided between the two calls. See the
[review decision](docs/adr/0005-review-context.md).

Run `manyeyes review --repo PATH --claims FILE` on a claim sheet stored
outside the target. It uses a JSON object with `schemaVersion: 1` and a
`claims` list. Each claim has an `id`, `title`, `action`, and separate
`severity`, `confidence`, and `effort` fields of low, medium, or high.
Set `status` to confirmed, suspected, recommendation, or unknown.
Each `evidence` or `counterevidence` entry specifies a committed
`path`, one-based `line`, and exact single-line `quote`.

Use `dependsOn` for prerequisite claim IDs, `cause` for a common
cause's claim ID, and `dissent` for reviewer disagreements. List
premises and causes before the claims that depend on them. Evidence
that no longer matches and unresolved premises withdraw confirmation.
Matching counterevidence or recorded disagreement also prevents a
confirmed verdict. The report groups symptoms after corroborating
their common cause and retains each symptom's evidence and ratings.

Run the review again against a later revision to reevaluate the same
claim sheet. Verify a generated report with
`manyeyes validate --repo PATH --artifact review.json --claims FILE`.
The CLI verifies referenced text and the resulting report. The input
reviewers remain responsible for the interpretation of that text.

## Verify locally

`cargo test --locked` exercises the compiled CLI with Git fixtures, including a
committed untrusted instruction, an untracked file, an unknown result and
an attempt to place artifacts inside the target. See the
[audit benchmark](evals/audit-baseline/results.md) for the methodology
comparison that informed this design.
