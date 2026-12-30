# A joint test result taken as a measurement (outside seat h368, lens explore, word fields)

This directory and the three test files named below are the prototype and the measurement of one outside seat of the
campaign eid-1, for the source's statement O4.4. They open no pull request, belong to no ticket, and no gate and no
lane runs them. The branch is cut from the default branch at `e39478d2b`.

What the branch holds beside this directory:

- `crates/portable-conformance/tests/outside_h368/mod.rs`: `Timed`, a provider between the suite and a provider that
  keeps every answer under stable names (the seat h358's device) and every call's time, and `measured`, which runs
  a case set through it and writes the report, the answers, the times and one line.
- `crates/portable-conformance/tests/outside_h368.rs`: one run on the scripted provider, the pinned build of
  release 1 or a launcher that the environment names.
- `crates/daemon/tests/portable_build/outside_h368.rs`: one run on a real build of the commit, as the lane of
  `crates/daemon/tests/portable_build.rs` starts it.
- Prototype 1, `crates/portable-conformance/src/suite.rs` and `lib.rs`: the report's member `inconclusive`.
- Prototype 2, `crates/portable-conformance/src/build_provider.rs`: `build` names the generation that serves.

Scripts (each says its usage in its head):

- `one.sh`: one run. `H368_BINS` names a directory that holds the two test programs as `conformance` and `daemon`
  (copies of the files that `cargo test --locked -p portable-conformance --test outside_h368 --no-run` and
  `cargo test --locked -p daemon --test portable_build --no-run` name); `EIDNARA_TEST_SEEDER_BIN` names
  `target/debug/examples/test_seeder`, so that a run starts no cargo.
- `r1-repeat.sh`: the same run N times (repeatability).
- `r2-vary.sh`, `r2b-more.sh`: one condition changed at a time (reproducibility).
- `r3-starve.sh`: the whole run on one CPU shared with K busy loops; `slack.sh`: the largest share of a deadline.
- `p2-prototype-conditions.sh`: the prototype's programs under the conditions that failed a case.
- `serving-exe.sh`: the SHA-256 of the executable of each `eidnara-host serve` of this user.
- `table.sh`: one line a cell of runs 2 and 2b against the base run.

`records/` holds, for each run directory (`r1`, `r2`, `r2b`, `r3`: the tip's suite; `p1`, `p2`, `p3`: the prototype's
programs; `names`: six ways to start two builds under the tip's rule; `names2`: under prototype 2): each run's one
line (`*.line`) and its verdicts (`*.verdicts.tsv`), and `records.tar.gz` with each run's `report.json`,
`answers.jsonl`, `times.tsv`, `setup.tsv` and log. The `*.tsv` files at its top are the scripts' outputs as they were
printed. The runs of the tip's suite were made with the test programs as the first commit of the branch builds them
(their line has no word `inconclusive=`).

`requests/` holds the seat's requests to the lead as filed: the findings and the two parts of the result table.

A run that a descriptor limit failed can leave its daemon running, and that daemon's `stop` fails: the seat ended
those by signal. Give each run a data root and a temporary directory of its own, outside every checkout, with a path
of at most 84 bytes for the data root.
