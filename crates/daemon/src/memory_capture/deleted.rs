//! The sessions deleted since the daemon started, kept by the gate that a deletion holds.

use std::collections::VecDeque;
use std::sync::Mutex;

use host_runtime::model_execution::config::MAX_ROUTE_SESSION_BYTES;

/// Ids the gate keeps. The session whose last deletion is the oldest leaves first.
const MAX_DELETED_SESSIONS: usize = 4096;
/// The ids of a full set, each as long as a route's session can be, and the queue's slots.
pub(super) const RETAINED_BYTES_BOUND: u64 =
    (MAX_DELETED_SESSIONS * (MAX_ROUTE_SESSION_BYTES + size_of::<String>())) as u64;

/// The capture commit gate. `session.delete` holds it while it deletes the session's rows, and
/// every writer of a session's text or facts holds it while it writes, so that no deletion runs
/// between two writes of one hold. A `memory.capture` request and the checkpoint of a transform ask what
/// the gate guards whether their session is gone; the other writers ask fences of their own.
/// `memory.capture.next` holds it from its last question to the queue until it has handed the work out, and a drop
/// of what waits holds it for its write. So neither a drop nor a deletion ends between that question and the hand-out.
///
/// Every holder takes a poisoned gate's guard and leaves the poison as it is, so the gate's own poison ends no
/// later holder. The ids stay whole, since [`DeletedSessions::insert`] is their one change and does not panic
/// partway. The stores and the memos that the gate orders stand under locks of their own: a panic that holds a
/// memo as well still ends the later users that report that memo's poison.
pub(crate) type CommitGate = Mutex<DeletedSessions>;

/// A session's id is added once the store has deleted its rows, in the same hold of the gate, and
/// is never taken out but to keep the bound: no host goes on with the id of a deleted session, and
/// a request that still names one is late or repeated. A daemon that starts again keeps none.
#[derive(Default)]
pub(crate) struct DeletedSessions(VecDeque<String>);

impl DeletedSessions {
    /// A session that is deleted again is the newest once more.
    pub(super) fn insert(&mut self, session: &str) {
        self.0.retain(|deleted| deleted != session);
        if self.0.len() == MAX_DELETED_SESSIONS {
            self.0.pop_front();
        }
        self.0.push_back(session.to_owned());
    }

    pub(super) fn contains(&self, session: &str) -> bool {
        self.0.iter().any(|deleted| deleted == session)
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
            deleted.insert(&format!("session-{index}"));
        }
        assert!(deleted.contains("session-0"));
        // It takes no second place and pushes none out.
        deleted.insert("session-0");
        assert!(deleted.contains("session-1"));
        deleted.insert("one-more");
        assert!(!deleted.contains("session-1"));
        for kept in ["session-0", "session-2", "one-more"] {
            assert!(deleted.contains(kept), "{kept}");
        }
        assert_eq!(deleted.0.len(), 4096);
    }

    #[test]
    fn a_full_set_of_the_longest_ids_stays_within_its_declared_bytes() {
        let mut deleted = DeletedSessions::default();
        for index in 0..5000 {
            deleted.insert(&format!("{index:0>MAX_ROUTE_SESSION_BYTES$}"));
        }
        let ids: usize = deleted.0.iter().map(String::capacity).sum();
        let held = ids + deleted.0.capacity() * size_of::<String>();
        assert!(held as u64 <= RETAINED_BYTES_BOUND, "{held}");
        assert_eq!(RETAINED_BYTES_BOUND, 1_146_880);
    }
}
