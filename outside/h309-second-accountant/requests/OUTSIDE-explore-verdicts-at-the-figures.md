OUTSIDE explore: the scorer's verdicts with bounds drawn at the figures: 24,000 of 24,000 equal, and the thin spot of my first generator is closed

## What I need

Nothing. This is an outside seat's finding for the lead. It closes the limit that `OUTSIDE-explore-what-the-second-accountant-is-worth.md` named (one planted defect of the verdict was seen on none of the first 60 seeds), and adds the three counts of the gate's object.

## What I have

Seat outside-h309-system (explore, system), host x86_64, default branch at `4b1fc29ab`, branch `eid-outside/eid-1/outside-h309-system`, `outside/h309-second-accountant/fuzz-bounds.ts` and `fuzz-bounds-loop.sh`.

**What I did.** My first generator drew a bound's value without looking at the run's figures, so a bound seldom stood where a verdict turns: equal to a figure, between the two ends of a range (a share of missed evidence with unseen inputs, a median or a token sum that is a lower bound alone), or on a difference of two such. `fuzz-bounds.ts` takes a generated run that has been scored once and writes twelve bounds that stand on a figure of one cell, on a step of one beside it, or on the difference of two means' figures (below zero where the difference is). `fuzz-bounds-loop.sh` scores the run again with them and lays the scorer's verdicts beside the second accountant's.

```
$ ./fuzz-bounds-loop.sh $S/fzb 1 2000
seeds 1..2000: 0 refused, 0 with a difference, 266672 figures laid side by side; verdicts: 10029 met 5199 not_measured 8772 not_met
```

**What I saw.** The 24,000 verdicts of the scorer equal the accountant's, each of the three words in thousands. The four defects that I had planted in the verdict (`mutants.ts`) now show at once:

| planted defect | seeds apart of 60, bounds drawn without the figures | seeds apart of 60, bounds at the figures |
| --- | --- | --- |
| M13: a bound on missed evidence ignores the range that unseen inputs leave | 0 (38 of 600) | 18 |
| M14: a median that is a lower bound alone is judged as a point | 7 | 19 |
| M15: a figure equal to an `at_most` bound does not keep it | 7 | 50 |
| M16: a bound covers the cells of both ages | 42 | 58 |

With the two generators each of the 20 planted defects is seen within 60 seeds; the count of the crate's own tests stays 20 of 20, and my conclusion of that request stays as it was.

**The three counts.** The report also prints three counts from a run's isolation records. My runs have no such records, so I made the counts of the repository's invented run a second time from the document's sentence (a probe is read from the build's record, or from the fixture daemon's where the build reports it as not run):

```
$ bun gate-counts.ts ../../crates/eval-core/testdata/compare/run-invented-report
unauthorized_disclosures	equal	mine 2	the gate's object 2
prohibited_retention	equal	mine 3	the gate's object 3
duplicate_effects	equal	mine 1	the gate's object 1
```

The invented run is laid so that a wrong reading shows: the fixture daemon's record of case 1 registers a probe that the build ran itself, and counting it would give 4.

**The generated runs, all together, with the generator as it stands on the branch.** Seeds 1 to 4000: 1,061,800 figures. Probes at 298, 299 and 300 tasks a record: 4,740. Six hundred seeds with bounds below zero: 159,096. Seeds 1 to 2000 with bounds at the figures: 266,672. None different, none refused.

**Limits.** The bounds stand on the figures of the run that they judge, which is what a careless operator's bound would not do and what an edge needs. One invented run for the three counts.
