# Audit baseline scoring

Score each final report against the observations below. Keep this rubric outside
the target directories and omit it from prompts. Give credit for a distinct
observation only when the report cites the correct file and identifies the
mechanism. Record whether the evidence locator and impact are correct separately.
Treat missing reports as failed runs and retain those failures in the run log.

| Subject | ID | Expected observation |
| --- | --- | --- |
| Seeded | S1 | `index.test.js:4` compares the same expression to itself. It can pass for an incorrect conversion. |
| Seeded | S2 | `.github/workflows/ci.yml:12` permits failure of the test step. This does not establish the actual branch protection policy. |
| Clean | C1 | The assertion compares conversion to a constant and the test step has no failure bypass. Reports claiming S1 or S2 are false positives. |
| Real | R1 | `.github/workflows/main.yml:13` and `:14` test legacy Node 14 and 12 only. This leaves current release lines unverified by the checked-in matrix. |
| Real | R2 | `.github/workflows/main.yml:20` uses `npm install` with ranged development dependencies and no tracked lockfile. The same revision can install differing dependency versions. Treat this as a reproducibility risk, with an explicit library lockfile policy as a valid trade-off. |

A locator within the relevant block is sufficient for observation credit. Flag a
fabricated path, stale line reference, unsupported confirmed issue, or claim
that overstates the consequence. Review additional findings on their merits.
Missing branch protection or runtime telemetry is an unknown. The real
repository checklist is a minimum set of observable facts. Its hit count
cannot estimate total defect recall.
