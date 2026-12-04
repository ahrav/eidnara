# Spend

What the project has provisioned and what it costs. The owner's limit for committed spend is 1,000,000 USD in total.
Amounts are model calls priced at list prices unless a line says otherwise. Update the table when a run ends or a
resource is provisioned.

## Standing resources

| Resource | Cost | Since | Notes |
|---|---|---|---|
| GitHub Actions on `ahrav/eidnara` | 0 USD (public repository) | | CI and the review-gate check |
| Bedrock model access (profile `bw-bedrock`, `us-west-2`) | pay per call | | Every evaluator and review-panel call goes through it |
| Evaluation host (shared development machine) | not billed to the project | | No dedicated infrastructure is provisioned |

No dedicated infrastructure, credential, or subscription has been provisioned for the project.

## Runs

| Run | Dates | USD | Source of the figure |
|---|---|---|---|
| Capture loop (statement reading, change reading) | 2026-11-29 to 2026-12-03 | about 4,040 | its report: 3,400 through the measurement server, 640 for agent runs; review-panel calls and two agent evaluators are outside the sum |
| Long-project evaluator and delivery loop | 2026-11-30 to 2026-12-04 | about 12,000 | its report; loop leg 1, design, harness, and review-panel calls are outside the sum |
| MVP run | 2026-12-04 onward | see below | this file |

Runs before 2026-11-29 have no recorded total in the sources read for this file.

## MVP run ledger

| Date | Item | USD |
|---|---|---|
| 2026-12-04 | Evaluator A short split, combined build with readings on, one feed | 13.06 |

Review-panel rounds are counted here and are unpriced: the panel records no token totals.

| Date | Change | Rounds |
|---|---|---|
| 2026-12-04 | Incident-case npm cache | 1 |
| 2026-12-04 | Judging halves for a refused batch | 1 |

**Recorded total, all runs: about 16,050 USD.**
