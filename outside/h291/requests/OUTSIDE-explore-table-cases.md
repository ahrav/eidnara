OUTSIDE explore: table 2, the prototype's cases by what the reader was given: no stale body and no ended reader served by the host, while the Find goes on naming

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h291 (explore, fields), for the source's statement O3.2. The prototype stands at `8f26c6232` on `eid-outside/eid-1/outside-h291-fields` (cut from the default branch's tip `64398ec5b`, no pull request), a debug build on x86_64. The run:

    cargo test --locked -p daemon --test outside_h291_roads a_reference_source -- --nocapture

`1 passed` in 3.94 s at 21:31 UTC on 29 December and again inside the whole file's run at 21:34 (`2 passed` in 9.24 s); the lines below are the second run's, and the first run's cases A to F, H and I were equal word for word. Logs: `~/research/outside/proto-run1.log`, `both-run1.log`.

**The prototype in one paragraph.** A gateway started with `EIDNARA_PROTOTYPE_HOST_REFERENCES=1` lists a third source on a binding of version 2, word for word `{"operations":["find","write"],"retention":"reference","source":"host_references"}`. A `write` of the form `refer` hands in the host's key, its revision and up to 16 fields of permitted metadata (a candidate's bounds) for the binding's principal, and `retire` takes the reference back. The store is the outside seat h224's index, reused (`crates/portable-gateway/src/references.rs`): one JSON file a workspace under `eidnara/portable-references/`, a reference with the members `fields`, `key`, `principal`, `revision` and nothing else. New against h224: no Read and no new outcome (a Read of the source answers `denied`, as one of `host_records` does), and each result of a reference carries a new label, `reference`. Without the switch the build answers every line of table 1 as the tip does (the same test, 11 roads, equal in every cell) and refuses a `refer` with `malformed_request`.

**The host stub** (in the test, `Desk`): it owns twenty documents (title, tags, body, revision, the readers allowed now). Its fetch is an HTTP cache's revalidation: it checks the reader's access first, at the fetch and against the readers as they are at that moment, then compares the revision the caller holds with the current one, and answers same (the body), changed (the current revision and its body), denied or gone. The host gives a reader only what a fetch gave.

| Case | What the Find of the references answered, under the reader's binding | What the host's fetch gave the reader |
| --- | --- | --- |
| A, nothing changed | `{"key":"doc/h291identp03","label":"reference","revision":6,"source":"host_references"}`, report `complete`, `current` | the body at 6, current |
| B, the body changed, store not told | the key at revision 7, which is no longer current | the body at 8, the current revision |
| B, store told (`refer` again, `written`) | the key at 8 | the body at 8 |
| C, the title changed, not told, asked by the old title's word | the key at 8: a hit on a title that the document no longer has | the body at 9, the current revision |
| C, not told, asked by the new title's word | no result: a miss | nothing, and nothing to recheck |
| C, told | old word: no result; new word: the key at 9 | the body at 9 |
| D, the reader's access ended, not told | the key at 9, label `reference` | nothing: the host refused the reader |
| D, told (`retire`, `written`) | no result | nothing |
| E, the document deleted, not told | the key at 10 | nothing: the document is gone |
| E, told (`retire`) | no result | nothing |
| F, a second principal that was handed nothing | no result, report `complete`, `current` | nothing |
| G, 40 references of one word, access to the 32 lowest keys ended, limit 32, not told | 32 results, all of them dead | 0 bodies of 8 readable |
| G, the host's loop with repair (Find, fetch, `retire` what gave nothing, again) | 2 Finds, 32 references retired | 8 bodies of 8 |
| G, 108 references, 100 ended, the same loop | 5 Finds, 100 retired | 8 bodies of 8 |
| H, the gateway ended and the daemon restarted | as A, report `complete`, `current` | the body at 6, current |
| I, a careless host hands the body in as a third field | `written` | (the body now stands in the index file) |

**The two counts the bet asks for.** Bodies given to a reader at a revision that was not the document's current one: 0 of 38 fetches that gave a body. Bodies given to a reader whose access had ended: 0 (the fetch refuses before it reads). So the half "the host rechecks access and fetches the current revision when needed" holds whenever the host fetches at each use, and it holds by the host's doing alone. The other count is the provider's: Finds that named a revision no longer current, a title no longer the document's, a document closed to the reader or a deleted one, before the host told the store: 5 of the 5 cases B, C, D, E, G, and each of them with the report `complete`, `current`.

The table's reports are those of `8f26c6232`; from `3d12d5af7` on the report of the references reads `complete`, `stale` in every case (`OUTSIDE-explore-current-says-nothing-of-the-host.md`).

**The scan** (with the daemon up and the gateways idle, every file under the data root, UTF-8, UTF-16LE and base64): the identifiers 20 of 20 and only in the index file; the titles 17 of 20 and the tags 18 of 20 there (less the renamed title and the two retired references); a body's marker 0 of 20 in every form; the SHA-256 of a body 0 places (7 documents asked); a gateway's log 0 of 20 for every kind. Behind case I the body of document 19 stands in the index file (`bytes: value`): the class's promise rests on what the host hands in. The index at the end: 41,555 bytes, 94 references, 364 receipts (one for each `write` that took effect, with `key`, `principal`, `retired`, `revision`, `write_id`).

**What the ranked search can do with metadata alone.** By construction (20 questions a kind, 5 results each): a title's word finds its document first in 20 of 20, a tag's word in 20 of 20, a word that stands in the body alone in 0 of 20; the same word over candidates of `host_records` that carry the body, of which nothing is kept, in 20 of 20. On the repository's own paraphrase set (the 60 memories and 24 questions of `packages/e2e-tests/tests/fixture-production-search.test.ts`, limit 10), with the first five words of each memory as its permitted metadata: the target first for 9 of 24 and among the ten for 13 of 24, against 12 and 16 of 24 over the whole text sent as candidates. So a pointer costs what its metadata does not say: 3 of 16 found questions on that set, all 20 on the body-only words.

**Where in the code.** `crates/portable-gateway/src/lib.rs` (`with_references`, `references_of`, the capability, `Gateway::write`, the Find's extension of the candidates), `find.rs` (the label on a ranked candidate of the source), `references.rs` (the index), `crates/portable-contract/src/request.rs` (`ReferForm`), `answer.rs` (`Label::Reference`), `crates/daemon/src/bin/eidnara-host.rs` (the switch), `crates/daemon/tests/outside_h291_roads.rs` (both tests).

**Limits.** One debug build, one host, two runs; the stub is a test's struct and no document system; the fetch has no cache, so "a cached fetch that outlives the access" was not built and not met; times were not measured (h224 measured the index at 1,000 to 100,000 references); an erase and a binding with memory off were not run on this prototype; the tool mode and a workspace's delete were run later (`OUTSIDE-explore-find-names-what-the-reader-lost.md`, `OUTSIDE-explore-smallest-ticket.md`).
