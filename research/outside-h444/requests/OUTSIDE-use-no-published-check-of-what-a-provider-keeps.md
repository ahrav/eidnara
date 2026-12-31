OUTSIDE use: no published check tells a second provider what its store keeps of a pointer, and four stores that keep too much pass every published case

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h444 (use, usability; O3.2), host x86_64, the default branch's tip `0ca1ba89e8`. The chair: the developer of a second provider that serves `host_references`, with `docs/portable-contract.md`, the README and the page of the crate `portable-conformance` in hand.

**What I did.** I wrote the pointer half of a provider from the contract's sentences alone (`research/outside-h444/provider.ts` on the branch `eid-outside/eid-1/outside-h444-usability`; the half for `memory` is outside seat h269's script of 29 December, the adapter to the crate's `Provider` is h269's brought to the interface of this tip). Its first whole run over the ten files `reference-*.json` passed 10 of 10 (`runs/first-refs.json`, 14:14 UTC), and over all 83 files of `fixtures-version-2` it passes 62, fails 6 and is not served 15, none of the six a reference file (five need a `capture` that my adapter does not carry, the sixth is `host-records-change-between-finds`). Then I made the store keep what the paragraph under "Read-only" rules out, one thing a variant, and ran the 83 files on each, twice.

**What I saw.** Four stores that keep more than the class `reference` allows pass exactly as the provider that keeps the sentences does: 62 pass, 6 fail, 15 not served, the same six files, 0 of 10 reference files failed, in both runs (`variants-final-a.tsv` and `variants-final-b.tsv`, equal byte for byte):

| variant (`SECOND_MUT`) | what the store keeps beyond the sentences | the 83 files | reference files failed |
| --- | --- | --- | --- |
| (none) | nothing | 62 pass, 6 fail, 15 not served | 0 of 10 |
| `keepretired` | the revision and the fields of a pointer behind its `retire` | 62 / 6 / 15 | 0 of 10 |
| `keepold` | the revision, order and fields of every earlier hand-in of a key | 62 / 6 / 15 | 0 of 10 |
| `keepdigest` | the byte length and the SHA-256 of each hand-in's fields, in a list that no `retire` shortens | 62 / 6 / 15 | 0 of 10 |
| `refkeeptime` | the time of the hand-in, its host session and its `write_id` | 62 / 6 / 15 | 0 of 10 |

The sentences these stores break stand at `docs/portable-contract.md` lines 1628 to 1632: "Of a `reference` source a provider keeps, for each reference, the key, the revision, the order and the fields as the host handed them in, and the workspace and the principal they were handed in for. Behind a `retire` a provider keeps the workspace, the principal, the key or a digest of it, and the order, and nothing else of the reference, for as long as the store stands." (The fourth variant breaks no sentence that I can quote: the text does not say whether a time, a session or a `write_id` may stand beside a pointer. That is the finding `OUTSIDE-use-latest-first-needs-what-the-class-does-not-name.md`.)

No case file can see any of this, since a case speaks through the contract's lines and these stores answer every line as the right one does. That is the nature of such a suite and no defect of the ten files. The gap is in the path: the three published texts give a second implementer no step at which the store's half of O3.2 is checked, and say nowhere that the cases do not check it. The one check in the tree is a unit test of the scripted provider on its own private map, `a_retired_reference_leaves_its_order_and_no_receipt` (`crates/portable-conformance/src/scripted.rs`, the test at line 1537, its assertion `assert_eq!(provider.store.references, held)` at line 1554), which no other provider can run, the real build of #2434 and #2435 among them. A provider's author who reads "the suite runs the cases against any `Provider`" and sees ten green reference files has no sign that the first half of the statement is unheld.

**A prototype of the missing step** (`research/outside-h444/retention-walk.ts`, 92 lines, Bun). It takes a store directory and a gateway command, any program that speaks the contract's lines on its standard input and output. It binds, hands in a key twice at a rising order, hands in and retires a second key, hands in a third, sends four lines that a provider is to refuse or deny (a `refer` with a text beside its form, one with a text inside its form, a `put` of a text to the source, a `refer` past the bound of its fields) and four Finds, each part with a marker of its own; then it searches every file under the directory for each marker and for the marker's SHA-256 in hexadecimal, and ends with status 1 where a marker stands that no sentence lets stand, or where an answer is not the contract's. Run as `./walk.sh <variant>`:

```
base         exit 0  0 kept against the documents
keepretired  exit 1  1 kept against the documents  B1
keepold      exit 1  2 kept against the documents  A1 A2
keepdigest   exit 1  2 kept against the documents  B1 A1+A2
refertext    exit 1  2 kept against the documents  T1 T2 [refer with a text beside the form: answered written, not malformed_request] [refer with a text inside the form: answered written, not malformed_request]
refput       exit 1  1 kept against the documents  P1 [put of a text: answered written, not denied]
fieldsover   exit 1  1 kept against the documents  F1 [refer past the bound of its fields: answered written, not malformed_request]
refkeeptime  exit 0  0 kept against the documents   (one row, the host session, reads "kept; no sentence")
retiredfound exit 1  1 kept against the documents  B1 [find by the fields of the retired pointer: named [doc-zqkeyB7f3a9c], not []]
```

On the provider that keeps the sentences the store file behind the walk holds 587 bytes: the two standing pointers with their key, revision, order and one field each, and of the retired one its workspace, principal, key and order (`runs/walk-base.store.json`; `runs/walk-base.tsv` has the thirteen marker rows, A3 and C1 found once, the retired key twice, every other marker 0 times).

**Where it stands.** `docs/portable-contract.md`, the paragraph on retention classes under "Read-only" (lines 1626 to 1635), which is the only statement of what is kept; the README's sentence "A provider of your own implements `Provider`"; the crate's page, which lists what the cases ask beyond the contract and is silent on what they cannot ask.

**What I would change.** (1) One sentence on the crate's page and in the README's paragraph on a provider of one's own: the cases hold what a provider answers, and what its store keeps of a `reference` or a `transient` source is the provider's own to show. (2) Ship the walk, or one like it, as an example of the crate beside `reference_client`, taking a gateway command and a directory, so that the real build's lane and a second provider run the same search; for the real build it is the lane's proof of the first half of O3.2 once #2434 serves the source. Its marker list is the contract's own list of what is not kept. What a pass of it leaves open: a store that hides a marker behind compression or another encoding than plain bytes and a hexadecimal SHA-256, and a store outside the directory named.

**The limits of this run.** One provider of my own, a script over one JSON file; every variant is planted by me. Each of the 32 variant runs was made twice with equal lines; the walk once a variant. The scripted provider keeps its pointers in memory, so the walk has no directory to search there, and no real build serves the source.
