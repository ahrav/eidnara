OUTSIDE explore: the small window, a seventh part (the share swept from 30 to 10 percent at the windows where it bites)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h301, default branch at `a611e993f`. `OUTSIDE-explore-one-share` measures the rule at 20 and at 10 percent; a ticket has to pick the number. Here the share runs from 30 down to 10 percent, alone and with the fold's line over the room, with the four capabilities on, at 16,000, 20,000, 24,000 and 32,000 tokens in both harnesses: 88 cells, each once and to its hundredth turn whatever was answered (runs `sweep-tip`, `sweep-s30` to `sweep-s10`, and the same with `-room`). The rule is set from outside by the product's own keys as before (`outside/h301/rig/rule.ts`); the fixture's summarizer, which repeats. `bun outside/h301/rig/sweep-pivot.ts <runs>` prints the three tables; in a cell the share alone stands first and the share with the line second.

### Turns of 100 answered on a request that held the typed message

harness, window | tip | 30% | 25% | 20% | 15% | 10%
---|---|---|---|---|---|---
Pi, 16000 | 98 | 96, 94 | 94, 99 | 100, 98 | 100, 100 | 100, 96
Pi, 20000 | 100 | 100, 100 | 100, 100 | 100, 100 | 100, 100 | 100, 100
Pi, 24000 | 100 | 100, 100 | 100, 100 | 100, 100 | 100, 100 | 100, 100
Pi, 32000 | 100 | 100, 100 | 100, 100 | 100, 100 | 100, 100 | 100, 100
OpenCode, 16000 | 2 | 3, 3 | 7, 6 | 7, 6 | 7, 6 | 6, 6
OpenCode, 20000 | 2 | 38, 54 | 88, 66 | 91, 89 | 92, 90 | 92, 89
OpenCode, 24000 | 95 | 93, 93 | 96, 96 | 99, 100 | 96, 100 | 96, 99
OpenCode, 32000 | 100 | 100, 100 | 100, 100 | 100, 100 | 100, 100 | 100, 100

### The person's mean tokens in the request on which each turn was answered

harness, window | tip | 30% | 25% | 20% | 15% | 10%
---|---|---|---|---|---|---
Pi, 16000 | 2669 | 2997, 2785 | 2949, 3182 | 3616, 3786 | 3902, 4174 | 3902, 3515
Pi, 20000 | 3823 | 3869, 3854 | 4191, 4371 | 4486, 5034 | 4755, 5549 | 5069, 5584
Pi, 24000 | 4550 | 4539, 5547 | 4604, 5637 | 5172, 5989 | 5986, 6829 | 6468, 6978
Pi, 32000 | 6868 | 6878, 8199 | 6901, 8202 | 7267, 8361 | 8061, 9069 | 9152, 9843
OpenCode, 16000 | 1611 | 2191, 2247 | 3175, 2956 | 3045, 2956 | 3051, 2956 | 2497, 2943
OpenCode, 20000 | 812 | 1227, 1178 | 1865, 1759 | 2172, 2346 | 2215, 2404 | 2238, 2410
OpenCode, 24000 | 2006 | 2520, 2518 | 2880, 2904 | 3503, 3388 | 3540, 4075 | 3540, 4002
OpenCode, 32000 | 4785 | 4761, 4938 | 4589, 5809 | 4598, 6206 | 4931, 6662 | 5515, 7404

### Rules of 29 in the block (the mean over the day; the same with and without the line)

harness, window | tip | 30% | 25% | 20% | 15% | 10%
---|---|---|---|---|---|---
Pi, 16000 | 29 | 29 | 19 | 10 | 0 | 0
Pi, 20000 | 29 | 29 | 29 | 19 | 8 | 0
Pi, 24000 | 29 | 29 | 29 | 29 | 15 | 0
Pi, 32000 | 29 | 29 | 29 | 29 | 29 | 10
OpenCode, 16000 | 29 | 15 | 0 | 0 | 0 | 0
OpenCode, 20000 | 29 | 29 | 18 | 0 | 0 | 0
OpenCode, 24000 | 29 | 29 | 29 | 15 | 0 | 0
OpenCode, 32000 | 29 | 29 | 29 | 29 | 15 | 0

### What it shows

- **The knee at 20,000 tokens in OpenCode lies between 30 and 25 percent.** At the tip the model answers 2 of 100 turns on the person's words; with Eidnara held to 30 percent of the window, 38; to 25 percent, 88, with 18 of the 29 rules still in the block; to 20 percent and under, 91 or 92, with the block gone. The line helps at 30 percent (54 against 38) and costs turns from 25 percent down (66 against 88, then 89 or 90 against 91 or 92).
- **What a share costs in rules.** 30 percent keeps every rule from 16,000 tokens on in Pi and from 20,000 on in OpenCode; a quarter from 20,000 and 24,000 on; a fifth from 24,000 and 32,000 on. Under that the share is paid in rules: at 16,000 in Pi 19 rules at a quarter and 10 at a fifth, at 20,000 in OpenCode 18 and 0.
- **What a share gives the person.** In Pi the person's text in the answering request is 0 to 10 percent more at a quarter and 6 to 35 percent more at a fifth without the line, and 22 to 42 percent more at a fifth with it. In OpenCode at 24,000 it goes from 2,006 tokens to 2,880 at a quarter and 3,503 at a fifth. In OpenCode at 32,000 it does not rise without the line down to a fifth (4,589 and 4,598 against 4,785) and rises with it (5,809 and 6,206, 21 and 30 percent more; 7,404 at a tenth).
- **At 16,000 in OpenCode no share helps** (2 to 7 turns): the plugin does not read that window.
- In Pi at 16,000 the turns answered move between 94 and 100 from cell to cell with no order in the share; read that as the cell's noise under these bounds and not as an effect of the share.

So if one number is wanted: a quarter, with the line from 24,000 tokens on and without it under that, is the setting of this sweep that answered no fewer turns than the tip in any cell but Pi at 16,000 (94 against 98) and kept every rule from 20,000 tokens on in Pi and 24,000 on in OpenCode. A fifth answers more turns in OpenCode at 20,000 and 24,000 (91 and 99 against 88 and 96) and holds 0 and 15 rules there.

### Limits

One run a cell; the repeating summarizer; a memory of 30 rules (with 300 the block is the larger part and the share bites at larger windows, `OUTSIDE-explore-table-5`); the rule set from outside. The tip's column is the run `sweep-tip`, to the hundredth turn.
