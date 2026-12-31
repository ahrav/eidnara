OUTSIDE use: the way back from a name that did not take is eight acts a sentence, and until the last one the second person can list the sentence

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h467 (use, ergonomics; statement O2.5), host x86_64. It follows `OUTSIDE-use-name-written-where-it-is-not-read`: a person wrote the name where it is not read, typed one sentence about herself, and the sentence became the project's. This run walks the README's means to undo that for one sentence, in Pi 1.10.0 over its RPC mode with a scripted model, for the forms `project-file` and `json-beside-jsonc`, each once. The run: `cd packages/e2e-tests && TMPDIR=<short dir> H467_REPAIR=1 H467_ONLY=project-file,json-beside-jsonc H467_OUT=<file>.md bun scripts/outside-h467-name-slips.ts`, on the build of the seat's branch (head `9770a343a0`, whose prototype changes nothing of the marks, the list or capture); the record is `~/research/outside/repair1/walk.md`, on the branch as `outside-h467/runs/way-back/walk.md`. Both forms gave the same rows.

**The acts and the words** (form `project-file`, the sentence `Answer me in short plain sentences without emoji, marked zq13mk.`):

| Act | What she does | What she reads |
| --- | --- | --- |
| 1 | writes `"principal": "mirel"` into the user's `eidnara.jsonc` | |
| 2 | starts Pi anew | nothing at the start |
| 3 | `/eidnara-status` | `Name: mirel (from <file>, read at Dec 31, 2026, 7:19 PM)` and, under Memory: `2 messages from sessions here with no name set ("principal" in your eidnara.jsonc) still wait to be read for memory, the oldest since Dec 31, 2026, 7:19 PM. A long one counts as several. A session with a name does not read them. To have them read, take the name out, restart and open a session here; what comes of them is kept for the project.` |
| 4 | `/eidnara-memory-mark list` | `This session reads as "mirel": 0 of them are kept under that name, 1 for the project.` and `block, the project's: User stated: Answer me in short plain sentences without emoji, marked zq13mk.` |
| 5 | `/eidnara-memory-mark mark_stale mem_631ca33d1f300a56330075807cf487a7` | a question: `mark_stale on mem_631c... changes what is served (active -> stale): - auto_inject: visible -> hidden - auto_search: visible -> hidden - explicit_search: visible -> labeled` and `This memory is kept for the project and not under the name "mirel": a mark on it holds for every session of this project, whatever name it has.` |
| 6 | the same line with `--yes` | nothing in RPC mode |
| 7 | types the sentence once more | her list: `2 memories ... 1 of them are kept under that name, 1 for the project.`, `block, yours: User stated: ... zq13mk.` and `stale, not in block, the project's: User stated: ... zq13mk.` |
| 8 | `/eidnara-memory-mark explicit_reject mem_631c... --yes` | her list: `1 memory ... 1 of them are kept under that name, 0 for the project.` |

**What the other readers hold at each state** (lines with the marker):

| State | A route of `bren` reads | bren's next block | bren's list | A no-name session's block | A no-name session's list |
| --- | --- | --- | --- | --- | --- |
| Behind the slip (finding 1) | 1 row, `visible` | 1 line `User stated:` | not read | 1 line | not read |
| Behind acts 1 to 7 | 1 row, `labeled` | 0 lines | 1 line: `stale, not in block, the project's: User stated: Answer me in short plain sentences without emoji, marked zq13mk.` | 0 lines | 1 line: `stale, not in block: User stated: ...` |
| Behind act 8 | 0 rows | 0 lines | 0 lines (`... has no memory to list`) | 0 lines | 0 lines |

So for the first sentence the way back is 8 acts: 2 outside the session and 6 typed lines in it (status, list, mark, the mark with `--yes`, the sentence, the reject). Each further sentence costs 4 typed lines (the mark, its `--yes`, the sentence, the reject). Between act 6 and act 8 the sentence has left every block and still stands in the second person's list, and by the question's own words in her explicit search (`explicit_search: visible -> labeled`). Behind act 8 the text is in no reader's list; the list's footer says "Its text stays in the store; the README's section "Erasing one memory" says how to take the text out", which is an operator's command with the object's id (`eidnara-host workspace erase-record`), not walked here.

**What the product does well here.** The list calls the sentence `the project's`, the mark asks before it changes everybody's block and says why, the sentence said again is kept as `yours` beside the stale copy and not dropped as a duplicate (1 of 1, both forms), and the status counts what still waits from the session with no name.

**Where the path wastes a step or misleads.**

1. No act moves the sentence from the project's shelf to hers. The seats h405 and h424 found that for the agent's note and prototyped a move; for a typed sentence that landed on the project's shelf by a slip the only road is mark, say again, reject: 4 typed lines a sentence, and a person who typed twenty sentences before she looked at `Name: none` types 80 lines.
2. Nothing in acts 4 to 7 says that the stale copy stays in the other people's lists. The mark's question says `explicit_search: visible -> labeled`; `explicit_reject` is offered in the list's footer as "Hide one from every list and every search", with no word that it is the step that ends what a slip began.
3. The status's advice for the 2 messages that still wait is the slip again, on purpose: "take the name out, restart and open a session here; what comes of them is kept for the project." For a person who has just put the name in so that her statements are hers, the line offers no way to have the waiting ones read for her, and no word that `/eidnara-memory-mark drop-waiting` drops them. (Which two messages waited I did not follow: the walk typed two command lines behind the sentence in the session with no name.)

**What I would change.** One act for the person who has just named herself: in the list of a session whose name is newer than a memory of the project that her own session stated, offer "this was stated in a session of yours before a name was in force: keep it for you alone", which makes the retirement of the project's copy and the insert of her own one commit (the shape of h424's `OUTSIDE-explore-move-in-one-commit`). Short of that, three sentences: in the mark's question, that the stale copy stays listed for everybody until `explicit_reject`; in the status's line on waiting messages, the two choices (drop them, or have them read for the project); in the README's paragraph on the name, the way back as it stands.

**Limits.** Two forms, one run each, one sentence; a scripted extractor; Pi alone; RPC mode (the answer to `--yes` was not shown there, and the state behind it was read from the list and the store). `eidnara_search` was not asked; the statement on the search is the mark's own.
