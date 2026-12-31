OUTSIDE explore: a host whose count fell back cannot hand a pointer in again, and no answer names the order that stands

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h409 (explore, fields; O3.2). Build: the default branch's tip `3e3647d13c`, host x86_64. The run drives the landed rule as the scripted provider holds it (`crates/portable-conformance/src/scripted.rs`, `fn refer`, line 778 at the tip); the real build serves no `reference` source yet. The test file is on `eid-outside/eid-1/outside-h409-fields` (`crates/portable-conformance/tests/outside_h409.rs`, commit `c5a39d9f3c` and later).

**The sentence.** `docs/portable-contract.md`, lines 1004 to 1006: "`order` is the host's own count of its hand-ins of the key for that workspace identity and principal, and rises with each new hand-in, also where the revision stays. A host takes it from a count that does not fall back while the store stands." The spec #2433, KTD4, adds "such as a clock", and KTD13 "their ids and orders stand, so a host hands in again above its last order". No sentence says what a host does once its count has fallen back, and no answer names an order: `changed` names the pair, `missing` names nothing (the section "References", lines 1053 to 1059; the action table's rows `changed` and `missing`).

**How a count falls back in ordinary use.** A count kept in the host's memory and a restart; the host's own state put back from a copy; a clock stepped back (or stepped forward once: every later hand-in then lies below it until the real time passes it); a second process of the host with a count of its own; a host that began its count anew behind a workspace's delete (KTD13 says the orders stand there).

**The run.** `cargo test --release --locked -p portable-conformance --test outside_h409 -- --ignored --nocapture h409_count` on the branch. One key, one principal. Revision 1 is handed in at the order `gap + 1`; the host's count then stands at 1; the record changes to revision 2 with other fields. What it printed, word for word (log: `~/research/outside/count.log`):

```
H409 count: gap | first answer | Find of the old word, of the new word | sends by the next count, by doubling, by the named order | on a new gateway behind the fence
H409 count: 1 (one hand-in) | changed(revision 1) | Some(1), None | 2 (order 3) | 2 (order 3) | 2 (order 3) | 1 Bind and 1 send (order 2) -> written
H409 count: 10 (ten) | changed(revision 1) | Some(1), None | 11 (order 12) | 5 (order 17) | 2 (order 12) | 1 Bind and 1 send (order 2) -> written
H409 count: 1000 (a thousand) | changed(revision 1) | Some(1), None | 1001 (order 1002) | 11 (order 1025) | 2 (order 1002) | 1 Bind and 1 send (order 2) -> written
H409 count: 1000000 (a million) | changed(revision 1) | Some(1), None | over 200000 (by the rule: 1000001) | 21 (order 1048577) | 2 (order 1000002) | 1 Bind and 1 send (order 2) -> written
H409 count: 86400000 (a day of milliseconds) | changed(revision 1) | Some(1), None | over 200000 (by the rule: 86400001) | 28 (order 134217729) | 2 (order 86400002) | 1 Bind and 1 send (order 2) -> written
H409 count: 31536000000 (a year of milliseconds) | changed(revision 1) | Some(1), None | over 200000 (by the rule: 31536000001) | 36 (order 34359738369) | 2 (order 31536000002) | 1 Bind and 1 send (order 2) -> written
H409 given back (landed): refer(revision 1, order 1001, fields 1) -> written; retire(revision 1) -> written; refer(revision 1, order 2, fields 1) -> missing(); refer(revision 1, order 3, fields 1) -> missing() | Find None
H409 largest order: refer(revision 1, order 9007199254740991, fields 1) -> written; refer(revision 2, order 9007199254740991, fields 2) -> changed(revision 1); retire(revision 1) -> written; refer(revision 2, order 9007199254740991, fields 2) -> missing(); refer(revision 2, order 1, fields 2) -> missing(); an order one above it -> Refused { refusal: MalformedRequest } | Find None
H409 new key: refer(revision 1, order 1001, fields 1) -> written; refer(revision 2, order 2, fields 2) -> changed(revision 1); retire(revision 1) -> written; under the key "doc-1.2": refer(revision 2, order 2, fields 2) -> written | Find of the old word None, of the new word Some(2)
```

**What it shows.**

1. Behind a fallen count the changed record's hand-in is answered `changed(revision 1)`, the Find goes on naming revision 1 under the old fields' word, and no Find names the record by its new fields (`Some(1), None`, 6 of 6 gaps). The store then holds a revision and fields that are no longer the record's, and the one line that could replace them is refused.
2. The table's action for `changed` is "compare the pair it names with the host's own record and decide again under the rules for references", and the contract's only word on the next order is that it "rises with each new hand-in". A host that reads this as the next count needs `gap + 1` sends for one key (2, 11 and 1,001 measured; 200,000 sends did not reach it for the three larger gaps). Doubling the step, which no sentence names, needs 2, 5, 11, 21, 28 and 36 sends a key, and each of them is a `write`.
3. A reader who is given back behind a fallen count is not handed in again: `missing()`, `missing()`, and the Find names nothing. `missing` tells the host "no reference stands under the key" and no order.
4. One hand-in at the largest order (2^53 - 1: a fault of the host, or a sentinel) closes its key for as long as the store stands: every later `refer` is `changed`, behind a `retire` every one is `missing`, and an order one above is `malformed_request`.
5. The contract as landed leaves one way out that costs 2 sends and no probing, and names it nowhere: retire under the old key (a `retire` carries no order and is taken), and hand the record in under a new key. The host then has to carry a second name for its record, and the first key's order and digest stand in the store for good.

**What I would change, smallest first.**

- An answer names the order: `changed` and `missing` of a `write` of `host_references` carry the order that stands or stood last, and the action table says "take the larger of your count and that order, and hand in above it". Measured: 2 sends a key behind every gap (column "by the named order"; in the run this rule is laid over the landed provider by 60 lines of the test file, `Proto`). The real build already holds the number where the answer is made: on the branch of #2435 (`eid/eid-1/2435-anew-reference-rows` at `f848aa6c2a`, read and not run) `crates/daemon/src/kernel_routes/reference.rs`, lines 95 to 108, answers `Stands { revision, order }`, `Retired { order }` and `Done { revision, order }`, so the gateway of T3b would drop a number it is given. It is one optional member on two answers of a version that no release has published.
- Or the gateway bound last begins its count anew (the second prototype, `OUTSIDE-explore-the-gateway-bound-last-as-the-one-writer.md`): 1 Bind and 1 send behind every gap, no member added, and one landed case answers otherwise.
- At the least one sentence in the action table for a count that is behind: today the table reads as "the next count", and the way out by a new key is unsaid.

**Limits.** The scripted provider alone was run; what the real build's row answers is read from the ticket's branch. The gaps are mine; I measured no host's clock. KTD13's case (a count begun anew behind a workspace's delete) cannot be run on the scripted provider as the real build is to answer it: its `Delete` statement leaves a workspace's references standing (`h409_delete` on the branch printed `the delete Ok(None); Find Some(1); refer(revision 2, order 1, fields 2) -> changed(revision 1); refer(revision 2, order 6, fields 2) -> written`), which `OUTSIDE-explore-the-scripted-delete-leaves-references.md` files by itself.
