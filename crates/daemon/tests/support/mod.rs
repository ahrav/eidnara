#![allow(dead_code)]

pub mod applied;
#[cfg(target_os = "linux")]
pub mod command_gate;
pub mod data_files;
pub mod data_root;
pub mod dense_projection;
#[cfg(unix)]
pub mod direct_host;
#[cfg(unix)]
pub use direct_host::cargo_build;
pub mod embedding_fixtures;
#[cfg(feature = "test-support")]
pub mod eval_cassette;
#[cfg(feature = "test-support")]
pub mod eval_ledger;
#[cfg(feature = "test-support")]
pub mod eval_reviewer_peer;
#[cfg(all(unix, feature = "test-support"))]
pub mod eval_surface;
pub mod flock;
#[cfg(unix)]
pub mod gateway_process;
pub mod git_repo;
pub mod glibc;
#[cfg(target_os = "linux")]
pub mod held_calls;
pub mod host_ingest;
pub mod in_process_host;
pub mod kernel_daemon;
pub mod log_time;
pub mod memory_reviewer_corpus;
pub mod memory_reviewer_forms;
#[cfg(unix)]
pub mod memory_reviewer_gate;
pub mod memory_reviewer_publish;
pub mod packing;
pub mod projection_gate;
#[cfg(unix)]
pub mod publish;
pub mod query_route;
pub mod stepped_clock;
#[cfg(unix)]
pub mod stopped_peer;
pub mod tls_peer;
#[cfg(target_os = "linux")]
pub mod two_builds;
pub mod user_tier_child;
pub mod vector_reads;
pub mod vector_store;

/// The control of a row of the fault registry (`crates/eval-core/fault-cases.tsv`, its seventh field): true where
/// `EIDNARA_FAULT_CONTROL` names `row`. The test then puts the benign twin of its fault in the fault's place (the
/// same identity for a crossed one, no revocation, a new write for a repeated one, the product left on) and changes
/// nothing else, so a run under the control has to fail: a test that passes it does not tell its fault from no fault.
pub fn fault_control(row: &str) -> bool {
    std::env::var("EIDNARA_FAULT_CONTROL").is_ok_and(|named| named == row)
}
