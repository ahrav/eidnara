OUTSIDE explore: a directory's run in shards on a real build gives the same report in a quarter to a third of the time, and two files take two thirds of version 2's 33 seconds

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h427 (explore, fields), for the source's statement O4.4; the measured comparison that the bet names. Host x86_64 with 96 cores, default branch at `0826bd0a30d993465cb880482994c2e49a7394cc`, branch `eid-outside/eid-1/outside-h427-fields` at `4a9c96e06e`. The build is this crate's own `eidnara-host` (debug) with a development payload, started as `crates/daemon/tests/portable_build.rs` starts it; the suite's function is `run`, as on the default branch.

**The idea.** Once a case's verdict is a function of the case and the build (the requests `OUTSIDE-explore-verdict-by-company` and `OUTSIDE-explore-prototype-run-asks-versions`), a directory's run can be cut into shards, each on a daemon of its own, and the shards' reports laid together, as a build system shards a hermetic test. A run in one piece starts one daemon and runs every case on it one after the other.

**The comparison**, three rounds each, nothing else running on the host:

| directory | arrangement | runs at a time | wall time, 3 rounds | summed time of the runs | verdicts not as in one piece | merged report against one piece |
|---|---|---|---|---|---|---|
| `fixtures` (51 files) | one piece | 1 | 14.33, 14.33, 14.37 s | 14.3 s | 0 | the same bytes |
| `fixtures` | one file a shard | 32 | 3.43, 3.43, 3.42 s | 75.2 to 76.7 s | 0 of 51, three times | the same bytes, three times |
| `fixtures` | 7 shards of 8 files | 7 | 3.89, 3.87, 3.88 s | 20.5 s | 0 | the same bytes |
| `fixtures-version-2` (83 files) | one piece | 1 | 33.22, 33.23, 33.26 s | 33.2 s | 0 | the same bytes |
| `fixtures-version-2` | one file a shard | 32 | 12.33, 12.33, 12.31 s | 131.6 to 132.0 s | 0 of 83, three times | the same bytes, three times |
| `fixtures-version-2` | 11 shards of 8 files | 11 | 13.90, 13.89, 13.89 s | 44.4 s | 0 | the same bytes |

The same build against itself is the first row of each directory: a spread of 0.3 percent (14.33 to 14.37 s) and 0.1 percent (33.22 to 33.26 s); an earlier run of the whole table gave 14.29 to 14.38 s, 3.40 to 3.47 s, 33.21 to 33.23 s and 12.29 to 12.36 s. "Merged report" is the shards' reports laid together by `merged_report` of the measurement (`crates/portable-conformance/tests/outside_h427/arrange.rs`: the cases in the directory's order, the union of `bound_versions`, `passed` computed anew) and written as JSON; it has the SHA-256 of the report in one piece (`9cd370339a19e33e...` for version 2's directory). So on this build a run in shards is 4.2 times faster for the release's directory and 2.7 times for version 2's, at 5.3 and 4.0 times the summed seconds, and tells the same.

**Where version 2's time is.** Each file alone takes 1.18 to 1.95 s (median 1.23 s) but for two: `erased-behind-a-restart.json` 12.15 s and `deleted-beside-a-workspace.json` 12.14 s. They are 24.3 of the 126.3 summed seconds, set the floor of 12.3 s under any sharding, and are about 22 of the 33.2 s in one piece. A launcher of mine in front of the build's wrote what each of the operator's commands answered (`the_operators_commands_of_a_case_by_their_answers_on_a_real_build`, each file alone on a store of three memories):

    seconds from the first command's start, to its end, status, answer
       0.00    4.88  status 1  {"cause":"claim_artifacts","joined":[],"state":"pending"}
       5.14    5.17  status 1  {"cause":"claim_artifacts","joined":[],"state":"pending"}
       ... 16 more, one every 0.28 s, each about 0.03 s, the same answer ...
       9.92    9.96  status 0  {"joined":[],"state":"done"}
    workspace erase-record --workspace case-0-a --key mem_1cb3ca50ffbe270ef3b6e75b0a334a43 --operator portable-conformance

`workspace delete-memory --workspace case-0-a --operator portable-conformance` reads the same: 4.85 s inside the first command, then `pending` with the cause `claim_artifacts` until `done` at 9.94 s, 19 commands in all. The provider's wait is only its pause of 250 ms between commands (`PENDING_PAUSE`, `crates/portable-conformance/src/build_provider.rs`); the ten seconds are the product's.

**What I would hand on.**
1. For the suite: nothing has to change for a host to run a directory in shards on a build that serves what the directory asks; the measurement's `pooled` and `merged_report` are 80 lines and could stand in the crate as a function over a provider factory. Its limits are in the request `OUTSIDE-explore-rule-between-two-cases`: a merged report holds no rule between two shards' cases, and `listed_but_not_served` of a merged report sees one shard at a time.
2. One line for another seat or ticket, outside this seat's statement: an operator's erase of one record, and a delete of one workspace's memory, take 9.9 s from the first command to `done` on an idle real build with three memories, 4.9 s of it inside the first command and the rest under `pending` with the cause `claim_artifacts`; these two commands are two thirds of the time that version 2's directory takes on a real build.

**Limits.** One host, a debug build, the tip's build alone (the pinned build was not timed in shards); 32 daemons at a time took no answer past a deadline here, and a smaller host would have to take fewer. The wall times include each run's start of its daemon and exclude nothing but the cargo build. The verdict columns hold for `run`; under `run_asking` the arrangements' tables (first two requests) say the same for every file alone.

**The commands** (244 s and 24 s):

    H427_OUT=<dir> H427_PHASE=time H427_WORKERS=32 H427_ROUNDS=3 H427_CHUNK=8 EIDNARA_TEST_SEEDER_BIN=$PWD/target/debug/examples/test_seeder cargo test --locked -p daemon --test outside_h427_real -- --exact the_time_of_a_directory_in_one_piece_and_in_shards_on_a_real_build
    H427_OUT=<dir> H427_PHASE=trace H427_TRACE_FILES=erased-behind-a-restart.json,deleted-beside-a-workspace.json EIDNARA_TEST_SEEDER_BIN=$PWD/target/debug/examples/test_seeder cargo test --locked -p daemon --test outside_h427_real -- --exact the_operators_commands_of_a_case_by_their_answers_on_a_real_build --nocapture

The records: `~/research/outside/time/real-times-1.tsv` and `real-times-2.tsv`, the reports in one piece and merged of round 1, `~/research/outside/trace/` (the two traces, 19 lines each), `~/research/outside/real/real-runs.tsv` (each file alone with its seconds).
