# Outside seat h252 (use, usability), campaign eid-1: the rig and the records of "one capability at a time"

This directory stands on the seat's own branch and is no part of any tree that lands. It holds what the seat's
requests (`OUTSIDE-use-*.md`, copied under `requests/`) cite, so that a reader can check a cell or run the walk again.
It changes no code of the product, opens no pull request and is no test of the repository.

The bet (the lead's, of 08:04 UTC on 29 December 2026): be one person with Pi and one with OpenCode who wants exactly
one of five things, sets by the README alone what the README names for it, and works a scripted day of twenty turns;
write a table of wish by capability, and count what happened though it was turned off, what did not happen though it
was left on, what the person had to guess, and which surface said "on" of a thing that was off. Walked on a build of
`origin/main` at `dceebcec97de25a949d39855d0e9d3b3b5ceecbc`, installed by the README's Install block alone, with Pi
1.12.0, OpenCode 1.19.6, Node.js 24.24.0 and Bun 1.3.14 on an x86_64 host, behind a scripted model.

## What is here

- `rig/`: seat h229's rig (`lib.ts`, `peer.ts`, `tty.ts`, `person-env.sh`; branch
  `eid-outside/eid-1/outside-h229-usability`) with this seat's changes. `peer.ts` is the scripted model: it answers
  Amazon Bedrock's `converse-stream` under Bedrock's host name behind a CONNECT proxy and writes every request to a
  file. A typed line `CALL <tool> <json>` gets that tool call (a word between `@` signs is written backwards, so
  that a tool's content was never typed); `FILL <n> <word>` gets n KB of prose; a question gets one
  `eidnara_search`; the extraction request gets each whole typed sentence that holds "always" or "never", with a
  stored rule of the same topic named under `replaces`; the summarizer's request gets one short segment for five
  messages, from the first 60 characters of each, or a sentence that quotes nothing where the file `plainsummary`
  stands, with a `Constraint (key)` line where `constraintsummary` stands as well. `patch-*.ts` are the changes in
  order.
- `rig/day.ts`, `rig/lane.sh`, `rig/lane2.sh`: the day of twenty turns in one cell (a data root, a configuration
  home and a repository of its own): `bun day.ts <lane> <port> <pi|opencode> <ship|w1|w2|w3|w4|w5> [cell]`.
- `rig/steps.ts`, `rig/run.sh`, `rig/chain.sh`, `rig/gen*.ts`, `specs/`: a run of typed steps on a cell, from a
  spec (sessions new or resumed, typed lines, commands, a changed user file or project file, a late extractor).
- `rig/sum*.ts`, `rig/compare.ts`, `rig/probe*.ts`: the reading of the records and of the proxy's logs.
- `out/<cell>.json`: the records. `pi-` and `oc-` are the harnesses. `ship` is as shipped behind setup with a
  summarizer model; `w1` to `w5` the five wishes (`w1` and `w3` with the harness's own tool switch); `-r2` the same
  run once more on a fresh root; `-b` the key taken out again and the notes; `x0`, `x1`, `x2`, `x4` a shipped day
  and then a second day (`-day2`) under no change, the strict read-only settings, capture off, memory off; `x2-c`
  the mark and the tool's write on the third day; `x4-c` the search hint; `q2`, `q4`, `q5`, `q6` messages that wait
  at the switch, and their drop; `m2`, `m4` the switch set in an open session with a reading under way; `p2`, `p4`
  the switch in the project's file; `t0`, `t2`, `t4` a rule behind a fold whose summary quotes nothing; `u2` the
  same with a `Constraint` line.
- `peer-logs-cited.tar.gz`: every request that the scripted model was sent in the lanes that the findings cite
  (`peer-d` is `oc-w1`, `peer-i` `pi-w4`, `peer-j` `oc-w4`, `peer-s` `pi-x4`, `peer-t` `oc-x4`), by session; a request
  over 64 KB stands there with its sizes, the first 3,000 characters of its system prompt and the head of each
  message. The logs of all lanes (13.7 MB packed) stand under `~/research/outside/h252/` on the seat's host.
- `session-records.tar.gz`: what each harness printed, by cell and session.
- `requests/`: the seat's requests to the lead as filed.

## What it is not

No benchmark and no change to the product. The paths in the rig are those of the seat's scratch directory and have
to be changed to run it elsewhere. The rig starts daemons under data roots of its own and uses no login, no provider
and no key. The model is a script, so the records show what the product does with what a model answers, and not what
a real model answers.
