OUTSIDE use: result table, part 3 of 3 (the command itself, the project's directory and sessions, each sentence of the documents, and what the runs say of O5.1)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h422 (use, ergonomics; statement O5.1). Build of the default branch at `4a6ff1b9eb`, host x86_64, 31 December 2026. Parts 1 and 2 say how the cells were made.

### The command as an engineer meets it (records `phase-e-usage.txt`, `phase-e-down.txt`, `phase-e-status.txt`, `phase-e-root.txt`, `phase-l.txt`)

| Cell | What was typed | What it printed, word for word | Status |
| --- | --- | --- | --- |
| E01 | `eidnara projects` on a data root with nothing stored | `This data root holds memory for no project.` | 0 |
| E02 | `eidnara projects --help`, `-h` | `Usage: eidnara projects [--json]` on standard error | 2 |
| E03 | `eidnara projects extra`, `--json --json`, `--JSON` | `Usage: eidnara projects [--json]` | 2 |
| E04 | `eidnara project` | `Unknown command: project` and the help | 1 |
| E05 | `eidnara help` | the entry for this command is one sentence in backquotes in the table of commands, and "Usage:" has no line for it | 0 |
| E10, E11, E12 | a data home where no daemon ever ran; an empty one; one whose daemon was stopped | `Projects failed: the daemon connection file is absent; start the daemon first.` | 1 |
| E13 | no `XDG_DATA_HOME` and no `HOME` | `Projects failed: no data directory could be resolved.` | 1 |
| E14 | `XDG_DATA_HOME=d2` (relative, a running daemon's root) | `Projects failed: the daemon connection file is absent; start the daemon first.` | 1 |
| E16 | `eidnara daemon status` on the data home of E10 | `Daemon status: stopped (not_running)` / `Data root: .../none` / `Remediation: run_daemon_start` | 1 |
| E17 | the list of two data roots | no line of either says which root; `--json` has `kind`, `projects`, `more` | 0 |
| E18 | `--json` with the daemon away | 0 bytes on standard output, the sentence of E10 on standard error | 1 |
| L01 | 257 projects of one memory each | 256 lines and `1 more project is not shown.`; `--json`: 256 objects, `"more":1`, 26,665 bytes | 0 |
| L02 | the time of L01, and of the 5 projects of `d2` | 0.16 s, 0.16 s, 0.16 s; 0.15 s three times (`eidnara --version` alone: 0.08 s) | |

Finding: `OUTSIDE-use-projects-names-no-data-root` (E02, E05, E10 to E18).

### The project's directory and its sessions (records `phase-i-moved.txt`, `phase-o.txt`, `phase-r.txt`, `e2e-deleted-session-*.record`)

| Cell | What was done | What `eidnara projects` printed for the project | Held or not |
| --- | --- | --- | --- |
| I03 | the directory of a checkout inside another checkout is moved away | `.../outer/inner  directory: gone  memories stored: 1  waiting: none` and the advice on an empty directory | the README's sentence on a moved project held |
| I04 | the advice followed: `mkdir` at that path | `directory: here  memories stored: 1`, no advice; `workspace show --directory` reaches the outer checkout with 0 | the advice did not hold (finding `...gone-directory-advice-misses-a-nested-checkout`) |
| I05 | an empty `.git` in it | `workspace show --directory` reaches the 1 memory | the README's rule for `--directory` held |
| O01 | the directory of `beta` moved, 16 messages waiting | both advice sentences, the second with `/eidnara-memory-mark drop-waiting all` | |
| O02 | that line typed in a real Pi session of another project, with `--yes` | "16 messages of all your projects in Pi dropped."; the line then reads `waiting: none` | the advice held |
| S01 | real OpenCode: the agent writes a note; the person deletes the session (`opencode session delete`) | before: `.../work  directory: here  memories stored: 1`; behind: `project:5c34515b...  (no path is kept for it)  memories stored: 1` | 3 runs of 3 (finding `...session-delete-takes-the-projects-path`) |
| S02 | the same with the note archived before the delete | `This data root holds memory for no project.` (1 run, the tip's daemon) | finding `...archived-project-missing-from-the-list` |
| R01, R02 | rig: a project with no session in the store; create, then archive | `project:09fa83fc...  memories stored: 1`, then no line of that digest among 5; `workspace export` writes 1 record with its text | the same finding |
| G02, G05, G07 | real Pi: create, archive; the made-up word under the data root; the erase | `memories stored: 0`; 2 lines of `kernel.sqlite-wal` hold the word; behind the erase 0 files hold it and the line is unchanged | finding `...archived-memory-leaves-the-stored-count` |

### The sentences of the documents on this command, each against the runs

| Sentence | Where | Cells | Result |
| --- | --- | --- | --- |
| "`eidnara projects` shows up to 256 projects of your data root, with their stored memory counts and what waits in each, says how many more were not shown, and opens no session." | README 867 to 868 | L01; every count of parts 1 and 2 | held for 256 and the count of the others; "stored memory counts" is contradicted for an archived memory (G02, Q03, R02, S02) |
| "The store names a project by a digest of its root's path, and the command prints the path where the store keeps one." | README 868 to 869 | N01 (the digest is the SHA-256 of the path's bytes), H03, S01 | held; it does not say that the store keeps a path with a session of Pi or OpenCode alone |
| "Moving a project leaves its memories under the old project's digest, and the command shows the old path if the store still keeps it." | README 869 to 870 | I03, O01 | held |
| "The count is of the memories stored, also those that you rejected." | README 870 to 871 | D05 (rejected: counted), D07, D08 (quarantined, contradicted: counted), C11, G02 (archived: not counted, text stored) | contradicted for an archived memory |
| "It asks the daemon of the shell's own data home: for a harness that has another `XDG_DATA_HOME`, set the same one, and a daemon that `host.connection_file` names is asked only where that daemon has this data home." | README 871 to 873 | E10 to E17; every real-harness cell (the harness named the daemon by `host.connection_file`, the shell had its data home) | held; the command's refusal leads away from it |
| "What waits in projects that are not shown is not told." | README 873 | not tried (the 257 projects of L01 had nothing waiting) | not established |
| "Of what waits, the count holds what waits under every name and under none, and a session reads only what waits under its own." | README 873 to 874 | W01 to W13 (`phase-w-*.jsonl`): a Pi under the name alice typed three sentences and the line read `waiting: 2 (Pi)`; a Pi under no name then typed six and the line stayed at 2 | not established: in this rig each Pi has a home of its own, and only the first session of a daemon had its typed messages wait |
| "An empty directory at that path, with no link on the way to it, reaches these memories again." | the command's own advice | I04, I05 | contradicted for a checkout inside another checkout |
| "`/eidnara-memory-mark drop-waiting all`, typed in a session of the harness named, drops what still waits ... in every project of that harness under the same `principal`, or none." | the command's own advice | O02 | held |
| "`memories` is what is stored ... and a client prints it as the stored count." | wire Section 7.24 | G02, Q03 | contradicted for an archived memory |
| "There is one object for each project for which the stores hold a live memory, a pending capture source (Section 7.9) or a session root." | wire Section 7.24 | R02, S02 | held to its letter; it is why a project with a stored text can be missing |
| "an id under which nothing is stored reads zero there" (`workspace show`) | README 1779 to 1780 | Q03, R02 | the converse fails: zero is read where a text is stored |

Counts: 12 sentences. 5 held whole (the digest and the path, the moved project, the shell's data home, the drop of what waits, one object for each project), 1 held in part and contradicted in part (the first: 256 and the count of the others held, "stored memory counts" did not for an archived memory), 3 contradicted by a run (the count of the memories stored, the empty directory, "`memories` is what is stored"), 1 whose converse fails (zero where a text is stored), 2 not established.

### What the runs say of O5.1

For the statement: in the two real harnesses on one daemon and one project, a note written in OpenCode was corrected in Pi and counted once through three sends (T1 to T4); every call delivered again under its tool-call id left the operator's number (create, revise, merge, archive in real Pi; the seeding statement; a named person's create); every correction asked again under a new id was told that it stands and wrote nothing; every one of the operator's own acts sent twice took effect once.

Against it: one cell, known before this seat: a `create` asked again under a new tool-call id stores its words a second time (B4).

What this seat adds is beside the statement and in the lens: the one shell command that counts a project's memories does not let the operator read every one of these effects. An archive reads as a removal and can take the project out of the list while its text stays; a session's delete takes the project's name; a tool-only host's projects have no name; an archived workspace reads as an open one; a gone directory's advice can lead to another project; and no answer names the data root.

**Limits.** One host, one build, each cell once but for the tests' 3 runs. The model's place is a scripted mock in the real harnesses and a driver in the rig; the fixture daemon has no model that reads typed messages for memory, so no cell has a captured rule, and the count of a rule that capture stores was not walked. Pi's `/eidnara-forget` was not walked (it deletes nothing where the configuration names a daemon by `host.connection_file`, as this rig's does). The managed start (`eidnara daemon start`) and an installed package were not used: `eidnara` is the checkout's `packages/cli/dist/index.js`.
