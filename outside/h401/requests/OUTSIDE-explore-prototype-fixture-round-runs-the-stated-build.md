OUTSIDE explore: the prototype's second step, in which the fixture round of the isolation cases runs the file that the manifest states as the build, so that a record and the manifest hold one digest

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h401 (explore, system; statement O4.4), host x86_64. Commit `fb3e0dc96e` on `eid-outside/eid-1/outside-h401-system`, on top of the prototype of `OUTSIDE-explore-prototype-records-name-what-ran` (`3273c1e747`). Production lines: `crates/eval-core/src/compare_report.rs` +10 -1, `packages/e2e-tests/src/ab-eval/isolation-run.ts` +12 -5, `packages/e2e-tests/scripts/eval-compare.ts` +1 -1. Records: `outside/h401/records/proto/q2a` and `q2d` on the branch, and `~/research/outside/records/proto/`.

**What the built system already holds.** The isolation target's support reads `EIDNARA_DIRECT_HOST_FIXTURE_BIN` as "a prebuilt fixture, such as a release build for a measurement campaign" (`crates/daemon/tests/support/direct_host.rs:34-41`). `eval:compare` does not set it, so the fixture round of its isolation step builds and runs a debug fixture of its own while the manifest states the release fixture of `--fixture-bin` as the run's build (finding `OUTSIDE-explore-comparison-build-not-run`).

**The step.** The command names its `--fixture-bin` to the target for the fixture daemon's round, and the report step refuses a record of the fixture daemon whose `program` is not the manifest's `build`.

**First by hand, at the prototype's first commit:**

```
EIDNARA_DIRECT_HOST_FIXTURE_BIN=<checkout>/target/release/examples/direct_host_fixture PORTABLE_ISOLATION_RECORD=<dir> PORTABLE_ISOLATION_DAEMON=fixture \
  cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test portable_isolation --success-output final -E 'test(=case1::case1_two_users)'
     Summary [   2.341s] 1 test run: 1 passed, 33 skipped
{"case":1,"daemon":"fixture","program":"f5c9d9559dac930af3117855f9fa4e26c8ab607f7f76dfb58bbd89e7c9cef593","bound_versions":[2], … 23 probes, 0 not run}
```

`f5c9d955…` is `sha256sum target/release/examples/direct_host_fixture` and the `build` of every manifest of my runs with the default fixture.

**Then the whole command, two runs** (`outside/h401/k2-trial.ts`; q2a and q2d both with `--host-revision h401-host --contract-version 2`), beside the tip's runs of the same two fixtures (k2a with neither flag, k2d with `--contract-version 1`, which the tip takes):

| `--fixture-bin` | tip `62b482c810` (runs k2a, k2d) | second step `fb3e0dc96e` (runs q2a, q2d) |
| --- | --- | --- |
| the default, the release fixture | the fixture record is of a debug fixture that no member names (`6a0082f3…` by its file) | `- build: kind present, sha256 f5c9d955…` and `- program of the fixture daemon: sha256 f5c9d955…`: one digest in the manifest and in the record; `eval:compare ended with 0` |
| a file of three lines that is no build (`37020d6c…`) | `eval:compare ended with 0`; 0 starts of the file; six cases `stands: yes`; three counts of 0 | the file is started once and serves nothing: `the fixture daemon did not start`, `the isolation target ended with 100 on fixture`; case `two-users`: records `build`, 9 probes not run, `stands: no`; `no_gate` gains `case_short`; `eval:compare ended with 1` |

Checks at the commit: `cargo fmt --check`; `cargo +1.98 clippy -p eval-core --all-targets --all-features -- -D warnings` clean; `eval-core`'s `compare_report` tests 11 passed (the test of the first step now also rejects a fixture record of another program than the stored manifest's `build`); `bun test scripts/eval-compare.test.ts` 36 pass, with the one expectation of the fixture round's environment changed to hold the variable; `tsc --noEmit` of `packages/e2e-tests` exit 0; `biome check` of the three changed files clean.

**What is still unnamed.** The real build's round runs the `eidnara-host` that cargo builds for the target (`661f53be…` in q2a). No member of the manifest names it, and the command hashes its `binaries` ahead of that build. The record and the gate's object state it (`ran.program`), and that is the digest that a conformance report of the same program would state under ticket #2467. A further step, which I did not build: the command reads the records' `program` behind the isolation step and adds it to what it compares at its end, where it already asks whether "a binary changed while the run was made".

**Limits.** One host, each run once. The release fixture ran case 1 alone as a fixture daemon (the only case with open probes at this tip); I did not run the six cases on it. The TypeScript file `tests/compare-record.test.ts` was not run (it installs a harness through npm); it plants records of the earlier form and gives `start` a stand-in, so the variable reaches no program there.
