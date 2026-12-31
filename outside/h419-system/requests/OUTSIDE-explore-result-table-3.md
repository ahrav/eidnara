OUTSIDE explore: result table, part 3: the ledger of each switch that is on by default: what it held by the count, what turned without it, and the tokens

## What I need

Nothing. This is the third part of an outside seat's result table for the lead.

## What I have

Seat h419 (explore, system), for the source's statement O6.5, whose last clause reads "a feature is on by default only where it earned a measured benefit". Build, host, days and models as part 1 says (`OUTSIDE-explore-result-table-1`); the runs behind each row stand in part 2. By the configuration's own form all six switches below are on where no file sets them (`EidnaraConfigSchema.parse({})` gives `memory.auto_capture`, `memory.auto_inject.enabled`, `memory.auto_search.enabled` and `compaction.enabled` as true; the tools are offered wherever the plugin is loaded), and the arm's file of the comparison sets `auto_capture` and `auto_search` to true itself (`arms.ts:170`).

**How a row is made.** `bun outside/h419-system/ledger.ts <scratch>/r <plan>`, over the fresh and the aged project together. "Held": of the control arm's right answers, those whose value the capability's carriers held alone, and those where another carrier held it too (the prototype's count; no further arm). "Turned": the right answers of the control that the arm with the switch off did not answer right. Tokens: the harness's input tokens over the tasks and over the history turns, the driver's estimate from the requests' bytes, beside the control's; the same in every repeated run.

**The seat's day, 32 reads (the long session folds once and stays inside the window).** Controls: OpenCode searching 12 of 12 right, 411,092 input tokens over the tasks and 3,538,894 over the history turns; OpenCode tip 10 of 12, 316,965 and 3,538,894; Pi searching 12 of 12, 215,996 and 2,316,740. Of the 10 tasks with a value the harness's own history held 2 in each.

| switch off | harness, model | held alone, with others | turned | tokens over the tasks | over the history turns |
|---|---|---|---|---|---|
| automatic capture | OpenCode, searching | 4, 1 | 4 | 531,956 (+29.4%) | 3,513,328 (-0.7%) |
| | OpenCode, tip | 4, 1 | 4 | 343,225 (+8.3%) | 3,513,328 (-0.7%) |
| | Pi, searching | 4, 1 | 4 | 240,706 (+11.4%) | 2,275,401 (-1.8%) |
| memory writes (no write) | OpenCode, searching | 2, 0 | 2 | 410,650 (-0.1%) | 3,492,719 (-1.3%) |
| | OpenCode, tip | 0, 0 | 0 | 316,964 (-0.0%) | 3,492,719 (-1.3%) |
| | Pi, searching | 2, 0 | 2 | 215,553 (-0.2%) | 2,298,866 (-0.8%) |
| memory writes (`eidnara_memory` not offered) | OpenCode, searching | 2, 0 | 2 | 415,183 (+1.0%) | 3,384,932 (-4.4%) |
| tool access (`eidnara_search` not offered) | OpenCode, searching | 2, 0 | 2 | 336,471 (-18.2%) | 3,490,730 (-1.4%) |
| history editing | OpenCode, searching | 1, 1 | 0 | 450,223 (+9.5%) | 3,703,408 (+4.6%) |
| | OpenCode, tip | 1, 1 | 0 | 363,264 (+14.6%) | 3,703,408 (+4.6%) |
| | Pi, searching | 0, 2 | 0 | 239,035 (+10.7%) | 2,403,657 (+3.8%) |
| the block | OpenCode, searching | 4, 1 | 0 | 540,277 (+31.4%) | 3,513,329 (-0.7%) |
| | OpenCode, tip | 4, 1 | 4 | 343,225 (+8.3%) | 3,513,329 (-0.7%) |
| | Pi, searching | 4, 1 | 0 | 248,753 (+15.2%) | 2,275,403 (-1.8%) |
| the search hint | OpenCode, searching | 0, 0 | 0 | 438,691 (+6.7%) | 3,518,957 (-0.6%) |
| | OpenCode, tip | 0, 0 | 0 | 344,564 (+8.7%) | 3,518,957 (-0.6%) |
| | Pi, searching | 0, 1 | 0 | 214,183 (-0.8%) | 2,311,301 (-0.2%) |

**The seat's day, 64 reads (the long session outgrows the window).** Controls: OpenCode searching 12 of 12, 427,180 and 6,772,618; OpenCode tip 10 of 12, 333,053 and 6,772,618; Pi searching 12 of 12, 202,190 and 5,038,189; Pi tip 10 of 12, 162,425 and 5,038,189. The OpenCode rows with the fold off exist with the seat's two later hooks alone (`OUTSIDE-explore-past-the-window-prototype`).

| switch off | harness, model | held alone, with others | turned | tokens over the tasks | over the history turns |
|---|---|---|---|---|---|
| history editing | OpenCode, searching | 1, 1 | 1 | 625,768 (+46.5%) | 8,127,799 (+20.0%) |
| | OpenCode, tip | 1, 1 | 2 | 373,465 (+12.1%) | 8,127,799 (+20.0%) |
| | Pi, searching | 0, 0 | 1 | 317,451 (+57.0%) | 5,855,450 (+16.2%) |
| | Pi, tip | 0, 0 | 2 | 181,073 (+11.5%) | 5,855,450 (+16.2%) |
| the search hint | OpenCode, searching | 0, 0 | 0 | 422,830 (-1.0%) | 6,825,277 (+0.8%) |
| | OpenCode, tip | 0, 0 | 0 | 328,703 (-1.3%) | 6,825,277 (+0.8%) |
| | Pi, searching | 1, 0 | 0 | 247,826 (+22.6%) | 5,070,958 (+0.7%) |
| | Pi, tip | 1, 0 | 1 | 173,654 (+6.9%) | 5,070,958 (+0.7%) |

**The generated days (16 tasks an age; no session folds; no memory is written).** Controls: G7 OpenCode searching 20 of 32 right, 1,558,180 and 7,011,552; G7 OpenCode tip 20 of 32, 876,048 and 7,011,552; G7 Pi searching 20 of 32, 915,382 and 4,478,423; G11 OpenCode searching 26 of 32, 1,537,991 and 5,884,294; G11 Pi searching 26 of 32, 947,679 and 3,688,293. Of the 26 tasks with a value the harness's own history held 4 on G7 and 12 on G11.

| switch off | day, harness, model | held alone, with others | turned | tokens over the tasks | over the history turns |
|---|---|---|---|---|---|
| automatic capture | G7, OpenCode, searching | 10, 0 | 10 | +3.5% | -0.9% |
| | G7, OpenCode, tip | 10, 0 | 10 | -2.7% | -0.9% |
| | G7, Pi, searching | 10, 0 | 10 | -12.8% | -3.2% |
| | G11, OpenCode, searching | 8, 0 | 8 | +3.8% | -1.0% |
| | G11, Pi, searching | 8, 0 | 8 | -10.0% | -3.5% |
| history editing | G7, OpenCode, searching; tip; Pi | 0, 0 | 0 | -3.0%; -1.7%; -4.0% | -4.0%; -4.0%; -2.9% |
| | G11, OpenCode; Pi | 0, 0 | 0 | -3.4%; -3.4% | -4.7%; -3.0% |
| the block | G7, OpenCode, searching | 6, 4 | 2 | +14.1% | -0.9% |
| | G7, OpenCode, tip | 10, 0 | 10 | -2.7% | -0.9% |
| | G7, Pi, searching | 6, 4 | 2 | +10.4% | -3.2% |
| | G11, OpenCode, searching | 6, 2 | 2 | +12.6% | -1.0% |
| | G11, Pi, searching | 6, 2 | 2 | +6.7% | -3.5% |
| the search hint | all five | 0, 0 | 0 | +0.0% | +0.0% |

**Each switch read against the clause, in these scripted runs.**

| switch, on by default | what it earned | what it cost | the cases in which the clause is not met |
|---|---|---|---|
| automatic capture (`memory.auto_capture`; the matrix's third column) | 4 of 10 valued answers alone on the seat's day and 8 to 10 of 26 on the generated days; every one turns without it, in 9 of 9 runs | the extraction's calls, which are upkeep and stand in the product's own figures | none in these runs |
| history editing (`compaction.enabled`; the fourth column) | inside the window no answer (0 turned in 4 runs on a day that folds and in 5 on days that do not); on the day that folds the arm without it reads 9.5 to 14.6 percent more input tokens over the tasks; past the window 1 answer of 12 under a model that searches and 2 under one that does not, and the arm without it reads 11.5 to 57.0 percent more tokens over the tasks | on a day that never folds the arm without it reads 1.7 to 4.0 percent fewer input tokens over the tasks (the generated days), since the arm with it offers `eidnara_reduce` | a session that never reaches the fold's threshold: the capability is on, costs, and holds nothing. In OpenCode the standing driver cannot make the rows past the window at all |
| the block (`memory.auto_inject.enabled`; no column) | every captured answer under a model that calls no search (4 of 4 and 10 of 10 turn without it); under a model that searches, 2 of 10 on the generated days (an answer that needs two statements) and none on the seat's day, where the arm without it reads 15.2 to 31.4 percent more tokens over the tasks for the searches that take its place | 0.7 to 2.6 kB a request | it has no cell in the matrix, so nothing says by what it is on |
| the search hint (`memory.auto_search.enabled`; no column) | 1 answer of 12 in Pi at 64 reads under a model that does not search; nothing turned in the other 13 of the 14 runs with it off | 0.7 to 1.7 kB a request behind a fold | in OpenCode a hint stood in the aged project's requests and held no task's value in any run, and no cell of the matrix names it |
| tool access (offered wherever the plugin loads; the first column) | 2 of 10 valued answers on the seat's day under a model that searches, with the write; 0 under the default branch's scripted model, by that model's construction | 10.6 kB of tool descriptions and forms in each request (15 to 51 percent of a request's parts), and a search's call where the model makes one | the standing scripted comparison can charge it and cannot credit it |
| memory writes (the second column) | the same 2 answers, each of which turns without the write | one call where the agent writes | no workflow of the standing comparison holds a write, so the column has no figure there |

**What the three parts leave unestablished.** Everything that rests on a model's judgement: whether a live model searches, writes, or uses what a block, a hint or a summary shows it. The scripted History Summarizer repeats what it is shown and the scripted answer to a harness's own summary is one constant, so the fold's answers past the window are the scripted peers'. Tokens are the driver's estimate from bytes; a difference of two arms' tokens over tasks that stand behind a fold can be the fold's state and not the switch (the seat h333 found the same): the hint's +6.7 and +8.7 percent in OpenCode at 32 reads are of that kind, since the hint held nothing there. Three days, two harnesses, the fixture daemon and its scan, no sandbox: every run is a trial.
