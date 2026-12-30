OUTSIDE explore: how many runs tell two means apart: one for every pair and score but `eidnara` against `eidnara_off` on latency, where a bound's verdict turns from run to run

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h334 (explore, system), from the 20 unchanged runs on the idle host (`OUTSIDE-explore-spread-table-1-idle`: `origin/main` e35d9790b, x86_64, the series `a`).

**The pairs.** `bun outside-h334/spread-pairs.ts /data/tsw/tmp/h334.KwXwTv/r/a??` takes each two means of one cell and each figure that is a number, and the difference `A - B` inside each run. Every pair is equal in every run, or differs by one value in every run, on every figure but those below, so one run tells them apart or shows them equal on correctness, missed evidence, stale answers, duplicate actions, calls, tokens, the upkeep's tokens and the store's bytes. The figures on which the difference moves (milliseconds; `wrong in one run` counts the runs whose difference has another sign than the median difference, or is 0; `wrong across runs` the ordered pairs of two different runs in which A of the one less B of the other has another sign; `runs needed` is `ceil(7.85 * (sd / mean)^2)` and at least 2, a paired test at a two-sided 5 percent with a power of 80 percent under a normal approximation):

| age | figure | A | B | median A | median B | mean of A-B | sd of A-B | least A-B | greatest A-B | wrong in one run | wrong across runs | runs needed |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| fresh | latency.p50 | none | keyed | 56 | 99.5 | -43.8 | 2.6 | -48 | -39 | 0/20 | 0/380 | 2 |
| fresh | latency.p50 | none | eidnara | 56 | 75 | -22.1 | 4.7 | -32 | -13 | 0/20 | 0/380 | 2 |
| fresh | latency.p50 | none | eidnara_off | 56 | 77 | -21.8 | 3.4 | -29 | -15 | 0/20 | 0/380 | 2 |
| fresh | latency.p50 | keyed | eidnara | 99.5 | 75 | 21.7 | 5.1 | 15 | 30 | 0/20 | 0/380 | 2 |
| fresh | latency.p50 | keyed | eidnara_off | 99.5 | 77 | 21.9 | 3.2 | 15 | 27 | 0/20 | 0/380 | 2 |
| fresh | latency.p50 | eidnara | eidnara_off | 75 | 77 | 0.3 | 5.1 | -9 | 8 | 9/20 | 151/380 | 3331 |
| fresh | latency.p95 | eidnara | eidnara_off | 189.5 | 158.5 | 25.9 | 11.4 | 3 | 43 | 0/20 | 11/380 | 2 |
| fresh | index_upkeep.processor_ms | eidnara | eidnara_off | 1280 | 1120 | 171.5 | 18.1 | 150 | 220 | 0/20 | 0/380 | 2 |
| aged | latency.p50 | none | keyed | 54 | 102 | -48.5 | 4.9 | -62 | -39 | 0/20 | 0/380 | 2 |
| aged | latency.p50 | none | eidnara | 54 | 86 | -31.2 | 2.9 | -36 | -26 | 0/20 | 0/380 | 2 |
| aged | latency.p50 | none | eidnara_off | 54 | 77 | -22.8 | 4.6 | -35 | -15 | 0/20 | 0/380 | 2 |
| aged | latency.p50 | keyed | eidnara | 102 | 86 | 17.3 | 4.2 | 10 | 27 | 0/20 | 0/380 | 2 |
| aged | latency.p50 | keyed | eidnara_off | 102 | 77 | 25.7 | 5.0 | 16 | 37 | 0/20 | 0/380 | 2 |
| aged | latency.p50 | eidnara | eidnara_off | 86 | 77 | 8.4 | 3.9 | 0 | 16 | 2/20 | 29/380 | 2 |
| aged | latency.p95 | eidnara | eidnara_off | 185 | 157 | 22.4 | 13.5 | 3 | 38 | 0/20 | 10/380 | 3 |
| aged | index_upkeep.processor_ms | eidnara | eidnara_off | 1430 | 1160 | 267.5 | 9.1 | 250 | 280 | 0/20 | 0/380 | 2 |

The other ten pairs on `latency.p95` are left out here: each has 0/20 and 0/380 and needs 2 (they stand in `out/pairs-a.tsv` on the branch).

So on this host one run orders every pair of means rightly on every score, with one exception: the pair that the report itself tells its reader to subtract. Its text says "`eidnara` less `eidnara_off` is what memory adds". On the median latency of the fresh project that difference is 0.3 ms in the mean of 20 runs with a spread of -9 to +8 ms: it is below 0 in 11 runs, 0 in 2 and above 0 in 7, and no count of runs that a person would make (about 3,300 by the formula) tells the two apart, which is to say that on this workflow they are equal within the noise. On the aged project the difference is 8.4 ms and shows in 18 of 20 single runs (it is 0 in the other two).

**Against a line.** The tree's own step gives the verdicts. I wrote a thresholds file whose cost section holds, for each arm, `latency` `at_most` the median that run `a01` itself measured, and for each age the bound "`eidnara` against `eidnara_off`, `at_most` 0" and the same at 5 ms, and scored each of the 20 runs' records with it:

```
for r in /data/tsw/tmp/h334.KwXwTv/r/a??; do
  target/release/examples/eval_runner compare-score --run $r/records --labels labels.json \
    --thresholds thresholds.json --out verdicts/$(basename $r).json
done
```

The verdicts of the 20 runs, by key:

```
latency_at_most_the_first_runs_own_aged_eidnara: met=12 not_met=8
latency_at_most_the_first_runs_own_aged_eidnara_off: met=15 not_met=5
latency_at_most_the_first_runs_own_aged_keyed: met=20
latency_at_most_the_first_runs_own_aged_none: met=1 not_met=19
latency_at_most_the_first_runs_own_fresh_eidnara: met=11 not_met=9
latency_at_most_the_first_runs_own_fresh_eidnara_off: met=6 not_met=14
latency_at_most_the_first_runs_own_fresh_keyed: met=18 not_met=2
latency_at_most_the_first_runs_own_fresh_none: met=14 not_met=6
memory_adds_at_most_5_ms_aged: met=3 not_met=17
memory_adds_at_most_5_ms_fresh: met=15 not_met=5
memory_adds_no_latency_aged: met=2 not_met=18
memory_adds_no_latency_fresh: met=13 not_met=7
```

A bound on `latency` that stands inside an arm's own range (7 to 14 ms wide on the idle host, part 1) is `met` in some runs and `not_met` in others with nothing changed, and so is a bound on the difference of two arms that stand within a few milliseconds. A bound on any other score gives one verdict in all 20 runs, since the figure is one value.

**The scores that a single scripted run can carry**, on one host: task correctness, missed evidence, stale answers, duplicate actions, calls, tokens, the upkeep's tokens and bytes, and the trace of a miss by stage. **Those that it cannot:** `latency`, whose median of four tasks is known from one run to about a fifth of itself (the range of 20 runs is 7 to 20 percent of the median), and `processor_ms`, which no bound reads. Where latency is to be held against a line, the line has to stand outside the arm's range, or the figure has to be taken over several runs: the standard deviation of an arm's median over the 20 runs is 1.6 to 4.6 ms on 55 to 104 ms (2 to 6 percent), so the mean of five runs is known to about 1.5 to 4 ms (two standard errors).

**What I would change.** The report says that it does not measure how far two runs differ. It could say which of its figures need that: beside `latency`, and beside a verdict on it, a line that the figure is a time of this one run and moves by some percent between runs of nothing changed (the figure of a host is cheap to take: `spread-digest.ts` over a few runs). And where the scores hold `eidnara_off`, the difference `eidnara` less `eidnara_off` on latency should not be read from one run. `spread-digest.ts`, `spread-pairs.ts` and the loop above are the prototype: they read nothing but `scores.json` and `records/` of finished runs.

**Limits.** The scripted model answers in about 1 ms, so `latency` here is the harness's and the product's own time on a turn; a live model's time is not in it and would be far larger and far wider. Four tasks a cell. One host, idle; parts 2 and 3 of the table take the same under load and on two cores.
