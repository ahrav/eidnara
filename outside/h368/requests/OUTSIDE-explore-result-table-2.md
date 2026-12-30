OUTSIDE explore: the result table of seat h368, part 2: the run on a share of one CPU (run 3), the six ways to start two builds, and the three prototypes against the tip

## What I need

Nothing. This is an outside seat's result table for the lead. (Filed 21:22 UTC; this text, of 21:50 UTC, adds version 2's directory in run 3, the third prototype and the second half of the second.)

## What I have

Seat h368 (explore, fields; O4.4), host x86_64, default branch at `e39478d2b`, branch `eid-outside/eid-1/outside-h368-fields`. Part 1 is `OUTSIDE-explore-result-table`. The providers, the digests and the words "verdicts" and "answers" are those of part 1.

**Run 3: the whole run held to one CPU that K busy loops share with it** (`outside/h368/r3-starve.sh <out> <cpu> <K>...`, `r3-starve-v2.sh`; `slack.sh` for the last column). The share is the time of an answered call over its `deadline_ms`.

| K | share of one CPU | provider, directory | runs | pass / fail / not served | verdicts and answers against run 1 | wall time | largest share of a deadline, by run |
|---|---|---|---|---|---|---|---|
| 0 | 1 | pinned, release's | 1 | 37 / 0 / 12 | equal | 8.8 s | 0.004 |
| 1 | 1/2 | pinned, release's | 1 | 37 / 0 / 12 | equal | 12.4 s | 0.069 |
| 3 | 1/4 | pinned, release's | 1 | 37 / 0 / 12 | equal | 28.0 s | 0.189 |
| 7 | 1/8 | pinned, release's | 1 | 37 / 0 / 12 | equal | 68.4 s | 0.150 |
| 15 | 1/16 | pinned, release's | 1 | 37 / 0 / 12 | equal | 146.8 s | 0.462 |
| 31 | 1/32 | pinned, release's | 1 | 37 / 0 / 12 | equal | 325.6 s | 0.560 |
| 0 | 1 | tip, release's | 1 | 40 / 0 / 9 | equal | 13.0 s | 0.050 |
| 1 | 1/2 | tip, release's | 1 | 40 / 0 / 9 | equal | 18.7 s | 0.196 |
| 3 | 1/4 | tip, release's | 1 | 40 / 0 / 9 | equal | 39.3 s | 0.469 |
| 7 | 1/8 | tip, release's | 3 | 40 / 0 / 9, 3 of 3 | equal, 3 of 3 | 85.6 to 87.5 s | 0.852, 0.860, 0.783 |
| 9 | 1/10 | tip, release's | 2 | 38 / 2 / 9, 2 of 2 | other verdicts (`12b31e07…`), 2 of 2 | 108.6, 110.9 s | over: 1.100, 1.059 |
| 11 | 1/12 | tip, release's | 2 | 38 / 2 / 9, 2 of 2 | other verdicts, the same | 130.6, 131.2 s | over: 1.160, 1.098 |
| 15 | 1/16 | tip, release's | 3 | 38 / 2 / 9, 3 of 3 | other verdicts, the same | 177.2 to 179.2 s | over: 1.095, 1.160, 1.134 |
| 31 | 1/32 | tip, release's | 1 | 38 / 2 / 9 | other verdicts, the same | 372.6 s | over: 1.060 |
| 0 | 1 | tip, version 2's | 1 | 40 / 0 / 32 | equal | 32.3 s | 0.041 |
| 1 | 1/2 | tip, version 2's | 1 | 40 / 0 / 32 | equal | 38.2 s | 0.181 |
| 3 | 1/4 | tip, version 2's | 1 | 40 / 0 / 32 | equal | 57.9 s | 0.466 |
| 7 | 1/8 | tip, version 2's | 1 | 40 / 0 / 32 | equal | 103.9 s | 0.865 |
| 15 | 1/16 | tip, version 2's | 1 | 37 / 3 / 32 | other verdicts | 189.5 s | over: 1.100 |

On the release's files the eight failing runs fail the same two files at the same steps with the same words (`retired-behind-a-restart.json` step 20, "the Read answers unavailable, not Content"; `shared-case-2-outside-a-repository.json` step 15, "the Read answers unavailable, not Changed"), and in each of the eight every other recorded answer equals run 1's (390 answers, 2 that differ). On version 2's files at one sixteenth: `shared-case-2-in-a-repository.json` step 19, `shared-case-3-transient-input.json` step 12, `erased-behind-a-restart.json` step 32. Finding: `OUTSIDE-explore-deadline-slack`.

**The six ways to start two builds** (the release's 49 files, one run each; finding `OUTSIDE-explore-build-names-the-launcher`).

| way to start | build that served | `build`, tip's suite | `build`, prototype 2 | pass / not served / calls | answers | SHA-256 of the executable that served |
|---|---|---|---|---|---|---|
| `BuildProvider::from_release` | release 1 | `560a3d1a…5b13` | `generation:7992121e…33c6` | 37 / 12 / 381 | `ddc8c9d8…b793` | `18d4e5c6…82e0` |
| `BuildProvider::new` over the build's `payload/bin/eidnara-host` | release 1 | `18d4e5c6…82e0` | `generation:7992121e…33c6` | 37 / 12 / 381 | `ddc8c9d8…b793` | `18d4e5c6…82e0` |
| `new` over wrapper A | release 1 | `94c64f2c…4b20` | `generation:7992121e…33c6` | 37 / 12 / 381 | `ddc8c9d8…b793` | `18d4e5c6…82e0` |
| `new` over wrapper B | release 1 | `481444df…5dfc` | `generation:7992121e…33c6` | 37 / 12 / 381 | `ddc8c9d8…b793` | `18d4e5c6…82e0` |
| `new` over wrapper B | tip | `481444df…5dfc` | `program:19704798…ee1d` | 40 / 9 / 399 | `8632591d…7320` | `19704798…ee1d` |
| the lane's seeding launcher | tip | `e9a74f31…bc81` | `program:19704798…ee1d` | 40 / 9 / 399 | `8632591d…7320` | `19704798…ee1d` |

The tip's own seeding mode (`gateway --seed`, behind wrapper B) and the lane's test seeder gave byte-equal answers.

**Prototype 1, `inconclusive`, against the tip** (finding `OUTSIDE-explore-inconclusive`). The failures of each failing report, and how many of them the prototype lists as failures of the run and not of the build.

| condition | provider | failures, tip | of them listed `inconclusive`, prototype |
|---|---|---|---|
| working directory deleted | pinned; tip | 49; 49 | 49; 49 |
| temporary directory of 89 bytes | pinned; tip | 49; 49 | 49; 49 |
| descriptor limit 64 | pinned; tip | 45; 35 | 42; 33 |
| descriptor limit 96 | pinned; tip | 11; 3 | 11; 3 |
| descriptor limit 128 | pinned | 6 | 6 |
| temporary directory in a checkout, version 2's files | tip | 1 | 1 |
| one sixteenth of one CPU | tip | 2 | 0 |
| unchanged run (control) | scripted; pinned; tip | 0; 0; 0 | 0; 0; 0, and the tip's verdicts and answers |

299 failures, 292 listed. The prototype's rows were run on the prototype's own build of the test programs; its failing counts equal the tip's in every row.

**Prototype 3, `tightest`, against the tip** (finding `OUTSIDE-explore-deadline-slack`).

| run | `passed` | `tightest`, prototype |
|---|---|---|
| idle: scripted, pinned, tip, 5 runs each | true | `under_a_tenth`, no call named; `report.json` byte for byte equal, 5 of 5 on each |
| tip on 1 CPU alone | true | `under_a_tenth` |
| tip on 1/2; on 1/4 | true; true | `under_a_half`, step 15 of `shared-case-2-outside-a-repository.json`; the same |
| tip on 1/8 | true | `over_a_half`, step 20 of `retired-behind-a-restart.json` |
| tip on 1/16 | false, 2 fail | `over_the_deadline`, step 15 of `shared-case-2-outside-a-repository.json` |
| pinned on 1/16 | true | `under_a_half`, step 20 of `retired-behind-a-restart.json` |

**The tests under the three prototypes together** (the branch at `940afe0ad`). `cargo test --locked -p portable-conformance -p portable-contract --no-fail-fast`: 590 pass, 1 fails, `the_pinned_build_passes_the_suite_but_the_cases_the_manifest_lists`, at `left: "generation:7992121e…33c6"`, `right: "560a3d1a…5b13"`. `cargo test --locked -p daemon --test portable_build --no-fail-fast` (the real-build lane, 56 tests with the seat's own): 53 pass, 3 fail: two hold `build` to the launcher's SHA-256 (`left: "program:19704798…ee1d"`), one counts the calls on a planted launcher, where prototype 2's `--version` is one more. All four turn for prototype 2, on purpose; none turns for prototype 1 or 3 (under prototypes 1 and 3 with the first half of 2 the lane passed 56 of 56). The one construction of a `Report` in `tests/through_client.rs` names the two new members. `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` are clean on the branch.

**What each figure rests on, and its limits.** One host, one evening, one build of each kind; run 1 ten runs a cell, run 2 one run a cell (the side-by-side cells 4 and 16), run 3 one to three. The tip's build is the lane's (debug, development payload), not a release build and not the shipped package. Version 2's directory ran in run 1, in one cell of run 2 and in five of run 3. Nothing here ran through a client or a program (`ThroughClient`, `ThroughProgram`). The starvation is CPU alone: the store's disk was idle and fast (NVMe, xfs). While the starved runs of the prototypes and of version 2's directory ran, the seat's own compiles ran on other CPUs of the host.
