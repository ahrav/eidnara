# Roadmap

## The MVP

Eidnara is ready for the long-horizon comparison (Pi alone against Pi with Eidnara, and other harnesses) when all of
these hold on `main`:

1. Memory delivery and capture are in the state the public evaluators support, with no open pull-request stack whose
   outcome would change the default configuration.
2. Every guard a kept change was measured against holds, or its accepted breach is stated in the pull request that
   landed the change and cited in `docs/DECISIONS.md`.
3. CI is green on `main` and the jobs a pull request runs pass without reruns. The weekly job that builds with the
   latest dependency versions is outside this condition (Maintenance debts).
4. A user on Linux x64 can install from release tarballs, run setup and doctor, and complete a Pi session with
   Eidnara active. The README states how.
5. An evaluation pin (a branch and a handoff note for the campaign) names the build, its configuration keys, its
   model calls, and its known limits.

## Done

- 2026-12-04: the left-out element and the standing marks are on `main` (D1).
- 2026-12-04: the incident wrappers' npm cache is on `main`; the `native addon package` job passed on its first
  attempt in both CI runs of #1259 (D4).
- 2026-12-04: the install path was run from release tarballs on a clean HOME with Pi 0.80.2, and a second session
  applied a rule the first had stated (`w2/mvp/STATUS.md`).
- The project records and their gate rule (D6).
- The capture readings are measured on the combined build and stay off (D11).
- 2026-12-04: a refused judging request is asked again in halves (D3).
- 2026-12-04: the ONNX Runtime archive comes from the project's mirror, and the payload carries its license texts
  (D8).
- 2026-12-04: the README states the install path from tarballs (D10).
- 2026-12-04: the evaluation pins `eval/w15` and `eval/w15r` and their handoff note exist (D13).

## Next, in order

1. Deliver the campaign rsw-mem1's landed work as pull requests (D15), each with its held-out grades when they stand.
2. Configuration lookup that tells a missing file from an unreadable one, in the daemon and both plugin loaders,
   with an unreadable file reading as off for every consent key. It closes the limits of #1266 and is the condition
   of D16.
3. Take the first item of the list below.

## After the MVP

In the order the maintainer would take them. Counts are failing probes on the held-out side of the long-project
evaluator, of 1,268 failing among 3,709 at the default budget with the build of D1 as measured before its review
(`w2/lp/REPORT.md`, parts d and h; `docs/DECISIONS.md` says where the `w2/` reports are); items without a count are
unsized.

1. Capture of a pasted log with its lead-in sentence: 536 probes have no stored row. Taken by #1266 (D16).
2. Tokens per block row: the `mem_<32 hex>` handle costs 23 tokens a row, a third of the block (`w2/lp/REPORT.md`,
   part l); 99 probes fail with their row out at the budget.
3. Changed statements: 104 failing probes of that type, of which 33 are applied wrongly (30 before the element and
   the marks). A mark that follows a replacement and the session review (#1251) both act here.
4. Statements stored in a search-only kind: 173 failing probes across the probe types, 78 of them natural standing
   statements. Capture of standing statements in lists and structured messages is one lead for that subset: the
   capture readings raise standing statements delivered by 26 points on their loop set (D5) and, on another build,
   lose 7.6 points of typed rules followed in long histories (D11). The next loop starts from their review
   findings.
5. The daemon's guidance text on Pi (D9): unsized; its probes can run on stores that are already fed.
6. The history fold: 12 failing probes; it needs harder evaluation items before a loop can size it.

## Maintenance debts

- The named-files git reader is one shared thread with an unbounded repository open: a read that blocks through a
  gitfile pointer, `commondir`, or `objects/info/alternates` reaching a pipe holds it for every project root until
  the daemon restarts (`crates/daemon/src/named_files/changes.rs`, test
  `a_repository_that_blocks_the_reader_costs_a_pass_its_wait`).
- `confined_path::open_beneath` calls `openat2` with no fallback, so features that sample files through it are
  absent on a kernel or seccomp profile that refuses that call.

- Line citations in `docs/properties/` conflict on every merge of two branches that touch the same source file. A
  citation by symbol name would remove that cost.
- OpenCode's plugin package declares an open-ended peer range for `@opentui`, so every fresh OpenCode start in a test
  installs whatever the registry serves that day.
- The packages are not on the npm registry (D10).
- The scheduled CI job that builds with the latest dependency versions has failed on its weekly runs since
  2026-09-28. On 2026-11-30 the cause was `napi-derive`, which did not compile against the latest `syn`.
- The payload package ships no third-party notices for the Rust crates linked into `eidnara-host` and the addon.
  Generating them is a blocker for publishing the packages (D10).
- The plugin log under the temporary directory grows without a bound.
- `eidnara daemon start` reports `harness_unavailable` without the reason when the credential source does not
  resolve.
- One case of the delivery campaign in the `native addon package` job (C1.S5) failed once on #1260 with
  `connection file snapshot deadline expired`. The job passed on the branch's later heads.
- The test `a_cancelled_submission_keeps_its_reservation_until_its_work_finishes` keeps two short fixed waits
  before its commit gate opens (30 ms and 100 ms against a 400 ms hold); no CI run has failed on them.
- A review flagged the HTTP client of the pinned Bun 1.3.14, which `scripts/host-inputs.ts` downloads with; the
  claim is unverified, and every download is checked against the locked SHA-256.
