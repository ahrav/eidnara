# Fault map: use-outcome record

The repository has no campaign runtime. A marker here is a `sometimes`
precondition: a named deterministic test constructs the state and asserts it
before its verdict. Marker names are constant and appear only in this file;
the link between a marker and its test is the Observed column.

## Fault classes

| Fault class | Availability at the #1157 tip |
| --- | --- |
| Direct SQL against a closed or idle store (forbidden transitions, null `commit_seq`, out-of-vocabulary classes, citations) | available; `kernel_schema.rs`, `kernel_use_outcome.rs` |
| A citation committed between sweep selection and the retiring commit | available; the in-module hook `expire_use_outcomes_after_selection` in `crates/kernel/src/use_outcome.rs` |
| A family at another baseline | available; `crates/kernel/tests/fixtures/prior_kernel_baseline.sql` |
| Two disposition events in one commit | available by SQL and through the admission API |
| A CAS conflict inside a fold | available; the one-shot per-session attempt hook |
| A fault between the memory-store commit of a fold and the Kernel write | available; the per-handler `use_outcome_fault` injection, taken at the hand-off (`crates/daemon/src/lib.rs#record_use_outcome`) |
| A stop between the stores on `session.delete` | available; `stop_after_retirement` |
| A pass that commits lineage beside a `session.delete` | available; the held `capture_commit_gate`, and `before_session_sweep` ahead of the Memory Store's delete |
| An unlink of the collector that is refused, slowed or held | available; `crates/kernel/src/cas/mod.rs#on_storage_step_for_test` with `ArtifactStorageStep::Unlink` |
| A Kernel Starting or Unavailable at a read or write | available; the Kernel coordinator test states |
| A config reload between bind and a later pass or wrapup | available |

## Per-property required faults

| Record | Required faults and enabling state |
| --- | --- |
| `uo-served-rows-are-the-frozen-m0-rows-between-hard-folds` | A session with a HARD fold over a Canonical composition, then a Kernel commit that changes the visible rows, then a non-HARD pass. |
| `uo-composition-revision-digests-exactly-the-rendered-rows` | Snapshots that differ only in rows the renderer drops, bytes past the render cap, rows past the memory budget, the order of the `CURRENT_WORK` rows, the presence and order of the `NAMED_FILES` rows, the last-change clause of a `NAMED_FILES` line, the input order of two rows of one id in two categories, or the presence, wording, and order of the `ALSO_IN_MEMORY` and the `CHANGED_SINCE_STATED` lines. |
| `uo-composition-freeze-persists-at-every-hard-fold-site` | A HARD fold on each engine, a pressure refold on the folding engine, and a CAS conflict inside one pass. |
| `uo-subagent-pass-serves-no-composition-under-eidnara-folds` (invalidated) | Exercise a first kept folding-subagent pass with and without deliverable rows, then withdraw a rule of a stored block; keep the native-authority control. |
| `uo-known-as-of-is-the-tip-bound-read-sequence` | A Canonical read with a concurrent Kernel commit. |
| `uo-memory-disabled-route-takes-no-canonical-read` | A route bound with `/memory/enabled: false`. |
| `uo-consent-gate-source-is-the-route-frozen-config` | A route bound with memory on, then a reload that turns it off (and the reverse), then a pass and a wrapup; an archive of its project ahead of a pass, and the restore. |
| `uo-disputed-decision-is-hidden-on-auto-inject-and-labeled-on-explicit-search` | A decision admitted, then a committed `mark_disputed` on it. |
| `uo-admission-reads-require-a-non-null-commit-seq` | A row whose `commit_seq` is nulled by direct SQL. |
| `uo-disposition-events-append-rows-and-newest-by-commit-seq-wins` | A `mark_stale` and a `mark_disputed` committed together. |
| `uo-capture-expiry-retires-at-most-a-page-per-call-under-reserved-receipts` | More than 64 expired captures; a MemoryReviewer hold acquired between selection and commit. |
| `uo-expiry-keeps-pinned-and-cited-evidence` | An expired capture cited by a live observation; one pinned by a live MemoryReviewer hold; one that a live source hold and a live backup's pin name. |
| `uo-session-delete-retires-kernel-sources-before-memory-rows-under-the-capture-gate` | A session with captured sources, a tool call of it that ran again, and one capture that a live memory cites; the `stop_after_retirement` hook. For the waiting messages: a typed one, one with a prepared answer, one behind a failed reading, one that a claim holds, one whose memory the Kernel has committed, one of another session of the project and harness, and a refused note and a refused sweep of the queue. For the lineage: a first pass of another project, and one of another person, that begins while the delete waits for the gate or is between its two stores. For the hand-over: a registered consumer that has passed the descriptors, an unlink that is refused, slowed or held, and a bound route of another session. For the maintenance pass: a page committed with no hand-over, a consumer that lags, a search projection's hold that a rebuild ends, a pin and a lease that the time of a pass ends, a fence that another opener raised, and a shard that cannot be read. |
| `uo-route-teardown-purges-process-state-but-deletes-no-durable-row` | A route closed without `session.delete` after a HARD fold. |
| `uo-per-session-pass-timestamps-die-with-the-session` | A session with committed passes, then `session.delete`. |
| `uo-kernel-opens-only-at-the-compiled-baseline-identity` | A family at another baseline, with a valid marker naming that baseline. |
| `uo-activation-gate-closes-on-kernel-baseline-or-incarnation-change` | An activation record written before the rotation. |
| `uo-sensitive-class-denies-remote-and-unknown-egress-is-local-only` | A sensitive row presented to the rule; an out-of-vocabulary egress string by SQL. |
| `uo-status-counters-are-closed-vocabulary-exact-integers-with-unavailable-not-zero` | A `memory_reviewer` block in a non-ready state with zero counters. |
| `uo-review-reads-authorize-by-bearer-and-project-binding-not-owner` | An observational route and an ordinary route bound to one project. |
| `uo-p-baseline-rotation-refuses-previous-family-untouched` | A fixture database at the `a0e3f2993` digest (`13437d62f69c77d1f5bdad72195473d1f409c2647efecdcac660554e5c1db07b`) opened by this binary. |
| `uo-p-served-set-and-identity-never-rewritten` | Direct SQL for each forbidden transition, including REPLACE. |
| `uo-p-classification-sensitive-local-only-no-remote-egress` | Inserts with `normal` and `remote_allowed`; a serve through the envelope. |
| `uo-p-disputed-after-serve-from-committed-events-only` | A serve at n; dispositions at n + k, at n, and before n; a null row and another lineage by SQL. |
| `uo-p-sweep-retires-only-expired-uncited-rows` | An expired record; an expired cited record; 70 expired records; a citation inserted after selection. |
| `uo-p-record-survives-session-delete` | A session with records, then a delete (Kernel arm: direct SQL deletes). |
| `uo-p-served-set-once-per-session-revision` | Two HARD folds with no Kernel change between; a CAS retry. |
| `uo-p-served-ids-equal-frozen-composition` | A read trimmed by the token budget; a CAS retry. |
| `uo-p-no-row-when-memory-disabled` | A route bound with `/memory/enabled: false`, then HARD folds on both engines. |
| `uo-p-no-row-for-withheld-composition` | A Kernel starting or a refused tip or visible-row read at read time, then a HARD fold. |
| `uo-p-producer-matches-request-subagent-flag` | A child and a primary on each engine with available, nonempty reads and committed freezes. |
| `uo-p-deleted-at-iff-session-delete-kernel-step` | A delete with the Kernel available; one with it starting; a route close without delete. |
| `uo-p-last-transform-at-monotone-per-committing-pass` | A committing then a non-committing pass; a Kernel unavailable at the write. |
| `uo-p-counts-exact-and-unavailable-not-zero` | A Kernel starting; one decision served to two sessions with one later dispute; a served decision asked for on a route whose memory is off. |

## Coverage markers

| Marker | Enabling state (assert before the check) | Owner | Observed | Records |
| --- | --- | --- | --- | --- |
| `uo_hard_fold_after_disposition_commit` | A disposition commit lands between a HARD fold and the next pass | #1155 | `crates/daemon/src/use_outcome_writer_tests.rs#a_dispute_between_folds_records_the_next_served_set_without_it`: the first pass is asserted `HARD`, then a `mark_disputed` commits before the next pass | `uo-served-rows-are-the-frozen-m0-rows-between-hard-folds`, `uo-p-served-ids-equal-frozen-composition` |
| `uo_same_revision_at_later_known_as_of` | A HARD fold at an equal served set reads at a later `known_as_of` | #1155 | `crates/daemon/src/use_outcome_writer_tests.rs#an_equal_served_set_at_a_later_known_as_of_replays`: the fixture seeds one memory and the commit between the folds adds a domain alone, so the served set is equal; the later fold's `known_as_of` is asserted greater and its composition revision equal to the first fold's before the replay is checked | `uo-p-served-set-once-per-session-revision` |
| `uo_withheld_then_available_same_rows` | A withheld read followed by an Available read of the same rows | #1155 | partial - `crates/daemon/src/use_outcome_writer_tests.rs#a_withheld_read_then_an_available_read_of_the_same_rows_records_once`: the withheld pass runs with the Kernel unopened, the Kernel then opens and `mem-a` is seeded, and the Available pass records once; the two reads see different backing rows, so the equal-rows arm is not constructed | `uo-p-no-row-for-withheld-composition` |
| `uo_pressure_refold_froze_composition` | A pressure refold on the folding engine assigns a composition | #1155 | `crates/daemon/src/transform.rs#a_pressure_refold_reports_its_frozen_composition`: `materialize_reason` is asserted `pressure_refold`, and the reloaded `meta.project_memory` equals the pinned read's composition | `uo-composition-freeze-persists-at-every-hard-fold-site` |
| `uo_subagent_pass_under_native_authority_served_m0` | A subagent pass under native authority is served an m0 composition | #1155 | `crates/daemon/src/use_outcome_writer_tests.rs#the_session_role_follows_the_pass_subagent_flag_on_each_engine`, native arm | `uo-p-producer-matches-request-subagent-flag` |
| `uo_subagent_pass_under_eidnara_folds_planned_soft_or_defer` | The store keeps the first `eidnara_folds` subagent pass with deliverable memory | #1155, restated at D83 | `crates/daemon/src/use_outcome_writer_tests.rs#the_session_role_follows_the_pass_subagent_flag_on_each_engine`, folding arm: it asserts not `HARD`, canonical composition, `<project-memory>`, and a single stored `subagent` role | `uo-p-producer-matches-request-subagent-flag`; replaces the invalidated no-composition assertion |
| `uo_cas_retry_with_same_pinned_read` | A CAS conflict re-runs the fold attempt with the same pinned read | #1155 | `a_discarded_attempt_leaves_no_serve_and_the_retry_records_one` (`crates/daemon/src/use_outcome_writer_tests.rs:343`): the rival commit is asserted to have run while no composition was stored, no write slot was held, and no write was counted, so the discarded attempt handed off nothing before its CAS; the record's ids, `served_commit_seq`, and revision are compared with the retry's persisted composition | `uo-p-served-set-once-per-session-revision`, `uo-composition-freeze-persists-at-every-hard-fold-site` |
| `uo_wrapup_fired_under_reloaded_config` | A wrapup fires after a config reload changed `memory.enabled` | #1155 | partial - `crates/daemon/src/use_outcome_writer_tests.rs#a_wrapup_under_a_config_that_differs_from_the_binding_records_no_serve`: the route is bound under a config that differs from the live one, so the wrapup's read diverges from the frozen binding; a reload after binding is not performed | `uo-consent-gate-source-is-the-route-frozen-config` |
| `uo_two_disposition_events_one_commit` | Two qualifying disposition events share one commit | #1154 | `disputed_after_serve_counts_only_later_committed_disputes_on_the_same_lineage` (`crates/kernel/tests/kernel_use_outcome.rs:401`): rows `a8` and `a9` share the `after` commit; the test asserts both rows share that sequence before it reads the flag | `uo-p-disputed-after-serve-from-committed-events-only`, `uo-disposition-events-append-rows-and-newest-by-commit-seq-wins` |
| `uo_expiry_page_full` | More expired uncited records than one page holds | #1154 | `an_expiry_backlog_drains_one_page_per_call` (`crates/kernel/tests/kernel_use_outcome.rs:631`): 70 eligible records against a page of 64, asserted before the first sweep | `uo-p-sweep-retires-only-expired-uncited-rows` |
| `uo_expiry_retained_cited_row` | An expired record with a committed citation whose subject is live | #1154 | `an_expired_record_cited_by_a_live_report_is_retained` (`crates/kernel/tests/kernel_use_outcome.rs:701`): record `s1` is expired and cited by a committed row whose subject is live, asserted before the sweep | `uo-p-sweep-retires-only-expired-uncited-rows` |
| `uo_delete_stopped_between_stores` | `session.delete` stops after its Kernel step and before the memory delete | #1156 | `a_delete_marks_the_records_before_the_memory_rows_go_and_a_retry_keeps_the_first_time` (`crates/daemon/src/use_outcome_lifecycle_tests.rs:41`): the stopped delete is asserted `injected_stop` with the records marked and the memory rows present | `uo-p-deleted-at-iff-session-delete-kernel-step`, `uo-p-record-survives-session-delete` |
| `uo_route_torn_down_after_hard` | A route is torn down after a HARD fold without `session.delete` | #1156 | `a_route_torn_down_after_a_hard_fold_leaves_its_records_live` (`crates/daemon/src/use_outcome_lifecycle_tests.rs#a_route_torn_down_after_a_hard_fold_leaves_its_records_live`): the HARD fold and its record are asserted before the teardown | `uo-route-teardown-purges-process-state-but-deletes-no-durable-row` |
| `uo_status_block_non_ready_with_counters_present` | A non-ready status block carries counter values | #1157 | `a store that is not ready reports every counter unavailable, even present zeros` (`packages/cli/src/commands/review.test.ts:966`): the block carries zero counters in a non-ready state before the rendering is checked | `uo-status-counters-are-closed-vocabulary-exact-integers-with-unavailable-not-zero` |
| `uo_observational_route_read_review_outcome` | An observational `cli` route reads the use-outcome counts | #1157 | `review_use_outcome_counts_serves_and_later_disputes_of_one_decision` (`crates/daemon/tests/memory_reviewer_wire.rs:686`): a route bound with harness `cli` reads the counts | `uo-review-reads-authorize-by-bearer-and-project-binding-not-owner` |

## Leverage ranking

1. Direct SQL against the trigger and CHECK floor: one connection proves every
   immutability and classification obligation at once
   (`uo-p-served-set-and-identity-never-rewritten`,
   `uo-p-classification-sensitive-local-only-no-remote-egress`).
2. The Kernel store API with rows inserted by SQL: proves the dispute join and
   the sweep, including the cited-row exception, before any production writer
   exists.
3. The previous-baseline fixture: one open proves the rotation.
4. Daemon route tests with real stores (#1155, #1156): the write and lifecycle
   obligations; the post-commit fault hook is the one new seam.
5. The CLI contract test (#1157): the exact-integer boundary.
