# Outside seat h696 (attack, faults): the lease of version 2's `capture` under stops, restarts and a moved clock

These files are the programs of one outside seat's bet of 2 January 2027 on the default branch at
`783bd2e8447933736f00f369b6013d214721622c`. They are no part of the product and no ticket lands them.

- `host.ts`: a host of its own for `eidnara-host gateway`. It starts a daemon under a data root of its own, speaks the
  contract's JSON lines, plays the host's model by a script, and can stop, continue and kill what it started.
- `cases.ts`, `cases-clock.ts`, `run-tail.ts`: the cases. `go.sh <case>...` joins the three and runs each case.
- `clockshim.c`: a library that adds an offset to each reading of the system clock of the process that loads it, and
  leaves the elapsed clocks alone. `slowshim.c` is the same library with an `fsync` and an `fdatasync` that wait first.
- `faultshim.c`: the same library once more, with a disk whose writes, syncs or reads fail for as long as a case says.
- `cc-shim`, `cc-slow`, `cc-fault`: the linker wrappers that put one of the three libraries ahead of libc.
- `resume.ts`: the second half of a case whose driver was ended during a real hour.

To run them, by the README's Install block and then:

```bash
cc -O2 -fPIC -shared -o clockshim.so clockshim.c -ldl
cargo rustc --release -p daemon --bin eidnara-host --locked -- -C linker=$PWD/cc-shim   # the same objects, one more library
cp target/release/eidnara-host ./eidnara-host-shim
cargo build --release -p daemon --bin eidnara-host --locked                              # the plain program is back
bun scripts/build-host-payload.ts --release --out <dir>/pshim --launcher ./eidnara-host-shim
```

The paths and the two payload digests at the head of `host.ts` and in the two wrappers are those of the seat's worker:
set them to yours. The daemon's launcher hands its child `HOME` and `XDG_CONFIG_HOME` alone, so the library reads its
offset from `$HOME/h696-clock`, which `host.ts` writes for each case. No run touches the machine's own clock.

## The prototype and its test (`crates/memory-store`)

The same branch holds a prototype for the seat's finding, "a rule handed in while the clock runs behind is dropped
unread about an hour after the network sets the clock". Between two prunes of the capture queue in one process,
`claim_capture_prune` compares the move of the caller's clock with the machine's elapsed time that counts a suspension
(`/proc/uptime`). Where the clock moved more than two hours further, it was set and that time did not pass:
`prune_captures` adds the difference to `created_at_ms` and `abandoned_at_ms` of what was stamped ahead of the step,
and logs one line. A sleep moves both alike and changes nothing. It does not help where the daemon was started behind
the correction (the seat's row e11).

The test `a_source_stamped_by_a_clock_that_ran_behind_waits_on_once_the_clock_is_set` fails where that shift is taken
out (the tip's behavior) and passes with it. In a test build the elapsed reading is `None` unless a test sets it, since
the existing tests move the clock forward to stand for a wait. Checked on the seat's worker: `cargo fmt --all --check`,
`scripts/forbid-comment-markers.sh`, `cargo test --locked -p memory-store capture` (138 passed with the second test below),
`cargo test --locked -p daemon --test capture_clock` (5 passed),
`cargo clippy --locked -p memory-store --all-targets -- -D warnings`. No other check of `.github/workflows/ci.yml` was
run, and the branch opens no pull request.

`bun all-cases.ts proto-<case>` runs a clock case on the prototype's build (`host.ts`, `BUILDS.proto`).

A second test, `a_source_that_a_delete_cleared_under_a_clock_that_ran_behind_stays_known_once_the_clock_is_set`, holds
the seat's second finding at the store: a waiting source that an operator's delete cleared while the clock ran behind
is queued anew an hour behind the clock's correction (`replayed: false`) where the shift is taken out, and is a replay
(`replayed: true`) with it.

To see the two tests fail as the tip behaves, take the shift out by one edit of `prune_captures` in
`crates/memory-store/src/memory_capture.rs`: `if set_ms > CAPTURE_EXPIRY_MAX_STEP_MS {` becomes
`if false && set_ms > CAPTURE_EXPIRY_MAX_STEP_MS {`. Then `cargo test --locked -p memory-store --lib clock_that_ran_behind`
reads 2 failed, and with the line as it stands 2 passed.
