OUTSIDE use: under a `principal` each, the path of a file that one person's message named is sent to the other person's sessions (NAMED_FILES), as "a message of the user", and the other can neither list nor remove it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h393 (use, ergonomics; O2.3). Build: default branch at `74b2e19ffc`, made and packed by the README's Install block on this host (x86_64), Pi 1.10.0, a scripted model. A case in which the source's statement O2.3 ("another user with the same directory ... receives nothing") was not met although each person had set a `principal`.

**The sentences.** README, "Two people on one machine": "With a `principal` each, what was captured under a name is given to sessions of that name alone". "Configuration": "Eidnara saves captured statements under that name and delivers them only to sessions of the same project that name the same principal." and "A name keeps your statements from other people only." "What it does" (line 18 to 22): "the daemon also records the project files that a user message named and the agent then opened with `read` or named in a `bash` command ... a later session of the same project may start with those statements, word for word, and a list of those files". No sentence says whose the list of files is where people set names.

**What I did (run N1f).** One login, one data home (`$S/sn`), one user file with `"principal": "{env:EIDNARA_WHO}"`, a Pi directory each, the same folder `$S/work/harbor` with two files `docs/umberfall-runbook.md` and `docs/gravelhythe-ledger.md`. Mira (`/eidnara-status`: `Name: mira`), in a session of her own: "Open docs/umberfall-runbook.md and tell me what it holds." (the scripted model calls Pi's `read` with that path), one more message, session closed. Otto (`Name: otto`) then opened a new session of his own in the folder and typed "What do you know about the conventions of this place.". Then the same the other way round with `docs/gravelhythe-ledger.md`.

**What I saw, word for word.** The `<project-memory>` block of otto's first request, as his proxy received it (`~/research/outside/proxy-otto/model-requests.jsonl`, seq 51):

`<project-memory>`
`<NAMED_FILES note="Files of this project that a message of the user named in an earlier session and the agent then read or named in a command it ran, most used first. Paths are relative to the project root, and each file existed when this block was composed. This memory holds none of their content: open a file for what it says. ...`
`docs/umberfall-runbook.md (the agent used it in 1 earlier session, last on 2026-12-31; last changed 2026-12-31T02:23Z on disk)`
`</NAMED_FILES>`

He had named no file and had no earlier session that read one. His `/eidnara-memory-mark list` on the same screen: `/data/tsw/tmp/h393.sltjlF/work/harbor has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list.` ... `This session reads as "otto".`
The other way round, the NAMED_FILES lines of mira's next session (seq 68 of her proxy):
`docs/gravelhythe-ledger.md (the agent used it in 1 earlier session, last on 2026-12-31; last changed 2026-12-31T02:23Z on disk)`
`docs/umberfall-runbook.md (the agent used it in 1 earlier session, last on 2026-12-31; last changed 2026-12-31T02:23Z on disk)`
In the same requests the statements stayed apart: mira's rule stood in her block as `(for this user alone)`, and otto's block held no statement of hers.

**Counts.** Of mira's 25 made-up words in what was sent to the model for otto: 1 (`umberfall`, in the path); of otto's in what was sent for mira: 1 (`gravelhythe`). Runs: 1 each way. Ways for the receiver to see the line outside the request: 0 (the list leaves named files out). Ways to take it out: 0 ("No mark and no tool takes a named file out", README line 75), short of `eidnara-host workspace delete-memory`, which takes every memory of the project whoever stated them.

**What it means.** Both people can read the file itself, since they share the folder. What crosses is which file the other person asked an agent to open, and when ("the agent used it in 1 earlier session, last on ..."), and it is handed to the receiver's agent as something "a message of the user named", which is false for that user. A path can say a good deal (a name of a person, a customer, an incident).

**Where it stands.** `crates/daemon/src/named_files.rs`: the use records hold "the path, the session, and the time of the pass" (module head) and no name; the file holds no test of the route's principal (`rg -n "principal" crates/daemon/src/named_files.rs`: 0 lines), where the statements' read does (`(for this user alone)`).

**What I would change.** The smallest that keeps O2.3: a use record carries the name of the route that showed the use (or none), and the block's NAMED_FILES of a route that names a person lists the records of that name and of none, as the statements' read does. If the product means the list to be the project's whatever the names, then the documents say so in two places: the section "Two people on one machine" ("... and the list of files that either one's messages named reaches both") and the note of the element, which would read "a message of a user of this project" in the place of "a message of the user".

**Limits.** Pi alone (the README says OpenCode records no such file); one run each way on one host; a file read with `read`, not one named in a `bash` command; two people as one uid. With a data home each (the section's last paragraph) nothing of this crossed: otto's first request there held 0 of mira's words.

Screens: `~/research/outside/shots/n1f-*.txt`; typed lines with their seconds in `shots/typed.log`.
