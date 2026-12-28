# Seat h201 (outside, explore, fields): memory against the model's context window

Campaign eid-1, 28 December 2026, default branch at `81d45e9d3`, host x86_64. This directory holds the programs and
the evidence of the seat. The findings are requests to the campaign's lead (`OUTSIDE-explore-*`); the two changes of
product code on this branch are the prototype that `OUTSIDE-explore-prototype` describes. Nothing here is a ticket's
change, and the branch opens no pull request.

## The programs

- `cell.ts` (Bun): one cell. One process holds the scripted model with its meter, the fixture daemon
  (`direct_host_fixture`, release build), and one harness (Pi 1.10.0 over RPC, or `opencode serve` 1.19.6) with the
  built plugin. The scripted model answers in the Anthropic Messages shape, counts every request by part (system
  text, each tool, the messages, each tagged block), refuses a request over the window with
  `prompt is too long: N tokens > W maximum`, cuts its answer at the request's `max_tokens`, and states its count as
  usage. Tokens: ai-tokenizer 1.0.6, encoding `claude`.
  `bun research-outside/h201-window/cell.ts --harness pi|opencode --arm none|off|on --window <tokens> --rules <n> --turns <n> --out <dir> [--model-switch <turn>:<window>] [--fixture <binary>]`
  with `/opt/node/line-24/bin` first on `PATH`, after `cargo build --release -p daemon --example direct_host_fixture
  --features direct-host-fixture --locked` and `bun run build`.
- `run-cells.sh`: the cells of a list, some at a time.
- `table.ts`: the two tables of the result from one or more run directories.
- `compare.ts`: one line a cell, the tip beside the prototype.

## The evidence (`runs/`)

One directory a cell, named `<harness>-<arm>-w<window>-r<rules>`: `requests.jsonl.gz` (one line a model request:
turn, bytes and tokens of the system text, the tools, the messages, the `<project-memory>` block and the
`<session-history>` summary, `max_tokens`, the status), `turns.jsonl.gz` (answered, cut, refused), `ui.jsonl.gz`
(what the person is shown), `summary.json`, `driver.log`, `plugin-counts.json` (passes that began a summary and
passes declined, from the plugin's log), and for the cells a finding quotes the plugin's log itself. The files are
packed with gzip; the unpacked runs with every log stand under `~/research/outside/h201/` on the seat's host.

- `main`: Pi and OpenCode at 8,000, 32,000, 128,000, 200,000 and 1,000,000 tokens; the harness alone, the product
  with memory off, and with 0, 30, 300 and 3,000 rules; 300 turns. Tip.
- `edge`: the same arms (to 300 rules) at 12,000, 16,000, 19,000, 20,000 and 24,000. Tip.
- `e1`: a trial with both plugins' floors at 4,096 and no other change (not on this branch).
- `proto`: the prototype of this branch at 16,000 to 32,000, with controls at 12,000, 128,000 and 200,000.
- `switch`: a session of 300 turns whose model changes at turn 150 from 200,000 to 32,000 tokens, on the
  prototype's build.
- `try/pi-on-w8000-r30-uncut`: an early run in which the scripted model did not yet cut at `max_tokens`; it shows
  Pi's threshold compaction cancelled twice a turn.

`bun research-outside/h201-window/table.ts research-outside/h201-window/runs/main research-outside/h201-window/runs/edge`
prints the tables of the requests `OUTSIDE-explore-result-table-1` to `-3`, and
`bun research-outside/h201-window/compare.ts research-outside/h201-window/runs/main,research-outside/h201-window/runs/edge research-outside/h201-window/runs/proto`
the table of `OUTSIDE-explore-prototype`.

## What a pass leaves unestablished

One run a cell. A real model's tokenizer and its way at the window's edge, sessions with tool calls, notes and a
to-do list, and other sizes of turn were not run. The spread between two runs of one cell stands in the requests.

## Later runs

- `parts`: sessions in which the scripted model writes ten notes (`eidnara_note`) and a to-do list of ten items
  (`todowrite`) three times (`--notes 10 --todos 10`), for what a note and a list cost a later request.
- `cjk`: the cell at 32,000 tokens with 30 rules with a Japanese conversation (`--text-kind cjk`) and with
  Japanese rules (`--rule-kind cjk`), and Pi alone with the Japanese conversation.
- `rep`: twenty cells of the tip a second time, for the spread between two runs (the tip's plugin bundles and
  fixture, kept from the first build): nineteen came out equal in every count.
- `docs`: one `ARCHITECTURE.md` of a stated size in the work directory (`--doc-kb`, `--doc-kind cjk`), for the
  `<project-docs>` block against the window.
- `long`: three of the tip's dead cells of OpenCode again, with the driver told to go on for 60 turns without an
  answer (`--give-up 60`): every one of the 60 messages is refused.
- `hb-before`, `hb-after`: Pi at 12,000 and 14,000 tokens with `--pi-reserve 5120`, on the branch's build and with
  the trial of `trial-hand-back-unread-window.patch` (Pi's threshold compaction handed back where the model's
  window is unread). The trial made the cells worse and is no part of the branch's product code.
