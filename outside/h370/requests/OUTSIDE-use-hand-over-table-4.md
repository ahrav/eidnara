OUTSIDE use: the hand-over's table, part 4 of 6 (the far side at the head of ticket #2304's branch)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h370 (use, usability), host x86_64; the key of the records stands in part 1 (`OUTSIDE-use-hand-over-table-1.md`).

### The far side at the head of the open branch `eid/eid-1/2304-workspace-import` (960b51ea0 of 18:42 UTC; a replay of the seat's findings alone)

A release build of that head by the README's Install block in a worktree of its own (`eidnara-host --version`: `sha256: 2e76f2556c4a032148c0c84496c28c27e8452b6ae30a130ac7d08f85186f6285`), a data root `d` served by a daemon of that build, with the host's workspaces `alpha` (4 memories, another organization's) and `gamma` (3) and the project `$Q/alpha` (2). The files are the ones that the default branch's build wrote in the walk. I read the branch's change of the README and of two source files with `git diff`, and no page of a pull request. In R05 the act's own workspace is `alpha` of root `d`, by the person's choice of id. In R06 the rows of `alpha` that differ are 18 rows of the daemon's outbox for the 6 records of R05, gone from it; no row of a memory changed. The whole records: `out/replay-2304.log`.

In R09 to R11 the line ends with a `workspace show`, whose status the record's exit is; the same refusal of the import exited 1 in R03 and R04. R12 and R13 are writes of the receiving root's own workspaces (in R12 the act's own workspace is `gamma`). R14 and its control stand below the table as they were typed, one write a line.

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
R09 [d] a workspace whose first memory was written by the README's own example statement, handed to a root where somebody ran that example too: read in under a new id
    $ host workspace import --workspace ws-1-from-a --operator op-h370 --from $F/ws-1.mem; host workspace show --workspace ws-1-from-a; host workspace show --workspace ws-1
    out: {"memories":0,"kept_for_one_person":0,"state":"open"} | {"memories":1,"kept_for_one_person":0,"state":"open"}
    err: import stopped at line 1: this data root already holds that memory's id, in another workspace or in a record that is hidden here; 0 lines are stored | read; nothing was written | read; nothing was written
    exit 0; show moved: nothing; neighbours d: rows equal;
R10 [d] the same file under the id that the root already has (ws-1)
    $ host workspace import --workspace ws-1 --operator op-h370 --from $F/ws-1.mem; host workspace show --workspace ws-1
    out: {"records":2,"revisions":2,"carried_for_one_person":0,"left_behind":0,"state":"done"} | {"memories":2,"kept_for_one_person":0,"state":"open"}
    err: each memory stands here as a seeded statement does: a read labels it as inferred; a search finds it, and it stands in no session's project-memory block | read; nothing was written
    exit 0; show moved: nothing; neighbours d: rows equal;
R11 [d] a workspace handed to a root whose workspace of the same id holds its own memory under the same name with another text: read in under that id
    $ host workspace import --workspace idw --operator op-h370 --from $F/idw.mem; host workspace show --workspace idw
    out: {"memories":1,"kept_for_one_person":0,"state":"open"}
    err: import refused: the workspace holds a memory of the file with another text; nothing was written | read; nothing was written
    exit 0; show moved: nothing; neighbours d: rows equal;
R12 [d] the other organization's own workspace gamma of root d writes a first memory under a name of its own choice (a01), as a control
    $ host gateway --seed '{"workspace":"gamma","existing_project":false,"write":{"put":{"name":"a01","memory":{"category":"FACT","summary":"zqDg91 gamma writes under the name a01","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}'
    out: {"object_id":"mem_5901284b4244c35f9072ff9f9b6f88aa","revision":1}
    err: (nothing)
    exit 0; show moved: d:gamma=3/0o->4/0o; neighbours d: DIFFER ( D-gamma 31->40 DIFFER );
R13 [d] the other organization's own workspace alpha of root d writes a memory under the name a01 (the file of the foreign alpha, read in under alpha-from-a in R01, held a memory of that name)
    $ host gateway --seed '{"workspace":"alpha","existing_project":false,"write":{"put":{"name":"a01","memory":{"category":"FACT","summary":"zqDa91 the other alpha writes under the name a01","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}'
    out: (nothing)
    err: seeding rejected (invalid: already_exists); nothing was written
    exit 1; show moved: nothing; neighbours d: rows equal;
```

```
## R14 (root d, the build of 960b51ea0) [21:34:16]
means: the other organization's own workspace alpha of root d, which held 4 memories of its own before anything arrived, writes one memory under each name that the foreign alpha's writers had used on root a, and under one name that they had not (a99); the foreign alpha stands on this root under the id alpha-from-a since R01 and R02
name a99: exit 0 {"object_id":"mem_2de417318515c04872231eb590d1ebff","revision":1}
name probe-1: exit 1 eidnara-host gateway: seeding rejected (invalid: already_exists); nothing was written
name a01: exit 1 eidnara-host gateway: seeding rejected (invalid: already_exists); nothing was written
name a02: exit 1 eidnara-host gateway: seeding rejected (invalid: already_exists); nothing was written
name a03: exit 1 eidnara-host gateway: seeding rejected (invalid: already_exists); nothing was written
name a04: exit 1 eidnara-host gateway: seeding rejected (invalid: already_exists); nothing was written
name a05: exit 1 eidnara-host gateway: seeding rejected (invalid: already_exists); nothing was written
name a06: exit 1 eidnara-host gateway: seeding rejected (invalid: already_exists); nothing was written
name a07: exit 1 eidnara-host gateway: seeding rejected (invalid: already_exists); nothing was written
name a08: exit 1 eidnara-host gateway: seeding rejected (invalid: already_exists); nothing was written
name a09: exit 1 eidnara-host gateway: seeding rejected (invalid: already_exists); nothing was written
name a10: exit 0 {"object_id":"mem_7505dd3c91d3bc048217d87a77f414ee","revision":1}
name a11: exit 0 {"object_id":"mem_2bf781b1437f8a31cf069f1606dd8723","revision":1}
name a12: exit 0 {"object_id":"mem_669ef2294a549a7f08257f7243bcec61","revision":1}
name a13: exit 0 {"object_id":"mem_47c3639f5a4c33302f376cd2ed8e039d","revision":1}
name a15: exit 1 eidnara-host gateway: seeding rejected (invalid: already_exists); nothing was written
name a16: exit 1 eidnara-host gateway: seeding rejected (invalid: already_exists); nothing was written
## control for R14 on root b (the build of the default branch; the same foreign alpha stands there behind the put-backs F03 to F05, under new keys) [21:34:39]
name a01: exit 0 {"object_id":"mem_901e046d20b382008bdd30876e8d519d","revision":1}
name a02: exit 0 {"object_id":"mem_42627963b07e114a1c533912692cef89","revision":1}
name a16: exit 0 {"object_id":"mem_874c4f9115c796237363d847204250bf","revision":1}
```
