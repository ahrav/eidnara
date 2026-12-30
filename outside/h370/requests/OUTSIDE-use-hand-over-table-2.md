OUTSIDE use: the hand-over's table, part 2 of 4 (the giving root's end, the lines beside the path, and what a host is served)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h370 (use, usability), host x86_64, the build of the default branch at e39478d2b; the key stands in part 1 (`OUTSIDE-use-hand-over-table-1.md`). In the records X01 and X02 the shell is root `c` (one workspace `big` of 8,193 memories); the comparison of rows there reads roots `a` and `b`, which those lines do not touch. In K01 the neighbour `beta` differs by the 200 memories that it wrote itself during the record, by design.

### What a host is served, before and behind (a Find for "alpha" with a Read of each result, `rig/ask.ts`, one Bind of versions 1 and 2)

| where | as `op-host` | as `alice` | as `bob` | the file's 15 keys, read |
|---|---|---|---|---|
| root `a`, `alpha`, before the archive | 11 results | 12 | 12 | |
| root `b`, behind F03 (each live text in a `put`, no author and no own) | 13 | 13 | 13 | 15 of 15 `missing` to each reader |
| root `b`, behind F04 (the file's terms copied as the author) | 11 | 11 | 11 | 15 of 15 `missing` |
| root `b`, behind F05 (the names asked of the people, every revision in order) | 11 | 12 | 12 | 15 of 15 `missing` |
| root `d`, the build of 960b51ea0, behind its import with both names (R02) | 11 | 12 | 12 (as `robert`) | 22 `content`, 4 `changed`, 4 `missing` of 30 Reads by alice and robert |

The keys behind F03 and F04 were read in the second pass on fresh data roots (`out/replay.log`), those behind F05 in both passes. The files of these answers: `out/served-a-alpha-before.txt`, `out/served-b-texts.txt`, `out/served-b-terms.txt`, `out/served-b-names.txt`, `out/served-d-import.txt`, `out/served-d-import-named.txt`, `out/keys-read-on-the-far-roots.txt`.

### The records, part 2

```
E01 [a] the hand-over's last step on the root that gave: the workspace's memory is to be gone there (the section names no such step; the section above it has the command)
    $ host workspace delete-memory --workspace alpha --operator op-h370
    out: {"joined":[],"state":"done"}
    err: the delete is applied; it does not reach the stored history and prompt text of a session, the project's notes, a stored source message of a session that stands, a page that an earlier build freed, or a copy of a waiting message's text in a gap of the Memory Store's file
    exit 0; show moved: a:alpha=14/2a->0/0a; neighbours a: rows equal; b: rows equal;
E02 [a] look
    $ host workspace show --workspace alpha
    out: {"memories":0,"kept_for_one_person":0,"state":"archived","operator":"op-h370","at":"2026-12-30T20:26:17Z"}
    err: read; nothing was written
    exit 0; show moved: nothing; neighbours a: rows equal; b: rows equal;
E03 [a] a first memory under the id on the root that gave, weeks later (a new team takes the name)
    $ host gateway --seed '{"workspace":"alpha","existing_project":false,"write":{"put":{"name":"second-life-1","memory":{"category":"FACT","summary":"zqAa90 the new crew of alpha starts on monday","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}'
    out: (nothing)
    err: seeding rejected (invalid: admission_policy); nothing was written
    exit 1; show moved: nothing; neighbours a: rows equal; b: rows equal;
E04 [a] free the id on the root that gave
    $ host workspace restore --workspace alpha --operator op-h370
    out: {"state":"open"}
    err: the workspace is open again; the memory that it holds is served as before the archive
    exit 0; show moved: a:alpha=0/0a->0/0o; neighbours a: rows equal; b: rows equal;
E05 [a] the same first memory once more
    $ host gateway --seed '{"workspace":"alpha","existing_project":false,"write":{"put":{"name":"second-life-1","memory":{"category":"FACT","summary":"zqAa90 the new crew of alpha starts on monday","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}'
    out: {"object_id":"mem_987d5b4bc3e96e7d3e6268b59eea3f7e","revision":1}
    err: (nothing)
    exit 0; show moved: a:alpha=0/0o->1/0o; neighbours a: rows equal; b: rows equal;
X01 [c] a third data root, one workspace of 8,193 small memories (one more than a page of a read): look, archive, write to a file
    $ host workspace show --workspace big; host workspace archive --workspace big --operator op-h370; time host workspace export --workspace big --operator op-h370 --to $C/big.mem
    out: {"memories":8193,"kept_for_one_person":0,"state":"open"} | {"state":"archived","at":"2026-12-30T20:29:04Z"}
    err: read; nothing was written | the workspace is archived; its memory is kept and its people are served as with memory off; `workspace restore` ends it | the workspace holds more than one export can carry (8192 revisions at most); nothing was written | real	0m0.139s | user	0m0.000s | sys	0m0.007s
    exit 1; show moved: nothing; neighbours a: rows equal; b: rows equal;
X02 [c] bring it under the bound the only way that the documents leave: erase one memory (retiring it would not do, since a retired one is carried), then write the file
    $ host workspace erase-record --workspace big --key mem_a1b8e3aafcf292710ee9659f85bfaff6 --operator op-h370; time host workspace export --workspace big --operator op-h370 --to $C/big.mem
    out: {"joined":[],"state":"done"} | {"records":8192,"revisions":8192,"retired":0,"kept_for_one_person":0,"left_out":{"hidden":0,"disputed":0,"stale":0,"erased":1,"joined":0,"daemon_written":0},"state":"written"}
    err: the erase is applied; it does not reach the stored history and prompt text of a session that was shown the memory, a stored source message that it cites and that its session or another memory still holds, or a page that an earlier build freed | the file holds this workspace's memories and nothing of another; keep it as you keep the data root | real	0m0.217s | user	0m0.023s | sys	0m0.000s
    exit 0; show moved: nothing; neighbours a: rows equal; b: rows equal;
X03 [a] the export with the id mistyped (alhpa)
    $ host workspace export --workspace alhpa --operator op-h370 --to $C/alhpa.mem
    out: (nothing)
    err: archive the workspace first; nothing was written
    exit 1; show moved: nothing; neighbours a: rows equal; b: rows equal;
X04 [a] do what the line says: archive it first
    $ host workspace archive --workspace alhpa --operator op-h370
    out: {"state":"archived","at":"2026-12-30T20:29:37Z"}
    err: the workspace is archived; its memory is kept and its people are served as with memory off; `workspace restore` ends it
    exit 0; show moved: nothing; neighbours a: rows equal; b: rows equal;
X05 [a] and write the file
    $ host workspace export --workspace alhpa --operator op-h370 --to $C/alhpa.mem
    out: {"records":0,"revisions":0,"retired":0,"kept_for_one_person":0,"left_out":{"hidden":0,"disputed":0,"stale":0,"erased":0,"joined":0,"daemon_written":0},"state":"written"}
    err: the file holds this workspace's memories and nothing of another; keep it as you keep the data root
    exit 0; show moved: nothing; neighbours a: rows equal; b: rows equal;
X06 [a] the neighbour beta named beside the directory of the archived project alpha
    $ host workspace export --workspace beta --directory $P/alpha --operator op-h370 --to $C/beta.mem
    out: {"records":7,"revisions":7,"retired":0,"kept_for_one_person":1,"left_out":{"hidden":0,"disputed":0,"stale":0,"erased":0,"joined":0,"daemon_written":0},"state":"written"}
    err: the file holds this workspace's memories and nothing of another; keep it as you keep the data root
    exit 0; show moved: nothing; neighbours a: rows equal; b: rows equal;
X07 [a] the project by a folder below its root
    $ host workspace export --workspace alpha --directory $P/alpha/sub --operator op-h370 --to $C/sub.mem
    out: (nothing)
    err: export refused: $S/p/alpha/sub is inside $S/p/alpha, and the export would write all memory of $S/p/alpha to a file; give that folder if you mean it; nothing was written
    exit 1; show moved: nothing; neighbours a: rows equal; b: rows equal;
X08 [a] the file to standard output, to pipe it on
    $ host workspace export --workspace alpha --directory $P/alpha --operator op-h370 --to /dev/stdout | head -c 300
    out: (nothing)
    err: export refused with file_not_written; nothing was written
    exit 0; show moved: nothing; neighbours a: rows equal; b: rows equal;
X09 [a] the file into the folder to carry, named by the folder alone
    $ host workspace export --workspace alpha --directory $P/alpha --operator op-h370 --to $C
    out: (nothing)
    err: the file exists; nothing was written
    exit 1; show moved: nothing; neighbours a: rows equal; b: rows equal;
X10 [a] the export without the operator (it changes nothing in the store)
    $ host workspace export --workspace alpha --directory $P/alpha --to $C/p-alpha-2.mem
    out: (nothing)
    err: eidnara-host: workspace export requires --operator | usage: eidnara-host <command> |   serve |       (the daemon's own process: start runs it with its envelope on standard input; by hand, run start) |   start [ [...]        (the options in this order) |   gateway --seed <statement-json> [--seed <rest of it>]... |       (the parts joined as given, with nothing between them) |   --version |   --help | -h (also behind gateway)
    exit 2; show moved: nothing; neighbours a: rows equal; b: rows equal;
X11 [a] a project whose folder is gone from this machine (the reason for the hand-over): archive it by its directory and write the file
    $ host workspace show --workspace gamma --directory $P/gamma; host workspace archive --workspace gamma --directory $P/gamma --operator op-h370; host workspace export --workspace gamma --directory $P/gamma --operator op-h370 --to $C/p-gamma.mem
    out: (nothing)
    err: show refused with directory_unresolved; nothing was written | archive refused with directory_unresolved; nothing was written | export refused with directory_unresolved; nothing was written
    exit 1; show moved: nothing; neighbours a: rows equal; b: rows equal;
X12 [a] make an empty folder at the old path and try again (no document says so)
    $ mkdir $P/gamma; host workspace show --workspace gamma --directory $P/gamma; host workspace archive --workspace gamma --directory $P/gamma --operator op-h370; host workspace export --workspace gamma --directory $P/gamma --operator op-h370 --to $C/p-gamma.mem
    out: {"memories":2,"kept_for_one_person":0,"state":"open","root":"$S/p/gamma"} | {"state":"archived","at":"2026-12-30T20:37:28Z"} | {"records":2,"revisions":2,"retired":0,"kept_for_one_person":0,"left_out":{"hidden":0,"disputed":0,"stale":0,"erased":0,"joined":0,"daemon_written":0},"state":"written"}
    err: read; nothing was written | the workspace is archived; its memory is kept and its people are served as with memory off; `workspace restore` ends it | the file holds this workspace's memories and nothing of another; keep it as you keep the data root
    exit 0; show moved: nothing; neighbours a: rows equal; b: rows equal;
K01 [a] the neighbour beta works (200 memories written, one after the other) while the archived project alpha is written to a file 60 times
    $ $S/rig/busy.sh 200 & for i in $(seq 1 60); do host workspace export --workspace alpha --directory $P/alpha --operator op-h370 --to $C/k/p-alpha-$i.mem 2>/dev/null | cut -c1-40; done | sort | uniq -c; wait
    out:      60 {"records":7,"revisions":7,"retired":0," | beta's puts answered with exit 0: 200 of 200
    err: (nothing)
    exit 0; show moved: a:beta=7/1o->207/1o; neighbours a: DIFFER ( N-beta 70->2101 DIFFER ); b: rows equal;
```
