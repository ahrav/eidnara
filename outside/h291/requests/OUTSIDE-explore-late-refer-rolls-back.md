OUTSIDE explore: a `refer` that arrives late rolls a reference back and brings a retired one back; where the host's revision orders the writes neither happens, and the index keeps no receipt (11,673 to 3,223 bytes)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

A fault of the stored-reference prototypes (h224's index, which mine reuses), with an idea from another field, its prototype and a measured comparison. Seat h291 (explore, fields), statement O3.2. Branch `eid-outside/eid-1/outside-h291-fields` (cut from `64398ec5b`), commit `6d63e1ac7`: production +121 -2 (`crates/portable-gateway/src/references.rs` +96 -1, `lib.rs` +20 -1, `crates/daemon/src/bin/eidnara-host.rs` +5), behind a launch variable of its own. Debug build, x86_64. The run:

    cargo test --locked -p daemon --test outside_h291_roads the_hosts_revision -- --nocapture

`1 passed` in 2.50 s at 22:25 UTC on 29 December and again inside the whole file's run (`4 passed` in 18.76 s); the twelve lines below were equal in both. Logs: `~/research/outside/order-run1.log`, `all-run5.log`.

**The fault.** A `refer` is an upsert: h224's index replaces the principal's reference of a key with whatever `refer` comes, and its receipts guard one thing, the same `write` sent again under its own `write_id`. Nothing orders two different writes of one key. A host hands in a document's revisions from a queue, from two workers, or again after a restart under new ids, so an older write can arrive behind a newer one. One sequence for the principal `ada` on the first prototype's index, word for word:

    h291 order by receipts: a `refer`, and the same sent again under its `write_id`: "written", "written"
    h291 order by receipts: revision 8 of a document handed in ("written"), then revision 7 arriving late under a `write_id` of its own: {"key":"doc/h291identp04","outcome":"written","request_id":"w","revision":7}; a Find then names revision 7
    h291 order by receipts: a `retire`, and the same sent again under its `write_id`: "written", "written"
    h291 order by receipts: a `refer` of the retired pair arriving late under a `write_id` of its own: "written"; results of a Find for its title then: 1
    h291 order by receipts: a `refer` of that key at a newer revision, the document having come back: "written"
    h291 order by receipts: behind a `retire` of document 7 and three renewals of the nineteen others (references, receipts, tombstones, bytes of them, entries that hold document 7's key): (19, 84, 0, 11673, 2)

Two wrong states, each reached by one late line: the reference went back from revision 8 to 7 with the older title and tags (and the Find names 7), and a reference that the host had retired, because the reader's access ended or the document was deleted, is found again (1 result). The second is the fault of `OUTSIDE-explore-find-names-what-the-reader-lost.md` made permanent: the host believes that it retired the reference.

**The idea from the other field.** A conditional write: a store that keeps a version with a record takes a write only if it is not older than what it holds (an HTTP `If-Match`, a version column, a register where the higher version wins), and a delete leaves a tombstone for a bounded time so that a write from before the delete does not undo it. A reference already carries the version: the host's own revision. So the revision can order the writes, and then no receipt is needed: the same `refer` sent again finds its own state, and an older one is told `changed`.

**The comparison.** The same sequence for the principal `eve` through a gateway launched with `EIDNARA_PROTOTYPE_REFERENCE_ORDER=revision`, over the same workspace's index:

    h291 order by revision: a `refer`, and the same sent again under its `write_id`: "written", "written"
    h291 order by revision: revision 8 of a document handed in ("written"), then revision 7 arriving late under a `write_id` of its own: {"key":"doc/h291identp04","outcome":"changed","request_id":"w","revision":8}; a Find then names revision 8
    h291 order by revision: a `retire`, and the same sent again under its `write_id`: "written", "missing"
    h291 order by revision: a `refer` of the retired pair arriving late under a `write_id` of its own: "missing"; results of a Find for its title then: 0
    h291 order by revision: a `refer` of that key at a newer revision, the document having come back: "written"
    h291 order by revision: behind a `retire` of document 7 and three renewals of the nineteen others (references, receipts, tombstones, bytes of them, entries that hold document 7's key): (19, 0, 1, 3223, 0)

| | Receipts (h224's index, the first prototype) | The revision orders |
| --- | --- | --- |
| The same `refer` sent again | `written` | `written` |
| An older revision arriving late under another `write_id` | `written`: the reference goes back to 7 | `changed`, names 8: nothing changes |
| A `retire` sent again | `written` | `missing` ("the record is gone": the caller drops the key) |
| A `refer` of a retired pair arriving late | `written`: the retired reference is found again | `missing`: not found |
| The document comes back at a newer revision | `written` | `written` |
| The principal's entries after 86 lines of `write` for 19 references | 84 receipts, 11,673 bytes | 0 receipts, 1 tombstone, 3,223 bytes |
| Entries that hold the retired document's identifier | 2 | 0 (a SHA-256 of it in the tombstone, for a day) |

So ordering by the revision closes both faults, takes the receipts away, which were 77 percent of the index (`OUTSIDE-explore-receipt-keeps-the-identifier.md`), and makes a lease's renewals free of growth (`OUTSIDE-explore-lease-on-a-reference.md`): three of the four problems that the earlier requests left with the ticket.

**Its price.** (1) The contract's sentences on a write sent again do not hold for the source as they stand: a `retire` sent again answers `missing` and not `written`, and a `write_id` is correlation alone, so the ticket states the source's own rule ("a `refer` takes effect where its revision is not below the held one; a `retire` of a key that is not held answers `missing`"). (2) The host's revisions must rise: a host whose revision is a hash or a random token cannot be ordered, and for it the ticket would need the pair the caller read, as `correct` has it. (3) A tombstone holds a digest of the key for a day (a constant of the prototype): a guess of the identifier can be confirmed against it in that time, and a `refer` of a retired pair that arrives later than a day is a first write. (4) A `refer` at the held revision with other fields replaces them; I took that as the host's renewal.

**Where in the code.** `crates/portable-gateway/src/references.rs`: `ordered`, `Tombstone`, `TOMBSTONE_MS`, and `write`'s branch on `by_revision`; `lib.rs`: `with_references_ordered_by_revision`. Without the variable the index is as it was (the other three tests of the file print what they printed, but for 16 bytes of an empty list in the file).

**What I would change, for a ticket on a reference source.** Take the order by revision as the source's write rule from the start, in the place of the receipts: it is +121 lines against the receipts' part of h224's index (about 30 lines, which then go), it needs two sentences in the place of the section "A write sent again" for this source, and it is the one of the two that is safe against a late line. Hold it by a case file with a late `refer` behind a newer one and behind a `retire`.

**Limits.** One debug build, one host, two runs; one sequence of 86 lines of `write`; no two gateways writing at once (the index's lock is h224's and was not stressed here; h224 measured two gateways handing in at once); the day of a tombstone was not waited for, and no clock was moved.
