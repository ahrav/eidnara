# Seat h203's rig: one daemon through seven compressed days

Outside seat `outside-explore-system` h203 of campaign eid-1, 28 December 2026. These files drove the runs behind the
requests `OUTSIDE-explore-*` of that seat. They are a measurement's tools: no ticket lands them, and they change no
code of the product. They ran against installs of the default branch at `0cc9d3251` (runs A1, A2, L1, S1, E1, E2) and of this
branch's one production commit (run B1), built and packed by the README's Install steps, with Pi 1.10.0 (the pinned
closure, RPC mode), OpenCode 1.19.6 (`opencode serve`), Node.js 24.24.0 and Bun 1.3.14 on x86_64 Linux, the data root
on XFS on the worker's EBS volume.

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

## The runs

- A1, A2: the tip twice, seven days each, one after the other on an idle host: the table and its spread.
- B1: the prototype (this branch's commit on `crates/memory-store`), the same seven days.
- L1: the tip, 28 days on cores 0 to 47 while the prototype's tests and the three short runs below held the other
  cores; its days 1, 3 and 4 are disturbed by those tests.
- S1: three days of 120 Pi sessions of six turns, no rules (`H203_RULES=0`): many sessions, few passes.
- E1: three days of the week's shape with no rules. E2: the same with `memory.auto_capture` off
  (`H203_CONFIG_EXTRA`).

`holders.ts ROOT [SECONDS]` asks the daemon for its own account of what its caches hold (`memory_holders` and
`process_memory` of a status with no session). `strace-probe.sh` and `strace-paths.sh` count, or list, the system
calls of a run's daemon for a few seconds behind a line of the driver's log. `H203_TABLE_DAYS=0,7,14,21,28,29 bun
table.ts ROOT` prints those days alone.
- C1: the prototype with `ideas-2-3.patch` applied to the working tree (no commit holds it), built by
  `build-proto2.sh`, the same seven days: ideas 1 to 3 of the request `OUTSIDE-explore-scan-receipts` together.
  Two tests of `crates/memory-store` count a receipt that the patch no longer writes and fail with it.
- B2: the prototype a second time, for its spread.

The byte counts by table come from the system's `sqlite3` (`select name, sum(pgsize), count(*) from dbstat group
by name order by 2 desc`) on a stopped daemon's files; Bun's SQLite has no `dbstat`.

## A correction to the first commit's message

The message of `446259fcd` quotes the commit of 12 September (`fae42104c`) with "so the audit tables no longer grow
with the pass count" as if that commit had covered the receipt that `trace_pass_settled` keeps. It had not: it gave
the skip to the receive's breadcrumb and left the completion's recording its clean scan, and the property document
says so. The write of a settled pass, which is both since 8 December, records as the completion did. The change of
`446259fcd` therefore extends the receive's skip to that write and changes one sentence of that document's rule;
the request `OUTSIDE-explore-settled-pass-receipt` says what it trades.
