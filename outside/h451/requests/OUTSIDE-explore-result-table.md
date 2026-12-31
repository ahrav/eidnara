OUTSIDE explore: result table, part 1 of 2 (the statement by clause, the cases in which it was not met, the documents' sentences held against runs, the bet's expectations)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h451 (explore, fields), for the source's statement O3.4; x86_64; from 15:20 UTC on 31 December; default branch at `0c8b9e4804`; branch `eid-outside/eid-1/outside-h451-fields`. Every count below is from `outside/h451/table-a.md` (first corpus: 159 memories, 1,124 live records, 1,564 questions, 15,640 spanning Finds a run) or `table-b.md` (second corpus: 562 memories, 562 live records, 1,020 questions, 10,200 spanning Finds a run), both written by `bun analyze.ts` from runs through `eidnara-host gateway`. Part 2 holds what was tried, row by row, and what was not done.

**The statement, clause by clause.**

| clause | on the tip's build | the count |
| --- | --- | --- |
| one query spans local memory and a changing external source | yes: one Find names both sources and is answered with one list and a report for each | 15,640 of 15,640 and 10,200 of 10,200 Finds answered with two reports (runs `tip-a`) |
| the host combines local candidates with authorized live results | in form: one ranked list, cut once. Not in substance wherever the cut meets records of equal term count: the provider's rule then takes memories alone, and nothing the host sends moves it | no live record in 6,190 of the 19,448 Finds at `limit` 2 to 32 in which both sources hold a record with the terms of the answer's last result, and in 3,464 of 3,464 at `limit` 1; the order of `sources` changes 0 of 7,820 pairs of Finds and the order of the candidates 0 of 15,640 |
| freshness is reported for each source | in form: each report holds the word; it has one value | `current` in 31,280 of 31,280 reports of a run (seat h431 found the same and why) |
| a current local index claims no complete coverage of a remote system | in the documents, yes ("it says nothing of a record that the host did not send, and nothing of the system the host took the candidates from"). In the answer the bare word stands beside the external source in every Find, also where the host sent a cut page; no build serves the contract's local index of a remote system (`host_references`) | `complete` beside `host_records` in 15,640 of 15,640 Finds; for 253 of the 1,564 questions the tracker holds more records with a word of the question than the page of 100 that the host sent (up to 375), 2,530 Finds |

**The cases in which the statement was not met** (first corpus unless said; each is a row of `table-a.md` or `table-b.md`, section 2).

1. `limit` 1: where both sources hold a record of the most terms, the one result is a memory in 2,188 of 2,188 Finds (second corpus 1,276 of 1,276), whatever the order of `sources`.
2. `limit` 2: no live record in 1,736 of 2,678 Finds in which both hold (64.8%); second corpus 1,142 of 1,712 (66.7%).
3. `limit` 5: 1,094 of 2,968 (36.9%); second corpus 780 of 1,930 (40.4%).
4. `limit` 10: 678 of 3,062 (22.1%); second corpus 474 of 1,990 (23.8%).
5. `limit` 32, the contract's largest: 124 of 3,102 (4.0%); second corpus 162 of 2,006 (8.1%).
6. In each of cases 1 to 5 both reports read `complete`, `current`, and no member of the answer says that records of the live source matched and were cut.
7. The host's own order of its live records plays no part: the same page sent in the opposite order gives the same results in 15,640 of 15,640 Finds under version 2 and under version 1. Among live records of equal count the lower key stands first, so `pr/1000` stands ahead of `pr/999`.
8. A host that merges two Finds of one source each, the way the documents leave it, has no count of terms: by rank alone its list is out of the build's order in 474 of 637 questions of two to four words at a cut of 5 (74.4%) and loses a record of more terms in 202 (31.7%) (`OUTSIDE-explore-answer-carries-no-count`).
9. The report of `host_records` reads `complete` in 2,530 Finds whose page the host had cut at 100 of up to 375 records. The contract's sentence covers it; the host has no member to say it (seat h431's finding `OUTSIDE-use-freshness-one-value`).

**The sentences of the documents held against a run.** None was contradicted. Each was kept by the count beside it.

| the sentence (`docs/portable-contract.md`) | the run that held it | kept in |
| --- | --- | --- |
| "In the one list of a Find, a record that holds more distinct terms stands first; of records that hold equally many, memories stand first, the newest first; of two candidates that hold equally many, the one whose key is lower in byte order." | every spanning answer of `tip-a`, `tip-b`, `proto-tip` against a model's list | 46,920 of 46,920; second corpus 30,600 of 30,600 |
| "Under version 1 the order of the request's `sources` and `candidates` plays no part." | `v1-tipgw` (both orders of `sources`), `rev-v1-tipgw` (the page reversed) | 0 of 7,820 pairs differ; 15,640 of 15,640 the same |
| "A candidate that holds none of them is no result." and, of `memory`, "A record of `memory` that matches no term of the query is no result." | the audit of every answer | 0 results with no term in 125,120 and 81,600 answers |
| "the results are at most `limit` entries, ranked contiguously from the top" | the audit: every place filled while a matching record is left | 125,120 of 125,120; 81,600 of 81,600 |
| "within one build equal records ranked, query and limit, and under version 2 the same order of the Find's `sources` ... give equal results in equal order" | `tip-a` against `tip-b` | 0 of 15,640 differ; second corpus 0 of 10,200 |
| "A source that takes candidates reports, when searched, `complete` and `current`" | every report of `host_records` | 15,640 of 15,640; 10,200 of 10,200 |
| "For a candidate returned from `host_records`, Find returns the key and revision as sent" | the audit: each result of `host_records` is a key that was sent, at revision 1 | every result of 125,120 answers |
| "`complete` for a source of such a Find says that no record of that source which ranks above the answer's last result is left out" | each answer equal to the first `limit` of the rule's whole list | 125,120 of 125,120 |
| README, "It prints the memory's `object_id`, which is its key in Find and Read, and its `revision`." | 722 seeding statements (one probe, then the 721 memories of the two corpora); a Find's key is the printed id | the probe printed `{"object_id":"mem_bd6292aa9813759b6a42ef3afd54ff96","revision":1}`; every key of a memory result in 206,720 answers is a printed id |

One sentence reads otherwise than the build acts, as seat h431 wrote and my run confirms at scale: the coverage rule's "Under version 2, where the provider's ranking leaves two results equal, the one whose source stands earlier in the Find's `sources` comes first" does not reach a memory and a candidate, since the build's ranking never leaves the two equal: 0 of 7,820 pairs move with the order of `sources`.

**The bet's expectations against the runs.**

| the bet expected | the run gave |
| --- | --- |
| (1) more than half of the one-word Finds at `limit` 5 and 10 answer one source alone, and the order of `sources` changes none | less: 726 of 1,828 (39.7%) at 5 and 372 (20.4%) at 10; second corpus 498 of 1,212 (41.1%) and 246 (20.3%). Over all questions 36.9% and 22.1%; at `limit` 2 64.8%. The order of `sources` changes none: met |
| (2) seat h431's rule (the earlier source first) moves the starving to the other source in about as many Finds | met: 1,145 of 2,968 at `limit` 5, of which 547 leave out the live source and 598 the memory; a host that names `host_records` first gets no memory in 598 of 1,484 |
| (3) a round-robin inside equal counts gives both sources in every such Find at `limit` 2 and above, keeps the answer's rules, and costs no time | not met by round-robin: 185 of 2,678 at `limit` 2, 18 at 5, 6 at 10, 0 at 32. Met by the rule that carries the count across the term counts (`least-served`): 0 of 19,448 over both corpora. The answer's rules: 0 of 206,720 answers break one. Time: medians inside the same build's spread (5.6%); the 95th 13 to 17% lower, since fewer memories stand in the cut |
| (4) a host cannot make the merge itself from two Finds of one source each; 0 where each result carries its count | the first half met and counted (case 8). The 0 is by construction of a merge that sorts by the count; no build of mine sends a count |

**What least-served gives each source** (`table-a.md`, section 10; Finds in which both sources hold a record with a term, 3,102 a `limit`). At `limit` 5 the tip's answer holds 3.48 memories and 1.19 live records on average, least-served 2.41 and 2.26. The memory's own first record is a result in as many answers as at the tip (2,968 at `limit` 2, 3,068 at 5, 3,094 at 10, 3,102 at 32, the same four counts under both), and the live source's first record in 2,812, 3,002, 3,070 and 3,102 against the tip's 804, 1,596, 2,074 and 2,748.

**The requests of this seat.** `OUTSIDE-explore-bet` (answered "received"); the findings `OUTSIDE-explore-least-served-merge` and `OUTSIDE-explore-answer-carries-no-count`; this table in two parts, `OUTSIDE-explore-result-table` and `OUTSIDE-explore-result-table-2`; the note `OUTSIDE-explore-result`.
