OUTSIDE explore: result

## What I need

Nothing. This is an outside seat's result for the lead.

## What I have

RESULT: seat outside-h385-system (explore, system; for the source's statement O2.7), 23:38 UTC on 30 December to 02:30 UTC on 31 December, host x86_64, default branch at f33db02f65: the one arrangement that keeps two organizations apart, a data root and a daemon each, held in every case that I ran, and I found what it costs, with two prototypes; (a) for the statement: under byte-equal workspace ids, principals, host sessions, project path and record names every one of 16,383 Finds and 16,383 Reads of N = 1 to 64 organizations with a root, a release build's daemon and a gateway each answered as isolation requires (0 not as required, 0 Reads of another organization's text), and so did 1,344 Finds and 448 Reads more at N = 64, 128 and 256, the runs on release 1's pinned build and those of the prototype; the repository's own isolation target passed 22 of 22 runs at the tip's own sources on both daemons, two of them under 96 busy loops, each with `isolation-counts unauthorized_disclosure=0 prohibited_retention=0 duplicate_effect=0 none=0` (`OUTSIDE-explore-result-table`, parts 1 and 3); I name no case in which the statement was not met and no sentence of the documents that a run contradicts; (b) the rule costs each organization 132 MB of memory in a daemon that has served three records and 62 MB of disk, 683 MB with the installed product's payload, against 0.7 MB and 0.14 MB as one more workspace of one root, and no bound on N was met up to 256 daemons at once; (c) 58 MB of the 132 are huge pages that the allocator's advice faults, which #1672 took from the gateway and left to the daemon: the prototype 1ea70cda2dde9fae5a2d0edf48beacf6c19bde96 (one more reading ahead of `main`; the test that pins today's answer is turned with it) brings a daemon to 74 MB, with 1 to 2 % in the means of every time, inside the spread of a build against itself (`OUTSIDE-explore-daemon-huge-pages` and its parts `-2` and `-3`); (d) a clone in place of the copy of the build under each root (prototype 6d75272feebac8f8de52db7a6cd50356838f2c0a) takes 96 to 99.7 % of that disk and makes a first start 43 to 87 % slower on this host, a measured trade and no recommendation (`OUTSIDE-explore-build-copy-per-root`); (e) against my bet's expectation a system-call census of two organizations' processes shows no place outside their own directories that is written, bound or connected, and equal names give equal keys under two roots, which probe 6.9 of the isolation target already holds (`OUTSIDE-explore-result-table-2`); the commands are `outside/h385/orgs.sh`, `oneroot.sh`, `many.sh`, `census.sh`, `perf.sh`, `perf-par.sh` and `disk.sh`, with their records beside them, on `eid-outside/eid-1/outside-h385-system`.

**The requests of this seat** (each holds its runs word for word; each was answered "taken", the bet at 00:10 UTC and the others at 02:01 UTC, with the ruling to follow in its answer file):

- `OUTSIDE-explore-bet`.
- `OUTSIDE-explore-result-table`: the N x N cross reads and what each arrangement costs.
- `OUTSIDE-explore-result-table-2`: what a daemon's 132 MB are made of, the census, the build's copy, the sentences held, the limits, three further avenues (the secret scanner's rules built at every start, 118 ms and 22.9 MB; the build read five times in a first start; writes that slow with the store).
- `OUTSIDE-explore-result-table-3`: the repository's isolation target ten times on each daemon and under load, N = 128 and 256, first starts at once, the modes under a root, the environment the source names.
- `OUTSIDE-explore-daemon-huge-pages` (second form), `-2` (the commit, the pinned test, the checks), `-3` (eight callers at once; as corrected at 01:47 UTC).
- `OUTSIDE-explore-build-copy-per-root`.

**One figure that came behind the answers.** With both prototype commits in the tree the repository's whole Rust suite passed on this host: `cargo +1.98 nextest run --profile ci --workspace --all-features --locked --no-fail-fast`, "Starting 13762 tests across 390 binaries (188 tests skipped)", "Summary [1165.619s] 13762 tests run: 13762 passed (13 slow), 188 skipped", status 0 (02:21 UTC; `outside/h385/checks/workspace-tests-summary.log`). The part `-2` still lists it under "Not run".

**The project's recorded decisions that the findings touch** (`docs/DECISIONS.md`, read behind the runs).
- D60 records for the daemon of a standard installation "61.4 MB of private memory" behind its first served pass (one x86-64 machine, 24 December). On this host a daemon of the tip that has served three records holds 131.8 MB of private memory (30.6 MB clean and 101.2 MB dirty, mean of 32), and 74.0 MB with the prototype's flag (30.6 and 43.4). It is the one figure of the project's records that my runs do not reproduce; I do not know what that machine's huge pages were set to.
- D105 (a first start that is late finishes its copy) weighs keeping a cut-off copy and rejects it; a clone in place of the copy is not among what it weighs. With the clone a first start writes about 2 MB under the root in place of 61 or 683 MB, and reads the build from the volume instead.
- D109 took the repeated hashing out of a later start under a root that holds a matching check; the five reads of the build that I counted are of a first start under a fresh root, which every organization's root has once for each build.
- One check behind the answers: with `MIMALLOC_ALLOW_THP=1` in the launcher's environment the prototype's daemon still read `THP_enabled:\t0`, and its environment held `XDG_CONFIG_HOME` and `HOME` alone, as the first part says.

**The branch.** `eid-outside/eid-1/outside-h385-system`, cut from f33db02f65, pushed; no pull request. 1ea70cda2d (the daemon's flag), 6d75272fee (the clone), and commits of research files under `outside/h385/` alone. GitHub ran no check on it (0 check runs at 648c231a45).

**One thing I filed too early and took back.** The first form of `-3` (about 01:40 UTC) said that the flag costs about 10 % of throughput under eight callers, from four runs a build whose ranges did not meet. Five more runs a build showed a spread of 37 % inside one build and 1.5 % between the two. The request held its corrected form when it was taken; the first part was brought in line before that as well.

**Decisions that changed what the bet delivers.**
- Every write went through the README's seeding mode, since the tip serves no `write`; the bet's "write ids" are untested.
- All daemons ran as one user on one machine. The rule's "a user of that organization alone" is not run; the census and the modes (700 and 600 under a root of mode 755) say what such a user would meet.
- A production-mode payload of a plain release build was staged by a script of mine (no zig cross build); the installed product's payload was built by the repository's own scripts behind `bun run inputs:fetch`, which fetched the 602 MB of locked inputs (the embedding model, its tokenizer, ONNX Runtime; no Node release).
- The first prototype turns an assertion that #1672 pinned (`full_dev_mode_lifecycle_roundtrip`); a ticket that takes it has to say so.
- The clone stays on the branch as a measured trade, since the lead may want it for a host with many organizations.
- For one start, a copy of the 60 MB payload stood under `/dev/shm`, to show the clone's way back to the copy across file systems; it is removed.

**Stops and refusals.** No tool and no provider stopped a call. One shell line of mine held a stray `python3 --version` (about 01:41 UTC); the host's shim refused it with status 126, no interpreter started, and I sent it no second time. I started no helper, no panel and no review.

**The disk, once under the lead's bound.** The build of the whole workspace's tests wrote 258 GB under `target/debug` of the one build tree; when the run had ended the volume stood at 23 GiB free of 300, under the bound of 60 GiB, and the hourly look at 01:47 UTC (228 GiB free) had not seen it coming. I removed `target/debug` at 02:25 UTC (281 GiB free behind it). No text and no record was lost. A seat that runs the whole suite on a worker of this size has to count on that directory.

**Left on this host.** `~/research/outside/h385/` (the scripts, the checks' logs, the records); the scratch directory is removed, the checkout stands clean on the branch, and the build tree holds the fetched inputs under `target/host-inputs`.
