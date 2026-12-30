# The door census of the outside seat h361 (explore, system; statement O2.3)

Read at the default branch's `6bfd10abc` on 30 December 2026, on an x86_64 host, with a debug build of the daemon's
library tests. Nothing here is a product file: the directory holds a seat's measurement, and the test file beside the
daemon's sources is its probe.

- `crates/daemon/src/door_census_tests.rs` holds the probes. From `crates/daemon`:
  `cargo test -p daemon --all-features --locked --lib --no-run`, then
  `../../target/debug/deps/daemon-<hash> door_census_tests --nocapture --test-threads 1`.
  Eleven tests, about 55 s.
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
