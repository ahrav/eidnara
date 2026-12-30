OUTSIDE use: a file taken off `project_docs.files` leaves a new session at once and stays as text in the store of every session that was shown it; the README says the first and not the second

## What I need

Nothing. This is an outside seat's finding for the lead (the eighth way of the bet, "taking a file off a list"; rows 13 of both tables).

## What I have

Seat h303 (use, ergonomics), build `a611e993f0d347baeceb130422e80298c72ca9e1`, README install, Pi 1.10.0 and OpenCode 1.19.6, x86_64, scripted model. Fresh persons `p1` and `o1` (after the first pair's data was removed), default settings, a project whose `ARCHITECTURE.md` (on the list by default) holds `The qvx44zed gateway owns every write to the ledger.`

**What I saw.**

```
$ bun rig/docs.ts o1 shown 1        # a new session, two typed messages
first request: 51753 bytes; qvx44zed 1 times; a <project-docs> block: yes, with the word: yes
calls of memory_capture: 2, with the word: 0
qvx44zed on disk: .local/share/eidnara/context/store.db-wal (5 lines), work/shop/ARCHITECTURE.md
```

(Pi the same from its second session on; its very first went out before the daemon was up, and said so.) Then the README's wording, `"project_docs": { "files": [] }` in the user file, and a new harness process:

```
$ bun rig/docs.ts o1 shown 3
first request: 51357 bytes; qvx44zed 0 times; a <project-docs> block: no
$ bun rig/tables.ts o1 memory qvx44zed
cache_state.core_state: 1 rows by session_id: ses_d3b1f4689ffeag99GMUU1W5VKd=1          # Pi: 2 rows, the two sessions that were shown it
$ grep -r -a -o -c qvx44zed ~/.local/share ~/.pi ~/.config $TMPDIR | grep -v ':0$'
.local/share/eidnara/context/store.db-wal:10
.local/share/eidnara/context/store.db:1
```

So the block leaves the next session, as the README says, and the document's text stays in Eidnara's Memory Store as the stored start message of each session that was shown it. It stood in no file of the harness's own (no line in `opencode.db` or in Pi's session files) and in no reading for memory. Behind the delete of those sessions (OpenCode: its delete, 200; Pi: `/resume`, Ctrl+D, confirm, `/eidnara-forget`, `yes`, twice) no row and no byte of the store held the word (`total rows that hold qvx44zed: 0`; grep: the file in the project alone).

**What the README says.** Of this list (line 1719 to 1743): what the block holds, its bounds, that "`"project_docs": { "files": [] }` leaves the block out", and that "the daemon stores no session-start message that is over 512 KiB", from which a reader can guess that smaller ones are stored. It does not say that a listed file's text is kept in the store, that it stays when the file leaves the list or changes, or what takes it out. The sections on forgetting speak of "prompt text" for memories alone.

**What I would change.** The README owes, behind "leaves the block out": "The text of each listed file is stored with the start message of every session that was given it, in Eidnara's store and not in your harness's. It stays there when you take the file off the list or change the file, until that session is deleted in OpenCode, or on Pi deleted and then forgotten with `/eidnara-forget`, or the store is removed."

**Limits.** One document of three lines, one run a harness, source capture off (with it on, the schema says the documents a pass reads are kept as sources too; not run).
