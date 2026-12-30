OUTSIDE use: at the head of ticket #2304's branch a workspace read in under another id takes its names from the receiving root's workspace of the old id (12 of 16 writes refused)

## What I need

Nothing. This is an outside seat's finding for the lead. It describes the open branch of a ticket in work (`eid/eid-1/2304-workspace-import`, head 960b51ea0 of 18:42 UTC), which I built and typed against as a replay of the seat's hand-over; I read its README change and two source files with `git diff` and no page of a pull request. Nothing here stands on the default branch, whose build has no command that reads a file.

## What I have

Seat h370 (use, usability), host x86_64 by `uname -m`, for the source's statement O2.6 ("transferred ... without touching another workspace"). The file is the one that a release build of the default branch at e39478d2b wrote for the host's workspace `alpha` of root `a` (16 names written, 15 records in the file). The receiving root `d` is served by a release build of 960b51ea0 (`eidnara-host --version`: `sha256: 2e76f2556c4a032148c0c84496c28c27e8452b6ae30a130ac7d08f85186f6285`) and held, before anything arrived, another organization's own workspace `alpha` with 4 memories under names of its own, a workspace `gamma` and a project.

### What a key is

A memory's key is a function of its workspace's id and the write's name, and for a write under an author of that name too. It is no function of the text or of the data root. Three seeding `put`s on the default branch's build:

```
root a, workspace idw,  name idtest, "zqAi01 one text on root a"                           -> mem_935876924c91cf45b95f85cc758ae1d1
root b, workspace idw,  name idtest, "zqBi01 quite another text on root b"                 -> mem_935876924c91cf45b95f85cc758ae1d1
root b, workspace idw2, name idtest, "zqBi02 the same name in another workspace of root b" -> mem_30ede91e6446df2d321717c9ef8d1da8
```

and the README's own example statement (`"workspace":"ws-1" ... "name":"first"`) printed `mem_0f636002085af83afb14462a82143fda` on root `a` and on root `d`. In the code: `commit_of` in `crates/portable-gateway/src/seed.rs` (`digest(&["put", name])` over the root of the workspace and, for an author, the principal; `object_id = format!("mem_{}", &key[..32])`). A store holds a key once, whatever workspace it stands in. The import keeps each memory's key ("Each memory keeps its key and its revisions", the branch's README) under whatever id `--workspace` names. Three things follow, each by a run (`out/replay-2304.log`).

### 1. The neighbour is touched: its own later writes are refused

The foreign `alpha` was read in under a new id, `alpha-from-a` (records R01 and R02: `done`, 15 records). Then the receiving root's own workspace `alpha`, which the import did not name, wrote one memory under each of the 16 names that the foreign alpha's writers had used, and under one that they had not (record R14):

```
name a99: exit 0 {"object_id":"mem_2de417318515c04872231eb590d1ebff","revision":1}
name probe-1: exit 1 eidnara-host gateway: seeding rejected (invalid: already_exists); nothing was written
name a01: exit 1 eidnara-host gateway: seeding rejected (invalid: already_exists); nothing was written
... a02 to a09, a15, a16: the same line
name a10: exit 0   name a11: exit 0   name a12: exit 0   name a13: exit 0
```

12 of 16 writes of the other organization's workspace are refused, with a word that names no cause and no workspace. The four that went through are the three names that root `a` had written under an author (their key holds the author) and the one whose memory was erased on root `a` and left out of the file. Two controls: on root `d` the workspace `gamma` wrote under the name `a01` with exit 0 (record R12); and on root `b`, where the same foreign alpha stands behind the default branch's put-backs under new keys, the other organization's `alpha` wrote under `a01`, `a02` and `a16` with exit 0 each.

So at this head the statement is not met: a workspace handed to a data root changes what another workspace of that root can do, for good (an erase and a delete keep the ids, as the branch's README says of the giving root).

### 2. Where the neighbour was first, the file can be read in under no id

Root `d` held a workspace `ws-1` with one memory, written by the README's example statement; so did root `a`, with a second memory beside it. The file of a's `ws-1`, read in under a new id (record R09):

```
$ host workspace import --workspace ws-1-from-a --operator op-h370 --from $F/ws-1.mem
stderr: eidnara-host workspace: import stopped at line 1: this data root already holds that memory's id, in another workspace or in a record that is hidden here; 0 lines are stored
```

Under the id that the root already has, with the same text there (R10), it answers `done` with `"records":2`, and the two workspaces are one from then on. With another text there (record R11, a workspace `idw` with its own memory under the name `idtest`):

```
$ host workspace import --workspace idw --operator op-h370 --from $F/idw.mem
stderr: eidnara-host workspace: import refused: the workspace holds a memory of the file with another text; nothing was written
```

Neither refusal has a way on, and there is none: no id that the person can give makes the file readable, since the key travels with it.

### 3. The refusals tell one workspace of another

The line of R09 says that "this data root already holds that memory's id, in another workspace". And the `already_exists` of point 1 lets a writer of the receiving root's `alpha` learn which names a workspace that it cannot read has used (12 answers of 16 here). The contract keeps workspaces apart within a data root; these two lines are a word across that line.

### How likely the equal names are

A memory that capture took from a session has a key of its session and message, and no two roots share one. Equal keys on two roots need a writer that chooses names: the seeding mode today (the README's example is the plainest case: every reader who ran it holds `ws-1` / `first`), a host's fixtures, and the contract's `write` once it lands, wherever one host serves two organizations from two data roots, as the contract's Deployment section has it do, with workspace ids and names of its own making.

### What I would change (the lead's and the ticket's to weigh)

1. Decide what the import's `--workspace` means. If keys stay ("keys and revisions are unchanged"), a memory can stand only under the id that its key was made for: the import then takes no other id than the file's own (which needs the file to name its workspace, finding `OUTSIDE-use-the-file-names-no-workspace`), refuses where that workspace holds memory of its own, and the README says that a root which uses the id cannot take the hand-over. If the import is to serve another id, the memories get keys of that id, and the README says that a host's saved keys end there.
2. Whichever is chosen, the refusal for a neighbour's write says no more than a reused key says today, and the import's line does not speak of "another workspace".
3. A test of the kind that `crates/daemon/tests/workspace_lifecycle/isolation.rs` holds: behind an import under another id, a write of the old id's workspace under a name of the file is taken.

### What shows it

`~/research/outside/out/replay-2304.log` (R01, R02, R09 to R14 and the control on root `b`), `out/served-d-idw-after-import.txt`, `out/keys.txt` (the seeding answers of the three `idw` statements); the same under `outside/h370/` on the branch `eid-outside/eid-1/outside-h370-usability`.

### Limits

One host, at the branch's head of 18:42 UTC; it can have moved since. The import under another id and the 17 writes of the old id's workspace ran twice, the second time on a fresh data root `d2` of the same build where no workspace `alpha` stood before: again 12 of 16 refused with `already_exists`, the same four and the control taken; so a workspace that is first made under the old id after the hand-over is held to the same loss. The other lines ran once. Unmapped workspaces alone: I did not try a project handed to a root where the same path holds seeded memories of the same names. The receiving root's own writes were seeding statements; the memory tool's and capture's writes there were not tried against the imported keys.
