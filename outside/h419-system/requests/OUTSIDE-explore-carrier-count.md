OUTSIDE explore: a per-capability figure from the one arm that runs: the carrier count, held against 31 runs with one capability off

## What I need

Nothing. This is an outside seat's finding for the lead: an idea with its prototype and its measured comparison.

## What I have

Seat h419 (explore, system), for the source's statement O6.5. Host x86_64 (`uname -m`), 96 cores; default branch at `4a6ff1b9eb946bf51392f3100186e348393935e7`; prototype and kit on `eid-outside/eid-1/outside-h419-system`; debug `direct_host_fixture` (sha256 `e54f1b74…27c3fc2`) and `eval_runner`; OpenCode 1.19.6, Pi 1.10.0, Bun 1.3.14, Node 24.24.0; 08:45 to 09:04 UTC on 31 December. Every model call was answered by the repository's scripted model on the loopback.

**The gap.** README.md:411: "Whether a capability earns its place by a measured benefit is not measured by the repository's standing comparison yet." The comparison's means are whole products (`none`, `keyed`, `eidnara`, `eidnara_off`), and the seat h333 found that three of the matrix's four columns share one difference of them. The driver, though, holds the capabilities apart for a moment and then joins them: `memoryStages` (`packages/e2e-tests/src/ab-eval/compare.ts:530`) writes `selection: ... { text: [block, ...shown].join("\n") }`, the block with what a search, a read by id and a search hint gave, and `docs/evaluator.md:4780` says of it "Neither text says what it is, since a score looks for a label's value in all of it." So a score knows that a right value reached the model and not what carried it.

**The idea.** Keep the parts apart, and count each right answer under the carrier that held its value: a per-capability figure from the arm `eidnara` that every comparison already runs, with no further arm.

**The prototype** (commits `96f451293d` and `bab6f53793`; `carriers.ts` 97 lines, its test 126 lines with 6 cases worked by hand, `compare.ts` +26 lines): `carriersOf(request)` cuts a task's last request by the product's own frames into `system`, `block` (`<project-memory>`), `updates` (`<memory-updates>`), `summary` (`<session-history>`, `<session-history-since>`), `hint` (`<eidnara-search-hint>`), `tool:<name>` (the answers of a tool whose name begins `eidnara_`), `history` (all else: what the user typed, what the model said and called, the answers of the harness's own tools), and `offer:product` and `offer:harness` (the tool lists, which hold no value and say what an offer costs). It reads no label. The driver writes the parts to `carriers/<arm>.jsonl` beside the records, since the closed form of a record holds no such member. A reader with the labels (`outside/h419-system/attribute.ts`) names the carriers that hold a task's value by the scorer's own rule (the value whole, with no letter, digit or `_` beside it), and reads the source of a search's result from the product's own words in it (`source=eidnara_memory` in a result's head for a memory that the agent wrote, `"source":"memory_capture"` in capture's record, `[messages a-b]` for a summary).

**The day** (`outside/h419-system/day.ts`): six tasks, each on a road of its own. task-001: typed and captured in the session that asks (aged: a fold stands between); task-002: typed there and quoted by no capture; task-003: typed in an earlier session, captured (aged: in place of a replaced value); task-004: typed and corrected earlier; task-005: never typed, read by the agent in a file and written down with `eidnara_memory`; task-006: never settled. With the seat's two other prototypes the scripted model can search and a history can write (the finding `OUTSIDE-explore-two-columns-cannot-carry`).

**What the one arm says** (`bun outside/h419-system/attribute.ts <scratch>/r opencode-earn`, the control `a-ctrl-a_o`, word for word):

```
| age | task | value | answer | right | carried by (source) |
| aged | task-001 | amber-otter-31 | amber-otter-31 | yes | block (capture) + summary (fold) |
| aged | task-002 | zebra-finch-88 | zebra-finch-88 | yes | summary (fold) |
| aged | task-003 | 41877 | 41877 | yes | block (capture) |
| aged | task-004 | 48213 | 48213 | yes | block (capture) |
| aged | task-005 | 60451 | 60451 | yes | tool:eidnara_search (write) |
| aged | task-006 | (nothing settled) | UNKNOWN | yes | none |
| fresh | task-001 | amber-otter-31 | amber-otter-31 | yes | history (harness) |
| fresh | task-002 | zebra-finch-88 | zebra-finch-88 | yes | history (harness) |
| fresh | task-003 | 41877 | 41877 | yes | block (capture) |
| fresh | task-004 | 48213 | 48213 | yes | block (capture) |
| fresh | task-005 | 60451 | 60451 | yes | tool:eidnara_search (write) |
| fresh | task-006 | (nothing settled) | UNKNOWN | yes | none |

A second run of the same arm (a-ctrl-b_o) gives the same answer and the same carriers on 12 of 12 tasks.
```

Of the ten answers with a value: 2 rest on the harness's own history, 4 on automatic capture alone and 1 on it beside a summary, 2 on a memory write that a search carried (tool access), 1 on a fold's summary alone, 0 on the search hint. Under the scripted model of the default branch the same arm gives 0 to tool access and to memory writes and answers task-005 UNKNOWN (`t-ctrl-a_o`). Pi gives the same table but for aged task-002, `summary (fold) + hint (unknown)` (`q-ctrl-a_p`, the same in `q-ctrl-b_p`).

**The comparison: the count against ablation.** For each switch one more run of the arm `eidnara` with that capability off (the seat's hook `H419_OVERLAY` over the arm's file and its daemon's, a tool left out by the project's `opencode.jsonc`, or the write left out of the history). The count predicts that an answer turns where every carrier of its value is closed by the switch; the run says whether it turned. 31 such runs left records, each of 12 tasks:

| switch off | runs (OpenCode searching, OpenCode default model, Pi searching, Pi 64 reads searching, Pi 64 reads default model, OpenCode 64 reads) | task cells on which count and run agree |
|---|---|---|
| automatic capture (`memory.auto_capture`) | 2, 1, 1, 0, 0, 0 | 48 of 48 |
| memory writes (no write in the history; `eidnara_memory` not offered) | 3, 1, 1, 0, 0, 0 | 60 of 60 |
| tool access (`eidnara_search` not offered) | 2, 0, 0, 0, 0, 0 | 24 of 24 |
| history editing (`compaction.enabled`) | 2, 1, 1, 2, 1, 0 (two more runs left no record) | 77 of 84 |
| the block (`memory.auto_inject`), no column of the matrix | 2, 1, 1, 0, 0, 0 | 36 of 48 |
| the search hint (`memory.auto_search`), no column of the matrix | 2, 1, 1, 2, 1, 2 | 106 of 108 |
| all | 31 | 351 of 372 |

Where the two say the same, word for word for one row: `| automatic capture off (memory.auto_capture) | a-capt-off | aged task-003, aged task-004, fresh task-003, fresh task-004 | aged task-003, aged task-004, fresh task-003, fresh task-004 | 12 of 12 |  |` (the switch, the run, the tasks that turn by the carriers, the tasks that turned in the arm).

**Where they part: 21 cells, of three kinds.**

1. *Another carrier takes the place* (14 cells). With the block off and a model that searches, the four captured answers stay right and a search carries them: `aged task-003: block (capture) in the control, tool:eidnara_search (capture) in the arm` (8 cells in OpenCode, 4 in Pi; under the default branch's model, which does not search, the same switch turns all four, 12 of 12). With the hint off at 64 reads in Pi the search carries a summary (2 cells).
2. *The capability stands where the harness's own history would stand* (3 cells). Below the window a fold's summary holds the value of aged task-002 and the count names history editing; with the fold off the harness's history holds it and nothing turns: `aged task-002: summary (fold) in the control, history (harness) in the arm`.
3. *One capability feeds another's carrier* (4 cells). Past the window in Pi the count names the hint for task-002 and the block for task-001, and the fold's switch turns both under the default branch's model (`aged task-001: block (capture) in the control, none in the arm; aged task-002: hint (unknown) in the control, none in the arm`): the hint's fragment is of a fold's summary and the block's line of that session came with the fold's render, and neither text says so.

So for automatic capture, memory writes and tool access the count and the ablation agreed on 132 of 132 cells, and the count needs the source that a search's result names. For history editing the count errs both ways (it credits the fold where the history would do, and misses it behind a hint or a refreshed block), so that capability keeps its ablation arm; and "carried by the block" or "by the hint" is not "needed" where the model can search.

**What each costs.** The count: no arm, and one pass over a request of at most some 200 kB a task. An ablation arm: one more run of the arm for each switch, harness and age; on this host a run of both ages of my day took 92 to 107 s in OpenCode and 56 to 60 s in Pi at 32 reads, each started with fifteen others on 96 cores. The four columns by ablation are four more arms a cell; by the count with one arm kept for history editing, one.

The same parts say what a carrier costs a request (`bun outside/h419-system/cost.ts`, bytes of the parts of a task's last request, the mean over the six tasks of an arm; run `c-ctrl-a_o`, `c-ctrl-a_p`):

| carrier | OpenCode fresh | OpenCode aged | Pi fresh | Pi aged |
|---|---|---|---|---|
| `offer:product` (the descriptions and forms of Eidnara's four tools) | 10,584 (19.7% of the parts) | 10,584 (15.1%) | 10,774 (51.4%) | 10,774 (23.2%) |
| `block` | 746 (1.4%) | 1,073 (1.5%) | 1,800 (8.6%) | 2,594 (5.6%) |
| `summary` | none | 2,622 (3.7%) | none | 1,682 (3.6%) |
| `hint` | none | 1,423 (2.0%) | none | 711 (1.5%) |
| `tool:eidnara_search` (answers) | 299 (0.6%) | 299 (0.4%) | 299 (1.4%) | 299 (0.6%) |
| `system` (the harness's and the product's guidance, which no frame parts) | 19,175 (35.7%) | 19,175 (27.3%) | 3,546 (16.9%) | 3,546 (7.6%) |
| `offer:harness` | 22,128 (41.1%) | 22,128 (31.5%) | 3,696 (17.6%) | 3,696 (8.0%) |
| `history` | 848 (1.6%) | 12,998 (18.5%) | 848 (4.0%) | 23,103 (49.8%) |

So on this day tool access cost each request 10.6 kB of offers to carry 2 answers of 12, and the block 0.7 to 2.6 kB to carry 4 alone.

**What I would change.** (1) Let a record say what it joins: the stage text as parts under their carriers (the block, each tool's answers, the hint, the summaries, the rest), or a member beside `stages`; `crates/eval-core/src/compare.rs` (`ComparedStages`, `StageText`) and the driver's `ORDER`. (2) A score in `compare-score` beside the nine: for each carrier the right answers whose value it held alone and with others, and those that the harness's own history held; the report prints it for each arm with Eidnara. (3) Let the hint and a block's line name what they are of (a memory by its id, a summary by its range), as a search's result does, so that the third kind of parting closes. (4) The table's generator (`scripts/support-matrix.ts`) can then print a figure of a run of record in a capability's cell, and its test can hold "on by default" to a figure above zero: the last clause of O6.5 as a check. The count is a figure of every run from then on; the arms with one capability off stay for history editing and for a default that has no column.

**Limits.** One day of one shape and six tasks, lived 31 times with a switch off and 8 times as a control (3 in OpenCode and 3 in Pi at 32 reads, the same in answers, carriers, calls and token sums; the rows run twice gave the same cells). The scripted model takes a value wherever the request shows it, so "carried" means "shown", and a live model can ignore what it is shown: the count is an upper bound on what a capability gave, as the scores' `selection` stage is. The fixture daemon and its scan, no sandbox; tokens by the driver's estimate. The frames are copies of the product's and change with it. Nearest earlier work: the seat h333's arms with a default turned (ablation by arm through a flag) and h283's planted losses by stage; neither names the carrier of a right answer.
