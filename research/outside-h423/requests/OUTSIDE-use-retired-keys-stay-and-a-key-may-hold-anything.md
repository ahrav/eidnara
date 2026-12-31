OUTSIDE use: at the day's end 87 of 87 retired keys are still known to the provider, no request and no documented act takes one out, and no sentence says what a key may hold

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h423 (use, usability; O3.2). Build: the default branch's tip `4a6ff1b9eb`, host x86_64, on the scripted provider (`ScriptedProvider::optional_operations().with_write()`), the one thing at the tip that serves `host_references`. This is a finding on the documents, for the time before a build serves the source: the store's side is #2435's, and seat h409 filed that the scripted provider's delete of a workspace leaves its pointers.

**What the documents say.** `docs/portable-contract.md`, 1630 to 1632: "Behind a `retire` a provider keeps the workspace, the principal, the key or a digest of it, and the order, and nothing else of the reference, for as long as the store stands." 1632: "A host hands in no field that holds content of the record or text made from it." Of the key: 1158, "A key is an opaque string of 1 to 512 bytes", and 1593, "the host's own key, and not a name to trust". The section Deployment (1965 to 2190), which gives the operator's erase of one record, the delete of a workspace's memory and the archive, holds the word "reference" 0 times (`sed -n '1965,2190p' docs/portable-contract.md | grep -c -i reference`), and the README names the source once, in no section on removing what is stored.

**What I saw.** At the end of the scripted day (`cargo run --offline --bin day -- letter <dir>` in `research/outside-h423/second` on the branch `eid-outside/eid-1/outside-h423-usability`; the same under the two other readings) the program counts, from outside, the keys that the host handed in and that stand no more: the six of carol, who left, one that was closed to bob, and 80 of records that a job removed. For each it sends, under that principal, a hand-in at order 0, which is `missing` for a key that stands retired and `written` for one the provider never knew (`cargo run --offline --bin probe`, part A: `{"refer":{...,"key":"doc-1","order":0,...}}` answered `{"outcome":"missing","request_id":"w-10"}` behind the `retire`, and `"key":"doc-never-2"` at order 0 answered `"outcome":"written"`). `day-letter.census`, equal in two runs and in the three readings:

```
keys handed in that stand no more: 87; of them the provider still answers `missing` to a hand-in at order 0 (it knows the key): 87
```

That is what line 1630 says, and it held. What a host's developer cannot learn from the documents is what follows from it:

1. **Nothing takes a retired key out.** The contract has no request for it, and Deployment says nothing of pointers: whether an operator's erase, the delete of a workspace's memory or an archive reaches a pointer that stands, or the key, the principal and the order kept behind a `retire`. For carol, whose access ended, the provider holds her principal's name beside six of the host's keys until the store itself goes.
2. **No sentence says what a key may hold.** The ban at 1632 names fields alone. A host whose natural key is a path or a title (`/home/carol/appeal-against-dismissal.docx`) hands in, as the identifier, text that it may not hand in as a field, and that key is the one thing that stays behind a `retire`.
3. **The line between metadata and content is not drawn for the commonest field.** 1627: "identifiers and the metadata the host permits"; 1632: no "content of the record or text made from it". A title is on neither side by the text.

**Three fresh readers** (three helper sessions with the documents alone; `research/outside-h423/out/readers/`). Asked what the provider keeps behind a `retire`: 3 of 3 quoted 1630 to 1632, sure, and 2 of 3 added unasked that no request removes it. Asked whether a key may be the record's file path: 3 of 3 wrote that nothing forbids it, 3 of 3 found "no sentence", and 3 of 3 chose an opaque id all the same, "for two reasons of my own" (reader two): the key stays behind a `retire`, and a path changes at a rename. 3 of 3 listed among their stops that Deployment says nothing of what an erase, a workspace's delete or an archive does to pointers. Reader two listed: "a title is placed on neither side". They are sessions of language models and no persons.

**For and against O3.2.** For: what stands behind a `retire` is an identifier, an order and the names of the workspace and the principal, as the statement allows, and nothing of a field (87 of 87 retired keys were found by none of their fields' words). Against, or beside it: the identifiers of an access that has ended are kept with no end and no act that ends them, and the text lets the identifier be the very text that a field may not hold.

**Where it stands.** Lines 1158, 1593, 1627 to 1633 and the section Deployment. The scripted provider does what 1630 says (its own test `a_retired_reference_leaves_its_order_and_no_receipt`). No code is at fault.

**What I would change.** (1) At 1632, one sentence: "A host chooses a key that holds no content of the record, no text made from it and no name that it would not leave in the store, since the key or a digest of it stays behind a `retire`." (2) In the same paragraph, one clause that puts a title and labels on the side of metadata, or on the other. (3) In Deployment, with the change that makes a build serve the source: for the erase, the delete of a workspace's memory and the archive, one sentence each on whether it reaches a pointer that stands and what is kept behind a `retire`. The third is a row for #2435 and no work of mine.

**What this leaves unestablished.** A real build: none serves the source, so no operator's command was run against a pointer. Whether "or a digest of it" is what a build will keep; the scripted provider keeps the key itself.
