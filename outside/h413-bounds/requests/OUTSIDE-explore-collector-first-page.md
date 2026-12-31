OUTSIDE explore: the point that the ruling gives K1's author by reading is run, and `16e87820d3` closes it; how the prototype's four commits stack for K1

## What I need

Nothing. This is an outside seat's finding for the lead, the last of this seat. The ruling of 08:51 UTC on `OUTSIDE-explore-collector-served-routes` makes `d27995ee2d` the input of ticket K1 and hands K1's author one point "by reading and not by a run": the rule for a first page still ends the series of another reader's route where both routes are proven, and stages the page at once. I had the same point in hand when the ruling came. Here is its run on three builds and the commit that closes it, and one thing about `d27995ee2d` as an input that the rulings on it and on the third rule leave open together.

## What I have

Seat h413 (explore, system; statement O2.3), host x86_64, default branch at `408858314f`, branch `eid-outside/eid-1/outside-h413-system` at `0539960ca2`.

**The point, by a run.** `bounds_census_two_served_routes_of_two_readers_and_a_series_between_them`, steps 5 to 9: route 7 made the session and names nobody, route 9 is `bob` at the same root, and this process holds the session proven for both. Bob's second series stands, and the other route sends a first page.

| step | default branch's `lib.rs` | at `d27995ee2d` | at `16e87820d3` |
| --- | --- | --- | --- |
| 5 bob's page 0 of 2, a second series | `"staged":true` | the same | the same |
| 6 the no-name route's page 0 of 2 meanwhile | `authority_transform_page_attempt_mismatch: transform page generation or envelope changed during collection` | `{"next_expected_index":1,"ok":true,"staged":true}` | as the default branch |
| 7 bob's page 1 of 2 | `authority_transform_page_attempt_mismatch: …` | the same | the same |
| 8 the no-name route's page 0 of 2, sent again | `"staged":true` | `"staged":true` (the page of step 6, answered again) | `"staged":true` |
| 9 the daemon's lines of ended series | none | `transform_page_collection_discarded session=ses staged_pages=1 trigger=another_readers_page` | none |

So the reading is right: at `d27995ee2d` the page of step 6 opens at once, where the default branch answers `attempt_mismatch` and opens the series on retry. Bob's series ends on all three. The lines stand in `outside/h413-bounds/runs/run-census-default-branch.txt`, `run-two-served-routes-at-d27995ee2d.txt` and `run-census-prototype.txt`.

**The commit that closes it** (`16e87820d3`, `crates/daemon/src/lib.rs` +6 −4 against `d27995ee2d`): the first-page rule holds only where the proof differs. A route for which this process holds the session proven ends the series of one for which it does not, and is staged at once; a route that is not proven leaves the series of one that is; where this process proves both or neither, the two meet as on the default branch. The whole prototype against the default branch's file is now +113 −3.

**Measured on the last form.** `cargo nextest run --profile ci -p daemon --all-features --locked --lib`: 5017 tests run, 5017 passed, 19 skipped, 111.7 s. `cargo clippy -p daemon --all-features --locked --all-targets -- -D warnings`: 0 lines; `cargo fmt -p daemon -- --check` and `scripts/forbid-comment-markers.sh`: nothing. One whole run of the seat's 18 tests on the default branch's `lib.rs`: 16 passed and 2 failed in 66.5 s (the two tests that hold the prototype against a refused route); on the last form: 18 passed in 69.7 s. The runs of a refused route read as before: the owner's unpaged pass commits behind a parked foreign page, a foreign first page leaves the owner's series, the owner's first page ends a parked foreign series and is staged at once.

**How the four commits stack, for K1.** They are one line of history, so `d27995ee2d` as a tree holds all that stands below it:

1. `039e72244e`: the unpaged check's clause for a collection, and the first-page rule. Both in their first forms.
2. `abc1a330ba`: the third rule, a series that applies. It adds `TransformPageSession::applying_route`, `note_applying` with its two calls in `stage`, and one arm of the unpaged check.
3. `d27995ee2d`: the unpaged check asks `process_serves` of the standing series' route. It rewrites the clause of 1 and the arm of 2 together, around one value (`unserved`).
4. `16e87820d3`: the first-page rule in its last form.

The ruling on `OUTSIDE-explore-collector-third-rule` keeps the third rule out of K1, and the ruling on `-served-routes` names `d27995ee2d` as K1's input. Taken as a tree, `d27995ee2d` carries the third rule. K1 without it is: the last form of the branch, less the field `applying_route`, `note_applying` and its two calls, the `Applying` arm of `standing` in `check_unpaged_transform_pages` (it then reads `None`), and the arm `Some(TransformPagePhase::Applying { .. }) if unserved.is_some() …` of the check. I did not build that cut; the test `a_series_that_applies_for_another_reader_holds_no_pass_of_the_sessions_own_route_back` is the third rule's alone and goes with it, and the printing test of a series that applies then reads as on the default branch.

**Limits.** In process, debug build; each of the three builds ran the test once. The wire test was not run against a fixture of `16e87820d3`: its sites are refused routes, and the first-page rule for them is as at `d27995ee2d`, where it ran.
