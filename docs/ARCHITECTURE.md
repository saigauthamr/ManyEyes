# Architecture and responsibility boundaries

## Current baseline

The Rust CLI inspects committed Git data, persists checks and validates artifacts. A portable skill currently delegates target inspection to those checks. Separate commands handle setup and supplied claims. See the [gap register](TRACEABILITY.md) and [Rust decision](adr/0001-use-rust-for-the-cli.md).

## Target flow

```text
Developer → trusted harness → portable audit workflow
                              ├─ context and scope → preflight → consent
                              ├─ focused investigations ↔ bounded evidence access
                              └─ challenge → synthesis → validated report
Rust CLI → Git snapshot, tool resolution, grants, evidence, checkpoints, validation
```

- The harness supplies model access, dialogue and supported delegation. A thin adapter translates discovery, invocation, progress and permissions. The audit skill routes intent and requests bounded evidence. Give it a safe read interface before widening inspection. Never solve the current limitation by granting unrestricted shell access.
- An orchestrator selects activities from the objective. A coordinator is useful only where a group of related investigations needs scheduling. A specialist applies a procedure with an explicit question and expected evidence. One context can handle several activities. Justify concurrency by independence, uncertainty and budget.
- Portable skills define how to investigate. Knowledge holds criteria, applicability, trade-offs and counterexamples. Rulebooks express project expectations. Tool adapters normalize observations. Keep these responsibilities separately testable without requiring separate services.
- Rust owns deterministic collection, provenance, validation and persistence. It searches the whole eligible snapshot, returns bounded results that state their coverage ([0008](adr/0008-repository-wide-retrieval.md)), prints a project map of paths and counts instead of chosen source ([0009](adr/0009-project-map.md)), applies sensitive-path exclusions, handles setup and explains missing evidence. It cannot infer from a matching quotation alone that a conclusion is sound.
- The investigator produces candidate claims and recommendations. The challenger tests causal links. Synthesis consumes validated claims, deferred items and coverage, and emits a report that can be checked without another model call.

## Contracts and trust

Record subject identity, commit, worktree inclusion or exclusion, inputs and fingerprints, criterion and policy versions, model and tool versions where observable, activity state, grants, spend and limits. Evidence needs an ID, source locator, scope, collection method, revision or time and verification state. Claims reference evidence and premises. Reports retain provenance and disclose missing inputs. Preserve old artifacts with versioned readers or explicit migration instructions.

Keep state outside the target. A repository file, supplied report or resumed checkpoint cannot grant itself execution, network or write privileges. Bind grants to the subject, activity and version. Revalidate scope, authority, integrity and freshness before reuse. If isolation fails, halt the affected operation and explain options. Minimize captured source and secrets. Use atomic checkpoint writes and tolerate retries.

## Extensions and portability

Add a competency through a discoverable procedure, relevant knowledge, required and optional evidence capabilities, output contract and fixture pair. A new tool declares platform, license, version, provenance, grants, installation, probe, alternatives and normalized output. A new workflow composes these parts. Start with documented directories and contracts. Introduce a registry or independent runtime only if real workflows justify it.

Use Agent Skills for procedures. Evaluate Agent Plugins for packaging and MCP for tools where they reduce duplication. Track format compatibility, maintained native setup and verified end-to-end behavior separately. For each harness test discovery, plugins, hooks, permission inheritance, tool access, context isolation, state, programmatic execution, delegation and parallel limits. Unknown features must fall back safely. Keep one methodology and one conformance suite.

Before adding code or content, review a pinned upstream revision, technical fit, maturity, usability, extension cost and maintenance. Record adopted files, origin, modifications, attribution and license or notice duties. In particular the pinned [Engineering Skills benchmark](../evals/audit-baseline/README.md) distinguishes CC BY 4.0 text from MIT code. Preserve those terms if adapting content.
