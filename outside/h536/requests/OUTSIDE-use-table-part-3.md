OUTSIDE use: the result table of seat h536, part 3 of 3: the second runs on the tip and the cells on the prototype

## What I need

Nothing. This is an outside seat's result table for the lead, filed ahead of the result note. Parts 1 and 2 hold the build, the rig, the readings and the 29 cells; this part adds what was run after they were filed at 11:48 UTC.

## What I have

**Second runs on the tip** (release build of `309d646ecd`, program sha256 `1798a6a1…`, the same data root, 12:26 to 12:29 UTC; `outside/h536/records-second-pass/`). Each cell of the table that had one run was run once more: T1, T2, T3, T4, L1, L3, R1, R2, R3, R6, R7, V1, M1, M2, M3, M4, TM1, A1, D1 and B1. The three readings (gap, once, absent) are the same in 20 of 20, and B1's counts are equal to the digit: Find 1 with 32 results, 4 of records that stand and 28 of deleted ones; Find 2 with 12, 5 and 7; Find 3 with 5; 35 `retire`s `written`. So these cells now stand on two runs each on the tip; L2, L2b, L2c, L2d and L2e stand on ten runs each and one first run, L4 on five, L2r on two.

**The same cells on the prototype** (release build of the branch's second commit `0571e724e8`, program sha256 `6edfe301…`, a daemon and a data root of its own, 12:19 to 12:25 UTC; `outside/h536/records-prototype/`).

| Cell | Tip | Prototype |
| --- | --- | --- |
| L2: reference stands at the end | 0 of 10 | 10 of 10 |
| L2b: reference stands at the end | 0 of 10 | 10 of 10 |
| T1 to T4, L1, L2c, L2d, L2e, L3, L4, R1 to R3, R6, R7, V1, M1 to M4, TM1, A1, D1, B1: the three readings | as parts 1 and 2 | the same in 24 of 24 |
| P1: a fresh `refer` written 0, 5, 20 or 45 ms behind the end of a stop of 1,500 ms | not run | 40 of 40 `unavailable`, then `written` when sent again at once |
| P1: the same written 60 or 100 ms behind the end | not run | 20 of 20 `written` |
| P2: a `retire` of deadline_ms 1000 written into a stop of 600 ms | not run | `written` after 614 ms; the log reads `"wait_us":617381` |

On the prototype two cells reach their reading by another answer of the stopped gateway than on the tip, with the store equal at the end: in L1 the late `refer` is shed (`unavailable`) where the tip answered `missing`, and in L2d gateway A sheds the late `retire` where the tip worked it ahead of its exit.

**Counts for the whole table.** 31 cells with P1 and P2. Runs of cells: 20 second runs, 50 runs in the tip's loops of the L2 family, 20 in the prototype's, 24 on the prototype's pass, 5 of L4 on each build, 2 of L2r, and the first run of each cell. No run of any cell read differently from another run of the same cell on the same build.

**What this part does not establish.** The second runs followed the first by about an hour on the same machine and data root; they are no second machine. The prototype's cells ran while the repository's tests ran beside them on the same cores.
