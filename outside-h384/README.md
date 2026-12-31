# Outside seat h384 (explore, fields): the audience of a memory as a label that an edge must carry

This directory stands on the seat's own branch alone, for no pull request. It holds the records behind the requests
`OUTSIDE-explore-*` of the seat h384 of 30 and 31 December 2026 (the source's statement O2.5). The programs are tests
of the daemon crate on this branch; the prototypes stand behind environment variables, and without them the build
answers as the default branch (`33bded449b`) does. Host: x86_64 Linux, 96 cores; debug builds of the test programs;
the daemon's handler in process on the repository's own rigs, no real build, no plugin and no model.

## The programs

| Program | What it is | How it is run |
| --- | --- | --- |
| `crates/daemon/tests/principal_records/outside_h384.rs`, `outside_h384_the_audience_along_the_edges_of_a_commit` | the census: every kind of edge that a `kernel.commit` lays between a row that alice alone reads and a row of the project, and what bob and a route with no name are answered before and after; one printed line a cell, `H384\|edge\|who\|what was sent\|answer`; it asserts nothing of the open cells | `cargo test --locked -p daemon --test principal_records outside_h384_the_audience -- --nocapture` |
| the same file, `outside_h384_the_time_of_a_citing_commit` | a measurement: the wall time of 400 citing commits from a named route; ignored unless asked for | `cargo test --locked -p daemon --test principal_records outside_h384_the_time -- --ignored --nocapture` |
| `crates/daemon/src/named_files_tests.rs`, `outside_h384_a_file_named_under_one_name_and_the_block_under_another` | a file that alice's typed message named, the record's scope, and the memory block of a later session under bob's name, no name and alice's; lines `H384N\|` | `cargo test --locked -p daemon --lib outside_h384 -- --nocapture` |

## The prototypes

| Variable | Where | What it does |
| --- | --- | --- |
| `EIDNARA_H384_FLOOR=cite` | `citing_filter` in `crates/daemon/src/kernel_routes/commit.rs` | a row of the project that a route with a person writes cites evidence and names an anchor only where a route with no name could: the audience floor, beside the kernel's sensitivity floor |
| `EIDNARA_H384_FLOOR=all` | the same | the same, and an observation's dependencies are held to it too |
| `EIDNARA_H384_FLOOR=born` | the same, with `hide_evidence_born_to_another` there and `evidence_commit_key` in `crates/kernel/src/envelope.rs` | `cite`, and evidence that no live row cites is first cited by the reader whose route ingested it, read from the key of its commit |
| `EIDNARA_H384_NAMED=1` | `recording_project` and `record_as` in `crates/daemon/src/named_files.rs` | the record of a named file is kept under the project as the route reads it, so on a route that names a person it is that person's own (her scope, her name as author and as whom it applies to) |

## The records

| File | What it is |
| --- | --- |
| `table.md` | the census at `977545a06a`, one line a cell, the default branch beside the three values of the floor (145 cells) |
| `table-short.md` | the same with the rows of bob and of the route with no name joined where they agree (91 lines); the form of the requests `OUTSIDE-explore-result-table-1` and `-2` |
| `table-tip.txt`, `table-cite.txt`, `table-all.txt`, `table-born.txt` | the printed lines of the four runs, whole |
| `table-124-tip.txt`, `table-124-cite.txt`, `table-124-all.txt` | the printed lines of the census one commit earlier (124 cells), which the first finding counts |
| `table.awk`, `table2.awk` | make `table.md` from the four and `table-short.md` from `table.md` |
| `timing-df88c3fede.log`, `timing-977545a06a.log` | five rounds of runs a value (unset, unset again, and each value of the floor), 400 commits a run, at the two commits |
| `tests-summary.txt` | the last lines of each run under nextest: eight test programs of the daemon five ways, the daemon's unit tests and the kernel's tests at `977545a06a`, and every test of the daemon with both prototypes on at `78e4c24d64` |
| `named-tip.log`, `named-own.log` | the named-files test at `78e4c24d64`, as the default branch records and with `EIDNARA_H384_NAMED` |
| `run-final.sh`, `run-census4.sh`, `run-named2.sh`, `run-full2.sh` | the order in which the runs were made; they name the seat's scratch directory by its whole path |

One run of the eight test programs is left out of the records: it was made while a source file was being edited,
and two tests that build a fixture inside themselves failed on the half-edited tree. The run was made again whole.
The whole logs of the nextest runs stand under `~/research/outside/` on the seat's host.

The commits of the branch: `df88c3fede` (the census and the floor's values `cite` and `all`), `7748a3d5da` (the
named-files test and prototype in their first form), `977545a06a` (the floor's value `born`, and the census at 145
cells), `78e4c24d64` (the named-files test with its bindings built as a route's are, and the prototype moved to where
the record is handed its project), and this directory.
