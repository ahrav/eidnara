OUTSIDE explore: one share of the window for everything Eidnara adds, set from outside by the product's own keys: what it buys, what it costs, and the bound that mattered more

## What I need

Nothing. This is an outside seat's finding for the lead: the bet's prototype, as a measured comparison and no change of product code.

## What I have

Seat h301 (explore, system), "the small window", default branch at `a611e993f`, host x86_64, Pi 1.10.0 and OpenCode 1.19.6 behind a scripted model; the rig and the day are in `OUTSIDE-explore-table-1`. The arm is `all` (the four capabilities on).

### What the built system suggests

Each part that Eidnara adds to a request has a bound of its own, in a unit of its own, and nothing adds them up:

| part | bound today | scales with the declared window |
|---|---|---|
| tool definitions (2,281 tokens in OpenCode, 2,591 in Pi) | none | no |
| guidance in the system text (2,192 in OpenCode, 200 in Pi) | none; `prompt_surface` takes a preset by model name, and the light one is 20 to 30 percent smaller | no |
| the memory block | `memory.injection_budget_tokens`, 4,000 tokens, 500 at least | no |
| the summaries | `history_budget_percentage`, 15 percent of the fold's line, 5 at least | yes |
| the fold's line | `execute_threshold_percentage`, 65 percent of the window less the output reserve, counted over the whole request, the harness's and Eidnara's fixed parts included | yes |
| a small window | under 16,000 tokens (Pi) and 20,000 (OpenCode) the declared window is read as none | - |
| the marks and the results of Eidnara's own tools | none (981 and 13,483 tokens at turn 100 on a window of 200,000) | no |

So the sum is whatever falls out: 26 percent of a window of 16,000 in Pi and 37 in OpenCode before the person types, 57 and (at 32,000) 42 percent of the mean request of the day.

### The rule, as measured

One share `s` of the declared window for everything Eidnara adds. The fixed parts (tool definitions and guidance) come first: on the full prompt surface where they take at most half of the share, on the light one otherwise. What is left goes half to the block and half to the summaries. `outside/h301/rig/rule.ts` turns that into four of the product's own keys for each harness and window (`prompt_surface.default`, `memory.injection_budget_tokens` or `memory.auto_inject.enabled: false` where the block's half is under 500 tokens, `history_budget_percentage`), and the cells ran with them; the files are `outside/h301/rig/cfg/`. Nothing in the product was changed. At 20 percent the rule changes: Pi at 16,000 (light surface, block 607 tokens, summaries 7.8 percent), Pi at 32,000 (block 1,804, summaries 9.9 percent), OpenCode at 16,000 (light, block off, summaries 5 percent), OpenCode at 32,000 (light, block 1,634, summaries 9 percent), and the summaries alone at 64,000.

The first runs showed that the freed tokens do not reach the person where the fold's line is the bound, so a second bound was run alone and with the share: the fold's line over the room. `execute_threshold_percentage` is set so that the line stands at 65 percent of what the window holds beside the output reserve and the fixed parts (the harness's, Eidnara's tools and guidance, the block), in place of 65 percent of the window less the reserve: with the share 77 percent at Pi's 16,000, 72 and 80 percent at 32,000 (Pi, OpenCode), 69 and 73 at 64,000; alone 82, 72 and 82, 69 and 73.

### The comparison (the day's means over the answered turns, the mean of two runs each; tokens)

With the fixture's summarizer, which repeats its input (a summary is as long as its budget):

harness, window | bounds | turns answered | Eidnara's tokens | person's tokens | against the tip | typed messages whole | rules in the block
---|---|---|---|---|---|---|---
Pi, 16000 | tip | 98 | 5427 | 2669 |  | 2.2 | 29
Pi, 16000 | share 20% | 100 | 3539 | 3640 | +36% | 3.2 | 10
Pi, 16000 | share 10% | 100 | 2907 | 3964 | +49% | 3.5 | 0
Pi, 16000 | line over the room | 92 | 5908 | 2569 | -4% | 2.2 | 29
Pi, 16000 | share 20% and the line | 97 | 3593 | 3838 | +44% | 3.7 | 10
Pi, 32000 | tip | 100 | 7573 | 6893 |  | 6.8 | 29
Pi, 32000 | share 20% | 100 | 7282 | 7267 | +5% | 7.3 | 29
Pi, 32000 | share 10% | 100 | 4718 | 9113 | +32% | 9.3 | 10
Pi, 32000 | line over the room | 100 | 7880 | 8209 | +19% | 8.0 | 29
Pi, 32000 | share 20% and the line | 100 | 7286 | 8310 | +21% | 8.3 | 29
OpenCode, 16000 | tip | 2 | 5895 | 1372 |  | 1.5 | 29
OpenCode, 16000 | share 20% | 7 | 3926 | 2804 |  | 2.9 | 0
OpenCode, 32000 | tip | 100 | 8733 | 4744 |  | 3.5 | 29
OpenCode, 32000 | share 20% | 100 | 6428 | 4605 | -3% | 3.4 | 29
OpenCode, 32000 | share 10% | 100 | 4397 | 5579 | +18% | 4.3 | 0
OpenCode, 32000 | line over the room | 100 | 9399 | 4486 | -5% | 3.8 | 29
OpenCode, 32000 | share 20% and the line | 100 | 7040 | 6120 | +29% | 4.8 | 29
OpenCode, 64000 | tip | 100 | 11214 | 12848 |  | 12.1 | 29
OpenCode, 64000 | share 20% | 100 | 10783 | 12755 | -1% | 12.7 | 29
OpenCode, 64000 | share 10% | 100 | 8273 | 14146 | +10% | 15.7 | 29
OpenCode, 64000 | line over the room | 100 | 12470 | 13963 | +9% | 13.8 | 29
OpenCode, 64000 | share 20% and the line | 100 | 11819 | 14361 | +12% | 13.8 | 29

With a summarizer that shortens (`outside/h301/rig/short-summary.ts`: 120 characters a record), the same five, person's tokens against the tip: Pi at 16,000 +14, +25, +1, +18 percent (share 20, share 10, line, both; 97 to 100 turns answered); Pi at 32,000 +5, +25, +24, +27; OpenCode at 32,000 0, +11, +6, +24; OpenCode at 64,000 0, +14, +17, +22; Pi at 64,000 0, +1, +7, +7. `bun outside/h301/rig/rule-digest.ts outside/h301/out` prints both tables, `compare-rule.ts` each run.

With a memory of 300 rules in place of 30 (two runs, alike in the turns answered and within 7 percent in the person's tokens, the first run's figures here; the block then holds 85 rules in 3,953 tokens at the tip): Pi at 16,000 answers 60 of 100 turns at the tip (30 turns with a cut answer) and 100 under the share of 20 percent, with the person's tokens from 1,786 to 3,541 and 10 rules in the block; at 32,000 the person's tokens go from 5,453 to 6,709 (Pi) and from 3,814 to 4,592 (OpenCode, 96 to 100 turns) with 37 and 33 rules, and with the line as well to 8,669 and 6,218.

At 20,000 and 24,000 tokens in OpenCode, between the matrix's windows (two runs each, the table in `OUTSIDE-explore-twenty-thousand`): at the tip the model answers 2 and 94 or 95 of 100 turns on a request that still holds the typed message; under the share of 20 percent 91 and 98 or 99; under the line alone 44 or 45 and 77 or 78; under both 89 and 100.

### What it shows

1. **The share alone helps where the window itself is the bound, and there it pays in rules.** Pi at 16,000: the person's text +14 to +36 percent, no answer cut at the limit (12 or 13 turns at the tip), Pi's own compaction inside the folded session 0 times (16 to 18 at the tip); the block holds 10 of the 29 rules. Everywhere else the share of 20 percent moves the person's text by -3 to +5 percent, inside the spread of two runs (up to 1.4 percent in Pi, 6 in OpenCode).
2. **Where the fold's line is the bound, the freed tokens go to nobody.** OpenCode at 32,000 under the share: Eidnara's parts fall from 8,733 to 6,428 tokens, the mean request from 20,976 to 18,580, and the person's text stays (4,744 to 4,605). The line stands at 18,138 tokens for the whole request, 7,551 of them OpenCode's own and 5,887 Eidnara's before a word is typed, so 4,700 are the conversation's whatever the window still holds above the line.
3. **The line alone gives the room to whoever has no bound of its own.** With the repeating summarizer the summaries take it in OpenCode at 32,000 (Eidnara 8,733 to 9,399, the person -5 percent); with the shortening one the person gets +6 percent there and +24 in Pi. In Pi at 16,000 the line alone costs turns with the repeating summarizer (92 answered in both runs) and none with the shortening one (98 and 100).
4. **The two together are the only bounds that moved the person's text in every cell from 32,000 up with every rule kept:** +21 to +27 percent in Pi and +24 to +29 in OpenCode at 32,000, +12 to +22 in OpenCode at 64,000, +5 to +7 in Pi at 64,000.
5. **A smaller share buys text with the block.** At 10 percent the person's text is +11 to +32 percent at 32,000 and the block holds 0 or 10 of 29 rules; whether that trade is wanted is the person's to say, and nothing would tell them it was made.
6. **Nothing here helps at 8,000, nor OpenCode at 16,000** (2 turns answered at the tip and under the line alone, 6 to 28 under the share, and the session still ends): the floors and the harness's own part decide there (`OUTSIDE-explore-a-capability-ends-the-small-session`). At 20,000, the smallest window that OpenCode's plugin reads, the share decides: 2 turns answered on the person's words at the tip, 91 under it.

### What stands in the way of the rule inside the product

- The fixed parts are not counted anywhere: the plugins know the bytes of their tools and guidance, and no surface or log states their tokens beside the block's and the summaries'. The rule needs that one figure, and so does a person (`/eidnara-status` shows the window's fill and no line of Eidnara's own).
- Tool descriptions are registered once a process, so a surface chosen by the window can change the guidance of a request and not its tools (the schema's own note on `prompt_surface`).
- The block's bound is an absolute number with a floor of 500 tokens, the summaries' a share with a floor of 5 percent, so "half each of what is left" cannot be said in one unit; and the block leaves whole where it does not fit (`OUTSIDE-explore-block-stays-out`).
- The fold's line counts the harness's part, which the product cannot shrink: 7,551 tokens of OpenCode's are 42 percent of the line at 32,000.
- The window floors (16,000 and 20,000).

### What I would change

One ledger in place of five bounds: per request the tokens of Eidnara's tools, guidance, block and summaries, counted once where each is made; one share of the declared window for their sum, from which the surface, the block's budget and the summaries' budget follow; the fold's line taken over the room that the fixed parts leave; and the same figures in the status and, once, at a session's start where the share is exceeded before a word is typed. The measurement says to take the share and the line together or neither.

### Limits

The rule was set by hand through the product's keys for each window, so the comparison shows what such bounds do to a request and not a product change with its tests. A scripted model, one shape of day, the arm with the four on, two runs of each set of bounds. The share's own figures (the fixed parts in tokens) were taken from this build's requests. No real summarizer: the two used stand for the long and the short end. Times, and what a larger live text costs a provider's cache, were not measured.
