OUTSIDE explore: the prototype's third commit: the list of the route bound last decides what the capture holds; two open sessions with different lists no longer retire and capture in turn (10 rounds: 1 retire and 0 captures, against 11 and 10 on the second commit and 0 and 0 on the tip, where the document stays)

## What I need

Nothing. This is an outside seat's finding for the lead, with the measured comparison of the idea behind it. It builds the second way of `OUTSIDE-explore-two-sessions-with-different-lists.md`, where I wrote that I had not built it and that the binding carries no order. That was wrong: the daemon already numbers its binds (`RouteBindings.next_bind_seq`, `crates/daemon/src/lib.rs:331`), and a pass already holds the number of the binding it read (`bind_seq`, `:10681`).

## What I have

Seat h264 (explore, system), x86_64, OpenCode 1.19.6 over `direct_host_fixture`, a scripted model, source capture on. Commit `06204e250` on `eid-outside/eid-1/outside-h264-system` (+101 −14 in six files against the second commit: `source_capture.rs`, one line of `lib.rs`, one line in each of nine test literals of `Offer`, one new test).

**The rule.** A route loads its project's configuration at its bind, so of two routes the one bound later read the files later. The capture keeps, for each project, the list of the route with the highest bind sequence among the routes whose passes composed (`SourceCapture::listed_documents`). A composing pass retires the project's documents beyond that list and captures nothing outside it. A pass of a route bound ahead of an edit therefore decides nothing; a route bound behind a second edit that names the document again captures it again. The map lives for the daemon's run, one entry a project, as the capture's `repository_ids` does; routes are bound anew behind a restart, so it starts empty.

**The comparison**, by `outside/h264/rig/walk-two-lists.test.ts` (a session opens under four documents, the list loses `docs/GUIDE.md` while every process goes on, a second session opens, and the two compose in turn):

| 10 rounds | tip `c7abf6afca63` | second commit `995d564d1` | third commit `06204e250` |
|---|---|---|---|
| retires of the dropped document / captures of it behind the edit | 0 / 0 | 11 / 10 | 1 / 0 |
| the document's evidence rows at the end | 1 live | 0 live, 11 invalidated | 0 live, 1 invalidated |
| the document in the kernel behind a composition of the older session | live | live | retired |
| kernel commits over turns | 98 over 94 | 113 over 88 | 93 over 88 |
| requests of the older / the newer session that show the document | 49 of 49 / 0 of 45 | 44 of 44 / 0 of 44 | 44 of 44 / 0 of 44 |
| `kernel_error`, `documents_refused` | 0, 0 | 0, 0 | 0, 0 |

With 3 rounds, run twice with equal tables: the third commit has 1 retire, 0 captures behind the edit and 43 commits over 38 turns, against 4, 3 and 49 on the second commit and 0, 0 and 42 on the tip.

**The test.** `a_route_bound_ahead_of_an_edit_brings_back_nothing_that_the_edit_dropped` in `crates/daemon/src/source_capture_tests.rs`: two routes bound under different lists, the newer composes, then the older. It fails on the second commit's rule (I turned the comparison off and ran it: "a route bound ahead of the edit brought the dropped document back") and passes on the third. The second commit's test stays and passes: there each list change comes with a new bind.

**Checked at `06204e250`.** `cargo nextest run --profile ci -p daemon --all-features --locked --lib`: 4483 passed, 19 skipped; `cargo clippy -p daemon --all-targets --all-features --locked -- -D warnings`, `cargo fmt --all -- --check`, `RUSTDOCFLAGS="-D warnings" cargo doc -p daemon --no-deps --all-features --locked` and `scripts/forbid-comment-markers.sh`: clean; `tests/source-capture-opencode.test.ts` and `tests/source-capture-pi.test.ts` on this fixture: 5 pass, 1 skip.

**Limits.** A read that the older route's pass took of a document outside the newest list is dropped with no counter of its own. The map has no bound but the number of projects of one run. One harness, one document, the fixture's library; no Pi session. The older session still shows the document to the model, which `OUTSIDE-explore-open-session-keeps-its-list.md` lays.
