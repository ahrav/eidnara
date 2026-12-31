OUTSIDE use: result table, part 4: the section's OpenCode sentence, walked once

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h393 (use, ergonomics; O2.3). Parts 1 to 3 are `OUTSIDE-use-result-table-1`, `-2` and `-3`; part 1 listed S11 as not walked. It was walked once behind them: OpenCode 1.19.6, one login, one data home (`$S/so`), a name each (`/eidnara-status` in mira's terminal: `Name: mira (from .../eidnara.jsonc ...)`), the same folder. The installed build was the seat's branch at `b04bacf556`; OpenCode's plugin and the daemon's handling of OpenCode are the tip's there.

| # | sentence (cut) | run | verdict | what showed it |
|---|---|---|---|---|
| S11 | "OpenCode keeps one database for a data home ...: `opencode session list` and `opencode export` showed each person the other's sessions, and each can open, continue and delete the other's there, whatever `principal` is set." | O1 | held, each part once | mira typed one rule in a session (`ses_d35c690c3ffewlBzvIXx7ZxdUF`). Otto's `opencode session list`: that session, 1 of 1. His `opencode export` of it: 3,721 bytes, 1 line with her word `dovetail`. His `opencode -s <id>`: her message on his screen; his next request held her word (OpenCode sends her transcript), and no `<project-memory>` block. His `opencode session delete <id>`: `Session ses_d35c690c3ffewlBzvIXx7ZxdUF deleted`; her `opencode session list` then listed nothing |

What Eidnara said and did in that walk, beside the sentence:

- In her session under his name the terminal showed: `This session's memory belongs to another folder, so its messages are not queued for new memory here. Eidnara can still keep other records of the session for this folder. To save memory here, start a new session.` It was the same folder; the cause was the other name. The words are in work under #2421, as part 1 says of Pi.
- Behind his delete, Eidnara's Memory Store kept 15 rows under her session's id (`rig/sesrows.sh`: cache_state 1, block_identities 2, memory_capture_jobs 2, pass_trace 1, tags 3, user_hints 1, overlay_frontiers 1, temporal_marks 2, transform_session_roots 2), and the same 15 behind her own next turn in a new session. The plugin's `deletions` directory under the data root was empty. Whether a later pass takes them (#2450 landed a sweep of leftover sessions) was not waited for; this is a row for the statement on deletion (O2.6), noted here and not followed.

Not walked: S2 (another login's OpenCode server; the worker gives one uid) and the OpenCode half of the last paragraph (`OPENCODE_DB`).

Evidence: `~/research/outside/shots/o1-*.txt`, `runs/o1-*.txt`, on the branch under `research-outside/h393-two-people-section/`.

### A pointer for the finding on named files

The daemon's sibling recorder, the one for failed commands, writes nothing on a route that names a principal: `crates/daemon/src/memory_capture/failures.rs:1550` reads `if !consents || !capture_enabled(binding) || binding.principal.is_some()`. The recorder of named files has no such test and writes under the workspace's scope (`OUTSIDE-use-named-file-of-one-name-is-sent-to-the-other-names-sessions`). So the tree already holds one answer to "what does a recorder do under a name" (record nothing), beside the one the seat's prototype takes (record for that reader); either closes the case.
