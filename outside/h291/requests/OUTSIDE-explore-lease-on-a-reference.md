OUTSIDE explore: a lease on a reference ends a closed document in the Find's answers within one lease though nobody told the store (3 of 3 probes to 0 of 3), at the price of a renewal for each reference

## What I need

Nothing. This is an outside seat's finding for the lead: an idea from another field with its prototype and a measured comparison.

## What I have

Seat h291 (explore, fields), statement O3.2. The prototype's lease stands at `d213f4fb3` on `eid-outside/eid-1/outside-h291-fields` (cut from `64398ec5b`): production +50 -4 in three files (`crates/portable-gateway/src/references.rs` +25 -3, `lib.rs` +20 -1, `crates/daemon/src/bin/eidnara-host.rs` +5). Debug build, x86_64. The run:

    cargo test --locked -p daemon --test outside_h291_roads a_lease -- --nocapture

`1 passed` in 3.70 s at 22:01 UTC on 29 December and again inside the whole file's run (`3 passed` in 16.26 s); the two runs' lines are equal but for 64 and 69 ms in the first. Logs: `~/research/outside/lease-run1.log`, `all-run1.log`.

**The problem it answers.** `OUTSIDE-explore-find-names-what-the-reader-lost.md`: a Find of references goes on naming a document to a reader whose access ended, until the host retires the reference; and a host learns of an ended access only where its own system tells it, or at the next fetch. A host that is down, or whose document system changes a permission without a hook, never sends the `retire`. The first prototype has no answer from the provider's side.

**The idea from the other field.** A distributed file cache does not rely on reaching every holder of a cached copy to take it back: each copy is held under a lease, and a holder that is not renewed stops using it when the lease ends (Gray and Cheriton's leases; a Kerberos ticket and a DNS record's time to live are the same shape). For a reference: the provider keeps the time of each hand-in, and a gateway whose launch names a lease passes over a reference that was handed in longer ago. The host hands in again, within the lease, what the reader may read now. It needs no list of what ended: what it does not renew ends by itself.

**The comparison.** One index, twenty references handed in for the reader, the reader's access to document 6 then ended in the host's system, and the host never tells the store. Two gateways over that index, one with a lease of 1,500 ms and one without (the first prototype's behaviour), asked the same three probes (two words of the closed document's title and one of its tags) and the title of a readable document. Word for word:

    h291 lease of 1500 ms, 64 ms behind the hand-in: probes that name the closed document, of 3: with the lease 3, without 3; results for a readable document's title: with 1, without 1
    h291 lease of 1500 ms, 1800 ms behind the hand-in: probes that name the closed document, of 3: with the lease 0, without 3; results for a readable document's title: with 0, without 1
    h291 lease: the host handed in again the 19 documents that the reader may read; then: probes that name the closed document, of 3: with the lease 0, without 3; results for a readable document's title: with 1, without 1
    h291 lease: what the reader is given for the closed document's title: with the lease [], without ["doc/h291identp06@9 label \"reference\" -> nothing: the host refused the reader"]
    h291 lease: the index behind the first hand-in (references, receipts, bytes): (20, 20, 5316)
    h291 lease: the index behind one renewal (references, receipts, bytes): (20, 39, 7248)

| | Without a lease | With a lease of 1,500 ms |
| --- | --- | --- |
| Probes that name the closed document inside the lease | 3 of 3 | 3 of 3 |
| Behind the lease, the host silent | 3 of 3, for as long as the index stands | 0 of 3 |
| A readable document behind the lease, before the host renews | found | not found |
| A readable document behind the host's renewal | found | found |
| Writes of the host in each lease, for N readable references | 0 | N (19 here) |
| The index after one renewal | 20 receipts | 39 receipts, 5,316 to 7,248 bytes |

So the lease turns "until the host tells the store" into "within one lease", from the provider's side and with no word from the host, and it turns a host's silence from the unsafe side (the Find names what ended) to the safe one (the Find names nothing).

**Its price, measured in the same run.** (1) A readable document is not found behind the lease until the host renews: a host that falls behind loses its readers' results, not their privacy. (2) One `write` for each readable reference in each lease; with the receipts as the contract has them ("kept for as long as the store stands") each renewal leaves a receipt for good, 19 receipts and 1,932 bytes a renewal here, so a lease needs the bounded receipt of `OUTSIDE-explore-receipt-keeps-the-identifier.md`, a renewal that is no `write` (one request that renews all of a principal's references by their keys), or the index of `OUTSIDE-explore-late-refer-rolls-back.md`, in which the revision orders the writes and three renewals of nineteen references left 0 receipts. (3) The provider reads a clock: the lease is counted by the gateway's wall clock at the hand-in and at the Find, so a clock set back lengthens it; the store's other deadlines have the same exposure (h103 and h254 walked those).

**Where in the code.** `crates/portable-gateway/src/references.rs`: `Held::handed_ms` (a fifth member of a reference, the provider's own datum and nothing of the record's content), `now_ms`, and `held`, which passes over a reference past the lease; `lib.rs`: `with_reference_lease`; the launch variable `EIDNARA_PROTOTYPE_REFERENCE_LEASE_MS` in `eidnara-host.rs`. Without the variable a reference is found for good, and the other two tests of the file print what they printed before but for the new member.

**What I would change, for a ticket.** Not in the smallest ticket: it adds a clock and a renewal protocol. As the ticket behind it, if the lead takes the finding on the closed document as one that the host's three sentences do not settle: the lease as a fixed word of the build in Bind's capability (so a host knows how often to renew), the sentence "a reference that the host has not handed in again within the lease is no result", and the receipt's bound. What it could not do: shorten the window below the lease, or tell an ended access from a late host.

**The lease with the order by revision** (`OUTSIDE-explore-late-refer-rolls-back.md`), run at the branch's later head for a principal of its own (22:38 UTC, `lease-run2.log`): behind the lease a readable document has 0 results; a renewal of the same pair answers `written`; behind it the document has 1 result and the closed one 0; and the principal's entries are 20 references, 0 receipts, 3,244 bytes. So under that order a renewal costs a `write` and no growth.

**Limits.** One debug build, one host, two runs; one lease length; a sleep of the test's own and no moved clock; twenty references. The times are the test's own `Instant`, not the provider's clock. A reference past its lease is passed over and stays in the file, with its identifier and fields, until the host retires or replaces it: the prototype collects nothing.
