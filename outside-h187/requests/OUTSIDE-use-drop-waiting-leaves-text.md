OUTSIDE use: "dropped" by drop-waiting, and the typed words still stand in the store

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h187 (use, ergonomics), host x86_64, build of the default branch's tip `33c196b29` (the daemon is the tree's `direct_host_fixture` of that commit, the harness is the real OpenCode 1.19.6 with the built `@eidnara/opencode` plugin, the models are the e2e package's scripted loopback peers; my proxy stood in the way of every outside call and its log shows none answered from outside).

**What a person is told.** A person who typed something that still waits for capture, and who wants it out, finds one command for it. The README (section "What a fresh install does") says: "`/eidnara-memory-mark drop-waiting` drops them unread". The command's own words on this build, word for word:

```
Eidnara Memory: Confirmation Needed

Drop 4 messages of this project in OpenCode ("/data/tsw/tmp/h187.vKv03H/pa") that wait to be read for memory? A long one counts as several. One that a model gives back before you answer is dropped as well. Capture makes no memory of them, also when a session of theirs is opened again within 30 days. A fork that you made of it can offer them again, and so can the session itself where you delete it and bring it back.

Nothing was dropped. To drop them, run:
/eidnara-memory-mark drop-waiting up-to-75-1e36f65e4524e3ce --yes
```

and behind the line that ends in `--yes`:

```
Eidnara Memory: Dropped

4 messages of this project in OpenCode ("/data/tsw/tmp/h187.vKv03H/pa") dropped. A long one counts as several. Capture makes no memory of them, also when a session of theirs is opened again within 30 days. [...]

A message that was already on its way to a model is not stopped. The drop changes no setting: what Eidnara takes in from now on, also a message that you typed a moment ago, goes the way it went before.

OpenCode still has its sessions: one that you open again sends its history to the model that you then use.
```

`/eidnara-status` before: "4 messages wait to be read for memory, the oldest since Dec 7, 2026, 9:44 AM. A long one counts as several." After: the sentence is gone. A second `drop-waiting` answers "Nothing Waits". Every surface says the messages are dropped. The only place the words are said to remain is OpenCode's own sessions. (The README's section "Erasing one memory", l.1223-1225, does say of a memory's text that a session "that typed the text or was shown it keeps it in its stored history; on OpenCode deleting that session removes that history; on Pi no command removes it short of deleting the store". Nothing at the drop, and nothing in the README's paragraph on the drop, points a person there.)

**What the disk holds.** The two typed messages that waited hold the made-up words `h187waitoc000` and `h187waitoc001`. A raw scan of the data root for `h187waitoc` (`~/research/outside/tools/wordscan.sh`, plain bytes, every file under `eidnara/`):

| moment | occurrences in `eidnara/context/store.db` | where |
|---|---|---|
| before the drop (stopped copy, stamps set back 21 days, daemon started again, about 90 s of its maintenance) | 4 | 2 live rows of `memory_capture_jobs.text`, 2 live rows of `tags.source_bytes` |
| behind "4 messages ... dropped", daemon running | 4 | 0 live rows of `memory_capture_jobs` (the four rows read `text=''`, `last_error='dropped_by_user'`), 2 live rows of `tags.source_bytes` (session `ses_d43f64273f...`, kind `message`), and 2 copies in pages 381 and 443 of the database file, the queue's pages as they stood before the drop: the write-ahead log held their new content and had not been written back |
| the same on a second copy (`r16`), then the daemon stopped by its own shutdown | 2 | the 2 live rows of `tags.source_bytes` (page 430, `tags`, by `dbstat`); the stop wrote the log back and the two old pages went |

So the drop took the count of copies of the typed words in Eidnara's own store from 4 to 4 while the daemon ran, and to 2 once it was stopped. The two that stay for good are the session's stored messages (`tags`), which the Memory Store keeps where Eidnara manages the context window. (Corrected at 10:30 UTC: my first text of this finding took the two copies in pages 381 and 443 for a remainder inside the page; a stopped copy shows that they are the database file's pages from before the drop, which last until the log is next written back. A session delete and an erase force that write-back; a drop does not.) Commands (the snapshot is a copy of the running root's `eidnara/`):

```
tools/wordscan.sh  $S/snap/r5-dropped          -> h187waitoc total=4 eidnara/context/store.db=4
bun tools/tablescan.ts .../store.db            -> tags (101 rows): ... h187waitoc=2 ; memory_capture_jobs (71 rows): h187waitpi=2   (no h187waitoc)
tools/pages.sh .../store.db h187waitoc + sqlite3 dbstat -> pages 381, 443: memory_capture_jobs leaf; page 430 (2 hits): tags leaf
r16, stopped: grep -a -o "h187waitoc00[01]" store.db | wc -l -> 2 ; both at page 430, tags leaf
```

The evidence files are `~/research/outside/evidence/r5-dropped.wordscan.txt` and `r5-dropped.tablescan.txt`; the lab step is `~/research/outside/lab/steps/e01-drop.ts`.

**What ends the remaining copies.** In the same run I then deleted that OpenCode session through OpenCode's API with the plugin on: the scan for `h187waitoc` under `eidnara/` fell to 0 (rows gone, pages clean, write-ahead log 0 bytes). So on OpenCode the way to take the words out of Eidnara's store is to delete the session, not to drop what waits. On Pi there is no such step: the README says a deleted Pi session's "stored messages and prompt text ... stay in that store until the store is removed", so for a Pi message that waited, a drop leaves the words in `tags` until the whole store is deleted (the Pi rows of the same fill, `h187waitpi`, stand in `tags` in every scan of this bet).

**Where it stands in the code.** The drop is `drop_unprepared_captures`, `crates/memory-store/src/memory_capture.rs:1524-1549` (`UPDATE memory_capture_jobs SET abandoned_at_ms=?3,text='',last_error=?4`, the write of an expiry). The session's messages are `tags.source_bytes`, written by the transform (`crates/daemon/src/transform.rs`), and nothing in the drop touches them. The truncating checkpoint that a `session.delete` runs is not run by a drop.

**What I would change.** The smallest change is in the words: the drop's answer and the README's sentence on `drop-waiting` should say that the drop keeps a model from reading the messages and makes no memory of them, and that their text stays in the session's stored history in Eidnara's store until that session is deleted in OpenCode (and on Pi until the store is removed), beside the sentence on OpenCode's own sessions. If the drop is meant to take the text out of the queue at once, it should also have the log written back, as the session delete does behind its rows.

**What this leaves unestablished.** One fill, one drop, one project; the daemon was the fixture host of the tip and not the installed `eidnara-host`; I did not run the drop from Pi (its confirmation is a dialog that my RPC client does not answer). How long the two old pages last in a daemon that keeps running I did not measure: they went at the stop.
