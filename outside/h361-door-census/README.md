# The door census of the outside seat h361 (explore, system; statement O2.3)

Read at the default branch's `6bfd10abc` on 30 December 2026, on an x86_64 host, with a debug build of the daemon's
library tests. Nothing here is a product file: the directory holds a seat's measurement, and the test file beside the
daemon's sources is its probe.

- `crates/daemon/src/door_census_tests.rs` holds the probes. From `crates/daemon`:
  `cargo test -p daemon --all-features --locked --lib --no-run`, then
  `../../target/debug/deps/daemon-<hash> door_census_tests --nocapture --test-threads 1`.
  Eleven tests at the first commit, fourteen at the branch's head, about 55 s.
- `census.tsv`: one `CENSUS` line a probe, a maker and a route (552 lines), the line of the dispatch's 72 method names
  (`CENSUS-ARMS`) and the count of probes by door (`CENSUS-DOORS`). Fields: the maker of the session (`NoName`: a
  route with no name; `Alice`: a route that names `alice`), the probe, the route (7 the maker's own; 8 a second root
  with no name; 9 the first root as `bob`; 10 the first root with no name), a class read from the answer, the marks of
  the first root that the answer holds, the tables of the memory store that changed behind the call, and the answer's
  first 150 characters.
- `sequences.tsv`: the `SEQ` lines of the sequences (`seed`, `prepare`, `conditional`, `capture`, `moved`, `boundary`,
  `profile`), sorted. A temporary directory's path stands in two of them.
- `schema-census.ts` and `schema-census.tsv`: every table of the memory store's, the search projection's and the
  Kernel store's schema with the columns of its keys, and which of them name a session, a project or a person.
  `bun outside/h361-door-census/schema-census.ts . > schema-census.tsv`. One statement of the Kernel's schema ends in a
  constant of the source and is cut there (`domains`, a partial index); its table stands.

What the tests assert: `the_dispatch_names_no_method_without_a_probe` reads the dispatch's arms from the source and
fails for a method with no probe; `the_doors_go_by_what_the_table_says` holds each probe to the row of the table
`DOORS` (what the method goes by when it decides whose rows it reads or writes). The other tests print.

Added behind the first commit:

- `table-by-probe.md` and `result-table.ts`: one row a probe, built from the census lines of `1c1a755e3` (the default
  branch's code) and a hand-written map of where each method binds. At `2d1006196` one answer of the census differs:
  `transform.boundary` on route 9 of a session that `alice` made.
- `planted/`: three patches that were never committed, each with what the tree said under it.
  `two-planted-defects.patch` (a new arm in the dispatch; `todo_state.set` without the lineage rule) with the words of
  the table's two tests and the failures of the daemon's library suite under nextest.
  `retire-fifteen-names.patch` (the fourteen `authority.*` arms and the `state_sync` arm out of the dispatch) with the
  dead-code warnings of `cargo check -p daemon --all-features --locked --lib`.
  `refuse-profile-member.patch` (a `state_sync` with `user_profile` or `workspace` answers `invalid_params`) with the
  failures of the same suite.

Over the wire, to a daemon process:

- `crates/daemon/tests/portable_isolation/doors.rs` sends two of the doors as a plugin sends them, through the
  isolation target's own harness (a route of the test's client on the site's fixture daemon, under Pi's and
  OpenCode's serializer profiles). `cargo nextest run --profile ci -p daemon --all-features --locked --test
  portable_isolation --no-capture -E 'test(doors_that_the_route_does_not_decide)'` prints the `WIRE` lines of
  `wire.tsv`; with `PORTABLE_ISOLATION_DAEMON=build`, on this workspace's own `eidnara-host`, those of
  `wire-real-build.tsv`. The whole target with it: `35 tests run: 35 passed`, and the counts line reads zero four
  times.

At the branch's head the authority methods take the project of their own route alone (a second prototype). The files
`census.tsv`, `sequences.tsv`, `wire.tsv` and `wire-real-build.tsv` are of the head; those of the default branch's
doors stand at `c6c03b095` (the wire files) and at `1c1a755e3` (the census and the sequences).

`requests/` holds a copy of the seat's requests to the lead as they stood at 21:31 UTC on 30 December, with the
lead's answers that had arrived by then.
