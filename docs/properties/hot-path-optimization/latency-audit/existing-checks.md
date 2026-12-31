# Existing checks for the latency audit supplement

## Rebase status, 2026-09-13

Relocation anchors refer to the formatted working tree rebased onto `e451a2b4`.
Upstream metadata-load, escape-scratch, footprint-floor, and stage-timing checks
remain in the inventory. The [rebased receipt](../existing-checks.md#rebased-working-tree-verification-2026-09-13)
is separate from historical `d6060f79` results. Final Bun passes. The earlier
rebased full workspace failed two daemon deadlines and an additional embedding
timing-sensitive case; no workspace pass is claimed.

The system is `eidnara`, at
`913234433ae36a80a6e22c6aac14c7f9aab74386`, checked on 2026-09-10.
The [catalog scope](catalog.md#scope-and-provenance) governs this inventory.
#1308 resolved the link definitions into `crates/daemon/src/config.rs` by test
name: a relative link names the test in the current tree, and `t-mtime` is
pinned to the baseline commit, the only tree that holds its test.
The supplied audit motivates inspection of these checks; external plans and
incidents are not supplied, and final scope confirmation is pending.

This is a focused inventory of checks bearing on the audit surfaces this area
covers, not a replacement for the existing catalogs or for the parent's
[inventory](../existing-checks.md). Every listed check is **unaudited**.
Descriptions identify what the source checks, not whether the oracle is
sufficient. The discovery inventory imports no historical exercise claim and
runs no checks. Dated implementation evidence below is separate from that audit.
This is a working-tree inventory against the source baseline. Each section
ends with an explicit "none found" list and the areas the lenses flagged as
suspiciously quiet, so an omitted category is not mistaken for absent tests.

Historical citations retain the source that supports each claim. The database
override check is pinned to discovery baseline `9132344`; its former live
range pointed into unrelated model tests. The unpaged-number and session-hook
checks use pre-consolidation baseline
`fe1d267b5e2dd254631d27c2cb3535c71082582a` (2026-09-11), not a relocated test.
The catalog's logging check uses that same pre-consolidation baseline.

## Transform-unit implementation evidence, 2026-09-13

[#438](https://github.com/ahrav/eidnara/issues/438) adds production transform
placement through `RequestCtx::run_blocking`, first recorded in `d6060f79` over
`f2c8eab0` and now preserved in the working tree atop `e451a2b4`.
The parent's [unit inventory](../existing-checks.md#transform-unit-checks-2026-09-13)
lists all eleven group tests, the parent-run ignored child, and both transfer tests.
Its [execution receipt](../existing-checks.md#transform-unit-execution-receipt-2026-09-13)
records the historical focused passes and failed workspace runs on `d6060f79`,
including its Bun pass and isolated deadline reruns. The separate
[rebased receipt](../existing-checks.md#rebased-working-tree-verification-2026-09-13)
records final focused, Bun, corpus, direct-host, build, formatting, and clippy
passes after the test-only hook separation. The earlier
full workspace has 3735 passes, three failures, and 25 ignores across 142 groups.
Its additional embedding failure is not proven baseline. No workspace pass or
performance gain is claimed.

| Check | Scoped assertion | Status |
| --- | --- | --- |
| [`aborted_waiter_preserves_commit_bookkeeping_and_worker_charges`][u-abort] | W11 observes commit and waiter abort before lineage insertion. W8 checks later lineage and guidance-pin settlement, reopened core state, and fresh guidance on the next HARD pass. | unaudited |
| [`emergency_cancellation_between_units_preserves_commit_and_releases_scratch`][u-emergency] | A commit survives cancellation during the live history_summarizer wait. No unit permit spans that wait; a later cancelled unit releases retained scratch. | unaudited |
| [`route_close_keeps_binding_and_scratch_until_transform_finishes`][u-host-close] | E1/E3 observe a real host close while the committed transform is held, then cleanup and exact scratch reacquisition only after completion. Ingress availability equals baseline minus held body bytes at the gate and returns exactly to baseline after route-gone. | unaudited |
| [`request_cancel_waits_for_committed_transform_and_releases_scratch`][u-host-cancel] | A server Error is published after completion with all permits available and ingress restored to baseline. Explicit client cancel discards its pending receiver locally; this check does not decode the cancelled code. | unaudited |
| [`transform_panic_is_redacted_and_maps_to_wire_internal_error`][u-panic] and [`transform_panic_child`][u-child] | W12's transform arm checks the actual host path, post-commit panic, fixed diagnostic, no canary, terminal `host.internal_error`, exact ingress baseline, returned scratch, and cleanup. The ignored child runs from the parent. | unaudited |
| [`synthetic_unit_failures_map_to_internal_error_and_release_resources`][u-failure] | Six cases deliver the three BlockingWorkFailed variants at submissions one and two. The failed closure is dropped without running. Submission-two cases follow a real Emergency95 transform and inline publication. The checks cover internal_error mapping, exact scratch return, unit permits, and durable state, not actual runtime-stop or route-closing races. | unaudited |
| [`spent_meter_cannot_reenter_admitted_body`][u-spent-admission] | Reentry after charge transfer refuses before the already-admitted shortcut, makes no new reserve call, and releases the exact pool capacity when owners drop. | unaudited |
| [`handler_emergency_inline_drive_folds_in_the_same_response`][u-inline] | Inline success returns the history_summarizer summary in the same HARD response. | unaudited |
| [`handler_emergency_busy_waits_for_the_active_run_and_then_refolds`][u-busy] | A completed first unit still waits for the active history_summarizer, then returns its summary. This Busy path requires five scalar reads, distinct from the three-read post-publish hook witness. | unaudited |
| [`handler_emergency_refolds_when_active_run_publishes_before_live_wait_capture`][u-foreign] | C5 records ordered transform/publish versions independently of the pass read, returns the published summary, and observes exactly three scalar reads. | unaudited |
| [`handler_emergency_inline_failure_degrades_to_the_emergency_selection_output`][u-failed] | Inline failure preserves the emergency selection output against the direct transform comparison. | unaudited |

None found in this campaign: an exhaustive derived-cache recovery matrix,
power-loss evidence, an allocator-RSS bound, full-cap paged or slow-disk
duration measurements, or a kernel-route worker-panic test. The transform
redaction evidence does not repair `kernel_routes::blocking`. The W2 note
documents timer placement only and leaves W2 invalidated.

[u-abort]: ../../../../crates/daemon/src/transform_unit/tests.rs#L144
[u-spent-admission]: ../../../../crates/daemon/src/transform_unit/tests.rs#L12
[u-emergency]: ../../../../crates/daemon/src/transform_unit/tests.rs#L772
[u-host-close]: ../../../../crates/daemon/src/transform_unit/host_tests.rs#L402
[u-host-cancel]: ../../../../crates/daemon/src/transform_unit/host_tests.rs#L407
[u-panic]: ../../../../crates/daemon/src/transform_unit/host_tests.rs#L445
[u-child]: ../../../../crates/daemon/src/transform_unit/host_tests.rs#L476
[u-failure]: ../../../../crates/daemon/src/transform_unit/tests.rs#L867
[u-inline]: ../../../../crates/daemon/src/lib.rs#handler_emergency_inline_drive_folds_in_the_same_response
[u-busy]: ../../../../crates/daemon/src/lib.rs#handler_emergency_busy_waits_for_the_active_run_and_then_refolds
[u-foreign]: ../../../../crates/daemon/src/lib.rs#handler_emergency_refolds_when_active_run_publishes_before_live_wait_capture
[u-failed]: ../../../../crates/daemon/src/lib.rs#handler_emergency_inline_failure_degrades_to_the_emergency_selection_output

## Ingress admission and decode

| Check | Source condition or assertion | Status |
| --- | --- | --- |
| [`request_byte_cap_widens_for_transform_class_only`][t-cap] | `enforce_request_byte_cap` class set, `kind` beside `method`, non-string fallback, unparseable refusal, structured and 2 MiB `method`, a 2 MiB over-deep transform-class body admitted, a body of exactly 32 MiB admitted and one byte more refused. Each of those bodies also goes through the entry scan: the scan answers for the nine with a plain route under the transform cap, declines the numeric, structured, and unparseable ones and the two over the transform cap, and the cap result through it equals the reference's. | unaudited |
| [`entry_probe_reads_the_route_and_the_page_envelope_as_dispatch_does`][t-probe] | The probe resolves `method` then `kind` as dispatch does, counts every page key with `null`, keeps the last repeated key, splits an overlong `method` between cap widening and route, refuses non-object and malformed bodies, probes an over-deep body that `tree_decode_parses` refuses, and keeps an escaped discriminator off the direct lane while `lane_probe` skips a body with no literal `transform`. | unaudited |
| [`entry_scan_answers_as_the_reference_reads_or_not_at_all`][t-scan-named] | The entry scan answers for compact and spaced transform bodies, nested values, repeated route keys, a page field, route names of 64 and 65 bytes in ASCII and two-byte letters, array nests of 256 and 257 levels, and nests that make every third level an object at depths 63 through 256, each with the reference probe, floor, and longest escaped string; it leaves newline whitespace, 0x01 and 0x1f control bytes, escaped keys and route values, numeric and array route values, numbers with a leading zero, an empty fraction or exponent, a bare sign, or a leading `+` or `.` (each also refused by `probe_request`), bad escapes, trailing commas and bytes, non-object, truncated, 257-level mixed and 258-level array, wrong-closer, and invalid-UTF-8-key bodies to the reference reads. | unaudited |
| [`entry_scan_matches_the_reference_reads`][t-scan-prop] | On 2048 serialized bodies, each with up to two bytes inserted, removed, or replaced from an alphabet that includes 0x01, 0x1f, and 0xff, a scan that answers reproduces `probe_request`, `footprint_floor`, and `longest_escaped_string`. | unaudited |
| [`entry_scan_answers_every_body_in_its_grammar`][t-scan-grammar] | Every generated body inside the scan's grammar, top-level keys and route values without escapes over arbitrary nested values, with leaf or object values under skipped keys, compact or spaced, is answered with the reference probe, floor, and longest escaped string. | unaudited |
| [`the_entry_scan_reproduces_the_reference_entry_on_the_corpora`][t-scan-corpora] | For every frozen and supplementary corpus body, the lane probe and admission (outcome, footprint, held bytes at five capacities) through the scan equal the reference entry's, and the scan answers for more than twenty bodies. | unaudited |
| [`quote_or_backslash_finds_the_first_match_across_the_word_prefix`][t-scan-swar] | The scan's word-at-a-time string search agrees with a byte search for every length to 48, target offset, and start, over filler bytes one off a target or holding a high bit. | unaudited |
| [`tree_parse_witness_refuses_what_the_tree_refuses`][t-witness] | `tree_decode_parses` agrees with a `Value` parse on scalar, array, string, out-of-range, lone-surrogate, trailing, malformed, and empty bodies; refuses an object holding the raw-value token as any key wherever it sits, including the shapes the tree accepts, and shows the tree's `from_value` re-read refusing the token after another key. | unaudited |
| [`raw_value_token_matches_serde_json`][t-token] | The pinned `RAW_VALUE_TOKEN` literal is the key a `Value` parse reads as a boxed raw document: a document string decodes to that document, a non-string or a following key is refused, a later position is an ordinary key. | unaudited |
| [`direct_and_tree_transform_decodes_agree_on_the_corpus`][t-decode-diff] | `tree_decode_parses` implies the tree parses the body; both decodes give one request where both accept (nineteen bodies pinned); only repeated keys are tree-only; only derive-lenient shapes under an ignored field or the discriminator and retained values holding the token after another key, six of them raw-value-token shapes, are direct-only, each refused by `tree_decode_parses`; a two-page assembly decodes to the one-slice request. | unaudited |
| [`unpaged_transform_bodies_reach_the_same_outcome_through_both_entry_paths`][t-entry-diff] | Every corpus body gives the same response or the same code and message through `dispatch_body` and through the tree dispatch; the eleven direct-lane bodies are pinned and the valid body is served. | unaudited |
| [`parse_charge_covers_dense_native_typed_decode_peak`][t-peak] | The metered footprint covers the tree decode's heap peak, the direct decode peaks at or below it, and the direct lane's own metered count covers its peak with the values under an ignored field. | unaudited |
| [`parse_charge_covers_escaped_text_direct_decode_peak`][t-peak-escaped] | The metered footprint covers the direct decode's peak on a 4 MiB and a 64 KiB text block holding one escape, and on the 4 MiB block without one. | unaudited |
| [`byte_cap_admits_a_facade_sized_body_without_body_proportional_allocation`][t-cap-alloc] | A 900 KiB body whose one key holds an escape passes the byte cap allocating less than half its size. | unaudited |
| [`a_held_pool_stops_the_direct_lane_decode_before_it_unescapes_a_large_string`][t-held] | Against a reserve that grants nothing and records the refused shortfall, a body holding a 4 MiB escaped text block is refused as transient at the admission's unescape charge (a shortfall over 4 MiB) and its unescaped twin at the typed decode's first value (under 64 KiB); each allocates under 64 KiB. | unaudited |
| [`a_pool_with_room_for_the_prefix_only_refuses_before_the_large_string_is_unescaped`][t-prefix] | With 64 KiB of pool, a body holding a 4 MiB escaped text block is refused as transient by the up-front unescape-buffer charge and allocates under 64 KiB. | unaudited |
| [`a_restarted_tree_decode_keeps_the_admission_unescape_charge`][t-restart-scratch] | A duplicate `mid` fails the typed decode ahead of a 4096-newline string; the restarted tree decode counts the tree lane's footprint, raw-length unescape charge included, and both entries answer alike one byte under it (the capacity-excess `invalid_params`) and at it (served). | unaudited |
| [`a_held_pool_refuses_before_the_lane_probe_unescapes_a_long_key`][t-probe-pool] | Against a reserve that grants nothing, the handler entry refuses a sub-cap body holding a 900 KiB escaped key as transient before the lane probe reads it, allocating under 64 KiB. | unaudited |
| [`request_observed_to_handler_ends_before_the_typed_decode`][t-observed] | A typed decode begun ten seconds before the handler is not counted in `request_observed_to_handler`. | unaudited |
| [`decode_footprint_counts_values_and_retained_string_copies`][t-footprint] | Separators inside strings are not values; a 1 MiB text block is charged three times; a scalar-dense body's footprint is far above its wire size and string bytes are not charged as values; a cut body counts its decoded part. | unaudited |
| [`metered_decode_charges_incrementally_and_refuses_above_capacity`][t-meter] | A fitting decode holds at least its footprint and under two steps more; a footprint above the capacity is refused as permanent with every byte released; a restarted meter reuses held bytes. | unaudited |
| [`a_small_body_holds_no_more_than_twice_its_footprint`][t-small] | A body under one mebibyte holds at least its footprint and at most twice it. | unaudited |
| [`a_nearly_drained_pool_is_charged_in_a_bounded_number_of_acquisitions`][t-acquire] | A body decoded against a pool with less than a batch free is refused as transient in under a hundred reservation attempts. | unaudited |
| [`a_capacity_bound_count_stops_at_the_value_that_crosses_it`][t-count] | The count-only decode against a capacity stops within one node of it and agrees with the footprint on either side. | unaudited |
| [`footprint_of_counts_what_the_value_decode_charges`][t-footprint-oracle] | The count-only footprint equals the meter's count under a `Value` decode on the raw-value token in first and later positions, with a string, a non-string, and a following key, and on escaped strings. | unaudited |
| [`footprint_floor_counts_the_values_the_meter_visits`][t-floor] | The byte-derived floor equals the footprint on string-free bodies, including nesting to the depth limit, is the footprint less the retained string copies and the longest escaped string's scratch charge on a body with strings, and its refusal agrees with the footprint on either side of the capacity. | unaudited |
| [`footprint_floor_never_exceeds_the_decoded_footprint`][t-floor-corpus] | For every well-formed corpus body the floor is at most the decoded footprint. | unaudited |
| [`a_doomed_body_is_refused_without_touching_the_pool`][t-doomed] | A paged and an unpaged body of two hundred thousand values are refused as too large through `dispatch_body` with the pool never asked and no value counted. | unaudited |
| [`both_lanes_charge_the_same_footprint_and_refuse_the_same_bodies`][t-lanes] | Every corpus body, one with twenty thousand values under an ignored field among them, gives one outcome and one counted footprint through both lanes with a pool one byte short and a pool that just fits; the short pool refuses as too large. | unaudited |
| [`a_drained_pool_refuses_a_fitting_body_as_transient_and_records_the_shortfall`][t-drain] | A held charge makes a fitting body's decode a transient refusal that releases its bytes, records the meter's shortfall marker, and returns `queue_full`; the body decodes once the holder releases; a body the pool could never hold is transient while the pool is held and too large once it has room to count it. | unaudited |
| [`a_refused_decode_has_no_dispatch_side_effect`][t-effect] | A permanent and a transient refusal through `dispatch_body` return the prior codes and leave the handler's route table and the store row untouched, checked directly on the tested route; the body is served with room and only then binds the route. | unaudited |
| [`refused_bodies_emit_one_terminal_and_leave_no_dispatch_state`][t-direct-ring] | Through the direct-host fixture, a body over each byte cap and two dense bodies the byte-derived floor refuses before either decode each return `host.invalid_params` to the managed client, which settles on the first terminal and drops a later one; the session shows no pass trace or row; a transform is then served and counted once. In-decode refusal and charge release are not exercised at ring level. | unaudited |
| [`dispatch_routes_each_envelope_class_to_a_distinct_arm`][t-dispatch] | `kind` routing, `facade_envelope_not_supported`, `unrecognized_request_shape` for object and non-object bodies. | unaudited |
| [`management_drop_alias_routes_are_rejected`][t-shape] | Retired aliases return `unrecognized_request_shape`. | unaudited |
| [`indexing_embedding_git_and_mural_are_unreachable_from_every_route_shape`][t-shape2] | Internal names are not routable by `method`, `kind`, or facade. | unaudited |
| [`transform_request_parses_full_flat_wire_envelope`][t-envelope] | `from_value::<TransformRequest>` accepts one full envelope. | unaudited |
| [`first_hard_pass_meta_respects_the_store_durable_text_bound`][t-meta] | `from_value::<TransformRequest>` accepts a `kind`-only body; with history segments covering all but a 200-message tail, 1_400 and 10_000 messages commit a first HARD pass with `meta` under 128 KiB. | unaudited |
| [`meta_bytes_stay_flat_as_covered_history_grows_and_covered_drift_still_rejects`][t-meta-flat] | Committed `meta` bytes at 10_000 covered messages stay within 10 percent of 1_000, and a changed covered message then fails with `IdentityDrift` and commits nothing. | unaudited |
| [`readiness_permissions_catalog_and_real_unary_transform`][directhost] | One small `kind`-only transform is admitted through the real host. | unaudited |
| [`typed_errors_and_stream_markers_have_no_prepared_body`][t-prep] (historical) | Error outcomes settle without an output reservation. | unaudited |
| [`capacity_separates_permanent_from_transient_exhaustion`][t-budget] | `try_charge` above capacity is permanent and consumes nothing. | unaudited |
| [`try_charge_is_exact_and_all_or_none`][t-budget-charge] | Over-capacity acquisition leaves the budget unchanged; `u32` overflow refuses. | unaudited |
| [`the_resident_cap_splits_into_three_non_overlapping_pools`][t-pools] | Ingress, egress, and scratch pools sum to the floor. | unaudited |

None found: a ring-level test that drains the scratch pool and asserts
`queue_full` (the fixture's pool is the fixed `SCRATCH_RESERVED_BYTES` and the
handler exposes no barrier); a test that counts string copies retained by the
typed decode. The `request_too_large` assertion in
[direct_host.rs][fixture] tests the fixture's line-based control channel,
not the handler.

## Shared-input equivalence

[#828](catalog.md#projection-prefix-reuse-retirement-2026-09-26) deletes the
projection cache, prefix reattachment from the projection, incremental
projection, and the prefix-projection differential. Rows marked "deleted by
#828" name checks removed with that mechanism; their links point at
`704568ec`. The full-projection checks that remain replace them.

| Check | Source condition or assertion | Status |
| --- | --- | --- |
| [`assert_message_projection_equivalent`][assert-prefix] | Incremental and full projection equal by `differential_bytes` and by value; production calls run under [`prefix_projection_differential_enabled`][gate-prefix], which is enabled in tests or by `EIDNARA_PREFIX_PROJECTION_DIFFERENTIAL=1`. The test-only slice adapter `assert_prefix_projection_equivalent` delegates to this shared check. | deleted by #828 with the mechanism it checked |
| [`incremental_projection_reuses_prefix_storage_and_preserves_tool_arc_state`][t-inc] | Reattached prefix equals `from_parts` inputs; incremental equals full; prefix block backing and byte allocations are pointer-shared. | deleted by #828 with the mechanism it checked |
| [`incremental_projection_checks_effective_synthetic_status`][t-synthetic-status] | Across all four cached/current effective synthetic-flag pairs, incremental and full projections agree; prefix block backing, shell Arcs, and byte allocations are shared exactly when flags agree. | deleted by #828 with the mechanism it checked |
| [`compaction_mode_projection_cache_reclassifies_synthetic_prefix`][t-compaction-cache] | Direct off/on/on/off/on changes to `ProducerContext.compaction_enabled` drive real transforms and the handler's cache lookup/store helpers. Checks full-projection equality, reattached flags, prefix `wire` reuse on the repeated on pass, and unchanged ingress bytes. On enabled passes, `(projection_reused_messages, projection_projected_messages)` is `(0, 4)` after a mode change and `(4, 0)` on stable reuse. No route binding or config reload. | deleted by #828 with the mechanism it checked |
| [`reattach_keeps_block_level_original_but_rebuilds_the_message_shell`][t-reattach] | Reparsed input has nonempty origin and provider extras plus non-default, non-synthetic harness metadata. Replay drops only the unknown message-level field; transport identity, all known shell fields, and block originals remain equal. The original unknown-field expectations are retained. | deleted by #828 with the mechanism it checked |
| [Repeated canonical-shell reattachment][shell-sharing] | Reattachment, cloned requests, full projection of canonical input, and incremental projection preserve pointers, projection bytes, digests, and identities. Unknown message fields are discarded without changing raw ingress; block originals survive. Copy-on-write edits leave the cached shell unchanged. | deleted by #828 with the mechanism it checked |
| [Shared ingress decode and mobility][shell-decode] | Request messages and projections satisfy `Send + 'static`; malformed message arrays return the same errors as owned ingress arrays. | unaudited |
| [Projection shell allocation accounting][shell-charge] | An independent sum covers shell and block backing, retained block JSON, Arc counters, content capacity, identities, and frontiers with exact equality. Nonzero origin, provider namespace/tree/value, and harness metadata heap terms are computed without the cached-charge helper. | deleted by #828 with the mechanism it checked |
| [`projection_differential_catches_corrupt_first_changed_position`][t-projdiff] | A corrupt frontier is caught by the differential. | deleted by #828 with the mechanism it checked |
| [`astro_scale_projection_cache_reuses_on_the_second_pass`][t-astro] | The second pass reuses the cached projection. | deleted by #828 with the mechanism it checked |
| [`pending_rewrite_passes_isolate_ingress_meta_usage_and_reconcile`][t-pending] | Pass reads of ingress meta are isolated. | unaudited |
| [`warm_cache_selection_bust_does_not_replay_collapsed_synthetic_todo_as_live`][t-collapsed] | A replayed pair without the flag yields no duplicate tool-use id and reuses the cache. | unaudited |
| [synthetic_ingress_matches_flagged_reference][synthetic-reference] | Fresh, pending and lineage cases preserve canonical bytes, digests/projection state, native bytes and tag rows against typed-flagged input. Complete boundary diagnostics and chunk inputs agree with the same original handler request. A carrier-targeted overlay cannot mutate the synthetic message; a live control does take its tag. | unaudited |
| [handler_delta_normalization_matches_full_when_reserved_todo_starts_at_frontier][synthetic-delta-parity] | Full and delta requests agree on projection and native bytes after expanding the native response delta. | unaudited |
| [unflagged_synthetic_delta_prepares_history_summarizer_and_native_output][synthetic-delta-witness] | A prior HARD pass freezes the pair; an unflagged suffix reaches the situation marker with a prepared firing and native serving. A third delta reuses the pair in its cached prefix. Captured producer prompts and native bytes match a typed-flag baseline reconstruction; boundary/chunk checks retain the difference from full raw ingress. | unaudited |
| [lineage_rebase_preserves_unflagged_synthetic_head][synthetic-lineage-rebase] | A non-subagent descent replay rebases a synthetic head from ordinal 1 to 11 without consuming a live ordinal. Projection marks, served bytes and fingerprints equal the typed-flag reference. | unaudited |
| [tag_overlay_guard_uses_the_pass_local_synthetic_view][synthetic-overlay-guard] | `apply_tag_overlay_to_message` takes its synthetic flag from the pass-local view. A normalized carrier rendered from the raw ingress clone keeps its bytes under a carrier-targeted overlay; a live control takes its tag. | unaudited |
| [`parked_p2_fingerprint_reuse_and_tag_frontier_match_baseline`][t-parked] | Reused `content_hash` fingerprints and `canonical_bytes` equal a full rehash for this text fixture, not universally for equal values with different serialized bytes. | unaudited |
| [Canonical shell and segment witnesses][served-shells] | Literal bytes, SHA-256 identity, measured length, and actual `Served` segment writes agree for original, latent-edited, typed, and block-edited shells. Unknown fields, Unicode keys, a large integer, fractions, and signed zero are preserved. | unaudited |
| [Canonical frozen-corpus witness][served-corpus] | Original and fully typed shells match the independent `to_vec(to_value(message))` reference and prepared-frame bytes. Pairwise block identity digests agree with structural equality across the corpus. | unaudited |
| [Fingerprint candidate witness][served-fallback] | Real projection receipts match the frozen structural reference on the same candidates in both signed-zero directions, with original and typed zeros, latent extras, unknown fields, and first-duplicate reuse. Reused and fresh zero fingerprints intentionally differ while served bytes agree. Separately poisoned receipts expose candidate choice and positional precedence, not byte-hash equality. Null block input is rejected. | unaudited |
| [Single-serialization counter][served-once] | Each nested counted `Serialize` implementation runs once. Nested scalar and decoded-key ordering checks preserve serde bytes and reject unsorted struct output. | unaudited |
| [Prefix and escaped key ordering][served-key-order] | Objects whose quoted or escaped key spellings order differently from their decoded strings (`"a"` against `"a b"`, `"\n"` against `"!"`, `\t` against `\u0001`, non-ASCII against ASCII) encode to the `serde_json::Value` reference from both sorted and reversed input. | unaudited |
| [Passthrough allocation witness][served-allocations] | Under a counting global allocator, a 65-block retained-original shell with 12 keys per block costs at most 8 allocation events per block over a 1-block shell while matching the `to_vec(to_value(message))` bytes. Decoding every key costs 12 per block. | unaudited |
| [Fallback source guard][served-source] | The constructor has no `to_value` round trip. The absent-position fallback has no linear `find`, has one lazy digest-index initializer, routes its selected candidate through `fingerprint_from_projected_wire` exactly once, and composes no receipt inline. | unaudited |
| [`served_fingerprint_block_ids_pin_flat_mid_index_format`][t-fpids] | Fingerprint block ids are `mid#index` and synthetic ids. | unaudited |
| [`transform_segments_preserve_existing_golden_bytes`][t-segments] | `Exact` segments concatenate into the golden body. | unaudited |
| [`incremental_native_cache_replays_complex_prefix_and_encodes_only_tail`][t-native-inc] | Real tail expansion shares native values and sidecar metadata. Fresh, reattached, and shared replay produce equal native bytes and projected identity data. At most two served tail messages are encoded; prefix chunks retain pointer identity. The warm request charge equals a fresh walk using the same size estimator, independently of cached charges. The compiled test setting enables the native differential; the negative controls below verify detection. | unaudited |
| [`native_delta_ingress_core_is_independent_of_changed_output_messages`][t-native-ingress] | Equal but separately allocated ingress/output values share output chunks. Changed output cannot replace raw ingress. Snapshot fallback retains request pointers after native-cache eviction. Cached request charges match capacity-based walks including Arc headers. | unaudited |
| [`native_cache_charge_keeps_raw_allocation_floor_beside_sidecar_estimate`][t-native-charge-floor] | A scalar-dense raw allocation exceeds its sidecar serialized-size estimate, so the shared raw pointer retains its ingress allocation charge. Full and degraded sidecars preserve ingress/output pointer deduplication, while equal values in distinct allocations retain distinct charges. Request charges remain independent. | unaudited |
| [`differential_assert_rejects_frontier_inside_mutated_native_region`][t-native-reject] | The differential panics on a corrupt native frontier. | unaudited |
| [`native_encode_carries_the_edited_sidecar_meta`][t-vacuity] | #830 renamed it from `frontier_vacuity_covers_opaque_repeats_eviction_and_same_length_edits`: one stateless encode carries the edited sidecar `meta` through; the same-length edit under a matching revision is owned by `native_previous_keeps_bind_the_applied_revision`. | unaudited |
| [`duplicate_tool_use_assert_covers_the_full_native_encode`][t-dup] | #830 renamed it from `duplicate_tool_use_assert_covers_incremental_native_suffix`: the full native encode panics on a duplicated tool-use id. | unaudited |
| [`native_output_store_enforces_entry_cap_lru_and_revert_epoch`][t-native-store] | The native previous-output store refuses an entry above its entry cap or its whole budget, evicts the least recently stored session past its global budget, returns an entry only for its served revision, and drops it on a stale revision or a revert-epoch bump. | unaudited |
| [`multiple_large_sessions_do_not_ping_pong_under_the_native_output_total_budget`][t-native-pingpong] | Two sessions whose combined charge exceeds the former shared 64 MiB budget, scaled by 1024, both keep their previous output across alternating passes under the 256 MiB total. | unaudited |
| [`native_previous_keeps_bind_the_applied_revision`][t-native-previous] | A native pass naming the applied revision keeps from the previous output; a stale revision gets literals, no resend field, and the same native array. | unaudited |
| [`incremental_sidecar_carries_pins_across_three_generations`][t-sidecar] | Full and incremental order, metadata, and pins agree across three generations and repeated IDs. Sparse-prefix cases preserve order and missing metadata. | unaudited |
| [`selection_input_shares_projected_wire_value`][selection-sharing] | Selection and history_summarizer inputs equal and point to the projected wire input; cloning selection preserves that pointer. | unaudited |
| [`tag_baseline_cache_matches_cold_passes_across_drop_reset_and_remint`][t-tagcold] | Deleted with the tag baseline cache. | invalidated |
| [`poisoned_tag_baseline_refills_after_direct_sql_update`][t-poison] | Deleted with the tag baseline cache. | invalidated |
| [`tag_baseline_cache_keeps_interleaved_sessions_isolated`][t-interleave] | Deleted with the tag baseline cache. | invalidated |
| [`tag_mint_tail_and_hygiene_share_baseline_rows`][t-tag-sharing] | Baseline and mint sources remain byte-equal and retain row/source pointers in the combined view and hygiene output. | unaudited |
| [`failed_tag_mint_commit_preserves_baseline_and_rolls_back_store`][t-tag-rollback] | The second mint insert aborts. The cache retains its baseline pointer and contents; durable tags, generation, core, meta, row version, and temporal rows roll back. Successful retry does not publish pass rows; explicit refill reads committed sources. | unaudited |
| [`tag_baseline_charge_counts_capacity_and_shared_row_headers`][t-tag-charge] | Deleted with the tag baseline cache. | invalidated |
| [`tag_baseline_cache_refuses_an_insert_larger_than_its_budget`][t-tag-refusal] | Deleted with the tag baseline cache. | invalidated |
| [`claude_code_first_requested_surface_tags_bootstrap_pass_one`][t-tag-bootstrap] | Initial active minting and replay preserve rendered bytes. | unaudited |
| [`newest_tag_block_set_isolates_protected_and_applied_pending_rows`][t-tag-protection] | Bootstrap mints tag 29 without displacing stored tag 5 from protection. Stored rank 21 is dropped, while rank 20 and the second block at the newest stored ordinal stay pending. | unaudited |
| [`measurement_is_identical_with_cold_and_warm_token_cache`][t-hyg-cold] | Cold and warm memo output is identical; warm memo reuse skips token-cache lookup. A fresh memo over the warm token cache preserves the full result with three lookups, three hits, and no tokenization. Clearing both caches preserves output. | unaudited |
| [`parity_golden_matches_ts_reference_across_full_corpus`][t-hyg-golden] | U and T match the TypeScript golden within tokenizer tolerance; the band matches exactly. Cold/warm full results equal the Rust characterization digest. Its pre-memo provenance is agent-witnessed and transcript-only, not independently reexecuted or artifact-hash verified. | unaudited |
| [`hygiene_digest_and_token_key_use_kind_prefixed_content`][t-hyg-key] | A poisoned projection-digest token entry is not reused. The independent text-prefixed digest is the reported hash and token key. | unaudited |
| [`memo_preserves_each_derived_digest_domain`][t-hyg-domains] | Independent text, input, output, file, and excluded digest formulas match cold and warm memo entries and differ from projection hashes. | unaudited |
| [`memo_rechecks_terse_text_compression_identity_payload_and_context`][t-hyg-invalidates] | Same-ID content edits, terse_text_compression identity/payload and first-duplicate selection, tags, protection, coverage, reduction, role, and synthetic status preserve fresh-measurement equality. | unaudited |
| [`memo_bounds_sessions_bytes_and_refuses_over_budget_blocks`][t-hyg-bounds] | Interleaving, removal, oversize session IDs, over-budget multiblock walks, and empty projections preserve complete results. Prune, reinsert, replacement, and refusal preserve recomputed counters under the production capacity-to-bucket model, not an allocator measurement; refused blocks are counted. | unaudited |
| [`memo_over_budget_keeps_a_warm_prefix_instead_of_resetting`][t-hyg-prefix] | A projection larger than the budget admits the projection prefix; every later walk hits exactly that prefix and retains the same keys under budget. | unaudited |
| [`memo_retention_is_independent_of_terse_text_compression_payload_size`][t-hyg-payload] | A 16-byte and a 2 MiB terse_text_compression payload memoize with identical retained bytes. | unaudited |
| [`memo_namespaces_are_separate_and_the_least_recently_used_session_is_evicted`][t-hyg-table] | Namespace A/B/A keeps three separate warm memos; namespace and ID-only removal drop only their matches; a seventeenth session evicts the least recently used one while a recently touched one survives. | unaudited |
| [`poisoned_session_memo_recovers_cold_through_every_path`][t-hyg-poison] | A panic with torn accounting is recovered by use, namespace removal, ID-only removal, and reset; results equal uncached measurement and the table stays under its bound. | unaudited |
| [`distinct_sessions_neither_block_nor_evict_each_other_up_to_the_limit`][t-hyg-overlap] | Sixteen distinct sessions reach a channel barrier while all hold their memo locks; each stays resident and warm afterwards. | unaudited |
| [`all_memo_sessions_near_budget_match_independent_retained_accounting`][t-hyg-pool-bound] | All sixteen sessions refuse part of a 4,000-block walk. Recomputed string, bucket, table, and per-session allocation charges match counters and the status metrics using the same capacity-to-bucket model as production. The bound is 16 MiB plus fixed containers after operations, not peak allocation, allocator RSS, or independently verified hashbrown layout. | unaudited |
| [`production_transform_reuses_hygiene_memo_and_recounts_only_edited_block`][t-hyg-production] | An isolated process runs the production transform entry: cold 0/3 hits/misses, unchanged 3/0, single-edit 2/1; the parent asserts the child ran exactly one test. | unaudited |
| [`module_status_memory_metrics_match_budget_accounting_and_falsy_semantics`][t-hyg-status] | After a shared memo clear, `status` reports bounded `tail_hygiene_memo` charged bytes and unsigned session-count and refused-insert fields alongside the other retention classes. Parallel tests may repopulate the table; private-table tests check exact populated counts. | unaudited |
| [`shared_row_iterator_matches_slice_for_protected_legacy_orphan`][t-hyg-iterator] | Arc-row iterator and original slice measurements agree exactly on the frozen orphan fixture with two protected tags; orphan tag 2 has nonzero T and zero U. | unaudited |
| [selection_differential.rs][t-seldiff] | Optimized selection equals the frozen reference over generated `SelItem`s. | unaudited |

None found: a captured production delta body replaying a synthetic pair;
a test that runs either differential gate from `crates/daemon/tests/`
or `crates/daemon/benches/` (`cfg!(test)` is false there and no file sets the
variables).

The [B4 evidence](evidence/hygiene-digest-is-kind-prefixed-part-content.md)
separates the release-accessor prerequisite repair from the transcript-only
pre-memo characterization. Both local payoff receipts, manifests, and raw
samples were removed by the benchmark cleanup. Their passing verdicts and
numerical speedup claims are withdrawn. No current payoff check remains;
new retained evidence is required before a future performance claim.

The historical integration run reports 15 hygiene tests, four
differential-golden tests, the real-transform memo-hit test, workspace
all-target/all-feature clippy, and formatting checks. These correctness
observations do not establish performance. Test adequacy remains unaudited;
no payoff benchmark was rerun for this documentation correction.

The shared-shell campaign extends the complex native replay with request-shell
pointer checks, fresh/reattached/shared projection equality, served-byte equality,
native-output copy-on-write isolation, and independent cold-shell accounting.
The warm charge keeps cached prefix sizes and measures the suffix. The
ingress-core test evicts both projection and native entries to prove that the
snapshot fallback shares raw ingress shells. These are local test observations,
not performance measurements or a full-workspace gate.

## Cache-state load, pass trace, side channel, and meta preparation

| Check | Source condition or assertion | Status |
| --- | --- | --- |
| [`no_fire_reason_is_durable_change_gated_and_cleared_by_fire`][t-no-fire] | The post-commit load feeds the `record_no_fire` CAS; a repeated reason leaves `row_version` unchanged. | unaudited |
| [`handler_emergency_refolds_when_active_run_publishes_before_live_wait_capture`][t-emergency] | A publication between transform and prepare, injected through [`between_transform_and_prepare`][hook], triggers the rerun; the hook records the transform's and the publish's committed row versions and asserts their order. | unaudited |
| [`handler_delta_boundary_divergence_recut_retries_cas_without_stale_projection`][t-cas] | A CAS conflict reruns `apply_once` with a fresh load. | unaudited |
| [`transform_snapshot_resists_commit_between_state_and_overlay_reads`][t-snap-resist] | One read transaction pins `cache_state` and the overlays. | unaudited |
| [`transform_snapshot_keeps_row_version_and_overlays_from_one_commit`][t-snap-keeps] | The snapshot `row_version` matches overlays from the same commit. | unaudited |
| [`transform_cas_conflict_leaves_every_overlay_table_empty`][t-cas-empty] | The CAS loser commits no overlay rows. | unaudited |
| [`competing_pass_counter_survives_direct_primary_lifecycle_and_reopen`][t-counter] | The CAS loser is rejected; state survives reopen. | unaudited |
| [`transform_success_records_received_and_completed_trace`][t-success] | Success: received then completed timestamps. | unaudited |
| [`repeated_rejects_increment_trace_and_overwrite_last_error`][t-repeat] | Counters increment per pass; the last error is overwritten. | unaudited |
| [`sequential_failing_passes_trace_every_reject_while_cache_state_stays_frozen`][t-frozen] | Four rejects: `receive_count == 4`, `row_version` frozen. | unaudited |
| [`status_and_health_surface_pass_trace_for_rejected_sessions`][t-status] | Status and health expose `pass_trace` after a reject. | unaudited |
| [`status_distinguishes_current_and_historical_divergence`][t-divergence] | `first_divergence` is NULL after stable; `last_divergence` is retained. | unaudited |
| [`pass_trace_upserts_counts_and_caps_errors`][t-upserts] | Upsert counters, a 256-entry scheduler ring, a 2000-character error cap. | unaudited |
| [`scheduler_trace_records_every_pass_and_preserves_variable_arm_state`][t-sched] | One scheduler observation per accepted pass. | unaudited |
| [`pass_trace_refuses_a_new_secret_session_and_keeps_tracing_a_stored_one`][t-secret] | Trace writes refuse a new secret session and tolerate a stored one. | unaudited |
| [`history_summarizer_side_channel_outbox_recovers_after_restart`][t-restart] | A failed row is redelivered once after reopen; the pending count drops to 0. | unaudited |
| [`history_summarizer_side_channel_faults_are_isolated_and_retryable_per_kind`][t-faults-sc] | One failed kind leaves other kinds delivered; a retry with `now_ms = i64::MAX` succeeds. | unaudited |
| [`status_diagnostics_surface_pending_history_summarizer_side_channel_failure`][t-status-sc] | A failed `event` delivery leaves one pending row visible to `status`; a transform pass 1100 ms later drains it and clears the failure. | unaudited |
| [`publish_history_summarizer_chunk_cas_conflict_leaves_no_transcript_row`][t-publish-cas] | The CAS loser enqueues no outbox rows. | unaudited |
| [`truncate_history_segments_for_revert_removes_anchored_events_and_crossing_ranges`][t-truncate] | Revert deletes outbox rows for the session. | unaudited |
| [`duplicate_json_object_names_are_refused`][t-dup-json] | Duplicate names are refused at top level and nested; the message omits the value. | unaudited |
| [`a_key_directed_substitution_records_its_own_detection`][t-keydir] | A protected-key substitution records a synthetic detection. | unaudited |
| [`a_protected_key_holding_a_container_is_refused`][t-container] | A protected key with a container value refuses. | unaudited |
| [`preserved_json_identities_do_not_exempt_integrity_fields_credential_names_or_nested_values`][t-preserved] | Identity preservation is limited to structural scalar names. | unaudited |
| [`cache_state_redacts_payloads_preserves_existing_ids_and_rejects_integrity`][t-cache-redact] | Commit redacts the core payload, preserves legacy ids, and refuses an integrity secret in `meta`. | unaudited |
| [`cache_state_identity_decision_comes_from_the_write_transaction`][t-identity-tx] | New-versus-existing session is decided inside the fenced transaction. | unaudited |
| [`a_read_callback_cannot_lower_fence_durability`][t-sync] | `synchronous=FULL` is pinned on open and re-pinned by the first fenced write after a maintenance callback. | unaudited |
| [`meta_scalar_reads_agree_with_the_full_deserialization`][t-scalar] | Each scalar `meta` read and the `meta`-only load equal the full deserialization where it succeeds and fail where it fails on `meta`; a corrupt `core_state` fails only the full load. | unaudited |
| [`cache_state_full_load_counters_key_on_the_prepared_statement`][t-counters] | The full-select run and eviction counters key on the prepared statement text; a cache of one alternating two statements records one re-creation. | unaudited |
| [`a_steady_pass_loads_meta_once_before_the_transform_and_the_full_row_once_after`][t-load-count] | A steady pass runs the `meta` select once and the full select never before the transform, and the full select once after the commit, split by the interleave hook, on handles that were never evicted. | unaudited |
| [`pass_state_load_has_its_own_timing_bucket`][t-timing] | The pre-transform `meta` load is reported as the `pass_state_load` pass-trace bucket, present and non-zero on a steady pass. | unaudited |
| [`single_pass_preparation_reports_change_and_validates_unwalked_keys`][t-single-pass] | Clean input returns byte-identical with `changed` false; a substitution sets `changed` and records one detection; a secret-bearing key under an integrity- or identity-named container is refused. | unaudited |
| [`a_refusal_after_a_substitution_leaves_its_detection_in_the_callers_vector`][t-refusal-order] | The `keyed` store fixture, serialized and prepared directly, is refused with one detection in the caller's vector, so the store test's receipt count discriminates. | unaudited |
| [`cache_state_meta_is_stored_byte_identical_when_clean_and_scanned_to_every_nested_key`][t-meta-bytes] | Through `commit`: clean `meta` is stored as its serialization; a nested map value secret is substituted and recorded on the `meta` scan; a nested map key secret, preceded in walk order by a substituted value, is refused with no row and no added receipt. | unaudited |
| [`settled_pass_scan_audit_rows_are_retired_while_overlay_scans_remain`][t-retire] | Audit row counts stay flat across six passes, and again across passes after a history_summarizer publish bumped the row version; a tag mint's scans are added and kept; the pass owner, the retained owner, and the publish owner each hold exactly their own copies. | unaudited |
| [`a_history_segment_generation_conflict_keeps_the_live_pass_scan_audit_rows`][t-seq-conflict] | A pass that loses the history_segment-generation check retires nothing; the live pass's rows and owner copies are unchanged. | unaudited |
| [`the_first_receive_for_a_new_session_records_its_identity_receipt`][t-first-receive] | A receive for a session absent from `pass_trace` and `cache_state` records one zero-finding scan and one owner copy; the next receive records nothing. | unaudited |
| [`a_clean_pass_trace_receive_records_no_scan_audit_rows`][t-receive] | A clean receive records no audit row; a detected identity on a known session still does. | unaudited |
| [`retained_pass_fields_keep_their_scan_receipts_across_the_next_pass`][t-retained-pass] | A second pass keeps the first pass's receipts for its root, scheduler observation, interesting observation, and divergence while both roots, both history entries, and the divergence stay stored; the replaced `meta` keeps one live receipt; a third pass adds to the retained receipts. | unaudited |
| [`retained_history_receipts_are_evicted_with_their_ring_entries`][t-ring] | Across 296 passes the retained receipt count for `scheduler_observation` and `scheduler_interesting` equals each ring's length, so the audit rows stay bounded by the two full rings plus the live pass. | unaudited |
| [`re_observed_roots_and_replaced_divergences_keep_one_retained_receipt_each`][t-root] | Five passes repeating one root and one divergence keep one retained root receipt and one divergence receipt; a second root adds one. | unaudited |
| [`a_fingerprint_without_an_interesting_entry_keeps_no_retained_receipt`][t-fingerprint] | Five passes with a fingerprint and no interesting entry hold only the live pass's fingerprint scan; a pass that writes the interesting entry keeps one retained receipt. | unaudited |
| [`a_fingerprint_receipt_is_evicted_with_its_interesting_entry`][t-fingerprint-evict] | One fingerprint-bearing interesting entry followed by 256 without one leaves zero fingerprint receipts once the entry is evicted. | unaudited |
| [`an_oversized_fingerprint_neither_keeps_nor_evicts_a_history_receipt`][t-fingerprint-bound] | A fingerprint over the diagnostic bound leaves the stored fingerprint's receipt in place, holds only the live pass's scan, and is retired by the next pass. | unaudited |
| [`observation_receipts_follow_the_ring_across_both_writers`][t-two-writers] | A commit's observation receipt leaves when 256 stable passes push its entry out; the ring and the receipts across both writers count 256. | unaudited |
| [`a_stale_delivery_does_not_retire_a_re_created_outbox_row`][t-key-reuse] | A handle read before the row was deleted and re-issued under the same key with another payload reports already retired, delivers nothing, and leaves the new row pending. | unaudited |
| [`side_channel_payloads_are_parsed_before_the_fenced_delivery`][t-parse-first] | With another connection holding the write lock, a malformed payload fails as a parse error in under a second rather than waiting on the lock. | unaudited |
| [`reassigning_a_scan_range_leaves_later_scans_under_the_default_owner`][t-reassign] | Reassigning a scan range to another owner leaves the write's default owner list alone, so a scan prepared afterwards carries only the default owner. | unaudited |
| [`a_crash_between_delivery_and_retirement_redelivers_once_under_concurrent_drainers`][t-side-channel-crash] | An injected failure between insert and retirement rolls both back; rows read by a second drainer before the first retired them deliver nothing a second time; the outbox ends empty rather than marked; the C6 marker is recorded per kind. | unaudited |
| [`pass_trace_counts_every_outcome_and_a_failed_receive_does_not_veto_the_commit`][t-outcome] | Rejected, committed, and stable passes count three receives; a receive whose UPSERT fails inside its own transaction leaves the commit intact. | unaudited |
| [`history_summarizer_active_reads_the_durable_phase_from_the_pass_state_or_the_store`][t-phase] | `history_summarizer_active` reads the phase from the pass load, from the store on a rerun, and treats a failed load as idle. | unaudited |
| [`history_summarizer_active_rereads_a_loaded_active_phase_when_no_run_is_live`][t-phase-reread] | A loaded non-idle phase with no live run is re-read from the store; a run that committed idle after the pass load does not report active. | unaudited |

None found: `first_divergence`
NULL after a rejected pass; `receive_count` after an Emergency95 rerun that
commits twice;
outbox ordering across firings, the per-kind limit, or the backoff values.

Suspiciously quiet: the drain result and every trace result are discarded
with `let _ =` in the handler, so a regression in either surfaces only
through `session.status` or `health`, and only if someone reads them. The
[`record_no_fire`][no-fire-doc] doc comment reads `/// Delete`, which
describes nothing the function does.

## Plugin pre-send

The P1/P5 rows include the 2026-09-10 permission-cache implementation
campaign. Its approval provenance and red/green execution history are appended
to the [P1 evidence](evidence/cached-todowrite-verdict-never-lifts-a-deny-or-outlives-its-inputs.md).
The P2 rows include the local differential and native-cache campaign described
in the [P2 evidence](evidence/mid-turn-read-is-invariant-under-query-collapse-and-statement-caching.md).
Other rows retain their discovery scope. `unaudited` describes adequacy review,
not whether the focused tests ran.

| Check | Source condition or assertion | Status |
| --- | --- | --- |
| [rust-mode-transform.test.ts:384][permission-provisional] | Provisional availability sends `tool_present: false` and `todo_tool_present: false`. | unaudited |
| [rust-mode-transform.test.ts:447][permission-agent] | An agent `deny` rule through the SDK yields `todo_tool_present: false`; `app.agents` is called once. | unaudited |
| [rust-mode-transform.test.ts:473][permission-empty-timeout] | A hung `app.agents()` with an empty cache yields `todo_tool_present: false` after about 2 s. | unaudited |
| [hook-handlers.test.ts:126][permission-capture-timeout] | A hung permission read suppresses capture within the 2 s deadline. | unaudited |
| [eidnara-reduce-availability.test.ts:241][permission-evaluator] | `permissionDisabled` last-match semantics, session overlay after agent rules, wildcard escaping, and distinct active-agent inputs. | unaudited |
| [hook.test.ts:2827][permission-witness] | Rejection and fake-time timeout after a stored deny reach the constant P5 marker for transform and capture; outcome checks require false wire verdicts and no capture. The marker establishes reachability, not a distinct fallback outcome. | unaudited |
| [hook.test.ts:3160][permission-hit] | Transform and capture share fresh hits without another SDK permission read; missing-client cases suppress both. | unaudited |
| [hook.test.ts:3207][permission-lifecycle] | Session update, native compaction, and flush invalidate every agent for one session; deletion clears entries; another session stays fresh. An overlapping capture allow cannot clear a newer transform deny. | unaudited |
| [hook.test.ts:3329][permission-overlap] | Real transform and capture hooks share one fill. Empty host agents normalize to absence: the agent-list API is not called, session allow/deny rules decide, and undefined or empty capture reuses the same key. | unaudited |
| [eidnara-reduce-availability.test.ts:347][permission-lifetime] | Identity isolation, shared pending reads and timeout, 30 s read-start expiry at lookup and settlement, empty/allow/deny failures, missing named agents, malformed/error SDK payloads, invalidation fencing, and settled/pending LRU eviction. | unaudited |
| [eidnara-reduce-availability.test.ts:29-125][tavaildb] | DB-derived frozen verdicts: fail-open freeze, tie by id, malformed JSON row. | unaudited |
| [Frozen differential and example states][tmidturn] | Every valid example compares against the frozen base before and after rollback-scoped second-session rows. The reference file is hash-pinned; its shared primitives are live on both sides. Malformed/dynamic values and tuple sentinels remain covered. Approved inconsistent associations have both old-false/new-true and old-true/new-false checks. Equality applies to static snapshots only. | unaudited |
| [Native cache contract][session-db-cache] | Both adapters exercise native retirement after eviction, oversized SQL/binds, throwing execution, close, and replacement without GC. Real time/part reads grow from 801 to 870 IDs across 70 remainders with mid-turn reads between them: all five statements stay warm on one connection, with zero closes. Timestamp maps, ordered message/part outputs and frozen input lists are checked. Binding limits, arrays, named binds and partless users remain covered; finalizer failure still closes the database, and 128-query pressure leaves at most 64 live natives. | unaudited |
| [Transform hook witness][session-db-hook] | Four real transform calls send `mid_turn` values false, false, true after a committed edit, then false after same-path replacement. | unaudited |
| [isMidTurn wrapper][tismidturn] | Idle DB, missing DB, unreadable DB returns mid-turn. | unaudited |
| [OPENCODE_DB override][tdbpath] | The override selects the database; an empty override is ignored. | unaudited |
| [read-session-raw.test.ts:173, 249][tordinal] | Ordinal keyset page reads wider than one part chunk; summary rows spend no ordinal. | unaudited |
| [sqlite.test.ts:279-467][tsqlite] | Adapter constructor option mapping, transaction shim, runtime selector errors. | unaudited |
| [sqlite-bind-style.test.ts:32][tbind] | Every `.run/.get/.all` uses spread positional binds. | unaudited |
| [module-wire.test.ts:1310][t1308] | Unpaged `bytes` equals a later `JSON.stringify` length. | unaudited |
| [module-wire.test.ts:1373][t1371] | Each paged `bytes` equals a later `JSON.stringify` length. | unaudited |
| [module-wire.test.ts:1393][t1391] | The pageable array field list matches the daemon's Rust literal. | unaudited |
| [rust-mode-transform.test.ts:864, 915][tpaged] | A paged series restarts on attempt mismatch and after a mid-series reconnect (lines in the #829 tree). The former re-page after `need_full_sync` is invalidated by #829: the status and its retry are deleted with their check. | unaudited |
| [frame-channel.test.ts:181, 193][t181] | The declared byte length equals written bytes for lone surrogates, including across a segment boundary. | unaudited |
| [Joint pager and native-writer fake][serialized-writer] | Frozen corpus checks carried UTF-8 bytes against the raw header and captured byte array through the real module transport, client encoder, and writer. Exact first/final lengths and page counts are asserted. | unaudited |
| [Module transport snapshot][serialized-transport] | A getter changes on a second read, source and inspection values mutate, and a stringify spy rejects any send-time serialization. The public connection factory and channel injection exercise the transport without private-field assignments. | unaudited |
| [Generic carrier encoding][serialized-client] | Plain Pi-style objects with colliding field names or symbol descriptions remain ordinary objects; generic client snapshot encoding retains authoritative text after nested inspection edits. | unaudited |
| [Unpaged boundary][serialized-unpaged] | `2 ** 64`, raw `1e5`, and raw `-0` remain single unpaged requests at 524288 wire bytes despite larger Rust reserialization. | unaudited |
| [Pager serialization spy][serialized-pager] | The full input and every emitted envelope serialize once. `toJSON` runs once. Digest and packing serializations remain outside that claim. | unaudited |
| [Live transform hook][serialized-hook] | The real hook passes a carrier with the matching transform/session discriminator. | unaudited |
| [Real-host corpus][serialized-host] | A registered Cargo integration test compiles in normal CI and is ignored until a generated corpus is supplied. The one-command wrapper requires one named pass. It verifies byte/hash receipts, twelve complete transforms equal to unpaged controls, nine staged pages, six unchanged surrogate refusals, one pager refusal, exact intermediate/final boundaries, and the 24-byte f64 witness. | unaudited |
| [rust-mode-transform.test.ts:1449, 1585][tinplace] | In-place mutation of an older message forces a full send; recovery after repeated rejection. | unaudited |
| [rust-mode-transform.test.ts:249][t244] | `rust pass:` and `rust module stages:` lines are emitted per pass (spy on `sessionLog.debug`). | unaudited |
| [Baseline logger.test.ts:358][t358] | Control characters are removed; entry size is bounded; no forged fourth line. | unaudited |
| [Baseline logger.test.ts:381][t381] | The default log is `0600` under `0700` directories; a planted symlink is not followed. | unaudited |
| [Baseline logger.test.ts:342][t342], [408][t408] | Swallowed-write counter; exit flush without holding the process. | unaudited |
| [Gate and level ordering][log-level-checks] | Off and below-threshold calls perform no caller inspection, sanitizer iteration, serialization, timestamp, timer, or file work. The level table is frozen and info methods are distinct from plain functions. Every minimum and invalid defaults preserve exact plain/session output. | unaudited |
| [Admitted-entry cleanup][log-flush-checks] | Off preserves explicit and exit flushing; one failed batch counts once, even after a second empty flush. | unaudited |
| [Default and info hardening][log-hardening-checks] | Both minima check exact 2048-character payloads plus ellipses, sanitization, modes, FIFO, serialization markers, swallow counts, and exit behavior. Managed-directory symlink and simulated foreign-uid failures must identify the corresponding refusal, not just increment the counter. | unaudited |
| [Real transform/event logging][log-hook-checks] | Actual handlers run at debug, warn, and off. Exact pass/event line counts, warning-only filtering, no off writes, and byte-identical served/fallback output are asserted without replacing the logger. | unaudited |
| [event-handler.test.ts:272-524][tevent] | `message.updated` usage bookkeeping; no assertions on log lines. | unaudited |

None found: a test asserting secret redaction of log lines on this path.
The logger does not apply secret redaction; P4 preserves that boundary.

The [2026-09-11 local host probe](evidence/paged-body-measure-equals-declared-frame-length-and-fits-host-caps.md#q-what-does-the-real-host-admission-probe-establish)
constructs the boundary under both measures and observes real host refusals.
It is historical diagnostic execution, not a passing P3 check. The
[scoped carrier campaign][serialized-campaign] records the approved refusal
oracle and executable checks. Native-writer fakes do not prove actual addon
attachment; that mechanism is unavailable on the tested Bun and Node runtimes.

[serialized-writer]: ../../../../packages/opencode-plugin/src/hooks/context/module-wire-frame.test.ts#L55
[serialized-transport]: ../../../../packages/opencode-plugin/src/hooks/context/module-wire-frame.test.ts#L97
[serialized-client]: ../../../../packages/opencode-plugin/src/shared/host-client/client.test.ts#L115-L252
[serialized-unpaged]: https://github.com/ahrav/eidnara/blob/fe1d267b5e2dd254631d27c2cb3535c71082582a/packages/opencode-plugin/src/hooks/context/module-wire.test.ts#L1509-L1526
[serialized-pager]: ../../../../packages/opencode-plugin/src/hooks/context/module-wire.test.ts#L1427
[serialized-hook]: ../../../../packages/opencode-plugin/src/hooks/context/hook.test.ts#L4443
[serialized-host]: ../../../../crates/daemon/tests/serialized_transform_pages.rs#L11
[serialized-campaign]: evidence/paged-body-measure-equals-declared-frame-length-and-fits-host-caps.md#q-what-do-the-unpaged-correction-and-registered-cargo-test-prove

[permission-provisional]: ../../../../packages/opencode-plugin/src/hooks/context/rust-mode-transform.test.ts#L384
[permission-agent]: ../../../../packages/opencode-plugin/src/hooks/context/rust-mode-transform.test.ts#L447
[permission-empty-timeout]: ../../../../packages/opencode-plugin/src/hooks/context/rust-mode-transform.test.ts#L473
[permission-capture-timeout]: ../../../../packages/opencode-plugin/src/hooks/context/hook-handlers.test.ts#L126
[permission-evaluator]: ../../../../packages/opencode-plugin/src/hooks/context/eidnara-reduce-availability.test.ts#L241
[permission-witness]: ../../../../packages/opencode-plugin/src/hooks/context/hook.test.ts#L2827
[permission-hit]: ../../../../packages/opencode-plugin/src/hooks/context/hook.test.ts#L3160
[permission-lifecycle]: ../../../../packages/opencode-plugin/src/hooks/context/hook.test.ts#L3207
[permission-overlap]: ../../../../packages/opencode-plugin/src/hooks/context/hook.test.ts#L3329
[permission-lifetime]: ../../../../packages/opencode-plugin/src/hooks/context/eidnara-reduce-availability.test.ts#L347

Stage logging and event line counts are exercised by the real transform/event
fixture in `logger.test.ts`. The two empty-cache hung-read tests assert
fail-closed behavior. Separate P5 hook witnesses seed a successful deny before
forcing and observing a failed live read.

## Ring arena and direct frame

| Check | Source condition or assertion | Status |
| --- | --- | --- |
| [`process_limits_reject_counts_above_the_resident_byte_ceiling`][t-limits] | `affordable = MAX_RING_RESIDENT_BYTES / arena_bytes`; `affordable + 1` is refused; zero rounds to one. | unaudited |
| [`unaligned_batch_boundaries_do_not_strand_pages`][t-batch] | A run of `batch + 100` bytes leaves one boundary page; the next batch removes it. | unaudited |
| [`aborted_reservation_leaves_no_resident_pages`][t-abort] | Two written pages, abort, zero resident, conservation intact. | unaudited |
| [`reclaimed_pages_leave_residency_and_reuse_as_zeroes`][t-reuse] | A full-arena publish and release; the next reserve sees zero resident and reads zero bytes. | unaudited |
| [`subpage_releases_stay_resident_until_trim`][t-subpage] | Sub-page releases keep one page until `trim`. | unaudited |
| [`trim_reclaims_pending_releases_before_punching`][t-trim-order] | `trim` reclaims then punches; conservation intact. | unaudited |
| [`trim_preserves_bytes_of_an_uncommitted_reservation`][t-trim-res] | `reserved_end` protects an uncommitted reservation from `trim`. | unaudited |
| [`page_removal_failure_quarantines_before_capacity_publication`][t-punchfail] | An injected `madvise` failure quarantines; cursors are unchanged. | unaudited |
| [`retained_oldest_lease_enforces_fifo_reclamation`][t-fifo] | Releasing the oldest lease makes completed pages removable. | unaudited |
| [`sealed_sparse_object_repeated_setup_and_stress_conservation`][t-sparse] | A fresh ring has zero resident arena pages. | unaudited |
| [Syscall counter test][t-syscall] | One `trim` is one `page_removals`. | unaudited |
| [`copy_in_then_copy_out_round_trips_at_every_alignment_and_length`][t-roundtrip] | 16 source offsets x 16 shifts x 40 lengths round-trip; bytes before the shift are untouched. | unaudited |
| [`span_reads_tolerate_a_concurrent_writer`][t-concurrent] | A concurrent same-shape `copy_in` never tears a byte through `read_byte`, `copy_to`, or `checksum`; every copied word holds eight equal bytes; a drop guard stops the writer, so a failed read assertion fails the test instead of leaving the scope waiting. | unaudited |
| [`read_byte_agrees_with_copy_to_at_every_alignment`][t-readbyte] | Per-byte and bulk reads agree. | unaudited |
| [`copy_out_uninit_initializes_every_byte_at_every_alignment_and_length`][t-uninit] (Miri witness) | An uninitialized destination is fully written at 32 shifts x 120 lengths, reaching every head length and every count of leading single words; outside Miri a sentinel-filled copy checks the aarch64 step kernels. | unaudited |
| [`to_vec_copies_every_body_length_without_a_zero_fill`][t-to-vec] (Miri witness) | `to_vec` returns the exact body at lengths 0 to 119 through the uninitialized buffer. | unaudited |
| [`a_span_length_mismatch_refuses_before_writing_any_byte`][t-mismatch] (Miri witness) | A destination of another length refuses with `LengthMismatch` and keeps its sentinel bytes, through `copy_to_uninit` and `copy_to`. | unaudited |
| [Miri job][ci-miri] | `lease::` and `backend::ring::miri` tests run under Miri; the job fails unless at least one passes. | unaudited |
| [Valgrind job][ci-valgrind] | `shm-transport --test ring` runs under memcheck. | unaudited |
| [`a_commit_past_the_write_deadline_is_refused`][t-deadline] | `publish_direct` with a slow serializer publishes nothing and reports `DirectFailure::Commit`. | unaudited |
| [`commit_after_quarantine_is_refused_and_aborts`][t-commitq] | `commit` on a quarantined ring aborts. | unaudited |
| [`into_parts_returns_the_unused_output_reservation`][t-parts] | The owned charge shrinks to `len + HEADER_LEN`. | unaudited |
| [`into_parts_never_grows_a_charge_below_the_encoded_size`][t-parts2] | A smaller charge stays unchanged. | unaudited |
| [`into_parts_does_not_leave_a_large_allocation_behind_a_small_charge`][t-parts3] | `Vec` capacity is at most the charge. | unaudited |
| [`a_direct_frame_holds_body_plus_header_until_commit_or_returns_it_on_failure`][t-direct-hold] | The egress charge is body plus header while pending and while serializing, and returns after an exact, underfilled, overfilled, failed, or panicking serializer; failures publish nothing, leave the slot reusable, and count one direct serialize failure each. | unaudited |
| [`a_failed_direct_serializer_publishes_nothing_and_returns_its_charge`][t-direct-faults] | Each `direct_fill` fault arm publishes no frame for its correlation and closes the connection; a 40 MiB direct frame on a fresh connection still publishes at the one-frame egress floor; `host.status` reports `direct_serialize_failure.observed` 0 before and 4 after. | unaudited |
| [`a_direct_frame_serializes_after_its_handler_has_ended`][t-direct-outlives] | A unary direct serializer runs after its handler future ended (T4 marker). | unaudited |
| [`transform_and_exact_bodies_settle_direct_with_the_owned_bytes`][t-direct-settle] | The production settlement branch reserves transform and exact bodies directly with the owned path's bytes; JSON bodies stay owned. | unaudited |
| [`direct_settlement_reserves_the_measured_length_and_stops_when_cancelled`][t-direct-cancel] | A direct settlement reserves the measured length; a cancellation before or after the reservation settles `request_cancelled`. | unaudited |
| [`a_held_response_keeps_its_request_charges_until_its_direct_serializer_runs`][t-direct-held] | Charges a response holds travel with its direct serializer and return once it runs; a retained clone and an error outcome hold none. | unaudited |
| [`a_settled_direct_response_holds_its_decode_charges_until_it_publishes`][t-direct-decode] | Through a real host, a transform response held between `handle` and publication keeps the decode's scratch charges, which return once it publishes. | unaudited |

None found: a test that asserts `arena_reclaimed - punched <
punch_batch_bytes` as an inequality over a long publish and release sequence,
or that measures resident pages on an idle host ring; any production reader
of `resident_arena_pages` or of process RSS; a test of a queued direct frame
dropped by generation retirement.

Suspiciously quiet: the [hardware envelope bench][bench] counts
`page_removal_syscalls` and `body_copies` per operation, so the audit's
per-MiB cost has a measurement channel, but no test consumes those counters
as an oracle; [`reclaimed_pages_leave_residency_and_reuse_as_zeroes`][t-reuse]
pins a side effect of eager punching that no contract requires and deferral
would change.

## CAS usage accounting

| Check | Source condition or assertion | Status |
| --- | --- | --- |
| [`cap_error_reports_usage_and_cap_and_counts_an_invalidated_retained_object`][t-cap-cas] | `Capacity` carries `usage` and `cap`; reads still work. | unaudited |
| [`cap_error_reports_usage_and_cap_and_counts_an_invalidated_retained_object`][t-retained] | Invalidated bytes count against the cap. | unaudited |
| [`reclaim_frees_capacity_for_next_write`][t-reclaim] | GC reclaim lowers usage so the next ingest fits. | unaudited |
| [`payload_limit_is_inclusive_at_the_artifact_cap`][t-payload] | 64 MiB is accepted; 64 MiB + 1 is refused with no reservation or temp. | unaudited |
| [`ingest_route_accepts_a_payload_at_the_artifact_cap`][t-route-cap] | The daemon route at and over `MAX_PAYLOAD_BYTES`. | unaudited |
| [`orphan_mtime_grace_and_budget_facts_are_reconciled_from_objects`][t-orphan] | Usage counts objects written while no store is open; `warn` at 80 percent. | unaudited |
| [`facts_read_the_count_and_abandon_a_fallback_walk_once_cancelled`][t-cancel] | Facts read a held count without polling cancellation; with no count the walk polls before every entry. | unaudited |
| [`ingestion_and_reclaim_keep_the_count_without_walking_the_object_tree`][t-no-walk] | Ingests, refusals, facts, and the ingest after a reclaim take no walk; a clean open takes one and maintenance one. | unaudited |
| [`deduplicated_bytes_add_zero_at_exactly_the_cap`][t-usage-dedup] | A present digest is admitted at the cap and adds zero. | unaudited |
| [`a_refused_ingest_leaves_no_reservation_and_no_object`][t-usage-refused] | A `Capacity` refusal leaves no reservation row and no object. | unaudited |
| [`failed_reference_cleanup_subtracts_the_bytes_it_published`][t-usage-cleanup] | The `-cleanup` marker: the walk drops between `AfterPublish` and return, and usage equals the walk. | unaudited |
| [`an_unrecovered_publish_counts_until_startup_recovery_removes_it`][t-usage-recovery] | An orphan publish counts against the cap; the `-recovery` marker fires at reopen and admission stays open. | unaudited |
| [`reclaim_purge_and_a_retried_unlink_subtract_the_bytes_they_remove`][t-usage-paths] | The `-reclaim`, `-purge`, and `-retry` markers, with usage equal to the walk after each path and after a failed unlink. | unaudited |
| [`bytes_added_outside_the_store_fail_the_next_admission_closed`][t-usage-added] | A stray file under `objects` makes maintenance latch; the next ingest is `IngestionFailClosed`; a reopen re-seeds. | unaudited |
| [`bytes_removed_outside_the_store_fail_the_next_admission_closed`][t-usage-removed] | An object removed outside the store makes maintenance latch; the next ingest is `IngestionFailClosed`. | unaudited |
| [`a_batch_counts_each_distinct_payload_once_and_a_refused_batch_subtracts_it`][t-usage-batch] | A batch with a duplicate adds each distinct payload once on a non-empty store; a refused batch nets zero. | unaudited |
| [`a_removal_larger_than_the_count_fails_the_next_admission_closed`][t-usage-underflow] | An object grown outside the store underflows the count at purge; usage equals the walk and the next ingest is `IngestionFailClosed`. | unaudited |
| [`an_object_grown_outside_the_store_and_purged_latches_at_the_next_pass`][t-usage-grown] | An object grown outside the store and purged leaves the count below the walk with admission open on the count; the next maintenance pass replaces the count with the walk and the next ingest is `IngestionFailClosed`. | unaudited |
| [`a_restore_reconciles_the_count_it_held_and_keeps_admission_open`][t-usage-restore] | Restore recovery reconciles once against the held count; usage equals the walk and admission stays open. | unaudited |
| [`a_walk_counts_only_regular_files_at_both_levels`][t-usage-file-set] | The fallback walk and the census at open both count a top-level file and a shard object and skip symlinks and nested directories. | unaudited |
| [`the_open_census_sums_every_shard_when_shards_outnumber_its_workers`][t-usage-census] | With 256 shards and up to 64 census workers, the census at open, a maintenance reconciliation, and the fallback walk each equal the independent sum; open takes one walk. | unaudited |
| [`a_reconciliation_walks_without_the_writer_and_skips_a_count_that_moved_under_it`][t-usage-raced] | The writer lock is free after the maintenance walk returns; an ingest and a purge landed there leave usage equal to the walk and admission open, and the next pass still latches on a stray file. | unaudited |
| [`drift_latches_once_raced_reconciliations_reach_their_bound`][t-usage-raced-bound] | With a stray file under `objects`, three maintenance passes each raced by an ingest leave admission open; the fourth holds the writer across its walk and the next ingest is `IngestionFailClosed`. | unaudited |
| [`an_admission_walk_short_of_descriptors_counts_the_tree_one_shard_at_a_time`][t-usage-descriptors] | With 128 shards and the soft descriptor limit eight above the descriptors in use, an admission with no count held walks the tree and admits; the walk becomes the count. | unaudited |
| [`a_census_settled_during_an_older_walk_is_kept`][t-usage-settled-order] | A second maintenance pass that walks, settles, and latches between the first pass's walk and comparison keeps its total; usage equals the walk and the next ingest is `IngestionFailClosed`. | unaudited |
| [`a_store_opens_while_its_census_shares_a_small_descriptor_table`][t-usage-open-descriptors] | With 128 shards and the soft descriptor limit twelve above the descriptors in use, the store opens and the census becomes the count. | unaudited |
| [`a_reconciliation_walk_that_fails_leaves_admission_on_the_held_count`][t-usage-failed-walk] | A maintenance walk that hits an unreadable directory keeps the count and admission; with no count held the same failure refuses with `IngestionFailClosed`. | unaudited |
| [`an_open_whose_census_fails_admits_once_a_later_walk_succeeds`][t-usage-failed-census] | A census at open that hits an unreadable directory latches nothing; the first ingest after the directory is readable walks, admits, and matches the walk. | unaudited |
| [`assert_semantic_oracle`][t-oracle] | `artifact_budget_facts().usage_bytes` equals an independent scan after every fault. | unaudited |
| [`recover_twice`][t-recover-twice] | A second recovery changes nothing. | unaudited |
| [`return_value_fault_table_latches_eio_and_never_publishes_a_reference`][t-faults] | Six ingest fault points. | unaudited |
| [`purge_and_gc_fault_table_preserves_pending_work_and_converges`][t-gcfaults] | A purge unlink fault and three GC fault points. | unaudited |
| [`crash_windows_recover_idempotently_and_match_no_crash_execution`][t-crash] | SIGKILL children at reservation, ingest, and purge barriers. | unaudited |
| [`startup_retires_a_live_reservation_whose_bytes_are_already_gone`][t-gone] | Recovery deletes a reservation with no bytes. | unaudited |

None found: a daemon caller of `delete_artifact`, so the purge decrement
runs only in kernel tests and benches (the daemon's memory-reviewer sweep
calls `run_staging_maintenance`, so GC reclaim and the maintenance
reconciliation run in production); a test that the health sampler's
lock-free count read and `check_budget`'s locked read agree under
concurrent ingest; a restore that finds drift; a durable unlink whose
directory sync fails, which leaves the count unknown; a census at open whose
workers hold the descriptors the database open needs, which the open test
did not produce.

## Wildcard and cross-cutting

| Check | Source condition or assertion | Status |
| --- | --- | --- |
| [`ci.yml` benches in test mode][ci-bench] | Every bench target runs once; no comparison, no threshold. | unaudited |
| [`evidence.rs`][evidence] manifest rules | Host-runtime arm records carry schema, workload, build, host, and arm ids. | unaudited |
| [`pass_timing_line_is_parseable_for_an_empty_session`][t-line] | The timing line's key set and `key=value` shape. | unaudited |
| [`timings_are_present_and_old_responses_deserialize_without_them`][t-timings] | Absent `timings` deserializes to the default. | unaudited |
| [`emits discriminating pass and stage logs from ordinary Rust transforms`][t244] | The plugin logs `rust module stages:` from response timings. | unaudited |
| [`cached_counts_match_the_tokenizer`][t-tc-match] | The cached count equals the tokenizer count on hit and miss for four inputs. | unaudited |
| [`digest_keyed_hits_skip_retokenization`][t-tc-hits] (historical) | The second lookup is a hit, not a miss. | unaudited |
| [`insert_current_rotates_at_capacity`][t-tc-rotate] | `current` never exceeds `GENERATION_CAP`. | unaudited |
| [`stats_partition_calls_into_hits_misses_and_bypassed`][t-tc-stats] | `calls == hits + misses + bypassed`. | unaudited |
| [`kind_prefixed_and_raw_content_keys_do_not_alias`][t-tc-alias] | The tail-hygiene and raw key domains are disjoint. | unaudited |
| [`production_transform_module_has_no_global_estimator_bypass`][t-bypass] | No direct tokenizer path in production `transform.rs`, including imports, SOFT, serialization, tag minting, and nudge derivation. This lexical scan does not cover the transitive handler call graph. | unaudited |
| [`soft_pressure_classification_matches_frozen_thresholds`][soft-threshold-check] | Forty-eight real SOFT evaluations match a frozen direct-tokenizer predicate; spies observe exact texts and three independent witnesses cross both pressure boundaries and neither. | unaudited |
| [`soft_pressure_absence_and_placeholder_preserve_estimator_gates`][soft-gates-check] | Missing m0 and placeholder m1 skip only their own measurement; cached counts preserve reference classification, and two warm inputs hit the cache. | unaudited |
| [`mature_tag_mint_filter_preserves_rows_and_tokenizes_only_new_sources`][tag-accounting-check] | Only new tags count; stored nudge rows do not recount; derived nudge counts match stored counts; an entirely tagged projection does no work. | unaudited |
| [`serialized_output_cache_reuses_steady_state_and_matches_fresh_bytes`][serialization-gate-check] | Fresh serialization and cached replay produce equal bytes without estimating tokens. | unaudited |
| [`preselection_never_drops_a_rule_whose_pattern_matches`][t-preselect] | A matching rule is always preselected (16 inputs). | unaudited |
| [`provider_canaries_return_stable_rule_ids_and_value_spans`][t-canaries] | Canary inputs yield stable rule ids and spans. | unaudited |
| [`minimal_fixture_is_truthful_and_executable`][t-qual] | A one-case qualification fixture with `authority_qualified: false`. | unaudited |
| [`evaluator_constants_are_pinned`][t-pinned] | Evaluator tables and constants digest are pinned. | unaudited |
| [`windows_start_on_line_boundaries_and_overlap_when_lines_are_short`][t-windows] | Redaction window placement and overlap. | unaudited |
| [`scanner_is_the_only_redaction_path`][t-only-path] | No redaction path bypasses the scanner. | unaudited |
| [`chunk_fingerprint_uses_id_kind_and_byte_length`][t-chunk-fp] | The SHA-256 hex digest of the length-only `id:kind:len` join (a literal before `bdf564e3a`), empty input, explicit UTF-8 lengths distinct from UTF-16 units, unescaped delimiters, and a 64-character digest for 10,000 long-id items. | unaudited |
| [`history_summarizer_boundary_construction_matches_owned_reference`][t-boundary-construction] | Owned boundary reference versus borrowed IDs/shared bytes; length-only snapshots versus copied strings; exact frozen transcript, prompt, and raw-message bytes; empty, non-ASCII, tool, system, synthetic, excluded-tail, and oversized inputs. Unflagged reserved synthetic messages with no projected identity preserve the no-fire result. A matching frozen-size entry and pending drop check exact percentages against the owned reference, an independent formula, and a no-entry control. | unaudited |
| [`unflagged_synthetic_delta_prepares_history_summarizer_and_native_output`][t-firing-capture] | Scripted producer captures actual handler prompts on cached-prefix and reconstructed-prefix lanes. Full prompts compare across lanes and their SHA-256 values are pinned to the construction baseline. | unaudited |
| [`optimized_matches_frozen_reference_at_production_windows`][diff-prod] | Truncation bytes equal the frozen reference at production windows (24 cases, budget 1..32_001). | unaudited |
| [`exact_token_budget_returns_original_input`][diff-exact] | Input at budget returns unchanged. | unaudited |
| [`optimized_matches_frozen_reference`][diff-small] | Small-window byte equality. | unaudited |
| [`history_summarizer_chunk_golden_fixture_matches_builder`][t-golden] | Chunk output and every truncation case from `testdata/history_summarizer-chunk-golden.json`; each truncation input must exceed its budget before exact output comparison. | unaudited |
| [`truncation_uses_marker_and_keeps_multibyte_boundaries`][t-marker] | Marker suffix, budget, scalar-boundary prefix. | unaudited |
| [`the_field_jumping_search_matches_the_frozen_minute_stepper`][t-cron-prop] | Property test: random expressions, twelve zones, `after_ms` in 1800..2100, caps up to 14 days; the search equals the frozen stepper. | unaudited |
| [`a_zone_without_an_hour_between_changes_is_searched_minute_by_minute`][t-cron-unbounded] | A 30-minute daylight window: the `Unbounded` claim equals the stepper and an overclaimed `HourApart` misses the match. | unaudited |
| [`a_minute_by_minute_search_matches_the_stepper_on_both_sides_of_the_epoch`][t-cron-epoch] | An `Unbounded` zone with a seconds-bearing 30-minute daylight window, searched from 1900, late 1969, and 2026; each result equals the frozen stepper. | unaudited |
| [`a_jump_across_a_shift_resumes_at_the_first_shifted_minute`][t-cron-shift] | A shift landing civil time past a jump's target: the bisected minute finds the match, and Lord Howe's half-hour shift equals the stepper. | unaudited |
| [`a_spring_forward_gap_skips_the_day_and_a_fall_back_overlap_fires_the_earlier_instant`][t-cron-dst] | New York spring gap and both fall-back instants, Lord Howe and Kathmandu offsets, and Apia's skipped day, each equal to the frozen stepper. | unaudited |
| [`calendar_impossible_expressions_return_none_at_the_search_cap`][t-cron-cap] | `0 0 30 2 *` and `0 0 31 4,6,9,11 *` return `None` at the full cap; February 29 is found; a cap one minute short returns `None`. | unaudited |
| [`the_jump_matches_the_stepper_across_every_transition_of_a_zone_year`][t-cron-sweep] | Starts from 30 hours before to 2 hours after every offset change of 1900, 1916, 1937, and 2026 in twelve zones, with day-of-week expressions that jump to midnight across transitions. | unaudited |
| [`the_jump_matches_the_stepper_at_the_edges_of_the_representable_range`][t-cron-edge] | Chrono's minimum and maximum instants and the `i64` extremes. | unaudited |
| [`every_lookup_of_the_search_falls_within_its_cap`][t-cron-lookups] | A recording `HourApart` zone: every offset lookup of a search is an epoch minute after `after_ms` and at or before the cap, including skips past the cap, a cap off the minute, and a fall-back that places the match before a probe. | unaudited |
| [`star_prefixed_day_fields_are_unrestricted_like_vixie_cron`][t-vixie] | Vixie `*`-prefix semantics. | unaudited |
| [`the_byte_parser_accepts_exactly_what_the_str_parser_accepts`][t-cron-parser] | Property test: random byte soups with ASCII and Unicode whitespace, overflowing numbers, and stray separators, plus random five-field expressions; `parse_cron` masks equal a frozen copy of the `&str` parser. | unaudited |
| [`the_month_scan_finds_the_date_a_day_by_day_scan_finds`][t-cron-month] | Property test: random day-of-month, month, and day-of-week fields from year -410 to 3285 with spans up to 3,000 days; the month-at-a-time scan equals a day-by-day scan. | unaudited |
| [`the_jitter_hashes_the_formatted_note_seed`][t-cron-jitter] | Property test: any `i64` note id and optional Unicode hash; the stack-built seed hash equals the hash of the formatted `"{note_id}:{hash}"`. `the_jitter_seed_spells_extreme_note_ids` pins `i64::MIN`, `-1`, `0`, and `i64::MAX`. | unaudited |
| [`next_occurrence_survives_extreme_instants`][t-extreme] | `None` at `i64` extremes. | unaudited |
| [`conditional_note_evaluation_golden_matches_production_behaviour`][t-golden-cron] | Reduction and due-time golden with a fixture timezone. | unaudited |
| [`a_tick_evaluates_the_configured_cron_schedule_of_a_module_project`][t-sched-marker] | The `cron-schedule-is-evaluated-for-a-configured-project` marker: a tick leaves a `next_due` entry with the schedule and a finite instant. | unaudited |
| [`a_task_runs_only_once_its_cron_instant_has_passed`][t-sched-cron] | A `*/15 * * * *` project runs at its instant and not before; the same instant does not run twice. | unaudited |
| [`the_merged_memo_observes_every_tier_and_override_change_by_the_next_load`][t-memo-change] | An unchanged load is served from the memo; a project-tier edit, a user-tier edit, a removed tier, and an override rewrite with its mtime restored each start from a populated memo and reach the next load. | unaudited |
| [`the_merged_memo_reemits_warnings_and_keeps_project_raise_only_rules`][t-memo-raise] | Alternating a hostile and a quiet project root on one cache keeps each root's merge, refuses the hostile tier's raise-only and user-only keys, and repeats the per-key warnings on a memo hit. | unaudited |
| [`a_rejected_user_tier_serves_its_admitted_fallback_from_the_memo`][t-memo-fallback] | A rejected user tier memoizes its admitted fallback and `Unresolved` admission; the hit returns the same merge and warnings. | unaudited |
| [`unread_sources_and_oversized_merges_are_never_memoized`][t-memo-unread] | An unreadable guidance override, a 90,000-model user tier above the retained bound, and 200,000 repeated models whose deduplicated chain keeps that capacity leave the memo empty and serve the same merge. | unaudited |
| [`a_tier_whose_entry_is_a_final_symlink_is_never_memoized`][t-memo-symlink] | A dangling project-tier link is not memoized, so creating its target makes the next load warn and stay `Unresolved`. | unaudited |
| [`a_model_ttl_map_is_charged_its_node_share`][t-memo-map] | A 30,000-entry `cache_ttl` map within the tier limit, whose B-tree nodes carry it past the retained bound, leaves the memo empty. | unaudited |
| [`a_project_tier_relinked_to_a_target_with_its_cached_mtime_is_never_memoized`][t-memo-relink] | A project tier renamed and replaced by a link to it makes the next load `Unresolved` and is never memoized; an edit of the target changes neither. | unaudited |
| [`a_user_file_behind_a_link_is_read_and_memoized_by_the_file_it_names`][t-memo-user-link] | A user file behind a link is read and memoized by the stamp of the file that the link names, so an edit behind the link and a link to another file each reach the next load; a link to nothing is a missing file. | unaudited |
| [`a_settled_source_with_a_future_mtime_is_memoized`][t-memo-future] | A tier whose mtime is a day ahead is memoized once its ctime has settled. | unaudited |
| [`a_source_exchanged_between_its_stamp_and_its_read_is_never_memoized`][t-memo-exchange] | A user tier whose directory is exchanged between the pre-read stamp and the read serves the file read and is never memoized, so swapping the directories back serves the original on the next load. | unaudited |
| [`mtime_cache_reuses_unchanged_reads_and_invalidates_on_mtime_change`][t-mtime] | A same mtime hides an edit; a new mtime reloads. | unaudited |
| [`project_threshold_may_only_raise`][t-raise] | The `ProjectRaiseOnly` threshold. | unaudited |
| [`project_tier_may_only_turn_memory_and_auto_promote_off`][t-gate] | A project tier turns memory and automatic promotion off and never on. | unaudited |
| [`hostile_project_tier_cannot_change_privileged_values_and_warns_per_key`][t-hostile] | Privileged keys are ignored with a per-key warning. | unaudited |
| [`a_handler_panic_maps_to_one_redacted_internal_error`][t-panic-internal] | A handler panic on the runtime worker settles as one `internal_error` terminal. | unaudited |
| [`handler_panic_payload_is_redacted_from_process_stderr`][t-panic-stderr] | In a child process, stderr carries the fixed redacted diagnostic, not the handler payload, and an unrelated panic still reaches the prior hook. | unaudited |
| [`panic_redaction_subprocess_child`][t-panic-child] | The child role: installs a prior hook, drives a panicking handler, asserts `internal_error`. | unaudited |

The following quiet-area inventory retains its discovery scope. The dated
transform-unit section above supplies the new abort and transform-panic checks;
it does not close the kernel-route gap.

None found: a daemon benchmark that records build, host, and workload
identity; any bench reaching `Handler::handle` or a production-sized steady
session; a check that `DECLARED_RETAINED_RESIDENT_BYTES` includes every
cache; token-cache lock contention evidence; a bounded-scan versus
whole-input differential for the secret scanner; a DST or
unsatisfiable-expression case for the cron stepper; any test that aborts between
commit and bookkeeping and inspects the next pass; any test in
`crates/daemon/tests/` or in `kernel_routes` that panics inside a
`kernel_routes::blocking` closure or any other `spawn_blocking` worker and
reads the process's stderr or the request's terminal (the three redaction
tests above panic on the runtime worker inside the guard).

Suspiciously quiet: the shm bench manifest declares probes the binary cannot
run and the transport bench's record labels itself `BLOCKED`, yet nothing
fails; the scanner's qualification fixture has one case and declares itself
tooling only; the two production-sized timing fixtures are `#[ignore]` and
print to stderr, so no CI job observes their numbers.

## Audit handoff

All tests go to `/testing:invariant-test-review` before an adequacy verdict.
Production guards go to
`/low-level-systems:defensive-assertions-and-invariant-guards`. Empty
categories above mean no check was identified in the stated inspected scope,
not a claim that no related check exists anywhere in the repository.

[fixture]: ../../../../crates/daemon/tests/direct_host.rs#L285-L290
[t-cap]: ../../../../crates/daemon/src/lib.rs#request_byte_cap_widens_for_transform_class_only
[t-dispatch]: ../../../../crates/daemon/src/lib.rs#dispatch_routes_each_envelope_class_to_a_distinct_arm
[t-shape]: ../../../../crates/daemon/src/lib.rs#management_drop_alias_routes_are_rejected
[t-shape2]: ../../../../crates/daemon/src/lib.rs#indexing_embedding_git_and_mural_are_unreachable_from_every_route_shape
[t-envelope]: ../../../../crates/daemon/src/transform.rs#L16431
[t-probe]: ../../../../crates/daemon/src/lib.rs#entry_probe_reads_the_route_and_the_page_envelope_as_dispatch_does
[t-scan-named]: ../../../../crates/daemon/src/lib.rs#entry_scan_answers_as_the_reference_reads_or_not_at_all
[t-scan-prop]: ../../../../crates/daemon/src/lib.rs#entry_scan_matches_the_reference_reads
[t-scan-grammar]: ../../../../crates/daemon/src/lib.rs#entry_scan_answers_every_body_in_its_grammar
[t-scan-corpora]: ../../../../crates/daemon/src/lib.rs#the_entry_scan_reproduces_the_reference_entry_on_the_corpora
[t-scan-swar]: ../../../../crates/daemon/src/ingress_scan.rs#L364
[t-witness]: ../../../../crates/daemon/src/lib.rs#tree_parse_witness_refuses_what_the_tree_refuses
[t-token]: ../../../../crates/daemon/src/lib.rs#raw_value_token_matches_serde_json
[t-decode-diff]: ../../../../crates/daemon/src/lib.rs#direct_and_tree_transform_decodes_agree_on_the_corpus
[t-entry-diff]: ../../../../crates/daemon/src/lib.rs#unpaged_transform_bodies_reach_the_same_outcome_through_both_entry_paths
[t-peak]: ../../../../crates/daemon/tests/parse_charge_covers_typed_decode.rs#L108
[t-peak-escaped]: ../../../../crates/daemon/tests/parse_charge_covers_typed_decode.rs#L184
[t-probe-pool]: ../../../../crates/daemon/tests/parse_charge_covers_typed_decode.rs#L353
[t-prefix]: ../../../../crates/daemon/tests/parse_charge_covers_typed_decode.rs#L327
[t-held]: ../../../../crates/daemon/tests/parse_charge_covers_typed_decode.rs#L262
[t-restart-scratch]: ../../../../crates/daemon/src/lib.rs#a_restarted_tree_decode_keeps_the_admission_unescape_charge
[t-cap-alloc]: ../../../../crates/daemon/tests/parse_charge_covers_typed_decode.rs#L207
[t-observed]: ../../../../crates/daemon/src/lib.rs#request_observed_to_handler_ends_before_the_typed_decode
[t-footprint]: ../../../../crates/daemon/src/lib.rs#decode_footprint_counts_values_and_retained_string_copies
[t-meter]: ../../../../crates/daemon/src/lib.rs#metered_decode_charges_incrementally_and_refuses_above_capacity
[t-small]: ../../../../crates/daemon/src/lib.rs#a_small_body_holds_no_more_than_twice_its_footprint
[t-acquire]: ../../../../crates/daemon/src/lib.rs#a_nearly_drained_pool_is_charged_in_a_bounded_number_of_acquisitions
[t-count]: ../../../../crates/daemon/src/metered_decode.rs#L1098
[t-footprint-oracle]: ../../../../crates/daemon/src/metered_decode.rs#L1129
[t-floor]: ../../../../crates/daemon/src/metered_decode.rs#L1151
[t-floor-corpus]: ../../../../crates/daemon/src/lib.rs#footprint_floor_never_exceeds_the_decoded_footprint
[t-doomed]: ../../../../crates/daemon/src/lib.rs#a_doomed_body_is_refused_without_touching_the_pool
[t-drain]: ../../../../crates/daemon/src/lib.rs#a_drained_pool_refuses_a_fitting_body_as_transient_and_records_the_shortfall
[t-effect]: ../../../../crates/daemon/src/lib.rs#a_refused_decode_has_no_dispatch_side_effect
[t-lanes]: ../../../../crates/daemon/src/lib.rs#both_lanes_charge_the_same_footprint_and_refuse_the_same_bodies
[t-direct-ring]: ../../../../crates/daemon/tests/direct_host.rs#L437
[t-meta]: ../../../../crates/daemon/src/transform_meta_bound.rs#L130-L139
[t-meta-flat]: ../../../../crates/daemon/src/transform_meta_bound.rs#L141-L171
[directhost]: ../../../../crates/daemon/tests/direct_host.rs#L49
[t-prep]: https://github.com/ahrav/eidnara/blob/9132344/crates/daemon/tests/prepared_output.rs#L104
[t-budget]: ../../../../crates/host-runtime/src/wire.rs#L839
[t-budget-charge]: ../../../../crates/host-runtime/src/wire.rs#L863
[t-pools]: ../../../../crates/host-runtime/src/config.rs#L484

[gate-prefix]: https://github.com/ahrav/eidnara/blob/704568ec/crates/daemon/src/transform.rs#L2250
[assert-prefix]: https://github.com/ahrav/eidnara/blob/704568ec/crates/daemon/src/transform.rs#L2265
[t-inc]: https://github.com/ahrav/eidnara/blob/704568ec/crates/daemon/src/wire.rs#L1504
[t-synthetic-status]: https://github.com/ahrav/eidnara/blob/704568ec/crates/daemon/src/wire.rs#L1844
[t-compaction-cache]: https://github.com/ahrav/eidnara/blob/704568ec/crates/daemon/src/lib.rs#L43823
[t-reattach]: https://github.com/ahrav/eidnara/blob/704568ec/crates/daemon/src/wire.rs#L1691
[shell-sharing]: https://github.com/ahrav/eidnara/blob/704568ec/crates/daemon/src/wire.rs#L1777
[shell-decode]: ../../../../crates/daemon/src/wire.rs#L1125
[shell-charge]: https://github.com/ahrav/eidnara/blob/704568ec/crates/daemon/src/wire.rs#L946
[t-projdiff]: https://github.com/ahrav/eidnara/blob/704568ec/crates/daemon/src/lib.rs#L28101
[t-astro]: https://github.com/ahrav/eidnara/blob/704568ec/crates/daemon/src/lib.rs#L26821
[t-pending]: ../../../../crates/daemon/src/transform.rs#L19368
[t-collapsed]: ../../../../crates/daemon/src/transform.rs#L27919
[synthetic-reference]: ../../../../crates/daemon/src/transform.rs#L27670
[synthetic-delta-parity]: https://github.com/ahrav/eidnara/blob/ea552f4a12/crates/daemon/src/lib.rs#L27945
[synthetic-lineage-rebase]: ../../../../crates/daemon/src/transform.rs#L28937
[synthetic-overlay-guard]: ../../../../crates/daemon/src/transform.rs#L27850
[synthetic-delta-witness]: https://github.com/ahrav/eidnara/blob/ea552f4a12/crates/daemon/src/lib.rs#L27697
[t-parked]: ../../../../crates/daemon/src/transform.rs#L13967
[served-shells]: ../../../../crates/daemon/src/transform.rs#L13688
[served-corpus]: ../../../../crates/daemon/src/transform.rs#L13734
[served-fallback]: ../../../../crates/daemon/src/transform.rs#L13771
[served-once]: ../../../../crates/daemon/src/served_json.rs#L171
[served-key-order]: ../../../../crates/daemon/src/served_json.rs#L218
[served-allocations]: ../../../../crates/daemon/tests/served_json_shell_allocations.rs#L38
[served-source]: ../../../../crates/daemon/src/transform.rs#L13916
[t-fpids]: ../../../../crates/daemon/src/transform.rs#L13579
[t-segments]: ../../../../crates/daemon/tests/prepared_output.rs#L33
[t-native-inc]: https://github.com/ahrav/eidnara/blob/ea552f4a12/crates/daemon/src/lib.rs#L25717
[t-native-ingress]: https://github.com/ahrav/eidnara/blob/ea552f4a12/crates/daemon/src/lib.rs#L25985
[t-native-charge-floor]: https://github.com/ahrav/eidnara/blob/ea552f4a12/crates/daemon/src/lib.rs#L26101
[t-native-reject]: https://github.com/ahrav/eidnara/blob/ea552f4a12/crates/daemon/src/lib.rs#L26864
[t-vacuity]: https://github.com/ahrav/eidnara/blob/5b12cb5e/crates/daemon/src/lib.rs#L25009
[t-dup]: https://github.com/ahrav/eidnara/blob/5b12cb5e/crates/daemon/src/lib.rs#L25116
[t-native-store]: https://github.com/ahrav/eidnara/blob/5b12cb5e/crates/daemon/src/lib.rs#L25250
[t-native-pingpong]: https://github.com/ahrav/eidnara/blob/5b12cb5e/crates/daemon/src/lib.rs#L25355
[t-native-previous]: https://github.com/ahrav/eidnara/blob/5b12cb5e/crates/daemon/src/lib.rs#L25404
[t-sidecar]: ../../../../crates/daemon/src/codec/opencode.rs#L2083
[t-tagcold]: ../../../../crates/daemon/src/transform.rs#L22477
[t-poison]: ../../../../crates/daemon/src/transform.rs#L22613
[t-interleave]: ../../../../crates/daemon/src/transform.rs#L22648
[t-tag-sharing]: ../../../../crates/daemon/src/transform.rs#L22695
[t-tag-rollback]: ../../../../crates/daemon/src/transform.rs#L22732
[t-tag-charge]: ../../../../crates/daemon/src/transform.rs#L11877
[t-tag-refusal]: ../../../../crates/daemon/src/transform.rs#L11840
[t-tag-bootstrap]: ../../../../crates/daemon/src/transform.rs#L21678
[t-tag-protection]: ../../../../crates/daemon/src/transform.rs#L23579
[t-hyg-cold]: ../../../../crates/daemon/src/tail_hygiene.rs#L1148
[t-hyg-golden]: ../../../../crates/daemon/src/tail_hygiene.rs#L2290
[t-hyg-iterator]: ../../../../crates/daemon/src/tail_hygiene.rs#L2386
[t-hyg-key]: ../../../../crates/daemon/src/tail_hygiene.rs#L1217
[t-hyg-domains]: ../../../../crates/daemon/src/tail_hygiene.rs#L1265
[t-hyg-invalidates]: ../../../../crates/daemon/src/tail_hygiene.rs#L1366
[t-hyg-bounds]: ../../../../crates/daemon/src/tail_hygiene.rs#L1506
[t-hyg-prefix]: ../../../../crates/daemon/src/tail_hygiene.rs#L1638
[t-hyg-payload]: ../../../../crates/daemon/src/tail_hygiene.rs#L1696
[t-hyg-table]: ../../../../crates/daemon/src/tail_hygiene.rs#L1766
[t-hyg-poison]: ../../../../crates/daemon/src/tail_hygiene.rs#L1855
[t-hyg-overlap]: ../../../../crates/daemon/src/tail_hygiene.rs#L1905
[t-hyg-pool-bound]: ../../../../crates/daemon/src/tail_hygiene.rs#L1970
[t-hyg-status]: ../../../../crates/daemon/src/lib.rs#module_status_memory_metrics_match_budget_accounting_and_falsy_semantics
[t-hyg-production]: ../../../../crates/daemon/src/transform.rs#L22546
[hyg-bench-input]: ../../../../crates/daemon/benches/hot_path.rs#L83-L97
[hyg-bench-loop]: ../../../../crates/daemon/benches/hot_path.rs#L161-L199
[t-seldiff]: ../../../../crates/daemon/tests/selection_differential.rs#L1-L5

[hook]: ../../../../crates/daemon/src/lib.rs#first_transform
[no-fire-doc]: ../../../../crates/daemon/src/lib.rs#record_no_fire
[t-no-fire]: ../../../../crates/daemon/src/lib.rs#no_fire_reason_is_durable_change_gated_and_cleared_by_fire
[t-emergency]: ../../../../crates/daemon/src/lib.rs#handler_emergency_refolds_when_active_run_publishes_before_live_wait_capture
[t-cas]: https://github.com/ahrav/eidnara/blob/ea552f4a12/crates/daemon/src/lib.rs#L27493
[t-snap-resist]: ../../../../crates/memory-store/src/lib.rs#L18554
[t-snap-keeps]: ../../../../crates/memory-store/src/lib.rs#L18608
[t-cas-empty]: ../../../../crates/memory-store/src/lib.rs#L18677
[t-counter]: ../../../../crates/daemon/tests/boundary_counter_durability.rs#L12
[t-success]: ../../../../crates/daemon/src/lib.rs#transform_success_records_received_and_completed_trace
[t-repeat]: ../../../../crates/daemon/src/lib.rs#repeated_rejects_increment_trace_and_overwrite_last_error
[t-frozen]: ../../../../crates/daemon/src/lib.rs#sequential_failing_passes_trace_every_reject_while_cache_state_stays_frozen
[t-status]: ../../../../crates/daemon/src/lib.rs#status_and_health_surface_pass_trace_for_rejected_sessions
[t-divergence]: ../../../../crates/daemon/src/lib.rs#status_distinguishes_current_and_historical_divergence
[t-upserts]: ../../../../crates/memory-store/src/lib.rs#L19568
[t-sched]: ../../../../crates/daemon/src/transform.rs#L13523
[t-secret]: ../../../../crates/memory-store/src/lib.rs#L16559
[t-restart]: ../../../../crates/memory-store/src/lib.rs#L21058
[t-faults-sc]: ../../../../crates/memory-store/src/lib.rs#L20682
[t-status-sc]: ../../../../crates/daemon/src/lib.rs#status_diagnostics_surface_pending_history_summarizer_side_channel_failure
[t-publish-cas]: ../../../../crates/memory-store/src/lib.rs#L21176
[t-truncate]: ../../../../crates/memory-store/src/lib.rs#L22638
[t-dup-json]: ../../../../crates/memory-store/src/lib.rs#L16295
[t-keydir]: ../../../../crates/memory-store/src/lib.rs#L16212
[t-container]: ../../../../crates/memory-store/src/lib.rs#L16312
[t-preserved]: ../../../../crates/memory-store/src/lib.rs#L16349
[t-cache-redact]: ../../../../crates/memory-store/tests/production_redaction.rs#L728
[t-identity-tx]: ../../../../crates/memory-store/src/lib.rs#L16492
[t-sync]: ../../../../crates/storage/src/lib.rs#L4513

[tpaged]: ../../../../packages/opencode-plugin/src/hooks/context/rust-mode-transform.test.ts#L864
[t244]: ../../../../packages/opencode-plugin/src/hooks/context/rust-mode-transform.test.ts#L249
[tinplace]: ../../../../packages/opencode-plugin/src/hooks/context/rust-mode-transform.test.ts#L1449
[tavaildb]: ../../../../packages/opencode-plugin/src/hooks/context/eidnara-reduce-availability.test.ts#L29-L125
[tmidturn]: ../../../../packages/opencode-plugin/src/hooks/context/read-session-db.test.ts#L57-L892
[tismidturn]: ../../../../packages/opencode-plugin/src/hooks/context/read-session-db.test.ts#L1138-L1169
[tdbpath]: https://github.com/ahrav/eidnara/blob/9132344/packages/opencode-plugin/src/hooks/context/read-session-db.test.ts#L953-L1021
[session-db-cache]: ../../../../packages/opencode-plugin/src/hooks/context/__tests__/session-db-cache-contract.ts#L1-L392
[session-db-hook]: https://github.com/ahrav/eidnara/blob/fe1d267b5e2dd254631d27c2cb3535c71082582a/packages/opencode-plugin/src/hooks/context/rust-mode-transform.test.ts#L1616-L1670
[tordinal]: ../../../../packages/opencode-plugin/src/hooks/context/read-session-raw.test.ts#L173
[tsqlite]: ../../../../packages/opencode-plugin/src/shared/sqlite.test.ts#L279
[tbind]: ../../../../packages/opencode-plugin/src/shared/sqlite-bind-style.test.ts#L32
[t1308]: ../../../../packages/opencode-plugin/src/hooks/context/module-wire.test.ts#L1310
[t1371]: ../../../../packages/opencode-plugin/src/hooks/context/module-wire.test.ts#L1373
[t1391]: ../../../../packages/opencode-plugin/src/hooks/context/module-wire.test.ts#L1393
[t181]: ../../../../packages/opencode-plugin/src/shared/host-client/frame-channel.test.ts#L181
[t358]: https://github.com/ahrav/eidnara/blob/913234433ae36a80a6e22c6aac14c7f9aab74386/packages/opencode-plugin/src/shared/logger.test.ts#L358
[t381]: https://github.com/ahrav/eidnara/blob/913234433ae36a80a6e22c6aac14c7f9aab74386/packages/opencode-plugin/src/shared/logger.test.ts#L381
[t342]: https://github.com/ahrav/eidnara/blob/913234433ae36a80a6e22c6aac14c7f9aab74386/packages/opencode-plugin/src/shared/logger.test.ts#L342
[t408]: https://github.com/ahrav/eidnara/blob/913234433ae36a80a6e22c6aac14c7f9aab74386/packages/opencode-plugin/src/shared/logger.test.ts#L408
[log-level-checks]: ../../../../packages/opencode-plugin/src/shared/logger.test.ts#L377
[log-flush-checks]: ../../../../packages/opencode-plugin/src/shared/logger.test.ts#L492
[log-hardening-checks]: ../../../../packages/opencode-plugin/src/shared/logger.test.ts#L607
[log-hook-checks]: ../../../../packages/opencode-plugin/src/shared/logger.test.ts#L519
[tevent]: ../../../../packages/opencode-plugin/src/hooks/context/event-handler.test.ts#L272

[t-limits]: ../../../../crates/host-runtime/src/ring_transport.rs#L1820
[t-batch]: ../../../../crates/shm-transport/src/backend/ring.rs#L4019
[t-abort]: ../../../../crates/shm-transport/src/backend/ring.rs#L3668
[t-reuse]: ../../../../crates/shm-transport/src/backend/ring.rs#L4076
[t-subpage]: ../../../../crates/shm-transport/src/backend/ring.rs#L4094
[t-trim-order]: ../../../../crates/shm-transport/src/backend/ring.rs#L3320
[t-trim-res]: ../../../../crates/shm-transport/src/backend/ring.rs#L4139
[t-punchfail]: ../../../../crates/shm-transport/src/backend/ring.rs#L4246
[t-fifo]: ../../../../crates/shm-transport/tests/ring.rs#L124
[t-sparse]: ../../../../crates/shm-transport/tests/ring.rs#L231
[t-syscall]: ../../../../crates/shm-transport/src/backend/ring.rs#L3086-L3087
[t-roundtrip]: ../../../../crates/shm-transport/src/lease.rs#L791
[t-concurrent]: ../../../../crates/shm-transport/src/lease.rs#L978
[t-readbyte]: ../../../../crates/shm-transport/src/lease.rs#L940
[t-uninit]: ../../../../crates/shm-transport/src/lease.rs#L832
[t-to-vec]: ../../../../crates/shm-transport/src/lease.rs#L867
[t-mismatch]: ../../../../crates/shm-transport/src/lease.rs#L882
[ci-miri]: ../../../../.github/workflows/ci.yml#L804-L867
[ci-valgrind]: ../../../../.github/workflows/ci.yml#L869-L921
[t-deadline]: ../../../../crates/host-runtime/src/ring_transport.rs#L3332
[t-commitq]: ../../../../crates/shm-transport/src/backend/ring.rs#L3199
[t-parts]: ../../../../crates/host-runtime/src/handler.rs#L1028
[t-parts2]: ../../../../crates/host-runtime/src/handler.rs#L1060
[t-parts3]: ../../../../crates/host-runtime/src/handler.rs#L1079
[t-direct-hold]: ../../../../crates/host-runtime/src/ring_transport.rs#L3709
[t-direct-faults]: ../../../../crates/host-runtime/tests/direct_frames.rs#L28
[t-direct-outlives]: ../../../../crates/host-runtime/tests/direct_frames.rs#L103
[t-direct-settle]: ../../../../crates/daemon/src/lib.rs#transform_and_exact_bodies_settle_direct_with_the_owned_bytes
[t-direct-cancel]: ../../../../crates/daemon/src/lib.rs#direct_settlement_reserves_the_measured_length_and_stops_when_cancelled
[t-direct-held]: ../../../../crates/daemon/src/lib.rs#a_held_response_keeps_its_request_charges_until_its_direct_serializer_runs
[t-direct-decode]: ../../../../crates/daemon/src/transform_unit/host_tests.rs#L412
[bench]: ../../../../crates/shm-transport/benches/hardware_envelope.rs#L296-L306

[t-cap-cas]: ../../../../crates/kernel/tests/kernel_cas.rs#L355
[t-retained]: ../../../../crates/kernel/tests/kernel_cas.rs#L355
[t-reclaim]: ../../../../crates/kernel/tests/kernel_gc.rs#L536
[t-payload]: ../../../../crates/kernel/tests/kernel_cas.rs#L214
[t-route-cap]: ../../../../crates/daemon/tests/kernel_routes.rs#L3603
[t-orphan]: ../../../../crates/kernel/tests/kernel_gc.rs#L634
[t-cancel]: ../../../../crates/kernel/tests/kernel_gc.rs#L584
[t-no-walk]: ../../../../crates/kernel/tests/kernel_gc.rs#L557
[t-usage-dedup]: ../../../../crates/kernel/tests/kernel_artifact_usage.rs#L163
[t-usage-refused]: ../../../../crates/kernel/tests/kernel_artifact_usage.rs#L177
[t-usage-cleanup]: ../../../../crates/kernel/tests/kernel_artifact_usage.rs#L193
[t-usage-recovery]: ../../../../crates/kernel/tests/kernel_artifact_usage.rs#L219
[t-usage-paths]: ../../../../crates/kernel/tests/kernel_artifact_usage.rs#L260
[t-usage-added]: ../../../../crates/kernel/tests/kernel_artifact_usage.rs#L309
[t-usage-removed]: ../../../../crates/kernel/tests/kernel_artifact_usage.rs#L328
[t-usage-batch]: ../../../../crates/kernel/tests/kernel_artifact_usage.rs#L341
[t-usage-underflow]: ../../../../crates/kernel/tests/kernel_artifact_usage.rs#L374
[t-usage-restore]: ../../../../crates/kernel/tests/kernel_artifact_usage.rs#L423
[t-usage-grown]: ../../../../crates/kernel/tests/kernel_artifact_usage.rs#L395
[t-usage-file-set]: ../../../../crates/kernel/tests/kernel_artifact_usage.rs#L451
[t-usage-census]: ../../../../crates/kernel/tests/kernel_artifact_usage.rs#L478
[t-usage-raced]: ../../../../crates/kernel/tests/kernel_artifact_usage.rs#L532
[t-usage-raced-bound]: ../../../../crates/kernel/tests/kernel_artifact_usage.rs#L570
[t-usage-descriptors]: ../../../../crates/kernel/tests/kernel_artifact_usage_descriptors.rs#L67
[t-usage-settled-order]: ../../../../crates/kernel/tests/kernel_artifact_usage.rs#L609
[t-usage-open-descriptors]: ../../../../crates/kernel/tests/kernel_artifact_usage_descriptors.rs#L103
[t-usage-failed-walk]: ../../../../crates/kernel/tests/kernel_artifact_usage.rs#L644
[t-usage-failed-census]: ../../../../crates/kernel/tests/kernel_artifact_usage.rs#L666
[t-oracle]: ../../../../crates/kernel/tests/cas_fault_injection.rs#L350
[t-recover-twice]: ../../../../crates/kernel/tests/cas_fault_injection.rs#L384
[t-faults]: ../../../../crates/kernel/tests/cas_fault_injection.rs#L426
[t-gcfaults]: ../../../../crates/kernel/tests/cas_fault_injection.rs#L497
[t-crash]: ../../../../crates/kernel/tests/cas_fault_injection.rs#L903
[t-gone]: ../../../../crates/kernel/tests/cas_fault_injection.rs#L839
[ci-bench]: ../../../../.github/workflows/ci.yml#L514-L518
[evidence]: ../../../../crates/host-runtime/benches/support/evidence.rs#L1-L8
[t-line]: ../../../../crates/daemon/src/transform.rs#L12347
[t-timings]: ../../../../crates/daemon/src/transform.rs#L12297
[t-tc-match]: ../../../../crates/daemon/src/token_cache.rs#L188
[t-tc-hits]: https://github.com/ahrav/eidnara/blob/9132344/crates/daemon/src/token_cache.rs#L209
[t-tc-rotate]: ../../../../crates/daemon/src/token_cache.rs#L209
[t-tc-stats]: ../../../../crates/daemon/src/token_cache.rs#L225
[t-tc-alias]: ../../../../crates/daemon/src/token_cache.rs#L242
[t-bypass]: ../../../../crates/daemon/src/transform.rs#L24293
[selection-sharing]: ../../../../crates/daemon/src/transform.rs#L24545
[soft-threshold-check]: ../../../../crates/daemon/src/transform.rs#L24348
[soft-gates-check]: ../../../../crates/daemon/src/transform.rs#L24482
[tag-accounting-check]: ../../../../crates/daemon/src/transform.rs#L21447
[serialization-gate-check]: ../../../../crates/daemon/src/transform.rs#L28256
[t-preselect]: ../../../../crates/secret-scanner/src/rules.rs#L685
[t-canaries]: ../../../../crates/secret-scanner/tests/rule_canaries.rs#L4
[t-qual]: ../../../../crates/secret-scanner/tests/qualification.rs#L50
[t-pinned]: ../../../../crates/secret-scanner/src/evaluator.rs#L1660
[t-windows]: ../../../../crates/context-core/src/redaction.rs#L827
[t-only-path]: ../../../../crates/context-core/src/redaction.rs#L857
[t-chunk-fp]: ../../../../crates/daemon/src/history_summarizer.rs#L6404
[t-boundary-construction]: ../../../../crates/daemon/src/lib.rs#history_summarizer_boundary_construction_matches_owned_reference
[t-firing-capture]: https://github.com/ahrav/eidnara/blob/ea552f4a12/crates/daemon/src/lib.rs#L27697
[diff-prod]: ../../../../crates/daemon/tests/history_summarizer_truncate_differential.rs#L103
[diff-exact]: ../../../../crates/daemon/tests/history_summarizer_truncate_differential.rs#L118
[diff-small]: ../../../../crates/daemon/tests/history_summarizer_truncate_differential.rs#L134
[t-golden]: ../../../../crates/daemon/src/history_summarizer_chunk.rs#L1773
[t-marker]: ../../../../crates/daemon/src/history_summarizer_chunk.rs#L1744
[t-vixie]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L2582
[t-cron-prop]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L2516
[t-cron-dst]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L2146
[t-cron-cap]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L2328
[t-cron-sweep]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L2533
[t-cron-edge]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L2467
[t-cron-lookups]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L2399
[t-cron-unbounded]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L2183
[t-cron-epoch]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L2209
[t-cron-parser]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L2735
[t-cron-month]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L2755
[t-cron-jitter]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L2774
[t-cron-shift]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L2257
[t-sched-marker]: ../../../../crates/daemon/src/memory_classifier_scheduler.rs#L1054
[t-extreme]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L2568
[t-golden-cron]: ../../../../crates/daemon/src/conditional_note_evaluation.rs#L1557
[t-sched-cron]: ../../../../crates/daemon/src/memory_classifier_scheduler.rs#L1027
[t-mtime]: https://github.com/ahrav/eidnara/blob/913234433ae3/crates/daemon/src/config.rs#L2165-L2202
[t-memo-change]: ../../../../crates/daemon/src/config.rs#L4064
[t-memo-raise]: ../../../../crates/daemon/src/config.rs#L4136
[t-memo-fallback]: ../../../../crates/daemon/src/config.rs#L4193
[t-memo-unread]: ../../../../crates/daemon/src/config.rs#L4232
[t-memo-symlink]: ../../../../crates/daemon/src/config.rs#L4315
[t-memo-relink]: ../../../../crates/daemon/src/config.rs#L4356
[t-memo-user-link]: ../../../../crates/daemon/src/config.rs#L4397
[t-memo-future]: ../../../../crates/daemon/src/config.rs#L4485
[t-memo-exchange]: ../../../../crates/daemon/src/config.rs#L4503
[t-memo-map]: ../../../../crates/daemon/src/config.rs#L4284
[t-raise]: ../../../../crates/daemon/src/config.rs#L2483
[t-gate]: ../../../../crates/daemon/src/config.rs#L3013
[t-hostile]: ../../../../crates/daemon/src/config.rs#L3407
[t-panic-internal]: ../../../../crates/host-runtime/tests/dispatch.rs#L551
[t-panic-stderr]: ../../../../crates/host-runtime/tests/dispatch.rs#L603
[t-panic-child]: ../../../../crates/host-runtime/tests/dispatch.rs#L643
[t-scalar]: ../../../../crates/memory-store/src/lib.rs#L15775
[t-counters]: ../../../../crates/memory-store/src/lib.rs#L16001
[t-load-count]: ../../../../crates/daemon/src/lib.rs#a_steady_pass_loads_meta_once_before_the_transform_and_the_full_row_once_after
[t-timing]: ../../../../crates/daemon/src/lib.rs#pass_state_load_has_its_own_timing_bucket
[t-phase]: ../../../../crates/daemon/src/lib.rs#history_summarizer_active_reads_the_durable_phase_from_the_pass_state_or_the_store
[t-phase-reread]: ../../../../crates/daemon/src/lib.rs#history_summarizer_active_rereads_a_loaded_active_phase_when_no_run_is_live

The five checks above were added with the single-load pass (implementation
base `96709d0ef54bcfad2327878ab96e118fb8ba4969` plus the preceding storage
units); their links are to the live tree.

The three preparation checks were added with the single-pass `meta`
preparation; their links are to the live tree.

[t-single-pass]: ../../../../crates/memory-store/src/lib.rs#L16120
[t-refusal-order]: ../../../../crates/memory-store/src/lib.rs#L16173
[t-meta-bytes]: ../../../../crates/memory-store/tests/production_redaction.rs#L611
[t-retire]: ../../../../crates/memory-store/src/lib.rs#L16671
[t-seq-conflict]: ../../../../crates/memory-store/src/lib.rs#L16833
[t-receive]: ../../../../crates/memory-store/src/lib.rs#L16889
[t-first-receive]: ../../../../crates/memory-store/src/lib.rs#L16867
[t-retained-pass]: ../../../../crates/memory-store/src/lib.rs#L16998
[t-ring]: ../../../../crates/memory-store/src/lib.rs#L17483
[t-root]: ../../../../crates/memory-store/src/lib.rs#L17102
[t-parse-first]: ../../../../crates/memory-store/src/lib.rs#L17448
[t-fingerprint]: ../../../../crates/memory-store/src/lib.rs#L17152
[t-fingerprint-evict]: ../../../../crates/memory-store/src/lib.rs#L17204
[t-fingerprint-bound]: ../../../../crates/memory-store/src/lib.rs#L17258
[t-two-writers]: ../../../../crates/memory-store/src/lib.rs#L17323
[t-key-reuse]: ../../../../crates/memory-store/src/lib.rs#L17377
[t-reassign]: ../../../../crates/memory-store/src/lib.rs#L24792
[t-side-channel-crash]: ../../../../crates/memory-store/src/lib.rs#L20895
[t-outcome]: ../../../../crates/daemon/src/lib.rs#pass_trace_counts_every_outcome_and_a_failed_receive_does_not_veto_the_commit

Update, 2026-09-27: [#833](https://github.com/ahrav/eidnara/issues/833) replaces
`first_hard_pass_meta_respects_the_store_durable_text_bound` and
`meta_bytes_stay_flat_as_covered_history_grows_and_covered_drift_still_rejects`
with `a_hundred_thousand_message_session_commits_a_three_hundred_message_window`
and the legacy-row prune tests in `transform_meta_bound.rs`, and deletes
`serialized_output_cache_reuses_steady_state_and_matches_fresh_bytes` with the
serialized-output memo it checked.

Update, 2026-09-27: [#833](https://github.com/ahrav/eidnara/issues/833) deletes covered-drift rejection: `identity_drift_requires_reject` and
`TransformError::IdentityDrift`. Block identities are pruned to the window
inside the transform's meta CAS, and a changed identity is re-adopted, except
for a tail message that a frozen unit targets (`frozen_unit_targets_mid`),
which refuses the pass with `TransformError::FrozenTargetDrift`. Citations of the
deleted symbols here are historical at their stated baseline.

Update, 2026-12-26: owner-queue row 434 deletes
`TransformError::FrozenTargetDrift`, `TransformError::FrozenRedTargetVanish`,
and `frozen_unit_targets_mid`. An edited block under a frozen unit no longer
refuses the pass, and neither does a reduced block that is gone from its live
message. `crates/daemon/src/transform.rs#enforce_block_identity` names the
frozen units of these blocks, and the pass lets go of them. Units of the
unchanged blocks of the same message stay. The lineage anchor is
exempt, as before. The provisional tail is compared once, where an earlier pass
stored its identity, and nothing is adopted for it.
