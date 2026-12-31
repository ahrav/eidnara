OUTSIDE use: both-sides table, part 3 of 5: roots d to i, the workspace of 300, and the prototype's case, 65 records

## What I need

Nothing. This is an outside seat's result table for the lead, in five parts; the findings are requests of their own. Part 1 says how to read a record and what the short names stand for.

## What I have

Seat h482 (use, usability), the build and the form of a record as in part 1.

### `walk4.log` (W4): root d, which holds `alpha` as received from root a, gives to root i; damaged files; an archived id; `--directory` on the far side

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
```

### `walk5.log` (W5): a workspace of 300 memories (root n to o, m, i, b), an interrupt, two imports at once, files that cannot be read

300 seeding statements took 5.8 s, the export 0.04 s for a file of 102,930 bytes and 302 lines, the import 1.2 s; one run each, on this host, with nothing else typed under those roots. R900 to R902 and R910 were typed outside the recording script and are records of the same form. R900 shows nothing of a Ctrl-C: a background child of a non-interactive shell ignores SIGINT, so the import ran to its end. R910 is the valid one, by `rig/intr.ts`, which starts the import with default signal handling: ended by SIGINT 300 ms behind its start, both streams empty; 84 of 300 memories then stood and were served; the same command again stored the rest.

```
W5-R001 [n] B: a workspace of 300 memories: show | `show --workspace big` | {"memories":300,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W5-R002 [n] B: archive | `archive --workspace big` | {"state":"archived","at":"2026-12-31T22:54:26Z"} | [archived] | exit 0
W5-R003 [n] B: export | `export --workspace big --to $S/carry5/big.mem` | {"records":300,"revisions":300,"retired":0,"kept_for_one_person":0,"left_out":all 0,"state":"written"} | [written] | exit 0
W5-R004 [o] B: import of 300 on o | `import --workspace big --from $S/carry5/big.mem` | {"records":300,"revisions":300,"carried_for_one_person":0,"left_behind":0,"state":"done"} | [stands] | exit 0
W5-R005 [o] show | `show --workspace big` | {"memories":300,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W5-R900 [m] B: import of 300 ended by SIGINT 0.4 s behind its start (typed outside t.sh) [no evidence of a Ctrl-C: a background child of a non-interactive shell ignores SIGINT; R910 is the valid record] | `` | {"records":300,"revisions":300,"carried_for_one_person":0,"left_behind":0,"state":"done"} | [stands] | exit 0
W5-R007 [m] show behind the interrupt | `show --workspace big` | {"memories":300,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W5-R008 [m] the same command again | `import --workspace big --from $S/carry5/big.mem` | {"records":300,"revisions":300,"carried_for_one_person":0,"left_behind":0,"state":"done"} | [stands] | exit 0
W5-R009 [m] show | `show --workspace big` | {"memories":300,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W5-R901 [i] B: two imports of one file at once, the first (typed outside t.sh) | `` | {"records":300,"revisions":300,"carried_for_one_person":0,"left_behind":0,"state":"done"} | [stands] | exit 0
W5-R902 [i] B: two imports of one file at once, the second | `` | {"records":300,"revisions":300,"carried_for_one_person":0,"left_behind":0,"state":"done"} | [stands] | exit 0
W5-R012 [i] show behind the two | `show --workspace big` | {"memories":300,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W5-R013 [i] the same command once more | `import --workspace big --from $S/carry5/big.mem` | {"records":300,"revisions":300,"carried_for_one_person":0,"left_behind":0,"state":"done"} | [stands] | exit 0
W5-R014 [i] show | `show --workspace big` | {"memories":300,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W5-R910 [b] B: import of 300 ended by a real SIGINT 300 ms behind its start (rig/intr.ts) | `` | - | - | exit SIGINT
W5-R016 [b] show behind the interrupt | `show --workspace big` | {"memories":84,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W5-R017 [b] the same command again | `import --workspace big --from $S/carry-b/big.mem` | {"records":300,"revisions":300,"carried_for_one_person":0,"left_behind":0,"state":"done"} | [stands] | exit 0
W5-R018 [b] show | `show --workspace big` | {"memories":300,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W5-R019 [c] D: a file that the user may not read (mode 000) | `import --workspace big --from $S/carry-c/noread.mem` | - | import refused with file_not_read; nothing was written | exit 1
W5-R020 [c] E: a directory in the file's place | `import --workspace big --from $S/carry-c` | - | import refused with file_not_read; nothing was written | exit 1
W5-R021 [c] E: an empty file | `import --workspace big --from $S/carry-c/empty.mem` | - | import refused: the file is not whole; nothing was written | exit 1
W5-R022 [c] show: nothing arrived | `show --workspace big` | {"memories":0,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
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
