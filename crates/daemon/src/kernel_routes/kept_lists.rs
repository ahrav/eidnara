//! The lists of deliverable rows that the passes read last, kept in the daemon's memory and in no store. For each list
//! the Kernel checks the authority of every stored approval of the domain; a pass behind no change of memory takes the
//! list that a pass before it read.
//!
//! A kept list answers the reader, the surface and the domain that it was read for, in the same history of the store
//! (a restore installs another), at the same classification generation, and only while no commit since has appended a
//! change event. A list of [`domain_decisions_in_serving_order`] is a function of these: each commit that writes a
//! column that the serving statements read appends one, and the one write of such a column that appends none, a replayed
//! ingest that tightens the class of evidence none of which is live, moves the generation. The record of a serve and an
//! empty commit append none, and end no list.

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
    commit: i64,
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
        // Ahead of the tip, which so stands at the kept list's commit or behind it.
        let kept = self.kept(&asked);
        let now = store.egress_snapshot()?;
        if let Some(kept) = kept
            && kept.incarnation == at.incarnation
            && now.classification_generation == Some(kept.classification_generation)
            // The range ends at the tip as it stands now and not at the captured commit: the class of a row's
            // evidence is read as it stands, also where a later commit changed it.
            && !store.changed_between(kept.commit.min(at.through_commit), now.tip)?
        {
            #[cfg(test)]
            self.replays
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            return Ok(kept.rows);
        }
        let rows = domain_decisions_in_serving_order(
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
                commit: at.through_commit,
                bytes: row_bytes(&rows),
                rows: Arc::clone(&rows),
            });
        }
        Ok(rows)
    }

    /// The list kept for `asked`, which becomes the one read last.
    fn kept(&self, asked: &Asked) -> Option<KeptList> {
        #[cfg(test)]
        crate::canonical_memory::run_read_cut("kept");
        let mut lists = self.lists.lock().unwrap_or_else(PoisonError::into_inner);
        let place = lists.iter().position(|kept| kept.asked == *asked)?;
        let kept = lists.remove(place)?;
        lists.push_back(kept.clone());
        Some(kept)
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
    use crate::kernel_route_fixtures::{intent, memory_decision_spec, verify_decision};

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

    /// A change that commits while a pass asks for its list. The pass reads the rows of its own commit, also where another
    /// pass keeps the list behind the change in that time. It rejects a tip that is read ahead of the kept list.
    #[test]
    fn a_change_that_commits_while_a_pass_asks_leaves_the_pass_its_own_commit() {
        let (_root, store, project) = store_of("early");
        let (store, kept) = (Arc::new(store), Arc::new(KeptLists::default()));
        let at = store.capture_commit_read_target().unwrap();
        let (other, others) = (Arc::clone(&store), Arc::clone(&kept));
        let route = project.clone();
        crate::canonical_memory::cut_read_for_test("kept", move || {
            let retired = other.commit(intent("retire"), |envelope| {
                envelope.retire_decision("early")?;
                Ok(String::new())
            });
            retired.unwrap();
            let behind = other.capture_commit_read_target().unwrap();
            assert!(ids(&others, &other, &route, behind).is_empty());
        });
        assert_eq!(ids(&kept, &store, &project, at), ["early"]);
        assert_eq!(kept.replays(), 0);
    }

    /// A commit behind the captured one that tightens the evidence of a listed row: a fresh read at the captured commit
    /// hides the row, since the class is read as it stands, and so no kept list answers. The commit opens no
    /// classification window. It rejects a range that ends at the captured commit.
    #[test]
    fn evidence_tightened_behind_the_captured_commit_ends_the_list() {
        let (_root, store, project) = store_of("rule");
        let ingest = |key: &str, sensitivity: kernel::Sensitivity| {
            let request = kernel::ArtifactIngestRequest {
                intent: intent(key),
                payload: b"What the rule rests on.".to_vec(),
                evidence_id: key.to_owned(),
                object_id: format!("{key}-object"),
                object_kind: "evidence".to_owned(),
                domain_id: "memory".to_owned(),
                source_kind: "fixture".to_owned(),
                source_id: key.to_owned(),
                source_revision: 1,
                media_type: "text/plain".to_owned(),
                retention_class: "project".to_owned(),
                retain_until: None,
                asserted_sensitivity: sensitivity,
                provider_egress: kernel::ProviderEgress::RemoteAllowed,
                provenance: None,
            };
            store.ingest_artifact(request).unwrap();
        };
        ingest("first", kernel::Sensitivity::Normal);
        let cited = store.commit(intent("cited"), |envelope| {
            let scope = project.scope_id();
            let mut spec = memory_decision_spec("cited", &scope, "PROJECT_RULES", "A rule.");
            spec.evidence_id = Some("first".to_owned());
            envelope.insert_decision(spec)?;
            verify_decision(envelope, "cited")?;
            Ok(String::new())
        });
        cited.unwrap();

        let kept = KeptLists::default();
        let searched = |at: CommitReadTarget| -> Vec<String> {
            let rows = kept.decisions(&store, &project, Surface::ExplicitSearch, at, "memory");
            let rows = rows.unwrap();
            let ids = rows.iter().map(|row| row.object.object_id.clone());
            ids.collect()
        };
        let at = store.capture_commit_read_target().unwrap();
        assert_eq!(searched(at), ["cited", "rule"]);
        let before = store.egress_snapshot().unwrap();
        ingest("second", kernel::Sensitivity::Secret);
        let behind = store.egress_snapshot().unwrap();
        assert_eq!(
            before.classification_generation,
            behind.classification_generation
        );
        assert_eq!(searched(at), ["rule"]);
        assert_eq!(kept.replays(), 0);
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

    /// The bounds, on lists of one row whose text has the size: a thirteenth list and a list that brings them past 64 MiB
    /// put the ones read longest ago out, where a replay is a read, and a list over 16 MiB is not kept, nor is the one
    /// that stood in its place.
    #[test]
    fn the_lists_read_longest_ago_give_way_past_twelve_lists_and_past_their_bytes() {
        let (_root, store, project) = store_of("rule");
        let at = store.capture_commit_read_target().unwrap();
        let by_count = KeptLists::default();
        let read = || by_count.decisions(&store, &project, Surface::AutoInject, at, "memory");
        let mut row = read().unwrap()[0].clone();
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
                commit: at.through_commit,
                bytes: row_bytes(&rows),
                rows,
            });
        };
        // The project's own reader is the one that is no number.
        let readers = |kept: &KeptLists| -> Vec<Option<usize>> {
            let lists = kept.lists.lock().unwrap();
            let readers = lists.iter().map(|kept| kept.asked.reader.parse().ok());
            readers.collect()
        };
        let numbers = |range: std::ops::RangeInclusive<usize>| range.map(Some).collect::<Vec<_>>();

        for reader in 1..=11 {
            keep(&by_count, reader, 1);
        }
        assert_eq!(readers(&by_count), [vec![None], numbers(1..=11)].concat());
        read().unwrap();
        assert_eq!(by_count.replays(), 1);
        keep(&by_count, 12, 1);
        assert_eq!(
            readers(&by_count),
            [numbers(2..=11), vec![None, Some(12)]].concat()
        );

        let by_bytes = KeptLists::default();
        for reader in 0..=3 {
            keep(&by_bytes, reader, 15 * MIB);
        }
        keep(&by_bytes, 4, 3 * MIB);
        assert_eq!(readers(&by_bytes), numbers(0..=4));
        keep(&by_bytes, 5, 2 * MIB);
        assert_eq!(readers(&by_bytes), numbers(1..=5));
        keep(&by_bytes, 6, 16 * MIB);
        assert_eq!(readers(&by_bytes), numbers(1..=5));
        keep(&by_bytes, 1, 16 * MIB);
        assert_eq!(readers(&by_bytes), numbers(2..=5));
    }

    /// Each text of a row counts, and the room of the list beyond its rows.
    #[test]
    fn the_bytes_of_a_list_are_its_room_and_the_texts_of_its_rows() {
        let (_root, store, project) = store_of("rule");
        let at = store.capture_commit_read_target().unwrap();
        let read = KeptLists::default();
        let read = read.decisions(&store, &project, Surface::AutoInject, at, "memory");
        let mut row = read.unwrap()[0].clone();
        let text = |bytes: usize| "x".repeat(bytes);
        row.object.object_id = text(1);
        row.object.object_kind = text(2);
        row.object.domain_id = text(4);
        row.object.source_kind = text(8);
        row.object.source_id = text(16);
        row.object.superseded_by = Some(text(32));
        row.scope_id = Some(text(64));
        let mut rows = Vec::with_capacity(3);
        rows.push(row);
        assert_eq!(row_bytes(&rows), 3 * size_of::<VisibleRow>() + 127);
    }
}
