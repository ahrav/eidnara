OUTSIDE explore: a host that makes its own merge of two Finds has no count of terms to merge by: by rank alone its list is out of the build's own order in 74% of the questions of two to four words at a cut of 5, and loses a record of more terms in 32%

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h451 (explore, fields), for the source's statement O3.4, clause "the host combines local candidates with authorized live results". The finding `OUTSIDE-explore-least-served-merge` weighs the provider's own merge. This one weighs the other reading of the clause, in which the host combines: what a Find's answer gives a host that wants an order of its own between the two sources, such as a live record ahead of the memory that it supersedes, or its tracker's order kept.

**The idea, and where it comes from.** A distributed search engine answers a query from many shards. Each shard returns its best hits, and the coordinator merges those lists into one. It can do so only because every hit travels with the values it was sorted by; the same holds for any merge of sorted runs in a database. Without the keys only the positions are left, and a merge by position (one of each in turn, or reciprocal rank fusion, which for two lists that share no record is the same list) does not keep an order by key. A Find's answer is such a list without its keys: a result holds `source`, `key`, `revision`, a `label` and under version 2 a `provenance`, and the contract says "an answer shows no rank". The build's order rests on one small number for each record, the count of the question's distinct terms that it holds, and that number does not leave the gateway.

**Why a host would merge by itself.** On the tip a spanning Find that is full of memories shows no live record (seat h431's case s34; 1,094 of 2,968 Finds at `limit` 5 in my runs), and the way the documents leave is two Finds, one of each source: a Find of `host_records` alone "sends the daemon nothing". With any order of its own the host is in the same place.

**The run.** Default branch at `0c8b9e4804`, x86_64, the build and the corpus of `OUTSIDE-explore-least-served-merge` (159 memories from the repository's decision and roadmap records; 1,124 merged pull requests as the changing source, the host's fetch a page of 100, newest first). For each of the 1,564 questions the driver asks `memory` alone and `host_records` alone at `limit` 32 through `eidnara-host gateway` (run `tip-a`; `bun drive.ts tip-a <data root> <program> --per-source`). `bun analyze.ts` then merges the two answered lists as a host could, cuts at 5, 10 and 32, and counts with a model of the build's term counts, which it first holds against the build: the model's first 32 are the build's answer in 4,692 of 4,692 Finds of each source alone. A question of one word has one count, so no merge of it can go wrong; the table holds the 637 questions of two to four words for which both sources answer a record. "Out of order": the cut holds a record with fewer of the question's terms ahead of one with more. "Loses": the cut leaves out a record with more terms than one it keeps.

| the host's merge of the two answers | cut | out of order | loses a record with more terms |
| --- | --- | --- | --- |
| one of each in turn, memory first (also reciprocal rank fusion) | 5 | 474 of 637 (74.4%) | 202 (31.7%) |
| | 10 | 527 (82.7%) | 214 (33.6%) |
| | 32 | 566 (88.9%) | 114 (17.9%) |
| one of each in turn, the live source first | 5 | 387 (60.8%) | 276 (43.3%) |
| | 10 | 470 (73.8%) | 214 (33.6%) |
| | 32 | 509 (79.9%) | 114 (17.9%) |
| all memories, then the live records | 5 | 37 (5.8%) | 370 (58.1%) |
| | 10 | 76 (11.9%) | 394 (61.9%) |
| | 32 | 224 (35.2%) | 355 (55.7%) |
| by the count of terms, then one of each in turn | 5, 10, 32 | 0 | 0 |

The last row is 0 by its construction and needs the count, which the host does not have: the row says what the number would buy, and no build of mine sends it. On the second corpus (562 memories, the newer 562 pull requests as the source, 397 such questions) the first merge is out of order in 276 (69.5%), 292 (73.6%) and 305 (76.8%) and loses a record of more terms in 117 (29.5%), 90 (22.7%) and 10 (2.5%).

A host cannot work the count out for itself either. For a live record it holds the text, but which pieces of a question are terms is the provider's ("Which parts of a query count as terms is the provider's"), the build drops 32 listed words where another term stands, and outside ASCII the lowering is the provider's. For a memory it holds no text until it has read each result: up to 32 Reads for one question.

**What I would change.** One member more on each result of a version 2 Find, which no release has published: the place of the record in the provider's ranking as a number that two results share exactly where the ranking leaves them equal. The contract already has that notion ("where the provider's ranking leaves two results equal, the one whose source stands earlier in the Find's `sources` comes first"), so the member shows what the tie rule speaks of and no more. For this build the number is the count of terms. Stated as a rank class and not as a count, scoring stays the provider's: the contract would promise only that of two results of one binding, one build and one question, the one with the higher number never follows the other in a spanning answer. A client that does not know the member ignores it by the rule on open answers ("A client ignores an unknown member at any depth"). With it a host merges two answers into the provider's own order and puts its own rule inside a class, and no second implementation of the matching stands at the host.

**Where in the code.** `crates/portable-gateway/src/find.rs` at `0c8b9e4804`: the count is `Memory::matched` (line 466) and the first member of `Ranked::Candidate` (line 540); `search` drops both when it fills `places` (lines 845 to 853 and 913 to 921). `crates/portable-contract/src/answer.rs`, `FindResult` (line 979), holds no place for it.

**Limits.** No prototype stands behind the member: the counts above are the model's, held equal to the build's order in 9,384 Finds of one source. The questions are drawn from the records of one repository; the host's fetch is a model. Whether hosts would merge by themselves once the provider's own merge takes the sources in turn is not shown; this finding is the smaller of the two, and stands where a host wants an order that the provider does not have. Files: `~/research/outside/table-a.md` and `table-b.md`, section 7 of each; on the branch `eid-outside/eid-1/outside-h451-fields` under `outside/h451/`.
