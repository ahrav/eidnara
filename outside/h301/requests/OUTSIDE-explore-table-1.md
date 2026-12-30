OUTSIDE explore: the small window, part 1 of 4 (how the runs were made, what a column means, decisions, limits)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h301 (explore, system), the lead's bet "the small window" taken as offered. Parts 2 and 3 hold the table of window by capability for Pi and for OpenCode, part 4 what Eidnara added by kind, the three counts and the two runs of one build. The findings are requests of their own, named in the result note.

### The build and the rig

- **Build.** The default branch at `a611e993f0d347baeceb130422e80298c72ca9e1` (read 00:16 UTC, 30 December 2026), on host x86_64 (`uname -m`), 96 cores: `bun install --frozen-lockfile`, `bun run --cwd packages/shm-native build:native`, `build:js`, `cargo +1.98 build --release -p daemon --example direct_host_fixture --features direct-host-fixture --locked`, `bun run build`. Rust 1.98.1, Bun 1.3.14, Node.js 24.24.0 (`/opt/node/line-24/bin` first on `PATH`), Pi 1.10.0 (the repository's pinned package), OpenCode 1.19.6.
- **One cell** is one process (`bun outside/h301/rig/cell.ts --harness pi|opencode --arm <arm> --window <tokens> --turns 100 --out <dir>`, on the branch `eid-outside/eid-1/outside-h301-system`): the scripted model with its meter, the repository's fixture daemon (`direct_host_fixture`) on a data root of its own, and one harness with the built plugin, started by the repository's own runners (`packages/e2e-tests/src/pi-runner`, `opencode-runner`, `rust-runner/hermetic-host`). The model's window is declared through the runners' `modelContextLimit`; the output limit is 1,024 tokens at 8,000, 4,096 at 16,000 and 32,000, 8,192 above. The base is seat h201's cell program; the meter, the day with tool output, the arms and the table are new.
- **The scripted model** answers in the Anthropic Messages shape. It refuses a request over the declared window as a provider does (`prompt is too long: N tokens > W maximum`, status 400), cuts its answer at the request's `max_tokens`, and states its count as usage. It counts every request by whose text each part is. Tokens: ai-tokenizer 1.0.6, encoding `claude`, the count the repository's tests use.
- **The day**, 100 turns, the same in every cell: the person types one message of 73 tokens; the model calls the harness's `read` on one file of the work directory (1, 2, 3 and 6 KB in turn, 304,343 bytes in all, each between a first and a last line of its own); the model answers in 142 tokens. Where its tool is listed the model also calls `eidnara_search` in 10 turns, `eidnara_memory` (create) in 5, `eidnara_note` (write) in 5, and `eidnara_reduce` in the turns 12, 22, ... 92 in which more than five file results stand in the request (it marks every file result but the newest five): 9 calls from 64,000 tokens on, 8 or 9 in Pi and 1 or 2 in OpenCode at 32,000, none at 16,000. A project memory of 30 rules stands in every cell with the product: the first written through `eidnara_memory`, 29 through the fixture's control door.
- **The seven arms.** `bare`: the harness alone, no plugin. `none`: the product with none of the four. `T`: tool access alone (`eidnara_search`). `W`: memory writes alone (`eidnara_memory`, `eidnara_note`). `C`: automatic capture alone, by what it adds to a request: the `<project-memory>` block (`memory.auto_inject.enabled`), 29 rules. `H`: history editing alone (`compaction.enabled` with `eidnara_reduce`). `all`: the four together. A tool that an arm leaves out is taken out at the harness (`pi --exclude-tools`, `"tools": {"<name>": false}` in `opencode.json`), as seat h252 did, since the product names no switch for a tool.
- **Cells.** 2 harnesses by 7 arms by 6 windows (8,000, 16,000, 32,000, 64,000, 128,000, 200,000) = 84 cells, each on a data root, a configuration home and a work directory of its own under the seat's scratch directory (data root paths of 58 to 60 bytes), removed at the cell's end. The matrix ran twice (runs `r1`, `r2`); the tables are `r1`'s. A run of 84 cells takes about 5 minutes at 24 cells at a time.

### What a column means

- **E** is what Eidnara added to a request: its tools' definitions (every listed tool that the harness alone does not list), its guidance (the system text beyond the harness's own), the `<project-memory>` block, the `<session-history>` summaries, the marks `§N§` ahead of messages, the calls and results of its own tools, and its placeholder message. **P** is the person's own: the typed messages, the model's answers and its calls of the harness's tools, and those tools' results. The rest of a request is the harness's (its system text, its tools, and its own compaction summary where it made one).
- **E in request 1** is E before the model has answered anything: the fixed part.
- **E/P at turn 10, 50, 100** are the two shares of the request on which the model answered that turn, in percent; the tokens of E stand beside them.
- **Person's text first cut** is the first turn whose request no longer held, word for word, a typed message or a whole file result of an earlier turn, with what took it out: `fold` (a summary of the product's took its place), `harness` (the harness's own compaction), `drop` (results cleared with no summary).
- **Told then** is what the person was shown in that turn, read from Pi's RPC events and from OpenCode's event stream: `notice` (a notification with words), `mark` (the harness's compaction event and no words of what left), `figure` (the footer's fill figure alone), `nothing`.
- **Eidnara's own first cut** is the first turn at which a part of Eidnara's got smaller: a tool left the list, the guidance got shorter, the block held fewer rules, or a summary was shortened or left.
- **Turns without the block** counts the answered turns whose request went out with no rule in the block, in the arms that have the block; the number of notices on it stands in brackets.
- **Smallest answer limit** is the smallest `max_tokens` of an answered request, with the turns whose answer was cut in brackets.
- **Turns answered**: a turn counts as answered when the model's whole answer was given on a request that held the turn's typed message. `dead` means five turns in a row went unanswered and the cell ended there; `loop@N` means that from turn N the harness compacted and asked again without end and the rig stopped the turn at its sixty-first request.

### Decisions that change what the bet delivers

1. The scripted model is the seat's own, inside the cell, in place of the repository's mock provider, which has no meter and no window to refuse at; the repository's runners start everything else.
2. The capture capability stands by its block alone. The fixture has no extractor: with `memory.auto_capture` true it answers the extraction with a fixed word and the product tells the person that it could not read the messages (seen in the first pilot), so `memory.auto_capture` is false in every arm and the block holds seeded rules. Capture's own model calls are requests of their own and stand in no request of the person's.
3. With the fold off the harness's own compaction is on, as the README says it then runs: OpenCode's `compaction.auto` and `prune` true (setup had turned them off), Pi's own with `reserveTokens` at the output limit and `keepRecentTokens` at a quarter of the window up to 32,000 tokens, as seat h201 set them, since Pi's defaults (16,384 and 20,000) are larger than a small window.
4. The shipped defaults where the repository's runners set test values: `execute_threshold_percentage` 65 and 20 protected tags.
5. The summarizer is the fixture's own (`fixture/deterministic`), which repeats the text it is given, so a summary is as long as its budget lets it be: the summaries' tokens are an upper bound.
6. The window sizes are six, 8,000 to 200,000, as the bet's line names them.
7. A helper was not used, no product code was changed, and the "one rule" was set from outside by the product's own keys (the request `OUTSIDE-explore-one-share`).

### Limits

A scripted model: the records show what the product and the harnesses do with what a model answers, and not what a real model answers or how it uses the tools. One shape of day, one size of memory (30 rules), one run of each cell twice. No real summarizer and no extraction. OpenCode ran without a terminal, so "told" is what an attached client receives. The model's count is ai-tokenizer's; a provider's own count differs by some percent. The harness's part is taken from the `bare` cell of the same window, and a tool is Eidnara's when the harness alone does not list it. Times were not measured.
