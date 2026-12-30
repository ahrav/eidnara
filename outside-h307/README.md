# Seat h307 (outside, explore, system): a day on the train

Campaign eid-1, 30 December 2026, default branch at `4b1fc29ab2b3`, host x86_64, release build of
`direct_host_fixture` with the pinned harness closures (Pi 1.10.0 under Node 24.24.0, OpenCode 1.19.6), Bun 1.3.14.
Every text is made up and no request left the host. These files drove the runs behind the requests
`OUTSIDE-explore-*` of this seat. They are a measurement's tools: no ticket lands them. The three prototypes that the
runs measured are the commit "Seat h307's prototypes" of this branch; each is off unless its variable of the
environment is set.

## The programs

- `meter.mjs` (Node 24): seat h297's meter (`outside-h297/meter.mjs` on `eid-outside/eid-1/outside-h297-system`,
  itself seat h244's and seat h191's), the scripted model and the counting proxy in one process, with this seat's
  states for the product's own calls: `silent` (the request is read and no byte is answered), `portal` (status 200
  and a hotel portal's page of HTML with a marker), `cut` (the TCP connection is reset once the request is read),
  `redirect` (a 307 to an address with no route or to a name that does not resolve, which OpenCode's `fetch` follows
  and fails on), beside seat h297's `slow` (the 90 s proxy). A typed turn that says `use memory: create ...`,
  `use search: ...` or `use reduce: oldest` is answered with one call of `eidnara_memory`, `eidnara_search` or
  `eidnara_reduce`. For each harness turn it writes what the request holds of the memory block, of the last tool
  result and of the summary, and it writes the whole request of a fresh session's first turn to `dump/`.
- `day.ts` (Bun): seat h297's driver with this seat's plans. `--train`: a morning at home (4 rules, the network up),
  then the state of `--state` for eight hours of one typed turn every `--think-ms` (40 rules, 10 corrections, three
  turns that fill the window, the daemon restarted behind hours 3 and 6, one create and one search an hour,
  `eidnara_reduce` in hours 4 and 7, a fresh session at the day's end), then the network back, three typed turns,
  the waits and a second fresh session. `--quiet`: the day stops behind hour 2, nobody types for
  `--quiet-outage-ms`, the network comes back, nobody types for `--quiet-ms`, then one message. `--state`:
  `noroute`, `noname`, `silent`, `portal`, `cut`, `delay90`. The daemon's Pi child reads its provider's address from
  a file at each start (`closure-url.txt`), so the route and the name can be taken away and given back while the
  daemon runs. A session whose window was filled stays at 27,000 stated tokens until a fold is published.
- `table.ts`, `matrix.sh`: one row a run from its records, and the rows side by side. `quiet.sh`, `turns.sh`,
  `cross.sh`: the quiet return's readings, the typed turns inside the outage, and what the other harness was given.
- `run-one.sh`, `launch.sh`, `kill-run.sh`: one run with a meter, a temporary directory and a data root of its own;
  its start in the background; its end.
- `wave1.sh` to `wave6.sh`: the sets of runs. Wave 1: the day, clean twice and under six states, Pi and OpenCode.
  Wave 2: the quiet return on the default branch's daemon and with the first prototype, and days of control. Wave 3:
  the day with the second prototype. Wave 4: OpenCode's day under the portal and "no route" with the third. Wave 5
  (`--cross`): typed in Pi inside the outage, a fresh OpenCode session of the same project asked behind the return.
  Wave 6: wave 1's table with the three prototypes on together, and the quiet return's prototype cells once more.
  Wave 7: wave 1's twelve state cells a second time, for the spread. Wave 8 (`--long 30 --natural`): one session
  whose window fills by its own size (the meter states a request's bytes by four), clean and under three states,
  and with the second prototype (`records/turns-wave8.txt`). `compare.sh`: one line a day for the table with
  and without the prototypes.

The paths in these files are the seat's scratch paths and have to be changed to run them. Base ports above 32767
can meet an outbound connection's port of the host (two runs of wave 3 lost their meter that way and were run again
at 28000 and 28010).

## The prototypes (commit "Seat h307's prototypes")

| variable | where | what |
| --- | --- | --- |
| `EIDNARA_H307_DRAIN_AGAIN_MS` | `packages/opencode-plugin/src/shared/memory-capture.ts` | a drain that ends while text waits is scheduled again by a timer |
| `EIDNARA_H307_PROBE_MS` | `crates/daemon/src/memory_capture/native.rs`, `native/unanswered.rs` | one resting source of a queue goes on as a probe |
| `EIDNARA_H307_WAIT_REST_MS` | `crates/daemon/src/lib.rs` | a pass does not wait again behind a running summary for that long once a wait of its session ran out |
| `EIDNARA_H307_NO_ANSWER_IS_PROVIDER` | `packages/opencode-plugin/src/hooks/context/memory-capture-native.ts` | an error that says that no answer of the provider's form arrived is the provider's |

## The records

`records/` holds the rows (`rows-*.jsonl`, from `table.ts`), the side-by-side views (`matrix-*.txt`), the days in one
line each (`compare-wave1.txt`, `compare-wave6.txt` with the three prototypes, `compare-wave7.txt` the second run),
the quiet return (`quiet-wave2.txt`, `quiet-wave6.txt`), the typed turns (`turns-wave1-wave3.txt`) and the other
harness (`cross-wave5.txt`).
The runs' own files (meter ledgers, readings, logs) stand under `~/research/outside/runs/` on the seat's host.

## Limits

The model is a script that answers at once, calls every statement standing, and states the window's use by script.
One provider wire (Bedrock's Converse stream over plain HTTP). OpenCode ran as `opencode serve` with no terminal
attached, so a notice that waits for a terminal is not seen here. One run a cell, beside clean days that agreed call
for call. The outage of the day lasts 13.5 minutes, so rests of 30 minutes and longer do not run out in it.
