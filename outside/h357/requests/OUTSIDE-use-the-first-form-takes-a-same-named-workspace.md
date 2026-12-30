OUTSIDE use: the README's first form of archive and delete, typed for a harness's project, takes the memory of a host's workspace of the same name where the data root holds one (5 memories archived, then 5 deleted, the project's 6 untouched)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h357 (use, ergonomics), host x86_64, for the source's statement O2.6. Build: the default branch at efdde66b39fda33d8e1c8f6b65875d3486300b73 (release build, `eidnara-host --version`: `sha256: 54e2ea1f0d2309b6867ec0a58ddf355bd84fc4e22e325d5be6cca6f78972f09e`). Data root `a` holds a workspace that a host binds under the id `alpha` (5 memories, seeded with `"workspace":"alpha","existing_project":false`) and a project that a harness would work in at `$P/alpha` (6 memories, seeded with `"directory":"$P/alpha","existing_project":true`), which its people call alpha as well. Records in `~/research/outside/slips.log` and under `outside/h357/` on the branch `eid-outside/eid-1/outside-h357-ergonomics`.

Seat h342 filed the neighbouring case (`OUTSIDE-use-archive-says-archived-for-an-id-that-holds-nothing`): with the project's name in the id's place the command says "archived" and archives nothing. On a data root where a host's workspace has that id, the same slip is not empty: it takes another workspace's memory.

**What ran.** The operator means the project and types the form that the README gives first ("To take one workspace's memory out of use and keep it, archive it: `eidnara-host workspace archive --workspace <id> --operator <id>`"; "`eidnara-host workspace delete-memory --workspace <id> --operator <id>` erases every memory of one workspace").

```
B01 $ host workspace archive --workspace alpha --operator op-1
    {"state":"archived","at":"2026-12-30T18:00:51Z"}
    eidnara-host workspace: the workspace is archived; its memory is kept and its people are served as with memory off; `workspace restore` ends it
    exit 0        moved: a:alpha 5 open -> 5 archived
    $ host workspace show --workspace alpha --directory $P/alpha
    {"memories":6,"kept_for_one_person":0,"state":"open","root":"$S/p/alpha"}
B02 $ host workspace delete-memory --workspace alpha --operator op-1
    {"cause":"claim_artifacts","joined":[],"state":"pending"}
    exit 1        moved: a:alpha 5 -> 0          (a:P/alpha 6 open, as before)
E05 $ host workspace delete-memory --workspace alpha ${DIR:+--directory "$DIR"} --operator op-1      (a script that adds --directory where DIR is set; DIR is not set)
    {"cause":"claim_artifacts","joined":[],"state":"pending"}
    exit 1        moved: a:alpha 5 -> 0
```

3 of 3: the host's workspace lost its memory (or its service), the project that the operator meant kept all 6 and stayed open, and the lines are the lines of the act typed right. The delete has no way back.

The same slip at creation, in the statement that the README gives for putting a deleted project's memory back ("with its `directory`, and `existing_project` as `true`, where the memory stood in a project"): with `existing_project` left out or `false` the memory lands in the host's workspace of that id.

```
H03 $ host gateway --seed '{"workspace":"alpha","directory":"$P/alpha","write":{"put":{"name":"h03","memory":{...}}}}'
    {"object_id":"mem_e46f97c58f2902dee5478f53e87d52eb","revision":1}      exit 0     moved: a:alpha 6 -> 7
H04 $ host gateway --seed '{"workspace":"alpha","directory":"$P/alpha","existing_project":false,"write":{"put":{"name":"h04","memory":{...}}}}'
    {"object_id":"mem_fab8d33b1c18990275b83b94353080cf","revision":1}      exit 0     moved: a:alpha 7 -> 8
    $ host workspace show --workspace alpha --directory $P/alpha
    {"memories":6,"kept_for_one_person":0,"state":"open","root":"$S/p/alpha"}
```

2 of 2: the project gained nothing and another workspace gained a memory that is not its own. The contract says so in its table ("`directory` without `existing_project` tells where the host's session runs and identifies nothing"); the seeding answer names neither place.

**For the statement O2.6.** In these 5 rows a workspace that the operator did not mean was archived, deleted or written to by one line, and the line that did it reads as the right one. The look that the README advises ("read the workspace first with `eidnara-host workspace show`") reads `"memories":5` for the id where the project would read 6: only a count that the operator remembered tells the two apart, since `show` for an id names no kind and no place.

**Where it stands.** `parse_memory_order` in `crates/daemon/src/bin/eidnara-host.rs` (line 658 at efdde66b3) takes `--directory` as optional; `operator_bind` in `crates/portable-gateway/src/delete.rs` (line 179) then binds the id unmapped. README lines 1358 to 1364 (the archive paragraph leads with the form without `--directory`) and 1566.

**What I would change.** (a) The answer of an archive, a restore and a delete carries the count of memories that the workspace held, so that 5 stands where the operator expects 6 and 0 where nothing is stored: the prototype on the seat's branch prints it (commit 78e8f260f; `OUTSIDE-use-prototype-the-line-names-what-it-took.md`, record RB01: `"memories_before":5` where the project reads 7). (b) The README's archive and delete paragraphs lead with the form for a harness's project (`--workspace any --directory <root>`), as seat h342 proposed, and say that an id without `--directory` names a host's workspace and never a harness's project. (c) For a seeding statement with a `directory` and no `existing_project: true`, one line on standard error: "the directory identifies nothing without existing_project: true; the memory is written to the workspace of the id".

**Limits.** One host, one build, one run of each line; the data root holds both kinds under one name because I made it so. A data root that the plugins alone use holds no host's workspace, and there the slip is seat h342's empty one. I did not run a harness session against either memory.

**The second pass.** Every record of this finding was typed a second time on fresh data roots of a second build of the same commit (`~/research/outside/slips-2.log`, `outside/h357/out/slips-2.log`): the same exit status, the same lines but for the times, and the same workspaces moved.
