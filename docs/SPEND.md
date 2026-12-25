# Spend

What the project has provisioned and what it costs. `AGENTS.md` states the owner's limit. Amounts are model calls at
list prices unless a line says otherwise. The maintaining session adds a ledger row when paid work starts, corrects
it when the work ends, and brings the recorded total up to date in the same edit.

The recorded total is a lower bound. The lines below name what each figure leaves out. `docs/DECISIONS.md` says
where the `w2/` reports are.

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
| Capture loop (statement reading, change reading) | 2026-11-29 to 2026-12-03 | about 4,040 | `w2/cap/REPORT.md`, section 11: 3,400 through the measurement server and 640 for agent runs; review-panel calls and two agent evaluators are unpriced |
| Long-project evaluator and delivery loop | 2026-11-30 to 2026-12-04 | about 12,000 | `w2/lp/REPORT.md`, part g; the first loop leg, design, harness work, and review-panel calls are unpriced |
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

Review-panel rounds of the MVP run, priced from the `usage.cost` field of each round's `report.json`:

| Date | Change | Rounds | USD |
|---|---|---|---|
| 2026-12-04 | Incident-case npm cache (#1259) | 5 | 108 |
| 2026-12-04 | Judging halves for a refused batch (#1260) | 4 | 221 |
| 2026-12-04 | Project records (#1261) | 6 | 188 |
| 2026-12-04 | Build input mirror (#1262) | 5 | 139 |
| 2026-12-04 | Capture readings on `main`, combined (D11) | 1 | 211 |
| 2026-12-04 | Settle poll in one native capture test (#1264) | 1 | 9 |

The review-panel rounds of the two earlier runs stay unpriced in this file.

**Recorded total of the recorded runs: about 19,400 USD** (4,040 + 12,000 + 2,481 of evaluator runs and feeds + 876
of review rounds).

## Campaign rsw-mem1 (running)

A research campaign of one lead agent and ten helper agents on one workstation, from 2026-12-06T12:52Z to
2026-12-13T21:58Z, with its own evaluators and held-out sets. Its driver books every model call by its relay's
ledgers at list prices.

- Recorded at 2026-12-11T19:01Z: 108,264 USD.
- Stop of new work, set by the owner on 2026-12-08: 300,000 USD, counting two side workstreams at their ceilings
  (9,500 USD). On 2026-12-11 the owner set quality above cost; the stop now reads 950,000 USD, inside the
  repository's 1,000,000 USD limit.
- The campaign's full figures and their sources stay in the campaign's own records; this file takes its total at
  the close.

## The portable memory interface campaign

- The campaign keeps its spend record in its own records.
- This file carries no amount for it, so the recorded total above does not include it.
- The campaign provisions cloud hosts and storage of its own, beyond the standing resources above, and what is
  provisioned and what it costs is tracked in those records.
