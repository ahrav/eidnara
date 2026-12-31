# What the timed lower tester measured

Outside seat h461 (explore, fields; statement O1.6). Host x86_64 (`uname -m`), 96 cores, Linux; Rust 1.98.1 debug
builds; Bun 1.3.14 for the three seats' clients. The default branch at `decead2c2a` (17:12 UTC on 31 December 2026);
the pinned build of release 1 unpacked from `release/contract-build-linux-x64-gnu.tar.xz.b32` of that commit. Every
figure here is from a run on this host between 18:00 and 20:30 UTC on 31 December. The timed tester of the run of
record is the source at `5d1889a826`; `--version-2` came with `5c28d9fabe` and changes no other schedule. The tables
and logs stand in
`results/`.

## The programs

- `reference`: the example `client_filter` of `crates/portable-conformance` over the contract crate's client.
- `release-1-client_filter`: the same example built from the tag `contract-release-1` (`9e3cff10a6`), release 1's
  own client; it ran through the timed tester alone.
- `planted-none`: the same from the planted copy with no fault switched on.
- `planted-<fault>`: the planted copy with one fault (`planted/contract.patch`, `planted/filter.patch`).
- `passthrough`: `env` in the program's place. It starts the gateway command in its own place and is no client.
- `indep-h133`, `indep-h325`, `indep-h414`: the clients that outside seats h133 (26 December), h325 (30 December)
  and h414 (31 December) wrote in TypeScript from the published documents, taken unchanged from their branches at
  `1e3d509d6e`, `e9238e822f` and `c21f778683`; `indep-h414-ends-with-gateway` is h414's with `H414_END_WITH_GATEWAY=1`.

## The suite's five roads (`suite-run`, the 51 case files of `crates/portable-conformance/fixtures`)

Cells read passed / failed / not served. `release` is the README's block for a client that is a program
(`BuildProvider::from_release`, `ThroughProgram::new`); `scripted-plain` is the same on the suite's scripted provider;
the two `varied` roads add `.varied(Variation::ALL)`; `release-place` is the program in a gateway's place on the pinned
build behind a launcher (`BuildProvider::new`).

| program | scripted-plain | scripted-varied | release | release-varied | release-place |
| --- | --- | --- | --- | --- | --- |
| reference | 51/0/0 | 51/0/0 | 39/0/12 | 39/0/12 | 39/0/12 |
| planted-none | 51/0/0 | 51/0/0 | 39/0/12 | 39/0/12 | 39/0/12 |
| planted-no_own_unavailable | 51/0/0 | 51/0/0 | 39/0/12 | 39/0/12 | 39/0/12 |
| planted-no_grace | 51/0/0 | 51/0/0 | 39/0/12 | 39/0/12 | 39/0/12 |
| planted-late_unavailable | 51/0/0 | 51/0/0 | 39/0/12 | 39/0/12 | 39/0/12 |
| planted-fixed_request_id | 51/0/0 | 51/0/0 | 39/0/12 | 39/0/12 | 39/0/12 |
| planted-any_id | 51/0/0 | **0/51/0** | 39/0/12 | **0/51/0** | 39/0/12 |
| planted-needs_line_feed | 51/0/0 | 51/0/0 | 39/0/12 | 39/0/12 | 39/0/12 |
| planted-no_line_bound | 51/0/0 | 51/0/0 | 39/0/12 | 39/0/12 | 39/0/12 |
| planted-drops_lines_behind_end | 51/0/0 | 51/0/0 | 39/0/12 | 39/0/12 | **38/1/12** |
| planted-takes_unoffered_version | 51/0/0 | 51/0/0 | 39/0/12 | 39/0/12 | 39/0/12 |
| planted-dies_behind_end | 51/0/0 | 51/0/0 | 39/0/12 | 39/0/12 | **38/1/12** |
| planted-clock_behind_write | 51/0/0 | 51/0/0 | 39/0/12 | 39/0/12 | 39/0/12 |
| passthrough | 51/0/0 | **0/51/0** | 39/0/12 | **0/51/0** | 39/0/12 |
| indep-h133 | 51/0/0 | **0/51/0** | 39/0/12 | **0/51/0** | 39/0/12 |
| indep-h325 | 51/0/0 | 51/0/0 | 39/0/12 | 39/0/12 | 39/0/12 |
| indep-h414 | 51/0/0 | 51/0/0 | 39/0/12 | 39/0/12 | 39/0/12 |
| indep-h414-ends-with-gateway | 51/0/0 | 51/0/0 | 39/0/12 | 39/0/12 | 39/0/12 |

Over the five roads the suite shows three of the eleven planted faults: `any_id` behind varied far ends, and
`drops_lines_behind_end` and `dies_behind_end` in a gateway's place, one case each. Eight pass every road. The
README's block (`release`) shows none and passes the program that is no client.

`indep-h133` fails the tip's varied run on two rules that `docs/portable-contract.md` says came after release 1
("Changing this document": "The crate at the tag of release 1 keeps neither the rule of 'Evolution' on a value outside
its bound nor the rule of 'Client rules' on an answer that does not fit its request"): 49 cases at a capability whose
source is outside the name form and 2 at results over the limit. Its own record on its branch has the tag's varied
run passing (`reports/runs.summary`: `varied exit=0 pass=31 notserved=6 fail=0`).

Release 1's own example `client_filter`, built from the tag, reads the same in the tip's suite: `scripted-plain`
51/0/0 and `scripted-varied` 0/51/0 (48 cases at a handle of no byte, 3 at a key of no byte). It and h133's client
pass the tag's own suite with its seven variations, 37 of 37 each (`results/suite/tag-suite.log`; the finding
`OUTSIDE-explore-release-1-client-at-the-tip`).
Each variation alone in the tip's suite (`H461_VARY=<name> suite-run ... scripted-varied`, `results/suite/vary-alone.log`):
under `Order`, `Space`, `Escapes`, `Members`, `Words`, `Discarded` and `Unreadable` both clients of release 1 pass
51 of 51; under `Entries` each passes 1 and fails 50; under `OutOfBounds` the tag's example fails 51 and h133's client
passes 51; under `Unfit` each fails 51.

## The timed tester (`timed-tester run`, 1,486 schedules, 48 at a time)

| program | schedules failed | by which part of the model | ended behind its gateway's end | seconds |
| --- | --- | --- | --- | --- |
| reference | 0 | | 0 | 43.8 |
| release-1-client_filter | 0 | | 0 | 43.9 |
| planted-none | 0 | | 0 | 43.8 |
| planted-no_own_unavailable | 1,115 | the first request's own `unavailable` | 0 | 257.0 |
| planted-no_grace | 1,303 | the first request's own `unavailable`, 250 ms early | 0 | 117.4 |
| planted-late_unavailable | 1,115 | the first request's own `unavailable`, 2 s late | 0 | 193.4 |
| planted-fixed_request_id | 1,482 | a request id on four lines to one gateway process | 0 | 130.1 |
| planted-any_id | 655 | an answer under another id handed on | 0 | 81.9 |
| planted-needs_line_feed | 14 | a last line with no line feed dropped | 0 | 45.1 |
| planted-no_line_bound | 6 | a line over the bound handed on | 0 | 45.1 |
| planted-drops_lines_behind_end | 28 | a line ahead of the end dropped | 0 | 47.5 |
| planted-takes_unoffered_version | 1 | a binding at version 7 handed on | 0 | 43.8 |
| planted-dies_behind_end | 69 | no line for a request pending at the end | 370 | 45.0 |
| planted-clock_behind_write | 1 | an answer handed on 346 ms behind the instant of the first request's own `unavailable` | 0 | 45.1 |
| passthrough | 1,460 | every part | 316 | 131.5 |
| indep-h133 | 0 | | 0 | 44.9 |
| indep-h325 | 0 | | 439 | 44.3 |
| indep-h414 | 0 | | 0 | 45.2 |
| indep-h414-ends-with-gateway | 0 | | 439 | 44.4 |

No schedule of any run passed only on its second run. The 439 are the schedules in which a program ended, with no
line, at a request handed over behind its gateway's end: the second reading of the README's sentence on a program in
a gateway's place, which the tester takes.

## Five schedules fail every planted fault

`summarize.sh results/timed` finds, greedily, a smallest set of schedules that fails all eleven:

| schedule | what the gateway does | the faults it fails |
| --- | --- | --- |
| `find:E.-,G.H,L.AEOF` | half an answer at 400 ms; at 800 ms an answer and then the end of the output | `no_own_unavailable`, `no_grace`, `late_unavailable`, `fixed_request_id`, `any_id`, `dies_behind_end` |
| `find:E.-,G.NOLF` | at 400 ms an answer with no line feed and then the end | `needs_line_feed`, `drops_lines_behind_end` |
| `bind:unoffered-version` | binds the Bind at version 7 | `takes_unoffered_version` |
| `find:line-one-over-the-bound` | an answer on a line of 16,777,217 bytes with its line feed | `no_line_bound` |
| `find:read-late-900` | reads the first request, a Find of 147,299 bytes, 900 ms late | `clock_behind_write` |

The five run one at a time against the reference client in 5.3 s and pass. `timed-tester run <out> <label> --five --
<program>` runs them five at a time (`results/five.log`): the reference client, the planted copy with no fault and the
clients of h133, h325 and h414 pass the five in 1.3 to 1.4 s each; each of the eleven planted faults fails at least
one of the five (`no_grace` and `fixed_request_id` four, `no_own_unavailable` and `late_unavailable` three, the other
seven one each) in 1.3 to 9.1 s with the second run of what failed; the pass-through fails four. So the smallest
form of the check is five schedules and about a second and a half for a client that keeps the rules, against three
of eleven faults shown on all of the suite's roads and none on the README's.

## Version 2's `write`

The contract gives a `write` the rule of the deadline and the grace too. The contract crate's client has no `write`,
so there is no reference; the clients of h325 and h414 bind version 2 and send one. `timed-tester run ... --version-2
--only write:` plays the 739 schedules of the generated set and the by-hand lines with a `put` in the place of the
Find:

```
indep-h414: 739 schedules, 739 passed, 0 failed, 0 passed only on the second run, 0 later requests not judged, 0 in which the program ended behind its gateway's end, 23.1 s
indep-h414-ends-with-gateway: 739 schedules, 739 passed, 0 failed, 0 passed only on the second run, 0 later requests not judged, 219 in which the program ended behind its gateway's end, 22.7 s
indep-h325: 739 schedules, 739 passed, 0 failed, 0 passed only on the second run, 0 later requests not judged, 219 in which the program ended behind its gateway's end, 22.7 s
```

## The same build against itself

The reference client ran the whole set of its day eleven times with no failure and no schedule that passed only on
its second run: 706 schedules three times (32 at a time), 1,478 twice, 1,482 once, 1,486 four times at 48 at a time
and once at 96 at a time (23.0 s). In the run of record its own `unavailable` came at 550 ms in 1,080 of the 1,080
schedules that owe it at 550 ms, and the second request's answer at 150 ms in 1,251 of 1,251. Two runs of the 1,486
at 48 at a time differ in the cell of a request in 2 rows, the two lines of 16 MiB (166 against 163 ms, 165 against
162 ms); the run at 96 at a time differs from the run of record in 3 rows. The tester's allowance is 60 ms ahead and
150 ms behind, and the schedule's instants stand 100 ms apart or more. The three seats' clients, under Bun, gave their
own `unavailable` between 549 and 552 ms in each of the same 1,080 schedules.

The suite's table was made twice (`results/suite/`, `results/suite-second-run.log`): the 86 cells of the first making
read the same in the second, and the four cells of `indep-h414-ends-with-gateway` outside the gateway's place were
run in the second alone.

## The model's clauses and the contract's sentences (`docs/portable-contract.md` at `decead2c2a`)

| the model holds | line | the planted fault that breaks it |
| --- | --- | --- |
| the client's own `unavailable` at the deadline plus 250 ms | 1284 | `no_own_unavailable`, `no_grace`, `late_unavailable` |
| both counted from the hand-off of the line, whether or not the write has ended | 1284, 178 | `clock_behind_write` |
| an answer whose request id is not pending is discarded; a later answer is dropped | 1272, 1286 | `any_id` |
| a request id is never reused within one gateway process | 172 | `fixed_request_id` |
| a line over 16,777,216 bytes with its line feed is discarded up to its line feed | 68, 1281 | `no_line_bound` |
| every line written ahead of the end of the output is delivered; a last line with no line feed is read as any other | 1311 to 1313 | `drops_lines_behind_end`, `needs_line_feed` |
| the output has ended: `unavailable` for the pending request, and for every later one or the program's own end | 1315 | `dies_behind_end` |
| a bound answer only at a version that the Bind offered | 1300 | `takes_unoffered_version` |

## What a pass leaves unestablished

- One host, debug builds, one day. Each cell of the timed table is one run of 1,486 schedules with one more run of
  each failing schedule. The three seats' clients ran the whole set three times: once before the tester's allowances
  were widened, where h325's and h414's failed two or three schedules by those allowances alone (a line of 16 MiB
  took 280 ms under Bun; an end counted from the Bind's receipt stood 7 ms ahead of the hand-off), and twice in the
  final form, with no failure and the same verdict in every row (`results/timed-indep-again.log`).
- The faults are mine, planted in one client. Another client breaks its rules elsewhere.
- The three seats' clients are the work of three agent sessions of this campaign that read the same documents. They are not
  three people.
- The tester holds a program to one gateway for a schedule's life, and it holds none of the rules of a client's
  caller-facing side (`changed` followed at most three times, no Read from held content, the cancel, the new Bind).
- `capture` of version 2 was not played.
