# Brief for helper R: data roots behind the product's own roads, and two large roots

You are a helper of an outside seat (h260) of a campaign on the repository `ahrav/eidnara`, checked out at
`/data/tsw/checkout` (default branch tip `6b2eedd55`, already built: the release `eidnara-host`, the plugins, and the
payload at `/data/tsw/checkout/packages/host-linux-x64-gnu`). The host is x86_64 Linux with 96 cores. The seat is
writing a read-only checker for a whole data root (like fsck). Your job is to WRITE AND RUN DRIVERS that produce
stopped data roots, each left behind one of the product's own operations, and copy each whole root. You write code
and run it; you do no analysis of the roots. Another helper produces killed roots; that is not your work.

## Deliverable

Under `/data/tsw/tmp/h260.FVfAD5/r/out/` one directory per root, each a whole copy (`cp -a DATAROOT/. COPY/`) taken
while the daemon is STOPPED (launcher `stop` answered, `status` reads stopped). Names and contents, in this order of
priority (deliver each as soon as it stands, and append one line to `/data/tsw/tmp/h260.FVfAD5/r/out/roots.jsonl`
when a root is ready: name, path, what was done, counts you know such as how many memories were written):

1. `fresh`: the daemon started on an empty root and stopped; nothing else.
2. `m1000`: 1,000 memories written through the product's own explicit write road (see below), of which every tenth
   was then corrected once (a supersession chain of two) and every fiftieth retired. Spread over 2 workspaces
   (project roots: two directories that are git repositories of their own).
3. `m50000`: the same shape with 50,000 memories. If the rate you measure says this takes more than 25 minutes,
   write as many as fit in 25 minutes and say the count.
4. `session-delete`: a root in which sessions were typed through an OpenCode harness with source capture on (so
   typed messages are evidence objects in the kernel store), at least 10 sessions of 4 messages, then 5 of the
   sessions deleted with the wire's `session.delete`, the daemon left running 30 seconds, then stopped. Also keep the
   copy taken (stopped) before the deletes as `session-delete-pre`.
5. `erase-decision`: on a copy of the state of `m1000` (or a smaller root of its kind): 20 memories' text erased with
   the wire's `erase_decision` (section 7.16 of `/data/tsw/checkout/docs/host-wire-protocol.md`), then stopped.
6. `erase-project`: then one whole workspace's memory deleted with `erase_project` (section 7.17), then stopped.
7. `search-rebuild`: a root with search admitted (see `installSearchAdmission` below), at least 200 memories written,
   the search caught up, 20 memories retired and 20 corrected, then the search projection rebuilt by the product's
   own operation (find it: the lifecycle requests `search.lifecycle.*` of the wire or the launcher's subcommands;
   `packages/e2e-tests` has tests that rebuild), waited until caught up, stopped. Keep `search-rebuild-pre` (stopped,
   before the rebuild) too.
8. `restore`: the README's way back (README.md, section "The contract release's pinned build": with the daemon
   stopped, copy `DATAROOT/eidnara/context` whole with `cp -a`; start; write 100 more memories, retire 10 older ones,
   delete a session; stop; move `context` away and put the copy back; start; let it run 30 seconds; stop). Keep the
   copy of the root right after putting the old `context` back and before the start as `restore-pre-start`, and the
   stopped root after it as `restore`.
9. `update`: a root written by the newest published release (tag `eidnara-2026.12.28.4`, commit `a932e6fb7f44`) and
   then started once by the tip's build. For the release's build: `git -C /data/tsw/checkout worktree add --detach
   /data/tsw/tmp/h260.FVfAD5/r/rel a932e6fb7f44`, build there with
   `CARGO_TARGET_DIR=/data/tsw/tmp/h260.FVfAD5/r/rel-target cargo build --release --locked -p daemon --bin eidnara-host`
   and the README's install steps for the payload (see `/home/tsw/research/outside/build-rest.sh` for the steps that
   built the tip's payload; reuse the fetched inputs with `--inputs-dir /data/tsw/checkout/target/host-inputs`).
   Write 300 memories and type some sessions with the release's build, stop, keep `update-pre`; start with the tip's
   payload, let it run 30 seconds, stop, keep `update`. Remove the worktree at the end with
   `git -C /data/tsw/checkout worktree remove --force /data/tsw/tmp/h260.FVfAD5/r/rel`. This item is last: skip it
   if time runs out, and say so.

## How to drive the product (what the seat already knows)

- Start and stop: the repository's own helper `PayloadHost` in
  `/data/tsw/checkout/packages/e2e-tests/src/rust-runner/payload-host.ts` (`PayloadHost.start(dataDir, payloadDir)`,
  `installSearchAdmission()`, `waitForAdmitted`, `seed`). Its `stop()` REMOVES the data root: do not call it on a
  root you still need; run the launcher yourself (`payload/bin/eidnara-host stop` with `XDG_DATA_HOME` set) as the
  earlier seat's script `/data/tsw/tmp/h260.FVfAD5/h227/outside-h227/lab3/real4.ts` does. That script, with its
  helpers `/data/tsw/tmp/h260.FVfAD5/h227/outside-h227/lab/lib.ts` and `lib2.ts`, is a working reference for: the
  launcher, an OpenCode harness against the product's daemon (`RustTestHarness.createWithHost`), `dialDaemon`,
  `routeOpen`, and `session.delete` over the wire. Its scratch paths are dead: copy what you need.
- Explicit memory writes are the road of the `eidnara_memory` tool: `kernel.commit` over the wire. The plugin's
  client is `/data/tsw/checkout/packages/opencode-plugin/src/shared/kernel-client/client.ts` (read it and its tests
  for writes, corrections, retirements). Use it through a connection opened with `dialDaemon`
  (`/data/tsw/checkout/packages/e2e-tests/src/rust-runner/dial.ts`).
- The data root is `XDG_DATA_HOME`; its path must be 84 bytes or fewer, mode 0700: use
  `/data/tsw/tmp/h260.FVfAD5/r/<short>/d`. Give each daemon its own `HOME` and `XDG_CONFIG_HOME` beside it.
- Texts are made up and harmless, each distinct (for example "h260 m1000 rule 0417: the pellam queue drains at six").

## Rules that hold for everything you do

- Write no Python and start no Python interpreter. Use Bun 1.3.14 and shell. Put `/opt/node/line-24/bin` first on
  the PATH in the first shell line of every command that runs `bun`, `tsc`, `node` or a package build (a bare `node`
  here is the wrong version). Download no Node release.
- Scratch files only under `/data/tsw/tmp/h260.FVfAD5/r/`. Never list or glob `/data/tsw/tmp` itself (it holds
  hundreds of thousands of entries of other programs); always name full paths inside your directory.
- Change no tracked file of `/data/tsw/checkout`, make no commit, push nothing, open no pull request, switch no
  branch of that checkout (the one `git worktree add` of item 9 is the only git write, and you remove it). Your
  scripts live in `/home/tsw/research/outside/h260/roads/` with a short `README.md`. Run bun scripts with the working
  directory `/data/tsw/checkout/packages/e2e-tests` so that the package's imports resolve.
- The login's own configuration stays untouched: nothing under `~/.config`, `~/.local/share`, `~/.pi`, `~/.cache` is
  written or used as a data root; every process you start gets `HOME`, `XDG_CONFIG_HOME`, `XDG_DATA_HOME`,
  `XDG_CACHE_HOME` and `TMPDIR` under your scratch directory.
- Do not change the clock, do not fill a disk, signal only processes your own scripts started. At the end stop every
  daemon and OpenCode process you started and say so.
- Read no file whose name marks it as holding a login, token, credentials or a key (`.env`, `.npmrc`,
  `release/provider-credentials.json`, and the like). Do not print tokens from `connection.json` or `rpc/*.json`.
- Run no review panel and no review of any pull request. Read nothing of pull request #1448 and nothing of the
  remote branches `eid-outside/eid-1/h74-injection` and `eid-outside/eid-1/h98-review`.
- Write long files in parts: a first write of at most 100 lines, then appends of at most 100 lines each, one call
  each. A model response is cut after 300 seconds.
- Start a background command as `command > log 2>&1 & echo $! > /data/tsw/tmp/h260.FVfAD5/r/name.pid` and wait on
  that pid with a time limit; never loop on `pgrep -f`.
- If a tool or a provider stops one of your calls, do not send it again in any form: note it and go on.
- Budget: 80 minutes of wall-clock time. Deliver items 1 to 3 first (the seat needs `m1000` and `m50000` for its
  timing), then the rest in order. When done or at the budget, write `/data/tsw/tmp/h260.FVfAD5/r/DONE` with one line
  naming the roots that exist.

## Your final message

Under 250 words: which roots exist and where, the measured write rate, what each road really did, what you skipped
and why, and that every process you started is stopped and the worktree is removed.
