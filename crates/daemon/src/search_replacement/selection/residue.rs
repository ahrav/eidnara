//! Whether the search projection's files under a data home can hold a text that the Kernel no longer does.

use kernel::ConsumerTipSnapshot;

use super::*;
use crate::projection_lifecycle::replacement_home;
use crate::search_projection::JOURNAL_SUFFIXES;
use crate::search_seed::SEED_REPORT_FILE;

/// Whether each projection database under `data_home` was built from a snapshot of the store that `kernel` read, at or
/// behind `commit_seq`. It asks the three places one stands in: the families and the staged seeds, whose own
/// certificate names the snapshot, and the replacement in work, which has none until it is staged and is answered
/// `false`, as is a database whose certificate cannot be read. A place that cannot be read is an error.
pub(crate) fn built_from(
    data_home: &Path,
    kernel: &ConsumerTipSnapshot,
    commit_seq: i64,
) -> std::io::Result<bool> {
    // A certificate speaks for the directory it names alone. A snapshot past the store's tip is of a history that a
    // restore took back.
    let certified = |home: &Path, seed: Option<SeedVerification>| {
        seed.is_some_and(|seed| {
            seed.kernel_incarnation_id == kernel.database_incarnation_id
                && (commit_seq..=kernel.target.through_commit).contains(&seed.snapshot_commit_seq)
                && home.ends_with(seed.stage_manifest().digest())
        })
    };
    // In the order a database moves through them, so that one which moves meanwhile is met.
    if database_stands(&replacement_home(data_home).join("search"))? {
        return Ok(false);
    }
    let lifecycle =
        host_runtime::lifecycle_dir_path(Some(data_home)).map_err(std::io::Error::other)?;
    let generations = lifecycle.join(host_runtime::generation::GENERATIONS_DIR_NAME);
    let seeds = each_entry(&generations, |generation| {
        let report = owner_only_bytes(&generation.join(SEED_REPORT_FILE)).ok();
        let seed = report.and_then(|report| serde_json::from_slice(&report).ok());
        Ok(!database_stands(generation)? || certified(generation, seed))
    })?;
    let families = each_entry(&data_home.join(FAMILIES), |home| {
        let certificate = certificate_bytes(home).ok();
        let bootstrap = certificate.and_then(|bytes| serde_json::from_slice(&bytes).ok());
        let seed = bootstrap.map(|bootstrap: Bootstrap| bootstrap.seed);
        Ok(!database_stands(&home.join("search"))? || certified(home, seed))
    })?;
    Ok(seeds && families)
}

fn each_entry(
    directory: &Path,
    holds: impl Fn(&Path) -> std::io::Result<bool>,
) -> std::io::Result<bool> {
    let entries = match fs::read_dir(directory) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(true),
        entries => entries?,
    };
    for entry in entries {
        if !holds(&entry?.path())? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Whether the database [`SEED_FILE`], a journal of it, or a copy of them that an interrupted opener left stands in
/// `directory`.
fn database_stands(directory: &Path) -> std::io::Result<bool> {
    use std::io::ErrorKind::{NotADirectory, NotFound};
    let entries = match fs::read_dir(directory) {
        Err(error) if matches!(error.kind(), NotFound | NotADirectory) => return Ok(false),
        entries => entries?,
    };
    for entry in entries {
        let name = entry?.file_name();
        let name = name.to_string_lossy();
        let journal = |suffix: &str| suffix.is_empty() || JOURNAL_SUFFIXES.contains(&suffix);
        if name.strip_prefix(SEED_FILE).is_some_and(journal) || name.starts_with(".inspect-") {
            return Ok(true);
        }
    }
    Ok(false)
}
