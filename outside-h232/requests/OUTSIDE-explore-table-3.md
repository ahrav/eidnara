OUTSIDE explore: table, part 3 of 3: the five counts, the cells with no rebuild behind the act, what the bet's five expectations came to, and the limits

## What I need

Nothing. This is an outside seat's result table for the lead; parts 1 and 2 are `OUTSIDE-explore-table-1.md` and `OUTSIDE-explore-table-2.md`.

## What I have

Seat h232 (explore, system), host x86_64, the default branch's tip `ba46d9455`, release build, 29 December 2026; setup, places and acts as part 1 says. Pi's count / OpenCode's count throughout.

**The five counts.**

1. **Places on the list: 24**, in 7 stores: 7 in the Kernel store (2 kinds of row with the text, 3 kinds of artifact object, 2 columns with its digest), 5 in the Memory Store, 5 in the search family, 3 in the seed of the last rebuild, 2 of OpenCode's own, 1 of Pi's own, and the backup. 15 of them hold the rule's own sentence (K1 to K5, M1 to M3, S1 to S3, G1, G2, O1, P1), 5 hold a digest of it alone, 3 hold text that was written beside it (the note, its copy, OpenCode's snapshot of the file that quotes it), and the backup holds all of the Kernel's, the Memory Store's and the seed's.
2. **Places that each act reaches, of the 15 that hold the sentence** (emptied / lowered / untouched, from table A against `ctl`):

| act | emptied | lowered | untouched | what stays |
|---|---|---|---|---|
| A1 correct | 0 | 3 (S1, S2, S3: the old revisions' claims leave the family) | 12 | the replaced revisions in K1 to K3, as the README says; every captured line, history, summary, block |
| A2 stale and a newer rule | 0 | 0 | 15 | everything; the block and the ranked search stop giving it |
| A3 31 days, projection on | 0 | 0 | 15 | everything: 0 of 93 captured sources retired (finding) |
| A3 31 days, projection off | 0 | 0 | 15 | 88 of 93 captured sources are retired rows; their 82 object files stand (the collector's 14 days, seat h187) |
| A4a, A4b, A4c erase, delete-memory | 3 (K1, K2, K3) | 5 (S1, S2, S3, G1, G2: the claims) | 7 | K4, K5, M1, M2, M3, O1, P1 and the captured copies in S and G |
| A4d reject | 0 | 0 | 15 | everything; no reader shows it |
| A4e sessions deleted, OpenCode's sentence | 1 (M2) | 7 (M1, O1, S1, S2, S3, G1, G2: the deleted sessions' own rows) | the memory, K1 to K3, by design | K4 and K5 as object files of retired rows |
| A4e, Pi's sentence (files removed by hand) | 0 | 1 (P1) | 14 | all that Eidnara stored of the sessions |
| A4f all of them, Pi's sentence | 5 (K1, K2, K3, O1, P1) | 7 | 3 | 10 places hold it |
| A4f all of them, OpenCode's sentence | 11 | 0 | 0 | 3 places hold it: K4, K5 (2 and 2 object files of retired rows) and M3 (2 rows: the blocks of Pi's two sessions) |

3. **Places that still hold the old sentence behind a deletion**: 12 of 15 behind an erase or a delete-memory that answered `done` (and the backup); 15 of 15 behind a reject; behind everything a person can do short of removing the store, 10 of 15 for a sentence typed in Pi and 3 of 14 for one typed in OpenCode. Each of them is named by the README's or the contract's sentences on what an erase, a delete and a session's delete leave; I found no place outside those sentences but the digests of table B.
4. **Readers that are still given it**: 0 of 10 behind every deleting act (A4a, A4b, A4c, A4d, A4f). Behind the erase of the rule alone and behind its reject, 8 of 10 readers (the two searches, the two lists, the four Find-and-Read passes) return 3 to 5 other stored texts with the word; behind A4b, A4c and A4f, 0.
5. **Behind a rebuild, entries that came back from a source that was deleted or that the person may not read**: 0 from an erased memory (A5b equals A4a in every row of the family and the seed: 5/4 payloads, 5/4 full-text rows, 2/2 vectors); 0 from a deleted session (behind A5d the family holds, of OpenCode's sentence, the 3 claims of the memory that stays and the outputs of the readers' own later sessions, each with a commit number above the delete's; the 2 typed lines and the 2 outputs of the deleted sessions are absent); 0 behind everything (A5e equals A4f: 4/0). A rejected rule's 3 claim occurrences a harness (2 `canonical_claims`, 1 `promoted_memory`) stand in the family behind the reject and are written again by the rebuild, with payload, full-text row and vector (A4d and A5c: 7/6 payloads, 5/5 vectors); no reader is given them. With the search files removed there is no rebuild at all (`OUTSIDE-explore-removed-search-files-stay-gone.md`).

**The cells with no rebuild behind the act** (labs g1, g2, g3: the act waited until the copy's own rebuild was over, and no rebuild followed). Rows or files with the rule's sentence:

| place | ctl | sessions deleted, no rebuild (g1) | with a rebuild (A4e) | correct, no rebuild (g3) | with a rebuild (A1) |
|---|---|---|---|---|---|
| S1 the family's payloads | 10/8 | 10/8, of which 1/4 under a tombstone | 9/4 | 7/6, of which 3/3 under a tombstone | 5/6 |
| S2 the family's full-text index | 11/9 | 10/5 | 10/5 | 5/4 | 5/4 |
| S3 the family's vectors | 5/5 | 5/3 | 5/3 | 2/2 | 2/2 |
| G1 the seed's payloads | 7/6 | 7/6 | 6/2 | 7/6 | 5/6 |
| G2 the seed's full-text index | 8/7 | 8/7 | 7/3 | 8/7 | 5/7 |

So the seed is a second whole copy of every indexed text as of the last rebuild, and the family keeps the payload of an occurrence that it has given a tombstone. Behind OpenCode's delete of a session, the session's captured lines stand in both (6 payloads of the seed, 4 of the family) until the next start or `eidnara-host search rebuild`; an erase asks for that rebuild by its `pending`, and a session's delete says nothing of it. The tree's own tests of #2121 hold "behind the delete of a session and a rebuild"; I file no finding for the time between.

**What the bet's five expectations came to.**

1. "The list is longer than any one act's reach, 15 places or more, with no act reaching half of them": 24 places. The widest act, the erase, empties 3 and lowers 5 of the 15 that hold the sentence, 8 of 24 in all. Held.
2. "Behind `erase-record` and `delete-memory` answering `done`, at least one place a reader is served from still gives the old sentence or text written from it": the old sentence, no (0 of 10 readers). Text that stood beside it, yes behind the erase of the rule alone (8 of 10 readers, the session review's row among them), and no behind `delete-memory`. Half held.
3. "A correction leaves the old sentence in what a new session is given": no. Refuted.
4. "No expiry of the product ends a typed rule": held. The one clock that touches the sentence's copies, the 30 days of captured sources, ended nothing with the search projection on: `OUTSIDE-explore-hold-renews-due-captures.md`, with a failing test on my branch.
5. "A rebuild brings nothing back from an erased source": held, also for a deleted session.

Two cells failed: the expiry under a rebuild's hold, and the rebuild where the search files were removed. Both are findings of their own. The digests of table B are a third failing cell that the tree already names.

**What the built system suggests** (my word is `system`): `OUTSIDE-explore-one-list-of-derived-places.md`.

**Further avenues, one line each.**
- The fused ranking and captured text: behind A4b the family holds 13 payloads a harness with the query's word and the search shows 0 results, OpenCode's with "truncated at the route's result bound" (`crates/daemon/src/query_route.rs`, the fused union): how many memory results the bound loses to captured lines as a store grows is not measured.
- The session review's row behind its rule: "User stated: The vorpaquin relay is closed on Sundays." is served alone behind the rule's erase and behind its correction (8 of 10 readers), with no trace of what it narrowed (`crates/daemon/src/memory_reviewer/change_detection.rs`).
- A search result said back by the agent is stored again where the extractor does not read `existing_memories`: 1 more "Assistant reported" row a readers' pass in my labs (2 at the day's end, 3 behind the next pass); capture's own parse could refuse a quote that equals a stored summary.
- A session's delete and the seed: 6 payloads of a deleted OpenCode session stand in the seed until the next rebuild, with no word to the person.

**The limits of every number here.** One simulated day of one project and two harnesses; one run a lab, 30 labs; no lab was run twice. The model is scripted: what a real extractor, summarizer or reviewer writes from the sentence differs in words, and the places are the product's. The daemon is the tree's fixture host in the release profile with the production query route, not the installed daemon; the commands and the gateway are the release `eidnara-host`. The expiry is a stopped root's stamps set back 31 days; no clock was moved. The scan searches plain bytes of every file, live rows of every SQLite table column by column, and unpacked Git objects: a text that a store keeps compressed or encoded is not found, and of digests only the SHA-256 of an artifact's bytes was searched. The readers are a new session each; a session that was open through the act and the long session opened again were not run. Version 2 of the contract ran with one principal. Pi has no delete of a session, so its files were removed by hand. A pass of every cell leaves unestablished what a second day, a second project, a second person or a store of another build would show.

Evidence on this host: `~/research/outside/evidence/` and, on the branch `eid-outside/eid-1/outside-h232-system`, `outside-h232/`.
