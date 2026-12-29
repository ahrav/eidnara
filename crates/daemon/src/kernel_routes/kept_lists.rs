//! The lists of deliverable rows that the passes read last, kept in the daemon's memory and in no store. For each list
//! the Kernel checks the authority of every stored approval of the domain; a pass behind no change of memory takes the
//! list that a pass before it read.
//!
//! A kept list answers the reader, the surface and the domain that it was read for, in the same history of the store
//! (a restore installs another), at the same classification generation, and at the commit that it was read at alone.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError};

use kernel::{
    CommitReadIncarnation, CommitReadTarget, KernelError, KernelStore, Surface, VisibleRow,
};

use super::project::ProjectBinding;
use super::read::domain_decisions_in_serving_order;

/// The most lists kept: four readers, each at the three reads of a pass.
const MOST_LISTS: usize = 12;

/// The most bytes of rows that one kept list holds. A longer list is read anew by each pass.
const MOST_LIST_BYTES: usize = 16 * 1024 * 1024;

/// The most bytes of rows that the kept lists hold together.
const MOST_BYTES: usize = 64 * 1024 * 1024;

/// Resident bytes that the kept lists may hold.
pub(crate) const RETAINED_BYTES_BOUND: u64 = MOST_BYTES as u64;

/// What a list was read for.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Asked {
    /// [`ProjectBinding::reader_id`]: the project, and the principal of a route that names one.
    reader: String,
    surface: Surface,
    domain_id: String,
}

#[derive(Debug, Clone)]
struct KeptList {
    asked: Asked,
    incarnation: CommitReadIncarnation,
    classification_generation: u64,
    /// The commit that the list was read at.
    through: i64,
    rows: Arc<Vec<VisibleRow>>,
    /// [`row_bytes`] of `rows`.
    bytes: usize,
}

/// The lists that passes read last, the one read longest ago first.
#[derive(Debug, Default)]
pub(crate) struct KeptLists {
    lists: Mutex<VecDeque<KeptList>>,
    /// The reads that a kept list answered.
    #[cfg(test)]
    replays: std::sync::atomic::AtomicUsize,
}

impl KeptLists {
    /// The rows of [`domain_decisions_in_serving_order`] at the commit that a pass captured, which requires the captured
    /// incarnation again before it serves them.
    pub(crate) fn decisions(
        &self,
        store: &KernelStore,
        project: &ProjectBinding,
        surface: Surface,
        at: CommitReadTarget,
        domain_id: &str,
    ) -> Result<Arc<Vec<VisibleRow>>, KernelError> {
        let asked = Asked {
            reader: project.reader_id(),
            surface,
            domain_id: domain_id.to_owned(),
        };
        let kept = self.kept(&asked);
        let now = store.egress_snapshot()?;
        if let Some(kept) = kept
            && kept.incarnation == at.incarnation
            && now.classification_generation == Some(kept.classification_generation)
            // The tip is asked too: the class of a row's evidence is read as it stands, also where a later commit
            // changed it.
            && [at.through_commit, now.tip] == [kept.through; 2]
        {
            #[cfg(test)]
            self.replays
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let rows = Arc::clone(&kept.rows);
            self.keep(kept);
            return Ok(rows);
        }
        let (_, _, rows) = domain_decisions_in_serving_order(
            store,
            project,
            surface,
            at.through_commit,
            domain_id,
        )?;
        let rows = Arc::new(rows);
        #[cfg(test)]
        crate::canonical_memory::run_read_cut("listed");
        // A list that a classification change overlapped answers nobody, and would take the place of one that does.
        if let Some(classification_generation) = now.classification_generation
            && store.egress_snapshot()?.classification_generation == now.classification_generation
        {
            self.keep(KeptList {
                asked,
                incarnation: at.incarnation,
                classification_generation,
                through: at.through_commit,
                bytes: row_bytes(&rows),
                rows: Arc::clone(&rows),
            });
        }
        Ok(rows)
    }

    fn kept(&self, asked: &Asked) -> Option<KeptList> {
        let lists = self.lists.lock().unwrap_or_else(PoisonError::into_inner);
        lists.iter().find(|kept| kept.asked == *asked).cloned()
    }

    /// Keeps `list` as the newest, in the place of the one that was read for the same, and gives up the oldest past the
    /// bounds.
    fn keep(&self, list: KeptList) {
        let mut lists = self.lists.lock().unwrap_or_else(PoisonError::into_inner);
        lists.retain(|kept| kept.asked != list.asked);
        if list.bytes > MOST_LIST_BYTES {
            return;
        }
        lists.push_back(list);
        while lists.len() > MOST_LISTS
            || lists.iter().map(|kept| kept.bytes).sum::<usize>() > MOST_BYTES
        {
            lists.pop_front();
        }
    }

    /// The reads that a kept list answered.
    #[cfg(test)]
    pub(crate) fn replays(&self) -> usize {
        self.replays.load(std::sync::atomic::Ordering::Relaxed)
    }
}

/// The bytes that `rows` ask of the allocator, its rounding left out.
fn row_bytes(rows: &Vec<VisibleRow>) -> usize {
    let texts = |row: &VisibleRow| {
        let object = &row.object;
        object.object_id.capacity()
            + object.object_kind.capacity()
            + object.domain_id.capacity()
            + object.source_kind.capacity()
            + object.source_id.capacity()
            + object.superseded_by.as_ref().map_or(0, String::capacity)
            + row.scope_id.as_ref().map_or(0, String::capacity)
    };
    rows.capacity() * size_of::<VisibleRow>() + rows.iter().map(texts).sum::<usize>()
}

#[cfg(test)]
mod tests {
    use super::super::project::tests::lay;
    use super::*;
    use crate::kernel_route_fixtures::intent;

    const MIB: usize = 1024 * 1024;

    /// A store that holds the memory `id` of the project at `/work/app`.
    fn store_of(id: &str) -> (tempfile::TempDir, KernelStore, ProjectBinding) {
        let root = tempfile::tempdir().unwrap();
        let store = KernelStore::open(root.path()).unwrap();
        let project = ProjectBinding::new(std::path::Path::new("/work/app"));
        lay(&store, &project, &[(id, None, "A rule.")]);
        (root, store, project)
    }

    fn ids(
        kept: &KeptLists,
        store: &KernelStore,
        project: &ProjectBinding,
        at: CommitReadTarget,
    ) -> Vec<String> {
        let rows = kept.decisions(store, project, Surface::AutoInject, at, "memory");
        let rows = rows.unwrap();
        rows.iter()
            .map(|row| row.object.object_id.clone())
            .collect()
    }

    /// Two histories at one commit number and one generation: a list of the first answers no request of the second. It
    /// rejects a key without the incarnation.
    #[test]
    fn a_list_answers_for_no_other_store_at_the_same_tip() {
        let (_root, first, project) = store_of("first");
        let (_other_root, second, _) = store_of("second");
        let kept = KeptLists::default();
        let [of_first, of_second] =
            [&first, &second].map(|store| store.capture_commit_read_target().unwrap());
        assert_eq!(of_first.through_commit, of_second.through_commit);
        assert_eq!(ids(&kept, &first, &project, of_first), ["first"]);
        assert_eq!(ids(&kept, &second, &project, of_second), ["second"]);
        assert_eq!(kept.replays(), 0);
    }

    /// A pass that captured its commit ahead of a change reads the rows of that commit, also where another pass has
    /// kept the list behind the change. It rejects a range that begins at the kept list's commit alone.
    #[test]
    fn a_list_kept_behind_a_change_answers_no_pass_that_captured_ahead_of_it() {
        let (_root, store, project) = store_of("early");
        let kept = KeptLists::default();
        let ahead = store.capture_commit_read_target().unwrap();
        let retired = store.commit(intent("retire"), |envelope| {
            envelope.retire_decision("early")?;
            Ok(String::new())
        });
        retired.unwrap();
        let behind = store.capture_commit_read_target().unwrap();
        assert!(ids(&kept, &store, &project, behind).is_empty());
        assert_eq!(ids(&kept, &store, &project, ahead), ["early"]);
        assert_eq!(kept.replays(), 0);
        assert!(ids(&kept, &store, &project, behind).is_empty());
    }

    /// A list that a classification change overlapped is not kept, whether the change ends inside the read or behind it.
    #[test]
    fn a_read_that_a_classification_change_overlaps_keeps_no_list() {
        let (_root, store, project) = store_of("rule");
        let store = Arc::new(store);
        let kept = KeptLists::default();
        let at = store.capture_commit_read_target().unwrap();
        let held = Arc::clone(&store);
        crate::canonical_memory::cut_read_for_test("listed", move || {
            drop(held.hold_classification_change_for_test());
        });
        assert_eq!(ids(&kept, &store, &project, at), ["rule"]);
        assert!(kept.lists.lock().unwrap().is_empty());
        let change = store.hold_classification_change_for_test();
        assert_eq!(ids(&kept, &store, &project, at), ["rule"]);
        assert!(kept.lists.lock().unwrap().is_empty());
        drop(change);
        assert_eq!(ids(&kept, &store, &project, at), ["rule"]);
        assert_eq!(kept.lists.lock().unwrap().len(), 1);
    }

    /// The bounds, on one row a list whose text has the size: a thirteenth list and a list that brings them past 64 MiB
    /// put the ones read longest ago out, and a list over 16 MiB is not kept, nor is the one that stood in its place.
    #[test]
    fn the_lists_read_longest_ago_give_way_past_twelve_lists_and_past_their_bytes() {
        let (_root, store, project) = store_of("rule");
        let at = store.capture_commit_read_target().unwrap();
        let mut row = KeptLists::default()
            .decisions(&store, &project, Surface::AutoInject, at, "memory")
            .unwrap()[0]
            .clone();
        let mut keep = |kept: &KeptLists, reader: usize, text: usize| {
            row.object.source_id = "x".repeat(text);
            let rows = Arc::new(vec![row.clone()]);
            kept.keep(KeptList {
                asked: Asked {
                    reader: reader.to_string(),
                    surface: Surface::AutoInject,
                    domain_id: "memory".to_owned(),
                },
                incarnation: at.incarnation,
                classification_generation: 0,
                through: at.through_commit,
                bytes: row_bytes(&rows),
                rows,
            });
        };
        let readers = |kept: &KeptLists| -> Vec<usize> {
            let lists = kept.lists.lock().unwrap();
            let readers = lists.iter().map(|kept| kept.asked.reader.parse());
            readers.map(Result::unwrap).collect()
        };

        let by_count = KeptLists::default();
        for reader in 0..12 {
            keep(&by_count, reader, 1);
        }
        keep(&by_count, 0, 1);
        assert_eq!(readers(&by_count), [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 0]);
        keep(&by_count, 12, 1);
        assert_eq!(readers(&by_count), [2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 0, 12]);

        let by_bytes = KeptLists::default();
        for reader in 0..4 {
            keep(&by_bytes, reader, 15 * MIB);
        }
        assert_eq!(readers(&by_bytes), [0, 1, 2, 3]);
        keep(&by_bytes, 4, 3 * MIB);
        assert_eq!(readers(&by_bytes), [0, 1, 2, 3, 4]);
        keep(&by_bytes, 5, 2 * MIB);
        assert_eq!(readers(&by_bytes), [1, 2, 3, 4, 5]);
        keep(&by_bytes, 6, 16 * MIB);
        assert_eq!(readers(&by_bytes), [1, 2, 3, 4, 5]);
        keep(&by_bytes, 1, 16 * MIB);
        assert_eq!(readers(&by_bytes), [2, 3, 4, 5]);
    }
}
