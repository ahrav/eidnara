# Seat h215's rig and evidence: one project, two worlds at once

Outside seat `outside-explore-system` h215 of campaign eid-1, 28 December 2026, 21:53 UTC to the end of its four
hours. These files drove and recorded the runs behind the seat's requests `OUTSIDE-explore-*`. They are a
measurement's tools and its evidence: no ticket lands them. The prototype is the commit below this one on this branch
(`Take a project's enabled that is not true as its no to memory in the plugins`); these files change no code of the
product. The product was a release build of the default branch at `d46840105`, made and packed by the README's Install
steps in the seat's checkout, with Pi 1.10.0, OpenCode 1.19.6, Node.js 24.24.0 and Bun 1.3.14 on x86_64 Linux.

## Why there is a supervisor and no container

The worker allows no user, mount or process namespace (`unshare -U true`: "No space left on device"; `unshare -m`,
`unshare -p`: "Operation not permitted"; `bwrap`: ENOSPC) and has one user id. `rig/twoworld.c` gives a process tree
two properties of a container by seccomp user notification: with `-H PREFIX` a path under the prefix answers ENOENT,
and with `-P` a process outside the tree answers ESRCH to `kill` and `pidfd_open` and ENOENT under `/proc/<pid>`.
Every refusal is appended to a log (`runs/tw-*.log`). It is no security boundary. The process numbers stay the
host's, both worlds share one loopback and one user id, and the repository "inside" is a hard-link copy.

## What stands where

- `rig/twoworld.c`: the supervisor (build: `gcc -O2 -o twoworld twoworld.c`).
- `rig/env.sh`, `rig/drv.sh`: the two worlds (`host`: the person's home; `box`: the second world) and the driver that
  types into a tmux pane, runs a shell line inside a world and reads the proxy's log. After seat h212's files.
- `rig/proxy.ts`: the proxy and scripted model, seat h208's file as seat h212's branch holds it, run with this seat's
  port and script (`rig/script.json`: the made-up rules of the repository `lanternquay`).
- `rig/build-rest.sh`: the Install steps behind the cargo build.
- `runs/`: what each command said, by cell: `a-` (a data root of its own inside), `b-` (the host's root mounted in at
  its own path), `b2-` (at another path), `c-` (a start and a restart inside), `d-` and `d3-` (the inside ended), `oc-` and `oc2-` (OpenCode; `oc2-` is the worst cell before and after, from a second scratch), `rev-` (both worlds blind to each other's processes), `gw-`
  (the gateway's tool mode), `x-` (the staging race), `proto-` and `p2-` (the two prototypes), and the supervisor's
  logs `tw-host-*.log`, `tw-box-*.log`.
- `shots/`: what each terminal showed, and `typed.log`: every typed line with its time and each change the rig made
  between cells (lines that begin `rig:`).
- `proxy/connects.jsonl`, `proxy/model-requests.digest.jsonl`: every CONNECT, and every model request cut to its
  kind, its last user text, the answer and the memories it carried.
- `prototype-1-daemon-root-out-of-sight.patch`: the first prototype, taken out again; `tests-daemon-prototype-1.summary.txt`
  names the 30 tests of the daemon crate that failed under it. `tests-*.tail.txt`: the ends of the test runs of the
  packages that prototype 2 touches.
- `requests/`: the seat's requests to the lead as filed.

## Limits

One run a cell on one host; the model is a script. See `requests/OUTSIDE-explore-table-2.md`, Limits.
