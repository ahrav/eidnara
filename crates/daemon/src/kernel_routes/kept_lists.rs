//! The lists of deliverable rows that the passes read last, kept in the daemon's memory and in no store. For each list
//! the Kernel checks the authority of every stored approval of the domain; a pass behind no change of memory takes the
//! list that a pass before it read.
//!
//! A kept list answers the reader, the surface and the domain that it was read for, in the same history of the store
//! (a restore installs another), at the same classification generation, and only while no commit since has appended a
//! change event and the store's writer is still this process. A list of [`domain_decisions_in_serving_order`] is a
//! function of these: each commit that writes a column that it reads appends an event, and the two writes of such a
//! column that append none move the generation of the process that makes them: a replayed ingest that tightens the class
//! of evidence none of which is live, and a forget of an evidence address. The record of a serve and an empty commit
//! append none, and end no list. An event of any kind, of any project and domain, ends every list, so one that source
//! capture publishes a text in does too.
//!
//! The Kernel's writers alone keep that rule: a row changed in the store's file by another hand is outside what a replay
//! sees.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError};

use kernel::{
    CommitReadIncarnation, CommitReadTarget, KernelError, KernelStore, ObjectRow, Surface,
    VisibleRow,
};

use super::project::ProjectBinding;
use super::read::domain_decisions_in_serving_order;

/// The most lists kept: four readers, each at the three reads of a pass.
const MOST_LISTS: usize = 12;

/// The most bytes of rows that one kept list holds. A longer list is read anew by each pass.
const MOST_LIST_BYTES: usize = 16 * 1024 * 1024;

/// The most bytes of rows that the kept lists hold together. The keys and the queue, a few KiB, are left out, and so are
/// the rows that a running pass still holds once their list has given way.
const MOST_BYTES: usize = 64 * 1024 * 1024;

/// Resident bytes that the rows of the kept lists may hold.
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
}

/// The lists that passes read last, each with [`row_bytes`] of its rows, the one read longest ago first.
#[derive(Debug, Default)]
pub(crate) struct KeptLists {
    lists: Mutex<VecDeque<(KeptList, usize)>>,
    /// The reads that a kept list answered.
    #[cfg(test)]
    replays: std::sync::atomic::AtomicUsize,
}

/// The rows of [`domain_decisions_in_serving_order`] at the commit of `at`, from `kept` where a list there still stands.
/// Without `kept` they are read anew.
///
/// The caller captured `at` from `store`, and calls [`KernelStore::require_incarnation`] behind its last read: a restore
/// can install another history once this returns.
pub(crate) fn decisions(
    kept: Option<&KeptLists>,
    store: &KernelStore,
    project: &ProjectBinding,
    surface: Surface,
    at: CommitReadTarget,
    domain_id: &str,
) -> Result<Arc<Vec<VisibleRow>>, KernelError> {
    let commit = at.through_commit;
    let read = || domain_decisions_in_serving_order(store, project, surface, commit, domain_id);
    let Some(lists) = kept else {
        return read().map(Arc::new);
    };
    let asked = Asked {
        reader: project.reader_id(),
        surface,
        domain_id: domain_id.to_owned(),
    };
    // The list is taken ahead of the tip, which so stands at its commit or behind it. The range ends at that tip and not
    // at the captured commit: the class of a row's evidence is read as it stands, also where a later commit changed it.
    // A probe that fails proves nothing, and the rows are read anew.
    if let Some(list) = lists.kept(&asked)
        && list.incarnation == at.incarnation
        && let Ok((now, false)) = store.changed_since(list.commit.min(commit))
        && now.classification_generation == Some(list.classification_generation)
        && (0..=now.tip).contains(&commit)
        && store.require_incarnation(at.incarnation).is_ok()
    {
        #[cfg(test)]
        lists
            .replays
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        return Ok(list.rows);
    }
    let generation = store.classification_generation();
    let rows = Arc::new(read()?);
    #[cfg(test)]
    crate::canonical_memory::run_read_cut("listed");
    // A list that a classification change or a restore overlapped answers nobody, and would take the place of one that
    // does.
    if let Some(classification_generation) = generation
        && store.classification_generation() == generation
        && store.require_incarnation(at.incarnation).is_ok()
    {
        lists.keep(KeptList {
            asked,
            incarnation: at.incarnation,
            classification_generation,
            commit,
            rows: Arc::clone(&rows),
        });
    }
    Ok(rows)
}

impl KeptLists {
    /// The list kept for `asked`, which becomes the one read last.
    fn kept(&self, asked: &Asked) -> Option<KeptList> {
        #[cfg(test)]
        crate::canonical_memory::run_read_cut("kept");
        let mut lists = self.lists.lock().unwrap_or_else(PoisonError::into_inner);
        let place = lists.iter().position(|(kept, _)| kept.asked == *asked)?;
        let kept = lists.remove(place)?;
        let list = kept.0.clone();
        lists.push_back(kept);
        Some(list)
    }

    /// Keeps `list` as the newest, in the place of the one that was read for the same, and gives up the oldest past the
    /// bounds. A list of the same history that was read later stays in place of `list`.
    fn keep(&self, list: KeptList) {
        let bytes = row_bytes(&list.rows);
        let read_at = |list: &KeptList| (list.classification_generation, list.commit);
        let mut lists = self.lists.lock().unwrap_or_else(PoisonError::into_inner);
        if lists.iter().any(|(kept, _)| {
            kept.asked == list.asked
                && kept.incarnation == list.incarnation
                && read_at(kept) > read_at(&list)
        }) {
            return;
        }
        lists.retain(|(kept, _)| kept.asked != list.asked);
        if bytes > MOST_LIST_BYTES {
            return;
        }
        lists.push_back((list, bytes));
        while lists.len() > MOST_LISTS
            || lists.iter().map(|(_, bytes)| bytes).sum::<usize>() > MOST_BYTES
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

/// The bytes that `rows` ask of the allocator, its rounding left out. Each field of a row is named, so that a new one is
/// counted here or left out by name.
fn row_bytes(rows: &Vec<VisibleRow>) -> usize {
    let texts = |row: &VisibleRow| {
        let VisibleRow {
            object,
            visibility: _,
            labeled: _,
            scope_id,
        } = row;
        let ObjectRow {
            object_id,
            object_kind,
            domain_id,
            source_kind,
            source_id,
            source_revision: _,
            created_commit_seq: _,
            invalidated_commit_seq: _,
            superseded_by,
            sensitivity: _,
        } = object;
        let texts = [object_id, object_kind, domain_id, source_kind, source_id];
        let texts = texts.into_iter().chain(superseded_by).chain(scope_id);
        texts.map(String::capacity).sum::<usize>()
    };
    rows.capacity() * size_of::<VisibleRow>() + rows.iter().map(texts).sum::<usize>()
}
#[cfg(test)]
mod tests {
    use super::super::project::tests::lay;
    use super::*;
    use crate::canonical_memory::cut_read_for_test;
    use crate::kernel_route_fixtures::{
        ingest_request, intent, memory_decision_spec, verify_decision,
    };
    use kernel::{ArtifactDeletionIdentity, ArtifactDeletionKind, Envelope, Sensitivity};

    const MIB: usize = 1024 * 1024;

    /// A store that holds one memory of the project at `/work/app`, and the lists that its reads keep.
    #[derive(Clone)]
    struct Read {
        root: Arc<tempfile::TempDir>,
        store: Arc<KernelStore>,
        project: ProjectBinding,
        kept: Arc<KeptLists>,
    }

    impl Read {
        fn of(id: &str) -> Self {
            let root = tempfile::tempdir().unwrap();
            let store = KernelStore::open(root.path()).unwrap();
            let project = ProjectBinding::new(std::path::Path::new("/work/app"));
            lay(&store, &project, &[(id, None, "A rule.")]);
            Self {
                root: Arc::new(root),
                store: Arc::new(store),
                project,
                kept: Arc::default(),
            }
        }

        fn at(&self) -> CommitReadTarget {
            self.store.capture_commit_read_target().unwrap()
        }

        fn commit(&self, key: &str, write: impl FnOnce(&mut Envelope<'_>)) {
            let commit = self.store.commit(intent(key), |envelope| {
                write(envelope);
                Ok(String::new())
            });
            commit.unwrap();
        }

        /// Ingests one text as the evidence `evidence-<key>`.
        fn ingest(&self, key: &str, sensitivity: Sensitivity) {
            let mut request = ingest_request(key, b"What the rule rests on.", sensitivity);
            request.domain_id = "memory".to_owned();
            self.store.ingest_artifact(request).unwrap();
        }

        /// Commits the memory `cited`, which rests on `evidence-first`.
        fn cite(&self) {
            self.ingest("first", Sensitivity::Normal);
            let scope = self.project.scope_id();
            let mut spec = memory_decision_spec("cited", &scope, "PROJECT_RULES", "A rule.");
            spec.evidence_id = Some("evidence-first".to_owned());
            self.commit("cited", |envelope| {
                envelope.insert_decision(spec).unwrap();
                verify_decision(envelope, "cited").unwrap();
            });
        }

        /// The ids that a search is answered at `at`, in the order of the rows, with `kept` or anew.
        fn try_ids(
            &self,
            kept: Option<&KeptLists>,
            at: CommitReadTarget,
        ) -> Result<Vec<String>, KernelError> {
            let surface = Surface::ExplicitSearch;
            let rows = decisions(kept, &self.store, &self.project, surface, at, "memory")?;
            let ids = rows.iter().map(|row| row.object.object_id.clone());
            Ok(ids.collect())
        }

        /// The ids at `at`, which are those of a fresh read, and whether a kept list answered.
        fn ids(&self, at: CommitReadTarget) -> (Vec<String>, bool) {
            let before = self.kept.replays();
            let ids = self.try_ids(Some(&self.kept), at).unwrap();
            let replayed = self.kept.replays() > before;
            assert_eq!(ids, self.try_ids(None, at).unwrap());
            (ids, replayed)
        }
    }

    fn listed(ids: &[&str], replayed: bool) -> (Vec<String>, bool) {
        (ids.iter().map(|&id| id.to_owned()).collect(), replayed)
    }

    /// Two histories at one commit number and one generation: a list of the first answers no request of the second. It
    /// rejects a key without the incarnation. A target that another store captured keeps no list under its name.
    #[test]
    fn a_list_answers_for_no_other_store_at_the_same_tip() {
        let first = Read::of("first");
        let second = Read {
            kept: Arc::clone(&first.kept),
            ..Read::of("second")
        };
        let (of_first, of_second) = (first.at(), second.at());
        assert_eq!(of_first.through_commit, of_second.through_commit);
        assert_eq!(second.ids(of_first), listed(&["second"], false));
        assert_eq!(first.ids(of_first), listed(&["first"], false));
        assert_eq!(second.ids(of_first), listed(&["second"], false));
        assert_eq!(first.ids(of_first), listed(&["first"], true));
        assert_eq!(second.ids(of_second), listed(&["second"], false));
    }

    /// A commit that the store does not hold gets the error of a fresh read from a warm list too.
    #[test]
    fn a_kept_list_answers_for_no_commit_outside_the_store() {
        let read = Read::of("rule");
        let at = read.at();
        assert_eq!(read.ids(at), listed(&["rule"], false));
        for through_commit in [-1, at.through_commit + 1] {
            let outside = CommitReadTarget {
                through_commit,
                ..at
            };
            let fresh = read.try_ids(None, outside).unwrap_err();
            assert_eq!(read.try_ids(Some(&read.kept), outside), Err(fresh));
        }
        assert_eq!(read.ids(at), listed(&["rule"], true));
    }

    /// A pass that captured its commit ahead of a change reads the rows of that commit, also where another pass has
    /// kept the list behind the change. It rejects a range that begins at the kept list's commit alone. The later list
    /// stays.
    #[test]
    fn a_list_kept_behind_a_change_answers_no_pass_that_captured_ahead_of_it() {
        let read = Read::of("early");
        let ahead = read.at();
        read.commit("retire", |envelope| {
            envelope.retire_decision("early").unwrap();
        });
        let behind = read.at();
        assert_eq!(read.ids(behind), listed(&[], false));
        assert_eq!(read.ids(ahead), listed(&["early"], false));
        assert_eq!(read.ids(behind), listed(&[], true));
    }

    /// A change that commits while a pass asks for its list. The pass reads the rows of its own commit, also where another
    /// pass keeps the list behind the change in that time. It rejects a tip that is read ahead of the kept list.
    #[test]
    fn a_change_that_commits_while_a_pass_asks_leaves_the_pass_its_own_commit() {
        let read = Read::of("early");
        let at = read.at();
        let other = read.clone();
        cut_read_for_test("kept", move || {
            other.commit("retire", |envelope| {
                envelope.retire_decision("early").unwrap();
            });
            assert_eq!(other.ids(other.at()), listed(&[], false));
        });
        assert_eq!(read.ids(at), listed(&["early"], false));
        assert_eq!(read.store.tip().unwrap(), at.through_commit + 1);
    }

    /// A commit behind the captured one that tightens the evidence of a listed row: a fresh read at the captured commit
    /// hides the row, since the class is read as it stands, and so no kept list answers. The commit opens no
    /// classification window. It rejects a range that ends at the captured commit.
    #[test]
    fn evidence_tightened_behind_the_captured_commit_ends_the_list() {
        let read = Read::of("rule");
        read.cite();
        let at = read.at();
        assert_eq!(read.ids(at), listed(&["cited", "rule"], false));
        let before = read.store.classification_generation();
        read.ingest("second", Sensitivity::Secret);
        assert_eq!(read.store.classification_generation(), before);
        assert_eq!(read.ids(at), listed(&["rule"], false));
    }

    /// A list that a classification change overlapped is not kept, whether the change ends inside the read or behind it.
    #[test]
    fn a_read_that_a_classification_change_overlaps_keeps_no_list() {
        let read = Read::of("rule");
        let at = read.at();
        let store = Arc::clone(&read.store);
        cut_read_for_test("listed", move || {
            drop(store.hold_classification_change_for_test());
        });
        assert_eq!(read.ids(at), listed(&["rule"], false));
        assert!(read.kept.lists.lock().unwrap().is_empty());
        let change = read.store.hold_classification_change_for_test();
        assert_eq!(read.ids(at), listed(&["rule"], false));
        assert!(read.kept.lists.lock().unwrap().is_empty());
        drop(change);
        assert_eq!(read.ids(at), listed(&["rule"], false));
        assert_eq!(read.ids(at), listed(&["rule"], true));
    }

    /// A classification change that stands ahead of the taking of a kept list, while a pass asks for it, ends the list, also
    /// where the tip has moved by an empty commit and no event stands behind the list. It rejects a generation that is read
    /// ahead of the lookup.
    #[test]
    fn a_classification_change_as_a_pass_asks_ends_the_list() {
        let read = Read::of("rule");
        assert_eq!(read.ids(read.at()), listed(&["rule"], false));
        read.commit("empty", |_| ());
        let at = read.at();
        let store = Arc::clone(&read.store);
        cut_read_for_test("kept", move || {
            drop(store.hold_classification_change_for_test());
        });
        assert_eq!(read.ids(at), listed(&["rule"], false));
        assert_eq!(read.ids(at), listed(&["rule"], true));
    }

    /// A restore between the capture and the read: the rows are the new history's, and none are kept under the old one.
    #[test]
    fn a_read_behind_a_restore_keeps_no_list_under_the_old_history() {
        let read = Read::of("rule");
        let (_backups, backup) =
            crate::tests::memory_auto_delivery_tests::kernel_backup(&read.store);
        let at = read.at();
        read.store.restore(&backup).unwrap();
        assert_eq!(read.ids(at), listed(&["rule"], false));
        assert!(read.kept.lists.lock().unwrap().is_empty());
        assert_eq!(read.ids(read.at()), listed(&["rule"], false));
        read.commit("empty", |_| ());
        assert_eq!(read.ids(read.at()), listed(&["rule"], true));
    }

    /// Where the look at the change events fails, no list answers, and the rows are read anew.
    #[test]
    fn a_failed_look_at_the_events_reads_the_rows_anew() {
        let read = Read::of("rule");
        assert_eq!(read.ids(read.at()), listed(&["rule"], false));
        read.commit("empty", |_| ());
        let file = rusqlite::Connection::open(read.store.db_path_for_test()).unwrap();
        file.execute_batch("ALTER TABLE change_event RENAME TO away")
            .unwrap();
        assert!(read.store.changed_since(0).is_err());
        assert_eq!(read.ids(read.at()), listed(&["rule"], false));
        file.execute_batch("ALTER TABLE away RENAME TO change_event")
            .unwrap();
        assert_eq!(read.ids(read.at()), listed(&["rule"], true));
    }

    /// A process that lost the writer's fence goes on reading. The new writer tightens the class of retired evidence that
    /// a listed row rests on, with no change event, and the generation moves in its process alone. The old one reads anew.
    #[test]
    fn a_list_of_a_handle_that_lost_the_fence_answers_nobody() {
        let read = Read::of("rule");
        read.cite();
        let digest = ingest_digest(&read);
        let deletion = kernel::ArtifactDeletionRequest {
            intent: intent("delete"),
            identity: ArtifactDeletionIdentity::Digest(digest),
            kind: ArtifactDeletionKind::Delete,
            operator_id: None,
            target_locator: None,
            reason: None,
            deleted_at: 1,
        };
        read.store.delete_artifact(deletion).unwrap();
        let at = read.at();
        assert_eq!(read.ids(at), listed(&["cited", "rule"], false));
        assert_eq!(read.ids(at), listed(&["cited", "rule"], true));

        let leases = read.root.path().join("leases");
        std::fs::rename(&leases, read.root.path().join("leases-moved")).unwrap();
        let successor = Read {
            store: Arc::new(KernelStore::open(read.root.path()).unwrap()),
            ..read.clone()
        };
        let before = read.store.classification_generation();
        successor.ingest("first", Sensitivity::Secret);
        let (_, changed) = successor.store.changed_since(at.through_commit).unwrap();
        assert!(!changed, "the new writer's commit appended no event");
        assert_eq!(read.store.classification_generation(), before);
        assert_eq!(read.ids(read.at()), listed(&["rule"], false));
    }

    /// The digest of the one artifact of the store.
    fn ingest_digest(read: &Read) -> String {
        let file = rusqlite::Connection::open(read.store.db_path_for_test()).unwrap();
        let sql = "SELECT artifact_digest FROM evidence_meta";
        file.query_row(sql, [], |row| row.get(0)).unwrap()
    }

    /// The bounds, on lists of one row whose text gives the size: a thirteenth list and a list that brings them past
    /// 64 MiB put the ones read longest ago out, where a replay is a read, and as many as it takes. A list over 16 MiB is
    /// not kept, nor is the one that stood in its place. Each bound is met by its last byte.
    #[test]
    fn the_lists_read_longest_ago_give_way_past_twelve_lists_and_past_their_bytes() {
        let read = Read::of("rule");
        let at = read.at();
        assert_eq!(read.ids(at), listed(&["rule"], false));
        let (mut row, charged) = {
            let lists = read.kept.lists.lock().unwrap();
            (lists[0].0.rows[0].clone(), lists[0].1)
        };
        assert!(charged >= size_of::<VisibleRow>(), "{charged}");
        row.object.source_id = String::new();
        let fixed = row_bytes(&vec![row.clone()]);
        let keep = |kept: &KeptLists, reader: usize, bytes: usize| {
            let mut row = row.clone();
            row.object.source_id = "x".repeat(bytes - fixed);
            kept.keep(KeptList {
                asked: Asked {
                    reader: reader.to_string(),
                    surface: Surface::AutoInject,
                    domain_id: "memory".to_owned(),
                },
                incarnation: at.incarnation,
                classification_generation: 0,
                commit: at.through_commit,
                rows: Arc::new(vec![row]),
            });
        };
        // The project's own reader is the one that is no number.
        let readers = |kept: &KeptLists| -> Vec<Option<usize>> {
            let lists = kept.lists.lock().unwrap();
            let readers = lists.iter().map(|(kept, _)| kept.asked.reader.parse().ok());
            readers.collect()
        };
        let numbers = |range: std::ops::RangeInclusive<usize>| range.map(Some).collect::<Vec<_>>();

        for reader in 1..=11 {
            keep(&read.kept, reader, fixed);
        }
        assert_eq!(readers(&read.kept), [vec![None], numbers(1..=11)].concat());
        assert_eq!(read.ids(at), listed(&["rule"], true));
        keep(&read.kept, 12, fixed);
        let left = [numbers(2..=11), vec![None, Some(12)]].concat();
        assert_eq!(readers(&read.kept), left);

        let kept = KeptLists::default();
        for reader in 0..=3 {
            keep(&kept, reader, 12 * MIB);
        }
        keep(&kept, 4, 16 * MIB);
        assert_eq!(readers(&kept), numbers(0..=4));
        keep(&kept, 5, fixed);
        assert_eq!(readers(&kept), numbers(1..=5));
        keep(&kept, 6, 16 * MIB);
        assert_eq!(readers(&kept), numbers(2..=6));
        keep(&kept, 7, 16 * MIB);
        assert_eq!(readers(&kept), numbers(3..=7));
        keep(&kept, 8, 16 * MIB);
        assert_eq!(
            readers(&kept),
            numbers(5..=8),
            "one list takes the place of two"
        );
        keep(&kept, 9, 16 * MIB + 1);
        assert_eq!(readers(&kept), numbers(5..=8));
        keep(&kept, 8, 16 * MIB + 1);
        assert_eq!(readers(&kept), numbers(5..=7));

        let kept = KeptLists::default();
        keep(&kept, 0, 12 * MIB + 1);
        for reader in 1..=3 {
            keep(&kept, reader, 12 * MIB);
        }
        keep(&kept, 4, 16 * MIB);
        assert_eq!(readers(&kept), numbers(1..=4), "one byte past 64 MiB");
    }

    /// Each text of a row counts, and the room of the list beyond its rows.
    #[test]
    fn the_bytes_of_a_list_are_its_room_and_the_texts_of_its_rows() {
        let read = Read::of("rule");
        let surface = Surface::AutoInject;
        let rows = decisions(
            None,
            &read.store,
            &read.project,
            surface,
            read.at(),
            "memory",
        );
        let mut row = rows.unwrap()[0].clone();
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
