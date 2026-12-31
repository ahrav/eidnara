# Outside seat h389 (use, ergonomics), campaign eid-1: the line typed right, the system not standing ready

This directory stands on the seat's own branch (`eid-outside/eid-1/outside-h389-ergonomics`) and is no part of any tree
that lands. It holds the rig and the records that the seat's requests (`~/requests/OUTSIDE-use-*.md` on the seat's
host, copied under `requests/`) cite. No test and no benchmark of the repository stands here, and no gate runs it.

The bet (the seat's own, of 01:44 UTC on 31 December 2026, for the source's statement O2.6): the operator's lines of a
workspace's life (`eidnara-host workspace show`, `archive`, `restore`, `delete-memory`, `erase-record`, `export`, and the
seeding `put`), each typed without a slip on a release build of `origin/main` at
`74b2e19ffc49872457d1832683178f0392c4f977` on an x86_64 host, in the ordinary states in which an operator finds a daemon
and a data root that other workspaces share, read by the README, `docs/portable-contract.md` and the command's own
words. No harness and no model: daemons of the build under data roots of the seat's own, memories made with the
README's seeding statement, gateways of the build for the neighbours.

## What stands here

- `rig/host.sh`: the operator's `eidnara-host` under one data root of the seat's own, with a home, a configuration
  directory and a temporary directory of the seat's own (`EH` names another program: the prototype's, the pinned
  build's, the installed product's).
- `rig/seed.sh`, `rig/census.sh`, `rig/reset.sh`: memories by the README's seeding statement; `workspace show` of
  `alpha` and `beta` as one line of words (`alpha=6o` is 6 memories, open); the way back to the base counts.
- `rig/t.sh`: one record: the state in the way, the line as typed, both streams, the exit status, the wall time, the
  look before and behind. `rig/pair.sh`: two operators' lines at once. `rig/int.sh`: a line ended by SIGINT, with its
  own exit status. `rig/m01.sh`: a neighbour's Bind while the operator's line holds the last connection.
- `rig/gw.sh`, `rig/gwup.sh`: a gateway of the build, bound to one workspace and kept bound; one Find of it; its end.
- `rig/writer.sh`, `rig/deletes.sh`, `rig/probe.sh`, `rig/window.sh`: a neighbour that writes without pause; deletes of
  `alpha` beside it; looks at `alpha` and Finds of `beta` while something else runs; one line typed again and again
  through a restart.
- `rig/second.sh`: the findings' lines once more on a fresh data root. `rig/replay.sh`: 16 of the lines typed with the
  prototype's program against the default branch's daemon. `rig/cli-e.sh`: the installed product's `eidnara`.
- `rig/build.sh`: the README's Install block on the checkout's one build tree. `rig/table.sh`, `rig/compact.awk`,
  `rig/group.sh`: the logs as the tables of the requests.
- `out/states.log`: 121 records, whole (108 on the first data root, 7 of the installed product under a root of its
  own, 6 on a root that release 1's pinned build wrote). `out/states-2.log`: the second pass, 35 records.
  `out/replay.log`: the prototype's lines.
  `out/deletes.log`, `out/windows.log`, `out/causes.log`, `out/probe-*.log`: the side logs. `out/table*.txt`: the
  records as the table requests hold them. `out/prototype-version.txt`: the prototype's `--version`.
- `requests/`: the seat's requests as filed, with the lead's answers that stood at the seat's end.

The batteries of the first pass were typed by hand, a group of lines a call, in the order of `out/states.log`; the
second pass is `rig/second.sh` whole. The states were made with the product's own commands and with signals to
processes that the seat started: `kill -STOP`, `-CONT` and `-KILL` of the seat's own daemons, `chmod` of a
`connection.json` under the seat's own data root, sixteen gateways of the build bound to the neighbour's workspace.

## The prototype

One commit on this branch ahead of this directory: "Prototype: a line of a workspace names the state in the way, and
status tells a full daemon from a silent one". It changes `not_opened` in `crates/portable-gateway/src/delete.rs` and
its use in `erase.rs`, `order_memory`, `erase_record`, `Runtime::host_status` and `cmd_status` in
`crates/daemon/src/bin/eidnara-host.rs`, the tests of `crates/daemon/tests/workspace_lifecycle/` that held the old
lines, one new test there and one in `crates/daemon/tests/lifecycle_status_query.rs`, and two paragraphs of
`README.md`. It is a text for the lead to weigh and opens no pull request.

## To play it again

```bash
export PATH=/opt/node/line-24/bin:$PATH
S=$(mktemp -d "$TMPDIR/h389.XXXXXX")      # then write $S into the rig's files in place of the seat's scratch path
mkdir -p $S/rig $S/out $S/t $S/gw $S/home/.local $S/p $S/x $S/cfg-a $S/cfg-b $S/cfg-c; mkdir -m 700 $S/a $S/b $S/c
rig/build.sh
digest=$(head -c -1 packages/host-linux-x64-gnu/payload-manifest.json | sha256sum | cut -d ' ' -f 1); echo $digest > $S/digest.txt
rig/host.sh a start --payload-dir $PWD/packages/host-linux-x64-gnu --payload-manifest-digest $digest < /dev/null
rig/seed.sh a alpha - 6 Aalpha; rig/seed.sh a beta - 4 Abeta
rig/second.sh                              # the findings' lines; the first pass's other groups are in out/states.log
rig/host.sh a stop
```

## Limits

One host, one build of the default branch, release 1's pinned build for the earlier daemon; each record once and the
findings' lines twice; workspaces of 6 to 36 memories but for a neighbour's 1,980; gateways and no Pi or OpenCode
terminal for the sixteen holders; no principal, search not set up. A look reads `workspace show` and no row of a
store: the seats h287, h265, h323 and h342 compared a neighbour's rows behind acts typed right.
