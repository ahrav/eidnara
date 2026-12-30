# Outside seat h301 (explore, system), campaign eid-1: the rig and the records of "the small window"

This directory stands on the seat's own branch and is no part of any tree that lands. It holds what the seat's
requests (`OUTSIDE-explore-*.md`, copied under `requests/`) cite, so that a reader can check a cell or run the matrix
again. Nothing here changes the product, and the branch opens no pull request.

The bet (the lead's, of 23:43 UTC on 29 December 2026): one scripted day of a hundred turns with tool output, in Pi
and OpenCode, on models that declare 8,000 to 200,000 tokens, with each of the four capabilities on alone and all
together; for every request the tokens that are the person's and the tokens that Eidnara added, by kind; what is cut
first, whether the person is told, whether the session goes on; and one rule (one share of the window for everything
that Eidnara adds) measured with and without. Walked on a build of `origin/main` at
`a611e993f0d347baeceb130422e80298c72ca9e1` with Pi 1.10.0, OpenCode 1.19.6, Node.js 24.24.0 and Bun 1.3.14 on an
x86_64 host, behind a scripted model.

## What is here

- `rig/cell.ts`: one cell (one harness, one arm, one window, one day) in one process: the scripted model with its
  meter, the repository's fixture daemon and the harness, started by the repository's own runners. The base is seat
  h201's `research-outside/h201-window/cell.ts` (branch `eid-outside/eid-1/outside-h201-fields`).
  `bun outside/h301/rig/cell.ts --harness pi|opencode --arm bare|none|T|W|C|H|all --window <tokens> --turns 100 --out <dir>`
  with `/opt/node/line-24/bin` first on `PATH`, after `bun install --frozen-lockfile`,
  `bun run --cwd packages/shm-native build:native`, `build:js`,
  `cargo +1.98 build --release -p daemon --example direct_host_fixture --features direct-host-fixture --locked` and
  `bun run build`. `--config-file <json>` lays keys of the product's configuration over the arm's;
  `--plan-skip <tool>` keeps the scripted model from calling a listed tool.
- `rig/meter.ts`: the count of one request by whose text each part is (the harness's, Eidnara's by kind, the
  person's). Tokens: ai-tokenizer 1.0.6, encoding `claude`.
- `rig/run-cells.sh`, `rig/matrix.list`: the cells of a list, some at a time; the matrix of 84 cells.
- `rig/table.ts`: the tables of the requests `OUTSIDE-explore-table-2` to `-4` from a run directory
  (`bun outside/h301/rig/table.ts outside/h301/runs/r1`), with `--json` the records and with `--compare` two runs.
- `rig/rule.ts`, `rig/cfg/`, `rig/compare-rule.ts`, `rig/rule-digest.ts`, `rig/with-rule.ts`: the one rule set from
  outside by the product's own keys, the configuration files it wrote, the table of the tip beside the rule for each
  run, the digest of both summarizers, and the whole table under the rule beside the tip's.
- `rig/short-summary.ts`, `rig/summarizer-digest.ts`: a summarizer that shortens, for the fixture daemon's
  `EIDNARA_FIXTURE_SUMMARIZER_COMMAND` (`--summarizer <path>`), and the table of the two summarizers.
- `rig/blockless.ts`, `rig/block-cost.ts`, `rig/answering.ts`, `rig/day-spread.ts`: the answered turns without the
  memory block, what a line of the block costs, the requests on which the model answered in a cell run to its
  hundredth turn, and the spread of the day's means between two runs.
- `rig/pack.sh`: how `runs/` was packed.
- `runs/<run>/<cell>/`: `requests.jsonl.gz` (one line a model request: turn, status, `max_tokens`, and the tokens of
  every part), `turns.jsonl` (answered, refused, cut), `ui.jsonl.gz` (what the person was shown), `summary.json`,
  `driver.log`, `plugin-counts.json` (summaries begun, from the plugin's log), and for the cells that a finding quotes
  the plugin's log and one whole request. Unpacked: `r1`, `r2` (the matrix twice on the tip), `edge` (the seven arms
  at 12,000, 20,000 and 24,000 tokens), `edge-long`, `edge-long-b` (OpenCode with the four on at 20,000 and 24,000,
  to the hundredth turn), `noreduce` (five cells in which the model never calls `eidnara_reduce`).
- `runs/<run>.tar.gz`, each to be unpacked beside the others (`tar -xzf outside/h301/runs/<run>.tar.gz -C
  outside/h301/runs`); a second run of the same bounds ends in `-b`: `light-f` (request 1 on the light prompt
  surface), `rule20`, `rule10`, `room`, `rule20room` (the arm `all` under one share of 20 and of 10 percent, under
  the fold's line over the room, and under both), `short` and `short-rule20`, `short-rule10`, `short-room`,
  `short-rule20room` (the same with the shortening summarizer), `r300-tip`, `r300-rule20`, `r300-rule20room` (a
  memory of 300 rules), `edge-rule20`, `edge-room`, `edge-rule20room` (the rule at 20,000 and 24,000), `ruleall20`
  (every arm under the share of 20 percent).
- `out/`: the tables and records as printed from `runs/` by the programs above.
- `requests/`: the seat's requests to the lead as filed.

## What it is not

No benchmark and no test of the repository. The rig starts daemons under data roots of its own in the seat's scratch
directory and uses no login, no provider and no key: the key in the runners is a made-up word. The model is a script,
so the records show what the product and the harnesses do with what a model answers, and not what a real model
answers. The unpacked runs with every log stood under `~/research/outside/h301/` on the seat's host.

Later runs, unpacked: `edge-long-short`, `edge-long-short-b` (OpenCode with the four on at 20,000 tokens to the
hundredth turn, with the shortening summarizer; the second holds one whole request whose last answer was given
without a typed word of the person's).
Second runs added later, each packed: `edge-b`, `r300-tip-b`, `r300-rule20-b`, `r300-rule20room-b`, `ruleall20-b`.
`rig/compaction-effect.ts` counts the harness's own summary requests behind which the next request was no smaller.
`runs/sweep.tar.gz` holds the share swept from 30 to 10 percent, alone and with the fold's line over the room, at
16,000 to 32,000 tokens (`sweep-tip`, `sweep-s30` to `sweep-s10`, and the same with `-room`), and
`runs/sweep-b.tar.gz` the second run of each. The lists of its cells are what
`H301_WINDOWS=16000,20000,24000,32000 bun outside/h301/rig/rule.ts <0.3 to 0.1> <cfg dir> share|room 1392 "--give-up 100"`
prints, and its tip is the arm `all` at those windows with `--give-up 100`. `rig/sweep-pivot.ts` and
`rig/sweep-digest.ts` print it: `out/sweep-pivot.md` is `bun outside/h301/rig/sweep-pivot.ts outside/h301/runs -b`
with both unpacked, `out/sweep-digest.md` the first run alone. `runs/final-check.tar.gz` holds four cells of the tip
run once more with the rig as it stands at the branch's head, which agree with `r1`.
