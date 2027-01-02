//! Read against the fixture daemon: content byte for byte and `changed` after a correction, also while a
//! correction races the Read (KR1); merged and folded keys (KR2); a retirement (KR3); a foreign key, hidden heads
//! and a key merged into a hidden survivor, each equal to an unwritten key (IS2); `denied` with no daemon call, a
//! spent budget and a lost daemon (PC4, PC5). Merges, folds and hidden rows are written here through a plugin's
//! route, since the case files hold puts, corrections and retirements alone.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use portable_contract::{FindRequest, ReadAnswer, ReadRequest};
use portable_gateway::{
    CallFailed, Daemon as Seam, Gateway, Received, Route, Rows, SeedMemory, SeedStatement,
    Unreachable, Wire, Written,
};
use serde_json::{Value, json};

use super::find::find_request;
use super::{
    ALPHA_ROOT, ALPHA_SESSION, BETA_ROOT, Daemon, ScriptedHost, bind_request, handle_of,
    insert_decision, seeded,
};

/// A put as the memory tool writes one, by `agent:test`.
fn put<'a>(name: &'a str, text: &'a str) -> SeedStatement<'a> {
    SeedStatement::Put {
        name,
        memory: SeedMemory::tool("DECISION", text),
        writer: "agent:test",
    }
}

fn read_request(request_id: &str, handle: &str, key: &str, revision: u64) -> ReadRequest {
    ReadRequest {
        request_id: request_id.to_owned(),
        handle: handle.to_owned(),
        source: "memory".to_owned(),
        key: key.to_owned(),
        revision,
        deadline_ms: 5000,
    }
}

/// The answer of a Read received now, as a JSON value.
async fn read<D: Seam>(gateway: &Gateway<D>, request: &ReadRequest) -> Value {
    read_received(gateway, request, Instant::now()).await
}

/// The answer of a Read received at `at` on the gateway's clock, as a JSON value.
async fn read_received<D: Seam>(gateway: &Gateway<D>, request: &ReadRequest, at: Instant) -> Value {
    let answer: ReadAnswer = gateway.read(request, at).await;
    serde_json::to_value(&answer).unwrap()
}

/// Reads `key` at `revision` under the request id `r-1`.
async fn read_at<D: Seam>(gateway: &Gateway<D>, handle: &str, key: &str, revision: u64) -> Value {
    read(gateway, &read_request("r-1", handle, key, revision)).await
}

fn changed(key: &str, revision: u64) -> Value {
    json!({"request_id": "r-1", "outcome": "changed", "key": key, "revision": revision})
}

fn missing() -> Value {
    json!({"request_id": "r-1", "outcome": "missing"})
}

/// A gateway bound to the unmapped workspace `workspace`, and its handle.
async fn bound(daemon: &Daemon, workspace: &str) -> (Gateway, String) {
    let mut gateway = daemon.gateway();
    let handle = handle_of(
        &gateway
            .bind(&bind_request("b-1", &[1], workspace, "p-1"))
            .await,
    );
    (gateway, handle)
}

/// The content answer of a memory decision `row` as the daemon serves it, at `revision`, built from the row's
/// own members: its text, its lineage and source kind; and the label `inferred` where the row is served labeled, the
/// caution of every labeled memory these tests write, which none of them marks stale or disputed.
fn content_of(row: &Value, revision: u64) -> Value {
    let mut provenance = json!({
        "source_kind": row["object"]["source_kind"],
        "lineage": row["object"]["source_id"],
        "scope": "workspace",
    });
    if row["labeled"] == true {
        provenance["label"] = json!("inferred");
    }
    json!({
        "request_id": "r-1",
        "outcome": "content",
        "revision": revision,
        "content": {
            "category": row["decision"]["decision_kind"],
            "summary": row["decision"]["payload"]["summary"],
            "rationale": row["decision"]["payload"]["rationale"],
        },
        "provenance": provenance,
    })
}

/// A memory decision insert of `object_id` at `revision` through a plugin's route.
fn insert(object_id: &str, summary: &str, revision: u64, extra: Value) -> Value {
    let mut extra = extra;
    extra["source_revision"] = json!(revision);
    insert_decision(object_id, summary, extra)
}

/// A supersession of `replaced` by the decision `object_id` at `revision`.
pub(super) fn supersede(replaced: &str, object_id: &str, summary: &str, revision: u64) -> Value {
    let mut operation = insert(object_id, summary, revision, json!({}));
    operation["op"] = json!("supersede_decision");
    operation["replaced_object_id"] = json!(replaced);
    operation
}

fn reject(object_id: &str) -> Value {
    json!({"op": "disposition", "object_id": object_id, "event": "explicit_reject"})
}

/// KR1, I3: the current key at its revision answers content whose text equals the stored text byte for byte,
/// with its provenance; another revision answers `changed` with the current pair, and after a correction the
/// first pair answers `changed` naming the new revision, whose Read answers the corrected content. The
/// corrected head's own object id is no key: it answers `changed` though its number is the current one. Read
/// writes nothing: the store's tip stands where it stood.
#[tokio::test]
async fn content_is_the_stored_text_and_a_correction_answers_changed() {
    let daemon = Daemon::start().await;
    let text = "tabs \u{2014} not spaces\n\t\"quoted\" \\ \u{1F600} \u{0}end";
    let memory = SeedMemory {
        category: "PATTERN",
        summary: text,
        rationale: "the team's rule\r\n, and why",
        source_kind: "user",
        lineage: "style \u{e9}",
    };
    let first = seeded(
        &daemon,
        "ws-alpha",
        &SeedStatement::Put {
            name: "style",
            memory,
            writer: "agent:test",
        },
    )
    .await;
    let (gateway, handle) = bound(&daemon, "ws-alpha").await;
    let alpha = Path::new(ALPHA_ROOT);
    let row = daemon
        .row(alpha, &first.object_id)
        .await
        .expect("the put's row");
    let tip = daemon.tip().await;
    let content = read_at(&gateway, &handle, &first.object_id, 1).await;
    assert_eq!(content, content_of(&row, 1));
    assert_eq!(content["content"]["summary"].as_str(), Some(text));
    assert_eq!(
        content["content"]["rationale"],
        "the team's rule\r\n, and why"
    );
    assert_eq!(content["provenance"]["source_kind"], "user");
    assert_eq!(content["provenance"]["lineage"], "style \u{e9}");
    for revision in [0, 2] {
        let answer = read_at(&gateway, &handle, &first.object_id, revision).await;
        assert_eq!(answer, changed(&first.object_id, 1), "at {revision}");
    }
    assert_eq!(daemon.tip().await, tip, "Read writes nothing");

    let corrected = SeedMemory {
        summary: "spaces, after all",
        ..memory
    };
    let second = seeded(
        &daemon,
        "ws-alpha",
        &SeedStatement::Correct {
            predecessor: &first,
            memory: corrected,
            writer: "agent:test",
        },
    )
    .await;
    let answer = read_at(&gateway, &handle, &first.object_id, 1).await;
    assert_eq!(answer, changed(&first.object_id, 2));
    let row = daemon
        .row(alpha, &second.object_id)
        .await
        .expect("the head's row");
    let content = read_at(&gateway, &handle, &first.object_id, 2).await;
    assert_eq!(content, content_of(&row, 2));
    assert_eq!(content["content"]["summary"], "spaces, after all");
    let alias = read_at(&gateway, &handle, &second.object_id, 2).await;
    assert_eq!(alias, changed(&first.object_id, 2), "the head's own id");
    gateway.close().await;
}

/// Where a racing correction lands: between the lookup and the head's read, or behind the read; and whether its
/// successor is hidden by the class `secret`.
#[derive(Clone, Copy, Debug)]
enum Lands {
    Before,
    After,
    HiddenBefore,
}

/// The fixture daemon's seam, which corrects `memory` once, where `lands` says, at the first read of a head, and
/// counts the reads and lookups sent through it.
struct Racing<'a> {
    wire: Wire,
    daemon: &'a Daemon,
    correction: Mutex<Option<(Written, Lands)>>,
    calls: Arc<AtomicUsize>,
}

impl Racing<'_> {
    async fn correct(&self, predecessor: &Written, lands: Lands) {
        if let Lands::HiddenBefore = lands {
            let successor = format!("{}-secret", predecessor.object_id);
            let summary = "corrected into a secret";
            let revision = predecessor.revision + 1;
            let mut operation = supersede(&predecessor.object_id, &successor, summary, revision);
            operation["spec"]["sensitivity"] = json!("secret");
            let alpha = Path::new(ALPHA_ROOT);
            self.daemon.commit(alpha, &successor, vec![operation]).await;
            return;
        }
        let correct = SeedStatement::Correct {
            predecessor,
            memory: SeedMemory::tool("DECISION", "corrected during the read"),
            writer: "agent:test",
        };
        seeded(self.daemon, "ws-alpha", &correct).await;
    }
}

impl Seam for Racing<'_> {
    type Route = Route;

    async fn open(
        &self,
        root: &Path,
        session: &str,
        principal: Option<&str>,
    ) -> Result<Route, Unreachable> {
        self.wire.open(root, session, principal).await
    }

    async fn read(
        &self,
        route: &Route,
        rows: Rows<'_>,
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let correction = self.correction.lock().unwrap().take();
        if let Some((predecessor, lands @ (Lands::Before | Lands::HiddenBefore))) = &correction {
            self.correct(predecessor, *lands).await;
        }
        let answer = self.wire.read(route, rows, limit).await;
        if let Some((predecessor, Lands::After)) = &correction {
            self.correct(predecessor, Lands::After).await;
        }
        answer
    }

    async fn chain(
        &self,
        route: &Route,
        ids: &[&str],
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.wire.chain(route, ids, limit).await
    }

    async fn chain_saying_hidden(
        &self,
        route: &Route,
        ids: &[&str],
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.wire.chain_saying_hidden(route, ids, limit).await
    }
}

/// KR1: a Read that races a correction answers from the state before it or the state after it. A correction
/// behind the head's read leaves the answer of the state before: content at revision 1. A correction between the
/// lookup and the read leaves the looked-up head with no row, so the key is looked up once more and answered
/// from the state after: `changed` naming revision 2, and content for a Read that holds revision 2. A later Read
/// shows each correction landed. A correction into a `secret` successor there answers as an unwritten key does
/// (IS2). The gateways' clocks stand still, so a correction spends none of a Read's budget.
#[tokio::test]
async fn a_read_racing_a_correction_answers_from_one_state() {
    let daemon = Daemon::start().await;
    let before = (1, Some("read during a correction"));
    let after = (2, Some("corrected during the read"));
    let changed_to_two = (2, None);
    let races = [
        (Lands::After, 1, before),
        (Lands::Before, 1, changed_to_two),
        (Lands::Before, 2, after),
    ];
    for (index, (lands, revision, (current, content))) in races.into_iter().enumerate() {
        let name = format!("raced-{index}");
        let first = seeded(&daemon, "ws-alpha", &put(&name, "read during a correction")).await;
        let (gateway, handle, frozen) = racing(&daemon, &first, lands, Arc::default()).await;
        let request = read_request("r-1", &handle, &first.object_id, revision);
        let answer = read_received(&gateway, &request, frozen).await;
        match content {
            None => assert_eq!(answer, changed(&first.object_id, current), "{lands:?}"),
            Some(summary) => {
                assert_eq!(answer["outcome"], "content", "{lands:?} {answer}");
                assert_eq!(answer["revision"], current, "{lands:?}");
                assert_eq!(answer["content"]["summary"], summary, "{lands:?}");
            }
        }
        let request = read_request("r-1", &handle, &first.object_id, 1);
        let again = read_received(&gateway, &request, frozen).await;
        assert_eq!(
            again,
            changed(&first.object_id, 2),
            "{lands:?}: the correction landed"
        );
        let ended = daemon.ended_connections().await;
        drop(gateway);
        daemon.await_ended_connections(ended + 1).await;
    }

    // IS2 across the race: a correction into a `secret` successor between the lookup and the head's read leaves
    // the first head with no row, and the second lookup reports the successor as hidden, so the key answers as an
    // unwritten one, after three calls, and after one once the correction has landed.
    let first = seeded(
        &daemon,
        "ws-alpha",
        &put("raced-hidden", "corrected into a secret"),
    )
    .await;
    let calls = Arc::new(AtomicUsize::new(0));
    let (gateway, handle, frozen) =
        racing(&daemon, &first, Lands::HiddenBefore, Arc::clone(&calls)).await;
    for revision in [1, 2] {
        let request_id = format!("r-hidden-{revision}");
        let request = read_request(&request_id, &handle, "never-written", 1);
        let unwritten = read_received(&gateway, &request, frozen).await;
        let before = calls.load(Ordering::SeqCst);
        let request = read_request(&request_id, &handle, &first.object_id, revision);
        let answer = read_received(&gateway, &request, frozen).await;
        assert_eq!(answer, unwritten, "at {revision}");
        let expected = if revision == 1 { 3 } else { 1 };
        assert_eq!(
            calls.load(Ordering::SeqCst) - before,
            expected,
            "at {revision}"
        );
    }
}

/// A gateway bound to `ws-alpha` over a [`Racing`] seam that makes `lands`' correction of `first`, its handle, and
/// the instant its clock stands at, which each Read of the race is received at, so the correction spends none of
/// a Read's budget.
async fn racing<'a>(
    daemon: &'a Daemon,
    first: &Written,
    lands: Lands,
    calls: Arc<AtomicUsize>,
) -> (Gateway<Racing<'a>>, String, Instant) {
    let seam = Racing {
        wire: Wire::at(&daemon.fixture.connection_file()),
        daemon,
        correction: Mutex::new(Some((first.clone(), lands))),
        calls,
    };
    let frozen = Instant::now();
    let mut gateway = Gateway::with_daemon(daemon.config(), seam).with_clock(move || frozen);
    let handle = handle_of(
        &gateway
            .bind(&bind_request("b-1", &[1], "ws-alpha", "p-1"))
            .await,
    );
    (gateway, handle, frozen)
}

/// KR2: a merged key and a folded key answer `changed` naming the survivor's key and revision, also when the
/// expected number equals the survivor's, and the survivor's key answers content. A fold into a live survivor
/// leaves the survivor's key as it was. KR3: a retired memory answers `missing`, equal to an unwritten key but for
/// the request id, where a Read before the retirement answered content.
#[tokio::test]
async fn merged_and_folded_keys_name_the_survivor_and_a_retired_key_is_missing() {
    let daemon = Daemon::start().await;
    let alpha = Path::new(ALPHA_ROOT);
    let inserts = vec![
        insert("kr2-a", "merged, first", 1, json!({})),
        insert("kr2-b", "merged, second", 1, json!({})),
        insert("kr2-s", "the survivor of a fold", 3, json!({})),
        insert("kr2-g", "folded later", 1, json!({})),
    ];
    daemon.commit(alpha, "kr2-inserts", inserts).await;
    let merge = vec![
        supersede("kr2-a", "kr2-t", "the merged memory", 2),
        supersede("kr2-b", "kr2-t", "the merged memory", 2),
    ];
    daemon.commit(alpha, "kr2-merge", merge).await;
    let (gateway, handle) = bound(&daemon, "ws-alpha").await;
    for (key, revision) in [("kr2-a", 1), ("kr2-a", 2), ("kr2-b", 2), ("kr2-b", 7)] {
        let answer = read_at(&gateway, &handle, key, revision).await;
        assert_eq!(answer, changed("kr2-t", 2), "{key} at {revision}");
    }
    let survivor = daemon
        .row(alpha, "kr2-t")
        .await
        .expect("the survivor's row");
    let answer = read_at(&gateway, &handle, "kr2-t", 2).await;
    assert_eq!(answer, content_of(&survivor, 2));

    let before = read_at(&gateway, &handle, "kr2-s", 3).await;
    assert_eq!(before["outcome"], "content", "{before}");
    let fold = vec![supersede("kr2-g", "kr2-s", "the survivor of a fold", 3)];
    daemon.commit(alpha, "kr2-fold", fold).await;
    for revision in [1, 3] {
        let answer = read_at(&gateway, &handle, "kr2-g", revision).await;
        assert_eq!(answer, changed("kr2-s", 3), "the folded key at {revision}");
    }
    let after = read_at(&gateway, &handle, "kr2-s", 3).await;
    assert_eq!(after, before, "a fold leaves the survivor's key as it was");

    let doomed = seeded(&daemon, "ws-alpha", &put("doomed", "a memory to retire")).await;
    let content = read_at(&gateway, &handle, &doomed.object_id, 1).await;
    assert_eq!(content["outcome"], "content", "{content}");
    let retire = SeedStatement::Retire {
        memory: &doomed,
        writer: "agent:test",
    };
    seeded(&daemon, "ws-alpha", &retire).await;
    let unwritten = read(&gateway, &read_request("r-2", &handle, "never-written", 1)).await;
    for revision in [1, 2] {
        let answer = read_at(&gateway, &handle, &doomed.object_id, revision).await;
        assert_eq!(answer, missing(), "a retired key at {revision}");
        assert_eq!(without_id(&answer), without_id(&unwritten));
    }
    gateway.close().await;
}

/// The answer with its request id taken out.
fn without_id(answer: &Value) -> Value {
    let mut answer = answer.clone();
    assert!(
        answer
            .as_object_mut()
            .unwrap()
            .remove("request_id")
            .is_some()
    );
    answer
}

/// IS2: a key of another workspace, a head hidden by a rejection and one hidden by the class `secret`, each read
/// with the head's own revision and with another, a key merged into a survivor that is rejected afterwards, and a
/// decision of another domain answer as a key never written does: equal in every field but the request id. The
/// daemon calls behind them are one lookup for the other workspace's key and for each hidden head, which the lookup
/// reports as hidden, a merged key's among them; the other domain's row, which the read
/// serves and the contract does not, takes the lookup and the read. Each Read's lookup asks for `head_hidden`, and a
/// Find's lookups do not. None writes. The other workspace's key reads
/// content under its own workspace, and the binding's own `sensitive` memory reads content as any other.
#[tokio::test]
async fn foreign_and_hidden_keys_answer_as_an_unwritten_key() {
    let daemon = Daemon::start().await;
    let alpha = Path::new(ALPHA_ROOT);
    let theirs = seeded(
        &daemon,
        "ws-beta",
        &put("theirs", "the other workspace's memory"),
    )
    .await;
    let inserts = vec![
        insert("is2-rejected", "hidden by a rejection", 1, json!({})),
        insert(
            "is2-secret",
            "hidden by its class",
            1,
            json!({"sensitivity": "secret"}),
        ),
        insert(
            "is2-sensitive",
            "read as any other",
            1,
            json!({"sensitivity": "sensitive"}),
        ),
        insert("is2-c", "merged into a hidden survivor", 1, json!({})),
        insert("is2-d", "merged into a hidden survivor too", 1, json!({})),
        insert(
            "is2-other",
            "a decision of another domain",
            1,
            json!({"domain_id": "other"}),
        ),
    ];
    daemon.commit(alpha, "is2-inserts", inserts).await;
    let merge = vec![
        supersede("is2-c", "is2-u", "a survivor rejected later", 2),
        supersede("is2-d", "is2-u", "a survivor rejected later", 2),
    ];
    daemon.commit(alpha, "is2-merge", merge).await;
    let rejected = daemon
        .commit(
            alpha,
            "is2-reject",
            vec![reject("is2-rejected"), reject("is2-u")],
        )
        .await;
    assert_eq!(
        rejected["dispositions"][0]["disposition"], "rejected",
        "{rejected}"
    );
    assert_eq!(
        rejected["dispositions"][1]["disposition"], "rejected",
        "{rejected}"
    );

    let calls = Arc::new(AtomicUsize::new(0));
    let asks = Arc::new(AtomicUsize::new(0));
    let lookups = Arc::new(AtomicUsize::new(0));
    let seam = Counting {
        wire: Wire::at(&daemon.fixture.connection_file()),
        calls: Arc::clone(&calls),
        asks: Arc::clone(&asks),
        lookups: Arc::clone(&lookups),
    };
    let mut gateway = Gateway::with_daemon(daemon.config(), seam);
    let handle = handle_of(
        &gateway
            .bind(&bind_request("b-1", &[1], "ws-alpha", "p-1"))
            .await,
    );
    let tip = daemon.tip().await;
    let unwritten = read(&gateway, &read_request("r-0", &handle, "never-written", 1)).await;
    assert_eq!(
        unwritten,
        json!({"request_id": "r-0", "outcome": "missing"})
    );
    assert_eq!(calls.swap(0, Ordering::SeqCst), 1);
    let hidden = [
        (theirs.object_id.as_str(), 1, 1),
        (theirs.object_id.as_str(), 2, 1),
        ("is2-rejected", 1, 1),
        ("is2-rejected", 2, 1),
        ("is2-secret", 1, 1),
        ("is2-secret", 2, 1),
        ("is2-c", 1, 1),
        ("is2-c", 2, 1),
        ("is2-u", 2, 1),
        ("is2-other", 1, 2),
        ("is2-other", 2, 2),
    ];
    for (index, (key, revision, sent)) in hidden.into_iter().enumerate() {
        let request_id = format!("r-{}", index + 1);
        let answer = read(&gateway, &read_request(&request_id, &handle, key, revision)).await;
        assert_eq!(answer["request_id"], request_id.as_str());
        assert_eq!(
            without_id(&answer),
            without_id(&unwritten),
            "{key} at {revision}"
        );
        assert_eq!(calls.swap(0, Ordering::SeqCst), sent, "{key} at {revision}");
    }
    assert_eq!(daemon.tip().await, tip, "Read writes nothing");
    // The twelve Reads asked one lookup each for `head_hidden`. A Find that keeps a result looks it up and reads its
    // head, and asks no lookup for the member.
    assert_eq!(asks.swap(0, Ordering::SeqCst), 12);
    let request = find_request(&handle, "read as any other", 4);
    let found = gateway.find(&request, Received::now()).await;
    let found = serde_json::to_string(&found).unwrap();
    assert!(found.contains(r#""key":"is2-sensitive""#), "{found}");
    assert!(
        calls.swap(0, Ordering::SeqCst) >= 3,
        "a scan, a lookup and a read"
    );
    assert!(
        lookups.load(Ordering::SeqCst) >= 1,
        "a Find looks its result up"
    );
    assert_eq!(
        asks.load(Ordering::SeqCst),
        0,
        "a Find asks for no `head_hidden`"
    );
    let sensitive = daemon
        .row(alpha, "is2-sensitive")
        .await
        .expect("the sensitive row");
    assert_eq!(
        sensitive["object"]["sensitivity"], "sensitive",
        "{sensitive}"
    );
    let answer = read_at(&gateway, &handle, "is2-sensitive", 1).await;
    assert_eq!(answer, content_of(&sensitive, 1));
    let ended = daemon.ended_connections().await;
    drop(gateway);
    daemon.await_ended_connections(ended + 1).await;

    let (beta, handle) = bound(&daemon, "ws-beta").await;
    let row = daemon
        .row(Path::new(BETA_ROOT), &theirs.object_id)
        .await
        .expect("the other workspace's row");
    let answer = read_at(&beta, &handle, &theirs.object_id, 1).await;
    assert_eq!(answer, content_of(&row, 1));
    beta.close().await;
}

/// The fixture daemon's seam, counting the reads and lookups sent through it, and among them the lookups that ask for
/// `head_hidden` and those that do not.
struct Counting {
    wire: Wire,
    calls: Arc<AtomicUsize>,
    asks: Arc<AtomicUsize>,
    lookups: Arc<AtomicUsize>,
}

impl Seam for Counting {
    type Route = Route;

    async fn open(
        &self,
        root: &Path,
        session: &str,
        principal: Option<&str>,
    ) -> Result<Route, Unreachable> {
        self.wire.open(root, session, principal).await
    }

    async fn read(
        &self,
        route: &Route,
        rows: Rows<'_>,
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.wire.read(route, rows, limit).await
    }

    async fn chain(
        &self,
        route: &Route,
        ids: &[&str],
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.lookups.fetch_add(1, Ordering::SeqCst);
        self.wire.chain(route, ids, limit).await
    }

    async fn chain_saying_hidden(
        &self,
        route: &Route,
        ids: &[&str],
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.asks.fetch_add(1, Ordering::SeqCst);
        self.wire.chain_saying_hidden(route, ids, limit).await
    }
}

/// PC4, PC5: a source outside the binding, an operation outside it and an unknown handle answer `denied` with no
/// call to the daemon, also with a spent budget; a Read whose budget is spent answers `unavailable` with no
/// call; once the daemon is lost, a stored key and an unwritten key both answer `unavailable`, never `missing`.
#[tokio::test]
async fn denied_sends_nothing_and_a_lost_daemon_or_a_spent_budget_is_unavailable() {
    let mut daemon = Daemon::start().await;
    let config = daemon.config();
    let kept = seeded(&daemon, "ws-alpha", &put("kept", "read before the loss")).await;
    let calls = Arc::new(AtomicUsize::new(0));
    let counting = || Counting {
        wire: Wire::at(&daemon.fixture.connection_file()),
        calls: Arc::clone(&calls),
        asks: Arc::default(),
        lookups: Arc::default(),
    };
    let mut narrow = Gateway::with_daemon(config.clone(), counting());
    let find_only = portable_contract::BindRequest {
        operations: vec!["find".to_owned()],
        ..bind_request("b-1", &[1], "ws-alpha", "p-1")
    };
    let narrow_handle = handle_of(&narrow.bind(&find_only).await);
    let mut gateway = Gateway::with_daemon(config, counting());
    let handle = handle_of(
        &gateway
            .bind(&bind_request("b-1", &[1], "ws-alpha", "p-1"))
            .await,
    );
    let denied = json!({"request_id": "r-1", "outcome": "denied"});
    let elsewhere = ReadRequest {
        source: "elsewhere".to_owned(),
        ..read_request("r-1", &handle, &kept.object_id, 1)
    };
    let unknown = read_request("r-1", &"0".repeat(64), &kept.object_id, 1);
    let spent = Instant::now() - Duration::from_millis(5000);
    // A denied request is denied whatever its budget: the binding is weighed before the budget.
    let narrow_request = read_request("r-1", &narrow_handle, &kept.object_id, 1);
    for (gateway, request, what) in [
        (&gateway, &elsewhere, "a source outside"),
        (&gateway, &unknown, "an unknown handle"),
        (&narrow, &narrow_request, "an operation outside"),
    ] {
        assert_eq!(read(gateway, request).await, denied, "{what}");
        let answer = read_received(gateway, request, spent).await;
        assert_eq!(answer, denied, "{what}, with a spent budget");
    }
    let request = read_request("r-1", &handle, &kept.object_id, 1);
    let answer = read_received(&gateway, &request, spent).await;
    let unavailable = json!({"request_id": "r-1", "outcome": "unavailable"});
    assert_eq!(answer, unavailable, "a spent budget");
    assert_eq!(calls.load(Ordering::SeqCst), 0);

    let content = read_at(&gateway, &handle, &kept.object_id, 1).await;
    assert_eq!(content["outcome"], "content", "{content}");
    assert_eq!(calls.load(Ordering::SeqCst), 2, "one lookup and one read");
    daemon.fixture.kill();
    for key in [kept.object_id.as_str(), "never-written"] {
        let answer = read_at(&gateway, &handle, key, 1).await;
        assert_eq!(answer, unavailable, "{key} once the daemon is lost");
    }
}

/// I2, I5, K8: what a Read sends across the daemon's admission boundary, as a scripted host reads it: one
/// `kernel.chain` of the key, which asks for `head_hidden` and for the test of scopes, and one `kernel.read` of the
/// head by id, ungated, on the explicit-search surface, each
/// on the binding's root and session, and no other request, so the batch eligibility method is not among them. The
/// host answers every request with one body that holds a chain entry and a page, which each call decodes its own
/// members from, and the Read answers the row's content. Where the page holds no row, the Read sends one further
/// `kernel.chain` of the key and nothing else, and where the lookup reports the head as hidden, no request but the
/// lookup.
#[tokio::test]
async fn a_read_sends_one_lookup_and_one_read_of_the_head_and_no_other_request() {
    let host = ScriptedHost::start();
    let mut gateway = Gateway::new(host.config());
    let bound = gateway
        .bind(&bind_request("b-1", &[1], "ws-alpha", "p-1"))
        .await;
    let handle = handle_of(&bound);
    let mut body = json!({
        "state": {"kind": "available"},
        "chains": [{
            "state": "resolved",
            "first_id": "k",
            "head_id": "h-1",
            "head_first_id": "k",
            "head_revision": 2,
            "head_hops": 1,
            "head_live": true,
        }],
        "gated": false,
        "known_as_of": 9,
        "tip": 9,
        "truncated": false,
        "rows": [{
            "decision": {
                "decision_kind": "PATTERN",
                "payload": {"summary": "sent by a scripted host", "rationale": "and why"},
            },
            "labeled": false,
            "object": {
                "created_commit_seq": 9,
                "domain_id": "memory",
                "object_id": "h-1",
                "object_kind": "decision",
                "sensitivity": "normal",
                "source_id": "eidnara_memory",
                "source_kind": "assistant",
                "source_revision": 2,
            },
            "scope_id": "project:scope",
            "visibility": "visible",
        }],
    });
    host.answer(&body);
    let answer = read_at(&gateway, &handle, "k", 2).await;
    assert_eq!(
        answer,
        json!({
            "request_id": "r-1",
            "outcome": "content",
            "revision": 2,
            "content": {
                "category": "PATTERN",
                "summary": "sent by a scripted host",
                "rationale": "and why",
            },
            "provenance": {
                "source_kind": "assistant",
                "lineage": "eidnara_memory",
                "scope": "workspace",
            },
        })
    );
    let sent = host.script.requests.lock().unwrap().clone();
    let on_route = |method: &str| json!({"method": method, "session_id": ALPHA_SESSION, "project_root": ALPHA_ROOT});
    let mut lookup = on_route("kernel.chain");
    lookup["ids"] = json!(["k"]);
    lookup["head_hidden"] = json!(true);
    lookup["scopes_tested"] = json!(true);
    let mut head = on_route("kernel.read");
    head["surface"] = json!("explicit_search");
    head["gated"] = json!(false);
    head["object_ids"] = json!(["h-1"]);
    // The first is the read behind the open, by which the gateway asks where the daemon resolved the route's root.
    assert_eq!(
        sent,
        [
            on_route("kernel.project.show"),
            lookup.clone(),
            head.clone()
        ]
    );

    // A head's read that returns a complete page with no row sends one further lookup of the key, on the same
    // route, and the same head then answers `missing`; no other request is sent on that branch either. The lookup
    // here reports no head as hidden, as the daemon's does for a hidden head whose id the scanner flags.
    let served = std::mem::replace(&mut body["rows"], json!([]));
    host.answer(&body);
    let answer = read_at(&gateway, &handle, "k", 2).await;
    assert_eq!(answer, missing());
    let sent = host.script.requests.lock().unwrap().clone();
    assert_eq!(sent[3..], [lookup.clone(), head, lookup.clone()]);

    // A head that the lookup reports as hidden is not read, though this host would serve its row: the one lookup
    // answers `missing`.
    body["chains"][0]["head_hidden"] = json!(true);
    body["rows"] = served;
    host.answer(&body);
    assert_eq!(read_at(&gateway, &handle, "k", 2).await, missing());
    let sent = host.script.requests.lock().unwrap().clone();
    assert_eq!(sent[6..], [lookup.clone()]);

    // A lookup that says `scope_unloaded` is no answer: a key that it answers `absent` is `unavailable`, from the
    // one lookup. Without the member the same entry answers `missing`.
    body["chains"][0] = json!({"state": "absent"});
    host.answer(&body);
    assert_eq!(read_at(&gateway, &handle, "k", 2).await, missing());
    body["scope_unloaded"] = json!(true);
    host.answer(&body);
    let unavailable = json!({"request_id": "r-1", "outcome": "unavailable"});
    assert_eq!(read_at(&gateway, &handle, "k", 2).await, unavailable);
    let sent = host.script.requests.lock().unwrap().clone();
    assert_eq!(sent[7..], [lookup.clone(), lookup]);
    gateway.close().await;
}

/// K10: a key whose chain holds 1,026 links, past the lookup's earlier bound of 1,024 hops, answers `changed` with
/// the head's revision, and the pair it names answers content.
#[tokio::test]
async fn a_key_of_a_chain_of_1026_links_answers_changed() {
    let daemon = Daemon::start().await;
    let links = 1026;
    let mut operations = vec![insert("long-0", "a long chain", 1, json!({}))];
    for link in 1..=links {
        let replaced = format!("long-{}", link - 1);
        let object_id = format!("long-{link}");
        operations.push(supersede(&replaced, &object_id, "a long chain", link + 1));
    }
    for (index, operation) in operations.into_iter().enumerate() {
        let key = format!("long-chain-{index}");
        daemon
            .commit(Path::new(ALPHA_ROOT), &key, vec![operation])
            .await;
    }
    let (gateway, handle) = bound(&daemon, "ws-alpha").await;
    let head_revision = links + 1;
    let answer = read_at(&gateway, &handle, "long-0", 1).await;
    assert_eq!(answer, changed("long-0", head_revision));
    let content = read_at(&gateway, &handle, "long-0", head_revision).await;
    assert_eq!(content["outcome"], "content", "{content}");
    assert_eq!(content["revision"], head_revision);
    gateway.close().await;
}

/// KR1 at the commit's bound: a visible memory under a short key corrected under an id of 512 bytes answers `changed`
/// naming the new revision for the old pair and content for the new pair. A successor id of 513 bytes passes the bound
/// a decision's commit holds, so that correction answers `invalid` with `invalid_input` and the key keeps its first
/// revision; a head past that bound, which only an earlier build's store holds, is read in the scripted tests.
#[tokio::test]
async fn a_correction_under_a_long_id_is_read_under_its_key() {
    let daemon = Daemon::start().await;
    let alpha = Path::new(ALPHA_ROOT);
    for length in [512, 513] {
        let key = format!("short-{length}");
        let successor = "s".repeat(length);
        daemon
            .commit(
                alpha,
                &format!("long-id-{length}-0"),
                vec![insert(&key, "before the correction", 1, json!({}))],
            )
            .await;
        let route = daemon.route(alpha, "opencode", "plugin-session").await;
        let corrected = daemon
            .commit_answer(
                route,
                alpha,
                "plugin-session",
                &format!("long-id-{length}-1"),
                vec![supersede(&key, &successor, "after the correction", 2)],
            )
            .await;
        daemon
            .client
            .close_route(route)
            .await
            .expect("route closes");
        let expected = if length == 512 {
            (json!("available"), Value::Null)
        } else {
            (json!("invalid"), json!("invalid_input"))
        };
        let state = &corrected["state"];
        assert_eq!(
            (state["kind"].clone(), state["reason"].clone()),
            expected,
            "{length}: {corrected}"
        );
    }
    let (gateway, handle) = bound(&daemon, "ws-alpha").await;
    let key = "short-512";
    assert_eq!(read_at(&gateway, &handle, key, 1).await, changed(key, 2));
    let content = read_at(&gateway, &handle, key, 2).await;
    assert_eq!(content["outcome"], "content", "{content}");
    assert_eq!(content["content"]["summary"], "after the correction");
    let content = read_at(&gateway, &handle, "short-513", 1).await;
    assert_eq!(content["outcome"], "content", "{content}");
    assert_eq!(content["content"]["summary"], "before the correction");
    gateway.close().await;
}

/// K10, IS2: with the binding, the store and the deadline fixed, a key of the binding's memory whose chain passes
/// the lookup's bound of 65,536 hops answers `unavailable` for a visible head and for a hidden head alike, and that
/// key read from another workspace answers `missing`, equal in every field to a key never written. `bound-0` to
/// `bound-65537` are written first and each but the last is then folded into the next, so `bound-0` walks 65,537
/// hops to the head and `bound-1` one hop fewer: `bound-1` resolves, and answers `changed` naming the head while
/// the head is served and `missing` once it is rejected, which shows the bound alone makes the other answer.
#[tokio::test]
async fn a_key_whose_chain_passes_the_lookups_bound_is_unavailable_hidden_or_not() {
    let daemon = Daemon::start().await;
    let alpha = Path::new(ALPHA_ROOT);
    let last: u64 = 65_537;
    let id = |index: u64| format!("bound-{index}");
    let text = "a link of a chain past the bound";
    let indexes: Vec<u64> = (0..=last).collect();
    for (batch, links) in indexes.chunks(256).enumerate() {
        let rows = (links.iter())
            .map(|&index| insert(&id(index), text, index + 1, json!({})))
            .collect();
        let key = format!("bound-rows-{batch}");
        daemon.commit(alpha, &key, rows).await;
    }
    for (batch, links) in indexes[1..].chunks(256).enumerate() {
        let folds = (links.iter())
            .map(|&index| supersede(&id(index - 1), &id(index), text, index + 1))
            .collect();
        let key = format!("bound-folds-{batch}");
        daemon.commit(alpha, &key, folds).await;
    }
    let (gateway, handle) = bound(&daemon, "ws-alpha").await;
    let (beta, beta_handle) = bound(&daemon, "ws-beta").await;
    let head = id(last);
    let unavailable = json!({"request_id": "r-1", "outcome": "unavailable"});
    let inside = read_at(&gateway, &handle, &id(1), 1).await;
    assert_eq!(inside, changed(&head, last + 1), "65,536 hops resolve");
    let content = read_at(&gateway, &handle, &head, last + 1).await;
    assert_eq!(content["outcome"], "content", "{content}");
    let visible = read_at(&gateway, &handle, &id(0), 1).await;
    assert_eq!(visible, unavailable, "past the bound, a visible head");
    let unwritten = read_at(&beta, &beta_handle, "never-written", 1).await;
    assert_eq!(unwritten, missing());
    let foreign = read_at(&beta, &beta_handle, &id(0), 1).await;
    assert_eq!(
        foreign, unwritten,
        "another workspace's key, past the bound"
    );

    let rejected = daemon
        .commit(alpha, "bound-reject", vec![reject(&head)])
        .await;
    assert_eq!(
        rejected["dispositions"][0]["disposition"], "rejected",
        "{rejected}"
    );
    let inside = read_at(&gateway, &handle, &id(1), 1).await;
    assert_eq!(inside, missing(), "inside the bound, the hidden head");
    let hidden = read_at(&gateway, &handle, &id(0), 1).await;
    assert_eq!(hidden, unavailable, "past the bound, a hidden head");
    let foreign = read_at(&beta, &beta_handle, &id(0), 1).await;
    assert_eq!(
        foreign, unwritten,
        "another workspace's key, its head hidden"
    );
    gateway.close().await;
    beta.close().await;
}

/// A daemon started over a data root whose kernel store's first open was cut behind the pages of the schema's commit
/// opens the store and serves from it: a seeded memory is found and read. The root is laid as that cut leaves it: the
/// schema as the first open's first transaction writes it, beside that transaction's journal, whose header says the
/// database held no page.
#[tokio::test]
async fn a_daemon_over_a_first_open_cut_in_the_schemas_commit_serves() {
    use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _};

    let state = tempfile::tempdir().expect("state root");
    let kernel = state.path().join("eidnara/context/kernel");
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&kernel)
        .expect("the kernel directory");
    let store = kernel.join("kernel.sqlite");
    let mut connection = rusqlite::Connection::open(&store).unwrap();
    let incarnation = "0123456789abcdef0123456789abcdef";
    kernel::schema::apply_kernel_schema(&mut connection, incarnation, 1_000).unwrap();
    drop(connection);
    let mut journal = [0_u8; 512];
    journal[..8].copy_from_slice(&[0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7]);
    journal[20..24].copy_from_slice(&512_u32.to_be_bytes());
    journal[24..28].copy_from_slice(&4096_u32.to_be_bytes());
    let laid = kernel.join("kernel.sqlite-journal");
    std::fs::write(&laid, journal).unwrap();
    for file in [&store, &laid] {
        std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o600)).unwrap();
    }

    let daemon = Daemon::start_over(state).await;
    assert!(!laid.exists(), "the daemon opened another store");
    // The journal says that the database held no page, so the schema beside it was never committed: the daemon's
    // store is made anew, under an incarnation of its own, and is not the laid schema with its journal dropped.
    let recovered: String =
        rusqlite::Connection::open_with_flags(&store, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap()
            .query_row(
                "SELECT database_incarnation_id FROM kernel_format_marker",
                [],
                |row| row.get(0),
            )
            .unwrap();
    assert_ne!(
        recovered, incarnation,
        "the daemon kept the uncommitted schema"
    );
    let text = "keep the lanterns lit";
    let written = seeded(&daemon, "ws-alpha", &put("lanterns", text)).await;
    let (gateway, handle) = bound(&daemon, "ws-alpha").await;
    let request = FindRequest {
        request_id: "f-1".to_owned(),
        handle: handle.clone(),
        query: "lanterns".to_owned(),
        sources: vec!["memory".to_owned()],
        limit: 3,
        deadline_ms: 5000,
        candidates: None,
    };
    let found = gateway.find(&request, Received::now()).await;
    let found = serde_json::to_value(&found).unwrap();
    assert_eq!(found["sources"][0]["outcome"], "complete", "{found}");
    assert_eq!(found["results"].as_array().unwrap().len(), 1, "{found}");
    assert_eq!(found["results"][0]["key"], json!(written.object_id));
    assert_eq!(found["results"][0]["revision"], json!(written.revision));
    let content = read_at(&gateway, &handle, &written.object_id, written.revision).await;
    assert_eq!(content["outcome"], "content", "{content}");
    assert_eq!(content["content"]["summary"], text);
    gateway.close().await;
}
