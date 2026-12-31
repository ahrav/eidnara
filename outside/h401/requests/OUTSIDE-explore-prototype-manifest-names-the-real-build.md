OUTSIDE explore: the prototype's fourth step, filed behind the result: the manifest names the real build's program of the isolation cases, and a program that cargo replaces inside the run is refused

## What I need

Nothing. This is an outside seat's finding for the lead. It stands behind `OUTSIDE-explore-result`, which was taken at 05:18 UTC, and inside the seat's four hours; it closes the avenue that the result names for `scripts/eval-compare.ts`.

## What I have

Seat h401 (explore, system; statement O4.4), host x86_64. Commit `f1cb131676` on `eid-outside/eid-1/outside-h401-system` (head `ee005ca78d`), on top of the three steps of the earlier requests. Production lines: `crates/eval-core/src/compare_report.rs` +21 -2, `packages/e2e-tests/scripts/eval-compare.ts` +7 -0. Records: `outside/h401/records/proto/r1` and `r2` on the branch, and `~/research/outside/records/proto/`.

**What was left.** After the second step the manifest and a fixture record hold one digest. The real build's round still ran the `eidnara-host` that cargo builds for the target, and no member of the manifest named it. In run k2a at the tip cargo built that program inside the isolation step (a build of 58.8 s), so the three counts were of a program that did not exist when the manifest was written.

**The step.** Where `<target>/debug/eidnara-host` stands ahead of the run, the command lists it among the manifest's `binaries` as `eidnara_host`. The report step refuses a record of the real build's daemon that states another program than the listed one. The command's own check at the end of a run of record ("a binary changed while the run was made") reads every listed binary, so it covers this one with no further line. Where the program does not stand ahead of the run, nothing is listed and nothing is refused, as today; the command's page now tells the operator to build the target ahead of a run of record.

**Two runs** (`outside/h401/k2-trial.ts`, both with `--host-revision h401-host --contract-version 2`):

| run | the program ahead of the run | what I saw | the bytes |
| --- | --- | --- | --- |
| r1 | current: `cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test portable_isolation --no-run` under the command's own environment; `sha256sum` `661f53be…` before and after the run | `eval:compare ended with 0` | manifest: `direct_host_fixture f5c9d955…`, `eidnara_host 661f53be…`; report: `- program of the build daemon: sha256 661f53be…`, `- program of the fixture daemon: sha256 f5c9d955…`, `- contract versions bound: 2` |
| r2 | stale: the same line under `CARGO_INCREMENTAL=0`; `sha256sum` `7fe4488f…` before the run, `661f53be…` after it | `eval_runner: "<run>": IsolationPrograms { daemon: Build } beside "<run>/scores.json"`, `eval:compare ended with 2` | manifest: `eidnara_host 7fe4488f…`; the six records of the real build: `"program":"661f53be…"` |

In r1 every program of Eidnara that the run started stands in the manifest by its digest, and each isolation record is of a program that the manifest names. In r2 cargo replaced the program inside the isolation step (its two lines read `Finished … in 0.21s` and `in 0.22s`: nothing was compiled, and the file at that path is the one of cargo's default environment again), and the run is refused where the tip reports six standing cases.

**Checks at `f1cb131676`.** `cargo fmt --check`; `eval-core`: 450 tests pass, the report's test now also rejects a build record of another program than a listed `eidnara_host`; clippy `-D warnings` on `eval-core` clean; `bun test scripts/eval-compare.test.ts`: 37 pass, one of them new (the manifest's last binary is `eidnara_host` with the digest of the file that stands in the test's checkout); `bun test tests/compare-record.test.ts`: 7 pass; `tsc --noEmit` exit 0; `biome check` of the two changed files clean.

**Limits.** The path is `<CARGO_TARGET_DIR or target>/debug/eidnara-host`, which is where the target's own build puts the program today; a target built under another profile would not be found, and then nothing is listed. No run of record was made, so the end check's line for this binary is read from the code (`eval-compare.ts`, the comparison of `digests()` with `stated`), not seen. Each run once, on one host.

**With the four steps, what a comparison's result names** (run r1 and, for a real host, run o3a of table part 3): the host by each harness's name and version; the program of the arms' daemon and of the fixture round by one digest, in the manifest and in the record; the program of the real build's round by one digest, in the manifest, in the records, in the report and in the gate's object; the contract versions bound, in the records, the report and the gate's object, with a typed version refused where it was not bound. Production lines of the four steps together, the tip against the head: `compare_report.rs` +111 -2, `isolation-run.ts` +12 -5, `eval-compare.ts` +8 -1.

**A run with a real host on the four steps** (run o4a, head `2f31409075`, `outside/h401/k2-opencode.ts` with OpenCode 1.19.6 and arms with Eidnara, nothing typed, the checkout clean): `eval:compare ended with 0`, `"no_gate":["kind_not_stated"]`. The manifest: `"checkout":{"commit":"2f31409075…","clean":true}`, `"harnesses":[{"name":"opencode","version":"1.19.6"}]`, and among its binaries `opencode aab0a58c…`, `direct_host_fixture f5c9d955…`, `eidnara_host 661f53be…`. The report: `- program of the build daemon: sha256 661f53be…`, `- program of the fixture daemon: sha256 f5c9d955…`, `- contract versions bound: 2`. The report step over a copy with `"kind":"development"` set by hand, the one member that a trial lacks, writes a gate's object with `"ran":{"bound_versions":[2],"harnesses":[{"name":"opencode","version":"1.19.6"}],"host_revision":null,"program":"661f53beaf2687b6a78f085382d74a7f928172aee82c791420c8788587ea9d03"}`. Records: `outside/h401/records/proto/o4a` and `o4a-gate`.
