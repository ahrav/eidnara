OUTSIDE explore: the small window, a sixth part (the whole table with the one rule beside the table without it)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h301, default branch at `a611e993f`. The bet asks for the table with the rule and without it. Parts 2 and 3 are the table without it; `OUTSIDE-explore-one-share` says what the rule is, how it was set from outside by the product's own keys, and what it does to the arm with the four on, twice over and with two summarizers. Here the rule of 20 percent ran over every cell with the product: 6 arms by 6 windows by 2 harnesses, 72 cells, twice (runs `ruleall20`, `ruleall20-b`; the table is the first run's, and the second names the same 19 cells with the same turns answered and the person's mean tokens within 5 percent). For an arm without the block the whole rest of the share goes to the summaries, for an arm without the fold the whole rest to the block; the fixed parts are the arm's own (`outside/h301/rig/rule.ts`, `FIXED_BY_ARM`).

`bun outside/h301/rig/with-rule.ts outside/h301/out/r1.json outside/h301/out/r2.json outside/h301/out/ruleall20.json` prints the cells in which the rule's cell differs from the tip's in the turns answered, in Eidnara's part of request 1, or in the person's mean tokens by more than 3 percent and twice the spread of the tip's two runs. In each column the tip stands first and the rule second; one figure where they agree.

harness, window | arm | turns answered | Eidnara in request 1 | Eidnara's mean tokens | person's mean tokens | change | typed messages whole | rules in the block | person's text first cut at turn
---|---|---|---|---|---|---|---|---|---
Pi, 8000 | T | 1 | 894, 816 | 894, 816 | 625 | +0% | 1 | - | 3
Pi, 8000 | W | 0, 1 | 1966, 1440 | 0, 1440 | 0, 625 | - | 0, 1 | - | 3
Pi, 8000 | C | 0 | 1839, 1608 | 0 | 0 | - | 0 | 0 | 3
Pi, 8000 | H | 1, 3 | 842, 635 | 845, 640 | 625, 858 | +37% | 1, 1.7 | - | 3
Pi, 8000 | all | 0 | 4201, 2001 | 0 | 0 | - | 0 | 0 | 3
Pi, 16000 | W | 100 | 1967, 1444 | 2014, 1499 | 5426, 5507 | +1% | 5.4, 5.6 | - | 9
Pi, 16000 | all | 98, 100 | 4203, 2573 | 5428, 3539 | 2669, 3640 | +36% | 2.2, 3.2 | 29, 10 | 6
Pi, 32000 | all | 100 | 4205, 4203 | 7585, 7272 | 6915, 7201 | +4% | 6.8, 7.2 | 29 | 12
OpenCode, 8000 | none | 0 | 1603, 1417 | 0 | 0 | - | 0 | - | none
OpenCode, 8000 | T | 0 | 2045, 1781 | 0 | 0 | - | 0 | - | none
OpenCode, 8000 | W | 0 | 3046, 2336 | 0 | 0 | - | 0 | - | none
OpenCode, 8000 | C | 0 | 2996, 1417 | 0 | 0 | - | 0 | 0 | none
OpenCode, 8000 | H | 0 | 2609, 1866 | 0 | 0 | - | 0 | - | none
OpenCode, 8000 | all | 0 | 5890, 3152 | 0 | 0 | - | 0 | 0 | none
OpenCode, 16000 | T | 100 | 2043, 1780 | 2113, 1890 | 1766, 2101 | +19% | 1.6, 1.3 | - | 3
OpenCode, 16000 | W | 90, 95 | 3045, 2336 | 3036, 2332 | 1418, 1802 | +27% | 1.2, 1.7 | - | 2
OpenCode, 16000 | H | 9 | 2609, 1866 | 3785, 2996 | 3150, 3480 | +10% | 3.1 | - | 7
OpenCode, 16000 | all | 2, 7 | 5887, 3153 | 5895, 3935 | 1372, 2816 | +105% | 1.5, 2.9 | 29, 0 | none, 7
OpenCode, 32000 | all | 100 | 5887, 4546 | 8728, 6430 | 4688, 4599 | -2% | 3.4 | 29 | 5, 6

19 of the 72 cells differ; the other 53 are the tip's cells: at 20 percent the rule changes little or nothing wherever an arm's fixed parts take at most half of the share and the rest covers the block and the summaries nearly as the tip bounds them. No cell from 64,000 tokens on differs, and no single capability from 32,000 on.

What the whole table adds to the arm with the four on:

- **The three counts under the rule.** Windows at which the session cannot start: the same cells but one (Pi with memory writes at 8,000 answers 1 turn in place of 0); no cell that ended early at the tip runs to its end under the rule (OpenCode at 16,000 with the fold: 9 turns with `H` as before, 7 with `all` in place of 2). Cuts that nobody is told of: unchanged, the rule tells nothing. The person's text before Eidnara's: unchanged in order; under the rule Eidnara's parts are smaller from the first request on (a lighter surface, a smaller block), which is the cut that the rule makes ahead of time and that the person would have to be told of.
- **A single capability on a small window gains from the surface alone.** In OpenCode at 16,000 the light surface takes 263 tokens from tool access alone and 709 from memory writes alone, and the person's mean tokens rise by 19 and 27 percent (memory writes: 95 turns answered in place of 90). The light surface exists today and is chosen by model name; nothing chooses it by the window.
- **At 8,000 the rule shrinks Eidnara's part of the first request by 9 to 53 percent and changes no outcome** but three turns in Pi (memory writes 1 in place of 0, history editing 3 in place of 1): the harness's own part and Pi's margin decide there.

Limits: the repeating summarizer; the rule set from outside, cell by cell. The windows between, 20,000 and 24,000, where the rule changes most, are in `OUTSIDE-explore-twenty-thousand`.
