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
/// The sessions that the gate keeps as taken back, each in one queue. The oldest word leaves first.
const MAX_RETURNED: usize = 64;
/// The bytes of a project's name, a SHA-256 in hex behind its pointer.
const PROJECT_BYTES: usize = size_of::<Box<str>>() + 64;
/// The bytes of a session taken back: its id and the queue's key, which opens with the project's name and can end with the
/// term of a person, `:principal:` and a SHA-256 in hex.
const RETURNED_BYTES: usize =
    MAX_ROUTE_SESSION_BYTES + size_of::<(String, String)>() + 64 + ":principal:".len() + 64;
/// The ids of a full set, each as long as a route's session can be and with as many projects as an entry names, the
/// queue's slots, and the sessions taken back.
pub(crate) const RETAINED_BYTES_BOUND: u64 = (MAX_DELETED_SESSIONS
    * (MAX_ROUTE_SESSION_BYTES + size_of::<Deletion>() + MAX_DELETED_PROJECTS * PROJECT_BYTES)
    + MAX_RETURNED * RETURNED_BYTES) as u64;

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
/// is never taken out but to keep the bound. A daemon that starts again keeps none. While an id stands here, nothing of the
/// session is taken where its deletion was for; behind that the mark that the store keeps of each deletion judges each
/// message by its time ([`Self::keeps_out`]). The user's word that the session is back ends both in the queues of its
/// route ([`Self::take_back`]), and the id stays for what asks for a deletion behind another one.
/// Beside each id stands the number of its last deletion, which rises from one to the next in the gate's list, and the
/// projects that its deletions were for: another project's session of the same id is another conversation, which goes on.
/// The model usage's list keeps no numbers, so [`Self::deleted_since`] is for the gate's alone.
#[derive(Default)]
pub(crate) struct DeletedSessions {
    deletions: VecDeque<Deletion>,
    /// Each session that its user took back since its last deletion for that queue's project, with the queue's key.
    returned: VecDeque<(String, String)>,
}

struct Deletion {
    session: String,
    number: u64,
    /// By [`queue_project`]. `None` stands for every project.
    projects: Option<Box<[Box<str>]>>,
}

impl DeletedSessions {
    /// A session that is deleted again is the newest once more, and keeps the projects of its earlier deletions.
    /// It ends the user's word on the session in the projects that it is for.
    pub(crate) fn insert(&mut self, session: &str, number: u64, mut projects: BTreeSet<String>) {
        self.returned.retain(|(returned, key)| {
            returned != session || !projects.contains(queue_project(key))
        });
        let at = self
            .deletions
            .iter()
            .position(|earlier| earlier.session == session);
        let earlier = at.and_then(|at| self.deletions.remove(at));
        let earlier = earlier.map_or_else(|| Some(Box::default()), |earlier| earlier.projects);
        if self.deletions.len() == MAX_DELETED_SESSIONS {
            self.deletions.pop_front();
        }
        let projects = earlier.and_then(|earlier| {
            projects.extend(earlier.into_iter().map(String::from));
            let is_named = projects.len() <= MAX_DELETED_PROJECTS;
            is_named.then(|| projects.into_iter().map(String::into_boxed_str).collect())
        });
        self.deletions.push_back(Deletion {
            session: session.to_owned(),
            number,
            projects,
        });
    }

    /// Whether the gate still names this session as deleted, for whichever project.
    #[cfg(test)]
    pub(crate) fn contains(&self, session: &str) -> bool {
        self.deletions
            .iter()
            .any(|deleted| deleted.session == session)
    }

    /// Whether the gate still names this session as deleted for the project of one of `queues`.
    pub(crate) fn contains_in(&self, session: &str, queues: &[String]) -> bool {
        let deleted = self
            .deletions
            .iter()
            .find(|deleted| deleted.session == session);
        let mut asked = queues.iter().map(|key| queue_project(key));
        let names =
            |projects: &[Box<str>]| asked.any(|asked| projects.iter().any(|p| **p == *asked));
        deleted.is_some_and(|deleted| deleted.projects.as_deref().is_none_or(names))
    }

    /// Notes that the user took `session` back in `queues`, behind the end of its marks there
    /// ([`MemoryStore::end_deletion_marks`]), and answers whether the gate kept messages of it out of them. Past the bound
    /// the oldest word goes, and the messages of its session that bear no time are kept out again.
    pub(super) fn take_back(&mut self, session: &str, queues: &[String]) -> bool {
        let was_held = self.is_held(session, queues);
        if was_held {
            for key in queues {
                if self.returned.len() == MAX_RETURNED {
                    self.returned.pop_front();
                }
                self.returned.push_back((session.to_owned(), key.clone()));
            }
        }
        was_held
    }

    /// Whether the gate names `session` as deleted for the project of one of `queues`, and its user has not taken it back
    /// there.
    fn is_held(&self, session: &str, queues: &[String]) -> bool {
        let is_it =
            |(returned, key): &(String, String)| returned == session && queues.contains(key);
        self.contains_in(session, queues) && !self.returned.iter().any(is_it)
    }

    /// Whether a deletion keeps a message of `session` out of `queues`, by the time that it was said at. For as long as the
    /// gate names the session, and until its user takes it back, it is each one with no time, and where the deletion left its mark in `queues` each other one
    /// too, whatever its time. Once the gate has let the id go it is what was said at or ahead of the last mark there. No
    /// deletion comes ahead of what is done with the answer, which borrows the gate.
    pub(super) fn keeps_out<'gate>(
        &'gate self,
        store: &MemoryStore,
        session: &str,
        queues: &[String],
    ) -> Result<impl Fn(Option<i64>) -> bool + use<'gate>, MemoryStoreError> {
        let is_deleted = self.is_held(session, queues);
        let marked_ms = store.session_deleted_at(session, queues)?;
        let is_kept_out = move |said| marked_ms.is_some_and(|marked| is_deleted || marked >= said);
        Ok(move |said_at_ms: Option<i64>| said_at_ms.map_or(is_deleted, is_kept_out))
    }

    /// Whether `session` was deleted behind the deletion with the number `last`, for whichever project. A full set that
    /// can have let go of a later one says yes.
    pub(crate) fn deleted_since(&self, session: &str, last: u64) -> bool {
        let let_go = self.deletions.len() == MAX_DELETED_SESSIONS
            && (self.deletions.front()).is_some_and(|oldest| oldest.number > last + 1);
        let mut later = (self.deletions.iter().rev()).take_while(|deleted| deleted.number > last);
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
        assert_eq!(deleted.deletions.len(), 4096);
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

    /// The user's word on a session holds in the queues that it names, and answers whether the gate held the session there.
    /// It leaves the id, so that a deletion behind another one is still known. A later deletion for the queue's project ends
    /// it, and one for another project does not. Past 64 words the oldest goes. Fails for a word by the id or the project
    /// alone, for one that takes the id out, and for one that outlasts a later deletion.
    #[test]
    fn a_word_that_the_session_is_back_holds_in_its_own_queues_until_the_next_deletion() {
        let mut deleted = DeletedSessions::default();
        let [hers, his, nobodys, other] =
            ["a:principal:p", "a:principal:q", "a", "b"].map(|key| [key.to_owned()]);
        assert!(!deleted.take_back("s", &hers));
        deleted.insert("s", 1, of(&["a", "b"]));
        assert!(deleted.take_back("s", &hers));
        assert!(!deleted.take_back("s", &hers));
        let held = |deleted: &DeletedSessions| {
            [&hers, &his, &nobodys, &other].map(|queues| deleted.is_held("s", queues))
        };
        assert_eq!(held(&deleted), [false, true, true, true]);
        assert!(deleted.deleted_since("s", 0));
        deleted.insert("s", 2, of(&["b"]));
        assert_eq!(held(&deleted), [false, true, true, true]);
        deleted.insert("s", 3, of(&["a"]));
        assert_eq!(held(&deleted), [true; 4]);

        assert!(deleted.take_back("s", &hers));
        for index in 0..64 {
            assert!(!held(&deleted)[0], "{index}");
            let session = format!("later-{index}");
            deleted.insert(&session, index + 4, of(&["a"]));
            assert!(deleted.take_back(&session, &hers));
        }
        assert!(held(&deleted)[0]);
        assert_eq!(deleted.returned.len(), 64);
    }

    /// 4,096 entries, each of an id of 256 bytes, a slot of 48 and four projects of a pointer pair and 64 bytes:
    /// 4,096 x (256 + 48 + 4 x 80). Beside them 64 words, each of an id of 256 bytes, a slot of 48 and a key of 64, 11 and
    /// 64 bytes: 64 x 443.
    #[test]
    fn a_full_set_of_the_longest_ids_stays_within_its_declared_bytes() {
        let mut deleted = DeletedSessions::default();
        let projects = ["a", "b", "c", "d"].map(|digit| digit.repeat(64));
        for index in 0..5000 {
            let session = format!("{index:0>MAX_ROUTE_SESSION_BYTES$}");
            deleted.insert(&session, index, projects.clone().into());
            let key = format!("{}:principal:{}", projects[0], "f".repeat(64));
            assert!(deleted.take_back(&session, &[key]));
        }
        let named = deleted.deletions.iter().flat_map(|entry| {
            let projects = entry
                .projects
                .as_deref()
                .expect("an entry names four projects");
            projects.iter().map(|project| project.len())
        });
        let named: Vec<usize> = named.collect();
        assert_eq!(named, [64; 4 * 4096]);
        let names = named.iter().sum::<usize>() + named.len() * size_of::<Box<str>>();
        let ids: usize = deleted
            .deletions
            .iter()
            .map(|entry| entry.session.capacity())
            .sum();
        let words = deleted
            .returned
            .iter()
            .map(|(session, key)| session.capacity() + key.capacity());
        let words =
            words.sum::<usize>() + deleted.returned.capacity() * size_of::<(String, String)>();
        let held = ids + names + deleted.deletions.capacity() * size_of::<Deletion>() + words;
        assert!(held as u64 <= RETAINED_BYTES_BOUND, "{held}");
        assert_eq!(RETAINED_BYTES_BOUND, 2_584_256);
    }
}
