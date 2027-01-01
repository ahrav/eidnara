# What the passive monitor measured

Outside seat h527 (explore, fields; statement O1.6), 1 January 2027, 10:20 to 10:45 UTC, on one host: x86_64 Linux
(`uname -m`), 96 cores, rustc 1.98.1, Bun 1.3.14, Node v24.24.0. The default branch stood at `8b7de089e4`.

## What ran

- Builds of that commit, debug profile: `cargo build --locked -p portable-conformance --examples` and
  `cargo build --locked -p daemon --bin eidnara-host`. The daemon ran with the development payload with which the
  daemon crate's test `portable_build` starts a build of the checkout (a payload directory of two stand-in files,
  `EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1`), under a data root of its own. No model and no harness took part.
- The pinned build of release 1, unpacked and started as the README's block "The contract release's pinned build"
  does, under a data root of its own; and the same build through `BuildProvider::from_release`.
- The repository's own programs: the examples `client_filter`, `reference_client`, `reference_writer`, `resumed_task`
  and `live_question` (the last against a stand-in service of 30 lines under Bun).
- Three clients that earlier outside seats wrote from the published documents alone, as `git archive` gives them:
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
  `user`, `harness` or `verbose`), which a client "never writes". Three of the four clients answer them themselves;
  h414's filter hands all 20 to its gateway, as `env` does, and passes.
- The two lines of R4 are a Find with `"candidates":[]` for `memory`, once ahead of Bind and once on a binding whose
  capability for `memory` takes none. The contract: "a client sends a later field only where Bind listed its
  capability". h133's client answers both itself, h325's the second, and the repository's own example sends both.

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
| the filter of seat h325 | 67 / 27 / 0 | 978 | 4/978 | 0/978 | 0/845 | 79/321 | 7/179 |
| the filter of seat h133 (version 1) | 2 / 91 / 1 | 160 | 0/160 | 0/160 | 0/85 | 0/0 | 0/0 |
| `client_filter` (version 1) | 3 / 91 / 0 | 168 | 0/168 | 0/168 | 0/85 | 0/0 | 0/0 |

- The repository holds no client of version 2 that is a program: its own test runs these cases through `env`. The
  one program that passes all 94 as a client, h414's, writes the same 1,239 lines as `env`: the 28 that the contract's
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
| the same walk with its own probe `H325_RESEND=1` | 1 | 15 | 1 | R7 1/2: the walk's stated probe, "other content under that write_id", which the build refused with `write_id_reused` |

The repository's five example programs and the two walks that independent seats wrote from the documents kept every
rule that the wire decides, on a real gateway.

## 4. The same hosts against a scripted gateway

`gateways/always-changed.sh` answers every Read `changed` at a new revision. Each of five hosts sent 4 Reads, the
first and three follows, and stopped: `reference_client`, `reference_writer read`, `resumed_task` in its second half,
the walk of h133 and the walk of h325 (R6 0/4 each). The planted host `follow-six` sent 7 Reads (R6 3/7: follows 4, 5
and 6).

With `UNOFFERED_VERSION=7` the gateway binds a version that no Bind offered. `reference_client`, the walk of h133 and
the walk of h325 each wrote no line behind that answer (R5 0/1 each); the walk of h133 said
`{"kind":"own","outcome":"version_not_offered"}`. The planted host `goes-on` sent a Find behind it (R5 1/1).

With `SERVED_VERSIONS="1 2"` the gateway refuses a Bind that offers version 9 with `unsupported_version` and
`"versions":[1,2]`; the planted host `other-versions` sent the same Bind again (A5 1/2).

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

## 6. A request id that holds the query, on the pinned build of release 1 and on the tip

`planted/host.sh id-from-query` binds version 1 and sends one Find whose request id is `find: ` and its query, as a
client does that names each request for its own log. Release 1's contract holds no sentence against it. On each build
the gateway's log held the query's words in one line (`results/logs/idq-pinned.err`, `results/logs/idq-tip.err`):

```
{"event":"answered","request_id":"find: the lantern under the third stair","outcome":"complete","duration_us":570,"wait_us":13}
```

## What these runs leave open

- One host, one run of each row but the seven alternating runs of section 1's timing. The builds are debug builds;
  the pinned build is the release's own.
- The scripted provider and a development payload stand behind sections 1, 2 and 3 to 5. No model, no harness and no
  tool caller took part, so no row speaks of a host that forwards a tool caller's lines.
- A pass of the checker says that the recorded lines broke no rule that a wire decides. It says nothing of the eight
  client rules of the reading side, of a Read that was never sent, or of a run that was not recorded.
- The three seats' clients are what three sessions wrote from the documents; they are no sample of developers.
