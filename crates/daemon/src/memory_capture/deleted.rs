//! The sessions deleted since the daemon started, kept by the gate that a deletion holds, and by the model usage for its
//! own runs.

use std::collections::{BTreeSet, VecDeque};
use std::sync::Mutex;

use host_runtime::model_execution::config::MAX_ROUTE_SESSION_BYTES;
use memory_store::memory_capture::queue_project;
use memory_store::{MemoryStore, MemoryStoreError};

/// Ids the gate keeps. The session whose last deletion is the oldest leaves first.
const MAX_DELETED_SESSIONS: usize = 4096;
/// The projects that one entry names. A session whose deletions were for more of them counts as deleted for every one.
const MAX_DELETED_PROJECTS: usize = 4;
/// The bytes of a project's name, a SHA-256 in hex behind its pointer.
const PROJECT_BYTES: usize = size_of::<Box<str>>() + 64;
/// The ids of a full set, each as long as a route's session can be and with as many projects as an entry names, and the
/// queue's slots.
pub(crate) const RETAINED_BYTES_BOUND: u64 = (MAX_DELETED_SESSIONS
    * (MAX_ROUTE_SESSION_BYTES
        + memory_store::OWN_SESSION_BYTES
        + size_of::<Deletion>()
        + MAX_DELETED_PROJECTS * PROJECT_BYTES))
    as u64;

/// The capture commit gate. `session.delete` holds it while it deletes the session's rows, a user's drop while it takes
/// what waits out of the queue, a delete of a project's
/// memory while it abandons the project's waiting messages, the restore of an archived one until the routes hold its time, and
/// every writer of a session's text or facts holds it while it writes, so that no deletion runs
/// between two writes of one hold. A `memory.capture` request, what it left in a route's hold and the checkpoint of a
/// transform ask what the gate guards which of their messages a deletion keeps out; the other writers ask fences of their own.
/// A publication or a deletion can hold it for long, and `memory.capture.next` hands out what waits meanwhile. What
/// keeps a source in the queue for that step is [`memory_store::MemoryStore::hold_unread_captures`].
///
/// Every holder takes a poisoned gate's guard and leaves the poison as it is, so the gate's own poison ends no
/// later holder. The ids stay whole, since [`DeletedSessions::insert`] is their one change and does not panic
/// partway. The stores and the memos that the gate orders stand under locks of their own: a panic that holds a
/// memo as well still ends the later users that report that memo's poison.
pub(crate) type CommitGate = Mutex<DeletedSessions>;

/// A session's id is added once the store has deleted its rows, in the same hold of the gate, and
/// is never taken out but to keep the bound. A daemon that starts again keeps none. The ids judge the messages that carry
/// no time; the others go by the mark that the store keeps of each deletion ([`Self::keeps_out`]).
/// Beside each id stands the number of its last deletion, which rises from one to the next in the gate's list, and the
/// projects that its deletions were for: another project's session of the same id is another conversation, which goes on.
/// The model usage's list keeps no numbers, so [`Self::deleted_since`] is for the gate's alone.
#[derive(Default)]
pub(crate) struct DeletedSessions(VecDeque<Deletion>);

struct Deletion {
    session: String,
    number: u64,
    /// By [`queue_project`]. `None` stands for every project.
    projects: Option<Box<[Box<str>]>>,
}

impl DeletedSessions {
    /// A session that is deleted again is the newest once more, and keeps the projects of its earlier deletions.
    pub(crate) fn insert(&mut self, session: &str, number: u64, mut projects: BTreeSet<String>) {
        let at = self.0.iter().position(|earlier| earlier.session == session);
        let earlier = at.and_then(|at| self.0.remove(at));
        let earlier = earlier.map_or_else(|| Some(Box::default()), |earlier| earlier.projects);
        if self.0.len() == MAX_DELETED_SESSIONS {
            self.0.pop_front();
        }
        let projects = earlier.and_then(|earlier| {
            projects.extend(earlier.into_iter().map(String::from));
            let is_named = projects.len() <= MAX_DELETED_PROJECTS;
            is_named.then(|| projects.into_iter().map(String::into_boxed_str).collect())
        });
        self.0.push_back(Deletion {
            session: session.to_owned(),
            number,
            projects,
        });
    }

    /// Whether the gate still names this session as deleted, for whichever project.
    #[cfg(test)]
    pub(crate) fn contains(&self, session: &str) -> bool {
        self.0.iter().any(|deleted| deleted.session == session)
    }

    /// Whether the gate still names this session as deleted for the project of one of `queues`.
    pub(crate) fn contains_in(&self, session: &str, queues: &[String]) -> bool {
        let deleted = self.0.iter().find(|deleted| deleted.session == session);
        let mut asked = queues.iter().map(|key| queue_project(key));
        let names =
            |projects: &[Box<str>]| asked.any(|asked| projects.iter().any(|p| **p == *asked));
        deleted.is_some_and(|deleted| deleted.projects.as_deref().is_none_or(names))
    }

    /// Whether a deletion keeps a message of `session` out of `queues`, by the time that it was said at: one at or ahead
    /// of the last mark there, and one with no time for as long as the gate names the session. No deletion comes ahead of
    /// what is done with the answer, which borrows the gate.
    pub(super) fn keeps_out<'gate>(
        &'gate self,
        store: &MemoryStore,
        session: &str,
        queues: &[String],
    ) -> Result<impl Fn(Option<i64>) -> bool + use<'gate>, MemoryStoreError> {
        // A person's own session of the id was deleted under its name.
        let mut owns = queues
            .iter()
            .map(|key| memory_store::own_session(session, key));
        let is_deleted =
            self.contains_in(session, queues) || owns.any(|own| self.contains_in(&own, queues));
        let marked_ms = store.session_deleted_at(session, queues)?;
        let is_kept_out = move |said| marked_ms >= Some(said);
        Ok(move |said_at_ms: Option<i64>| said_at_ms.map_or(is_deleted, is_kept_out))
    }

    /// Whether `session` was deleted behind the deletion with the number `last`, for whichever project. A full set that
    /// can have let go of a later one says yes.
    pub(crate) fn deleted_since(&self, session: &str, last: u64) -> bool {
        let let_go = self.0.len() == MAX_DELETED_SESSIONS
            && (self.0.front()).is_some_and(|oldest| oldest.number > last + 1);
        let mut later = (self.0.iter().rev()).take_while(|deleted| deleted.number > last);
        let_go || later.any(|deleted| deleted.session == session)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(projects: &[&str]) -> BTreeSet<String> {
        projects
            .iter()
            .map(|project| (*project).to_owned())
            .collect()
    }

    // The wire document names 4,096, so the test does not take the number from the constant.
    #[test]
    fn the_last_4096_deleted_sessions_are_kept_and_one_deleted_again_is_the_newest() {
        let mut deleted = DeletedSessions::default();
        for index in 0..4096 {
            deleted.insert(&format!("session-{index}"), index + 1, of(&["a"]));
        }
        assert!(deleted.contains("session-0"));
        // It takes no second place and pushes none out.
        deleted.insert("session-0", 4097, of(&["b"]));
        assert!(deleted.contains("session-1"));
        deleted.insert("one-more", 4098, of(&["b"]));
        assert!(!deleted.contains("session-1"));
        for kept in ["session-0", "session-2", "one-more"] {
            assert!(deleted.contains(kept), "{kept}");
        }
        assert_eq!(deleted.0.len(), 4096);
    }

    /// A deletion counts for its own projects, whomever a route of them names, and a later one of the session adds its
    /// own. An entry names four; one for more counts for every project, and so does each behind it. Fails for an entry
    /// that keeps the id alone, one that forgets the projects of an earlier deletion, one with no bound, and a look that
    /// takes an id for another one that it opens.
    #[test]
    fn a_session_is_deleted_for_the_projects_of_its_deletions_and_for_no_other() {
        let mut deleted = DeletedSessions::default();
        let is_deleted_for = |deleted: &DeletedSessions, queues: &[&str]| {
            let queues: Vec<String> = queues.iter().map(|key| (*key).to_owned()).collect();
            deleted.contains_in("s", &queues)
        };
        deleted.insert("s-another", 1, of(&["b"]));
        deleted.insert("s", 2, of(&["a"]));
        assert!(is_deleted_for(&deleted, &["a"]));
        assert!(is_deleted_for(&deleted, &["a:principal:p"]));
        assert!(is_deleted_for(&deleted, &["b", "a"]));
        assert!(!is_deleted_for(&deleted, &["b"]));
        assert!(deleted.contains("s"));

        deleted.insert("s", 3, of(&["b", "c", "d"]));
        for project in ["a", "b", "c", "d"] {
            assert!(is_deleted_for(&deleted, &[project]), "{project}");
        }
        assert!(!is_deleted_for(&deleted, &["e"]));
        for (number, projects) in [(4, ["e"]), (5, ["a"])] {
            deleted.insert("s", number, of(&projects));
            assert!(is_deleted_for(&deleted, &["z"]), "{number}");
        }
    }

    #[test]
    fn a_deletion_counts_for_what_began_ahead_of_it_and_for_its_own_session() {
        let mut deleted = DeletedSessions::default();
        for (session, number) in [("a", 1), ("b", 2), ("a", 3)] {
            deleted.insert(session, number, of(&["p"]));
        }
        for (session, last, is_deleted) in [
            ("a", 2, true),
            ("a", 3, false),
            ("b", 1, true),
            ("b", 2, false),
            ("c", 0, false),
        ] {
            assert_eq!(
                deleted.deleted_since(session, last),
                is_deleted,
                "{session} {last}"
            );
        }
        for number in 4..=4100 {
            deleted.insert(&format!("later-{number}"), number, of(&["p"]));
        }
        // The deletion of "a" with the number 3 has left the full set, which begins at 5.
        assert!(deleted.deleted_since("a", 2));
        assert!(!deleted.deleted_since("a", 4));
    }

    /// 4,096 entries, each of the name of a person's own session of an id of 256 bytes, which is 142 longer, a slot of 48 and
    /// four projects of a pointer pair and 64 bytes: 4,096 x (256 + 142 + 48 + 4 x 80).
    #[test]
    fn a_full_set_of_the_longest_ids_stays_within_its_declared_bytes() {
        let mut deleted = DeletedSessions::default();
        let projects = ["a", "b", "c", "d"].map(|digit| digit.repeat(64));
        for index in 0..5000 {
            let session = format!("{index:0>MAX_ROUTE_SESSION_BYTES$}");
            let reader = format!("{0}:principal:{0}", projects[0]);
            let session = memory_store::own_session(&session, &reader);
            deleted.insert(&session, index, projects.clone().into());
        }
        let named = deleted.0.iter().flat_map(|entry| {
            let projects = entry
                .projects
                .as_deref()
                .expect("an entry names four projects");
            projects.iter().map(|project| project.len())
        });
        let named: Vec<usize> = named.collect();
        assert_eq!(named, [64; 4 * 4096]);
        let names = named.iter().sum::<usize>() + named.len() * size_of::<Box<str>>();
        let ids: usize = deleted.0.iter().map(|entry| entry.session.capacity()).sum();
        let held = ids + names + deleted.0.capacity() * size_of::<Deletion>();
        assert!(held as u64 <= RETAINED_BYTES_BOUND, "{held}");
        assert_eq!(RETAINED_BYTES_BOUND, 3_137_536);
    }
}
