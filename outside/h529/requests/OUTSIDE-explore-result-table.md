OUTSIDE explore: result table, part 1 (the runs)

## What I need

Nothing. This is part 1 of an outside seat's result table for the lead. Part 2, `OUTSIDE-explore-result-table-2.md`, holds what the runs say for and against O4.2, the sentences and the bet's expectations.

## What I have

Seat h529 (explore, fields), 4 hours from 10:19 UTC on 1 January 2027, for the source's statement O4.2. Host x86_64 by `uname -m`, 96 cores, 369 GB of memory, xfs over NVMe, nobody else on it. Written again at 12:40 UTC with the runs of the prototype's final form; the first form of this page, which the lead received at 11:46 UTC, held the runs of an earlier form (`6e1b1863ec`), which read the same words and stand in the records. To the driver's question of 12:20 UTC: no script of mine called a model since 18:16 UTC on 31 December; 0 calls, 0 stops, 0 that went again. I start no model.

**A. What ran.**

- The tip: the default branch at `e2a98aa3ad`, `eidnara-host` built by `CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo build --release --locked -p daemon --all-features --bin eidnara-host` (sha256 `ac154a002d05bdfe6ff95da888e7400da6bc3f9c5a72d3d20ed188b263346209`).
- The prototype: my branch `eid-outside/eid-1/outside-h529-fields` at `991cb3e4c0`, the tests' binary built with the same setting (sha256 `1d24f382e4e3bb12c0e58388e7dc2060a27856df22190fbc7b8b673b92801ef7`). The commits behind it change the driver's words and the records alone.
- Why debug assertions: a plain release build answers a start over the suite's development payload with "native_payload_invalid: --payload-dir requires --payload-manifest-digest in a release build". I built no payload by the README's Install block, so the eight locked inputs came by neither road.
- The driver: `crates/daemon/tests/portable_build/outside_h529.rs`, three ignored runs (`h529_cases_behind_a_restart`, `h529_costs`, `h529_the_kept_level_under_two_writers`) over the suite's own `BuildProvider` and `GatewayProcess`: a daemon and a gateway as child processes under a data root of each run's own, and a made-up host. `H529_BIN` names the binary; unset, the branch's own. A record's one field is `harbor gate<number>v<revision>`, 19 bytes.
- Records: `outside/h529/records/` on the branch, and `~/research/outside/records/` on this host.

**B. The cases** (the rows stand word for word in the two findings). 8 cases, 14 rows, twelve records: `cases-tip-e2a98aa3ad-run2.log` and `cases-prototype-991cb3e4c0.log`; the earlier forms of the prototype read the same 14 words (`cases-prototype-6e1b1863ec.log`), and each build read the first 11 rows once more.

| build | Finds | rows in which the copy is level | rows in which it differs | `stale` | `current` | refused |
| --- | --- | --- | --- | --- | --- | --- |
| tip | without `level` | 6 | 8 | 14 | 0 | 0 |
| tip | with `level` | 6 | 8 | 0 | 0 | 14, `{"refusal":"malformed_request"}` |
| prototype | without `level` | 6 | 8 | 14 | 0 | 0 |
| prototype | with `level` | 6 | 8 | 8, the rows that differ | 6, the rows that are level | 0 |

**C. The costs, every run shown** (`h529_costs`, one fresh data root a run; milliseconds through the gateway, as the driver's clock sees a line's answer; the median, with the p99 of the writes or the highest of 9 Finds in brackets; store bytes are the files under `eidnara/context/kernel`). T is the tip, P the prototype. Order: T 1,000 a, T 1,000 b and T 10,000 a and b between 11:03 and 11:27 UTC, each beside a run of an earlier form of the prototype; then P 1,000 e, P 1,000 f, P 10,000 c, T 100,000 and P 100,000 b between 12:10 and 12:32. No build of mine ran beside any run shown.

| row | T 1,000 a | T 1,000 b | P 1,000 e | P 1,000 f | T 10,000 a | T 10,000 b | P 10,000 c | T 100,000 | P 100,000 b |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| first hand-in of every record | 4.01 (14.25) | 3.97 (14.06) | 3.91 (13.96) | 3.96 (14.06) | 4.13 (18.61) | 4.17 (18.57) | 4.20 (18.71) | 4.31 (20.35) | 4.29 (20.36) |
| the same, wall seconds | 4.4 | 4.4 | 4.3 | 4.4 | 49.0 | 48.7 | 49.4 | 517.5 | 515.6 |
| store behind them, bytes a reference | 13,554 | 13,689 | 13,599 | 13,571 | 8,595 | 8,601 | 8,927 | 6,675 | 6,695 |
| Find of one record's word, no level | 1.28 (2.68) | 1.28 (2.47) | 1.23 (2.46) | 1.30 (2.64) | 9.90 (11.75) | 10.77 (11.63) | 10.29 (11.35) | 139.10 (177.58) | 108.92 (137.23) |
| the same behind a daemon's restart | 1.23 (2.00) | 1.28 (1.90) | 1.24 (1.88) | 1.26 (1.87) | 9.43 (10.12) | 9.47 (10.02) | 9.82 (10.17) | 106.57 (111.37) | 109.56 (111.42) |
| the host works the level of its records | | | 0.11 | 0.11 | | | 0.98 | 9.44 | 9.71 |
| the first Find that states the level; the daemon reads every row once | refused, 0.05 | refused, 0.06 | 3.11 `current` | 2.80 `current` | refused, 0.09 | refused, 0.08 | 24.13 `current` | refused, 0.12 | 304.65 `current` |
| the later Finds that state it | | | 1.35 (1.41) | 1.36 (1.51) | | | 8.78 (8.92) | | 112.15 (113.41) |
| Find of one record's word, no level, again | 1.20 (1.24) | 1.23 (1.25) | 1.21 (1.24) | 1.21 (1.26) | 9.35 (10.09) | 8.92 (9.16) | 10.01 (10.25) | 110.36 (111.18) | 111.81 (112.91) |
| first hand-in of 200 further records; P keeps a level meanwhile | 4.20 (15.82) | 4.28 (15.21) | 4.26 (15.72) | 4.22 (15.81) | 4.20 (19.19) | 4.17 (18.95) | 4.25 (18.95) | 4.35 (23.85) | 4.39 (23.73) |
| the first Find behind them, no level | | | 3.36 | 3.50 | | 17.69 | 17.37 | 165.81 | 170.09 |
| a Find that states the level behind them | | | 2.19 `current` | 2.01 `current` | | | 11.98 `current` | | 114.37 `current` |
| 1,000 records handed in again as they stand | 1.87 (10.41) | 1.92 (10.08) | 1.93 (11.06) | 1.96 (10.63) | 1.97 (17.26) | 1.90 (16.75) | 1.97 (17.13) | 2.03 (19.95) | 2.04 (19.43) |
| store bytes that each of these writes leaves | 1,654 | 1,515 | 1,658 | 1,646 | 1,429 | 1,601 | 1,503 | no reading | no reading |
| 1,000 records handed in again under a new order | 12.07 (18.69) | 12.06 (18.79) | 12.09 (17.28) | 12.09 (18.28) | 12.24 (22.96) | 12.12 (19.98) | 12.27 (21.59) | 12.37 (23.18) | 11.91 (22.13) |
| store bytes that each of these writes leaves | 8,281 | 8,318 | 8,248 | 8,236 | 8,568 | 8,375 | 8,547 | 7,506 | 4,312 |
| one Find of the word that every record holds: 32 keys named, `complete`, `stale` | 24.24 | 23.60 | 23.60 | 24.69 | 191.78 | 204.34 | 190.04 | 1,984.26 | 1,956.06 |
| a Find that states the level at the run's end, behind 2,000 further writes | | | `current` | `current` | | | `current` | | `current` |

Every report in these runs is `complete`; with a level stated the word is `current` in 12 of 12 single Finds and in each of the 36 later ones. At 100,000 the store's files did not grow over the 1,000 equal writes as the driver reads their sizes, and grew by less under the new orders, since the log's size moves with its checkpoints; those four cells are no measure of what stays.

**D. What the table says.**

1. The same build against itself: the tip's two runs differ by 1.0 percent at the median of a first hand-in at 1,000 and at 10,000, the prototype's two by 1.3 percent. The prototype stands inside that: 3.91 and 3.96 against 4.01 and 3.97 at 1,000; 4.20 against 4.13 and 4.17 at 10,000; 4.29 against 4.31 at 100,000, one run each. The earlier form read 4.01 and 3.94, 4.18 and 4.22.
2. The level's own price. To a Find, one call to the daemon: 0.1 ms at 1,000 (1.35 and 1.36 against 1.20 to 1.30), and at the larger sizes nothing that stands out of the Finds' own spread (8.78 against 8.92 to 10.77 at 10,000, where the Finds that state a level read under the others in both forms and I have no cause for it; 112.15 against 106.57 to 111.81 at 100,000). To the first ask behind a daemon's start, one read of the reader's rows: 1.4 to 1.8 ms at 1,000, 15 ms at 10,000 and 193 ms at 100,000 above a later Find (the earlier form: 1.5 to 1.6, 16 and 204), so 1.4 to 2.0 microseconds a reference. To the host, its own digest: 0.11 ms for 1,000 records, 0.98 for 10,000, 9.4 to 9.7 for 100,000 where it works all of them anew.
3. The README's remedy, "the host hands each record in again": 1.9 to 2.0 ms and 1.4 to 1.7 KB that stay for each record where the host kept its orders; 11.9 to 12.4 ms and 8.2 to 8.6 KB where it did not. By multiplication, and so no measurement: 100,000 records are about 200 s and 150 MB at a start, or about 1,200 s and 840 MB.
4. Reading every reference, which a listing would be: the product's own pages for one Find of a word that every record holds take 24 ms at 1,200 references, 188 to 204 ms at 10,200 and 1,956 to 1,984 ms at 100,200, so 19 to 20 microseconds a reference. h472 measured a listing page of its own; I did not run its branch.
5. Beside the bet: a Find of one record's own word grows with the copy, 1.2 to 1.3 ms at 1,000, 9 to 11 at 10,000 and 107 to 112 at 100,000 (139 right behind the load), since the matching page tests every row; h79 and h100 found this for memory. A first hand-in leaves 6.7 KB at 100,000 references (668 and 670 MB), as h497 measured by the single call.

**E. The kept level under two writers** (`h529_the_kept_level_under_two_writers`, 24 s, `two-writers-991cb3e4c0.log`; two earlier runs with 2,005 and 2,032 asks read the same words): 3,000 operations of two programs at once (983 first hand-ins, 1,006 over an earlier one, 514 equal, 497 retirements), 2,028 Finds that ask the level meanwhile; behind them `current` from the level that the daemon kept and moved, `current` again behind a restart where it reads the rows, and `stale` for the control that states the level of no record.

**F. The rule's three tests**, which run with the suite: `cargo test --release --locked -p daemon --all-features --test workspace_lifecycle outside_h529` (2 passed, `rule-tests-991cb3e4c0.log`), the vector of `sha256sum` and the ten operations with a restart behind each; and `cargo test --locked -p daemon --all-features --test portable_build a_find_that_states` (1 passed), the word on real processes: `current` where level, behind a restart too, `stale` between a record's delete and its `retire`, `stale` with no level and with the level of no record.

**G. The gates, on the tree of `991cb3e4c0`** (`gates-991cb3e4c0.txt`), each exit 0: `cargo fmt --all -- --check`; the two `forbid` scripts; clippy over the workspace's targets and features with `-D warnings`; `cargo doc` under `-D warnings`; `workspace_lifecycle` in release, 253 passed; the daemon's `--lib kernel_routes` in release, 201 passed; the kernel crate in release, 1,524 passed and 9 ignored; the gateway crate, 49 passed; the contract crate, 290 passed; `portable_build host_references`, 6 passed, among them `a_host_hands_each_record_in_once_and_shows_what_its_own_fetch_gives` and `a_store_put_back_from_a_copy_is_level_once_the_host_hands_in_and_retires_again`, unchanged; `portable_gateway host_references`, 20 passed. And at the branch's head, in the suite's own profile: the whole target `portable_gateway`, 481 passed and 0 failed; the whole target `portable_build`, 78 passed, 0 failed and 3 ignored, which are my three runs; the format check and clippy once more, exit 0.

**H. Added 13:04 UTC, behind the ruling of 12:53 UTC: three runs more, for the record.**

- A second run of each arm at 100,000 (`costs-tip-100000-b.log`, `costs-proto-100000-c.log`, 12:40 to 12:59 UTC, no build beside them). First hand-in: T 4.22 (20.25), P 4.27 (20.28); so the tip's two runs are 4.31 and 4.22, 2.1 percent apart, and the prototype's 4.29 and 4.27, which stand between them. The first Find that states the level: 311.20 ms, 199 ms above the later ones (111.75, highest 112.55); Finds of one record's word without a level: T 103.31 to 112.13, P 108.31 to 112.04. The host works its level in 9.64 and 9.70 ms. A record handed in again as it stands: T 2.02 (20.92) and 1,708 bytes, P 2.04 (19.10) with no reading of the bytes; under a new order T 12.41 (22.56) and 8,481 bytes, P 11.56 (21.70) with no reading. One Find of the word that every record holds: T 1,967.09, P 1,933.04. Every report `complete`, and `current` in each Find that states the level.
- The lead's fact of 12:53 UTC on real processes (`cases-head-deleted.log`, the branch's head): behind `workspace delete-memory`, "a hand-in of rec-000001 again at its old order" answers `missing`, and "the same at a new order" answers `written`. So there one answer does tell a host that hands in again at its old orders, and my count of three cases for a host that hands in every record at each start holds for new orders alone, as the ruling says.
- A fourth test of the rule, `a_restore_of_the_store_leaves_no_level_of_the_rows_it_took` (`workspace_lifecycle`, 254 passed and 0 failed with it; `rule-tests-head.log`): behind `KernelStore::restore` under a daemon that runs, the level is that of the rows which the restore brought back, and a hand-in behind it moves that one. It takes "a restore under a running daemon" out of what was not run, for the daemon's handler in the test's process; on real processes it was not run.
