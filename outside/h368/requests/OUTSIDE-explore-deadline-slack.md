OUTSIDE explore: the slack of the fixtures' deadlines: shared-case files fail by time alone on the tip's build below one tenth of a CPU, the report says no word of time, and a prototype that states the nearest call

## What I need

Nothing. This is an outside seat's finding for the lead. (Filed 21:19 UTC; this text, of 21:52 UTC, adds version 2's directory, the contract's words, the prototype and the measured change of two deadlines.)

## What I have

Seat h368 (explore, fields; O4.4), host x86_64 (`uname -m`, 96 CPUs), default branch at `e39478d2b`, branch `eid-outside/eid-1/outside-h368-fields`. The idea is how a real-time system holds a deadline: it states the worst-case response time beside the deadline and reports the slack, and a control engineer reports a margin and not only "stable". The case files state a deadline in 280 to 296 answered calls of the release's directory (`deadline_ms`, 1,000 ms in each shared-case file); the scripted provider answers in microseconds whatever the host, the real build in time that the host decides. No lane measures how near a passing run came.

**The measure.** For every Find and Read (and `write`, `capture`) whose `deadline_ms` lies in the contract's range and that was answered: the time from the suite's call to the provider's return, as a share of the call's deadline. A provider between the suite and the real one keeps it (`Timed`, `crates/portable-conformance/tests/outside_h368/mod.rs`); `outside/h368/slack.sh` reads it.

**Idle host, the run free on 96 CPUs, 10 runs each (run 1).**

| build, directory | answered calls with a deadline, 10 runs | largest share of a deadline | mean time |
|---|---|---|---|
| pinned build of release 1, release's 49 files | 2,800 | 0.0052 (5.2 ms of 1,000) | 0.9 ms |
| tip `e39478d2b` (debug), release's 49 files | 2,960 | 0.0089 (8.9 ms of 1,000) | 2.8 ms |
| tip, version 2's 72 files | 3,740 | 0.0161 (16.1 ms of 1,000) | 2.1 ms |

**The whole run (suite, gateways, daemon) on one CPU that K busy loops share with it (run 3; `taskset`, loops of the seat's own).** One run a cell unless a count is given.

| share of one CPU | pinned, release's files | largest share | tip, release's files | largest share | tip, version 2's files | largest share |
|---|---|---|---|---|---|---|
| 1 (K=0) | 37 pass | 0.004 | 40 pass | 0.050 | 40 pass | 0.041 |
| 1/2 | 37 pass | 0.069 | 40 pass | 0.196 | 40 pass | 0.181 |
| 1/4 | 37 pass | 0.189 | 40 pass | 0.469 | 40 pass | 0.466 |
| 1/8 | 37 pass | 0.150 | 40 pass, 3 of 3 runs | 0.852, 0.860, 0.783 | 40 pass | 0.865 |
| 1/10 | not run | | 38 pass, 2 fail, 2 of 2 runs | over (1.06 s, 1.10 s) | not run | |
| 1/12 | not run | | 38 pass, 2 fail, 2 of 2 runs | over | not run | |
| 1/16 | 37 pass | 0.462 | 38 pass, 2 fail, 3 of 3 runs | over (1.10 s, 1.16 s, 1.13 s) | 37 pass, 3 fail | over (1.10 s) |
| 1/32 | 37 pass | 0.560 | 38 pass, 2 fail | over | not run | |

On the release's files the same two cases fail in all eight failing runs, at the same step, with the same words:

```
retired-behind-a-restart.json            step 20  "the Read answers unavailable, not Content"
shared-case-2-outside-a-repository.json  step 15  "the Read answers unavailable, not Changed"
```

Each is the first Read on a gateway that was bound behind `{"store": "restarted"}`. That call is the tightest of the directory on both builds at every load: on one idle CPU it takes 48 to 50 ms on the tip where the median call takes 2.6 ms. On version 2's files, at one sixteenth: `shared-case-2-in-a-repository.json` step 19 ("the Read answers unavailable, not Changed"), `shared-case-3-transient-input.json` step 12 (the Find reports `memory` as `Unavailable` where the case expects `Complete`) and `erased-behind-a-restart.json` step 32 ("the answer differs from the answer of \"without\""), each the first call that reads the store behind a `{"store": "restarted"}` and a new Bind. So the fixtures' slack is set by one kind of cold call, and the first verdicts to turn by time alone are shared acceptance cases': one of the release's six, two of version 2's five.

**What the joint result says then.** The report of each failing run reads `"contract_version": 1, "bound_versions": [1], "build": "e9a74f31…bc81", "host_revision": "outside-h368", … "passed": false`, the names of the run that passed 40 cases, and the reasons above. The answer itself is `{"outcome":"unavailable"}`, the contract's word for a store that is away. Neither the answer nor the report holds a time or a deadline, so a reader takes it for a fault of the build's restart, and the scripted provider passes the same file on the same host: "both run" holds on this host and parts on a slower one.

**What the contract says of it.** By the contract the build did nothing wrong. Read's table of outcomes (`docs/portable-contract.md`) has `unavailable` for "the provider could not answer: the daemon is lost or no longer accepts the binding's project, the deadline ended, …", and the caller's table has, for `unavailable` of a Find or a Read, "Resend a bounded number of times, each once the earlier line has its answer or on a new gateway". The README says the same of this very moment: "Right behind the start a Find can answer `unavailable` until the store is read: send it again." The suite sends each call once (`crates/portable-conformance/src/suite.rs`, its first lines), and the two files expect `content` and `changed` of the first Read behind a restart. So on a slow host the case fails a build that answers as the contract lets it, where a host that keeps the contract's caller's rule would have sent the Read again and read the content.

**How far that is from a host's runner.** The bet expected the turn below what a two-CPU shared runner reaches. It did not come there: the tip's debug build holds at one eighth of a CPU (at 78 to 87 percent of the tightest deadline), and release 1's optimized build still holds at one thirty-second (56 percent). A debug build of a host's own checkout under a parallel test runner with ten or more runnable processes a CPU does reach it. The measurement leaves open: a release build of the tip (not built here; one build tree, and the lane's payload needs a debug build), a slow disk (the seats h73 and h166 slowed the volume; I did not), and any second host.

**Prototype** (`crates/portable-conformance/src/suite.rs` +103 −8 and `lib.rs` +2 −2 over two commits, the second `0c722570d`, on the branch). The suite clocks each call that states a deadline, and the report gains one member, `tightest`: of the answered calls whose deadline lies in the contract's range, the one that took the largest share of its deadline, as a class and no time (`under_a_tenth`, `under_a_half`, `over_a_half`, `over_the_deadline`), with the case, the step and the deadline from a tenth up. A time in the report would end what run 1 found (60 of 60 reports byte for byte equal); the class keeps it. Measured:

| run | tip's report | prototype's report |
|---|---|---|
| idle, 5 runs each on the scripted provider, the pinned build and the tip | `passed: true` | the same, and `"tightest": {"used": "under_a_tenth"}`; `report.json` byte for byte equal, 5 of 5 on each |
| tip on 1/2 and on 1/4 of a CPU | `passed: true`, as idle | `under_a_half`, step 15 of `shared-case-2-outside-a-repository.json` |
| tip on 1/8 of a CPU | `passed: true`, as idle | `over_a_half`, step 20 of `retired-behind-a-restart.json` |
| tip on 1/16 | `passed: false`, two Reads "unavailable" | the same, and `over_the_deadline`, step 15 of `shared-case-2-outside-a-repository.json` |
| pinned build on 1/16 | `passed: true`, as idle | `under_a_half`, step 20 of `retired-behind-a-restart.json` |

So a reader of the prototype's report sees the run at one eighth of a CPU coming, and reads the failure at one sixteenth as time. The starved rows were run with the member's first form, which named the call at every class; the form on the branch leaves the call out under a tenth, since on the scripted provider the slowest of 478 quick calls was another one from run to run (step 64, 64, 30), which made two reports of one run differ.

**What else I would change, the first of it measured.** (1) Give the first call behind a restart the contract's longest deadline, or have the suite resend an `unavailable` where the case expects content, as the caller's table says. Measured for the first: a copy of the release's directory with `"deadline_ms": 5000` in the place of 1,000 at those two Reads alone (`retired-behind-a-restart.json` step 20, `shared-case-2-outside-a-repository.json` step 15), on the tip (`r3-starve-dir.sh`):

| share of one CPU | release's files as they are | with 5,000 ms at the two Reads | time of the two Reads |
|---|---|---|---|
| 1/10 | 38 pass, 2 fail | 40 pass, verdicts and answers of run 1 | 1.12 s, 1.17 s |
| 1/16 | 38 pass, 2 fail | 40 pass, the same | 1.48 s, 1.53 s |
| 1/32 | 38 pass, 2 fail | 40 pass, the same | 3.65 s, 3.68 s |
| 1/64 | not run | 37 pass, 3 fail: the two Reads at 5.16 s (`unavailable`) and 5.43 s ("the provider failed: no answer within 5250 ms"), and a warm Find of `workspaces-that-read-alike.json` ("no answer within 1250 ms") | over |

At one thirty-second the next call of a 1,000 ms deadline took 0.56 s; at one sixty-fourth the directory fails whatever the two deadlines are, and the scripted provider still passes all 49 (10 s and 21 s of wall time at one thirty-second and one sixty-fourth, against 0.3 s). The files of a release are fixed at its tag; the change would be the default branch's and a later release's. (2) For the contract's owner, outside this seat's reach: an answer that a deadline ended could say so (the seat h17's ground, the dead end at `deadline`).

**Commands.** `outside/h368/r3-starve.sh <out dir> <cpu> <K>...` (with `H368_R3_PROVIDERS=real` and `H368_R3_SUFFIX` for the repeated runs), `r3-starve-v2.sh` for version 2's directory, then `outside/h368/slack.sh <out dir>/*.answers.jsonl`; `r3-starve-dir.sh` for a case directory of the caller's, `p4-prototype-tightest.sh` for the prototype's idle runs; records under `outside/h368/records/` (`r1/`, `r3/`, `r3v2/`, `slackfix/`, `p4b/`, `p5/`) on the branch.
