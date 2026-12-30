OUTSIDE use: behind an erase the README sends the person to "that session", and nothing names the sessions that were shown the memory; `show` no longer knows the id

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h303 (use, ergonomics), build `a611e993f0d347baeceb130422e80298c72ca9e1`, README install, Pi 1.10.0 and OpenCode 1.19.6, x86_64, scripted model. Persons `p2` (Pi) and `o2` (OpenCode) of the rig, no look between the ways; the same counts in both.

**What the README says** ("Erasing one memory"): "An erase does not reach the stored history and prompt text of the sessions that were shown the memory […] A session that typed the text or was shown it keeps it in its stored history; on OpenCode deleting that session removes that history; on Pi `/eidnara-forget` does."

**What I saw.** Five sessions one after another in one project; sentence 5 (`qvx05zed`, in OpenCode `qvx25zed`) typed in session 2 and stored as a memory; sessions 3, 4 and 5 opened behind it. `eidnara-host workspace erase-record … --key <id> --operator me` answered `{"joined":[],"state":"done"}`, exit 0, and the kernel store held the id alone. The Memory Store, by live rows (`bun rig/tables.ts p2 memory qvx05zed`):

```
behind the erase:
cache_state.core_state: 4 rows (session 2 and sessions 3, 4, 5)
history_segments.content / .p1 / .p2: 1 row each (session 2's summary)
tags.source_bytes: 9 rows (5 of session 2, 4 of session 3: answers of its searches)
total rows that hold qvx05zed: 16
behind the erase and the delete of session 2 (Pi: /resume, Ctrl+D, confirm, then /eidnara-forget, "Deleted"; OpenCode: the delete, 200):
cache_state.core_state: 3 rows (sessions 3, 4, 5)
tags.source_bytes: 4 rows (session 3)
total rows that hold qvx05zed: 7
behind the delete of sessions 1, 3, 4 and 5 as well:
0 occurrences in store.db and store.db-wal (grep -a)
```

So the erased sentence stood on in the stored prompt text of every session that began while the memory could enter the block, as the README says. To follow its cure a person has to know which sessions those are. Nothing says it:

- `/eidnara-memory-mark show <id>` names one session, the one the memory was captured from ("session: 01a2c46a-9587-…, message: 125e5891"), and no session that was shown it.
- Behind the erase the same command answers: `No memory of …/work/shop has "mem_8de33e72186b9d9c030a4312005be8ec". A rejected memory is not listed, and one that a correction replaced can be missing as well.` So a person who erases first can no longer ask even for the session that typed it, and the answer names two causes that are not theirs.
- The erase's own line on standard error says "the stored history and prompt text of a session that was shown the memory" and names no session; `/eidnara-status` and the list name none.

The README says in another place that the store keeps "a record without text of which memories it was shown" for each session, so the product holds the answer and gives it to no one.

In this run the cure took the delete of every later session of the project (three of three); in Pi each such delete costs the session itself, since `/eidnara-forget` lists only sessions whose file is gone.

**What I would change.** (1) `show <id>` also says "shown to N sessions of this project" with their ids (Pi: files), from the record the store has, and keeps answering for an erased id with its state and those sessions. (2) `erase-record` prints those ids on standard error beside what an erase leaves. (3) Until then the README owes: "No command names the sessions that were shown a memory: they are every session of the project that began between its capture and its erase. Run `/eidnara-memory-mark show <id>` before you erase, since it answers for no erased id; it names the session the memory came from and none that was shown it."

**Limits.** One memory, one project, one run a harness; sessions that were open across the erase and subagents not tried.
