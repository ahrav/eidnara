# Outside seat h506 (lens use, word ergonomics, statement O1.3)

The scripts behind the seat's requests `OUTSIDE-use-*`. They are evidence of an outside seat and no part of the product.

- `standin.sh <mode>`: a stand-in for `eidnara-host gateway` that answers one line wrongly; `run-one.sh` and
  `run-all.sh` run a reference client against it and keep its standard output, standard error, exit status and seconds.
  `run-all.sh` runs the 26 modes of the result table; `find-key-over-bound` and `read-revision-over-bound` are run with
  `run-one.sh`.
- `drive.sh`: drives one real `eidnara-host gateway` process by hand through the cases of version 1 and pairs each
  answer with the gateway's log line; used on the pinned build of release 1 with its own daemon.
- `rows.sh`, `table.sh`, `client-table.sh`: turn the runs' outputs into the tables of the result.
- The test `crates/daemon/tests/portable_gateway/outside_h506.rs` makes the 46 gateway cases:
  `cargo test --locked -p daemon --test portable_gateway --all-features outside_h506 -- --nocapture`.
