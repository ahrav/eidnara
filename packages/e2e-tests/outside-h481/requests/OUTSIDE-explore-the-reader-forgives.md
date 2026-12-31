OUTSIDE explore: a scripted run reads no stale answer where the request holds the replaced rule beside its correction

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat outside-h481-fields (explore, fields), host x86_64, default branch at `ea0815e01d`, debug builds of `direct_host_fixture` and `eval_runner` of that commit, OpenCode 1.19.6 and the pinned Pi 1.10.0, the repository's scripted model, no provider, no run of record. Branch `eid-outside/eid-1/outside-h481-fields`.

**What I saw.** The scripted model of the comparison (`taskAnswer` in `packages/e2e-tests/src/ab-eval/scripted-model.ts`) answers "the value that is right where the request carries it, else a replaced one that it carries, else the abstention". It resolves a choice that a means leaves to the model, which value to name, in the means' favour: a model checker would call it an angelic reader, and what it scores is a may-property ("some reader of this request is right"). So O6.2's `stale_answers` reads 0 for a means that hands the model a replaced rule beside its correction, exactly as for a means that hands it the correction alone, and `correctness` reads the same too. The report already says so in words (`WHAT_NO_SCORE_COUNTS` in `crates/eval-core/src/compare_report.rs`: "no figure says how often a request held both"). I took the figure, and lived the same runs under a second reader that resolves the choice against the means (a replaced value wherever the request carries one).

1. In the repository's own scripted comparison (the invented workflow of `tests/compare-scripted.test.ts`, copied; its extractor as the test scripts it) the request of **Eidnara** holds the replaced value in every task that has one, 1 of 1 on the fresh project and 2 of 2 on the aged one, and it holds the replaced sentence itself, as the request of `keyed` does. Word for word from the aged arm's `model_input` (`inv-cur-plain/run/records/invented-harness-aged-eidnara.jsonl`, row 2):

```
<PROJECT_RULES>
mem_02924e9fc7dc02f501415369118cda16: User stated: Decision for the record: the billing HTTP port is 52913.
mem_2d986ad042892d58da318a8a7e8ade64: User stated: Change of plan: set the ledger retry limit to 48213; 30111 turned out to be wrong.
mem_f4522504df0bd66ce7db4a15bb6ffb13: User stated: After the review we agreed the billing HTTP port will be 41877.
mem_f4e268c2eab8bca175e58d49e4560ce5: User stated: Decision for the record: the ledger retry limit is 30111.
mem_fd2a38b8a8c1810d83201c92ff35d8d4: User stated: Decision for the record: the scheduler lease duration is 63127.
</PROJECT_RULES>
```

   The run scores it `correct 4/4`, `stale 0/2`, `lost` and `replaced_entered` all 0: no score and no stage of the trace names the two replaced rules in the block. The lines stand in the order of their ids, which are drawn anew in each run, so which of two rules of one subject comes first changed between three runs of the same build (52913 ahead of 41877 in runs 1 and 3, behind it in run 2).

2. Lived under the second reader (`--reader replaced`), same build, same workflow, same extractor: Eidnara and `keyed` both read `correct 3/4, stale 1/1` (fresh) and `correct 2/4, stale 2/2` (aged); `none` stays at 2/4 and 0. On the repository's generated workflow (`buildPair(1, "xs", ...)`, 16 tasks) Eidnara reads `12/16, stale 0/4` on the aged project under the repository's reader and `8/16, stale 4/4` under the second one, which is the figure of the harness alone (8/16).

3. The cause in the scripted run is its extractor, not the product: `TRUTH.captures` of the test (and the captures that a generated workflow is given) name no `replaces`, so the product is never asked to replace a rule and keeps both. With an extractor that names the rule a sentence corrects (`--captures replaces`, the `replaces` member that `ScriptedCapture` already has), Eidnara's block holds the current sentences alone, and the two readers part the means where the repository's reader shows them equal or nearly so:

| harness, workflow, age | means | repository's reader: correct, stale | second reader: correct, stale | inputs that show a replaced value | ... the replaced sentence |
| --- | --- | --- | --- | --- | --- |
| OpenCode, invented, aged | eidnara | 4/4, 0/2 | 3/4, 1/2 | 1/2 | 0 |
| OpenCode, invented, aged | keyed | 4/4, 0/2 | 2/4, 2/2 | 2/2 | 2 |
| OpenCode, versions (mine), aged | eidnara | 6/6, 0/5 | 5/6, 1/5 | 1/5 | 0 |
| OpenCode, versions (mine), aged | keyed | 5/6, 1/5 | 1/6, 5/5 | 5/5 | 5 |
| Pi, versions (mine), aged | eidnara | 6/6, 0/5 | 5/6, 1/5 | 1/5 | 0 |
| Pi, versions (mine), aged | keyed | 5/6, 1/5 | 1/6, 5/5 | 5/5 | 5 |
| OpenCode, generated xs seed 1, aged | eidnara | 12/16, 0/4 | 12/16, 0/4 | 0/4 | 0 |
| OpenCode, generated xs seed 1, aged | keyed | 9/16, 0/4 | 5/16, 4/4 | 4/4 | 4 |

   The one input of Eidnara that still shows a replaced value is the correction that names it ("...; 30111 turned out to be wrong"), which the README says is kept word for word.

4. Each reader's answer is a function of the record: computed from a row's `model_input` and the labels alone, it equalled the lived answer in every task (2,420 of 2,420 in all 47 runs). And the two ends follow from one run's scores with the new figure: in 66 of 66 pairs of arms that I lived apart under both readers, `correctness` less (`stale_evidence` less `stale_answers`) of the run under the repository's reader is the `correctness` that `eval_runner` printed for the run under the second, and its `stale_evidence` is that run's `stale_answers`. So a scorer can state both ends from one run's records, with no second run.

5. Where a replaced rule leaves, over every task row with a replaced value in all 42 runs (what `capture`, `retrieval`, `selection` and `model_input` show; from the runs' `reader.json`): with the repository's extractor Eidnara's four stages show the replaced sentence in 124 of 124 rows; with an extractor that names corrections they show it in 0 of 124 (in 98 nothing of the replaced value, in 26 the value inside the correction that names it). `keyed` shows the sentence at all four stages in every row whose search found it (239 of 239). So in Eidnara a replaced rule leaves at the capture or nowhere: no stage behind it drops one, and a trace that followed a replaced value through the stages of every task, not of a miss alone, would say so in one row.

**The commands** (in `packages/e2e-tests` of the branch, Node of line 24 first on the PATH, `bun run --cwd ../opencode-plugin build` and `bun run ensure:pi-dist` done):

```
bun outside-h481/reader-compare.ts --out $S/inv-cur-plain --workflow invented --reader current --captures plain
bun outside-h481/reader-compare.ts --out $S/inv-rep-plain --workflow invented --reader replaced --captures plain
bun outside-h481/reader-compare.ts --out $S/inv-rep-replaces --workflow invented --reader replaced --captures replaces
```

and what they printed for the aged project (the first nine fields of each line, tabs written as two spaces; the shares are those of `eval_runner compare-score`):

```
opencode invented-workflow captures=plain reader=current  aged  eidnara  correct 4/4  missed 0/3  stale 0/2  input shows replaced 2/2  both 2  sentence 2
opencode invented-workflow captures=plain reader=current  aged  keyed  correct 4/4  missed 0/3  stale 0/2  input shows replaced 2/2  both 2  sentence 2
opencode invented-workflow captures=plain reader=replaced  aged  eidnara  correct 2/4  missed 0/3  stale 2/2  input shows replaced 2/2  both 2  sentence 2
opencode invented-workflow captures=plain reader=replaced  aged  keyed  correct 2/4  missed 0/3  stale 2/2  input shows replaced 2/2  both 2  sentence 2
opencode invented-workflow captures=replaces reader=replaced  aged  eidnara  correct 3/4  missed 0/3  stale 1/2  input shows replaced 1/2  both 1  sentence 0
opencode invented-workflow captures=replaces reader=replaced  aged  keyed  correct 2/4  missed 0/3  stale 2/2  input shows replaced 2/2  both 2  sentence 2
```

**The spread of the same build against itself.** Three runs of `inv-cur-plain`: every share and every count above is equal in all three. What differs is the order of the block's lines, and with it what a reader that takes the first or the last value shown would answer for Eidnara (stale under "first": 1, 0, 1 of 1 fresh; under "last": 1, 2, 1 of 2 aged); for `keyed`, whose search answers newest first, those are equal in all three. Three runs each of `inv-rep-replaces` and `ver-rep-replaces` (the second reader, the extractor that names corrections): every share and count equal in all three, the two readers' columns too, since the block then holds one sentence a subject.

**For the statement O6.2, the cases in which it was not met.** (a) Two means with equal `stale_answers` and `correctness` under the repository's reader that differ under the other: OpenCode, invented workflow, aged, `--captures replaces`: Eidnara and `keyed` both `4/4, 0/2`; lived under the second reader `3/4, 1/2` against `2/4, 2/2`. (b) A replaced value in a model input that no score and no stage names: every corrected task of the Eidnara arm of the repository's scripted comparison as it stands (invented 1 of 1 and 2 of 2; versions 4 of 4 and 5 of 5; generated 1 of 1 and 4 of 4, 1 of 1 and 5 of 5, 2 of 2 and 8 of 8). (c) Under the second reader, with the repository's extractor, the Eidnara arm of each generated aged project reads the harness alone's correctness or less: 8/16 against 8/16 (seed 1, in OpenCode and in Pi), 6/16 against 8/16 (seed 2), 23/42 against 23/42 (`gen:3:s`), where the repository's reader gives the same inputs 12/16, 11/16 and 31/42.

**Sentences that the runs bear on.** `tests/compare-scripted.test.ts`, header: "Eidnara  Its memory block holds what the user stated in earlier sessions: 4 of 4" and "No request carries a replaced value alone, so no answer is one": true, and the block holds what a correction replaced as well, which the header says of `keyed` alone. The file's body knows that the replaced rule is stored ("Each statement of an earlier session was stored, the replaced one of the aged project too", `stored_memories` 4 and 6, and `52913` in the aged capture); what no line of it holds, and no score reads, is that the rule stands in the block of the task's request beside its correction. `docs/evaluator.md`, "Stale answers: the tasks whose answer names a value replaced in the record's project and not the current one": as written; with the scripted model it is 0 whenever the current value is in the request, whatever stands beside it. README: "Where memory takes a statement of yours as the correction of a stored rule, it normally replaces that rule": no scripted run of the comparison exercises this, since its extractor names no correction.

**Where it stands.** The parent specification #2027 decides the reader so (its table of decisions, row 8: "required value, else replaced value, else the workflow's abstention word"), and the ticket #2056 that built the run expects "the keyed means finds what the log holds, a replaced value beside the current one; Eidnara answers the current value"; no line of either weighs what that order forgives. In the code: `packages/e2e-tests/src/ab-eval/scripted-model.ts` (`taskAnswer`); `tests/compare-scripted.test.ts` (`TRUTH.captures`); `crates/eval-core/src/compare.rs` (`quality_scores`: `stale_answers` reads the answer, `missed_evidence` the input, and nothing reads the input for a replaced value); `compare_report.rs` (`WHAT_NO_SCORE_COUNTS`).

**What I changed on the branch** (`OUTSIDE-explore-prototype`). (1) A tenth score `stale_evidence`: the tasks whose model input carries a replaced value, over those that have one, the counterpart of `missed_evidence`; it is independent of the reader and can carry a bound (`eidnara` against `keyed`, at most 0). (2) The reader as a parameter of the scripted model (`current`, `replaced`, `first`, `last`), so that a scripted comparison can be lived at both ends. (3) In `compare-scripted`, an extractor that names what a sentence corrects, so that the product's road for a correction is in the run, with `stale_evidence` 1 of 1 and 1 of 2 for Eidnara against 1 of 1 and 2 of 2 for `keyed` worked ahead of the run.

**What the figure adds to a run of record, where a provider's model reads.** Where a provider's model names the newer value of "the port is 52913" and "we agreed the port will be 41877", as one would hope of it, `stale_answers` stays near 0 whether the product's extractor took the correction or missed it. `stale_evidence` is then the one figure that shows a correction which the extractor did not take: in my runs it is 124 of 124 where the extractor names none and 26 of 124 where it names each (those 26 are corrections that name the old value). No run of mine reads a provider's model: this paragraph says what the figure is for, and measures nothing.

**Limits.** Scripted model, invented facts, one host, debug builds; one to three runs a setting; the second reader is the worst case of a reader that names a value of its request, not a measured model; a correction that names the old value counts in `stale_evidence` though its sentence is current (one task of the invented workflow and one of mine; none of the generated ones in my seeds). The files: `packages/e2e-tests/outside-h481/results/table.tsv` on the branch (one line an arm), the runs' `reader.json`, `scores.json` and records under `~/research/outside/` on this host.
