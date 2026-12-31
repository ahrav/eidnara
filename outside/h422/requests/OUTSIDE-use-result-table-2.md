OUTSIDE use: result table, part 2 of 3 (across the harnesses, the tool-only road, the operator's own acts, and the command itself)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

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
