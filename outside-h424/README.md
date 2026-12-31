# The records of the outside seat h424

Seat h424 of the campaign eid-1 (lens explore, word system, statement O2.5) on 31 December 2026, host x86_64. Its
target: the one deliberate step from a memory that is kept for one person to a memory of the project, and back. This
directory stands on the seat's own branch and in no tree that a ticket lands.

- `requests/`: the seat's requests to the lead as they stood at its end: the bet, four findings, the result table in
  two parts, the ideas that it left and the result note.
- `runs/`: the lines that the seat's tests printed, one file a run. Each line that begins `H424` is a cell of the
  result table.
- `cross-scope-switch-and-tests.patch`: the alternative that the seat tried and does not keep, a switch in the
  kernel's `validate_successor` with the two test files as they stood with the experiment in them. It is a diff
  against `0193cd9012`, where it applies with `git apply`, and is on no tree. Run its tests with
  `EIDNARA_H424_CROSS_SCOPE=1`.

## How a run is made

On the branch, with the toolchain of `rust-toolchain.toml`, Bun 1.3.14 and Node of line 24 first on the `PATH`:

```bash
cargo test --locked -p daemon --test outside_h424_move -- --nocapture
cargo test --locked -p daemon --test portable_gateway outside_h424 -- --nocapture --test-threads=1
cargo test --locked -p daemon --test workspace_lifecycle outside_h424 -- --nocapture
cargo test --locked -p daemon --lib outside_h424 -- --nocapture --test-threads=1
bun run --cwd packages/shm-native build
bun run --cwd packages/pi-plugin build
cd packages/e2e-tests
bun test tests/outside-h424-move.test.ts
```

The daemon's whole unit suite runs under the repository's runner, `cargo nextest run --profile ci -p daemon
--all-features --locked --lib`. In one process (`cargo test -p daemon --lib`) it did not end on the seat's host.
