# Outside seat h286 (explore, fields): the instant of a revocation

Research of an outside seat of campaign eid-1. It stands on the seat's own branch
`eid-outside/eid-1/outside-h286-fields` and lands in no ticket's tree.

**The question.** A capability system knows that the hard part of a right is taking it back: every queued use, every
answer in flight and every held copy is a copy of the right. One workspace (`team-a`, ten marked records) is granted
to a reader of a second (`bob` of `team-b`), and the grant is taken back at each moment at which a place holds
something of the records. Each probe counts the marked records that an answer holds behind the revocation.

**The build.** The default branch's tip `205b64e83`, debug profile, x86_64 Linux, 96 cores; a real build's daemon as
the isolation set starts one (`PORTABLE_ISOLATION_DAEMON=build`). The prototype is the branch's two commits named
"Prototype".

**Files.**

- `crates/daemon/tests/outside_h286_revocation.rs`: the rig, one test a road or a place (`h286_a` to `h286_l`), one
  printed row a cell. `crates/daemon/tests/outside_h286_prototype.rs`: the prototype's rule as two library tests.
- `rows-tip.tsv`, `rows-proto.tsv`: one whole run of the rig an arm, under the same rig file (the tip's source is
  commit `64b0bc435` with the head's rig file; the prototype is the branch's head).
- `rows-tip-b-*.tsv`, `rows-proto-b-*.tsv`: the lines-ahead probe alone, one test thread, 0 to 1,024 lines ahead.
- `rows-tip-l-*.tsv`, `rows-proto-l-*.tsv`: the path with no `end` at all, five runs an arm.
- `first/`: the first runs, which the finding `OUTSIDE-explore-end-waits-in-the-queue` quotes (four runs an arm, 0 to
  512 lines ahead, the rig of `64b0bc435` and the prototype of `44626ae93`).
- `done.txt`, `second/done.txt`: each run's exit status, its source commit and the SHA-256 of its `eidnara-host`.
- `second/`: the two arms at the commits `64b0bc435` and `44626ae93`, ahead of the rig's last two probes.
- `nextest-*.log`, `proto-tests-*.log`, `mutant.log`: the product's own gateway tests on the prototype (316 of the
  two crates, 419 of the daemon crate's three portable targets, at the head `48b7b422d`; `head-checks.txt`), the two
  library tests on both daemons, and the same
  two tests against a loop that looks ahead and notes no `end` (both fail).

**To run it again.**

```
H286_OUT=/path/rows.tsv PORTABLE_ISOLATION_DAEMON=build cargo test -p daemon --all-features --locked \
  --test outside_h286_revocation h286_ -- --nocapture --test-threads=8
H286_OUT=/path/rows-b.tsv PORTABLE_ISOLATION_DAEMON=build H286_AHEAD=0,1,8,32,128,512,1024 cargo test -p daemon \
  --all-features --locked --test outside_h286_revocation h286_b -- --nocapture --test-threads=1
cargo test -p daemon --all-features --locked --test outside_h286_prototype
```

**Limits.** A debug build, a store of eleven or twelve records, one host. A plugin's route is driven by the test's
own client, as the isolation set drives it; no Pi or OpenCode process and no model ran. The counts are exact and
were equal in every run of an arm; the times show a shape and are no release build's figures.

**Further runs.**

- `release-fixture/`: both arms in the release profile over the fixture daemon (five runs of the path with no `end`,
  three of the lines-ahead probe). A release build's `eidnara-host start` refuses the development payload
  (`native_payload_invalid`; `release-real-build-refused.txt` holds the exit statuses), so no release run has a real
  build's daemon.
- `shed/`: the lines-ahead probe at 512 and 1,024 lines with the count of answers that the gateway's log calls
  `unavailable`, two runs on the tip's source and one on the prototype.
- `in-work/`: one Find in work at the host's write of the `end` (`h286_m`), 40 repetitions a wait, three runs an arm.
- `nextest-daemon-gateway-process.log`, `head-checks-2.txt`: the daemon crate's fifteen further targets that drive an
  `eidnara-host gateway` process, on the prototype (146 passed, 19 skipped).
- `last/`: one whole run an arm under the rig's last form (133 rows, `h286_a` to `h286_n`; `h286_m` with ten
  repetitions a wait), and the Find pending in the contract's client (`h286_n`), three runs an arm.
- `daemon-restart/`: the daemon's restart as a column (`h286_o`), two runs on the tip's source and three on the
  prototype.
- `doc-nextest-*.log`: the tests that read the contract's document, on the prototype with its two sentences (603 of
  the three portable crates, 430 of the daemon crate's `portable_isolation`, `release_contract_conformance`,
  `portable_gateway` and `portable_build`).
- `lint.txt`: the lint job's commands on the head (`cargo clippy --workspace --all-targets --all-features --locked --
  -D warnings`, `cargo doc --workspace --no-deps --all-features --locked` under `RUSTDOCFLAGS=-D warnings`, `cargo
  check --workspace --no-default-features --locked`, `cargo fmt --all -- --check`, the comment-marker script), with the
  two refusals that the first runs gave and their cures. The workspace's whole test set was not run.
- `last/rows-head-0aa116118.tsv`: the rig's fourteen probes in one run at the head `0aa116118` (140 rows), whose cells
  equal the prototype's earlier whole run outside the timed probe `h286_m` and the column `h286_o`.
