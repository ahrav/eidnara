OUTSIDE explore: three small parts end a row in the search file in place, as a database does (`secure_delete`, FTS5's `secure-delete`, a cleanup of every class): 0 hits in every form where the tip leaves the text, the digest, the vector and the terms; two of them are one line each, pass the suites and cost 0.13 to 0.17 ms an end

## What I need

Nothing. This is an outside seat's finding for the lead: an explore idea with its measured comparison.

## What I have

Seat h543 (explore, fields), for the source's statement O3.1 ("an end reaches what was derived"). Host x86_64 by `uname -m`, 96 cores, NVMe with XFS. Default branch at `9f49dcd79fb4abc43db05839fc0f79d1f51fcec1`; branch `eid-outside/eid-1/outside-h543-fields`, head `2b4b2da645` when this was written. Release build for every time; SQLite 3.51.3 (bundled by `libsqlite3-sys` 0.37.0). What the tip leaves stands in `OUTSIDE-explore-an-ended-row-stands-in-the-search-file-in-four-forms.md`.

**The idea, from how a database ends a row.** The product's one remedy for what the search file keeps of an ended row is to build the whole index again, for every project on the data root (README, the erase's cause `search_projection`). A database engine ends the row where it lies:

1. SQLite zeroes every page and cell that it frees under `PRAGMA secure_delete`. This tree sets it on its two canonical stores (`crates/kernel/src/open.rs`, line 1854; `crates/memory-store/src/lib.rs`, line 512) and not on the search file (`SearchProjection::pin_connection` pins `cache_size`, `temp_store` and `mmap_size`).
2. FTS5 has a persistent option for the index itself. Without it a delete leaves the old entries in their segments and writes the row's terms again as delete keys; with it, in the words of the bundled source, the delete "edits the segments within the database … to remove the entries for term zTerm, rowid iRowid", and "if all instances of a token are removed from an fts5 database in secure-delete mode, no trace of the token itself remains in the database" (`sqlite3.c` of 3.51.3, at `fts5FlushSecureDelete` and `fts5SecureDeleteIdxEntry`).
3. The crate already reclaims ended rows in place, with their vectors and their unshared payloads, for one class of six (`message_cleanup`, `o.class='messages'`).

**What I built** (three commits on the branch). Opt-in pieces in `crates/retrieval`: `message_cleanup::Reach` with `candidates_reaching` and `reclaim_reaching` (`candidates` and `reclaim` keep the `messages` class), and `lexical::index::take_terms_out_at_delete`. Then two of the parts as the build's own behaviour, one line each (`2b4b2da645`): `pin_connection` sets `secure_delete`, and `install_identity` sets FTS5's option. The cleanup's reach I left as it is, for the reason under "What I would change".

**What I saw: what stands.** Same walk and same columns as in the other finding (`outside/h543/table-run2.log`): MATCH rows | rows of occurrence/payload/vector/tombstone | segment entries that decode to the ended word + the lone word | the same as whole bytes in the segments | main file hits of text/ended word/lone word/SHA-256 hex/raw/vector | log hits | free pages.

```
| canonical_claims | tip | cleaned, log truncated | 0 | 1/1/1/1 | 2+2 | 1+2 | 2/3/4/4/0/1 | 0/0/0/0/0/0 | 1 of 237 |
| canonical_claims | tip, cleanup of every class | cleaned, log truncated | 0 | 0/0/0/0 | 2+2 | 1+2 | 1/2/3/3/0/1 | 0/0/0/0/0/0 | 1 of 237 |
| canonical_claims | secure_delete, cleanup of every class | cleaned, log truncated | 0 | 0/0/0/0 | 2+2 | 1+2 | 0/1/2/0/0/0 | 0/0/0/0/0/0 | 1 of 237 |
| canonical_claims | secure_delete, FTS5 secure-delete, cleanup of every class | ended (purged) | 0 | 1/1/1/1 | 0+0 | 0+0 | 2/2/3/4/0/1 | 0/0/0/0/0/0 | 1 of 237 |
| canonical_claims | secure_delete, FTS5 secure-delete, cleanup of every class | cleaned (1 taken) | 0 | 0/0/0/0 | 0+0 | 0+0 | 2/2/3/4/0/1 | 0/0/0/0/0/0 | 1 of 237 |
| canonical_claims | secure_delete, FTS5 secure-delete, cleanup of every class | cleaned, log truncated | 0 | 0/0/0/0 | 0+0 | 0+0 | 0/0/0/0/0/0 | 0/0/0/0/0/0 | 1 of 237 |
| messages | tip | cleaned, log truncated | 0 | 0/0/0/0 | 2+2 | 2+2 | 1/3/3/3/0/1 | 0/0/0/0/0/0 | 0 of 222 |
| messages | secure_delete, cleanup of every class | cleaned, log truncated | 0 | 0/0/0/0 | 2+2 | 2+2 | 0/2/2/0/0/0 | 0/0/0/0/0/0 | 0 of 222 |
| messages | secure_delete, FTS5 secure-delete, cleanup of every class | cleaned, log truncated | 0 | 0/0/0/0 | 0+0 | 0+0 | 0/0/0/0/0/0 | 0/0/0/0/0/0 | 0 of 222 |
```

Part by part: the wider cleanup alone takes a memory's rows and leaves their bytes (text 1, digest 3, vector 1). `secure_delete` takes the text, the digest and the vector (0/0/0) and leaves the two words 1 and 2 times, all of them inside the index's segments (2+2 entries). FTS5's option takes the terms at the tombstone itself (`0+0` on the line `ended`, ahead of any cleanup). The third line from the end shows a fourth, smaller part: behind the cleanup the zeroes are in the log, and the main file holds the bytes (2/2/3/4/0/1) until a checkpoint moves the log into it; `SearchProjection::checkpoint_truncate` is there already, and the erase does the same for the Kernel's store.

**The same through the daemon.** One test on the branch, `h543_a_reclaimed_message_leaves_none_of_its_words_in_the_search_file` in `crates/daemon/tests/message_cleanup.rs`, goes through the real Kernel, `SearchProjection::open`, the catch-up and the hook's own slice (`MessageCleanup::run_slice`), truncates the log and counts the ended message's text and one of its words in the search file and its log. With the two lines taken out again, which is the default branch's code (`outside/h543/daemon-h543-tip.log`):

```
h543: hits (main file, log) of the text and of the word: ahead of the cleanup ((0, 3), (0, 6)), behind it and a truncated log ((2, 0), (4, 0))
  left: ((2, 0), (4, 0))
 right: ((0, 0), (0, 0))
        FAIL [   0.207s] (1/1) daemon::message_cleanup h543_a_reclaimed_message_leaves_none_of_its_words_in_the_search_file
```

and with them (`outside/h543/daemon-h543-wired.log`):

```
h543: hits (main file, log) of the text and of the word: ahead of the cleanup ((0, 2), (0, 3)), behind it and a truncated log ((0, 0), (0, 0))
        PASS [   0.197s] (1/1) daemon::message_cleanup h543_a_reclaimed_message_leaves_none_of_its_words_in_the_search_file
```

**What the two lines break: nothing that the suites hold.** `cargo nextest run --profile ci --locked -p retrieval`: "460 tests run: 460 passed, 6 skipped" (456 standing tests with FTS5's option set at every install, the four of the harness). `cargo nextest run --profile ci --locked -p daemon --test message_cleanup --test search_seed --test search_lifecycle_owner --test search_replacement --test projection_lifecycle`: "350 tests run: 350 passed, 5 skipped" (`outside/h543/suite-daemon.log`). `cargo fmt --check` is clean for both crates.

**What it costs** (`outside/h543/timing-run1.log`, `timing-run1-medians.md`, `window-run1.log`; medians of five runs, each run 100 ends in a family of `messages` rows; least to most in brackets).

| | 1,000 rows | 10,000 rows | 50,000 rows |
| --- | --- | --- | --- |
| one end in its own transaction, tip | 2,627 us (2,602 to 2,639) | 2,648 us (2,637 to 2,685) | 2,677 us (2,653 to 2,686) |
| the same with `secure_delete` | 2,612 us | 2,653 us | 2,670 us |
| the same with both | 2,901 us (2,892 to 2,908) | 3,085 us (3,064 to 3,101) | 3,354 us (3,323 to 3,376) |
| log bytes an end: tip, `secure_delete`, both | 63,365 / 64,025 / 76,302 | 64,643 / 64,643 / 96,655 | 65,549 / 65,714 / 103,041 |
| one end of a window of 100 (one sync): tip, `secure_delete`, both | 159.1 / 159.7 / 291.2 us | 176.0 / 176.9 / 339.6 us | run under way |
| log bytes an end in that window: tip, both | 9,929 / 10,259 | 23,813 / 40,129 | |
| the cleanup, a row: tip, `secure_delete`, both | 83.5 / 81.8 / 81.7 us | 141.0 / 140.0 / 139.8 us | 157.0 / 156.8 / 163.9 us |
| the truncating checkpoint behind 100 ends: tip, both | 9.8 / 8.6 ms | 33.7 / 35.6 ms | 44.7 / 58.8 ms |
| the family built anew by the batch road | 71.5 ms | 1,500 ms | 37,700 ms (37,038 to 38,219) |

So `secure_delete` costs nothing that these runs can tell from the same build's spread, in time or in log. FTS5's option costs 0.13 to 0.17 ms an end where the sync is shared (83 and 93 percent of the tombstone's own time), 0.27 to 0.68 ms where each end has its own sync (10 to 25 percent), and 4 to 68 percent more log, growing with the family. The cleanup costs the same in every arm to within 4 percent. Against that stands the remedy of today: 37.7 s to build 50,000 rows anew by the crate's road alone, which is 11,000 ends, and the daemon's rebuild adds the export from the Kernel, an embedding for every row and the staging to it. The same build's spread: the arms `tip` and `tip, cleanup of every class` run the same code for `messages`, and their medians differ by 0.5 percent at most (2,627 and 2,620; 2,648 and 2,644; 2,677 and 2,665; 159.1 and 159.3; 176.0 and 175.9); five runs of one arm span 1.8 percent at most.

**What I would change, small first.**

1. One line: `secure_delete` in `pin_connection`. It makes true for the pages what `docs/search-projection.md` leaves to the next rebuild ("the pages that a reclaimed row leaves in the family's files"), at no measured cost, and it is what the tree's other two stores do.
2. One line: FTS5's option at `install_identity`. A family is built anew at every start, so every family has it from its first row; an older FTS5 than 3.42 cannot read a table that deleted under it, and no search family is carried to another build.
3. A truncating checkpoint at the end of a cleanup slice that took rows, so that the zeroes reach the file and the log's old frames go.
4. A ruling, not a line: whether the cleanup takes an ended row of the other five classes. It is held to `messages` by a standing test of the daemon ("a finished job row, a held job row, a tombstone above the prefix, and another class all stay"), an exact lookup reads an ended claim's tombstone (`Disqualification::Tombstoned` in `crates/retrieval/src/exact/resolve.rs`; behind a reclaim it would find no row), and the coverage observation already names the other side of the choice: "Tombstones are never reclaimed for most classes, so a long-lived projection can exceed this bound with few live rows" (`TombstonedOverBound`, `crates/retrieval/src/coverage.rs`). The wider reach is on the branch by name, and no caller asks for it.
5. Behind 1 to 4, and not built: the erase could count a family as clean once its checkpoint has passed the erase's commit and its log is truncated, where it waits for a rebuild today (`built_from` in `crates/daemon/src/search_replacement/selection/residue.rs`, which `left_outside` of `kernel_routes/erase.rs` asks). The generation's seed, a second file with the build's bytes whose digest a pin must match, stays as it was built; it would have to be staged again from the cleaned family, which is a copy of a file, or the erase goes on waiting for it.

**Limits.** One host and one build. The times are of this crate's road on an NVMe with XFS: an end in its own transaction is one sync, and the 2.6 ms are the device's. The family's rows are made-up sentences of twelve words; the vectors are eight made-up values, so a vector's own cost at 768 values is not in these lines. Part 3 and the ruling of point 4 are shown through the crate alone; parts 1 and 2 through one daemon test and the five test binaries named above, and the rest of the daemon's suite was not run. The window of 100 ends at 50,000 rows was still running when this was filed; its lines go into the result table. No run of mine touched an installed build: a standard installation has no search index.

## Added at 15:10 UTC: the window of 100 ends at 50,000 rows, one median set right, and why the second part is needed beside the first

What stands above is as it was filed at 14:56 UTC. Three things change in it.

**The run that was under way** (`outside/h543/window-run2-50k.log`, three runs; an end in a window of 100 ends that share one sync, at 50,000 rows; the twelve lines stand on the branch and their medians in `OUTSIDE-explore-result-table-2.md`). Medians of three: 206.3 us an end for the tip, 206.7 us with `secure_delete`, 577.1 us with both; log bytes an end 29,293 against 67,897; the cleanup 154.6 us a row against 171.9.

**So the cost of FTS5's option grows with the family, and the title and one sentence say too little.** Where the sync is shared it adds 0.13 ms an end at 1,000 rows, 0.16 ms at 10,000 and 0.37 ms at 50,000, which is 83, 93 and 180 percent of the tombstone's own time, and 3, 69 and 132 percent more log. The title's "0.13 to 0.17 ms an end" and the sentence "FTS5's option costs 0.13 to 0.17 ms an end where the sync is shared (83 and 93 percent of the tombstone's own time) … and 4 to 68 percent more log" held for the two smaller sizes alone. Where each end has its own sync the figures stand as filed (0.27, 0.44 and 0.68 ms; 10, 17 and 25 percent). No run of mine is larger than 50,000 rows, and I draw no line beyond it. `secure_delete` stays without a cost that these runs can tell at all three sizes.

**One median set right.** In the table's row "log bytes an end in that window: tip, both", the tip's figure at 10,000 rows is 23,772, not 23,813 (the five runs gave 23,813, 23,772, 23,813, 23,649 and 23,566).

**Why the second part is needed beside the first** (`outside/h543/readback-run1.log`; the test `the_index_alone_gives_an_ended_rows_words_back_in_order_until_its_terms_are_taken_out`, passed). With `secure_delete` and the wider cleanup, and FTS5's option off, the ended row's text stands 0 times in `payloads`, in the main file and in the log, and the index alone still gives the sentence back whole and in order:

```
secure_delete, cleanup of every class: read back from the index behind the end: "the vault phrase quixomblatte opens the zorvexquill mill after dusk"
secure_delete, FTS5 secure-delete, cleanup of every class: read back from the index behind the end: ""
```

So zeroing what SQLite frees is not enough by itself for a file that holds an FTS5 index: the engine keeps a deleted row's postings, with every word's position, until a merge reaches them, which for a row in the index's oldest segment was more than 3,000 further windows in families of 5,000 and 20,000 rows (the addition to the other finding has the table).

One place set right at 15:29 UTC, in point 5 of "What I would change": `built_from` stands in `crates/daemon/src/search_replacement/selection/residue.rs` and is asked by `left_outside` of `kernel_routes/erase.rs`; as filed, the point named the second file for it. By its own comment it asks "the three places one stands in: the families and the staged seeds, whose own certificate names the snapshot, and the replacement in work", so the seed is already one of the places that the erase waits for.

Added at 15:50 UTC: point 3 of "What I would change" is built on the branch (`9eb104749e`: a slice that took a row truncates the log), the daemon's whole suite passed behind the two lines ("8687 tests run: 8687 passed (35 slow), 110 skipped"), and behind all three parts six of its test binaries pass 609 of 609. The lines stand in `OUTSIDE-explore-result-table-2.md`, sections 5b and 6.

Added at 16:03 UTC, to point 4: a trial with the daemon's hook asking for every class fails 4 of 609 tests of six of the daemon's test binaries, all four the cleanup's own count of rows taken or kept, and none of the seed, the lifecycle owner, the replacement, the lifecycle record or the workspace's lifecycle (`OUTSIDE-explore-result-table-3.md`, section 9). And a search pays nothing for FTS5's option: it costs a third less where a tenth of the family ended and the same where a fiftieth did (the same file, section 7).
