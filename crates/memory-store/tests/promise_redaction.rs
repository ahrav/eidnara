//! The promise on stored text that `docs/promises.md` quotes, on one road into the Memory Store: a note with a condition,
//! written as the daemon's tool `eidnara_note` writes it and read back from the files that the store leaves.
//! `promises.json` names the test here as a rule. What the redaction takes out of a text is tested in
//! `crates/context-core/tests/promise_redaction.rs`. Every value is made up and joined at run time.

use memory_store::{FacadeMutationOutcome, MAX_DURABLE_TEXT_BYTES, MemoryStore, NoteWriteInput};

#[test]
fn a_note_is_redacted_before_it_is_in_the_stores_files() {
    let body = "q8Zt3Kp1Lm9Xw2Vb7Ny4Rc6Hd0Jf5Gs8".repeat(3);
    let known = format!("sk-ant-api03-{}AA", &body[..93]);
    let [unknown, other] = ["lantern", "beacon"].map(|word| format!("{word}-{}", &body[..32]));
    // Said twice, since one of the two can lie over the end of a page in the store's file.
    let said = |key: &str| format!("Sign in with {known} or with {key}. ").repeat(2);
    // So many private keys use up the budget that a scan has outside of a transaction, and one mark would take the place of
    // the whole content. The transaction's scan has a larger budget and keeps what stands behind them.
    let header = ["-----BEGIN ", "PRIVATE KEY-----"].concat();
    let inner = "xoxs-0-0-0-0".repeat(5);
    let dense = format!("{header}{inner}-000KEY----- plain\n");
    let last = said(&unknown);
    let content = dense.repeat((MAX_DURABLE_TEXT_BYTES - last.len()) / dense.len()) + &last;
    let condition = said(&other);
    let dir = tempfile::tempdir().unwrap();
    // The store opens no path that leads over a link.
    let root = dir.path().canonicalize().unwrap();
    let store = MemoryStore::open(&MemoryStore::test_descriptor(&root, "promise")).unwrap();
    let (route, project, session) = ("route", "project", "session");
    let written = store.with_facade_command(
        route,
        project,
        "notes",
        session,
        "eidnara_note",
        "write",
        Some("command"),
        |transaction| {
            transaction.insert_project_note(NoteWriteInput {
                project_path: project,
                route_project_root: Some(route),
                session_id: Some(session),
                content: &content,
                surface_condition: Some(&condition),
                anchor_block_id: None,
                anchor_ordinal: None,
                compiled_provider: None,
                compiled_config: None,
                compiled_at: None,
                compile_status: None,
                now_ms: 1,
            })?;
            Ok(b"{}".to_vec())
        },
    );
    assert!(matches!(written, Ok(FacadeMutationOutcome::Applied(_))));
    drop(store);
    let (mut bytes, mut paths) = (Vec::new(), vec![root]);
    while let Some(path) = paths.pop() {
        if path.is_dir() {
            let below = std::fs::read_dir(path).unwrap();
            paths.extend(below.map(|entry| entry.unwrap().path()));
        } else {
            bytes.extend(std::fs::read(path).unwrap());
        }
    }
    let holds = |text: &str| {
        let text = text.as_bytes();
        bytes.windows(text.len()).any(|held| held == text)
    };
    assert!(holds(&unknown), "the content is not stored whole");
    assert!(holds(&other), "the condition is not stored whole");
    assert!(!holds(&known));
}
