OUTSIDE explore: the late retire, counted: one held line takes a reader's pointer out for good, and the host holds the key as settled

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h409 (explore, fields; O3.2). Build: the default branch's tip `3e3647d13c`, host x86_64; the landed scripted provider; the test file `crates/portable-conformance/tests/outside_h409.rs` on `eid-outside/eid-1/outside-h409-fields`.

**What is known.** The contract says it: "For this source a `write_id` is correlation alone, so a `retire` sent again behind a later `refer` of the same revision takes effect again" (the section "References"). The spec #2433 lists under what waits: "An `order` on a `retire`. A `retire` that arrives behind a newer `refer` of the same revision takes that reference; the loss is on the safe side and the host's next hand-in repairs it. Brought forward by a host that shows references lost this way." This finding is that host, with its counts.

**What I saw.** One line held by its gateway is enough, and the host that loses the pointer is the best one the table describes: it keeps its count and every unanswered line across its restart and follows every action. It does not send the `retire` again behind the later hand-in; the first `retire` itself arrives late.

`H409_EVENTS=5 H409_FAULTS=1 cargo test --release --locked -p portable-conformance --test outside_h409 -- --ignored --nocapture h409_schedules` (log `~/research/outside/schedules-e5-f1.log`), word for word:

```
H409 schedules: landed, keeps count and lines | events 5 | 15028 schedules | Agrees/settled 14977, Lost/settled 51 | 0 s
H409 shortest Lost that the host holds as settled (landed, keeps count and lines, events 3):
H409   Change: the record is at revision 1 with fields 1, open to the reader
H409     refer(revision 1, order 1001, fields 1) -> written
H409   Close: the record is at revision 1 with fields 1, closed to the reader
H409     retire(revision 1) -> no answer (held by its gateway; the host binds a new one)
H409     retire(revision 1) -> written
H409   Open: the record is at revision 1 with fields 1, open to the reader
H409     refer(revision 1, order 1002, fields 1) -> written
H409     the held retire(revision 1) reaches the store -> written
H409   at rest: the record is at revision 1 with fields 1, open to the reader; a Find names nothing; the host holds the key as settled
```

`Lost/settled` is the count of schedules that end with no pointer for a record that is open to the reader while the host holds the key as settled: 51 of 15,028 with one fault and 2,825 of 467,874 with two (`~/research/outside/schedules-e5.log`), for the host that keeps everything. It is the only kind of wrong end that this host reaches (0 dead, 0 stale).

**Two things the spec's row does not say.**

1. "The host's next hand-in repairs it": the host has no next hand-in. Its last answer for the key was `written` to its `refer`; the table's row `written` says "for a `refer` the caller has nothing to do". The pointer stays out until the record changes again or the reader is closed and given back once more. A reader who was given a record back does not find it meanwhile.
2. The table gives the host no way to bar it. The rule ahead of a `retire` (settle each unanswered `refer` first) has no twin ahead of a `refer`: an unanswered `retire` can be sent again, which takes the pointer out now, and the held line can still take the next hand-in of the same revision. Only the end of the gateway that holds the line, known to the host for certain, ends the risk, and the contract does not say when a line of an ended gateway can no longer reach the store.

**What I would change.** Both prototypes take the count to 0 over the same schedules (`OUTSIDE-explore-result-table.md`):

- The gateway bound last is the one writer: the held `retire` above is answered `denied`, since the host's new gateway has written behind it. 0 of 15,028 and 0 of 467,876; no member added (`OUTSIDE-explore-the-gateway-bound-last-as-the-one-writer.md`).
- An `order` on a `retire`, as the spec's row has it: the `retire` takes out what was handed in below its order and is refused behind a later hand-in (`changed`, with the pair that stands). 0 of 15,028 and 0 of 467,876.

**Limits.** As in the finding on the held hand-in: the scripted provider, one key, one reader, and a held line is one that the test delivers later.
