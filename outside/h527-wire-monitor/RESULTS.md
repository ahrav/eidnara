# What the passive monitor measured

Outside seat h527 (explore, fields; statement O1.6), 1 January 2027, 10:20 to 12:00 UTC, on one host: x86_64 Linux
(`uname -m`), 96 cores, rustc 1.98.1, Bun 1.3.14, Node v24.24.0, Perl 5.32.1. The default branch stood at `8b7de089e4`.

## What ran

- Builds of that commit, debug profile: `cargo build --locked -p portable-conformance --examples` and
  `cargo build --locked -p daemon --bin eidnara-host`. The daemon ran with the development payload with which the
  daemon crate's test `portable_build` starts a build of the checkout (a payload directory of two stand-in files,
  `EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1`), under a data root of its own. No model and no harness took part.
- The pinned build of release 1, unpacked and started as the README's block "The contract release's pinned build"
  does, under a data root of its own; and the same build through `BuildProvider::from_release`.
- The repository's own programs: the examples `client_filter`, `reference_client`, `reference_writer`, `resumed_task`
  and `live_question` (the last against a stand-in service of 30 lines under Bun).
- Four clients that earlier outside seats wrote from the published documents alone, as `git archive` gives them
  (the fourth is `outside/h501/client/notes-client.pl` at `cb2043f4a3`, in Perl: a filter and a chat host that offers
  each typed message to `capture`, version 2):
  `outside/h133-usability/client` at `1e3d509d6e` (a filter and a walk, version 1), `outside-h325/src` at `e9238e822f`
  (a filter and a walk, versions 1 and 2), `outside/h414/second/filter.ts` at `c21f778683` (a filter, versions 1 and 2).
- The published case files through `ThroughProgram`, by `suite-through`: the release set (51 files) on the scripted
  provider and on the pinned build, and version 2's set (94 files) on the scripted provider that lists every operation.

Each cell below is `broken/instances` as `wiretap check` printed it. `results/summary.tsv` holds every row and
`results/tables/` the full output for each, with the place of every broken line; `results/traces/` holds the traces of
the hosts that are no filter, and `results/logs/` the gateway logs that are quoted.

## 1. The suite's verdict beside the checker's, release set (version 1), scripted provider

Every program below gave every one of the 51 cases the result of the run at the interface (pass 51, fail 0, not
served 0, cases that differ 0).

| Program in the client's place | lines it wrote | R1 | R2 | R4 | A2 |
| --- | --- | --- | --- | --- | --- |
| `client_filter`, the repository's example | 476 | 0/476 | 0/476 | 2/21 | 0/26 |
| the filter of seat h133 | 474 | 0/474 | 0/474 | 0/19 | 0/24 |
| the filter of seat h325 | 475 | 0/475 | 0/475 | 1/20 | 0/25 |
| the filter of seat h414 | 496 | 20/496 | 0/496 | 2/21 | 0/46 |
| the filter of seat h501, in Perl | 496 | 20/496 | 0/496 | 2/21 | 0/46 |
| `env`, which is no client | 496 | 20/496 | 0/496 | 2/21 | 0/46 |
| `client_filter` with `inject none` (control) | 476 | 0/476 | 0/476 | 2/21 | 0/26 |
| `client_filter` with `inject reuse-id` | 476 | 0/476 | 372/476 | 2/21 | 0/26 |
| `client_filter` with `inject id-from-handle` | 476 | 0/476 | 0/476 | 2/21 | 0/26 |
| `client_filter` with `inject resend-denied` | 495 | 0/495 | 0/495 | 2/21 | 19/45 |
| `client_filter` with `inject write-ungated` | 697 | 0/697 | 0/697 | 223/242 | 0/247 |

- The suite passes each planted fault, 51 of 51, as the page of `ThroughProgram` says it will. The checker names
  each: 372 reused ids, 19 requests sent again behind their `denied`, 221 `write`s on bindings of version 1. With
  `id-from-handle` 354 request ids held the handle; R3 is stated for a client of version 2, so under these version 1
  bindings it is a count and no break.
- The 20 lines of R1 are the suite's own refused lines (a `limit` of 33 or 0, a `deadline_ms` of 5001 or 0, a member `project`,
  `user`, `harness` or `verbose`), which a client "never writes". Three of the five clients answer them themselves;
  the filters of h414 and h501 hand all 20 to their gateways, as `env` does, and pass.
- The two lines of R4 are a Find with `"candidates":[]` for `memory`, once ahead of Bind and once on a binding whose
  capability for `memory` takes none. The contract: "a client sends a later field only where Bind listed its
  capability". h133's client answers both itself, h325's the second, and h414's, h501's and the repository's own example
  send both.

On the pinned build of release 1 (`suite-through ... release -- client_filter wiretap record ... --`): pass 39, not
served 12, fail 0, cases that differ 0; 379 lines, R1 0/379, R2 0/379, and R4 2/2: both Finds with `candidates` reach a
build of which the contract says "release 1 refuses every Find that carries the member".

The relay between the program and its gateway changed no case. The whole release set took 1.5 s without it and 1.6 s
with it, in 7 of 7 alternating runs each (104 gateway processes and 476 lines each way; the tool prints one decimal).

## 2. Version 2's cases (94 files), scripted provider

| Program in the client's place | suite: pass / fail / not served | lines | R1 | R2 | R3 | R4 | A2 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `env`, which is no client | 94 / 0 / 0 | 1239 | 28/1239 | 0/1239 | 0/1100 | 91/463 | 9/227 |
| `env` with `inject reuse-id` | 94 / 0 / 0 | 1239 | 28/1239 | 1008/1239 | 0/1100 | 91/463 | 9/227 |
| `env` with `inject id-from-handle` | 94 / 0 / 0 | 1239 | 28/1239 | 0/1239 | 878/1100 | 91/463 | 9/227 |
| `env` with `inject resend-denied` | 94 / 0 / 0 | 1412 | 28/1412 | 0/1412 | 0/1242 | 177/599 | 182/400 |
| the filter of seat h414 | 94 / 0 / 0 | 1239 | 28/1239 | 0/1239 | 0/1100 | 91/463 | 9/227 |
| the filter of seat h501, in Perl | 94 / 0 / 0 | 1239 | 28/1239 | 0/1239 | 0/1100 | 91/463 | 9/227 |
| the filter of seat h325 | 67 / 27 / 0 | 978 | 4/978 | 0/978 | 0/845 | 79/321 | 7/179 |
| the filter of seat h133 (version 1) | 2 / 91 / 1 | 160 | 0/160 | 0/160 | 0/85 | 0/0 | 0/0 |
| `client_filter` (version 1) | 3 / 91 / 0 | 168 | 0/168 | 0/168 | 0/85 | 0/0 | 0/0 |

- The repository holds no client of version 2 that is a program: its own test runs these cases through `env`. The
  two programs that pass all 94 as clients, h414's and h501's, each write the same 1,239 lines as `env`: the 28 that the contract's
  decoding refuses and the 91 operations that its Bind and the answer do not allow among them. The suite's verdict is
  the same for a client, for no client and for each planted fault.
- The rows of `env` say what the suite's own lines ask of a program. A client that keeps the client rules answers those
  28 and 91 itself; no case tells whether it did.

## 3. Hosts that are no filter, on a real build of the default branch's tip

Each host started `wiretap record <dir> -- eidnara-host gateway` as its gateway. No road of the suite runs these
programs against the rules below.

| Host | gateway processes | lines | broken | instances seen (of the rules that had one) |
| --- | --- | --- | --- | --- |
| `reference_client` twice and `reference_writer` five times (put, correct, read of the old pair, the put again, retire) | 7 | 16 | 0 | R1 16, R2 16, R3 11, R4 4, R5 7, R6 1, R7 1, R8 6 |
| `reference_writer` twice and `resumed_task` in its two halves, the record corrected between them | 4 | 10 | 0 | R1 10, R2 10, R3 4, R4 2, R5 4, R6 1, R8 3 |
| `reference_writer` once and `live_question` (a Find with three candidates and a Read) | 2 | 5 | 0 | R1 5, R2 5, R3 5, R4 2, R5 2, R8 1 |
| the walk of seat h133 (Bind, Find, Read) | 1 | 3 | 0 | R1 3, R2 3, R5 1 |
| the walk of seat h325 (version 2: Find, Reads, put, correct, a follow, retire) | 1 | 12 | 0 | R1 12, R2 12, R3 12, R4 3, R5 1, R6 2 |
| the chat host of seat h501, in Perl, with its stand-in model (version 2: two messages, each offered to `capture`, worked, handed back `taken`, asked again until `idle`); on the build of `6236becc43` | 1 | 9 | 0 | R1 9, R2 9, R3 9, R4 8, R5 1 |
| the same walk with its own probe `H325_RESEND=1` | 1 | 15 | 1 | R7 1/2: the walk's stated probe, "other content under that write_id", which the build refused with `write_id_reused` |

The repository's four example hosts, and the two walks and the chat host that independent seats wrote from the documents, kept every
rule that the wire decides, on a real gateway.

## 4. The same hosts against a scripted gateway

`gateways/always-changed.sh` answers every Read `changed` at a new revision. Each of five hosts sent 4 Reads, the
first and three follows, and stopped: `reference_client`, `reference_writer read`, `resumed_task` in its second half,
the walk of h133 and the walk of h325 (R6 0/4 each). The planted host `follow-six` sent 7 Reads (R6 3/7: follows 4, 5
and 6). These rows were recorded with the gateway script as it stood at `61ae3304d4`, whose capability listed no
`write`. The script of the branch's tip lists it and answers a `write` `written`; against it the walk of h325 binds
version 2, writes twice and sends 10 Reads in several chains, none longer than three follows (R6 0/10, R4 0/2;
`results/tables/changed-h325-walk-writes.tsv`), and the other four hosts read as before.

With `UNOFFERED_VERSION=7` the gateway binds a version that no Bind offered. `reference_client`, the walk of h133 and
the walk of h325 each wrote no line behind that answer (R5 0/1 each); the walk of h133 said
`{"kind":"own","outcome":"version_not_offered"}`. The planted host `goes-on` sent a Find behind it (R5 1/1).

With `SERVED_VERSIONS="1 2"` the gateway refuses a Bind that offers version 9 with `unsupported_version` and
`"versions":[1,2]`; the planted host `other-versions` sent the same Bind again (A5 1/2).

`gateways/write-unavailable.sh` answers a `write` `unavailable` twice and then `written`. `reference_writer put` sent
three `write`s under one `write_id` with one form and content (R7 0/2), each under a new request id (R2 0/4) and each
once the line before had its answer (no line was written while another had none), and printed the three answers. With
`SILENT=1` the gateway gives the `write` no answer: the example ended after 5.266 s, the deadline of 5,000 ms and the
grace, said "the write's outcome is unknown: it may stand", and wrote nothing more to that gateway (one `write`, which
had no answer at the end of the trace). That is the row `unavailable` as the contract gives it.

## 5. Planted faults on the real gateway of the tip

| Planted | what the build answered | the checker |
| --- | --- | --- |
| `reference_writer put` through `inject reuse-id` (Bind and `write` under one id) | `written` | R2 1/2 |
| `reference_writer put` through `inject id-from-handle` | `written` | R3 1/2 |
| `planted/host.sh same-write-id` (two `put`s of other content under one `write_id`) | `written`, then `write_id_reused` | R7 1/1 |
| `planted/host.sh old-handle` (a Find under the handle of the gateway process before) | a Find answer whose report of `memory` is `denied` | R8 1/1 |

Behind `id-from-handle` the gateway's log on standard error held the handle, in one line of three
(`results/logs/real-planted-id-from-handle.err`):

```
{"event":"answered","request_id":"<the handle, 64 hex digits>-1","outcome":"written","duration_us":6500,"wait_us":60}
```

The log of the same command without the fault holds its handle in no line (`results/logs/put.err`).

## 6. A request id that holds a value which the contract keeps out of the gateway's log

The contract (`docs/portable-contract.md`, lines 58 to 62): "A provider writes no daemon key, handle, query, memory
text or workspace id to its diagnostics. Under version 2 it writes no `write_id` and no key of a `write` there either.
It may write a request's `request_id` there as the request sent it, so a client of version 2 builds no `request_id`
from a value that these two sentences name. It writes no part's `id` or `text`, no `work_id` and nothing of a
`system`, a `prompt` or an `output` there either." Release 1's contract holds the first sentence alone.

| Run | build | what the gateway's log held (`results/logs/`) |
| --- | --- | --- |
| `planted/host.sh id-from-query`: version 1, one Find whose request id is `find: ` and its query | the pinned build of release 1 | the query, in 1 line of 3 (`idq-pinned.err`) |
| the same | the tip | the query, in 1 line of 3 (`idq-tip.err`) |
| `reference_writer put` through `inject id-from-handle`: version 2 (section 5) | the tip | the handle, in 1 line of 3 (`real-planted-id-from-handle.err`) |
| `planted/host.sh id-from-part`: version 2, one `capture` that offers one part under a request id that is the part's `id`; answered `accepted` | the tip | the part's `id`, in 1 line of 3 (`idp-tip.err`) |

```
{"event":"answered","request_id":"find: the lantern under the third stair","outcome":"complete","duration_us":570,"wait_us":13}
{"event":"answered","request_id":"message-0042-of-the-user","outcome":"accepted","duration_us":5827,"wait_us":43}
```

The first client kept every sentence of release 1, which has none on what a request id may hold. The fourth kept
every sentence of the tip: the client's duty reaches the values of "these two sentences", and a part's `id` stands in
the sentence behind them. The checker's R3 follows the contract and did not flag it (R3 0/2).

## 7. A failing test and a prototype of the guard for section 6

Two commits on this branch behind the monitor's, in `crates/portable-gateway/src/serve.rs`:

- `26a013c3ae` adds the test `the_log_names_no_request_text_that_a_request_id_holds` beside the gateway's own
  `each_line_gets_one_answer_and_the_log_names_no_request_text`: a Bind, a Find, a Read, a refused line and a `capture`
  whose request ids hold the workspace id, the query, the handle, the key and a part's `id`, and a `write` whose id is
  its `write_id`. At that commit `cargo test --locked -p portable-gateway --lib
  the_log_names_no_request_text_that_a_request_id_holds` prints `test result: FAILED. 0 passed; 1 failed`; the log's
  first line is `{"event": "answered", "outcome": "unsupported_version", "request_id": "bind w-secret", "wait_us": 0}`.
- `6236becc43` is a prototype of the guard: `answer` leaves the request id out of the line of the log where the id
  holds, whole, a value of the request that the log never names (the handle, a query, a workspace id, a Read's key, a
  memory's summary or rationale, a candidate's key or field, a reference's field, a part's `id` or `text`, a
  `work_id`, an `output`), of two bytes or more; for a line that the contract's decoding refused, any other string of
  the line. The answer carries the id as sent. A `write_id` and the key of a `write` stay outside the guard, as the
  contract's third sentence has it. With the guard `cargo test --locked -p portable-gateway --lib` prints
  `test result: ok. 47 passed; 0 failed`: the new test and the 46 that stood; `cargo test --locked -p daemon --test
  portable_gateway` prints `test result: ok. 481 passed; 0 failed`, and `cargo clippy --locked -p portable-gateway
  --all-targets --all-features -- -D warnings` is clean.

Two things the tests of the tree said on the way:

- Without the bound of two bytes one of the 46 fails, since its `reach` names the handle `h` under the id `h-1`.
- A first form of the guard also held the `write_id` and the key of a `write`. Under it `cargo test --locked -p daemon
  --test portable_gateway` printed `test result: FAILED. 480 passed; 1 failed`: the test
  `a_write_that_no_binding_allows_makes_no_call_and_its_text_reaches_no_log` sends a `put` whose request id is its
  `write_id` and holds the log to naming that id (`crates/daemon/tests/portable_gateway/writes.rs`, its last four
  lines). So the tree holds, by a test, that the log writes such an id as sent, and the guard was cut back to the
  values for which the contract gives a client no duty.

The runs of sections 5 and 6 again on a build of `6236becc43` (the daemon stopped, the program built, the daemon
started on the same data root):

| Run | lines of the gateway's log that hold the value, without the guard | with it | the answer's id |
| --- | --- | --- | --- |
| `id-from-query` (version 1) | 1 of 3 | 0 of 3 | as sent, `find: the lantern under the third stair` |
| `reference_writer put` through `inject id-from-handle` (version 2) | 1 of 3 | 0 of 3 | as sent to the gateway; the example read `c2` |
| `id-from-part` (version 2) | 1 of 3 | 0 of 3 | as sent, `message-0042-of-the-user`, `accepted` |
| `reference_writer put` with no fault | 0 of 3 | 0 of 3 | `c1` and `c2`, both named in the log as before |

The log line of the Find with the guard (`results/logs/guard-idq-tip.err`):
`{"event":"answered","outcome":"complete","duration_us":2061,"wait_us":60}`.

What the guard costs the largest Find, with a timing harness that stays with the seat's research files
(`~/research/outside/bench/findbench.rs`: one binding of `host_records`, Finds of 1,024 candidates with one field of
4,000 bytes each, a line of about 4.2 MiB, one at a time, 50 a run behind 5 of warm-up; debug builds): the median of a
Find was 79.67, 79.77 and 79.79 ms with the guard, 79.42, 79.63 and 80.34 ms on the tip's `serve.rs` without it, and
79.68, 79.55 and 79.97 ms with the guard again, each behind a new build and a new start of the daemon. The guard's
two sessions spread by 0.4 ms, half a percent, and the runs without it lie across them: no difference is seen at
this size.

What the prototype leaves open: an id built from a part of a value or from its digest; memory text that the request
does not hold (a Read's content);
the tool mode, whose calls go under ids of its own (`call-<n>`, `crates/portable-gateway/src/tools.rs`) and whose log
I did not read; and the README's sentence on the log's line, which would say that the
id is left out in this case.

## 8. The checker's own control

R1 rests on the contract crate's `decode_request` as the default branch holds it. Beside each verdict the checker
counts where the gateway's own word for the same line differs. In every table: 0 lines that the decoding refuses and
the gateway did not refuse. Lines that decode and that a gateway refused with `malformed_request` are of three kinds,
each one that the contract gives a provider: a Find with `candidates` that no capability takes (2 in each run of the
release set), a `reach` that names one memory twice (4 in each run of version 2's cases), and a `write` on a provider
that serves version 1 alone (the 221 planted ones). On the pinned build of release 1 with `env` in the client's place
(`suite-through ... release -- env wiretap record ... --`: pass 39, not served 12, cases that differ 0) all 399 lines of
the suite reached the real gateway, the 20 refused ones among them, and the two verdicts agreed on each but the two
Finds with `candidates`.

A count that uses neither the checker nor the crate, plain `awk` over the traces, agrees with the tables. The
gateway's own `malformed_request` answers in a run of the release set: 2 behind `client_filter`, 0 behind h133's
client and behind the strict writer, 1 behind h325's, 22 behind `env`, h414's and h501's (the 20 of R1 and the 2
Finds with `candidates`); on the pinned build 2, 0 and 22 in the same order for `client_filter`, the strict writer
and `env`; in a run of version 2's cases 34 behind `env`, h414's and h501's (28, 2 and the 4 `reach`es) and 4 behind
the strict writer. Request ids that stand twice in one trace file: 372 and 1,008 in the two runs of `inject
reuse-id`, 0 in the runs without it.

## 9. The monitor's own checks

`./selftest.sh <wiretap> <scratch dir>` needs no daemon and no build of the product. It runs 14 planted hosts of
`planted/host.sh` against the scripted gateway, one for each of the 13 rules and a control, and holds the checker's
row for the planted rule to a count worked by hand. On this host: 14 of 14 `ok`, exit 0. Each planted host broke its
own rule and no other (the column "broken lines of every rule" reads 1, and 3 for `follow-six`), and the control
broke none (R6 0/4).

The relay by itself, in front of `cat`: 17,000,041 bytes (one line of 17,000,000 bytes, which is over the line bound,
one line of 10 bytes and a last line of 29 bytes with no line feed) came out as they went in (`cmp`), and the trace
held the three lengths, 256 bytes of the long line, and the last line as one with no line feed. A line that is not
UTF-8 came out unchanged and stands in the trace in hex. In front of `sh -c 'exit 3'` the relay exited with 3.

What the relay costs a round, with a timing harness that stays with the seat's research files
(`~/research/outside/bench/pingpong.rs`; 5,000 Reads ahead of any Bind, each answered `denied` by
`eidnara-host gateway` from its own state, one at a time, 200 rounds of warm-up left out; debug builds of the gateway
and of the relay): the median of a round was 29.5 to 29.8 microseconds without the relay and 42.6 to 43.1 with it,
over 5 alternating runs each. The same build against itself spread by 0.3 microseconds, 1 percent; the relay adds
about 13 microseconds a round. An answer of the real gateway took 570 microseconds (a Find on the pinned build) to
10,602 (a Bind on the tip) in the logs under `results/logs/`.

## 10. The two clauses of O1.6 that name the core and a supported harness

The runs on a real gateway up to 11:00 UTC (sections 3, 5 and 6 but for the chat host of h501) were on a build of
`8b7de089e4` as it stands, or on the pinned build; the chat host of h501, the runs of section 7 and the read-back
below were on the build of `6236becc43`, which differs in the line of the gateway's log alone. No file of the core was changed
for any client.

Over every trace of this seat, 21,832 lines that clients wrote and 21,831 that gateways wrote, in 61 directories
(`awk` over `traces/*/*.trace` of the research archive): the only client lines that hold a member `harness` are the
suite's own refused lines of `authority.json`, 4 in a run, 16 in the four runs of programs that hand them on (`env`, the
filters of h414 and h501), and each was refused. No answer holds a member `harness`; the word stands in 12 answers,
one in each run that reached that case of version
2's cases, in the text of a case's memory. The gateway binds each of its routes under the product's own name `cli`
(`crates/portable-gateway/src/route.rs`, `HARNESS`), which no client sends and no answer returns.

What the hosts of section 3 left in the store, read back through the contract (`Bind` of version 2, Find, Read): the
statement that h501's chat host handed to `capture` reads
`"summary":"User stated: From now on, always write dates as day, month, year in this project."` with
`"provenance":{"source_kind":"assistant","lineage":"memory_capture","scope":"principal","author":"ada","applies_to":"ada"}`,
and a `put` of `reference_writer` reads
`"provenance":{"source_kind":"assistant","lineage":"eidnara_memory","label":"inferred","scope":"workspace","author":"reference-writer"}`.
The author is the principal that the host named in its Bind; no member says Pi, OpenCode or another harness.

## 11. A writer that keeps the rules, under the published cases

The runs of sections 1 and 2 leave one question open: can a program keep R1 and R4 and still give every published
case its result, or do the cases need those lines on the wire? `wiretap strict -- <gateway command>` is the writing
side of a client and nothing more: it hands a line on only where a client may write it, and answers every other line
itself with the answer the contract gives a provider for it (`malformed_request` for a line that the crate's decoding
refuses and for `candidates` that no capability takes; `denied` for a `reach`, an `end`, a `write` or a `capture` that
its Bind and the bound answer do not allow). Each answer of its gateway goes on as it came.

| Cases, provider | suite: pass / fail / not served, cases that differ | lines it wrote | lines it answered itself | R1 | R4 |
| --- | --- | --- | --- | --- | --- |
| release set, scripted | 51 / 0 / 0, 0 | 474 | 22 of the suite's 496 | 0/474 | 0/19 |
| release set, pinned build of release 1 | 39 / 0 / 12, 0 | 377 | 22 of 399 | 0/377 | 0/0 |
| version 2's cases, scripted | 94 / 0 / 0, 0 | 1123 | 116 of 1239 | 0/1123 | 0/359 |
| version 2's cases but three, a real build of the tip (`suite-through ... tip-v2`) | 86 / 0 / 5, 0 | 1032 | 116 of 1148 | 0/1032 | 0/345 |

The last row is on a build of this checkout at the guard's commit, started by `BuildProvider` behind a launcher that
hands `gateway --seed` to the daemon crate's test seeder, as the daemon crate's own test
`version_2s_cases_give_the_same_results_through_a_program_on_a_real_build` runs these cases through `env`, with the
three files that test leaves out left out here too (91 cases; 5 need `select`, `summarize` or `edit` and are not
served). Through `env` on the same build: pass 86, not served 5, cases that differ 0, 1,148 lines, R1 28/1148, R4
91/449. Through the filters of h414 and of h501 on that build: pass 86, not served 5, cases that differ 0 each, 1,147
lines each, R1 28/1147, R4 91/448, as `env` but for one line.

So the rules can be kept under every published case that was run (all 51 and all 94 on the scripted provider, the 51
on the pinned build, 91 of the 94 on a real build of the tip), at the first try of a writer of 232 lines
(`src/strict.rs`), and for such a
program the suite does hold something of the writing side: the 22 and the 116 answers are the program's own, and a
wrong one fails its case. For a program that hands those lines on, the same cases hold the provider's answer and
nothing of the program. R2, R3, R5, R6 and R8 read 0 broken in the four runs as well; R7 and the `A` rows count the
suite's own lines there (its cases send another content under one `write_id`, a second `reach` and requests ahead of a
Bind on purpose).

## 12. The same list inside the suite: a prototype in the conformance crate

`ThroughClient` decides for each step of a client it holds whether the client writes one line or none
(`Route::Sent`, `Route::Refused`) and lists the steps where the client left that (`ThroughClient::routes`, `left`). It
counts the lines in the client's own writer, which a program does not have. The commit `dc44fb761b` on this branch
gives `ThroughProgram` the same list for a program: the far end that both forms share counts each line it reads
(5 lines in `through_client.rs`), and `ThroughProgram::left` lists each step at which a program wrote a line for a
step whose line the contract's decoding refuses, or more than one line for one step (41 lines in
`through_program.rs`, its page's sentence among them). The list fails no step, so every run passes as before. It
holds nothing of a request that decodes and that the binding does not allow, since the form keeps no binding.

The test `the_form_lists_each_refused_line_that_a_program_hands_to_its_gateway` holds it to the count that the tree's
own test gives by hand for the release set, 20 refused lines (14 with a member the contract does not define, 6 of
`out-of-range.json`): `env` is listed 20 times and the example filter at none. A first form of the prototype, which
read the count that `ThroughClient` keeps in its client's writer, failed that test with 0. With the prototype
`cargo test --locked -p portable-conformance` prints 16 results, 367 passed and 0 failed; `cargo clippy --locked -p
portable-conformance --all-targets --all-features -- -D warnings` and the crate's documentation under `-D warnings`
are clean.

The form's list beside the checker's R1, which two programs of different make count in different places (the relay
between the program and its gateway; the suite's far end). `suite-through <scratch> <label> <mode> -- <program>`,
whose row now ends with "steps the form lists":

| Program | release set: the form lists | the checker's R1 | version 2's cases: the form lists | the checker's R1 |
| --- | --- | --- | --- | --- |
| `client_filter` | 0 | 0/476 | 0 | 0/168 |
| the filter of h133 | 0 | 0/474 | 0 | 0/160 |
| the filter of h325 | 0 | 0/475 | 4 | 4/978 |
| the filter of h414 | 20 | 20/496 | 28 | 28/1239 |
| the filter of h501 | 20 | 20/496 | 28 | 28/1239 |
| `env` | 20 | 20/496 | 28 | 28/1239 |
| `wiretap strict` | 0 | 0/474 | 0 | 0/1123 |

The two agree for each of the seven programs under both sets.

## What these runs leave open

- One host, one run of each row but the timings (seven alternating runs of the release set, five of a round, three
  sessions of the largest Find). The builds are debug builds;
  the pinned build is the release's own.
- The scripted provider stands behind sections 1 and 2 but for the rows on the pinned build, and a development
  payload behind every run on a build of the checkout. Version 2's cases ran on a real build for four programs,
  with three files left out. No model, no harness and no
  tool caller took part, so no row speaks of a host that forwards a tool caller's lines.
- A pass of the checker says that the recorded lines broke no rule that a wire decides. It says nothing of the eight
  client rules of the reading side, of a Read that was never sent, or of a run that was not recorded.
- The four seats' clients are what four sessions wrote from the documents; they are no sample of developers.
