# Fact sheet handed to the discovery and modeling passes (HEAD 3a3b916b7, plan baseline a0e3f2993; every cited code file is unchanged between the two). Corrections found by the passes are recorded in disposition-path/system-model.md and dispute-evidence/domain-model.md section 0.

Reference note (PR A, #1160): this sheet records the code at `3a3b916b7`
and is kept verbatim as the input the passes started from. Its line
references were remapped to the PR A branch tip (base `6159fd224`, code
commit `6c4d445e3`) through the git diff between the two revisions. Facts
PR A changed (the disposition operation's fields, `evidence_id: None`, the
constant reason, the command identity, and the visibility of
`is_lower_hex_oid`) describe `3a3b916b7`; the active records in
`dispute-evidence/catalog.md` state the PR A behavior.

Reference note (PR B, #1161): the line references were remapped again to
the #1161 branch tip. Facts #1161 changed describe `3a3b916b7` as well:
the tool's action list gains `dispute` (`types.ts:6-14`), the default
allowlist both harnesses pass excludes it (`types.ts:18-20`,
`packages/opencode-plugin/src/plugin/tool-registry.ts#createToolRegistry`, `packages/pi-plugin/src/tools/eidnara-memory.ts#createEidnaraMemoryTool`),
and the Pi tool sends `agent:pi` (`PI_EIDNARA_MEMORY_ACTOR`,
`packages/pi-plugin/src/tools/eidnara-memory.ts#PI_EIDNARA_MEMORY_ACTOR`) while OpenCode keeps
`agent:opencode`. The active records in `dispute-evidence/catalog.md`
state the #1161 behavior.

Reference note (#1336): the wire document now states one `kernel.*` method,
`kernel.chain`, in its Section 7.12, and Section 7.8 still lists none. The
line references were remapped again, to the #1336 branch tip, through the git
diff from its merge base with `main`.

Reference note (#1513): the wire document now states, beside `kernel.chain`
in Section 7.12, the members that a matching page adds to `kernel.read`, in
its Section 7.13, and its Section 17 names both sections normative; Section
7.8 is as it was. The line references were remapped again, to the #1513
branch tip, through the git diff from its merge base with `main`.

Repository: eidnara (Rust 1.98 workspace + Bun/TypeScript packages). Read root AGENTS.md and packages/opencode-plugin/AGENTS.md before citing package rules. Settled plan: docs/plans/2026-10-24-adaptive-discovery/04-contradiction-report-plan.md; plan-set index: docs/plans/2026-10-24-adaptive-discovery/00-index.md; related P3 plan: 03-use-outcome-record-plan.md.

## Route today
- `kernel.commit` route: crates/daemon/src/kernel_routes/commit.rs. `CommitRequest { intent: IntentRequest{producer, operation_key, request_digest, actor, cause}, tokens, operations, source_kind, asserted_source_class?, asserted_taint_class?, deadline_ms?, preview }` with `deny_unknown_fields` (commit.rs:109-128; IntentRequest in kernel_routes/project.rs:134-140).
- `Operation::Disposition { object_id, event, approval_object_id? }` (commit.rs:155-159). `DispositionEvent` = mark_stale | mark_disputed | explicit_reject | contradict | quarantine (commit.rs:243-249).
- `disposition_request` (commit.rs:700-743): requires a live, admitted, project-scoped decision; builds `AdmissionRequest { subject_object_id, source_class: prior.source_class, taint_class: prior.taint_class, event: AdmissionEvent { kind, trigger_object_id: None, approval_object_id, evidence_id: None, reason: "kernel.commit" } }`.
- `derive_classes(source_kind)` (commit.rs:368-380): "assistant"|"model" -> (ModelInference, AssistantInference); "memory_classifier" -> (ModelInference, MemoryClassifierInference); "user" -> (ModelInference, UserInferred); anything else -> None (refused).
- Route refusal vocabulary (kernel_routes/state.rs:61-99): conflict reasons known_as_of_advanced | retracted | superseded; invalid reasons project_mismatch, operation_key_reused ("an operation_key was reused with a different request_digest"), class_over_declared, invalid_input, admission_policy, not_found ("the named object does not exist, is not live, or is not scoped to the bound project"), already_exists, revision_not_advanced, scope_reserved, payload_too_large, page_digest, page_index. `KernelError::NotFound -> invalid(not_found)` (state.rs:276).
- Transport envelope keys `method, kind, session_id, project_root` are stripped before the body is parsed (kernel_routes/mod.rs:496-509). The daemon knows the route's bound session, but no body field or commit-log column carries it.

## Kernel admission today
- `evaluate_admission` (crates/kernel/src/admission.rs:389-513): refuses (`AdmissionPolicy`) when `prior.source_class != input.source_class || prior.taint_class != input.taint_class`; `MarkDisputed => (current, Some(Disposition::Disputed), Outcome::Deny)` (admission.rs:5678); a transition toward a less restrictive disposition requires approval, tightening does not; a non-active disposition forces supported maturity to Candidate; history stays monotonic.
- `write_admission` (admission.rs:1838-2038): `reason = redact(&event.reason)` (crates/kernel/src/redaction.rs:73: fails above `MAX_REDACTABLE_BYTES` = 512 KiB from crates/secret-scanner/src/api.rs:6; replaces secret-like substrings with the redaction placeholder and records redactions); `evidence_id` passes `identity()` and is written to `admission_decisions.evidence_id`. `prepare_with_facts` refuses a blank reason. No evidence liveness check exists on this path.
- Schema (crates/kernel/src/schema.rs:164): `admission_decisions(... source_kind TEXT NOT NULL, source_id TEXT NOT NULL, ... reason TEXT NOT NULL, evidence_id TEXT REFERENCES evidence_meta(evidence_id) ON DELETE RESTRICT, approval_object_id ..., trigger_object_id ..., commit_seq ...)`; no length CHECK on reason. For a disposition the row's `source_kind`/`source_id` are the SUBJECT decision's (`load_subject_facts`, admission.rs:2316-2355), never the reporter's.
- `evidence_meta` (schema.rs:139): evidence_id PK, object_id UNIQUE -> object_registry, artifact_reference, artifact_digest, byte_length, media_type, retention_class, retain_until, detector fields, provider_egress_class, redaction_metadata, created_commit_seq, invalidated_commit_seq, superseded_by, sensitivity_class. Live means `invalidated_commit_seq IS NULL`.
- Evidence objects carry NO scope: `load_object_state` doc (crates/kernel/src/envelope.rs ~2121): "Decisions and observations are the object kinds that carry a scope and an evidence citation; every other kind reads None for both." `ScopeFilter::matches(None, ..)` returns false (kernel_routes/project.rs:201-208), so `scoped_object_state` on an evidence object's object_id is always NotFound. Tables with scope_id: asserted_edges, decisions, observations, propositions, scope_term, scopes.
- Existing liveness primitives: `require_live_evidence` (crates/kernel/src/slice/write.rs:1170-1197) and `require_optional_live(tx, "evidence_meta", ...)` (write.rs:1126) on insert and decision-event paths; `append_decision_events` cites evidence on `decision_events` rows (a different table from admission_decisions).
- Served sensitivity folding reads `decision_events` with `event_kind='memory_reviewer_support'` (admission.rs:4515-4532), not `admission_decisions.evidence_id`.
- `commit_log` columns: commit_seq, transaction_id, writer_epoch, producer, operation_key, request_digest, recorded_at, actor, cause (schema.rs; INSERT at envelope.rs:1617-1633). No session_id, no source_kind.
- Idempotency: `stored_receipt` (envelope.rs:1560-1590): lookup by (producer, operation_key); a different request_digest -> `KernelError::Conflict` (route: invalid/operation_key_reused); same digest -> replayed receipt, `replayed: true`. The `preview: true` request judges dispositions without writing (no commit-log row, receipt, or token check).

## TypeScript peers
- Client (packages/opencode-plugin/src/shared/kernel-client/client.ts#deriveOperationKey, and `commitBody` in the same file): `operation_key = sha256(producer, actor, operationId)`; `request_digest` covers operations, source_kind, and asserted classes; default `sourceKind` is "assistant". `DispositionOperation { op: "disposition", object_id, event, approval_object_id? }` (packages/opencode-plugin/src/shared/kernel-client/client.ts#DispositionOperation). Wire types in shared/kernel-client/wire.ts (`packages/opencode-plugin/src/shared/kernel-client/wire.ts#DISPOSITION_EVENTS`, DispositionResult, DispositionPreview with per-surface visibility, CommitPayload.dispositions).
- Slash command (packages/opencode-plugin/src/shared/memory-mark-command.ts): `operationId = [sessionId, event, objectId].join(OPERATION_KEY_SEPARATOR)`; `cause = "/eidnara-memory-mark <event> <object_id>"`; `sourceKind: "user"`; actor `user:opencode` (OpenCode) or `user:pi` (packages/pi-plugin/src/commands/eidnara-memory-mark.ts#PI_MEMORY_MARK_ACTOR); flow = preview -> confirm if a serving surface's visibility changes or a named person marks a memory of the project's (or `--yes`) -> commit; outcomes needs_confirmation | declined | denied | applied | refused(preview|commit) incl. `outcome_unknown` when the commit returns no matching verdict. Usage: `/eidnara-memory-mark <event> <object_id> [--yes]`.
- Tool `eidnara_memory` (packages/opencode-plugin/src/tools/eidnara-memory/{types,execute,tools}.ts; Pi definition packages/pi-plugin/src/tools/eidnara-memory.ts, registered from packages/pi-plugin/src/tools/index.ts#registerEidnaraTools): actions create | get | revise | archive | merge; `operationId = sessionId SEP toolCallId` (packages/opencode-plugin/src/tools/eidnara-memory/execute.ts#operationIdOf); actor constant `EIDNARA_MEMORY_ACTOR = "agent:opencode"` used on BOTH harnesses (packages/opencode-plugin/src/tools/eidnara-memory/execute.ts#EIDNARA_MEMORY_ACTOR; until #1161); `approve`/`enforce` refused as human-host-owned; `allowedActions` allowlist (packages/opencode-plugin/src/tools/eidnara-memory/tools.ts#allowedActions; packages/opencode-plugin/src/plugin/tool-registry.ts#createToolRegistry passes the full action list); a mutation without a stable tool-call id is refused (packages/opencode-plugin/src/tools/eidnara-memory/tools.ts#createEidnaraMemoryTool); the `context_researcher` agent cannot use the tool.

## Bounds and validators that exist
- Repository path: daemon `confined_path::check` plus `MAX_PATH_BYTES = kernel::MAX_TEXT_FIELD_BYTES = 1024` (crates/daemon/src/memory_reviewer/project_text.rs:37, 627-640): relative, no root, no `.`/`..`, no empty component, no NUL, protected components refused (`PathRefusal::Protected`).
- Git object id: `kernel::scope::is_lower_hex_oid` (crates/kernel/src/scope.rs:763-769, pub(crate) at 3a3b916b7; PR A makes it pub and re-exports it as kernel::is_lower_hex_oid): 40 or 64 lowercase hex bytes.
- Reason bound: redact() limit 512 KiB; the route constructs the reason today (constant "kernel.commit").

## Documents and rules
- docs/host-wire-protocol.md: 7.4 fixes four channel-0 operations; 7.8 lists eleven routed method literals (retrieval.*, review.*, search.lifecycle.*), none `kernel.*`. Root AGENTS.md: a change to wire names, literals, or shapes lands in one PR with the document and every Rust and TypeScript peer. The only docs/ pages mentioning `kernel.commit` are property catalogs under docs/properties/ (fusion-routes/application, fusion-routes/query-route, daemon/handlers/evidence). docs/properties changes follow docs/properties/METHOD.md.
- Kernel schema is single-baseline: no migrations; a baseline digest rotation closes the MemoryReviewer gate until an operator renews the activation record (crates/storage/AGENTS.md; docs/memory-reviewer-operations.md). The index batches P4 U3 reporter columns into Batch K1 with P1 and P3 columns.
- Existing tests: crates/daemon/tests/kernel_routes.rs (disposition_events_apply_the_fixed_table_and_report_outcome_and_disposition :4418; a_relaxation_is_denied_without_a_valid_approval_and_permitted_with_one; a_disposition_needs_a_live_admitted_decision :4908; a_disposition_leaves_the_object_token_valid :4967; disposition_operations_share_the_envelope_replay_and_token_rules :5002; preview tests :5140-5513; approval chains project scoped :4588). crates/kernel/tests/kernel_admission.rs covers MarkStale/MarkDisputed (:885, :2269, :2894).
- P3 plan: a Kernel `use_outcome` table (session, served decision ids, served commit_seq); "later MarkDisputed/Contradict events on a served decision are joined by query"; its sweep keeps rows that "a live admission event's evidence (the P4 report)" cites.

## Plan P4 accepted decisions (do not reopen)
- KTD1 reuse `kernel.commit` `disposition`; no new channel-0 or routed method.
- KTD2 the daemon validates cited evidence as live before admission.
- KTD3 both plugin surfaces share one path (`runMemoryMarkCommand`); user vs model reporters differ only by taint and actor.
- KTD4 tightening semantics unchanged; the report adds data, not authority; it never raises maturity or relaxes a disposition.
- R1 `evidence_id: Option<String>` and `evidence_ref: Option<{path, git_object_id}>`; at least one required for mark_disputed and contradict from a plugin; other events unchanged.
- R2 evidence_id must resolve to a live evidence_meta row visible to the caller's project scope; git_object_id lowercase hex of valid length; path within repository path bounds.
- R3 reporter identity: joinable to the commit log (actor, cause) and records derived taint (UserInferred for the command, AssistantInference for the tool).
- R5 `/eidnara-memory-mark <event> <object_id> --evidence <id> | --path <p>@<oid>`; tool action `dispute` with evidence_id or path+git_object_id; tool sends `actor: agent:<harness>`.
- R6 use-outcome link when P3 is present (U3, Batch K1). R7 route contract and plugin help updated in the same PR.
- OQ4-1: reporter class encoded in a structured `reason` in PR A; typed columns in Batch K1. OQ4-2: evidence_ref persisted in structured `reason` in PR A; typed `event_payload` column in the rotation.
- Non-goals: ExplicitUser source class for the command; open-question record; free-text rationale.
