OUTSIDE explore: the memory block's default of 4,000 tokens holds 98 one-line statements; no document measures it where it is full against a larger one, and on a project of 150 it gave 7 of 11 asked decisions where 8,000 gave 11 at fewer tokens than the default with its searches

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h290 (explore, system), build of the default branch's tip `64398ec5b` on x86_64 (`uname -m`), the release `direct_host_fixture`, OpenCode 1.19.6 and Pi 1.10.0. Branch `eid-outside/eid-1/outside-h290-system`.

**What the documents hold.** `memory.injection_budget_tokens` (default 4,000, from 500 to 20,000) is the one default size with a figure in a document, and every figure is of the default against a smaller block or of a block that is not full. DECISIONS D1: "rose from 76.0 to 80.1 at the default budget ... and from 65.0 to 76.6 at a 1,350-token budget". D2: "in four readings of the standing check no block left one out: the fullest held 2,256 of 4,000 tokens". ROADMAP: a change that admits more "is checked with a store that fills the block, at 4,000 and at 1,350 tokens". No document compares 4,000 with a larger budget, and none says how many statements the default holds.

**The run.** A second day of my rig, through the repository's comparison driver under its scripted model (`packages/e2e-tests/outside-h290/day.ts --day budget`): 150 decisions of one line each ("Decision for the record: the billing retry budget is 10007.") stated in two sessions, then eleven of them asked in a third, spread from the first stated to the last. The model sorts every statement as standing (`--judge`), which is what they are.

    cd packages/e2e-tests
    PATH=/opt/node/line-24/bin:$PATH TMPDIR=<dir> bun outside-h290/day.ts <run dir> --day budget --judge --variant budget-double
    PATH=/opt/node/line-24/bin:$PATH TMPDIR=<dir> bun outside-h290/day.ts <run dir> --day budget --judge --searching --variant base

Each cell of the first reader was run once or twice in OpenCode and twice in Pi, each cell of the searching reader once; the repeats give the same answers (the default's block is one line shorter in one of them, 11,432 bytes), and the two harnesses agree in every count of statements and answers (figures as OpenCode / Pi where they differ):

| budget | statements in the block (of 150) | bytes of the block | asked decisions right, by a reader that takes what the request shows | the same by a reader that searches once where the request lacks the value | estimated tokens of the 11 tasks' requests: without searches; with them | the product's sorting calls | daemon's processor time, s |
|---|---|---|---|---|---|---|---|
| 500 | 9 | 1,441 | 1 | 11, with 9 searches | 250,822 / 95,068; 396,331 / 237,059 | 145 | 79.1 / 64.6 |
| 2,000 | 47 / 48 | 5,754 / 5,866 | 4 | 11, with 6 searches | 270,585 / 115,345; 394,185 / 235,441 | 123 | 68.6 / 56.4 |
| 4,000 (default) | 98 | 11,546 | 7 | 11, with 4 searches | 297,119 / 141,366; 389,100 / 230,599 | 96 / 95 | 56.3 / 46.8 |
| 8,000 | 150 | 17,202 | 11 | no search needed | 323,015 / 167,262 | 39 / 40 | 29.7 / 27.3 |
| 20,000 | 150 | 17,202 | 11 | no search needed | 323,015 / 167,262 | 0 | 11.2 / 12.7 |

At the default the block holds the newest 98 statements and ends with `<ALSO_IN_MEMORY note="Entries this memory holds that the block leaves out for room. \`eidnara_search\` returns them.">further statements of the user</ALSO_IN_MEMORY>`; the four asked decisions that it leaves out are the 1st, 16th, 31st and 46th stated. A reader that follows that note gets all eleven, at 4 more model calls and 4 tool calls, and at 389,100 / 230,599 estimated tokens for the eleven tasks; the doubled budget gets all eleven with no search at 323,015 / 167,262, which is 17 and 27 percent fewer, and the product sorts in 39 or 40 calls in place of 96 or 95, since it sorts only while the statements take more than three quarters of the block.

**Beside it: the scripted model has no answer for the sorting call.** Without `--judge` the repository's scripted model (`packages/e2e-tests/src/bedrock-peer/answers.ts`, `callerOf`) takes the product's sorting request ("You sort statements that a user made to a coding agent ...", `crates/daemon/src/block_order.rs`) for a conversation and answers "bedrock peer answer"; the daemon's log then holds `judging ended: reply_unreadable` 96 times for the default's run, and the block is laid out with no mark. On this day the answers were the same with and without marks (7, 4 and 1 of 11), but a scripted comparison of record on a project that fills three quarters of a block would count those calls as the product's upkeep and show nothing of what a mark does. My rig's `--judge` is 6 lines.

**What the run does not show.** Statements of other lengths, or a mix of standing ones and remarks, where the marks choose what is left out. A live model: whether it searches when the note says so (D1's gain says it often does), and whether 150 lines in a block are followed as well as 98. The cost under a cache, where a longer block that stays the same is read cheaply. The daemon's processor time here is mostly the sorting calls, one a new statement because the driver waits behind each turn.

**What I would change.** (1) Measure the default where it is full against a larger one on the held-out sets whose projects pass it, and write the figure beside D1's. (2) Give the scripted model an answer for the sorting call, so that a scripted comparison can run a project that fills its block. A prototype of 13 lines stands on my branch (`packages/e2e-tests/src/bedrock-peer/answers.ts`: a caller `block_order` and `sortingAnswer`, every numbered statement standing; `src/ab-eval/gateway.ts` counts it as the product's): with it the default's run needs no `--judge`, the daemon's log holds `reply_unreadable` 0 times in place of 96, the answers are the same 7 of 11, and the four unit files of the scripted model and its gateway pass (54 tests). (3) My table 2 carries the budget as the one size with a document's figure, agreed in direction (a smaller block answers less), and with no figure above the default.
