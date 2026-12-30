OUTSIDE use: prototype, the line of an archive, a restore and a delete names what the order took, and `show` names the data root (one commit, 98 added lines of product code; what it prints for the slips)

## What I need

Nothing. This is an outside seat's prototype for the lead to weigh, beside its findings.

## What I have

Seat h357 (use, ergonomics), host x86_64, for the source's statement O2.6. Branch `eid-outside/eid-1/outside-h357-ergonomics`, cut from the default branch at efdde66b39fda33d8e1c8f6b65875d3486300b73; the prototype is its first commit, 78e8f260f1c29810637953824f4f25f362166d93 ("Prototype: an archive, a restore and a delete print what they took, and show prints its data root"). No pull request.

**What it changes.** Product code, 98 lines added and 11 removed in three files: `crates/portable-gateway/src/delete.rs` (ahead of its commit an order asks `kernel.project.show` on the route that it has open and keeps the count, the state and the resolved root for its line; the printed line is a `Receipt` of the act's own members and those), `crates/portable-gateway/src/show.rs` (one function made visible to the crate), `crates/daemon/src/bin/eidnara-host.rs` (`order_memory` and `show_workspace` print the line with `data_root` as its last member; three new lines on standard error). Tests, 165 added and 43 removed in five files of `crates/daemon/tests/workspace_lifecycle/`. `README.md`, 15 added and 2 removed. The daemon and the wire are untouched, so the prototype's command works against a running daemon of the default branch; the replay below was made so.

**What it prints.** The same lines as in the slips table, typed again with the prototype's `eidnara-host` (`--version`: `sha256: 187aee0278924041018edb4b9b033c6e6be28914f8c52d4cc09eb5ac4e2e5860`) against the same three daemons; 18 records in `outside/h357/out/replay.log` on the branch and in `~/research/outside/replay.log`. Some counts differ from the first run's, where the seeding group had added memories.

```
R00 $ host workspace show --workspace alpha
    {"memories":5,"kept_for_one_person":0,"state":"open","data_root":"$S/a"}
RC01 $ host workspace archive --workspace beta --directory $P/alpha --operator op-1
    {"state":"archived","at":"2026-12-30T18:50:15Z","was":"open","memories_before":7,"root":"$S/p/alpha","data_root":"$S/a"}
RC02 $ host workspace delete-memory --workspace alpha --directory $P/beta --operator op-1
    {"cause":"claim_artifacts","joined":[],"state":"pending","memories_before":7,"root":"$S/p/beta","data_root":"$S/a"}
RK02 $ host workspace delete-memory --workspace alpha --directory $P/alpha-current --operator op-1
    {"cause":"claim_artifacts","joined":[],"state":"pending","memories_before":7,"root":"$S/p/beta","data_root":"$S/a"}
RB01 $ host workspace archive --workspace alpha --operator op-1                    (means the project, whose `show` reads 7)
    {"state":"archived","at":"...","was":"open","memories_before":5,"data_root":"$S/a"}
RG02 (shell of b) $ host workspace archive --workspace alpha --operator op-1
    {"state":"archived","at":"...","was":"open","memories_before":10,"data_root":"$S/b"}
RG10 (no XDG_DATA_HOME) $ host workspace archive --workspace alpha --operator op-1
    {"state":"archived","at":"...","was":"open","memories_before":11,"data_root":"$S/home/.local/share"}
RG11 (no XDG_DATA_HOME) $ host workspace delete-memory --workspace alpha --directory $P/alpha --operator op-1
    {"cause":"claim_artifacts","joined":[],"state":"pending","memories_before":12,"root":"$S/p/alpha","data_root":"$S/home/.local/share"}
RA02 $ host workspace archive --workspace alhpa-r --operator op-1
    {"state":"archived","at":"...","was":"open","memories_before":0,"data_root":"$S/a"}
    eidnara-host workspace: the workspace is archived, and no memory is stored under it; where you meant one that holds memory, check the id and the data root, or give --directory for a project that a harness works in; `workspace restore` ends this archive
RA04 $ host workspace delete-memory --workspace alhpa-r2 --operator op-1
    {"joined":[],"state":"done","memories_before":0,"data_root":"$S/a"}
RF01 $ host workspace restore --workspace beta --operator op-1                     (alpha is the archived one)
    {"state":"open","was":"open","memories_before":6,"data_root":"$S/a"}
    eidnara-host workspace: the workspace was open already, and nothing was changed; where you meant another one, `workspace show` reads its state
RF02 $ host workspace archive --workspace alpha --operator op-2                    (op-1 archived it before)
    {"state":"archived","at":"...","was":"archived","memories_before":5,"data_root":"$S/a"}
    eidnara-host workspace: the workspace was archived already, and nothing was changed; `workspace show` prints who archived it and when
RK03 (the loop until done, typed right)
    {"cause":"claim_artifacts","joined":[],"state":"pending","memories_before":3,"data_root":"$S/a"}
    {"joined":[],"state":"done","memories_before":0,"data_root":"$S/a"}
```

**Which finding each member answers.** `root`: `OUTSIDE-use-the-id-beside-a-directory-names-nothing.md` (RC01, RC02, RK02: the folder that lost its memory stands in the line under an id that names another). `data_root`: `OUTSIDE-use-no-answer-names-the-data-root.md` (RG02, RG10, RG11, and `show` in the same shells). `memories_before`, `was` and the three lines on standard error: `OUTSIDE-use-done-for-nothing-and-pending-for-all.md` (RA02, RA04, RF01, RF02) and, by its count alone, `OUTSIDE-use-the-first-form-takes-a-same-named-workspace.md` (RB01: 5 where the operator saw 7 for the project, and no `root`). Exit statuses are as they were.

**What it does not do.** It refuses nothing that was accepted: every slip still takes what it took, and the operator learns it one line later. The first form typed for a harness's project is told by a count and a missing `root` alone. A delete's line on standard error is unchanged, since the run that follows a `pending` finds zero as a mistyped id does. The grammar (`OUTSIDE-use-a-slip-of-the-grammar-gets-41-lines.md`), the erase, the seeding answer, `status` and the usage text are untouched. The contract's document is unchanged; its sentence on `show` ("prints no text or key of a memory and names no principal") still holds.

**What it costs.** An order sends two requests where it sent one. The test `delete::each_end_of_a_delete_without_a_line_says_whether_anything_was_written` stated "one request a run" and held 15 requests for 15 runs; the prototype changes it to 30 and holds the read's shape too. An order whose read gives no count goes on and prints its line without one, which that test's scripted host shows in each of its 15 runs. A count in the daemon's answer to `archive_project` and `erase_project` would cost no request and is a change of the wire (`docs/host-wire-protocol.md` and its peers), which I left to a ticket. The README lines that the prototype adds stand in the archive paragraph that the open branches `eid/eid-1/2270-intake-under-archive` and `eid/eid-1/2213-listed-and-cleaned` rewrite, so they are sentences to take, not a change to land beside those.

**The new test.** `archive::the_line_of_an_order_names_what_it_took`: the id of a workspace that holds two notes beside the directory of a project that holds three; each order's line holds the project's root and 3, the workspace of the id reads 2 and open throughout, and without the directory the line holds 2 and no root. It rejects a line that names nothing of what the order took (the default branch's), one that counts the workspace that `--workspace` names, and one that repeats the directory as typed (the test types it with a slash behind it). Its expected values are the notes it writes and the directory it makes. `an_id_under_which_nothing_is_stored_is_archived` and `archive_and_restore_sent_again_change_nothing` now hold the lines of an act that found nothing or changed nothing.

**Checks run on this host, each once, at the prototype's commit.** `cargo nextest run --profile ci -p daemon --all-features --locked --test workspace_lifecycle`: 159 of 159 passed (158 that stood and the new one); `--test portable_build`: 50 of 50; `-p portable-gateway`: 45 of 45; `-p daemon --bin eidnara-host`: 109 passed, 2 skipped; `cargo clippy -p portable-gateway -p daemon --all-targets --all-features --locked -- -D warnings`: clean; `cargo fmt --check` for both: clean; `cargo doc -p portable-gateway` under `-D warnings`: clean; `cargo check -p portable-conformance --all-targets --all-features`: clean; `bun test ./scripts`: 307 pass; `scripts/forbid-comment-markers.sh`: passed; the TypeScript test files that read the README in `packages/opencode-plugin`, `packages/cli`, `packages/pi-plugin` and `packages/e2e-tests`: 206, 4, 28 and 189 pass. Not run: the whole workspace's clippy and tests, `bun run check:repo`, and GitHub's checks.

**Limits.** One host, one run of each check and of each replayed line. The read and the commit are two requests, so another order between them can make the line's `was` and count those of a moment before; the line says what the order found, not what it locked.

**Beside ticket #2252.** At the head of `eid/eid-1/2252-first-call-done` (ce7f9ab1a3) a delete answers `done` at its first run, so there a delete that took 3 memories and one of a mistyped id print the same line (`~/research/outside/replay-2252.log`, Q01 and Q04). `memories_before` is what would tell them apart on that branch; the prototype's read sits in `MemoryOrder::send`, ahead of the constant that the branch makes visible to the crate, and the two changes do not touch the same lines of `delete.rs` (the branch changes lines 17 to 24 of it, the prototype lines 99 and below).
