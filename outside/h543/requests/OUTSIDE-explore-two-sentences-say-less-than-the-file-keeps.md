OUTSIDE explore: two sentences of the search projection's documents say less than the family's file keeps; words for each

## What I need

Nothing. This is an outside seat's finding for the lead. It is a word of a document, and it stands also where nothing of the prototype is taken.

## What I have

Seat h543 (explore, fields), for the source's statement O3.1. Default branch at `9f49dcd79fb4abc43db05839fc0f79d1f51fcec1`. The runs behind it stand in `OUTSIDE-explore-an-ended-row-stands-in-the-search-file-in-four-forms.md` and `OUTSIDE-explore-the-index-alone-gives-an-ended-row-back.md`; no run of mine contradicts a sentence of a document, and these two are the places where a reader would take the document to say more than the file does.

**1. `docs/search-projection.md`, section "Slices", the paragraph on message cleanup.** It says: "It reclaims `messages` occurrences whose tombstone lies at or below the family's checkpoint and that no embedding job row names, with their vectors and their unreferenced payloads. The seed and the pages that a reclaimed row leaves in the family's files are cleared by the next rebuild." It does not say what becomes of an ended occurrence of the other five classes, a memory's among them. What I saw: its row, its payload with the whole text, its vector and the SHA-256 of its text (the payload's id) stand as before, on every line of the tip's walk but the family built anew (`| canonical_claims | tip | 1,000 rows later, log truncated | 0 | 1/1/1/1 | … | 1/1/1/4/0/1 | …`); the cleanup took 0 rows of it. Words I would add behind the paragraph's last sentence:

> An ended occurrence of any other class keeps its row, its payload, its vector and the SHA-256 of its text in the family until that rebuild. The lexical index keeps the postings of every ended occurrence in its segments until a merge reaches them.

**2. `docs/properties/search-projection/projection-schema.md`, the paragraph on `lexical`** (and, in the same words, the header of `crates/retrieval/src/lexical/index.rs` and the comment in `baseline.sql`). It says that the row is "deleted by `retrieval::tombstone_occurrence` in the transaction that records the occurrence's tombstone", and that the shadow tables "are engine-owned and outside this inventory". Both hold. What a reader does not learn is that the delete takes the row and leaves its postings: behind the tombstone `MATCH` answers 0 rows, the segments in `lexical_data` hold each of the row's words twice (the old entry and a delete key), and from them the row's words come back in their order ("the vault phrase quixomblatte opens the zorvexquill mill after dusk", the test `the_index_alone_gives_an_ended_rows_words_back_in_order_until_its_terms_are_taken_out`), for more than 3,000 further windows where the row lay in the index's oldest segment. Words I would add behind "in the transaction that records the occurrence's tombstone":

> The delete takes the row. The engine leaves the row's postings in `lexical_data` until a merge reaches them, and a reader of that table can put the row's words back in their order from them.

With FTS5's `secure-delete` set at install, as on the branch, the second sentence would read instead: "The engine takes the row's postings out of `lexical_data` in the same transaction."

**Limits.** The words are mine and no judge has ruled them. They describe what the crate's road showed on one host; where a sentence of the wire document or of the README says "behind the next rebuild of the search index" (README, "Deleting what is stored of one Pi session"), it already carries the first point for a session's messages and tool outputs, and I propose no word there.
