//! Whether the search projection's files under a data home can hold a text that the Kernel no longer does.

use kernel::ConsumerTipSnapshot;

use super::*;
use crate::projection_lifecycle::replacement_home;
use crate::search_projection::JOURNAL_SUFFIXES;
use crate::search_seed::SEED_REPORT_FILE;

/// Whether each projection database under `data_home` was built from a snapshot of the store that `kernel` read, at or
/// behind `commit_seq`, and by that store: `made` says whether it made a source hold of the certificate's id, which one that
/// was put back from an earlier copy did not for a database of the time behind the copy. It asks the three places one
/// stands in: the families and the staged seeds, whose own
/// certificate names the snapshot, and the replacement in work, which has none until it is staged and is answered
/// `false`, as is a database whose certificate cannot be read. A place that cannot be read is an error.
pub(crate) fn built_from(
    data_home: &Path,
    kernel: &ConsumerTipSnapshot,
    commit_seq: i64,
    made: impl Fn(&str) -> bool,
) -> std::io::Result<bool> {
    // A certificate speaks for the directory it names alone. A snapshot past the store's tip is of a history that a
    // restore took back.
    let certified = |home: &Path, seed: Option<SeedVerification>| {
        seed.is_some_and(|seed| {
            seed.kernel_incarnation_id == kernel.database_incarnation_id
                && (commit_seq..=kernel.target.through_commit).contains(&seed.snapshot_commit_seq)
                && home.ends_with(seed.stage_manifest().digest())
                && made(&seed.hold_id)
        })
    };
    // In the order a database moves through them, so that one which moves meanwhile is met.
    if database_stands(&replacement_home(data_home).join("search"))? {
        return Ok(false);
    }
    let lifecycle =
        host_runtime::lifecycle_dir_path(Some(data_home)).map_err(std::io::Error::other)?;
    let generations = lifecycle.join(host_runtime::generation::GENERATIONS_DIR_NAME);
    let clean = |generation: &Path| {
        let report = owner_only_bytes(&generation.join(SEED_REPORT_FILE)).ok();
        let seed = report.and_then(|report| serde_json::from_slice(&report).ok());
        // One that is gone by now may stand under a staging temp's name, which the list does not hold. That is asked behind the look, so that a rename between the two is met.
        let empty = !database_stands(generation)? && fs::symlink_metadata(generation).is_ok();
        Ok(empty || certified(generation, seed))
    };
    // Twice, since a list can miss an entry that is renamed while it is read. A database that stands behind the first pass is met by the second under the name that it has then.
    let seeds = each_entry(&generations, clean)? && each_entry(&generations, clean)?;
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
    #[cfg(test)]
    tests::at(directory);
    Ok(true)
}

/// Whether the database [`SEED_FILE`], a journal of it, or a copy of them that an interrupted opener left stands in
/// `directory`.
fn database_stands(directory: &Path) -> std::io::Result<bool> {
    use std::io::ErrorKind::{NotADirectory, NotFound};
    #[cfg(test)]
    tests::at(directory);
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

#[cfg(test)]
mod tests {
    use super::*;
    use host_runtime::generation::GENERATIONS_DIR_NAME;

    const TEMP: &str = "tmp-0123456789abcdef";

    type Run = fn(&Path);

    thread_local! {
        /// What a test of this thread runs once: at the look at the entry of this name, or behind the pass over the
        /// directory of this name.
        static AT: std::cell::RefCell<Option<(String, Run)>> = const { std::cell::RefCell::new(None) };
    }

    pub(super) fn at(place: &Path) {
        let run = AT.with_borrow_mut(|at| at.take_if(|(name, _)| place.ends_with(name)));
        if let Some((_, run)) = run {
            run(place);
        }
    }

    /// A removal renames a seed at the second pass's look at it, where the seed came to stand behind the first pass: its
    /// old name is gone, and its database stands under a name that no list held. Or the first pass misses the database,
    /// which stands under a temp's name behind it. The erase, which answers `pending` for `false`, is not told that the text
    /// is gone, and a repeat behind the removal is. It rejects a look that takes a vanished name for a clean one, one that
    /// asks for the name ahead of the database, and a single pass.
    #[test]
    fn a_seed_that_a_removal_renames_under_the_look_is_not_clean() {
        let home = tempfile::tempdir().unwrap();
        let kernel = KernelStore::open(home.path().join("kernel")).unwrap();
        let budget = EvalBudget::unbounded();
        let tip = kernel.capture_consumer_tip_within_budget(&budget, "search");
        let tip = tip.unwrap();
        let clean = || built_from(home.path(), &tip, tip.target.through_commit, |_| true).unwrap();
        let lifecycle = host_runtime::lifecycle_dir_path(Some(home.path())).unwrap();
        let generations = lifecycle.join(GENERATIONS_DIR_NAME);
        let digest = "a".repeat(64);
        assert!(clean());
        let renamed: Run = |generations| {
            let digest = "a".repeat(64);
            fs::write(generations.join(&digest).join(SEED_FILE), b"ended text").unwrap();
            let rename: Run = |seed| fs::rename(seed, seed.with_file_name(TEMP)).unwrap();
            AT.set(Some((digest, rename)));
        };
        let missed: Run = |generations| {
            fs::create_dir(generations.join(TEMP)).unwrap();
            fs::write(generations.join(TEMP).join(SEED_FILE), b"ended text").unwrap();
        };
        for (case, removal) in [("renamed", renamed), ("missed", missed)] {
            fs::create_dir_all(generations.join(&digest)).unwrap();
            assert!(clean());
            AT.set(Some((GENERATIONS_DIR_NAME.to_owned(), removal)));
            assert!(!clean(), "{case}");
            assert!(AT.take().is_none(), "{case}");
            assert!(generations.join(TEMP).join(SEED_FILE).is_file());
            assert!(!clean(), "{case}");
            fs::remove_dir_all(generations.join(TEMP)).unwrap();
            assert!(clean(), "{case}");
        }
    }
}
