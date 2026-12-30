OUTSIDE explore: a commit inside a rebuild that lasts more than a minute turns the gated reads `stale` and `abstained` until the rebuild ends, so a session gets no memory block

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

**Amended at 10:40 UTC.** The first filing (10:25) named three windows. Two of them, "behind a start" and "at the start of the rebuild", stood in runs over data roots whose claim consumer was behind when the run began (my earlier runs drive that consumer by hand and had left commits unpassed), and a run over the same root once it was level showed neither. I withdraw both. The third window stands in three runs of three and is the finding.

**What I saw.** With ranked search admitted and the daemon's own claim slices running as shipped, a commit that arrives while a build slice runs is passed by no consumer until the build ends. Sixty seconds behind that commit the gated `kernel.read` of `auto_inject` answers `abstained` and the gated read of `explicit_search` answers `stale`, and they go on so until the build has ended, within a second of the record's `current`. `abstained` there means that no `<project-memory>` block is composed (`docs/host-wire-protocol.md` on `project_memory`: `{"kind": "withheld", "state"}`). A rebuild lasts more than a minute from about 80,000 source descriptors on (0.73 ms a descriptor on this host), and a restart followed by a commit starts one, with that commit inside it. Seat h328, default branch at `5a867a6f5`, release build, host x86_64, the daemon's handler in the rig of the `workspace_lifecycle` tests with `StartOptions::claim_sources` on (`H328_CLAIMS=1`), the data root of 90,021 live source descriptors; one reader of each gated read asks every 5 ms.

| run | the rebuild | the commit, ms of the role | `abstained` on `auto_inject` | `stale` on `explicit_search` by id | the record `current` at |
|---|---|---|---|---|---|
| `claims` | the operator's, 67.0 s | 25,370 | 85,400 to 91,700 (913 answers) | 85,370 to 91,703 | 91,436 |
| `claims-restart` | the product's own behind a start (`rebuild required: CatchUpHoldLost`), 72.3 s from the commit | 19,027 | 79,674 to 90,380 (1,584 answers) | 79,031 to 90,382 | 91,274 |
| `claims-level` | the operator's, 75.6 s | 19,902 | 80,635 to 93,213 (1,823 answers) | 79,901 to 93,213 | 94,130 |

In each run the first `stale` answer stands 60,000 ms behind the commit, to within 4 ms. In `claims-level` the Kernel's `outbox_consumers` was read every half second: `claim-sources` stood at 90546 from before the commit (tip 90547) until 64 s behind it, and at 90548 only once the build had ended. At 9,021 and 30,021 descriptors the rebuild ends first (6 and 22 s) and this window does not open. In the same seconds a `retrieval.query` answers `deadline` (143 of 151 in `claims-restart`), so the plugin's words for `abstained`, "use explicit search if needed", lead to a second refusal.

**Where it stands.** `crates/daemon/src/kernel_routes/serving.rs`: a gated read is lagging when a counted consumer's oldest unpassed row is `LAG_AGE_THRESHOLD_MS` (60 s) old, and `unserved_consumers(true)` leaves no consumer out where a lifecycle owner runs the claim consumer. `run_slice_loop` (`crates/daemon/src/search_lifecycle_owner.rs`) runs one claim slice ahead of each lifecycle slice, and a build is one lifecycle slice, so no claim slice runs for as long as a build does. `docs/search-projection.md` names the rule ("once that consumer's oldest unconsumed row is 60 s old") and not that a build is what stops the consumer.

**The commands.** `outside-h328/tools/run.sh s30000 0 'load=15000,load-commit=600000,load=20000' H328_REOPEN=1 H328_OUT=claims-restart H328_CLAIMS=1` over the root that `run.sh s30000 30000 ...` seeded, then `outside-h328/tools/windows.sh K-auto abstained $H328_HOME/c/s30000/claims-restart.*.samples.tsv`, which printed `79674 to 90380 ms (10706 ms, 1584 answers)`, beside `19027 commit: available` and `91274 record Current rebuild-search-projection-6` in `claims-restart.events.tsv`.

**What I would change.** The claim slice keeps its turn while a build runs (a thread of its own, or a build that yields between its pages), so that a commit inside a build is passed within the slice's 5 s. I read the loop and did not build this.

**Limits.** Three runs, one size, one host; the handler in the test's process; no harness was started, so that a session's request went out without its block is read from the wire's words and not seen. The two withdrawn windows are not explained: something in a root whose claim consumer is behind makes the gated reads lag for 1.3, 4.5 and 16 s right behind a rebuild's recording at the three sizes, and I did not find what. Without admission records the claim consumer is left out of a gated read's freshness and none of this applies.
