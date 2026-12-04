# Roadmap

## The MVP

Eidnara is ready for the long-horizon comparison (Pi alone against Pi with Eidnara, and other harnesses) when all of
these hold on `main`:

1. Memory delivery and capture are in the state the public evaluators support, with no open pull-request stack whose
   outcome would change the default configuration.
2. Every guard a kept change was measured against holds, or its accepted breach is stated in the pull request that
   landed the change and cited in `docs/DECISIONS.md`.
3. CI is green on `main` and the required jobs pass without reruns.
4. A user on Linux x64 can install from release tarballs, run setup and doctor, and complete a Pi session with
   Eidnara active. The README states how.
5. An evaluation pin (a branch and a handoff note for the campaign) names the build, its configuration keys, its
   model calls, and its known limits.

## Done

- 2026-12-04: the left-out element and the standing marks are on `main` (D1).
- The project records and their gate rule (D6).

## In progress

- CI: the `native addon package` job's two slow incident wrappers (D4).
- Judging: a refused request asked again in halves (D3).
- Build inputs: the ONNX Runtime archive from the project's mirror (D8).
- Combined measurement of the capture readings with the marks (D5).

## Next, in order

1. Decide the capture readings from the combined measurement, and land or close them.
2. README and install path verified from tarballs; a live Pi session with Eidnara.
3. Cut the evaluation pin and its handoff note.

## After the MVP

In the order the maintainer would take them. Counts are failing probes on the held-out side of the long-project
evaluator, of 1,268 failing among 3,709 at the default budget with the build of D1 as measured before its review
(`w2/lp/REPORT.md`, parts d and h; `docs/DECISIONS.md` says where the `w2/` reports are); items without a count are
unsized.

1. Capture of a pasted log with its lead-in sentence: 536 probes have no stored row.
2. Tokens per block row: the `mem_<32 hex>` handle costs 23 tokens a row, a third of the block; 99 probes fail with
   their row out at the budget.
3. Changed statements: 104 failing probes of that type, of which 33 are applied wrongly (30 before the element and
   the marks). A mark that follows a replacement and the session review (#1251) both act here.
4. Statements stored in a search-only kind: 173 probes. The capture readings act on part of them.
5. The daemon's guidance text on Pi (D9): unsized; its probes can run on stores that are already fed.
6. The history fold: 12 failing probes; it needs harder evaluation items before a loop can size it.

## Maintenance debts

- Line citations in `docs/properties/` conflict on every merge of two branches that touch the same source file. A
  citation by symbol name would remove that cost.
- OpenCode's plugin package declares an open-ended peer range for `@opentui`, so every fresh OpenCode start in a test
  installs whatever the registry serves that day.
- The packages are not on the npm registry (D10).
