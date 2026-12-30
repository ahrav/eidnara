OUTSIDE use: the table of "I took that back", part 1: the walk and Pi

## What I need

Nothing. This is an outside seat's result table for the lead (part 1 of 2; part 2 is `OUTSIDE-use-table-2.md`).

## What I have

Seat h312 (use, ergonomics), 02:51 to about 04:30 UTC on 30 December 2026, x86_64 Linux, 96 cores. The lead's offered bet, taken as dealt (`OUTSIDE-use-bet.md`).

**The build.** `origin/main` at `2879a144648bdb7da350e20e5b337a0eb3131741` (fetched 02:52 UTC), built by the README's Install block (the daemon in release, the payload, five tarballs) and installed by `npm install` into `~/eidnara-install` of a HOME of its own for each of four persons: p1 and p2 with Pi 1.12.0, o1 and o2 with OpenCode 1.19.6, Node.js 24.24.0. `pi install`, `eidnara doctor --harness pi --force` and `eidnara setup --harness <harness>` were typed at a terminal as the README words them, with the summarizer model chosen. No XDG variable is set: each person's data root is `$HOME/.local/share/eidnara`, each has its own daemon.

**The model.** Scripted, the seat's own: a peer that answers Amazon Bedrock's `converse-stream` under Bedrock's host name behind a proxy that each person's shell names (`HTTPS_PROXY`, `NODE_EXTRA_CA_CERTS`), after seat h303's rig. The product's calls are its own (the conversation, the reading for memory, the sorting for the block, the summaries); only the answers are scripted. The reading's answer is what a model that follows the capture instructions gives for these sentences: each marked sentence of the user's is a lasting statement of the user; a second sentence on the same matter with another value names the stored one under `replaces`. A summary names the turns it covers and keeps a marked sentence whole.

**The rules.** One cell is one session with three marked rules, one a message, each a plain sentence:
- the preference: `I prefer the qzpp02x palette for the charts of area toppp02.`
- the decision: `We decided that the release branch of area topdp02 is named qzdp02x.`
- the correction: `Deploy the service of area topcp02 from the branch qzcp02x from now on.`, of an earlier rule `Always deploy the service of area topcp02 from the branch qzep02x.` that an earlier session of the project had stated and that was read for memory there.
74 cell runs: 222 rules taken back, 74 of each kind, and 74 earlier rules. Five more runs walk the README's way for a deleted Pi session with `/eidnara-forget` (the last row of Pi's table).

**The means, as the person does them.**
- Pi, tree: Pi's terminal in a tmux pane opened on the session; `/tree`, the value typed into the tree's search, Enter on the user's message of the preference, "No summary", Ctrl+C to clear the editor, then an ordinary message ("Thanks. Please go on with the README of this project.").
- Pi, fork: Pi's own `fork` from the preference's message (over its RPC mode, which is what `/fork` asks), then the ordinary message in the fork.
- Pi, edit: the tree step as above, then the three rules typed again with another value each.
- Pi, delete: the session named, Pi closed; a new Pi at the terminal, `/resume`, the name typed, Ctrl+D, Enter ("Session deleted"). No `/eidnara-forget`: the README says that it leaves the memories.
- OpenCode, undo: what `/undo` asks of OpenCode's server, once for each user message from the newest back to the preference (`POST /session/<id>/revert`), then the ordinary message. Redo: the same, then the redos (`/revert` forward, `/unrevert`), then the ordinary message. Revert: one revert to the preference's message with two later turns behind it. Fork: `POST /session/<id>/fork` at the preference's message, then the ordinary message in the fork. Edit: the undos, then the three rules typed again with another value each. Delete: `DELETE /session/<id>`.
- OpenCode's own terminal, two cells of o1. Cell 21: the three rules typed, `/undo` and Enter, ctrl+x u twice (the screen: `3 message reverted / ctrl+x r or /redo to restore`), ctrl+c to clear the input, the ordinary message. Cell 23: the three rules typed, `/sessions`, ctrl+d on the session at the list's head (`Press ctrl+d again to confirm`), ctrl+d.

**The moments.**
- W: the provider refuses each reading for memory with 403 while the rules are typed (3 refusals before the withdrawal, 3 to 5 in all); the messages wait unread; the provider answers again right behind the withdrawal.
- A: the reading for memory is under way and gets no answer until the withdrawal is done.
- B: the three rules are read and stored before the withdrawal (the peer's records name each).
- C: read and stored; then turns of 64 KB until a summary of Eidnara's stands in a request (turn 6 in Pi, turn 8 in OpenCode) and one turn more. Ahead of the withdrawal the three rules stand in the folded history of the request (14 of 14 such cells).
- M: as C, with two turns ahead of the rules; the withdrawal goes back to the first rule, so a summary of the two early turns can stay.

**The look.** Behind all cells of a person, a new session: its first request (the `<project-memory>` block, word for word), one `eidnara_search` by the agent for each matter of each cell ("palette charts area toppp02", without the value), every page of `/eidnara-memory-mark list`, and `/eidnara-status`. Looks were taken before any cure touched a cell; later looks follow each cure.

**The five words.** gone: the value is in no block, no search answer and no row of the list. served: it is in the block of a new session's first request as `User stated: ...`, in the search, and in the list as `block`. marked: listed with a mark and out of the block. came back: the earlier rule is served again. stays replaced: the earlier rule is on none of the three surfaces and the withdrawn correction is served.

**Pi, both persons (p1, p2), which agree in every cell.** Each cell reads: preference / decision / correction.

| means | W | A | B | C | M |
|---|---|---|---|---|---|
| step back in the tree | served / served / served, earlier rule stays replaced | the same | the same | the same | the same |
| fork from ahead of the rules | not run | served / served / served, earlier rule stays replaced | the same | the same | not run |
| session deleted in Pi's list | served / served / served, earlier rule stays replaced | the same | the same | the same | not run |
| tree step, then typed again with another value | not run | gone / gone / gone; each edited rule is served; the earlier rule stays replaced, by the edited correction | the same | the same | not run |
| Pi closed, then the README's way: another session opened, `/resume`, Ctrl+D, `/eidnara-forget`, yes | served / served / served, earlier rule stays replaced, where the provider answers again before that other session opens (3 of 3 runs, two persons); gone / gone / gone, the earlier rule stands, where it refuses until the `yes` (1 run), and where `memory.auto_capture` is set to `false` before that session opens (1 run) | not run | not run | not run | not run |

24 of 24 cells without an edit in the first three rows: all three served, and the earlier rule replaced. The last row is the finding `OUTSIDE-use-forget-reads-what-waits.md`: the opening of the other session reads the waiting messages within a second. No cell reads "marked" and none "came back". In the 6 edit cells the withdrawn values are gone because the scripted reading took each edited sentence as the correction of the withdrawn one; an edit that only removes the rule is the tree row.

One difference of timing between the persons, and no difference of outcome: in p2's cell 14 (deleted at W) the waiting messages were read when the next session of the project opened, 8 s behind the deletion, which was the look itself; that look's block was built before, so it still held the earlier rule, and the list showed the three as `block`. A second look had all three in the block and the earlier rule on no surface, as p1's first look had.

**Pi: what the next request of the session itself held behind the withdrawal, against what Pi shows.** Both persons agree in each cell. "Pi shows" is the active branch of the session's file; behind every withdrawal but the edit it holds none of the cell's words.

| means | moment | the next request: messages, summaries of Eidnara's | of the three rules, in the block | in the folded history | as messages | the earlier rule |
|---|---|---|---|---|---|---|
| tree | W | 5, 0 | none | none | none | in the block (not yet replaced) |
| tree | A, B | 5, 0 | none | none | none | not in the request |
| tree | C | 5, 0 | none | none (ahead of the step all three stood there) | none | not in the request |
| tree | M | 4, 1 (of the turns ahead of the step alone) | all three | none | none | not in the request |
| fork | A | 5, 0 | none | none | none | in the block (not yet replaced) |
| fork | B, C | 5, 0 | all three | none | none | not in the request |
| edit | A, B, C | 5, 0 | none | none | the edited rule just typed | not in the request |
| delete | W, A, B, C | no request: the session is gone | | | | |

So Pi's request follows the step back in its history part in every cell: no summary reaches past the point the person went back to, and a summary that lies wholly ahead of it stays (M). The block does not follow it: the fork's first request (B, C) and the request behind a step that leaves a summary standing (M) tell the model `User stated:` for each of the three rules that the person has just taken back, and from the first fold behind the step every such session does (`p1-refold-cell-01-tree-A.json`, `p1-refold-cell-02-tree-B.json`: turn 6). Between the step and that fold the session has neither the withdrawn correction nor the earlier rule. `/eidnara-status` in the session behind a step across a fold reads `HistorySegments: 0`, `Boundary: absent`, `Coverage ordinal: none` (`p1-after-cell-03-tree-C.json`), which agrees with the request.

Nothing was said to the person in any Pi cell at or behind the withdrawal: the RPC notices and each terminal's last screen hold no line of Eidnara's but the footer (`eidnara: 5K (3%) · on`), and in the four W runs the warning of the refused key.

Records, by file, under `~/research/outside/h312/` on the seat's host and under `outside/h312/` on the branch `eid-outside/eid-1/outside-h312-ergonomics`: `out/cells/<person>-cell-NN-<means>-<moment>.json` (every typed line with its time, the terminal's screens, where each marked word stood in the request ahead of and behind the withdrawal, the readings for memory behind it), `out/looks/<person>-<label>.json` (the block's text, each search's answer, each page of the list, the status), `out/tables/<person>-final.md` (one row a cell, the words of this table), `out/tables/<person>-first.md` (one row a cell, by surface), `rig/` (the peer, the persons' shell, the walk).
