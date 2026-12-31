# A record as it could stand (outside seat h442; proposed, in no catalog)

The finding `requests/OUTSIDE-use-no-record-of-who-wrote-a-text.md` says that no record of `docs/properties/` states
the second half of O5.3. This is one record for the daemon's side in the schema of `docs/properties/METHOD.md`, written
from what the seat read and ran at `a90cd67be2d2ec8029f524eb1fc65c46e6cacf3f`. It stands outside the catalogs: which
part takes it is the owner's to say, and `METHOD.md` asks for an evidence file beside a record, which this sketch folds
into its "Confidence" line.

### capture-admits-a-text-under-the-class-of-who-wrote-it

Type: safety
Reachability: default-production - `crates/daemon/src/harness_sources.rs#admission_rule` gives the class of every unit that `SourcePublisher::publish` and `publish_within` admit; it has one caller
Status: active
Exercised: yes - a change of the rule that admits a tool's string as `(ExplicitUser, UserExplicit)` failed 3 tests of the package, and one that drops the arm for a message nobody typed failed 26 (seat h442, 31 December 2026, `cargo nextest run --profile ci --locked -p daemon`, 8,156 tests)
Guarantee: A text that capture publishes is admitted under the class of who wrote it: a tool's string as `(TrustedToolResult, ToolUntrustedOutput)`, a commit message or a repository document as `(UntrustedRepoText, RepoUntrustedText)`, a user's message as `(ExplicitUser, UserExplicit)` only where no record of its adapter says that nobody typed it, and such a message as `(UntrustedRepoText, RepoUntrustedText)`.
Check: `always` - for every admitted unit, the stored pair `(source_class, taint_class)` is the one the rule gives for the unit's occurrence class, role and `not_typed`; no unit of the class `RawToolSpans` and no `Messages` unit with `not_typed` is stored as `(ExplicitUser, UserExplicit)`. `always`, since the rule is evaluated at every publication and a single wrong admission stays in the store
Fault/timing angle: none
Required faults and enabling state: one session that holds a typed user message, a tool result, and a user message whose row carries `"userTyped": false` (Pi) or whose part carries the record `false` under `eidnara-typed` (OpenCode)
Confidence: medium - read `admission_rule` and its caller in `crates/daemon/src/harness_sources.rs`, and `crates/daemon/src/harness_sources.rs#pi_not_typed`; ran the two changes named under "Exercised" and read each failing assertion. Not read: how a canonical class inherits its decision's classes, and every reader of the stored class
Existing check: `crates/daemon/tests/harness_sources.rs#mixed_sessions_create_pending_only_for_message_text` (the pair of each unit of a mixed session); `crates/daemon/tests/harness_sources.rs#a_marked_unit_published_before_the_record_replays_with_its_class`; `crates/daemon/src/source_capture_tests.rs#an_opencode_window_publishes_its_native_sources_once_and_replays_after_memo_loss`; `crates/daemon/src/source_capture_tests.rs#a_pi_rows_record_decides_a_new_units_class_and_not_the_rest_of_the_response`; `crates/daemon/src/memory_reviewer_switch_tests.rs#a_commands_body_neither_replaces_a_statement_nor_reads_as_the_users`; `crates/daemon/src/memory_reviewer_switch_tests.rs#a_note_is_reviewed_on_a_tool_result_that_ended_after_it` (unaudited)
Impact: a tool's output or the body of a command enters the store with the standing of the user's own words, and every later reader of the class takes it for what the user said
Open questions:
- Which part takes the record: `cited-capture-anchors`, which cites `harness_sources.rs` already, or `daemon/interpretation-layer` (needs human input)
- The plugins' side (the mark on a Pi row in `packages/pi-plugin/src/transform/pi-transform.ts#entryRow`, the record on an OpenCode part in `packages/opencode-plugin/src/shared/memory-capture.ts`) wants a record of its own, with the tests of the seat's table as its existing checks
