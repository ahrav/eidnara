OUTSIDE use: both-sides table, part 2 of 6: the second walk (roots f to e and h) and the prototype's case, 70 records

## What I need

Nothing. This is an outside seat's result table for the lead, in six parts; the findings are requests of their own. Part 1 says how to read a record and what the short names stand for.

## What I have

Seat h482 (use, usability), the build and the form of a record as in part 1. `walk2.log` (W2): root f gives; root e holds another organization's own `alpha` under the names m05, m08 and p01; root h holds `alpha-2`, `gamma` and Q/proj2. R001 to R007 and R040 to R044 are the stop half-way; R008 to R020 the three files of three weeks; R021 to R026 the project by `--directory`; R027 to R036 the slip of the id and its way apart; R037 to R039 a hand-over inside one data root; R045 to R054 the way on behind the refusal that names no memory. Between R009 and R010, R015 and R016 and so on stand the seeding statements of each root's own work, which `walk2.log` does not number; the findings name them.

```
W2-R001 [f] world 2: show | `show --workspace alpha` | {"memories":13,"kept_for_one_person":3,"state":"open"} | [read] | exit 0
W2-R002 [f] archive | `archive --workspace alpha` | {"state":"archived","at":"2026-12-31T22:22:18Z"} | [archived] | exit 0
W2-R003 [f] export | `export --workspace alpha --to $S/carry2/alpha.mem` | {"records":14,"revisions":15,"retired":1,"kept_for_one_person":3,"left_out":all 0,"state":"written"} | [written] | exit 0
W2-R004 [e] far side e: the id alpha is another organization's (3 memories); a free id | `show --workspace alpha-from-a` | {"memories":0,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W2-R005 [e] import under the free id | `import --workspace alpha-from-a --from $S/carry2-e/alpha.mem --principal 'ana=anna' --principal 'ben=benny'` | - | import stopped at line 6: [held]; 4 lines are stored | exit 1
W2-R006 [e] show the half | `show --workspace alpha-from-a` | {"memories":4,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W2-R007 [e] the same command again | `import --workspace alpha-from-a --from $S/carry2-e/alpha.mem --principal 'ana=anna' --principal 'ben=benny'` | - | import stopped at line 6: [held]; 4 lines are stored | exit 1
W2-R008 [h] J2: h, first file, the people named at the first import | `import --workspace alpha --from $S/carry2-h/alpha.mem --principal 'ana=anna' --principal 'ben=benny'` | {"records":14,"revisions":15,"carried_for_one_person":3,"left_behind":0,"state":"done"} | [stands] | exit 0
W2-R009 [h] show | `show --workspace alpha` | {"memories":13,"kept_for_one_person":3,"state":"open"} | [read] | exit 0
W2-R010 [f] J2: the giving root goes on for a week: restore | `restore --workspace alpha` | {"state":"open"} | [open again] | exit 0
W2-R011 [f] show f | `show --workspace alpha` | {"memories":14,"kept_for_one_person":4,"state":"open"} | [read] | exit 0
W2-R012 [f] archive f again | `archive --workspace alpha` | {"state":"archived","at":"2026-12-31T22:24:11Z"} | [archived] | exit 0
W2-R013 [f] export the second file | `export --workspace alpha --to $S/carry2/alpha-2.mem` | {"records":16,"revisions":18,"retired":2,"kept_for_one_person":4,"left_out":all 0,"state":"written"} | [written] | exit 0
W2-R014 [h] J2: the second file on h | `import --workspace alpha --from $S/carry2-h/alpha-2.mem --principal 'ana=anna' --principal 'ben=benny'` | {"records":16,"revisions":18,"carried_for_one_person":4,"left_behind":0,"state":"done"} | [stands] | exit 0
W2-R015 [h] show h | `show --workspace alpha` | {"memories":14,"kept_for_one_person":4,"state":"open"} | [read] | exit 0
W2-R016 [f]  | `restore --workspace alpha` | {"state":"open"} | [open again] | exit 0
W2-R017 [f]  | `archive --workspace alpha` | {"state":"archived","at":"2026-12-31T22:24:35Z"} | [archived] | exit 0
W2-R018 [f] export the third file | `export --workspace alpha --to $S/carry2/alpha-3.mem` | {"records":17,"revisions":20,"retired":2,"kept_for_one_person":4,"left_out":all 0,"state":"written"} | [written] | exit 0
W2-R019 [h] J2: the third file on h, where h corrected m03 and m04 itself and f corrected m04 too | `import --workspace alpha --from $S/carry2-h/alpha-3.mem --principal 'ana=anna' --principal 'ben=benny'` | - | import refused: the workspace holds a memory of the file with another text; nothing was written | exit 1
W2-R020 [h] show h | `show --workspace alpha` | {"memories":14,"kept_for_one_person":4,"state":"open"} | [read] | exit 0
W2-R021 [f] J3 the project: show with --directory | `show --workspace any --directory $S/p-w2/proj` | {"memories":7,"kept_for_one_person":1,"state":"open","root":"$S/p-w2/proj"} | [read] | exit 0
W2-R022 [f] archive the project | `archive --workspace any --directory $S/p-w2/proj` | {"state":"archived","at":"2026-12-31T22:25:38Z"} | [archived] | exit 0
W2-R023 [f] export the project | `export --workspace any --directory $S/p-w2/proj --to $S/carry2/proj.mem` | {"records":7,"revisions":7,"retired":0,"kept_for_one_person":1,"left_out":all 0,"state":"written"} | [written] | exit 0
W2-R024 [h] far side: the project stands at another path on h; show | `show --workspace any --directory $S/q-w2h/proj` | {"memories":0,"kept_for_one_person":0,"state":"open","root":"$S/q-w2h/proj"} | [read] | exit 0
W2-R025 [h] import the project at its new path | `import --workspace any --directory $S/q-w2h/proj --from $S/carry2-h/proj.mem --principal 'ana=anna'` | {"records":7,"revisions":7,"carried_for_one_person":1,"left_behind":0,"state":"done"} | [stands] | exit 0
W2-R026 [h] show | `show --workspace any --directory $S/q-w2h/proj` | {"memories":7,"kept_for_one_person":1,"state":"open","root":"$S/q-w2h/proj"} | [read] | exit 0
W2-R027 [f] J4: a second workspace of f (Alpha, 3 memories): archive | `archive --workspace Alpha` | {"state":"archived","at":"2026-12-31T22:25:54Z"} | [archived] | exit 0
W2-R028 [f] export Alpha | `export --workspace Alpha --to $S/carry2/Alpha.mem` | {"records":3,"revisions":3,"retired":0,"kept_for_one_person":0,"left_out":all 0,"state":"written"} | [written] | exit 0
W2-R029 [h] J4: the import under an id of h that another workspace has (gamma, 4 memories of its own) | `import --workspace gamma --from $S/carry2-h/Alpha.mem` | {"records":3,"revisions":3,"carried_for_one_person":0,"left_behind":0,"state":"done"} | [stands] | exit 0
W2-R030 [h] show gamma | `show --workspace gamma` | {"memories":7,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W2-R031 [h] J4: the way apart: erase each record of the file by its key under gamma | `erase-record --workspace gamma --key mem_94646ea8ca278f37ea82cdf9c208c3c1` | {"joined":[],"state":"done"} | [erase applied] | exit 0
W2-R032 [h] J4: the way apart: erase each record of the file by its key under gamma | `erase-record --workspace gamma --key mem_fa07c8b4639c838ddc6abc4c5038ec95` | {"joined":[],"state":"done"} | [erase applied] | exit 0
W2-R033 [h] J4: the way apart: erase each record of the file by its key under gamma | `erase-record --workspace gamma --key mem_e39349f674abf5ef6a2d1d02b9989817` | {"joined":[],"state":"done"} | [erase applied] | exit 0
W2-R034 [h] show gamma | `show --workspace gamma` | {"memories":4,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W2-R035 [h] J4: the file now under the id that was meant | `import --workspace Alpha --from $S/carry2-h/Alpha.mem` | - | import stopped at line 2: [held]; 0 lines are stored | exit 1
W2-R036 [h] show Alpha on h | `show --workspace Alpha` | {"memories":0,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W2-R037 [f] J5: a hand-over inside one data root: the project's folder was moved; the file that f wrote for P/proj, read in on f at the new path | `import --workspace any --directory $S/p-w2/proj-moved --from $S/carry2/proj.mem --principal 'ana=ana'` | - | import stopped at line 2: [held]; 0 lines are stored | exit 1
W2-R038 [f] J5: a host's workspace under a new id on the same data root (the file of f's alpha, third export) | `import --workspace alpha-renamed --from $S/carry2/alpha-3.mem --principal 'ana=ana' --principal 'ben=ben'` | - | import stopped at line 2: [held]; 0 lines are stored | exit 1
W2-R039 [f] show | `show --workspace any --directory $S/p-w2/proj-moved` | {"memories":0,"kept_for_one_person":0,"state":"open","root":"$S/p-w2/proj-moved"} | [read] | exit 0
W2-R040 [e] road 3: take the half back to try anew: delete-memory of the half-received workspace on e | `delete-memory --workspace alpha-from-a` | {"joined":[],"state":"done"} | [delete applied] | exit 0
W2-R041 [e] delete-memory again | `delete-memory --workspace alpha-from-a` | {"joined":[],"state":"done"} | [delete applied] | exit 0
W2-R042 [e] show | `show --workspace alpha-from-a` | {"memories":0,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W2-R043 [e] road 3: the import again under the same free id | `import --workspace alpha-from-a --from $S/carry2-e/alpha.mem --principal 'ana=anna' --principal 'ben=benny'` | - | import stopped at line 2: [held]; 0 lines are stored | exit 1
W2-R044 [e] road 3: under a second free id | `import --workspace alpha-from-a-2 --from $S/carry2-e/alpha.mem --principal 'ana=anna' --principal 'ben=benny'` | - | import stopped at line 2: [held]; 0 lines are stored | exit 1
W2-R045 [h] E: to find the memory that the refusal does not name: archive the receiving workspace | `archive --workspace alpha` | {"state":"archived","at":"2026-12-31T22:35:54Z"} | [archived] | exit 0
W2-R046 [h] E: export it | `export --workspace alpha --to $S/carry2-h/h-alpha.mem` | {"records":16,"revisions":20,"retired":2,"kept_for_one_person":4,"left_out":all 0,"state":"written"} | [written] | exit 0
W2-R047 [h] E: restore it | `restore --workspace alpha` | {"state":"open"} | [open again] | exit 0
W2-R048 [f] E: f restore | `restore --workspace alpha` | {"state":"open"} | [open again] | exit 0
W2-R049 [f] E: f erases the memory that both roots corrected | `erase-record --workspace alpha --key mem_86a0d4bf24b25afcfe60dc92d36ea437` | {"joined":[],"state":"done"} | [erase applied] | exit 0
W2-R050 [f] E: erase again where pending | `erase-record --workspace alpha --key mem_86a0d4bf24b25afcfe60dc92d36ea437` | {"joined":[],"state":"done"} | [erase applied] | exit 0
W2-R051 [f] E: f archive | `archive --workspace alpha` | {"state":"archived","at":"2026-12-31T22:35:55Z"} | [archived] | exit 0
W2-R052 [f] E: f export the fourth file | `export --workspace alpha --to $S/carry2/alpha-4.mem` | {"records":16,"revisions":18,"retired":2,"kept_for_one_person":4,"left_out":{"hidden":0,"disputed":0,"stale":0,"erased":1,"joined":0,"daemon_written":0},"state":"written"} | [written] | exit 0
W2-R053 [h] E: the fourth file on h | `import --workspace alpha --from $S/carry2-h/alpha-4.mem --principal 'ana=anna' --principal 'ben=benny'` | {"records":16,"revisions":18,"carried_for_one_person":4,"left_behind":0,"state":"done"} | [stands] | exit 0
W2-R054 [h] show h | `show --workspace alpha` | {"memories":15,"kept_for_one_person":4,"state":"open"} | [read] | exit 0
```

### `both-tip.log` (BT, roots n to o) and `both-prototype.log` (BP, roots p to q, the prototype's build `sha256: 2117d4da...`): one memory corrected on both roots

In both runs the correction that both roots hold, `mem_4a2eefcd74a3624e59fa628919d9e43c`, stands at line 6 of 8 of the second file (`grep -n`).

```
BT-R001 [n] archive | `archive --workspace alpha` | {"state":"archived","at":"2026-12-31T22:49:17Z"} | [archived] | exit 0
BT-R002 [n] export the first file | `export --workspace alpha --to $S/carry-both-n/one.mem` | {"records":4,"revisions":4,"retired":0,"kept_for_one_person":0,"left_out":all 0,"state":"written"} | [written] | exit 0
BT-R003 [o] import the first file | `import --workspace alpha --from $S/carry-both-n/one.mem` | {"records":4,"revisions":4,"carried_for_one_person":0,"left_behind":0,"state":"done"} | [stands] | exit 0
BT-R004 [n] restore the giving root | `restore --workspace alpha` | {"state":"open"} | [open again] | exit 0
BT-R005 [n] archive again | `archive --workspace alpha` | {"state":"archived","at":"2026-12-31T22:49:17Z"} | [archived] | exit 0
BT-R006 [n] export the second file | `export --workspace alpha --to $S/carry-both-n/two.mem` | {"records":5,"revisions":6,"retired":0,"kept_for_one_person":0,"left_out":all 0,"state":"written"} | [written] | exit 0
BT-R007 [o] the second file, where both roots corrected the fourth memory | `import --workspace alpha --from $S/carry-both-n/two.mem` | - | import refused: the workspace holds a memory of the file with another text; nothing was written | exit 1
BT-R008 [o] show the receiving root | `show --workspace alpha` | {"memories":4,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
BP-R001 [p] archive | `archive --workspace alpha` | {"state":"archived","at":"2026-12-31T22:51:42Z"} | [archived] | exit 0
BP-R002 [p] export the first file | `export --workspace alpha --to $S/carry-both-p/one.mem` | {"records":4,"revisions":4,"retired":0,"kept_for_one_person":0,"left_out":all 0,"state":"written"} | [written] | exit 0
BP-R003 [q] import the first file | `import --workspace alpha --from $S/carry-both-p/one.mem` | {"records":4,"revisions":4,"carried_for_one_person":0,"left_behind":0,"state":"done"} | [stands] | exit 0
BP-R004 [p] restore the giving root | `restore --workspace alpha` | {"state":"open"} | [open again] | exit 0
BP-R005 [p] archive again | `archive --workspace alpha` | {"state":"archived","at":"2026-12-31T22:51:42Z"} | [archived] | exit 0
BP-R006 [p] export the second file | `export --workspace alpha --to $S/carry-both-p/two.mem` | {"records":5,"revisions":6,"retired":0,"kept_for_one_person":0,"left_out":all 0,"state":"written"} | [written] | exit 0
BP-R007 [q] the second file, where both roots corrected the fourth memory | `import --workspace alpha --from $S/carry-both-p/two.mem` | - | import refused at line 6: the workspace holds a memory of the file with another text; nothing was written | exit 1
BP-R008 [q] show the receiving root | `show --workspace alpha` | {"memories":4,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
```
