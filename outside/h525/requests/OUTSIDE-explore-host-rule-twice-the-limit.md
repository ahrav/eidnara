OUTSIDE explore: what a host can do by itself about the second copies: asking for twice the limit and dropping the references it sent mends every answer up to `limit` 16 where it names `host_records` first, and not above, not in the other order, and not where the index's old copies fill the doubled answer; two other roads do not mend it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h525 (explore, fields), for the source's statement O3.4, clause "the host combines local candidates with authorized live results". The first finding (`OUTSIDE-explore-one-record-two-roads`) shows the second copies at the tip; the second (`OUTSIDE-explore-live-copy-speaks-for-its-key`) a rule in the provider that ends them. This one is what the tip leaves a host that takes both roads, measured on the same build (`c3d6bb2bfd`, the tip's gateway), corpus, indexes and 1,915 questions. Each row is held against the target: each record of the remote once, by its live copy where the host sent one, else by the index's copy.

**1. The host's own rule: ask for twice the limit, drop the references whose key it sent, cut.** A record has at most two copies, so the first `2 x limit` places hold at least `limit` records, and the host knows which keys it sent. It is a database's over-fetch ahead of a filter. Road `overask` of `drive.ts`; the cut is made in `analyze.ts`.

| index, order of the sources, page | answers equal to the target at `limit` 5 | at 10 | at 16 | at 32 (no more than 32 can be asked) |
| --- | ---: | ---: | ---: | ---: |
| level, live first, 100 | 1,915 of 1,915 | 1,915 | 1,915 | 1,593 |
| day, live first, 100 | 1,915 | 1,915 | 1,915 | 1,609 |
| week, live first, 100 | 1,915 | 1,915 | 1,915 | 1,832 |
| day repaired (part 3 below), live first, 100 | 1,915 | 1,915 | 1,915 | 1,593 |
| day, live first, 30 | 1,915 | 1,915 | 1,915 | 1,742 |
| day, index first, 100 | 1,767 | 1,818 | 1,857 | 967 |

So where the Find names `host_records` ahead of `host_references`, the rule gives the target in 28,725 of 28,725 Finds up to `limit` 16, at the cost of an answer twice as long and nothing else (no write, no second Find; in the three runs of the first finding the median time of the doubled Find is 0.2 to 5.7% above the plain one's, those runs made side by side with others). It has three ends:

- **Above 16 it cannot be asked.** `limit` is at most 32, so a reader's limit of 17 to 32 has no doubled Find: at 32, 1,206 of 9,575 answers are not the target (the fourth column, live first).
- **In the other order it fails at every limit.** With `host_references` named first the index's copies stand ahead of the live ones at equal counts, the doubled answer is filled by references the host then drops, and 303 of 5,745 answers up to 16 are not the target (948 of 1,915 at 32).
- **Where old copies fill the doubled answer, it returns nothing.** Case c5, made up, word for word in `cases/c5-tip.txt`: six tickets stand in the index as `state: open`; four are closed now and the host sends them live; the reader asks `zephyrine open` at `limit` 2. The doubled Find (`limit` 4) answers `"results":[{"source":"host_references","key":"z/1","revision":1},{"source":"host_references","key":"z/2","revision":1},{"source":"host_references","key":"z/3","revision":1},{"source":"host_references","key":"z/4","revision":1}]`, the host drops all four, and the reader gets `[]` while `z/5` and `z/6` are open and stand in the index. The prototype answers `z/5` and `z/6` (`cases/c5-proto.txt`). On the repository's records this case did not occur in the order "live first" (0 of 28,725).

**2. Sending only what the index does not hold level (road `ledger`) loses the records that are found by their content.** A host that keeps its own list of hand-ins can leave out of `candidates` each live record whose reference stands with the same metadata, so no key stands twice. But a reference is found "by the words of the fields it handed in and never by a word of a record's body" (README, line 1473), and the live copy is the only one that carries the body. Answers equal to the target, at `limit` 5, 10, 16 and 32: 739, 399, 255 and 102 of 1,915 on the level index (there the road sends no candidate at all); 794, 448, 303 and 134 on the `day` index; 1,223, 1,021, 947 and 864 on the `week` index. At `limit` 10 on the level index 6,872 of the target's 8,486 records of the remote are missing.

**3. Handing the live records in ahead of the Find (write-through) mends the old copies and not the second ones.** The contract already has a host hand a record in again "when a field that it handed in no longer holds". A host that does so from each live page ahead of its Find (`repair.ts`, a principal whose index starts as `day`): 92 writes over the 1,915 questions (42 records the index lacked, 50 it held with other metadata), 88 of them in the first 100 questions, 30 questions needed any; a write took a median of 10.86 ms (95th 15.28), and in a second run of the same road 6.30 ms for a record the index lacked and 12.54 ms for one that takes the place of an earlier hand-in, against 4.2 ms for a hand-in into an index with no Find between; the writes of one question that needed any: median 12.2 ms, 95th 175.5 ms, most 183.8 ms. Behind it the index is level, and the Find of all three sources answers exactly as on the level index: a key twice in 176, 294, 450 and 746 of 1,915 answers (`tables-tip-repair.md`). And a host that then asks the index alone, to have each record once, is back at part 2 and reads `stale` beside records it fetched a moment ago.

**4. What each source adds, for scale.** The live page alone (`memory` and `host_records`) is the target in 1,668, 1,617, 1,562 and 1,454 of 1,915 answers on the `day` index: the index adds the records that the tracker's page of 100 cut (310 to 1,132 records of the target). The index alone is the target in 739, 399, 255 and 102, and holds 92 to 545 results whose reference is behind. So a host has reason to take both roads in one Find, which is where the second copies arise.

**What I would change, smallest first.**

1. A sentence for hosts where the documents speak of taking both roads, for instance behind the README's sentence at line 1473 and under "Records the host owns" in `docs/portable-contract.md`: a Find that names both `host_records` and `host_references` ranks a candidate and a reference of one key as two records; a host that sends a record live and has handed it in names `host_records` first, asks for twice the results it will show (so it shows at most 16), drops each reference whose key it sent, and cuts. That is a word of a document and holds for the tip as it is.
2. The provider's rule of the second finding, which needs no doubled answer, holds at every limit and in both orders, and ends case c5.

**Limits.** The rule's proof is for records with at most two copies, and the measurement is one repository's records under a modelled tracker; case c5 is made up. The time of the doubled Find was read from runs made side by side with others, not from the quiet series. Files: `tables-tip-level.md`, `tables-tip-day.md`, `tables-tip-week.md`, `tables-tip-repair.md`, `tables-day-mrh.md`, `tables-day-p30.md`, `runs/repair.jsonl`, `cases/c5-tip.txt`, `cases/c5-proto.txt` under `~/research/outside/` and `outside/h525/` on `eid-outside/eid-1/outside-h525-fields`.
