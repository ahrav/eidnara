# Outside seat h529 (explore, fields): a level of the copy of a host's records

For the source's statement O4.2: a local index of host-owned records is a disposable copy, reconciled for changed and
deleted records after a restart. Read at the default branch's `e2a98aa3ad` on 1 January 2027, on an x86_64 host. This
directory and the seat's changes elsewhere on this branch are a prototype and its measurements for the campaign's lead;
no pull request stands behind them, and nothing here is meant to land as it is.

## The idea

The contract gives a host two acts on the daemon's copy of its records, `refer` and `retire`, and no reading of the
copy, so a host reconciles behind a restart without seeing the result. The prototype gives the copy a level: the
exclusive or, over the references that stand for one principal, of the SHA-256 of the key and then each field, each
behind its length in bytes as a little-endian u64. The daemon keeps it in memory, moves it at each commit of a
reference and reads it from the rows where it keeps none. A Find may state the host's own level in `level`, and
`host_references` then reports `current` where the two were equal when the Find began, and `stale` as before where
they were not or where the Find states none.

## What the branch changes

- `crates/kernel/src/envelope.rs`: `Envelope::live_decision_payloads`, the one read of a scope's live decisions of a
  domain. `crates/kernel/src/commit_read.rs`: `KernelStore::incarnation` is public.
- `crates/daemon/src/kernel_routes/reference.rs`: `Level`, `Moved`, the kept levels of each store and `level_at`.
  `commit.rs`: a commit of a reference holds its store's levels and settles its move; a project's delete drops them.
  `show.rs`: `kernel.project.show` with `"references": true` answers the level and the count in place of its numbers.
- `crates/portable-gateway/src/serve.rs`: a Find's member `level` is read ahead of the contract's decoder.
  `lib.rs`: `Gateway::find_stating`. `find.rs`: the ask ahead of the first page and the word of the report.
  `route.rs`: `Daemon::level`, with a default for an implementation that keeps none.
- `crates/daemon/tests/workspace_lifecycle/outside_h529.rs`: three tests of the rule, which run with the suite.
- `crates/daemon/tests/portable_build/outside_h529.rs`: one test of the rule on real processes, which runs with the
  suite, and three ignored runs that print rows behind `H529`.

No document, no case file and no wire word of the contract's own crates is changed. A Find that states no level is
answered as on the default branch.

## The runs

The real-process runs need a build that takes the suite's development payload, so the release profile with debug
assertions:

```sh
export CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true
cargo test --release --locked -p daemon --all-features --test portable_build h529_cases -- --ignored --nocapture --test-threads=1
cargo test --release --locked -p daemon --all-features --test portable_build h529_the_kept -- --ignored --nocapture --test-threads=1
H529_SIZES=1000,10000 cargo test --release --locked -p daemon --all-features --test portable_build h529_costs -- --ignored --nocapture --test-threads=1
```

`H529_BIN=<path>` runs another `eidnara-host` as the daemon and the gateway, such as a build of the default branch;
`H529_NO_LEVEL=1` leaves the later Finds that state a level out of the cost run; `H529_CASES=level,away` names cases.

## What is here

- `records/`: what each run printed, with `INDEX.md`, which names the build behind each file. `cases-*.log` are the
  cases on the tip's build and on the prototype's, `costs-*.log` the cost runs by build, size and run,
  `two-writers-*.log` and `rule-tests-*.log` the two checks of the kept level, `gates-991cb3e4c0.txt` the repository's
  gates and the landed suites on this branch.
- `requests/`: the seat's requests to the lead as they stood at its end, with the answers that had come.
- `costs.sh`, `chain.sh`, `gates.sh`, `suites.sh`: the scripts that started the runs and the gates. They name paths of
  the seat's own host.
