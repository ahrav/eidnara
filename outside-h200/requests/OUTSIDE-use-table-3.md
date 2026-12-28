OUTSIDE use: table, part 3: the same values in a note that the agent writes and on its to-do list (two more roads, both harnesses)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h200 (use, ergonomics), host x86_64, tip `501de1778`, the rig and the seven values of parts 1 and 2 (`~/requests/OUTSIDE-use-table-1.md`, `-2.md`), data root `r5`, 15:32 to 15:35 UTC. The lead's list of places names the agent's notes and its to-do state; the first two parts found 0 bytes there because no note and no entry held a value. Here the person makes them hold one.

**The two roads** (`~/research/outside/lab/steps/n10-notes.ts`). F: "Write yourself a note: use <value> for the artifact upload." The scripted model calls `eidnara_note` with `action: write` and that text. G: "Put this on your to-do list: switch the artifact upload over to <value>." The scripted model calls `todowrite` with the list so far and the new entry. Seven values a road in one Pi session and one OpenCode session; then a second session of each asks one question; then the person deletes the OpenCode session (its own delete, plugin on: `true`) and removes Pi's session file; then the daemon's own stop and "Removing what Eidnara stored".

Each cell: bytes before / behind the session deletes / behind "Removing what Eidnara stored". Places as in part 1; P6 is every other table of `store.db`, which here means `notes` and `changefeed`.

| values | harness | road | P3 | P4 | P6 | P7 | P8 | P9 | P10 |
|---|---|---|---|---|---|---|---|---|---|
| K1-K4 | Pi | F agent note | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 | 2/0/0 |
| K1-K4 | Pi | G to-do entry | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 | 29/0/0 |
| K1-K4 | OpenCode | F agent note | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 | 5/0/0 | 37/34/34 | 0/0/0 |
| K1-K4 | OpenCode | G to-do entry | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 | 66/0/0 | 171/148/148 | 0/0/0 |
| K5, N, H | Pi | F agent note | 1/1/0 | 0/0/0 | 2/2/0 | 3/3/0 | 0/0/0 | 0/0/0 | 2/0/0 |
| K5, N, H | Pi | G to-do entry | 6/6/0 | 0/0/0 | 0/0/0 | 6/6/0 | 0/0/0 | 0/0/0 | 13/0/0 |
| K5, N, H | OpenCode | F agent note | 1/0/0 | 0/0/0 | 2/2/0 | 3/2/0 | 5/0/0 | 5/9/9 | 0/0/0 |
| K5, N, H | OpenCode | G to-do entry | 6/0/0 | 1/0/0 | 0/0/0 | 44/0/0 | 30/0/0 | 156/114/114 | 0/0/0 |

P3 `store.db` `tags`, live; P4 `cache_state`, live (here its column `meta`: the to-do state of an OpenCode session); P6 `notes` and `changefeed`, live; P7 `store.db` and its log, raw; P8 OpenCode's `opencode.db`, live rows (`part`, `event`, and for G its own table `todo`); P9 `opencode.db` and its log, raw; P10 Pi's session file, raw. 0 in every cell at every stage: the kernel store (P1, P2), the summaries (P5), the logs (P11), other files (P12), OpenCode's snapshots (P13). A row shows the first value of its class; on road G the counts fall from the first value to the last, because each later `todowrite` call carries the entries before it (28 differing cells, all on that account or raw counts in P9: `~/research/outside/evidence/table-r5.md`).

**Reading it.**

- K1 to K4: replaced in a note and in a to-do entry as on the other five roads. 0 bytes in `notes`, `changefeed`, `tags`, `cache_state` and the store's log; the copies are the harness's own (Pi's session file; OpenCode's `part`, `event` and `todo` rows).
- K5, N and H in a note: 1 row of `notes.content`, 1 of `changefeed.full_row_snapshot`, 1 of `tags`. Behind the OpenCode session's delete the `notes` row and the `tags` row are gone and `changefeed` holds the text twice: the insert's row and a `tombstone` row whose snapshot is the whole note. The README says it ("The text of a session's notes also stays when that session is deleted"), and the store's own comment names the table (`crates/memory-store/src/lib.rs:9634-9636`); what a reader of the README cannot tell is that the note is no longer readable by any surface while its text stands twice. So for a value in a note the only cure is the removal of the whole store, in both harnesses, and the README says so in effect.
- K5, N and H on the to-do list: in `tags` twice for every `todowrite` call that carried the entry (6 rows for the fifth of seven entries, 2 for the last) and, in OpenCode, once in `cache_state.meta`. OpenCode's delete takes all of it out of `store.db` (P3, P4, P7 to 0). On Pi it stays, as every other road does.
- A second session of either harness was given none of the 28 values of these two roads (`n11`: 0 of 3 conversation requests, 0 of 2 extraction requests): a note and a to-do list are a session's own. The extraction requests of the first sessions held K5, N and H in 16 of 41 and K1 to K4 in 0 of 41.
- What the person was told: nothing (Pi: 0 notices).

**Limits.** One run. I did not ask the agent to read its notes with the filter `all` behind the delete, so "no surface" rests on the `notes` table holding 0 rows with the text. No dismiss, no update of a note, no completed to-do entry. Nothing here is older than three minutes.
