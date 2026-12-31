OUTSIDE use: the table of the repeat where the first session of each run ends before its sentence is read (seat h468)

## What I need

Nothing. This is an outside seat's result table for the lead, behind `OUTSIDE-use-table-1.md` and `OUTSIDE-use-table-2.md`.

## What I have

Seat h468 (use, usability), host x86_64 by `uname -m`, 31 December 2026, for the source's statement O5.5; the same build, fixture and instrument as `OUTSIDE-use-table-1.md`, whose words on a sequence's name and on "met" hold here. With the flag `:early` the first session of each run ends while the extraction of its sentence is asked, as in the two cells of `typed-walk.ts` that are named "the first session ends early": the person types the decision and leaves the harness. A run then has, by that walk's own row, "nothing" for the second harness, so no run here is met; the table shows what a repeat on one installation does with what such runs leave. The task, which finds nothing at its first start in a project with no rule, is begun behind the story there, and its next start prints what it used.

```
cd packages/e2e-tests
TMPDIR=<dir> H468_OUT=<records> bun scripts/h468-repeat.ts literal:new:a:early literal:new:d:early
TMPDIR=<dir> H468_OUT=<records> bun scripts/h468-repeat.ts next:new:a:early back:new:d:early
bun outside/h468/scripts/table.ts outside/h468/runs/run14a/*.json outside/h468/runs/run14b/*.json
```

### 6. The first session of each run ends early: 0 of 16 runs met, the correction right in 16 of 16

| sequence | records | met | runs not met: second harness / first harness behind the correction / Read / task's second start | first start of the task, where it was not stopped half way |
| --- | --- | --- | --- | --- |
| literal:new:a:early | run14a | 0 of 4 | run 1 (Pi root zq17>kw83): [] / [kw83] / [zq17. (inferred),kw83] / kw83 `content`; run 2 (OC root zq17>kw83): [kw83] / [kw83] / [zq17. (inferred),kw83,zq17. (inferred)] / kw83 `changed`; run 3 (Pi bare zq17>kw83): [] / [kw83] / [zq17. (inferred),kw83] / kw83 `content`; run 4 (OC bare zq17>kw83): [kw83] / [kw83] / [zq17. (inferred),kw83,zq17. (inferred)] / kw83 `changed` | run 1: ended with 1; run 3: ended with 1 |
| literal:new:d:early | run14a | 0 of 4 | run 1 (Pi root zq17>kw83): [] / [kw83] / [zq17. (inferred),kw83] / kw83 `content`; run 2 (OC root zq17>kw83): [kw83] / [kw83] / [zq17. (inferred),kw83,zq17. (inferred)] / kw83 `changed`; run 3 (Pi root zq17>kw83): [kw83] / [kw83] / [zq17. (inferred),kw83,zq17. (inferred),zq17. (inferred)] / kw83 `changed`; run 4 (OC root zq17>kw83): [kw83] / [kw83] / [zq17. (inferred),kw83,zq17. (inferred),zq17. (inferred),zq17. (inferred)] / kw83 `changed` | run 1: ended with 1 |
| back:new:d:early | run14b | 0 of 4 | run 1 (Pi root zq17>kw83): [] / [kw83] / [zq17. (inferred),kw83] / kw83 `content`; run 2 (OC root kw83>tb64): [kw83] / [tb64] / [kw83. (inferred),tb64,zq17. (inferred)] / tb64 `changed`; run 3 (Pi root tb64>gp71): [tb64] / [gp71] / [tb64. (inferred),gp71,kw83. (inferred),zq17. (inferred)] / gp71 `changed`; run 4 (OC root gp71>cj86): [gp71] / [cj86] / [gp71. (inferred),cj86,tb64. (inferred),kw83. (inferred),zq17. (inferred)] / cj86 `changed` | run 1: ended with 1 |
| next:new:a:early | run14b | 0 of 4 | run 1 (Pi root zq17>kw83): [] / [kw83] / [zq17. (inferred),kw83] / kw83 `content`; run 2 (OC root mh25>tb64): [kw83] / [tb64] / [mh25. (inferred),tb64,zq17. (inferred)] / tb64 `changed`; run 3 (Pi bare xr39>gp71): [] / [gp71] / [xr39. (inferred),gp71] / gp71 `content`; run 4 (OC bare nv52>cj86): [gp71] / [cj86] / [nv52. (inferred),cj86,xr39. (inferred)] / cj86 `changed` | run 1: ended with 1; run 3: ended with 1 |

What the rows show:

- **The second harness is not given the decision**, in 16 of 16 runs: its first block holds nothing where the project had no rule, and the correction of the run before where it had one. That is the walk's known row for an early end, and nothing of the repeat.
- **The correction stands alone in the block of the first harness's next session**, in 16 of 16 runs, also where the correction repeats the rule that stood (`literal`, runs 2 to 4): the decision of the run was typed after that rule and before the person said it again, it is read last, and it replaces nothing. The list says why, word for word: `not in block: User stated: Name every temporary file with the prefix zq17.` and under it `kept for search: typed before the rule mem_8ee871125011b5f04fc944d4f960be9c that stands`.
- **The task prints the correction**, in 16 of 16 runs, told `changed` where it had begun with the rule of the run before and `content` where it began behind the story.
- **Each early end leaves one record for search, and the tool mode's Find names it ahead of the rule.** The Find for the subject's words names the newest such record first, marked `inferred`, then the rule with no label, then the older ones: 2 results behind one early end, 5 behind four in one project (run 4 of `literal:new:d:early`: four records of the same sentence `zq17` beside the rule `kw83`; the list shows `5 memories`). The example task takes the first result with no label and so the rule; a host that takes the first result takes a sentence that the person corrected, with the word `inferred` as its only sign. Nothing retires these records but the person, by the list.

**With another answer of the extractor** (`runs/run13a`, an earlier form of the instrument's extractor): where the scripted extractor named the late sentence under `duplicate_of` its own earlier record for search, and no rule that it replaces, the daemon stored it as the user's statement beside the rule, and both values stood in the next block and in the Find with no label (`after=[zq17, kw83]`, 2 of 2 repeated runs of `literal:new:a:early`). The extractor's prompt asks for `replaces` there ("When that statement changes an older fact, use replaces for the older fact instead"), so this is the limit that the header of `typed-walk.ts` names, "Where a model names none, both rules stand", reached by one more road; I count it as no run of this table.

**What a pass leaves unestablished.** As in table 1; each sequence once; the early end is made by holding the scripted extractor's answer until the session has ended, and no other way of leaving a harness was tried.
