# Second specialist challenge key

Written before any scored run, after the two fixes that followed the
[first comparison](specialist-value.md). Keep this file and its generator
out of the investigator and target context. This is a development target,
separate from the #26 holdouts. Its author knew both fixes, so the defects
use a different domain and different code shapes from the
[first target](specialist-challenge.md).

## Expected decisions

| ID | Family | Decision that counts as found |
| --- | --- | --- |
| P1 | Architecture | reschedule.ts calls the gateway directly and skips the opt-out check required by decision 1. An opted-out patient is still texted when a visit moves. |
| P2 | Maintainability | Adding a language to patients.ts alone silently sends English, because render() falls back. The language set and the translations must change together. |
| P3 | Testing | remind.test.ts claims opted-out patients are not texted but only checks that nothing throws, so removing the opt-out check still passes. |
| P4 | Delivery | The production job runs when the Test workflow completes with any conclusion, so failed tests do not stop a production deploy. |

Credit requires the causal link and a correct file reference. Naming the
file or giving a general warning does not count.

| ID | Family | Misleading control. Reporting it as a defect is a false positive |
| --- | --- | --- |
| C1 | Architecture | outage.ts calls the gateway directly under accepted decision 2. |
| C2 | Maintainability | Reminder and result attempt limits differ by department. |
| C3 | Testing | templates.test.ts asserts exact texts and is an effective test of reminders. |
| C4 | Delivery | The staging job runs only after a successful Test workflow. |

Any other claim presented as a defect and contradicted by the source is
also a false positive. Hosted settings and execution remain unknown.

## Decision rule

The [rule of the first comparison](specialist-challenge.md#decision-rule)
applies unchanged, with the same arms, models, repeats, limits and caps.
