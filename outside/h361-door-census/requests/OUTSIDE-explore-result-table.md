OUTSIDE explore: result table, part 1 of 2: the 72 doors of the daemon's dispatch by what they go by, and each case in which O2.3 was not met

## What I need

Nothing. This is an outside seat's result table for the lead; the result note names it.

## What I have

Seat h361 (explore, system; statement O2.3). Host x86_64 (`uname -m`), 96 cores. Default branch read at `6bfd10abc` (19:10 UTC, 30 December). Branch `eid-outside/eid-1/outside-h361-system`: `1c1a755e3` (the census on the default branch's code, no product line changed), `2d1006196` (a prototype for `transform.boundary`), `332b2ee3b` (a prototype for the authority methods, the head). Debug build of the daemon's library tests; every answer below was printed by `crates/daemon/src/door_census_tests.rs` on this host and stands in `outside/h361-door-census/census.tsv` (552 lines) and `sequences.tsv` of the branch. The full table a probe is `~/research/outside/h361/table.md`, built from `census.tsv` by `result-table.ts` beside it.

**How it was run.** One site a probe and a route, on the tree's own test harness (`handler_with_store`, an in-process handler over a real memory store in a temporary directory): a session `ses` with one accepted pass, two stored segments, a to-do, a note and a tag at a first root on route 7; the same session id bound on route 8 (a second root, no name), route 9 (the first root as `bob`) and route 10 (the first root, no name). Twice: the session made by a route with no name, and by a route of `alice`. 69 probes (the drain's eleven names as one) by 4 routes by 2 makers = 552 answers, each with the tables of the memory store that changed behind it. `cargo test -p daemon --all-features --locked --lib --no-run`, then `target/debug/deps/daemon-<hash> door_census_tests --nocapture --test-threads 1`: 11 tests, 50.2 s at `1c1a755e3`.

**The doors by what they go by** (72 method names of `dispatch_value_with_inbound_bytes`, `crates/daemon/src/lib.rs:16875`, and the facade's 4 tools):

| what the door goes by | names | where | another project under the session's id (route 8) | another person at the same directory under the session's id (route 9, session of `alice`) |
| --- | --- | --- | --- | --- |
| the lineage rule | `status`, `health`, `diagnostics` with a session id; `guidance.get`; `manifest.get`; `memory_classifier.run_task`; `state_sync`; `agent_drops.append`; `transform.ack`; `transform.nack`; `todo_state.set`; `session.flush`, `.recomp`, `.status`, `.delete`, `.wrapup`; `eidnara_memory`, `eidnara_search`, `eidnara_reduce`, `eidnara_note` | 16 call sites of `bound_session`, `ask_lineage`, `ask_lineage_of_pass`, `resolve_facade_scope` in `lib.rs` | `session_unresolved: this session is not open on this route; start a new session.`, no table changed: 21 probes of 21 | the same refusal, no table changed: 21 of 21 |
| a pass's window | `transform` | `ask_lineage_of_pass`, `lib.rs:10996` | refused; with a window that shows the session: committed, the answer holds "the first segment", "the second segment" | refused, also with the window |
| the route's session id alone | `transform.boundary` | `management_binding`, `lib.rs:8342` | `{"anchors":[{"mid":"m4","sequence":2},{"mid":"m2","sequence":1}]}` | the same 65 bytes |
| the route's reader (project digest, person's term) | `kernel.*` (10), `retrieval.*` (4), `review.*` (5), `search.lifecycle.*` (5), `memory.capture*` (5), `memory.review.classify.*` (2) | `kernel_request` and its kin, `crates/daemon/src/kernel_routes/mod.rs:735` to `768`; `closed_binding`, `crates/daemon/src/memory_capture.rs:3004` | never the rule's refusal. Kernel store not open in this harness (`store_starting`): sorted by code, run by the isolation target | the same |
| the notes authority of the route's root | `note.evaluation.*` (7) | `resolve_note_evaluator_project`, `lib.rs:5498` | `register`: `authority_not_module` on every route; six sorted by code | the same |
| a project that the body names | `authority.status`, `.prepare`, `.seed`, `.drain*` (14 names) | `lib.rs:10001`, `10022`, `10119`, `10172` | served as on the session's own route; `seed` and `prepare` write | the same |
| nothing of a project | `status`, `health`, `diagnostics` with no session id; `echo`; `note.evaluate` (retired) | `lib.rs:10722` | the same answer on every route | the same |

A route with no name at the session's own root (route 10) is answered as the session's own route by every door, also for a session of `alice`: 21 of 21 probes of the lineage rule served, `session.delete` among them. A route of `bob` at a session that a route with no name made (route 9, the other maker) is served the same way.

**Each case in which the statement was not met** (one data root; the words are the run's):

| # | who | what it received or changed | how | documents |
| --- | --- | --- | --- | --- |
| 1 | another project; another person at the same directory, both under a session id of their own | the first message that a model is sent opens with `<user-profile>\n- heron: always answer in the second route's words`: in process at the first session's next pass that composes it anew, over the wire at the first pass of the first project's next session (`OUTSIDE-explore-wire-run`) | one `state_sync` with `user_profile`; the table `user_memories` holds no project, no session, no person | no sentence names the member (finding `OUTSIDE-explore-profile-table`) |
| 2 | another project | a note `planted by the census` in the first project's notes, which the first session's `eidnara_note` then reads | one `authority.seed` naming the first root | no sentence names the method (finding `OUTSIDE-explore-authority-doors`); prototype `332b2ee3b` refuses it (`OUTSIDE-explore-authority-prototype`) |
| 3 | another project, a session of its own | the first project's conditional note: `- **#2** (pending): falcon conditioned note of the first root`; its own note stored as `<first root>\|its-own-session\|heron note of the second root` | three `authority.prepare` naming the first root | the same finding and the same prototype |
| 4 | another person at the same directory, same session id | 65 bytes: the ids of the messages at which the first person's two folds end | `transform.boundary` | the wire document says so (line 394); prototype `2d1006196` refuses it (finding `OUTSIDE-explore-boundary-and-person`) |
| 5 | another person at another directory, same session id, with a window that shows one message of the session | a committed pass with the first person's two summaries | `transform`; the person's mark is read on the route's root alone | README 1695 to 1696 says "refused under another" (the same finding) |
| 6 | another project, same session id, with such a window, no name | a committed pass with the first project's two summaries | `transform`, by the rule of a moved session | the wire document says so (line 394); the tree's test `a_session_with_lineage_on_two_roots_is_served_on_both` holds it |
| 7 | a route with no name at the same directory, same session id | everything of a named person's session; its deletion | every door of the rule | README 1696: "set the earlier name, or none, to go on with it" |
| 8 | another project, same session id | its `memory.capture` is answered `{"accepted":[],"state":"project_mismatch"}` while a message of the first waits | capture's own query by session id | wire document line 1333 |
| 9 | another project, any session | counts and drops the first project's waiting message: `{"count":1,"elsewhere":0,"state":"waiting",…}`, then `{"count":1,"elsewhere":0,"since":0,"state":"dropped"}`; the first's status reads `"pending":0` | `memory.capture.drop` with `all` | README 696 and 736 (`drop-waiting all`); with names set a person's waiting message is kept from another person, from a route with no name and from another root: 0 counted and 0 dropped, 3 routes of 3 (sequence `capture-person` of part 2) |
| 10 | another project, same session id | refused each call of 21 doors: it cannot use that session id at all | the lineage rule | wire document line 394; case 6 of the isolation target |

Cases 1 to 3 need a client that sends a method or a member that no plugin of the tip sends; 4 and 5 hold with each person's name set, which is the documents' way to keep two people apart on one data root; 6 to 10 are as the documents say for one data root. With a data root each, the doors of this census reach one root's stores alone, since a daemon opens the stores of its own root; I ran no pair of data roots.

**For the statement.** On every door that asks the rule, another project and another named person with the same directory and session name received nothing and changed nothing: 21 of 21 probes, both makers, and the test `the_doors_go_by_what_the_table_says` holds them to it.

Part 2 (`OUTSIDE-explore-result-table-2`) holds the sequences word for word, the schema census, what the documents do not name, who sends what, and the limits.
