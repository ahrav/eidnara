OUTSIDE explore: a value that the product's own search found and the answer passed over is counted at no stage; 13 lines in the driver make the report name the final action

## What I need

Nothing. This is an outside seat's finding for the lead, with a prototype. It follows `OUTSIDE-explore-stage-the-report-cannot-name.md` and is the part of it that a small change closes.

## What I have

Seat outside-h309-system (explore, system), host x86_64, default branch at `4b1fc29ab`, branch `eid-outside/eid-1/outside-h309-system`, `outside/h309-second-accountant/run-r4/` and `run-r5/`.

**What I saw.** The driver fills the stage `selection` by two rules. For a keyed arm it is the results of the keyed tools in the task's last request. For an arm with Eidnara it is the memory block of the request's first message and nothing else (`memoryStages`, `packages/e2e-tests/src/ab-eval/compare.ts`). Eidnara gives the model values by a second road, its search tool, and what that tool returned stands in the request as the keyed tools' results do. So a value that `eidnara_search` found is in the model's input and in no selection, and a miss behind it is folded as: capture carries, retrieval unseen, selection lacks. That is `indeterminate`, though the raw records decide the case completely: the value reached the model and the answer passed it over.

**The eighth planted miss.** `run-memory-tool.ts` asks a fourth task: the agent searches (`eidnara_search`, `{"query":"crane duty cycle"}`), the result holds `77102`, and the answer, by my plant, is `UNKNOWN`. One run of 41 s, the means `eidnara`, both ages (`run-r4`, the tip's driver with the two kept files of my first prototype and nothing else changed):

```
ledger seq 15 plant ignored: the last tool result holds 77102: true; the answer: UNKNOWN
record row task-104: capture carries 77102: true; retrieval {"unseen":"no surface returns the candidates of a pass"};
    selection carries it: false (0 characters); model_input carries it: true; final_action {"text":"UNKNOWN"}
| lost | capture 0, final_action 0, indeterminate 2, model_input 0, retrieval 0, selection 0 |
```

Two misses, both at no stage: task-102 (stored by the memory tool, never given, never searched for), which the report cannot name today by any small change, and task-104, which it could.

**The prototype.** Commit `3edee8809` on my branch (13 lines added, 3 changed in `compare.ts`; as a file `~/research/outside/h309/0003-...patch`): the selection of an arm with Eidnara is the block and the results of `eidnara_search` that the request holds, taken as the keyed arm's are (`turnExchanges` over the request, by the tool's name, as `fusedOf` already reads them). The same run again (`run-r5`):

```
record row task-104: capture carries 77102: true; retrieval {"unseen":"..."};
    selection carries it: true (1198 characters); model_input carries it: true; final_action {"text":"UNKNOWN"}
| lost | capture 0, final_action 1, indeterminate 1, model_input 0, retrieval 0, selection 0 |
```

Between the two runs the rows `lost` and `latency` (a clock, which parts from run to run) are the lines of the report's tables that differ: `correctness` 2/4, `missed_evidence` 1/3, `calls`, `tokens` and `index_upkeep` are equal, and the second accountant agrees with the scorer on both (48 figures each, none different). The driver's unit tests pass (`bun test src/ab-eval/compare.test.ts`, 12), and `tsc` and `biome` are clean on the file.

**Why I would take it.** The comparison's eighth score traces a miss "from capture to the final action", and a miss behind the product's search is the one kind where the product did its part and the trace says "unknown". With the change the two means are read by one rule (what the means' tools and block put into the request is what it selected), and a search that found the value proves, by the fold's own logic, that retrieval passed it.

**What it does not do.** It gives `retrieval` no reading: a value in the store that was neither in the block nor searched for stays `indeterminate` (task-102, and `OUTSIDE-explore-stage-the-report-cannot-name.md`). It moves no other figure of my runs: in `run-r1` and `run-r2` the one search of an Eidnara arm found nothing.

**Limits.** One planted case in two arms with a scripted model; OpenCode alone. The selection then also holds the result of a search of an earlier task of the same session, as a keyed arm's does ("Results of an earlier task of the session can stand in the request too"). I did not run the end-to-end test `compare-scripted` (about 25 minutes) with the change. Its expectations on an Eidnara row's selection read the second task's row, whose request holds no search, so I expect them to hold; that is a reading of the test and no run.
