//! What the contract's one class of confidentiality inside a workspace means to a host: which records of the memory that
//! a Bind or an entry of `reach` names are hidden where the memory's evidence made bytes `secret`, and which are not.

use std::path::Path;

use daemon::kernel_route_fixtures::intent;
use kernel::{DecisionEventPayload, DecisionEventSpec, KernelStore};
use portable_contract::BindRequest;
use portable_gateway::{Gateway, unmapped_root};
use serde_json::{Value, json};

use super::bytes_in_common::{NORMAL, SECRET, Workspace, bytes, stopped, write_own};
use super::label::{read, read_request};
use super::memory_off::checkout;
use super::reach::{bind_of, find_over, reach_of};
use super::{
    Daemon, bind_request, captured, decoded, find, handle_of, insert_decision, mapped, start,
};

/// A gateway behind one Bind.
struct Bound {
    gateway: Gateway,
    handle: String,
}

impl Bound {
    async fn new(daemon: &Daemon, bind: &BindRequest) -> Self {
        let mut gateway = daemon.gateway().with_clock(start);
        let handle = handle_of(&gateway.bind(bind).await);
        Self { gateway, handle }
    }

    /// The source and the key of each result of a Find of `query` over `sources`, each of which answered whole.
    async fn found(&self, sources: &[&str], query: &str) -> Vec<(String, String)> {
        let request = portable_contract::FindRequest {
            deadline_ms: 5000,
            ..find_over(&self.handle, sources, query, 32)
        };
        let answer = decoded(&find(&self.gateway, &request).await);
        let text = |value: &Value| value.as_str().unwrap().to_owned();
        let reports = answer["sources"].as_array().unwrap().iter();
        let reports: Vec<_> = reports
            .map(|report| (text(&report["source"]), text(&report["outcome"])))
            .collect();
        let whole = sources
            .iter()
            .map(|source| (source.to_string(), "complete".to_owned()));
        assert_eq!(reports, Vec::from_iter(whole), "{answer}");
        let results = answer["results"].as_array().unwrap().iter();
        results
            .map(|result| (text(&result["source"]), text(&result["key"])))
            .collect()
    }

    /// The answer of a Read of `key` in `source`, whose request id is the same for every key.
    async fn read(&self, source: &str, key: &str) -> Value {
        let mut request = read_request(&self.handle, key, 1);
        request.source = source.to_owned();
        decoded(&read(&self.gateway, &request).await)
    }

    /// Whether the binding is served the record `key` of `source`, whose summary holds its key: a Find then has it as its
    /// one result and a Read its content. Where it is not served, no Find has it and its Read is that of a key never
    /// written.
    async fn serves(&self, source: &str, key: &str) -> bool {
        let found = self.found(&[source], key).await;
        let read = self.read(source, key).await;
        if found == [(source.to_owned(), key.to_owned())] && read["outcome"] == "content" {
            return true;
        }
        assert_eq!((found, &read["outcome"]), (vec![], &json!("missing")));
        assert_eq!(read, self.read(source, "never-written").await);
        false
    }
}

/// Two workspace ids whose statements map one project, by its root and by a directory below it, name one memory: bytes
/// that one session of the project made `secret` hide the project's record of them from both. It rejects a class that is
/// the workspace id's or the stated directory's.
#[tokio::test]
async fn two_ids_and_two_directories_of_one_project_share_a_class() {
    let daemon = Daemon::start().await;
    let root = checkout(&daemon, "checkout");
    let below = root.join("crates/below");
    std::fs::create_dir_all(&below).unwrap();
    let project = Workspace::at(&daemon, "project", root.clone(), None).await;
    write_own(&[&project]).await;
    let shared = bytes("one project");
    project.hold("theirs", &shared, NORMAL).await;
    let bindings: [(&str, &Path); 2] = [("ws-root", &root), ("ws-below", &below)];
    for hidden in [false, true] {
        if hidden {
            project.ingest("stricter", &shared, SECRET).await;
        }
        for (id, directory) in bindings {
            let bound = Bound::new(&daemon, &mapped("b-1", id, directory)).await;
            assert_eq!(bound.serves("memory", "theirs").await, !hidden, "{id}");
            bound.gateway.close().await;
        }
    }
}

/// One binding whose `reach` maps two memories that hold the same bytes, `secret` in the first and `normal` in the
/// second: the first source hides its record, and the second serves its own beside it. It rejects a class across the
/// sources of a binding, and one across the store.
#[tokio::test]
async fn a_source_hides_by_its_own_memorys_class_alone() {
    let daemon = Daemon::start().await;
    let (first, second) = (
        Workspace::new(&daemon, "ws-first").await,
        Workspace::new(&daemon, "ws-second").await,
    );
    write_own(&[&first, &second]).await;
    let shared = bytes("two sources");
    second.hold("in-second", &shared, NORMAL).await;
    first.hold("in-first", &shared, SECRET).await;
    first.hold("plain", &bytes("one source"), NORMAL).await;
    let sources = ["first", "second"];
    let mut bound = Bound::new(&daemon, &bind_of("ws-own", &sources)).await;
    let entries = [("first", "ws-first"), ("second", "ws-second")];
    let reached = bound
        .gateway
        .reach(&reach_of(&bound.handle, &entries))
        .await;
    let reached = serde_json::to_value(reached).unwrap();
    assert_eq!(reached["outcome"], "reached", "{reached}");
    assert!(!bound.serves("first", "in-first").await);
    assert!(bound.serves("first", "plain").await);
    assert!(bound.serves("second", "in-second").await);
    // One Find over both, for a word that each of the three records holds.
    let mut found = bound.found(&sources, "heron").await;
    found.sort();
    let served = [("first", "plain"), ("second", "in-second")];
    assert_eq!(
        found,
        served.map(|(source, key)| (source.to_owned(), key.to_owned()))
    );
    bound.gateway.close().await;
}

/// Evidence that one principal of a workspace made `secret`, behind a record kept for that principal alone, hides the
/// other principal's record of the same bytes, one kept for that other alone and one of the workspace. It rejects a
/// class by the principal's scope.
#[tokio::test]
async fn one_principals_secret_hides_anothers_record() {
    let daemon = Daemon::start().await;
    let root = unmapped_root("ws-both");
    let alice = Workspace::at(&daemon, "ws-both", root.clone(), Some("alice")).await;
    let bob = Workspace::at(&daemon, "ws-both", root, Some("bob")).await;
    write_own(&[&bob]).await;
    let shared = bytes("two principals");
    bob.hold("of-all", &shared, NORMAL).await;
    let cites = json!({"evidence_id": "evidence-of-all", "principal_only": true});
    let own = insert_decision("of-bob", "The heron of-bob counts reeds.", cites);
    bob.commit("of-bob", own).await;
    let bind = BindRequest {
        operations: vec!["find".to_owned(), "read".to_owned()],
        ..bind_request("b-1", &[2], "ws-both", "bob")
    };
    for hidden in [false, true] {
        if hidden {
            alice.ingest("hers", &shared, SECRET).await;
            let cites = json!({"evidence_id": "evidence-hers", "principal_only": true});
            let hers = insert_decision("of-alice", "The heron of-alice counts reeds.", cites);
            alice.commit("of-alice", hers).await;
        }
        let bound = Bound::new(&daemon, &bind).await;
        for key in ["of-all", "of-bob"] {
            assert_eq!(bound.serves("memory", key).await, !hidden, "{key}");
        }
        bound.gateway.close().await;
    }
}

/// A captured memory's citation of its message is no evidence that hides it: where the message's bytes are `secret` in
/// the workspace, the memory is still found and read. The capture writes the memory, and the citation is laid in the
/// store as the capture of a harness's own messages lays it. A record that names the same bytes as its evidence is
/// hidden, which shows that the class stands.
#[tokio::test]
async fn a_captured_memory_is_served_beside_its_messages_secret_bytes() {
    let daemon = Daemon::start().await;
    captured::capture(&daemon).await;
    let alpha = Workspace::new(&daemon, "ws-alpha").await;
    alpha
        .hold("of-message", captured::STATED.as_bytes(), SECRET)
        .await;
    let state = stopped(daemon).await;
    let kernel = state.path().join("eidnara/context/kernel");
    let captured: String = rusqlite::Connection::open(kernel.join("kernel.sqlite"))
        .unwrap()
        .query_row(
            "SELECT decision_id FROM decisions WHERE instr(decision_payload,?1)>0",
            [captured::STATED],
            |row| row.get(0),
        )
        .unwrap();
    let store = KernelStore::open(&kernel).unwrap();
    let cited = store.commit(intent("citation"), |envelope| {
        let event = DecisionEventSpec {
            event_kind: "memory_capture_citation".to_owned(),
            payload: DecisionEventPayload {
                summary: "cites the captured source message block".to_owned(),
            },
            evidence_id: Some("evidence-of-message".to_owned()),
            recorded_at: 1,
        };
        envelope.append_decision_event(&captured, event)?;
        Ok(String::new())
    });
    cited.unwrap();
    drop(store);
    let daemon = Daemon::start_over(state).await;
    let bound = Bound::new(&daemon, &bind_request("b-1", &[1], "ws-alpha", "p-1")).await;
    let found = bound.found(&["memory"], "ninety").await;
    let [(_, key)] = &found[..] else {
        panic!("one captured memory, not {found:?}");
    };
    let read = bound.read("memory", key).await;
    assert_eq!(read["outcome"], "content", "{read}");
    assert_eq!(read["content"]["rationale"], captured::STATED);
    assert!(!bound.serves("memory", "of-message").await);
    bound.gateway.close().await;
}

/// A store on which an earlier build put another workspace's `secret` onto a workspace's rows, laid here by hand: a
/// record that stood stays hidden, and the workspace's next record on the same bytes is hidden too, also where it had
/// none on them. The other workspace's own record, and this one's on other bytes, are served. It rejects an exemption of
/// such rows.
#[tokio::test]
async fn a_class_that_an_earlier_build_left_hides_the_old_record_and_the_next() {
    let daemon = Daemon::start().await;
    let (with, without) = (bytes("with a record"), bytes("with none"));
    let other = Workspace::new(&daemon, "ws-other").await;
    write_own(&[&other]).await;
    other.hold("of-other", &with, NORMAL).await;
    let w = Workspace::new(&daemon, "ws-old").await;
    w.hold("old", &with, NORMAL).await;
    w.ingest("evidence-alone", &without, NORMAL).await;
    w.hold("plain", &bytes("no other's"), NORMAL).await;
    let state = stopped(daemon).await;
    let kernel = state.path().join("eidnara/context/kernel");
    let laid = rusqlite::Connection::open(kernel.join("kernel.sqlite"))
        .unwrap()
        .execute(
            "UPDATE evidence_meta SET sensitivity_class='secret'
             WHERE evidence_id IN ('evidence-old','evidence-evidence-alone')",
            [],
        );
    assert_eq!(laid.unwrap(), 2);
    drop(KernelStore::open(&kernel).unwrap());
    let daemon = Daemon::start_over(state).await;
    let w = Workspace::new(&daemon, "ws-old").await;
    w.hold("next", &with, NORMAL).await;
    w.hold("first", &without, NORMAL).await;
    let bound = Bound::new(&daemon, &bind_request("b-1", &[2], "ws-old", "p-1")).await;
    for (key, served) in [
        ("old", false),
        ("next", false),
        ("first", false),
        ("plain", true),
    ] {
        assert_eq!(bound.serves("memory", key).await, served, "{key}");
    }
    bound.gateway.close().await;
    let bound = Bound::new(&daemon, &bind_request("b-1", &[2], "ws-other", "p-1")).await;
    assert!(bound.serves("memory", "of-other").await);
    bound.gateway.close().await;
}

/// A record that an earlier build let cite another workspace's evidence, laid by hand, is served beside that evidence's
/// `normal`, and hidden once the other workspace alone makes the bytes `secret`. The workspace's record on its own
/// evidence of the same bytes stays. It rejects a build that serves the record by its own workspace's class alone.
#[tokio::test]
async fn a_record_on_another_workspaces_evidence_follows_its_class() {
    let daemon = Daemon::start().await;
    let shared = bytes("another workspace's evidence");
    let other = Workspace::new(&daemon, "ws-other").await;
    let w = Workspace::new(&daemon, "ws-old").await;
    write_own(&[&other, &w]).await;
    other.hold("of-other", &shared, NORMAL).await;
    w.hold("kept", &shared, NORMAL).await;
    w.hold("quoting", &bytes("replaced by hand"), NORMAL).await;
    let state = stopped(daemon).await;
    let kernel = state.path().join("eidnara/context/kernel/kernel.sqlite");
    let laid = rusqlite::Connection::open(kernel).unwrap().execute(
        "UPDATE decisions SET evidence_id='evidence-of-other' WHERE evidence_id='evidence-quoting'",
        [],
    );
    assert_eq!(laid.unwrap(), 1);
    let daemon = Daemon::start_over(state).await;
    let other = Workspace::new(&daemon, "ws-other").await;
    for stricter in [false, true] {
        if stricter {
            other.ingest("stricter", &shared, SECRET).await;
        }
        let bound = Bound::new(&daemon, &bind_request("b-1", &[2], "ws-old", "p-1")).await;
        assert_eq!(bound.serves("memory", "quoting").await, !stricter);
        assert!(bound.serves("memory", "kept").await, "{stricter}");
        bound.gateway.close().await;
    }
}
