OUTSIDE use: both-sides table, part 4 of 6: a workspace of 300, an interrupt, odd texts, masked values, a writer whom no line counts, 48 records

## What I need

Nothing. This is an outside seat's result table for the lead, in six parts; the findings are requests of their own. Part 1 says how to read a record and what the short names stand for.

## What I have

Seat h482 (use, usability), the build and the form of a record as in part 1.

### `walk5.log` (W5): a workspace of 300 memories (root n to o, m, i, b), an interrupt, two imports at once, files that cannot be read, a root with no daemon (r) and one whose daemon was stopped (l), odd texts, masked values, a writer whom no line counts

300 seeding statements took 5.8 s, the export 0.04 s for a file of 102,930 bytes and 302 lines, the import 1.2 s; one run each, on this host, with nothing else typed under those roots. R900 to R902 and R910 were typed outside the recording script and are records of the same form. R900 shows nothing of a Ctrl-C: a background child of a non-interactive shell ignores SIGINT, so the import ran to its end. R910 is the valid one, by `rig/intr.ts`, which starts the import with default signal handling: ended by SIGINT 300 ms behind its start, both streams empty; 84 of 300 memories then stood and were served; the same command again stored the rest. R026 to R030: a workspace `odd` of 14 memories with text that is not plain prose (letters of three scripts, line feeds, quotes, an emoji, a control character, 60,000 letters in one summary, an empty summary, a category with spaces, three kinds of writer, a lineage of a host's own): the Find and the 14 Reads on root o behind the import are the bytes of root n before the archive (63,108 bytes, SHA-256 `13de2d9f91cad309...` both). R032 to R036: a workspace `sec` of 4 memories, two with a made-up value that the store masked at its write: the file carries the masked words, the import and the same command again answer `done`, and the answers of both roots are equal. R037 to R042: a workspace `auth` with one memory kept for `ana` and one that `carl` wrote for all (the finding `OUTSIDE-use-the-sections-import-line-drops-who-wrote-each-memory`, point 6); the Reads beside those records stand in the finding. R043 to R047: a slip on the giving root, the id mistyped (`alhpa`): the archive, the export of a file that holds no memory and its import each end with exit 0, the import with `"records":0` and `"state":"done"`; the seat h370 filed the export's side of this on 30 December (`OUTSIDE-use-export-advice-archives-a-mistyped-id`). `file-checks.txt` holds three sentences of the section against the files: the digest of the last line is the SHA-256 of the lines ahead of it in 4 of 4 files, 0 lines of the file of `alpha` and of P/proj carry a marker of another workspace, and the export leaves the file at mode 600.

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
W5-R023 [r] a new machine: a data root under which no daemon was ever started; the section's import | `import --workspace big --from $S/carry-r/big.mem` | - | import refused with daemon_unreachable; nothing was written | exit 1
W5-R024 [r] show there | `show --workspace big` | - | show refused with daemon_unreachable; nothing was written | exit 1
W5-R025 [l] a data root whose daemon was stopped (root l): the import | `import --workspace big --from $S/carry-r/big.mem` | - | import refused with daemon_unreachable; nothing was written | exit 1
W5-R026 [n] odd: show | `show --workspace odd` | {"memories":14,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W5-R027 [n] odd: archive | `archive --workspace odd` | {"state":"archived","at":"2026-12-31T23:03:54Z"} | [archived] | exit 0
W5-R028 [n] odd: export | `export --workspace odd --to $S/carry5/odd.mem` | {"records":14,"revisions":14,"retired":0,"kept_for_one_person":0,"left_out":all 0,"state":"written"} | [written] | exit 0
W5-R029 [o] odd: import on o | `import --workspace odd --from $S/carry5/odd.mem` | {"records":14,"revisions":14,"carried_for_one_person":0,"left_behind":0,"state":"done"} | [stands] | exit 0
W5-R030 [o] odd: show on o | `show --workspace odd` | {"memories":14,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W5-R031 [n] odd: restore on n to read it again | `restore --workspace odd` | {"state":"open"} | [open again] | exit 0
W5-R032 [n] sec: archive | `archive --workspace sec` | {"state":"archived","at":"2026-12-31T23:04:38Z"} | [archived] | exit 0
W5-R033 [n] sec: export (4 memories, two with a value that the store masked at their write) | `export --workspace sec --to $S/carry5/sec.mem` | {"records":4,"revisions":4,"retired":0,"kept_for_one_person":0,"left_out":all 0,"state":"written"} | [written] | exit 0
W5-R034 [o] sec: import on o | `import --workspace sec --from $S/carry5/sec.mem` | {"records":4,"revisions":4,"carried_for_one_person":0,"left_behind":0,"state":"done"} | [stands] | exit 0
W5-R035 [o] sec: the same command again | `import --workspace sec --from $S/carry5/sec.mem` | {"records":4,"revisions":4,"carried_for_one_person":0,"left_behind":0,"state":"done"} | [stands] | exit 0
W5-R036 [n] sec: restore n | `restore --workspace sec` | {"state":"open"} | [open again] | exit 0
W5-R037 [n] auth: show (one memory kept for ana; one that carl wrote for all) | `show --workspace auth` | {"memories":3,"kept_for_one_person":1,"state":"open"} | [read] | exit 0
W5-R038 [n] auth: archive | `archive --workspace auth` | {"state":"archived","at":"2026-12-31T23:07:45Z"} | [archived] | exit 0
W5-R039 [n] auth: export | `export --workspace auth --to $S/carry5/auth.mem` | {"records":3,"revisions":3,"retired":0,"kept_for_one_person":1,"left_out":all 0,"state":"written"} | [written] | exit 0
W5-R040 [o] auth: the first import names the one person whom the lines count | `import --workspace auth --from $S/carry5/auth.mem --principal 'ana=anna'` | {"records":3,"revisions":3,"carried_for_one_person":1,"left_behind":0,"state":"done"} | [stands] | exit 0
W5-R041 [o] auth: show on o | `show --workspace auth` | {"memories":3,"kept_for_one_person":1,"state":"open"} | [read] | exit 0
W5-R042 [o] auth: a later import that names carl too | `import --workspace auth --from $S/carry5/auth.mem --principal 'ana=anna' --principal 'carl=carl'` | {"records":3,"revisions":3,"carried_for_one_person":1,"left_behind":0,"state":"done"} | [stands] | exit 0
W5-R043 [n] a slip on the giving root: the id mistyped (alhpa); show | `show --workspace alhpa` | {"memories":0,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W5-R044 [n] archive of the mistyped id | `archive --workspace alhpa` | {"state":"archived","at":"2026-12-31T23:13:30Z"} | [archived] | exit 0
W5-R045 [n] export of the mistyped id | `export --workspace alhpa --to $S/carry5/alhpa.mem` | {"records":0,"revisions":0,"retired":0,"kept_for_one_person":0,"left_out":all 0,"state":"written"} | [written] | exit 0
W5-R046 [o] the file that holds no memory, read in on o | `import --workspace alpha2 --from $S/carry5/alhpa.mem` | {"records":0,"revisions":0,"carried_for_one_person":0,"left_behind":0,"state":"done"} | [stands] | exit 0
W5-R047 [o] show on o | `show --workspace alpha2` | {"memories":0,"kept_for_one_person":0,"state":"open"} | [read] | exit 0
W5-R048 [n] restore the mistyped id on n | `restore --workspace alhpa` | {"state":"open"} | [open again] | exit 0
```
