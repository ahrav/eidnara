OUTSIDE explore: "permitted metadata" is whatever the host hands in: a body sent as a field is kept, up to 4,096 bytes a reference, and what the search finds rises with the words kept

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h291 (explore, fields), statement O3.2. Prototype at `20f4f53e9` on `eid-outside/eid-1/outside-h291-fields` (cut from `64398ec5b`), debug build, x86_64. The run:

    cargo test --locked -p daemon --test outside_h291_roads a_reference_source -- --nocapture

`1 passed` in 8.13 s at 21:52 UTC on 29 December; log `~/research/outside/proto-run6.log`. The lines of case I and of the two rankings that stood in earlier runs (21:31 to 21:50) were equal there.

**What I saw, the leak.** A careless host hands a document's body in as a third field beside the title and the tags. Word for word:

    h291 case I a `refer` whose third field is the body: "written"
    h291 case I places of that body's marker: ["eidnara/portable-references/d644...d394.json: bytes: value"]
    h291 case I a `refer` whose one field holds 4096 bytes: "written"; one byte more: "malformed_request"

Before that write the scan of every file under the data root found a body's marker in 0 of 20 documents in UTF-8, UTF-16LE and base64 and the SHA-256 of a body in 0 places; behind it the body stands in the index. The provider cannot tell a title from a paragraph: a field is a string, and the one bound it holds is a candidate's, 16 fields of at most 4,096 bytes together. So what the class `reference` promises ("no content, no length of content and no digest of content") is true of this build for what the provider adds, and rests on the host for what it is handed: up to 4,096 bytes of a body a reference, and a title, a snippet or a summary that a model made from the body are content by another name. The same holds of table 1's road s for candidates, with the difference that nothing of a candidate is kept.

**What I saw, the price of keeping less.** The ranking is the reference function over the stored fields and nothing else: no index term, no embedding and no digest is made (the index file holds `fields`, `key`, `principal`, `revision` and the receipts). By construction, 20 questions a kind: a title's word finds its document first in 20 of 20, a tag's word in 20 of 20, a word of the body alone in 0 of 20. On the repository's own paraphrase set (60 one-sentence memories and 24 questions in other words, `packages/e2e-tests/tests/fixture-production-search.test.ts`, limit 10), with the first words of a memory as its metadata, a principal for each row:

| Metadata kept | Bytes of the texts kept | Target first | Target among ten |
| --- | --- | --- | --- |
| the first 3 words | 1,048 of 4,559 | 10 of 24 | 11 of 24 |
| the first 5 words | 1,810 | 9 | 13 |
| the first 8 words | 2,948 | 13 | 14 |
| the first 12 words | 4,016 | 13 | 16 |
| the whole text as metadata | 4,559 | 12 | 16 |
| the whole text as candidates of `host_records` (nothing kept) | 0 | 12 | 16 |

Among ten the count rises with every step of words kept, 11, 13, 14, 16, and reaches the whole text's 16 where 88 percent of the text is kept; "first" moves by one to three questions either way on 24, which I read as the set's size and not as an effect. The last row is the road the tip has: a host that sends the text as candidates gets the whole text's ranking and the store keeps nothing, at the price of sending every candidate in every Find.

**The idea from the other field.** A library does not make its catalogue from the books' sentences: a cataloguer assigns subject headings from a list, and the reader finds a book by a word that may stand nowhere in it. The words a reference is found by should be the host's chosen headings, permitted one by one, and not an extract.

**What I would change, for a ticket on a reference source.** Sentences, and one bound in code. (1) "A host hands in no field that holds content of the record or text made from it; a field is a name, a heading or another datum that the host permits the provider to keep", the twin of the contract's "A host sends no `write` of content that the store may not keep". (2) A smaller bound on a `refer`'s fields than a candidate's (I would take 16 fields of at most 512 bytes together, one line in `request.rs`), which makes a body impossible to hand in whole and leaves room for a title and ten headings; the candidates keep 4,096, since nothing of them is kept. (3) The README's host example says that a question whose words stand in the body alone finds nothing over references, and that the road for full-text search of the host's own records is `host_records`.

**What it could not do.** Check that a field is no content. No bound does: 512 bytes hold three sentences.

**Limits.** One debug build, one host; one small set whose memories are one sentence each, so "the first words" are a far larger share of the text than a title is of a document; one cut of words (the first N), no stemming or headings tried; the body-only row is by construction.
