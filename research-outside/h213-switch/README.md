# Seat h213 (outside, explore, fields): the model changes under an open session

Campaign eid-1, 28 December 2026, default branch at `1d78b4813`, host x86_64. This directory holds the programs and
the evidence of the seat. The findings are requests to the campaign's lead (`OUTSIDE-explore-*`); the first change of
product code on this branch (`fa06ebbea`, six files under `packages/`) is the prototype that
`OUTSIDE-explore-prototype` describes, and the second (`41afa3337`, see "Later runs") the one of
`OUTSIDE-explore-prototype-refusal-limit`. Nothing here is a ticket's change, and the branch opens no pull request.

## The programs

- `cell.ts` (Bun): one cell. One process holds the scripted models with their meter, the fixture daemon
  (`direct_host_fixture`, release build) and one harness (Pi 1.10.0 over RPC, or `opencode serve` 1.19.6) with the
  built plugin. Its frame is seat h201's `cell.ts`. The scripted models answer in the Anthropic Messages shape at one
  proxy with two doors (provider `A` at `/`, provider `G`, a gateway, at `/gw`). Each model has the window it takes,
  the window the harness is told (or none), its own count of a text (the `claude` count of ai-tokenizer 1.0.6 times
  a factor) and the name under which the provider keeps its prompt cache. A request over the window is refused with
  `prompt is too long: N tokens > W maximum`. The meter writes one line a request: the model, the tokens by that
  model's count, the status, the bytes of the `<project-memory>` block and of the `<session-history>` summaries and
  whether each differs from the request before, the bytes of the prompt equal to the request before from its
  start, and the bytes read from that model's cache.
  `bun research-outside/h213-switch/cell.ts --harness pi|opencode --plan 0:A/m200,40:A/m32,80:A/m200 --out <dir>`
  `[--rules 300] [--turns 120] [--turn-tokens 1000] [--config-plan '<turn>:{"plugin":{..},"daemon":{..}};..']`
  `[--refuse-from <turn> --refuse-until <turn>] [--summary-seconds <n>]`, with `/opt/node/line-24/bin` first on `PATH`, after
  `cargo build --release -p daemon --example direct_host_fixture --features direct-host-fixture --locked`,
  `bun run --cwd packages/shm-native build` and `bun run build`.
- `run-cells.sh`: the cells of a list, some at a time. `cells-pi.txt`, `cells-opencode.txt`, `cells-more.txt`: the
  46 cells of the tip. `cells-switches.txt`: the 34 of them with a switch, which the prototype ran as well.
- `run-summarizer-cells.sh`, `run-unset-sides.sh`: the cells in which the summarizer's model changes under a session.
- `table.ts`: the two tables of the result from one or more run directories, packed or not.
- `pack-runs.sh`: what of a run directory stands in this tree.

## The models

| name | takes | the harness is told | count of a text | cache |
|---|---|---|---|---|
| `A/m200` | 200,000 | 200,000 | 1 | its own |
| `A/m32` | 32,000 | 32,000 | 1 | its own |
| `A/m32-20261101` | 32,000 | 32,000 | 1 | that of `A/m32`: one model under a second name |
| `A/m16`, `A/m12` | 16,000, 12,000 | the same | 1 | its own |
| `G/m32` | 32,000 | 32,000 | 1 | its own: another provider |
| `G/x32`, `G/x200` | 32,000, 200,000 | the same | 1.35 | its own |
| `G/nowin` | 32,000 | nothing (Pi then takes 128,000) | 1 | its own |

## The evidence (`runs/`)

One directory a cell: `summary.json`, `driver.log`, `requests.jsonl.gz` (one line a model request), `turns.jsonl.gz`
(answered or not, the requests and the refusals of the turn, the calls the daemon's own model was asked) and
`ui.jsonl.gz` (what the person is shown: notices, the footer, events). The unpacked runs with the request bodies of
the turns around each switch, the plugin's and the daemon's logs stand under `~/research/outside/h213/` on the
seat's host.

- `tip`: 46 cells of the default branch's tip, and 10 cells in which the summarizer changes (`*-summarizer-*`).
- `tip-rep`: the 46 cells a second time on the same bundles and fixture.
- `proto`, `proto-rep`: the 34 cells with a switch on the prototype's bundles, twice.
- `proto1`: the same 34 cells on the first half of the prototype alone (another model's count stands in, and text
  that a fold takes out still counts at 3.5 bytes a token).

`bun research-outside/h213-switch/table.ts research-outside/h213-switch/runs/tip` prints the tables of the requests
`OUTSIDE-explore-result-table-*`.

## What a pass leaves unestablished

- Two runs a cell. Between the two runs of the tip the turns done, the requests refused, the turns without an
  answer and the first refused turn are equal in all 46 cells; 40 cells differ in some request (a background
  summary lands a turn earlier or later), and of the figures of the switch rows two differ (38.5k against 38.6k
  tokens, 48.7k against 45.7k).
- The fixture daemon's summarizer is `fixture/deterministic`: its summary of a part is that part's own text, and
  it answers in about 25 ms. So a wait for a summary costs nothing here, a summary takes no fewer tokens than what
  it stands for, and the bytes of the summaries are what the history budget of the window lets through. With a
  real summarizer a wait is a model call a part, and the cells in which no budget holds (a window that is not
  read) would grow by less.
- The daemon's own model calls go to the fixture's backend, which answers whatever model is named. So no cell
  shows by which model a summary was made, and capture and the session review were not run.
- A session of text turns alone, of about 1,000 tokens each: no tool calls, notes or to-do list.
- The scripted models count by one tokenizer times a factor and refuse by the input alone, as seat h201's did.

## Later runs

- `slow`: the change from 200,000 to 32,000 tokens at turn 40 with a summarizer that takes time
  (`--summary-seconds 5` and `20`: each call of the daemon's own model is held that long at the fixture's control
  door before it is answered), 60 turns, on the tip's bundles (`tip-*`) and on the prototype's (`proto-*`):
  `sh research-outside/h213-switch/run-slow-cells.sh tip|proto <runs dir> <scratch>`. One run a cell. The driver
  sends each turn right behind the one before, so a summarizer of 20 seconds has no time between two turns that a
  person's pause would give it.
- `notes`: the two plans there and back with ten notes of the agent (`--notes 10`, `eidnara_note` in the turns 3
  to 12), both harnesses, on the tip's bundles (`tip-*`) and the prototype's (`proto-*`):
  `sh research-outside/h213-switch/run-notes-cells.sh tip|proto <runs dir> <scratch>`. One run a cell.
- `proto-static`: the twelve sessions of one model on the prototype's bundles, a control: the turns done, the
  requests refused and the first refused turn are the tip's in each.
- `paced`: the `slow` cell of 20 seconds a summary with a person's pause of 15 seconds ahead of each turn behind
  the switch (`--pause-from 40 --pause-seconds 15`), both harnesses, tip and prototype:
  `sh research-outside/h213-switch/run-paced-cells.sh tip|proto <runs dir> <scratch>`. One run a cell.
- `proto2`, `proto2-rep`: seven cells of OpenCode (`cells-no-window.txt`) on the bundles of both prototypes, twice.
  The second prototype (`41afa3337`, three files under `packages/opencode-plugin/`) keeps the limit that a
  refusal states and reads it as the cap of a model whose row has no window: `opencode-nowin` and
  `opencode-static-nowin` have one refused request each in place of twelve in a row and 37; the other five cells
  are the first prototype's. Request `OUTSIDE-explore-prototype-refusal-limit`.
- `proto2-all`: the seventeen cells of OpenCode with a switch on the bundles of both prototypes, a control: the
  turns done, the requests refused and the first refused turn are those of `proto` in sixteen, and
  `opencode-nowin` has one refused request and its 120 turns.
- `slow-rep`, `paced-rep`: the cells of `slow` and `paced` a second time. The requests refused and the turns
  without an answer are those of the first run in eleven of the twelve cells; Pi at the tip with 20 seconds a
  summary and no pause has 8 refused requests and 6 turns in a row in the first run and 6 and 5 in the second.
  The turn of the switch lasts within about a second of the first run in every cell.

## What the project's record already holds

`docs/DECISIONS.md`, D79 (a request that would pass the model's limit waits for a running summary) lists the case of
the first finding among its known limits: nothing is counted "where the harness has compacted it or another model
gave the latest answer", and D84 says of the measure by text that it "says yes late". The cells show what that limit
costs behind a change of model (a request at 143 percent of a window of 32,000 tokens in OpenCode, one to three
turns without an answer, more with a summarizer that takes time), and the first prototype counts by the other
model's count there. D79 has real summary calls of 11 to 34 seconds and runs of 8,000 to 50,000 tokens; in the
cells a run took about ten messages, 5,100 tokens by the model's count.
