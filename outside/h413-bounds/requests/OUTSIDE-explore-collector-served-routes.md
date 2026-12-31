OUTSIDE explore: against my own prototype: the first clause of `039e72244e` ends the series of a route that the daemon serves, where the reader differs; its refinement is `d27995ee2d`

## What I need

Nothing. This is an outside seat's finding for the lead. The ruling on `OUTSIDE-explore-collector-prototype` takes "the two clauses of `039e72244e` and its test" as the input of ticket T1. This request says what the first of those clauses changes beside what it was built for, by a run, and names the commit that takes that change out. T1's input should be the clause in its last form (`d27995ee2d`), or carry this as a stated change of behavior.

## What I have

Seat h413 (explore, system; statement O2.3), host x86_64, default branch at `408858314f`, branch `eid-outside/eid-1/outside-h413-system` at `8c6cb50af1`.

**What the clause missed.** The first clause let an unpaged pass through, and ended the series that stood, wherever the series' route was bound through another reader (`bound.reader().reader_key() != reader`). I had read "another reader" as "a route that the lineage rule refuses". It is not: a session that a route with no name made is served to a route at the same root that names a person (step 1 of the run below). Those two are routes of two readers, and the daemon serves both the session. Between them the wire document's rule is the right one: "A live collection from another route is left intact" (`docs/host-wire-protocol.md:4265`).

**The run** (`bounds_census_two_served_routes_of_two_readers_and_a_series_between_them`; route 7 made the session and names nobody, route 9 is `bob` at the same root):

| step | default branch's `lib.rs` | at `abc1a330ba` (the first clause as taken) | at `d27995ee2d` |
| --- | --- | --- | --- |
| 1 bob's unpaged pass | `"committed":true` | the same | the same |
| 2 bob's page 0 of 2 | `"staged":true` | the same | the same |
| 3 the no-name route's unpaged pass meanwhile | `authority_transform_page_in_progress: transform is blocked until all transform pages arrive` | `"committed":true`, and the daemon's line `transform_page_collection_discarded session=ses staged_pages=1 trigger=unpaged_pass` | as the default branch |
| 4 bob's page 1 of 2 | `"committed":true` | `authority_transform_page_attempt_mismatch: transform page generation or envelope changed during collection` | as the default branch |

So the clause as taken turned who yields between two served routes: the paged one sends its series again where, on the default branch, the unpaged one waits. Nothing is lost and nothing crosses, but it is a change of the wire's behavior that the clause was not built for and that no test of the tree holds: the tree's page tests bind their sibling routes through one reader.

**The refinement** (`d27995ee2d`, `crates/daemon/src/lib.rs` +40 −24 against `abc1a330ba`; the whole prototype against the default branch's file is +111 −3): the two rules of the unpaged check (a collection that is ended, a series that applies and holds nothing back) hold for a route of another reader for which this process holds the session proven by no accepted pass (`process_serves`). A route that the lineage rule refuses is such a route. The proof is read with no lock of the pages held, and the route is held against the series once more under that lock. The rule for a first page (`handle_transform_page_value`) is as it was in `039e72244e`: it already asked `process_serves` of both routes.

**Measured.** One whole run of the seat's 17 tests on the default branch's `lib.rs` and on the head (`outside/h413-bounds/runs/run-census-default-branch.txt`, `run-census-prototype.txt`): 15 passed and 2 failed in 66.6 s (the two tests that hold the prototype against a refused route), 17 passed in 67.0 s. The new test `a_series_of_a_served_route_of_another_reader_is_left_intact` is held by the default branch and by `d27995ee2d`; the clause of `039e72244e` fails it (the run of 08:07 UTC at `abc1a330ba`, `runs/run-two-served-routes-at-abc1a330ba.txt`). The runs of a refused route read at `d27995ee2d` as they did before: the owner's unpaged pass commits behind a parked foreign page, the owner's series commits behind a foreign first page, the owner's pass waits for the store while a foreign series of one page applies. `cargo nextest run --profile ci -p daemon --all-features --locked --lib`: 5016 tests run, 5016 passed, 19 skipped, 111.6 s. `cargo clippy -p daemon --all-features --locked --all-targets -- -D warnings`: 0 lines. The 46 `BOUND` lines of the run at `a34beef33f` stand unchanged in the whole run on the default branch's file.

**What the last form still changes for a served route.** Behind a restart of the daemon this process holds no route proven until its first accepted pass. In that time a series of a served route of another reader can be ended by the other served route's unpaged pass, as in the middle column, and is sent again; two routes of one reader are not touched. I did not run this.

**Against myself.** I filed `OUTSIDE-explore-collector-prototype` with "no new refusal" and the tree's suite green, and both were true; what I had not asked was which routes of another reader the daemon serves. The suite could not tell me, since it has no such pair, and the census's own sites named the owner in the one case and gave the second route another root in the other.

**Limits.** Debug builds. The run of two served routes is in process alone. The wire test (`crates/daemon/tests/bounds_census_wire.rs`) ran once more against a fixture daemon process built at `d27995ee2d` (SHA-256 `65ccf599…`): at both of its sites, which are refused routes, the owner's unpaged pass behind the foreign page reads `"committed":true` (`runs/wire-head-fixture-d27995ee2d.log`).
