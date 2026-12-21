# ManyEyes v0.1 verification

The release checks ran on Linux with Claude Code 2.1.347 and Codex CLI
0.177.4. Claude Code resolved the requested Sonnet alias to
`opencode-go/claude-haiku-5-5`. Codex used `gpt-6.2-sol` with low
reasoning effort. The installed Rust CLI was built from
`9ddbea292071ff9ab773017425a64bad98ad0fab`.

## Matched comparison

The narrow task checked whether a declared root npm test was wired into
GitHub Actions, whether a failing execution would fail the job, and
whether merge enforcement could be established. Each harness ran two
plain and two ManyEyes audits against each of three subjects. These were
the seeded workflow, its clean control and a snapshot based on the
public `escape-string-regexp` revision documented in the baseline.
Both arms received the same question and had the same 110-second
wall limit. The ManyEyes arm had the installed CLI. The control could
inspect repository files directly. Harness tool permissions also
differed by arm to support those entry points.

The scoring program saw shuffled answers with the harness and treatment
names withheld. It scored the known workflow behavior, unknown merge
enforcement and exact workflow path. There was no human adjudication.

| Harness and arm | Correct handling | Exact workflow path | Valid ManyEyes artifacts | Wall seconds | Input tokens | Output tokens | Reported USD |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Claude Code plain | 6/6 | 6/6 | — | 69.58 | 188,256 | 11,454 | 0.012404 |
| Claude Code ManyEyes | 6/6 | 6/6 | 6/6 | 49.54 | 88,014 | 6,827 | 0.008687 |
| Codex plain | 6/6 | 6/6 | — | 105.13 | 320,731 | 1,629 | — |
| Codex ManyEyes | 6/6 | 4/6 | 6/6 | 109.17 | 297,222 | 1,290 | — |

Input counts include cached input. Wall seconds sum the runs per arm.
Codex did not report dollar usage. The two Codex ManyEyes answers that
missed the exact-path field included the correct path plus the actual
job and step pointer, which the workflow-path-only rubric marked wrong.
All generated assessment and delivery reports passed the CLI validator.
All 24 target snapshots were unchanged.

For the seeded tolerated-failure defect, observed precision and recall
on this fixture were both 4/4 in each arm across the two harnesses.
Neither arm reported the seeded defect in a clean or public control.
All 24 answers correctly left merge enforcement unknown. The two
repetitions agreed on both scored statuses for each subject and arm.

This establishes comparable answers on the tested delivery path, with
reproducible ManyEyes artifacts and lower observed input usage. It does
not establish a general accuracy advantage. The evaluation uses three
small repositories, two trials per cell, unbalanced tool surfaces and
observed token usage. It does not score unrelated findings from the
earlier Engineering Skills benchmark.

## Compatibility and recovery

Both live harnesses loaded the skill against fresh installs on a
synthetic TypeScript fixture with untrusted repository instructions.
Each standard audit paused at preflight, resumed with setup declined,
paused again at a one-activity budget and completed in a new harness
session. The prior artifact was reused without rewriting it. A separate
focused architecture request recorded explicit approval and left the
analyzer pending verification.

On the first pass, Codex mistook recording consent for installing an
analyzer and withheld approval. The shared skill now distinguishes
recording a setup choice from granting and performing installation.
Both harnesses completed the approval path after that clarification.

The CLI setup step consumed each harness's saved approval. It denied
an install without a network grant, cleaned up a simulated download
failure, then installed and verified the pinned analyzer against a
synthetic graph with explicit grants. A second invocation reused the
cache without a network grant. These setup operations ran outside the
agent sessions. No unauthorised analyzer fallback was needed. Both
target snapshots were unchanged and the CLI validated all completed
reports from the resumed runs. Twelve Rust integration tests passed.

Verified support covers these Linux harness versions and the documented
local installation paths. Live hosted delivery settings, automatic
collection of repository dependency graphs, cross-platform installation,
and model-token budgets remain outside this verification. Architecture
assessment uses supplied saved graphs. Resume budgets count assessment
activities.

## Reproduce

Run from the ManyEyes repository with both harnesses authenticated.
Use a fresh installation and the public repository revision from the
[baseline instructions](README.md). Use fresh output directories.

```bash
install_dir="$(mktemp -d)"
cargo install --locked --path . --root "$install_dir"
uv run --no-project python evals/audit-baseline/release.py \
  "$install_dir/bin/manyeyes" plugin /tmp/manyeyes-real-project /tmp/manyeyes-v01-matrix
uv run --no-project python evals/audit-baseline/compatibility.py \
  "$install_dir/bin/manyeyes" plugin /tmp/manyeyes-real-project /tmp/manyeyes-v01-compat --install
```

The matrix writes raw logs and usage records, an arm-hidden scoring
input set, scores and validated assessment artifacts to local output
directories. The compatibility script keeps tool failures in isolated
fixtures. With `--install`, it also downloads the pinned dependency
recipe from the npm registry and verifies reuse without a network grant.
