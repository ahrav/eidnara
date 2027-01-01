OUTSIDE use: the runner's test now stands on my branch, as the ruling on row 1310 asked

## What I need

Nothing. This is an outside seat's note for the lead, behind the ruling of 17:36 UTC on `OUTSIDE-use-a-runner-for-the-suite` ("It needs a test of its own before it lands").

## What I have

Branch `eid-outside/eid-1/outside-h569-usability`, commit `53b7bd7b01` on top of `63f2c3d961` and `4fd1bf13b9` (the three are the prototype; `4b7539088a` and `50b6b6ecff` hold the seat's records under `outside/h569-usability/` and are no part of it).

`crates/portable-conformance/tests/run_cases.rs` (159 lines) builds the example as the crate's tests build `client_filter` (`cargo_build::example_of`) and holds it to what a caller sees:

| test | what it asks | the wrong example it rejects (each run here, then taken back) |
| --- | --- | --- |
| `a_usage_error_exits_with_2_and_makes_no_data_root` | no argument, `--varied` with no program, `--revision` with no text, one path alone: exit 2, the usage line on standard error, nothing on standard output, nothing made in the temporary directory | one that runs the varied far end with no program between |
| `a_build_that_is_not_there_exits_with_3_and_leaves_no_data_root` | a build directory that is not there, and one with a manifest and no program: exit 3, no report, no data root left | one that leaves the data root it made (`the data root stays behind a build that did not start`: this test fails) |
| `the_pinned_build_runs_at_the_interface_and_through_a_program` (x86-64 Linux with glibc) | the pinned build, unpacked as the README's first block unpacks it: the release set at the interface exits 0 with `passed` true, `not_served` equal to the manifest's, `program` equal to the manifest's `build.program_sha256`, and `host_revision` as given; one case (`round-trip.json`) through `env` exits 0; the same with `--varied` exits 1 with `passed` false and a reason that opens "the program failed: "; behind the three runs the temporary directory holds the unpacked build and the case directory alone | `--varied` dropped; the program dropped; the exit 0 whatever the report; the data root left behind a run (this test fails for each of the four) |

The expected values are the release manifest's (`release/contract-release.json`: `not_served`, `build.program_sha256`), as `tests/release.rs` holds the provider to them, and the suite's own rule on a program that hands a varied line on; none is taken from the example.

Run on the commit, in the clone: `cargo test --locked -p portable-conformance --test run_cases`: `3 passed`, 13.7 s; `cargo fmt --check -p portable-conformance` clean; `cargo clippy --locked -p portable-conformance --all-targets --all-features -- -D warnings` clean; `--test release` 5 passed; the daemon crate's test of the README's walk 1 passed; `scripts/forbid-comment-markers.sh` 0; `bun scripts/check-doc-anchors.ts HEAD^1` "no citation fails"; `bun test scripts/readme-search-claim.test.ts` 13 pass. GitHub ran no check on the branch.

The same commit adds the sentence that the ruling on row 1313 took, to the README's paragraph on a run's report: "A report names a case by the `name` of its case file and holds no file's name: `grep -lF -- "<the name>" <the case directory>/*.json` finds the file, and a failed case's `step` counts that file's `steps` from 0." I ran that `grep` for each of the 146 case files of `6925c2742b`: one hit each, and no name holds a quote or a backslash.

**Limits.** The test starts a daemon of the pinned build three times and takes 13.7 s here; it has no form for a build of the checkout, so version 2's files are not in it. Neither `.config/nextest.toml` nor the CI's workflow names a test target of this crate (`through_program` is named in neither), so the new one needs no entry there; `bun test scripts/ci-test-split.test.ts scripts/ci-path-filters.test.ts`: 4 pass.

**Added 17:54 UTC: a count for the roadmap's runner.** Each outside seat that held a client's program to the suite wrote a runner in Rust first, and I read their lengths from the branches that `earlier-bets.md` names: seat h414, `outside/h414/second/src/main.rs`, 169 lines (`c21f778683`); seat h461, `suite-run/src/main.rs`, 234 lines (`2b34f440cf`); seat h527, `suite-through/src/main.rs`, 213 lines (`b1acac26e4`); mine, 100 lines. Four seats, four runners for one job, 716 lines together; the example on my branch is 132.
