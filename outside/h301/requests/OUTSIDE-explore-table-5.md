OUTSIDE explore: the small window, a fifth part (what the table owes to the scripted summarizer and to the size of the memory; why a turn went unanswered)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h301, default branch at `a611e993f`; parts 1 to 4 are `OUTSIDE-explore-table-1` to `-4`. Three checks of what the table rests on, each from runs on this host.

### 1. A summarizer that shortens, in place of the fixture's, which repeats

The fixture daemon's own summarizer repeats every record it is given, so a summary is as long as its budget lets it be. The arms with the fold (`H`, `all`) ran again, twice, with the fixture's `EIDNARA_FIXTURE_SUMMARIZER_COMMAND` set to `outside/h301/rig/short-summary.ts`, which keeps the first 120 characters of a record for the first tier and 40 for the second (runs `short`, `short-b`; `bun outside/h301/rig/summarizer-digest.ts outside/h301/out`). The day's means, the two summarizers side by side (repeats, shortens), each the mean of two runs:

harness, window | arm | turns answered | Eidnara's tokens | Eidnara's share of the request | person's tokens | person's share | typed messages whole | summaries begun
---|---|---|---|---|---|---|---|---
Pi, 16000 | H | 100, 100 | 1683, 1884 | 20%, 23% | 5098, 4744 | 62%, 59% | 4.8, 4.4 | 38, 39
Pi, 16000 | all | 98, 98 | 5427, 5140 | 57%, 52% | 2669, 3298 | 28%, 33% | 2.2, 4.0 | 73, 63
Pi, 32000 | H | 100, 100 | 3031, 2572 | 20%, 16% | 10973, 11779 | 71%, 75% | 12.3, 15.1 | 37, 36
Pi, 32000 | all | 100, 100 | 7573, 7148 | 48%, 44% | 6893, 7705 | 43%, 47% | 6.8, 8.7 | 39, 38
Pi, 64000 | H | 100, 100 | 3806, 2006 | 13%, 7% | 23987, 23984 | 82%, 87% | 27.1, 27.5 | 3, 2
Pi, 64000 | all | 100, 100 | 10863, 8119 | 37%, 29% | 17059, 18897 | 58%, 66% | 22.9, 26.2 | 11, 9
Pi, 128000 | all | 100, 100 | 13007, 9516 | 30%, 22% | 29572, 32225 | 67%, 75% | 38.3, 41.0 | 4, 4
Pi, 200000 | all | 100, 100 | 13183, 9895 | 27%, 22% | 34305, 34331 | 70%, 75% | 39.9, 39.9 | 2, 1
OpenCode, 16000 | H | 9, 21 | 3789, 3335 | 26%, 22% | 3154, 3964 | 22%, 27% | 3.1, 9.1 | 8, 18
OpenCode, 16000 | all | 2, 2 | 5895, 5896 | 40%, 40% | 1372, 1375 | 9%, 9% | 1.5, 1.5 | 1, 1
OpenCode, 32000 | H | 100, 100 | 4987, 4456 | 28%, 24% | 5426, 6240 | 30%, 34% | 3.7, 5.2 | 48, 48
OpenCode, 32000 | all | 100, 100 | 8733, 8178 | 41%, 39% | 4744, 5192 | 23%, 25% | 3.5, 5.0 | 51, 49
OpenCode, 64000 | H | 100, 100 | 6389, 5098 | 21%, 17% | 16366, 16818 | 54%, 57% | 22.6, 24.3 | 27, 26
OpenCode, 64000 | all | 100, 100 | 11214, 9985 | 35%, 32% | 12848, 13293 | 41%, 43% | 12.1, 14.2 | 34, 32
OpenCode, 128000 | all | 100, 100 | 15803, 11742 | 31%, 24% | 27913, 30125 | 54%, 61% | 35.8, 38.1 | 11, 6
OpenCode, 200000 | all | 100, 100 | 17336, 11906 | 28%, 21% | 37180, 37268 | 60%, 66% | 37.6, 37.6 | 3, 3

So the summarizer moves Eidnara's share of the mean request and the person's by 0 to 8 points each, and little else in the table: the fixed parts, the order of what gives way and what is shown stand under both, and so do the turns answered but in one cell (OpenCode with `H` at 16,000: 9 and 21). With the four on, Eidnara's parts are 39 to 57 percent of the mean request at 16,000 and 32,000 tokens whatever the summarizer, and 21 to 28 percent at 200,000. The repeating summarizer is the long end and the 120 characters the short end; a real model's summaries lie where its own style puts them.

### 2. A memory of 300 rules in place of 30

The block is bound at 4,000 tokens whatever the window (seat h201's finding). With 300 stored rules it holds 85 of them in 3,953 tokens, and Eidnara's fixed part before a word is typed is 4,402 tokens (Pi) and 5,557 (OpenCode) with capture's block alone and 6,767 and 8,450 with the four on: 42 and 53 percent of a window of 16,000, 21 and 26 percent of 32,000. The arms `C` and `all` at 16,000, 32,000 and 64,000, two runs (`r300-tip`, `r300-tip-b`; the figures are the first run's, and the second is alike in the turns answered but for one turn in one cell and within 4 percent in the person's tokens), against the same cells with 30 rules:

| cell | 30 rules: turns answered; person's tokens; person's share | 300 rules |
|---|---|---|
| Pi, 16,000, `C` | 100; 5,132; 57% | 100; 5,124; 52%; the block in 60 of the 100 answered turns |
| Pi, 16,000, `all` | 98; 2,669; 28% | 60; 1,786; 17%; 30 turns with a cut answer |
| Pi, 32,000, `all` | 100; 6,915; 43% | 100; 5,453; 32% |
| Pi, 64,000, `all` | 100; 17,059; 58% | 100; 15,011; 51% |
| OpenCode, 16,000, `C` | 100; 1,471; 12% | 0: the harness compacts and asks again without end from turn 1 |
| OpenCode, 32,000, `C` | 100; 11,488; 53% | 100; 11,640; 53%; the block in 28 of the 100 answered turns |
| OpenCode, 32,000, `all` | 100; 4,688; 22% | 96 (97 in the second run); 3,814; 17% |
| OpenCode, 64,000, `all` | 100; 12,674; 40% | 100; 10,297; 33% |

So the size of the memory moves every figure of the arms with the block, and at 16,000 it decides: with 300 rules Pi with the four on loses 40 of 100 turns, and in OpenCode capture's block alone ends a session that the harness alone carries for 100 turns. The share rule on these cells is in `OUTSIDE-explore-one-share`.

### 3. Why a turn went unanswered (run `r1`, both runs alike)

A turn counts as answered when the model's whole answer was given on a request that held the turn's typed message. The unanswered turns of the matrix, by cause:

- **The answer was cut at `max_tokens`** (Pi's clamp): the unanswered turns of Pi (`bare` at 8,000: 51; `none`: 25; `T`, `W`, `C`, `H` at 8,000: 5 each, the cell's end; `all` at 8,000: 3, beside 2 whose request the provider refused; `all` at 16,000: 2).
- **The provider refused the request as too long:** OpenCode with `H` at 16,000 (12 turns) and `all` at 16,000 (5), and with `H` and `all` at 8,000 (5 each).
- **The harness compacted and asked again without end** (the rig stopped the turn at its sixty-first request): OpenCode at 8,000 with `bare`, `none`, `T`, `W`, `C` (5 turns each).
- **The answer was given on a request that no longer held the typed message** (the harness's own compaction inside the turn): OpenCode with `W` at 16,000, 10 turns; nowhere else in the matrix. At the windows between (`OUTSIDE-explore-twenty-thousand`) this is what the product's own fold does in OpenCode at 20,000 with the four on, in 98 of 100 turns.

No cell of the matrix ended for a cause of the rig's.

### Limits

The shortening summarizer is a script of the seat's and no model. The rest as in part 1.
