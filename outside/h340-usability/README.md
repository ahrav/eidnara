# Seat h340 (use, usability): the host that takes the model work

This directory is a seat's prototype and its records. It stands on a branch of the seat's own and belongs to no
ticket. Nothing here is built or run by the repository's checks.

- `smallhost/` is a small third host: the managed Rust client (`host_runtime::Client`) on a Context route bound with
  harness `cli`, a scripted provider, and the host's own meter of calls and tokens. It reads one JSON command a line;
  the head of `src/main.rs` lists the commands. Build it with
  `CARGO_TARGET_DIR=<checkout>/target cargo build --release --manifest-path smallhost/Cargo.toml`.
- `run.sh <data root's name> <case>` runs one case file of `cases/` against the daemon of one data root and writes
  `cases/<case>.out`. The data roots stood in a scratch directory (`d1` to `d4`, with `home`, `cfg` and `cfg2` beside
  them); each daemon was started by hand, as the README's section on the contract release's pinned build starts one,
  with the payload of a release build of the default branch at `d16cd9156`.
- `gwdrive.sh` drives one `eidnara-host gateway` with the lines of a file; `contract-road.in` holds the Bind and the
  four `capture` lines that the gateway of the tip answered `denied` and `malformed_request`.
- `cases/*.jsonl` are the case files, and `cases/*.out` what each run wrote. In the `.out` files of the `full-dead`
  cases the lists of job ids are cut to their length. The case files name the seat's scratch paths.
  `full-dead2.jsonl` to `full-dead8.jsonl` were `full-dead.jsonl` with the project directory `full<k>` and the
  session `s-dead<k>`.
- `cfg2/eidnara.jsonc` is the user's file under which the data root `d2` ran (statement readings and the reviewer's
  classifier on).

The findings and the result table stand in the seat's requests to the campaign's lead.

Which data root a case ran on: `d1` for the cases of the first hour (the cancel, late, silent, block, twoproc,
twosess, cut, budget, die, strand, stop, twice, othersess, otherwork, empty, long, full, victim, dropview, drain and
after-erase cases); `d2`, under `cfg2/eidnara.jsonc`, for the read, change, cost-on, off1 and review-probe cases;
`d3` for slow, slowpu, cut4 and its rounds, sixteen, seventeenth, unmapped, dup, block2, block3 and the shape cases; `d5` for the second fill (v5-before, r2-full-dead, v5-after); `d4` for budget3 and
its rounds, restart and cost-off. `cases/after-erase.operator.txt` holds two operator's commands and what they
printed.

`contract-bad-host.in` holds the same rows as lines of the contract, for `gwdrive.sh` and a gateway that serves
`capture`. On the default branch at `d16cd9156` each of its `capture` lines answers `denied`, and the last one
`malformed_request`.
