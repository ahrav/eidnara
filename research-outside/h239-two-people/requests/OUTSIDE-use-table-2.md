OUTSIDE use: table, part 2 of 2 (arrangements 3b and 3c, the roads onto one data root, the four counts, the limits)

## What I need

Nothing. This is an outside seat's result table for the lead, part 2; part 1 is `OUTSIDE-use-table-1.md`, which holds the build, the two people, the walk and the documents' sentences D1 to D15.

## What I have

### Arrangement 3b: one project folder and one data root for both, no `principal`

| Surface | Own | The other's | Documents |
|---|---|---|---|
| Block of a first request (Pi and OpenCode) | own statements | **the other's statements word for word, each headed `User stated:`**: otto's first block had `…starts with the word quillfeather.` and `…the zone named cinderwick.` beside his two; later each person's block had 4 lines of the other's among 8 | D3; D1 says "what the user stated" |
| Agent's search | own rules | the other's rules as results, `User stated: …` (`commit message`: 2 results, one of each person) | D3, D4 |
| List; the tool's get | own rows | the other's rows, no author on any row: `10 memories of …/shared/harbor` | D3, D5 |
| `/eidnara-status` | own | one count for both: `memories 10, 2 by search alone` | D6 |
| `eidnara doctor`, `daemon status` | doctor: own file | OpenCode's status and sidebar name the other's home: `⚠ configuration root mismatch: the daemon reads …/h/mira/.config/eidnara/eidnara.jsonc and this plugin reads …/h/otto/…; run eidnara daemon restart.`; Pi's status: nothing; `daemon status`: `stored 124` | D7 |
| `workspace erase-record`; a correction | own rule: `done` | otto erased mira's rule by the id his list showed: `done`; otto's typed correction replaced mira's zone rule; mira's list then: `No memory of …/shared/harbor has "quillfeather". A rejected memory is not listed, and one that a correction replaced can be missing as well.` | D8: "nothing checks it" |
| Files under the data root | own words | one store for both; and one OpenCode database (`opencode/opencode.db`, 0644): `opencode session list` in the folder showed otto the sessions of both (six rows, three of them mira's, four titled "Harbour notes"), and `opencode export <id>` printed him her typed rules | D10; README 299-300 says OpenCode's sessions and sign-in lie under the data home |
| Logs | no made-up word | the daemon's log and the OpenCode plugin's log name the other's user file with its path | none |
| Notices | none | none that the other person typed, replaced or erased anything. The same session id in the same folder: no warning, and the second person's session got the first session's block (0 statements in 5 requests; 4 in a session of his own id) | none |
| What the model is sent | own messages | each capture request of a person carried the other's stored rules as `existing_memories` with `"can_replace":true,"user_statement":true` (9 of 9 requests of otto's Pi session), under that person's sign-in | README 198-200 "It also gets the memories that are stored for the project, of all your sessions there" |

### Arrangement 3c: as 3b, and each person named in the user file (`"principal": "mira"`, `"principal": "otto"`), then two new rules each

| Surface | Own | The other's | Documents |
|---|---|---|---|
| Block of a first request | own 2 named statements and the 8 unnamed ones still in the block | the other's **named** statements: nothing. The other's **earlier** sentences: still there, as `User stated:` (mira's block: 5 lines of otto's among 10) | D11 |
| Agent's search | own named rule for `release`, `network call` | the other's named rules: nothing; the earlier ones of both | D11 |
| List; the tool's get | `12 memories` (the 10 unnamed, own 2) | the other's named rows: not listed; `eidnara_memory` get with the other's id: `"memories":[],"missingObjectIds":["mem_0381…"]`; list by that id: `No memory of …/shared/harbor has "mem_0381…"` | D11 |
| `/eidnara-status` | `memories 12, 2 by search alone` | no count of the other's named statements | D6 |
| `workspace erase-record` | own named rule: `eidnara-host workspace: no memory of that workspace or project has that key; nothing was written` (exit 1): the README's one command for erasing one memory does not reach a rule of a person who named themself | not reachable by id | D8 (1364) states it and gives no way; in work on the branch `eid/eid-1/2075-erase-names-principal` |
| `workspace delete-memory` | | otto's one command took all 14 memories, mira's two named ones too; mira's list then: `…has no memory to list. … The daemon may read memory as off for this project. Its log names your own configuration file …` | D9; what mira is told: none |
| What the model is sent | own | the other's named statements were in 0 of 8 capture requests; the unnamed ones of both in all | D11 |
| Notices | the same session id in the same folder under the two names: `Warning: This session's memory belongs to another folder …`, footer `Memory capture: refused, session of another folder` | none | README 1440 "is not captured under another"; the words "another folder": none |

### The roads onto one data root, by the documents

- The default leads to a data root each (`~/.local/share` of each account). Arrangement 1.
- Two people at one login: D3 names it ("one account").
- One `XDG_DATA_HOME` for both: README 299-304 says how a data home is moved ("a directory of your own on a local disk … Make it and a directory `eidnara` in it, both with mode 0700 … Then set the variable in your shell's profile"); 270-276 has the container's volume ("two projects that are each mounted at `/work` have one memory in one volume … a second one can join the daemon of the first"). Arrangements 2, 3b, 3c ran this road.
- `host.connection_file` in a user file, with a data home of one's own: README 1411-1412 ("goes by the daemon that is named there, whatever the data home"). Run at 06:56: otto, with his own `XDG_DATA_HOME` and the shared daemon's `connection.json` named in his user file, was served the shared root's memory (10 statements, 3 of mira's words among them); `eidnara daemon status` in his shell said `Daemon status: stopped (not_running)` and `Remediation: run_daemon_start` while that daemon served him; `eidnara doctor` said `Your host.connection_file names a daemon …` and `Daemon storage is not checked for an explicit connection (host.connection_file).`
- For two operating-system accounts neither of the last two roads opens, by code and not by a run: a data root, the directories above it and the connection file's directory must belong to the caller and be closed to others (`crates/host-runtime/src/data_root.rs`, `connection_file.rs:273`), so the second account is refused. The README says so for the pinned build alone (lines 824-832), and not in the sections a person with a harness reads.

### The four counts

1. **Surfaces on which a person saw another person's text.** Arrangement 1: 0 of 9. Arrangement 2: 0 of 9 (a folder each). Arrangement 3a: 0 of 9. Arrangement 3b: 3 of 9 (block, search, list), in Pi and in OpenCode, and beside them OpenCode's own session list and export. Arrangement 3c: the same 3 for sentences captured before the names were set, 0 of 9 for statements captured under a name.
2. **Surfaces that showed a count, a name or a path of the other's.** Arrangement 1: 0. Arrangement 2: 5 (`eidnara daemon status`: `retrying 4`, `stored 42`; the dialog of `drop-waiting all`: `Drop 4 messages of all your projects`; the note's number `#2`; the daemon's log: the other's user file path; the refusal's "another folder"). Arrangement 3b: 6 (`/eidnara-status` `memories 10`; the list's `10 memories`; `daemon status`; OpenCode's status and sidebar with the other's path; the OpenCode plugin's log; the daemon's log). Arrangement 3c: 2 where the names hold (`daemon status`; the logs).
3. **Files of one account that the other can read, with their modes.** The product's own files: 0, by mode. Under the data root every directory of the product is 0700 and every file 0600 (`eidnara`: 62 directories 0700, one 0755 inside them, 33 files 0600, the daemon's program 0700, the socket 0600, and beside them the daemon's own copies of programs, 1,507 files 0600 in 113 directories 0700; `.eidnara-coordination`: 0700 with 3 files 0600), and the plugins' logs are 0600 in `$TMPDIR/eidnara-<uid>` (0700). Not the product's files, and holding its text: 25 files of mode 0644 in 0755 directories in otto's account: 20 Pi session files, OpenCode's `prompt-history.jsonl`, his user file with the `principal`, and OpenCode's `opencode.db` with its two side files under the data home, which holds Eidnara's extraction prompts with the stored rules (`existing_memories` in it). Another account reads these wherever the home directory lets others in; the seat's homes were 0700, so this is by mode and not by a run. On one data root under one uid (arrangements 2, 3b, 3c) every file is both people's.
4. **Steps for which the documents gave nothing: 7.** (1) What two accounts of one machine get when they point at one data root. (2) That a session id a person chooses must be unlike everyone else's on the data root, and what the second person loses. (3) How to tell, or take apart, the sentences that were captured before the names were set. (4) How a named person erases one statement. (5) Where a person reads that a rule was erased or the project's memory deleted, and by which `--operator`. (6) What another account can read: no mode is stated for an install. (7) That the counts of `eidnara daemon status`, the number of a note and the count of `drop-waiting all` are the data root's and not the person's.

### Findings filed (each a request of its own)

`OUTSIDE-use-equal-session-id-second-person-saves-nothing`, `OUTSIDE-use-drop-waiting-all-takes-the-other-persons-messages`, `OUTSIDE-use-status-advice-restart-takes-the-daemon-from-the-other-person`, `OUTSIDE-use-erased-by-another-person-list-says-memory-may-be-off`, `OUTSIDE-use-refused-session-says-another-folder-in-the-same-folder`, `OUTSIDE-use-readme-sharing-sentences-two-people`, `OUTSIDE-use-one-persons-memory-off-turns-the-others-off`, `OUTSIDE-use-equal-session-id-resets-the-other-persons-folded-session`.

### Limits

One run on one host, each cell once. Two homes under one uid, not two accounts: no cell shows what the kernel or the product's owner checks do to a second uid. The model is a script: the cells show what reached a request and a screen, not what an agent did with it. A standard install, so every search ran by the plugin's scan. Pi in every arrangement; OpenCode in 3a and 3b, and under names for one rule each (07:31 to 07:33: each person's block, search and list held their own named rule and none of the other's; `runs/a3c-oc-named.txt`). Two faults of the rig voided the first two tries of arrangement 2 (`shots/typed.log` says where); they were typed again on a new data root. A first try at a fold made none (16 short turns at a reported 120,000 tokens); two later runs with 24 KB answers and a scripted summarizer folded, and showed that no summary crosses to the other person's session of the same id and that the first person's summaries are removed (the finding of that name). The OpenCode erase of 3a did not run. No clock was changed, no disk filled, no process signalled that the seat did not start.
