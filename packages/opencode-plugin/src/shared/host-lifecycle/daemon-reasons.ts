/**
 * The reasons of `release/host-release.json` that a daemon result can give, for modules that cannot reach that file, as the
 * ones that the terminal UI loads from the installed package. The test of `contract-vocabulary` holds them to it.
 */

/** `cli.reasons.failing_by_precedence[].id`, in precedence order */
export const FAILING_REASONS = [
    "internal_error",
    "no_data_dir",
    "data_dir_too_long",
    "data_dir_insecure",
    "unsupported_filesystem",
    "unsupported_platform",
    "unsupported_install_layout",
    "unsupported_state_schema",
    "native_payload_invalid",
    "native_payload_missing",
    "insufficient_storage",
    "native_probe_unavailable",
    "wedged",
    "publication_invalid",
    "publication_stale",
    "publication_missing",
    "authentication_failed",
    "connections_full",
    "unsupported_proof_version",
    "incompatible_control",
    "incompatible_daemon",
    "incompatible_module",
    "incompatible_epochs",
    "shutdown_timeout",
    "startup_timeout",
    "lifecycle_busy",
    "storage_unavailable",
    "kernel_unavailable",
    "kernel_ingestion_fail_closed",
    "storage_starting",
    "kernel_starting",
    "local_embeddings_degraded",
    "local_embeddings_starting",
    "harness_unavailable",
    "stopping",
    "starting",
    "not_running",
] as const;

/** `cli.reasons.non_failing` */
export const NON_FAILING_REASONS = [
    "already_running",
    "already_stopped",
    "harness_copy_unwritable",
    "harness_credentials_differ",
    "harness_inputs_differ",
    "healthy",
    "host_status_unobserved",
    "kernel_capacity_warn",
    "kernel_commit_refused_for_storage",
    "kernel_lagging",
    "kernel_scopes_unreadable",
    "no_required_consumer",
    "started",
    "stopped",
    "local_embeddings_unsupported",
] as const;
