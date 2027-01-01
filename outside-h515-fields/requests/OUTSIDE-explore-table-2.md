OUTSIDE explore: table, part 2: every figure with its run, its count and its spread, and the checks

## What I need

Nothing. This is an outside seat's result table for the lead (part 2 of 2).

## What I have

Seat h515 (explore, fields; O2.1), host x86_64 (`uname -m`), 96 cores, the checkout and the scratch on xfs over one NVMe device, 245 GiB free at 06:13 UTC. The tip is the default branch's `4f7f3d729b`; the prototype's commits are `3237122c32`, `bce6091ad8` and `7687530432` on `eid-outside/eid-1/outside-h515-fields`. Headings name the place of each run in `~/research/outside/records/runs.log` (on the branch: `outside-h515-fields/runs.log`).

**1. Where a project's name stands (the tip; `census.sh`, both SQLite files dumped read-only, every other file under the data root searched; one count a project, the daemon's own consumer settled).**

| Table of the Kernel store | Column | N=10 (alpha) | N=100 (delta) | N=1,000 (gamma) |
| --- | --- | --- | --- | --- |
| `decisions` | `scope_id` = `project:<digest>` | 10 | 100 | 1,000 |
| `observations` | `scope_id` | 10 | 100 | 1,000 |
| `commit_log` | `operation_key` = `<digest>:commit:<key>` | 10 | 100 | 1,000 |
| `operation_receipts` | `operation_key` | 10 | 100 | 1,000 |
| `scopes`, `scope_term`, `object_registry`, `change_event` | the scope's own row | 1 each | 1 each | 1 each |
| all | | 44 | 404 | 4,004 |

The root's path stands in 0 rows and 0 files for these projects, which a gateway's seeding statement wrote; the Memory Store holds nothing of them. A count taken 3 seconds behind the last write read 305 for delta, since the daemon writes the observations behind the commit; the table's figure is the settled one.

A harness's project (heading `CENSUS of a harness's project`; two Pi sessions, four memories by the memory tool): 35 rows of 10 tables of the Kernel store hold the digest (the eight above and `use_outcome_sessions`, `use_outcomes`), and in the Memory Store `cache_state` holds the digest (one row a session) and `transform_session_roots` holds the path by value (two rows a session). The census matches a path as a prefix, so the old path's count of 6 path rows holds the 2 of the renamed folder's session.

**2. What one rename writes (`ROWS`, `ROWS, second look`; the prototype; one run each).** `commit_log` +2 and `operation_receipts` +2 and no other table of either file; of 253 dumped rows of the Kernel store 1 differs behind the act, SQLite's own `sqlite_sequence`; 0 of the project's 44 rows. The write-ahead log grew from 90,672 to 156,592 bytes.

**3. Times (release builds of `4f7f3d729b` and `3237122c32` made on this host; one data root with three projects of 10, 100 and 1,000 memories; wall time of the whole operator command by `date +%s%N`; a Bind's time is the `duration_us` of the gateway's own line).**

| What | N=10 | N=100 | N=1,000 | Runs | The same build against itself |
| --- | --- | --- | --- | --- | --- |
| `workspace rename`, median of 20 acts, three rounds | 16.8, 16.4, 16.5 ms | 17.0, 16.5, 17.0 ms | 19.1, 18.3, 19.1 ms | 180 acts | 0.4, 0.5 and 0.8 ms between rounds |
| the same, minimum and maximum of all 60 | 15.7 to 42.3 ms | 15.6 to 22.6 ms | 18.0 to 27.5 ms | | |
| `workspace show`, median of 20, three rounds | 8.6, 8.6, 8.5 ms | 8.7, 8.8, 8.7 ms | 10.0, 10.1, 10.0 ms | 180 reads | 0.1 ms between rounds |
| a bound mapped Bind of version 2, the tip, median of 30, six sets in two rounds | 2,713, 2,679, 2,697, 2,715, 2,805, 2,662 µs | | 3,580, 3,467, 3,472, 3,563, 3,576, 3,519 µs | 360 Binds | 5.4 percent at N=10, 3.3 percent at N=1,000 |
| the same, the prototype, 180 name commits in the log | 2,691, 2,752, 2,721, 2,873, 2,836, 2,856 µs | | 3,538, 3,476, 3,474, 3,547, 3,559, 3,579 µs | 360 Binds | 6.8 percent at N=10, 3.0 percent at N=1,000 |

Reading: the rename's time grows by 2.0 to 2.6 ms from N=10 to N=1,000, and the read that it ends with grows by 1.4 to 1.6 ms alone; a rename takes that count twice (behind the open of its closing read, and the read). The act's own work, two commits and one read of the name commits, shows no growth that I can tell from the rounds' spread. A Bind on the prototype lies inside the tip's own spread at N=1,000 and up to 2.4 percent above its upper end at N=10 in the second round, within the prototype's own drift between its two rounds (2,691 to 2,752 µs in the first, 2,836 to 2,873 µs in the second). I take no cost of the name's lookup at a Bind as shown, and none as excluded below about 0.2 ms. The read of every name commit at each act and at the store's open grows with the number of acts, not with N; at 180 commits it is inside these figures.

A side figure that the Bind's rows show, of the tip as well: a bound Bind costs about 0.8 ms more at 1,000 memories than at 10, which is the count of `kernel.project.show` behind every route's open (`Route::held`).

**4. The documented roads beside the act.** Inside one data root: `workspace export` and `workspace import` store 0 of 10 lines (T7). The README's way, one statement a memory: one act a memory and 0 keys kept (PI-T3: one of one; seat h454 on 31 December: 0 of 2). The prototype: one act whatever N, every key and revision kept (10 of 10, 12 of 12, 4 of 4, and 20 of 20 sampled at N=1,000).

**5. The checks on the prototype's last commit `7687530432`** (added at 07:31 UTC, behind the lead's note that the text ended at point 4; whole in `OUTSIDE-explore-answer-3-suites`). `cargo fmt --all -- --check` clean. CI's Clippy line (`--workspace --all-targets --all-features --locked -- -D warnings`), CI's Docs line under `-D warnings` and `cargo check --workspace --no-default-features --locked`: exit 0 each, no warning. The daemon's library tests as CI runs them (`cargo nextest run --locked --profile ci -p daemon --lib`): 5,263 run, 5,263 passed, 18 skipped. Seven more of the daemon's test targets under the same profile: 260 run, 260 passed. `portable_gateway`: 476 passed. `portable_isolation`: 38 passed. `workspace_lifecycle`: 246 passed, 5 failed, the five of `show::` that hold the answer of `kernel.project.show` to its exact members, which the member `scope_id` breaks. The gateway's crate: 50 passed. The conformance crate: 359 passed. Under plain `cargo test` the daemon's library fails 20 tests at their watchdogs on the prototype and the same 20 at the tip (5,243 and 5,238 passed); the 20 pass by themselves. Not run: the daemon's other 144 test targets, the rest of the workspace, the TypeScript checks (no TypeScript file is changed).
