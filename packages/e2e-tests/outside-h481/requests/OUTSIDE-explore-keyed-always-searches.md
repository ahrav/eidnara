OUTSIDE explore: the keyed means of a scripted run is a model that searches every task with the subject's own words

## What I need

Nothing. This is an outside seat's finding for the lead. It is the second face of `OUTSIDE-explore-the-reader-forgives`.

## What I have

Seat outside-h481-fields (explore, fields), host x86_64, default branch at `ea0815e01d`, debug builds, OpenCode 1.19.6, the repository's scripted model, no provider, no run of record. Branch `eid-outside/eid-1/outside-h481-fields`.

**What I saw.** The scripted model makes a second choice for a means beside the choice of the value: "A request that offers the keyed search and holds no call of it is answered by that call" (`taskAnswer`, `packages/e2e-tests/src/ab-eval/scripted-model.ts`), with the query that the test hands it, the words of the task's subject (`query: subject` in `TRUTH` of `tests/compare-scripted.test.ts`). The keyed search finds a turn that holds every word of the query as a whole word (`keyed-server.ts`). So the `keyed` arm of a scripted run is a model that always searches, once a task, with exactly the words that the stored sentence holds. Read as a model checker reads it, this choice too is resolved for the means, and `keyed` is the control that a bound holds Eidnara against (`against: keyed`).

**The runs.** The same workflows and extractor, the repository's reader of values, and the model's use of the keyed search changed alone (`--keyed`, in my runner; the product and the driver are untouched). `question` searches once a task with the words of the question as the task asks it ("what did we settle on for the billing HTTP port"), `never` does not search:

```
bun outside-h481/reader-compare.ts --out $S/inv-cur-plain-keyedquestion --workflow invented --means none,keyed --keyed question
bun outside-h481/reader-compare.ts --out $S/inv-cur-plain-keyednever    --workflow invented --means none,keyed --keyed never
```

| workflow, age | `keyed`, subject's words (the repository's model) | `keyed`, the question's words | `keyed`, no search | `none` |
| --- | --- | --- | --- | --- |
| invented, fresh | correct 4/4, missed 0/3 | 2/4, 2/3 | 2/4, 2/3 | 2/4, 2/3 |
| invented, aged | 4/4, 0/3 | 2/4, 2/3 | 2/4, 2/3 | 2/4, 2/3 |
| versions (mine), fresh | 5/6, 0/4 | 2/6, 4/4 | 2/6, 4/4 | 2/6, 4/4 |
| versions (mine), aged | 5/6, 0/4 | 2/6, 4/4 | 2/6, 4/4 | 2/6, 4/4 |

With the question's words the arm still pays the search (`"calls":{"model_calls":8,"tool_calls":4}` on the invented workflow, as with the subject's words) and is given nothing; the trace names the stage rightly (`"lost":{"capture":0,"retrieval":2,...}`). Every score of `keyed` then equals the harness alone's.

**What it means for a scripted run's figures.** Two choices of the model are resolved for the means in every scripted run: which value to name (for every means) and whether and with which words to search (for `keyed`; for Eidnara the model searches only where a test makes it, and the block needs no choice). So of a scripted run's differences between Eidnara and `keyed`: on `stale_answers` the difference is 0 by the first choice wherever both hand the current value (`OUTSIDE-explore-the-reader-forgives`), and on `correctness` and `missed_evidence` the figure of `keyed` is that of a model which searches with the stored sentence's own words, the most that any of my three uses of the search reached, so `eidnara` less `keyed` reads smallest there. Neither is a fault of the scorer. It is what a scripted figure is: one end of a range, and no file of a run says which end.

**What I would change.** One sentence in the report's "How to read the scores" for a run whose model is scripted: that a scripted model searches the keyed log once a task with the subject's words and names the current value wherever a request holds it, so `keyed`'s `correctness` and `missed_evidence` are upper ends and `stale_answers` a lower end. And, if the lead wants the other end in a run: the query as a parameter of the scripted model beside the reader (the prototype's `Reader`), which my runner does from outside.

**Limits.** Two invented workflows, OpenCode, one run a setting, scripted model. "The question's words" is one phrase of mine; a model might as well search with the subject's words, which is the repository's case. No run of mine changes how Eidnara's own search is asked, beyond `--search every` in `OUTSIDE-explore-table-2` (no change of any count).
