OUTSIDE explore: where the provider compares the host's stated position with the mark that stands, the index reads `current` in 26,810 of 26,810 Finds of level states and in 0 of 30,640 of the others, with no request more and no time this host can tell

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h570 (explore, fields), for the source's statement O3.4, clauses "freshness is reported for each source" and "a current local index claims no complete coverage of a remote system". The measurement of the tip is `OUTSIDE-explore-index-word-is-one-value`; what a host can do alone is `OUTSIDE-explore-position-kept-in-the-store`. This is the idea with the provider in it, as a prototype and a comparison. Build `604c2afce4`, x86_64, the same corpus and stores.

**The idea, from three fields.** The contract already has it for one record: a Read under the caller's revision answers `content` where that revision is current and `changed` where it is not. HTTP has it for a cached copy (the cache shows its validator, `If-None-Match`, and is told `304` or given a new body); a database has it for a replica (its lag is the difference of the source's position and the position it has applied, which it keeps with its rows); PostgreSQL's index-only scan has it for an index (an entry is trusted without the heap only where the visibility map says so). The same for a source: the position up to which the host brought its references level stands in the store beside them; a Find states the position the host knows now; the source reads `current` where the two are equal and `stale` elsewhere. The word then says of the index the one thing it is defined to compare, and `complete` goes on speaking of the references that stand.

**The prototype** (commit `d0238b6a77` on `eid-outside/eid-1/outside-h570-fields`; `crates/portable-gateway/src/find.rs` alone, 117 lines added of which 47 are its test, 4 taken out; for measurement and not for landing). Where the gateway's process names a key in `EIDNARA_PROTOTYPE_LEVEL_MARK`, the reference under that key is the host's mark, whose `revision` is the position. A Find states a position as the revision of a candidate under the same key (a candidate with no field is no result, and no parser had to change). `read_references` adds the key as one more word of the matching it already sends for its pages, takes the mark's revision from the page that shows it, and `Referred::coverage` gives `Freshness::Current` exactly where `is_level(stated, standing)`: both present and equal. The mark is read in the one state that the references are read at, and it is no result. With no variable, and for a Find that states no position, every answer is the tip's.

```
> {"find":{"request_id":"q2","handle":"…","query":"gateway deadline","sources":["memory","host_records","host_references"],"limit":5,"deadline_ms":5000,"candidates":[{"source":"host_records","key":"zqlevelmarkh570","revision":1389,"fields":[]}]}}
< … "sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"host_records","outcome":"complete","freshness":"current"},{"source":"host_references","outcome":"complete","freshness":"current"}]}
> … the same with "revision":2302 …
< … {"source":"host_references","outcome":"complete","freshness":"stale"}]}
```

(the week-old index, whose mark stands at 1389; `bun say.ts … cases/probe.lines EIDNARA_PROTOTYPE_LEVEL_MARK=zqlevelmarkh570`).

**The comparison** (every question at limits 10 and 32, so 3,830 Finds a row; the host states the remote's position at the questions' instant, 2302; "level" means that the answer holds the level index's records, key by key in its order):

| state of the index | the mark stands at | the tip's word | the prototype's word | answers with the level index's records |
| --- | --- | --- | --- | --- |
| level (a whole hand-in) | 2302 | `stale` 3,830 | `current` 3,830 | 3,830 |
| level (the day-old index brought level by 92 `refer`s) | 2302 | `stale` 3,830 | `current` 3,830 | 3,830 |
| level, second workspace | 2302 | `stale` 3,830 | `current` 3,830 | 3,830 |
| a day behind | 2186 | `stale` 3,830 | `stale` 3,830 | 3,323 |
| a week behind | 1389 | `stale` 3,830 | `stale` 3,830 | 1,897 |
| a hand-in cut short behind 46 of 92 writes | 2186 | `stale` 3,830 | `stale` 3,830 | 3,440 |
| the store put back from a copy of a day before | 2186 | `stale` 3,830 | `stale` 3,830 | 3,323 |
| the same, the contract's road taken (an empty batch) | 2186 | - | `stale` 3,830 | 3,323 |
| an index the store never held | none | `stale` 3,830 | `stale` 3,830 | 776 |
| the workspace's memory deleted | none | `stale` 3,830 | `stale` 3,830 | 776 |
| the same, the contract's road taken | none | - | `stale` 3,830 | 776 |
| each of the four, taken up again from the store's mark | 2302 | - | `current` 3,830 each | 3,830 each (behind the delete: no answer lacks a record) |

In sum (`bun words.ts`): the tip `{"complete, stale":86175}`; the prototype over the seven runs of level states `{"complete, current":26810}` and over the eight runs of the others `{"complete, stale":30640}`. No `current` beside an index that is not level, which is the one error that would harm, and no `stale` beside a level one.

**While a hand-in runs** (`bun race.ts`, three runs: one gateway asks 60 questions in turn with 2302 stated, a second brings the index of the same principal level, the mark last): 1,560 Finds. Ahead of the mark's write 1,061 read `stale` and 0 `current`; while the mark's write was on its way 19 read `current` and 4 `stale`; behind it 476 read `current` and 0 `stale`. Of the 495 answers that read `current`, 495 hold the level index's records; 121 answers read `stale` and held them already, which is the safe side. Two reports were `partial`.

**Nothing else moved.** The prototype's build without its variable gave the tip's results and reports in 15,320 of 15,320 Finds (`bun same.ts level-tip level-plain`, `day-tip day-plain`). With the variable, results and reports are the tip's, the index's word aside, in 19,139 of 19,150 Finds of five states (`logs/same.log`); the 11 are the Finds in which the tip gave the mark itself as a result (the question `level`, whose word the mark's key holds) and the prototype does not.

**The cost.** No request more: the position rides in the Find. On identical lines against one daemon, in the order tip, prototype, prototype, tip, three rounds of 3,830 Finds (`times.md`): the tip's median 11.43, 10.93, 10.90, 10.96, 11.22, 11.38 ms, the prototype's 11.33, 11.33, 11.08, 11.02, 11.32, 11.24 ms; round by round the prototype stands +1.3%, +1.1% and -0.2% against the tip, where the tip's two runs of a round differ by -4.4%, +0.6% and +1.3%. The 95th: 15.34 ms against 15.38 in the mean of six. On the line the stated position costs 108 bytes as a candidate beside a source name (308 against 200 bytes a Find); a member of its own would be about 20. Against the host's own road on the tip it spares the read: 4.66 ms a question by a Find, or 3.18 ms and 8 ms on the next Find by a `retire` at order 0.

**What the word then means, and the limit I measured.** `current` says that the store's mark is at the position the host stated. A host that states the position of its own last hand-in, not its remote's, is told `current` beside an index that is behind the remote: 7,660 of 7,660 Finds on the day-old and the week-old index (`day-own-proto`, `week-own-proto`), of which 419 and 1,925 lack a record of the level index. So the word is as true as the stated position, as a Read's `content` is as true as the revision the caller holds; the position has to come from the remote's change feed at the question's time.

**The last clause, measured.** `complete` beside a `current` index still speaks of the references that stand. A reference may carry no content ("No field of a `refer` holds content of the record or text made from it"), so a level index cannot give what the remote's own search over the records gives: over the 1,915 questions the remote holds 432,803 matching records by title, state or content, and the level index of titles and states can give 127,197 of them (29.4%; the median question 23.3%); in 1,896 of 1,915 questions the remote holds a match that the level index cannot give (`bun cover.ts`, from the corpus and the build's terms, no gateway). Lag and coverage are two things: a replica's lag is a difference of positions, a partial index's reach is a predicate. The tip says both with the one word `stale` ("the provider is not told what the host's records are" is a sentence about coverage, given as a freshness); with the mark, freshness is the lag alone, and what the index does not hold has no word on the line but the documents' sentence on `complete`.

**Checked on this host at `d0238b6a77`:** `cargo fmt --all --check`; `cargo test --locked -p portable-gateway` (47, 2 and 1 passed, the prototype's test among them). The clippy run, the daemon's gateway target with and without the variable, the real-build case files and the two marker scripts are named in the result table with what they gave.

**What a change would need, which the prototype does not have.** A typed place for the mark (it is a reference row here, found through the page's matching); a member of a Find for the stated position, and of a write for the mark; the stored position in the report where the two differ, so that a host needs no read at all; two sentences of the contract ("A `reference` source reports `stale` wherever a term was searched" and the definition of `freshness`); the scripted provider and a case file. Version 2 has no release yet.

**Limits.** One remote with a counted position, one key as the mark for each principal, states made by hand and each run once, the race three times; the time on one quiet host with about 5,200 references in the workspace. No harness and no model ran. Records: `~/research/outside/` and `outside/h570/` on the branch.

**Added at 18:06 UTC: the counts with the later runs.** Behind this finding's filing came the level index under a scan bound of 170, the second workspace archived and restored, and six indexes 1 to 96 hours behind (the result table and `OUTSIDE-explore-lag-is-a-number` hold them). With them the prototype, with the remote's position stated, read `current` in 34,470 of 34,470 Finds of level states (234 of them beside `partial`, `scan_bound`) and `stale` in 57,450 of 57,450 Finds of indexes that were not level. One step behind reads `stale`, and rightly: the index an hour behind holds every record, and 3 of its 3,830 answers hold a record that the level index does not give. The prototype's build without its variable was also timed against the tip's on identical lines, two rounds in the order tip, build, build, tip, with about 12,000 references in the workspace (`times-novar.md`): medians 19.37, 19.29, 18.38 and 18.21 ms against the tip's 19.31, 18.64, 18.33 and 18.85, so +1.9% and -1.6% by round where the tip's own two runs differ by -3.5% and +2.8%; its answers are the tip's in 3,830 of 3,830 Finds of the first pair.
