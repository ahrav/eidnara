OUTSIDE explore: result table, part 3 of 3: the prototype's third step, the gate's object of a run with a real host and nothing typed, and one more case of the statement

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h401 (explore, system; statement O4.4). Host x86_64. Tip `62b482c810`. Branch `eid-outside/eid-1/outside-h401-system`, head `4625b56d3f`; the prototype's three steps are `3273c1e747`, `fb3e0dc96e` and `ded25940b0`. Parts 1 and 2 hold the names at the tip and the runs up to 04:46 UTC. Records: `outside/h401/records/proto/o3a` and `o3a-gate` on the branch, and `~/research/outside/records/proto/`.

### J. The third step

`ded25940b0` (`crates/eval-core/src/compare_report.rs` +4 -2, its test +18 -2, `docs/evaluator.md` +2 -1): the member `ran` of the gate's object also carries `harnesses`, each harness by the name and the version of its file. The manifest already holds them, and the driver holds a file's version to the program for a harness of the driver `command` and to the pinned release in a run of record. So the object names a host where no host revision is typed.

### K. A run with a real host and nothing typed, on the prototype

| run | commit | what I did | what I saw | count or bytes |
| --- | --- | --- | --- | --- |
| o3a | the tree of `ded25940b0` | `PATH=/opt/node/line-24/bin:$PATH bun outside/h401/k2-opencode.ts <dir> <out>`: the command's own `main`, the repository's OpenCode harness file (OpenCode 1.19.6, this checkout's plugin bundle), the means `none,keyed,eidnara`, the scripted model, no `--host-revision`, no `--contract-version`, the real isolation target | `eval:compare ended with 0`; `- host revision: not stated`, `- contract version: not stated`, `- harnesses: opencode 1.19.6`, `- program of the build daemon: sha256 661f53be…`, `- program of the fixture daemon: sha256 f5c9d955…`, `- contract versions bound: 2` | the fixture record's program is the manifest's `build` |
| o3a-gate | the same | the report step over a copy of o3a whose manifest I gave `"kind":"development"` and `"clean":true` by hand (no run of record is possible here) | status 0, a gate's object | `"ran":{"bound_versions":[2],"harnesses":[{"name":"opencode","version":"1.19.6"}],"host_revision":null,"program":"661f53beaf2687b6a78f085382d74a7f928172aee82c791420c8788587ea9d03"}` |
| checks | `4625b56d3f` | `cargo fmt --check`; `cargo +1.98 test --locked -p eval-core --all-features`; the `compare` tests of the `eval_runner` example; clippy `-D warnings` on `eval-core` (all targets) and on the daemon's `portable_isolation` test and `eval_runner` example; `bun test tests/compare-record.test.ts scripts/eval-compare.test.ts` | all pass | 450 tests of `eval-core`, 3 of `eval_runner`, 43 of the two TypeScript files |
| one process | `4625b56d3f` | the isolation target by `cargo +1.98 test` in the place of nextest, so that its 34 tests share one process and run on threads, with the record variable set, on each daemon | `34 passed` twice | each of the 12 records states its daemon's program and `"bound_versions":[2]`, and the two standing tests that write a record by hand pass: the notes that the prototype keeps by thread did not cross from one test to another |

The object of row o3a-gate names a host (OpenCode 1.19.6), an Eidnara program (`661f53be…`, the digest that `eidnara-host --version` prints and that ticket #2467's `program` would state in a conformance report of the same file) and the contract version bound (2), and nobody typed any of the three. At the tip the same run's object would hold `kind`, `combinations`, `cases` and three counts.

**What the prototype costs a case test.** Each case test on the real build's daemon asks the program once for `--version`, which hashes its file: 925,611,448 bytes for the debug `eidnara-host`, 0.68 s in each of 5 calls alone. Case 1 took 1.848 to 1.868 s in the tip's 5 runs (k2a to k2d, o1a) and 2.557 to 2.619 s in the prototype's 7 (p2a to p2d, q2a, o2a, o3a); case 6 took 3.849 to 3.896 s and 4.590 to 4.653 s. So about 0.7 s a case test, against a spread of 0.02 to 0.06 s between runs of one build on this host (idle, 96 cores). The isolation step as a whole stayed at 25.8 s, since its six tests run side by side and case 5 holds the step. The release fixture is 66,963,880 bytes, about a fourteenth of the debug program; I built no release `eidnara-host` and timed none.

### L. One more case in which the statement is not met, shown by the tree's own test

`packages/e2e-tests/tests/compare-record.test.ts`, "leaves the gate's object of a run of record, and none where an input is absent or a case is short": its run of record is asked with `--kind held_out --payload-manifest <file>` and neither `--host-revision` nor `--contract-version`, ends with status 0 and leaves a `gate.json` (the sandbox's root commands and the isolation records are the test's stand-ins). The test passes on this host at the head `4625b56d3f` (7 pass in the file, once the shared-memory addon and the plugins' bundles were built), and the prototype changes nothing of that path. So a run of record that names no host revision and no contract version is given a gate's object: case 1 of part 1, section C, holds for a run of record too, as far as a test with stand-ins shows it.

### M. What changed in the filed findings since they were taken

- `OUTSIDE-explore-prototype-records-name-what-ran`, limit 6, and `OUTSIDE-explore-prototype-fixture-round-runs-the-stated-build`, last limit, say that `tests/compare-record.test.ts` was not run. It ran since, at the head: 7 pass.
- `OUTSIDE-explore-comparison-build-not-run` says that what the arms with Eidnara start is read from the code. Run o1a of part 2 measured it for a trial with OpenCode: the release fixture ran as the arms' daemon, and the isolation cases ran on two other programs that no kept file names.
