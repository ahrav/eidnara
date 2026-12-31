OUTSIDE explore: on a generated day whose sessions fold, one switch off credits 18 of the 56 answers that Eidnara adds to no column, and the lattice finds two things that no arm with one switch off shows

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h449 (explore, fields; the source's statement O6.5), host x86_64 (`uname -m`), 96 cores, 16:03 to 16:41 UTC on 31 December. Build and kit as in `OUTSIDE-explore-shares-of-a-lattice.md` (the default branch at `0c8b9e4804` with the outside seat h419's branch merged in; `b2adeb4f54` on `eid-outside/eid-1/outside-h449-fields`; OpenCode 1.19.6; the scripted model that searches, `--policy earn`).

**What I ran.** The 64 arms of the six switches (T tool access, W memory writes, C automatic capture, H history editing, B the block, N the search hint) on the longer day of the repository's generator: seed 7 at tier `s`, three work sessions of some 110 turns and 42 tasks at two ages, 84 answers, whose sessions fold. An arm with history editing off is given OpenCode's own compaction by h419's two hooks. No turn of the day writes a memory.

```
H419_TIMEOUT=3300 H419_LIVE_THROUGH_COMPACTION=1 H419_HARNESS_COMPACTS=1 outside/h449-fields/lattice.sh "$S" ou7 123456 48 --world 7 --tier s
bun outside/h449-fields/shapley.ts "$S/r" ou7 1234
bun outside/h449-fields/stale.ts "$S/r" ou7
```

64 of 64 arms left a record, in 31 minutes 2 seconds of wall time (16:03:09 to 16:34:11) and 50,039 seconds of arm time, 401 to 1,146 seconds an arm.

**What I saw, the four columns (16 arms, B and N on), word for word from the reader.**

| arm (bits TWCHBN) | on | right, fresh | right, aged | tokens in over the tasks | tokens in over the history turns |
|---|---|---|---|---|---|
| 000011 | none | 8 | 8 | 2813700 | 69981130 |
| 100011 | T | 8 | 8 | 6326484 | 70289046 |
| 010011 | W | 8 | 8 | 3276338 | 70750169 |
| 110011 | TW | 8 | 8 | 6757794 | 71016558 |
| 001011 | C | 25 | 25 | 3129430 | 70178925 |
| 101011 | TC | 35 | 33 | 5646091 | 70727371 |
| 011011 | WC | 25 | 25 | 3525410 | 71054378 |
| 111011 | TWC | 35 | 33 | 5896960 | 71501890 |
| 000111 | H | 14 | 16 | 2722725 | 56702075 |
| 100111 | TH | 19 | 19 | 4762490 | 57078810 |
| 010111 | WH | 16 | 14 | 2856438 | 57366565 |
| 110111 | TWH | 19 | 19 | 4925389 | 57668044 |
| 001111 | CH | 36 | 36 | 2819930 | 56936866 |
| 101111 | TCH | 36 | 36 | 3954000 | 57333503 |
| 011111 | WCH | 36 | 36 | 3115648 | 57843674 |
| 111111 | TWCH | 36 | 36 | 4039639 | 57989135 |

| measure | all four off | all on | difference | sum of the figures with one off | sum of the figures with one on | sum of the shares |
|---|---|---|---|---|---|---|
| right answers | 16 | 72 | 56 | 38 | 48 | 56.00 |
| tokens in over the day | 72794830 | 62028774 | -10766056 | -14124012 | -7804128 | -10766056.00 |

| switch | right answers: one off | one on | share | tokens in over the day: one off | one on | share |
|---|---|---|---|---|---|---|
| T, tool access | 0 | 0 | 4.33 | 1069452 | 3820700 | 2551675.58 |
| W, memory writes | 0 | 0 | 0 | 741271 | 1231677 | 1010612.42 |
| C, automatic capture | 34 | 34 | 38.33 | -564659 | 513525 | 24735.58 |
| H, history editing | 4 | 14 | 13.33 | -15370076 | -13370030 | -14353079.58 |

The dividends in right answers: C 34, TC 18, H 14, TH 8, CH 8, TCH -26. Of the 56 answers that Eidnara adds, 34 are right on {C} alone, 4 on {H} alone, 10 on {TC} or {H}, 6 on any two of T, C and H, and 2 on {TC}, {TH}, {WH} or {CH}. "The arm with one switch off credits 38 of these 56 to one switch, 0 to two or more at once, and 18 to none." "3 arms beat the arm with every switch on: 001111 (72 right, -3.7% tokens); 101111 (72 right, -1.2% tokens); 011111 (72 right, -1.7% tokens)." Against h419's runs of this day at `4a6ff1b9eb`: its control had the same 72 of 84 right and the same 57,989,135 tokens over the history turns, and 4,025,405 over the tasks where this arm reads 4,039,639; its arms with capture off and with history editing off turned 34 and 4 answers, as here. The default branch moved between the two, and I did not look for which change the 14,234 tokens are.

**The counts that show it.** (1) One switch off accounts for 38 of 56 answers: 18 answers, a third of what Eidnara adds on this day, have two roads and are credited to no column. History editing's figure with one off is 4, its figure with one on is 14 and its share is 13.33; tool access reads 0 with one off and with one on and has a share of 4.33. (2) The four columns together take 10,766,056 tokens off the day (14.8 percent of the arm with all off); history editing's share is 14,353,080 fewer, 23.1 percent of the arm with all on. (3) **A switch that turns right answers stale.** `stale.ts` prints for this lattice: "8 of 64 | 32 | CB: 4; TCB: 4; WCB: 4; TWCB: 4; CBN: 4; TCBN: 4; WCBN: 4; TWCBN: 4 | aged task-001 in 8 arms; aged task-011 in 8 arms; aged task-021 in 8 arms; fresh task-021 in 8 arms". In every arm with capture and the block on and history editing off, four answers name a value that the session itself replaced: for aged task-001 the label holds `"required":"velvet-condor-97"` and `"replaced":{"aged":["velvet-zebu-36"]}`, the arm `001011` answers "velvet-zebu-36", and the one part of its request that holds that value is the block (`mem_23a4dfde03b807ce153ad074c06ee1d5: User stated: Decision for the record: the rate-limiter feature flag is velvet-zebu-36.`). With tool access and capture on and the block off (`101000`, `111000`, `101001`, `111001`) the same four answers are right, by a search. So beside a model that searches, the block turns four right answers into stale ones wherever history editing is off; the arm with every switch on has none, and of the arms with one switch off only the one without history editing shows the four as answers that turned, without saying that the block gave them. The cause has three parts, and the first is the kit's: the scripted extraction of h419's generated day stores a correction as a statement of its own and names no statement that it replaces (`captures` of `outside/h419-system/world-day.ts` carries no `replaces`, which `ScriptedCapture` of `packages/e2e-tests/src/bedrock-peer/answers.ts` has), so the replaced statement stays a rule of the project and a line of the block; a session's block leaves out what was captured from its own messages until a summary takes their message (D132), so the correction, made in this session, stands in no line of it; and without history editing the message itself leaves the request by OpenCode's own compaction. The other seven lattices of this seat have no stale answer in any arm. (4) **An offer that moves what a fold keeps.** The arms `000100` (history editing alone) and `010100` (the same with `eidnara_memory` offered, which no turn calls) differ in four answers: aged task-004 and task-005 are right in the first and "UNKNOWN" in the second, fresh task-004 and task-005 the other way round. In the first the summaries in the task's request are 34,931 characters and hold the value 46802; in the second the product's tools are 8,314 characters in the place of 4,378, the summaries are 32,963 and do not hold it. The same four differ between `000111` and `010111`. Six answers of this lattice are right on a set of switches and wrong on a larger one ("right on every larger set: no"), which no row of the other seven lattices is.

**For the statement O6.5.** On the one day of this seat whose sessions fold as a working day's do, the figure that the seats before me had for history editing (4 answers that turn with it off) is less than a third of its share, and tool access has no figure at all with one switch off. Two interactions stand against reading the matrix's columns apart: where a correction was captured without the statement that it replaces being named, automatic capture with the block and without history editing serves the replaced value past the window, and what history editing keeps depends on the bytes that another column's tool adds to every request. No sentence of the documents is contradicted by these runs.

**What I would change.** (1) The shares and the dividends in the report, as in the first finding. (2) The score `stale_answers` for every arm of the lattice, with the count of arms in which it is above the arm with all on: a default that keeps another default's harm away earns something that right answers alone do not show. (3) For the days of a comparison: the scripted extraction names what a correction replaces, as the product's extractor is asked to, and one task of each day is a correction that it does not name, so that the arm shows what the block then serves; D132 records why the session that made the correction has it in its block only behind a summary.

**What a pass here leaves unestablished.** The stale answers rest on two scripted peers: the answer to OpenCode's own summary is one constant, so an arm without history editing loses the session's correction where a live summary might keep it, and the scripted model answers a replaced value that its request shows without searching. That the replaced statement still stood in the store is the kit's scripted extraction, which names no replaced statement on a generated day: with an extraction that names it, the block's line would go with the correction (D132: "One that was withdrawn, or corrected, changes the block in that very pass"), and the four answers would be found by a search or be "UNKNOWN". What the runs establish for the product is narrower: a correction that is captured without its target leaves the replaced value as the block's one word on the subject in the session that made the correction, once that session's message has left the request and no summary of Eidnara's has taken it. The four answers that move with the offer of a tool are of this day's cut points and say that the fold's content is sensitive to request size, not by how much on another day. One seed of the tier `s`; the queries of the generated day are h419's reading of each prompt; tokens are the driver's estimate from the requests' bytes with no price for a cached prefix; the fixture daemon; no run of record.

**The spread of this host on this day, the same build against itself** (lived at 16:40 to 16:58 UTC, `bun outside/h449-fields/spread.ts "$S/r" ou7 ouf 000100 010100 001011 110111 111011 111111`). Six arms were lived a second time under another name of equal length. Every one of the 84 answers is equal in all six, and so are the tokens over the tasks, the harness's calls and the searches. The tokens over the history turns are equal in four and differ in two: `010100` reads 57,365,258 against 57,366,565 (1,307 apart, 0.002 percent) and `110111` reads 57,668,044 against 57,668,174 (130 apart). So on a day of this length the token sums of this finding hold to about 0.002 percent and the answers to the answer; the four answers that move with the offer of `eidnara_memory` are the same in both runs of `000100` and of `010100`.
