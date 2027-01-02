//! A record that one principal alone reads, on the daemon's routes: who is served it, what every other reader is
//! answered, what the store holds of it, and what a commit answers of a target outside its route's scope.
//!
//! The comparison of [`each_reader_answers_others_as_on_a_store_without_the_records`] is differential: a second
//! daemon takes the same commits, less that alice's go to another project, so the two stores agree in every commit
//! sequence and only one holds her records in the asked project. Digests written out are of `sha256sum`.

mod support;
#[path = "principal_records/targets.rs"]
mod targets;

use std::path::Path;

use daemon::dispatch::PreparedOutcome;
use daemon::kernel_route_fixtures::{commit_verified_memory, route_identity};
use daemon::kernel_routes::read::{MAX_READ_ROW_BYTES, MAX_READ_ROWS};
use daemon::memory_reviewer::lifecycle::sweep_and_sample;
use host_runtime::{BindOutcome, CompositeComponent as _, RouteHandle};
use kernel::DecisionAttribution;
use serde_json::{Value, json};
use support::applied::applied_messages;
use support::kernel_daemon::{
    KernelDaemon, candidate, commit_request, object_ids, retire_decision, verdicts,
};

/// `printf 'eidnara.principal.v1\0\0\0\0\0\0\0\5alice' | sha256sum`.
const ALICE: &str = "principal:87e9eb5ef64cbb861e3b6fdc4ccbc203a68960f1c4335dc2bbbed534c7a63fc5";
/// The same of `Alice`: one name in two spellings is two principals.
const CAPITAL_ALICE: &str =
    "principal:af5cf5147b86d403a83eb17cee29b9d8e2273c85e4cb1c40ab18d752e5affc42";

/// `printf 'eidnara.principal.v1\0\0\0\0\0\0\0\3bob' | sha256sum`.
const BOB: &str = "principal:7ad01cc4f26b8562fec5952d4870a35c1480dc092762e5cfad59019fa360d78b";

/// The principal of a name of 34 bytes in which the secret scan finds a secret. The name is five parts with nothing
/// between them: `alice`, one space, the variable's name `GPG_PASSPHRASE`, one equals sign, and behind that the
/// invented word, which is `lantern` followed by `!kq7-9`. With those 34 bytes in the shell variable `NAME`:
/// `printf 'eidnara.principal.v1\0\0\0\0\0\0\0\42%s' "$NAME" | sha256sum`.
const FLAGGED: &str = "principal:7a504135f9f2900f347bdeb0950c58ab44d211ee8aeabc6cc5eea142d7bf3b79";

/// A route of one session on one project, with the principal it names.
struct Reader<'a> {
    daemon: &'a KernelDaemon,
    route: RouteHandle,
    root: &'a Path,
    session: &'a str,
}

impl<'a> Reader<'a> {
    async fn open(
        daemon: &'a KernelDaemon,
        channel: u16,
        root: &'a Path,
        session: &'a str,
        principal: Option<&str>,
    ) -> Self {
        let route = RouteHandle { channel, epoch: 1 };
        let mut identity = route_identity(root, "test", session);
        identity.principal = principal.map(str::to_owned);
        let bound = daemon.handler().bind(route, identity).await;
        assert!(matches!(bound, BindOutcome::Accept));
        Self {
            daemon,
            route,
            root,
            session,
        }
    }

    async fn call(&self, method: &str, mut request: Value) -> Value {
        request["method"] = json!(method);
        request["session_id"] = json!(self.session);
        request["project_root"] = json!(self.root);
        self.daemon.call_on(self.route, request).await
    }

    /// A commit from the agent of the session.
    async fn commit(&self, key: &str, operations: Vec<Value>) -> Value {
        self.commit_with(key, operations, json!({})).await
    }

    /// A commit with `members` in the place of the request's own.
    async fn commit_with(&self, key: &str, operations: Vec<Value>, members: Value) -> Value {
        let mut request = commit_request(self.root, key, key, operations);
        request["session_id"] = json!(self.session);
        let request = merged(request, members);
        self.daemon.call_on(self.route, request).await
    }

    async fn committed(&self, key: &str, operations: Vec<Value>) {
        let answer = self.commit(key, operations).await;
        assert_eq!(answer["state"]["kind"], "available", "{key}: {answer}");
    }

    async fn read(&self, body: Value) -> Value {
        let base = json!({"surface": "explicit_search", "gated": false});
        self.call("kernel.read", merged(base, body)).await
    }

    /// The messages that a pass of the session serves, as text, and its answer less what no two passes share: its
    /// timings and the name of its output.
    async fn pass(&self) -> (String, Value) {
        let request = live_prompt();
        let mut answer = self.call("transform", request.clone()).await;
        assert_eq!(answer["status"], "ok", "{answer}");
        let text = serde_json::to_string(&applied_messages(&request, &answer)).unwrap();
        for own in ["timings", "output_revision"] {
            answer.as_object_mut().unwrap().remove(own).unwrap();
        }
        (text, answer)
    }
}

fn live_prompt() -> Value {
    json!({
        "kind": "transform", "boundary": null, "base_revision": "principal-base",
        "serializer_profile": "owned-llmrunner", "render_config": "principal",
        "messages": [{"mid": "m1", "ordinal": 1, "ck": {
            "role": "user", "content": [{"kind": {"type": "text", "text": "live prompt"}}],
            "meta": {"harness_id": "m1"}}}],
    })
}

fn merged(mut base: Value, members: Value) -> Value {
    for (member, value) in members.as_object().unwrap() {
        base[member] = value.clone();
    }
    base
}

fn row(id: &str, revision: i64, summary: &str) -> Value {
    json!({
        "decision_id": format!("d-{id}"), "object_id": id, "domain_id": "memory",
        "decision_kind": "PROJECT_RULES", "payload": {"summary": summary, "rationale": "as stated"},
        "source_id": "lineage", "source_revision": revision,
    })
}

/// `spec` on the lineage `source_id`.
fn on(source_id: &str, mut spec: Value) -> Value {
    spec["source_id"] = json!(source_id);
    spec
}

/// `spec` as the host memory tool writes it, on its own lineage.
fn of_the_tool(spec: Value) -> Value {
    on("eidnara_memory", spec)
}

fn refused(reason: &str) -> Value {
    json!({"state": {"kind": "invalid", "reason": reason}})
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

/// Commits `fact-<id>` for each `id`, a memory that the automatic surface serves, under the scope of the row `id`.
fn lay_facts(daemon: &KernelDaemon, facts: &[(&str, &str)]) {
    let store = daemon.store();
    for (id, text) in facts {
        let row = store.decisions_for_objects_as_of(&[id.to_string()], daemon.tip());
        let scope = row.unwrap().remove(0).scope_id.unwrap();
        let fact = format!("fact-{id}");
        commit_verified_memory(&store, &fact, &fact, &scope, "PROJECT_RULES", text);
    }
}

/// Alice's notes: one more than a page of `kernel.read` holds.
const NOTES: usize = MAX_READ_ROWS + 1;

/// Lays the shared rows of `daemon`'s project down among alice's, which `alice` commits for herself alone. Her facts
/// hold more bytes than one page or one pass reads.
async fn lay_down(daemon: &KernelDaemon, alice: &Reader<'_>) {
    let shared = Reader::open(daemon, 20, daemon.project(), "writer", None).await;
    let one = insert(row("shared-1", 1, "harbor one"));
    shared.committed("shared-1", vec![one]).await;
    for from in (0..NOTES).step_by(256) {
        let notes = (from..NOTES.min(from + 256)).map(|index| {
            let summary = format!("harbor lantern {index}");
            insert(alone(row(&format!("note-{index}"), 1, &summary)))
        });
        let key = format!("notes-{from}");
        alice.committed(&key, notes.collect()).await;
    }
    let two = insert(row("shared-2", 1, "harbor two"));
    shared.committed("shared-2", vec![two]).await;
    let corrected = alone(row("note-0b", 2, "harbor lantern corrected"));
    let correction = supersede("note-0", corrected);
    alice.committed("correct", vec![correction]).await;
    let wide = "wide ".repeat(MAX_READ_ROW_BYTES / 16 / 5);
    let ids: Vec<_> = (2..20).map(|index| format!("note-{index}")).collect();
    let wide: Vec<_> = ids.iter().map(|id| (&**id, &*wide)).collect();
    lay_facts(daemon, &wide);
    let facts = [
        ("shared-1", "harbor fact"),
        ("note-1", "harbor lantern fact"),
    ];
    lay_facts(daemon, &facts);
}

/// What each kernel reader answers `reader`, with the reader's name.
async fn answers(reader: &Reader<'_>) -> Vec<(&'static str, Value)> {
    let batch = json!({"destination": "local", "candidates": [
        candidate("shared-1", 1), candidate("note-1", 1), candidate("note-0b", 2), candidate("never", 1)]});
    let ids = json!(["shared-1", "note-0", "note-0b", "note-1"]);
    let matching = json!({"matching": "harbor lantern", "decisions_of": "memory"});
    let mut told = Vec::new();
    for (what, body) in [
        ("plain page", json!({})),
        ("automatic page", json!({"surface": "auto_inject"})),
        ("page by id", json!({"object_ids": ids})),
        (
            "matching page",
            merged(matching.clone(), json!({"max_rows": 2})),
        ),
        ("ranked page", merged(matching.clone(), json!({"top": 2}))),
        (
            "ranked page with room",
            merged(matching, json!({"top": 2, "room": 3})),
        ),
    ] {
        told.push((what, reader.read(body).await));
    }
    let chain = reader.call("kernel.chain", json!({"ids": ids})).await;
    told.push(("chain lookup", chain));
    let verdicts = reader.call("kernel.eligibility.batch", batch).await;
    told.push(("eligibility batch", verdicts));
    told
}

/// `answer` with a name in the place of the digest and the root of the daemon's own project.
fn of_project(daemon: &KernelDaemon, answer: &Value) -> String {
    answer
        .to_string()
        .replace(&daemon.project_digest(), "<project>")
        .replace(daemon.project().to_str().unwrap(), "<root>")
}

/// RM1. Alice's notes are more than a page holds and match every query better than the shared rows. Bob, `Alice` in
/// two other spellings and a route that names no principal are answered by each reader, and by a pass, byte for byte as
/// on a store that holds the notes in another project, ahead of alice's asking and behind it. Alice is served them in
/// both sessions. A pass's answer is compared less the sequence that it read the project's memory at: the daemon
/// records what a pass served in a commit of its own behind the pass's answer, so the next pass reads at a sequence
/// that says whether that record has landed, which the two stores need not agree in.
#[tokio::test]
async fn each_reader_answers_others_as_on_a_store_without_the_records() {
    let (with, without) = (KernelDaemon::start().await, KernelDaemon::start().await);
    let elsewhere = without.data_home().join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    let alice = Reader::open(&with, 21, with.project(), "alice-1", Some("alice")).await;
    let again = Reader::open(&with, 22, with.project(), "alice-2", Some("alice")).await;
    let away = Reader::open(&without, 21, &elsewhere, "alice-1", Some("alice")).await;
    lay_down(&with, &alice).await;
    lay_down(&without, &away).await;
    assert_eq!(with.tip(), without.tip());
    let laid = with.tip();

    let mut others = Vec::new();
    for (channel, session, principal) in [
        (30, "bob-1", Some("bob")),
        (31, "none-1", None),
        (32, "capital-1", Some("Alice")),
        (33, "spaced-1", Some("alice ")),
    ] {
        others.push((
            Reader::open(&with, channel, with.project(), session, principal).await,
            Reader::open(&without, channel, without.project(), session, principal).await,
        ));
    }
    for round in ["ahead of alice", "behind alice"] {
        for (here, there) in &others {
            let (told, expected) = (answers(here).await, answers(there).await);
            for ((what, told), (_, expected)) in told.iter().zip(&expected) {
                assert_eq!(told["state"]["kind"], "available", "{what}: {told}");
                let (told, expected) = (of_project(&with, told), of_project(&without, expected));
                assert_eq!(told, expected, "{what}, {} {round}", here.session);
                assert!(told.contains("shared-1"), "{what}: {told}");
            }
            let judged = verdicts(&told.last().unwrap().1).into_iter();
            let judged = judged.map(|(_, verdict)| verdict).collect::<Vec<_>>();
            assert_eq!(judged, ["ok", "wrong_scope", "wrong_scope", "retracted"]);
        }
        let (mut mine, mut later) = (answers(&alice).await, answers(&again).await);
        for told in [&mut mine, &mut later] {
            told.iter_mut()
                .for_each(|(_, answer)| answer["cache_hits"] = json!(null));
        }
        assert!(mine == later, "her two sessions differ");
        let of = |what: &str| &mine.iter().find(|(name, _)| *name == what).unwrap().1;
        assert_eq!(of("plain page")["truncated"], true);
        let automatic = object_ids(of("automatic page"));
        assert!(automatic.contains(&"fact-note-1".to_owned()));
        assert!(automatic.contains(&"fact-shared-1".to_owned()));
        assert_eq!(of("automatic page")["truncated"], true);
        assert_eq!(
            object_ids(of("page by id")),
            ["note-0b", "note-1", "shared-1"]
        );
        assert_eq!(
            object_ids(of("matching page")),
            ["fact-note-1", "fact-shared-1"]
        );
        assert!(of("ranked page")["ranked"].as_u64().unwrap() > 1_000);
        assert_eq!(of("chain lookup")["chains"][1]["head_id"], "note-0b");
        assert_eq!(of("eligibility batch")["verdicts"][1]["verdict"], "ok");
    }

    // Delivery: the block that a pass composes.
    let hers = "harbor lantern fact";
    for (here, there) in &others {
        let ((told, mut answer), (_, mut expected)) = (here.pass().await, there.pass().await);
        // Neither pass read its store behind the rows that both were laid down with, nor ahead of its store.
        for (answer, daemon) in [(&mut answer, &with), (&mut expected, &without)] {
            let read_at = answer["project_memory"]["known_as_of"].take();
            let read_at = read_at.as_i64().unwrap();
            assert!((laid..=daemon.tip()).contains(&read_at), "{read_at}");
        }
        let (answer, expected) = (of_project(&with, &answer), of_project(&without, &expected));
        assert_eq!(answer, expected, "{}", here.session);
        assert!(
            told.contains("harbor fact") && !told.contains(hers),
            "{told}"
        );
    }
    for reader in [&alice, &again] {
        let (told, _) = reader.pass().await;
        assert!(
            told.contains("harbor fact") && told.contains(hers),
            "{told}"
        );
    }
    // Bob behind alice, on a session of the same name: her passes made it, so his is refused and she is served hers.
    let taken = Reader::open(&with, 40, with.project(), "alice-1", Some("bob")).await;
    let session =
        json!({"method": "transform", "session_id": taken.session, "project_root": taken.root});
    let refused = with
        .outcome_on(taken.route, merged(live_prompt(), session))
        .await;
    let PreparedOutcome::Error { code, message } = refused else {
        panic!("not refused: {refused:?}");
    };
    let refusal = "this session is not open on this route; start a new session.";
    assert_eq!((&*code, &*message), ("session_unresolved", refusal));
    let (told, _) = alice.pass().await;
    assert!(
        told.contains("harbor fact") && told.contains(hers),
        "{told}"
    );
    with.shutdown().await;
    without.shutdown().await;
}

/// An erase of a record with both names takes them with the text, at each state that a read can ask for. On a route of
/// another principal, or of none, it answers a record of one principal as an id never written, and the text stands.
#[tokio::test]
async fn an_erase_takes_both_names_and_reaches_no_other_principals_record() {
    let daemon = KernelDaemon::start().await;
    let alice = Reader::open(&daemon, 21, daemon.project(), "a", Some("alice")).await;
    let bob = Reader::open(&daemon, 22, daemon.project(), "b", Some("bob")).await;
    let none = Reader::open(&daemon, 23, daemon.project(), "n", None).await;
    let first = insert(alone(row("own", 1, "the harbor ledger")));
    alice.committed("own", vec![first]).await;
    let written = daemon.tip();
    let second = supersede("own", alone(row("own-b", 2, "the harbor ledger, moved")));
    alice.committed("own-b", vec![second]).await;
    let payloads = async || {
        let mut payloads = Vec::new();
        for as_of in written..=daemon.tip() {
            let page = alice.read(json!({"as_of": as_of})).await;
            let rows = page["rows"].as_array().unwrap_or_else(|| panic!("{page}"));
            payloads.extend(rows.iter().map(|row| row["decision"]["payload"].clone()));
        }
        payloads
    };
    let stored = |summary: &str| json!({"summary": summary, "rationale": "as stated", "author": "alice", "applies_to": "alice"});
    let whole = ["the harbor ledger", "the harbor ledger, moved"].map(stored);
    assert_eq!(payloads().await, whole);

    let erase = json!({"op": "erase_decision", "object_id": "own-b", "operator_id": "operator"});
    let tip = daemon.tip();
    for reader in [&bob, &none] {
        let answer = reader.commit("erase", vec![erase.clone()]).await;
        assert_eq!(answer, refused("not_found"), "{}", reader.session);
    }
    assert_eq!((daemon.tip(), payloads().await), (tip, whole.to_vec()));
    alice.committed("erase", vec![erase]).await;
    let erased = json!({"summary": "[redacted:operator]", "rationale": ""});
    assert_eq!(payloads().await, [erased.clone(), erased]);
    daemon.shutdown().await;
}

/// A route in whose principal the secret scan finds a secret writes nothing, and each reader answers it as it answers
/// another principal. A record that an earlier build kept for such a principal is served to it alone.
#[tokio::test]
async fn a_route_whose_principal_holds_a_secret_reads_as_any_other() {
    let daemon = KernelDaemon::start().await;
    let none = Reader::open(&daemon, 23, daemon.project(), "n", None).await;
    let shared = insert(row("shared-1", 1, "harbor one"));
    none.committed("shared-1", vec![shared]).await;
    lay_facts(&daemon, &[("shared-1", "harbor fact")]);
    let bob = Reader::open(&daemon, 22, daemon.project(), "b", Some("bob")).await;
    let name = ["alice GPG_PASSPHRASE=lantern", "!kq7-9"].concat();
    let flagged = Reader::open(&daemon, 24, daemon.project(), "f", Some(&name)).await;
    let write = insert(row("written", 1, "a text"));
    let refusal = flagged.commit("written", vec![write]).await;
    assert_eq!(refusal, refused("invalid_input"));
    let (told, expected) = (answers(&flagged).await, answers(&bob).await);
    for ((what, mut told), (_, mut expected)) in told.into_iter().zip(expected) {
        assert_eq!(told["state"]["kind"], "available", "{what}: {told}");
        assert!(told.to_string().contains("shared-1"), "{what}: {told}");
        for answer in [&mut told, &mut expected] {
            answer["cache_hits"] = json!(null);
        }
        assert_eq!(told, expected, "{what}");
    }

    let alice = Reader::open(&daemon, 25, daemon.project(), "a", Some("alice")).await;
    let hers = insert(alone(row("hers", 1, "harbor of an earlier build")));
    alice.committed("hers", vec![hers]).await;
    let db = rusqlite::Connection::open(daemon.store().db_path_for_test()).unwrap();
    let set = "UPDATE scope_term SET exact_value=?1 WHERE exact_value=?2";
    assert_eq!(db.execute(set, [FLAGGED, ALICE]).unwrap(), 1);
    drop(db);
    for (channel, principal, served) in [(26, &*name, true), (27, "bob", false)] {
        let reader = Reader::open(&daemon, channel, daemon.project(), "late", Some(principal));
        let page = reader.await.read(json!({})).await;
        assert_eq!(page["state"]["kind"], "available", "{page}");
        let ids = object_ids(&page);
        assert_eq!(ids.iter().any(|id| *id == "hers"), served, "{ids:?}");
    }
    daemon.shutdown().await;
}

/// RM2 and the stored form of F9. Who made a record, who can read it and whom it applies to are three values, each
/// read back from the kernel as stored. No member of a row or of its payload sets the first or the last.
#[tokio::test]
async fn author_reader_and_applicability_are_stored_apart_and_taken_from_the_route() {
    let daemon = KernelDaemon::start().await;
    let alice = Reader::open(&daemon, 21, daemon.project(), "a", Some("alice")).await;
    let capital = Reader::open(&daemon, 22, daemon.project(), "c", Some("Alice")).await;
    let none = Reader::open(&daemon, 23, daemon.project(), "n", None).await;
    let forged = |id: &str| {
        let mut forged = row(id, 1, "forged");
        forged["payload"]["author"] = json!("mallory");
        forged["payload"]["applies_to"] = json!("mallory");
        insert(forged)
    };
    none.committed("none", vec![forged("unnamed")]).await;
    let hers = insert(alone(row("own", 1, "own")));
    alice.committed("rows", vec![forged("shared"), hers]).await;
    let hers = insert(alone(row("capital", 1, "own")));
    capital.committed("capital", vec![hers]).await;

    let named = |author: Option<&str>, applies_to: Option<&str>| DecisionAttribution {
        author: author.map(str::to_owned),
        applies_to: applies_to.map(str::to_owned),
    };
    let (store, project) = (daemon.store(), daemon.project_digest());
    for (id, attribution, entity) in [
        ("unnamed", named(None, None), None),
        ("shared", named(Some("alice"), None), None),
        ("own", named(Some("alice"), Some("alice")), Some(ALICE)),
        (
            "capital",
            named(Some("Alice"), Some("Alice")),
            Some(CAPITAL_ALICE),
        ),
    ] {
        let ids = [id.to_owned()];
        let rows = store.decisions_for_objects_as_of(&ids, daemon.tip());
        let stored = rows.unwrap().remove(0);
        assert_eq!(stored.attribution, attribution, "{id}");
        let scope = stored.scope_id.unwrap();
        let terms = store.scope_terms(&scope).unwrap();
        let terms = terms.iter().map(|term| {
            let value = term.exact_value.as_deref().unwrap();
            (&*term.dimension, &*term.operator, value)
        });
        let mut expected = vec![("project", "exact", &*project)];
        expected.extend(entity.map(|entity| ("entity", "exact", entity)));
        assert_eq!(terms.collect::<Vec<_>>(), expected, "{id}");
    }

    let tip = daemon.tip();
    let marked = vec![insert(alone(row("marked", 1, "marked")))];
    let answer = none.commit("marked", marked).await;
    assert_eq!(answer, refused("invalid_input"));
    assert_eq!(daemon.tip(), tip, "a refused commit writes nothing");
    daemon.shutdown().await;
}

/// RM3. No successor and no fold moves a record to other readers, in either direction; under its own scope each is
/// taken, and the successor keeps its reader. The shared rows are of the memory tool's lineage, so a route that names a
/// person folds, corrects and retires them, for every other reader too.
#[tokio::test]
async fn a_successor_and_a_fold_stand_under_the_predecessors_scope() {
    let daemon = KernelDaemon::start().await;
    let alice = Reader::open(&daemon, 21, daemon.project(), "a", Some("alice")).await;
    let bob = Reader::open(&daemon, 22, daemon.project(), "b", Some("bob")).await;
    let rows = vec![
        insert(alone(row("own", 1, "own"))),
        insert(alone(row("own-later", 2, "own later"))),
        insert(alone(of_the_tool(row("noted", 1, "noted")))),
        insert(alone(of_the_tool(row("noted-later", 2, "noted later")))),
        insert(of_the_tool(row("shared", 1, "shared"))),
        insert(of_the_tool(row("shared-later", 2, "shared later"))),
    ];
    alice.committed("rows", rows).await;
    let tip = daemon.tip();
    let narrower = alone(of_the_tool(row("shared-2", 2, "hers")));
    for (way, replaced, successor) in [
        ("widens", "own", row("own-2", 2, "everyone's")),
        ("narrows", "shared", narrower),
        ("folds wider", "noted", row("shared-later", 2, "f")),
        (
            "folds wider, marked",
            "own",
            alone(row("shared-later", 2, "f")),
        ),
        (
            "folds narrower",
            "shared",
            alone(row("noted-later", 2, "f")),
        ),
        (
            "folds narrower, unmarked",
            "shared",
            row("own-later", 2, "f"),
        ),
        ("folds, unmarked", "own", row("own-later", 2, "f")),
        (
            "folds, marked",
            "shared",
            alone(row("shared-later", 2, "f")),
        ),
    ] {
        let answer = alice.commit(way, vec![supersede(replaced, successor)]);
        assert_eq!(answer.await, refused("invalid_input"), "{way}");
    }
    // The revision is judged ahead of the scope.
    let stale = supersede("own", row("own-2", 1, "everyone's"));
    let answer = alice.commit("widens, no newer", vec![stale]).await;
    assert_eq!(answer, refused("revision_not_advanced"));
    assert_eq!(daemon.tip(), tip, "a refused commit writes nothing");
    let taken = vec![
        supersede("own", alone(row("own-later", 2, "f"))),
        supersede("own-later", alone(row("own-3", 3, "own again"))),
        retire_decision("noted"),
        retire_decision("noted-later"),
    ];
    alice.committed("taken", taken).await;
    // Bob folds one shared row of hers into another, and corrects that one.
    let fold = supersede("shared", row("shared-later", 2, "f"));
    bob.committed("fold", vec![fold]).await;
    let folded = daemon.tip();
    let hers = alice.read(json!({})).await;
    assert_eq!(object_ids(&hers), ["own-3", "shared-later"]);
    let correction = supersede("shared-later", of_the_tool(row("bobs", 3, "bob's")));
    bob.committed("correction", vec![correction]).await;
    let hers = alice.read(json!({})).await;
    assert_eq!(object_ids(&hers), ["bobs", "own-3"]);
    assert_eq!(object_ids(&bob.read(json!({})).await), ["bobs"]);
    // Her successor is stored as hers and by her, the fold's survivor as she wrote it, and the shared successor as bob's.
    for (id, at, author, applies_to) in [
        ("own-3", folded, "alice", Some("alice")),
        ("shared-later", folded, "alice", None),
        ("bobs", daemon.tip(), "bob", None),
    ] {
        let expected = DecisionAttribution {
            author: Some(author.to_owned()),
            applies_to: applies_to.map(str::to_owned),
        };
        let stored = (daemon.store()).decisions_for_objects_as_of(&[id.to_owned()], at);
        assert_eq!(stored.unwrap().remove(0).attribution, expected, "{id}");
    }
    // Alice retires bob's, and he reads it no more.
    alice.committed("gone", vec![retire_decision("bobs")]).await;
    assert!(object_ids(&bob.read(json!({})).await).is_empty());
    daemon.shutdown().await;
}

/// O2.5. Every reader of the project is served its rows, so from a route that names a person the agent replaces, folds
/// and retires none but those of the memory tool's lineage, whatever lineage the successor claims, whichever source
/// kind it sends and whoever wrote the row: the made-up lineage's rows are the person's own writes. Neither a made-up
/// lineage that begins and ends as the tool's nor that of capture is excepted, the latter also where the tool has
/// revised the row. A fold is judged by the row that it ends, also where it keeps a row of the tool's lineage, and
/// each change of a commit is judged, also behind one that the route may make. The refusal stands behind that of the
/// successor's domain and ahead of the looks at its revision, at whom it is for and at the fact to fold into. It is
/// asked of a row that has ended and of an observation too, which a mark and a route that names nobody are told is
/// absent. Every reader is served what it was before. At the end the agent corrects the tool's row, which a route
/// that names nobody wrote, and retires its successor, and the other readers are served neither.
#[tokio::test]
async fn an_agent_on_a_named_route_rewrites_no_row_of_the_project_but_the_tools() {
    let daemon = KernelDaemon::start().await;
    let alice = Reader::open(&daemon, 21, daemon.project(), "a", Some("alice")).await;
    let bob = Reader::open(&daemon, 22, daemon.project(), "b", Some("bob")).await;
    let none = Reader::open(&daemon, 23, daemon.project(), "n", None).await;
    const CAPTURE: &str = "memory_capture";
    const MADE_UP: &str = "eidnara_memory_eidnara_memory";
    let written_by_her = vec![
        insert(on(MADE_UP, row("shared", 1, "shared"))),
        insert(on(MADE_UP, row("shared-later", 9, "shared later"))),
    ];
    alice.committed("her rows", written_by_her).await;
    let rows = vec![
        insert(on(CAPTURE, row("captured", 1, "captured"))),
        insert(on(CAPTURE, row("revised-later", 9, "captured later"))),
        insert(of_the_tool(row("tools-later", 9, "the tool's"))),
    ];
    none.committed("rows", rows).await;
    // The tool's revision keeps the lineage of the row that it revises.
    let revised = on(CAPTURE, row("revised", 2, "captured"));
    let revised = supersede("captured", revised);
    none.committed("revised", vec![revised]).await;
    let seen = targets::observe("seen", "shared", "about");
    none.committed("seen", vec![seen]).await;
    let elsewhere = daemon.data_home().join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    let other = Reader::open(&daemon, 24, &elsewhere, "e", None).await;
    let theirs = insert(row("theirs", 9, "theirs"));
    other.committed("theirs", vec![theirs]).await;

    let served = async || {
        let mut pages = Vec::new();
        for reader in [&alice, &bob, &none] {
            pages.push(reader.read(json!({})).await);
        }
        pages
    };
    let (tip, before) = (daemon.tip(), served().await);
    let next = row("next", 9, "next");
    let corrected = of_the_tool(row("tools-next", 10, "the tool's, corrected"));
    let corrects = supersede("tools-later", corrected);
    for (target, source_id) in [("shared", MADE_UP), ("revised", CAPTURE)] {
        let same = on(source_id, next.clone());
        let stale = on(source_id, row("next", 0, "next"));
        let fold = on(source_id, row(&format!("{target}-later"), 9, "f"));
        let into_the_tools = of_the_tool(row("tools-later", 9, "f"));
        // The fact to fold into is looked up behind the refusal: a route that names nobody is told that it is absent.
        let foreign = supersede(target, row("theirs", 9, "f"));
        let answer = none.commit("folds abroad", vec![foreign.clone()]).await;
        assert_eq!(answer, refused("not_found"), "{target}");
        for (way, operation) in [
            ("folds abroad", foreign),
            ("replaces", supersede(target, same.clone())),
            ("folds", supersede(target, fold.clone())),
            ("folds into the tool's", supersede(target, into_the_tools)),
            ("retires", retire_decision(target)),
            (
                "as the tool's",
                supersede(target, of_the_tool(next.clone())),
            ),
            ("for herself", supersede(target, alone(same.clone()))),
            ("folds for herself", supersede(target, alone(fold))),
            ("no newer revision", supersede(target, stale)),
        ] {
            for by in ["assistant", "user"] {
                let by = json!({"source_kind": by});
                let answer = alice.commit_with(way, vec![operation.clone()], by.clone());
                let refusal = refused("admission_policy");
                assert_eq!(answer.await, refusal, "{way} {target} {by}");
            }
        }
        // Behind a correction of the tool's row in the same commit, which the route may make, and neither is written.
        for operation in [retire_decision(target), supersede(target, same.clone())] {
            let behind = vec![corrects.clone(), operation];
            let answer = alice.commit("behind", behind).await;
            assert_eq!(answer, refused("admission_policy"), "{target}");
        }
        let mut of_the_daemon = same;
        of_the_daemon["domain_id"] = json!("user-statements");
        let taken = supersede(target, of_the_daemon);
        let answer = alice.commit("domain", vec![taken]).await;
        assert_eq!(answer, refused("invalid_input"), "{target}");
    }
    for (target, source_id) in [("captured", CAPTURE), ("oo-seen", "lineage")] {
        let next = on(source_id, next.clone());
        for operation in [retire_decision(target), supersede(target, next)] {
            for (reader, word) in [(&alice, "admission_policy"), (&none, "not_found")] {
                let answer = reader.commit("gone", vec![operation.clone()]).await;
                assert_eq!(answer, refused(word), "{} {operation}", reader.session);
            }
        }
        let mark = json!({"op": "disposition", "object_id": target, "event": "mark_stale"});
        let answer = alice.commit("mark", vec![mark]).await;
        assert_eq!(answer, refused("not_found"), "{target}");
    }
    assert_eq!(daemon.tip(), tip, "a refused commit writes nothing");
    let after = served().await;
    assert_eq!(after, before);
    let all = [
        "oo-seen",
        "revised",
        "revised-later",
        "shared",
        "shared-later",
        "tools-later",
    ];
    for page in &after {
        assert_eq!(object_ids(page), all);
    }
    // Alone, the correction that stood first in the commits of two is taken, and so is a retirement of its successor:
    // the agent of a named route revises a row of the tool's that a route that names nobody wrote, and archives.
    alice.committed("corrected", vec![corrects]).await;
    let archived = vec![retire_decision("tools-next")];
    alice.committed("archived", archived).await;
    for reader in [&bob, &none] {
        assert_eq!(object_ids(&reader.read(json!({})).await), all[..5]);
    }
    daemon.shutdown().await;
}

/// O2.5. The daemon's own records of the project are held to the rule too: a failed command, a fact that an earlier
/// build stored on a lineage or under an id longer than a write may name today, and an attestation of the verifier, here
/// a row of its ids, source kind and classes. From a route that names a person the agent neither retires nor marks one,
/// and folds no fact of the long lineage, and the person's own mark is applied. A route that names nobody retires each
/// and folds.
#[tokio::test]
async fn an_agent_on_a_named_route_changes_no_record_that_the_daemon_wrote_for_the_project() {
    use daemon::attestation_verifier::attest::Identity;
    use daemon::kernel_route_fixtures::{admission, intent, memory_decision_spec, verify_decision};
    use kernel::{EventKind, SourceClass, TaintClass};
    let daemon = KernelDaemon::start().await;
    let alice = Reader::open(&daemon, 21, daemon.project(), "a", Some("alice")).await;
    let none = Reader::open(&daemon, 23, daemon.project(), "n", None).await;
    none.committed("first", vec![insert(row("first", 1, "first"))])
        .await;
    let scope = format!("project:{}", daemon.project_digest());
    let attestation = Identity::of("first", &"a".repeat(40));
    let (overlong, long_id) = ("l".repeat(8_193), "o".repeat(513));
    let agents = (SourceClass::ModelInference, TaintClass::AssistantInference);
    let write = |envelope: &mut kernel::Envelope<'_>| {
        let failed = format!("tool_failure:{}", "a".repeat(64));
        for (at, (id, source_id, revision)) in [
            ("failed", &failed, 1),
            ("overlong", &overlong, 1),
            ("folded", &overlong, 1),
            ("folded-later", &overlong, 2),
            (&long_id, &"lineage".to_owned(), 1),
        ]
        .into_iter()
        .enumerate()
        {
            let mut spec = memory_decision_spec(id, &scope, "PROJECT_RULES", "a fact");
            spec.decision_id = format!("d-{at}");
            spec.source_kind = "assistant".to_owned();
            (spec.source_id, spec.source_revision) = (source_id.clone(), revision);
            envelope.insert_decision(spec)?;
            envelope.record_admission(admission(id, EventKind::Other, None, agents))?;
        }
        let mut spec = memory_decision_spec(&attestation.object_id, &scope, "PROJECT_RULES", "a");
        spec.decision_id = attestation.decision_id.clone();
        spec.source_kind = "verifier".to_owned();
        spec.source_id = attestation.source_id.clone();
        envelope.insert_decision(spec)?;
        verify_decision(envelope, &attestation.object_id)?;
        Ok(String::new())
    };
    let store = daemon.store();
    kernel::earlier_build_ids::admit(|| store.commit(intent("daemon's"), write)).unwrap();
    // A fold keeps the later fact's stored row, so the request can name a lineage within the bound.
    let tip = daemon.tip();
    let fold = supersede("folded", row("folded-later", 2, "f"));
    let answer = alice.commit("fold", vec![fold.clone()]).await;
    assert_eq!(answer, refused("admission_policy"));
    assert_eq!(daemon.tip(), tip, "a refused commit writes nothing");
    let folded = none.commit("fold", vec![fold]).await;
    assert_eq!(folded["merged"], json!(["folded-later"]), "{folded}");
    let records = ["failed", "overlong", &long_id, &attestation.object_id];
    for (at, id) in records.into_iter().enumerate() {
        let tip = daemon.tip();
        let mark = json!({"op": "disposition", "object_id": id, "event": "mark_stale"});
        for operation in [retire_decision(id), mark.clone()] {
            let answer = alice.commit("agent", vec![operation.clone()]).await;
            assert_eq!(answer, refused("admission_policy"), "{operation}");
        }
        assert_eq!(daemon.tip(), tip, "a refused commit writes nothing");
        let hers = json!({"source_kind": "user"});
        let key = format!("record {at}");
        let marked = alice.commit_with(&key, vec![mark], hers).await;
        assert_eq!(
            marked["dispositions"][0]["disposition"], "stale",
            "{marked}"
        );
        none.committed(&key, vec![retire_decision(id)]).await;
    }
    daemon.shutdown().await;
}

/// A decision that the user stated takes no successor, of whichever `principal_only`, also on the memory tool's lineage.
/// On a route that names a person the admission policy says so ahead of the look at that member, for the project's
/// decision and for one that she alone reads. A route that names nobody may not send `true` at all, and is told so
/// first.
#[tokio::test]
async fn the_other_mark_on_a_stated_decision_is_judged_behind_the_admission_policy() {
    use daemon::kernel_route_fixtures::{admission, intent, memory_decision_spec};
    use kernel::{EventKind, SourceClass, TaintClass};
    let daemon = KernelDaemon::start().await;
    let alice = Reader::open(&daemon, 21, daemon.project(), "a", Some("alice")).await;
    let none = Reader::open(&daemon, 23, daemon.project(), "n", None).await;
    let ours = insert(row("ours", 1, "ours"));
    let hers = insert(alone(row("hers", 1, "hers")));
    alice.committed("rows", vec![ours, hers]).await;
    let project = format!("project:{}", daemon.project_digest());
    let her_scope = format!("{project}:{ALICE}");
    let written = daemon.store().commit(intent("stated"), |envelope| {
        for (id, scope) in [("stated", &project), ("stated-hers", &her_scope)] {
            let mut spec = memory_decision_spec(id, scope, "PROJECT_RULES", id);
            spec.source_id = "eidnara_memory".to_owned();
            envelope.insert_decision(spec)?;
            let user = (SourceClass::ExplicitUser, TaintClass::UserExplicit);
            envelope.record_admission(admission(id, EventKind::AcceptedAdr, None, user))?;
        }
        Ok(String::new())
    });
    written.unwrap();
    let tip = daemon.tip();
    let next = of_the_tool(row("next", 9, "next"));
    for (reader, target, spec, word) in [
        (&alice, "stated", alone(next.clone()), "admission_policy"),
        (&alice, "stated-hers", next.clone(), "admission_policy"),
        (&none, "stated", alone(next), "invalid_input"),
    ] {
        let answer = reader.commit(target, vec![supersede(target, spec)]).await;
        assert_eq!(answer, refused(word), "{} {target}", reader.session);
    }
    assert_eq!(daemon.tip(), tip, "a refused commit writes nothing");
    daemon.shutdown().await;
}

/// O2.5, I2 and I4. From a route that names a person a mark on a row of the project is refused unless it is the
/// person's own word, whichever of the route's five marks it is, also where it lowers its class to an agent's, where
/// the row is of the memory tool's lineage, where the person wrote the row herself and where it stands behind a mark
/// that the agent may make: a preview answers what the commit does and neither writes. The person's own is foretold
/// as taken for each of the five, and the one that is sent is applied, for every route of the project. Its replay is
/// answered from the receipt with the first answer, and so is a repeat under its key that would be refused under
/// another.
#[tokio::test]
async fn a_mark_on_a_row_of_the_project_from_a_named_route_is_the_persons_own() {
    let daemon = KernelDaemon::start().await;
    let alice = Reader::open(&daemon, 21, daemon.project(), "a", Some("alice")).await;
    let bob = Reader::open(&daemon, 22, daemon.project(), "b", Some("bob")).await;
    let none = Reader::open(&daemon, 23, daemon.project(), "n", None).await;
    let other = insert(row("other", 1, "other"));
    let tools = insert(of_the_tool(row("tools", 1, "tools")));
    alice.committed("row other", vec![other]).await;
    none.committed("row tools", vec![tools]).await;
    let path = daemon.store().db_path_for_test().to_path_buf();
    let state = || (daemon.tip(), stored_rows(&path));
    let lowered = |to: &str| json!({"source_kind": "user", "asserted_taint_class": to});
    let agents = [
        json!({"source_kind": "assistant"}),
        json!({"source_kind": "model"}),
        json!({"source_kind": "memory_classifier"}),
        lowered("assistant_inference"),
        lowered("personal"),
        lowered("unclassifiable"),
    ];
    for target in ["other", "tools"] {
        let file = json!({"path": "src/a.rs", "git_object_id": "a".repeat(40)});
        let stale = json!({"op": "disposition", "object_id": target, "event": "mark_stale"});
        let cites = json!({"event": "contradict", "evidence_ref": file});
        let contradicts = merged(stale.clone(), cites);
        let private = format!("private-{target}");
        let own = insert(alone(row(&private, 1, "her own")));
        alice.committed(&private, vec![own]).await;
        let on_hers = merged(stale.clone(), json!({"object_id": private}));
        let laid = state();
        let refusal = refused("admission_policy");
        // Each mark of the route, with the disposition that the kernel's table gives it.
        for (mark, event, disposition) in [
            (&stale, "mark_stale", "stale"),
            (&contradicts, "contradict", "contradicted"),
            (&contradicts, "mark_disputed", "disputed"),
            (&stale, "explicit_reject", "rejected"),
            (&stale, "quarantine", "quarantined"),
        ] {
            let marks = vec![merged(mark.clone(), json!({"event": event}))];
            for by in &agents {
                for preview in [true, false] {
                    let members = merged(by.clone(), json!({"preview": preview}));
                    let answer = alice.commit_with("agent", marks.clone(), members).await;
                    assert_eq!(answer, refusal, "{marks:?} {by} {preview}");
                }
            }
            // The person's own word is foretold as taken.
            let hers = json!({"source_kind": "user", "preview": true});
            let foretold = alice.commit_with("hers", marks, hers).await;
            let told = &foretold["previews"][0]["disposition"];
            assert_eq!(told, disposition, "{event}: {foretold}");
        }
        // Behind a mark on a row of her own, which stands alone under the same key once the other is taken out.
        let batch = format!("batch {target}");
        for preview in [true, false] {
            let marks = vec![on_hers.clone(), stale.clone()];
            let answer = alice.commit_with(&batch, marks, json!({"preview": preview}));
            assert_eq!(answer.await, refusal, "{preview}");
        }
        assert_eq!(state(), laid, "neither a refused mark nor a preview writes");
        let taken = alice.commit(&batch, vec![on_hers]).await;
        assert_eq!(taken["receipt"]["replayed"], false, "{taken}");
        let laid = state();

        let sent = async |by: &str, preview: bool| {
            let members = json!({"source_kind": by, "preview": preview});
            let mark = vec![contradicts.clone()];
            alice.commit_with(target, mark, members).await
        };
        // Search serves a row until a mark contradicts it.
        let served = async |ids: &[&str]| {
            for reader in [&bob, &none] {
                let page = reader.read(json!({"object_ids": [target]})).await;
                assert_eq!(object_ids(&page), ids, "{}", reader.session);
            }
        };
        let foretold = sent("user", true).await;
        assert_eq!(state(), laid, "a preview writes nothing");
        served(&[target]).await;
        let applied = sent("user", false).await;
        assert_eq!(applied["receipt"]["replayed"], false, "{applied}");
        served(&[]).await;
        let of = |answer: &Value| answer[0]["disposition"].clone();
        let marks = [&foretold["previews"], &applied["dispositions"]].map(of);
        assert_eq!(marks, ["contradicted", "contradicted"]);
        // Another commit moves the tip, so an answer made anew would differ from the first.
        let between = insert(row(&format!("between-{target}"), 1, "between"));
        none.committed(&format!("between {target}"), vec![between])
            .await;
        let marked = state();
        let mut first = applied;
        first["receipt"]["replayed"] = json!(true);
        for by in ["user", "assistant"] {
            assert_eq!(sent(by, false).await, first, "{by}");
            let previewed = sent(by, true).await;
            let expected = (&first["receipt"], &json!([]));
            let told = (&previewed["receipt"], &previewed["previews"]);
            assert_eq!(told, expected, "{by}: {previewed}");
        }
        assert_eq!(state(), marked);
    }
    daemon.shutdown().await;
}

/// The erase is the operator's and asks for no lineage. A named route's erase of a row of the project answers as that of
/// a route that names nobody does on a second store of the same history, leaves the same rows, and takes the text.
#[tokio::test]
async fn an_erase_from_a_named_route_takes_a_row_of_the_project_as_one_from_any_other() {
    const TEXT: &str = "harbor lantern";
    let mut told = Vec::new();
    for principal in [Some("alice"), None] {
        let daemon = KernelDaemon::start().await;
        let none = Reader::open(&daemon, 21, daemon.project(), "n", None).await;
        let eraser = Reader::open(&daemon, 22, daemon.project(), "e", principal).await;
        let rows = vec![
            insert(row("other", 1, TEXT)),
            insert(of_the_tool(row("tools", 1, TEXT))),
            insert(row("kept", 1, "kept")),
        ];
        none.committed("rows", rows).await;
        let db = rusqlite::Connection::open(daemon.store().db_path_for_test()).unwrap();
        // Each row's id, its payload and the commit that ended it.
        let stored = || {
            let sql = "SELECT object_id || ' ' || CAST(decision_payload AS TEXT) || ' '
                || ifnull(invalidated_commit_seq, 'live') FROM decisions ORDER BY object_id";
            let mut rows = db.prepare(sql).unwrap();
            let rows = rows.query_map([], |row| row.get::<_, String>(0)).unwrap();
            rows.map(Result::unwrap).collect::<Vec<_>>()
        };
        let held = |rows: &[String]| rows.iter().filter(|row| row.contains(TEXT)).count();
        assert_eq!(held(&stored()), 2);
        let mut answers = Vec::new();
        for target in ["other", "tools"] {
            let erase = json!({"op": "erase_decision", "object_id": target, "operator_id": "o"});
            let answer = eraser.commit(target, vec![erase]).await;
            assert_eq!(answer["state"]["kind"], "available", "{answer}");
            assert_eq!(answer["erase"], json!({"state": "done", "joined": []}));
            answers.push(of_project(&daemon, &answer));
        }
        let page = none.read(json!({})).await;
        assert_eq!(object_ids(&page), ["kept"]);
        let left = stored();
        assert_eq!((left.len(), held(&left)), (3, 0), "{left:?}");
        told.push((answers, left));
        daemon.shutdown().await;
    }
    assert_eq!(told[0], told[1]);
}

/// A page of `kernel.read` names the scope of each row: the project's, and for a row that one person alone reads the
/// `entity` value of that person behind it. The project's digest is of its root, and [`ALICE`] is the value that the
/// wire document gives.
#[tokio::test]
async fn a_page_names_the_two_forms_of_a_rows_scope() {
    use sha2::Digest as _;
    let daemon = KernelDaemon::start().await;
    let alice = Reader::open(&daemon, 21, daemon.project(), "a", Some("alice")).await;
    let ours = insert(row("ours", 1, "ours"));
    let hers = insert(alone(row("hers", 1, "hers")));
    alice.committed("rows", vec![ours, hers]).await;
    let page = alice.read(json!({})).await;
    let rows = page["rows"].as_array().unwrap().iter();
    let mut scopes: Vec<_> = rows
        .map(|row| [&row["object"]["object_id"], &row["scope_id"]].map(|id| id.as_str().unwrap()))
        .collect();
    scopes.sort_unstable();
    let root = daemon.project().canonicalize().unwrap();
    let digest = sha2::Sha256::digest(root.as_os_str().as_encoded_bytes());
    let ours = format!("project:{digest:x}");
    let hers = format!("{ours}:{ALICE}");
    assert_eq!(scopes, [["hers", &*hers], ["ours", &*ours]]);
    daemon.shutdown().await;
}

/// I2 and I4. A commit is answered from its receipt on a route that names the principal it was applied for. On a route
/// that names another, or none, the same operation under the same key is one never sent; a route that names none
/// keeps its receipts where they were. The marks of a route that names a person are the person's own, and that of the
/// route that names nobody is its agent's.
#[tokio::test]
async fn a_receipt_answers_its_own_reader_alone() {
    let daemon = KernelDaemon::start().await;
    let alice = Reader::open(&daemon, 21, daemon.project(), "a", Some("alice")).await;
    let again = Reader::open(&daemon, 22, daemon.project(), "a2", Some("alice")).await;
    let bob = Reader::open(&daemon, 23, daemon.project(), "b", Some("bob")).await;
    let none = Reader::open(&daemon, 24, daemon.project(), "n", None).await;
    let shared = insert(row("shared", 1, "shared"));
    none.committed("shared", vec![shared]).await;
    let mark = vec![json!({"op": "disposition", "object_id": "shared", "event": "mark_stale"})];
    for (reader, by, replayed) in [
        (&alice, "user", false),
        (&again, "user", true),
        (&bob, "user", false),
        (&none, "assistant", false),
    ] {
        let tip = daemon.tip();
        let by = json!({"source_kind": by});
        let marked = reader.commit_with("mark", mark.clone(), by).await;
        assert_eq!(marked["receipt"]["replayed"], replayed, "{marked}");
        let moved = daemon.tip() - tip;
        assert_eq!(moved, i64::from(!replayed), "{}", reader.session);
    }
    let hers = vec![insert(alone(row("hers", 1, "hers")))];
    let first = alice.commit("key", hers.clone()).await;
    assert_eq!(first["receipt"]["replayed"], false, "{first}");
    let tip = daemon.tip();
    let replayed = again.commit("key", hers).await;
    assert_eq!(replayed["receipt"]["replayed"], true, "{replayed}");
    assert_eq!(daemon.tip(), tip, "a replay writes nothing");
    let ours = none
        .commit("key", vec![insert(row("ours", 1, "ours"))])
        .await;
    assert_eq!(ours["receipt"]["replayed"], false, "{ours}");

    let db = rusqlite::Connection::open(daemon.store().db_path_for_test()).unwrap();
    let keys =
        "SELECT operation_key FROM operation_receipts WHERE producer='plugin' ORDER BY commit_seq";
    let mut keys = db.prepare(keys).unwrap();
    let keys = keys.query_map([], |row| row.get::<_, String>(0)).unwrap();
    let project = daemon.project_digest();
    let expected = [
        format!("{project}:commit:shared"),
        format!("{project}:{ALICE}:commit:mark"),
        format!("{project}:{BOB}:commit:mark"),
        format!("{project}:commit:mark"),
        format!("{project}:{ALICE}:commit:key"),
        format!("{project}:commit:key"),
    ];
    assert_eq!(keys.map(Result::unwrap).collect::<Vec<_>>(), expected);
    daemon.shutdown().await;
}

/// The scope of an erased write's key. `writer` writes the record `note` under it and `eraser` erases it. `again`, a
/// route of the same project and principal, is then answered one word for the write and for a preview, and nothing is
/// written. To each route of `outside` the same key is a fresh one: a preview judges the record `live` of its project,
/// the same insert is refused for its object id alone, and an insert of a new one is applied. `again` is
/// answered as before behind those.
async fn assert_an_erased_writes_key_stays_in_its_scope(
    [writer, eraser, again]: [&Reader<'_>; 3],
    outside: &[&Reader<'_>],
) {
    let daemon = writer.daemon;
    let note = vec![insert(row("note", 1, "the note"))];
    writer.committed("key", note.clone()).await;
    let erase = json!({"op": "erase_decision", "object_id": "note", "operator_id": "operator-1"});
    eraser.committed("erase", vec![erase]).await;
    let preview = async |reader: &Reader<'_>| {
        let mark = json!({"op": "disposition", "object_id": "live", "event": "mark_stale"});
        let hers = json!({"preview": true, "source_kind": "user"});
        reader.commit_with("key", vec![mark], hers).await
    };
    let written = || {
        let db = rusqlite::Connection::open(daemon.store().db_path_for_test()).unwrap();
        let events = "SELECT COUNT(*) FROM change_event";
        let events: i64 = db.query_row(events, [], |row| row.get(0)).unwrap();
        (daemon.tip(), events)
    };
    let reused = refused("operation_key_reused");

    let behind = written();
    assert_eq!(again.commit("key", note.clone()).await, reused);
    assert_eq!(preview(again).await, reused);
    assert_eq!(written(), behind);
    for reader in outside {
        let session = reader.session;
        let behind = written();
        let judged = preview(reader).await;
        assert_eq!(judged["previews"][0]["object_id"], "live", "{judged}");
        assert_eq!(judged.get("receipt"), None, "{session}: {judged}");
        let same = reader.commit("key", note.clone()).await;
        assert_eq!(same, refused("already_exists"), "{session}");
        assert_eq!(written(), behind, "{session}");
        let new = insert(row(&format!("new-{session}"), 1, "new"));
        let applied = reader.commit("key", vec![new]).await;
        assert_eq!(applied["state"]["kind"], "available", "{applied}");
        assert_eq!(applied["receipt"]["replayed"], false, "{applied}");
        assert_eq!(daemon.tip(), behind.0 + 1, "{session}");
    }
    assert_eq!(again.commit("key", note).await, reused);
}

/// Alice's write of a shared record, erased by a route that names no principal, marks the key for her routes alone.
#[tokio::test]
async fn an_erased_writes_key_is_refused_to_the_principal_that_wrote_alone() {
    let daemon = KernelDaemon::start().await;
    let alice = Reader::open(&daemon, 21, daemon.project(), "a", Some("alice")).await;
    let again = Reader::open(&daemon, 22, daemon.project(), "a2", Some("alice")).await;
    let bob = Reader::open(&daemon, 23, daemon.project(), "b", Some("bob")).await;
    let none = Reader::open(&daemon, 24, daemon.project(), "n", None).await;
    none.committed("live", vec![insert(row("live", 1, "live"))])
        .await;
    assert_an_erased_writes_key_stays_in_its_scope([&alice, &none, &again], &[&bob, &none]).await;
    daemon.shutdown().await;
}

/// The write of a route that names no principal marks the key for the routes that name none, and not for alice's.
#[tokio::test]
async fn an_erased_writes_key_of_no_principal_is_free_to_one_that_is_named() {
    let daemon = KernelDaemon::start().await;
    let none = Reader::open(&daemon, 21, daemon.project(), "n", None).await;
    let again = Reader::open(&daemon, 22, daemon.project(), "n2", None).await;
    let alice = Reader::open(&daemon, 23, daemon.project(), "a", Some("alice")).await;
    none.committed("live", vec![insert(row("live", 1, "live"))])
        .await;
    assert_an_erased_writes_key_stays_in_its_scope([&none, &none, &again], &[&alice]).await;
    daemon.shutdown().await;
}

/// A write marks its key in its own project: a route bound to another root finds the same key free.
#[tokio::test]
async fn an_erased_writes_key_is_free_in_another_project() {
    let daemon = KernelDaemon::start().await;
    let elsewhere = tempfile::tempdir().unwrap();
    let ours = Reader::open(&daemon, 21, daemon.project(), "o", None).await;
    let theirs = Reader::open(&daemon, 22, elsewhere.path(), "t", None).await;
    theirs
        .committed("live", vec![insert(row("live", 1, "live"))])
        .await;
    assert_an_erased_writes_key_stays_in_its_scope([&ours; 3], &[&theirs]).await;
    daemon.shutdown().await;
}

/// RM1 and I3. The publisher of the shared search projection leaves a record that one principal alone reads out of
/// it, by its reason, and publishes the shared one beside it; her corrected record adds nothing either.
#[tokio::test]
async fn the_shared_projections_publisher_leaves_the_record_out() {
    use daemon::claim_sources::{ClaimExclusion, ClaimMaterializer};
    use kernel::source_identity::OccurrenceClass;
    use std::num::{NonZeroU64, NonZeroUsize};
    let daemon = KernelDaemon::start().await;
    let store = daemon.store();
    ClaimMaterializer::register(&store, 1).unwrap();
    let alice = Reader::open(&daemon, 21, daemon.project(), "a", Some("alice")).await;
    let hers = insert(alone(row("hers", 1, "harbor lantern")));
    let ours = insert(row("ours", 1, "harbor"));
    alice.committed("rows", vec![hers, ours]).await;
    let later = supersede("hers", alone(row("hers-2", 2, "harbor lantern later")));
    alice.committed("later", vec![later]).await;

    let bounds = kernel::CommitPageBounds {
        max_commits: NonZeroUsize::new(64).unwrap(),
        max_rows: NonZeroUsize::new(256).unwrap(),
        max_payload_bytes: NonZeroU64::new(1 << 20).unwrap(),
    };
    let report = ClaimMaterializer::new(&store, kernel::ProviderEgress::LocalOnly)
        .run_episode(bounds, 1)
        .unwrap();
    // The shared record's summary and rationale, and its summary again as promoted memory.
    assert_eq!(report.published, 3, "{report:?}");
    let left_out = ["hers", "hers-2"].map(|id| (id.to_owned(), ClaimExclusion::OnePrincipal));
    assert_eq!(report.exclusions, left_out);
    let live = |class| {
        let budget = kernel::applicability::EvalBudget::unbounded();
        let rows = NonZeroUsize::new(64).unwrap();
        let page = store.live_source_descriptors(class, daemon.tip(), None, rows, &budget);
        let page = page.unwrap().rows.into_iter();
        page.map(|row| row.detail.identity[0].1.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(live(OccurrenceClass::CanonicalClaims), ["ours", "ours"]);
    assert_eq!(live(OccurrenceClass::PromotedMemory), ["ours"]);
    daemon.shutdown().await;
}

/// RM1. The ranked search behind the plugins' tool returns no record of one principal, on her own route's scope either:
/// with her record in the store it answers what it answered without it, though the record holds the words of the
/// question. A record of the workspace with the same words is returned.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_ranked_search_returns_no_record_of_one_principal() {
    use support::query_route::{Fixture, entry_ids, request_budget};
    let mut fixture = Fixture::build().await;
    let ask = |fixture: &Fixture| {
        let hers = fixture.project.clone().with_entity(ALICE);
        [&hers, &fixture.project].map(|scope| {
            let (_token, budget) = request_budget(10_000);
            let answer = fixture.run_with_scope(scope, budget.shared()).unwrap();
            entry_ids(&answer.body)
        })
    };
    let commit = async |fixture: &Fixture, id: &str, spec: Value| {
        let project = fixture.daemon.project();
        let alice = Reader::open(&fixture.daemon, 21, project, "a", Some("alice")).await;
        alice.committed(id, vec![insert(spec)]).await;
    };
    let before = ask(&fixture);
    let text = "Keep the public contract explicit.";
    commit(&fixture, "hers", alone(row("hers", 1, text))).await;
    fixture.rebuild_projection();
    assert_eq!(ask(&fixture), before);
    commit(&fixture, "ours", row("ours", 1, text)).await;
    fixture.rebuild_projection();
    for (with, without) in ask(&fixture).iter().zip(&before) {
        assert!(with.len() > without.len(), "{with:?}");
    }
    // The record that the search gained is the workspace's, and hers is in no answer.
    let (_token, budget) = request_budget(10_000);
    let answer = fixture.run_with_scope(&fixture.project, budget.shared());
    let entries = answer.unwrap().body["entries"].take();
    let of = |entry: &Value| {
        entry["canonical"]["decision_object_id"]
            .as_str()
            .map(str::to_owned)
    };
    let records: Vec<String> = entries.as_array().unwrap().iter().filter_map(of).collect();
    assert!(
        records.contains(&"ours".to_owned()) && !records.contains(&"hers".to_owned()),
        "{records:?}"
    );
    fixture.daemon.shutdown().await;
}

/// Every row of the tables that hold a record, as text.
fn stored_rows(store: &Path) -> Vec<String> {
    let db = rusqlite::Connection::open(store).unwrap();
    let mut dump = Vec::new();
    for table in [
        "object_registry",
        "decisions",
        "scopes",
        "scope_term",
        "admission_decisions",
    ] {
        let mut rows = db
            .prepare(&format!("SELECT * FROM {table} ORDER BY rowid"))
            .unwrap();
        let columns = rows.column_count();
        let row = |row: &rusqlite::Row<'_>| {
            let values = (0..columns).map(|index| format!("{:?}", row.get_ref(index).unwrap()));
            Ok(format!("{table} {}", values.collect::<Vec<_>>().join(" ")))
        };
        dump.extend(rows.query_map([], row).unwrap().map(Result::unwrap));
    }
    dump
}

/// The format epoch and the schema digest that the build of `contract-release-1` marks a store with.
const RELEASE_1_FORMAT: &str = "1 7a3a869af2d00c1767c0e578ef065b4241255920c2510d0063f8d28361d26b03";

/// RM5. A store that the build of `contract-release-1` wrote, laid down here from literals, opens with no row
/// rewritten; every key, revision and text reads as it was to a route that names a principal and to one that names
/// none, no stored row holding an author or an `applies_to`; and its lineage, which is not the memory tool's, goes on
/// under the same scope from the route that names none.
#[tokio::test]
async fn an_earlier_store_reads_back_as_it_was() {
    let first = KernelDaemon::start().await;
    let digest = first.project_digest();
    let path = first.store().db_path_for_test().to_path_buf();
    assert_eq!(first.tip(), 0);
    let data = first.shutdown_keeping_data().await;
    let rows = include_str!("principal_records/release_1_rows.sql").replace("{P}", &digest);
    let db = rusqlite::Connection::open(&path).unwrap();
    // The schema that the rows are laid into is that build's own.
    let format = "SELECT format_epoch || ' ' || schema_digest FROM kernel_format_marker";
    let format = db.query_row(format, [], |row| row.get::<_, String>(0));
    assert_eq!(format.unwrap(), RELEASE_1_FORMAT);
    db.execute_batch(&rows).unwrap();
    drop(db);
    let laid = stored_rows(&path);

    let daemon = KernelDaemon::start_in(data, None).await;
    assert_eq!(daemon.project_digest(), digest);
    let none = Reader::open(&daemon, 21, daemon.project(), "n", None).await;
    let alice = Reader::open(&daemon, 22, daemon.project(), "a", Some("alice")).await;
    for reader in [&none, &alice] {
        for (as_of, first) in [
            (1, json!(["early-1", 1, "first text", "said in release 1"])),
            (2, json!(["early-3", 2, "third text", "said in release 1"])),
        ] {
            let page = reader.read(json!({"as_of": as_of})).await;
            let rows = page["rows"].as_array().unwrap().iter().map(|row| {
                let (object, said) = (&row["object"], &row["decision"]["payload"]);
                let (id, revision) = (&object["object_id"], &object["source_revision"]);
                json!([id, revision, said["summary"], said["rationale"]])
            });
            let second = json!(["early-2", 4, "second text", "said in release 1"]);
            assert_eq!(rows.collect::<Vec<_>>(), [first, second]);
        }
        let chain = reader.call("kernel.chain", json!({"ids": ["early-1"]}));
        assert_eq!(chain.await["chains"][0]["head_id"], "early-3");
    }
    let named = (daemon.store()).decisions_for_objects_as_of(&["early-2".to_owned()], 2);
    let unnamed = DecisionAttribution::default();
    assert_eq!(named.unwrap().remove(0).attribution, unnamed);
    assert_eq!(stored_rows(&path), laid);
    let next = supersede("early-3", row("later", 3, "fourth text"));
    none.committed("next", vec![next]).await;
    daemon.shutdown().await;
}

/// The number of sets that a record was served in, and of those a dispute followed, is told to a route that reads the
/// record, and to no other. The shared record is served alone and then beside alice's in one session, and it counts as
/// in a history without hers: one set.
#[tokio::test]
async fn the_use_count_of_a_record_is_told_to_its_readers_alone() {
    let daemon = KernelDaemon::start().await;
    let alice = Reader::open(&daemon, 21, daemon.project(), "a", Some("alice")).await;
    let bob = Reader::open(&daemon, 23, daemon.project(), "b", Some("bob")).await;
    let none = Reader::open(&daemon, 24, daemon.project(), "n", None).await;
    let counts = async |reader: &Reader<'_>, id: &str| {
        let answer = reader.call("review.use_outcome", json!({"object_id": id}));
        let answer = answer.await;
        ["served_sessions", "disputed_after_serve"].map(|count| answer[count].as_u64().unwrap())
    };
    let hers = insert(alone(row("hers", 1, "hers")));
    let ours = insert(row("ours", 1, "ours"));
    alice.committed("rows", vec![hers, ours]).await;
    for (id, text) in [("ours", "fact ours"), ("hers", "fact hers")] {
        lay_facts(&daemon, &[(id, text)]);
        let (told, _) = alice.pass().await;
        assert!(told.contains("fact ours") && told.contains(text), "{told}");
        // The served set is recorded behind the reply.
        for waited in 0.. {
            if counts(&alice, &format!("fact-{id}")).await == [1, 0] {
                break;
            }
            assert!(waited < 500, "the served set was not recorded");
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
    }
    let [on_hers, on_ours] = ["fact-hers", "fact-ours"].map(|id| {
        let file = json!({"path": "src/a.rs", "git_object_id": "a".repeat(40)});
        vec![
            json!({"op": "disposition", "object_id": id, "event": "contradict", "evidence_ref": file}),
        ]
    });
    // Her agent marks her own row, and the workspace's takes her own word.
    alice.committed("on hers", on_hers).await;
    let word = json!({"source_kind": "user"});
    let answer = alice.commit_with("on ours", on_ours, word).await;
    assert_eq!(answer["state"]["kind"], "available", "{answer}");
    for (reader, hers) in [(&alice, [1, 1]), (&bob, [0, 0]), (&none, [0, 0])] {
        assert_eq!(
            counts(reader, "fact-hers").await,
            hers,
            "{}",
            reader.session
        );
        assert_eq!(
            counts(reader, "fact-ours").await,
            [1, 1],
            "{}",
            reader.session
        );
    }
    daemon.shutdown().await;
}

/// A session that alice's route served goes on, over a restart too, on a route that names nobody or bob, as where her name
/// left her settings. Her agent's insert is asked for again there and does not say whose it is: nothing is written, and
/// neither the project nor bob is given what was hers. An insert that says that its row is the project's is taken, and
/// so is each insert of a session that no other principal's route served. What was applied ahead of her first pass
/// replays.
#[tokio::test]
async fn an_insert_in_a_session_of_another_principal_has_to_say_that_it_is_the_projects() {
    let mut daemon = KernelDaemon::start().await;
    let taken = insert(of_the_tool(row("ahead", 1, "ahead of her name")));
    {
        let none = Reader::open(&daemon, 21, daemon.project(), "hers", None).await;
        none.committed("ahead", vec![taken.clone()]).await;
        let alice = Reader::open(&daemon, 22, daemon.project(), "hers", Some("alice")).await;
        alice.pass().await;
        let own = alone(of_the_tool(row("own", 1, "opens in the viewer")));
        alice.committed("own", vec![insert(own)]).await;
        let word = insert(of_the_tool(row("word", 1, "her word for the project")));
        alice.committed("word", vec![word]).await;
    }
    for start in ["first", "second"] {
        for (channel, name) in [(31, None), (32, Some("bob"))] {
            let reader = Reader::open(&daemon, channel, daemon.project(), "hers", name).await;
            let case = format!("{start} {name:?}");
            let tip = daemon.tip();
            let asked = of_the_tool(row(&format!("again-{case}"), 1, "opens in the viewer"));
            let beside = json!({"op": "retire_decision", "object_id": "word"});
            for operations in [
                vec![insert(asked.clone())],
                vec![insert(alone(asked.clone()))],
                vec![beside, insert(asked.clone())],
            ] {
                let answer = reader.commit(&case, operations).await;
                assert_eq!(answer, refused("principal_mismatch"), "{case}");
            }
            assert_eq!(daemon.tip(), tip, "{case}");
            let replayed = reader.commit("ahead", vec![taken.clone()]).await;
            // A receipt answers on a route of its own principal alone.
            let expected = match name {
                None => json!({"kind": "available"}),
                Some(_) => json!({"kind": "invalid", "reason": "principal_mismatch"}),
            };
            assert_eq!(replayed["state"], expected, "{case}");
            assert_eq!(daemon.tip(), tip, "{case}");
            // The same key is free: the refusal left no receipt.
            let mut shared = asked;
            shared["principal_only"] = json!(false);
            let id = shared["object_id"].as_str().unwrap().to_owned();
            reader.committed(&case, vec![insert(shared)]).await;
            let everybody = Reader::open(&daemon, 40, daemon.project(), "any", None).await;
            let served = object_ids(&everybody.read(json!({})).await);
            assert!(served.contains(&id) && !served.contains(&"own".to_owned()));
            // A session of its own takes what does not say so.
            let fresh = format!("fresh-{case}");
            let other = Reader::open(&daemon, 41, daemon.project(), &fresh, name).await;
            other.pass().await;
            let plain = insert(of_the_tool(row(&fresh, 1, "of a session of its own")));
            other.committed(&fresh, vec![plain]).await;
            for route in [reader.route, everybody.route, other.route] {
                daemon.handler().route_gone(route).await;
            }
        }
        if start == "first" {
            daemon = KernelDaemon::start_in(daemon.shutdown_keeping_data().await, None).await;
        }
    }
    let alice = Reader::open(&daemon, 50, daemon.project(), "hers", Some("alice")).await;
    let back = alone(of_the_tool(row("back", 1, "her name is back")));
    alice.committed("back", vec![insert(back)]).await;
    let mut unstated = row("null", 1, "no boolean");
    unstated["principal_only"] = Value::Null;
    let request = commit_request(alice.root, "null", "null", vec![insert(unstated)]);
    let request = merged(request, json!({"session_id": "hers"}));
    let answer = daemon.outcome_on(alice.route, request).await;
    assert!(matches!(answer, PreparedOutcome::Error { code, .. } if code == "invalid_params"));
    daemon.shutdown().await;
}

/// A memory that its writer could not compare with every memory of the project is stored, and the daemon's next pass
/// takes it out where an older one of the same reader, category and lineage stands with the same stored text. The older
/// one stays, and so does each memory that differs in one of these, that the person marked since, or that was stored
/// without the word. A later pass has nothing left to compare.
#[tokio::test]
async fn a_second_copy_that_was_not_compared_ends_at_the_next_pass_and_the_older_one_stays() {
    let daemon = KernelDaemon::start().await;
    let everybody = Reader::open(&daemon, 21, daemon.project(), "n", None).await;
    let alice = Reader::open(&daemon, 22, daemon.project(), "a", Some("alice")).await;
    let secret = ["DB_PASS", "WORD="].concat();
    let note = |id: &str, text: &str| of_the_tool(row(id, 1, text));
    let of_category = |id: &str, text: &str, category: &str| {
        let mut spec = note(id, text);
        spec["decision_kind"] = json!(category);
        spec
    };
    let mark = |id: &str| json!({"op": "disposition", "object_id": id, "event": "mark_stale"});
    for (key, spec) in [
        ("old", note("old", "the harbor opens at six")),
        (
            "masked",
            note("masked", &format!("it wants {secret}q7RzKp2vX9mT")),
        ),
        ("stale", note("stale", "a rule that was marked")),
        ("gone", note("gone", "a rule that was archived")),
        (
            "kind",
            of_category("kind", "one text of two kinds", "NAMING"),
        ),
        (
            "other",
            on("another_lineage", row("other", 1, "another writer's words")),
        ),
        ("shared", note("shared", "hers and everybody's")),
    ] {
        everybody.committed(key, vec![insert(spec)]).await;
    }
    alice
        .committed(
            "hers",
            vec![insert(alone(note("hers", "opens in the viewer")))],
        )
        .await;
    everybody.committed("mark", vec![mark("stale")]).await;
    everybody
        .committed("retire", vec![retire_decision("gone")])
        .await;
    let uncompared = json!({"uncompared": true});
    for (reader, id, spec) in [
        (&everybody, "copy", note("copy", "the harbor opens at six")),
        (
            &everybody,
            "copy-2",
            note("copy-2", "the harbor opens at six"),
        ),
        (
            &everybody,
            "copy-masked",
            note("copy-masked", &format!("it wants {secret}pW4sLn8bYc3Q")),
        ),
        (
            &alice,
            "copy-hers",
            alone(note("copy-hers", "opens in the viewer")),
        ),
        (
            &everybody,
            "kept-text",
            note("kept-text", "the harbor opens at six."),
        ),
        (
            &everybody,
            "kept-stale",
            note("kept-stale", "a rule that was marked"),
        ),
        (
            &everybody,
            "kept-gone",
            note("kept-gone", "a rule that was archived"),
        ),
        (
            &everybody,
            "kept-kind",
            note("kept-kind", "one text of two kinds"),
        ),
        (
            &everybody,
            "kept-other",
            note("kept-other", "another writer's words"),
        ),
        (
            &alice,
            "kept-hers",
            alone(note("kept-hers", "hers and everybody's")),
        ),
        (
            &everybody,
            "kept-marked",
            note("kept-marked", "the harbor opens at six"),
        ),
    ] {
        let answer = reader
            .commit_with(id, vec![insert(spec)], uncompared.clone())
            .await;
        assert_eq!(answer["receipt"]["replayed"], false, "{id}: {answer}");
    }
    everybody
        .committed("mark-since", vec![mark("kept-marked")])
        .await;
    let plain = insert(note("kept-plain", "the harbor opens at six"));
    everybody.committed("plain", vec![plain]).await;
    // The word is no part of the request's digest, so a commit sent again without it is the same one.
    let again = insert(note("copy", "the harbor opens at six"));
    let again = everybody.commit("copy", vec![again]).await;
    assert_eq!(again["receipt"]["replayed"], true, "{again}");

    let pass = || {
        let (memory, kernel) = (daemon.memory_store().unwrap(), daemon.store());
        let now = 1_800_000_000_000;
        sweep_and_sample(&memory, Some(&kernel), now, None, &|| false).unwrap()
    };
    let served = async |reader: &Reader<'_>| {
        let mut ids = object_ids(&reader.read(json!({})).await);
        ids.sort();
        ids
    };
    let before = [served(&everybody).await, served(&alice).await];
    let first = pass();
    assert!(first.healthy && first.advanced);
    let without = |ids: &[String], gone: &[&str]| -> Vec<String> {
        ids.iter()
            .filter(|id| !gone.contains(&id.as_str()))
            .cloned()
            .collect()
    };
    let gone = ["copy", "copy-2", "copy-masked", "copy-hers"];
    assert_eq!(
        before[1]
            .iter()
            .filter(|id| gone.contains(&id.as_str()))
            .count(),
        4
    );
    assert_eq!(served(&everybody).await, without(&before[0], &gone));
    assert_eq!(served(&alice).await, without(&before[1], &gone));
    let tip = daemon.tip();
    let second = pass();
    assert!(second.healthy && !second.advanced);
    assert_eq!(daemon.tip(), tip, "nothing is owed any more");
    daemon.shutdown().await;
}
