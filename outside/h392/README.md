# The shared cases as programs with equal variants (outside seat h392, lens explore, word fields)

This directory and the test files named below are the prototype and the measurement of one outside seat of the
campaign eid-1, for the source's statement O4.4. They open no pull request and belong to no ticket. The branch is cut
from the default branch at `74b2e19ffc`, not from where the seat's checkout stood (`ec3143933c`), which is older than the
portable contract.

The idea is a compiler tester's. A case file is a program, the suite its interpreter, the scripted provider and the
real build its two machines. Of each file the generator makes variants that change one thing the contract does not
weigh, and a variant's result must equal its original's on the same provider; no expectation is written.

## What the branch holds beside this directory

- `crates/portable-conformance/tests/outside_h392/`: the generator (`variant.rs`, `names.rs`, `calls.rs`, `order.rs`,
  `again.rs`, `noop.rs`, `second.rs`, `more.rs`, `text.rs`), the rounds of a whole directory and their records
  (`rounds.rs`, `drive.rs`, `places.rs`), and the lane's one run (`lane.rs`).
- `crates/portable-conformance/tests/outside_h392_lane.rs`: the prototype of a lane, which runs with the crate's
  tests: the eleven shared-case files and every variant of each on the scripted provider; and the test of the second
  commit.
- `crates/portable-conformance/tests/outside_h392.rs`: the rounds on the crate's own providers, through the contract
  crate's client, and on the pinned build of release 1.
- `crates/daemon/tests/portable_build/outside_h392.rs`: the rounds on a real build of the commit, also behind the
  client, and the lane on a real build.
- `crates/portable-conformance/tests/outside_h392_faults.rs` with `outside_h392_faults/fault.rs`: ten planted defects
  over the scripted provider, and the rounds on each.
- `crates/daemon/tests/portable_gateway/outside_h392_planted.rs`: the rounds on the tree's own twelve planted defects.
- The second commit (`e7f4618135`), a prototype of one repair: `crates/portable-conformance/src/suite.rs` (+12 -1) and
  one sentence of `case.rs`.

The measuring tests do nothing unless `H392_OUT` names a directory for their records (`H392_LANE` for the lane on a
real build); no gate and no lane of the tree runs them. `drive.rs` names the environment of a run.

## Scripts

Each says its usage in its head. The paths in them are the seat's scratch directory and checkout.

- `run-all.sh <name>`: the run of record, every part behind the other (20 minutes on this host, 24 shards).
- `run-tip.sh`, `run-pinned.sh`: the rounds of one directory on a real build, in shards side by side.
- `run-planted.sh`, `run-faults.sh`: the rounds on the planted defects, one process a defect and a directory.
- `tables.sh <name>`: the tables of a records' directory.

## Cases

- `cases/blind/` (three files of version 1) and `cases/blind-version-2/` (one): case files, written by hand, for the
  four classes of defect that the case files as written pass.
- `cases/equal-to-a-counting-find/`: the one variant that turned, on the scripted provider, for a fault of the suite's
  run.

## Records

`records/rec1/` is the run of record at `519870e078`, 03:04 to 03:24 UTC on 31 December 2026, host x86_64:

- `family-table.tsv`: change by provider; a cell is rounds/variants/variants of passing cases/refused/turned.
- `kill-seat.tsv`, `kill-tree.tsv`: directory, defect, files failing as written, places turned by variants beyond
  those that turn with no defect, the cases they stand in, and by which change.
- `bases.txt`: the digest of the results of each base run, by provider. `lane.txt`: the lane on a real build.
  `parts.txt`: when each part began. `refused.tsv`: each variant that the loader's check refused, with the reason.
- `rounds.tsv.gz`, `turns.tsv.gz`: every round's line and every turned place.
- `reports-and-lines.tar.gz`: each round's report, each shard's lines and each log, but the reports of the planted
  rounds; `planted-bases.tar.gz`: the base reports of the planted runs; `variants.tar.gz`: the variants of both
  directories as case files, by change.

`records/staged/` holds the lines of the runs ahead of the run of record (02:15 to 02:47 UTC), which gave the same
counts, and `records/blind/` the runs of the four case files: on each provider, and under the ten defects.

`records/second-binding/` holds the lines of one more change, made behind the run of record (`c6550ac255`): a second
binding beside the first. `records/rec2/` is a second run of record at that commit, 03:50 to 04:14 UTC, with that
change in every part and with the repair of the second commit: the rows that both runs hold are equal but the one
place that turned in `rec1` on the scripted provider, which the repair keeps; the base runs give the digests of
`rec1`; and the lane on a real build, which now holds the second binding too, ran 220 and 189 variants in 101.0 and
79.3 s with one place a change, and 384 and 297 in 186.1 and 164.9 s with every place.

`requests/` holds the seat's requests to the lead as filed.
