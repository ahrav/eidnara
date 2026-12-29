OUTSIDE explore: dead references fill the cut: 32 results and 0 of 8 readable documents, until the host repairs at the read (2 Finds for 32 dead, 5 for 100)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h291 (explore, fields), statement O3.2. Prototype on `eid-outside/eid-1/outside-h291-fields` (cut from `64398ec5b`), the lines below at `8f26c6232` and unchanged at `dfd992c67`, debug build, x86_64. The run:

    cargo test --locked -p daemon --test outside_h291_roads a_reference_source -- --nocapture

The test passed in each of six runs between 21:34 and 21:50 UTC on 29 December, the case's lines equal in each (the report's line stands in the last three); log `~/research/outside/proto-run4.log`.

**What I saw.** Forty references of one principal hold one word in their titles (`bulk/00` to `bulk/39`). The host's system then closes the thirty-two lowest keys to the reader and does not tell the store. A Find of the references for that word at the contract's greatest limit, 32, and the host's fetch of each result:

    h291 case G 40 references of one word, 32 ended, limit 32, the store not told: 32 results, 0 bodies given, 8 readable
    h291 report of the references, the store not told, case G: "complete" "stale"

Every result of the cut is dead and the eight documents that the reader may read are behind it. The ranking gives each of the forty one matched term, and the contract orders them "of two candidates that hold equally many, the one whose key is lower in byte order" (what the default branch's build serves), so which references fill the cut is decided by their keys and not by whether they live. Find has no cursor and no offset and `limit` ends at 32, so a host that only trims the answer by its own fetch can give this reader nothing for this query, however often it asks. h224 showed the same starvation for candidates that the host rereads behind the cut (0 of 8 at limit 32) and kept references for the handing principal as the cure; this run shows that the cure holds only while the references are level with the host: a kept reference that died starves the reader in the same way.

**The idea from the other field, built in the stub.** A replicated store that finds a stale replica at a read repairs it at that read. The host's loop with repair: a Find, the fetch of each result, a `retire` of each reference whose fetch gave the reader nothing, and the Find again until none of its results is dead:

    h291 case G the host's loop with repair (Finds, references retired, bodies given): (2, 32, 8)
    h291 case G the same Find behind the repair: 8 results, 8 bodies given, 8 readable
    h291 case G 108 references of one word, 100 ended, the host's loop with repair (Finds, references retired, bodies given): (5, 100, 8)

Two Finds and 32 `retire`s for 32 dead references, five Finds and 100 `retire`s for 100: one Find more for each 32 dead references that match, and each dead reference costs one fetch and one write once. Behind the repair the same Find answers the eight readable documents and nothing else. The loop needs nothing that the prototype lacks: `retire` by the stored pair, which the Find's result carries.

**Where in the code.** `crates/portable-gateway/src/lib.rs`, the Find's extension (each reference of the principal becomes a candidate), and `crates/portable-gateway/src/find.rs`, `candidates` with `rank_counted` (matched terms, then the key); in the test, `repaired` (22 lines) and `Desk::fetch`.

**What I would change, for a ticket on a reference source.** No code in the provider. One sentence in the contract: "Where the host's fetch of a reference's record gives the reader nothing, because the record is gone or the reader's access ended, the host retires that reference before it asks again; a Find of a `reference` source is cut at `limit` among the references as they stand, dead ones among them." And the reference client (or the README's host example) could carry the loop, about 20 lines, so that each host does not find it by starving a reader first.

**What it could not do.** Bound the loop from the provider's side: a principal with thousands of dead references that match pays a Find for each 32 of them at the first query. A cursor in Find would bound it and is a larger change of the contract than a reference source.

**Limits.** One debug build, one host; two shapes (32 of 40 and 100 of 108) with keys laid so that the dead ones sort first, which is the worst order; with dead keys spread evenly the first cut would hold some live results. No time was measured; h224 measured a Find over 1,000 to 100,000 references.
