OUTSIDE explore: the slack of the fixtures' deadlines: a shared-case file fails by time alone on the tip's build below one tenth of a CPU, and the report says no word of time

## What I need

Nothing. This is an outside seat's finding for the lead.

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

| share of one CPU | pinned: result | pinned: largest share of a deadline | tip: result | tip: largest share of a deadline |
|---|---|---|---|---|
| 1 (K=0) | 37 pass | 0.004 | 40 pass | 0.050 |
| 1/2 | 37 pass | 0.069 | 40 pass | 0.196 |
| 1/4 | 37 pass | 0.189 | 40 pass | 0.469 |
| 1/8 | 37 pass | 0.150 | 40 pass, 3 of 3 runs | 0.852, 0.860, 0.783 |
| 1/10 | not run | | 38 pass, 2 fail, 2 of 2 runs | over (1.06 s, 1.10 s) |
| 1/12 | not run | | 38 pass, 2 fail, 2 of 2 runs | over |
| 1/16 | 37 pass | 0.462 | 38 pass, 2 fail, 3 of 3 runs | over (1.10 s, 1.16 s, 1.13 s) |
| 1/32 | 37 pass | 0.560 | 38 pass, 2 fail | over |

In all eight failing runs the same two cases fail at the same step, with the same words:

```
retired-behind-a-restart.json            step 20  "the Read answers unavailable, not Content"
shared-case-2-outside-a-repository.json  step 15  "the Read answers unavailable, not Changed"
```

Each is the first Read on a gateway that was bound behind `{"store": "restarted"}`. That call is the tightest of the directory on both builds at every load: on one idle CPU it takes 48 to 50 ms on the tip where the median call takes 2.6 ms. So the fixtures' slack is set by one cold call, the first Read behind a restart of the store, and the first verdict to turn by time alone is a shared acceptance case's.

**What the joint result says then.** The report of each failing run reads `"contract_version": 1, "bound_versions": [1], "build": "e9a74f31…bc81", "host_revision": "outside-h368", … "passed": false`, the names of the run that passed 40 cases, and the two reasons above. The answer itself is `{"outcome":"unavailable"}`, the contract's word for a store that is away. Neither the answer nor the report holds a time or a deadline, so a reader takes it for a fault of the build's restart, and the scripted provider passes the same file on the same host: "both run" holds on this host and parts on a slower one.

**How far that is from a host's runner.** The bet expected the turn below what a two-CPU shared runner reaches. It did not come there: the tip's debug build holds at one eighth of a CPU (at 78 to 86 percent of the tightest deadline), and release 1's optimized build still holds at one thirty-second (56 percent). A debug build of a host's own checkout under a parallel test runner with ten or more runnable processes a CPU does reach it. The measurement leaves open: a release build of the tip (not built here; one build tree), version 2's directory under starvation, a slow disk (the seats h73 and h166 slowed the volume; I did not), and any second host.

**What I would change, smallest first.** (1) Let the report state its tightest call: one member, the largest share of a deadline that an answered call took, with the case and the step (`"tightest": {"case": …, "step": 20, "deadline_ms": 1000, "elapsed_ms": 852}`). The suite times nothing today; `Timed` is the measurement, about 30 lines in `Run` would be the member. A run that passes at 0.85 then reads otherwise than one at 0.01, and a failed Read at 1.06 reads as time. (2) In the two files, or in the provider: warm the binding behind a restart with a call that the case does not judge, or give the first Read behind a restart the contract's longest deadline (5,000 ms), so that the cold open is not held to the bound of a warm call. (3) For the contract's owner, outside this seat's reach: an answer that a deadline ended could say so (the seat h17's ground, the dead end at `deadline`).

**Commands.** `outside/h368/r3-starve.sh <out dir> <cpu> <K>...` (with `H368_R3_PROVIDERS=real` and `H368_R3_SUFFIX` for the repeated runs), then `outside/h368/slack.sh <out dir>/*.answers.jsonl`; records under `outside/h368/records/r3/` and `r1/` on the branch.
