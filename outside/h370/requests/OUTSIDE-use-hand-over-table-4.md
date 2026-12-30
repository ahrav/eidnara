OUTSIDE use: the hand-over's table, part 4 of 5 (the far side at the head of ticket #2304's branch, the prototype's lines, and the second pass)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h370 (use, usability), host x86_64; the key of the records stands in part 1 (`OUTSIDE-use-hand-over-table-1.md`).

### The far side at the head of the open branch `eid/eid-1/2304-workspace-import` (960b51ea0 of 18:42 UTC; a replay of the seat's findings alone)

A release build of that head by the README's Install block in a worktree of its own (`eidnara-host --version`: `sha256: 2e76f2556c4a032148c0c84496c28c27e8452b6ae30a130ac7d08f85186f6285`), a data root `d` served by a daemon of that build, with the host's workspaces `alpha` (4 memories, another organization's) and `gamma` (3) and the project `$Q/alpha` (2). The files are the ones that the default branch's build wrote in the walk. I read the branch's change of the README and of two source files with `git diff`, and no page of a pull request. In R05 the act's own workspace is `alpha` of root `d`, by the person's choice of id. In R06 the rows of `alpha` that differ are 18 rows of the daemon's outbox for the 6 records of R05, gone from it; no row of a memory changed. The whole records: `out/replay-2304.log`.

```
R01 [d] read the carried file in under an id that holds nothing, as the branch's README says
    $ host workspace import --workspace alpha-from-a --operator op-h370 --from $F/alpha.mem
    out: {"records":13,"revisions":16,"carried_for_one_person":0,"left_behind":2,"state":"done"}
    err: each memory stands here as a seeded statement does: a read labels it as inferred; a search finds it, and it stands in no session's project-memory block; 1 of them without their author, since no `--principal` names that person | left behind are records kept for a person whom no --principal named
    exit 0; show moved: d:alpha-from-a=0/0o->12/0o; neighbours d: rows equal;
R02 [d] the same import once more, now with the two people named, as the first run's line asks
    $ host workspace import --workspace alpha-from-a --operator op-h370 --from $F/alpha.mem --principal alice=alice --principal bob=robert
    out: {"records":15,"revisions":18,"carried_for_one_person":2,"left_behind":0,"state":"done"}
    err: each memory stands here as a seeded statement does: a read labels it as inferred; a search finds it, and it stands in no session's project-memory block
    exit 0; show moved: d:alpha-from-a=12/0o->14/2o; neighbours d: rows equal;
R03 [d] the same file to a second id of the same root, with the names at the first run (a copy for a second team)
    $ host workspace import --workspace alpha-named --operator op-h370 --from $F/alpha.mem --principal alice=alice --principal bob=robert
    out: (nothing)
    err: import stopped at line 1: this data root already holds that memory's id, in another workspace or in a record that is hidden here; 0 lines are stored
    exit 1; show moved: nothing; neighbours d: rows equal;
R04 [d] the file read in under the id that the other organization already uses on this root (alpha, 4 memories of its own)
    $ host workspace import --workspace alpha --operator op-h370 --from $F/alpha.mem
    out: (nothing)
    err: import stopped at line 1: this data root already holds that memory's id, in another workspace or in a record that is hidden here; 0 lines are stored
    exit 1; show moved: nothing; neighbours d: rows equal;
R05 [d] the project's file read in under the id that the other organization already uses on this root (alpha, 4 memories of its own), no look before
    $ host workspace import --workspace alpha --operator op-h370 --from $F/p-alpha.mem
    out: {"records":6,"revisions":6,"carried_for_one_person":0,"left_behind":1,"state":"done"}
    err: each memory stands here as a seeded statement does: a read labels it as inferred; a search finds it, and it stands in no session's project-memory block | left behind are records kept for a person whom no --principal named
    exit 0; show moved: d:alpha=4/0o->10/0o; neighbours d: DIFFER ( D-alpha 40->94 DIFFER );
R06 [d] the largest file that the export writes (8,192 revisions, 2,585,496 bytes) read in
    $ time host workspace import --workspace big --operator op-h370 --from $F/big.mem
    out: {"records":8192,"revisions":8192,"carried_for_one_person":0,"left_behind":0,"state":"done"}
    err: each memory stands here as a seeded statement does: a read labels it as inferred; a search finds it, and it stands in no session's project-memory block | real	0m53.168s | user	0m0.451s | sys	0m0.343s
    exit 0; show moved: d:big=0/0o->8192/0o; neighbours d: DIFFER ( D-alpha 112->94 DIFFER );
R07 [d] the empty file of the mistyped id read in
    $ host workspace import --workspace empty --operator op-h370 --from $F/alhpa.mem
    out: {"records":0,"revisions":0,"carried_for_one_person":0,"left_behind":0,"state":"done"}
    err: each memory stands here as a seeded statement does: a read labels it as inferred; a search finds it, and it stands in no session's project-memory block
    exit 0; show moved: nothing; neighbours d: rows equal;
R08 [d] the file that was written for the id beta beside the project alpha, read in as beta
    $ host workspace import --workspace beta --operator op-h370 --from $F/beta.mem
    out: (nothing)
    err: import stopped at line 1: this data root already holds that memory's id, in another workspace or in a record that is hidden here; 0 lines are stored
    exit 1; show moved: nothing; neighbours d: rows equal;
```


### The receiving side of the harness walk at the same head, installed from its own five tarballs (Pi 1.12.0, the scripted model; `rig/harness-2304.sh`, `out/harness-2304.log`)

A data root `h` started by a Pi session of that install, with a neighbour `$S/w5/delta` of 3 rules and the project's new place `$S/w5/alpha`. The file is `w-alpha.mem` of the default branch's build (G03).

| moment on root `h`, project `$S/w5/alpha` | `workspace show` | the next Pi session's block | the list, or a Find |
|---|---|---|---|
| before | 0 | 0 bytes | |
| behind `workspace import ... --directory $S/w5/alpha ... --from $S/far/w-alpha.mem` (`"records":3,"revisions":4,...,"state":"done"`, exit 0) | 3 | 0 bytes | 3 entries, each "not in block", under the keys of the giving root |
| behind stating the 3 rules again | 6 | 681 bytes, 3 rules | |
| behind `mark_stale` on the stated copy of the friday rule | | 586 bytes, 2 rules | a Find for "friday": 2 results, `[outdated]` the stated copy and `[inferred]` the imported twin |

The neighbour's block: 658 bytes, `ed0ecd4017d677b9`, at three probes (before, behind the import, behind the mark).

### The prototype's lines (commit d5e4c287b on the seat's branch, typed against the daemons of the default branch's build; `out/replay-prototype.log`)

```
$ [a] host workspace export --workspace alhpo --operator op-h370 --to $S/carry/alhpo.mem
stdout: 
stderr: eidnara-host workspace: nothing is stored under this workspace; nothing was written
exit: 1
$ [a] host workspace export --workspace beta --operator op-h370 --to $S/carry/beta-open.mem
stdout: 
stderr: eidnara-host workspace: archive the workspace first; nothing was written
exit: 1
$ [a] host workspace export --workspace alhpa --operator op-h370 --to $S/carry/alhpa-2.mem; wc -c < $S/carry/alhpa-2.mem
stdout: {"records":0,"revisions":0,"retired":0,"kept_for_one_person":0,"left_out":{"hidden":0,"disputed":0,"stale":0,"erased":0,"joined":0,"daemon_written":0},"state":"written"}
136
stderr: eidnara-host workspace: the file holds this workspace's memories and nothing of another; keep it as you keep the data root
exit: 0
$ [c] host workspace restore --workspace big --operator op-h370 >/dev/null 2>&1; $S/rig/bigput.sh c big 9001; host workspace archive --workspace big --operator op-h370 >/dev/null 2>&1; host workspace show --workspace big 2>/dev/null; host workspace export --workspace big --operator op-h370 --to $S/carry/big-2.mem
stdout: {"memories":8193,"kept_for_one_person":0,"state":"archived","operator":"op-h370","at":"2026-12-30T21:17:52Z"}
stderr: eidnara-host workspace: the workspace holds more than one export can carry (8192 revisions at most); it stays archived until `workspace restore`; nothing was written
exit: 1
```

### The export beside a daemon that is stopped, and right behind its start (`out/export-beside-a-stopped-daemon.log`)

Beside a stopped daemon the export answers `export refused with daemon_unreachable; nothing was written`, exit 1. Right behind a start it answered `export refused with store_starting; nothing was written` once, and 2 seconds later wrote the file; the archive stood across the stop and the start. Neither word has a next step in the section; the seeding mode's paragraph has one for `store_starting` ("the same statement is sent again").

### The second pass

Every line of a finding of the default branch's build was typed a second time from its start on fresh data roots (`a2`, `b2`, `c2`, the same build; `rig/replay.sh`, `out/replay.log`, 23 records). Each gave the same words and the same exit status as in the walk, with these differences: the erase that makes the world's erased memory answered `{"cause":"claim_artifacts","joined":[],"state":"pending"}` and exit 1 at its one run there (`done` in the walk), and the export behind it counted `"erased":1` all the same; the file of `alpha` is 6,128 bytes there and 6,134 in the walk, since one seeded text is 6 bytes shorter. The same counts: 15 records, 18 revisions, 1 retired, 2 kept for one person, 1 erased; the two exports of one workspace byte-equal; `beta.mem` and `p-alpha.mem` byte-equal; the mistyped id archived and written as an empty file of 136 bytes with exit 0; 14, 14 and 19 statements for the three put-backs with `14 / 0`, `14 / 2`, `14 / 2` and 13/13/13, 11/11/11, 11/12/12 results; 135 of 135 Reads of the file's keys `missing` (three put-backs, three readers, 15 keys); the delete `done` at its first run, the next write refused with `admission_policy` until the restore; three refusals with `directory_unresolved` and three answers behind `mkdir`; 8,193 memories refused, 8,192 written as 2,585,496 bytes. The lines against the head of ticket #2304's branch and the sessions of the harness walk ran once.

