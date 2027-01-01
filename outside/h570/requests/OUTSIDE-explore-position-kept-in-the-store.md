OUTSIDE explore: a host can keep its position in the store today, as a reference whose revision is its remote's position: one Find reads it back, it told the seven states apart, and it says where to take the hand-in up again

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h570 (explore, fields), for the source's statement O3.4. The finding `OUTSIDE-explore-index-word-is-one-value` showed that no answer of the tip tells a host whether the store still holds what it handed in. This finding is the part of the idea that needs no change of the product: what a host can do on the tip as it stands, measured on the same build (`604c2afce4`, x86_64), corpus and stores.

**The idea, from databases.** A replica does not keep a list of the rows it applied; it keeps the source's position that it has applied, in the same store as the rows (PostgreSQL's replication origin; a change-feed consumer that keeps its offset in the sink). Position and rows then travel together: a store put back from a copy brings its own older position with it, an emptied store has none, and the consumer takes the feed up again from whatever position it finds. The contract gives the host the opposite: its position is "its own list of the keys it handed in", kept outside the store, and "no answer says whether they agree with the host's records".

**The rule, on the tip.** The host keeps one reference of its own under a key that none of its records has (here `zqlevelmarkh570`), the mark. Its `revision` is the remote's position at the last hand-in that the host settled (here the count of records that came to be plus the count of merges by then: 1,389 a week before, 2,186 a day before, 2,302 at the questions' instant); its `order` rises with each hand-in. (1) The mark is handed in last, behind the batch's last `refer` or `retire`, so it never stands ahead of the references. (2) Before the host trusts its list it reads the mark back. (3) Equal to its own position: the store stands as the host left it. Another position: the batch starts from the store's position, not from the list. No mark: every record is handed in. `bun handin.ts … --from-mark` is that host; `bun drive.ts … probe` and `read` are the two ways of reading.

**Reading it back, word for word** (`cases/two-writers.txt`, `cases/bare-mark-tip.txt`):

```
> {"find":{"request_id":"p1","handle":"…","query":"zqlevelmarkh570","sources":["host_references"],"limit":1,"deadline_ms":5000}}
< {"request_id":"p1","results":[{"source":"host_references","key":"zqlevelmarkh570","revision":2302}],"sources":[{"source":"host_references","outcome":"complete","freshness":"stale"}]}
> {"write":{"request_id":"w2","handle":"…","source":"host_references","write_id":"h570-rest-read-mark","deadline_ms":5000,"retire":{"key":"zqlevelmarkh570","revision":0,"order":0}}}
< {"request_id":"w2","outcome":"changed","key":"zqlevelmarkh570","revision":2302}
> {"write":{"request_id":"w3","handle":"…","source":"host_references","write_id":"h570-rest-read-none","deadline_ms":5000,"retire":{"key":"zqnosuchmarkh570","revision":0,"order":0}}}
< {"request_id":"w3","outcome":"missing"}
```

The first is a Find for the mark's word, which the contract covers ("A result of `host_references` carries the key and the revision as handed in"). The second is a use that the judging rule defines and the caller rules do not name: a `retire` at order 0 takes out nothing that was handed in above 0 and "answers `changed` with the pair that stands", so it reads one key's pair for any reference; the mark still stood behind it (`p2` in the file).

**What it told the host in each state** (1,915 reads a state by the Find, road `probe`; the host's own position is 2,302 but in rows 2 to 4, where its list itself says a day or a week behind):

| state | the host's own list says | the mark read back | what the host then knows | answers that lack a record of the level index, before |
| --- | --- | --- | --- | --- |
| level | level | 2302 in 1,915 of 1,915 | the store stands as it left it | 0 |
| a day behind | a day behind | 2186 in 1,915 | as its list says | 419 of 3,830 |
| a week behind | a week behind | 1389 in 1,915 | as its list says | 1,925 |
| a hand-in cut short behind 46 of 92 writes | a day behind, batch unsettled | 2186 in 1,915 | the batch is not settled; replay it | 350 |
| the store put back from a copy | **level** | **2186** in 1,915 | the store is a day older than the list: start at 2186 | 419 |
| an index the store never held | **level** | **no mark** in 1,915 | nothing stands: hand in all | 3,054 |
| the workspace's memory deleted | **level** | **no mark** in 1,915 | nothing stands: hand in all | 3,054 |

**Taking the hand-in up again from the store's word** (`logs/phase-b5.log`, `logs/phase-b7.log`; each followed by all 3,830 Finds again, held against the level index's answers):

| state | by the host's list (the contract's road) | by the store's mark | answers with the level index's records behind it |
| --- | --- | --- | --- |
| cut short | (replay of the batch) | read 2186 in 6.2 ms; 93 writes in 0.53 s, all `written` (46 stood already and were sent again equal) | 3,830 of 3,830 |
| put back from a copy | 0 writes; 419 answers still lack a record | read 2186 in 5.3 ms; 42 records the index lacked and 50 whose state had changed, 93 writes in 0.93 s | 3,830 of 3,830 |
| never held | 0 writes; 3,054 still lack | no mark; 1,162 writes in 6.2 s | 3,830 of 3,830 |
| deleted | 0 writes; 3,054 still lack | no mark; 2,323 writes in 9.3 s: each of the 1,161 keys answered `missing` at its old order ("`missing` if the key stands retired"; the README: the delete "keeps of each its order") and `written` at the next | every record of the level answers is there (0 of 3,830 lack one) |

**An older copy of the host cannot move the mark back.** With the mark at 2,302, a second copy of the host that still believes 2,186 hands in its mark at that order: `{"request_id":"w1","outcome":"changed","key":"zqlevelmarkh570","revision":2302}`. The `order` rule fences it, and the answer tells it the position that stands.

**What it costs** (quiet series of three rounds against one daemon, 1,915 reads a round, about 5,200 references in the workspace; `times.md`, `logs/after.log`, `logs/markcost.log`):

- The read by a Find: median 4.64, 4.66, 4.69 ms (95th 4.88 to 4.93), 193 bytes, and nothing on the Find behind it (11.49 and 11.37 ms against 10.79 and 11.37 alone).
- The read by a `retire` at order 0: median 3.18, 3.16, 3.20 ms, 258 bytes, but the Find behind it takes 19.33 and 19.25 ms against 10.79 and 11.37 alone (two runs of 479 questions each): 8 ms more, so this read is the dearer one ahead of a question. What it makes the next Find read again I did not trace.
- The mark's own write, a `refer` over the mark ahead of it: median 12.55 and 14.90 ms (two runs of 100), against 4.62 and 4.52 ms for a `refer` of a new key; one a batch.

**Two forms of the mark.** With its word as a field, a Find reads it, and a question can find it: my word holds `level` and `mark`, and the question `level` got the mark as a result in 2 of 3,830 Finds on the level index (3 on the week-old one), a place at `limit` each. A host takes it out by its key, or picks a word no term can hold. With no field (`"fields":[]`) no question finds it (`cases/bare-mark-tip.txt`: a Find for its own word answers no result), and only the `retire` at order 0 reads it.

**What it does not do.** The answer that a reader or a model sees still says `stale` beside an index that the host has just proved level. A second host on the same store has to know the rule and the key. The mark is as true as the host's discipline: handed in ahead of a batch's end it would say level for an index that is not. And the position is the host's count of its remote's changes; a remote with no change feed gives none.

**What I would change.** Words alone, in `docs/portable-contract.md` under "Records the host owns", behind "While the store stands as the host left it, the host keeps them level from its own list of the keys it handed in": that no answer says whether the store stands so, that a store put back from a copy and `workspace delete-memory` leave the list ahead of the store, and that a host which has to know hands in, behind each batch, a reference of its own whose `revision` is its position in its system's changes, and reads it back by a Find for a word of its field before it trusts its list. No code, no test of the product; the three sentences are true of the tip (this finding's runs).

**Limits.** One remote with a counted position; the states were made by hand, each once; the mark's read was not run under a lost daemon or an archive; the `retire` at order 0 is read off the contract's judging rule, which a later build may restate. No harness and no model ran. Records: `~/research/outside/` (`handin.ts`, `drive.ts`, `runs/*-tip.jsonl`, `cases/`, `logs/`), and under `outside/h570/` on the branch `eid-outside/eid-1/outside-h570-fields`.

**Added at 17:45 UTC.** Three things behind the first filing.

1. *Behind the operator's delete, "hand in all" is what the read lets a host know, not what it must do.* `workspace delete-memory` "takes the references that a host handed in for the workspace too" on purpose, and decision D138 keeps each key's order so that a hand-in that comes late brings no pointer back. A host that does hand in again goes above each key's last order (the 1,161 `missing` answers of the table's last row); whether it should is its own rule and the operator's.
2. *A fourth documented act leaves the host's list ahead of the store in the same way, and I did not run it:* the hand-over of a workspace to another data root, whose file "holds no reference that a host handed in" (README, "Handing one workspace's memory to another data root"). The README tells the operator; no answer tells the host.
3. *The words are on the branch,* as commit `345fdc0a40` (`docs/portable-contract.md` alone, ten lines in the paragraph on a `reference` source, a commit of its own so that it can be taken or left by itself). With them in the tree: `bun scripts/check-doc-anchors.ts 604c2afce4` ("doc anchors: no citation fails (4 notices)"), `scripts/forbid-comment-markers.sh` exit 0, `cargo test --locked` of `portable-contract` (290 passed), `portable-conformance` (367 passed) and `portable-gateway` (50 passed), and `cargo nextest run --profile ci --all-features --locked -p daemon --test hidden_pairs --test lifecycle_cli --test portable_gateway --test portable_isolation --test release_contract_conformance` (622 passed, 9 skipped), which are the targets that read the document. They say of the mark's read only the Find, which the contract covers; the `retire` at order 0 is left out of them. Their text: "No answer says whether the store stands so: behind a store put back from a copy, and behind an operator's delete of the workspace's memory, the host's list names references that the store no longer holds, and a Find answers with the same words as before. A host that has to know hands in, behind the last `refer` or `retire` of each round of its hand-ins, one reference more under a key that none of its records has: its `revision` is the host's own count of its system's changes up to that round, and its one field is a run of letters that no term of a reader's question matches. A Find for that field answers the revision that stands. Where it is the host's count, the store holds the round; where it is another, the references stand as of the round that it names, the difference says how far they are behind, and the host hands in again from there; where the Find answers no result, no hand-in of the host's can be taken to stand, and what the host hands in again goes at an order above each key's last, since a key that a delete took stands retired at its order."

**Added at 17:58 UTC: the costs go by the store's size.** The times above were taken with about 5,200 references in the workspace. With about 12,000 there (the six indexes of the lag series added; `logs/after2.log`, two runs of 479 questions each): the read by a Find takes 7.82 and 7.78 ms (median) and still leaves the Find behind it as it was (18.86 and 18.45 ms against 19.41 and 18.35 alone); the read by a `retire` at order 0 still takes 3.27 and 3.31 ms, and the Find behind it 34.76 and 34.55 ms, so 16 ms more where it was 8. In the second workspace, which holds about 1,200 references of its own, the same three read 7.96 and 7.95 ms, 3.33 and 3.34 ms, and 30.90 and 31.00 ms against 16.33 and 16.28 alone: a Find's time there rose from about 10 ms to 16 ms with the references that other workspaces of the same store took on, and the cost behind a write rose with it. This is the region of seats h469, h497 and h525 and no part of this bet; I did not trace it.
