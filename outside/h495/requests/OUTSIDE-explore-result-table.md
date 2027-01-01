OUTSIDE explore: result table, part 1 (the statement by clause, the cases in which it was not met, the documents' sentences, the bet against the runs)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h495 (explore, fields), for the source's statement O3.4; x86_64 by `uname -m`; from 01:41 UTC on 1 January 2027; default branch at `479679e536`; branch `eid-outside/eid-1/outside-h495-fields` (prototype `27f0e2181b`, records `722411b660` and later), no pull request. The findings: `OUTSIDE-explore-best-limit-records-suffice` and `OUTSIDE-explore-answer-names-no-terms`. Part 2 (`OUTSIDE-explore-result-table-2`) holds what was tried row by row, what failed, what was not done and the decisions.

**The runs behind every figure.** A real build of the tip (payload-manifest digest `4c093ab4...3d75`, program sha256 `d6f21f35...a1a3`) and of the prototype (digest `68bf65e0...fabd`, program sha256 `34e1d80a...cd39`), one daemon of the tip's build under a data root of the seat's own, 161 seeded memories, two remotes made from the repository's own history (1,148 merged pull requests; 13,044 commits), 1,950 questions, every Find a line to `eidnara-host gateway` on a version 2 binding. "The whole remote's answer" is the tournament's through the tip's gateway (each 1,024 records in a Find of their own, the live records of those answers in a last one); where a remote fits one Find it is that Find's answer in 9,750 of 9,750. Tables: `outside/h495/table-a.md`, `table-c.md`, `table-v1.md` on the branch.

**The statement by clause.**

| clause of O3.4 | what the runs show |
| --- | --- |
| one query spans local memory and a changing external source | Yes in form, in every Find of every run: `memory` and `host_records` in one request, one ranked list. For a person whose system holds more than 1,024 records the example's Find carries no record at all (case 1 below). |
| the host combines local candidates with authorized live results | For a remote that fits one Find: yes (the example at 1,024 records: 32 results, 28 live). Above it, by the three roads the tip gives: the example combines nothing; a page combines wrongly in 942 of 1,950 questions at `limit` 32 (193 of 195 on the larger remote); the tournament combines rightly and ships every record's text in every question (1.2 MB and 3 Finds; 9.6 MB and 14 Finds). By the road of this bet, the remote's best `limit` records by the Find's terms: rightly in 9,750 of 9,750 and 975 of 975, with at most 32 records shipped, and with the prototype's members with no text shipped at all. |
| freshness is reported for each source | Unchanged by this bet: `current` beside both sources in every answer of every road (seats h431 and h459 hold the findings on it). The roads of this bet move nothing in it: the service is asked once, at the instant the example already records as `fetched_at_ms`. |
| a current local index claims no complete coverage of a remote system | In the documents: yes, and I found no sentence that claims it. On the line: `complete`, `current` stand beside `host_records` in every answer, also in each of the answers below that lack records of the remote. The contract says so of `complete`; what a host needs in order to make its own word for the remote true is to know whether it selected by the provider's terms, and no answer of the tip tells it. |

**Each case in which the statement was not met.**

| # | case | the run | the count |
| --- | --- | --- | --- |
| 1 | The example for a person with 1,148 records shows no live record. | `live_question 127.0.0.1:47611 h495 ws-h495 'scan bound of a Find' <tip's eidnara-host> gateway`, service `svc.ts` with 1,148 records; standard error `live_question: the service's answer is over 1024 records or 8 MiB`; line ends `{"outcome":"unavailable","source":"host_records"}` (`cases/e01-over-the-bound.*`) | 18 results, 0 live; with 1,024 records the same question gives 32 results, 28 live (`cases/e02-at-the-bound.*`) |
| 2 | One Find with the newest 1,024 of 1,148 records is not the whole remote's answer, and reads `complete`, `current` beside both sources. | road `page`, runs `tip-a`, `tip-b` | 56, 107, 220, 422, 942 of 1,950 at `limit` 1, 2, 5, 10, 32; at 32 they lack 3,165 live records, and 83 lack the remote's first |
| 3 | The same with the newest 1,024 of 13,044 records. | road `page`, runs `c-tip-a`, `c-tip-b` | 43, 78, 142, 173, 193 of 195; at 32 they lack 4,757 live records, and 179 lack the remote's first |
| 4 | A host that asks its tracker for the records that hold a word of the question, the newest first, a page of 100. | road `words100`, runs `w-tip-a`, `c-w-tip-a` | 413, 568, 791, 905, 1,052 of 1,950; 44, 69, 119, 153, 176 of 195 |
| 5 | The same with a page of 1,024. | road `words1024` | 8, 18, 33, 52, 88 of 1,950 (all among the 369 questions as written); 34, 46, 73, 84, 103 of 195 |
| 6 | A host that selects its best `limit` by the terms of the contract crate's `query_terms`, which are not the gateway's. | road `ref`, runs `tip-a`, `c-tip-a` | 1, 7, 23, 42, 98 of 1,950 (all among the questions as written: 98 of 369 at 32); 1, 1, 3, 6, 14 of 195 |
| 7 | On a version 1 binding a page fails as on version 2. | road `page`, run `v1-tip`, every fifth question | 10, 20, 41, 79, 178 of 390 |
| 8 | Outside ASCII a host in another runtime takes other terms than the provider. | `bun unicode.ts`, five made-up cases (`cases/u01-outside-ascii.md`) | the terms differ in 3 of 4 scripts (Devanagari, Thai, Arabic with its short vowels), the count of the matching record in 2 |

In cases 2 to 7 every answer reads `complete`, `current` beside both sources. None of them is a fault of the gateway against its contract: the contract says that `complete` speaks of the candidates alone. They are the answers a host gets on the roads that the tip leaves it for a remote above the bound.

**Where the statement was met by the road of this bet.** The remote's best `limit` records by the build's terms and order: `doc` (the terms from the contract's document) 0 of 9,750, 0 of 975 and, on version 1, 0 of 1,950 answers differ from the whole remote's; `sentinel` (the terms read through a Find of the tip) 0 of 9,750 and 0 of 975; with the prototype's members `checked`, `probe` and `signature` 0 of 9,750 and 0 of 975 each.

**The documents' sentences held against a run.** No sentence was contradicted. Held and kept:

1. `docs/portable-contract.md`, Records the host owns: "`complete` for such a source speaks of the candidates of this request alone: it says nothing of a record that the host did not send". Cases 2 to 7: `complete` beside every one.
2. The same section: "No two entries share a source and a key. The provider ranks those entries against the query by their `fields`". The road `signature` rests on it: a field of held terms is ranked as the text is, in 9,750 of 9,750.
3. What the default branch's build serves: "A candidate that holds none of them is no result ... of two candidates that hold equally many, the one whose key is lower in byte order." Every selecting road rests on it; 0 answers differ. And `cases/s01-sentinels-tip.txt`: of five one-word candidates for "the scan bound of a Find", `scan`, `bound` and `find` come back, `the` and `of` do not.
4. What a build of release 1 serves: "The build takes the reference function's lowered terms as the terms of the query, except that it omits every whole term equal to `an`, `and`, ... when at least one unlisted term is present". The prototype's `terms` are that rule's in 1,950 of 1,950 questions.
5. The same item: "finds a term inside a longer word too". The host's own count by that rule is the prototype's `matched` in 402,387 of 402,387 live results (78,355 of 78,355 on the second remote).
6. What the default branch's build serves: "A Find of `host_records` alone sends the daemon nothing." Part 2, row 14: with the daemon stopped under a bound gateway such a Find still answers.
7. `crates/portable-conformance/examples/live_question.rs`, head comment: "An answer of more than 1,024 records or over 8 MiB is no usable one, and a line on standard error names the bound." Case 1, word for word.
8. `docs/ROADMAP.md`: "one Find ranks memory together with the records that a host sends with it, and reports on each source apart." Every Find of the runs.
9. Evolution's rule that a client reads an answer of a later build: the stock example, through the contract crate's client, reads the prototype's answers with two members more and prints its line (`cases/e03-stock-client-on-the-prototype.*`).

One sentence that is true and that a host can misread: "`candidates` | list of objects | 0 to 1,024 entries". It reads as the size of a remote that a Find can take. The gateway keeps the best `limit` of them, at most 32; the bound is only room for a host that does not know the order.

**The bet's expectations against the runs.**

| expected | measured |
| --- | --- |
| (1) The example answers `unavailable` above the bound. | Yes, word for word (case 1). |
| (1) One Find with a page cut at 1,024 differs from the whole remote's answer in more than a fifth of the questions at `limit` 32. | 942 of 1,950 (48.3%) with 124 of 1,148 records unsent; 193 of 195 on the larger remote. |
| (1) The tournament is exact and ships every record's text for every question. | Exact against one Find of a whole remote that fits (9,750 of 9,750). 1,175 records and 1.2 MB a question at `limit` 32 in 3 Finds; 13,249 records and 9.6 MB in 14 Finds. |
| (2) With the terms in the answer the host asks its service in sorted order and stops by a threshold rule; the answer equals the whole remote's in every question. | Equal in every question. The threshold rule was not needed and I had the mechanism wrong: the gateway keeps the best `limit` candidates before it merges, so the stop is fixed at `limit` records, with no second round. |
| (2) A median of at most 64 records shipped. | Median 32 at `limit` 32 (mean 28.0; at most 64 on the road that asks twice). |
| (2) Less than a tenth of the bytes on the gateway's input. | 62,835 against 1,202,279 (5.2%) with texts; 2,649 (0.2%) with held terms in the text's place; on the larger remote 38,098 and 3,191 against 9,632,162. |
| (2) A `complete` for the live source that the host proves for each question or else writes as `partial`. | In part. The host can check, in each answer, the terms it selected by (1,335 of 9,750 beliefs were wrong and were caught) and its own count of each live result (0 of 402,387 differ). Nothing in an answer proves the order of the records that were not sent; that rests on the build's document. |
| (3) A host that guesses the terms fetches a counted multiple of the records. | For the questions as written, the records that hold a term of `query_terms` are 893.5 on average of 1,148 against 491.9 by the build's terms (10,083 against 4,778 of 13,044): 1.8 and 2.1 times. And worse than a multiple: selecting by the guessed terms gives a wrong answer (case 6), and on the larger remote more than 1,024 records hold a term of the build's own in 1,102 of 1,950 questions, so a filter by terms, guessed or not, does not fit a Find; the order by the count and the cut do. |
