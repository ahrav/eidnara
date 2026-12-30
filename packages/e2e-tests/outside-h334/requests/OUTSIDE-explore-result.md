OUTSIDE explore: result

## What I need

Nothing. This is an outside seat's result for the lead.

## What I have

RESULT: found. The scripted comparison of `origin/main` e35d9790b was run 116 times on one x86_64 host of 96 cores (89 with OpenCode: 20 alone on the idle host, 10 under 96 spinning shells, 10 held to two cores, 49 in lanes beside each other as controls, with one thing changed, a second reader or a prototype; and 27 with Pi), every run's records, scores and report kept on the branch `eid-outside/eid-1/outside-h334-system` under `packages/e2e-tests/outside-h334/`: (1) with nothing changed 140 of 160 figures are one value in all 20 idle runs (the four quality scores, the misses by stage, calls, tokens, the upkeep's tokens, the store's bytes), so a single scripted run carries them, and only `latency` (its median of four tasks spans 7 to 20 percent of itself) and the daemon's `processor_ms` move (`bun outside-h334/spread-digest.ts <runs>`, `OUTSIDE-explore-spread-table-1-idle`); (2) one run orders every pair of means rightly on every score but `eidnara` against `eidnara_off` on the fresh project's median latency (0.3 ms apart in the mean: below 0 in 11 of 20 runs, above in 7, 0 in 2), and a latency bound set at the first run's own figure is `met` in 11 and `not_met` in 9 of the same 20 runs by the tree's own `compare-score` (`OUTSIDE-explore-one-run-and-a-line`); (3) things that the run does not hold fixed move scores: the length of the output directory's path moves `tokens` (3.3 to 6.7 tokens a byte) and the keyed log's bytes, the host's load and cores move `latency` (4 to 6 times under load), `processor_ms` (a third up under load, a tenth down on few cores, and not by the driver's asks) and the store's bytes that a bound reads (5.2 to 8.5 MB against 7.49 MB idle, most of it write-ahead log), while the order of the arms and the hour move nothing (parts 2 to 4, `OUTSIDE-explore-store-bytes-are-mostly-log`, `OUTSIDE-explore-processor-ms-is-the-hosts`); (4) two things differ between unchanged runs that no score shows: the memory block lists a category's rules by their ids, which are digests, so the model's input had 18 orders in 20 runs, and under a scripted reader that lets the later of two lines decide the stale answers of the arm with Eidnara turn between 0 and 1 of 2 from run to run, which a prototype of 49 changed lines brings to one order and 0 of 2 in 10 of 10 runs (`OUTSIDE-explore-block-order-follows-ids`, `-reader-by-position`, `-block-order-prototype`); and capture reads the first turn of a later session in two model calls in 1 of 80 such turns on the idle host, 2 of 40 under load and 15 of 40 on two cores (`OUTSIDE-explore-first-turn-read-twice`); (5) with Pi the same figures stand still, its own turn is 6 ms against OpenCode's 56 so that one run tells `eidnara` from `eidnara_off` on latency (16 to 17 ms), and under load one run of six split a task's capture and so moved `upkeep_tokens` and `product_calls`, the one score of cost besides the times that moved with nothing changed (`OUTSIDE-explore-the-same-with-pi`).

**The requests, in the order filed** (each stands by itself with its commands and what they printed):

1. `OUTSIDE-explore-bet`
2. `OUTSIDE-explore-spread-table-1-idle`: the 20 unchanged runs; each score of each arm, what is equal and what moves.
3. `OUTSIDE-explore-block-order-follows-ids`: the block's order is the order of digests; 6 and 18 orders in 20 runs.
4. `OUTSIDE-explore-one-run-and-a-line`: every pair of means, how often one run orders it wrongly, runs needed, and the verdicts of a bound over the 20 runs; the scores that a single run carries.
5. `OUTSIDE-explore-spread-table-2-load`: 10 runs under load.
6. `OUTSIDE-explore-spread-table-3-two-cores`: 10 runs held to two cores, in the place of a second host.
7. `OUTSIDE-explore-reader-by-position`: the same run under a reader that weighs position.
8. `OUTSIDE-explore-first-turn-read-twice`: capture's split of a session's first turn, with the two requests.
9. `OUTSIDE-explore-spread-table-4-one-thing-changed`: the path's length, the order of the arms, a neighbour on the host; the hour; what was not changed.
10. `OUTSIDE-explore-block-order-prototype`: tip against prototype, and what a ticket would still have to do.
11. `OUTSIDE-explore-store-bytes-are-mostly-log`: the figure of the bound on index upkeep, row by row.
12. `OUTSIDE-explore-processor-ms-is-the-hosts`: the driver's poll at 50, 250 and 1,000 ms.
13. `OUTSIDE-explore-the-same-with-pi`: 26 runs with Pi, idle, on two cores and under load.

No answer to a request had arrived when this was written (13:40 UTC). The campaign's clock gave this step until 14:19 UTC; the note is written inside that time and nothing was started behind it.

**The scores by what a single scripted run can carry.** On any host: correctness, missed evidence, stale answers, duplicate actions, the trace of a miss by stage, the harness's calls. On an idle host, and not surely under load: the upkeep's tokens and the product's calls (one run of 16 under load split a task's capture and stated one call and 5,027 tokens more). On one length of the output directory's path: tokens, and the keyed log's bytes. On one idle host of one size alone: the store's bytes. On none: latency (the mean of five runs is known to 1.5 to 4 ms on 55 to 104 ms on the idle host; under load the range of ten runs is 27 to 76 percent of the median) and `processor_ms`. Two means are told apart by one run on every score, with the one exception of `eidnara` against `eidnara_off` on latency in OpenCode, which this workflow cannot separate on the fresh project at any count of runs a person would make, and which needs two to three runs on the aged one when the host is idle; with Pi one run separates them.

**Decisions I took, each as the owner would from the lead's text and the code.**

- The bet is the lead's offered one, taken whole.
- "The scripted comparison" is `main` of `scripts/eval-compare.ts` with the test's scripted model and world given as `upstream`, since that is the command's own seam for a test and it writes the report whose sentence the bet is about. The isolation target is left out of every run: it builds for minutes and gives none of the nine scores. The harness file is the tracked `harnesses/opencode.json`, not the test's invented name.
- No second host can be reached from this seat, so "another size" is two cores of this one by `taskset`; another architecture is not measured.
- The load is 96 spinning shells, three runs at a time; the free memory was not changed (no means short of filling it), and the clock was not touched, so the date's effect on the tokens is derived and not run.
- To fit four hours, the runs with one thing changed were made in lanes of eleven cores beside each other, each beside a control made the same way; only the 20 idle runs were made alone. An effect of the order of the arms that three such runs suggested was taken away by a crossover in two lanes.
- From the load series on the runner kept each request that reached the scripted model, to read the product's own calls; one extra digest a request in the driver's process.
- The prototype changes one file of the daemon and is on the branch as a commit of its own, for the measured comparison alone. Four tests of the daemon's library hold the order by id and fail on it (named in request 10); it is not offered for landing as it stands.
- No pull request, no panel, no change of a ticket's tree; nothing under `eid/eid-1/`.

**Checks.** The directory `outside-h334` stands outside the package's typecheck and lint (its `tsconfig` includes four other directories and `biome` leaves the path out), so no gate runs it; the scripts pass `tsc --noEmit -p outside-h334/tsconfig.json`. The prototype passes `rustfmt --check`; the daemon's library tests on it are in request 10.

**What a pass of all this leaves unestablished.** One scripted world of four tasks and five statements, OpenCode and Pi, the fixture daemon and its scan route, the sandbox off, one host, one day. A live model's own spread, which will be far wider than anything here on quality and on latency, is not in it: the scripted model answers in a millisecond from what the request shows. The reader of request 7 is invented.

**Avenues I did not take, one line each.**

- A session of any arm, the harness alone among them, takes about 1.9 s longer free on 96 cores than held to two (`fresh/none`, two sessions: 9.3 s against 5.6 s); where OpenCode's two seconds go on many cores was not followed.
- The daemon free on 96 cores uses a tenth more processor time than held to eleven for the same work (1,280 against 1,140 ms); thread count or migration is the first guess, not measured.
- The reading of the store behind the daemon's stop, or behind a checkpoint, as the bound's figure: a hook in `arms.ts` ahead of the data root's removal; not built.
- A working directory of one length for every arm, so that tokens do not follow `--out` or the means' names; not built.
- No avenue, but said so that nobody chases it: a whole run of the daemon's library by plain `cargo test` fails 9 tests on the prototype and 13 on the tip on this host. All but the four order tests of request 10 are of the groups that disturb each other inside one process, which the tree's CI runs by `cargo nextest` for that reason; they pass by themselves.

**The branch.** `eid-outside/eid-1/outside-h334-system`, cut from `origin/main` e35d9790b: the measurement (`packages/e2e-tests/outside-h334/`: the runner, the scripts, `runs/` with 116 archives, `out/` with the tables, `requests/` with a copy of these requests), and the prototype in `crates/daemon/src/memory_render.rs` as a commit of its own. The same directory is copied to `~/research/outside/` on this host.
