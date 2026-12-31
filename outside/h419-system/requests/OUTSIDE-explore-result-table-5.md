OUTSIDE explore: result table, part 5: a second seed of the longer generated day, and the sums over all 78 runs with a switch off

## What I need

Nothing. This is the last part of an outside seat's result table for the lead. Its sums take the place of part 4's, which they hold and add twelve runs to.

## What I have

Seat h419 (explore, system), for the source's statement O6.5; host, build and days as part 1 says (`OUTSIDE-explore-result-table-1`); the branch's head for these runs is `67a35d41e2`; 10:07 to 10:24 UTC on 31 December.

**1. The longer generated day again, with another seed (G11s: `buildPair(11, "s", 16, ...)`, 42 tasks an age).** 15 runs, all with records (`batch-9.sh`; 387 to about 1,050 s each beside the others), the runs with the fold off in OpenCode made with both of the seat's later hooks. Every control answered 68 of 84 right. `bun outside/h419-system/ledger.ts` and `attribute.ts`, plans `u11oe`, `u11ot`, `u11pe`:

| switch off | harness, model | held alone, with others (the count) | turned (the arm) | cells that agree | tokens over the tasks | over the history turns |
|---|---|---|---|---|---|---|
| automatic capture | OpenCode, searching | 40, 14 | 28 | 72 of 84 | 5,541,621 (+24.6%) | -0.2% |
| | OpenCode, tip | 44, 8 | 45 | 83 of 84 | 3,139,786 (-1.0%) | -0.8% |
| | Pi, searching | 40, 12 | 28 | 72 of 84 | 3,550,744 (+17.9%) | -1.1% |
| history editing | OpenCode, searching | 0, 8 | 1 | 83 of 84 | 7,230,368 (+62.6%) | 71,753,655 (+24.8%) |
| | OpenCode, tip | 0, 6 | 24 | 60 of 84 | 4,196,708 (+32.3%) | 71,753,655 (+24.8%) |
| | Pi, searching | 0, 6 | 1 | 83 of 84 | 4,550,798 (+51.2%) | 53,454,452 (+20.4%) |
| the block | OpenCode, searching | 34, 20 | 2 | 52 of 84 | 5,711,433 (+28.4%) | +0.2% |
| | OpenCode, tip | 44, 8 | 44 | 84 of 84 | 3,238,734 (+2.1%) | -1.0% |
| | Pi, searching | 34, 18 | 2 | 52 of 84 | 3,860,837 (+28.2%) | -0.6% |
| the search hint | all three | 0, 2 | 0 | 84 of 84 each | +1.5%; -0.3%; -0.3% | +0.1%; +0.1%; -0.0% |

The second seed says what the first said (part 4): under the scripted model of the default branch the fold is what 24 of 68 right answers rest on (22 of 72 on G7s), and the count names it for none of them alone; under the model that searches, 1 answer (4 on G7s). One cell is new: with automatic capture off under the default branch's model, one answer more turned than the count held alone (`fresh task-020: block (capture) + summary (fold) in the control, none in the arm`): the control's request held the statement in a summary too, and the arm's did not.

**2. The sums over all 78 runs with a switch off** (18 plans: the seat's day at 32 and 64 reads in both harnesses under both models, the generated days G7 and G11 of tier `xs`, and G7s and G11s of tier `s`; `bun outside/h419-system/tally.ts <scratch>/r <the eighteen plans>`):

| switch off | runs | cells that agree | another carrier takes the place | the harness's history takes the place | turned though the count named another carrier or none | runs in which more turned than the count held alone | runs in which something turned where the count held nothing |
|---|---|---|---|---|---|---|---|
| automatic capture | 15 | 671 of 712 | 40 | 0 | 1 | 1 | 0 |
| memory writes | 5 | 60 of 60 | 0 | 0 | 0 | 0 | 0 |
| tool access | 2 | 24 of 24 | 0 | 0 | 0 | 0 | 0 |
| history editing | 21 | 720 of 784 | 0 | 3 | 61 | 10 | 3 |
| the block | 15 | 548 of 712 | 164 | 0 | 0 | 0 | 0 |
| the search hint | 20 | 770 of 772 | 2 | 0 | 0 | 0 | 0 |
| all | 78 | 2,793 of 3,064 | 206 | 3 | 62 | 11 | 3 |
| all, under the searching model | 57 | 1,936 of 2,156 | 206 | 2 | 12 | 6 | 2 |
| all, under the default branch's model | 21 | 857 of 908 | 0 | 1 | 50 | 5 | 1 |

With a search hint read as the fold's own (`--hint-of-fold`, README.md:1931): 2,795 of 3,064, and no run in which something turned where the count held nothing.

**What the sums say, in the place of part 4's four sentences.**

(a) For the five switches other than history editing, in 56 of 57 runs no more answers turned than the count held alone, and in 57 of 57 nothing turned where the count held nothing: the count of the one arm is an upper bound of what a capability was needed for, with one cell of 2,280 against it.
(b) Under a model that calls no search the bound is exact for them but for that cell: 671 of the 672 cells of their 15 runs agree.
(c) Under a model that searches, 206 cells stayed right through a second road: a search's answer that held the captured statement (164 with the block off) or a fold's summary (40 with capture off, 2 with the hint off). There the count says what was used and the arm what was needed.
(d) For history editing neither bound holds (10 and 3 of 21 runs), and the two part on 64 of 784 cells: below the window the fold stands where the harness's history would (3 cells), and on a day that outgrows the window it feeds the block's line and the hint, which the count then names in its place (61 cells). That column needs its arm with the fold off, which in OpenCode exists only with the seat's two later hooks (`OUTSIDE-explore-past-the-window-prototype`).

**The runs of the bet, all told.** 240 runs of the comparison on this host, each of both ages of one day: 126 in the first scratch directory and 114 in the second; 225 left records, and 15 ended at an arm as the parts say (the harness alone and the fold off past the window without the hooks, twice over, the seat's dump of one of them, and two first tries of the longer day). Of the 93 runs that stand in both passes, 92 are equal in every answer, count of calls and sum of tokens.

**Limits.** As in parts 1 to 4. The two longer days are two seeds in three arms each, every row run once. A cell that agrees because nothing turns in either reading shows that the count names nothing where nothing is, and no more: most cells of the hint are of that kind.

**A recorded decision that the 61 cells rest on.** `docs/DECISIONS.md`, D132 ("A rule comes back to its own session with the summary that takes its message"): "a session's block leaves out what was captured from its own messages. Where Eidnara composes m0 behind a summary, it asks the Kernel once which lasting statements of this session come from a message that does not stand in the window behind the message that the summary ends on. Those have a line in the block." So by that decision the fold is what gives a session its own captured rule back, in the block: the count reads `block (capture)` for such an answer, and the arm with the fold off loses it. The count is right about the carrier and D132 says what fed it; a record that named the render behind a block's line (the first line of `OUTSIDE-explore-ideas-left`) would let the count say both.
