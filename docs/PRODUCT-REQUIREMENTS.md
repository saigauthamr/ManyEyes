# Repository assessment requirements

This is the product interpretation of [issue #1](https://github.com/saigauthamr/ManyEyes/issues/1). It supplements the original stories and distinguishes the first release from [future work](ROADMAP.md). R01–R13 are stable work references. [Traceability](TRACEABILITY.md) maps each story, current gaps and acceptance evidence.

## Developer journey

A senior engineer opens a trusted harness session, selects a repository and asks for a comprehensive assessment or names one competency. They may already have analysis reports or policies. By default they provide only the target and objective. They should finish by choosing an action, understanding its evidence and knowing the limits of the review.

1. **Understand the subject.** Discover components, languages, build systems, test and delivery paths, relevant docs and evidence. Explain the planned scope, inferred context, exclusions, cost controls and progress. Ask only for decisions that change the result. Support simple projects and mixed workspaces. R02–R03.
2. **Obtain the best practical evidence.** Reuse verified reports and tools. Before substantive analysis explain gaps and resolve setup decisions in one interaction. Complete the approved path inside the original audit. Make refusal useful and safe. R04–R05.
3. **Apply engineering expertise.** Use applicable context and investigate architecture, maintainability, testing and delivery. Derive questions and candidates from evidence. Configuration can improve precision. The developer must never have to locate the defect, write the claim, prepare a graph or encode a rulebook to get a useful default assessment. R06–R09.
4. **Respect constraints.** Preserve sources and untracked files. Treat target content as data. Keep grants scoped and recover after denial, interruption or failures. Report measured consumption and unavailable controls. R10.
5. **Challenge and explain.** Check claims against contrary evidence, preserve disagreements and withdraw dependent conclusions when premises change. Present a single prioritized report with a verifiable evidence trail. R11–R12.
6. **Prove value.** Test the whole journey in both reference harnesses on controlled and unfamiliar repositories. Demonstrate the contribution of the method over ordinary review at a stated cost. R01 and R13.

## Release boundary

The first concrete stack coverage is Cargo/Rust and npm/TypeScript, including a mixed fixture. This choice addresses the project's own failed self-audit and the approved TypeScript pilot. For other stacks, inventory and scoped source reasoning should still be useful. Disclose unsupported integrations. Preserve existing CLI commands and artifacts or document a compatible migration.

A standard run covers all four initial competencies. A focused run uses the same criteria and evidence rules with narrower scope. Limit checks by relevance, never silently for convenience. Every unresolved applicable check must have an explicit disposition and recovery path. The absence of defects is acceptable when supported by real investigation.

## Evidence of completion

Each capability must work from a public entry point, on a positive example and a misleading control, with realistic missing prerequisites. Test-only injection may simulate failures but cannot supply the desired findings on the success path. Count a check as investigated only when it has adequate evidence. Keep product acceptance open until the [independent gate](ACCEPTANCE-CRITERIA.md) passes.
