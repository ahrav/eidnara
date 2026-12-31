OUTSIDE use: result table, part 2: what is kept, the sight and the ways out, who else is given a path, the installed build, each sentence against a run, and the statement

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h391 (use, usability; for the source's statement O3.2). The build, the rig and their limits are as part 1 states them (`OUTSIDE-use-result-table-1.md`): the default branch's tip `74b2e19ffc`, host x86_64, a real Pi 1.10.0 in RPC mode over the repository's `direct_host_fixture` (debug) unless a row says "installed", a scripted model. Records: `eid-outside/eid-1/outside-h391-usability`, `research/outside-h391/records/`.

**F. What is kept of a named file (part 4 of the bet).** Behind the walk of the changes the daemon was stopped, and every file that it and Pi had written was searched for 52 needles: for each of the 13 texts that the eight files held in the walk, one word that no other text holds, the text's SHA-256 as 64 digits and as 32 bytes, and the file's path; as raw bytes, and in each cell of each table of each SQLite file (`records/between/scan.json`, `scan-files.json`; the second run `records/between-run2/` with the same counts).

| Place | Files | A word of a body | SHA-256, digits | SHA-256, bytes | The path |
| --- | --- | --- | --- | --- | --- |
| the daemon's data root (stores, leases, its log, its configuration) | 15 | 0 of 13 | 0 of 13 | 0 of 13 | 8 of 8 paths, in 2 files: `kernel.sqlite`, `decisions.decision_payload`, and `store.db`, `cache_state.core_state` (91 occurrences in all) |
| Pi's own session files | 12 | 8 of 8 files (42 occurrences: the results of `read`) | 0 | 0 | 8 of 8 |
| the data, cache and configuration homes of Pi's process, the plugin's log | 10 | 0 | 0 | 0 | 0 |

33 files, 2,779,174 bytes. In a smaller walk the cells were also inflated as zstd, gzip and zlib streams before the search: the word of the body stood in no cell of the daemon's two stores, and the path in the same two columns (`records/keep-capture-0/inspect-daemon-root.txt`). What stands beside the path, the whole record, word for word (`records/between/rows-holding-docs-same.json`): `decision_id=dnf_2afb…`, `object_id=nfu_2afb…`, `scope_id=project:d1f5…`, `decision_kind=named_file_use`, `decision_payload={"summary":"docs/same.md","rationale":"{\"session\":\"01a2c9dd-4b88-7487-8516-047e65679b39\",\"source\":\"named_file_use\",\"used_ms\":1798683053358}"}`, `sensitivity_class=normal`. So: the path, the project, the session's id and a time; no length, no digest, no name of a person. The second place is the stored first message of each session that was given the list, which holds the lines as they were given. For a changed document nothing is written at all. This is the first half of the statement, held, for both elements. With `source_capture.enabled` the result of the agent's `read` is kept as a source, which is another switch and h264's ground; I did not walk it.

**G. The sight of the list and the ways out (part 5).** The rows stand in `OUTSIDE-use-no-sight-of-the-list-and-no-way-out-for-one-path.md`. In sum: a person sees the list on 0 of 4 surfaces (the status, the list, the list by words, the agent's search) and `workspace show` reads `"memories":0` over seven records; one path is taken out by 0 of 6 ways (a mark on the record's id, the agent's `get` and `archive`, `erase-record`, `memory.auto_inject.enabled`, `memory.auto_capture`); `workspace delete-memory` takes all seven records with the project's memory, and behind it each of the first four paths still stood 9 times in `store.db`, in the stored first messages. An archive takes the list away with the memory and a restore brings it back (no block, then the two lines again), and `workspace export` wrote a file of 136 bytes with `"records":0` that holds neither path and no `nfu_` id: the list is not handed to another data root, which the README's "nothing that was typed and is no memory" covers (`records/export/export.json`, once).

**H. Who else is given a path (part 6).**

| Reader | Given the paths | Record |
| --- | --- | --- |
| a new session of the project, no name set | yes | `records/out/out.json`, step "0 next session" |
| the session that named the file | no: a session is not given its own (0 lines in 8 of 8 turns) | `records/between/turns.json` |
| a session in another project of the same data root | no (no block) | step "6.1" |
| a session in a clone of the project at another path | no (no block) | step "6.2" |
| a session that goes by another person's name than the one that named the file | **yes**, 2 of 2 runs, against the README's "given to sessions of that name alone" | `records/names/`, `records/names-run2/`; the finding on the names |
| an OpenCode 1.19.6 session of the same folder, on the same daemon | yes: the two lines that the Pi session recorded, 2 of 2 runs | `records/cross/`, `records/cross-run2/` |
| (a file named and read in that OpenCode session) | not recorded, 2 of 2, as the README has the recording for Pi alone; so what OpenCode's agent reads never comes onto the list that both harnesses are given | the same |
| a session with `memory.enabled` set to `false` | no block; a file that it names is not recorded | `records/switches/switches.json` |
| a session with `memory.auto_capture` set to `false` | the list is given; a file that it names is not recorded, and is not given when the switch is back | the same |
| a session with `memory.auto_inject.enabled` set to `false` | no block; a file that it names is recorded and given later | the same |

Each switch was written into the person's file and into the daemon's, which in this rig are two files, and the daemon was started anew. With the switch in the person's file alone, `auto_capture` set to `false` did not keep the file from being recorded (`records/out/out.json`, step "6.4 recorded"): the daemon's file decides, as the README's table says of a daemon that has a file of its own.

**I. The installed build.** An installation by the README's steps from the tip, the plugin's own daemon, one user file: 0 named files recorded and 0 given in each of two states of the file (no summarizer model named; a model named and its provider's address moved to the seat's own). The words of the product and what follows from them stand in `OUTSIDE-use-on-an-installed-build-no-named-file-was-recorded.md`. No provider can be called at its own address from this cell, so the state in which the list works on an installed build was not run.

**J. Each sentence held against a run.**

| Sentence | Where | Against the runs |
| --- | --- | --- |
| "In a Pi session working in the project's root, the daemon also records the project files that a user message named and the agent then opened with `read` or named in a `bash` command" | README, first item | held in 19 ways; "then" misleads (a file named one message earlier, 0 of 1); three conditions are not named (a summarizer model, its provider's own address, `memory.auto_capture`) |
| "paths of at most 256 bytes of ASCII letters, digits and `._-/+@`" | the same | **contradicted**: `Makefile` (2 of 2 runs), a path of 17 parts and 33 bytes (2 of 2) |
| "up to eight from one model request and 64 a session" | the same | held: 8 of 12, 64 of 70 |
| "a later session of the same project may start with […] a list of those files, in a `<project-memory>` block of at most 4,000 tokens by default" | the same | incomplete: 7 of 8 at the default, 5 of 8 for long paths or beside two changed documents, in a block under 2,100 bytes |
| "When the block is over its budget it tries the file and document lines first" | the same | misleads: a file's line is dropped in a block of 1,856 bytes (paths of 9 bytes) |
| "Dropped file and document lines raise no notice" | the same | held: 0 notices |
| "the named files are not listed" | README, the item "Scope and lifetime" | held, and the list says so itself |
| "No mark and no tool takes a named file out: later sessions can be given its path while the file exists, and again when it is back." | the same | held: the mark and the tool answer with this sentence; gone 17 of 17, back 1 of 1. "while the file exists" holds a file that cannot be opened (1 of 1, twice) |
| "With `memory.auto_inject.enabled` set to `false` […] it stays out with the whole block" | the same | held |
| "and the stored path goes only when all of the store is deleted" | the same | **contradicted** for the record (the delete of one project's memory took 7 of 7), borne out for the stored first messages (9 a path) |
| "The list of named files is not searchable." | README, on `eidnara_search` | held: "No results found" |
| "what was captured under a name is given to sessions of that name alone" | README, "Two people on one machine" | **contradicted** for the list of files, 2 of 2 |
| "It does the same for the list of files that your messages named." | README, "Deleting one project's memory" | held |
| "read the workspace first with `eidnara-host workspace show`, which prints how many memories it holds" | the same | incomplete: 0 over seven records of files |
| "Until that model is set, a session stores no memory: captured turns wait" | README, Install | held for what is typed; for a file named meanwhile nothing waits (installed: 0 of 1; the switch: 1 of 1 not recorded later) |
| "each file existed when this block was composed" | the element's note | held: 35 of 35 lines |
| "This memory holds none of their content: open a file for what it says." | the same | held: 0 of 13 bodies and digests; 34 of 35 opened paths gave the text as it stood |
| "A line here ends with when the file last changed: its last commit's time or, marked on disk, its modification time" | the same | held for a new session in every row of table C; in a session that stays open the time is that of the block's making (6 of 6 requests behind a new text) |
| "A line stays after the document is read." | the note of the changed documents | held: 4 of 4 sessions behind a read |
| "lists up to eight" | `docs/host-wire-protocol.md`, 7.9 | not reached at the default budget: 7 |
| "The session's id stays with these memories, with the paths of files that the session used" (a deleted Pi session); "no message, named file or failed command of it is kept" (other keys) | README | not run |

Three contradicted, six that mislead or are incomplete in a way a run shows, two not run, the rest held.

**For the statement.** A built source of the product's own, inside a harness, holds an identifier and metadata alone: the path, the project, the session and a time, and for a changed document nothing; 0 of 13 bodies and 0 of 26 digests in 15 files of the daemon. The check before use is taken at every composition, also in an open session: a file that is gone has no line (17 of 17), one that is back has its line again, the time is that of the file as it is (a commit's minute, or the disk's, also behind a change of branch), and the agent that opens a listed path gets the text as it stands (34 of 35). A path that holds a secret's form which the scan knows is not recorded at all (2 of 2; part 1, B).

**Against the statement.** (1) The check is of existence and not of access: a file of mode 000 keeps its line (1 of 1, two runs). (2) The permission that one typed sentence gave cannot be taken back for one path (0 of 6 ways), and the one way that takes the records leaves the path in each stored first message. (3) The path that one person's session named is given to another person's session (2 of 2). (4) A file that stands is left off the list with no word where the room is used (4 of 7 sessions, 1 of 8 at the default), so the next session is not sent to it. (5) The person's document states two bounds too wide and one sentence that the delete contradicts. (6) On an installed build in this cell the source could not be reached at all. (7) In a session that stays open, a line's time is that of the block's making: a new text of a listed file, committed or on disk, left the time as it was in 6 of 6 requests, until the set of listed files changed (part 1, D); the text that the agent reads is the file's own each time.

**What is not established.** What a real model does with the list. An installed build in which the conditions hold. A block that holds statements beside the lines. OpenCode beyond the one cell of table H. Pi's terminal, where `@file` is expanded. `/eidnara-forget`, and a session with other keys than the daemon's. The first request behind a daemon's restart was seen without a block once in each of two runs and is not this seat's ground.

**The runs, each on this host:** the ways (36 cases, and three more) twice; the changes (7 new sessions, an open one, a restart, a scan) twice and once with real commit times; the budget (22 rows) twice; the bounds of recording twice; the sight and the ways out twice; the switches twice; the names twice; the order by sessions twice; the open session against a changed text twice; the other harness twice; Pi closed at once, ten projects, once; the archive and the export once; the stores inflated once; the installed build twice a state (the records of the first pair were replaced by those of the second, with the same outcome). Every count above is equal in the runs that were made twice.
