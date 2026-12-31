OUTSIDE use: both-sides table, part 5 of 6: the second pass on roots that no line was typed under (j to k and l, u to v), 52 records

## What I need

Nothing. This is an outside seat's result table for the lead, in six parts; the findings are requests of their own. Part 1 says how to read a record and what the short names stand for.

## What I have

Seat h482 (use, usability), the build and the form of a record as in part 1.

### `replay-r1.log` (RP), typed by `rig/replay.sh`: root j gives; root k holds `alpha-2`, `gamma` and Q/proj2; root l holds another organization's own `alpha` under the names m05, m08 and p01

Every line of a finding of the first two walks stands here a second time, with the same words and counts: R004 to R009 the section's import line and the author; R010, R011 the way back while the giving root is archived and a hand-over inside one root; R012 to R016 the giving root's end and the way back behind it; R017 to R022 the import done over; R023 to R031 the slip of the id; R032 to R036 the stop half-way; R037, R038 a write under the ended id. One difference to the first pass: the first `erase-record` of the slip's way apart answered `pending` with the cause `claim_artifacts` here (R027) and `done` there (W2-R031).

```
RP-R001 [j] show | `show --workspace alpha` | {"memories":13,"kept_for_one_person":3,"state":"open"} | [read] | exit 0
RP-R002 [j] archive | `archive --workspace alpha` | {"state":"archived","at":"2026-12-31T22:29:22Z"} | [archived] | exit 0
RP-R003 [j] export | `export --workspace alpha --to $S/carry-r1/j/alpha.mem` | {"records":14,"revisions":15,"retired":1,"kept_for_one_person":3,"left_out":all 0,"state":"written"} | [written] | exit 0
RP-R004 [k] F2: the section's import line as given (no --principal) | `import --workspace alpha --from $S/carry-r1/k/alpha.mem` | {"records":11,"revisions":12,"carried_for_one_person":0,"left_behind":3,"state":"done"} | [stands] / [left behind] | exit 0
RP-R005 [k] F2: the import again with both people named | `import --workspace alpha --from $S/carry-r1/k/alpha.mem --principal 'ana=anna' --principal 'ben=benny'` | {"records":14,"revisions":15,"carried_for_one_person":3,"left_behind":0,"state":"done"} | [stands] | exit 0
RP-R006 [k] show | `show --workspace alpha` | {"memories":13,"kept_for_one_person":3,"state":"open"} | [read] | exit 0
RP-R007 [k] F2: archive the received workspace to read it back | `archive --workspace alpha` | {"state":"archived","at":"2026-12-31T22:29:23Z"} | [archived] | exit 0
RP-R008 [k] F2: export of the received workspace | `export --workspace alpha --to $S/carry-r1/k/alpha-back.mem` | {"records":14,"revisions":15,"retired":1,"kept_for_one_person":3,"left_out":all 0,"state":"written"} | [written] | exit 0
RP-R009 [k] restore | `restore --workspace alpha` | {"state":"open"} | [open again] | exit 0
   lines with an author that is no own record: in the giving root's file 1, in the file that the receiving root wrote 0
RP-R010 [j] way back, giving root still archived | `import --workspace alpha --from $S/carry-r1/j/alpha-back.mem --principal 'anna=ana' --principal 'benny=ben'` | - | import refused: the workspace is archived; nothing was written | exit 1
RP-R011 [j] inside one data root: the giving root's own file under a new id | `import --workspace alpha-renamed --from $S/carry-r1/j/alpha.mem --principal 'ana=ana' --principal 'ben=ben'` | - | import stopped at line 2: [held]; 0 lines are stored | exit 1
RP-R012 [j] end: delete-memory | `delete-memory --workspace alpha` | {"joined":[],"state":"done"} | [delete applied] | exit 0
RP-R013 [j] end: delete-memory again | `delete-memory --workspace alpha` | {"joined":[],"state":"done"} | [delete applied] | exit 0
RP-R014 [j] end: restore | `restore --workspace alpha` | {"state":"open"} | [open again] | exit 0
RP-R015 [j] F4: the way back behind the end, same id | `import --workspace alpha --from $S/carry-r1/j/alpha-back.mem --principal 'anna=ana' --principal 'benny=ben'` | - | import stopped at line 2: [held]; 0 lines are stored | exit 1
RP-R016 [j] F4: the way back behind the end, a free id | `import --workspace alpha-home --from $S/carry-r1/j/alpha-back.mem --principal 'anna=ana' --principal 'benny=ben'` | - | import stopped at line 2: [held]; 0 lines are stored | exit 1
RP-R017 [k] F1: take the received memory away to do the import over | `delete-memory --workspace alpha` | {"joined":[],"state":"done"} | [delete applied] | exit 0
RP-R018 [k] F1: delete-memory again | `delete-memory --workspace alpha` | {"joined":[],"state":"done"} | [delete applied] | exit 0
RP-R019 [k] F1: the import again, same id | `import --workspace alpha --from $S/carry-r1/k/alpha.mem --principal 'ana=anna' --principal 'ben=benny'` | - | import stopped at line 2: [held]; 0 lines are stored | exit 1
RP-R020 [k] F1: the import again, a free id | `import --workspace alpha-2nd --from $S/carry-r1/k/alpha.mem --principal 'ana=anna' --principal 'ben=benny'` | - | import stopped at line 2: [held]; 0 lines are stored | exit 1
RP-R021 [k] show alpha | `show --workspace alpha` | {"memories":0,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
RP-R022 [k] show alpha-2nd | `show --workspace alpha-2nd` | {"memories":0,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
RP-R023 [j] slip: archive Alpha | `archive --workspace Alpha` | {"state":"archived","at":"2026-12-31T22:29:31Z"} | [archived] | exit 0
RP-R024 [j] slip: export Alpha | `export --workspace Alpha --to $S/carry-r1/j/Alpha.mem` | {"records":3,"revisions":3,"retired":0,"kept_for_one_person":0,"left_out":all 0,"state":"written"} | [written] | exit 0
RP-R025 [k] slip: the import under the neighbour's id gamma | `import --workspace gamma --from $S/carry-r1/k/Alpha.mem` | {"records":3,"revisions":3,"carried_for_one_person":0,"left_behind":0,"state":"done"} | [stands] | exit 0
RP-R026 [k] show gamma | `show --workspace gamma` | {"memories":7,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
RP-R027 [k] slip: the way apart, one erase a record | `erase-record --workspace gamma --key mem_94646ea8ca278f37ea82cdf9c208c3c1` | {"cause":"claim_artifacts","joined":[],"state":"pending"} | [again in a few seconds] | exit 1
RP-R028 [k] slip: the way apart, one erase a record | `erase-record --workspace gamma --key mem_fa07c8b4639c838ddc6abc4c5038ec95` | {"joined":[],"state":"done"} | [erase applied] | exit 0
RP-R029 [k] slip: the way apart, one erase a record | `erase-record --workspace gamma --key mem_e39349f674abf5ef6a2d1d02b9989817` | {"joined":[],"state":"done"} | [erase applied] | exit 0
RP-R030 [k] show gamma | `show --workspace gamma` | {"memories":4,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
RP-R031 [k] slip: the file under the id that was meant | `import --workspace Alpha --from $S/carry-r1/k/Alpha.mem` | - | import stopped at line 2: [held]; 0 lines are stored | exit 1
RP-R032 [l] F3: import under a free id on a root whose own alpha wrote under the names m05 and m08 | `import --workspace alpha-from-a --from $S/carry-r1/l/alpha.mem --principal 'ana=anna' --principal 'ben=benny'` | - | import stopped at line 6: [held]; 4 lines are stored | exit 1
RP-R033 [l] show the half | `show --workspace alpha-from-a` | {"memories":4,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
RP-R034 [l] F3: the same command again | `import --workspace alpha-from-a --from $S/carry-r1/l/alpha.mem --principal 'ana=anna' --principal 'ben=benny'` | - | import stopped at line 6: [held]; 4 lines are stored | exit 1
RP-R035 [l] F3: under the id that the root's own alpha has | `import --workspace alpha --from $S/carry-r1/l/alpha.mem --principal 'ana=anna' --principal 'ben=benny'` | - | import refused: the workspace holds a memory of the file with another text; nothing was written | exit 1
RP-R036 [l] show the root's own alpha | `show --workspace alpha` | {"memories":3,"kept_for_one_person":1,"state":"open"} | [read] | exit 0
RP-R037 [j] road 4 (second pass): a write under the id and an old name | `gateway --seed '{"workspace":"alpha","existing_project":false,"write":{"put":{"name":"m01","memory":{"category":"FACT","summary":"zqTz01 the harbor opens at seven","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}'` | - | eidnara-host gateway: seeding rejected (invalid: operation_key_reused); nothing was written | exit 1
RP-R038 [j] road 4 (second pass): a write under the id and a new name | `gateway --seed '{"workspace":"alpha","existing_project":false,"write":{"put":{"name":"m78","memory":{"category":"FACT","summary":"zqTz78 a new name under the ended id","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}'` | {"object_id":"mem_456188b40565a03d899c2c3d6ef407d3","revision":1} | - | exit 0
```

### `replay2.log` (R2), typed by `rig/replay2.sh`: roots u (giving) and v (receiving), which no line was typed under

Two cases a second time. R001 to R005: a writer whom no line counts. The Read of the memory that `carl` wrote for all answered `"scope":"workspace","author":"carl"` on the giving root before the archive and `"scope":"workspace"` with no `author` on the receiving root, behind the first import (`--principal ana=anna`, `"left_behind":0`) and behind the later one that names `carl` too. R006 to R014: the way back to a giving root that kept its memory: refused while it is archived, `done` behind its restore, and the giving root then finds the receiving root's correction and the memory that the receiving root added. A first run of this script was thrown away whole, with its two data roots: I had named its receiving root by the letter of the seat's scratch directory.

```
R2-R001 [u] auth: show | `show --workspace auth` | {"memories":3,"kept_for_one_person":1,"state":"open"} | [read] | exit 0
R2-R002 [u] auth: archive | `archive --workspace auth` | {"state":"archived","at":"2026-12-31T23:10:07Z"} | [archived] | exit 0
R2-R003 [u] auth: export | `export --workspace auth --to $S/carry-r2/auth.mem` | {"records":3,"revisions":3,"retired":0,"kept_for_one_person":1,"left_out":all 0,"state":"written"} | [written] | exit 0
R2-R004 [v] auth: the first import names the one person whom the lines count | `import --workspace auth --from $S/carry-r2/auth.mem --principal 'ana=anna'` | {"records":3,"revisions":3,"carried_for_one_person":1,"left_behind":0,"state":"done"} | [stands] | exit 0
R2-R005 [v] auth: a later import that names carl too | `import --workspace auth --from $S/carry-r2/auth.mem --principal 'ana=anna' --principal 'carl=carl'` | {"records":3,"revisions":3,"carried_for_one_person":1,"left_behind":0,"state":"done"} | [stands] | exit 0
R2-R006 [u] keep: archive | `archive --workspace keep` | {"state":"archived","at":"2026-12-31T23:10:07Z"} | [archived] | exit 0
R2-R007 [u] keep: export | `export --workspace keep --to $S/carry-r2/keep.mem` | {"records":3,"revisions":3,"retired":0,"kept_for_one_person":0,"left_out":all 0,"state":"written"} | [written] | exit 0
R2-R008 [v] keep: import on the receiving root | `import --workspace keep --from $S/carry-r2/keep.mem` | {"records":3,"revisions":3,"carried_for_one_person":0,"left_behind":0,"state":"done"} | [stands] | exit 0
R2-R009 [v] keep: the receiving root archives | `archive --workspace keep` | {"state":"archived","at":"2026-12-31T23:10:07Z"} | [archived] | exit 0
R2-R010 [v] keep: the receiving root exports | `export --workspace keep --to $S/carry-r2/keep-back.mem` | {"records":4,"revisions":5,"retired":0,"kept_for_one_person":0,"left_out":all 0,"state":"written"} | [written] | exit 0
R2-R011 [u] keep: the way back while the giving root is archived | `import --workspace keep --from $S/carry-r2/keep-back.mem` | - | import refused: the workspace is archived; nothing was written | exit 1
R2-R012 [u] keep: the giving root restores | `restore --workspace keep` | {"state":"open"} | [open again] | exit 0
R2-R013 [u] keep: the way back behind the restore | `import --workspace keep --from $S/carry-r2/keep-back.mem` | {"records":4,"revisions":5,"carried_for_one_person":0,"left_behind":0,"state":"done"} | [stands] | exit 0
R2-R014 [u] keep: show the giving root | `show --workspace keep` | {"memories":4,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
```
