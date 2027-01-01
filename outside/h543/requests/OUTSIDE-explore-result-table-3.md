OUTSIDE explore: result table, part 3, behind parts 1 and 2: what a search costs behind the ends, and the last runs at the branch's head

## What I need

Nothing. This is an outside seat's result table for the lead. Parts 1 and 2 were filed as "1 of 2" and "2 of 2" at 15:12 and 15:14 UTC; this part holds what was run behind them.

## What I have

Seat h543 (explore, fields), for the source's statement O3.1. Host x86_64 by `uname -m`, 96 cores, NVMe with XFS. Default branch at `9f49dcd79fb4abc43db05839fc0f79d1f51fcec1`; branch `eid-outside/eid-1/outside-h543-fields`, head `2d8dd4f073`; release build for every time; SQLite 3.51.3.

**7. What one search costs behind the ends** (`search-run1.log`, five runs a cell at 10,000 rows; `search-run2-50k.log`, three runs a cell at 50,000 rows; `a_search`, 15:50 to 15:58 UTC). A family of `messages` rows, 1,000 of them ended in ten windows of 100 and cleaned, the log truncated; then forty probe words, each asked fifty times as `SELECT rowid, rank FROM lexical WHERE lexical MATCH ?1 ORDER BY rank`. Medians of the runs' medians, least to most in brackets; the rows answered are equal in every arm of a run.

| rows | arm | one MATCH us | 90th us | file bytes behind the ends, median |
| --- | --- | --- | --- | --- |
| 10,000 | tip | 66 (64 to 67) | 147 | 23,556,096 |
| 10,000 | secure_delete, cleanup of every class | 66 (63 to 68) | 148 | 23,556,096 |
| 10,000 | secure_delete, FTS5 secure-delete, cleanup of every class | 45 (43 to 47) | 121 | 23,150,592 |
| 50,000 | tip | 88 (86 to 92) | 520 | 114,868,224 |
| 50,000 | secure_delete, cleanup of every class | 88 (85 to 91) | 519 | 114,868,224 |
| 50,000 | secure_delete, FTS5 secure-delete, cleanup of every class | 91 (90 to 92) | 523 | 114,520,064 |

Where a tenth of the family ended (10,000 rows), a search costs a third less with FTS5's option, 45 us against 66, and the file is 1.7 percent smaller: on the tip every later search reads past the delete keys that the ends wrote, until a merge takes them. Where a fiftieth ended (50,000 rows), the runs tell no difference: 91 us against 88, inside the 7 percent that three runs of one arm span. So the option's cost stands at the end alone (tables 1 and 2 of part 2), and a search pays nothing for it.

**8. The last runs, at the branch's head.**

| run | result |
| --- | --- |
| `cargo nextest run --profile ci --locked -p retrieval`, 15:59 UTC | "463 tests run: 463 passed, 9 skipped": the 456 standing tests with FTS5's option set at every install, and the seven of the harness |
| `cargo clippy --locked -p daemon --lib --test message_cleanup`, 15:58 UTC | 0 warnings |
| the table of part 1, a third time (`table-run3.log`, 15:59 UTC, behind the wiring of the two lines and the slice's checkpoint) | its 65 lines, 63 and the header's two, equal the second run's (14:43 UTC, ahead of the wiring), byte for byte |

The third row is the same build against itself for part 1, and it says one thing more: the harness's arm `tip` reads the same ahead of the wiring and behind it, so the lines of parts 1 and 2 that were run behind the wiring are the default branch's behaviour.

**One more test that holds a claim** (`unit-run3.log`): `the_file_alone_names_the_ended_row_and_gives_its_words_back`, which stands in part 2's table 4; and `fts5s_option_changes_no_match_and_no_rank`, in its addition.

**What a pass leaves unestablished.** As in part 2. For table 7 besides: one share of ended rows a size, so the share and the size are not told apart; forty probes of one made-up word each; no search through the crate's own `retrieve`, whose probes and bounds a daemon sets.

## Added at 16:03 UTC

**9. What fails where the daemon's hook asks for every class** (a trial, not on the branch: `MessageCleanup::run_slice` calling `candidates_reaching` and `reclaim_reaching` with `Reach::EveryClass`, behind the three parts; `outside/h543/suite-daemon-every-class.log`, 16:00 to 16:02 UTC). The same six test binaries as in part 2's section 6: "609 tests run: 605 passed, 4 failed, 5 skipped". The four are the cleanup's own, each where it counts the rows taken or kept:

| test of `crates/daemon/tests/message_cleanup.rs` | what it met |
| --- | --- |
| `cleanup_removes_exactly_the_eligible_rows_and_replays_resurrect_nothing` | line 579: `left: 4`, `right: 3` (the retired tool output is taken too: `reclaimed: Reclaimed { occurrences: 4, vectors: 0, payloads: 3, protected: 0 }`) |
| `a_short_final_page_exhausts_the_scan_without_a_further_read` | line 704: `left: 4`, `right: 3` |
| `bounds_and_the_original_budget_stop_admission_without_partial_pages` | line 878: `left: 2`, `right: 3` |
| `a_lost_write_reply_is_reconciled_from_the_rows_not_reported_as_unchanged` | line 944: "the store applied the page before its reply was lost", the two sets of rows differ |

No test of the seed, the lifecycle owner, the replacement, the lifecycle record or the workspace's lifecycle failed. So in these six binaries the reach of the cleanup is held to `messages` by the cleanup's own ledger alone. What the trial does not show: the daemon's whole suite was not run with it, and the exact lookup's `tombstoned` observation of an ended claim (`crates/retrieval/src/exact/resolve.rs`) is held by the retrieval crate's tests, which do not run a cleanup. The trial's change was taken out again; the branch's hook takes `messages` alone.

## Added at 16:37 UTC

**10. The daemon crate's whole suite behind all three parts** (`cargo nextest run --profile ci --locked -p daemon`, 16:03:22 to 16:34:48 UTC, at `8f561f82ee`, whose code is that of `9eb104749e`; `outside/h543/daemon-full3-summary.log`): "8687 tests run: 8687 passed (32 slow), 110 skipped", exit 0. It takes the place of the last sentence of part 2's section 6, which said that the whole suite was not run again behind the third part.
