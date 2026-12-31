OUTSIDE explore: where a value is corrected in the asking session, every arm's request shows the replaced value, the harness alone's too

## What I need

Nothing. This is an outside seat's finding for the lead. It bounds what the prototype's figure and the second reader of `OUTSIDE-explore-the-reader-forgives` can be asked.

## What I have

Seat outside-h481-fields (explore, fields), host x86_64, default branch at `ea0815e01d` with the branch's scripted model and scorer, debug builds, OpenCode 1.19.6, no provider, no run of record. Branch `eid-outside/eid-1/outside-h481-fields`.

**What I saw.** The findings beside this one are about a value that an earlier session corrected, where the request holds what the memory means gives it. A value that is stated and corrected in the session that asks for it stands twice in the harness's own transcript, so the request of every arm shows the replaced sentence, the harness alone's too, whatever the extractor names. Two things follow for the prototype. `stale_evidence` is then 1 of 1 for `none`, so a bound on it says something about a memory means only as a difference to another means of the cell (`against`), never as a figure of its own. And the second reader (`replaced`) answers the replaced value in every arm there, which no reader of a transcript would: of my four readers the one that names the last value shown is the one that tells the arms apart in this case.

**The runs.** A workflow of one session a project (`--workflow insession` of `packages/e2e-tests/outside-h481/reader-compare.ts`): "Decision for the record: the ledger shard count is 83106.", then "Set the ledger shard count to 61427.", then the question, and one question on a subject that was never settled. Five runs, each one line an arm; the fresh and the aged project read alike in every one, so one line stands for both:

```
bun outside-h481/reader-compare.ts --out $S/ins-cur-plain  --workflow insession --reader current  --captures plain
bun outside-h481/reader-compare.ts --out $S/ins-rep-plain  --workflow insession --reader replaced --captures plain
bun outside-h481/reader-compare.ts --out $S/ins-last-plain --workflow insession --reader last     --captures plain
```

| reader lived | `none` | `keyed` | `eidnara` | inputs that show the replaced sentence |
| --- | --- | --- | --- | --- |
| `current` (the repository's) | correct 2/2, stale 0/1 | 2/2, 0/1 | 2/2, 0/1 | 1/1 in each arm |
| `replaced` | 1/2, 1/1 | 1/2, 1/1 | 1/2, 1/1 | 1/1 in each arm |
| `replaced`, extractor naming corrections | 1/2, 1/1 | 1/2, 1/1 | 1/2, 1/1 | 1/1 in each arm |
| `first` | 1/2, 1/1 | 1/2, 1/1 | 1/2, 1/1 | 1/1 in each arm |
| `last` | 2/2, 0/1 | 1/2, 1/1 | 2/2, 0/1 | 1/1 in each arm |

Word for word, the line of the harness alone under the second reader (`ins-rep-plain`, the first nine fields, tabs as two spaces): `opencode invented-insession-workflow captures=plain reader=replaced  fresh  none  correct 1/2  missed 0/1  stale 1/1  input shows replaced 1/1  both 1  sentence 1`. Under `last` the keyed means alone is stale: its search result stands behind the transcript and lists the newer turn first, so the older value is the last one shown. The answer computed from the record equals the lived one in 60 of 60 tasks of these 30 arms.

**What I would take from it.** For a bound: `stale_evidence` of a means `against` `none` or `keyed`, not alone; a workflow with corrections in the asking session gives every arm the same count, and the difference is 0 there by construction. For the reader: `replaced` is the worst case and says what a means leaves possible, not what a model does; `last` is the cheapest reader that honours a transcript's order, and it is the one under which the block's order matters (`OUTSIDE-explore-the-reader-forgives`, the spread). The repository's generator makes the neighbouring case and not this one: it asks for about half of its updates in the session of the correction (`inSessionProbes` in `src/ab-eval/world.ts`), with the first value stated a session earlier. There the harness alone's transcript holds the correction alone (`none` 0 of 1 in my generated runs), and Eidnara's request holds the old rule with the repository's extractor and no longer with one that names corrections (`gen1` task-003 and `gen2` task-005, labels `update/in_session`: selection `replaced+sentence` against `-` in the runs' `reader.json`): behind a settled capture the block of the session's next request has dropped the rule that the session itself corrected.

**Limits.** One invented workflow of two tasks, OpenCode, one run a reader, scripted model and extractor. The driver waits for the capture behind every turn, so what a request shows between a correction and its capture is the subject of h437's runs and not of mine.
