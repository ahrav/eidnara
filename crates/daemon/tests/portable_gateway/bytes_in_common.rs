//! What a workspace is answered about bytes that another workspace on its data root holds too, or alone, beside a control
//! that keeps each workspace on a data root of its own. One record is read through fifteen cells: `kernel.read` by id
//! on its three surfaces, the first page of one of them, the record's evidence row by id, four egress decisions, two
//! batch verdicts, and Find and Read under both versions of the contract.

use std::path::PathBuf;

use daemon::kernel_route_fixtures::{
    egress_request, eligibility_request, ingest_begin_request, ingest_finish_request,
    ingest_page_request, intent, read_request, route_identity, sha256_hex,
};
use host_runtime::{ClientRoute, RouteTarget, TargetKind};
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

/// One workspace on one fixture daemon, and the principal that its routes name.
pub(super) struct Workspace<'a> {
    daemon: &'a Daemon,
    name: &'static str,
    root: PathBuf,
    principal: Option<&'static str>,
}

/// Each cell's name and its answer.
type Cells = Vec<(String, String)>;

/// What stands, and what [`Workspace::reads`] answers then.
type State = (String, (Cells, Vec<Value>));

/// A sensitivity and a provider permission as an ingest declares them.
type Class = (&'static str, &'static str);

pub(super) const NORMAL: Class = ("normal", "remote_allowed");
const SENSITIVE: Class = ("sensitive", "remote_allowed");
pub(super) const SECRET: Class = ("secret", "remote_allowed");
const LOCAL_ONLY: Class = ("normal", "local_only");

impl<'a> Workspace<'a> {
    pub(super) fn new(daemon: &'a Daemon, name: &'static str) -> Self {
        Self::at(daemon, name, unmapped_root(name))
    }

    pub(super) fn at(daemon: &'a Daemon, name: &'static str, root: PathBuf) -> Self {
        Self {
            daemon,
            name,
            root,
            principal: None,
        }
    }

    pub(super) fn of_principal(self, principal: &'static str) -> Self {
        Self {
            principal: Some(principal),
            ..self
        }
    }

    async fn route(&self) -> ClientRoute {
        let mut identity = route_identity(&self.root, "opencode", SESSION);
        identity.principal = self.principal.map(str::to_owned);
        let target = RouteTarget {
            module_id: "context".to_owned(),
            kind: TargetKind::ToolProvider,
        };
        let opened = self.daemon.client.open_route(target, identity).await;
        opened.expect("route opens")
    }

    async fn call(&self, request: Value) -> Value {
        let route = self.route().await;
        let answer = request_json(&self.daemon.client, route, request).await;
        let closed = self.daemon.client.close_route(route).await;
        closed.expect("route closes");
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
        answer
    }

    /// Ingests `bytes` as the evidence `evidence-{record}`, declared at `class`, and returns their digest.
    pub(super) async fn ingest(&self, record: &str, bytes: &[u8], class: Class) -> String {
        let route = self.route().await;
        let mut begin = ingest_begin_request(&self.root, SESSION, record, bytes, 1);
        begin["request"]["domain_id"] = json!("memory");
        begin["request"]["asserted_sensitivity"] = json!(class.0);
        begin["request"]["provider_egress"] = json!(class.1);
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

    pub(super) async fn commit(&self, key: &str, operation: Value) {
        let route = self.route().await;
        let operations = vec![operation];
        (self.daemon)
            .commit_through(route, &self.root, SESSION, key, operations)
            .await;
        let closed = self.daemon.client.close_route(route).await;
        closed.expect("route closes");
    }

    /// Ingests `bytes` at `class` and writes the memory `record` that cites them.
    pub(super) async fn hold(&self, record: &str, bytes: &[u8], class: Class) -> String {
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
pub(super) fn bytes(tag: &str) -> Vec<u8> {
    format!("Made-up bytes, case {tag}: a heron counts nine reeds at dusk.\n").into_bytes()
}

/// The cells of each state in which both workspaces hold the bytes, or held them: `w` declares them `normal` and `x`
/// more strictly, on either axis, with `w` ahead and then with `x` ahead. The cells are `w`'s.
async fn held_by_both(w: &Workspace<'_>, x: &Workspace<'_>) -> Vec<State> {
    let mut states = Vec::new();
    for (name, class) in [
        ("sensitive", SENSITIVE),
        ("secret", SECRET),
        ("local-only", LOCAL_ONLY),
    ] {
        for order in ["behind", "ahead"] {
            let tag = format!("{name}-{order}");
            let (record, theirs) = (format!("w-{tag}"), format!("x-{tag}"));
            let shared = bytes(&tag);
            if order == "ahead" {
                x.hold(&theirs, &shared, class).await;
            }
            let digest = w.hold(&record, &shared, NORMAL).await;
            if order == "behind" {
                x.hold(&theirs, &shared, class).await;
            }
            let mut read = async |record: &str, state: &str| {
                let cells = w.reads(record, &digest).await;
                states.push((format!("{tag}, {record}: {state}"), cells));
            };
            read(&record, "the other holds them").await;
            let retire = json!({"op": "retire_decision", "object_id": theirs});
            x.commit(&format!("retire-{tag}"), retire).await;
            read(&record, "the other retired its record").await;
            let erase = json!({"op": "erase_decision", "object_id": theirs, "operator_id": "test"});
            x.commit(&format!("erase-{tag}"), erase).await;
            read(&record, "the other erased its record").await;
            let again = format!("w-again-{tag}");
            w.hold(&again, &shared, NORMAL).await;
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
        ("normal", NORMAL),
        ("sensitive", SENSITIVE),
        ("secret", SECRET),
        ("purged", NORMAL),
    ] {
        let alone = bytes(&format!("{tag} alone"));
        digests.push((tag, x.hold(&format!("x-alone-{tag}"), &alone, class).await));
    }
    digests
}

/// Ends `daemon` and answers its data root.
pub(super) async fn stopped(daemon: Daemon) -> tempfile::TempDir {
    let Daemon {
        fixture,
        client,
        _state,
        ..
    } = daemon;
    client.close().await.expect("client closes");
    fixture.shutdown();
    _state
}

/// `daemon`, started again over its data root behind an operator's purge of `digest`, for which no route has a call.
async fn purged(daemon: Daemon, digest: &str) -> Daemon {
    let state = stopped(daemon).await;
    let store = KernelStore::open(state.path().join("eidnara/context/kernel")).unwrap();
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
    Daemon::start_over(state).await
}

/// The cells of a record whose bytes its workspace alone holds, at `normal`. No workspace is ever served three of them: an
/// automatic surface shows no memory that a route wrote, and an evidence row was never admitted.
const ALONE: [(&str, &str); 15] = [
    ("read explicit_search", r#""normal" "labeled" labeled=true"#),
    ("read auto_search", "no row"),
    ("read auto_inject", "no row"),
    ("page", "listed=true"),
    ("evidence row", "no row"),
    ("egress local normal", r#""allowed""#),
    ("egress local sensitive", r#""allowed""#),
    ("batch local", r#""ok""#),
    ("egress remote normal", r#""allowed""#),
    ("egress remote sensitive", r#""allowed""#),
    ("batch remote", r#""ok""#),
    ("Find v1", "found=true"),
    ("Read v1", r#""content""#),
    ("Find v2", "found=true"),
    ("Read v2", r#""content""#),
];

/// Writes a record of its own that cites nothing in each of `workspaces`. The first commit of a store makes the domain that
/// an ingest names.
pub(super) async fn write_own(workspaces: &[&Workspace<'_>]) {
    for workspace in workspaces {
        let id = format!("own-{}", workspace.name);
        let own = insert_decision(&id, "cites nothing", json!({}));
        workspace.commit(&id, own).await;
    }
}

/// Two workspaces on one data root that both hold the same bytes, or held them, are held against a data root each. What
/// the other declares of the bytes, on either axis, ahead of this workspace's own ingest or behind it, and what becomes
/// of the other's record, moves none of the fifteen cells and no word of a Find or a Read. No `classify` change stands
/// on the one data root, since no ingest here is stricter than an earlier one of its own workspace. It rejects a fold by
/// digest, a fold by workspace whose write is by digest, and the reverse.
#[tokio::test]
async fn another_holders_reference_changes_no_answer_and_writes_no_change() {
    let shared = Daemon::start().await;
    let (alone_w, alone_x) = (Daemon::start().await, Daemon::start().await);
    let w = Workspace::new(&shared, "ws-w");
    let x = Workspace::new(&shared, "ws-x");
    let control_w = Workspace::new(&alone_w, "ws-w");
    let control_x = Workspace::new(&alone_x, "ws-x");
    write_own(&[&w, &x, &control_w, &control_x]).await;
    let together = held_by_both(&w, &x).await;
    let apart = held_by_both(&control_w, &control_x).await;
    let mut report = String::new();
    for ((state, (one, answers)), (_, (each, control))) in together.iter().zip(&apart) {
        let differing: Vec<[&str; 3]> = one
            .iter()
            .zip(each)
            .filter(|(one, each)| one != each)
            .map(|((cell, one), (_, each))| [cell.as_str(), one, each])
            .collect();
        let alone = ALONE.map(|(cell, answer)| (cell.to_owned(), answer.to_owned()));
        assert_eq!(*each, alone, "the control, {state}");
        if !differing.is_empty() {
            report += &format!("{state}: {} cells: {differing:?}\n", differing.len());
        } else if answers != control {
            report += &format!("{state}: {answers:?}, not {control:?}\n");
        }
    }
    let db = rusqlite::Connection::open_with_flags(
        shared.kernel_file(),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    );
    let classified: i64 = db
        .unwrap()
        .query_row(
            "SELECT COUNT(*) FROM change_event WHERE change_kind='classify'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    if classified != 0 {
        report += &format!("{classified} classify changes\n");
    }
    assert!(report.is_empty(), "{report}");
}

/// Two workspaces on one data root, held against a data root each. About bytes that the other workspace alone holds, in
/// each class and behind a purge, no answer of the egress decision or the batch differs from the control's, whose daemon
/// was never sent them. The owner asked under there cites nothing, so it is the batch that reads the facts.
#[tokio::test]
async fn two_projects_on_one_data_root_are_held_against_a_data_root_each() {
    let (shared, alone) = (Daemon::start().await, Daemon::start().await);
    let w = Workspace::new(&shared, "ws-w");
    let x = Workspace::new(&shared, "ws-x");
    let control_w = Workspace::new(&alone, "ws-w");
    write_own(&[&w, &x, &control_w]).await;
    let mut report = String::new();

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
