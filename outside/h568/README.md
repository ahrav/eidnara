# Outside seat h568 (explore, fields): the word "disposable"

For the source's statement O4.2: a local index of host-owned records is a disposable copy, reconciled for changed and
deleted records after a restart. Read at the default branch's `6925c2742b` on 1 January 2027, on an x86_64 host. This
directory and the seat's changes elsewhere on this branch are measurements and a prototype for the campaign's lead; no
pull request stands behind them, and nothing here is meant to land as it is.

## The question

What does the daemon's copy of a host's records, the references of `host_references`, hold behind reconciliations in
place that a copy made anew of the same records does not hold, and what does throwing the copy away cost and give back?

## What the branch changes

- `crates/daemon/src/kernel_routes/commit.rs`: a read ahead of the commit of one `refer_reference`. A hand-in that is
  equal to the reference that stands is answered from that read and writes nothing.
- `crates/daemon/src/kernel_routes/reference.rs`: `stands_as`, the judgment of that read; a pass of the host over its
  records (`PASS_BEGINS`, `PASS_ENDS`, `Pass`, `name_in_pass`, `sweep`, `END_PART`): the end of a pass retires, 10,000 a
  commit at most and answering `stands` while more are left, each reference of the
  principal that no hand-in named since its beginning. The two ends travel as a `retire` of two reserved keys, so the
  gateway and the contract's crates stand as they are.
- `crates/kernel/src/envelope.rs`: `Envelope::live_decision_ids`, the one read of a scope's live rows of a domain.
- `crates/daemon/tests/portable_build/outside_h568.rs`: the runs, each ignored, each printing rows behind `H568`.

No document, no case file and no wire word is changed. One landed test fails on the prototype, by design of the first
change: `a_hand_in_is_told_by_its_order_and_leaves_a_digest_of_its_operation_key_alone` ("a send is a commit of its
own").

## The runs

The real-process runs need a build that takes the suite's development payload, so the release profile with debug
assertions. `H568_BIN=<path>` names the `eidnara-host` that runs as daemon and gateway, such as a build of the default
branch; unset, the tree's own.

```sh
export CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true
T="cargo test --release --locked -p daemon --all-features --test portable_build"
H568_SIZES=1000 H568_HISTORIES=fresh,changed:1,changed:3,deleted:1,deleted:3,fresh $T h568_copies -- --ignored --nocapture --test-threads=1
H568_SIZES=1000,10000 $T h568_equal_pass -- --ignored --nocapture --test-threads=1
H568_SIZES=1000,10000 $T h568_pass_cost -- --ignored --nocapture --test-threads=1
H568_SIZES=1000 $T h568_disposal -- --ignored --nocapture --test-threads=1
H568_SIZES=10000 H568_WAY=pass $T h568_restart -- --ignored --nocapture --test-threads=1   # journal | again | pass
$T h568_cases -- --ignored --nocapture --test-threads=1
$T h568_guards -- --ignored --nocapture --test-threads=1
H568_ROOTS=<dir> H568_SIZES=100000 $T h568_pass_limit -- --ignored --nocapture --test-threads=1   # over a fresh copy of stage build
H568_SIZES=1000 $T h568_generations -- --ignored --nocapture --test-threads=1
```

`h568_copies` in two stages makes copies side by side and reads them one after the other: `H568_ROOTS=<dir>
H568_STAGE=build` leaves each copy in a directory of its own, and `H568_STAGE=measure` takes its stores up under a new
daemon. `H568_KEEP=1` keeps the copies, `H568_NO_WRITES=1` leaves the writing requests out of the reading, and
`H568_WITH_MEMORY=1` puts one memory into the workspace and gives two other readers a memory and a reference each ahead
of the reading.

## What is here

- `records/`: what each run printed. `copies-1000-a-tip-*.log` the first six copies of 1,000; `measure-final-q1.log` the
  copies of 0 to 100,000 read with nothing beside them; `measure-with-memory-*.log` the same stores with memory in the
  workspace; `equal-*.log` the pass of equal hand-ins by build and size; `pass-cost-*.log`, `restart-10000-q*.log`,
  `cases-*.log`, `guards-*.log`, `pass-limit-*.log` the prototype's runs beside the tip's; `measure-writes-q1.log` what a write takes by copy; `disposal-tip-1000-*.log` and `generations-tip-1000-q1.log` the ways to throw a
  copy away; `suites-proto2.log` and `suites-proto3.log` the landed suites on the prototype, `gates-head.log` the gates
  at the head. `proto2` is the build at `08c1aac1bb`, `proto3` the head, whose end of a pass goes in parts. A name that
  ends in `-a` was taken while the
  seat's other copies were being written to the same disk, and one in `-q1` or `-q2` with nothing else of the seat's
  at work.
- `scripts/`: the scripts that started the runs. They name paths of the seat's own host.
- `requests/`: the seat's requests to the lead as they stood at its end, with the answers that had come.
