# Outside seat h279 (explore, system), campaign eid-1: the rig and the records of "alone, and in company"

This directory stands on the seat's own branch and is no part of any tree that lands. It holds what the seat's
requests (`OUTSIDE-explore-*.md`, copied under `requests/`) cite, so that a reader can check a cell or run the
matrix again. The branch also holds a prototype in two commits (`e086e1d4d`, `62c71fdd3`) in `crates/daemon/src`;
nothing else here changes the product. It opens no pull request.

The bet (the lead's, of 17:22 UTC on 29 December 2026): one scripted working day under every combination of the
four capabilities (automatic capture, context selection, summarization, history edits), sixteen in Pi and sixteen
in OpenCode, and under the gateway's tool mode; a table of what each capability does differently when another is
off, the traces an off capability left, the tool mode against the plugins' own roads, and a prototype for the worst
interaction. Walked on a build of `origin/main` at `d8ffb485e54594e45ad1d2091585804a31888f70`, installed by the
README's Install block, with Pi 1.12.0, OpenCode 1.19.6, Node.js 24.24.0 and Bun 1.3.14 on an x86_64 host, behind a
scripted model.

## What is here

- `rig/`: seat h229's and h252's rig (`lib.ts`, `peer.ts`, `tty.ts`, `person-env.sh`, `steps-6.json`, `oc-3.json`;
  branch `eid-outside/eid-1/outside-h252-usability`) with this seat's changes. `peer.ts` is the scripted model: it
  answers Amazon Bedrock's `converse-stream` under Bedrock's host name behind a CONNECT proxy, writes every request
  to a file, and probes each request whole for the `<project-memory>` block, the summaries' mark, the search hint
  and the day's marked words. With the file `obeys` in its directory its summarizer keeps to the History
  Summarizer's prompt: it quotes no message, leaves a standing rule out, and writes a `Constraint (key): …` line
  only where the request holds `<standing_rules>keep</standing_rules>` (`patch-obeys*.ts` are those changes).
- `rig/day16.ts`: one day in one cell (a data root, a configuration home and a repository of its own):
  `bun day16.ts <lane> <port> <pi|opencode> <combo> [cell]`, combo = capture, select, summarize, edit as 0 or 1
  (`memory.auto_capture`, `memory.auto_inject.enabled`, `history_summarizer.disable`, `compaction.enabled`).
  `H279_TOOLS=1` adds the ten questions by the plugin's search and by the tool mode; `H279_VARIANT=2` runs the
  second install (the prototype's build). It stops the daemon, reads the stores, keeps the `context` directory
  and removes the data root.
- `rig/lane16.sh`, `rig/matrix.sh`, `rig/matrixp.sh`: a lane with a scripted model of its own; the 32 cells of a
  run; the four combinations that fold, with flags for the scripted model.
- `rig/sum16.ts`, `rig/pairs.ts`, `rig/alone.ts`, `rig/aa.ts`: the fingerprint of each cell, the table of the
  twelve pairs, each capability alone against all off, and the two runs of one build against each other.
- `rig/build.sh`, `rig/harness-install.sh`: the README's Install block as it was run.
- `out/fingerprints-r1.json`, `out/fingerprints-r2.json`, `out/pairs.txt`, `out/cells-table.md`: what the tables
  were written from. `out/records-out.tar.gz`: the 134 records `out/<cell>.json`, with the two fingerprints beside them. `<pi|oc>-<combo>-r1`, `-r2` are
  the matrix; `-p1`, `-p2` the folding cells with a summarizer that quotes nothing; `-o1`, `-o2` the same with the
  obeying summarizer on the tip; `-q1`, `-q2` on the build of the first prototype commit and `-q3`, `-q4` on the
  build of the second; `pi-1111-t`, `oc-1111-t` the tool mode; `pilot*` the first trials.
- `peer-logs-cited.tar.gz`: every request that the scripted model was sent in the cells that the findings cite; a
  request over 64 KB stands there with its sizes, its probe, the first 3,000 characters of its system prompt and
  the head of each message. The logs of all lanes, the kept `context` directories and the sessions' records stand
  under `~/research/outside/h279/` on the seat's host.
- `requests/`: the seat's requests to the lead as filed.

## What it is not

No benchmark and no test of the repository. The paths in the rig are those of the seat's scratch directory and
have to be changed to run it elsewhere. The rig starts daemons under data roots of its own and uses no login, no
provider and no key: the keys in `person-env.sh` and `lib.ts` are made-up words of no account. The model is a
script, so the records show what the product does with what a model answers, and not what a real model answers.
