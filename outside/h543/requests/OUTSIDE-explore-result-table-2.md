OUTSIDE explore: result table, part 2 of 2: what an end in place costs beside a family built anew, how long the tip's index gives an ended row back, and what the two lines break

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h543 (explore, fields), for the source's statement O3.1. Host x86_64 by `uname -m`, 96 cores, NVMe with XFS. Default branch at `9f49dcd79fb4abc43db05839fc0f79d1f51fcec1`; branch `eid-outside/eid-1/outside-h543-fields`, head `21f2a62cfd`; release build for every time; SQLite 3.51.3. Every run's lines stand whole under `outside/h543/` on the branch and under `~/research/outside/h543/` on the seat's host. Model calls by scripts of this seat: 0 calls, 0 stops, 0 sent again.

**1. One end in its own transaction, 100 ends a run, five runs a cell** (`timing-run1.log`, 60 lines; `the_cost`, 14:29 to 14:43 UTC; medians by `agg.awk`, least to most in brackets). A family of `messages` rows of twelve made-up words each.

| rows | arm | build ms | one end us, median of the runs' medians | 90th us | cleanup us a row | log bytes an end | log bytes a cleaned row | checkpoint ms |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1,000 | tip | 71.5 (71.3 to 75.1) | 2,627 (2,602 to 2,639) | 2,887 | 83.5 | 63,365 | 13,225 | 9.81 |
| 1,000 | tip, cleanup of every class | 71.5 (71.0 to 71.7) | 2,620 (2,609 to 2,636) | 2,893 | 82.8 | 63,365 | 13,225 | 9.88 |
| 1,000 | secure_delete, cleanup of every class | 71.6 (71.5 to 72.6) | 2,612 (2,606 to 2,632) | 2,885 | 81.8 | 64,025 | 13,225 | 9.08 |
| 1,000 | secure_delete, FTS5 secure-delete, cleanup of every class | 71.5 (71.3 to 71.8) | 2,901 (2,892 to 2,908) | 3,095 | 81.7 | 76,302 | 13,184 | 8.60 |
| 10,000 | tip | 1,500.4 (1,496.4 to 1,506.8) | 2,648 (2,637 to 2,685) | 2,781 | 141.0 | 64,643 | 36,544 | 33.68 |
| 10,000 | tip, cleanup of every class | 1,502.7 (1,497.9 to 1,505.6) | 2,644 (2,639 to 2,667) | 2,765 | 139.0 | 64,643 | 36,544 | 33.68 |
| 10,000 | secure_delete, cleanup of every class | 1,500.4 (1,498.1 to 1,517.6) | 2,653 (2,639 to 2,663) | 2,790 | 140.0 | 64,643 | 36,544 | 33.24 |
| 10,000 | secure_delete, FTS5 secure-delete, cleanup of every class | 1,502.4 (1,497.1 to 1,510.7) | 3,085 (3,064 to 3,101) | 3,198 | 139.8 | 96,655 | 36,544 | 35.60 |
| 50,000 | tip | 37,756.1 (37,037.7 to 38,218.6) | 2,677 (2,653 to 2,686) | 2,838 | 157.0 | 65,549 | 40,746 | 44.65 |
| 50,000 | tip, cleanup of every class | 37,709.9 (37,443.9 to 37,775.1) | 2,665 (2,660 to 2,690) | 2,807 | 156.1 | 65,549 | 40,746 | 43.91 |
| 50,000 | secure_delete, cleanup of every class | 37,696.6 (37,422.1 to 37,978.6) | 2,670 (2,663 to 2,703) | 2,825 | 156.8 | 65,714 | 40,746 | 44.13 |
| 50,000 | secure_delete, FTS5 secure-delete, cleanup of every class | 37,700.1 (37,380.6 to 37,875.8) | 3,354 (3,323 to 3,376) | 3,517 | 163.9 | 103,041 | 40,746 | 58.82 |

**2. One end of a window of 100 ends that share one sync** (`window-run1.log`, five runs a cell; `window-run2-50k.log`, three runs a cell; `one_window`, 14:53 to 15:02 UTC; medians).

| rows | arm | window us an end | window log bytes an end | cleanup us a row |
| --- | --- | --- | --- | --- |
| 1,000 | tip | 159.1 (157.5 to 159.6) | 9,929 | 85.1 |
| 1,000 | tip, cleanup of every class | 159.3 (156.3 to 161.7) | 9,929 | 84.0 |
| 1,000 | secure_delete, cleanup of every class | 159.7 (158.8 to 161.3) | 10,259 | 85.5 |
| 1,000 | secure_delete, FTS5 secure-delete, cleanup of every class | 291.2 (289.1 to 292.0) | 10,259 | 86.4 |
| 10,000 | tip | 176.0 (173.3 to 177.8) | 23,772 | 137.5 |
| 10,000 | tip, cleanup of every class | 175.9 (174.0 to 179.0) | 23,772 | 136.2 |
| 10,000 | secure_delete, cleanup of every class | 176.9 (175.9 to 178.2) | 23,772 | 137.0 |
| 10,000 | secure_delete, FTS5 secure-delete, cleanup of every class | 339.6 (337.2 to 343.7) | 40,129 | 141.6 |
| 50,000 | tip | 206.3 (203.2 to 206.7) | 29,293 | 154.6 |
| 50,000 | tip, cleanup of every class | 207.5 (205.3 to 209.0) | 29,293 | 153.9 |
| 50,000 | secure_delete, cleanup of every class | 206.7 (206.7 to 210.1) | 29,293 | 154.0 |
| 50,000 | secure_delete, FTS5 secure-delete, cleanup of every class | 577.1 (568.5 to 580.4) | 67,897 | 171.9 |

**The same build against itself.** The arms `tip` and `tip, cleanup of every class` run the same code for `messages`. Their medians differ by 0.3, 0.2 and 0.4 percent in table 1 and by 0.1, 0.1 and 0.6 percent in table 2; for the time of an end, five runs of one arm span 1.8 percent at most in table 1 and 3.5 percent at most in table 2, and for the build 5.3 percent at most (1,000 rows). Every difference named below is larger than that, and `secure_delete` alone is not: its three medians of table 1 lie 0.6 percent below, 0.2 percent above and 0.3 percent below the tip's.

**What the two tables carry.** FTS5's option adds 274, 437 and 677 us to an end with its own sync (10, 17 and 25 percent) and 132, 164 and 371 us to one that shares its sync (83, 93 and 180 percent); it adds 20, 50 and 57 percent of log to the first and 3, 69 and 132 percent to the second. The cleanup costs the same in every arm to within 5 percent in table 1 and 11 percent in table 2 (50,000 rows, both parts). The truncating checkpoint behind 100 ends and the cleanup takes 8.6 to 9.9, 33 to 36 and 44 to 59 ms. A family built anew by the batch road takes 71.5 ms, 1.50 s and 37.7 s, which is 0.07, 0.15 and 0.75 ms a row: the road's cost a row grows with the family, and I did not look for the cause.

**3. How long the tip's index gives an ended row back** (`windows-run4.log`, `how_many`, 15:07 UTC; one new row a window, a look every five windows, one run).

```
| rows at the end | arm | the ended row is the family's | segment entries of the ended word behind the end | windows until the index no longer gives the row back whole | windows until it gives none of its words | windows until no entry of the ended word | entries at the last look | text in `payloads` at the last look |
| 300 | tip | oldest | 2 | 235 (to within 5) | 235 (to within 5) | 235 (to within 5) | 0 | 1 |
| 300 | tip | newest | 2 | 15 (to within 5) | 15 (to within 5) | 235 (to within 5) | 0 | 1 |
| 300 | secure_delete, FTS5 secure-delete, cleanup of every class | oldest | 0 | 0 | 0 | more than 0 | 0 | 1 |
| 5000 | tip | oldest | 2 | more than 3000 | more than 3000 | more than 3000 | 2 | 1 |
| 5000 | tip | newest | 2 | 5 (to within 5) | 5 (to within 5) | more than 3000 | 1 | 1 |
| 5000 | secure_delete, FTS5 secure-delete, cleanup of every class | oldest | 0 | 0 | 0 | more than 0 | 0 | 1 |
| 20000 | tip | oldest | 2 | more than 3000 | more than 3000 | more than 3000 | 2 | 1 |
| 20000 | tip | newest | 2 | 15 (to within 5) | 15 (to within 5) | more than 3000 | 1 | 1 |
| 20000 | secure_delete, FTS5 secure-delete, cleanup of every class | oldest | 0 | 0 | 0 | more than 0 | 0 | 1 |
```

In the last arm's lines "more than 0" in the seventh column means that the word had no entry from the tombstone on, so no window was run; the last column is 1 there too, since this measurement runs no cleanup.

**4. The tests that hold the claims** (`unit-run2.log`, `unit-run3.log`, `readback-run1.log`; all passed at the branch's head).

| test of `crates/retrieval/tests/h543_ends_in_the_file.rs` | what it holds |
| --- | --- |
| `the_reader_finds_a_term_that_a_search_for_its_bytes_in_the_segments_misses` | `quixomblatte` is 1 term of the index and its bytes stand 0 times in the segments |
| `the_index_alone_gives_an_ended_rows_words_back_in_order_until_its_terms_are_taken_out` | behind an end the index gives back "the vault phrase quixomblatte opens the zorvexquill mill after dusk" on the tip and with `secure_delete` alone (text 0 times in tables, file and log), and "" with FTS5's option |
| `the_file_alone_names_the_ended_row_and_gives_its_words_back` | the one row number with postings in the segments and no row in `lexical_docsize` is the ended row's |
| `an_ended_row_of_any_class_leaves_no_form_of_its_text_in_the_file_under_the_three_parts` | with the three parts and a truncated log: 0 in every column, for a claim and for a message, each found while the row lived |
| `the_standing_cleanup_takes_no_row_of_another_class` | `candidates` and `reclaim` take `messages` alone; the wider reach is asked for by name |
| `a_family_installed_by_this_build_takes_terms_out_at_delete` | `install_identity` sets FTS5's option |

And one test of the daemon, `h543_a_reclaimed_message_leaves_none_of_its_words_in_the_search_file` in `crates/daemon/tests/message_cleanup.rs`, through the real Kernel, projection, catch-up and hook: with the two lines taken out, FAIL with `left: ((2, 0), (4, 0))` (the text twice and the word four times in the main file behind the cleanup and a truncated log); with them, PASS with `((0, 0), (0, 0))`.

**5. What the two lines break** (`secure_delete` in `pin_connection`, FTS5's option in `install_identity`).

| run | result |
| --- | --- |
| `cargo nextest run --profile ci --locked -p retrieval` | "460 tests run: 460 passed, 6 skipped" |
| `cargo nextest run --profile ci --locked -p daemon --test message_cleanup --test search_seed --test search_lifecycle_owner --test search_replacement --test projection_lifecycle` | "350 tests run: 350 passed, 5 skipped" |
| `cargo clippy --locked -p retrieval --all-targets --all-features` | 0 warnings |
| `cargo fmt -p retrieval -- --check`, `cargo fmt -p daemon -- --check` | clean |
| `cargo nextest run --profile ci --locked -p daemon`, the crate's whole suite | started 15:10 UTC; its end stands in the result note |

**What a pass leaves unestablished.** One host, one build of one commit, the crate's road for tables 1 to 3: no daemon, no kernel export, no embedding, no staging, so the 37.7 s are a floor of the rebuild and not its time. Rows of twelve made-up words and vectors of eight values. No family over 50,000 rows. The device is an NVMe with XFS; a slower device moves every figure with a sync in it, in all arms alike. Nothing here ran on an installed build, where a standard installation has no search index.
## Added at 15:21 UTC

**3b. How long the tip's file keeps the bytes of a message that the cleanup took** (`bytes-run1.log`, `how_long_the_bytes`, 15:19 UTC; one new row a window, the log truncated and the main file searched every fifty windows; one run).

```
| rows at the end | arm | the ended row is the family's | main file hits behind the cleanup: text/lone word/vector | windows until the text stands 0 times | windows until the lone word stands 0 times | hits at the last look: text/lone word/vector |
| 300 | tip | oldest | 2/4/1 | more than 3000 | more than 3000 | 1/1/1 |
| 300 | tip | newest | 1/3/1 | 50 (to within 50) | 300 (to within 50) | 0/0/0 |
| 300 | secure_delete, cleanup of every class | oldest | 0/2/0 | 0 | 250 (to within 50) | 0/0/0 |
| 5000 | tip | oldest | 2/4/1 | more than 3000 | more than 3000 | 1/3/1 |
| 5000 | tip | newest | 2/4/1 | 250 (to within 50) | more than 3000 | 0/1/0 |
| 5000 | secure_delete, cleanup of every class | oldest | 0/2/0 | 0 | more than 3000 | 0/2/0 |
| 20000 | tip | oldest | 2/4/1 | more than 3000 | more than 3000 | 2/4/1 |
| 20000 | tip | newest | 2/4/1 | 250 (to within 50) | more than 3000 | 0/1/0 |
| 20000 | secure_delete, cleanup of every class | oldest | 0/2/0 | 0 | more than 3000 | 0/2/0 |
```

**4b. One more test that holds a claim** (`unit-run4.log`, passed): `fts5s_option_changes_no_match_and_no_rank`: one family of 2,000 rows under the tip's arm and under FTS5's option answers forty probe words with the same rows and the same ranks to the last bit, ahead of two hundred ends and behind them.

## Added at 15:50 UTC

**5b. The daemon crate's whole suite behind the two lines** (`cargo nextest run --profile ci --locked -p daemon`, 15:10:57 to 15:41:24 UTC; `outside/h543/daemon-full-summary.log`, the whole log under `~/research/outside/h543/daemon-full.log`): "8687 tests run: 8687 passed (35 slow), 110 skipped", exit 0. It takes the place of the last row of table 5.

**6. The third part, built** (head `9eb104749e`): a cleanup slice that took a row ends with one truncating checkpoint (`MessageCleanup::run_slice`), and the daemon test asks for none of its own. The three states of that test, `h543_a_reclaimed_message_leaves_none_of_its_words_in_the_search_file`, each a pair of hits (main file, log) of the text and of the word `zorvexquill`:

| the build | ahead of the cleanup | behind it | the test |
| --- | --- | --- | --- |
| the default branch's two files (at `2b4b2da645` with the two lines taken out; the test truncated the log itself) | (0, 3), (0, 6) | (2, 0), (4, 0) | FAIL |
| the two lines, the test truncating the log itself (`2b4b2da645`) | (0, 2), (0, 3) | (0, 0), (0, 0) | PASS |
| the two lines and no checkpoint by the slice or the test (`9eb104749e` with the slice's checkpoint taken out) | (0, 2), (0, 3) | (0, 2), (0, 3) | FAIL |
| all three parts (`9eb104749e`) | (0, 2), (0, 3) | (0, 0), (0, 0) | PASS |

So the two lines zero what the cleanup frees, and the bytes still stand in the log's older frames until a checkpoint truncates it (the third line of the table), which is what the harness's walk showed between its states `cleaned (1 taken)` and `cleaned, log truncated`.

Behind all three parts: `cargo nextest run --profile ci --locked -p daemon --test message_cleanup --test search_seed --test search_lifecycle_owner --test search_replacement --test projection_lifecycle --test workspace_lifecycle`: "609 tests run: 609 passed (22 slow), 5 skipped" (`outside/h543/suite-daemon-3.log`). The daemon's whole suite was not run again behind the third part.
