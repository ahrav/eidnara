OUTSIDE explore: candidate sentences for the changes that the findings name

## What I need

Nothing. This is an outside seat's note for the lead, beside its findings: words for each change the findings name, so that a ruling has something to rule on. None of them is ruled, and none stands in a tree.

## What I have

Seat h409 (explore, fields; O3.2). Each block names the finding it serves and where the words would stand in `docs/portable-contract.md` at the tip `3e3647d13c`. The runs that hold them are in `OUTSIDE-explore-result-table.md`.

**1. The fence from a gateway's first `write`** (section "References", behind its last sentence; serves `OUTSIDE-explore-a-held-hand-in-passes-the-retire.md` and `OUTSIDE-explore-the-late-retire-counted.md`). Changes no request and no answer; every landed case answers as before.

> Among the gateways that have sent a `write` of `host_references` for the memory of Bind's workspace and its principal, the one bound last is the writer. A `write` of the source on a gateway bound ahead of it answers `denied` and changes nothing. A host sends a principal's hand-ins and retirements through one gateway at a time, and a process of the host that takes the writing over from another binds a gateway of its own before its first `write`.

And in the action table's row `denied`, behind "For a `write`: the binding does not allow this write of this source, or was made while memory was off; no `reach` makes the write allowed.":

> For a `write` of `host_references` it may also be that a gateway bound later has written for the principal: bind a new gateway and send the write there.

**2. The fence from the Bind on** (in the place of block 1's first sentence; serves the same findings and needs no sentence on a takeover). Parts from `reference-of-its-principal.json`, step 34.

> Among the gateways whose Bind allows a `write` of `host_references` for the memory of Bind's workspace and its principal, the one bound last is the writer, from its Bind on.

**3. The count anew** (section "Write's request", in the place of "A host takes it from a count that does not fall back while the store stands."; serves `OUTSIDE-explore-a-fallen-count-closes-the-key.md`; stands only beside block 1 or 2). Parts from `reference-handed-in-again.json`, step 19, and from the spec's KTD11.

> A host takes it from a count that does not fall back while its gateway stands. A gateway's first `refer` of a key is taken whatever its `order`, where the `write` that last took effect on the key came from a gateway bound ahead of it, or where the gateway has only retired the key.

**4. An answer names the order** (section "Write's answer"; serves the finding on the count and `OUTSIDE-explore-changed-at-the-hosts-own-pair-hides-the-earlier-fields.md`). One optional member on two answers.

> For `host_references`, `changed` and `missing` hold `order`: the order of the reference that stands, or the last order that stood under the key; `missing` holds none where the provider knows no order for the key.

And in the action table's rows `changed` and `missing`, for a `write` of `host_references`:

> Where the answer names an order at or above the one sent, the hand-in did not stand, also where the pair it names is the host's own: take the larger of the count and that order, and hand in above it.

**5. An order on a `retire`** (section "References"; the spec's row under what waits, with the half it does not name). One member on the form `retire`; parts from the case that the planted fault `KeepsAnUnknownRetired` holds.

> A `retire` of `host_references` holds `order`, the host's count as a `refer` holds it. It takes out what was handed in below that order; behind a hand-in at or above it, it answers `changed` with the pair and the order that stand and changes nothing. Where no reference was handed in under the key, the provider keeps that order with a digest of the key, as it does behind a `retire` that took effect, and a `refer` at or below it answers `missing`.

**6. With no change of any rule: three sentences that the landed text lacks.**

In the row `changed`, for a `write` of `host_references` (serves the finding on the fields):

> A pair equal to the host's own does not say that the fields sent are the ones that stand; a host that changed fields at an unchanged revision confirms with a Find of a word that the new fields alone hold.

In the section "Write's request", behind the sentence on the count (serves the finding on the count):

> Where the count has fallen below the order that stands, each `refer` answers `changed`, or `missing` behind a `retire`, until one is above it, and no answer names that order. A host that cannot tell it retires the reference and hands the record in under a new key.

In the row `unavailable`, behind "defer the `retire` unless each such `refer` answers ..." (serves the finding on the held hand-in):

> The same holds across the host's own end: a host writes each `refer` down before it sends it, and a host that starts sends each such `refer` again ahead of any `retire` of its key.

**What each block is held by.** Block 1: the two shortest schedules of the findings, which then end right, and `h409_cases` at 119 of 119. Block 2: the same schedules for one and for two processes, and `h409_cases` at 118. Block 3: the gap table's last column and the rows "count anew". Blocks 4 and 5: the rows "order named". Block 6 changes no run; its second sentence is the run `H409 new key`.
