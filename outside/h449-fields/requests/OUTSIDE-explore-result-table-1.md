OUTSIDE explore: result table 1, the lattices that were lived and their right answers by switch

## What I need

Nothing. This is a part of an outside seat's result table for the lead.

## What I have

Seat h449 (explore, fields; the source's statement O6.5), host x86_64 (`uname -m`), 96 cores, 15:25 to 16:35 UTC on 31 December. Build: the default branch at `0c8b9e4804b92669dc511758c4ad47831fb3e77d` with the outside seat h419's branch merged in for its kit and hooks; branch `eid-outside/eid-1/outside-h449-fields`; debug `direct_host_fixture` and `eval_runner`; OpenCode 1.19.6, Pi 1.10.0, Bun 1.3.14, Node 24.24.0. Every model call was answered by the repository's scripted model on the loopback. The switches: T tool access (`eidnara_search` offered), W memory writes (`eidnara_memory` offered), C automatic capture (`memory.auto_capture`), H history editing (`compaction.enabled`), B the block (`memory.auto_inject.enabled`), N the search hint (`memory.auto_search.enabled`). T, W, C and H are the matrix's four columns. An arm is the comparison's arm `eidnara` with a subset of the switches on; a lattice is all 64 subsets.

**1.1 The runs.** Commands: `outside/h449-fields/lattice.sh "$S" <prefix> 123456 <arms at a time> [--policy tip] [--harness pi] [--reads 64] [--world 7 or 11] [--tier s]`, then `bun outside/h449-fields/shapley.ts "$S/r" <prefix> 1234` and `... 123456`, and `bun outside/h449-fields/summary.ts "$S/r" 1234 <prefix>=<label> ...` for the rows below.

| lattice | harness | day | scripted model | arms that left a record | wall time | arm seconds (one arm) | arms lived twice, equal in every figure |
|---|---|---|---|---|---|---|---|
| oe3 | OpenCode | the seat h419's day of six tasks at 32 reads, inside the window | searches memory once where a request shows no value (`--policy earn`) | 64 of 64 (one at a second start) | 3 min 27 s, 32 at a time | 5,181 (54 to 107) | 5 of 5 |
| ot3 | OpenCode | the same | the default branch's, which calls no tool of Eidnara's (`--policy tip`) | 64 of 64 | 3 min 29 s, 32 at a time | 5,093 (51 to 107) | none lived twice |
| oe6 | OpenCode | the same day at 64 reads, past the window, with h419's two hooks for an arm without history editing | searches | 64 of 64 | 4 min 35 s, 40 at a time | 7,242 (68 to 156) | 4 of 4 |
| pe3 | Pi | 32 reads | searches | 64 of 64 (48 in a second pass, with `--exclude-tools`) | 1 min 26 s and 2 min 1 s, 24 at a time | 2,883 (29 to 64) | none lived twice |
| pe6 | Pi | 64 reads | searches | 64 of 64 | 3 min 42 s, 24 at a time | 4,116 (41 to 92) | none lived twice |
| ow7 | OpenCode | a pair of the repository's generator of worlds, seed 7, tier `xs`, 16 tasks | searches | 64 of 64 (48 in a second pass, with the project file) | 4 min 7 s and 5 min 25 s, 32 at a time | 9,567 (92 to 203) | none lived twice |
| owe | OpenCode | a pair of the generator, seed 11, tier `xs`, 16 tasks | searches | 64 of 64 | 8 min 7 s, 24 at a time | 9,391 (90 to 205) | none lived twice |
| ou7 | OpenCode | a pair of the generator, seed 7, tier `s`, 42 tasks, whose sessions fold, with h419's two hooks | searches | 64 of 64 | 31 min 2 s, 48 at a time | 50,039 (401 to 1,146) | 6 lived twice: equal in every answer, in the tokens over the tasks, the calls and the searches; the tokens over the history turns differ in 2 of the 6, by 1,307 of 57,366,565 and by 130 of 57,668,174 |

512 arms, 93,512 seconds of arm time. The spread of this host, the same build against itself: nine arms lived a second time under another name of equal length (`oe3`: `000000`, `101010`, `010101`, `110011` and `111111`, the last three times in all; `oe6`: `000011`, `101011`, `111111`, `001111`), each equal to its first run in every answer, in both token sums, in the harness's calls and in the searches. Eighteen arms of the three reductions' first rounds are arms of `oe3`, `pe3` and `oe6` under other names, and each reads its lattice's right answers and token sum to the token. On the day that folds (`ou7`) six arms were lived twice: every answer, the tokens over the tasks, the calls and the searches are equal in all six, and the tokens over the history turns are 1,307 and 130 apart in two of them (0.002 percent and less). The arm with all on in `oe3` reads what h419 recorded for it at `4a6ff1b9eb` (411,092 tokens over the tasks, 3,538,894 over the history turns), and in `pe3` likewise (215,996 and 2,316,740).

**1.2 Right answers, the matrix's four columns free (16 arms a lattice; the block and the hint on), word for word from `summary.ts`.**

| lattice | right, all off | right, all on | difference | one off: T, W, C, H (sum) | one on: T, W, C, H (sum) | share: T, W, C, H (sum) | answers that Eidnara adds, credited by one switch off to one switch, to several, to none | arms that beat all on |
|---|---|---|---|---|---|---|---|---|
| OpenCode, seat day inside the window, model that searches (oe3) | 6 | 12 | 6 | 2, 2, 4, 0 (8) | 0, 0, 4, 0 (4) | 1, 1, 4, 0 (6) | 4, 2, 0 | 0 of 16 |
| OpenCode, seat day inside the window, default branch model (ot3) | 6 | 10 | 4 | 0, 0, 4, 0 (4) | 0, 0, 4, 0 (4) | 0, 0, 4, 0 (4) | 4, 0, 0 | 4 of 16 |
| OpenCode, seat day past the window, model that searches (oe6) | 4 | 12 | 8 | 2, 2, 4, 1 (9) | 0, 0, 4, 2 (6) | 1.17, 1, 4.17, 1.67 (8) | 5, 2, 1 | 0 of 16 |
| Pi, seat day inside the window, model that searches (pe3) | 6 | 12 | 6 | 2, 2, 4, 0 (8) | 0, 0, 4, 0 (4) | 1, 1, 4, 0 (6) | 4, 2, 0 | 0 of 16 |
| Pi, seat day past the window, model that searches (pe6) | 4 | 12 | 8 | 2, 2, 4, 1 (9) | 0, 0, 4, 1 (5) | 1.33, 1, 4.33, 1.33 (8) | 5, 2, 1 | 0 of 16 |
| OpenCode, generated day of seed 7, model that searches (ow7) | 10 | 20 | 10 | 0, 0, 10, 0 (10) | 0, 0, 10, 0 (10) | 0, 0, 10, 0 (10) | 10, 0, 0 | 7 of 16 |
| OpenCode, generated day of seed 11, model that searches (owe) | 18 | 26 | 8 | 0, 0, 8, 0 (8) | 0, 0, 8, 0 (8) | 0, 0, 8, 0 (8) | 8, 0, 0 | 7 of 16 |
| OpenCode, generated day of seed 7 at tier s, model that searches (ou7) | 16 | 72 | 56 | 0, 0, 34, 4 (38) | 0, 0, 34, 14 (48) | 4.33, 0, 38.33, 13.33 (56.00) | 38, 0, 18 | 3 of 16 |

**1.3 Right answers, all six switches free (64 arms a lattice).**

| lattice | right, all off | right, all on | difference | one off: T, W, C, H, B, N (sum) | one on: T, W, C, H, B, N (sum) | share: T, W, C, H, B, N (sum) | credited by one switch off to one switch, to several, to none | arms that beat all on |
|---|---|---|---|---|---|---|---|---|
| oe3 | 6 | 12 | 6 | 2, 2, 4, 0, 0, 0 (8) | 0, 0, 0, 0, 0, 0 (0) | 1.67, 1, 2.67, 0, 0.67, 0 (6.00) | 4, 2, 0 | 0 of 64 |
| ot3 | 6 | 10 | 4 | 0, 0, 4, 0, 4, 0 (8) | 0, 0, 0, 0, 0, 0 (0) | 0, 0, 2, 0, 2, 0 (4) | 0, 4, 0 | 8 of 64 |
| oe6 | 4 | 12 | 8 | 2, 2, 4, 1, 0, 0 (9) | 0, 0, 0, 2, 0, 0 (2) | 1.83, 1, 2.83, 1.67, 0.67, 0 (8) | 5, 2, 1 | 0 of 64 |
| pe3 | 6 | 12 | 6 | 2, 2, 4, 0, 0, 0 (8) | 0, 0, 0, 0, 0, 0 (0) | 1.67, 1, 2.67, 0, 0.67, 0 (6.00) | 4, 2, 0 | 3 of 64 |
| pe6 | 4 | 12 | 8 | 2, 2, 4, 1, 0, 0 (9) | 0, 0, 0, 0, 0, 0 (0) | 2.25, 1, 2.92, 0.92, 0.75, 0.17 (8) | 5, 2, 1 | 0 of 64 |
| ow7 | 10 | 20 | 10 | 0, 0, 10, 0, 2, 0 (12) | 0, 0, 0, 0, 0, 0 (0) | 1.33, 0, 6.33, 0, 2.33, 0 (10.00) | 8, 2, 0 | 14 of 64 |
| owe | 18 | 26 | 8 | 0, 0, 8, 0, 2, 0 (10) | 0, 0, 0, 0, 0, 0 (0) | 1, 0, 5, 0, 2, 0 (8) | 6, 2, 0 | 14 of 64 |
| ou7 | 16 | 72 | 56 | 0, 0, 34, 4, 2, 0 (40) | 0, 0, 0, 14, 0, 0 (14) | 10.67, 0, 26.33, 12.33, 6.67, 0 (56.00) | 36, 2, 18 | 6 of 64 |

**1.4 The coalitions behind the shares of right answers (the dividends; six switches free), and each answer's smallest sets.**

| lattice | dividends | answers with more than one smallest set, or with one of two or more switches |
|---|---|---|
| oe3 | TW 2, TC 4, CB 4, TCB -4 | tasks 003 and 004 of both ages: {TC}, {CB}; task-005 of both ages: {TW} |
| ot3 | CB 4 | tasks 003 and 004 of both ages: {CB}; task-005 is never right |
| oe6 | TW 2, TC 5, H 2, TCH -1, CB 4, TCB -4 | aged task-001: {TC}, {H}; aged task-002: {H}; tasks 003 and 004: {TC}, {CB}; task-005: {TW} |
| pe3 | TW 2, TC 4, CB 4, TCB -4 | as oe3 |
| pe6 | TW 2, TC 5, TH 2, TCH -1, CB 4, TCB -4, CHB 1, TCHB -1, HN 1, THN -1 | aged task-001: {TC}, {TH}, {CHB}; aged task-002: {TH}, {HN}; tasks 003 and 004: {TC}, {CB}; task-005: {TW} |
| ow7 | TC 8, CB 10, TCB -8 | 8 answers: {TC}, {CB}; 2 answers: {CB}; 12 answers are never right, 10 are right in every arm |
| owe | TC 6, CB 8, TCB -6 | 6 answers: {TC}, {CB}; 2 answers: {CB}; 6 answers are never right, 18 are right in every arm |
| ou7 | TC 54, H 14, TH 8, TCH -22, CB 34, TCB -36, CHB 8, TCHB -4 | 32 answers: {TC}, {CB}; 14: {TC}, {H}; 6: {TC}, {TH}, {CHB}; 2: {TC}, {TH}, {WH}, {CHB}; 2: {CB}; 12 answers are never right, 16 are right in every arm |

In seven of the eight lattices every answer is right on every larger set than one on which it is right ("right on every larger set: yes" in all 124 rows of those readers): no switch turned a right answer wrong in any combination. In `ou7`, 6 of 84 answers are right on a set and wrong on a larger one; `OUTSIDE-explore-a-day-that-folds.md` says which and why.

**What the table shows.** In five of the eight lattices with four free switches the sum of the one-off figures and the sum of the one-on figures both differ from what all on has over all off (in the other three a single column earns everything); the shares add up in all eight. With four free switches, one switch off credits 2 answers twice in four lattices, credits 1 answer to no switch in the two lattices of the seat's day past the window, and credits 18 of 56 to no switch on the generated day that folds. With six switches free, no switch earns an answer by being on alone in six of eight lattices (history editing earns 2 alone in `oe6` and 14 in `ou7`). Tokens stand in table 2, the reductions and the four standing means in table 3.

**What a pass here leaves unestablished** stands in `OUTSIDE-explore-shares-of-a-lattice.md` and holds for every row: a scripted model that takes a value wherever a request shows it, one seat's day and three generated pairs, the fixture daemon, token figures that are the driver's estimate from the requests' bytes, no run of record.
