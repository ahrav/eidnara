# A timed lower tester for the portable contract's client rules

A prototype of outside seat h461 (explore, fields; statement O1.6), cut from the default branch at `decead2c2a`. It
is no part of a build of the product and stands outside the repository's workspace: run `cargo` from this directory.
`RESULTS.md` holds what it measured.

## The idea

Protocol conformance testing in telecommunications and networking holds a client by playing its peer: a lower
tester stands in the peer's place, plays the peer's timing and failures from a model of the protocol's rules, and
judges the implementation by what it tells its user and when (ISO/IEC 9646 and TTCN-3's timers, model-based testing
of timed systems, Autobahn's fuzzing server for WebSocket clients, the BoGo runner for TLS).

The contract's section "Client rules" holds rules that a client keeps "whatever the provider does": its own
`unavailable` at a Find's or a Read's deadline plus the grace of 250 ms, the answer that arrives later, the answer
under an id that is not pending, the line over the line bound, the last line with no line feed, the end of the
gateway's output with a request pending, and a deadline that counts from the hand-off of the line whether or not its
write has ended. On every road of the conformance suite a client's program stands in front of a provider that
answers each line at once, so no case reaches a rule of time. Seat h414 saw that for two planted faults and left the
avenue in a line of its result: "a far end that holds a Find's or a Read's answer back past the deadline and the
grace". This prototype is that far end, widened to a model of the rules.

`timed-tester` starts a client program as `ThroughProgram` does, with a gateway command behind the program's own
arguments. That command is the tester itself in its `gateway` mode: a scripted gateway that plays one schedule of a
provider's behaviour in time. The tester writes a Bind and three requests on the program's standard input and holds
each answer line and its time to a model of the client rules of about 130 lines (`reaching` and `owed` in
`tester/src/main.rs`). It also reads the gateway's log for a request id that the program wrote on two lines.

## The schedules

For Find and for Read: at each of three instants behind the first request's hand-off (100 ms, inside its deadline of
300 ms; 400 ms, inside the grace; 800 ms, behind the grace) the gateway does one of ten things or nothing: a
fitting answer, a fitting answer under an id that was never sent, a refusal with no id, a line that is no JSON, a line
that is no UTF-8, the first half of a fitting answer with no line feed, the rest of that answer, the end of its
output, a fitting answer and then the end, a fitting answer with no line feed and then the end. An event that ends
the output is the last. That gives 731 schedules for each operation. Twenty more are written by hand (a line of
exactly the line bound and one a byte longer, a line far over the bound, an answer twice, the Bind's answer again, a
Bind bound at a version that was not offered, and others), and four hold a gateway that reads the first request late
or not at all while the client's write of it waits: 1,486 in all. `timed-tester list` prints their names.

## Running it

```sh
planted/make.sh                               # the planted client, where you want it
cargo build --locked                          # from this directory
target/debug/timed-tester run <out dir> <label> -- <your program> [<its arguments>...]
```

The reference client's filter is the repository's own example: `cargo build --locked -p portable-conformance
--example client_filter` from the repository's root. The scripts take one target directory for both builds, so give
both the same `CARGO_TARGET_DIR`.

The run writes `<out dir>/<label>.tsv`, one row a schedule: what the program answered each request and when, and each
rule it broke. A schedule that fails runs once more beside half as many others and fails only where it fails both
times. `summarize.sh <out dir>` counts the tables and names a smallest set of schedules that fails every planted fault;
`--five` runs that set alone, five schedules in about a second and a half.

`planted/` holds eleven faults of time and of a failing provider as a patch on a copy of the contract crate's client
and of the example `client_filter`; `planted/make.sh` makes the copy, and `H461_FAULT=<name>` switches one fault on.
`run-timed.sh` runs the tester against the reference client's filter, the planted filter with no fault, each fault
and `env`, which hands every line on and is no client. `run-indep.sh` runs it against the clients that seats h133,
h325 and h414 wrote from the published documents; `--version-2 --only write:` plays the same schedules with a `put`
of version 2 for a client that binds it. `run-suite.sh` and `run-suite-indep.sh` run the published case files through the same
programs with `suite-run`, on the suite's five roads.

## Two readings that the tester takes

Behind its gateway's end a program either serves on, as the client rule has a client answer every later request
`unavailable` and as the example `client_filter` does, or it has ended as a gateway ends, which is the other reading
of the README's sentence on a program in a gateway's place (seat h414's finding, weighed in ticket #2499). The tester
takes both for a request that is handed over behind the end and counts the second. A request that was pending at the
end is owed its `unavailable` line under both.

## Limits

- The tester holds a program to one gateway for a schedule's life. A client that ends its gateway behind its own
  `unavailable` and binds a new one, which the contract allows, is outside the model.
- Of the lines that the program writes to its gateway it reads the request id and the tag by which it knows the
  request, and judges nothing else of them.
- `changed` followed at most three times, a Read that is not answered from held content, a cancel, and the new gateway
  and Bind behind an end are rules of a client's caller-facing side. A program that speaks the contract on both
  sides shows none of them, so neither this tester nor `ThroughProgram` holds them.
- It plays version 1's Bind, Find and Read. `write` and `capture` of version 2 have the same rule of the deadline and
  the grace; the contract crate's client has neither, so there is no reference to hold the model against.
- Times are held with 60 ms ahead and 150 ms behind, and a line of 16 MiB may take until the client's own
  `unavailable`. The schedule's instants stand at least 100 ms apart.
