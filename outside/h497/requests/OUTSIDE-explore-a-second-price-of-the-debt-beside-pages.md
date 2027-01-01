OUTSIDE explore: a second price of the debt, found in the seat's last run: beside the product's pages an earlier text stands up to 0.3 to 0.6 s

## What I need

Nothing. This is an outside seat's finding for the lead. It reached my requests at 05:04 UTC, the minute of the ruling, as additions to three of them, and the ruling on row 1044 names the first price alone ("inside a burst an earlier field stands up to 213 ms behind its answer"). I file it once more by itself so that the row can carry both.

## What I have

Seat h497 (explore, fields; O3.2). Build: the branch `eid-outside/eid-1/outside-h497-fields` at its head, whose product code is that of `95c4e12492`; x86_64, xfs over NVMe.

**What I ran.** `h497_pages_meanwhile` under the debt: 20,000 references; the host hands in over 300 of them while a second route of the principal asks matching pages of `kernel.read` over the domain, one behind the other. The test now prints the payer's counts at the host's last answer and, once every debt is paid, how long each change's earlier text stood behind its answer.

`H497_ARM=debt H497_PERIOD_MS=100 H497_READER_WAIT_MS=25 H497_N=20000 H497_OVER=300 cargo test --release --locked -p daemon --all-features --test workspace_lifecycle h497_pages_meanwhile -- --ignored --nocapture --test-threads=1`

**What I saw** (one run of each setting; the same phase without pages in brackets):

| period; wait for a reader | checkpoints during the 300 changes | of them held back | the earlier text stood behind its answer: median, 95th, largest |
| --- | --- | --- | --- |
| 100 ms; 25 ms | 17 | 8 | 176 ms, 429 ms, 503 ms (68, 125, 207) |
| 20 ms; 25 ms | 45 | 21 | 80 ms, 207 ms, 281 ms (21, 32, 48) |
| 100 ms; 60 ms | 15 | 5 | 127 ms, 570 ms, 638 ms (66, 108, 207) |
| 20 ms; 60 ms | 41 | 18 | 123 ms, 319 ms, 454 ms (22, 33, 49) |

Word for word, the first setting: `hand-ins over, beside pages 300 4909 11925 62136 1.992 owed 601 paid 598 runs 33 in a request 23 held back 8` and `unpaid behind the answers, beside pages 300 176123 429196 503299` (microseconds).

**What it says.** "Two periods at the most" holds with no reader. Beside pages that follow each other without a gap, a third to a half of the prototype's checkpoints are held back and run again, with 25 ms of wait for a reader as with 60 ms, and an earlier text then stands 0.3 to 0.6 s behind its answer at the most. Every debt was paid once the pages ended; the test waits for that. So the prototype bounds the wait of the store's writer and not the time that a text stands under a steady reader; the landed rule bounds the second, by making each change wait for the page (31 ms a change). Why 60 ms of wait does not pass beside pages of 12 to 15 ms I did not find out, and the counts do not tell whether the held-back checkpoints were a request's or the thread's.

**What I would change in the row.** Its price has two parts: up to two periods inside a burst with no reader (213 ms at the most at 100 ms), and up to 0.3 to 0.6 s beside the product's own pages. A build of the large debt needs a bound for the second, for one a request that waits as the landed one does once the oldest debt is older than a set time; h510's debt, which the daemon's maintenance pays about every 30 seconds, has its own bound and is not touched by this.

**Limits.** One run of each setting, 20,000 references, one query that one reference holds, no gateway in front.

**Records.** `~/research/outside/q-pages-debt100-20k-run4.tsv`, `q-pages-debt20-20k-run4.tsv`, `q-pages-debt100-wait60-20k-run1.tsv`, `q-pages-debt20-wait60-20k-run1.tsv`; on the branch under `outside/h497/records/`.
