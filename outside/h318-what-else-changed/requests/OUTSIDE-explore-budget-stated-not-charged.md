OUTSIDE explore: the budget is stated and not charged, and an arm that lived under another window states the cell's

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h318 (explore, system), host x86_64, default branch at `b21f05bf5` with the seat's recorder (`eid-outside/eid-1/outside-h318-system`). OpenCode 1.19.6 under an invented name, scripted model, made-up workflow of six tasks. A head's `fixed.budget` holds `task_budgets` (`max_model_calls`, `max_tool_calls`, `max_tokens_in`, `max_tokens_out`, `hard_deadline_ms`, `max_no_progress_iterations`) and `context_window_tokens`, and `cell_agreement` refuses two heads whose budgets differ. Four runs show what the budget holds.

**1. A budget that an arm overspends on every task (`p3a`).** Stated `max_model_calls: 1` for the run; the means `keyed` makes two calls a task (a search, then the answer):

```
H318_MEANS=none,keyed H318_MAX_MODEL_CALLS=1 PATH=/opt/node/line-24/bin:$PATH \
  bun outside/h318-what-else-changed/run.ts /data/tsw/tmp/h318.XT9z/p3a
{"ended":"the run","arms":4,"ms":61780,"requests":118,"existed":true}
```

Head of `fresh, keyed`: `"task_budgets":{"max_model_calls":1,"max_tool_calls":8,...}`. Its first row: `{"task":"task-interval","censored":null,"n_model_calls":2,"owners":["harness","harness"],"tool_calls":1}`. All twelve task rows of `keyed` (six fresh, six aged) hold two harness calls under a stated budget of one, `censored` is null in each, the run ended at status 0, `compare-score` agreed both cells, and the report prints `max_model_calls 1` in "What the run was" and `model_calls 12` under `keyed` with no word between them. `keyed` scored 5/6 against 3/6 for `none`, which kept the budget: the comparison's own statement, budget held fixed, is false for this pair of rows and no file says so. The code says it in a comment (`GivenInputs.budget` in `compare.ts`: "the driver stops a turn by none of the others"); `docs/evaluator.md` does not, and its section "Censored outcomes" reads as though the six budgets censor.

**2. One arm under half the window (`p2b`).** The run states 180,000; the seat's plant gave the arm `fresh, none` 90,000 (`context.model.contextTokens` ahead of the arm's making). That arm's own `home/config/opencode.json` holds `"limit":{"context":90000,"output":4096}` and the other arm's `"context":180000`; both heads state `context_window_tokens` 180000. Not refused, no word in the report, all scores equal to the unplanted run (the requests are about 14,000 tokens, so neither window binds).

**3. One arm under half a window that binds for the product (`p2c` against `r4`).** Stated 60,000; the arm `fresh, eidnara_off` was given 30,000. The plugin's log of that arm reads `totalInputTokens=21572 percentage=83.3%` where the unplanted arm's reads 12 percent, and two requests of the caller `history_summarizer` came to the arm's closure gateway that no other arm of either run made. Scores: equal (3/6; `upkeep_tokens` 0 in both, since a product call behind a turn of history stands in no row). So one row lived product work that its twin did not, under a head that states the cell's budget, and the cost of that work is in no figure.

**4. One arm under a window that its history does not fit (`p2a`).** Stated 36,600 (run `r3` lived whole under it); the arm `fresh, none` was given 18,300. The run ended at the arm's second turn of history: `{"ended":"refused","error":"Error: the arm h318-invented-opencode-fresh-none: Error: history turn 0:1 left its script"}`. The driver refused here by a side effect (the harness compacted, so its request was not the script's), and the sentence names no window.

**What I would change.** Two small things. (a) Charge what is stated: `crates/eval-core/src/campaign.rs` already holds `TaskBudgets::exhausted(&TaskUsage)`, which names the first budget that a usage has reached. The driver can hold each row's harness calls, tool calls and tokens against the head's budgets and write the reason into `censored`, which the record's form takes and the scores already count as not correct; or, where censoring behind the fact is not wanted, the scoring step can count the rows past a budget and the report can print the count beside the budget. (b) State what the arm was given: the head's `context_window_tokens` should come from the arm's own `ArmContext.model`, which the driver passes to the harness and to the gateway, and not from the run's inputs, so that `cell_agreement` sees an arm that lived under another window. A prototype of the first form of (a) stands on the seat's branch, commit `8f074a2fa`: `pastBudget` in `compare.ts` names the first of `max_model_calls`, `max_tool_calls`, `max_tokens_in`, `max_tokens_out` that the harness's own calls of a task passed (a budget that is reached and not passed censors nothing; the product's calls count against none), and `taskRow` writes it into `censored`; two tests with rows written by hand; one sentence in the row table of `docs/evaluator.md`. The same inputs as `p3a` with it (run `q3a`): each row of `keyed` reads `"censored":"max_model_calls"` with its answer and its time, `keyed` scores 0/6 with `latency` `censored 6, n 6` in both projects, and `none` reads 3/6 as before. `max_no_progress_iterations` stays uncharged: the driver sees no iteration. I did not prototype (b): in the driver as it stands the arm's window can differ from the run's through a change of the code alone, as the seat's plant was.

Limits: each run once; OpenCode alone; the scripted model answers whatever `maxTokens` a request states, so an output budget cannot bind under it and I planted none.
