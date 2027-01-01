OUTSIDE explore: the product's own pages are such a reader: beside matching pages a changed pointer costs 31 ms in place of 12 at 20,000 references

## What I need

Nothing. This is an outside seat's finding for the lead. It takes away the chief limit of `OUTSIDE-explore-a-reader-on-the-log-holds-the-writer-and-the-retired-field-stays.md`, whose reader was a connection of the test's own.

## What I have

Seat h497 (explore, fields; O3.2). Build: the branch `eid-outside/eid-1/outside-h497-fields`, the product code of `a3b5d832aa`; `landed` and `none` are the tip's rule on that build. x86_64, xfs over NVMe.

**What I ran.** `h497_pages_meanwhile`: 20,000 references are handed in for the principal `alice`. Then the host hands in over 300 of them, first alone, and then while a second route of the same principal asks matching pages of `kernel.read` over the domain, one behind the other (`surface: explicit_search`, `decisions_of: host-references`, `matching: 000123`, which one reference holds, so a page serves one row and walks the domain). That is the page of Section 7.22 ("A matching page of `kernel.read` with `decisions_of` set to the domain serves the matching rows live at its snapshot for the route's principal"), of the kind that the gateway's Find sends today for the domain `memory`, one behind the other (`crates/portable-gateway/src/route.rs`, `find.rs`). A page over any domain stands on a snapshot of the whole store, so a Find over memories holds the log in the same way.

`H497_ARM=landed H497_N=20000 H497_OVER=300 cargo test --release --locked -p daemon --all-features --test workspace_lifecycle h497_pages_meanwhile -- --ignored --nocapture --test-threads=1` (and `H497_ARM=debt H497_PERIOD_MS=100`, `H497_ARM=none`).

**What I saw** (milliseconds a call; two runs of landed and of the debt, one of none):

| rule | hand-in over an earlier one, alone: median | beside the pages: median, 95th, largest | the 300 calls beside the pages | a page meanwhile: median |
| --- | --- | --- | --- | --- |
| landed | 11.64, 11.77 | 31.07 and 31.40, 45.9 and 46.0, 65.6 and 65.6 | 11.02 s, 11.31 s (alone 3.46 s, 3.50 s) | 11.2, 10.7 |
| the debt, 100 ms | 4.60, 4.47 | 4.88 and 4.63, 6.5 and 6.5, 81 and 73 | 1.95 s, 1.88 s (alone 1.68 s, 1.65 s) | 15.2, 12.0 |
| none (the checkpoint refused) | 4.11 | 4.87, 5.5, 62.5 | 1.54 s (alone 1.52 s) | 15.5 |

At 2,000 references (one run, landed) a page takes 2.4 ms and a hand-in over an earlier one beside the pages 15.1 ms in place of 11.6 ms. At 131,072 references, the scan bound of a Find (one run of each rule, 200 hand-ins): under the landed rule a page 9.3 ms and a hand-in over an earlier one beside the pages 38.5 ms at the median (95th 45.6, largest 65.3; the 200 calls 7.12 s) in place of 11.5 ms (2.28 s); under the debt at 100 ms a page 12.4 ms and the hand-in 4.7 ms (95th 6.2, largest 72.3; 1.21 s) in place of 4.5 ms (1.11 s).

So under the landed rule each changed pointer waits for the page that is under way: its truncating checkpoint cannot end while a reader stands on an earlier snapshot, and it holds the store's writer while it waits. At 20,000 references that is 31 ms a change in place of 12 (the sum of 300 changes 11.0 to 11.3 s in place of 3.5 s). It grows with the domain up to a point: a page's walk takes 2.4 ms at 2,000 references and 11 to 15 ms at 20,000, and no longer at 131,072 (9.3 ms), where the change costs 38.5 ms; so on this host a page of this kind took no longer than 10 to 15 ms at either of the two larger sizes (its walk has a bound of its own, Section 7.13), and the wait of a change stayed with it. Under the debt the change does not wait: 4.6 to 4.9 ms beside the pages, as without them, and the purge is paid between two pages. The two rules are a factor of 6.5 apart in this load (31.2 ms to 4.8 ms).

**Where it stands in the code.** `run` in `crates/daemon/src/kernel_routes/commit.rs` (the checkpoint inside the request) and `checkpoint_truncate` in `crates/kernel/src/open.rs` (`PRAGMA wal_checkpoint(TRUNCATE)` on the writer, which waits for readers of the log up to the store's busy wait of five seconds). The pages' reads are the store's pooled readers.

**What it means for a host.** A host whose users search while it hands in changed records (the ordinary state of a host that keeps pointers level) pays for every change the page that happens to be under way, and so does every other writer of the store for as long as that change holds the writer. No reader from outside the product is needed for it.

**For and against O3.2.** Neither for the statement's letter: each of these checkpoints passes once the page has ended, so no text is left behind. It is a cost of the landed way of keeping the store to identifiers alone, and the comparison that stands behind the idea of `OUTSIDE-explore-a-purge-that-a-debt-drives.md` under the product's own load.

**Limits.** One query that one reference holds; a page that serves many rows was not run. The pages are sent to the daemon's route in the test's process, with no gateway in front, so a Find's own work between two pages is not in it and the pages here follow each other more closely than a Find's would. 2,000, 20,000 and 131,072 references; one run of each rule at the last, and none with the checkpoint refused. Two runs of each rule at 20,000, which agree within 2 percent on the medians of the hand-ins.

**Records.** `~/research/outside/q-pages-*.tsv`; on the branch under `outside/h497/` with the seat's last commit.

**Added by the seat at 05:04 UTC: what the debt pays for that, measured later on the same build.** The test now also tells how long each change's earlier text stood behind its answer under the debt, and how many of the payer's checkpoints a page held back (`~/research/outside/q-pages-debt100-20k-run4.tsv`, `q-pages-debt20-20k-run4.tsv`, and the two `-wait60-` runs; 20,000 references, 300 changes, one run each):

| period; wait for a reader | checkpoints during the 300 changes beside the pages | of them held back | the earlier text stood behind its answer: median, 95th, largest | the same with no pages |
| --- | --- | --- | --- | --- |
| 100 ms; 25 ms | 17 | 8 | 176 ms, 429 ms, 503 ms | 68 ms, 125 ms, 207 ms |
| 20 ms; 25 ms | 45 | 21 | 80 ms, 207 ms, 281 ms | 21 ms, 32 ms, 48 ms |
| 100 ms; 60 ms | 15 | 5 | 127 ms, 570 ms, 638 ms | 66 ms, 108 ms, 207 ms |
| 20 ms; 60 ms | 41 | 18 | 123 ms, 319 ms, 454 ms | 22 ms, 33 ms, 49 ms |

So beside pages that follow each other without a gap, a third to a half of the debt's checkpoints are held back and run again, whatever of the two waits they are given (of the checkpoints in the table the thread ran 9, 23, 6 and 24 and requests the others; the counts do not tell whose were held back, and why 60 ms of wait does not pass beside pages of 12 to 15 ms I did not find out), and an earlier text stands up to 0.3 to 0.6 s behind its answer where it stands two periods at the most with no reader. Every debt was paid once the pages had ended (the test waits for that). The landed rule has no such time: it pays by making each change wait for the page. A ticket of the debt would want a bound here that the prototype lacks, for one a request that waits as the landed one does once the oldest debt is older than a set time.
