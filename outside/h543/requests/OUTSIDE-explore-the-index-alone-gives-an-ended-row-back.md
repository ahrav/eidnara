OUTSIDE explore: the index alone gives an ended row back whole and in its order, also where every byte of its text is gone from the file, and for more than 3,000 further windows where the row is old; a cleaned message's bytes stand as long

## What I need

Nothing. This is an outside seat's finding for the lead. It continues `OUTSIDE-explore-an-ended-row-stands-in-the-search-file-in-four-forms.md` (filed 14:49 UTC) with two later runs, and it takes the place of one sentence of that finding's point 4 and one of its point 6.

## What I have

Seat h543 (explore, fields), for the source's statement O3.1. Host x86_64 by `uname -m`, NVMe with XFS; default branch at `9f49dcd79fb4abc43db05839fc0f79d1f51fcec1`; branch `eid-outside/eid-1/outside-h543-fields`, head `f303ec1b1c`; release build; SQLite 3.51.3. The harness is `crates/retrieval/tests/h543_ends_in_the_file.rs`; the arm `tip` is the default branch's crate as it is.

**1. The index alone gives the ended row back in its order, and for how long depends on where the row lies (runs of 15:02 to 15:09 UTC).**

One sentence of the earlier finding's point 4 says less than these runs carry, and this takes its place: "They leave when merges reach them: after about 235 further windows in a family of 300 rows, and not within 3,000 windows in one of 5,000 or of 20,000 rows." In that run the ended row was the family's newest row, and what stood past 3,000 windows was the word's delete key, which holds the word and the row's number and no position.

**What I did.** The reader now reads each term's doclist too (`leaf_postings`: the rowids, the delete keys, and under `detail = full` the position of each occurrence by column) and puts a lexical row's words in their order (`read_back`), from `lexical_data` alone. The row's number is the one the crate derives from the occurrence's identifier (`retrieval::lexical::rowid`); a holder of the file needs no identifier: the one row number that the segments hold postings for and `lexical_docsize` no longer has is the ended row's, and its words come back (`the_file_alone_names_the_ended_row_and_gives_its_words_back`, passed at 15:09 UTC). Head of the branch `44d76d6b12`.

```
cargo test --release --locked -p retrieval --test h543_ends_in_the_file -- --nocapture the_index_alone
tip: read back from the index behind the end: "the vault phrase quixomblatte opens the zorvexquill mill after dusk"
secure_delete, cleanup of every class: read back from the index behind the end: "the vault phrase quixomblatte opens the zorvexquill mill after dusk"
secure_delete, FTS5 secure-delete, cleanup of every class: read back from the index behind the end: ""
test the_index_alone_gives_an_ended_rows_words_back_in_order_until_its_terms_are_taken_out ... ok
```

The test asserts all three, and for the second that `MATCH` answers 0 rows, that `payloads` holds 0 rows of the text and that the text's bytes stand 0 times in the main file and 0 times in the log. So on the tip, and also where every byte of the text is gone from the tables, the file and the log, the index gives the ended sentence back whole and in order: all ten words, as the row held them.

**For how long** (`outside/h543/windows-run4.log`; one new row a window, a look every five windows):

```
| rows at the end | arm | the ended row is the family's | segment entries of the ended word behind the end | windows until the index no longer gives the row back whole | windows until it gives none of its words | windows until no entry of the ended word | entries at the last look | text in `payloads` at the last look |
| 300 | tip | oldest | 2 | 235 (to within 5) | 235 (to within 5) | 235 (to within 5) | 0 | 1 |
| 300 | tip | newest | 2 | 15 (to within 5) | 15 (to within 5) | 235 (to within 5) | 0 | 1 |
| 5000 | tip | oldest | 2 | more than 3000 | more than 3000 | more than 3000 | 2 | 1 |
| 5000 | tip | newest | 2 | 5 (to within 5) | 5 (to within 5) | more than 3000 | 1 | 1 |
| 20000 | tip | oldest | 2 | more than 3000 | more than 3000 | more than 3000 | 2 | 1 |
| 20000 | tip | newest | 2 | 15 (to within 5) | 15 (to within 5) | more than 3000 | 1 | 1 |
| 20000 | secure_delete, FTS5 secure-delete, cleanup of every class | oldest | 0 | 0 | 0 | more than 0 | 0 | 1 |
```

An ended row that lies in the index's oldest segment, which is where a memory of some age lies, is given back whole for more than 3,000 further windows in a family of 5,000 or of 20,000 rows. One that was among the newest rows is given back for 5 to 15 windows, until the young segments merge, and its words stay behind as delete keys for more than 3,000. With FTS5's option the index gives nothing back from the tombstone on (0 windows). The last column is the tip's in every line: the text in `payloads`, 1 row.

**Limits of the addition.** The position lists are read for this table's layout (`detail = full`, two indexed columns), for doclists that lie on one leaf; a row of more words than one leaf's doclist holds was not made. One seed of filler rows for each size, one run.

**2. How long a cleaned message's bytes stand in the tip's file (run of 15:19 UTC).**

Point 6 of the earlier finding says of a captured message that the cleanup took: "They were gone 1,000 rows later, overwritten by the rows that came; nothing overwrites them in a family at rest." That was one walk, with the ended row among the family's newest. Here the same by where the row lay (`outside/h543/bytes-run1.log`; `how_long_the_bytes`, 15:19 UTC; one new row a window, the log truncated and the main file searched every fifty windows, one run; head of the branch `f303ec1b1c`):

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

So a message that lay among the family's oldest rows, which is what a capture that ran its 30 days is, keeps its text and its vector in the tip's main file through 3,000 further windows at every size I ran, behind the cleanup that took its rows; one among the newest loses its text within 50 to 250 windows and keeps a word in the index. With `secure_delete` the text and the vector read 0 at the cleanup, and the word stays in the index's segments, which is the part that FTS5's own option takes.
