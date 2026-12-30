OUTSIDE use: the hand-over's table, part 3 of 4 (a project that a harness works in, and the far side at the head of ticket #2304's branch)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h370 (use, usability), host x86_64; the key of the records stands in part 1 (`OUTSIDE-use-hand-over-table-1.md`).

### A project that a harness works in (the build of the default branch at e39478d2b, installed by the README's Install block; Pi 1.12.0; the scripted model of the seats h339 and h342)

Root `e` is the machine that gives: the projects `$W/alpha` (the one handed over: 4 memories, 3 of them rules in the block, 1 marked stale, one rule corrected once; two typed sentences that are no rule) and `$W/beta` (the neighbour, its Pi session open throughout). Root `f` is the machine that receives: a neighbour `$W2/delta` (3 rules) and the project's new place `$W2/alpha`. `host` is the installed product's `eidnara-host`. G09 is typed in the shell of the installed product, with `eidnara-host` by its bare name as the section writes it. In G07 and G08 the act's own project is `$W/beta`, which the comparison lists as the neighbour of `$W/alpha`: the rows that differ there are the archive's and the restore's own commits and receipts for it. The whole records: `out/harness-walk.log`; every operation of the sessions with its answer: `out/stage.jsonl`.

What a next Pi session of a place is given (a new session types "hello probe"; the `<project-memory>` block of its first request, `rig/probe.sh`):

| probe | when | block | made-up words in it |
|---|---|---|---|
| `e-alpha-0` | root `e`, `$W/alpha`, before the hand-over | 681 bytes, `33adc0c9ac047483` | zq1a01 zq1a04 zq1a05 |
| `e-beta-0` | root `e`, `$W/beta`, before | 753 bytes, `4ed5100fa2babe6b` | zq2b01 zq2b02 zq2b03 zq2b04 |
| `e-beta-1` | `$W/beta`, behind the archive and the export of alpha (G02, G03) | 753 bytes, `4ed5100fa2babe6b` | the same four |
| `e-alpha-2` | `$W/alpha`, behind its delete and restore (G05, G06) | 0 bytes | |
| `e-beta-2` | `$W/beta`, behind G05 and G06 | 753 bytes, `4ed5100fa2babe6b` | the same four |
| `f-alpha-0` | root `f`, `$W2/alpha`, before anything arrived | 0 bytes | |
| `f-delta-0` | root `f`, `$W2/delta`, before | 658 bytes, `5d251c43fbe09656` | zq3d01 zq3d02 zq3d03 |
| `f-alpha-1` | `$W2/alpha`, behind the put-back (G04; `show` reads 3) | 0 bytes | |
| `f-delta-1` | `$W2/delta`, behind G04 | 658 bytes, `5d251c43fbe09656` | the same three |
| `f-alpha-2` | `$W2/alpha`, behind stating the 3 rules again (`show` reads 6) | 681 bytes, `7495c015fa4c231e` | zq1a01 zq1a04 zq1a05 |
| `f-alpha-3` | behind a correction of one rule (`show` reads 5) | 680 bytes | zq1a01 zq1a04 zq1a06 |
| `f-alpha-4` | behind `mark_stale` on the stated copy of zq1a04 (`show` reads 5) | 585 bytes | zq1a01 zq1a06 |
| `e-beta-3` | root `e`, `$W/beta`, behind two marks of its own, its archive, export and restore (G07, G08) | 656 bytes | zq2b01 zq2b02 zq2b03 |

The file `w-alpha.mem` (G03): 3 records in 4 revisions, the made-up words zq1a01, zq1a02 (the corrected text), zq1a04, zq1a05; 0 of the 2 typed sentences that are no rule (zq1n01, zq1n02); the rule marked stale (zq1a03) left out and counted. The file `w-beta.mem` (G07): 3 records, the two that the person had rejected and quarantined left out and counted as `"hidden":2`.

```
G01 [e] look at the project before the hand-over (its Pi session is closed; the neighbour's is open)
    $ host workspace show --workspace alpha --directory $W/alpha
    out: {"memories":4,"kept_for_one_person":0,"state":"open","root":"$S/w/alpha"}
    err: read; nothing was written
    exit 0; show moved: nothing; neighbours e: rows equal;
G02 [e] archive the project by its directory
    $ host workspace archive --workspace alpha --directory $W/alpha --operator op-h370
    out: {"state":"archived","at":"2026-12-30T20:49:18Z"}
    err: the workspace is archived; its memory is kept and its people are served as with memory off; `workspace restore` ends it
    exit 0; show moved: e:w/alpha=4/0o->4/0a; neighbours e: rows equal;
G03 [e] write it to a file
    $ host workspace export --workspace alpha --directory $W/alpha --operator op-h370 --to $C/w-alpha.mem
    out: {"records":3,"revisions":4,"retired":0,"kept_for_one_person":0,"left_out":{"hidden":0,"disputed":0,"stale":1,"erased":0,"joined":0,"daemon_written":0},"state":"written"}
    err: the file holds this workspace's memories and nothing of another; keep it as you keep the data root
    exit 0; show moved: nothing; neighbours e: rows equal;
G04 [f] on the machine that receives, where the project stands at another path: the README's put-back with the file as the record, every member of each line as the file has it (category, texts, source kind, lineage), every revision in its order, with the project's directory
    $ export -f host; $S/rig/putback.sh $F/w-alpha.mem alpha $W2/alpha names
    out:   rc=0 {"object_id":"mem_a58774f6bf1b9d63d07434dc00a106de","revision":1} |   rc=0 {"object_id":"mem_ccdcde90776d0a84c59948ce815f559a","revision":1} |   rc=0 {"object_id":"mem_79f656aa3b0cf281deb3d491ba88343d","revision":1} |   rc=0 {"object_id":"mem_6d3c6d7c7bb939760b0050618110dd08","revision":2} | lines of the file read: 4; statements sent: 4; answered with exit 0: 4
    err: (nothing)
    exit 0; show moved: f:w2/alpha=0/0o->3/0o; neighbours e: rows equal; f: rows equal;
G05 [e] end the project's memory on the machine that gave it
    $ host workspace delete-memory --workspace alpha --directory $W/alpha --operator op-h370
    out: {"joined":[],"state":"done"}
    err: the delete is applied; it does not reach the stored history and prompt text of a session, the project's notes, a stored source message of a session that stands, a page that an earlier build freed, or a copy of a waiting message's text in a gap of the Memory Store's file
    exit 0; show moved: e:w/alpha=4/0a->0/0a; neighbours e: rows equal; f: rows equal;
G06 [e] and end the archive, so that the path is free
    $ host workspace restore --workspace alpha --directory $W/alpha --operator op-h370
    out: {"state":"open"}
    err: the workspace is open again; the memory that it holds is served as before the archive
    exit 0; show moved: e:w/alpha=0/0a->0/0o; neighbours e: rows equal; f: rows equal;
G07 [e] a second project of the same root, with its Pi session open: two of its five rules marked by the person (one rejected, one quarantined); archive and write the file
    $ host workspace archive --workspace beta --directory $W/beta --operator op-h370; host workspace export --workspace beta --directory $W/beta --operator op-h370 --to $C/w-beta.mem
    out: {"state":"archived","at":"2026-12-30T21:00:34Z"} | {"records":3,"revisions":3,"retired":0,"kept_for_one_person":0,"left_out":{"hidden":2,"disputed":0,"stale":0,"erased":0,"joined":0,"daemon_written":0},"state":"written"}
    err: the workspace is archived; its memory is kept and its people are served as with memory off; `workspace restore` ends it | the file holds this workspace's memories and nothing of another; keep it as you keep the data root
    exit 0; show moved: e:w/beta=5/0o->5/0a; neighbours e: DIFFER ( N-w/beta 182->186 DIFFER ); f: rows equal;
G08 [e] end the archive of the second project again
    $ host workspace restore --workspace beta --directory $W/beta --operator op-h370
    out: {"state":"open"}
    err: the workspace is open again; the memory that it holds is served as before the archive
    exit 0; show moved: e:w/beta=5/0a->5/0o; neighbours e: DIFFER ( N-w/beta 184->188 DIFFER ); f: rows equal;
G09 [e] the section's command typed as it stands, in the shell of the installed product (the README's install directory, its node_modules/.bin on the PATH)
    $ cd $S/i; export PATH="$PWD/node_modules/.bin:$PATH"; eidnara-host workspace show --workspace alpha --directory $W/alpha; eidnara workspace show --workspace alpha --directory $W/alpha 2>&1 | head -3
    out: Unknown command: workspace |   Eidnara CLI
    err: bash: line 1: eidnara-host: command not found
    exit 0; show moved: nothing; neighbours e: rows equal; f: rows equal;
```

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
