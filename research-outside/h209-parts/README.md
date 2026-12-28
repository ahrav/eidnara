# Seat h209 (outside, explore, fields): a message part that is not text, followed through the product as fields

Campaign eid-1, 28 December 2026, 18:31 to 22:31 UTC, default branch at `61e637ee4`, host x86_64 (96 cores).
This directory holds the programs and the evidence of the seat. The findings are requests to the campaign's lead
(`OUTSIDE-explore-*`). One commit of this branch changes the product: "Prototype (seat h209): a tool arc over the
per-run cap that opens the head is taken whole" (`crates/daemon/src/boundary.rs`). Nothing here is a ticket's change,
and the branch opens no pull request.

## The programs (`rig/`)

- `gen.ts` (Bun): the made-up content, the same bytes at each run: PNG pictures of seeded noise (a PNG encoder of
  forty lines), a PDF written by hand, 5 MB of invented log lines, a JSON object with 5 MB of base64 in a member, a
  diff of 10,000 lines, files in ISO-8859-1 and UTF-16, a file with NUL bytes, a text file.
  `bun rig/gen.ts <content-dir>`
- `meter.mjs` (Node 24), after seat h191's: the scripted model. Plain doors in Bedrock's Converse shape for the
  harness's own calls and for the daemon's model children; one JSON line a request with its purpose and what it
  holds by kind of block (text, picture, document, tool result; bytes and base64 characters); answers with a tool
  call where the driver's control file names one; keeps whole the requests the driver marks.
- `cell.ts` (Bun), after seat h191's `run.ts` and seat h201's `cell.ts`, on the repository's own e2e scaffolding:
  one session through Pi 1.10.0 (RPC) or `opencode serve` 1.19.6 on a `direct_host_fixture` daemon with the pinned
  harness closures. Turn 4 lays one kind of part. Arms: `none` (the harness alone), `on` (the product, capture on),
  `src` (also `source_capture.enabled`).
  `bun rig/cell.ts --harness pi|opencode --arm none|on|src --kind <kind> --out <dir> --port <base> --content <dir>
  [--turns 45 --window 200000 --threshold 65 --stated bytes --ballast 40000] [--fixture <binary>] [--text-kb <n>]
  [--read-file <name>]`, from the repository's root, with `/opt/node/line-24/bin` first on `PATH`, after
  `cargo build --release -p daemon --example direct_host_fixture --features direct-host-fixture --locked`,
  `bun run build` and `bun run --cwd packages/shm-native build:native`.
- `pi-ext/index.ts`, `oc-tool/h209.ts`: tools that hand a made-up file back whole, as a server's tool does, and (Pi)
  one custom message.
- `run-cell.sh`, `run-long.sh`: one cell under `env -i` with a temporary directory of its own; `cells.txt`,
  `long-cells.txt`, `kb-cells.txt`, `png-cells.txt`, `proto-cells.txt`, `nul-cells.txt`, `shot3-cells.txt`, `enforce-cells.txt`, `two-cells.txt`: the lists
  the batches ran (`xargs -P 12 -L 1`).
- `collect.ts`, `table.ts`: one record a cell (`cells.json`) and the three tables of the result.
- `probe-picture-block.rs.txt`: a test pasted into `crates/daemon/src/codec/pi.rs`, run and taken out again: the bytes and
  tokens of a Pi tool result's block that holds a picture, by the daemon's own decode (`tests/probe-picture-block.txt`).
- `tokcount/`: the product's own `tokenizer::estimate_tokens` over a file's bytes and over its base64.

## The evidence (`runs/`)

One directory a batch, one a cell (`<harness>-<kind>-<arm>`): `meter.jsonl.gz` (every model request), `turns.json`,
`driver.log`, `plugin.log.gz`, `ui.jsonl` (what the person is shown), `session-status.json.gz`, `capture-status.json`,
`source-capture.json`, `store-files.json`, and of each fold request the messages it was shown (`folds/*.new_messages.txt.gz`). `cells.json` and
`tables.md` are what `collect.ts` and `table.ts` made of `main`.

- `main`: 18 kinds by 2 harnesses by 3 arms, 20 turns, window 30,000, one fold at turn 15 (the result tables).
- `long`, `long-tip2`: 45 turns at a window of 200,000 tokens and threshold 65 with the tokens stated from the
  request's bytes, at the tip (two runs of the Pi cells). `long-proto`: the same on the prototype's build.
- `kb<n>`, `kb<n>-proto`: a tool's plain text of n KB in Pi. `png<side>`: a picture of side by side pixels that
  `read` returned. `png115-proto`: the picture of 42 KB on the prototype's build. `shot3`: three pictures of 424 KB in one user message. `long-nul`: results with NUL bytes, not in
  UTF-8 and empty at the large window.
- `enforce-tip`, `enforce-proto`: the long cells with the scripted model refusing a request over 200,000 stated
  tokens (`--enforce 200000`), at the tip (with the harness alone beside) and on the prototype's build.
- `later-tip`, `later-proto`: the refusing model again in a session that goes on calling tools (a `read` of the small
  text file at every fourth turn from 8 on, `--later-tools on`).
- `compaction-tip`, `compaction-proto`: the same with Pi's own compaction on, as Pi's default settings have it
  (`--pi-compaction on`; the driver then waits until Pi neither streams nor compacts), `compaction2-cells.txt`.
- `two-tip`, `two-proto`: two tool calls in one answer of the model (a picture of 52 KB from `read` and a tool's
  text of 300 KB in Pi), with the refusing model, at the tip and on the prototype's build.
- `b64`: a tool's base64 of 41 KB in lines of 76 characters, with source capture on and for the harness alone.
- `time1`, `time2`, `time3`: eight cells of `main` again, one at a time on the idle host, for the spread of a pass's
  time (`run-time.sh`).
- `tests/`: the prototype's test at the tip's rule (fails) and on the branch, the daemon's `cargo nextest run
  --profile ci -p daemon --locked` (7,028 passed), `cargo test -p daemon --lib` under 96 threads (12 timing failures,
  each passing alone), clippy and formatting.

The whole run directories (kept requests, copies of the data roots) stand under `~/research/outside/h209/` on the
seat's host.

## What a pass leaves unestablished

One run a cell (the seven long Pi cells twice at the tip, equal in fold counts and within 160 bytes in request
sizes). The model is a script: what a live summarizer or extractor says of a part is not measured. Pi's own
compaction was off in every batch but `compaction-*` (the e2e settings turn it off). The
search was the plugin's scan over memories; the fused route was not run.
