//! Seat h424's measurement (outside seat, explore, statement O2.5), kept on its own branch and in no tree that a ticket
//! lands: the ways from "kept for one person" to "the project's" and back on the daemon's routes at the default
//! branch's tip, and what each reader of the project is answered behind each step. The readers are a route that names
//! alice, one that names bob and one that names nobody.
//!
//! Run it as `cargo test --locked -p daemon --test outside_h424_move -- --nocapture`. Each line that begins `H424`
//! is a cell of the seat's table.

mod support;

use std::path::Path;

use daemon::kernel_route_fixtures::route_identity;
use host_runtime::{BindOutcome, CompositeComponent as _, RouteHandle};
use serde_json::{Value, json};
use support::kernel_daemon::{KernelDaemon, commit_request, retire_decision};

/// A route of one session on one project, with the principal it names.
struct Reader<'a> {
    name: &'static str,
    daemon: &'a KernelDaemon,
    route: RouteHandle,
    root: &'a Path,
    session: &'a str,
}

impl<'a> Reader<'a> {
    async fn open(
        daemon: &'a KernelDaemon,
        channel: u16,
        session: &'a str,
        principal: Option<&'static str>,
    ) -> Self {
        let route = RouteHandle { channel, epoch: 1 };
        let mut identity = route_identity(daemon.project(), "test", session);
        identity.principal = principal.map(str::to_owned);
        let bound = daemon.handler().bind(route, identity).await;
        assert!(matches!(bound, BindOutcome::Accept));
        Self {
            name: principal.unwrap_or("nobody"),
            daemon,
            route,
            root: daemon.project(),
            session,
        }
    }

    async fn call(&self, method: &str, mut request: Value) -> Value {
        request["method"] = json!(method);
        request["session_id"] = json!(self.session);
        request["project_root"] = json!(self.root);
        self.daemon.call_on(self.route, request).await
    }

    /// A commit from the agent of the session, and the daemon's whole answer.
    async fn commit(&self, key: &str, operations: Vec<Value>) -> Value {
        let mut request = commit_request(self.root, key, key, operations);
        request["session_id"] = json!(self.session);
        self.daemon.call_on(self.route, request).await
    }

    /// The rows of the explicit search surface, each as `id scope "summary"`, in the page's order.
    async fn rows(&self) -> Vec<String> {
        let page = self
            .call(
                "kernel.read",
                json!({"surface": "explicit_search", "gated": false}),
            )
            .await;
        let rows = page["rows"].as_array().expect("a page of rows");
        rows.iter().map(|row| cell(self.daemon, row)).collect()
    }
}

/// One row of a page as the table shows it: its id, whose scope it stands under, and its summary.
fn cell(daemon: &KernelDaemon, row: &Value) -> String {
    let id = row["object"]["object_id"].as_str().unwrap_or("?");
    let scope = row["scope_id"].as_str().unwrap_or("?");
    let project = format!("project:{}", daemon.project_digest());
    let scope = match scope.strip_prefix(&project) {
        Some("") => "the-project's",
        Some(_) => "one-person's",
        None => "another-scope",
    };
    format!("{id} [{scope}]")
}

fn row(id: &str, revision: i64, summary: &str) -> Value {
    json!({
        "decision_id": format!("d-{id}"), "object_id": id, "domain_id": "memory",
        "decision_kind": "PROJECT_RULES", "payload": {"summary": summary, "rationale": "as stated"},
        "source_id": "eidnara_memory", "source_revision": revision,
    })
}

fn insert(spec: Value) -> Value {
    json!({"op": "insert_decision", "spec": spec})
}

fn supersede(replaced: &str, spec: Value) -> Value {
    json!({"op": "supersede_decision", "replaced_object_id": replaced, "spec": spec})
}

/// `spec` for the route's principal alone.
fn alone(mut spec: Value) -> Value {
    spec["principal_only"] = json!(true);
    spec
}

/// The state of a commit's answer in one word, with its reason where it has one.
fn word(answer: &Value) -> String {
    let state = &answer["state"];
    match state["reason"].as_str() {
        Some(reason) => format!("{}:{reason}", state["kind"].as_str().unwrap_or("?")),
        None => state["kind"].as_str().unwrap_or("?").to_owned(),
    }
}

/// Prints what each reader's page holds behind `step`.
async fn look(step: &str, readers: &[&Reader<'_>]) -> Vec<Vec<String>> {
    let mut seen = Vec::new();
    for reader in readers {
        let rows = reader.rows().await;
        println!("H424 look | {step} | {} | {}", reader.name, rows.join(", "));
        seen.push(rows);
    }
    seen
}

/// Who wrote the row `id` and whom it applies to, as the store holds them at its tip.
fn stored(daemon: &KernelDaemon, id: &str) -> String {
    let rows = daemon
        .store()
        .decisions_for_objects_as_of(&[id.to_owned()], daemon.tip());
    match rows.unwrap().first() {
        Some(row) => format!(
            "author={:?} applies_to={:?}",
            row.attribution.author, row.attribution.applies_to
        ),
        None => "no live row".to_owned(),
    }
}

/// The four ways at the default branch's tip. The README's road is two commits, between which the person holds the
/// note twice. One supersede is refused by the kernel in either direction. One commit of two operations is taken
/// whole or not at all, and a route that names nobody is served the note behind it.
#[tokio::test]
async fn the_ways_between_one_persons_note_and_the_projects() {
    let daemon = KernelDaemon::start().await;
    let alice = Reader::open(&daemon, 21, "a", Some("alice")).await;
    let bob = Reader::open(&daemon, 22, "b", Some("bob")).await;
    let nobody = Reader::open(&daemon, 23, "n", None).await;
    let readers = [&alice, &bob, &nobody];
    let act = |step: &str, answer: &Value| println!("H424 act | {step} | {}", word(answer));

    // S1, the README's road: a second note for the project, then the retirement of the own one.
    let text = "Open every report in the viewer qvx01.";
    let own = insert(alone(row("s1-own", 1, text)));
    act(
        "s1.1 alice keeps a note for herself",
        &alice.commit("s1-own", vec![own]).await,
    );
    let seen = look("s1.1", &readers).await;
    assert_eq!(seen, [vec!["s1-own [one-person's]"], vec![], vec![]]);
    let copy = insert(row("s1-ours", 1, text));
    act(
        "s1.2 alice has the same words written for the project",
        &alice.commit("s1-copy", vec![copy]).await,
    );
    let seen = look("s1.2", &readers).await;
    assert_eq!(
        seen[0].len(),
        2,
        "between the two commits the person holds the note twice"
    );
    assert_eq!(seen[1], ["s1-ours [the-project's]"]);
    let retire = vec![retire_decision("s1-own")];
    act(
        "s1.3 alice retires her own copy",
        &alice.commit("s1-retire", retire).await,
    );
    let seen = look("s1.3", &readers).await;
    assert!(seen.iter().all(|rows| rows == &["s1-ours [the-project's]"]));
    println!("H424 stored | s1-ours | {}", stored(&daemon, "s1-ours"));

    // S2, one supersede: the kernel takes no successor under another scope than its predecessor's.
    let own = insert(alone(row("s2-own", 1, "Sort every table by date qvx02.")));
    let shared = insert(row(
        "s2-shared",
        1,
        "Name each branch after its ticket qvx03.",
    ));
    act(
        "s2.1 alice keeps one note for herself and one for the project",
        &alice.commit("s2-rows", vec![own, shared]).await,
    );
    let tip = daemon.tip();
    let wider = supersede(
        "s2-own",
        row("s2-ours", 2, "Sort every table by date qvx02."),
    );
    let answer = alice.commit("s2-widen", vec![wider]).await;
    act(
        "s2.2 alice corrects her own note with a successor for the project",
        &answer,
    );
    assert_eq!(word(&answer), "invalid:invalid_input");
    let narrower = supersede(
        "s2-shared",
        alone(row(
            "s2-hers",
            2,
            "Name each branch after its ticket qvx03.",
        )),
    );
    let answer = alice.commit("s2-narrow", vec![narrower]).await;
    act(
        "s2.3 alice corrects the project's note with a successor for herself",
        &answer,
    );
    assert_eq!(word(&answer), "invalid:invalid_input");
    assert_eq!(daemon.tip(), tip, "a refused commit writes nothing");

    // S3, one commit of two operations: the note for the project and the retirement of the own one.
    let own = insert(alone(row(
        "s3-own",
        1,
        "Quote the ticket in each commit qvx04.",
    )));
    act(
        "s3.1 alice keeps a note for herself",
        &alice.commit("s3-own", vec![own]).await,
    );
    let moved = vec![
        insert(row("s3-ours", 1, "Quote the ticket in each commit qvx04.")),
        retire_decision("s3-own"),
    ];
    let before = daemon.tip();
    let answer = alice.commit("s3-move", moved.clone()).await;
    act("s3.2 alice sends both in one commit", &answer);
    assert_eq!(word(&answer), "available");
    let commits = daemon.tip() - before;
    println!("H424 count | s3.2 | commits written by the move: {commits}");
    let seen = look("s3.2", &readers).await;
    for rows in &seen {
        assert!(rows.contains(&"s3-ours [the-project's]".to_owned()));
        assert!(!rows.iter().any(|row| row.starts_with("s3-own")));
    }
    println!("H424 stored | s3-ours | {}", stored(&daemon, "s3-ours"));
    let tip = daemon.tip();
    let again = alice.commit("s3-move", moved).await;
    act(
        "s3.3 alice sends the same commit again under its key",
        &again,
    );
    assert_eq!(daemon.tip(), tip, "the commit sent again writes nothing");

    // S3, cut: where the second operation cannot be taken, the first is not written either.
    let own = insert(alone(row(
        "s3-cut-own",
        1,
        "Keep each answer to ten lines qvx05.",
    )));
    act(
        "s3.4 alice keeps a note for herself",
        &alice.commit("s3-cut-own", vec![own]).await,
    );
    let tip = daemon.tip();
    let cut = vec![
        insert(row(
            "s3-cut-ours",
            1,
            "Keep each answer to ten lines qvx05.",
        )),
        retire_decision("s3-cut-never-written"),
    ];
    let answer = alice.commit("s3-cut", cut).await;
    act(
        "s3.5 alice sends a move whose retirement names no row of hers",
        &answer,
    );
    assert_eq!(
        daemon.tip(),
        tip,
        "a move that is refused writes neither half"
    );
    let seen = look("s3.5", &readers).await;
    assert!(
        !seen
            .concat()
            .iter()
            .any(|row| row.starts_with("s3-cut-ours"))
    );

    // S4, the way back in one commit: a note of her own and the retirement of the project's.
    let back = vec![
        insert(alone(row(
            "s4-hers",
            1,
            "Name each branch after its ticket qvx03.",
        ))),
        retire_decision("s2-shared"),
    ];
    let answer = alice.commit("s4-back", back).await;
    act(
        "s4.1 alice takes the project's note back for herself in one commit",
        &answer,
    );
    let seen = look("s4.1", &readers).await;
    assert!(seen[0].contains(&"s4-hers [one-person's]".to_owned()));
    assert!(
        !seen[1..]
            .concat()
            .iter()
            .any(|row| row.starts_with("s4-") || row.starts_with("s2-shared"))
    );
    println!("H424 stored | s4-hers | {}", stored(&daemon, "s4-hers"));
    // S5, asked twice: two sessions of alice each share one note of hers, each with a call of its own.
    let second = Reader::open(&daemon, 24, "a2", Some("alice")).await;
    let text = "Run the linter before each push qvx06.";
    let own = vec![
        insert(alone(row("s5-own", 1, text))),
        insert(alone(row("s5-move-own", 1, text))),
    ];
    act(
        "s5.1 alice keeps two notes for herself",
        &alice.commit("s5-own", own).await,
    );
    // The README's road from both sessions: each writes its copy, and one retirement is refused.
    for (session, reader) in [("1", &alice), ("2", &second)] {
        let copy = vec![insert(row(&format!("s5-ours-{session}"), 1, text))];
        let answer = reader.commit(&format!("s5-copy-{session}"), copy).await;
        act(
            &format!("s5.2 session {session} has the words written for the project"),
            &answer,
        );
    }
    for (session, reader) in [("1", &alice), ("2", &second)] {
        let answer = reader
            .commit(
                &format!("s5-retire-{session}"),
                vec![retire_decision("s5-own")],
            )
            .await;
        act(
            &format!("s5.3 session {session} retires the own copy"),
            &answer,
        );
    }
    // One commit of two operations from both sessions: the second is refused whole.
    for (session, reader) in [("1", &alice), ("2", &second)] {
        let moved = vec![
            insert(row(&format!("s5-moved-{session}"), 1, text)),
            retire_decision("s5-move-own"),
        ];
        let answer = reader.commit(&format!("s5-move-{session}"), moved).await;
        act(
            &format!("s5.4 session {session} sends both in one commit"),
            &answer,
        );
    }
    let seen = look("s5.4", &[&bob]).await.concat();
    let copies = |prefix: &str| seen.iter().filter(|row| row.starts_with(prefix)).count();
    println!(
        "H424 count | s5 | notes of the project with the one text: {} behind the README's road from two sessions, {} behind the one commit from two sessions",
        copies("s5-ours-"),
        copies("s5-moved-")
    );
    assert_eq!([copies("s5-ours-"), copies("s5-moved-")], [2, 1]);
    daemon.shutdown().await;
}
