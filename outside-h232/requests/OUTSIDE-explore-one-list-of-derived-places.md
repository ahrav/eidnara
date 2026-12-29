OUTSIDE explore: the tree declares what ends a row for 5 of the 24 places that hold one typed sentence; the two cells that failed in my run lie in the 19 that no declaration names

## What I need

Nothing. This is an outside seat's finding for the lead: an idea that the built system suggests, with the measurement behind it and no prototype of its own.

## What I have

Seat h232 (explore, system), host x86_64, the default branch's tip `ba46d9455`, release build, 29 December 2026. The measurement is the table of `OUTSIDE-explore-table-1.md` to `-3.md`: one typed sentence, 24 places that hold it, a digest of it or text written from it at the end of a simulated day, and five acts run against that list on 30 labs.

**What the tree has today.** `crates/memory-store/src/row_ends.rs` (863 lines) says for every family of durable writes of the Memory Store which table its rows stand in, what a row holds at most (`RowHolds`: `Words`, `Digest(column)`, `Neither`) and every end it has (`RowEnd`: a `Clock` with its sweep and its age, a `Call`, `Delivered`, `WithOwner`, `Displaced`, `Uncalled`, `StoreRemoval` with its reason). `DurableWriteFamily::rows` matches every family by name, so a family added later does not compile without an answer, and tests hold the tables, the digest columns and `session.delete` to the schema of a new store. Its own first lines say where it stops: "The other ends, and the Kernel's tables, are names that no test follows." Of the Kernel it lists 13 control tables (`commit_log`, `operation_receipts`, `outbox`, `candidates` and so on) and adds: "That another table of `kernel::schema` is absent says nothing of what ends its rows."

**What the run found beside it.**

| store | places of my list | named by `row_ends.rs` | where their ends are written instead |
|---|---|---|---|
| Memory Store | 5 (history, the fold's summary, the block as given, the note, the note's copy) | 5 | - |
| Kernel store | 7 (`decisions` of two domains, three kinds of artifact object, `evidence_meta`, `observations`) | 0 | `kernel_routes/erase.rs`, `local_file.rs` (the 30 days), `cas/gc.rs` (the collector's 14 days), `source_hold.rs` (what a hold keeps), the README's and the contract's sentences |
| search family | 5 (`payloads`, `lexical`, `occurrence_vectors`, `occurrences`, `retirement_dispositions`) | 0 | `docs/search-projection.md`, the tombstone reasons of the retrieval schema |
| the seed of the last rebuild | 3 | 0 | nowhere that I found, but the tests of #2121 scan it |
| OpenCode's and Pi's own, the backup | 4 | 0, and not the product's to end | the README |

So 5 of 24 places have a declared end that a compiler and a test follow. For the other 19 the reach of each end is written once more by each change that adds an end: the erase's own list of what it retires and what its `done` checks, the delete of a workspace, `session.delete` with #2121's "a deleted session ends its captured evidence", the sweep of captured sources, the collector, the family's tombstones and its retirement receipt; then once more in three paragraphs of the README and in the contract's Deployment section; and once more in the scenes of `crates/daemon/tests/workspace_lifecycle/evidence.rs`, which scan the families, the seeds, the Kernel store and the Memory Store for three ends (an erase, an expiry, a session's delete).

**What the measurement says of that shape.** Of the 15 places by 16 states of table A, every cell that I held against a sentence of the README or of the contract came out as the sentence says: they are exact on what an erase, a delete, a reject, a stale mark and a session's delete leave. The cells that failed are the ones where two of those separately written reaches meet and nobody wrote the meeting down:

- the 30 days of a captured source (`local_file.rs`) and what a hold keeps (`source_hold.rs`): a rebuild's hold takes a capture that is already due, and the sweep then passes it over; 0 of 93 retired against 88 of 93 (`OUTSIDE-explore-hold-renews-due-captures.md`, with a failing test);
- the selection inside `eidnara` (`host-runtime/src/generation.rs`) and the family's files beside it (`search_replacement/selection.rs`): the search files removed, and no rebuild, where the Kernel rebuilds all of it in 180 ms once the selection is gone too (`OUTSIDE-explore-removed-search-files-stay-gone.md`);
- and the one the tree already names: the digest of an erased text in `evidence_meta`, in `observations` and in the family's `retirement_dispositions` (table B: 14/13 rows through every act), where the erase replaces the text and three other writers keep its address.

A fourth meeting showed and holds: `session.delete` and the seed (part 3: 6 payloads of a deleted session stand in the seed until the next rebuild).

**The idea.** Carry the form of `row_ends.rs` to the places it leaves out, in the crates that own them: for the Kernel's `decisions`, `observations`, `evidence_meta` and the artifact objects, and for the tables of the family and the seed, a declaration of what a row holds and of every end, in the same two enums, with one more field that the Memory Store did not need: what keeps a row past its end (a hold, a citation, the collector's grace, a rebuild that has not run). Then let one scene follow it: the scene of `evidence.rs` lays a text, runs an end, and scans every declared place; a place that the declaration says the end empties and that still holds the text is red, and so is a place that holds the text and that no declaration names. The sentences of the README and of the contract on what each end leaves would then be the declaration read out, where today each is kept by hand beside the code.

What it would have cost here: the first failing cell is one line of such a declaration (`harness_capture` evidence: end `Clock("expire_harness_captures", "retain_until")`, kept by a hold) against one scene that runs the rebuild before the sweep. The second is the pair `search-profile.json` and the family's directory declared as one place with one end.

**What stands behind it and what does not.** Behind it: the count of 5 of 24, the 30 labs of the table, and the two failing cells with their runs. Not behind it: a prototype of the declaration itself. I wrote none: the Kernel's and the retrieval crate's tables would each need their owner's reading of every end, which is more than this bet's hours. Whether the form carries to the artifact store, whose rows are files, is not shown. The tree's own rule on restraint applies: the declaration is worth its lines only where it replaces the lists that are written by hand today, and I did not measure how many lines those are.
