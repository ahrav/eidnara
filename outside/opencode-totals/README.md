# OpenCode's session total and a call OpenCode did not make

For #1324. A run and its records; no product code.

OpenCode keeps a session's cost and tokens in columns of its own store and raises them by each
`step-finish` part. `PATCH /session/{id}/message/{id}/part/{id}` takes a new part. The run writes
one `step-finish` part of made-up figures through that route and reads what becomes of the
session's total, of the next provider request, and of an Eidnara session with a stored summary.

It runs a real `opencode serve` of the release under test against the repository's scripted
provider (`packages/e2e-tests/src/mock-provider`), with a recording proxy in front that keeps
each request body as it arrived. No model is called.

## Rows

| Row | What it does | Where in the record |
| --- | --- | --- |
| 1 | Three turns; the part on the second answer; the total in the store, the API, a terminal and `opencode stats` | `record-plain.json` `row1` |
| 2 | The third turn's request bytes against a control session without the part | `row2` |
| 3 | Eidnara on, a stored summary; the part on the newest answer; one pass, a restart of OpenCode and the daemon, a second pass, each against a control session | `record-eidnara.json` `row3` |
| 3, other times | The same carrier on an answer a pass has served; on an answer under a frozen unit, with the part deleted again at the end; on the newest answer with the frozen unit coming later | `row3OnServedAnswer`, `row3OnFrozenAnswer`, `row3FrozenBehindThePart` |
| 4 | Undo, fork, compaction by OpenCode, export | `record-plain.json` `row4` |
| 5 | Other carriers: the person's message (under a frozen unit), an answer the summary covers, a message of the plugin's own | `row5PersonMessage`, `row5CoveredAnswer`, `row5OwnMessage`, and `row5OwnMessageInTheTerminal` in the plain record |
| check | A part of text in place of the figures must show in the next request | `row2.turnThreeBehindATextPart`, `sensitivityTextPart` |

The made-up figures are cost 1.25 USD, 12,000 input, 5,000 output, 30,000 cache read and 2,000
cache write tokens. The scripted model is priced, so a real turn has a cost of its own.

## Running it

From the repository root, with Bun, `tmux`, the plugin bundle
(`bun run --cwd packages/opencode-plugin build`), the native addon
(`bun run --cwd packages/shm-native build`) and the daemon's fixture
(`cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked`):

```sh
export EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN="$PWD/target/debug/examples/direct_host_fixture"
outside/opencode-totals/all.sh <directory that holds the opencode binary> <release> <repetition>
outside/opencode-totals/table.sh
```

`all.sh` writes `records/<release>/rep-<n>/`: `record-plain.json`, `record-eidnara.json` and the
terminal screens. `table.sh` prints one line per row from those records. The records name a run's
scratch directory as `<run>`.

## Records

`records/` holds two repetitions on each of two releases: 1.19.6, and 1.15.0, the oldest release
of the plugin's peer range. `records/releases.json` names the packages and their sums, and
`records/table.txt` is what `table.sh` printed for them.

## What a row does not show

- The sessions are turns of text. Tool calls appear only in the frozen rows, as one scripted
  `eidnara_reduce` call.
- The daemon is the repository's direct-host fixture with its deterministic summarizer.
- The terminal is `opencode attach` in a 200x50 `tmux` pane. The web page is not read.
- Request bytes are compared within one run. The system prompt names the working directory, so
  sums differ between runs.
