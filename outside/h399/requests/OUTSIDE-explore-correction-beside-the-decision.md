OUTSIDE explore: a correction that is a record of its own never reaches the host's resumed task, and a clean run of the same task finds it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h399 (explore, fields), for the source's statement O5.5. Host x86_64 (`uname -m`). Build: the default branch at `cd50f5e2cc0d20f3357f3fab73eba05481f7f30b` with the three commits of `eid-outside/eid-1/outside-h399-fields` on it (`be466535c4`, `238354782c`, `ff1e4859dd`), debug profile, built by the header of `packages/e2e-tests/scripts/typed-walk.ts`; Bun 1.3.14, Node v24.24.0, OpenCode 1.19.6 and the Pi that the walk pins.

**What I saw.** Where the correction of a decision reaches the store as a record of its own beside the decision, and not as a new revision under the decision's key, the host's task that was stopped half way and started again prints the decision, told `content`, in every run; a clean run of the same task at the same instant prints the correction. The statement is not met there: the resumed task neither finds the correction nor uses it.

That state is no made-up one. It is what the tree's own walk leaves out by its header (`typed-walk.ts` line 26 at the tip: "Where a model names none, both rules stand, which no cell shows"), it is what h386 found for a correction typed under a name (46 of 46), and the control run of the tree's walk at the tip reaches it by a third road: both of its cells "the first session ends early" read "the decision and the correction by the tool mode's Read" on this host (`~/research/outside/h399/typed-walk-control.log`, "8 cells as expected, 2 of them known limits", status 1, the reading that h369 recorded).

**Run 1, the two harnesses.** Four cells of the typed walk whose scripted extractor names no stored rule for the correction, Pi first and OpenCode first, at a checkout's root and in a directory with no repository, each with a restart of the daemon behind the decision and behind the correction, and two cells with the tree's extractor as a control:

    cd packages/e2e-tests
    PATH=/opt/node/line-24/bin:$PATH TMPDIR=<a directory of the run, 41 bytes at most> TYPED_WALK_CELLS=listing bun scripts/typed-walk.ts

Each of the four cells printed the same reading, here the first, word for word:

    Pi first, at a checkout's root, the extractor names no stored rule: expected the decision, then the correction, and the correction by the tool mode's Read, and the correction by the host's task, told `changed`, and the correction by the task with the listing, told `changed`, with nothing named since; read the decision, then the decision and the correction, and the decision and the correction by the tool mode's Read, and the decision by the host's task, told `content`, and the decision by the task with the listing, told `content`, with the correction named since

The three other cells differ in their first words alone: "OpenCode first, at a checkout's root", "Pi first, in a directory with no repository", "OpenCode first, in a directory with no repository". The two controls printed "Pi first, at a checkout's root: retrieved, retrieved, and used by the host's task, resumed and told `changed`" and the same for OpenCode first, and the run ended "2 cells as expected, 0 of them known limits", status 1, 1 m 14 s (`~/research/outside/h399/typed-walk-listing-1.log`). Count: the host's task printed the decision in 4 of 4 cells with a correction beside the decision, and the correction in 2 of 2 with the correction under the key.

**Run 2, the contract's road on a real build.** The daemon crate's `portable_build` lane (this crate's `eidnara-host`, its gateway, the conformance crate's build provider and seeding mode), one project a history, the example stopped at its half-way line, the changes played, and three tasks run to their ends: the stopped one, the one with the prototype's `--listing`, and a clean one with a state file of its own:

    H399_RECORDS=<file> cargo test -p daemon --test portable_build --locked a_resumed_task_beside_a_clean_run_of_itself -- --ignored --nocapture

64 histories (16 kinds, each in a checkout and in a folder with no repository, with the daemon restarted behind the changes and without; the four of a kind read alike in every kind). For the kind "the correction is a record of its own beside the decision", 4 of 4:

    resumed: told `content`, "fire each kiln glaze at the amber mark"
    clean:   "fire each kiln glaze at the cobalt mark"

and for "corrected, the key kept", 4 of 4: resumed told `changed`, "fire each kiln glaze at the cobalt mark"; clean the same. The whole table is in `OUTSIDE-explore-table-1.md` (filed next); the records are `~/research/outside/h399/tip-records.jsonl` (the tip's own example, before the prototype was written) and `proto1-records.jsonl`.

**Where it stands.** `crates/portable-conformance/examples/resumed_task.rs`, `Gateway::resumed` (lines 260 to 265 at the tip): the second start reads the saved pair and returns what it reads unless that is gone or marked `outdated`; only then does it ask the saved query again. The contract's table "The caller's action for each word" (`docs/portable-contract.md` line 1167) gives a caller no more for it: "`content` | Read | Use the content; it is current at the revision asked for." Both are true of the record, and neither tells a host that the question it asked now has another answer. No sentence of the documents is contradicted; the statement is not met.

**The idea, from build systems and databases.** An incremental build is held to one rule: what it makes is what a clean build makes. Build systems keep it by recording each question a step asked with its answer (a directory's listing, beside the files the step read), so a file that appears later under the listing rebuilds the step; a database that rereads at validation only the rows it read misses a row inserted under its predicate, and closes that by validating the predicate. The task saves the item (`key`, `revision`) and the question (`query`), and validates the item alone.

**What I would change, and what the prototype measures.** Commit `be466535c4` (95 lines of the example, no other file): with `--listing` the first half also saves the keys that its Find named; a second start whose state holds them asks the saved query again, also behind `content`, and its result names each record that the query names now and did not name then (`named_since`). In run 1 it printed the correction in 4 of 4 cells, beside the decision, where the tip's task printed the decision alone. In run 2 its result held what the person expects in 48 of 64 histories against 40 for the tip's task and 40 for a clean run; in 108 generated histories (every history of one and of two changes and 40 of three) in 77 against 54 and 42. Its cost on this host: 49 bytes of state (147 against 98), and a second start of 25.4 ms against 23.8 ms in projects of a few records (the same arm in two runs: 23.95 and 23.78 ms), 30.0 ms against 20.2 ms in a project of 1,001 records (20 turns each; debug build). What it does not reach: a correction in a record of its own that holds none of the query's words (0 of 4 and 0 of 23), which only a stored link reaches, and it names a record on another subject that holds the query's words (a false alarm in every such history). The contract's table would gain one sentence under `content`; the typed walk would gain the cell that its header says is missing.
