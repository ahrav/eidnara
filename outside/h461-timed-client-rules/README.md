# A timed lower tester for the portable contract's client rules

A prototype of outside seat h461 (explore, fields), cut from the default branch at `decead2c2a`. It is no part of a
build of the product and stands outside the repository's workspace: run `cargo` from this directory.

## The idea

Protocol conformance testing in telecommunications and networking holds a client by playing its peer: a lower
tester stands in the peer's place, plays the peer's timing and failures from a model of the protocol's rules, and
judges the implementation by what it tells its user and when (ISO/IEC 9646 and TTCN-3's timers, model-based testing
of timed systems, Autobahn's fuzzing server for WebSocket clients, the BoGo runner for TLS).

The contract's section "Client rules" holds rules that a client keeps "whatever the provider does": its own
`unavailable` at a Find's or a Read's deadline plus the grace of 250 ms, the answer that arrives later, the answer
under an id that is not pending, the line over the line bound, the last line with no line feed, the end of the
gateway's output with a request pending, and a deadline that counts from the hand-off of the line whether or not its
write has ended. The conformance suite runs a client program through `ThroughProgram` in front of a provider that
answers every line at once and never ends, so none of these rules is exercised.

`timed-tester` starts a client program as `ThroughProgram` does, with a gateway command behind the program's own
arguments. That command is the tester itself in its `gateway` mode: a scripted gateway that plays one schedule of a
provider's behaviour in time. The tester writes a Bind and three requests on the program's standard input and holds
each answer line and its time to a model of the client rules of about 100 lines (`reaching` and `owed` in
`tester/src/main.rs`).

## The schedules

For Find and for Read: at each of three instants behind the first request's hand-off (100 ms, inside its deadline of
300 ms; 400 ms, inside the grace; 800 ms, behind the grace) the gateway does one of ten things or nothing: a
fitting answer, a fitting answer under an id that was never sent, a refusal with no id, a line that is no JSON, a line
that is no UTF-8, the first half of a fitting answer with no line feed, the rest of that answer, the end of its
output, a fitting answer and then the end, a fitting answer with no line feed and then the end. An event that ends
the output is the last. That gives 731 schedules for each operation. Sixteen more are written by hand (a line over
the line bound, an answer twice, the Bind's answer again, a Bind bound at a version that was not offered, and others),
and four hold a gateway that reads the first request late or not at all while the client's write of it waits: 1,482
in all. `timed-tester list` prints their names.

## Running it

```sh
cargo build                                   # from this directory
target/debug/timed-tester run <out dir> <label> -- <your program> [<its arguments>...]
```

The run writes `<out dir>/<label>.tsv`, one row a schedule: what the program answered each request and when, and each
rule it broke. A schedule that fails runs once more beside fewer others and fails only where it fails both times.

`planted/` holds eleven faults of time and of a failing provider as a patch on a copy of the contract crate's client
and of the example `client_filter`; `planted/make.sh` makes the copy, and `H461_FAULT=<name>` switches one fault on.
`run-timed.sh` runs the tester against the reference client's filter, the planted filter with no fault, each fault
and `env`, which hands every line on and is no client. `run-suite.sh` runs the published case files through the same
programs with `suite-run`, which does what the README's block for a client that is a program does.

## Limits

- The tester holds a program to one gateway for a schedule's life. A client that ends its gateway behind its own
  `unavailable` and binds a new one, which the contract allows, is outside the model.
- It reads no line that the program writes to its gateway beyond the request's tag, and it judges none of them.
- `changed` followed at most three times, a Read that is not answered from held content, a cancel, and the new gateway
  and Bind behind an end are rules of a client's caller-facing side. A program that speaks the contract on both
  sides shows none of them, so neither this tester nor `ThroughProgram` holds them.
- It plays version 1's Bind, Find and Read. `write` and `capture` of version 2 have the same rule of the deadline and
  the grace; the contract crate's client has neither, so there is no reference to hold the model against.
- Times are held with 60 ms ahead and 150 ms behind. The schedule's instants stand at least 100 ms apart. On this host
  (x86_64, 96 cores) the reference client passed every schedule in each of the runs that `RESULTS.md` lists.
