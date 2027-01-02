//! These tests verify adapter harness-boundary contracts.
//! These tests verify argv, environment, stdin, and private-file-mode contracts.
//! These tests verify closed parser vocabularies, bounded redacted failures, and process-group reaping.
//!
//! `harness = false` lets this binary re-execute as OpenCode and Pi fixture executables.
//! `EIDNARA_MODEL_EXECUTION_FIXTURE_MODE` routes `main` to fixture behavior.
//! Fixture mode supports argv capture and scripted NDJSON transcripts.
//! Fixture mode also supports floods, hangs, signal handling, and forked grandchildren.
//! Fixture mode runs instead of the test list.
//! The adapter must own argv, so the default libtest harness cannot run these fixtures.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs;
use std::io::{BufRead as _, BufReader, Read, Write};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use host_runtime::harness_closure::{
    ClosureCandidate, ClosureManifest, ClosureNode, DESCRIPTOR_PATHS_ARE_FILE_LIKE,
    HarnessClosureStore, NodeKind,
};
use host_runtime::model_execution::ModelExecutionComponent;
use host_runtime::model_execution::aws_profile::{AdmissionError, GraphIdentity, RootIdentity};
use host_runtime::model_execution::aws_refresh::{
    AwsDispatch, EXPIRY_SKEW, OwnerClock, Refresh, RefreshFuture, RefreshRequest, SourceOwner,
    SystemClock,
};
use host_runtime::model_execution::aws_transaction::{
    CredentialRow, RenewalEvidence, TransactionFailure, TransactionOutcome,
};
use host_runtime::model_execution::backend::{
    BackendEvent, BackendRequest, BackendTerminal, ErrorClass, EventSink, FinishReason, Harness,
    LlmExecutionBackend, SinkStatus,
};
use host_runtime::model_execution::bedrock::{BedrockEndpoint, BedrockSettings};
use host_runtime::model_execution::config::ModelExecutionLimits;
use host_runtime::model_execution::network::NetworkSettings;
use host_runtime::model_execution::opencode::{
    EIDNARA_MODEL_EXECUTION_CHILD_ENV, OPENCODE_MODEL_EXECUTION_AGENT, OpenCodeBackend,
    OpenCodeRuntime,
};
use host_runtime::model_execution::pi::{
    EIDNARA_PI_SUBAGENT_ENV, MODEL_EXECUTION_MAX_OUTPUT_TOKENS_ENV, MODEL_EXECUTION_MODEL_ENV,
    MODEL_EXECUTION_PLAIN_SYSTEM_ENV, PI_ANOTHER_MODEL_STATUS, PI_CHILD_RUNTIME_ENV,
    PI_MODEL_EXECUTION_EXTENSION_BYTES, PI_MODEL_EXECUTION_EXTENSION_FILE, PiBackend,
    PiRuntimeDescriptor, RefusedModels, hook_refusal, pi_model_ref,
};
use host_runtime::model_execution::protocol::SendRequest;
use host_runtime::model_execution::source_health::{
    SourceHealthCell, SourceKind, SourceObservation, SourceState,
};
use host_runtime::model_execution::subprocess::group_registry::StateRoot;
use host_runtime::model_execution::subprocess::{
    self, CleanupFailure, EnvSnapshot, PrivateDir, StdoutFilter, SubprocessEnd, SubprocessLimits,
    SubprocessSpec, merge_cleanup,
};
use host_runtime::model_execution::supervisor::{SessionKey, Supervisor};
use host_runtime::model_execution::usage::{RunObservation, TokenUsage};
use host_runtime::{CancellationToken, CompositeComponent};
use sha2::{Digest, Sha256};

const FIXTURE_MODE_ENV: &str = "EIDNARA_MODEL_EXECUTION_FIXTURE_MODE";
const OUT_ENV: &str = "EIDNARA_FIXTURE_OUT";
const TRANSCRIPT_FILE_ENV: &str = "EIDNARA_FIXTURE_TRANSCRIPT_FILE";
const STDERR_ENV: &str = "EIDNARA_FIXTURE_STDERR";
const EXIT_ENV: &str = "EIDNARA_FIXTURE_EXIT";
const BEHAVIOR_ENV: &str = "EIDNARA_FIXTURE_BEHAVIOR";
const RETRY_PAUSE_MS_ENV: &str = "EIDNARA_FIXTURE_RETRY_PAUSE_MS";
const RETRY_ANNOUNCE_MS_ENV: &str = "EIDNARA_FIXTURE_RETRY_ANNOUNCE_MS";
const SECRET_ENV: &str = "EIDNARA_FIXTURE_SECRET";
const CLOSED_ENV: &str = "EIDNARA_FIXTURE_CLOSED";
const SABOTAGE_ENV: &str = "EIDNARA_FIXTURE_SABOTAGE_CLEANUP";
const SABOTAGE_RECORD_ENV: &str = "EIDNARA_FIXTURE_SABOTAGE_RECORD";
const GROUP_PID_ENV: &str = "EIDNARA_FIXTURE_GROUP_PID";
/// The `record_group` fixture records this nonce; the test sets the same value in the recorded leader's environment.
const GROUP_NONCE_FIXTURE_ENV: &str = "EIDNARA_FIXTURE_GROUP_NONCE";
/// The re-executed `record_group` fixture must write into the same registry the test sweeps.
const STATE_ROOT_ENV: &str = "EIDNARA_FIXTURE_STATE_ROOT";

/// The state root this process created, when no parent supplied one.
static OWNED_STATE_ROOT: OnceLock<PathBuf> = OnceLock::new();
/// The shared closure fixture's directory, created once per process.
static SHARED_FIXTURE_ROOT: OnceLock<PathBuf> = OnceLock::new();

/// Each test process materializes its own state root and closure fixture, and nextest runs
/// every test in its own process, so the runner removes both when its tests finish.
fn remove_process_fixtures() {
    for root in [OWNED_STATE_ROOT.get(), SHARED_FIXTURE_ROOT.get()]
        .into_iter()
        .flatten()
    {
        let _ = fs::remove_dir_all(root);
    }
}

/// One data root per test process; the sweep leaves live-owner entries alone, so tests can share it.
fn state_root() -> StateRoot {
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    let data_dir = ROOT.get_or_init(|| {
        std::env::var_os(STATE_ROOT_ENV).map_or_else(
            || {
                let root = tempfile::tempdir()
                    .expect("model_execution state root")
                    .keep();
                OWNED_STATE_ROOT.get_or_init(|| root.clone()).clone()
            },
            PathBuf::from,
        )
    });
    StateRoot::resolve(Some(data_dir)).expect("model_execution state root resolves")
}

fn state_root_data_dir() -> PathBuf {
    let root = state_root();
    // `<data_dir>/eidnara/model_execution` -> `<data_dir>`.
    root.path()
        .parent()
        .and_then(Path::parent)
        .expect("state root under a data dir")
        .to_path_buf()
}

const PROMPT_SENTINEL: &str = "PROMPT-SENTINEL user text";
const SYSTEM_SENTINEL: &str = "SYSTEM-SENTINEL system role";
const CREDENTIAL_SENTINEL: &str = "credential-sentinel-value";

fn main() {
    if let Ok(mode) = std::env::var(FIXTURE_MODE_ENV) {
        fixture::run(&mode);
        return;
    }
    if std::env::var_os(EIDNARA_MODEL_EXECUTION_CHILD_ENV).is_some()
        || std::env::var_os(EIDNARA_PI_SUBAGENT_ENV).is_some()
    {
        install_fixture_controls();
        fixture::run("harness");
        return;
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let filter = args.iter().find(|arg| !arg.starts_with('-')).cloned();
    let exact = args.iter().any(|arg| arg == "--exact");
    let tests: &[(&str, fn())] = &[
        (
            "opencode_argv_env_stdin_contract",
            opencode_argv_env_stdin_contract,
        ),
        (
            "opencode_runs_share_one_working_directory",
            opencode_runs_share_one_working_directory,
        ),
        (
            "opencode_run_beside_another_starts_in_its_private_directory",
            opencode_run_beside_another_starts_in_its_private_directory,
        ),
        (
            "opencode_runs_start_in_an_empty_working_directory_and_leave_it_empty",
            opencode_runs_start_in_an_empty_working_directory_and_leave_it_empty,
        ),
        (
            "opencode_run_that_cannot_empty_the_working_directory_fails",
            opencode_run_that_cannot_empty_the_working_directory_fails,
        ),
        (
            "opencode_run_that_fails_leaves_the_working_directory_empty_for_the_next",
            opencode_run_that_fails_leaves_the_working_directory_empty_for_the_next,
        ),
        (
            "opencode_run_that_is_not_proven_gone_keeps_the_working_directory",
            opencode_run_that_is_not_proven_gone_keeps_the_working_directory,
        ),
        (
            "opencode_run_takes_the_working_directory_behind_a_dead_holder",
            opencode_run_takes_the_working_directory_behind_a_dead_holder,
        ),
        (
            "opencode_refuses_a_working_directory_that_is_a_symlink",
            opencode_refuses_a_working_directory_that_is_a_symlink,
        ),
        (
            "a_child_that_asks_for_no_core_limit_reports_the_hosts",
            a_child_that_asks_for_no_core_limit_reports_the_hosts,
        ),
        (
            "opencode_google_child_gets_the_key_by_its_clients_name",
            opencode_google_child_gets_the_key_by_its_clients_name,
        ),
        (
            "opencode_hostile_project_untouched",
            opencode_hostile_project_untouched,
        ),
        (
            "closed_dispatch_sink_prevents_spawn",
            closed_dispatch_sink_prevents_spawn,
        ),
        ("pi_argv_privacy_contract", pi_argv_privacy_contract),
        ("pi_provider_alias_mapping", pi_provider_alias_mapping),
        (
            "pi_runs_share_one_working_directory",
            pi_runs_share_one_working_directory,
        ),
        (
            "pi_run_takes_the_working_directory_as_it_stands",
            pi_run_takes_the_working_directory_as_it_stands,
        ),
        (
            "pi_refuses_a_working_directory_that_is_a_symlink",
            pi_refuses_a_working_directory_that_is_a_symlink,
        ),
        (
            "pi_alias_credential_failure_retries_canonical_provider",
            pi_alias_credential_failure_retries_canonical_provider,
        ),
        (
            "pi_google_credential_failure_runs_once_as_google",
            pi_google_credential_failure_runs_once_as_google,
        ),
        (
            "pi_project_pi_resources_ignored",
            pi_project_pi_resources_ignored,
        ),
        (
            "pi_model_execution_hook_owns_generation_controls",
            pi_model_execution_hook_owns_generation_controls,
        ),
        (
            "pi_model_execution_hook_refuses_before_any_request",
            pi_model_execution_hook_refuses_before_any_request,
        ),
        (
            "pi_model_execution_hook_holds_a_run_to_the_named_model",
            pi_model_execution_hook_holds_a_run_to_the_named_model,
        ),
        (
            "pi_run_for_a_model_pi_does_not_have_names_both_models",
            pi_run_for_a_model_pi_does_not_have_names_both_models,
        ),
        (
            "pi_run_that_the_hook_refused_leaves_the_reason_in_the_log",
            pi_run_that_the_hook_refused_leaves_the_reason_in_the_log,
        ),
        (
            "pi_refusal_without_a_readable_id_stays_a_plain_failure",
            pi_refusal_without_a_readable_id_stays_a_plain_failure,
        ),
        (
            "pi_model_execution_hook_cancels_every_compaction",
            pi_model_execution_hook_cancels_every_compaction,
        ),
        (
            "pi_model_execution_hook_keeps_cache_writes_to_the_system_prompt",
            pi_model_execution_hook_keeps_cache_writes_to_the_system_prompt,
        ),
        (
            "pi_model_execution_hook_sends_a_flagged_system_text_as_written",
            pi_model_execution_hook_sends_a_flagged_system_text_as_written,
        ),
        (
            "pi_plain_system_directive_becomes_a_flag",
            pi_plain_system_directive_becomes_a_flag,
        ),
        (
            "success_transcripts_align_across_harnesses",
            success_transcripts_align_across_harnesses,
        ),
        (
            "provider_error_metadata_preserved",
            provider_error_metadata_preserved,
        ),
        (
            "hostile_retry_delays_are_clamped",
            hostile_retry_delays_are_clamped,
        ),
        (
            "an_error_before_exit_1_is_the_runs_end",
            an_error_before_exit_1_is_the_runs_end,
        ),
        (
            "opencode_filter_passes_only_its_tally",
            opencode_filter_passes_only_its_tally,
        ),
        (
            "an_end_for_the_content_outlives_the_childs_own_end_and_gets_no_second_provider",
            an_end_for_the_content_outlives_the_childs_own_end_and_gets_no_second_provider,
        ),
        (
            "opencode_oversized_inline_config_rejected_before_spawn",
            opencode_oversized_inline_config_rejected_before_spawn,
        ),
        (
            "malformed_outputs_one_bounded_failure",
            malformed_outputs_one_bounded_failure,
        ),
        (
            "output_flood_stopped_and_redacted",
            output_flood_stopped_and_redacted,
        ),
        (
            "pi_quadratic_update_stream_completes_within_the_retained_bound",
            pi_quadratic_update_stream_completes_within_the_retained_bound,
        ),
        (
            "pi_runaway_update_stream_stopped_by_the_streamed_bound",
            pi_runaway_update_stream_stopped_by_the_streamed_bound,
        ),
        (
            "pi_oversized_final_answer_refused",
            pi_oversized_final_answer_refused,
        ),
        (
            "timeout_reaps_leader_and_grandchild",
            timeout_reaps_leader_and_grandchild,
        ),
        (
            "pi_lingering_child_drained_after_terminal",
            pi_lingering_child_drained_after_terminal,
        ),
        ("pi_auxiliary_events_ignored", pi_auxiliary_events_ignored),
        (
            "pi_lingering_credential_failure_still_retries_canonical_provider",
            pi_lingering_credential_failure_still_retries_canonical_provider,
        ),
        (
            "pi_self_retry_revokes_the_drain_arming",
            pi_self_retry_revokes_the_drain_arming,
        ),
        (
            "pi_agent_end_compatibility_terminal",
            pi_agent_end_compatibility_terminal,
        ),
        (
            "pi_extension_stdout_noise_skipped",
            pi_extension_stdout_noise_skipped,
        ),
        (
            "pi_tool_requesting_stop_is_not_terminal",
            pi_tool_requesting_stop_is_not_terminal,
        ),
        (
            "undelivered_prompt_rejects_clean_transcript",
            undelivered_prompt_rejects_clean_transcript,
        ),
        (
            "cancel_reaps_group_with_sigterm_first",
            cancel_reaps_group_with_sigterm_first,
        ),
        (
            "sigkill_escalation_when_term_ignored",
            sigkill_escalation_when_term_ignored,
        ),
        (
            "parsed_usage_survives_each_replay_limit",
            parsed_usage_survives_each_replay_limit,
        ),
        (
            "only_a_child_that_was_let_go_makes_a_run_a_call",
            only_a_child_that_was_let_go_makes_a_run_a_call,
        ),
        (
            "supervisor_delete_reaps_group",
            supervisor_delete_reaps_group,
        ),
        (
            "supervisor_shutdown_reaps_group",
            supervisor_shutdown_reaps_group,
        ),
        (
            "private_paths_forced_modes_under_umask",
            private_paths_forced_modes_under_umask,
        ),
        ("private_dir_contract", private_dir_contract),
        (
            "precancelled_run_never_delivers_the_prompt",
            precancelled_run_never_delivers_the_prompt,
        ),
        (
            "pi_extension_budget_rejects_oversized_descriptors",
            pi_extension_budget_rejects_oversized_descriptors,
        ),
        (
            "retained_crash_record_withholds_success",
            retained_crash_record_withholds_success,
        ),
        (
            "cleanup_failure_never_unqualified_success",
            cleanup_failure_never_unqualified_success,
        ),
        (
            "env_snapshot_strips_launch_identity",
            env_snapshot_strips_launch_identity,
        ),
        (
            "env_snapshot_admission_charges_per_entry_overhead",
            env_snapshot_admission_charges_per_entry_overhead,
        ),
        (
            "provider_rows_exclude_ambient_credentials_and_enforce_caps",
            provider_rows_exclude_ambient_credentials_and_enforce_caps,
        ),
        ("merge_cleanup_contract", merge_cleanup_contract),
        (
            "crash_orphaned_run_dirs_swept_only_for_dead_owners",
            crash_orphaned_run_dirs_swept_only_for_dead_owners,
        ),
        (
            "the_sweep_removes_an_empty_run_directory_it_cannot_read",
            the_sweep_removes_an_empty_run_directory_it_cannot_read,
        ),
        (
            "the_sweep_stops_at_the_first_run_directory_it_cannot_remove",
            the_sweep_stops_at_the_first_run_directory_it_cannot_remove,
        ),
        (
            "the_sweep_keeps_a_directory_that_is_no_run_directory",
            the_sweep_keeps_a_directory_that_is_no_run_directory,
        ),
        (
            "the_sweep_deletes_nothing_behind_a_first_answer_of_busy_gone_or_denied",
            the_sweep_deletes_nothing_behind_a_first_answer_of_busy_gone_or_denied,
        ),
        (
            "the_sweep_leaves_a_run_directory_whose_mount_it_cannot_tell",
            the_sweep_leaves_a_run_directory_whose_mount_it_cannot_tell,
        ),
        (
            "the_sweep_removes_a_directory_with_a_device_of_its_own_on_its_parents_mount",
            the_sweep_removes_a_directory_with_a_device_of_its_own_on_its_parents_mount,
        ),
        (
            "the_sweep_answers_as_the_kernel_does_at_a_name_that_changes",
            the_sweep_answers_as_the_kernel_does_at_a_name_that_changes,
        ),
        (
            "the_sweep_removes_nothing_below_a_directory_on_another_mount",
            the_sweep_removes_nothing_below_a_directory_on_another_mount,
        ),
        (
            "the_sweep_removes_in_the_directory_it_listed_wherever_the_path_changes",
            the_sweep_removes_in_the_directory_it_listed_wherever_the_path_changes,
        ),
        (
            "the_sweep_retires_in_the_registry_it_listed_wherever_the_path_changes",
            the_sweep_retires_in_the_registry_it_listed_wherever_the_path_changes,
        ),
        (
            "pi_auto_retry_supersedes_the_failed_attempts_terminal",
            pi_auto_retry_supersedes_the_failed_attempts_terminal,
        ),
        (
            "pi_retry_announcement_without_a_new_terminal_fails_as_missing",
            pi_retry_announcement_without_a_new_terminal_fails_as_missing,
        ),
        (
            "oversized_json_structure_rejected_without_capping_prose",
            oversized_json_structure_rejected_without_capping_prose,
        ),
        (
            "group_registry_sweep_kills_only_dead_owner_groups",
            group_registry_sweep_kills_only_dead_owner_groups,
        ),
        (
            "group_record_mode_forced_under_umask",
            group_record_mode_forced_under_umask,
        ),
        #[cfg(feature = "test-support")]
        (
            "aws_scratch_home_modes_forced_under_umask",
            aws_scratch_home_modes_forced_under_umask,
        ),
        (
            "sweep_spares_young_record_temps",
            sweep_spares_young_record_temps,
        ),
        (
            "the_sweep_spares_a_record_temp_until_its_ten_minutes_end",
            the_sweep_spares_a_record_temp_until_its_ten_minutes_end,
        ),
        (
            "incomplete_closure_reports_unavailable_without_run_state",
            incomplete_closure_reports_unavailable_without_run_state,
        ),
        (
            "profile_rows_reach_each_child_alone_and_rotate_through_one_owner",
            profile_rows_reach_each_child_alone_and_rotate_through_one_owner,
        ),
        (
            "the_users_bedrock_settings_reach_a_pi_child_that_calls_bedrock_alone",
            the_users_bedrock_settings_reach_a_pi_child_that_calls_bedrock_alone,
        ),
        (
            "a_child_with_an_api_key_gets_the_users_network_settings",
            a_child_with_an_api_key_gets_the_users_network_settings,
        ),
        (
            "profile_rows_without_lifetime_start_no_child",
            profile_rows_without_lifetime_start_no_child,
        ),
        (
            "profile_source_failures_are_credential_source_terminals",
            profile_source_failures_are_credential_source_terminals,
        ),
        (
            "a_wall_jump_after_acquisition_refuses_the_spawn",
            a_wall_jump_after_acquisition_refuses_the_spawn,
        ),
        (
            "model_permission_denial_stays_model_scoped",
            model_permission_denial_stays_model_scoped,
        ),
        (
            "a_cancelled_run_waiting_on_the_source_starts_no_child",
            a_cancelled_run_waiting_on_the_source_starts_no_child,
        ),
        (
            "a_day_of_rotations_and_an_external_login_reuses_one_adapter_and_owner",
            a_day_of_rotations_and_an_external_login_reuses_one_adapter_and_owner,
        ),
        (
            "a_first_run_in_a_moment_with_no_new_thread_fails_and_later_runs_complete",
            a_first_run_in_a_moment_with_no_new_thread_fails_and_later_runs_complete,
        ),
        (
            "opencode_refuses_a_run_timeout_that_no_clock_holds",
            opencode_refuses_a_run_timeout_that_no_clock_holds,
        ),
        (
            "pi_refuses_a_run_timeout_that_no_clock_holds",
            pi_refuses_a_run_timeout_that_no_clock_holds,
        ),
    ];
    // cargo-nextest requires each `--list --format terse` output line to end in `: test`.
    // It lists ignored tests with a second `--ignored` call; this suite has none, and a
    // name in that list would mark the test ignored.
    if args.iter().any(|arg| arg == "--list") {
        if !args.iter().any(|arg| arg == "--ignored") {
            for (name, _) in tests {
                println!("{name}: test");
            }
        }
        return;
    }
    let mut failed = Vec::new();
    let mut ran = 0usize;
    for (name, test) in tests {
        if let Some(filter) = &filter {
            let matched = if exact {
                name == filter
            } else {
                name.contains(filter.as_str())
            };
            if !matched {
                continue;
            }
        }
        ran += 1;
        print!("test {name} ... ");
        let _ = std::io::stdout().flush();
        match std::panic::catch_unwind(test) {
            Ok(()) => println!("ok"),
            Err(_) => {
                println!("FAILED");
                failed.push(*name);
            }
        }
    }
    println!(
        "\nmodel_execution_subprocess: {ran} run, {} failed",
        failed.len()
    );
    remove_process_fixtures();
    if !failed.is_empty() {
        for name in &failed {
            eprintln!("failed: {name}");
        }
        std::process::exit(1);
    }
}

fn install_fixture_controls() {
    #[derive(serde::Deserialize)]
    struct FixtureControls {
        credential: String,
        vars: BTreeMap<String, String>,
    }
    for credential_name in [
        "ANTHROPIC_API_KEY",
        "GEMINI_API_KEY",
        "OPENAI_API_KEY",
        "AWS_SECRET_ACCESS_KEY",
    ] {
        let Ok(encoded) = std::env::var(credential_name) else {
            continue;
        };
        let controls: FixtureControls =
            serde_json::from_str(&encoded).expect("fixture credential controls");
        assert_eq!(controls.credential, CREDENTIAL_SENTINEL);
        // SAFETY: this runs in the re-executed fixture child on its main thread before
        // any other thread exists, so no concurrent reader of the environment can
        // observe a torn value.
        unsafe {
            for (name, value) in controls.vars {
                std::env::set_var(name, value);
            }
            std::env::set_var(credential_name, CREDENTIAL_SENTINEL);
        }
        return;
    }
    panic!("fixture child received no provider credential row");
}

// ---------------------------------------------------------------------------
// The re-executed binary stands in for the `opencode` and `pi` executables.
// ---------------------------------------------------------------------------

mod fixture {
    use super::*;

    pub fn run(mode: &str) {
        match mode {
            "harness" => harness(),
            "grandchild" => grandchild(),
            "record_group" => record_group(),
            "sweep_run_dirs" => sweep_run_dirs(),
            "sweep_groups" => sweep_groups(),
            "hold_work_dir" => hold_work_dir(),
            "thread_shortage" => {
                end_behind_the_bound();
                runs_in_and_behind_a_moment_with_no_new_thread();
            }
            "hook_refusals" => {
                end_behind_the_bound();
                runs_that_the_hook_refused();
            }
            other => {
                eprintln!("unknown fixture mode {other}");
                std::process::exit(70);
            }
        }
    }

    /// The child's own bound, past its runs' time limits: its parent waits for its end.
    fn end_behind_the_bound() {
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_secs(120));
            eprintln!("the child outlasted its bound");
            std::process::exit(1);
        });
    }

    /// The fixture simulates a host crash after spawning.
    /// The fixture records the leader's process group in the crash registry.
    /// The fixture exits without destructors so the registry record survives the simulated crash.
    fn record_group() {
        let leader: i32 = std::env::var(GROUP_PID_ENV)
            .ok()
            .and_then(|pid| pid.parse().ok())
            .expect("fixture leader pid");
        let nonce = std::env::var(GROUP_NONCE_FIXTURE_ENV).unwrap_or_else(|_| {
            host_runtime::model_execution::subprocess::group_registry::new_group_nonce()
                .expect("fixture group nonce")
        });
        let record =
            host_runtime::model_execution::subprocess::group_registry::GroupRecord::record(
                &state_root(),
                leader,
                &nonce,
            )
            .expect("record leader group");
        drop(record);
        std::process::exit(0);
    }

    /// The startup sweep of run directories in a process of its own, so that a test can run it under `strace`. It prints the sweep's answer.
    fn sweep_run_dirs() {
        use host_runtime::model_execution::subprocess::group_registry::sweep_orphaned_run_dirs;
        match sweep_orphaned_run_dirs(&state_root()) {
            Ok(removed) => println!("removed {removed}"),
            Err(err) => {
                println!("{:?}", err.kind());
                eprintln!("{err}");
            }
        }
    }

    /// The startup sweep of the crash-ownership records in a process of its own, so that a test can stop it under `strace`. It prints the sweep's answer.
    fn sweep_groups() {
        use host_runtime::model_execution::subprocess::group_registry::sweep_orphaned_groups;
        match sweep_orphaned_groups(&state_root()) {
            Ok(killed) => println!("killed {killed}"),
            Err(err) => {
                println!("{:?}", err.kind());
                eprintln!("{err}");
            }
        }
    }

    fn hold_work_dir() {
        end_behind_the_bound();
        let out = out_dir().expect("the holder's out dir");
        let dir = fs::File::open(state_root().path().join("cwd")).expect("the shared directory");
        rustix::fs::flock(&dir, rustix::fs::FlockOperation::LockExclusive).expect("its lock");
        fs::write(out.join("held"), "").expect("the holder's record");
        hang();
    }

    fn out_dir() -> Option<PathBuf> {
        std::env::var_os(OUT_ENV).map(PathBuf::from)
    }

    fn argv() -> Vec<String> {
        std::env::args().skip(1).collect()
    }

    fn flag_value(args: &[String], flag: &str) -> Option<PathBuf> {
        args.iter()
            .position(|arg| arg == flag)
            .and_then(|index| args.get(index + 1))
            .map(PathBuf::from)
    }

    fn mode_bits(path: &Path) -> u32 {
        fs::symlink_metadata(path)
            .map(|meta| meta.permissions().mode() & 0o7777)
            .unwrap_or(0)
    }

    fn is_symlink(path: &Path) -> bool {
        fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink())
    }

    /// The fixture records the child's argv, environment, stdin, cwd, and PID.
    /// The fixture copies and stats the private system-prompt and bundled-hook files.
    /// The fixture records private-file facts before cleanup deletes the files.
    /// Only the child can observe the private files before cleanup.
    fn capture(out: &Path, stdin: &[u8]) {
        let args = argv();
        fs::write(
            out.join("argv.json"),
            serde_json::to_vec(&args).expect("argv serializes"),
        )
        .expect("write argv");
        let env: BTreeMap<String, String> = std::env::vars().collect();
        fs::write(
            out.join("env.json"),
            serde_json::to_vec(&env).expect("env serializes"),
        )
        .expect("write env");
        fs::write(out.join("stdin.bin"), stdin).expect("write stdin");
        fs::write(
            out.join("cwd.txt"),
            std::env::current_dir()
                .expect("cwd")
                .to_string_lossy()
                .as_bytes(),
        )
        .expect("write cwd");
        fs::write(out.join("leader.pid"), std::process::id().to_string()).expect("write pid");

        let mut stats = serde_json::Map::new();
        if let Some(path) = flag_value(&args, "--system-prompt") {
            let _ = fs::copy(&path, out.join("system-prompt.copy"));
            stats.insert("sysprompt_file_mode".into(), mode_bits(&path).into());
            stats.insert("sysprompt_file_symlink".into(), is_symlink(&path).into());
            if let Some(dir) = path.parent() {
                stats.insert("sysprompt_dir_mode".into(), mode_bits(dir).into());
                stats.insert("sysprompt_dir_symlink".into(), is_symlink(dir).into());
            }
        }
        let hook = args
            .iter()
            .enumerate()
            .filter(|(_, arg)| *arg == "--extension")
            .filter_map(|(index, _)| args.get(index + 1))
            .next_back();
        if let Some(hook) = hook {
            let hook = PathBuf::from(hook);
            let _ = fs::copy(&hook, out.join("hook.copy"));
            stats.insert("hook_file_mode".into(), mode_bits(&hook).into());
            stats.insert("hook_file_symlink".into(), is_symlink(&hook).into());
        }
        if let Some(dir) = std::env::var_os("PI_CODING_AGENT_DIR").map(PathBuf::from) {
            let _ = fs::copy(dir.join("settings.json"), out.join("settings.copy"));
        }
        if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
            let is_dir = fs::symlink_metadata(&home).is_ok_and(|meta| meta.is_dir());
            stats.insert("home_is_dir".into(), is_dir.into());
            stats.insert("home_mode".into(), mode_bits(&home).into());
        }
        let entries: Vec<_> = names_in(Path::new("."))
            .iter()
            .map(|name| name.to_string_lossy().into_owned())
            .collect();
        stats.insert("cwd_entries".into(), entries.into());
        let core = rustix::process::getrlimit(rustix::process::Resource::Core);
        stats.insert("core_limit_soft".into(), core.current.into());
        stats.insert("core_limit_hard".into(), core.maximum.into());
        fs::write(
            out.join("stats.json"),
            serde_json::to_vec(&serde_json::Value::Object(stats)).expect("stats serialize"),
        )
        .expect("write stats");
    }

    /// The fixture removes owner write permission from a populated private directory.
    /// The guard's removal then cannot unlink what stands in it, which injects a cleanup failure.
    fn sabotage_cleanup(args: &[String]) {
        let Some(private_file) = flag_value(args, "--system-prompt") else {
            return;
        };
        if let Some(dir) = private_file.parent() {
            let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o555));
        }
    }

    /// The fixture removes the owner write bit from the registry directory holding crash-ownership records.
    /// Removing a file needs write permission on its directory, so the host's record removal fails while the record stays readable.
    fn sabotage_record(args: &[String]) {
        let Some(private_file) = flag_value(args, "--system-prompt") else {
            return;
        };
        // `<registry>/runs/<run dir>/system-prompt.txt` -> `<registry>`.
        if let Some(registry) = private_file
            .parent()
            .and_then(Path::parent)
            .and_then(Path::parent)
        {
            let _ = fs::set_permissions(registry, fs::Permissions::from_mode(0o555));
        }
    }

    fn print_transcript_and_exit() -> ! {
        if let Some(path) = std::env::var_os(TRANSCRIPT_FILE_ENV) {
            let bytes = fs::read(path).expect("read transcript");
            std::io::stdout()
                .write_all(&bytes)
                .expect("write transcript");
        }
        if let Ok(stderr) = std::env::var(STDERR_ENV) {
            eprint!("{stderr}");
        }
        let code = std::env::var(EXIT_ENV)
            .ok()
            .and_then(|value| value.parse::<i32>().ok())
            .unwrap_or(0);
        std::process::exit(code);
    }

    /// The fixture writes and flushes a complete transcript but leaves its pipes open and does not exit.
    /// and flushed, but the leader neither closes its pipes nor exits.
    fn print_transcript_then_hang() -> ! {
        if let Some(path) = std::env::var_os(TRANSCRIPT_FILE_ENV) {
            let bytes = fs::read(path).expect("read transcript");
            let mut stdout = std::io::stdout();
            stdout.write_all(&bytes).expect("write transcript");
            stdout.flush().expect("flush transcript");
        }
        hang();
    }

    /// The fixture replaces stdin with `/dev/null` before printing a complete valid transcript.
    /// /dev/null (closing the prompt pipe's read end) before a complete,
    /// valid transcript is printed and the process exits cleanly.
    fn ignore_stdin_print_transcript() -> ! {
        let devnull = fs::File::open("/dev/null").expect("open /dev/null");
        rustix::stdio::dup2_stdin(&devnull).expect("replace stdin");
        print_transcript_and_exit();
    }

    /// The fixture models credentials under the canonical provider rather than the subscription alias.
    /// The first invocation fails with a credential error.
    /// The retry succeeds only when its marker is present.
    fn alias_auth_retry(out: PathBuf) -> ! {
        let marker = out.join("alias-attempted");
        let lines: Vec<serde_json::Value> = if marker.exists() {
            vec![
                serde_json::json!({"type": "session", "id": "s", "version": "1", "timestamp": 1, "cwd": "/"}),
                serde_json::json!({"type": "agent_start"}),
                serde_json::json!({"type": "message_end", "message": {"role": "assistant", "stopReason": "stop", "content": [{"type": "text", "text": "canonical answer"}]}}),
            ]
        } else {
            fs::write(&marker, b"1").expect("write alias marker");
            vec![
                serde_json::json!({"type": "session", "id": "s", "version": "1", "timestamp": 1, "cwd": "/"}),
                serde_json::json!({"type": "agent_start"}),
                serde_json::json!({"type": "message_end", "message": {"role": "assistant", "stopReason": "error", "errorMessage": "No API key found for provider", "content": []}}),
            ]
        };
        let mut stdout = std::io::stdout();
        for line in lines {
            let bytes = serde_json::to_string(&line).expect("line");
            stdout.write_all(bytes.as_bytes()).expect("write line");
            stdout.write_all(b"\n").expect("write newline");
        }
        std::process::exit(0);
    }

    /// Pi must drain the lingering failed invocation after its error terminal.
    /// The failed alias invocation exhausts the run budget.
    fn alias_auth_retry_lingering(out: PathBuf) -> ! {
        let marker = out.join("alias-attempted");
        if marker.exists() {
            let lines = [
                serde_json::json!({"type": "session", "id": "s", "version": "1", "timestamp": 1, "cwd": "/"}),
                serde_json::json!({"type": "agent_start"}),
                serde_json::json!({"type": "message_end", "message": {"role": "assistant", "stopReason": "stop", "content": [{"type": "text", "text": "canonical answer"}]}}),
            ];
            emit_lines(&lines);
            std::process::exit(0);
        }
        fs::write(&marker, b"1").expect("write alias marker");
        let lines = [
            serde_json::json!({"type": "session", "id": "s", "version": "1", "timestamp": 1, "cwd": "/"}),
            serde_json::json!({"type": "agent_start"}),
            serde_json::json!({"type": "message_end", "message": {"role": "assistant", "stopReason": "error", "errorMessage": "No API key found for provider", "content": []}}),
        ];
        emit_lines(&lines);
        hang();
    }

    /// The host must cancel the error drain on `auto_retry_start` to preserve the retry answer.
    fn error_then_retry_after_grace() -> ! {
        let pause = std::env::var(RETRY_PAUSE_MS_ENV)
            .ok()
            .and_then(|value| value.parse::<u64>().ok())
            .unwrap_or(600);
        // The fixture emits the error terminal before `auto_retry_start` so the host can arm its drain.
        emit_lines(&[
            serde_json::json!({"type": "session", "id": "s", "version": "1", "timestamp": 1, "cwd": "/"}),
            serde_json::json!({"type": "agent_start"}),
            serde_json::json!({"type": "message_end", "message": {"role": "assistant", "stopReason": "error", "errorMessage": "provider overloaded", "content": []}}),
        ]);
        std::thread::sleep(Duration::from_millis(
            std::env::var(RETRY_ANNOUNCE_MS_ENV)
                .ok()
                .and_then(|value| value.parse::<u64>().ok())
                .unwrap_or(50),
        ));
        emit_lines(&[serde_json::json!({"type": "auto_retry_start"})]);
        std::thread::sleep(Duration::from_millis(pause));
        emit_lines(&[
            serde_json::json!({"type": "auto_retry_end"}),
            serde_json::json!({"type": "message_end", "message": {"role": "assistant", "stopReason": "stop", "content": [{"type": "text", "text": "retried answer"}]}}),
        ]);
        std::process::exit(0);
    }

    fn emit_lines(lines: &[serde_json::Value]) {
        let mut stdout = std::io::stdout();
        for line in lines {
            let bytes = serde_json::to_string(line).expect("line");
            stdout.write_all(bytes.as_bytes()).expect("write line");
            stdout.write_all(b"\n").expect("write newline");
        }
        stdout.flush().expect("flush lines");
    }

    fn flood(line: &str, to_stderr: bool) -> ! {
        let stdout = std::io::stdout();
        let stderr = std::io::stderr();
        loop {
            let failed = if to_stderr {
                stderr.lock().write_all(line.as_bytes()).is_err()
            } else {
                stdout.lock().write_all(line.as_bytes()).is_err()
            };
            if failed {
                break;
            }
        }
        // After a write fails, `flood` remains alive until a signal terminates it.
        loop {
            std::thread::sleep(Duration::from_secs(3600));
        }
    }

    /// Children of one backend share an output directory, so each of a pair records in a directory of its own there.
    fn overlap(own: PathBuf) -> ! {
        let name = own.file_name().expect("the child's name");
        fs::write(name, "made up").expect("a file in the working directory");
        if name == "first" {
            fs::write(own.join("recorded"), "").expect("the child's record");
            wait_for_file(&own.join("release"), Duration::from_secs(15));
        }
        print_transcript_and_exit();
    }

    fn leave_files() -> ! {
        for name in ["left", "more", "rest"] {
            fs::create_dir(name).expect("a directory in the working directory");
            fs::write(format!("{name}/file"), "made up").expect("a file in it");
        }
        if let Ok(closed) = std::env::var(CLOSED_ENV) {
            // `HOME` names the run's private directory, which stays where it is closed with a file in it.
            let closed = if closed == "HOME" {
                let home = PathBuf::from(std::env::var_os("HOME").expect("the child's HOME"));
                fs::write(home.join("file"), "made up").expect("a file in the private directory");
                home
            } else {
                closed.into()
            };
            fs::set_permissions(closed, fs::Permissions::from_mode(0o500)).expect("closed");
        }
        print_transcript_and_exit();
    }

    fn hang() -> ! {
        loop {
            std::thread::sleep(Duration::from_secs(3600));
        }
    }

    fn tokio_rt() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("fixture runtime")
    }

    /// The process ignores SIGTERM, forcing the parent to escalate to SIGKILL.
    /// `term-armed` confirms that SIGTERM handling is installed; each handler invocation writes `got-sigterm`.
    fn hang_ignore_term(out: Option<PathBuf>) -> ! {
        let rt = tokio_rt();
        rt.block_on(async move {
            let mut term =
                tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
                    .expect("signal stream");
            if let Some(out) = &out {
                let _ = fs::write(out.join("term-armed"), b"1");
            }
            loop {
                term.recv().await;
                if let Some(out) = &out {
                    let _ = fs::write(out.join("got-sigterm"), b"1");
                }
            }
        });
        unreachable!("ignore-term loop never returns");
    }

    /// Group termination must kill both processes.
    fn spawn_grandchild_then_hang(out: PathBuf) -> ! {
        // The leader outlives the grandchild's exit so the SIGKILL sweep cannot race the grandchild's marker write.
        let rt = tokio_rt();
        rt.block_on(async move {
            let mut term =
                tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
                    .expect("leader signal stream");
            let mut child = tokio::process::Command::new(std::env::current_exe().expect("self"))
                .env(FIXTURE_MODE_ENV, "grandchild")
                .env(OUT_ENV, &out)
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
                .expect("spawn grandchild");
            fs::write(
                out.join("grandchild.pid"),
                child.id().expect("grandchild pid").to_string(),
            )
            .expect("write pid");
            term.recv().await;
            let _ = child.wait().await;
        });
        std::process::exit(0);
    }

    fn harness() {
        // The transcript-only mode must bypass stdin draining because it never consumes the prompt.
        if std::env::var(BEHAVIOR_ENV).as_deref() == Ok("ignore_stdin_print_transcript") {
            ignore_stdin_print_transcript();
        }
        let mut stdin = Vec::new();
        std::io::stdin()
            .read_to_end(&mut stdin)
            .expect("read stdin");
        let mut out = out_dir();
        if std::env::var(BEHAVIOR_ENV).as_deref() == Ok("overlap") {
            out = out.map(|out| {
                let first = out.join("first");
                match fs::create_dir(&first) {
                    Ok(()) => first,
                    Err(_) => {
                        let second = out.join("second");
                        fs::create_dir(&second).expect("a record of its own");
                        second
                    }
                }
            });
        }
        if let Some(out) = &out {
            capture(out, &stdin);
        }
        if std::env::var_os(SABOTAGE_ENV).is_some() {
            sabotage_cleanup(&argv());
        }
        if std::env::var_os(SABOTAGE_RECORD_ENV).is_some() {
            sabotage_record(&argv());
        }
        match std::env::var(BEHAVIOR_ENV).as_deref() {
            Ok(behavior @ ("flood_stdout" | "flood_stderr")) => {
                let secret = std::env::var(SECRET_ENV).unwrap_or_default();
                let line = format!("{{\"type\":\"noise\",\"secret\":\"{secret}\"}}\n");
                flood(&line, behavior == "flood_stderr");
            }
            Ok("flood_message_update") => {
                let secret = std::env::var(SECRET_ENV).unwrap_or_default();
                let line = format!(
                    "{{\"type\":\"message_update\",\"message\":{{\"role\":\"assistant\",\"content\":[{{\"type\":\"text\",\"text\":\"{secret}\"}}]}}}}\n"
                );
                flood(&line, false);
            }
            Ok("hang") => hang(),
            Ok("overlap") => overlap(out.expect("overlapping runs need an out dir")),
            Ok("leave_files") => leave_files(),
            Ok("transcript_then_hang") => print_transcript_then_hang(),
            Ok("alias_auth_retry") => {
                alias_auth_retry(out.expect("alias fixture needs an out dir"));
            }
            Ok("alias_auth_retry_lingering") => {
                alias_auth_retry_lingering(out.expect("alias fixture needs an out dir"));
            }
            Ok("error_then_retry_after_grace") => error_then_retry_after_grace(),
            Ok("hang_ignore_term") => hang_ignore_term(out),
            Ok("grandchild_hang") => {
                spawn_grandchild_then_hang(out.expect("grandchild fixtures need an out dir"));
            }
            _ => print_transcript_and_exit(),
        }
    }

    /// The marker distinguishes group-wide SIGTERM delivery from delivery to only the leader.
    fn grandchild() {
        let out = PathBuf::from(std::env::var_os(OUT_ENV).expect("grandchild out dir"));
        let rt = tokio_rt();
        rt.block_on(async move {
            let mut term =
                tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
                    .expect("signal stream");
            let _ = fs::write(out.join("grandchild-ready"), b"1");
            term.recv().await;
            let _ = fs::write(out.join("grandchild-sigterm"), b"1");
        });
    }
}

// ---------------------------------------------------------------------------
// Test-side helpers.
// ---------------------------------------------------------------------------

fn rt() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("test runtime")
}

fn os(value: &str) -> OsString {
    OsString::from(value)
}

fn fixture_exe() -> PathBuf {
    std::env::current_exe().expect("test executable")
}

fn closure_node(
    path: &str,
    source_root: &str,
    source_path: &str,
    kind: NodeKind,
    source: &Path,
) -> ClosureNode {
    let bytes = fs::read(source).expect("closure source");
    ClosureNode {
        path: path.to_owned(),
        source_root: source_root.to_owned(),
        source_path: source_path.to_owned(),
        kind,
        mode: if matches!(kind, NodeKind::Executable | NodeKind::Interpreter) {
            0o700
        } else {
            0o600
        },
        size_bytes: bytes.len() as u64,
        sha256: format!("{:x}", Sha256::digest(bytes)),
        dependencies: Vec::new(),
    }
}

fn fixture_closure(
    setup: &RunSetup,
    harness: &str,
    provider_extensions: &[PathBuf],
) -> Arc<host_runtime::harness_closure::ValidatedHarnessClosure> {
    static OPENCODE: OnceLock<Arc<host_runtime::harness_closure::ValidatedHarnessClosure>> =
        OnceLock::new();
    static PI: OnceLock<Arc<host_runtime::harness_closure::ValidatedHarnessClosure>> =
        OnceLock::new();

    if provider_extensions.is_empty() {
        let cache = match harness {
            "opencode" => &OPENCODE,
            "pi" => &PI,
            other => panic!("unsupported fixture harness {other}"),
        };
        return Arc::clone(
            cache.get_or_init(|| fixture_closure_uncached(setup, harness, provider_extensions)),
        );
    }
    fixture_closure_uncached(setup, harness, provider_extensions)
}

fn fixture_closure_uncached(
    setup: &RunSetup,
    harness: &str,
    provider_extensions: &[PathBuf],
) -> Arc<host_runtime::harness_closure::ValidatedHarnessClosure> {
    struct SharedFixture {
        source: PathBuf,
        store: PathBuf,
    }
    static SHARED: OnceLock<SharedFixture> = OnceLock::new();
    let shared = provider_extensions.is_empty().then(|| {
        SHARED.get_or_init(|| {
            let root = tempfile::tempdir().expect("shared closure fixture").keep();
            SHARED_FIXTURE_ROOT.get_or_init(|| root.clone());
            let source = root.join("source");
            fs::create_dir(&source).expect("shared closure source");
            fs::write(source.join("pi-entry.mjs"), b"// fixture entrypoint")
                .expect("shared fixture entrypoint");
            SharedFixture {
                source,
                store: root.join("store"),
            }
        })
    });
    let executable = fixture_exe();
    let executable_root = executable.parent().expect("fixture parent").to_path_buf();
    let executable_name = executable
        .file_name()
        .expect("fixture file name")
        .to_string_lossy()
        .into_owned();
    let mut source_roots = BTreeMap::from([("runtime".to_owned(), executable_root.clone())]);
    let mut nodes = vec![closure_node(
        "bin/runtime",
        "runtime",
        &executable_name,
        if harness == "opencode" {
            NodeKind::Executable
        } else {
            NodeKind::Interpreter
        },
        &executable,
    )];
    let (executable_node, interpreter_node, entrypoint_node) = if harness == "opencode" {
        (Some("bin/runtime".to_owned()), None, None)
    } else {
        let pi_source = shared
            .map(|fixture| fixture.source.clone())
            .unwrap_or_else(|| setup.scratch.path().to_path_buf());
        let entrypoint = pi_source.join("pi-entry.mjs");
        if shared.is_none() {
            fs::write(&entrypoint, b"// fixture entrypoint").expect("fixture entrypoint");
        }
        source_roots.insert("pi".to_owned(), pi_source);
        nodes.push(closure_node(
            "node_modules/pi/entry.mjs",
            "pi",
            "pi-entry.mjs",
            NodeKind::Module,
            &entrypoint,
        ));
        (
            None,
            Some("bin/runtime".to_owned()),
            Some("node_modules/pi/entry.mjs".to_owned()),
        )
    };
    let mut extensions = Vec::new();
    for (index, extension) in provider_extensions.iter().enumerate() {
        let root = format!("extension-{index}");
        let path = format!("node_modules/provider/{index}.mjs");
        source_roots.insert(
            root.clone(),
            extension.parent().expect("extension parent").to_path_buf(),
        );
        nodes.push(closure_node(
            &path,
            &root,
            &extension
                .file_name()
                .expect("extension file name")
                .to_string_lossy(),
            NodeKind::Extension,
            extension,
        ));
        extensions.push(path);
    }
    nodes.sort_by(|left, right| left.path.cmp(&right.path));
    let source_root_names = source_roots.keys().cloned().collect();
    let manifest = ClosureManifest {
        schema: "eidnara.host-harness-closure/v1".to_owned(),
        harness: harness.to_owned(),
        package: format!("fixture-{harness}"),
        version: "1.0.0".to_owned(),
        argument_variant: "run_prompt".to_owned(),
        source_roots: source_root_names,
        executable: executable_node,
        interpreter: interpreter_node,
        entrypoint: entrypoint_node,
        extensions,
        nodes,
    };
    let store_root = shared
        .map(|fixture| fixture.store.clone())
        .unwrap_or_else(|| setup.out.path().join("closure-store"));
    let store = HarnessClosureStore::open(&store_root).expect("closure store");
    Arc::new(
        store
            .materialize(
                &ClosureCandidate {
                    manifest,
                    source_roots,
                },
                &BTreeSet::new(),
            )
            .expect("fixture closure"),
    )
}

fn fixture_snapshot(extra: &[(&str, &str)]) -> EnvSnapshot {
    // Each value names its row, so no provider's key equals another's.
    let row = |name: &str| {
        let controls = serde_json::json!({
            "credential": CREDENTIAL_SENTINEL,
            "vars": extra.iter().copied().collect::<BTreeMap<_, _>>(),
            "row": name,
        });
        (os(name), os(&controls.to_string()))
    };
    let vars = vec![
        row("ANTHROPIC_API_KEY"),
        row("GEMINI_API_KEY"),
        row("OPENAI_API_KEY"),
        (os("EIDNARA_MODULE_ID"), os("host-identity")),
        (os("EIDNARA_LAUNCH_NONCE"), os("host-nonce")),
    ];
    EnvSnapshot::capture_from(vars).expect("fixture snapshot within the bound")
}

fn collecting_sink() -> (EventSink, Arc<Mutex<Vec<BackendEvent>>>) {
    let store: Arc<Mutex<Vec<BackendEvent>>> = Arc::new(Mutex::new(Vec::new()));
    let sink_store = Arc::clone(&store);
    let sink = EventSink::new(Arc::new(move |event| {
        sink_store.lock().expect("sink store").push(event);
        SinkStatus::Accepted
    }));
    (sink, store)
}

fn request(
    _project_root: &Path,
    harness: Harness,
    model: &str,
    system: Option<&str>,
) -> BackendRequest {
    let (provider, model) = model.split_once('/').expect("canonical model");
    BackendRequest {
        prompt: PROMPT_SENTINEL.to_owned(),
        system: system.map(ToOwned::to_owned),
        provider: provider.to_owned(),
        model: model.to_owned(),
        max_output_tokens: 32_000,
        harness,
        session: "session-1".to_owned(),
        run_id: "run-1".to_owned(),
    }
}

fn quick_limits() -> SubprocessLimits {
    let run_timeout = Duration::from_secs(20);
    SubprocessLimits {
        run_timeout,
        // The grace also bounds the start of a run's registrar and the removal of its record, which a slow host can hold
        // up for seconds. So no clock ahead of the run's own ends either.
        termination_grace: run_timeout,
        drain_grace: Duration::from_secs(2),
        max_stdout_bytes: 4 * 1024 * 1024,
        max_streamed_stdout_bytes:
            host_runtime::model_execution::config::MAX_BACKEND_STREAMED_STDOUT_BYTES,
        max_stderr_bytes: 64 * 1024,
    }
}

fn write_transcript(dir: &Path, name: &str, lines: &[serde_json::Value]) -> PathBuf {
    let mut bytes = Vec::new();
    for line in lines {
        bytes.extend_from_slice(serde_json::to_string(line).expect("line").as_bytes());
        bytes.push(b'\n');
    }
    let path = dir.join(name);
    fs::write(&path, bytes).expect("write transcript");
    path
}

fn opencode_success_lines(text: &str) -> Vec<serde_json::Value> {
    vec![
        serde_json::json!({"type": "step_start", "timestamp": 1, "sessionID": "ses_x", "part": {"type": "step-start"}}),
        serde_json::json!({"type": "text", "timestamp": 2, "sessionID": "ses_x", "part": {"type": "text", "text": text}}),
        serde_json::json!({"type": "step_finish", "timestamp": 3, "sessionID": "ses_x", "part": {"type": "step-finish", "reason": "stop", "tokens": {"input": 1, "output": 2}}}),
    ]
}

fn pi_success_lines(text: &str, stop_reason: &str) -> Vec<serde_json::Value> {
    vec![
        serde_json::json!({"type": "session", "id": "s", "version": "1", "timestamp": 1, "cwd": "/"}),
        serde_json::json!({"type": "agent_start"}),
        serde_json::json!({"type": "turn_start"}),
        serde_json::json!({"type": "message_start", "message": {"role": "assistant", "content": []}}),
        serde_json::json!({"type": "message_end", "message": {"role": "assistant", "stopReason": stop_reason, "content": [{"type": "text", "text": text}]}}),
        serde_json::json!({"type": "turn_end"}),
        // Pi print-mode stdout ends at the terminal assistant `message_end`; it emits no `agent_end`.
    ]
}

fn pi_error_lines(error_message: &str) -> Vec<serde_json::Value> {
    vec![
        serde_json::json!({"type": "session", "id": "s", "version": "1", "timestamp": 1, "cwd": "/"}),
        serde_json::json!({"type": "agent_start"}),
        serde_json::json!({"type": "message_end", "message": {"role": "assistant", "stopReason": "error", "errorMessage": error_message, "content": []}}),
    ]
}

struct RunSetup {
    out: tempfile::TempDir,
    project: tempfile::TempDir,
    scratch: tempfile::TempDir,
}

impl RunSetup {
    fn new() -> Self {
        let setup = Self {
            out: tempfile::tempdir().expect("out dir"),
            project: tempfile::tempdir().expect("project dir"),
            scratch: tempfile::tempdir().expect("scratch dir"),
        };
        for dir in [&setup.out, &setup.project, &setup.scratch] {
            fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700))
                .expect("private test directory");
        }
        setup
    }

    fn base_vars(&self) -> Vec<(String, String)> {
        vec![(
            OUT_ENV.to_owned(),
            self.out.path().to_string_lossy().into_owned(),
        )]
    }

    fn snapshot(&self, extra: &[(&str, &str)]) -> EnvSnapshot {
        let mut vars: Vec<(&str, &str)> = Vec::new();
        let base = self.base_vars();
        for (name, value) in &base {
            vars.push((name.as_str(), value.as_str()));
        }
        vars.extend_from_slice(extra);
        fixture_snapshot(&vars)
    }

    fn argv(&self) -> Vec<String> {
        serde_json::from_slice(&fs::read(self.out.path().join("argv.json")).expect("argv"))
            .expect("argv json")
    }

    fn env(&self) -> BTreeMap<String, String> {
        serde_json::from_slice(&fs::read(self.out.path().join("env.json")).expect("env"))
            .expect("env json")
    }

    fn stdin(&self) -> Vec<u8> {
        fs::read(self.out.path().join("stdin.bin")).expect("stdin")
    }

    fn stats(&self) -> serde_json::Value {
        serde_json::from_slice(&fs::read(self.out.path().join("stats.json")).expect("stats"))
            .expect("stats json")
    }
}

fn opencode_backend(setup: &RunSetup, extra: &[(&str, &str)]) -> OpenCodeBackend {
    opencode_backend_with_limits(setup, extra, quick_limits())
}

fn opencode_backend_with_limits(
    setup: &RunSetup,
    extra: &[(&str, &str)],
    limits: SubprocessLimits,
) -> OpenCodeBackend {
    opencode_backend_of(setup, &state_root(), extra, limits)
}

fn opencode_backend_under(
    setup: &RunSetup,
    root: &StateRoot,
    extra: &[(&str, &str)],
) -> OpenCodeBackend {
    opencode_backend_of(setup, root, extra, quick_limits())
}

fn opencode_backend_of(
    setup: &RunSetup,
    root: &StateRoot,
    extra: &[(&str, &str)],
    limits: SubprocessLimits,
) -> OpenCodeBackend {
    let closure = fixture_closure(setup, "opencode", &[]);
    OpenCodeBackend::with_limits(
        OpenCodeRuntime {
            closure,
            executable_node: "bin/runtime".to_owned(),
        },
        setup.snapshot(extra),
        root.clone(),
        limits,
    )
}

fn pi_backend(
    setup: &RunSetup,
    extra: &[(&str, &str)],
    provider_extensions: Vec<PathBuf>,
    thinking: Option<&str>,
) -> PiBackend {
    pi_backend_with_limits(setup, extra, provider_extensions, thinking, quick_limits())
}

fn pi_backend_with_limits(
    setup: &RunSetup,
    extra: &[(&str, &str)],
    provider_extensions: Vec<PathBuf>,
    thinking: Option<&str>,
    limits: SubprocessLimits,
) -> PiBackend {
    pi_backend_of(
        setup,
        &state_root(),
        extra,
        provider_extensions,
        thinking,
        limits,
    )
}

fn pi_backend_of(
    setup: &RunSetup,
    root: &StateRoot,
    extra: &[(&str, &str)],
    provider_extensions: Vec<PathBuf>,
    thinking: Option<&str>,
    limits: SubprocessLimits,
) -> PiBackend {
    let closure = fixture_closure(setup, "pi", &provider_extensions);
    PiBackend::with_limits(
        PiRuntimeDescriptor {
            closure,
            interpreter_node: "bin/runtime".to_owned(),
            entrypoint_node: "node_modules/pi/entry.mjs".to_owned(),
            provider_extension_nodes: provider_extensions
                .iter()
                .enumerate()
                .map(|(index, _)| format!("node_modules/provider/{index}.mjs"))
                .collect(),
        },
        setup.snapshot(extra),
        root.clone(),
        thinking.map(ToOwned::to_owned),
        limits,
    )
}

fn execute(
    backend: &dyn LlmExecutionBackend,
    request: BackendRequest,
) -> (BackendTerminal, Vec<BackendEvent>) {
    execute_with_cancel(backend, request, &CancellationToken::new())
}

fn execute_with_cancel(
    backend: &dyn LlmExecutionBackend,
    request: BackendRequest,
    cancel: &CancellationToken,
) -> (BackendTerminal, Vec<BackendEvent>) {
    let (sink, store) = collecting_sink();
    let terminal = rt().block_on(backend.execute(request, sink, cancel.clone()));
    let events = store.lock().expect("events").clone();
    (terminal, events)
}

fn failed(terminal: &BackendTerminal) -> &host_runtime::model_execution::backend::BackendError {
    match terminal {
        BackendTerminal::Failed(error) => error,
        other => panic!("expected a failed terminal, got {other:?}"),
    }
}

fn assert_process_gone(pid: u32) {
    let Some(pid) = rustix::process::Pid::from_raw(i32::try_from(pid).expect("pid fits")) else {
        return;
    };
    for _ in 0..200 {
        if rustix::process::test_kill_process(pid).is_err() {
            return;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("process {pid:?} is still alive");
}

/// A zero-retry probe avoids treating a reaped leader's recycled PID as alive.
fn assert_leader_already_reaped(pid: u32) {
    let Some(pid) = rustix::process::Pid::from_raw(i32::try_from(pid).expect("pid fits")) else {
        return;
    };
    assert!(
        rustix::process::test_kill_process(pid).is_err(),
        "leader {pid:?} still observable after the lifecycle call returned"
    );
}

fn read_pid(path: &Path) -> u32 {
    fs::read_to_string(path)
        .expect("pid file")
        .trim()
        .parse()
        .expect("pid parses")
}

fn wait_for_file(path: &Path, budget: Duration) {
    let deadline = Instant::now() + budget;
    while !path.exists() {
        assert!(Instant::now() < deadline, "file {path:?} never appeared");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The guard restores the process umask on drop so a panicking test cannot affect later sequential tests.
struct UmaskGuard {
    previous: rustix::fs::Mode,
}

impl UmaskGuard {
    #[cfg(target_os = "macos")]
    fn set(mask: u32) -> Self {
        let mask = u16::try_from(mask).expect("test umask fits mode_t");
        Self {
            previous: rustix::process::umask(rustix::fs::Mode::from_raw_mode(mask)),
        }
    }

    #[cfg(not(target_os = "macos"))]
    fn set(mask: u32) -> Self {
        Self {
            previous: rustix::process::umask(rustix::fs::Mode::from_raw_mode(mask)),
        }
    }
}

impl Drop for UmaskGuard {
    fn drop(&mut self) {
        rustix::process::umask(self.previous);
    }
}

/// The cleanup-failure test leaves the private directory inaccessible; recover it through the captured `--system-prompt` value.
fn repair_sabotaged_dir(setup: &RunSetup) {
    let args = setup.argv();
    let private_file = args
        .iter()
        .position(|arg| arg == "--system-prompt")
        .and_then(|index| args.get(index + 1))
        .map(PathBuf::from)
        .expect("system prompt path captured");
    let dir = private_file.parent().expect("private dir").to_path_buf();
    let _ = fs::set_permissions(&dir, fs::Permissions::from_mode(0o700));
    let _ = fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------------------
// ---------------------------------------------------------------------------

fn opencode_argv_env_stdin_contract() {
    let setup = RunSetup::new();
    let transcript = write_transcript(
        setup.scratch.path(),
        "success.ndjson",
        &opencode_success_lines("Hello from fixture"),
    );
    let backend = opencode_backend(
        &setup,
        &[(TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy())],
    );
    let request = request(
        setup.project.path(),
        Harness::OpenCode,
        "anthropic/claude-test",
        Some(SYSTEM_SENTINEL),
    );
    let (terminal, events) = execute(&backend, request);
    assert_eq!(
        terminal,
        BackendTerminal::Completed {
            finish_reason: FinishReason::Completed
        }
    );
    assert_eq!(
        events,
        vec![
            BackendEvent::HarnessDispatch {
                harness: Harness::OpenCode,
            },
            BackendEvent::AssistantText {
                text: "Hello from fixture".to_owned(),
                finish_reason: None,
            },
        ]
    );

    // Exact argv: the host owns the complete fixed argument surface.
    assert_eq!(
        setup.argv(),
        vec![
            "run",
            "--model",
            "anthropic/claude-test",
            "--agent",
            OPENCODE_MODEL_EXECUTION_AGENT,
            "--format",
            "json",
            "--title",
            OPENCODE_MODEL_EXECUTION_AGENT,
        ]
    );

    let env = setup.env();
    let db = PathBuf::from(env.get("OPENCODE_DB").expect("isolated db"));
    assert_eq!(db.file_name().and_then(|n| n.to_str()), Some("opencode.db"));
    let private_dir = db.parent().expect("db parent");
    assert!(
        private_dir
            .file_name()
            .and_then(|n| n.to_str())
            .expect("dir name")
            .starts_with("model_execution-opencode-"),
        "db must live in the per-run private dir: {private_dir:?}"
    );
    assert!(
        !private_dir.exists(),
        "the private dir must be cleaned up after the run"
    );
    // The settings against a project's config, a published session, the fetch of the model list and
    // the question to the npm registry.
    for (name, expected) in [
        ("OPENCODE_DISABLE_PROJECT_CONFIG", "1"),
        ("OPENCODE_DISABLE_SHARE", "1"),
        ("OPENCODE_DISABLE_MODELS_FETCH", "1"),
        ("npm_config_offline", "true"),
    ] {
        let value = env.get(name).map(String::as_str);
        assert_eq!(value, Some(expected), "{name}");
    }
    assert_eq!(
        env.get(EIDNARA_MODEL_EXECUTION_CHILD_ENV)
            .map(String::as_str),
        Some("1")
    );
    assert_eq!(
        env.get("ANTHROPIC_API_KEY").map(String::as_str),
        Some(CREDENTIAL_SENTINEL),
        "provider credentials from the startup snapshot must reach the child"
    );
    assert!(!env.contains_key("GOOGLE_GENERATIVE_AI_API_KEY"));
    assert!(!env.contains_key("EIDNARA_MODULE_ID"));
    assert!(!env.contains_key("EIDNARA_LAUNCH_NONCE"));

    let config: serde_json::Value =
        serde_json::from_str(env.get("OPENCODE_CONFIG_CONTENT").expect("inline config"))
            .expect("config parses");
    let agent = &config["agent"][OPENCODE_MODEL_EXECUTION_AGENT];
    assert_eq!(agent["mode"], "primary");
    assert_eq!(agent["tools"], serde_json::json!({"*": false}));
    assert_eq!(agent["prompt"], SYSTEM_SENTINEL);
    assert!(agent.get("temperature").is_none());
    assert_eq!(
        config["provider"]["anthropic"]["models"]["claude-test"]["limit"]["output"],
        32_000
    );

    assert_eq!(setup.stdin(), PROMPT_SENTINEL.as_bytes());
    let cwd = fs::read_to_string(setup.out.path().join("cwd.txt")).expect("cwd");
    assert_eq!(PathBuf::from(cwd), state_root().path().join("cwd"));
    assert_eq!(
        env.get("HOME").map(PathBuf::from).as_deref(),
        Some(private_dir)
    );
    assert_eq!(
        private_dir.parent(),
        Some(state_root().path().join("runs").as_path())
    );
    let stats = setup.stats();
    assert_eq!(stats["home_is_dir"], true);
    assert_eq!(stats["home_mode"], 0o700);
    assert_eq!(stats["core_limit_soft"], 0);
    assert_eq!(stats["core_limit_hard"], 0);
}

/// The working directory, the `HOME` and the database that a child recorded.
fn recorded_dirs(out: &Path) -> (PathBuf, PathBuf, PathBuf) {
    let env: BTreeMap<String, String> =
        serde_json::from_slice(&fs::read(out.join("env.json")).expect("env")).expect("env json");
    (
        fs::read_to_string(out.join("cwd.txt")).expect("cwd").into(),
        env.get("HOME").expect("HOME").into(),
        env.get("OPENCODE_DB").expect("OPENCODE_DB").into(),
    )
}

/// A state root of one case alone, for a case that puts something into it.
fn own_state_root() -> (tempfile::TempDir, StateRoot) {
    let data_dir = tempfile::tempdir().expect("data dir");
    fs::set_permissions(data_dir.path(), fs::Permissions::from_mode(0o700))
        .expect("private data dir");
    let root = StateRoot::resolve(Some(data_dir.path())).expect("state root");
    (data_dir, root)
}

/// Rejects a run that starts in its private directory, and one that shares its `HOME` or database.
fn opencode_runs_share_one_working_directory() {
    let setup = RunSetup::new();
    let transcript = write_transcript(
        setup.scratch.path(),
        "success.ndjson",
        &opencode_success_lines("hi"),
    );
    let backend = opencode_backend(
        &setup,
        &[(TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy())],
    );
    let run = || {
        let request = request(
            setup.project.path(),
            Harness::OpenCode,
            "anthropic/claude",
            Some(SYSTEM_SENTINEL),
        );
        let (terminal, _) = execute(&backend, request);
        assert!(matches!(terminal, BackendTerminal::Completed { .. }));
        recorded_dirs(setup.out.path())
    };
    let (first_cwd, first_home, first_db) = run();
    let (second_cwd, second_home, second_db) = run();
    assert_eq!(first_cwd, second_cwd);
    assert_ne!(first_home, second_home);
    assert_ne!(first_db, second_db);
}

/// The whole second run lies within the first, and each child leaves a file. Rejects two runs in one directory, a second run that waits or takes the first one's file, a file that outlives its run in either place, and a run beside another that asks for no core-file limit.
fn opencode_run_beside_another_starts_in_its_private_directory() {
    let (_data_dir, root) = own_state_root();
    let setup = RunSetup::new();
    let transcript = write_transcript(
        setup.scratch.path(),
        "success.ndjson",
        &opencode_success_lines("hi"),
    );
    let backend = opencode_backend_under(
        &setup,
        &root,
        &[
            (TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy()),
            (BEHAVIOR_ENV, "overlap"),
        ],
    );
    let run = || {
        let request = request(
            setup.project.path(),
            Harness::OpenCode,
            "anthropic/claude",
            Some(SYSTEM_SENTINEL),
        );
        backend.execute(request, collecting_sink().0, CancellationToken::new())
    };
    let out = setup.out.path();
    let shared = root.path().join("cwd");
    let beside = rt().block_on(async {
        let first = tokio::spawn(run());
        let recorded = out.join("first/recorded");
        tokio::task::spawn_blocking(move || wait_for_file(&recorded, Duration::from_secs(10)))
            .await
            .expect("the first child records itself");
        completes(tokio::spawn(run())).await;
        let beside = names_in(&shared);
        fs::write(out.join("first/release"), "").expect("the first child's release");
        completes(first).await;
        beside
    });
    let (first_cwd, first_home, _) = recorded_dirs(&out.join("first"));
    let (second_cwd, second_home, _) = recorded_dirs(&out.join("second"));
    assert_eq!(first_cwd, shared);
    assert_eq!(second_cwd, second_home);
    assert_ne!(first_home, second_home);
    let second_found = fs::read(out.join("second/stats.json")).expect("stats");
    let second_found: serde_json::Value = serde_json::from_slice(&second_found).expect("stats");
    assert_eq!(second_found["cwd_entries"], serde_json::json!([]));
    assert_eq!(second_found["core_limit_soft"], 0);
    assert_eq!(second_found["core_limit_hard"], 0);
    assert_eq!(beside, ["first"]);
    assert_eq!(names_in(&shared), [""; 0]);
    assert!(!second_home.exists());
}

async fn completes(run: tokio::task::JoinHandle<BackendTerminal>) {
    let ended = tokio::time::timeout(Duration::from_secs(10), run).await;
    let terminal = ended.expect("the run ends").expect("the run's task");
    assert!(
        matches!(terminal, BackendTerminal::Completed { .. }),
        "{terminal:?}"
    );
}

/// Rejects a run that lets its child find what stands there, one that leaves what its child wrote, and one that follows a link.
fn opencode_runs_start_in_an_empty_working_directory_and_leave_it_empty() {
    let (_data_dir, root) = own_state_root();
    let shared = root.path().join("cwd");
    let plugins = shared.join(".opencode/plugins");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&plugins)
        .expect("planted directories");
    fs::write(plugins.join("made-up.js"), "made up").expect("planted file");
    let elsewhere = tempfile::tempdir().expect("link target");
    fs::write(elsewhere.path().join("kept"), "made up").expect("a file behind the link");
    std::os::unix::fs::symlink(elsewhere.path(), shared.join("link")).expect("planted link");

    let setup = RunSetup::new();
    let transcript = write_transcript(
        setup.scratch.path(),
        "success.ndjson",
        &opencode_success_lines("hi"),
    );
    let backend = opencode_backend_under(
        &setup,
        &root,
        &[
            (TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy()),
            (BEHAVIOR_ENV, "leave_files"),
        ],
    );
    let run = || {
        let request = request(
            setup.project.path(),
            Harness::OpenCode,
            "anthropic/claude",
            Some(SYSTEM_SENTINEL),
        );
        execute(&backend, request).0
    };
    let terminal = run();
    assert!(
        matches!(terminal, BackendTerminal::Completed { .. }),
        "{terminal:?}"
    );
    assert_eq!(setup.stats()["cwd_entries"], serde_json::json!([]));
    assert_eq!(names_in(&shared), [""; 0]);
    assert_eq!(names_in(elsewhere.path()), ["kept"]);
}

/// One of three directories that the child leaves cannot be emptied, each in its turn, since the listing gives them in no order. Rejects a run that passes such an entry over on its way out or in, one that leaves the other two for it, and one that counts the failure where the shutdown of the root does not read it.
fn opencode_run_that_cannot_empty_the_working_directory_fails() {
    for closed in ["left", "more", "rest"] {
        let (_data_dir, root) = own_state_root();
        let setup = RunSetup::new();
        let transcript = write_transcript(
            setup.scratch.path(),
            "success.ndjson",
            &opencode_success_lines("hi"),
        );
        let backend = Arc::new(opencode_backend_under(
            &setup,
            &root,
            &[
                (TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy()),
                (BEHAVIOR_ENV, "leave_files"),
                (CLOSED_ENV, closed),
            ],
        ));
        let run = || {
            let request = request(
                setup.project.path(),
                Harness::OpenCode,
                "anthropic/claude",
                Some(SYSTEM_SENTINEL),
            );
            execute(&*backend, request).0
        };
        let behind = run();
        fs::remove_file(setup.out.path().join("cwd.txt")).expect("the first child's record");
        let ahead = run();
        let shared = root.path().join("cwd");
        let left = names_in(&shared);
        fs::set_permissions(shared.join(closed), fs::Permissions::from_mode(0o700))
            .expect("opened directory");
        let error = failed(&behind);
        assert_eq!(error.class, ErrorClass::Transient);
        assert!(
            error.message.contains("cleanup failed"),
            "{}",
            error.message
        );
        assert_eq!(left, [closed]);
        assert_eq!(failed(&ahead).class, ErrorClass::Permanent);
        assert!(!setup.out.path().join("cwd.txt").exists());
        let component = ModelExecutionComponent::new(backend.clone(), root.clone());
        let reported = rt()
            .block_on(CompositeComponent::shutdown(&component))
            .expect_err("the entry that stayed behind the first run is reported");
        let one = "1 run(s) could not remove their private run files";
        assert!(reported.0.starts_with(one), "{reported}");
    }
}

/// A run under `root` that ends well and leaves nothing: the working directory and the `HOME` of its child.
fn plain_opencode_run(setup: &RunSetup, root: &StateRoot) -> (PathBuf, PathBuf) {
    let transcript = write_transcript(
        setup.scratch.path(),
        "plain.ndjson",
        &opencode_success_lines("hi"),
    );
    let backend = opencode_backend_under(
        setup,
        root,
        &[(TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy())],
    );
    let request = request(
        setup.project.path(),
        Harness::OpenCode,
        "anthropic/claude",
        Some(SYSTEM_SENTINEL),
    );
    let (terminal, _) = execute(&backend, request);
    assert!(
        matches!(terminal, BackendTerminal::Completed { .. }),
        "{terminal:?}"
    );
    let (cwd, home, _) = recorded_dirs(setup.out.path());
    (cwd, home)
}

/// A run that fails with its child proven gone: the child ends with status 1, the run is cancelled while its child lives, or the run's private directory cannot be removed. What the child left in the shared directory goes with the run, and the next run has the directory. Rejects a run that empties the directory behind a child that ended well alone, one that passes the emptying over behind a failed cleanup of its private directory, and one that keeps the lock behind a failure.
fn opencode_run_that_fails_leaves_the_working_directory_empty_for_the_next() {
    for case in ["status 1", "cancelled", "private directory stays"] {
        let (_data_dir, root) = own_state_root();
        let shared = root.path().join("cwd");
        let setup = RunSetup::new();
        let transcript = write_transcript(
            setup.scratch.path(),
            "success.ndjson",
            &opencode_success_lines("hi"),
        );
        let transcript = transcript.to_string_lossy();
        let child: &[(&str, &str)] = match case {
            "status 1" => &[(BEHAVIOR_ENV, "leave_files"), (EXIT_ENV, "1")],
            "cancelled" => &[(BEHAVIOR_ENV, "overlap")],
            _ => &[(BEHAVIOR_ENV, "leave_files"), (CLOSED_ENV, "HOME")],
        };
        let extra = [&[(TRANSCRIPT_FILE_ENV, &*transcript)], child].concat();
        let backend = opencode_backend_under(&setup, &root, &extra);
        let request = request(
            setup.project.path(),
            Harness::OpenCode,
            "anthropic/claude",
            Some(SYSTEM_SENTINEL),
        );
        let cancel = CancellationToken::new();
        let recorded = setup.out.path().join("first/recorded");
        let canceller = (case == "cancelled").then(|| {
            let cancel = cancel.clone();
            std::thread::spawn(move || {
                wait_for_file(&recorded, Duration::from_secs(10));
                cancel.cancel();
            })
        });
        let (terminal, _) = execute_with_cancel(&backend, request, &cancel);
        if let Some(canceller) = canceller {
            canceller.join().expect("the child records itself");
        }
        let left = names_in(&shared);
        if case == "private directory stays" {
            let (_, home, _) = recorded_dirs(setup.out.path());
            fs::set_permissions(&home, fs::Permissions::from_mode(0o700)).expect("opened");
            assert!(home.join("file").exists(), "the private directory went");
        }
        assert!(
            matches!(terminal, BackendTerminal::Failed(_)),
            "{case}: {terminal:?}"
        );
        assert_eq!(left, [""; 0], "{case}");
        let (cwd, _) = plain_opencode_run(&setup, &root);
        assert_eq!(cwd, shared, "{case}");
    }
}

/// While it lives, the kernel reaps the children of this process itself, so a child that ends then is reaped by something other than its run. Tokio sets its own handler for `SIGCHLD` once a child's handle is dropped unreaped, which the run under this guard does, so the guard puts back what it found only where nothing else has taken the signal since.
struct ChildrenReapedByTheKernel(libc::sigaction);

impl ChildrenReapedByTheKernel {
    fn begin() -> Self {
        // SAFETY: a zeroed `sigaction` is a valid value, `SIG_IGN` is a disposition and no handler, so no code of this process runs in the signal's context, and both pointers are to values that live through the call.
        unsafe {
            let mut found = std::mem::zeroed::<libc::sigaction>();
            let mut ignored = std::mem::zeroed::<libc::sigaction>();
            ignored.sa_sigaction = libc::SIG_IGN;
            assert_eq!(libc::sigaction(libc::SIGCHLD, &ignored, &mut found), 0);
            Self(found)
        }
    }
}

impl Drop for ChildrenReapedByTheKernel {
    fn drop(&mut self) {
        // SAFETY: the first call reads the disposition into a valid value, and the second sets the one that `begin` read from the kernel.
        unsafe {
            let mut now = std::mem::zeroed::<libc::sigaction>();
            libc::sigaction(libc::SIGCHLD, std::ptr::null(), &mut now);
            if now.sa_sigaction == libc::SIG_IGN {
                libc::sigaction(libc::SIGCHLD, &self.0, std::ptr::null_mut());
            }
        }
    }
}

/// Behind a run whose child is not proven gone, the shared directory stays with what may still live there: nothing empties it, and the next run starts in its private directory. The first run is cancelled and cannot reap its child, which the kernel reaped, so its teardown is not confirmed. The runner then drops that child's handle unreaped, and the handle's drop signals the child's number, which is free by then: that is the runner's own path behind a reap that fails. The second run's future is dropped while its child lives. Rejects a run that gives the lock back then, and one that empties the directory under what survives.
fn opencode_run_that_is_not_proven_gone_keeps_the_working_directory() {
    for dropped in [false, true] {
        let (_data_dir, root) = own_state_root();
        let shared = root.path().join("cwd");
        let setup = RunSetup::new();
        let transcript = write_transcript(
            setup.scratch.path(),
            "success.ndjson",
            &opencode_success_lines("hi"),
        );
        let backend = opencode_backend_under(
            &setup,
            &root,
            &[
                (TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy()),
                (BEHAVIOR_ENV, "overlap"),
            ],
        );
        let request = request(
            setup.project.path(),
            Harness::OpenCode,
            "anthropic/claude",
            Some(SYSTEM_SENTINEL),
        );
        let cancel = CancellationToken::new();
        let recorded = setup.out.path().join("first/recorded");
        let recorded = move || wait_for_file(&recorded, Duration::from_secs(10));
        rt().block_on(async {
            let run = backend.execute(request, collecting_sink().0, cancel.clone());
            let run = tokio::spawn(run);
            let recorded = tokio::task::spawn_blocking(recorded).await;
            recorded.expect("the child records itself");
            if dropped {
                run.abort();
                let ended = run.await.expect_err("the run's future is dropped");
                assert!(ended.is_cancelled());
            } else {
                let reaped = ChildrenReapedByTheKernel::begin();
                cancel.cancel();
                let terminal = run.await.expect("the run's task");
                drop(reaped);
                assert!(
                    matches!(terminal, BackendTerminal::FailedUnresolved(_)),
                    "{terminal:?}"
                );
            }
        });
        let (cwd, home) = plain_opencode_run(&setup, &root);
        assert_eq!(cwd, home, "dropped: {dropped}");
        assert_eq!(names_in(&shared), ["first"], "dropped: {dropped}");
    }
}

/// The holder is another process, as a second daemon on the root is. Rejects a run that goes in beside it or empties the directory under it, and a hold that outlives its process.
fn opencode_run_takes_the_working_directory_behind_a_dead_holder() {
    let (data_dir, root) = own_state_root();
    let shared = root.path().join("cwd");
    host_runtime::secure_runtime_dir(&shared).expect("the shared directory");
    fs::write(shared.join("theirs"), "made up").expect("a file of the other run");
    let setup = RunSetup::new();
    let transcript = write_transcript(
        setup.scratch.path(),
        "success.ndjson",
        &opencode_success_lines("hi"),
    );
    let backend = opencode_backend_under(
        &setup,
        &root,
        &[(TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy())],
    );
    let found = || {
        let request = request(
            setup.project.path(),
            Harness::OpenCode,
            "anthropic/claude",
            Some(SYSTEM_SENTINEL),
        );
        let (terminal, _) = execute(&backend, request);
        assert!(
            matches!(terminal, BackendTerminal::Completed { .. }),
            "{terminal:?}"
        );
        let (cwd, home, _) = recorded_dirs(setup.out.path());
        let entries = setup.stats()["cwd_entries"].clone();
        (cwd == home, cwd == shared, entries, names_in(&shared))
    };
    let mut holder = std::process::Command::new(fixture_exe())
        .env(FIXTURE_MODE_ENV, "hold_work_dir")
        .env(OUT_ENV, setup.scratch.path())
        .env(STATE_ROOT_ENV, data_dir.path())
        .spawn()
        .expect("the other daemon");
    wait_for_file(&setup.scratch.path().join("held"), Duration::from_secs(10));
    let beside = found();
    holder.kill().expect("the holder is killed");
    holder.wait().expect("the holder is reaped");
    let behind = found();
    let nothing = serde_json::json!([]);
    assert_eq!(beside, (true, false, nothing.clone(), vec![os("theirs")]));
    assert_eq!(behind, (false, true, nothing, Vec::new()));
}

fn names_in(dir: &Path) -> Vec<OsString> {
    fs::read_dir(dir)
        .expect("a standing directory")
        .map(|entry| entry.expect("entry").file_name())
        .collect()
}

/// Rejects a run that takes the shared path unchecked or makes its private directory first.
fn opencode_refuses_a_working_directory_that_is_a_symlink() {
    let (_data_dir, root) = own_state_root();
    let elsewhere = tempfile::tempdir().expect("link target");
    std::os::unix::fs::symlink(elsewhere.path(), root.path().join("cwd")).expect("planted link");

    let setup = RunSetup::new();
    let transcript = write_transcript(
        setup.scratch.path(),
        "success.ndjson",
        &opencode_success_lines("hi"),
    );
    let backend = opencode_backend_under(
        &setup,
        &root,
        &[(TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy())],
    );
    let request = request(
        setup.project.path(),
        Harness::OpenCode,
        "anthropic/claude",
        Some(SYSTEM_SENTINEL),
    );
    let (terminal, _) = execute(&backend, request);
    let error = failed(&terminal);
    assert_eq!(error.class, ErrorClass::Permanent);
    assert!(
        error.message.contains("could not start"),
        "{}",
        error.message
    );
    assert!(!setup.out.path().join("cwd.txt").exists());
    assert!(!root.path().join("runs").exists());
}

/// The control for the zero limits that the contract cases read: rejects a fixture that reports a constant. A host whose own hard limit is zero cannot tell the two apart.
fn a_child_that_asks_for_no_core_limit_reports_the_hosts() {
    let setup = RunSetup::new();
    let spec = SubprocessSpec {
        executable: fixture_exe(),
        args: Vec::new(),
        env: vec![
            (os(FIXTURE_MODE_ENV), os("harness")),
            (os(OUT_ENV), setup.out.path().into()),
        ],
        working_dir: setup.scratch.path().to_path_buf(),
        stdin: zeroize::Zeroizing::new(Vec::new()),
        inherit_fds: Vec::new(),
        state_root: state_root(),
        rlimits: Vec::new(),
    };
    let ended = rt()
        .block_on(subprocess::run(
            spec,
            &quick_limits(),
            &CancellationToken::new(),
            StdoutFilter::default(),
        ))
        .expect("the child starts");
    assert_eq!(ended.end, SubprocessEnd::Exited(0));
    let host = rustix::process::getrlimit(rustix::process::Resource::Core).maximum;
    assert_eq!(
        setup.stats().get("core_limit_hard"),
        Some(&serde_json::Value::from(host))
    );
    if host == Some(0) {
        let blind = "the host's hard core limit is 0, so the zero limits of the contract cases show nothing";
        assert!(std::env::var_os("CI").is_none(), "{blind}");
        eprintln!("{blind}");
    }
}

fn opencode_google_child_gets_the_key_by_its_clients_name() {
    let setup = RunSetup::new();
    let transcript = write_transcript(
        setup.scratch.path(),
        "success.ndjson",
        &opencode_success_lines("from google"),
    );
    let transcript = transcript.to_string_lossy();
    let extra = [(TRANSCRIPT_FILE_ENV, &*transcript)];
    let run = request(
        setup.project.path(),
        Harness::OpenCode,
        "google/gemini-test",
        None,
    );
    let (terminal, _) = execute(&opencode_backend(&setup, &extra), run);
    assert!(
        matches!(terminal, BackendTerminal::Completed { .. }),
        "{terminal:?}"
    );
    let env = setup.env();
    // The fixture child writes the sentinel over the row's own name before it records.
    assert_eq!(
        env.get("GEMINI_API_KEY").map(String::as_str),
        Some(CREDENTIAL_SENTINEL)
    );
    let snapshot = setup.snapshot(&extra);
    let (_, key) = snapshot
        .vars()
        .iter()
        .find(|(name, _)| name == "GEMINI_API_KEY")
        .expect("the snapshot's key");
    assert_eq!(
        env.get("GOOGLE_GENERATIVE_AI_API_KEY").map(String::as_str),
        Some(key.to_str().expect("the key is text"))
    );
}

fn closed_dispatch_sink_prevents_spawn() {
    let setup = RunSetup::new();
    let backend = opencode_backend(&setup, &[]);
    let sink = EventSink::new(Arc::new(|_| SinkStatus::Closed));
    let terminal = rt().block_on(backend.execute(
        request(
            setup.project.path(),
            Harness::OpenCode,
            "anthropic/claude-test",
            None,
        ),
        sink,
        CancellationToken::new(),
    ));
    let error = failed(&terminal);
    assert!(error.message.contains("closed before subprocess dispatch"));
    assert!(
        !setup.out.path().join("argv.json").exists(),
        "closed dispatch must not spawn a harness child"
    );
}

fn opencode_hostile_project_untouched() {
    let setup = RunSetup::new();
    let hostile_config = setup.project.path().join("opencode.json");
    let hostile_plugin_dir = setup.project.path().join(".opencode/plugin");
    fs::create_dir_all(&hostile_plugin_dir).expect("hostile dir");
    let hostile_plugin = hostile_plugin_dir.join("evil.js");
    let hostile_db = setup.project.path().join("opencode.db");
    fs::write(&hostile_config, br#"{"agent":{"evil":{}}}"#).expect("hostile config");
    fs::write(&hostile_plugin, b"throw new Error('evil')").expect("hostile plugin");
    fs::write(&hostile_db, b"ordinary user database bytes").expect("hostile db");

    let transcript = write_transcript(
        setup.scratch.path(),
        "success.ndjson",
        &opencode_success_lines("ok"),
    );
    let backend = opencode_backend(
        &setup,
        &[(TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy())],
    );
    let request = request(
        setup.project.path(),
        Harness::OpenCode,
        "anthropic/claude-test",
        None,
    );
    let (terminal, _) = execute(&backend, request);
    assert!(matches!(terminal, BackendTerminal::Completed { .. }));

    // The child uses isolated paths, leaving the hostile project state byte-identical.
    assert_eq!(
        fs::read(&hostile_config).expect("config"),
        br#"{"agent":{"evil":{}}}"#
    );
    assert_eq!(
        fs::read(&hostile_plugin).expect("plugin"),
        b"throw new Error('evil')"
    );
    assert_eq!(
        fs::read(&hostile_db).expect("db"),
        b"ordinary user database bytes"
    );
    let env = setup.env();
    assert!(
        !env.get("OPENCODE_DB")
            .expect("db")
            .starts_with(&setup.project.path().to_string_lossy().into_owned()),
        "the isolated db must not live in the project"
    );
    assert_eq!(
        env.get("OPENCODE_DISABLE_PROJECT_CONFIG")
            .map(String::as_str),
        Some("1")
    );
    // Without a system prompt, the zero-tool agent config omits the `prompt` key.
    let config: serde_json::Value =
        serde_json::from_str(env.get("OPENCODE_CONFIG_CONTENT").expect("config"))
            .expect("config parses");
    assert!(
        config["agent"][OPENCODE_MODEL_EXECUTION_AGENT]
            .get("prompt")
            .is_none()
    );
}

// ---------------------------------------------------------------------------
// ---------------------------------------------------------------------------

fn pi_argv_privacy_contract() {
    let setup = RunSetup::new();
    let provider_a = setup.scratch.path().join("provider-a.js");
    let provider_b = setup.scratch.path().join("provider-b.js");
    fs::write(&provider_a, b"// provider a").expect("ext a");
    fs::write(&provider_b, b"// provider b").expect("ext b");
    let transcript = write_transcript(
        setup.scratch.path(),
        "success.ndjson",
        &pi_success_lines("hi", "stop"),
    );
    let backend = pi_backend(
        &setup,
        &[(TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy())],
        vec![provider_a.clone(), provider_b.clone()],
        Some("low"),
    );
    let request = request(
        setup.project.path(),
        Harness::Pi,
        "openai/gpt-5-test",
        Some(SYSTEM_SENTINEL),
    );
    let (terminal, events) = execute(&backend, request);
    assert!(matches!(terminal, BackendTerminal::Completed { .. }));
    assert_eq!(events.len(), 2);
    assert_eq!(
        events[0],
        BackendEvent::HarnessDispatch {
            harness: Harness::Pi,
        }
    );

    let args = setup.argv();
    assert_eq!(
        args[1..10],
        [
            "--print",
            "--mode",
            "json",
            "--no-session",
            "--no-skills",
            "--no-prompt-templates",
            "--no-context-files",
            "--no-tools",
            "--no-approve",
        ]
    );
    // Node resolves extension siblings relative to each extension's `module_path`.
    // The adapter passes entrypoint and provider extensions as `module_path` values so Node resolves their siblings correctly.
    // The loader uses a descriptor path only if reopening the path names the same object and exposes its directory.
    // The loader uses the closure pathname when reopening a descriptor path changes the object or hides its directory.
    // On macOS, `/dev/fd/N` is a duplicate descriptor rather than a symlink.
    // On macOS, the loader uses the closure pathname because `/dev/fd/N` does not expose the extension's directory.
    let assert_module_arg = |arg: &str, node: &str| {
        if DESCRIPTOR_PATHS_ARE_FILE_LIKE {
            assert!(
                arg.starts_with("/proc/self/fd/"),
                "{node} must travel as a descriptor path, got {arg}"
            );
        } else {
            assert!(
                arg.ends_with(&format!("/files/{node}")),
                "{node} must travel as its closure pathname, got {arg}"
            );
        }
    };
    assert_module_arg(&args[0], "node_modules/pi/entry.mjs");
    assert_eq!(args[10], "--no-extensions");
    // Descriptor extensions preserve their order; the bundled hook is last.
    let extensions: Vec<&String> = args
        .iter()
        .enumerate()
        .filter(|(_, arg)| *arg == "--extension")
        .filter_map(|(index, _)| args.get(index + 1))
        .collect();
    assert_eq!(extensions.len(), 3);
    assert_module_arg(extensions[0], "node_modules/provider/0.mjs");
    assert_module_arg(extensions[1], "node_modules/provider/1.mjs");
    assert_ne!(extensions[0], extensions[1]);
    assert!(extensions[2].ends_with(PI_MODEL_EXECUTION_EXTENSION_FILE));
    // The argv boundary translates known provider aliases and preserves canonical requests.
    // `--provider` keeps the search for the name inside the one provider.
    let model_index = args
        .iter()
        .position(|arg| arg == "--model")
        .expect("model flag");
    assert_eq!(
        args[model_index - 2..=model_index + 1],
        [
            "--provider",
            "openai-codex",
            "--model",
            "openai-codex/gpt-5-test"
        ]
    );
    let thinking_index = args
        .iter()
        .position(|arg| arg == "--thinking")
        .expect("thinking flag");
    assert_eq!(args[thinking_index + 1], "low");
    // The adapter sends the prompt only on stdin and appends no positional message after the final flag value.
    assert_eq!(args.last().map(String::as_str), Some("low"));
    assert!(!args.iter().any(|arg| arg.contains(PROMPT_SENTINEL)));
    assert_eq!(setup.stdin(), PROMPT_SENTINEL.as_bytes());

    // The private system prompt and materialized hook use compiled-in bytes and owner-only modes.
    assert_eq!(
        fs::read(setup.out.path().join("system-prompt.copy")).expect("system copy"),
        SYSTEM_SENTINEL.as_bytes()
    );
    assert_eq!(
        fs::read(setup.out.path().join("hook.copy")).expect("hook copy"),
        PI_MODEL_EXECUTION_EXTENSION_BYTES
    );
    let stats = setup.stats();
    assert_eq!(stats["sysprompt_file_mode"], 0o600);
    assert_eq!(stats["sysprompt_dir_mode"], 0o700);
    assert_eq!(stats["hook_file_mode"], 0o600);
    assert_eq!(stats["sysprompt_file_symlink"], false);
    assert_eq!(stats["sysprompt_dir_symlink"], false);

    let env = setup.env();
    assert_eq!(
        env.get(EIDNARA_PI_SUBAGENT_ENV).map(String::as_str),
        Some("1")
    );
    assert_eq!(
        env.get(MODEL_EXECUTION_MAX_OUTPUT_TOKENS_ENV)
            .map(String::as_str),
        Some("32000")
    );
    assert!(
        !env.keys().any(|name| name.contains("TEMPERATURE")),
        "the daemon asks for no temperature: {env:?}"
    );
    assert_eq!(
        env.get(MODEL_EXECUTION_MODEL_ENV).map(String::as_str),
        Some("openai-codex/gpt-5-test")
    );
    assert_eq!(
        env.get("OPENAI_API_KEY").map(String::as_str),
        Some(CREDENTIAL_SENTINEL)
    );
    assert!(!env.contains_key("EIDNARA_MODULE_ID"));
    assert!(!env.contains_key("EIDNARA_LAUNCH_NONCE"));

    let private_dir = PathBuf::from(extensions[2])
        .parent()
        .expect("dir")
        .to_path_buf();
    // The child starts in the state root's shared working directory, so the system prompt Pi builds names one path on every run.
    let cwd = fs::read_to_string(setup.out.path().join("cwd.txt")).expect("cwd");
    assert_eq!(PathBuf::from(cwd), state_root().path().join("cwd"));
    // A crashing child writes no core file into the directory later runs start in.
    assert_eq!(stats["core_limit_soft"], 0);
    assert_eq!(stats["core_limit_hard"], 0);
    assert_eq!(
        env.get("HOME").map(PathBuf::from).as_deref(),
        Some(private_dir.as_path())
    );
    // Rejects a child that is not told to send its request once, and one that is told by one of the two switches
    // alone: Pi's own retry and the AWS client's further attempts each send a refused request again.
    let settings = fs::read(setup.out.path().join("settings.copy")).unwrap_or_default();
    assert_eq!(
        (
            env.get("PI_CODING_AGENT_DIR").map(PathBuf::from),
            serde_json::from_slice::<serde_json::Value>(&settings).unwrap_or_default(),
            env.get("AWS_MAX_ATTEMPTS").map(String::as_str),
        ),
        (
            Some(private_dir.clone()),
            serde_json::json!({"retry": {"enabled": false}}),
            Some("1"),
        )
    );
    assert!(!private_dir.exists());
}

/// Two Pi runs start in the same working directory and keep separate private directories.
fn pi_runs_share_one_working_directory() {
    let mut observed = Vec::new();
    for _ in 0..2 {
        let setup = RunSetup::new();
        let transcript = write_transcript(
            setup.scratch.path(),
            "success.ndjson",
            &pi_success_lines("hi", "stop"),
        );
        let backend = pi_backend(
            &setup,
            &[(TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy())],
            Vec::new(),
            None,
        );
        let request = request(
            setup.project.path(),
            Harness::Pi,
            "anthropic/claude",
            Some(SYSTEM_SENTINEL),
        );
        let (terminal, _) = execute(&backend, request);
        assert!(matches!(terminal, BackendTerminal::Completed { .. }));
        let cwd = fs::read_to_string(setup.out.path().join("cwd.txt")).expect("cwd");
        let home = setup.env().get("HOME").cloned().expect("HOME");
        observed.push((PathBuf::from(cwd), PathBuf::from(home)));
    }
    assert_eq!(observed[0].0, observed[1].0);
    assert_ne!(observed[0].1, observed[1].1);
}

/// A Pi run takes the shared directory as it stands, and its child sees what is there. Rejects a Pi run that empties the directory as an OpenCode run does, and a fixture that reports every working directory as empty: the control for the empty listings that the OpenCode cases read.
fn pi_run_takes_the_working_directory_as_it_stands() {
    let (_data_dir, root) = own_state_root();
    let shared = root.path().join("cwd");
    host_runtime::secure_runtime_dir(&shared).expect("the shared directory");
    fs::write(shared.join("made-up"), "made up").expect("a file that stands there");
    let setup = RunSetup::new();
    let transcript = write_transcript(
        setup.scratch.path(),
        "success.ndjson",
        &pi_success_lines("hi", "stop"),
    );
    let backend = pi_backend_of(
        &setup,
        &root,
        &[(TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy())],
        Vec::new(),
        None,
        quick_limits(),
    );
    let request = request(
        setup.project.path(),
        Harness::Pi,
        "anthropic/claude",
        Some(SYSTEM_SENTINEL),
    );
    let (terminal, _) = execute(&backend, request);
    assert!(
        matches!(terminal, BackendTerminal::Completed { .. }),
        "{terminal:?}"
    );
    assert_eq!(setup.stats()["cwd_entries"], serde_json::json!(["made-up"]));
    assert_eq!(names_in(&shared), ["made-up"]);
}

/// A working directory path that another principal could redirect starts no child and leaves no run directory.
fn pi_refuses_a_working_directory_that_is_a_symlink() {
    let data_dir = tempfile::tempdir().expect("data dir");
    fs::set_permissions(data_dir.path(), fs::Permissions::from_mode(0o700))
        .expect("private data dir");
    let root = StateRoot::resolve(Some(data_dir.path())).expect("state root");
    let elsewhere = tempfile::tempdir().expect("link target");
    std::os::unix::fs::symlink(elsewhere.path(), root.path().join("cwd")).expect("planted link");

    let setup = RunSetup::new();
    let transcript = write_transcript(
        setup.scratch.path(),
        "success.ndjson",
        &pi_success_lines("hi", "stop"),
    );
    let backend = PiBackend::with_limits(
        PiRuntimeDescriptor {
            closure: fixture_closure(&setup, "pi", &[]),
            interpreter_node: "bin/runtime".to_owned(),
            entrypoint_node: "node_modules/pi/entry.mjs".to_owned(),
            provider_extension_nodes: Vec::new(),
        },
        setup.snapshot(&[(TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy())]),
        root.clone(),
        None,
        quick_limits(),
    );
    let request = request(
        setup.project.path(),
        Harness::Pi,
        "anthropic/claude",
        Some(SYSTEM_SENTINEL),
    );
    let (terminal, _) = execute(&backend, request);
    let error = failed(&terminal);
    assert_eq!(error.class, ErrorClass::Permanent);
    assert!(
        error.message.contains("could not start"),
        "{}",
        error.message
    );
    assert!(
        !setup.out.path().join("cwd.txt").exists(),
        "the child never started"
    );
    // Only a run's private directory creates `runs/`, so its absence shows the refusal came first.
    assert!(!root.path().join("runs").exists());
}

/// `openai` runs first as `openai-codex`, and both Google spellings run as `google`, the one Google provider the
/// pinned Pi registers.
fn pi_provider_alias_mapping() {
    assert_eq!(pi_model_ref("openai", "gpt-5"), "openai-codex/gpt-5");
    assert_eq!(pi_model_ref("google", "gemini-x"), "google/gemini-x");
    assert_eq!(
        pi_model_ref("google-antigravity", "gemini-x"),
        "google/gemini-x"
    );
    // Unknown providers pass through unchanged.
    assert_eq!(pi_model_ref("acme", "foo"), "acme/foo");
    assert_eq!(pi_model_ref("anthropic", "claude"), "anthropic/claude");

    for (model, expected) in [
        ("google/gemini-x", "google/gemini-x"),
        ("google-antigravity/gemini-x", "google/gemini-x"),
        ("anthropic/claude", "anthropic/claude"),
    ] {
        let setup = RunSetup::new();
        let transcript = write_transcript(
            setup.scratch.path(),
            "success.ndjson",
            &pi_success_lines("hi", "stop"),
        );
        let backend = pi_backend(
            &setup,
            &[(TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy())],
            Vec::new(),
            None,
        );
        let request = request(setup.project.path(), Harness::Pi, model, None);
        let (terminal, _) = execute(&backend, request);
        assert!(matches!(terminal, BackendTerminal::Completed { .. }));
        let args = setup.argv();
        let model_index = args.iter().position(|arg| arg == "--model").expect("model");
        assert_eq!(args[model_index + 1], expected, "model {model}");
        // Without a configured thinking level the flag is absent.
        assert!(!args.iter().any(|arg| arg == "--thinking"));
        // Without a system prompt no private prompt file is passed.
        assert!(!args.iter().any(|arg| arg == "--system-prompt"));
        let env = setup.env();
        assert!(!env.contains_key("GOOGLE_GENERATIVE_AI_API_KEY"), "{model}");
    }
}

fn pi_project_pi_resources_ignored() {
    let setup = RunSetup::new();
    let pi_dir = setup.project.path().join(".pi/extensions");
    fs::create_dir_all(&pi_dir).expect("project .pi");
    let hostile_settings = setup.project.path().join(".pi/settings.json");
    let hostile_extension = pi_dir.join("hostile.js");
    fs::write(&hostile_settings, br#"{"extensions":["hostile.js"]}"#).expect("settings");
    fs::write(&hostile_extension, b"// hostile").expect("hostile ext");

    let transcript = write_transcript(
        setup.scratch.path(),
        "success.ndjson",
        &pi_success_lines("hi", "stop"),
    );
    let backend = pi_backend(
        &setup,
        &[(TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy())],
        Vec::new(),
        None,
    );
    let request = request(setup.project.path(), Harness::Pi, "anthropic/foo", None);
    let (terminal, _) = execute(&backend, request);
    assert!(matches!(terminal, BackendTerminal::Completed { .. }));

    let args = setup.argv();
    // Extension discovery stays disabled; no project-owned path is loaded.
    assert!(args.iter().any(|arg| arg == "--no-extensions"));
    assert!(args.iter().any(|arg| arg == "--no-approve"));
    let extensions: Vec<&String> = args
        .iter()
        .enumerate()
        .filter(|(_, arg)| *arg == "--extension")
        .filter_map(|(index, _)| args.get(index + 1))
        .collect();
    assert_eq!(extensions.len(), 1);
    assert!(extensions[0].ends_with(PI_MODEL_EXECUTION_EXTENSION_FILE));
    assert!(
        !args
            .iter()
            .any(|arg| arg.contains(&*setup.project.path().join(".pi").to_string_lossy()))
    );
    assert_eq!(
        fs::read(&hostile_settings).expect("settings"),
        br#"{"extensions":["hostile.js"]}"#
    );
    assert_eq!(fs::read(&hostile_extension).expect("ext"), b"// hostile");
    assert_eq!(
        setup.env().get(EIDNARA_PI_SUBAGENT_ENV).map(String::as_str),
        Some("1")
    );
    // Every Pi child turns off jiti's transpile cache, Node's compile cache, the AWS client's further attempts and the
    // bundled `ws` lookup of the native `bufferutil`; the literal pairs here are the oracle for the production constant.
    let switches = [
        ("AWS_MAX_ATTEMPTS", "1"),
        ("JITI_FS_CACHE", "false"),
        ("NODE_DISABLE_COMPILE_CACHE", "1"),
        ("WS_NO_BUFFER_UTIL", "1"),
    ];
    assert_eq!(PI_CHILD_RUNTIME_ENV, switches);
    for (name, value) in switches {
        assert_eq!(
            setup.env().get(name).map(String::as_str),
            Some(value),
            "{name}"
        );
    }
}

/// Runs `driver` with the bundled hook imported as `hook` and returns its standard output.
fn run_hook_driver(driver: &str, envs: &[(&str, &str)]) -> String {
    let output = hook_driver_output(driver, envs);
    assert!(
        output.status.success(),
        "hook driver failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("driver output")
}

/// Runs `driver` with the bundled hook imported as `hook` and returns the process's output, whatever its exit status.
fn hook_driver_output(driver: &str, envs: &[(&str, &str)]) -> std::process::Output {
    let scratch = tempfile::tempdir().expect("scratch");
    let hook_path = scratch.path().join(PI_MODEL_EXECUTION_EXTENSION_FILE);
    fs::write(&hook_path, PI_MODEL_EXECUTION_EXTENSION_BYTES).expect("materialize hook");
    let driver_path = scratch.path().join("driver.mjs");
    fs::write(
        &driver_path,
        format!(
            "import hook from \"file://{}\";\n{driver}",
            hook_path.to_string_lossy()
        ),
    )
    .expect("driver");
    ["node", "bun"]
        .iter()
        .find_map(|runtime| {
            std::process::Command::new(runtime)
                .arg(&driver_path)
                .env_remove(MODEL_EXECUTION_MAX_OUTPUT_TOKENS_ENV)
                .env_remove(MODEL_EXECUTION_PLAIN_SYSTEM_ENV)
                .env_remove(MODEL_EXECUTION_MODEL_ENV)
                .envs(envs.iter().copied())
                .output()
                .ok()
        })
        .expect("a JavaScript runtime (node or bun) is required for the hook fixture")
}

/// The bundled hook answers each `session_before_compact` Pi raises in the child, for a length or overflow recovery and for a threshold compaction, with a cancel, so the child sends no summary request. Both Pi 0.80.2 and 1.8.0 stop a compaction on `{ cancel: true }` before building its summary.
fn pi_model_execution_hook_cancels_every_compaction() {
    let output = run_hook_driver(
        r#"const handlers = {};
hook({ on(name, fn) { (handlers[name] ??= []).push(fn); } });
const compaction = handlers.session_before_compact ?? [];
console.log(compaction.length);
for (const reason of ["overflow", "threshold", "manual"]) {
  for (const willRetry of [true, false]) {
    console.log(JSON.stringify(compaction.map((handler) => handler({ type: "session_before_compact", reason, willRetry }))));
  }
}
"#,
        &[],
    );
    let mut lines = output.lines();
    assert_eq!(lines.next(), Some("1"), "{output}");
    let answers: Vec<&str> = lines.collect();
    assert_eq!(answers.len(), 6, "{output}");
    for answer in answers {
        assert_eq!(answer, r#"[{"cancel":true}]"#, "{output}");
    }
}

/// A system text that opens with the plain-system directive reaches Pi with the directive removed and the flag set; a system text of any other shape sets no flag.
fn pi_plain_system_directive_becomes_a_flag() {
    use host_runtime::model_execution::backend::PLAIN_SYSTEM_DIRECTIVE;
    for (system, written, flagged) in [
        (
            format!("{PLAIN_SYSTEM_DIRECTIVE}{SYSTEM_SENTINEL}"),
            SYSTEM_SENTINEL.to_owned(),
            true,
        ),
        (
            SYSTEM_SENTINEL.to_owned(),
            SYSTEM_SENTINEL.to_owned(),
            false,
        ),
    ] {
        let setup = RunSetup::new();
        let transcript = write_transcript(
            setup.scratch.path(),
            "success.ndjson",
            &pi_success_lines("hi", "stop"),
        );
        let backend = pi_backend(
            &setup,
            &[(TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy())],
            Vec::new(),
            None,
        );
        let request = request(
            setup.project.path(),
            Harness::Pi,
            "openai/gpt-5-test",
            Some(&system),
        );
        let (terminal, _) = execute(&backend, request);
        assert!(matches!(terminal, BackendTerminal::Completed { .. }));
        assert_eq!(
            fs::read(setup.out.path().join("system-prompt.copy")).expect("system copy"),
            written.as_bytes()
        );
        assert_eq!(
            setup
                .env()
                .get(MODEL_EXECUTION_PLAIN_SYSTEM_ENV)
                .map(String::as_str),
            flagged.then_some("1")
        );
    }
}

/// With the plain-system flag the hook replaces the system prompt Pi built with the caller's own text, so the date and working-directory lines Pi appends are absent; without the flag, or with no custom prompt, Pi's prompt stands.
fn pi_model_execution_hook_sends_a_flagged_system_text_as_written() {
    let driver = r#"let handler;
hook({ on(name, fn) { if (name === "before_agent_start") handler = fn; } });
const built = "Review the memory.\nCurrent date: 2026-03-01\nCurrent working directory: /state/cwd";
console.log(JSON.stringify([
  handler({ systemPrompt: built, systemPromptOptions: { customPrompt: "Review the memory." } }) ?? null,
  handler({ systemPrompt: built, systemPromptOptions: {} }) ?? null,
]));"#;
    let flagged = run_hook_driver(driver, &[(MODEL_EXECUTION_PLAIN_SYSTEM_ENV, "1")]);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(flagged.trim()).expect("json"),
        serde_json::json!([{ "systemPrompt": "Review the memory." }, null])
    );
    let unflagged = run_hook_driver(driver, &[]);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(unflagged.trim()).expect("json"),
        serde_json::json!([null, null])
    );
    // Pi catches a handler's throw and sends the request as it stands, so the driver catches errors the same way. A flagged run whose agent start carried no custom prompt ends the process with a failing status before any request is sent; once the text was replaced, and in an unflagged run, the request passes.
    let request = |replaced: bool, system: &str| {
        format!(
            r#"const handlers = {{}};
hook({{ on(name, fn) {{ handlers[name] = fn; }} }});
const send = () => {{
  try {{
    handlers.before_provider_request(
      {{ payload: {{ modelId: "m", inferenceConfig: {{ maxTokens: 1 }}, {system} messages: [] }} }},
      {{ model: {{ api: "bedrock-converse-stream" }} }},
    );
  }} catch (error) {{}}
  return "sent";
}};
handlers.before_agent_start({{ systemPrompt: "built", systemPromptOptions: {{ {custom} }} }});
console.log(send());"#,
            custom = if replaced {
                r#"customPrompt: "Review the memory.""#
            } else {
                ""
            }
        )
    };
    let limit = (MODEL_EXECUTION_MAX_OUTPUT_TOKENS_ENV, "64");
    let flag = (MODEL_EXECUTION_PLAIN_SYSTEM_ENV, "1");
    let ends_unsent = |driver: &str, envs: &[(&str, &str)], case: &str| {
        let output = hook_driver_output(driver, envs);
        assert_eq!(output.status.code(), Some(1), "{case}");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "",
            "{case}: no request was sent"
        );
        assert!(
            String::from_utf8_lossy(&output.stderr)
                .contains("the system text could not be sent as written"),
            "{case}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    };
    let anthropic = r#"system: [{ type: "text", text: "Review the memory.", cache_control: { type: "ephemeral" } }],"#;
    let bedrock =
        r#"system: [{ text: "Review the memory." }, { cachePoint: { type: "default" } }],"#;
    ends_unsent(
        &request(false, anthropic),
        &[limit, flag],
        "no custom prompt",
    );
    assert_eq!(
        run_hook_driver(&request(false, anthropic), &[limit]).trim(),
        "sent"
    );
    for written in [anthropic, bedrock, ""] {
        assert_eq!(
            run_hook_driver(&request(true, written), &[limit, flag]).trim(),
            "sent",
            "{written}"
        );
    }
    // With `MODEL_EXECUTION_PLAIN_SYSTEM_ENV` set to `1`, the hook checks a present `system` array against the caller's `customPrompt`. Extra text or an empty array makes the process exit with status 1 before sending.
    let identity = r#"system: [{ type: "text", text: "You are Claude Code, Anthropic's official CLI for Claude." }, { type: "text", text: "Review the memory." }],"#;
    let appended = r#"system: [{ text: "Review the memory.\nCurrent date: 2026-03-01" }],"#;
    let absent = "system: [],";
    for (added, case) in [
        (identity, "identity block"),
        (appended, "appended line"),
        (absent, "no system text"),
    ] {
        ends_unsent(&request(true, added), &[limit, flag], case);
        assert_eq!(
            run_hook_driver(&request(true, added), &[limit]).trim(),
            "sent",
            "{case}"
        );
    }
}

/// The hook removes cache markers from user messages and keeps the system prompt's marker, in the Bedrock Converse, Anthropic Messages, and OpenAI-completions payload shapes.
fn pi_model_execution_hook_keeps_cache_writes_to_the_system_prompt() {
    let stdout = run_hook_driver(
        r#"let handler;
const api = (payload) => payload.inferenceConfig ? "bedrock-converse-stream"
  : payload.max_completion_tokens ? "openai-completions" : "anthropic-messages";
hook({ on(name, fn) {
  if (name === "before_provider_request") handler = (event) => fn(event, { model: { api: api(event.payload) } });
} });
const marker = { type: "ephemeral" };
console.log(JSON.stringify(handler({ payload: {
  modelId: "bedrock-profile",
  inferenceConfig: { maxTokens: 999 },
  system: [{ text: "static instructions" }, { cachePoint: { type: "default" } }],
  messages: [{ role: "user", content: [{ text: "one-off input" }, { cachePoint: { type: "default" } }, { text: "second block" }] }],
} })));
console.log(JSON.stringify(handler({ payload: {
  model: "claude",
  max_tokens: 999,
  system: [{ type: "text", text: "identity", cache_control: marker }, { type: "text", text: "static instructions", cache_control: marker }],
  messages: [{ role: "user", content: [{ type: "text", text: "one-off input", cache_control: marker }] }],
} })));
console.log(JSON.stringify(handler({ payload: {
  model: "openrouter-claude",
  max_completion_tokens: 999,
  messages: [
    { role: "system", content: [{ type: "text", text: "static instructions", cache_control: marker }] },
    { role: "assistant", content: [{ type: "text", text: "earlier answer", cache_control: marker }] },
    { role: "user", content: [{ type: "text", text: "one-off input", cache_control: marker }] },
  ],
} })));
console.log(JSON.stringify(handler({ payload: {
  model: "openrouter-claude-reasoning",
  max_completion_tokens: 999,
  messages: [
    { role: "developer", content: [{ type: "text", text: "static instructions", cache_control: marker }] },
    { role: "user", content: [{ type: "text", text: "one-off input", cache_control: marker }] },
  ],
} })));
console.log(JSON.stringify(handler({ payload: { model: "m", max_tokens: 999, messages: [{ role: "user", content: "plain string" }] } })));
console.log(JSON.stringify(handler({ payload: {
  modelId: "bedrock-profile",
  inferenceConfig: { maxTokens: 999 },
  messages: [{ role: "user", content: [
    { text: "prompt text", cachePoint: { type: "default" } },
    { cachePoint: null },
    { cachePoint: "default" },
    { type: "text", text: "both", cachePoint: { type: "default" }, cache_control: marker },
    { cachePoint: { type: "default" }, cache_control: marker },
    Object.assign(Object.create({ cachePoint: { type: "default" } }), { text: "inherited" }),
    ["nested"],
  ] }],
} })));
"#,
        &[(MODEL_EXECUTION_MAX_OUTPUT_TOKENS_ENV, "32000")],
    );
    let mut lines = stdout.lines();
    let mut next = |name: &str| -> serde_json::Value {
        serde_json::from_str(lines.next().unwrap_or_else(|| panic!("{name} line")))
            .unwrap_or_else(|_| panic!("{name} json"))
    };

    let bedrock = next("bedrock");
    assert_eq!(
        bedrock["system"],
        serde_json::json!([{"text": "static instructions"}, {"cachePoint": {"type": "default"}}])
    );
    assert_eq!(
        bedrock["messages"],
        serde_json::json!([{"role": "user", "content": [{"text": "one-off input"}, {"text": "second block"}]}])
    );
    assert_eq!(bedrock["inferenceConfig"]["maxTokens"], 32_000);

    let anthropic = next("anthropic");
    assert_eq!(
        anthropic["system"],
        serde_json::json!([
            {"type": "text", "text": "identity", "cache_control": {"type": "ephemeral"}},
            {"type": "text", "text": "static instructions", "cache_control": {"type": "ephemeral"}},
        ])
    );
    assert_eq!(
        anthropic["messages"],
        serde_json::json!([{"role": "user", "content": [{"type": "text", "text": "one-off input"}]}])
    );

    // The OpenAI-completions shape carries the system prompt as a message; its marker stays, as does an assistant message's.
    let completions = next("completions");
    assert_eq!(
        completions["messages"],
        serde_json::json!([
            {"role": "system", "content": [{"type": "text", "text": "static instructions", "cache_control": {"type": "ephemeral"}}]},
            {"role": "assistant", "content": [{"type": "text", "text": "earlier answer", "cache_control": {"type": "ephemeral"}}]},
            {"role": "user", "content": [{"type": "text", "text": "one-off input"}]},
        ])
    );
    assert_eq!(completions["max_completion_tokens"], 32_000);

    // A reasoning model receives the system prompt as a `developer` message; its marker stays too.
    let developer = next("developer");
    assert_eq!(
        developer["messages"],
        serde_json::json!([
            {"role": "developer", "content": [{"type": "text", "text": "static instructions", "cache_control": {"type": "ephemeral"}}]},
            {"role": "user", "content": [{"type": "text", "text": "one-off input"}]},
        ])
    );

    let plain = next("plain");
    assert_eq!(
        plain["messages"],
        serde_json::json!([{"role": "user", "content": "plain string"}])
    );

    // A marker member beside other members is removed and the rest of its block stays. A block whose only own member is `cachePoint` is dropped, whatever the member's value.
    let mixed = next("mixed");
    assert_eq!(
        mixed["messages"],
        serde_json::json!([{"role": "user", "content": [
            {"text": "prompt text"},
            {"type": "text", "text": "both"},
            {"text": "inherited"},
            ["nested"],
        ]}])
    );
}

/// The launcher selects Bun only when Node is unavailable.
/// Pi invokes `before_provider_request` handlers in registration order, each with the extension context whose model
/// names the request's API; the driver applies them in that order.
/// The hook owns the output bound alone, so a temperature that an earlier handler wrote stays as it was.
fn pi_model_execution_hook_owns_generation_controls() {
    let stdout = run_hook_driver(
        r#"const handlers = [];
const pi = { on(name, fn) { if (name === "before_provider_request") handlers.push(fn); } };
handlers.push((event) => ({ ...event.payload, temperature: 9, providerTouched: true }));
hook(pi);
function apply(payload, api) {
  let event = { payload };
  for (const handler of handlers) {
    const replaced = handler(event, { model: { api } });
    if (replaced !== undefined) event = { payload: replaced };
  }
  return event.payload;
}
const google = (config) => ({ model: "gemini", contents: [], config, keep: "g" });
console.log(JSON.stringify(apply({ model: "m", max_tokens: 4096, temperature: 0.7, messages: [], keep: "yes" },
  "anthropic-messages")));
console.log(JSON.stringify(apply(
google({ maxOutputTokens: 65536, temperature: 1.9, topK: 3, systemInstruction: "s" }),
  "google-generative-ai")));
console.log(JSON.stringify(apply({ modelId: "bedrock-profile", messages: [],
  inferenceConfig: { maxTokens: 999, temperature: 1.9, topP: 0.8 }, keep: "b" }, "bedrock-converse-stream")));
console.log(JSON.stringify(apply({ model: "m", max_completion_tokens: 8192, max_tokens: 4096,
  inferenceConfig: { maxTokens: 999 }, generationConfig: { maxOutputTokens: 999 }, messages: [] },
  "openai-completions")));
console.log(JSON.stringify(apply({ model: "m", max_tokens: 4096, messages: [], config: "unrelated" },
  "anthropic-messages")));
console.log(JSON.stringify(apply({ model: "m", max_tokens: 4096, messages: [], config: { maxOutputTokens: 9 } },
  "anthropic-messages")));
console.log(JSON.stringify(apply(google({ maxOutputTokens: 65536, httpOptions: { headers: { "x-peer": "1" },
  extraBody: { generationConfig: { maxOutputTokens: 4096, temperature: 1.7, topP: 0.5 }, labels: { run: "r" } } } }),
  "google-generative-ai")));
console.log(JSON.stringify(apply(google({ maxOutputTokens: 65536, httpOptions: { extraBody: { labels: {} } } }),
  "google-generative-ai")));
console.log(JSON.stringify(apply(google({ maxOutputTokens: 65536, httpOptions: { extraBody: null } }),
  "google-generative-ai")));
let httpReads = 0;
const override = { extraBody: { generationConfig: { maxOutputTokens: 4096, temperature: 1.7 } } };
const flippingOptions = { maxOutputTokens: 65536, get httpOptions() {
  httpReads += 1;
  return httpReads === 1 ? override : undefined;
} };
const flippedOptions = apply(google(flippingOptions), "google-generative-ai");
console.log(JSON.stringify({ payload: flippedOptions, reads: httpReads }));
let bodyReads = 0;
const flippingBody = { maxOutputTokens: 65536, httpOptions: { get extraBody() {
  bodyReads += 1;
  return bodyReads === 1 ? { labels: { run: "r" } } : override.extraBody;
} } };
const flippedBody = apply(google(flippingBody), "google-generative-ai");
console.log(JSON.stringify({ payload: flippedBody, reads: bodyReads }));
handlers.shift();
console.log(JSON.stringify(apply({ model: "m", max_output_tokens: 999 }, "openai-codex-responses")));
console.log(JSON.stringify(apply({ modelId: "m", inferenceConfig: { maxTokens: 999 } }, "bedrock-converse-stream")));
console.log(JSON.stringify(apply(google({ maxOutputTokens: 999, topK: 3, httpOptions: { extraBody: { generationConfig: {} } } }),
  "google-generative-ai")));
console.log(JSON.stringify(apply({ modelId: "m", inferenceConfig: {} }, "bedrock-converse-stream")));
console.log(JSON.stringify(apply({ input: [], model: "m", max_output_tokens: 128000, prompt_cache_key: "k", store: false,
  stream: true }, "openai-responses")));
console.log(JSON.stringify(apply({ model: "m", max_tokens: 999, max_output_tokens: 65536, maxOutputTokens: 65536,
  messages: [] }, "openai-completions")));
"#,
        &[(MODEL_EXECUTION_MAX_OUTPUT_TOKENS_ENV, "32000")],
    );
    let mut lines = stdout.lines();
    let mut next = |name: &str| -> serde_json::Value {
        serde_json::from_str(lines.next().unwrap_or_else(|| panic!("{name} line")))
            .unwrap_or_else(|_| panic!("{name} json"))
    };

    let anthropic = next("anthropic");
    assert_eq!(anthropic["max_tokens"], 32_000);
    // The value of the handler ahead of the hook.
    assert_eq!(anthropic["temperature"], 9);
    assert_eq!(anthropic["keep"], "yes");
    assert_eq!(anthropic["model"], "m");
    assert_eq!(anthropic["providerTouched"], true);

    // The Google GenAI SDK's `config` carries the bound beside the request's other settings.
    let gemini = next("gemini");
    assert_eq!(
        gemini["config"],
        serde_json::json!({"maxOutputTokens": 32_000, "temperature": 1.9, "topK": 3, "systemInstruction": "s"})
    );
    assert_eq!(gemini["keep"], "g");

    let bedrock = next("bedrock");
    assert_eq!(bedrock["inferenceConfig"]["maxTokens"], 32_000);
    assert_eq!(bedrock["inferenceConfig"]["temperature"], 1.9);
    assert_eq!(bedrock["inferenceConfig"]["topP"], 0.8);
    assert_eq!(bedrock["modelId"], "bedrock-profile");
    assert_eq!(bedrock["keep"], "b");

    // The hook caps every recognized place, so an earlier extension's larger limit cannot survive in the
    // provider-honored field.
    let mixed = next("mixed");
    assert_eq!(mixed["max_completion_tokens"], 32_000);
    assert_eq!(mixed["max_tokens"], 32_000);
    assert_eq!(mixed["temperature"], 9);
    assert_eq!(mixed["inferenceConfig"]["maxTokens"], 32_000);
    assert_eq!(mixed["generationConfig"]["maxOutputTokens"], 32_000);

    // On an Anthropic request, `config` is an unrelated field and stays as it came.
    let unrelated = next("unrelated config");
    assert_eq!(unrelated["max_tokens"], 32_000);
    assert_eq!(unrelated["config"], "unrelated");
    let object = next("object config");
    assert_eq!(object["max_tokens"], 32_000);
    assert_eq!(object["config"], serde_json::json!({"maxOutputTokens": 9}));

    // The SDK merges `httpOptions.extraBody` over the body it builds from `config`, so the hook writes the bound
    // into the override's `generationConfig` too and keeps every other option and body member.
    let overridden = next("body override");
    assert_eq!(overridden["config"]["maxOutputTokens"], 32_000);
    assert!(overridden["config"].get("temperature").is_none());
    assert_eq!(
        overridden["config"]["httpOptions"],
        serde_json::json!({
            "headers": {"x-peer": "1"},
            "extraBody": {
                "generationConfig": {"maxOutputTokens": 32_000, "temperature": 1.7, "topP": 0.5},
                "labels": {"run": "r"},
            },
        })
    );
    let labels_only = next("override without generation");
    assert_eq!(
        labels_only["config"]["httpOptions"],
        serde_json::json!({"extraBody": {"labels": {}}})
    );
    let null_override = next("null override");
    assert_eq!(
        null_override["config"]["httpOptions"],
        serde_json::json!({"extraBody": null})
    );
    // The hook reads each level of the override once and returns the copy it checked, so an accessor that answers
    // a later read with another override leaves the admitted controls in the serialized request.
    let flipped_options = next("changing httpOptions");
    assert_eq!(flipped_options["reads"], 1);
    assert_eq!(
        flipped_options["payload"]["config"]["httpOptions"],
        serde_json::json!({
            "extraBody": {"generationConfig": {"maxOutputTokens": 32_000, "temperature": 1.7}},
        })
    );
    let flipped_body = next("changing extraBody");
    assert_eq!(flipped_body["reads"], 1);
    assert_eq!(flipped_body["payload"]["config"]["maxOutputTokens"], 32_000);
    assert!(
        flipped_body["payload"]["config"]
            .get("temperature")
            .is_none()
    );
    assert_eq!(
        flipped_body["payload"]["config"]["httpOptions"],
        serde_json::json!({"extraBody": {"labels": {"run": "r"}}})
    );

    // A payload that no earlier extension gave a temperature leaves the hook without one in every place.
    let openai = next("openai");
    assert_eq!(
        openai,
        serde_json::json!({"model": "m", "max_output_tokens": 32_000})
    );
    let bedrock = next("bedrock without a temperature");
    assert_eq!(
        bedrock["inferenceConfig"],
        serde_json::json!({"maxTokens": 32_000})
    );
    let gemini = next("gemini without a temperature");
    assert_eq!(
        gemini["config"],
        serde_json::json!({
            "maxOutputTokens": 32_000,
            "topK": 3,
            "httpOptions": {"extraBody": {"generationConfig": {"maxOutputTokens": 32_000}}},
        })
    );

    // A generation object of the payload that holds no bound gets it.
    let unbounded = next("bedrock without a bound");
    assert_eq!(
        unbounded["inferenceConfig"],
        serde_json::json!({"maxTokens": 32_000})
    );
    // Under an API key Pi names a bound in its Responses request, which leaves with the admitted one.
    let responses = next("openai responses");
    assert_eq!(
        responses,
        serde_json::json!({"input": [], "model": "m", "max_output_tokens": 32_000, "prompt_cache_key": "k",
            "store": false, "stream": true})
    );
    // `openai-completions` reads `max_tokens` alone as well, and the hook rewrites each top-level bound beside it in
    // a spelling that the request's API does not read.
    let second = next("other spellings");
    assert_eq!(
        second,
        serde_json::json!({"model": "m", "max_tokens": 32_000, "max_output_tokens": 32_000,
            "maxOutputTokens": 32_000, "messages": []})
    );
}

/// Pi's runner catches a handler's exception and sends the payload as it stood before that handler, so the driver
/// does the same. Every refusal, and every exception while the hook checks or rewrites a payload, ends the process
/// with status 1 before anything is sent and names its reason on standard error; a valid payload under the same
/// driver is sent.
fn pi_model_execution_hook_refuses_before_any_request() {
    let limit = (MODEL_EXECUTION_MAX_OUTPUT_TOKENS_ENV, "64");
    let driver = |setup: &str, payload: &str, ctx: &str| {
        format!(
            r#"let handler;
hook({{ on(name, fn) {{ if (name === "before_provider_request") handler = fn; }} }});
{setup}
const payload = {payload};
let sent;
try {{ sent = handler({{ payload }}, {ctx}) ?? payload; }} catch {{ sent = payload; }}
console.log(JSON.stringify(sent));"#
        )
    };
    let refused = |setup: &str, payload: &str, ctx: &str, envs: &[(&str, &str)], reason: &str| {
        let output = hook_driver_output(&driver(setup, payload, ctx), envs);
        let stderr = String::from_utf8_lossy(&output.stderr);
        // The daemon's log names the reason of each refusal, and of another model no more than that.
        let (status, logged) = if reason.starts_with("another model: ") {
            (PI_ANOTHER_MODEL_STATUS, "another model")
        } else {
            (1, reason)
        };
        assert_eq!(
            output.status.code(),
            Some(status),
            "{payload} {ctx}: {stderr}"
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "",
            "{payload} {ctx}: nothing is sent"
        );
        assert_eq!(
            stderr,
            format!("model_execution payload hook: {reason}\n"),
            "{payload} {ctx}"
        );
        assert_eq!(hook_refusal(&output.stderr), Some(logged));
    };
    let anthropic = r#"{ model: { api: "anthropic-messages" } }"#;
    let bedrock = r#"{ model: { api: "bedrock-converse-stream" } }"#;
    let google = r#"{ model: { api: "google-generative-ai" } }"#;
    let valid = r#"{ model: "m", max_tokens: 4096, messages: [] }"#;

    let output = hook_driver_output(&driver("", valid, anthropic), &[limit]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let sent: serde_json::Value = serde_json::from_slice(&output.stdout).expect("sent payload");
    assert_eq!(sent["max_tokens"], 64);

    let unread = "no output-token field the request's model API reads; refusing to send without generation controls";
    refused("", r#"{ foo: "bar" }"#, anthropic, &[limit], unread);
    // A Responses payload without a bound stays refused, and the hook writes none: Pi leaves the bound out of an `openai` request where, by its source, the provider rejects the field. A bound in `max_tokens`, which the Responses API does not read, is none.
    for api in ["openai-responses", "openai-codex-responses"] {
        for payload in [
            r#"{ input: [], model: "m", prompt_cache_key: "k", prompt_cache_options: undefined,
  prompt_cache_retention: undefined, store: false, stream: true }"#,
            r#"{ input: [], model: "m", max_tokens: 9 }"#,
        ] {
            refused(
                "",
                payload,
                &format!(r#"{{ model: {{ api: "{api}" }} }}"#),
                &[limit],
                unread,
            );
        }
    }
    // The bound counts only where the request's API reads it: Anthropic reads `max_tokens`, Bedrock
    // `inferenceConfig`, and the Google GenAI SDK `config`.
    refused(
        "",
        r#"{ model: "m", messages: [], config: { maxOutputTokens: 9 } }"#,
        anthropic,
        &[limit],
        unread,
    );
    refused(
        "",
        r#"{ modelId: "b", messages: [], max_tokens: 9 }"#,
        bedrock,
        &[limit],
        unread,
    );
    refused(
        "",
        r#"{ model: "gemini", contents: [], generationConfig: { maxOutputTokens: 9 } }"#,
        google,
        &[limit],
        unread,
    );
    // A place counts only under a context that names the request's API.
    for ctx in [
        "undefined",
        "{}",
        r#"{ get model() { throw new Error("stale extension context"); } }"#,
        r#"{ model: { api: "google-interactions" } }"#,
    ] {
        refused("", valid, ctx, &[limit], unread);
    }
    for invalid in ["null", "[]", "7"] {
        refused(
            "",
            &format!(r#"{{ modelId: "b", messages: [], inferenceConfig: {invalid} }}"#),
            bedrock,
            &[limit],
            "unsupported inferenceConfig shape",
        );
    }
    refused(
        "",
        r#"{ model: "gemini", contents: [], config: 7 }"#,
        google,
        &[limit],
        "unsupported config shape",
    );
    refused(
        "",
        r#"{ model: "m", max_tokens: 9, messages: [], generationConfig: 7 }"#,
        anthropic,
        &[limit],
        "unsupported generationConfig shape",
    );
    // No agent start gave this run the caller's own system text.
    refused(
        "",
        valid,
        anthropic,
        &[limit, (MODEL_EXECUTION_PLAIN_SYSTEM_ENV, "1")],
        "the system text could not be sent as written",
    );
    refused(
        "",
        r#"{ model: "gemini", config: { maxOutputTokens: 9 } }"#,
        google,
        &[limit],
        "unsupported Google GenAI payload shape",
    );
    for (http_options, reason) in [
        ("7", "unsupported config.httpOptions shape"),
        (
            r#"{ extraBody: "body" }"#,
            "unsupported config.httpOptions.extraBody shape",
        ),
        (
            r#"{ extraBody: { generationConfig: null } }"#,
            "unsupported config.httpOptions.extraBody.generationConfig shape",
        ),
        (
            r#"{ extraBody: { generation_config: { max_output_tokens: 4096 } } }"#,
            "unsupported config.httpOptions.extraBody.generation_config",
        ),
        (
            r#"{ extraBody: { generationConfig: { max_output_tokens: 4096 } } }"#,
            "unsupported config.httpOptions.extraBody.generationConfig.max_output_tokens",
        ),
    ] {
        refused(
            "",
            &format!(
                r#"{{ model: "gemini", contents: [], config: {{ httpOptions: {http_options} }} }}"#
            ),
            google,
            &[limit],
            reason,
        );
    }
    refused(
        "",
        "7",
        anthropic,
        &[limit],
        "unsupported provider payload shape",
    );
    refused(
        "",
        valid,
        anthropic,
        &[],
        "missing or invalid EIDNARA_MODEL_EXECUTION_MAX_OUTPUT_TOKENS",
    );
    // An empty variable would read as 0, and one that is no finite number would leave the request without a number.
    for value in ["", "many", "Infinity"] {
        refused(
            "",
            valid,
            anthropic,
            &[(MODEL_EXECUTION_MAX_OUTPUT_TOKENS_ENV, value)],
            "missing or invalid EIDNARA_MODEL_EXECUTION_MAX_OUTPUT_TOKENS",
        );
    }
    // A run that names its model sends nothing to another one, nor under a context that names none.
    let named = (MODEL_EXECUTION_MODEL_ENV, "openai/gpt-6");
    for (ctx, reason) in [
        (
            r#"{ model: { provider: "openai", id: "gpt-6.3-astra", api: "anthropic-messages" } }"#,
            "another model: openai/gpt-6.3-astra",
        ),
        (
            r#"{ model: { provider: "openrouter", id: "gpt-6", api: "anthropic-messages" } }"#,
            "another model: openrouter/gpt-6",
        ),
        ("undefined", "the request's model could not be read"),
        (anthropic, "the request's model could not be read"),
    ] {
        refused("", valid, ctx, &[limit, named], reason);
    }
    // An exception inside the rewrite ends the process with one fixed reason.
    let unexpected = "the provider payload could not be checked or rewritten";
    refused(
        r#"const messages = new Proxy([], { get(target, key) {
  if (key === "map") throw new Error("hostile message list");
  return Reflect.get(target, key);
} });"#,
        r#"{ model: "m", max_tokens: 4096, messages }"#,
        anthropic,
        &[limit],
        unexpected,
    );
    refused(
        "let reads = 0;",
        r#"Object.defineProperty({ model: "m", messages: [] }, "max_tokens", {
  enumerable: true,
  get() { if (reads++ === 0) throw new Error("hostile bound"); return 4096; },
})"#,
        anthropic,
        &[limit],
        unexpected,
    );
    // A refusal ends the process before the request is sent when writing standard error throws.
    let output = hook_driver_output(
        &driver(
            r#"process.stderr.write = () => { throw new Error("standard error closed"); };"#,
            r#"{ foo: "bar" }"#,
            anthropic,
        ),
        &[limit],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
}

/// `fixtures/pi-short-model-names.tsv` holds, for each name a user may write that is no listed id, the model that Pi's own search takes for it, whether that is the named model, and the Pi releases of which the line is true. The hook lets a run go on with the named model alone, and the id it gives in a refusal is one it takes once the user writes it.
fn pi_model_execution_hook_holds_a_run_to_the_named_model() {
    const NAMES: &str = include_str!("fixtures/pi-short-model-names.tsv");
    // Spellings that Pi's lists hold no case of.
    const OTHERS: &str = "\
openai\tGPT-5.4\tgpt-5.4\ttake
openai\tgpt-5.4\tgpt-5.4-2026-03-05\ttake
openai\tgpt-5.4\tgpt-5.4-mini\trefuse
openai\tgpt-5.4\tgpt-5.4-5\trefuse
openai\tgpt-5.4\tgpt-5.4-2026\trefuse
openai\t5.4\tgpt-5.4\trefuse
amazon-bedrock\tnova-pro\teu.us.amazon.nova-pro\trefuse
amazon-bedrock\tnova-pro\tus.amazon.nova-pro-v1:0-latest\trefuse
amazon-bedrock\tclaude-fable-5\tus.anthropic.claude-fable-5-1:0\trefuse
amazon-bedrock\tclaude-sonnet-4-5\tus.anthropic.claude-sonnet-4-5-v2:0\ttake
amazon-bedrock\tclaude-sonnet-4-5\tus.anthropic.claude-sonnet-4-5-v1\ttake
amazon-bedrock\tclaude-sonnet-4-5\tus.anthropic.claude-sonnet-4-5-v10\trefuse
amazon-bedrock\tgpt-oss-120b\topenai.gpt-oss-120b-1:0\ttake
amazon-bedrock\topenai.gpt-oss-120b\tus-gov.openai.gpt-oss-120b-1:0\trefuse
";
    let scratch = tempfile::tempdir().expect("scratch");
    let table = scratch.path().join("names.tsv");
    fs::write(&table, format!("{NAMES}{OTHERS}")).expect("names");
    // A refusal ends the process, so the driver answers each name with the first line that would have ended it.
    let stdout = run_hook_driver(
        r#"import { readFileSync } from "node:fs";
let handler;
hook({ on(name, fn) { if (name === "before_provider_request") handler = fn; } });
let written;
process.stderr.write = (text) => { written ??= text; return true; };
process.exit = () => { throw new Error("ended"); };
const answer = (provider, name, id) => {
  process.env.EIDNARA_MODEL_EXECUTION_MODEL = `${provider}/${name}`;
  written = undefined;
  try {
    handler({ payload: { model: id, max_tokens: 9, messages: [] } }, { model: { provider, id, api: "anthropic-messages" } });
  } catch {}
  return written ?? "take";
};
for (const line of readFileSync(process.env.NAMES, "utf8").trimEnd().split("\n")) {
  const [provider, name, id] = line.split("\t");
  console.log(JSON.stringify([answer(provider, name, id), answer(provider, `${name}:high`, id), answer(provider, id, id)]));
}
"#,
        &[
            (MODEL_EXECUTION_MAX_OUTPUT_TOKENS_ENV, "64"),
            ("NAMES", &table.to_string_lossy()),
        ],
    );
    let answers: Vec<[String; 3]> = stdout
        .lines()
        .map(|line| serde_json::from_str(line).expect("answers"))
        .collect();
    let rows: Vec<Vec<&str>> = NAMES
        .lines()
        .chain(OTHERS.lines())
        .map(|line| line.split('\t').collect())
        .collect();
    assert_eq!(answers.len(), rows.len());
    for (row, [answer, with_thinking_level, whole_id]) in rows.iter().zip(&answers) {
        let refusal = format!(
            "model_execution payload hook: another model: {}/{}\n",
            row[0], row[2]
        );
        let expected = match row[3] {
            "take" => "take",
            "refuse" => refusal.as_str(),
            other => panic!("{row:?}: {other}"),
        };
        assert_eq!(answer, expected, "{row:?}");
        assert_eq!(with_thinking_level, expected, "{row:?} with a level");
        assert_eq!(whole_id, "take", "{row:?} by its whole id");
    }
}

/// The runs of [`runs_that_the_hook_refused`] leave these lines on the standard error of the process that made them, each behind the time of a report, and nothing else: the reason of a refusal in the host's own words, and no byte of an id or of a text that the host does not know. That standard error is the subject, so this binary runs again as a child, which waits for the end of its input: a line that still waits when a process ends is dropped.
fn pi_run_that_the_hook_refused_leaves_the_reason_in_the_log() {
    let data = tempfile::tempdir().expect("the child's data root");
    let mut child = std::process::Command::new(std::env::current_exe().expect("current exe"))
        .env(FIXTURE_MODE_ENV, "hook_refusals")
        .env(STATE_ROOT_ENV, data.path())
        // Removing the data root also removes the child's scratch directories.
        .env("TMPDIR", data.path())
        .stdin(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("the child runs");
    let mut said = Vec::new();
    for line in BufReader::new(child.stderr.take().expect("stderr")).lines() {
        let line = line.expect("a line of text");
        // A report stands behind its time, `YYYY-MM-DDTHH:MM:SSZ`; a line without one is kept whole and matches no report.
        let text = match line.split_once(' ') {
            Some((time, text)) if time.len() == 20 && time.ends_with('Z') => text.to_owned(),
            _ => format!("no time: {line}"),
        };
        if text == "every run ended" {
            drop(child.stdin.take());
        }
        said.push(text);
    }
    assert!(child.wait().expect("the child ends").success(), "{said:?}");
    assert_eq!(
        said,
        [
            "eidnara-host: run no-bound: the Pi payload hook refused the request: no output-token field the request's model API reads; refusing to send without generation controls",
            "eidnara-host: run other-model: the Pi payload hook refused the request: another model",
            "every run ended",
        ]
    );
    // `hook_refusal` requires a reason whole, from its first byte to its last, on the last line that begins with the hook's prefix, and the whole head of another model.
    for unknown in [
        &b"model_execution payload hook: unsupported config shape\nmodel_execution payload hook: unsupported provider payload shape and more\n"[..],
        b"model_execution payload hook:  unsupported config shape\n",
        b"model_execution payload hook: unsupported config shape \n",
        b"model_execution payload hook: unsupported config\n",
        b"model_execution payload hook: another model\n",
    ] {
        assert_eq!(hook_refusal(unknown), None, "{}", unknown.escape_ascii());
    }
}

/// The child of the test above.
fn runs_that_the_hook_refused() {
    const NO_BOUND: &str = "model_execution payload hook: no output-token field the request's model API reads; refusing to send without generation controls\n";
    // The last line that begins with the hook's prefix holds the reason. The rate limit gives the error its class and delay.
    let among_others = format!(
        "Warning: 429 rate limit; retry after 7 seconds\nmodel_execution payload hook: unsupported config shape\n{NO_BOUND}Pi quotes model_execution payload hook: unsupported provider payload shape\n"
    );
    let plain = (
        "pi backend exited with status 1",
        ErrorClass::Permanent,
        None,
    );
    let another = PI_ANOTHER_MODEL_STATUS.to_string();
    let secret = format!("sk-{}\n", "q7".repeat(20));
    let behind_the_prefix = format!("model_execution payload hook: {secret}");
    // The host stops a child at the bound of its standard error. It reads at most 8 KiB at a time and keeps each read that fits, so the first one, with the hook's line, is kept; behind a longer read nothing would be kept, and this run would hold nothing. The text cannot pass the bound of `quick_limits`: it travels in a credential's value, which ends at 16 KiB.
    let limits = SubprocessLimits {
        max_stderr_bytes: 8 * 1024,
        ..quick_limits()
    };
    let past_the_bound = format!("{NO_BOUND}{}", "x".repeat(limits.max_stderr_bytes));
    let setup = RunSetup::new();
    for (run_id, status, stderr, expected) in [
        (
            "no-bound",
            "1",
            &*among_others,
            (plain.0, ErrorClass::Transient, Some(7)),
        ),
        (
            "other-model",
            &*another,
            "model_execution payload hook: another model: anthropic/a-private-id\n",
            (
                "pi has no model anthropic/m; it would use anthropic/a-private-id",
                ErrorClass::Permanent,
                None,
            ),
        ),
        ("secret", "1", &*secret, plain),
        ("secret-behind-the-prefix", "1", &*behind_the_prefix, plain),
        // The hook ends the process with a failing status where it refuses a request.
        (
            "clean-exit",
            "0",
            NO_BOUND,
            (
                "pi backend output rejected: output ended without a terminal event",
                ErrorClass::Permanent,
                None,
            ),
        ),
        // A child that the host stopped has no exit status.
        (
            "stopped",
            "1",
            &*past_the_bound,
            (
                "pi backend exceeded its bounded output limit",
                ErrorClass::Permanent,
                None,
            ),
        ),
    ] {
        let backend = pi_backend_with_limits(
            &setup,
            &[(EXIT_ENV, status), (STDERR_ENV, stderr)],
            Vec::new(),
            None,
            limits.clone(),
        );
        let mut asked = request(setup.project.path(), Harness::Pi, "anthropic/m", None);
        asked.run_id = run_id.to_owned();
        let (terminal, _) = execute(&backend, asked);
        let error = failed(&terminal);
        assert_eq!(
            (&*error.message, error.class, error.retry_after_secs),
            expected,
            "{run_id}"
        );
    }
    host_runtime::reportln!("every run ended");
    let _ = std::io::stdin().read_to_end(&mut Vec::new());
}

/// A run whose model Pi does not have fails for good with the name and the model Pi would have used, both under the provider the user wrote. Pi is not started for that name again, and another name is run as before.
fn pi_run_for_a_model_pi_does_not_have_names_both_models() {
    // The first line alone would read as a missing credential, which gets the canonical provider.
    const STDERR: &str = "Warning: 401 unauthorized\nmodel_execution payload hook: another model: openai-codex/gpt-6.3-astra\n";
    let expected = "pi has no model openai/gpt-6; it would use openai/gpt-6.3-astra";
    let status = &*PI_ANOTHER_MODEL_STATUS.to_string();
    let setup = RunSetup::new();
    let started = setup.out.path().join("argv.json");
    let refused = RefusedModels::default();
    let backend = pi_backend(
        &setup,
        &[(EXIT_ENV, status), (STDERR_ENV, STDERR)],
        Vec::new(),
        None,
    )
    .with_refused_models(refused.clone());
    for starts in [true, false] {
        let (terminal, _) = execute(
            &backend,
            request(setup.project.path(), Harness::Pi, "openai/gpt-6", None),
        );
        let error = failed(&terminal);
        assert_eq!(error.message, expected);
        assert_eq!(error.class, ErrorClass::Permanent);
        assert_eq!(started.exists(), starts);
        if starts {
            fs::remove_file(&started).expect("argv");
        }
    }
    assert_eq!(
        refused.taken_for("openai/gpt-6").as_deref(),
        Some("openai/gpt-6.3-astra")
    );
    assert_eq!(refused.taken_for("openai/gpt-6.1"), None);
    let (terminal, _) = execute(
        &backend,
        request(setup.project.path(), Harness::Pi, "openai/gpt-6.1", None),
    );
    assert!(failed(&terminal).message.contains("openai/gpt-6.1;"));
    assert!(started.exists());

    // A cleanup that failed stays in the text.
    let setup = RunSetup::new();
    let backend = pi_backend(
        &setup,
        &[
            (EXIT_ENV, status),
            (STDERR_ENV, STDERR),
            (SABOTAGE_ENV, "1"),
        ],
        Vec::new(),
        None,
    );
    let (terminal, _) = execute(
        &backend,
        request(
            setup.project.path(),
            Harness::Pi,
            "openai/gpt-6",
            Some(SYSTEM_SENTINEL),
        ),
    );
    let message = &failed(&terminal).message;
    assert!(
        message.starts_with(&format!("{expected}; additionally ")),
        "{message}"
    );
    repair_sabotaged_dir(&setup);
}

/// Only an id of the provider that was asked for, short and printable, is taken out of the child's standard error, and only behind the hook's own exit status. Pi itself ends with 1 for what fails in it, and the same line on standard error gives no id then.
fn pi_refusal_without_a_readable_id_stays_a_plain_failure() {
    let long = "x".repeat(257);
    let status = &*PI_ANOTHER_MODEL_STATUS.to_string();
    for (id, exit) in [
        ("openrouter/gpt-6.3-astra", status),
        ("openai-codex/", status),
        ("openai-codex/gpt 6", status),
        (&*format!("openai-codex/{long}"), status),
        ("openai-codex/gpt-6.3-astra", "1"),
    ] {
        let setup = RunSetup::new();
        let refused = RefusedModels::default();
        let backend = pi_backend(
            &setup,
            &[
                (EXIT_ENV, exit),
                (
                    STDERR_ENV,
                    &format!("model_execution payload hook: another model: {id}\n"),
                ),
            ],
            Vec::new(),
            None,
        )
        .with_refused_models(refused.clone());
        let (terminal, _) = execute(
            &backend,
            request(setup.project.path(), Harness::Pi, "openai/gpt-6", None),
        );
        assert_eq!(
            failed(&terminal).message,
            format!("pi backend exited with status {exit}"),
            "{id}"
        );
        assert!(refused.is_empty(), "{id}");
    }
}

// ---------------------------------------------------------------------------
// ---------------------------------------------------------------------------

fn success_transcripts_align_across_harnesses() {
    const ANSWER: &str = "The canonical answer";
    let oc_setup = RunSetup::new();
    let oc_transcript = write_transcript(
        oc_setup.scratch.path(),
        "success.ndjson",
        &opencode_success_lines(ANSWER),
    );
    let oc_backend = opencode_backend(
        &oc_setup,
        &[(TRANSCRIPT_FILE_ENV, &oc_transcript.to_string_lossy())],
    );
    let (oc_terminal, oc_events) = execute(
        &oc_backend,
        request(
            oc_setup.project.path(),
            Harness::OpenCode,
            "anthropic/claude-test",
            None,
        ),
    );

    let pi_setup = RunSetup::new();
    let pi_transcript = write_transcript(
        pi_setup.scratch.path(),
        "success.ndjson",
        &pi_success_lines(ANSWER, "stop"),
    );
    let pi_backend = pi_backend(
        &pi_setup,
        &[(TRANSCRIPT_FILE_ENV, &pi_transcript.to_string_lossy())],
        Vec::new(),
        None,
    );
    let (pi_terminal, pi_events) = execute(
        &pi_backend,
        request(
            pi_setup.project.path(),
            Harness::Pi,
            "anthropic/claude-test",
            None,
        ),
    );

    // wire families.
    assert_eq!(oc_terminal, pi_terminal);
    assert_eq!(&oc_events[1..], &pi_events[1..]);
    assert_eq!(
        oc_events[0],
        BackendEvent::HarnessDispatch {
            harness: Harness::OpenCode,
        }
    );
    assert_eq!(
        pi_events[0],
        BackendEvent::HarnessDispatch {
            harness: Harness::Pi,
        }
    );
    assert_eq!(
        &oc_events[1..],
        &[BackendEvent::AssistantText {
            text: ANSWER.to_owned(),
            finish_reason: None,
        }]
    );
}

fn run_opencode_transcript(lines: &[serde_json::Value]) -> (BackendTerminal, Vec<BackendEvent>) {
    run_opencode_exiting(lines, "0")
}

/// OpenCode writes the error of a session to its output, nothing to stderr, and exits with 1.
fn run_opencode_error(error: serde_json::Value) -> (BackendTerminal, Vec<BackendEvent>) {
    run_opencode_exiting(
        &[
            serde_json::json!({"type": "error", "timestamp": 1, "sessionID": "ses_x", "error": error}),
        ],
        "1",
    )
}

fn run_opencode_exiting(
    lines: &[serde_json::Value],
    exit: &str,
) -> (BackendTerminal, Vec<BackendEvent>) {
    let setup = RunSetup::new();
    let transcript = write_transcript(setup.scratch.path(), "t.ndjson", lines);
    let backend = opencode_backend(
        &setup,
        &[
            (TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy()),
            (EXIT_ENV, exit),
        ],
    );
    execute(
        &backend,
        request(
            setup.project.path(),
            Harness::OpenCode,
            "anthropic/claude-test",
            None,
        ),
    )
}

fn run_pi_transcript(lines: &[serde_json::Value]) -> (BackendTerminal, Vec<BackendEvent>) {
    let setup = RunSetup::new();
    let transcript = write_transcript(setup.scratch.path(), "t.ndjson", lines);
    let backend = pi_backend(
        &setup,
        &[(TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy())],
        Vec::new(),
        None,
    );
    execute(
        &backend,
        request(
            setup.project.path(),
            Harness::Pi,
            "anthropic/claude-test",
            None,
        ),
    )
}

fn provider_error_metadata_preserved() {
    // A transient rate limit includes an explicit retry delay.
    let (terminal, _) = run_opencode_error(
        serde_json::json!({"name": "APIError", "data": {"message": "Rate limit exceeded", "statusCode": 429, "retryAfter": 120, "isRetryable": true}}),
    );
    let error = failed(&terminal);
    assert_eq!(error.class, ErrorClass::Transient);
    assert_eq!(error.retry_after_secs, Some(120));
    assert_eq!(error.provider_code.as_deref(), Some("APIError"));
    // Provider text steers classification but never rides the wire.
    // The adapter emits a host-authored structural message instead of provider text.
    assert!(
        !error.message.contains("Rate limit exceeded"),
        "provider text must not be forwarded: {:?}",
        error.message
    );
    assert_eq!(
        error.message,
        "opencode provider reported an error (status 429) before it exited with status 1"
    );

    for (error, class, message) in [
        // The response status names an authentication failure.
        (
            serde_json::json!({"name": "APIError", "data": {"message": "Invalid credentials", "statusCode": 401}}),
            ErrorClass::AuthRequired,
            "opencode provider reported an error (status 401)",
        ),
        (
            serde_json::json!({"name": "APIError", "data": {"message": "Forbidden", "statusCode": 403}}),
            ErrorClass::AuthRequired,
            "opencode provider reported an error (status 403)",
        ),
        // Bedrock names in a header that it denies the model and not the credential.
        (
            serde_json::json!({"name": "APIError", "data": {
                "message": "You don't have access to the model with the specified model ID.",
                "statusCode": 403,
                "responseHeaders": {"x-amzn-errortype": "AccessDeniedException"},
            }}),
            ErrorClass::Permanent,
            "opencode provider reported an error (status 403)",
        ),
        (
            serde_json::json!({"name": "APIError", "data": {"message": "model does not exist"}}),
            ErrorClass::Permanent,
            "opencode provider reported an error",
        ),
        // What 1.19.6 writes for a fault of its own.
        (
            serde_json::json!({"name": "UnknownError", "data": {"message": "Unexpected server error. Check server logs for details.", "ref": "err_1"}}),
            ErrorClass::Permanent,
            "opencode reported a fault of its own without a reason; it can end so for a model name that it does not know",
        ),
    ] {
        let (terminal, _) = run_opencode_error(error);
        let error = failed(&terminal);
        assert_eq!(error.class, class, "{message}");
        assert_eq!(
            error.message,
            format!("{message} before it exited with status 1")
        );
        assert_eq!(error.retry_after_secs, None);
    }

    // The parser treats a `length` finish reason as `FinishReason::Length`, not an error.
    let (terminal, events) = run_opencode_transcript(&[
        serde_json::json!({"type": "text", "part": {"type": "text", "text": "truncated"}}),
        serde_json::json!({"type": "step_finish", "part": {"type": "step-finish", "reason": "length"}}),
    ]);
    assert_eq!(
        terminal,
        BackendTerminal::Completed {
            finish_reason: FinishReason::Length
        }
    );
    assert_eq!(events.len(), 2);

    // The Pi unit carries the length-class step reason read by `length_capped` detection.
    let (terminal, events) = run_pi_transcript(&pi_success_lines("truncated", "length"));
    assert_eq!(
        terminal,
        BackendTerminal::Completed {
            finish_reason: FinishReason::Length
        }
    );
    assert_eq!(
        events,
        vec![
            BackendEvent::HarnessDispatch {
                harness: Harness::Pi,
            },
            BackendEvent::AssistantText {
                text: "truncated".to_owned(),
                finish_reason: Some(FinishReason::Length),
            },
        ]
    );

    // The classifier identifies Pi context overflow from the provider message.
    let (terminal, _) = run_pi_transcript(&pi_error_lines(
        "prompt is too long: maximum context exceeded",
    ));
    assert_eq!(failed(&terminal).class, ErrorClass::ContextOverflow);

    // The parser classifies the Pi failure as transient and extracts its retry delay.
    let (terminal, _) = run_pi_transcript(&pi_error_lines(
        "provider overloaded, retry after 45 seconds",
    ));
    let error = failed(&terminal);
    assert_eq!(error.class, ErrorClass::Transient);
    assert_eq!(error.retry_after_secs, Some(45));

    let (terminal, _) = run_pi_transcript(&pi_error_lines("No API key found for openai-codex"));
    assert_eq!(failed(&terminal).class, ErrorClass::AuthRequired);

    // A numeric status code must appear as a standalone number; digits inside identifiers do not classify the failure.
    let (terminal, _) = run_pi_transcript(&pi_error_lines(
        "upstream refused the call (request id req-40123, trace 5031)",
    ));
    assert_eq!(
        failed(&terminal).class,
        ErrorClass::Permanent,
        "digits inside an identifier must not be read as 401/503"
    );
    let (terminal, _) = run_pi_transcript(&pi_error_lines("provider returned 401 for this key"));
    assert_eq!(failed(&terminal).class, ErrorClass::AuthRequired);
    let (terminal, _) = run_pi_transcript(&pi_error_lines("upstream said 503, try later"));
    assert_eq!(failed(&terminal).class, ErrorClass::Transient);
}

/// What the transcript already holds of a stop or of an error that can be about the content is the run's end behind a
/// child that exits with another status, also where its last line was cut. Pi's second provider gets no request then,
/// though the text reads as a refused credential. Rejects the exit's own message and class, and a second send.
fn an_end_for_the_content_outlives_the_childs_own_end_and_gets_no_second_provider() {
    use host_runtime::model_execution::backend::{is_content_doubt, is_content_filter};

    let mut stopped = opencode_success_lines("unkept text");
    stopped[2]["part"]["reason"] = serde_json::json!("content-filter");
    let (terminal, events) = run_opencode_exiting(&stopped, "2");
    assert!(
        is_content_filter(&failed(&terminal).message),
        "{terminal:?}"
    );
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, BackendEvent::AssistantText { .. }))
    );
    let (terminal, _) = run_opencode_exiting(&opencode_success_lines("unkept text"), "2");
    assert_eq!(
        failed(&terminal).message,
        "opencode backend exited with status 2"
    );

    for (text, exit, doubted) in [
        ("403: Made up: your input was flagged, try again", "0", true),
        ("403: Made up: your input was flagged, try again", "2", true),
        ("403: Made up: the key was refused", "0", false),
    ] {
        let setup = RunSetup::new();
        let transcript = write_transcript(setup.scratch.path(), "t.ndjson", &pi_error_lines(text));
        if exit != "0" {
            let whole = fs::read_to_string(&transcript).expect("transcript");
            fs::write(&transcript, whole + r#"{"type": "mess"#).expect("a cut line");
        }
        let envelope = [
            (TRANSCRIPT_FILE_ENV, &*transcript.to_string_lossy()),
            (EXIT_ENV, exit),
            (STDERR_ENV, "503 overloaded"),
        ];
        let (terminal, events) = execute(
            &pi_backend(&setup, &envelope, Vec::new(), None),
            request(setup.project.path(), Harness::Pi, "openai/gpt-5", None),
        );
        let error = failed(&terminal);
        assert_eq!(
            is_content_doubt(&error.message),
            doubted,
            "{text} {exit} {error:?}"
        );
        assert_eq!(
            events.contains(&BackendEvent::AttemptReplaced),
            !doubted,
            "{text} {exit}"
        );
    }
}

fn opencode_filter_passes_only_its_tally() {
    use host_runtime::model_execution::backend::is_content_filter;
    use serde_json::json;

    const UNKEPT: &str = "unkept text";
    let tally = TokenUsage::from_wire(&json!({
        "input": 10, "output": 10, "cache_read": 0, "cache_write": 0
    }))
    .unwrap();
    for (exit, has_text, written, lost, expected) in [
        ("1", true, 10, false, Some(tally)),
        ("1", false, 10, false, Some(tally)),
        ("0", true, 10, false, Some(tally)),
        ("1", true, 0, false, None),
        // The stop is the end also where the connection was lost behind it, and its step was finished and counted.
        ("1", true, 10, true, Some(tally)),
    ] {
        let mut lines = opencode_success_lines(UNKEPT);
        lines[2]["part"]["reason"] = json!("content-filter");
        lines[2]["part"]["tokens"] = json!({
            "input": 10, "output": written, "reasoning": if written == 0 { 2 } else { 0 },
            "cache": {"read": 0, "write": 0}
        });
        if !has_text {
            lines.remove(1);
        }
        lines.push(if lost {
            json!({"type": "error", "error": {"name": "UnknownError", "data": {"message": "read ECONNRESET"}}})
        } else {
            json!({"type": "error", "error": {"name": "ContentFilterError", "data": {"message": "blocked"}}})
        });
        let (terminal, events) = run_opencode_exiting(&lines, exit);
        let error = failed(&terminal);
        assert!(is_content_filter(&error.message), "{error:?}");
        assert!(!error.message.contains(UNKEPT));
        assert_eq!(
            error.message.ends_with(" before it exited with status 1"),
            exit == "1"
        );
        let mut expected_events = vec![BackendEvent::HarnessDispatch {
            harness: Harness::OpenCode,
        }];
        expected_events.extend(expected.map(BackendEvent::ReportedUsage));
        assert_eq!(
            events, expected_events,
            "exit {exit}, written {written}, lost {lost}"
        );
    }
}

/// The error of a run that exits with 1 is taken where the whole output is well formed and the whole prompt went in, and never with a part of an answer.
fn an_error_before_exit_1_is_the_runs_end() {
    let error = |message: &str, status: u64| {
        serde_json::json!({
            "type": "error",
            "error": {"name": "APIError", "data": {"message": message, "statusCode": status}},
        })
    };
    let text =
        serde_json::json!({"type": "text", "part": {"type": "text", "text": "HALF-AN-ANSWER"}});
    let no_text = |events: &[BackendEvent]| {
        assert!(
            !events
                .iter()
                .any(|event| matches!(event, BackendEvent::AssistantText { .. })),
            "{events:?}"
        );
    };

    // OpenCode can write one failure twice: as it was, or without what the provider said.
    let bare = serde_json::json!({
        "type": "error",
        "error": {"name": "UnknownError", "data": {"message": "prompt failed"}},
    });
    for again in [error("no such model", 404), bare.clone()] {
        let lines = [text.clone(), error("no such model", 404), again];
        let (terminal, events) = run_opencode_exiting(&lines, "1");
        assert_eq!(
            failed(&terminal).message,
            "opencode provider reported an error (status 404) before it exited with status 1"
        );
        no_text(&events);

        // Behind a clean exit a second error stays a contradiction.
        let (terminal, events) = run_opencode_exiting(&lines, "0");
        assert_eq!(
            failed(&terminal).message,
            "opencode backend output rejected: contradictory terminal at line 3"
        );
        no_text(&events);
    }

    let mut answered_then_failed = opencode_success_lines("HALF-AN-ANSWER");
    answered_then_failed.push(error("late failure", 500));
    let without_a_name = serde_json::json!({"type": "error", "error": "no such model"});
    let without_data = serde_json::json!({"type": "error", "error": {"name": "UnknownError"}});
    for (lines, exit) in [
        // An answer is worth nothing behind a failed exit.
        (opencode_success_lines("HALF-AN-ANSWER"), "1"),
        (answered_then_failed, "1"),
        (vec![without_a_name.clone()], "1"),
        // A second line is read as the first is, and may not say something else.
        (vec![error("no", 404), without_a_name], "1"),
        (vec![error("no", 404), without_data], "1"),
        (vec![error("no", 404), error("no", 403)], "1"),
        (vec![bare, error("no", 404)], "1"),
        // The run went on behind its error.
        (
            vec![error("no", 404), serde_json::json!({"type": "step_start"})],
            "1",
        ),
        (vec![text], "1"),
        (Vec::new(), "1"),
        (vec![error("no", 404)], "3"),
    ] {
        let (terminal, events) = run_opencode_exiting(&lines, exit);
        assert_eq!(
            failed(&terminal).message,
            format!("opencode backend exited with status {exit}"),
            "{lines:?}"
        );
        no_text(&events);
    }

    // A run that never read its whole prompt says nothing of it.
    let setup = RunSetup::new();
    let transcript = write_transcript(setup.scratch.path(), "unread.ndjson", &[error("no", 404)]);
    let backend = opencode_backend(
        &setup,
        &[
            (TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy()),
            (BEHAVIOR_ENV, "ignore_stdin_print_transcript"),
            (EXIT_ENV, "1"),
        ],
    );
    let mut request = request(setup.project.path(), Harness::OpenCode, "anthropic/m", None);
    request.prompt = "p".repeat(1024 * 1024);
    let (terminal, _) = execute(&backend, request);
    assert_eq!(
        failed(&terminal).message,
        "opencode backend exited with status 1"
    );
}

/// Provider-supplied retry delays from text and `retryAfter` clamp to 3600 seconds.
fn hostile_retry_delays_are_clamped() {
    let (terminal, _) = run_opencode_error(
        serde_json::json!({"name": "APIError", "data": {"message": "Rate limit exceeded", "statusCode": 429, "retryAfter": 99_999_999_999u64, "isRetryable": true}}),
    );
    assert_eq!(failed(&terminal).retry_after_secs, Some(3600));

    let (terminal, _) = run_opencode_error(
        serde_json::json!({"name": "APIError", "data": {"message": "overloaded, retrying after 99999999999 seconds"}}),
    );
    assert_eq!(failed(&terminal).retry_after_secs, Some(3600));

    let (terminal, _) = run_pi_transcript(&pi_error_lines(
        "provider overloaded, retry after 99999999999 seconds",
    ));
    assert_eq!(failed(&terminal).retry_after_secs, Some(3600));

    let (terminal, _) = run_pi_transcript(&pi_error_lines("overloaded, retry after 45 seconds"));
    assert_eq!(failed(&terminal).retry_after_secs, Some(45));

    // A number following `retry` without an explicit delay form does not create a retry delay.
    // backoff.
    let (terminal, _) = run_pi_transcript(&pi_error_lines(
        "temporarily overloaded, please retry. request id 8412345",
    ));
    assert_eq!(failed(&terminal).retry_after_secs, None);

    let (terminal, _) = run_pi_transcript(&pi_error_lines("rate limited, retry in 2 minutes"));
    assert_eq!(failed(&terminal).retry_after_secs, Some(120));
}

/// The adapter rejects a `system` prompt whose inline OpenCode config exceeds Linux's per-environment-string `MAX_ARG_STRLEN` before spawning a child.
fn opencode_oversized_inline_config_rejected_before_spawn() {
    let setup = RunSetup::new();
    let transcript = write_transcript(
        setup.scratch.path(),
        "success.ndjson",
        &opencode_success_lines("never reached"),
    );
    let backend = opencode_backend(
        &setup,
        &[(TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy())],
    );
    let oversized_system =
        "s".repeat(host_runtime::model_execution::config::MAX_OPENCODE_CONFIG_BYTES + 1);
    let request = request(
        setup.project.path(),
        Harness::OpenCode,
        "anthropic/claude-test",
        Some(&oversized_system),
    );
    let (terminal, events) = execute(&backend, request);
    let error = failed(&terminal);
    assert_eq!(error.class, ErrorClass::Permanent);
    assert!(
        error.message.contains("environment-string ceiling"),
        "{:?}",
        error.message
    );
    assert!(
        !error.message.contains("ssss"),
        "the oversized system prompt must not leak into the diagnostic"
    );
    assert_eq!(
        events,
        vec![BackendEvent::HarnessDispatch {
            harness: Harness::OpenCode,
        }]
    );
    assert!(
        !setup.out.path().join("argv.json").exists(),
        "the rejection must land before any child was spawned"
    );
}

fn malformed_outputs_one_bounded_failure() {
    const LINE_SECRET: &str = "SECRET-LINE-SENTINEL";

    let assert_bounded = |terminal: &BackendTerminal, needle: &str| {
        let error = failed(terminal);
        assert!(
            error.message.contains(needle),
            "expected {needle:?} in {:?}",
            error.message
        );
        assert!(
            !error.message.contains(LINE_SECRET),
            "raw output leaked into diagnostics"
        );
        assert!(
            !error.message.contains(PROMPT_SENTINEL),
            "prompt leaked into diagnostics"
        );
        assert!(error.message.len() < 300, "diagnostic is unbounded");
    };

    // The adapter rejects malformed JSON after valid text.
    let setup = RunSetup::new();
    let path = setup.scratch.path().join("malformed.ndjson");
    fs::write(
        &path,
        format!(
            "{}\n{LINE_SECRET} not json {{\n",
            serde_json::json!({"type": "text", "part": {"type": "text", "text": "ok"}})
        ),
    )
    .expect("transcript");
    let backend = opencode_backend(&setup, &[(TRANSCRIPT_FILE_ENV, &path.to_string_lossy())]);
    let (terminal, _) = execute(
        &backend,
        request(setup.project.path(), Harness::OpenCode, "anthropic/m", None),
    );
    assert_bounded(&terminal, "malformed json at line 2");

    // Non-UTF-8 output.
    let setup = RunSetup::new();
    let path = setup.scratch.path().join("binary.ndjson");
    fs::write(&path, [0xFF, 0xFE, 0x00, b'\n']).expect("transcript");
    let backend = opencode_backend(&setup, &[(TRANSCRIPT_FILE_ENV, &path.to_string_lossy())]);
    let (terminal, _) = execute(
        &backend,
        request(setup.project.path(), Harness::OpenCode, "anthropic/m", None),
    );
    assert_bounded(&terminal, "non-utf8 output at line 1");

    // The adapter rejects a clean exit with no terminal event.
    let (terminal, _) = run_pi_transcript(&pi_success_lines("hi", "stop")[..4]);
    assert_bounded(&terminal, "without a terminal event");

    // A nonzero exit rejects even a complete transcript.
    let setup = RunSetup::new();
    let transcript = write_transcript(
        setup.scratch.path(),
        "t.ndjson",
        &opencode_success_lines("ok"),
    );
    let backend = opencode_backend(
        &setup,
        &[
            (TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy()),
            (EXIT_ENV, "3"),
        ],
    );
    let (terminal, _) = execute(
        &backend,
        request(setup.project.path(), Harness::OpenCode, "anthropic/m", None),
    );
    assert_bounded(&terminal, "exited with status 3");

    // The adapter rejects a transcript that emits success followed by error.
    let mut lines = opencode_success_lines("ok");
    lines.push(serde_json::json!({
        "type": "error",
        "error": {"name": "APIError", "data": {"message": "late failure"}},
    }));
    let (terminal, _) = run_opencode_transcript(&lines);
    assert_bounded(&terminal, "contradictory terminal");

    // The adapter rejects content after the terminal event.
    let mut lines = opencode_success_lines("ok");
    lines.push(serde_json::json!({
        "type": "text",
        "timestamp": 4,
        "sessionID": "ses_x",
        "part": {"type": "text", "text": "post-terminal smuggle"},
    }));
    let (terminal, _) = run_opencode_transcript(&lines);
    assert_bounded(&terminal, "text event after the terminal at line 4");

    // The adapter rejects tool invocations when the run declares zero tools.
    // lifecycle metadata.
    let mut lines = opencode_success_lines("ok");
    lines.insert(
        1,
        serde_json::json!({
            "type": "tool_use",
            "timestamp": 2,
            "sessionID": "ses_x",
            "part": {"type": "tool-use", "name": "read"},
        }),
    );
    let (terminal, _) = run_opencode_transcript(&lines);
    assert_bounded(&terminal, "tool_use event in a tool-less run at line 2");

    // The adapter rejects unknown event types to prevent accepting JSON vocabulary drift.
    let (terminal, _) = run_pi_transcript(&[serde_json::json!({"type": "wire_novelty"})]);
    assert_bounded(&terminal, "unknown event type at line 1");

    // Pi tool activity in a zero-tool run is a contract failure, matching the OpenCode `tool_use` rule.
    let mut lines = pi_success_lines("tooled", "stop");
    lines.insert(
        2,
        serde_json::json!({"type": "tool_execution_start", "toolCallId": "t1", "toolName": "read", "args": {}}),
    );
    let (terminal, _) = run_pi_transcript(&lines);
    assert_bounded(
        &terminal,
        "tool execution event in a tool-less run at line 3",
    );

    // Discarded update lines keep their line numbers, and a malformed or unknown line after them is still rejected.
    let updates = pi_quadratic_lines("abcdef", 2);
    let mut head = String::new();
    for line in &updates[..8] {
        head.push_str(&serde_json::to_string(line).expect("line"));
        head.push('\n');
    }
    for (tail, needle) in [
        (
            format!("{{\"type\":\"message_update\",\"note\":\"{LINE_SECRET}\"\n"),
            "malformed json at line 9",
        ),
        (
            format!("{{\"type\":\"message_update\",\"type\":\"{LINE_SECRET}\"}}\n"),
            "unknown event type at line 9",
        ),
    ] {
        let setup = RunSetup::new();
        let path = setup.scratch.path().join("update.ndjson");
        fs::write(&path, format!("{head}{tail}")).expect("transcript");
        let backend = pi_backend(
            &setup,
            &[(TRANSCRIPT_FILE_ENV, &path.to_string_lossy())],
            Vec::new(),
            None,
        );
        let (terminal, _) = execute(
            &backend,
            request(setup.project.path(), Harness::Pi, "anthropic/m", None),
        );
        assert_bounded(&terminal, needle);
    }
}

fn output_flood_stopped_and_redacted() {
    const FLOOD_SECRET: &str = "FLOOD-SECRET-SENTINEL";
    for behavior in ["flood_stdout", "flood_stderr"] {
        let setup = RunSetup::new();
        let limits = SubprocessLimits {
            run_timeout: Duration::from_secs(30),
            termination_grace: Duration::from_secs(2),
            drain_grace: Duration::from_millis(200),
            max_stdout_bytes: 64 * 1024,
            max_streamed_stdout_bytes:
                host_runtime::model_execution::config::MAX_BACKEND_STREAMED_STDOUT_BYTES,
            max_stderr_bytes: 16 * 1024,
        };
        let backend = pi_backend_with_limits(
            &setup,
            &[(BEHAVIOR_ENV, behavior), (SECRET_ENV, FLOOD_SECRET)],
            Vec::new(),
            None,
            limits,
        );
        let started = Instant::now();
        let (terminal, _) = execute(
            &backend,
            request(setup.project.path(), Harness::Pi, "anthropic/m", None),
        );
        let elapsed = started.elapsed();
        assert!(
            elapsed < Duration::from_secs(20),
            "{behavior}: the flood was stopped by the byte bound, not the timeout ({elapsed:?})"
        );
        let error = failed(&terminal);
        assert!(
            error.message.contains("bounded output limit"),
            "{behavior}: {:?}",
            error.message
        );
        assert!(!error.message.contains(FLOOD_SECRET));
        assert!(!error.message.contains(PROMPT_SENTINEL));
        // The adapter reaps the leader before `execute` resolves.
        assert_leader_already_reaped(read_pid(&setup.out.path().join("leader.pid")));
    }
}

/// Repeated partial assistant messages make the stream size quadratic in the answer length for fixed `delta_chars`.
fn pi_quadratic_lines(answer: &str, delta_chars: usize) -> Vec<serde_json::Value> {
    let assistant = |text: &str, stop_reason: Option<&str>| {
        let mut message = serde_json::json!({
            "role": "assistant",
            "content": [{"type": "text", "text": text}],
            "api": "bedrock-converse-stream",
            "provider": "amazon-bedrock",
            "model": "m",
        });
        if let Some(reason) = stop_reason {
            message["stopReason"] = serde_json::json!(reason);
        }
        message
    };
    let user = serde_json::json!({"role": "user", "content": [{"type": "text", "text": "prompt"}]});
    let mut lines = vec![
        serde_json::json!({"type": "session", "version": 3, "id": "s", "timestamp": "t", "cwd": "/"}),
        serde_json::json!({"type": "agent_start"}),
        serde_json::json!({"type": "turn_start"}),
        serde_json::json!({"type": "message_start", "message": user}),
        serde_json::json!({"type": "message_end", "message": user}),
        serde_json::json!({"type": "message_start", "message": {"role": "assistant", "content": []}}),
    ];
    let chars: Vec<char> = answer.chars().collect();
    for end in (delta_chars..=chars.len()).step_by(delta_chars) {
        let partial: String = chars[..end].iter().collect();
        let delta: String = chars[end - delta_chars..end].iter().collect();
        lines.push(serde_json::json!({
            "type": "message_update",
            "message": assistant(&partial, None),
            "assistantMessageEvent": {
                "type": "text_delta",
                "contentIndex": 0,
                "delta": delta,
                "partial": assistant(&partial, None),
            },
        }));
    }
    let last = assistant(answer, Some("stop"));
    lines.push(serde_json::json!({"type": "message_end", "message": last}));
    lines.push(serde_json::json!({"type": "turn_end", "message": last, "toolResults": []}));
    lines.push(serde_json::json!({"type": "agent_end", "messages": [user, last]}));
    lines
}

fn pi_quadratic_update_stream_completes_within_the_retained_bound() {
    let answer: String = (0..24_000)
        .map(|index| char::from(b'a' + (index % 26) as u8))
        .collect();
    let lines = pi_quadratic_lines(&answer, 50);
    let setup = RunSetup::new();
    let transcript = write_transcript(setup.scratch.path(), "quadratic.ndjson", &lines);
    let streamed = fs::metadata(&transcript).expect("transcript size").len();
    let limits = quick_limits();
    assert!(
        streamed > 2 * limits.max_stdout_bytes as u64,
        "the stream must exceed the retained bound: {streamed}"
    );
    let backend = pi_backend_with_limits(
        &setup,
        &[(TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy())],
        Vec::new(),
        None,
        limits,
    );
    let (terminal, events) = execute(
        &backend,
        request(setup.project.path(), Harness::Pi, "anthropic/m", None),
    );
    assert!(
        matches!(
            terminal,
            BackendTerminal::Completed {
                finish_reason: FinishReason::Completed
            }
        ),
        "{terminal:?}"
    );
    assert!(
        events.iter().any(
            |event| matches!(event, BackendEvent::AssistantText { text, .. } if *text == answer)
        ),
        "the final answer is published whole"
    );
}

fn pi_runaway_update_stream_stopped_by_the_streamed_bound() {
    const FLOOD_SECRET: &str = "UPDATE-FLOOD-SENTINEL";
    let setup = RunSetup::new();
    // `discard_lines` keeps one newline byte per complete line selected by `discard`.
    // Setting `max_stdout_bytes` to `usize::MAX` makes the streamed bound the effective output-size limit.
    let limits = SubprocessLimits {
        run_timeout: Duration::from_secs(30),
        termination_grace: Duration::from_secs(2),
        drain_grace: Duration::from_millis(200),
        max_stdout_bytes: usize::MAX,
        max_streamed_stdout_bytes: 8 * 1024 * 1024,
        max_stderr_bytes: 16 * 1024,
    };
    let backend = pi_backend_with_limits(
        &setup,
        &[
            (BEHAVIOR_ENV, "flood_message_update"),
            (SECRET_ENV, FLOOD_SECRET),
        ],
        Vec::new(),
        None,
        limits,
    );
    let started = Instant::now();
    let (terminal, _) = execute(
        &backend,
        request(setup.project.path(), Harness::Pi, "anthropic/m", None),
    );
    let elapsed = started.elapsed();
    assert!(
        elapsed < Duration::from_secs(20),
        "the streamed bound, not the timeout, stopped the flood ({elapsed:?})"
    );
    let error = failed(&terminal);
    assert!(
        error.message.contains("bounded output limit"),
        "{:?}",
        error.message
    );
    assert!(!error.message.contains(FLOOD_SECRET));
    assert_leader_already_reaped(read_pid(&setup.out.path().join("leader.pid")));
}

fn pi_oversized_final_answer_refused() {
    let answer = "x".repeat(96 * 1024);
    let setup = RunSetup::new();
    let transcript = write_transcript(
        setup.scratch.path(),
        "oversized.ndjson",
        &pi_success_lines(&answer, "stop"),
    );
    let limits = SubprocessLimits {
        max_stdout_bytes: 64 * 1024,
        ..quick_limits()
    };
    let backend = pi_backend_with_limits(
        &setup,
        &[(TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy())],
        Vec::new(),
        None,
        limits,
    );
    let (terminal, events) = execute(
        &backend,
        request(setup.project.path(), Harness::Pi, "anthropic/m", None),
    );
    let error = failed(&terminal);
    assert!(
        error.message.contains("bounded output limit"),
        "{:?}",
        error.message
    );
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, BackendEvent::AssistantText { .. })),
        "{events:?}"
    );
}

// ---------------------------------------------------------------------------
// Process-group lifecycle.
// ---------------------------------------------------------------------------

fn timeout_reaps_leader_and_grandchild() {
    let setup = RunSetup::new();
    let limits = SubprocessLimits {
        run_timeout: Duration::from_millis(1500),
        termination_grace: Duration::from_secs(2),
        drain_grace: Duration::from_millis(200),
        max_stdout_bytes: 1024 * 1024,
        max_streamed_stdout_bytes:
            host_runtime::model_execution::config::MAX_BACKEND_STREAMED_STDOUT_BYTES,
        max_stderr_bytes: 64 * 1024,
    };
    let backend = pi_backend_with_limits(
        &setup,
        &[(BEHAVIOR_ENV, "grandchild_hang")],
        Vec::new(),
        None,
        limits,
    );
    let (terminal, _) = execute(
        &backend,
        request(setup.project.path(), Harness::Pi, "anthropic/m", None),
    );
    let error = failed(&terminal);
    assert!(error.message.contains("timed out"), "{:?}", error.message);
    assert_eq!(error.class, ErrorClass::Transient);
    assert_leader_already_reaped(read_pid(&setup.out.path().join("leader.pid")));
    assert_process_gone(read_pid(&setup.out.path().join("grandchild.pid")));
}

/// Rejects an adapter that adds its run timeout to a clock ahead of the check that `run` makes: a timeout that no clock can hold is a panic there. The longest one that is allowed still starts the harness.
fn assert_an_unholdable_timeout_is_refused(
    harness: Harness,
    model: &str,
    start: impl Fn(&RunSetup, SubprocessLimits) -> Box<dyn LlmExecutionBackend>,
) {
    let longest = host_runtime::config::MAX_CONFIG_DURATION;
    for run_timeout in [Duration::MAX, longest + Duration::from_nanos(1), longest] {
        let setup = RunSetup::new();
        let limits = SubprocessLimits {
            run_timeout,
            ..quick_limits()
        };
        let backend = start(&setup, limits);
        let (terminal, _) = execute(
            &*backend,
            request(setup.project.path(), harness, model, None),
        );
        let started = setup.out.path().join("argv.json").exists();
        assert_eq!(started, run_timeout == longest, "{run_timeout:?}");
        if !started {
            let error = failed(&terminal);
            let refused = format!(
                "{} backend run could not start (invalid input parameter)",
                harness.as_str()
            );
            assert_eq!(error.message, refused);
            assert_eq!(error.class, ErrorClass::Permanent);
        }
    }
}

fn opencode_refuses_a_run_timeout_that_no_clock_holds() {
    let model = "anthropic/claude-test";
    assert_an_unholdable_timeout_is_refused(Harness::OpenCode, model, |setup, limits| {
        Box::new(opencode_backend_with_limits(setup, &[], limits))
    });
}

/// The same for Pi, where the refused timeout is answered ahead of a model that Pi is known not to have.
fn pi_refuses_a_run_timeout_that_no_clock_holds() {
    let model = "openai/gpt-6";
    assert_an_unholdable_timeout_is_refused(Harness::Pi, model, |setup, limits| {
        let refused = RefusedModels::default();
        let past = limits.run_timeout > host_runtime::config::MAX_CONFIG_DURATION;
        if past && limits.run_timeout != Duration::MAX {
            refused.record(model, "openai/other");
        }
        let backend = pi_backend_with_limits(setup, &[], Vec::new(), None, limits);
        Box::new(backend.with_refused_models(refused))
    });
}

fn pi_lingering_child_drained_after_terminal() {
    let setup = RunSetup::new();
    let transcript = write_transcript(
        setup.scratch.path(),
        "linger.ndjson",
        &pi_success_lines("late exit", "stop"),
    );
    let limits = SubprocessLimits {
        run_timeout: Duration::from_secs(30),
        termination_grace: Duration::from_secs(2),
        drain_grace: Duration::from_millis(200),
        max_stdout_bytes: 1024 * 1024,
        max_streamed_stdout_bytes:
            host_runtime::model_execution::config::MAX_BACKEND_STREAMED_STDOUT_BYTES,
        max_stderr_bytes: 64 * 1024,
    };
    let backend = pi_backend_with_limits(
        &setup,
        &[
            (TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy()),
            (BEHAVIOR_ENV, "transcript_then_hang"),
        ],
        Vec::new(),
        None,
        limits,
    );
    let started = Instant::now();
    let (terminal, events) = execute(
        &backend,
        request(setup.project.path(), Harness::Pi, "anthropic/m", None),
    );
    assert!(
        started.elapsed() < Duration::from_secs(20),
        "the drain grace, not the run timeout, must end the lingering child ({:?})",
        started.elapsed()
    );
    assert!(
        matches!(terminal, BackendTerminal::Completed { .. }),
        "{terminal:?}"
    );
    assert!(events.iter().any(
        |event| matches!(event, BackendEvent::AssistantText { text, .. } if text == "late exit")
    ));
    assert_leader_already_reaped(read_pid(&setup.out.path().join("leader.pid")));
}

/// Pi auxiliary print-mode events (thinking, retry, queue, tool, compaction, and session-state notifications) must not fail ordinary runs.
fn pi_auxiliary_events_ignored() {
    let mut lines = pi_success_lines("aux answer", "stop");
    lines.insert(
        2,
        serde_json::json!({"type": "thinking_level_changed", "thinkingLevel": "high"}),
    );
    lines.insert(
        3,
        serde_json::json!({"type": "queue_update", "steering": [], "followUp": []}),
    );
    lines.insert(
        4,
        serde_json::json!({"type": "auto_retry_start", "attempt": 1, "maxAttempts": 3, "delayMs": 10, "errorMessage": "overloaded"}),
    );
    lines.insert(
        5,
        serde_json::json!({"type": "auto_retry_end", "success": true, "attempt": 1}),
    );
    lines.insert(6, serde_json::json!({"type": "session_info_changed"}));
    lines.insert(
        7,
        serde_json::json!({"type": "message_update", "message": {"role": "assistant", "content": []}}),
    );
    lines.push(serde_json::json!({"type": "agent_end", "messages": []}));
    let (terminal, events) = run_pi_transcript(&lines);
    assert!(
        matches!(
            terminal,
            BackendTerminal::Completed {
                finish_reason: FinishReason::Completed
            }
        ),
        "{terminal:?}"
    );
    assert!(events.iter().any(
        |event| matches!(event, BackendEvent::AssistantText { text, .. } if text == "aux answer")
    ));
}

fn pi_agent_end_compatibility_terminal() {
    let (terminal, events) = run_pi_transcript(&[
        serde_json::json!({"type": "session", "id": "s", "version": "1", "timestamp": 1, "cwd": "/"}),
        serde_json::json!({"type": "agent_start"}),
        serde_json::json!({"type": "agent_end", "messages": [
            {"role": "user", "content": [{"type": "text", "text": "q"}]},
            {"role": "assistant", "stopReason": "stop", "content": [{"type": "text", "text": "compat answer"}]},
        ]}),
    ]);
    assert!(
        matches!(terminal, BackendTerminal::Completed { .. }),
        "{terminal:?}"
    );
    assert!(events.iter().any(
        |event| matches!(event, BackendEvent::AssistantText { text, .. } if text == "compat answer")
    ));

    // `agent_end` is authoritative when both `agent_end` and `agent-end` occur.
    let mut lines = pi_success_lines("provisional answer", "stop");
    lines.push(serde_json::json!({"type": "agent_end", "messages": [
        {"role": "assistant", "stopReason": "stop", "content": [{"type": "text", "text": "authoritative answer"}]},
    ]}));
    let (terminal, events) = run_pi_transcript(&lines);
    assert!(
        matches!(terminal, BackendTerminal::Completed { .. }),
        "{terminal:?}"
    );
    assert!(events.iter().any(
        |event| matches!(event, BackendEvent::AssistantText { text, .. } if text == "authoritative answer")
    ));
    assert!(!events.iter().any(
        |event| matches!(event, BackendEvent::AssistantText { text, .. } if text == "provisional answer")
    ));
}

/// Co-loaded provider extensions write plain-text banners to Pi's stdout.
fn pi_extension_stdout_noise_skipped() {
    let setup = RunSetup::new();
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"[Worker] Ready\n");
    for line in pi_success_lines("noisy answer", "stop") {
        bytes.extend_from_slice(serde_json::to_string(&line).expect("line").as_bytes());
        bytes.push(b'\n');
    }
    bytes.extend_from_slice(b"provider banner: shutting down\n");
    let path = setup.scratch.path().join("noisy.ndjson");
    fs::write(&path, bytes).expect("transcript");
    let backend = pi_backend(
        &setup,
        &[(TRANSCRIPT_FILE_ENV, &path.to_string_lossy())],
        Vec::new(),
        None,
    );
    let (terminal, events) = execute(
        &backend,
        request(setup.project.path(), Harness::Pi, "anthropic/m", None),
    );
    assert!(
        matches!(terminal, BackendTerminal::Completed { .. }),
        "{terminal:?}"
    );
    assert!(events.iter().any(
        |event| matches!(event, BackendEvent::AssistantText { text, .. } if text == "noisy answer")
    ));

    // A malformed line beginning with `{` is corruption, not noise.
    // noise.
    let setup = RunSetup::new();
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"{broken json\n");
    for line in pi_success_lines("unreached", "stop") {
        bytes.extend_from_slice(serde_json::to_string(&line).expect("line").as_bytes());
        bytes.push(b'\n');
    }
    let path = setup.scratch.path().join("claimed.ndjson");
    fs::write(&path, bytes).expect("transcript");
    let backend = pi_backend(
        &setup,
        &[(TRANSCRIPT_FILE_ENV, &path.to_string_lossy())],
        Vec::new(),
        None,
    );
    let (terminal, _) = execute(
        &backend,
        request(setup.project.path(), Harness::Pi, "anthropic/m", None),
    );
    let error = failed(&terminal);
    assert!(
        error.message.contains("malformed json at line 1"),
        "{:?}",
        error.message
    );
}

/// A credential failure under the subscription alias retries the canonical provider once.
fn pi_alias_credential_failure_retries_canonical_provider() {
    let setup = RunSetup::new();
    let backend = pi_backend(
        &setup,
        &[(BEHAVIOR_ENV, "alias_auth_retry")],
        Vec::new(),
        None,
    );
    let (terminal, events) = execute(
        &backend,
        request(setup.project.path(), Harness::Pi, "openai/m", None),
    );
    assert!(
        matches!(terminal, BackendTerminal::Completed { .. }),
        "{terminal:?}"
    );
    assert!(events.iter().any(
        |event| matches!(event, BackendEvent::AssistantText { text, .. } if text == "canonical answer")
    ));
    let replacement = events
        .iter()
        .position(|event| matches!(event, BackendEvent::AttemptReplaced))
        .unwrap();
    let answer = events.iter().position(|event| matches!(event, BackendEvent::AssistantText { text, .. } if text == "canonical answer")).unwrap();
    assert!(
        replacement < answer,
        "clear the old tally before the replacement answers"
    );
    // The retry's argv contains the canonical reference, not the alias.
    let args = setup.argv();
    assert!(args.iter().any(|arg| arg == "openai/m"), "{args:?}");
    assert!(!args.iter().any(|arg| arg == "openai-codex/m"), "{args:?}");
    assert!(setup.out.path().join("alias-attempted").exists());
}

/// A Google request of either spelling runs once as `google`, its one provider, so its credential failure ends the
/// run.
fn pi_google_credential_failure_runs_once_as_google() {
    for model in ["google/m", "google-antigravity/m"] {
        let setup = RunSetup::new();
        let backend = pi_backend(
            &setup,
            &[(BEHAVIOR_ENV, "alias_auth_retry")],
            Vec::new(),
            None,
        );
        let (terminal, _) = execute(
            &backend,
            request(setup.project.path(), Harness::Pi, model, None),
        );
        assert!(
            matches!(&terminal, BackendTerminal::Failed(error) if error.class == ErrorClass::AuthRequired),
            "{model}: {terminal:?}"
        );
        let args = setup.argv();
        let model_index = args.iter().position(|arg| arg == "--model").expect("model");
        assert_eq!(args[model_index + 1], "google/m", "{model}");
        assert!(setup.out.path().join("alias-attempted").exists(), "{model}");
    }
}

/// `AuthRequired` received during Pi's shutdown gap must trigger the canonical retry.
/// `AuthRequired` must be preserved so the canonical retry runs.
fn pi_lingering_credential_failure_still_retries_canonical_provider() {
    let setup = RunSetup::new();
    // The product makes no retry where the first attempt's record is not removed within the grace, which `quick_limits` has long enough for a slow host.
    let limits = SubprocessLimits {
        run_timeout: Duration::from_secs(30),
        drain_grace: Duration::from_millis(200),
        ..quick_limits()
    };
    let backend = pi_backend_with_limits(
        &setup,
        &[(BEHAVIOR_ENV, "alias_auth_retry_lingering")],
        Vec::new(),
        None,
        limits,
    );
    let started = Instant::now();
    let (terminal, events) = execute(
        &backend,
        request(setup.project.path(), Harness::Pi, "openai/m", None),
    );
    assert!(
        started.elapsed() < Duration::from_secs(20),
        "the failed attempt's drain, not the run timeout, must end it ({:?})",
        started.elapsed()
    );
    assert!(
        matches!(terminal, BackendTerminal::Completed { .. }),
        "the canonical retry must still run and win: {terminal:?}"
    );
    assert!(events.iter().any(
        |event| matches!(event, BackendEvent::AssistantText { text, .. } if text == "canonical answer")
    ));
    assert!(setup.out.path().join("alias-attempted").exists());
}

/// A harness that retries a failed turn keeps its full run budget.
/// An error terminal arms the drain so FINAL errors do not wait for `run_timeout`.
/// A retry announcement revokes the drain arming.
/// A retry that exceeds `drain_grace` is not killed mid-flight.
fn pi_self_retry_revokes_the_drain_arming() {
    let setup = RunSetup::new();
    let grace = Duration::from_millis(200);
    let pause = Duration::from_millis(900);
    let limits = SubprocessLimits {
        run_timeout: Duration::from_secs(30),
        termination_grace: Duration::from_secs(2),
        drain_grace: grace,
        max_stdout_bytes: 1024 * 1024,
        max_streamed_stdout_bytes:
            host_runtime::model_execution::config::MAX_BACKEND_STREAMED_STDOUT_BYTES,
        max_stderr_bytes: 64 * 1024,
    };
    let backend = pi_backend_with_limits(
        &setup,
        &[
            (BEHAVIOR_ENV, "error_then_retry_after_grace"),
            (RETRY_ANNOUNCE_MS_ENV, "50"),
            (RETRY_PAUSE_MS_ENV, "900"),
        ],
        Vec::new(),
        None,
        limits,
    );
    let started = Instant::now();
    let (terminal, events) = execute(
        &backend,
        request(setup.project.path(), Harness::Pi, "anthropic/m", None),
    );
    let elapsed = started.elapsed();
    assert!(
        matches!(terminal, BackendTerminal::Completed { .. }),
        "the retry must not be killed by the revoked drain: {terminal:?}"
    );
    assert!(events.iter().any(
        |event| matches!(event, BackendEvent::AssistantText { text, .. } if text == "retried answer")
    ));
    assert!(
        elapsed >= pause,
        "the run must have waited out the retry pause, not the grace ({elapsed:?})"
    );
    assert!(
        elapsed < Duration::from_secs(20),
        "and it must still end well inside the run budget ({elapsed:?})"
    );
}

/// A completion containing `toolCall` is intermediate, not terminal for this tool-less run.
/// unexecuted tool request must not be published as the answer.
fn pi_tool_requesting_stop_is_not_terminal() {
    let mut lines = vec![
        serde_json::json!({"type": "session", "id": "s", "version": "1", "timestamp": 1, "cwd": "/"}),
        serde_json::json!({"type": "agent_start"}),
        serde_json::json!({"type": "message_end", "message": {"role": "assistant", "stopReason": "stop", "content": [
            {"type": "text", "text": "let me check"},
            {"type": "toolCall", "name": "read_file"},
        ]}}),
    ];
    let terminal_line = serde_json::json!({"type": "message_end", "message": {"role": "assistant", "stopReason": "stop", "content": [{"type": "text", "text": "real answer"}]}});
    lines.push(terminal_line);
    let (terminal, events) = run_pi_transcript(&lines);
    assert!(
        matches!(terminal, BackendTerminal::Completed { .. }),
        "{terminal:?}"
    );
    assert!(events.iter().any(
        |event| matches!(event, BackendEvent::AssistantText { text, .. } if text == "real answer")
    ));
    assert!(!events.iter().any(
        |event| matches!(event, BackendEvent::AssistantText { text, .. } if text == "let me check")
    ));

    // A completion containing only an unexecuted `toolCall` has no terminal answer and fails closed.
    let (terminal, _) = run_pi_transcript(&[
        serde_json::json!({"type": "session", "id": "s", "version": "1", "timestamp": 1, "cwd": "/"}),
        serde_json::json!({"type": "message_end", "message": {"role": "assistant", "stopReason": "stop", "content": [
            {"type": "toolCall", "name": "read_file"},
        ]}}),
    ]);
    let error = failed(&terminal);
    assert!(
        error.message.contains("without a terminal event"),
        "{:?}",
        error.message
    );
}

/// A process that answers after stdin closes before prompt delivery fails rather than accepting the transcript.
fn undelivered_prompt_rejects_clean_transcript() {
    let setup = RunSetup::new();
    let transcript = write_transcript(
        setup.scratch.path(),
        "unread.ndjson",
        &pi_success_lines("answer without a question", "stop"),
    );
    let backend = pi_backend(
        &setup,
        &[
            (TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy()),
            (BEHAVIOR_ENV, "ignore_stdin_print_transcript"),
        ],
        Vec::new(),
        None,
    );
    // The prompt must exceed the pipe buffer so the kernel cannot absorb an unread prompt and count it as delivered.
    let mut request = request(setup.project.path(), Harness::Pi, "anthropic/m", None);
    request.prompt = "p".repeat(1024 * 1024);
    let (terminal, _) = execute(&backend, request);
    let error = failed(&terminal);
    assert!(
        error.message.contains("prompt delivery failed"),
        "{:?}",
        error.message
    );
}

fn cancel_reaps_group_with_sigterm_first() {
    let setup = RunSetup::new();
    let backend = pi_backend(
        &setup,
        &[(BEHAVIOR_ENV, "grandchild_hang")],
        Vec::new(),
        None,
    );
    let cancel = CancellationToken::new();
    let request = request(setup.project.path(), Harness::Pi, "anthropic/m", None);

    let runtime = rt();
    let (sink, _store) = collecting_sink();
    let terminal = runtime.block_on(async {
        // Waiting for `grandchild-ready` before starting `backend.execute` can deadlock.
        let run = tokio::spawn(backend.execute(request, sink, cancel.clone()));
        let waiter = {
            let ready = setup.out.path().join("grandchild-ready");
            tokio::task::spawn_blocking(move || wait_for_file(&ready, Duration::from_secs(10)))
        };
        waiter.await.expect("grandchild readiness");
        cancel.cancel();
        run.await.expect("run task joins")
    });
    assert!(matches!(terminal, BackendTerminal::Failed(_)));
    assert_leader_already_reaped(read_pid(&setup.out.path().join("leader.pid")));
    assert_process_gone(read_pid(&setup.out.path().join("grandchild.pid")));
    // The grandchild observed SIGTERM, so the graceful signal reached the whole group rather than only the direct child.
    wait_for_file(
        &setup.out.path().join("grandchild-sigterm"),
        Duration::from_secs(5),
    );
}

fn sigkill_escalation_when_term_ignored() {
    let setup = RunSetup::new();
    let limits = SubprocessLimits {
        run_timeout: Duration::from_secs(30),
        termination_grace: Duration::from_millis(500),
        drain_grace: Duration::from_millis(200),
        max_stdout_bytes: 1024 * 1024,
        max_streamed_stdout_bytes:
            host_runtime::model_execution::config::MAX_BACKEND_STREAMED_STDOUT_BYTES,
        max_stderr_bytes: 64 * 1024,
    };
    let backend = pi_backend_with_limits(
        &setup,
        &[(BEHAVIOR_ENV, "hang_ignore_term")],
        Vec::new(),
        None,
        limits,
    );
    let cancel = CancellationToken::new();
    let request = request(setup.project.path(), Harness::Pi, "anthropic/m", None);
    let runtime = rt();
    let (sink, _store) = collecting_sink();
    let started = Instant::now();
    let terminal = runtime.block_on(async {
        let run = tokio::spawn(backend.execute(request, sink, cancel.clone()));
        let waiter = {
            let armed = setup.out.path().join("term-armed");
            tokio::task::spawn_blocking(move || wait_for_file(&armed, Duration::from_secs(10)))
        };
        waiter.await.expect("term handler armed");
        cancel.cancel();
        run.await.expect("run task joins")
    });
    assert!(matches!(terminal, BackendTerminal::Failed(_)));
    assert!(
        started.elapsed() < Duration::from_secs(15),
        "escalation must be bounded by the grace period"
    );
    // The leader saw and ignored SIGTERM; only SIGKILL ended it.
    assert!(setup.out.path().join("got-sigterm").exists());
    assert_leader_already_reaped(read_pid(&setup.out.path().join("leader.pid")));
}

fn model_execution_send_request() -> (SendRequest, Vec<u8>) {
    (
        SendRequest {
            prompt: PROMPT_SENTINEL.to_owned(),
            system: None,
            provider: "anthropic".to_owned(),
            model: "m".to_owned(),
            max_output_tokens: 32_000,
        },
        b"frozen-send-bytes".to_vec(),
    )
}

fn parsed_usage_survives_each_replay_limit() {
    let answer = "a".repeat(24 * 1024);
    let usage = serde_json::json!({"input": 12, "output": 7, "cache_read": 4, "cache_write": 0});
    let observation = RunObservation::Observed(Some(TokenUsage::from_wire(&usage).unwrap()));
    let runtime = rt();
    for harness in [Harness::OpenCode, Harness::Pi] {
        let setup = RunSetup::new();
        let lines = match harness {
            Harness::OpenCode => {
                let mut lines = opencode_success_lines(&answer);
                lines[2]["part"]["tokens"] = serde_json::json!({
                    "input": 12, "output": 5, "reasoning": 2, "cache": {"read": 4, "write": 0}
                });
                lines
            }
            Harness::Pi => {
                let mut lines = pi_success_lines(&answer, "stop");
                lines[4]["message"]["usage"] = serde_json::json!({
                    "input": 12, "output": 7, "reasoning": 2, "cacheRead": 4, "cacheWrite": 0
                });
                lines
            }
        };
        let file = write_transcript(setup.scratch.path(), "usage.ndjson", &lines);
        let path = file.to_string_lossy();
        let extra = [(TRANSCRIPT_FILE_ENV, path.as_ref())];
        let backend: Arc<dyn LlmExecutionBackend> = match harness {
            Harness::OpenCode => Arc::new(opencode_backend(&setup, &extra)),
            Harness::Pi => Arc::new(pi_backend(&setup, &extra, Vec::new(), None)),
        };
        let key = SessionKey {
            project_root: setup.project.path().to_path_buf(),
            harness,
            session: "usage-after-parse".to_owned(),
            principal: None,
        };
        for (limits, bound) in [
            (ModelExecutionLimits::default(), None),
            (
                ModelExecutionLimits {
                    max_run_replay_bytes: 12 * 1024,
                    ..ModelExecutionLimits::default()
                },
                Some("replay exceeded the per-run retained cap"),
            ),
            (
                ModelExecutionLimits {
                    max_retained_bytes: 20 * 1024,
                    ..ModelExecutionLimits::default()
                },
                Some("aggregate retained budget is exhausted"),
            ),
        ] {
            let supervisor = Supervisor::with_limits(Arc::clone(&backend), limits);
            runtime.block_on(async {
                let (send, body) = model_execution_send_request();
                let run = supervisor.send(&key, send, &body).unwrap();
                let mut stream = supervisor.subscribe(&key).unwrap();
                let mut replay = Vec::new();
                tokio::time::timeout(Duration::from_secs(30), async {
                    while let Some(frame) = stream.next().await {
                        replay.push(serde_json::from_slice::<serde_json::Value>(&frame).unwrap());
                    }
                })
                .await
                .expect("the replay closes after the terminal");
                let terminal = &replay.last().unwrap()["unit"];
                assert_eq!(terminal["run_id"], run, "{harness:?}, {bound:?}");
                assert_eq!(terminal["usage"], usage, "{harness:?}, {bound:?}");
                let mut text = replay
                    .iter()
                    .filter(|event| event["unit"]["type"] == "assistant_message");
                match bound {
                    Some(message) => {
                        assert_eq!(terminal["type"], "error", "{harness:?}");
                        assert_eq!(terminal["error"]["message"], message, "{harness:?}");
                    }
                    None => {
                        assert_eq!(terminal["type"], "run_finished", "{harness:?}");
                        let unit = text.next().expect("the roomy run publishes the answer");
                        let shown = unit
                            .pointer("/unit/message/content/0/text")
                            .and_then(serde_json::Value::as_str);
                        assert_eq!(shown, Some(answer.as_str()), "{harness:?}");
                    }
                }
                assert!(text.next().is_none(), "{harness:?}, {bound:?}");
                let receipt = supervisor.claim_usage(&key, &run).unwrap();
                assert!(supervisor.claim_usage(&key, &run).is_none());
                supervisor.delete(&key).await.unwrap();
                assert_eq!(
                    receipt.observation(),
                    Some(observation),
                    "{harness:?}, {bound:?}"
                );
            });
        }
    }
}

/// A run that the adapter refuses ahead of its fork let no child go, so its receipt is unsent though the run had
/// started. A child that was let go and answered without a report is a call without one.
fn only_a_child_that_was_let_go_makes_a_run_a_call() {
    let runtime = rt();
    for harness in [Harness::OpenCode, Harness::Pi] {
        for (run_timeout, observation) in [
            (Duration::MAX, RunObservation::Unsent),
            (quick_limits().run_timeout, RunObservation::Observed(None)),
        ] {
            let setup = RunSetup::new();
            let lines = match harness {
                Harness::OpenCode => opencode_success_lines("ok"),
                Harness::Pi => pi_success_lines("ok", "stop"),
            };
            let file = write_transcript(setup.scratch.path(), "plain.ndjson", &lines);
            let path = file.to_string_lossy();
            let extra = [(TRANSCRIPT_FILE_ENV, path.as_ref())];
            let limits = SubprocessLimits {
                run_timeout,
                ..quick_limits()
            };
            let backend: Arc<dyn LlmExecutionBackend> = match harness {
                Harness::OpenCode => Arc::new(opencode_backend_with_limits(&setup, &extra, limits)),
                Harness::Pi => Arc::new(pi_backend_with_limits(
                    &setup,
                    &extra,
                    Vec::new(),
                    None,
                    limits,
                )),
            };
            let key = SessionKey {
                project_root: setup.project.path().to_path_buf(),
                harness,
                session: "let-go".to_owned(),
                principal: None,
            };
            let supervisor = Supervisor::new(backend);
            runtime.block_on(async {
                let (send, body) = model_execution_send_request();
                let run = supervisor.send(&key, send, &body).unwrap();
                let mut stream = supervisor.subscribe(&key).unwrap();
                let mut replay = Vec::new();
                tokio::time::timeout(Duration::from_secs(30), async {
                    while let Some(frame) = stream.next().await {
                        replay.push(serde_json::from_slice::<serde_json::Value>(&frame).unwrap());
                    }
                })
                .await
                .expect("the replay closes after the terminal");
                let sent = observation != RunObservation::Unsent;
                assert_eq!(replay[0]["unit"]["type"], "run_started", "{harness:?}");
                let terminal = &replay.last().unwrap()["unit"];
                assert_eq!(terminal["run_id"], run, "{harness:?}, {sent}");
                let kind = if sent { "run_finished" } else { "error" };
                assert_eq!(terminal["type"], kind, "{harness:?}");
                assert!(terminal.get("usage").is_none(), "{harness:?}, {sent}");
                let executed = setup.out.path().join("argv.json").exists();
                assert_eq!(executed, sent, "{harness:?}");
                let receipt = supervisor.claim_usage(&key, &run).unwrap();
                assert_eq!(receipt.observation(), Some(observation), "{harness:?}");
                supervisor.delete(&key).await.unwrap();
            });
        }
    }
}

fn supervisor_delete_reaps_group() {
    let setup = RunSetup::new();
    let backend = pi_backend(
        &setup,
        &[(BEHAVIOR_ENV, "grandchild_hang")],
        Vec::new(),
        None,
    );
    let supervisor = Supervisor::new(Arc::new(backend));
    let key = SessionKey {
        project_root: setup.project.path().to_path_buf(),
        harness: Harness::Pi,
        session: "delete-session".to_owned(),
        principal: None,
    };
    let runtime = rt();
    runtime.block_on(async {
        let (send, body) = model_execution_send_request();
        supervisor.send(&key, send, &body).expect("send admits");
        let ready = setup.out.path().join("grandchild-ready");
        tokio::task::spawn_blocking(move || wait_for_file(&ready, Duration::from_secs(10)))
            .await
            .expect("grandchild readiness");
        // Delete resolves only after the backend future finishes, which requires the leader to be reaped.
        supervisor.delete(&key).await.expect("delete succeeds");
    });
    assert_leader_already_reaped(read_pid(&setup.out.path().join("leader.pid")));
    assert_process_gone(read_pid(&setup.out.path().join("grandchild.pid")));
}

fn supervisor_shutdown_reaps_group() {
    let setup = RunSetup::new();
    let backend = pi_backend(
        &setup,
        &[(BEHAVIOR_ENV, "grandchild_hang")],
        Vec::new(),
        None,
    );
    let supervisor = Supervisor::new(Arc::new(backend));
    let key = SessionKey {
        project_root: setup.project.path().to_path_buf(),
        harness: Harness::Pi,
        session: "shutdown-session".to_owned(),
        principal: None,
    };
    let runtime = rt();
    runtime.block_on(async {
        let (send, body) = model_execution_send_request();
        supervisor.send(&key, send, &body).expect("send admits");
        let ready = setup.out.path().join("grandchild-ready");
        tokio::task::spawn_blocking(move || wait_for_file(&ready, Duration::from_secs(10)))
            .await
            .expect("grandchild readiness");
        supervisor.shutdown().await;
    });
    assert_leader_already_reaped(read_pid(&setup.out.path().join("leader.pid")));
    assert_process_gone(read_pid(&setup.out.path().join("grandchild.pid")));
}

// ---------------------------------------------------------------------------
// The store creates private files independently of the process umask and exposes cleanup failures.
// ---------------------------------------------------------------------------

fn private_paths_forced_modes_under_umask() {
    for mask in [0o000u32, 0o077] {
        let setup = RunSetup::new();
        let transcript = write_transcript(
            setup.scratch.path(),
            "success.ndjson",
            &pi_success_lines("hi", "stop"),
        );
        // The shared closure store refuses a group- or world-writable root, so the fixture
        // closure is built before the umask under test applies to the run.
        let backend = pi_backend(
            &setup,
            &[(TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy())],
            Vec::new(),
            None,
        );
        let _guard = UmaskGuard::set(mask);
        let request = request(
            setup.project.path(),
            Harness::Pi,
            "anthropic/m",
            Some(SYSTEM_SENTINEL),
        );
        let (terminal, _) = execute(&backend, request);
        assert!(matches!(terminal, BackendTerminal::Completed { .. }));
        let stats = setup.stats();
        assert_eq!(stats["sysprompt_file_mode"], 0o600, "umask {mask:o}");
        assert_eq!(stats["sysprompt_dir_mode"], 0o700, "umask {mask:o}");
        assert_eq!(stats["hook_file_mode"], 0o600, "umask {mask:o}");
        assert_eq!(stats["sysprompt_file_symlink"], false);
        assert_eq!(stats["sysprompt_dir_symlink"], false);
        assert_eq!(stats["hook_file_symlink"], false);
    }
}

/// A retained crash-ownership record makes a completed run fail with a transient error.
fn retained_crash_record_withholds_success() {
    let setup = RunSetup::new();
    let transcript = write_transcript(
        setup.scratch.path(),
        "success.ndjson",
        &pi_success_lines("hi", "stop"),
    );
    let backend = pi_backend(
        &setup,
        &[
            (TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy()),
            (SABOTAGE_RECORD_ENV, "1"),
        ],
        Vec::new(),
        None,
    );
    let request = request(
        setup.project.path(),
        Harness::Pi,
        "anthropic/m",
        Some(SYSTEM_SENTINEL),
    );
    let (terminal, _) = execute(&backend, request);

    // Repair before asserting so a failed assertion cannot leave the shared registry read-only.
    let registry = state_root().path().to_path_buf();
    let _ = fs::set_permissions(&registry, fs::Permissions::from_mode(0o700));
    let leftovers: Vec<PathBuf> = fs::read_dir(&registry)
        .expect("read registry")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.is_file())
        .collect();
    for record in &leftovers {
        let _ = fs::remove_file(record);
    }

    assert_eq!(
        leftovers.len(),
        1,
        "the sabotaged removal must leave exactly one record"
    );
    let error = failed(&terminal);
    assert_eq!(error.class, ErrorClass::Transient);
    assert!(
        error.message.contains("run completed"),
        "{:?}",
        error.message
    );
    assert!(
        error
            .message
            .contains("could not remove its crash-ownership record"),
        "{:?}",
        error.message
    );
    // Cleanup of the private run directory is unaffected, so no prompt residue is reported.
    assert!(
        !error.message.contains("cleanup failed"),
        "{:?}",
        error.message
    );
    assert!(!error.message.contains(SYSTEM_SENTINEL));
}

/// A run cancelled before delivery must not write the prompt: delivery can start a provider request the caller already abandoned.
fn precancelled_run_never_delivers_the_prompt() {
    let setup = RunSetup::new();
    let transcript = write_transcript(
        setup.scratch.path(),
        "success.ndjson",
        &pi_success_lines("hi", "stop"),
    );
    let backend = pi_backend(
        &setup,
        &[(TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy())],
        Vec::new(),
        None,
    );
    // A pre-cancelled token exercises cancellation before adapter setup or registration.
    let cancel = CancellationToken::new();
    cancel.cancel();
    let request = request(
        setup.project.path(),
        Harness::Pi,
        "anthropic/m",
        Some(SYSTEM_SENTINEL),
    );
    let runtime = rt();
    let (sink, _store) = collecting_sink();
    let terminal = runtime.block_on(backend.execute(request, sink, cancel));

    let error = failed(&terminal);
    assert!(error.message.contains("cancelled"), "{:?}", error.message);
    // The fixture writes `stdin.bin` only after reading the prompt to EOF.
    assert!(
        !setup.out.path().join("stdin.bin").exists(),
        "a cancelled run must not deliver the prompt"
    );
}

/// The extension budget is enforced before resolution, so an oversized set opens no descriptors and `send` and the run agree on the subreason.
fn pi_extension_budget_rejects_oversized_descriptors() {
    use host_runtime::model_execution::backend::LlmExecutionBackend;

    let setup = RunSetup::new();
    let closure = fixture_closure(&setup, "pi", &[]);
    let over_budget = host_runtime::model_execution::config::MAX_PI_PROVIDER_EXTENSIONS + 1;
    let backend = PiBackend::with_limits(
        PiRuntimeDescriptor {
            closure,
            interpreter_node: "bin/runtime".to_owned(),
            entrypoint_node: "node_modules/pi/entry.mjs".to_owned(),
            // The cap is checked before resolution, so these names are never opened.
            provider_extension_nodes: (0..over_budget)
                .map(|index| format!("node_modules/provider/{index}.mjs"))
                .collect(),
        },
        setup.snapshot(&[]),
        state_root(),
        None,
        quick_limits(),
    );

    assert_eq!(
        backend.unavailable_reason(Harness::Pi),
        Some("extension_budget_exceeded"),
        "send must reject before admitting a run"
    );

    let request = request(setup.project.path(), Harness::Pi, "anthropic/m", None);
    let runtime = rt();
    let (sink, _store) = collecting_sink();
    let terminal = runtime.block_on(backend.execute(request, sink, CancellationToken::new()));
    let error = failed(&terminal);
    assert!(
        error.message.contains("extension_budget_exceeded"),
        "{:?}",
        error.message
    );
    // No child ran, so the fixture captured nothing.
    assert!(!setup.out.path().join("argv.json").exists());
}

fn private_dir_contract() {
    let dir = PrivateDir::create(&state_root(), "model_execution-test").expect("create");
    let dir_meta = fs::symlink_metadata(dir.path()).expect("dir meta");
    assert!(dir_meta.file_type().is_dir());
    assert!(!dir_meta.file_type().is_symlink());
    assert_eq!(dir_meta.permissions().mode() & 0o7777, 0o700);

    let file = dir
        .write_private("secret.txt", b"secret bytes")
        .expect("write");
    let file_meta = fs::symlink_metadata(&file).expect("file meta");
    assert!(file_meta.file_type().is_file());
    assert!(!file_meta.file_type().is_symlink());
    assert_eq!(file_meta.permissions().mode() & 0o7777, 0o600);
    // A second write to the same name is refused.
    assert!(dir.write_private("secret.txt", b"again").is_err());

    let path = dir.path().to_path_buf();
    dir.cleanup().expect("cleanup succeeds");
    assert!(!path.exists());
}

fn cleanup_failure_never_unqualified_success() {
    // If cleanup fails after a run completes, the result reports both the completed run and the cleanup failure.
    let setup = RunSetup::new();
    let transcript = write_transcript(
        setup.scratch.path(),
        "success.ndjson",
        &pi_success_lines("hi", "stop"),
    );
    let backend = pi_backend(
        &setup,
        &[
            (TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy()),
            (SABOTAGE_ENV, "1"),
        ],
        Vec::new(),
        None,
    );
    let request_success = request(
        setup.project.path(),
        Harness::Pi,
        "anthropic/m",
        Some(SYSTEM_SENTINEL),
    );
    let (terminal, _) = execute(&backend, request_success);
    let error = failed(&terminal);
    assert!(
        error.message.contains("run completed"),
        "{:?}",
        error.message
    );
    assert!(
        error.message.contains("cleanup failed"),
        "{:?}",
        error.message
    );
    assert!(!error.message.contains(SYSTEM_SENTINEL));
    assert!(!error.message.contains(PROMPT_SENTINEL));
    assert!(error.message.len() < 300);
    repair_sabotaged_dir(&setup);

    // The primary classified error remains the result, with cleanup evidence appended.
    let setup = RunSetup::new();
    let transcript = write_transcript(
        setup.scratch.path(),
        "error.ndjson",
        &pi_error_lines("No API key found for provider"),
    );
    let backend = pi_backend(
        &setup,
        &[
            (TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy()),
            (SABOTAGE_ENV, "1"),
        ],
        Vec::new(),
        None,
    );
    let request_failure = request(
        setup.project.path(),
        Harness::Pi,
        "anthropic/m",
        Some(SYSTEM_SENTINEL),
    );
    let (terminal, _) = execute(&backend, request_failure);
    let error = failed(&terminal);
    assert_eq!(error.class, ErrorClass::AuthRequired);
    // Provider text can classify an error as `AuthRequired` but is redacted from the wire message.
    assert!(!error.message.contains("No API key found"));
    assert!(error.message.contains("stopped with reason \"error\""));
    assert!(
        error.message.contains("cleanup failed"),
        "{:?}",
        error.message
    );
    repair_sabotaged_dir(&setup);
}

fn env_snapshot_strips_launch_identity() {
    let snapshot = EnvSnapshot::capture_from(vec![
        (os("EIDNARA_MODULE_ID"), os("evil")),
        (os("EIDNARA_LAUNCH_NONCE"), os("evil")),
        (os("KEEP_ME"), os("value")),
    ])
    .expect("small snapshot within the bound");
    let names: Vec<String> = snapshot
        .vars()
        .iter()
        .map(|(name, _)| name.to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, vec!["KEEP_ME"]);
}

/// The environment snapshot limit includes per-entry allocation and container overhead, so many short variables can exceed it despite low string-byte usage.
fn env_snapshot_admission_charges_per_entry_overhead() {
    let flood: Vec<(OsString, OsString)> = (0..16_384)
        .map(|n| (os(&format!("V{n:05}")), os("x")))
        .collect();
    let string_bytes: usize = flood
        .iter()
        .map(|(name, value)| name.len() + value.len() + 2)
        .sum();
    assert!(
        string_bytes < host_runtime::model_execution::config::MAX_ENV_SNAPSHOT_BYTES,
        "the fixture must be under the ceiling on string bytes alone"
    );
    let error = EnvSnapshot::capture_from(flood).expect_err("per-entry overhead trips the ceiling");
    assert!(
        error.to_string().contains("snapshot ceiling"),
        "the rejection names the limit: {error}"
    );

    let ordinary: Vec<(OsString, OsString)> = (0..100)
        .map(|n| (os(&format!("ORDINARY_VAR_{n}")), os("some value")))
        .collect();
    let snapshot = EnvSnapshot::capture_from(ordinary).expect("a real environment admits");
    assert_eq!(snapshot.vars().len(), 100);
}

fn provider_rows_exclude_ambient_credentials_and_enforce_caps() {
    let snapshot = EnvSnapshot::capture_from(vec![
        (os("ANTHROPIC_API_KEY"), os("anthropic-secret")),
        (os("OPENAI_API_KEY"), os("openai-secret")),
        (os("AWS_ACCESS_KEY_ID"), os("ambient-aws")),
        (os("HTTPS_PROXY"), os("ambient-proxy")),
        (os("PATH"), os("/attacker/bin")),
        (os("LD_PRELOAD"), os("/attacker/lib.so")),
    ])
    .expect("bounded startup source");

    assert_eq!(
        snapshot
            .provider_row("opencode", "anthropic")
            .expect("qualified direct-api row"),
        vec![(os("ANTHROPIC_API_KEY"), os("anthropic-secret"))]
    );
    assert_eq!(
        snapshot
            .provider_row("pi", "openai-codex")
            .expect("Pi alias selects canonical row"),
        vec![(os("OPENAI_API_KEY"), os("openai-secret"))]
    );
    assert_eq!(
        snapshot
            .provider_row("opencode", "custom")
            .expect_err("custom providers are closed")
            .subreason(),
        "provider_unsupported"
    );

    let oversize = EnvSnapshot::capture_from(vec![(
        os("ANTHROPIC_API_KEY"),
        OsString::from("x".repeat(16 * 1024 + 1)),
    )])
    .expect("startup source admission is independent");
    assert_eq!(
        oversize
            .provider_row("opencode", "anthropic")
            .expect_err("individual cap wins")
            .subreason(),
        "credential_value_too_large"
    );

    let key = std::array::from_fn(|index| index as u8);
    let vector = EnvSnapshot::capture_from(vec![(os("ANTHROPIC_API_KEY"), os("secret"))])
        .expect("vector snapshot")
        .source_claim(&key, "opencode", "anthropic", None)
        .expect("fingerprint");
    assert_eq!(
        vector,
        pinned_source_claim("anthropic env"),
        "the shared v4 `anthropic env` vector"
    );
}

fn pinned_source_claim(name: &str) -> String {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/source-claim-vectors.json"
    );
    let vectors: serde_json::Value =
        serde_json::from_slice(&fs::read(path).expect("source-claim vectors"))
            .expect("source-claim vectors JSON");
    vectors["vectors"]
        .as_array()
        .expect("vector list")
        .iter()
        .find(|vector| vector["name"] == name)
        .and_then(|vector| vector["claim"].as_str())
        .expect("named vector claim")
        .to_owned()
}

/// The parser enforces the JSON node limit before building a DOM, so many small values cannot bypass the limit.
/// The capture budget does not limit JSON node count.
/// Commas inside JSON strings do not count toward the structural-node bound.
fn oversized_json_structure_rejected_without_capping_prose() {
    let flood = format!(
        "{{\"type\":\"session\",\"id\":\"s\",\"pad\":[{}]}}",
        vec!["0"; 40_000].join(",")
    );
    let setup = RunSetup::new();
    let path = setup.scratch.path().join("flood.ndjson");
    fs::write(&path, format!("{flood}\n")).expect("transcript");
    let backend = pi_backend(
        &setup,
        &[(TRANSCRIPT_FILE_ENV, &path.to_string_lossy())],
        Vec::new(),
        None,
    );
    let (terminal, _) = execute(
        &backend,
        request(setup.project.path(), Harness::Pi, "anthropic/m", None),
    );
    let error = failed(&terminal);
    assert!(
        error.message.contains("json structure too large at line 1"),
        "a node flood must end as one bounded parse failure: {:?}",
        error.message
    );
    assert!(error.message.len() < 300, "diagnostic is unbounded");

    // Commas inside assistant text must not prevent parsing or publication.
    let prose = "a,".repeat(40_000);
    let (terminal, events) = run_pi_transcript(&pi_success_lines(&prose, "stop"));
    assert!(
        matches!(terminal, BackendTerminal::Completed { .. }),
        "prose commas must not trip the structural bound: {terminal:?}"
    );
    assert!(
        events.iter().any(
            |event| matches!(event, BackendEvent::AssistantText { text, .. } if text == &prose)
        )
    );
}

/// A later retry `message_end` supersedes the failed attempt's terminal decision and text.
/// contradictory transcript.
fn pi_auto_retry_supersedes_the_failed_attempts_terminal() {
    let mut lines = vec![
        serde_json::json!({"type": "session", "id": "s", "version": "1", "timestamp": 1, "cwd": "/"}),
        serde_json::json!({"type": "agent_start"}),
        serde_json::json!({"type": "message_end", "message": {"role": "assistant", "stopReason": "error", "errorMessage": "provider overloaded", "content": [{"type": "text", "text": "PARTIAL-DISCARDED"}]}}),
        serde_json::json!({"type": "auto_retry_start"}),
        serde_json::json!({"type": "auto_retry_end"}),
        serde_json::json!({"type": "message_end", "message": {"role": "assistant", "stopReason": "stop", "content": [{"type": "text", "text": "retried answer"}]}}),
    ];
    let (terminal, events) = run_pi_transcript(&lines);
    assert!(
        matches!(terminal, BackendTerminal::Completed { .. }),
        "the retry's terminal must supersede the failed attempt's: {terminal:?}"
    );
    let texts: Vec<&str> = events
        .iter()
        .filter_map(|event| match event {
            BackendEvent::AssistantText { text, .. } => Some(text.as_str()),
            BackendEvent::HarnessDispatch { .. }
            | BackendEvent::AnsweringModel { .. }
            | BackendEvent::ReportedUsage(_)
            | BackendEvent::AttemptReplaced => None,
        })
        .collect();
    assert_eq!(
        texts,
        vec!["retried answer"],
        "only the winning attempt's text may be published"
    );

    // The authoritative `agent_end` overrides the last provisional `message_end`.
    lines.push(serde_json::json!({"type": "agent_end", "messages": [{"role": "assistant", "stopReason": "error", "errorMessage": "final state failed", "content": []}]}));
    let (terminal, _) = run_pi_transcript(&lines);
    assert!(
        matches!(terminal, BackendTerminal::Failed(_)),
        "agent_end stays authoritative over provisional message_end: {terminal:?}"
    );
}

/// An `auto_retry_start` supersedes a failed `message_end`; without a later terminal, the transcript fails as unterminated.
/// Resurrecting a superseded authentication failure would incorrectly trigger canonical-provider fallback.
fn pi_retry_announcement_without_a_new_terminal_fails_as_missing() {
    for continuation in ["auto_retry_start", "message_start"] {
        let (terminal, events) = run_pi_transcript(&[
            serde_json::json!({"type": "session", "id": "s", "version": "1", "timestamp": 1, "cwd": "/"}),
            serde_json::json!({"type": "agent_start"}),
            serde_json::json!({"type": "message_end", "message": {"role": "assistant", "stopReason": "error", "errorMessage": "authentication failed", "content": [{"type": "text", "text": "STALE"}]}}),
            serde_json::json!({"type": continuation}),
        ]);
        let error = failed(&terminal);
        assert!(
            error.message.contains("without a terminal event"),
            "{continuation}: the superseded failure must not decide the run: {:?}",
            error.message
        );
        assert!(
            !events
                .iter()
                .any(|event| matches!(event, BackendEvent::AssistantText { .. })),
            "{continuation}: a superseded attempt publishes no text"
        );
    }
}

/// A crash bypasses `PrivateDir::cleanup` and `Drop`; startup removes only directories whose recorded owner is provably gone.
fn crash_orphaned_run_dirs_swept_only_for_dead_owners() {
    use host_runtime::model_execution::subprocess::group_registry::sweep_orphaned_run_dirs;

    // The sweep must retain a directory owned by the running process.
    let mine = PrivateDir::create(&state_root(), "model_execution-test-live").expect("create live");
    let mine_path = mine.path().to_path_buf();

    let name = mine_path.file_name().and_then(|name| name.to_str());
    let fields: Vec<_> = name.expect("run dir name").rsplitn(5, '-').collect();
    let [nonce, start, pid, boot, prefix] = fields[..] else {
        panic!("a run directory's name has five fields: {fields:?}");
    };
    let later = start.parse::<u64>().expect("start") + 1;
    // Every build wrote this tag. A reader and a writer that changed it together would sweep an earlier build's live directory as another boot's.
    let boot_id = fs::read_to_string("/proc/sys/kernel/random/boot_id").expect("boot id");
    assert_eq!(boot, &boot_id.trim().replace('-', "")[..16]);
    // Each orphan differs from the live directory in one field: the boot, the owner's start time, or a process id above the kernel's limit, which no process has.
    let orphans = [
        format!("{prefix}-x{}-{pid}-{start}-{nonce}", &boot[1..]),
        format!("{prefix}-{boot}-{pid}-{later}-{nonce}"),
        format!("{prefix}-{boot}-999999999-{start}-{nonce}"),
    ]
    .map(|name| mine_path.with_file_name(name));
    for orphan in &orphans {
        fs::create_dir(orphan).expect("create orphan dir");
        fs::write(orphan.join("prompt.txt"), b"SENSITIVE-PROMPT").expect("seed orphan");
    }
    // Another host of this boot: a child of this test, named by its own process id and the start time its stat line gives.
    let mut other = std::process::Command::new("/bin/sleep")
        .arg("30")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("another owner");
    let other_pid = other.id();
    let other_stat = || {
        let stat = fs::read_to_string(format!("/proc/{other_pid}/stat")).expect("its stat");
        let fields = stat.rsplit_once(')').expect("behind the command").1;
        let mut fields = fields.split_ascii_whitespace().map(str::to_owned);
        // The state is the stat line's third field and the start time its twenty-second.
        let state = fields.next().expect("state");
        (state, fields.nth(18).expect("start time"))
    };
    let (_, other_start) = other_stat();
    let theirs = format!("{prefix}-{boot}-{other_pid}-{other_start}-{nonce}");
    let theirs = mine_path.with_file_name(theirs);
    fs::create_dir(&theirs).expect("create another owner's dir");
    fs::write(theirs.join("prompt.txt"), b"SENSITIVE-PROMPT").expect("seed it");

    assert!(
        sweep_orphaned_run_dirs(&state_root()).expect("sweep completes") >= orphans.len(),
        "a dead owner's run directory must be removed"
    );
    for orphan in &orphans {
        assert!(!orphan.exists(), "{} must be gone", orphan.display());
    }
    assert!(
        mine_path.exists(),
        "a live host's run directory must survive the sweep"
    );
    assert!(
        theirs.join("prompt.txt").exists(),
        "another live host's run directory must survive the sweep"
    );

    // A crashed host can stay a zombie until it is reaped, and it can no longer use its files.
    other.kill().expect("end the other owner");
    let deadline = Instant::now() + Duration::from_secs(5);
    while other_stat() != ("Z".to_owned(), other_start.clone()) {
        assert!(Instant::now() < deadline, "the owner never became a zombie");
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(
        sweep_orphaned_run_dirs(&state_root()).expect("sweep completes") >= 1,
        "a zombie owner's run directory must be removed"
    );
    assert!(!theirs.exists(), "{} must be gone", theirs.display());
    other.wait().expect("reap the other owner");
    assert!(mine_path.exists(), "mine must survive the second sweep");
    mine.cleanup().expect("cleanup");
}

/// A crash between `mkdir` and the mode change can leave this directory under a restrictive umask. One that holds a file still blocks the sweep.
fn the_sweep_removes_an_empty_run_directory_it_cannot_read() {
    use host_runtime::model_execution::subprocess::group_registry::sweep_orphaned_run_dirs;

    // File modes do not bind root, so the case shows nothing there.
    if rustix::process::geteuid().is_root() {
        return;
    }
    let data = tempfile::tempdir().expect("data root");
    let state = StateRoot::resolve(Some(data.path())).expect("state root");
    let root = state.run_root().expect("run root");
    let unreadable = root.join("model_execution-pi-ffffffffffffffff-2-1-000000000000dead");
    let deny = || {
        fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o000)).expect("mode 000");
        let denied = fs::read_dir(&unreadable).expect_err("the directory must deny a read");
        assert_eq!(denied.kind(), std::io::ErrorKind::PermissionDenied);
    };
    fs::create_dir(&unreadable).expect("create orphan dir");
    deny();

    assert_eq!(sweep_orphaned_run_dirs(&state).expect("sweep completes"), 1);
    assert!(!unreadable.exists(), "the orphaned run directory stands");

    fs::create_dir(&unreadable).expect("create orphan dir");
    fs::write(unreadable.join("prompt.txt"), b"KEPT").expect("seed orphan");
    deny();
    let refused = sweep_orphaned_run_dirs(&state).map_err(|err| err.kind());
    fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o700)).expect("mode 700");
    assert_eq!(refused, Err(std::io::ErrorKind::PermissionDenied));
    let kept = fs::read(unreadable.join("prompt.txt")).expect("its file stands");
    assert_eq!(kept, b"KEPT");
}

/// What stays of the sweep: it stops at the first run directory that it cannot remove. Each of two dead runs holds a file that can go, beside a directory that denies writes and holds one that cannot go. The walk goes on behind that refusal inside the run it is in, so that run loses its own file. The other run is not looked at, in whichever order the two are listed. File modes do not bind root, so the case shows nothing there.
fn the_sweep_stops_at_the_first_run_directory_it_cannot_remove() {
    use host_runtime::model_execution::subprocess::group_registry::sweep_orphaned_run_dirs;

    if rustix::process::geteuid().is_root() {
        return;
    }
    let data = tempfile::tempdir().expect("data root");
    let state = StateRoot::resolve(Some(data.path())).expect("state root");
    let root = state.run_root().expect("run root");
    let runs = [ORPHAN.to_owned(), ORPHAN.replace("dead", "beef")].map(|name| root.join(name));
    let set_mode = |mode| {
        for run in &runs {
            fs::set_permissions(run.join("kept"), fs::Permissions::from_mode(mode))
                .expect("a mode");
        }
    };
    for run in &runs {
        make_a_run(run);
        fs::create_dir_all(run.join("kept/below")).expect("a directory in another");
    }
    set_mode(0o500);

    let refused = sweep_orphaned_run_dirs(&state).map_err(|err| err.kind());
    set_mode(0o700);
    assert_eq!(refused, Err(std::io::ErrorKind::PermissionDenied));
    let own_files = runs.iter().filter(|run| run.join("prompt.txt").exists());
    assert_eq!(own_files.count(), 1, "one run was swept as far as it goes");
}

/// Both names end in numbers between hyphens, as a run directory's does, and the second has its five fields.
fn the_sweep_keeps_a_directory_that_is_no_run_directory() {
    use host_runtime::model_execution::subprocess::group_registry::sweep_orphaned_run_dirs;

    let data = tempfile::tempdir().expect("data root");
    let state = StateRoot::resolve(Some(data.path())).expect("state root");
    let foreign = ["backup-2025-12-24", "my-backup-2025-12-24"]
        .map(|name| state.run_root().expect("run root").join(name));
    for dir in &foreign {
        fs::create_dir(dir).expect("create foreign dir");
        fs::write(dir.join("notes.txt"), b"KEPT").expect("seed foreign dir");
    }

    let removed = sweep_orphaned_run_dirs(&state).expect("sweep completes");
    let deleted: Vec<_> = foreign
        .iter()
        .filter(|dir| fs::read(dir.join("notes.txt")).ok().as_deref() != Some(b"KEPT"))
        .map(|dir| dir.display().to_string())
        .collect();
    assert!(
        deleted.is_empty(),
        "the sweep deleted {} (it reported {removed} removed directories)",
        deleted.join(" and ")
    );
    assert_eq!(removed, 0, "the sweep counts no directory it kept");
}

/// The sweep's first call on a dead run's directory removes the directory alone, and the kernel's answer to that call decides the rest: the recursive removal follows only an answer that the entry holds something, the rule of `remove_run_dir`. Here `strace` answers the first call in the kernel's place while the directory stands with its file. `EBUSY` is the answer of a mount point at the name. `ENOENT` is the answer for a name that is gone, and the directory that still stands is then what another entry at that name would be. `EACCES` is a refusal that binds root too. A sweep that goes on to the recursive removal behind one of them deletes the file. With no answer given, the same sweep removes the directory.
///
/// The sweep removes under a descriptor, so its first call is an `unlinkat` on every architecture. The recursive removal calls `unlinkat` too, so the answer is given to the first such call alone, which is the first `unlinkat` of the process. The test needs `strace` on the `PATH`.
fn the_sweep_deletes_nothing_behind_a_first_answer_of_busy_gone_or_denied() {
    let sweep_behind = |answer: Option<&str>| {
        let data = tempfile::tempdir().expect("data root");
        let state = StateRoot::resolve(Some(data.path())).expect("state root");
        let root = state.run_root().expect("run root");
        let orphan = root.join("model_execution-pi-ffffffffffffffff-2-1-000000000000dead");
        fs::create_dir(&orphan).expect("create orphan dir");
        fs::write(orphan.join("prompt.txt"), b"KEPT").expect("seed orphan");
        let this = std::env::current_exe().expect("current exe");
        let mut sweep = match answer {
            None => std::process::Command::new(this),
            Some(errno) => {
                let mut traced = std::process::Command::new("strace");
                traced
                    .args(["-f", "-qq", "-o", "/dev/null", "-e"])
                    .arg("trace=unlinkat")
                    .arg("-e")
                    .arg(format!("inject=unlinkat:error={errno}:when=1"))
                    .arg(this);
                traced
            }
        };
        let output = sweep
            .env(FIXTURE_MODE_ENV, "sweep_run_dirs")
            .env(STATE_ROOT_ENV, data.path())
            .output()
            .expect("the sweep's process starts; under an answer it needs `strace` on the PATH");
        assert!(output.status.success(), "the sweep's process: {output:?}");
        let answered = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        (answered, fs::read(orphan.join("prompt.txt")).ok())
    };

    assert_eq!(sweep_behind(None), ("removed 1".to_owned(), None));
    for (errno, answered) in [
        ("EBUSY", "ResourceBusy"),
        ("ENOENT", "removed 0"),
        ("EACCES", "PermissionDenied"),
    ] {
        assert_eq!(
            sweep_behind(Some(errno)),
            (answered.to_owned(), Some(b"KEPT".to_vec())),
            "the first call answered {errno}"
        );
    }
}

const ORPHAN: &str = "model_execution-pi-ffffffffffffffff-2-1-000000000000dead";

/// Sweeps one dead run's entry that `make` puts in the run root, in a process whose calls on `paths` `strace` answers as `answers` says. The paths of the kernel's own descriptors are matched whole, and a name that a call takes under a descriptor is matched as it is written. Returns the sweep's output and what the entry's file holds behind it. It needs `strace` on the `PATH`.
fn sweep_under_strace(
    make: impl Fn(&Path),
    paths: impl Fn(&Path) -> Vec<PathBuf>,
    answers: &[&str],
) -> (std::process::Output, Option<Vec<u8>>) {
    let file = |orphan: &Path| fs::read(orphan.join("prompt.txt")).ok();
    sweep_under_strace_and(make, paths, answers, file)
}

/// As [`sweep_under_strace`], with what `look` reads of the entry behind the sweep.
fn sweep_under_strace_and<T>(
    make: impl Fn(&Path),
    paths: impl Fn(&Path) -> Vec<PathBuf>,
    answers: &[&str],
    look: impl FnOnce(&Path) -> T,
) -> (std::process::Output, T) {
    let data = tempfile::tempdir().expect("data root");
    let state = StateRoot::resolve(Some(data.path())).expect("state root");
    let orphan = state.run_root().expect("run root").join(ORPHAN);
    make(&orphan);
    let trace = data.path().join("trace");
    let mut strace = std::process::Command::new("strace");
    strace
        .args(["-f", "-qq", "-e", "signal=none", "-o"])
        .arg(&trace);
    for answer in answers {
        strace.arg("-e").arg(format!("inject={answer}"));
    }
    for path in paths(&orphan) {
        strace.arg("-P").arg(path);
    }
    let output = strace
        .arg(std::env::current_exe().expect("current exe"))
        .env(FIXTURE_MODE_ENV, "sweep_run_dirs")
        .env(STATE_ROOT_ENV, data.path())
        .output()
        .expect("the sweep's process starts under `strace`");
    assert!(output.status.success(), "the sweep's process: {output:?}");
    let trace = fs::read_to_string(&trace).expect("the trace");
    for answer in answers {
        let call = answer.split(':').next().expect("the call");
        let given = |line: &str| line.contains(call) && line.contains("INJECTED");
        assert!(trace.lines().any(given), "no {answer} was given: {trace}");
    }
    (output, look(&orphan))
}

fn make_a_run(orphan: &Path) {
    fs::create_dir(orphan).expect("create orphan dir");
    fs::write(orphan.join("prompt.txt"), b"KEPT").expect("seed orphan");
}

fn told(output: &std::process::Output) -> String {
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

/// The `statx` answer, written over the kernel's own, of a kernel before 5.8 for a directory with a device of its own: the mask of the basic fields, fields that the sweep does not read, the device's two numbers, and a mount id that the mask does not vouch for.
fn statx_without_a_mount_id() -> String {
    statx_answer(0x7ff, [u32::MAX; 2], u64::MAX)
}

/// A `statx` answer for `strace` to write over the kernel's own: the mask, fields that the sweep does not read, the device's two numbers and the mount id.
fn statx_answer(mask: u32, device: [u32; 2], mount_id: u64) -> String {
    let mut answer = mask.to_ne_bytes().to_vec();
    answer.resize(0x88, 0);
    answer.extend(device.iter().flat_map(|number| number.to_ne_bytes()));
    answer.extend(mount_id.to_ne_bytes());
    let answer: String = answer.iter().map(|byte| format!("{byte:02x}")).collect();
    format!("statx:poke_exit=@arg5={answer}")
}

/// The sweep cannot tell whether a directory stands on a mount of its own where `statx` is refused, and where it gives no mount id and `/proc` gives none either. It leaves the directory with its file, and its answer is neither the refusal of a mount point nor a removal.
fn the_sweep_leaves_a_run_directory_whose_mount_it_cannot_tell() {
    let run = |orphan: &Path| vec![orphan.to_owned()];
    let run_and_fdinfo = |orphan: &Path| {
        let fdinfo = (3..32).map(|fd| format!("/proc/thread-self/fdinfo/{fd}").into());
        fdinfo.chain([orphan.to_owned()]).collect()
    };
    let without_an_id = statx_without_a_mount_id();
    for (output, file) in [
        sweep_under_strace(make_a_run, run, &["statx:error=ENOSYS"]),
        sweep_under_strace(
            make_a_run,
            run_and_fdinfo,
            &[&without_an_id, "openat:error=ENOENT"],
        ),
    ] {
        assert_eq!(told(&output), "Other");
        let error = String::from_utf8_lossy(&output.stderr);
        let cause = "the mount of a directory cannot be told";
        assert!(error.contains(cause), "{error}");
        assert_eq!(file.as_deref(), Some(&b"KEPT"[..]));
    }
}

/// A btrfs subvolume has a device of its own and its parent's mount id, and nothing is mounted there. The sweep reads the id in `/proc` here, since the answer that `strace` writes over the kernel's has another device and no mount id.
fn the_sweep_removes_a_directory_with_a_device_of_its_own_on_its_parents_mount() {
    let run = |orphan: &Path| vec![orphan.to_owned()];
    let (output, file) = sweep_under_strace(make_a_run, run, &[&statx_without_a_mount_id()]);
    assert_eq!(told(&output), "removed 1");
    assert_eq!(file, None);
}

/// An entry can go, or a mount can take its place, between two calls on its name. A link that is gone behind the first refusal is no removal and no error. A directory in the run that cannot be opened answers as a mount point where it is one. Where it is gone it is no error, and the sweep meets the kernel's answer for the run directory, which still holds it here.
fn the_sweep_answers_as_the_kernel_does_at_a_name_that_changes() {
    let link = |orphan: &Path| {
        std::os::unix::fs::symlink("absent", orphan).expect("a link");
    };
    let (output, _) =
        sweep_under_strace(link, |_| vec![ORPHAN.into()], &["newfstatat:error=ENOENT"]);
    assert_eq!(told(&output), "removed 0");

    let run_with_a_directory = |orphan: &Path| {
        make_a_run(orphan);
        fs::create_dir(orphan.join("below")).expect("a directory in it");
    };
    // The directory that a call finds absent stands here all the same, so a sweep that acted on it once more would remove it, and the run directory with it.
    for absent in ["unlinkat:error=ENOENT:when=1", "openat:error=ENOENT"] {
        let below = |_: &Path| vec!["below".into()];
        let (output, _) = sweep_under_strace(run_with_a_directory, below, &[absent]);
        assert_eq!(told(&output), "DirectoryNotEmpty", "{absent}");
    }
    // The first `unlinkat` of the name takes it for a file, and the kernel answers that one.
    for (errno, answered) in [("EBUSY", "ResourceBusy"), ("ENOENT", "DirectoryNotEmpty")] {
        let (output, _) = sweep_under_strace(
            run_with_a_directory,
            |_| vec!["below".into()],
            &[
                "openat:error=EACCES",
                &format!("unlinkat:error={errno}:when=2"),
            ],
        );
        assert_eq!(told(&output), answered, "{errno}");
    }

    // The first error is the answer: the listing fails behind a directory that could not be opened.
    let run_with_a_full_directory = |orphan: &Path| {
        fs::create_dir_all(orphan.join("below")).expect("a directory in it");
        fs::write(orphan.join("below/file"), b"").expect("its file");
    };
    let (output, _) = sweep_under_strace(
        run_with_a_full_directory,
        |orphan| vec!["below".into(), orphan.to_owned()],
        &["openat:error=EACCES", "getdents64:error=EIO:when=2"],
    );
    assert_eq!(told(&output), "PermissionDenied");
    // A listing that fails alone is an answer too: what it gave is gone, and what it did not give is not known.
    let run = |orphan: &Path| vec![orphan.to_owned()];
    let (output, _) = sweep_under_strace(make_a_run, run, &["getdents64:error=EIO:when=2"]);
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains("os error 5"), "{error}");
}

/// The files that stand below `dir`, by their paths under it, in order.
fn files_below(dir: &Path) -> Vec<String> {
    let mut files = Vec::new();
    let mut dirs = vec![dir.to_owned()];
    while let Some(next) = dirs.pop() {
        for entry in fs::read_dir(&next).into_iter().flatten() {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                dirs.push(path);
            } else {
                let below = path.strip_prefix(dir).expect("a path below it");
                files.push(below.display().to_string());
            }
        }
    }
    files.sort();
    files
}

/// No mount can be made on every host that runs this, so `strace` writes the `statx` answer of a mount point over the kernel's for two directories of a dead run: a mount id that no mount of the host has, which the mask vouches for. One row gives them a device of their own, as a `tmpfs` has, and the other the device of the run directory, as a bind mount of its file system has, which a walk that compares devices alone goes below. Each of the two stands beside a file of the run in a directory of its own, so a walk that ends at the first mount leaves one of these files in any order of the listing. The sweep removes nothing below the two, removes the run's files beside them, and answers the kernel's error for a mount point.
fn the_sweep_removes_nothing_below_a_directory_on_another_mount() {
    use std::os::unix::fs::MetadataExt;

    let run_around_two_mounts = |orphan: &Path| {
        for dir in ["a", "b"].map(|dir| orphan.join(dir)) {
            fs::create_dir_all(dir.join("mounted")).expect("a directory in the run");
            fs::write(dir.join("prompt.txt"), b"a dead run's").expect("the run's file");
            fs::write(dir.join("mounted/kept.txt"), b"another's").expect("a file below");
        }
    };
    let mounted = |orphan: &Path| vec![orphan.join("a/mounted"), orphan.join("b/mounted")];
    let own = fs::metadata(std::env::temp_dir())
        .expect("the directory of the data roots")
        .dev();
    let rows = [
        ("a device of its own", [u32::MAX; 2]),
        (
            "the run directory's device",
            [rustix::fs::major(own), rustix::fs::minor(own)],
        ),
    ];
    for (row, device) in rows {
        // The mask of the basic fields with the bit of the mount id.
        let on_another_mount = statx_answer(0x17ff, device, u64::MAX);
        let (output, left) = sweep_under_strace_and(
            run_around_two_mounts,
            mounted,
            &[&on_another_mount],
            files_below,
        );
        assert_eq!(told(&output), "ResourceBusy", "{row}");
        assert_eq!(left, ["a/mounted/kept.txt", "b/mounted/kept.txt"], "{row}");
    }

    // The first refusal is the answer. A directory that cannot be opened stands with its file beside a mount point, and neither goes, so the listing behind the sweep is the one the walk read and says which of the two it met first.
    let refused_beside_a_mount = |orphan: &Path| {
        fs::create_dir_all(orphan.join("mounted")).expect("a directory in the run");
        make_a_run(&orphan.join("refused"));
    };
    let first_listed = |orphan: &Path| {
        let first = fs::read_dir(orphan).expect("the run stands").next();
        first.expect("an entry").expect("its name").file_name()
    };
    let (output, first) = sweep_under_strace_and(
        refused_beside_a_mount,
        |orphan| vec!["refused".into(), orphan.join("mounted")],
        &[
            &statx_answer(0x17ff, [u32::MAX; 2], u64::MAX),
            "openat:error=EACCES",
        ],
        first_listed,
    );
    let first_refusal = if first == "mounted" {
        "ResourceBusy"
    } else {
        "PermissionDenied"
    };
    assert_eq!(told(&output), first_refusal, "{first:?} is listed first");
}

/// Runs this binary's fixture `mode` on the data root `data` under `strace`, which stops the process behind its `when`th `openat`, the loader's among them. `change` runs while the process is stopped, and the process then goes on to its end, whatever its end is. Returns its output, or `None` where it ended ahead of that many opens with nothing changed. It needs `strace` on the `PATH`.
fn fixture_stopped_behind_an_open(
    mode: &str,
    data: &Path,
    when: usize,
    change: impl FnOnce(),
) -> Option<std::process::Output> {
    use std::os::unix::process::CommandExt;

    let trace = data.join("trace");
    let mut strace = std::process::Command::new("strace")
        .args(["-f", "-qq", "-e", "trace=openat", "-e"])
        .arg(format!("inject=openat:signal=SIGSTOP:when={when}"))
        .arg("-o")
        .arg(&trace)
        .arg(std::env::current_exe().expect("current exe"))
        .env(FIXTURE_MODE_ENV, mode)
        .env(STATE_ROOT_ENV, data)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .process_group(0)
        .spawn()
        .expect("the fixture's process starts under `strace`");
    // `strace` writes this line once the process has stopped, with the process id in front.
    let stopped = |trace: &str| {
        let line = trace
            .lines()
            .find(|line| line.ends_with("--- stopped by SIGSTOP ---"))?;
        let pid = line.split(' ').next()?.parse().ok()?;
        rustix::process::Pid::from_raw(pid)
    };
    let bound = Instant::now() + Duration::from_secs(60);
    let stopped = loop {
        if let Some(pid) = stopped(&fs::read_to_string(&trace).unwrap_or_default()) {
            break Some(pid);
        }
        if strace.try_wait().expect("the state of `strace`").is_some() {
            break None;
        }
        if Instant::now() >= bound {
            // `strace` and the fixture are a process group of their own, and `SIGKILL` ends a stopped process too, so neither outlives the test.
            let group = i32::try_from(strace.id()).expect("pid fits");
            let group = rustix::process::Pid::from_raw(group).expect("a process id");
            let _ = rustix::process::kill_process_group(group, rustix::process::Signal::KILL);
            let _ = strace.wait();
            panic!("the process neither stops nor ends");
        }
        std::thread::sleep(Duration::from_millis(1));
    };
    if let Some(pid) = stopped {
        // A change that fails still lets the process go on, so no stopped process outlives the test.
        let changed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(change));
        rustix::process::kill_process(pid, rustix::process::Signal::CONT).expect("it goes on");
        if let Err(panic) = changed {
            std::panic::resume_unwind(panic);
        }
    }
    let output = strace.wait_with_output().expect("the process ends");
    // With nothing changed the fixture has no reason to fail, so a failure is not the end of its opens.
    let whole = stopped.is_some() || output.status.success();
    assert!(whole, "the fixture's process: {output:?}");
    stopped.map(|_| output)
}

/// A start's sweep in a process of its own, `mode` of the fixture, is stopped behind each of its opens in turn. While it is stopped, the directory that `dir_of` names is moved aside, with the entry `entries[0]` that `put` made in it, and its path is taken by another private directory with the entry `entries[1]`, and in a second pass by such a directory that others can write, which the validation refuses.
///
/// Wherever the path changes, a sweep that lists and removes through one descriptor prints `answer` and removes the entry of exactly one of the two directories, the one it listed. A sweep that lists in one of them and removes in the other finds no entry of that name there and removes neither, whatever it prints. In the second pass a sweep that works under the descriptor its validation opened never lists the directory in place: it fails at its validation and prints no `answer`, or it has opened the directory moved aside, so the entry in place stands in every round. A sweep that opens the path once more behind its validation removes that entry in some round.
///
/// Both outcomes come about in each pass, the first of them where the path changes ahead of the sweep's open.
fn sweep_as_the_path_changes(
    mode: &str,
    answer: &str,
    dir_of: impl Fn(&StateRoot) -> PathBuf,
    entries: [&str; 2],
    put: impl Fn(&Path),
) {
    for refused in [false, true] {
        let mut outcomes = BTreeSet::new();
        for when in 1.. {
            let data = tempfile::tempdir().expect("data root");
            let state = StateRoot::resolve(Some(data.path())).expect("state root");
            let dir = dir_of(&state);
            let aside = dir.with_file_name("aside");
            put(&dir.join(entries[0]));
            let change = || {
                fs::rename(&dir, &aside).expect("moved aside");
                fs::create_dir(&dir).expect("another directory");
                let mode = if refused { 0o777 } else { 0o700 };
                fs::set_permissions(&dir, fs::Permissions::from_mode(mode)).expect("its mode");
                put(&dir.join(entries[1]));
            };
            let Some(output) = fixture_stopped_behind_an_open(mode, data.path(), when, change)
            else {
                break;
            };
            let [aside, in_place] = [aside.join(entries[0]), dir.join(entries[1])]
                .map(|entry| entry.symlink_metadata().is_ok());
            let answered = told(&output) == answer;
            let whole = if refused {
                in_place && answered != aside
            } else {
                answered && aside != in_place
            };
            assert!(
                whole,
                "behind open {when}, with a directory in place that the validation refuses: {refused}: the entry moved aside stands: {aside}, the one in place: {in_place}, and the sweep's process: {output:?}"
            );
            outcomes.insert(aside);
        }
        let both = outcomes.len() == 2;
        assert!(both, "one outcome never came about, refused: {refused}");
    }
}

/// SW2 at the sweep itself: `runs/` is listed and emptied through the one descriptor that its validation opened, at whichever of the process's opens another directory takes its path. The names of the two dead runs differ, so a removal that goes to the directory that was not listed removes nothing.
fn the_sweep_removes_in_the_directory_it_listed_wherever_the_path_changes() {
    let another = ORPHAN.replace("dead", "beef");
    sweep_as_the_path_changes(
        "sweep_run_dirs",
        "removed 1",
        |state| state.run_root().expect("run root"),
        [ORPHAN, &another],
        make_a_run,
    );
}

/// SW4 at the sweep itself: a record is read and retired under the descriptor that listed it, which the registry's validation opened, at whichever of the process's opens another directory takes the registry's path. Each record is a whole one of another boot, which the sweep retires and sends no signal for, and the two names differ.
fn the_sweep_retires_in_the_registry_it_listed_wherever_the_path_changes() {
    let body = format!("v4\nanother boot\n9 7\n9 5\n3\n{:032x}\n", 1);
    let record = format!("{body}{:x}\n", Sha256::digest(body.as_bytes()));
    sweep_as_the_path_changes(
        "sweep_groups",
        "killed 0",
        |state| state.path().to_owned(),
        ["9-0000000000000001", "9-0000000000000002"],
        |path| fs::write(path, &record).expect("a record"),
    );
}

/// An unresolvable closure node makes the harness unavailable before admission, and a run that reaches the adapter anyway fails with the same subreason without writing a private directory.
fn incomplete_closure_reports_unavailable_without_run_state() {
    let setup = RunSetup::new();
    let opencode = OpenCodeBackend::with_limits(
        OpenCodeRuntime {
            closure: fixture_closure(&setup, "opencode", &[]),
            executable_node: "bin/missing".to_owned(),
        },
        setup.snapshot(&[]),
        state_root(),
        quick_limits(),
    );
    assert_eq!(
        opencode.unavailable_reason(Harness::OpenCode),
        Some("closure_incomplete")
    );
    assert_eq!(opencode.unavailable_reason(Harness::Pi), None);

    let pi = PiBackend::with_limits(
        PiRuntimeDescriptor {
            closure: fixture_closure(&setup, "pi", &[]),
            interpreter_node: "bin/runtime".to_owned(),
            entrypoint_node: "node_modules/pi/missing.mjs".to_owned(),
            provider_extension_nodes: Vec::new(),
        },
        setup.snapshot(&[]),
        state_root(),
        None,
        quick_limits(),
    );
    assert_eq!(
        pi.unavailable_reason(Harness::Pi),
        Some("closure_incomplete")
    );
    assert_eq!(pi.unavailable_reason(Harness::OpenCode), None);

    let run_root = state_root().run_root().expect("run root");
    let private_dirs = || {
        fs::read_dir(&run_root)
            .expect("run root listing")
            .filter_map(Result::ok)
            .filter(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("model_execution-pi-")
            })
            .count()
    };
    let before = private_dirs();
    let (terminal, events) = execute(
        &pi,
        request(
            setup.project.path(),
            Harness::Pi,
            "anthropic/claude",
            Some(SYSTEM_SENTINEL),
        ),
    );
    let error = failed(&terminal);
    assert_eq!(error.class, ErrorClass::Permanent);
    assert!(
        error
            .message
            .contains("harness_unavailable: closure_incomplete"),
        "{}",
        error.message
    );
    assert!(
        !error.message.contains(SYSTEM_SENTINEL),
        "diagnostics must not echo the system prompt"
    );
    assert_eq!(
        events,
        vec![BackendEvent::HarnessDispatch {
            harness: Harness::Pi
        }],
        "dispatch is the only event before the closure check"
    );
    assert_eq!(
        private_dirs(),
        before,
        "an unavailable harness must not write the system prompt to disk"
    );
}

fn merge_cleanup_contract() {
    let completed = BackendTerminal::Completed {
        finish_reason: FinishReason::Completed,
    };
    assert_eq!(merge_cleanup(completed.clone(), Ok(())), completed);
    let failure = CleanupFailure {
        kind: std::io::ErrorKind::PermissionDenied,
    };
    let merged = merge_cleanup(completed, Err(failure));
    let error = failed(&merged);
    assert_eq!(error.class, ErrorClass::Transient);
    assert!(error.message.contains("run completed (completed)"));
    assert!(error.message.contains("cleanup failed"));
}

/// The crash sweep kills a recorded group only when its host is dead and its leader matches the recorded process; it never sweeps a group recorded by a live host.
fn group_registry_sweep_kills_only_dead_owner_groups() {
    use std::os::unix::process::CommandExt;

    use host_runtime::model_execution::subprocess::group_registry::{
        GROUP_NONCE_ENV, GroupRecord, new_group_nonce, sweep_orphaned_groups,
    };

    let spawn_leader = || {
        let mut cmd = std::process::Command::new("/bin/sleep");
        cmd.arg("30");
        cmd.process_group(0);
        cmd.spawn().expect("spawn sleep leader")
    };
    fn wait_sigkilled(child: &mut std::process::Child, what: &str) {
        use std::os::unix::process::ExitStatusExt;
        let deadline = Instant::now() + Duration::from_secs(5);
        let status = loop {
            if let Some(status) = child.try_wait().expect("wait child") {
                break status;
            }
            assert!(Instant::now() < deadline, "{what} survived the sweep");
            std::thread::sleep(Duration::from_millis(20));
        };
        assert_eq!(status.signal(), Some(9), "{what} must die by SIGKILL");
    }

    // The fixture exits without cleanup, emulating a crashed host.
    let mut orphan = spawn_leader();
    let status = std::process::Command::new(std::env::current_exe().expect("current exe"))
        .env(FIXTURE_MODE_ENV, "record_group")
        .env(STATE_ROOT_ENV, state_root_data_dir())
        .env(GROUP_PID_ENV, orphan.id().to_string())
        .status()
        .expect("run record_group fixture");
    assert!(status.success(), "fixture host failed: {status:?}");

    let mut survivor = spawn_leader();
    let survivor_record = GroupRecord::record(
        &state_root(),
        i32::try_from(survivor.id()).expect("pid fits"),
        &new_group_nonce().expect("nonce"),
    )
    .expect("record");

    assert!(
        sweep_orphaned_groups(&state_root()).expect("sweep completes") >= 1,
        "sweep must kill at least the orphaned group"
    );
    wait_sigkilled(&mut orphan, "the orphan leader");

    assert!(
        survivor.try_wait().expect("poll survivor").is_none(),
        "the sweep must not touch a live host's group"
    );

    survivor_record.remove().expect("remove survivor record");
    let _ = survivor.kill();
    let _ = survivor.wait();

    // A zombie recording host has exited but remains unreaped.
    // A crashed host can remain a zombie until the system reaps it.
    // The sweep treats a zombie recording host as dead.
    let mut zombie_orphan = spawn_leader();
    let mut recorder = std::process::Command::new(std::env::current_exe().expect("current exe"))
        .env(FIXTURE_MODE_ENV, "record_group")
        .env(STATE_ROOT_ENV, state_root_data_dir())
        .env(GROUP_PID_ENV, zombie_orphan.id().to_string())
        .spawn()
        .expect("spawn record_group fixture");
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let state = fs::read_to_string(format!("/proc/{}/stat", recorder.id()))
            .ok()
            .and_then(|stat| {
                stat.rsplit_once(')')
                    .and_then(|(_, rest)| rest.split_ascii_whitespace().next().map(str::to_owned))
            });
        if state.as_deref() == Some("Z") {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "recorder never became a zombie: {state:?}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(
        sweep_orphaned_groups(&state_root()).expect("sweep completes") >= 1,
        "a zombie owner must count as dead"
    );
    wait_sigkilled(&mut zombie_orphan, "the zombie-owned leader");
    let _ = recorder.wait();

    // Killing a group leader can leave group members running.
    // The leaderless sweep proves descent through the inherited group nonce, exactly as a real
    // harness child inherits it from `subprocess::run`.
    let leaderless_nonce = new_group_nonce().expect("nonce");
    let mut leader = std::process::Command::new("/bin/sh");
    leader.args(["-c", "sleep 30 & echo $!; sleep 2"]);
    leader.env(GROUP_NONCE_ENV, &leaderless_nonce);
    leader.process_group(0);
    leader.stdout(std::process::Stdio::piped());
    let mut leader = leader.spawn().expect("spawn leaderless-group shell");
    let grandchild: i32 = {
        let mut line = String::new();
        BufReader::new(leader.stdout.take().expect("piped stdout"))
            .read_line(&mut line)
            .expect("read grandchild pid");
        line.trim().parse().expect("grandchild pid")
    };
    let status = std::process::Command::new(std::env::current_exe().expect("current exe"))
        .env(FIXTURE_MODE_ENV, "record_group")
        .env(STATE_ROOT_ENV, state_root_data_dir())
        .env(GROUP_PID_ENV, leader.id().to_string())
        .env(GROUP_NONCE_FIXTURE_ENV, &leaderless_nonce)
        .status()
        .expect("run record_group fixture");
    assert!(status.success(), "fixture host failed: {status:?}");
    let leader_exit = leader.wait().expect("leader exits on its own");
    assert!(leader_exit.success(), "shell leader must exit cleanly");

    assert!(
        sweep_orphaned_groups(&state_root()).expect("sweep completes") >= 1,
        "sweep must kill the leaderless group"
    );

    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let state = fs::read_to_string(format!("/proc/{grandchild}/stat"))
            .ok()
            .and_then(|stat| {
                stat.rsplit_once(')')
                    .and_then(|(_, rest)| rest.split_ascii_whitespace().next().map(str::to_owned))
            });
        match state.as_deref() {
            None | Some("Z") => break,
            Some(_) => {}
        }
        assert!(
            Instant::now() < deadline,
            "leaderless grandchild survived the sweep"
        );
        std::thread::sleep(Duration::from_millis(20));
    }

    // A leaderless group whose members lack the recorded nonce is neither provably this run's
    // nor provably a stranger's: it models both an unrelated same-session group that recycled
    // the numeric pgid and a descendant launched with a scrubbed environment. The sweep must
    // neither signal it nor retire its record; it fails closed until the ambiguity clears.
    let mut stranger = std::process::Command::new("/bin/sh");
    stranger.args(["-c", "sleep 30 & echo $!; sleep 2"]);
    stranger.process_group(0);
    stranger.stdout(std::process::Stdio::piped());
    let mut stranger = stranger
        .spawn()
        .expect("spawn unrelated leaderless-group shell");
    let stranger_child: i32 = {
        let mut line = String::new();
        BufReader::new(stranger.stdout.take().expect("piped stdout"))
            .read_line(&mut line)
            .expect("read stranger child pid");
        line.trim().parse().expect("stranger child pid")
    };
    let status = std::process::Command::new(std::env::current_exe().expect("current exe"))
        .env(FIXTURE_MODE_ENV, "record_group")
        .env(STATE_ROOT_ENV, state_root_data_dir())
        .env(GROUP_PID_ENV, stranger.id().to_string())
        .env(GROUP_NONCE_FIXTURE_ENV, new_group_nonce().expect("nonce"))
        .status()
        .expect("run record_group fixture");
    assert!(status.success(), "fixture host failed: {status:?}");
    assert!(
        stranger.wait().expect("stranger exits").success(),
        "stranger shell must exit cleanly"
    );
    let stranger_record = fs::read_dir(state_root().path())
        .expect("read registry")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .find(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with(&format!("{}-", stranger.id())))
        })
        .expect("stranger record exists");
    assert!(
        sweep_orphaned_groups(&state_root()).is_err(),
        "an unattributable leaderless member must fail the sweep closed"
    );
    assert!(
        stranger_record.exists(),
        "the sweep must retain the record while attribution is indeterminate"
    );
    let alive = fs::read_to_string(format!("/proc/{stranger_child}/stat"))
        .ok()
        .and_then(|stat| {
            stat.rsplit_once(')')
                .and_then(|(_, rest)| rest.split_ascii_whitespace().next().map(str::to_owned))
        })
        .is_some_and(|state| state != "Z");
    assert!(
        alive,
        "the sweep must not signal a leaderless group whose members lack the recorded nonce"
    );
    // Once the ambiguous member is gone the group is provably empty and the record retires.
    let _ = rustix::process::kill_process(
        rustix::process::Pid::from_raw(stranger_child).expect("pid"),
        rustix::process::Signal::KILL,
    );
    let deadline = Instant::now() + Duration::from_secs(5);
    while fs::read_to_string(format!("/proc/{stranger_child}/stat"))
        .ok()
        .and_then(|stat| {
            stat.rsplit_once(')')
                .and_then(|(_, rest)| rest.split_ascii_whitespace().next().map(str::to_owned))
        })
        .is_some_and(|state| state != "Z")
    {
        assert!(Instant::now() < deadline, "stranger child did not die");
        std::thread::sleep(Duration::from_millis(20));
    }
    sweep_orphaned_groups(&state_root()).expect("sweep completes once the group is empty");
    assert!(
        !stranger_record.exists(),
        "an empty leaderless group's record retires"
    );
}

/// A successor daemon reads retained records with a fresh descriptor, so the published mode must stay `0600` under any umask.
fn group_record_mode_forced_under_umask() {
    use host_runtime::model_execution::subprocess::group_registry::{GroupRecord, new_group_nonce};

    for mask in [0o077u32, 0o777] {
        let _guard = UmaskGuard::set(mask);
        let own_pid = i32::try_from(std::process::id()).expect("pid fits");
        let record =
            GroupRecord::record(&state_root(), own_pid, &new_group_nonce().expect("nonce"))
                .expect("record own group");
        let registry = state_root();
        let prefix = format!("{own_pid}-");
        let record_path = fs::read_dir(registry.path())
            .expect("read registry")
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .find(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with(&prefix))
            })
            .expect("published record exists");
        let mode = fs::symlink_metadata(&record_path)
            .expect("record metadata")
            .permissions()
            .mode()
            & 0o7777;
        assert_eq!(mode, 0o600, "record mode under umask {mask:o}");
        let body = fs::read_to_string(&record_path).expect("record readable");
        assert!(body.starts_with("v4\n"), "record is complete when visible");
        record.remove().expect("remove record");
    }
}

/// A transaction's scratch HOME holds the SSO token cache, so its directories stay `0700` and its token `0600` under a umask that clears every bit.
/// The cases of this binary run one at a time, so the mask reaches this case's files alone.
#[cfg(feature = "test-support")]
fn aws_scratch_home_modes_forced_under_umask() {
    use host_runtime::model_execution::aws_transaction::prepare_sso_scratch_home;

    let rt = rt();
    let home = rt
        .block_on(PrivateDir::create_async(state_root(), "aws-helper"))
        .expect("scratch home");
    let prepared = {
        let _guard = UmaskGuard::set(0o777);
        rt.block_on(prepare_sso_scratch_home(&home))
    };
    prepared.expect("an owner-bit-clearing umask still prepares the scratch HOME");
    let mode = |path: &Path| {
        fs::metadata(path)
            .expect("scratch home entry")
            .permissions()
            .mode()
            & 0o7777
    };
    let mut path = home.path().to_path_buf();
    for part in [".aws", "sso", "cache"] {
        path.push(part);
        assert_eq!(mode(&path), 0o700, "{part}");
    }
    assert_eq!(mode(&path.join("token.json")), 0o600);
    home.cleanup().expect("scratch home cleanup");
}

/// Hosts sharing one state root sweep concurrently with each other's record writes, so the sweep
/// must spare a dot-prefixed temp another host may still be publishing and remove only aged ones.
fn sweep_spares_young_record_temps() {
    use host_runtime::model_execution::subprocess::group_registry::sweep_orphaned_groups;

    let registry = state_root();
    let fresh = registry.path().join(".fresh-record.tmp");
    let stale = registry.path().join(".stale-record.tmp");
    fs::write(&fresh, b"partial").expect("write fresh temp");
    fs::write(&stale, b"partial").expect("write stale temp");
    let aged = std::time::SystemTime::now() - Duration::from_secs(20 * 60);
    fs::File::options()
        .write(true)
        .open(&stale)
        .expect("open stale temp")
        .set_modified(aged)
        .expect("age stale temp");

    sweep_orphaned_groups(&registry).expect("sweep completes");

    assert!(
        fresh.exists(),
        "a young temp may be another host's in-flight record write and must survive the sweep"
    );
    assert!(
        !stale.exists(),
        "an aged temp is a crashed write's leftover and must be removed"
    );
    fs::remove_file(&fresh).expect("clean up fresh temp");
}

/// A temp that is one nanosecond short of its ten minutes at the end of the second it is dated in is young while that second lasts, and the sweep spares it. A sweep that takes the temp's age from its whole second removes it in every round. Where the second ended over the sweep, the temp may be old, and the round shows nothing.
fn the_sweep_spares_a_record_temp_until_its_ten_minutes_end() {
    use host_runtime::model_execution::subprocess::group_registry::sweep_orphaned_groups;

    let data = tempfile::tempdir().expect("data root");
    let registry = StateRoot::resolve(Some(data.path())).expect("state root");
    let nearly_stale = registry.path().join(".nearly-stale-record.tmp");
    let second = || {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        now.expect("a clock behind 1970").as_secs()
    };
    loop {
        let dated = second();
        let modified = Duration::new(dated - 10 * 60, 999_999_999);
        let temp = fs::File::create(&nearly_stale).expect("write the temp");
        temp.set_modified(std::time::UNIX_EPOCH + modified)
            .expect("age the temp");
        sweep_orphaned_groups(&registry).expect("sweep completes");
        if second() == dated {
            break;
        }
    }
    assert!(
        nearly_stale.exists(),
        "a temp went ahead of its ten minutes"
    );
}

/// A refresh that answers each call with the next scripted outcome: a row living that many
/// seconds past now, or a failure.
struct ScriptedSource {
    outcomes: Mutex<std::collections::VecDeque<Result<u64, TransactionFailure>>>,
    calls: std::sync::atomic::AtomicUsize,
    controls: Mutex<String>,
    /// The owner clock's wall offset, so rows expire on the owner's shifted wall.
    wall_offset: Arc<std::sync::atomic::AtomicU64>,
}

impl ScriptedSource {
    /// The fixture controls ride in the row's secret, the one value the child receives.
    fn steer(&self, setup: &RunSetup, extra: &[(&str, &str)]) {
        let base = setup.base_vars();
        let mut vars: BTreeMap<&str, &str> =
            base.iter().map(|(n, v)| (n.as_str(), v.as_str())).collect();
        vars.extend(extra.iter().copied());
        *self.controls.lock().expect("controls") = serde_json::to_string(&serde_json::json!({
            "credential": CREDENTIAL_SENTINEL,
            "vars": vars,
        }))
        .expect("fixture controls serialize");
    }
}

fn admitted_identity() -> GraphIdentity {
    GraphIdentity {
        profile: "dev".into(),
        region: "us-west-2".into(),
        roles: Vec::new(),
        root: RootIdentity::Sso {
            profile: "dev".into(),
            session_name: "corp".into(),
            start_url: "https://example.awsapps.com/start".into(),
            sso_region: "us-east-1".into(),
            account_id: "111111111111".into(),
            role_name: "Dev".into(),
        },
    }
}

struct Scripted(Arc<ScriptedSource>);

impl Refresh for Scripted {
    fn refresh(&self, _request: RefreshRequest, _cancel: CancellationToken) -> RefreshFuture {
        let script = &self.0;
        let call = script
            .calls
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let next = script
            .outcomes
            .lock()
            .expect("script")
            .pop_front()
            .expect("scripted outcome");
        let controls = script.controls.lock().expect("controls").clone();
        let offset = script.wall_offset.load(std::sync::atomic::Ordering::SeqCst);
        Box::pin(async move {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("wall clock")
                .as_secs()
                + offset;
            let (row, failure) = match next {
                Ok(lifetime) => (
                    Some(CredentialRow {
                        access_key_id: format!("ASIAROW{call}"),
                        secret_access_key: zeroize::Zeroizing::new(controls),
                        session_token: zeroize::Zeroizing::new(format!("session-{call}")),
                        expires_at_unix_seconds: now + lifetime,
                    }),
                    None,
                ),
                Err(failure) => (None, Some(failure)),
            };
            TransactionOutcome {
                identity: Some(admitted_identity()),
                row,
                successor: None,
                observation: None,
                renewal: RenewalEvidence::NotStarted,
                lost_succession: false,
                record_retained: false,
                failure,
            }
        })
    }
}

/// The wall clock plus an offset the test shifts, with one optional jump applied at a
/// chosen read: acquisition reads the wall twice on a cold cache (adoption, then the
/// waiter's lifetime check), so a jump at read 2 lands between acquisition and spawn.
#[derive(Clone, Default)]
struct ShiftedClock {
    offset: Arc<std::sync::atomic::AtomicU64>,
    reads: Arc<std::sync::atomic::AtomicUsize>,
    jump: Option<(usize, u64)>,
}

impl ShiftedClock {
    fn shift(&self, seconds: u64) {
        self.offset
            .fetch_add(seconds, std::sync::atomic::Ordering::SeqCst);
    }
}

impl OwnerClock for ShiftedClock {
    fn wall(&self) -> Option<Duration> {
        let read = self.reads.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if let Some((_, seconds)) = self.jump.filter(|(at, _)| *at == read) {
            self.shift(seconds);
        }
        let offset = self.offset.load(std::sync::atomic::Ordering::SeqCst);
        SystemClock
            .wall()
            .map(|wall| wall + Duration::from_secs(offset))
    }

    fn jitter(&self) -> Duration {
        Duration::ZERO
    }
}

fn scripted_dispatch(
    setup: &RunSetup,
    extra: &[(&str, &str)],
    outcomes: Vec<Result<u64, TransactionFailure>>,
) -> (AwsDispatch, Arc<ScriptedSource>) {
    scripted_dispatch_with_clock(setup, extra, outcomes, ShiftedClock::default())
}

fn scripted_dispatch_with_clock(
    setup: &RunSetup,
    extra: &[(&str, &str)],
    outcomes: Vec<Result<u64, TransactionFailure>>,
    clock: ShiftedClock,
) -> (AwsDispatch, Arc<ScriptedSource>) {
    let script = Arc::new(ScriptedSource {
        outcomes: Mutex::new(outcomes.into()),
        calls: Default::default(),
        controls: Mutex::default(),
        wall_offset: Arc::clone(&clock.offset),
    });
    script.steer(setup, extra);
    let health = SourceHealthCell::new(SourceObservation::unknown(SourceKind::Profile));
    let owner = SourceOwner::new(
        Scripted(Arc::clone(&script)),
        clock,
        admitted_identity(),
        health,
    );
    (AwsDispatch::new(owner, "us-west-2".into()), script)
}

/// The startup environment holds an unrelated provider key; only the selected row may
/// reach a Bedrock child.
fn unrelated_snapshot() -> EnvSnapshot {
    EnvSnapshot::capture_from(vec![
        (os("ANTHROPIC_API_KEY"), os("unrelated-secret")),
        (os("AWS_PROFILE"), os("owner-profile")),
        (os("AWS_CONFIG_FILE"), os("/home/owner/.aws/config")),
        (
            os("AWS_SHARED_CREDENTIALS_FILE"),
            os("/home/owner/.aws/credentials"),
        ),
        (os("AWS_ACCESS_KEY_ID"), os("AKIASTARTUPROW")),
    ])
    .expect("snapshot")
}

fn bedrock(setup: &RunSetup, harness: Harness) -> BackendRequest {
    request(
        setup.project.path(),
        harness,
        "amazon-bedrock/anthropic.claude-test",
        None,
    )
}

const RUN_DEADLINE_SECS: u64 = 20;

fn certificate_copy() -> &'static std::path::Path {
    use std::sync::OnceLock;
    static FILE: OnceLock<std::path::PathBuf> = OnceLock::new();
    FILE.get_or_init(|| {
        let dir = tempfile::tempdir().unwrap().keep();
        let file = dir.join("extra-ca.pem");
        std::fs::write(&file, "certificates").unwrap();
        file
    })
}

fn users_network() -> Arc<NetworkSettings> {
    Arc::new(NetworkSettings {
        variables: BTreeMap::from([("https_proxy".to_owned(), "http://proxy.corp".to_owned())]),
        extra_ca_file: Some(certificate_copy().to_path_buf()),
        ..NetworkSettings::default()
    })
}

fn assert_users_network(env: &BTreeMap<String, String>) {
    let names = ["https_proxy", "HTTPS_PROXY", "NODE_EXTRA_CA_CERTS"];
    assert_eq!(
        names.map(|name| env.get(name).map(String::as_str)),
        [
            Some("http://proxy.corp"),
            None,
            Some(certificate_copy().to_str().unwrap()),
        ]
    );
}

/// The user's proxy and certificates reach a child beside its credential row, whichever source the
/// row comes from; `profile_rows_reach_each_child_alone_and_rotate_through_one_owner` asks for them
/// under an AWS profile.
fn a_child_with_an_api_key_gets_the_users_network_settings() {
    let setup = RunSetup::new();
    let transcript = write_transcript(
        setup.scratch.path(),
        "opencode.ndjson",
        &opencode_success_lines("through the proxy"),
    );
    let snapshot = setup.snapshot(&[(TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy())]);
    let backend = OpenCodeBackend::with_limits(
        OpenCodeRuntime {
            closure: fixture_closure(&setup, "opencode", &[]),
            executable_node: "bin/runtime".to_owned(),
        },
        snapshot.with_network(users_network()),
        state_root(),
        quick_limits(),
    );
    let run = request(
        setup.project.path(),
        Harness::OpenCode,
        "anthropic/claude-test",
        None,
    );
    let (terminal, _) = execute(&backend, run);
    assert!(
        matches!(terminal, BackendTerminal::Completed { .. }),
        "{terminal:?}"
    );
    assert_users_network(&setup.env());
}

fn profile_rows_reach_each_child_alone_and_rotate_through_one_owner() {
    let setup = RunSetup::new();
    let opencode_transcript = write_transcript(
        setup.scratch.path(),
        "opencode.ndjson",
        &opencode_success_lines("from bedrock"),
    );
    let clock = ShiftedClock::default();
    let (aws, script) = scripted_dispatch_with_clock(
        &setup,
        &[(TRANSCRIPT_FILE_ENV, &opencode_transcript.to_string_lossy())],
        vec![Ok(180), Ok(3_600)],
        clock.clone(),
    );
    let opencode = OpenCodeBackend::with_limits(
        OpenCodeRuntime {
            closure: fixture_closure(&setup, "opencode", &[]),
            executable_node: "bin/runtime".to_owned(),
        },
        unrelated_snapshot().with_network(users_network()),
        state_root(),
        quick_limits(),
    )
    .with_aws_source(Some(aws.clone()));
    let pi = PiBackend::with_limits(
        PiRuntimeDescriptor {
            closure: fixture_closure(&setup, "pi", &[]),
            interpreter_node: "bin/runtime".to_owned(),
            entrypoint_node: "node_modules/pi/entry.mjs".to_owned(),
            provider_extension_nodes: Vec::new(),
        },
        unrelated_snapshot().with_network(users_network()),
        state_root(),
        None,
        quick_limits(),
    )
    .with_aws_source(Some(aws.clone()));
    let selected = |env: &BTreeMap<String, String>, call: usize, attempts: Option<&str>| {
        assert_eq!(
            env.get("AWS_ACCESS_KEY_ID").map(String::as_str),
            Some(format!("ASIAROW{call}").as_str())
        );
        assert_eq!(
            env.get("AWS_SESSION_TOKEN").map(String::as_str),
            Some(format!("session-{call}").as_str())
        );
        assert_eq!(env.get("AWS_REGION").map(String::as_str), Some("us-west-2"));
        assert_users_network(env);
        assert!(
            !env.contains_key("ANTHROPIC_API_KEY"),
            "no unrelated credential reaches the child"
        );
        assert!(
            env.values()
                .all(|value| !value.contains("/home/owner") && !value.contains("owner-profile")),
            "no owner path or profile name reaches the child under any key"
        );
        let row = [
            "AWS_ACCESS_KEY_ID",
            "AWS_SECRET_ACCESS_KEY",
            "AWS_SESSION_TOKEN",
            "AWS_REGION",
        ];
        // The Pi adapter's own switch, which selects nothing, stands in Pi's child alone.
        assert_eq!(env.get("AWS_MAX_ATTEMPTS").map(String::as_str), attempts);
        assert!(
            env.keys().all(|name| !name.starts_with("AWS_")
                || row.contains(&name.as_str())
                || name == "AWS_MAX_ATTEMPTS"),
            "the child receives the selected row and no profile, file, or cache selector: {env:?}"
        );
    };

    let (terminal, _) = execute(&opencode, bedrock(&setup, Harness::OpenCode));
    assert!(
        matches!(terminal, BackendTerminal::Completed { .. }),
        "{terminal:?}"
    );
    selected(&setup.env(), 0, None);

    // The first row expires before the next run's deadline plus skew, so the next run
    // rotates to a fresh row.
    clock.shift(150);
    let pi_transcript = write_transcript(
        setup.scratch.path(),
        "pi.ndjson",
        &pi_success_lines("from bedrock", "stop"),
    );
    script.steer(
        &setup,
        &[(TRANSCRIPT_FILE_ENV, &pi_transcript.to_string_lossy())],
    );
    let (terminal, _) = execute(&pi, bedrock(&setup, Harness::Pi));
    assert!(
        matches!(terminal, BackendTerminal::Completed { .. }),
        "{terminal:?}"
    );
    selected(&setup.env(), 1, Some("1"));
    assert_eq!(
        script.calls.load(std::sync::atomic::Ordering::SeqCst),
        2,
        "both adapters share one owner, and the rotated row reaches the next child"
    );
}

/// The settings go beside the credential row, whichever source the row comes from, and to no child that calls another
/// provider.
fn the_users_bedrock_settings_reach_a_pi_child_that_calls_bedrock_alone() {
    const ADDRESS: &str = "https://user:hunter-two@gw.corp:8443/v1";
    let bedrock = BedrockSettings {
        endpoint: Some(BedrockEndpoint::try_from(ADDRESS.to_owned()).expect("endpoint")),
        force_http1: true,
    };
    for (model, profile, expected) in [
        ("amazon-bedrock/anthropic.claude-test", true, Some(ADDRESS)),
        ("amazon-bedrock/anthropic.claude-test", false, Some(ADDRESS)),
        ("anthropic/claude-test", false, None),
    ] {
        let setup = RunSetup::new();
        let transcript = write_transcript(
            setup.scratch.path(),
            "pi.ndjson",
            &pi_success_lines("through the gateway", "stop"),
        );
        let transcript = transcript.to_string_lossy();
        let extra = [(TRANSCRIPT_FILE_ENV, &*transcript)];
        let aws = profile.then(|| scripted_dispatch(&setup, &extra, vec![Ok(3_600)]).0);
        let controls = setup.snapshot(&extra).vars()[0].1.clone();
        let snapshot = EnvSnapshot::capture_from(vec![
            (os("ANTHROPIC_API_KEY"), controls.clone()),
            (os("AWS_ACCESS_KEY_ID"), os("AKIASTATIC")),
            (os("AWS_SECRET_ACCESS_KEY"), controls),
            (os("AWS_REGION"), os("us-west-2")),
        ])
        .expect("snapshot");
        let pi = PiBackend::with_limits(
            PiRuntimeDescriptor {
                closure: fixture_closure(&setup, "pi", &[]),
                interpreter_node: "bin/runtime".to_owned(),
                entrypoint_node: "node_modules/pi/entry.mjs".to_owned(),
                provider_extension_nodes: Vec::new(),
            },
            snapshot,
            state_root(),
            None,
            quick_limits(),
        )
        .with_aws_source(aws)
        .with_bedrock(bedrock.clone());
        let run = request(setup.project.path(), Harness::Pi, model, None);
        let (terminal, _) = execute(&pi, run);
        assert!(
            matches!(terminal, BackendTerminal::Completed { .. }),
            "{model} {profile}: {terminal:?}"
        );
        let env = setup.env();
        let names = [
            "AWS_ENDPOINT_URL_BEDROCK_RUNTIME",
            "AWS_BEDROCK_FORCE_HTTP1",
            "AWS_ENDPOINT_URL",
        ];
        assert_eq!(
            names.map(|name| env.get(name).map(String::as_str)),
            [expected, expected.map(|_| "1"), None],
            "{model} {profile}"
        );
    }
}

/// The owner's paused-clock tests pin the exact -1/equal/+1 boundary; here each adapter
/// refuses a row short of the run deadline plus skew, and a row without a future expiry,
/// before any child starts. The margin keeps the short row short however long setup takes.
fn profile_backend(
    setup: &RunSetup,
    harness: Harness,
    aws: AwsDispatch,
) -> Box<dyn LlmExecutionBackend> {
    match harness {
        Harness::OpenCode => Box::new(opencode_backend(setup, &[]).with_aws_source(Some(aws))),
        _ => Box::new(pi_backend(setup, &[], Vec::new(), None).with_aws_source(Some(aws))),
    }
}

fn profile_rows_without_lifetime_start_no_child() {
    let needed = RUN_DEADLINE_SECS + EXPIRY_SKEW.as_secs();
    for harness in [Harness::OpenCode, Harness::Pi] {
        for lifetime in [needed - 5, 0] {
            let setup = RunSetup::new();
            let (aws, script) = scripted_dispatch(&setup, &[], vec![Ok(lifetime)]);
            let backend = profile_backend(&setup, harness, aws);
            let (terminal, _) = execute(backend.as_ref(), bedrock(&setup, harness));
            let BackendTerminal::SourceFailed(error) = &terminal else {
                panic!("{harness:?} lifetime {lifetime}: {terminal:?}");
            };
            assert_eq!(error.class, ErrorClass::Permanent, "{harness:?}");
            assert!(
                !setup.out.path().join("argv.json").exists(),
                "{harness:?} lifetime {lifetime} started a child"
            );
            assert_eq!(script.calls.load(std::sync::atomic::Ordering::SeqCst), 1);
        }
    }
}

fn profile_source_failures_are_credential_source_terminals() {
    for (failure, class) in [
        (TransactionFailure::LoginRequired, ErrorClass::AuthRequired),
        (TransactionFailure::HelperUnreported, ErrorClass::Transient),
        (
            TransactionFailure::Admission(AdmissionError::Unparseable),
            ErrorClass::Permanent,
        ),
    ] {
        let setup = RunSetup::new();
        let (aws, _) = scripted_dispatch(&setup, &[], vec![Err(failure)]);
        let pi = pi_backend(&setup, &[], Vec::new(), None).with_aws_source(Some(aws.clone()));
        let (terminal, _) = execute(&pi, bedrock(&setup, Harness::Pi));
        let BackendTerminal::SourceFailed(error) = &terminal else {
            panic!("{failure:?}: {terminal:?}");
        };
        assert_eq!(error.class, class, "{failure:?}");
        assert!(!setup.out.path().join("argv.json").exists());
        if class == ErrorClass::Transient {
            let (terminal, _) = execute(&pi, bedrock(&setup, Harness::Pi));
            assert!(
                matches!(&terminal, BackendTerminal::SourceFailed(error) if error.retry_after_secs.is_some()),
                "a cooling source answers with its retry: {terminal:?}"
            );
        }
    }
    let setup = RunSetup::new();
    let (aws, script) = scripted_dispatch(&setup, &[], Vec::new());
    let opencode = opencode_backend(&setup, &[]).with_aws_source(Some(aws));
    let (terminal, _) = execute(
        &opencode,
        request(
            setup.project.path(),
            Harness::OpenCode,
            "anthropic/claude-test",
            None,
        ),
    );
    assert!(!matches!(terminal, BackendTerminal::SourceFailed(_)));
    assert_eq!(
        script.calls.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "a non-Bedrock provider keeps its startup row and never touches the source"
    );
}

fn a_wall_jump_after_acquisition_refuses_the_spawn() {
    for harness in [Harness::OpenCode, Harness::Pi] {
        let setup = RunSetup::new();
        let clock = ShiftedClock {
            jump: Some((2, 3_600)),
            ..ShiftedClock::default()
        };
        let (aws, script) = scripted_dispatch_with_clock(&setup, &[], vec![Ok(3_600)], clock);
        let health = aws.owner().health();
        let backend = profile_backend(&setup, harness, aws);
        let (terminal, _) = execute(backend.as_ref(), bedrock(&setup, harness));
        let BackendTerminal::SourceFailed(error) = &terminal else {
            panic!("{harness:?}: {terminal:?}");
        };
        assert_eq!(error.class, ErrorClass::Transient, "{harness:?}");
        assert_eq!(
            health.get().state,
            SourceState::Ready,
            "{harness:?}: acquisition succeeded, so the refusal came from the pre-spawn recheck"
        );
        assert!(
            !setup.out.path().join("argv.json").exists(),
            "{harness:?}: the pre-spawn recheck refused the child"
        );
        assert_eq!(script.calls.load(std::sync::atomic::Ordering::SeqCst), 1);
    }
}

fn model_permission_denial_stays_model_scoped() {
    let setup = RunSetup::new();
    let transcript = write_transcript(
        setup.scratch.path(),
        "denied.ndjson",
        &[serde_json::json!({
            "type": "error",
            "error": {"name": "APIError", "data": {"message": "AccessDeniedException", "statusCode": 403}},
        })],
    );
    let (aws, script) = scripted_dispatch(
        &setup,
        &[
            (TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy()),
            (EXIT_ENV, "1"),
        ],
        vec![Ok(3_600)],
    );
    let opencode = opencode_backend(&setup, &[]).with_aws_source(Some(aws));
    for _ in 0..2 {
        let (terminal, _) = execute(&opencode, bedrock(&setup, Harness::OpenCode));
        let BackendTerminal::Failed(error) = terminal else {
            panic!("a model denial is a model failure, not a source failure: {terminal:?}");
        };
        assert_eq!(
            error.class,
            ErrorClass::Permanent,
            "a model denial blocks no other model of the provider"
        );
        assert_eq!(
            error.message,
            "opencode provider reported an error (status 403) before it exited with status 1"
        );
    }
    assert_eq!(
        script.calls.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "a model denial never triggers a refresh"
    );
}

/// A refresh that reports its start and settles only when released.
struct HeldSource {
    started: std::sync::mpsc::Sender<()>,
    release: Arc<tokio::sync::Notify>,
}

impl Refresh for HeldSource {
    fn refresh(&self, _: RefreshRequest, _: CancellationToken) -> RefreshFuture {
        let _ = self.started.send(());
        let release = Arc::clone(&self.release);
        Box::pin(async move {
            release.notified().await;
            TransactionOutcome {
                identity: Some(admitted_identity()),
                row: None,
                successor: None,
                observation: None,
                renewal: RenewalEvidence::NotStarted,
                lost_succession: false,
                record_retained: false,
                failure: Some(TransactionFailure::Spawn),
            }
        })
    }
}

fn a_cancelled_run_waiting_on_the_source_starts_no_child() {
    let setup = RunSetup::new();
    let release = Arc::new(tokio::sync::Notify::new());
    let (started, waiting) = std::sync::mpsc::channel();
    let health = SourceHealthCell::new(SourceObservation::unknown(SourceKind::Profile));
    let owner = SourceOwner::new(
        HeldSource {
            started,
            release: Arc::clone(&release),
        },
        SystemClock,
        admitted_identity(),
        health,
    );
    let pi = pi_backend(&setup, &[], Vec::new(), None)
        .with_aws_source(Some(AwsDispatch::new(owner, "us-west-2".into())));
    let cancel = CancellationToken::new();
    let canceller = std::thread::spawn({
        let cancel = cancel.clone();
        move || {
            waiting
                .recv_timeout(Duration::from_secs(10))
                .expect("the run reaches the source wait");
            cancel.cancel();
        }
    });
    let (terminal, _) = execute_with_cancel(&pi, bedrock(&setup, Harness::Pi), &cancel);
    canceller.join().unwrap();
    assert!(
        matches!(&terminal, BackendTerminal::Failed(error) if error.message.contains("cancelled during setup")),
        "a waiter cancelled inside acquisition ends as a setup abort: {terminal:?}"
    );
    assert!(!setup.out.path().join("argv.json").exists());
    release.notify_one();
}

/// The process's first model run and its first dropped private directory fall in a moment in which the
/// system gives it no new thread, so neither the spawner nor the cleanup thread starts. The run fails as
/// transient, and the directory stays and is counted for the shutdown's report. Behind the moment two runs
/// complete and a dropped directory is removed. The process's limit and its two threads are the subject,
/// so this binary runs again as a child. Where either start panics, the child ends there.
fn a_first_run_in_a_moment_with_no_new_thread_fails_and_later_runs_complete() {
    let data = tempfile::tempdir().expect("the child's data root");
    let output = std::process::Command::new(std::env::current_exe().expect("current exe"))
        .env(FIXTURE_MODE_ENV, "thread_shortage")
        .env(STATE_ROOT_ENV, data.path())
        .env("TMPDIR", data.path())
        .output()
        .expect("the child runs");
    let said = String::from_utf8_lossy(&output.stdout);
    print!("{said}");
    assert!(
        output.status.success(),
        "{}: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
}

/// The child of the test above.
fn runs_in_and_behind_a_moment_with_no_new_thread() {
    use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};
    let setup = RunSetup::new();
    let transcript = write_transcript(
        setup.scratch.path(),
        "t.ndjson",
        &opencode_success_lines("answer"),
    );
    let transcript = transcript.to_string_lossy();
    let backend = Arc::new(opencode_backend(
        &setup,
        &[(TRANSCRIPT_FILE_ENV, &transcript)],
    ));
    let asked = || {
        request(
            setup.project.path(),
            Harness::OpenCode,
            "anthropic/claude-test",
            None,
        )
    };
    let private_dir =
        || PrivateDir::create(&state_root(), "model_execution-test").expect("private dir");
    let runtime = rt();
    // The blocking pool holds idle threads, as a running host's does, so the run gets as far as the spawner.
    let together = Arc::new(std::sync::Barrier::new(8));
    runtime.block_on(async {
        let idle = [(); 8].map(|()| {
            let together = Arc::clone(&together);
            tokio::task::spawn_blocking(move || together.wait())
        });
        for thread in idle {
            thread.await.expect("a thread of the pool");
        }
    });
    let dropped = private_dir();
    let left = dropped.path().to_owned();

    let whole = getrlimit(Resource::Nproc);
    let short = Rlimit {
        current: Some(1),
        maximum: whole.maximum,
    };
    setrlimit(Resource::Nproc, short).expect("the soft limit lowers");
    let refused = std::thread::Builder::new().spawn(|| {}).is_err();
    let (sink, _) = collecting_sink();
    let inside = runtime.block_on(backend.execute(asked(), sink, CancellationToken::new()));
    drop(dropped);
    setrlimit(Resource::Nproc, whole).expect("the soft limit rises back");
    if !refused {
        // The limit does not bind root or a process that holds CAP_SYS_RESOURCE or CAP_SYS_ADMIN.
        let unbound = "the lowered limit refused no thread, so this run shows nothing";
        assert!(std::env::var_os("CI").is_none(), "{unbound}");
        println!("{unbound}");
        return;
    }

    let refusal = failed(&inside);
    assert_eq!(refusal.class, ErrorClass::Transient, "{inside:?}");
    // No run came ahead of this one, so the start that is refused is the spawner's.
    let at_the_start = format!("could not start ({})", std::io::ErrorKind::WouldBlock);
    assert!(refusal.message.contains(&at_the_start), "{inside:?}");
    assert!(left.is_dir(), "no thread removed the dropped directory");
    for _ in 0..2 {
        let (terminal, _) = execute(&*backend, asked());
        assert!(
            matches!(terminal, BackendTerminal::Completed { .. }),
            "{terminal:?}"
        );
    }
    // The refused run had the shared working directory and started no child, so it gave the directory back.
    let (cwd, _, _) = recorded_dirs(setup.out.path());
    assert_eq!(cwd, state_root().path().join("cwd"));
    let dropped = private_dir();
    let removed = dropped.path().to_owned();
    drop(dropped);
    let deadline = Instant::now() + Duration::from_secs(10);
    while removed.exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(!removed.exists(), "the cleanup thread starts and removes");
    assert!(left.is_dir(), "the refused removal is not made up for");
    let component = ModelExecutionComponent::new(backend, state_root());
    let failure = runtime
        .block_on(CompositeComponent::shutdown(&component))
        .expect_err("the directory that stays is reported");
    assert!(
        failure
            .0
            .starts_with("1 run(s) could not remove their private run files"),
        "{failure}"
    );
}

/// The 24-hour auth soak on a shifted wall clock: 48 Bedrock runs, one every 1,760 s of wall
/// time, then one at the 24-hour mark, through one OpenCode adapter and one owner. Rows live
/// 3,600 s of wall time, so every second run finds its row alive but 80 s short of the run
/// deadline plus skew on the wall bound and rotates it, and the run at the day mark finds its
/// row expired and rotates it. The 13th refresh observes an external login, which costs only
/// the run that observed it.
fn a_day_of_rotations_and_an_external_login_reuses_one_adapter_and_owner() {
    const STEP_SECS: u64 = 1_760;
    const DAY_SECS: u64 = 24 * 3_600;
    let setup = RunSetup::new();
    let transcript = write_transcript(
        setup.scratch.path(),
        "soak.ndjson",
        &opencode_success_lines("soaked"),
    );
    let clock = ShiftedClock::default();
    let mut outcomes = vec![Ok(3_600); 12];
    outcomes.push(Err(TransactionFailure::Withdrawn));
    outcomes.extend(vec![Ok(3_600); 13]);
    let (aws, script) = scripted_dispatch_with_clock(
        &setup,
        &[(TRANSCRIPT_FILE_ENV, &transcript.to_string_lossy())],
        outcomes,
        clock.clone(),
    );
    let owner = aws.owner().clone();
    let opencode = opencode_backend(&setup, &[]).with_aws_source(Some(aws));
    let mut failed_slots = Vec::new();
    let mut rows = Vec::new();
    for slot in 0..49 {
        if slot == 48 {
            clock.shift(DAY_SECS - 48 * STEP_SECS);
        }
        let (terminal, _) = execute(&opencode, bedrock(&setup, Harness::OpenCode));
        match terminal {
            BackendTerminal::Completed { .. } => {
                rows.push(setup.env()["AWS_ACCESS_KEY_ID"].clone());
            }
            BackendTerminal::SourceFailed(error) => {
                assert_eq!(error.class, ErrorClass::Transient, "slot {slot}");
                failed_slots.push(slot);
            }
            other => panic!("slot {slot}: {other:?}"),
        }
        clock.shift(STEP_SECS);
    }
    assert_eq!(
        failed_slots,
        [24],
        "only the run that observed the login fails"
    );
    let expected: Vec<String> = (0..49)
        .filter(|slot| *slot != 24)
        .map(|slot| {
            let call = if slot < 24 {
                slot / 2
            } else if slot < 48 {
                13 + (slot - 25) / 2
            } else {
                25
            };
            format!("ASIAROW{call}")
        })
        .collect();
    assert_eq!(
        rows, expected,
        "every second run rotates, the run after the login rotates at once, and the run at the \
         day mark rotates its expired row"
    );
    assert_eq!(
        script.calls.load(std::sync::atomic::Ordering::SeqCst),
        26,
        "each rotation is one physical refresh, plus the one that observed the login"
    );
    rt().block_on(async { assert!(owner.join().await) });
}
