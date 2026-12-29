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
use portable_gateway::unmapped_root;
use serde_json::{Value, json};

use super::find::find_request;
use super::{
    ClientRoute, Daemon, bind_request, decoded, find, handle_of, insert_decision, label, scope_of,
    start,
};
use crate::support::direct_host::request_json;

const SESSION: &str = "asking-session";

/// One workspace on one fixture daemon, with the route that its requests go through.
struct Workspace<'a> {
    daemon: &'a Daemon,
    name: &'static str,
    root: PathBuf,
    route: ClientRoute,
}

/// Each cell's name and its answer.
type Cells = Vec<(String, String)>;

/// Who declared the bytes at the stricter class, that class, what stands, and what [`Workspace::reads`] answers then.
type State = (&'static str, &'static str, String, (Cells, Vec<Value>));

impl<'a> Workspace<'a> {
    async fn new(daemon: &'a Daemon, name: &'static str) -> Self {
        let root = unmapped_root(name);
        let route = daemon.route(&root, "opencode", SESSION).await;
        Self {
            daemon,
            name,
            root,
            route,
        }
    }

    async fn call(&self, request: Value) -> Value {
        let answer = request_json(&self.daemon.client, self.route, request).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
        answer
    }

    /// Ingests `bytes` as the evidence `evidence-{record}`, declared at `class`, and returns their digest.
    async fn ingest(&self, record: &str, bytes: &[u8], class: &str) -> String {
        let mut begin = ingest_begin_request(&self.root, SESSION, record, bytes, 1);
        begin["request"]["domain_id"] = json!("memory");
        begin["request"]["asserted_sensitivity"] = json!(class);
        for request in [
            begin,
            ingest_page_request(&self.root, SESSION, record, 0, bytes),
            ingest_finish_request(&self.root, SESSION, record),
        ] {
            self.call(request).await;
        }
        sha256_hex(bytes)
    }

    async fn commit(&self, key: &str, operation: Value) {
        let operations = vec![operation];
        self.daemon
            .commit_through(self.route, &self.root, SESSION, key, operations)
            .await;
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
            let [verdict] = answer["verdicts"].as_array().unwrap().as_slice() else {
                panic!("one verdict for one candidate: {answer}");
            };
            assert_eq!(verdict["object_id"], owner);
            let verdict = verdict["verdict"].to_string();
            cells.push((format!("batch {destination}"), verdict));
        }
        cells
    }

    /// A read of `object_id` alone on `surface`: no row, or the row's class, visibility and label.
    async fn row(&self, surface: &str, object_id: &str) -> String {
        let mut request = read_request(&self.root, SESSION, surface, None);
        request["object_ids"] = json!([object_id]);
        let read = self.call(request).await;
        match read["rows"].as_array().unwrap().as_slice() {
            [] => "no row".to_owned(),
            [row] => {
                assert_eq!(row["object"]["object_id"], object_id);
                format!(
                    "{} {} labeled={}",
                    row["object"]["sensitivity"], row["visibility"], row["labeled"]
                )
            }
            _ => panic!("one row at most for one id: {read}"),
        }
    }

    /// The fifteen cells of the memory `record`, which cites the bytes of `digest`, and the whole answers behind the
    /// last four, the gateway's. No page and no Find names a record of another workspace, and each Find is complete,
    /// whatever the cells read.
    async fn reads(&self, record: &str, digest: &str) -> (Cells, Vec<Value>) {
        let mut answers = Vec::new();
        let mut cells = Cells::new();
        for surface in ["explicit_search", "auto_search", "auto_inject"] {
            cells.push((format!("read {surface}"), self.row(surface, record).await));
        }
        let page = read_request(&self.root, SESSION, "explicit_search", None);
        let page = self.call(page).await;
        let rows = page["rows"].as_array().unwrap();
        let own = scope_of(&self.root);
        assert!(rows.iter().all(|row| row["scope_id"] == own), "{page}");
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
            let base = format!("own-{}", self.name);
            let prefix = format!("{}-", &self.name["ws-".len()..]);
            for result in results {
                let key = result["key"].as_str().unwrap();
                assert!(key.starts_with(&prefix) || key == base, "{found}");
            }
            assert_eq!(found["sources"][0]["outcome"], "complete", "{found}");
            let listed = results.iter().any(|result| result["key"] == record);
            cells.push((format!("Find v{version}"), format!("found={listed}")));
            answers.push(found);
            let request = label::read_request(&handle, record, 1);
            let read = decoded(&label::read(&gateway, &request).await);
            cells.push((format!("Read v{version}"), read["outcome"].to_string()));
            answers.push(read);
            gateway.close().await;
        }
        (cells, answers)
    }
}

/// Made-up bytes for the case `tag`.
fn bytes(tag: &str) -> Vec<u8> {
    format!("Made-up bytes, case {tag}: a heron counts nine reeds at dusk.\n").into_bytes()
}

/// The cells of each state in which both workspaces hold the bytes, or held them: one declares them `normal` and the
/// other at a stricter class, with `w` ahead and then with `x` ahead. The cells are `w`'s. Those in which `w` is the
/// stricter come first: a memory of `w` that `x`'s stricter class hides would be missing from a later Find of `w`, and
/// that whole answer would differ from the control's.
async fn held_by_both(w: &Workspace<'_>, x: &Workspace<'_>) -> Vec<State> {
    let mut states = Vec::new();
    for (stricter, class) in [
        ("w", "sensitive"),
        ("w", "secret"),
        ("x", "sensitive"),
        ("x", "secret"),
    ] {
        let (ours, others) = if stricter == "w" {
            (class, "normal")
        } else {
            ("normal", class)
        };
        for order in ["behind", "ahead"] {
            let tag = format!("{stricter}-{class}-{order}");
            let (record, theirs) = (format!("w-{tag}"), format!("x-{tag}"));
            let shared = bytes(&tag);
            if order == "ahead" {
                x.hold(&theirs, &shared, others).await;
            }
            let digest = w.hold(&record, &shared, ours).await;
            if order == "behind" {
                x.hold(&theirs, &shared, others).await;
            }
            let mut read = async |record: &str, state: &str| {
                let cells = w.reads(record, &digest).await;
                states.push((stricter, class, format!("{tag}, {record}: {state}"), cells));
            };
            read(&record, "the other holds them").await;
            let retire = json!({"op": "retire_decision", "object_id": theirs});
            x.commit(&format!("retire-{tag}"), retire).await;
            read(&record, "the other retired its record").await;
            let erase = json!({"op": "erase_decision", "object_id": theirs, "operator_id": "test"});
            x.commit(&format!("erase-{tag}"), erase).await;
            read(&record, "the other erased its record").await;
            let again = format!("w-again-{tag}");
            w.hold(&again, &shared, ours).await;
            read(&record, "declared again").await;
            read(&again, "declared again").await;
        }
    }
    states
}

/// The digests of bytes that `x` alone holds, by what is held of them.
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
/// the other's record has ended. The milestone's next ticket ends these. The first of the two answers is that of a
/// workspace which declared the bytes at that class itself, on either data root.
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

/// Two workspaces on one data root, held against a data root each. Where both hold the bytes, or held them, and the
/// other declared the stricter class, the cells of [`BY_CLASS`] differ in each state and no other does; where the reader
/// declared it, none does. A Find or a Read that is none of them answers alike word for word. About bytes that the
/// other workspace alone holds, in each class and behind a purge, no answer of the egress decision or the batch differs
/// from the control's, whose daemon was never sent them. The owner asked under there cites nothing, so it is the batch
/// that reads the facts.
#[tokio::test]
async fn two_projects_on_one_data_root_are_held_against_a_data_root_each() {
    let shared = Daemon::start().await;
    let (alone_w, alone_x) = (Daemon::start().await, Daemon::start().await);
    let w = Workspace::new(&shared, "ws-w").await;
    let x = Workspace::new(&shared, "ws-x").await;
    let control_w = Workspace::new(&alone_w, "ws-w").await;
    let control_x = Workspace::new(&alone_x, "ws-x").await;
    for workspace in [&w, &x, &control_w, &control_x] {
        let id = format!("own-{}", workspace.name);
        let own = insert_decision(&id, "cites nothing", json!({}));
        workspace.commit(&id, own).await;
    }
    let together = held_by_both(&w, &x).await;
    let apart = held_by_both(&control_w, &control_x).await;
    let mut report = String::new();
    for ((stricter, class, state, (one, answers)), (.., (each, control))) in
        together.iter().zip(&apart)
    {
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
        let (_, by_class) = BY_CLASS.iter().find(|(named, _)| named == class).unwrap();
        let (own, expected): (&[[&str; 3]], &[_]) = match *stricter {
            "w" => (by_class, &[]),
            _ => (&[], by_class),
        };
        for (cell, answer) in each {
            if let Some([_, strict, _]) = own.iter().find(|[named, ..]| named == cell) {
                assert_eq!(answer, strict, "{state}, {cell}");
            } else {
                let hidden = NO_ROW.contains(&cell.as_str());
                assert_eq!(hidden, answer == "no row", "{state}, {cell}");
            }
        }
        if differing != expected {
            report += &format!("{state}: {differing:?}\n");
        }
    }

    let theirs = held_by_one(&x).await;
    let (_, purge) = theirs.iter().find(|(held, _)| *held == "purged").unwrap();
    let told = async |x: &Workspace<'_>| {
        let answers = x.asks("own-ws-x", purge).await;
        let local = answers.into_iter().find(|(cell, _)| cell == "batch local");
        local.unwrap().1
    };
    assert_eq!(told(&x).await, r#""ok""#);
    let shared = purged(shared, purge).await;
    let x = Workspace::new(&shared, "ws-x").await;
    assert_eq!(
        told(&x).await,
        r#""provider_sensitive""#,
        "the purge stands"
    );
    let w = Workspace::new(&shared, "ws-w").await;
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
