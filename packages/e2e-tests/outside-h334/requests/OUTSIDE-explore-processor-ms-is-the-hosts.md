OUTSIDE explore: the daemon's `processor_ms` follows the host and not the driver's asks: the same at a poll of 50, 250 and 1,000 ms, a third higher under load, a tenth lower on fewer cores

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h334 (explore, system). `index_upkeep.processor_ms` is the daemon's own processor time at the last task, "a running total of the daemon and not of the tasks" (the report), and `docs/evaluator.md` says that the driver's own asks count in it. Parts 2 and 3 of the table (`OUTSIDE-explore-spread-table-2-load`, `-3-two-cores`) found it 34 to 40 percent higher under load and 12 percent lower on two cores, and I left open there whether the driver's asking was the cause, since the driver asks every 250 ms while it waits and waits longer on a slower host. This is the run that closes that: it is not.

**The run.** `origin/main` e35d9790b with the prototype's fixture (`OUTSIDE-explore-block-order-prototype`, which changes the order of the block's lines alone), x86_64. One line of `packages/e2e-tests/src/harness-primitives.ts` read an environment variable for the time between two asks of `waitFor` (250 ms on the tip) for this series alone, in no commit. Two runs each at 50, 250 and 1,000 ms, the means `eidnara` and `eidnara_off`, six lanes of eleven cores at the same time, 12:59 to 13:02 UTC (`launch/launch-e1.sh` on the branch; the series `f`, `k`, `w`).

```
H334_POLL_MS=50 ./outside-h334/series2.sh /data/tsw/tmp/h334.KwXwTv f 1 1 32-42 --means eidnara,eidnara_off    # and five more lanes
```

| time between two asks | a run's seconds | fresh/eidnara | fresh/eidnara_off | aged/eidnara | aged/eidnara_off |
| --- | --- | --- | --- | --- | --- |
| 50 ms (`f01`, `f11`) | 83.4, 83.4 | 1150, 1160 | 980, 990 | 1300, 1340 | 1030, 1030 |
| 250 ms, the tip's (`k01`, `k11`) | 98.0, 99.6 | 1130, 1130 | 1010, 990 | 1280, 1290 | 1020, 1070 |
| 1,000 ms (`w01`, `w11`) | 163.5, 163.5 | 1160, 1150 | 1000, 1000 | 1280, 1280 | 1020, 1030 |

(`processor_ms` of each of the two runs.) Twenty times as many asks a second, and a run of half the length, leave the figure where it is, within the 0 to 50 ms by which two runs of one setting differ. So the driver's asks and the length of its waits are no visible part of `processor_ms` in this world.

**What then moves it** is the host under the daemon, with nothing of the product changed (medians; parts 1 to 4):

| the same run | fresh/eidnara | fresh/eidnara_off | aged/eidnara | aged/eidnara_off |
| --- | --- | --- | --- | --- |
| alone on the idle host, free on 96 cores (20 runs) | 1280 | 1120 | 1430 | 1160 |
| held to eleven cores, other runs beside it (4 runs) | 1140 | 1000 | 1280 | 1045 |
| held to two cores (10 runs) | 1120 | 980 | 1250 | 1020 |
| under 96 spinning shells (10 runs) | 1785 | 1505 | 1960 | 1550 |

The daemon does the same work in each row: the same calls, the same tokens, the same stored memories. Its processor time is a tenth lower where it is held to a few cores and a third higher where it shares its cores, by the kernel's own accounting (`/proc/<pid>/stat`, in steps of 10 ms). The difference of the two arms with a daemon moves with it: `eidnara` less `eidnara_off` is 160 ms alone on 96 cores, 140 on two cores and 280 under load in the fresh project.

**What it means.** `processor_ms` is read as what the product's daemon costs. Between two hosts, or two hours of one shared host, it differs by more than the two means do, and a longer or shorter wait of the driver does not explain it. No bound reads it today (`docs/evaluator.md`), which the numbers support: it should stay out of any bound until the run states its host, and a report that prints it could say that it is processor time on that host under that load.

**Limits.** Two runs a setting; one scripted world; lanes of eleven cores beside each other. Why a daemon that is free on 96 cores uses a tenth more processor time than one held to eleven was not followed.
