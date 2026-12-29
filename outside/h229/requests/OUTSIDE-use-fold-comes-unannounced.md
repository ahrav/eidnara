OUTSIDE use: a fold comes with no word to the person, earlier than the README's one figure reads, and the one line that is always on screen says "on" in every state

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h229 (use, usability). The cells are Pi × history editing and OpenCode × history editing, as shipped (`pi-ship`, `oc-ship` of `OUTSIDE-use-matrix-2` and `-3`): the default branch at `0ecf6da830e4`, installed by the README's Install block, a summarizer model named at setup, a scripted model that counts four bytes a token. The lead's cell asks that "the fold is confirmed before history moves". The product confirms it (a summary that did not pass its check moved nothing in 26 turns, `pi-badsum`, `oc-badsum`). What the person at the terminal can know of it is this finding.

**1. Nothing is said at a fold.** Pi, 8 turns of 48 KB: the first summary stood in the request of turn 6 (13 messages before, 10 in that request), and two more summaries were made by turn 8. Notices to the person in those 8 turns: 0. Dialogs: 0. OpenCode, 9 turns, first summary in the request of turn 7: toasts 0. The README promises none; it says only that "Earlier turns of a long session are folded into a summarized history" (L126) and, of a summary, "A summary can be wrong, and you cannot change one" (L138). A person who wants to see that it happened has:

- Pi's footer, which read `eidnara: 66.3K (44%) · on` at turn 5, `eidnara: -- (--) · on` at turn 6 and `eidnara: 78.6K (52%) · on` at turn 7;
- `/eidnara-status`, which in Pi read `Boundary: present`, `Coverage ordinal: 5`, `HistorySegments: 3`, and in OpenCode also `Firings 4, published 3, superseded before activation 0` and `Publish to activation: max 5.6s over 2 (2.4s, 5.6s), 0 pending`. None of `Boundary`, `Coverage ordinal`, `HistorySegments`, `Firings` or `published` stands in `README.md` or in the CLI's README.

**2. When it comes.** The README's one figure for it is L133-134: the summaries may take "15 percent of what a session may fill before Eidnara folds it, some 19,500 tokens of a window of 200,000", which reads as: a session fills 130,000 tokens before Eidnara folds it. In the run the summarizer was first asked when Pi's footer read 66.3K (44 %) of 150k usable, and the next request already went out without the first five messages; in OpenCode the first summary came behind a request of 298,605 bytes, and the status after two folds read `Usage: 62,417 / 150,000 tokens`. So history moved at about half of what the sentence leads a reader to expect. (The count is the product's own, the footer's; my script's count of the same request was 54K.)

**3. The footer says "on" in every state.** Pi's footer is the one line of Eidnara's that is always on screen. What it read, by cell:

| Cell | The footer |
|---|---|
| as shipped | `eidnara: 0 (0%)`, then `· off` for the first seconds of a first start, then `eidnara: 4.4K (3%) · on` |
| `memory.auto_capture: false` | `eidnara: 4.4K (3%) · on` |
| `memory.auto_inject.enabled: false` | `eidnara: 4.4K (3%) · on` |
| `compaction.enabled: false` | `eidnara: 4K (3%) · on`, and on to `eidnara: 176.9K (118%) · on` while Pi compacted by itself |
| Pi 1.8.0, where nothing folds | `eidnara: 4.4K (3%) · on`, and on to `eidnara: 202K (135%) · on` |
| `memory.enabled: false` | `Memory is off (memory.enabled = false in your own file …), and nothing you say in this session is stored as a memory while it is off.` |
| no summarizer model | `Memory waits for a model: run eidnara setup`, by turns with `eidnara: 4K (3%) · off` |
| `history_summarizer.disable: true` | `history_summarizer.disable is true: no memory is taken from new messages`, by turns with `eidnara: 4K (3%) · off` |

So `· on` stood in 4 of 4 cells in which one of the four capabilities did not run, and the percent went past 100 in the two cells in which Eidnara did not keep the window. Three states have a footer of their own in plain words, which is good. No README says what the number, the percent or `· on` stand for (I searched both READMEs for "footer", "status line" and "eidnara: ").

**The counts.** Notices at a fold: 0 in 17 turns of two harnesses with 5 summaries made. Fields of the status that tell of a fold and that a README explains: 0 of 5. Cells with a capability off in which the footer read `· on`: 4 of 4.

**Where it stands.** The footer: `packages/pi-plugin/src/status-line.ts` (the status that Pi shows through `setStatus`); the status dialog: `packages/pi-plugin/src/dialogs/status-dialog.ts`; OpenCode's status and sidebar: `packages/opencode-plugin/src/tui/`. The README: L126-160 (Context management), L133-134.

**What I would change.** (1) One sentence in the README on when: in the footer's own unit ("Eidnara begins to summarize at about N percent of the usable window, and the request changes with the next message"). (2) One mark at a fold where the person looks: the footer for one turn (`folded 1-5`), or a line in the status in plain words ("3 summaries stand for messages 1 to 12"). (3) A key to the footer in the README: what is counted, of what the percent is, and what `on` and `off` say; and a footer that does not read `· on` with a percent over 100 where Eidnara does not keep the window. (4) In the generated table, the cell of history editing can say how a person sees it.

**Limits.** One run a harness as shipped, with turns of 48 KB and a scripted summarizer that answers in under a second; with a real model a summary takes longer, and the turn of the fold moves. OpenCode's sidebar was not seen (no terminal attached). The footer was read from Pi's RPC mode (`setStatus`), not from a screen.
