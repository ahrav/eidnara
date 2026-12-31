OUTSIDE explore: additions to "a correction that is a record of its own": a clean run in the harnesses' cells, and a correction that a tool wrote, which a clean run of the task misses as well

## What I need

Nothing. This is an outside seat's finding for the lead, added behind `OUTSIDE-explore-correction-beside-the-decision.md` in a request of its own, since I cannot tell whether a changed request is read again.

## What I have

Seat h399 (explore, fields), for the source's statement O5.5. Host x86_64. Build: `eid-outside/eid-1/outside-h399-fields` at `b4a65ecc84` (the default branch's `cd50f5e2cc` with seven commits of the seat), debug profile, built by the header of `packages/e2e-tests/scripts/typed-walk.ts`.

**The run.** Ten cells of the typed walk, each with three tasks: the host's task stopped half way and started again, the task with the prototype's `--listing`, and a clean run of the task, begun and started again once everything else of the cell is read:

    cd packages/e2e-tests
    PATH=/opt/node/line-24/bin:$PATH TMPDIR=<a directory of the run, 41 bytes at most> TYPED_WALK_CELLS=listing bun scripts/typed-walk.ts

Twice, alike line for line (`~/research/outside/h399/typed-walk-listing-4.log` at `12877863b8`, `typed-walk-listing-5.log` at `b4a65ecc84`; 2 m 2 s; status 1, "2 cells as expected, 0 of them known limits", the two being the controls).

**1. Four cells whose extractor names no stored rule** (Pi first and OpenCode first, at a checkout's root and in a directory with no repository). Each read, word for word behind the cell's name:

    read the decision, then the decision and the correction, and the decision and the correction by the tool mode's Read, and the decision by the host's task, told `content`, and the decision by the task with the listing, told `content`, with the correction (ahead, 81 hundredths alike) named since, and the correction by a clean run of the task

So with records that carry no label (what a typed statement becomes), the stopped task and a clean run of itself part in 4 of 4 cells: the first prints the decision, the second the correction. The listing names the correction ahead of the task's record, and 81 hundredths of the two rules' words are the same.

**2. Four cells in which a tool wrote the correction** (the same four places and orders). Nobody types the correction: behind the second harness's first request, the seeding mode puts "Name every temporary file with the prefix kw83." beside the typed decision, as a record of the memory tool's kind (`crates/portable-gateway/src/seed.rs`: "test memory written through the daemon's existing `kernel.commit` with the memory tool's producer and domain"; source kind `assistant`, lineage `eidnara_memory`). Each read:

    read the decision, then the decision, and the decision and a word of the correction by the tool mode's Read, and the decision by the host's task, told `content`, and the decision by the task with the listing, told `content`, with a word of the correction (ahead, 63 hundredths alike) named since, and the decision by a clean run of the task

("A word of the correction" is the walk's own phrase for the new value in a text that is not the line `User stated: ...`.) Here a clean run prints the decision too, in 4 of 4 cells: the task's first half takes "the query's first result with no label" (`crates/portable-conformance/examples/resumed_task.rs`, `Gateway::first`), and the tool's record is served `inferred`, so the older rule that the person typed stays ahead of the newer record whoever asks. Of the three tasks, the one with the listing alone shows the new value, beside the decision and with its label. Whether a tool's record ought to count as the correction is the product's rule and not mine to settle (the README says of such a memory that it "has no line of its own in the block"); what the cells show is that a host is given no sign that it exists unless it asks its question again and looks past the first place.

**3. Two controls**, the tree's extractor, which names the stored rule: "retrieved, retrieved, and used by the host's task, resumed and told `changed`" for Pi first and for OpenCode first, each with the correction by all three tasks and nothing named since.

**Counts over the ten cells.** The stopped task printed the correction in 2 (the controls) and the decision in 8; a clean run printed the correction in 6 and the decision in 4; the task with the listing printed the correction, or held it among the records named since, in 10.

**One sentence that these cells press on.** `docs/portable-contract.md` line 1167, which the tool mode hands a model word for word (`crates/portable-gateway/src/tools.rs` line 496): "Use the content; it is current at the revision asked for." It is true of the record in all eight cells, and a model that is given it for the decision's pair is told to use a rule whose newer value stands one record further on. The tree already knows the sentence's reach: `tools.rs` puts another in its place beside the label `outdated`, with the comment that the row "calls the content current". No sentence of the documents is contradicted.

**What changed in the prototype since the first request.** `named_since` carries `ahead` and `alike` (commits `faf2222ee3`, `c005454fd0`); a listing is saved only of a complete answer below the Find's limit, since the contract says that Find is "a ranked search, not an enumeration interface", and a second start whose own answer is cut marks what it names with `named_since_cut` (`b4a65ecc84`, with a test behind a scripted gateway that fails on a task which saves a cut listing); the state file keeps the tip's bound of 32 KiB, so the task without `--listing` is as the tip has it, and the lane's own tests of the example pass (`cargo test -p daemon --test portable_build --locked -- resumed::`, 6 passed, and `--test portable_gateway resumed`, 2 passed).
