OUTSIDE explore: what the store's chained position costs: 0.38 microseconds a commit to make whole, 0.24 ms for a tail of 1,000 commits, against 2.5 ms for a bound Bind of a release build

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h458 (explore, fields; statement O2.1). The finding `OUTSIDE-explore-position-needs-history` shows that a host needs the store's history, as a digest chained over `commit_log.transaction_id`, to tell a continued store from one put back and written again. This request is the measurement of what that digest costs, taken on this host: x86_64, 96 processors, the files on `/dev/nvme0n1p1`, load average 1.6 at the time, the seat's own idle daemon beside it.

**What was measured.** `crates/kernel/examples/store_position_cost.rs` on my branch, built with `cargo build --release --locked -p kernel --example store_position_cost` at `d515c65a30`. For each count it makes a file that holds `commit_log` and `kernel_format_marker` as the Kernel store's schema declares them (the table, its `UNIQUE` on `transaction_id`, the index `idx_commit_operation`), with one row a commit in the shape that a seeded memory leaves (a 64-character transaction id, a 129-character operation key, a 64-character request digest). It then times, seven runs each: (a) the chain over every commit on a new read-only connection, (b) the chain over the last 1,000 commits from a kept value on an open connection, (c) the read of the transaction id at one position. The page cache is warm: the file was written a moment before.

```
$ ./target/release/examples/store_position_cost $S/cost 1000 10000 100000 1000000      (run 2 of 3)
commits=1000 file_bytes=618496 whole_chain_us=[718, 1181, 1234] tail_1000_us=[234, 236, 1027] point_us=[5, 5, 8]
commits=10000 file_bytes=5926912 whole_chain_us=[5088, 5333, 6282] tail_1000_us=[235, 238, 984] point_us=[5, 5, 12]
commits=100000 file_bytes=59805696 whole_chain_us=[38474, 39617, 40368] tail_1000_us=[231, 235, 1901] point_us=[5, 5, 12]
commits=1000000 file_bytes=597942272 whole_chain_us=[375122, 375726, 392466] tail_1000_us=[231, 237, 1160] point_us=[5, 5, 14]
```

Each bracket is the least, the median and the greatest of seven runs in microseconds. The program ran three times; the medians of the three:

| Commits | File bytes | Whole chain, new connection (median of 7; three runs) | Tail of 1,000 (median) | One position (median) |
| --- | --- | --- | --- | --- |
| 1,000 | 618,496 | 1.91, 1.18, 1.31 ms | 0.24, 0.24, 0.24 ms | 5 µs |
| 10,000 | 5,926,912 | 6.29, 5.33, 5.21 ms | 0.24, 0.24, 0.24 ms | 5 µs |
| 100,000 | 59,805,696 | 40.1, 39.6, 39.4 ms | 0.24, 0.24, 0.24 ms | 5 µs |
| 1,000,000 | 597,942,272 | 377.7, 375.7, 375.7 ms | 0.23, 0.24, 0.24 ms | 5 µs |

The same build against itself: the three medians of the whole chain differ by 1.8% at 100,000 commits and 0.5% at 1,000,000; at 1,000 and 10,000 by 62% and 21%, the first of the three runs being the slow one at both sizes, for a cause I did not look for. In every bracket one of the seven runs of the tail took 0.9 to 2.0 ms; I did not record which.

**What a Bind costs today, same host.** A release build of `eidnara-host` at `d515c65a30` (`cargo build --release --locked -p daemon --bin eidnara-host`, program file sha256 `82586aac…c809a2`), started with a payload manifest written in the pinned build's shape, a data root of its own, one seeded memory. Thirty gateways one after the other, one unmapped Bind each, the `duration_us` of the gateway's line `"outcome":"bound"`; three sets:

```
n=30 min=2400 median=2560 p90=2700 max=2858 (microseconds)
n=30 min=2341 median=2488 p90=2634 max=2777 (microseconds)
n=30 min=2306 median=2497 p90=2575 max=2628 (microseconds)
```

The three medians differ by 2.9%. (On the debug build of the scenario runs, 16 bound Binds took 7.6 to 9.4 ms, median 8.3 ms.)

**What follows.**
- Made whole at every Bind, the chain would cost 2 Binds at 10,000 commits, 16 at 100,000 and 150 at 1,000,000 (5.3, 39.6 and 376 ms against 2.5 ms). That is no design.
- Made once at the daemon's start and carried forward, it costs the start 0.38 µs a commit (0.38 s at a million) and each later commit one SHA-256 of about 112 bytes. A Bind then reads a value from memory. The Kernel store's rule that no table, column, index or trigger is added holds: the value is a function of `kernel_format_marker` and `commit_log`, kept in memory.
- A host's kept position is behind the tip as a rule, so the check needs the chain at an older commit. With one kept value every 1,024 commits (32 bytes each, 31 KB a million commits) the check walks at most 1,023 commits, 0.24 ms by the tail's figure, a tenth of a Bind. Without them it walks from the start: the whole-chain column.
- The transaction id at one position costs 5 µs, and the scenario rows R4 and M-R3 show that it does not suffice.
- What the commits themselves add: on the scenario store every `host stop` and `host start` wrote one commit each (`deregister:claim-sources@N`, `register:claim-sources@N`), a correction one more some seconds later (`claim-retire:<object id>`), and the puts of a workspace one `source-descriptor` publication (once behind the six puts of `ws-h`, once behind the two of `alpha`). So the position moves with the daemon's own life, by about two commits a restart; a host must read "the store is past my position" as the ordinary case and ask only whether its position is on the store's history.

**Limits.** A synthetic `commit_log` of one row shape; a real store's rows differ in the lengths of producer, operation key and actor. Warm page cache; a first read of a cold file adds the disk's time for 0.6 KB a commit. One host. The in-memory value and the kept values every 1,024 commits were a design when this was measured; they are built since in `crates/kernel/src/position.rs` of the branch, and the request `OUTSIDE-explore-position-prototype` holds what a Bind pays with them (0.1 to 0.3 ms, and 35 ms once behind a start at 100,000 commits). The standalone example `store_position` walks from the start at each call. The Bind figure is an unmapped Bind of version 2 on a store of one memory.
