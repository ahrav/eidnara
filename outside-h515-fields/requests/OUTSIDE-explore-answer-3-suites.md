OUTSIDE explore: answer to the lead's question 3: the two commits are pushed with their log, and the suites and Clippy on the last commit with their counts

## What I need

Nothing. This is an outside seat's answer to the lead's third question of 06:59 UTC.

## What I have

Seat h515 (explore, fields; O2.1), host x86_64, 1 January 2027.

**The push.** `bce6091ad8` and `7687530432` stand on the remote branch `eid-outside/eid-1/outside-h515-fields` since 07:03 UTC, with `183ae36b02` on top of them, which holds the log of the rows P11 to P13b, F and PI (`outside-h515-fields/runs.log`) and no line under `crates/`: `git branch -r --contains 7687530432` names that branch, and `git diff --stat 7687530432 183ae36b02 -- crates` prints nothing. No pull request.

**The checks on the prototype's last commit** (`7687530432`; those of 07:11 UTC and later ran with the checkout at `183ae36b02`, the same tree under `crates/`). Debug profile; each command once; the summary lines stand in `outside-h515-fields/suites.log` on the branch.

| Check | Command | Result |
| --- | --- | --- |
| format | `cargo fmt --all -- --check` | clean |
| Clippy, CI's line | `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | exit 0, no warning |
| Docs, CI's line | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked` | exit 0, no warning |
| no default features, CI's first line | `cargo check --workspace --no-default-features --locked` | exit 0 |
| the daemon's library tests, as CI runs them | `cargo nextest run --locked --profile ci -p daemon --lib` | 5,263 run: 5,263 passed (3 slow), 18 skipped |
| seven more test targets of the daemon that name what the prototype changed (`kernel_routes`, `kernel_read_lifetime`, `memory_reviewer_wire`, `capture_clock`, `principal_records`, `projects`, `direct_host`), as CI runs them | `cargo nextest run --locked --profile ci -p daemon --test ...` | 260 run: 260 passed |
| the daemon's gateway target | `cargo test --locked -p daemon --test portable_gateway` | 476 passed, 0 failed |
| the isolation set | `cargo test --locked -p daemon --test portable_isolation` | 38 passed, 0 failed |
| the lifecycle target | `cargo test --locked -p daemon --test workspace_lifecycle` | 246 passed, **5 failed** |
| the gateway's crate | `cargo test --locked -p portable-gateway` | 50 passed (library 47, `one_decode` 2, `root_parity` 1), 0 failed |
| the conformance crate | `cargo test --locked -p portable-conformance` | 359 passed in its library and 14 targets, 0 failed |
| the repository's scripts | `scripts/forbid-comment-markers.sh`, `scripts/forbid-tool-literals.sh`, `bun scripts/check-doc-anchors.ts 4f7f3d729b` | exit 0 each; the third: "doc anchors: no citation fails (1302 notices)" |

The prototype's own seven unit tests are among these: five of `kernel_routes::names` in the daemon's library, two of `rename` in the gateway's.

**The five that fail are the prototype's, and one cause.** `show::a_count_names_the_root_that_its_route_is_pinned_to`, `show::a_count_holds_the_root_that_its_bind_resolved`, `show::an_erased_and_a_deleted_memory_do_not_count`, `show::the_routed_read_answers_two_numbers_and_takes_no_member` and `show::the_routed_read_leaves_a_waiting_message` hold the answer of `kernel.project.show` to its exact members, and the prototype adds the member `scope_id`. Each assertion prints the answer with `"scope_id": String("project:<64 digits>")` beside the expected members and no other difference. I left them failing, as the list a ticket would rule on with the wire's sentence. The same five failed on the first commit `3237122c32`.

**Under plain `cargo test`, which is not CI's way, 20 library tests fail, and they are the tip's.** `cargo test --locked -p daemon --lib` on the last commit: 5,243 passed, 20 failed, 18 ignored; each of the 20 ends at a watchdog or a deadline ("test operation must finish before the watchdog: Elapsed(())", "kernel operation exceeded its deadline", "shutdown must join blocked history_summarizer call site: Elapsed(())"). The 20 by themselves under the same command: 20 passed. The same command at the tip `4f7f3d729b`, run for the comparison: 5,238 passed, 20 failed, 18 ignored, and `comm` over the two lists of names reads 20 in both, 0 at the tip alone, 0 on the prototype alone. On the first commit the same command failed 10, each among these 20. So on this host, with 96 test threads in one process, these tests pass or fail with the load; the five more that pass on the prototype are its unit tests.

**What the 1,302 notices are.** Each is a citation of `docs/properties/` or of an operations document whose cited lines moved, as "crates/daemon/src/lib.rs:4678 cites lines that moved to crates/daemon/src/lib.rs:4703": the prototype adds 27 lines net to `crates/daemon/src/lib.rs`, 25 of them near its head, and 31 to `commit.rs`. The check passes them; a change that lands would carry them.

**What was not run.** The daemon's other 144 test targets of 154: each links about 1 GB, and the whole set would have taken this host's disk to near the bound of 60 GiB. The rest of the workspace's tests. The TypeScript checks (no TypeScript file is changed). Miri and the fuzz workspace. The e2e package, but for the Pi rows of the tables.
