# Outside seat h229 (use, usability), campaign eid-1: the rig and the records of the walk

This directory stands on the seat's own branch and is no part of any tree that lands. It holds what the seat's
requests (`OUTSIDE-use-*.md`, copied under `requests/`) cite, so that a reader can check a cell or run the walk again.
It changes no code of the product, opens no pull request and is no test of the repository.

The bet (the lead's, of 02:41 UTC on 29 December 2026): be one person who reads the README's table of supported
harnesses and tries every cell of it, harness by capability (tool access, memory writes, automatic capture, history
editing), as shipped and with the setting the documents name turned off and on. Walked on a build of `origin/main` at
`0ecf6da830e4d4e15b74f216117b9ae6e17d064e`, installed by the README's Install block alone, with Pi 1.12.0 (and
1.8.0 for one cell), OpenCode 1.19.6, Node.js 24.24.0 and Bun 1.3.14 on an x86_64 host, behind a scripted model.

## What is here

- `rig/peer.ts`: the scripted model, after seat h225's. It answers Amazon Bedrock's `converse-stream` under Bedrock's
  host name behind a CONNECT proxy, with no provider and keys of no account, and writes every request to a file. A
  typed line `CALL <tool> <json>` gets that tool call; `FILL <n> <word>` gets n KB of prose; a question gets one
  `eidnara_search`; an extraction request gets each whole sentence that says where "we deploy from", with a stored
  rule of another value named under `replaces`; the summarizer's request gets one short segment for every five
  messages, or prose where the file `badsummary` stands; a request over 800,000 bytes is refused as Bedrock refuses
  it. `rig/edit-peer*.ts` are the changes made to the copy of h225's peer, in order.
- `rig/lib.ts`: one person's environment, a Pi session over `pi --mode rpc`, an OpenCode session over
  `opencode serve`, the product's commands (h225's, with a configuration home a cell).
- `rig/cell.ts`, `rig/lane2.sh`: one cell: a harness with one user file on a data root, a configuration home and a
  repository of its own. Phases: A (session 1: store, search, a sentence in passing, corrections), B (session 2: what
  the next session is given), C (a long session until a summary stands in a request), N (a rule as a list item or
  behind a colon). `rig/edit-cell*.ts`, `rig/edit-5.ts`, `rig/edit-6.ts`, `rig/edit-lib*.ts`: its changes in order.
- `rig/tools.ts`, `rig/stale-tools.ts`: the gateway's tool mode under a plain client of the Model Context Protocol,
  and the seeding mode. `rig/mcp-oc.ts`: the tool mode as an MCP server of OpenCode with no Eidnara plugin.
- `rig/stale.ts`, `rig/stale-oc.ts`: a rule marked stale by the person, then searched for by the agent.
- `rig/tty.ts` (h225's) and `rig/steps-*.json`, `rig/oc-*.json`: the pseudo terminal at which `eidnara setup` was
  answered, and the keys typed.
- `rig/sum.ts`, `rig/verdict.ts`: the reading of the records. `rig/person-env.sh`, `rig/stop.sh`: the person's
  shell, and the stop of a cell's daemon.
- `out/<cell>.json`: the records. `pi-` and `oc-` are the harnesses; `ship` is as shipped behind setup with a
  summarizer model, `nosum` Enter alone at setup's summarizer question, `memoff` `memory.enabled: false`, `capoff`
  `memory.auto_capture: false`, `injoff` `memory.auto_inject.enabled: false`, `compoff` `compaction.enabled: false`,
  `sumdis` `history_summarizer.disable: true`, `alloff` `"enabled": false`, `asoff` `memory.auto_search.enabled:
  false`, `projmem` and `projcap` the project's own file, `badsum` a summarizer that answers prose, `hint` the long
  session as shipped, `neglist` and `negcolon` the two forms the README keeps for search alone, `old18` Pi 1.8.0,
  `stale` the mark; `-on` is the key taken out again on the same data root; `-run1` the first run of the shipped
  cells, in which one line of the rig failed. `tools-pi-ship`, `tools-tool-alone`, `tools-stale`, `oc-toolonly`: the
  tool-only harness. `out/sum-*.txt`: each record in short. `out/setup-*.txt`, `out/doctor-oc-compoff.txt`: what
  setup and the doctor printed.
- `peer-logs.tar.gz`: every request that the scripted model was sent, by cell and session (a request over 64 KB with
  its sizes and the head of each message). `sessions/session-records.tar.gz`: what each harness printed.
- `requests/`: the seat's requests to the lead as filed.

## What it is not

No benchmark and no change to the product. The paths in the rig are those of the seat's scratch directory and have
to be changed to run it elsewhere. The rig starts daemons under data roots of its own and uses no login, no provider
and no key. One run a cell; the model is a script, so the records show what the product does with what a model
answers, and not what a real model answers.
