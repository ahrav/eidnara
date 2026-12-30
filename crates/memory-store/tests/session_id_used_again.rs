//! What a session's delete leaves for a session that is opened under the same id.
//!
//! A test of the outside seat h310 (explore, fields) of campaign eid-1, on the seat's own branch: it fails on the
//! default branch at 2879a1446, and the request `OUTSIDE-explore-deleted-session-id-used-again` holds the run of a
//! real build that it stands for.

use memory_store::{FacadeMutationOutcome, MemoryStore};

/// One command of the note tool under the session `s` and the command id `c`, whose mutation answers `answer`.
fn command(store: &MemoryStore, answer: &'static str) -> FacadeMutationOutcome {
    store
        .with_facade_command(
            "/project",
            "/project",
            "notes",
            "s",
            "eidnara_note",
            "write",
            Some("c"),
            |_| Ok(answer.as_bytes().to_vec()),
        )
        .expect("the command is answered")
}

fn applied(answer: &str) -> FacadeMutationOutcome {
    FacadeMutationOutcome::Applied(answer.as_bytes().to_vec())
}

/// Behind the delete of its session a command is a first command. Inside one life of the session a repeat is
/// answered from the ledger and its mutation does not run, which is what the ledger is for. The session is then
/// deleted, and a session of the same id sends a command under the same command id, as a host does that counts its
/// sessions and its calls from one: its mutation runs and its own answer comes back. It rejects a ledger whose rows
/// outlive the delete of their session, under which the second session is given the first one's answer ("Saved
/// session note #1.") and its note is never written.
#[test]
fn a_command_behind_its_sessions_delete_is_a_first_command() {
    let dir = tempfile::tempdir().expect("a directory");
    let store = MemoryStore::open_for_test(dir.path(), "session-id-used-again");
    let (first, second) = (r#"{"text":"first"}"#, r#"{"text":"second"}"#);
    assert_eq!(command(&store, first), applied(first));
    assert_eq!(
        command(&store, r#"{"text":"a repeat"}"#),
        FacadeMutationOutcome::Duplicate(first.as_bytes().to_vec()),
        "inside one life of the session a repeat is answered from the ledger"
    );
    store
        .delete_session("s", "/project")
        .expect("the session is deleted");
    assert_eq!(
        command(&store, second),
        applied(second),
        "a session of the same id behind the delete is answered for the deleted one"
    );
}
