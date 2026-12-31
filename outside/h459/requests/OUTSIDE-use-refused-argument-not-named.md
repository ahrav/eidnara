OUTSIDE use: seven refused arguments of the example name no argument, and four of them point at a log that holds nothing of them

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h459 (use, ergonomics, for the source's statement O3.4), x86_64, 17:08 to 17:10 UTC on 31 December. Build: the
default branch at `d515c65a30`; daemon and gateway by `cargo build --release -p daemon --bin eidnara-host --locked`,
the example by `cargo build -p portable-conformance --example live_question`; the seat's own service on 127.0.0.1,
up in every case. `$S` is the seat's scratch directory `/data/tsw/tmp/h459.IC7pb3`. Each case ran once.

**What I saw.** The example takes five arguments and more for the gateway. Seven values that it refuses end with one
of two answers, and neither says which argument was refused or by which rule.

| case | the argument | what the example says, whole | status | the gateway's log in that run |
| --- | --- | --- | --- | --- |
| a01 | the service at `localhost:47401` | `usage: live_question <service address> <person> <workspace> <query> <gateway program> [<gateway argument>...]` | 2 | none, no gateway was started |
| a02 | the service at `http://127.0.0.1:47402` | the same usage line | 2 | none |
| a03 | the service at `127.0.0.1`, no port | the same usage line | 2 | none |
| a06 | the person `""` | `live_question: the Bind was refused; see the gateway's log` | 1 | `{"event":"input_ended"}` alone |
| a12 | the workspace `""` | `live_question: the Bind was refused; see the gateway's log` | 1 | `{"event":"input_ended"}` alone |
| a13 | a person of 257 bytes | `live_question: the Bind was refused; see the gateway's log` | 1 | `{"event":"input_ended"}` alone |
| a14 | a query of 4,097 bytes | `live_question: the Find was not served; see the gateway's log` | 1 | the Bind's `bound` line and `{"event":"input_ended"}`; no line of a Find |

1. **The address (a01 to a03).** The usage line names the argument `<service address>` and nothing of its form. The
   form, `<ip>:<port>`, stands in the head comment of the source file alone. An engineer on his own machine types
   `localhost:` and a port, gets the usage line that he has just followed word for word, and is told nothing of
   which of his five arguments it is about. All five were there.
2. **"see the gateway's log" (a06, a12, a13, a14).** The log is the gateway's standard error, which the example
   passes through to its own, so it is on the screen above the phrase; and for these four it holds no line of the
   refused request, since the contract crate's client refuses the value itself and writes nothing to the gateway.
   The head comment says so in its last sentence ("It says nothing of a value that the client refuses itself"), and
   the phrase sends the engineer there all the same. Nothing that he can read names the person, the workspace or the
   query as the cause, or the bound (1 to 256 bytes for the two names, 4,096 bytes for the query, by
   `NAME_BYTES` and `MAX_QUERY_BYTES` of `crates/portable-contract/src/lib.rs`).
3. **The service is asked first.** In a06, a12, a13 and a14 the service had been asked before the refusal: `access`
   in each, and `records` too in a12 and a14 (the service's log: 1, 2, 1 and 2 requests). So for an argument that the
   host could have refused from its own bounds, the service was asked about a person and gave her records for
   nothing. The same holds for a gateway of the wrong build (the walk's step W4: the pinned build refused the Bind
   with `unsupported_version` after the service had given `access` and `records`, 254 bytes) and for a daemon that is
   stopped (m01).

For contrast, where the gateway itself refuses or cannot serve, its log line does carry the cause, and the phrase
then reads well: `"outcome":"unsupported_version"` under the pinned build (W4), `"outcome":"daemon_unreachable",
"cause":"another_build"` with the tip's gateway beside the pinned daemon (W5), `"cause":"discovery_failed"` beside a
stopped daemon (m01) or a data root with none (a11).

**The commands and their output**, two of the seven:

```
$ XDG_DATA_HOME=$S/tip/data live_question localhost:47401 ada ws-live 'harbor crane' $S/tip/build/payload/bin/eidnara-host gateway
usage: live_question <service address> <person> <workspace> <query> <gateway program> [<gateway argument>...]
status 2, 3 ms

$ XDG_DATA_HOME=$S/tip/data live_question 127.0.0.1:47406 '' ws-live 'harbor crane' $S/tip/build/payload/bin/eidnara-host gateway
{"event":"input_ended"}
live_question: the Bind was refused; see the gateway's log
status 1, 11 ms            (the service's log: {"ask":"access","person":"","did":"answered","bytes":9})
```

The whole records: `~/research/outside/cases/a01-…txt` to `a14-…txt`, and `~/research/outside/walk/w4-pin.*`.

**Where it stands.** `crates/portable-conformance/examples/live_question.rs`: `Question::of` (lines 126 to 138)
returns `None` for an address that `SocketAddr` does not parse, as for a missing argument, and `main` prints the one
usage line for both; `bound` (line 221) and `answered` (line 264) give the two phrases for every refusal, the
client's own among them; `run` (lines 140 to 166) asks the service ahead of `bound`.

**What I would change.** (1) Let the usage line say the form, `<ip>:<port> of the service`, or say in a second line
which argument was not taken. (2) Where the refusal is `malformed_request` and the gateway wrote no line for the
request, say that the client refused the value by the contract's bounds, and for which of the three values the
example passes in; the bounds are constants of the contract crate, so the example can hold the three arguments to
them ahead of any request and name the one. (3) Bind ahead of the first request to the service, or check the three
values first, so that a run that can serve nothing asks the service nothing.

**Added at 18:19 UTC.** The order in which the service is asked ahead of the gateway is ticket #2602's own (its
steps 1 to 3: `access`, `records`, then "Start the gateway, bind"). The seat's prototype (`cfaa9198cc`) keeps that
order and takes the first two changes: it holds the three values to the contract's bounds ahead of any request,
names the one that is out, and ends with 2. The third change, the Bind ahead of the service, is not in it.
