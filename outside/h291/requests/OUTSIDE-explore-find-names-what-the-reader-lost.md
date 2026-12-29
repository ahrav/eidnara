OUTSIDE explore: a Find of references goes on naming a document to a reader whose access ended, and in the tool mode no host stands between

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h291 (explore, fields), statement O3.2. Prototype at `389503b4f` on `eid-outside/eid-1/outside-h291-fields` (cut from `64398ec5b`), debug build, x86_64. The run:

    cargo test --locked -p daemon --test outside_h291_roads a_reference_source -- --nocapture

`1 passed`, three runs (21:31, 21:34, 21:42 UTC on 29 December), these lines equal in each; log `~/research/outside/proto-run3.log`.

**What I saw.** The host handed twenty references in for the principal `ada`, then closed document 6 to her in its own system and did not tell the store. Word for word:

    h291 case D access ended, the store not told: ["doc/h291identp06@9 label \"reference\" -> nothing: the host refused the reader"]
    h291 case D the probes by which a Find still names the document to that reader: ["h291titlep06", "gantry", "pier 6", "h291tagxp06"] of ["h291titlep06", "gantry", "pier 6", "h291tagxp06", "gimlet", "zebra"]
    h291 case D the host tells the store: retire "written"
    h291 case D access ended, the store told: []; probes that name it: []

So the host's fetch gave her nothing (0 bodies), and the statement's half "the host rechecks access" held. But each Find under her binding whose query holds a word of the stored title or tags still answered the document's key: 4 of the 4 probes that are words of its permitted metadata, 0 of the 2 that are not (a word of its body, a word of nothing). A reader who may no longer read a document can still learn that it exists and read its title and tags out of the catalogue one word a Find, for as long as the reference stands. Behind the host's `retire`: 0 of 6.

In the line mode this is the host's to close: it holds a Find's answer back until its own fetch has passed for the reader, as the stub does. In the tool mode nobody can: the tool caller's Find is one Find under the launch's binding and its answer is returned whole. The same build in the tool mode, bound for `ada` with the references' source, word for word (the three text blocks of the reply):

    {"request_id":"call-1","results":[{"source":"host_references","key":"doc/h291identp03","revision":6,"label":"reference"}],"sources":[{"source":"host_references","outcome":"complete","freshness":"current"}]}
    Do not resend; the binding does not allow the request.
    reference: The store holds the record as disputed, or the build could not tell its caution. Treat it with the most caution: rely on it only where another source confirms it, and do not take the word as proof of a dispute.

The result reaches the caller with no host between, beside two sentences that are wrong for a pointer: the first is the sentence of a denied Find, by the tip's own rule for a Find that asks no `memory` (the README: "A well-formed Find that names no `memory` is told what a denied one is", held by the test `a_launch_that_allows_host_records_lets_no_call_send_one` and right while no other source can have a result there; the branch's roads test prints it at the tip's own Find of `host_records` alone), and the second is the row of an unknown label, which reads as `disputed`. No word tells the caller to ask the host for the record.

**Where in the code.** `crates/portable-gateway/src/lib.rs`, the Find's extension by `references::held(&index, &binding.scope.principal)`: every reference that the principal was handed is ranked, whatever the host knows by now. `crates/portable-gateway/src/tools.rs`: `result` takes `of_memory` from the report of `memory` alone, and `label_step` gives every word but `inferred` and `outdated` the row of `disputed`. The contract, "Open answers": "an unknown label as `disputed`".

**The idea from the other field.** An enterprise search engine calls what the index holds early binding (who may see what, as of the hand-in) and the check at the source late binding; an engine that keeps both trims every result by the source before a reader sees it, because the index is always the older of the two. A library's catalogue has the same shape: the card may be read by whoever is let into the catalogue room, so the room, not the stacks, is where a reader's leaving has to be acted on.

**What I would change, for a ticket on a reference source.** Three sentences and one small rule in code. (1) "A host shows a reader no result of a `reference` source before its own fetch of the record has passed for that reader." (2) "The host retires a reference when the principal's access to the record ends or the record is deleted." (3) "The tool mode serves no `reference` source", in `tools.rs` as a refusal at the launch of a Bind whose `sources` names one (about 5 lines), since there no host stands between the Find and its reader; or, if it is to be served there, a row for the label and a sentence that follows the sources that were searched. What the ticket could not do: close the window between the host's change and its `retire` from the provider's side, since the provider is never told; a lease bounds it (`OUTSIDE-explore-lease-on-a-reference.md`).

**Limits.** One debug build, one host, three runs; a stub host; six probes on one document. The tool-mode call is one Find on the prototype; h224's `8f6fe630a` printed the tool mode's sentences on its own prototype, with a Read, at an earlier base.
