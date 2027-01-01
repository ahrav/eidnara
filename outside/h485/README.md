# Outside seat h485 (use, ergonomics): the contract's paragraph on an index of a host's records, held to the published cases

For the source's statement O4.2: a local index of host-owned records is a disposable copy, reconciled for changed and
deleted records after a restart. Read at the default branch's 103c6626f2 on 31 December 2026 and 1 January 2027, on an
x86_64 host. This directory and the seat's changes elsewhere on this branch are a prototype for the lead; no pull
request stands behind them.

## What is here

- `run.sh`: from the root of a checkout, builds the example `h485_table` of the conformance crate and runs every
  published case file of `crates/portable-conformance/fixtures` and `fixtures-version-2`, and the files of `cases/`,
  against the suite's scripted provider under each trial. One record a trial goes to `records/`.
- `cases/`: five case files in the suite's grammar that the published provider passes and that fail the six trials
  which pass all 135 published cases.
- `cases-lost-copy/`: one case file with the same expectations for a provider that kept its references behind a restart
  and for one that dropped them.
- `cases-host-restart/`: one case file of a host whose count of orders fell back behind its own restart.
- `cases-behind-references/`, `cases-behind-records/`, `cases-stale-records-behind-a-restart/`: three probes of what the case grammar can state of a copy that is
  behind a host's records.
- `records/`: what each run printed. `crate-tests.<trial>.txt` holds the result lines of
  `H485_INDEX=<trial> cargo test --locked -p portable-conformance --no-fail-fast`; `real-build-*.txt` those of
  `cargo test --locked -p daemon --test portable_build h485 -- --nocapture`.

## What else the branch changes

- `crates/portable-conformance/src/scripted.rs`: the switch. The environment variable `H485_INDEX` names one way in
  which the scripted provider keeps a copy of a host's records across the case step `{"store":"restarted"}`; unset, the
  provider is the published one. It is an instrument of this seat and is not meant to land.
- `crates/portable-conformance/examples/h485_table.rs`: the driver that `run.sh` runs.
- `crates/portable-conformance/src/suite.rs` and `tests/suite.rs`: a prototype of one sentence of the runner, which
  names what differs where a Find is held equal to an earlier one.
- `crates/daemon/tests/portable_build.rs`: one test that runs `cases/` on a real build of this commit.

## The trials

`ref-*` act on the references of `host_references`, `rec-*` on the candidates of `host_records`. The request
`OUTSIDE-use-table` of the seat holds each with its counts and the runner's words.
