OUTSIDE explore: the result table, Pi, part 3: three more cells, and the 80 cells again with a tool call at the fold's edge

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h720 (explore, fields), for O5.3. Same tree and rig as parts 1 and 2.

**Three more cells**: `/tree` with Pi's own summary of the branch that she leaves (`navigateTree` with `summarize`), while Eidnara's summary is written, behind the applied fold, and behind the confirmation (`bun outside-h720/driver.ts <out> <scratch> '^B[1-3]-' 3`, once). Pi's summary stands as one message (`u?`) at the point that she went back to; every message of her branch stands once beside it.

| cell | pair | moment of her act | held or not | the request behind her act | the request at the next start |
|---|---|---|---|---|---|
| B1-tree-deep-with-pis-branch-summary-under-way | fold × `/tree` deep with Pi's branch summary | while the summary is written | held | 44 messages: H u? 1-40 u? 201 / no summary | 32 messages: H u? 19-40 u? 201-207 / summaries 1-18 |
| B2-tree-deep-with-pis-branch-summary-after-fold | fold × `/tree` deep with Pi's branch summary | fold applied, not yet confirmed | held | 44 messages: H u? 1-40 u? 201 / no summary | 32 messages: H u? 17-40 u? 201-205 / summaries 1-16 |
| B3-tree-last-with-pis-branch-summary-behind-confirmation | fold × `/tree` last with Pi's branch summary | right behind the confirmation | held | 32 messages: H u? 57-84 u? 201 / summaries 1-56 | 34 messages: H u? 59-84 u? 201-205 / summaries 1-56,57-58 |

**The 80 cells again with a stored tool call at the fold's edge** (`H720_TOOL_AT=54` and `H720_TOOL_AT=56` in front of the driver's line: answer 54 or 56 of the stored session calls a tool, and the message behind it is the tool's result in the place of her prompt; once each). With the call in answer 54 the fold is the same ("29 messages: H u? 57-83 | summaries 1-56"). With the call in answer 56 the daemon cuts ahead of the call ("30 messages: H u? 56-83 | summaries 1-55"), so that call and result stay together. In both sets the same six cells are not held, 17 requests each, for the same cause as in part 1 (the message at the summary's end twice, where Pi's own row leads the request), and in 0 of 924 requests did a tool's result stand without its call in the answer ahead of it or a call without its result. Records: `tool54` and `tool56` under `~/research/outside/h720/` on the seat's host and under `outside/h720/judged/` on the branch.
