# Brief for helper W: one data root behind an earlier seat's scripted week

You are a helper of an outside seat (h260) of a campaign on the repository `ahrav/eidnara`, checked out at
`/data/tsw/checkout` (default branch tip `6b2eedd55`; the release `eidnara-host`, the packages' builds, the fetched
inputs and the payload at `/data/tsw/checkout/packages/host-linux-x64-gnu` are already built by the steps in
`/home/tsw/research/outside/build-rest.sh`). The host is x86_64 Linux with 96 cores. The seat is writing a read-only
checker for a whole data root. Your job: bring up the rig that an earlier seat (h203) left, run it for a short
"week", stop the daemon, and hand over a whole copy of the stopped data root. You run and adapt scripts; you do no
analysis of the root.

## The rig

`/data/tsw/tmp/h260.FVfAD5/h203/research-outside/h203-week/` holds the earlier seat's files: `README.md` (read it
first, in full), `week.ts` (the driver: real Pi in RPC mode and real `opencode serve` with the INSTALLED plugins, the
daemon that the first harness starts from the installed payload, and the repository's scripted Bedrock peer as the
only model; it types rules, folds, searches, and deletes OpenCode sessions), `env.sh`, `run.sh`, `stop-root.sh`,
`prereq.ts`, `build-rest.sh`. Their paths name the earlier seat's dead scratch directory
(`/data/tsw/tmp/h203.7HmyZL`, `/home/tsw/research/outside/rig`): copy the files to
`/home/tsw/research/outside/h260/week/` and change those paths to `/data/tsw/tmp/h260.FVfAD5/w/...`. The rig needs
the five packages packed with `npm pack` into tarballs and installed with `npm install` into an install directory
(`H203_INST`), as that README and `build-rest.sh` say: pack from the checkout's packages (the pack writes only to the
destination you name; `prepack` may rebuild `index.js` files that are git-ignored) into
`/data/tsw/tmp/h260.FVfAD5/w/tarballs` and install into `/data/tsw/tmp/h260.FVfAD5/w/inst`.

## Deliverable

1. Run the week with `H203_DAYS=2 H203_TURNS=30 H203_PROBE=20` (smaller than the earlier seat's seven days: the seat
   needs the root, not the timing) on the root `/data/tsw/tmp/h260.FVfAD5/w/a` (the data root is `.../w/a/d`; its
   path must stay 84 bytes or fewer). The driver itself stops the daemon with `eidnara daemon stop` behind the last
   day, starts it once more and records; make sure that at the end the daemon is STOPPED (run the installed
   `eidnara daemon stop`, or the launcher's `stop`, with the same `HOME` and `XDG_DATA_HOME` the rig used, and see
   the status read stopped).
2. Copy the whole stopped data root: `cp -a /data/tsw/tmp/h260.FVfAD5/w/a/d/. /data/tsw/tmp/h260.FVfAD5/w/out/week/`.
3. If time is left (budget below), a second root `week-killed`: run the rig again on `.../w/b` with
   `H203_DAYS=1`, and while its day runs (30 to 60 seconds in) SIGKILL the daemon (pid ONLY from
   `.../w/b/d/eidnara/run/host-lifecycle.json`, `phase` `running`), stop the driver, copy the root as
   `.../w/out/week-killed-before/`, then start the daemon with the launcher or the installed CLI, let it run 30
   seconds, stop it, and copy as `.../w/out/week-killed-after/`.
4. Write `/data/tsw/tmp/h260.FVfAD5/w/DONE` with one line naming the copies that exist, and what the driver's log
   said at its end (days run, sessions, rules typed, sessions deleted, whether folds happened, whether capture stored
   memories).

## Rules that hold for everything you do

- Write no Python and start no Python interpreter. Use Bun 1.3.14 and shell. Put `/opt/node/line-24/bin` first on
  the PATH in the first shell line of every command that runs `bun`, `tsc`, `node`, `npm` or a package build (a bare
  `node` here is the wrong version). Download no Node release: if the rig wants to fetch a Node release or cannot
  find its pinned Node, Pi or OpenCode on this host (`prereq.ts` tells), stop there, write what was missing into
  `/data/tsw/tmp/h260.FVfAD5/w/DONE`, and end.
- Scratch files only under `/data/tsw/tmp/h260.FVfAD5/w/`. Never list or glob `/data/tsw/tmp` itself (it holds
  hundreds of thousands of entries of other programs); always name full paths inside your directory.
- Change no tracked file of `/data/tsw/checkout`, make no commit, push nothing, open no pull request, switch no
  branch. Your copies of the scripts live in `/home/tsw/research/outside/h260/week/` with a short `README.md` saying
  what you changed.
- The login's own configuration stays untouched: nothing under `~/.config`, `~/.local/share`, `~/.pi`, `~/.cache` is
  written or used as a data root; every process you start gets `HOME`, `XDG_CONFIG_HOME`, `XDG_DATA_HOME`,
  `XDG_CACHE_HOME` and `TMPDIR` under your scratch directory (the rig's `env.sh` does this; keep it so). The `pi` and
  `opencode` programs of the login (`~/.pi/agent/bin/pi`) are not the rig's: the rig uses the pinned closure the
  repository's own `ensurePiInstall` gives and the pinned OpenCode 1.19.6 (`~/.local/bin/opencode` is that version).
- Do not change the clock, do not fill a disk, signal only processes your own scripts started. At the end stop every
  daemon, Pi, OpenCode and peer process you started and say so.
- Read no file whose name marks it as holding a login, token, credentials or a key (`.env`, `.npmrc`,
  `release/provider-credentials.json`, and the like). Do not print tokens from `connection.json` or `rpc/*.json`.
- Run no review panel and no review of any pull request. Read nothing of pull request #1448 and nothing of the
  remote branches `eid-outside/eid-1/h74-injection` and `eid-outside/eid-1/h98-review`.
- Write long files in parts: a first write of at most 100 lines, then appends of at most 100 lines each, one call
  each. A model response is cut after 300 seconds.
- Start a background command as `command > log 2>&1 & echo $! > /data/tsw/tmp/h260.FVfAD5/w/name.pid` and wait on
  that pid with a time limit; never loop on `pgrep -f`.
- If a tool or a provider stops one of your calls, do not send it again in any form: note it and go on.
- Two other helpers work at the same time under `/data/tsw/tmp/h260.FVfAD5/k/` and `/data/tsw/tmp/h260.FVfAD5/r/`:
  stay out of those directories.
- Budget: 60 minutes of wall-clock time. If the rig is not typing its first day within 35 minutes, write what
  stands in the way into `/data/tsw/tmp/h260.FVfAD5/w/DONE` and end.

## Your final message

Under 200 words: which copies exist and where, what the week did (days, sessions, rules, deleted sessions, folds,
stored memories as the driver's log tells), what you changed in the rig, what failed, and that every process you
started is stopped.
