OUTSIDE explore: result table, part 1 of 3 (the three roads on the default branch's build)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h390 (explore, system; for the source's statement O5.2; 4 hours from 01:47 UTC on 31 December 2026; host x86_64 by `uname -m`, 96 cores; the default branch read at `74b2e19ffc`; branch `eid-outside/eid-1/outside-h390-system`). Every run: debug profile, the development payload of `bun run payload:dev`, OpenCode 1.19.6, Pi 1.10.0, Bun 1.3.14, Node 24.24.0 first on the path, the repository's mock provider as every model. Records: `~/research/outside/h390/records/` on this host, `outside/h390/records/` on the branch. The rig files stand in `outside/h390/rig/` and run from `packages/e2e-tests` as `bun test ../../outside/h390/rig/<file> --timeout 1500000` with `EIDNARA_E2E_PAYLOAD_DIR`, `EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN`, `EIDNARA_E2E_SEARCH_ADMISSION_RECORDS_BIN` and `H390_OUT` set (`rig/run-roads.sh`).

"Standard" is a data root as a standard installation has it (no admission records). "Ranked" is the same data root after `install-search-admission` with the records of the repository's generator, once the dense lane had ranked each of the 60 memories and the projection's lag read 0. A count "of 24" is the number of the repository's 24 paraphrased questions whose wanted memory stood within the first N results.

| # | Run (record) | What was done | What was seen, word for word where short | Count |
|---|---|---|---|---|
| 1 | `bun test tests/fixture-production-search.test.ts` (`baseline-fixture-production-search.log`) | the repository's own test of the plugin's two search routes, unchanged, as a control | "2 pass 1 skip 0 fail", 65.46 s; `"legacy":{"recall_at_5":0.625,"recall_at_10":0.6666666666666666},"production":{"recall_at_5":0.75,"recall_at_10":0.9166666666666666}` | 16 and 22 of 24 within 10 |
| 2 | `retrieval-roads.test.ts` (`roads-tip-1.json`), standard | OpenCode `eidnara_search`, four off, limit 10 | ranks `[1,null,1,2,null,null,null,1,8,2,null,2,1,4,1,null,3,null,null,2,2,1,1,1]`; `not_set_up: 24` | 8 at 1, 15 within 5, 16 within 8 and 10 |
| 3 | same, standard | Pi `eidnara_search`, four off, limit 10 | the same 24 ranks as row 2 | 16 within 10 |
| 4 | same, standard | OpenCode `eidnara_search`, limit 32 | ranks `[1,null,1,2,31,16,null,1,8,2,null,2,1,4,1,null,3,27,15,2,2,1,1,1]` | 16 within 10, 20 within 32 |
| 5 | same, standard | gateway Find, version 1, mapped Bind, limit 32 | ranks `[1,null,1,1,null,null,null,1,8,3,null,3,1,4,1,null,3,null,null,2,2,1,1,1]`; reports `{"complete/current":24}`; results a question `[13,9,11,8,4,12,3,6,10,3,8,3,1,17,15,4,5,14,5,10,7,26,6,19]` | 9 at 1, 15 within 5, 16 within 8, 10 and 32; 219 results |
| 6 | same, standard | the Find at limit 8 beside the Find at limit 32 | `prefix_holds` true 24 of 24: the first eight keys are the same | 24 of 24 |
| 7 | same, standard | tool mode `memory_find`, limit 32, through `gateway --tools` | `listed: ["memory_find","memory_read"]`; `equals_find` true 24 of 24; the ranks of row 5 | 16 within 10 |
| 8 | same, ranked | OpenCode `eidnara_search`, limit 10 | ranks `[1,7,1,1,8,7,5,1,1,1,7,2,1,2,1,null,2,null,1,1,1,1,1,1]`; `not_set_up: 0`, `fallback: 0`; projection `"lag_commits":0`, `"rebuilds":{"completed":1,"recorded":1,"renewed":0}` | 14 at 1, 18 within 5, 22 within 8 and 10 |
| 9 | same, ranked | Pi `eidnara_search`, limit 10 | the same 24 ranks as row 8 | 22 within 10 |
| 10 | same, ranked | OpenCode `eidnara_search`, limit 32 | row 8's ranks, and question 18 at place 14 | 23 within 32 |
| 11 | same, ranked | gateway Find and tool mode `memory_find`, limit 32 | the ranks, the reports and the result counts of rows 5 and 7; `equals_find` true 24 of 24 | 16 within 10 and 32 |
| 12 | `roads-tip-2.json` | the whole file again on a data root made anew | every rank of rows 2 to 7 and 11 equal; the fused route's ranks differ by one place for questions 2 (7, 8), 12 (2, 1) and 22 (1, 2) | the counts of rows 8 to 10 at 5, 8, 10 and 32 equal; 14 at 1 both times |
| 13 | both runs | the tools on the provider's wire with the four off | `"tools_published":{"opencode":["eidnara_memory","eidnara_note","eidnara_search"],"pi":["eidnara_memory","eidnara_note","eidnara_search"]}` | 3 and 3 |
| 14 | both runs | 60 `eidnara_memory` creates, 30 in OpenCode and 30 in Pi, four off; the Reads of every result of each Find at limit 8 | 60 distinct object ids; every Read `content` | 60 of 60; 151 of 151 Reads |
| 15 | `bun outside/h390/rig/shared-terms.ts` (`shared-terms.txt`) | the rule of `query_terms` and the 32 stop words written out again over the two lists | "questions that share a kept term with their memory: 16 of 24", "questions that share any term with their memory: 21 of 24"; its `matching_memories` equals row 5's results for all 24 | 16 of 24; 24 of 24 counts equal |
| 16 | `roads-tip-1.json`, standard | what a caller is handed, summed over the 24 questions | plugin answers at limit 10: 69,612 bytes; Finds at limit 8: 17,253 bytes, their 151 Reads: 46,477 bytes; `memory_find` answers at limit 32: 64,151 bytes | 24 calls against 175 |
| 17 | `roads-tip-1.json` and `roads-tip-2.json`, standard | the time of the 24 Finds at limit 32, and of the 151 Reads | 142.4 and 139.1 ms; 249.9 and 244.1 ms | about 5.9 ms a Find, 1.7 ms a Read; the two runs 2.4 percent apart |

The question by question table (`question-table.txt`; columns: question, OpenCode standard limit 10, Pi standard limit 10, OpenCode standard limit 32, Find standard, tool standard, OpenCode ranked limit 10 in three runs, OpenCode ranked limit 32 in three runs, then on the prototype's build in the ranked state the Find under the tip's order, `matching`, `append`, `any` and `behind`, and the lanes of the wanted row in the plugin's answer; `-` is absent; the third run of the three is the prototype's third commit):

```
1 | 1 | 1 | 1 | 1 | 1 | 1/1/1 | 1/1/1 | 1 | 1 | 1 | 1 | 1 | lexical,dense
2 | - | - | - | - | - | 7/8/8 | 7/8/8 | - | - | 12 | 8 | 12 | lexical,dense
3 | 1 | 1 | 1 | 1 | 1 | 1/1/1 | 1/1/1 | 1 | 1 | 1 | 1 | 1 | lexical,dense
4 | 2 | 2 | 2 | 1 | 1 | 1/1/1 | 1/1/1 | 1 | 1 | 1 | 1 | 1 | lexical,dense
5 | - | - | 31 | - | - | 8/8/8 | 8/8/8 | - | - | 9 | 8 | 9 | lexical,dense
6 | - | - | 16 | - | - | 7/7/7 | 7/7/7 | - | - | 13 | 7 | 13 | lexical,dense
7 | - | - | - | - | - | 5/5/4 | 5/5/4 | - | - | 6 | 4 | 6 | dense
8 | 1 | 1 | 1 | 1 | 1 | 1/1/1 | 1/1/1 | 1 | 1 | 1 | 1 | 1 | lexical,dense
9 | 8 | 8 | 8 | 8 | 8 | 1/1/1 | 1/1/1 | 8 | 1 | 1 | 1 | 8 | dense
10 | 2 | 2 | 2 | 3 | 3 | 1/1/1 | 1/1/1 | 3 | 1 | 1 | 1 | 3 | lexical,dense
11 | - | - | - | - | - | 7/7/7 | 7/7/7 | - | - | 10 | 7 | 10 | dense
12 | 2 | 2 | 2 | 3 | 3 | 2/1/1 | 2/1/1 | 3 | 1 | 1 | 1 | 3 | lexical,dense
13 | 1 | 1 | 1 | 1 | 1 | 1/1/1 | 1/1/1 | 1 | 1 | 1 | 1 | 1 | lexical,dense
14 | 4 | 4 | 4 | 4 | 4 | 2/2/2 | 2/2/2 | 4 | 2 | 2 | 2 | 4 | lexical,dense
15 | 1 | 1 | 1 | 1 | 1 | 1/1/1 | 1/1/1 | 1 | 1 | 1 | 1 | 1 | lexical,dense
16 | - | - | - | - | - | -/-/- | -/-/- | - | - | - | - | - | -
17 | 3 | 3 | 3 | 3 | 3 | 2/2/2 | 2/2/2 | 3 | 2 | 2 | 2 | 3 | dense
18 | - | - | 27 | - | - | -/-/- | 14/14/14 | - | - | 19 | 14 | 19 | -
19 | - | - | 15 | - | - | 1/1/1 | 1/1/1 | - | - | 6 | 1 | 6 | lexical,dense
20 | 2 | 2 | 2 | 2 | 2 | 1/1/1 | 1/1/1 | 2 | 1 | 1 | 1 | 2 | lexical,dense
21 | 2 | 2 | 2 | 2 | 2 | 1/1/1 | 1/1/1 | 2 | 1 | 1 | 1 | 2 | lexical,dense
22 | 1 | 1 | 1 | 1 | 1 | 1/2/1 | 1/2/1 | 1 | 1 | 1 | 1 | 1 | lexical,dense
23 | 1 | 1 | 1 | 1 | 1 | 1/1/1 | 1/1/1 | 1 | 1 | 1 | 1 | 1 | lexical,dense
24 | 1 | 1 | 1 | 1 | 1 | 1/1/1 | 1/1/1 | 1 | 1 | 1 | 1 | 1 | lexical,dense
```

Question 16 ("what endpoint does the liveness probe call") is given its memory by no road in either state, also not by the fused route at limit 32.
