# Outside seat h342 (use, usability), campaign eid-1: moving house

This directory stands on the seat's own branch (`eid-outside/eid-1/outside-h342-usability`) and is no part of any tree
that lands. It holds the rig and the records that the seat's requests (`~/requests/OUTSIDE-use-*.md` on the seat's
host, copied under `requests/`) cite. No test and no benchmark of the repository stands here, and no gate runs it.

The bet (the lead's, of 13:47 UTC on 30 December 2026, taken as offered, for the source's statement O2.6): one
operator takes one workspace through its whole life by the README and `docs/portable-contract.md` alone (created by
first use, archived, restored, moved to a second data root, deleted, created again under the same path) while Pi and
OpenCode sessions of that workspace (`alpha`) and of a neighbour on the same data root (`beta`) are open, in the middle
of a request, and behind a daemon restart. Before and after each act the neighbour's rows and what its next session is
given were read. The build is `origin/main` at `f5f554ed339c40f1d3f6aff67c70c740f82c22ec`, built and installed by the
README's Install block on an x86_64 host, Pi 1.12.0, OpenCode 1.19.6, over a scripted model.

## What stands here

- `rig/lib.ts`, `rig/peer.ts`, `rig/eventstream.ts`, `rig/tty.ts`, `rig/build.sh`, `rig/setup-home.sh`, the two
  `steps-*.json`: the rig of seat h339 (`eid-outside/eid-1/outside-h339-fields`, `outside/h339/rig/`, itself after
  seats h288 and h299) with this seat's paths. `peer.ts` has one addition: while a file `hold-conversation` or
  `hold-capture` stands in a peer's directory, the scripted model keeps its answer to that kind of request back, so
  that an act can be made in the middle of a request.
- `rig/stage.ts`, `rig/st.sh`: a stage that keeps Pi and OpenCode sessions open while the operator types commands in
  another shell: one HTTP operation a call (open a session, say a line and wait or not, hold a lane's answers, read
  what a lane's model was sent).
- `rig/w.sh`, `rig/host.sh`, `rig/probe.sh`, `rig/probe2.sh`: the walk's helpers: the operator's `eidnara-host` with
  the daemon's `HOME` and `XDG_DATA_HOME`, a step's record, and the probe of what a workspace's next session is given.
- `rig/busy.sh`: the neighbour's 80 rules of act 7. `rig/replay.sh`: the second walk of each finding.
- `rig/dump.ts`, `rig/cmp.ts`: every row of the two SQLite stores of a data root as one JSON line, read-only, and two
  such dumps laid side by side with each row labelled by whose names it holds.
- `out/walk.log`: every command of the walk with its output and exit status, in order, under one heading an act.
  `out/stage.jsonl`: every operation of the stage with its answer. `out/replay.log`: the findings walked a second time on a fresh data root, by `rig/replay.sh`; `out/replay-2270.log`: the same against a build of the head of the open branch `eid/eid-1/2270-intake-under-archive` (96044ef09). `out/dumps.tar.xz`: the 52 row dumps (47 of the walk, 5 of the replay);
  `out/diffs.tar.xz`: the rows that differ between the two dumps of each pair; `out/blocks.tar.xz`: the
  `<project-memory>` block of each probe; `out/session-records.tar.xz`: what each session told its person.
- `requests/`: the seat's requests as filed.

## To play it again

```bash
export PATH=/opt/node/line-24/bin:$PATH
S=$(mktemp -d "$TMPDIR/h342.XXXXXX")      # then write $S into the rig's files in place of the seat's scratch path
rig/build.sh                               # the README's Install block; then the README's package.json and npm install in $S/i
npm install -g --prefix $S/g @earendil-works/pi-coding-agent@1.12.0 opencode-ai@1.19.6
bun rig/peer.ts $S/peer-0 18342 &          # the scripted model for the setup
rig/setup-home.sh $S/hb                    # pi install, eidnara setup for both harnesses
bun rig/stage.ts 18500 &                   # the stage; one OpenCode session in $S/hb warms the home
. rig/w.sh                                 # then the acts, as out/walk.log has them in order
```

The rig starts daemons under data roots of its own (at most 84 bytes in their paths) and uses no login, no provider
and no key. Each daemon is stopped with `eidnara daemon stop` when the seat ends.

## Limits

One host, one build, one run of each act, a scripted model that follows the capture instructions to the letter, small
stores. OpenCode ran as `opencode serve` without its terminal. A row dump does not see a freed page.
