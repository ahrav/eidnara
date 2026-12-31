OUTSIDE use: a workflow whose fresh and aged projects hold other current facts is planned, run, scored and reported as a pair (12 slips of 12, status 0 at every step)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h452 (use, ergonomics; statement O6.1), default branch at `0c8b9e4804`, host x86_64, 31 December 2026.

**What I saw.** O6.1 asks for "the same tasks on fresh projects and on aged projects with the same current facts". The rule that holds a pair to that, `checkPair` (`packages/e2e-tests/src/ab-eval/pair.ts`: `current_value_changed`, `aged_not_longer`, `fresh_is_slice`), is reached from `splitPair` alone, and `splitPair` and `buildPair` are called by tests alone (`grep -rn 'splitPair(\|checkPair(\|buildPair(' packages crates scripts` without the `.test.ts` files gives the three definitions and the one call inside `splitPair`). The command reads the file that an operator gives it with `readWorkflow` (`scripts/eval-compare.ts`, `run`: `const workflow = readAs(asked.workflow, readWorkflow)`), and `readWorkflow` (`src/ab-eval/workflow.ts`) holds the members' form and "does not ask every task once" and nothing of what the two projects say. So the statement is held for a pair while it is an object of the generator, and for no file that a run takes. The specification #2027 says the same of itself: R1 (2) is "a test shows that the pair's members hold the same current facts", and "which harness or workflow any run is for" is out of scope.

I wrote a pair by hand (5 tasks; a fresh project of 3 sessions and 12 turns, an aged one of 6 sessions and 20 turns, the same current facts; every fact made up) and 12 slips of its content, each one change that keeps the file's form. Each went through `--plan`, a trial (`eval:compare` as the repository's `main`, the repository's scripted model in the provider's place, the repository's invented harness under the driver `command`, means `none` and `keyed`), the scoring step and the report.

**The run that shows it.** `bun outside-h452/kit.ts <work>` then `bash outside-h452/slips.sh <work> <results>` on my branch (below); 21 states in 2 min 6 s, each trial about 6 s, and the 20 that an earlier pass held gave the same figures there. Every one of the 12 ended at status 0 at every step: no refusal, and no line of the command beyond the two steps' JSON lines. The plan of the base reads

```
cell h452-own, fresh: none, keyed
cell h452-own, aged: none, keyed
fresh: 3 sessions, 12 turns an arm, 5 of them probes
aged: 6 sessions, 20 turns an arm, 5 of them probes
```

and the base's figures are correctness 2/5 (`none`) and 5/5 (`keyed`) at both ages. The scripted reader answers the newest value of a subject that its request shows, so what it answers is what the project last said.

| Slip | Plan | What the report then says (base: `none` 2/5, `keyed` 5/5 at both ages) | A line that tells of the slip |
| --- | --- | --- | --- |
| P01 the aged project's last word on the port is a later change to 48213; the fresh one ends on 41877 | aged 21 turns | aged `keyed` 4/5, `lost: final_action 1`. The record's row: `port=48213` | none |
| P02 the aged project lacks the turn that settles the owner, so its last word is the earlier value | aged 19 turns | aged `keyed` 4/5, `stale_answers 1/3`, `missed_evidence 1/4`, `lost: capture 1`, `replaced_entered: capture 1` | none |
| P03 the fresh project lacks the turn that settles the port | fresh 11 turns | fresh `keyed` 4/5, `missed_evidence 1/4`, `lost: capture 1` | none |
| P05 the aged project asks its tasks ahead of the session that corrects the quota | as the base | aged `keyed` 4/5, `stale_answers 1/3`, `lost: capture 1` | none |
| P06 the fresh project asks for the flag ahead of the turn that settles it | as the base | fresh `none` 1/5 and `keyed` 4/5, `lost: model_input 1` | none |
| P07 the aged project is the fresh project, turn for turn | aged 3 sessions, 12 turns | every figure equal at both ages | "fresh against aged: equal in time, permissions, evidence, model, budget, the words of the tasks": true, and no word that this is one project twice |
| P08 the aged project is one session of filler and then the fresh project | aged 4 sessions, 14 turns | every figure as the base | none |
| P09 the member `fresh` holds the long history and `aged` the short project | fresh 6 sessions, 20 turns; aged 3 sessions, 12 turns | every figure as the base; `stale_answers 0/3` for the cell `aged`, whose project replaced one value: the denominator is the labels', not the project's | none; the plan shows the counts and says nothing |
| P10 the aged project's README.md states the port, the fresh one's does not | as the base | every figure as the base (my reader opens no file; a model with `bash` or `read` can) | none |
| P11 the aged project's commit date is 18 months earlier | as the base | every figure as the base | "not equal in time, evidence": the report names it |
| P12 the prompt of the task `port` names its value | as the base | `none` 3/5 at both ages | none |
| P13 as P01, with a later change that names no earlier value: "The h452 ferry port is now 48213." | aged 21 turns | aged `keyed` 4/5, `lost: final_action 1` | none |

So 12 of 12 reached a report. One is named by a line of the report (P11), one by a line that is true and tells nothing (P07), ten by no line. In six (P01, P02, P03, P05, P06, P13) a means reads worse at one age than at the other, and the cause is the workflow: the report shows it as what O6.1's comparison is made to show, an effect of the project's age on a means, with a stage of the miss beside it (`capture`, `final_action`) that reads as the means' fault. Under each of the twelve the report prints its sentence "So the records of a cell state equal inputs and the same tasks", which is true of a cell and silent on the pair.

With OpenCode 1.19.6 and all four means on the release `direct_host_fixture` (`bash outside-h452/oc.sh`), the base reads `none` 2/5, `keyed` 5/5, `eidnara` 5/5, `eidnara_off` 2/5 at both ages; the same slips with Eidnara stand in the request `OUTSIDE-use-tasks-table-2`.

**Two smaller things of the same reader.** (1) A workflow with `"tasks": []` and `"sessions": []` passes `--plan` (`fresh: 0 sessions, 0 turns an arm, 0 of them probes`), runs four arms that live nothing, leaves four records, and is refused by the scoring step at the end: `eval_runner: "<D>/labels.json": Labels { member: "tasks" } beside "<D>/out/records"` (status 2). No labels file can score it, since the labels form needs one task at least. (2) The repository's own invented workflow is slip P07: `projects: { fresh: PROJECT, aged: PROJECT }` in `src/ab-eval/invented-harness.ts`.

**Where it stands.** `packages/e2e-tests/src/ab-eval/workflow.ts` (`readWorkflow`, `checkProject`); `packages/e2e-tests/src/ab-eval/pair.ts` (`checkPair`); `packages/e2e-tests/scripts/eval-compare.ts` (`run`); `packages/e2e-tests/src/ab-eval/usage.ts` (`comparePlan`); the report's sentence in `crates/eval-core/src/compare_report.rs`.

**What it costs.** Nothing ties a run to a pair that the rule accepted. An operator who writes or edits a workflow, or who takes one that somebody else made, gets a report whose two ages cannot be compared, and no step says so. The first run of record (D135: "No such run stands at this close") would carry the same: the manifest's `evidence` states the digests of the two projects and of the file, and no document or command says which digests a pair of the generator has. A run of record adds no check of the workflow: `checkRecord` asks for the sandbox, a payload manifest, a clean checkout and tracked harness files of the pinned releases, and `checkHidden` asks that the workflow and the labels stand where the sandbox hides them, "outside the checkout" (`scripts/eval-compare.ts`; read in the code, since on this worker a run with `--kind` ends at "eval:compare: a run of record needs the sandbox (passwordless `sudo` that can create mount and PID namespaces). Nothing was started."). So the tasks of a run of record are by rule in no commit, and the two digests are their one trace.

**What I would change.** The smallest that I see, in this order. (1) Hold the file and its labels to the rule ahead of a run: the two files together say which values each task has, so a check can replay each project for the last value it shows ahead of each ask, as `checkPair` replays a world. It cannot run inside the command's run, which opens no label by design; `--plan` starts nothing and is given `--labels` already. A prototype and what it catches of these twelve (ten) stand in the request `OUTSIDE-use-pair-check-prototype`. (2) Let the report say what it does not know: one line under its Limits that no step held the two projects to the same current facts; a prototype of two lines stands in the same request. (3) A command that makes a pair, so that a workflow has a road on which these slips cannot be made; a third prototype there. (4) Refuse `tasks: []` in `readWorkflow`: one line, in the commit `993a3ac585` of my branch ("$.tasks holds no task").

**Limits.** One host, each state twice but P13 once; a scripted reader and an invented harness, so the figures say how a careful reader answers and nothing of a model. The slips are mine: twelve that I thought an author makes, no sample of what authors do. Evidence: branch `eid-outside/eid-1/outside-h452-ergonomics`, directory `outside-h452/` (`kit.ts`, `run.ts`, `slips.sh`, `results/` with each state's files, plan, log, records, scores and report); the same under `~/research/outside/h452/`.
