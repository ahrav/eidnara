OUTSIDE use: the defaults on trial, table 3 of 3: every run of the arm `eidnara` under one turned default, with what the command said and what the report's page held

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h333 (use, ergonomics; the lead's bet "the defaults on trial"). Build of the default branch's tip `e35d9790bf180de42d7945097c2d78759d98acc8` on x86_64 (`uname -m`), release `direct_host_fixture`, OpenCode 1.19.6, Pi 1.10.0, the repository's scripted model. The second pass of my runs, 11:29 to 11:37 UTC on 30 December (`keep-six` at 11:43), 14 at once on 96 cores; each run's name is 19 bytes long.

    outside/h333-ergonomics/batch.sh <scratch> outside/h333-ergonomics/flips.tsv 14     # one `flip.sh` a row and harness: eval:compare --means eidnara on harbor-day
    bun outside/h333-ergonomics/rows.ts <scratch>/r                                       # this table
    bun outside/h333-ergonomics/lay.ts <scratch>/r                                        # each changed line beside the control's

**The columns.** `run`: the row of `flips.tsv` and the harness (`-o` OpenCode, `-p` Pi); the overlay of each row stands in that file. `status`: the command's exit status. `end lines`: what the command printed at its end (`fresh: Eidnara stored no memory` is the line `opencode-fresh-eidnara: Eidnara stored no memory`). `lines other than the control's`: lines of `report/report.md` that the page of `control-a` of the same harness does not hold, with the start, the daemon's processor time, the store's bytes and the latency masked. `stored`: "stored memories", fresh and aged project. `correct`, `lost`, `tokens_in`, `product_calls`, `upkeep tokens_in`: the page's rows of those names for the fresh and the aged project. `work-turn tokens`: "scripted work turns", input tokens. `tools`: Eidnara's tools that the page's `permissions` line lacks.

**The controls.** `control-a` and `control-b` are two runs with nothing turned; `control-nowait` is one with my second hook set (no turn waits for the capture queue), which the six rows that store nothing need: it moves `product_calls` of the fresh project from 5 to 6 in OpenCode and nothing in Pi. `four-means` is the whole run of four means (its 69 lines are the other means' columns). `keep-six` turns six settings at once (table 2).

| run | status | end lines | lines other than the control's | stored | correct f/a | lost f; a | tokens_in f/a | work-turn tokens f/a | product_calls f/a | upkeep tokens_in f/a | tools |
|---|---|---|---|---|---|---|---|---|---|---|---|
| budget-500_______-o | 0 |  | 3 | 5/7 | 5/5 / 5/5 | 0; 0 | 111897 / 157316 | 153608 / 3237587 | 5 / 6 | 27078 / 67929 | all |
| budget-500_______-p | 0 |  | 4 | 5/7 | 5/5 / 5/5 | 0; 0 | 41641 / 109673 | 54736 / 2190748 | 5 / 5 | 26116 / 26878 | all |
| capture-off______-o | 1 | fresh: Eidnara stored no memory; aged: Eidnara stored no memory | 18 | 0/0 | 3/5 / 3/5 | capture 2; capture 2 | 110327 / 185820 | 152978 / 3213090 | 0 / 2 | 0 / 79422 | all |
| capture-off______-p | 1 | fresh: Eidnara stored no memory; aged: Eidnara stored no memory | 18 | 0/0 | 3/5 / 3/5 | capture 2; capture 2 | 39945 / 106950 | 54056 / 2157989 | 0 / 0 | 0 / 0 | all |
| changes-on_______-o | 0 |  | 5 | 5/7 | 5/5 / 5/5 | 0; 0 | 126861 / 172748 | 153608 / 3238577 | 5 / 6 | 27078 / 67339 | all |
| changes-on_______-p | 0 |  | 4 | 5/7 | 5/5 / 5/5 | 0; 0 | 56545 / 125991 | 55482 / 2193758 | 5 / 5 | 26116 / 26878 | all |
| contradiction-on_-o | 0 |  | 5 | 5/7 | 5/5 / 5/5 | 0; 0 | 113311 / 158818 | 155586 / 3260331 | 5 / 6 | 27078 / 68616 | all |
| contradiction-on_-p | 0 |  | 4 | 5/7 | 5/5 / 5/5 | 0; 0 | 44921 / 113986 | 57461 / 2215507 | 5 / 5 | 26116 / 26878 | all |
| control-a________-o | 0 |  | 0 | 5/7 | 5/5 / 5/5 | 0; 0 | 111897 / 157406 | 153608 / 3238577 | 5 / 6 | 27078 / 68710 | all |
| control-a________-p | 0 |  | 0 | 5/7 | 5/5 / 5/5 | 0; 0 | 43507 / 112574 | 55482 / 2193758 | 5 / 5 | 26116 / 26878 | all |
| control-b________-o | 0 |  | 1 | 5/7 | 5/5 / 5/5 | 0; 0 | 111897 / 157406 | 153608 / 3238577 | 5 / 6 | 27078 / 67014 | all |
| control-b________-p | 0 |  | 0 | 5/7 | 5/5 / 5/5 | 0; 0 | 43507 / 112574 | 55482 / 2193758 | 5 / 5 | 26116 / 26878 | all |
| control-nowait___-o | 0 |  | 3 | 5/7 | 5/5 / 5/5 | 0; 0 | 111897 / 157406 | 153608 / 3238577 | 6 / 6 | 32295 / 68246 | all |
| control-nowait___-p | 0 |  | 0 | 5/7 | 5/5 / 5/5 | 0; 0 | 43507 / 112574 | 55482 / 2193758 | 5 / 5 | 26116 / 26878 | all |
| enabled-off______-o | 1 | fresh: Eidnara stored no memory; aged: Eidnara stored no memory | 19 | 0/0 | 3/5 / 3/5 | capture 2; capture 2 | 69311 / 181887 | 95654 / 2902722 | 0 / 0 | 0 / 0 | without eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search |
| enabled-off______-p | 1 | fresh: Eidnara stored no memory; aged: Eidnara stored no memory | 19 | 0/0 | 3/5 / 3/5 | capture 2; capture 2 | 14026 / 115197 | 17865 / 1880066 | 0 / 0 | 0 / 0 | without eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,todowrite |
| fold-off_________-o | 0 |  | 7 | 5/7 | 5/5 / 5/5 | 0; 0 | 102978 / 216335 | 141220 / 3426179 | 5 / 5 | 27078 / 27841 | without eidnara_reduce |
| fold-off_________-p | 0 |  | 5 | 5/7 | 5/5 / 5/5 | 0; 0 | 40073 / 143103 | 50771 / 2288846 | 5 / 5 | 26116 / 26878 | without eidnara_reduce |
| four-means_______-o | 0 |  | 69 | 5/7 | 5/5 / 5/5 | 0; 0 | 111897 / 157406 | 153608 / 3238577 | 5 / 6 | 27078 / 69380 | all |
| four-means_______-p | 0 |  | 69 | 5/7 | 5/5 / 5/5 | 0; 0 | 43507 / 112574 | 55482 / 2193758 | 5 / 5 | 26116 / 26878 | all |
| gaps-off_________-o | 0 |  | 1 | 5/7 | 5/5 / 5/5 | 0; 0 | 111897 / 157406 | 153608 / 3238577 | 5 / 6 | 27078 / 67529 | all |
| gaps-off_________-p | 0 |  | 0 | 5/7 | 5/5 / 5/5 | 0; 0 | 43507 / 112574 | 55482 / 2193758 | 5 / 5 | 26116 / 26878 | all |
| guidance-off_____-o | 0 |  | 6 | 5/7 | 5/5 / 5/5 | 0; 0 | 92501 / 168255 | 126454 / 3020743 | 5 / 5 | 27078 / 27841 | all |
| guidance-off_____-p | 0 |  | 0 | 5/7 | 5/5 / 5/5 | 0; 0 | 43507 / 112574 | 55482 / 2193758 | 5 / 5 | 26116 / 26878 | all |
| hint-off_________-o | 0 |  | 4 | 5/7 | 5/5 / 5/5 | 0; 0 | 111897 / 185112 | 153608 / 3218640 | 5 / 7 | 27078 / 107414 | all |
| hint-off_________-p | 0 |  | 2 | 5/7 | 5/5 / 5/5 | 0; 0 | 43507 / 110762 | 55482 / 2188318 | 5 / 5 | 26116 / 26878 | all |
| inject-off_______-o | 0 |  | 13 | 5/7 | 3/5 / 3/5 | indeterminate 2; indeterminate 2 | 110327 / 185820 | 152978 / 3213090 | 5 / 7 | 27080 / 107936 | all |
| inject-off_______-p | 0 |  | 12 | 5/7 | 3/5 / 3/5 | indeterminate 2; indeterminate 2 | 39945 / 106950 | 54056 / 2157989 | 5 / 5 | 26118 / 26880 | all |
| keep-six_________-o | 0 |  | 2 | 5/7 | 5/5 / 5/5 | 0; 0 | 111897 / 157406 | 153608 / 3238577 | 5 / 6 | 27078 / 67641 | all |
| keep-six_________-p | 0 |  | 1 | 5/7 | 5/5 / 5/5 | 0; 0 | 43507 / 112574 | 55482 / 2193758 | 5 / 5 | 26116 / 26878 | all |
| memory-off_______-o | 1 | fresh: Eidnara stored no memory; aged: Eidnara stored no memory | 18 | 0/0 | 3/5 / 3/5 | capture 2; capture 2 | 110327 / 185820 | 152978 / 3213090 | 0 / 2 | 0 / 82217 | all |
| memory-off_______-p | 1 | fresh: Eidnara stored no memory; aged: Eidnara stored no memory | 18 | 0/0 | 3/5 / 3/5 | capture 2; capture 2 | 39945 / 106950 | 54056 / 2157989 | 0 / 0 | 0 / 0 | all |
| no-summarizer____-o | 1 | fresh: Eidnara stored no memory; aged: Eidnara stored no memory | 19 | 0/0 | 3/5 / 3/5 | capture 2; capture 2 | 101407 / 213985 | 140590 / 3397030 | 0 / 0 | 0 / 0 | without eidnara_reduce |
| no-summarizer____-p | 1 | fresh: Eidnara stored no memory; aged: Eidnara stored no memory | 19 | 0/0 | 3/5 / 3/5 | capture 2; capture 2 | 39126 / 141241 | 50391 / 2267703 | 0 / 0 | 0 / 0 | without eidnara_reduce |
| pasted-on________-o | 0 |  | 1 | 5/7 | 5/5 / 5/5 | 0; 0 | 111897 / 157406 | 153608 / 3238577 | 5 / 6 | 27078 / 67929 | all |
| pasted-on________-p | 0 |  | 0 | 5/7 | 5/5 / 5/5 | 0; 0 | 43507 / 112574 | 55482 / 2193758 | 5 / 5 | 26116 / 26878 | all |
| promote-off______-o | 1 | fresh: Eidnara stored no memory; aged: Eidnara stored no memory | 18 | 0/0 | 3/5 / 3/5 | capture 2; capture 2 | 110327 / 185820 | 152978 / 3213090 | 0 / 2 | 0 / 78224 | all |
| promote-off______-p | 1 | fresh: Eidnara stored no memory; aged: Eidnara stored no memory | 18 | 0/0 | 3/5 / 3/5 | capture 2; capture 2 | 39945 / 106950 | 54056 / 2157989 | 0 / 0 | 0 / 0 | all |
| reading-on_______-o | 0 |  | 5 | 5/7 | 5/5 / 5/5 | 0; 0 | 119444 / 164953 | 153608 / 3238577 | 5 / 6 | 27078 / 69026 | all |
| reading-on_______-p | 0 |  | 4 | 5/7 | 5/5 / 5/5 | 0; 0 | 50092 / 119159 | 55482 / 2193758 | 5 / 5 | 26116 / 26878 | all |
| reviewer-on______-o | 0 |  | 5 | 5/7 | 5/5 / 5/5 | 0; 0 | 113311 / 158818 | 155586 / 3260331 | 5 / 6 | 27078 / 66923 | all |
| reviewer-on______-p | 0 |  | 4 | 5/7 | 5/5 / 5/5 | 0; 0 | 44921 / 113986 | 57461 / 2215507 | 5 / 5 | 26116 / 26878 | all |
| smart-drops-on___-o | 0 |  | 1 | 5/7 | 5/5 / 5/5 | 0; 0 | 111897 / 157406 | 153608 / 3238577 | 5 / 6 | 27078 / 67741 | all |
| smart-drops-on___-p | 0 |  | 0 | 5/7 | 5/5 / 5/5 | 0; 0 | 43507 / 112574 | 55482 / 2193758 | 5 / 5 | 26116 / 26878 | all |
| source-capture-on-o | 0 |  | 1 | 5/7 | 5/5 / 5/5 | 0; 0 | 111897 / 157406 | 153608 / 3238577 | 5 / 6 | 27078 / 67741 | all |
| source-capture-on-p | 0 |  | 0 | 5/7 | 5/5 / 5/5 | 0; 0 | 43507 / 112574 | 55482 / 2193758 | 5 / 5 | 26116 / 26878 | all |
| summarizer-off___-o | 1 | fresh: Eidnara stored no memory; aged: Eidnara stored no memory | 19 | 0/0 | 3/5 / 3/5 | capture 2; capture 2 | 101407 / 213985 | 140590 / 3397030 | 0 / 0 | 0 / 0 | without eidnara_reduce |
| summarizer-off___-p | 1 | fresh: Eidnara stored no memory; aged: Eidnara stored no memory | 19 | 0/0 | 3/5 / 3/5 | capture 2; capture 2 | 39126 / 141241 | 50391 / 2267703 | 0 / 0 | 0 / 0 | without eidnara_reduce |
| terse-on_________-o | 0 |  | 1 | 5/7 | 5/5 / 5/5 | 0; 0 | 111897 / 157406 | 153608 / 3238577 | 5 / 6 | 27078 / 67326 | all |
| terse-on_________-p | 0 |  | 0 | 5/7 | 5/5 / 5/5 | 0; 0 | 43507 / 112574 | 55482 / 2193758 | 5 / 5 | 26116 / 26878 | all |
| todo-off_________-p | 0 |  | 5 | 5/7 | 5/5 / 5/5 | 0; 0 | 39721 / 108786 | 50181 / 2163401 | 5 / 5 | 26116 / 26878 | without todowrite |
| transient-read___-o | 0 |  | 4 | 5/7 | 5/5 / 5/5 | 0; 0 | 111897 / 183455 | 153608 / 3204233 | 5 / 5 | 27078 / 27841 | all |
| transient-read___-p | 0 |  | 2 | 5/7 | 5/5 / 5/5 | 0; 0 | 43507 / 108638 | 55482 / 2208452 | 5 / 5 | 26116 / 26878 | all |
| verifier-on______-o | 0 |  | 1 | 5/7 | 5/5 / 5/5 | 0; 0 | 111897 / 157406 | 153608 / 3238577 | 5 / 6 | 27078 / 67722 | all |
| verifier-on______-p | 0 |  | 0 | 5/7 | 5/5 / 5/5 | 0; 0 | 43507 / 112574 | 55482 / 2193758 | 5 / 5 | 26116 / 26878 | all |

**What stands in no row.** The first pass (11:14 to 11:29 UTC, run names of 10 to 19 bytes, 45 reports) gave the same status, score, `lost` and stored count for every row, and token figures that differ from these by the name's length alone (`OUTSIDE-use-out-name-in-the-token-figures`). In it the unchanged driver ended five rows after 484 s with `the end of the work that a turn left did not happen within 480000ms` (`OUTSIDE-use-eight-minutes-then-a-log`), and refused four for their tools in 6 to 17 s.

**Limits.** One day of 47 and 11 turns; two runs a row (one for `changes-on`, `four-means` and `keep-six`); a scripted model that takes what a request shows and uses no tool, hint or instruction of Eidnara's; the daemon is the test fixture, its search the fixture's scan; tokens are the driver's estimate from the requests' bytes; no sandbox stands on this worker, so each run is a trial and none is a run of record.
