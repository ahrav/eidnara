OUTSIDE explore: a rebuild takes the search away for its whole build, and a start followed by one commit rebuilds

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

**What I saw.** `docs/search-projection.md` says in one sentence that a search which arrives during a build slice "waits for its own deadline and answers `deadline`", and that "the window is the build's duration". Nobody had measured that window. It grows with the store by about 0.7 ms a source descriptor, and the product opens it by itself: a restart of the daemon followed by any commit rebuilds (`CatchUpHoldLost`). Seat h328, default branch at `5a867a6f5`, release build, host x86_64 (96 cores, XFS), the daemon's handler with its own slice loop in the rig of the `workspace_lifecycle` tests; four readers of `retrieval.query` and one of a second workspace ask without a pause under a deadline of 2 s.

| live source descriptors | the operator's rebuild, request to `current` (each run) | a restart, then one commit: until `current` again | searches that answered `deadline` across the rebuild, tip (each run) | a start: until the first search is served | each slice of a current family, every 5 s |
|---|---|---|---|---|---|
| 3,021 | 1.8 s | not run | 0; the longest wait 1.85 s | not run | not read |
| 9,021 | 5.5, 6.3, 5.8, 6.1 s | 9.8 s | 8 of 31, 8 of 31, 10 of 15, 9 of 26; 11 of 128 behind the restart | 1.0 s | 55 to 172 ms |
| 30,021 | 19.9, 20.0, 21.0 s | 21.7 s | 36 of 68, 39 of 44, 42 of 51; 42 of 61 behind the restart | 2.7 s | 331 to 499 ms |
| 90,021 | 65.9, 71.4 s | 79.0 s | 129 of 146, 140 of 155; 149 of 175 behind the restart | 8.5 s | 883 to 1,228 ms |

A search that did not answer `deadline` there began before the slice or fell between two slices. Reads of the Kernel (`kernel.read` by words and gated by id), a citation and a read of evidence went on at their usual 6 to 14 ms throughout. The last two columns are the same lock at other moments: the first slice of a start reopens the family with the manager held, and every slice of a current family holds it while it looks the family over, so at 90,021 descriptors the manager is held about a fifth of the time with nothing to rebuild.

**Where it stands.** `SearchLifecycleOwner::pin` takes `self.lock_within(budget)` (`crates/daemon/src/search_lifecycle_owner.rs:1898` at the tip), `run_slice` holds the same `Mutex<Managed>` across its whole work, and a rebuild's capture, export, verification and staging are one slice (`crates/daemon/examples/search_admission_records/records.rs`: "One slice ... the bound is the time a whole-store rebuild may take", one hour). The selected family is already an `ArcSwapOption` inside the manager, and a `SearchReader` keeps its family alive through a replacement, so nothing in a pin needs the manager but the way to that family.

**The commands.** `outside-h328/tools/run.sh s10000 10000 'probe=before,load=3000,load-rebuild,load=4000,load-rebuild,restart,load-commit=600000,load=4000,probe=after'` and `outside-h328/tools/phases.sh $H328_HOME/c/s10000 run 2`, which printed `step 2: requested at 370096 ms, current at 389981 ms: 19885 ms`, `2-across Q terminal 0 [..] deadline 36` and `2-across Q n=68 p50=2000.1 p95=2001.1 max=2001.1`; step 6 is the restart's commit: `from Current rebuild-search-projection-2 to Current rebuild-search-projection-3 in 23498 ms`, with `daemon: search lifecycle rebuild required: CatchUpHoldLost` in the role's log.

**What I would change, and the prototype.** Commit `e8529bd45` on `eid-outside/eid-1/outside-h328-system` (on top of `b874b73fa`, the seed's hash): the selection manager keeps what a pin needs in a reader side of its own, the owner publishes it whenever it installs a selection manager and takes it away whenever it installs anything else (a disable, a shutdown, a refusal of the records), and a pin that finds the manager held pins the family that stands selected through that side, under the checks that a pin with the manager runs. Where no family stands selected, or that pin is refused, the reader waits for the manager as on the tip. The same data roots, the same steps:

| live source descriptors | rebuild (each run) | `deadline` across the rebuild, prototype | median and longest wait across it | answers |
|---|---|---|---|---|
| 9,021 | 6.0, 5.8 s | 0 of 8,554; 0 of 8,266 | 1.8 ms; 347 and 354 ms | the same mix of `fused 0` and `fused 1` as before and behind |
| 30,021 | 20.9, 20.5 s | 0 of 26,837; in the run that began with a start, 4 of 26,428, all in the start's first slice | 1.8 ms; 1.2 s | the same |
| 90,021 | 72.4 s | 16 of 84,386: 12 in the start's first slice, 4 in one round where the new family is selected (about 4 s) | 1.9 ms; 2.0 s | the same |

Across all the seat's runs on the tip and on the prototypes the readers at work got 380,137 answers of a search, 166,243 of them for a text that the history had taken out, and 0 served one (`outside-h328/tools/leaks.sh`).

**Limits.** One host; each cell is the runs shown. The handler runs in the test's process, the rig drives the claim consumer by hand, and the model is a test engine: with a real model the embedding jobs that a rebuild writes anew add work that this does not show. The prototype leaves a window where the slice clears the selected family while it opens the replacement (4 s at 90,021 descriptors), and the start's first slice as it is; a landing would keep the predecessor selected until the replacement is open. I have not shown that a reader which pins inside a retirement or a disable is always judged as on the tip: the fallback sends every refused pin back under the manager. The tree's suites on the head with both prototypes (release, `--all-features`): `search_replacement` 166 passed, `query_route_handler` 16, `projection_admission` 16, `search_seed` 13, and `search_lifecycle_owner` 140 passed and 1 failed, `a_pin_waits_for_the_owner_only_within_its_budget`, the test that states the wait. The 13 removals of table 2 run on the prototypes give the tip's rows word for word. The readers' texts are made-up words with 0 or 1 hit a query.
