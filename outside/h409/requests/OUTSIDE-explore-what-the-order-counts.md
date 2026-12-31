OUTSIDE explore: an order that counts the host's sends does not order the late line of a stalled process; an order that is the change's own place does

## What I need

Nothing. This is an outside seat's finding for the lead. It bounds the first prototype (an answer names the order, a `retire` carries one) and says what the word `order` has to count for it to hold.

## What I have

Seat h409 (explore, fields; O3.2). Build: the default branch's tip `3e3647d13c`, host x86_64; the landed scripted provider and the two prototypes; branch `eid-outside/eid-1/outside-h409-fields`, test `h409_two_processes` of `crates/portable-conformance/tests/outside_h409.rs`.

**The sentence.** `docs/portable-contract.md`, lines 1004 to 1005: "`order` is the host's own count of its hand-ins of the key for that workspace identity and principal, and rises with each new hand-in, also where the revision stays." A count of hand-ins is a count of sends: a host can take it at the moment it sends.

**What I saw.** In every run up to here a line that reached the store late kept the order it was formed with, the order of the change it stood for. That is the kind case. A process of the host that read its record, stalled, and sends at last takes its order then, if the order is a count of sends: the line holds what the record was and the highest order the host has drawn. Run with `H409_FRESH=1`, where the line of a process that stopped takes a new order from the host's count as it reaches the store (two processes, one count, one fault, up to five changes; `~/research/outside/two-processes-fresh.log`), against the same run without it:

| Rule | The late line keeps its change's order: dead, stale, lost | It takes its order at the send: dead, stale, lost | Schedules |
| --- | --- | --- | --- |
| landed | 592, 0, 800 | 1,952, 2,732, 800 | 223,236 |
| order named, `retire` with order | 0, 0, 0 | 1,952, 2,028, 240 | 223,236 |
| fence at a write | 40, 0, 20 | 264, 492, 20 | 223,236 |
| fence at a write, and the process that takes over binds anew | 0, 0, 0 | 0, 153, 0 | 223,236 |
| the same, count anew | 0, 0, 0 | 0, 0, 0 | 223,236 |
| fence at the Bind | 0, 0, 0 | 0, 0, 0 | 223,236 |
| fence at the Bind, count anew | 0, 0, 0 | 0, 0, 0 | 223,236 |

The shortest schedule under the first prototype, word for word:

```
H409 shortest Dead that the host holds as settled (order named, two processes, one count, events 2):
H409   Change: the record is at revision 1 with fields 1, open to the reader (process 0 works)
H409     refer(revision 1, order 1001, fields 1) -> no answer (held by its gateway; the host binds a new one); the host ends here
H409   process 0 has stopped for good; process 1 goes on in its place at the next change of the record
H409   Close: the record is at revision 1 with fields 1, closed to the reader (process 1 works)
H409     retire(revision 1, order 1002) -> missing(order 1002)
H409     the held refer(revision 1, order 1003, fields 1) reaches the store -> written
H409   at rest: the record is at revision 1 with fields 1, closed to the reader; a Find names revision 1; the host holds the key as settled
```

(The line that the trace calls "held" is here the stalled process's own: it is sent at last with the order 1003.)

**What it shows.**

1. An order can fence a late line only where the order is fixed when the host reads the record, not when it sends: the place of the change (of the record, or of the reader's access) in the host's own order of changes. Then a stale read carries a stale order, and the store's rule refuses it: 0, 0, 0 in the middle column for the first prototype. A search engine's external versioning is this rule (the system of record supplies the version of the change, the index takes a write only above the stored one, and a delete is versioned and kept); the landed `order` is that rule for a hand-in, with a `retire` that has no version and a count that the sentence lets a host take at its send.
2. The fence does not rest on what the order counts: from the Bind on it is 0, 0, 0 in both columns. At a write, with a new Bind at the takeover, 153 stale ends stay in the right column; each is the host's reading of `changed` at its own pair as settled (`OUTSIDE-explore-changed-at-the-hosts-own-pair-hides-the-earlier-fields.md`), where the stalled line reached the store between the takeover's Bind and its first `write`.

**What I would change.** One sentence, whichever prototype is taken or none: "`order` is the place of the change that the hand-in follows in the host's own order of its changes, of the record and of the principal's access to it; a host takes it when it reads the record and not when it sends, and a line sent again keeps it." With the first prototype it is what makes the order a fence; with the landed rule it already keeps a stalled process's late hand-in below the hand-ins of the changes behind it (the dead and stale ends of the right column, 1,952 and 2,732, are then the left column's 592 and 0).

**Limits.** Two processes, one count, one fault, one stop; the process that stalled sends one line and does not go on. The scripted provider and the prototypes, no real build. The middle column is the run of the earlier findings, the right column one run more (`H409_FRESH=1`); each column was run twice with equal counts (`two-processes.run2.log`, `two-processes-fresh.run2.log`).
