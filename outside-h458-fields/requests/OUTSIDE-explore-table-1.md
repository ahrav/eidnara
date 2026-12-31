OUTSIDE explore: the result table, part 1: the store's history under one Bind, row by row (seat h458, O2.1)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h458 (explore, fields; statement O2.1; bet of 17:00 UTC on 31 December). Build: `cargo build --locked -p daemon --bin eidnara-host` (debug profile, stripped) at the default branch's `d515c65a30`, program file sha256 `3bc0a138…971c7f`; host x86_64; one data root `$S/k` with configuration home and home of its own. Every row is one run but R3, R4 and M-R3 (two runs each, equal lines). The lines sent and answered stand whole in `~/research/outside/runs.log` and on the branch `eid-outside/eid-1/outside-h458-fields` under `outside-h458-fields/`; the row's name is the log's heading.

**What the host kept.** For the rows C and R, seven pairs of the unmapped workspace `ws-h` (Bind: versions `[1,2]`, principal `alice`, host session `s-1`) and the position `store fdaac6ec79c5a4ee38f7b0d15ac660da, seq 13, tx 5173094e…, chain d30c2666…`. For the rows M, two pairs of the workspace `alpha` mapped to the Git checkout `$S/p/alpha` (`existing_project: true`) and the position `seq 23, tx b5d8a72f…, chain 3fbd1a20…` of the same store.

**The three checks** (`store_position check`, the seat's prototype): `id+pos` is the store's id and a position that is not lower (seat h454's proposal); `id+pos+tx` adds the transaction id at the kept position; `chain` is the digest chained over every commit up to the kept position.

| Row | What was done between the host's two Binds | Kept pairs read again: as kept / told `changed` or `missing` / `content` with another text | id+pos | id+pos+tx | chain | Store's position then |
| --- | --- | --- | --- | --- | --- | --- |
| C1 | a new gateway | 7 / 0 / 0 | continues | continues | continues | (not read) |
| C2 | `host restart` | 7 / 0 / 0 | continues | continues | continues | seq 18 |
| C3 | an eighth memory written | 7 / 0 / 0 | continues | continues | continues | seq 19 |
| C4 | a kept record corrected in the same store | 6 / 1 / 0 | continues | continues | continues | seq 20 |
| R1 | root removed, made anew at the same path, seven memories under the same names with other texts | 0 / 2 / 5 | other_store | other_store | other_store | store d999e7f0…, seq 8 |
| R2 | copy A put back (README's way back), nothing written | 4 / 3 / 0 | behind | behind | behind | seq 10 |
| R3 | copy A put back, two other corrections and another seventh memory | 4 / 0 / 3 | **continues** | diverged | diverged | seq 13, tx f3de58e2…, chain d0c7d18f… |
| R4 | copy A put back, one other correction, the two later statements of state B sent again as they were | 6 / 0 / 1 | **continues** | **continues** | diverged | seq 13, tx 5173094e… (the kept one), chain f10a2fbe… |
| R5 | a second data root with its own daemon and copy A as its `context` (README's steps to another machine), written as in R3, bound by the first root's host | 4 / 0 / 3 | **continues** | diverged | diverged | seq 13, chain d0c7d18f… |
| R5a | the position kept at copy A (seq 9) held against the second root, before and behind its writes, and against the first root | (no pair differs) | continues | continues | continues | |
| M-C1 | a new gateway, the mapped Bind | 2 / 0 / 0 | continues | continues | continues | (not read) |
| M-R3, at once | the copy made before the correction put back, one other correction; read at 17:16:18 | 1 / 0 / 1 | behind | behind | behind | seq 22 |
| M-R3, 32 s later | nothing sent; the daemon's own `claim-retire` commit has landed; read at 17:16:50 | 1 / 0 / 1 | **continues** | **continues** | diverged | seq 23, tx b5d8a72f… (the kept one), chain 9258d913… |
| R7 | the Kernel store's file alone put back from copy A, the side record `acknowledged-commits` left (not a README step) | Read `unavailable`, Find `unavailable` | (the store does not open) | | | the file holds 9 commits, the record names 17 |

A bold `continues` is a check that passed while a kept pair answered `content` with another text.

**R7, the product's own check.** Where the store's file alone goes back and its side record stays, the daemon refuses the store: its log says `kernel store open failed after 0.01s: kernel store identity could not be established safely: ".../kernel.sqlite" does not hold every commit that ".../acknowledged-commits" records as acknowledged`, `status` says `kernel_unavailable`, Bind still answers `bound`, and a Read and a Find answer `unavailable`. That check compares a position (`crates/kernel/src/commit_record.rs`: "It compares a position, not pages"), and the README's two acts replace `context` whole, record and all, so it has nothing to hold the store against in R2 to R5.

**Sums.** 14 rows, 13 scenarios. In 5 scenarios (R1, R3, R4, R5, M-R3) kept pairs answered `content` with another text: 13 pairs of 30 read. In 1 (R2) the host was told `changed` to an earlier text and `missing`. Id and position: wrong in 4 of the 6 non-continuations whose store opened (R3, R4, R5, M-R3 once the daemon's commit had landed). Id, position and tip transaction id: wrong in 2 (R4, M-R3). The chain: wrong in 0. No check raised an alarm in the 5 controls and the 3 holds of the copy's own position.

**What a host can read today (row S of the log).** Bind's answer with the handle masked, the gateway's line of the bound Bind with its two times masked, and `host status`, taken at state B and behind R3: 969 bytes each, `cmp` exits 0, sha256 `bef4506ceb47c873…` both. The three lines:

```
{"request_id":"b-1","version":2,"handle":"H","capabilities":[{"source":"memory","operations":["find","read"],"retention":"durable"},{"source":"host_records","operations":["find"],"candidates":true,"retention":"transient"}],"scope":{"workspace":"ws-h","principal":"alice"}}
{"event":"answered","request_id":"b-1","outcome":"bound","duration_us":N,"wait_us":N,"data_root":"/data/tsw/tmp/h458.eGXHmV/k"}
{"schema":"eidnara.daemon/v1","command":"status","ok":true,"state":"running","reason":"healthy",…,"data_root":"/data/tsw/tmp/h458.eGXHmV/k"}
```

**Cases in which O2.1 was not met.** R1, R3, R4, R5 and M-R3: equal workspace, principal and session (and in M-R3 an equal mapped directory of a project that exists) read another text under a kept key and revision, with `content`. R2: the memories went back to an earlier state and the host was told `changed` and `missing`, not that the store is an earlier one. Cases for it: C1 to C4, M-C1 and R5a, where the same ids gave the same memory or the contract's own word.

**Sentences of the documents against the runs.**
- `docs/portable-contract.md`, "Keys and revisions": "Within one store, a key and a revision of one source name one content, source kind and lineage". R3, R4 and M-R3 contradict it where "one store" is read as the data root, as its path, or as the store's incarnation id, which are the three things an operator or the daemon can name, and R5 under the third reading; the document does not say what one store is.
- The same section: "A store restored from a backup is outside version 1." Every Bind of these rows was answered `"version":2`. The document has no sentence on a store put back under version 2, and the next sentence but one extends the pair's promise under version 2 ("Under version 2 the pair names one `scope`, one `author` and one `applies_to` as well").
- README, the way back: "What the later build stored is then gone, and what you marked, retired, dropped or deleted after you made the copy is back as it stood then". True of what a person sees; it has no word on a key and revision that a host kept, which R2 to R4 show to name an earlier or another text.
- README, "To take the memory to another machine": "two stores cannot be joined, so what that machine remembered is not in the copy". R5: the two machines' stores then carry one incarnation id and each goes on, and a host of the first reads the second's other text under its kept pairs.

**The Kernel's own restore, by a library call.** `KernelStore::restore` (`crates/kernel/src/backup.rs:430`) is reached by no command of this build (its callers under `crates/daemon` are tests), so a person cannot make that row. I ran it in a test of the branch, `crates/kernel/tests/kernel_store_position.rs`, `behind_the_kernels_own_restore_a_position_kept_past_the_backup_is_behind_and_then_diverged`: a backup behind two commits, two more commits, the restore. The store's id stays; a position kept ahead of the backup `continues`; one kept past it is `behind`, and `diverged` once the restored store is written another way past it. The Kernel guards its own consumers against this case with an in-process generation (`CommitReadIncarnation.restore_generation`, `crates/kernel/src/commit_read.rs:25-33`: "A restore keeps `open_nonce` but can let later commits reuse sequences a captured request already names"), which a copy put back by hand does not move and which no host sees.

**Not run.** The Memory Store put back alone, a Pi or OpenCode session, and the open branch's `write`.

**The scripts.** `gw.sh` (one gateway, one Bind, Reads), `lib.sh` (the seeding statements, the copy and its return, the kept pairs and the three checks), on the branch beside the log.
