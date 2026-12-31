OUTSIDE use: result table, part 1 of 2: the statement by clause, the states in which it was not met, the sentences held

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h459 (use, ergonomics, for the source's statement O3.4), x86_64, 16:52 to 17:59 UTC on 31 December. The default
branch at `d515c65a30` (the merge of #2639, ticket #2602); daemon and gateway by `cargo build --release -p daemon
--bin eidnara-host --locked` (1 min 51 s), the example by `cargo build -p portable-conformance --example
live_question` (9.3 s); the service is the seat's own, written from the example's head comment
(`~/research/outside/svc.ts`, Bun 1.3.14). 65 states of the example ran once each, and five of them a second time
behind a gateway that keeps the lines it is sent; of those 67 runs 54 printed a line, and the walk's first line is a
68th run. Part 2 holds one row a run.

**The counts of the bet.** Of the 65 states: in 35 the example's words say what the two sources gave; in 28 they
leave out what the engineer needs to act; in 2 they say what was not so (m02, m05). In 27 neither stream says which
of several acts is the engineer's; in 16 the act is told; in 22 there is none to take. No run contradicted a
sentence of the documents: 27 sentences were held against runs (below), 26 by a run and 1 only in part.

**The statement by clause.**

| clause of O3.4 | yes or no | what shows it |
| --- | --- | --- |
| one query spans local memory and a changing external source | yes on a daemon and gateway of the tip, in 49 of the 50 states that printed a line (m02's line holds nothing of either source); no in the 15 that printed none: under the pinned build of release 1 (w4) and the tip's gateway beside the pinned daemon (w5), with the daemon stopped before the run (m01) or behind the Find (m03), for seven refused arguments (a01 to a03, a06, a12 to a14), and a08 to a11 where no gateway serves | part 2; `OUTSIDE-use-lost-memory-takes-the-live-results`, `OUTSIDE-use-no-road-from-the-sentence` |
| the host combines local candidates with authorized live results | yes: `access` is asked ahead of any fetch in every run; a person the service denies gets her memories alone (c09 to c11) and the Find then names `memory` alone (t02); ben gets the one record he may read and none of ada's own memory (b02); every result is read again through its owner (c16 to c18, m04, m06); one list in the gateway's order, a memory ahead of a record of as many terms (c31) | part 2 |
| freshness is reported for each source | in form yes: over the 67 runs, 29 of 29 reports of the service that are `complete` or `partial` hold `fetched_at_ms`, within the service's own log of the fetch in 29 of 29, and 53 of 54 reports of the memory hold `freshness`. In use, less: the memory's word has no instant, on a line that is printed up to 139 s behind the Find (c22, m09); `partial` is one word for two causes (c12 against c13 and c14); beside a service that gave nothing stands one word for fourteen states; and in m02 the word is not the service's | `OUTSIDE-use-one-time-for-two-sources`, `OUTSIDE-use-one-word-for-thirteen-states` |
| a current local index claims no complete coverage of a remote system | yes: `complete` stood beside `host_records` in 26 lines of the 67 runs and in the walk's, and in each the service had said `all: true` and the host had dropped no record; the gateway's own `complete` for the candidates never reached a line; where the list is cut at 32 (c31, c15b: 993 matching records behind the cut) the head comment says what `complete` does not say, and the line itself holds no mark of the cut | part 2 |

**The states in which the statement was not met**, each with its finding: m01, m02, m03 (a memory that is away
takes the live results with it); w4 (the pinned build serves no such question); the fourteen states of one word
(c02 to c08, c20, c21, c24, c26, c28, c30, c33), where the report of the live source gives the operator no cause;
m02 and m05, where a report says what was not so; c13 and c14, where `partial` hides that the host dropped records.

**The sentences held against runs** (R is the README's sentence at line 1217; H1 to H26 are the sentences of the
head comment of `crates/portable-conformance/examples/live_question.rs`, in their order).

| sentence | held by |
| --- | --- |
| R "asks one question over the memory and over the records that a service of the host's own gives for one person, and reads each result again before it prints it, and needs a gateway built from this checkout's source" | c01 (two `record` requests, three Reads); w4. It needs that build's daemon too (w5) |
| H1 asks once, keeps nothing, writes no file | m09 against m09b; an empty working directory held 0 entries behind a run |
| H2 the service at `<ip>:<port>`, plain | a01 to a03 |
| H3, H4 one request a connection, a JSON line; a JSON line back, ended by a line feed, `"denied"` or `{"given":...}` | every service log; c05 (no line feed, not taken); c09 |
| H5 to H7 the three answers' forms | c08; c06, c07, c30; c17 |
| H8 `access` ahead of any fetch, then `records` | every service log |
| H9 the Bind and the Find for at most 32 over both sources | t01 (the lines sent), c31, a16 |
| H10 denied: `memory` alone; no usable answer: no candidates | t02, t03 |
| H11 each result read again | c16, m04 |
| H12, H13 one JSON line in the Find's order; what a result holds | c01 (order worked by hand), c32 (one line), c16 |
| H14 what is gone is left out | c17, m06 |
| H15 each report is the gateway's but for `complete` of `host_records` | m08 (the gap), m02 |
| H16 the host's word and `fetched_at_ms` | c01, c12; 29 of 29 times |
| H17 the cut at 32 | c31, c15b |
| H18 a record that repeats a key or is out of bounds is not sent, `partial` | c13, c14 |
| H19 `denied` at any request; `unavailable` within 5,000 ms, asked nothing more | c09 to c11; c03 (5,085 ms, one request), c20 (three requests). Its converse fails in m02 |
| H20 over 1,024 records or 8 MiB, with a line | c15, c15c; c15b is taken |
| H21 one Find more without the records | t04, t05 |
| H22 "which a memory written in between can change" | m10 (under `cases-proto/`, the prototype's build, whose printed line is the same): a memory written between the two Finds is in the line |
| H23 status 0, 2, 1 | 54 runs with 0; a01 to a03 with 2; ten with 1, and w4 and w5. "also where a memory changes at every Read": not run |
| H24 each line of the example's own is `live_question: ` and a phrase without text, key, query or handle | seven of its eight phrases seen; in a09 and a10 the gateway's 46 lines of usage stand on the stream too |
| H25, H26 the log is the host's; it says nothing of a value the client refuses | a06, a12 to a14 |

**What was not done.** No harness and no model ran. Each state ran once. The Install road was not walked: its
`bun run inputs:fetch` asks `huggingface.co`, which the owner's rule of 31 December keeps off this host. No state
of a deadline inside the Find, of a store that is starting, or of two hosts at once. The clock was not moved.

**Added at 17:59 UTC: eight sentences of `docs/portable-contract.md` that the same runs hold**, from its sections
"Records the host owns" and "What the default branch's build serves"; none was contradicted.

| sentence | held by |
| --- | --- |
| a source that takes candidates reports, when searched, `complete` and `current` | `raw-five.sh`: `{"source":"host_records","outcome":"complete","freshness":"current"}` |
| … unless the provider sees its store lost, where it answers `unavailable` | m02, `raw-lost.sh` |
| `complete` for such a source speaks of the candidates of this request alone | c12: the gateway's log says `complete` where the service said it gave a part |
| a Find of version 2 that names such a source and carries no `candidates` member: the source reports `unavailable` | t03 with c02: the Find holds no member and the log's word is `unavailable` |
| an empty list is the host's word that it has no record to rank; it reports `complete` | c23 |
| the setting that turns memory off does not reach `host_records` | m05: two records shown beside a memory that is off |
| more distinct terms first; of as many, memories first, the newest first; of two candidates, the lower key | c01, c31, `raw-five.sh` |
| a Find of `host_records` alone sends the daemon nothing | `raw-lost2.sh`: answered `complete` behind a stopped daemon |

**Added at 17:59 UTC: second runs.** 37 of the states ran a second time on the default branch's example, in a
workspace of the same three texts: the reports, the service's records shown, the status and the count of the
example's own lines equal the first run's in 37 of 37 (`~/research/outside/ab/base/`). The other 28 states ran once.

**Also run, in no count** (`~/research/outside/extra/`, `cases-proto/m10-….txt`): standard output that cannot be
written (`> /dev/full`): status 1 and `live_question: the result was not written`, the seventh of the example's
eight phrases seen; the example ended by SIGTERM while it waits for a slow second reading: status 143, no line, and
its gateway ended within 1 s with `{"event":"input_ended"}`, so none is left behind; and m10, the memory written
between the two Finds.
