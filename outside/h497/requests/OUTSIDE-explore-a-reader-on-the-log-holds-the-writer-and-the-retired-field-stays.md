OUTSIDE explore: with a reader on the log a changed pointer holds the store's writer five seconds, and a retired field stands behind `done` until other writing clears it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h497 (explore, fields; O3.2). Build: the default branch's tip `479679e536` with one test file added (first run), and the branch `eid-outside/eid-1/outside-h497-fields` with its prototype switched off (second run); release profile. Host x86_64, data root on xfs over NVMe.

**What I ran.** `h497_a_reader_holds_the_log` in `crates/daemon/tests/workspace_lifecycle/outside_h497.rs`, on the real handler and the real Kernel store. Three references are handed in for the principal `alice`, each with one marked field (`the lanternquay chart`, `the cobaltmooring chart`, `the ambertiller chart`), and a checkpoint moves them into the store's file. A second connection then opens the store for reading, begins a transaction and counts the decisions, as the landed test `a_reader_that_holds_the_checkpoint_back_leaves_the_text_in_the_stores_file` does. While it stands: the host hands in over `ledger-0`, another caller writes one memory 100 ms later, and the host retires `ledger-1`. The reader then goes, and nothing is written for 30 s; then a memory is written; then the host hands in over `ledger-2`. After each step the suite's own scan (`support::data_files::holding`) looks for the three words in every file under the data root.

`H497_ARM=landed H497_WAIT_S=30 cargo test --release --locked -p daemon --all-features --test workspace_lifecycle h497_a_reader_holds_the_log -- --ignored --nocapture --test-threads=1`

**What I saw** (two runs; the second run's figures in brackets where they differ):

| step | the call took | answer | where the three earlier words stand afterwards |
| --- | --- | --- | --- |
| ahead of the reader | | | each in `kernel.sqlite` |
| hand-in over `ledger-0`, reader held | 5,011.3 ms (5,011.2) | `{"order":2,"outcome":"done","revision":2}` | `lanternquay`: `kernel.sqlite`; `cobaltmooring` and `ambertiller`: `kernel.sqlite` and `kernel.sqlite-wal` |
| a memory of another caller, sent 100 ms behind that hand-in | 4,915.0 ms (4,914.9) | `available` | the same |
| retirement of `ledger-1`, reader held | 5,008.5 ms (5,007.6) | `{"order":1,"outcome":"done"}` | the same |
| 0 s, 1 s, 2 s, 5 s and 30 s behind the reader's end, nothing written | | | the same at each |
| a memory written then | 4.2 ms (4.1) | | the same |
| hand-in over `ledger-2`, no reader | 9.6 ms (9.5) | `{"order":2,"outcome":"done","revision":2}` | none of the three in any file |

Three things in it.

1. **Each overwriting operation takes five seconds while a reader holds the log, with the store's one writer held.** The memory of another caller, which has nothing to do with references, waited 4.9 s behind the hand-in. A host that hands in 100 changed records while one reader stands on an earlier snapshot holds every writer of the store for 500 s. The wire document says so of one operation ("then, holding the writer, up to five seconds for a reader or a lock, so the answer can come about ten seconds behind the deadline", Section 7.22); it does not say that the wait repeats at every operation of a burst, nor that it is every other writer's wait too.

2. **The retired reference's field stands behind the `done`.** `cobaltmooring` is the field of `ledger-1`, whose retirement was answered `done`: 30 s behind the reader's end it is still read from the store's file and from its log. The overwritten field of `ledger-0` (`lanternquay`) is still read from the store's file. Section 7.22 allows it ("where it is held back or does not run, the earlier text can remain in the store's file or in its log until a truncating checkpoint succeeds, and the answer does not say so").

3. **Nothing runs that checkpoint again; other writing clears the text by and by, and time does not.** The words did not go with time (30 s) nor with the one memory written then. In the first two runs they went with the next hand-in over another key. In a third run (`H497_MEMORIES=2000`, the same build) other callers' memories were written behind the reader's end until the words were gone: after 20 of them `lanternquay` was out of the store's file and `cobaltmooring` stood in the log alone, and after 30 neither stood anywhere. That is SQLite's own checkpoint at 1,000 pages of log, which moves the pages into the store's file, and the log's next round, which writes over the earlier frames; neither is the product's doing and neither has a bound in time. On the tip a truncating checkpoint of the Kernel store is run by an overwrite of a reference and by an erase alone (`git grep checkpoint_truncate origin/main -- crates`, less the tests and one example: `commit.rs:1552` and `erase.rs:293`), so a store that is written little keeps the retired field until one of the two comes. The function's own comment reads "One that was held back is not tried again here; the caller repeats" (`crates/kernel/src/open.rs`), and `run` in `crates/daemon/src/kernel_routes/commit.rs` does not repeat: `let _ = store.checkpoint_truncate(until);`.

**Against which sentences.** The portable contract, on what a provider of a `reference` source keeps: "Behind a `retire` a provider keeps the workspace, the principal, the key or a digest of it, and the order, and nothing else of the reference, for as long as the store stands." In this run the store's file and its log held a field of the retired reference 30 s behind the `retire`'s `done`, and the build knows no bound for it: it ends with the next overwrite or erase, or with enough other writing. The gateway of the tip lists `host_references` for no binding, so no build claims that sentence yet; #2443, which is in work and which I did not read beyond its commit subjects, will make the real build claim it. The wire document's Section 7.22 is not contradicted: it states the case. It leaves out that the text then stays until another overwrite, an erase or enough other writing comes, and not until the reader has gone.

**For and against O3.2.** Against, in this one case: behind a retirement that was answered `done`, the store holds more of the reference than identifiers and the order, namely its field, and it holds it with no bound in time. For, in every case without a reader on the log: behind each of the 3,000 overwriting calls of my part 1 the log was empty (`log_bytes` 0 in each row), and the landed tests scan for the words.

**What I would change.** The purge of an overwritten text is owed by the store and not by the one request that caused it: a request that cannot pay leaves a debt, and the store pays it as soon as the log is free. The prototype and its comparison stand in `OUTSIDE-explore-a-purge-that-a-debt-drives.md`: under it the same three calls take 6 ms, 21 ms and 3 ms in place of 5 s each, and the two words are out of both files within a second of the reader's end with nothing written.

**Limits.** The reader is a connection that the test opens; I did not measure which reader of the product, or which program beside it, stands on a snapshot for how long. The daemon's own readers are two pooled connections whose statements are bounded, so on a daemon with no outside reader the case needs a long statement of one of them. Two runs of the table, which agree to the millisecond on each wait, and a third with the further memories, whose three waits were 5,010.8 ms, 4,915.1 ms and 5,008.1 ms. One principal, three keys.

**Records.** `~/research/outside/p2-held-landed-run1.tsv`, `p3b-held-landed-run2.tsv` and `p2-held-landed-memories-run1.tsv`; on the branch under `outside/h497/` with the seat's last commit.

**Corrected by the seat at 03:16 UTC, ahead of any ruling.** As first filed (the lead's receipt of it reads 03:10 UTC), point 3 and the title said that the retired field stays until another overwrite comes and, in a store where none comes, for as long as the store runs. The third run shows that 20 to 30 commits of any other writer clear it as well, so the sentence now reads "until another overwrite, an erase or enough other writing comes", and the title with it. The three waits, the answers and the 30 s are as filed.

**Added by the seat at 04:24 UTC.** The limit above, that the reader is a connection of the test's own, is lifted in part by a later run: the product's own matching pages of `kernel.read` are such a reader for the length of one page, and beside them a changed pointer costs 31 ms in place of 12 at 20,000 references (`OUTSIDE-explore-the-products-own-pages-are-such-a-reader.md`). A reader of the product that stands for seconds I did not look for.
