# Engineering competencies

A competency describes an engineering question and how to answer it. The first release needs these four reusable investigations, invocable separately or through one standard audit. Each should include positive and misleading examples, applicability, evidence requirements, validation and limits. Load only material needed for the task.

## Architecture and design

Reconstruct entry points, component responsibilities, dependency direction and one runtime path. Compare intended and actual boundaries using source, build configuration, diagrams, ADRs, rules and graph evidence. Trace a boundary crossing to a concrete change or failure consequence. Check for legitimate adapters, generated bindings and explicit exceptions. A cycle alone establishes a graph fact. If intent is ambiguous, state the risk as conditional and explain the missing decision. Return a compact map and supported trade-offs.

## Maintainability

Start from repeated decisions, change patterns and ownership. Look for business behavior that varies across callers, complex control flow, hidden coupling and costs of changing an abstraction. Trace an input through each implementation. Check tests and documentation for independent policies or intentional migration states. Preserve legitimate differences. Explain whether local alignment, a test, extraction or leaving the design alone is appropriate. A raw similarity score cannot settle that choice.

## Testing and quality

Identify critical behaviors, assertions, test selection, failure cases and the configuration that actually runs them. Ask what wrong implementation would still pass. Distinguish declared, selected, executed, passing and effective tests. Cite the assertion and a counterexample. Check whether a different layer already protects the behavior. Missing reports leave execution unknown.

## Delivery and operations

Trace changes from build to release. Inspect runtime constraints, lockfiles, wrappers, conditional gates, orchestration and any authorized results. Distinguish command exit, job failure, required check, merge and deployment. Confirm which dependency actually declares a requirement and whether a newer configuration supersedes the evidence. Separate a demonstrated bypass from unknown hosted settings.

## Future competency map

These areas remain part of the product direction. Each needs its own demonstrated cases before a support claim.

| Area | Questions to add |
| --- | --- |
| Software, solution and enterprise architecture | System design, distributed trade-offs, high- and low-level design, fitness and governance |
| Domain and implementation | Domain-driven design, modeling, patterns, paradigms, refactoring, technical debt and modernization |
| Data and integration | Data ownership, consistency, API and event contracts, migrations and interoperability |
| Security and privacy | Threat modeling, trust boundaries, controls, compliance, dependencies and supply chain |
| Performance and economics | Latency, scalability, capacity, cost, technology selection and decision analysis |
| Reliability and operations | Resilience, fault tolerance, cloud, infrastructure, DevOps, SRE, observability and production readiness |
| Engineering enablement | Requirements traceability, testing strategy, standards, documentation, ADRs, developer experience and AI-native engineering |

For future maturity reviews, define evidence per practice. For instance, boundary rules may be documented, observed in source, enforced by a failing check or maintained through reviewed exceptions. Unknown evidence stays visible.
