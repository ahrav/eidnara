//! The promise on stored text that `docs/promises.md` quotes, on one road into the Memory Store: a note, read back from
//! the files that the store leaves. `promises.json` names the test here as a rule. What the redaction takes out of a text
//! is tested in `crates/context-core/tests/promise_redaction.rs`. Both values are made up and joined at run time.

use memory_store::{MemoryStore, NoteInput};

#[test]
fn a_note_is_redacted_before_it_is_in_the_stores_files() {
    let body = "q8Zt3Kp1Lm9Xw2Vb7Ny4Rc6Hd0Jf5Gs8".repeat(3);
    let known = format!("sk-ant-api03-{}AA", &body[..93]);
    let unknown = format!("lantern-{}", &body[..32]);
    let dir = tempfile::tempdir().unwrap();
    // The store opens no path that leads over a link.
    let root = dir.path().canonicalize().unwrap();
    let store = MemoryStore::open(&MemoryStore::test_descriptor(&root, "promise")).unwrap();
    let note = NoteInput {
        project_path: "project",
        route_project_root: None,
        session_id: "session",
        content: &format!("Sign in with {known} or with {unknown}."),
        surface_condition: None,
        anchor_block_id: None,
        now_ms: 1,
    };
    store.insert_note(note).unwrap();
    drop(store);
    let files = std::fs::read_dir(&root).unwrap();
    let files = files
        .map(|file| file.unwrap().path())
        .filter(|path| path.is_file());
    let bytes = files.flat_map(|path| std::fs::read(path).unwrap());
    let bytes: Vec<u8> = bytes.collect();
    let holds = |text: &str| {
        let text = text.as_bytes();
        bytes.windows(text.len()).any(|held| held == text)
    };
    assert!(holds(&unknown), "the note is in no file of the store");
    assert!(!holds(&known));
}
