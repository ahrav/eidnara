# Outside seat h498 (use, usability), campaign eid-1: "off for a while, and what I deleted meanwhile"

The rig and the records behind the seat's requests (`requests/`), for the source's statement O4.5. No part of a tree that
lands: no code of the product is changed here and no test of the repository is here.

Build: `origin/main` at `f8c23f1c8b2cf32543630809d4ba10b9f052c248`, built and installed by the README's Install block on
x86_64 (`uname -m`), less `bun run inputs:fetch`: the payload's eight locked inputs came from the host tarball of the
release `eidnara-2026.12.29` on GitHub and were checked by the lock's sums (8 of 8). Bun 1.3.14, Node.js 24.24.0 from
`/opt/node/line-24`, Pi 1.10.0, OpenCode 1.19.6. The model is a scripted peer on this host that answers as Amazon
Bedrock and names each typed sentence that holds a word `qvxNNzed` as one rule; no request left the host for a model.
The release of 29 December that two persons update from was installed from the five tarballs of its GitHub release,
checked by its `SHA256SUMS`. The paths in the records are those of the seat's scratch directory.

- `rig/build1.sh`, `rig/build2.sh`: the README's Install block in two halves.
- `rig/p.sh`: one person's shell (a HOME of its own, the documents' default places) with `run`, which appends each
  command with its output and status to the person's transcript, and `walk`, `owalk` and `saw` over the three below.
- `rig/w.ts`: one Pi session over Pi's RPC mode: typed sentences, commands, what Pi told. `rig/ow.ts`: the same for
  OpenCode over a server of its own. `rig/saw.ts`: what the scripted model was sent under one label: the marked words
  anywhere in a request, inside a `<project-memory>` block, and in the messages that a capture request offered.
- `rig/pidel.sh`: one session deleted in Pi as the README words it (`/resume`, choose, Ctrl+D, Enter).
- `rig/round.sh`: one way of turning Eidnara off and on again with one sentence typed between.
- `rig/install-from.sh`, `rig/person.sh`: the README's install for one person from a directory of five tarballs.
- `rig/tables.ts`: after seat h303's: which tables of a copy of a store hold a word, by session.
- These need `lib.ts`, `peer.ts`, `tty.ts`, `env.sh`, `install.sh`, `setup.sh`, `pi-steps.json` and `oc-steps.json` of
  `origin/eid-outside/eid-1/outside-h303-ergonomics:outside/h303/rig/`, with that seat's scratch path changed to one's
  own; for the Pi persons the peer's list of hosts that it lets through was cut to `registry.npmjs.org`. Those files
  are not copied here. `scan.sh` is seat h457's.
- `rec/<person>.transcript`: every step by its label. Persons: `p1` (Pi: the off time with two sessions deleted, an
  erase and a stop; the documents' four steps; a stop in the middle of a capture call; a session's file put back; a
  project's memory deleted while off), `p2` (Pi: a capture call answered 100 s late, also at the first opening behind the
  return, and one refused there; a daemon that hangs for 27 s; four
  ways of turning on again), `p3` (Pi: the release of 29 December updated to the tip without the stop; a session
  deleted while the package was out), `p4` (Pi: the prototype, below), `o1` (OpenCode:
  two sessions deleted while off, a control deleted while on, a delete from another folder, a session deleted while its
  capture call waited, the way round by `drop-waiting`, the plugin's entry taken out
  and put back), `o2` (OpenCode: the update without the stop, and two sessions deleted under the mismatched daemon).
- `rec/peer-<person>/<label>.jsonl`: each request that the scripted model was sent under that label, whole where it is
  under 64 KiB. `rec/forget-*.screen.txt`: the screens of `/eidnara-forget`. `rec/k1.out`, `rec/t1.out`, `rec/race1.out`,
  `rec/v2.out`, `rec/late1.out`: sessions
  that ran beside a command.
- `requests/`: the seat's requests as filed, the result table among them.

## The prototype

The branch's second commit changes the product for Pi: the first opening behind a session's deletion leaves the capture
queue alone and says so (`packages/pi-plugin/src/opened-sessions.ts`, `index.ts`, `commands/eidnara-forget.ts`, two
tests, four lines of the README). Person `p4` ran it: the tip's five tarballs with this plugin's in the place of the
tip's. `rec/p4.transcript`, `rec/peer-p4/`, `rec/forget-first-p4.screen.txt`. The labels `g1` to `h2-later` there are a
control that was set up wrongly (the session was deleted in a Pi with Eidnara on, whose own opening had read the queue
while the file still stood); `k1` to `l2-later` is the control that counts. The measured comparison stands in
`requests/OUTSIDE-use-prototype-first-opening-behind-a-deletion.md`.
