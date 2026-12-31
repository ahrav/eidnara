# Hot-path latency audit supplement

> Dated note, 2026-10-13, #995 (spec #988 milestone U5, Q10/Q11): native attach
> aligns served blocks with decoded blocks by canonical-text equality in both
> alignment regimes, with signed zeros distinct, and takes no served-block
> SHA-256. A message whose served content equals its native message as a JSON
> value, float-zero signs aside, is the retained OpenCode envelope or Pi row,
> native signs included, as on the base; every other message renders the served
> numbers in the parts the renderer rewrites, while a reasoning block paired
> with its native part keeps that part's bytes, signature included, on both
> codecs, as on the base (`value_equal_envelope_keeps_native_float_zero_signs`,
> `native_attach_takes_no_block_digest_in_either_alignment_regime`). The codecs
> digest only message and synthetic-tool identities through
> `stable_hash_prefix`. An unchanged OpenCode message encodes to its retained
> input `Arc<Value>`, so the recipe keeps it by pointer, and reasoning clearing
> writes a private successor through copy-on-write. B1 is re-evidenced in the
> dated section of its evidence file. B3 stays invalidated: the tag baseline
> cache it names is deleted.

> Dated note, 2026-10-13, #994: one entry scan, `ingress_scan::scan`, answers
> the byte cap's probe, the footprint floor, the unescape charge, and the lane
> probe for a body over the facade cap or one that spells `transform`, when the
> body is a JSON object with no control byte, top-level keys spelled without
> escapes, and route values that are plain strings or literals. For such a body
> each answer equals the reference read's: `probe_request`, `footprint_floor`,
> and `longest_escaped_string`. Every other body takes those reads in their
> prior order. The scan copies and unescapes nothing, so it runs before the
> admission charge; the reference lane probe still runs after it. A1 and A2
> keep their checks. The A1 clause that orders the admission charge before the
> entry probe now orders it before the reference probe, and the re-evidence is
> in the dated sections of both evidence files.

> Dated note, 2026-10-12, #994 (spec #988 milestone U4, Q9): the direct lane has
> no tree-parse walk. An unpaged transform body the entry probe routes there is
> tokenized once by a metered typed decode,
> `metered_decode::decode_metered_typed_direct`, which charges every value before
> it is built exactly as the walk did and treats a string spelling the
> raw-value token, as a key or a value, as invalid. An invalid typed decode
> restarts the meter on the bytes it holds and decodes the body through the
> `Value` tree, and a refused charge ends the request on the direct lane with
> the walk's codes. `tree_decode_parses` remains a test oracle. A1 and A2 keep
> their checks; the clauses that named the walk that gated the direct lane now
> name that typed decode, and the re-evidence is in the dated sections of
> both evidence files.

> Dated note, 2026-10-12, #989 (spec #988 amendment A1): the host wire has one
> unversioned contract, so every clause here that names a protocol version,
> numbered revision, version-skew refusal, or retired-field refusal is
> invalidated. At the #989 head, routed envelope, context, memory-capture,
> note-evaluation, discovery, and transform bodies carry no `v`; transform
> ignores a field named `v` and the former carriers, strict bodies refuse them
> as unknown fields, `transform_revision_unsupported` and
> `transform_tail_delta_retired` no longer exist, `transform/revision_3.rs` is
> `transform/window_admission.rs`, `transform/revision_goldens.rs` is
> `transform/recorded_goldens.rs`, and the golden fixture `transform-revision-2-goldens.json` is now
> `transform-recorded-goldens.json`; `serve_native` remains until #993. Line
> anchors into files #989 changed are as of their earlier recorded head.

## Rebase status, 2026-09-13

Relocation source anchors describe the implementation rebased onto
`e451a2b4`. Upstream's metadata-only load and
`pass_state_load` timing field are preserved. C5 keeps separate six-read Busy
and four-read post-publish checks. The [rebased receipt](../existing-checks.md#rebased-working-tree-verification-2026-09-13)
records final focused and Bun passes. The earlier full-workspace run failed
with two known daemon deadlines and one additional timing-sensitive embedding
failure. No workspace pass is claimed. Earlier `d6060f79` results stay historical.

## Projection prefix reuse retirement, 2026-09-26

[#828](https://github.com/ahrav/eidnara/issues/828) deletes the projection
cache, its active leases and budget, the cache lookup, store, and input
validation, `ProjectionCacheKeyMode`, `ProjectionCacheInput`, the incremental
projection call in `apply_once`, `FlatProjection::reattach_messages_prefix`,
the incremental builder paths (`project_incremental`,
`project_messages_incremental`, `prefix_block_count`, `message_block_ends`,
`states_after_messages`), the prefix-projection differential, and
`EIDNARA_PREFIX_PROJECTION_DIFFERENTIAL`. Every pass projects its full CK
input with `MessageProjection::project`. A tail delta reattaches its prefix
only from the latest-ready request snapshot; without one it takes the
full-sync path. Every session shares one ready-snapshot budget, so #828
raised `TRANSFORM_SNAPSHOT_BUDGET_BYTES` from 64 MiB to 256 MiB, the budget
the projection cache had. At 64 MiB, two sessions whose snapshots together
exceeded it evicted each other on alternating turns and refused every delta.
#829 deletes the delta channel, so the ready snapshot serves only wrapup and
holds no native payload; the budget returns to 64 MiB and the alternating-
session delta test is deleted with the delta path.
The tag-mint frontier memo no longer keys on the full-array
fingerprint. Citations of the deleted symbols below are historical and link
to `704568ec`, the last commit that has them.

B1's prefix-reattachment and incremental-projection clauses are invalidated.
Its value clauses still hold: full projection of the same input yields the
projection the reused prefix path yielded. The replacing evidence is the
unchanged projection, served-output, recipe, and edit-recipe goldens, the
differential goldens without the appended-tail incremental arm, the native
delta replay that checks the snapshot-reattached request against a fresh
projection, the B5 witness whose pinned third-turn prompt and native bytes
are unchanged, and the e2e byte-identity scenario. B2, B5, C1, and W8 name
deleted symbols in passing; the notes in those records say what replaced
them. The wire keeps `projection_cache_lookup`, `projection_cache_store`,
and `projection_reused_messages` in `TransformTimings`; they now report zero.

`DECLARED_RETAINED_RESIDENT_BYTES` dropped by 128 MiB under #828, from
3,172,345,368 to 3,038,127,640: the 256 MiB projection cache left
`TRANSFORM_SERVE_CACHE_COMBINED_BUDGET_BYTES` (768 MiB to 512 MiB), the
256 MiB active projection lease budget left the sum, and the ready-snapshot
budget and `ACTIVE_SNAPSHOT_LEASE_BUDGET_BYTES`, which equals it, each rose
by 192 MiB. #829 returns both to 64 MiB, taking a further 384 MiB off the sum. A
compile-time assertion now requires the combined budget to
equal the serialized-output and native-attachment budgets.

## Native incremental attach retirement, 2026-09-26

[#830](https://github.com/ahrav/eidnara/issues/830) deletes the native
attachment cache (`NativeAttachmentCache`, its snapshot, session, context,
and stats), the encoded chunks and their index ranges
(`NativeEncodedChunk`, `EncodedOpencodeChunk`, and
`encode_opencode_chunks_with_transition_state`'s `base_index`), the
per-message key (`native_message_key`, `native_sidecar_hash`,
`native_digest_field`, `NativeCacheKeyMode`, and `ServedMessage`'s
`native_identity_basis` with the `canonical_hash` field only it read), the
incremental attach `attach_native_messages_incremental` with its
`ordinal_by_mid` and `native_reasoning_should_clear` helpers and
`clear_served_native_reasoning_from_served`, and the incremental-versus-full
differential with `EIDNARA_NATIVE_ATTACHMENT_DIFFERENTIAL`. Every native
pass encodes its whole output. A settled transform encodes it in
`attach_native_messages_with_tags` and the output goes into
`NativeOutputStore` as one record per session: the output revision, the
encoded values, their byte charge, and the revert epoch they were built in.
The passthrough for history-summarizer child sessions and registered
memory-classifier sessions (`passthrough_transform_response`) encodes with
`attach_native_messages`, builds its recipe with `previous: None`, and never
stores; its output is not a `previous` source for the next request. The next
settled pass takes the record; it is a recipe `previous`
source only when the request's `previous_output_revision` names it and the
epoch still matches, and any other take drops it. A missing or mismatched
revision yields literals, never a resend request. A record above 64 MiB is
refused, and the least recently stored sessions are evicted past 256 MiB.
The CK `previous_output` path and the recipe format are unchanged. The
sidecar memo went earlier with #829's cleanup (`46aa545a`). Citations of the
deleted symbols below are historical and link to `2979106a`, the last commit
before the deletion that has them.

B1's native-chunk reuse clause is invalidated: no chunk is shared between
passes, so there is no reuse decision to make by value or by pointer, and no
incremental output to compare with the full encode. Its value clause holds
by construction, since the full encode is the only native output. The
replacing evidence is the unchanged edit-recipe fixtures and generated
mutations, the differential goldens' native replay (now two full encodes
that must match byte for byte with measured wire lengths), the handler
checks that a matching revision keeps from the previous output and a stale
revision serves the same output as literals, the store check that enforces
the entry cap, the global LRU, and revert-epoch eviction, and the e2e
byte-identity scenario. The wire keeps `native_cache_reused_messages`,
which now reports zero; `native_cache_encoded_messages` counts the full
encode, and `native_cache_refused_store` and `native_cache_evicted` count
the store's refusals and evictions.

`DECLARED_RETAINED_RESIDENT_BYTES` is unchanged: the store's 256 MiB global
budget replaces the attachment cache's 256 MiB inside
`TRANSFORM_SERVE_CACHE_COMBINED_BUDGET_BYTES`, and the compile-time
assertion now requires the combined budget to equal the serialized-output
cache and native-output store budgets. The per-entry cap drops from 192 MiB
to 64 MiB.

## Scope and provenance

This area extends the [parent supplement](../catalog.md) with the remaining
surfaces of a per-turn latency audit. It supplies reusable
`/property-discovery-and-catalog` input for a specification; it does not
authorize implementation or create tickets.

### Historical discovery baseline, 2026-09-10

- The system is `eidnara`.
- The baseline is `913234433ae36a80a6e22c6aac14c7f9aab74386`.
- This is a working-tree supplement against that source baseline, not an
  artifact contained in the baseline commit.
- The source verification date is 2026-09-10.
- The parent records K1-K4, E1-E3, S1-S2, H1-H4, and R1-R3 cover canonical
  read pushdown, execution placement, callback batching, history-budget
  rendering, and prepared-field ownership. This area covers request ingress
  decode and admission, deep-copy elimination inside the pass, cache-state
  load and commit traffic with its pass trace and side channel, the
  TypeScript plugin's pre-send work, ring arena punching and direct
  serialization, artifact usage accounting, and the cross-cutting findings
  of the wildcard pass. The two gaps the parent's
  [portfolio evaluation](../portfolio-evaluation.md#gaps-queued) queued for
  transform-pass surfaces, the SOFT pressure-refold predicate and the
  post-commit bookkeeping under relocation, are records here.
- Six lens passes wrote their findings under `_lenses/`. Those files are
  working material for traceability, not test evidence and not independent
  corroboration. Every anchor below was rechecked against this HEAD; the
  corrections are listed in the synthesis report, not in the lens files.
- The supplied scope is the audit and in-repository code, documents, tests,
  and history. External plans and incident reports were not supplied. Final
  scope confirmation remains pending; this does not mean none exist.
- No tests, campaigns, or benchmarks ran as part of the discovery audit.
  The B4 correctness evidence remains in
  [the B4 evidence](evidence/hygiene-digest-is-kind-prefixed-part-content.md).
  The benchmark cleanup removed both payoff receipts and their raw evidence;
  their passing verdicts and numerical speedup claims are withdrawn.
- `portfolio-evaluation.md` in this directory records the fresh evaluation
  and, under "Disposition", what was applied from it.

The records constrain preservation. They do not claim an optimization exists
or is faster; W1 states what a "faster" claim needs before it is checkable.
Generic lifecycle, fencing, snapshot, redaction, punch-soundness, and
tokenizer obligations remain in their canonical catalogs, named under
"Relationships and retained canonical obligations".

## Transform-unit implementation evidence, 2026-09-13

[#438](https://github.com/ahrav/eidnara/issues/438) updates W8, W11, W12, and C5
first collected over `f2c8eab0`, above base `96709d0e`, and retained in `d6060f79`.
Relocation anchors now refer to the rebased working tree. The scoped evidence
files preserve the 2026-09-10 discovery prose under historical headings with
pinned source links. W2 stays invalidated; its dated note records timing
boundaries without a speedup claim. The [execution receipt](../existing-checks.md#transform-unit-execution-receipt-2026-09-13)
separates focused passes from the workspace's two known baseline deadline
failures and the passing Bun repository gate. Both deadline tests pass in
isolated reruns; the full workspace still exits 101. Historical
citations keep their discovery or pre-consolidation baseline, as recorded in
the [check inventory](existing-checks.md).

## Reachability and boundaries

| Records | Class | Evidence and limit |
| --- | --- | --- |
| A1-A2 | default-production | Every request runs [`Handler::handle`][handle] and its body branch; an unpaged transform body the typed decode accepts enters the typed handler from its bytes, and every other body runs [`dispatch_value_with_inbound_bytes`][dispatch]. Refusal arms and the over-1 MiB probe need constructed input because the plugin [pages at 512 KiB][paging]. |
| A3 | test-only | Pool pressure needs concurrent oversize parses; production occurrence is plausible but unverified. |
| B1-B5 | default-production | Every pass with [`compaction_enabled`][cfg-compaction] (default true) projects, serves, and normalizes. The projection incremental arm is deleted ([#828](#projection-prefix-reuse-retirement-2026-09-26)) and the native incremental arm is deleted ([#830](#native-incremental-attach-retirement-2026-09-26)). |
| C1, C2, C4, C5 | default-production | The [handler path][handler] runs for every transform request; the Emergency95 arm needs usage at the emergency threshold. |
| C3 | explicit-config-only | The empty drain runs every pass, but outbox rows come from [`publish_history_summarizer_chunk`][publish], which needs a configured [`model_chain`][cfg-models]; `user_observation` rows also need [`user_memory_collection_enabled`][cfg-user-mem]. |
| C6 | explicit-config-only | The same gate as C3; the due row also needs a failed inline delivery at publish time or a process end between the enqueue commit and the inline drain, which the [`test-support` seam][fail-sc] constructs. |
| P1-P4 | default-production | The plugin runs the verdict, mid-turn, paging, and logging steps on every production pass; `deps.client` is the SDK client ([hook.ts][hookclient]). |
| P5 | test-only | Needs an injected SDK fault after a stored deny. |
| T1-T2 | default-production | [`process_limits`][process-limits] runs at host startup; every inbound frame calls [`to_vec`][to-vec] and every outbound frame calls `copy_in`. |
| T3-T4 | default-production | The daemon's `settle_prepared_via` sends every transform and exact-length response through `settle_direct_with` and `RequestCtx::output_from_direct_write` to [`reserve_direct`][reserve-direct]; the fault arms need the `direct_fill` [fixture arm][fixture-arm], which reaches the same reservation through [`output_from_writer`][from-writer]. |
| G1-G2 | default-production | Every daemon [`ingest_artifact`][route-ingest] reaches [`check_budget`][check-budget], every store open seeds the count from one census walk and reconciles only when that census failed or recovery changed the count, and the daemon's [memory-reviewer sweep][daemon-maintenance] runs a GC pass and its reconciliation; purge has no daemon caller. |
| G3 | default-production | Cleanup, startup recovery, GC reclaim, and the retried GC unlink run in the daemon; the purge decrement runs only in kernel tests and benches. |
| W2-W5, W7-W10 | default-production | The handler populates `timings`, injects the token cache, prepares `meta`, fires the history_summarizer, and merges config on ordinary passes; SOFT pressure needs workload. |
| W6 | explicit-config-only | The memory_classifier schedule [defaults to `None`][sched-default]; conditional notes need a cron on the note. |
| W13 | explicit-config-only | The same gate as W6 for the scheduler consumer: [`scheduled_projects`][sched-projects] drops a project with no schedule ([`:15119`][sched-filter]) or outside `MODULE` authority, so a default campaign never calls `next_due`. |
| W1, W11 | test-only | Benches need `bench-internals` or manual `--ignored` runs; the deterministic abort seam is `#[cfg(test)]` [`after_transform_commit`][unit-after-hook]. |
| W12 | default-production | Transform units use [the guarded host runner][unit-runner-live]. [`kernel_routes::blocking`][blocking] still runs without that guard; the panic itself is the injected fault. |

Transform execution topology is resolved by the host-owned unit runner. W8 and
W11 retain separate safety and overlap obligations, now with post-commit abort
evidence. W12 has transform-specific redaction evidence but an unresolved
kernel-route boundary. T3 and T4 are default-production: the daemon sends
every transform and exact-length response through the direct path. T3's
check applies unchanged to a `MeasuredSource::Json` response, which the owned
path measures structurally (`measure_json`,
`crates/daemon/src/dispatch.rs:616-621`) and serializes once into the
reserved body (`MeasuredOutput::write_to`, `:476-501`); the serializer-based
count runs only for a value past the wire cap.

[unit-runner-live]: ../../../../crates/daemon/src/transform_unit.rs#L23-L49
[unit-host-live]: ../../../../crates/host-runtime/src/handler.rs#L606
[unit-first-live]: ../../../../crates/daemon/src/lib.rs#first_transform
[unit-after-hook]: ../../../../crates/daemon/src/lib.rs#first_transform
[unit-between-hook]: ../../../../crates/daemon/src/lib.rs#first_transform
[unit-prepare-live]: ../../../../crates/daemon/src/lib.rs#prepare_history_summarizer_fire
[unit-settle-live]: ../../../../crates/daemon/src/lib.rs#settle_transform_pass
[unit-abort-test]: ../../../../crates/daemon/src/transform_unit/tests.rs#L153-L266
[unit-emergency-test]: ../../../../crates/daemon/src/transform_unit/tests.rs#L773-L839
[unit-panic-test]: ../../../../crates/daemon/src/transform_unit/host_tests.rs#L444-L472
[unit-failure-test]: ../../../../crates/daemon/src/transform_unit/tests.rs#L841-L931

## Index

| ID | Record | Type | Check |
| --- | --- | --- | --- |
| A1 | [admission-chain-charges-before-decode-and-refuses-effect-free][a1] | safety | always |
| A2 | [route-and-typed-decode-are-independent-of-entry-path][a2] | safety | always |
| A3 | [scratch-pool-shortfall-reaches-the-parse-reservation][a3] | reachability | sometimes |
| B1 | [derived-artifacts-are-ownership-independent][b1] | safety | always |
| B2 | [synthetic-normalization-is-scoped-to-the-pass][b2] | safety | always |
| B3 | [tag-baseline-cache-entry-is-never-mutated-by-a-pass][b3] | safety | always |
| B4 | [hygiene-digest-is-kind-prefixed-part-content][b4] | safety | always |
| B5 | [replayed-synthetic-pair-arrives-unflagged-on-a-delta-turn][b5] | reachability | sometimes (invalidated by #829) |
| C1 | [consolidated-cache-state-reads-match-per-consumer-loads][c1] | safety | always |
| C2 | [pass-trace-writes-count-every-pass-outside-the-cache-cas][c2] | safety | always |
| C3 | [side-channel-drain-delivers-each-row-once-and-keeps-its-schedule][c3] | safety | always |
| C4 | [meta-json-preparation-scans-every-persisted-byte][c4] | safety | always |
| C5 | [foreign-write-lands-between-pass-loads][c5] | reachability | sometimes |
| C6 | [side-channel-row-is-due-during-a-drain][c6] | reachability | sometimes |
| P1 | [cached-todowrite-verdict-never-lifts-a-deny-or-outlives-its-inputs][p1] | safety | always |
| P2 | [mid-turn-read-is-invariant-under-query-collapse-and-statement-caching][p2] | safety | always |
| P3 | [paged-body-measure-equals-declared-frame-length-and-fits-host-caps][p3] | safety | always |
| P4 | [log-lines-keep-sanitizer-and-file-hardening-guarantees][p4] | safety | always |
| P5 | [todowrite-deny-then-read-failure-is-exercised][p5] | reachability | sometimes |
| T1 | [arena-residency-is-bounded-by-admission-and-one-punch-batch][t1] | safety | always |
| T2 | [arena-payload-copies-keep-the-address-derived-atomic-shape][t2] | safety | always |
| T3 | [direct-frame-publishes-declared-length-or-nothing-and-holds-its-charges][t3] | safety | always |
| T4 | [direct-frame-outlives-its-handler-before-publication][t4] | reachability | sometimes |
| G1 | [artifact-admission-fails-closed-against-on-disk-object-bytes][g1] | safety | always |
| G2 | [reported-artifact-usage-equals-on-disk-object-bytes-after-recovery][g2] | safety | always |
| G3 | [artifact-byte-decrement-paths-are-exercised][g3] | reachability | sometimes |
| W1 | [optimized-stage-is-measured-at-production-shape][w1] (invalidated) | reachability | sometimes |
| W2 | [stage-timing-fields-keep-their-boundaries][w2] (invalidated) | safety | always |
| W3 | [token-cache-is-a-pure-declared-memo-behind-one-estimator-interface][w3] | safety | always |
| W4 | [bounded-secret-scan-finds-every-whole-input-finding][w4] | safety | always |
| W5 | [history_summarizer-firing-input-is-preserved-by-cheaper-construction][w5] | safety | always |
| W6 | [cron-next-occurrence-matches-the-minute-stepper][w6] | safety | always |
| W7 | [effective-config-reads-observe-a-tier-change-by-the-next-pass][w7] | safety | always |
| W8 | [committed-transform-bookkeeping-is-applied-or-recomputed][w8] | safety | always |
| W9 | [soft-pressure-refold-predicate-preserves-its-classification][w9] | safety | always |
| W10 | [soft-pressure-refold-thresholds-are-each-crossed][w10] | reachability | sometimes |
| W11 | [abort-lands-between-transform-commit-and-bookkeeping][w11] | reachability | sometimes |
| W12 | [worker-thread-panics-stay-inside-the-redaction-boundary][w12] | safety | always |
| W13 | [cron-schedule-is-evaluated-for-a-configured-project][w13] | reachability | sometimes |

Twenty-seven `always` checks and ten `sometimes` checks are active. Two
records are invalidated and stay in the index for traceability:
[optimized-stage-is-measured-at-production-shape][w1] (W1, `sometimes`) and
[stage-timing-fields-keep-their-boundaries][w2] (W2, `always`). No catalog
record owns a before-and-after measurement artifact; each optimization change
proves its own payoff where the benefit is uncertain.
No record uses `always-or-unreached`, `reachable`, or `unreachable`. There is
no liveness claim with an invented deadline; C3's backoff and W6's search cap
restate bounds the code already fixes.

## Ingress admission and decode

### admission-chain-charges-before-decode-and-refuses-effect-free

Type: safety
Reachability: default-production
Status: active
Exercised: partial - the
[ring test](evidence/admission-chain-charges-before-decode-and-refuses-effect-free.md#metered-decode-evidence)
drives `Handler::handle` through the direct-host fixture with a body over
each cap and two whose byte-derived floor exceeds the scratch pool, observes
an `invalid_params` error at the managed client for each (the client settles a
request on its first terminal and drops a later one, so one terminal is a
claim the fixture cannot count) and no pass trace or store row for the
session; no ring-level body reaches either metered decode's refusal; the
effect test drives a permanent and a transient refusal through
`dispatch_body` and asserts no route channel or store row; the doomed
body test shows a body refused from its bytes with the pool never asked; the
lane test shows both lanes counting one footprint and refusing the same bodies;
the meter, floor, small-body, and drained-pool tests cover the charge
magnitude, the floor's soundness, and the acquisition count; the peak test
covers the decode's heap on both lanes; no ring-level `queue_full` runs.
Guarantee: The admission chain charges resident bytes for every value before
that value is built, never waits, and refuses without a dispatch-side effect.
Check: `always` - For every request entering [`Handler::handle`][handle]: the
[byte cap][bytecap] precedes every decode; a body whose [byte-derived value
count][floor] alone proves its footprint exceeds `resident_capacity()` is
refused before either decode with no charge taken; every decode that builds
values from the body runs through the resident meter, the direct lane's typed
decode included (the entry scan and the entry probe build none, and the
admission charge precedes the probe and the decode), which charges
the host [scratch pool][pools] and
never the ingress pool with a non-awaiting `try_charge` as the footprint grows,
before the value that grew it is handed to the decode's visitor, serde_json's
scratch buffer for an escaped string excepted, whose growth is charged when
that string is visited; a request holds at most twice its footprint while
that is under [one step][step] and at most one step more above it; the
terminal is `invalid_params` exactly when the body exceeds its cap or its
footprint exceeds `resident_capacity()` ([`request_too_large_error`][toolarge])
and `queue_full` when the pool is short at the value the decode had reached
([`resident_capacity_error`][queuefull]), with no second parse to class it, so
a body the pool could never hold is too large once the pool has room to count
it; the unescape buffer for the longest escaped string is charged from the
bytes before either decode, so a refusal precedes that allocation; a refused
request creates no [`TransformDispatchTicket`][ticket],
changes no `transform_route_channels`, prompt freeze, page staging, or store
state, and releases every held charge when the future ends; and for every
admitted request the held charge is at least `nodes * size_of::<Value>() *
VALUE_NODE_SLACK * RETAINED_NODE_COPIES + string_bytes *
RETAINED_STRING_COPIES + longest_escaped_string * UNESCAPE_SCRATCH_SLACK +
VALUE_ENVELOPE_BYTES` over the parsed values, with at most
[`RETAINED_STRING_COPIES`][copies] owned copies of each string block
retained by the typed decode, observed structurally or through a counting
allocator. A malformed body is refused from its bytes when its value count
alone exceeds the capacity, as the pre-scan refused it; otherwise it is
refused by the decode that fails on it unless the footprint of its well-formed
prefix crosses the capacity first. `always` because every request evaluates
this chain and the refusal set is defined by code position, not an observed
defect.
Fault/timing angle: A fused decode-and-charge design starts the typed decode
before the admission decision and reaches the post-parse side effects at
[`transform_route_channels`][routechan] and
[`freeze_prompt_surface_selection`][freeze], which precede
[`ticket.accept()`][accept]; a charge taken during or after allocation lets
the allocation escape the resident envelope, as
[`try_reserve_resident`][reserve] documents; an awaiting reservation would
park while holding pending and task permits.
Required faults and enabling state: A body over the applicable cap; a body
whose footprint exceeds [`resident_capacity()`][capacity] (about 176 MiB at
the fixed [`SCRATCH_RESERVED_BYTES`][scratchconst]); a scratch pool drained
by concurrent parses (A3); a large text block decoded through the full typed
path with the copy count taken from the resulting `TransformRequest`.
Confidence: high - [Evidence](evidence/admission-chain-charges-before-decode-and-refuses-effect-free.md).
The four steps, the pool identity, both refusal helpers, and the footprint
arithmetic are source-verified. The audit's `request_too_large` code exists
only in the [direct-host fixture control channel][fixture]; the handler
emits `invalid_params`, which matches [§6.3][wire63].
Existing check: [Ingress checks](existing-checks.md#ingress-admission-and-decode)
cover the cap, the footprint arithmetic, the byte-derived floor and its
soundness against the decoded footprint, the meter's charge magnitude and
acquisition count, the refusal from the bytes with the pool untouched, both
lanes under a short pool, and pool splitting; the ring test covers the
handler-level refusals through the direct-host fixture; all unaudited.
Impact: A refused body can leave route or staging state behind, or an
admitted body can hold more resident bytes than it charged.
Open questions:

- Does the context module owe a `retry_after_ms` on `queue_full` as LocalEmbeddings
  does under [§7.5.1][wire751]? [`RequestOutcome::error`][outcome] sends
  none today. (needs human input)
- The paged lane reaches the typed decode from [assembled pages][pageapply]
  with no footprint reservation for the assembled whole; is the page staging
  budget the intended cover? (needs human input)
- [`SCRATCH_RESERVED_BYTES`][scratchconst] is documented as sized for LocalEmbeddings
  budgets; the transform footprint shares the slice without appearing in
  that sizing. Is that intended? (needs human input)

### route-and-typed-decode-are-independent-of-entry-path

Type: safety
Reachability: default-production
Status: active
Exercised: partial - the
[entry differential](evidence/route-and-typed-decode-are-independent-of-entry-path.md#direct-decode-evidence)
runs a corpus of 46 body shapes through the body entry and the tree dispatch,
asserts one outcome, and pins which bodies took the direct lane; the decode
differential pins the acceptance differences to repeated keys and to
derive-lenient shapes under an ignored field or the discriminator (including
the serde_json raw-value token, which a `Value` parse reads under its own
rule), both kept off the direct lane, and decodes a page assembly to the
one-slice request; the serialized corpus runs paged against one-slice through
the direct-host fixture; none drives `Handler::handle` with an over-cap or
over-footprint body.
Guarantee: The lane a body reaches, the cap it is admitted under, and the
typed request it decodes to depend only on raw discriminator and page-field
reads, and agree across the unpaged lane, the page lane, and any replacement
decode.
Check: `always` - Over a fixed corpus of body shapes assert three oracles
against a frozen reference: a test-only copy of HEAD's routing read, probe,
and `Value` decode kept under `crates/daemon/tests/` in the form of
[`history_summarizer_truncate_differential.rs`][diff-ref], or a recorded corpus of
expected route, code, and decoded request per body. Routing: `route(body)`
equals the
[`Value` read][dispatch] (`method` as a string, else `kind` as a string, a
non-string treated as absent; `{name, arguments}` without either selects the
facade; any of the six [`TRANSFORM_PAGE_FIELDS`][pageconst] present by key,
including `null`, selects the [page lane][pagefields]; anything else is
[`unrecognized_request_shape`][unrecognized]). Cap: for bodies over
`MAX_FACADE_FRAME_BYTES` the [probe][probe] admits only when the route is one
of the three [transform-class names][class], the ceiling is inclusive at
`MAX_TRANSFORM_FRAME_BYTES`, and the probe retains no body-proportional memory
past its read (its unescape buffer for an escaped key is released with it).
Decode: where `decode_unpaged(body)` and `decode_via_value(body)` both
accept a body they decode it to the same `TransformRequest`, and where both
refuse they refuse with the same code, for unknown fields, `null` on `Option`
and on defaulted fields, missing `session_id` or `render_config`, and
malformed JSON (`unrecognized_request_shape` with `non-object JSON (null)`);
a body with a duplicate top-level key is refused by the derived decoder and
carried by the tree (last wins today), so it reaches the handler through the
tree fallback and the entry outcome still agrees. Conservative probe refusals
on duplicate discriminator keys are permitted. `always` because routing and decode run on every request and a
divergence misroutes or rejects silently; the corpus makes the check finite.
Fault/timing angle: None in time. A direct `from_slice::<TransformRequest>`
on one lane derives the lane from `kind`, treats a `null` page field as
absent, returns `duplicate field` where the `Value` round trip keeps the last
value, or changes malformed-JSON reporting, so the two lanes diverge.
Required faults and enabling state: Bodies such as
`{"method":0,"kind":"transform"}`, `{"method":"transform","kind":"x"}`,
`{"kind":"transform","transform_page_id":null}`, and
`{"name":"x","arguments":{}}`; bodies over 1 MiB with string, numeric, array,
object, and 2 MiB `method`; duplicate `method` keys; exactly 32 MiB and
32 MiB plus one; each fed through [`dispatch_value_for_test`][testentry] and
through [assembled pages][pageapply].
Confidence: high - [Evidence](evidence/route-and-typed-decode-are-independent-of-entry-path.md).
The dispatch read, the page-field key test, the probe class set,
[`TransformRequestWire`][wirestruct] (no `deny_unknown_fields`, no `method`
field, no `kind` validation), and the `Value`-retaining
[`WireMessage`][wiremsg] and [`WireBlock`][wireblock] decodes are
source-verified; serde duplicate-key behavior is cited from upstream source,
not run.
Existing check: [Ingress checks](existing-checks.md#ingress-admission-and-decode)
cover `kind` routing, the unrecognized shape, retired aliases, the probe
class set, one full envelope decode, and, through the entry and decode
differentials over the 46-body corpus, a `null` and a lone page field, a
non-string `method` beside `kind`, repeated keys, `null` on optional and
defaulted fields, malformed JSON and non-object bodies on both lanes, the
raw-value token in every position tried, and the lane each body took; the cap
test covers exactly 32 MiB admitted and one byte more refused; all unaudited.
Impact: A body can be misrouted, admitted under the wrong cap, or decode
differently depending on which lane carried it.
Open questions:

- Is last-wins on duplicate top-level keys a contract or an accident of the
  `Value` round trip? LocalEmbeddings rejects duplicates ([§7.5.1][wire751]); the
  context module has no written rule. (needs human input)
- Must malformed JSON keep reporting `unrecognized_request_shape`, or may it
  become `bad_request`? (needs human input)
- Integers above `u64::MAX`, exponents, and `-0` pass through `Value`
  normalization today; the
  [differential run](evidence/route-and-typed-decode-are-independent-of-entry-path.md#direct-decode-evidence)
  shows the direct decode refusing and accepting them as the tree does on the
  tested corpus; the lanes reach the typed visitors differently, so the
  differential, not the construction, carries the answer. (answered)

### scratch-pool-shortfall-reaches-the-parse-reservation

Type: reachability
Reachability: test-only
Status: active
Exercised: partial - the
[drained-pool test](evidence/scratch-pool-shortfall-reaches-the-parse-reservation.md#shortfall-witness-evidence)
holds half of a real byte budget while a fitting body decodes, reads the
meter's `ShortfallMarker` with both preconditions, maps it to `queue_full`, and
serves the body once the holder releases; the witness is a `reachable` one for the
meter, constructed with a held charge rather than a concurrent request, and no
ring-level shortfall runs.
Guarantee: An ingress-preservation campaign constructs the transient
shortfall that separates `queue_full` from `invalid_params` at least once.
Check: `sometimes` - At some charge the resident meter makes for some
request, the footprint reached `<= resident_capacity()` and the scratch pool
does not have the bytes because other holders have them; the marker records
both preconditions, the footprint reached, and the bytes held, not the
handler's outcome.
Fault/timing angle: With one request at a time the pool is never short, so
the `queue_full` arm and its release path are never evaluated.
Required faults and enabling state: Two or more concurrent bodies whose
footprints sum above [`SCRATCH_RESERVED_BYTES`][scratchconst] while each fits
alone; a barrier that holds the first charge until the second request reaches
the reservation.
Confidence: high - [Evidence](evidence/scratch-pool-shortfall-reaches-the-parse-reservation.md).
The single host-wide scratch [`ByteBudget`][pools] shared by three components
and the two refusal helpers are source-verified; production occurrence of the
shortfall is plausible but not verified.
Existing check: [`ByteBudget` tests](existing-checks.md#ingress-admission-and-decode)
cover transient versus permanent `None` on the budget alone; no handler-level
shortfall witness is found; unaudited.
Impact: A green admission suite never evaluates the transient refusal arm.
Open questions: None.

## Shared-input equivalence

### derived-artifacts-are-ownership-independent

Type: safety
Reachability: default-production
Status: active - [#828](#projection-prefix-reuse-retirement-2026-09-26)
invalidates the prefix-reattachment and incremental-projection clauses, and
[#830](#native-incremental-attach-retirement-2026-09-26) invalidates the
native-chunk reuse clauses; both are marked below and kept for traceability.
The value clauses hold with every pass projecting its full input and
encoding its full native output.
Exercised: partial - The selection differential passes unchanged against its
frozen reference. The [sharing check][selection-sharing] compares the selected
inputs from all 48 frozen-corpus tool calls with the projected wire value and
proves pointer identity through clones
and history_summarizer input construction. The [sidecar check][sidecar-order-check]
compares full and incremental order, metadata, and pins across three
generations, including repeated IDs and sparse cached metadata. The
[complex native replay][native-sharing] compares fresh, reattached, and shared
inputs with the native differential enabled by the compiled test setting.
Negative controls verify that the differential detects drift. The replay
test proves pointer sharing for
reattached values, sidecar envelopes, metadata, and encoded prefix chunks.
The [ingress-core check][native-ingress-sharing] covers snapshot fallback,
value-based output reuse, and cold request allocation accounting. The complex
replay also checks the warm request charge against its own allocation sizes
(invalidated by #828: the warm charge came from the projection cache store).
The [cache-charge check][native-charge-floor] preserves an allocation-based
charge alongside the sidecar's smaller serialized-size estimate. Broader
projection and served-segment comparisons remain in the shared-input suites.
The [canonical-shell check][shell-sharing] proves repeated reattachment and
incremental projection retain shell pointers without mutating raw ingress
(invalidated by #828: the check is deleted with reattachment).
The [decode check][shell-decode] asserts `Send + 'static` and unchanged malformed
input errors. The complex replay also compares fresh, reattached, and shared
projections, served bytes, shell pointers, and cold and warm shell charges
(the shell charges are invalidated by #828 with the projection cache).
The [shell metadata check][shell-metadata] reparses nonempty origin and provider
extras with non-default, non-synthetic harness metadata. It checks that replay
drops only the unknown message field while retaining every block and known
shell field. The exact allocation oracle includes nonzero metadata heap terms
(invalidated by #828: the check is deleted with reattachment).
The [served-byte witnesses][served-byte-witnesses] compare literal canonical
bytes and measured `Served` segment writes for original, latent-edited, typed,
and block-edited shells. The frozen wire corpus also runs with fully typed
blocks against the value-round-trip reference. Fallback witnesses distinguish
latent fields, unknown originals, duplicate candidates, positional precedence,
integer zero, and signed floating zero.
Guarantee: The projection, the native attachment, and the served message
bytes depend only on message values, never on which allocation holds them or
which lane assembled them.
Check: `always` - For every pass, three artifact families agree with their
value-only construction. Projection: `project_messages(&msgs)` is equal under
[`FlatProjection`][flatproj]'s derived `PartialEq` whether the slice is the
fresh request, the normalized clone, a reattached prefix plus suffix
(invalidated by #828: the projection no longer reattaches prefixes), or a
shared view. The projection owns canonical replay shells: unknown top-level
message fields are discarded once, original block JSON survives, and effective
synthetic metadata is retained. Flat blocks hold an immutable shell and block
index, not an independent copy of the wire block. Reattached requests share
those shells rather than raw ingress shells (invalidated by #828); per block `content_hash ==
sha256(bytes)` and `bytes == to_string(wire)`, and `FlatBlock` holds no tool
input outside `wire` (the shared wire block itself may keep the input in both
`kind()` and its retained `original`, and the shell charge counts both);
and `project_messages_incremental(msgs, cached, k) == project_messages(msgs)`
with equal [`differential_bytes`][diff-bytes] (invalidated by #828: no
incremental projection exists). Native attachment: under
`serve_native`, `to_vec(incremental native_messages) ==
to_vec(encode_full_native_messages(..))` as the [differential][native-diff]
already compares (invalidated by #830: every pass runs the full encode, so
there is no incremental output); with complete prefix metadata, the incremental sidecar has
the same `order`, `messages`, and pins as a full decode with the same inherited
pins. With discarded prefix metadata, order still matches the full decode,
while metadata remains sparse unless replaced by the suffix. Order keeps
first-seen positions ([`remember_message`][remember]); and
[`native_ingress_chunks`][ingress-chunks] shares a chunk for index `i`
exactly when `chunk.value == native_messages[i]` by value (invalidated by
#830: no chunk outlives its pass). Served bytes: for
every `ServedMessage`, `canonical_bytes ==
serde_json::to_vec(&serde_json::to_value(&message))`, which sorts object keys
because the workspace enables only [`raw_value`][serde-features];
`output_identity == hex(sha256(canonical_bytes))` (#830 deleted the raw
`canonical_hash` copy with the native key that read it); the prepared output writes
exactly `canonical_bytes` per [`Served` segment][segment-served]
([segment construction][segments]). Fingerprints retain the positional-first
rule: the positional helper uses exact `WireBlock` equality without hashing
either identity. An unequal positional candidate forces a fresh wire hash;
only an absent position searches the first identity-equal candidate. The fallback
index uses a [request-local SHA-256 identity][block-identity] over typed kind,
provider extras, and retained original, normalizing floating signed zero but
not integer zero. Its key is distinct from the projected serialized-byte hash.
The selected candidate then passes through the same [equality helper][fp-reuse]
as a positional candidate, which supplies its fingerprint and byte length or
rejects it; otherwise the result is
`(fingerprint(to_string(block)), to_string(block).len())`.
Equal floating zeros can therefore reuse a candidate whose byte spelling
differs, as in the structural-equality baseline. `always` because
every pass projects and serves, every plugin turn attaches, and every
downstream digest keys on these fields.
Fault/timing angle: None in time. A projector that shares block backing but
computes `bytes` from another serialization; a consumer
reading a projected input copy that is not the `wire.kind()` value
([`sel_item_from_flat`][sel-item] and
[`sel_kind_for_flat`][sel-kind] both borrow the typed wire input, and
`FlatBlock` holds no copy outside `wire`); chunk reuse decided by
pointer identity (invalidated by #830); an incremental sidecar merge that changes first-seen order
on a repeated mid ([sidecar merge][sidecar-merge]); a direct `to_vec(&message)`
on a typed shell (rebuilt prefix, reduced, overlaid, or synthetic) that emits
struct field order instead of sorted keys, which
[`Serialize for ServedMessage`][ser-served] already does and the handler
avoids only by taking `messages` out before `to_value(response)`
([response encoding][segments-take]).
Required faults and enabling state: A second-pass projection cache hit
(invalidated by #828); a delta body so the prefix is [reattached][reattach]
(from the ready snapshot since #828) and the native prefix
comes from the attachment cache (invalidated by #830); tool calls, tool results in a user message,
repeated call ids, and a suffix that repeats a prefix mid; a message equal by
value but not by pointer to a cached chunk (invalidated by #830); a response holding a harness
message with `original`, a rebuilt prefix message, a reduced message, a
tag-overlaid message, and the synthetic m0 and m1.
Confidence: high - [Evidence](evidence/derived-artifacts-are-ownership-independent.md).
Both differential gates ([prefix][gate-prefix], [native][gate-native]), the
[flatten][flatten] fields, [`from_message_reusing`][served-reusing], the
sorted-key cause, and the segment writer are source-verified. #828 deletes
the prefix gate; the native gate and the rest stand.
Existing check: [Shared-input checks](existing-checks.md#shared-input-equivalence)
include both differentials (the prefix differential is deleted by #828),
fingerprint reuse, pinned fingerprint IDs, the
selection-sharing check, sidecar order/pin equality, native prefix sharing,
and fresh/full native byte equality. Projection and request snapshot caches
charge shell backing, content capacity, retained block JSON, and Arc counters
using the existing conservative full-charge-per-holder rule (#828 deletes the
projection cache; the request snapshot cache keeps the rule). Cached prefix
charges can exceed the canonical shell's smaller footprint; only suffix sizes
are recomputed (invalidated by #828: every pass charges its whole request).
Cache budgets are unchanged (invalidated by #828: the combined serve-cache
budget falls from 768 MiB to 512 MiB and the ready-snapshot budget rises from
64 MiB to 256 MiB). Canonical serialization uses
serde formatter spans rather than a materialized `Value` round trip; keys
without escapes order by their raw bytes, and an object already in order is
not sorted, so a retained-original shell whose keys carry no escapes decodes
no keys. An object with an escaped key decodes every key before ordering,
even when the object is already in order. The
positional map, lazy digest index, and serialization spans are per-message
scratch, not retained cache entries. All checks remain unaudited for adequacy.
Impact: Output identity, served fingerprints, token caches, tag mint, and the
plugin's replay source can drift from the message values.
Open questions:

- Is the release-build `assert_eq!` panic under
  `EIDNARA_PREFIX_PROJECTION_DIFFERENTIAL` and
  `EIDNARA_NATIVE_ATTACHMENT_DIFFERENTIAL` the intended production contract
  or a developer switch? The transform catalog's
  [portfolio evaluation][tc-g2] queued this as gap G2 and it is still open.
  (needs human input) #828 deletes the prefix switch and its asserts; the
  question stands for the native switch alone. #830 deletes the native
  switch and its assert, which closes the question.

### synthetic-normalization-is-scoped-to-the-pass

Type: safety
Reachability: default-production
Status: active
Exercised: yes - The [typed-flag reference comparison][synthetic-reference]
checks served bytes, projection state and digests, native bytes, tag rows,
history_summarizer boundary messages and chunk input ordinals. The
[handler delta comparison][synthetic-delta-parity] checks full versus delta
projection and native bytes; the [delta witness][synthetic-delta-witness]
captures production history_summarizer prompts and native output on the second and
third turns, including replay carried in the third turn's cached prefix
(since #828 the ready-snapshot prefix, pair unflagged as sent).
The [lineage rebase comparison][synthetic-lineage-rebase] covers a normalized
synthetic head on a non-subagent descent replay that rebases ordinals.
Guarantee: Replacing the normalization clone with a shared view changes no
observer's synthetic set and no served byte.
Check: `always` - For every pass, observers see the same synthetic
sets as at the discovery baseline: inside `apply_once` a message is synthetic iff
`meta.synthetic || any block id has the synthetic_todo_ prefix`
([`normalize_synthetic_todo_ingress`][normalize] records borrowed message IDs
in the pass-local projection view, and request-dependent helpers consume
that view); in
[`cached_boundary_messages`][cached-boundary],
[`assemble_history_summarizer_firing`][assemble],
[`store_projection_cache`][store-pc] (deleted by #828), and
[`attach_native_messages_incremental`][native-attach] a message is synthetic
iff `parsed.messages[i].ck.meta.synthetic` in that pass's ingress, including
flags restored by prefix reattachment (since #828 the ready snapshot restores
the flags the harness sent). The override set is not retained;
derived projection metadata is retained with normalized flags, as in the
clone-based baseline. The served wire
bytes of a message whose flag was set by normalization equal the bytes of
the same decoded message without the flag, because
[`Serialize for WireMessage`][ser-msg] replays `original` and a `meta` edit
does not clear it ([`:210-216`][meta-doc]). `always` because the sets decide
which blocks count for coverage, history_summarizer ordinals, native reasoning
clears, and the output; the check is on each observer, not on a defect.
Fault/timing angle: A shared-reference design that marks `parsed` in place
before `apply` widens the normalized view to the history_summarizer and native
attach; a design that marks through `mark_modified` or rebuilds the message
drops `original`, so `"synthetic":true` appears on the wire for the first
time. Both are behavior changes relative to HEAD, not preservation.
Required faults and enabling state: The B5 situation: a prior bust pass froze
a todo pair ([`tail_reclaim`][tail-reclaim] is true for every shipping
profile), then an array in which the harness replays the pair as ordinary
messages without the `synthetic` marker, a history_summarizer firing on that pass,
and `serve_native` on.
Confidence: high - [Evidence](evidence/synthetic-normalization-is-scoped-to-the-pass.md).
The pass-local view, the handler consumers of the original request, and
retained-JSON replay are source-verified. Focused comparisons pass; this is
not performance evidence or a whole-workspace gate.
Existing check: [Shared-input checks](existing-checks.md#shared-input-equivalence)
include the typed-flag reference, the delta witness and the replayed pair's
cache reuse. The transform catalog's [synthetic-strip record][tc-synthetic]
states the inside invariant. Test adequacy remains unaudited.
Impact: HistorySummarizer ordinals, native reasoning clears, and wire bytes change
when the clone is shared or the flag is written through.
Open questions: None. The preservation contract retains both observer
semantics: an unflagged suffix remains a zero-block history_summarizer message, while
a reattached normalized prefix is filtered out. Passthrough fingerprints keep
`eidnara_todo:` identities while retained ingress JSON stays unflagged. The
third-turn native and prompt reference uses the same reattached observer
input, not a full raw array whose history_summarizer ordinals differ. The discovery
questions and their evidence remain in the evidence file.

### tag-baseline-cache-entry-is-never-mutated-by-a-pass

Type: safety
Reachability: default-production
Status: invalidated - `TagBaselineCacheEntry`, `load_cached_tags`, and their
tests are deleted. A pass reads its tags from the store through
`load_window_tags`, so no process-global baseline exists to mutate.
Exercised: partial - Cold, drop, reset, remint, poisoned-refill, and interleaved
session tests pass. A failed second mint insert leaves the baseline pointer,
contents, and durable state unchanged. Row-sharing checks fail on the
deep-copy predecessor. Source equality is exercised on clean text; the
prepared-field policy for detected secrets remains an open question.
Guarantee: Pass-local mint rows never become visible through the tag
baseline cache, and every visible row's `source_bytes` is byte-equal to the
projected text it tags.
Check: `always` - After every pass, the [`TagBaselineCacheEntry.tags`][tag-entry]
for the session equals `store.load_tags_for_session(session)` for the
`(store_namespace, generation, count, max_tag_number)` the entry records, in
[`ORDER BY tag_number ASC`][load-order]. [`tag_mint_rows`][append-mint]
creates a pass-owned tail with `tag_number = max + offset + 1` in projection
block order. The [combined slice][combined-tags] contains baseline row handles
followed by mint row handles without copying their source allocations; and
every committed `TagRow.source_bytes` equals the block's
[`taggable_source`][taggable] text bytes exactly ([mint capture][mint-input]).
`always` because the entry is read on the next pass of the same session and
a stale or speculative row changes the [active-tag match][active-match].
Fault/timing angle: The cache owns `Arc<[Arc<TagRow>]>`; the pass never
mutates its entry. The pass retains an [immutable named baseline][tag-baseline]
for [bootstrap protection][tag-protection], separate from the combined view.
[Overlay computation][mint-tail] reads the baseline and
mint tail together before the caller combines their handles. The commit
reads only the [pass-owned mint tail][commit-mints]. A successful commit
does not publish those speculative rows to the cache. Only
[`load_cached_tags`][load-tags] publishes store-read rows, validating the
summary across an append refill. Store numbering remains independent, as
the [historical two-authorities record][tc-tagnum] describes.
Required faults and enabling state: Tagging active (a profile with
`tool_present`), a warm baseline entry, a pass that mints, then a second pass
on the same session; for the rollback arm, the existing attempt hook installs
a temporary SQLite trigger that aborts the second mint insert.
Confidence: high - [Evidence](evidence/tag-baseline-cache-entry-is-never-mutated-by-a-pass.md).
The shared baseline, mint tail, combined view, hygiene consumers, commit
inputs, and store-read-only refill are source-verified. Cache accounting
charges row capacities, row pointers, and row/slice Arc headers in full,
including shared rows, under the unchanged 64 MiB baseline budget. The
64-byte allocator allowance remains separate from the Arc counters.
Existing check: [Shared-input checks](existing-checks.md#shared-input-equivalence)
cover cold-versus-cached parity, direct-SQL refill, session isolation,
failed-commit rollback, source bytes, row sharing, capacity-driven admission
refusal, protected-orphan iterator parity, and bootstrap protection with mints;
all unaudited.
Impact: A speculative or stale row changes which tags are treated as active
on the next pass.
Open questions:

- The transform commit uses [`write.bytes("tag_source_bytes", ..)`][mint-prepared],
  whose [content policy][tag-content-policy] substitutes detected secrets.
  The older evidence cites the separate tag-mint API. How should unconditional
  source equality apply to redacted inputs? [R1][r1] owns the unchanged
  prepared-field policy; the clean-text corpus does not settle this conflict.
  (needs human input)

### hygiene-digest-is-kind-prefixed-part-content

Type: safety
Reachability: default-production
Status: active
Exercised: yes - Cold and warm memo walks match the frozen full-result digest.
Independent kind-prefixed digest assertions, a poisoned projection token key,
and content, terse_text_compression, context, namespace, reset, and eviction cases pass.
Least-recently-used eviction and poison recovery preserve cold-reference
results. Sixteen distinct sessions hold their memos concurrently, over-budget
walks keep a warm prefix, and production transforms reuse unchanged
measurements while recounting only an edited block.
Guarantee: The hygiene digest is a function of the part kind and derived
content and is never the projection `content_hash`.
Check: `always` - For every hygiene part, `content_hash` is the first 32
characters of `hex(sha256(kind_name ++ "\0" ++ content))` where `content` is the derived
part string ([terse_text_compression-substituted and reminder-stripped text][hyg-text],
[`to_string(input)`][hyg-input], or [`tool_output_content`][hyg-output]);
excluded parts hash `"excluded\0" ++ block.bytes` on the pre-match branch
(`tail_hygiene.rs:863-887`) and the kind-level branch (`:933-936`), and
`"excluded\0" ++ content` with the derived empty or drop-sentinel content on
the text, tool-result, and media branches (`:894-895`, `:907-908`,
`:919-920`, through `excluded_part` at `:626-628`); the token cache is keyed
by the full digest ([`count_with_digest`][count-digest] at
[`tail_hygiene.rs:614`][th-cwd]); and the measurement is identical with a
cold and a warm memo. `always` because the digest is both the reported
hash and the cache key on every measured pass.
Fault/timing angle: Each session's own lock serializes that session's
measurements. The table lock covers only lookup, insertion,
least-recently-used eviction, and removal, so distinct sessions run
independently and removal never waits on a walk. Poison recovery replaces the
memo and its interrupted accounting before clearing poison. A shortcut
substitutes
`FlatBlock.content_hash` for the hygiene digest; the two hash different
inputs (full serialized `WireBlock` versus kind-prefixed derived content), so
every reported `content_hash` changes and the cache key mixes counts of the
serialized block with counts of its text. The projection digest already keys
a different cache, the boundary [`token_count`][token-count], which counts
`block.bytes`.
Required faults and enabling state: A tail with text, tool call, tool result
in text and content variants, media, an excluded reduced block, and a
terse_text_compression-substituted text block; the same input measured twice, then edited
under the same block ID. Change terse_text_compression identity and payload, protection,
coverage, reduction, role, and synthetic status independently. Interleave
sessions, exceed the session limit, change the store namespace A/B/A, panic
during a fill, reset, evict, and exceed byte limits with multiple blocks. Fill
all sixteen sessions past budget and recompute their retained-byte counters
using the same capacity-to-bucket model as production. This checks
accounting, not actual allocator RSS or hashbrown internals. The 16 MiB plus
fixed-container bound is post-operation retained storage, not peak
allocation.
Confidence: high - [Evidence](evidence/hygiene-digest-is-kind-prefixed-part-content.md).
[`part_measurement`][part-measure] and [`measure_tail_hygiene`][hygiene] are
source-verified; W3 owns the key-domain non-aliasing clause.
Existing check: [Shared-input checks](existing-checks.md#shared-input-equivalence)
include cold/warm identity, the frozen full-result digest, explicit digest and
token-key separation, invalidation, and bounded retention; all unaudited.
Impact: Reported hygiene hashes and cached token counts silently change
meaning.
Open questions: The local payoff decision is no longer supported by retained
measurement evidence. Both the pre-integration and integrated payoff receipts,
manifests, and raw samples were removed. Their passing verdicts and numerical
speedup claims are withdrawn; new retained evidence is required before any
future performance claim. This does not invalidate the digest-correctness
property or its retained executable checks.

The frozen characterization has agent-witnessed, transcript-only pre-memo
provenance, not an independently reexecuted or artifact-hash-verified run.

### replayed-synthetic-pair-arrives-unflagged-on-a-delta-turn

Type: reachability
Reachability: default-production
Status: invalidated
Exercised: yes - [The delta witness][synthetic-delta-witness] freezes a pair
on a HARD pass, reattaches two prefix messages, sends the pair unflagged in
the protected suffix, and observes a prepared firing with native output.
A third delta reuses all 84 prefix messages, including the normalized pair;
its captured production prompt and native bytes match a typed-flag baseline
prefix reconstruction. Since #828 the third delta reattaches the 84 messages
from the ready snapshot with the pair unflagged as sent, the pass projects
all 84 afresh, and the pinned prompt hash and native bytes still match the
typed-flag baseline.
Guarantee: A shared-input campaign reaches the situation in which the
normalized and un-normalized views of one request differ for a downstream
observer.
Check: `sometimes` - For some pass with `compaction_enabled`, the request is
a `tail_delta` body whose prefix [`expand_transform_tail_delta`][expand]
reattaches, at least one non-synthetic message carries a
[`synthetic_todo_`][todo-prefix] call or result id (the input condition under
which [`normalize_synthetic_todo_ingress`][normalize] adds an override; the
marker asserts the input, not the implementation's allocation), and
[`prepare_history_summarizer_fire`][history_summarizer-fire] runs on that pass with
`serve_native` on. The marker asserts these preconditions, not observer
agreement.
Fault/timing angle: A campaign that never combines prefix reattachment,
unflagged replay and a firing cannot witness the delta-specific observer
split.
Required faults and enabling state: A prior bust pass that froze a todo pair;
a harness replay of the pair without the `synthetic` marker, as
[`warm_cache_selection_bust...`][t-collapsed] constructs; a delta turn; a
configured `model_chain` so the firing is prepared; `serve_native` on. The
witness puts the pair in the protected tail. A pair inside the selected chunk
can retain the baseline `MissingBlockIdentity` refusal.
Confidence: medium - [Evidence](evidence/replayed-synthetic-pair-arrives-unflagged-on-a-delta-turn.md).
The override trigger and the delta expansion are source-verified; whether the
harness replays pairs on delta turns in production is inferred from the
plugin's delta protocol, not observed.
Existing check: [The delta witness][synthetic-delta-witness] asserts the input
flags and frozen call ID, configured compaction and model chain, positive
prefix reuse (removed by #828), and `history_summarizer.fired` before emitting the constant marker
`replayed-synthetic-pair-arrives-unflagged-on-a-delta-turn`. It compares captured
producer prompts, third-turn boundary and chunk inputs, and native bytes;
unaudited.
Impact: B2 can pass while the divergent observer is never reached.
Open questions:

- Invalidated by #829. The daemon no longer expands `tail_delta` bodies:
  `expand_transform_tail_delta` is deleted, a body that carries `tail_delta`
  is refused with `transform_tail_delta_retired`, and every request carries
  the whole captured array. No delta turn reattaches a prefix, so the
  situation this record names cannot occur, and the delta witness was
  deleted with the delta path. B2's shared-input equivalence stays with the
  full-array request.

## Cache-state load, pass trace, side channel, and meta preparation

### consolidated-cache-state-reads-match-per-consumer-loads

Type: safety
Reachability: default-production
Status: active
Exercised: partial - The no-fire CAS test and the emergency interleave test
exercise the post-commit load. The
[memory-store differential test](evidence/consolidated-cache-state-reads-match-per-consumer-loads.md#single-load-evidence)
compares the `revert_epoch`, `history_summarizer.state`, and
`publication_floor_ordinal` scalar reads and the `meta`-only load with
`MemoryStore::load` over absent keys, JSON `null`, booleans, unknown variants,
negative and textual epochs, a non-object `history_summarizer`, JSON5, malformed `meta`,
and malformed `core_state`; the daemon load-count test shows one pre-transform
`meta` load, no pre-transform full load, and one post-commit full load per
steady pass, split by the interleave hook, on handles the probe shows were
never re-created; the durable-phase test exercises `history_summarizer_active` on every
`PassState`.
Guarantee: Consolidating or narrowing `cache_state` loads never changes what
any consumer observes: a post-commit consumer sees its own commit, and a
scalar or `meta`-only projection decodes its field as the full load does and
fails where the full load fails on that field; the per-column and per-field
divergences (a corrupt `core_state`, a corrupt sibling field, a non-object
ancestor, an integer above `i64::MAX`) are recorded in the evidence, and a
pre-transform consumer that proceeds on a row whose `core_state` the full load
refuses does so only in a pass the transform's own snapshot then rejects before
any commit.
Check: `always` - Freshness: within one pass, every `cache_state` read that
executes after `commit_transform`, [`descend_lineage`][descend],
[`truncate_history_segments_for_revert`][truncate], or an awaited history_summarizer
firing observes a `row_version` at least as new as the one that work
returned, any CAS write derived from that read ([`record_no_fire`][no-fire]
under `loaded.row_version`) uses that value, and the two Emergency95
`publication_floor_ordinal` reads ([`:8884-8888`][floor-a],
[`:8943-8948`][floor-b]) stay distinct because their comparison is the rerun
trigger. Decode: for every stored `meta` text, a scalar projection of
`revert_epoch` and `history_summarizer.state` returns the same value as
`serde_json::from_str::<ModuleMeta>(meta)` when that succeeds, and when that
field fails to deserialize the consumer takes the branch it took on a failed
full load (`None` for the projection cache at
[`lookup_full_projection_cache`][epoch-read], deleted by #828, and
[`expand_transform_tail_delta`][epoch-read-delta], deleted by #829, `false` for
[`history_summarizer_active`][active]), except for the recorded divergences: a
corrupt `core_state` or a corrupt sibling field no longer takes that branch
(the pass proceeds and the transform's own snapshot load refuses the row
before any commit), a non-object `history_summarizer` reads as `Idle`, and an epoch
above `i64::MAX` fails the scalar read alone. `always` because the daemon
consumes these reads on every pass, not only under a fault.
Fault/timing angle: A consolidation reuses a snapshot taken before
`commit_transform` for a consumer placed after it, or reuses the first
`run_transform` snapshot for an Emergency95 rerun after an inline firing; a
narrow read returns NULL where [`revert_epoch`][meta-epoch] and
[`history_summarizer`][meta-history_summarizer] carry `#[serde(default)]` (`0`, `Idle`), or
succeeds on an unknown [`HistorySummarizerPhase`][phase] string or a `null` epoch
that serde rejects.
Required faults and enabling state: A pass that commits, then reaches
[`prepare_history_summarizer_fire`][prepare] with a new no-fire reason; an Emergency95
pass with a publication landing between the transform and the floor check
(C5); a CAS conflict injected between snapshot and commit so the
[retry loop][cas-retry] reloads; rows whose `meta` lacks `revert_epoch` or
`history_summarizer`, carries an unknown `history_summarizer.state`, or holds `null` under
`revert_epoch`; rows whose `core_state` is not valid JSON.
Confidence: high - [Evidence](evidence/consolidated-cache-state-reads-match-per-consumer-loads.md).
[`MemoryStore::load`][load] (one deferred read of
[`CACHE_STATE_FULL_SELECT`][full-select] decoding both columns), the three
pre-commit loads, the post-commit load, the floor reads, and the serde
defaults are source-verified.
Existing check: [State checks](existing-checks.md#cache-state-load-pass-trace-side-channel-and-meta-preparation)
cover the no-fire CAS, the emergency rerun, the CAS retry, and snapshot
pinning; none found for narrow-read equivalence; all unaudited.
Impact: A no-fire reason is never persisted, a rerun trigger disappears, a
stale projection-cache entry is selected, or a history_summarizer veto is cleared.
Open questions:

- Which of the three pre-commit loads (epoch, `history_summarizer_active`, snapshot)
  may share one snapshot? Merging them removes a window in which the epoch is
  read before a concurrent recut; the specification should state whether
  closing that window is intended. (needs human input)
- Must a narrow read fail the same way on a corrupt `core_state`, or may a
  meta-only read proceed? (needs human input)
- Does SQLite JSON path extraction return the first or the last duplicate
  key? Relevant only if a writer bypasses
  [`parse_json_with_unique_names`][unique]; none found for caller-influenced
  `meta`, and [`reset_session_for_recomp`][recomp] writes a self-generated
  `ModuleMeta`. Unresolved.

### pass-trace-writes-count-every-pass-outside-the-cache-cas

Type: safety
Reachability: default-production
Status: active
Exercised: partial - Reject, success, repeated-reject, frozen-state, status,
scheduler, and secret-session tests exist; the
[outcome test](evidence/pass-trace-writes-count-every-pass-outside-the-cache-cas.md#receive-cost-evidence)
covers a rejected, committed, and stable pass counting three receives and a
`pass_trace` receive failure beside a successful cache commit; none covers
`first_divergence` after a rejected pass or `receive_count` after an
Emergency95 rerun.
Guarantee: The receive breadcrumb is independent of the pass outcome and of
the cache-state CAS, and diagnostics can neither veto nor enlarge the state
commit.
Check: `always` - For each transform request that reaches the handler after
admission, `pass_trace.receive_count` increases by exactly one and
`last_received_at_ms` is set to the pass's receive time, whether the
transform later commits, stays stable, or is rejected (a settled pass's
receipt is written with its completion once its response is built, by an
after-pass job or on its own thread; a graceful shutdown waits for the job,
and an abrupt stop before its commit loses that one receive); `reject_count`
increases by exactly one on a rejection while `cache_state.row_version` is
unchanged; `first_divergence` is NULL after a rejected pass;
`scheduler_history` gains exactly one observation per accepted pass, from
either [`trace_pass_stable`][stable] or [`commit_transform`][commit-trace],
never both; a `pass_trace` write never changes `cache_state`; and a
`pass_trace` failure never aborts an otherwise valid cache commit unless the
specification states the new coupling. `always` because status, health, and
the plugin display read these counters on every request, and every call site
discards the trace result with `let _ =` ([the reject's
receipt][received-call], [the reject breadcrumb][rejected-call], [the
settled pass's `after_pass`][completed-call] with its `trace_pass_settled`,
[`record_stable_pass_trace`][stable-call]).
Fault/timing angle: A fold moves the bump after `run_transform`, so a rejected
or stable pass under-counts, or attaches it to every commit so a rerun
Emergency95 pass double-counts; inside a fused transaction a `pass_trace`
constraint failure or a `session_id` identity refusal rolls back the
cache-state row. The identity refusal is already reachable: a secret-bearing
`session_id` on a known session is [tolerated][flagged] only because the row
exists.
Required faults and enabling state: A transform that rejects (ordinal
violation); a stable pass; an Emergency95 pass that reruns and commits twice;
a CAS conflict on the first commit attempt so the [retry loop][cas-retry]
reruns `apply_once` and commits once (one breadcrumb, not zero or two); a
fresh session whose first pass commits; an injected failure in the
`pass_trace` upsert during a committing pass, injected through
[`fail_next_pass_trace_receive_for_test`][receive-seam], which fires inside
the receive transaction at its UPSERT; the older `fail_next_*_for_test` seams
cover the side channel, the authority route read, and memory_classifier tasks.
Confidence: high - [Evidence](evidence/pass-trace-writes-count-every-pass-outside-the-cache-cas.md).
[`trace_pass_received`][received] (its [doc][received-doc] says the write
never contends with or extends the pass commit),
[`trace_pass_completed`][completed] (its [doc][completed-doc] says it cannot
alter CAS semantics), [`trace_pass_rejected`][rejected],
[`trace_pass_settled`][settled] (the settled pass's receipt and completion,
written once its response is built), the
[`PassTrace` doc][passtrace-doc], and the in-commit upsert that initializes
`receive_count` to `0` and leaves it alone on conflict are source-verified.
[`load_pass_scheduler_history`][sched-history] has one non-store caller and
it is a [test][sched-test].
Existing check: [State checks](existing-checks.md#cache-state-load-pass-trace-side-channel-and-meta-preparation)
list seven pass-trace tests and the identity gate; all unaudited.
Impact: Rejected and stable passes disappear from status and health, or a
diagnostic write starts rolling back state commits.
Open questions:

- Is under-counting rejected passes an acceptable semantic change, or must
  the receive breadcrumb keep a home on the reject and stable paths? Existing
  tests encode `receive_count == reject_count` after rejects. (needs human
  input)
- If a fold is accepted, which of the two doc comments is rewritten, and what
  replaces the "never contends with the pass commit" promise? (needs human
  input)
- The `session_id` scan for `pass_trace` is owned by the `pass_trace` owner;
  a fold moves it under `cache_state`. [R3][r3]'s owner-relationship
  normalization decides whether that is a change.

### side-channel-drain-delivers-each-row-once-and-keeps-its-schedule

Type: safety
Reachability: explicit-config-only
Status: active
Exercised: partial - Restart redelivery and per-kind fault isolation exist;
the
[crash test](evidence/side-channel-drain-delivers-each-row-once-and-keeps-its-schedule.md#single-transaction-evidence)
covers a crash between the target insert and the retirement, and a drainer
that delivers rows another drainer already retired; a crash between a mark
commit and a delete commit is no longer constructible because delivery and
retirement share one commit; none covers ordering across firings, the
per-kind limit, or the backoff values.
Guarantee: The outbox row is the only duplicate guard for events and user
observations, and the drain's scheduling shape is unchanged by any
transaction restructuring.
Check: `always` - For every `history_summarizer_side_channel_outbox` row, the target
table receives exactly one row across all drains, restarts, and overlapping
drainers; the outbox state change that retires the row commits in the same
transaction as the target insert; and a delivery whose outbox row is no
longer pending when its transaction runs rolls back its target insert. A
drain visits kinds in the order of [`HISTORY_SUMMARIZER_SIDE_CHANNEL_KINDS`][kinds]
(`event`, `primer`, `user_observation`); within a kind it delivers due rows
ordered by `firing_seq, source_start, source_end, item_index` up to
`min(per_kind_limit, 32)`; a row is due only when
`next_attempt_at_ms <= now_ms`; a failed delivery increments
`attempt_count`, sets `next_attempt_at_ms = now + 1000 * 2^min(attempt, 6)`
capped at 60000, and stores the error capped at 2000 characters; a failure in
one kind does not stop other kinds; and the first bookkeeping error is
returned after the loop completes. `always` because
[`history_segment_events`][events-insert] and
[`user_memory_candidates`][obs-insert] are plain inserts with no dedupe
(only [`primer_candidates`][primer-insert] upserts), and these rules define
which rows a pass touches.
Fault/timing angle: A failure between the target insert and the
[retirement][retire] inside the delivery transaction; the publish task's own
drain ([after a publish][publish-drain]) overlapping the pass drain on one
session, so a drainer delivers a row another drainer already retired; a
session reset that re-issues an outbox key while a stale handle is in flight;
a target insert failing after the outbox state change in a reordered
transaction; an empty-drain shortcut that skips the
[sweep of rows an earlier build marked][delete-all]; a retirement that
changes which rows [count as pending][status-sc].
Required faults and enabling state: A published firing with events, primers,
and user observations; a failure injected inside the delivery transaction
after the insert; a second drainer that read the row before the first retired
it; a row deleted and re-created under its key with another payload while a
handle from the earlier read is held; multiple rows per kind across two
firings; an injected failure on one kind; `now_ms` before and after the
computed `next_attempt_at_ms`.
Confidence: high - [Evidence](evidence/side-channel-drain-delivers-each-row-once-and-keeps-its-schedule.md).
[`drain_history_summarizer_side_channels`][drain] and its [doc][drain-doc],
[`load_due_history_summarizer_side_channels`][load-due] with the
[order index][idx-order], [`deliver_history_summarizer_side_channel`][deliver],
[`retire_history_summarizer_side_channel_tx`][retire] (a `DELETE` under
`delivered_at_ms IS NULL` and the row's payload that requires
`changed == 1`), and [`record_history_summarizer_side_channel_failure`][failure] are
source-verified.
Existing check: [State checks](existing-checks.md#cache-state-load-pass-trace-side-channel-and-meta-preparation)
cover restart redelivery, per-kind isolation, CAS-loser enqueue, and revert
deletion; all unaudited.
Impact: A history_segment event or user observation is delivered twice or never,
or a pass drains rows it did not drain before.
Open questions: None.

### meta-json-preparation-scans-every-persisted-byte

Type: safety
Reachability: default-production
Status: active
Exercised: yes - Duplicate names, key-directed substitution, container
refusal, integrity refusal, and the cache-state policy test exist; the
[single-pass tests](evidence/meta-json-preparation-scans-every-persisted-byte.md#single-pass-evidence)
add byte identity of a clean stored `meta` against
`serde_json::to_string(meta)`, a secret in a nested `shadow_acked_watermarks`
value substituted and recorded, and a secret in a nested key refused. Block
identities no longer ride in `meta`; the same test holds their
`block_identities` rows to the same contract.
Guarantee: No byte reaches the `meta` column that the scanner did not walk,
and the audit receipt matches the bytes stored.
Check: `always` - For the `meta` text handed to [`json_content`][json-content]
at [`commit_transform`][commit-meta], the stored bytes are either
byte-identical to `serde_json::to_string(meta)` when no substitution occurred
(the [unchanged-input branch][clean-branch]) or the serialization of the
redacted tree; a duplicate object name at any depth refuses the write; every
object key is bound-checked and scanned, in the [object arm][walk-keys] of
the walk for containers it descends and by [`validate_json_keys`][keys] for a
subtree it judges whole; a detected value under an identity or integrity key
refuses; a protected key with a container value refuses; a protected scalar
substitutes and records a detection ([`record_observed_scan`][record-scan]);
and the recorded scan for field `meta` carries the same detections as the
walk observed. `always` because every committing pass runs this path.
Fault/timing angle: A single-pass redaction streams input and returns the
original bytes for an unchanged prefix while a later duplicate name shadows
an earlier value, which is the bypass the [comment][unique-doc] on
[`parse_json_with_unique_names`][unique] states; or it substitutes without
recording the detection.
Required faults and enabling state: `meta` text with duplicate names at top
level and nested; a secret in a nested object key such as a
`shadow_acked_watermarks` name; a secret under an integrity-named field such
as `tail_hygiene_baseline.content_signature`; a protected key holding an
object; a clean `meta` compared byte-for-byte with the stored column.
Confidence: high - [Evidence](evidence/meta-json-preparation-scans-every-persisted-byte.md).
The [policy][policy], [`prepare_json_content_collecting`][prepare-collecting],
[`prepare_json_content_single_pass`][single-pass],
[`prepare_value`][prepare-value], and the clean branch are source-verified;
every reader deserializes and the transform compares values
([`next_meta != loaded.meta`][value-compare]), so no reader depends on byte
form.
Existing check: [State checks](existing-checks.md#cache-state-load-pass-trace-side-channel-and-meta-preparation)
list eight preparation tests; the canonical policy records are
[preserved-identity-name-does-not-exempt-its-value][ms-preserved] and
[refused-durable-write-leaves-no-row-and-no-receipt][ms-refused]; all
unaudited.
Impact: A secret persists in `meta` under a shadowed duplicate name, or the
audit receipt and stored bytes disagree.
Open questions:

- Must a redacted `meta` keep today's alphabetical key order, or is any
  deserializable form acceptable? No reader depends on order. (needs human
  input)

### foreign-write-lands-between-pass-loads

Type: reachability
Reachability: default-production
Status: active
Exercised: yes - The
[emergency interleave test](evidence/foreign-write-lands-between-pass-loads.md#marker-evidence)
records the transform's committed `row_version` and the publish's committed
`row_version` from the store inside the hook and asserts the publish landed
after the transform. In upstream `e451a2b4`, publication follows the Emergency95
pre-hook floor read and precedes `prepare_history_summarizer_fire`'s load and the final
floor check. In relocation commit `d6060f79`, the hook instead precedes the
first floor read; that test requires four scalar reads and a response containing
the published fold. The final source restores `between_transform_and_prepare`
after the first floor read and gives abort/panic tests their own earlier
`after_transform_commit` gate. Its four Emergency95 tests pass with separate oracles:
six reads for Busy and four for this post-publish witness. One count does not
replace the other.
The post-publish witness therefore constructs the between-two-post-commit-reads
window required by the retained upstream check.
The witness reads through an Arc clone of the shared store, not an independently
opened connection or the publisher's captured return value.
Guarantee: A state-load campaign reaches the interleaving that distinguishes
one-load-per-pass from per-consumer loads.
Check: `sometimes` - For some pass, a foreign commit by another actor
(history_summarizer publish, wrapup recut, or state sync) through a second store
handle returns a `row_version` greater than the one the pass's transform
committed, and that commit returns between two of the pass's post-commit
`cache_state` reads (the [upstream hook](evidence/foreign-write-lands-between-pass-loads.md#marker-evidence)
sits after the Emergency95 pre-floor read and before `prepare_history_summarizer_fire`'s
load and the final floor check); both versions and the ordering are recorded from
the store and the actor, never from the pass's own read, which is what C1
tests. `sometimes` rather than `reachable` because the [final floor check][unit-settle-live]
executes on every non-subagent Emergency95 pass while the
interleaving that makes C1 meaningful may never occur.
Fault/timing angle: The window between `commit_transform` and
[`prepare_history_summarizer_fire`][unit-prepare-live] or the floor check.
Required faults and enabling state: A concurrent publish or recut committed
through a second handle inside that window; the
[`between_transform_and_prepare`][unit-between-hook] hook is the existing seam.
Confidence: high - [Evidence](evidence/foreign-write-lands-between-pass-loads.md).
The rerun logic and separated hooks are source-verified. C5's hook follows the
first floor read, matching upstream; W11's gate precedes lineage and guidance.
Existing check: [Emergency interleave test](existing-checks.md#cache-state-load-pass-trace-side-channel-and-meta-preparation)
constructs the between-two-post-commit-reads interleaving in the final source.
Unaudited.
Impact: A single-load design and the current design are indistinguishable to
the suite.
Open questions: None. Separate test-only gates preserve the C5 and W11 windows
without weakening either oracle.

### side-channel-row-is-due-during-a-drain

Type: reachability
Reachability: explicit-config-only
Status: active
Exercised: partial - [`status_diagnostics_surface_pending_history_summarizer_side_channel_failure`][t-status-sc]
constructs one pending `event` row and a pass whose drain delivers it;
[`history_summarizer_side_channel_faults_are_isolated_and_retryable_per_kind`][t-faults-sc]
leaves one pending row per kind, one kind at a time, and drains it directly;
the
[crash test](evidence/side-channel-row-is-due-during-a-drain.md#marker-evidence)
records the `DueSideChannelMarker` for all three kinds due in one direct
drain, a `reachable` witness for the drain function rather than a `sometimes`
witness for a handler pass; no run has all three kinds due in a handler pass
drain.
Guarantee: A cache-state campaign reaches a pass drain with a due outbox row
of each kind, so C3's per-row clauses are evaluated on real rows rather than
on an empty drain.
Check: `sometimes` - Under three constant markers
`side-channel-row-is-due-during-a-drain-event`, `-primer`, and
`-user-observation`, for some call to [`drain_history_summarizer_side_channels`][drain]
from the handler's pass drain ([`:8674-8678`][pass-drain]), the outbox holds
at entry, for that kind, at least one row with `delivered_at_ms IS NULL` and
`next_attempt_at_ms <= now_ms` for the `now_ms` the call passes (the due
predicate at [`:11631-11635`][due-predicate]). Each marker records the
pending rows read from the outbox and the drain's `now_ms` before delivery
runs, never the delivery result. `sometimes` because the drain lines execute
on every pass while a due row may never exist, so `reachable` would be
trivially satisfied.
Fault/timing angle: Under default configuration no [`model_chain`][cfg-models]
is set, so nothing publishes, the outbox is empty on every pass, and C3's
per-row clauses are never evaluated. With publishing,
[`publish_history_summarizer_chunk`][publish] drains inline right after its commit
([`:11486-11494`][publish-drain]), so the pass drain finds a due row only when
that inline delivery failed (the next attempt is
`now + 1000 * 2^min(attempt, 6)` ms, [`:11744-11748`][backoff]) or when the
process ended between the enqueue commit and the inline drain.
Required faults and enabling state: A published firing with events, primers,
and user observations (a direct `publish_history_summarizer_chunk` call in a unit
test, or a configured `model_chain` with
[`user_memory_collection_enabled`][cfg-user-mem]); a failed first delivery
for each kind through [`fail_next_history_summarizer_side_channel_for_test`][fail-sc],
which is set-valued and takes one call per kind, and is available to daemon
tests through the `test-support` dev-dependency
([`Cargo.toml:97-98`][daemon-cargo]), or a store reopen between publish and
drain on the [restart test][t-restart] pattern; a pass whose `pass_now` is at
or past `next_attempt_at_ms`, 1000 ms after the first failure.
Confidence: high - [Evidence](evidence/side-channel-row-is-due-during-a-drain.md).
The pass drain call, the due predicate, the inline publish drain, the
backoff, the seam, and the two fixtures are source-verified.
Existing check: [State checks](existing-checks.md#cache-state-load-pass-trace-side-channel-and-meta-preparation)
list restart redelivery, per-kind isolation, and the daemon status test;
all unaudited; none records a marker.
Impact: C3 passes on an empty drain on every pass of a default campaign.
Open questions: None.

## Plugin pre-send

### cached-todowrite-verdict-never-lifts-a-deny-or-outlives-its-inputs

Type: safety
Reachability: default-production
Status: active
Exercised: yes - Hook fixtures exercise rejection and timeout after a cached
deny, missing clients, shared fresh hits, agent and session isolation, all
declared invalidations, and shared pending capture/transform reads, including
an empty host agent normalized to absence. Resolver fixtures exercise the TTL
boundary at lookup
and settlement, shared timeout, missing named agents, malformed SDK evidence,
empty-cache and expired-allow failure, late completion fencing, and eviction.
Guarantee: An unavailable, rejected, timed-out, or invalidated permission read
reports todowrite absent, and a cache hit uses only the last successful,
invalidation-free read for the same session and active agent within 30 seconds.
Check: `always` - Failed reads produce `todo_tool_present: false` and suppress
capture even with an empty cache or expired allow. A fresh hit performs no SDK
read and equals the live evaluator at the latest successful read for the same
`(sessionId, toolName, activeAgent)`, subject to the unchanged frozen tools-map
and compaction gates. Freshness ends at read-start plus 30,000 monotonic
milliseconds or invalidation, whichever comes first. The core key distinguishes
undefined from every string; both host hooks normalize an empty agent to
undefined and evaluate session rules alone. Overlapping same-key reads share
one fill while it remains
valid, so two successful allows cannot invent a deny. A completion after
invalidation, deletion, eviction, or TTL expiry cannot publish or return an
allow. These are per-read safety checks, not campaign occurrence checks.
Fault/timing angle: The [shared resolver][permission-cache-resolver] owns the
2,000 ms timeout and the cache. Undefined-agent reads require only
`session.get`; named-agent reads also require `app.agents`.
The pending promise belongs to one LRU entry;
followers share its deadline rather than restart it. Entry identity and an
explicit invalidation flag reject superseded completions. Publication and
caller return both check read-start expiry, including after event-loop stalls.
Only a successful, still-valid result can publish. Every `session.updated`,
`session.compacted`, and `/eidnara-flush` expire all agent entries for that session
without erasing their successful verdicts; `session.deleted` removes them.
There is no permission-change subscription. A silent edit can remain
unobserved within the approved 30-second window.
Required faults and enabling state: A frozen callable tools map and enabled
compaction; a successful deny followed by expiry or freshness invalidation
and SDK rejection or timeout; empty-cache and expired-allow failures; distinct
session and agent identities; each invalidation; delayed completions across
invalidation, deletion, timeout, TTL expiry, and pending-entry eviction.
Confidence: high - [Evidence](evidence/cached-todowrite-verdict-never-lifts-a-deny-or-outlives-its-inputs.md).
The focused Bun campaign passes 170 tests across six files. This establishes
the constructed cases, not exhaustive interleavings or a latency benefit.
Existing check: [Plugin checks](existing-checks.md#plugin-pre-send) cover
the hook witnesses, resolver lifetime matrix, unchanged availability and
evaluation rules, and empty-cache timeout outcomes; adequacy remains unaudited.
Impact: A denied `todowrite` is reported present, so the host injects a
synthetic pair the harness cannot execute, or an allowed one is reported
absent.
Open questions: None. User approval provenance for the changed failure default
and accepted staleness window is appended to the evidence investigation log.

[permission-cache-resolver]: ../../../../packages/opencode-plugin/src/hooks/context/eidnara-reduce-availability.ts#L306-L362

### mid-turn-read-is-invariant-under-query-collapse-and-statement-caching

Type: safety
Reachability: default-production
Status: active
Exercised: yes - The example-state suite compares against a frozen predicate,
then repeats with another session. Both native adapters exercise statement
reuse, close, path changes, deletion, and same-path replacement. The transform
hook observes idle, a committed user part, and a replacement database.
Guarantee: On static snapshots where each part's session matches its owning
message's session, query collapse and statement caching preserve the mid-turn
answer; read errors stay fail-closed and native statements never outlive their
connection or accumulate outside the bounded cache.
Check: `always` - Under the user-approved association scope, the collapsed
[`isMidTurn`][ismidturn] returns the same boolean on the static corpus as the
[frozen reference][midturn-reference] from
`7ed1e9845af1a76ff04c31d95ea811367a926bb0`. Let A be the latest message by
`(time_created DESC, id DESC)` with `role = 'assistant'` that is not both
`summary = 1` and `finish = 'stop'`, using the `json_valid` CASE guard so
malformed `data` reads as NULL; return true if any `role = 'user'` message
with `(time_created, id)` greater than A's (using `-1` and `""` for nullish
time and id) and no same-session part of `type = 'compaction'` is real,
meaning it has no parts, or some part parses as an object, is not machine-authored
(`synthetic`, `syntheticTodoMarker`, `ignored`, or `metadata.marker.kind`),
and is a non-text typed part or a text part with non-empty cleaned text;
otherwise false if A's id is not a string, true if the SQL-extracted
`time.completed` is not a JavaScript number,
true if A's `finish = 'tool-calls'`, else true iff some part of A parses as
an object with `type = 'tool'`, is not provider-executed, and is not
machine-authored; a missing database returns false and any error on an
existing database returns true. Part parsing, exact provider flags, machine
flags, and cleaned text stay in JavaScript. Every cached statement belongs
to the [read-only connection][dbcache] that prepared it. Two consecutive
reads reuse statements, not results. A path change, missing file, explicit
close, or changed `(st_dev, st_ino)` discards the connection and its cache
before another callback. Caller-held handles retain only SQL and the owner,
not native statements. Eviction and uncached execution release native handles
without waiting for GC; repeated `get`/`all` calls reprepare when needed.
`always` because each evaluated corpus state must agree and closed or retired
native statements must never execute.
Fault/timing angle: [`isMidTurnFromOpenCodeDb`][midturndb] reads two tables
without a transaction, so a writer landing between the assistant query and
the [candidate query][newer] can make the reads inconsistent. The user
candidate class is one statement with a same-session part join and exclusion;
the assistant row and, only for a completed non-`tool-calls` assistant, its
parts are two more, in the reference's order. A streaming or `tool-calls`
assistant answers from its row without reading `part`. No jointly atomic
snapshot is promised. Static equivalence does not imply
equal answers under arbitrary concurrent-writer schedules. A stat before and
after every native open checks replacement, including Node connection
recycling. Bun finalizes retired statements; Node lacks a statement finalizer
and closes the native connection on retirement. The next read reopens it with
the same identity checks. Close attempts every cached finalizer and closes the
native database in `finally` even if a finalizer throws.
Required faults and enabling state: A populated `message`/`part` pair with
the shapes the tests build (streaming assistant, `tool-calls` tail,
compaction summary after `tool-calls`, same-millisecond rows, malformed JSON
rows and parts, marker-only user parts); rows from a second session sharing
the database; a read error on an existing database; a connection replacement
or close between two passes while cached statements exist; a database file
replaced at the same path between two passes (renamed over, or deleted and
recreated with different rows) while the connection is cached, with the
file identity read before and after; eviction and oversized SQL/bind removal
paths, throwing executions, and a finalizer failure; repeated logical handles,
bounded array binds, named binds, and a partless user on both native adapters;
normal 800-ID time/part chunks between mid-turn reads, with native prepare and
close counters and connection identities observed on both runtimes; lists
growing from 801 to 870 IDs across 70 final-chunk widths, with exact returned
maps, ordered message/part contents, frozen inputs and stable native identities;
a streaming and a `tool-calls` assistant each holding 40 tool parts, with the
rows every read materializes counted.
Confidence: medium - [Evidence](evidence/mid-turn-read-is-invariant-under-query-collapse-and-statement-caching.md).
The local differential and native lifetime checks pass. No production latency
or native-heap-size claim follows from those checks.
Existing check: [Plugin checks](existing-checks.md#plugin-pre-send) cover
the differential states, both native caches, the actual transform hook, the
wrapper, overrides, and spread positional binds; all unaudited for adequacy.
Impact: A pass is treated as mid-turn when it is not, or a cached statement
executes against a closed connection.
Open questions:

- Whether a collapsed query's plan depends on an index that exists in
  OpenCode's schema is unresolved, needs the pinned OpenCode schema; every
  fixture declares only `id TEXT PRIMARY KEY`.
- Does OpenCode ever replace `opencode.db` in place (rename over, or delete
  and recreate) while a plugin process holds a read-only handle? Nothing in
  this repository states its write behavior. The implementation assumes it
  can happen and checks identity regardless. (needs external input)

### paged-body-measure-equals-declared-frame-length-and-fits-host-caps

Type: safety
Reachability: default-production
Status: active
Exercised: partial - The [carrier campaign][carrier-campaign] joins the pager,
module transport, body encoder, header encoding, and UTF-8 writer at an
injected native-writer fake. The live hook sends the carrier. A separate real
host run completes twelve transforms, stages nine pages, and preserves six
lone-surrogate refusals; one oversized scalar body is refused by the
pager. Actual TypeScript native attachment is unavailable on this host.
Guarantee: The length the plugin measures for paging is the length the frame
writer declares and emits for the same serialized snapshot, and pages with
Rust-valid strings fit the host's page cap while lone surrogates retain their
encoded bytes and existing host refusal.
Check: `always` - For every `{ page, bytes }` emitted by
[`buildPagedModuleTransformPayloads`][paged], `bytes` equals
the carried text's UTF-8 length, the decoded header length, and the captured
byte-array length, with byte-for-byte equality to that text. For Rust-valid
JSON carrying `transform_page_index`, require
`serde_json::to_vec(&request).len() <= 524288` and actual host page admission
without a size refusal. The unpaged fast path retains only its original
`wireBytes <= 524288` paging threshold; the host applies its 32 MiB raw
transform limit, not the reserialized page cap, to that request. For the
lone-surrogate corpus, require unchanged bytes and
`host.unrecognized_request_shape`, not acceptance. This scope is the owner's
approved disposition of the [original counterexamples][page-admission-probe].
`always` applies to each admitted snapshot, not to a sum across pages.
Fault/timing angle: Source getters and `toJSON` run before snapshot creation;
mutation after measurement cannot alter the stored text. Ordinary object
fields cannot impersonate the private symbol identity. Numeric tokens parsed
as f64 can expand on the host, so paged packing charges a separate conservative
growth bound and never adds that allowance to exact wire telemetry.
Invalid strings retain byte-only packing to preserve their parse refusal.
Required faults and enabling state: Unicode and escaped control characters;
high and low lone surrogates; unpaged, intermediate, final, and continuation
pages; exact-cap and over-cap scalar bodies; f64 growth near the cap; source
getters, `toJSON`, post-measurement mutation, and ordinary-field collisions.
Confidence: medium - [Evidence](evidence/paged-body-measure-equals-declared-frame-length-and-fits-host-caps.md).
The scoped corpus passes at the writer-fake and real-host seams. The numeric
bound uses the existing integer-token classifier and the locked serializer's
24-byte f64 bound, not a second approximate number renderer. This is not an
end-to-end TypeScript native-attachment or performance result.
Existing check: [Plugin checks](existing-checks.md#plugin-pre-send) cover
the joint writer, snapshot mutation, stringify spies, plain objects, live
hook, and real-host corpus; all unaudited.
Impact: A frame declares a length it does not emit, or a page the plugin
accepted is refused by the host with `buffer_overflow`.
Open questions:

- Which supported runtime can execute the TypeScript path through an actual
  native channel on this host? The tested Bun and Node capability probes
  refuse startup.

[page-admission-probe]: evidence/paged-body-measure-equals-declared-frame-length-and-fits-host-caps.md#q-what-does-the-real-host-admission-probe-establish
[carrier-campaign]: evidence/paged-body-measure-equals-declared-frame-length-and-fits-host-caps.md#q-what-do-the-unpaged-correction-and-registered-cargo-test-prove

### log-lines-keep-sanitizer-and-file-hardening-guarantees

Type: safety
Reachability: default-production
Status: active
Exercised: yes - Production-mode subprocesses check default and info-level
sanitization, truncation, modes, symlink and foreign-owner refusal, swallowed
batches, and exit flush. Real transforms and events exercise debug, warn,
and off with equal served bytes and unchanged failure fallback.
Guarantee: A level gate removes lines; it never weakens the sanitization,
truncation, permissions, or swallow accounting of the lines that remain.
Check: `always` - Every line the logger appends begins with an ISO-8601
timestamp in brackets, contains no code point in `0x00-0x08`, `0x0b-0x1f`,
or `0x7f`, has `\n`, `\r`, and `\t` flattened to spaces, has each field
truncated at `MAX_FIELD_CHARS = 2048` with a trailing ellipsis
([`sanitizeField`][sanitize]), and is written through a descriptor opened
with `O_WRONLY|O_APPEND|O_CREAT|O_NOFOLLOW|O_NONBLOCK` at mode `0600` under a
managed `0700` chain owned by the current uid ([`ensureLogDir`][ensuredir],
[`appendPrivate`][appendpriv]); a write failure increments
`swallowedWriteCount` once per failed batch and never throws. A gated call
does not inspect caller objects, sanitize, serialize, timestamp, schedule a
flush, or write. Explicit and exit flushes still drain admitted entries after
the level becomes off. `always` because the sanitizer and
hardening are the only defense against log forgery and symlink redirection,
and a gate changes which lines exist, not what a written line may contain.
Fault/timing angle: The shared [`writeLog` gate][sessionlog] precedes session
prefix conversion and all entry processing. Calls remain observable through
the level methods, including the [per-pass debug spy][t244]. Environment
changes apply on the next call, not to an already-buffered batch.
Untagged calls use info regardless of message wording. Warn/error thresholds
cover only explicitly classified paths; info retains other diagnostic errors.
Call-site argument construction still runs before the shared gate.
`sanitizeField` does not strip C1 controls or `U+2028`/`U+2029`; that is the
current contract, not a defect claim.
Required faults and enabling state: Untrusted text with embedded newlines and
control characters in a message or data field; file and managed-directory
symlinks; a foreign uid returned by the directory-stat seam; caller getters
and `toJSON` under a rejecting level; a pending batch when the level turns off.
Confidence: high - [Evidence](evidence/log-lines-keep-sanitizer-and-file-hardening-guarantees.md).
The [gate, hardening, and hook checks][log-gate-checks] pass locally. The
[batched flush][flush] remains bounded at 50 lines or 500 ms. Logging does not
invoke [`shared/redaction.ts`][redaction]; the gate adds no secret-redaction
policy, cache, or claim about end-to-end latency.
Existing check: [Plugin checks](existing-checks.md#plugin-pre-send) cover
control characters, size bound, modes, symlink, swallow counter, exit flush,
level ordering, zero-work rejection, and actual transform/event lines; all
unaudited for independent adequacy review.
Impact: Untrusted text forges log lines, or the log is redirected through a
symlink.
Open questions:

- Provider error bodies and model output reach the log unredacted; the CLI
  redacts on export. Is that the intended boundary, or must the plugin
  redact before write? (needs human input)

### todowrite-deny-then-read-failure-is-exercised

Type: reachability
Reachability: test-only
Status: active
Exercised: yes - The hook fixture constructs both rejection and timeout after
a stored deny, for transform and capture independently.
Guarantee: The campaign independently witnesses a cached deny followed by a
failed live read at least once, regardless of the returned verdict.
Check: `sometimes` - For some pass, both preconditions hold independently:
`peekToolPermissionDeniedForTest(sessionId, "todowrite", activeAgent) === true` at
resolver entry, and the live read for that
same pass rejects or times out. The marker asserts the preconditions, not
the outcome. This is a reachability witness, not evidence that cached deny
changes the outcome relative to the fail-closed empty-cache case.
Fault/timing angle: An earlier successful read stores `true`; expiry or
freshness invalidation forces a later live read without erasing that deny.
Required faults and enabling state: An SDK fake that answers `deny` once and
then rejects or hangs; a session whose map verdict is frozen and callable.
Confidence: high - [Evidence](evidence/todowrite-deny-then-read-failure-is-exercised.md).
The [constant hook marker][permission-failure-witness] asserts the entry
snapshot, SDK invocation, and observed Error or TimeoutError separately from
the wire-body and capture-suppression assertions. Both variants pass.
Existing check: [hook.test.ts:2827][permission-failure-test] drives the public
hook with SDK mocks and Bun fake timers; adequacy remains unaudited.
Impact: P1's fallback clause passes without the window ever opening.
Open questions: None.

[permission-failure-witness]: ../../../../packages/opencode-plugin/src/hooks/context/hook.test.ts#L2827-L2911
[permission-failure-test]: ../../../../packages/opencode-plugin/src/hooks/context/hook.test.ts#L2827

## Ring arena and direct frame

### arena-residency-is-bounded-by-admission-and-one-punch-batch

Type: safety
Reachability: default-production
Status: active
Exercised: partial - The admission quotient and the batch boundary have
tests; none asserts the dead-byte inequality over a long run or measures an
idle ring.
Guarantee: The host's only memory ceiling on the ring is a hard admission
bound on virtual arena bytes, and the bytes a producer ring keeps resident
beyond its live and pending frames are bounded by one punch batch plus one
boundary page, with an aborted reservation contributing nothing.
Check: `always` - At every admission decision the sum of `arena_bytes`
charged to admitted connections is at most
[`MAX_RING_RESIDENT_BYTES`][max-resident], the host refuses
(`ExceedsResidentBytes` at [startup][process-limits], connection refusal at
runtime) rather than exceed it, and the bound is evaluated on the grant's
virtual arena size, never on `mincore` residency. After every return from
[`reclaim_completed_inner`][reclaim],
`arena_reclaimed - punched < punch_batch_bytes()` holds for the producer
handle (the branch at [`:2129-2134`][punch-decision] punches when the run
reaches [`punch_batch_bytes`][batch], `arena_bytes / 4`, so 16 MiB at the
[64 MiB arena][arena-const]), and after every [`abort_reservation`][abort] no
page of the aborted range is resident. `always` because the admission check
has no legal exception, and the dead-byte inequality is the current implicit
residency bound; if punching moves to idle, the record's check becomes the
replacement bound the specification states, evaluated at every idle point of
the [endpoint loop][idle-select].
Fault/timing angle: A deferred-punch design that reads the constant's name
as an RSS promise adds an invariant with no oracle; one that treats it as a
budget for unpunched bytes lets one idle ring hold its full 64 MiB per
direction resident, which the current bound already permits. Punching is
coupled to the next [`try_reserve`][try-reserve], so an idle ring after a
burst keeps up to one batch resident until the next publish. The client
runs the same crate for the peer-to-host direction
([`reserve_until` called by shm-native][native-reserve]) and has no `trim` caller
either, so a host-only change alters one direction.
Required faults and enabling state: `max_connections` above
[`affordable_connections`][affordable]; a connection attempt when every
affordable slot is charged; a released run of at least one batch on an
otherwise idle ring; a reservation written then aborted; a wrapped run
crossing the arena end so [`removal_ranges`][removal-ranges] splits.
Confidence: high - [Evidence](evidence/arena-residency-is-bounded-by-admission-and-one-punch-batch.md).
The quotient, [`process_limits`][process-limits], the
[configuration validation][config-validate], the reclaim branch, the batch
divisor, and the abort punch are source-verified. No production code reads
residency; [`resident_arena_pages`][resident-api] is a test-only probe.
Existing check: [Ring checks](existing-checks.md#ring-arena-and-direct-frame)
cover the quotient, the batch boundary, abort residency, reuse as zeroes,
sub-page releases, and punch-failure quarantine; all unaudited.
Impact: A relocation of punching silently changes the residency bound, or a
new residency check is added with nothing to test it against.
Open questions:

- Does the specification intend a physical residency bound at all, or only to
  preserve the admission bound and the per-ring dead-byte bound? (needs human
  input)
- What is the replacement bound when punching is deferred: bytes, pages, a
  time since the last reserve, or "punched by the next idle point"? (needs
  human input)
- Does an idle-time punch count as a "timed ring" activity under
  [§7.7][wire77], which forbids a timed ring poll and any prefault? (needs
  human input)

### arena-payload-copies-keep-the-address-derived-atomic-shape

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `to_vec` allocates without zero-fill and copies through
`copy_out_uninit`; under the [Miri job][ci-miri],
`copy_out_uninit_initializes_every_byte_at_every_alignment_and_length`
reads back an uninitialized destination at 32 shifts, which reach every head
length and every count of leading single words, and at every length through a
full head and lead, two full steps, and three single words; outside Miri the
same test copies into a sentinel-filled buffer, which exposes a skipped byte in
the aarch64 step kernels;
`to_vec_copies_every_body_length_without_a_zero_fill` covers every body
length through a lease, and
`a_span_length_mismatch_refuses_before_writing_any_byte` shows a mismatched
destination returns `LengthMismatch` with no byte written; skipping one tail
byte, one head byte, or one word in `copy_out_uninit` fails the first under
Miri as an uninitialized read. `to_vec` forms one span of exactly `body_len`
bytes, so a mismatched span is unreachable through it and is witnessed at the
span API.
The round-trip, concurrent-writer, and per-byte agreement tests still run;
the concurrent-writer test also checks that every copied word holds eight
equal bytes, which the aarch64 step kernels must keep natively, and the
[Valgrind job][ci-valgrind] round-trips frames through `to_vec`.
Guarantee: A concurrent peer store of the same shape yields stale bytes,
never a mixed-size data race, and a receiver never reads uninitialized
process memory as payload.
Check: `always` - Every byte moved between the arena and process memory goes
through [`copy_in`][copy-in], [`copy_out`][copy-out], `read_byte`, or
`checksum`, each of which partitions the range with
[`AccessShape::of(address, len)`][shape]; no `&[u8]` or `&mut [u8]` is
formed over arena bytes; and [`to_vec`][to-vec], which skips the zero-fill,
returns a `Vec` whose every byte in `0..body_len` was written by
[`copy_out_uninit`][copy-out-uninit] before the `Vec` is observable, or
returns `Err` without exposing the buffer. On aarch64 outside Miri, each
32-byte step of [`copy_out_uninit`][copy-step-out] and [`copy_in`][copy-step-in]
moves its four aligned words through one `ldp q` and one `stp q`; Arm ARM
B2.2.1 treats a 128-bit SIMD&FP access at a 64-bit-aligned address as a pair
of single-copy-atomic 64-bit accesses, and with FEAT_LS64WB a 32-byte-aligned
pair as one 256-bit single-copy-atomic access, which still moves each
overlapped word whole, so each arena word keeps the address and width the
shape assigns. Miri and every other target run the portable
`AtomicU64` step definitions. `always` because the soundness argument in the
[`LeaseSpan` contract][span-safety] and the crate's [AGENTS.md][agents]
treat this as a verification boundary.
Fault/timing angle: `to_vec` reserves capacity and sets the length only
after `copy_to_uninit` returns `Ok`, so the initialization proof rests on the
span's length check, which refuses before writing, and on
`copy_out_uninit` writing every byte of the range `AccessShape` partitions.
`copy_out_uninit` copies up to three leading single words so every step
starts on a 32-byte boundary; the words and widths stay those the shape
assigns. Any early `Err` drops the buffer unexposed. A `memcpy` replacement forms a
reference over peer-writable memory, which the shm-transport catalog's
[no-reference record][shm-noref] forbids.
Required faults and enabling state: A peer writing the same span while the
host copies (the [Miri thread test][t-concurrent] constructs it); a
destination whose length differs from the span's; a span starting at each of
the eight word offsets.
Confidence: high - [Evidence](evidence/arena-payload-copies-keep-the-address-derived-atomic-shape.md).
The shape derivation, both copies, the uninitialized `to_vec` buffer, and the
raw-pointer
[exclusive-write documentation][span-ptr] are source-verified; the aarch64
step kernels are source-verified against Arm ARM B2.2.1 and checked natively
and under memcheck on an aarch64 host, since Miri cannot execute inline
assembly; [`InboundFrame::into_private`][receive-to-vec] calls `to_vec` on
every inbound frame with a body (corrected from `receive_one`, which now
delivers the lease) and [`write_reservation`][write-res] calls `copy_in` on
every outbound frame.
Existing check: [Ring checks](existing-checks.md#ring-arena-and-direct-frame)
include the six lease copy tests under the [Miri job][ci-miri], three of
them required witnesses there, and the [Valgrind job][ci-valgrind]; all
unaudited.
Impact: A torn multi-byte read or an uninitialized payload byte reaches the
handler.
Open questions:
- No CI job runs on aarch64, so the `ldp q`/`stp q` step kernels run only in
  native and memcheck runs on aarch64 hosts; the CI Miri and Valgrind jobs
  check the portable steps on x86-64. Whether to add an aarch64 runner is a CI
  decision. (needs human input)

### direct-frame-publishes-declared-length-or-nothing-and-holds-its-charges

Type: safety
Reachability: default-production - the daemon's `settle_prepared_via` sends
every transform and exact-length response through `settle_direct_with` and
`RequestCtx::output_from_direct_write`.
Status: active
Exercised: yes - `a_direct_frame_holds_body_plus_header_until_commit_or_returns_it_on_failure`
(in-crate, `ring_transport.rs`) holds the charge at body plus header while the
frame waits and while it serializes, and returns it after an exact,
underfilled, overfilled, failed, or panicking serializer, with no partial
frame and a reusable slot;
`transform_and_exact_bodies_settle_direct_with_the_owned_bytes`
(`daemon/src/lib.rs`) drives the production branch and shows transform and
exact bodies take the direct reservation with the owned path's bytes while
JSON bodies stay owned;
`a_failed_direct_serializer_publishes_nothing_and_returns_its_charge`
(`host-runtime/tests/direct_frames.rs`) drives the four fault arms of the
`direct_fill` fixture through a real host and ring at the one-frame egress
floor and reads one `direct_serialize_failure.observed` count per arm from
`host.status`; the deadline arm keeps its in-crate test, which classifies a
late commit as `DirectFailure::Commit` rather than a body failure;
`a_settled_direct_response_holds_its_decode_charges_until_it_publishes`
(`daemon/src/transform_unit/host_tests.rs`) holds a real transform response
between the daemon's `handle` and publication and finds the decode's scratch
charges still held, then released once the response publishes;
`a_held_response_keeps_its_request_charges_until_its_direct_serializer_runs`
(`daemon/src/lib.rs`) shows the charges travel with the direct serializer,
return once it runs, stay off a retained clone, and drop at once for an error
outcome.
Guarantee: The direct path never publishes a frame whose body differs from
its header's declared length, a mid-write failure leaves no hole, partial
frame, or leaked slot, and deferring serialization releases neither the
egress charge nor the source bytes before they reach the ring.
Check: `always` - For every [`DirectFrame`][direct-frame] handed to
[`publish_direct`][publish-direct], either the serializer writes exactly
`body_len` bytes and `commit(body_len)` publishes one frame whose header
`len` equals `body_len`, or no frame becomes visible: a short write fails
`commit` with `Underfill` ([`:2533-2570`][commit-underfill]), an over-write
fails [`ReservationWriter::write`][res-writer] through
[`ProducerReservation::write`][res-write] with `Overflow`, a serializer `Err`
or panic drops the reservation, and each path runs
[`abort_reservation`][abort]. A Direct [`OutputBuffer`][outbuf] holds an
egress `ByteCharge` of exactly `exact_len + HEADER_LEN`
([`reserve_direct`][reserve-direct]), [`into_parts`][into-parts] passes it
through unshrunk, the charge drops only after `commit` in
[`Publisher::try_publish`][publish-one], and any request-owned bytes the serializer
closure captures count as retained until that point. `always` because
[`prepare_commit`][prepare-commit] checks the declared length against
`body_len` on every commit, there is no partial-frame state, and [E2][e2]
requires each charge to cover its resource's lifetime.
Fault/timing angle: The serializer runs on the [endpoint thread][idle-select]
after `try_reserve_in` returns, so its CPU time holds a ring reservation and
blocks inbound receives; a serializer that finishes after `frame_deadline` is
refused at [`commit_before`][commit-before]. Every `publish_direct` error is
reported through `Publisher::try_publish` as
[`ReadClose::Corrupt("shared-memory publish failed")`][publish-fail], which
closes the whole connection, while the owned path turns the same failure into
a request-scoped `encode_failed` terminal in
[`settle_prepared_with`][settle-with]. The connection close is the decided
classification: the daemon measures every direct body before reserving it,
and `write_measured` writes the same immutable source at that length, so a
publication-time mismatch is a writer-integrity fault rather than a
request-scoped encoding error; a measurement failure still settles the
request as `encode_failed` before any reservation. A body failure (serializer
`Err`, panic, or a written length other than `body_len`) also increments
`direct_serialize_failure.observed` in `host.status`; a refused commit leaves
it unchanged. Two charges cover a direct frame until commit. The egress
charge of the measured length plus header covers the ring bytes. The decode's
scratch charges cover the source: the pass shares its charges with the
response through `PreparedOutcome::holding`, and `handle` hands any charges
left in its meter to the response the same way. The serializer owns the
`PreparedOutput` and its held charges, so both drop when the serializer runs
or when the queued frame drops; a cancelled or retired generation drops the
queued frame with its closure and releases both. A clone of the output, such
as the completed-page replay copy, starts with an empty charge list, and its
retaining cache charges it against the completed-response budget.
Required faults and enabling state: A serializer that writes `body_len - 1`,
`body_len + 1`, returns `Err` after some bytes, or panics; a body wrapping
the arena end; a deadline expiring during serialization; a direct response
queued behind slow egress with the handler future gone (T4); generation
retirement with a direct frame queued; an egress budget near capacity.
Confidence: medium - [Evidence](evidence/direct-frame-publishes-declared-length-or-nothing-and-holds-its-charges.md).
The reservation, writer, commit, abort, charge, and failure classification
are source-verified, and the daemon's transform and exact-length responses
are the production sender.
Existing check: [Ring checks](existing-checks.md#ring-arena-and-direct-frame)
cover the deadline arm, quarantine at ring level, the owned-arm `into_parts`
cases, the direct arm's charge through the in-crate hold-or-return test and
the two daemon charge tests, the four fault arms through the real-host test,
and the production settlement branch; none for a queued direct frame dropped
by generation retirement; all unaudited.
Impact: A response that won settlement closes the connection for every
in-flight request, or source bytes outlive the charge that admitted them.
[The host-runtime terminal record][hr-terminal] holds trivially on the
failure arm because nothing is emitted; the settled `Response` is then never
delivered, which [its publication-failure record][hr-pubfail] already covers
for owned frames.
Open questions: None.

### direct-frame-outlives-its-handler-before-publication

Type: reachability
Reachability: default-production - every daemon transform or exact-length
response takes the direct path and is queued from `settle` after its
handler future completes.
Status: active
Exercised: yes - `a_direct_frame_serializes_after_its_handler_has_ended`
(`host-runtime/tests/direct_frames.rs`) counts a `direct_fill` serializer
that runs after a drop guard in its handler future has fired, and asserts
the count is one.
Guarantee: A direct-serialize campaign reaches the window in which the
serializer closure is the only owner of the response's source bytes.
Check: `sometimes` - For some request, an `OutboundFrame` carrying a
[`DirectFrame`][direct-frame] is queued, the handler future that produced it
has returned or been dropped, and [`Publisher::try_publish`][publish-one] has not yet
committed. The marker asserts these three preconditions, not the charge
accounting.
Fault/timing angle: For a unary response the frame is queued from `settle`
after the handler future has completed (`dispatch.rs:962-1001` joins the
future and calls `settle` at `:1001`; `:409-420` emits the frame), so the
closure outlives the handler whenever the frame is queued. With an idle ring
and a free endpoint thread the window between queueing and commit is short
and a marker can miss it. The endpoint thread can serialize before the
handler returns only for a stream item sent through `StreamSink::send`
(`:556-582`); the transform response is unary.
Required faults and enabling state: A slow egress or a held ring reservation
ahead of the direct frame, to lengthen the window so the marker can observe
it; a handler that returns immediately after
[`output_from_writer`][from-writer]; observation of handler completion (the
joined future) and of the `Publisher::try_publish` commit as separate events.
Confidence: medium - [Evidence](evidence/direct-frame-outlives-its-handler-before-publication.md).
The queueing and commit points are source-verified, and the daemon's
transform and exact-length responses are the production sender; the marker
test observes the window through the `direct_fill` fixture arm.
Existing check: [Ring checks](existing-checks.md#ring-arena-and-direct-frame)
list `a_direct_frame_serializes_after_its_handler_has_ended` as the T4
marker; unaudited.
Impact: T3's charge clause passes without the window ever opening.
Open questions: None.

## CAS usage accounting

### artifact-admission-fails-closed-against-on-disk-object-bytes

Type: safety
Reachability: default-production
Status: active
Exercised: yes - The [usage tests][t-usage] cover dedup at exactly the cap,
a refusal that leaves no reservation row and no object, and a refusal that
counts an unrecovered orphan publish; the cap error, invalidated-retained
bytes, reclaim, and the inclusive payload limit keep their earlier tests.
Guarantee: No ingest publishes bytes that would raise the on-disk regular-file
sum under `objects` above `artifact_cap` while every byte under `objects`
changed through the store since the last conclusive reconciliation, and a
refused ingest leaves no reservation row and no published object. Bytes
changed outside the store are drift: the count follows them at the next
conclusive reconciliation, which latches admission closed
([`an_object_grown_outside_the_store_and_purged_latches_at_the_next_pass`][t-usage-grown]).
Check: `always` - For every ingest, [`check_budget`][check-budget] runs under
the exclusive [writer lock][lock-writer] before the reservation row, the
shard creation, and the publish rename ([`:468-479`][ingest-lock]); it reads
the [writer-lock count][usage-count] and refuses with [`Capacity`][cap-error]
carrying `usage` and `cap` when `usage + byte_length > artifact_cap`, adds
zero for a digest already present ([`object_is_present`][present]), and
counts invalidated-but-retained objects because the count follows the
filesystem through every [publication][usage-publish] and
[unlink][usage-unlink], not `evidence_meta`. A count the reconciliation walk
contradicted latches the [fail-closed state][latch], and
[`ingest_artifact_inner`][ingest] refuses with `IngestionFailClosed` before
it stages anything. `always` because the cap is a hard promise with no
admission on the failure arm.
Fault/timing angle: The temp file is written and synced under `tmp`
([`:443-462`][ingest-temp]) before the lock and the check, so `tmp` bytes are
never counted and a refused ingest still cost one full write. Every count
update runs inside the writer lock that publishes or unlinks, so the count
cannot lag a publish. Bytes changed outside the store are invisible to the
count until a [reconciliation walk][usage-reconcile] at open, restore
recovery, or maintenance compares them and latches. A walk that fails
settles nothing, so it leaves a held count and admission as they were; an
admission that holds no count walks under the writer lock and refuses with
`IngestionFailClosed` when that walk fails.
Required faults and enabling state: A store at `cap - 1` receiving a two-byte
payload; the same digest re-ingested at the cap; an invalidated reference
whose bytes remain; a crash between publish and reference commit followed by
a second ingest before recovery.
Confidence: high - [Evidence](evidence/artifact-admission-fails-closed-against-on-disk-object-bytes.md).
[`ingest_artifact_inner`][ingest], the lock order, the count read in
`check_budget`, and the [4 GiB default][cap-default] are source-verified.
Existing check: [CAS checks](existing-checks.md#cas-usage-accounting) cover
the cap error, retained bytes, reclaim, the inclusive limit, the daemon
route at the cap, and the usage tests; all unaudited.
Impact: A count that lags admits bytes over the cap, or a refusal leaves a
reservation behind.
Open questions:

- The daemon maps `Capacity` to [`StoreBusy`][busy], a retryable class, while
  the production paths that lower usage are failed-ingest cleanup, startup
  recovery, and the GC pass of the daemon's [memory-reviewer
  sweep][daemon-maintenance] through [`run_staging_maintenance`][maintenance]
  ([`delete_artifact`][delete] has no daemon caller), and GC frees only
  invalidated bytes past their grace. Is "busy" the intended classification
  of a cap that only such a reclaim, a restart, or an operator relieves?
  (needs human input)

### reported-artifact-usage-equals-on-disk-object-bytes-after-recovery

Type: safety
Reachability: default-production
Status: active
Exercised: yes - The [usage tests][t-usage] compare the reported usage with
an independent `st_size` walk after publish, dedup, cleanup, startup
recovery, reclaim, purge, a failed unlink, and its retry, inject drift
both ways, land an ingest and a purge between a reconciliation walk and its
comparison, and fail a reconciliation walk and an open census; the
fault-injection oracle still asserts the equality after every fault point
and after a second recovery.
Guarantee: Reported artifact usage never drifts from the bytes actually on
disk once recovery has run, whatever crash window preceded it.
Check: `always` - At every quiescent point (after `KernelStore::open`
completes [`recover_interrupted_work`][recover], and after each ingest,
cleanup, GC pass, or purge returns with the writer lock released), the usage
the store reports through [`artifact_budget_facts`][facts] and the usage
`check_budget` admits against are the same [count][usage-count], and it
equals an independent sum of `st_size` over regular files under `objects`
and its subdirectories, provided every byte under `objects` changed through
the store since the last conclusive reconciliation. A byte changed outside
the store is drift: an unlink then subtracts the size on disk rather than
the size counted
([`an_object_grown_outside_the_store_and_purged_latches_at_the_next_pass`][t-usage-grown]),
and the equality resumes at the next conclusive reconciliation, which
latches. The count lives in process memory under the writer
lock: the kernel store has no spare mutable column and a new table or column
is a format break, so the durable counter the specification named is
replaced by a count the [open walk][open-seed] seeds before startup
recovery. [`reconcile_artifact_usage`][usage-reconcile] re-walks the tree at
the end of a [recovery][recover] that seeded no count or changed the count
the census seeded, and of every [maintenance pass][maintenance], without
holding the writer lock across the walk, then takes the writer lock and
compares only when no publication or unlink recorded a [tree
change][usage-tree-change] since the walk began; with a count held, a walk
that disagrees latches the [fail-closed state][latch], so drift is detected
at the next conclusive reconciliation and the admission after it is
refused. `always`
because the [usage tests][t-usage] and the [fault-injection
oracle][t-oracle] assert exactly this equality.
Fault/timing angle: Every path that changes on-disk object bytes is a
filesystem operation beside, not inside, a SQLite transaction: publish by
rename after the [reservation row][ingest-reservation] commits and before the
reference commits ([`:523-573`][ingest-publish],
[`:632-647`][ingest-commit]); unlink inside a fenced write in
[`cleanup_failed_reference`][cleanup], [`reclaim_candidate`][reclaim-cand]
(through [`unlink_artifact`][unlink-artifact]), and
[`complete_pending_purge_locked`][purge-unlink], each through
[`unlink_counted_object`][usage-unlink]; a dedup hit or a failed publish only
[releases the row][release-res]. The count follows the filesystem, not the
transactions: a publication adds its bytes when the rename succeeds, and an
unlink subtracts the `st_size` it read before removing the file once the
durable unlink succeeds. A crash after the rename and before the reference
commit leaves bytes the next open's seed walk counts and a `Live`
reservation that [`prepare_startup_cas_recovery`][startup] promotes and
[`run_artifact_recovery`][recovery] unlinks against that count; a crash after
an unlink and before its commit leaves a row without bytes that recovery
retires ([`:109-136`][startup-unreachable]). A failed unlink leaves the count
unknown, so the next reader walks; a removal larger than the count leaves it
unknown and latches. A reconciliation that finds drift latches and replaces
the count with the walk, so admission stays refused while the sampler reports
the bytes on disk; only a new store admits again. In production the
reconciliation runs at open, at restore, and after the GC pass of every
[memory-reviewer sweep][daemon-maintenance], which repeats every 30 s when
idle and every 5 s after a pass that advanced, with up to four maintenance
calls a slice ([`SAMPLE_INTERVAL`][sample-interval]); the daemon has no purge
caller. A clean open walks once: the
[census][usage-census] starts on a thread of its own once the layout and any
interrupted restore are settled ([`:393`][open-census]), runs beside the
database open, and [seeds the count][usage-seed] before startup recovery;
until `open` returns, the opening thread is the store's only user, so that
walk counts the tree the writer lock would have seen. Open walks again after
recovery when the census failed or recovery changed the count. Every
uncancellable walk
divides the shard directories among up to [64 threads][walk-workers]
([`regular_file_bytes_concurrently`][walk-concurrent]); the count it settles
is the same sum, and a failure other than exhaustion outranks an exhaustion
from another worker, so an admission walk that would have latched still
latches. A census or reconciliation walk that fails, for any reason, settles
nothing: a held count stays, and an admission that finds none walks again
under the writer lock. The reconciliation walk runs without the writer lock.
Each publication and unlink holds the writer lock from its filesystem change
through its [tree-change record][usage-tree-change], so once the
reconciliation holds the writer lock no change is half-applied: an unchanged
tree-change number proves its walk saw the tree the count describes, and a
changed one leaves the comparison to the next pass. A maintenance pass holds
the writer lock only for that comparison, except after three deferred
comparisons in a row, when the next pass takes the writer lock before its
snapshot and holds it across the walk, so a writer that overlaps every pass
delays drift detection by at most three passes
([`drift_latches_once_raced_reconciliations_reach_their_bound`][t-usage-raced-bound]).
A census walk whose workers run the descriptor table out (`EMFILE` or
`ENFILE`) repeats on the calling thread with one shard descriptor, and the
workers number at most one per sixteen descriptors of the soft limit
([`regular_file_bytes_concurrently`][walk-concurrent]). A walk that settles
advances a settlement number, and a reconciliation whose snapshot predates
it leaves the newer census in place
([`a_census_settled_during_an_older_walk_is_kept`][t-usage-settled-order]).
The [restore path][restore] runs recovery and its reconciliation against the
count it held; tests writing [directly to disk][t-orphan] do so before the
store opens. The health sampler reads the count without the writer lock
([`reported_artifact_usage`][usage-reported]) and walks lock-free only while
no count is held, so equality with the walk is claimed only at quiescence.
Required faults and enabling state: The six ingest fault points and three GC
fault points in [`cas_fault_injection.rs`][t-faults]; SIGKILL at the
[post-reservation and post-publish crash barriers][t-crash]; an object added
or removed under `objects` by something other than the store; a publication
or unlink between a reconciliation walk and its comparison; a directory
below `objects` that a reconciliation walk or the open census cannot read.
Confidence: high - [Evidence](evidence/reported-artifact-usage-equals-on-disk-object-bytes-after-recovery.md).
Every byte-changing path, both recovery branches, and every count update are
source-verified; GC reclamation runs in the daemon's memory-reviewer sweep,
and purge is reached only by tests and benches.
Existing check: [CAS checks](existing-checks.md#cas-usage-accounting) include
the usage tests, the semantic oracle, `recover_twice`, the orphan
reconciliation, the fallback walk's cancellation, and the retired live
reservation; all unaudited.
Impact: The count silently diverges from the disk and either refuses valid
ingests or admits over the cap.
Open questions: None.

### artifact-byte-decrement-paths-are-exercised

Type: reachability
Reachability: default-production
Status: active
Exercised: yes - [`kernel_artifact_usage.rs`][t-usage] reaches all five
markers with a non-zero independent byte delta.
Guarantee: Every decrement path the count must observe is reached with bytes
at stake.
Check: `sometimes` - A campaign records the independent `st_size` sum over
`objects` before and after each path that removes object bytes, with the
writer lock released at both readings, except that the cleanup reading
before is taken at the `AfterPublish` hook, under one constant marker per
path (`artifact-byte-decrement-paths-are-exercised-cleanup`, `-recovery`,
`-reclaim`, `-purge`, `-retry`), and each marker fires at least once with a
non-zero byte delta: [`cleanup_failed_reference`][cleanup] after a
[`PublishOutcome::Published`][ingest-publish] followed by a reference-commit
failure; [`run_artifact_recovery`][recovery] unlinking an orphan publish
after a crash; [`reclaim_candidate`][reclaim-cand] reclaiming an invalidated
object past its grace; [`complete_pending_purge_locked`][purge-unlink]
unlinking a purged digest; and a GC unlink that fails and is retried.
`sometimes` because these are operational states, and executing the unlink
lines with a zero-byte candidate would not exercise the accounting.
Fault/timing angle: At HEAD cleanup, startup recovery, and the GC reclaim
and retry run in production, GC through the daemon's [memory-reviewer
sweep][daemon-maintenance]; the purge decrement is reached only when a
caller is added, so the production reconciliation never sees it.
Required faults and enabling state: `ArtifactIngestFault::AfterEvents` after a
new publish; a writer that stops after `AfterPublish` (the usage test panics
in the hook; the SIGKILL child at `INGEST_CRASH_POINT` constructs the same
state); an invalidated reference aged past its grace; a purge request;
`ArtifactGcFault::Unlink`.
Confidence: high - [Evidence](evidence/artifact-byte-decrement-paths-are-exercised.md).
The five unlink sites, the daemon's GC caller, and the absence of a daemon
purge caller are source-verified.
Existing check: [Usage tests][t-usage] fire each marker; the
[CAS fault tables](existing-checks.md#cas-usage-accounting) exercise the
fault points and crash windows; all unaudited.
Impact: The count ships validated against paths that never decremented it.
Open questions: None.

## Wildcard and cross-cutting

### optimized-stage-is-measured-at-production-shape

Type: reachability
Reachability: test-only
Status: invalidated - no catalog record owns a before-and-after measurement
artifact; the record is kept as authored for traceability.
Exercised: not yet - No daemon measurement records build, host, and workload
identity, and no bench reaches `Handler::handle` or a production-sized steady
session.
Guarantee: "The optimization is faster" is a claim with an artifact behind it
rather than an assertion.
Check: `sometimes` - Under one constant marker per stage the specification
authorizes to change (the marker list is fixed when the specification
enumerates the stages; no name is built at run time), a recorded measurement
run reaches that stage with an input in the
production size class, before and after the change, under one build, host,
and workload identity, and the record names the stage and the input. This is
situation coverage: a stage's lines execute under a 69-byte body or a
100-message request without the production state ever occurring, so
`reachable` is the wrong semantics.
Fault/timing angle: None; a coverage record.
Required faults and enabling state: A session at the production size class
(the bench header's 1_400-message 2 KiB mixed point or the fixture's 2_500),
reached by incremental growth or by history segments covering the older
messages, because an uncovered first pass cannot commit it (the store's
512 KiB durable-text bound rejects an uncovered first HARD pass near 1_600
2 KiB messages; [`transform_meta_bound.rs`][meta-bound] commits 1_400 and
10_000 covered messages); an ingress body through
`Handler::handle`, not a typed request; a warm store for steady passes and a
cold store for the first pass; a 64 MiB direction arena for the ring probes.
Confidence: high - [Evidence](evidence/optimized-stage-is-measured-at-production-shape.md).
No CI performance gate exists: [`ci.yml`][ci-bench] runs every bench once in
test mode and compares nothing; [`.config/nextest.toml`][nextest] excludes
bench targets. The daemon bench's [header][hp-header] disclaims its own
numbers as a baseline; its end-to-end arms call [`transform_cached`][hp-e2e]
on an already-typed request against a fresh store, skipping the handler work
at [`:8167-8184`][h-pre] and the response encoding in
[`respond_transform`][respond]. The two production-sized fixtures
([1_12436-12441][fx-1400], [2_28085-28090][fx-2500]) are `#[ignore]` and print to stderr. The
transport bench measures a fixed [256- or 4096-byte payload][he-payload],
[rejects `--designated-host`][he-designated], and labels its own record
[`BLOCKED`][he-blocked] while its [manifest][he-manifest] declares 24 probes.
The host-runtime [`evidence.rs`][evidence] already implements the manifest
discipline a daemon record needs.
Existing check: [Wildcard checks](existing-checks.md#wildcard-and-cross-cutting)
list the bench smoke, the evidence manifests, and the timing-line tests; none
records a daemon measurement or compares two builds; all unaudited.
Impact: A latency change ships with no comparable artifact, so a regression
and an improvement are indistinguishable.
Open questions:

- Which size class is "production-shaped": the bench header's 1_400 or the
  fixture's 2_500 messages? (needs human input)
- Does the specification adopt an `evidence.rs`-style manifest for the daemon,
  or accept the stderr timing line as the record? (needs human input)
- The bench comment attributes the 512 KiB cliff to `meta` growing about 460
  bytes per message; the cliff is pinned at 1_000 ok and 1_400 refused, the
  per-message figure is not verified here.

### stage-timing-fields-keep-their-boundaries

Type: safety
Reachability: default-production
Status: invalidated
Exercised: partial - The line's key set and the default deserialization are
pinned; nothing ties the TypeScript key list to the Rust struct or asserts
what a field brackets. The [2026-09-13 implementation note](evidence/stage-timing-fields-keep-their-boundaries.md#implementation-evidence-2026-09-13)
records unchanged field meanings and same-thread transform counter sampling.
`handler_total` includes admission queueing and worker hops before settlement,
not the final return hop or wire publication. No stage delta reactivates W2.
Guarantee: A stage that reports a smaller number after the change got faster
rather than moving out from under its timer.
Check: `always` - Every key printed by `format_pass_timing_line` and every key
the plugin's `rust module stages:` line reads resolves to a `TransformTimings`
field under the [historical key-to-field map](evidence/stage-timing-fields-keep-their-boundaries.md#evidence-trail).
Upstream adds `pass_state_load` as its own field and key for the single-load
stage rather than hiding that read's cost in smaller `delta_expand` and
`projection_cache_lookup` values. The identity map still has the `post_attach_ms`
exception. Each field's start and stop
instants are stated in a per-field table beside the struct and a relocation
changes the table in the same change (a review gate, not a runtime
assertion); a field for a removed or merged stage
is removed from the struct and both consumers rather than left to report
`0.0` through `#[serde(default)]`; and the two `local_stats` reads that form
the token-cache delta (`record_token_cache_delta`) run on one thread.
`always` because the handler populates `timings` on every ordinary pass and
`respond_transform` emits the line for every response.
Fault/timing angle: The historical risk is a relocation that separates a stage
from its timer or splits a thread-local counter delta across an await. #438
keeps both samples in each synchronous transform attempt. Defaults can still
hide a removed producer field as zero; the implementation note does not prove
the historical per-field review gate.
Required faults and enabling state: A pass that populates `timings`; a code
change that relocates or splits a stage.
Confidence: high - [Evidence](evidence/stage-timing-fields-keep-their-boundaries.md).
The evidence separates pinned discovery claims from current timing brackets.
No field-schema change or full per-field timing test is claimed.
Existing check: [Wildcard checks](existing-checks.md#wildcard-and-cross-cutting)
include the line test, the default test, and the plugin's stage-log test; all
unaudited.
Impact: A relocated stage reports zero or a fragment and reads as an
improvement.
Open questions:

- Are the stage fields a contract with the plugin, or free to change with the
  plugin's log line? (needs human input)
- Does a recorded delta that adds its own bucket reactivate this record, or
  does it stay invalidated until a delta moves work under an existing timer?
  (needs human input)

### token-cache-is-a-pure-declared-memo-behind-one-estimator-interface

Type: safety
Reachability: default-production
Status: active
Exercised: partial - Memo parity, hit accounting, rotation, stats partition,
and key-domain non-aliasing have tests. The [whole-module scan][t-bypass]
covers SOFT, serialization, tag minting, and nudge derivation. The
[SOFT spy][soft-threshold-check], [estimator gates][soft-gates-check],
[tag/nudge accounting][tag-accounting-check], and
[serialization gate][serialization-gate-check] pass. Cache sizing and
contention are unchanged and receive no new measurement.
Guarantee: Sharding or resizing the token cache changes latency only, and an
optimization cannot make a decision-bearing token count invisible to the
pass's own accounting.
Check: `always` - For every input the cache returns
`tokenizer::estimate_tokens(input)`; the tail-hygiene key domain
`kind ‖ NUL ‖ content` (B4) and the raw `NUL ‖ content` domain never alias;
`calls == hits + misses + bypassed` on every thread; a count above
`u32::MAX` is returned uncached ([`:135-137`][tc-u32]); the constant summed
into [`DECLARED_RETAINED_RESIDENT_BYTES`][declared] is recomputed from the
new shard count, generation count, and cap; and inside a pass every token
estimate that feeds a budget, a threshold, or a persisted `token_count` is
obtained through the injected `estimate_tokens` parameter of
[`apply_once`][ao-sig] or through [`cached_estimate_tokens`][tc-cet], so it
is counted in `tokenize_calls`. The SOFT predicate uses the injected function;
tag minting and nudge derivation call the existing cached estimator directly.
Serialization performs no token estimate. `always` because
[`transform_with_projection_cached`][tc-inject] passes
`cached_estimate_tokens` on every pass and the declaration's [doc][declared-doc]
says the runtime bound holds only when the declaration is truthful.
Fault/timing angle: Two sessions miss on the same digest at once
([concurrent misses may tokenize twice][tc-concurrent]); a generation
rotation at [`GENERATION_CAP = 65_536`][tc-cap] while a promote-on-hit insert
runs; a sharded replacement that omits its term from the declaration.
The source scan rejects direct tokenizer paths in production `transform.rs`;
it is not a whole-call-graph proof. Runtime spies cover the SOFT measurement
inputs and cache counters cover tag/nudge paths.
Required faults and enabling state: Two concurrent transform passes; 65_536
distinct digests; a pass minting new tags on the tail; a pass whose SOFT
predicate crosses a threshold.
Confidence: high - [Evidence](evidence/token-cache-is-a-pure-declared-memo-behind-one-estimator-interface.md).
The [module doc][tc-doc], the global [`Mutex`][tc-static] over two
generations, [`RETAINED_BYTES_BOUND`][tc-bound], [`count_with_digest`][tc-cwd],
and estimator routing are source-verified. The sharding note at
[`:112-113`][tc-shard] is conditional and cites no measurement.
Existing check: [Wildcard checks](existing-checks.md#wildcard-and-cross-cutting)
list the token-cache tests and
[`production_transform_module_has_no_global_estimator_bypass`][t-bypass], plus runtime checks
for SOFT, tag/nudge accounting, and serialization; all unaudited.
Impact: A rendered byte or budget decision changes, or the resident-memory
declaration undercounts a cache.
Open questions:

- Is there any measured lock contention at HEAD? The comment is conditional;
  the audit should measure before sharding.
- Accounting scope is resolved: tag and nudge counts use the existing cache;
  no forwarding parameters or additional retained memo are introduced.

### bounded-secret-scan-finds-every-whole-input-finding

Type: safety
Reachability: default-production
Status: active
Exercised: partial - Preselection soundness on sixteen inputs, provider
canaries, pinned evaluator constants, and redaction window tests exist; none
compares a bounded scan to the whole-input scan.
Guarantee: A bounded scan never drops a detection the current scan reports,
and the audit trail identifies which evaluator produced each row.
Check: `always` - For every rule set, profile, limits, and input, a scan that
restricts regex evaluation to regions around anchor hits returns the same
`findings` (same spans, same order), the same `limits_hit`, and the same
`semantic_digest` as the whole-input scan, retained as a reference
evaluation mode or as a frozen copy of [`evaluate`][eval] at HEAD so the
comparison survives the change; if any input can differ,
[`REVISION.semantic_digest_version`][revision] is bumped. `always` because
every committing pass prepares `meta` and `core_state` through the durable
redaction path ([`content`][ms-content], C4).
Fault/timing angle: None; a data-shape difference. [`evaluate`][eval] runs
[`preselect`][preselect] over the whole input with an
[ASCII-case-insensitive Aho-Corasick][anchor-ci] automaton, then for each
selected rule runs [`captures_iter(bytes)` over the whole input][captures];
`radius` bounds only the context window around the full match at
[`:266-297`][radius-window]. Rule validation checks radius bounds only
([`:598-602`][radius-valid]); nothing requires an anchor to occur in every
match, and for rules whose anchor is not a substring of the regex (such as
[`airtable-personnal-access-token`][airtable]) the binding comes from
`keywords_any` or `must_contain`. Artificial slice edges change `\b`, `^`,
and `$`, which [`redaction.rs`][edge-margin] defers with an edge margin;
candidate counting order decides which findings a `Candidates` or `Work`
limit drops ([`ScanLimits::DEFAULT`][limits]).
Required faults and enabling state: An input where a rule's match and its
nearest anchor hit are separated by more than the region bound; a match
ending within `EDGE_MARGIN_BYTES` of a region edge; an input reaching
`max_candidates` so evaluation order matters; an input over
`MAX_REDACTABLE_BYTES` so redaction windows and region bounds compose.
Confidence: high - [Evidence](evidence/bounded-secret-scan-finds-every-whole-input-finding.md).
The evaluator, [`MAX_MATCH_BYTES`][max-match], [`MAX_RULE_RADIUS`][max-radius],
the digest binding ([rules.rs:382][digest-doc]), and the memory store's
[per-batch digest persistence][ms-digest] are source-verified. The rule-set
[`radius` description][rules-radius-doc] describes a design the code does not
implement; a bounded scan is judged against this record, not against that
doc.
Existing check: [Wildcard checks](existing-checks.md#wildcard-and-cross-cutting)
list preselection soundness, canaries, the one-case qualification fixture,
pinned constants, window placement, and the single-path test; all unaudited.
Impact: A secret the current scan redacts persists, and old and new audit
rows become indistinguishable.
Open questions:

- Is bounding wanted at all, given the redaction windows already cap one scan
  at `MAX_REDACTABLE_BYTES`? (needs human input)
- A per-rule proof that every match contains an anchor or is keyword-bound
  within `radius` does not exist; it would be a new rule-set test, not a
  property of the evaluator.

### history_summarizer-firing-input-is-preserved-by-cheaper-construction

Type: safety
Reachability: default-production
Status: active
Exercised: partial - The frozen construction corpus compares owned boundary
inputs, length-only snapshots, exact transcript and prompt bytes, and refusal
behavior. It also checks a frozen-size lookup hit through a borrowed block ID.
The scripted producer pins captured prompts on two delta lanes.
The fingerprint test, three truncation differentials, golden, and marker
test also pass. Since `bdf564e3a` the fingerprint test pins the SHA-256 hex
digest of the `id:kind:len` join rather than the join itself. No test
crosses a binary upgrade during an in-flight firing.
Guarantee: The history_summarizer receives the same prompt bytes, and the durable
chunk fingerprint still matches across restart.
Check: `always` - [`truncate_history_summarizer_input_if_needed`][trunc] returns bytes
identical to the frozen reference in
[`history_summarizer_truncate_differential.rs`][diff-ref] (same cut point, same
marker), and a snapshot item carrying only the UTF-8 byte length yields the same
[`compute_chunk_fingerprint`][fp] string as one carrying the bytes. `always`
because the fingerprint is computed on every firing and its string is durable
state.
Fault/timing angle: A fingerprint format change lands while a firing is in
flight across a restart, so the stored string no longer equals the recomputed
one and publication fails with `FingerprintMismatch`. The [snapshot][snap-build]
stores `byte_len: block.bytes.len()` without retaining content. Its
[`as_item`][as-item] view feeds the fingerprint, which writes the same UTF-8
length into the `id:kind:len|...` join, stored in
[`HistorySummarizerDurableState.chunk_fingerprint`][fp-field] as its
SHA-256 hex digest since `bdf564e3a`, and compared by
[`verify_chunk_fingerprint`][fp-verify] and the [publish predicate][fp-predicate].
Truncation binary-searches UTF-16 unit positions with an uncached
`estimate_tokens` per probe; the differential's [header][diff-header] says the
probe sequence must be preserved because token counts are not monotonic in
prefix length.
Required faults and enabling state: A restart with an in-flight history_summarizer
firing; a chunk whose text exceeds `token_budget`, which needs a large
session.
Confidence: high - [Evidence](evidence/history_summarizer-firing-input-is-preserved-by-cheaper-construction.md).
The snapshot, the fingerprint, its two comparisons, and the [truncation
call][trunc-call] are source-verified. [Boundary construction][boundary-view]
borrows block IDs and shares the projection's original `Arc<str>` allocation.
The snapshot owns IDs and kinds because assembled firings outlive the
projection; rendering reads borrowed flat blocks, not snapshot content.
Existing check: [Wildcard checks](existing-checks.md#wildcard-and-cross-cutting)
list the fingerprint test, the production-window, exact-budget, and
small-window differentials, the golden, the marker test, the [construction
corpus][construction-corpus], and the [producer capture][firing-capture]; all
unaudited.
Impact: HistorySummarizer prompt bytes change, or an in-flight firing fails
publication after a restart.
Open questions:

- Exact bytes, including the truncation probe sequence, remain required;
  this construction change does not relax that contract. Resolved.
- `bdf564e3a` (#859 PR C) is itself the fingerprint format change this
  record's Fault/timing angle names. A firing recorded by an earlier binary
  stores the joined form, and its effect on the upgraded binary has
  three cases, read in `crates/daemon/src/history_summarizer.rs` at
  `0ff62b29a`. An `AwaitingProducer` firing with a live producer run reattaches
  (`handle_restart_load`, `:903-954`, arm `:912-939`): the daemon recomputes the
  fingerprint from the current snapshot as a digest
  (`crates/daemon/src/lib.rs#maybe_spawn_reattach`), and `publish_validated_chunk`
  compares it with the stored joined form, rejects it as
  `FingerprintMismatch`, and abandons the run with the failure backoff
  (`history_summarizer.rs:637-652`). A reserved `Publishing` firing takes
  `RepublishReserved` (`:940-944`): `republish_reserved` reuses the stored
  fingerprint as the observed one (`:1144`), so the format change does not
  reject it, and it remains subject to the current publication fences. A
  `Firing` or `Validating` firing, an unreserved `Publishing` firing, and a
  placeholder run abandon through `AbandonClass::Restarted` (`:925-930`,
  `:945-952`).
  Is the one-time abandon of reattached firings across that upgrade
  accepted? (needs human input)

### cron-next-occurrence-matches-the-minute-stepper

Type: safety
Reachability: explicit-config-only
Status: active
Exercised: yes - [The differential tests][t-cron-diff] compare the
field-jumping search with a frozen copy of the minute stepper over random
expressions, twelve zones, and random instants from 1800 to 2100 and caps; at
spring-forward and fall-back instants; at the full cap for
calendar-impossible expressions; at a cap one minute short of an occurrence;
from 30 hours before to 2 hours after every offset change of 1900, 1916, 1937,
and 2026 in each zone; at a shift that lands civil time just past a jump's
target; in a zone with a 30-minute daylight window, searched minute by minute
on both sides of 1970; and at the edges of chrono's representable range. A
recording zone shows every offset lookup falls within the cap, including
when the skip runs past it and when a fall-back places the match before a
probe.
[Component tests][t-cron-parts] compare the byte parser with a frozen copy of
the `&str` parser, the month-at-a-time date scan with a day-by-day scan, and
the stack-built jitter seed with the formatted one.
Guarantee: A field-jumping search never fires a schedule at a different
instant, never fires one the stepper would never fire, and never runs past
the cap.
Check: `always` - For every expression [`parse_cron`][parse] accepts, every
`after_ms`, every `max_search_ms`, and every zone, [`next_occurrence`][stepper]
returns the same `Option<i64>` as the test-only
[`frozen_minute_stepper`][t-cron-frozen], a verbatim copy of the minute stepper
it replaced, including `None` for unsatisfiable-but-valid expressions within
the cap and `None` at unrepresentable instants;
[`next_cron_occurrence`][occurrence] keeps the `ms != 0` filter, and
`parse_cron` accepts exactly the expressions the `&str` parser accepted, with
the same masks. Every zone lookup of the search falls on an epoch minute
after `after_ms` and at or before the cap; a probe may pass a match that an
offset change places before it, and the bisection returns to that minute.
Without a zone lookup, a [date bound][cron-bound] moves the cursor to the first
epoch minute that could reach the first listed civil minute still reachable
under any offset chrono represents (just under a day either way); it returns
`None` when no listed date falls before the cap, or at once when
[no date can ever match][cron-never], and it is taken again once that civil
minute becomes unreachable. From each minute the search then
[skips][cron-skip] to the next listed minute today, to the first listed time
of a matching date within two days, or to the next civil midnight. How far a
skip may run depends on what the zone's [`CronZone`][cron-zone] impl claims:
`Never` (UTC and fixed offsets) skips straight to the target; `HourApart`
stops the skip at the first minute whose offset differs, found by
[probes][cron-advance] every [`OFFSET_PROBE_MS`][cron-probe] (one hour) and
bisection, and at the bound's horizon and the cap; `Unbounded` visits every
minute. [`Local`][cron-local] claims `HourApart` when `TZ` is unset or names a
zone file and `Unbounded` when `TZ` holds a POSIX rule, which may place offset
changes minutes apart. `always` because the scheduler consumes the value
directly as its due time.
Fault/timing angle: The stepper evaluates local civil fields for each epoch
minute, so a spring-forward gap skips that day and a fall-back overlap
matches the earlier instant first; the jump is exact while the offset holds,
because civil time then moves with epoch time. The `HourApart` claim is a
property of the zone data: `zdump` over the 599 zones of tzdata 2026c, and a
parse of the chrono-tz 0.10.4 tables, put the closest two transitions about
6.9 days apart (America/Cambridge_Bay, 2000). A custom zone file under
`/etc/localtime` with shorter offset runs is outside that evidence.
`parse_cron` accepts day-of-month 1..31 independent of month, so
`0 0 30 2 *` is valid and unsatisfiable within the full
[`MAX_SEARCH_MS`][cap] (4 x 366 days) on the scheduler task
([`next_due`][sched-due]); the search returns `None` for it before any zone
lookup. A satisfiable expression whose next date is far pays hourly probes
only across the window of about a day plus the zone's offset before its
first reachable civil minute, because an offset of almost a day could bring
any earlier minute there. [`matches_day`][vixie] implements Vixie OR
semantics.
Required faults and enabling state: A zone with DST; expressions such as
`30 2 * * *` on spring-forward, `0 0 30 2 *`, `0 0 31 4,6,9,11 *`, and
`0 0 29 2 *`; a zone whose offset changes sit less than an hour apart;
`after_ms` at the `i64` extremes and at chrono's range edges.
Confidence: high - [Evidence](evidence/cron-next-occurrence-matches-the-minute-stepper.md).
The parser, the search, the cap, the conditional-note ceiling
([`:642-671`][note-cap]), and the check of a compiled note's cron
([`is_valid_conditional_note_cron`][valid] at [lib.rs][sched-accept]) are
source-verified.
Existing check: [Wildcard checks](existing-checks.md#wildcard-and-cross-cutting)
list the differential and component tests, the Vixie test, the
extreme-instant test, and the golden; all unaudited.
Impact: A scheduled task fires at the wrong instant or never.
Open questions:

- Should validation reject calendar-impossible dates instead? That is a
  config-acceptance change outside a latency change. (needs human input)
- Should zone files claim offset runs longer than an hour, or POSIX rules be
  classified by the runs they define? Under the current claims the search
  costs about one `Local` lookup per hour of its last day; a six-day probe
  cut New York's weekly search from about 2.4 us to 0.48 us in a local probe,
  but a custom zone file or rule with shorter runs would break the stepper
  equality. (needs human input)

### effective-config-reads-observe-a-tier-change-by-the-next-pass

Type: safety
Reachability: default-production
Status: active
Exercised: yes - [The memo tests][t-memo] edit each tier and rewrite the
guidance override with its mtime restored, each against a populated memo,
alternate a hostile and a quiet project root on one cache, serve a rejected
user tier's admitted fallback from the memo, assert per-key warnings repeat
on a memo hit, and
assert that an unread source, an oversized merge, a deduplicated chain whose
retained capacity exceeds the bound, a model-TTL map whose B-tree nodes
carry it past the bound, a project tier whose entry is a final symlink, a
project tier relinked to a target carrying its cached mtime, and a tier whose
directory is exchanged between its stamp and its read are never memoized,
and that a settled tier with a future mtime and a user file behind a link are;
the mtime test and the three
raise-only tests still pass.
Guarantee: A config edit takes effect within one pass, as today, and a
project tier can never gain privilege through a stale or cross-project cache
entry.
Check: `always` - After the user tier or the project tier changes on disk
with a new mtime, or the configured guidance override file is rewritten on
disk, the next [`effective_config`][eff-cfg] call for that `project_root`
returns the merge of the new contents. The
[merged memo][memo] records a [`SourceIdentity`][identity] for the user tier,
the project tier, whose path names its root, and the override: the path and
the device, inode, length, modification
time, and change time of its entry, or for the user tier of the file that a
final symlink there names. It [serves][memo-serves] a load only when all of them
match a fresh `stat`. A merge is [memoized][memo-store] only when every
source was read, each source's stamp taken before its read equals the stamp
of the file the read opened (the descriptor's `fstat`, or on a
[`read_tier_cached`][tier-cached] hit the held stamp, which a fresh look at
the path matched), and every source's change time is more than
[`RECENT_CHANGE_MARGIN`][memo-margin] (1 s) before the load began, so a
rewrite inside one coarse timestamp tick after the memoized read cannot keep
the stamp; the change time alone gates this because every write and
attribute change moves it, while a future modification time set by a tool or
a skewed clock settles with it. A tier rewritten with its mtime restored
misses both the memo and the held tier of
[`read_tier_cached`][tier-cached] on its changed ctime and is read again, as
the [mtime test][t-mtime] asserts.
[`merge_tiers_with_warnings`][merge] including [`ProjectRaiseOnly`][raise-only]
runs on every miss unchanged, a hit returns the stored merge and warnings, and
bind-frozen `SessionBinding.config` stays frozen. `always` because
[`prepare_history_summarizer_fire`][call-fire] calls it on every non-subagent pass
whose state load succeeds, has no `pending_rewrite`, and has no live
history_summarizer completion pending, and [`bind`][call-bind] loads the same
merge through `load_for_open` on
every route bind; the check is on each call, not on each pass.
Fault/timing angle: A tier edit between two passes; two routes on different
project roots alternating, which replaces the one-entry memo and re-reads the
project tier every call because one `ConfigCache` holds one project tier
([`read_tier_cached`][tier-cached]), so the payoff holds for one active root;
the override edited without touching a tier. Every identity is taken before
its read, so a rewrite racing the read leaves an identity the next load does
not match, and a source whose pre-read stamp differs from the file the read
opened is not memoized: a file that appears or disappears between the two, a
directory exchanged under the path between the two (which moves no file's
inode or change time, so swapping it back would otherwise match the stamp
and replay the other file's contents), and, in the place of a project tier
or of the override, a link: a dangling one, and one with a target, which
fails the `NOFOLLOW` read also where that target carries the held mtime.
A tier or override whose read failed is never memoized, so a transient
failure is retried on the next load. The memo is bounded by
[`MERGED_CONFIG_RETAINED_BYTES_BOUND`][memo-bound], declared in the daemon's
retained-resident total; the estimate counts every vector and string at its
capacity and charges each model-TTL map entry its share of a partially
filled B-tree node, and a merge whose estimate exceeds the bound is served
unmemoized.
Required faults and enabling state: A user or project tier rewritten with a
later mtime; `prompt_surface.guidance_override_path` configured and its file
rewritten with its mtime restored; two project roots bound at once.
Confidence: high - [Evidence](evidence/effective-config-reads-observe-a-tier-change-by-the-next-pass.md).
[`effective_for_project`][eff-proj], [`effective_from_sources`][eff-warn],
the memo, the per-pass callers ([`maybe_spawn_reattach`][call-reattach],
[`prepare_history_summarizer_fire`][call-fire-caller],
[`prepare_wrapup_fire`][call-wrapup]), and the bind freeze
([`bind`][call-bind], [binding doc][binding-doc]) are source-verified.
Existing check: [Wildcard checks](existing-checks.md#wildcard-and-cross-cutting)
list the memo tests, the mtime test, and the three privilege tests; all
unaudited. Unit tests built with `fixed_config`, which `config_loader` returns
to [`effective_config`][eff-cfg], bypass the cache and cannot exercise this
record.
Impact: An edit is ignored for the life of the daemon, or a project tier
reads another project's cached values.
Open questions: None.

### committed-transform-bookkeeping-is-applied-or-recomputed

Type: safety
Reachability: default-production
Status: active - [#828](#projection-prefix-reuse-retirement-2026-09-26)
deletes the projection cache, so settlement no longer stores a projection and
every pass takes the full projection path. The projection-cache clauses are
marked below and kept for traceability; the lineage, guidance, and
serialized-output clauses stand.
Exercised: partial - [The aborted-waiter test][unit-abort-test] observes a real
commit before lineage insertion, aborts the waiter while the unit remains held,
then checks lineage, guidance-pin removal, reopened core state, and fresh
guidance on the next HARD pass. [The Emergency95 cancellation test][unit-emergency-test]
checks a committed first unit followed by cancellation during the history_summarizer
wait. The full derived-cache recovery matrix is not exercised.
Guarantee: A committed transform's derived in-memory state is applied on the
pass that committed it or provably recomputed on the next pass for that
session.
Check: `always` - After any pass whose `commit_transform` succeeded, at the
next pass's `ProducerContext` construction for the same session:
`transform_session_roots` contains the lineage root, or
`module_knows_transform_session` repopulates it from the durable table;
the projection cache holds the entry settlement would have stored, or the
next pass takes the full projection path (invalidated by #828: every pass
takes the full path);
`guidance_dates` holds no entry for the session, or the next pass's
`ProducerContext.guidance_date` equals a fresh
computation; and the serialized-output cache holds no entry from a pass the
store rejected, which the transform catalog's
[output-cache record][tc-output] already constrains. `always` because the
four updates run on every committing pass whatever the execution topology
(three since #828 removes the projection-cache store).
Fault/timing angle: Waiter cancellation can land while the worker is committed
but held before bookkeeping. [The first unit][unit-first-live] keeps lineage
and guidance removal on the worker; ordinary settlement shares that unit.
Each committing rerun removes its guidance pin. Emergency95 waits split units,
so later cancelled units can skip recomputable settlement. A panic is a
different interruption and is not proof of successful bookkeeping.
Required faults and enabling state: A committing pass with a pinned guidance
date; an abort injected between commit and bookkeeping (W11); a second pass
on the same session that reads `ProducerContext.guidance_date` and the
projection cache (the projection cache read is deleted by #828).
Confidence: high - [Evidence](evidence/committed-transform-bookkeeping-is-applied-or-recomputed.md).
The first unit, reloaded reruns, guidance invalidation, settlement, and owned
environment are source-verified. The first permit precedes snapshot `begin` on
both unit-backed lanes, so aborting a queued waiter cannot invalidate Ready.
Unpaged typed acceptance follows the permit; paged staging accepts before the
Apply arm reaches typed admission and preserves that ordering.
`PassContinuation.env` is last and holds charges behind pending pass/action
values. Snapshot generations can be superseded; projection and native state
can be recomputed. The test proves the specific
lineage/guidance path, not every recovery branch. The executed negative control
that replaced guidance-pin removal with lookup failed at the pin-absence
assertion; the removal was restored before the workspace runs.
Existing check: [Transform-unit checks](existing-checks.md#transform-unit-implementation-evidence-2026-09-13)
cover the abort, Emergency95 cancellation, and real-host cleanup; unaudited.
Impact: The next pass carries a stale guidance line or a stale projection
cache entry after a relocated transform is aborted mid-bookkeeping. Since
#828 no projection cache entry exists to go stale.
Open questions: None for transform ownership or late-cancel policy. The host
joins units. On 2026-09-13 the owner accepts cancellation after durable commit,
skipped later Emergency95 units with recomputed or superseded derived state,
and fatal close when physical work exceeds the budget. Slow-disk and full-cap
paged durations remain unmeasured; reopen does not establish power-loss safety.

### soft-pressure-refold-predicate-preserves-its-classification

Type: safety
Reachability: default-production
Status: active
Exercised: yes - [Forty-eight real SOFT evaluations][soft-threshold-check]
compare classification with a frozen direct-tokenizer reference at the budget
share, m0 floor, and m0 ratio boundaries. An injected spy records the exact
texts and checks cached/direct equality. [Absent m0 and placeholder
checks][soft-gates-check] cover measurement gates at the predicate seam.
Guarantee: The SOFT pass's pressure-refold classification is preserved for
fixed frozen m0, composed m1, and budget on production-reachable inputs.
Check: `always` - For every SOFT pass, `pressure_refold` equals a frozen copy
of the [frozen predicate][soft-reference], evaluated with the uncached
`tokenizer::estimate_tokens` on the frozen m0 payload and on the composed
`m1.body`: `m1` has content and
`m1_tokens > history_budget_tokens * 0.20` with a positive budget, or `m1`
has content and `m0_tokens >= 500` and `m1_tokens > m0_tokens * 0.15`;
`m1_tokens` is `0` when `m1.body == M1_PLACEHOLDER`, and `m0_tokens` is `0`
when no frozen unit has key `m0`. A cache-backed count may replace the direct
call only if it equals the direct count for the exact text at each observed
comparison (H1's cache clause). `M1Composition` carries no memory update count;
composition has no writer for one, and the dead update-count disjunct is
removed by the explicit owner decision recorded in the evidence. The frozen
reference retains the original expression and takes that count as a parameter
the callers set to `0`, so its reachable classifications stay fixed.
`always` because the classification selects
between an ordinary SOFT and a rematerialized m0, which H2 states as distinct
boundaries.
Fault/timing angle: A cached or estimated count crosses a threshold the exact
count does not, or the reverse, at a boundary value; a batched estimate
reuses a count for a different m1 body.
Required faults and enabling state: SOFT passes with `m1_tokens` at the 0.20
budget boundary; `m0_tokens` at 499 and 500 with
`m1_tokens` at the 0.15 boundary; an `m1.body` equal to the placeholder; a
store with no `m0` frozen unit.
Confidence: high - [Evidence](evidence/soft-pressure-refold-predicate-preserves-its-classification.md).
The [predicate][soft-predicate], injected measurements, and placeholder guard
are source-verified. The frozen reference and full-pass characterization run
precede production edits.
Existing check: [Threshold comparison][soft-threshold-check]
and [measurement gates][soft-gates-check]; adequacy remains unaudited.
Impact: A pass refolds m0 when the reference would keep it, or keeps it when
the reference would refold, changing prompt content and frozen bytes.
Open questions: None for this preservation change. The owner authorizes only
removal of the dead update-count disjunct. Constants 0.20, 0.15, and 500 and
their strict/non-strict comparisons remain fixed.

### soft-pressure-refold-thresholds-are-each-crossed

Type: reachability
Reachability: default-production
Status: active
Exercised: yes - The [threshold campaign][soft-threshold-check] records all
three remaining witness conditions from independently measured inputs before
comparing the actual classification, then asserts that all were seen. The
update-count marker is retired by
the explicit owner decision in the evidence, not reported as exercised.
Guarantee: A SOFT-preservation campaign crosses each of the two pressure
conditions independently, so W9 cannot pass on passes that never approach a
boundary.
Check: `sometimes` - Under three constant markers, each pressure condition
holds on at least one SOFT evaluation with the other condition false:
`soft-pressure-refold-thresholds-are-each-crossed-budget-share` records
`m1` has content, `history_budget_tokens > 0`, and
`m1_tokens > history_budget_tokens * 0.20`;
`soft-pressure-refold-thresholds-are-each-crossed-m0-ratio` records `m1` has
content, `m0_tokens >= 500`, and `m1_tokens > m0_tokens * 0.15`; and
`soft-pressure-refold-thresholds-are-each-crossed-below` records a SOFT pass
with content where both are false. Each marker asserts the independently
measured inputs, not `pressure_refold` itself.
Fault/timing angle: Small fixtures keep m1 short, so
every SOFT pass takes the ordinary branch.
Required faults and enabling state: An m1 body whose exact token count
exceeds a fifth of a small positive budget; a frozen m0 of at least 500
tokens with an m1 above 15 percent of it; direct token counts recorded before
the candidate runs.
Confidence: high - [Evidence](evidence/soft-pressure-refold-thresholds-are-each-crossed.md).
The two active disjuncts and their inputs are source-verified. The campaign
uses a real store and composed m1, with a constructed frozen m0 payload of
exactly 499 or 500 tokens; it is not production-workload evidence.
Existing check: [Threshold comparison and three witnesses][soft-threshold-check];
adequacy remains unaudited.
Impact: W9 passes without any boundary being approached.
Open questions: None. The update-count arm and its reachability obligation
are retired. The evidence retains the discovery snapshot and decision
provenance.

### abort-lands-between-transform-commit-and-bookkeeping

Type: reachability
Reachability: test-only
Status: active
Exercised: yes - [The aborted-waiter test][unit-abort-test] observes committed
store state and absent lineage while a gate holds the unit, awaits the aborted
waiter's cancelled result, and only then releases physical work. Real-host
cancel and route-close tests also reach the held post-commit window.
Guarantee: A relocation campaign reaches the window in which a transform is
committed and its in-memory bookkeeping has not run.
Check: `sometimes` - For some pass, `commit_transform` has returned success
and the handler's abort (cancellation, route close, or generation
retirement) is observed before lineage insertion executes. The marker
asserts the commit and the abort ordering, not the next pass's state.
Fault/timing angle: The waiter can abort at the unit await while the physical
thread remains held after commit and before bookkeeping. The thread completes
its unit after release rather than treating waiter abort as physical completion.
Required faults and enabling state: The [`after_transform_commit`][unit-after-hook]
hook triggering an abort; independent
observation of the commit through the store's `row_version`.
Confidence: medium - [Evidence](evidence/abort-lands-between-transform-commit-and-bookkeeping.md).
The dedicated hook runs after `run_transform` and before lineage insertion,
guidance removal, and the first floor read. It remains
test-only, so deterministic construction retains that reachability class even
when the surrounding host and handler are production code.
Existing check: [Transform-unit checks](existing-checks.md#transform-unit-implementation-evidence-2026-09-13)
include the explicit waiter abort and host cancel/close cases; unaudited.
Impact: W8 passes without the window ever opening.
Open questions: None for the constructed witness. Gate entry, store state,
waiter join, host cancellation, and independent physical joins provide separate
observations. Generation-retirement coverage is not claimed.

### worker-thread-panics-stay-inside-the-redaction-boundary

Type: safety
Reachability: default-production
Status: active
Exercised: partial - [The transform panic parent and child][unit-panic-test]
run a real daemon transform through the host, panic after its commit, decode
terminal `host.internal_error`, and check fixed stderr output without the
canary on stdout or stderr. The test verifies exact ingress baseline return,
scratch reacquisition, and the permit counts reported by publication and
route-gone callbacks. [Synthetic delivery cases][unit-failure-test] also cover
all three BlockingWorkFailed variants at submissions one and two, with a real
Emergency95 inline publication before the second-submission failure. They test
prepared error mapping and resource release, not actual runtime or route-loss
faults. No kernel-route worker-panic check is supplied.
Guarantee: Moving handler work to a worker thread never moves a panic out of
the redacting hook and never changes the terminal the request settles with.
Check: `always` - For every panic raised on a worker thread that carries
request-derived bytes (a `spawn_blocking` closure entered from a handler,
including a relocated transform), the hook that runs on the panicking thread
is the redacting hook: stderr receives exactly
[`REDACTED_DIAGNOSTIC`][pb-redacted] and no byte of the panic payload, the
panic message, or a backtrace; and the request settles with the same terminal
code as an in-handler panic on the runtime worker, `internal_error`.
The transform's error message is not required to equal the host callback's
message. `always` because the hook decides
per panic from the panicking thread's [`CALLBACK_POLL_DEPTH`][pb-tls]
([`callback_is_polling`][pb-polling], the branch at [`:36-50`][pb-hook]), so
every worker-thread panic is either redacted or forwarded; the check is on
the thread the panic runs on, not on a defect.
Fault/timing angle: The hook reads thread-local guard depth on the panicking
thread before a JoinError mapping can handle the panic. Transform units enter
`redact_sync` inside [RequestCtx::run_blocking][unit-host-live], including guarded
result delivery or discard. A bare `spawn_blocking`, such as the kernel helper,
does not inherit the async handler's guard. Catching its JoinError cannot undo
an earlier unredacted print.
Required faults and enabling state: A panic injected inside the relocated
work (a `kernel_routes::blocking` closure or the relocated
transform) whose payload carries a unique long sentinel that appears nowhere
else in the process; the process's stderr captured from a child process, on
the pattern of
[`handler_panic_payload_is_redacted_from_process_stderr`][t-panic-stderr];
the terminal frame the request settles with, recorded beside it; a second
injection on the runtime worker for the same route as the control.
Confidence: high - [Evidence](evidence/worker-thread-panics-stay-inside-the-redaction-boundary.md).
The thread-local, guard placement, and transform error mapping were checked
for the pre-rebase evidence. The terminal clause still disagrees with the
kernel helper: `blocking` maps a worker panic to
`KernelOutcome::unavailable(StoreUnavailable)` ([`mod.rs:462`][blocking]),
which the route returns as a `Response` body
`{"kind":"unavailable","reason":"store_unavailable"}` by the documented
intent at [`:460-461`][blocking-doc], not as an `internal_error` terminal;
`open_once` maps it to `KernelError::Fault` after an `eprintln!`
([`mod.rs:358-362`][spawn-kernel-open]); the store opener re-panics
([`lib.rs:4061-4069`][spawn-store-open]). The historical evidence retains the
broader worker-site inventory. Transform redaction does not settle the
kernel-route contract disagreement.
Existing check: [Wildcard checks](existing-checks.md#wildcard-and-cross-cutting)
retain host-runtime redaction coverage. The dated transform-unit inventory
adds the real-handler panic parent and child; all remain unaudited.
Impact: A panic message or payload built from request bytes, or a backtrace
naming them, reaches stderr unredacted; a relocated transform can change its
terminal code if it bypasses the selected host seam.
Open questions:

- The transform choice is resolved: host-owned `run_blocking` enters the guard
  on the worker and maps failure to `internal_error`, without a new process-wide
  rule. Should kernel routes move to that seam, or retain their unjoined,
  unredacted unavailable-response path? (needs human input)

### cron-schedule-is-evaluated-for-a-configured-project

Type: reachability
Reachability: explicit-config-only
Status: active
Exercised: yes - [`a_tick_evaluates_the_configured_cron_schedule_of_a_module_project`][t-sched-marker]
reaches the marker: a `ScriptedHost` project in `MODULE` authority with a
`*/15 * * * *` schedule, ticked on a [`ManualClock`][sched-clock], leaves the
scheduler's `next_due` entry for that project holding the schedule and an
instant other than `i64::MAX`; [`a_task_runs_only_once_its_cron_instant_has_passed`][t-sched-cron]
and its siblings drive the same path to a run.
Guarantee: A schedule-preservation campaign reaches a scheduler tick that
evaluates a configured cron, so W6's differential runs on instants the
scheduler consumes rather than on a scheduler that never sees a schedule.
Check: `sometimes` - Under one constant marker
`cron-schedule-is-evaluated-for-a-configured-project`, for some
[`MemoryClassifierScheduler::tick`][sched-tick], `scheduled_projects()` returns at
least one project with a non-empty `schedule`, and
[`due_projects`][sched-due-projects] calls [`next_due`][sched-due] for it
with a result other than `i64::MAX`. The marker records the project, the
schedule string, `now_ms`, and the computed instant, not whether the slot
then ran or what W6's differential returned. `sometimes` because the tick
lines execute every [`IDLE_POLL`][sched-idle] on a default campaign while the
list is empty, so `reachable` would be trivially satisfied.
Fault/timing angle: The schedule [defaults to `None`][sched-default], and
[`scheduled_projects`][sched-projects] drops any project whose schedule is
`None` (`let schedule = schedule?;` at [`:15119`][sched-filter]) or whose memories
authority is not `MODULE` ([`:15095-15100`][sched-authority]), so a default
campaign hands the scheduler an empty list and `next_due` is never called;
W6's clauses then hold on no instant.
Required faults and enabling state: A user tier with
`memory_classifier_review_user_memories_schedule` set to an expression
[`is_valid_conditional_note_cron`][valid] accepts, a bound route whose project is
in `MODULE` memories authority, and a tick at a `now_ms` for which the
expression has an occurrence within [`MAX_SEARCH_MS`][cap]; or, in a unit
test, a `ScriptedHost` project built by the [`project`][sched-fixture]
helper, which activates `MODULE` authority on a real store, and a
`ManualClock` advanced past the instant.
Confidence: high - [Evidence](evidence/cron-schedule-is-evaluated-for-a-configured-project.md).
The filter, the `next_due` call sites, the default, and the fixtures are
source-verified.
Existing check: [Wildcard checks](existing-checks.md#wildcard-and-cross-cutting)
list the marker test and the scheduler cron test beside the stepper tests;
all unaudited.
Impact: W6 passes on a scheduler that never evaluates a schedule.
Open questions: None.

## Relationships and retained canonical obligations

- A1 owns the magnitude and ordering of the parse charge; the parent's
  [E2][e2] owns its lifetime. A1 does not restate E2's resource ledger. A2
  and A3 retain the host catalog's terminal-frame contract
  ([req-a-an-admitted-routed-request-emits-at-most-one-terminal-frame][hr-terminal]);
  the wire contract leaves routed bodies opaque and states only the
  `invalid_params` cap codes ([§6.3][wire63]).
- B1 through B5 state the equivalences that the transform catalog's
  [synthetic-strip-precedes-every-coverage-read][tc-synthetic] and
  [speculative-tag-numbering-has-two-authorities][tc-tagnum] assume; they add
  the observers outside `apply_once` and the cache-entry immutability, not a
  second statement of those records. B3 assumes the prepared-field bytes that
  land are unchanged, which [R1][r1] owns. B4 and W3 share the hygiene key
  domain; B4 owns the digest input, W3 owns non-aliasing and the memo.
- C1 through C5 sit above the memory-store and shared-primitives catalogs.
  Fencing, `synchronous=FULL`, snapshot isolation, and CAS remain with
  [fenced-write-is-atomic][atomic-old] and
  [durable-identity-decision-is-made-inside-the-write-transaction][identity-old];
  callback batching boundaries remain with [S2][s2]; C4 refines
  [preserved-identity-name-does-not-exempt-its-value][ms-preserved] and
  [refused-durable-write-leaves-no-row-and-no-receipt][ms-refused] for the
  `meta` blob; C2 hands its owner-relationship question to [R3][r3]. C6 is
  the occurrence witness for C3 and asserts only that due rows exist at a
  pass drain; C3 keeps every delivery clause.
- P1 through P5 have no prior catalog; `docs/properties/` has no plugin part
  at this HEAD (the README assigns `cli` and `history_summarizer-ts` to a later wave).
  P3 shares the 512 KiB and 32 MiB constants with A1 and A2.
- T1 refines, and does not replace, the shm-transport catalog's
  [reclamation-excludes-pages-with-live-wrapped-bytes][shm-punch] and
  [trim-removes-only-dead-pages-below-the-write-cursor][shm-trim]; T2 refines
  [no-rust-reference-over-peer-writable-payload][shm-noref]; T3 refines
  [E2][e2] for the direct arm and retains the host catalog's
  [publication-failure record][hr-pubfail].
- G1 through G3 have no CAS accounting predecessor; the fault-injection
  oracle is the existing check, not a record.
- W2 and W8 state relocation hazards beside the parent's [E1][e1] and
  [E3][e3]; W8 answers the parent's queued gap on commit-versus-bookkeeping
  and cites the transform catalog's
  [output-cache-replace-trails-the-accepted-commit][tc-output] for the fourth
  structure. W9 and W10 answer the queued gap on the SOFT predicate and sit
  beside [H1][h1] and [H2][h2] without importing their history-render
  reference. W3 retains
  [tokenizer-encoding-matches-the-independent-oracle][tokenizer-old]. W1
  constrains no code; it names what every other record's "faster" claim
  needs. W13 is the occurrence witness for W6's scheduler consumer and
  asserts only that a configured cron reached `next_due`; W6 keeps the
  differential.
- W12 states the diagnostics-preservation obligation across the worker-thread
  boundary that the parent's [E1][e1] and [E3][e3] treat for charges and
  lifecycle, and that G1 and G2 cross at the ingest finish. It retains the
  host-runtime catalog's
  [every-callback-invocation-is-inside-the-redaction-guard][hr-redact] for
  the host's own call-site inventory and
  [the-panic-hook-cannot-itself-fail][hr-hook] for the hook's failure modes;
  W12 adds the daemon-spawned thread those records do not reach.

These relationships identify shared mechanisms, not proven dominance. No
record here supersedes a parent or sibling record.

## Per-record handoff

Every active record goes to `/testing:test-strategy` for its form and
oracle. The following notes define the evidence to request, not tickets.

| Record | Handoff focus |
| --- | --- |
| [A1][a1] | Drive `Handler::handle` directly with oversize and pool-short bodies; measure retained copies from the typed request. |
| [A2][a2] | Build the discriminator and decode corpus once; run it through both lanes and the probe. |
| [A3][a3] | Construct concurrent parses with a barrier so the shortfall is observable. |
| [B1][b1] | Selection inputs, native prefix chunks, snapshot fallback, sidecar order/pins, and canonical `Served` segment writes are checked. Broader cross-process coverage remains separate. |
| [B2][b2] | Typed-flag reference and delta comparisons run. Extend the finite observer corpus when new replay shapes appear. |
| [B3][b3] | Failed-commit rollback and clean-source equality are exercised. Resolve equality semantics for detected secrets. |
| [B4][b4] | Digest separation and memo correctness checks pass; the controller's local payoff run is pending. |
| [B5][b5] | The constructed delta-turn witness fires. A production plugin body remains unobserved. |
| [C1][c1] | Pair a narrow read with `MemoryStore::load` over malformed and defaulted rows; observe the post-commit `row_version`. |
| [C2][c2] | Inject a `pass_trace` failure beside a commit; count breadcrumbs across reject, stable, and rerun passes. |
| [C3][c3] | Crash between mark and delete; run two drainers on one session; pin order, limit, and backoff. |
| [C4][c4] | Compare clean stored `meta` byte-for-byte; seed duplicate names and `BTreeMap`-key secrets. |
| [C5][c5] | Reuse the interleave hook as the campaign marker. |
| [C6][c6] | Fail the inline delivery for all three kinds, then drive a pass past the backoff and record the due rows before the drain delivers. |
| [P1][p1] | Store a deny, then fail the read; switch agents between passes. |
| [P2][p2] | Frozen-reference differential over fixture and second-session states; native reuse/invalidation checks on both adapters and a transform-hook replacement witness. |
| [P3][p3] | Run a lone-surrogate body through paging and the writer; attempt a boundary body under both measures. |
| [P4][p4] | Place any gate where spies and the sanitizer still see every written line. |
| [P5][p5] | Sequence deny-then-fail through an SDK fake. |
| [T1][t1] | Assert the dead-byte inequality over a long publish and release run; decide the deferred bound first. |
| [T2][t2] | Done: the zero-fill-free `to_vec` and its Miri witnesses landed; a mismatched span is witnessed at `copy_to_uninit`. |
| [T3][t3] | Underfill, overflow, error, and panic are covered in-crate and through a real host; the failure classification and charge class are decided. Add a queued direct frame dropped by generation retirement. |
| [T4][t4] | The marker test observes a serializer that runs after its handler ended. Lengthen the window with held egress when the marker misses it. |
| [G1][g1] | Done: dedup at exactly the cap and a second ingest before orphan recovery are covered by the usage tests. |
| [G2][g2] | Done: the walk is the oracle and the reconciliation; the usage tests compare the count against it at every quiescent point. |
| [G3][g3] | Done: the usage tests record a non-zero byte delta per decrement path. |
| [W1][w1] | Choose the size class and the manifest form; run through `Handler::handle`. |
| [W2][w2] | Tie the TypeScript key list to the Rust struct; assert what each field brackets. |
| [W3][w3] | Whole-module scan and SOFT/tag/nudge accounting checks exist. Recheck the declared-bytes sum if cache sizing changes. |
| [W4][w4] | Differential bounded-versus-whole over rules, limits, and edge-margin inputs. |
| [W5][w5] | Reuse the frozen reference; add a format-change-across-restart case. |
| [W6][w6] | Done: the differential tests compare the field-jumping search with the frozen stepper over DST and unsatisfiable expressions. |
| [W7][w7] | Done: the memo tests edit tiers and the override between loads and alternate two project roots. |
| [W8][w8] | Abort between commit and bookkeeping; read the next pass's derived inputs. |
| [W9][w9] | Frozen direct-estimator reference and threshold comparison exist; preserve them when changing pressure logic. |
| [W10][w10] | Three active witnesses exist; the dead update-count witness is retired with its disjunct. |
| [W11][w11] | Trigger an abort through the interleave hook or its successor. |
| [W12][w12] | Panic with a sentinel inside a `kernel_routes::blocking` closure from a child process; capture stderr and the terminal; repeat on the runtime worker as the control. |
| [W13][w13] | Done: the marker test ticks a scheduled `ScriptedHost` project and reads the computed instant from the scheduler. |

Timing schedules for C3, T3, T4, W8, and W11 may need
`/testing:deterministic-simulation-testing` after seam selection. Existing
test adequacy goes to `/testing:invariant-test-review`; production guards go
to `/low-level-systems:defensive-assertions-and-invariant-guards`. The fresh
evaluation of this area and its disposition are recorded in
`portfolio-evaluation.md` in this directory.

[a1]: #admission-chain-charges-before-decode-and-refuses-effect-free
[a2]: #route-and-typed-decode-are-independent-of-entry-path
[a3]: #scratch-pool-shortfall-reaches-the-parse-reservation
[b1]: #derived-artifacts-are-ownership-independent
[b2]: #synthetic-normalization-is-scoped-to-the-pass
[b3]: #tag-baseline-cache-entry-is-never-mutated-by-a-pass
[b4]: #hygiene-digest-is-kind-prefixed-part-content
[b5]: #replayed-synthetic-pair-arrives-unflagged-on-a-delta-turn
[c1]: #consolidated-cache-state-reads-match-per-consumer-loads
[c2]: #pass-trace-writes-count-every-pass-outside-the-cache-cas
[c3]: #side-channel-drain-delivers-each-row-once-and-keeps-its-schedule
[c4]: #meta-json-preparation-scans-every-persisted-byte
[c5]: #foreign-write-lands-between-pass-loads
[c6]: #side-channel-row-is-due-during-a-drain
[p1]: #cached-todowrite-verdict-never-lifts-a-deny-or-outlives-its-inputs
[p2]: #mid-turn-read-is-invariant-under-query-collapse-and-statement-caching
[p3]: #paged-body-measure-equals-declared-frame-length-and-fits-host-caps
[p4]: #log-lines-keep-sanitizer-and-file-hardening-guarantees
[p5]: #todowrite-deny-then-read-failure-is-exercised
[t1]: #arena-residency-is-bounded-by-admission-and-one-punch-batch
[t2]: #arena-payload-copies-keep-the-address-derived-atomic-shape
[t3]: #direct-frame-publishes-declared-length-or-nothing-and-holds-its-charges
[t4]: #direct-frame-outlives-its-handler-before-publication
[g1]: #artifact-admission-fails-closed-against-on-disk-object-bytes
[g2]: #reported-artifact-usage-equals-on-disk-object-bytes-after-recovery
[g3]: #artifact-byte-decrement-paths-are-exercised
[w1]: #optimized-stage-is-measured-at-production-shape
[w2]: #stage-timing-fields-keep-their-boundaries
[w3]: #token-cache-is-a-pure-declared-memo-behind-one-estimator-interface
[w4]: #bounded-secret-scan-finds-every-whole-input-finding
[w5]: #history_summarizer-firing-input-is-preserved-by-cheaper-construction
[w6]: #cron-next-occurrence-matches-the-minute-stepper
[w7]: #effective-config-reads-observe-a-tier-change-by-the-next-pass
[w8]: #committed-transform-bookkeeping-is-applied-or-recomputed
[w9]: #soft-pressure-refold-predicate-preserves-its-classification
[w10]: #soft-pressure-refold-thresholds-are-each-crossed
[w11]: #abort-lands-between-transform-commit-and-bookkeeping
[w12]: #worker-thread-panics-stay-inside-the-redaction-boundary
[w13]: #cron-schedule-is-evaluated-for-a-configured-project

[e1]: ../catalog.md#route-cleanup-waits-for-request-owned-physical-work
[e2]: ../catalog.md#request-work-accounting-covers-retained-resources
[e3]: ../catalog.md#request-close-overlaps-live-work
[s2]: ../catalog.md#callback-batching-preserves-observation-boundaries
[h1]: ../catalog.md#history-budget-selection-preserves-reference-bytes
[h2]: ../catalog.md#history-budget-boundaries-remain-distinct
[r1]: ../catalog.md#prepared-field-output-and-audit-policy-agree
[r3]: ../catalog.md#redaction-audit-does-not-depend-on-retained-payload
[tc-synthetic]: ../../daemon/transform/catalog.md#synthetic-strip-precedes-every-coverage-read
[tc-tagnum]: ../../daemon/transform/catalog.md#speculative-tag-numbering-has-two-authorities
[tc-output]: ../../daemon/transform/catalog.md#output-cache-replace-trails-the-accepted-commit
[tc-g2]: ../../daemon/transform/portfolio-evaluation.md
[shm-punch]: ../../shm-transport/catalog.md#reclamation-excludes-pages-with-live-wrapped-bytes
[shm-trim]: ../../shm-transport/catalog.md#trim-removes-only-dead-pages-below-the-write-cursor
[shm-noref]: ../../shm-transport/catalog.md#no-rust-reference-over-peer-writable-payload
[hr-terminal]: ../../host-runtime/catalog.md#req-a-an-admitted-routed-request-emits-at-most-one-terminal-frame
[hr-pubfail]: ../../host-runtime/catalog.md#req-a-a-response-publication-failure-never-reaches-the-settling-path
[hr-redact]: ../../host-runtime/catalog.md#every-callback-invocation-is-inside-the-redaction-guard
[hr-hook]: ../../host-runtime/catalog.md#the-panic-hook-cannot-itself-fail
[atomic-old]: ../../shared-primitives/catalog.md#fenced-write-is-atomic
[identity-old]: ../../memory-store/catalog.md#durable-identity-decision-is-made-inside-the-write-transaction
[ms-preserved]: ../../memory-store/catalog.md#preserved-identity-name-does-not-exempt-its-value
[ms-refused]: ../../memory-store/catalog.md#refused-durable-write-leaves-no-row-and-no-receipt
[tokenizer-old]: ../../tokenizer/catalog.md#tokenizer-encoding-matches-the-independent-oracle

[wire63]: ../../../host-wire-protocol.md#L308
[wire751]: ../../../host-wire-protocol.md#L440
[wire77]: ../../../host-wire-protocol.md#L676

[handle]: ../../../../crates/daemon/src/lib.rs#handle
[bytecap]: ../../../../crates/daemon/src/lib.rs#enforce_request_byte_cap_with
[copies]: ../../../../crates/daemon/src/metered_decode.rs#L58
[step]: ../../../../crates/daemon/src/metered_decode.rs#L66
[floor]: ../../../../crates/daemon/src/metered_decode.rs#L417-L478
[toolarge]: ../../../../crates/daemon/src/lib.rs#request_too_large_error
[queuefull]: ../../../../crates/daemon/src/lib.rs#resident_capacity_error
[probe]: ../../../../crates/daemon/src/lib.rs#RequestEntryProbe
[class]: ../../../../crates/daemon/src/lib.rs#is_transform_class
[dispatch]: ../../../../crates/daemon/src/lib.rs#dispatch_value_with_inbound_bytes
[pagefields]: ../../../../crates/daemon/src/lib.rs#has_transform_page_fields
[unrecognized]: ../../../../crates/daemon/src/lib.rs#unrecognized_request_error
[pageconst]: ../../../../crates/daemon/src/lib.rs#TRANSFORM_PAGE_FIELDS
[freeze]: ../../../../crates/daemon/src/lib.rs#freeze_prompt_surface_selection
[routechan]: ../../../../crates/daemon/src/lib.rs#handle_transform_typed
[accept]: ../../../../crates/daemon/src/lib.rs#handle_transform_typed
[ticket]: ../../../../crates/daemon/src/lib.rs#TransformDispatchTicket
[pageapply]: ../../../../crates/daemon/src/lib.rs#handle_transform_page_value
[testentry]: ../../../../crates/daemon/src/lib.rs#dispatch_value_for_test
[wirestruct]: ../../../../crates/daemon/src/transform.rs#L795-L966
[wiremsg]: ../../../../crates/memory-store/src/lib.rs#L142-L159
[wireblock]: ../../../../crates/memory-store/src/lib.rs#L266-L280
[reserve]: ../../../../crates/host-runtime/src/handler.rs#L570
[capacity]: ../../../../crates/host-runtime/src/handler.rs#L577
[outcome]: ../../../../crates/host-runtime/src/handler.rs#L231
[pools]: ../../../../crates/host-runtime/src/runtime.rs#L817-L825
[scratchconst]: ../../../../crates/host-runtime/src/config.rs#L21-L33
[paging]: ../../../../packages/opencode-plugin/src/hooks/context/module-wire.ts#L666-L676
[fixture]: ../../../../crates/daemon/tests/direct_host.rs#L285-L290

[cfg-compaction]: ../../../../crates/daemon/src/config.rs#L313
[expand]: https://github.com/ahrav/eidnara/blob/ea552f4a12/crates/daemon/src/lib.rs#L4491
[store-pc]: https://github.com/ahrav/eidnara/blob/704568ec/crates/daemon/src/lib.rs#L4863
[history_summarizer-fire]: ../../../../crates/daemon/src/lib.rs#prepare_history_summarizer_fire
[assemble]: ../../../../crates/daemon/src/history_summarizer_chunk.rs#L560
[ingress-chunks]: https://github.com/ahrav/eidnara/blob/2979106a/crates/daemon/src/lib.rs#L13860
[gate-native]: https://github.com/ahrav/eidnara/blob/2979106a/crates/daemon/src/lib.rs#L13663-L13668
[native-attach]: https://github.com/ahrav/eidnara/blob/2979106a/crates/daemon/src/lib.rs#L13691
[native-diff]: https://github.com/ahrav/eidnara/blob/2979106a/crates/daemon/src/lib.rs#L13879-L13896
[segments-take]: ../../../../crates/daemon/src/lib.rs#respond_transform
[segments]: ../../../../crates/daemon/src/lib.rs#respond_transform
[cached-boundary]: ../../../../crates/daemon/src/lib.rs#cached_boundary_messages
[sel-kind]: ../../../../crates/daemon/src/lib.rs#sel_kind_for_flat
[token-count]: ../../../../crates/daemon/src/lib.rs#block_entry
[served-reusing]: ../../../../crates/daemon/src/transform.rs#L162
[ser-served]: ../../../../crates/daemon/src/transform.rs#L299-L306
[served-byte-witnesses]: evidence/derived-artifacts-are-ownership-independent.md#canonical-served-bytes-and-fingerprint-identity
[block-identity]: ../../../../crates/daemon/src/wire.rs#L885
[gate-prefix]: https://github.com/ahrav/eidnara/blob/704568ec/crates/daemon/src/transform.rs#L2250
[normalize]: ../../../../crates/daemon/src/transform.rs#L2112
[sel-item]: ../../../../crates/daemon/src/transform.rs#L6351
[tag-entry]: ../../../../crates/daemon/src/transform.rs#L6820-L6845
[load-tags]: ../../../../crates/daemon/src/transform.rs#L6943
[mint-input]: ../../../../crates/daemon/src/transform.rs#L7205-L7210
[append-mint]: ../../../../crates/daemon/src/transform.rs#L7312
[taggable]: ../../../../crates/daemon/src/transform.rs#L7339
[active-match]: ../../../../crates/daemon/src/transform.rs#L7403
[t-collapsed]: ../../../../crates/daemon/src/transform.rs#L27919
[synthetic-reference]: ../../../../crates/daemon/src/transform.rs#L27670
[synthetic-delta-witness]: https://github.com/ahrav/eidnara/blob/ea552f4a12/crates/daemon/src/lib.rs#L27697
[synthetic-delta-parity]: https://github.com/ahrav/eidnara/blob/ea552f4a12/crates/daemon/src/lib.rs#L27945
[synthetic-lineage-rebase]: ../../../../crates/daemon/src/transform.rs#L28937
[tag-baseline]: ../../../../crates/daemon/src/transform.rs#L3031-L3032
[tag-protection]: ../../../../crates/daemon/src/transform.rs#L3681-L3694
[combined-tags]: ../../../../crates/daemon/src/transform.rs#L3415-L3423
[mint-tail]: ../../../../crates/daemon/src/transform.rs#L7938-L7948
[commit-mints]: ../../../../crates/daemon/src/transform.rs#L4946-L4955
[flatproj]: ../../../../crates/daemon/src/wire.rs#L178-L184
[reattach]: https://github.com/ahrav/eidnara/blob/704568ec/crates/daemon/src/wire.rs#L211-L238
[diff-bytes]: ../../../../crates/daemon/src/wire.rs#L189
[flatten]: ../../../../crates/daemon/src/wire.rs#L725-L786
[fp-reuse]: ../../../../crates/daemon/src/wire.rs#L871-L880
[shell-sharing]: https://github.com/ahrav/eidnara/blob/704568ec/crates/daemon/src/wire.rs#L1777
[shell-decode]: ../../../../crates/daemon/src/wire.rs#L1125
[shell-metadata]: https://github.com/ahrav/eidnara/blob/704568ec/crates/daemon/src/wire.rs#L1691
[hyg-output]: ../../../../crates/daemon/src/tail_hygiene.rs#L572
[part-measure]: ../../../../crates/daemon/src/tail_hygiene.rs#L599
[th-cwd]: ../../../../crates/daemon/src/tail_hygiene.rs#L614
[hygiene]: ../../../../crates/daemon/src/tail_hygiene.rs#L818
[hyg-text]: ../../../../crates/daemon/src/tail_hygiene.rs#L890-L899
[hyg-input]: ../../../../crates/daemon/src/tail_hygiene.rs#L900-L903
[count-digest]: ../../../../crates/daemon/src/token_cache.rs#L110
[hyg-bench-input]: ../../../../crates/daemon/benches/hot_path.rs#L83-L97
[hyg-bench-loop]: ../../../../crates/daemon/benches/hot_path.rs#L161-L199
[sidecar-merge]: ../../../../crates/daemon/src/codec/opencode.rs#L288-L310
[remember]: ../../../../crates/daemon/src/codec/sidecar.rs#L68
[todo-prefix]: ../../../../crates/daemon/src/injection.rs#L187-L189
[segment-served]: ../../../../crates/daemon/src/dispatch.rs#L104-L110
[tail-reclaim]: ../../../../crates/daemon/src/healing.rs#L130
[ser-msg]: ../../../../crates/memory-store/src/lib.rs#L161-L177
[meta-doc]: ../../../../crates/memory-store/src/lib.rs#L226-L232
[mint-prepared]: ../../../../crates/memory-store/src/lib.rs#L8926
[tag-content-policy]: ../../../../crates/memory-store/src/lib.rs#L2355-L2384
[load-order]: ../../../../crates/memory-store/src/lib.rs#L10687-L10705
[serde-features]: ../../../../Cargo.toml#L47
[load]: ../../../../crates/memory-store/src/lib.rs#L6689
[full-select]: ../../../../crates/memory-store/src/lib.rs#L4942-L4943
[epoch-read]: https://github.com/ahrav/eidnara/blob/704568ec/crates/daemon/src/lib.rs#L4847
[epoch-read-delta]: https://github.com/ahrav/eidnara/blob/ea552f4a12/crates/daemon/src/lib.rs#L4491
[active]: ../../../../crates/daemon/src/lib.rs#history_summarizer_active
[prepare]: ../../../../crates/daemon/src/lib.rs#prepare_history_summarizer_fire
[no-fire]: ../../../../crates/daemon/src/lib.rs#record_no_fire
[handler]: ../../../../crates/daemon/src/lib.rs#handle_transform_typed
[received-call]: ../../../../crates/daemon/src/lib.rs#write_now
[rejected-call]: ../../../../crates/daemon/src/lib.rs#reject_transform
[floor-a]: ../../../../crates/daemon/src/lib.rs#first_transform
[floor-b]: ../../../../crates/daemon/src/lib.rs#settle_transform_pass
[completed-call]: ../../../../crates/daemon/src/lib.rs#after_pass
[cfg-models]: ../../../../crates/daemon/src/config.rs#L311
[cfg-user-mem]: ../../../../crates/daemon/src/config.rs#L327
[cas-retry]: ../../../../crates/daemon/src/transform.rs#L1928-L1967
[stable-call]: ../../../../crates/daemon/src/transform.rs#L1972
[descend]: ../../../../crates/memory-store/src/lib.rs#L9984
[value-compare]: ../../../../crates/daemon/src/transform.rs#L3201
[truncate]: ../../../../crates/memory-store/src/lib.rs#L10977
[sched-test]: ../../../../crates/daemon/src/transform.rs#L13663
[received]: ../../../../crates/memory-store/src/lib.rs#L9810
[received-doc]: ../../../../crates/memory-store/src/lib.rs#L9806-L9809
[flagged]: ../../../../crates/memory-store/src/lib.rs#L2991-L3009
[stable]: ../../../../crates/memory-store/src/lib.rs#L9872
[completed]: ../../../../crates/memory-store/src/lib.rs#L10035
[completed-doc]: ../../../../crates/memory-store/src/lib.rs#L10031-L10034
[rejected]: ../../../../crates/memory-store/src/lib.rs#L10146
[settled]: ../../../../crates/memory-store/src/lib.rs#L10079
[sched-history]: ../../../../crates/memory-store/src/lib.rs#L10234
[passtrace-doc]: ../../../../crates/memory-store/src/lib.rs#L1438-L1441
[commit-meta]: ../../../../crates/memory-store/src/lib.rs#L8827
[commit-trace]: ../../../../crates/memory-store/src/lib.rs#L11996
[json-content]: ../../../../crates/memory-store/src/lib.rs#L2267
[record-scan]: ../../../../crates/memory-store/src/lib.rs#L2284
[policy]: ../../../../crates/memory-store/src/lib.rs#L3394-L3415
[prepare-collecting]: ../../../../crates/memory-store/src/lib.rs#L4598
[single-pass]: ../../../../crates/memory-store/src/lib.rs#L3449
[keys]: ../../../../crates/memory-store/src/lib.rs#L3499
[prepare-value]: ../../../../crates/memory-store/src/lib.rs#L3523
[walk-keys]: ../../../../crates/memory-store/src/lib.rs#L3614-L3620
[clean-branch]: ../../../../crates/memory-store/src/lib.rs#L3635-L3640
[unique-doc]: ../../../../crates/memory-store/src/lib.rs#L3643-L3644
[unique]: ../../../../crates/memory-store/src/lib.rs#L3645
[recomp]: ../../../../crates/memory-store/src/lib.rs#L10872
[meta-epoch]: ../../../../crates/memory-store/src/lib.rs#L1488-L1489
[meta-history_summarizer]: ../../../../crates/memory-store/src/lib.rs#L1604-L1605
[phase]: ../../../../crates/memory-store/src/lib.rs#L638-L647
[drain]: ../../../../crates/memory-store/src/lib.rs#L11623
[drain-doc]: ../../../../crates/memory-store/src/lib.rs#L11618-L11623
[status-sc]: ../../../../crates/memory-store/src/lib.rs#L11683-L11708
[load-due]: ../../../../crates/memory-store/src/lib.rs#L11711
[deliver]: ../../../../crates/memory-store/src/lib.rs#L11749
[failure]: ../../../../crates/memory-store/src/lib.rs#L11829
[delete-all]: ../../../../crates/memory-store/src/lib.rs#L11861-L11885
[publish]: ../../../../crates/memory-store/src/lib.rs#L11374
[publish-drain]: ../../../../crates/memory-store/src/lib.rs#L11577-L11585
[kinds]: ../../../../crates/memory-store/src/lib.rs#L4867-L4870
[events-insert]: ../../../../crates/memory-store/src/lib.rs#L14412-L14433
[primer-insert]: ../../../../crates/memory-store/src/lib.rs#L14607-L14649
[obs-insert]: ../../../../crates/memory-store/src/lib.rs#L14651-L14672
[retire]: ../../../../crates/memory-store/src/lib.rs#L14592
[receive-seam]: ../../../../crates/memory-store/src/lib.rs#L8958
[idx-order]: ../../../../crates/memory-store/baseline.sql#L531-L535

[t244]: ../../../../packages/opencode-plugin/src/hooks/context/rust-mode-transform.test.ts#L249
[hookclient]: ../../../../packages/opencode-plugin/src/hooks/context/hook.ts#L252-L253
[ismidturn]: ../../../../packages/opencode-plugin/src/hooks/context/read-session-db.ts#L223
[dbcache]: ../../../../packages/opencode-plugin/src/hooks/context/read-session-db.ts#L32-L215
[midturndb]: ../../../../packages/opencode-plugin/src/hooks/context/read-session-db.ts#L233
[newer]: ../../../../packages/opencode-plugin/src/hooks/context/read-session-db.ts#L300-L357
[midturn-reference]: ../../../../packages/opencode-plugin/src/hooks/context/__tests__/mid-turn-reference.ts#L5-L143
[paged]: ../../../../packages/opencode-plugin/src/hooks/context/module-wire.ts#L666
[sessionlog]: ../../../../packages/opencode-plugin/src/shared/logger.ts#L187
[log-gate-checks]: https://github.com/ahrav/eidnara/blob/fe1d267b5e2dd254631d27c2cb3535c71082582a/packages/opencode-plugin/src/shared/logger.test.ts#L377-L730
[sanitize]: ../../../../packages/opencode-plugin/src/shared/logger.ts#L22
[ensuredir]: ../../../../packages/opencode-plugin/src/shared/logger.ts#L98
[appendpriv]: ../../../../packages/opencode-plugin/src/shared/logger.ts#L117
[flush]: ../../../../packages/opencode-plugin/src/shared/logger.ts#L136-L162
[redaction]: ../../../../packages/opencode-plugin/src/shared/redaction.ts#L1-L20

[agents]: ../../../../crates/shm-transport/AGENTS.md
[arena-const]: ../../../../crates/shm-transport/src/arena.rs#L4-L7
[removal-ranges]: ../../../../crates/shm-transport/src/backend/ring.rs#L375
[try-reserve]: ../../../../crates/shm-transport/src/backend/ring.rs#L1267
[resident-api]: ../../../../crates/shm-transport/src/backend/ring.rs#L1896
[reclaim]: ../../../../crates/shm-transport/src/backend/ring.rs#L2075
[punch-decision]: ../../../../crates/shm-transport/src/backend/ring.rs#L2129-L2134
[batch]: ../../../../crates/shm-transport/src/backend/ring.rs#L2159
[abort]: ../../../../crates/shm-transport/src/backend/ring.rs#L2271
[prepare-commit]: ../../../../crates/shm-transport/src/backend/ring.rs#L2308
[write-res]: ../../../../crates/shm-transport/src/backend/ring.rs#L1374
[res-write]: ../../../../crates/shm-transport/src/backend/ring.rs#L1823
[commit-underfill]: ../../../../crates/shm-transport/src/backend/ring.rs#L2533-L2570
[span-safety]: ../../../../crates/shm-transport/src/lease.rs#L25-L35
[span-ptr]: ../../../../crates/shm-transport/src/lease.rs#L51-L54
[shape]: ../../../../crates/shm-transport/src/lease.rs#L159-L199
[copy-out]: ../../../../crates/shm-transport/src/lease.rs#L211
[copy-out-uninit]: ../../../../crates/shm-transport/src/lease.rs#L229
[copy-step-out]: ../../../../crates/shm-transport/src/lease.rs#L269-L308
[copy-in]: ../../../../crates/shm-transport/src/lease.rs#L318
[copy-step-in]: ../../../../crates/shm-transport/src/lease.rs#L347-L384
[to-vec]: ../../../../crates/shm-transport/src/lease.rs#L481
[t-concurrent]: ../../../../crates/shm-transport/src/lease.rs#L978
[max-resident]: ../../../../crates/host-runtime/src/ring_transport.rs#L57-L58
[affordable]: ../../../../crates/host-runtime/src/ring_transport.rs#L60
[process-limits]: ../../../../crates/host-runtime/src/ring_transport.rs#L98
[idle-select]: ../../../../crates/host-runtime/src/ring_transport.rs#L909-L978
[publish-fail]: ../../../../crates/host-runtime/src/ring_transport.rs#L799-L806
[receive-to-vec]: ../../../../crates/host-runtime/src/frame_channel.rs#L115-L125
[publish-one]: ../../../../crates/host-runtime/src/ring_transport.rs#L1377-L1440
[publish-direct]: ../../../../crates/host-runtime/src/ring_transport.rs#L1452
[commit-before]: ../../../../crates/host-runtime/src/ring_transport.rs#L1485
[res-writer]: ../../../../crates/host-runtime/src/ring_transport.rs#L1497
[config-validate]: ../../../../crates/host-runtime/src/config.rs#L130-L134
[outbuf]: ../../../../crates/host-runtime/src/handler.rs#L327-L332
[into-parts]: ../../../../crates/host-runtime/src/handler.rs#L394
[from-writer]: ../../../../crates/host-runtime/src/handler.rs#L554
[reserve-direct]: ../../../../crates/host-runtime/src/dispatch.rs#L574
[direct-frame]: ../../../../crates/host-runtime/src/frame_channel.rs#L157-L183
[native-reserve]: ../../../../crates/shm-transport/src/backend/ring.rs#L1345
[settle-with]: ../../../../crates/daemon/src/lib.rs#settle_prepared_with
[fixture-arm]: ../../../../crates/host-runtime/tests/support/mod.rs#L509-L544
[ci-miri]: ../../../../.github/workflows/ci.yml#L804-L867
[ci-valgrind]: ../../../../.github/workflows/ci.yml#L869-L921
[ingest]: ../../../../crates/kernel/src/cas/ingest.rs#L411
[ingest-temp]: ../../../../crates/kernel/src/cas/ingest.rs#L443-L462
[ingest-lock]: ../../../../crates/kernel/src/cas/ingest.rs#L468-L479
[ingest-reservation]: ../../../../crates/kernel/src/cas/ingest.rs#L487-L518
[ingest-publish]: ../../../../crates/kernel/src/cas/ingest.rs#L523-L573
[ingest-commit]: ../../../../crates/kernel/src/cas/ingest.rs#L632-L647
[check-budget]: ../../../../crates/kernel/src/cas/ingest.rs#L1019
[release-res]: ../../../../crates/kernel/src/cas/ingest.rs#L1248-L1252
[cleanup]: ../../../../crates/kernel/src/cas/ingest.rs#L1260
[stat-bytes]: ../../../../crates/kernel/src/cas/ingest.rs#L1764-L1766
[walk]: ../../../../crates/kernel/src/cas/ingest.rs#L1791
[present]: ../../../../crates/kernel/src/cas/ingest.rs#L1990
[startup]: ../../../../crates/kernel/src/cas/gc.rs#L102
[startup-unreachable]: ../../../../crates/kernel/src/cas/gc.rs#L109-L136
[reclaim-cand]: ../../../../crates/kernel/src/cas/gc.rs#L242
[recovery]: ../../../../crates/kernel/src/cas/gc.rs#L341
[unlink-artifact]: ../../../../crates/kernel/src/cas/gc.rs#L453
[scan-objects]: ../../../../crates/kernel/src/cas/gc.rs#L674
[purge-unlink]: ../../../../crates/kernel/src/cas/deletion.rs#L557
[delete]: ../../../../crates/kernel/src/cas/deletion.rs#L242
[cap-default]: ../../../../crates/kernel/src/cas/mod.rs#L23
[cap-error]: ../../../../crates/kernel/src/cas/mod.rs#L371-L378
[latch]: ../../../../crates/kernel/src/cas/mod.rs#L735
[recover]: ../../../../crates/kernel/src/open.rs#L576-L586
[lock-writer]: ../../../../crates/kernel/src/open.rs#L597-L614
[facts]: ../../../../crates/kernel/src/facts.rs#L148
[maintenance]: ../../../../crates/kernel/src/retention.rs#L197
[restore]: ../../../../crates/kernel/src/backup.rs#L422-L424
[busy]: ../../../../crates/daemon/src/kernel_routes/state.rs#L290-L295
[route-ingest]: ../../../../crates/daemon/src/kernel_routes/ingest.rs#L578
[t-oracle]: ../../../../crates/kernel/tests/cas_fault_injection.rs#L359-L391
[t-faults]: ../../../../crates/kernel/tests/cas_fault_injection.rs#L435-L591
[t-crash]: ../../../../crates/kernel/tests/cas_fault_injection.rs#L999-L1065
[t-orphan]: ../../../../crates/kernel/tests/kernel_gc.rs#L634
[usage-count]: ../../../../crates/kernel/src/cas/usage.rs#L52-L59
[usage-publish]: ../../../../crates/kernel/src/cas/usage.rs#L66-L88
[usage-unlink]: ../../../../crates/kernel/src/cas/usage.rs#L96-L120
[usage-reconcile]: ../../../../crates/kernel/src/cas/usage.rs#L135-L204
[usage-reported]: ../../../../crates/kernel/src/cas/usage.rs#L208-L216
[open-seed]: ../../../../crates/kernel/src/open.rs#L553
[open-census]: ../../../../crates/kernel/src/open.rs#L393
[usage-seed]: ../../../../crates/kernel/src/cas/usage.rs#L170-L190
[usage-census]: ../../../../crates/kernel/src/cas/usage.rs#L278-L299
[walk-concurrent]: ../../../../crates/kernel/src/cas/ingest.rs#L1817-L1870
[walk-workers]: ../../../../crates/kernel/src/cas/ingest.rs#L1963
[t-usage]: ../../../../crates/kernel/tests/kernel_artifact_usage.rs
[usage-tree-change]: ../../../../crates/kernel/src/cas/usage.rs#L41-L45
[t-usage-raced-bound]: ../../../../crates/kernel/tests/kernel_artifact_usage.rs#L570
[t-usage-grown]: ../../../../crates/kernel/tests/kernel_artifact_usage.rs#L395
[t-usage-settled-order]: ../../../../crates/kernel/tests/kernel_artifact_usage.rs#L609
[daemon-maintenance]: ../../../../crates/daemon/src/memory_reviewer/lifecycle.rs#L311-L325
[sample-interval]: ../../../../crates/daemon/src/memory_reviewer/lifecycle.rs#L16-L22

[ci-bench]: ../../../../.github/workflows/ci.yml#L514-L518
[nextest]: ../../../../.config/nextest.toml#L4-L7
[hp-header]: ../../../../crates/daemon/benches/hot_path.rs#L1-L10
[hp-e2e]: ../../../../crates/daemon/benches/hot_path.rs#L282-L315
[meta-bound]: ../../../../crates/daemon/src/transform_meta_bound.rs#L130-L171
[he-payload]: ../../../../crates/shm-transport/benches/hardware_envelope.rs#L220-L223
[he-designated]: ../../../../crates/shm-transport/benches/hardware_envelope.rs#L211-L214
[he-blocked]: ../../../../crates/shm-transport/benches/hardware_envelope.rs#L283-L286
[he-manifest]: ../../../../crates/shm-transport/benches/manifests/v1.json
[evidence]: ../../../../crates/host-runtime/benches/support/evidence.rs#L1-L8
[fx-1400]: ../../../../crates/daemon/src/transform.rs#L12410-L12415
[fx-2500]: ../../../../crates/daemon/src/transform.rs#L28046-L28051
[h-pre]: ../../../../crates/daemon/src/lib.rs#start_transform_pass
[respond]: ../../../../crates/daemon/src/lib.rs#respond_transform
[tc-doc]: ../../../../crates/daemon/src/token_cache.rs#L1-L7
[tc-cap]: ../../../../crates/daemon/src/token_cache.rs#L16
[tc-bound]: ../../../../crates/daemon/src/token_cache.rs#L24-L28
[tc-static]: ../../../../crates/daemon/src/token_cache.rs#L34-L40
[tc-concurrent]: ../../../../crates/daemon/src/token_cache.rs#L108-L109
[tc-cwd]: ../../../../crates/daemon/src/token_cache.rs#L110
[tc-shard]: ../../../../crates/daemon/src/token_cache.rs#L112-L113
[tc-u32]: ../../../../crates/daemon/src/token_cache.rs#L135-L137
[tc-cet]: ../../../../crates/daemon/src/token_cache.rs#L165
[tc-inject]: ../../../../crates/daemon/src/transform.rs#L1789
[declared-doc]: ../../../../crates/daemon/src/lib.rs#DECLARED_RETAINED_RESIDENT_BYTES
[declared]: ../../../../crates/daemon/src/lib.rs#DECLARED_RETAINED_RESIDENT_BYTES
[ao-sig]: ../../../../crates/daemon/src/transform.rs#L2862
[soft-predicate]: ../../../../crates/daemon/src/transform.rs#L6314
[t-bypass]: ../../../../crates/daemon/src/transform.rs#L24293
[selection-sharing]: ../../../../crates/daemon/src/transform.rs#L24545
[sidecar-order-check]: ../../../../crates/daemon/src/codec/opencode.rs#L2083
[native-sharing]: https://github.com/ahrav/eidnara/blob/ea552f4a12/crates/daemon/src/lib.rs#L25717
[native-ingress-sharing]: https://github.com/ahrav/eidnara/blob/ea552f4a12/crates/daemon/src/lib.rs#L25985
[native-charge-floor]: https://github.com/ahrav/eidnara/blob/ea552f4a12/crates/daemon/src/lib.rs#L26101
[soft-reference]: ../../../../crates/daemon/src/transform.rs#L24322
[soft-threshold-check]: ../../../../crates/daemon/src/transform.rs#L24348
[soft-gates-check]: ../../../../crates/daemon/src/transform.rs#L24482
[tag-accounting-check]: ../../../../crates/daemon/src/transform.rs#L21447
[serialization-gate-check]: ../../../../crates/daemon/src/transform.rs#L28256
[eval]: ../../../../crates/secret-scanner/src/evaluator.rs#L35
[captures]: ../../../../crates/secret-scanner/src/evaluator.rs#L112-L128
[radius-window]: ../../../../crates/secret-scanner/src/evaluator.rs#L266-L297
[preselect]: ../../../../crates/secret-scanner/src/rules.rs#L358
[digest-doc]: ../../../../crates/secret-scanner/src/rules.rs#L382
[anchor-ci]: ../../../../crates/secret-scanner/src/rules.rs#L449-L473
[radius-valid]: ../../../../crates/secret-scanner/src/rules.rs#L598-L602
[max-match]: ../../../../crates/secret-scanner/src/api.rs#L16
[max-radius]: ../../../../crates/secret-scanner/src/api.rs#L20
[limits]: ../../../../crates/secret-scanner/src/api.rs#L219-L226
[revision]: ../../../../crates/secret-scanner/src/api.rs#L276-L280
[rules-radius-doc]: ../../../../crates/secret-scanner/default_rules.yaml#L12
[airtable]: ../../../../crates/secret-scanner/default_rules.yaml#L297-L309
[edge-margin]: ../../../../crates/context-core/src/redaction.rs#L380-L385
[ms-content]: ../../../../crates/memory-store/src/lib.rs#L3159
[ms-digest]: ../../../../crates/memory-store/src/lib.rs#L2522-L2557
[snap-build]: ../../../../crates/daemon/src/history_summarizer_chunk.rs#L418-L430
[as-item]: ../../../../crates/daemon/src/history_summarizer_chunk.rs#L40
[trunc-call]: ../../../../crates/daemon/src/history_summarizer_chunk.rs#L693
[trunc]: ../../../../crates/daemon/src/history_summarizer_chunk.rs#L744
[boundary-view]: ../../../../crates/daemon/src/lib.rs#cached_boundary_messages
[construction-corpus]: ../../../../crates/daemon/src/lib.rs#history_summarizer_boundary_construction_matches_owned_reference
[firing-capture]: https://github.com/ahrav/eidnara/blob/ea552f4a12/crates/daemon/src/lib.rs#L27697
[fp]: ../../../../crates/daemon/src/history_summarizer.rs#L166-L173
[fp-field]: ../../../../crates/memory-store/src/lib.rs#L985
[fp-verify]: ../../../../crates/daemon/src/history_summarizer.rs#L476-L487
[fp-predicate]: ../../../../crates/daemon/src/history_summarizer.rs#L637-L652
[diff-header]: ../../../../crates/daemon/tests/history_summarizer_truncate_differential.rs#L1-L11
[diff-ref]: ../../../../crates/daemon/tests/history_summarizer_truncate_differential.rs#L13-L58
[cap]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L31-L34
[parse]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L120-L175
[vixie]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L188
[stepper]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L254-L366
[valid]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L622
[occurrence]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L630
[note-cap]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L642-L671
[sched-due]: ../../../../crates/daemon/src/memory_classifier_scheduler.rs#L735
[sched-default]: ../../../../crates/daemon/src/config.rs#L328
[sched-accept]: ../../../../crates/daemon/src/lib.rs#parse_note_evaluation_wire_artifact
[eff-cfg]: ../../../../crates/daemon/src/lib.rs#effective_config
[binding-doc]: ../../../../crates/daemon/src/lib.rs#SessionBinding
[call-reattach]: ../../../../crates/daemon/src/lib.rs#maybe_spawn_reattach
[call-fire]: ../../../../crates/daemon/src/lib.rs#prepare_history_summarizer_fire
[call-fire-caller]: ../../../../crates/daemon/src/lib.rs#prepare_history_summarizer_fire
[call-wrapup]: ../../../../crates/daemon/src/lib.rs#prepare_wrapup_fire
[call-bind]: ../../../../crates/daemon/src/lib.rs#bind
[eff-proj]: ../../../../crates/daemon/src/config.rs#L767-L782
[eff-warn]: ../../../../crates/daemon/src/config.rs#L887-L1054
[tier-cached]: ../../../../crates/daemon/src/config.rs#L1205-L1239 "read_tier_cached, which parses each tier with parse_tier"
[merge]: ../../../../crates/daemon/src/config.rs#L1619
[raise-only]: ../../../../crates/daemon/src/config.rs#L1643-L1654
[memo]: ../../../../crates/daemon/src/config.rs#L649-L762
[memo-serves]: ../../../../crates/daemon/src/config.rs#L661-L668
[memo-store]: ../../../../crates/daemon/src/config.rs#L1041-L1052
[memo-bound]: ../../../../crates/daemon/src/config.rs#L518
[memo-margin]: ../../../../crates/daemon/src/config.rs#L524
[identity]: ../../../../crates/daemon/src/config.rs#L551-L641
[t-memo]: ../../../../crates/daemon/src/config.rs#L4064-L4539
[t-mtime]: ../../../../crates/daemon/src/config.rs#L4007-L4044

[pb-redacted]: ../../../../crates/host-runtime/src/panic_boundary.rs#L7
[pb-tls]: ../../../../crates/host-runtime/src/panic_boundary.rs#L11-L13
[pb-polling]: ../../../../crates/host-runtime/src/panic_boundary.rs#L30
[pb-hook]: ../../../../crates/host-runtime/src/panic_boundary.rs#L36-L50
[blocking-doc]: ../../../../crates/daemon/src/kernel_routes/mod.rs#L467-L468
[blocking]: ../../../../crates/daemon/src/kernel_routes/mod.rs#L469
[spawn-kernel-open]: ../../../../crates/daemon/src/kernel_routes/mod.rs#L365-L369
[spawn-store-open]: ../../../../crates/daemon/src/lib.rs#open_store_once
[t-panic-stderr]: ../../../../crates/host-runtime/tests/dispatch.rs#L603

[pass-drain]: ../../../../crates/daemon/src/lib.rs#start_transform_pass
[due-predicate]: ../../../../crates/memory-store/src/lib.rs#L11722-L11726
[backoff]: ../../../../crates/memory-store/src/lib.rs#L11835-L11839
[fail-sc]: ../../../../crates/memory-store/src/lib.rs#L8979
[daemon-cargo]: ../../../../crates/daemon/Cargo.toml#L97-L98
[t-status-sc]: ../../../../crates/daemon/src/lib.rs#status_diagnostics_surface_pending_history_summarizer_side_channel_failure
[t-faults-sc]: ../../../../crates/memory-store/src/lib.rs#L20773
[t-restart]: ../../../../crates/memory-store/src/lib.rs#L21149
[sched-tick]: ../../../../crates/daemon/src/memory_classifier_scheduler.rs#L327
[sched-due-projects]: ../../../../crates/daemon/src/memory_classifier_scheduler.rs#L351
[sched-idle]: ../../../../crates/daemon/src/memory_classifier_scheduler.rs#L86
[sched-scripted]: ../../../../crates/daemon/src/memory_classifier_scheduler.rs#L939-L952
[sched-fixture]: ../../../../crates/daemon/src/memory_classifier_scheduler.rs#L929-L937
[sched-clock]: ../../../../crates/daemon/src/memory_classifier_scheduler.rs#L743
[t-sched-cron]: ../../../../crates/daemon/src/memory_classifier_scheduler.rs#L1027
[t-sched-marker]: ../../../../crates/daemon/src/memory_classifier_scheduler.rs#L1054
[t-cron-diff]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L2078-L2565
[t-cron-frozen]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L2078
[t-cron-parts]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L2623-L2791
[cron-skip]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L525-L560
[cron-bound]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L465-L506
[cron-never]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L381-L393
[cron-advance]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L567-L606
[cron-probe]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L202
[cron-zone]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L206-L238
[cron-local]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L234-L245
[sched-projects]: ../../../../crates/daemon/src/lib.rs#scheduled_projects
[sched-authority]: ../../../../crates/daemon/src/lib.rs#scheduled_projects
[sched-filter]: ../../../../crates/daemon/src/lib.rs#scheduled_projects

Update, 2026-09-27: [#833](https://github.com/ahrav/eidnara/issues/833) deletes the serialized-output per-message memo and its lookup:
`SerializedOutputCacheEntry`, `SerializedOutputCacheSnapshot`,
`SerializedOutputCacheStats`, `cached_or_serialize_output`, `cached_output_item`,
`record_output_item`, `message_output_identity`, the `ServedMessage`
`output_identity` field with `with_output_identity`, and the frozen-unit tail
index (`by_tail_mid`, `for_tail_message`) only the memo read. Every served
message renders through the former miss path, and `SerializedOutputCache`
keeps only the revision-bound previous CK output. Citations of these symbols
here are historical at their stated baseline.

## Dated note (2026-10-12, #993)

Dated note, 2026-10-12, #993 (spec #988 milestone U3): the transform request
carries no `serve_native`. The `pi` and `opencode-aisdk` profiles send
`native_messages` as their only window, the daemon derives the pass's CK from
it through the profile's codec before any projection and always serves native
recipes, and the `owned-llmrunner` and `claude-code-anthropic` profiles send
`messages`. Every clause here that names `serve_native`, a CK window sent
beside the native window, or the Pi check that aligned rows with `messages` is
invalidated; line anchors into files #993 changed are as of their earlier
recorded head.

## Dated note (2026-12-19, #1308)

#1308 resolved the link definitions into `crates/daemon/src/config.rs` by
symbol: a relative link names its line in the current tree, and `t-mtime` is
pinned to the baseline commit, the only tree that holds its test. Earlier
sweeps had moved each definition by later changes' line offsets onto other
code.
