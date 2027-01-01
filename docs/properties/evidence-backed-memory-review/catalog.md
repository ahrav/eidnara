# Evidence-backed memory review: catalog

Method: `../METHOD.md`. Records were verified against the daemon and kernel
crates at the change that introduced `resolve_descriptor` and `proposal_target`
in `crates/daemon/src/memory_reviewer/coordinator.rs`. References name functions and
tests rather than line numbers.

## Scope

The MemoryReviewer review path from production selection through the coordinator,
broker, settlement, Memory Store ledger, Kernel holds, and the protocol 3
review reads, plus the packaged review commands that consume them. This part
holds records only for slugs whose ticket has landed; the index lists every
slug the specification assigns.

## Reachability classes

- `default-production`: reached by the daemon's worker, scheduler, or routed
  request with no configuration beyond an open activation gate.
- `explicit-config-only`: reached only when an operator opens a gate or
  constant that ships closed.
- `test-only`: constructed only by a test.

## Index

Every slug the seven residual tickets own, plus the semantic-evidence slug #592 and the application slugs #597 make executable. Slugs the specification assigns to other owners are not indexed here.

| Slug | Ticket | Record |
| --- | --- | --- |
| `production-classes-reach-policy-eligible-proposal` | #725 | yes |
| `canonical-resolution-refuses-changed-owner-and-target` | #725 | yes |
| `private-result-transfer-preserves-queue-expiry` | #726 | yes |
| `receipt-selection-fences-private-generation-results` | #727 | yes |
| `durable-private-result-recovers-without-model-refire` | #727 | yes |
| `unknown-dispatch-does-not-authorize-resend` | #727 | yes |
| `uncited-owner-lineage-remains-read-authority` | #727 | yes |
| `observer-route-does-not-change-background-rosters` | #728 | yes |
| `status-sanitizer-preserves-inclusive-integer-domain` | #729 | yes |
| `completed-outcome-pages-have-live-keyset-semantics` | #730 | yes |
| `shared-path-fixture-reaches-selected-readable-proposal` | #730 | yes |
| `reference-only-cli-outcomes-preserve-meaning` | #730 | yes |
| `review-cli-owns-one-replay-free-connection` | #730 | yes |
| `review-cli-validates-byte-exact-inert-payloads` | #730 | yes |
| `review-cli-preserves-shared-kernel-refusal-shapes` | #730 | yes |
| `status-freshness-never-defaults-unknown-to-zero` | #730 | yes |
| `status-counts-preserve-overlapping-ledger-populations` | #730 | yes |
| `provider-response-budget-is-cumulative-per-job` | #731 | yes |
| `attempt-ledger-preserves-cross-generation-ceilings` | #731 | yes |
| `guarded-request-handoff-precedes-network-polling` | #731 | yes |
| `material-claims-require-exact-cited-byte-support` | #592 | yes |
| `future-acceptance-co-commits-exact-target-and-replay` | #597 | yes |
| `future-correction-keeps-kernel-maturity-and-retrieval` | #597 | yes |
| `future-acceptance-needs-version-and-evidence-gates` | #597 | yes |

## Records

### production-classes-reach-policy-eligible-proposal

Type: reachability
Reachability: explicit-config-only
Status: active
Exercised: partial - the fixture witness `fixture_canonical_and_promoted_forms_reach_readable_proposals_targeting_their_decision` exercises every step of the path with test-supplied provenance; no Remote-eligible representation of a canonical or promoted artifact exists, so no run over a production class can reach a selected proposal, and `PRODUCTION_SELECTION_OPEN` is `false`
Guarantee: When production selection is open, a job over `canonical_claims` or `promoted_memory` reaches a receipt-selected, readable, non-abstaining proposal only through a genuinely eligible originating decision under existing policy, with the request ledger, disclosed bytes, and selected receipt inspectable.
Check: `sometimes` - a campaign with production selection open must produce at least one completed receipt whose selected proposal targets a decision reached through `ReferenceExpectation::CanonicalSource`; the situation, not the branch, is what matters, and it cannot occur while the gate is closed
Fault/timing angle: none
Required faults and enabling state: `PRODUCTION_SELECTION_OPEN` set `true`; an owner-approved Remote-eligible decision representation; an open activation gate; a live scoped decision with a canonical descriptor whose artifact egress is `Allowed` for `ArtifactDestination::Remote`
Confidence: high - [evidence](evidence/production-classes-reach-policy-eligible-proposal.md). Verified that `resolve_descriptor` returns `CanonicalSource` for both production classes instead of refusing them as `Unsupported`; that over the descriptors the production claim materializer publishes, the production selector with no class override admits none because each artifact is `SensitiveRemote` for the Remote destination while the descriptor is permitted to a local reader, and the production worker settles a forced job over each `owner_sensitive` with no attempt row, no connection, a `not_selected` read, and no Kernel commit; that the Remote broker refuses both classes with `PolicyBlocked` and zero disclosed bytes; and that fixture-provenance canonical and promoted forms reach selected, readable proposals targeting their decision through the same selector, enqueue, and worker
Existing check: `crates/daemon/tests/memory_reviewer_broker.rs::canonical_and_promoted_descriptors_resolve_to_their_originating_decision_and_target_it` covers resolution; `a_resolved_canonical_or_promoted_subject_still_refuses_the_remote_destination` covers the Remote refusal; `crates/daemon/tests/memory_reviewer_worker.rs::production_classes_are_refused_the_remote_model_at_selection_and_in_the_coordinator` covers the production refusal at selection and in the coordinator; `fixture_canonical_and_promoted_forms_reach_readable_proposals_targeting_their_decision` covers the fixture positive path; `crates/daemon/tests/memory_reviewer_selection.rs::the_production_classes_are_walked_in_order_and_a_cursor_resumes_in_the_second_class` covers the class order; `crates/daemon/src/lib.rs::memory_reviewer_review_selection_is_not_scheduled_while_production_selection_is_closed` covers the scheduler gate
Impact: A positive result claimed without this witness would report scripted Git-only coverage as production eligibility
Open questions:
- Which decision bytes may reach the Remote destination, and which Kernel-owned proof binds them to the decision's id, revision, and scope: the owner's current choice is none, so the witness is not constructed while that choice stands

### canonical-resolution-refuses-changed-owner-and-target

Type: safety
Reachability: explicit-config-only - the only production producer of a `ReviewTarget::Memory` job over `canonical_claims` or `promoted_memory` is the selection walk in `crates/daemon/src/memory_reviewer/selection.rs`, which `SchedulerBridge::scheduled_projects` schedules only while `PRODUCTION_SELECTION_OPEN` is `true`; the History Summarizer produces staged subjects
Status: active
Exercised: yes - `crates/daemon/tests/memory_reviewer_broker.rs` constructs a superseded owner, a retired owner, a never-registered owner, a stale descriptor revision, a stale bound decision revision, an owner that is not a decision, an owner scoped to another project, a missing or empty leading identity field, a tightened artifact class, a deleted artifact, and the Remote destination
Guarantee: A proposal over a canonical or promoted descriptor names the originating decision's exact object id, source revision, snapshot, and last-change commit token, never the descriptor; an owner that is missing, retired, superseded, re-revised, wrong-kind, or out-of-scope when the subject is read refuses before any byte is disclosed, as do a malformed identity, a tightened artifact class, and a deleted artifact; an owner that moves after disclosure refuses at target binding, so no proposal is bound to it; and descriptor identity cannot redirect the target.
Check: `always` - every `ProposalTarget::Memory` produced from a `CanonicalSource` subject has `object_id == originating_decision_id` and `source_revision == decision_source_revision`; `resolve_descriptor` refuses an absent (`NotFound`) or invalidated (`OriginRevoked`) decision and otherwise binds the live registry row, whatever its kind; `proposal_target` refuses an invalidated decision (`OriginRevoked`) and a row that is not a decision or is at another revision (`ExpectationChanged`); the broker's `judge_canonical_source` refuses a wrong-kind or out-of-scope owner (`Scope`) and a stale revision (`ExpectationChanged`) before any byte is read; `resolve_descriptor` refuses a missing or empty leading identity field (`Unsupported`); a tightened artifact class refuses the read on every destination (`PolicyBlocked`, zero bytes); deleted evidence refuses the execution hold (`UnavailableEvidence`), which the coordinator takes before any read; asserted on every evaluation because the target is the mutation token a later application compares against
Fault/timing angle: the decision changes between resolution and proposal binding; bytes disclosed before the change stay disclosed and the refusal lands at binding
Required faults and enabling state: `correct_decision` superseding the bound decision after `resolve_descriptor`; a descriptor whose identity names an unregistered decision; a bound expectation whose `decision_source_revision` disagrees with the live row; a stale descriptor revision; a descriptor whose owner is an evidence object; a descriptor whose owner is a decision in another project's scope; a stored identity whose leading field is missing or empty; the same bytes ingested again under a `Secret` assertion after resolution, for the project that holds the descriptor's evidence or for none; the descriptor's evidence deleted after resolution
Confidence: high - [evidence](evidence/canonical-resolution-refuses-changed-owner-and-target.md). Verified each refusal code, that two descriptors of one decision produce one equal target whose commit token is the decision's last change rather than its creation, and that resolution and binding leave the tracked registry rows equal
Existing check: `crates/daemon/tests/memory_reviewer_broker.rs::canonical_and_promoted_descriptors_resolve_to_their_originating_decision_and_target_it`, `a_moved_missing_stale_or_wrong_kind_owner_refuses_the_subject_and_the_target`, `canonical_and_promoted_forms_share_an_origin_and_a_revoked_decision_revokes_both`, `a_canonical_owner_must_be_a_live_decision`, `a_missing_or_empty_decision_identity_is_unsupported`, `a_class_tightened_after_resolution_refuses_every_destination`, `a_deleted_artifact_refuses_the_execution_hold`
Impact: A proposal bound to the descriptor or to a moved decision would carry a mutation token that a later application could apply to the wrong object or revision
Open questions: None.

### private-result-transfer-preserves-queue-expiry

Type: safety
Reachability: default-production - the transfer runs inside `Settlement::settle` (`crates/daemon/src/memory_reviewer/settlement.rs::transfer_retention`), which the coordinator calls at the end of every run the production worker starts; `crates/daemon/src/lib.rs` spawns `memory_reviewer::worker::run` once the Kernel is ready and the worker claims Ready jobs from both producers while the activation gate is open and the project's open routes let it, as `docs/host-wire-protocol.md`, 7.2, says of the memory reviewer's calls, independent of `PRODUCTION_SELECTION_OPEN`. The sweep and the reconciler run in `memory_reviewer::lifecycle::run`, spawned by `crates/daemon/src/lib.rs` as soon as the Memory Store is installed, with no gate. The selected read is the routed `review.read` request (`crates/daemon/src/memory_reviewer/wire.rs::handle_review_read`), dispatched from `crates/daemon/src/lib.rs` for any bound route whose memories authority is MODULE
Status: active
Exercised: yes - `crates/kernel/tests/kernel_memory_reviewer_holds.rs` transfers a hold and reads the row live and as selected on either side of the queue deadline; `crates/daemon/tests/memory_reviewer_settlement.rs` closes an in-progress receipt by sweep after transfer, lists and reads it, reconciles the hold, fences a late completion, sweeps inside the settlement window, orphans a losing generation's hold through takeover, and refuses a selected row whose owner or class changed; `crates/memory-store/tests/memory_reviewer_ledger.rs` closes a receipt at a queue deadline earlier than its run deadline and scopes the selection question
Guarantee: A private Kernel result not selected by a completed receipt remains subject to the job's original queue deadline after execution-to-review hold transfer: the candidate and run rows keep that deadline, a live read past it refuses `Expired`, the public read answers `not_selected`, and the sweep closes the receipt at the earlier of run and queue deadlines. A result selected before the queue deadline is read against its selection time and stays readable only while its review hold is live and its inputs pass policy. Selection, rejection, cancellation, expiry, and reconciliation never move a deadline or publish an unselected row.
Check: `always` - after `transfer_execution_to_review`, `candidates.lease_expires_at` and `extraction_runs.lease_expires_at` equal the job's `queue_deadline_ms`; `read_selected_review_input` refuses when `selected_at >= deadline`; `read_selected_proposal` succeeds only for a `complete` receipt whose `completed_at_ms` precedes the deadline and whose hold is live; asserted on every evaluation because a moved deadline would let an unselected result outlive its queue
Fault/timing angle: crash after the Kernel envelope committed and before the Memory Store completion; sweep and selection racing at the deadline; a run deadline later than the queue deadline
Required faults and enabling state: a sealed proposal row and transferred hold with no completed receipt; the sweep at the run deadline or the queue deadline, whichever is earlier; a late completion under the original claim after the terminal
Confidence: high - [evidence](evidence/private-result-transfer-preserves-queue-expiry.md). Verified the removed deadline promotion, the new selected-read predicate, the ledger's completion fence on the queue deadline, and the reconciler's release of an orphaned hold
Existing check: `crates/kernel/tests/kernel_memory_reviewer_holds.rs::review_transfer_acquires_before_releasing_and_moves_only_live_memory_reviewer_references`; `crates/daemon/tests/memory_reviewer_settlement.rs::an_unselected_transferred_result_expires_with_its_queue_and_its_hold_is_reconciled`, `a_completed_receipt_selects_the_staged_proposal_and_reads_pass_the_kernel`, `kernel_results_stay_private_until_the_receipt_selects_them`, `the_reconciler_releases_a_losing_generations_hold_and_keeps_the_winners`, `a_sweep_inside_the_settlement_window_fences_the_selection_and_releases_the_hold`, `a_selected_row_whose_owner_or_class_changed_refuses_the_read`; `crates/memory-store/tests/memory_reviewer_ledger.rs::the_sweep_closes_an_in_progress_receipt_at_the_queue_deadline_before_its_run_deadline`, `an_attempt_never_outlives_the_job_queue_deadline`, `a_selected_result_answers_only_for_its_project_digest_and_generation`
Impact: An unselected result would stay readable by identity, and its evidence held, for up to seven days past the queue that admitted it
Open questions:
- Whether the capture `retain_until` promotion at transfer should also stay at the queue deadline for an unselected result; the retention floor is a resource bound, not a visibility path, and is left in place (needs human input)

### receipt-selection-fences-private-generation-results

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/daemon/tests/memory_reviewer_settlement.rs` stages a generation-1 result, takes the receipt over at generation 2, and adopts and reads under generation 2
Guarantee: A Kernel result stays private to its generation: only the completed receipt of the same generation selects it, a successor generation adopts only a result at its own provisional identity, and the losing generation's row stays sealed, unpublished, and unreadable through the receipt.
Check: `always` - `adopt` and `read_selected_proposal` derive the candidate id from `(causal_identity, receipt.generation)` and refuse any other row; asserted on every evaluation because a row at another generation is another run's result
Fault/timing angle: takeover between a run's Kernel envelope and its Memory Store completion
Required faults and enabling state: a sealed row and transferred hold at generation 1; `take_over_memory_reviewer_receipt` to generation 2; an adopt at generation 2
Confidence: high - [evidence](evidence/receipt-selection-fences-private-generation-results.md). Verified the provisional identity derivation on both the adopt and the read paths and the takeover test's outcomes
Existing check: `crates/daemon/tests/memory_reviewer_settlement.rs::a_resumed_claim_adopts_the_durable_result_without_the_broker_or_a_new_request` (second half), `a_takeover_fences_the_losing_generation_and_selects_only_its_own_result`, `the_reconciler_releases_a_losing_generations_hold_and_keeps_the_winners`
Impact: A successor could publish a result whose lineage and marker belong to a fenced generation
Open questions: None.

### durable-private-result-recovers-without-model-refire

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/daemon/tests/memory_reviewer_settlement.rs` drops the run's broker and adopts under a fresh one with no aliases and no execution hold; `crates/daemon/tests/memory_reviewer_coordinator.rs` runs a resumed generation against a live peer that receives nothing
Guarantee: A valid same-generation claim that finds a sealed result adopts it from the row's dependency record alone, publishing the byte-identical reference with zero model requests; a record that fails revalidation or is absent refuses without content, without a request, and without rewriting the row.
Check: `always` - `Settlement::adopt` never reaches the disclosure path; the coordinator returns from `adopt` before `open`; asserted on every resumed run because a compensating request is the failure this record forbids
Fault/timing angle: process loss after the Kernel envelope and before the Memory Store completion; process loss after the completed marker and before staging
Required faults and enabling state: a completed marker at the generation; a sealed row with a record, or no row; a fresh broker under the transferred review hold or under an execution hold covering nothing; a retired member, an edited record, and a record removed from the witness
Confidence: high - [evidence](evidence/durable-private-result-recovers-without-model-refire.md). Verified the record's contents after staging, the adopt outcomes for each fault, and the zero-connection assertion at the coordinator
Existing check: `crates/daemon/tests/memory_reviewer_settlement.rs::a_resumed_claim_adopts_the_durable_result_without_the_broker_or_a_new_request`, `a_result_sealed_before_its_transfer_is_adopted_under_an_empty_execution_hold`, `a_durable_result_whose_lineage_moved_or_lacks_a_record_is_not_adopted`, `a_proposal_without_a_completed_marker_at_its_generation_is_not_staged`; `crates/daemon/tests/memory_reviewer_coordinator.rs::a_resumed_generation_adopts_the_result_a_lost_run_sealed_without_a_send`, `a_resumed_generation_with_a_cancelled_marker_completes_unknown_without_a_send`; `crates/kernel/tests/kernel_review_staging.rs::schema_illegal_proposals_are_refused_at_decode`; `crates/context-core/src/memory_reviewer_policy_union.rs::decoding_accepts_only_bytes_that_re_encode_to_themselves_and_their_digest`
Impact: A restart would spend a second physical request and a second attempt for a result the store already holds, or publish a result nothing revalidated
Open questions: None.

### unknown-dispatch-does-not-authorize-resend

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/daemon/tests/memory_reviewer_coordinator.rs` plants an unterminated marker, a cancelled marker, and a `not_dispatched` marker before a run against a live peer
Guarantee: A marker at the run's generation other than a proven `not_dispatched`, or an unterminated or `unknown` marker at any generation, ends the resumed run without a request: the receipt completes `unknown` when no sealed row exists, and adopts or abstains on the row when one does. Only `not_dispatched` markers, or none, admit a newly charged attempt, under the original identity, deadlines, and remaining count.
Check: `always` - `resumes_dispatched_work` is evaluated in `prepare` before subject resolution and hold growth; a `true` result skips both and routes to `adopt`; asserted on every run start
Fault/timing angle: crash between marker commit and terminal write; cancellation mid-attempt; a lapsed recheck after commit
Required faults and enabling state: `dispatch_memory_reviewer_attempt` with no terminal; a cancelled first run; a recheck clock past the attempt deadline
Confidence: high - [evidence](evidence/unknown-dispatch-does-not-authorize-resend.md). Verified the three marker classes at the coordinator with connection counts and attempt counts
Existing check: `crates/daemon/tests/memory_reviewer_coordinator.rs::an_unknown_attempt_outcome_completes_unknown_and_cancellation_joins_the_attempt`, `a_resumed_generation_with_a_cancelled_marker_completes_unknown_without_a_send`, `a_not_dispatched_marker_alone_lets_the_run_proceed_with_a_new_attempt`, `a_takeover_past_an_unterminated_marker_completes_unknown_without_a_send`
Impact: A lost answer would be retried with a fresh physical request, exceeding the attempt and byte ceilings the marker already charged
Open questions:
- Whether a `failed` or `cancelled` marker with no sealed row should complete the receipt as `unknown` or under its own terminal; the ledger's sweep maps a cancelled receipt to `cancelled`, while the resumed run maps every non-`not_dispatched` marker to `unknown` (needs human input)

### uncited-owner-lineage-remains-read-authority

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/daemon/tests/memory_reviewer_settlement.rs` retires an uncited source after selection and reads; a fabricated canonical member is refused on read
Guarantee: The selected read revalidates every persisted union member, cited or not, including each canonical member's originating decision and owner revision, and refuses the proposal when any no longer stands, while the receipt continues to select it.
Check: `always` - `read_selected_proposal` calls `dependencies::revalidate` under the review hold for a local reader and maps its verdict to `dependency_refused`; asserted on every read
Fault/timing angle: a source retired or a decision re-revised between selection and read
Required faults and enabling state: a selected proposal over two disclosed sources with one uncited; `retire_observation` on the uncited one
Confidence: high - [evidence](evidence/uncited-owner-lineage-remains-read-authority.md). Verified the refusal after retiring an uncited member, the fabricated-member refusal, and that the receipt is unchanged by a refused read
Existing check: `crates/daemon/tests/memory_reviewer_settlement.rs::a_selected_read_refuses_when_an_uncited_member_no_longer_stands`, `the_staged_dependencies_are_the_brokers_union_including_uncited_inputs_and_ancestry`, `revoked_or_uncited_dependencies_abstain_and_conflicting_content_is_refused`
Impact: A proposal whose uncited context was retired or whose canonical owner moved would still be served as a supported proposal
Open questions: None.

### observer-route-does-not-change-background-rosters

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/daemon/src/lib.rs` tests bind an observer alone on a dormant MODULE project, beside a live scheduled harness, and on a second root, and read the worker, scheduler, and roster views after every open and close in both close orders; `crates/daemon/tests/memory_reviewer_worker.rs` runs a pass over a hand-built empty view against a Ready Sensitive job, so observer to `module_projects` to worker pass is composed from the two tests rather than driven end to end; `crates/daemon/tests/memory_reviewer_wire.rs` reads through a `cli` route
Guarantee: A binding whose harness is `cli` is removed from the participating view before newest-per-root selection, so the MemoryReviewer worker's projects, the scheduler's roots, harnesses, and schedules, and the search maintenance roster are identical whether or not the observer is open; route-local authorization and project lookup for the observer's own route are unchanged.
Check: `always` - `RouteBindings::participating` and `RouteBindings::model_callers` each leave the observational bindings out, and each view goes through one of them: `bound_projects` through `latest_per_root`, `scheduled_projects` through `latest_callers`, `binding_for_root` through `latest_for_root`, and `module_projects` through `latest_per_root` and `review_roots`, for which no observational binding is kept; asserted by the view equality before and after each observer open and close
Fault/timing angle: an observer opened after a live harness on the same root, an observer-only second root of the project, each route closing first
Required faults and enabling state: MODULE authority on the root with the start-up binding closed; a live `pi` binding with a user-tier schedule; an observer binding on the same root and on a second bound root; a Ready job with the gate open and a worker pass over an empty view
Confidence: high - [evidence](evidence/observer-route-does-not-change-background-rosters.md). Verified the four views by equality against the dormant and the scheduled snapshots, the Ready job's state after two passes over an empty view, and byte-equal wire answers through a `cli` route
Existing check: `crates/daemon/src/lib.rs::tests::an_observational_binding_reads_its_project_and_takes_no_part_in_background_work`, `crates/daemon/tests/memory_reviewer_worker.rs::a_pass_over_a_view_without_the_project_leaves_its_ready_job_unclaimed`, `crates/daemon/tests/memory_reviewer_wire.rs::an_observational_route_reads_the_same_outcomes_as_an_ordinary_route`
Impact: Opening the review command on a dormant project would enroll it in the worker and run its Ready jobs, or replace a live harness's schedule with the observer's configuration
Open questions: None.

### status-sanitizer-preserves-inclusive-integer-domain

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `packages/opencode-plugin/src/shared/host-client/client.test.ts` sends raw wire tokens at the signed and unsigned extrema and around 2^53 through an exact-integer routed response and a `host.status` response over the fake daemon, and a default routed response carrying a `transform` recipe with a 2^53+1 token inside an inserted message value; `connection.test.ts` covers stream items under both modes; `exact-json.test.ts` covers the reviver, the withheld-lexeme refusal, and the domain validators
Guarantee: An exactly decoded body never presents a rounded integer as exact: a safe integer arrives as a `number`, any other integer lexeme arrives as a `bigint` with its exact value or refuses the body, so adjacent unequal wire integers never compare equal after decoding. `host.status` and a routed `request` under `exactIntegers` decode exactly; every other body decodes as `JSON.parse` does, so a module payload forwarded to OpenCode never carries a `bigint`. The count domain admits `9007199254740992` and refuses `9007199254740993`, negative, fractional, null, and absent values, each without touching its siblings; `u64` and `i64` fields follow their own bounds and return a `bigint` for any in-range value outside the safe range.
Check: `always` - `consumeJson` is the only JSON decode on the receive path; it calls `parseExactJson` when the pending request's response mode is `exact_json` and `JSON.parse` otherwise; the reviver splits on `Number.isSafeInteger` for every number and refuses an integer-valued unsafe double whose lexeme the runtime withholds; asserted on every decoded body of each mode
Fault/timing angle: none; a pure decoding property
Required faults and enabling state: response bodies written as raw text with chosen integer tokens; a `host.status` body carrying a counter of 2^53+1 beside a valid counter; a default routed recipe body carrying 2^53+1 inside an inserted value; a `JSON.parse` that hands the reviver no source text
Confidence: high - [evidence](evidence/status-sanitizer-preserves-inclusive-integer-domain.md). Verified under Bun 1.3.14 through the test suite and under Node 24.18 by direct import; both report `bigint` for 2^53+1 and `number` for 2^53 on the exact path
Existing check: `client.test.ts::integer lexemes a double cannot reproduce arrive exact through exact-integer routed and control responses`, `a default routed response decodes as JSON.parse does, so module payloads forwarded to OpenCode never carry a bigint`, `routeOpen omits the ambient consumer identity only when asked, for that bind alone`; `connection.test.ts::stream items decode exactly only under the exact_json response mode`; `exact-json.test.ts`
Impact: A counter or generation past 2^53 would display a neighboring value as exact, and two different receipts or revisions could render identically; a `bigint` reaching a module payload would make the `transform` recipe refuse it as malformed, or, past that check, OpenCode's `JSON.stringify` throw
Open questions: None.

### completed-outcome-pages-have-live-keyset-semantics

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `packages/cli/src/commands/review.test.ts` sends an explicit `limit` and `after`, renders a full page's continuation and an empty page's end, and never issues a second request; the daemon's page semantics are exercised in `crates/daemon/tests/memory_reviewer_wire.rs`
Guarantee: `review list` asks for exactly one page with an explicit limit and an optional causal-identity cursor, prints the cursor the daemon returns as the operator's next command carrying the bound root and any non-default limit so it reruns the same walk from any directory, and never walks pages, reads a Kernel payload, or presents the walk as a chronological or stable snapshot.
Check: `always` - one `request` per invocation with `limit` and `after` in the envelope; asserted on every list
Fault/timing angle: an outcome completing behind the cursor during a walk
Required faults and enabling state: a page whose `next` is a cursor, then a follow-up whose `next` is null
Confidence: high - [evidence](evidence/completed-outcome-pages-have-live-keyset-semantics.md). Verified the envelope and the single request at the fake connection and over the real transport
Existing check: `packages/cli/src/commands/review.test.ts`::`review list`; `packages/cli/src/commands/review.wire.test.ts`
Impact: An automatic walk would read every page on each invocation and hide that new identities behind the cursor need a fresh walk
Open questions: None.

### shared-path-fixture-reaches-selected-readable-proposal

Type: reachability
Reachability: test-only
Status: active
Exercised: yes - `packages/e2e-tests/src/rust-runner/review-cli.test.ts` raises a hermetic host's root to MODULE through `authority.prepare` begin, complete, and ack, then runs the direct-host fixture's `review-witness` control: a production `Worker` pass over the host's own stores reaches two completed receipts whose selected `retain` proposals target the originating decision and cite nonempty spans of the fixture forms, and abstains `owner_sensitive` on the three production forms with no attempt or connection. The installed command's `review list --json` equals the ledger's list of the five outcomes, `review show --json` equals, field for field, the Kernel's read of each proposal with only `policy_dependencies` withheld, each proposal cites its own form's evidence, and `review show` of a production job answers `not_selected`. `crates/daemon/tests/memory_reviewer_wire.rs` reaches the selected read over the real handler, and `packages/cli/src/commands/review.test.ts` decodes the same shape
Guarantee: The command's decoder accepts exactly the fields the Kernel's staged `ReviewProposal` serializes, span for span, and the real host answers the command's flat envelopes over the installed transport.
Check: `sometimes` - a real-store run must reach a selected proposal the command renders; the situation is the selected read, not a branch
Fault/timing angle: none
Required faults and enabling state: MODULE authority on a root, a completed receipt, a staged proposal with nonempty spans, the command reading it
Confidence: high - [evidence](evidence/shared-path-fixture-reaches-selected-readable-proposal.md). Verified the command's list and show output against the Kernel's own read of the proposals the real host selected; the fixture class carries test-supplied provenance, so the witness proves the decoding and transport, not production eligibility
Existing check: `packages/e2e-tests/src/rust-runner/review-cli.test.ts`::`list and show read a fixture-class proposal field for field and a production-class owner_sensitive abstention`; `crates/daemon/tests/memory_reviewer_wire.rs::a_published_proposal_reads_from_every_root_after_a_newer_root_binds`; `packages/cli/src/commands/review.test.ts`::`review show`
Impact: A field the Kernel serializes differently from the decoder's expectation would refuse every real proposal as malformed
Open questions: None.

### reference-only-cli-outcomes-preserve-meaning

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `packages/cli/src/commands/review.test.ts` renders each of the six outcomes and each of the nine abstention reasons, maps every read terminal and the `disabled` sentence, and refuses an unknown outcome, an unknown reason, a reason on a non-abstained item, and a terminal outside the operation's vocabulary
Guarantee: Every receipt terminal and abstention reason the protocol names renders as itself, the `disabled` terminal renders as the owner's sentence, `not_selected` never triggers a list walk or a guessed reason, and an unknown variant refuses without success output or a raw dump.
Check: `always` - closed vocabularies at decode; asserted on every item and terminal
Fault/timing angle: none
Required faults and enabling state: bodies with each terminal, an unknown outcome, a reason on a complete item, a `not_selected` terminal on the list operation
Confidence: high - [evidence](evidence/reference-only-cli-outcomes-preserve-meaning.md). Verified each mapping and each refusal
Existing check: `packages/cli/src/commands/review.test.ts`::`review list`, `review list vocabulary`, `review show`
Impact: A guessed reason or a walked list would present an inference as the daemon's outcome
Open questions: None.

### review-cli-owns-one-replay-free-connection

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `packages/cli/src/commands/review.test.ts` counts one `closeAsync` on success, terminal, malformed, thrown request, and incompatible catalog; `packages/cli/src/commands/review.wire.test.ts` asserts `isClosed` after success, after a route refusal, and after a `route.open` the daemon never answers, which fails within the command's one timeout; `packages/e2e-tests/src/rust-runner/review-cli.test.ts` asserts it against the real host under the `native-addon` job's `test:fixture-contract` step
Guarantee: One connection is opened per invocation and closed on every path; the catalog probe, the route open, and the request share it; routed requests use `request`, never a managed `call`, so nothing is replayed; and no model call, canonical write, cache, poll, or retry occurs.
Check: `always` - `closeAsync` in `finally`; asserted on every path
Fault/timing angle: a thrown request, an aborted request, a refused route
Required faults and enabling state: a connection whose request throws each error kind
Confidence: high - [evidence](evidence/review-cli-owns-one-replay-free-connection.md). Verified the close count on nine paths and the closed client over the real transport
Existing check: `packages/cli/src/commands/review.test.ts`::`connection lifecycle`; `packages/cli/src/commands/review.wire.test.ts`; `packages/e2e-tests/src/rust-runner/review-cli.test.ts`
Impact: A leaked connection would hold a payload block; a managed call would replay a read after an unknown outcome
Open questions: None.

### review-cli-validates-byte-exact-inert-payloads

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `packages/cli/src/commands/review.test.ts` refuses text past 32 KiB, an identifier past 512 bytes, a span whose end does not follow its start, a page past 64 items, and renders control sequences inert; `packages/cli/src/commands/review.wire.test.ts` decodes 2^53+1 exactly through the real transport
Guarantee: Every field is validated against the Kernel's byte caps and its exact integer domain before rendering; text output strips control and escape sequences and JSON output keeps exact integer tokens; no peer, provider, or error body is echoed and nothing reaches a diagnostic, transcript, file, model context, or remote request.
Check: `always` - the decoder runs before any output; asserted on every body
Fault/timing angle: none
Required faults and enabling state: oversize text, escape sequences in text, unsafe integers in every integer field
Confidence: high - [evidence](evidence/review-cli-validates-byte-exact-inert-payloads.md). Verified the caps, the inert rendering, and the exact tokens
Existing check: `packages/cli/src/commands/review.test.ts`::`review show`, `connection lifecycle`; `packages/cli/src/commands/review.wire.test.ts`
Impact: A crafted proposal could move the cursor, forge output, or round an identifier's revision
Open questions: None.

### review-cli-preserves-shared-kernel-refusal-shapes

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `packages/cli/src/commands/review.test.ts` renders `invalid:project_mismatch`, `unavailable:store_starting`, and an unrecognized state, and the management codes `route_unbound`, `session_mismatch`, `bad_request`, `unrecognized_request_shape`, `invalid_params`, `invalid_response_body`; `packages/cli/src/commands/review.wire.test.ts` drives `session_mismatch` over the real transport; `packages/e2e-tests/src/rust-runner/review-cli.test.ts` drives an unbound root against the real host
Guarantee: A Kernel state answers as the kernel client's state key, a management code as its code, and a closed terminal as the owner's text; none of them prints the daemon's message or body.
Check: `always` - `parseKernelState` and `isHostCallError` on the refusal paths; asserted on every refusal
Fault/timing angle: none
Required faults and enabling state: each state and code body
Confidence: high - [evidence](evidence/review-cli-preserves-shared-kernel-refusal-shapes.md). Verified each rendering
Existing check: `packages/cli/src/commands/review.test.ts`::`review list`, `connection lifecycle`; `packages/cli/src/commands/review.wire.test.ts`; `packages/e2e-tests/src/rust-runner/review-cli.test.ts`
Impact: A wrong-root or unready refusal rendered as raw text would leak the daemon's message and hide the shared state
Open questions: None.

### status-freshness-never-defaults-unknown-to-zero

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `packages/cli/src/commands/review.test.ts` feeds the block under `metrics.components.context.metrics`, the path `host.status` publishes, and rejects the same block at the top of `metrics`; renders a `starting` block with present `swept_*` zeros as all unavailable, an absent block and an absent or unrecognized activation state as `unreported`, the wire's own `unknown` and `unavailable` as themselves, and a missing or invalid counter as unavailable beside a valid sibling; `packages/cli/src/commands/review-wire.contract.test.ts` pins the state and counter vocabularies to the wire document's `metrics.memory_reviewer` table in its order
Guarantee: The block is read where `host.status` publishes it, under the `context` component's metrics. A store that is not `ready` reports every counter unavailable; a counter that is absent, negative, fractional, `null`, or past 2^53 is unavailable, never zero; a missing or unrecognized store or activation state renders as `unreported`, a word outside both vocabularies, so it never reads as the wire's `unknown` or `unavailable`; unknown fields are ignored.
Check: `always` - `decodeReviewStatus` runs the wire document's rules field by field; asserted on every status
Fault/timing angle: a stale or starting sampler
Required faults and enabling state: a `starting` block with zeros, an absent block, out-of-domain counters
Confidence: high - [evidence](evidence/status-freshness-never-defaults-unknown-to-zero.md). Verified each rule
Existing check: `packages/cli/src/commands/review.test.ts`::`review status`; `packages/cli/src/commands/review.wire.test.ts`; `packages/cli/src/commands/review-wire.contract.test.ts`; `scripts/smoke-tarball-install.ts` and `packages/e2e-tests/src/rust-runner/review-cli.test.ts` require a reported store state from the running daemon
Impact: A zero printed for an unsampled counter would read as an idle store
Open questions: None.

### status-counts-preserve-overlapping-ledger-populations

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `packages/cli/src/commands/review.test.ts` asserts every counter prints under its own name with no total, ratio, or success line and that the command binds no route and names no project
Guarantee: Status prints the sampler's counters as the overlapping populations they are, and the three counts of the session review as events since the daemon started, over the whole data home, with no synthetic total, success ratio, or per-project attribution.
Check: `always` - the renderer emits one line per counter, one line that repeats the three counts of the session review over a ready block, and no derived value; asserted on every status
Fault/timing angle: none
Required faults and enabling state: a `ready` block with several populated counters
Confidence: high - [evidence](evidence/status-counts-preserve-overlapping-ledger-populations.md). Verified the output has no derived line and no route open
Existing check: `packages/cli/src/commands/review.test.ts`::`review status` and `the session review in the status`
Impact: A total or ratio over overlapping populations would misstate the store's work
Open questions: None.

### provider-response-budget-is-cumulative-per-job

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/daemon/tests/memory_reviewer_coordinator.rs` runs two 600 KiB responses through the real coordinator, disclosure, collector, and ledger over local TLS; `crates/daemon/tests/memory_reviewer_disclosure.rs` runs two 40 KiB texts through the decoder the same way; `crates/daemon/tests/memory_reviewer_model_request.rs` drives the collector and decoder under explicit remainders
Guarantee: Raw response bytes and decoded text bytes are charged against what the job has left of its 1 MiB and 64 KiB ceilings, chunk by chunk before retention and length by length before allocation; a response that crosses a remainder is refused there with the remainder recorded as consumed, and a job with nothing left is refused before a marker is charged or a request byte sent.
Check: `always` - the ledger computes the remainder in the marker transaction and refuses at zero; the collector and decoder charge against the handed remainder; asserted on every dispatch and every response
Fault/timing angle: a response legal alone arriving after earlier responses consumed most of the job
Required faults and enabling state: padded bodies of 600 KiB; 40 KiB texts; explicit remainders at the collector
Confidence: high - [evidence](evidence/provider-response-budget-is-cumulative-per-job.md). Verified the recorded usage on each row, the refusal at the crossing chunk and the crossing text, and that the exhausted round sent no request
Existing check: `memory_reviewer_coordinator::responses_consume_the_jobs_raw_ceiling_across_attempts_and_exhaustion_sends_nothing_more`; `memory_reviewer_disclosure::responses_consume_the_jobs_text_ceiling_across_attempts_and_exhaustion_sends_nothing`; `memory_reviewer_model_request::responses_are_charged_against_the_jobs_remaining_allowance_and_refusals_record_known_consumption`
Impact: Four individually bounded responses could deliver 4 MiB and 256 KiB to one job
Open questions: None.

### attempt-ledger-preserves-cross-generation-ceilings

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/memory-store/tests/memory_reviewer_ledger.rs` records usage on completed and failed attempts, takes the receipt over with an attempt left unterminated, and asserts the successor is refused; `crates/daemon/tests/memory_reviewer_disclosure.rs` records the usage of a provider error body and a cancelled read
Guarantee: Every attempt row records its response usage in the same statement as its terminal, once; a `not_dispatched` attempt records zero; an unterminated, `unknown`, or byte-less attempt counts as the whole ceiling; the remainder is summed over every generation of the job, so takeover and reopen never reset it and a failed terminal write never grants headroom.
Check: `always` - the schema forbids bytes on an in-flight row and rewrites of a recorded terminal; the allowance query treats missing evidence as full consumption; asserted on every commit
Fault/timing angle: crash before the terminal write; takeover after a lost run; reopen
Required faults and enabling state: an unterminated attempt at takeover; an `unknown` terminal with bytes; a `failed` terminal without bytes; direct SQL against the columns
Confidence: high - [evidence](evidence/attempt-ledger-preserves-cross-generation-ceilings.md). Verified the recorded usage after reopen, the successor's refusal, the schema refusals, and the ceiling-exact boundary
Existing check: `memory_reviewer_ledger::response_usage_accumulates_across_attempts_and_generations_and_exhaustion_refuses_before_a_marker_is_charged`, `response_usage_columns_are_bounded_and_written_once_at_the_schema`, `markers_commit_before_handoff_and_every_committed_attempt_stays_consumed`; `memory_reviewer_disclosure::cancelled_and_failed_responses_record_the_bytes_they_consumed`
Impact: A restart or takeover would hand a successor fresh ceilings for a job that already spent them
Open questions: None.

### guarded-request-handoff-precedes-network-polling

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/daemon/tests/memory_reviewer_disclosure.rs` asserts the network wait begins only after both store owners release and that a marker commit failure prevents the handoff; the usage is written once at terminalization with no store owner held across the read
Guarantee: The remainder is read and the marker committed inside one ledger transaction before the request is handed to the connection; no store owner is held while the response is polled; the consumption is held in memory and written once with the terminal, so response accounting cannot fail before the send and a failed terminal write leaves the row unterminated and fully consumed.
Check: `always` - `dispatch_memory_reviewer_attempt` returns the allowance with the handoff and releases the store before `complete` is polled; `finish` runs after the response; asserted by the existing ownership tests on every dispatch
Fault/timing angle: a store lock held across a slow provider; a terminal write that fails after the response
Required faults and enabling state: a peer that waits for the store release before answering; a ledger that refuses the terminal
Confidence: high - [evidence](evidence/guarded-request-handoff-precedes-network-polling.md). Verified against the existing ownership and terminal-refusal tests, which the usage parameter did not change
Existing check: `memory_reviewer_disclosure::the_network_wait_begins_only_after_both_owners_release`, `a_failed_attempt_whose_terminal_cannot_be_recorded_reports_it`, `nothing_is_sent_without_approval_under_cancellation_or_when_the_marker_cannot_commit`
Impact: A slow provider would hold the Memory Store, or a per-chunk write would turn every response into a write storm
Open questions: None.

### material-claims-require-exact-cited-byte-support

Type: safety
Reachability: test-only - the scripted corpus in `crates/daemon/tests/support/memory_reviewer_corpus.rs` drives the production coordinator, broker, and settlement over real stores; the scoring is the corpus's, applied to the receipt-selected proposal
Status: active
Exercised: yes - `crates/daemon/tests/memory_reviewer_coordinator.rs::corpus_*` runs thirteen cases
Guarantee: A published proposal's material claim counts as warranted only when a support citation covers a human-declared span of exact source bytes that supports it, or a contradiction citation covers one that contradicts it, with citation validity, side, and independent native origins each counted apart from that support.
Check: `always` - for every published corpus case, the action and its replacement text equal the case's declared action, the cited support and contradiction ranges equal the case's declared citations, `score` over those ranges equals the declared `Score`, every declared origin group maps to one descriptor origin and distinct groups to distinct origins, every declared limitation appears, and the target equals the subject's unchanged tokens; an abstaining case is unanswerable by declaration and records its declared reason
Fault/timing angle: none
Required faults and enabling state: none beyond the corpus's sources: a prefix read `[0,40)`, a span descriptor over the same commit and evidence as its base, a protected source, an injected-instruction source, and an unrelated source
Confidence: medium - [evidence](evidence/material-claims-require-exact-cited-byte-support.md). Scripted turns make every judgment the corpus's own; the record proves the scoring and delivery discipline, not model usefulness. The corpus scores origins itself, mirroring the broker's `native_origin_key` from descriptor class and identity, and the coordinator renders no shared-origin notice for direct reads, so the broker's own key is witnessed by `crates/daemon/tests/memory_reviewer_broker.rs`
Existing check: `crates/daemon/tests/memory_reviewer_coordinator.rs::corpus_supporting_evidence`, `corpus_contradiction`, `corpus_supersession`, `corpus_supersession_cited_by_a_prefix`, `corpus_similar_text_from_independent_repositories`, `corpus_two_forms_of_one_commit`, `corpus_decisive_evidence_outside_initial_context`, `corpus_protected_source`, `corpus_incomplete_search`, `corpus_injected_instructions`, `corpus_warranted_no_change`, `corpus_insufficient_evidence`, `corpus_irrelevant_but_valid_citation`, `the_corpus_covers_every_relation_once`
Impact: Without the separation, a structurally valid citation would read as support and a scripted success would read as a useful proposal
Open questions:
- A production-resolved `retain` over a canonical or promoted memory needs the owner's Remote-eligible decision representation; every corpus subject is a repository-backed commit (needs human input)

### future-acceptance-co-commits-exact-target-and-replay

Type: safety
Reachability: explicit-config-only - `review.accept` reaches `KernelStore::accept_review_proposal` only while the owner's `acceptance.json` names the live Memory Store incarnation and the Kernel incarnation the receipt is bound to; the Kernel's acceptance refuses `unavailable` before it reads anything else unless that incarnation is live, so a record for a replaced Kernel applies nothing. No record ships
Status: active
Exercised: yes - `crates/kernel/tests/kernel_review_acceptance.rs` accepts retain, no-change, create, revise, and retire proposals, including the retirement of an approval with a dependent; races two acceptances of one proposal; replays under a second caller key, after the review hold is released, after the row is deleted and the support purged, after a reopen, and at a selection past the queue deadline; reuses a caller key with other input and for another proposal; and refuses a moved target for each memory action, a quarantined owner, a caller target that differs from the proposal's, another project's run, a released hold, a selection at the queue deadline or before sealing, deleted evidence, evidence reclassified `Secret`, a retired union owner, a deleted subject, and a create scope that is missing or names another project; refuses a union read under another question template revision, a capture member that is undisclosed, not a MemoryReviewer capture, or past its acquisition reference, a caller key whose receipt records other work, including a result that decodes as a settlement, a reference naming another Kernel incarnation than its run, and a malformed caller intent; `crates/daemon/tests/memory_reviewer_wire.rs::an_acceptance_sent_again_behind_the_erase_of_its_memory_answers_one_word_whatever_it_holds` sends `review.accept` again behind an erase, and `an_acceptance_that_an_erase_overtakes_answers_as_behind_it` has an erase commit while the acceptance waits
Guarantee: An acceptance either applies the selected proposal's action at its exact target and records one proposal-level settlement in the same Kernel envelope, or writes nothing; a settled proposal answers that settlement for its recorded target under any caller key that committed nothing else, before any expirable state is read; another target is `changed`, or a conflict under the key that committed the acceptance, and a reused caller key with other input conflicts. Once an erase has overwritten the text of the memory the settlement wrote, `review.accept` answers `not_selected` in place of each of these, or `store_unavailable` where the store cannot tell or cannot record it; the Kernel's own acceptance answers as before.
Check: `always` - after every acceptance, either the tip and `review_settlement` are unchanged and the call refused, or the action's canonical effect and the settlement receipt share one `commit_seq`; a call of `accept_review_proposal` for a settled proposal of the live incarnation, with its recorded target and a caller key that committed nothing else, returns `replayed` with the recorded settlement and moves no tip; asserted on every acceptance because a partial or duplicate application is a canonical corruption
Fault/timing angle: the proposal's target, a disclosed input, or a union owner changes between the read the caller made and the envelope; the review hold ends after settlement and before a retry; an erase commits between the daemon's read of the mark and the acceptance's transaction
Required faults and enabling state: a decision event appended to the target after the proposal; a quarantine admission on the target; `delete_artifact` of a disclosed input under the live hold, and a purge of the support after settlement; a `Secret` re-ingest of a disclosed input's bytes for the project that holds them or for none; `retire_decision` of a union owner; `release_review_hold` before a fresh and before a replayed acceptance; deletion of the staged rows; a store reopen between acceptances; a selection time at the queue deadline; two threads accepting at once; a caller intent reused with another request digest or for another proposal; a caller question template revision other than the union's; a capture's `retain_until` set behind the clock under the live hold; a caller-producer receipt committed under the acceptance's key before the acceptance; an `erase_decision` or an `erase_project` of the memory a settlement wrote
Confidence: high - [evidence](evidence/future-acceptance-co-commits-exact-target-and-replay.md). Verified each refusal leaves the tip and the settlement lookup unchanged, that replay is answered before the hold check and the queue deadline, that one of two concurrent acceptances applies, and that the settlement's `commit_seq` is the applying commit and the retirement cascade's counts are reported
Existing check: `crates/kernel/tests/kernel_review_acceptance.rs` - every test; `crates/daemon/tests/memory_reviewer_wire.rs::an_acceptance_sent_again_behind_the_erase_of_its_memory_answers_one_word_whatever_it_holds`, `only_the_erase_of_the_memory_that_an_acceptance_wrote_marks_its_settlement`, `an_acceptance_that_an_erase_overtakes_answers_as_behind_it`, `an_accept_built_from_a_retired_jobs_read_is_not_selected_once_a_later_job_holds_the_identity`
Impact: An application that committed without its settlement, or a settlement without its application, would let a retry apply a proposal twice or report one that never applied
Open questions:
- Whether the review hold should be released inside the settlement envelope (needs human input)

### future-correction-keeps-kernel-maturity-and-retrieval

Type: safety
Reachability: explicit-config-only - as `future-acceptance-co-commits-exact-target-and-replay`
Status: active
Exercised: yes - `crates/kernel/tests/kernel_review_acceptance.rs` revises a verified, auto-served decision, refuses a revise of an approval and a second revise of a superseded target, creates a decision from a staged subject, and tightens a created and a revised decision's support to `Secret` after acceptance
Guarantee: A decision an accepted create or revise writes is admitted on its own as `ModelInference` with `MemoryClassifierInference` taint, inherits no maturity, is served to explicit search and not to automatic surfaces while it is a candidate, serves no lower than the strictest class its cited support reads today, and a revise supersedes its predecessor through a fresh successor that keeps domain and source identity at the next source revision.
Check: `always` - the settlement's admitted state is the stored admission (`candidate`, `explicit_labeled`), `judge_surface_eligibility_within_budget` permits `ExplicitSearch` and refuses `AutoInject` for the new decision and refuses `ExplicitSearch` once a support row reads `Secret`, the successor's object id differs from the predecessor's, and the predecessor is invalidated with `superseded_by` naming the successor
Fault/timing angle: a later reference of the same project, or one that names none, tightens a support row after the acceptance commit
Required faults and enabling state: a decision verified through an accepted ADR as the revise target; an `adr_accepted` decision as a refused target; a sealed staged subject as the create target; a re-ingest of a support row's bytes asserted `Secret`, for the project that holds the row or for none
Confidence: high - [evidence](evidence/future-correction-keeps-kernel-maturity-and-retrieval.md). Verified against `visibility_row` and `strictest_support_evidence_sql` in `crates/kernel/src/admission.rs` and the stored admission row
Existing check: `crates/kernel/tests/kernel_review_acceptance.rs` - `create_inserts_one_decision_admitted_as_model_inference_with_durable_support`, `revise_writes_a_fresh_successor_that_inherits_no_maturity_and_supersedes_the_target`, `an_accepted_decision_serves_no_lower_than_the_support_it_cites_reads_today`
Impact: A revised memory that inherited its predecessor's maturity, or folded into a survivor, would grant model inference the authority of the decision it replaced; a decision served below its support's current class would disclose model text written from evidence later found secret
Open questions: None.

### future-acceptance-needs-version-and-evidence-gates

Type: safety
Reachability: explicit-config-only - `review.accept` is routed in every daemon; it applies anything only under the owner's `acceptance.json`
Status: active
Exercised: yes - `crates/daemon/tests/memory_reviewer_wire.rs::review_accept_applies_the_selected_proposal_only_under_the_owners_acceptance_record` accepts under no record beside a disclosure record (one the acceptance path never reads), under a record for another pair, under the live pair, after the review hold ends, and after the record is removed, asserting no tip move while closed; `memory_reviewer::activation` unit tests cover absent, group-readable, other-schema, evidence-less, other-Kernel, and other-Memory-Store records
Guarantee: An explicit acceptance applies or replays a settlement only while an owner-only acceptance record of its schema, naming a reviewed evidence reference, binds the live Kernel and Memory Store incarnations; a disclosure record, open or not, admits no acceptance, and removing the acceptance record stops acceptance at once.
Check: `always` - every `review.accept` answered while the acceptance record (`read_acceptance_record`, `AcceptanceRecord::admits`) refuses is `{"kind":"terminal","terminal":"disabled"}` and moves no Kernel tip; asserted on every request because application authority must never follow from disclosure approval, completion, or caller selection
Fault/timing angle: the record is removed or the stores are replaced between two acceptances; a request already past the gate when the record is removed completes
Required faults and enabling state: a disclosure record with no acceptance record; an acceptance record naming another Kernel incarnation; record removal after a settlement
Confidence: high - [evidence](evidence/future-acceptance-needs-version-and-evidence-gates.md). Verified the gate is read on every request before the receipt is copied, and `every_review_accept_terminal_is_a_documented_literal` pins the terminal set to wire document 7.8
Existing check: `crates/daemon/tests/memory_reviewer_wire.rs::review_accept_applies_the_selected_proposal_only_under_the_owners_acceptance_record`; `crates/daemon/src/memory_reviewer/activation.rs::tests::the_acceptance_gate_opens_only_for_an_owner_only_record_of_the_live_pair`; `crates/daemon/src/memory_reviewer/wire.rs::tests::every_review_accept_terminal_is_a_documented_literal`
Impact: Acceptance opened by a disclosure approval would let model proposals write canonical memory without the owner's evidence review
Open questions:
- Which actual-evidence record the owner reviews before writing `acceptance.json`, once #596's U4 evidence exists (needs human input)

## Relationship map

`canonical-resolution-refuses-changed-owner-and-target` is the safety half of
`production-classes-reach-policy-eligible-proposal`: the same resolution path
must reach a proposal when eligible and refuse when the owner or target moved.
Both consume the broker's canonical judgement (`judge_canonical_source`) and the
Kernel's egress fold, which `served-sensitivity-and-artifact-policy-govern-egress`
in `../canonical-positive-claim-projection/` records.

`private-result-transfer-preserves-queue-expiry` shares the settlement and
selected-read path with the two records above: the proposal a canonical run
publishes is the row whose deadline this record pins.

The four recovery records share one mechanism, `dependencies::revalidate`:
`durable-private-result-recovers-without-model-refire` and
`unknown-dispatch-does-not-authorize-resend` are the two branches of the resumed
run's decision, `receipt-selection-fences-private-generation-results` is the
generation scope both derive their candidate id under, and
`uncited-owner-lineage-remains-read-authority` is the same revalidation run by
the reader instead of the resumer.

The eight review-command records share one consumer: `review-cli-owns-one-replay-free-connection` is the
connection every other record's request travels on, `review-cli-validates-byte-exact-inert-payloads` and
`status-sanitizer-preserves-inclusive-integer-domain` are the same decoding discipline at two layers, and
`observer-route-does-not-change-background-rosters` is what the command's `cli` harness relies on.

The three response-budget records are one mechanism seen from three places:
the ceilings (`provider-response-budget-is-cumulative-per-job`), the durable
row they are summed from (`attempt-ledger-preserves-cross-generation-ceilings`),
and the ordering that keeps the sum honest without holding a store across the
network (`guarded-request-handoff-precedes-network-polling`).
`unknown-dispatch-does-not-authorize-resend` is the same conservatism for
attempts: missing evidence is consumption, never headroom.

The two application records share one envelope: `future-acceptance-co-commits-exact-target-and-replay`
is the envelope's all-or-nothing contract, and `future-correction-keeps-kernel-maturity-and-retrieval`
is what a create or revise inside it may write. Both consume the selected row and
policy union that `uncited-owner-lineage-remains-read-authority` revalidates for a reader.
`future-acceptance-needs-version-and-evidence-gates` stands in front of that envelope:
`review.accept` enters it only under the owner's acceptance record for the live pair.

`observer-route-does-not-change-background-rosters` sits upstream of every
worker record: the participating view decides which projects the worker sees
at all, and the records above describe what happens to a job the worker did
see.
