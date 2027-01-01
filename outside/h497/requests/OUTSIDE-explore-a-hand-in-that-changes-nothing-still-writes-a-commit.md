OUTSIDE explore: a hand-in that changes nothing still writes a commit: 1.3 KB and one sync each

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h497 (explore, fields; O3.2). Beside the bet; the figures are from the runs of `OUTSIDE-explore-a-changed-pointer-costs-three-first-hand-ins.md` (the tip `479679e536`, x86_64, xfs over NVMe, one sync 1.9 ms).

**What I saw.** A `refer_reference` that is equal in every member to the reference that stands, sent under a new operation key, is answered `{"outcome":"done", ...}`, and Section 7.22 says of it that "no row changed". It is still a commit: 1,000 such calls took 1.57 ms each at the median (1.57, 1.59, 1.57 in three runs; the sum 1.82 s, 1.84 s, 1.82 s), which is one sync of this device, and each left 1,323 and 1,348 bytes in use in the store's file in two runs: one row of `commit_log` (340 bytes and 295 of its indexes by `dbstat`, second run) and one of `operation_receipts` (410 and 303). No statement of the store takes either row out again.

`H497_ARM=landed H497_N=1000 cargo test --release --locked -p daemon --all-features --test workspace_lifecycle h497_the_operations_in_turn -- --ignored --nocapture --test-threads=1` (the row `again`), and `h497_what_an_operation_leaves` (the row `again`), on the branch `eid-outside/eid-1/outside-h497-fields`.

The same holds by the code for the other answers under which no row of the domain changes (`stands`, `retired`, `missing`): `refer` and `retire` in `crates/daemon/src/kernel_routes/reference.rs` return their answer from inside the commit's closure, and the commit writes its row and its receipt whatever the answer. I timed the repeating `done` alone.

**Why it matters for a host.** The contract gives a host one way to make sure that a reference stands as its record is: hand it in again ("The one that stands, sent again equal in every member, answers `written`"). A host that does so for what it holds, behind a restart of its own, a lost answer or a nightly pass, pays one sync and 1.3 KB for good for each record that was already level: 100,000 records are 2.6 minutes and 135 MB of store that says nothing. The sentence "no row changed" reads as if the call were free.

**What another field does.** A database answers a conditional write that finds its condition false from a read, and writes nothing (an `UPDATE ... WHERE` that matches no row, HTTP's `If-Match` and its 412). Here the condition is the order: a `refer_reference` that is not above the row's order, and a repeating one, could be answered from a snapshot ahead of the commit, with no row, no receipt and no sync. Two things stand against doing it blindly, and I built none of it. The answer's shape names a `receipt` with a `commit_seq` (Section 7.22 and `commit_response`), so an answer without a commit is a change of the wire. And a receipt is what answers a request sent again under its operation key: for `stands`, `retired` and the repeating `done` a second judgment can only find the same or a later standing, since orders never fall, but a `retire_reference` answered `missing` could take effect on a repeat behind a later hand-in, so `missing` at least has to keep its receipt or the rule on repeats has to say so.

**For and against O3.2.** Neither; a cost of keeping a host level with the landed operations.

**Limits.** One device, 1,000 calls, three runs for the time and two for the bytes. No gateway in front, so what a `write` of `host_references` adds is not in it (#2443 is in work).
