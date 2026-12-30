//! The sessions deleted since the daemon started, kept by the gate that a deletion holds.

use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard, TryLockError};
use std::time::Instant;

use host_runtime::model_execution::config::MAX_ROUTE_SESSION_BYTES;

use super::COMMIT_WAIT;
use crate::kernel_routes::wait_write_gate;

/// Ids the gate keeps. The session whose last deletion is the oldest leaves first.
pub(crate) const MAX_DELETED_SESSIONS: usize = 4096;
/// The ids of a full set, each as long as a route's session can be, and the queue's slots.
pub(super) const RETAINED_BYTES_BOUND: u64 =
    (MAX_DELETED_SESSIONS * (MAX_ROUTE_SESSION_BYTES + size_of::<(String, u64)>())) as u64;

/// The capture commit gate. `session.delete` holds it while it deletes the session's rows, the user's drop of waiting
/// messages while it writes, a delete of a project's
/// memory while it abandons the project's waiting messages, the restore of an archived one until the routes hold its time, and
/// every writer of a session's text or facts holds it while it writes, so that no deletion runs
/// between two writes of one hold. A `memory.capture` request and the checkpoint of a transform ask what
/// the gate guards whether their session is gone; the other writers ask fences of their own.
/// A publication or a deletion can hold it for long, and `memory.capture.next` hands out what waits meanwhile. What
/// keeps a source in the queue for that step is [`memory_store::MemoryStore::hold_unread_captures`].
///
/// Every holder takes a poisoned gate's guard and leaves the poison as it is, so the gate's own poison ends no
/// later holder. The ids stay whole, since [`DeletedSessions::insert`] is their one change and does not panic
/// partway. The stores and the memos that the gate orders stand under locks of their own: a panic that holds a
/// memo as well still ends the later users that report that memo's poison.
pub(crate) type CommitGate = Mutex<DeletedSessions>;

/// Waits for the gate for [`COMMIT_WAIT`], as long as a publication does. `None` behind that.
pub(crate) fn wait_commit_gate(gate: &CommitGate) -> Option<MutexGuard<'_, DeletedSessions>> {
    let began = Instant::now();
    wait_write_gate(&|| began.elapsed() >= COMMIT_WAIT, || {
        match gate.try_lock() {
            Ok(guard) => Some(guard),
            Err(TryLockError::Poisoned(held)) => Some(held.into_inner()),
            Err(TryLockError::WouldBlock) => None,
        }
    })
}

/// A session's id is added once the store has deleted its rows, in the same hold of the gate, and
/// is never taken out but to keep the bound: no host goes on with the id of a deleted session, and
/// a request that still names one is late or repeated. A daemon that starts again keeps none.
/// Beside each id stands the number of its last deletion, which rises from one to the next.
#[derive(Default)]
pub(crate) struct DeletedSessions(VecDeque<(String, u64)>);

impl DeletedSessions {
    /// A session that is deleted again is the newest once more.
    pub(super) fn insert(&mut self, session: &str, number: u64) {
        self.0.retain(|(deleted, _)| deleted != session);
        if self.0.len() == MAX_DELETED_SESSIONS {
            self.0.pop_front();
        }
        self.0.push_back((session.to_owned(), number));
    }

    /// Whether the gate still names this session as deleted.
    pub(crate) fn contains(&self, session: &str) -> bool {
        self.0.iter().any(|(deleted, _)| deleted == session)
    }

    /// Whether `session` was deleted behind the deletion with the number `last`. A full set that can have let go of a
    /// later one says yes.
    pub(crate) fn deleted_since(&self, session: &str, last: u64) -> bool {
        let let_go = self.0.len() == MAX_DELETED_SESSIONS
            && (self.0.front()).is_some_and(|(_, number)| *number > last + 1);
        let mut later = (self.0.iter().rev()).take_while(|(_, number)| *number > last);
        let_go || later.any(|(deleted, _)| deleted == session)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The wire document names 4,096, so the test does not take the number from the constant.
    #[test]
    fn the_last_4096_deleted_sessions_are_kept_and_one_deleted_again_is_the_newest() {
        let mut deleted = DeletedSessions::default();
        for index in 0..4096 {
            deleted.insert(&format!("session-{index}"), index + 1);
        }
        assert!(deleted.contains("session-0"));
        // It takes no second place and pushes none out.
        deleted.insert("session-0", 4097);
        assert!(deleted.contains("session-1"));
        deleted.insert("one-more", 4098);
        assert!(!deleted.contains("session-1"));
        for kept in ["session-0", "session-2", "one-more"] {
            assert!(deleted.contains(kept), "{kept}");
        }
        assert_eq!(deleted.0.len(), 4096);
    }

    #[test]
    fn a_deletion_counts_for_what_began_ahead_of_it_and_for_its_own_session() {
        let mut deleted = DeletedSessions::default();
        for (session, number) in [("a", 1), ("b", 2), ("a", 3)] {
            deleted.insert(session, number);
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
            deleted.insert(&format!("later-{number}"), number);
        }
        // The deletion of "a" with the number 3 has left the full set, which begins at 5.
        assert!(deleted.deleted_since("a", 2));
        assert!(!deleted.deleted_since("a", 4));
    }

    #[test]
    fn a_full_set_of_the_longest_ids_stays_within_its_declared_bytes() {
        let mut deleted = DeletedSessions::default();
        for index in 0..5000 {
            deleted.insert(&format!("{index:0>MAX_ROUTE_SESSION_BYTES$}"), index);
        }
        let ids: usize = deleted.0.iter().map(|(id, _)| id.capacity()).sum();
        let held = ids + deleted.0.capacity() * size_of::<(String, u64)>();
        assert!(held as u64 <= RETAINED_BYTES_BOUND, "{held}");
        assert_eq!(RETAINED_BYTES_BOUND, 1_179_648);
    }
}
