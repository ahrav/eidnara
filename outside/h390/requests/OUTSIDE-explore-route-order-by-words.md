OUTSIDE explore: asked by words that a record holds, an order by the search route gives 42 or 43 of 60 memories the first place where the default branch's Find gives 53; a fourth order that leaves every record with a term in its place keeps the 53 and still gives 20 of the 24 paraphrases their memory within 10

## What I need

Nothing. This is an outside seat's finding for the lead. It corrects the proposal of my second finding (`OUTSIDE-explore-find-by-route-order`, "What I would change", step 1).

## What I have

Seat h390 (explore, system; for the source's statement O5.2). My second finding measured the prototype's orders on the repository's 24 paraphrased questions, which were written for the fused route's own test. The tool mode's description asks a model for another kind of query: "A few distinctive words that the record's text would hold" (README line 1369 and the listing behind it). So I asked the roads by words too, and the answer changes which order I would propose.

**What I did.** Four sets of queries made by rule from the repository's 60 memories, one query a memory, whose target is that memory (`outside/h390/rig/keyword-queries.ts`; the queries themselves are `records/keyword-queries.txt`). A word is a piece of the memory's lowered text of four characters or more that is none of the Find's 32 stop words; its frequency is the number of the 60 memories that hold it as a substring.

- `rarest_3`: the memory's three rarest words ("branches squash feature"): the best case for a search by words.
- `rarest_1`: the rarest word alone ("limiter").
- `middle_2`: the two words in the middle of the memory's words by frequency ("merged main").
- `commonest_2`: the memory's two commonest words ("rate after", "from live"): words that the record holds and many others hold too. Words such as "from" are among them, since the Find's stop list does not hold them.

Each set went through the plugin's `eidnara_search` (OpenCode, the four capabilities off, limit 10) and the gateway's Find at limit 32 under the tip's order and the prototype's orders, on a standard installation and with search admission installed and the projection caught up (`outside/h390/rig/keyword-queries.test.ts`; `roads-keywords-1.json` on the second prototype commit, `roads-keywords-2.json` and `roads-keywords-3.json` on the third; build and host as in my other findings; scripted models).

Then a third prototype commit, `9bfe67ca46`: a fourth order, `behind`. The scan's rows keep the order they have on the default branch, and the rows that the route ranks and that hold no term of the query stand behind them. A record that holds a term stands where the tip's Find puts it.

**What I saw.** How many of the 60 queries of a set gave their memory the first place, and a place within the first 5 and 10 (`jq -r -f outside/h390/rig/keyword-counts.jq roads-keywords-3.json`; where the three runs differ, the three figures stand in their order):

| State | Road | `rarest_3` at 1 | `rarest_1` at 1 | `middle_2` at 1 | `commonest_2` at 1 | `commonest_2` within 5 | `commonest_2` within 10 |
|---|---|---|---|---|---|---|---|
| standard | plugin `eidnara_search`, limit 10 | 60 | 60 | 60 | 53 | 60 | 60 |
| standard | Find, the tip's order | 60 | 60 | 60 | 53 | 60 | 60 |
| standard | Find, `any` and `behind` | 60 | 60 | 60 | 53 | 60 | 60 |
| ranked search set up | plugin `eidnara_search`, limit 10 | 60 | 59, 60, 58 | 56 | 43, 42, 44 | 58, 59, 58 | 59 |
| ranked search set up | Find, the tip's order | 60 | 60 | 60 | 53 | 60 | 60 |
| ranked search set up | Find, `matching` and `append` | 60 | 60 | 56 | 43, 42, 44 | 58, 59, 58 | 60 |
| ranked search set up | Find, `any` | 60 | 59, 60, 58 | 56 | 43, 42, 44 | 58, 59, 58 | 59 |
| ranked search set up | Find, `behind` | 60 | 60 | 60 | 53 | 60 | 60 |

(`middle_2` ran once, in `roads-keywords-3`; `behind` twice, in the second and third run.)

1. **Asked by a record's rarest words, every road and every order gives the record the first place**, in both states, but for one or two of 60 single words under the route's own order.
2. **Asked by words that many records hold, the search route's order is worse than the reference ranking's.** Of the 60 `commonest_2` queries the default branch's Find gives 53 memories the first place and all 60 a place within 5. The plugins' own search with ranked search set up gives 42 to 44 the first place and 58 or 59 a place within 5, and one memory no place within its 10 ("from live" for the memory of the shared types: place 1 at the tip, absent from the plugin's answer, place 10 under `matching` and 13 under `any`, `roads-keywords-1`). The orders `matching`, `append` and `any` take that over word for word: 42 to 44. The reference ranking puts a record that holds both words ahead of one that holds one; the route's fusion of its lanes does not hold to that. `middle_2` shows the same in small: 56 against 60.
3. **`behind` keeps the reference ranking's places** (60, 60, 60, 53 at the first place, as the tip in every cell) because it moves no record that holds a term.
4. **And `behind` keeps most of what the route adds on the paraphrases.** The 24 questions under `behind` (`roads-proto-3.json`): ranks `[1,12,1,1,9,13,6,1,8,3,10,3,1,4,1,null,3,19,6,2,2,1,1,1]`, that is 9 at the first place, 15 within 5, 18 within 8, 20 within 10 and 23 within 32, against the tip's 9, 15, 16, 16, 16 and `any`'s 15, 18, 22, 22, 23 on that store. On a standard installation it answers the tip's keys in the tip's order for all 24 (`equals_tip`), `memory_find` answers the Find's keys, and a Find at limit 8 costs what the other orders cost (median 90.28 ms against the tip's 5.37 and 5.38 on that run).

**What `behind` does in the must-not cells** (`roads-must-nots-4.json`, `must-nots-4.txt`; eight cells, the tip's order and the four orders). The same Find five times in one process and in two processes: the same keys. A version 2 binding: the keys of the version 1 binding for all 24 questions. Another workspace's memory with the wanted one's words: in no answer. An archived memory: place 8 before (the tip's place), absent at once and once the projection had caught up. A revised memory: absent at once, at revision 2 with the new text once caught up. A binding made with the project's memory off: 0 results. Two cells that my second finding did not have, which hold under every order:

- *A rejected approach that expires 25 s behind its creation*, asked by three of its words: while it stood, place 1 under the tip's order and `behind`, 6 under `matching` and `append`, 8 under `any`; behind its expiry, in no answer under any order, though the projection had ranked it (`roads-must-nots-3.json`, `roads-must-nots-4.json`).
- *A memory marked stale* by `/eidnara-memory-mark mark_stale <id> --yes` (the command answered "It leaves the block and the ranked search, and stays listed"): before, place 3 of 3 under the tip's order and 1 under `matching`, `append` and `any`; at once, with the label `outdated` under every order, place 3 under the tip's order, `matching`, `append` and `behind`, and the last place under `any` (17 of 17 and 18 of 18 in the two runs).

**What changes in my second finding.** Its counts stand. Its proposal does not: I proposed `matching` as a first step because it stays inside the contract as written. It does, and it costs a search by words 9 to 11 first places of 60 where the words are common ones, and 4 of 60 in the middle set, for a gain of 3 to 5 first places among 24 paraphrases. I withdraw that step. What the numbers support is `behind` alone:

- no record that holds a term of the query moves, so every Find that the default branch answers today is answered the same, on a standard installation and where ranked search is set up;
- the records that the route ranks and that hold no term come behind them: 20 of 24 paraphrases within 10 and 23 within 32, where the tip has 16 and 16;
- the contract's second ranking guarantee (line 782) holds as written, and one rule changes: line 790's "A record of `memory` that matches no term of the query is no result", with the sentences that repeat it (lines 798 and 826, and the tool's description in the README), under a later version or a capability that Bind lists;
- the reports must say `stale` where the projection is behind, which the prototype does not do (every report in every cell reads `complete`, `current`).

**And one thing for whoever sets ranked search up on a standard installation**, apart from the tool mode: the plugins' `eidnara_search` answers a query of a record's commoner words worse through the route than through its reading of the stored rows (42 to 44 against 53 first places of 60, one memory out of the first 10). The repository's one check of the route against that reading, `fixture-production-search.test.ts`, asks paraphrases alone and holds the route to "recall at 5 and at 10 no lower", so it cannot see this. A second question list of the kind `keyword-queries.ts` makes, held to the same two lines, would.

**Limits.** The sets are made by rule from the records themselves and are not what a model asks: `rarest_3` is the best case for words, `commonest_2` an unkind one (its queries hold words such as "from" and "after"). One store of 60 short memories; scripted models; a debug build; three runs of the three first sets and one of `middle_2`, each on a data root made anew. The route's order differs a little between data roots with the same texts (42, 43, 44), and I did not look for the cause. Nothing here weighs a first place lost on a query by words against a memory gained on a paraphrase; that needs a model and tasks.

**Records.** `outside/h390/records/` on the branch and `~/research/outside/h390/records/` on this host: `roads-keywords-1.json`, `-2`, `-3` with their logs, `keyword-queries.txt`, `roads-proto-3.json`, `roads-must-nots-3.json`, `roads-must-nots-4.json`, `must-nots-4.txt`. The prototype's third commit is `9bfe67ca46` on `eid-outside/eid-1/outside-h390-system`.
