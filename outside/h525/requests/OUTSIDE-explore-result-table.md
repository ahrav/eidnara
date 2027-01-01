OUTSIDE explore: result table, part 1 of 2 (the statement by clause, the cases in which it was not met, the sentences held, the bet against the runs)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h525 (explore, fields), for the source's statement O3.4; x86_64 by `uname -m`; 08:34 to 12:34 UTC on 1 January 2027; the default branch at `c3d6bb2bfd`; branch `eid-outside/eid-1/outside-h525-fields`, no pull request. Target: the one record of a remote system that reaches one Find by two roads, as a reference of the local index (`host_references`) and as a live candidate (`host_records`), beside `memory`. The three findings hold the detail: `OUTSIDE-explore-one-record-two-roads`, `OUTSIDE-explore-live-copy-speaks-for-its-key`, `OUTSIDE-explore-host-rule-twice-the-limit`. Part 2 holds each thing tried, what failed, what was not done, the decisions and the branch.

**The runs in one paragraph.** A real build of the tip (inputs from the release `eidnara-2026.12.29`, 8 of 8 against the lock; not by `inputs:fetch`), one daemon, `eidnara-host gateway` on version 2 bindings. 162 memories from the repository's decision and roadmap entries; a remote of the 1,180 merged pull requests with a state at any instant (1,161 records at the instant of the questions, 20 of them open); three indexes handed in as references at that instant, a day before and a week before; 1,915 questions at `limit` 5, 10, 16 and 32 (and 1 and 2 on one index); 459,600 Finds in all. The seat's model of the build's one ranked list gives the gateway's own answer, the same source, key and revision at each place, in 383,000 of the 383,000 Finds it was held against (the tip's rule for the tip's gateway, the prototype's rule for the prototype's).

### The statement by clause

| Clause of O3.4 | At the tip | What shows it |
| --- | --- | --- |
| one query spans local memory and a changing external source | Yes. One Find names `memory`, `host_records` and `host_references` and answers one ranked list with a report for each, in every Find of every run. | 459,600 Finds, 0 refused, 0 with a source reported twice (`audit.log`) |
| the host combines local candidates with authorized live results | In form. Where one record comes by both roads the provider ranks its two copies as two records: a key twice in 4,115 of 22,980 answers (live source named first, three indexes), 1,213 records of the remote kept out by second copies, 4,160 answers that are not "each record once". Where the index is named first, 4,239 of 7,660. A host can mend it itself up to `limit` 16 and not above. | first and third finding; `tables-tip-*.md`, `tables-day-mrh.md` |
| freshness is reported for each source | In form: `current` beside `memory` (459,600 of 459,600 reports) and `host_records` (398,320 of 398,320), `stale` beside `host_references` (367,680 of 367,680). One record under both sources has both words: 4,115 answers. The index's word is the same for an index that is level and for one a week behind. | `audit.log`; first finding |
| a current local index claims no complete coverage of a remote system | In the documents, yes (`docs/portable-contract.md`, line 721: "`complete` for it speaks of the references handed in for the binding's principal, and says nothing of the host's records"). On the line, `complete` stands beside `host_references` in 366,824 of 367,680 reports (the other 856 are `partial` with `scan_bound` under a bound of 170), for the level index, which holds all 1,161 records, as for the week-old one, which holds 698. | `audit.log`, `reports-sb170.log` |

### The cases in which the statement was not met

Each at the tip's build, the Find of all three sources; "target" is each record of the remote once, by its live copy where the host sent one in this Find, else by the index's copy.

| # | Case | Count or words | Where |
| ---: | --- | --- | --- |
| 1 | One record of the remote stands twice in one answer, once as `host_records` and once as `host_references`. | 176, 294, 450, 746 of 1,915 answers at `limit` 5, 10, 16, 32 on the level index; 161, 276, 419, 705 on the day-old; 85, 156, 236, 411 on the week-old; 49 of 1,915 at `limit` 2. Case c1: `"results":[{"source":"host_records","key":"ticket/41","revision":7},{"source":"host_references","key":"ticket/41","revision":6}]` | `tables-tip-*.md`, `tables-day-l12.md`, `cases/c-tip.txt` |
| 2 | A matching record of the remote is kept out by a second copy while each source reads `complete`. | 478, 447 and 288 records over the four limits on the three indexes; on the level index 394 of the 2,720 Finds of two to four words lack a record of the target. In c1 tickets 42 and 43 are no results. | the same |
| 3 | The index's copy of a record that changed stands in the answer, and the live copy that the host sent in the same Find does not. | Day-old index: 268 of 7,660 Finds hold such a reference; of the 1,236 Finds `open <word>`, 144 do, and in 79 the reference stands without the live copy. Case c2: the closed ticket 41 is the first result for `quillfeather open`. | `tables-tip-day.md`, `cases/c-tip.txt` |
| 4 | With `host_references` named ahead of `host_records`, the places go to the index's copies and the live copies stay below the cut. | A key twice in 248, 492, 742, 1,112 of 1,915; answers equal to the target 1,151, 916, 779, 575; at 32, 510 references that are behind among the results, 158 ahead of their live copy, 342 without it. | `tables-day-mrh.md` |
| 5 | A reader's limit above 16 has no mend on the host's side: the doubled Find would need more than 32. | At 32 the host's rule leaves 1,206 of 9,575 answers off the target. | third finding |
| 6 | The host's doubled answer is filled by old copies and its cut returns nothing, while two records match. | Case c5 (made up): `[]` at the tip for `zephyrine open`, `z/5` and `z/6` on the prototype. | `cases/c5-tip.txt`, `cases/c5-proto.txt` |
| 7 | The host's word that a record is gone, a candidate with no field, has no effect in the Find that carries it. | Case c3: the answer still holds `{"source":"host_references","key":"ticket/43","revision":1}`. | `cases/c-tip.txt` |
| 8 | One record has two freshness words in one answer. | The 4,115 answers of case 1. | the same |
| 9 | The report of the index is the same words whether it holds every record of the remote or 698 of 1,161. | `host_references:complete:stale` in 7,660 of 7,660 Finds of all three sources on each index. | `tables-tip-level.md`, `tables-tip-week.md` |

A further case that is the earlier seats' and not new: `complete`, `current` beside `host_records` while the tracker's page was cut at 100 (seats h431, h451 and h495 filed it); the index beside the page is what brings the cut records back (the live page alone is the target in 1,668, 1,617, 1,562 and 1,454 of 1,915 answers on the day-old index).

### The sentences of the documents held against runs

No sentence was contradicted. Eleven were held and kept (`docs/portable-contract.md` at `c3d6bb2bfd` by line, and the README):

| Sentence | Run |
| --- | --- |
| 650: "No two entries share a source and a key." | The seat's candidates keep it; 0 of 459,600 Finds refused. |
| 652: a source that takes candidates "reports, when searched, `complete` and `current`" | 398,320 of 398,320 reports of `host_records`. |
| 716: "A `reference` source reports `stale` wherever a term was searched" | 367,680 of 367,680 reports of `host_references`. |
| 747: "A result of `host_references` carries the key and the revision as handed in, no `label` and no `provenance`." | Key and revision: every `r:` result of the 383,000 Finds that equal the model, which takes both from the host's own list; no label and no provenance: the cases word for word. |
| 878: "the one whose source stands earlier in the Find's `sources` comes first, and of two of one source the one whose key is the lesser in byte order" | Both orders of the two host sources: 383,000 of 383,000 Finds as the model. |
| 1110: a `refer` "answers `written` where the provider knows no order for the key and principal ... or its `order` is above the last one there. The one that stands, sent again equal in every member, answers `written`." | 5,300 first hand-ins, 100 at order 2 over an earlier one, and the cases' hand-ins sent again: each `written`. |
| 1340: "no two results name one source and key" | 0 of 459,600 answers. |
| 1934: "a record that holds more distinct terms stands first; of records that hold equally many, memories stand first, the newest first; of two candidates that hold equally many, the one whose key is lower in byte order" | 383,000 of 383,000 Finds as the model. |
| 1939: "A Find of `host_references` that searched a term reports `stale`, with `complete` as with `partial`." | 366,824 `complete` and 856 `partial` with `scan_bound`, each `stale`. |
| 1976: "The scan bound holds for each source of memory and for `host_references`, for each by itself" | Under `--scan-bound 170`: `memory` `complete` in 7,660 of 7,660 Finds (162 memories), `host_references` `partial` with `scan_bound` in 428. |
| README 1473: a host "finds them by the words of the fields it handed in and never by a word of a record's body" | The road `index`: every answer is the model's, which counts the handed-in fields alone. |

What the documents do not say, and a run shows: that a record can stand twice in the answer of a Find that names both host sources, and what a host does then.

### The bet's expectations against the runs

| The bet said | The runs say |
| --- | --- |
| (1) The same key twice wherever both roads hold a matching record, and more than a third of the host's places in second copies. | The key twice: yes, in 4.4 to 39.0% of answers by limit and index (limits 5 to 32, live first; 13.0 to 58.1% with the index first). The share of places: wrong. It is 2.1 to 5.0% of the host's places. The live copy carries the content and so mostly outranks other records' copies; the harm is a record kept out (1,213) and a count that reads too long, not a third of the answer. |
| (2) The older copy can stand ahead of the live one or alone, and no word tells the copies apart but the source's name and `stale`. | Held. Alone in 79 of 1,236 state questions (live first); ahead in 17 to 158 results by limit (index first). |
| (3) Each road the tip leaves a host costs something countable: withholding what its list holds, handing in ahead, two Finds merged. | Withholding: it loses the records found by content (6,872 of 8,486 target records missing at `limit` 10 on the level index), a larger cost than the one I named. Handing in ahead: 92 writes for 1,915 questions, a median of 10.86 ms a write, and the second copies stay. Two Finds merged by the host: not run (seat h451's finding stands). Not in the bet: asking for twice the limit is exact up to 16 with the live source first, in 28,725 of 28,725 Finds. |
| (4) A prototype of a few lines gives answers with no key twice and no place lost, with no write, inside the build's spread, version 1 and other Finds as at the tip. | Held: 42,130 of 42,130 answers are the target and none holds a key twice (five configurations at four limits, and limits 1 and 2); time -3.0 to +0.4% against the tip where the tip against itself is -3.2 to +4.3%; without the variable 38,300 of 38,300 as the tip, Finds without both sources 53,620 of 53,620, version 1 7,660 of 7,660; under a scan bound of 170 the same reports in 7,660 of 7,660. |
