# Outside seat h706 (attack, load): the scripts of one bet

These are a seat's measurement scripts. They stand on the seat's own branch, open no pull request and are not for
landing. They drive a release build of `eidnara-host` and its payload through two doors while one end is kept from
running: the portable gateway's pipes (`lib.ts`, `soak.ts`, `run.sh`) and a `context` route of the daemon as a Pi or
OpenCode session holds one, through the plugins' own `HostClient` and the shared-memory addon (`wclient.ts`, `wsoak.ts`,
`wrun.sh`). No script asks a model.

The paths of the seat's room (`/data/tsw/tmp/h706.1jT5yo`), of the checkout (`/data/tsw/checkout`) and of the payload
(`packages/host-linux-x64-gnu`, built by `bun run payload:release`) are written out in `daemon.sh`, `lib.ts`, `run.sh`,
`wrun.sh`, `wclient.ts` and `wsoak.ts`: change them for another machine. Run with Bun 1.3.14.

- `daemon.sh <root> <start|stop|status|restart>`: one daemon on a data root of its own, with a home and a configuration
  directory of the seat's.
- `starve.c`: keeps one process of the seat's own from running. `starve duty <period_us> <run_us> <seconds> <pid>` lets
  it run `run_us` in each period whatever it does; `starve quota ...` stops it for the rest of a period once its CPU
  clock has used `run_us`, as a control group's `cpu.max` would. Build with `gcc -O2 -o starve starve.c`.
- `soak.ts <root> <out> <daemon pid> <gateways> <minutes> <chaos> <seed> [cap]`: gateways of a scripted host on one
  daemon. Each sends `write` (put, retire), Read and Find lines, one at a time, with contents it can check, a few of the
  largest size. `chaos` is a list joined by `+`: `none`, `stop-daemon`, `stop-gw` (SIGSTOP and SIGCONT at random
  instants), `duty-daemon`, `duty-gw`, `quota-daemon`, `quota-gw` (through `starve`), `kill-gw` (SIGKILL mid-call and a
  new gateway), `late` (two hosts that read their gateway's output late, through a `cat` that is stopped). It counts
  every line sent and every answer, answers that come twice or under no pending id, answers later than the deadline and
  the grace beyond the gateway's own stop, and ends with a census: every write settled, one Find for every record.
  `run.sh <name> <chaos> <minutes> <gateways> <seed> [cap]` starts the daemon, runs it and removes the root.
- `wclient.ts <root> <project> <name> <lanes> <seconds> <timeout ms>`: one harness-like client. Each lane asks
  `session.status` and `kernel.read` in turn and counts every request and every settlement.
  `wsoak.ts <root> <project> <out> <daemon pid> <clients> <lanes> <minutes> <chaos> <timeout ms>` runs several, with
  `none`, `stop-daemon`, `stop-client`, `duty-*` and `quota-*`. `H706_BUN=<an opencode binary>` runs the clients on that
  binary's own Bun (`BUN_BE_BUN=1`), `H706_NODE=<node>` with `H706_WCLIENT=<a bundle>` on Node.
  `wrun.sh <name> <chaos> <minutes> <clients> <lanes> <timeout ms>` starts the daemon, runs it and removes the root.
- `wstop.ts`: one client stopped once beside others. `wone.ts`, `smoke.ts`: one route request, one gateway, by hand.
- `dbg-patch.sh`: counters for a scratch worktree's addon (calls of the threadsafe function that were accepted, runs of
  the callback, the reactor's `pending`); `wclient.ts` with `debugCounters()` in its lines is the worker of the `dbg-*`
  runs.

The requests that name these runs: `OUTSIDE-attack-deaf-session`, `OUTSIDE-attack-deaf-session-2`,
`OUTSIDE-attack-table`.

Added later:

- `crowd.ts` with `seedbig.ts` and `wsize.ts`: clients that are owed more answers than their connection holds (64
  lanes of `kernel.read` over a project of 40 records of 131 KiB, 5.27 MB an answer) are stopped all at once; a gateway
  that reads every 50 ms and a small session beside them are timed. `stopbeside.ts`: `eidnara-host stop` beside such
  clients. `frozen.ts`: a daemon stopped by a signal, and what `status`, a new Bind, a bound gateway's lines and `stop`
  answer. `tools1.ts`: the gateway's tool mode with its daemon stopped and let go. `wkill.ts`: clients killed with
  requests under way, 400 times. `wstop.ts`, `wpad.ts`: one stop of one client; request bodies up to 16 MiB.
- `wclient.ts` takes `H706_METHOD` (one method for every lane) and `H706_PADS` (sizes of a `pad` member, one drawn
  for each request); `daemon.sh` takes `H706_PAYLOAD` (another build's payload directory) and `lib.ts` `H706_HOST`.
- `table-gw.sh`, `table-w.sh`, `deaf.sh`: the rows of the table requests from the runs' summaries. `keep.sh` copies
  the runs' small records to `~/research/outside/h706/`.
- `dbg-channel.patch.sh`: a probe of one channel's wait for a scratch build (the ring's data-wake generation and
  parked marker, whether a frame is visible, the addon's `data_armed`). `dbg-index.patch` is the `index.ts` part of the
  counters; the perl lines for `index.ts` in `dbg-patch.sh` break on their braces and the script stops after the Rust
  files.

Last: `soak.ts` takes `restart-daemon` (the daemon restarted by its own command about every 20 s; a gateway that
ends at a restart is counted and no anomaly, and an `unavailable` beside a restart is counted by itself);
`wsoak.ts` hands `H706_PADS` and `H706_METHOD` on to its clients; `wclient.ts` gives its connection up on
`generation_retired`, on a request that was not sent for another cause than its own `memory_cap`, and behind three
rounds of `deadline_expired`, and no longer on `server_busy`.
