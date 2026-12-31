OUTSIDE explore: a prototype in which the comparison's isolation records and gate object name the program that ran and the versions that were bound, with the runs before and after

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h401 (explore, system; statement O4.4), host x86_64. Tip: default branch `62b482c810`. Prototype: commit `3273c1e747` on `eid-outside/eid-1/outside-h401-system` (5 files, +232 -13: `crates/eval-core/src/compare_report.rs` +81 -2 is the production code; the rest is the isolation target's test code, tests and `docs/evaluator.md`). Records: `~/research/outside/records/{tip,proto}/` and `outside/h401/records/` on the branch.

**What stands at the tip (measured).** A record of the isolation target holds 3 members, `case`, `daemon`, `probes` (`jq keys` over the 7 records of run k2a), and the gate's object 6: `kind`, `combinations`, `cases` and three counts. Neither names a program, a contract version or a host. The cases bind version 2 and run on a debug `eidnara-host` that cargo builds inside the command (findings `OUTSIDE-explore-comparison-build-not-run` and `OUTSIDE-explore-comparison-version-as-typed`).

**The idea.** The build can say what it is: at this tip `eidnara-host --version` prints `sha256: <its program file's digest>`. Ticket #2467 gives the conformance report a member `program` with that digest, and #2369 gave it `bound_versions`. The comparison's records can carry the same two names, taken where they are known: `program` from the daemon that the case started, `bound_versions` from the Bind answers. Then a conformance report and a gate object of one build hold one digest, and the manifest's typed `contract_version` has something to be held to.

**The prototype.**
- An isolation record states `program` (a real build's from its own `--version`, the fixture daemon's from its file's bytes) and `bound_versions` (each version that a Bind answer of the case bound). Both are optional, so a record of the earlier form reads as before.
- The report step (`report_comparison`) refuses records of one daemon that state two programs (`IsolationPrograms`), refuses a manifest whose `contract_version` is not the one version that the records bound, prints the programs and the versions under the cases, and adds `ran` to the gate's object: `program`, `bound_versions`, and the manifest's `host_revision`.
- Two tests in `crates/eval-core/tests/compare_report.rs`, expected values by hand; every standing test of `eval-core` passes unchanged, and the 34 tests of `portable_isolation` pass on the real build's daemon and on the fixture daemon (`34 tests run: 34 passed` twice). `cargo +1.98 clippy -- -D warnings` is clean for `eval-core`, `portable-conformance` and the daemon's `portable_isolation` test and `eval_runner` example.

**The same runs, before and after** (`outside/h401/k2-trial.ts`; each a whole trial run of `eval:compare` with the real isolation target):

| arguments | tip `62b482c810` | prototype `3273c1e747` |
| --- | --- | --- |
| none | ends 0; `- contract version: not stated` | ends 0; adds `- program of the build daemon: sha256 661f53be…`, `- program of the fixture daemon: sha256 11c4f8c6…`, `- contract versions bound: 2` |
| `--host-revision h401-host --contract-version 1` | ends 0; `- contract version: 1` | ends 2: `eval_runner: "<run>": Manifest { member: "contract_version" } beside "<run>/scores.json"` |
| `--host-revision h401-host --contract-version 2` | not run | ends 0; `- contract version: 2` and the three lines |
| `--host-revision h401-host --contract-version 7` | ends 0; `- contract version: 7` | ends 2, the same refusal |
| the third run again with `CARGO_INCREMENTAL=0` in the environment | not run | ends 0; manifest `build` unchanged (`f5c9d955…`); `- program of the build daemon: sha256 7fe4488f…` |

The last row is the measurement the tip cannot make: the manifests of rows 3 and 5 state the same `build`, and the cases ran on two different programs built from the same daemon sources (`661f53be…` under cargo's default, `7fe4488f…` under `CARGO_INCREMENTAL=0`; each digest came back on a second build under its environment, and my changes, which touch test code and the report step of `eval-core`, left both as they were).

**Records of two builds in one directory.** I put the records of cases 4 to 6 from the `7fe4488f…` run into the directory of a `661f53be…` run and ran the report step: `eval_runner: "<dir>": IsolationPrograms { daemon: Build } beside "<dir>/scores.json"`, status 2, no report. The same directory with the two members taken out of its seven records (the form the tip writes): status 0, a report, and 0 lines that name a program. So today a gate object can be counted from two builds and nothing shows it.

**The gate's object.** No run of record is possible on this host (`sudo: The "no new privileges" flag is set`), so I copied the directory of row 3, set `kind` to `development` and `checkout.clean` to `true` in its manifest by hand, and ran the report step: `gate.json` then holds, beside its six members,

```
"ran": {"bound_versions": [2], "host_revision": "h401-host", "program": "661f53beaf2687b6a78f085382d74a7f928172aee82c791420c8788587ea9d03"}
```

With the tip's records in the same directory the object has its six members and no `ran`.

**The join with the conformance report, by hand.** The daemon crate's test names its real build by the SHA-256 of a launcher script of six lines that holds the program's digest and two absolute paths. I wrote that text out with `printf` for the program `7fe4488f…` and got `a6d096d2…`, the `build` of the report that the test had written at 03:37 UTC; I then computed it for `661f53be…` ahead of a second run (`c426c511…`, kept with its time) and the run's report states `"build":"c426c5119a30…"`. So the report's name of a build is a function of the program's digest and of where the checkout stands, and the digest inside it is the one that the prototype's records state: the reports `a6d096d2…` and `c426c511…` and the isolation records of the two programs join on `7fe4488f…` and `661f53be…`. With #2467's `program` the report states that digest itself.

**Limits.** (1) The test reads the program right behind the daemon's start, from the file or the build's own `--version`, not from the running process. (2) The notes are kept by thread: a Bind or a daemon start on another thread than the case's is not counted (the cases start and bind on their own thread today). (3) The manifest's `build` still names the fixture; nothing holds a record's `program` to the manifest's `binaries`, which are hashed ahead of the isolation step's own build. (4) `host_revision` stays the caller's word. (5) A reader built before the change refuses a record that states the members (`deny_unknown_fields`), so the record's form would need its ticket's say. (6) The TypeScript tests of `eval:compare` were not run (they install a harness through npm); they plant records of the earlier form. (7) One host, one commit; each run once, the two digests each seen in two builds.

**What a ticket could take.** The three names under the same member names in both kinds of result: `host_revision`, `program`, `bound_versions`. The record's two members and the report step's two refusals are about 80 production lines here.
