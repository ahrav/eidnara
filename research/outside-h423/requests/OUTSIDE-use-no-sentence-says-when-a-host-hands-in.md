OUTSIDE use: no sentence says when a host hands a pointer in, or in again; a host that keeps every written duty leaves fields standing that it no longer permits

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h423 (use, usability; O3.2). Build: the default branch's tip `4a6ff1b9eb`, host x86_64. The run is on the scripted provider (`ScriptedProvider::optional_operations().with_write()`), the one thing at the tip that serves `host_references`; no real build serves the source, so nothing here is a figure of a real build.

**What I saw.** The contract tells a host of a pointer when to retire it and never when to hand it in. `grep -n -i -E 'hands in|hand-in|hand in|handed in' docs/portable-contract.md` gives ten lines (11, 219, 820, 993, 1018, 1204, 1231, 1613, 1630, 1632): the form, the matching, the `order`, the retention, a resend. None names a moment. The duties that are written stand at 668 to 674 ("shows a reader no result ... before its own fetch", "retires the reference when the record is deleted or the principal's access ends, and also where its fetch shows either, before it asks again"). The nearest to a rule for handing in again is 1017 to 1018: "`order` ... rises with each new hand-in, also where the revision stays." For `host_records` lines 665 to 666 say that the host "compares that record's revision with the result's"; for `host_references` no sentence speaks of a result whose revision is not the record's.

So I wrote the host twice and ran one scripted day under both readings (12 records, 3 readers, then 90 more records for one reader; 15 rows). `letter` hands a record in when a reader first may read it (my choice, since nothing says when) and from there does what a sentence says a host does. `careful` also hands a record in again when its revision or a handed-in field changes. After each act the program asks, from outside, one Find for every word that a field ever held under each principal, and holds what stands against the host's own records.

**The run.** From `research/outside-h423/second` on the branch `eid-outside/eid-1/outside-h423-usability`:

```
CARGO_TARGET_DIR=../../../target cargo run --offline --bin day -- letter <dir>
CARGO_TARGET_DIR=../../../target cargo run --offline --bin day -- careful <dir>
```

Each was run twice; the tables and the transcripts of the two runs are equal byte for byte with the handles cut (`day-letter.tsv` 9,695 bytes, sha256 `58f3abc117ec9816...`; `day-careful.tsv` 3,852 bytes, `ea2fe8cc35355060...`). Columns: `refer` lines of the act; then, at the provider behind the act, fields that stand and hold / fields that stand and no longer hold for a reader who may read the record / pointers that stand for no reader / present fields that do not stand.

| row, act | letter: refers | letter: at the provider | careful: refers | careful: at the provider |
| --- | --- | --- | --- | --- |
| 01 twelve records made | 27 | 54 / 0 / 0 / 0 | 27 | 54 / 0 / 0 / 0 |
| 02 the body of doc-01 is edited, revision 1 to 2 | 0 | 54 / 0 / 0 / 0 | 3 | 54 / 0 / 0 / 0 |
| 03 doc-02 gets another title, its revision stays | 0 | 51 / 3 / 0 / 3 | 3 | 54 / 0 / 0 / 0 |
| 04 a label of doc-03 is taken off, since the host no longer permits it | 0 | 48 / 6 / 0 / 3 | 3 | 51 / 0 / 0 / 0 |
| 09 carol leaves | 0 | 38 / 4 / 0 / 2 | 0 | 40 / 0 / 0 / 0 |
| 14 the day's end | 0 | 48 / 4 / 40 / 2 | 0 | 50 / 0 / 40 / 0 |

(The 40 in the last row are the pointers of records that a job removed behind the host's back, in both readings; they are the subject of another finding.)

What the readers got under `letter`, word for word from `day-letter.tsv` and `day-letter.transcript`:

- Row 02 and every row behind it (13 rows, 33 questions): `result at another revision than the record's: doc-01 result@1 record@2`. The reader is shown revision 2, because the host's fetch decides; the provider names revision 1 to the day's end.
- Row 03: `alice asks wharf: 0 of 1; not shown: doc-02`. The line: `{"find":{...,"query":"wharf",...}}` answered `{"request_id":"f-75","results":[],"sources":[{"source":"host_references","outcome":"complete","freshness":"stale"}]}`. A record that alice may read is not found by its present title. The old title's word still finds it: `alice asks zqaaac: 0 of 0; shown though no present field holds the word: doc-02`.
- Row 04: `bob asks merger: 0 of 0; shown though no present field holds the word: doc-03`. The line: `{"find":{...,"query":"merger",...}}` answered `{"request_id":"f-79","results":[{"source":"host_references","key":"doc-03","revision":1}],...}`. The label that the host took off as no longer permitted stands for all three readers and still finds the record.
- Under `careful` the same questions read `alice asks wharf: 1 of 1`, `bob asks merger: 0 of 0`, and no row holds a result at another revision. The price is 9 `refer` lines (130 against 121 in the day).

**Three fresh readers.** I gave three helper sessions the three documents alone (the contract, the README's two sections, the crate's page) and twelve questions; none saw my work, and each read only those files (their commands are kept). On "list each moment at which your host sends a `refer`": 3 of 3 wrote "no sentence found" for the first hand-in and for a risen revision, and "implied only" (by 1017 to 1018 and 820) for a changed field. On the changed title: 3 of 3 would send a `refer` at a higher `order`, each marked as inferred. On the edited body: 3 of 3 marked their answer "guess", and 2 of 3 added that sending nothing seems allowed. On a result at revision 4 for a record at 6: 3 of 3 show the record as it stands, sure of the fetch, and "guess" for whether to hand in again. Their answers stand in `research/outside-h423/out/readers/`. They are sessions of language models and no persons: their agreement says what the text supports.

**For and against O3.2.** For the second half: in each of the 149 questions of the three readings (49, 49 and 51 in the reading of another finding) a reader was shown a record only behind the host's own fetch, and so at its present revision; that is the host's own doing, and it held where the provider named an older revision (33 of the 49 questions under `letter`). Against the first half ("leaves identifiers and permitted metadata alone in the store"): under the reading that keeps every written duty and adds none, 6 of 54 fields at the provider at their peak, and 4 at the day's end, were fields that the host no longer permits or that the record no longer has, with no sentence that tells the host to act; and 3, later 2, present fields did not stand, so a reader was not shown a record by its present title.

**Where it stands.** `docs/portable-contract.md`, the paragraph at 668 to 674 and the sentence at 1017 to 1018. The provider does what the text says: the case file `reference-handed-in-again.json` holds that "the fields of a later hand-in take the place of the earlier ones". No code is at fault.

**What I would change.** Two sentences in the paragraph at 668: "A host hands a record in for a principal when that principal may first read it, and hands it in again, at a higher `order`, when the record's revision changes or when a field that it handed in no longer holds or is no longer permitted; the fields of a later hand-in take the place of the earlier ones." and "Where a result's revision is not the record's present one, the host shows the record as it stands and hands it in again." No member, no case and no code. If an example of a host's half for a pointer is wanted beside `resumed_task`, `research/outside-h423/second/src/host.rs` (417 lines, each duty beside its sentence's line) is a start.

**What this leaves unestablished.** A real build (none serves the source). How a person, and not a model's session, reads the paragraph. Whether a host of several processes can keep the `order` across them (seat h409's ground).
