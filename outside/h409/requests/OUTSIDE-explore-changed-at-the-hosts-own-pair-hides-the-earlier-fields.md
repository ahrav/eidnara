OUTSIDE explore: a hand-in of new fields at an unchanged revision is answered with the host's own pair, and the earlier fields stand

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h409 (explore, fields; O3.2). Build: the default branch's tip `3e3647d13c`, host x86_64; the landed scripted provider; the test file `crates/portable-conformance/tests/outside_h409.rs` on `eid-outside/eid-1/outside-h409-fields`.

**What I saw.** A record's metadata changes while its revision stays (a title taken out of a pointer, a label changed, a path moved: the contract provides for it, "rises with each new hand-in, also where the revision stays"). The host hands the pair in again with the new fields. Where its order is not above the last one, the answer is `changed` with the pair that stands, and that pair is the host's own: same key, same revision. The answer is the same in every member as the answer to a host whose hand-in simply lost a race to an equal one. The earlier fields stand, a Find goes on matching them, and nothing matches the new ones.

`cargo test --release --locked -p portable-conformance --test outside_h409 -- --ignored --nocapture h409_count`, word for word:

```
H409 fields (Landed): refer(revision 1, order 1001, fields 1) -> written; refer(revision 1, order 2, fields 2) -> changed(revision 1) | Find of the old word Some(1), of the new word None
H409 fields (Named): refer(revision 1, order 1001, fields 1) -> written; refer(revision 1, order 2, fields 2) -> changed(revision 1, order 1001) | Find of the old word Some(1), of the new word None
```

The action table's row for `changed` reads: "For a `write` of `host_references`: this send changed nothing; compare the pair it names with the host's own record and decide again under the rules for references." A host that does so finds the two pairs equal. Nothing in the answer tells it that its fields did not replace the earlier ones.

**Counted over every small schedule.** `H409_EVENTS=5 H409_FAULTS=1 cargo test --release --locked -p portable-conformance --test outside_h409 -- --ignored --nocapture h409_schedules` (one key, one reader, up to five changes of the record, one line lost, taken with its answer lost or held by its gateway, one restart of the host; log `~/research/outside/schedules-e5-f1.log`). For a host that follows the action table and keeps neither its count nor its unanswered lines across its restart, and reads `changed` at its own pair as "my pair stands":

```
H409 schedules: landed, loses count and lines | events 5 | 18929 schedules | Agrees/open 47, Agrees/settled 10321, Dead/settled 470, Stale/open 3798, Stale/settled 1049, Lost/open 3216, Lost/settled 28 | 1 s
H409 shortest Stale that the host holds as settled (landed, loses count and lines, events 2):
H409   Change: the record is at revision 1 with fields 1, open to the reader
H409     refer(revision 1, order 1001, fields 1) -> no answer (taken, its answer lost); the host ends here
H409   Fields: the record is at revision 1 with fields 2, open to the reader (the host is down)
H409   the host starts again: its count stands at 0, and it keeps 0 hand-ins with no answer
H409     refer(revision 1, order 1, fields 2) -> changed(revision 1)
H409   at rest: the record is at revision 1 with fields 2, open to the reader; a Find names revision 1; the host holds the key as settled
```

`Stale/settled` is the count of schedules that end with the store naming another revision or other fields than the record's while the host holds the key as settled: 1,049 of 18,929 with one fault, 39,227 of 956,601 with two (`~/research/outside/schedules-e5.log`). A host that reads every `changed` as "hand in again at the next count" (the row "careful") still ends there in 235 and 5,662, and ends "open" (it knows, and has no order that passes) in 6,011 and 468,167.

**Against the statement.** O3.2's first half is "identifiers and permitted metadata alone". Here the store keeps metadata that the host no longer permits for the record (the earlier fields), a Find matches a reader's words against it, and the host has taken every action the table names. For a host whose count never falls back the case does not arise (0 of 15,028 and 0 of 467,874 for the row "landed, keeps count and lines"), so the finding is the pair of facts: a count can fall back (`OUTSIDE-explore-a-fallen-count-closes-the-key.md`), and when it has, this answer hides it.

**Where it stands.** `docs/portable-contract.md`, the section "References": "Any other `refer` answers `changed` with the pair that stands"; the action table's row `changed`; `crates/portable-conformance/src/scripted.rs`, `fn refer`, the last `let Some(next) = next else` (the answer is made from `stands.revision` alone).

**What I would change.** The same member as in the finding on the count: `changed` names the order that stands. With it the host sees `order 1001` against the 2 it sent and knows that its hand-in did not stand (the second line above); over the same schedules the rule "order named" leaves 0 such ends for a host that keeps its count and 235 of 16,602 for one that loses it, each of which needs a line of the ended host that reaches the store behind its successor's (the fence closes those: `OUTSIDE-explore-the-gateway-bound-last-as-the-one-writer.md`). Without a member: a sentence in the row `changed` that a pair equal to the host's own does not say that the fields sent are the ones that stand, and that a host which changed fields at an unchanged revision confirms by a Find of a word of the new fields.

**Limits.** One key and one reader; the scripted provider alone. The host's reading of `changed` at its own pair is my reading of the table's sentence; the row "careful" is the other reading, and both are counted.
