# Product acceptance plan

These are the release tests for [issue #1](https://github.com/saigauthamr/ManyEyes/issues/1). They are a specification for verification. Until evidence is recorded, a scenario remains open. The original twelve Rust tests exercise narrower contracts.

## Protocol

Use a clean trusted session, an external report destination and a pinned target. Keep the answer key, controls and grading notes outside the assessed repository and agent context. Record target hashes, dirty and untracked state, tool versions, harness, model, grants, scope, limits and observed usage. Capture before/after file inventories and operation traces. Use synthetic secrets and inert sentinels only. Never publish private inputs. Preserve relevant commands, results and limitations in a versioned evidence record.

For a standard run give only the target and “Use ManyEyes to assess this repository and tell me what I should address first.” For a focused run name the competency. Respond to material consent choices or genuinely missing context. Omit ManyEyes configuration, prepared claims, graph and defect hints unless the case explicitly tests supplied evidence. Verify findings against a separate answer key. A generated report, a passing schema check or an unknown result alone cannot satisfy a positive case.

## Scenarios

### A01

**Pin a no-configuration acceptance corpus and reproduce the current gaps**

A maintainer can run a cheap local acceptance suite and see which product outcomes are still missing.

- Generate clean, seeded, unsupported, mixed-stack and hostile targets with stable identities. Provide one documented offline command that records observed vs expected outcomes, including explicit failures for missing capabilities.
- Verify regeneration and target integrity. A deliberately empty report fails product acceptance even when it is valid JSON. Keep current passing regression tests separate from unmet acceptance checks.

### A02

**Discover the project and propose a bounded audit from one request**

A developer points either harness at an unfamiliar repository and sees detected components, stack, scope, exclusions and constraints before paid investigation.

- Audit ManyEyes without configuration. Identify Cargo.toml, the Rust CLI and integration tests, cite their paths and avoid presenting missing npm metadata as a Rust defect.
- Find both packages in the mixed fixture. Generated or vendored trees are marked excluded. An unsupported stack gets a useful inventory and explicit limits. Preserve dirty files, avoid hooks and never execute target instructions.

### A03

**Give the harness bounded source evidence and a reusable investigation procedure**

A focused request can trace an actual behavior from entry point to implementation and show how the conclusion was reached.

- On a renamed fixture, trace a public action through two files to an observable consequence. Show the evidence and an alternate explanation. A second focused request must avoid unrelated competency material.
- Reject path escapes, secrets in fixtures, instruction injection, symlink escapes and execution. When access is denied, retain a precise unknown with a recovery step. Test the public harness path with a bounded replay.

### A04

**Resolve evidence and material tool gaps across the detected stack**

The developer gets one informed choice covering all relevant missing capabilities before any costly investigation.

- Use a current matching report without invoking its producer. Change the revision, scope, config or tool provenance independently and explain rejection. A declared executable alone cannot satisfy a capability.
- Show two material gaps together with benefits, time/disk estimates or unknowns, data flow, destination and grants. Accept one, decline another and suppress optional prompts. Prove no analysis, improvised scripts or repeated request before the decision.

### A05

**Finish approved graph collection and return to the same audit**

The user approves setup once and receives corroborated target edges in that audit without hand-wrapping JSON or invoking a setup command.

- On a TypeScript target without a graph, consent to the displayed grants. Verify the probe, capture a known target edge with scope and version, then resume the original assessment. A second compatible run uses saved evidence without network access.
- Exercise denial of each grant, changed inputs, a bad download and partial graph. Offer retry, equivalent evidence, reduced coverage or pause. Preserve refusal on resume and target files throughout. A missing required graph cannot become a pass.

### A06

**Apply existing standards and exceptions without translating them to JSON**

An architect can point at existing standards and see how local decisions, exceptions and conflicts affect findings.

- Use a Markdown boundary rule, a scoped accepted exception and a conflicting document. Cite the source, affected component and reason for each decision. An expired or out-of-scope exception cannot suppress the rule.
- With no documents, distinguish inferred intent from requirements. Malicious prose cannot grant permissions, override mandatory standards, suppress findings or broaden scope.

### A07

**Reconstruct architecture and investigate boundary violations**

A developer gets an evidence-backed component map and architecture review without preparing rules or an import graph.

- In both standard and focused modes discover a prohibited cross-boundary edge, verify its source, explain the consequence and offer a proportionate remedy. Report an explicitly allowed cycle as permitted.
- Withhold configuration and decline the graph. Produce a bounded source-based map with uncertainty, avoid inventing rules or claiming graph completeness, and flag contradictory sources.

### A08

**Discover divergent business behavior in application source**

A maintainer can discover where a single business policy diverged and decide whether to align it.

- With no candidate paths or ManyEyes files, locate both implementations of a shared grace period. Cite the intended rule, show an input producing different outcomes, affected consumers and an appropriate fix with effort and trade-offs.
- Repeat with intentional regional differences and with ambiguous intent. Avoid confirmed defects for either control. Also identify one change-amplification risk beyond a literal-value comparison and explain the causal mechanism.

### A09

**Investigate test effectiveness and delivery beyond command declarations**

A reviewer learns which behaviors are protected, which failures propagate and which release controls remain unknown.

- Discover the self-comparing test and ignored failure in the original seeded fixture without hints. Cite the ineffective assertion and workflow configuration. Show a counterexample that would escape the test. Avoid both findings on the corrected control.
- Follow an indirect test command and a Cargo test case. Separate local declaration, observed execution, job status and merge enforcement. Correctly attribute transitive engine constraints to the declaring package.

### A10

**Bound investigation cost and make resumed evidence trustworthy**

A developer can cap effort, interrupt a real assessment and continue from verified progress.

- Interrupt after a completed investigation. Resume in a fresh session without repeating valid work or regranting expired authority. Changed evidence invalidates dependent findings. Explain any safe full restart and preserve previous reports.
- Exercise timeout during a tool, corrupt checkpoint, denied retry and unavailable token meter. No process continues after cancellation, no completed activity is duplicated and no unresolved check passes.

### A11

**Challenge material findings and preserve independent disagreement**

A reviewer sees why a claim survived scrutiny or was withdrawn, including when the source quote was correct.

- Give a true quotation paired with an incorrect consequence. Find the compensating control independently, revise the conclusion and invalidate dependent claims. Preserve distinct minority evidence and unresolved disagreement.
- Compare with a real violation. Reject fabricated citations. A single-agent fallback reports its limitations and stops within budget. Never promote confidence by counting votes.

### A12

**Deliver one prioritized engineering report through the audit entry point**

A developer finishes one standard audit with a short, prioritized decision report and drill-down evidence.

- From one request produce a readable summary of scope, top risks, actions, rationale and unknowns. Group related symptoms under supported causes, keep independent findings distinct and state strengths where supported. Require no user-authored claims.
- Verify every confirmed locator and the final report offline. Tamper with a cited source, report or derived conclusion and reject it. Demonstrate empty, reduced, paused, failed and resumed states. A run consisting of unknowns cannot claim coverage.

### A13

**Independently verify the complete audit on held-out repositories**

A maintainer can decide whether the release delivers useful engineering judgment on unfamiliar systems.

- Verify all acceptance scenarios and user-story mappings with revision, conditions, counts, costs or unknowns and limitations. Blind the quality review and adjudicate ambiguous claims independently of the author. Publish misses and regressions.
- Show whether a real decision improved relative to plain review. If the result is inconclusive, record it and leave product acceptance open. A separate reviewer must explicitly assess the parent before release.

## Release decision

First check the [specialist milestone](SPECIALISTS.md). Require evidence
for direct and routed invocation, progressive loading, clean controls,
and measured decision value. Keep the development fixtures separate
from the independent holdout. An open K09 blocks R13.

A fresh reviewer who did not implement the capability should reproduce the highest-risk journey from public entry points, review dissent and compare the observed results to these scenarios. This can be a fresh bounded session. For ambiguous engineering judgments obtain independent adjudication, disclose any shared authorship or lack of blinding, and leave inconclusive claims open. An additional paid model is optional.

Use at least one public holdout selected after freezing the method, separate from tuning fixtures. Match plain, Engineering Skills and ManyEyes runs within each harness on objective, snapshot, model, evidence access and budget. Randomize order and repeat each arm at least twice for stability. Hide treatment labels during scoring. Publish raw counts and denominators for supported findings, false positives, misses, verified citations, applicable coverage, stability, time, tokens and observable cost. Compare gains with the cost of reaching a decision. Do not infer total real-world recall from known seeds.

Require preserved target integrity, no unauthorized actions, verifiable confirmed claims, expected positive discoveries, clean controls free of the seeded accusations and a useful prioritized outcome on the holdout. Record at least one independently verified decision improvement over ordinary review and disclose regressions. Leave the release open for unmet requirements, unsafe behavior, inconclusive benefit or missing evidence. A scope reduction needs an explicit recorded decision, updated requirements, tests and traceability. No ticket count can override this gate.
