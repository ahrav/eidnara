OUTSIDE explore: the cut that the ruling names, built: the prototype's last form without the rule for a series that applies, as one patch with its tests

## What I need

Nothing. This is an outside seat's finding for the lead, behind `OUTSIDE-explore-collector-first-page`, which said of this cut "I did not build that cut". The ruling of 08:51 UTC on the result names the input of row 194 as "`d27995ee2d` without the rule for a series that applies". That is no commit of the branch, since the four commits are one line of history. Here it is as one patch against the default branch's file, with what holds on it.

## What I have

Seat h413 (explore, system; statement O2.3), host x86_64, default branch at `408858314f`, branch `eid-outside/eid-1/outside-h413-system`.

**The patch.** `outside/h413-bounds/runs/prototype-last-form-without-the-third-rule.patch` on the branch (and in `~/research/outside/h413/`): `crates/daemon/src/lib.rs` +90 −3 against the default branch's file. It is the branch's last form (`16e87820d3`: the unpaged check as `d27995ee2d` has it, and the first-page rule that opens on retry between two proven routes) less 24 lines: the field `TransformPageSession::applying_route`, `note_applying` and its two calls in `stage`, and the arm of `check_unpaged_transform_pages` for a series that applies; the `Applying` arm of `standing` there reads `None`.

**What holds on it** (built and run once on this host; the working tree was then put back to the branch's head, and the cut is no commit):

- The seat's 18 tests: 17 passed and 1 failed in 67.1 s. The one that fails is the third rule's own, `a_series_that_applies_for_another_reader_holds_no_pass_of_the_sessions_own_route_back`, with the default branch's words (`left: Some("authority_transform_page_in_progress: transform is blocked until all transform pages arrive")`). It goes out with the rule.
- The run of a series that applies reads on the cut as on the default branch: the owner's unpaged pass meanwhile is answered `authority_transform_page_in_progress: transform is blocked until all transform pages arrive`, and a pass behind the store's answer commits. Of the 113 lines of the whole run, 106 are equal to the last form's; 2 are these two refusals, and 5 are capture answers whose job ids change with each run's temporary directory (`outside/h413-bounds/runs/run-census-without-the-third-rule.txt` beside `run-census-prototype.txt`).
- `cargo nextest run --profile ci -p daemon --all-features --locked --lib`: 5017 tests run, 5016 passed, 1 failed (that test), 19 skipped, 109.3 s. `cargo clippy -p daemon --all-features --locked --all-targets -- -D warnings`: 0 lines. `cargo fmt -p daemon -- --check`: nothing.

**What the patch's user takes with it from the branch.** The tests `a_series_of_another_reader_takes_no_pass_from_the_sessions_own_route` (held by the patch, failed by the default branch) and `a_series_of_a_served_route_of_another_reader_is_left_intact` (held by both, failed by the clause of `039e72244e`), in `crates/daemon/src/bounds_census_tests.rs` at the branch's head; the printing tests are the seat's evidence and no part of a change.

**Limits.** In process, debug build, one run. The wire test was not run against a fixture of the cut.
