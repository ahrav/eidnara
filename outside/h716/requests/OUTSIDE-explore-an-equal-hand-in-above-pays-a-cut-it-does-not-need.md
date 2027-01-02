OUTSIDE explore: a hand-in above the order that stands, with the same fields, pays a cut of the log for text that stands again: 12.0 ms a record, 5.5 ms with eight lines

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

A small idea of the lens with its prototype and its measured comparison, set apart from the floor because it needs no change of the contract and reaches the tip's own documented recovery. Seat h716 (explore, fields), for the source's statement O4.2. Filed 15:04 UTC on 2 January 2027. The table is `OUTSIDE-explore-result-table-3.md`.

**What I saw on the tip** (`41390cbc65`, real processes, a made-up host, no model; host x86_64, 96 cores, xfs over NVMe; the release profile with debug assertions). A `refer` that takes the place of an earlier hand-in costs 11.9 to 12.6 ms, where a first hand-in costs 4.4 to 5.1 ms and a hand-in equal in every member 2.3 ms: 2,000 records again at higher orders with unchanged fields take 24.0 to 24.3 s in nine runs, and 20,000 take 242.5 s. That is the pass of every host that hands its records in again above the orders that the store knows: the README's "the host hands each record in again" behind a store put back from a copy, whose references stand as the copy held them, and the pass of a host whose count comes from its clock.

**Where the time goes.** `crates/daemon/src/kernel_routes/commit.rs`, `run`: "Behind the overwrite of a host's reference it runs the truncating checkpoint once, whatever the commit answers", so that the earlier hand-in's text does not stay in the store's log. In these passes the earlier text is the text that the new row holds again: the cut clears nothing that a reader of the data root could not find one row further on.

**The idea and the change.** PostgreSQL leaves its indexes alone at an update that changes no indexed column, and a journaling file system does not write again the blocks that did not change. Here, eight lines in `crates/daemon/src/kernel_routes/reference.rs`, `refer` (branch `eid-outside/eid-1/outside-h716-fields`, commit `be757b6413`): where the fields that stood are the fields handed in, the hand-in owes no truncation of the log. A hand-in that changes a field owes it as before, and so does every `retire`. No answer changes, and no line of the contract or of the gateway.

**The comparison** (`~/research/outside/series-m4.sh`, one program after the other, each the pass of 2,000 records at higher orders with unchanged fields, every answer `written`):

    tip       24.09 s        12.0 ms a record     store's files in the pass +9.4 MB
    change    10.84, 10.96, 10.89, 11.12 s    5.4 to 5.6 ms     +21.4 to +21.6 MB
    (the same host program without the eight lines, in the same series: 24.14 s)

and at 20,000 records, one run each: tip 242.5 s, change 119.8 s (6.0 ms a record); the store's files grow by 156.1 MB against 119.1 MB during the pass. The spread of the same build against itself at 2,000 is 1.2 percent on the tip (24.02 to 24.30 s over six earlier runs). The first hand-ins (9.9 to 10.2 s for 2,200) and a pass of equal sends (4.4 to 4.7 s) are inside their spread on both programs, as they should be: the change does not reach them.

**What holds it.** A test on real processes that runs with the suite, `the_words_of_a_reference_handed_in_again_with_equal_fields_leave_with_its_change_or_its_retire`: three references handed in twice with equal fields; one then retired, one handed in with another field; the suite's own scan of the data root (`data_files::scan`) finds the ended word and the changed word in 0 places and the kept word still. A build in which no `refer` owes the cut fails it with `left: (0, 1)`, the changed field's earlier word in one place. The landed suites that touch references pass on the change: the whole target `portable_build` (89 passed with the new test), `--test portable_gateway host_references` (23 passed), `--test workspace_lifecycle` (274 passed), `--lib kernel_routes` (204 passed), and clippy over the workspace.

**What a pass leaves unestablished.** The log is larger while such a pass runs (12 MB more at 2,000, 37 MB more at 20,000) and is cut by the next hand-in that changes a field, by a `retire`, or by the store's own maintenance; I did not measure when the maintenance cuts it where neither comes. I looked at fields alone: a hand-in with the same fields and another revision owes no cut either, and the revision is a number of the host's and no text. One host, one device, one principal; not a production build.

**What I would change.** The eight lines, with the test. It is independent of whether a floor, a listing or the README's way ends the dead references, and it halves what the README's own recovery costs a host today.
