OUTSIDE explore: result table, part 1 of 2: the statement by clause, the cases in which it was not met, the documents' sentences held against runs, the bet against the runs

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h570 (explore, fields), for the source's statement O3.4; x86_64 by `uname -m`; from 16:00 UTC on 1 January 2027; default branch at `604c2afce4`; branch `eid-outside/eid-1/outside-h570-fields`, no pull request. Every count below is from runs through `eidnara-host gateway` of a release build on this host, but for the two rows marked "no gateway". The findings: `OUTSIDE-explore-index-word-is-one-value` (the tip), `OUTSIDE-explore-position-kept-in-the-store` (what a host can do today), `OUTSIDE-explore-current-where-the-mark-stands` (the idea with the provider, the prototype, the comparison).

**The states of the index that the runs made** (each: all 1,915 questions at limits 10 and 32, so 3,830 Finds a road; "lack" is the count of answers that lack a record which the level index gives to the same question):

| # | state | how made | the host's own list says | the tip's report of the index | lack | the mark read back | the prototype's word |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | level | 1,161 `refer`s at the questions' instant | level | `complete`, `stale` 3,830 | 0 | 2302 | `current` 3,830 |
| 2 | a day behind | 1,119 `refer`s of a day before | a day behind | `complete`, `stale` 3,830 | 419 | 2186 | `stale` 3,830 |
| 3 | a week behind | 698 `refer`s of a week before | a week behind | `complete`, `stale` 3,830 | 1,925 | 1389 | `stale` 3,830 |
| 4 | a hand-in cut short | `kill -9` of the gateway behind 46 of 92 writes | a day behind, unsettled | `complete`, `stale` 3,830 | 350 | 2186 | `stale` 3,830 |
| 5 | the store put back from a copy | `stop`, the data root replaced by a copy of a day before, `start` | **level** | `complete`, `stale` 3,830 | 419 | 2186 | `stale` 3,830 |
| 6 | an index the store never held | the same store, a principal handed in after the copy | **level** | `complete`, `stale` 3,830 | 3,054 | no mark | `stale` 3,830 |
| 7 | the workspace's memory deleted | `workspace delete-memory` | **level** | `complete`, `stale` 3,830 | 3,054 | no mark | `stale` 3,830 |
| 8 | the workspace archived | `workspace archive` | level | `complete`, `stale` 3,830 | 3,054 | no mark by a Find; `denied` by a `retire` | `stale` 3,830 |
| 9 | level, under a scan bound of 170 | `gateway --scan-bound 170` | level | `complete`, `stale` 3,596; `partial`, `scan_bound`, `stale` 234 | (71 under the bound, on both builds) | 2302 | `current` 3,596 and 234 |
| 10 | states 4 to 8 taken up again from the store's mark, or restored | `handin.ts --from-mark`; `workspace restore` | level | - | 0 | 2302 | `current` 3,830 each |

In sum: the tip's gateway gave the index a freshness word in 112,985 Finds of these runs, and it was `stale` in 112,985 (`complete` beside it in 112,517, `partial` with `scan_bound` in 468); with the runs that were made for the times, 157,032 of 157,032 (`bun audit.ts` over all 55 run files). The prototype's gateway, with the remote's position stated, gave `current` in 34,470 of 34,470 Finds of level states (rows 1, 9, 10 and the two other level indexes) and `stale` in 34,470 of 34,470 Finds of the others (rows 2 to 8 and the two runs behind the contract's road).

**The statement by clause.**

| clause of O3.4 | met? | what shows it |
| --- | --- | --- |
| one query spans local memory and a changing external source | yes, in form, in every Find | every Find named `memory` and `host_references`, and `host_records` where a position was stated |
| the host combines local candidates with authorized live results | not this bet's part | seats h451, h495 and h525 hold it; here the live source carried the position alone |
| freshness is reported for each source | in form; for the local index of a remote the word is one value | rows 1 to 9: `stale` 112,985 times, for the level index as for the deleted one; the word tells none of nine states apart. With the prototype it is `current` exactly in the level ones |
| a current local index claims no complete coverage of a remote system | at the tip no answer can name a current index, so the clause has no case; on the line `complete` stands beside the index in 112,517 of 112,985 reports | the documents scope `complete` to "the references that stand" and make no claim for the remote. A level index of titles and states can give 127,197 of the 432,803 records of the remote that match the 1,915 questions (29.4%; no gateway, `bun cover.ts`), so `complete` beside it must not be read as coverage, and with the prototype `complete`, `current` stands beside exactly such an index |

**The cases in which the statement was not met.**

1. A level index reads `stale`: 3,830 of 3,830 Finds on each of three level indexes (row 1 and the two other level states), and again behind every repair. The word says of a level index what it says of a lost one.
2. The store put back from a copy (row 5): the host's list says level; 419 of 3,830 answers lack a record and 191 hold one that the level index does not give; the same two words. The contract: "no answer tells a host of the restore".
3. An index the store never held (row 6): 3,054 of 3,830 answers lack every reference that the level index gives; `complete`, `stale`.
4. The workspace's memory deleted (row 7): the same 3,054; the whole answer to the question `access` is `{"res":[],"cov":["memory:complete::current","host_references:complete::stale"]}` where the level answer held two memories and three references.
5. In rows 5 to 7 the contract's own road ("the host keeps them level from its own list of the keys it handed in") computes an empty batch: `0 records the index lacked, 0 whose title or state had changed, 1161 left as they stood; 0 writes`, and the answers behind it lack the same records (`restored-list`: 419; `deleted-list`: 3,054).
6. The workspace archived (row 8): every Find answers as for an empty index, `complete`, `stale`; a `refer` answers `denied`, which is the one thing that tells the host, and only when it writes.
7. A hand-in cut short (row 4): 350 answers lack a record until the batch is sent again; the word is the same ahead of it and behind it.
8. No answer names a position or an order ("No answer of this contract names an order"), so a host learns from none where the store stands; behind the delete each of its 1,161 keys answered `missing` at the order the host knew and `written` at the next.
9. With the prototype, a host that states the position of its own last hand-in is told `current` beside an index that is behind its remote: 7,660 of 7,660 Finds on the day-old and the week-old index, of which 419 and 1,925 lack a record. The word is as true as the stated position.
10. The mark, as a reference with a field, is a result of the question `level` (its key holds the word): 2 of 3,830 Finds on the level index at the tip, 3 on the week-old one, a place at `limit` each; with no field no question finds it.
11. For the last clause: `complete` stands beside a level index that can give 29.4% of the remote's matching records; in 1,896 of 1,915 questions the remote holds a match that no reference may carry.

**Sentences of the documents held against runs.** None was contradicted. Each of these was held by a run and kept:

| sentence (`docs/portable-contract.md` unless named) | the run that held it |
| --- | --- |
| "A `reference` source reports `stale` wherever a term was searched" | 112,985 of 112,985 reports of the tip |
| "`complete` for it speaks of the references that stand for the binding's principal" | rows 6 to 8: `complete` beside an index with no reference |
| "A result of `host_references` carries the key and the revision as handed in, no `label` and no `provenance`" | the mark read back: `{"source":"host_references","key":"zqlevelmarkh570","revision":2302}` |
| "The one that stands, sent again equal in every member, answers `written`" | the cut batch sent again: 93 of 93 `written`, 46 of them standing already |
| "Any other `refer` answers `changed` with the pair that stands, or `missing` if the key stands retired" | the older copy's mark: `changed`, revision 2302; behind the delete 1,161 `missing` |
| "where it was handed in above, the `retire` changes nothing and answers `changed` with the pair that stands" | a `retire` at order 0: `changed`, revision 2302, and the mark stood behind it |
| "A `retire` of a key never handed in answers `missing`" | `{"request_id":"w3","outcome":"missing"}` |
| "A reference outlives the gateway and the binding it was handed in on for as long as the store stands" | every index was handed in by one gateway process and read by others, across a stop and a start of the daemon |
| "A store restored from a backup is outside both versions … no answer tells a host of the restore" | row 5 |
| "A `write` to an archived workspace … is answered so too" (`denied`), "Both hold for a `refer` and a `retire` of `host_references`" | row 8: `{"request_id":"w1","outcome":"denied"}` for the `refer` and for the `retire` |
| README: the delete "takes the references that a host handed in for the workspace too, and keeps of each its order" | row 7, and the `missing` at the old order |
| "`fields`: 0 to 16 entries" of a candidate, and a candidate that holds no term is no result | the stated position rode as a candidate with no field in 176,180 Finds (`bun audit.ts`) and was a result in none |
| "The bound holds for a `reference` source as for `memory`" | row 9: `partial`, `scan_bound` in 234 of 3,830 on both builds |

**The bet against the runs.**

- (1) "`stale` in every Find with a term in each of six states, beside `complete` in nearly all": held, in nine states. "In the last three the contract's road leaves the index short with no answer that says so": held for three states, but not the three the bet named. The restore and the delete are two; the third is the index that the restored store never held. The cut hand-in is not one: the host's list is behind the store there, not ahead, and the contract's own replay mends it (93 `written`).
- (2) "A host can already keep its position in the store … it tells all six states apart, at one more Find a question": held; the read costs 4.66 ms median by a Find. Not in the bet: a `retire` at order 0 reads the pair too, in 3.18 ms, and makes the Find behind it 8 ms slower; the mark can be a result of a question; under an archive the Find reads "no mark" and only the `retire` says `denied`.
- (3) "`current` in every Find of the level state and in none of the other five, no further request, the time inside one build's own spread, every answer without the variable byte for byte the tip's": held (34,470 and 34,470; +1.3%, +1.1%, -0.2% against a spread of -4.4% to +1.3%; 15,320 of 15,320). Also held while a hand-in ran: 0 of 495 `current` answers without the level index's records in 1,560 Finds.
- For the statement's clauses the bet named two counts against the first (a level index read `stale`: every Find; an index that lost records read the same words: every Find) and a sentence to hold for the second (`complete` beside a `current` index speaks of the references that stand): the week-old index with its own position stated reads `complete`, `current` and holds 698 of 1,161 records.

The second part holds what was tried row by row, what failed, what was not done, the decisions, the branch and the avenues.
