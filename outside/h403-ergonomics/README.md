# Seat h403 (outside, use, ergonomics): the product's model work as a program meets it

Campaign eid-1, 31 December 2026, for the source's statement O5.4 (optional model work runs through the host's
accounting, deadlines and cancellation). The programs and the records of the seat's bet. The findings and the table
are requests to the campaign's lead (`OUTSIDE-use-*`); nothing here is a product change, and no file here belongs in
a tree that a ticket lands.

The runs were made in a tree of the default branch at `97144c3e11` with a release `direct_host_fixture` daemon and
the pinned harness closures (Pi 1.10.0 under Node 24.24.0, OpenCode 1.19.6), Bun 1.3.14, on x86_64. To run a cell:
build `direct_host_fixture` (release, feature `direct-host-fixture`), the TypeScript packages and the shared-memory
addon in that tree and start from its root with `S` (a scratch directory) and `RUNS` (where the records go) set.
Every text is made up and no request left the host.

## What a cell is

A harness held by its machine interface, with a fixture daemon, a data root and a supplier of its own. The person at
the screen of seat h280 is here a program: it sends commands, reads records and the harness's own account, sends the
harness's own cancel, closes the input or ends the process, at a moment where one of the product's own model calls
stands at the supplier.

- `meter.mjs` (Node 24): the supplier, seat h280's copy of seat h244's meter, unchanged.
- `stage.ts` (Bun): seat h280's stage with the import paths of this directory and an OpenCode launcher that hands
  every argument on, so that one environment serves `opencode serve`, `stats`, `session list`, `export` and `run`.
- `up.sh`, `down.sh`: a cell's stage, and its end with its data cleared.
- `rpc-door.ts` (Bun): holds one `pi --mode rpc` process, writes every record of its output with the time, and
  serves a local door for a shell script: send a command, wait for a record, close the input, send a signal.
- `lib.sh`: the helpers of a cell.
- `pi-cell.sh <X|A|F|S> <act> <base-port> [suffix]`: Pi over RPC. Moments: X the extraction, A `/eidnara-aug`'s
  researcher, F a fold's summary. Acts: `stats` (read the accounts), `abort` (RPC `abort`), `eof` (close stdin),
  `eofhandled` (close stdin on the answer `handled`), `term` (SIGTERM), `newsession` (RPC `new_session`).
- `pi-oneshot.sh <base-port> [suffix]`: the program that runs Pi once a prompt, N times, then one session left open.
- `oc-cell.sh <X|A|F|S> <act> <base-port> [suffix]`: OpenCode behind `opencode serve`. Acts: `stats`, `abort` (the
  person's session), `abortown` (the session the product made for its call), `term` (SIGTERM to the server).
- `oc-abortown3.sh <base-port> [suffix]`: the harness's cancel sent to each extraction session for three turns, then
  two turns without it. With `KEEP=1` the cell is left standing for a reading of the store by hand.
- `pack.sh`: the small records copied into `runs/`.
- `pi-print.sh <base-port> [suffix]`: `pi -p` and `pi --mode json` for the README's sentences on them.
- `pi-hostlimit.sh`, `oc-hostlimit.sh <base-port> [suffix]`: the person's own limit on a request, set in the
  harness's own configuration, and which of the product's calls it bounds. Pi's cell is void for that question: the
  limit did not bound Pi's own turn.
- `oc-oneshot.sh <base-port> [suffix]`: the program that runs `opencode run` once a prompt.
- `oc-run-aug.sh <base-port> [suffix]`: `/eidnara-aug` typed into `opencode run`, a run that ends by itself.
- `sig.sh <cell>...`: a cell's outcome as one line, to hold two runs against each other.
- `test-at-tip.txt`, `test-with-prototype.txt`: the output of
  `bun test src/hooks/context/memory-capture-native.test.ts` in `packages/opencode-plugin` with the seat's two test
  cases, at `97144c3e11` (141 pass, 2 fail) and with the prototype (143 pass).

- `leftdirs.sh <base-port>`: counts the product's private directories (`eidnara-capture-*`) in the temporary
  directory before and behind a server ended by SIGTERM, one ended by SIGINT (`ENDSIG=INT` of `oc-cell.sh`), and
  three runs of `opencode run`.

Later additions: the act `abortthenprompt` of both cell scripts (the cancel, then the program's next prompt at once,
and the session's user messages read back at the end); `ROUNDWAIT`, `CHUNK` and `STALL` of `oc-abortown3.sh` (the
wait behind each of the first turns; the person's `chunkTimeout`; a supplier that holds an answer halfway).

Moment `S` (the sorting) is in both cell scripts, and `oc-cell.sh` has the act `deleteown` (`DELETE` of the product's
session). `oc-abortown3.sh` with `NOWATCH=1 LIMIT=5000 HOLD=60000` sends no cancel and lets the person's limit end
each extraction.

## The five product commits on this branch

`1ab5a19d69` adds two cases to `packages/opencode-plugin/src/hooks/context/memory-capture-native.test.ts` that fail
at the default branch's tip, and `3ff9afd2fc` is a prototype in `memory-capture-native.ts` under which they pass.
They belong to the findings `OUTSIDE-use-host-cancel-booked-as-model-failure` and
`OUTSIDE-use-host-deadline-booked-as-model-failure`.

`bb665d6357` adds one case to `packages/opencode-plugin/src/hooks/context/command-handler.test.ts` that fails at
the default branch's tip, and `7ad9dca0d7` is a prototype in `features/context/context-researcher/agent.ts` and
`hooks/context/command-handler.ts` under which it passes. They belong to the finding
`OUTSIDE-use-aug-no-cancel-for-a-program`, its OpenCode half; `aug-test-at-tip.txt` and
`aug-test-with-prototype.txt` are the test file's output on each side.

`054dde2571` is a prototype of one line in `packages/pi-plugin/src/index.ts`, with no test: Pi's status key
`eidnara-capture` says "Memory capture: reading" while an extraction is at the model. It belongs to the finding
`OUTSIDE-use-one-prompt-runs-cut-their-own-extraction`. The cells `pi-oneshot-statusproto`, `-statusproto-r2`
(`WAITCLEAR=1`, a client that waits for the clear) and `pi-oneshot-statusproto-nowait` ran on Pi's `dist` built with
it, from 06:44 to 06:47 UTC; every other Pi cell ran on the tip's build.

Which build a cell ran on. Pi's cells ran on the tip's build but for the three named above. OpenCode loads the plugin's `dist`, which was built
from the tip at 04:40 UTC, from the prototype at 05:30 UTC, and from the tip's source again at 06:06 UTC (and once more from
both prototypes from 06:37 to 06:42 UTC, for the three cells named `-augproto`). So the
OpenCode cells started between 05:30 and 06:06 ran with the prototype in the plugin: those in which the change can
matter carry `-proto` in their name (`oc-abortown3-proto`, `oc-abortown3-hostlimit-proto`,
`oc-abortown3-limit60-proto`, `oc-abortown3-ownlimit-proto`, `oc-X-deleteown-proto`, `oc-X-deleteown-proto-r2`);
the others of that half hour are `oc-S-abort`, `oc-S-term`, `oc-A-abortthenprompt`, `oc-A-abortthenprompt-r2`,
`oc-X-stats-endterm`, `oc-X-stats-endint`, `oc-oneshot-leftdirs` and `oc-abortown3-chunklimit`, in none of which
OpenCode ended an extraction, which is the one thing the prototype changes. Every other OpenCode cell ran on the
tip's build.

Take base ports below 32768: a port in the kernel's own range was taken once under a cell (`void-oc-F-stats-port-in-use`).

## The records (`runs/<cell>/`)

`timeline.txt` (what the driver did and read, with the time), `meter.jsonl` and `meter.tsv` (the supplier's ledger),
`rpc.jsonl` and `rpc2.jsonl` (every record of Pi's RPC stream; `rpc2` is the process started again with `-c`),
`run<i>.jsonl` and `stay.jsonl` (the one-shot runs), `stats-*.json` (Pi's `get_session_stats`), `books-*`
(OpenCode's sessions, children, `opencode stats` and `opencode session list` at a moment), `status-*.txt`
(`/eidnara-status` as the program got it), `ledger-*.json` (the daemon's own readings through the stage),
`toasts.txt` and `session-errors.txt` (from OpenCode's `/global/event`), `store-jobs.txt` (the store's queue rows).

Two cells are void and kept for the record: `void-pi-X-term-signal-not-sent` (the door's first form sent no signal)
and `void-oc-F-stats-port-in-use`.
