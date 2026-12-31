# Outside seat h439 (use, ergonomics), campaign eid-1: the lines that count what a data root holds

This directory stands on the seat's own branch (`eid-outside/eid-1/outside-h439-ergonomics`) and is no part of any tree
that lands. It holds the rig and the records that the seat's requests (`~/requests/OUTSIDE-use-*.md` on the seat's
host, copied under `requests/`) cite. No test and no benchmark of the repository stands here, and no gate runs it.

The bet (the seat's own, of 13:08 UTC on 31 December 2026, for the source's statement O3.1): the lines by which an
operator counts what one data root holds, read behind each event that the statement names. The lines are `eidnara
projects` (ticket #2212, on the default branch since 08:06 UTC that day), `eidnara-host workspace show` and the line of
`workspace export`; beside them one Find through a gateway, and in the second part what a Pi session's
`/eidnara-memory-mark list` and `/eidnara-status` say. The events are a put, a correction, a retirement, an expiry, an
erase, a delete, an archive, a move of the folder, a stale mark and a reject. Default branch at
`92e7843059a468ee462ce5c7177fbfa0b19b807f`, x86_64 host.

## What stands here

- `rig/build.sh`, `rig/install.sh`: the README's Install block and an install directory of the seat's own.
  `rig/host.sh`, `rig/t.sh`: the installed `eidnara-host` and `eidnara` under one data root of the seat's own, and one
  typed line as a record (both streams, the status, the wall time).
- `rig/seed.sh`: the README's seeding statement (`put`, `correct`, `retire`). `rig/find.sh`, `rig/read.sh`: one
  gateway, one Bind and one Find or Read. `rig/pj.sh`, `rig/look.sh`: the list as pairs of digest and count, and one
  look behind an event.
- `rig/walk.sh`: the whole first part once more on a fresh data root (the second pass, `out2/`).
- `rig/build-fixture.sh` and `rig/roads.ts` to `roads7.ts`: the second part, on
  the pieces of `packages/e2e-tests/scripts/typed-walk.ts` (the pinned Pi, the fixture daemon, the scripted model
  peer). Each ran as a copy in `packages/e2e-tests/scripts/`, from `packages/e2e-tests`, with `TMPDIR` set to a short
  directory and `S` to the scratch directory, and was removed from the tree again.
- `rig/checks-rust.sh`: the checks of the second prototype.
- `rig/idle.sh`, with `out/acts-race.log`, `out/acts-time.log` and `out/acts-idle.log`: the wall times of 33 erases and
  5 deletes on the installed build (a row of twelve at spread starts, a row back to back, four lone ones each behind
  150 s of quiet). `out/export-digest.log`: the digest of an exported file's last line, computed by hand.
- `out/`: the first pass and the second part (`acts.log`, `looks.log`, `seed.log`, `map.log`, `expiry.log`; data root
  b with 260 workspaces in `acts-b.log`, `seed-b.log`, `digests-b.txt`; `roads*.log`; the logs of the prototypes'
  checks). `out2/`: the second pass. `x/`: the files that `workspace export` wrote, which hold made-up words alone.
- `requests/`: the seat's requests as filed, with the lead's answers that stood at the seat's end.

## The prototypes

Two commits on this branch ahead of this directory, each a text for the lead to weigh, neither a pull request:

- "the memory list names by id each rejected approach that it leaves out as expired"
  (`packages/opencode-plugin/src/shared/memory-list.ts`, its test, four lines of `README.md`);
- "workspace show prints the digest that names its place in eidnara projects"
  (`crates/portable-gateway/src/show.rs`, the tests of `crates/daemon/tests/workspace_lifecycle/`, lines of `README.md`
  and `docs/portable-contract.md`).

## To play it again

```bash
export PATH=/opt/node/line-24/bin:$PATH
S=$(mktemp -d "$TMPDIR/h439.XXXXXX"); mkdir -p ~/research/outside; echo "$S" > ~/research/outside/scratch-path.txt
mkdir -p $S/rig $S/out $S/t $S/home $S/i $S/dist-tarballs $S/p $S/x && cp outside/h439/rig/* $S/rig/
$S/rig/build.sh && $S/rig/install.sh              # the release build and the installed command line
$S/rig/walk.sh c $S/out2                          # the first part, on a fresh data root c
$S/rig/build-fixture.sh                           # then, for the second part:
cp $S/rig/roads.ts packages/e2e-tests/scripts/h439-roads.ts
(cd packages/e2e-tests && TMPDIR=$S/t S=$S bun scripts/h439-roads.ts); rm packages/e2e-tests/scripts/h439-roads.ts
```

The data root's path has 84 bytes at most, and `$S/t` 41 at most for the second part.

The second part's first run installs the pinned Pi under `~/.cache/eidnara/e2e` (the repository's own
`ensurePiInstall`, 172 MB); the seat removed that directory at its end, since its run had made it.
