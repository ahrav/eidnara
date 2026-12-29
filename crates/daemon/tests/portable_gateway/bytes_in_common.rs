//! What a workspace is answered about bytes that another workspace on its data root holds too, or alone, beside a control
//! that keeps each workspace on a data root of its own. One record is read through fifteen cells: `kernel.read` by id
//! on its three surfaces, the first page of one of them, the record's evidence row by id, four egress decisions, two
//! batch verdicts, and Find and Read under both versions of the contract.

use std::path::PathBuf;

use daemon::kernel_route_fixtures::{
    egress_request, eligibility_request, ingest_begin_request, ingest_finish_request,
    ingest_page_request, intent, read_request, sha256_hex,
};
use kernel::{
    ArtifactDeletionIdentity, ArtifactDeletionKind, ArtifactDeletionRequest, KernelStore,
};
use portable_contract::ReadRequest;
use portable_gateway::unmapped_root;
use serde_json::{Value, json};

use super::find::find_request;
use super::{Daemon, bind_request, decoded, find, handle_of, insert_decision, start};
use crate::support::direct_host::request_json;

const SESSION: &str = "asking-session";

/// One workspace on one fixture daemon.
struct Workspace<'a> {
    daemon: &'a Daemon,
    name: &'static str,
    root: PathBuf,
}

/// Each cell's name and its answer.
type Cells = Vec<(String, String)>;

/// The stricter class, what stands, and what [`Workspace::reads`] answers then.
type State = (&'static str, String, (Cells, Vec<Value>));

impl<'a> Workspace<'a> {
    fn new(daemon: &'a Daemon, name: &'static str) -> Self {
        let root = unmapped_root(name);
        Self { daemon, name, root }
    }

    async fn call(&self, request: Value) -> Value {
        let route = self.daemon.route(&self.root, "opencode", SESSION).await;
        let answer = request_json(&self.daemon.client, route, request).await;
        let closed = self.daemon.client.close_route(route).await;
        closed.expect("route closes");
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
        answer
    }

    /// Ingests `bytes` as the evidence `evidence-{record}`, declared at `class`, and returns their digest.
    async fn ingest(&self, record: &str, bytes: &[u8], class: &str) -> String {
        let route = self.daemon.route(&self.root, "opencode", SESSION).await;
        let mut begin = ingest_begin_request(&self.root, SESSION, record, bytes, 1);
        begin["request"]["domain_id"] = json!("memory");
        begin["request"]["asserted_sensitivity"] = json!(class);
        for request in [
            begin,
            ingest_page_request(&self.root, SESSION, record, 0, bytes),
            ingest_finish_request(&self.root, SESSION, record),
        ] {
            let answer = request_json(&self.daemon.client, route, request).await;
            assert_eq!(answer["state"]["kind"], "available", "{record}: {answer}");
        }
        let closed = self.daemon.client.close_route(route).await;
        closed.expect("route closes");
        sha256_hex(bytes)
    }

    async fn commit(&self, key: &str, operation: Value) {
        self.daemon.commit(&self.root, key, vec![operation]).await;
    }

    /// Ingests `bytes` at `class` and writes the memory `record` that cites them.
    async fn hold(&self, record: &str, bytes: &[u8], class: &str) -> String {
        let digest = self.ingest(record, bytes, class).await;
        let cites = json!({"evidence_id": format!("evidence-{record}")});
        let summary = format!("The heron of {record} counts reeds.");
        self.commit(record, insert_decision(record, &summary, cites))
            .await;
        digest
    }

    /// The four egress decisions and the two batch verdicts for `digest` under the memory `owner`.
    async fn asks(&self, owner: &str, digest: &str) -> Cells {
        let mut cells = Cells::new();
        for destination in ["local", "remote"] {
            for asserted in ["normal", "sensitive"] {
                let request =
                    egress_request(&self.root, SESSION, digest, destination, asserted, owner);
                let answer = self.call(request).await;
                let cell = format!("egress {destination} {asserted}");
                cells.push((cell, answer["decision"].to_string()));
            }
            let candidate =
                json!({"object_id": owner, "source_revision": 1, "artifact_digest": digest});
            let request = eligibility_request(&self.root, SESSION, destination, vec![candidate]);
            let answer = self.call(request).await;
            let verdict = &answer["verdicts"][0]["verdict"];
            cells.push((format!("batch {destination}"), verdict.to_string()));
        }
        cells
    }

    /// A read of `object_id` alone on `surface`: no row, or the row's class, visibility and label.
    async fn row(&self, surface: &str, object_id: &str) -> String {
        let mut request = read_request(&self.root, SESSION, surface, None);
        request["object_ids"] = json!([object_id]);
        let read = self.call(request).await;
        match read["rows"].as_array().and_then(|rows| rows.first()) {
            Some(row) => format!(
                "{} {} labeled={}",
                row["object"]["sensitivity"], row["visibility"], row["labeled"]
            ),
            None => "no row".to_owned(),
        }
    }

    /// The fifteen cells of the memory `record`, which cites the bytes of `digest`, and the whole answers behind the
    /// last four, the gateway's.
    async fn reads(&self, record: &str, digest: &str) -> (Cells, Vec<Value>) {
        let mut answers = Vec::new();
        let mut cells = Cells::new();
        for surface in ["explicit_search", "auto_search", "auto_inject"] {
            cells.push((format!("read {surface}"), self.row(surface, record).await));
        }
        let page = read_request(&self.root, SESSION, "explicit_search", None);
        let page = self.call(page).await;
        let rows = page["rows"].as_array().unwrap();
        let listed = rows.iter().any(|row| row["object"]["object_id"] == record);
        cells.push(("page".to_owned(), format!("listed={listed}")));
        let evidence = format!("evidence-object-{record}");
        let evidence = self.row("explicit_search", &evidence).await;
        cells.push(("evidence row".to_owned(), evidence));
        cells.extend(self.asks(record, digest).await);
        for version in [1, 2] {
            let mut gateway = self.daemon.gateway().with_clock(start);
            let bind = bind_request("b-1", &[version], self.name, "p-1");
            let handle = handle_of(&gateway.bind(&bind).await);
            let found = find(&gateway, &find_request(&handle, record, 8)).await;
            let found = decoded(&found);
            let results = found["results"].as_array().unwrap();
            let listed = results.iter().any(|result| result["key"] == record);
            cells.push((format!("Find v{version}"), format!("found={listed}")));
            answers.push(found);
            let request = ReadRequest {
                request_id: "r-1".to_owned(),
                handle,
                source: "memory".to_owned(),
                key: record.to_owned(),
                revision: 1,
                deadline_ms: 5000,
            };
            let read = gateway.read(&request, start()).await;
            let read = serde_json::to_value(&read).unwrap();
            cells.push((format!("Read v{version}"), read["outcome"].to_string()));
            answers.push(read);
            gateway.close().await;
        }
        assert_eq!(cells.len(), 15);
        (cells, answers)
    }
}

/// Made-up bytes for the case `tag`.
fn bytes(tag: &str) -> Vec<u8> {
    format!("Made-up bytes, case {tag}: a heron counts nine reeds at dusk.\n").into_bytes()
}

/// The cells of each state in which both workspaces hold the bytes, or held them, with the stricter class of the two:
/// `w` declares them `normal` and `x` at that class, with `w` ahead and then with `x` ahead. The cells are `w`'s.
async fn held_by_both(w: &Workspace<'_>, x: &Workspace<'_>) -> Vec<State> {
    let mut states = Vec::new();
    for (class, _) in BY_CLASS {
        for order in ["behind", "ahead"] {
            let tag = format!("{class}-{order}");
            let (record, theirs) = (format!("w-{tag}"), format!("x-{tag}"));
            let shared = bytes(&tag);
            if order == "ahead" {
                x.hold(&theirs, &shared, class).await;
            }
            let digest = w.hold(&record, &shared, "normal").await;
            if order == "behind" {
                x.hold(&theirs, &shared, class).await;
            }
            let mut read = async |record: &str, state: &str| {
                let cells = w.reads(record, &digest).await;
                states.push((class, format!("{tag}, {record}: {state}"), cells));
            };
            read(&record, "the other holds them").await;
            let retire = json!({"op": "retire_decision", "object_id": theirs});
            x.commit(&format!("retire-{tag}"), retire).await;
            read(&record, "the other retired its record").await;
            let erase = json!({"op": "erase_decision", "object_id": theirs, "operator_id": "test"});
            x.commit(&format!("erase-{tag}"), erase).await;
            read(&record, "the other erased its record").await;
            let again = format!("w-again-{tag}");
            w.hold(&again, &shared, "normal").await;
            read(&record, "declared normal again").await;
            read(&again, "declared normal again").await;
        }
    }
    states
}

/// The digests of bytes that `x` alone holds, by what is held of them. The last are to be purged.
async fn held_by_one(x: &Workspace<'_>) -> Vec<(&'static str, String)> {
    let mut digests = Vec::new();
    for (tag, class) in [
        ("normal", "normal"),
        ("sensitive", "sensitive"),
        ("secret", "secret"),
        ("purged", "normal"),
    ] {
        let alone = bytes(&format!("{tag} alone"));
        digests.push((tag, x.hold(&format!("x-alone-{tag}"), &alone, class).await));
    }
    digests
}

/// `daemon`, started again over its data root behind an operator's purge of `digest`, for which no route has a call.
async fn purged(daemon: Daemon, digest: &str) -> Daemon {
    let Daemon {
        fixture,
        client,
        _state,
        ..
    } = daemon;
    client.close().await.expect("client closes");
    fixture.shutdown();
    let store = KernelStore::open(_state.path().join("eidnara/context/kernel")).unwrap();
    let purged = store.delete_artifact(ArtifactDeletionRequest {
        intent: intent("purge"),
        identity: ArtifactDeletionIdentity::Digest(digest.to_owned()),
        kind: ArtifactDeletionKind::Purge,
        operator_id: Some("operator".to_owned()),
        target_locator: Some("incident://made-up".to_owned()),
        reason: Some("purged".to_owned()),
        deleted_at: 1,
    });
    purged.unwrap();
    drop(store);
    Daemon::start_over(_state).await
}

/// The cells that differ from the control's, by what the other workspace declared the bytes at: the cell, its answer on
/// the one data root, and the control's. An ingest writes the strictest class declared of the bytes onto each row of
/// them, whoever holds it, so the workspace that declared them `normal` reads the other's class; it does so still where
/// the other's record has ended. The milestone's next ticket ends these.
const BY_CLASS: [(&str, &[[&str; 3]]); 2] = [
    (
        "sensitive",
        &[
            [
                "read explicit_search",
                r#""sensitive" "labeled" labeled=true"#,
                r#""normal" "labeled" labeled=true"#,
            ],
            [
                "egress local normal",
                r#"{"refused":"under_declared"}"#,
                r#""allowed""#,
            ],
            [
                "egress remote normal",
                r#"{"refused":"under_declared"}"#,
                r#""allowed""#,
            ],
            [
                "egress remote sensitive",
                r#"{"refused":"sensitive_remote"}"#,
                r#""allowed""#,
            ],
            ["batch remote", r#""provider_sensitive""#, r#""ok""#],
        ],
    ),
    (
        "secret",
        &[
            [
                "read explicit_search",
                "no row",
                r#""normal" "labeled" labeled=true"#,
            ],
            ["page", "listed=false", "listed=true"],
            [
                "egress local normal",
                r#"{"refused":"secret"}"#,
                r#""allowed""#,
            ],
            [
                "egress local sensitive",
                r#"{"refused":"secret"}"#,
                r#""allowed""#,
            ],
            ["batch local", r#""provider_sensitive""#, r#""ok""#],
            [
                "egress remote normal",
                r#"{"refused":"secret"}"#,
                r#""allowed""#,
            ],
            [
                "egress remote sensitive",
                r#"{"refused":"secret"}"#,
                r#""allowed""#,
            ],
            ["batch remote", r#""provider_sensitive""#, r#""ok""#],
            ["Find v1", "found=false", "found=true"],
            ["Read v1", r#""missing""#, r#""content""#],
            ["Find v2", "found=false", "found=true"],
            ["Read v2", r#""missing""#, r#""content""#],
        ],
    ),
];

/// The cells that no workspace is ever served: an automatic surface shows no memory that a route wrote, and an evidence
/// row was never admitted.
const NO_ROW: [&str; 3] = ["read auto_search", "read auto_inject", "evidence row"];

/// Two workspaces on one data root, held against a data root each. Where both hold the bytes, or held them, the cells
/// of [`BY_CLASS`] differ in each state and no other does, and a Find or a Read that is none of them answers alike word
/// for word. About bytes that the other workspace alone holds, in each
/// class and behind a purge, no answer of the egress decision or the batch differs from the control's, whose daemon was
/// never sent them. The owner asked under there cites nothing, so it is the batch that reads the facts.
#[tokio::test]
async fn two_projects_on_one_data_root_are_held_against_a_data_root_each() {
    let shared = Daemon::start().await;
    let (alone_w, alone_x) = (Daemon::start().await, Daemon::start().await);
    let w = Workspace::new(&shared, "ws-w");
    let x = Workspace::new(&shared, "ws-x");
    let control_w = Workspace::new(&alone_w, "ws-w");
    let control_x = Workspace::new(&alone_x, "ws-x");
    for workspace in [&w, &x, &control_w, &control_x] {
        let id = format!("own-{}", workspace.name);
        let own = insert_decision(&id, "cites nothing", json!({}));
        workspace.commit(&id, own).await;
    }
    let together = held_by_both(&w, &x).await;
    let apart = held_by_both(&control_w, &control_x).await;
    let mut report = String::new();
    for ((class, state, (one, answers)), (_, _, (each, control))) in together.iter().zip(&apart) {
        let gateways = one.iter().zip(each).skip(one.len() - answers.len());
        for ((one, each), (answer, control)) in gateways.zip(answers.iter().zip(control)) {
            if one == each && answer != control {
                report += &format!("{state}, {}: {answer}, not {control}\n", one.0);
            }
        }
        let differing: Vec<[&str; 3]> = one
            .iter()
            .zip(each)
            .filter(|(one, each)| one != each)
            .map(|((cell, one), (_, each))| [cell.as_str(), one, each])
            .collect();
        for (cell, answer) in each {
            assert_eq!(
                NO_ROW.contains(&cell.as_str()),
                answer == "no row",
                "{cell}"
            );
        }
        let (_, expected) = BY_CLASS.iter().find(|(named, _)| named == class).unwrap();
        if differing != *expected {
            report += &format!("{state}: {differing:?}\n");
        }
    }

    let theirs = held_by_one(&x).await;
    let shared = purged(shared, &theirs[3].1).await;
    let w = Workspace::new(&shared, "ws-w");
    let nobodys = [
        ("egress local normal", r#"{"refused":"wrong_scope"}"#),
        ("egress local sensitive", r#"{"refused":"wrong_scope"}"#),
        ("batch local", r#""ok""#),
        ("egress remote normal", r#"{"refused":"unknown_sensitive"}"#),
        (
            "egress remote sensitive",
            r#"{"refused":"unknown_sensitive"}"#,
        ),
        ("batch remote", r#""provider_sensitive""#),
    ]
    .map(|(cell, answer)| (cell.to_owned(), answer.to_owned()));
    for (held, digest) in &theirs {
        let control = control_w.asks("own-ws-w", digest).await;
        assert_eq!(control, nobodys);
        let one = w.asks("own-ws-w", digest).await;
        if one != control {
            report += &format!("{held}, held by the other alone: {one:?}\n");
        }
    }
    assert!(report.is_empty(), "{report}");
}
