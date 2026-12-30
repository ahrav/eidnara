# Outside seat h370 (use, usability), campaign eid-1: the hand-over of one workspace's memory

This directory stands on the seat's own branch (`eid-outside/eid-1/outside-h370-usability`) and is no part of any tree
that lands. It holds the rig and the records that the seat's requests (`~/requests/OUTSIDE-use-*.md` on the seat's
host, copied under `requests/`) cite. No test and no benchmark of the repository stands here, and no gate runs it.

The bet (the seat's own, of 20:14 UTC on 30 December 2026, for the source's statement O2.6): the README's section
"Handing one workspace's memory to another data root" (ticket #2303, on the default branch since 18:23 UTC that day),
followed as a person follows it with the README and `docs/portable-contract.md` alone, on a release build of
`origin/main` at `e39478d2bd6974257ac84d897780a223775d3544` made by the README's Install block on an x86_64 host: one
workspace of a data root with look-alike neighbours is archived, written to a file, carried, brought to serve on a
second data root, and ended on the first.

## What stands here

- `rig/host.sh`, `rig/put.sh`, `rig/correct.sh`, `rig/retire.sh`, `rig/seedst.sh`, `rig/where.sh`, `rig/world.sh`,
  `rig/bigput.sh`, `rig/busy.sh`: the operator's `eidnara-host` under a data root of the seat's own, and memories by the
  README's seeding statement (the two data roots before the walk, the workspace of 8,193 memories, the neighbour that
  works).
- `rig/w.sh`, `rig/census.sh`, `rig/dump.ts`, `rig/cmp.ts`, `rig/names-*.json`, `rig/marks.sh`: one record of the walk
  (the line typed, both streams, the exit status, `workspace show` of every workspace of both roots and every row of
  both roots' stores before and behind, compared), and the count of each workspace's made-up words in a file.
  `dump.ts` is seat h342's; `cmp.ts` is after it.
- `rig/putback.sh`: the README's put-back sentence as a loop over a file of `workspace export`, three ways.
  `rig/ask.ts`: a small host of the contract (one gateway, one Bind of versions 1 and 2, a Find with a Read of each
  result, Reads of given keys).
- `rig/replay.sh`: every line of a finding typed a second time on fresh data roots.
- `rig/build-2304.sh`, `rig/w2.sh`, `rig/names-d.json`: a build of the head of the open branch
  `eid/eid-1/2304-workspace-import` (960b51ea0) in a worktree, and the lines typed against it.
- `rig/install.sh`, `rig/setup-home.sh`, `rig/lib.ts`, `rig/peer.ts`, `rig/eventstream.ts`, `rig/tty.ts`,
  `rig/stage.ts`, `rig/st.sh`, `rig/steps-pi6.json`, `rig/probe.sh`, `rig/w3.sh`, `rig/names-e.json`,
  `rig/names-f.json`: the harness walk. The scripted model, the Pi session over its RPC mode and the stage are the rig
  of the seats h339 and h342 (`eid-outside/eid-1/outside-h342-usability`, `outside/h342/rig/`) with this seat's paths
  and Pi alone.
- `rig/harness-replay.sh`, `rig/harness-replay-far.sh`: the harness walk a second time on fresh data roots, homes and
  projects. `rig/install-2304.sh`, `rig/setup-home-2304.sh`, `rig/stage-2304.ts`, `rig/harness-2304.sh`: the receiving
  side of the harness walk at the head of ticket #2304's branch, installed from its own five tarballs.
- `rig/wideput.sh`: a memory of 300,000 bytes by a seeding statement in parts, for the bound of 8 MiB
  (`out/export-over-8-mib.log`).
- `rig/table.sh`: a walk log as the table of the requests. `rig/checks.sh`, `rig/checks2.sh`: the checks of the
  prototype commit. `rig/keep.sh`, `rig/tobranch.sh`: the records to `~/research/outside/` and to this directory.
- `out/walk.log` (34 records), `out/harness-walk.log` (11), `out/replay.log` (23, the second pass),
  `out/replay-2304.log` (8), `out/harness-replay.log` (the harness walk's second pass), `out/harness-2304.log` (its
  receiving side with the import of ticket #2304's head), `out/replay-prototype.log` (the prototype's lines),
  `out/export-beside-a-stopped-daemon.log`: every line with its output. `out/table-*.txt`: the same in the form of the table
  requests. `out/served-*.txt`, `out/keys-read-on-the-far-roots.txt`: what a host is served. `out/harness-probes.txt`
  and `out/blocks/`: the `<project-memory>` block of each probe. `out/far-*.txt`: what the list and a Find say on the
  receiving root. `out/stage.jsonl`, `out/stage-2304.jsonl`: every operation of the Pi sessions with its answer. `out/keys.txt`: the answers
  of the seeding statements. `out/diffs.tar.xz`, `out/dumps.tar.xz`: the rows that differ around each record, and the
  row dumps themselves (without the three dumps of root `d` behind its import of 8,192 records, 132,598 rows each).
  `out/checks.out`: the checks of the prototype.
- `files/`: the files that `workspace export` wrote (without `big.mem`, 2,585,496 bytes, SHA-256
  `bb56e1b045eeb707f864eb5c22aa29a7da4b5a3a28269394914ccc2b92677e54`).
- `requests/`: the seat's requests as filed.

## The prototype

One commit on this branch ahead of this directory: "Prototype: an export of an open id that holds nothing says so, and
one over the bound says that the archive stands". It changes `held` in `crates/portable-gateway/src/export.rs` (an open
workspace of which the daemon answers no row and counts no record left out is refused with "nothing is stored under this
workspace" in place of "archive the workspace first"; the refusal over the bound adds "it stays archived until
`workspace restore`"), the two tests of `crates/daemon/tests/workspace_lifecycle/export.rs` that hold those lines, and
the README's section (a look with `workspace show` first, and the bound). It is a text for the lead to weigh and opens
no pull request. The README's lines stand in the section that the open branch of ticket #2304 rewrites.

## To play it again

```bash
export PATH=/opt/node/line-24/bin:$PATH
S=$(mktemp -d "$TMPDIR/h370.XXXXXX")      # then write $S into the rig's files in place of the seat's scratch path
mkdir -p $S/rig $S/out/dumps $S/out/blocks $S/t $S/logs $S/home/.local $S/carry $S/far && cp outside/h370/rig/* $S/rig/
bun install --frozen-lockfile && cargo build --release -p daemon --bin eidnara-host --locked
bun run --cwd packages/shm-native build:native && bun run build && bun run inputs:fetch && bun run payload:release
mkdir -p $S/p/alpha/sub $S/p/beta $S/p/gamma $S/q/alpha && mkdir -m 700 $S/a $S/b $S/c
for d in p/alpha p/beta p/gamma q/alpha; do git init -q $S/$d; done
digest=$(head -c -1 packages/host-linux-x64-gnu/payload-manifest.json | sha256sum | cut -d ' ' -f 1)
for r in a b c; do $S/rig/host.sh $r start --payload-dir $PWD/packages/host-linux-x64-gnu --payload-manifest-digest $digest < /dev/null; touch $S/$r/eidnara/portable-seeding.marker; done
$S/rig/put.sh a alpha - probe-1 "zqAalpha00 the harbor of alpha opens at zero" && $S/rig/world.sh
. $S/rig/w.sh      # then the acts, as out/walk.log has them in order; rig/names-a.json and names-b.json take the scope ids of the new roots
$S/rig/replay.sh   # the second pass, by itself
$S/rig/install.sh && bun $S/rig/peer.ts $S/peer-0 18342 & $S/rig/setup-home.sh $S/hb && bun $S/rig/stage.ts 18500 &   # the harness walk, as out/harness-walk.log and out/stage.jsonl have it
```

The rig starts daemons under data roots of its own (at most 84 bytes in their paths) and uses no login, no provider
and no key: the key-like strings in `rig/lib.ts` and `rig/setup-home.sh` are made-up words that the scripted peer
ignores. Each daemon is stopped with `eidnara-host stop` or `eidnara daemon stop` when the seat ends.

## Limits

One host; the lines of the default branch's build and the harness walk typed twice, the lines against ticket #2304's head
once; workspaces of at most 207 memories but for the one of 8,193; a scripted model that follows the capture
instructions to the letter; Pi alone; no principal in a harness's configuration; search not set up; source capture and
memory review off. A row dump does not see a freed page or a file's unused bytes.
