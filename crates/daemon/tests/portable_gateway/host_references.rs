//! The source `host_references` on the gateway over the fixture daemon: what a hand-in and a retirement are told, what the
//! store keeps of their request, what the memory switch and an archive do to the source, and what a Find reports where it
//! reads its pages at another time than its answer.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use portable_contract::{BindRequest, Request, decode_request};
use portable_gateway::{
    CallFailed, Commit, Daemon as Seam, Gateway, Matching, MemoryAct, Received, Route, Rows,
    Served, Unreachable, Wire, serve,
};
use serde_json::{Value, json};
use sha2::Digest as _;
use tokio::sync::Notify;

use super::memory_off::{OFF, ON, checkout, switch_memory, user_tier};
use super::own::flagged;
use super::write_effects::{
    WORKSPACE, Writer, commits, named, order, pair_of, put, said, write_request, writing,
};
use super::write_receipts::named_route;
use super::{ALPHA_ROOT, Daemon, Unhurried, handle_of, start};

const SOURCE: &str = "host_references";

/// The Bind of the host's session `host_session` for `p-1`, which lists `memory` and both sources of the host's.
fn binding(host_session: &str) -> BindRequest {
    let mut request = writing(WORKSPACE, "p-1", host_session);
    let further = [SOURCE, "host_records"].map(str::to_owned);
    request.sources.extend(further);
    request
}

fn refer(key: &str, revision: u64, order: u64, fields: &[&str]) -> Value {
    json!({"refer": {"key": key, "revision": revision, "order": order, "fields": fields}})
}

fn retire(key: &str, revision: u64, order: u64) -> Value {
    json!({"retire": {"key": key, "revision": revision, "order": order}})
}

fn pair(key: &str, revision: u64) -> (String, u64) {
    (key.to_owned(), revision)
}

fn complete() -> Value {
    json!({"source": SOURCE, "outcome": "complete", "freshness": "stale"})
}

fn partial(gap: &str) -> Value {
    json!({"source": SOURCE, "outcome": "partial", "gap": gap, "freshness": "stale"})
}

/// The keys of a Find's results, in their order.
fn keys_of(answer: &Value) -> Vec<&str> {
    let results = answer["results"].as_array().expect("results").iter();
    let keys = results.map(|result| result["key"].as_str().expect("a key"));
    keys.collect()
}

/// A gateway that is bound to the three sources.
struct Host<D: Seam = Unhurried> {
    gateway: Gateway<D>,
    handle: String,
}

impl Host {
    async fn bound(daemon: &Daemon, host_session: &str) -> Self {
        Self::of(daemon.unhurried().with_clock(start), host_session).await
    }
}

impl<D: Seam> Host<D> {
    async fn of(mut gateway: Gateway<D>, host_session: &str) -> Self {
        let handle = handle_of(&gateway.bind(&binding(host_session)).await);
        Self { gateway, handle }
    }

    /// The answer to the write `write_id` of `form` to the source, less its request id.
    async fn write(&self, write_id: &str, mut form: Value) -> Value {
        form["source"] = json!(SOURCE);
        let request = write_request(&self.handle, write_id, form, 5000);
        let mut answer = json!(self.gateway.write(&request, start()).await);
        answer.as_object_mut().unwrap().remove("request_id");
        answer
    }

    /// Hands in each of `keys` at revision 1 and order 1, with the one field `field`.
    async fn hand_in(&self, keys: &[&str], field: &str) {
        for key in keys {
            let answer = self.write("a-lamp", refer(key, 1, 1, &[field])).await;
            assert_eq!(answer, named("written", &pair(key, 1)));
        }
    }

    /// The answer to a Find of `delta` over the source at 8, with `members` in the place of its own, less its request id.
    async fn find(&self, members: Value) -> Value {
        let mut body = json!({"request_id": "f-1", "handle": self.handle, "query": "delta", "sources": [SOURCE],
            "limit": 8, "deadline_ms": 1000});
        let members = members.as_object().unwrap().clone();
        body.as_object_mut().unwrap().extend(members);
        let line = json!({ "find": body }).to_string();
        let Ok(Request::Find(request)) = decode_request(line.as_bytes()) else {
            panic!("no Find: {line}");
        };
        let received = Received {
            at: start(),
            ..Received::now()
        };
        let mut answer = json!(self.gateway.find(&request, received).await);
        answer.as_object_mut().unwrap().remove("request_id");
        answer
    }

    /// The keys that a Find of `query` over the source answers at `limit`, and its report. A result holds the source, the
    /// key and the revision and nothing else.
    async fn found(&self, query: &str, limit: u32) -> (Vec<String>, Value) {
        let answer = self.find(json!({"query": query, "limit": limit})).await;
        for result in answer["results"].as_array().unwrap() {
            let members: Vec<_> = result.as_object().unwrap().keys().collect();
            assert_eq!(members, ["key", "revision", "source"], "{result}");
        }
        let keys = keys_of(&answer).into_iter().map(str::to_owned);
        (keys.collect(), answer["sources"][0].clone())
    }
}

/// KTD4, KTD14, I4: the order alone decides what a hand-in is told, and its `write_id` decides nothing: each send here has
/// one name, and a `put` of `memory` under it is written too. The key and the fields are compared byte for byte, and the
/// fields one by one in their order. The store
/// keeps an operation key of its own for each send and a digest made of that key alone, worked here by hand, so a digest
/// of a key or of a field stands nowhere. Rejects the key of a `write` of `memory`, under which the second send replays
/// the first or is refused as another write, and a digest of the form.
#[tokio::test]
async fn a_hand_in_is_told_by_its_order_and_leaves_a_digest_of_its_operation_key_alone() {
    let daemon = Daemon::start().await;
    let host = Host::bound(&daemon, "s-1").await;
    let (standing, retired) = (pair("doc-1", 7), said("missing"));
    let steps = [
        (refer("doc-1", 7, 3, &["delta", "harbor"]), "written"),
        (refer("doc-1", 7, 3, &["harbor", "delta"]), "changed"),
        (refer("doc-1", 7, 3, &["Delta", "harbor"]), "changed"),
        (refer("doc-1", 7, 3, &["delta", "harbor"]), "written"),
        (refer("doc-1", 8, 2, &["delta"]), "changed"),
        (retire("doc-1", 7, 3), "written"),
        (retire("doc-1", 7, 3), "written"),
    ];
    let count = steps.len();
    for (form, outcome) in steps {
        let answer = host.write("a-lamp", form.clone()).await;
        assert_eq!(answer, named(outcome, &standing), "{form}");
    }
    for form in [
        refer("doc-1", 7, 3, &["delta", "harbor"]),
        retire("doc-2", 1, 3),
        retire("DOC-1", 7, 3),
    ] {
        assert_eq!(host.write("a-lamp", form).await, retired);
    }
    let mut memory = write_request(&host.handle, "a-lamp", put("a velvet harbor"), 5000);
    memory.request_id = "w-2".to_owned();
    let written = json!(host.gateway.write(&memory, start()).await);
    assert_eq!(written["outcome"], "written", "{written}");

    let store = rusqlite::Connection::open_with_flags(
        daemon.kernel_file(),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    );
    let store = store.unwrap();
    let receipts = "SELECT r.operation_key, r.request_digest FROM operation_receipts r JOIN commit_log c USING (commit_seq) \
                    WHERE c.cause = 'portable_write' ORDER BY r.commit_seq";
    let mut receipts = store.prepare(receipts).unwrap();
    let receipts = receipts.query_map([], |row| Ok([row.get(0)?, row.get(1)?]));
    let mut receipts: Vec<[String; 2]> = receipts.unwrap().map(Result::unwrap).collect();
    receipts.pop().expect("the receipt of the `put`");
    assert_eq!(receipts.len(), count + 3, "a send is a commit of its own");
    let keys: std::collections::BTreeSet<_> = receipts.iter().map(|[key, _]| key).collect();
    assert_eq!(keys.len(), receipts.len());
    for [stored, digest] in &receipts {
        // The daemon puts the project, the principal's digest and a word ahead of the key that it was sent.
        let key = stored.rsplit(':').next().unwrap();
        let mut of_key = sha2::Sha256::new();
        of_key.update(b"eidnara.portable.write.request.v1");
        of_key.update((key.len() as u64).to_be_bytes());
        of_key.update(key);
        assert_eq!(*digest, format!("{:x}", of_key.finalize()));
    }
}

/// KTD9, I3: under a binding made while memory is off a `refer` and a `retire` are `denied` ahead of any commit, though the
/// daemon takes both on such a route, and a Find finds nothing. The reference stands meanwhile: the next binding made
/// while memory is on names it, and its `retire` is written. Rejects a source that the switch does not reach.
#[tokio::test]
async fn a_binding_made_while_memory_is_off_hands_nothing_in_and_finds_nothing() {
    let daemon = Daemon::start().await;
    let directory = checkout(&daemon, "checkout");
    let tier = user_tier(&daemon, &directory);
    let on = Host::bound(&daemon, "s-1").await;
    on.hand_in(&["doc-1"], "delta").await;
    switch_memory(&daemon, &directory, &tier, OFF).await;
    let off = Host::bound(&daemon, "s-2").await;
    let stored = commits(&daemon);
    for form in [refer("doc-2", 1, 1, &["delta"]), retire("doc-1", 1, 1)] {
        assert_eq!(off.write("a-lamp", form).await, said("denied"));
    }
    assert_eq!(off.found("delta", 8).await, (vec![], complete()));
    assert_eq!(commits(&daemon), stored);
    switch_memory(&daemon, &directory, &tier, ON).await;
    let again = Host::bound(&daemon, "s-3").await;
    assert_eq!(
        again.found("delta", 8).await,
        (vec!["doc-1".to_owned()], complete())
    );
    let gone = again.write("a-lamp", retire("doc-1", 1, 1)).await;
    assert_eq!(gone, named("written", &pair("doc-1", 1)));
    assert_eq!(again.found("delta", 8).await, (vec![], complete()));
}

/// I4: a commit whose answer is lost, as one is that the daemon holds back past the deadline, answers `unavailable` though it
/// took effect. The same send again is judged by what stands, and is `written` for both forms. Rejects a gateway that takes
/// the lost answer for a commit that did not happen.
#[tokio::test]
async fn a_hand_in_whose_answer_is_lost_is_settled_by_the_same_send() {
    let daemon = Daemon::start().await;
    let other = Host::bound(&daemon, "s-1").await;
    for form in [refer("doc-1", 7, 3, &["delta"]), retire("doc-1", 7, 3)] {
        let seam = Paged::of(&daemon, usize::MAX, Loss::Commit);
        let host = Host::of(
            Gateway::with_daemon(daemon.config(), seam).with_clock(start),
            "s-2",
        );
        let stored = commits(&daemon);
        let lost = host.await.write("a-lamp", form.clone()).await;
        assert_eq!(lost, said("unavailable"), "{form}");
        assert_eq!(commits(&daemon), stored + 1, "{form}");
        let again = other.write("a-lamp", form.clone()).await;
        assert_eq!(again, named("written", &pair("doc-1", 7)), "{form}");
    }
}

/// I4: a `retire` whose answer is lost took effect at its order, and behind a newer hand-in at the same revision the same
/// `retire` is `changed` with that very pair, which a Find still names. Rejects a store that retires by the revision, and a
/// gateway that sends another order than the request's.
#[tokio::test]
async fn a_retire_sent_again_behind_a_newer_hand_in_takes_nothing_out() {
    let daemon = Daemon::start().await;
    let other = Host::bound(&daemon, "s-1").await;
    let (sent, standing) = (retire("doc-1", 7, 1), pair("doc-1", 7));
    let first = other
        .write("a-lamp", refer("doc-1", 7, 1, &["delta"]))
        .await;
    assert_eq!(first, named("written", &standing));
    let seam = Paged::of(&daemon, usize::MAX, Loss::Commit);
    let gateway = Gateway::with_daemon(daemon.config(), seam).with_clock(start);
    let host = Host::of(gateway, "s-2").await;
    let lost = host.write("a-lamp", sent.clone()).await;
    assert_eq!(lost, said("unavailable"));
    assert_eq!(other.found("delta", 8).await, (vec![], complete()));
    let newer = other
        .write("a-lamp", refer("doc-1", 7, 2, &["delta"]))
        .await;
    assert_eq!(newer, named("written", &standing));
    let again = other.write("a-lamp", sent).await;
    assert_eq!(again, named("changed", &standing));
    let found = (vec!["doc-1".to_owned()], complete());
    assert_eq!(other.found("delta", 8).await, found);
}

/// KTD12: the store keeps the principal's name with a reference, so a name in which its scan finds a secret has each `refer`
/// `denied`, whatever its key, with nothing written. No new send can take effect, which `unavailable` would leave open.
#[tokio::test]
async fn a_principal_whose_name_the_store_would_mask_hands_nothing_in() {
    let daemon = Daemon::start().await;
    let mut request = binding("s-1");
    request.principal = flagged("alice");
    let mut gateway = daemon.unhurried().with_clock(start);
    let handle = handle_of(&gateway.bind(&request).await);
    let host = Host { gateway, handle };
    let stored = commits(&daemon);
    let answer = host.write("a-lamp", refer("doc-1", 1, 1, &["delta"])).await;
    assert_eq!(answer, said("denied"));
    assert_eq!(commits(&daemon), stored);
}

/// A Find of the candidates that it carries and of the references makes one list of them, cut once: more terms first, of
/// equal ones the source that stands earlier in the request, and then the lesser key. Rejects two lists laid end to end, and
/// a cut of each by itself.
#[tokio::test]
async fn candidates_and_references_make_one_list() {
    let daemon = Daemon::start().await;
    let host = Host::bound(&daemon, "s-1").await;
    host.hand_in(&["b", "d"], "delta").await;
    host.hand_in(&["f"], "delta harbor").await;
    let candidate = |key: &str, field: &str| json!({"source": "host_records", "key": key, "revision": 1, "fields": [field]});
    let candidates = json!([
        candidate("a", "delta"),
        candidate("c", "delta"),
        candidate("e", "delta harbor")
    ]);
    for (sources, order) in [
        (["host_records", SOURCE], ["e", "f", "a", "c", "b", "d"]),
        ([SOURCE, "host_records"], ["f", "e", "b", "d", "a", "c"]),
    ] {
        for limit in [3, 6] {
            let asked = json!({"query": "delta harbor", "sources": sources, "limit": limit, "candidates": candidates});
            let answer = host.find(asked).await;
            assert_eq!(keys_of(&answer), order[..limit], "{sources:?} {limit}");
        }
    }
}

/// KTD13: a Find of an archived workspace names no reference, and both forms are `denied` there, on a binding made ahead of
/// the archive. The restore gives the reference back, and the same binding writes again. Rejects a gateway that keeps the
/// `denied` for the binding's life.
#[tokio::test]
async fn an_archived_workspace_names_no_reference_until_its_restore() {
    let daemon = Daemon::start().await;
    let host = Host::bound(&daemon, "s-1").await;
    host.hand_in(&["doc-1"], "delta").await;
    order(&daemon, MemoryAct::Archive).await;
    assert_eq!(host.found("delta", 8).await, (vec![], complete()));
    for form in [refer("doc-1", 1, 2, &["delta"]), retire("doc-1", 1, 2)] {
        assert_eq!(host.write("a-lamp", form).await, said("denied"));
    }
    order(&daemon, MemoryAct::Restore).await;
    let restored = host.found("delta", 8).await;
    assert_eq!(restored, (vec!["doc-1".to_owned()], complete()));
    for form in [refer("doc-1", 1, 2, &["delta"]), retire("doc-1", 1, 2)] {
        let answer = host.write("a-lamp", form).await;
        assert_eq!(answer, named("written", &pair("doc-1", 1)));
    }
}

/// A page asked for its best rows holds the newest of equal ones. Of 34 references that hold one word, handed in in the
/// order of their keys, a Find at 32 answers the 32 lowest keys. Rejects a page asked with `top`.
#[tokio::test]
async fn at_the_cut_the_lowest_keys_of_equal_references_stand() {
    let daemon = Daemon::start().await;
    let host = Host::bound(&daemon, "s-1").await;
    let keys: Vec<String> = (0..34).map(|at| format!("doc-{at:02}")).collect();
    let handed_in: Vec<&str> = keys.iter().map(String::as_str).collect();
    host.hand_in(&handed_in, "delta").await;
    let found = host.found("delta", 32).await;
    assert_eq!(found, (keys[..32].to_vec(), complete()));
}

/// KTD12: a page serves a row of the domain that keeps no reference, as a caller of an earlier build stored one, and masks a
/// key in which a later build's scan finds a secret, by the mark of its kind. The Find names neither, though the fields of
/// each hold the word. The rows are changed past the daemon here, and the secret is made up. Rejects a Find that takes
/// every row of the domain for a reference, one that answers a key that the host never handed in, and a `refer` that is
/// `written` and never found.
#[tokio::test]
async fn a_find_names_no_masked_key_and_no_row_of_another_writer() {
    let daemon = Daemon::start().await;
    let host = Host::bound(&daemon, "s-1").await;
    let keys = ["doc-1", "doc-2", "doc-3", "doc-4"];
    host.hand_in(&keys, "delta").await;
    let store = rusqlite::Connection::open(daemon.kernel_file()).unwrap();
    let triggers = rusqlite::config::DbConfig::SQLITE_DBCONFIG_ENABLE_TRIGGER;
    store.set_db_config(triggers, false).unwrap();
    let of_key = "SELECT object_id FROM decisions WHERE json_extract(CAST(decision_payload AS TEXT), '$.summary') = ?1";
    let of_key = |key: &str| {
        store
            .query_one(of_key, [key], |row| row.get::<_, String>(0))
            .unwrap()
    };
    let rekey = "UPDATE decisions SET decision_payload = CAST(json_set(CAST(decision_payload AS TEXT), '$.summary', ?1) \
                 AS BLOB) WHERE object_id = ?2";
    // A page serves a stored mark as it stands, so the second kind needs no text in the form of a token here.
    let token = "https://records.example/<GITHUB_PAT_REDACTED>".to_owned();
    for (key, stored) in [("doc-1", flagged("doc")), ("doc-2", token)] {
        assert_eq!(store.execute(rekey, [&stored, &of_key(key)]).unwrap(), 1);
    }
    // The kernel serves a row whose admission is of its own source kind alone.
    let id = of_key("doc-3");
    for (table, of) in [
        ("object_registry", "object_id"),
        ("admission_decisions", "subject_object_id"),
    ] {
        let rekind = format!("UPDATE {table} SET source_kind = 'assistant' WHERE {of} = ?1");
        assert_eq!(store.execute(&rekind, [&id]).unwrap(), 1);
    }
    let left = (vec!["doc-4".to_owned()], complete());
    assert_eq!(host.found("delta", 8).await, left);
    // A host's own key can hold a mark, which no Find tells from a page's: it is denied. A `retire` of it is judged as any.
    let stored = commits(&daemon);
    let marked = host
        .write("a-lamp", refer("doc-<REDACTED:x>", 1, 1, &["delta"]))
        .await;
    assert_eq!((marked, commits(&daemon)), (said("denied"), stored));
    let gone = host.write("a-lamp", retire("doc-<REDACTED:x>", 1, 1)).await;
    assert_eq!(gone, said("missing"));
}

/// The contract's one state: a memory that is written once the references of a Find were read is no result of it. Rejects a
/// memory scan at a tip of its own.
#[tokio::test]
async fn a_memory_written_behind_the_references_page_is_no_result() {
    let daemon = Daemon::start().await;
    let other = Writer::bound(&daemon, "p-1", "s-other").await;
    let (standing, _) = pair_of(&other.write("standing", put("delta stands")).await);
    let seam = Paged::of(&daemon, SECOND_PAGE, Loss::Nothing);
    let waits = Arc::clone(&seam.waits);
    let gateway = Gateway::with_daemon(daemon.config(), seam).with_clock(start);
    let host = Host::of(gateway, "s-1").await;
    Host::bound(&daemon, "s-2")
        .await
        .hand_in(&["doc-1"], "delta")
        .await;
    let landing = async {
        waits[0].notified().await;
        pair_of(&other.write("late", put("delta comes late")).await);
        waits[1].notify_one();
    };
    let sources = json!(["memory", SOURCE]);
    let (answer, ()) = tokio::join!(host.find(json!({"sources": sources})), landing);
    assert_eq!(keys_of(&answer), [&*standing, "doc-1"]);
    let current = json!({"source": "memory", "outcome": "complete", "freshness": "current"});
    assert_eq!(answer["sources"], json!([current, complete()]));
}

/// A connection that ends as the references are read is the loss of the store: the candidates that the Find carries are no
/// result either, and both sources are `unavailable`.
#[tokio::test]
async fn a_daemon_lost_at_the_references_leaves_no_candidate() {
    let daemon = Daemon::start().await;
    let seam = Paged::of(&daemon, 0, Loss::Connection);
    let gateway = Gateway::with_daemon(daemon.config(), seam).with_clock(start);
    let host = Host::of(gateway, "s-1").await;
    let candidate =
        json!({"source": "host_records", "key": "a", "revision": 1, "fields": ["delta"]});
    let sources = ["host_records", SOURCE];
    let answer = host.find(json!({"sources": sources, "candidates": [candidate]}));
    let lost = sources.map(|source| json!({"source": source, "outcome": "unavailable"}));
    assert_eq!(answer.await, json!({"results": [], "sources": lost}));
}

/// The references of a person stand on the plain page that a plugin's list of memories reads, beside the memories. The
/// list still holds a memory that is older than a hundred of them.
#[tokio::test]
async fn a_plugins_list_still_holds_the_memory_behind_a_hundred_references() {
    let daemon = Daemon::start().await;
    let writer = Writer::bound(&daemon, "p-1", "s-0").await;
    let (memory, _) = pair_of(&writer.write("kept", put("a velvet harbor")).await);
    let host = Host::bound(&daemon, "s-1").await;
    let keys: Vec<String> = (0..100).map(|at| format!("doc-{at:02}")).collect();
    let handed_in: Vec<&str> = keys.iter().map(String::as_str).collect();
    host.hand_in(&handed_in, "delta").await;
    let route = named_route(&daemon, "opencode", "list", Some("p-1")).await;
    let listed = daemon.served(route, Path::new(ALPHA_ROOT), "list").await;
    assert_eq!(listed.len(), 101);
    assert!(listed.iter().any(|(id, _)| *id == memory));
}

/// The fixture daemon's seam with pages of two rows at most, which waits ahead of the read `at`, counted from 0 in the
/// order of a gateway's reads, until the test lets it go on, or meets the loss.
struct Paged {
    wire: Unhurried,
    at: usize,
    loss: Loss,
    reads: AtomicUsize,
    waits: Arc<[Notify; 2]>,
}

#[derive(Clone, Copy, PartialEq)]
enum Loss {
    Nothing,
    /// The read `at` fails.
    Read,
    /// The connection ends at the read `at`.
    Connection,
    /// Each commit is made, and its answer does not come.
    Commit,
}

impl Paged {
    fn of(daemon: &Daemon, at: usize, loss: Loss) -> Self {
        Self {
            wire: Unhurried(Wire::at(daemon.fixture.connection_file().as_ref())),
            at,
            loss,
            reads: AtomicUsize::new(0),
            waits: Arc::default(),
        }
    }
}

impl Seam for Paged {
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
        mut rows: Rows<'_>,
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        if self.reads.fetch_add(1, Ordering::SeqCst) == self.at {
            match self.loss {
                Loss::Read => return Err(CallFailed::Answered),
                Loss::Connection => return Err(CallFailed::Unanswered),
                _ => {}
            }
            self.waits[0].notify_one();
            self.waits[1].notified().await;
        }
        if let Rows::Tip(Some(asked)) | Rows::Next(_, Some(asked)) = &mut rows {
            let Matching { max_rows, .. } = asked;
            *max_rows = (*max_rows).min(2);
        }
        self.wire.read(route, rows, limit).await
    }

    async fn chain(
        &self,
        route: &Route,
        ids: &[&str],
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        self.wire.chain(route, ids, limit).await
    }

    async fn commit(
        &self,
        route: &Route,
        commit: Commit<'_>,
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        let answer = self.wire.commit(route, commit, limit).await;
        if self.loss == Loss::Commit {
            return answer.and(Err(CallFailed::Answered));
        }
        answer
    }
}

/// What stands ahead of a read of a Find over five references in pages of two: the second page, or the last read, which
/// asks whether the results still stand.
const SECOND_PAGE: usize = 1;
const LAST_READ: usize = 4;

/// What happens ahead of the read.
enum Lands {
    Nothing,
    /// The read fails.
    Failure,
    /// The Find's clock passes its deadline.
    Deadline,
    /// Another session of the principal sends this.
    Write(Value),
}

/// R5: a Find reads its references in pages, newest first, and the store can change between two of them and ahead of its
/// answer. One that is retired by then is no result. One that is handed in again behind the first page stands on no later
/// page of that snapshot, so the Find does not say `complete`; nor does it where a page fails or the deadline passes
/// between two, where no result stands. A change of a reference that holds no word of the query changes nothing. Rejects a
/// Find that answers what its pages held without a look at the store, and one that reports each of these as `complete`.
#[tokio::test]
async fn a_find_over_several_pages_reports_what_changed_beneath_it() {
    let keys = ["doc-1", "doc-2", "doc-3", "doc-4", "doc-5"];
    let less = |gone: &str| Vec::from_iter(keys.into_iter().filter(|key| *key != gone));
    let interrupted = || partial("read_interrupted");
    let of_another = refer("other", 1, 1, &["lantern"]);
    let again = |key| Lands::Write(refer(key, 2, 2, &["delta"]));
    let gone = |key| Lands::Write(retire(key, 1, 1));
    for (what, at, lands, expected) in [
        (
            "nothing",
            SECOND_PAGE,
            Lands::Nothing,
            (keys.to_vec(), complete()),
        ),
        (
            "another",
            SECOND_PAGE,
            Lands::Write(of_another),
            (keys.to_vec(), complete()),
        ),
        (
            "again",
            SECOND_PAGE,
            again("doc-1"),
            (less("doc-1"), interrupted()),
        ),
        (
            "gone",
            SECOND_PAGE,
            gone("doc-5"),
            (less("doc-5"), interrupted()),
        ),
        (
            "again behind its page",
            SECOND_PAGE,
            again("doc-5"),
            (less("doc-5"), interrupted()),
        ),
        (
            "gone ahead of its page",
            SECOND_PAGE,
            gone("doc-1"),
            (less("doc-1"), complete()),
        ),
        (
            "gone at last",
            LAST_READ,
            gone("doc-1"),
            (less("doc-1"), interrupted()),
        ),
        (
            "a failed page",
            SECOND_PAGE,
            Lands::Failure,
            (vec!["doc-4", "doc-5"], interrupted()),
        ),
        (
            "a deadline",
            SECOND_PAGE,
            Lands::Deadline,
            (vec![], partial("deadline")),
        ),
        (
            "a late deadline",
            LAST_READ,
            Lands::Deadline,
            (vec![], partial("deadline")),
        ),
    ] {
        let daemon = Daemon::start().await;
        let other = Host::bound(&daemon, "s-other").await;
        other.hand_in(&keys, "delta").await;
        let loss = match lands {
            Lands::Failure => Loss::Read,
            _ => Loss::Nothing,
        };
        let seam = Paged::of(&daemon, at, loss);
        let waits = Arc::clone(&seam.waits);
        let is_late = Arc::new(AtomicBool::new(false));
        let late = Arc::clone(&is_late);
        let clock = move || -> Instant {
            start() + Duration::from_secs(u64::from(late.load(Ordering::SeqCst)))
        };
        let gateway = Gateway::with_daemon(daemon.config(), seam).with_clock(clock);
        let host = Host::of(gateway, "s-1").await;
        let landing = async {
            if matches!(lands, Lands::Failure) {
                return;
            }
            waits[0].notified().await;
            match lands {
                Lands::Nothing | Lands::Failure => {}
                Lands::Deadline => is_late.store(true, Ordering::SeqCst),
                Lands::Write(form) => {
                    let answer = other.write("a-lamp", form).await;
                    assert_eq!(answer["outcome"], "written", "{what}: {answer}");
                }
            }
            waits[1].notify_one();
        };
        let (found, ()) = tokio::join!(host.found("delta", 8), landing);
        let (keys, report) = expected;
        let keys = keys.into_iter().map(str::to_owned).collect();
        assert_eq!(found, (keys, report), "{what}");
    }
}

/// The references of the binding's principal that hold a term count toward the scan bound, the newest first, also where
/// the bound falls between two of the pages, which hold two rows here. Rejects a bound counted anew on each page.
#[tokio::test]
async fn a_find_past_the_scan_bound_ranks_the_newest_references() {
    let daemon = Daemon::start().await;
    let keys = ["doc-1", "doc-2", "doc-3", "doc-4"];
    Host::bound(&daemon, "s-other")
        .await
        .hand_in(&keys, "delta")
        .await;
    for (bound, found, report) in [
        (2, &keys[2..], partial("scan_bound")),
        (3, &keys[1..], partial("scan_bound")),
        (4, &keys[..], complete()),
    ] {
        let seam = Paged::of(&daemon, usize::MAX, Loss::Nothing);
        let gateway = Gateway::with_daemon(daemon.config(), seam)
            .with_clock(start)
            .with_scan_bound(bound);
        let host = Host::of(gateway, "s-1").await;
        let found = found.iter().map(|key| (*key).to_owned()).collect();
        assert_eq!(host.found("delta", 8).await, (found, report), "{bound}");
    }
}

/// The log's line of a `write` names the form where it is one of the source, whatever the answer, beside the members of
/// every other line, and holds no key, no field and no `write_id`. A line of another `write` names none.
#[tokio::test]
async fn the_logs_line_names_the_form_of_a_reference_and_no_word_of_it() {
    let daemon = Daemon::start().await;
    let mut host = Host::bound(&daemon, "s-1").await;
    let sent = |id: &str, source: &str, mut form: Value| {
        form["source"] = json!(source);
        let mut request = write_request(&host.handle, "a-lamp", form, 5000);
        request.request_id = id.to_owned();
        json!({"write": request}).to_string() + "\n"
    };
    let lines = [
        sent("r-1", SOURCE, refer("quarrylark", 1, 1, &["heliotrope"])),
        sent("r-2", SOURCE, retire("quarrylark", 1, 1)),
        sent("r-3", SOURCE, retire("unwritten", 1, 1)),
        sent("r-4", SOURCE, put("heliotrope")),
        sent("r-5", "memory", refer("quarrylark", 1, 1, &["heliotrope"])),
        sent(
            "r-6",
            "memory",
            json!({"retire": {"key": "quarrylark", "revision": 1}}),
        ),
    ]
    .concat();
    let (mut output, mut log) = (Vec::new(), Vec::new());
    let served = serve(&mut host.gateway, lines.as_bytes(), &mut output, &mut log);
    assert_eq!(served.await.unwrap(), Served::Ended);
    let log = String::from_utf8(log).unwrap();
    let mut notes: Vec<Value> = (log.lines())
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    notes.pop().expect("the last event");
    for note in &mut notes {
        assert!(note["duration_us"].take().is_u64(), "{note}");
    }
    let note = |id: &str, outcome: &str| json!({"event": "answered", "request_id": id, "outcome": outcome, "duration_us": null, "wait_us": 0});
    let of = |form: &str, id: &str, outcome: &str| {
        let mut note = note(id, outcome);
        note["form"] = json!(form);
        note
    };
    assert_eq!(
        notes,
        [
            of("refer", "r-1", "written"),
            of("retire", "r-2", "written"),
            of("retire", "r-3", "missing"),
            note("r-4", "denied"),
            note("r-5", "denied"),
            note("r-6", "missing"),
        ]
    );
    for word in ["quarrylark", "heliotrope", "a-lamp", "unwritten"] {
        assert!(!log.contains(word), "{log}");
    }
}
