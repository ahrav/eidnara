OUTSIDE use: table, part 1 of 2 (two people, one machine, the same names: arrangements 1, 2 and 3a)

## What I need

Nothing. This is an outside seat's result table for the lead, part 1; part 2 is `OUTSIDE-use-table-2.md`.

## What I have

Seat h239 (use, usability), 05:52 to about 07:45 UTC on 29 December 2026, host x86_64. Build: default branch at `823552134`, made and packed by the README's Install block; each person: `npm install` in `~/eidnara-install`, `pi install`, `eidnara doctor --harness pi --force`, `eidnara setup --harness pi`, `eidnara setup --harness opencode`; Pi 1.10.0, OpenCode 1.19.6, Node.js 24.24.0, Bun 1.3.14; a scripted model behind a proxy a person; made-up text alone.

**The two people.** mira and otto, each with a home, a user file, a Pi directory, an install and a temp directory of their own. **They are one operating-system user.** The worker gives no second one: `sudo -n true` answers `The "no new privileges" flag is set`, `unshare -U true` answers `No space left on device`. So every cell of "the other's" below is a run under one uid, and what a second uid could read is taken from modes (`runs/modes.txt`) and from the code's owner checks, and is marked "by mode" or "by code". Both took the same names: the project `harbor`, the Pi session id `standup-<arrangement>` and name `daily`, the OpenCode title the model gave ("Harbour notes").

**The walk, each person, each arrangement.** Pi: three typed rules, one correction, one memory by the agent's `eidnara_memory`, the list, the agent's search, the status, one rule erased by `eidnara-host workspace erase-record`; then a new session: first request, searches for words that both people's rules hold (`linter`, `commit message`, `zone`, `cache`), list, status, `eidnara doctor`, `eidnara daemon status`, a scan of the files for both people's made-up words, the logs. OpenCode (arrangements 3a, 3b): three rules, a correction, list, search, status, then the same look.

**The documents' sentences** (README of the tip, by line):
- D1 (18-20) "a later session of the same project may start with those statements, word for word … in a `<project-memory>` block".
- D2 (45-46) "Statements are kept per project. Under a name that you set, they are kept for that name within the project".
- D3 (226-228) "The store belongs to one account and tells people apart only by a name that each sets: a rule saved to a project's memory can reach the sessions of everyone who works on that project in the account. Give each person an `XDG_DATA_HOME` of their own".
- D4 (114) "On Pi the tool searches the session's project, the one its block and capture use."
- D5 (51) "`/eidnara-memory-mark list` in the harness shows the memories stored for the project".
- D6 (627) "`/eidnara-status` says whether capture is on or off, how many messages wait and since when".
- D7 (1407-1410) "with two files, set a switch … in both. OpenCode's `/eidnara-status` names the daemon's file beside its own where it knows of two directories, and `eidnara doctor` looks at its own file."
- D8 (1306-1308) "`--operator` names who ordered the erase … it is stored with the erase, nothing checks it"; (1364) "A memory of one principal is erased under that principal's route: a route that names nobody answers it as an id never written, and its text stays."
- D9 (1371-1372) "It also deletes the statements and the waiting messages that are kept under a name, whatever the name."
- D10 (194) "The daemon, `eidnara-host`, keeps everything under the user's data directory on the machine."; (1278-1280) the daemon's log under `.eidnara-coordination`, the plugins' logs under `/tmp/eidnara-…`.
- D11 (1431-1435) "Eidnara saves captured statements under that name and delivers them only to sessions of the same project that name the same principal. The name is no password … What was captured before you set it, and what the agent writes with `eidnara_memory`, still belongs to the project."
- D12 (579-580) "a harness's session id and an object id are names of the whole store. So the names that two organizations choose must differ there." (in the pinned build's section)
- D13 (606-607) "`drop-waiting all` drops what waits in all projects of the harness you type it in, under the `principal` that you have set, or under none".
- D14 (104-106) "A session that began in another folder can be refused in this one: its messages are then not queued for new memory. Eidnara says so."
- D15 (648-650) "Two accounts that must not see each other's text need a store each: open the harness with another `XDG_DATA_HOME` for each, and with no `host.connection_file` that names one daemon for both."
- "none": the documents gave nothing for this cell.

### Arrangement 1: a data root each (the README's default), a folder each (`~/work/harbor`), the same session id and name

| Surface | Own | The other's | Documents |
|---|---|---|---|
| Block of a first request | 3 statements (two rules and the correction that replaced the third) | nothing | D1 |
| Agent's search | own rule for `commit message`, `zone` | nothing: `No results found for "brackenmoor" in the memories of …/h/mira/work/harbor.` | D4 |
| List; the tool's get | `4 memories of …/h/mira/work/harbor` | nothing | D5 |
| `/eidnara-status` | `memories 4, 1 by search alone`, `Memory of …/h/mira/work/harbor` | nothing | D6 |
| `eidnara doctor`, `daemon status` | own paths; `stored 18` | nothing | D7 |
| `workspace erase-record` | own rule: `pending` (exit 1), run again: `done` (exit 0) | not reachable: another data root | D8 |
| Files under the data root | own words in `store.db`, `kernel.sqlite`, 7 artifact objects; all 0600 in 0700 directories | none of the other's stated words | D10; modes: none |
| Logs | no made-up word in the daemon's or the plugin's log | nothing | D10 |
| Notices | none | none | none needed |

### Arrangement 2: one data root for both, a folder each, the same session id and name, no `principal`

How a person gets here by the documents: part 2, "The roads onto one data root".

| Surface | Own | The other's | Documents |
|---|---|---|---|
| Block of a first request | mira: her 2 statements. otto: no block, since none of his 4 typed rules was stored | nothing | D1; for otto's loss D14 at most |
| Agent's search | mira: hers. otto: `No results found` for his own rules | nothing | D4 |
| List; the tool's get | mira `3 memories`; otto `1 memory` (the agent's) | nothing; get of an id of the other folder: `"memories":[],"missingObjectIds":[…]`; list by that id: `No memory of …/h/otto/work/harbor has "mem_6d65…"` | D5, D12 |
| `/eidnara-status` | counts of the own folder; mira with waiting messages: `4 messages wait to be read for memory` | nothing of the other's count. In otto's refused session: `Capture is on: Eidnara takes in what you say in this session for memory.` | D6; the contradiction: none |
| `eidnara doctor`, `daemon status` | doctor: own file and folder | `daemon status` counts both people's: `retrying 4` (all mira's) shown to otto; `stored 42` | D7; that the counts are the data root's: none |
| `workspace erase-record`; `drop-waiting all` | own rule erased: `done` | otto's erase from his folder with an id of mira's folder: `no memory of that workspace or project has that key; nothing was written`. otto's `drop-waiting all`: `Drop 4 messages of all your projects in Pi…`, all four mira's, and dropped | D8, D13 |
| Files under the data root | own words | **both** people's typed words in one `store.db` (0600), otto's four unstored sentences among them; one `cache_state` row for the session id of both | D10; D3 says "one account" |
| Logs | no made-up word | the daemon's log names the other's home: `the user's configuration file …/h/mira/.config/eidnara/eidnara.jsonc was read whole` (1 line for otto) | none |
| Notices | none for mira | otto: `Warning: This session's memory belongs to another folder, so its messages are not queued for new memory here. …`; footer `Memory capture: refused, session of another folder`; his first note is `Saved session note #2` (mira's was #1) | D14; D12 for organizations alone |
| A folded session (summaries of earlier turns), the same id | mira: six summaries in her request and in the store | otto's session of the same id in his folder: `<session-history></session-history>`, none of her words; and his one typed line removed her six summaries from the store (`revert before the first anchor reset fold-c2: removed history_segment sequences 1..=6`), with no word to either | none |

### Arrangement 3a: one project folder for both (`…/shared/harbor`), a data root each

| Surface | Own | The other's | Documents |
|---|---|---|---|
| Block of a first request (Pi and OpenCode) | 5 statements, those typed in Pi and those typed in OpenCode | nothing | D1, D2 |
| Agent's search | own for `staging port`, `migration`, `fixture`, `commit message` | nothing | D4 |
| List | `6 memories of …/shared/harbor` | nothing | D5 |
| `/eidnara-status` | Pi `memories 6, 1 by search alone`; OpenCode `Memories 6, 1 by search alone` | nothing | D6 |
| `eidnara doctor` | own file; `Project: …/shared/harbor. Memory is kept under this path; another worktree or clone has its own.` | nothing | D7 |
| `workspace erase-record` | own rule: `done` (Pi; the OpenCode rule's erase did not run, a fault of the rig) | not reachable | D8 |
| Files | own words under the own data root | none; the product wrote **no file into the shared folder** (`find` newer than the first commit: `.git` alone) | D10 |
| Logs | no made-up word | nothing | D10 |
| Notices | `This checkout was made today. Memory is kept by path: …` to both | none | none needed |

For two real accounts in this arrangement, git answers the account that does not own the repository "detected dubious ownership". Stood in by git's own test switch (`GIT_TEST_ASSUME_DIFFERENT_OWNER=1` in otto's harness, arrangement 3d, one data root): Pi showed otto no warning and served him the root's memory at the root and in `src/` (`Memory of …/shared/harbor`, 12 memories), as it served mira; the Pi plugin's log alone held `git refused to read …/shared/harbor (dubious ownership — the repo is owned by a different user). Using a directory-based project identity for now, which keeps memory separate from this repo's normal identity`, which is not what the status showed. OpenCode under the switch: not run.
