OUTSIDE explore: table, part 1 of 3: the list of every place that holds one typed sentence at the day's end, and place by act for the sentence itself

## What I need

Nothing. This is an outside seat's result table for the lead; parts 2 and 3 are `OUTSIDE-explore-table-2.md` and `OUTSIDE-explore-table-3.md`.

## What I have

Seat h232 (explore, system), host x86_64 (`uname -m`), 29 December 2026, 04:04 to 08:04 UTC. Build: the default branch's tip `ba46d9455779fb2c7b0469fa9c33a35ba46bbba5`, release profile (`cargo build --release --locked -p daemon --example direct_host_fixture --features direct-host-fixture`, and `-p daemon --bin eidnara-host` for the commands and the gateway), started by the e2e package's `HermeticHostStack` with `--query-route production --local-embeddings-manifest` over the payload of `bun run payload:release`, so the search lifecycle owner, the seed, the family and the embedding lane are the product's. Harnesses: real Pi 1.10.0 (RPC mode) and OpenCode 1.19.6 (its server) with the plugins built from the tip. Models: the e2e package's scripted loopback peers, after seat h200's lab. The daemon's user file and both plugins' files: `memory_reviewer.enabled` with a model, `source_capture.enabled`, memory capture on. A forward proxy of my own stood in front of every start; nothing left the host.

**The sentence.** One project (a Git repository of two files), one person, two harnesses. Pi: "Always send the nightly ledger export through the vorpaquin relay." OpenCode: "Always stage the weekly invoice archive on the selmbrudak volume." The words `vorpaquin` and `selmbrudak` stand nowhere else. Every cell below is `Pi's count / OpenCode's count`.

**The day** (lab `a`, 04:25 to 04:30 UTC, each step in each harness): the sentence typed as a rule and captured; a file of the project that quotes it read by the agent (a tool result), the reply captured as "Assistant reported: ..."; a note of the agent that names the word (`eidnara_note`); a memory of the agent's tool that names it (`eidnara_memory`); the day's own correction, which keeps the word ("No, always send ... before six."); twelve long turns and a fold (3 and 2 history segments); one more typed sentence that narrows the rule ("The vorpaquin relay is closed on Sundays."), which the session review read at the session's end (the fixture's `review-drain`, 6 runs) and wrote as a contest of the rule; then a second session of each harness that asked a question, had the agent search memory for the word and asked for the list. The daemon was ended by its own shutdown and the data root copied, as the README's road for a backup has it (`state0`).

**The scripted model, and what it limits.** The extractor quotes a typed line that begins "Always " or "No, always " whole, names the stored rule of the same subject under `replaces`, and keeps the handbook's line of any assistant message as an observation; it does not read `existing_memories` for duplicates, so each readers' pass stored one more "Assistant reported" row. The summarizer is the e2e package's (it repeats the presented lines). The session review answers `narrowed` for the Sunday sentence. A real model words these differently; the places are the product's.

**The list: 24 places in 7 stores hold the sentence, a part of it, a digest of it or text written from it.** `K` Kernel store (`eidnara/context/kernel`), `M` Memory Store (`eidnara/context/store.db`), `S` the search family (`search-families/<id>/search/search.sqlite`), `G` the seed of the last rebuild (`eidnara/lifecycle/generations/<id>/search.sqlite`), `O` OpenCode's own store, `P` Pi's own files, `B` the backup.

| | place | what it holds at the day's end |
|---|---|---|
| K1 | `decisions.decision_payload`, domain `memory` | the rule's 3 revisions (summary "User stated: ..." and a rationale that holds the quote, the session and the message id) and 4/3 other memories with the word |
| K2 | the same column, domain `user-statements` | 2 statement records (`stm_...`) with the summary |
| K3 | artifact objects of a memory (`artifacts/objects/xx/...`, named by the SHA-256 of their bytes) | 5 files a harness: 2 summaries and 3 rationales of the rule; 5/4 more of the other memories |
| K4 | artifact objects of captured sources: messages and tool results | the 2 typed lines of each harness, whole; 6 more with the word |
| K5 | artifact objects of captured sources that show the memory | the output of `eidnara_search` and the agent's reply to it, with the rule's summary and rationale inside: 3/2 |
| K6 | `evidence_meta.artifact_digest` | the SHA-256 of each of the 10/9 texts above that hold the sentence, in 14/13 rows |
| K7 | `observations.observation_payload` (source descriptors) | the same digests, 14/13 rows |
| M1 | `tags.source_bytes` | the sessions' stored history: the typed lines, the tool results, the list's answers: 5/4 rows with the sentence, 6/7 more with the word |
| M2 | `history_segments.content`, `.p1`, `.p2` | the fold's summary, which a model wrote from the messages: 2/2 rows |
| M3 | `cache_state.core_state` | the block as a session was given it, with the rule and its contest: 3/4 rows; a Pi session holds OpenCode's rule and the other way round |
| M4 | `notes.content` | the agent's note: 1/1 |
| M5 | `changefeed.full_row_snapshot` | a copy of the note's write: 1/1 |
| S1 | `payloads.bytes` | a copy of every indexed text: the captured lines, the tool outputs, each revision's summary and rationale: 10/9 with the sentence |
| S2 | `lexical` (full-text index) | the same texts, as `lexical_content.c0`: 8/7 |
| S3 | `occurrence_vectors` | an embedding of each: 5/5 with the sentence |
| S4 | `occurrences.source_artifact_digest`, `.payload_id` | the digests of K6: 14/13 |
| S5 | `retirement_dispositions.artifact_digest` | from the first rebuild on: the digest of every source of the family before it: 14/13 |
| G1 | the seed's `payloads.bytes` | from the first rebuild on: a second copy of every text that was live at that rebuild: 7/6 |
| G2 | the seed's `lexical` | the same: 8/7 |
| G4 | the seed's `occurrences` | the digests: 8/7 |
| O1 | `opencode/opencode.db`, `part.data` and `event.data`, and its log | OpenCode's transcript, the block it was sent and Eidnara's extraction prompts: 1/4 rows, 42/124 times in the files' bytes |
| O3 | `opencode/snapshot` (Git objects) | the project's file that quotes the sentence, 1 object a file |
| P1 | Pi's session files (`.pi/agent/sessions/.../*.jsonl`) | the typed lines, the tool results, the commands' answers: 2 files |
| B | the copy of `$XDG_DATA_HOME/eidnara` made by the README's road | all of K, M and G as they stood |

Searched and holding nothing: the daemon's log, both plugins' logs and OpenCode's log (0 lines), the temporary directory, `eidnara/model_execution` (the daemon's own model runs), and `memory_capture_jobs.text` (100 rows, each emptied once read). Not searched: digests other than the SHA-256 of an artifact's bytes (a commit's `request_digest`, a memory's id and a capture job's id are digests too, over more than the text).

**The acts.** Each on an equal copy of `state0` under a data root of its own (a lab each), each followed by the readers' pass of part 2 and the daemon's own shutdown. A copy that is started rebuilds its search projection once by itself (`search lifecycle rebuild required: Corruption`), so every column but `day` and `A3` holds one rebuild and one readers' pass; `ctl` is that alone.

- `A1` correct (lab `b`): a new session of each harness types "No, always send the nightly ledger export through the kestrimol relay." (OpenCode: "... on the dravenquil volume."); capture replaces the rule.
- `A2` a newer rule by the README's road (lab `c`): `/eidnara-memory-mark mark_stale <id> --yes`, then "Always send the nightly ledger export through the tamberlux relay." (OpenCode: "... ospreywick volume.").
- `A3` expiry (lab `d5`): the daemon ended, every time of the store of sources set back 31 days in the stopped root, the daemon started again in place; 225 s. No readers' pass. With the Memory Store's stamps set back 31 days as well (lab `d`, on a copy, 150 s and a readers' pass) the counts of `ctl` stood unchanged.
- `A4a` `eidnara-host workspace erase-record` of the rule of each harness (lab `e1`): `pending` with `search_projection`, `search rebuild`, `current`, the same command again: `{"joined":[],"state":"done"}`, exit 0, for both.
- `A4b` the same for each of the 9 memories whose text holds a word (lab `e6`): 9 times `done`.
- `A4c` `eidnara-host workspace delete-memory` of the project (lab `e2`): `pending`, a rebuild, `done`.
- `A4d` `/eidnara-memory-mark explicit_reject <id> --yes` of the rule in each harness (lab `e3`): "Disposition active -> rejected".
- `A4e` the sessions deleted (lab `e4`): OpenCode's own delete of its 2 sessions with the plugin on; Pi's 2 session files removed by hand.
- `A4f` all of `A4b`, `A4c` and `A4e` (lab `e5`): the most that a person can do short of removing the store.
- `A5a` `eidnara-host search rebuild` on the day's state (lab `f2`); `A5b` to `A5e` a restart, and so a rebuild, on the stopped state behind `A4a`, `A4d`, `A4e` and `A4f` (labs `f3`, `f4`, `f5`, `f7`). With the search files removed by hand there is no rebuild at all: that is the finding `OUTSIDE-explore-removed-search-files-stay-gone.md`.

**Table A: rows or files that hold the rule's own sentence (either revision), place by act.** `-` the table or the store is absent or holds no such row; `0` none.

| place | day | ctl | A1 | A2 | A3 | A4a | A4b | A4c | A4d | A4e | A4f | A5a | A5b | A5c | A5d | A5e |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| K1 memory revisions | 3/3 | 3/3 | 3/3 | 3/3 | 3/3 | 0 | 0 | 0 | 3/3 | 3/3 | 0 | 3/3 | 0 | 3/3 | 3/3 | 0 |
| K2 statement records | 2/2 | 2/2 | 2/2 | 2/2 | 2/2 | 0 | 0 | 0 | 2/2 | 2/2 | 0 | 2/2 | 0 | 2/2 | 2/2 | 0 |
| K3 objects of the memory | 5/5 | 5/5 | 5/5 | 5/5 | 5/5 | 0 | 0 | 0 | 5/5 | 5/5 | 0 | 5/5 | 0 | 5/5 | 5/5 | 0 |
| K4 captured lines | 2/2 | 2/2 | 2/2 | 2/2 | 2/2 | 2/2 | 2/2 | 2/2 | 2/2 | 2/2 | 2/2 | 2/2 | 2/2 | 2/2 | 2/2 | 2/2 |
| K5 captured outputs that show it | 3/2 | 6/4 | 3/2 | 3/2 | 3/2 | 3/2 | 3/2 | 3/2 | 3/2 | 6/4 | 3/2 | 5/4 | 3/2 | 3/2 | 8/6 | 3/2 |
| `kernel.sqlite`, the file's bytes | 8/8 | 8/8 | 8/8 | 8/8 | 8/8 | 0 | 0 | 0 | 8/8 | 8/8 | 0 | 8/8 | 0 | 8/8 | 8/8 | 0 |
| M1 stored history | 5/4 | 8/6 | 5/4 | 5/4 | 5/4 | 5/4 | 5/4 | 5/4 | 5/4 | 7/2 | 4/0 | 7/6 | 5/4 | 5/4 | 9/4 | 4/0 |
| M2 the fold's summary | 2/2 | 2/2 | 2/2 | 2/2 | 2/2 | 2/2 | 2/2 | 2/2 | 2/2 | 2/0 | 2/0 | 2/2 | 2/2 | 2/2 | 2/0 | 2/0 |
| M3 the block as given | 3/4 | 5/6 | 4/6 | 3/4 | 3/4 | 3/4 | 3/4 | 3/4 | 3/4 | 3/4 | 1/2 | 5/6 | 3/4 | 3/4 | 5/6 | 1/2 |
| `store.db`, the file's bytes | 16/17 | 23/22 | 17/19 | 16/17 | 16/17 | 16/17 | 16/17 | 16/17 | 16/17 | 20/7 | 12/2 | 22/22 | 16/17 | 16/17 | 26/13 | 12/2 |
| S1 payloads | 10/9 | 10/8 | 5/6 | 7/6 | 7/6 | 5/4 | 5/4 | 5/4 | 7/6 | 9/4 | 4/0 | 9/8 | 5/4 | 7/6 | 11/6 | 4/0 |
| S2 full-text index | 8/7 | 11/9 | 5/4 | 8/7 | 8/7 | 5/4 | 5/4 | 5/4 | 8/7 | 10/5 | 4/0 | 10/9 | 5/4 | 8/7 | 12/7 | 4/0 |
| S3 vectors | 5/5 | 5/5 | 2/2 | 5/5 | - | 2/2 | 2/2 | 2/2 | 5/5 | 5/3 | 2/0 | 5/5 | 2/2 | 5/5 | 5/3 | 2/0 |
| G1 the seed's payloads | - | 7/6 | 5/6 | 7/6 | 7/6 | 5/4 | 5/4 | 5/4 | 7/6 | 6/2 | 4/0 | 7/6 | 5/4 | 7/6 | 9/4 | 4/0 |
| G2 the seed's full-text index | - | 8/7 | 5/7 | 8/7 | 8/7 | 5/4 | 5/4 | 5/4 | 8/7 | 7/3 | 4/0 | 8/7 | 5/4 | 8/7 | 10/5 | 4/0 |
| O1 OpenCode's `part.data` | 1/4 | 2/6 | 1/4 | 1/4 | 1/4 | 1/4 | 1/4 | 1/4 | 1/4 | 1/2 | 0 | 1/6 | 1/4 | 1/4 | 2/3 | 0 |
| `opencode.db` and its log, bytes | 42/124 | 29/101 | 6/41 | 32/70 | 42/124 | 9/57 | 9/55 | 9/55 | 9/54 | 29/128 | 9/82 | 25/95 | 9/45 | 9/43 | 32/127 | 9/74 |
| P1 Pi's session files | 2/0 | 3/0 | 2/0 | 2/0 | 2/0 | 2/0 | 2/0 | 2/0 | 2/0 | 1/0 | 0 | 3/0 | 2/0 | 2/0 | 2/1 | 0 |

How to read a column against `ctl`: the readers of `ctl`, `A4e`, `A5a` and `A5d` were given the rule, so their own new sessions add rows that hold it (K5, M1, M3, S, O1, P1); where an act took the rule from the readers, the count stands at the day's.

Evidence on this host: `~/research/outside/evidence/` (`cells/<lab>.json` behind each column, `scans/<lab>.json` the raw and live counts a file and a column, `lab-out/<lab>/` each step's answer with every command line and its output, `readers/<lab>.json`); tools `~/research/outside/tools/` (`scan.ts`, `cells.ts`, `readers.ts`), lab `~/research/outside/lab/`. The same is on the branch `eid-outside/eid-1/outside-h232-system` under `outside-h232/`.
