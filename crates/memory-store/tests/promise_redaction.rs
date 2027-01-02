//! The promise on stored text that `docs/promises.md` quotes, on one road into the Memory Store: a note with a condition,
//! written as the daemon's tool `eidnara_note` writes it and read back from the files that the store leaves.
//! `promises.json` names the test here as a rule. What the redaction takes out of a text is tested in
//! `crates/context-core/tests/promise_redaction.rs`. Every value is made up and joined at run time.

use std::collections::HashSet;

use memory_store::{FacadeMutationOutcome, MAX_DURABLE_TEXT_BYTES, MemoryStore, NoteWriteInput};

fn files_after(content: &str, condition: &str, tool_reply: bool) -> Vec<Vec<u8>> {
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
            let note = transaction.insert_project_note(NoteWriteInput {
                project_path: project,
                route_project_root: Some(route),
                session_id: Some(session),
                content,
                surface_condition: Some(condition),
                anchor_block_id: None,
                anchor_ordinal: None,
                compiled_provider: None,
                compiled_config: None,
                compiled_at: None,
                compile_status: None,
                now_ms: 1,
            })?;
            if !tool_reply {
                return Ok(b"{}".to_vec());
            }
            let text = format!(
                "Created conditional note #{}. MemoryClassifier will evaluate the condition during nightly runs:\n- Content: {}\n- Condition: {condition}",
                note.id, note.content
            );
            Ok(serde_json::json!({
                "content": [{ "type": "text", "text": text }],
                "isError": false,
            })
            .to_string()
            .into_bytes())
        },
    );
    assert!(matches!(written, Ok(FacadeMutationOutcome::Applied(_))));
    drop(store);
    let (mut files, mut paths) = (Vec::new(), vec![root]);
    while let Some(path) = paths.pop() {
        if path.is_dir() {
            let below = std::fs::read_dir(path).unwrap();
            paths.extend(below.map(|entry| entry.unwrap().path()));
        } else {
            files.push(std::fs::read(path).unwrap());
        }
    }
    files
}

/// Whether eight bytes in a row of `secret` stand in one of the files.
fn holds_a_part(files: &[Vec<u8>], secret: &str) -> bool {
    let parts: HashSet<&[u8]> = secret.as_bytes().windows(8).collect();
    let mut held = files.iter().flat_map(|bytes| bytes.windows(8));
    held.any(|held| parts.contains(held))
}

#[test]
fn a_note_is_redacted_before_it_is_in_the_stores_files() {
    let body = "q8Zt3Kp1Lm9Xw2Vb7Ny4Rc6Hd0Jf5Gs8".repeat(3);
    let secret = &body[..93];
    // In small letters, so that the keys to be found share no eight bytes with the secret.
    let plain = body[..32].to_lowercase();
    let [unknown, other] = ["lantern", "beacon"].map(|word| format!("{word}-{plain}"));
    // Said twice, since one of the two can lie over the end of a page in the store's file.
    let said = |key| format!("Sign in with sk-ant-api03-{secret}AA or with {key}. ").repeat(2);
    let (small, condition) = (said(&unknown), said(&other));
    let header = ["-----BEGIN ", "PRIVATE KEY-----"].concat();
    // Distinct digits, since a run of zeros such as `-0-0-0-0` also stands in ordinary labels.
    let private = "xoxs-7-3-9-F".repeat(5) + "-582";
    let dense = format!("{header}{private}KEY----- plain\n");
    let dense = dense.repeat((MAX_DURABLE_TEXT_BYTES - small.len()) / dense.len()) + &small;
    for (content, tool_reply) in [(small, true), (dense, false)] {
        let files = files_after(content.trim(), condition.trim(), tool_reply);
        let holds = |text: &str| {
            files.iter().any(|bytes| {
                bytes
                    .windows(text.len())
                    .any(|held| held == text.as_bytes())
            })
        };
        assert!(holds(&unknown), "no file holds the key {unknown}");
        assert!(holds(&other), "no file holds the key {other}");
        assert!(!holds_a_part(&files, secret));
        assert!(!holds_a_part(&files, &private));
    }
}
