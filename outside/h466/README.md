# Outside seat h466 (explore, fields), campaign eid-1: the receiving side of a transfer, read as a restore

This directory stands on the seat's own branch (`eid-outside/eid-1/outside-h466-fields`) and is no part of any tree
that lands. It holds the rig and the records that the seat's requests (`~/requests/OUTSIDE-explore-*.md` on the seat's
host, copied under `requests/`) cite. No test and no benchmark of the repository stands here, and no gate runs it.

The bet (the seat's own, 18:07 UTC on 31 December 2026, for the source's statement O2.6 and in it the word
"transferred"): the tip writes the file of a hand-over between two data roots (`eidnara-host workspace export`) and has
no command that reads it; #2304, ready and not begun, is to send each line of the file as one commit, in the file's
order, into a workspace that is served meanwhile. A database does not serve the target of a restore before it is
whole, because every prefix of a replayed log is a past. The seat built no import. It sent the lines of real exports
into a second data root with the tip's own seeding statements, cut behind each statement, and asked a bound gateway
what it was served; then it prototyped a target that is written under its archive and served behind the restore alone.

Host: x86_64 (`uname -m`), 96 cores, xfs on one NVMe device. Default branch at `77cc66a206`, release build
(`eidnara-host`, sha256 `30193aca…`). The prototype's builds: `5e47e08b…` (the commit's source before `cargo fmt` and
one boxed variant) and `822f9c03…` (commit `046260bd91`).

## What stands here

- `rig/host.sh`: the operator's `eidnara-host` under one data root of the seat's own, with a home, a configuration
  directory and a temporary directory of the seat's own (`EH` names another build's program).
- `rig/build.sh`, `rig/rebuild.sh`: the README's Install block on the checkout's one build tree; the release build
  and the payload alone. `rig/checks.sh`: the test targets that the prototype's change can reach.
- `rig/lib.ts`: the seeding statement, and a gateway of the build that answers Find and Read over its pipes.
- `rig/gen.ts <records> <seed> <file>`: a made-up history of one workspace: records that are put, some corrected once
  or twice, some retired, in an order drawn by a seeded generator.
- `rig/source.ts`: makes the source workspace of a history, asks what it serves for each record's marker, archives
  it and exports it.
- `rig/replay.ts`: sends an export's lines into a workspace of another data root by seeding statements (put, correct,
  retire), in the file's order or with each record's lines together, and asks a bound gateway behind chosen statements
  what it serves, beside a neighbour workspace. With `--staged <operator>` the target is archived first, each
  statement carries `under_archive`, the still archived target is exported and laid beside the source's file, and
  `workspace restore` is the last step. It is a stand-in for an import, to look at a target while it is written: it
  keeps no key.
- `rig/cut.ts`: the first statements of a replay and nothing more, then `workspace show`, a Find and a Read, word for
  word. `rig/nb.ts`: a neighbour workspace. `rig/who.ts`: what a version 2 binding of each principal finds.
  `rig/timing.sh`: the bound's statements alone, tip and staged in turn.
- `runs/run1/`: 40 records (`gen.ts 40 466`): the history, the source's writes, what it served, its export, and one
  directory a replay (`tip`, `tip-b`, `tip-c`: the file's order at the tip, three times; `tip-record`: each record's
  lines together; `staged*`: the prototype), each with `table.jsonl` (a cut a line), `acts.json` (the operator's
  lines with both streams and the exit status) and `refusals.json`; `cut-*.txt` and `staged-*.txt`: the word-for-word
  records.
- `runs/run2/`: the export's bound, 5,300 records (`gen.ts 5300 4662`), 7,914 revisions: the tables, the acts and the
  logs. The history, the source's writes, what it served and the two files of 7,914 lines stand under
  `~/research/outside/h466/` alone; `gen.ts` makes the history again.
- `rig/kill.sh`: a staged replay of the bound's file whose daemon is ended with SIGKILL 20 s into it, the start
  again and the look at the target (`runs/run2/staged-kill/`), and the whole file sent again behind it
  (`runs/run2/staged-kill-then-whole/`). `rig/mutants.sh`, `rig/mutant3.sh`: three wrong builds of the prototype,
  each one edit of `commit.rs` taken back again, and what the prototype's tests say of each (`runs/mutants.log`).
- `probe/onroute.rs`: holds one route of a running daemon and sends N `insert_decision` operations of a made-up
  workspace, G in each `kernel.commit`, with `under_archive` where an operator is named. It was built as an example
  of the `daemon` crate (`cargo build --release -p daemon --example onroute --locked`) and then taken out of that
  crate's tree. `rig/onroute.sh` runs it under a data root; `rig/onroute-runs.sh`, `rig/onroute-staged.sh`: the
  bound's 8,192 lines at 1, 16 and 256 lines a commit (`runs/onroute-runs.log`, `runs/onroute-staged.log`).
- `rig/nbw.ts`, `rig/nbw-runs.sh`: a neighbour workspace that writes one statement every 100 ms, alone and beside
  an import at 256 lines and at one line a commit (`runs/nbw-runs.log`, `runs/nbw/`, with the daemon's system calls
  for 1,024 lines under `strace -f -c` in `runs/nbw/strace-*.txt`).
- `probe/handover.rs`: reads an export's file and sends its lines over one held route as #2304 words its import's
  write (an insert, a supersede of the replaced id, a retirement behind a retired head, with the line's own ids and
  revision), at most G operations a commit, with `under_archive` where an operator is named; built and taken out of
  the `daemon` crate's tree as `onroute.rs` was. `rig/handover.sh` runs it under a data root; `rig/keyed-bound.sh`:
  the bound's file on the tip and staged; `rig/look.ts`: the four counts for a target as it stands. `runs/keyed/`:
  the staged target whose export equals the source's file in every byte, #2304's stop at an id that another
  workspace holds, and the groups.
- `rig/phases.sh`, `rig/nbf.ts`, `rig/windows.ts`: a neighbour workspace that writes one statement and makes one
  Find with its Read every 100 ms, alone, beside the import of the bound's file with its keys, and behind it, each
  form on a daemon and a store of its own: one commit a line, at most 256 a commit in the file's order, and by level
  (`handover … levels`), on the tip's open target and staged (`runs/phases*.log`, `runs/phases-*/`).
- `rig/inputs-by-release.sh`: the eight locked inputs of a payload from the repository's own release on GitHub,
  checked against the lock, by the driver's road of 19:45 UTC on 31 December (`runs/inputs-by-release.log`: 8 of
  8). `rig/build.sh` takes the inputs so. The seat's own build of 18:06 UTC ran `bun run inputs:fetch` once, which
  asks `huggingface.co` for five of them; `requests/OUTSIDE-explore-inputs-fetch.md` reports it.
- `rig/checks-workspace.sh`, `rig/tip-one-test.sh`: the workspace's tests at the branch's head, run as the
  campaign's tickets run cargo, with a watch on the disk (`runs/checks-workspace.log`: 14,265 of 14,266), and the one
  test that failed there, run at the tip's source under the same temporary directory (`runs/tip-one-test.log`).
- `requests/`: the seat's requests as filed, with the lead's answers that stood at the seat's end.

## The prototype

Three commits on this branch ahead of this directory. The first: "Prototype: a statement staged under an archive is written there
and served behind the restore alone". It adds the member `under_archive` to `kernel.commit`
(`crates/daemon/src/kernel_routes/commit.rs`, `archive.rs`) and to the seeding statement
(`crates/portable-gateway/src/seed.rs`), one paragraph to Section 7.20 of `docs/host-wire-protocol.md`, and one test to
`crates/daemon/tests/workspace_lifecycle/archive.rs`. The second and the third extend that test to a record kept for one
person and add a test of the question that a staged commit asks inside its own transaction. They are a text for the
lead to weigh and open no pull request.

## To play it again

```bash
export PATH=/opt/node/line-24/bin:$PATH
S=$(mktemp -d "$TMPDIR/h466.XXXXXX")      # then write $S into rig/host.sh, rig/*.sh and export H466_SCRATCH=$S
mkdir -p $S/rig $S/out $S/t $S/home/.local $S/cfg-a $S/cfg-b $S/cfg-c; mkdir -m 700 $S/a $S/b $S/c; cp rig/* $S/rig/
rig/build.sh                               # at 77cc66a206; the inputs from the release on GitHub; then copy
                                           # packages/host-linux-x64-gnu/{payload,payload-manifest.json,package.json} to $S/tip-pkg
digest=$(head -c -1 $S/tip-pkg/payload-manifest.json | sha256sum | cut -d ' ' -f 1)
for r in a b; do rig/host.sh $r start --payload-dir $S/tip-pkg --payload-manifest-digest $digest < /dev/null; touch $S/$r/eidnara/portable-seeding.marker; done
cd $S/rig; bun gen.ts 40 466 $S/out/run1/events.jsonl; bun source.ts a w-src-1 $S/out/run1/events.jsonl $S/out/run1
bun nb.ts b w-nb-1 50
bun replay.ts --root b --workspace w-dst-1 --file $S/out/run1/source.mem --source-served $S/out/run1/source-served.json \
  --out $S/out/run1/tip --neighbor w-nb-1 --neighbor-records 50          # add --order record for the other order
# the prototype: rig/rebuild.sh at 046260bd91, its payload copied to $S/proto-pkg, root c started with it, then
EH=$S/proto-pkg/payload/bin/eidnara-host bun replay.ts --root c --workspace w-dst-1 … --staged op-h466
```

## Limits

One host. Seeded memories alone, unmapped workspaces, version 1 bindings but for `who.ts`; no harness session, no
captured message, no search index. The stand-in keeps no key and no revision of the source's ids, so it shows what the
tip's write path serves at each cut and is no test of #2304's code. The bound's runs ask a sample of 400 of 5,300
records at 24 cuts.
