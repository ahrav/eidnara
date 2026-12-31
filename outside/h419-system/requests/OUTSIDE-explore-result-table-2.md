OUTSIDE explore: result table, part 2: the carrier count against the arm with one switch off, 54 runs

## What I need

Nothing. This is the second part of an outside seat's result table for the lead.

## What I have

Seat h419 (explore, system), for the source's statement O6.5; build, host and runs as part 1 says (`OUTSIDE-explore-result-table-1`). The idea and its prototype stand in `OUTSIDE-explore-carrier-count`, which holds the first 31 of these runs; this part holds all 54.

**How a row is made.** `bun outside/h419-system/attribute.ts <scratch>/r <plan>` reads the control arm's `carriers/<arm>.jsonl` (the prototype's file beside the records) and the run's labels, and names for each task the carriers of its last request that hold its value, with the source that a carrier's own text names. "Turns by the count": the control answered right and every carrier of the value is one that the switch closes (automatic capture closes a source `capture`; memory writes a source `write`; tool access the road `tool:eidnara_search`; history editing the road `summary`; the block the road `block`; the hint the road `hint`). "Turned in the arm": right in the control, not right in the run with the switch off. A cell is one task of one age; the two agree on a cell where both say "turns" or both say "stays". Tasks are named by their numbers; S32, S64, G7, G11 and the models as in part 1.

| control (day, harness, model) | switch off | runs | turns by the count | turned in the arm | cells that agree | where they part |
|---|---|---|---|---|---|---|
| `a-ctrl-a_o` (S32, OpenCode, searching) | automatic capture | `a-capt-off`, `b-capt-off` | 003, 004 in both ages | the same | 24 of 24 | |
| | memory writes, no write | `a-wrt-off_`, `b-wrt-off_` | 005 in both ages | the same | 24 of 24 | |
| | memory writes, tool not offered | `a-mtl-off_` | 005 in both ages | the same | 12 of 12 | |
| | tool access | `a-srch-off`, `b-srch-off` | 005 in both ages | the same | 24 of 24 | |
| | history editing | `a-fold-off`, `b-fold-off` | aged 002 | none | 22 of 24 | aged 002: `summary (fold)` in the control, `history (harness)` in the arm |
| | the block | `a-blk-off_`, `b-blk-off_` | 003, 004 in both ages | none | 16 of 24 | each: `block (capture)` in the control, `tool:eidnara_search (capture)` in the arm |
| | the search hint | `a-hint-off`, `b-hint-off` | none | none | 24 of 24 | |
| `t-ctrl-a_o` (S32, OpenCode, tip) | automatic capture | `t-capt-off` | 003, 004 in both ages | the same | 12 of 12 | |
| | memory writes, no write | `t-wrt-off_` | none (005 is UNKNOWN in the control) | none | 12 of 12 | |
| | history editing | `t-fold-off` | aged 002 | none | 11 of 12 | as above |
| | the block | `t-blk-off_` | 003, 004 in both ages | the same | 12 of 12 | |
| | the search hint | `t-hint-off` | none | none | 12 of 12 | |
| `q-ctrl-a_p` (S32, Pi, searching) | automatic capture | `q-capt-off` | 003, 004 in both ages | the same | 12 of 12 | |
| | memory writes, no write | `q-wrt-off_` | 005 in both ages | the same | 12 of 12 | |
| | history editing | `q-fold-off` | none (aged 002 stands in a summary and in a hint) | none | 12 of 12 | |
| | the block | `q-blk-off_` | 003, 004 in both ages | none | 8 of 12 | as in OpenCode: a search's answer in the arm |
| | the search hint | `q-hint-off` | none | none | 12 of 12 | |
| `x-eidn-64_` (S64, OpenCode, searching) | history editing | `v-foff-64_`, `v-foff-64b` | aged 002 | aged 002 | 24 of 24 | |
| | the search hint | `x-hoff-64_` | none | none | 12 of 12 | |
| `z-eidn-64_` (S64, OpenCode, tip) | history editing | `v-foff-64t` | aged 002 | aged 001, aged 002 | 11 of 12 | aged 001: `block (capture) + summary (fold)` in the control, none in the arm |
| | the search hint | `z-hoff-64_` | none | none | 12 of 12 | |
| `y-eidn-64p` (S64, Pi, searching) | history editing | `y-foff-64p`, `y-foff-64q` | none | aged 002 | 22 of 24 | aged 002: `hint (unknown)` in the control, none in the arm |
| | the search hint | `y-hoff-64p`, `y-hoff-64q` | aged 002 | none | 22 of 24 | aged 002: `hint (unknown)` in the control, `tool:eidnara_search (fold)` in the arm |
| `z-eidn-64p` (S64, Pi, tip) | history editing | `z-foff-64p` | none | aged 001, aged 002 | 10 of 12 | aged 001: `block (capture)` in the control, none in the arm; aged 002: `hint (unknown)`, none |
| | the search hint | `z-hoff-64p` | aged 002 | aged 002 | 12 of 12 | |
| `w07oe-ctrl` (G7, OpenCode, searching) | automatic capture | `w07oe-capt` | 003, 005, 009, 013, 014 in both ages | the same | 32 of 32 | |
| | history editing | `w07oe-fold` | none | none | 32 of 32 | |
| | the block | `w07oe-blk_` | 003, 005, 009 in both ages | 003 in both ages | 28 of 32 | 005, 009: a search's answer in the arm |
| | the search hint | `w07oe-hint` | none | none | 32 of 32 | |
| `w07ot-ctrl` (G7, OpenCode, tip) | automatic capture | `w07ot-capt` | 003, 005, 009, 013, 014 in both ages | the same | 32 of 32 | |
| | history editing | `w07ot-fold` | none | none | 32 of 32 | |
| | the block | `w07ot-blk_` | 003, 005, 009, 013, 014 in both ages | the same | 32 of 32 | |
| | the search hint | `w07ot-hint` | none | none | 32 of 32 | |
| `w07pe-ctrl` (G7, Pi, searching) | capture; fold; block; hint | `w07pe-capt`, `-fold`, `-blk_`, `-hint` | as G7 in OpenCode, searching | as there | 32, 32, 28, 32 of 32 | as there |
| `w11oe-ctrl` (G11, OpenCode, searching) | automatic capture | `w11oe-capt` | 007, 008, 013, 014 in both ages | the same | 32 of 32 | |
| | history editing | `w11oe-fold` | none | none | 32 of 32 | |
| | the block | `w11oe-blk_` | 007, 008, 013 in both ages | 008 in both ages | 28 of 32 | 007, 013: a search's answer in the arm |
| | the search hint | `w11oe-hint` | none | none | 32 of 32 | |
| `w11pe-ctrl` (G11, Pi, searching) | capture; fold; block; hint | `w11pe-capt`, `-fold`, `-blk_`, `-hint` | as G11 in OpenCode | as there | 32, 32, 28, 32 of 32 | as there |

**Sums.**

| switch off | runs | cells that agree |
|---|---|---|
| automatic capture (`memory.auto_capture`) | 9 | 208 of 208 |
| memory writes (no write in the history, or `eidnara_memory` not offered) | 5 | 60 of 60 |
| tool access (`eidnara_search` not offered) | 2 | 24 of 24 |
| history editing (`compaction.enabled`) | 15 | 272 of 280 |
| the block (`memory.auto_inject.enabled`) | 9 | 180 of 208 |
| the search hint (`memory.auto_search.enabled`) | 14 | 266 of 268 |
| all | 54 | 1,010 of 1,048 |

**The 38 cells on which they part, by kind.**

| kind | cells | where | what it says of the count |
|---|---|---|---|
| another carrier takes the place | 30 | the block off under the searching model (12 on the seat's day, 16 on the generated days: a search's answer holds the captured statement); the hint off at 64 reads in Pi under the searching model (2: a search's answer holds the summary) | "carried by" is not "needed": the count names the carrier that was used, and the arm says that another road stood open. Under the default branch's model, which calls no search, the same switches turn every cell that the count names (the block: 12 of 12 and 32 of 32; the hint in Pi at 64 reads: 12 of 12) |
| the capability stands where the harness's own history would stand | 3 | history editing off below the window in OpenCode (aged 002 in `a-fold-off`, `b-fold-off`, `t-fold-off`) | the count credits the fold with a value that the history would hold without it |
| one capability feeds another's carrier | 5 | history editing off past the window: the hint's fragment (aged 002 in Pi, 3 cells) and the block's line of the same session (aged 001 in Pi and in OpenCode under the default branch's model, 2 cells) | the count names the last carrier and not what fed it: the hint's text and the block's line do not say that they came with a fold |

Read with the README's sentence on the hint, that it "matches this session's own folded history" (README.md:1931), which `--hint-of-fold` does, the hint's three cells of the third kind agree and one cell of the second kind is added (aged 002 in `q-fold-off`, where summary and hint both hold the value and the history takes their place): 1,012 of 1,048.

**What the table says for the statement.** For three of the matrix's four columns, automatic capture, memory writes and tool access, the one arm's count and the arm with the capability off agree on 292 of 292 cells over 16 runs, two harnesses, two scripted models and three days: for these the count is a per-capability figure that needs no further arm, given that a search's result names its source. For history editing they agree on 272 of 280 and part in both directions (3 cells too many below the window, 5 too few past it), so that column keeps one arm with the fold off. For the two switches that are on by default and stand in no column, the count says what was used and the arm what was needed, and the two part wherever a model can search.

**Limits.** The scripted model takes a value wherever a request shows it, so the count is of what was shown; a live model can pass by what it is shown, and the count is then an upper bound, as the scores' stage `selection` is. Three days (one of the seat's making, two of the repository's generator), the fixture daemon, no sandbox. A cell that agrees because nothing turns in either reading (most cells of the hint and of the fold on the generated days, which never fold) shows that the count names nothing where nothing is, and no more.
