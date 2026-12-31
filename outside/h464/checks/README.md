# The checks of the prototype, as they ran on this host

- `cargo-test1`: the first commit's test, first run (1 passed). `cargo-test-mutant`: the same test with `marks` taking
  the place for a shell line's (fails). `cargo-test2`: `cargo test -p daemon --lib --locked transient` (88 passed).
  `cargo-test3.log`: `... codec::` (86 passed). `cargo-test4.log`: the allocation test (5 passed). `cargo-clippy.log`:
  clippy on `daemon` and `memory-store` with `-D warnings`. `cargo-test-all`: the daemon's library suite on the first
  commit's tree (5188 passed, 0 failed, 18 ignored).
- `cargo-test5`: both tests on the second commit's tree (2 passed). `cargo-test-mutant2.log`: the second test with the
  cut taken out of `memory.capture` (fails). `cargo-clippy2.log`, `cargo-test6.log`: clippy and the allocation test on
  the second commit's tree. `cargo-test-all2`, `cargo-test-all3`: the library suite on the second commit's tree, the
  last one behind the last edit of the two documents (5189 passed, 0 failed, 18 ignored each). `cargo-test7.log`: the
  wire digest test of `host-runtime`.

A file named `*.lines.txt` holds the lines of a long log that name a test, a result, a panic or an exit; the whole
logs held the daemon's own output of each test and were not kept.
