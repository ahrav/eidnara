OUTSIDE explore: the stage retrieval of an Eidnara arm has a reading in the read the driver already takes; 14 lines make the report name a loss between the store and the request

## What I need

Nothing. This is an outside seat's finding for the lead, with a prototype. It closes, on two planted misses, what `OUTSIDE-explore-stage-the-report-cannot-name.md` showed open.

## What I have

Seat outside-h309-system (explore, system), host x86_64, default branch at `4b1fc29ab`, branch `eid-outside/eid-1/outside-h309-system`.

**What I saw.** The driver writes `retrieval` of an arm with Eidnara as `unseen`, with the reason "no surface returns the candidates of a pass". The read that it takes for `capture` (`storedStatements`, `packages/e2e-tests/src/standing-rules.ts:111`, a `kernel.read` of the explicit-search surface) returns more than the texts: each statement comes with whether memory serves it to a block (`visible`) or to a search alone (`labeled`). The driver joins the texts and drops that word. I kept the read as it came (`results/<arm>/captures.jsonl`):

```
{"turn":"1:1","statements":[["The crane duty cycle is 77102.","labeled"]]}        (run-r7: a fact that the agent wrote with eidnara_memory)
8 readings of the aged arm of the whole workflow, each: 10 statements, all "visible"  (run-r8: the user's own statements, taken by the extractor)
```

So the candidates that memory holds for a block are in the driver's hand at every task, and what the product's search returned stands in the request.

**The prototype.** Commit `4dd04c36f` on my branch (14 lines added, 7 changed in `compare.ts`; as a file `~/research/outside/h309/0004-...patch`), on top of `3edee8809` (`OUTSIDE-explore-search-results-are-selected.md`): for an arm with Eidnara, `retrieval` is the statements that memory serves to a block and the results of `eidnara_search` in the request; `selection` is the block and those results; `capture` stays every stored statement. The driver's unit tests pass (12), `tsc` and `biome` are clean on the file.

**The measurement.** The run of `run-memory-tool.ts` (41 s, the means `eidnara`, both ages): the agent writes a fact with `eidnara_memory` in one session; the next session asks for it without a search (task-102), behind a search (task-103), and behind a search whose result the answer passes over (task-104). The row `lost` of the report, for each arm of both ages alike:

| the driver | task-102: stored for a search alone, not searched for | task-104: found by the search, passed over | the report's row `lost` |
| --- | --- | --- | --- |
| the tip's stages (`run-r4`) | indeterminate | indeterminate | `indeterminate 2` |
| with the search's results selected (`run-r5`, commit `3edee8809`) | indeterminate | final_action | `final_action 1, indeterminate 1` |
| with a reading for retrieval too (`run-r7`, commit `4dd04c36f`) | retrieval | final_action | `final_action 1, retrieval 1` |

`correctness` (2/4), `missed_evidence` (1/3), `calls`, `tokens` and the stores' sizes are equal in the three runs; the clocks (`latency`, and `processor_ms` by 10 ms in one arm) part from run to run. Both stages are what the raw records say: the tool's own answer to the write reads `"served":"search_only"`, the request of task-102 holds no block and no search, and the request of task-104 holds the value in the search's result.

The whole workflow of my first run, lived a third time with the three prototypes (`run-r8`, 225 s): every score but the clocks and the sizes is that of `run-r1` figure for figure (the four quality scores, `lost`, `replaced_entered`, `calls`, `tokens`, `upkeep_tokens` and the 18 verdicts), and the second accountant agrees with the scorer in all 193 figures. The change moved one thing there: `retrieval` is seen in all 32 rows of the four arms with the daemon.

With the two changes the eight misses that I planted are each named at the stage that the raw records show, but for the task that a deadline stopped, which the document counts as indeterminate on purpose.

**Why I would take it.** The source's statement for this score is that a miss is traced from capture to the final action. At the tip, the trace of the product's own arm has three words (capture, final action, indeterminate), and the two stages where a memory product does its work are the ones it cannot say. The reading that names them is already taken at every task and costs no surface of the daemon, no call and no time.

**What it leaves open, said plainly.** `visible` says that memory serves a statement to a block; it does not say that a pass ranked it for this request. A statement that is visible and that the block lacks is then a loss at `selection`, which is the honest name while no surface returns a pass's candidates. A search result that holds text of a session's summary can carry a value that the store's statements lack; the fold then names `capture`, as it does today. And the form's sentence on `retrieval` in `docs/evaluator.md` would have to say what the stage holds under this means (my patch of the document, `08e4220e5`, says what the tip does and would change with this).

**Limits.** Two planted misses in two arms and one whole workflow, a scripted model, OpenCode alone. I did not run the end-to-end test `compare-scripted` with the changes; it expects `retrieval` of an Eidnara row to have the property `unseen` (`expect(eidnara?.stages.retrieval).toHaveProperty("unseen")`), so that line would change with the prototype.
