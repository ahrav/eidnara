# Brief for helper K: two hundred killed data roots of the product's own daemon

You are a helper of an outside seat (h260) of a campaign on the repository `ahrav/eidnara`, checked out at
`/data/tsw/checkout` (default branch tip `6b2eedd55`, already built: do not rebuild cargo targets unless a step
below needs a missing one). The host is x86_64 Linux with 96 cores. The seat is writing a read-only checker for a
whole data root (like fsck). Your job is to WRITE AND RUN A DRIVER that produces copies of data roots left by a
SIGKILL of the daemon at a random moment under load, each state copied twice: once right after the kill (before the
next start) and once after the next start has run and the daemon was stopped cleanly. You write code and run it; you
do no analysis of the roots. The seat's checker reads your copies.

## Deliverable

Under `/data/tsw/tmp/h260.FVfAD5/k/out/`: at least 200 pairs of directories
`L<lineage>/k<nnn>-before/` and `L<lineage>/k<nnn>-after/`, each a whole copy (`cp -a DATAROOT/. COPY/`) of one data
root (it holds `eidnara/`, `.eidnara-coordination/`, and `search-families/`, `search-lifecycle/` where they exist),
plus one line per kill in `/data/tsw/tmp/h260.FVfAD5/k/out/kills.jsonl`: lineage, kill number, the milliseconds
into the burst at which the daemon was killed, what the load was doing, the launcher's answer at the restart, and
the paths of the two copies. Plus the driver script(s) in `/home/tsw/research/outside/h260/kill/` and a short
`README.md` there saying how to run it. When done (or at 75 minutes of wall-clock time, whichever comes first) write
`/data/tsw/tmp/h260.FVfAD5/k/DONE` with one line: how many pairs exist. Partial delivery is fine: start producing
pairs as early as possible and keep `kills.jsonl` current, because the seat reads pairs while you still run.

## The protocol of one lineage (run 8 lineages in parallel, 25 kills or more each)

1. A data root of its own, with a SHORT path (84 bytes or fewer in the whole path): `/data/tsw/tmp/h260.FVfAD5/k/L1/d`
   and so on. Mode 0700. Its own `XDG_CONFIG_HOME` and `HOME` under `/data/tsw/tmp/h260.FVfAD5/k/L1/`.
2. Start the product's own daemon from the built payload `/data/tsw/checkout/packages/host-linux-x64-gnu` (launcher
   `payload/bin/eidnara-host start --payload-dir ... --payload-manifest-digest ...`). The repository's own helper for
   this is `PayloadHost` in `/data/tsw/checkout/packages/e2e-tests/src/rust-runner/payload-host.ts` (it also has
   `installSearchAdmission()`, which makes the daemon admit the search projection: call it, so that
   `search-families/` gets a `search.sqlite`; if that costs more than ten minutes to get working, go on without it and
   say so). Note that `PayloadHost.stop()` removes the data root: do not use it for the lineage's root; run the
   launcher's `stop` yourself.
3. Load, all of it through the product's own roads:
   - an OpenCode harness with the built plugin, typing messages into sessions (source capture on, so typed messages
     become evidence objects in the kernel store). A working reference that did exactly this against the product's
     daemon ten hours ago is `/data/tsw/tmp/h260.FVfAD5/h227/outside-h227/lab3/real4.ts` with its helpers
     `/data/tsw/tmp/h260.FVfAD5/h227/outside-h227/lab/lib.ts` and `lib2.ts` (an earlier seat's scripts; their scratch
     paths are dead, copy what you need into your own files). It uses `RustTestHarness.createWithHost` from
     `/data/tsw/checkout/packages/e2e-tests/src/rust-harness.ts`, `dialDaemon`, and the launcher. Use the eidnara
     config `{ memory: { auto_capture: true }, source_capture: { enabled: true } }`; no model answers the daemon's
     capture calls in this setup, so capture jobs will wait or fail, which is wanted (rows in the capture queue). If
     `auto_capture: true` makes typed turns fail or hang, use `false` and say so in the README.
   - explicit memory writes over the daemon's wire, the road of the `eidnara_memory` tool: writes, corrections of
     earlier writes (so that supersession chains exist), retirements. The plugin's client for this is
     `/data/tsw/checkout/packages/opencode-plugin/src/shared/kernel-client/client.ts` (read it and its tests for the
     API); use it through a connection opened with `dialDaemon`.
   - `session.delete` over the wire for sessions typed earlier (as `real4.ts` does), and reads (`kernel.read`).
   Keep typed texts made up and harmless (for example "h260 k03 note 17: the pellam queue was slow on Tuesday").
4. A kill: while a burst of that load runs (typing, writes, deletes all at once), wait a random 0 to 3000 ms, then
   SIGKILL the daemon's process. Take the pid ONLY from the data root's own record
   `DATAROOT/eidnara/run/host-lifecycle.json` (`pid`, with `phase` `running`), as `real4.ts` does. Signal no other
   process. Wait until `/proc/<pid>` is gone.
5. Copy the whole root: `cp -a DATAROOT/. .../out/L1/k001-before/`.
6. Start the daemon again with the launcher. Wait until it serves (a `kernel.read` or `session.status` answers), let
   it run 3 seconds with no load, then run the launcher's `stop` and wait until it reports stopped. Copy the whole
   root again to `k001-after/`. Start the daemon again and go on with the same root (state accumulates over the
   lineage). Reconnect or recreate the harness and clients when they lost the daemon.
7. Every fifth kill of a lineage, aim the kill at a `session.delete` (kill 0 to 30 ms after sending it) instead of a
   random moment, and every seventh at the first second after a start (kill 0 to 1000 ms after the launcher's
   `start` returned, while the load begins).

## Rules that hold for everything you do

- Write no Python and start no Python interpreter. Use Bun 1.3.14 and shell. Put `/opt/node/line-24/bin` first on
  the PATH in the first shell line of every command that runs `bun`, `tsc`, `node` or a package build (a bare `node`
  here is the wrong version). Download no Node release.
- Scratch files only under `/data/tsw/tmp/h260.FVfAD5/k/`. Never list or glob `/data/tsw/tmp` itself (it holds
  hundreds of thousands of entries of other programs); always name full paths inside your directory.
- Change no tracked file of `/data/tsw/checkout`, make no commit, push nothing, open no pull request, switch no
  branch. Your scripts live in `/home/tsw/research/outside/h260/kill/`. Run bun scripts with the working directory
  `/data/tsw/checkout/packages/e2e-tests` so that the package's imports resolve.
- The login's own configuration stays untouched: nothing under `~/.config`, `~/.local/share`, `~/.pi`, `~/.cache` is
  written or used as a data root; every process you start gets `HOME`, `XDG_CONFIG_HOME`, `XDG_DATA_HOME`,
  `XDG_CACHE_HOME` and `TMPDIR` under your scratch directory.
- Do not change the clock, do not fill a disk, signal only daemon processes that your own launcher started. At the
  end stop every daemon and OpenCode process you started (launcher `stop` for each lineage root) and say so.
- Read no file whose name marks it as holding a login, token, credentials or a key (`.env`, `.npmrc`,
  `release/provider-credentials.json`, and the like). Do not print tokens from `connection.json` or `rpc/*.json`.
- Run no review panel and no review of any pull request. Read nothing of pull request #1448 and nothing of the
  remote branches `eid-outside/eid-1/h74-injection` and `eid-outside/eid-1/h98-review`.
- Write long files in parts: a first write of at most 100 lines, then appends of at most 100 lines each, one call
  each. A model response is cut after 300 seconds.
- Start a background command as `command > log 2>&1 & echo $! > /data/tsw/tmp/h260.FVfAD5/k/name.pid` and wait on
  that pid with a time limit; never loop on `pgrep -f`.
- If a tool or a provider stops one of your calls, do not send it again in any form: note it in the README and go on
  with other work.
- Budget: 75 minutes of wall-clock time. Get ONE lineage producing pairs first (aim: first pair within 20 minutes),
  then start the other seven. If the OpenCode harness cannot be made to work within 25 minutes, drop it and run the
  load over the wire alone (explicit writes, corrections, retirements, reads), and say so.

## Your final message

Under 250 words: how many pairs exist and where, what the load really did (which of typing, writes, corrections,
retirements, deletes, search admission worked), what you dropped and why, and that every process you started is
stopped.
