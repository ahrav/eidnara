# Cache-state load and commit surface

This lens records what the per-turn `transform` pass reads from and writes to
`cache_state`, `pass_trace`, and `history_summarizer_side_channel_outbox`, and what any
change to that traffic must preserve. Discovery baseline is
`913234433ae36a80a6e22c6aac14c7f9aab74386`, 2026-09-10. Live anchors are
checked against the PR 509 worktree on 2026-09-12; the outbox delivery
paragraphs describe that tree, and the baseline design they replaced is
named where it matters. It is analysis only; no test ran and nothing outside
this file changed. Fencing, `synchronous=FULL`,
snapshot isolation, and CAS obligations stay with the [memory-store][ms-catalog]
and [shared-primitives][sp-catalog] catalogs; callback batching boundaries stay
with [S2][s2]; prepared-field audit ownership stays with [R1][r1], [R2][r2],
and [R3][r3]. This lens adds the pass-level ordering of loads and commits, the
scalar-read equivalence, the pass-trace contract, the outbox delivery contract,
and the `meta` preparation contract.

One pass touches `cache_state` through [`MemoryStore::load`][load], which
runs [`CACHE_STATE_FULL_SELECT`][full-select] in one deferred read
transaction ([`with_conn`][with-conn]) and deserializes both `core_state` and
[`ModuleMeta`][meta-struct] with serde. The handler loads before the transform
for the [projection-cache epoch][epoch-read] and for
[`history_summarizer_active`][active], inside the transform through
[`load_transform_snapshot`][snapshot] (whose [implementation][snapshot-impl]
reads the row and the overlay tables in one read transaction), and after the
transform inside [`prepare_history_summarizer_fire`][prepare], whose `loaded` feeds the
[`record_no_fire`][no-fire] CAS write with `loaded.row_version` and gates on
[`pending_rewrite`][meta-pending]. The Emergency95 arm adds a [final load][floor-b]
of [`publication_floor_ordinal`][meta-floor], compares it with the floor from
[ahead of the last transform][floor-a], and may [rerun the transform][rerun],
which loads the floor ahead of itself. A CAS conflict
[reruns `apply_once`][cas-retry], which reloads before the
[main commit][main-commit]. Every durable write runs through
[`with_conn_fenced`][fenced]: fence precheck, [`synchronous=FULL`
pin][pin-sync], IMMEDIATE transaction, [fence claim][claim-fence], commit.
[`PreparedWrite::execute`][pw-execute] wraps that and appends audit rows in
[`persist_audit`][audit] for every recorded scan, each keyed by an
[opaque id][opaque-id], so a [`trace_pass_received`][received] call is a
fenced, fsynced transaction that also inserts `scan_batches`, `field_scans`,
and `scan_owner_copies` rows under the `pass_trace` owner. The pass also runs
[`trace_pass_completed`][completed] after the response is built, on stable
passes [`trace_pass_stable`][stable] from inside the transform, and on failure
[`trace_pass_rejected`][rejected]. All four write the
[`pass_trace` table][pass-trace-sql] read back by [`load_pass_trace`][load-trace].
[`commit_transform`][commit] already upserts `pass_trace` in the commit
transaction for divergence and scheduler history but leaves `receive_count`
untouched on conflict and initializes it to `0` on a fresh insert.

The history_summarizer outbox drain runs [before the transform][drain-call] on every
pass with per-kind limit 32. [`drain_history_summarizer_side_channels`][drain] first
[sweeps rows an earlier build marked delivered][delete-all], gated by a read
that finds any, then per kind loads due rows in a read transaction and
delivers each row by inserting the target row and [deleting the outbox
row][retire] in [one fenced transaction][deliver], guarded by
`delivered_at_ms IS NULL`. The baseline marked the row in that transaction and
deleted it in a second one; the [doc comment][drain-doc] states the
one-transaction design. Rows are [enqueued][enqueue] by the publish
transaction into the [outbox table][outbox-sql], whose primary key is the
delivery identity and whose [due index][idx-due] serves the pending count. The
same drain also runs [after a history_summarizer publish][publish-drain] on the
history_summarizer task, so two drainers can overlap on one session. The `meta` blob is
stored through [`json_content`][json-content] under the
[`DurablePreserveIdentities`][policy] policy, which parses with
[`parse_json_with_unique_names`][unique], validates keys, walks and redacts a
clone, and [returns the original input bytes][clean-branch] when nothing
changed. Scalar fields go through [`prepare_field`][prepare-field] instead, and
every prepared text is bounded by [`MAX_DURABLE_TEXT_BYTES`][max-text].

## Candidate properties

### post-commit-pass-reads-observe-own-commit

- Type: safety
- Check: `always` - Within one pass, every `cache_state` read that executes
  after `commit_transform`, `descend_lineage`, `truncate_history_segments_for_revert`,
  or an awaited history_summarizer firing observes a `row_version` at least as new as
  the one that work returned, and any CAS write derived from that read uses
  that `row_version`. `always` because the daemon consumes those reads on
  every committing pass, not only under a fault.
- Guarantee: Consolidating loads never hands a pre-commit snapshot to a
  consumer that runs after the pass's own durable write.
- Rationale: [`prepare_history_summarizer_fire`][prepare] loads after
  [`run_transform`][run] returns and passes `loaded` into
  [`record_no_fire`][no-fire], which commits `last_no_fire` under
  `loaded.row_version`. A pre-commit `loaded` makes that CAS fail silently
  (`let _ =`), so the skip reason is never persisted. The same `loaded` supplies
  `core.frozen_units` to `projected_post_drop_percentage` and the
  `fold_is_only_reclaim` debug assertion, and `meta.pending_rewrite`,
  `meta.history_summarizer.*`, and `meta.ordinal_continuation_base` to fire gating. The
  Emergency95 arm holds `publication_floor_ordinal` from [ahead of the transform][floor-a]
  and reads it [again after history_summarizer work][floor-b]; the two must stay distinct
  because the comparison is the rerun trigger. Inside the transform, the
  lineage-switched path [loads][descent-load], [descends][descend], and then
  takes the [snapshot][snapshot], and the revert path [truncates][truncate] and
  then [reloads history_segments][truncate-reload]. On CAS conflict the
  [retry loop][cas-retry] reruns `apply_once`, which reloads.
- Fault/timing angle: A consolidation reuses a snapshot taken before
  `commit_transform` for a consumer placed after it, or reuses the first
  `run_transform` snapshot for an Emergency95 rerun after an inline firing.
- Required faults and enabling state: A pass that commits, then reaches
  `prepare_history_summarizer_fire` with a new no-fire reason; an Emergency95 pass with
  a publication landing between the transform and the floor check; a CAS
  conflict injected between snapshot and commit.
- Reachability: default-production - the handler path at
  [lib.rs:8180-8443][handler] runs for every transform request;
  `compaction_enabled` defaults to `true` ([config.rs:121][cfg-compaction]).
  The Emergency95 arm needs usage at or above the emergency threshold.
- Existing check: [`no_fire_reason_is_durable_change_gated_and_cleared_by_fire`][t-no-fire]
  asserts `last_no_fire == Some("no_models")` after one pass and an unchanged
  `row_version` after a repeated reason, which fails if the post-commit load
  is replaced by a pre-commit one (unaudited).
  [`handler_emergency_refolds_when_active_run_publishes_before_live_wait_capture`][t-emergency]
  uses the [`between_transform_and_prepare`][hook] hook (unaudited).
  [`handler_delta_boundary_divergence_recut_retries_cas_without_stale_projection`][t-cas]
  covers the CAS rerun (unaudited).
- Open questions:
  - Which of the three pre-commit loads (epoch, `history_summarizer_active`, snapshot)
    may share one snapshot? Merging them removes a window in which the
    projection-cache epoch is read before a concurrent recut; the specification
    should state whether closing that window is intended. (needs human input)

### pre-commit-scalar-projection-matches-full-deserialize

- Type: safety
- Check: `always` - For every stored `meta` text, a scalar projection of
  `revert_epoch` and `history_summarizer.state` returns the same value as
  `serde_json::from_str::<ModuleMeta>(meta)` when that deserialization
  succeeds, and when it fails, or when `core_state` fails to deserialize, the
  consumer takes the same conservative branch it takes today (`None` for the
  projection cache, `false` for `history_summarizer_active`). `always` because these
  reads sit on every pass.
- Guarantee: A narrow read never selects a projection-cache entry or clears a
  history_summarizer veto that the full load would not.
- Rationale: [`revert_epoch`][meta-epoch] and [`history_summarizer`][meta-history_summarizer]
  carry `#[serde(default)]`, and [`HistorySummarizerDurableState::state`][hds-state]
  does too, so an absent key deserializes to `0` or `Idle` where a JSON path
  extract returns NULL. [`HistorySummarizerPhase`][phase] serializes with
  `rename_all = "snake_case"`, so the stored strings are `idle`, `firing`,
  `awaiting_producer`, `validating`, `publishing`, matching `as_str`. An
  unknown string or a `null` under `revert_epoch` fails serde but not a path
  extract. Today [`lookup_full_projection_cache`][epoch-read] and
  [`expand_transform_tail_delta`][epoch-read-delta] map any load error to
  `None`, and [`history_summarizer_active`][active] maps it to `false`; a corrupt
  `core_state` column trips both because [`load`][load] decodes both columns.
  The comment at [lib.rs:4208][epoch-comment] states why the epoch must be the
  persisted one. `ModuleMeta` has no `deny_unknown_fields` and no `flatten`, and
  `revert_epoch` grows by `saturating_add`, so the SQLite integer range is not
  a practical concern but belongs in the equivalence statement.
- Fault/timing angle: none; the divergence is a data-shape difference, not an
  interleaving.
- Required faults and enabling state: Rows whose `meta` lacks `revert_epoch`
  or `history_summarizer`, rows with an unknown `history_summarizer.state` string, rows with
  `null` under `revert_epoch`, and rows whose `core_state` is not valid JSON.
- Reachability: default-production - both reads run on the ordinary handler
  path; the delta-request read needs a `tail_delta` request.
- Existing check: none found for equivalence between a narrow read and the
  full load, and none found for `Handler::history_summarizer_active` reading durable
  state. The seven in-transaction users of
  [`CACHE_STATE_META_SELECT`][meta-select] all deserialize the whole
  `ModuleMeta` as their predicate source and are not scalar reads.
- Open questions:
  - Must the narrow read fail the same way on a corrupt `core_state`, or is a
    meta-only read allowed to proceed? (needs human input)
  - Does SQLite's JSON path extraction return the first or the last duplicate
    key? Unresolved; only relevant if a writer bypasses
    `parse_json_with_unique_names`. No such writer of caller-influenced `meta`
    was found; [`reset_session_for_recomp`][recomp] writes a self-generated
    `ModuleMeta` without scanning.

### pass-receive-breadcrumb-is-recorded-once-per-pass-before-outcome

- Type: safety
- Check: `always` - For each transform request that reaches the handler after
  admission, `pass_trace.receive_count` increases by exactly one and
  `last_received_at_ms` is set, whether the transform later commits, stays
  stable, or is rejected; `reject_count` increases by exactly one on a
  rejection while `cache_state.row_version` is unchanged; `first_divergence`
  is NULL after a rejected pass; and `scheduler_history` gains exactly one
  observation per accepted pass, from either `trace_pass_stable` or
  `commit_transform`, never both. `always` because status, health, and the
  plugin display read these counters on every request.
- Guarantee: The receive breadcrumb is independent of the pass outcome and of
  the cache-state CAS.
- Rationale: [`trace_pass_received`][received] runs before
  [`run_transform`][run], sets `first_divergence = NULL`, and bumps
  `receive_count`. A rejected transform runs only
  [`trace_pass_rejected`][rejected-call]; no commit occurs. The [`PassTrace`
  doc][passtrace-doc] states the counters exist so a rejected pass leaves a
  trail without advancing `row_version`. [`commit_transform`][commit-trace]
  initializes `receive_count` to `0` on a fresh insert and leaves it alone on
  conflict, so a fold that runs the bump inside the commit records nothing for
  rejected passes and nothing for stable passes, which have no commit
  transaction at all ([`record_stable_pass_trace`][stable-call] runs only when
  `!committed`). Consumers: [session status][status-read] and
  [health][health-read] JSON, the `newest_pass_at` age computation at
  [lib.rs:6309-6320][age], and the plugin's `Passes: N received, M rejected`
  line at [command-handler.ts:378-382][plugin]. No scheduler decision reads
  `pass_trace`; [`load_pass_scheduler_history`][sched-history] has one
  non-store caller and it is a test at [transform.rs:13552][sched-test].
- Fault/timing angle: A fold moves the bump after `run_transform`, so a
  rejected or stable pass under-counts, or a rerun Emergency95 pass
  double-counts if the bump is attached to every commit.
- Required faults and enabling state: A transform that rejects (ordinal
  violation); a stable pass; an Emergency95 pass that reruns and commits
  twice; a fresh session whose first pass commits.
- Reachability: default-production - every transform request.
- Existing check: [`transform_success_records_received_and_completed_trace`][t-success],
  [`repeated_rejects_increment_trace_and_overwrite_last_error`][t-repeat],
  [`sequential_failing_passes_trace_every_reject_while_cache_state_stays_frozen`][t-frozen],
  [`status_and_health_surface_pass_trace_for_rejected_sessions`][t-status],
  [`pass_trace_upserts_counts_and_caps_errors`][t-upserts],
  [`scheduler_trace_records_every_pass_and_preserves_variable_arm_state`][t-sched]
  (all unaudited). None found for `first_divergence` being NULL after a
  rejected pass, and none found for `receive_count` after an Emergency95 rerun.
- Open questions:
  - Is under-counting rejected passes an acceptable semantic change, or must
    the receive breadcrumb keep a home on the reject and stable paths? The
    existing tests encode `receive_count == reject_count` after rejects.
    (needs human input)
  - The `session_id` scan for `pass_trace` is owned by the `pass_trace` owner
    under `transform_diagnostics`; a fold moves it under `cache_state`. R3's
    owner-relationship normalization decides whether that is a change.

### pass-trace-write-stays-outside-the-cache-cas

- Type: safety
- Check: `always` - A `pass_trace` write never changes `cache_state` and a
  `pass_trace` failure never aborts an otherwise valid cache commit, unless
  the specification states the new coupling. `always` because the daemon
  ignores trace-write errors with `let _ =` on every call site.
- Guarantee: Diagnostics cannot veto or enlarge the state commit.
- Rationale: Every trace call site discards its result
  ([8215][received-call], [8289-8296][rejected-call], [8521][completed-call],
  [1823-1847][stable-call]). The doc comments on [`trace_pass_received`][received-doc]
  and [`trace_pass_completed`][completed-doc] state that these writes stay
  outside the fenced cache-state transaction so they cannot contend with,
  extend, or alter CAS semantics. Folding the bump into `commit_transform`
  makes a `pass_trace` constraint failure or a `session_id` identity refusal
  abort the state commit, which is the coupling the comments exclude. The
  identity refusal is already reachable: a secret-bearing `session_id` on a
  known session is [tolerated by the trace write][flagged] only because the
  row exists.
- Fault/timing angle: A `pass_trace` statement error inside the fused
  transaction rolls back the cache-state row.
- Required faults and enabling state: Inject a failure into the `pass_trace`
  upsert (constraint or fault point) during a committing pass and compare the
  cache-state outcome with the baseline.
- Reachability: default-production.
- Existing check: [`pass_trace_refuses_a_new_secret_session_and_keeps_tracing_a_stored_one`][t-secret]
  covers the identity gate (unaudited). None found for a `pass_trace` failure
  beside a successful cache commit.
- Open questions:
  - If the fold is accepted, which of the two comments is rewritten, and what
    replaces the "never contends with the pass commit" promise? (needs human
    input)

### side-channel-row-delivers-exactly-once

- Type: safety
- Check: `always` - For every `history_summarizer_side_channel_outbox` row, the target
  table receives exactly one row for it across all drains, restarts, and
  overlapping drainers, and the outbox state change that retires the row
  commits in the same transaction as the target insert. A delivery whose
  outbox row is no longer pending when its transaction runs must roll back its
  target insert. `always` because [`history_segment_events`][events-insert] and
  [`user_memory_candidates`][obs-insert] are plain inserts with no dedupe;
  only [`primer_candidates`][primer-insert] upserts.
- Guarantee: The outbox row is the only duplicate guard for events and user
  observations.
- Rationale: [`deliver_history_summarizer_side_channel`][deliver] inserts the target
  and calls [`retire_history_summarizer_side_channel_tx`][retire] in one fenced
  transaction; the retirement is a `DELETE` under `delivered_at_ms IS NULL`
  that requires `changed == 1` and returns an error otherwise, which rolls the
  fenced transaction back. [`load_due_history_summarizer_side_channels`][load-due]
  selects only `delivered_at_ms IS NULL`, so a retired row is absent rather
  than marked and nothing remains for a restart to redeliver; the [drain
  start][drain] sweeps rows an earlier build marked without deleting. The
  publish task also [drains after a publish][publish-drain], so two drainers
  can load the same due row; the loser's delete affects zero rows and its
  insert rolls back. The baseline marked in the delivery transaction and
  deleted in a second one, leaving a crash window between the two commits.
  [`history_summarizer_side_channel_status`][status-sc] counts pending as
  `delivered_at_ms IS NULL`, so retiring by delete keeps the pending count
  unchanged.
- Fault/timing angle: An injected failure between the target insert and the
  retirement; two drainers overlapping on one session; a target insert
  failing after the outbox state change in a reordered transaction.
- Required faults and enabling state: A published firing with events, primers,
  and user observations; a failure injected inside the delivery transaction
  after the insert; a second drainer that read the row before the first
  retired it.
- Reachability: default-production for the drain call
  ([lib.rs:8208-8212][drain-call]); explicit-config-only for row delivery, because
  outbox rows come from [`publish_history_summarizer_chunk`][publish] and firing
  requires a configured `model_chain` ([config.rs:119][cfg-models],
  [`no_models` gate][no-models]); `user_observation` rows further require
  `user_memory_collection_enabled` ([config.rs:126][cfg-user-mem]).
- Existing check: [`history_summarizer_side_channel_outbox_recovers_after_restart`][t-restart]
  covers fail, reopen, redeliver once (unaudited).
  [`history_summarizer_side_channel_faults_are_isolated_and_retryable_per_kind`][t-faults]
  covers one failed kind and a later successful retry (unaudited). None found
  for a crash between mark and delete, and none found for two overlapping
  drainers.
- Open questions: None.

### side-channel-drain-honors-order-backoff-and-isolation

- Type: safety
- Check: `always` - A drain visits kinds in the order `event`, `primer`,
  `user_observation`; within a kind it delivers due rows ordered by
  `firing_seq, source_start, source_end, item_index` up to
  `min(per_kind_limit, 32)`; a row is due only when
  `next_attempt_at_ms <= now_ms`; a failed delivery increments
  `attempt_count`, sets `next_attempt_at_ms = now + 1000 * 2^min(attempt, 6)`
  capped at 60000, and stores the error capped at 2000 characters; a failure
  in one kind does not stop other kinds; the first bookkeeping error is
  returned after the loop completes. `always` because these rules define
  which rows a pass touches.
- Guarantee: Drain scheduling and retry shape are unchanged by the transaction
  restructuring.
- Rationale: [`HISTORY_SUMMARIZER_SIDE_CHANNEL_KINDS`][kinds], the [drain loop][drain],
  the [due query][load-due] with its `INDEXED BY` order index
  ([baseline.sql:531-535][idx-order]), and
  [`record_history_summarizer_side_channel_failure`][failure] fix these values.
- Fault/timing angle: An empty-drain shortcut that skips the leftover delete,
  or a delete-in-place that changes which rows count as pending for the next
  pass.
- Required faults and enabling state: Multiple rows per kind across two
  firings, an injected failure on one kind, and a `now_ms` before and after
  the computed `next_attempt_at_ms`.
- Reachability: default-production for the empty drain; explicit-config-only
  for populated drains, as above.
- Existing check: [`history_summarizer_side_channel_faults_are_isolated_and_retryable_per_kind`][t-faults]
  covers isolation and one retry with `now_ms = i64::MAX` (unaudited). None
  found for ordering across firings, for the per-kind limit, or for the
  backoff schedule values.
- Open questions: None.

### meta-json-preparation-scans-every-persisted-byte

- Type: safety
- Check: `always` - For the `meta` text handed to `json_content`, the stored
  bytes are either byte-identical to `serde_json::to_string(meta)` when no
  substitution occurred, or the serialization of the redacted tree; a
  duplicate object name at any depth refuses the write; every object key is
  bound-checked and scanned; a detected value under an identity or integrity
  key refuses the write; a protected key with a container value refuses; a
  protected scalar substitutes and records a detection; and the recorded scan
  for field `meta` carries the same detections as the walk observed. `always`
  because every committing pass runs this path.
- Guarantee: No byte reaches the `meta` column that the scanner did not walk,
  and the audit receipt matches the bytes stored.
- Rationale: `commit_transform` serializes `meta` and hands the text to
  `json_content` at [lib.rs:8934-8943][commit-meta]. The [comment][unique-doc]
  on [`parse_json_with_unique_names`][unique] states the security invariant:
  `serde_json::Value` keeps only the last duplicate name, so an earlier
  secret-bearing value would bypass `prepare_value` and persist when the
  [unchanged-input branch][clean-branch] returns the original bytes. That
  branch is why byte identity holds when clean and why duplicate refusal is
  load-bearing. [`validate_json_keys`][keys] scans keys,
  [`prepare_value`][prepare-value] applies the key-directed policy, and
  [`record_observed_scan`][record-scan] attaches the detections under action
  `substitute`. No reader compares `meta` bytes; every reader deserializes
  ([`load`][load], the [meta-select users][meta-select]), and the transform
  compares values ([`meta != loaded.meta`][value-compare]). The workspace
  `serde_json` has `raw_value` only ([Cargo.toml:45][serde-feat]), so a
  re-serialized `Value` orders keys alphabetically, unlike struct order.
- Fault/timing angle: A single-pass redaction that streams input and returns
  the original bytes for an unchanged prefix while a later duplicate name
  shadows an earlier value; or one that substitutes without recording the
  detection.
- Required faults and enabling state: `meta` text with duplicate names at top
  level and nested; a secret in a `BTreeMap` key such as
  `block_identity_by_mid`; a secret under an integrity-named field such as
  `tail_hygiene_baseline.content_signature`; a protected key holding an
  object; and a clean `meta` compared byte-for-byte with the stored column.
- Reachability: default-production - every `commit_transform`.
- Existing check: [`duplicate_json_object_names_are_refused`][t-dup],
  [`a_key_directed_substitution_records_its_own_detection`][t-keydir],
  [`a_protected_key_holding_a_container_is_refused`][t-container],
  [`preserved_json_identities_do_not_exempt_integrity_fields_credential_names_or_nested_values`][t-preserved],
  [`cache_state_redacts_payloads_preserves_existing_ids_and_rejects_integrity`][t-cache-redact]
  (all unaudited). None found for byte identity of a clean stored `meta`
  against `serde_json::to_string(meta)`, and none found for a secret inside a
  `BTreeMap` key of `ModuleMeta`. The canonical policy records are
  [preserved-identity-name-does-not-exempt-its-value][ms-preserved] and
  [refused-durable-write-leaves-no-row-and-no-receipt][ms-refused].
- Open questions:
  - Must a redacted `meta` keep today's alphabetical key order, or is any
    deserializable form acceptable? No reader depends on order. (needs human
    input)

### foreign-write-lands-between-pass-loads

- Type: reachability
- Check: `sometimes` - During a campaign, at least one pass observes a
  `row_version` in its post-commit read that differs from the `row_version`
  its transform committed, because another actor (history_summarizer publish, wrapup
  recut, or state sync) committed in between. `sometimes` rather than
  `reachable` because the branch lines execute on every Emergency95 pass while
  the interleaving that makes the first property meaningful may never occur.
- Guarantee: The campaign exercises the state that distinguishes
  one-load-per-pass from per-consumer loads.
- Rationale: The rerun logic at [lib.rs:8434-8453][floor-b] exists for this
  interleaving. Without it, a single-load design and the current design are
  indistinguishable.
- Fault/timing angle: The window between `commit_transform` and
  `prepare_history_summarizer_fire` or the floor check.
- Required faults and enabling state: A concurrent publish or recut committed
  through a second handle inside that window; the
  [`between_transform_and_prepare`][hook] test hook is the existing seam.
- Reachability: default-production for the code; the interleaving needs a
  concurrent history_summarizer task or an external writer.
- Existing check: [`handler_emergency_refolds_when_active_run_publishes_before_live_wait_capture`][t-emergency]
  constructs the interleaving through the hook (unaudited).
- Open questions: None.

## Existing checks

| Check | Source condition | Status |
| --- | --- | --- |
| [`no_fire_reason_is_durable_change_gated_and_cleared_by_fire`][t-no-fire] | post-commit load feeds `record_no_fire` CAS; repeated reason leaves `row_version` unchanged | unaudited |
| [`handler_emergency_refolds_when_active_run_publishes_before_live_wait_capture`][t-emergency] | publication between transform and prepare triggers rerun | unaudited |
| [`handler_delta_boundary_divergence_recut_retries_cas_without_stale_projection`][t-cas] | CAS conflict reruns `apply_once` with a fresh load | unaudited |
| [`transform_snapshot_resists_commit_between_state_and_overlay_reads`][t-snap-resist] | one read transaction pins `cache_state` and overlays | unaudited |
| [`transform_snapshot_keeps_row_version_and_overlays_from_one_commit`][t-snap-keeps] | snapshot row_version matches overlays from the same commit | unaudited |
| [`transform_cas_conflict_leaves_every_overlay_table_empty`][t-cas-empty] | CAS loser commits no overlay rows | unaudited |
| [`competing_pass_counter_survives_direct_primary_lifecycle_and_reopen`][t-counter] | CAS loser rejected; state survives reopen | unaudited |
| [`transform_success_records_received_and_completed_trace`][t-success] | success: received then completed timestamps | unaudited |
| [`repeated_rejects_increment_trace_and_overwrite_last_error`][t-repeat] | counters increment per pass; last error overwritten | unaudited |
| [`sequential_failing_passes_trace_every_reject_while_cache_state_stays_frozen`][t-frozen] | four rejects: `receive_count == 4`, row_version frozen | unaudited |
| [`status_and_health_surface_pass_trace_for_rejected_sessions`][t-status] | status and health expose `pass_trace` after a reject | unaudited |
| [`status_distinguishes_current_and_historical_divergence`][t-divergence] | `first_divergence` NULL after stable; `last_divergence` retained | unaudited |
| [`pass_trace_upserts_counts_and_caps_errors`][t-upserts] | upsert counters, 256-entry scheduler ring, 2000-char error cap | unaudited |
| [`scheduler_trace_records_every_pass_and_preserves_variable_arm_state`][t-sched] | one scheduler observation per accepted pass | unaudited |
| [`pass_trace_refuses_a_new_secret_session_and_keeps_tracing_a_stored_one`][t-secret] | trace writes refuse a new secret session, tolerate a stored one | unaudited |
| [`history_summarizer_side_channel_outbox_recovers_after_restart`][t-restart] | failed row redelivered once after reopen; pending count drops to 0 | unaudited |
| [`history_summarizer_side_channel_faults_are_isolated_and_retryable_per_kind`][t-faults] | one failed kind leaves other kinds delivered; retry succeeds | unaudited |
| [`publish_history_summarizer_chunk_cas_conflict_leaves_no_transcript_row`][t-publish-cas] | CAS loser enqueues no outbox rows | unaudited |
| [`truncate_history_segments_for_revert_removes_anchored_events_and_crossing_ranges`][t-truncate] | revert deletes outbox rows for the session | unaudited |
| [`duplicate_json_object_names_are_refused`][t-dup] | duplicate names refused at top level and nested; message omits the value | unaudited |
| [`a_key_directed_substitution_records_its_own_detection`][t-keydir] | protected-key substitution records a synthetic detection | unaudited |
| [`a_protected_key_holding_a_container_is_refused`][t-container] | protected key with container value refuses | unaudited |
| [`preserved_json_identities_do_not_exempt_integrity_fields_credential_names_or_nested_values`][t-preserved] | identity preservation limited to structural scalar names | unaudited |
| [`cache_state_redacts_payloads_preserves_existing_ids_and_rejects_integrity`][t-cache-redact] | commit redacts core payload, preserves legacy ids, refuses integrity secret in meta | unaudited |
| [`cache_state_identity_decision_comes_from_the_write_transaction`][t-identity-tx] | new-versus-existing session decided inside the fenced transaction | unaudited |
| [`a_read_callback_cannot_lower_fence_durability`][t-sync] | `synchronous=FULL` pinned on open and re-pinned by the first fenced write after a maintenance callback | unaudited |

None found:

- Equivalence between a narrow `meta` scalar read and `MemoryStore::load`.
- `Handler::history_summarizer_active` reading the durable phase (only the in-memory
  branch is implied by firing tests).
- `first_divergence` NULL after a rejected pass.
- `receive_count` after an Emergency95 rerun that commits twice.
- A `pass_trace` write failure beside a successful cache commit.
- Crash between the outbox mark commit and the delete commit.
- Two drainers overlapping on one session.
- Outbox ordering across firings, the per-kind limit, or the backoff values.
- Byte identity of a clean stored `meta` against `serde_json::to_string`.
- A secret in a `BTreeMap` key of `ModuleMeta`.

Suspiciously quiet: the drain result and every trace result are discarded
with `let _ =` in the handler, so a regression in either surfaces only through
`session.status` or `health`, and only if someone reads them.

## Contract-versus-code disagreements

- Documented intent versus the proposed fold, not code. The
  [`trace_pass_received` doc][received-doc] says the write stays outside the
  fenced cache-state transaction "so the observability write never contends
  with or extends the pass commit", and the
  [`trace_pass_completed` doc][completed-doc] says a completion breadcrumb
  "cannot alter CAS semantics or hold the commit transaction open longer". The
  code matches both. A fold into `commit_transform` contradicts both
  statements and must rewrite them.
- Resolved by the delete-in-transaction implementation. The baseline
  [drain doc][drain-doc] said the acknowledgement row "is deleted only after
  that commit, so restart replay is idempotent"; the live doc says a
  successful target write retires the row in the same fenced transaction,
  guarded by the row still being pending, and the code matches it.
- [`record_no_fire`][no-fire-doc] carries the doc comment `/// Delete`, which
  describes nothing the function does; it commits `last_no_fire` under CAS.
  Stale documentation, no behavioral disagreement.
- The audit's item (b) names only `trace_pass_received`; the pass also runs
  [`trace_pass_completed`][completed-call] as a second fenced transaction on
  every pass and [`trace_pass_stable`][stable-call] as a third on stable
  passes. Folding one of three does not remove per-pass trace transactions.
- Sibling catalog anchors are stale against this HEAD. The memory-store
  record [preserved-identity-name-does-not-exempt-its-value][ms-preserved]
  cites `lib.rs:4027-4036` and `lib.rs:17258`; the preparation code is at
  [3396-3406][prepare-collecting] and the test is at [16337][t-preserved]
  here. Not edited by this lens.

## Anchors

Corrections to the anchors supplied at the discovery baseline, in that
tree's line numbers: `MemoryStore::load` closes at 6223, not
6222. The daemon call at 4170 is inside `expand_transform_tail_delta`
(4151), not `lookup_full_projection_cache` (4271-4289, load at 4278).
`prepare_json_content_collecting` spans 3109-3287, not 3276-3290;
`parse_json_with_unique_names` spans 3291-3372 with its comment at 3289-3290.
`deliver_history_summarizer_side_channel` spans 10917-10973, not 10917-10947.
`persist_audit` spans 2291-2449, not 2291-2445. `trace_pass_received` spans
6485-6535. `commit_transform` spans 8172-8632; the meta preparation is at
8306-8315 and the in-commit `pass_trace` upsert at 8427-8494.

[ms-catalog]: ../../../memory-store/catalog.md
[sp-catalog]: ../../../shared-primitives/catalog.md
[s2]: ../../catalog.md#callback-batching-preserves-observation-boundaries
[r1]: ../../catalog.md#prepared-field-output-and-audit-policy-agree
[r2]: ../../catalog.md#preparation-refusal-does-not-append-audit-state
[r3]: ../../catalog.md#redaction-audit-does-not-depend-on-retained-payload
[ms-preserved]: ../../../memory-store/catalog.md#preserved-identity-name-does-not-exempt-its-value
[ms-refused]: ../../../memory-store/catalog.md#refused-durable-write-leaves-no-row-and-no-receipt

[load]: ../../../../../crates/memory-store/src/lib.rs#L6640-L6667
[full-select]: ../../../../../crates/memory-store/src/lib.rs#L4905-L4906
[meta-select]: ../../../../../crates/memory-store/src/lib.rs#L4903-L4904
[snapshot]: ../../../../../crates/daemon/src/transform.rs#L2995
[snapshot-impl]: ../../../../../crates/memory-store/src/lib.rs#L6792-L6922
[with-conn]: ../../../../../crates/storage/src/lib.rs#L343-L360
[fenced]: ../../../../../crates/storage/src/lib.rs#L409-L473
[pin-sync]: ../../../../../crates/storage/src/lib.rs#L1500-L1501
[claim-fence]: ../../../../../crates/storage/src/lib.rs#L2229-L2247
[pw-execute]: ../../../../../crates/memory-store/src/lib.rs#L2380-L2407
[audit]: ../../../../../crates/memory-store/src/lib.rs#L2430-L2598
[opaque-id]: ../../../../../crates/memory-store/src/lib.rs#L2623-L2631
[max-text]: ../../../../../crates/memory-store/src/lib.rs#L550

[epoch-read]: https://github.com/ahrav/eidnara/blob/328ab11c08/crates/daemon/src/lib.rs#L4853
[epoch-read-delta]: https://github.com/ahrav/eidnara/blob/ea552f4a12/crates/daemon/src/lib.rs#L4491
[epoch-comment]: https://github.com/ahrav/eidnara/blob/ea552f4a12/crates/daemon/src/lib.rs#L4508
[active]: ../../../../../crates/daemon/src/lib.rs#history_summarizer_active
[prepare]: ../../../../../crates/daemon/src/lib.rs#prepare_history_summarizer_fire
[no-fire]: ../../../../../crates/daemon/src/lib.rs#record_no_fire
[no-fire-doc]: ../../../../../crates/daemon/src/lib.rs#record_no_fire
[no-models]: ../../../../../crates/daemon/src/lib.rs#no_summary_now
[handler]: ../../../../../crates/daemon/src/lib.rs#handle_transform_typed
[drain-call]: ../../../../../crates/daemon/src/lib.rs#start_transform_pass
[received-call]: ../../../../../crates/daemon/src/lib.rs#write_now
[run]: ../../../../../crates/daemon/src/lib.rs#run_transform
[rejected-call]: ../../../../../crates/daemon/src/lib.rs#reject_transform
[floor-a]: ../../../../../crates/daemon/src/lib.rs#first_transform
[rerun]: ../../../../../crates/daemon/src/lib.rs#rerun_transform
[floor-b]: ../../../../../crates/daemon/src/lib.rs#settle_transform_pass
[completed-call]: ../../../../../crates/daemon/src/lib.rs#after_pass
[hook]: ../../../../../crates/daemon/src/lib.rs#first_transform
[status-read]: ../../../../../crates/daemon/src/lib.rs#session_status_behind
[age]: ../../../../../crates/daemon/src/lib.rs#session_status_behind
[health-read]: ../../../../../crates/daemon/src/lib.rs#handle_status_value
[cfg-compaction]: https://github.com/ahrav/eidnara/blob/913234433ae3/crates/daemon/src/config.rs#L121
[cfg-models]: https://github.com/ahrav/eidnara/blob/913234433ae3/crates/daemon/src/config.rs#L119
[cfg-user-mem]: https://github.com/ahrav/eidnara/blob/913234433ae3/crates/daemon/src/config.rs#L126
[plugin]: ../../../../../packages/opencode-plugin/src/hooks/context/command-handler.ts#L378-L382

[cas-retry]: ../../../../../crates/daemon/src/transform.rs#L1937-L1976
[stable-call]: ../../../../../crates/daemon/src/transform.rs#L1809-L1833
[descent-load]: ../../../../../crates/daemon/src/transform.rs#L2907
[descend]: ../../../../../crates/daemon/src/transform.rs#L2918-L2929
[value-compare]: ../../../../../crates/daemon/src/transform.rs#L3563
[truncate]: ../../../../../crates/daemon/src/transform.rs#L4074-L4080
[truncate-reload]: ../../../../../crates/daemon/src/transform.rs#L4092
[main-commit]: ../../../../../crates/daemon/src/transform.rs#L4924
[sched-test]: ../../../../../crates/daemon/src/transform.rs#L13552

[received]: ../../../../../crates/memory-store/src/lib.rs#L7049-L7122
[received-doc]: ../../../../../crates/memory-store/src/lib.rs#L7046-L7048
[flagged]: ../../../../../crates/memory-store/src/lib.rs#L7073-L7089
[stable]: ../../../../../crates/memory-store/src/lib.rs#L7127-L7234
[completed]: ../../../../../crates/memory-store/src/lib.rs#L7239-L7287
[completed-doc]: ../../../../../crates/memory-store/src/lib.rs#L7236-L7238
[rejected]: ../../../../../crates/memory-store/src/lib.rs#L7293-L7346
[load-trace]: ../../../../../crates/memory-store/src/lib.rs#L7349-L7389
[sched-history]: ../../../../../crates/memory-store/src/lib.rs#L7394-L7427
[passtrace-doc]: ../../../../../crates/memory-store/src/lib.rs#L852-L869
[pass-trace-sql]: ../../../../../crates/memory-store/baseline.sql#L83-L91
[commit]: ../../../../../crates/memory-store/src/lib.rs#L8774-L9344
[commit-meta]: ../../../../../crates/memory-store/src/lib.rs#L8934-L8943
[commit-trace]: ../../../../../crates/memory-store/src/lib.rs#L9095-L9162
[json-content]: ../../../../../crates/memory-store/src/lib.rs#L2251-L2261
[record-scan]: ../../../../../crates/memory-store/src/lib.rs#L2268-L2278
[prepare-field]: ../../../../../crates/memory-store/src/lib.rs#L2339-L2378
[policy]: ../../../../../crates/memory-store/src/lib.rs#L3357-L3378
[prepare-collecting]: ../../../../../crates/memory-store/src/lib.rs#L3396-L3406
[keys]: ../../../../../crates/memory-store/src/lib.rs#L3462-L3475
[prepare-value]: ../../../../../crates/memory-store/src/lib.rs#L3486-L3587
[clean-branch]: ../../../../../crates/memory-store/src/lib.rs#L3598-L3603
[unique-doc]: ../../../../../crates/memory-store/src/lib.rs#L3606-L3607
[unique]: ../../../../../crates/memory-store/src/lib.rs#L3608-L3689
[recomp]: ../../../../../crates/memory-store/src/lib.rs#L10769-L10862
[serde-feat]: ../../../../../Cargo.toml#L45

[meta-struct]: ../../../../../crates/memory-store/src/lib.rs#L1426
[meta-epoch]: ../../../../../crates/memory-store/src/lib.rs#L1472-L1473
[meta-pending]: ../../../../../crates/memory-store/src/lib.rs#L1480-L1481
[meta-history_summarizer]: ../../../../../crates/memory-store/src/lib.rs#L1588-L1589
[meta-floor]: ../../../../../crates/memory-store/src/lib.rs#L1593-L1594
[phase]: ../../../../../crates/memory-store/src/lib.rs#L622-L631
[hds-state]: ../../../../../crates/memory-store/src/lib.rs#L664-L667

[drain]: ../../../../../crates/memory-store/src/lib.rs#L11520-L11578
[drain-doc]: ../../../../../crates/memory-store/src/lib.rs#L11515-L11519
[status-sc]: ../../../../../crates/memory-store/src/lib.rs#L11580-L11606
[load-due]: ../../../../../crates/memory-store/src/lib.rs#L11608-L11642
[deliver]: ../../../../../crates/memory-store/src/lib.rs#L11646-L11724
[failure]: ../../../../../crates/memory-store/src/lib.rs#L11726-L11765
[delete-all]: ../../../../../crates/memory-store/src/lib.rs#L11770-L11794
[publish]: ../../../../../crates/memory-store/src/lib.rs#L11271
[publish-drain]: ../../../../../crates/memory-store/src/lib.rs#L11474-L11483
[kinds]: ../../../../../crates/memory-store/src/lib.rs#L4830-L4833
[events-insert]: ../../../../../crates/memory-store/src/lib.rs#L14321-L14342
[enqueue]: ../../../../../crates/memory-store/src/lib.rs#L14454-L14478
[primer-insert]: ../../../../../crates/memory-store/src/lib.rs#L14516-L14558
[obs-insert]: ../../../../../crates/memory-store/src/lib.rs#L14560-L14581
[retire]: ../../../../../crates/memory-store/src/lib.rs#L14489-L14514
[outbox-sql]: ../../../../../crates/memory-store/baseline.sql#L489-L505
[idx-due]: ../../../../../crates/memory-store/baseline.sql#L507-L510
[idx-order]: ../../../../../crates/memory-store/baseline.sql#L531-L535

[t-no-fire]: ../../../../../crates/daemon/src/lib.rs#no_fire_reason_is_durable_change_gated_and_cleared_by_fire
[t-emergency]: ../../../../../crates/daemon/src/lib.rs#handler_emergency_refolds_when_active_run_publishes_before_live_wait_capture
[t-cas]: https://github.com/ahrav/eidnara/blob/ea552f4a12/crates/daemon/src/lib.rs#L27493
[t-success]: ../../../../../crates/daemon/src/lib.rs#transform_success_records_received_and_completed_trace
[t-repeat]: ../../../../../crates/daemon/src/lib.rs#repeated_rejects_increment_trace_and_overwrite_last_error
[t-frozen]: ../../../../../crates/daemon/src/lib.rs#sequential_failing_passes_trace_every_reject_while_cache_state_stays_frozen
[t-status]: ../../../../../crates/daemon/src/lib.rs#status_and_health_surface_pass_trace_for_rejected_sessions
[t-divergence]: ../../../../../crates/daemon/src/lib.rs#status_distinguishes_current_and_historical_divergence
[t-sched]: ../../../../../crates/daemon/src/transform.rs#L13522
[t-counter]: ../../../../../crates/daemon/tests/boundary_counter_durability.rs#L12
[t-snap-resist]: ../../../../../crates/memory-store/src/lib.rs#L18542
[t-snap-keeps]: ../../../../../crates/memory-store/src/lib.rs#L18596
[t-cas-empty]: ../../../../../crates/memory-store/src/lib.rs#L18665
[t-upserts]: ../../../../../crates/memory-store/src/lib.rs#L19556
[t-secret]: ../../../../../crates/memory-store/src/lib.rs#L16547
[t-restart]: ../../../../../crates/memory-store/src/lib.rs#L21046
[t-faults]: ../../../../../crates/memory-store/src/lib.rs#L20670
[t-publish-cas]: ../../../../../crates/memory-store/src/lib.rs#L21164
[t-truncate]: ../../../../../crates/memory-store/src/lib.rs#L22626
[t-dup]: ../../../../../crates/memory-store/src/lib.rs#L16283
[t-keydir]: ../../../../../crates/memory-store/src/lib.rs#L16200
[t-container]: ../../../../../crates/memory-store/src/lib.rs#L16300
[t-preserved]: ../../../../../crates/memory-store/src/lib.rs#L16337
[t-identity-tx]: ../../../../../crates/memory-store/src/lib.rs#L16480
[t-cache-redact]: ../../../../../crates/memory-store/tests/production_redaction.rs#L728
[t-sync]: ../../../../../crates/storage/src/lib.rs#L4286-L4351
