//! The sessions deleted since the daemon started, kept by the gate that a deletion holds.

use std::collections::VecDeque;
use std::sync::Mutex;

/// Ids the gate keeps, each of at most 256 bytes. The oldest leaves first.
const MAX_DELETED_SESSIONS: usize = 4096;

/// The capture commit gate. `session.delete` holds it while it deletes the session's rows, and
/// every writer of a session's text or facts holds it while it writes, so that a writer runs whole
/// before a deletion or whole after it. What the gate guards tells the second writer that the
/// session is gone.
pub(crate) type CommitGate = Mutex<DeletedSessions>;

/// A session's id is added once the store has deleted its rows, in the same hold of the gate, and
/// is never taken out but to keep the bound: no host goes on with the id of a deleted session, and
/// a request that still names one is late or repeated. A daemon that starts again keeps none.
#[derive(Default)]
pub(crate) struct DeletedSessions(VecDeque<String>);

impl DeletedSessions {
    pub(super) fn insert(&mut self, session: &str) {
        if self.contains(session) {
            return;
        }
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

    #[test]
    fn the_oldest_deleted_session_leaves_at_the_bound() {
        let mut deleted = DeletedSessions::default();
        for index in 0..MAX_DELETED_SESSIONS {
            deleted.insert(&format!("session-{index}"));
        }
        // Deleted once more, a session takes no second place and pushes none out.
        deleted.insert("session-1");
        assert!(deleted.contains("session-0"));
        deleted.insert("one-more");
        assert!(!deleted.contains("session-0"));
        assert!(deleted.contains("session-1") && deleted.contains("one-more"));
        assert_eq!(deleted.0.len(), MAX_DELETED_SESSIONS);
    }
}
