# Outside seat h357 (use, ergonomics), campaign eid-1: the slip of the hand

This directory stands on the seat's own branch (`eid-outside/eid-1/outside-h357-ergonomics`) and is no part of any tree
that lands. It holds the rig and the records that the seat's requests (`~/requests/OUTSIDE-use-*.md` on the seat's
host, copied under `requests/`) cite. No test and no benchmark of the repository stands here, and no gate runs it.

The bet (the seat's own, of 17:54 UTC on 30 December 2026, for the source's statement O2.6): the operator's lines of a
workspace's life (`eidnara-host workspace show`, `archive`, `restore`, `delete-memory`, `erase-record`, and the seeding
`put` that creates a workspace's memory), each typed with one ordinary slip and read by its own words, on a release
build of `origin/main` at `efdde66b39fda33d8e1c8f6b65875d3486300b73` on an x86_64 host, with the README and
`docs/portable-contract.md` alone. No harness, no model and no session: three daemons of the build, each under a data
root of the seat's own, and memories made with the README's seeding statement.

## What stands here

- `rig/host.sh`: the operator's `eidnara-host` under one of the three data roots, with a home, a configuration
  directory and a temporary directory of the seat's own.
- `rig/seed.sh`, `rig/census.sh`, `rig/reset.sh`: memories by the README's seeding statement; `workspace show` of every
  workspace of every root as one line of words (`a:alpha=5o` is root a, the workspace alpha, 5 memories, open); the way
  back to the base counts between two groups of lines.
- `rig/t.sh`: one record: the line as typed, both streams, the exit status, the census before and behind, and what
  moved. `rig/battery1.sh` to `rig/battery6.sh`: the 97 records in the order run. `rig/lines/`: the seeding statements
  of group H as typed.
- `rig/replay.sh`: 18 of the lines typed again with the prototype's `eidnara-host` against the same daemons.
- `rig/second.sh`: the 97 lines once more on fresh data roots of a second build of the same commit, in the first
  pass's order (`rig/battery4-second.sh` is the fourth battery as that pass ran it).
- `rig/build-rest.sh`, `rig/checks.sh`: the README's Install steps behind the cargo step, and the checks of the
  prototype that ran beside the `workspace_lifecycle` and `portable_build` targets.
- `out/slips.log`: the 97 records, whole. `out/slips-2.log`: the second pass (96 of 97 records equal but for the
  times; the other is the count of `pending` runs before `done`). `out/table.txt`: the first pass, three lines a
  record, as the four table requests hold it. `out/keys.txt`, `out/keys-2.txt`: the keys of the erase group.
  `out/replay.log`: the replay. `out/replay-2252.log`: four deletes against a build of the head of the open branch
  `eid/eid-1/2252-first-call-done` (ce7f9ab1a3). `out/prototype-version.txt`: the prototype's `--version`.
- `requests/`: the seat's requests as filed.

## The prototype

One commit on this branch ahead of this directory: "Prototype: an archive, a restore and a delete print what they
took, and show prints its data root". It changes `crates/portable-gateway/src/delete.rs`, one visibility in
`show.rs`, `order_memory` and `show_workspace` in `crates/daemon/src/bin/eidnara-host.rs`, the tests of
`crates/daemon/tests/workspace_lifecycle/` that held the old lines, and two paragraphs of `README.md`. It is a text for
the lead to weigh and opens no pull request.

## To play it again

```bash
export PATH=/opt/node/line-24/bin:$PATH
S=$(mktemp -d "$TMPDIR/h357.XXXXXX")      # then write $S into the rig's files in place of the seat's scratch path
bun install --frozen-lockfile && cargo build --release -p daemon --bin eidnara-host --locked && rig/build-rest.sh $S
mkdir -p $S/home/.local $S/t $S/out $S/cfg-a $S/cfg-b $S/cfg-c $S/p/alpha/sub $S/p/beta $S/p/plain $S/p/alpha-old
mkdir -m 700 $S/a $S/b $S/home/.local/share
for d in alpha beta alpha-old; do git init -q $S/p/$d; done
ln -s $S/p/alpha $S/p/alpha-link; ln -s $S/p/beta $S/p/alpha-current
digest=$(head -c -1 packages/host-linux-x64-gnu/payload-manifest.json | sha256sum | cut -d ' ' -f 1)
for r in a b c; do rig/host.sh $r start --payload-dir $PWD/packages/host-linux-x64-gnu --payload-manifest-digest $digest < /dev/null; done
rig/seed.sh a alpha - 5 Aalpha; rig/seed.sh a beta - 4 Abeta; rig/seed.sh a alpha-2 - 3 Aalpha2; rig/seed.sh a Alpha - 2 AAlpha
rig/seed.sh a alpha $S/p/alpha 6 APalpha; rig/seed.sh a beta $S/p/beta 7 APbeta; rig/seed.sh a plain $S/p/plain 8 APplain
rig/seed.sh b alpha - 9 Balpha; rig/seed.sh b alpha $S/p/alpha 10 BPalpha
rig/seed.sh c alpha - 11 Calpha; rig/seed.sh c alpha $S/p/alpha 12 CPalpha
for n in 1 2 3 4 5 6; do rig/battery$n.sh; done      # battery4 takes the keys of five memories seeded just before it
for r in a b c; do rig/host.sh $r stop; done
```

The seat ran root `c` (the home's `.local/share`) from record G09 on; the records G04 and G05 before it show the same
shell with no daemon there.

## Limits

One host, one build, one run of each line, stores of at most 12 memories a workspace, no principal, search not set up,
no harness session open. A census reads `workspace show` and no row of a store: the seats h287, h265, h323 and h342
compared a neighbour's rows behind acts typed right.
