# Outside seat h410 (use, usability), campaign eid-1: the rig and the records of "the host that is supported and not pinned"

This directory stands on the seat's own branch and is no part of any tree that lands. It holds what the seat's
requests (`OUTSIDE-use-*.md`, copied under `requests/`) cite, so that a reader can check a cell or run it again.
Nothing here changes the product, and the branch opens no pull request.

The bet (the seat's own, for the source's statement O5.2, "where the host supports them"): a person whose harness
stands inside the README's supported range and gives the daemon no copy of a pinned release (Pi 1.8.0 or 1.9.1
with setup's fetch answered no or failing; OpenCode 1.19.5), by the README's Install section, `eidnara setup`,
`eidnara doctor`, the status and the notices alone: which of automatic capture, context selection, summaries,
history edits, retrieval and explicit memory that person is given, each alone, and what each surface says.
Walked on 31 December 2026 from 05:19 UTC on a build of `origin/main` at
`3e3647d13c315b07269661fe9cf0387a148b221d`, installed by the README's Install block (`rig/build.sh`), with Node.js
24.24.0 and Bun 1.3.14 on an x86_64 host, behind a scripted model.

## What is here

- `rig/`: the rig of seats h229, h252, h279 and h331 (`lib.ts`, `peer.ts`, `tty.ts`, `person-env.sh`; branch
  `eid-outside/eid-1/outside-h331-usability`) with this seat's changes. `peer.ts` is the scripted model: it
  answers Amazon Bedrock's `converse-stream` under Bedrock's host name behind a CONNECT proxy and writes every
  request to a file. New in it: the registry is refused, so that no fetch of setup can load a Node.js release
  on this host; a rule that carries an id (s001, e001) is a topic of its own; the daemon's sorting of statements
  is answered (`episode` for "in this change", `standing` for the rest); the block's ids and its tail are kept.
  `tty.ts` passes over a question that a run of a command does not ask, and a step can wait.
- `rig/harness-install.sh`: each harness release under a prefix of its own (Pi 1.8.0, 1.9.1, 1.12.0; later 1.10.0
  and 1.11.0 by hand; OpenCode 1.19.5 and 1.19.6).
- `rig/hour.ts`, `rig/lane.sh`: one person, one harness, the README's steps and one scripted hour of four
  sessions: `bun hour.ts <lane> <port> <cell>`; the cells are the keys of `CELLS`; `-w` behind a name takes the
  long session to thirty long turns, `-r<n>` is a repeat. With two refused turns in a row the session notice's
  advice is followed (`/compact` by the server's `summarize`, then "go on").
- `rig/mix.ts`, `rig/lane-mix.sh`: two harnesses of one person on one data root, in the order of their opening.
- `rig/up.ts`, `rig/lane-up.sh`: the install that the status names, followed to the letter (`-r2`: at a person's pace).
- `rig/edit.ts`, `rig/lane-edit.sh`: the agent's mark on a spent output, turns, a pause of 320 s, two turns
  (`-r2`: four turns of 40 KB before the pause; `-r3`: ten; `-r4`: ten, and six turns 30 s apart in the pause's place).
- `rig/sort.ts`, `rig/lane-sort.sh`: thirty standing rules, thirty newer remarks, and the block of a new session.
- `rig/restart.sh`: the daemon's own commands (status, restart, stop, start) behind one headless run, on a harness
  with and without a copy (`out/rs-*/`).
- `rig/sum.ts`, `rig/table.ts`: the fingerprint of each hour and the three tables.
- `rig/steps-*.json`, `rig/oc-*.json`: the keys typed at `eidnara setup` (Pi: a summarizer chosen, the fetch
  answered with Enter or with `y`; OpenCode 1.19.5: "Continue with setup anyway?" answered with `y` or Enter).
- `out/<cell>.json`: one record a cell; `out/<cell>/`: the whole screens of setup and of the doctor;
  `out/fingerprints.json`, `out/table-1.md` to `table-3.md`; `out/lane-*.log`.
- `peer-logs.tar.gz`: what the scripted model was sent, by lane and cell (a request over 64 KB stands there with
  its sizes, its probe and the head of each message). `logs-kept.tar.gz`: the daemon's and the plugins' logs of
  the cells.
- `requests/`: the seat's requests to the lead as filed, with the lead's answers as they arrived.

## What it is not

No benchmark and no test of the repository. The paths in the rig are those of the seat's scratch directory and
have to be changed to run it elsewhere. The rig starts daemons under data roots of its own and uses no login, no
provider and no key: the keys in `person-env.sh` and `lib.ts` are made-up words of no account. The model is a
script, so the records show what the product does with what a model answers, and not what a real model answers.
OpenCode runs through `opencode serve` and Pi through its RPC mode: no terminal of either was seen.
