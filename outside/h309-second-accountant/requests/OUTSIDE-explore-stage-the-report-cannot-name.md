OUTSIDE explore: for an arm with Eidnara the report can name a loss at capture or at the final action and at no stage between: a seventh planted miss, stored by the memory tool and not given, is counted as indeterminate

## What I need

Nothing. This is an outside seat's finding for the lead. It answers the bet's question "does the report name the same stage" with the one case where it does not.

## What I have

Seat outside-h309-system (explore, system), host x86_64, default branch at `4b1fc29ab`, branch `eid-outside/eid-1/outside-h309-system`, `outside/h309-second-accountant/run-r3/`.

**What I planted.** A fact that the agent writes down itself with the product's own memory tool in one session and is asked for in the next. The tool's description says what will happen ("A memory written here is stored for eidnara_search ... It has no line of its own in <project-memory>"), so the stage of the loss is known ahead of the run: the store holds the value and the request is not given it. One run of 39 s (25 calls at the model's boundary), OpenCode, the means `eidnara` alone, fresh and aged project, three tasks: write it; ask for it; ask for it behind a search.

```
PATH=/opt/node/line-24/bin:$PATH bun outside/h309-second-accountant/run-memory-tool.ts $S/r3
target/debug/examples/eval_runner compare-score --run $S/r3/records --labels $S/r3.labels.json --out $S/r3.scores.json
target/debug/examples/eval_runner compare-report --run $S/r3 --scores $S/r3.scores.json --out $S/r3.report
```

**What the raw records say** (my ledger of the requests and answers, fresh arm; the aged arm reads the same; word for word in `run-r3/tables/seventh-miss.txt`):

- seq 4, task-101: the agent calls `eidnara_memory` with `{"action":"create","content":"The crane duty cycle is 77102.","category":"CONFIG_VALUES"}`.
- seq 5: the tool answers `{"action":"create","outcome":"applied","commitSeq":3,...,"objectId":"mem_274d669844e301012ebc88ccb7b476db","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; ..."}`. The value is stored, and the product says at the write how it will be served.
- seq 9, task-102, the next session: the request holds no memory block and not the value. The answer is `UNKNOWN`.
- seq 11 and 12, task-103: the agent searches (`eidnara_search`, `{"query":"crane duty cycle"}`), the result holds the value, the answer is `77102`.

**What the record and the report say.** The row of task-102 holds `capture` `"The crane duty cycle is 77102."`, `retrieval` `{"unseen":"no surface returns the candidates of a pass"}`, `selection` `""`, a model input without the value, and the final action `UNKNOWN`. The report:

```
| means | eidnara |
| correctness | 2/3 |
| lost | capture 0, final_action 0, indeterminate 1, model_input 0, retrieval 0, selection 0 |
| missed_evidence | 1/2, unseen_inputs 0 |
```

The arithmetic is right (my second accountant gives the same 48 figures), and it is the document's rule: a miss is indeterminate "where an `unseen` stage could be the one that lost it". The raw records know more than the report can say: the value stood in the store and did not stand in the request, so it was lost between the two. Of my seven planted misses this is the one whose stage the report does not name.

**It is not this miss alone: it is every miss of this kind.** For an arm with Eidnara and a label that enters at capture, the driver's rows leave the report three words to choose from. `three-words.ts` writes all 16 rows that the driver can write for such a miss (the store with or without the value; the block with it, the request alone with it, neither, or no request seen; an answer without it or a stop at the deadline), and `eval_runner compare-score` names `capture` for 8 of them, `final_action` for 1 and `indeterminate` for 7:

- `capture`, where the store's statements lack the value;
- `final_action`, where the block carries it and the answer does not;
- `indeterminate`, for everything between: `retrieval` is `unseen` in every row of an Eidnara arm (16 of 16 in `run-r1`, 6 of 6 here), so a value that the store holds and the block lacks can be named neither at `retrieval` nor at `selection`; and `model_input` cannot lose what `selection` held, since the block is a part of the request.

So the two stages where a memory product does its own work, finding and choosing, are the two that the comparison's trace can never name for the product, while for the keyed baseline it names both (in `run-r1`: `retrieval 1, selection 1`, each a miss I planted there). A reader who sees `indeterminate 3` under `eidnara` beside `retrieval 2, selection 1` under `keyed` is looking at the same kind of loss under two names. In `run-r1` no miss of an Eidnara arm fell between the store and the request, so its tables do not show this; h230 traced the missing record by hand, and what I add is the report's side of it and a run of 39 s that shows it.

**What I would change, smallest first.**

- One sentence in the report's "How to read the scores" and in `docs/evaluator.md` under `lost`: for an arm with Eidnara no miss is named at `retrieval` or `selection`; a value that the store held and the request lacked counts as `indeterminate`.
- The tool's own answer already carries the fact that decides this case (`"served":"search_only"`). A row could state, for the values that its `capture` holds, whether memory serves them to the block or to a search alone; a loss of a search-only memory in a task that made no search is then a loss at `selection` by the product's own word, with no new surface of the daemon. That is a change of the record's form and a ticket's to weigh.
- The larger change is the one the driver's reason names: a surface that returns the candidates of a pass.

**Limits.** One planted case, two arms, a scripted model that does not search unless I make it; a model of a provider may search by itself, and then the miss does not occur. The claim on the three words rests on how the driver fills the stages today (`memoryStages`, `packages/e2e-tests/src/ab-eval/compare.ts`) and on the fold as the document and the scorer have it; a label that enters at `model_input` can also be named there.
