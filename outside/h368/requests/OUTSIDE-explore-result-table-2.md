OUTSIDE explore: the result table of seat h368, part 2: the run on a share of one CPU (run 3), the six ways to start two builds, and the two prototypes against the tip

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h368 (explore, fields; O4.4), host x86_64, default branch at `e39478d2b`, branch `eid-outside/eid-1/outside-h368-fields`. Part 1 is `OUTSIDE-explore-result-table`. The providers, the digests and the words "verdicts" and "answers" are those of part 1.

**Run 3: the release's 49 files, the whole run held to one CPU that K busy loops share with it** (`outside/h368/r3-starve.sh <out> <cpu> <K>...`; `outside/h368/slack.sh` for the last column). The share is the time of an answered call over its `deadline_ms`.

| K | share of one CPU | provider | runs | pass / fail / not served | verdicts and answers against run 1 | wall time | largest share of a deadline, by run |
|---|---|---|---|---|---|---|---|
| 0 | 1 | pinned | 1 | 37 / 0 / 12 | equal | 8.8 s | 0.004 |
| 1 | 1/2 | pinned | 1 | 37 / 0 / 12 | equal | 12.4 s | 0.069 |
| 3 | 1/4 | pinned | 1 | 37 / 0 / 12 | equal | 28.0 s | 0.189 |
| 7 | 1/8 | pinned | 1 | 37 / 0 / 12 | equal | 68.4 s | 0.150 |
| 15 | 1/16 | pinned | 1 | 37 / 0 / 12 | equal | 146.8 s | 0.462 |
| 31 | 1/32 | pinned | 1 | 37 / 0 / 12 | equal | 325.6 s | 0.560 |
| 0 | 1 | tip | 1 | 40 / 0 / 9 | equal | 13.0 s | 0.050 |
| 1 | 1/2 | tip | 1 | 40 / 0 / 9 | equal | 18.7 s | 0.196 |
| 3 | 1/4 | tip | 1 | 40 / 0 / 9 | equal | 39.3 s | 0.469 |
| 7 | 1/8 | tip | 3 | 40 / 0 / 9, 3 of 3 | equal, 3 of 3 | 85.6 to 87.5 s | 0.852, 0.860, 0.783 |
| 9 | 1/10 | tip | 2 | 38 / 2 / 9, 2 of 2 | other verdicts (`12b31e07…`), 2 of 2 | 108.6, 110.9 s | over: 1.100, 1.059 |
| 11 | 1/12 | tip | 2 | 38 / 2 / 9, 2 of 2 | other verdicts, the same | 130.6, 131.2 s | over: 1.160, 1.098 |
| 15 | 1/16 | tip | 3 | 38 / 2 / 9, 3 of 3 | other verdicts, the same | 177.2 to 179.2 s | over: 1.095, 1.160, 1.134 |
| 31 | 1/32 | tip | 1 | 38 / 2 / 9 | other verdicts, the same | 372.6 s | over: 1.060 |

The eight failing runs fail the same two files at the same steps with the same words (`retired-behind-a-restart.json` step 20, "the Read answers unavailable, not Content"; `shared-case-2-outside-a-repository.json` step 15, "the Read answers unavailable, not Changed"), and every other recorded answer equals run 1's. The largest share is the same call on both builds at every K: the first Read on a gateway bound behind `{"store": "restarted"}`. Finding: `OUTSIDE-explore-deadline-slack`.

**The six ways to start two builds** (the release's 49 files, one run each; finding `OUTSIDE-explore-build-names-the-launcher`).

| way to start | build that served | `build`, tip's suite | `build`, prototype | pass / not served / calls | answers | SHA-256 of the executable that served |
|---|---|---|---|---|---|---|
| `BuildProvider::from_release` | release 1 | `560a3d1a…5b13` | `generation:7992121e…33c6` | 37 / 12 / 381 | `ddc8c9d8…b793` | `18d4e5c6…82e0` |
| `BuildProvider::new` over the build's `payload/bin/eidnara-host` | release 1 | `18d4e5c6…82e0` | `generation:7992121e…33c6` | 37 / 12 / 381 | `ddc8c9d8…b793` | `18d4e5c6…82e0` |
| `new` over wrapper A | release 1 | `94c64f2c…4b20` | `generation:7992121e…33c6` | 37 / 12 / 381 | `ddc8c9d8…b793` | `18d4e5c6…82e0` |
| `new` over wrapper B | release 1 | `481444df…5dfc` | `generation:7992121e…33c6` | 37 / 12 / 381 | `ddc8c9d8…b793` | `18d4e5c6…82e0` |
| `new` over wrapper B | tip | `481444df…5dfc` | `481444df…5dfc` | 40 / 9 / 399 | `8632591d…7320` | `19704798…ee1d` |
| the lane's seeding launcher | tip | `e9a74f31…bc81` | `e9a74f31…bc81` | 40 / 9 / 399 | `8632591d…7320` | `19704798…ee1d` |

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

**The tests under both prototypes.** `cargo test --locked -p portable-conformance -p portable-contract --no-fail-fast`: 590 pass, 1 fails, `the_pinned_build_passes_the_suite_but_the_cases_the_manifest_lists`, at `left: "generation:7992121e…33c6"`, `right: "560a3d1a…5b13"`: the test that holds `build` to the manifest's sum, which prototype 2 turns on purpose. One construction of a `Report` in `tests/through_client.rs` needed the new member. `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` are clean on the branch.

**What each figure rests on, and its limits.** One host, one evening, one build of each kind; run 1 ten runs a cell, run 2 one run a cell (the side-by-side cells 4 and 16), run 3 one to three. The tip's build is the lane's (debug, development payload), not a release build and not the shipped package. Version 2's directory ran in run 1 and in one cell of run 2 alone. Nothing here ran through a client or a program (`ThroughClient`, `ThroughProgram`). The starvation is CPU alone: the store's disk was idle and fast (NVMe, xfs).
