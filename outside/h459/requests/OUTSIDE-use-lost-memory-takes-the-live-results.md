OUTSIDE use: a memory that is away takes the live results with it, in three ways with three ends

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h459 (use, ergonomics, for the source's statement O3.4), x86_64, 17:07 to 17:08 UTC on 31 December. Build: the
default branch at `d515c65a30`; daemon and gateway by `cargo build --release -p daemon --bin eidnara-host --locked`,
the example by `cargo build -p portable-conformance --example live_question`; the service is the seat's own
(`~/research/outside/svc.ts`), up and answering in every case below. `$S` is the seat's scratch directory
`/data/tsw/tmp/h459.IC7pb3`. Each case ran once.

**What I saw.** The example's question spans two sources, and it treats the loss of each differently. Where the
service is away, the line still shows her memories and says `unavailable` beside `host_records` (c02 and twelve more
states, status 0). Where the memory is away, the records that the service gave for her, which she may read and which
the host already holds, are never shown, and the three moments at which the daemon can be lost end in three ways:

| case | the daemon is stopped | standard output | the example's line on standard error | status | what the service had given |
| --- | --- | --- | --- | --- | --- |
| m01 | before the run | nothing, 0 bytes | `live_question: the Bind was refused; see the gateway's log` | 1 | `access`: may read; `records`: 254 bytes, `all: true` |
| m02 | between the Bind and the Find | `{"results":[],"sources":[{"outcome":"unavailable","source":"memory"},{"outcome":"unavailable","source":"host_records"}]}` | none | 0 | the same two answers, 250 ms earlier |
| m03 | between the Find and the first Read of a memory | nothing, 0 bytes | `live_question: the Read was not served; see the gateway's log` | 1 | the same, and the second reading of `crane-rota` (92 bytes) behind a Find that the log calls `complete` |

Three things in it for the engineer who operates such a host:

1. In m02 the example's own word for the host's own service is `unavailable`, in a run in which that service
   answered both requests within 2 ms. The head comment defines the word otherwise: "Where the service denies her at
   any request, the host's word is `denied`, and where it gives no usable answer within 5,000 ms, `unavailable`". The
   same comment says "Each report is the gateway's as the client reads it, but for its `complete` for
   `host_records`", so the gateway's `unavailable` for a lost store passes through under the host's word. A reader
   of the line cannot tell the two; one who goes by the comment's definition looks at a service that is in order.
2. The status is 1, 0 and 1 for one cause. A script that reads the status takes m02 for an answered question, with
   an empty list and no line of the example's on standard error. (The gateway's log on that stream ends with
   `{"event":"daemon_lost"}`.)
3. In m03 the Find was served and one memory and one record had been read again; all of it is discarded, and the
   phrase names the Read alone.

**The commands and their output.**

```
m01  $ host stop
     $ XDG_DATA_HOME=$S/tip/data live_question 127.0.0.1:47301 ada ws-stop 'harbor crane' $S/tip/build/payload/bin/eidnara-host gateway
     stderr: {"event":"answered","request_id":"c1","outcome":"daemon_unreachable","cause":"discovery_failed","duration_us":381,"wait_us":392}
             {"event":"input_ended"}
             live_question: the Bind was refused; see the gateway's log
     status 1, 12 ms; the service's log: access answered (15 bytes), records answered (254 bytes)

m02  $ XDG_DATA_HOME=$S/tip/data live_question 127.0.0.1:47302 ada ws-stop 'harbor crane' $S/gw-stop-behind-bind.sh
     (the wrapper hands the Bind to `eidnara-host gateway`, returns its answer, runs `eidnara-host stop`, then hands on)
     stdout: {"results":[],"sources":[{"outcome":"unavailable","source":"memory"},{"outcome":"unavailable","source":"host_records"}]}
     stderr: {"event":"answered","request_id":"c1","outcome":"bound",…}
             {"event":"answered","request_id":"c2","outcome":"unavailable","duration_us":86,"wait_us":34}
             {"event":"daemon_lost"}
     status 0, 253 ms; the service's log: access answered, records answered

m03  (the service runs `eidnara-host stop` ahead of its answer to the first `record`)
     stderr: {"event":"answered","request_id":"c2","outcome":"complete",…}
             {"event":"answered","request_id":"c3","outcome":"content",…}
             {"event":"answered","request_id":"c4","outcome":"unavailable","duration_us":52,"wait_us":54}
             {"event":"daemon_lost"}
             live_question: the Read was not served; see the gateway's log
     status 1, 257 ms; the service's log: access, records, record crane-rota answered (92 bytes)
```

The whole records: `~/research/outside/cases/m01-daemon-stopped-before.txt`,
`m02-daemon-stopped-between-bind-and-find.txt`, `m03-daemon-stopped-between-find-and-read.txt`; the wrapper is
`~/research/outside/gw-stop-behind-bind.sh`.

**Where it stands.** `crates/portable-conformance/examples/live_question.rs`: `bound` returns a fault for every Bind
that is not bound (lines 215 to 226), so `run` ends before `answered`; in `answered`, `closed.unwrap_or_else(||
reports[1].coverage)` (line 295) takes the gateway's coverage where the service gave its records, and every arm but
`Complete` writes that word as it is (line 300); `read` ends the run with a fault at a Read that is not served (line
341). The gateway's half of m02, that it returns none of the candidates beside a lost store, is seat h431's finding
`OUTSIDE-use-lost-daemon-withholds-live-records` of this morning; this one is what the host's example makes of it,
and m01 and m03, which no gateway can change.

**What it does to the statement.** O3.4: one query spans local memory and a changing external source. In these
three states the query spans neither, though one of the two sources answered, the host holds its records and the
person may read them. And in m02 the report beside the live source is wrong about that source.

**What I would change, for the lead to rule on.** One end for the three moments, the mirror of what the example
already does where the service is away: print the line, status 0, with `{"source":"memory","outcome":"unavailable"}`
and with the service's records ranked by the host itself, beside the host's own word and `fetched_at_ms`. The host
needs no gateway for that: the contract crate's reference function is public (`portable_contract::rank`, the
function that the document names for a ranking of candidates), the records are in hand, and each is read again
before it is shown as now. Short of that: keep the three ends, but let the report beside `host_records` stay the
host's word wherever the service gave its records (in m02 `complete` with its time would be true of the service and
false of the list, so a member that says the records were not ranked is then needed), and say in the head comment
that `unavailable` beside `host_records` can be the gateway's word for a lost store.

**Added at 17:55 UTC: two runs behind the change I would make.**

- The host can rank its own records with no gateway. A scratch program of 20 lines that calls
  `portable_contract::rank("harbor crane", 32, …)` over five records (keys `tide-table`, `crane-rota`, `canteen`,
  `berth-0002`, `berth-0001`) printed `berth-0001`, `berth-0002`, `crane-rota`, `tide-table`, and the tip's gateway,
  sent the same five as candidates in a Find of `host_records` alone, returned the same four keys in the same order
  (`cmp` of the two outputs: equal; `~/research/outside/rankcheck/`, `raw-five.sh`, `raw-five-*.out`).
- The gateway cannot be asked again in m02. Bound, then the daemon stopped: a first Find of `host_records` alone is
  still answered, `{"source":"host_records","outcome":"complete","freshness":"current"}` with both records, since
  it sends the daemon nothing (`raw-lost2.sh`). But behind a Find of both sources that met the lost daemon the
  gateway writes `{"event":"daemon_lost"}` and ends, and a Find of `host_records` alone sent next gets no line
  (`raw-lost.sh`). So an example that wants the live records in m02 ranks them itself, or asks `host_records`
  alone on a gateway that has not yet met the loss, which it cannot know.

**Added at 18:19 UTC: what ticket #2602 says of it.** Both points are as the ticket wrote them, so this finding
asks for a ruling on the ticket's own words and names no defect of its code: "The one of `host_records` is the
gateway's where that is not `complete`" (m02's `unavailable`), and "Status 0 behind a printed line, 2 for a usage
error, else 1 with one phrase on standard error" (m01, m03). The ticket names no state in which the memory is away.
