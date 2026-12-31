OUTSIDE explore: a prototype: the write names what its host has shown of the request, and no beginning of a history lets a transient answer write (0 of 96, against 60), at 18 or 79 other writes refused of 218

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h402 (explore, system), for the source's statement O3.3, its second and third parts. The prototype for `OUTSIDE-explore-write-gate-at-tip`. Branch `eid-outside/eid-1/outside-h402-system`, commit `90e8043ec1` on `fd9befce0d` (the tests that fail on the default branch), cut from the default branch at `97144c3e11`; host x86_64 (`uname -m`); no pull request.

**The shape.** The built system already lets two of its three roads name the message they belong to (a capture fragment is held for its own message; `todo_state.set` carries `owner_message_id`), and it already refuses a write where the session's state cannot be read, because that state "may hide a result that waits". The prototype gives the third road the same two things. A `kernel.commit` and a facade call of `eidnara_note` can carry `request_shown`:

```
"request_shown": { "end": "<id>#<count>" | null, "results_behind": ["<tool name>", ...] }
```

`end` names the last message of the newest window that the consumer was served for the session (its id and the count of its parts); `results_behind` names the tool of each result that stands behind that message in the array of the request which the writing step answers. A consumer knows both also where its pass did not come back or its window ended at the cap. The daemon keeps, with each committed pass of a route that lists a tool, the place of its window's end (`ModuleMeta::shown_end`, eight hex digits of a digest, beside `transient_behind`). A write that carries the member is taken only where three things hold: the daemon holds that very end; no result waited there, with or without later messages behind the window; and no name in `results_behind` is a listed tool's. A write without the member is judged as before.

Where it stands (lines at `90e8043ec1`): the rule, `refuses_a_write`, `crates/daemon/src/transient.rs:531`, with `Shown` at 504 and the end of a window, `end_of`, at 546; the two doors, `crates/daemon/src/kernel_routes/commit.rs:1627` and the note's in `crates/daemon/src/lib.rs` (`handle_eidnara_note_facade`), both through `transient_result_waits`, `lib.rs:8410`; the state, `crates/daemon/src/transform.rs:7693` and `crates/memory-store/src/lib.rs:2667`. In the plugins: `packages/opencode-plugin/src/shared/request-shown.ts` (what a session's passes have shown), written by the session client that both plugins share (`transform-session-client.ts:1590`, when a pass begins; `:3160` and `:3167`, when one is served) and read by the kernel client (`shared/kernel-client/client.ts:850`) and the two note calls (`hooks/context/hook.ts:1453`, `packages/pi-plugin/src/rust-tool-backends.ts:79`). The wire document's Section 7.21 has the member's paragraph (`docs/host-wire-protocol.md:4951`), and the README's sentence on such a write is changed. Production lines added, without comments and blank lines: 84 of Rust in six files, 72 of TypeScript in five.

**The plugins read less than the daemon can take.** Behind a pass that was served, also one whose window ended at the cap, the session client names each result behind the window (it reads those rows through `liveWindow`, only where the window was cut). Behind a pass that brought no answer it reads nothing: a first form of the prototype looked for the served message in the host's array there, and two of the tree's tests on the ids that a failed pass may read failed with it (`skips the id scan for anchors a host reports it does not hold`, `looks for nothing that was served last where the harness keeps its own array on a failed pass`), so the plugin then names one result with an empty name, which the daemon takes for a listed tool's on every route that lists one (`TransientTools::matches`). A host that can read its array cheaply can name each result there as well, and the daemon's rule is the same.

**The measurement.** The same 314 beginnings of a history as in the first finding, each asked three times in one run, by a preview that writes nothing: by a host that names nothing, by one that names each result, and by one that reads as the plugins do. Command and output, the nine structs shortened to one line each:

```
cargo nextest run --profile ci -p daemon --lib --locked outside_h402 --no-capture
h402 verdicts: {
    (Nothing, Whole): Verdicts { answer_refused: 32, answer_taken: 0, other_refused: 0, other_taken: 73 },
    (Nothing, Not): Verdicts { answer_refused: 4, answer_taken: 28, other_refused: 4, other_taken: 69 },
    (Nothing, Cut): Verdicts { answer_refused: 0, answer_taken: 32, other_refused: 0, other_taken: 72 },
    (EachResult, Whole): Verdicts { answer_refused: 32, answer_taken: 0, other_refused: 0, other_taken: 73 },
    (EachResult, Not): Verdicts { answer_refused: 32, answer_taken: 0, other_refused: 12, other_taken: 61 },
    (EachResult, Cut): Verdicts { answer_refused: 32, answer_taken: 0, other_refused: 6, other_taken: 66 },
    (AsAPlugin, Whole): Verdicts { answer_refused: 32, answer_taken: 0, other_refused: 0, other_taken: 73 },
    (AsAPlugin, Not): Verdicts { answer_refused: 32, answer_taken: 0, other_refused: 73, other_taken: 0 },
    (AsAPlugin, Cut): Verdicts { answer_refused: 32, answer_taken: 0, other_refused: 6, other_taken: 66 },
}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 4997 filtered out; finished in 98.64s
```

| What the write names | Writes of a transient answer taken, of 96 | Writes of another step refused, of 218 |
|---|---|---|
| nothing (the default branch's rule, kept for such a client) | 60 | 4 |
| the shown end and each result behind it | 0 | 18 |
| the same, and one untold result behind a failed pass (the plugins) | 0 | 79 |

All 942 verdicts equal a reference that reads the documents alone; the test asserts so (`wrong` is empty), and a second copy of the reference, written in TypeScript apart from the test, gives the same nine rows without a daemon (`~/research/outside/reference.ts`, `runs/reference-3.txt`). The first row is the default branch's table again, so a client that does not know the member is answered as it was.

**The price, by its cause.** The 18 writes that the daemon refuses though no answer is under way are of two kinds, and the daemon cannot tell either from an answer without more than names: 10 where a result waited at the end that it was shown and a step behind that end has answered it since (4 behind a failed pass, 6 behind a cut window), and 8 where a listed tool's result stands behind the shown end and a step behind it has answered it (all behind a failed pass). The plugins' 79 are these 6 behind a cut window and all 73 writes of a step whose pass brought no answer. Each refusal tells the agent to make the write in a later turn, and the next pass that is served whole ends it. To take those 18 as well, the write would have to tell which steps behind the end have ended, which is the daemon's own rule over rows that it has not been sent.

**The words.** `the_words_of_a_transient_answers_write_stand_nowhere` makes the two writes with the member in the step that answers a listed tool's result, for each of the three ways: both refused, the words in 0 places under the data root (5 on the default branch in two of the three ways). Then the answer is given and shown, and the next step's writes are taken and their words found, which shows that the scan sees them.

**The tree's own runs on `90e8043ec1`.** `cargo nextest run --profile ci -p daemon -p memory-store --lib --locked`: "5395 tests run: 5395 passed (4 slow), 20 skipped". `cargo clippy -p daemon -p memory-store --all-targets --all-features --locked -- -D warnings` and `cargo fmt --all -- --check`: exit 0. `bun test` in `packages/opencode-plugin`: "Ran 7628 tests across 239 files", 0 fail; in `packages/pi-plugin`: "Ran 1778 tests across 59 files", 0 fail; in `packages/cli`: "Ran 1053 tests across 47 files", 0 fail; typecheck and lint of the two plugins: exit 0. `scripts/forbid-comment-markers.sh`, `scripts/forbid-tool-literals.sh`, `bun scripts/check-doc-anchors.ts 97144c3e11`: exit 0. GitHub lists no check run for the head (read once, 05:50 UTC). Tests of the tree that turned: none in Rust (the tree's own test of the capped case names nothing and is answered as before); in TypeScript one line, the list of modules that the session client may reach, which now holds `shared/request-shown.ts`.

**What changes in behavior, on the branch alone.** On a route with a listed tool, or one whose list cannot be read, the model's memory and note writes from Pi and OpenCode are refused with `unsupported_retention` in three more cases: the pass of the request that the step answers brought no answer; the window of that pass ended ahead of the array's end and a listed tool's result, or a result without a tool's name, stands behind it; the window was cut and a result waited at its end. A reset of the folds leaves no shown end, so such a write is refused until the next pass is served. A session's state gains `shown_end` on such routes. Nothing changes on a route without a listed tool, for a session that no pass of the plugin's process began (it sends no member), or for a client that sends no member.

**What it leaves open.** (1) A session whose requests are never passed to the daemon sends no member and is judged as before. (2) A step that itself holds a result which the provider ran: no array holds it when the step writes, on either build. (3) The 18 and the 79 above. (4) `request_shown` is the consumer's word, as every window is. (5) The citations under `docs/properties/` that name lines behind the changed ones are not moved; the anchor check passes on the two documents that I changed. (6) The member rides on the facade call of the note beside `name` and `arguments`; I sent it through the handler's dispatch in process, and through no transport.

**Limits.** The daemon's in-process harness, Pi's rows, a debug build, histories of three requests (four are running as a probe; the reference gives 0 of 1,230 answers taken and 342 or 943 of 2,540 others refused there, against 744 taken and 84 refused for a write that names nothing). No real Pi or OpenCode ran: the plugins' side is held by unit tests of the session client over the tree's plain hosts (a served window, a cut one, a failed pass), not by a harness. No time was measured: the daemon adds one digest of an id to a pass and one comparison to a write; the session client reads the rows behind a cut window once more at each served pass, which I did not time.
