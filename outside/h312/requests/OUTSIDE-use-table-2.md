OUTSIDE use: the table of "I took that back", part 2: OpenCode, the steps to be rid of a row, and the limits

## What I need

Nothing. This is an outside seat's result table for the lead (part 2 of 2; part 1, `OUTSIDE-use-table-1.md`, has the build, the scripted model, the rules, the means, the moments, the look and the five words).

## What I have

**OpenCode, both persons (o1, o2), which agree in every cell.** Each cell reads: preference / decision / correction. W: the message waits behind a refused reading; A: the reading is under way and unanswered; B: read and stored; C: read, then folded; M: as C with two earlier turns that the withdrawal leaves under a summary.

| means | W | A | B | C | M |
|---|---|---|---|---|---|
| `/undo`, once a message | served / served / served, earlier rule stays replaced | the same | the same (and the same typed at OpenCode's own terminal, o1 cell 21) | the same | not run |
| revert to the first rule, later turns behind it | not run | served / served / served, earlier rule stays replaced | the same | the same | the same |
| fork from ahead of the rules | not run | served / served / served, earlier rule stays replaced | the same | the same | not run |
| session deleted | gone / gone / gone; the earlier rule stands and is served (it was never replaced) | the same as W | served / served / served, earlier rule stays replaced (and the same typed at OpenCode's own list of sessions, o1 cell 23) | the same as B | not run |
| undo, then redo | not run | served / served / served, each once; the earlier rule is replaced by the correction that the person kept | the same | the same | not run |
| undo, then typed again with another value | not run | gone / gone / gone; each edited rule is served; the earlier rule stays replaced, by the edited correction | the same | the same | not run |

Without the edit and the redo: 28 of 32 cell runs have all three served and the earlier rule replaced. The 4 that read "gone" are the session deleted before its reading for memory was answered (W and A, both persons): `grep -rla` over the person's whole data home finds none of the six words in any file, and the earlier rule was never replaced. No cell reads "marked" and none "came back": in no cell did an earlier rule that had been replaced return. Redo doubles nothing: each of the 18 rules stands once in the list.

So which of the five words a deleted session gets hangs on whether the reading for memory had been answered when the person pressed delete, which in a session with a real model is a matter of seconds, and which no surface shows at that moment.

**OpenCode: what the next request of the session itself held behind the withdrawal, against what OpenCode shows.** Both persons agree in each cell. "OpenCode shows" is the list of the session's messages ahead of the revert point; behind every withdrawal but the redo and the edit it holds none of the cell's words.

| means | moment | the next request: messages, summaries of Eidnara's | of the three rules, in the block | in the folded history | as messages | the earlier rule |
|---|---|---|---|---|---|---|
| undo (W, A), revert (A) | W, A | 3, 0 | none | none | none | in the block (not yet replaced) |
| undo, revert | B | 3, 0 | none | none | none | not in the request |
| undo, revert | C | 3, 0 | none | none (ahead of the undo all three stood there) | none | not in the request |
| revert | M | 3, 1 (of the turns ahead of the revert alone) | all three | none | none | not in the request |
| fork | A | 3, 0 | none | none | none | in the block |
| fork | B, C | 3, 0 | all three | none | none | not in the request |
| redo | A, B | 9, 0 | none | none | all three, as OpenCode shows them again | A: in the block; B: not in the request |
| redo | C | 17, 2 | all three | all three | none | not in the request |
| edit | A, B, C | 3, 0 | none | none | the edited rule just typed | A: in the block; B, C: not |
| delete | W, A, B, C | no request: the session is gone | | | | |

**The answer to the question on the window (O5.3).** Behind an undo or a tree step that crosses an applied fold, the history that Eidnara sends holds what the harness shows, in 14 of 14 cell runs (Pi tree C, edit C, tree M; OpenCode undo C, revert C, edit C, revert M; two persons): ahead of the withdrawal the three rules stood in the folded history of the request, behind it no summary reaches past the point the person went back to, and a summary that lies wholly ahead of it is kept. The product's own account agrees: `/eidnara-status` in the session reads `HistorySegments: 0`, `Boundary: absent`, and its search finds no summary of the withdrawn stretch (`o1-after-cell-09-revert-C.json`, `p1-after-cell-03-tree-C.json`). A redo across the fold brings the summaries back with the messages (o1 cell 06: 17 messages, 2 summaries). The `<project-memory>` block of the same request is the part that does not follow the harness: it carries the taken-back rules as `User stated:` in the fork's first request, in the first request behind a withdrawal that leaves a summary standing, and from the first later fold in every such session (finding `OUTSIDE-use-taken-back-and-served.md`). In OpenCode, behind a revert across the fold, the session's own `eidnara_search` also answers with the withdrawn preference as a memory of the session it runs in.

**What the person has to do for each row that is not "gone", tried, with the typed lines counted.**

| the row | what the person does | typed lines | what a new session then has |
|---|---|---|---|
| a preference or a decision stands and is served | the README's cure: `/eidnara-memory-mark list WORDS`, `/eidnara-memory-mark mark_stale ID`, and in OpenCode the same line with `--yes` (in Pi Enter in a dialog) | OpenCode 3, Pi 2 and one Enter; 9 (6 and three Enters) for the three rules of a cell | "stands marked": `stale, not in block` in the list, out of the block, not among the search's answers by its matter |
| the same, out of every read | the same with `explicit_reject` | the same count | gone from the block, the search and the list; its text stays in the store, and the same words stated again "are normally kept out" |
| the same, the text out of the store | `list WORDS` for the id, then the README's `eidnara-host workspace erase-record` line from the install directory, twice | 3 (the first run answers `"state":"pending"`, cause `claim_artifacts`, exit 1; the second `"state":"done"`) | gone from the three surfaces |
| the earlier rule stays replaced by a correction that the person withdrew | the README's cure on the correction | OpenCode 3, Pi 2 and one Enter | neither rule: the correction is marked, the earlier rule is on no surface |
| the same | `explicit_reject` on the correction | the same count | neither rule on any surface |
| the same | the earlier rule typed again as a plain sentence, from the person's own memory of its words | 1 | the earlier rule is served, as a new memory with a new id; the correction is off the list (5 of 5 tries, behind a stale mark, behind a reject and with no mark; with no mark it hangs on the reading taking the sentence as a correction) |

Each was tried once in each harness (cures on Pi cells 02, 03, 05, 06, 10 and OpenCode cells 02, 03, 07, 08, 09; `out/cmds/`, `out/tables/*-second.md`). Ahead of any of these the person has to learn that there is something to be rid of: 0 of 74 cell runs told them, and no command lists "what I took back".

**What a pass leaves unestablished.**
- One scripted model. Which sentences become memories, and that a second sentence on a matter replaces the first, is the peer's answer; with a real model each "served" and each "stays replaced" holds where the model reads the sentence so. The cells show what the product does with a reading, not how often a model gives it.
- One run a cell a person, two persons a harness, on one host in one hour; the persons agree in all cells, with one difference of timing (part 1). No rate and no time is claimed.
- Small projects (about 60 memories), a standard installation without ranked search, default settings, `source_capture` and the memory reviewer off, one session at a time, no restart of the daemon between a cell and its look.
- OpenCode's keys were asked of its server in 42 of 44 cell runs and typed at its own terminal in two (`/undo` in cell 21, the list of sessions in cell 23, both of o1 at moment B). Pi's `/fork` went over RPC. The harness's own compaction, `opencode session delete`, Pi's `/clone` and a session deleted in OpenCode while the daemon is down were not walked.
- At moment A in Pi's terminal cells the reading that was under way belonged to the Pi process that typed the rules, which had ended before the terminal opened; the messages were then read anew. In OpenCode the same reading was answered behind the withdrawal and taken.
- The rules are plain sentences of the kind the block takes. Nothing is said of a rule that capture keeps for search alone, of a rule stated by the memory tool, or of the files a message named.
