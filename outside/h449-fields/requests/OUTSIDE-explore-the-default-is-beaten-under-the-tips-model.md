OUTSIDE explore: under the default branch's scripted model, 8 of the 64 arms beat the arm with every switch on, and one switch off counts the same four answers twice

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h449 (explore, fields; the source's statement O6.5), host x86_64 (`uname -m`), 96 cores, 15:35 to 15:41 UTC on 31 December. Build and kit as in `OUTSIDE-explore-shares-of-a-lattice.md` (the default branch at `0c8b9e4804` with the outside seat h419's branch merged in, `169a90af48`; OpenCode 1.19.6).

**What I ran.** The 64 arms of that finding once more (every combination of T tool access, W memory writes, C automatic capture, H history editing, B the block, N the search hint; h419's day at 32 reads), under the scripted model as the default branch has it (h419's `--policy tip`): it calls the search of a keyed arm and no tool of Eidnara's, which is the model of the tree's own `tests/compare-scripted.test.ts`.

```
outside/h449-fields/lattice.sh "$S" ot3 123456 32 --policy tip
bun outside/h449-fields/shapley.ts "$S/r" ot3 123456
bun outside/h449-fields/shapley.ts "$S/r" ot3 1234
```

64 of 64 arms left a record, 5,093 seconds of arm time, 51 to 107 seconds an arm.

**What I saw, word for word from the reader (64 arms).**

| measure | all six off | all on | difference | sum of the figures with one off | sum of the figures with one on | sum of the shares |
|---|---|---|---|---|---|---|
| right answers | 6 | 10 | 4 | 8 | 0 | 4 |
| tokens in over the day | 3730201 | 3855859 | 125658 | -48358 | 173266 | 125658 |

| switch | right answers: one off | one on | share | tokens in over the day: one off | one on | share |
|---|---|---|---|---|---|---|
| T, tool access (eidnara_search) | 0 | 0 | 0 | 28658 | 94629 | 76833.63 |
| W, memory writes (eidnara_memory) | 0 | 0 | 0 | 142848 | 204994 | 187179.67 |
| C, automatic capture (memory.auto_capture) | 4 | 0 | 2 | -694 | 0 | 9167.88 |
| H, history editing (compaction.enabled) | 0 | 0 | 0 | -210813 | -126357 | -159634.12 |
| B, the block (memory.auto_inject) | 4 | 0 | 2 | -695 | 0 | 9167.47 |
| N, the search hint (memory.auto_search) | 0 | 0 | 0 | -7662 | 0 | 2943.47 |

The one coalition with a dividend in right answers is CB, 4: tasks 003 and 004 of both projects are right in 16 of 64 arms, those with capture and the block on, and "The arm with one switch off credits 0 of these 4 to one switch, 4 to two or more at once, and 0 to none." Task-005 (the value that the agent wrote down) is "never right", in 0 of 64 arms.

"8 arms beat the arm with every switch on: 001010 (10 right, -2.4% tokens); 001110 (10 right, -5.6% tokens); 101110 (10 right, -4.2% tokens); 011110 (10 right, -1.3% tokens); 001011 (10 right, -2.4% tokens); 001111 (10 right, -8.0% tokens); 101111 (10 right, -3.7% tokens); 011111 (10 right, -0.7% tokens)." The one arm that no other arm beats is `001111`: capture, history editing, the block and the hint on, tool access and memory writes off, 10 right answers for 3,546,115 tokens over the day against 3,855,859.

**The counts that show it.** (1) Under this model tool access and memory writes earn 0 right answers in every one of the 64 arms and add 76,834 and 187,180 tokens over the day (shares; 2.0 and 4.9 percent of the arm with all on); the seat h419 said that the standing scripted comparison can charge these two columns and cannot credit them, and the lattice gives the size: every arm that beats the default has one or both of them off, and the best arm has both off, 8.0 percent under the default for the same 10 answers. (2) One switch off says 4 for automatic capture and 4 for the block, 8 for a difference of 4: each of the four answers is counted for both, since the two earn them only together. A report that printed the one-off figures in two columns would state twice what Eidnara added. The shares are 2 and 2. (3) Under the model that searches (`OUTSIDE-explore-shares-of-a-lattice.md`) no arm beats the arm with every switch on. So whether the default is the best arm or a beaten one on this day is decided by the scripted model's rule for calling a tool, and by nothing that the product does.

**For the statement O6.5.** A comparison of record that takes its verdict on a default from a scripted model inherits that model's rule: with the tree's own scripted model the measured answer on tool access and memory writes is "costs and earns nothing", which is a statement about the script. The figure for these two columns needs a live model, or a scripted one whose rule for calling a tool is stated in the report beside the figure. No sentence of the documents is contradicted by these runs.

**What I would change.** In the report of a run, beside each capability's figure: the count of arms of the lattice that beat the arm with every switch on (0 or more), and the rule by which the model of the run calls a tool of the product. Both are a line of the reader `outside/h449-fields/shapley.ts`.

**What a pass here leaves unestablished.** As in the first finding: one seat's day of six tasks, a scripted model, tokens as the driver's estimate from the requests' bytes with no price for a cached prefix, the fixture daemon, no run of record. I repeated no arm of this lattice; the arm with all on reads 316,965 tokens over the tasks here against 411,092 under the model that searches, with the same 3,538,894 over the history turns.
