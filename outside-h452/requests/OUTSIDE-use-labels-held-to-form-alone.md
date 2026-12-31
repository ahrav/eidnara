OUTSIDE use: a labels file is held to its form alone: 8 slips of what it says was right are scored and reported at status 0, and the report's denominators are the labels' own

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h452 (use, ergonomics; statement O6.1), default branch at `0c8b9e4804`, host x86_64, 31 December 2026. This is the labels' half of the finding `OUTSIDE-use-pair-held-by-no-command`; the runs are of the same kit.

**What I saw.** No command writes a labels file but through `splitPair`, which tests alone call, so an author who brings tasks of their own writes it by hand from the table in `docs/evaluator.md`. The scoring step holds a labels file to its form, to the tasks of the records and to the `abstain` word. It holds it to nothing that the workflow's projects say, since it reads no workflow (specification #2027, row 5: "scoring reads no workflow file"), and the command that reads the workflow opens no label. So no step sees both files.

**The run that shows it.** The records are those of my base pair (5 tasks, `none` 2/5 and `keyed` 5/5 at both ages; `bash outside-h452/slips.sh`). Each slip is one change to `labels.json` that keeps its form. All 8: `--plan` as the base, the trial at status 0, `compare-score` at status 0, a report written, no line of any step.

| Slip | What the report then says (base: `none` 2/5, `keyed` 5/5; `stale_answers` 0/1 fresh, 0/3 aged; `missed_evidence` 3/4 and 0/4) |
| --- | --- |
| L01 the labels leave out 40212, which the aged project settled first for the port | `stale_answers` 0/2 for the aged cell in the place of 0/3: one task less can ever be counted as stale, and no line |
| L02 the labels require 40212 for the port and list 41877 as replaced in the aged project | `keyed` 4/5 at both ages. Fresh: `missed_evidence` 1/4, `lost: capture 1`. Aged: `stale_answers` 1/3, `lost: final_action 1`: the answer 41877, which both projects end on, is counted as a stale answer |
| L03 `entry` is `model_input` for the port, whose evidence lies in an earlier session | the figures as the base; the miss of `none` moves from `lost: capture 3` to `capture 2, model_input 1` |
| L04 the labels require `eu-west-7` for the region, which neither project settles | every means one task worse (`none` 1/5, `keyed` 4/5), `missed_evidence` 4/5 and 1/5, `lost: model_input 1` for both means at both ages |
| L05 the labels state `null` for the port, which both projects settle | `none` 3/5 (its abstention now counts as right), `keyed` 4/5 (its right answer counts as wrong and stands in no `lost` count, since the task has no required value) |
| L06 the labels list 40212 as replaced in the fresh project, which never states it | `stale_answers` 0/2 for the fresh cell in the place of 0/1 |
| L07 the labels of `port` and `owner` stand under each other's task | `keyed` 3/5 at both ages, `missed_evidence` 1/4, `lost: retrieval 2` |
| L08 the stratum of every task is `h452/anything` | nothing differs; `docs/evaluator.md` says so: "which no reader checks and no score is split by" |

Three things in it. (1) A denominator of `stale_answers` and of `missed_evidence` is a count of the labels' members, so a labels file that says less makes a smaller denominator and no line (L01, L05, L06); with slip P09 of the other finding (the ages swapped) the cell `aged` reads `stale_answers 0/3` over a project that replaced one value. (2) A wrong label reads as a means' miss at a named stage (`lost: capture 1`, `final_action 1`, `retrieval 2`, `model_input 1`): the stage ledger folds from the label, so it gives a wrong label a place in the product. (3) In L04 every means loses the same task at both ages, and in L07 `keyed` loses the same two at both ages. A miss that is equal across the ages and the means is the one pattern here that a reader of the report could take for a fault of the labels; nothing prints it.

**Where it stands.** `crates/eval-core/src/compare.rs` (`parse_comparison_labels`, `quality_scores`); `crates/daemon/examples/eval_runner/compare.rs` (the step); `packages/e2e-tests/scripts/eval-compare.ts` (`run`: "It opens them behind the last arm and this command never does").

**What it costs.** The comparison's four scores of quality are as right as a file that one person wrote by hand and that no program reads beside the workflow. For a generated pair the labels come out of `splitPair` with the workflow; for any other they are an author's word.

**What I would change.** (1) The check of the request `OUTSIDE-use-pair-check-prototype` reads the workflow and the labels together ahead of a run, and names L02, L03, L04 and L06 by the task and the age; L01, L05 and L07 need the facts, which a file of this form does not hold, and L08 a decision on whether a stratum is of the nine kinds and three scopes or free. (2) Print in the report, for each cell, the tasks whose required value no record of the cell holds in any stage: an answer key that no arm ever saw is a fault of the key or of every means, and either is worth a line (L04; L02 in the fresh cell). (3) Say in the report's "How to read the scores" that the denominators of `stale_answers` and `missed_evidence` count the labels' members.

**Limits.** One host, each state once, a scripted reader, two means; eight slips of my own choosing. Evidence: branch `eid-outside/eid-1/outside-h452-ergonomics`, `outside-h452/results/L0*/`; the same under `~/research/outside/h452/results/`.
