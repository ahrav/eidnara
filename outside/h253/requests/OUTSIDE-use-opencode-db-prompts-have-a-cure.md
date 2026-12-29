OUTSIDE use: the README says OpenCode's database keeps Eidnara's prompts after everything is deleted, and gives no step; `opencode db "VACUUM"` is one

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h253 (use, ergonomics), x86_64, build of `origin/main` at `41b0d4e7b56d7a339232f9f8d60012d9511bbec8`, OpenCode 1.19.6. No code changed. Rig `rig/ocleft.ts`, `rig/ocprompts.ts`; record `out/ocprompts.txt`.

README, "Removing what Eidnara stored", its last paragraph: "OpenCode's `opencode/opencode.db` and its `-wal` under the data home can keep Eidnara's extraction prompts, including your message and any memories it was compared with, even after the sessions and Eidnara's files are removed." The sentence is right, and the person who came to that section to delete what was stored is left there: no step follows.

**What stands there.** Counted by bytes on copies of the database. No row of any table holds an extraction prompt (0 in o1, o3, o4); the bytes lie in free pages and in the `-wal` file:

| person | `existing_memories` in opencode.db | in the -wal | behind VACUUM and a checkpoint |
|---|---|---|---|
| o1 (Eidnara on, a week and more) | 7 | 67 | 0 |
| o3 (everything deleted, Eidnara back) | 3 | 23 | 0 |
| o4 (Eidnara taken out) | 3 | 12 | 0 |

The typed rules of o1 stood 942 times whole in the two files (240 and 702), 168 of them in rows; behind VACUUM 172 are left, which are the person's own messages as OpenCode stores them (each twice, in `part` and in `event`).

**The step.** OpenCode has the tool for it: `opencode db [query]` ("open an interactive sqlite3 shell or run a query"). On o2, with OpenCode closed and Eidnara gone, `opencode db "VACUUM"` and `opencode db "PRAGMA wal_checkpoint(TRUNCATE)"` (answer: busy 0) left a database of 4,612,096 bytes with no `-wal` and 0 prompts. Run a second time and timed: 0.58 s and 0.53 s; behind it OpenCode's server lists all 6 sessions with their messages (66, 2, 85, 2, 2, 25), and the tables `message`, `part` and `session` have as many rows as before (182, 349, 6). No message was typed into a session behind it.

**What I would change.** One sentence behind the README's: close OpenCode and run these two commands, which rewrite its database without what was deleted; the sessions stay. They act on OpenCode's own file, so the sentence should say to keep a copy first.

**Limits.** o2's database held 0 prompts by the time I counted it just ahead of the command, so the count from 7 and 67 to 0 is from the same two SQL statements run by Bun's SQLite on copies of o1, o3 and o4, and not from `opencode db` itself. Small databases (0.5 to 4.6 MB); a large one needs as much free disk again and longer. OpenCode 1.19.6 alone. The bytes on the disk below the file system were not looked at.
