OUTSIDE explore: result table, part 3 of 3 (the prototype's third form: a hand-in of equal fields owes no truncation of the log)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h716 (explore, fields), for the source's statement O4.2. Parts 1 and 2 are `OUTSIDE-explore-result-table.md` and `OUTSIDE-explore-result-table-2.md`; their setting holds here. Filed 14:53 UTC on 2 January 2027.

**What changed.** On the tip a `refer` that takes effect over an earlier hand-in overwrites the earlier row's text and then runs the truncating checkpoint of the store's log, so that no earlier text stays in the log (`crates/daemon/src/kernel_routes/commit.rs`, `run`: "Behind the overwrite of a host's reference it runs the truncating checkpoint once"). The pass of a host that kept nothing hands in every record at a higher order with the fields that stand, so each of its hand-ins pays that checkpoint for a text that the new row holds again. The third form of the prototype (`proto3`, commit `be757b6413`, eight lines in `crates/daemon/src/kernel_routes/reference.rs`, `refer`) owes no truncation where the fields that stood are the fields handed in: the log then holds no text of the key that the new row does not hold as well. A hand-in that changes a field, and every `retire`, owe it as before. The program: sha256 `db2a1f12…9d8f`, the release profile with debug assertions; a second build of the same commit gave the same sum.

**The series** (`~/research/outside/series-m4.sh`, 14:40 UTC, one program after the other; 2,000 live records and 200 deleted ones, keys `d-`):

    arm     first hand-ins  pass at the records' own orders  pass at the clock's orders (all written)  store's files in that pass  the floor                 dead behind the floor
    proto3  10.09 s         4.41 s                           11.12 s                                   +21.6 MB                    written, 1 send, 42.6 ms  0      (14:29 UTC, by cargo)
    proto3  9.93            4.52                             10.84                                     +21.5                       written, 1 send, 49.0 ms  0
    tip     10.02           4.49                             24.09                                     +9.4                        (a plain key)             200
    proto3  10.00           4.47                             10.96                                     +21.4                       written, 1 send, 45.8 ms  0
    proto2  10.00           4.64                             24.14                                     +9.3                        written, 1 send, 51.7 ms  0
    proto3  9.97            4.60                             10.89                                     +21.5                       written, 1 send, 45.6 ms  0

So the pass at the clock's orders takes 5.4 to 5.6 ms a record on `proto3` against 12.0 ms on the tip and on `proto2` in the same series; the first hand-ins and the pass at the records' own orders, which the change does not reach, stay inside their spread. During the pass the store's files grow by 21.4 to 21.6 MB against 9.3 to 9.4 MB: the log is not cut at each hand-in and is cut at the floor's commit or at the next hand-in that owes it.

**The answers.** On `proto3` the rows of P (A, B and C with the floor, the late sends, the restart, the second pass, the scan), S, N and F are equal to `proto2`'s, and the rows of A to the tip's, times and clock orders aside. The scan behind the pass and the floor: `deadword=0,closedword=0,salaryband=0,oldquay=0,oldbusy=0,levelword=2` for A, B and C.

**The rule's test and its mutant.** `the_words_of_a_reference_handed_in_again_with_equal_fields_leave_with_its_change_or_its_retire` runs with the suite on real processes: three references handed in twice with equal fields (their words are found); one retired, one handed in with another field; then the suite's scan finds the ended word and the changed word in 0 places, and the kept word and the later word still. A build in which no `refer` owes a truncation fails it (`left: (0, 1)`: the changed field's earlier word stands in one place; `~/research/outside/records/mutant-never-owes.log`). I restored the tree and built again; the program's sum was `db2a1f12…` again.

**The checks on `proto3`** (`~/research/outside/records/gates-proto3.log`, each with exit 0): format; clippy over the workspace; the whole target `portable_build` (88 passed, and 89 with the new test, 18 ignored); `--test portable_gateway host_references` (23 passed); `--test workspace_lifecycle` (274 passed); `--lib kernel_routes` (204 passed). Not run again on this form: the kernel's own tests (its crate is as at `33c8f65d38`) and `cargo doc`.

**Limits.** The text that stays in the log behind such a hand-in is the text of the reference that stands, so no reader of the data root finds a word there that the store does not hold anyway; I did not look at a host that hands in equal fields under another revision beyond the run's own `k-rev`, at the log's size behind a pass of 20,000 on this form, or at what a maintenance pass does with a log that no hand-in cut.
**Added 15:02 UTC, the third form at 20,000 records** (2,000 deleted, sampled at every tenth; one run, `m4-20000-d-proto3-run1.tsv`): first hand-ins 111.3 s; the pass at the records' own orders 49.4 s, 2.5 ms a record, the store's files +23.5 MB; the pass at the clock's orders 119.8 s, 6.0 ms a record, against 242.5 s on the tip and 243.1 s on the first form at this size, the store's files +156.1 MB against +119.1 MB; the floor `written` in one send, 403.9 ms; 0 of 200 sampled dead behind it. So the halving holds at ten times the size, and the log does not grow with the pass without bound: the files grew by 37 MB more than on the tip, not by ten times the 12 MB of the smaller size. This takes "the log's size behind a pass of 20,000" out of the limits above.
