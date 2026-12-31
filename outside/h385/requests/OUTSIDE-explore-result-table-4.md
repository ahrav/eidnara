OUTSIDE explore: result table, a fourth part that corrects one sentence of the third: first starts at once take the same time with the clone, so the copy's bytes do not hold them

## What I need

Nothing. This is an outside seat's addition to its result table, filed behind the result note because its two runs ended at 02:33 UTC. It takes back one sentence of `OUTSIDE-explore-result-table-3`.

## What I have

Seat outside-h385-system (explore, system; O2.7). `outside/h385/many.sh <build> <N> par <dir>` on `eid-outside/eid-1/outside-h385-system`: N organizations with equal names, a fresh root each, all first starts at once, then one note, three Finds and one Read for each. `final` is the release build of the branch's two prototype commits (the daemon's flag, 1ea70cda2d, and the clone, 6d75272fee) with a payload of the launcher alone; `tip` is f33db02f65.

| build | N, all at once | all started | every daemon `running` | a start, ms: least / median / most | Finds, not as required | Reads, of another organization's text | the daemons' PSS, sum and mean |
| --- | --- | --- | --- | --- | --- | --- | --- |
| tip (copies the build) | 64 | 6.94 s | 64 of 64 | 2,387 / 6,604 / 6,796 | 192, 0 | 64, 0 | 8,580 MB, 134.1 MB |
| final (clones it) | 64 | 6.92 s | 64 of 64 | 4,682 / 6,699 / 6,773 | 192, 0 | 64, 0 | 4,753 MB, 74.3 MB |
| tip (copies the build) | 256 | 29.3 s | 256 of 256 | 7,181 / 28,401 / 28,708 | 768, 0 | 256, 0 | 33,663 MB, 131.5 MB |
| final (clones it) | 256 | 29.0 s | 256 of 256 | 11,155 / 28,339 / 28,800 | 768, 0 | 256, 0 | 19,026 MB, 74.3 MB |

**The sentence taken back.** Part 3 said: "First starts at once are held by the copy of the build under each root: 256 starts wrote 15.3 GB in 29.3 s, about 520 MB/s, and each waited for it." The clone writes none of those bytes (2.2 MB a root against 61.8 MB by `disk.sh`, table 5 of part 2), and 64 and 256 first starts at once took the same time with it. So the bytes of the copy are not what holds first starts at once. What I can show beside it: one first start, with the daemon's first four seconds behind it, issues 76 to 78 `fsync` and `fdatasync` calls (`strace -f -T` of the two runs that counted the five reads: 78 calls and 0.138 s inside them on the tip, 76 and 0.099 s with the clone, each alone), so 256 at once issue about 20,000 on one volume. I did not measure that this is the cause.

**What stands of the clone beside it.** A first start alone is slower with the clone (617 to 628 ms against 432 to 435 ms); 64 and 256 at once are as fast; the disk is 2.2 MB a root against 61.8 MB. With the flag the 256 daemons held 19.0 GB in place of 33.7 GB.

**One line for a ticket's list.** The count of `fsync` calls in a first start, and whether a host that brings up many roots at once could be spared some of them (`crates/host-runtime/src/generation.rs`, `sync_group` and the directory syncs behind it): 29 s for 256 roots on this host, with or without the copy.
