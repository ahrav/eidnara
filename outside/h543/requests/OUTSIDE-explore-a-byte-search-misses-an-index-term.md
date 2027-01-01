OUTSIDE explore: a search for a value's bytes reports an FTS5 index term as absent where the index holds it; sixty lines that read the terms, for the scan of #2021

## What I need

Nothing. This is an outside seat's finding for the lead. It is small, and it is for whoever holds the scan of the retention classes (#2021, T2 and T5).

## What I have

Seat h543 (explore, fields), for the source's statement O3.1. Host x86_64 by `uname -m`; default branch at `9f49dcd79fb4abc43db05839fc0f79d1f51fcec1`; branch `eid-outside/eid-1/outside-h543-fields`; SQLite 3.51.3 as bundled.

**What the scan says of itself.** #2021, KTD8: the needles are "the value, and the lowercase hex and the raw 32 bytes of its SHA-256 and of each text that carried it", the places are "every file's bytes and name, every cell of every SQLite file, every BLOB cell inflated", and "the scan names what it cannot see (a truncated or keyed digest, index terms, vectors)".

**One such index term, made.** FTS5 stores the terms of a segment leaf in order, the first of a page whole and each later one as the count of bytes it shares with the term before it and its own last bytes. So where two words share a beginning, the second stands in no cell in one piece. In a family of the search projection built by the crate's batch road, a row holds `quixomblatte` and another holds `quixomblatta`. The test on the branch:

```
cargo test --release --locked -p retrieval --test h543_ends_in_the_file the_reader_finds
test the_reader_finds_a_term_that_a_search_for_its_bytes_in_the_segments_misses ... ok
```

It asserts that the reader finds `quixomblatte` as 1 term of the index and that the word's bytes stand 0 times in the segment leaves (`in_segments(&leaves, ENDED_WORD) == (1, 0)`), beside a word with no such neighbour that is found both ways (`(1, 1)`). The same shows in the table's first line (`outside/h543/table-run2.log`): `| canonical_claims | tip | live, log truncated | 1 | 1/1/1/0 | 1+1 | 0+1 | …`: decoded `1+1`, whole bytes `0+1`.

**Why it matters for a scan that must show absence.** Where the text itself is gone, the index can be the one place left. With `secure_delete` on the file and FTS5's own option off, an ended row's text, digest and vector read 0 in the file and its words still stand in the segments, one of them only for the reader: `| canonical_claims | secure_delete, cleanup of every class | cleaned, log truncated | 0 | 0/0/0/0 | 2+2 | 1+2 | 0/1/2/0/0/0 | …`. A scan by bytes would report the ended word once where two entries hold it, and in a layout where both entries follow a neighbour it would report 0. The other way round holds too: a delete without FTS5's option writes the row's terms again into a new segment, so a scan by bytes can find a word more often behind a delete than ahead of it (whole bytes in the segments `0+1` ahead of the end and `1+2` behind it, on the tip's lines).

**The reader.** `leaf_terms` (one leaf's terms from its footer of term offsets), `segment_leaves` (the rows of `lexical_data` whose id names a segment and no doclist index) and `in_segments`, about sixty lines in `crates/retrieval/tests/h543_ends_in_the_file.rs`, with no dependency beyond `rusqlite`. It reads terms alone: it does not read the doclists, so it says that a word is in the index and not which row held it.

**What I would change.** Put the three functions beside the scan's cell search, as a second look at every FTS5 table's `_data` rows: each needle's words, lowered as the tokenizer lowers them, looked for as terms. That turns "index terms" from a form the scan names as unseen into one it reports. The vectors stay unseen: a vector answers only to a model, and I ran none.

**Limits.** One table layout (`detail = full`, no prefix index, SQLite 3.51.3), the main index alone; a doclist that runs over several leaves was not made; no run through the scan of #2021 itself, which I did not read beyond the specification's words.

## Added at 15:08 UTC: the reader reads the doclists too

What stands above is as it was filed at 14:56 UTC. Its sentence "It reads terms alone: it does not read the doclists, so it says that a word is in the index and not which row held it" no longer holds at the branch's head `44d76d6b12`: `leaf_postings` reads each term's doclist on a leaf (the rowids, the delete keys and the positions by column) and `read_back` puts one row's words in their order, about 110 lines more. The test `the_index_alone_gives_an_ended_rows_words_back_in_order_until_its_terms_are_taken_out` holds it: behind an end, with the text's bytes 0 times in the file and its log, the index alone gives back "the vault phrase quixomblatte opens the zorvexquill mill after dusk". For the scan this is the stronger look: not "a word of the needle is a term", which an ordinary word of another row also is, but "the row's own words stand under one row's number, in order".
