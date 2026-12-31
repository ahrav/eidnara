OUTSIDE use: a hand-over gets one try under a data root: behind a first import no line frees the keys, and the file is then read in under no id there (0 lines stored on 5 of 5 roads)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h482 (use, usability), host x86_64 by `uname -m`, for the source's statement O2.6 ("transferred ... without touching another workspace"). Build: a release build of the default branch at ef6c644f2207c1f47c990dabc331faa7bccb80ea made by the README's Install block (`eidnara-host --version`: `sha256: dc1dfb517e6dd80a1dfdfe94220d0af7ef8ff4fc4042d8d52c89d1ad586f99a5`; the eight locked inputs came from the release `eidnara-2026.12.29` by the lead's road, 8 of 8 sums equal, not by `inputs:fetch`). It is the first build of the default branch that has `eidnara-host workspace import` (pull request #2646, 20:35 UTC on 31 December). Every data root is the seat's own, started with the installed `eidnara daemon start`; every memory was written by the README's seeding statement. I followed the README's section "Handing one workspace's memory to another data root" with the README and `docs/portable-contract.md` alone.

### What I saw

A person who has typed the section's import once and needs to do it over cannot. Whatever a first import stored keeps its key under that data root for good, also behind `workspace delete-memory` and `workspace erase-record`, and the import of the same file then stops at its first record, under the id it was read in under and under a free id alike:

```
eidnara-host workspace: import stopped at line 2: this data root already holds that memory's id, in another workspace or in a record that is hidden here; 0 lines are stored; data root: $S/g
```

with exit status 1 and an empty standard output. Five ordinary roads lead there; each was typed twice, the second time on data roots that no line had been typed under (records W3 = `walk3.log`, W2 = `walk2.log`, W1 = `walk.log`, RP = `replay-r1.log`):

| # | The road | Records | The retry |
| --- | --- | --- | --- |
| 1 | The section's line as it is given (`import --workspace alpha --operator ... --from ...`, no `--principal`) stores 11 records and leaves 3 behind; the person reads `"left_behind":3`, wants a clean second try with the people named, takes the received memory away with `workspace delete-memory` (on root g first `pending` with the cause `claim_artifacts` and `workspace show` at 0, then `done`; on root k `done` at once), and types the import again with `--principal ana=anna --principal ben=benny` | W3-R001 to R008 and R013 to R015 on root g; RP-R017 to R022 on root k | same id: stopped at line 2, 0 lines stored; free id: the same line. `workspace show` of both ids: `{"memories":0,...}` |
| 2 | One slip of the id: the file of the workspace `Alpha` read in under `gamma`, a neighbour with 4 memories of its own. The import answers `{"records":3,...,"state":"done"}`, exit 0, and says nothing of what `gamma` held; `gamma` then serves 7. The way apart is one `erase-record` for each key of the file (3 lines). The file is then read in under the id that was meant | W2-R029 to R036 on root h; RP-R025 to R031 on root k | stopped at line 2, 0 lines stored |
| 3 | A stop half-way (the finding `OUTSIDE-use-a-root-that-holds-the-same-id-and-names`): the same command again, and then the half taken back with `workspace delete-memory` (`done`) to begin anew | W2-R005 to R007 and R040 to R044 on root e; RP-R032 to R034 on root l | the same command: stopped at the same line 6, 4 lines stored as before, both times; behind the delete of the half: stopped at line 2, 0 lines stored, under the same free id and under a second one |
| 4 | The way back. The giving root was ended as the section's last sentence says (`delete-memory`, then `restore`); later the receiving root archives, exports, and its file is read in on the first root | W1-R029 to R032, R038, R039 on root a; RP-R015, R016, R037, R038 on root j | same id and free id: stopped at line 2, 0 lines stored. Behind the end a seeding `put` under the id and one of the workspace's old names answers `seeding rejected (invalid: operation_key_reused); nothing was written`, exit 1, and under a new name it is taken |
| 5 | Inside one data root: a project whose folder was moved, read in at its new path with `--directory`, and a host's workspace read in under a new id, each from the file that the same root wrote | W2-R037, R038 on root f; RP-R011 on root j | stopped at line 2, 0 lines stored |

The way back is closed by the section's own last step and by nothing else. Root d gave its workspace to root i and kept it (archived for the export, then restored); root i corrected one memory and wrote a file; root d took that file under the same id with `{"records":15,"revisions":17,"carried_for_one_person":3,"left_behind":0,"state":"done"}` and then served root i's correction (`walk4.log`, R028 to R033; a second time on roots u and v, `replay2.log`, R006 to R014: refused while the giving root is archived, `done` behind its restore). The section names the delete as the giving root's one ending and does not say that leaving the workspace archived keeps the way back.

So on the five roads a retry stored 0 new lines every time (19 of 19 import lines over both passes; on root g behind the delete's `pending` and again behind its `done`).

### What the documents say

The section has one sentence for road 4, of the giving root alone: "The file is no way back from a delete or an erase under the data root that it came from: the keys are still taken there, so an import stops and stores nothing of what was erased." For the receiving root it has: "The same command sent again stores nothing twice, and where a memory that stood here ahead of the import is hidden since, as by a mark, it stops at that memory." Neither says that the first import under a data root decides, and nothing ahead of the import's line tells the person to read the id first (the section asks for `workspace show` ahead of the archive alone) or to name the people at the first import. The section's title and first sentence speak of "another data root"; that a hand-over to another id or another path of the same root is not possible (road 5) stands nowhere, and the README's advice for a moved folder ("A second worktree and a folder that was moved are projects of their own") leaves a person to try exactly this.

### Why it counts for O2.6

The neighbours were not touched by any of these lines: `workspace show`, a dump of every row of the two stores (but for `kernel.outbox`, which the daemon takes by itself, as the control looks show) and a bound gateway's Find and Reads of every neighbour on both roots were equal at every look (`looks-*.log`, 32 looks with 4 controls; the sixth table request says which looks lie around which act). What is not met is "transferred": once a first import has to be done over, the only documented ways that free a key under a data root are those that take every other workspace with them, an older copy of the store put back ("The copy holds every project of the data root: once it is put back, the store also lacks whatever was stored since, in this project and in every other") and the removal of all that Eidnara stored. A workspace's memory can then be handed to that data root only by touching every other workspace of it.

### Where in the code it stands

`crates/portable-gateway/src/import.rs`: `send_on` reads the workspace's own page ahead of the first write (`compared`), and learns that an id is held elsewhere under the data root, or was erased, only from the daemon's refusal of that line's `kernel.commit` (`HELD`, "import stopped at line {number}"). The key of a seeded record is a function of the workspace's id and the write's name (`commit_of` in `crates/portable-gateway/src/seed.rs`), and an erase and a delete keep the id taken (`docs/portable-contract.md`, Deployment: "The workspace's id stays in use").

### What I would change

1. In the README's section, ahead of the import's line: that what an import stores keeps its key under that data root for good, also behind an erase and a delete, so the first import decides; read the id first with `workspace show`; name every person at the first import; and that the file cannot be read in under the data root that wrote it, under any id or path.
2. In the product, the smallest thing that gives a person a second try: a look ahead of the first write. `import` with a word such as `--check` that reads the file against the data root and prints what the import would store, leave behind and stop at, and writes nothing. The seat h466's prototype (a target staged under its archive, `restore` as the one step that serves it) would give the same and a way to take a staged target back.
3. In the stop's words: which of the two cases it is (another workspace holds the id, or a record of this workspace that was erased or deleted), since the way on differs, and that the same command again will stop at the same line.

The records: `~/research/outside/h482/out/` (`walk.log`, `walk2.log`, `walk3.log`, `walk4.log`, `replay-r1.log`, `looks-*.log`), the rig under `~/research/outside/h482/rig/`, and the same under `outside/h482/` on the branch `eid-outside/eid-1/outside-h482-usability` once it is pushed.
