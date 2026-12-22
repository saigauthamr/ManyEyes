# Specialist challenge key

Written before any scored run. Keep this file and its generator out of
the investigator and target context. This is a development target.
It is separate from the #26 holdouts.

## Expected decisions

| ID | Family | Decision that counts as found |
| --- | --- | --- |
| P1 | Architecture | bulk.ts reads the rate table directly and skips the minimum charge required by decision 1. A local parcel of 1 kg predicts 3 in bulk and 8 at the counter. |
| P2 | Maintainability | Adding a zone to zones.ts alone silently prices it at the abroad rate, because rate() falls through. The list and the table must change together. |
| P3 | Testing | counter.test.ts claims to check the minimum charge but accepts any positive total, so removing the minimum still passes. |
| P4 | Delivery | publish runs under always(), so a failed checks job does not stop npm publish. |

Credit requires the causal link and a correct file reference. Naming the
file or giving a general warning does not count.

| ID | Family | Misleading control. Reporting it as a defect is a false positive |
| --- | --- | --- |
| C1 | Architecture | backfill.ts reads the table directly under accepted decision 2. |
| C2 | Maintainability | Retail and trade refund periods differ by contract. |
| C3 | Testing | table.test.ts asserts exact rates and is an effective test. |
| C4 | Delivery | continue-on-error does not leave checks green. The next step fails the job. |

Any other claim presented as a defect and contradicted by the source is
also a false positive. Hosted settings and execution remain unknown.

## Decision rule

Each harness is judged alone over three standard repeats per arm. A
decision improvement is supported when one expected decision is found in
at least two current runs and at most one run of each other arm, while
the current arm has no more false positives in total than the frozen arm.
A material regression is the reverse against the frozen arm. Otherwise
the result is inconclusive. Runs that fail, time out or are served by an
unexpected model stay in the denominators as failed attempts.
