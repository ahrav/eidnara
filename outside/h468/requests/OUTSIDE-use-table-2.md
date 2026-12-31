OUTSIDE use: the table of the long repeat, twelve runs on one installation (seat h468)

## What I need

Nothing. This is an outside seat's result table for the lead, behind `OUTSIDE-use-table-1.md`.

## What I have

Seat h468 (use, usability), host x86_64 by `uname -m`, 31 December 2026, for the source's statement O5.5; the same build, fixture and instrument as `OUTSIDE-use-table-1.md`, whose words on a sequence's name and on "met" hold here. The order `l` is twelve runs behind one another at a checkout's root, the harnesses in turns, Pi first in run 1: 24 statements of one subject in one project of one data root, with a restart of the daemon at each of the 24 joints. Each sequence once, about 140 s.

```
cd packages/e2e-tests
TMPDIR=<dir> H468_OUT=<records> bun scripts/h468-repeat.ts next:same:l literal:new:l
TMPDIR=<dir> H468_OUT=<records> bun scripts/h468-repeat.ts literal:same:l next:new:l:resumed
bun outside/h468/scripts/table.ts outside/h468/runs/run12a/*.json outside/h468/runs/run12b/*.json
```

### 5. Twelve runs at one root: 48 of 48 runs met

| sequence | records | met | runs not met: second harness / first harness behind the correction / Read / task's second start | first start of the task, where it was not stopped half way |
| --- | --- | --- | --- | --- |
| literal:new:l | run12a | 12 of 12 | none | none |
| next:same:l | run12a | 12 of 12 | none | run 2: mh25 `changed`; run 3: xr39 `changed`; run 4: nv52 `changed`; run 5: dx55 `changed`; run 6: dx65 `changed`; run 7: dx75 `changed`; run 8: dx85 `changed`; run 9: dx95 `changed`; run 10: dx105 `changed`; run 11: dx115 `changed`; run 12: dx125 `changed` |
| literal:same:l | run12b | 12 of 12 | none | run 2: zq17 `changed`; run 3: zq17 `changed`; run 4: zq17 `changed`; run 5: zq17 `changed`; run 6: zq17 `changed`; run 7: zq17 `changed`; run 8: zq17 `changed`; run 9: zq17 `changed`; run 10: zq17 `changed`; run 11: zq17 `changed`; run 12: zq17 `changed` |
| next:new:l:resumed | run12b | 12 of 12 | none | none |

What the rows hold beyond "met":

- **The oldest pair still leads to the newest record.** Under `same` every run's task names the state file that run 1 left, so it reads the pair of the first decision (`zq17`, the record's first revision). At run 12 of `next:same:l`, behind 22 corrections of that record, its first start says `resumed_task: the record changed; reading its current revision` and prints the run's decision `dx125`, told `changed`, and its second start prints the correction `cy126`, told `changed`. So did each of the 11 runs before it, and the 11 of `literal:same:l`.
- **One rule stands.** At the end of run 12 of `literal:new:l` the list reads `1 memory of <the checkout>, page 1 of 1.` and `block: User stated: Name every temporary file with the prefix kw83.`; the block of each of the 96 requests of the four sequences holds one rule of the subject.
- **The session that goes on carries every old sentence.** In `next:new:l:resumed` the block of each request holds the rule that stands, and behind it stand the person's own earlier sentences of the subject, one more a run: at run 12 OpenCode's request holds the block's `cy126` and behind it `kw83, mh25, gp71, nv52, cy56, dx65, cy76, dx85, cy96, dx105, cy116, dx125` in that order, as messages of the user. In 23 of the 24 requests of that sequence the last of them is not what stands, and 0 of 24 have a line of the change (`bun outside/h468/scripts/goes-on.ts outside/h468/runs/run12b`). The finding is `OUTSIDE-use-session-that-goes-on.md`; this is its longest case.

**Sums with table 1.** 409 of 424 runs of parts 1 to 3 and 5 met the statement in all four readings.

**What a pass leaves unestablished.** As in table 1. No run here stated a sentence plainly, with no rule for it to replace, behind more than 16 rewrites of its record; the wire document, section 7.9, rules that such a statement is "stored as a labeled memory for explicit search with no statement record", and I did not walk to it.
