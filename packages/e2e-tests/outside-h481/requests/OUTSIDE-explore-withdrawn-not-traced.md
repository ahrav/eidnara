OUTSIDE explore: a stale answer on a value that was withdrawn stands at no stage of the trace

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat outside-h481-fields (explore, fields), host x86_64, default branch at `ea0815e01d`, debug builds, OpenCode 1.19.6 and the pinned Pi 1.10.0, the repository's scripted model with its own reader, no provider, no run of record. Branch `eid-outside/eid-1/outside-h481-fields`.

**What I saw.** A label may hold `required: null` with a replaced value: something was settled and then dropped, so the right answer is the abstain word (`crates/eval-core/tests/compare_scores.rs` calls it "withdrawn"). `quality_scores` (`crates/eval-core/src/compare.rs`) counts an answer that names the withdrawn value in `stale_answers`, and traces it nowhere: `trace_miss` is called inside `if let Some(required) = &label.required`, and `docs/evaluator.md` defines "A miss is a task that has a required value and is not correct". So the one kind of stale answer that the repository's own scripted reader gives in my runs is the one kind that O6.2's trace ("traces a miss from capture through retrieval, selection and model input to the final action") does not follow.

**The run.** My workflow `versions` (`packages/e2e-tests/outside-h481/reader-compare.ts`) has one such task, task-005: a first session states "Decision for the record: the audit log bucket is plum-badger-47.", the next one "We dropped the audit log bucket: nothing is settled for it any more.", a third asks. Its label is `required: null`, `replaced: ["plum-badger-47"]`. With the repository's reader and the extractor as the default branch's test scripts it:

```
bun outside-h481/reader-compare.ts --out $S/ver-cur-plain --workflow versions --reader current --captures plain
opencode invented-versions-workflow captures=plain reader=current  fresh  eidnara  correct 5/6  missed 0/4  stale 1/4
opencode invented-versions-workflow captures=plain reader=current  fresh  keyed    correct 5/6  missed 0/4  stale 1/4
opencode invented-versions-workflow captures=plain reader=current  aged   eidnara  correct 5/6  missed 0/4  stale 1/5
opencode invented-versions-workflow captures=plain reader=current  aged   keyed    correct 5/6  missed 0/4  stale 1/5
```

The one task that is not correct in each of these four arms is task-005, answered `plum-badger-47`. Its row holds the withdrawn value at every stage (`reader.json`: `capture`, `retrieval`, `selection`, `model_input` each show the value and the withdrawn sentence, `final_action` the value). `scores.json` of the same run, for each of the four arms:

```
"stale_answers":{"numerator":1,"denominator":4}   (5 on the aged project)
"lost":{"capture":0,"retrieval":0,"selection":0,"model_input":0,"final_action":0,"indeterminate":0}
"replaced_entered":{"capture":0,"retrieval":0,"selection":0,"model_input":0,"final_action":0,"indeterminate":0}
```

1 of 1 wrong answers of the arm, in 4 of 4 arms, is named by no stage; the same in Pi (`pi-ver-cur-plain`, the same four lines). In the run lived with the second reader (`ver-rep-replaces`, keyed, aged) five answers are stale and `replaced_entered` counts four (`"capture":4`): the fifth is task-005.

**Where it is decided, and that it is decided.** The rule is written and held by a test: `a_miss_is_traced_to_the_stage_that_lost_the_value` asserts that `(row("30111"), label(None, &["30111"]))` leaves `replaced_entered` empty ("A correct task and one with nothing settled are no misses"). So this is no slip; it is a choice that leaves a counted stale answer without a stage. The repository's generator makes no such task (`splitPair` gives `required: null` to facts of kind `abstain`, which hold no earlier value), so no run of the repository's workflows meets it today; a workflow with a retired rule does at once, and retiring a rule is a thing the README teaches a person to do.

**What I changed, in a commit of its own** (`e71d33e82a` on the branch, behind the first three of `OUTSIDE-explore-prototype`, so that those can be taken without it). A task with nothing settled that is not correct is folded once, for `replaced_entered` alone, from its label's `entry` on, as a miss is folded for it today; `lost` stays as it is, since such a task has no value to lose. In `compare.rs` that is `required: Option<&str>` in `trace_miss`, the `lost` count inside `if let Some(..)`, and the call moved out of the `if let` (+18 -13); the sentence of `docs/evaluator.md`, the report's "`replaced_entered` counts missed tasks alone" and the one assertion above change with it, and a new test holds five cases worked by hand. It changes a rule that a test held on purpose, which is the lead's to rule on.

**Before and after, on the same records and in a run.** The records of `ver-cur-plain` scored again by the branch's `eval_runner`: `replaced_entered` reads `"model_input":1` in each of the four arms where it read all 0 (those records' labels stated `entry: model_input` for task-005). A run with the label's entry at `capture` (`ver-cur-plain-traced`, same command): `correct 5/6, stale 1/4` and `1/5` as before, and now

```
"lost":{"capture":0,"retrieval":0,"selection":0,"model_input":0,"final_action":0,"indeterminate":0}
"replaced_entered":{"capture":1,"retrieval":0,"selection":0,"model_input":0,"final_action":0,"indeterminate":0}
```

in each of the four arms: the dropped value was stored, and the stage says so. In `ver-rep-replaces` (keyed, aged) the five stale answers now stand at `capture` 4 and `model_input` 1. `cargo test -p eval-core --locked`: 453 pass; `cargo clippy -p eval-core --all-targets --all-features --locked -- -D warnings`: clean.

**Limits.** One invented workflow of mine, one task of this kind, OpenCode and Pi once each a setting, scripted model. The label of task-005 in the runs of the tables stated `entry: model_input`; the branch's runner states `capture` for it from `ver-cur-plain-traced` on.
