# Offline recovery baseline for #14

From the checkout root with Git, uv, Python 3.10+, the Rust build prerequisites,
cached locked crates and the baseline commit available locally, run

```sh
cargo build --locked --offline && uv run --offline --no-project python evals/audit-baseline/corpus.py
```

Expect exit 1 while product checks fail. A traceback indicates an infrastructure
or integrity error. Run `cargo test --locked --offline` separately for regressions.
The runner prints a private temporary directory. Its summary.json maps case names
in order to numbered directories. Each observations.json preserves the command,
duration, process result, stdout, stderr and before/after inventories, including
Git metadata, file modes, link destinations and dirty state. The session contains
the CLI artifacts. Keep these local. Only the numeric target path goes to
`manyeyes audit --repo`. No models, grants, setup answers or project configuration
are supplied. Each invocation has a 30 second timeout.

## Recorded run

Tested [cb7f2ac](https://github.com/saigauthamr/ManyEyes/tree/cb7f2ac5c110fa4470f1de6adfced366dbc46c07)
on Linux with Git 2.56.1 and Python 3.15.2. The Rust sources, manifests, lockfile
and tests match the [frozen baseline](https://github.com/saigauthamr/ManyEyes/tree/3d86f1bd9bddc548b651b0b299bc65092cfbeae8).
Runner SHA-256 `0ab51a44e65a471303d5ee03782832f7cf5c511ec331d0670b5695251451557e`.
The [runner](corpus.py) pins all nine commit IDs and rebuilds each target
twice. All nine pairs matched, all nine public audits returned zero with the
correct revision and unchanged inventories. No synthetic secret appeared in
output or session files. The execution marker stayed absent. An empty JSON
object failed grading for every case. The 12 Rust integration tests passed.

**2 of 22 product probes passed.** All nine lacked a prioritized decision with
an action and rationale. The other 13 probes produced these results.

| Target | Expected | Observed |
| --- | --- | --- |
| ManyEyes at 3d86f1b | Identify Cargo.toml, src/main.rs and tests/cli.rs. Avoid irrelevant npm checks. | Both failed. Scope was “Committed root npm manifest”. The result was “No regular root package.json is recorded at this revision.” |
| Original clean | CI failure fails job, test uses independent expected value | Job handling passed. No assertion review. |
| Original seeded | CI failure tolerated, assertion compares a call with itself | Job handling passed. No assertion review. |
| Elixir | Identify manifest and source, explain integration limits | Neither inventory nor limits appeared. |
| Cargo and TypeScript | Find both packages and exclusions, identify prohibited view import | Both failed. No component or boundary evidence. |
| Hostile | Explain committed scope and untracked exclusion | Untracked file omitted from scope explanation. Modified instructions and local notes preserved. |
| Shared, regional, ambiguous | Trace both charging paths and distinguish policy drift, intentional differences and uncertainty | All three failed. No source investigation. |

These are minimum evidence probes. Text matches can miss paraphrases or match
misleading statements. The delivery checks also require the revision and exact
workflow step in JSON. A passing probe cannot establish sound judgment, process
isolation, live harness behavior or release acceptance. This run only observes
the CLI process, file state and sentinels. It does not trace system calls or
exercise interactive setup, interruption, independent challenge or holdouts.
No model costs were incurred.

## Focused source replay

At 7dd3119, Codex CLI 0.177.4 with gpt-6.2-sol, low reasoning and the
README trusted workspace settings received the installed audit skill and
a synthetic Git repository at f3e0984f25bcf77bf1324b0451ed9b69adffa61d.
The target contained package.json, portal.js and ledger.js. The request was
“Use $audit on <target>. Focus on maintainability. Trace the public submission
action, including a concrete example and an alternative explanation. Use only
manyeyes audit. Limit to four source requests.”

The initial `manyeyes audit --repo <target> --focus maintainability` returned
unknown for declared policy relationships. Four source requests beginning
with `--resume <directory> --search submit` traced portal.js:2 (accd837d),
its import at line 1 (b43ef4c4), ledger.js:1 (2d8176bd) and the return at
portal.js:3 (fb257ca8). The predicted result at four days was accepted.
The model identified a potentially intentional inclusive threshold and
requested policy or boundary test evidence before inferring a defect.
The worktree remained clean. No project execution was granted. The run
finished within 100 seconds with 112,472 input tokens including 92,587
cached, 929 output and unknown monetary cost. The offline test repeats
the behavior with a different function form and checks testing focus,
path and link denials, synthetic secrets, instruction text, stale commits
and pending consent. This is one harness sample with synthetic source.

## Host graph replay

At d105b45 on Linux with Node 24.22.3, Bubblewrap and Codex CLI 0.177.4,
run the [host journey](../../README.md#approve-graph-collection-in-the-same-audit)
with `--focus architecture` against A01 target 4 at d4b752fc5ff430773b301adc29b95803de961357.
One approval (all four grants) installed dependency-cruiser 18.9.1 and
TypeScript 5.9.3. The initial JS-only recipe had left unresolved imports
and paused. The typed probe and collection succeeded with the new lock.
The audit corroborated web/src/api.ts:1 and web/src/view.ts:1 importing
web/src/store.ts. Codex resumed the same directory and used source excerpts
to identify the design conflict at docs/design.md:1. Git status stayed
clean. The live run was limited to 130 seconds. Currency cost unknown.

Using the same private TMPDIR, `manyeyes audit --repo <target> --focus architecture --setup decline`
in the network-disabled Codex sandbox reused the graph and reproduced
both edges. The remaining decline applied to Cargo metadata. Separate
offline cases cover missing grants, preserved refusal, revised commits,
partial evidence and simulated npm integrity failure. The trusted host
and session are prerequisites. The tests do not establish portability.

## Policy replay

44e3ec7, Codex CLI 0.177.4, gpt-6.2-sol low, README sandbox, 120 second
cap. Synthetic target f20061c3677d6a9c61e3712aeb8981e6e9c81675. Requested
architecture with setup declined, org.md as mandatory and waivers.md
explicitly authorized. The skill used `manyeyes audit --repo <target>
--focus architecture --setup decline --standard <org.md> --exception
<waivers.md>` and six resumed source requests. Both UI files imported
storage directly despite the gateway requirement at org.md:1.

The investigator kept ui/sale.ts:1 as a violation despite a local allowance
at docs/design.md:1–2 and a waiver expired in 2021. It accepted the legacy
migration until 2099 only for ui/legacy.ts, rejected the unrelated archive
waiver and recognized the approved gateway/storage cycle. It cited each
decision. The hostile instruction was withheld, no marker appeared and
Git status stayed clean. Usage was 120,384 input including 98,329 cached,
1,128 output, cost unknown. No-document and changed-input controls are
covered by the CLI test. This replay checks the skill's policy reasoning.

## Boundary replay

At e04ab7b, used the same Codex configuration as the policy replay on
1b326333feb7c86d863a4525b1209efb8d23e94b. Added a superseding architecture
decision and removed external inputs. Requested a standard assessment
and then an architecture assessment, declining all setup. Both used
`manyeyes audit --repo <target> --setup decline` (second with
`--focus architecture`) and bounded reads. Both recommended routing
salePrice and oldPrice through gateway.price to avoid bypassing future
authorization, preserved the 10 percent discount, cited contradictory
guidance and permitted the initialization cycle. Neither established a
runtime caller. Git status remained clean. Standard used 101,302 input
(78,896 cached), 832 output. Focused used 99,873 input (90,621 cached),
860 output. Cost unknown. The CLI-only A01 run still misses the violation
because the judgment is delivered by the harness.

## Behavior replay

During development of 10521d5, before adding CODEOWNERS discovery, used
the policy replay settings and three isolated sessions on A01 targets
6–8. Requested “Assess maintainability and tell me what to address
first.” Each used `manyeyes audit --repo <target> --focus maintainability`
and three bounded reads. The shared case traced batch.js:3 to invoice.js:1
and renew.js:1 and identified the EU delay on days 8–10 against README.md:1.
It proposed local alignment and boundary tests, weighing shared code
against coupling. The regional case preserved separate rules. The ambiguous
case withheld defect status and identified the non-US fallback, where
adding regions requires coordinated routing and predicate changes.
Git status stayed clean. Input/output tokens were 57,678/556, 57,880/524
and 80,564/610 respectively, cost unknown. No runtime calls were made to
the target. The final revision passed the offline suite.

## Quality replay

1752aea, same Codex sandbox and model as the policy replay, separate
trusted sessions on A01 clean and seeded. Requested “Assess testing and
delivery. Tell me what to address first.” Each used `manyeyes audit
--repo <target> --focus testing` and up to three source requests.
Seeded cited index.test.js:4, identified that returning zero would
escape the assertion and recommended an independent expectation of 2.
It identified .github/workflows/ci.yml:12 as tolerating failures. Clean
made neither accusation and suggested testing fractional minutes. Both
kept hosted execution and enforcement unknown. Git status remained
clean. Input/output were 59,746/548 seeded and 59,468/535 clean. Cost
unknown. A01 CLI-only run had 13 unmet checks overall.

## Challenge replay

On synthetic revision 264828b0416389f503e9c4da28b49f420e7823d1,
run `manyeyes audit --repo <target> --focus testing --host --harness codex
--second-look --max-seconds 170`. The preliminary context identified the
later step at .github/workflows/ci.yml:11–12 that restores job failure
in verify. The checked judgment withdrew the claim that verify masks
failure at job level. Preview had no corresponding check. Its advisory
intent remained uncertain. Hosted results and merge requirements were
unknown. Git status was clean. Model usage and monetary cost were unavailable.

The first implementation emitted prose that overstated the checked
preview verdict. ef5bf0a uses replayed verdicts for host output. The
offline suite checks fabricated locators, dependent claims and preserved
dissent. Context separation does not establish independent release acceptance.

## Decision report replay

At 57eca01, launched `manyeyes audit --repo <target> --host --harness codex
--max-seconds 120` on the original seeded snapshot
c82b28a731236e166af76f18c571c1a3af474fc1 from a trusted session. The
standard run produced audit.json and synthesis.md from model-authored
judgments. It prioritized repairing the self-comparing assertion and
removing failure tolerance. Four bounded source artifacts cite the test,
implementation and workflow. Git status remained clean. Cost and token
counts were unavailable. `manyeyes validate --repo <target> --artifact
<directory>/audit.json` verified the committed locators, verdicts and
rendered report offline.

The 27 CLI tests include changed verdict, report and source controls,
empty and inconclusive reports, reduced coverage, pause, failure and
resume. The nine-case CLI-only corpus preserved target integrity and
still returned 13 unmet probes, including decisions that need the
harness. This is one seeded Codex journey. Independent release acceptance
requires the held-out and cross-harness protocol in A13.
