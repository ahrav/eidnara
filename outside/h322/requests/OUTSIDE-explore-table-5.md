OUTSIDE explore: the bytes that stayed, table part 5 (added 10:10 UTC): the daemon's own model call as an install makes it, and kills of it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h322, on `f06f3cc99`, the rig and the search as `OUTSIDE-explore-table-1.md` describes them. Parts 1 to 4 name one limit first: the fixture's summarizer answers inside the daemon, so no model child ran. These 32 cells more take that limit away for Pi (`outside/h322/tables/closures.md`, `outside/h322/records/closures-reports.tar.xz` on the branch).

**What is other in these cells.** `H322_REAL=1` starts the daemon with the repository's `--harness-runtime` file (`writeHarnessRuntime`, `packages/e2e-tests/src/bedrock-peer/harness-runtime.ts`), so the History Summarizer's call runs as a model-execution child of the daemon through the pinned Pi closure, signed for the loopback Bedrock peer of `packages/e2e-tests/src/bedrock-peer/`, whose summarizer answer repeats the lines it is shown. The session's own model stays the scripted provider, with the same day and the same listed tools. In every cell the closure's provider served the summarizer (7 to 12 requests a day, each with status 200) and the sentinel that stands where an Anthropic request would go received none.

**The kills.** 30 instants in 32 cells: 6 `D`, 7 `T` and 5 `P` as in part 1; 6 `R`, where the peer keeps the summarizer's request back, so that the daemon's child is in flight (the daemon had one child at each), the rig searches, ends the daemon with SIGKILL, searches again and starts it again; and 6 `M`, where it ends the child itself. Three of each in the first fold and three in the last.

**What the searches found.**

| | count |
| --- | --- |
| searches before the list's edit in which a place of Eidnara's held a listed-only form | 0 of 94 (30 of them at a kill or a hold) |
| cells in which the summarizer's request, as the closure's provider received it, held a listed-only form | 0 of 32 (it held the repeated words and the unlisted tool's results) |
| requests whose `<session-history>` held a listed-only form | 0 in 32 cells |
| files below `<data root>/eidnara/model_execution/` while a run is in flight (at each of the 12 holds) | 3: `<pid>-<hex>` (175 bytes), `runs/model_execution-pi-<hex>-<pid>-<time>-<hex>/system-prompt.txt` (72,479 bytes) and `pi-model_execution-extension.mjs` (13,697 bytes) beside it |
| the same behind the daemon's kill (`R`) | still 3 at the search behind the kill, 0 at the day's next search behind the daemon's new start |
| the same behind the child's kill (`M`) | 0 at the search 300 ms behind it |
| searches in which a file below `model_execution/` held any word of the cell | 0 of 170 |
| processes of a cell that outlived it (`ps` behind the runs) | 0 |

So the run's own files hold the summarizer's instructions and nothing of the session: the lines that the summarizer is shown do not stand in a file of the run, and what a kill of the daemon leaves of a run is gone at its next start.

**The fold behind such a kill** waits as it does in the fixture (`OUTSIDE-explore-restart-inside-fold-costs-a-minute.md`): in all 6 cells with a hold in the first fold the request behind the act still carried the eight listed results (37 of the day's 43 requests carried one, against 24 in the two cells of this run without a kill), and four cells with one long turn every two seconds behind the kill were folded again 62,625 ms and 62,659 ms behind the daemon's kill and 62,644 ms and 62,633 ms behind the child's (the 28th turn each); a fifth without a kill at the first turn (191 ms).

**Limits.** Pi alone. One cell gave OpenCode's day the same runtime file: the repository's harness class passes no credential into OpenCode's own environment, the closure's provider received no request, and the session was not folded once in that day (`oc-L-or0001-closures-no-credential.json` in `stall-reports.tar.xz`), so I took that part out of the rig again. One clean cell in Pi read the closure's own trees too (589 files a search, the materialized closure and Node's compile cache among them) and found no word there; the other cells leave those trees out. The peer answers at once but for the held request, so a run lasts milliseconds where a model's lasts seconds. Memory capture's extraction did not run through a model here. The provider is the repository's loopback peer, not a model.
