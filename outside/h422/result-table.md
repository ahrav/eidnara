# Seat h422: the result table

The three parts as filed with the lead (`OUTSIDE-use-result-table-1` to `-3`), one behind the other. `requests/OUTSIDE-use-additions.md` has four cells more.

## Part 1


Seat h422 (use, ergonomics; statement O5.1). Build of the default branch at `4a6ff1b9eb`, host x86_64 (`uname -m`), 31 December 2026, 08:17 to 10:00 UTC. Every cell was run once unless its row says otherwise; the end-to-end tests were run 3 times each.

**How the cells were made.** A real Pi 1.10.0 in RPC mode in the project's directory, on the fixture daemon (`direct_host_fixture`, a release build of the tip) under a data root of the seat's own; the suite's mock provider stands where the model stands and sends each call of `eidnara_memory` under the tool-call id that the row names (a repeated id is the same call delivered again); a line that begins `typed:` is what a person types. Behind every step two commands are run from processes of their own with the daemon's data home: `eidnara projects` (`packages/cli/dist/index.js` under Node 24.24.0) and `eidnara-host workspace show --workspace w --directory <project>`. The driver is `outside/h422/rig/pi-walk.ts` on the seat's branch; the records are `outside/h422/records/phase-c-pi.txt` and `phase-d-pi.txt` (every answer word for word) with the `.jsonl` beside each.

**The columns.** "projects" is the number behind `memories stored:` in the project's line of `eidnara projects`; "show" is `memories` of `workspace show`; "waiting" is the line's last part. The harness's own list is a row of its own where it was typed.

### The project `beta`, one Pi session (phase C), then a second (phase D)

| Cell | What was sent or typed | The answer | projects | show | waiting |
| --- | --- | --- | --- | --- | --- |
| C01 a typed sentence (hello) | typed sentence: hello |  | 0 | 0 | none |
| C02 create M1 | create, toolCallId toolu_c02 | outcome applied, mem_e949d6… | 1 | 1 | 1 (Pi) |
| C03 the create of M1 delivered again under the same id | create, toolCallId toolu_c02 | outcome applied, mem_e949d6… | 1 | 1 | 2 (Pi) |
| C04 create M2 | create, toolCallId toolu_c04 | outcome applied, mem_93fa2e… | 2 | 2 | 3 (Pi) |
| C05 revise M1 | revise mem_e949d6…, toolCallId toolu_c05 | outcome applied, mem_f60700… | 2 | 2 | 4 (Pi) |
| C06 the revise delivered again under the same id | revise mem_e949d6…, toolCallId toolu_c05 | outcome applied, mem_f60700… | 2 | 2 | 5 (Pi) |
| C07 the revise asked again under a new id | revise mem_e949d6…, toolCallId toolu_c07 | Error: mem_e949d6f853927d31869a87f5a1aefe88 is an earlier version of mem_f6070075bd10ba4f2f1f952cf93ca31e, which already reads as this call asks: the ... | 2 | 2 | 6 (Pi) |
| C08 merge M1b and M2 into one | merge, toolCallId toolu_c08 | Error: merge targets span categories (ARCHITECTURE, PROJECT_RULES); one survivor cannot replace facts from different categories. Merge same-category m... | 2 | 2 | 7 (Pi) |
| C09 the merge asked again under a new id | merge, toolCallId toolu_c09 | Error: merge targets span categories (ARCHITECTURE, PROJECT_RULES); one survivor cannot replace facts from different categories. Merge same-category m... | 2 | 2 | 8 (Pi) |
| C10 create M4 | create, toolCallId toolu_c10 | outcome applied, mem_34257b… | 3 | 3 | 9 (Pi) |
| C11 archive M4 | archive mem_34257b…, toolCallId toolu_c11 | outcome applied | 2 | 2 | 10 (Pi) |
| C12 the archive delivered again under the same id | archive mem_34257b…, toolCallId toolu_c11 | outcome applied | 2 | 2 | 11 (Pi) |
| C13 the archive asked again under a new id | archive mem_34257b…, toolCallId toolu_c13 | Error: mem_34257bb4f7f3cb884287d296dff2eab1 was taken out, as an archive or an erase does, and no version replaced it; nothing was written. | 2 | 2 | 12 (Pi) |
| C14 the list | typed: /eidnara-memory-mark list | 2 memories of …/proj/beta, page 1 of 1.  - mem_f6070075bd10ba4f2f1f952cf93ca31e   not in block (written with the memory tool; ... | 2 | 2 | 12 (Pi) |
| C15 the person marks M3 stale | typed: /eidnara-memory-mark mark_stale M3-unknown | Preview Refused  The named object does not exist, is not live, or is not scoped to this project. (invalid:not_found) | 2 | 2 | 12 (Pi) |
| C16 the same mark typed again | typed: /eidnara-memory-mark mark_stale M3-unknown | Preview Refused  The named object does not exist, is not live, or is not scoped to this project. (invalid:not_found) | 2 | 2 | 12 (Pi) |
| C17 create M5 | create, toolCallId toolu_c17 | outcome applied, mem_c0c21f… | 3 | 3 | 13 (Pi) |
| C18 the person rejects M5 |  | Error: Timed out after 120000ms waiting for Pi RPC response to prompt | 3 | 3 | 13 (Pi) |
| C19 the same reject typed again |  | Error: Timed out after 120000ms waiting for Pi RPC response to prompt | 3 | 3 | 13 (Pi) |
| C20 create M6 | create, toolCallId toolu_c20 | outcome applied, mem_ea798d… | 4 | 4 | 14 (Pi) |
| C21 the person quarantines M6 |  | Error: Timed out after 120000ms waiting for Pi RPC response to prompt | 4 | 4 | 14 (Pi) |
| C22 create M7 | create, toolCallId toolu_c22 | outcome applied, mem_a67ac0… | 5 | 5 | 15 (Pi) |
| C23 the person contradicts M7 |  | Error: Timed out after 120000ms waiting for Pi RPC response to prompt | 5 | 5 | 15 (Pi) |
| C24 create M8 | create, toolCallId toolu_c24 | outcome applied, mem_d4d5c2… | 6 | 6 | 16 (Pi) |
| C25 the person disputes M8 | typed: /eidnara-memory-mark mark_disputed mem_d4d5c2… --path notes.txt@0123456789abcdef0123456789abcdef01234567 | Applied  mark_disputed: evidence speaks against it. It leaves the block and stays listed, and a search can still find it. Disposition active -> disput... | 6 | 6 | 16 (Pi) |
| C26 the list | typed: /eidnara-memory-mark list | 6 memories of …/proj/beta, page 1 of 2.  - mem_d4d5c2edc9ee2c9701e2aac010135c3a   not in block (written with the memory tool; ... | 6 | 6 | 16 (Pi) |
| D01 the list, page 1 | typed: /eidnara-memory-mark list | 6 memories of …/proj/beta, page 1 of 2.  - mem_d4d5c2edc9ee2c9701e2aac010135c3a   not in block (written with the memory tool; ... | 6 | 6 | 16 (Pi) |
| D02 the list, page 2 | typed: /eidnara-memory-mark list 2 | 6 memories of …/proj/beta, page 2 of 2.  - mem_c0c21fc8bc5418d20233664fcc628d69   not in block (written with the memory tool; ... | 6 | 6 | 16 (Pi) |
| D03 the person marks M2 stale | typed: /eidnara-memory-mark mark_stale mem_93fa2e… --yes | Applied  mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. The plugin's own scan, which answers a search of... | 6 | 6 | 16 (Pi) |
| D04 the same mark typed again | typed: /eidnara-memory-mark mark_stale mem_93fa2e… --yes | Unchanged  mem_93fa2eb28578033ec352f950a7653015 is stale already, so mark_stale changes nothing. Nothing was written. To have it back, state the rule ... | 6 | 6 | 16 (Pi) |
| D05 the person rejects M5 | typed: /eidnara-memory-mark explicit_reject mem_c0c21f… --yes | Applied  explicit_reject: you do not want it. No list and no search shows it, and the same words of a rule that was approved for the block are normall... | 6 | 6 | 16 (Pi) |
| D06 the same reject typed again | typed: /eidnara-memory-mark explicit_reject mem_c0c21f… --yes | Unchanged  mem_c0c21fc8bc5418d20233664fcc628d69 is rejected already, so explicit_reject changes nothing. Nothing was written. The memory's text stays ... | 6 | 6 | 16 (Pi) |
| D07 the person quarantines M6 | typed: /eidnara-memory-mark quarantine mem_ea798d… --yes | Applied  quarantine: it should not be used at all. No list and no search shows it, and the same words of a rule that was approved for the block are no... | 6 | 6 | 16 (Pi) |
| D08 the person contradicts M7 | typed: /eidnara-memory-mark contradict mem_a67ac0… --path notes.txt@0123456789abcdef0123456789abcdef01234567 --yes | Applied  contradict: evidence shows that it is wrong. No list and no search shows it. Disposition active -> contradicted, by contradict on mem_a67ac07... | 6 | 6 | 16 (Pi) |
| D09 the list | typed: /eidnara-memory-mark list | 3 memories of …/proj/beta, page 1 of 1.  - mem_d4d5c2edc9ee2c9701e2aac010135c3a   not in block (written with the memory tool; ... | 6 | 6 | 16 (Pi) |
| D10 merge M1b and a new note of its category | create, toolCallId toolu_d10 | outcome applied, mem_ea4918… | 7 | 7 | 16 (Pi) |
| D11 merge M1b and M9 into one | merge, toolCallId toolu_d11 | outcome applied, mem_e13556… | 6 | 6 | 16 (Pi) |
| D12 the merge delivered again under the same id | merge, toolCallId toolu_d11 | outcome applied, mem_e13556… | 6 | 6 | 16 (Pi) |
| D13 the merge asked again under a new id | merge, toolCallId toolu_d13 | Error: mem_f6070075bd10ba4f2f1f952cf93ca31e is an earlier version of mem_e135564380f6df0da9e20b8834a7b344, which already reads as this call asks: the ... | 6 | 6 | 16 (Pi) |
| D14 the list | typed: /eidnara-memory-mark list | 3 memories of …/proj/beta, page 1 of 1.  - mem_e135564380f6df0da9e20b8834a7b344   not in block (written with the memory tool; ... | 6 | 6 | 16 (Pi) |
| B4 (project `alpha`, another session) the same create under a new id | create, toolCallId toolu_b4 (the words of toolu_b2) | outcome applied, mem_fd944b… (a second memory) | 3 (was 2) | | none |

Notes on these rows:

- C18, C19, C21 and C23 were typed without `--yes` (`/eidnara-memory-mark explicit_reject <id>`, `quarantine <id>`, `contradict <id> --path ...`). Pi's RPC mode then opens the dialog that the README names, and my driver answers no dialog, so each waited its 120 seconds and wrote nothing. The same lines with `--yes` are D05, D07 and D08. `mark_disputed` (C25) asked nothing.
- C15 and C16 name no memory (the merge of C08 was refused, so no M3 existed); the refusal is the product's for an unknown id.
- C08 and C09: a merge across two categories is refused with its reason, and writes nothing in either send.
- The waiting count rose by one with each typed prompt of the first session ("Use the memory tool." is a typed message, and the fixture daemon has no model that reads it for memory), and not in the later sessions. I did not follow why; it is no part of the explicit writes.

### What the operator's number did, by act (project `beta` and, for the last row, project `alpha` on another data root)

| Act of O5.1 | First send | The same call again (same tool-call id) | Asked again under a new id | Number of `eidnara projects` |
| --- | --- | --- | --- | --- |
| `create` (C02, C03; B2, B3, B4) | applied | the same answer, nothing written | **a second memory with the same words** (B4: 2 to 3, and the list shows two equal rows) | +1, +0, +1 |
| `revise` (C05, C06, C07) | applied, a new id | the same answer | "the change stands, and nothing was written" | +0, +0, +0 |
| `merge` of two (D11, D12, D13) | applied, one survivor | the same answer | "the change stands, and nothing was written" | -1, +0, +0 |
| `archive` (C11, C12, C13) | applied | the same answer | "was taken out ... nothing was written" | **-1**, +0, +0 |
| `mark_stale --yes` (D03, D04) | Applied | "Unchanged ... Nothing was written." | (a typed line has no call id) | +0, +0 |
| `explicit_reject --yes` (D05, D06) | Applied | "Unchanged ... Nothing was written." | | +0, +0 |
| `quarantine --yes` (D07) | Applied | | | +0 |
| `contradict --path ... --yes` (D08) | Applied | | | +0 |
| `mark_disputed --path ...` (C25) | Applied | | | +0 |

In every row but two the operator can read "once" from the number: a call delivered again under its tool-call id left it in all four actions of the tool (4 of 4), and a correction asked again under a new id left it (3 of 3: revise, merge, archive). The two rows in bold are where the number misleads. A `create` asked again under a new id stores the words a second time (the one cell in which the statement "a retried write takes effect once" was not met; seats h238, h354 and h411 found it before me, and #2575 tells a correction that it stands and not a create). An `archive` lowers a count that is named "stored" while the tool's answer says "Its text stays stored until the user erases it" (finding `OUTSIDE-use-archived-memory-leaves-the-stored-count`).

Behind D08 the three numbers that a person can read for `beta` were: `eidnara projects` 6, `workspace show` 6, the harness's list "3 memories" (D09). The README's sentence "also those that you rejected" covers the rejected one; the quarantined and the contradicted one are counted the same and not named there.

## Part 2


Seat h422 (use, ergonomics; statement O5.1). Build of the default branch at `4a6ff1b9eb`, host x86_64, 31 December 2026. Part 1 says how the real-Pi cells were made. Here "rig" means the plugins' own `eidnara_memory` body and the words typed behind `/eidnara-memory-mark`, run over the plugins' transport in a process of its own a call (`outside/h422/rig/tool.ts`, after seats h354, h383 and h395); "seed" is `eidnara-host gateway --seed '<statement>'`; "tool mode" is the real `eidnara-host gateway --tools '<bind>'` spoken to in revision 2025-11-25 of the Model Context Protocol. The number is what `eidnara projects` prints behind `memories stored:` for the project, before and behind the act.

### Across the two real harnesses, one daemon, one project (`operators-count-two-harnesses.test.ts`, 3 runs of 3 pass; record `e2e-two-harnesses-run1.record`)

| Cell | Who, where | What was sent | The answer | Number |
| --- | --- | --- | --- | --- |
| T1 | the agent of a real OpenCode 1.19.6 session, project root | `create` "The wallabyquince service is deployed from the release branch." | `"outcome":"applied"`, `mem_3ac210...` | no line to 1 |
| T2 | the agent of a real Pi 1.10.0 in the same directory | `revise` of OpenCode's note, toolCallId `toolu_h422_revise` | `"outcome":"applied"`, `mem_9fca5b...` | 1 to 1 |
| T3 | the same Pi | the same call again under `toolu_h422_revise` | the same answer, byte for byte | 1 to 1 |
| T4 | the same Pi | the same revise under `toolu_h422_revise_anew` | "Error: mem_3ac210... is an earlier version of mem_9fca5b..., which already reads as this call asks: the change stands, and nothing was written." | 1 to 1 |
| T5 | OpenCode's agent, session started in the subdirectory `sub` of the checkout | `create` | applied | root's line 1 to 2; a new line `.../work/sub  directory: here  memories stored: 0  waiting: none` |
| T6 | Pi's agent, started in `sub` | `create` | applied | root's line 2 to 3; the line of `sub` stays 0 |

O5.1 was met in T1 to T6: the correction made in the other harness took effect, each send again left one memory, and both harnesses' writes from the subdirectory stand in the root's line. The line for `sub` is OpenCode's session root (the README says that OpenCode's block and capture use the directory itself); the list shows it as a project of its own with 0.

### The road of a host with tool access alone, and a named person (records `phase-h.txt`, `phase-n.txt`, `phase-k-m.txt`)

| Cell | Who, where | What was sent | The answer | Number, and the line |
| --- | --- | --- | --- | --- |
| H01 | seed, `directory` gamma, `existing_project` true | `put` "The wombatfig service listens on port 7443." | `{"object_id":"mem_f97be0...","revision":1}` | gamma 0 to 1 |
| H02 | the same statement again | | the same object id and revision | 1 to 1 |
| H03 | seed, workspace `team-notes`, `existing_project` false | `put` | `{"object_id":"mem_d1584d...","revision":1}` | a new line `project:9e67c803...  (no path is kept for it)  memories stored: 1` |
| H04 | the same statement again | | the same | 1 to 1 |
| N01 | seed, `directory` delta (no session of Pi or OpenCode ever ran there) | `put` | `mem_194302...` | a new line `project:f1141921...  (no path is kept for it)  memories stored: 1`; `workspace show --directory` prints `"root":".../proj/delta"` |
| N03 | tool mode bound to delta (`"mapped":true`), one `memory_find` | | `outcome complete`, 1 result | the line stays a digest |
| K01 | rig, Pi, `principal` alice | `create` (kept for alice alone) | applied, "Kept for alice alone" | gamma 1 to 2 (`workspace show`: `kept_for_one_person` 1) |
| K02 | the same call again, a new process | | `"outcome":"already applied"` | 2 to 2 |
| K03 | rig, OpenCode, `principal` bob, `forProject` | `create` | applied, "Kept for the project" | 2 to 3 |

Every send again left the number (H02, H04, K02). Finding: `OUTSIDE-use-tool-only-host-projects-are-bare-digests` (H03, N01, N03).

### The operator's own acts, each sent twice (records `phase-f.txt`, `phase-p.txt`, `phase-k-m.txt`, `phase-q.txt`)

| Cell | Command (`eidnara-host workspace ...`) | The answer | Number |
| --- | --- | --- | --- |
| F01, F02 | `erase-record` of the rejected M5, then again | `{"joined":[],"state":"done"}` both times | 6 to 5, 5 to 5 |
| F03 | `erase-record` of the archived M4 | `{"joined":[],"state":"done"}` | 5 to 5 (it was not counted) |
| F04 | `erase-record` by the id of a first version (revised, then merged into M10) | `{"joined":["mem_e13556..."],"state":"done"}` | 5 to 5 (the survivor keeps its text, as the README says of `joined`) |
| M01, P01 to P03 | `archive`, again, and again under another `--operator` | `{"state":"archived","at":"..."}` with the first time each time; `workspace show` keeps the first operator | 3 to 3; the line and the JSON object are as before the archive |
| M02 | rig, Pi: `create` while archived | "Error: Admission policy rejected the request and this delivery wrote nothing: ... or the operator archived it), and then no retry can succeed, or none before the operator's restore." | 3 to 3 |
| M04, P04, P05 | `restore`, then again | `{"state":"open"}` both times | 3 to 3 |
| P06, P07 | `delete-memory`, then again | `{"joined":[],"state":"done"}` both times | 3 to 0, 0 to 0; the line stays, `memories stored: 0  waiting: none` |
| Q01 | `export` of an open workspace | "archive the workspace first; nothing was written", status 1 | |
| Q02 | `archive`, `export`, `restore` of beta | `{"records":1,"revisions":1,"retired":0,...,"left_out":{"hidden":2,"disputed":1,"stale":1,"erased":3,"joined":1,"daemon_written":0},"state":"written"}` | `eidnara projects` says 5 = 1 + 2 + 1 + 1 of the export's own counts |
| Q03 | the same for a project whose one note the agent archived | `{"records":1,"revisions":1,"retired":1,...}` and the note's text in the file | `eidnara projects` says 0 |

Each of the operator's acts took effect once (6 of 6 kinds sent twice). Findings: `OUTSIDE-use-list-does-not-say-archived` (M01 to M04), `OUTSIDE-use-archived-memory-leaves-the-stored-count` and `OUTSIDE-use-archived-project-missing-from-the-list` (Q03, and phase R in part 3).

## Part 3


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
