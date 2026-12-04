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
- 2026-12-04: the incident wrappers' npm cache; the `native addon package` job passes without reruns (D4).
- The project records and their gate rule (D6).
- The capture readings are measured on the combined build and stay off (D11).

## In progress

- Judging: a refused request asked again in halves (D3).
- Build inputs: the ONNX Runtime archive from the project's mirror, and the license texts in the payload (D8).
- README with the install path from tarballs (D10).

## Next, in order

1. Cut the evaluation pin and its handoff note once the three changes above are on `main`.
2. Run the long-horizon comparison: Pi alone against Pi with Eidnara at the pin.

## After the MVP

In the order the maintainer would take them. Counts are failing probes on the held-out side of the long-project
evaluator, of 1,268 failing among 3,709 at the default budget with the build of D1 as measured before its review
(`w2/lp/REPORT.md`, parts d and h; `docs/DECISIONS.md` says where the `w2/` reports are); items without a count are
unsized.

1. Capture of a pasted log with its lead-in sentence: 536 probes have no stored row.
2. Tokens per block row: the `mem_<32 hex>` handle costs 23 tokens a row, a third of the block (`w2/lp/REPORT.md`,
   part l); 99 probes fail with their row out at the budget.
3. Changed statements: 104 failing probes of that type, of which 33 are applied wrongly (30 before the element and
   the marks). A mark that follows a replacement and the session review (#1251) both act here.
4. Capture of standing statements in lists and structured messages: 173 probes fail on a statement stored in a
   search-only kind. The capture readings raise standing statements delivered by 25 points on their loop set and
   lose 7.6 points of typed rules followed in long histories (D11); the next loop starts from their review
   findings.
5. The daemon's guidance text on Pi (D9): unsized; its probes can run on stores that are already fed.
6. The history fold: 12 failing probes; it needs harder evaluation items before a loop can size it.

## Maintenance debts

- Line citations in `docs/properties/` conflict on every merge of two branches that touch the same source file. A
  citation by symbol name would remove that cost.
- OpenCode's plugin package declares an open-ended peer range for `@opentui`, so every fresh OpenCode start in a test
  installs whatever the registry serves that day.
- The packages are not on the npm registry (D10).
- The scheduled CI job that builds with the latest dependency versions failed on each weekly run from 2026-11-02
  to 2026-11-30. On 2026-11-30 the cause was `napi-derive`, which did not compile against the latest `syn`.
- The plugin log under the temporary directory grows without a bound.
- `eidnara daemon start` reports `harness_unavailable` without the reason when the credential source does not
  resolve.
- A review flagged the HTTP client of the pinned Bun 1.3.14, which `scripts/host-inputs.ts` downloads with; the
  claim is unverified, and every download is checked against the locked SHA-256.
