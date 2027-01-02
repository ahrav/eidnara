//! The sessions deleted since the daemon started, kept by the gate that a deletion holds, and by the model usage for its
//! own runs.

use std::collections::{BTreeSet, VecDeque};
use std::marker::PhantomData;
use std::sync::Mutex;

use host_runtime::model_execution::config::MAX_ROUTE_SESSION_BYTES;
use memory_store::memory_capture::queue_project;
use memory_store::{MemoryStore, MemoryStoreError};
use sha2::{Digest, Sha256};

/// Ids the gate keeps. The session whose last deletion is the oldest leaves first.
const MAX_DELETED_SESSIONS: usize = 4096;
/// The projects that one entry names. A session whose deletions were for more of them counts as deleted for every one.
const MAX_DELETED_PROJECTS: usize = 4;
/// The queues that one entry names as closed, and as many that the user took the session back in. Of more of either the last
/// ones stand, a deletion's own route among them. In each other one
/// the mark judges what has a time, and what has none stays out by the project, also behind a word that was let go of.
const MAX_DELETED_QUEUES: usize = 16;
/// The bytes of a project's name, a SHA-256 in hex behind its pointer.
const PROJECT_BYTES: usize = size_of::<Box<str>>() + 64;
/// The ids of a full set, each as long as a route's session can be and with as many projects and queues as an entry names,
/// and the set's slots.
pub(crate) const RETAINED_BYTES_BOUND: u64 = (MAX_DELETED_SESSIONS
    * (MAX_ROUTE_SESSION_BYTES
        + size_of::<Deletion>()
        + MAX_DELETED_PROJECTS * PROJECT_BYTES
        + 2 * MAX_DELETED_QUEUES * size_of::<Queue>()))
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
/// later holder. The ids stay whole, since none of their changes panics
/// partway. The stores and the memos that the gate orders stand under locks of their own: a panic that holds a
/// memo as well still ends the later users that report that memo's poison.
pub(crate) type CommitGate = Mutex<DeletedSessions>;

/// A session's id is added once the store has deleted its rows, in the same hold of the gate, and
/// is never taken out but to keep the bound. A daemon that starts again keeps none. While an id stands here, nothing of the
/// session is taken in the queues that its deletion was for; behind that the mark that the store keeps of each deletion judges each
/// message by its time ([`KeptOut::keeps_out`]). The user's word that the session is back ends both in the queues of its
/// route ([`Self::take_back`]), and the id stays for what asks for a deletion behind another one.
/// Beside each id stands the number of its last deletion, which rises from one to the next in the gate's list, and the
/// projects that its deletions were for: another project's session of the same id is another conversation, which goes on.
/// The model usage's list keeps no numbers, so [`Self::deleted_since`] is for the gate's alone.
#[derive(Default)]
pub(crate) struct DeletedSessions {
    deletions: VecDeque<Deletion>,
}

/// A queue by the SHA-256 of its key, and whether it is closed.
type Queue = ([u8; 32], bool);

struct Deletion {
    session: String,
    number: u64,
    /// By [`queue_project`]. `None` stands for every project.
    projects: Option<Box<[Box<str>]>>,
    /// The queues that its deletions were for, each closed until the user takes the session back there, and those where the
    /// user did, each open until the next deletion that is for it. The newest stands last.
    queues: Box<[Queue]>,
}

impl Deletion {
    fn names(&self, project: &str) -> bool {
        let projects = self.projects.as_deref();
        projects.is_none_or(|projects| projects.iter().any(|named| **named == *project))
    }

    fn is_closed(&self, key: &str) -> Option<bool> {
        let id = queue_id(key);
        let mut queues = self.queues.iter();
        queues
            .find(|(queue, _)| *queue == id)
            .map(|(_, is_closed)| *is_closed)
    }

    /// Whether what bears no time is kept out of the queue `key`: by the project, until the user takes the session back.
    fn holds(&self, key: &str) -> bool {
        (self.is_closed(key)).unwrap_or_else(|| self.names(queue_project(key)))
    }

    fn set<'a>(&mut self, keys: impl IntoIterator<Item = &'a String>, is_closed: bool) {
        let keys: Vec<_> = keys.into_iter().map(|key| queue_id(key)).collect();
        let others = self
            .queues
            .iter()
            .filter(|(queue, _)| !keys.contains(queue));
        let set = keys.iter().map(|key| (*key, is_closed));
        let (mut closed, mut open): (Vec<Queue>, Vec<Queue>) = others
            .copied()
            .chain(set)
            .partition(|(_, is_closed)| *is_closed);
        for queues in [&mut closed, &mut open] {
            queues.drain(..queues.len().saturating_sub(MAX_DELETED_QUEUES));
        }
        self.queues = [closed, open].concat().into();
    }
}

fn queue_id(key: &str) -> [u8; 32] {
    Sha256::digest(key).into()
}

/// What a session's deletions keep out of the queues of one route. No deletion comes ahead of what is done with it, since it
/// borrows the gate.
pub(super) struct KeptOut<'gate> {
    is_held: bool,
    /// Whether the gate keeps out each message, whatever its time.
    pub(super) is_closed: bool,
    marked_ms: Option<i64>,
    gate: PhantomData<&'gate DeletedSessions>,
}

impl KeptOut<'_> {
    /// Whether a message that was said at this time is kept out. Each one is while a queue of the route is closed, and one
    /// with no time while the gate names the session as deleted for the project of one that the user did not take it back
    /// in. Else it is what was said at or ahead of the last mark that the store has there.
    pub(super) fn keeps_out(&self, said_at_ms: Option<i64>) -> bool {
        let is_ahead = |said| self.marked_ms.is_some_and(|marked| marked >= said);
        self.is_closed || said_at_ms.map_or(self.is_held, is_ahead)
    }

    /// Whether that answer is the gate's, and so another one once the gate has let the id go.
    pub(super) fn is_for_now(&self, said_at_ms: Option<i64>) -> bool {
        self.is_closed || said_at_ms.is_none()
    }
}

impl DeletedSessions {
    /// A session that is deleted again is the newest once more, and keeps the projects and the queues of its earlier
    /// deletions. [`Self::close`] names the queues of this one.
    pub(crate) fn insert(&mut self, session: &str, number: u64, mut projects: BTreeSet<String>) {
        let at = self
            .deletions
            .iter()
            .position(|earlier| earlier.session == session);
        let earlier = at.and_then(|at| self.deletions.remove(at));
        let (earlier, queues) = earlier.map_or_else(
            || (Some(Box::default()), Box::default()),
            |earlier| (earlier.projects, earlier.queues),
        );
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
            queues,
        });
    }

    /// Closes `queues`, which the last deletion of `session` is for, by their keys. It ends the user's word there.
    pub(crate) fn close(&mut self, session: &str, queues: &[String]) {
        if let Some(deletion) = self.deletion_of(session) {
            deletion.set(queues, true);
        }
    }

    fn deletion_of(&mut self, session: &str) -> Option<&mut Deletion> {
        (self.deletions.iter_mut()).find(|deletion| deletion.session == session)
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
        let mut asked = queues.iter().map(|key| queue_project(key));
        let mut deletions = self.deletions.iter();
        let deletion = deletions.find(|deletion| deletion.session == session);
        deletion.is_some_and(|deletion| asked.any(|project| deletion.names(project)))
    }

    /// Notes that the user took `session` back in `queues`, behind the end of its marks there
    /// ([`MemoryStore::end_deletion_marks`]), and answers whether the gate kept messages of it out of one of them.
    pub(super) fn take_back(&mut self, session: &str, queues: &[String]) -> bool {
        let Some(deletion) = self.deletion_of(session) else {
            return false;
        };
        let was_held = queues.iter().any(|key| deletion.holds(key));
        if was_held {
            deletion.set(queues, false);
        }
        was_held
    }

    /// What the deletions of `session` keep out of `queues`, for as long as the gate names it and behind that.
    pub(super) fn kept_out<'gate>(
        &'gate self,
        store: &MemoryStore,
        session: &str,
        queues: &[String],
    ) -> Result<KeptOut<'gate>, MemoryStoreError> {
        let mut deletions = self.deletions.iter();
        let deletion = deletions.find(|deletion| deletion.session == session);
        let any = |is_so: fn(&Deletion, &str) -> bool| {
            deletion.is_some_and(|deletion| queues.iter().any(|key| is_so(deletion, key)))
        };
        Ok(KeptOut {
            is_held: any(Deletion::holds),
            is_closed: any(|deletion, key| deletion.is_closed(key) == Some(true)),
            marked_ms: store.session_deleted_at(session, queues)?,
            gate: PhantomData,
        })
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
    use crate::dev_descriptor_at;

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

    /// The user's word on a session opens the queues that it names, and answers whether the gate held the session in one of
    /// them. It leaves the id, so that a deletion behind another one is still known, and it stands until a deletion that is
    /// for the queue: one for another person leaves it, and so do the words on later sessions, however many. A route of two
    /// queues is held while one of them is. Fails for a word by the id or the project alone, for one that takes the id out,
    /// for one that outlasts a later deletion, for a bound on the words, and for a route that one of its queues opens.
    #[test]
    fn a_word_that_the_session_is_back_opens_its_own_queues_until_the_next_deletion_for_them() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open(&dev_descriptor_at(dir.path().to_str().unwrap())).unwrap();
        let mut deleted = DeletedSessions::default();
        let keys = ["a:principal:p", "a:principal:q", "a", "b:principal:p"].map(String::from);
        let [hers, his, nobodys, others] = &keys;
        let one = std::slice::from_ref;
        let closes =
            |deleted: &mut DeletedSessions, number, projects: &[&str], queues: &[&String]| {
                deleted.insert("s", number, of(projects));
                let queues: Vec<String> = queues.iter().map(|key| (*key).clone()).collect();
                deleted.close("s", &queues);
            };
        // What bears no time, and what was said long behind each deletion.
        let held = |deleted: &DeletedSessions, queues: &[String]| {
            let kept_out = deleted.kept_out(&store, "s", queues).unwrap();
            [None, Some(i64::MAX)].map(|said| kept_out.keeps_out(said))
        };
        let each = |deleted: &DeletedSessions| keys.each_ref().map(|key| held(deleted, one(key)));
        let (open, undated, closed) = ([false; 2], [true, false], [true; 2]);

        assert!(!deleted.take_back("s", one(hers)));
        closes(&mut deleted, 1, &["a"], &[hers, nobodys]);
        assert_eq!(each(&deleted), [closed, undated, closed, open]);
        assert!(deleted.take_back("s", one(hers)));
        assert!(!deleted.take_back("s", one(hers)));
        assert_eq!(each(&deleted), [open, undated, closed, open]);
        assert!(deleted.deleted_since("s", 0));
        assert!(!deleted.take_back("s", one(others)));

        // His deletion in the same project leaves her word.
        closes(&mut deleted, 2, &["a"], &[his, nobodys]);
        assert_eq!(each(&deleted), [open, closed, closed, open]);
        closes(&mut deleted, 3, &["b"], &[others]);
        assert_eq!(each(&deleted), [open, closed, closed, closed]);

        // Her route through a link has a queue of each name.
        let hers_and_others = [hers.clone(), others.clone()];
        assert_eq!(held(&deleted, &hers_and_others), closed);
        assert!(deleted.take_back("s", &hers_and_others));
        assert_eq!(held(&deleted, &hers_and_others), open);
        for number in 4..200 {
            let session = format!("later-{number}");
            deleted.insert(&session, number, of(&["a"]));
            assert!(deleted.take_back(&session, one(hers)));
        }
        assert_eq!(each(&deleted), [open, closed, closed, open]);
        closes(&mut deleted, 200, &["a"], &[hers, nobodys]);
        assert_eq!(each(&deleted), [closed, closed, closed, open]);
    }

    /// An entry names 16 queues. What was said behind a deletion that is for more of them is not kept out of a queue that it
    /// was not for, and the ones that it let go of keep out what bears no time.
    #[test]
    fn an_entry_past_its_queues_closes_none_that_no_deletion_was_for() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open(&dev_descriptor_at(dir.path().to_str().unwrap())).unwrap();
        let mut deleted = DeletedSessions::default();
        let projects: Vec<String> = (0..20).map(|index| format!("p{index:02}")).collect();
        deleted.insert("s", 1, projects.iter().cloned().collect());
        deleted.close("s", &projects);
        let closed = |key: &str| {
            let kept_out = deleted.kept_out(&store, "s", &[key.to_owned()]).unwrap();
            assert!(kept_out.keeps_out(None), "{key}");
            kept_out.keeps_out(Some(i64::MAX))
        };
        let of_deletion: Vec<bool> = projects.iter().map(|key| closed(key)).collect();
        assert_eq!(of_deletion, [[false; 4].as_slice(), &[true; 16]].concat());
        assert!(!closed("another"));

        // Words under other names let go of no closed queue, and a deletion of none that a word opened.
        let names: Vec<String> = (0..20).map(|index| format!("p19:{index}")).collect();
        for name in &names {
            assert!(deleted.take_back("s", std::slice::from_ref(name)));
        }
        let is = |deleted: &DeletedSessions, key: &str| {
            let kept_out = deleted.kept_out(&store, "s", &[key.to_owned()]).unwrap();
            [None, Some(i64::MAX)].map(|said| kept_out.keeps_out(said))
        };
        assert_eq!(is(&deleted, "p19"), [true; 2]);
        deleted.close("s", &projects);
        assert_eq!(is(&deleted, "p19:4"), [false; 2]);
        assert_eq!(is(&deleted, "p19:3"), [true, false], "the oldest words go");
    }

    /// 4,096 entries, each of an id of 256 bytes, a slot of 64, four projects of a pointer pair and 64 bytes, and 16 queues of
    /// 33 bytes that are closed and 16 that are open: 4,096 x (256 + 64 + 4 x 80 + 32 x 33).
    #[test]
    fn a_full_set_of_the_longest_ids_stays_within_its_declared_bytes() {
        let mut deleted = DeletedSessions::default();
        let projects = ["a", "b", "c", "d"].map(|digit| digit.repeat(64));
        let queues: Vec<String> = (0..20).map(|index| index.to_string()).collect();
        let names: Vec<String> = (0..20)
            .map(|index| format!("{}:{index}", projects[0]))
            .collect();
        for index in 0..5000 {
            let session = format!("{index:0>MAX_ROUTE_SESSION_BYTES$}");
            deleted.insert(&session, index, projects.clone().into());
            deleted.close(&session, &queues);
            assert!(deleted.take_back(&session, &names));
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
        let entries = deleted.deletions.iter();
        let ids_and_queues: usize = entries
            .map(|entry| entry.session.capacity() + size_of_val(&*entry.queues))
            .sum();
        let slots = deleted.deletions.capacity() * size_of::<Deletion>();
        let held = ids_and_queues + names + slots;
        assert!(held as u64 <= RETAINED_BYTES_BOUND, "{held}");
        assert_eq!(RETAINED_BYTES_BOUND, 6_946_816);
    }
}
