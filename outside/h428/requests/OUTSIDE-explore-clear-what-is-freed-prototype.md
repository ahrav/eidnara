OUTSIDE explore: a prototype: Eidnara's processes clear what they free, and the gateway clears the two buffers it keeps from line to line

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h428 (explore, system), for the source's statement O3.3, its first part. A prototype on `eid-outside/eid-1/outside-h428-system`, commit `4d4dcb59c7` (cut from `0826bd0a30`; the rig, the records and the tables in `033f1f73c9` and `264737ea21` under `outside/h428/`), landed by no ticket; it closes what my two findings before this one measured (`OUTSIDE-explore-result-stays-in-daemon-memory.md`, `OUTSIDE-explore-candidates-stay-in-gateway-memory.md`).

**The shape.** The built system already says when a window's text ends: the daemon drops a pass's request behind the pass and a session's kept state at the route's end (`purge_session_state`), and the tree holds that by its size (`crates/daemon/tests/session_memory_soak.rs`: "session state ends with its route"). What it never does is clear the bytes, though it does so for its credentials (`zeroize::Zeroizing`). The prototype does it at the one place through which every drop passes:

1. `crates/daemon/src/process_memory.rs`: `ClearOnFree<A>`, an allocator that writes zeros over a block before it gives the block back to `A`; a reallocation is an allocation, a copy and a cleared free, since the inner allocator may move a block and leave the old bytes behind. `eidnara-host` and the direct-host fixture name it around mimalloc (44 lines there with their comments, 4 in the two binaries).
2. `crates/portable-gateway/src/serve.rs`: `next_line` writes zeros over the line it held before it clears the buffer, and the gateway reads standard input through `ClearedInput`, a buffered reader that writes zeros over each byte once it is taken (54 lines for the reader, 4 in `next_line`, 1 in `eidnara-host`).

No setting, no dependency, no change of a wire, a store or a document's sentence.

**Copies in the daemon's memory, default branch against prototype** (Pi; 7 cells against 6: 4 of the allocator behind a switch and 2 of the prototype's own build, which read the same in every cell):

| instant | listed result | its details | first answer | its call's argument |
|---|---|---|---|---|
| behind the turn that carried the result | 18..20 → 3 | 5 → 2 | 12..13 → 4 | 5..8 → 3 |
| four typed turns later | 22..31 → 3 | 5..8 → 2 | 24..31 → 3 | 11..15 → 3 |
| behind Eidnara's fold | 5..12 → 0 | 1..5 → 0 | 5..13 → 0 | 3..5 → 0 |
| behind Pi's end | 5..12 → 0 | 1..5 → 0 | 3..10 → 0 | 2..5 → 0 |
| 120 s idle behind that | 6 → 0 | 5 → 0 | 8 → 0 | 5 → 0 |
| behind 33 turns of another session | 1..2 → 0 | 1 → 0 | 1..4 → 0 | 1..2 → 0 |

In OpenCode 1.19.6 (2 cells against 2): the listed result 15..17 → 3 behind its turn, 29..30 → 3 four turns later, 5..9 → 0 behind the fold, 5..8 → 0 after 15 s, 2..5 → 0 behind thirty turns of another session; the first answer 14 → 4, 4..17 → 0, 3..5 → 0. With a result of some 64,000 bytes in Pi (2 cells against 1): 18 → 4 behind its turn, 8..16 → 0 behind the fold, 5..12 → 0 behind 33 turns of another session.

**Copies in the gateway's memory of a candidate of `host_records`** (3 cells a build):

| instant | field: default branch → allocator alone → prototype | key | query |
|---|---|---|---|
| behind the answer to the Find | 8 → 2 → 0 | 4..5 → 2 → 0 | 3 → 2 → 0 |
| three Finds of `memory` later, and 15 s idle | 8 → 2 → 0 | 3..4 → 2 → 0 | 1 → 0 → 0 |
| thirty Finds with other candidates later | 0 → 0 → 0 | 0 → 0 → 0 | 0 → 0 → 0 |

The query of a `memory` Find, which the default branch's daemon holds in 1 copy to the cell's end, stands in 0.

**What it leaves.** While the window holds a listed result, 3 copies stand in the daemon: 1 in the frame of the transport's ring (`/memfd:shm-transport`, which the plugin fills on every pass) and 2 in the daemon's heap, in what it keeps of the session between passes. The kept window needs them as built, by my reading of `crates/daemon/src/lib.rs` and by no run: the previous output is the source that the next answer is told apart from, and the snapshot is what a fold reads. A kept window that holds the stand-in of a row for a listed result, and a ring whose frame is cleared once it is decoded, would close them; I did not build either. Not cleared at all: what SQLite's own heap frees (the C allocator's, where no listed result should go, since it enters no store), a thread's stack, and a block that is never freed. Not run: the tool mode's reader, `capture`'s parts, a `write` of the form `refer`, the summarizer's child, the plugins' own processes (the host's side), swap.

**The cost, measured.** One typed line behind which the model calls a tool 120 times, each a request and a pass, the last request 1,980,676 bytes; 6 runs a build, one after another, alternating:

| build | daemon's CPU time, ticks of 10 ms: median (least..most) | time over the 120 steps, ms |
|---|---|---|
| default branch | 207 (197..212) | 4,907 (4,830..4,956) |
| prototype | 225.5 (216..227) | 5,032.5 (4,957..5,052) |
| default branch, an earlier set | 208.5 (206..212) | 4,874 (4,822..4,919) |
| allocator behind its switch, off | 207.5 (205..211) | 4,876 (4,832..4,919) |
| allocator behind its switch, on | 220 (211..225) | 4,967.5 (4,864..4,992) |

So 6 to 9 percent more of the daemon's CPU time and 1.9 to 2.6 percent more time a step (0.8 to 1.0 ms of some 41 ms) on a window that grows to 2 MB; the same build against itself differs by 0.7 percent between the two sets, and a set's own spread is 2 to 7 percent of its median. The peak resident set: 143,100 kB (132,104..151,316) against 149,726 kB (143,464..153,104), a difference inside the default branch's own range. Not measured: a small window, where a pass frees less; a release payload's `eidnara-host`; a reallocation that could grow in place, which the prototype always moves.

**The checks.** `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`; `cargo nextest run --profile ci -p daemon -p portable-gateway --locked`: "8303 tests run: 8303 passed (20 slow), 111 skipped", with the debug `eidnara-host` and fixture of the prototype behind the integration tests. Two new unit tests, each held against a wrong build: `a_block_goes_back_to_its_allocator_as_zeros_also_where_a_reallocation_moved_it` fails where a reallocation is handed on as it came ("left: [(64, false), (4096, false), (16, true)] right: [(64, true), (4096, true), (16, true)]"), and `the_input_reader_keeps_no_byte_that_the_gateway_has_taken` fails where `consume` clears nothing ("left: [102, 105, 114, 115, 116, …] right: [0, 0, 0, 0, 0, …]"). No unit test holds `next_line`'s clearing: the bytes behind a vector's length cannot be read without `unsafe`, which the crate forbids; the gateway's cells hold it (2 → 0). The TypeScript packages are untouched; their built `dist` served every cell.

**The alternative, measured in one cell.** With the daemon marked as not dumpable at its start (`rustix::process::set_dumpable_behavior`, one call; `records/not-dumpable.patch`) the session ran to its end with its fold, and my scanner was refused at all 12 instants: `REFUSED /proc/60624/smaps Permission denied (os error 13)`. The kernel then makes no core record of the process (prctl(2); not run here, where no core can be made). It clears nothing: the bytes stand as on the default branch, for a reader with the right to trace. Its price in this tree: `crates/daemon/examples/eval_runner/qualification.rs:376` reads the fixture's `/proc/<pid>/io`, which the kernel then refuses to the same user, as it refuses `strace -p`, a debugger and a core of a crash.

**For the statement.** With the prototype, in what I ran: 0 copies of a listed result, of its details, of the first answer and of its call's argument in a process of Eidnara's from the fold on, and 0 of a candidate's field, key and query behind the answer to its Find. Still against: the 3 copies while the window holds the result.

**Decisions.** I put the clearing at the allocator and not at the types that hold a window's text: seat h382 counted the readers of a block's content, and a clearing that each holder must remember repeats that shape. I took no setting: nothing in the measurement asks for a way to turn it off. I left `docs/DECISIONS.md`, the documents and the citations under `docs/properties/` as they are: no sentence of a document changes, and 24 citations there name lines of `crates/daemon/src/bin/eidnara-host.rs`, which the prototype moves down by two. A reallocation always moves; an in-place growth would need the inner allocator's word that the block did not move.

**What changes in behavior, on the branch alone.** `eidnara-host` in every command, and the direct-host fixture, write zeros over each block of the Rust allocator as it is freed. The gateway writes zeros over a request's line in its line buffer and in its input's buffer once the line is taken. Nothing a caller is answered changes.

**Added 11:25 UTC: a third set of the cost, and where the cost is.** 6 runs each, alternating: default branch 209 (202..212) ticks and 4,970.5 ms (4,900..4,981); prototype 226.5 (202..229) and 5,059.5 (4,844..5,082); a probe that clears frees and hands a reallocation on to mimalloc as it came 224 (220..228) and 5,038.5 (5,005..5,114). So over the three sets the clearing costs 5.5 to 8.9 percent of the daemon's CPU time and 1.8 to 2.6 percent of the time a step, and the cleared frees are the cost: the moved reallocations are not, and a growth in place would save nothing that these sets can show. The probe is no candidate, since a block that mimalloc moves leaves its old bytes behind. The tables are `OUTSIDE-explore-result-table.md` and `OUTSIDE-explore-result-table-2.md`.

**Added 12:18 UTC: the prototype's second step, which takes the clearing's cost in resident memory away.** A probe that clears blocks under 64 KiB alone reads as the whole clearing does in CPU time (222.5 against 224.5 ticks on the large window, 154.5 against 152.5 on a small one; 4 runs each) and nearly as the default branch does in resident memory (109,058 kB against 105,306 kB, where the whole clearing stands at 123,598 kB): the CPU cost stands in the small blocks, and the large blocks cost memory, since zeros written over a block's unused capacity make its pages resident. So `3c80c889ff` clears a block of 64 KiB or more by giving its whole pages back to the kernel (`madvise` with `MADV_DONTNEED`, behind which the kernel answers a read of private anonymous memory with zeros) and writes over its two ends; where the kernel refuses, the block is written over whole. 6 runs a build, alternating, at two windows:

| last request | build | daemon's CPU time, ticks of 10 ms | time over the 120 steps, ms | peak resident set, kB |
|---|---|---|---|---|
| 169,156 bytes | default branch | 150 (148..151) | 3,074 (3,061..3,104) | 106,538 (105,364..107,508) |
| 169,156 bytes | first step alone | 156 (146..158) | 3,120.5 (3,047..3,139) | 120,108 (116,668..127,428) |
| 169,156 bytes | both steps | 155.5 (153..158) | 3,105 (3,079..3,126) | 97,682 (96,764..98,300) |
| 1,980,676 bytes | default branch | 208 (196..212) | 4,926.5 (4,858..4,946) | 144,918 (137,708..166,552) |
| 1,980,676 bytes | first step alone | 225 (216..228) | 5,037 (4,963..5,077) | 149,118 (136,228..160,720) |
| 1,980,676 bytes | both steps | 228.5 (224..232) | 5,070 (5,047..5,080) | 129,860 (125,604..137,268) |

So the prototype as it stands costs 3.7 and 9.9 percent of the daemon's CPU time and 1.0 and 2.9 percent of the time a step at the two windows, and its peak resident set stands 8.3 and 10.4 percent below the default branch's. The copies read as with the first step: 3 while the window holds a listed result and 0 from the fold on in Pi with results of 2,500, 64,000 and 400,000 bytes (3 cells; for the last size the default branch reads 20 behind the turn, 7 behind the fold and 6 behind 33 turns of another session, 1 cell), 0 in OpenCode (1 cell), 0 in the gateway behind the Find's answer (1 cell). The checks on this tree: `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`, exit 0; `cargo nextest run --profile ci -p daemon -p portable-gateway --locked`: "8303 tests run: 8303 passed (14 slow), 111 skipped". The allocator's test now frees a block of 1,048,676 bytes as well, and a build that gives the pages back and leaves the two ends fails it: "left: [(64, true), (4096, true), (16, true), (1048676, false)]". What the step rests on: mimalloc and glibc map private anonymous memory; of a shared or a file-backed mapping the kernel keeps a discarded page's content, so an allocator that maps otherwise would need the write.
