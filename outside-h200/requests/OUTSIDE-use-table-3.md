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

**Added 15:41 UTC: the five roads of part 1 with `source_capture.enabled` turned on** (data root `r6`, the daemon's user file `{"source_capture":{"enabled":true}}`, the fill of part 1, then the 12 erases (12 of 12 `{"joined":[],"state":"done"}`, exit 0), the OpenCode session's delete and the removal of Pi's session file; scans `~/research/outside/evidence/scans/s0.json` and `s2-deleted.json`).

- One more place: `eidnara/context/kernel/artifacts/objects/`, one file a typed message of the user (roads A, B and E; a file's line and a tool's output make none). K5, N and H stand in 18 such files, 9 a harness, 1 copy each. K1 to K4: 0 copies in any of the 37 object files, so the redaction holds in this copy as well.
- Behind the erases and both deletes all 18 files stand, OpenCode's 9 among them. So with this switch on, OpenCode's session delete no longer takes a typed line out of Eidnara's store: the README's sentence "on OpenCode deleting that session removes that history" holds for `tags` (0 rows behind the delete here too) and not for the source's copy, which the paragraph names one clause earlier for the erase alone ("a source message that the memory cites, which is stored only where source capture or memory review was turned on"). A typed message that no memory cites (road A) has such a file as well.
- The cure for these files: none short of the whole store, in both harnesses; seat h187's `OUTSIDE-use-source-store-30-days` has the store's own retention. I ran no day here.

**Added 15:48 UTC: a pasted log of 21,040 bytes in one typed message** (road L, data root `r8`, `~/research/outside/lab/steps/l10-log.ts`, `plan.ts` `pastedLog`; one session a harness; scan `evidence/scans/L0.json`). K2 to K5, N and H stand on lines of their own; K1 stands so that byte 16,384 of the message falls in its middle, where the plugins cut a long message into pieces for the capture queue.

- K1 to K4: 0 bytes in the kernel store, `store.db` and their logs, and 0 bytes of either half of K1 there. The 4 extraction requests held 0 copies of either half of K1 and 4 `<AWS_ACCESS_KEY_ID_REDACTED>` marks. The tip is right here: a key that the cut runs through is taken out of every piece.
- K5, N and H: 1 live row of `tags` each, in each harness, as on road A.
- The harness's own copies: Pi's session file 1 a value; OpenCode's `part` and `event` 1 row each.
- Told: nothing, as on every other road.

**Added 15:57 UTC: the agent's memory tool** (road M, data root `r11`, `~/research/outside/lab/steps/r10-remember.ts`; "Remember this for the project: use <value> for the artifact upload."; the scripted model calls `eidnara_memory` with `action: create`; seven values in one session a harness; scans `evidence/scans/M0.json`, `M1-erased-one.json`).

- 14 of 14 writes answered the agent `"outcome":"applied"`, `"served":"search_only"`, "Stored for search. ...". For the 8 writes with a key of K1 to K4 what is stored is `use <AWS_ACCESS_KEY_ID_REDACTED> for the artifact upload.` (and the three other marks); 0 bytes of the keys in the kernel store and `store.db`. The tool's answer has no word of the mark, so neither the agent nor the person learns that what was "remembered" has a hole (this belongs with `~/requests/OUTSIDE-use-redacted-rule-served-unsaid.md`).
- K5, N and H: 1 live row in the kernel store and 1 in `tags` a value. The list shows each as "not in block (written with the memory tool; a search finds it): use ..." and finds them by words (`list Quandtborg`: 4 of 14).
- Later sessions (one a harness): 0 of 3 conversation requests hold a value (such a memory has no line in the block) and 2 of 2 extraction requests hold K5, N and H of both harnesses: a memory kept "for search alone" is sent to the model that reads the person's messages at every later turn, as a stale rule is (`~/requests/OUTSIDE-use-stale-rule-still-sent-to-model.md`).
- The erase works on it as on a rule: `{"joined":[],"state":"done"}`, exit 0, the kernel store's row and its log at 0 behind it; the `tags` row of the session stays, as on every road.
