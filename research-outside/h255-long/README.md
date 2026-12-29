# Seat h255's rig: one session kept open for 2,000 turns

Outside seat `outside-explore-system` h255 of campaign eid-1, 29 December 2026. These files drove the runs behind the
requests `OUTSIDE-explore-*` of that seat. They are a measurement's tools: no ticket lands them, and they change no
code of the product. The three commits ahead of this one on the branch are the prototypes that the runs measured.

The runs used installs of the default branch at `41b0d4e7b` (arms `a-*`) and of this branch (arms `b-*`, `c-*`,
`d-*`), built and packed by the README's Install steps, with Pi 1.10.0 (the pinned closure, RPC mode), OpenCode 1.19.6
(`opencode serve`), Node.js 24.24.0 and Bun 1.3.14 on x86_64 Linux (96 cores), the data roots on XFS on the worker's
EBS volume.

## What stands where

- `long.ts` (Bun): the driver. It imports the repository's own test pieces by path (`PiRpcClient`, `spawnOpencode`,
  `dialDaemon`), opens one session of one harness in a made-up repository, with the installed plugin or without, and
  types `H255_TURNS` turns into it. The daemon is the one that the harness starts from the installed payload. Each
  `H255_EVERY` turns it writes one row to `ROOT/out/snaps.jsonl`: the requests of the hundred, the daemon's and the
  harness's `/proc` figures, every file of the data root with its size, the rows of every table and the bytes of the
  largest ones (`dbstat`), the daemon's own timing lines by stage, the model calls so far, and which typed rules the
  newest request still holds. `H255_HARNESS_RESTARTS` and `H255_DAEMON_RESTARTS` name the turns behind which the
  harness is closed and opened on the same session, or the daemon restarted with `eidnara daemon restart`. Behind the
  last turn it opens the session once more, and then a new session of the project.
- `turns.ts`: the made-up repository (160 source files, 60 run logs) and the turns: a cycle of ten kinds of work (talk,
  a file read, a log printed, two files and a count, a pasted text of 6 KB, a note written, a search), a typed rule
  each 20 turns and a correction of one each 100.
- `model.ts`: the scripted model, on the repository's Bedrock peer behind its TLS front. It answers the conversation
  with the turn's tool calls, a summary request with segments of four lengths for each five typed turns, an extraction
  with each typed rule whole (a correction names the statement it replaces), a title and a harness's own compaction.
  It writes one row a request to `requests.jsonl` (bytes by part, the bytes at the head that equal the request before)
  and one row for each other call to `calls.jsonl`. A token is 3.5 bytes, and a request over the window is refused in
  a provider's words.
- `probe.ts`: the reads of processes, files and stores. They change nothing.
- `table.ts`, `final.ts`: `bun final.ts R a pi` prints the table of measure by turn count of arm `a-pi-on-a`, the
  spread of `a-pi-on-b`, and the same session without Eidnara beside it; `bun table.ts ROOT` one arm with its tables.
- `events.ts`: folds and captures that failed, passes that were not applied, notices, and the person's added wait
  against the same turns without Eidnara. `summary.ts`: one line an arm of what no cache held. `capture-time.ts`: the
  time from a typed rule to its stored statement. `weigh.ts`: what a store weighs packed, and without its folded text
  and its receipts, on copies.
- `form.ts`: the trial of the two forms of the write that empties a folded block's text (`UPDATE` in place against
  `INSERT OR REPLACE`), on a copy of a finished store.
- `rows.ts`: the rows of each table of the two stores and the threads and descriptors of the daemon and of the
  harness, by turn count.
- `reopen.ts`: opens the long Pi session of a finished root three times more and prints where the first turn behind the
  opening spends its time, by function, from a CPU profile of the Pi process. `patch-count.pl` adds one line to a copy
  of the installed plugin that writes a line for each call of the capture checkpoint, and `batches.ts` counts those
  calls over a session file by the checkpoint's rule.
- `trace.ts`: opens a finished Pi root, types ten short turns and has `strace` write the daemon's file calls.
  `classes.sh` sums a trace's time ahead of each pass by the file a thread touched last; `timeline.sh`, `gaps.sh` and
  `sumtrace.sh` print one pass's calls. `inject-ab.sh` types twenty turns into the long and the short session with the
  project's memory delivered and with `memory.auto_inject.enabled` false, nothing attached, and `stages.sh` gives the
  median of each field of the daemon's timing lines. `holders.ts` asks a running daemon what its caches hold.
- `flake.sh`: runs a filter of the daemon's unit tests from a built test binary several times and counts what failed.
- `env.sh`, `run.sh`, `start-all.sh`, `stop-root.sh`, `build-proto.sh`, `prereq.ts`, `archive.sh`: the driver's
  environment (a `HOME`, cache and temporary directory of its own), its start in the background, the ten arms of one
  build, the end of a run that is stopped early, the Install steps for a worktree, and the packing of the records.
- `runs/<arm>/`: the records of each arm (`snaps`, `requests`, `calls`, `turns`, `opens`, `notices`, the driver's
  log). `tables/`: the tables as printed, one for each build and harness. `traces/`: the output of `reopen.ts`, the count
  of the capture calls, the two `strace` files of `trace.ts`, and the daemon's timing lines of `inject-ab.sh`. `tests/`: what each run of the
  daemon's unit tests ended with, on the branch's head and on the tip's test binary.

The paths in these files are the seat's scratch paths and have to be changed to run them.

## The arms

`<build>-<harness>-<on|off>[-a|-b|-r]`: `a` is the default branch, `b` the first prototype with an earlier form of
the second, `c` those and the third, `d` the branch's head. `-q` are three OpenCode arms (`a` with and without, `d`
with) that ran once more side by side from 12:57 to 14:01 UTC, for the person's wait at the same hours; the seat's test runs
and traces ran beside them. `-a` and `-b` are two runs of one build, with the harness
reopened at turns 700 and 1,400 and the daemon restarted at 1,000; `-r` reopens each 100 turns. All arms of a build
ran side by side, and those of the later builds beside the ones still running.

## Limits

The model is a script that answers at once, so nothing here says how well an agent works. A turn follows the one
before it after one second: 2,000 turns pass in 42 minutes in Pi and 65 in OpenCode, no pause outlasts the prompt
cache's five minutes, and no sweep that waits for an age runs. The scripted agent never calls `eidnara_reduce`. The
sorting calls of standing rules get no usable answer. The daemon's test suite ran on the same host from 11:45 to 11:51
UTC, and each arm has a handful of slow turns in those minutes. In the arms without Eidnara the scripted compaction
keeps no rule, so their count of rules says nothing of the harness.
