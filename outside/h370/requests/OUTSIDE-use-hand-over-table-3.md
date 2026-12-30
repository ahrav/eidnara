OUTSIDE use: the hand-over's table, part 3 of 6 (a project that a harness works in)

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

The second hand-over of the project (G10, G11), with its Pi session left open: one rule typed before the archive (zq1a11) and one under it (zq1a12). The file `w-alpha-2.mem` holds zq1a11 alone, and its line counts the 4 records of the project's first life as `"erased":4`. Behind the delete and the restore the session took two more turns: `workspace show` read 0 memories 6 and 14 seconds later, and the next session's block was 0 bytes (`e-alpha-3`). So what is typed under an archive is not read into memory behind the hand-over's end, as the README's archive paragraph says since ticket #2270 landed (1 of 1).

The harness walk ran a second time from its start on fresh data roots, homes and projects (`rig/harness-replay.sh`, `rig/harness-replay-far.sh`, `out/harness-replay.log`), with the made-up words zq5, zq6, zq7: again 4 memories and a block of 681 bytes before; 3 records in 4 revisions and `"stale":1` in the file, 0 of the 2 typed sentences that are no rule; on the receiving root `show` 3 and a block of 0 bytes behind the put-back, `show` 6 and 681 bytes behind stating the rules again, 586 bytes behind the mark, and a Find for "friday" with two results, one `outdated` and its twin `inferred`; the neighbours' blocks the same bytes at every probe (753 bytes three times on the giving root, 658 bytes three times on the receiving one); the delete `done` at its first run. The first put-back of that pass sent 4 statements of which none was answered, a fault of the rig (its shell function had lost the program's path); the rules were then stated on a project that held nothing, where `show` read 3 and the same Find behind the same mark answered 1 result, `outdated`: the control for the twin.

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
G10 [e] a second hand-over of the project, this time with its Pi session left open: archive
    $ host workspace archive --workspace alpha --directory $W/alpha --operator op-h370
    out: {"state":"archived","at":"2026-12-30T21:13:41Z"}
    err: the workspace is archived; its memory is kept and its people are served as with memory off; `workspace restore` ends it
    exit 0; show moved: e:w/alpha=1/0o->1/0a; neighbours e: rows equal; f: rows equal;
G11 [e] write the file, delete, restore (the session has typed one rule under the archive)
    $ host workspace export --workspace alpha --directory $W/alpha --operator op-h370 --to $C/w-alpha-2.mem; host workspace delete-memory --workspace alpha --directory $W/alpha --operator op-h370; host workspace restore --workspace alpha --directory $W/alpha --operator op-h370
    out: {"records":1,"revisions":1,"retired":0,"kept_for_one_person":0,"left_out":{"hidden":0,"disputed":0,"stale":0,"erased":4,"joined":0,"daemon_written":0},"state":"written"} | {"joined":[],"state":"done"} | {"state":"open"}
    err: the file holds this workspace's memories and nothing of another; keep it as you keep the data root | the delete is applied; it does not reach the stored history and prompt text of a session, the project's notes [...] that stands, a page that an earlier build freed, or a copy of a waiting message's text in a gap of the Memory Store's file | the workspace is open again; the memory that it holds is served as before the archive
    exit 0; show moved: e:w/alpha=1/0a->0/0o; neighbours e: rows equal; f: rows equal;
```
