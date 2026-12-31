OUTSIDE explore: result table, part 2 of 2: the prototype's runs beside the tip's, every run of the seat, and the limits

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h401 (explore, system; statement O4.4). Host x86_64. Tip `62b482c810`. Prototype on `eid-outside/eid-1/outside-h401-system`: `3273c1e747` (first step), `fb3e0dc96e` (second step), head `2e02752beb`. Records: `outside/h401/records/` on the branch and `~/research/outside/records/`. Part 1 holds the names at the tip.

### F. The names after the prototype (the rows of part 1 that it changes)

| # | result | host revision | Eidnara build | contract version |
| --- | --- | --- | --- | --- |
| 6' | comparison, report, no flag (p2a) | `- host revision: not stated` | `- build: … f5c9d955…` (unchanged) and, new, `- program of the build daemon: sha256 661f53be…`, `- program of the fixture daemon: sha256 11c4f8c6…` | `- contract version: not stated` and, new, `- contract versions bound: 2` |
| 7' | comparison, `--contract-version 1` (p2b) and `7` (p2d) | | | refused: `Manifest { member: "contract_version" }`, the command ends 2 |
| 7'' | comparison, `--contract-version 2` (p2c; q2a on the second step) | `h401-host` | q2a: `- build: … f5c9d955…` and `- program of the fixture daemon: sha256 f5c9d955…`, one digest | `- contract version: 2`, `- contract versions bound: 2` |
| 8' | isolation records | none | `"program":"661f53be…"` in the 6 records of the real build, the fixture's in the fixture record | `"bound_versions":[2]` in all 7 |
| 9' | the gate's object (the report step over a copy of p2c whose manifest I gave a kind and a clean checkout by hand) | `"ran":{"host_revision":"h401-host", …}` | `"program":"661f53be…"` | `"bound_versions":[2]` |

The three names of row 9' are the member names of the conformance report (`host_revision`, `bound_versions`) and of ticket #2467 (`program`).

### G. Every run of the seat

| run | commit | what I did | what I saw | count or bytes |
| --- | --- | --- | --- | --- |
| build | tip | `CARGO_INCREMENTAL=0 cargo test --locked --all-features -p daemon --test portable_build --test portable_isolation --no-run` | finished | `eidnara-host` `7fe4488f…` |
| k1-real | tip | the daemon crate's test of the release directory on a real build, the test program run alone | `test … ok`, `the suite ran in 13.3 s` | report `build` `a6d096d2…`, 51 cases: 42 pass, 9 not served |
| k1-scripted, k1-pinned | tip | my test, `H401_OUT` set | `2 passed` | 51 pass; 39 pass and 12 not served |
| isolation | tip | the target's six cases by the command's own line, `PORTABLE_ISOLATION_DAEMON=build` | `6 tests run: 6 passed` | 6 records of 3 members; case 1 with 9 probes not run |
| fixture build | tip | the README's `cargo build … --example direct_host_fixture … --release` | `Finished` in 1m 50s | `f5c9d955…` |
| k2a | tip | `k2-trial.ts`, no flag | `eval:compare ended with 0`; cargo rebuilt the daemon inside the isolation step (58.82 s) | `eidnara-host` now `661f53be…`; manifest without the two names |
| k2b, k2c | tip | `--host-revision h401-host --contract-version 1`, then `7` | ended 0 twice | reports state 1 and 7 |
| k2d | tip | `--fixture-bin <three lines>` and version 1, with a loop over `/proc` | ended 0; 0 starts of the file | 3 programs seen under `target/`, 0 of their digests in the kept files |
| eval-core tests | `3273c1e747` | `cargo +1.98 test --locked -p eval-core --all-features` | every test passes | `compare_report`: 11 |
| isolation, whole | `3273c1e747` | all 34 tests of `portable_isolation` on both daemons | `34 passed` twice | 6 records each with `program` and `bound_versions` |
| p2a to p2d | `3273c1e747` | the four trial runs again | 0, 2, 0, 2 | row F |
| isolation-build-y | `3273c1e747` | the six cases under `CARGO_INCREMENTAL=0` | `6 passed` | `program` `7fe4488f…`: the first digest again |
| mixed | `3273c1e747` | records of cases 4 to 6 of the `7fe4488f` run put beside cases 1 to 3 of a `661f53be` run; the report step | `IsolationPrograms { daemon: Build }`, status 2, no report | the same directory in the tip's form of record: status 0 |
| gate | `3273c1e747` | the report step over a copy of p2c, `kind` and `checkout.clean` set by hand | a gate's object | `ran` with three members; with the tip's records: six members, no `ran` |
| p2y | `3273c1e747` | p2c again under `CARGO_INCREMENTAL=0` | ended 0 | manifest `build` `f5c9d955…` as in p2c; program `7fe4488f…` |
| k1-real-x | `3273c1e747` | the conformance test again under cargo's default | `1 passed` | `build` `c426c511…`, the value I had computed by hand at 04:10:41 UTC |
| pinned program | tip | `base32 -d` and `tar -xJ` of the release's build file; `sha256sum`; `--version` | one line of version, no digest | file `560a3d1a…`, program `18d4e5c6…` |
| iso-rel | `3273c1e747` | case 1 on the fixture daemon with `EIDNARA_DIRECT_HOST_FIXTURE_BIN` naming the release fixture | `1 passed` | record `program` `f5c9d955…` |
| q2a, q2d | `fb3e0dc96e` | two trial runs on the second step | 0; 1 with `the isolation target ended with 100 on fixture` | q2a: one digest in manifest and fixture record; q2d: 1 start of the file, case 1 `stands: no` |
| arm-start | `2e02752beb`, the driver's files as at the tip | the driver's `compare` with the Pi harness file, the means `eidnara` and a file of mine as the fixture (`outside/h401/arm-start.ts`, after the tree's own test "the daemon of an arm with Eidnara") | `the arm pi-fresh-eidnara: Error: direct host fixture exited before readiness (code=1 signal=null)`; the file was started with `--state-root <arm>/host-data --harness-runtime <arm>/runtime/harness-runtime.json` | manifest `build` `6fe70b50…`, the file's digest: an arm with Eidnara starts the stated file |
| o1a | the checkout at `62b482c810` | a real host: `outside/h401/k2-opencode.ts`, the command's own `main` with the repository's OpenCode harness file (OpenCode 1.19.6, this checkout's plugin bundle), the means `none,keyed,eidnara`, the scripted model, `--host-revision h401-host --contract-version 1`, the real isolation target, and the loop over `/proc` | `eval:compare ended with 0`; 6 records; correctness 1/1 with `eidnara` and with `keyed`, 0/1 with `none`, at both ages; `- harnesses: opencode 1.19.6`, `- contract version: 1` | 5 programs seen. In the manifest: OpenCode `aab0a58c…` and the release fixture `f5c9d955…`, which the arms with Eidnara ran. In no kept file (0 lines each): the test program, the debug `eidnara-host` `661f53be…` and the debug fixture `6a0082f3…`, on which the isolation cases ran |
| o2a | `2e02752beb` | the same with `--contract-version 2` | ended 0; `- program of the build daemon: sha256 661f53be…`, `- program of the fixture daemon: sha256 f5c9d955…`, `- contract versions bound: 2` | 4 programs seen, the debug fixture no longer among them: the arms' daemon, the manifest's `build` and the fixture record hold one digest |
| checks | `2e02752beb` | `cargo fmt --check`; clippy `-D warnings` on `eval-core`, `portable-conformance`, the daemon's `portable_isolation` test and `eval_runner` example; `eval_runner`'s `compare` tests; `portable_isolation` on both daemons; `bun test scripts/eval-compare.test.ts`; `tsc --noEmit`; `biome check` of the three changed files | all pass | 3, 34, 34 and 36 tests |

### H. Limits

- One host, one commit of the default branch, each run once except where a row says twice. No timing is claimed.
- The comparison ran as a trial only: with the tests' invented harness (means `none,keyed`) and, in runs o1a and o2a, with OpenCode 1.19.6 and this checkout's plugin bundle under the scripted model (means `none,keyed,eidnara`), once each. No Pi arm, no sandbox, no run of record (`sudo` cannot run here). What a run of record's gate object holds is read from the code, and I say so where I state it.
- The two digests of one program source come from two cargo environments of my own making (`CARGO_INCREMENTAL=0` and the default). They show that a program's digest names a build and not a commit; they are no finding against the build.
- The prototype reads a program's digest at the daemon's start, keeps its notes by thread, and changes the form of the isolation record by two optional members. It leaves the manifest's `build` and `host_revision` as they are. `tests/compare-record.test.ts` ran at the head once the shared-memory addon and the plugins' bundles were built: 7 pass.
- The conformance suite's side (rows 1 to 5 of part 1) is in tickets #2467, #2468, #2494 and #2495; I changed nothing of it.

### I. Things outside the bet, one line each

- The pinned build of release 1 and the tip print the same version words, `eidnara-host 0.1.0 (eidnara-host/0.1.0)`; `status` says `"release":"0.1.0"` at the tip. A host that records the build's own words cannot tell the two apart; the tip's `sha256:` line can.
- The repository's own lanes pass a test's name as the host revision (`daemon-crate-conformance-test`, `release-check`, `through-client`, `shared-cases`, and an empty string in `portable_gateway/planted.rs:1292`); none passes a commit.
- `eval_core::BuildRecord` already holds a fuller identity of a build (commit, dirty flag, lockfile, compiler, features, target, binary) with rules that refuse an empty digest and a dirty tree with no binary; the comparison's manifest and the conformance report each made a smaller one of their own.
- One call of mine, at about 03:58 UTC, held the words `python3 --version` by mistake. Its output was discarded and nothing else was run with it. No Python file was written. I name it because the lead's bounds forbid starting the interpreter.
