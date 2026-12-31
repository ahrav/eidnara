#!/usr/bin/env bash
# Outside seat h483: the Rust rows of the fault registry, each by the command that its own words give:
# `cargo test --locked -p <package> --test <target> <function>` (or `--lib` for a file under src/).
S=$(cat ~/research/outside/scratch-path.txt)
R=~/research/outside/run-row.sh
mkdir -p "$S/iso"
export PORTABLE_ISOLATION_RECORD="$S/iso"
iso() { $R "$1" cargo test --locked -p daemon --test portable_isolation "$2"; }
gw() { $R "$1" cargo test --locked -p daemon --test portable_gateway "$2"; }
$R r23 cargo test --locked -p portable-contract --test transport a_cancel_before_its_request_starts_holds_and_reaches_that_request_alone
$R r24 cargo test --locked -p portable-contract --test transport an_answer_behind_a_cancel_is_dropped
$R r25 cargo test --locked -p portable-contract --lib a_request_cancelled_before_its_hand_off_hands_nothing_to_the_writer
$R r26 cargo test --locked -p portable-contract --lib an_answer_decoded_behind_a_cancel_is_dropped
$R r42 cargo test --locked -p memory-store --test baseline this_build_opens_the_stores_that_earlier_builds_laid_down
$R r17 cargo test --locked -p daemon --test eval_fault a_test_binary_child_killed_at_a_named_cut_recovers
$R r18 cargo test --locked -p daemon --test eval_fault a_lost_reply_stays_unknown_until_readback_at_after_recovery
$R r21 cargo test --locked -p daemon --lib session_delete_retires_captured_sources_and_a_retry_recovers_a_stop_between_stores
$R r22 cargo test --locked -p daemon --test derived_state_crash_cut a_process_killed_between_commit_and_promotion_keeps_the_commit_and_forgets_the_derived_state
$R r29 cargo test --locked -p daemon --test kernel_read_lifetime a_page_read_cancelled_while_it_waits_for_a_held_reader_ends_before_its_terminal
gw r27 a_find_or_read_that_waited_past_its_deadline_and_the_grace_is_shed_with_no_call
gw r33 a_write_sent_again_answers_as_the_first_did_whatever_became_of_its_record
gw r34 a_write_whose_answer_was_lost_with_its_gateway_is_written_once
gw r36 a_mapped_bind_serves_nothing_of_a_project_once_the_user_turns_the_product_off
gw r37 with_memory_off_a_project_answers_the_bytes_of_one_that_holds_no_memory
$R r43 cargo test --locked -p daemon --test lifecycle_cli status_does_not_answer_healthy_for_a_daemon_that_refused_a_store_another_build_wrote
iso r01 case1_two_users
iso r03 case6_identical_names
iso r08 case5_a_revoked_membership
$R r44 cargo test --locked -p daemon --test portable_release_root a_root_of_the_pinned_build_is_served_by_this_build_and_opened_again_by_the_pinned_one
echo ROWS_RUST_DONE
