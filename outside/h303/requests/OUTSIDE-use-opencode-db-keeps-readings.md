OUTSIDE use: OpenCode's database keeps Eidnara's readings for memory behind every way of forgetting but one, and the README names it in one section and gives no cure

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h303 (use, ergonomics), build `a611e993f0d347baeceb130422e80298c72ca9e1` (default branch, read 00:21 UTC 30 December), README install, OpenCode 1.19.6, x86_64, scripted model. Person `o2` of the rig (no look between the ways).

**What I saw.** Five OpenCode sessions, four marked sentences each (`qvx21zed` .. `qvx40zed`), each read for memory. Then, as the README words them: `/eidnara-memory-mark drop-waiting`, `mark_stale`, `explicit_reject`, `quarantine`, `eidnara-host workspace erase-record` (state `done`), every one of the five sessions deleted in OpenCode (the server's `DELETE /session/:id`, 200 each), `eidnara-host workspace delete-memory` (state `done`). Eidnara's own stores then hold no sentence as text (kernel store: ids alone; Memory Store: 0 occurrences). OpenCode's `~/.local/share/opencode/opencode.db` holds all twenty:

```
$ bun rig/tables.ts o2 opencode qvx25zed          # live rows, every table and column
total rows that hold qvx25zed: 0; tables: 20
$ grep -a -o 'qvx[0-9][0-9]zed' opencode.db | wc -l
624
$ cat opencode.db opencode.db-wal | grep -a -o 'qvx[0-9][0-9]zed' | sort -u | wc -l
20
$ strings -a opencode.db | grep -c 'qvx[0-9][0-9]zed'
100
pragma secure_delete = 0, auto_vacuum = 0, freelist_count = 1164 of page_count 1472
```

For the erased sentence (`qvx25zed`), counted behind the erase and the delete of all five sessions and ahead of the project's delete: 33 whole copies in `opencode.db` (5 more in `-wal`). By the 70 bytes in front of each: 16 stand as `\nUser stated: In this project …` (a memory that a reading was given to compare), 16 as `"quote":"In this project …` (a reading's answer), 1 as the typed message (`"type":"text","text":"In this project …`). So 32 of 33 are copies that Eidnara's plugin made, not the person's transcript. The two sentences that were dropped while they waited and never became a memory stand there too (`qvx39zed` 3 occurrences, `qvx40zed` 10).

With OpenCode closed, `PRAGMA wal_checkpoint(TRUNCATE); VACUUM;` on that file (bun:sqlite) left 0 occurrences, the file went from 6,029,312 to 1,212,416 bytes, the `-wal` was gone, and `opencode session list` answered as before.

**Where it stands.** `packages/opencode-plugin/src/hooks/context/memory-capture-native.ts` runs each reading in a child session of OpenCode's (`createChildSession`, `deleteChildSession` in `hooks/context/child-session-spawn.ts`, lines 39 and 94). OpenCode stores the child's prompt (the message and every existing memory) and its answer in `opencode.db`, and the delete frees the pages without clearing them.

**What the README says.** `opencode.db` is named once (line 1348, "Removing what Eidnara stored"): it "can keep Eidnara's extraction prompts, including your message and any memories it was compared with, even after the sessions and Eidnara's files are removed". No way to clear it follows. The sections a person reads for the narrower ways do not name it: "Erasing one memory" lists what an erase does not reach (the stored history and prompt text of sessions, a cited source message, a page that an earlier build freed) and says "on OpenCode deleting that session removes that history"; "Deleting one project's memory", the `explicit_reject` answer, the drop's answer ("until you delete the session in OpenCode") and the sentence on a deleted OpenCode session ("removes its session rows from Eidnara's Memory Store") are silent on it as well. The statement this bet is dealt for (O3.5) is about every copy that the product made; these are such copies.

**What I would change.** (1) The README owes, in "Erasing one memory" and by reference in the other four places: "In OpenCode each reading of your messages for memory ran in a session of OpenCode's own that Eidnara deleted. OpenCode's `opencode/opencode.db` under the data home keeps its text, your message, every memory it was compared with and its answer, in pages that a delete frees and does not clear. No command of Eidnara's reaches them. With OpenCode closed, `sqlite3 ~/.local/share/opencode/opencode.db 'PRAGMA wal_checkpoint(TRUNCATE); VACUUM;'` clears them." (2) In the product: have the erase, the project's delete and `/eidnara-forget`'s OpenCode counterpart say this line on standard error beside "what an erase leaves", or keep the reading out of OpenCode's store (a provider call of the plugin's own in place of a child session).

**Limits.** One run a cell, one person, a scripted extractor that quotes whole sentences; counts are of this run. The same was seen on `o1` and `o3` at every scan (place "opencode data"). Pi showed no counterpart: behind the same ways and `/eidnara-forget` of all five sessions, `~/.pi` held 0 occurrences.
