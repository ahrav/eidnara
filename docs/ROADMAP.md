# Roadmap

## The MVP

Eidnara is ready for the long-horizon comparison (Pi alone against Pi with Eidnara, and other harnesses) when all of
these hold on `main`:

1. Memory delivery and capture are in the state the public evaluators support, with no open pull-request stack whose
   outcome would change the default configuration.
2. Every guard a kept change was measured against holds, or its breach is recorded in `docs/DECISIONS.md` with the
   reason it was accepted.
3. CI is green on `main` and the required jobs pass without reruns.
4. A user on Linux x64 can install from release tarballs, run setup and doctor, and complete a Pi session with
   Eidnara active. The README states how.
5. An evaluation pin (a branch and a handoff note for the campaign) names the build, its configuration keys, its
   model calls, and its known limits.

## Done

- 2026-12-04: the left-out element and the standing marks are on `main` (D1).

## In progress

- CI: the `native addon package` job's two slow incident wrappers (D4).
- Judging: a refused request asked again in halves (D3).
- Combined measurement of the capture readings with the marks, and of the session review beside them (D5).
- Project records and the gate rule for them (D6).

## Next, in order

1. Decide the capture readings and the session review from the combined measurement, and land or close them.
2. Pi delivers the daemon's guidance text; the left-out note names the right tool on each harness.
3. README and install path verified from tarballs; a live Pi session with Eidnara.
4. Cut the evaluation pin and its handoff note.

## After the MVP

Ranked by the failing probes each would act on, from the held-out side of the long-project evaluator (1,268 failing
of 3,709 with the merged build at the default budget):

1. Capture of a pasted log with its lead-in sentence: 536 probes have no stored row.
2. Tokens per block row: the `mem_<32 hex>` handle costs 23 tokens a row, a third of the block; 99 probes fail with
   their row out at the budget.
3. Changed statements: a mark that follows a replacement; "applied wrongly" rose by 18 probes.
4. Statements stored in a search-only kind: 173 probes.
5. The history fold needs harder evaluation items before a loop can size it.

## Maintenance debts

- Line citations in `docs/properties/` conflict on every merge of two branches that touch the same source file. A
  citation by symbol name would remove that cost.
- OpenCode's plugin package declares an open-ended peer range for `@opentui`, so every fresh OpenCode start in a test
  installs whatever the registry serves that day.
