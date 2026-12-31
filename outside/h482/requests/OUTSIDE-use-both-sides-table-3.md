OUTSIDE use: both-sides table, part 3 of 6: roots d to i (a later file, damaged files, folders, the way back to a root that kept its memory) and roots g and m, 54 records

## What I need

Nothing. This is an outside seat's result table for the lead, in six parts; the findings are requests of their own. Part 1 says how to read a record and what the short names stand for.

## What I have

Seat h482 (use, usability), the build and the form of a record as in part 1.

### `walk4.log` (W4): root d, which holds `alpha` as received from root a, gives to root i; damaged files; an archived id; `--directory` on the far side; an export of an open workspace and over a file that stands; the way back to a giving root that kept its memory (R028 to R033)

```
W4-R001 [d] giving d (holds alpha as received from a), receiving i -: archive | `archive --workspace alpha` | {"state":"archived","at":"2026-12-31T22:25:09Z"} | [archived] | exit 0
W4-R002 [d] export | `export --workspace alpha --to $S/carry4/alpha.mem` | {"records":14,"revisions":15,"retired":1,"kept_for_one_person":3,"left_out":all 0,"state":"written"} | [written] | exit 0
W4-R003 [i] import on i | `import --workspace alpha --from $S/carry4-i/alpha.mem --principal 'anna=anna' --principal 'benny=benny'` | {"records":14,"revisions":15,"carried_for_one_person":3,"left_behind":0,"state":"done"} | [stands] | exit 0
W4-R004 [d]  | `restore --workspace alpha` | {"state":"open"} | [open again] | exit 0
W4-R005 [d]  | `archive --workspace alpha` | {"state":"archived","at":"2026-12-31T22:25:09Z"} | [archived] | exit 0
W4-R006 [d] export the second file of d | `export --workspace alpha --to $S/carry4/alpha-2.mem` | {"records":15,"revisions":16,"retired":1,"kept_for_one_person":3,"left_out":all 0,"state":"written"} | [written] | exit 0
W4-R007 [i] the second file on i, where i alone corrected one carried memory (m03) | `import --workspace alpha --from $S/carry4-i/alpha-2.mem --principal 'anna=anna' --principal 'benny=benny'` | {"records":15,"revisions":16,"carried_for_one_person":3,"left_behind":0,"state":"done"} | [stands] | exit 0
W4-R008 [i] show i | `show --workspace alpha` | {"memories":14,"kept_for_one_person":3,"state":"open"} | [read] | exit 0
W4-R009 [d]  | `restore --workspace alpha` | {"state":"open"} | [open again] | exit 0
W4-R010 [i] a file cut at a line's end in carriage (3 of 5 lines) | `import --workspace t1 --from $S/carry4-i/Alpha-cut.mem` | - | import refused: the file is not whole; nothing was written | exit 1
W4-R011 [i] a file cut inside a line | `import --workspace t1 --from $S/carry4-i/Alpha-midline.mem` | - | import refused: the file is not whole; nothing was written | exit 1
W4-R012 [i] a file with one letter changed | `import --workspace t2 --from $S/carry4-i/Alpha-changed.mem` | - | import refused: the file is not whole; nothing was written | exit 1
W4-R013 [i] a file whose lines end CR LF | `import --workspace t3 --from $S/carry4-i/Alpha-crlf.mem` | - | import refused: the file is of another form; nothing was written | exit 1
W4-R014 [i] a file that is not there | `import --workspace t3 --from $S/carry4-i/nothing.mem` | - | import refused with file_not_read; nothing was written | exit 1
W4-R015 [i] the receiving id archived first (nothing stored under it) | `archive --workspace t4` | {"state":"archived","at":"2026-12-31T22:27:44Z"} | [archived] | exit 0
W4-R016 [i] import under the archived id | `import --workspace t4 --from $S/carry4-i/Alpha.mem` | - | import refused: the workspace is archived; nothing was written | exit 1
W4-R017 [i] show t4 | `show --workspace t4` | {"memories":0,"kept_for_one_person":0,"state":"archived","operator":"op-h482","at":"2026-12-31T22:27:44Z"} | [read] | exit 0
W4-R018 [i] export of an open workspace | `export --workspace alpha --to $S/carry4/open.mem` | - | archive the workspace first; nothing was written | exit 1
W4-R019 [i] archive i alpha | `archive --workspace alpha` | {"state":"archived","at":"2026-12-31T22:35:18Z"} | [archived] | exit 0
W4-R020 [i] export to a file that stands already | `export --workspace alpha --to $S/carry4/alpha.mem` | - | the file exists; nothing was written | exit 1
W4-R021 [i] restore i alpha | `restore --workspace alpha` | {"state":"open"} | [open again] | exit 0
W4-R022 [h] import: a folder that is not there | `import --workspace any --directory $S/q-w2h/nowhere --from $S/carry2-h/proj.mem` | - | import refused with directory_unresolved; nothing was written | exit 1
W4-R023 [h] import: a folder below the project's root | `import --workspace any --directory $S/q-w2h/proj/sub --from $S/carry2-h/proj.mem --principal 'ana=anna'` | - | import refused: $S/q-w2h/proj/sub is inside $S/q-w2h/proj, and the import would mix all memory of $S/q-w2h/proj with the file's; give that folder if you mean it; nothing was written | exit 1
W4-R024 [h] import: a relative path | `import --workspace any --directory q-w2h/proj --from $S/carry2-h/proj.mem` | - | eidnara-host: --directory requires an absolute path of at most 4096 bytes / usag ... (the usage text) | exit 2
W4-R025 [h] import: a relative path of the file | `import --workspace any --directory $S/q-w2h/proj --from carry2-h/proj.mem --principal 'ana=anna'` | - | import refused with file_not_read; nothing was written | exit 1
W4-R026 [i] (c) labels: archive u1 on i | `archive --workspace u1` | {"state":"archived","at":"2026-12-31T22:35:30Z"} | [archived] | exit 0
W4-R027 [i] (c) export u1 | `export --workspace u1 --to $S/carry4/u1.mem` | {"records":3,"revisions":3,"retired":0,"kept_for_one_person":0,"left_out":all 0,"state":"written"} | [written] | exit 0
W4-R028 [i] the way back while the giving root was not ended: i (which corrected m03 itself) archives | `archive --workspace alpha` | {"state":"archived","at":"2026-12-31T23:05:06Z"} | [archived] | exit 0
W4-R029 [i] i exports | `export --workspace alpha --to $S/carry4-i/back.mem` | {"records":15,"revisions":17,"retired":1,"kept_for_one_person":3,"left_out":all 0,"state":"written"} | [written] | exit 0
W4-R030 [i] i restores | `restore --workspace alpha` | {"state":"open"} | [open again] | exit 0
W4-R031 [d] show d before | `show --workspace alpha` | {"memories":14,"kept_for_one_person":3,"state":"open"} | [read] | exit 0
W4-R032 [d] d, which gave the memory and kept it: the file of i read in under the same id | `import --workspace alpha --from $S/carry-d/back.mem --principal 'anna=anna' --principal 'benny=benny'` | {"records":15,"revisions":17,"carried_for_one_person":3,"left_behind":0,"state":"done"} | [stands] | exit 0
W4-R033 [d] show d | `show --workspace alpha` | {"memories":14,"kept_for_one_person":3,"state":"open"} | [read] | exit 0
W4-R034 [i] --directory: the home directory of the daemon's user | `import --workspace any --directory $S/h-i --from $S/carry4-i/proj.mem --principal 'ana=anna'` | - | import refused with directory_unresolved; nothing was written | exit 1
W4-R035 [i] --directory: a path with .. in it | `import --workspace any --directory $S/plain/folder/../folder --from $S/carry4-i/proj.mem --principal 'ana=anna'` | {"records":7,"revisions":7,"carried_for_one_person":1,"left_behind":0,"state":"done"} | [stands] | exit 0
W4-R036 [i] --directory: a plain folder outside any repository, with a trailing slash | `import --workspace any --directory $S/plain/folder/ --from $S/carry4-i/proj.mem --principal 'ana=anna'` | {"records":7,"revisions":7,"carried_for_one_person":1,"left_behind":0,"state":"done"} | [stands] | exit 0
W4-R037 [i] show by the folder | `show --workspace any --directory $S/plain/folder` | {"memories":7,"kept_for_one_person":1,"state":"open","root":"$S/plain/folder"} | [read] | exit 0
W4-R038 [i] --directory: a symbolic link to that folder, the same command again | `import --workspace any --directory $S/plain/link --from $S/carry4-i/proj.mem --principal 'ana=anna'` | {"records":7,"revisions":7,"carried_for_one_person":1,"left_behind":0,"state":"done"} | [stands] | exit 0
W4-R039 [i] show by the link | `show --workspace any --directory $S/plain/link` | {"memories":7,"kept_for_one_person":1,"state":"open","root":"$S/plain/folder"} | [read] | exit 0
```

### `walk3.log` (W3): root g, empty (the import done over; R009 reads in a small workspace of root i), and root m, empty (two imports that each name one person)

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
W3-R013 [g] road 1: the delete on g once more, behind its pending of R003 | `delete-memory --workspace alpha` | {"joined":[],"state":"done"} | [delete applied] | exit 0
W3-R014 [g] road 1: the import again behind the delete's done, same id | `import --workspace alpha --from $S/carry-g/alpha.mem --principal 'ana=anna' --principal 'ben=benny'` | - | import stopped at line 2: [held]; 0 lines are stored | exit 1
W3-R015 [g] road 1: a free id | `import --workspace alpha-3rd --from $S/carry-g/alpha.mem --principal 'ana=anna' --principal 'ben=benny'` | - | import stopped at line 2: [held]; 0 lines are stored | exit 1
```
