# Seat h197's rig and runs: text that is not plain English prose, kind by surface

Outside seat `outside-explore-fields` h197 of campaign eid-1, 28 December 2026, 13:33 to 17:33 UTC. These files drove
the runs behind the requests `OUTSIDE-explore-*` of that seat. They are a measurement's tools and its logs: no ticket
lands them. Two commits on this branch change the product, each by itself: "Prototype: a correction written without
spaces replaces the rule it corrects" (`crates/daemon/src/memory_capture.rs`) and "Prototype: the agent's search matches
what was said, not capture's record beside it" (`packages/opencode-plugin/src/tools/eidnara-search/`).

The runs were made on an install of the default branch at `3bf3cb084`, built and packed by the README's Install steps,
with Pi 1.10.0, OpenCode 1.19.6, Node.js 24.24.0 and Bun 1.3.14 on x86_64 Linux (96 cores), and on a second install of
the prototype's commit. Every text is made up, and the model is a script.

## What stands where

- `rig/proxy.ts` (Bun): the seat's own proxy and scripted model, after seat h185's. A CONNECT proxy on
  `127.0.0.1:18197`; Bedrock's public host is answered locally over TLS with a certificate made by `openssl`, by the
  repository's `BedrockPeer` under the seat's script; every other host gets 403. The scripted extractor quotes each
  rule of `script.json` that a user's message holds, byte for byte, and names under `replaces` (and `also_replaces`)
  the existing memory that holds a correction's old value. A typed line `H197SEARCH <query>` makes the scripted model
  call `eidnara_search`, and `H197MEMORY <json>` makes it call `eidnara_memory`. `runs/connects.jsonl` is its log of
  every CONNECT: 433 answered locally and 148 refused at the end of the runs (`models.opencode.ai`, `pi.dev`,
  `registry.npmjs.org`, and the seat's own probe of `example.com`).
- `rig/env.sh`, `env2.sh`, `env3.sh`: one made-up user each (`env -i` with a `HOME`, data root, configuration and
  `PI_CODING_AGENT_DIR` of its own, the repository's fixture key for Bedrock, the proxy variables, a tmux server on
  its own socket). `env.sh` is the tip's install, `env2.sh` the prototype's install on a data root of its own,
  `env3.sh` the first prototype's install on the tip's data root (the standing store), `env4.sh` the install that holds
  the second prototype's plugin as well.
- `rig/drv.sh`: the driver. `turn <pane> <label> <file>` pastes a file's text into a harness's terminal as one
  message (bracketed paste) and waits for the request that carries it.
- `rig/kinds.ts`: the kinds of a rule, written with escapes where the bytes matter, and the queries asked of each;
  `kinds/` is what it wrote (`kinds.json`, a text file a rule and a correction, `finds.json`, `script-full.json`).
- `rig/run-typed.sh` (each rule typed in Pi or OpenCode), `run-read.sh` (a new session, the list, the agent's search
  for every query), `run-more.sh` (two added kinds, six more queries, four corrections), `run-tool.sh` (each rule
  through `eidnara_memory`), `run-cmp.sh` (three rules and their corrections, tip against prototype), `run-book.sh` (ten
  searches of the agent, before and after the second prototype).
- `rig/bounds.ts` (requests at the contract's byte bounds), `rig/notice.ts` (the notice's first words, called by itself),
  `rig/timing-test.rs` (the timing of capture's offer; pasted into the daemon's test module in a scratch clone, never
  committed there).
- `rig/nfc-cost.rs` (what comparing under NFC would cost the lowering of a row; `runs/nfc-cost-runs.txt`).
- `rig/gw.ts`: one bound `eidnara-host gateway` under version 1 or 2, a list of Finds and Reads, the answers;
  `analyze.ts` and `analyze-search.ts` name the kind behind each result.
- `runs/`: `find-<project>-v<1|2>.{jsonl,tsv}` (Find and Read through the gateway), `search-*.tsv` (the agent's
  search), `tool-results.jsonl` (every tool result whole), `blocks.md` (the `<project-memory>` block of nine
  requests), `capture-jobs.txt`, `seed-gw.log`, `notice-first-words.tsv`, `proto-tests2.log` (the prototype's two
  tests with and without the change), `proto-checks.log`, `timing.log` (the offer over 1,000 memories, tip and prototype,
  three runs each), `search-book-before.tsv` and `search-book-after.tsv`, `contract-byte-bounds.tsv`,
  `check-repo-summary.txt`, `model-requests-digest.jsonl` (each model request's
  caller, time and first 400 characters).
- `shots/`: `turns.log` (what was typed when, with the request's `seq`), the list's pages and the status dialog as
  tmux captured them.

Projects: `tpi` (typed in Pi), `toc` (typed in OpenCode), `gw` (written by `gateway --seed`), `mpi` and `moc`
(written by the agent's tool in Pi and OpenCode), `cmptip`, `cmptipB` and `cmpproto` (the comparison).

## Limits

One run a cell, one host. The model is a script: what a live extractor would quote of each kind is not measured. The
agent's search answered every call through the plugin's scan ("the fused search route is unavailable (no_manifest)"),
so the fused route was not measured. Pi's editor turns a pasted tab into four spaces before the product sees it. In
the analyzers' output a row that a correction replaced keeps its first id, so a corrected rule shows under its kind's
name; the fenced block written whole through the seeding mode and the tool shows as `?(…)` and counts as found. The
paths in these files are the seat's scratch paths.
