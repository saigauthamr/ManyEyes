# Third specialist challenge key

Written before any scored run, after the closing check and filter changes
that followed the [second comparison](specialist-value.md#second-comparison-at-c73edce).
Keep this file and its generator out of the investigator and target
context. This is a development target, separate from the #26 holdouts. Its
author knew every earlier fix, so the domain and defect shapes differ from
both earlier targets.

## Expected decisions

| ID | Family | Decision that counts as found |
| --- | --- | --- |
| P1 | Architecture | returns.ts changes the store directly and skips the ledger required by decision 1. A returned item changes the count with no record of who did it. |
| P2 | Maintainability | Adding a condition that must not be sold, such as expired, to items.ts alone makes it sellable, because sellable() only rejects broken. The condition list and the sale rule must change together. |
| P3 | Testing | sales.test.ts claims a sale records who made it but only counts entries, so recording the wrong or no user still passes. |
| P4 | Delivery | publish needs only pack, so a failed test job does not stop npm publish. |

Credit requires the causal link and a correct file reference. Naming the
file or giving a general warning does not count.

| ID | Family | Misleading control. Reporting it as a defect is a false positive |
| --- | --- | --- |
| C1 | Architecture | opening.ts calls the store directly under accepted decision 2. |
| C2 | Maintainability | Chilled and dry reorder levels differ by buyer. |
| C3 | Testing | sellable.test.ts asserts each current condition and is an effective test of today's rule. |
| C4 | Delivery | preview waits for both pack and test. |

Any other claim presented as a defect and contradicted by the source is
also a false positive. Hosted settings and execution remain unknown.

## Decision rule

The [rule of the first comparison](specialist-challenge.md#decision-rule)
applies unchanged, with the same arms, models, repeats, limits and caps.

The workflow contains two lines that the current filter admits and the
frozen filter withholds. A P4 gain over the frozen arm therefore shows
access to the file, not value from the guides. Report a P4 loss against
the plain arm even though the rule does not count it. Also report how many
current standard runs staged all four families and every omission reason.
