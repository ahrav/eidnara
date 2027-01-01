OUTSIDE use: a prototype that closes the late retire in the gateway: the first line read at the end of a stop of the gateway's process is dated to the stop's start and shed (L2 and L2b: 0 of 10 references stand on the tip, 10 of 10 on the prototype)

## What I need

Nothing. This is an outside seat's finding for the lead, with a measured comparison. It asks for a ruling before anything of it lands, since it changes one sentence of the contract.

## What I have

Seat h536 (use, ergonomics), for the source's statement O4.5 ("a late reply ... no duplicate effect"). The finding `OUTSIDE-use-late-retire` proposed a sentence for the host. This is the other side of it: the smallest change in the product that I found which takes the duty off the host.

**The change.** Branch `eid-outside/eid-1/outside-h536-ergonomics`, second commit `0571e724e8`, one file of code: `crates/portable-gateway/src/serve.rs`, 131 lines added and 6 taken out, the two tests and the comments among them. The gateway already sheds a line that waited inside it longer than its deadline and the grace of 250 ms (`serve_arrivals`). The ingress thread stamped each line at its own read, so the time that a line stood in the input of a process that did not run counted toward no wait. The prototype adds a second thread that beats every 50 ms; the first line that the ingress reads at the end of more than 250 ms without a beat is stamped with the last beat, and the existing shed does the rest. One stop dates one line. No wire name, literal or shape changes, and the daemon is untouched.

**Measured comparison.** Tip: release build of `309d646ecd` (program sha256 `1798a6a1…`). Prototype: release build of `0571e724e8` (program sha256 `6edfe30147804d64adb4c9cd0f384ce0f0be524324fd67b4459ff6d001345fba`), each with its own payload by `bun run payload:release`, its own daemon and its own data root; host x86_64; the same rig and cells as in the result table.

| Cell | Tip | Prototype |
| --- | --- | --- |
| L2, the late `retire`, gateway A left running: reference stands at the end | 0 of 10 | 10 of 10 |
| L2b, the same with A's input closed | 0 of 10 | 10 of 10 |
| A's log line of the late `retire` | `"outcome":"written","form":"retire","duration_us":7860,"wait_us":27` | `"outcome":"unavailable","form":"retire","duration_us":40,"wait_us":1286560` |
| The 24 other cells of the table (T1 to T4, L1, L2c, L2d, L2e, L3, L4, R1 to R3, R6, R7, V1, M1 to M4, TM1, A1, D1, B1), one run each | as the table gives them | the same three readings in 24 of 24 |
| P2, a `retire` of deadline_ms 1000 written into a stop of 600 ms | not run | `written` after 614 ms: a stop shorter than the deadline and the grace sheds nothing |
| P1, a fresh `refer` of deadline_ms 1000 written 0, 5, 20 and 45 ms behind the end of a stop of 1,500 ms, 10 times each | not run | 40 of 40: `unavailable` at once, and `written` when sent again at once |
| P1, the same written 60 and 100 ms behind the stop's end | not run | 20 of 20: `written` |

**What it costs.** (1) P1's row: a line that is written within 50 ms behind the end of a long stop is shed once though its client had not given it up; the client is answered `unavailable` in about 40 microseconds and its resend is served. A first version of the prototype dated every line read in those 50 ms and shed the resend too (40 of 40 `unavailable, then unavailable`); the seat measured that and narrowed it to one line a stop. (2) One more thread in each gateway, which wakes 20 times a second. (3) One sentence of the contract: "the wait it counts is never longer than the client's" gets an exception, which the commit states beside it, with a bullet under "What the default branch's build serves" and the README's words on `wait_us`.

**What it leaves open.** A second line that stood in the input through the same stop is taken up as before, so a host that wrote two writes into a stopped gateway is covered for the first alone; counting the bytes that stood in the input at the stop's end would cover them all and needs the input's descriptor, which `Ingress` does not hold. A provider of another maker and the pinned builds shed nothing of this, so the sentence for the host of the first commit stands beside the prototype. No run held a commit inside the daemon while its gateway was stopped.

**Checks run on the commit's tree.** `cargo fmt --all -- --check`: clean. `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`: exit 0. `RUSTDOCFLAGS='-D warnings' cargo doc -p portable-gateway --no-deps --all-features --locked`: exit 0. `cargo test --locked -p portable-contract -p portable-gateway`: 341 passed, 0 failed. `cargo test --locked -p portable-conformance --test release`: 5 passed. `cargo test --locked -p daemon --test portable_gateway --test portable_build --test release_contract_conformance --test portable_isolation --test lifecycle_cli`: 678 passed, 0 failed, 9 ignored. `scripts/forbid-comment-markers.sh`, `scripts/forbid-tool-literals.sh` and `bun scripts/check-doc-anchors.ts`: exit 0. These are the tests that read the two documents and that start a real gateway, with default features; the whole workspace under `--all-features`, as CI runs it, was not run, and no panel reviewed the commit. The new test `the_first_line_read_behind_a_time_with_no_beat_arrived_at_the_last_beat` fails on the earlier stamp (checked: `left` is two seconds later than `right`).

**The driver's count, asked at 12:21 UTC.** Scripts of this seat that call a model since 18:16 UTC on 31 December: 0 calls, 0 ended with a stop, 0 went again. The seat started no model and no helper.
