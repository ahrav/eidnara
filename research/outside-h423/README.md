# Outside seat h423 (use, usability; for the source's statement O3.2)

The first day of a host that keeps pointers, by the landed documents alone: the source `host_references` as #2544 left
it at the default branch's tip `4a6ff1b9eb`, walked from the chair of a host's developer. Host x86_64, 31 December 2026,
08:08 to 12:08 UTC. No production file is changed on this branch; everything stands under this directory, which
`.gitignore` leaves out and which was added by name.

## What stands where

- `second/`: the "second repository" of the README, with the two crates of this checkout by path.
  - `src/bridge.rs`: a line bridge over the conformance crate's scripted provider, the one thing at the tip that serves
    the source. It decodes a request line with the contract crate's decoder, hands the typed request to the provider and
    writes the answer as a line. Nothing published takes a host's line; this is what the walk had to write first.
  - `src/host.rs`: a small host with records of its own, each duty beside the line of `docs/portable-contract.md` that
    states it, and each choice that no sentence states marked as the seat's.
  - `src/bin/first.rs`: one Bind, one `refer`, a Find that names the pair, a Read, a `retire`.
  - `src/bin/day.rs`: one scripted day under four readings of the documents (`letter`, `careful`, `end-first`, `at-find`), with
    what stands at the provider seen from outside behind each act.
  - `src/bin/probe.rs`: single sentences of the contract sent as lines.
  - `src/bin/gateway.rs` and `walk.ts`: the bridge as a program on standard input and output (a line is a gateway's
    name, a tab and a request line), and a host in TypeScript under Bun, written from the contract's tables alone, that
    walks a short day through it.
  - `src/bin/repair.rs`: one question behind D dead pointers, with the Finds, fetches and retires that it costs.
  - `src/bin/report.rs`, `scale.rs`, `needs.rs`: the suite's report for version 2's directory, the count of lines and
    gateways for R readers and N records, and what the scripted provider needs ahead of a Bind.
- `bin/gw.sh`, `bin/fan.sh`, `bin/held.sh`: lines sent to a real gateway (the pinned build of release 1 and a debug build
  of the tip), each started with a data root and a configuration directory of the seat's own.
- `lines/`: the request lines of those runs.
- `out/`: what each run printed. `out/day/` holds the three tables, transcripts, notes and counts; `out/day-run2/` the
  second run's tables; `out/readers/` the answers of three fresh readers and their commands.
- `readers-brief.md`, `readers-brief-rounds-2-3.md`, `readers-brief-hurried.md`: the briefs of the fifteen fresh readers
  (three rounds of three on the twelve questions, and two rounds of three who went by the headings alone).
- `candidate-sentences.diff`, `candidate-sentences-2.diff`, `candidate-sentences-3.diff`: the sentences that the findings would add to the contract
  and to the README, as read by rounds two and three and by the second round of readers in a hurry; each applies with
  `git apply -p0` and none is applied here.
- `requests/`: the seat's requests to the lead as filed, with the answers that had arrived.

## How to run

From `second/`, with the checkout's one build tree:

```
CARGO_TARGET_DIR=../../../target cargo run --offline --bin first
CARGO_TARGET_DIR=../../../target cargo run --offline --bin day -- letter <a directory for the records>
CARGO_TARGET_DIR=../../../target cargo run --offline --bin day -- careful <dir>
CARGO_TARGET_DIR=../../../target cargo run --offline --bin day -- end-first <dir>
CARGO_TARGET_DIR=../../../target cargo run --offline --bin probe
CARGO_TARGET_DIR=../../../target cargo run --offline --bin report
CARGO_TARGET_DIR=../../../target cargo run --offline --bin scale 20 500
CARGO_TARGET_DIR=../../../target cargo build --offline --bin gateway && PATH=/opt/node/line-24/bin:$PATH bun run walk.ts ../../../target/debug/gateway
```

The day's tables and transcripts are equal run to run, byte for byte, with each handle cut to `@H@`.

## Limits

Every run that has a `refer` taken is on the scripted provider: no real build serves `host_references` at this tip.
The three fresh readers are sessions of language models and no persons.
