# Existing checks: fold authority (M1 and M2)

<!-- line anchors: pinned -->

Status is per METHOD: `unaudited` means the check exists and ran green in the
named recorded PR run but has had no independent adequacy review. Adequacy
belongs to `/testing:invariant-test-review`; production guard adequacy belongs
to `/low-level-systems:defensive-assertions-and-invariant-guards`. The
recorded runs are listed in `catalog.md` under "Evidence boundary". Every
test name below was located with `git grep` at `0ff62b29a`, and `file:line`
is at that tree unless a row names another. Many lines match no named
tree; where a line does not show the cited symbol, resolve it by the symbol.
A row that names #859 PR A, PR
B, or PR C ran in that slice's recorded run, and every Rust row ran again in
#859 PR C's run at `0ff62b29a`; a TypeScript row that names #904 ran in
#904's `check:repo` and again in #859 PR A's.

#1308 resolved the `crates/daemon/src/config.rs` rows and the fold-authority
parity rows of both plugin loader tests by test name at `0ff62b29a` and restored
each line to that tree; earlier sweeps had moved them by later changes' line
offsets onto other code. `mtime_cache_reuses_unchanged_reads_and_invalidates_on_mtime_change`
exists only at that tree; the current tree has
`tier_cache_reloads_a_rewrite_that_keeps_its_mtime` in its place, which asserts
that a rewrite restoring the mtime is read.

The current tree has "a pending authority reaches both RPCs, and the poll alone raises a warn
conflict" in place of "a pending authority reaches both RPCs and raises a warn conflict while they
keep answering". Both RPCs still report the pending authority; the sidebar poll alone raises the
warning.

## Daemon and store

| Check | Location | Records | Recorded run | Status |
| --- | --- | --- | --- | --- |
| `a_prepared_content_field_that_grows_past_the_durable_bound_on_redaction_is_refused` | `crates/memory-store/src/lib.rs:32203` | FA-E03 (exact boundary, content) | #859 PR A (run at `fd0b52aa5`) | unaudited |
| `state_sync_metadata_scan_failure_rolls_back_earlier_writes` | `crates/memory-store/src/lib.rs:32030` | FA-E03 | #859 PR A (run at `fd0b52aa5`) | unaudited |
| `budget_stop_and_tool_only_ranges_are_recorded` | `crates/daemon/src/history_summarizer_chunk.rs:2814` | FA-E04 (range only) | #859 PR A (run at `fd0b52aa5`) | unaudited |
| `history_summarizer_boundary_construction_matches_owned_reference` | `crates/daemon/src/lib.rs:18652` | FA-E04 (missing identity) | #859 PR A (run at `fd0b52aa5`); fingerprint assertions changed by #859 PR C | unaudited |
| `no_fire_reason_is_durable_change_gated_and_cleared_by_fire` | `crates/daemon/src/lib.rs:42380` | FA-E05 (surviving stall clause), FA-E06 (live versus captured chain) | #903 (#855); #859 PR A | unaudited |
| `session_wrapup_no_models_is_terminal_and_retains_command` | `crates/daemon/src/lib.rs:38743` | FA-E05 (wrapup late check) | #859 PR A (run at `fd0b52aa5`) | unaudited |
| `session_status_names_a_stalled_eidnara_summarizer_in_the_authority_prefix` | `crates/daemon/src/fold_authority_handler_tests.rs:1062` | FA-E05 | #904 (#856); #859 PR A | unaudited |
| `defer_delta_and_boundary_advance_are_additive` | `crates/daemon/src/tail_hygiene.rs:2148` | FA-E07 | #906 | unaudited |
| `non_append_mutation_invalidates_until_a_bust` | `crates/daemon/src/tail_hygiene.rs:2210` | FA-E07, FA-N11 | #906 | unaudited |
| `first_divergence_classifies_each_boundary_kind_and_ignores_appends` | `crates/daemon/src/divergence.rs:124` | FA-E08 | #906 | unaudited |
| `publish_history_summarizer_chunk_rejects_recut_epoch_mismatch_as_conflict` | `crates/memory-store/src/lib.rs:30156` | FA-E09 | #905 | unaudited |
| `selected_range_identity_drift_during_await_rejects_without_cooldown` | `crates/daemon/src/history_summarizer.rs:4125` | FA-E09 | #905 | unaudited |
| `tail_identity_extension_during_await_still_publishes` | `crates/daemon/src/history_summarizer.rs:4179` | FA-E09 | #905 | unaudited |
| `tier_policy_ignores_project_models_and_rejects_project_lowering` | `crates/daemon/src/config.rs:1509` | FA-E10 | #859 PR A | unaudited |
| `compaction_enabled_defaults_true_and_is_user_tier_only` | `crates/daemon/src/config.rs:1616` | FA-E10 | #859 PR A | unaudited |
| `module_model_keys_replace_the_plugin_chain_only_when_the_module_model_is_set` | `crates/daemon/src/config.rs:2237` | FA-E10 | #859 PR A | unaudited |
| `mtime_cache_reuses_unchanged_reads_and_invalidates_on_mtime_change` | `crates/daemon/src/config.rs:2350` | FA-E10, FA-E06 | #859 PR A (run at `fd0b52aa5`) | unaudited |
| `an_oversized_tier_file_is_ignored_with_a_warning` | `crates/daemon/src/config.rs:1420` | FA-E10 | #859 PR A | unaudited |
| `unreadable_and_malformed_tiers_warn_while_missing_tiers_stay_silent` | `crates/daemon/src/config.rs:2390` | FA-E10, FA-N01 | #898 (#852); #859 PR A | unaudited |
| `every_fixture_row_matches_through_the_configuration_cache` | `crates/daemon/src/config.rs:2539` | FA-N01, FA-E10 | #898 (#852); #859 PR A | unaudited |
| `excluded_chain_values_warn_with_their_key` | `crates/daemon/src/config.rs:2546` | FA-N01 | #898 (#852); #859 PR A | unaudited |
| `the_pre_parsed_merge_seam_fails_the_fixture` | `crates/daemon/src/config.rs:2573` | FA-N01 | #898 (#852); #859 PR A | unaudited |
| `jsonc_only_discovery_fails_the_fixture` | `crates/daemon/src/config.rs:2588` | FA-N01, FA-E10 | #898 (#852); #859 PR A | unaudited |
| `a_rejected_reload_keeps_the_last_admitted_configuration` | `crates/daemon/src/config.rs:2599` | FA-N01 | #898 (#852); #859 PR A | unaudited |
| `a_first_load_rejection_keeps_the_tier_outside_the_authority_blocks` | `crates/daemon/src/config.rs:2664` | FA-N01 | #898 (#852); #859 PR A | unaudited |
| `an_unresolved_configuration_withdraws_fold_authority_from_the_retained_documents` | `crates/daemon/src/config.rs:2711` | FA-N01 | #898 (#852); #859 PR A | unaudited |
| `retained_project_documents_are_bounded_and_the_user_document_survives_churn` | `crates/daemon/src/config.rs:2741` | FA-N01 | #898 (#852); #859 PR A | unaudited |
| `an_unresolved_configuration_adopts_nothing` | `crates/daemon/src/fold_authority_handler_tests.rs:203` | FA-N01, FA-N02 | #903 (#855); #859 PR A | unaudited |
| `the_first_committing_pass_adopts_over_a_state_sync_row` | `crates/daemon/src/fold_authority_handler_tests.rs:135` | FA-N02 | #903 (#855); #859 PR A | unaudited |
| `a_losing_first_adopter_converges_on_the_winner` | `crates/daemon/src/fold_authority_handler_tests.rs:163` | FA-N02 | #903 (#855); #859 PR A | unaudited |
| `legacy_rows_adopt_by_their_fold_artifacts` | `crates/daemon/src/fold_authority_handler_tests.rs:329` | FA-N02 | #903 (#855); #859 PR A | unaudited |
| `a_fold_artifact_written_after_the_plan_replans_the_adoption` | `crates/daemon/src/fold_authority_handler_tests.rs:742` | FA-N02 | #903 (#855); #859 PR A | unaudited |
| `the_transition_table_follows_the_session_authority_rules` | `crates/daemon/src/fold_authority.rs:200` | FA-N02, FA-N03 | #903 (#855); #859 PR A | unaudited |
| `a_non_boolean_fold_authority_is_a_serde_error_on_every_read` | `crates/memory-store/src/lib.rs:29736` | FA-N02 | #903 (#855); #859 PR A | unaudited |
| `bounded_operation_histories_follow_the_authority_model` | `crates/daemon/src/fold_authority_handler_tests.rs:1055` | FA-N02, FA-N03, FA-N04, FA-N06 | #903 (#855); #859 PR A | unaudited |
| `a_quiescent_bind_changes_authority_in_both_directions_through_the_reset` | `crates/daemon/src/fold_authority_handler_tests.rs:219` | FA-N03, FA-N04, FA-N06 | #903 (#855); #859 PR A | unaudited |
| `a_sibling_binding_keeps_the_change_pending_until_a_quiescent_bind` | `crates/daemon/src/fold_authority_handler_tests.rs:245` | FA-N03, FA-N05, FA-E06 | #903 (#855); #859 PR A | unaudited |
| `a_busy_summarizer_keeps_the_change_pending_across_a_restart` | `crates/daemon/src/fold_authority_handler_tests.rs:289` | FA-N03 | #903 (#855); #859 PR A | unaudited |
| `an_ordinary_recomp_reset_preserves_the_adopted_authority` | `crates/daemon/src/fold_authority_handler_tests.rs:314` | FA-N03 | #903 (#855); #859 PR A | unaudited |
| `an_emergency_rerun_after_publication_keeps_the_change_pending` | `crates/daemon/src/fold_authority_handler_tests.rs:656` | FA-N03 | #903 (#855); #859 PR A | unaudited |
| `a_sibling_bound_during_the_change_keeps_it_pending` | `crates/daemon/src/fold_authority_handler_tests.rs:778` | FA-N03, FA-N05, FA-E06 | #903 (#855); #859 PR A | unaudited |
| `the_authority_reset_writes_its_replacement_and_ordinary_resets_keep_the_authority` | `crates/memory-store/src/lib.rs:29782` | FA-N03 | #903 (#855); #859 PR A | unaudited |
| `a_busy_summarizer_refuses_the_authority_reset` | `crates/memory-store/src/lib.rs:29815` | FA-N03 | #903 (#855); #859 PR A | unaudited |
| `a_pending_publication_refuses_the_authority_reset_of_an_idle_session` | `crates/memory-store/src/lib.rs:29842` | FA-N03 | #903 (#855); #859 PR A | unaudited |
| `authority_changes_survive_restarts_and_serve_first_passes` | `crates/daemon/src/fold_authority_handler_tests.rs:840` | FA-N04, FA-N06 | #903 (#855); #859 PR A | unaudited |
| `a_descended_target_whose_binding_disagrees_resets_to_a_first_pass` | `crates/daemon/src/fold_authority_handler_tests.rs:591` | FA-N04 | #903 (#855); #859 PR A | unaudited |
| `native_authority_skips_every_fold_step_even_with_a_live_chain` | `crates/daemon/src/fold_authority_handler_tests.rs:46` | FA-N05, FA-N06, FA-E01 (replacement) | #903 (#855); #859 PR A | unaudited |
| `wrapup_is_refused_under_native_authority` | `crates/daemon/src/fold_authority_handler_tests.rs:107` | FA-N05 | #903 (#855); #859 PR A | unaudited |
| `a_resent_descent_after_a_change_to_native_is_acknowledged_as_a_replay` | `crates/daemon/src/fold_authority_handler_tests.rs:555` | FA-N06 | #903 (#855); #859 PR A | unaudited |
| `native_metadata_does_not_grow_with_the_message_count` | `crates/daemon/src/fold_authority_handler_tests.rs:645` | FA-N06, FA-N14, FA-E01 | #903 (#855); #859 PR A | unaudited |
| `a_native_authority_state_sync_keeps_the_session_free_of_fold_coordinates` | `crates/memory-store/src/lib.rs:25225` | FA-N06 | #903 (#855); #859 PR A | unaudited |
| `native_pass_reads_are_bounded_independent_of_stored_rows` | `crates/daemon/src/transform_read_bound.rs:764` | FA-N06 | #903 (#855); #859 PR A | unaudited |
| `a_completed_tail_that_turns_provisional_is_removed_and_re_adopted_exactly` | `crates/daemon/src/transform.rs:14638` | FA-N06 (folding-path counterpart), FA-N12, FA-E09 | #903 (#855); #859 PR A, #905 | unaudited |
| `committing_and_no_write_passes_promote_under_a_charged_lease_and_a_restart_forgets` | `crates/daemon/src/lib.rs:36326` | FA-N09, FA-N11 | #906 | unaudited |
| `a_pass_refused_a_lease_keeps_the_retained_baseline_parts` | `crates/daemon/src/lib.rs:36406` | FA-N09, FA-N11 | #906 | unaudited |
| `a_promotion_without_parts_keeps_the_retained_parts_of_its_epoch_only` | `crates/daemon/src/lib.rs:36439` | FA-N09, FA-N11 | #906 | unaudited |
| `an_emergency_pass_holds_a_derived_lease_only_inside_each_transform` | `crates/daemon/src/lib.rs:36464` | FA-N09 | #906 | unaudited |
| `a_pass_that_loses_every_compare_and_swap_publishes_nothing` | `crates/daemon/src/lib.rs:36550` | FA-N09 | #906 | unaudited |
| `a_committed_pass_whose_boundary_read_fails_still_promotes` | `crates/daemon/src/lib.rs:36588` | FA-N09 | #906 | unaudited |
| `a_sibling_route_waits_for_promotion_and_a_delete_revokes_the_paused_incarnation` | `crates/daemon/src/lib.rs:36652` | FA-N09 | #906 | unaudited |
| `a_session_purged_while_its_pass_awaits_promotion_stays_absent` | `crates/daemon/src/lib.rs:36754` | FA-N09 | #906 | unaudited |
| `a_worker_lost_between_commit_and_promotion_leaves_the_commit_and_no_derived_state` | `crates/daemon/src/lib.rs:36774` | FA-N09 | #906 | unaudited |
| `a_caller_cancelled_after_the_commit_still_promotes_once_the_worker_finishes` | `crates/daemon/src/lib.rs:36802` | FA-N09 | #906 | unaudited |
| `derived_state_keeps_the_newest_acceptance_of_a_live_generation_under_the_shared_budget` | `crates/daemon/src/lib.rs:21763` | FA-N09 | #906 | unaudited |
| `newer_epochs_and_versions_supersede_and_keys_select_by_epoch_and_generation` | `crates/daemon/src/derived_state.rs:122` | FA-N09, FA-N10, FA-N11 | #906 | unaudited |
| `a_no_write_proposal_is_accepted_only_while_its_read_version_is_current` | `crates/daemon/src/derived_state.rs:148` | FA-N09 | #906 | unaudited |
| `a_process_killed_between_commit_and_promotion_keeps_the_commit_and_forgets_the_derived_state` | `crates/daemon/tests/derived_state_crash_cut.rs:76` | FA-N09, FA-N11 | #906 | unaudited |
| `a_new_hint_defers_only_when_its_target_may_have_been_served_outside_a_bust` | `crates/daemon/src/transform.rs:13339` | FA-N10, FA-E08 | #906 | unaudited |
| `divergence_reports_nothing_against_an_unknown_served_history` | `crates/daemon/src/transform.rs:13394` | FA-N10 | #906 | unaudited |
| `a_new_hint_defers_after_a_restart_forgets_what_was_served` | `crates/daemon/tests/eval_surface_ledger.rs:442` | FA-N10 | #906 | unaudited |
| `a_new_hint_is_skipped_while_every_deferral_slot_is_taken` | `crates/daemon/tests/eval_surface_ledger.rs:533` | FA-N10, FA-N14 | #859 PR A (run at `fd0b52aa5`) | unaudited |
| `status_reads_hygiene_validity_joined_with_the_retained_parts` | `crates/daemon/src/lib.rs:36875` | FA-N11 | #906 | unaudited |
| `durable_scalars_join_retained_parts_by_generation` | `crates/daemon/src/tail_hygiene.rs:2278` | FA-N11, FA-E07 | #906 | unaudited |
| `derived_output_state_is_absent_from_serialized_meta_and_legacy_rows_still_load` | `crates/memory-store/src/lib.rs:29921` | FA-N11 | #906 | unaudited |
| `requested_identity_reads_do_not_grow_with_the_identity_table` | `crates/memory-store/src/lib.rs:23944` | FA-N12 | #905 | unaudited |
| `block_identity_deltas_keep_omitted_rows_and_scan_only_the_rows_they_write` | `crates/memory-store/src/lib.rs:33609` | FA-N12 | #905 | unaudited |
| `a_rejected_commit_writes_no_identity_row` | `crates/memory-store/src/lib.rs:33695` | FA-N12 | #905 | unaudited |
| `a_failure_after_each_identity_mutation_rolls_the_whole_commit_back` | `crates/memory-store/src/lib.rs:33727` | FA-N12 | #905 | unaudited |
| `a_refused_commit_writes_no_identity_row` | `crates/memory-store/src/lib.rs:33881` | FA-N12, FA-E03 | #905 (#857), #859 PR A | unaudited |
| `a_delta_that_writes_and_deletes_one_mid_is_refused` | `crates/memory-store/src/lib.rs:33921` | FA-N12 | #905 | unaudited |
| `receipt_retirement_reads_at_most_one_row_beyond_the_released_ones` | `crates/memory-store/src/lib.rs:33950` | FA-N12 | #905 | unaudited |
| `descent_copies_identity_rows_without_their_scan_owner` | `crates/memory-store/src/lib.rs:34049` | FA-N12 | #905 | unaudited |
| `identity_histories_match_a_per_session_reference_map` | `crates/memory-store/src/lib.rs:34101` | FA-N12 | #905 | unaudited |
| `descent_copies_block_identities_and_recomp_reset_clears_them` | `crates/memory-store/src/lib.rs:34198` | FA-N12 | #905 | unaudited |
| `transform_snapshot_resists_commit_between_state_and_overlay_reads` | `crates/memory-store/src/lib.rs:21931` | FA-N12 | #905 | unaudited |
| `publish_rejects_a_selected_message_whose_identity_row_is_gone` | `crates/memory-store/src/lib.rs:26001` | FA-N12, FA-E09 | #905 | unaudited |
| `mid_turn_tail_stays_provisional_and_re_adopts_completed_tail` | `crates/daemon/src/transform.rs:14683` | FA-N12 | #905 | unaudited |
| `a_window_that_drops_a_selected_message_fences_the_publication_out_and_keeps_its_rows` | `crates/daemon/src/transform.rs:20472` | FA-N12, FA-E09 | #905 (renamed from `a_window_that_omits_the_selected_message_keeps_its_identity_for_the_publication` by #905's review commits) | unaudited |
| `publish_rejects_a_firing_whose_selected_message_left_the_window` | `crates/memory-store/src/lib.rs:26056` | FA-E09 | #905 | unaudited |
| `an_over_budget_selection_stops_at_the_longest_prefix_of_whole_blocks` | `crates/daemon/src/history_summarizer_chunk.rs:1960` | FA-N13, FA-E04 | #859 PR A (run at `fd0b52aa5`) | unaudited |
| `an_indivisible_first_block_over_the_identity_budget_no_fires` | `crates/daemon/src/history_summarizer_chunk.rs:1981` | FA-N13, FA-E04 | #859 PR A (run at `fd0b52aa5`) | unaudited |
| `escaped_and_unicode_mids_are_charged_as_they_serialize` | `crates/daemon/src/history_summarizer_chunk.rs:1995` | FA-N13, FA-E04 | #859 PR A (run at `fd0b52aa5`) | unaudited |
| `an_indivisible_block_over_the_identity_budget_no_fires_and_reserves_nothing` | `crates/daemon/src/lib.rs:37436` | FA-N13 | #859 PR A (run at `fd0b52aa5`) | unaudited |
| `module_meta_size_is_independent_of_message_count_and_window_size` | `crates/daemon/src/transform_meta_bound.rs:1273` | FA-N14, FA-E03 (guard not reached) | #859 PR A (run at `fd0b52aa5`); escaping negative control added by #859 PR C | unaudited |
| `every_metadata_field_has_a_recorded_bound_within_the_headroom` | `crates/daemon/src/transform_meta_bound.rs:732` | FA-N14 | #859 PR A; `Unbounded` entries removed by #859 PR B; summarizer inventory and selection sum by #859 PR C, the table built with `inventory!` by `6fc85742f`, and `last_recut`, `pending_rewrite`, and the table's reuse as `recorded_metadata_bounds` by `186f3c076` and `e02b22383`, and the five-input `last_render_config` bound by `78fc312db` (run at `0ff62b29a`) | unaudited |
| `request_identity_strings_over_their_bound_are_refused_before_any_read` | `crates/daemon/src/transform_meta_bound.rs:1371` | FA-N14 | #859 PR A (run at `fd0b52aa5`) | unaudited |
| `a_hundred_thousand_message_session_commits_a_three_hundred_message_window` | `crates/daemon/src/transform_meta_bound.rs:91` | FA-N14 | #859 PR A (run at `fd0b52aa5`); earlier #833 | unaudited |
| `state_sync_refuses_anchors_and_watermarks_over_their_bounds` | `crates/memory-store/src/lib.rs:24425` | FA-N14 | #859 PR A (run at `fd0b52aa5`); todo serialized-length cap added by #859 PR C | unaudited |
| `empty_and_reserved_message_ids_are_rejected` (mid length at `:1005-1015`) | `crates/daemon/src/wire.rs:967` | FA-N14 | #859 PR A (run at `fd0b52aa5`) | unaudited |
| `an_over_budget_history_reserves_and_publishes_the_longest_fitting_prefix` | `crates/daemon/src/lib.rs:37464` | FA-N13, FA-E04 (range) | #859 PR C (run at `0ff62b29a`) | unaudited |
| `a_generated_history_fires_the_longest_whole_block_prefix_within_the_identity_budget` (64-case proptest) | `crates/daemon/src/history_summarizer_chunk.rs:2169` | FA-N13, FA-E04 (mixed system and noise roles) | #859 PR C (run at `0ff62b29a`) | unaudited |
| `covered_systems_grow_in_m0_while_the_stored_meta_stays_fixed` | `crates/daemon/src/transform.rs:26398` | FA-N14 | #859 PR B (run at `b45416ac0`) | unaudited |
| `covered_system_rows_round_trip_in_ordinal_order_and_retire_their_receipts` | `crates/memory-store/src/lib.rs:34298` | FA-N14, FA-E03 (lost CAS and write-and-delete refusal) | #859 PR B (run at `b45416ac0`) | unaudited |
| `covered_system_rows_past_one_scan_document_split_and_retire_every_receipt` | `crates/memory-store/src/lib.rs:34403` | FA-E03 (rows past one scan document), FA-N14 | #859 PR C (run at `0ff62b29a`) | unaudited |
| `covered_system_content_is_stored_as_the_meta_scan_redacts_it` | `crates/memory-store/src/lib.rs:34473` | FA-N14 | #859 PR B (run at `b45416ac0`) | unaudited |
| `reset_and_delete_remove_covered_system_rows_and_their_receipts` | `crates/memory-store/src/lib.rs:34509` | FA-N14 | #859 PR B (run at `b45416ac0`) | unaudited |
| `descent_leaves_the_target_without_covered_system_rows` | `crates/memory-store/src/lib.rs:34539` | FA-N14 | #859 PR B (run at `b45416ac0`) | unaudited |
| `state_sync_refuses_values_whose_redacted_form_passes_their_bound` | `crates/memory-store/src/lib.rs:24695` | FA-N14 | #859 PR B (run at `b45416ac0`) | unaudited |
| `state_sync_refuses_a_result_over_the_legacy_segment_cap` | `crates/memory-store/src/lib.rs:25100` | FA-N14 | #859 PR B (run at `b45416ac0`) | unaudited |
| `every_history_summarizer_field_has_an_enforced_bound` | `crates/daemon/src/transform_meta_bound.rs:588` | FA-N14 | #859 PR C (run at `0ff62b29a`) | unaudited |
| `an_abandon_keeps_a_failure_detail_within_its_serialized_bound` | `crates/memory-store/src/lib.rs:25850` | FA-N14 | #859 PR C (run at `0ff62b29a`) | unaudited |
| `a_redacted_detail_cut_keeps_its_length_through_another_redaction` | `crates/memory-store/src/lib.rs:24819` | FA-N14 | #859 PR C (run at `0ff62b29a`) | unaudited |
| `an_abandon_keeps_a_secret_bearing_detail_within_its_bound_after_redaction` | `crates/memory-store/src/lib.rs:25007` | FA-N14 | #859 PR C (run at `0ff62b29a`) | unaudited |
| `set_todo_state_refuses_a_state_whose_redacted_form_passes_its_bound` | `crates/memory-store/src/lib.rs:25047` | FA-N14 | #859 PR C (run at `0ff62b29a`) | unaudited |
| `a_secret_bearing_start_failure_stays_within_its_bound_once_stored` | `crates/daemon/src/history_summarizer.rs:4345` | FA-N14 | #859 PR C (run at `0ff62b29a`) | unaudited |
| `a_captured_state_whose_redacted_form_passes_its_bound_reads_as_an_empty_list` | `crates/daemon/src/injection.rs:807` | FA-N14 | #859 PR C (run at `0ff62b29a`) | unaudited |
| `a_synthetic_pair_over_its_bound_after_redaction_is_refused` | `crates/daemon/src/injection.rs:842` | FA-N14 | #859 PR C (run at `0ff62b29a`) | unaudited |
| `composition_witness_a_meta_with_every_field_near_its_bound_commits_and_reloads_within_the_total` | `crates/daemon/src/transform_meta_bound.rs:978` | FA-N14 (composite commit; synthetic stress state) | #859 PR C (run at `0ff62b29a`) | unaudited |
| `a_render_identity_from_five_escaped_inputs_at_their_bound_fits_its_allowance` | `crates/daemon/src/transform_meta_bound.rs:1342` | FA-N14 (render identity bound) | #859 PR C (run at `0ff62b29a`) | unaudited |
| `a_secret_bearing_summarizer_detail_is_stored_within_its_bound_with_its_detection_recorded` | `crates/memory-store/tests/production_redaction.rs:968` | FA-N14 | #859 PR C (run at `0ff62b29a`) | unaudited |
| `a_committed_last_recut_is_stored_within_its_bound` | `crates/memory-store/src/lib.rs:24852` | FA-N14 | #859 PR C (run at `0ff62b29a`) | unaudited |
| `a_revert_keeps_last_recut_within_its_bound_when_a_surviving_id_is_long` | `crates/memory-store/src/lib.rs:24872` | FA-N14 | #859 PR C (run at `0ff62b29a`) | unaudited |
| `state_sync_refuses_values_whose_stored_form_passes_their_bound` | `crates/memory-store/src/lib.rs:24912` | FA-N14 | #859 PR C (run at `0ff62b29a`) | unaudited |
| `a_replacement_pair_over_its_bound_after_redaction_clears_the_persisted_pair` | `crates/daemon/src/transform.rs:21651` | FA-N14 | #859 PR C (run at `0ff62b29a`) | unaudited |
| `a_replacement_pair_near_its_bound_persists_and_reloads_within_it` | `crates/daemon/src/transform.rs:21687` | FA-N14 | #859 PR C (run at `0ff62b29a`) | unaudited |
| `a_reservation_identity_over_its_serialized_bound_is_refused_before_any_write` | `crates/memory-store/src/lib.rs:26840` | FA-N14 | #859 PR C (run at `0ff62b29a`) | unaudited |
| `a_producer_start_failure_records_a_bounded_detail` | `crates/daemon/src/history_summarizer.rs:4313` | FA-N14 | #859 PR C (run at `0ff62b29a`) | unaudited |
| `a_run_id_over_the_producer_identity_bound_is_a_start_failure` | `crates/daemon/src/history_summarizer.rs:4467` | FA-N14 | #859 PR C (run at `0ff62b29a`) | unaudited |
| `a_harness_over_the_producer_identity_bound_writes_nothing` | `crates/daemon/src/history_summarizer.rs:4503` | FA-N14 | #859 PR C (run at `0ff62b29a`) | unaudited |
| `a_producer_session_id_keeps_a_bounded_slug` | `crates/daemon/src/history_summarizer.rs:6443` | FA-N14 | #859 PR C (run at `0ff62b29a`) | unaudited |
| `chunk_fingerprint_uses_id_kind_and_byte_length` (now a SHA-256 digest of the join) | `crates/daemon/src/history_summarizer.rs:6404` | FA-N14 | #859 PR C (run at `0ff62b29a`) | unaudited |
| `chunk_failures_count_per_chunk_and_ignore_provider_errors` (model-chain digest, older chain form, 1,000-model chain) | `crates/daemon/src/history_summarizer.rs:2778` | FA-N14 | #859 PR C (run at `0ff62b29a`) | unaudited |
| `a_recorded_failure_detail_is_cut_at_a_character_boundary_within_its_raw_bound` | `crates/daemon/src/history_summarizer.rs:3239` | FA-N14 | #859 PR A; #859 PR C | unaudited |
| `a_credential_that_crosses_the_detail_bound_is_redacted_whole` | `crates/daemon/src/history_summarizer.rs:4428` | FA-N14 | #859 PR C | unaudited |
| `a_cut_that_exposes_a_finding_backs_off_in_a_bounded_number_of_scans` | `crates/memory-store/src/lib.rs:24786` | FA-N14 | #859 PR C | unaudited |
| `todo_state_bounds_hold_for_the_raw_and_the_redacted_form` | `crates/memory-store/src/lib.rs:24807` | FA-N14 | #859 PR C | unaudited |
| `a_captured_state_over_its_raw_bound_reads_as_an_empty_list_whatever_its_redacted_form` | `crates/daemon/src/injection.rs:827` | FA-N14 | #859 PR C | unaudited |
| `a_state_whose_pair_is_refused_leaves_no_injection_pending` | `crates/daemon/src/injection.rs:862` | FA-N14 | #859 PR C | unaudited |
| `a_detail_is_cut_by_its_serialized_length` | `crates/memory-store/src/summarizer_timeline.rs:490` | FA-N14 | #859 PR C (run at `0ff62b29a`) | unaudited |

## Plugin, Pi, and CLI

| Check | Location | Records | Recorded run | Status |
| --- | --- | --- | --- | --- |
| "isCompactionEnabled requires a summarizer chain and a compaction setting that is not false" | `packages/opencode-plugin/src/config/compaction-accessor-guard.test.ts:67` | FA-E02 (replacing clause) | #898 (#852); #904 (#856) last `check:repo` | unaudited |
| "compaction-off tool set = mode-on tool set minus exactly the reduce factory's IDs, with the other tools' fields intact" | `packages/opencode-plugin/src/plugin/tool-registry.test.ts:127` | FA-E02 (surviving clause) | #904 (#856) `check:repo` | unaudited |
| "an empty summarizer chain registers the compaction-off tool set" | `packages/opencode-plugin/src/plugin/tool-registry.test.ts:154` | FA-E02 | #898 (#852); #904 (#856) `check:repo` | unaudited |
| "refuses /${command} without a daemon call when compaction is off" | `packages/opencode-plugin/src/hooks/context/command-handler.test.ts:162` | FA-E02 (surviving clause) | #904 (#856) `check:repo` | unaudited |
| "resolves to an existing eidnara.json when no eidnara.jsonc exists" | `packages/opencode-plugin/src/config/config-paths.test.ts:66` | FA-E11 | #904 (#856) | unaudited |
| "keeps {env:} and {file:} expansion enabled for user config" | `packages/opencode-plugin/src/config/index.test.ts:689` | FA-E11 | #904 (#856) | unaudited |
| "leaves {env:} and {file:} tokens literal in project config and warns" | `packages/opencode-plugin/src/config/index.test.ts:715` | FA-E11 | #904 (#856) | unaudited |
| "keeps history_summarizer model selection user-owned when project config tries to override it" | `packages/opencode-plugin/src/config/index.test.ts:760` | FA-E11 | #904 (#856) | unaudited |
| "derives every mode from the shared config through the plugin loader" | `packages/cli/src/lib/eidnara-modes.test.ts:24` | FA-E12, FA-N01 | #898 (#852); #904 (#856) | unaudited |
| "forwards the summarizer chain after substitution and reference exclusion" | `packages/cli/src/lib/eidnara-modes.test.ts:53` | FA-E12, FA-N01 | #898 (#852); #904 (#856) | unaudited |
| "reports a rejected user tier as unresolved" | `packages/cli/src/lib/eidnara-modes.test.ts:68` | FA-E12, FA-N01 | #898 (#852); #904 (#856) | unaudited |
| "resolves the compaction mode setup produces once it writes the summarizer model" | `packages/cli/src/lib/eidnara-modes.test.ts:121` | FA-E12 | #904 (#856) | unaudited |
| "leaves compaction untouched when compactionEnabled=false and turns it off once mode is on" | `packages/cli/src/commands/setup-opencode.test.ts:670` | FA-E12 | #904 (#856) | unaudited |
| "does not create a compaction block when compactionEnabled=false and none exists" | `packages/cli/src/commands/setup-opencode.test.ts:689` | FA-E12 | #904 (#856) | unaudited |
| "OPENCODE_DISABLE_AUTOCOMPACT does not override the resolved arm (host already applied it)" | `packages/opencode-plugin/src/shared/conflict-detector.test.ts:743` | FA-E13 | #904 (#856) | unaudited |
| "OPENCODE_DISABLE_AUTOCOMPACT host semantics (file-based arm)" | `packages/opencode-plugin/src/shared/conflict-detector.test.ts:1043` | FA-E13 | #904 (#856) | unaudited |
| "leaves the user config untouched when the project layer set auto=true" | `packages/opencode-plugin/src/shared/conflict-fixer.test.ts:290` | FA-E13 | #904 (#856) | unaudited |
| "does NOT flip compaction.auto to false when compaction-off" | `packages/opencode-plugin/src/shared/conflict-fixer.test.ts:706` | FA-E13 | #904 (#856) | unaudited |
| "a stalled summarizer and an unknown daemon path render without a conflict" | `packages/opencode-plugin/src/plugin/rpc-handlers.test.ts:246` | FA-E14, FA-E05 (stall rendering) | #904 (#856) `check:repo` | unaudited |
| "every row matches through the production loader" | `packages/opencode-plugin/src/config/index.test.ts:1114` | FA-N01, FA-E11 | #898 (#852); #904 (#856) | unaudited |
| "withdraws fold authority and says so when the configuration is unresolved" | `packages/opencode-plugin/src/config/index.test.ts:1124` | FA-N01 | #898 (#852); #904 (#856) | unaudited |
| "skips substitution of an excluded chain value, so a FIFO target never blocks" | `packages/opencode-plugin/src/config/index.test.ts:1143` | FA-N01, FA-E11 | #898 (#852); #904 (#856) | unaudited |
| "warns for every excluded chain value with its key" | `packages/opencode-plugin/src/config/index.test.ts:1158` | FA-N01 | #898 (#852); #904 (#856) | unaudited |
| "rejects a raw lenient read that skips the loader pipeline" | `packages/opencode-plugin/src/config/index.test.ts:1179` | FA-N01, FA-E12 | #898 (#852); #904 (#856) | unaudited |
| "every row matches through the Pi loader" | `packages/pi-plugin/src/config/index.test.ts:765` | FA-N01, FA-E11 | #898 (#852); #904 (#856) | unaudited |
| `it.each` mode-by-host rows of "compaction-off mode matrix (issue #266)" | `packages/opencode-plugin/src/shared/conflict-detector.test.ts:502` | FA-N07, FA-E13 | #899 (#853); #904 (#856) | unaudited |
| `it.each` "native folds + auto=false + %s → disable, keeping the auto=true patch" (DCP, OMO) | `packages/opencode-plugin/src/shared/conflict-detector.test.ts:558` | FA-N07 | #899 (#853); #904 (#856) | unaudited |
| "reports an environment-forced auto=false under native folds as unresolved by its source" | `packages/opencode-plugin/src/shared/conflict-detector.test.ts:578` | FA-N07, FA-E13 | #899 (#853); #904 (#856) | unaudited |
| "reports an inline OPENCODE_CONFIG_CONTENT auto=false under native folds as unresolved by its source" | `packages/opencode-plugin/src/shared/conflict-detector.test.ts:589` | FA-N07 | #899 (#853); #904 (#856) | unaudited |
| "reports a host-resolved auto=false the config files do not set as unresolved" | `packages/opencode-plugin/src/shared/conflict-detector.test.ts:606` | FA-N07 | #899 (#853); #904 (#856) | unaudited |
| "formats a warning without claiming Eidnara is disabled" | `packages/opencode-plugin/src/shared/conflict-detector.test.ts:625` | FA-N07 | #899 (#853); #904 (#856) | unaudited |
| "turns auto back on in the winning layer, leaves prune, and re-detects clean" | `packages/opencode-plugin/src/shared/conflict-fixer.test.ts:659` | FA-N07, FA-E13 | #899 (#853); #904 (#856) | unaudited |
| "writes through a symlink to the shared file" | `packages/opencode-plugin/src/shared/conflict-fixer.test.ts:679` | FA-N07 | #899 (#853); #904 (#856) | unaudited |
| "edits no file for an environment-forced auto=false" | `packages/opencode-plugin/src/shared/conflict-fixer.test.ts:689` | FA-N07, FA-E13 | #899 (#853); #904 (#856) | unaudited |
| "a configuration with no fold authority boots with a warning and keeps the RPC server" | `packages/opencode-plugin/src/index.entry.test.ts:203` | FA-N07, FA-E13 | #899 (#853); #904 (#856) | unaudited |
| "the snapshot carries the host's compaction ownership only while Eidnara compaction is off" | `packages/opencode-plugin/src/plugin/rpc-handlers.test.ts:582` | FA-N07, FA-E14 | #899 (#853); #904 (#856) `check:repo` | unaudited |
| "a pending authority reaches both RPCs and raises a warn conflict while they keep answering" | `packages/opencode-plugin/src/plugin/rpc-handlers.test.ts:179` | FA-N07, FA-E14 (added beside it) | #904 (#856) `check:repo` | unaudited |
| "names the owner from compaction.auto alone and marks an absent observation unknown" | `packages/opencode-plugin/src/tui/compaction-off.test.ts:75` | FA-N07, FA-E14 | #899 (#853); #904 (#856) `check:repo` | unaudited |
| "publishes a warn conflict that formats under the warning header, and a clear state" | `packages/opencode-plugin/src/shared/fold-authority-status.test.ts:282` | FA-N07 | #904 (#856; renamed on `main` when warnings became published states) | unaudited |
| "replaces a warning the other disposition left instead of keeping both" | `packages/opencode-plugin/src/plugin/conflict-warning-hook.test.ts:198` | FA-N07 | #899 (#853); #904 (#856) | unaudited |
| "a fresh setup without a summarizer turns OpenCode's compaction on and says why" | `packages/cli/src/commands/setup-opencode-authority.test.ts:136` | FA-N08, FA-E12 | #900 (#854); #904 (#856) | unaudited |
| "a dry run prints the same native proposal and writes nothing" | `packages/cli/src/commands/setup-opencode-authority.test.ts:151` | FA-N08 | #900 (#854); #904 (#856) | unaudited |
| "a setup that picks a model turns OpenCode's compaction off as before" | `packages/cli/src/commands/setup-opencode-authority.test.ts:165` | FA-N08, FA-E12 | #900 (#854); #904 (#856) | unaudited |
| "repairs an existing native-folds host for the summarizer it is about to write" | `packages/cli/src/commands/setup-opencode-authority.test.ts:176` | FA-N08 | #900 (#854); #904 (#856) | unaudited |
| "keeps prune as found and re-enables auto under native folds" | `packages/cli/src/commands/setup-opencode-authority.test.ts:221` | FA-N08, FA-E12 | #900 (#854); #904 (#856) | unaudited |
| "keep and remove derive the authority from the resulting document" | `packages/cli/src/commands/setup-opencode-authority.test.ts:230` | FA-N08 | #900 (#854); #904 (#856) | unaudited |
| "an edit made while a prompt is open stops setup before any write" | `packages/cli/src/commands/setup-opencode-authority.test.ts:262` | FA-N08 | #900 (#854); #904 (#856) | unaudited |
| "a project tier that stops the plugin blocks every host edit" | `packages/cli/src/commands/setup-opencode-authority.test.ts:323` | FA-N08 | #900 (#854); #904 (#856) | unaudited |
| "declining the OpenCode edit leaves the authority and the host settings as they are" | `packages/cli/src/commands/setup-opencode-authority.test.ts:337` | FA-N08 | #900 (#854); #904 (#856) | unaudited |
| "a declined repair under Eidnara folds leaves OpenCode's compaction on and reports it" | `packages/cli/src/commands/setup-opencode-authority.test.ts:347` | FA-N08 | #900 (#854); #904 (#856) | unaudited |
| "reports an environment-forced auto=false as unresolved by its source" | `packages/cli/src/commands/setup-opencode-authority.test.ts:357` | FA-N08, FA-N07 | #900 (#854); #904 (#856) | unaudited |
| "an unresolved proposed document blocks every host edit" | `packages/cli/src/commands/setup-opencode-authority.test.ts:369` | FA-N08, FA-N01 | #900 (#854); #904 (#856) | unaudited |
| "a process killed while removing the summarizer leaves a mismatch detection reports" | `packages/cli/src/commands/setup-opencode-authority.test.ts:407` | FA-N08 | #900 (#854); #904 (#856) | unaudited |
| "a process killed while adding a summarizer leaves OpenCode's compaction folding" | `packages/cli/src/commands/setup-opencode-authority.test.ts:424` | FA-N08 | #900 (#854); #904 (#856) | unaudited |
| "a rolled-back rerun whose files already match the proposal is not reported as written" | `packages/cli/src/commands/setup-opencode-authority.test.ts:438` | FA-N08 | #900 (#854); #904 (#856) | unaudited |
| "a failure between the two writes reports the read-back of both files" | `packages/cli/src/commands/setup-opencode-authority.test.ts:465` | FA-N08 | #900 (#854); #904 (#856) | unaudited |
| "reports the fold authority and repairs a native-folds auto=false without a registered plugin" | `packages/cli/src/commands/doctor-opencode.test.ts:359` | FA-N08, FA-N07, FA-E13 | #900 (#854); #904 (#856) | unaudited |
| "turns auto back on under native folds even when a DCP conflict blocks the other repairs" | `packages/cli/src/commands/doctor-opencode.test.ts:398` | FA-N08, FA-E13 | #900 (#854); #904 (#856) | unaudited |
| "treats a configuration that does not load as unresolved and leaves host settings alone" | `packages/cli/src/commands/doctor-opencode.test.ts:441` | FA-N08 | #900 (#854); #904 (#856) | unaudited |

## Categories with no checks

- No campaign runtime exists; every `sometimes` record is witnessed by a
  named deterministic test (see `fault-map.md`).
- No test kills the daemon between an authority reset commit and the same
  pass's core commit (FA-N04).
- No test starts the TUI under a `warn` disposition (FA-N07).

## Suspiciously quiet areas

- FA-N05's emergency rerun caller has no native witness: it follows only a
  completed `Busy` wait in `finish_emergency_pass`
  (`crates/daemon/src/lib.rs:9181` at `07ea883b5`), which native preparation
  never returns (`:9685-9689`), so the shared gate covers it structurally.
  #1068's 96 percent arm covers the first-unit caller.
- The FA-E04 mixed-range witness is a proptest that does not count the
  mixed ranges it generates; the fixed budget-edge fixtures are synthetic
  stress states (FA-E04, FA-N13).
- The composite metadata witness commits a directly constructed record, a
  synthetic stress state; no pass produces every field at its bound at once
  (FA-N14).
- No transform-level test refuses a first commit over the durable-text
  guard and checks that the row stays absent, and no durable-text refusal
  checks the covered-system rows (FA-E03, shared with WP-E10).

## Knowledge delivery (#1060)

Rows located with `git grep` at `07ea883b5`, the head of #1071. Each row ran
green in the recorded run of the PR it names (see `catalog.md`, "Update for
#1060"). The KD-E05 rows are located at the head of the change that adds
KD-E05, and ran green in that head's gate, except the rows that name #2277's
change and those that name #1993's, which ran green at its head. A row marked
historical names a witness at `07ea883b5`, and the folding row gives both
locations.

| Check | Location | Records | Recorded run | Status |
| --- | --- | --- | --- | --- |
| `a_native_pi_pass_serves_m0_m1_then_every_row_and_starts_no_summarizer` | `crates/daemon/src/pi_native_serving_tests.rs:652` | FA-E01 (output clause), FA-N05 (96 percent), FA-N06 | #1068 (#1061) | unaudited |
| `the_same_pi_windows_differ_by_binding_alone` | `crates/daemon/src/pi_native_serving_tests.rs:710` | FA-E01, FA-N05 (Eidnara control) | #1068 (#1061) | unaudited |
| `a_repeated_native_pi_window_reconstructs_identical_rows` | `crates/daemon/src/pi_native_serving_tests.rs:778` | KD-E01, FA-N06 | #1068 (#1061) | unaudited |
| `a_canonical_memory_write_rerenders_native_pi_m0_as_hard` | `crates/daemon/src/pi_native_serving_tests.rs:843` | KD-E02 (historical), FA-N06 | #1068 (#1061) | unaudited |
| `a_canonical_memory_write_keeps_native_pi_m0_and_a_retirement_or_hide_rebuilds_it` | `crates/daemon/src/pi_native_serving_tests.rs:868` | KD-E05, FA-N06 | #1565 | unaudited |
| `a_fact_withdrawn_from_its_row_and_still_quoted_rebuilds_native_pi_m0_once` | `crates/daemon/src/pi_native_serving_tests.rs:1450` | KD-E05 (a quoted report withdrawn from its row) | KD-E05's change | unaudited |
| `a_daemon_restart_keeps_native_pi_m0_while_the_reopened_kernel_shows_its_facts` | `crates/daemon/src/pi_native_serving_tests.rs:1600` | KD-E05 (restart) | KD-E05's change | unaudited |
| `a_newer_use_of_a_listed_file_keeps_native_pi_m0_and_its_removal_rebuilds_it` | `crates/daemon/src/pi_native_serving_tests.rs:1692` | KD-E05 (a file by its path) | KD-E05's change | unaudited |
| `a_restore_between_the_component_reads_of_a_memory_read_withholds_it` | `crates/daemon/src/pi_native_serving_tests.rs:1723` | KD-E05 (the read's restore fence) | KD-E05's change | unaudited |
| `adjacent_paths_the_redactor_rewrites_go_through_the_store_and_keep_native_pi_m0` | `crates/daemon/src/pi_native_serving_tests.rs:1778` | KD-E05 (digests through the store) | KD-E05's change | unaudited |
| `a_ninth_file_keeps_native_pi_m0_and_the_displaced_files_removal_rebuilds_it` | `crates/daemon/src/pi_native_serving_tests.rs:1808` | KD-E05 (eligible files past the eight lines) | KD-E05's change | unaudited |
| `a_restore_that_changes_a_statements_text_or_lead_mark_alone_rebuilds_native_pi_m0` | `crates/daemon/src/pi_native_serving_tests.rs:1866` | KD-E05 (line digest, same-statement control) | KD-E05's change | unaudited |
| `another_sessions_first_file_use_dates_a_held_statement_and_keeps_native_pi_m0` | `crates/daemon/src/pi_native_serving_tests.rs:1914` | KD-E05 (a statement's minute outside the proof) | KD-E05's change | unaudited |
| `a_statement_that_ends_in_a_minute_of_its_own_keeps_native_pi_m0_dated_and_undated` | `crates/daemon/src/pi_native_serving_tests.rs:1943` | KD-E05 (each trailing minute outside the proof) | KD-E05's change | unaudited |
| `a_statement_kept_for_one_principal_has_one_digest_dated_and_undated` | `crates/daemon/src/canonical_memory.rs#a_statement_kept_for_one_principal_has_one_digest_dated_and_undated` | KD-E05 (a statement's minute outside the proof behind a principal's mark, and the mark inside it) | #2277's change | unaudited |
| `an_m0_from_before_the_principals_mark_rebuilds_once_and_the_marked_one_stands` | `crates/daemon/src/transform/memory_epoch.rs#an_m0_from_before_the_principals_mark_rebuilds_once_and_the_marked_one_stands` | KD-E05 (a line that gains the principal's mark rebuilds m0 once) | #2277's change | unaudited |
| `a_restore_that_changes_only_a_quoted_reports_text_rebuilds_native_pi_m0_once` | `crates/daemon/src/pi_native_serving_tests.rs:2009` | KD-E05 (a quoted report's text in the line) | KD-E05's change | unaudited |
| `a_read_whose_row_cap_leaves_out_a_held_fact_rebuilds_native_pi_m0_once` | `crates/daemon/src/pi_native_serving_tests.rs:2066` | KD-E05 (a fact the read's caps leave out) | KD-E05's change | unaudited |
| `a_listed_file_keeps_native_pi_m0_at_rank_32_and_rebuilds_it_at_rank_33` | `crates/daemon/src/pi_native_serving_tests.rs:2110` | KD-E05 (the 32 paths the read checks) | KD-E05's change | unaudited |
| `a_disable_or_a_withdrawn_inventory_rebuilds_m0` | `crates/daemon/src/transform/memory_epoch.rs:193` | KD-E05 (a disable, a line the read does not show) | KD-E05's change | unaudited |
| `every_pass_checks_its_own_read_whether_or_not_the_block_or_the_tip_moved` | `crates/daemon/src/transform/memory_epoch.rs:244` | KD-E05 (every pass checks its read) | KD-E05's change | unaudited |
| `an_m0_with_no_readable_inventory_rebuilds_at_the_next_pass` | `crates/daemon/src/transform/memory_epoch.rs:262` | KD-E05 (Pi, OpenCode, Claude Code and `owned-llmrunner`) | KD-E05's change | unaudited |
| `an_oversized_inventory_holds_no_epoch_and_rebuilds_no_steady_pass` | `crates/daemon/src/transform/memory_epoch.rs:301` | KD-E05 (an oversized inventory) | KD-E05's change | unaudited |
| `another_project_takes_the_hard_and_a_restart_or_a_restore_that_shows_m0_holds` | `crates/daemon/src/transform/memory_epoch.rs:315` | KD-E05 (a project move, a restart, a restore) | KD-E05's change | unaudited |
| `a_stored_inventory_reads_back_as_written_and_an_oversized_one_is_marked` | `crates/daemon/src/transform/memory_epoch.rs:345` | KD-E05 (the stored form) | KD-E05's change | unaudited |
| `an_inventory_that_would_pass_the_lineage_copy_limit_is_stored_oversized` | `crates/daemon/src/transform/memory_epoch.rs:374` | KD-E05 (the oversized form on Claude Code) | KD-E05's change | unaudited |
| `a_session_of_another_profile_with_no_readable_inventory_serves_the_roots_it_moves_to` | `crates/daemon/src/transform/memory_epoch.rs:593` | KD-E05 (Claude Code and `owned-llmrunner`, injection on and off) | KD-E05's change | unaudited |
| `a_sequence_past_its_rows_commit_stays_unknown_after_a_later_commit_takes_it` | `crates/daemon/src/canonical_memory.rs:2270` | KD-E05 (a line's days and minute stay) | KD-E05's change | unaudited |
| `the_inventory_holds_the_rendered_facts_only` | `crates/daemon/src/canonical_memory.rs:3720` | KD-E05 (the inventory) | KD-E05's change | unaudited |
| `a_read_shows_each_line_it_hands_the_trim_by_its_digest` | `crates/daemon/src/canonical_memory.rs:3786` | KD-E05 (what a read shows) | KD-E05's change | unaudited |
| `a_work_row_is_listed_and_shown_and_a_changed_document_is_neither` | `crates/daemon/src/canonical_memory.rs:3876` | KD-E05 (a work row; a `CHANGED_DOCS` line) | KD-E05's change | unaudited |
| "serves m0, m1, then every Pi message on each context event under %s" | `packages/pi-plugin/src/transform/pi-delivery.test.ts:184` | KD-P01, KD-P03, KD-E04, KD-P10 | #1069 (#1062) | unaudited |
| "carries the same pass fields for sessions the daemon binds differently" | `packages/pi-plugin/src/transform/pi-delivery.test.ts:236` | KD-P02, KD-P03, KD-E04 | #1069 (#1062) | unaudited |
| "evicts and strips assistant tags in a compaction-on process" | `packages/pi-plugin/src/transform/pi-delivery.test.ts:280` | KD-P04 (control) | #1069 (#1062) | unaudited |
| "leaves compaction, eviction, and assistant tags to Pi after additive passes" | `packages/pi-plugin/src/transform/pi-delivery.test.ts:290` | KD-P04, KD-P10, FA-E02 (the `eidnara_reduce` omission only) | #1069 (#1062) | unaudited |
| "schedules no eviction in a compaction-off process whose session runs in a folding project" | `packages/pi-plugin/src/transform/pi-delivery.test.ts:324` | KD-P04 | #1069 (#1062) | unaudited |
| "submits the whole array past half the cap%s while the project withdraws fold authority" | `packages/pi-plugin/src/transform/pi-delivery.test.ts:341` | KD-P06, KD-P08, KD-P09, KD-E03 | #1069 (#1062) | unaudited |
| "submits the whole array after the daemon serves a cold suffix under native authority" | `packages/pi-plugin/src/transform/pi-delivery.test.ts:390` | KD-P06 (stored authority still native under a folding configuration) | #1069 (#1062) | unaudited |
| "submits passes when the boot project's configuration is unresolved" | `packages/pi-plugin/src/transform/pi-delivery.test.ts:422` | KD-P01, KD-P09 | #1069 (#1062) | unaudited |
| "submits no pass for a home-directory session without allow_home_project under %s" | `packages/pi-plugin/src/transform/pi-delivery.test.ts:217` | KD-P01 (the identity return) | #1069 (#1062) | unaudited |
| "submits and publishes the whole array once the project withdraws fold authority after a pinned cold pass" | `packages/pi-plugin/src/transform/pi-transform.test.ts:505` | KD-E03, KD-P06 (the pin arm) | #1069 (#1062) | unaudited |
| "leaves Pi's array unchanged when %s declines the pass" | `packages/pi-plugin/src/transform/pi-delivery.test.ts:449` | KD-P07 | #1069 (#1062) | unaudited |
| "leaves Pi's array unchanged when the capture admission refuses a pass" | `packages/pi-plugin/src/transform/pi-delivery.test.ts:482` | KD-P07 | #1069 (#1062) | unaudited |
| "Pi pass capability fields" | `packages/pi-plugin/src/transform/pi-pass-inputs.test.ts:100` | KD-E04, KD-P03 | #1069 (#1062) | unaudited |
| "submits passes and leaves compaction to Pi in a project whose configuration is unresolved" | `packages/pi-plugin/src/transform/pi-context-handler.test.ts:247` | KD-P09, KD-P01 | #1069 (#1062) | unaudited |
| "declines a cold suffix the daemon serves under native authority and submits the whole array next" | `packages/opencode-plugin/src/hooks/context/rust-mode-window.test.ts:1342` | KD-P06 (stored authority still native under a folding configuration) | #1070 (#1063) | unaudited |
| "returns to the pinned suffix once the daemon no longer reports native authority" | `packages/opencode-plugin/src/hooks/context/rust-mode-window.test.ts:1389` | KD-P06, KD-P08 | #1070 (#1063) | unaudited |
| "submits and publishes the whole array past half the cap under native authority" | `packages/opencode-plugin/src/hooks/context/rust-mode-window.test.ts:1417` | KD-P06, KD-E03 | #1070 (#1063) | unaudited |
| "sends the whole array and drops a pinned head for a source without a cold import" | `packages/opencode-plugin/src/hooks/context/transform-session-client.test.ts:894` | KD-E03, KD-P06 (the pin arm) | #1070 (#1063) | unaudited |
| "sends the half-cap suffix and keeps its head pinned while Eidnara folds" | `packages/opencode-plugin/src/hooks/context/rust-mode-window.test.ts:1444` | KD-P08 | #1070 (#1063) | unaudited |
| "declines a candidate over the invocation budget and leaves the host array unchanged" | `packages/opencode-plugin/src/hooks/context/rust-mode-window.test.ts:1461` | KD-P07 | #1070 (#1063) | unaudited |
| "publishes the retained output and the new tail when a later native pass declines" | `packages/opencode-plugin/src/hooks/context/rust-mode-window.test.ts:1496` | KD-P07 (OQ-2 option a) | #1070 (#1063) | unaudited |
| "sends the same pass fields under either authority" | `packages/opencode-plugin/src/hooks/context/rust-mode-window.test.ts:1524` | KD-P02 | #1070 (#1063) | unaudited |
| "serves stored project memory once per request across turns and a Pi compaction" | `packages/e2e-tests/tests/pi-rust-delivery.test.ts:109` | KD-P11, KD-P12, KD-P10, KD-E02 (historical) | #1071 (#1064) | unaudited |
| "serves stored project memory once per request across turns and a Pi compaction" | `packages/e2e-tests/tests/pi-rust-delivery.test.ts:109` | KD-E05 (the mid-session memory absent from m0 on turns three and four) | KD-E05's change | unaudited |
| "serves stored project memory once per request over three turns" | `packages/e2e-tests/tests/rust-native-delivery.test.ts:13` | KD-P11, KD-P12 | #1071 (#1064) | unaudited |
| "loads the built extension, completes one mock turn, and leaves no storage file" | `packages/e2e-tests/tests/pi-smoke.test.ts:58` | KD-P11 | #1071 (#1064) | unaudited |
| "registers the full runtime when the subagent guard is absent" | `packages/pi-plugin/src/index-env-guard.test.ts:54` | KD-P01 | #1069 (#1062) | unaudited |
| "registers exactly the tool and command set each registration option selects" | `packages/pi-plugin/src/tools/index.test.ts:19` | FA-E02, KD-E04 (the registration set) | #1069 (#1062) | unaudited |
| "refuses in compaction-off mode without calling the daemon" | `packages/pi-plugin/src/commands/eidnara-commands.test.ts:109` | FA-E02, KD-P04 | #1069 (#1062) | unaudited |
| "refuses in compaction-off mode" | `packages/pi-plugin/src/commands/eidnara-commands.test.ts:369` | FA-E02, KD-P04 | #1069 (#1062) | unaudited |
| "refuses in compaction-off mode without calling the daemon" | `packages/pi-plugin/src/commands/eidnara-wrapup.test.ts:131` | FA-E02, KD-P04 | #1069 (#1062) | unaudited |
| "answers an overflow with the fold and completes the turn on the retry" | `packages/pi-plugin/src/transform/pi-eviction.test.ts:223` | KD-P05 (eviction precedence over hand-back) | #1069 (#1062) | unaudited |
| "answers with the eviction of the acknowledged boundary, or cancels without one" | `packages/pi-plugin/src/index.test.ts:67` | KD-P05 (the compaction gate's eviction-versus-cancel answer) | #1069 (#1062) | unaudited |
| "hands compaction back to Pi after a declined pass only when no eviction is available" | `packages/pi-plugin/src/index.test.ts:80` | KD-P05 (eviction precedence over `handBack`) | #1069 (#1062) | unaudited |
| "lets native compaction proceed in compaction-off mode" | `packages/pi-plugin/src/index.test.ts:97` | KD-P04 (`session_before_compact` answers `undefined`) | #1069 (#1062) | unaudited |
| `untouched_golden_rows_replay_by_pointer_and_edits_re_encode` | `crates/daemon/src/codec/pi.rs:2422` | FA-E01 (kept-row identity at the codec seam) | #1068 (#1061) | unaudited |
| `identical_pi_passes_re_encode_identical_rows` | `crates/daemon/src/pi_native_serving_tests.rs:241` | KD-E01 (folding binding counterpart) | #1068 (#1061) | unaudited |
| `project_memory_revision_change_requests_a_hard_fold` | `crates/daemon/src/transform.rs:13958` at `07ea883b5`; `crates/daemon/src/transform.rs:14574` for KD-E05 | KD-E02 (folding counterpart, historical), KD-E05 (folding counterpart) | #1068 (#1061) | unaudited |
| `a_project_memory_revision_is_a_hard_member_too` | `crates/daemon/src/transform/must_not_wait.rs:280` | KD-E02 (folding counterpart, historical), KD-E05 (folding counterpart) | #1068 (#1061) | unaudited |
| `the_folding_path_holds_m0_while_each_line_shows_and_rebuilds_it_for_a_withdrawn_one` | `crates/daemon/src/transform/memory_epoch.rs#the_folding_path_holds_m0_while_each_line_shows_and_rebuilds_it_for_a_withdrawn_one` | KD-E05 (the folding path) | #1993's change | unaudited |
| `a_folding_pass_checks_its_own_read_whether_or_not_the_revision_moved` | `crates/daemon/src/transform/memory_epoch.rs#a_folding_pass_checks_its_own_read_whether_or_not_the_revision_moved` | KD-E05 (every folding pass checks its read; a deferred one serves an m0 of its own read) | #1993's change | unaudited |
| `a_folding_session_stored_without_an_inventory_takes_its_first_epoch_hard_and_holds_the_next` | `crates/daemon/src/transform/memory_epoch.rs#a_folding_session_stored_without_an_inventory_takes_its_first_epoch_hard_and_holds_the_next` | KD-E05 (a folding m0 with no inventory) | #1993's change | unaudited |
| `a_folding_subagent_is_never_held_and_another_profile_rebuilds_the_m0_a_native_pass_held` | `crates/daemon/src/transform/memory_epoch.rs#a_folding_subagent_is_never_held_and_another_profile_rebuilds_the_m0_a_native_pass_held` | KD-E05 (a subagent, another profile) | #1993's change | unaudited |
| `a_folding_withheld_read_a_disable_and_another_project_rebuild_a_held_m0` | `crates/daemon/src/transform/memory_epoch.rs#a_folding_withheld_read_a_disable_and_another_project_rebuild_a_held_m0` | KD-E05 (the folding causes of the HARD) | #1993's change | unaudited |
| `a_held_folding_epoch_keeps_the_frozen_digest_through_a_soft_and_a_hard_of_another_cause` | `crates/daemon/src/transform/memory_epoch.rs#a_held_folding_epoch_keeps_the_frozen_digest_through_a_soft_and_a_hard_of_another_cause` | KD-E05 (the m1 digest of a held folding m0) | #1993's change | unaudited |
| `an_oversized_folding_inventory_holds_no_epoch_and_rebuilds_no_steady_pass` | `crates/daemon/src/transform/memory_epoch.rs#an_oversized_folding_inventory_holds_no_epoch_and_rebuilds_no_steady_pass` | KD-E05 (a folding inventory past its bound) | #1993's change | unaudited |
| `a_held_folding_m0_whose_inventory_a_soft_made_oversized_rebuilds_at_the_next_pass_once` | `crates/daemon/src/transform/memory_epoch.rs#a_held_folding_m0_whose_inventory_a_soft_made_oversized_rebuilds_at_the_next_pass_once` | KD-E05 (a SOFT past the core bound), KD-P13 (the element of that pass leaves the store) | #1993's change | unaudited |
| `a_pressure_refold_of_a_held_m0_reports_no_hold_and_freezes_the_inventory_it_rendered` | `crates/daemon/src/transform/memory_epoch.rs#a_pressure_refold_of_a_held_m0_reports_no_hold_and_freezes_the_inventory_it_rendered` | KD-E05 (a refold of a held folding m0) | #1993's change | unaudited |
| `a_folding_session_that_moves_to_another_project_serves_its_documents_where_no_revision_moved` | `crates/daemon/src/transform/memory_epoch.rs#a_folding_session_that_moves_to_another_project_serves_its_documents_where_no_revision_moved` | KD-E05 (a move whose read shows each line) | #1993's change | unaudited |
| `a_moved_folding_session_that_defers_is_served_its_own_project_and_stores_none_of_it` | `crates/daemon/src/transform/memory_epoch.rs#a_moved_folding_session_that_defers_is_served_its_own_project_and_stores_none_of_it` | KD-E05 (a move that a deferred pass meets) | #1993's change | unaudited |
| `a_held_block_is_composed_anew_for_each_change_of_a_line_on_the_sessions_own_rules` | `crates/daemon/src/transform/memory_epoch.rs#a_held_block_is_composed_anew_for_each_change_of_a_line_on_the_sessions_own_rules` | KD-E05 (a line of `CHANGED_SINCE_STATED` that joins, changes or goes) | #1993's change | unaudited |
| `a_held_block_loses_the_quote_of_a_new_rule_that_the_user_takes_back` | `crates/daemon/src/own_rule_changes_tests.rs#a_held_block_loses_the_quote_of_a_new_rule_that_the_user_takes_back` | KD-E05 (a quoted new rule, on a real kernel) | #1993's change | unaudited |
| `a_held_pass_tells_an_added_memory_once_beside_the_newest_user_message` | `crates/daemon/src/transform/memory_epoch.rs#a_held_pass_tells_an_added_memory_once_beside_the_newest_user_message` | KD-P13 (once, and with `compaction.edits` alone) | #1993's change | unaudited |
| `a_withdrawn_or_corrected_added_memory_leaves_with_its_note_and_the_block_stays` | `crates/daemon/src/transform/memory_epoch.rs#a_withdrawn_or_corrected_added_memory_leaves_with_its_note_and_the_block_stays` | KD-P13 (a retirement, a correction) | #1993's change | unaudited |
| `a_forgotten_note_leaves_the_stored_hint` | `crates/daemon/src/transform/memory_epoch.rs#a_forgotten_note_leaves_the_stored_hint` | KD-P13 (the stored text; a reset) | #1993's change | unaudited |
| `a_told_row_that_quotes_the_tag_or_holds_a_secret_is_told_and_withdrawn_like_any_other` | `crates/daemon/src/transform/memory_epoch.rs#a_told_row_that_quotes_the_tag_or_holds_a_secret_is_told_and_withdrawn_like_any_other` | KD-P13 (escaping, the scan) | #1993's change | unaudited |
| `a_hint_whose_mask_took_a_tag_of_its_element_is_rewritten_to_the_empty_decision` | `crates/daemon/src/transform/memory_epoch.rs#a_hint_whose_mask_took_a_tag_of_its_element_is_rewritten_to_the_empty_decision` | KD-P13 (a masked tag) | #1993's change | unaudited |
| `a_rebuild_of_another_cause_composes_the_added_memory_into_its_block_once` | `crates/daemon/src/transform/memory_epoch.rs#a_rebuild_of_another_cause_composes_the_added_memory_into_its_block_once` | KD-P13 (a HARD, a refold) | #1993's change | unaudited |
| `a_session_that_moved_to_another_project_serves_no_note_of_the_block_it_left` | `crates/daemon/src/transform/memory_epoch.rs#a_session_that_moved_to_another_project_serves_no_note_of_the_block_it_left` | KD-P13 (another project, another reader, memory off) | #1993's change | unaudited |
| `a_note_tells_eight_rows_and_a_block_is_rebuilt_past_what_notes_may_add` | `crates/daemon/src/transform/memory_epoch.rs#a_note_tells_eight_rows_and_a_block_is_rebuilt_past_what_notes_may_add` | KD-P13 (the bounds) | #1993's change | unaudited |
| `behind_a_restart_what_joined_comes_in_the_block_and_not_in_a_note` | `crates/daemon/src/transform/memory_epoch.rs#behind_a_restart_what_joined_comes_in_the_block_and_not_in_a_note` | KD-P13 (a restart: the block is composed with what joined) | #1993's change | unaudited |
| `behind_a_restart_the_rebuild_for_what_joined_can_wait_or_have_another_cause` | `crates/daemon/src/transform/memory_epoch.rs#behind_a_restart_the_rebuild_for_what_joined_can_wait_or_have_another_cause` | KD-P13 (a deferred rebuild behind a restart, a cause of higher priority) | #1993's change | unaudited |
| `a_told_line_that_changed_behind_a_restart_rebuilds_the_block_with_what_is_left_to_tell` | `crates/daemon/src/transform/memory_epoch.rs#a_told_line_that_changed_behind_a_restart_rebuilds_the_block_with_what_is_left_to_tell` | KD-P13 (a correction and a retirement behind a restart) | #1993's change | unaudited |
| `a_soft_behind_a_restart_tells_its_lines_again_and_yields_to_a_rebuild_for_one_that_joined` | `crates/daemon/src/transform/memory_epoch.rs#a_soft_behind_a_restart_tells_its_lines_again_and_yields_to_a_rebuild_for_one_that_joined` | KD-P13 (a SOFT behind a restart) | #1993's change | unaudited |
| `a_session_whose_last_route_closed_gets_what_joined_in_a_new_block` | `crates/daemon/src/memory_auto_delivery_tests.rs#a_session_whose_last_route_closed_gets_what_joined_in_a_new_block` | KD-P13 (the close of the last route, and a sibling that stays) | #1993's change | unaudited |
| `a_message_that_was_served_takes_no_element` | `crates/daemon/src/transform/memory_epoch.rs#a_message_that_was_served_takes_no_element` | KD-P13 (a deferred hint) | #1993's change | unaudited |
| `a_numbered_block_gets_no_note` | `crates/daemon/src/transform/memory_epoch.rs#a_numbered_block_gets_no_note` | KD-P13 (a numbered block) | #1993's change | unaudited |
| `a_soft_that_covers_a_note_tells_its_rows_again_beside_a_live_message` | `crates/daemon/src/transform/memory_epoch.rs#a_soft_that_covers_a_note_tells_its_rows_again_beside_a_live_message` | KD-P13 (a SOFT, also over a hint that was decided) | #1993's change | unaudited |
| `a_note_whose_message_left_the_window_is_told_again` | `crates/daemon/src/transform/memory_epoch.rs#a_note_whose_message_left_the_window_is_told_again` | KD-P13 (a revert, also in a session with tags) | #1993's change | unaudited |
| `an_element_stands_behind_the_search_hint_of_its_message_and_leaves_it_there` | `crates/daemon/src/transform/memory_epoch.rs#an_element_stands_behind_the_search_hint_of_its_message_and_leaves_it_there` | KD-P13 (beside a search hint) | #1993's change | unaudited |
| `a_window_that_does_not_end_with_the_users_message_is_told_nothing_yet` | `crates/daemon/src/transform/memory_epoch.rs#a_window_that_does_not_end_with_the_users_message_is_told_nothing_yet` | KD-P13 (inside a turn, a suffix that follows) | #1993's change | unaudited |
| `a_raw_window_of_a_switched_session_serves_no_added_memory_that_was_withdrawn` | `crates/daemon/src/transform/memory_epoch.rs#a_raw_window_of_a_switched_session_serves_no_added_memory_that_was_withdrawn` | KD-P13 (the raw pass-through) | #1993's change | unaudited |
| `a_session_with_the_search_hint_off_is_told_all_the_same` | `crates/daemon/src/transform/memory_epoch.rs#a_session_with_the_search_hint_off_is_told_all_the_same` | KD-P13 (the switch of the search) | #1993's change | unaudited |
| `a_typed_rule_reaches_the_other_open_session_in_a_note_and_its_own_session_in_none` | `crates/daemon/src/memory_auto_delivery_tests.rs#a_typed_rule_reaches_the_other_open_session_in_a_note_and_its_own_session_in_none` | KD-P13 (a session's own captured rows) | #1993's change | unaudited |
| "tells the other session each rule at its next typed turn, in one place, and none behind its withdrawal" | `packages/e2e-tests/tests/pair-memory.test.ts` | KD-E05 (no HARD for a project-memory epoch), KD-P13 | #1993's change | unaudited |

Quiet areas after #1060: no end-to-end arm runs a native session above half
the cap (KD-E03's invalidation rests on the adapter harnesses); no response
field names the scheduler band, so FA-N05's 96 percent arm infers
`Emergency95` from the usage.

## Dated note (2026-12-25, D78)

Dated note, 2026-12-25, the change of D78 in `docs/DECISIONS.md`: a window
starts at the host's first message or at its anchor and ends at the window cap,
and what stands behind it is published behind the output. The rows above that name
a cold suffix, a pinned head, or half the cap are renamed or replaced: in
`packages/pi-plugin/src/transform/pi-delivery.test.ts` "submits the whole array past
the cap%s while the project withdraws fold authority" (KD-P06, KD-P08, KD-P09,
KD-E03) and "submits the whole array after the daemon serves a window at the cap
under native authority" (KD-P06); in
`packages/pi-plugin/src/transform/pi-transform.test.ts` "submits and publishes the
whole array once the project withdraws fold authority" (KD-E03, KD-P06); in
`packages/opencode-plugin/src/hooks/context/rust-mode-window.test.ts` "publishes the
whole array where the daemon serves its window under native authority, and submits
it whole next" (KD-P06), "ends its window at the cap again once the daemon no longer
reports native authority" (KD-P06, KD-P08), "submits and publishes the whole array
past the cap under native authority" (KD-P06, KD-E03), and "sends the array from its
first message to the cap while Eidnara folds, and publishes the rest behind it"
(KD-P08); in
`packages/opencode-plugin/src/hooks/context/transform-session-client.test.ts` "sends
the host whole where it cannot be measured, or where Eidnara does not fold" (KD-E03,
KD-P06). All unaudited, with no recorded run yet. FA-FM47 of
[fault-map.md](fault-map.md) needs a host past the whole cap since then.
