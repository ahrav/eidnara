//! When a session of a project waited behind a transient result to its own end (`retention.transient_scope`, [`crate::transient`]).
//!
//! The agent can write into a file of the project what such a result told it. The file is the person's. What Eidnara makes of
//! one is not: a file that changed in such a time goes into no prompt that is stored, no captured source and no reading of a
//! review, until it is saved again behind that time. The time begins with the pass that first showed the result and goes to
//! [`STEP_MS`] behind the session's newest pass, since the step that a pass started goes on behind it. A file is judged by
//! when its inode last changed, which an agent's tool cannot set back, and by when its text did, since a later change of its
//! permissions moves the first alone. The times are asked for behind the read: a pass notes its own ahead of its answer, so
//! what an agent wrote by it is not read without them.

use std::collections::HashMap;
use std::fs::Metadata;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use memory_store::MemoryStore;

const STEP_MS: i64 = 60 * 60 * 1000;
/// How far the clock of a file system can lag behind the daemon's.
const LAG_MS: i64 = 2_000;
/// The projects kept at most. Behind that all are read from the store again.
const MAX_ROOTS: usize = 64;

/// Times of a project, the first and the last moment of each, apart and in their order.
pub(crate) type Spans = Arc<[[i64; 2]]>;

/// The times of each project whose sessions this process has asked for, by its root.
#[derive(Default)]
pub(crate) struct WaitSpans(Mutex<HashMap<PathBuf, Spans>>);

impl WaitSpans {
    /// The times of the project at `root`, with `own`, that of the session whose pass asks. Where the store does not answer,
    /// every moment is one of them, and nothing of that is kept.
    pub(crate) fn on(&self, store: &MemoryStore, root: &Path, own: Option<[i64; 2]>) -> Spans {
        let lock = || self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let known = lock().get(root).cloned();
        let Some(known) = known.or_else(|| stored(store, root)) else {
            return always();
        };
        let mut roots = lock();
        if roots.len() == MAX_ROOTS && !roots.contains_key(root) {
            roots.clear();
        }
        // Another pass can have added its own meanwhile.
        let beside = roots.get(root).cloned().unwrap_or_default();
        let spans = merged(known.iter().chain(&*beside).copied().chain(own));
        roots.insert(root.to_path_buf(), Arc::clone(&spans));
        spans
    }
}

/// The times that `store` holds of the project at `root`, `None` where it does not answer.
pub(crate) fn stored(store: &MemoryStore, root: &Path) -> Option<Spans> {
    let spans = store.transient_spans_on(root.to_str()?).ok()?;
    Some(merged(spans.into_iter()))
}

pub(crate) fn always() -> Spans {
    Arc::new([[i64::MIN, i64::MAX]])
}

fn merged(spans: impl Iterator<Item = [i64; 2]>) -> Spans {
    let mut spans: Vec<_> = spans.collect();
    spans.sort_unstable();
    let mut apart: Vec<[i64; 2]> = Vec::new();
    for [since, until] in spans {
        match apart.last_mut() {
            Some(last) if since <= last[1].saturating_add(STEP_MS) => last[1] = last[1].max(until),
            _ => apart.push([since, until]),
        }
    }
    apart.into()
}

/// When the inode of the file changed and when its text did, in Unix milliseconds.
fn changes(metadata: &Metadata) -> [i64; 2] {
    let at = |seconds: i64, nanos: i64| seconds * 1000 + nanos / 1_000_000;
    [
        at(metadata.ctime(), metadata.ctime_nsec()),
        at(metadata.mtime(), metadata.mtime_nsec()),
    ]
}

/// Whether the file of `metadata`, taken behind the read of its text, changed in one of `spans`.
pub(crate) fn hold(spans: &[[i64; 2]], metadata: &Metadata) -> bool {
    let held = |at: i64| {
        let in_one = |[since, until]: &[i64; 2]| {
            (since.saturating_sub(LAG_MS)..=until.saturating_add(STEP_MS)).contains(&at)
        };
        spans.iter().any(in_one)
    };
    changes(metadata).into_iter().any(held)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUR: i64 = 60 * 60 * 1000;

    /// Times that stand an hour or less apart are one, since a file that changed between them counts, and others stay
    /// apart in their order. Worked by hand.
    #[test]
    fn times_within_an_hour_of_each_other_are_one() {
        let spans = [
            [9 * HOUR, 9 * HOUR],
            [0, HOUR],
            [2 * HOUR, 5 * HOUR],
            [3 * HOUR, 4 * HOUR],
        ];
        let apart = [[0, 5 * HOUR], [9 * HOUR, 9 * HOUR]];
        assert_eq!(*merged(spans.into_iter()), apart);
    }

    /// A file counts from the first moment of a time, less the lag of a file system's clock, to one hour behind its last, by
    /// when its inode changed: a tool that sets its modification time back an age changes nothing. So does a later change of
    /// its permissions, since the text's own time counts too. Rejects a rule by either time alone, one that ends with the
    /// session's last pass, and one that begins ahead of the first listed result.
    #[test]
    fn a_file_counts_by_when_it_changed_until_an_hour_behind_the_time() {
        let file = tempfile::NamedTempFile::new().unwrap();
        file.as_file().set_modified(std::time::UNIX_EPOCH).unwrap();
        let metadata = file.as_file().metadata().unwrap();
        let now = metadata.ctime() * 1000 + metadata.ctime_nsec() / 1_000_000;
        let other = [now - 9 * HOUR, now - 8 * HOUR];
        for (span, is_held) in [
            ([now, now], true),
            ([now + 2_000, now + HOUR], true),
            ([now + 2_001, now + HOUR], false),
            ([now - 3 * HOUR, now - HOUR], true),
            ([now - 3 * HOUR, now - HOUR - 1], false),
            ([-HOUR, 0], true),
            ([i64::MIN, i64::MAX], true),
        ] {
            assert_eq!(hold(&[other, span], &metadata), is_held, "{span:?}, {now}");
        }
        assert!(!hold(&[], &metadata));
    }
}
