OUTSIDE explore: one table of the doors, kept by a test: every wire method against the question whose rows it reads

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h361 (explore, system; statement O2.3), host x86_64, default branch at `6bfd10abc`, debug build. Branch `eid-outside/eid-1/outside-h361-system`: `1c1a755e3` adds the census and its table to the default branch's code and changes no product line (`crates/daemon/src/door_census_tests.rs`, 4 lines at the end of the test module of `lib.rs`, `outside/h361-door-census/`); `2d1006196` is a prototype of another finding.

**The idea, in one sentence.** The daemon answers "whose rows may this call read or write" in three ways, the tickets build the third one handler at a time, and nothing fails when a handler is added without it; one table of every method of the dispatch, held by a test as `who_is_asked_tests.rs` holds every caller of a model, makes the answer of each door a row that has to be filled.

**What the built system shows** (read at `6bfd10abc`):

1. The Kernel's routes carry the answer in the key. A route's reader is its project's digest and, behind it, its person's term (`ProjectBinding::reader_key`, `crates/daemon/src/kernel_routes/project.rs:120`); receipts, the capture queue and scopes are kept under it, and the Kernel store keys a session as `UNIQUE(project_digest,harness,session_id)` (`use_outcome_sessions`, `crates/kernel/src/schema.rs:189`). A handler binds through `kernel_request` and its kin and has no question to forget.
2. The portable gateway derives its session: `gw-` and a SHA-256 over the workspace, the principal and the host session, each behind its length (`internal_session`, `crates/portable-gateway/src/identity.rs:41`). Two Binds that differ in one of the three cannot meet.
3. The plugins' road keys by the harness's own session id. The schema census (`outside/h361-door-census/schema-census.tsv`, 113 tables of three schemas): of the memory store's 53 tables 27 hold a session id, and 20 of those hold no project and no person at all (`block_identities`, `cache_state`, `channel1_appends`, `chunk_transcript_totals`, `chunk_transcripts`, `covered_system_messages`, `history_segment_events`, `history_segments`, `history_summarizer_pending_publications`, `history_summarizer_side_channel_outbox`, `overlay_frontiers`, `pass_trace`, `pending_agent_drops`, `recomp_commands`, `reduce_command_ledger`, `tags`, `temporal_marks`, `user_hints`, `user_memory_candidates`, `wrapup_commands`). Whose a session is stands in one side table, `transform_session_roots` (a row a root, and a row of the root, a NUL and the person's term for a person's mark, `crates/memory-store/src/lib.rs:92`), and each handler asks for itself: the lineage rule is reached from 16 call sites in `crates/daemon/src/lib.rs` (`bound_session` six times, `ask_lineage` seven times in handlers, `ask_lineage_of_pass` twice, `resolve_facade_scope` once). `git log -S` on that file for `ask_lineage(`, `bound_session(` and `cross_root_lineage_error()` names the changes that put them there: `c3e847c02` (27 December, two methods), `7c37f1079` (28 December, "eight more session methods"), `4325cbd12` (#2160), `45a4b916e` (#2178), `8ec38eea4` (#2073); four branches are open on it today (#2387, #2389, #2419, #2455). Capture answers the same question a second way, by a query of its own (`SELECT EXISTS(SELECT 1 FROM memory_capture_jobs WHERE session_id=?1 AND project<>?2)`, `crates/memory-store/src/memory_capture.rs:1130`).

**The measurement: the census.** The dispatch names 72 methods (`CENSUS-ARMS`, read from the source of `dispatch_value_with_inbound_bytes`) and the facade four tools. One probe each, 69 probes with the drain's eleven names as one; each sent on four routes under the session's id, for a session made with no name and for one made by `alice` (552 lines, `census.tsv`). By what the door goes by:

| door | probes | another root (route 8) | another person at the same root (route 9, session of `alice`) |
| --- | --- | --- | --- |
| the lineage rule | 21 (16 method names and the facade's 4 tools) | refused, nothing changed: 21 of 21 | refused, nothing changed: 21 of 21 |
| a pass's window (`transform`) | 2 | refused; served with the first root's two summaries where the window shows the session | refused, also with the window |
| the route's session id alone (`transform.boundary`) | 1 | served the anchors | served the anchors (a finding of its own) |
| the route's reader (the Kernel family, capture, the review classifier) | 31 | never the rule's refusal; the rows are kept under the reader's key, and capture alone also asks by the session's id, in a query of its own | the same |
| the notes authority of the route's root (`note.evaluation.*`) | 7 | `register`: `authority_not_module` on every route of the site; the six others were sent a body that the handler refuses on every route, so they are sorted by their code and not by a run | the same |
| a project that the body names (`authority.*`) | 4 (14 names) | served as on the session's own route (a finding of its own) | the same |
| the whole data root, or nothing (`status` with no session, `echo`, the retired `note.evaluate`) | 3 | the same answer on every route | the same |

So on the plugins' road every door that asks the rule holds for O2.3 in this run: another project and another named person with the same directory and session name are refused 21 of 21 times and change no table. What the census found beside it are the doors that do not ask: three findings of their own (`OUTSIDE-explore-authority-doors`, `OUTSIDE-explore-profile-table`, `OUTSIDE-explore-boundary-and-person`).

**The prototype: the table as a test** (`1c1a755e3`, no product line). `the_dispatch_names_no_method_without_a_probe` reads the arms of the dispatch from its source and fails for a method that has no probe. `the_doors_go_by_what_the_table_says` holds each probe to its row of `DOORS`: a door of the lineage rule is refused at another root and for another person and changes nothing, and the session's own route is not refused; a door of another kind does not answer the rule's refusal, so a ticket that gives it the rule has to move its row. 69 probes on three fresh sites each, 13.6 s alone; the whole module, eleven tests, 50.2 s.

Two planted defects on this host (`~/research/outside/h361/mutants/two-planted-defects.patch`, never committed):

| planted | the table's tests | words |
| --- | --- | --- |
| a new arm `"session.peek" => self.handle_status_value(&request)` in the dispatch | `the_dispatch_names_no_method_without_a_probe` fails | `methods of the dispatch with no probe: ["session.peek"]` |
| `todo_state.set` binds by `management_binding` in place of `bound_session` | `the_doors_go_by_what_the_table_says` fails | `todo_state.set at another root: {"ok":true} ["cache_state", "field_scans", "scan_batches", "scan_domain_owners", "scan_owner_copies", "transform_session_roots"]` |

With both planted, the daemon's library suite as CI runs it (`cargo nextest run --profile ci -p daemon --all-features --locked --lib --no-fail-fast`): `4777 tests run: 4769 passed (2 slow), 8 failed, 19 skipped`. The eight are the table's two tests and six tests of the tree (`todo_state_set_on_a_root_without_the_sessions_lineage_sets_nothing` and five that send the session's methods as a set). All six come from the second defect: no test of the tree can catch the first, since none names the dispatch's methods as a set, and a new arm is sent by nobody.

**Limits.** The census drives the handler in process over a real memory store, with no Kernel store open (`store_starting`), so the 24 names of the Kernel family are sorted by their binding function and not by a run; the isolation target (`crates/daemon/tests/portable_isolation`) runs those. Capture is off in the site's configuration, so its five names answer `disabled` there; two sequences with capture on stand in `sequences.tsv`. The arms are read from the source's text: an arm by a constant that the reader does not know fails the test, and an arm in another form than a string or a constant at the head of a line would be passed over.

**What I would change.** Take the table and its two tests into the tree as they stand (they assert the default branch's behavior at `6bfd10abc`), and let each ticket that adds a method or gives a door the rule move its row. The further step, which I did not build: the plugins' road keys its session as the gateway's does, by a digest of the route's reader and the harness's session id, so that the 20 tables need no side table and no question. It has one thing to keep that the gateway does not have: a session that moved to another root is served there today by what its window shows, and a derived key would need the earlier key named, as a descent names its prior conversation.
