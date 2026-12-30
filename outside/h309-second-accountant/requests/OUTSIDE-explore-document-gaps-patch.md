OUTSIDE explore: the seven places where the evaluator's document did not decide, as a patch of 25 lines

## What I need

Nothing. This is an outside seat's finding for the lead. It turns the last table of `OUTSIDE-explore-table-2.md` into the edit that I would make.

## What I have

Seat outside-h309-system (explore, system), host x86_64, default branch at `4b1fc29ab`. I wrote the comparison's scorer a second time from `docs/evaluator.md` alone and laid it beside `eval_runner compare-score` and `compare-report` on 1,061,800 generated figures (seeds 1 to 4000 of `fuzz.ts` as it stands on my branch) and two whole runs: no cell differs. The document is enough to write the scorer again, but for seven places where I had to guess. For each I tried the other reading and counted the generated seeds, of 300, on which it parts from the scorer; that is how I know what the scorer does there without having taken it from the source.

| place in "Comparison of memory means" | the document today | what the scorer does | the other reading parts on |
| --- | --- | --- | --- |
| the key of a tool call | "the lower-hex SHA-256 digest of the name and the canonical arguments" | the canonical JSON of the list of the name, as the request offers the tool, and the arguments | all 20 keys of a run |
| the reasons that end a task | "the timeout or one of the six per-task budgets" | the word is `timeout`; `Timeout`, `time_out`, `deadline` are refused | the first guess held |
| what stands at a stage under each means | the five names | the driver's choice (`memoryStages`, `packages/e2e-tests/src/ab-eval/compare.ts`) | 16 stage readings of a run, no figure |
| a value whose own edge is no word character | one example, with digits at both edges | no word character may stand beside the value, whatever its own edge: `x+5` does not carry `+5` | 144 of 300 seeds |
| several replaced values that reached the final action | "the stage at which a replaced value ... entered" | the earliest stage; indeterminate where one of them is open | 8, 18 and 28 of 300 (the earliest decided; the label's first; the latest) |
| a threshold's `value` | "a `Ratio` in lowest terms" | a numerator below zero is taken (a difference can be below zero); each part is at most 2^53 - 1; `2/4` and a denominator below zero are refused | by hand: `-3/2` taken, `1/9007199254740992` refused |
| the report's row `calls_missing_a_figure`, and its refusal of scores that are not of the record | neither is in the document | counts, for each owner, the calls of which one of the four token figures never arrived; refuses scores whose cost figures part from the record's | 295 of 300 seeds (a count of calls lacking tokens in or out alone); the refusal showed under two planted defects |

**The patch.** Commit `08e4220e5` on the branch `eid-outside/eid-1/outside-h309-system` (25 lines added, 6 changed, `docs/evaluator.md` alone), and as a file `~/research/outside/h309/0001-say-in-the-evaluators-document-what-a-second-implementer-had-to-guess.patch`. It opens no pull request. What it says, in the document's own voice:

- `censored`: "The `CensorReason` that ended the task, `timeout` or a budget by its name, or null."
- `tool_calls`: "For each call its `name`, as the request offers the tool, and its `key`: the lower-hex SHA-256 digest of the canonical JSON of the list of that name and the arguments, as `["keyed_search",{"query":"the words"}]`."
- A paragraph behind the table of a row: what stands at each stage under `none`, under `keyed`, and under `eidnara` and `eidnara_off`.
- `value`: "a whole `numerator`, which can be below zero as a difference can, and a `denominator` above zero, each at most 2^53 - 1 in size."
- The whole-word rule: "The value's own first and last character do not count: `x+5` does not carry `+5`."
- `replaced_entered`: "Of several replaced values that reached the final action, the earliest stage of entry is counted, and the miss is `indeterminate` where the entry of one of them is open."
- The report: its row `calls_missing_a_figure`, and that it refuses, by the arm, scores that cannot be those of the arm's record.

**Why it is worth the 25 lines.** No test of the repository reads the document: the scorer's tests take their values from cases beside the code, and they hold the code well (20 of 20 planted defects seen, `OUTSIDE-explore-what-the-second-accountant-is-worth.md`). The document is what a second team, a reviewer of a run of record, or the next ticket reads. With these seven places said, the document and the scorer agree on every figure that my generator can draw.

**Limits.** The seven are the places where I guessed; a place where my guess and the scorer agree by luck and my generator draws no case would not show. The paragraph on the stages is read from the driver's source and from the records of two runs with OpenCode; I did not run a Pi arm. Two smaller things I left out of the patch: the sort of a stopped attempt "after a completed one of equal duration" changes no figure (0 of 300 seeds), and the report's document does not say which readings of a row have no file behind them (`OUTSIDE-explore-no-raw-record.md`).
