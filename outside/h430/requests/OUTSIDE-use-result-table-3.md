OUTSIDE use: result table, part 3 of 3: the runs of the road, the controls, what I did not run, and the limits

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

This is part 3 of 3.

Seat h430 (use, usability; for the source's statement O2.7), host x86_64, 96 cores, 31 December, default branch at `d52946016b`. Every label is a file `runs/<label>.json` (and `.err`) under `outside/h430/` on the branch `eid-outside/eid-1/outside-h430-usability` and under `~/research/outside/h430/`.

**A. The published sets on each provider** (the README's second-repository block: `run_dir` over `fixtures` and `fixtures-version-2` of the tip). Build identities as the reports name them: `pinned` `560a3d1ae62ec984…` (the manifest's `build.sha256`), `tip` `3ee08a83e427972c…`, `dev` `35eb9bb43215067d…`.

| set | provider | at the interface | through my client (`client/relay.ts`) | through the repository's `client_filter` |
| --- | --- | --- | --- | --- |
| version 1, 51 files | scripted | 51 pass (`pub-v1-scripted`) | - | - |
| version 1, 51 files | `pinned` | 39 pass, 12 not served (`pub-v1-pinned`) | 39, 12 (`pub-v1-pinned-through-relay`) | 39, 12 (`pub-v1-pinned-through-client-filter`) |
| version 1, 51 files | `tip` | 42 pass, 9 not served (`pub-v1-tip`) | 42, 9 (`pub-v1-tip-through-relay`) | 42, 9 (`pub-v1-tip-through-client-filter`) |
| version 1, 51 files | `dev` | 42, 9 (`pub-v1-dev`) | 42, 9 (`pub-v1-dev-through-relay`) | - |
| version 2, 83 files | scripted with `write` | 83 pass (`pub-v2-scripted-write`) | 83 pass (`pub-v2-scripted-write-through-relay`) | - |
| version 2, 83 files | `tip` | 41 pass, 42 not served (`pub-v2-tip`) | 41, 42 (`pub-v2-tip-through-relay`) | - |
| version 2, 83 files | `dev` | 41, 42 (`pub-v2-dev`) | 41, 42 (`pub-v2-dev-through-relay`) | - |
| version 2, 83 files | `pinned` | 0 pass, 2 fail, 81 not served (`pub-v2-pinned`) | - | - |

No case failed on the tip, at the interface or through a client. The 42 not served on the tip lack `write` of `memory` (17) or of `host_references` (10), `capture` (10), `select` (2), `summarize` (2) and `edit` (1). The 2 failures on the pinned build are `erased-behind-a-restart` and `deleted-beside-a-workspace`, whose operator commands release 1 lacks (`workspace erase-record` and `workspace delete-memory` answer `eidnara-host: unknown command`), as the crate's page says they must; the README says that version 2's files are part of no run against the pinned build.

**B. My case files.** One row a file; a cell is the run's result, with the failing step where it failed.

| file | scripted | `dev` | `tip` | `pinned` | through my client | two roots (prototype, keys marked) |
| --- | --- | --- | --- | --- | --- | --- |
| `c1/two-users` | pass | pass | pass | fail, step 1 (no author at release 1) | pass on scripted, `dev`, `tip` | - |
| `c2/two-overlapping-teams` | pass | pass | pass | - | pass on all three | - |
| `c4/a-shared-project` | pass | pass | pass | - | pass on all three | - |
| `c5/a-revoked-membership` | pass | pass | pass | - | pass on all three | - |
| `c5b/a-grant-given-again` | pass | pass | pass | - | pass on all three | - |
| `c46/a-shared-project-and-equal-user-names` | fail, step 7 | fail, step 7 | fail, step 7 | - | - | - |
| `c3r/two-organizations-a-root-each` | - | fail, step 10 (one root) | fail, step 10 (one root) | - | - | pass on scripted, `dev`, `tip`, `pinned` |
| `c4r/a-shared-directory-a-root-each` | - | fail, step 6 (one root) | fail, step 6 (one root) | - | - | pass on scripted, `dev`, `tip`, `pinned` |
| `c6r/identical-names-a-root-each` | - | fail, step 5 (one root) | fail, step 5 (one root) | - | - | pass on scripted, `dev`, `tip`; without the marks `fail step=2` on `dev` |
| `c6r1/…-version-1` | - | - | fail, step 5 (one root) | fail, step 5 (one root) | - | pass on `dev`, `tip`, `pinned` |
| `c6b/identical-names-one-statement` | fail, step 5 | - | - | - | - | - |
| `c6/identical-names` | refused by the loader: `"shop" is declared twice` | | | | | |
| `refused/a-shared-directory-a-root-each-with-a-read` | refused by the loader on every provider: `"acme-rule" is live and the binding reaches and sees it, so a Read of its key is not missing` | | | | | |

The five files of the first block ran together as `own-all-scripted-v2`, `own-all-dev`, `own-all-tip` and their `-through-relay` forms: 5 of 5 pass in each of the six runs.

**C. The controls.** (1) Each two-root file fails on one root and passes on two, on the same build (B). (2) A client at fault (`client/relay-leaky.ts`: a Find answered from a file named by query, sources and limit, whichever binding asks), with a directory of its own for each case file: `c1` fails at step 11, `c2` at step 19, `c4` at step 13, `c5` at step 11, on the scripted provider and on `tip`; `c5b`, which has one side, passes. (`own-all-scripted-v2-through-leaky` is an earlier form of this control with one directory over all five files; it crossed cases as well as users and is replaced by the runs of one file each.) (3) The 134 published files, one at a time, through the same client on the scripted provider with `write`: 53 fail, 81 pass (`runs/leaky-sweep.tsv`). (4) The published `own-note.json` passes through that client on the scripted provider, `dev` and `tip`; with bob's limit set to alice's it fails at step 12, and with bob's Find sent once more at alice's limit it fails at that step (13 where the step stands behind his own Find, 25 where it stands last), and every form passes through the sound client. The form with the step last is the prototype commit `340f656ba3`, under which the conformance crate's suite and the daemon crate's eight tests of version 2's cases pass.

**D. The repository's own target, as the README's paragraph gives it.**

| command | answer |
| --- | --- |
| the README's command, first run (fixture daemon) | `Summary [  63.730s] 34 tests run: 34 passed (7 slow), 0 skipped`; `isolation-counts unauthorized_disclosure=0 prohibited_retention=0 duplicate_effect=0 none=0`; 87 rows, 87 `same`. Each case test read `SLOW [> 60.000s]`: the tests build the fixture daemon where nothing ahead of them did |
| the same, second run | `Summary [   4.952s] 34 tests run: 34 passed, 0 skipped`, the same counts line |
| with `PORTABLE_ISOLATION_DAEMON=build` | `Summary [  25.751s] 34 tests run: 34 passed, 0 skipped`, the same counts line; 78 rows `same`, 9 not run there |
| `cargo +1.98 test --locked -p daemon --all-features --test portable_isolation -- --show-output` | `test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.37s`, with the tables |
| the README's command with no `cargo-nextest` on the path | ``error: no such command: `nextest` ``, ``help: a command with a similar name exists: `test` ``, exit 101 |

**E. The README's walk, twice** (`walk.sh`, `runs/walk-two-roots.txt`): two unpacked pinned builds, two data roots, a configuration directory each; both starts `"ok":true,"state":"running"`; both seeds `{"object_id":"mem_d811162c9a5405c613b8bfdc92466aaf","revision":1}`; the two reference clients read "the harbor opens at six" and "the harbor opens at nine" and exit 0; both stops `"state":"stopped"`.

**F. What I did not run.** The suite from a second repository with git dependencies at the tag `contract-release-1` (the README's `toml` block): I ran the tip's crates by path against the pinned build instead, and what part 2 says of the tag rests on the tag's file list and on `git diff` of seven files. `ThroughClient` with a client in Rust. A daemon for each organization under a user of its own (one login here). Probe 4.8's third data root as a case file. Any `write`, `capture`, `select`, `summarize` or `edit` on a build, since the tip's gateway lists none. Pi, OpenCode and the tool mode: the seat is a second host's.

**G. Limits.** One host, one run a cell unless a row says otherwise; nothing here is a timing claim. The mapping of part 2 is two readings, mine and a helper agent's, which agree on 32 of 41 probes. The client at fault is one fault model. The prototype marks the keys of a put, a Find, a Read and each statement that names a pair; it hands a `write` on with its key as sent, which no build serves yet. On two roots of the `tip` it gives the published sets the counts of one root (`pub-v1-two-tip-marked`: 42 pass, 9 not served; `pub-v2-two-tip-marked`: 41 pass, 42 not served). The tip moved on while I worked; I read `d52946016b` throughout.

**H. The seat's own conduct.** No tool and no provider stopped a call. One helper agent, read-only, for the second reading of part 2; it ended with its answer. No panel, no review, no Python. Every daemon that a run started was stopped by its provider or by `host stop` (`ps` showed no `eidnara-host` behind the runs); the scratch directory is removed at the seat's end. Disk: 262 GiB free of 300 at 11:52 UTC, one build tree (`target/`, with the release build that the README's block makes). The build of the daemon crate's test binaries, which nextest makes whole for the eight tests of version 2's cases, wrote about 150 GiB under `target/debug`: 98 GiB were free at 12:36 UTC, above the bound of 60; I removed the test binaries and the incremental data, and 267 GiB were free behind that.

**I. One thing seen under load, outside the bet.** While a build of the daemon crate's tests held this host at a load average of 116 (96 cores), two runs on `tip` failed in the start of the daemon and not in a case: `fail step=- the provider failed: a child ran past 90 s` and ``fail step=- the provider failed: `start` ended with exit status: 1, "stopped", "startup_timeout"``. Both passed when run again on the idle host, and their records hold the second runs; the two lines above are from my session's output at 12:02 UTC. It is a start of the README's build under a fresh data root on a host busy with a compile, one line for the lead: region `eidnara-host start` with a production payload, approach a start under processor load, the numbers 90 s and a load of 116.
