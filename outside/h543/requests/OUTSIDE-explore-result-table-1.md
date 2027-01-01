OUTSIDE explore: result table, part 1 of 2: what stands of an ended row in the search family's file, form by state and arm

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h543 (explore, fields), for the source's statement O3.1. Host x86_64 by `uname -m`, NVMe with XFS. Default branch at `9f49dcd79fb4abc43db05839fc0f79d1f51fcec1`; branch `eid-outside/eid-1/outside-h543-fields`; release build; SQLite 3.51.3. The run: `cargo test --release --locked -p retrieval --test h543_ends_in_the_file -- --ignored --nocapture the_table`, 14:43 UTC, the file `outside/h543/table-run2.log` on the branch, whole below.

How to read a line. A family of 300 filler rows, a live row with `quixomblatta`, and the row that ends, with `quixomblatte` and `zorvexquill`; each row with a vector of eight values. States in order: the row lives; it is ended by one window with one invalidation; the cleanup runs; the log is truncated; 1,000 more rows are applied in 20 windows and the log is truncated again. Arms: `tip` is the default branch's crate as it is; `tip, cleanup of every class` widens the cleanup alone; `secure_delete, …` sets the pragma on the connection; the last arm also sets FTS5's `secure-delete`. Columns: class | arm | state | rows that `lexical MATCH` answers for the ended word | rows of `occurrences`/`payloads` (by its bytes)/`occurrence_vectors`/`occurrence_tombstones` | segment entries that the reader decodes to the ended word + to the lone word | the same two words as whole bytes in the segment leaves | hits in the main file of: the text / the ended word / the lone word / the text's SHA-256 in hex / the same raw / the vector's 32 bytes | the same in the log | free pages of all pages.

```
| class | arm | state | MATCH rows | rows: occurrence/payload/vector/tombstone | index terms decoded: ended+lone word | the same as whole bytes in the segments | main file hits: text/ended word/lone word/sha256 hex/sha256 raw/vector | log hits, same order | free pages |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| canonical_claims | tip | live, log truncated | 1 | 1/1/1/0 | 1+1 | 0+1 | 2/2/3/4/0/1 | 0/0/0/0/0/0 | 1 of 237 |
| canonical_claims | tip | ended (retired) | 0 | 1/1/1/1 | 2+2 | 1+2 | 2/2/3/4/0/1 | 1/2/3/0/0/0 | 1 of 237 |
| canonical_claims | tip | cleaned (0 taken) | 0 | 1/1/1/1 | 2+2 | 1+2 | 2/2/3/4/0/1 | 1/2/3/0/0/0 | 1 of 237 |
| canonical_claims | tip | cleaned, log truncated | 0 | 1/1/1/1 | 2+2 | 1+2 | 2/3/4/4/0/1 | 0/0/0/0/0/0 | 1 of 237 |
| canonical_claims | tip | 1,000 rows later, log truncated | 0 | 1/1/1/1 | 0+0 | 0+0 | 1/1/1/4/0/1 | 0/0/0/0/0/0 | 0 of 837 |
| canonical_claims | tip, cleanup of every class | live, log truncated | 1 | 1/1/1/0 | 1+1 | 0+1 | 2/2/3/4/0/1 | 0/0/0/0/0/0 | 1 of 237 |
| canonical_claims | tip, cleanup of every class | ended (retired) | 0 | 1/1/1/1 | 2+2 | 1+2 | 2/2/3/4/0/1 | 1/2/3/0/0/0 | 1 of 237 |
| canonical_claims | tip, cleanup of every class | cleaned (1 taken) | 0 | 0/0/0/0 | 2+2 | 1+2 | 2/2/3/4/0/1 | 1/2/3/3/0/1 | 1 of 237 |
| canonical_claims | tip, cleanup of every class | cleaned, log truncated | 0 | 0/0/0/0 | 2+2 | 1+2 | 1/2/3/3/0/1 | 0/0/0/0/0/0 | 1 of 237 |
| canonical_claims | tip, cleanup of every class | 1,000 rows later, log truncated | 0 | 0/0/0/0 | 0+0 | 0+0 | 0/0/0/0/0/0 | 0/0/0/0/0/0 | 0 of 834 |
| canonical_claims | secure_delete, cleanup of every class | live, log truncated | 1 | 1/1/1/0 | 1+1 | 0+1 | 2/2/3/4/0/1 | 0/0/0/0/0/0 | 1 of 237 |
| canonical_claims | secure_delete, cleanup of every class | ended (retired) | 0 | 1/1/1/1 | 2+2 | 1+2 | 2/2/3/4/0/1 | 0/1/2/0/0/0 | 1 of 237 |
| canonical_claims | secure_delete, cleanup of every class | cleaned (1 taken) | 0 | 0/0/0/0 | 2+2 | 1+2 | 2/2/3/4/0/1 | 0/1/2/0/0/0 | 1 of 237 |
| canonical_claims | secure_delete, cleanup of every class | cleaned, log truncated | 0 | 0/0/0/0 | 2+2 | 1+2 | 0/1/2/0/0/0 | 0/0/0/0/0/0 | 1 of 237 |
| canonical_claims | secure_delete, cleanup of every class | 1,000 rows later, log truncated | 0 | 0/0/0/0 | 0+0 | 0+0 | 0/0/0/0/0/0 | 0/0/0/0/0/0 | 0 of 834 |
| canonical_claims | secure_delete, FTS5 secure-delete, cleanup of every class | live, log truncated | 1 | 1/1/1/0 | 1+1 | 0+1 | 2/2/3/4/0/1 | 0/0/0/0/0/0 | 1 of 237 |
| canonical_claims | secure_delete, FTS5 secure-delete, cleanup of every class | ended (retired) | 0 | 1/1/1/1 | 0+0 | 0+0 | 2/2/3/4/0/1 | 0/0/0/0/0/0 | 1 of 237 |
| canonical_claims | secure_delete, FTS5 secure-delete, cleanup of every class | cleaned (1 taken) | 0 | 0/0/0/0 | 0+0 | 0+0 | 2/2/3/4/0/1 | 0/0/0/0/0/0 | 1 of 237 |
| canonical_claims | secure_delete, FTS5 secure-delete, cleanup of every class | cleaned, log truncated | 0 | 0/0/0/0 | 0+0 | 0+0 | 0/0/0/0/0/0 | 0/0/0/0/0/0 | 1 of 237 |
| canonical_claims | secure_delete, FTS5 secure-delete, cleanup of every class | 1,000 rows later, log truncated | 0 | 0/0/0/0 | 0+0 | 0+0 | 0/0/0/0/0/0 | 0/0/0/0/0/0 | 0 of 831 |
| canonical_claims | tip | a family built anew from the live rows | 0 | 0/0/0/0 | 0+0 | 0+0 | 0/0/0/0/0/0 | 0/0/0/0/0/0 | 0 of 235 |
| canonical_claims | tip | live, log truncated | 1 | 1/1/1/0 | 1+1 | 0+1 | 2/2/3/4/0/1 | 0/0/0/0/0/0 | 1 of 237 |
| canonical_claims | tip | ended (purged) | 0 | 1/1/1/1 | 2+2 | 1+2 | 2/2/3/4/0/1 | 1/2/3/0/0/0 | 1 of 237 |
| canonical_claims | tip | cleaned (0 taken) | 0 | 1/1/1/1 | 2+2 | 1+2 | 2/2/3/4/0/1 | 1/2/3/0/0/0 | 1 of 237 |
| canonical_claims | tip | cleaned, log truncated | 0 | 1/1/1/1 | 2+2 | 1+2 | 2/3/4/4/0/1 | 0/0/0/0/0/0 | 1 of 237 |
| canonical_claims | tip | 1,000 rows later, log truncated | 0 | 1/1/1/1 | 0+0 | 0+0 | 1/1/1/4/0/1 | 0/0/0/0/0/0 | 0 of 837 |
| canonical_claims | tip, cleanup of every class | live, log truncated | 1 | 1/1/1/0 | 1+1 | 0+1 | 2/2/3/4/0/1 | 0/0/0/0/0/0 | 1 of 237 |
| canonical_claims | tip, cleanup of every class | ended (purged) | 0 | 1/1/1/1 | 2+2 | 1+2 | 2/2/3/4/0/1 | 1/2/3/0/0/0 | 1 of 237 |
| canonical_claims | tip, cleanup of every class | cleaned (1 taken) | 0 | 0/0/0/0 | 2+2 | 1+2 | 2/2/3/4/0/1 | 1/2/3/3/0/1 | 1 of 237 |
| canonical_claims | tip, cleanup of every class | cleaned, log truncated | 0 | 0/0/0/0 | 2+2 | 1+2 | 1/2/3/3/0/1 | 0/0/0/0/0/0 | 1 of 237 |
| canonical_claims | tip, cleanup of every class | 1,000 rows later, log truncated | 0 | 0/0/0/0 | 0+0 | 0+0 | 0/0/0/0/0/0 | 0/0/0/0/0/0 | 0 of 834 |
| canonical_claims | secure_delete, cleanup of every class | live, log truncated | 1 | 1/1/1/0 | 1+1 | 0+1 | 2/2/3/4/0/1 | 0/0/0/0/0/0 | 1 of 237 |
| canonical_claims | secure_delete, cleanup of every class | ended (purged) | 0 | 1/1/1/1 | 2+2 | 1+2 | 2/2/3/4/0/1 | 0/1/2/0/0/0 | 1 of 237 |
| canonical_claims | secure_delete, cleanup of every class | cleaned (1 taken) | 0 | 0/0/0/0 | 2+2 | 1+2 | 2/2/3/4/0/1 | 0/1/2/0/0/0 | 1 of 237 |
| canonical_claims | secure_delete, cleanup of every class | cleaned, log truncated | 0 | 0/0/0/0 | 2+2 | 1+2 | 0/1/2/0/0/0 | 0/0/0/0/0/0 | 1 of 237 |
| canonical_claims | secure_delete, cleanup of every class | 1,000 rows later, log truncated | 0 | 0/0/0/0 | 0+0 | 0+0 | 0/0/0/0/0/0 | 0/0/0/0/0/0 | 0 of 834 |
| canonical_claims | secure_delete, FTS5 secure-delete, cleanup of every class | live, log truncated | 1 | 1/1/1/0 | 1+1 | 0+1 | 2/2/3/4/0/1 | 0/0/0/0/0/0 | 1 of 237 |
| canonical_claims | secure_delete, FTS5 secure-delete, cleanup of every class | ended (purged) | 0 | 1/1/1/1 | 0+0 | 0+0 | 2/2/3/4/0/1 | 0/0/0/0/0/0 | 1 of 237 |
| canonical_claims | secure_delete, FTS5 secure-delete, cleanup of every class | cleaned (1 taken) | 0 | 0/0/0/0 | 0+0 | 0+0 | 2/2/3/4/0/1 | 0/0/0/0/0/0 | 1 of 237 |
| canonical_claims | secure_delete, FTS5 secure-delete, cleanup of every class | cleaned, log truncated | 0 | 0/0/0/0 | 0+0 | 0+0 | 0/0/0/0/0/0 | 0/0/0/0/0/0 | 1 of 237 |
| canonical_claims | secure_delete, FTS5 secure-delete, cleanup of every class | 1,000 rows later, log truncated | 0 | 0/0/0/0 | 0+0 | 0+0 | 0/0/0/0/0/0 | 0/0/0/0/0/0 | 0 of 831 |
| canonical_claims | tip | a family built anew from the live rows | 0 | 0/0/0/0 | 0+0 | 0+0 | 0/0/0/0/0/0 | 0/0/0/0/0/0 | 0 of 235 |
| messages | tip | live, log truncated | 1 | 1/1/1/0 | 1+1 | 1+1 | 2/3/3/4/0/1 | 0/0/0/0/0/0 | 0 of 222 |
| messages | tip | ended (evidence_invalidated) | 0 | 1/1/1/1 | 2+2 | 2+2 | 2/3/3/4/0/1 | 1/3/3/0/0/0 | 0 of 222 |
| messages | tip | cleaned (1 taken) | 0 | 0/0/0/0 | 2+2 | 2+2 | 2/3/3/4/0/1 | 1/3/3/3/0/1 | 0 of 222 |
| messages | tip | cleaned, log truncated | 0 | 0/0/0/0 | 2+2 | 2+2 | 1/3/3/3/0/1 | 0/0/0/0/0/0 | 0 of 222 |
| messages | tip | 1,000 rows later, log truncated | 0 | 0/0/0/0 | 0+0 | 0+0 | 0/0/0/0/0/0 | 0/0/0/0/0/0 | 0 of 778 |
| messages | tip, cleanup of every class | live, log truncated | 1 | 1/1/1/0 | 1+1 | 1+1 | 2/3/3/4/0/1 | 0/0/0/0/0/0 | 0 of 222 |
| messages | tip, cleanup of every class | ended (evidence_invalidated) | 0 | 1/1/1/1 | 2+2 | 2+2 | 2/3/3/4/0/1 | 1/3/3/0/0/0 | 0 of 222 |
| messages | tip, cleanup of every class | cleaned (1 taken) | 0 | 0/0/0/0 | 2+2 | 2+2 | 2/3/3/4/0/1 | 1/3/3/3/0/1 | 0 of 222 |
| messages | tip, cleanup of every class | cleaned, log truncated | 0 | 0/0/0/0 | 2+2 | 2+2 | 1/3/3/3/0/1 | 0/0/0/0/0/0 | 0 of 222 |
| messages | tip, cleanup of every class | 1,000 rows later, log truncated | 0 | 0/0/0/0 | 0+0 | 0+0 | 0/0/0/0/0/0 | 0/0/0/0/0/0 | 0 of 778 |
| messages | secure_delete, cleanup of every class | live, log truncated | 1 | 1/1/1/0 | 1+1 | 1+1 | 2/3/3/4/0/1 | 0/0/0/0/0/0 | 0 of 222 |
| messages | secure_delete, cleanup of every class | ended (evidence_invalidated) | 0 | 1/1/1/1 | 2+2 | 2+2 | 2/3/3/4/0/1 | 0/2/2/0/0/0 | 0 of 222 |
| messages | secure_delete, cleanup of every class | cleaned (1 taken) | 0 | 0/0/0/0 | 2+2 | 2+2 | 2/3/3/4/0/1 | 0/2/2/0/0/0 | 0 of 222 |
| messages | secure_delete, cleanup of every class | cleaned, log truncated | 0 | 0/0/0/0 | 2+2 | 2+2 | 0/2/2/0/0/0 | 0/0/0/0/0/0 | 0 of 222 |
| messages | secure_delete, cleanup of every class | 1,000 rows later, log truncated | 0 | 0/0/0/0 | 0+0 | 0+0 | 0/0/0/0/0/0 | 0/0/0/0/0/0 | 0 of 778 |
| messages | secure_delete, FTS5 secure-delete, cleanup of every class | live, log truncated | 1 | 1/1/1/0 | 1+1 | 1+1 | 2/3/3/4/0/1 | 0/0/0/0/0/0 | 0 of 222 |
| messages | secure_delete, FTS5 secure-delete, cleanup of every class | ended (evidence_invalidated) | 0 | 1/1/1/1 | 0+0 | 0+0 | 2/3/3/4/0/1 | 0/0/0/0/0/0 | 0 of 222 |
| messages | secure_delete, FTS5 secure-delete, cleanup of every class | cleaned (1 taken) | 0 | 0/0/0/0 | 0+0 | 0+0 | 2/3/3/4/0/1 | 0/0/0/0/0/0 | 0 of 222 |
| messages | secure_delete, FTS5 secure-delete, cleanup of every class | cleaned, log truncated | 0 | 0/0/0/0 | 0+0 | 0+0 | 0/0/0/0/0/0 | 0/0/0/0/0/0 | 0 of 222 |
| messages | secure_delete, FTS5 secure-delete, cleanup of every class | 1,000 rows later, log truncated | 0 | 0/0/0/0 | 0+0 | 0+0 | 0/0/0/0/0/0 | 0/0/0/0/0/0 | 0 of 779 |
| messages | tip | a family built anew from the live rows | 0 | 0/0/0/0 | 0+0 | 0+0 | 0/0/0/0/0/0 | 0/0/0/0/0/0 | 0 of 222 |
```

What the table carries, in four sentences. On the tip an ended memory's claim keeps its text, its digest and its vector in the file for every state but the family built anew, and the cleanup takes nothing of it; an ended message loses its rows at the cleanup and keeps its bytes in freed cells until later rows overwrite them. The wider cleanup alone changes rows into freed bytes. `secure_delete` takes the text, the digest and the vector and leaves the words in the index's segments. FTS5's option takes the terms at the tombstone, and with a truncated log every column reads 0, as it does in a family built anew from the live rows.

Not in the table: the raw SHA-256 reads 0 in every line, since no column holds it; the exact-lookup table keeps one row of an ended claim, whose key is the row's own identity (`family=id namespace=canonical_object key=obj-ended`, `outside/h543/keys-run1.log`).
