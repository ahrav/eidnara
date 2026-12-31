# Outside seat h427 (explore, fields): is a case's verdict a function of the case and the build alone?

The seat's bet, for the source's statement O4.4, 31 December 2026, host x86_64, default branch read at
`0826bd0a30d993465cb880482994c2e49a7394cc`. This branch opens no pull request. Its requests to the lead stand under
`requests/` as filed; this page says where the code and the records are and how to run them again.

## The question

A build system may shard a test, run it in any order and keep its result only where the result is a function of declared
inputs. The conformance suite keeps state across the cases of one run (the versions that Bind answers have told of, the
handles and work ids issued, a retention class and a listing held as constants of the build), so a case's verdict in a
report is decided by the run. The seat measured where that shows, and prototyped a suite in which it does not.

## What stands where

- `crates/portable-conformance/src/suite.rs`: `run_asking`, beside `run`. Where a failed case needs a version of which
  no answer of the run has told, the run asks the build once (`ask_versions`): one added Bind, on a store and a
  gateway of its own behind the last case, that offers a version no build serves; only a checked
  `unsupported_version` refusal is heard, and a run in which no failed case needs to know sends no call more than
  `run`. A rule between the answers of two cases is the run's finding, named with both cases in the report's
  `across_cases` (`between`), and a case's own answers are held to each other first, so that a case whose own bindings
  disagree fails by itself. `run` is as on the default branch but for the order of the words in one reason
  (`in_one_order`).
- `crates/portable-conformance/tests/outside_h427.rs`: the arrangements on the scripted provider and the pinned build,
  the places in a run, the planted faults, the same through a client and through a program in a client's place, and
  four tests that hold the prototypes in every run of the crate's tests (seven mutants of the prototype each fail one
  of them, `records/mutants/`).
- `crates/portable-conformance/tests/outside_h427/arrange.rs` and `planted.rs`: the arrangements, the tables, the shards'
  merge, and the scripted provider with one planted fault.
- `crates/daemon/tests/outside_h427_real.rs`: the same on a real build of this crate's `eidnara-host`, the time of a
  directory in one piece and in shards, and a trace of the operator's commands.
- `records/`: the tables of each run, by directory (`-asking` is the prototype's column, `fixtures-changed` the other
  way to the same end, `tests/` the crate's tests under each), and the reports that a request quotes.

## Running it again

Each measurement does nothing unless `H427_OUT` names a directory for its tables. From the checkout's root:

    H427_OUT=<dir> cargo test --locked --release -p portable-conformance --test outside_h427 -- --exact a_case_keeps_its_verdict_in_every_arrangement_on_the_scripted_provider
    H427_OUT=<dir> H427_PHASE=pinned cargo test --locked -p portable-conformance --test outside_h427 -- --exact a_case_keeps_its_verdict_in_every_arrangement_on_the_pinned_build
    H427_OUT=<dir> H427_PHASE=planted cargo test --locked --release -p portable-conformance --test outside_h427 -- --exact a_fault_between_two_bindings_by_the_arrangement_that_shows_it
    H427_OUT=<dir> H427_PHASE=position cargo test --locked --release -p portable-conformance --test outside_h427 -- --exact a_case_keeps_its_verdict_at_every_place_of_a_run_on_the_scripted_provider
    H427_OUT=<dir> H427_PHASE=wrappers cargo test --locked --release -p portable-conformance --test outside_h427 -- --exact the_arrangements_through_a_client_and_through_a_program
    cargo build --locked -p daemon --features test-support --example test_seeder
    export EIDNARA_TEST_SEEDER_BIN=$PWD/target/debug/examples/test_seeder
    H427_OUT=<dir> H427_PHASE=arrange cargo test --locked -p daemon --test outside_h427_real -- --exact a_case_keeps_its_verdict_in_every_arrangement_on_a_real_build
    H427_OUT=<dir> H427_PHASE=time cargo test --locked -p daemon --test outside_h427_real -- --exact the_time_of_a_directory_in_one_piece_and_in_shards_on_a_real_build
    H427_OUT=<dir> H427_PHASE=position cargo test --locked -p daemon --test outside_h427_real -- --exact a_case_keeps_its_verdict_at_every_place_of_a_run_on_a_real_build
    H427_OUT=<dir> H427_PHASE=trace H427_TRACE_FILES=erased-behind-a-restart.json,deleted-beside-a-workspace.json cargo test --locked -p daemon --test outside_h427_real -- --exact the_operators_commands_of_a_case_by_their_answers_on_a_real_build --nocapture

`H427_RUN=asking` in front runs the prototype in the suite's place; `H427_THROUGH=program` puts `env` between the suite
and the pinned build; `H427_V2_DIR=<dir>` takes a changed copy of version 2's directory (the fifteen files of
`records/fixtures-changed/files/` over a copy of the tree's); `H427_SEEDS`, `H427_WORKERS`, `H427_ROUNDS` and
`H427_CHUNK` set the counts. Each real-build and pinned-build run starts daemons under data roots of its own in the
temporary directory and stops them.

## What it found, in one paragraph

On a provider that serves what a directory asks, every file kept the whole directory's verdict in every arrangement
(again, reverse, random orders and halves, the shared cases' files as a set, every file alone, every ordered pair on the
scripted provider, the run's places 9 to 1,023), and a run in shards merged to the bytes of the run in one piece in a
quarter to a third of the time. On the pinned build of release 1, fifteen of version 2's 83 files read `not_served` in
the directory's run and `fail` alone, four of the five shared files among them; under `run_asking` none does. Under
eight planted faults between bindings, `run` fails whichever cases ran later (for one of them 44 to 76 of 83 by the
order) and, for two of them, no file alone; `run_asking` fails the same cases in every order and alone (0 of 35,304
verdicts move) and names both cases of each pair across cases. The requests hold the tables.
