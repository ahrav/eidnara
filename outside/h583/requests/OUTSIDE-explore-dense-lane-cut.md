OUTSIDE explore: the dense lane is cut ahead of the expiry too: from 64 expired approaches nearer to the query, a live record that the dense lane alone brings is lost, and the answer says `Complete`

## What I need

Nothing. This is an outside seat's finding for the lead. It closes the limit "the fixture declares no dense lane" of the finding OUTSIDE-explore-expired-rows-take-lane-places, with vectors that I made up.

## What I have

Seat h583 (explore, fields), for the source's statement O3.1. Base: the default branch at `4660e6fa98794ec18b45ca6887db35b3507e9959`, host x86_64. Branch `eid-outside/eid-1/outside-h583-fields` at `074cfce74a`; the 66 printed lines stand in `outside/h583/dense-sweep-debug.log`.

**What I saw.** The dense lane of `retrieval.query` takes the k nearest rows, 64 at `QueryRouteLimits::production()`, ahead of claim validation, as the lexical lane takes its 128. An expired approach whose row is among the 64 nearest holds a place of the lane until `select` drops it. Two consequences in the fixture:

1. Where the 64 nearest rows are expired approaches, the dense lane brings no live record, so the answer rests on the lexical lane alone: empty from 128 expired approaches on, as in the first finding.
2. A live record that shares no word with the query, which the dense lane alone can bring, is in the answer with 63 expired approaches nearer to the query and missing with 64. At 64 both lanes say `Complete` and the answer says `degraded: false`: no member of the answer tells that a place went to a record whose time has run out. The lexical lane's loss at 125 is at least told by `accepted_bound`; this one is told by nothing.

**The run.** Test `h583_expired_sweep_with_a_dense_lane` in `crates/daemon/tests/query_route.rs` on my branch, command `cargo test --locked -p daemon --test query_route h583_expired_sweep_with_a_dense_lane -- --nocapture`. The store is the one of the first finding (the ticket's fixture: the live memories `live-1` and `live-2` that say `zeta`, the fixture's own `third`, "Short names win.", which does not, and E rejected approaches that say `zeta` and expire at the search's instant). The search is `zeta` at the production limits with the dense lane declared (`ExhaustiveProducer`, k 64), at the instant of expiry. The vectors are mine, of 8 dimensions, in three cases: the expired approaches' rows hold the query's own vector and every other row one far from it (`expired nearer`); the two live memories' rows hold the query's vector and every other row the far one (`live nearer`); the expired approaches' rows hold the query's vector, the rows of `third` one between the two, every other row the far one (`third by the dense lane alone`). `one pass` is `admit_lanes` then `select`, which is the tip's `execute` word for word; `prototype` is my branch's `execute`.

Printed, one pass (the tip), the records that the answer names:

| E expired | expired nearer | live nearer | third by the dense lane alone |
| --- | --- | --- | --- |
| 0, 40 | live-1, live-2, third | live-1, live-2, third | live-1, live-2, **third** |
| 61, 62, 63 | live-1, live-2 | live-1, live-2, third | live-1, live-2, **third** |
| 64 | live-1, live-2 | live-1, live-2, third | live-1, live-2 (third missing; lanes `Complete`, `Complete`; `degraded=false`) |
| 96, 124 | live-1, live-2 | live-1, live-2, third | live-1, live-2 |
| 128, 160, 250 | **none** (`entries=0`; lexical `Incomplete accepted_bound`, dense `Complete`; `degraded=true`) | live-1, live-2, third (`degraded=true`) | **none** |

In the first two cases `third` holds the far vector with every other row that is neither near nor expired, so it is named where the order of the identifiers among those ties puts one of its rows into the 64; only the third case is about it.

Two lines word for word:

`H583-DENSE E=64 third by the dense lane alone, one pass: rows=143 (of expired approaches that say zeta 64, of live memories 4) entries=4 names=["live-1", "live-2"] truncated=false degraded=false statuses=[Undeclared, Complete, Complete] expired_dropped=64`

`H583-DENSE E=128 expired nearer, one pass: rows=271 (of expired approaches that say zeta 128, of live memories 4) entries=0 names=[] truncated=false degraded=true statuses=[Undeclared, Incomplete { reason: "accepted_bound", also: [] }, Complete] expired_dropped=128`

So the dense lane gives a live memory back behind 128 expired approaches only where that memory is among the 64 nearest rows (`live nearer`). Where expired approaches are nearer, it does not, and 64 of them are enough to take every place of the lane.

**My prototype and this cut.** The prototype of OUTSIDE-explore-second-pass-prototype widens the lexical lane alone. In the run it gives `live-1` and `live-2` back in every case from 128 on, and it does not give `third` back at 64 or above: `H583-DENSE E=64 third by the dense lane alone, prototype: ... names=["live-1", "live-2"] ... statuses=[Undeclared, Complete, Complete]`. A second pass of the dense lane with a wider k where validation dropped expired rows of that lane would be the same loop; I did not build it, since the dense lane gives no sign that it was cut.

**Limits.** The vectors are made up, and the three cases are the three orders that decide the outcome, not a measure of how a real embedding model ranks a project's expired approaches against its live memories; an expired approach about the subject of a query is plausibly near it, and I did not measure that. One run a case, debug build, no timing.

**What I would change.** The same as in the first finding, and this run moves its weight: a second pass mends the lexical lane, whose cut the answer reports, and leaves a cut that nothing reports. The typed field does both at once: with the instant of expiry as a number beside the row, the dense lane's own page judgement ("the dense oracle judges each page it scores") can leave an expired row out before it counts toward k, as the lexical lane's statement can.
