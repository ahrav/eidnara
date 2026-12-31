OUTSIDE explore: a hand-in that its gateway still holds takes effect behind the retire, and a dead pointer stands while the host holds the key as settled

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h409 (explore, fields; O3.2). Build: the default branch's tip `3e3647d13c`, host x86_64; the landed scripted provider; the test file `crates/portable-conformance/tests/outside_h409.rs` on `eid-outside/eid-1/outside-h409-fields`.

**What the contract says.** The action table's row `unavailable`: "Ahead of a `retire` of `host_references`, send each `refer` of its key whose outcome is unknown again under the retry bound above, with its pair, order and fields unchanged, and defer the `retire` unless each such `refer` answers `written`, `changed` or `missing` on a binding of the same store, workspace identity and principal: a `retire` alone does not bar a `refer` for which the provider knows no order or whose order is above the last one it knows." So the contract knows that a late hand-in can pass a `retire`, and gives the host the duty to settle each hand-in first. The same row says "a line the client gave up still occupies the gateway".

**What I saw.** The duty can be kept only by a host that still knows its unanswered lines when it comes to retire. A host that ended with a line in its gateway (its process was ended, or a standby took over from one that stalled) does not know them. Its `retire` then answers `missing`, which leaves nothing in the store (the planted fault `KeepsAnUnknownRetired` of `tests/references.rs` holds that on purpose), and the held hand-in, when it reaches the store, is a first hand-in and is `written`. The store then names a record that is closed to the reader, every action of the table has been taken, and the host holds the key as settled.

`H409_EVENTS=5 H409_FAULTS=1 cargo test --release --locked -p portable-conformance --test outside_h409 -- --ignored --nocapture h409_schedules` (every schedule of one key and one reader over up to five changes of the record, with one line lost ahead of the store, taken with its answer lost, or held by its gateway, and one restart of the host; the host follows the action table; log `~/research/outside/schedules-e5-f1.log`), word for word:

```
H409 schedules: landed, keeps count and lines | events 5 | 15028 schedules | Agrees/settled 14977, Lost/settled 51 | 0 s
H409 schedules: landed, keeps count, loses lines | events 5 | 14762 schedules | Agrees/settled 14563, Dead/settled 148, Lost/settled 51 | 0 s
H409 shortest Dead that the host holds as settled (landed, keeps count, loses lines, events 2):
H409   Change: the record is at revision 1 with fields 1, open to the reader
H409     refer(revision 1, order 1001, fields 1) -> no answer (held by its gateway; the host binds a new one); the host ends here
H409   Close: the record is at revision 1 with fields 1, closed to the reader (the host is down)
H409   the host starts again: its count stands at 1001, and it keeps 0 hand-ins with no answer
H409     retire(revision 1) -> missing()
H409     the held refer(revision 1, order 1001, fields 1) reaches the store -> written
H409   at rest: the record is at revision 1 with fields 1, closed to the reader; a Find names revision 1; the host holds the key as settled
```

`Dead/settled` is the count of schedules that end with a Find naming a record that is deleted or closed to the reader while the host holds the key as settled. For a host that keeps its count and its unanswered lines across its restart it is 0 of 15,028 (one fault) and 0 of 467,874 (two faults). For a host that keeps its count (a clock) and not the lines it is 148 of 14,762 and 3,491 of 445,322; for one that keeps neither, 470 of 18,929 and 19,146 of 956,601 (`~/research/outside/schedules-e5.log`). Each such schedule holds one line of the host's earlier process that reaches the store behind a line of the later one.

**Against the statement.** O3.2's second half rests on the host's retire at an access end. In these ends the retire was sent and acknowledged (`missing`: "no reference stands under the key"), and the store names the closed record at the next Find all the same, for as long as the host has no cause to look again. The host's own fetch still refuses the reader, so no content passes; what stands is the identifier and the fields of a record whose access ended, matched against the former reader's words.

**Where it stands.** `docs/portable-contract.md`, the row `unavailable` of the action table and the section "References" ("A `retire` of a key never handed in answers `missing`"); `crates/portable-conformance/src/scripted.rs`, `fn refer`: a `retire` with no held row falls to `_ => None` and writes nothing. The spec #2433 lists "An `order` on a `retire`" under what waits, for the other direction (a late `retire` that takes a newer hand-in), and calls that loss "on the safe side"; this direction is the unsafe one, and that row does not name it.

**What I would change.** Two prototypes close it, each run over the same schedules (`OUTSIDE-explore-result-table.md`):

- The gateway bound last is the one writer of a principal's references: a `write` of the source on a gateway bound ahead of it is `denied`. The held line above is then answered `denied` and the Find names nothing. `Dead/settled` 0 of 14,762 and 0 of 444,542 for the host that keeps its count and loses its lines; no request or answer changes, and every landed case file answers as before (`OUTSIDE-explore-the-gateway-bound-last-as-the-one-writer.md`).
- A `retire` carries the host's count and leaves it also under a key that the store never saw, so that a hand-in at or below it is refused: 0 of 14,762 and 0 of 445,251 for the same host. It adds a member to `retire`, keeps a digest and an order for keys that were never handed in, and parts from the case that `KeepsAnUnknownRetired` holds.

Without either: the action table can say that the duty of the row `unavailable` binds a host across its own end, so a host writes each `refer` down before it sends it, and a starting host sends each such `refer` again ahead of any `retire`.

**How a line comes late on a real build (by reading; no run).** The run is on the scripted provider, where a held line is one that the test delivers later. The tip's gateway serves no `write` (#2079 is in work), so no late `write` could be run on a real build. Read at the tip: the gateway reads its input ahead of its turn on a thread of its own, stamps each line when it reads it, and sheds a Find or a Read "that waited from its arrival to its take-up longer than its deadline plus the client's grace"; the same paragraph says that "a Bind, a `reach`, an `end`, and a `write` and a `capture`, which are denied, never are" (`crates/portable-gateway/src/serve.rs`, the documentation of `serve_arrivals`, lines 113 to 126). Whether a `write` that waited is shed is therefore #2079's to state; the contract allows it ("may answer it `unavailable` with no work"). Where it is shed, a line that the gateway has read is late by at most its deadline and the grace. Three lines stay outside any such bound: one still in the input of a gateway that was stopped and continued ("A line still in the input while the thread waits is stamped when the thread reads it, so the time it waited there counts toward no wait", `serve.rs`, lines 229 to 231); one that a stalled process of the host hands over late while a second process of the host (a standby, another replica) has gone on in its place, which is the case every fencing token in other systems is for; and a `write` that had begun, which the contract says a deadline does not take back. A host of one process on one machine that keeps the client rules meets the first and the third alone.

**Limits.** One key and one reader on the scripted provider; schedules of at most five changes, two faults and one restart. The counts say how many schedules of the explored space end wrongly, not how often a host meets one.
