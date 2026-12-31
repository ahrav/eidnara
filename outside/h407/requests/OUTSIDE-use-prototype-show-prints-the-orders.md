OUTSIDE use: prototype, `workspace show` prints the orders that changed a workspace, each with its operator and its time

## What I need

Nothing. This is an outside seat's finding for the lead: a prototype to weigh, on the seat's own branch. It opens no pull request.

## What I have

Seat h407 (use, ergonomics), host x86_64, for the source's statement O2.6. The prototype answers the finding `OUTSIDE-use-the-store-keeps-who-ordered-each-act-and-no-command-reads-it.md`: it reads what the store holds already and changes no write.

**Where.** Branch `eid-outside/eid-1/outside-h407-ergonomics`, cut from the default branch at abd710e55c590ff6dfe68aa80c9acd2e256b50ca; its first commit is the prototype (the hash stands in the result note and in the section on checks below). `eidnara-host --version` of its release build: `sha256: c32fd5b67bed7e8514c4b0cc2bb97829ae7939ddcd695c00cdf5317e39a80a1d`.

**What it changes.**

- `crates/kernel/src/envelope.rs`: `Envelope::operator_erasures(project, domain)`, one read: the `operator_remediation` events of the project's decision rows, by commit, each with the commit's producer and time, the operator's id of the event's audit record and the number of rows. It walks the project's rows as `count_project_decisions` does and takes each row's events by the index `idx_change_event_object_known_as_of`.
- `crates/daemon/src/kernel_routes/archive.rs`: `orders_in`, which joins the daemon's own archive commits of the project (operator as actor, already read for the state) with those erasures, in the order of their commits, and keeps the newest 32.
- `crates/daemon/src/kernel_routes/show.rs` and `docs/host-wire-protocol.md`, Section 7.19: an `available` answer of `kernel.project.show` carries `orders` (objects with `act`, `operator_id`, `at_ms`, and `texts` for an erase and a delete) and `earlier_orders` where the store holds an order that changed the project, and neither member otherwise, so that a project which no order changed is answered byte for byte as before.
- `crates/portable-gateway/src/show.rs`: the operator's line prints `"orders":[{"act":...,"operator":...,"at":...,"texts":...}]` and `earlier_orders` where it is above 0. A program and a daemon of two builds do not speak to each other (`show refused with another_build`, both ways: R2, R3 of `out2/replay.log`), so no program meets an answer of another shape than its own build's.
- `README.md` (the paragraph on `archive` and `restore`, one clause each in "Erasing one memory" and "Deleting one project's memory") and `docs/portable-contract.md` (one sentence in Deployment).
- Tests in `crates/daemon/tests/workspace_lifecycle/`: two new ones in `archive.rs`, and three that held the old lines hold the new ones (`an_archived_workspace_is_shown_and_deleted`, `the_routed_read_answers_two_numbers_and_takes_no_member`, `an_erased_and_a_deleted_memory_do_not_count`).

In lines: 184 of product code added and 20 removed in five files, 145 of tests added and 11 removed in two, 13 of the three documents added and 4 removed.

No TypeScript names `kernel.project.show` (`grep -rn` over `packages/`: 0 lines); the wire's peers are the two Rust files above.

**What it prints.** The second pass's data root `$S/b`, written by the default branch's build, read by the prototype's daemon and program (`out2/replay.log`; all lines in table 3):

- `show --workspace w-back`: `{"memories":4,"kept_for_one_person":0,"state":"open","orders":[{"act":"archive","operator":"opr-bob","at":"2026-12-31T05:16:52Z"},{"act":"restore","operator":"opr-cyd","at":"2026-12-31T05:16:54Z"},{"act":"archive","operator":"opr-bob","at":"2026-12-31T05:17:38Z"},{"act":"restore","operator":"opr-cyd","at":"2026-12-31T05:17:38Z"}]}`
- `show --workspace w-erase`: `{"memories":3,"kept_for_one_person":0,"state":"open","orders":[{"act":"erase","operator":"opr-gus","at":"2026-12-31T05:17:02Z","texts":1}]}`
- `show --workspace w-gone`: `{"memories":0,"kept_for_one_person":0,"state":"open","orders":[{"act":"delete","operator":"opr-hal","at":"2026-12-31T05:17:09Z","texts":4}]}`; `show --workspace w-nobody`: `{"memories":0,"kept_for_one_person":0,"state":"open"}`. A deleted workspace and an id never written read apart.
- `show --workspace w-near`: `{"memories":5,"kept_for_one_person":0,"state":"open"}`: no order changed the neighbour, and the line says so by holding none.

Of the eleven names of that pass it prints ten, and ten of the eleven orders with act and time; the export leaves nothing to print.

**What it leaves.**

- The export: `kernel.project.export` appends nothing by Section 7.23, and its `--operator` is kept nowhere. Whether an export should leave a row is a change of what is written, for a ticket; the README sentence of the prototype says that it leaves none.
- An order that changed nothing (an archive of an archived workspace, a delete that found no row, a restore of an open one): the store has its row with act and time under the constant actor `operator`; the prototype does not list it. Listing it with its name needs `actor: &self.operator` in `MemoryOrder::send` and `RecordErase::send` (`crates/portable-gateway/src/delete.rs`, `erase.rs`), a change of what is written.
- A list of the workspaces of a data root (the finding `OUTSIDE-use-no-line-lists-what-a-data-root-holds.md`).
- A delete of more than 256 rows stands once a batch (`texts` 256, 256, 88 for 600 memories, below); folding a delete's batches into one entry needs the order's own commit number in the answer, and the batch keys hold it.
- A caller that commits an `erase_decision` under the daemon's own producer name `eidnara-daemon/kernel-erase` would read as `delete`; the prototype tells the two by the commit's producer.
- The open branch `eid/eid-1/2304-workspace-import` makes `held` of `crates/portable-gateway/src/show.rs` `pub(crate)` and calls it from its import (`git diff` of that file alone, no page of a pull request); the prototype widens what `held` returns. So the two changes meet at that line and at that branch's call of `held`, and a merge has to give that call the fourth member. I merged nothing.

**The commit and its checks (added behind the lead's answer of 06:09 UTC, which read "taken"; nothing above was changed but the two sentences that this section names).** The prototype is one commit, fe169994b360f1bc7f9e385bb15a03dadf0b11bb (the branch's first commit; the hash moved four times while its tests were brought through clippy, and the product code stood from the form of 05:57 UTC on). Each check once, on this host:

- At fe169994b3: `cargo fmt --check` and clippy with `-D warnings`, all targets and all features, for the crates `kernel`, `daemon` and `portable-gateway`: clean. The target `workspace_lifecycle`: 202 of 202 (the 200 that stood and two new). `scripts/forbid-comment-markers.sh`: clean. `bun scripts/check-doc-anchors.ts abd710e55c`: clean. The TypeScript test files that read the README, each from its own package: `packages/cli` 4 pass, `packages/opencode-plugin` 206 pass, `packages/pi-plugin` 28 pass, `packages/e2e-tests` (ab-eval) 180 pass.
- At 70ab60cc03, which differs from fe169994b3 in three lines of one test (`call % 2 == 0` written as `call.is_multiple_of(2)`, and the loop's type): the targets `kernel_routes`, `kernel_read_lifetime`, `lifecycle_cli`, `portable_isolation` and `portable_build`: 356 passed, 9 skipped; the own tests of the packages `kernel` and `portable-gateway`: 1,564 passed, 9 skipped; `bun test ./scripts`: 307 pass.
- A run of the whole workspace's tests, which a wrong line of the seat's started at the first form of the commit: 6,703 passed and 0 failed of 13,930 when the seat stopped it, because its build had taken the disk to 47 GiB free (the slip is in the result note).
- The release build at fe169994b3 and at 70ab60cc03 is the same file: `sha256: c32fd5b67bed7e8514c4b0cc2bb97829ae7939ddcd695c00cdf5317e39a80a1d` by `eidnara-host --version`; the replay of table 3 was typed with it, and its lines are those of the two earlier builds of the prototype, byte for byte.
- Not run: the rest of the workspace's tests and clippy, `bun run check:repo`, the docs build. The change moves lines of `crates/kernel/src/envelope.rs` and `crates/daemon/src/kernel_routes/archive.rs` that the catalogs under `docs/properties/` cite by line; `check-doc-anchors.ts` reads changed Markdown alone, so it passes, and the catalogs' anchors were not refreshed.

**The new tests, and what each rejects.** `show_prints_the_orders_that_changed_a_workspace_and_none_of_a_neighbours`: an archive of the neighbour, then an archive, a second archive under another name, a restore, an erase and a delete of the workspace, by the command; the expected list is written by hand from the names given and the times that SQLite prints for the commits. It rejects a list read without the project's term, one of the standing archive alone, one that names the daemon in the operator's place, and one that counts the order that changed nothing. `the_routed_read_names_the_newest_32_orders_and_counts_the_older`: 34 orders over a route; it rejects a list of the oldest 32, one that grows with the log, and a count of the orders shown.

**What a look costs (`out4/cost.log`).** The wall time of `eidnara-host workspace show`, a process a look, 40 looks a cell, on one data root: a workspace whose 600 memories a delete took (three batches: `texts` 256, 256 and 88, three entries) and one of 5 live memories that no order changed. The same build against itself first: the default branch's program and daemon read medians of 10.47 ms and 11.07 ms for the first and 9.88 ms and 10.74 ms for the second in two passes. The prototype's program and daemon over the same root: 11.82 ms and 12.05 ms for the first, 10.50 ms and 10.36 ms for the second. So a look at a workspace with 600 replaced rows costs about 1 ms more, which is above the same-build spread of 0.6 ms, and a look at a workspace that no order changed costs nothing that this run can tell from that spread (0.9 ms). Limits: one host with 96 cores, a serial part of the stopped test run still at work beside it (load 4 to 9), one data root, one size; a larger workspace was not timed. The read walks every decision row of the project once, as the count of `memories` already does.

**Two more looks at what the list reaches (`out2/reach.log`, the prototype's daemon and program on `$S/b`).** A memory written with `"author":"alice","own":true`: `erase-record` without `--principal` is refused (exit 1, standard output empty) and `show` holds no order; with `--principal alice --operator opr-pat` it prints `done`, and `show` reads `{"memories":1,"kept_for_one_person":0,"state":"open","orders":[{"act":"erase","operator":"opr-pat","at":"2026-12-31T06:24:13Z","texts":1}]}`. A memory with one correction (two revisions), then `delete-memory --operator opr-quin`: `show` reads `"orders":[{"act":"delete","operator":"opr-quin","at":"2026-12-31T06:24:15Z","texts":2}]`, so `texts` counts revisions, as the README sentence of the prototype says; that delete's first run answered `pending` with `claim_artifacts` and the order stood in the list at once, since its text was replaced by then.
