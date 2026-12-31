OUTSIDE explore: a correction to the fence: for a host of two processes it holds only where the process that takes over binds anew, or where the fence stands from the Bind on

## What I need

Nothing. This is an outside seat's finding for the lead. It corrects one claim of `OUTSIDE-explore-the-gateway-bound-last-as-the-one-writer.md`, which you took at 06:09 UTC as filed, and adds the measured cost of the fence for a host of more than one process.

## What I have

Seat h409 (explore, fields; O3.2). Build: the default branch's tip `3e3647d13c`, host x86_64. Branch `eid-outside/eid-1/outside-h409-fields`; the prototype in `crates/portable-conformance/src/scripted.rs` behind `with_fence(at_bind, anew)`, the run `h409_two_processes` in `crates/portable-conformance/tests/outside_h409.rs`.

**The claim I correct.** The filed finding said that the fence ("among the gateways that sent a `write` of `host_references` for one memory and one principal, the one bound last is the writer") takes the dead and the lost ends to 0 "for every host". Every host I had run then was one process, which binds a new gateway each time it starts or leaves a held line behind, so its newest gateway is always the writer. A host of two processes (a standby, a second replica) is not such a host: the process that goes on can hold a gateway that was bound ahead of the one that holds the stopped process's line. Its own writes then pass the fence, since no later gateway has written yet, and the held line passes behind them, since its gateway is the later one.

**The run.** `cargo test --release --locked -p portable-conformance --test outside_h409 -- --ignored --nocapture h409_two_processes`: one key and one reader, a host of two processes with a gateway each, of which either may do the work behind each change of the record; one line may be lost, taken with its answer lost or held by its gateway; one process may stop for good inside its work, and the other goes on at once or at the next change and holds none of the stopped one's unanswered lines. Every schedule of up to five changes, by its end (the ends that the host holds as settled: `dead`, `stale`, `lost`), and the Binds a schedule takes (`~/research/outside/two-processes.log`):

| Rule | The two share one count | Schedules | dead, stale, lost | Binds a schedule |
| --- | --- | --- | --- | --- |
| landed | yes | 223,236 | 592, 0, 800 | 3.03 |
| landed | no | 322,201 | 1,040, 13,438, 563 | 3.05 |
| order named, `retire` with order | yes | 223,236 | 0, 0, 0 | 3.03 |
| order named, `retire` with order | no | 311,482 | 336, 290, 38 | 3.04 |
| fence from a gateway's first `write` (as filed) | yes | 223,236 | 40, 0, 20 | 4.34 |
| fence from a gateway's first `write` (as filed) | no | 322,201 | 0, 12,516, 20 | 4.40 |
| the same, and the process that takes over binds anew | yes | 223,236 | 0, 0, 0 | 4.46 |
| the same, and the process that takes over binds anew | no | 322,201 | 0, 12,516, 0 | 4.50 |
| the same, with the count anew | yes or no | 223,236 | 0, 0, 0 | 4.46 |
| fence from the Bind on | yes | 223,236 | 0, 0, 0 | 5.10 |
| fence from the Bind on | no | 322,201 | 0, 12,683, 0 | 5.33 |
| fence from the Bind on, count anew | yes or no | 223,236 | 0, 0, 0 | 5.10 |

The shortest schedule that passes the fence as filed, word for word:

```
H409 shortest Dead that the host holds as settled (fence at a write, two processes, one count, events 2):
H409   Change: the record is at revision 1 with fields 1, open to the reader (process 1 works)
H409     refer(revision 1, order 1001, fields 1) -> no answer (held by its gateway; the host binds a new one); the host ends here
H409   process 1 has stopped for good; process 0 goes on in its place at the next change of the record
H409   Close: the record is at revision 1 with fields 1, closed to the reader (process 0 works)
H409     retire(revision 1) -> missing()
H409     the held refer(revision 1, order 1001, fields 1) reaches the store -> written
H409   at rest: the record is at revision 1 with fields 1, closed to the reader; a Find names revision 1; the host holds the key as settled
```

**What holds.**

1. For a host of one process the filed table stands: the run was repeated with both forms of the fence and the counts are in `OUTSIDE-explore-result-table.md`.
2. For a host of two processes the fence as filed leaves 40 dead and 20 lost ends of 223,236. Two things close them. Either the host keeps one more rule, "a process that takes over the writing of a principal's pointers binds a gateway of its own first" (0 of 223,236; this is what a broker's producer does when it starts, and what a new leader's term is). Or the fence stands from the Bind on: the gateway bound last among those whose Bind allows a `write` of the source is the writer from its Bind, so the process that goes on is `denied` on its older gateway, binds anew by the table's action for `denied`, and fences the held line with that Bind (0 of 223,236, with no rule for the host).
3. The fence from the Bind on parts from one landed case more. `h409_cases` printed: `H409 cases: fence (from the Bind on true, count anew false): 118 pass` and `H409 cases: reference-of-its-principal.json: landed Pass; behind the fence Fail { step: Some(34), reason: "expected the `write` to answer WrittenReference, it answers denied" }`. That step is a `write` on a gateway of the workspace `p` behind the Bind of a second gateway of the workspace `p-again`, both the existing project at one directory and both for `alice`: two workspace ids of one project, each with a live gateway that may write. From the Bind on, the second Bind fences the first, also where the two are different hosts. The fence from a gateway's first `write` passes all 119 (`H409 cases: fence (from the Bind on false, count anew false): 119 pass`).
4. The fence costs a host of two processes Binds: 4.34 to 5.10 a schedule of five changes against 3.03 at the landed rule, since the process that works next is refused on its older gateway and binds anew (`h409_two_writers` prints the answers of two gateways that write in turn). The other prototype (an answer names the order, a `retire` carries one) has 0 wrong ends at 3.03 Binds for two processes that share one count, and adds two members to the wire.

**So, for the ruling.** The two prototypes fit two kinds of host. A host of one process, or one that hands the writing over as a whole: the fence from a gateway's first `write`, with the sentence on a takeover; no member, no landed case changed, and with the count anew no count to keep. A host of several processes that write in turn and share one count: the order on the `retire` and in the answers; no Bind more, two members. The fence from the Bind on needs no sentence for the host and is the strictest; it changes what two workspace ids of one project may do, which is a rule about who shares a memory and not mine to weigh.

**Limits.** One key, one reader, two processes, one fault and one stop, on the scripted provider; a process that stopped does not come back. The processes of the run pass the work by the test's choice at each change; I did not model a lease or an election between them, and a host that has one already has a moment at which to bind anew.
