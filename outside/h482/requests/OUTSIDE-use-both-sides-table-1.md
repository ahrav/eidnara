OUTSIDE use: both-sides table, part 1 of 5: the first walk (roots a to b, c, d) and root g, 52 records

## What I need

Nothing. This is an outside seat's result table for the lead, in five parts; the findings are requests of their own.

## What I have

Seat h482 (use, usability), host x86_64 by `uname -m`, for the source's statement O2.6. Build: a release build of the default branch at ef6c644f2207c1f47c990dabc331faa7bccb80ea by the README's Install block (`eidnara-host --version`: `sha256: dc1dfb517e6dd80a1dfdfe94220d0af7ef8ff4fc4042d8d52c89d1ad586f99a5`; the eight locked inputs from the release `eidnara-2026.12.29`, 8 of 8 sums equal, not by `inputs:fetch`). Each data root (`$S/a` to `$S/q`) is the seat's own, with a home and a configuration directory of its own, its daemon started by the installed `eidnara daemon start` (p and q by the prototype's `eidnara-host start --payload-dir`). Every memory was written by the README's seeding statement.

How to read a record: `<log>-R<n> [root] what the step is | the line typed, without the leading eidnara-host workspace and without --operator op-h482 | standard output | standard error | exit status`. `-` is an empty stream; ` / ` parts two lines of one stream. Standard error is given without its leading `eidnara-host workspace: ` and its trailing `; data root: $S/<root>`, which every line of a workspace has, and these sentences by a short name:

- `[read]`: read; nothing was written
- `[archived]`: the workspace is archived; its memory is kept and its people are served as with memory off, but a mark of theirs is refused as well; `workspace restore` ends it
- `[written]`: the file holds this workspace's memories and nothing of another; keep it as you keep the data root
- `[stands]`: each live memory that this import stored stands here as a seeded statement does: a read labels it as inferred
- `[left behind]`: left behind are records kept for a person whom no --principal named
- `[open again]`: the workspace is open again; the memory that it holds is served as before the archive
- `[delete applied]`: the delete is applied; it does not reach the stored history and prompt text of a session, the project's notes, a stored source message of a session that stands, a page that an earlier build freed, or a copy of a waiting message's text in a gap of the Memory Store's file
- `[erase applied]`: the erase is applied; it does not reach the stored history and prompt text of a session that was shown the memory, a stored source message that it cites and that its session or another memory still holds, or a page that an earlier build freed
- `[held]`: this data root already holds that memory's id, in another workspace or in a record that is hidden here
- `[again in a few seconds]`: run the same command again in a few seconds; ... (the delete's or the erase's whole sentence on what `pending` leaves)
- `"left_out":all 0`: the export's member `left_out` with its six counts at 0

The worlds (`world-w1.log`, `world-w2.log`, `world-r1.log`): the giving root holds the host's workspace `alpha` (13 memories: m01 to m08; m09 corrected once; m10 retired; p01 and p02 kept for `ana`, p03 for `ben`; w01 written by `ana` for all), the neighbours `beta` (equal names, equal words, 9 memories, one kept for `ana`) and `Alpha` (3), and the projects P/proj (7, one kept for `ana`) and P/proj2 (6). Receiving roots: b and c hold another organization's own `alpha` under the names m01 to m08 and p01, e and l one under m05, m08 and p01; d, h and k hold `alpha-2` (equal names, equal words, another id); each holds `gamma` (4) and the project Q/proj2 (2). A sentence is a marker of its workspace, a number, and words that are equal across the workspaces.

### The first walk: `walk.log` (W1), roots a (giving), b, c and d (receiving)

```
W1-R001 [a] S1 'Read the workspace first with eidnara-host workspace show' | `show --workspace alpha` | {"memories":13,"kept_for_one_person":3,"state":"open"} | [read] | exit 0
W1-R002 [a] S2 'archive the workspace' | `archive --workspace alpha` | {"state":"archived","at":"2026-12-31T22:17:08Z"} | [archived] | exit 0
W1-R003 [a] S2b show behind the archive | `show --workspace alpha` | {"memories":13,"kept_for_one_person":3,"state":"archived","operator":"op-h482","at":"2026-12-31T22:17:08Z"} | [read] | exit 0
W1-R004 [a] S3 'and write it to a file' | `export --workspace alpha --to $S/carry/alpha.mem` | {"records":14,"revisions":15,"retired":1,"kept_for_one_person":3,"left_out":all 0,"state":"written"} | [written] | exit 0
W1-R005 [b] S4 far side: is the id free? (the section does not ask for this look) | `show --workspace alpha` | {"memories":9,"kept_for_one_person":1,"state":"open"} | [read] | exit 0
W1-R006 [b] S4b far side: a free id | `show --workspace alpha-from-a` | {"memories":0,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W1-R007 [b] S5 'Under the other data root, store the file' under the free id | `import --workspace alpha-from-a --from $S/carry-b/alpha.mem` | - | import stopped at line 2: [held]; 0 lines are stored | exit 1
W1-R008 [c] literal path: the section's line with the id that the workspace has on the giving root; root c holds another organization's alpha | `import --workspace alpha --from $S/carry-c/alpha.mem` | - | import refused: the workspace holds a memory of the file with another text; nothing was written | exit 1
W1-R009 [d] far side d: show the id first | `show --workspace alpha` | {"memories":0,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W1-R010 [d] S5 'Under the other data root, store the file', as the section's line gives it | `import --workspace alpha --from $S/carry-d/alpha.mem` | {"records":11,"revisions":12,"carried_for_one_person":0,"left_behind":3,"state":"done"} | [stands] / [left behind] | exit 0
W1-R011 [d] S6 'stored and checked': show | `show --workspace alpha` | {"memories":10,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W1-R012 [d] --principal with a name that the file's people do not have (a guess: Ana for ana) | `import --workspace alpha --from $S/carry-d/alpha.mem --principal 'Ana=anna'` | {"records":11,"revisions":12,"carried_for_one_person":0,"left_behind":3,"state":"done"} | [stands] / [left behind] | exit 0
W1-R013 [d] show behind the wrong guess | `show --workspace alpha` | {"memories":10,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W1-R014 [d] --principal the right old name for one of the two people | `import --workspace alpha --from $S/carry-d/alpha.mem --principal 'ana=anna'` | {"records":13,"revisions":14,"carried_for_one_person":2,"left_behind":1,"state":"done"} | [stands] / [left behind] | exit 0
W1-R015 [d] show | `show --workspace alpha` | {"memories":12,"kept_for_one_person":2,"state":"open"} | [read] | exit 0
W1-R016 [d] a later import that names the second person alone ('A later import names each person that an earlier one named, by the same new name') | `import --workspace alpha --from $S/carry-d/alpha.mem --principal 'ben=benny'` | {"records":12,"revisions":13,"carried_for_one_person":1,"left_behind":2,"state":"done"} | [stands] / [left behind] | exit 0
W1-R017 [d] a later import that names the first person by another new name | `import --workspace alpha --from $S/carry-d/alpha.mem --principal 'ana=anne' --principal 'ben=benny'` | - | import refused: the workspace keeps a memory of the file for another person; nothing was written | exit 1
W1-R018 [d] both people, the first by the same new name | `import --workspace alpha --from $S/carry-d/alpha.mem --principal 'ana=anna' --principal 'ben=benny'` | {"records":14,"revisions":15,"carried_for_one_person":3,"left_behind":0,"state":"done"} | [stands] | exit 0
W1-R019 [d] show | `show --workspace alpha` | {"memories":13,"kept_for_one_person":3,"state":"open"} | [read] | exit 0
W1-R020 [d] the same command sent again ('stores nothing twice') | `import --workspace alpha --from $S/carry-d/alpha.mem --principal 'ana=anna' --principal 'ben=benny'` | {"records":14,"revisions":15,"carried_for_one_person":3,"left_behind":0,"state":"done"} | [stands] | exit 0
W1-R021 [d] a check of one's own: archive the received workspace, export it, lay the two files side by side | `archive --workspace alpha` | {"state":"archived","at":"2026-12-31T22:21:00Z"} | [archived] | exit 0
W1-R022 [d] export of the received workspace | `export --workspace alpha --to $S/carry-d/alpha-back.mem` | {"records":14,"revisions":15,"retired":1,"kept_for_one_person":3,"left_out":all 0,"state":"written"} | [written] | exit 0
W1-R023 [d] restore on d | `restore --workspace alpha` | {"state":"open"} | [open again] | exit 0
W1-R024 [a] S7 'end the memory here with workspace delete-memory' | `delete-memory --workspace alpha` | {"joined":[],"state":"done"} | [delete applied] | exit 0
W1-R025 [a] S7 again where pending | `delete-memory --workspace alpha` | {"joined":[],"state":"done"} | [delete applied] | exit 0
W1-R026 [a] show behind the delete | `show --workspace alpha` | {"memories":0,"kept_for_one_person":0,"state":"archived","operator":"op-h482","at":"2026-12-31T22:17:08Z"} | [read] | exit 0
W1-R027 [a] S8 'and then workspace restore' | `restore --workspace alpha` | {"state":"open"} | [open again] | exit 0
W1-R028 [a] show behind the restore | `show --workspace alpha` | {"memories":0,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W1-R029 [a] the way back: the file that d wrote, read in on a under the id that the memory came from | `import --workspace alpha --from $S/carry-a/alpha-back.mem --principal 'anna=ana' --principal 'benny=ben'` | - | import stopped at line 2: [held]; 0 lines are stored | exit 1
W1-R030 [a] the way back under a free id of a | `import --workspace alpha-home --from $S/carry-a/alpha-back.mem --principal 'anna=ana' --principal 'benny=ben'` | - | import stopped at line 2: [held]; 0 lines are stored | exit 1
W1-R031 [a] show alpha on a | `show --workspace alpha` | {"memories":0,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W1-R032 [a] show alpha-home on a | `show --workspace alpha-home` | {"memories":0,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W1-R033 [a] the README's example workspace ws-1 of root a: archive | `archive --workspace ws-1` | {"state":"archived","at":"2026-12-31T22:31:53Z"} | [archived] | exit 0
W1-R034 [a] export ws-1 | `export --workspace ws-1 --to $S/carry/ws-1.mem` | {"records":2,"revisions":2,"retired":0,"kept_for_one_person":0,"left_out":all 0,"state":"written"} | [written] | exit 0
W1-R035 [d] root d, where the README's example was run too: import under a free id | `import --workspace ws-1-from-a --from $S/carry-d/ws-1.mem` | - | import stopped at line 2: [held]; 0 lines are stored | exit 1
W1-R036 [d] import under the id ws-1 itself (equal words on both roots) | `import --workspace ws-1 --from $S/carry-d/ws-1.mem` | {"records":2,"revisions":2,"carried_for_one_person":0,"left_behind":0,"state":"done"} | [stands] | exit 0
W1-R037 [d] show ws-1 on d | `show --workspace ws-1` | {"memories":2,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W1-R038 [a] road 4: behind the giving root's end (delete-memory, restore), a write under the id and an old name | `gateway --seed '{"workspace":"alpha","existing_project":false,"write":{"put":{"name":"m01","memory":{"category":"FACT","summary":"zqTz01 the harbor opens at seven","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}'` | - | eidnara-host gateway: seeding rejected (invalid: operation_key_reused); nothing was written | exit 1
W1-R039 [a] road 4: a write under the id and a new name | `gateway --seed '{"workspace":"alpha","existing_project":false,"write":{"put":{"name":"m78","memory":{"category":"FACT","summary":"zqTz78 a new name under the ended id","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}'` | {"object_id":"mem_456188b40565a03d899c2c3d6ef407d3","revision":1} | - | exit 0
W1-R040 [a] show | `show --workspace alpha` | {"memories":2,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
```

### Root g, empty, and root m, empty: `walk3.log` (W3)

```
W3-R001 [g] root g, empty: the section's line as given | `import --workspace alpha --from $S/carry-g/alpha.mem` | {"records":11,"revisions":12,"carried_for_one_person":0,"left_behind":3,"state":"done"} | [stands] / [left behind] | exit 0
W3-R002 [g] show | `show --workspace alpha` | {"memories":10,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W3-R003 [g] to do the import over: take the received memory away first | `delete-memory --workspace alpha` | {"cause":"claim_artifacts","joined":[],"state":"pending"} | [again in a few seconds] | exit 1
W3-R004 [g] show | `show --workspace alpha` | {"memories":0,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W3-R005 [g] the import again, with the people named | `import --workspace alpha --from $S/carry-g/alpha.mem --principal 'ana=anna' --principal 'ben=benny'` | - | import stopped at line 2: [held]; 0 lines are stored | exit 1
W3-R006 [g] under a free id | `import --workspace alpha-2nd --from $S/carry-g/alpha.mem --principal 'ana=anna' --principal 'ben=benny'` | - | import stopped at line 2: [held]; 0 lines are stored | exit 1
W3-R007 [g] show alpha | `show --workspace alpha` | {"memories":0,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W3-R008 [g] show alpha-2nd | `show --workspace alpha-2nd` | {"memories":0,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W3-R009 [g] (c) import u1 on g | `import --workspace u1 --from $S/carry4-g/u1.mem` | {"records":3,"revisions":3,"carried_for_one_person":0,"left_behind":0,"state":"done"} | [stands] | exit 0
W3-R010 [m] root m, empty: the first import names ana alone | `import --workspace alpha --from $S/carry-m/alpha.mem --principal 'ana=anna'` | {"records":13,"revisions":14,"carried_for_one_person":2,"left_behind":1,"state":"done"} | [stands] / [left behind] | exit 0
W3-R011 [m] the second import names ben alone | `import --workspace alpha --from $S/carry-m/alpha.mem --principal 'ben=benny'` | {"records":12,"revisions":13,"carried_for_one_person":1,"left_behind":2,"state":"done"} | [stands] / [left behind] | exit 0
W3-R012 [m] show behind it | `show --workspace alpha` | {"memories":13,"kept_for_one_person":3,"state":"open"} | [read] | exit 0
```
