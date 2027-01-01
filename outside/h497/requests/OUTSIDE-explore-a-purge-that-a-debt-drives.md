OUTSIDE explore: a purge that a debt drives: a burst pays one checkpoint a period in place of one a request, and a reader on the log costs the writer 25 ms in place of five seconds

## What I need

Nothing. This is an outside seat's finding for the lead. It is the idea of my lens, with its measured comparison.

## What I have

Seat h497 (explore, fields; O3.2). Host x86_64, 96 cores, data roots on xfs over NVMe (one sync 1.9 ms). The landed rule is that of the tip `479679e536`; the prototype stands on the branch `eid-outside/eid-1/outside-h497-fields` at `95c4e12492`, off unless a test turns it on, and every figure below is from that one build, the rule off for the rows named `landed`.

**The idea, and where it comes from.** On the tip the request that overwrites a reference pays for the purge of the earlier text itself: one truncating checkpoint inside it, attempted once (`run` in `commit.rs`). Three other fields had the same shape and left it. A kernel's block layer first sent a discard at every delete, and now queues them and sends them in batches (`fstrim`, the async discard of the file systems), because the purge is owed by the device and not by the one call. A database syncs its log once for a group of commits, and the commit that happens to lead pays for the group. A controller that must bring a state about acts on the state that stands (a debt), not on the event that caused it, so a failed attempt is simply still owed. Put together: the store owes the purge; a single change pays it at once; a burst pays one a period; a purge that a reader holds back stays owed until it has passed.

**The prototype.** `crates/kernel/src/purge_debt.rs` (new, 204 lines), `open.rs` (+33 −2), `commit.rs` (+6 −1), `lib.rs` (+2). `KernelStore::defer_purges(period, reader_wait)` turns the rule on; nothing in the product calls it. Under it a commit that overwrote calls `owe_purge`:

- its debt stands alone, a period or more behind the last checkpoint: the request runs the checkpoint itself ahead of its answer, as on the tip;
- the oldest unpaid debt is a period old: the request runs one checkpoint for all that is owed, as a group commit's leader;
- else it answers, and the debt stands. A thread pays what no request came to pay, two periods behind the debt.

The checkpoint waits for a reader 25 ms at most with the writer held (`checkpoint_truncate_waiting`), in place of the store's five seconds. One that is held back is run again by the thread, a period later, and behind eight such runs at twice the pause each time, a second at most, until it passes; no request pays meanwhile. Turning the rule on owes one purge.

**Measured, a host that sends one request behind the other** (`h497_the_operations_in_turn`, 1,000 keys, two runs of each row; milliseconds a call, and the sum of the 1,000 calls):

| rule | hand-in over an earlier one: median | its sum | retirement: median | its sum | checkpoints in 1,000 (over; retire) | how long the earlier text stood behind its answer: median, 95th, largest |
| --- | --- | --- | --- | --- | --- | --- |
| landed | 11.38, 11.62 | 11.27 s, 11.46 s | 8.93, 8.99 | 8.76 s, 8.83 s | 1,000; 1,000 | none: the checkpoint is inside the request |
| debt, period 20 ms | 4.63, 4.58 | 6.11 s, 6.08 s | 3.11, 3.12 | 4.04 s, 4.05 s | 167, 168; 125, 125 | 20 ms, 31 ms, 35 to 48 ms |
| debt, period 100 ms | 4.61, 4.58 | 5.44 s, 5.45 s | 3.16, 3.17 | 3.56 s, 3.57 s | 48, 48; 31, 31 | 65 ms, 109 ms, 206 to 213 ms |
| debt, period 500 ms (one run) | 4.11 | 4.92 s | 2.54 | 2.93 s | 11; 6 | 267 ms, 514 ms, 1,010 ms |
| the checkpoint refused (no purge at all) | 4.02, 4.02 | 4.76 s, 4.76 s | 2.38, 2.30 | 2.74 s, 2.69 s | none ran | never purged |

A first hand-in is 3.47 to 3.51 ms and a hand-in sent again as it stands 1.54 to 1.60 ms under every rule. At a period of 100 ms a thousand changed records cost 5.4 s in place of 11.3 to 11.5 s (less than half, and 14 percent above no purge at all), and a thousand retirements 3.6 s in place of 8.8 s. The 95th percentile of a hand-in under the debt is 12.9 to 13.6 ms, which is the request that pays; it pays what every landed request pays. At a period of 5 ms, which is no longer than one such request takes, each request stands alone and the rule is the landed one: 1,000 checkpoints, 11.4 s (one run).

`H497_ARM=debt H497_PERIOD_MS=100 H497_N=1000 cargo test --release --locked -p daemon --all-features --test workspace_lifecycle h497_the_operations_in_turn -- --ignored --nocapture --test-threads=1` (and `H497_ARM=landed`, `H497_ARM=none`).

**Measured, single changes** (`h497_changes_far_apart`: 200 hand-ins over earlier ones, each 60 ms behind the answer to the last; two runs): landed 11.57 and 11.75 ms at the median with 200 checkpoints; debt at 20 ms 11.81 and 11.73 ms with 200 checkpoints, each of them inside its request, and no text left standing behind an answer. A change that is no part of a burst is served as on the tip.

**Measured, a reader on the log** (`h497_a_reader_holds_the_log`; the landed column is `OUTSIDE-explore-a-reader-on-the-log-holds-the-writer-and-the-retired-field-stays.md`; the debt at 20 ms with `H497_HOLD_S=5`, two runs):

| step | landed | debt |
| --- | --- | --- |
| hand-in over `ledger-0`, reader held | 5,011 ms | 6.1 ms, 6.0 ms |
| another caller's memory, sent 100 ms behind it | 4,915 ms | 20.6 ms, 20.6 ms |
| retirement of `ledger-1`, reader held | 5,008 ms | 3.3 ms, 3.0 ms |
| while the reader stood five seconds | | 18 checkpoints run, 17 of them held back, each with the writer held 25 ms at most |
| the overwritten and the retired field, behind the reader's end with nothing written | in the store's file (and the log) at 0, 1, 2, 5 and 30 s | there at 0 s; in no file at 1 s, 2 s and 5 s |

**Measured, a second writer meanwhile** (`h497_a_second_writer_meanwhile`: another caller writes memories, one behind the other, while the host hands in over 1,000 references). The host's 1,000 calls took 16.1 to 18.0 s under the landed rule (five runs), 8.6 and 9.8 s under the debt (two runs of this build; 9.2 to 11.5 s in eight runs of the earlier forms) and 8.1 to 10.7 s with the checkpoint refused (five runs). The other caller's memory took 3.9 to 4.0 ms at the median under the landed rule and under the debt and 3.4 to 3.5 ms with the checkpoint refused, with single waits of 0.2 to 0.8 s under every rule. This load's sums differ by 15 percent from run to run on one build, so it shows the factor of two and no more.

**What it costs.** Inside a burst the earlier text stands behind the answer for up to two periods (the last column above), where the tip has it out at the answer. The period is the owner's choice between that time and the checkpoints: 20 ms, 100 ms and 500 ms are measured above. Nothing else is given up that I found: a single change, a first hand-in and a repeat are as on the tip.

**What it must not do, and what I checked.** (1) Change the landed path while off: the 29 tests of `references::` and the whole target pass at `a3b5d832aa`, whose product code is this head's (`~/research/outside/gates-a3b5d832aa.log`: 249 passed, 0 failed, 8 ignored, the eight being the seat's measurements), and the landed rows of this build agree with those of the tip's build within 3 percent. (2) Leave a text for good: `a_deferred_purge_takes_the_earlier_field_with_no_further_write` and `a_deferred_purge_is_run_again_behind_a_reader`, which run with the suite, hold that the earlier field is in no file once the debt is paid with nothing further written, and that behind a reader the retirement answers in under two seconds, the field stands while the reader does, and goes once it has gone. (3) Not checked: a process that is killed with a debt unpaid. The debt is in memory; turning the rule on owes one purge, which would pay what a kill left, but nothing turns it on at a start and no test kills a process. The tip has the same gap between its commit and its checkpoint, a few milliseconds wide. (4) The landed tests with the rule on, run later by a temporary edit of the suite's support file that is not committed (`~/research/outside/under-the-rule-run1.txt`; period 20 ms): 26 of the 29 tests of `references::` pass as they are. Three fail, each where it reads the files or counts the checkpoints right behind the second overwrite of a burst: `a_checkpoint_that_fails_leaves_the_text_in_the_log_and_the_answer_as_it_is`, `a_reference_that_another_build_marked_gives_way_to_a_higher_order` and `a_text_that_another_build_left_in_a_retired_row_goes`. A ticket would have those three wait for the debt, as my two tests do.

**What did not hold on the way** (the first form is the branch's first commit `e925c36c3f`, records `p3-` and `p3b-`; the second was never committed and differs from `deb821b1b0` by the thread's pause alone, records `p3c-`). A thread as the only payer: the text stood 85 to 185 ms at the median whatever the period, because the thread has to take the store's writer by asking once a millisecond (`acquire_within`, `WRITER_ACQUIRE_POLL`) against a host whose next commit is there within a fraction of one. And a request that pays at the period with a thread that pays at the same moment: the thread won the race and waited as before (0 to 2 of the 30 to 160 checkpoints of a phase ran in a request). Letting the thread wait a period longer made the request the payer (166 of 167).

**For a ticket.** One sentence of Section 7.22 changes, and no answer, no member and no row. Today: "Behind a commit that overwrote, the daemon attempts one truncating checkpoint of the Kernel store's write-ahead log; where it is held back or does not run, the earlier text can remain in the store's file or in its log until a truncating checkpoint succeeds, and the answer does not say so. ... The checkpoint waits for the store's writer until the later of the request's deadline and five seconds behind the commit, and then, holding the writer, up to five seconds for a reader or a lock". A candidate, with the numbers to be the owner's: "Behind a commit that overwrote, the store owes one truncating checkpoint of the Kernel store's write-ahead log. A commit with no other such commit in the 100 ms ahead of it runs the checkpoint ahead of its answer; of several, one in each 100 ms runs it for all, so the earlier text can remain in the store's file or in its log for up to 200 ms behind an answer. A checkpoint waits for a reader or a lock for 25 ms with the writer held; one that is held back is run again until it has passed, a second behind the reader's end at the latest, and no answer waits for that." The portable contract's sentence on what stays behind a `retire` would then hold with that bound, also behind a reader, which it does not on the tip.

**For and against O3.2.** For: under the prototype the store comes to hold identifiers, orders and the standing fields alone by itself, also behind a reader on the log, within a second of the reader's end and with no further write (table three); on the tip that case ends only with another overwrite, an erase or enough other writing. Against the prototype: inside a burst an earlier field stands up to two periods behind the answer.

**Limits.** One host and one device; 1,000 keys of 69 bytes, one principal; two runs of each row, which agree within 3 percent but for the load with two writers. The reader is a connection of the test's own. The gateway does not stand in front (#2443 is in work), so the time of a `write` on top is not in it. How the period should be chosen for a slower device I did not measure: the checkpoint's own time scales with the sync, and so does the gain.

**Records.** `~/research/outside/f-*.tsv` (this build), `r-*.tsv`, `p3*.tsv` (the earlier forms), `gates.log`; on the branch under `outside/h497/` with the seat's last commit.

**Added by the seat at 04:30 UTC, two later runs of the same comparison** (the product code is unchanged since `95c4e12492`). At 10,000 keys (one run of each rule): hand-ins over earlier ones 112.6 s under the landed rule, 55.5 s under the debt at 100 ms (478 checkpoints in place of 10,000) and 49.0 s with the checkpoint refused; retirements 87.4 s, 35.5 s and 27.2 s. Beside the product's own matching pages of `kernel.read` at 20,000 references (two runs): a hand-in over an earlier one takes 31.1 and 31.4 ms at the median under the landed rule and 4.9 and 4.6 ms under the debt; at 131,072 references (one run) 38.5 ms and 4.7 ms (`OUTSIDE-explore-the-products-own-pages-are-such-a-reader.md`; tables A2 and G2 of the result table).
