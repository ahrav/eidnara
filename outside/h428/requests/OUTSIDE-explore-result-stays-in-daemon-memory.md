OUTSIDE explore: a listed tool's result stands on in the daemon's memory behind the fold and the session's end, in what the allocator freed and never cleared

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h428 (explore, system), for the source's statement O3.3, its first part ("transient-only content stays with the host"). Host x86_64 (`uname -m`), default branch at `0826bd0a30`, branch `eid-outside/eid-1/outside-h428-system`.

**What I saw.** One Pi session (Pi 1.10.0, the repository's e2e classes, a scripted provider) on the direct-host fixture daemon in release profile, with `retention.transient_tools: ["probe"]`. The model calls `probe`; its result holds a word that stands nowhere else (`lr`), its `details` another (`ld`); the model's first answer to the request that carried the result holds a third (`la`) and calls a tool with a fourth as its argument (`lg`). At eleven instants a scanner of my own reads the daemon's memory through `/proc/<pid>/mem`, mapping by mapping, and the transport's memfd through `/proc/<pid>/fd`, and counts each word. It writes nothing into the daemon and signals nothing. Copies in the daemon's memory, least..most over 7 cells of the default branch's build (2 cells for the last row):

| instant | listed result `lr` | its details `ld` | first answer `la` | its call's argument `lg` | never sent `nv` |
|---|---|---|---|---|---|
| before the first turn | 0 | 0 | 0 | 0 | 0 |
| behind the turn that carried the result | 18..20 | 5 | 12..13 | 5..8 | 0 |
| four typed turns later | 22..31 | 5..8 | 24..31 | 11..15 | 0 |
| behind Eidnara's fold (the request holds the result 0 times) | 5..12 | 1..5 | 5..13 | 3..5 | 0 |
| behind Pi's end (the route is gone) | 5..12 | 1..5 | 3..10 | 2..5 | 0 |
| 120 s idle behind that (1 cell) | 6 | 5 | 8 | 5 | 0 |
| behind 3 turns of another project's session | 4..11 | 1..5 | 3..8 | 2..5 | 0 |
| behind 30 turns more of it (2 cells) | 1..2 | 1 | 1..4 | 1..2 | 0 |

Word for word, one cell's lines (`run-L-aaa003.log`):

```
daemon	1-listed-turn	lr01=20 lr02=0 ld01=5 ld02=0 la01=12 la02=0 lg01=6 lg02=0 ur01=0 ... nv01=0 nv02=0
daemon	5-behind-fold	lr01=11 lr02=0 ld01=5 ld02=0 la01=9 la02=0 lg01=5 lg02=0 ...
daemon	7-pi-ended	lr01=6 lr02=0 ld01=5 ld02=0 la01=8 la02=0 lg01=5 lg02=0 ...
daemon	8-idle-120s	lr01=6 lr02=0 ld01=5 ld02=0 la01=8 la02=0 lg01=5 lg02=0 ...
```

and one hit of the scan behind another session's work (`scan-L-aaa001-daemon-9-other-session-three-turns.tsv`):

```
0x2e7f3975270	anon-private	yes	rw-p	-	The prepared value 1 follows on the next line.\nh428lraaa00101q\nboundary. history_summarizer history_segment s
```

Every copy stood in a mapping that a core record of the daemon would hold (the process's `coredump_filter` is `0x33`; the column `yes`): private anonymous memory, and while the window holds the result one copy in the frame of the transport's ring (`/memfd:shm-transport`). On disk below the daemon's data root the listed result stood in 0 files at every instant (the unlisted tool's in 2 to 3), which is what seat h322 found over 2,249 searches. The controls: a word that is never sent reads 0 everywhere; with no tool listed (arm U, 2 cells) the same result reads 26..29, then 8 behind the fold; a typed line reads 21 and more.

**What holds the copies.** The same build with an allocator that writes zeros over each block as it is freed (an instrument on my branch, switched by the fixture's environment; with the switch off it reads as the default branch does: 18, 25, 7, 7) reads, in 4 of 4 cells: 3 copies of the result while the window holds it (1 in the ring's frame, 2 in the daemon's heap, where it keeps the session's last request and its previous output between passes, by my reading of `crates/daemon/src/lib.rs`; no run of mine names the two holders), 2 of its details, 3 to 4 of the first answer, 3 of the argument, and 0 of each behind the fold, behind Pi's end, behind 120 s and behind 33 turns of another session. So of the 18 to 31 copies on the default branch 3 are held, and the 5 to 12 that stand behind the fold and the session's end are held by nothing: the daemon dropped them (`purge_session_state` in `crates/daemon/src/lib.rs` at the route's end, the kept window at each pass), and the bytes stayed where they were, since mimalloc clears nothing that it frees. Later work of another session wrote over some and not all (5 to 1, 5 to 2).

**Where in the code.** `crates/daemon/src/bin/eidnara-host.rs:25` and `crates/daemon/examples/direct_host_fixture.rs` (`static GLOBAL_ALLOCATOR: mimalloc::MiMalloc`, with `mimalloc = { version = "0.1", default-features = false }` in `crates/daemon/Cargo.toml`). The daemon wraps its credentials in `zeroize::Zeroizing` (13 files of `crates/daemon/src` and `crates/host-runtime/src`) and nothing of a window. `grep -rn -E 'PR_SET_DUMPABLE|set_dumpable|RLIMIT_CORE|MADV_DONTDUMP' --include='*.rs' --include='*.ts' --include='*.toml' crates packages/*/src` gives 0 lines: the process can be dumped and read by its user. What is held between passes: the kept snapshot of the last request (`TRANSFORM_SNAPSHOT_BUDGET_BYTES`, 64 MiB) and the previous outputs (`TRANSFORM_SERVE_CACHE_COMBINED_BUDGET_BYTES`, 512 MiB), each bounded by bytes and by no time.

**For the statement.** Not met, in each row of the table behind the first: a listed tool's result, its details, the model's first answer and its call's argument stand in a process of Eidnara's for as long as nothing happens to write over them, 120 s idle included, and a core record of the daemon (a `SIGSEGV`, a `SIGABRT`, a `SIGQUIT`; `systemd-coredump` keeps it on disk where the login's core limit allows) would carry them into a file. No sentence of the documents is contradicted: the README says what Eidnara writes ("not into the session's stored history, a summary, a captured source, a memory, a log or a temporary file") and says nothing of memory, and `docs/DECISIONS.md` holds no line on it. No core was made here: this host pipes cores to `systemd-coredump` and holds every process to a core limit of 1 byte, so the scan reads what the core filter names.

**What I would change.** The allocator of `eidnara-host` clears what it frees (the prototype is my next request, with its cost): the table then reads 0 behind the fold and behind the session, for a listed tool and for everything else that the daemon drops. That leaves the 3 copies while the window holds the result (the ring's frame, and the kept window, which could keep the stand-in that a row keeps), and it leaves the question whether the daemon should be dumpable at all.

**The run again.** After `cargo build --release -p daemon --example direct_host_fixture --features direct-host-fixture --locked`, `bun install --frozen-lockfile` and the builds of `packages/shm-native`, `packages/opencode-plugin` and `packages/pi-plugin`, with `S` a scratch directory:

```sh
rustc -O --edition 2021 -o "$S/memscan" outside/h428/rig/memscan.rs
outside/h428/rig/run-cell.sh "$S" c1 aaa001 L 30,120 "$PWD/target/release/examples/direct_host_fixture" 0826bd0a30
bun outside/h428/rig/table.ts "$S/out"
```

**Limits.** The fixture daemon, not `eidnara-host` from a payload (the fixture's comment: "The fixture allocates as `eidnara-host` does"); one result of some 2,500 bytes a cell; a scripted model; 7 cells and 2 of the control on the default branch, 4 with the instrument, each a fresh daemon; OpenCode not run; the first four cells' scanner read the ring's mapped pages, the later ones the ring's file whole (both found the one frame). The counts of freed copies vary with what the allocator reuses (the ranges above); the held copies were the same in every cell.

**Added 10:58 UTC: two more sizes, and the one sentence of the documents that speaks of memory.** A result of some 700 bytes (1 cell, `aal001`): 28 copies behind its turn, 16 behind the fold, 15 behind Pi's end, 11 behind 33 turns of another session. A result of some 64,000 bytes (2 cells, `aam001` and `aam002`, with a window of 200,000 tokens): 18 behind its turn, 8..16 behind the fold, 7..13 behind Pi's end, 5..12 behind 33 turns of another session, which is 320 to 770 kB of one result's text in freed memory; with the prototype's allocator (1 cell, `aan001`) 3 to 4 while the window holds it and 0 from the fold on. Section 7.9 of `docs/host-wire-protocol.md` says of an assistant fragment that waits for its class: "Until then the daemon holds it in memory alone, under a bound in count and in bytes. The hold ends when its route ends or is bound again", and "A pass drops a fragment shown transient". Both are true of the hold and not of the bytes: the first answer's text stands in the daemon's memory in 3 to 10 copies behind Pi's end (7 cells), and no run of mine says which of them the dropped fragment left.

**Added 11:59 UTC: the commonest case, a session that ends without a fold.** Pi, 2 cells of the default branch's build (`aas001`, `aas002`): the listed turn, then Pi's end. The result stands in 15..18 copies behind its turn, in 14..16 behind Pi's end, in 13..14 after 15 s, in 7..10 behind 3 turns of another project's session and in 1 behind 33; the first answer in 11, 9, 9, 3..5 and 1..2. With the clearing (2 cells) the 3 copies that the window's session holds go at its route's end: 3, then 0 at every later instant. So the two copies in the daemon's heap are the session's own state, which ends with its route; that much is now a run's word and not my reading alone.
