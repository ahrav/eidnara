OUTSIDE use: a project whose notes the agent archived can be missing from `eidnara projects` altogether, while `workspace export` still writes its text (second part of the archived count)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h422 (use, ergonomics; statement O5.1). Build of the default branch at `4a6ff1b9eb`, host x86_64, 31 December 2026. This adds two runs to `OUTSIDE-use-archived-memory-leaves-the-stored-count`: the product's own export beside the count, and a project that has no session in the store. The agent's calls are the plugins' own `eidnara_memory` body over the plugins' transport (the rig after seats h354, h383 and h395); `eidnara-host workspace` and `eidnara projects` from a shell with the daemon's data home. Records: `phase-q.txt`, `phase-r.txt`.

**What I saw.**

1. The store has the count that `eidnara projects` leaves out, and prints it elsewhere. For a project whose one note the agent archived, `eidnara projects` and `workspace show` say 0, and `workspace export` of the same project says `"records":1,"revisions":1,"retired":1` and writes the note's whole text into the file with `"state":"retired"`.
2. Where the store holds no session of the project (each was deleted, as in `OUTSIDE-use-session-delete-takes-the-projects-path`, or the writer is a host with tool access alone), the archive takes the project's line out of the list. The list of the data root then holds nothing of a project whose text the export still carries.

**The run.**

```
## Q03 a project whose one note the agent archived (gamma, which has a session in the store)
created mem_d1c0074fb3dbf42666f036497647f7ce
{"answer":"{\"action\":\"archive\",\"outcome\":\"applied\",\"commitSeq\":46,...\"note\":\"The memory is hidden from every list, search and read. No action of this tool brings it back. Its text stays stored until the user erases it.\",...
eidnara projects: .../proj/gamma  directory: here  memories stored: 0  waiting: none
$ eidnara-host workspace export --workspace any --directory .../proj/gamma --operator h422 --to .../export-gamma.jsonl
{"records":1,"revisions":1,"retired":1,"kept_for_one_person":0,"left_out":{"hidden":0,"disputed":0,"stale":0,"erased":4,"joined":0,"daemon_written":0},"state":"written"}
{"object_id":"mem_d1c0074fb3dbf42666f036497647f7ce",...,"summary":"The bandicootfig mirror syncs hourly.","rationale":"","state":"retired"}

## R01 create, in a project with no session in the store (epsilon)
project:09fa83fc78a843bf2a284283b4e36a5c25e58a06596cc02509d4c261bf92f868  (no path is kept for it)  memories stored: 1  waiting: none
## R02 archive
$ eidnara projects (every line)
.../outer/inner  directory: here  memories stored: 1  waiting: none
.../proj/beta  directory: here  memories stored: 5  waiting: none
.../proj/gamma  directory: here  memories stored: 0  waiting: none
project:9e67c803...dfe3  (no path is kept for it)  memories stored: 1  waiting: none
project:f1141921...cb6b  (no path is kept for it)  memories stored: 1  waiting: none
$ eidnara-host workspace show --workspace any --directory .../proj/epsilon
{"memories":0,"kept_for_one_person":0,"state":"open","root":".../proj/epsilon"}
$ eidnara-host workspace export --workspace any --directory .../proj/epsilon --operator h422 --to .../export-epsilon.jsonl
{"records":1,"revisions":1,"retired":1,"kept_for_one_person":0,"left_out":{"hidden":0,"disputed":0,"stale":0,"erased":0,"joined":0,"daemon_written":0},"state":"written"}
{"object_id":"mem_a74f8fca3341ce93da5a453bbea27b6c",...,"summary":"The cassowarypeach token rotates on the first of the month.","rationale":"","state":"retired"}
files under the data root with the word cassowarypeach: d2/eidnara/context/kernel/kernel.sqlite-wal
```

Counts: in R02 the list has 5 lines and none of the digest `09fa83fc...`; the export of that project has 1 record of 1 revision with its text. A delete of the project's memory also reads 0 (`phase-p.txt`, P06: `memories stored: 0` behind `delete-memory`), so 0 stands for "erased" and for "archived with the text kept" alike.

**The sentences.** Wire Section 7.24: "There is one object for each project for which the stores hold a live memory, a pending capture source (Section 7.9) or a session root." The run holds it to its letter, and it is the cause: a retired row whose text stands is none of the three. README lines 867 and 870 to 871 ("their stored memory counts", "The count is of the memories stored") are contradicted as in the first part.

**Where it stands.** `crates/kernel/src/envelope.rs`: `projects_with_decisions` asks for a row that is live in one of its two tables, and `count_project_decisions` counts `o.invalidated_commit_seq IS NULL`. `project_revisions` beside them reads every row, live or retired, with `erased` as "an operator's rewrite stands in the place of its text", which is what the export counts from.

**What I would change.** Count for the list what the export calls a record that is not erased: the live rows, and the rows that were retired with no successor and whose payload is not the operator's rewrite. In the two statements that is one more term each (`o.invalidated_commit_seq IS NOT NULL AND o.superseded_by IS NULL AND d.decision_payload IS NOT <the operator's marker>`); the README's and the wire document's sentences then hold as they are written, with "and those that the agent archived, until you erase them" behind "also those that you rejected". A prototype of this is on the seat's branch (named in the result, with its tests and the runs behind it).
