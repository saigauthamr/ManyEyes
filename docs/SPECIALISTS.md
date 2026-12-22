# Engineering knowledge and specialist skills

[Milestone 1](https://github.com/saigauthamr/ManyEyes/milestone/1) is part of [#1](https://github.com/saigauthamr/ManyEyes/issues/1). Complete it before independent acceptance in [#26](https://github.com/saigauthamr/ManyEyes/issues/26). Start from the [pre-specialist snapshot](https://github.com/saigauthamr/ManyEyes/tree/c4e4cbeec1d68caf13e0e9c3e0d7902f22ec3347). The existing audit already performs bounded source investigation, tool preflight, optional second review and synthesis. Preserve those capabilities.

## Developer journey

An engineer in Claude Code or Codex asks “Which failures could still reach a release?” ManyEyes should select delivery, explain the scope and material evidence gaps, load relevant guidance, trace the actual path and return a decision with citations. The same investigation must be available explicitly by name. A comprehensive audit composes applicable specialists without making the developer select or configure them individually.

The trusted harness reasons over evidence. The Rust CLI enforces collection boundaries, records provenance and validates artifacts. Knowledge explains when a principle matters, why it can fail and what evidence can overturn a diagnosis. A specialist skill describes how to investigate. An agent supplies an execution context. Each specialist must work in one context. Use a separate perspective only where justified under [ADR 0005](adr/0005-review-context.md).

## Scope and cost

- Implement the four initial [competencies](COMPETENCIES.md) first. Record extension points for domain modeling, design principles, data and integration, APIs, distributed systems, reliability, privacy, security, performance, scalability, infrastructure, SRE, observability, production readiness, modernization, economics and AI-native engineering. Show planned capabilities separately from verified support.
- Use one portable methodology. Keep harness-specific names, discovery and packaging thin. Preserve existing audit invocations, including the testing focus and host resume path. Choose the simplest discoverable syntax each harness supports and document the literal commands.
- Load the catalog and shared safety instructions first. Load only the relevant guides after routing, in bounded stages for a standard run. Measure overhead separately from source evidence and generated output. Report missing metering. Avoid automatic fan-out, paid benchmark loops and full knowledge dumps.
- Retain the existing read-only defaults, explicit grants and trusted-session boundary. Project evidence cannot install skills or change routing authority. Do not pass private project material to research tools, public fixtures or new providers.
- Use the public CLI and skill journey, paired positive and clean cases, renamed targets and denied or missing evidence. The answer key stays outside the target and model context. Focused tests and recorded replays are the default. Reserve live runs for behavior that cannot be verified offline. Stop for a decision before materially increasing spending or changing permissions.

## Working order

Start with K01. K02 and K03 establish a real delivery path. K04–K07 can then land separately in any order. K08 combines their evidence. K09 decides whether the added knowledge improves developer decisions. Use native blockers and record evidence in [traceability](TRACEABILITY.md#specialist-milestone). Keep the original R01–R13 evidence intact.

### K01

[Evaluate reusable engineering knowledge and freeze the comparison baseline](https://github.com/saigauthamr/ManyEyes/issues/27)

Give a contributor a defensible reuse decision and a cheap way to measure what specialist knowledge adds.

### K02

[Ship a versioned knowledge catalog and one usable investigation guide](https://github.com/saigauthamr/ManyEyes/issues/28)

Let a contributor add a criterion once and a reviewer discover when to use it without loading its full contents.

### K03

[Expose focused skills and load only relevant knowledge in both harnesses](https://github.com/saigauthamr/ManyEyes/issues/29)

Let a developer ask for delivery review directly or through the audit entry point and reach the same procedure with bounded context.

### K04

[Build the architecture specialist around actual design trade-offs](https://github.com/saigauthamr/ManyEyes/issues/30)

Let an architect invoke a focused review that reconstructs responsibilities, explains a boundary crossing and identifies when intervention is justified.

### K05

[Build the maintainability specialist around behavior and cost of change](https://github.com/saigauthamr/ManyEyes/issues/31)

Let a maintainer find a real change risk without supplying the duplicate implementations or a comparison sheet.

### K06

[Build the testing specialist around behaviors that faulty code can escape](https://github.com/saigauthamr/ManyEyes/issues/32)

Help a developer distinguish test presence, actual selection and effectiveness for a meaningful behavior.

### K07

[Complete the delivery specialist with release-path and runtime reasoning](https://github.com/saigauthamr/ManyEyes/issues/33)

Show a team which failures can reach a release and what additional evidence would change that judgment.

### K08

[Compose the four specialists into one budgeted assessment](https://github.com/saigauthamr/ManyEyes/issues/34)

Return a single decision report from one request, with traceable contributions from each applicable competency.

### K09

[Measure specialist value and cost before independent acceptance](https://github.com/saigauthamr/ManyEyes/issues/35)

Give the maintainer a reproducible decision on which specialist procedures to retain or revise before the release evaluation.

## Completion

The user can start from an unfamiliar repository and obtain a focused or comprehensive assessment without supplying defect locations, custom rule JSON or claim sheets. Show a finding or corrected interpretation that changes a real decision, plus a clean case where the specialist avoids a plausible false positive. Compare against the frozen prior workflow with comparable budgets. Cite the investigation path and limitations. If gains are unclear, retain the evidence and leave K09 open. Independent product acceptance still requires the separate [release protocol](ACCEPTANCE-CRITERIA.md#release-decision).
