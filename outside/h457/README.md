# Outside seat h457 (use, usability), campaign eid-1: "the rebuild I am sent to"

The rig and the records behind the seat's requests (`requests/`). No part of a tree that lands: no code of the product is
changed and no test of the repository is here. Build: `origin/main` at `a0b06f5f818c57633a6afdde93d02b7b5226b084`, built and
installed by the README's Install block on x86_64; the payload's eight locked inputs came from the host tarball of the release
`eidnara-2026.12.29` on GitHub, checked by the lock's sums. Bun 1.3.14, Node.js 24 from `/opt/node/line-24`, Pi 1.10.0.
The result tables are `requests/OUTSIDE-use-table-1.md` (the operator's road) and `requests/OUTSIDE-use-table-2.md` (Pi sessions
and the moved clock). The paths in the records are those of the seat's scratch directory.

- `rig/install-block.sh`: the README's Install block at the tip, and the example that writes the test-only admission records.
- `rig/lib.sh`: one person's shell for the operator's road (a HOME, a data root, a configuration directory and a TMPDIR of its
  own; five variables in the environment) and `run`, which appends each command with its output and status to a transcript.
- `rig/ask.ts`: one launch of the gateway's tool mode as the README words it, one `memory_find`, one `memory_read` a result.
- `rig/scan.sh`: `grep -a -o -F` for each needle over every file of a data root, and over file names.
- `rig/evidence.ts`: the Kernel's evidence rows for an artifact digest, read on a copy of the store.
- `rig/walk.ts`, `rig/p1.sh` to `rig/p4.sh`: Pi sessions over seat h303's rig. They need `env.sh`, `lib.ts`, `peer.ts`,
  `tty.ts`, `pidelete.sh`, `install.sh`, `setup.sh` and `pi-steps.json` of
  `origin/eid-outside/eid-1/outside-h303-ergonomics:outside/h303/rig/`, with that seat's scratch path changed to one's own
  and `peer.ts`'s import of `eventstream` pointed at the checkout's `packages/e2e-tests/src/bedrock-peer/`. Those files are
  not copied here.
- `rig/clockshim.c`: after seat h303's, a clock for one process (`LD_PRELOAD`, `H457_CLOCK_OFFSET_SECONDS`).
- `rec/<person>.transcript`: every step by its label. Persons `s` (standard installation), `r`, `b`, `c`, `d`, `e` (the
  operator's road with ranked search; copies put back), `p1` (Pi, source capture, ranked search; the moved clock), `p2`
  (the same on a standard installation), `p3` (the first session at a person's speed), `p4` (second runs), `f` (two principals of one workspace).
  `rec/<person>.eidnara.log`: the daemon's log of that person. `rec/p*-sessions/`: what Pi answered. `rec/pidelete-*`: the
  screens of the sessions' deletions.

Ranked search was set up in every case with `eidnara-host install-search-admission` and the two records that
`crates/daemon/examples/search_admission_records.rs` writes for the installed payload; no release file holds such records.
