OUTSIDE explore: table 4, the last runs: alone on the host, the sums over all 48 paced runs, and the repository's own test of the driver

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat outside-h437-fields (explore, fields; O6.2), host x86_64, default branch at `9946d526c0`, the same builds, runner and columns as `OUTSIDE-explore-table-1`; driver of the branch at `7604c60c1d`. Every run is my own and none is a run of record. The whole table of 95 runs stands as `packages/e2e-tests/outside-h437/results/table.tsv` on the branch `eid-outside/eid-1/outside-h437-fields`, with `curve.tsv` (one line a task of the 48 paced runs of my workflow that have an Eidnara arm and a model that does not search), `calls.tsv`, `reads.tsv` and `runs.tar.xz` (each run's records, scores, report, labels, workflow, `lag.json` and logs). The commit `ca295ba45c`, which first added them, says 81 runs in its message, where the table then held 84.

**Alone on the host.** Four runs of my workflow in OpenCode, one behind the other with no other run alive, since up to seven had run at once before:

```
run   wait     pace  age    correct  missed  stale  p50  w50
ls0   paced    0     fresh  7/10     3/9     3/3    352  3
ls0   paced    0     aged   7/10     3/9     3/3    370  3
ls3   settled  0     fresh  10/10    0/9     0/3    84   762
ls3   settled  0     aged   10/10    0/9     0/3    84   762
ls50  paced    50    fresh  8/10     2/9     2/3    353  3
ls50  paced    50    aged   9/10     1/9     1/3    347  3
ls75  paced    75    fresh  10/10    0/9     0/3    314  3
ls75  paced    75    aged   10/10    0/9     0/3    324  3
```

They read as the runs beside others did: 7 of 10 with 3 of 3 stale at 0 ms, 8 and 9 at 50 ms, 10 at 75 ms, 10 where the driver waits.

**The statement typed last before a session's close, over all 48 paced runs** (served of asked):

| harness | held back | pace | gap | served | stale |
| --- | --- | --- | --- | --- | --- |
| OpenCode | 0 ms | 0 ms | 0 | 1 of 42 | 41 |
| OpenCode | 0 ms | 0 ms | 5,000 ms | 0 of 6 | 6 |
| OpenCode | 0 ms | 50 ms | 0 | 21 of 36 | 15 |
| OpenCode | 0 ms | 75 ms | 0 | 12 of 12 | 0 |
| OpenCode | 0 ms | 100 to 1,000 ms | 0 | 48 of 48 | 0 |
| OpenCode | 500 ms | 250 ms | 0 | 0 of 12 | 12 |
| OpenCode | 500 ms | 1,000 ms | 0 | 6 of 6 | 0 |
| OpenCode | 2,000 ms | 0 ms | 0 | 0 of 6 | 0 (nothing stored) |
| OpenCode | 2,000 ms | 1,000 ms | 0 | 0 of 12 | 12 |
| OpenCode | 2,000 ms | 2,000 ms | 0 | 0 of 12 | 12 |
| OpenCode | 2,000 ms | 2,250 ms | 0 | 3 of 6 | 3 |
| OpenCode | 2,000 ms | 2,500 ms | 0 | 6 of 6 | 0 |
| Pi | 0 ms | 0 ms | 0 | 29 of 36 | 7 |
| Pi | 0 ms | 0 ms | 5,000 ms | 6 of 6 | 0 |
| Pi | 0 ms | 50 to 250 ms | 0 | 18 of 18 | 0 |
| Pi | 500 ms | 250 ms | 0 | 0 of 18 | 18 |
| Pi | 500 ms | 1,000 ms | 0 | 6 of 6 | 0 |

**The repository's own test of the driver, with the prototype in it.** `tests/compare-scripted.test.ts` lives three scripted comparisons through `compare()` and scores them:

```
$ cd packages/e2e-tests && PATH=/opt/node/line-24/bin:$PATH EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN=$PWD/../../target/release/examples/direct_host_fixture EIDNARA_E2E_EVAL_RUNNER_BIN=$PWD/../../target/release/examples/eval_runner bun test tests/compare-scripted.test.ts --timeout 900000
 23 pass
 1 skip
 0 fail
 511 expect() calls
Ran 24 tests across 1 file. [276.13s]
```

The one skipped is `prerequisites > are present when EIDNARA_E2E_REQUIRE_PI=1`, which runs under that variable alone. Beside it: `bun run typecheck` of the package clean, `biome check` of the changed files clean, `bun test src/ab-eval/compare.test.ts src/ab-eval/harness-file.test.ts scripts/eval-compare.test.ts` 63 pass at `e485ec540f` and the first two files 27 pass at `7604c60c1d`. I ran no check of Rust, since the prototype changes no Rust.

**What every OpenCode session of these runs left in the temporary directory.** From 13:37 UTC on my runs had a temporary directory of their own. Behind 12 runs (nine in OpenCode, three in Pi) and the test it held 89 directories `eidnara-capture-*` of 20 KB: one for each of the 81 OpenCode sessions of those runs that the driver had ended and, as I count them, for the 8 sessions of the test with Eidnara's memory on, and none of a Pi session. Each holds an `opencode.json` with the extractor's prompt and an empty `.git`, and no text of a message (`grep` for my values found none in the eight that I read). The plugin sweeps such a directory from a later process of the same OpenCode home (`sweepLeftovers` in `memory-capture-native.ts`); an arm's home is its own, so in a comparison run nothing sweeps them. My runs before 13:37 left theirs in the host's scratch root, about one a session, which by the lead's bound I do not list; the host's reaper takes what is idle for 72 hours.

**Six runs behind this table's first writing** (the repository's generated workflow with a second seed in OpenCode, and with the first seed in Pi; `eidnara` alone, fresh and aged):

```
run      harness   workflow   wait     pace  held   correct        missed         stale
g11w     opencode  gen:11:xs  settled  0     0      13/16, 13/16   3/13, 3/13     0/1, 0/5
g11p0    opencode  gen:11:xs  paced    0     0      13/16, 13/16   3/13, 3/13     0/1, 0/5
g11d2p0  opencode  gen:11:xs  paced    0     2000   9/16, 9/16     7/13, 7/13     1/1, 1/5
pigw     pi        gen:7:xs   settled  0     0      10/16, 10/16   6/13, 6/13     0/1, 0/4
pigp0    pi        gen:7:xs   paced    0     0      10/16, 10/16   6/13, 6/13     0/1, 0/4
pigd2p0  pi        gen:7:xs   paced    0     2000   5/16, 5/16     11/13, 11/13   0/1, 0/4
```

They came into the branch's `results/` with the commit behind `ca295ba45c`.

**The fourth means, and a model that searches.** Five last runs of my workflow, fresh and aged:

```
run    harness   means        wait     pace  search  correct        missed       stale      wait p50
loff3  opencode  eidnara_off  settled  0     last    1/10, 1/10     9/9, 9/9     0/3, 0/3   258, 257 ms
loff0  opencode  eidnara_off  paced    0     last    1/10, 1/10     9/9, 9/9     0/3, 0/3   3, 3 ms
lsr3   opencode  eidnara      settled  0     every   10/10, 10/10   0/9, 0/9     0/3, 0/3   763, 762 ms
lsr0   opencode  eidnara      paced    0     every   7/10, 7/10     3/9, 3/9     3/3, 3/3   3, 3 ms
pisr0  pi        eidnara      paced    0     every   9/10, 9/10     1/9, 1/9     1/3, 1/3   3, 3 ms
```

With Eidnara installed and its memory off the pace moves nothing, as with the harness alone and the keyed log: of the four means the wait counts for `eidnara` alone. `--search every` lets the scripted model call `eidnara_search` for the task's subject once ahead of each answer: the search does not find what is not stored yet, so the statement typed last is missed by that road as by the block.
