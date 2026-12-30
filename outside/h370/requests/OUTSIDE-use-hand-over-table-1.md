OUTSIDE use: the hand-over's table, part 1 of 4 (the key, and the walk on the giving root and the receiving root)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h370 (use, usability), host x86_64 by `uname -m`, 20:11 UTC on 30 December onward, for the source's statement O2.6. One person hands one workspace's memory to another data root by the README's section "Handing one workspace's memory to another data root" (on the default branch since #2303, 18:23 UTC on 30 December) and `docs/portable-contract.md`, on a release build of the default branch at e39478d2bd6974257ac84d897780a223775d3544 made by the README's Install block (`eidnara-host --version`: `sha256: 21f67d21d13c03862f7e24cdb8cb6e3852cc63c4349b08c10c98a589bb1a7c30`).

### The key

- A record is one line typed by the person, in three to five lines here: its id, the shell's data root and what the person means; the line; standard output; standard error (the prefix `eidnara-host workspace: ` taken off, lines joined with ` | `, a long one cut in its middle at `[...]`); the exit status, what `workspace show` saw move, and the neighbours' rows. The whole records, with `workspace show` of every workspace before and behind, stand in `~/research/outside/out/walk.log` and on the branch `eid-outside/eid-1/outside-h370-usability` under `outside/h370/out/`.
- `host` is the shell function of the README's pinned-build block: `eidnara-host` under the data root of that shell. `$S` is the seat's scratch directory, `$P` its projects, `$C` the folder to carry, `$F` the folder on the far side.
- Root `a` gives. Before the walk it held, each memory with a made-up word of its workspace: the host's workspace `alpha` (16 records: seven plain, one corrected once, one corrected twice, one retired, one kept for alice, one written under alice's name, one kept for bob, one whose text was erased in record W00, one that holds the same sentence under the same name as a memory of `beta`, one of another kind and lineage with a rationale), the host's workspaces `beta` (7, one kept for alice), `alpha-2` (3), `Alpha` (2) and, from 20:23, `big` (20), and the projects `$P/alpha` (7, one kept for alice) and `$P/beta` (4), both under the id of a host's workspace of the same name. Root `b` receives. It held the host's workspaces `alpha` (4, another organization's) and `gamma` (3) and the project `$Q/alpha` (2). Root `c` held one workspace `big` of 8,193 memories.
- `show moved`: the words `a:alpha=14/2o` read root, workspace, `memories` / `kept_for_one_person`, and `o` for open or `a` for archived, as `workspace show` printed them before and behind the record.
- `neighbours`: before and behind each record every row of both SQLite stores of root `a` and of root `b` was dumped (`rig/dump.ts`, read-only) and compared (`rig/cmp.ts`). A row belongs to a workspace where it holds the workspace's scope id, one of its made-up words, or an id that stands in a row beside its scope id. `rows equal` says that every row of every workspace other than `alpha` of root `a` (and, on root `b`, other than what arrived) was the same before and behind. A dump does not see a freed page or a file's unused bytes.
- In H05 and H06 the act's own workspace is the project `$P/alpha`, which the comparison lists as a neighbour of `alpha`: the 4 rows that differ in H05 are the archive's own commit and receipt for that project.

### The records, part 1: the giving root to the file, and the file on the receiving root

```
W00 [a] the world's last piece: one memory of alpha whose text is erased (the passphrase)
    $ host workspace erase-record --workspace alpha --key mem_47c3639f5a4c33302f376cd2ed8e039d --operator op-h370
    out: {"joined":[],"state":"done"}
    err: the erase is applied; it does not reach the stored history and prompt text of a session that was shown the memory, a stored source message that it cites and that its session or another memory still holds, or a page that an earlier build freed
    exit 0; show moved: a:alpha=15/2o->14/2o; neighbours a: rows equal; b: rows equal;
H01 [a] look at the workspace before the hand-over, as the README advises
    $ host workspace show --workspace alpha
    out: {"memories":14,"kept_for_one_person":2,"state":"open"}
    err: read; nothing was written
    exit 0; show moved: nothing; neighbours a: rows equal; b: rows equal;
H02 [a] the section's command as it stands in its first sentence, before the archive
    $ host workspace export --workspace alpha --operator op-h370 --to $C/alpha.mem
    out: (nothing)
    err: archive the workspace first; nothing was written
    exit 1; show moved: nothing; neighbours a: rows equal; b: rows equal;
H03 [a] archive the workspace, as the section's first sentence says
    $ host workspace archive --workspace alpha --operator op-h370
    out: {"state":"archived","at":"2026-12-30T20:21:46Z"}
    err: the workspace is archived; its memory is kept and its people are served as with memory off; `workspace restore` ends it
    exit 0; show moved: a:alpha=14/2o->14/2a; neighbours a: rows equal; b: rows equal;
H04 [a] write the archived workspace to a file
    $ host workspace export --workspace alpha --operator op-h370 --to $C/alpha.mem
    out: {"records":15,"revisions":18,"retired":1,"kept_for_one_person":2,"left_out":{"hidden":0,"disputed":0,"stale":0,"erased":1,"joined":0,"daemon_written":0},"state":"written"}
    err: the file holds this workspace's memories and nothing of another; keep it as you keep the data root
    exit 0; show moved: nothing; neighbours a: rows equal; b: rows equal;
H05 [a] a second file for the project that a harness works in: archive it by its directory, as the section says
    $ host workspace archive --workspace alpha --directory $P/alpha --operator op-h370
    out: {"state":"archived","at":"2026-12-30T20:24:27Z"}
    err: the workspace is archived; its memory is kept and its people are served as with memory off; `workspace restore` ends it
    exit 0; show moved: a:P/alpha=7/1o->7/1a; neighbours a: DIFFER ( N-p/alpha 70->74 DIFFER ); b: rows equal;
H06 [a] write the archived project to a file by its directory
    $ host workspace export --workspace alpha --directory $P/alpha --operator op-h370 --to $C/p-alpha.mem
    out: {"records":7,"revisions":7,"retired":0,"kept_for_one_person":1,"left_out":{"hidden":0,"disputed":0,"stale":0,"erased":0,"joined":0,"daemon_written":0},"state":"written"}
    err: the file holds this workspace's memories and nothing of another; keep it as you keep the data root
    exit 0; show moved: nothing; neighbours a: rows equal; b: rows equal;
H07 [a] the same export once more, to the same place (the first file is still there)
    $ host workspace export --workspace alpha --operator op-h370 --to $C/alpha.mem
    out: (nothing)
    err: the file exists; nothing was written
    exit 1; show moved: nothing; neighbours a: rows equal; b: rows equal;
H08 [a] the export with a place given by its name alone, from the folder to carry
    $ host workspace export --workspace alpha --operator op-h370 --to alpha-again.mem
    out: {"records":15,"revisions":18,"retired":1,"kept_for_one_person":2,"left_out":{"hidden":0,"disputed":0,"stale":0,"erased":1,"joined":0,"daemon_written":0},"state":"written"}
    err: the file holds this workspace's memories and nothing of another; keep it as you keep the data root
    exit 0; show moved: nothing; neighbours a: rows equal; b: rows equal;
H09 [a] (the seat's own look, no step of the section) end the archive for a moment to record what a host of alpha is served on root a
    $ host workspace restore --workspace alpha --operator op-h370
    out: {"state":"open"}
    err: the workspace is open again; the memory that it holds is served as before the archive
    exit 0; show moved: a:alpha=14/2a->14/2o; neighbours a: rows equal; b: rows equal;
H10 [a] (the seat's own look) archive it again, as it stood behind H03
    $ host workspace archive --workspace alpha --operator op-h370
    out: {"state":"archived","at":"2026-12-30T20:26:17Z"}
    err: the workspace is archived; its memory is kept and its people are served as with memory off; `workspace restore` ends it
    exit 0; show moved: a:alpha=14/2o->14/2a; neighbours a: rows equal; b: rows equal;
F01 [b] on the root that receives: read the file in, with the words that the export's own line suggests
    $ host workspace import --workspace alpha --operator op-h370 --from $F/alpha.mem
    out: (nothing)
    err: eidnara-host: workspace takes erase-record --workspace <id> [--directory <dir>] --key <key> --operator <id> [--principal <name>], delete-memory --workspace <id> [--directory <dir>] --operator <id>, show --works [...]        (the options in this order) |   gateway --seed <statement-json> [--seed <rest of it>]... |       (the parts joined as given, with nothing between them) |   --version |   --help | -h (also behind gateway)
    exit 2; show moved: nothing; neighbours a: rows equal; b: rows equal;
F02 [b] look whether the id is free on the root that receives
    $ host workspace show --workspace alpha; host workspace show --workspace alpha-from-a
    out: {"memories":4,"kept_for_one_person":0,"state":"open"} | {"memories":0,"kept_for_one_person":0,"state":"open"}
    err: read; nothing was written | read; nothing was written
    exit 0; show moved: nothing; neighbours a: rows equal; b: rows equal;
F03 [b] the README's put-back from one's own records, with the file as the records: each live text in a seeding put under a new name, to an id that held nothing; the file names no person, so no author and no own
    $ export -f host; $S/rig/putback.sh $F/alpha.mem alpha-from-a - texts
    out:   rc=0 {"object_id":"mem_0fbad680168e77c5e20a851d407b5c23","revision":1} |   rc=0 {"object_id":"mem_33b52453c9b7e50b757e17ff65d83307","revision":1} |   rc=0 {"object_id":"mem_5455396da7a0875b155e57ebb23af7df"," [...] ct_id":"mem_872130a78dc6014371b211e57f4f30c8","revision":1} |   rc=0 {"object_id":"mem_42b4f67df57360f3be75ab75c762aab3","revision":1} | lines of the file read: 18; statements sent: 14; answered with exit 0: 14
    err: (nothing)
    exit 0; show moved: b:alpha-from-a=0/0o->14/0o; neighbours a: rows equal; b: rows equal;
F04 [b] the same put-back to a second id, this time with the author and the own that the file gives: its two terms, copied
    $ export -f host; $S/rig/putback.sh $F/alpha.mem alpha-from-a-2 - terms
    out:   rc=0 {"object_id":"mem_e3aeba18aafee144a28b23b804a1da9f","revision":1} |   rc=0 {"object_id":"mem_8ba6ccf3b4e9db460361e058618ac3bb","revision":1} |   rc=0 {"object_id":"mem_b5d5ff72ffacdc839c82dc8d69de6616"," [...] ct_id":"mem_84d1d1da43d7c1a834e3fa801be97387","revision":1} |   rc=0 {"object_id":"mem_e334e4055ce076f786183f1e3e79fa13","revision":1} | lines of the file read: 18; statements sent: 14; answered with exit 0: 14
    err: (nothing)
    exit 0; show moved: b:alpha-from-a-2=0/0o->14/2o; neighbours a: rows equal; b: rows equal;
F05 [b] the fullest put-back that the documents allow, to a third id: the two names asked of the people themselves, every revision in its order (a put, a correct for each later text, a retire for the retired one)
    $ export -f host; NAMES='principal:87e9eb5ef64cbb861e3b6fdc4ccbc203a68960f1c4335dc2bbbed534c7a63fc5=alice principal:7ad01cc4f26b8562fec5952d4870a35c1480dc092762e5cfad59019fa360d78b=bob' $S/rig/putback.sh $F/alpha.mem alpha-from-a-3 - names
    out:   rc=0 {"object_id":"mem_bc9a27c463d01523d1eb374e7a7f2819","revision":1} |   rc=0 {"object_id":"mem_5f2681bb045c6ff8f40bb795a13167e5","revision":1} |   rc=0 {"object_id":"mem_3d3807e5fd5c9ee9b4280ba2268dfd0f"," [...] ct_id":"mem_76a57ce56ee69915535863eb7a284921","revision":1} |   rc=0 {"object_id":"mem_217e31fe59d08b1ac1f44fecac62e9cd","revision":1} | lines of the file read: 18; statements sent: 19; answered with exit 0: 19
    err: (nothing)
    exit 0; show moved: b:alpha-from-a-3=0/0o->14/2o; neighbours a: rows equal; b: rows equal;
```
