OUTSIDE explore: result table, part 2 (for and against the statement, the sentences, the bet's expectations, the limits)

## What I need

Nothing. This is the second part of an outside seat's result table for the lead. Part 1 (`OUTSIDE-explore-result-table.md`) holds the runs; the letters continue from there.

## What I have

Seat h497 (explore, fields; O3.2). "Landed" is the rule of the tip `479679e536`; "the debt" is the prototype of the branch `eid-outside/eid-1/outside-h497-fields`, off unless a test turns it on.

**K. For and against O3.2** ("a reference-only source leaves identifiers and permitted metadata alone in the store, and the host rechecks access and fetches the current revision when needed"). Each line is one case of a run.

| case | rule | for or against | the run |
| --- | --- | --- | --- |
| behind a hand-in over an earlier one or a retirement, no reader on the log: the earlier field and key in no file at the answer | landed | for | each of the 3,000 overwriting calls of a landed run of table A began its checkpoint and the log was empty at the end of each phase (`log_bytes` 0); table G's last row; the 29 landed tests of `references::` pass |
| behind a retirement answered `done`, a reader on the log: the retired field is read from the store's file and its log 30 s later, with no bound in time | landed | against: the statement is not met in this case | table G, four runs |
| behind a hand-in over an earlier one answered `done`, a reader on the log: the earlier field is read from the store's file 30 s later | landed | against: not met | table G |
| the same two cases | the debt | for: both fields in no file within a second of the reader's end, nothing written | table G, two runs |
| inside a burst, no reader: an earlier field stands up to two periods behind its answer | the debt | against the prototype, by its design | table B and the other phases of those runs: 48 ms at the most at 20 ms, 213 ms at 100 ms |
| beside the product's own pages, one behind the other: a third to a half of the debt's checkpoints are held back and run again, and an earlier field stands up to 0.3 to 0.6 s behind its answer | the debt | against the prototype: it bounds the writer's wait and not this time | table G2, its last paragraph |
| behind a retirement: the store's file gives each revision that was handed in, the millisecond of each hand-in, the count of them and the caller's operation keys | landed and the debt | against on a strict reading of "alone"; a question of reading | `left-landed-run1.tsv`, and the finding named below |
| what stays of a change: ids made of digests, orders, events, a receipt; no field and no key | both | for | table D; the scan of table G |
| beside the product's own matching pages each change waits for the page under way, with the writer held: 31 ms in place of 12 at 20,000 references; under the debt 4.8 ms | landed against the debt | neither: the checkpoint passes behind the page and no text stays; a cost | table G2 |

The second half of the statement (the host rechecks access and fetches the current revision) is a host's act. My runs hold no host and say nothing for or against it.

**L. Sentences of the documents** that a run contradicts (C), finds incomplete (I) or finds misleading (M):

| no. | sentence | where | what the run shows |
| --- | --- | --- | --- |
| 1 | "Behind a `retire` a provider keeps the workspace, the principal, the key or a digest of it, and the order, and nothing else of the reference, for as long as the store stands." | portable contract, the paragraph on retention classes | C on the real rows, twice: with a reader on the log the field itself stays behind the `done` (table G); and in every case each revision that was handed in stays in the receipts, with the time of each hand-in. No build claims the sentence yet (the gateway lists the source for no binding; #2443 is in work). |
| 2 | "where it is held back or does not run, the earlier text can remain in the store's file or in its log until a truncating checkpoint succeeds, and the answer does not say so" | wire document, 7.22 | I: nothing runs that checkpoint again. It comes with the next overwrite of any reference or an erase; failing those, 20 to 30 commits of other writers cleared the text in one run, by SQLite's own checkpoint and the log's next round. Time alone (30 s) and one further commit did not. |
| 3 | "The checkpoint waits for the store's writer until the later of the request's deadline and five seconds behind the commit, and then, holding the writer, up to five seconds for a reader or a lock, so the answer can come about ten seconds behind the deadline." | wire document, 7.22 | I: the five seconds are paid again by each overwriting operation while the reader stands (5,011 ms and 5,008 ms for two in a row), and by every other writer of the store meanwhile (a memory of another caller: 4,915 ms). |
| 4 | "Under `stands`, `retired` and `missing`, and under a `done` that repeats what stands, no row changed" | wire document, 7.22 | M for the repeating `done`, which I ran: no row of the domain changes, and the store gains a row of `commit_log` and one of `operation_receipts`, 1,323 to 1,348 bytes and one sync (1.57 ms). |
| 5 | "keep ... at most one live row a key" | wire document, 7.22 | I: true, and each hand-in that takes effect adds a stored revision that stays: 12.0 KB a change (7.7 KB with the outbox pruned), 5.0 KB a retirement, 8.2 KB a first hand-in. |
| 6 | "the receipts keep the revisions that were answered" | wire document, 7.22 | holds (`left-landed-run1.tsv`), and is what contradicts sentence 1. |

**M. The bet's expectations against what was found.**

| expected | found |
| --- | --- |
| (1) an overwriting operation costs at least twice a first hand-in, the checkpoint more than half of it | found: 3.3 times by the medians (11.6 ms to 3.5 ms); the checkpoint is 58 percent of a hand-in over an earlier one and 69 percent of a retirement |
| (1) a cost that grows with what else stands in the log | found small: 1.7 ms at most, since SQLite holds the log near 4 MB |
| (1) the search costs about 2 log2(n) look-ups and stays small beside a sync | found: 0.4 ms more at 10,000 stored revisions than at 100 |
| (1) each change leaves more than 1 KiB for good | found larger: 12.0 KB, or 7.7 KB with the outbox pruned |
| (2) with a reader each overwriting operation waits about five seconds with the writer held and answers `done`; the earlier fields stand until another overwrite's checkpoint passes, without one for as long as the store runs | found for the wait, the answer and the writer (5,011 ms; another caller's memory 4,915 ms); not found as stated for the end: other writing clears the text too, after 20 to 30 commits in one run. I corrected the finding that said otherwise before any ruling. |
| (3) the debt brings an overwriting operation to within the spread of a first hand-in | not found as stated: the median of a hand-in over an earlier one is 4.6 ms against 3.5 ms for a first one, because the commit of an overwrite is itself larger (4.0 ms with no purge at all). Against its own floor the debt is 14 percent above at 100 ms. |
| (3) a burst of N pays a few checkpoints in place of N | found: 48 in place of 1,000 at 100 ms, 167 at 20 ms |
| (3) the held text goes within its period of the reader's end with no further write | found within a second (the payer's pause has grown to a second at most by then), not within one period |
| the sealed text, measured at least as a primitive | done as a primitive only: see N |

**N. The two other ideas of the bet's fields, weighed and not built.** *A text sealed under a key of its own outside the log* (flash file systems, event-sourced stores): an erase is then one in-place write of the key's slot. On this device 2,000 such writes with `oflag=dsync conv=notrunc` took 1.76 s three times at 4 KiB and 1.75 and 1.76 s at 32 bytes, so 0.88 ms each, against 6.5 to 6.7 ms for the landed checkpoint of a hand-in over an earlier one and 0.7 ms a call for the debt at 100 ms. But the key must be on the disk before its row, so each first hand-in would pay the 0.88 ms too (3.5 ms becomes 4.4 ms), and a key file has to follow the store through every copy, restore, export and delete. Its one gain over the debt is that a reader on the log cannot delay it. On these figures I would not build it. *A vacuum of a key's dead revisions* (every database that keeps versions has one): of the 7.7 KB that a change leaves, the rows of `decisions`, `object_registry` and `admission_decisions` with their indexes are 2.4 KB; the other 5.3 KB are `change_event`, `operation_receipts` and `commit_log`, which refuse a delete by their triggers. So a vacuum could take a third at most, and the larger part is a question of what one commit writes.

**O. Not established.** How any of this reads through the gateway, which serves the source to no binding on the tip. Which reader stands on a snapshot for seconds: the five-second rows of table G have a connection of the test's own; the product's own matching pages hold a change for the length of one page (table G2: 31 ms in place of 12 at 20,000 references), and a statement of the product that runs for seconds I did not look for. What a process killed with a debt unpaid leaves. What `erase_project` leaves of a key's receipts. A device whose sync is far from 1.9 ms. More than one principal, or two hosts at once beyond the one second writer of table H. The sums of table H differ by 15 percent between runs of one build; every other table's runs agree within 3 percent.

**P. The gates** stand in `OUTSIDE-explore-result.md`, with the commit they ran on, since they run last.

**Q. The findings, each a request of its own.** `OUTSIDE-explore-a-changed-pointer-costs-three-first-hand-ins.md`; `OUTSIDE-explore-a-reader-on-the-log-holds-the-writer-and-the-retired-field-stays.md` (corrected once by me); `OUTSIDE-explore-a-purge-that-a-debt-drives.md` (the idea with its comparison); `OUTSIDE-explore-a-hand-in-that-changes-nothing-still-writes-a-commit.md`; `OUTSIDE-explore-behind-a-retirement-the-store-reads-out-each-revision-and-its-time.md`; `OUTSIDE-explore-the-products-own-pages-are-such-a-reader.md` (filed behind this part; table G2).

**R. The landed tests under the prototype's rule** (added at 04:09 UTC; a temporary edit of `crates/daemon/tests/support/kernel_daemon.rs`, not committed, turns the rule on for every daemon of the suite at a period of 20 ms; `~/research/outside/under-the-rule-run1.txt`): of the 29 tests of `references::`, 26 pass as they are and 3 fail, each where it reads the files or counts the checkpoints right behind the second overwrite of a burst: `a_checkpoint_that_fails_leaves_the_text_in_the_log_and_the_answer_as_it_is` (0 checkpoints counted where it expects 1), `a_reference_that_another_build_marked_gives_way_to_a_higher_order` (`cobaltmooring` still in `kernel.sqlite`) and `a_text_that_another_build_left_in_a_retired_row_goes` (`mapleoar` still in `kernel.sqlite`, 1 checkpoint where it expects 2). With the rule off all 29 pass, and the whole target with them: 249 passed, 0 failed, 8 ignored, the eight being the seat's measurements (`gates-a3b5d832aa.log`).
