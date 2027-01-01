# A passive monitor for the portable contract's client rules

A prototype of outside seat h527 (explore, fields; statement O1.6), cut from the default branch at `8b7de089e4`. It is
no part of a build of the product and stands outside the repository's workspace: run `cargo` from this directory.
`RESULTS.md` holds what it measured on 1 January 2027.

## The idea

The conformance suite holds a client by driving it: the program stands in a gateway's place, the suite writes each
step's line and judges the answer line that comes back (`ThroughProgram`; seat h461's timed tester plays the gateway
in the same way for the rules of time). Both judge what the program tells its caller. Neither judges what the program
writes to its gateway, and the page of `ThroughProgram` says so: "Nothing checks the request id the program uses
inside, and nothing reads or counts the lines it writes to its gateway: a program that forwards a request the contract
refuses, or writes a line more than its step asks, passes here." A host that is no filter, such as the examples
`reference_client`, `reference_writer`, `resumed_task` and `live_question`, or any real host, goes through no road of
the suite at all.

Other fields hold an implementation that they cannot drive by watching its wire. Paxson's `tcpanaly` (SIGCOMM 1997)
judged TCP implementations from packet traces alone. Protocol conformance work calls it passive testing, beside the
lower tester of ISO/IEC 9646. A kernel audits a program by its system calls (`strace`, seccomp, the audit log), and
runtime verification holds a recorded trace to rules. This prototype is that for the contract:

- `wiretap record <trace dir> -- <gateway program> [<argument>...]` stands in a gateway's place in front of the real
  gateway. It hands every byte on in both directions as it arrives, leaves the gateway's standard error to its caller,
  exits with the gateway's status, and writes each line of both directions with its time into one file for each
  gateway process. A host starts it where it starts its gateway; nothing of the host, the gateway or the suite changes.
- `wiretap check <trace dir>...` holds the recorded lines to each rule of the contract that a wire decides, and prints
  one row a rule: the instances it saw, so that a pass is not empty, and each line that broke the rule.

## The rules a wire decides

`R` rows are client rules, sentences that say what a client never does. `A` rows are rows of the table "The caller's
action for each word". Under the suite a program is driven by the suite's own lines, so there the `A` rows say what the
suite asked of the program and the `R` rows what the program did of its own.

| Rule | The sentence of `docs/portable-contract.md` |
| --- | --- |
| R1 line-decodes | Client rules: "It never writes a line over the line bound or a value out of its range"; held with the contract crate's own `decode_request` |
| R2 request-id-once | "A request id ... is never reused by a client within one gateway process; a client that reuses one is at fault, and the provider answers that request as any other" |
| R3 id-holds-no-named-value | "a client of version 2 builds no `request_id` from a value that these two sentences name": the handle, a query, the workspace id, a `write_id`, a write's key (held for a value of 8 bytes or more inside the id, or equal to it) |
| R4 gated-operation | Client rules: "It sends a field or an operation that a later build defines only where Bind's capabilities list it", with its sentences on `reach`, `end`, `write` and `capture`; and "a client sends a later field only where Bind listed its capability" for `candidates` |
| R5 version-offered | Client rules: "It takes a bound answer only where `version` is one of the versions its Bind offered. Otherwise ... the client ends that gateway" |
| R6 changed-followed-at-most-thrice | Client rules: "It follows `changed` at most three times for one Read of the caller's" |
| R7 write-again-unchanged | Write: "A caller chooses a `write_id` it will not choose twice by accident"; the row `unavailable`: "with the same `write_id`, form, pair and content"; the row `write_id_reused` |
| R8 handle-of-its-own-gateway | "A handle is valid in the gateway process that issued it and nowhere else"; "The old handle is gone with the old process" |
| A1 bind-first | the row `denied`: "Bind this gateway first if no Bind has bound it" |
| A2 no-resend-behind-a-final-word | the rows `denied` ("Do not resend"), `malformed_request` ("the same line is refused again"), `record_protected`, `unsupported_use`, and Bind's refusals that are not retryable |
| A3 resend-waits-for-the-answer | the row `unavailable`: "each once the earlier line has its answer or on a new gateway" |
| A4 one-reach | the rows `reached` ("Send no second `reach` on this binding") and `ended` ("Send no `reach` that names the source") |
| A5 bind-behind-unsupported-version | the row `unsupported_version`: "Bind again with a version from the answer's `versions` that the host supports, or stop" |

R7 and R8 join the traces of one directory, in the order of their start, as one host's gateways on one store. Under
the suite each case has a store of its own, so R7 of a suite's directory counts the suite's equal names across cases
and is no verdict there.

## What a wire does not decide

Of the 17 bullets of "Client rules", five are held here in whole or in part (the fifth, sixth, seventh, ninth and the
last sentence of the eleventh). Eight speak of what a client tells its caller or keeps, which no line to the gateway
shows: the answer under an id that is not pending, the answer that does not fit, the line over the bound that is
discarded, the client's own `unavailable` at the deadline and the grace, the lines delivered ahead of the end, the fit
of a `write`'s answer, what the host holds under an ended source, and the Read that is not answered from held content
(a Read that was not sent is not on the wire). The suite's roads for a client and h461's tester judge a filter by the
answers it writes, which is where these show. Two are permissions (a line occupies the gateway; the gateway may be
ended by closing its input). Two are seen
in part and not judged here: a `capture` sent again with its form unchanged, and the Read of a saved pair ahead of its
use by a task that started again (the Read is on the wire, the use is not). Beside these the wire cannot tell who
wrote a line, so the host's rule to forward no line of a tool caller's that it has not read is out of reach, and so are
the host's statements (`by`, the directory, the statement) and its duties of `host_references`.

## Running it

```sh
cargo build --locked --workspace              # from this directory; or with CARGO_TARGET_DIR of the checkout's build
cargo build --locked -p portable-conformance --examples    # from the repository's root: the reference programs

# A host against a real gateway, recorded. XDG_DATA_HOME names the data root of a running daemon.
mkdir -m 700 traces
reference_client ws-a lantern  wiretap record traces -- eidnara-host gateway
wiretap check --label my-host traces          # exit 0 where no rule was broken, 1 otherwise

# A client's program under the published cases, recorded between the program and its gateway.
suite-through <scratch dir> <label> scripted    -- client_filter wiretap record traces --
suite-through <scratch dir> <label> scripted-v2 -- env           wiretap record traces --
suite-through <scratch dir> <label> release     -- client_filter wiretap record traces --
H527_LAUNCHER=<a launcher with the test seeder> H527_PAYLOAD=<a development payload> \
  suite-through <scratch dir> <label> tip-v2 -- wiretap strict -- wiretap record traces --
```

`ThroughProgram` puts the gateway's command behind the program's own arguments, so `wiretap record <dir> --` as the
last of those arguments puts the relay between the program and its gateway with no change to the suite.
`./selftest.sh <wiretap> <scratch dir>` holds the checker to 14 planted hosts with counts worked by hand, and needs
no daemon. `suite-through` is seat h461's `suite-run` with version 2's cases added: it prints the suite's verdict through the
program beside the run at the interface.

`wiretap strict -- <gateway command>` is the writing side of a client by itself: it hands on only the lines that a
client may write and answers the others itself. It gives every published case its result on the scripted provider
and on the pinned build, and on a real build of the tip all but the three files that were not run there
(`RESULTS.md`, section 11).

`wiretap inject <fault> -- <gateway command>` is a client's fault on its gateway's side, for the measurement alone: it
stands between a client and its gateway, so that the two together are a client with one fault in what it writes, and
leaves the answers as the gateway gave them. `planted/host.sh` holds small hosts that are no filter, each with one
fault. `gateways/write-unavailable.sh` answers a `write` `unavailable` or not at all. `gateways/always-changed.sh` is a
scripted gateway that answers every Read `changed`, or binds a version that
was not offered, or refuses a version.

## Limits

- The relay is a process between the host and its gateway. A host that kills its gateway kills the relay, and the
  gateway then ends at the end of its input and not by the signal. A gateway that is started with a closed or odd
  standard error sees the caller's as it is.
- A trace holds handles, queries and memory text. `record` makes each file for its owner alone (mode 0600) and keeps
  256 bytes of a line over the line bound. The traces under `results/` are of scratch daemons and made-up text.
- Times are the relay's reads, not the client's hand-off and not the gateway's take-up. The checker counts an answer
  that came later than the deadline and the grace, and judges nothing by time.
- R3 is held by containment of a value of 8 bytes or more. An id built from a digest or a part of a value is not seen,
  and memory text is not compared.
- A mapped project is known to R7 by the spelling of its directory, so two spellings of one project are two memories
  to it. R7 and R8 take one directory of traces as one host on one store.
- A2 and A3 compare requests by every member but the request id. Two equal requests of two callers of one host read
  as one request sent twice.
- The checker reads version 1 and version 2 as the default branch stood at `8b7de089e4`.

## Three further commits on this branch, in the product's own crates

Each is a prototype for the lead to rule on; the monitor needs none of them.

- A failing test and a guard in `crates/portable-gateway/src/serve.rs`, for the one finding of the monitor where the
  provider can keep its own sentence: a request id that holds the query, the handle or a part's `id` goes into the
  gateway's log as sent. `RESULTS.md`, sections 6 and 7.
- `ThroughProgram::left` in `crates/portable-conformance`, with its test: the list that `ThroughClient` keeps of a
  client it holds, for a client that is a program. It lists what R1 lists, from inside the suite. `RESULTS.md`,
  section 12.
