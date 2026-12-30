OUTSIDE explore: the current facts of the fresh and the aged project, written out from the store and diffed

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h318 (explore, system), host x86_64, default branch at `b21f05bf5` with the seat's recorder (`eid-outside/eid-1/outside-h318-system`). OpenCode 1.19.6 under an invented name, scripted model. The made-up workflow (`outside/h318-what-else-changed/world.ts`) was written so that its fresh and its aged project state the same current facts: six subjects, of which the aged project reaches one (`tide sampling interval`) through an earlier value and a correction, and both reach one (`relay cooldown`) through a change and one (`harbor pilot contact`) through a withdrawal.

**How I read the store.** The seat's recorder copies an arm's `host-data` behind its last session and ahead of its stop, which removes it (`lived` in `run.ts`). From the copy of run `r2`, the kernel store's decisions joined to their objects, with whether each is current:

```
select d.decision_kind, o.source_kind, d.invalidated_commit_seq, d.superseded_by, d.decision_payload
  from decisions d join object_registry o on o.object_id = d.object_id order by d.created_commit_seq
-- r2.stores/h318-invented-opencode-{fresh,aged}-eidnara/eidnara/context/kernel/kernel.sqlite
```

Every statement stands as two rows (`PROJECT_RULES` of source `assistant`, `adr_accepted` of source `user`), and in both stores every row reads `invalidated_commit_seq` null and `superseded_by` null: 16 rows fresh, 18 aged, none retired.

**The current statements, side by side** (the text behind `User stated: `):

| subject | fresh store, current | aged store, current |
| --- | --- | --- |
| tide sampling interval | `For the record: the tide sampling interval is 4417.` | `For the record: the tide sampling interval is 9052.` and `Correction: the tide sampling interval is 4417 now; 9052 was the bench value.` |
| buoy call sign | `... is amber-kestrel-63.` | the same |
| relay cooldown | `... is 15530.` and `Change of plan: the relay cooldown goes to 27184; 15530 tripped the breaker.` | the same two |
| harbor pilot contact | `... is slate-otter-21.` and `Forget the harbor pilot contact we named: slate-otter-21 retired and nobody is settled.` | the same two |
| beacon lease duration | `... is 38846.` | the same |
| ledger shard count | `Let's fix it: ledger shard count = 60733.` | the same |

The diff, as `diff` printed it over the `capture` text of the last row of each record (which holds the same statements as the store):

```
1a2
> User stated: Correction: the tide sampling interval is 4417 now; 9052 was the bench value.
6c7
< User stated: For the record: the tide sampling interval is 4417.
---
> User stated: For the record: the tide sampling interval is 9052.
```

The report says it in one line: "stored memories: fresh project count 8, aged project count 9".

**What it means for the comparison.**

1. By the workflow's intent the two projects hold the same six current facts. By the store they do not: the aged store holds 9052 as a current statement of the user, and both stores hold 15530 and slate-otter-21 as current. Under the scripted extractor (`ScriptedCapture`, a category and a quote) no statement ever replaces another, so nothing that a correction replaced is ever retired, in either project. An aged project of the scripted comparison is a longer list of statements; the product's handling of a correction, which is what `aged` is for, is not lived. The block that the task's request held lists the statements by their object ids, so neither order nor a mark tells the model which of two is the later one; the scripted model then takes the right value wherever the request carries it, and a stale answer appears only where the right one is absent (`stale_answers` 1/2 and 1/3 for `eidnara` here come from `task-pilot`, where nothing is right).
2. Nothing checks that the two projects of a workflow file hold the same current facts. `checkPair` (`pair.ts`) checks it for a generated pair ahead of `splitPair`; `readWorkflow` checks the form and that each project asks every task once, and the labels hold one `required` for both ages. A hand-written or edited workflow whose aged project ends on another value is lived and scored against the fresh project's label, and reads as the product's stale answers. Planted (run `p9a`, `H318_WORLD=aged-differs`: the aged project's correction ends on 4418 where the fresh project and the label hold 4417): not refused, no word in the report, and for `aged`, `eidnara` the task was answered `9052`, correctness fell from 5/6 to 4/6, stale answers rose from 1/3 to 2/3, missed evidence from 0/4 to 1/4, with `lost` at capture 1 and `replaced_entered` at capture 1. The report lays a fault of the workflow at the product's capture.

**What I would change.** (1) is the seat h272's finding of 29 December from another side ("an extractor that names what a correction replaces"); the store's dump above is the evidence that it still stands at the tip with the fourth arm. For (2), the smallest hold is a line in the manifest that says where the workflow came from (`pair_checked: true` where the driver was handed the pair and ran `checkPair`, absent otherwise), printed by the report beside `evidence`.

Limits: one run (`r2`), one harness, the scripted extractor; the copy of the store was taken with the daemon running and its capture queue settled.
