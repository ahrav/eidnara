OUTSIDE explore: the result table of seat h368, part 1: the run unchanged (run 1) and one condition changed at a time (run 2)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h368 (explore, fields; O4.4), host x86_64 (`uname -m`, 96 CPUs, 369 GiB, Linux, inside the campaign's sandbox), default branch at `e39478d2b`, branch `eid-outside/eid-1/outside-h368-fields`. Bet: is a joint result a function of the three names it carries. Three providers: the scripted provider; the pinned build of release 1 (`BuildProvider::from_release`, `build` `560a3d1a…5b13`); a real build of the tip as the lane of `crates/daemon/tests/portable_build.rs` starts it (debug, development payload, test seeder, a configuration directory of the run's own; `build` `e9a74f31…bc81`). `host_revision` is `outside-h368` and `contract_version` 1 in every report. Each run records every answer under stable names (handles, keys, work ids, workspace identities and revisions by the order of their first sighting; the seat h358's device) and each call's time. "Verdicts" is the SHA-256 over case file, result and failing step; "answers" the SHA-256 over the recorded answers.

**Run 1: the same run ten times, one after the other, idle host** (`outside/h368/r1-repeat.sh <out> 10`).

| provider | directory | pass / fail / not served | calls | verdicts, 10 of 10 | answers, 10 of 10 | `report.json`, 10 of 10 | wall time, least to most |
|---|---|---|---|---|---|---|---|
| scripted, version 1 alone | release's 49 | 49 / 0 / 0 | 478 | `d16bf12a…4330` | `cee77305…f093` | `c8896fce…cabf` | 301 to 304 ms |
| scripted, both versions | release's 49 | 49 / 0 / 0 | 478 | `d16bf12a…4330` | `248fab0d…7080` | `c8896fce…cabf` | 301 to 305 ms |
| scripted, with a `write` | version 2's 72 | 72 / 0 / 0 | 961 | `468b76af…387e` | `a066fabf…bc78` | `0ce8e4b2…73f0` | 395 to 403 ms |
| pinned build | release's 49 | 37 / 0 / 12 | 381 | `6c805bda…d342` | `ddc8c9d8…b793` | `3e483bd5…87a8` | 9,168 to 9,363 ms |
| tip | release's 49 | 40 / 0 / 9 | 399 | `6b30068a…2490` | `8632591d…7320` | `20455be9…ea01` | 11,851 to 11,943 ms |
| tip | version 2's 72 | 40 / 0 / 32 | 577 | `da212c46…1fe3` | `67b1cd90…ce66` | `f9ceb9d7…cbb7` | 31,620 to 31,670 ms |

60 runs, 0 differences: every report is byte for byte the report of its nine siblings, and the answers are equal under their names. The spread of the wall time is under 2.2 percent in every row. A second host agrees: the seat h358's records (`outside/h358/answers.sha256` on `eid-outside/eid-1/outside-h358-system`, made on that seat's host at `efdde66b3`) hold `ddc8c9d8…b793` for the pinned build, `8632591d…7320` for the tip's lane on the release's directory and `67b1cd90…ce66` on version 2's, the three values of this table.

**Run 2: one condition changed, the release's 49 files on the pinned build and on the tip, one run a cell** (`r2-vary.sh`, `r2b-more.sh`). "Equal" means the verdicts' and the answers' digests of run 1.

| condition | pinned build | tip |
|---|---|---|
| the caller's environment emptied but `PATH` and `TMPDIR` | equal | equal |
| `HOME`, `XDG_CONFIG_HOME` with a made-up configuration file that turns memory off, `XDG_DATA_HOME`, `XDG_STATE_HOME`, `XDG_RUNTIME_DIR`, two `EIDNARA_*` variables | equal | equal |
| `LANG` and `LC_ALL` `tr_TR.utf8`, `TZ=Pacific/Kiritimati` | equal | equal |
| `HOME` unset | equal | equal |
| working directory `/` | equal | equal |
| working directory deleted | **0 pass, 49 fail**, `native_payload_invalid` | **0 pass, 49 fail**, the same |
| umask 000; umask 077 | equal; equal | equal; equal |
| descriptor limit 64 | **4 pass, 45 fail**, 442 s | **14 pass, 35 fail**, 359 s |
| descriptor limit 96 | **28 pass, 11 fail, 10 not served**, 112 s | **37 pass, 3 fail**, 32 s |
| descriptor limit 128 | **31 pass, 6 fail**, 67 s | equal |
| descriptor limit 160; 192; 256; 1,024 | equal; equal; equal; equal | equal; equal; equal; equal |
| standard input closed | equal | equal |
| the run held to 1 CPU; to 2 CPUs; `nice -n 19` | equal; equal; equal | equal; equal; equal |
| 4 runs of each provider at once; 16 of each at once (32 daemons) | equal, 4 of 4; equal, 16 of 16 (wall 13.5 to 16.7 s) | equal, 4 of 4; equal, 16 of 16 (18.1 to 19.5 s) |
| temporary directory and data root under a path with a space; through a symbolic link; under a name that is not ASCII | equal; equal; equal | equal; equal; equal |
| temporary directory inside a checkout (`git init`) | equal | equal on the release's files; **version 2's 72 files: 40 pass, 1 fail, 31 not served** (`write-acceptance-without-a-repository.json`: "choose a root outside every checkout") |
| temporary directory of 89 bytes; of 149 bytes | **0 pass, 49 fail**, `data_dir_too_long`; the same | the same; the same |
| temporary directory on `/tmp` or `/dev/shm` (tmpfs, owned by uid 65534 inside this sandbox), or `TMPDIR` unset | **no report**: "the data root … is unusable: /tmp is owned by uid 65534" | **no report**, the same words |
| temporary directory under a directory of mode 777 | **no report**: "its group or others may write …, mode 777" | **no report**, the same words |
| `PATH` that holds the provider's tools alone (`sh`, `base32`, `tar`, `xz`, `sha256sum` and nine others) | equal | not run to an end: the lane's own support also starts `install` |
| that `PATH` without `xz`; without `base32`; without `sha256sum` | **no report**: "tar (child): xz: Cannot exec"; "base32: command not found"; "a child: No such file or directory (os error 2)" | not run |

Counted by condition (35 for the pinned build, 31 for the tip, which did not run the four cells of `PATH`): the result stood under 22 and 22; a report with other verdicts came under 6 and 5 (and for the tip under one more on version 2's directory alone); no report under 7 and 4. In the reports with other verdicts every recorded answer equals run 1's answer to the same call of the same case, but for the answers that the failures themselves are: 3 Binds refused as `daemon_busy` (pinned) and 2 as `daemon_unreachable` (tip) under the limit of 64, and, in run 3, the two Reads that ended at their deadline (checked call by call for the limits of 64, 96 and 128 and for two of run 3's failing runs; the runs from a deleted directory and under a long path sent no call). The caller's environment, locale, zone, umask, standard input, CPU count, niceness and neighbours changed nothing; what changed a result was the working directory, the descriptor limit below 160 (pinned) and 128 (tip), the length of the path, a checkout above the temporary directory (one file of version 2), and what made no report was the ownership or mode of a directory above the data root and a missing tool.

What I did not vary: the clock (the lead's bound), the user id and the host name (no user namespace in this sandbox: `unshare -U` answers "No space left on device"), a temporary directory that forbids execution (the same), the kernel and the C library, the disk's speed, and a second host of my own. The words for the last condition of the first block: the configuration file I made up for `XDG_CONFIG_HOME` may not be one the product would read; the cell shows that the caller's variables do not reach the daemon (the provider clears its children's environment), and not what a real configuration file would do there.

Part 2 (`OUTSIDE-explore-result-table-2`) holds run 3 and the two prototypes' comparisons; the findings are `OUTSIDE-explore-inconclusive`, `OUTSIDE-explore-deadline-slack`, `OUTSIDE-explore-build-names-the-launcher` and `OUTSIDE-explore-deleted-working-directory`.
