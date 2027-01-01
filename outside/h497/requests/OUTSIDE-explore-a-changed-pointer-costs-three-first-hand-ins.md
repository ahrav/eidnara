OUTSIDE explore: a changed pointer costs three first hand-ins, and each change leaves 12 KB in the store

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h497 (explore, fields; O3.2). Build: the default branch's tip `479679e536` with one test file added (no product code changed for these runs), release profile, `--all-features`. Host: x86_64 (`uname -m`), 96 cores; the data roots stand on xfs over an NVMe device, where one 4 KiB write with `oflag=dsync` takes 1.9 ms (`dd if=/dev/zero of=F bs=4k count=2000 oflag=dsync`: 3.80 s, run twice). The Kernel store runs in WAL mode with `synchronous=FULL` (`crates/kernel/src/open.rs`).

**What I ran.** The real handler and the real Kernel store, driven through `kernel.commit` as the landed tests of `crates/daemon/tests/workspace_lifecycle/references.rs` drive it: 1,000 keys through one route under one principal, each answer awaited before the next call, as a host that follows the client rules sends them. A reference here is a key of 13 bytes and two fields of 56 bytes together. On the branch `eid-outside/eid-1/outside-h497-fields` at `e925c36c3f`:

`H497_ARM=landed H497_N=1000 cargo test --release --locked -p daemon --all-features --test workspace_lifecycle h497_the_operations_in_turn -- --ignored --nocapture --test-threads=1`

`H497_ARM=none` is the same code with the truncating checkpoint refused by the suite's own hook (`on_storage_step_for_test(LogTruncate)`), so that the commit alone is timed.

**What I saw, time** (milliseconds a call; three runs of each rule, the third on the branch's build with the prototype off; the sum is of the 1,000 calls):

| operation | landed: median | landed: 95th | landed: sum of 1,000 | checkpoints | checkpoint refused: median | refused: sum of 1,000 |
| --- | --- | --- | --- | --- | --- | --- |
| a first hand-in | 3.50, 3.50, 3.48 | 8.9, 8.5, 8.7 | 3.96 s, 3.95 s, 3.94 s | 0 | 3.48, 3.49, 3.49 | 3.93 s, 3.93 s, 3.93 s |
| a hand-in over an earlier one | 11.60, 11.63, 11.67 | 12.2, 12.5, 12.3 | 11.46 s, 11.52 s, 11.50 s | 1,000 | 4.03, 4.03, 4.00 | 4.77 s, 4.77 s, 4.75 s |
| the same, a second round | 11.66, 11.75, 11.45 | 12.3, 12.6, 12.1 | 11.50 s, 11.62 s, 11.30 s | 1,000 | 4.07, 3.99, 4.02 | 4.88 s, 4.79 s, 4.83 s |
| a hand-in sent again as it stands (a new operation key) | 1.57, 1.59, 1.57 | 2.7, 2.7, 2.7 | 1.82 s, 1.84 s, 1.82 s | 0 | 1.55, 1.53, 1.56 | 1.77 s, 1.75 s, 1.76 s |
| a retirement | 9.09, 9.13, 8.91 | 9.7, 9.9, 9.5 | 8.92 s, 8.98 s, 8.72 s | 1,000 | 2.36, 2.26, 2.32 | 2.76 s, 2.61 s, 2.71 s |

The spread of the same build against itself is under 3 percent on every median (11.45 to 11.75). So on this device a hand-in over an earlier one costs 3.3 times a first hand-in, and the truncating checkpoint is 58 percent of it (6.7 s of 11.5 s in 1,000 calls) and 69 percent of a retirement (6.2 s of 8.9 s). Each of the 1,000 overwriting calls ran its own checkpoint (the hook counted 1,000), inside the request and with the store's one writer held.

In a host's terms: the end of one principal's access to 10,000 records is 10,000 retirements in series, 91 s at this rate; 100,000 changed records are 19 minutes; a first hand-in of the same 100,000 is 6.6 minutes.

**What I saw, what stays.** `h497_what_an_operation_leaves` counts, behind a checkpoint that the test runs itself between the phases, the rows of every table and the bytes of the pages in use (`page_count` less `freelist_count`, times `page_size`), and reads `dbstat` for each table and index. Per call, two runs of 1,000 calls each:

| operation | bytes in use per call | rows per call |
| --- | --- | --- |
| a first hand-in | 8,196 and 8,192 | `decisions` 1, `object_registry` 1, `admission_decisions` 1, `change_event` 2, `outbox` 2, `commit_log` 1, `operation_receipts` 1 |
| a hand-in over an earlier one | 12,009 and 12,018 (second round 12,005 and 12,014) | `decisions` 1, `object_registry` 1, `admission_decisions` 1, `change_event` 4, `outbox` 4, `commit_log` 1, `operation_receipts` 1 |
| a hand-in sent again as it stands | 1,323 and 1,348 | `commit_log` 1, `operation_receipts` 1 |
| a retirement | 5,083 and 5,030 | `change_event` 2, `outbox` 2, `commit_log` 1, `operation_receipts` 1 |

By `dbstat`, of the 12,018 bytes of a hand-in over an earlier one: `outbox` 4,108 and its three indexes 184; `change_event` 3,289 and its three indexes 766; `decisions` 512 and its indexes 470; `admission_decisions` 340 and its indexes 426; `object_registry` 209 and its indexes 417; `operation_receipts` 410 and its indexes 278; `commit_log` 340 and its indexes 266. The store has one statement that takes rows out of any of these tables, `DELETE FROM outbox WHERE commit_seq<=?1` (`crates/kernel/src/outbox.rs:749`), which runs once a consumer has passed; I ran no consumer. With the outbox pruned about 7.7 KB of each change stay, without it 12.0 KB, for a reference whose own text is 69 bytes. None of these rows holds the text of an overwritten reference (the landed tests scan for that, and my part 2 scans too); what stays is ids, digests, orders and the events.

**A key's history.** `h497_a_keys_history` hands one key in 10,000 times, each above the last. With the checkpoint refused the median of a call is 3.5 ms at revisions 11 to 100, 3.8 ms at 101 to 1,000 and 4.0 ms at 1,001 to 10,000; under the landed rule 10.4 ms, 11.0 ms and 11.0 ms. So the search for the newest stored revision "in steps that double and then halve" (`Row::newest` in `reference.rs`) is no cost beside a sync, as I expected. The rows are the cost: at 12 KB a change the 10,000 revisions of that one key come to 120 MB of store (computed from the table above, not read from that run).

**Other writes ahead in the log.** `h497_other_writes_ahead_in_the_log`: a hand-in over an earlier one behind 0, 8, 64 and 512 commits of another caller's memories (30 calls each): median 10.4, 10.0, 10.8 and 12.1 ms, with 0, 1.7, 4.3 and 4.3 MB in the log ahead of it. The log is held near 4 MB by SQLite's own checkpoint at 1,000 pages, so the growth is 1.7 ms at most. I expected more; this part of the bet found little.

**Where it stands in the code.** `run` in `crates/daemon/src/kernel_routes/commit.rs`: `if overwrote { ... store.checkpoint_truncate(until) }`, once a commit, inside the request. `checkpoint_truncate` in `crates/kernel/src/open.rs`: the store's writer, `PRAGMA wal_checkpoint(TRUNCATE)`, then a sync of the log. `Row::end` and `refer` in `crates/daemon/src/kernel_routes/reference.rs`: each hand-in that takes effect writes a further stored revision, and none is ever taken out. Wire document, Section 7.22: "Each stands alone in its commit".

**What I would change, and what the fields say.** Two things, both measured here and neither needed for the statement's letter. (1) The checkpoint: a kernel's block layer gave up a discard at every delete for one that a debt drives; the comparison stands in `OUTSIDE-explore-a-purge-that-a-debt-drives.md`. (2) The rows: a database that keeps every version of a row also has a vacuum. A reference's dead revisions carry nothing that the newest one does not (the order is the newest's; the text is overwritten), so a key needs one row behind its `retire` and one while it stands. I measured the growth and built no cure for it; h349's replaceable row of 30 December is the nearest earlier idea, on a prototype table of its own.

**For and against O3.2.** Neither: every row that stays is an identifier, a digest, an order or an event, with no text. This finding is a cost of the landed way of keeping it so.

**Limits.** One host, one device, one principal, 1,000 keys of 69 bytes; each figure is from three runs (time) or two (bytes) that agree within 3 percent. No gateway stood in front (the gateway of the tip lists `host_references` for no binding), so a `write`'s own cost on top is not in these figures. The outbox was not pruned. The figures say nothing of a slower or a faster device than one whose sync takes 1.9 ms.

**Records.** `~/research/outside/p1-landed-run1.tsv`, `p1-landed-run2.tsv`, `p3-landed-run3.tsv`, `p1-none-run1.tsv`, `p1-none-run2.tsv`, `p3-none-run3.tsv`, `p1-leaves-run1.tsv`, `p1-leaves-run2.tsv`, `p1-history-none-run1.tsv`, `p1-history-landed-run1.tsv`, `p1-ahead-landed-run1.tsv`, `p1-ahead-none-run1.tsv`; they go onto the branch under `outside/h497/` with the seat's last commit.
