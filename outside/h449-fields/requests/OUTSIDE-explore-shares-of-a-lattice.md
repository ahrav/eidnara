OUTSIDE explore: one switch off does not divide what Eidnara adds among the matrix's columns, and the arms of every combination do

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h449 (explore, fields; the source's statement O6.5), host x86_64 (`uname -m`), 96 cores, 15:25 to 15:34 UTC on 31 December. Build: the default branch at `0c8b9e4804b92669dc511758c4ad47831fb3e77d` with the outside seat h419's branch merged in for its kit and hooks (`169a90af48` on `eid-outside/eid-1/outside-h449-fields`); debug `direct_host_fixture` and `eval_runner`, OpenCode 1.19.6, Bun 1.3.14, Node 24.24.0. Every model call was answered by the repository's scripted model on the loopback.

**The idea, from two other fields.** The README says under its matrix: "Whether a capability earns its place by a measured benefit is not measured by the repository's standing comparison yet." The seats before me took that figure from an arm with one switch off (h333, h419) and from the carrier of a right answer in the one standing arm (h419). An experimenter who has several switches on one outcome runs every combination of them (a full factorial) and not one at a time, since one at a time cannot see what two switches do together. Cooperative game theory then divides the outcome among the switches by a rule with one property that the other figures lack: the shares add up to the whole (the Shapley value: a switch's mean gain over every order in which the switches can be turned on). The same arithmetic names what a set of switches earns only together or twice over (the dividend of a coalition).

**What I ran.** The comparison's arm `eidnara` in OpenCode on h419's day of six tasks (fresh and aged project, 12 answers, `--reads 32`), under the scripted model that searches memory once where its request shows no value (h419's `--policy earn`), once for each of the 64 combinations of six switches: T tool access (`eidnara_search` offered or taken away by OpenCode's own `tools` switch), W memory writes (`eidnara_memory`, the same switch), C automatic capture (`memory.auto_capture`), H history editing (`compaction.enabled`), B the block (`memory.auto_inject.enabled`), N the search hint (`memory.auto_search.enabled`). T, W, C and H are the matrix's four columns; B and N are on by default and stand in no column.

```
S=$(mktemp -d /data/tsw/tmp/h449.XXXXXX)
outside/h449-fields/lattice.sh "$S" oe3 123456 32      # 64 arms, 32 at a time
bun outside/h449-fields/shapley.ts "$S/r" oe3 1234     # the four columns, B and N on
bun outside/h449-fields/shapley.ts "$S/r" oe3 123456   # all six
```

The 64 arms took 3 minutes 27 seconds of wall time (15:25:24 to 15:28:51) and 5,181 seconds of arm time, 54 to 107 seconds an arm. One arm (`oe3-101000`) ended at its start with "the harness is not running after turn 0:0" and left its record when run again alone.

**What I saw, the four columns (16 arms, B and N on), word for word from the reader.**

| arm (bits TWCHBN) | on | right, fresh | right, aged | tokens in over the tasks | tokens in over the history turns |
|---|---|---|---|---|---|
| 000011 | none | 3 | 3 | 327650 | 3402551 |
| 100011 | T | 3 | 3 | 499790 | 3485825 |
| 010011 | W | 3 | 3 | 347398 | 3587797 |
| 110011 | TW | 4 | 4 | 533143 | 3672960 |
| 001011 | C | 5 | 5 | 332161 | 3432742 |
| 101011 | TC | 5 | 5 | 423452 | 3516018 |
| 011011 | WC | 5 | 5 | 351909 | 3618248 |
| 111011 | TWC | 6 | 6 | 450223 | 3703408 |
| 000111 | H | 3 | 3 | 311760 | 3308034 |
| 100111 | TH | 3 | 3 | 498240 | 3360071 |
| 010111 | WH | 3 | 3 | 331870 | 3459388 |
| 110111 | TWH | 4 | 4 | 531956 | 3513328 |
| 001111 | CH | 5 | 5 | 300751 | 3245364 |
| 101111 | TCH | 5 | 5 | 415183 | 3384932 |
| 011111 | WCH | 5 | 5 | 336471 | 3490730 |
| 111111 | TWCH | 6 | 6 | 411092 | 3538894 |

| measure | all four off | all on | difference | sum of the figures with one off | sum of the figures with one on | sum of the shares |
|---|---|---|---|---|---|---|
| right answers | 6 | 12 | 6 | 8 | 4 | 6 |
| tokens in over the tasks | 327650 | 411092 | 83442 | -89465 | 180509 | 83442.00 |
| tokens in over the history turns | 3402551 | 3538894 | 136343 | 63178 | 204194 | 136343 |
| tokens in over the day | 3730201 | 3949986 | 219785 | -26287 | 384703 | 219785 |

| switch | right answers: one off | one on | share | tokens in over the day: one off | one on | share |
|---|---|---|---|---|---|---|
| T, tool access | 2 | 0 | 1 | 122785 | 255414 | 209174.08 |
| W, memory writes | 2 | 0 | 1 | 149871 | 204994 | 195335.08 |
| C, automatic capture | 4 | 4 | 4 | -95298 | 34702 | -28447.92 |
| H, history editing | 0 | 0 | 0 | -203645 | -110407 | -156276.25 |

The dividends in right answers: the pair T and W earns 2 that neither earns alone (both answers of task-005, the value that the agent wrote down and that comes back "by a search alone", as the matrix's cell says); C earns 4 alone. "Of the 12 answers, 6 are right with all on and wrong with all off. The arm with one switch off credits 4 of these 6 to one switch, 2 to two or more at once, and 0 to none."

**The counts that show it.** (1) The figures of one switch off add up to 8 right answers where Eidnara adds 6: the two answers of task-005 are counted once for tool access and once for memory writes. (2) In tokens the one-off figures add up to 26,287 fewer tokens over the day where the arm with all four on reads 219,785 more than the arm with all four off: the sum has the wrong sign, because automatic capture and history editing each save more in the company of the others than alone. (3) The shares add up to the difference in every measure, to the token; the reader computes them twice (by the dividends and by all orders) and stops where the two part. (4) With B and N free as well (64 arms), no switch earns an answer alone ("sum of the figures with one on": 0): automatic capture earns its four only with a road back, which is the block or a search. The reader names the smallest sets on which each of those answers is right as "{TC}, {CB}", and the dividends as TW 2, TC 4, CB 4, TCB -4. One switch off gives the block 0 answers and tool access 2; the shares are T 1.67, W 1, C 2.67, H 0, B 0.67, N 0, which add up to 6. So the block, which the count by carrier of h419 saw holding 4 answers alone and the arm with the block off saw losing none, has a figure between the two that says what it is: one of two roads.

**What it says for the statement O6.5.** For: a per-capability figure of benefit and of cost exists that is whole, and a threshold set ahead can be held against it; it took 16 arms for the four columns. Against, on this scripted day in OpenCode: (a) history editing is on by default and its share of right answers is 0; its measured benefit here is 156,276 tokens fewer over the day (4.0 percent of the arm with all on), which is a benefit of cost and none of answers; (b) tool access and memory writes have a figure only jointly on this day (each earns 0 alone and 2 together), where the matrix prints them as two columns that can be had apart; they are the two columns that add tokens (shares of 209,174 and 195,335 over the day, 5.3 and 4.9 percent of the arm with all on) for one answer each; (c) the search hint is on by default, stands in no column, and has a share of 0 right answers and 2,943 tokens more over the day in the 64 arms. No sentence of the documents is contradicted by these runs; the matrix's "a later session is given such a memory by a search alone, never in the block" is borne out (task-005 is right in 16 of 64 arms, those with T and W on).

**The spread of this host, the same build against itself.** Five arms were lived a second time under another name of equal length (`000000`, `101010`, `010101`, `110011`, and `111111` three times in all): each is equal to its first run in every answer, both token sums, the harness's calls and the searches (`bun outside/h449-fields/spread.ts`). The arm with all on reads the figures that h419 recorded for it at `4a6ff1b9eb` (411,092 and 3,538,894).

**Where it stands in the code, and what I would change.** The standing comparison has four means (`none`, `keyed`, `eidnara`, `eidnara_off`, `packages/e2e-tests/harnesses/*.json`), so one difference stands for all four columns; `packages/e2e-tests/scripts/support-matrix.ts` prints "on by default" from the schema and no figure. I would (1) let a run of record live the arm `eidnara` once for each combination of the switches that the matrix names (16 arms a harness; h333's `--configuration` or h419's overlay is the means), (2) have the scorer write for each switch its share of right answers and of tokens beside the one-off figure, with the dividends of the coalitions, and (3) state the default's threshold on the share, since it is the one figure of the three whose sum is what the report's headline already states. The prototype is the reader `outside/h449-fields/shapley.ts` with its tests (`bun test outside/h449-fields`, 5 pass), over records that the comparison's own `compare` and `eval_runner compare-score` wrote.

**What a pass here leaves unestablished.** Every figure is of the scripted model, which takes a value wherever a request shows it and searches by a rule of h419's making: a share says what a capability can earn and cost on such a day, and a live model can pass by what it is shown. The day is one seat's, six tasks at two ages. Tokens are the driver's estimate from the requests' bytes, with no price for a cached prefix. The daemon is the test fixture; no run is a run of record. A share depends on which switches are free: the four-column figures hold with the block and the hint on.
