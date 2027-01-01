OUTSIDE explore: behind an end, the search family in use keeps the row's text, the SHA-256 of it, its vector and its index terms until the family is built anew; a memory's row is never taken out, and one of the terms is stored so that a search for the word's bytes cannot see it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h543 (explore, fields), for the source's statement O3.1, on "an end reaches what was derived" and "an index rebuilds from authorized sources". Host x86_64 by `uname -m`, 96 cores, NVMe with XFS. Default branch at `9f49dcd79fb4abc43db05839fc0f79d1f51fcec1`. The harness stands on `eid-outside/eid-1/outside-h543-fields` at `408a37a6fb`: `crates/retrieval/tests/h543_ends_in_the_file.rs`. The arm named `tip` calls only what the default branch's crate holds (`apply_batch`, and `candidates` and `reclaim` of `message_cleanup`). Release build; SQLite 3.51.3, the one that `libsqlite3-sys` 0.37.0 bundles. Model calls by scripts of this seat: 0.

**What I did.** A family's file is built by the crate's own batch road (`retrieval::batch::apply_batch` over a file opened by `storage::open_sqlite` with `retrieval::BASELINE`, the page cache pinned as the daemon's `pin_connection` pins it): 300 filler rows, one live row that holds the made-up word `quixomblatta`, and one row that holds `quixomblatte` and `zorvexquill` ("the vault phrase quixomblatte opens the zorvexquill mill after dusk"), each with a vector of eight values stored as the crate's dense fixture stores one. The row is then ended as one window of the catch-up ends it (a batch with one invalidation), the cleanup is run as the daemon's hook runs it, the log is truncated, and 1,000 more rows are applied in 20 windows. Behind each step the harness looks at the file four ways: by SQL; by the bytes of the main file and of its `-wal`; by the terms of the FTS5 index, which it decodes from the segment leaves in `lexical_data` with their prefix compression (60 lines, `leaf_terms`); and by the same words as whole bytes inside those leaves, which is all that a search for a value's bytes can see of the index.

```
cargo test --release --locked -p retrieval --test h543_ends_in_the_file -- --ignored --nocapture the_table
cargo test --release --locked -p retrieval --test h543_ends_in_the_file -- --ignored --nocapture how_many
cargo test --release --locked -p retrieval --test h543_ends_in_the_file
```

**What I saw, word for word** (`outside/h543/table-run2.log` on the branch; 63 lines under its header, of which these are the tip's). The columns: rows that `lexical MATCH` answers for the ended word | rows of `occurrences`/`payloads` (by its bytes)/`occurrence_vectors`/`occurrence_tombstones` | segment entries that decode to the ended word + to the lone word | the same two words as whole bytes in the segments | hits in the main file of the text/the ended word/the lone word/the text's SHA-256 in hex/the same raw/the vector's 32 bytes | the same in the log | free pages.

```
| canonical_claims | tip | live, log truncated | 1 | 1/1/1/0 | 1+1 | 0+1 | 2/2/3/4/0/1 | 0/0/0/0/0/0 | 1 of 237 |
| canonical_claims | tip | ended (purged) | 0 | 1/1/1/1 | 2+2 | 1+2 | 2/2/3/4/0/1 | 1/2/3/0/0/0 | 1 of 237 |
| canonical_claims | tip | cleaned (0 taken) | 0 | 1/1/1/1 | 2+2 | 1+2 | 2/2/3/4/0/1 | 1/2/3/0/0/0 | 1 of 237 |
| canonical_claims | tip | cleaned, log truncated | 0 | 1/1/1/1 | 2+2 | 1+2 | 2/3/4/4/0/1 | 0/0/0/0/0/0 | 1 of 237 |
| canonical_claims | tip | 1,000 rows later, log truncated | 0 | 1/1/1/1 | 0+0 | 0+0 | 1/1/1/4/0/1 | 0/0/0/0/0/0 | 0 of 837 |
| canonical_claims | tip | a family built anew from the live rows | 0 | 0/0/0/0 | 0+0 | 0+0 | 0/0/0/0/0/0 | 0/0/0/0/0/0 | 0 of 235 |
| messages | tip | live, log truncated | 1 | 1/1/1/0 | 1+1 | 1+1 | 2/3/3/4/0/1 | 0/0/0/0/0/0 | 0 of 222 |
| messages | tip | ended (evidence_invalidated) | 0 | 1/1/1/1 | 2+2 | 2+2 | 2/3/3/4/0/1 | 1/3/3/0/0/0 | 0 of 222 |
| messages | tip | cleaned (1 taken) | 0 | 0/0/0/0 | 2+2 | 2+2 | 2/3/3/4/0/1 | 1/3/3/3/0/1 | 0 of 222 |
| messages | tip | cleaned, log truncated | 0 | 0/0/0/0 | 2+2 | 2+2 | 1/3/3/3/0/1 | 0/0/0/0/0/0 | 0 of 222 |
| messages | tip | 1,000 rows later, log truncated | 0 | 0/0/0/0 | 0+0 | 0+0 | 0/0/0/0/0/0 | 0/0/0/0/0/0 | 0 of 778 |
| messages | tip | a family built anew from the live rows | 0 | 0/0/0/0 | 0+0 | 0+0 | 0/0/0/0/0/0 | 0/0/0/0/0/0 | 0 of 222 |
```

The walk of a claim ended as `retired` gave the same five lines as `purged`, digit for digit. And how long the index goes on holding the terms where it is written on, one new row a window (`outside/h543/windows-run1.log`):

```
| rows at the end | arm | segment entries of the ended word behind the end | windows until none | entries at the last look | text in `payloads` at the last look |
| 300 | tip | 2 | 235 (to within 5) | 0 | 1 |
| 5000 | tip | 2 | more than 3000 | 1 | 1 |
| 20000 | tip | 2 | more than 3000 | 1 | 1 |
```

**What the lines say, form by form.**

1. *The text, whole.* Behind the end of a memory's claim, `payloads` holds the text as before (1 row, and `SELECT bytes FROM payloads` gives it back), on every line of the tip but the family built anew. The cleanup takes 0 rows: it takes `messages` alone (`ELIGIBLE` in `crates/retrieval/src/message_cleanup.rs`: `o.class='messages'`), so of the six classes five (`canonical_claims`, `promoted_memory`, `git_commits`, `raw_tool_spans`, `repository_documents`) keep every ended row with its text for as long as the family stands. The text stood 1,000 rows later and 3,000 windows later.
2. *The SHA-256 of the text.* The payload's id is the lowercase hex of its bytes' SHA-256 (`crates/kernel/src/source_identity.rs`, line 232), so the file holds the digest 4 times while the row lives and 4 times behind the end: a holder of the file can test a guess of the text.
3. *The vector.* 1 row and 32 bytes before and behind the end (in the product 3,072 bytes, the 768 values of `gte-modernbert-base`). A vector is a digest that also answers for a near guess: with the model that the payload ships, a holder of the file embeds a guess and compares; the literature on inverting embeddings goes further (Song and Raghunathan, CCS 2020; Morris and others, EMNLP 2023). I ran no such test: the vector here is made up.
4. *The index's terms.* The tombstone deletes the lexical row, and `MATCH` answers 0. The segments then hold each word of the ended row twice, not once: FTS5 leaves the old entry where it is and writes the row's terms again as delete keys into a new segment (2+2 against 1+1). They leave when merges reach them: after about 235 further windows in a family of 300 rows, and not within 3,000 windows in one of 5,000 or of 20,000 rows.
5. *What a byte search sees of them.* While the row lives, the reader finds `quixomblatte` as a term and a search of the segments for its bytes finds 0 (`1+1` against `0+1`): FTS5 stores a term as the count of bytes it shares with the term before it and its own last bytes, and `quixomblatta` sorts just ahead. The harness holds this as a test (`the_reader_finds_a_term_that_a_search_for_its_bytes_in_the_segments_misses`, passed). The campaign's scan (#2021, KTD8) names "index terms, vectors" as what it cannot see; this is one such term, made, and the 60 lines that see it.
6. *A captured message.* The cleanup takes the row, its vector and its payload (`0/0/0/0`), and the bytes stay: behind the truncated log the main file holds the text once, each word 3 times, the digest 3 times and the vector once, in cells and pages that SQLite freed and did not zero. They were gone 1,000 rows later, overwritten by the rows that came; nothing overwrites them in a family at rest.
7. *The exact-lookup keys* hold no text: the one row of an ended claim is `family=id namespace=canonical_object key=obj-ended`, the row's own identity (`outside/h543/keys-run1.log`).

**For the statement O3.1.** For it: a family built anew from the live rows holds none of these forms (0 in every column, the terms and the vector among them, read by a reader that sees both), which is the last clause as this crate's road makes it. Against it, between an end and the next build: the end of a memory, a correction's or a retirement's or an erase's, reaches what `MATCH` and the ranking serve at once and reaches none of the four stored forms; the end of a captured message reaches the rows and not the bytes. How long that lasts: until the daemon starts again, the family's source hold runs out (`MAX_SOURCE_HOLD_LIFETIME_MS`, 30 days at most), or an operator runs `eidnara-host search rebuild`.

**What the documents say.** None of these lines contradicts a sentence. The erase's `done` is defined by it: "no search file stands that may have been built before the erase" (README, "Erasing one memory"), which is why an erase on a root with the search index answers `pending` with `search_projection` until every project's search files are built again. `docs/search-projection.md` says of the cleanup: "The seed and the pages that a reclaimed row leaves in the family's files are cleared by the next rebuild", and the module says "Deleting a row is not secure erasure of its bytes". Two sentences are narrower than what stands: `crates/retrieval/src/lexical/index.rs` and `baseline.sql` say that a tombstone "deletes its lexical row", which holds for the row and not for its terms; and no document says that a retired or corrected memory's text, digest and vector stay in the search file, where the Kernel's own keeping of them is said (`docs/portable-contract.md`, "Read-only": "kept in the store, behind a correction and a retirement of its record too").

**What I would change.** Nothing on the tip by this finding alone; the prototype and its cost are in `OUTSIDE-explore-three-small-parts-end-a-row-in-the-search-file.md`. One thing stands by itself: the reader (`leaf_terms`, `segment_leaves`, `in_segments`) belongs beside the scan of #2021 (T2, T5), since a scan that searches bytes reports an index term as absent where it is present.

**Limits.** One host, one build, the crate's road alone: no daemon, no kernel export, no lifecycle owner, and a standard installation has no search index at all (README: "A standard installation has neither"), so this stands where the admission records of the search index are installed. One made-up row a walk, three walks (two reasons for a claim, one for a message); the text of point 1 and the six classes of the cleanup are read from the code, and run for `canonical_claims` and `messages`. Each walk ran on a debug build (14:18 UTC, where the live look still had its log) and on a release build (14:43 UTC); from `cleaned, log truncated` on the two runs' lines are equal. The generation's seed, a second file with the build's bytes (`crates/daemon/src/search_seed.rs`), was not looked at: by the document's own sentence it keeps what the family kept at its build.

## Added at 15:22 UTC

Two later runs continue this finding in a request of their own, `OUTSIDE-explore-the-index-alone-gives-an-ended-row-back.md`: the index alone gives the ended row's words back in their order, and for how long by where the row lay; and how long a cleaned message's bytes stand. They take the place of one sentence of point 4 above ("They leave when merges reach them …") and of one of point 6 ("They were gone 1,000 rows later …"), each of which rested on a walk whose ended row was among the family's newest.
