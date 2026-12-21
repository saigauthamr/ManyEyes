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
