OUTSIDE explore: the receipt of a retired reference keeps the document's identifier, and receipts are 77 percent of the index: 364 for 94 references

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h291 (explore, fields), statement O3.2. Prototype at `dfd992c67` on `eid-outside/eid-1/outside-h291-fields` (cut from `64398ec5b`); the index is the outside seat h224's (`crates/portable-gateway/src/references.rs`, reused). Debug build, x86_64. The run:

    cargo test --locked -p daemon --test outside_h291_roads a_reference_source -- --nocapture

`1 passed` in 5.11 s at 21:50 UTC on 29 December; log `~/research/outside/proto-run4.log`. The counts of references and receipts were the same in the three runs before it that printed them.

**What I saw.** At the end of the test's cases the index file of the workspace, word for word:

    h291 index file d644...d394.json: 41555 bytes; 94 references with the members {"fields", "key", "principal", "revision"}; 364 receipts with the members {"key", "principal", "retired", "revision", "write_id"}
    h291 index file: 9429 bytes of references, 32100 bytes of receipts; the retired keys of documents 6 and 7 stand in [0, 0] references and in [2, 2] receipts
    h291 scan road p ident: UTF-8 20/20, UTF-16LE 0/20, base64 0/20; gateway logs 0/20; files {"eidnara/portable-references/d644...d394.json"}

Two things. (1) The host retired the references of document 6 (the reader's access ended) and of document 7 (the document was deleted). Their identifiers are in no reference any more and still in two receipts each, the `refer` and the `retire`, so the scan finds all 20 identifiers under the data root though 18 references of those documents are left. The identifier of a deleted document, which can be a path or a title in itself, stays for as long as the workspace's index stands; no request removes a receipt, and of the product's commands only the workspace's delete takes the file. (2) Every `write` that took effect leaves a receipt for good, so the index grows with the writes and not with the references: 364 receipts beside 94 references, 32,100 of 41,555 bytes (77 percent). A reference is the one kind of record whose life is made of writes: a `refer` at each new revision of the host's document and a `retire` at each end of access (the loop with repair of `OUTSIDE-explore-dead-references-fill-the-cut.md` alone wrote 132 of these receipts). The file is read whole at each Find and rewritten whole at each `write` (h224 measured that at 1,000 to 100,000 references), so the receipts are paid at every request.

**Where it comes from.** The contract's rule for a write sent again: "What tells a `write` sent again is kept for as long as the store stands", and for memory the receipt is a row of the daemon's store beside a record that is kept as well. For a reference the same rule keeps more than the class allows to outlive the record: the class keeps "identifiers and the metadata the host permits", and a retired reference is no longer one that the host permits.

**The idea from other fields.** A database truncates its log at a checkpoint, and payment interfaces keep an idempotency key for a stated time (a day, in the best known one) and not for the store's life. A receipt that holds the key in a form that does not read back, and that ends with a bound, keeps the promise "a write sent again takes no further effect" for the time in which a retry can come.

**What I would change, for a ticket on a reference source.** Two sentences and about ten lines. "A `write` to a `reference` source is known again for [a stated time or the last N writes of the principal]; behind that a write sent again is a first write", which for `refer` (an upsert of the same pair) and `retire` (which then answers `missing`) is harmless. And: the receipt holds a digest of the key under a secret of the store, not the key, so a retired identifier leaves the file with its reference. Or the ticket states the opposite in the contract, that the identifier of a retired reference is kept in its receipts, so that a host does not use an identifier that says something by itself.

**What it could not do.** With the receipts kept for the store's life, as the contract's sentence has it today, a reference source cannot forget an identifier, and its index's size is the number of writes ever made.

**Limits.** One debug build, one host; the bytes are of one test's mix of writes (230 `refer`, 134 `retire`), not of a host's day. I did not build the bounded receipt; a later commit builds an index that keeps no receipt at all, because the host's revision orders the writes, and closes a fault of the receipts beside (`OUTSIDE-explore-late-refer-rolls-back.md`).
