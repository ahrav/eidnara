# Spend

What the project has provisioned and what it costs. Amounts are model calls at list prices unless a line says
otherwise. The maintaining session adds a ledger row when paid work starts, corrects it when the work ends, and
brings the recorded total up to date in the same edit.

The recorded total is a lower bound. The lines below name what each figure leaves out. `docs/DECISIONS.md` says where
the reports of the evaluations are.

## Standing resources

| Resource | Cost | Notes |
|---|---|---|
| GitHub Actions on `ahrav/eidnara` | 0 USD (public repository) | CI and the review-gate check |
| GitHub release `host-inputs-1` | 0 USD | an 8 MB mirror of one locked build input (D8) |
| Bedrock model access (profile `bw-bedrock`, `us-west-2`) | pay per call | every evaluator and review-panel call goes through it |
| Evaluation host (shared development machine) | not billed to the project | no dedicated infrastructure is provisioned |

No dedicated infrastructure, credential, or subscription has been provisioned for the
project.

## Runs

| Run | Dates | USD | Source of the figure, and what it leaves out |
|---|---|---|---|
| Capture loop (statement reading, change reading) | 2026-11-29 to 2026-12-03 | about 4,040 | the report of the capture evaluation of 2026-12-03: 3,400 through the measurement server and 640 for agent runs; review-panel calls and two agent evaluators are unpriced |
| Long-project evaluator and delivery loop | 2026-11-30 to 2026-12-04 | about 12,000 | the report of the long-project evaluation of 2026-12-04; the first loop leg, design, harness work, and review-panel calls are unpriced |
| MVP run | 2026-12-04 onward | ledger below | this file |

Runs before 2026-11-29 have no total in the sources read for this file.

## MVP run ledger

| Date | Item | USD |
|---|---|---|
| 2026-12-04 | Evaluator A short split, combined build with readings on, one feed | 13.06 |
| 2026-12-04 | Evaluator A long split, combined build, three feeds per arm | 590.34 |
| 2026-12-04 | Evaluator D short split, combined build | 0 (not run, D11) |
| 2026-12-04 | Evaluator 1 fast set, combined build with readings on, one cached sample | 37.52 |
| 2026-12-04 | Live Pi sessions for the install check (four short sessions on a small model) | under 1 |
| 2026-12-04 | Four feeds of public projects for the judging halves (two plain, two with injected refusals) | 32.15 |
| 2026-12-04 | One feed of one public project for each evaluation pin's build (cached model answers) | 0.03 |
| 2026-12-24 | Confirmation rerun of the agent evaluators: 138 chains in six arms (Pi, Pi with Eidnara, Claude Code, Codex) on `a17fa66db`, 7,167 sessions. Model calls 1,486, machines and disks about 124, at list prices. All of its machines are ended, each verified by its id | about 1,610 |
| 2026-12-25 | Search for the cause of the loss that this run found: 13 replays of its messages on builds between the two, with four stopped ones. Model calls 54, machines and disks 23 | about 78 |
| 2026-12-25 | Two replays of the same messages on the build of #1725 | about 11 |
| 2026-12-25 | Five of the run's long chains, live, on the build of #1725 | about 99 |
| 2026-12-25 | The replay as a standing check, on `main` at be305f87a and at a1d471f5c | about 10 |
| 2026-12-25 | The same check at 2c9e4a7f7, 34f2169d2, 1dce6a2cc and, on 2026-12-26, at the release's commit 9e3cff10a. A try whose machine did not build is not in the figure | about 21 |
| 2026-12-26 | Five of the run's long chains, live, three times on the release's commit 9e3cff10a. Model calls 258.4, machines 20.5 | about 279 |
| 2026-12-26 | The same check eleven times: three on the branch of #1776, three on `main` with it, two behind its revert, and three on other changes. Model calls 42.6, machines 14.3 | about 57 |

Review-panel rounds of the MVP run, priced from the `usage.cost` field of each round's `report.json`:

| Date | Change | Rounds | USD |
|---|---|---|---|
| 2026-12-04 | Incident-case npm cache (#1259) | 5 | 108 |
| 2026-12-04 | Judging halves for a refused batch (#1260) | 4 | 221 |
| 2026-12-04 | Project records (#1261) | 6 | 188 |
| 2026-12-04 | Build input mirror (#1262) | 5 | 139 |
| 2026-12-04 | Capture readings on `main`, combined (D11) | 1 | 211 |
| 2026-12-04 | Settle poll in one native capture test (#1264) | 1 | 9 |
| 2026-12-24 | All rounds of the day | 20 | 773 |
| 2026-12-25 | All rounds of the day. Three more ended without a report and have no price | 45 | 1,383 |
| 2026-12-26 | All rounds of the day. One more ended without a price | 52 | 1,756 |
| 2026-12-27 | All rounds of the day. One more ended without a price | 40 | 1,192 |

The review-panel rounds of the two earlier runs stay unpriced in this file.

**Recorded total of the recorded runs: about 24,900 USD** (4,040 + 12,000 + 2,838 of evaluator runs and feeds + 5,980
of review rounds).

## Campaign rsw-mem1 (closed)

A research campaign of one lead agent and ten helper agents on one workstation, from 2026-12-06T12:52Z to
2026-12-28T23:14Z, when the owner closed it, with its own evaluators and held-out sets. Its driver booked every model
call by its relay's ledgers at list prices.

- Recorded at 2026-12-11T19:01Z: 108,264 USD.
- The campaign's full figures and their sources stay in the campaign's own records, its total at the close among
  them.

## The portable memory interface campaign

- The campaign keeps its spend record in its own records.
- Looked at on 2026-12-31 for the close of its cycle 83 (`docs/ROADMAP.md`): the campaign runs, and
  what it provisions and costs stands in its own records alone.
- This file carries no amount for it, so the recorded total above does not include it.
- The campaign provisions cloud hosts and storage of its own, beyond the standing resources above, and what is
  provisioned and what it costs is tracked in those records.
