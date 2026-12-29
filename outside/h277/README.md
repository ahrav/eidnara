# Outside seat h277 (use, ergonomics), campaign eid-1: the rig and the records of "two hands on one memory"

This directory stands on the seat's own branch and is no part of any tree that lands. It holds what the seat's requests
(`OUTSIDE-use-*.md`, copied under `requests/`) cite, so that a reader can check a row or run a cell again. It changes no
code of the product, opens no pull request and is no test of the repository.

The bet (the lead's, of 15:55 UTC on 29 December 2026, taken as offered at 16:47 UTC): one project with a Pi window, an
OpenCode window, a host of the contract's tool mode and an operator's shell; ten kinds of memory; for each, two hands
act on it in the same moment in every pair that makes sense, at least ten times with small shifts of time and once with
the daemon restarted between the two answers; then what each hand was told, what a new session of each harness is
given, what the list shows and what a read by the first id gives. Walked on a build of `origin/main` at
`ad82686441a682788aedb43cf2cfabff772b0bde`, built and installed by the README's Install block alone, with Pi 1.12.0,
OpenCode 1.19.6, Node.js 24.24.0 and Bun 1.3.14 on an x86_64 host, behind a scripted model, from 16:46 UTC.

## What is here

- `rig/peer.ts`: the scripted model, after seat h245's (after h229's and h225's). It answers Amazon Bedrock's
  `converse-stream` under Bedrock's host name behind a CONNECT proxy, with no provider and keys of no account, and
  writes every request to a file. A typed line `CALL <tool> <json>` gets that tool call and the tool's answer is read
  back as `TOOL SAID: ...`; `SAY <text>` is answered with the text; a capture request is answered for three made-up
  sentence forms ("For T we use V.", a user's rule; "We plan to move T to V next week.", open work; "Observed that T
  uses V.", an assistant's report that contests a rule of another value), with `replaces`, `duplicate_of` and
  `contests` as the capture prompt asks. `rig/edit-peer2.ts` and `rig/edit-peer3.ts` are the two places where the
  script was brought closer to that prompt during the walk, each with the runs it touched in its head.
- `rig/lib.ts` (h229's, with `edit-lib1.ts`, `edit-lib2.ts`: a confirmation that the walk can hold, a command that
  returns when Pi has answered, Pi's custom entries as told text), `rig/hands.ts`: the windows (Pi over `pi --mode rpc`,
  OpenCode over `opencode serve`, the operator's `eidnara-host workspace erase-record`, the host's seeding statement and
  its tool-mode server) and the helpers.
- `rig/cells.ts`, `rig/race.ts`, `rig/run-all.sh`, `rig/run-own.sh`, `rig/run-rest.sh`: the cells (a kind of memory by
  a pair of acts), the runner of one cell (14 shifted runs, one restart run, the open windows' next turn, a new session
  of each harness), and the order they ran in. `rig/edit-race*.ts`, `rig/edit-cells2.ts` to `rig/edit-cells4.ts`, `rig/edit-own.ts`,
  `rig/edit-lane.ts`, `rig/edit-same.ts`, `rig/edit-notes*.ts`: the changes to the rig in order, each with its reason. `rig/fix-block.ts`: the new sessions'
  block read again from the model's log for the cells that ran before `edit-race3.ts` and `edit-race4.ts`.
- `rig/probe-late.ts` (with `edit-late*.ts`: the modes `idle`, `newer`, `status`, `drop`, a delayed extraction, two Pi
  windows), `rig/probe-window.ts`, `rig/probe-same.ts`, `rig/probe-base.ts`, `rig/probe-merge.ts`, `rig/probe-confirm.ts`,
  `rig/probe-notes.ts`, `rig/probe-notes-restart.ts`: the probes beside the cells, on a second data root with a scripted model of its own.
- `out/prototype-earlier-version-refusal.patch`, `rig/proto-edit.ts`, `rig/proto-edit2.ts`: the seat's prototype of one answer (the memory tool's refusal under an id that a correction replaced names the newest version), as a patch against the tip and the two edits that made it; `out/cells/note-revise-revise-proto.json` and `note-merge-archive-proto.json` are the same two cells run on a build with the patch. The patch stands in this directory alone.
- `rig/table.ts`, `rig/counts.ts`, `rig/tally.ts`, `rig/check-restart.ts`: the reading of the records (`counts.txt` is of the 37 cell runs of the first filing, so that it gives the numbers the requests cite; `counts-all.txt` holds the five later cell runs too; neither holds the two prototype cells).
- `rig/explore1.ts`, `rig/trial0.ts`: the first, sequential look at each act.
- `out/summary.md`: every cell, its runs by outcome with their offsets, and each answer word for word (ids, counters
  and topic words masked). `out/counts.txt`: how often each answer was given, by surface. `out/cells/<cell>.json`: the
  record of a cell (each run: the two acts with their times and answers, what the model was sent, the list, `show`,
  `get`, the host's Find and Reads; then the list at the cell's end, the next turn and the new sessions).
  `out/probes/*.json`: the probes. `out/*.log`: what the runners printed. `out/explore1.txt`: the first look.
- `requests/`: the seat's requests to the lead as filed.

Not here, for their size: what each harness printed line by line and every request the scripted model was sent. They
stand under `~/research/outside/h277/` on the seat's host (`sessions.tar.gz`, `peer-logs.tar.gz`).

## What it is not

No benchmark and no change to the product: the prototype is a patch file. The paths in the rig are those of the seat's scratch directory
and have to be changed to run it elsewhere. The rig starts two daemons under data roots of its own and uses no login,
no provider and no key. The model is a script that answers in a millisecond: the records show what the product does
with what a model answers and what it tells a person, and not what a real model answers; the offsets at which two acts
cross are this rig's (one probe runs with an extraction of 3 seconds).
