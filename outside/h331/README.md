# Outside seat h331 (use, usability), campaign eid-1: the rig and the records of "four switches, sixteen settings"

This directory stands on the seat's own branch and is no part of any tree that lands. It holds what the seat's
requests (`OUTSIDE-use-*.md`, copied under `requests/`) cite, so that a reader can check a cell or run it again.
The branch also holds one prototype commit (`9a8c9f70c`) in `packages/opencode-plugin/src` and
`packages/pi-plugin/src`; nothing else here changes the product, and the branch opens no pull request.

The bet (the lead's, of 10:04 UTC on 30 December 2026): a person who reads the documents and sets automatic capture,
context selection, summaries and history edits each on or off in her own file, in all sixteen combinations, in Pi
and in OpenCode; for each what the status says is on, what ran, what was stored, what the next session was given,
and what the retrieval tool and the explicit memory tool still did. Walked on a build of `origin/main` at
`e35d9790bf180de42d7945097c2d78759d98acc8`, installed by the README's Install block, with Pi 1.12.0, OpenCode
1.19.6, Node.js 24.24.0 and Bun 1.3.14 on an x86_64 host, behind a scripted model.

## What is here

- `rig/`: the rig of seats h229, h252 and h279 (`lib.ts`, `peer.ts`, `tty.ts`, `person-env.sh`, `steps-6.json`,
  `oc-3.json`; branch `eid-outside/eid-1/outside-h279-system`) with this seat's changes. `peer.ts` is the scripted
  model: it answers Amazon Bedrock's `converse-stream` under Bedrock's host name behind a CONNECT proxy and writes
  every request to a file. New in it: `REDUCE <word>` has the scripted agent mark as spent the tool output that
  holds the word, by the tag that stands on it; a `CALL bash` answer carries a sentence beside the tool call; and
  OpenCode 1.19.6's own compaction request is told apart.
- `rig/hour16.ts`: one scripted hour in one cell: `bun hour16.ts <lane> <port> <pi|opencode> <combo> [cell]`,
  combo = capture, select, summarize, edit as 0 or 1 (`memory.auto_capture`; `memory.auto_inject.enabled` and
  `memory.auto_search.enabled`; `history_summarizer.disable`; `compaction.enabled`). For OpenCode it runs the
  README's second `eidnara setup --harness opencode` where summarize or edit is 0. It stops the daemon, reads the
  stores and removes the data root. `rig/lane16.sh`, `rig/matrix.sh`: a lane with a scripted model of its own; the
  32 cells of a run.
- `rig/flip16.ts`, `rig/flips.sh`, `rig/flip-lane.sh`: one switch turned in the user file while a session is open
  (`H331_TO=<combo>`), then the harness started anew, then `eidnara daemon restart`.
- `rig/probe16.ts`, `rig/probe-lane.sh`: a long session with a mark (`H331_PROBE=mark`), or with the file changed
  while it is open (`H331_PROBE=flipfold`, `H331_TO`, `H331_LAST`). `rig/capon16.ts`, `rig/capon-lane.sh`: capture
  turned on while a session is open, a new session, and the first session opened again.
- `rig/sum.ts`, `rig/table1.ts`, `rig/table.ts`, `rig/flipsum.ts`, `rig/aa2.ts`: the fingerprint of each cell, the
  tables, the turned switches by phase, and the two runs of one build against each other.
- `rig/build.sh`, `rig/harness-install.sh`: the README's Install block as it was run. `rig/oc-choose.json`: the
  keys for "Choose a summarizer model" at OpenCode's setup. With `H331_VARIANT=2` the rig takes a second install
  and home (`i2`, `h2`), which held the prototype's build of the two plugins.
- `out/fingerprints-r1.json`, `-r2.json`, `out/table1-r1.md`, `-r2.md`, `out/flips-r1.json`, `-r2.json`: what the
  tables were written from. `out/doctor/`: `eidnara doctor` whole, for each cell of the first run.
  `out/records.tar.gz`: the 154 records `<cell>.json` (64 hours `<pi|oc>-<combo>-r<1|2>`; 32 turns
  `<pi|oc>-f<from>-t<to>-r<1|2>`; 22 probes `*-pmark-*`, `*-pflipfold-*`, `*-pwindow-*`, `*-pcapon-*`; 4 turns on the
  prototype's build `<pi|oc>-f1101-t1111-q<1|2>` and its 32 static cells `<pi|oc>-<combo>-r3`, with
  `out/fingerprints-r3.json`).
- `peer-logs-cited.tar.gz`: every request that the scripted model was sent in the cells that the findings cite; a
  request over 64 KB stands there with its sizes, its probe and the head of each message.
- `requests/`: the seat's requests to the lead as filed.

## What it is not

No benchmark and no test of the repository. The paths in the rig are those of the seat's scratch directory and
have to be changed to run it elsewhere. The rig starts daemons under data roots of its own and uses no login, no
provider and no key: the keys in `person-env.sh` and `lib.ts` are made-up words of no account. The model is a
script, so the records show what the product does with what a model answers, and not what a real model answers.
