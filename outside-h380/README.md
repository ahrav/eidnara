# Outside seat h380 (explore, system): the records of its bet

Statement O3.1, default branch at `7230f25668`, host x86_64, 30 and 31 December 2026. This directory stands on
`eid-outside/eid-1/outside-h380-system` alone and lands nowhere.

- `requests/`: the bet, the findings, the table and the result as filed, with the lead's answers that had arrived.
- `linker-census/`: `census.sh` and its run (`run/`): for each workspace crate the functions of its rlib
  (`*-functions.txt`) and those that `eidnara-host` does not hold (`*-unlinked.txt`), with `summary.txt`. A function
  that stands in the first list and not in the second is in the binary. `spend.sh` and its run (`spend-run/`): the
  hunks of the campaign's merged pull requests by whether the binary holds their function. `row-end-names.txt`: the
  ends that `crates/memory-store/src/row_ends.rs` names.
- `kernel-tables/`: the Kernel's 42 tables and every statement of `crates/kernel/src` that inserts into one.
- `prototype-runs/`: the runs of `crates/daemon/tests/shipped_ends.rs` at the tip and under three planted changes,
  with the planted changes as patches.
- `engine-run/`: the runs of `crates/kernel/tests/h380_capture_anchor_under_the_engine.rs`.
- `git-run/`: the run of the test that this seat added to `crates/daemon/tests/git_reconcile.rs`.
- `kernel-suite/`: the time of the Kernel's own test suite by test binary.

The code of the branch is `crates/daemon/tests/shipped_ends.rs` (the prototype), the Kernel test file named above
and one test in `git_reconcile.rs` (the measurements); the rest are records.
