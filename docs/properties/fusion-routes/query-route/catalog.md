# RP2.7 query-route properties

## Scope and provenance

System: `eidnara`.
Base: the `rp27/u1-identity-contract` branch head this change was authored
against, itself on `main` at `8e0491225a7292ef077c675d44b94f94a24041d3`.
Method: `../../METHOD.md` and `property-discovery-and-catalog`.

Source: the RP2.7 specification
([#630](https://github.com/ahrav/eidnara/issues/630)) and its local companion
bundle, whose query-route catalog proposed these slugs as unexercised
`test-only` obligations. The RP2.7.U3a ticket
([#639](https://github.com/ahrav/eidnara/issues/639)) lands the budget and
cancellation bridge records. The RP2.7.U3b ticket
([#641](https://github.com/ahrav/eidnara/issues/641)) lands the route records:
authorization, bounds, cancellation in every phase, scope, revalidation,
healthy completion, the closed terminal set, and disable as rollback. The
RP2.7.U3c ticket ([#642](https://github.com/ahrav/eidnara/issues/642)) lands
the dense-lane records: embedding before the blocking scan and typed
degradation of an unavailable embedding lane.

This part owns the request budget (one absolute `EvalBudget` derived at
handler entry, tracked blocking work, and the interruptible search-projection
read) and the `retrieval.query` route in `crates/daemon/src/query_route.rs`
that composes the exact and lexical lanes over it.

Parent Q3 decisions recorded here: `retrieval.query` is handler business
semantics behind the existing `method` envelope, so `docs/host-wire-protocol.md`
is unchanged; the route binding's harness is authoritative. Once the session and
the `project_root` have passed, a route whose memory is off answers `disabled`,
and on any other a store that is not ready answers its state; behind both the
body is parsed, a `harness` claim that disagrees with the binding is refused as
`unauthorized`, and an absent claim is accepted. Parent Q5 decisions recorded
here: the wire terminal set is
`unauthorized`, `deadline`, `cancelled`, `lane_unavailable`,
`required_context_failure`, and `disabled`; a lane that fails for a reason
other than the budget is reported `unavailable` for that lane with one code
from a closed set (never engine text) and the answer is `degraded`; both lanes
failing, a fused union over its bound, an unreadable projection, or a kernel
failure during revalidation is `lane_unavailable` with a `reason` code naming
the witness; an interrupted statement inside a lane is the budget's own
verdict, `cancelled` or `deadline`; a panic in tracked work is the transport's
`internal_error`; a stopped runtime or closing route is `cancelled`.

Parent Q5 and Q6 decisions for the dense lane recorded here: the query is
embedded in process by the daemon's `LocalEmbeddingsComponent`, the lane the
family was built under, so nothing is routed and no remaining duration crosses
a process; only a query with prose outside its selector mentions is embedded,
and a selector-only query leaves the dense lane `undeclared` without an
inference call; a busy, starting, disabled, or failing lane, one that refuses
the input, or one whose identity changed (`lane_changed`), degrades at once
with no retry inside the deadline; a call that has not returned at the end of
the embedding's share of the request's budget degrades the lane as `slow`, with
the native call left to the lane's worker; in both cases the answer is `fused`
with the dense lane `unavailable` and `degraded` true where another lane serves
and the scan ends inside the budget, any reason but `slow` taken from the
lane's typed refusal; inference whose failure the handler sees before the share
ends, including an artifact the backend declares unusable, or a memory's stored vector
that fails the generation's layout, ends the request as `lane_unavailable` with
reason `embedding_failed` or `dense_corruption` and is never a degraded success;
a failure seen later leaves the `slow` answer as it is and can change the lane's
state for later requests alone; a query vector outside the generation's shape
degrades the lane as `query_shape`.
The exhaustive f32 oracle is the first producer behind `DenseProducer` and ranks
the memories alone, so it reads no other row's vector; the
production limit set, which the host binary installs at startup, declares the
dense lane, and a limit set without dense limits leaves it undeclared.

Parent Q4 decisions recorded here: the remaining-duration request field is
`remaining_ms`, a positive integer of milliseconds, clamped to a route-supplied
ceiling that fails closed when absent; the budget is owned by an RAII guard
whose drop cancels it; connection acquisition observes cancellation through
the same stop predicate as SQLite statements, so the deadline-only acquisition
gap is closed rather than documented; every blocking phase uses the host's
tracked primitive.

## Observation contract

Each record carries its own reachability label and the evidence for it; a
later ticket that gives a record a production caller relabels that record
alone. The route is reachable through the handler's dispatch only after
`Handler::set_query_route_limits` installs an approved limit set, which the host
binary does at startup. The first record and the two dense records carry a label
read against that caller; the other route records still carry the `test-only` of
the time before it. A route whose memory is off is refused ahead of the limit
set, in production too.
Observation points: `crates/daemon/src/request_budget.rs`,
`SearchProjection::read_under` in `crates/daemon/src/search_projection.rs`,
`SqliteStore::with_conn_interruptible` in `crates/storage/src/lib.rs`, the
host's `RequestCtx::run_blocking`, and `execute` plus
`HandlerCore::handle_retrieval_query` in `crates/daemon/src/query_route.rs`,
whose `before_phase` hook exposes each budget check to a test. The host-level
witnesses run a real host with a real client in
`crates/daemon/src/request_budget/host_tests.rs`; the route witnesses run a
`KernelDaemon` over a file-backed projection populated from its kernel in
`crates/daemon/tests/query_route.rs` and drive the handler in
`crates/daemon/tests/query_route_handler.rs`. A limit set is validated at
installation by `QueryRouteLimits::validate`, so a batch the kernel could never
judge is refused before any request instead of on every request.

## Index

| Slug | Type | Reachability | Semantics | Status | Confidence |
| --- | --- | --- | --- | --- | --- |
| [route-budget-is-derived-once-before-queue-wait](#route-budget-is-derived-once-before-queue-wait) | safety | default-production | always | active | high |
| [route-sql-cancellation-is-request-local](#route-sql-cancellation-is-request-local) | safety | test-only | always | active | high |
| [route-permits-and-pins-outlive-client-cancellation](#route-permits-and-pins-outlive-client-cancellation) | safety | test-only | always | active | medium |
| [route-authorization-precedes-materialization](#route-authorization-precedes-materialization) | safety | test-only | always | active | high |
| [route-bounds-are-enforced-before-protected-work](#route-bounds-are-enforced-before-protected-work) | safety | test-only | always | active | medium |
| [route-cancellation-is-observed-in-every-phase](#route-cancellation-is-observed-in-every-phase) | safety | test-only | always | active | high |
| [route-cancelled-work-drains-within-approved-envelope](#route-cancelled-work-drains-within-approved-envelope) | liveness | test-only | always | active | low |
| [route-candidate-ids-never-widen-scope](#route-candidate-ids-never-widen-scope) | safety | test-only | always | active | high |
| [route-final-revalidation-precedes-every-result](#route-final-revalidation-precedes-every-result) | safety | test-only | always | active | high |
| [route-healthy-authorized-query-completes-fused](#route-healthy-authorized-query-completes-fused) | liveness | test-only | always | active | medium |
| [route-required-context-failure-is-typed-and-terminal](#route-required-context-failure-is-typed-and-terminal) | safety | test-only | always | active | medium |
| [route-rollback-disables-without-mutating-canonical-truth](#route-rollback-disables-without-mutating-canonical-truth) | safety | test-only; its clause on memory, explicit-config-only or an unread file | always | active | high |
| [route-query-embedding-completes-before-blocking-scan](#route-query-embedding-completes-before-blocking-scan) | safety | explicit-config-only | always | active | medium |
| [route-dense-unavailable-degrades-typed-within-deadline](#route-dense-unavailable-degrades-typed-within-deadline) | safety | explicit-config-only | always | active | high |

## Records

### route-budget-is-derived-once-before-queue-wait

Type: safety
Reachability: default-production - the production caller of this route's
`RequestBudget::derive` is `HandlerCore::handle_retrieval_query` in
`crates/daemon/src/query_route.rs`, which derives a budget only after
`Handler::set_query_route_limits` installs a limit set, and the host binary
installs the production set in its serve path with no `#[cfg]` attribute
(`crates/daemon/src/bin/eidnara_host/serve.rs:1420-1422`). The budget type
also runs in a default production build outside this route:
`crates/daemon/src/kernel_routes/mod.rs#read_unit`
derives the request budget of `kernel.read` and `kernel.chain` with no limit
set. The other callers are
`crates/daemon/src/request_budget/host_tests.rs` and
`crates/daemon/tests/request_budget_reads.rs`.
Status: active
Exercised: yes - `crates/daemon/src/request_budget.rs` unit tests
`the_remaining_duration_is_clamped_to_the_approved_ceiling`,
`a_request_without_an_approved_ceiling_or_a_remaining_duration_is_refused`,
`dropping_the_guard_cancels_every_clone_and_the_stop_predicate`; and
`crates/daemon/tests/request_budget_reads.rs`
`an_elapsed_remaining_duration_interrupts_a_held_read_the_same_way`,
`a_cancelled_budget_leaves_the_connection_wait_before_the_holder_releases`.
Guarantee: One absolute budget is derived at handler entry from the request's
cancellation and its clamped `remaining_ms`; every later stage, including the
connection acquisition wait and SQLite VM steps, observes that same deadline
and flag, and no stage re-derives a relative budget.
Check: `always` - the guard, every `SharedBudget` clone, the `EvalBudget`
inside each clone, and the stop predicate a blocking thread carries report one
identical deadline; the `EvalBudget` is never handed out alone, because host
cancellation reaches its flag only through `SharedBudget::exhaustion` or the
stop predicate; a missing ceiling, a missing or zero `remaining_ms`, or an
already-cancelled request is refused before any work; an acquisition wait
ends on cancellation before the holder releases and before the deadline.
`always` because the property must hold on every derivation and every clone.
Fault/timing angle: The acquisition wait while another reader holds the
connection; the moment between `derive` and the first blocking phase.
Required faults and enabling state: A held connection on another thread; a
`remaining_ms` above the ceiling; a `remaining_ms` that elapses during a scan.
Confidence: high - [evidence](evidence/route-budget-is-derived-once-before-queue-wait.md).
The deadline is one `Instant` copied into every clone; the stop predicate
folds the host's cancellation into the same flag.
Existing check: `crates/kernel/tests/kernel_source_budgets.rs`
`bounded_capture_export_complete_commits_and_ack_preserve_fencing` cancels a
budget on drop across the acknowledgement boundary, not across a running
scan, status unaudited; `crates/retrieval/tests/lexical_retrieval.rs`
`an_engine_interrupt_from_the_connection_ends_the_request_as_budget_exhaustion`
drives the storage scope directly, status unaudited.
Impact: A stage with its own fresh budget could outlive the caller's deadline,
and a transport timeout could stand in for the caller's remaining duration.
Open questions:

- A SQLite busy wait inside the read runs under the store's standing 5 s
  `BUSY_TIMEOUT` (`crates/storage/src/lib.rs`), which neither the deadline
  nor the stop predicate shortens; the progress handler polls only between VM
  steps. In WAL mode a reader waits only during recovery or against an
  exclusive-locking-mode connection, and an attempt to construct that wait
  against a store that already holds the wal-index was refused with
  `DatabaseBusy` on the blocker side. Unresolved, needs a reproducible busy
  reader before the write path's `with_busy_timeout_until` is applied here.

### route-sql-cancellation-is-request-local

Type: safety
Reachability: test-only - `SearchProjection::read_under` is the only
production caller of `with_conn_interruptible`, and its only production
caller is `execute` in `crates/daemon/src/query_route.rs`, reachable only
through the limit-gated route above; the other callers are
`crates/daemon/tests/request_budget_reads.rs` and
`crates/daemon/src/request_budget/host_tests.rs`.
Status: active
Exercised: yes - `crates/daemon/tests/request_budget_reads.rs`
`a_later_request_on_the_same_connection_is_not_interrupted_by_a_prior_cancellation`,
`a_cancellation_after_a_successful_read_does_not_interrupt_a_later_plain_read`,
`cancelling_the_request_interrupts_a_held_read_and_reports_exhaustion`,
`an_interrupted_statement_is_the_deadline_error_on_every_access_mode`; and
`crates/storage/src/lib.rs`
`an_interruptible_read_stops_a_running_statement_and_a_later_read_is_untouched`
plus the negative control
`a_leaked_progress_handler_interrupts_the_next_read_on_the_connection`.
Guarantee: The SQLite progress handler that observes a request's budget is
installed for that request's read only and removed before the transaction
ends and on unwind, so a late cancellation of one request never interrupts a
later request on the shared connection, and an interrupted read reports budget
exhaustion rather than corruption.
Check: `always` - after a cancelled read on the projection connection, a fresh
request's interruptible read and a plain bounded read both complete; the
cancelled read returns the store's deadline error because the engine reported
`ProjectionError::Interrupted`, a variant only the progress handler produces,
and `SearchProjection::run` returns it as the deadline error on every access
mode, so no consumer classifying a projection refusal can quarantine the
projection for a cancellation; the negative control shows that
a handler left installed does interrupt the next read, so the oracle detects a
leak. `always` because
every read on the connection must be free of the previous request's hook.
Fault/timing angle: Cancellation raised while a statement runs; cancellation
raised after the read returned but before the next request acquires the
connection; a callback that unwinds with the handler installed.
Required faults and enabling state: A file-backed `search.sqlite`; a long
recursive scan; a second request on the same connection after cancellation.
Confidence: high - [evidence](evidence/route-sql-cancellation-is-request-local.md).
The storage scope clears the handler before the transaction finishes and in
`Drop`; the daemon read passes a fresh predicate per request.
Existing check: `crates/storage/src/lib.rs`
`an_interruptible_read_stops_a_running_statement_and_a_later_read_is_untouched`,
status unaudited; `crates/kernel/src/budget_tests.rs`
`commit_clears_interrupt_before_sql_and_rearms_it_for_connection_reuse` for the
kernel store, status unaudited.
Impact: A leaked hook would fail an unrelated request with a spurious deadline
or leave an interrupted read reported as an engine failure.
Open questions: None.

### route-permits-and-pins-outlive-client-cancellation

Type: safety
Reachability: test-only - the host witnesses in
`crates/daemon/src/request_budget/host_tests.rs` register a test handler on
a real host; the one production route that derives a budget and runs a
projection read under it, `retrieval.query`, is disabled until a limit set is
installed and no production caller installs one at this head.
Status: active
Exercised: partial - the bridge clauses are covered by
`crates/daemon/src/request_budget/host_tests.rs`
`cancelling_a_suspended_handler_interrupts_the_held_read_and_joins_it_before_settling`,
`the_guard_drop_alone_interrupts_the_held_read_when_the_host_aborts_the_handler`,
and `a_panic_in_tracked_blocking_work_is_typed_and_still_settles`, with the
drop's classification under a concurrent poll covered by
`crates/daemon/src/request_budget.rs`
`a_poll_that_straddles_the_guard_drop_never_reports_a_deadline`; the permit
and pin clauses wait for the route (U3b) and the dense lane (U3c) that hold
them.
Guarantee: After client cancellation the blocking worker is joined before the
request settles; the connection it holds stays held until the interrupted
read returns, then `read_on` releases it as the read completes, before the
worker is joined, so connection ownership ends with the read while
work-tracker ownership ends with the join; a panic inside the blocking
closure surfaces as its typed failure and still settles.
Check: `always` - a real client cancels a request whose handler is suspended
at `run_blocking` with no `select!` arm; the read reports exhaustion at a time
no later than the host's error publication for that channel; the projection
connection is held before cancellation and free after settlement; with the
budget derived from a token the test never cancels, the guard's drop alone
stops the read and classifies it as cancellation, including when a poll of
`SharedBudget::exhaustion` straddles the drop; a panicking closure yields
`BlockingFailure::Panicked` and the client sees one terminal error. `always`
because every cancelled request must drain its blocking work.
Fault/timing angle: The host aborts the handler future while the blocking
read runs; in the drop-only variant the guard's drop is the only path raising
the interrupt; a poll that reads the budget between the drop's two stores.
Required faults and enabling state: A real host and client; a held
search-projection read on the blocking pool; a request cancel frame; a panic
inside tracked work.
Confidence: medium - [evidence](evidence/route-permits-and-pins-outlive-client-cancellation.md).
The ordering witness compares the read's return time with the error
publication hook; permits and pins do not exist on this path yet.
Existing check: `crates/host-runtime/tests/dispatch.rs`
`cancel_waits_for_the_request_blocking_work` and
`a_blocking_work_panic_settles_as_one_internal_error`, status unaudited;
`crates/daemon/src/transform_unit/host_tests.rs`
`request_cancel_waits_for_committed_transform_and_releases_scratch`, status
unaudited.
Impact: Settling before the join would release a connection or permit while
work still uses it, or report a false completion.
Open questions:

- The route holds its `RequestBudget` guard across the `run_unit` join and the
  lifecycle pin inside the blocking closure; a holder census over those and
  the dense pins U3c adds is still to be written. (needs human input)

### route-authorization-precedes-materialization

Type: safety
Reachability: test-only
Status: active
Exercised: yes - `crates/daemon/tests/query_route_handler.rs`
`scope_harness_and_disable_are_decided_before_any_candidate_read` and
`a_route_whose_memory_is_off_is_disabled_under_an_installed_limit_set`.
Guarantee: A request naming another project root or an unbound session is
refused before the body is parsed; on a route whose memory is on, over a
ready store, a `harness` claim other than the route binding's is refused as
soon as the body is parsed,
before the limit set, the budget, any candidate row, or any payload byte is
read; the binding is the only authority and no request field grants scope. The
claim lives in the body, so on such a route a body that fails to parse is
refused as `invalid_params` whatever harness it names, and no protected work
runs on either path.
Check: `always` - on a daemon whose kernel holds rows, a foreign
`project_root` answers the kernel routes' `invalid`/`project_mismatch` state,
an unknown `session_id` answers a transport error, and on a route whose memory
is on a `harness` claim other than the bound one answers the `unauthorized`
terminal; there a claim equal to the bound harness and an absent claim both
pass to the next stage. `always`
because every request crosses the same entry.
Fault/timing angle: None; the decision is made on the bound route state before
any blocking work is admitted.
Required faults and enabling state: A bound route with a known harness, opened
while memory is on; a
second project root under the same parent; an installed limit set so the
harness check is the refusing stage.
Confidence: high - [evidence](evidence/route-authorization-precedes-materialization.md).
The route binds through `kernel_request_behind_switch`, whose scope check runs
before body parse and whose `RouteScope` carries the harness from the same
binding read, so the claim is compared against the binding the query then runs under, before the
limit set or the budget is read.
Existing check: `crates/daemon/tests/kernel_routes.rs` project-mismatch
assertions for `kernel.read` and `kernel.commit`, status unaudited.
Impact: A request could read another project's candidate rows or prose, or a
caller could name a harness to inherit its capability set.
Open questions: None.

### route-bounds-are-enforced-before-protected-work

Type: safety
Reachability: test-only
Status: active
Exercised: yes - `crates/daemon/tests/query_route.rs`
`each_bound_saturates_before_its_protected_work`,
`the_lexical_ranking_bounds_report_every_scope_they_skip`, and
`a_lane_that_cannot_run_degrades_the_answer_while_the_other_serves`,
`crates/daemon/src/query_route.rs`
`a_response_bound_below_the_empty_envelope_is_refused_at_installation`,
`crates/daemon/tests/query_route_exact.rs`
`an_exact_page_larger_than_one_kernel_batch_is_refused_at_installation`, and
`crates/daemon/tests/query_route_handler.rs`
`scope_harness_and_disable_are_decided_before_any_candidate_read`.
Guarantee: Every bound in `QueryRouteLimits` is checked before the work it
protects: query bytes before classification, the selector count and lexical
atoms against `probes` before any page or scan, the lexical qualifying
match count and rank budget before the engine ranks any probe, scan rows and
accepted rows inside the lexical lane, the fused union inside `fuse`, the validation batch
per kernel call, result rows and response bytes, which the memories take ahead of every
other entry (`crates/daemon/tests/query_route.rs#captured_rows_take_no_place_from_a_memory`), before each entry is
serialized and the response bytes against the envelope before any entry; an
absent limit set disables the route; a limit set the kernel could not serve,
whose `response_bytes` cannot hold the empty envelope, or whose
`response_bytes` exceeds `dispatch::MAX_WIRE_BODY_BYTES` is refused at
installation; the U3a bridge refuses an unapproved deadline ceiling.
Check: `always` - `result_rows = 1` materializes one entry and reports
`truncated` while the fused ranking keeps every entry; a 200-byte
`response_bytes` materializes fewer entries than the ranking holds and the
serialized body is at most 200 bytes; a `response_bytes` equal to
`QueryRouteLimits::response_floor` passes `validate` and a degraded envelope
over it ends the request as `lane_unavailable` with reason `response_bytes`;
`fused_union = 1` ends the request as `lane_unavailable` with reason
`fused_union` and the fusion phase is the last one reached; one exact page of
one row reports the exact lane `incomplete` with reason `page_bound`;
`validation_batch = 1` judges in several batches and returns the same entries;
`probes = 1` refuses two selectors as invalid before the exact lane reads a
page, so the exact phase is the last one reached, and
reports two prose atoms as the lexical lane `unavailable` while the exact lane
still serves; `lexical_accepted = 1` and `lexical_scan_rows = 1` report
`accepted_bound` and `scan_bound`; `lexical_qualifying_matches = 1` reads
every multi-match probe unranked and reports `common_terms`;
`lexical_rank_budget = 1` ranks no probe and reports `rank_budget`; a query
whose common probe and budget-skipped probe both apply reports `common_terms`
with `also: ["rank_budget"]`, so every skipped scope is named; a query over `query_bytes` is refused as
invalid at the handler and again by `classify`; a `validation_batch` over the
kernel's candidate maximum is refused by `set_query_route_limits` and installs
nothing; an `exact_page_rows` over that maximum is refused by `validate`, and
one equal to it answers a certified whole-request selector directly; a
`response_bytes` one below the floor is refused by `validate` with
the floor named, and one above the wire body maximum is refused with the
maximum named. `always` because each bound must hold on every request.
Fault/timing angle: None; saturation is reached by shrinking one limit at a
time on a fixed corpus.
Required faults and enabling state: A projection with more matching rows than
the shrunken bound; the `before_phase` hook to show which phase was not
reached.
Confidence: medium - [evidence](evidence/route-bounds-are-enforced-before-protected-work.md).
Every bound has a route-level witness; the approved values are not yet fixed.
Existing check: `crates/retrieval/tests/lexical_retrieval.rs` scan and accepted
bound tests, status unaudited; `crates/retrieval/tests/exact_lookup.rs` page
cursor tests, the object-format refusal in
`sha_prefix_enumeration_is_repository_and_algorithm_scoped_and_counts_complete_oids`,
and `a_page_refuses_a_projection_built_under_another_schema_or_analysis_identity`,
status unaudited; `crates/retrieval/src/exact/selector.rs`
`the_selector_bound_refuses_a_request_before_it_collects_one_more`, status
unaudited; `crates/retrieval/tests/fusion.rs` union bound
test, status unaudited.
Impact: An unbounded phase could read or serialize past the approved envelope
under one request's budget.
Open questions:

- The approved values for every limit are an RP2.9 item; the tests use
  test-local values. (needs human input)

### route-cancellation-is-observed-in-every-phase

Type: safety
Reachability: test-only
Status: active
Exercised: yes - `crates/daemon/tests/query_route.rs`
`cancellation_and_deadline_are_observed_in_every_phase` and
`a_healthy_query_completes_fused_in_the_oracles_order`;
`crates/daemon/tests/query_route_dense.rs`
`cancellation_and_deadline_during_the_dense_scan_end_typed_without_a_ranking`;
`crates/daemon/tests/query_route_handler.rs`
`the_query_is_embedded_by_the_lane_before_the_scan_and_the_lane_degrades_typed`.
Guarantee: The request budget is checked after the embedding await and at the
start of probe compilation, the exact scan, the lexical scan, the dense scan,
lane admission, fusion, revalidation, materialization, and response
construction; a cancellation or a lapsed deadline observed at any of them ends
the request with `cancelled` or `deadline` and no ranking.
Check: `always` - for each of the nine phases (the dense scan included), a
hook that cancels the budget's token when that phase begins yields
`Terminal::Cancelled`, and a hook that sleeps past a 600 ms remaining duration
yields `Terminal::Deadline`; in both halves the hook records the phases
reached and the target is the last one, so the terminal is attributed to that
phase; a healthy run visits the nine phases once each in order; a
cancellation raised inside the dense producer is the budget's verdict, and an
embedder that does not yield until the deadline has passed ends the request
before the scan is submitted. The revalidation check guards the kernel judging,
and the hook fires again before every later validation slice so a test can act
between slices. `always` because every phase transition performs the check.
Fault/timing angle: Cancellation between phases; the projection read's own
progress handler covers cancellation inside a statement, see
`route-sql-cancellation-is-request-local`.
Required faults and enabling state: A populated projection; the `before_phase`
hook; a `CancellationToken` behind `CancelSignal::observing`.
Confidence: high - [evidence](evidence/route-cancellation-is-observed-in-every-phase.md).
The phases are enumerated in `Phase` and each check is one call site.
Existing check: `crates/daemon/tests/request_budget_reads.rs` interruption
tests for a single read, status unaudited.
Impact: A phase without a check would run to completion under a dead budget
and could return a ranking the caller no longer waits for.
Open questions: None.

### route-cancelled-work-drains-within-approved-envelope

Type: liveness
Reachability: test-only
Status: active
Exercised: partial - the join-before-settle clause is covered by
`crates/daemon/src/request_budget/host_tests.rs`
`cancelling_a_suspended_handler_interrupts_the_held_read_and_joins_it_before_settling`,
and the connection-release clause by `crates/daemon/tests/query_route.rs`
`the_projection_connection_is_free_while_the_exact_lane_is_admitted`; the route's
own holders and the envelope bound are not yet measured.
Guarantee: Once a request is cancelled, the tracked blocking work that runs
its lanes finishes, the lifecycle pin and the projection connection it holds
are released, and the request settles within an approved fault-free envelope;
a permanently blocked read stays visible as unresolved work rather than being
settled early. The projection connection is held only while the lanes read
the projection; every kernel reader the exact lane takes is acquired after it
is released, so that lane never waits for a kernel reader while other
projection readers and writers wait for it. The lexical lane reads each
candidate's occurrence row just before the kernel judges it, and the dense
oracle judges each page it scores, both under the connection, so a lexical or
dense request holds the connection across its eligibility batches.
Check: `always` - the handler awaits `run_unit` with the budget guard alive
and drops the guard only after the join; the closure owns the pin for its
whole run; a second budgeted projection read placed by the `before_phase` hook
at the admission, fusion, and revalidation phases succeeds, so the connection
is free during every exact judgment; the lexical and dense lanes finish
before the admission phase. The envelope bound and a holder census
over the pin and the guard are not yet asserted. `always` because every
cancelled request must drain.
Fault/timing angle: Cancellation while the lanes hold the projection
connection; cancellation while the closure waits to pin the lifecycle.
Required faults and enabling state: A real host and client; a held projection
read; a pinned family; an approved drain envelope.
Confidence: low - [evidence](evidence/route-cancelled-work-drains-within-approved-envelope.md).
Only the ordering clause has a witness, and it runs on the bridge rather than
the route.
Existing check: `crates/host-runtime/tests/dispatch.rs`
`cancel_waits_for_the_request_blocking_work`, status unaudited.
Impact: A settle before the drain would release the connection or the pin while
a lane still uses it; an unbounded drain would hide a wedged read.
Open questions:

- The drain envelope is an RP2.9 number; until it is approved the record has
  no bound to assert. (needs human input)
- The dense oracle judges pages under the projection connection because its
  bounded top-K admits a row before the next page is read; releasing the
  connection would mean scanning up to `max_rows` vectors first and judging
  after, a change to `retrieval::dense::exhaustive`. (needs human input)

### route-candidate-ids-never-widen-scope

Type: safety
Reachability: test-only
Status: active
Exercised: yes - `crates/daemon/tests/query_route.rs`
`revalidation_excludes_retired_and_foreign_occurrences` and
`exact_lane_positions_and_bounds_count_only_eligible_rows`, and
`crates/daemon/tests/query_route_handler.rs`
`scope_harness_and_disable_are_decided_before_any_candidate_read`.
Guarantee: The request carries no occurrence identifiers, and both lanes and
revalidation judge every candidate under the route binding's project scope
before any position is assigned; an occurrence a lane reads is ranked only
when the kernel judges it eligible under that scope, so no identifier a caller
or a lane produces widens authorization, and a row the caller may not see
earns no lane position, no fused position, and no union slot. The exact
lane's `exact_page_rows` by `exact_pages` bound counts rows read, including
tombstoned and ineligible rows, because `exact::page` carries no scope and the
kernel judges only after the projection connection is released; `page_bound`
therefore reports that the read bound was reached, not that every unread row
would have been visible.
Check: `always` - a request body with an `occurrence_ids` field is refused
as invalid by `deny_unknown_fields`; under a foreign project scope the same
projection rows yield a `fused` answer with no entries because every lane
result is excluded before fusion; after one of two named objects is retired,
the surviving entries occupy positions `1..n` in both the exact lane and the
fused order, and a `fused_union` equal to the survivor count is not exceeded.
`always` because every lane hit is judged before ranking and every entry passes
revalidation.
Fault/timing angle: None.
Required faults and enabling state: A projection populated from one project;
a second `ProjectScope` that owns none of its rows; a retirement materialized
into the kernel's source descriptors while the projection keeps the rows.
Confidence: high - [evidence](evidence/route-candidate-ids-never-widen-scope.md).
The scope is taken from `RouteScope`, never from the body.
Existing check: `crates/daemon/tests/claim_eligibility.rs`
`retrieval_adapter_agrees_with_daemon_and_kernel_on_one_snapshot` foreign-scope
assertions, status unaudited.
Impact: A caller could name an identifier from another project and receive
its position or payload, or learn from a position gap how many rows of a named
object exist outside its scope.
Open questions: None.

### route-final-revalidation-precedes-every-result

Type: safety
Reachability: test-only
Status: active
Exercised: yes - `crates/daemon/tests/query_route.rs`
`revalidation_excludes_retired_and_foreign_occurrences` and
`revalidation_refuses_verdicts_joined_across_a_moved_kernel_snapshot`.
Guarantee: Every fused entry is judged by the kernel's budget-aware
eligibility adapter under the bound scope and destination after fusion and
before materialization, with every slice of one request judged at one kernel
snapshot and incarnation; an entry the kernel no longer admits is filtered out
without recomputing scores or positions; no retrieval-side verdict copy is
consulted.
Check: `always` - after a decision is retired in the kernel while the
projection still holds its rows, the same query returns strictly fewer
entries, every remaining entry was present before, and the answer is not
degraded; under a foreign scope every entry is excluded; a kernel commit
between two revalidation slices ends the request with `lane_unavailable` and
reason `snapshot_changed` rather than an answer. `always` because the filter
runs on every result set and every slice is compared with the first slice's
snapshot.
Fault/timing angle: The retirement lands between the projection snapshot and
the query; a commit lands between two revalidation slices.
Required faults and enabling state: A projection built from a kernel snapshot;
a later `retire_decision` commit materialized into the kernel's source
descriptors; a `validation_batch` of one and a commit placed by the
`before_phase` hook at the second revalidation check.
Confidence: high - [evidence](evidence/route-final-revalidation-precedes-every-result.md).
Each lane hands the candidate terms it was admitted with to revalidation, so
no projection read follows the lanes' read; `judge_tracked` judges them in
`validation_batch` slices and reports movement through `authority_moved`;
`Fused::filter` keeps positions, so a withheld entry leaves a gap in
`position`, which the specification accepts because positions are never
recomputed after fusion.
Existing check: `crates/daemon/tests/claim_eligibility.rs` retirement
assertions, status unaudited; `crates/retrieval/tests/fusion.rs` filter test,
status unaudited; `crates/retrieval/tests/lexical_retrieval.rs`
`a_snapshot_that_moves_between_admission_batches_stops_admission`, status
unaudited.
Impact: A retired or corrected occurrence could be returned with a live
position, or verdicts taken before and after a canonical change could be
joined into one answer.
Open questions: None.

### route-healthy-authorized-query-completes-fused

Type: liveness
Reachability: test-only
Status: active
Exercised: yes - `crates/daemon/tests/query_route.rs`
`a_healthy_query_completes_fused_in_the_oracles_order` and
`a_single_declared_lane_serves_and_no_lane_is_refused`;
`crates/daemon/tests/query_route_handler.rs`
`the_running_daemon_serves_the_route_from_its_converged_family`.
Guarantee: On a route whose memory is on, an authorized query over healthy lanes
with a sufficient budget returns a nonempty `fused` answer whose entry order
equals the U2 fusion of
the lanes' own rankings, with both declared lanes `complete`, the dense lane
`undeclared`, and raw scores retained per lane.
Check: `always` - over a projection populated from the daemon's kernel, the
route's entry order equals a hand-summed weighted RRF (`weight / (k +
position)` over the lanes' positions, unequal weights, `k = 7`, ties by
identifier bytes) computed in the test from rankings it builds directly with
`exact::page` and `lexical::retrieve`, so the oracle shares no code with
`fuse`; at least one entry carries an exact
contribution and one a lexical contribution; a selector-only query serves the
exact lane alone, a prose-only query the lexical lane alone, and a query that
declares no lane is refused as invalid. Through the handler, a daemon whose
lifecycle converged a family answers `fused` with both lanes `complete`.
`always` because every healthy request must complete.
Fault/timing angle: None.
Required faults and enabling state: A populated projection; an installed
limit set; a converged family for the handler path.
Confidence: medium - [evidence](evidence/route-healthy-authorized-query-completes-fused.md).
The handler-level witness serves an empty family: committing decisions after
convergence left the family behind the kernel's freshness limit in this
harness, so the nonempty oracle comparison is made at the `execute` level.
Existing check: `crates/retrieval/tests/fusion.rs` oracle tests, status
unaudited.
Impact: An always-refusing route would pass every safety record and serve
nothing.
Open questions:

- A handler-level nonempty answer needs a harness that catches the family up
  to decisions committed after convergence. (needs human input)

### route-required-context-failure-is-typed-and-terminal

Type: safety
Reachability: test-only
Status: active
Exercised: partial - `crates/daemon/src/query_route.rs`
`every_terminal_has_one_wire_code_and_the_response_names_it` fixes the closed
set and its codes; `crates/daemon/tests/query_route.rs`
`a_lane_that_cannot_run_degrades_the_answer_while_the_other_serves` drives a
failed exact lane (`no_checkpoint`) through the route with the lexical lane
serving, and
`a_stored_identifier_outside_the_contract_makes_the_lane_unavailable` drives a
corrupt stored identifier through the lexical lane (`identity`) with the exact
lane serving; no route stage raises `RequiredContextFailure` until the packing
integration lands.
Guarantee: The route's terminal set is closed - `unauthorized`, `deadline`,
`cancelled`, `lane_unavailable`, `required_context_failure`, `disabled` - each
with one wire code carried in a `terminal` response, and a required-context
failure raised by packing is one of them rather than a degraded answer.
Check: `always` - every variant maps to a distinct code and to a
`{"kind":"terminal","terminal":<code>}` response; a `lane_unavailable`
terminal carries a `reason` code; the failure of a non-dense lane for a
non-budget reason, including a stored occurrence identifier that is not the
contract spelling, is reported per lane as `unavailable` with a closed reason
code and the answer `degraded` while the other lane's ranking is served, and
every declared lane failing is `lane_unavailable`.
`always` because the set is the wire contract.
Fault/timing angle: None.
Required faults and enabling state: A packing stage that misses required
context, which U4 supplies.
Confidence: medium - [evidence](evidence/route-required-context-failure-is-typed-and-terminal.md).
The variant exists and is serialized; its producer does not.
Existing check: `crates/daemon/src/kernel_routes/state.rs` closed
`KernelOutcome` set, status unaudited.
Impact: A stringly or open terminal set would let a new failure reach the
harness untyped.
Open questions: None.

### route-rollback-disables-without-mutating-canonical-truth

Type: safety
Reachability: test-only - the clause on a route whose memory is off is
explicit-config-only: the plugins send `retrieval.query`, and a configuration
file turns memory off. A file that the daemon could not read whole, with no held
document of it, reaches it with no setting.
Status: active
Exercised: yes - `crates/daemon/tests/query_route_handler.rs`
`scope_harness_and_disable_are_decided_before_any_candidate_read`,
`the_running_daemon_serves_the_route_from_its_converged_family`,
`the_query_is_embedded_by_the_lane_before_the_scan_and_the_lane_degrades_typed`
and `a_route_whose_memory_is_off_is_disabled_under_an_installed_limit_set`, and
`crates/daemon/tests/kernel_routes.rs#a_route_whose_memory_is_off_answers_the_same_where_the_store_did_not_open`.
Guarantee: The route is disabled by removing its limit set; while disabled
every authorized request whose kernel store is ready receives the `disabled`
terminal and no canonical, projection, or lifecycle state is read or written
by the route; re-enabling installs a limit set and requires no data change. A
route whose memory is off answers `disabled` to every authorized request, with
its limit set installed or not.
Check: `always` - a fresh daemon answers `disabled`; a refused limit set
installs nothing; after limits are installed it serves; after
`set_query_route_limits(None)` it answers `disabled` again and the kernel's
tip and lease epoch are unchanged; after reinstalling it serves an answer
equal to the one before the disable and the kernel is still unchanged; a request
whose limits are removed while it waits for its embedding, and which neither its
budget nor a failed inference ends first, answers `disabled` with zero `run_unit`
submissions, also where the embedder refuses inside its share or outlasts it; on
a route whose memory is off it answers `disabled` with a limit set installed, and
where the store did not open.
`always` because the check is the first stage after the binding resolves, and
is made again before the scan is submitted; a scan that is already submitted
runs to its end.
Fault/timing angle: A request that arrives while the kernel store is starting
or unavailable is answered by the binding's `state` response before the limit
set is consulted, as on the `kernel.*` routes; the tests of the limit set run
against a ready daemon and do not cover that window. The limits are removed
during the embedding wait. A route whose memory is off answers ahead of the
store's state.
Required faults and enabling state: A converged family so the enabled answer
is `fused`; dense limits and a scripted embedder that still waits when the limits
are removed, once answering inside its share, once refusing inside it and once
outlasting it; a route opened while memory is off.
Confidence: high - [evidence](evidence/route-rollback-disables-without-mutating-canonical-truth.md).
For a request that arrives while the route is disabled, the path returns before
the budget is derived or the pin is taken; limits removed during the embedding
wait are seen behind it, before the scan is submitted.
`kernel_request_behind_switch` acquires the store handle, which reads the
store's phase and no canonical row.
Existing check: `crates/daemon/tests/search_replacement/disable.rs` family
disable tests, status unaudited.
Impact: A rollback that mutated canonical rows to match a projection would be
irreversible.
Open questions: None.

### route-query-embedding-completes-before-blocking-scan

Type: safety
Reachability: explicit-config-only - the host binary installs the production
limit set, which declares the dense lane, with no `#[cfg]` attribute
(`crates/daemon/src/bin/eidnara_host/serve.rs:1420-1422`), but a search reaches
the embedding only where a family is selected and the lane is ready. A selected
family needs the search index's two admission records, which a standard
installation does not hold (`docs/DECISIONS.md`, D60).
Status: active
Exercised: yes - `crates/daemon/tests/query_route_handler.rs`
`the_query_is_embedded_by_the_lane_before_the_scan_and_the_lane_degrades_typed`
and `crates/daemon/tests/query_route_dense.rs`
`dense_positions_follow_the_producer_and_the_fused_order_follows_the_oracle`.
Guarantee: When the dense lane is declared, the query text is embedded by the
daemon's own embedding lane as one tracked blocking step awaited in the
handler for at most the embedding's share of the request's budget, the budget is
checked once the wait ends, and only then is the scan unit that runs the lanes
submitted; the scan closure receives a finished vector or
a typed unavailability and never embeds; dense positions in the fused answer
equal the exhaustive producer's ranking and the fused order equals the U2
oracle.
Check: `always` - through the handler over a converged family and the test
engine, a query answers `fused` with the dense lane `complete`; an embedder
that sleeps past the share yields `fused` with the dense lane `unavailable`
(`slow`) and `degraded` true after exactly one embedding call and one `run_unit`
submission; one that does not yield until the deadline has passed yields the
`deadline` terminal after exactly one embedding call and zero submissions,
counted by the test runner; a request cancelled when the handler first reads its
cancellation yields `cancelled` at the budget's derivation with zero embedding
calls and zero submissions, and one cancelled inside the wait yields `cancelled`
ahead of the share after one embedding call and zero submissions; at the
`execute` level, over stored unit vectors, every dense contribution's position and
raw score equal the inner-product reference truncated to `k`.
`always` because every dense request crosses the same await.
Fault/timing angle: The embedding's share ends while the embedding step runs;
the scan unit must still be submitted, once. The deadline lapses before the step
yields; the scan unit must not be submitted afterwards.
Required faults and enabling state: A converged family; a scripted embedder
installed through `set_query_embedder_for_test`; stored vectors under the
fixture generation.
Confidence: medium - [evidence](evidence/route-query-embedding-completes-before-blocking-scan.md).
The ordering is enforced by control flow in `handle_retrieval_query`; the
witness counts scan submissions on the test runner and observes the
embedder's call count, not the thread the embedding ran on.
Existing check: `crates/retrieval/tests/dense_oracle.rs` reference-prefix
tests, status unaudited.
Impact: Embedding inside the scan closure would hold the projection
connection through a native call and hide the embedding's share of the budget
from the phase checks.
Open questions: None.

### route-dense-unavailable-degrades-typed-within-deadline

Type: safety
Reachability: explicit-config-only - as
`route-query-embedding-completes-before-blocking-scan`: the same embedding step
of the same request.
Status: active
Exercised: yes - `crates/daemon/tests/query_route_dense.rs`
`an_unavailable_embedding_lane_degrades_to_a_nonempty_exact_and_lexical_answer`,
`producer_corruption_is_typed_while_a_foreign_query_shape_degrades_the_lane`,
`a_request_without_prose_leaves_a_ready_dense_lane_undeclared_and_runs_no_producer`,
`a_ready_dense_lane_serves_alone_when_the_lexical_lane_refuses_the_prose`,
and `a_coverage_shortfall_and_a_row_bound_leave_the_dense_lane_incomplete`;
`crates/daemon/src/query_route.rs`
`a_lane_that_is_not_ready_is_an_unavailability_never_a_fault`;
`crates/daemon/tests/query_route_handler.rs`
`the_query_is_embedded_by_the_lane_before_the_scan_and_the_lane_degrades_typed`,
`a_selector_only_request_is_never_embedded_and_leaves_the_dense_lane_undeclared`,
`an_artifact_fault_during_inference_is_embedding_failed_and_the_lane_is_disabled_after`,
`a_search_answers_its_other_lanes_where_the_embedding_call_outlives_its_budget`,
`searches_queued_behind_a_held_call_wait_their_own_share_on_the_shipped_lane`,
and
`a_query_the_dense_lane_alone_can_serve_is_no_lane_where_that_lane_is_busy_or_slow`;
`crates/host-runtime/src/local_embeddings/mod.rs`
`queries_and_batch_texts_share_one_native_call_at_a_time` (a full query queue
is `LaneBusy`) and
`a_timed_out_query_keeps_its_grant_and_permit_until_the_native_call_returns`
(the component reports `LaneBusy` when the wait reaches the deadline it was
given; the route passes its own request deadline and ends its wait at the
embedding's share, ahead of it, so the lane degrades as `slow`, as
`a_search_answers_its_other_lanes_where_the_embedding_call_outlives_its_budget`
asserts).
Guarantee: An embedding lane that is busy (its query queue is full when the
query asks to wait), starting, disabled, or failing, that refuses the input, or
whose call has not returned at the end of the embedding's share of the request's
budget, is never reported as dense completion; where the exact or the lexical
lane serves, the answer is `fused` within the original deadline and reports the
dense lane `unavailable` with a closed reason, `slow` for that call and
otherwise taken from the lane's typed refusal; where the scan judges every
declared lane and none holds a ranking, the request ends as `lane_unavailable`
with reason `no_lane` and carries no lane report; a
budget that has lapsed when the wait ends, or
that lapses in the scan, is still `deadline`; a request without prose outside its
selector mentions is never embedded and leaves a ready dense lane `undeclared`;
inference whose failure the handler sees before the share ends, including an
artifact the backend declares unusable, a memory's stored vector that fails the layout,
and a lane-level cancellation end the request as their own typed outcomes, never
as a degraded success.
Check: `always` - for each unavailability reason and a query that another lane
serves, the answer is `fused`,
`degraded`, nonempty, carries no dense contribution, and the budget is not
exhausted; a wrong-shaped query vector degrades the lane as `query_shape` while
the other lanes serve; a memory's zero-norm stored vector ends the request as
`lane_unavailable`/`dense_corruption`; a faulted embedder ends it as
`lane_unavailable`/`embedding_failed`; an engine that answers one inference
with an artifact fault ends that request as `embedding_failed` and the next
request reports the lane `disabled`; a selector-only request, at the `execute`
level with a ready lane and through the handler with a counting embedder,
reports the dense lane `undeclared`, carries no dense contribution, and makes
no embedding or producer call; punctuation alone outside the mentions is not
prose (`!!!` is refused as no probe, `id:rule,id:other` serves with the dense
lane `undeclared`); a request of more `id:` selectors than `probes` and one
cancelled before its embedding step starts make no embedding call; no producer
runs when the lane is unavailable; a prose query that names no object and that
the lexical lane refuses is served by a ready dense lane alone, `degraded`, and
through the handler ends as `no_lane` where that lane is `busy` or `slow`;
`no_lane` is answered only when every declared lane fails; a memory's live
row without a vector leaves the lane `incomplete` with reason
`coverage_shortfall` and a `max_rows` of one leaves it `row_bound`, both
degraded; a NaN tolerance is refused at installation; a budget that has lapsed
when the wait for the embedding ends is `deadline` even when the embedder also
faulted.
`always` because every dense request classifies its lane.
Fault/timing angle: An inference that outlasts the embedding's share of the
request's budget; the other lane states are driven directly.
Required faults and enabling state: A populated projection with vectors; the
`DenseLane::Unavailable` input; a scripted embedder for the handler path; an
engine scripted to fail one inference, and one that holds a call; a corrupt
stored vector; for `no_lane`, in one request, a prose query of more atoms than
`probes` that names no object beside an embedding lane that is `busy` or `slow`.
Confidence: high - [evidence](evidence/route-dense-unavailable-degrades-typed-within-deadline.md).
Existing check: `crates/host-runtime` local-embeddings busy and disabled
tests, status unaudited.
Impact: A busy lane reported as `deadline` would blame the caller's budget; an
artifact fault reported as `busy` would count a disabled lane as saturation in
the RP2.9 retry calibration; a selector-only lookup embedded and scanned would
fuse a ranking over selector syntax into a direct answer and spend the lane's
inference permit on it; a corrupt vector served as a degraded success would
rank rows over bytes the generation does not own.
Open questions:

- Whether a bounded retry inside the deadline should replace at-once
  degradation for `busy` is an RP2.9 calibration item; the route implements
  at-once. (needs human input)

## Relationship map

The derivation record is the precondition for the other two: the deadline and
flag it mints are what the progress handler and the acquisition poll observe,
so a re-derived or transport-supplied budget would make the request-local and
join-before-settle checks pass against the wrong deadline. The request-local
record constrains the connection while a request owns it and after its read
returns; the join record constrains the worker and the ledger charge after the
host aborts the handler, and hands the connection back through the same
`read_on` release the request-local record relies on. Neither later record
proves the derivation is unique, and the derivation record says nothing about
what a leaked handler or an early settlement would do; each guarantee needs
its own check. The permit and pin clauses of the join record wait on state the
route and dense lane add, and will not change the other two records.

The route records sit on top of the three budget records rather than beside
them. Authorization, bounds, and rollback are decided before any protected
work, so they hold whether or not a budget is derived; the every-phase
cancellation and drain records are the route-level reading of the
request-local and join records, observed through `before_phase` instead of
the connection; the candidate-scope and final-revalidation records are
independent of the budget entirely and constrain what a completed request may
return. A change to the budget records moves the route's cancellation and
drain evidence and nothing else.
