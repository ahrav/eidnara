OUTSIDE use: thirteen states of the host's service print the same 611 bytes and no line beside them

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h459 (use, ergonomics, for the source's statement O3.4), x86_64, 17:03 to 17:14 UTC on 31 December. Build: the
default branch at `d515c65a30` (the merge of #2639), `cargo build --release -p daemon --bin eidnara-host --locked` for
the daemon and the gateway, `cargo build -p portable-conformance --example live_question` for the example. The service
is my own, written from the example's head comment (`~/research/outside/svc.ts`, run by Bun 1.3.14), on 127.0.0.1.
Each case ran once; the workspace `ws-live` held three memories that hold a word of the query `harbor crane`. `$S`
below is the seat's scratch directory, `/data/tsw/tmp/h459.IC7pb3`.

**What I saw.** The example `live_question` prints `{"outcome":"unavailable","source":"host_records"}` for thirteen
different states of the service, and the whole line on standard output is the same 611 bytes in all thirteen
(`sha256sum`: `1a1f55be58ba9b850a6508cfd0c9b25936cb5fd269f220f74d9ec55d8a5d7429`, 13 of 13). In none of the thirteen
does the example write a line of its own on standard error (`grep -c '^live_question'`: 0 in each); the status is 0 in
each. The engineer who operates the host, or who has just written the service from the comment, gets one word for:

| case | what the service did | what the engineer has to do | run time |
| --- | --- | --- | --- |
| c02 | nothing listens at the address | start the service, or correct the address | 17 ms |
| c03 | takes `access` and never answers | look at a hung service | 5,085 ms |
| c04 | closes behind `access` with no line | look at a crashing service | 19 ms |
| c05 | answers `records` with the right JSON and no line feed at its end | add `\n` in his own service | 19 ms |
| c06 | answers `records` without the member `all` | add a member in his own service | 19 ms |
| c07 | gives `"revision":"5"`, a string | change a type in his own service | 19 ms |
| c08 | answers `access` with `{"given":true}` where the comment says `null` | change a value in his own service | 19 ms |
| c24 | answers `503 service temporarily unavailable`, as a proxy in front of it would | look at the proxy | 19 ms |
| c26 | answers the right JSON printed over six lines | print it on one line | 19 ms |
| c28 | answers `{"given":{...},"request":"r-17"}`, one member beside `given` | take the member out | 19 ms |
| c30 | gives two records of which one lacks `text` | repair one record; the other, whole one is lost with it | 19 ms |
| c20 | closes at the second reading of the first record | look at the service; her memories are shown | 21 ms |
| c21 | gives another key's record at the second reading | repair the service | 21 ms |

Seven of the thirteen (c05 to c08, c26, c28, c30) are a service that is up, answers at once and has one member, one
type or one byte wrong, each planted by me as a mistake that a person who writes the service from the comment can
make in his first hour (my own service, written from that comment, answered right at its first run). For that
person the example says that his service is away, in the same bytes as for a port where nothing listens. The one
state for which the example does say a line is the bound: `live_question: the service's answer is over 1024 records or
8 MiB` (c15 with 1,025 records, c15c with an answer of 9,437,387 bytes), so the form for such a line is there.

A fourteenth state prints the same word for another cause altogether: with the daemon stopped between the Bind and
the Find (m02) the line is `{"results":[],"sources":[{"outcome":"unavailable","source":"memory"},{"outcome":
"unavailable","source":"host_records"}]}`, 250 ms after the service had answered `access` and `records` (254 bytes,
`all: true`). That one is in the finding `OUTSIDE-use-lost-memory-takes-the-live-results`.

Two kinds of faulty record get two different words: a record whose key holds 513 bytes is dropped alone and the word
is `partial` (c14), a record that lacks `text` makes the whole answer `unavailable` (c30). Neither is said.

**The command and its output**, one of the thirteen (c06), with the service's own log behind it:

```
$ XDG_DATA_HOME=$S/tip/data live_question 127.0.0.1:47206 ada ws-live 'harbor crane' $S/tip/build/payload/bin/eidnara-host gateway
{"results":[{"key":"mem_c925…","label":"inferred","revision":1,"source":"memory","text":"the harbor crane lifts forty tonnes","told":"content"}, … two more memories …],"sources":[{"freshness":"current","outcome":"complete","source":"memory"},{"outcome":"unavailable","source":"host_records"}]}
(standard error: the gateway's five log lines and `{"event":"input_ended"}`; no line of the example's)
status 0, 19 ms
the service: {"ask":"access","did":"answered","bytes":15} {"ask":"records","did":"raw","bytes":114}
```

The whole records: `~/research/outside/cases/c02-…txt` to `c30-…txt` (the state, the command, both streams, the
status, the time, the service's log), and under `outside/h459/cases/` on the branch
`eid-outside/eid-1/outside-h459-ergonomics` once it is pushed.

**Where it stands.** `crates/portable-conformance/examples/live_question.rs`, the function `ask` (lines 168 to 180):
`self.exchange(...).unwrap_or_default()` turns every error of the connection into an empty line, and
`Err(_) => Err(Coverage::Unavailable)` turns every line that is not the expected form into the same word. The test
`no_answer_a_part_and_no_match_are_told_apart_beside_the_same_memories`
(`crates/daemon/tests/portable_gateway/live_question.rs`) holds the silence: its rows expect `"said": []` beside
`unavailable`. So this is as the ticket built it and no defect of its code; it is what the engineer meets.

**What it does to the statement.** O3.4 asks that freshness be reported for each source. Where the live source gave
nothing, the report is one word without a cause, and the operator cannot tell a source that is down (wait, the
memories shown are all there is for now) from a source that answers and is misread by his own host (nothing will
change until he repairs it).

**What I would change.** Keep the word on standard output as it is, and say the cause in one line on standard
error, as the bound's line does, in fixed phrases that hold no text, key, query or handle, so the head comment's
rule for that stream stays: the connection was not taken; no whole line came within 5,000 ms; the connection ended
ahead of the line's end; the line is not the form of an answer to `access`, `records` or `record`. Four phrases
cover the thirteen states. A prototype with its tests is commit `cfaa9198cc` on the seat's branch (five phrases, since
a record of another key got one of its own); the request `OUTSIDE-use-prototype-phrases` holds it.
