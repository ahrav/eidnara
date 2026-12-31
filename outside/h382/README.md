# Outside seat h382 (explore, system): who honors the transient mark

For the source's statement O3.3. Read on the default branch at `33bded449b`, host x86_64, 30 and 31 December 2026.
The findings stand as requests under `requests/`; this directory holds what they were measured with.

## The census

`census/instrument.patch` puts `#[deprecated(note = "h382-census ..")]` on every field that holds content of a
window's block (`crates/memory-store/src/lib.rs`, `crates/daemon/src/wire.rs`). `census/gates.ts` does the same for
the doors at which a reader asks the transient mark. Neither changes behavior, and neither belongs in a tree that a
ticket lands.

```
git apply outside/h382/census/instrument.patch            # on 33bded449b
bun outside/h382/census/gates.ts                          # optional: the gates; edit its `root` to your checkout
cargo check -p memory-store -p daemon --lib --locked --message-format=json > census.json
jq -r 'select(.reason=="compiler-message") | select(.message.code.code=="deprecated")
  | [.target.name, (.message.message | capture("h382-census (?<l>.*)$").l // "?"),
     (.message.spans[] | select(.is_primary) | "\(.file_name):\(.line_start):\(.column_start)"),
     ((.message.spans[] | select(.is_primary) | .text[0].text) // "" | gsub("^\\s+";"") | .[0:150])] | @tsv' \
  census.json > census.tsv
bun outside/h382/census/census.ts "$PWD" census.tsv > sites.tsv
git checkout crates/memory-store/src/lib.rs crates/daemon/src
```

The check takes 9 s on a 96-core host with the dependencies built. With `--tests` added it takes about two minutes
and lists the readers in the tests too.

| file | what it holds |
| --- | --- |
| `census/sites.lib.tsv` | each of the 407 places of the library's production code, with the function that holds it and the words by which that function asks the mark; 17 are patterns that bind nothing |
| `census/table.tsv` | the 125 functions: file, function, first line, reads, verdict, the evidence |
| `census/verdicts.tsv` | the verdicts of the 103 functions that do not ask the mark themselves, as written by hand |
| `census/gates.tsv` | the 60 places that ask the mark (made on the tree with the prototype, where `message_key` calls `named_by`) |
| `census/sites.lib-and-tests.raw.tsv` | the 636 places with the tests compiled in |
| `helpers/` | the brief of the three helper agents, their slices and their tables as they returned them |

Verdict words in `table.tsv`: `ASKS` the function names the mark; `GATED` a caller asks before the bytes reach a
place that keeps; `NEVER` the block read cannot be transient; `SERVES` decodes the harness's rows or renders the
response; `SIZE` a length, a shape, a boolean or an in-memory memo.

## The tests and the prototype

`crates/daemon/src/outside_h382_tests.rs`. On `79d092b482` two of three fail (a row without an id is named by a hash
of the answer it withholds). The commit behind it holds a prototype, `TransientTools::named_by`, under which the four
tests pass and the daemon's whole in-process run is green.

```
cargo nextest run --profile ci -p daemon --lib --locked outside_h382
```

## The runs

`runs/` holds, of each run that a request cites, the lines that say what it did: the summary, each failure with its
assertion, and each line of a probe. The whole logs stand under `~/research/outside/runs/` on the seat's host.

| file | the run |
| --- | --- |
| `nextest-tip.log` | the daemon's whole in-process run on `33bded449b` with the census attributes on |
| `nextest-h382-2.log` | the seat's three tests on `79d092b482`: two fail |
| `nextest-h382-3.log` | the prototype with the probe of two rows that say two things: the refusal |
| `nextest-probe-tip.log` | the same probe on the default branch's code: two names, served |
| `nextest-h382-4.log`, `nextest-h382-5.log` | the seat's tests on the prototype |
| `verify-nextest.log`, `verify-clippy.log` | the whole run and clippy on the prototype's tree |
| `nextest-probe-places-tip.log` | the places of the hashed name behind each of the first four passes, default branch's code |
| `nextest-probe-renamed.log` | a row stored under a name of the older kind and then named anew by the prototype |
| `nextest-probe-leaves.log` | a marker in every leaf of a listed tool's part and of its answer, with two controls |
