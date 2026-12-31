OUTSIDE use: the README's one isolation command needs a tool that no document names

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

It is a small finding, and a seat that looked at the isolation target's own errors (h350) may hold it already; I cannot read that seat's requests.

Seat h430 (use, usability; for the source's statement O2.7), host x86_64, default branch at `d52946016b`, 31 December. The README gives one command for the isolation set, and on a machine that holds what the README says to install, the command does not start.

**What the documents say.** The README's prerequisites (line 526): "Build prerequisites: Rust 1.98 (`rust-toolchain.toml` selects it), [Bun](https://bun.sh) 1.3.14, Node.js 24.24, and `npm`." The isolation paragraph (line 775), the head of `crates/daemon/tests/portable_isolation.rs` (line 45) and the registry `findings.tsv` (line 18) all give the same command: `cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test portable_isolation --success-output final`. `grep -c nextest README.md` prints `1`: the command itself. No line of the README, of `docs/portable-contract.md` or of `AGENTS.md` says that `cargo-nextest` has to be installed, or which one; `.config/nextest.toml` holds it (`nextest-version = { required = "0.9.127", recommended = "0.9.143" }`) and the workflow pins `cargo-nextest@0.9.143`.

**What I saw.** This worker has `cargo-nextest` 0.9.143 at `/usr/local/bin`. With a path that holds `cargo` and `rustup` alone, and an empty `CARGO_HOME`, which is what the README's prerequisites give (`runs/isolation-command-without-nextest.txt`):

```
error: no such command: `nextest`

help: a command with a similar name exists: `test`

help: view all installed commands with `cargo --list`
help: find a package to install `nextest` with `cargo search cargo-nextest`
exit=101
```

The hint points at `test`, and `cargo +1.98 test` with the command's other words does not run either: it answers `error: unexpected argument '--success-output' found`, and without that word `error: profile `ci` is not defined`, since both belong to nextest. What does run, and prints the six tables and the counts line, is a command that no document gives:

`cargo +1.98 test --locked -p daemon --all-features --test portable_isolation -- --show-output`
`test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.37s` (`runs/isolation-target-cargo-test.log`; 87 rows, `isolation-counts unauthorized_disclosure=0 prohibited_retention=0 duplicate_effect=0 none=0`).

With nextest the command ran as written: `34 tests run: 34 passed`, 63.7 s at its first run, where the tests themselves build the fixture daemon and each case test reads `SLOW [> 60.000s]`, and 4.95 s at its second (`runs/isolation-target-fixture.log`, `runs/isolation-target-fixture-second-run.log`).

**What I would change.** One clause beside the command in the README's paragraph: that it needs `cargo-nextest` 0.9.127 or newer, with the line that installs it, or the `cargo test` form above for a reader who has none. I changed nothing.

**Limits.** I did not run on a machine without nextest; I took it off the path of one command. The `cargo test` form ran once, on the fixture daemon.
