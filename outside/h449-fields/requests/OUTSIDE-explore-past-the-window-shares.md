OUTSIDE explore: on a day that outgrows the window an answer has two roads, one switch off credits it to no capability, and history editing gets a share of answers and of tokens

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h449 (explore, fields; the source's statement O6.5), host x86_64 (`uname -m`), 96 cores, 15:29 to 15:36 UTC on 31 December. Build and kit as in `OUTSIDE-explore-shares-of-a-lattice.md`: the default branch at `0c8b9e4804` with the outside seat h419's branch merged in (`169a90af48` on `eid-outside/eid-1/outside-h449-fields`), OpenCode 1.19.6, the scripted model that searches (h419's `--policy earn`).

**What I ran.** The same 64 arms (every combination of T tool access, W memory writes, C automatic capture, H history editing, B the block, N the search hint) on h419's day at 64 reads, where the aged project's long session outgrows the window of 96,000 tokens. An arm with history editing off is then given OpenCode's own compaction and lived through it by h419's two hooks, as h419's runs of that length were:

```
H419_LIVE_THROUGH_COMPACTION=1 H419_HARNESS_COMPACTS=1 outside/h449-fields/lattice.sh "$S" oe6 123456 40 --reads 64
bun outside/h449-fields/shapley.ts "$S/r" oe6 1234
bun outside/h449-fields/shapley.ts "$S/r" oe6 123456
```

64 of 64 arms left a record, in 4 minutes 35 seconds of wall time (15:29:58 to 15:34:33) and 7,242 seconds of arm time, 68 to 156 seconds an arm.

**What I saw, the four columns (16 arms, B and N on), word for word from the reader.**

| arm (bits TWCHBN) | on | right, fresh | right, aged | tokens in over the tasks | tokens in over the history turns |
|---|---|---|---|---|---|
| 000011 | none | 3 | 1 | 334528 | 7753877 |
| 100011 | T | 3 | 1 | 664039 | 7898658 |
| 010011 | W | 3 | 1 | 357664 | 8019081 |
| 110011 | TW | 4 | 2 | 707459 | 8165751 |
| 001011 | C | 5 | 3 | 339039 | 7810611 |
| 101011 | TC | 5 | 4 | 588965 | 7860467 |
| 011011 | WC | 5 | 3 | 362174 | 8076074 |
| 111011 | TWC | 6 | 5 | 625804 | 8127799 |
| 000111 | H | 3 | 3 | 297350 | 6628540 |
| 100111 | TH | 3 | 3 | 483830 | 6706257 |
| 010111 | WH | 3 | 3 | 317140 | 6701054 |
| 110111 | TWH | 4 | 4 | 517182 | 6832996 |
| 001111 | CH | 5 | 5 | 319435 | 6541963 |
| 101111 | TCH | 5 | 5 | 400410 | 6645534 |
| 011111 | WCH | 5 | 5 | 314350 | 6784311 |
| 111111 | TWCH | 6 | 6 | 427180 | 6772618 |

| measure | all four off | all on | difference | sum of the figures with one off | sum of the figures with one on | sum of the shares |
|---|---|---|---|---|---|---|
| right answers | 4 | 12 | 8 | 9 | 6 | 8 |
| tokens in over the tasks | 334528 | 427180 | 92652 | -149026 | 319980 | 92652 |
| tokens in over the history turns | 7753877 | 6772618 | -981259 | -1300168 | -658618 | -981259 |
| tokens in over the day | 8088405 | 7199798 | -888607 | -1449194 | -338638 | -888607.00 |

| switch | right answers: one off | one on | share | tokens in over the day: one off | one on | share |
|---|---|---|---|---|---|---|
| T, tool access | 2 | 0 | 1.17 | 101137 | 474292 | 301551.33 |
| W, memory writes | 2 | 0 | 1 | 153854 | 288340 | 226626.83 |
| C, automatic capture | 4 | 4 | 4.17 | -150380 | 61245 | -47245.17 |
| H, history editing | 1 | 2 | 1.67 | -1553805 | -1162515 | -1369540.00 |

| coalition | dividend in right answers |
|---|---|
| TW | 2 |
| C | 4 |
| TC | 1 |
| H | 2 |
| TCH | -1 |

| answer | right with all off | right with all on | arms in which it is right | smallest sets of switches on which it is right | turns with one switch off |
|---|---|---|---|---|---|
| aged task-001 | no | yes | 10 of 16 | {TC}, {H} | none |
| aged task-002 | no | yes | 8 of 16 | {H} | H |
| aged task-003, aged task-004, fresh task-003, fresh task-004 | no | yes | 8 of 16 each | {C} | C |
| aged task-005, fresh task-005 | no | yes | 4 of 16 each | {TW} | T, W |

"Of the 12 answers, 8 are right with all on and wrong with all off. The arm with one switch off credits 5 of these 8 to one switch, 2 to two or more at once, and 1 to none." With B and N free (64 arms) the shares of right answers are T 1.83, W 1, C 2.83, H 1.67, B 0.67, N 0, which add up to 8; the dividends are TW 2, TC 5, H 2, TCH -1, CB 4, TCB -4.

**The counts that show it.** (1) The aged project's task-001 (a statement typed ahead of the long stretch of reading) is right through history editing alone or through automatic capture with a search, so with either one off it stays right: one switch off credits it to no capability, and both figures with one on that could carry it read as if the other did not exist. The share divides it: 2/3 of it stand in history editing's 1.67 and 1/6 each in tool access and automatic capture. (2) History editing is the one switch whose figure with one off (1) is below its figure with one on (2): beside the others it is needed for one answer, alone it earns two. A threshold on the one-off figure would judge it by the smaller. (3) In tokens, the arm with all four off reads 8,088,405 over the day and the arm with all four on 7,199,798: the four columns together take 888,607 tokens off this day (11.0 percent of the arm with all off). History editing's share is 1,369,540 fewer, automatic capture's 47,245 fewer; tool access and memory writes add 301,551 and 226,627. The one-off figures add up to 1,449,194 fewer and the one-on figures to 338,638 fewer; neither is the difference.

**For the statement O6.5.** On the day inside the window (`OUTSIDE-explore-shares-of-a-lattice.md`) history editing had a share of 0 right answers; on this day it has 1.67 of 8 and the largest saving. So the same default earned on one day and not on the other, and a comparison of record needs a day past the window to give that column a figure of answers at all; the seat h419 found that the standing driver ends OpenCode's arms there without its two hooks. No sentence of the documents is contradicted by these runs.

**What a pass here leaves unestablished.** The figures of answers for history editing rest on two scripted peers: the scripted History Summarizer repeats what it is shown, and the scripted answer to OpenCode's own summary is one constant (`CONVERSATION_ANSWER`), so an arm with history editing off loses past the window what any summary would have kept. The share of 1.67 says that the comparison can express the capability and how the figure divides; it says nothing of a live summary. Everything else that the first finding leaves unestablished holds here too: one seat's day, a scripted model that takes a value wherever a request shows it, tokens as the driver's estimate from the requests' bytes with no price for a cached prefix, the fixture daemon, no run of record. The spread of this host: four arms of this lattice were lived a second time under another name of equal length (`000011`, `101011`, `111111`, `001111`), and each is equal to its first run in every answer, both token sums, the harness's calls and the searches (`bun outside/h449-fields/spread.ts "$S/r" oe6 oef ...`).
