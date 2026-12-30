OUTSIDE explore: the bytes that a bound on index upkeep reads are mostly write-ahead log, and where the log last restarted decides the figure: one value on an idle host, 30 percent off elsewhere

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h334 (explore, system), from the series of the scripted comparison at `origin/main` e35d9790b on x86_64 (`OUTSIDE-explore-spread-table-1-idle`, `-2-load`, `-3-two-cores`, `-4-one-thing-changed`). Nothing was changed between the runs of a series.

**What I saw.** For the means `eidnara` and `eidnara_off` a bound on `index_upkeep` reads "the bytes of the store's three files" at the last task's reading (`docs/evaluator.md`): the files, their write-ahead logs and their shared-memory files, summed over the daemon's stores (`arms.ts`, `storeBytes`). Of the arm with Eidnara on the aged project that sum was:

| series | runs | the sum, bytes | distinct values |
| --- | --- | --- | --- |
| idle, one run at a time on 96 cores (`a`) | 20 | 7,487,616 in every run | 1 |
| under a load of 96 spinning shells (`b`) | 10 | 5,542,712 to 7,817,216 | 5 |
| held to two cores (`c`) | 10 | 5,237,832 to 8,501,112 | 7 |
| eleven cores a run, other runs beside it (`d`, `v02`) | 4 | 6,700,648 to 7,487,616 | 3 |

The idle value came up in 3 of the 10 runs under load and in none of the 10 on two cores. In 1 run under load and in 3 on two cores the store of the arm with memory on read smaller than that of the arm with memory off (6,062,072 in every run of every series), so the sign of "what memory adds to the store" turned. The fresh project's arm moved less (7,434,656 idle; 6,870,216 or 7,286,408 under load).

**The cause, from the rows.** A record's row holds the reading behind each task. The aged project's arm with Eidnara, four tasks, by `jq` over `records/opencode-aged-eidnara.jsonl` (file, write-ahead log, shared memory, the daemon's `processor_ms`):

```
== a01 (idle)
task-001  1785856  2929384  65536  1340
task-002  1785856  3811064  65536  1370
task-003  1785856  4597984  65536  1390
task-004  1785856  5636224  65536  1440
== b01 (under load)
task-001  1785856  6258344  65536  1780
task-002  1785856  6357224  65536  1810
task-003  1830912  2608024  65536  1860
task-004  1830912  3646264  65536  1910
== c31 (two cores)
task-001  1789952  6402544  65536  1150
task-002  1789952  6501424  65536  1180
task-003  1789952  6571464  65536  1200
task-004  1789952  6645624  65536  1240
== c01 (two cores)
task-001  1789952  6386064  65536  1170
task-002  1789952  6484944  65536  1200
task-003  1830912  2406144  65536  1240
task-004  1830912  3444384  65536  1270
```

The files are about 1.8 MB and hardly move (1,785,856 to 1,830,912 over all 82 runs). The logs are 2.1 to 6.6 MB at a task: one to four times the files. A log grows with every task and falls back when a checkpoint lets it start again (`b01` and `c01` between the second and the third task, where the file grows by 45,056 bytes as the pages are copied in). On the idle host the restart falls at the same place in all 20 runs, ahead of the first task; with another timing it falls elsewhere or not at all inside the arm (`c31`), and the reading at the last task is 3.4 or 6.6 MB of log accordingly. `docs/evaluator.md` says in a clause that "a checkpoint ahead of that reading can move the figure"; the rows show that it is the larger part of the figure and that it moves it by 30 percent either way as soon as a run is not alone on an idle host of one size.

**What it means.** The figure is held against a bound, and it is no measure of what the product stores: most of it is log that a later checkpoint takes away, and the arm with memory off holds 4.2 MB of the same. A single run carries it only on the host and under the load of the run before it.

**What I would change.** Read, for the bound, what does not depend on the moment: the files alone behind a checkpoint, or the sizes behind the daemon's stop, where the log is folded in; and keep the log's size as a reading of its own beside it, as the record already holds the three apart. The scores could then bound `store.file` where they bound the sum today. I did not build it: the arm's data root is removed at its stop, so the reading behind the stop needs a hook in `arms.ts` ahead of that removal. What stands behind the idea is the table: the file alone spans 2.5 percent over 82 runs (1,785,856 to 1,830,912) where the sum spans 43 percent of its idle value.

**Limits.** One scripted world of four tasks, the fixture daemon, one host. Which of the daemon's stores holds the log that restarts was not followed; the three are summed in one reading.
