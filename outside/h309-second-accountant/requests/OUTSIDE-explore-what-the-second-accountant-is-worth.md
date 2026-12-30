OUTSIDE explore: what a standing second accountant would be worth: of 20 defects planted in the scorer the crate's own tests see 20, so it earns no test of its own

## What I need

Nothing. This is an outside seat's finding for the lead: an idea measured, and the measurement says to add nothing.

## What I have

Seat outside-h309-system (explore, system), host x86_64, default branch at `4b1fc29ab`. The idea behind the bet was double entry: a second computation of the comparison's report that shares no line with the scorer and must agree with it (`accountant.ts`, written from `docs/evaluator.md` alone; `OUTSIDE-explore-table-1.md` and `-table-2.md`). It agrees in every cell. That leaves the question an idea has to answer before it becomes a ticket: would a second accountant, kept as a check, see a defect of the scorer that the repository's tests let through?

**The measurement.** After `accountant.ts` stood on the remote I read the scorer (`crates/eval-core/src/compare.rs`, `compare_report.rs`, `stale.rs`) and planted 20 defects, each one changed place, each a wrong implementation that a quick reading of the document could give (`mutants.ts`). For each: `cargo test -p eval-core --locked --no-fail-fast` (448 tests pass on the clean tree), then the scorer and the report rebuilt with the defect and laid beside the unchanged accountant on 60 generated seeds and on my whole run (`mutation-run.sh`). About 40 s a defect on this host.

| | what is wrong | the crate's tests that fail, of 448 | second accountant: seeds apart, of 60 | cells apart on my whole run |
| --- | --- | --- | --- | --- |
| M01 | a task that a budget stopped is correct where its row holds the current value | 3 | 43 | 0 |
| M02 | stale answers are counted over all tasks | 6 | 51 | 17 |
| M03 | an answer that names the current value beside a replaced one is stale | 2 | 43 | 0 |
| M04 | a task with repeated calls counts one duplicate however many it made | 2 | 59 | 0 |
| M05 | an unseen input is counted only where the task was not correct | 1 | 28 | 0 |
| M06 | the stages ahead of the label's entry are observed too | 1 | 5 | 0 |
| M07 | a miss with no replaced value and an unseen final action is counted under `replaced_entered` | 3 | 29 | 4 |
| M08 | tokens written to the cache are left out of `tokens_in` | 5 | 60 | 0 |
| M09 | a token figure that never arrived makes no lower bound | 12 | 59 | 5 |
| M10 | the product's calls are counted among the harness's | 10 | 59 | 4 |
| M11 | `product_calls` is the greatest count of a row, not the sum | 9 | 45 | 4 |
| M12 | an upkeep of `none` has an `upkeep_tokens` figure | 5 | 59 | 9 |
| M13 | a bound on missed evidence ignores the range that unseen inputs leave | 1 | 0 (38 of 600) | 0 |
| M14 | a median that is a lower bound alone is judged as a point | 1 | 7 | 0 |
| M15 | a figure equal to an `at_most` bound does not keep it | 6 | 7 | 3 |
| M16 | a bound covers the cells of both ages | 10 | 42 | 0 |
| M17 | an underscore is no part of a word | 1 | 51 | 0 |
| M18 | a value is carried behind a word character | 1 | 56 | 0 |
| M19 | a miss that no stage can be named for is counted at the final action | 4 | 58 | 6 |
| M20 | the report's `calls_missing_a_figure` overlooks a cache figure that never arrived | 1 | 57 | 0 |

| who looks | defects seen, of 20 |
| --- | --- |
| the crate's own tests | 20 |
| the second accountant on generated runs | 19 within 60 seeds, 20 within 600 |
| the second accountant on one whole scripted run (mine, with a miss planted at every stage) | 8 |
| the stored outputs of the repository's invented run (the test `both_outputs_of_the_invented_run_are_the_stored_ones`) | 7 |

The full table with the names of the failing test files stands on the branch `eid-outside/eid-1/outside-h309-system` in `outside/h309-second-accountant/run-r1/tables/mutation.tsv`; `mutants.ts` and `mutation-run.sh` make it again.

**What I conclude.** The scorer's tests need nothing from this idea: every planted defect fails at least one of them, and seven fail exactly one. A second accountant kept as a test would add a second implementation to maintain and, on this sample, no defect seen that is not seen already. I would not make it a ticket. A whole scripted run, which is what a person has in hand, sees 8 of 20; the generated runs see what the unit tests see.

What the second accountant did give is the other direction, which no test of the repository takes: it holds the document against the code. The tests take their expected values from cases written beside the code; none reads `docs/evaluator.md`. That the document is enough to write the scorer again, and the seven places where it is not (`OUTSIDE-explore-table-2.md`, the last table), is what I would keep from the bet, as edits to the document and not as a program.

**Three things the planting showed beside the count.**

- M17 and M18, the two defects in the whole-word rule, fail one test each and it is a test of another suite (`tests/stale.rs`, `the_grader_applies_the_knowledge_update_rule_without_a_model`). No test of the comparison holds the rule's boundary ("`v1.1.1` carries `1.1` at its end and not behind the `v`" stands in the document and in no test of `compare_scores.rs`). Today the two suites share one function (`stale.rs` `carries`), so the hold is real; it is one test deep.
- The report step already recomputes the five cost scores from the records and refuses a scores file that parts from them (`of_one_run`, `compare_report.rs:275-288`): under M01 it refused the scores of 8 of 60 seeds and under M12 of 59. It calls the scorer's own functions, so it guards against a scores file of another run and not against a wrong function; the document's sentence on the report ("from the run's directory and its scores alone") does not say that it refuses on this ground.
- M13 shows where my generator is thin: it draws a bound's value without looking at the figures, so a bound seldom falls between the two ends of a range. Sixty seeds missed the defect and 600 saw it on 38.

**Limits.** Twenty defects of my own choosing, planted after I had read the source, one place each; no tool drew them (cargo-mutants is not on this host), so the count says nothing about defects of a kind I did not think of. The end-to-end test `compare-scripted` (about 25 minutes) was not run against them. The generated runs are those of `fuzz.ts` as it stands on the branch.
