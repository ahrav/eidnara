OUTSIDE explore: the trace names `capture` for a statement that came late and for one that never came; a later row of the same record tells them apart

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat outside-h437-fields (explore, fields; for the source's statement O6.2: "traces a miss from capture through retrieval, selection and model input to the final action"), host x86_64, default branch at `9946d526c0`, release build of `direct_host_fixture` (sha256 `0b709a68...3b59af`) and `eval_runner`, the driver of `eid-outside/eid-1/outside-h437-fields` at `6f4adafa33`. The runs are my own: the workflow of ten tasks and the scripted model that `OUTSIDE-explore-scores-at-rest` describes, no provider, no run of record.

**What I saw.** In a run that is lived at a pace with the driver's wait taken out, a task can be asked while the statement that holds its value still waits for the extraction. `compare-score` then counts the task under `lost` at `capture`, since the row's `capture` text does not carry the value. It counts a statement that was never stored there too. The record itself holds what parts the two: the `capture` text of a later row of the same arm, which is the same store read again.

```
$ bun outside-h437/lag-compare.ts --out $S/lq0 --workflow lag --wait paced --means eidnara
fresh	eidnara	correct 7/10	missed 3/9	stale 3/3	wait p50 3 max 5 ms
$ jq -c '.scores[] | select(.age=="fresh") | .lost' $S/lq0/scores.json
{"capture":3,"retrieval":0,"selection":0,"model_input":0,"final_action":0,"indeterminate":0}
$ outside-h437/late.sh $S/lq0          # run, age, tasks whose capture text lacks the value, of them stored by a later row, not seen stored
lq0	fresh	3	3	
lq0	aged	3	3	
```

`late.sh` applies the scorer's whole-word rule to the `capture` text of each later row. Over eight of my runs (`lp0` and `ld2p0` were made at `e485ec540f`, ahead of the count of waiting messages; the form of their records is the same):

| run | harness | product's calls held back | pace | tasks whose `capture` lacks the value (fresh, aged) | of them stored by a later row | not seen stored |
| --- | --- | --- | --- | --- | --- | --- |
| `lq3` (settled) | OpenCode | 0 ms | 0 ms | 0, 0 | 0, 0 | none |
| `lq0`, `lp0` | OpenCode | 0 ms | 0 ms | 3, 3 and 4, 4 | 3, 3 and 4, 4 | none |
| `lq1` | OpenCode | 500 ms | 250 ms | 9, 8 | 9, 8 | none |
| `lq2` | OpenCode | 2,000 ms | 1,000 ms | 8, 8 | 8, 8 | none |
| `piq0` | Pi | 0 ms | 0 ms | 2, 0 | 1, 0 | task-007 |
| `piq1` | Pi | 500 ms | 250 ms | 7, 7 | 5, 5 | task-007, task-008 (both projects) |
| `ld2p0` | OpenCode | 2,000 ms | 0 ms | 9, 9 | 0, 0 | all nine |

So of 81 misses at `capture` in these runs, 58 were late: the statement was stored while the arm still lived, behind the task that needed it. The 5 of Pi that no later row shows are tasks of the last session, behind which the arm ended within three rows and about a second; they may be late too. The 18 of `ld2p0` are of another kind: that arm stored nothing in its whole life (`"stored":false` in `work.json`, an empty `capture` text at its last task). Each of its four sessions began one extraction call (6,750, 12,384, 18,023 and 23,673 ms into the arm, by `timeline.jq`) and was closed 126 to 309 ms later, 2 s ahead of the call's answer, and the next session began the same batch anew: four calls of the product, and nothing stored. The trace prints all three as `capture`.

**The second sign, which the driver already reads.** Ahead of every turn of an arm with Eidnara's memory on the driver asks `memory.capture.status` for the count of messages that capture has done with (`captured` in `packages/e2e-tests/src/ab-eval/compare.ts`). The same answer holds `pending`. The prototype writes it into the turn's entry of `work.json` as `waiting`. In the settled run it is 0 at each of the 20 tasks. In the paced runs every task that was not correct began with messages waiting (`outside-h437/pertask.sh <run>`; 55 tasks in `lq0`, `lq1`, `lq2`, `piq0`, `piq1`, the least count 2, the greatest 10), and so did 34 of the 35 correct tasks that have a value: the count says that the product was not at rest when the task was asked, and does not say whether the task's own statement was among those that waited. A line of `pertask.sh lq0`:

```
paced	0	0	fresh	task-001	3417	3	61350	stale
```

that is: 3,417 ms after the turn that typed the correction had ended, with 3 messages waiting, the answer was the replaced value.

**Where it stands.** `crates/eval-core/src/compare.rs`, the fold of a miss through the stage ledger (`lost`, `replaced_entered`), which reads the stages of the task's own row alone. `docs/evaluator.md`, "The record of a run": "No reader can tell that it did: a capture read too early looks like one that held nothing."

**What I would change.** One of two, the first with no new member in any form:

1. A second count beside `lost.capture`: of the misses at `capture`, those whose value the `capture` text of a later row of the record carries (`late`). It is a function of the record and the labels, as every score is. A closing reading behind the last task, which the driver takes anyway for the upkeep, would cover the tasks of the last session.
2. The row's own word: the count of messages that waited when the task began, as a member of the row. It is one integer that the driver holds already.

In a run as the driver lives it today both read 0, and that is their use: a run of record whose `late` is not 0, or whose tasks began with messages waiting, was not at rest, and its `capture` misses are not what the word says.

**Limits.** The runs are paced ones, which only the prototype makes; in a settled run I saw no late miss (0 of 20 tasks, one run with this count, three more without it). `late.sh` is a shell and jq program of my own that repeats the whole-word rule, not the crate's `carries`. The count of waiting messages leaves out a message that the plugin had not yet handed to the daemon.

**Added: a late statement that the trace places at `retrieval`.** In one later run the same cause is traced to another stage. `od05o2000` (OpenCode, the product's calls held back 500 ms, 0 ms between turns, 2,000 ms between a session's open and its first prompt; `OUTSIDE-explore-the-first-prompt`) answered the corrections of 2 and 3 tasks with their replaced values. The extractor's call for the correction ended 1,929 to 2,028 ms behind the session's open and the task began at 2,002 ms, so the task's request went out without the correction, and the driver's reading of `capture`, which it takes behind the task, found it stored:

```
$ jq -c '.scores[] | {age, lost, replaced_entered}' $S/od05o2000/scores.json
{"age":"fresh","lost":{"capture":0,"retrieval":2,"selection":0,"model_input":0,"final_action":0,"indeterminate":0},"replaced_entered":{"capture":2,"retrieval":0,"selection":0,"model_input":0,"final_action":0,"indeterminate":0}}
{"age":"aged","lost":{"capture":0,"retrieval":3,"selection":0,"model_input":0,"final_action":0,"indeterminate":0},"replaced_entered":{"capture":3,"retrieval":0,"selection":0,"model_input":0,"final_action":0,"indeterminate":0}}
```

The row of the first of them holds the answer `61350`, a `capture` text that begins "User stated: Change of plan: set the settlement retry ceiling to 27914; 61350 turned out to be wrong." and a `retrieval` text whose block holds "the settlement retry ceiling is 61350" alone. Five misses stand at `retrieval` whose cause is the time of the capture: the fold goes by the first stage whose text lacks the value, and the `capture` text is of a moment behind the request. `docs/evaluator.md` says of `retrieval` that "a memory that was stored or changed in between is judged as it stands then"; the same holds of `capture`, and with it the stage that a miss is counted at depends on when the driver reads, which a waited run hides and a paced run shows. A reading of `capture` ahead of the task's prompt beside the one behind it would part the two cases; I did not build it.
