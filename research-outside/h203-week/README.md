# Seat h203's rig: one daemon through seven compressed days

Outside seat `outside-explore-system` h203 of campaign eid-1, 28 December 2026. These files drove the runs behind the
requests `OUTSIDE-explore-*` of that seat. They are a measurement's tools: no ticket lands them, and they change no
code of the product. They ran against installs of the default branch at `0cc9d3251` (runs A1, A2, L1) and of this
branch's one production commit (run B1), built and packed by the README's Install steps, with Pi 1.10.0 (the pinned
closure, RPC mode), OpenCode 1.19.6 (`opencode serve`), Node.js 24.24.0 and Bun 1.3.14 on x86_64 Linux, the data root
on tmpfs.

## What stands where

- `week.ts` (Bun): the driver. It imports the repository's own test pieces by path (`PiRpcClient`, `spawnOpencode`,
  `BedrockPeer`, `startTlsFront`, `dialDaemon`), starts one daemon by the first OpenCode message from the installed
  payload, and drives `H203_DAYS` days of 20 sessions over three projects, 60 typed turns each, with a fold, 30 typed
  rules a day, a search by the tool in every session, a `/eidnara-memory-mark list` in every OpenCode session and two
  deleted OpenCode sessions a day. At each day's end it writes one JSON row to `ROOT/out/days.jsonl`: the daemon's
  `/proc` status, every descriptor by kind, every file of the data root with its size, the rows of every table of
  every SQLite file, 100 direct `kernel.read` requests (the list and the search's scan), and two probe sessions in Pi
  (100 plain turns, whose passes the daemon's own `eidnara-pass-timing` lines time, and 100 turns that search). Behind
  the last day it stops the daemon with `eidnara daemon stop`, starts it by a first message and records once more.
- `table.ts`: `bun table.ts ROOT [ROOT2]` prints the day-by-day table of a run, and the second run's last day with the
  spread beside it.
- `stages.ts`: `bun stages.ts ROOT` prints the median of every stage of the pass-timing lines of each day's plain
  probe.
- `env.sh`, `run.sh`, `stop-root.sh`: the driver's environment (a `HOME`, cache and temporary directory of its own),
  its start in the background on a root of its own, and the end of a run that is stopped early.
- `prereq.ts`: whether the pinned Node, OpenCode and Pi stand here.
- `build-rest.sh`, `build-proto.sh`: the README's Install steps behind the cargo build, for the tip and for the
  prototype.

## To run it

In a checkout that is built by `build-rest.sh`, with the tarballs installed by `npm install` into the directory that
`H203_INST` names:

    ./run.sh /path/to/a/new/root H203_DAYS=7 H203_TURNS=60 H203_PROBE=100 H203_INST=/path/to/the/install
    bun table.ts /path/to/a/new/root

The paths in these files are the seat's scratch paths and have to be changed to run them.

## Limits

The clock is not moved: the daemon has no seam for it, so a week of work passes in eleven minutes of real time and no
sweep that waits for an age runs. The model is a script that answers at once. 60 turns arrive in seven seconds, so
messages wait for capture as they would not behind a person. The search projection stays `refused (no_manifest)`.
