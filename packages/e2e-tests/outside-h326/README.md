# A meter of its own around the comparison of memory means

Outside seat h326 (explore, fields) of the campaign eid-1. Nothing here is for a ticket, and no check of the
repository reads this directory. The findings and the tables stand in the seat's requests
(`OUTSIDE-explore-*`), the raw records under `~/research/outside/h326/` on the seat's host.

The question: the report of a comparison run (`eval_runner compare-report`) prints latency, calls, tokens and index
upkeep from records that the comparison's own driver writes. What does a meter say that neither the product nor the
driver writes?

| file | what it is |
| --- | --- |
| `meter.mjs` | A Node process. Main thread: a recording reverse proxy for HTTP/1.1 and cleartext HTTP/2, one pair of ports for each model port of an arm; it logs each request with its bytes, the usage its answer carried, its times and its connection. Worker thread: samples `/proc/<pid>/stat` and `/proc/<pid>/io` of the driver's whole process tree every 100 ms, and names the process that holds the client end of each accepted connection through `/proc/net/tcp` and `/proc/<pid>/fd`. |
| `metered-compare.ts` | Lives the repository's scripted comparison (the invented workflow of `tests/compare-scripted.test.ts`) with `compare()` unchanged. It points `BedrockGateway.http1Url` and `.h2Url` at the meter, marks the time of each step of an arm, takes a census of every file under the arm's directory at the driver's reading, then scores and reports the run. `--harness pi --tools <json>` lives it in Pi, `--strace` follows each daemon's write calls, `--bare` runs with no meter at all, `--pace-ms` waits between turns. |
| `lay.ts` | Joins one run's meter records with its records, scores and `work.json` into `lay.json`, an object an arm. |
| `spread.ts` | Lays several runs' `lay.json` side by side: a table an age, a column a means, a row a figure, each cell the median with the least and the greatest. |
| `person.ts`, `check.ts` | The per-task sums of an arm's whole life, and the checks that each figure of the report equals the meter's. |
| `strace-sum.awk` | Sums a `strace -f -y -s 0` trace of write and sync calls by file. |
| `pi-tools.json` | What each means offers the model in Pi 1.10.0, for `--tools`. |

```
cd packages/e2e-tests
cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked --release
cargo build -p daemon --example eval_runner --features eval-runner --locked --release
bun run --cwd ../shm-native build:native && bun run eval:ab:build
PATH=/opt/node/line-24/bin:$PATH bun outside-h326/metered-compare.ts --out "$S/r1"
PATH=/opt/node/line-24/bin:$PATH bun outside-h326/lay.ts "$S/r1"
PATH=/opt/node/line-24/bin:$PATH bun outside-h326/spread.ts "$S/r1" "$S/r2" "$S/r3"
```

The pinned Node 24 and OpenCode 1.19.6 have to stand first on the PATH, as for `eval:ab`. A run takes about three
minutes in OpenCode and two in Pi, and leaves about 3 MB.

## The prototype in the driver

The second commit of this branch changes `src/ab-eval/compare.ts` and `src/ab-eval/procs.ts` (106 lines added and 9 removed): the
driver reads the kernel's accounting of every arm the same way, the harness alone among them, and states it in
`work.json` under `account`: the processor time and the bytes written of each harness process with its children at
its session's close, of the daemon with its children at the first prompt and behind the last turn, each session's
open and first turn, and the product's calls and tokens behind turns of history. No record's form changes.
`account.ts <out>` holds that account against the meter's figures of the same run.

## Which run is good for what

`--senders` makes the meter name a connection's sender at its accept, in the proxy's own thread. That finds a client
whose connection lives a few milliseconds (Pi opens one for each request, and so does a harness that the daemon
starts), and it holds each new connection for the read of `/proc/net/tcp`, about 8 ms on the seat's host. Without the
flag the worker looks about 10 ms later and the call is not held. The runs behind the seat's tables (`r1` to `r3`,
`p1` to `p3`) and the runs without a meter (`b1`, `b2`, `q1`, `q2`) were made without it. Every later run was made
with the look at the accept, before the flag stood: in Pi `p4`, `s1`, `i1`, `y1`, `y2`, `f1` to `f5` and `n1`, which
are read for senders, counts, tokens, bytes and processor time and not for latency; in OpenCode `x1`, `x2` and `g1`
to `g3`, where a session keeps one connection and the hold falls once a session.
In Pi alone it moved `latency` p50 from 6 to 14 ms and the harness's processor time from 0.85 to 1.05 s.

## The control, and one period for every arm

The driver waits behind a turn only where a daemon runs, so the arms of a cell do not live the same time, and what a
harness does by itself with a session's time (OpenCode installs 211 MB at the first start of a new home) reads as the
means' cost. `--means none --pace-ms 830` is the control that showed it. The third change to the driver
(`src/ab-eval/compare.ts`, `livedSessions`) counts the pace from a prompt's end and holds the driver's wait inside
it, so that with `--pace-ms 1500` every arm lives the same period. `sessions.ts` prints the harness's processor time
a session, `clock.ts` how long an arm's sessions stood open, `windows.ts` where in a session the time was spent.
