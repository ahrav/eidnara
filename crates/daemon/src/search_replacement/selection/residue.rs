//! Whether the search projection's files under a data home can hold a text that the Kernel no longer does.

use super::*;
use crate::projection_lifecycle::replacement_home;
use crate::search_projection::{JOURNAL_SUFFIXES, sidecar_path};
use crate::search_seed::SEED_REPORT_FILE;

/// Whether each projection database under `data_home` was built from a snapshot of the Kernel `kernel_incarnation_id`
/// at or behind `commit_seq`. It asks the three places one stands in: the families and the staged seeds, whose own
/// certificate names the snapshot, and the replacement in work, which has none until it is staged and is answered
/// `false`, as is a family whose certificate cannot be read. A seed's report or a place that cannot is an error.
pub(crate) fn built_from(
    data_home: &Path,
    kernel_incarnation_id: &str,
    commit_seq: i64,
) -> std::io::Result<bool> {
    let certified = |seed: &SeedVerification| {
        seed.kernel_incarnation_id == kernel_incarnation_id
            && seed.snapshot_commit_seq >= commit_seq
    };
    // In the order a database moves through them, so that one which moves meanwhile is met.
    if database_stands(&replacement_home(data_home).join("search"))? {
        return Ok(false);
    }
    let lifecycle =
        host_runtime::lifecycle_dir_path(Some(data_home)).map_err(std::io::Error::other)?;
    let generations = lifecycle.join(host_runtime::generation::GENERATIONS_DIR_NAME);
    let seeds = each_entry(&generations, |generation| {
        Ok(!database_stands(generation)?
            || serde_json::from_slice(&fs::read(generation.join(SEED_REPORT_FILE))?)
                .is_ok_and(|report| certified(&report)))
    })?;
    let families = each_entry(&data_home.join(FAMILIES), |home| {
        Ok(!database_stands(&home.join("search"))?
            || certificate_bytes(home)
                .ok()
                .and_then(|bytes| serde_json::from_slice::<Bootstrap>(&bytes).ok())
                .is_some_and(|certificate| certified(&certificate.seed)))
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

/// Whether the database [`SEED_FILE`] or a journal of it stands in `directory`.
fn database_stands(directory: &Path) -> std::io::Result<bool> {
    use std::io::ErrorKind::{NotADirectory, NotFound};
    let database = directory.join(SEED_FILE);
    for suffix in std::iter::once("").chain(JOURNAL_SUFFIXES) {
        match fs::symlink_metadata(sidecar_path(&database, suffix)) {
            Ok(_) => return Ok(true),
            Err(error) if matches!(error.kind(), NotFound | NotADirectory) => {}
            Err(error) => return Err(error),
        }
    }
    Ok(false)
}
