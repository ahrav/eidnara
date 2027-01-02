//! The source `host_references` on the gateway over the fixture daemon: what a hand-in and a retirement are told, what the
//! store keeps of their request, what the memory switch and an archive do to the source, and what a Find reports where it
//! reads its pages at another time than its answer.

use std::future::Future;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use portable_contract::{BindRequest, MAX_REVISION, Operation, Request, decode_request};
use portable_gateway::{
    CallFailed, Commit, Daemon as Seam, Gateway, Matching, MemoryAct, Received, Route, Rows,
    Served, Unreachable, Wire, serve,
};
use serde_json::{Value, json};
use sha2::Digest as _;
use tokio::sync::Notify;

use super::find::find_request;
use super::label::disposition;
use super::memory_off::{OFF, ON, checkout, switch_memory, user_tier};
use super::own::flagged;
use super::write_effects::{
    WORKSPACE, Writer, commits, named, order, pair_of, put, said, write_request, writing,
};
use super::write_receipts::named_route;
use super::{ALPHA_ROOT, Daemon, Unhurried, decoded, find, handle_of, insert_decision, start};
use crate::support::data_files::holding;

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

fn unavailable() -> Value {
    json!({"source": SOURCE, "outcome": "unavailable"})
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
/// one name, and a `put` of `memory` under it is written too. The key and the fields are compared byte for byte, the fields
/// in their order. The store keeps an operation key of its own for each send and a digest made of that key alone, worked
/// here by hand, so a digest of a key or of a field stands nowhere. Rejects the key of a `write` of `memory`, under which
/// the second send replays the first or is refused as another write, and a digest of the form.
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
        let stands = match form.get("refer") {
            Some(_) => vec!["doc-1".to_owned()],
            None => vec![],
        };
        assert_eq!(other.found("delta", 8).await, (stands, complete()));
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
    let first = refer("doc-1", 7, 1, &["delta"]);
    assert_eq!(other.write("a-lamp", first).await["outcome"], "written");
    let (sent, standing) = (retire("doc-1", 7, 1), pair("doc-1", 7));
    let seam = Paged::of(&daemon, usize::MAX, Loss::Commit);
    let gateway = Gateway::with_daemon(daemon.config(), seam).with_clock(start);
    let host = Host::of(gateway, "s-2").await;
    let lost = host.write("a-lamp", sent.clone()).await;
    assert_eq!(lost, said("unavailable"));
    assert_eq!(other.found("delta", 8).await, (vec![], complete()));
    for (form, outcome) in [
        (refer("doc-1", 7, 2, &["delta"]), "written"),
        (sent, "changed"),
    ] {
        let answer = other.write("a-lamp", form).await;
        assert_eq!(answer, named(outcome, &standing));
        let found = (vec!["doc-1".to_owned()], complete());
        assert_eq!(other.found("delta", 8).await, found);
    }
}

/// A reader that stands on the store holds back the checkpoint that clears an overwritten field. The newer hand-in stands
/// then and a Find names it, and its send is `unavailable` for as long as the reader stands, as is the same line sent again.
/// A hand-in of another key is `written` meanwhile. Once the reader has ended, the same line is `written`, and no file of the
/// daemon's holds the field. Rejects a `written` beside a field that can still be read.
#[tokio::test]
async fn a_hand_in_stays_open_while_the_store_holds_the_field_before_it() {
    let daemon = Daemon::start().await;
    let host = Host::bound(&daemon, "s-1").await;
    host.hand_in(&["doc-1"], "quarrylark").await;
    let holding = || holding(daemon.fixture.root(), &["quarrylark"]).concat();
    assert_ne!(holding(), [""; 0]);
    let reader = rusqlite::Connection::open(daemon.kernel_file()).unwrap();
    reader.execute_batch("BEGIN").unwrap();
    let stands = reader.query_one("SELECT COUNT(*) FROM decisions", [], |row| row.get(0));
    assert_eq!(stands, Ok(1));
    // No scan runs until the reader ends: a file that this process closes takes the reader's locks on it along.

    let newer = refer("doc-1", 2, 2, &["delta"]);
    for _ in 0..2 {
        assert_eq!(
            host.write("a-lamp", newer.clone()).await,
            said("unavailable")
        );
        assert_eq!(
            host.found("delta", 8).await,
            (vec!["doc-1".to_owned()], complete())
        );
    }
    host.hand_in(&["doc-2"], "harbor").await;
    reader.execute_batch("ROLLBACK").unwrap();
    let written = named("written", &pair("doc-1", 2));
    assert_eq!(host.write("a-lamp", newer).await, written);
    assert_eq!(holding(), [""; 0]);
}

/// I4: a `refer` waits on its way to the daemon, an archive has its resend `denied`, and behind the restore the `retire` finds
/// nothing, since no order of the key is known. The first `refer` then takes effect, and a Find names the key: the host
/// retires what it names. Rejects a store that takes a `denied` for the end of a send that is still out.
#[tokio::test]
async fn a_refer_that_waited_past_a_denied_resend_can_stand_behind_the_retire() {
    let daemon = Daemon::start().await;
    let other = Host::bound(&daemon, "s-other").await;
    let seam = Paged::of(&daemon, usize::MAX, Loss::Waits);
    let waits = Arc::clone(&seam.waits);
    let gateway = Gateway::with_daemon(daemon.config(), seam).with_clock(start);
    let host = Host::of(gateway, "s-1").await;
    let (sent, gone) = (refer("doc-1", 1, 1, &["delta"]), retire("doc-1", 1, 1));
    let landing = async {
        order(&daemon, MemoryAct::Archive).await;
        assert_eq!(other.write("a-lamp", sent.clone()).await, said("denied"));
        order(&daemon, MemoryAct::Restore).await;
        assert_eq!(other.write("a-lamp", gone.clone()).await, said("missing"));
    };
    let first = meanwhile(host.write("a-lamp", sent.clone()), &waits, landing).await;
    let written = named("written", &pair("doc-1", 1));
    assert_eq!(first, written);
    let found = other.found("delta", 8).await;
    assert_eq!(found, (vec!["doc-1".to_owned()], complete()));
    for form in [&sent, &gone] {
        assert_eq!(other.write("a-lamp", form.clone()).await, written);
    }
    assert_eq!(other.found("delta", 8).await, (vec![], complete()));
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
/// equal ones the source that stands earlier in the request, and then the lesser key. Rejects two lists laid end to end.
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

/// Two newer memories of the workspace's own that the store hides, one `secret` and one rejected, each with every word of
/// the query, move no byte of a Find of `memory` and the references whose results fill the limit and whose rows fill the
/// scan bound. The same text in a memory that is served moves it. Rejects a page, a bound or a cut that counts a hidden
/// row or gives one a place.
#[tokio::test]
async fn a_find_of_memory_and_references_is_byte_equal_beside_the_workspaces_hidden_rows() {
    let daemon = Daemon::start().await;
    let (root, words) = (Path::new(ALPHA_ROOT), "harbor lantern quay beacon");
    let memory = |id, text, extra| vec![insert_decision(id, text, extra)];
    let kept = memory("kept", "harbor lantern", json!({}));
    daemon.commit(root, "kept", kept).await;
    let gateway = daemon.unhurried().with_clock(start).with_scan_bound(1);
    let host = Host::of(gateway, "s-1").await;
    host.hand_in(&["doc-1"], "harbor quay").await;
    let mut request = find_request(&host.handle, words, 2);
    request.sources.push(SOURCE.to_owned());
    let asked = || async { String::from_utf8(find(&host.gateway, &request).await).unwrap() };
    let before = asked().await;
    assert_eq!(keys_of(&decoded(before.as_bytes())), ["kept", "doc-1"]);
    let mut hidden = memory("secret", words, json!({"sensitivity": "secret"}));
    hidden.extend(memory("rejected", words, json!({})));
    hidden.push(disposition("rejected", "explicit_reject"));
    daemon.commit(root, "hidden", hidden).await;
    assert_eq!(asked().await, before);
    let shown = memory("shown", words, json!({}));
    daemon.commit(root, "shown", shown).await;
    assert_ne!(asked().await, before);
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
    let stored = commits(&daemon);
    for query in ["delta", &"x".repeat(4096)] {
        assert_eq!(host.found(query, 8).await, (vec![], complete()));
    }
    for form in [refer("doc-1", 1, 2, &["delta"]), retire("doc-1", 1, 2)] {
        assert_eq!(host.write("a-lamp", form).await, said("denied"));
    }
    assert_eq!(commits(&daemon), stored);
    order(&daemon, MemoryAct::Restore).await;
    let restored = host.found("delta", 8).await;
    assert_eq!(restored, (vec!["doc-1".to_owned()], complete()));
    // Other fields at the order that was denied: had it been spent, the answer would be `changed`.
    for form in [refer("doc-1", 1, 2, &["harbor"]), retire("doc-1", 1, 2)] {
        let answer = host.write("a-lamp", form).await;
        assert_eq!(answer, named("written", &pair("doc-1", 1)));
    }
}

/// A Find of no reference answers alike ahead of the store's first commit and behind one of another workspace, also where its
/// query leaves a page no room for its whole terms. Rejects a report that goes by whether the store holds anything.
#[tokio::test]
async fn a_long_query_tells_nothing_of_another_workspaces_first_commit() {
    let daemon = Daemon::start().await;
    let host = Host::bound(&daemon, "s-1").await;
    let long = format!("delta {}", "x".repeat(4090));
    let before = host.found(&long, 8).await;
    assert_eq!((&before, commits(&daemon)), (&(vec![], complete()), 0));
    let note = vec![insert_decision("note", "delta", json!({}))];
    daemon
        .commit(Path::new(super::BETA_ROOT), "note", note)
        .await;
    assert_eq!(host.found(&long, 8).await, before);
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
    // The first two leave the daemon's page no room for the word of a withheld row beside their terms, and the last one
    // leaves it just that and none for the further spelling, by which alone the page finds `atlas`. Ahead of `atlas` a
    // spelling that finds nothing takes no reference's place.
    let with_atlas = [&["atlas".to_owned()], &keys[..31]].concat();
    for of_a_sigma in [&keys[..32], &with_atlas] {
        for (longest, length, found) in [
            (format!("delta {}", "x".repeat(4090)), 4096, &keys[..32]),
            (format!("delta σ2 {}", "x".repeat(4086)), 4096, of_a_sigma),
            (format!("delta σ2 {}", "x".repeat(4077)), 4087, of_a_sigma),
        ] {
            assert_eq!(longest.len(), length);
            let expected = (found.to_vec(), complete());
            assert_eq!(host.found(&longest, 32).await, expected);
        }
        host.hand_in(&["atlas"], "sector\nΣ2").await;
    }
    // Six hundred words of a sigma and a number: no page can be asked for both spellings of each.
    let numbers = ('0'..=char::MAX).filter(|it| it.is_numeric()).take(600);
    let words: Vec<String> = numbers.map(|it| format!("σ{it}")).collect();
    let words = words.join(" ");
    assert!(words.len() < 4096);
    let found = host.found(&words, 32).await;
    assert_eq!(found, (vec![], unavailable()));
}

/// A gateway of the host that is bound for the reader `principal`, in a host session of that name.
async fn bound_for(daemon: &Daemon, principal: &str) -> Host {
    let mut request = binding(principal);
    request.principal = principal.to_owned();
    let mut gateway = daemon.unhurried().with_clock(start);
    let handle = handle_of(&gateway.bind(&request).await);
    Host { gateway, handle }
}

/// A reader's own record stands first once the host has retired what its fetch shows closed. The host hands 40 records
/// of one word in for each of two readers, every fifth a second time at a higher order, and its own list closes the 32
/// that rank first to `p-1`. His Find at 32 names those 32, and the host's fetch passes none: he is shown nothing. The
/// host retires for him each one that its fetch refused, at the order of its newest hand-in, and asks again: the Find
/// answers what it answers in a store where the 32 never stood, the eight that he may read, each once and by their
/// rank. The reader `p-2`, to whom none is closed, finds all 40 at 32, by the word of each half, as before. Rejects a
/// retired reference that keeps a place at the limit or shapes the answer, a `retire` that takes another reader's
/// reference, and a host that asks again with no `retire` or retires at the order of an earlier hand-in.
#[tokio::test]
async fn a_reader_finds_his_own_records_once_the_host_retired_what_its_fetch_refused() {
    let keys: Vec<String> = (0..40).map(|at| format!("doc-{at:02}")).collect();
    let (closed, open) = keys.split_at(32);
    // The host's own list: each record's field, the order of its newest hand-in, and whether `p-1` may read it.
    let field = |key: &str| ["delta alder", "delta birch"][usize::from(key >= "doc-20")];
    let newest = |key: &str| 1 + u64::from(key.ends_with(['0', '5']));
    let fetch = |key: &str| !closed.iter().any(|it| it == key);

    let (daemon, bare) = (Daemon::start().await, Daemon::start().await);
    let reader = bound_for(&daemon, "p-1").await;
    let other = bound_for(&daemon, "p-2").await;
    let never = bound_for(&bare, "p-1").await;
    for (host, handed_in) in [(&reader, &keys[..]), (&other, &keys[..]), (&never, open)] {
        for key in handed_in {
            for order in 1..=newest(key) {
                let answer = host.write("a-lamp", refer(key, 1, order, &[field(key)]));
                assert_eq!(answer.await, named("written", &pair(key, 1)));
            }
        }
    }
    let halves = [("alder", &keys[..20]), ("birch", &keys[20..])];
    for (word, half) in halves {
        assert_eq!(other.found(word, 32).await, (half.to_vec(), complete()));
    }

    let asked = json!({"query": "delta", "limit": 32});
    let found = reader.find(asked.clone()).await;
    assert_eq!(keys_of(&found), closed);
    for key in keys_of(&found) {
        assert!(!fetch(key), "{key}");
        let gone = reader.write("a-lamp", retire(key, 1, newest(key)));
        assert_eq!(gone.await, named("written", &pair(key, 1)));
    }
    let found = reader.find(asked.clone()).await;
    assert_eq!(keys_of(&found), open);
    assert!(open.iter().all(|key| fetch(key)));
    assert_eq!(found, never.find(asked).await);
    assert_eq!(found["sources"], json!([complete()]));

    assert_eq!(other.found("delta", 32).await.0, closed);
    for (word, half) in halves {
        assert_eq!(other.found(word, 32).await, (half.to_vec(), complete()));
    }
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
    // The last two hold a part of a mark and no whole one.
    let parts = ["doc-<REDACTED:x", "doc_REDACTED>"];
    let keys = ["doc-1", "doc-2", "doc-3", "doc-4", "doc-5", "doc-6"];
    host.hand_in(&keys, "delta").await;
    host.hand_in(&parts, "delta").await;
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
    let repair = rekey.replace("summary", "rationale");
    let put = |key: &str, rationale: Value| {
        let put = store.execute(&repair, [&rationale.to_string(), &of_key(key)]);
        assert_eq!(put.unwrap(), 1);
    };
    put("doc-4", json!([MAX_REVISION + 1, ["delta"]]));
    put("doc-6", json!((1, ["delta"; 17])));
    // The kernel serves a row whose admission is of its own source kind alone.
    let id = of_key("doc-3");
    for (table, of) in [
        ("object_registry", "object_id"),
        ("admission_decisions", "subject_object_id"),
    ] {
        let rekind = format!("UPDATE {table} SET source_kind = 'assistant' WHERE {of} = ?1");
        assert_eq!(store.execute(&rekind, [&id]).unwrap(), 1);
    }
    let left = ["doc-5", parts[0], parts[1]].map(str::to_owned).to_vec();
    assert_eq!(host.found("delta", 8).await, (left, complete()));
    // A page withholds the fields of a reference in which its scan finds a secret, so nothing tells what they hold.
    put("doc-5", json!([1, [flagged("harbor")]]));
    let left = parts.map(str::to_owned).to_vec();
    let torn = partial("read_interrupted");
    assert_eq!(host.found("delta", 8).await, (left, torn));
    // The daemon serves each of the rows that the Find leaves out.
    let route = named_route(&daemon, "opencode", "list", Some("p-1")).await;
    let served = daemon.served(route, Path::new(ALPHA_ROOT), "list").await;
    assert_eq!(served.len(), keys.len() + parts.len());
    // A host's own key can hold a mark, which no Find tells from a page's: it is denied. A `retire` of it is judged as any.
    let stored = commits(&daemon);
    let marked = host
        .write("a-lamp", refer("doc-<REDACTED:x>", 1, 1, &["delta"]))
        .await;
    assert_eq!((marked, commits(&daemon)), (said("denied"), stored));
    let gone = host.write("a-lamp", retire("doc-<REDACTED:x>", 1, 1)).await;
    assert_eq!(gone, said("missing"));
}

/// The contract's one state: a memory that is written once the first page of a Find's references was read is no result of it,
/// also where the daemon then refuses the root at the second. A reference that is lost there takes no memory with it. Rejects a
/// memory scan at a tip of its own.
#[tokio::test]
async fn a_memory_written_behind_the_references_page_is_no_result() {
    let keys = ["doc-1", "doc-2", "doc-3"];
    for (loss, limit, left, report) in [
        (Loss::Nothing, 8, &keys[..], complete()),
        (Loss::Root, 8, &[], unavailable()),
        (Loss::Nothing, 1, &[], partial("read_interrupted")),
        (Loss::Nothing, 2, &[], partial("read_interrupted")),
        (Loss::Nothing, 3, &keys[1..2], partial("read_interrupted")),
    ] {
        let daemon = Daemon::start().await;
        let other = Writer::bound(&daemon, "p-1", "s-other").await;
        let (standing, _) = pair_of(&other.write("standing", put("delta stands")).await);
        let referring = Host::bound(&daemon, "s-2").await;
        referring.hand_in(&keys, "delta").await;
        let seam = Paged::of(&daemon, PAGE_2, loss);
        let waits = Arc::clone(&seam.waits);
        let gateway = Gateway::with_daemon(daemon.config(), seam).with_clock(start);
        let host = Host::of(gateway, "s-1").await;
        let landing = async {
            pair_of(&other.write("late", put("delta comes late")).await);
            if limit < 8 {
                referring.write("a-lamp", retire("doc-1", 1, 1)).await;
            }
        };
        let find = host.find(json!({"sources": ["memory", SOURCE], "limit": limit}));
        let answer = meanwhile(find, &waits, landing).await;
        assert_eq!(keys_of(&answer), [&[&*standing], left].concat());
        let current = json!({"source": "memory", "outcome": "complete", "freshness": "current"});
        assert_eq!(answer["sources"], json!([current, report]));
    }
}

/// A connection that ends as the references are read is the loss of the store: the candidates that the Find carries are no
/// result either, and both sources are `unavailable`.
#[tokio::test]
async fn a_daemon_lost_at_the_references_leaves_no_candidate() {
    let daemon = Daemon::start().await;
    let other = Host::bound(&daemon, "s-other").await;
    other.hand_in(&["doc-1"], "delta").await;
    // The one page of the references, and the read of what still stands.
    for at in [0, 1] {
        let seam = Paged::of(&daemon, at, Loss::Connection);
        let gateway = Gateway::with_daemon(daemon.config(), seam).with_clock(start);
        let host = Host::of(gateway, "s-1").await;
        let candidate =
            json!({"source": "host_records", "key": "a", "revision": 1, "fields": ["delta"]});
        let sources = ["host_records", SOURCE];
        let answer = host.find(json!({"sources": sources, "candidates": [candidate]}));
        let lost = sources.map(|source| json!({"source": source, "outcome": "unavailable"}));
        assert_eq!(
            answer.await,
            json!({"results": [], "sources": lost}),
            "{at}"
        );
    }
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
    /// The state of the last page.
    known_as_of: AtomicU64,
    waits: Arc<[Notify; 2]>,
}

#[derive(Clone, PartialEq)]
enum Loss {
    Nothing,
    /// The read `at` fails.
    Read,
    /// The connection ends at the read `at`.
    Connection,
    /// The daemon refuses the project's root at the read `at`.
    Root,
    /// The page of the read `at` is cut and names no position to read on from.
    Cut,
    /// The page of the read `at` holds its first row twice.
    Twice,
    /// The read `at`, by id, is answered at the state of the page before it, as one is that a commit meets halfway.
    Earlier,
    /// Each commit is made, and its answer does not come.
    Commit,
    /// Each commit waits until the test lets it go on.
    Waits,
    /// Each commit is made, and its answer has these members in the place of its own, or is this one where it holds a state.
    Answers(Value),
}

/// The answer to `sent` where `landing` ends while the call that `waits` holds waits. Fails where the first ends ahead of it.
async fn meanwhile<T>(
    sent: impl Future<Output = T>,
    waits: &[Notify; 2],
    landing: impl Future<Output = ()>,
) -> T {
    let mut sent = std::pin::pin!(sent);
    tokio::select! {
        _ = &mut sent => panic!("it ended ahead of the call"),
        () = waits[0].notified() => {}
    }
    landing.await;
    waits[1].notify_one();
    sent.await
}

impl Paged {
    fn of(daemon: &Daemon, at: usize, loss: Loss) -> Self {
        Self {
            wire: Unhurried(Wire::at(daemon.fixture.connection_file().as_ref())),
            at,
            loss,
            reads: AtomicUsize::new(0),
            known_as_of: AtomicU64::new(0),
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
        let is_it = self.reads.fetch_add(1, Ordering::SeqCst) == self.at;
        if is_it {
            match self.loss {
                Loss::Read => return Err(CallFailed::Answered),
                Loss::Connection => return Err(CallFailed::Unanswered),
                Loss::Cut | Loss::Twice => {}
                _ => {
                    self.waits[0].notify_one();
                    self.waits[1].notified().await;
                }
            }
            if self.loss == Loss::Root {
                let state = json!({"kind": "invalid", "reason": "project_mismatch"});
                return Ok(json!({ "state": state }).to_string().into());
            }
            if let (Rows::Objects { as_of, .. }, Loss::Earlier) = (&mut rows, &self.loss) {
                *as_of = Some(self.known_as_of.load(Ordering::SeqCst));
            }
        }
        if let Rows::Tip(Some(asked)) | Rows::Next(_, Some(asked)) = &mut rows {
            let Matching { max_rows, .. } = asked;
            *max_rows = (*max_rows).min(2);
        }
        let answer = self.wire.read(route, rows, limit).await?;
        let mut page: Value = serde_json::from_slice(&answer).unwrap();
        let known_as_of = page["known_as_of"].as_u64().unwrap_or(0);
        self.known_as_of.store(known_as_of, Ordering::SeqCst);
        if is_it && self.loss == Loss::Cut {
            page["next"].take();
            return Ok(page.to_string().into());
        }
        if is_it && self.loss == Loss::Twice {
            let first = page["rows"][0].clone();
            page["rows"].as_array_mut().unwrap().insert(0, first);
            return Ok(page.to_string().into());
        }
        Ok(answer)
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
        if self.loss == Loss::Waits {
            self.waits[0].notify_one();
            self.waits[1].notified().await;
        }
        let answer = self.wire.commit(route, commit, limit).await;
        match &self.loss {
            Loss::Commit => answer.and(Err(CallFailed::Answered)),
            Loss::Answers(told) if told.get("state").is_some() => Ok(told.to_string().into()),
            Loss::Answers(told) => {
                let mut answer: Value = serde_json::from_slice(&answer?).unwrap();
                let members = told.as_object().unwrap().clone();
                answer.as_object_mut().unwrap().extend(members);
                Ok(answer.to_string().into())
            }
            _ => answer,
        }
    }
}

/// The second page of a Find over five references in pages of two, and its last read, which asks what still stands.
const PAGE_2: usize = 1;
const LAST: usize = 3;

/// What happens ahead of the read.
enum Lands {
    Nothing,
    /// The seam meets this loss of its own.
    Meets(Loss),
    /// The Find's clock passes its deadline behind so many readings.
    Deadline(usize),
    /// Another session of the principal sends this.
    Write(Value),
    /// It does, and the read is answered at the state that the pages were read at.
    WriteWithin(Value),
}

/// The deadline ends a Find's work between two rows of a page. The oldest of its rows is withheld, and a Find whose time runs
/// out ahead of that row tells the deadline and nothing of the row. The time runs out at each fifth reading of the clock in
/// turn, so at one of them it does so within the fifty rows. Rejects a page that is read to its end whatever the time.
#[tokio::test]
async fn a_find_reads_no_row_of_a_page_behind_its_deadline() {
    let daemon = Daemon::start().await;
    let left = Arc::new(AtomicUsize::new(usize::MAX));
    let readings = Arc::clone(&left);
    let clock = move || match readings.load(Ordering::SeqCst) {
        0 => start() + Duration::from_secs(1),
        left => {
            readings.store(left - 1, Ordering::SeqCst);
            start()
        }
    };
    let host = Host::of(daemon.unhurried().with_clock(clock), "s-1").await;
    host.hand_in(&["withheld"], "harbor").await;
    let keys: Vec<String> = (0..50).map(|at| format!("doc-{at:02}")).collect();
    let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
    host.hand_in(&keys, "maple\northographic").await;
    let store = rusqlite::Connection::open(daemon.kernel_file()).unwrap();
    let triggers = rusqlite::config::DbConfig::SQLITE_DBCONFIG_ENABLE_TRIGGER;
    store.set_db_config(triggers, false).unwrap();
    let mask = "UPDATE decisions SET decision_payload = CAST(json_set(CAST(decision_payload AS TEXT), '$.rationale', ?1) \
                AS BLOB) WHERE json_extract(CAST(decision_payload AS TEXT), '$.summary') = 'withheld'";
    let secret = json!([1, [flagged("harbor")]]).to_string();
    assert_eq!(store.execute(mask, [secret]), Ok(1));

    let mut told = Vec::new();
    for readings in (0..100).step_by(5) {
        left.store(readings, Ordering::SeqCst);
        told.push(host.found("north", 8).await);
    }
    let late = (vec![], partial("deadline"));
    assert!(told.contains(&late), "{told:?}");
    assert_eq!(told.pop(), Some((vec![], partial("read_interrupted"))));
}

/// R5: a Find reads its references in pages, newest first, and the store can change between two of them and ahead of its
/// answer. One that is retired by then is no result. One that is retired or handed in again behind the first page shows
/// its text on no later page of that snapshot, so the Find does not say `complete`, whether or not its new fields hold the
/// word; nor does it where a page fails or the deadline passes between two, where no result stands. A change of a reference
/// that holds no word of the query changes nothing. Rejects a Find that answers what its pages held without a look at the
/// store, and one that reports each of these as `complete`.
#[tokio::test]
async fn a_find_over_several_pages_reports_what_changed_beneath_it() {
    let keys = ["doc-1", "doc-2", "doc-3", "doc-4", "doc-5"];
    let lantern = |key| Lands::Write(refer(key, 2, 2, &["lantern"]));
    let again = |key| Lands::Write(refer(key, 2, 2, &["delta"]));
    let gone = |key| Lands::Write(retire(key, 1, 1));
    let within = Lands::WriteWithin(retire("doc-1", 1, 1));
    let (meets, torn, late) = (Lands::Meets, "read_interrupted", "deadline");
    let lost = "unavailable";
    // The results by the numbers of their keys, and the report: `complete`, `unavailable` or the gap of a `partial` one.
    for (what, at, lands, left, report) in [
        ("nothing", PAGE_2, Lands::Nothing, "12345", "complete"),
        ("another", PAGE_2, lantern("other"), "12345", "complete"),
        ("again", PAGE_2, again("doc-1"), "2345", torn),
        ("again behind it", PAGE_2, again("doc-5"), "1234", torn),
        ("gone", PAGE_2, gone("doc-5"), "1234", torn),
        ("gone ahead of it", PAGE_2, gone("doc-1"), "2345", torn),
        ("of one place", PAGE_2, gone("doc-1"), "", torn),
        ("of one, another word", PAGE_2, lantern("doc-1"), "", torn),
        ("of one place at length", PAGE_2, gone("doc-1"), "", torn),
        ("a row twice", LAST, meets(Loss::Twice), "", torn),
        ("another word", PAGE_2, lantern("doc-1"), "2345", torn),
        ("gone at last", LAST, gone("doc-1"), "2345", torn),
        ("gone within the last read", LAST, within, "2345", torn),
        ("no first page", 0, meets(Loss::Read), "", lost),
        ("a failed page", PAGE_2, meets(Loss::Read), "45", torn),
        ("a failed last read", LAST, meets(Loss::Read), "", torn),
        ("a cut page", PAGE_2, meets(Loss::Cut), "2345", torn),
        ("a refused root", 0, meets(Loss::Root), "", lost),
        ("refused at last", LAST, meets(Loss::Root), "", lost),
        ("a deadline", PAGE_2, Lands::Deadline(0), "", late),
        ("a late deadline", LAST, Lands::Deadline(0), "", late),
        ("a deadline behind it", LAST, Lands::Deadline(1), "", late),
    ] {
        let daemon = Daemon::start().await;
        let other = Host::bound(&daemon, "s-other").await;
        other.hand_in(&keys, "delta").await;
        let loss = match &lands {
            Lands::Meets(loss) => loss.clone(),
            Lands::WriteWithin(_) => Loss::Earlier,
            _ => Loss::Nothing,
        };
        let seam = Paged::of(&daemon, at, loss);
        let waits = Arc::clone(&seam.waits);
        let in_time = Arc::new(AtomicUsize::new(usize::MAX));
        let readings = Arc::clone(&in_time);
        let clock = move || -> Instant {
            match readings.load(Ordering::SeqCst) {
                0 => return start() + Duration::from_secs(1),
                usize::MAX => {}
                left => readings.store(left - 1, Ordering::SeqCst),
            }
            start()
        };
        let gateway = Gateway::with_daemon(daemon.config(), seam).with_clock(clock);
        let host = Host::of(gateway, "s-1").await;
        let limit = if what.starts_with("of one") { 1 } else { 8 };
        // A query that leaves a page no room for its whole terms beside the word of a withheld row.
        let long = format!("delta {}", "x".repeat(4_090));
        let is_long = what.ends_with("at length");
        let find = host.found(if is_long { &long } else { "delta" }, limit);
        let found = match lands {
            Lands::Meets(Loss::Root) | Lands::Nothing => meanwhile(find, &waits, async {}).await,
            Lands::Meets(_) => find.await,
            Lands::Deadline(behind) => {
                let landing = async { in_time.store(behind, Ordering::SeqCst) };
                meanwhile(find, &waits, landing).await
            }
            Lands::Write(form) | Lands::WriteWithin(form) => {
                let landing = async {
                    let answer = other.write("a-lamp", form).await;
                    assert_eq!(answer["outcome"], "written", "{what}: {answer}");
                };
                meanwhile(find, &waits, landing).await
            }
        };
        let keys = left.chars().map(|number| format!("doc-{number}")).collect();
        let report = match report {
            "complete" => complete(),
            "unavailable" => unavailable(),
            gap => partial(gap),
        };
        assert_eq!(found, (keys, report), "{what}");
    }
}

/// A JSON newline escape in stored metadata is not the letter `n` in a search field.
#[tokio::test]
async fn a_field_escape_does_not_spend_the_reference_scan_bound() {
    let daemon = Daemon::start().await;
    let gateway = daemon.unhurried().with_clock(start).with_scan_bound(1);
    let host = Host::of(gateway, "s-1").await;
    host.hand_in(&["atlas"], "north").await;
    let expected = (vec!["atlas".to_owned()], complete());
    assert_eq!(host.found("north", 1).await, expected);
    host.hand_in(&["index"], "maple\northographic").await;
    assert_eq!(host.found("north", 1).await, expected);
}

/// A Find for `σ2` asks its page for `ς2` too. A newer reference whose field is `ς2` stands on that page, is no match, and
/// spends no place of the bound. One whose field has a line that begins `Σ2` is there by that spelling alone, and spends the
/// one place ahead of an older match, also where the query leaves the page no room for its whole terms. Rejects a bound that
/// counts what the page was asked for, and a page that leaves the spelling out where the query is long.
#[tokio::test]
async fn the_further_spelling_spends_the_bound_by_the_fields_alone() {
    let daemon = Daemon::start().await;
    let gateway = daemon.unhurried().with_clock(start).with_scan_bound(1);
    let host = Host::of(gateway, "s-1").await;
    let found = |key: &str, report: Value| (vec![key.to_owned()], report);
    host.hand_in(&["atlas"], "sector\nΣ2").await;
    host.hand_in(&["index"], "ς2").await;
    assert_eq!(host.found("σ2", 1).await, found("atlas", complete()));
    assert_eq!(host.found("ς2", 1).await, found("index", complete()));
    host.hand_in(&["newest"], "harbor\nΣ2").await;
    for query in ["σ2".to_owned(), format!("σ2 sector {}", "x".repeat(4_085))] {
        let newest = found("newest", partial("scan_bound"));
        assert_eq!(host.found(&query, 1).await, newest);
    }
}

/// A newer reference that holds a term in its revision alone takes the bound and is no result. Rejects a bound that counts
/// the references by their keys and fields alone.
#[tokio::test]
async fn a_revision_spends_the_reference_scan_bound() {
    let daemon = Daemon::start().await;
    let gateway = daemon.unhurried().with_clock(start).with_scan_bound(1);
    let host = Host::of(gateway, "s-1").await;
    host.hand_in(&["doc-1"], "delta").await;
    let revised = refer("doc-2", 4123, 1, &["harbor"]);
    assert_eq!(host.write("a-lamp", revised).await["outcome"], "written");
    let doc = vec!["doc-1".to_owned()];
    assert_eq!(host.found("delta", 8).await, (doc, complete()));
    let past = host.found("delta 4123", 8).await;
    assert_eq!(past, (vec![], partial("scan_bound")));
}

/// At the start of a line `Σ2` lowers to `σ2`: the newline is not a preceding cased letter.
#[tokio::test]
async fn a_multiline_reference_matches_the_same_field_as_a_candidate() {
    let daemon = Daemon::start().await;
    let host = Host::bound(&daemon, "s-1").await;
    let field = "sector\nΣ2";
    host.hand_in(&["atlas"], field).await;
    let answer = host.find(json!({"query": "σ2", "sources": ["host_records"],
        "candidates": [{"source": "host_records", "key": "atlas", "revision": 1, "fields": [field]}]})).await;
    assert_eq!(keys_of(&answer), ["atlas"]);
    let expected = (vec!["atlas".to_owned()], complete());
    // The key admits the page row, but only the field can make it a result.
    assert_eq!(host.found("atlas σ2", 1).await, expected);
    assert_eq!(host.found("σ2", 1).await, expected);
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
    // The fifth and the sixth hold a term in their keys alone: they take the bound and are no result. A word that is the
    // daemon's own mark takes none of it.
    let host = Host::bound(&daemon, "s-1").await;
    host.hand_in(&["delta-5", "delta-6"], "harbor").await;
    host.hand_in(&["doc-7", "doc-8"], "redacted").await;
    for (bound, found, report) in [
        (1, &keys[..0], partial("scan_bound")),
        (4, &keys[2..], partial("scan_bound")),
        (5, &keys[1..], partial("scan_bound")),
        (6, &keys[..], complete()),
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

/// The contract's one state: a workspace that is archived, and a memory that is retired ahead of a reference, behind the read
/// that confirmed the memory leave neither as a result, and both sources say so. A write of another record there changes
/// nothing. Rejects a Find that keeps a memory which its own last read shows gone.
#[tokio::test]
async fn a_memory_that_is_gone_at_the_references_last_read_is_no_result() {
    for lands in ["archive", "both retired", "another"] {
        let daemon = Daemon::start().await;
        let other = Writer::bound(&daemon, "p-1", "s-other").await;
        let memory = pair_of(&other.write("standing", put("delta stands")).await);
        let referring = Host::bound(&daemon, "s-2").await;
        referring.hand_in(&["doc-1"], "delta").await;
        // Ahead of it stand the one page of each source and the read of the memory's head.
        let seam = Paged::of(&daemon, 3, Loss::Nothing);
        let waits = Arc::clone(&seam.waits);
        let gateway = Gateway::with_daemon(daemon.config(), seam).with_clock(start);
        let host = Host::of(gateway, "s-1").await;
        let landing = async {
            match lands {
                "archive" => order(&daemon, MemoryAct::Archive).await,
                "both retired" => {
                    let gone = other
                        .write("gone", super::write_effects::retire(&memory))
                        .await;
                    assert_eq!(gone, named("written", &memory));
                    let gone = referring.write("a-lamp", retire("doc-1", 1, 1)).await;
                    assert_eq!(gone, named("written", &pair("doc-1", 1)));
                }
                _ => drop(pair_of(&other.write("late", put("a lantern")).await)),
            }
        };
        let find = host.find(json!({"sources": ["memory", SOURCE]}));
        let answer = meanwhile(find, &waits, landing).await;
        let of_memory = |mut report: Value| {
            (report["source"], report["freshness"]) = (json!("memory"), json!("current"));
            report
        };
        let (keys, report) = match lands {
            "another" => (vec![&*memory.0, "doc-1"], complete()),
            _ => (vec![], partial("read_interrupted")),
        };
        assert_eq!(keys_of(&answer), keys, "{lands}");
        let sources = json!([of_memory(report.clone()), report]);
        assert_eq!(answer["sources"], sources, "{lands}");
    }
}

/// A restore that lands behind the references' page, which an archive left empty, and ahead of the memory's leaves a memory
/// and no reference: the references do not say `complete`. The next Find names both. Rejects a page at 0 that is taken for
/// the state that the memory was then read at.
#[tokio::test]
async fn a_restore_between_the_references_and_the_memory_is_told() {
    let daemon = Daemon::start().await;
    let other = Writer::bound(&daemon, "p-1", "s-other").await;
    let (memory, _) = pair_of(&other.write("standing", put("delta stands")).await);
    let referring = Host::bound(&daemon, "s-2").await;
    referring.hand_in(&["doc-1"], "delta").await;
    let seam = Paged::of(&daemon, PAGE_2, Loss::Nothing);
    let waits = Arc::clone(&seam.waits);
    let gateway = Gateway::with_daemon(daemon.config(), seam).with_clock(start);
    let host = Host::of(gateway, "s-1").await;
    order(&daemon, MemoryAct::Archive).await;
    let both = json!({"sources": ["memory", SOURCE]});
    let landing = order(&daemon, MemoryAct::Restore);
    let answer = meanwhile(host.find(both.clone()), &waits, landing).await;
    assert_eq!(keys_of(&answer), [&*memory]);
    let current = json!({"source": "memory", "outcome": "complete", "freshness": "current"});
    let torn = partial("read_interrupted");
    assert_eq!(answer["sources"], json!([current, torn]));
    let answer = host.find(both).await;
    assert_eq!(keys_of(&answer), [&*memory, "doc-1"]);
    assert_eq!(answer["sources"][1], complete());
}

/// What the daemon answers a hand-in is held to what was sent: a word of the other form, a pair or an order that was not
/// sent, a revision past the contract's, the receipt of an earlier send, and every refusal but the one of a text that the
/// store would mask leave the outcome open. Rejects a `written` or a `denied` that rests on one word of the answer.
#[tokio::test]
async fn an_answer_that_is_not_of_the_hand_in_leaves_its_outcome_open() {
    let daemon = Daemon::start().await;
    let told = |reference: Value| json!({ "reference": reference });
    let done = |revision: u64, order: u64| {
        told(json!({"outcome": "done", "revision": revision, "order": order}))
    };
    let stands = |revision: u64, order: u64| {
        told(json!({"outcome": "stands", "revision": revision, "order": order}))
    };
    let refused = |reason: &str| json!({"state": {"kind": "invalid", "reason": reason}});
    let mut contradicted = refused("invalid_input");
    contradicted["reference"] = json!({"outcome": "missing"});
    let unordered = told(json!({"outcome": "missing", "order": 1_u64 << 53}));
    let mut merged = told(json!({"outcome": "done", "order": 3}));
    merged["merged"] = json!(["a"]);
    let mut tokens = done(7, 3);
    tokens["tokens"] = json!(["a"]);
    let past = json!({"outcome": "stands", "revision": MAX_REVISION + 1, "order": 4});
    let repeated = json!({"receipt": {"commit_seq": 9, "replayed": true}, "known_as_of": 9});
    let (hands_in, retires) = (refer("doc-1", 7, 3, &["delta"]), retire("doc-1", 7, 3));
    let written = named("written", &pair("doc-1", 7));
    for (form, answer, expected) in [
        (&hands_in, done(7, 3), &written),
        (&hands_in, refused("invalid_input"), &said("denied")),
        (&hands_in, done(8, 3), &said("unavailable")),
        (&hands_in, done(7, 4), &said("unavailable")),
        (
            &hands_in,
            told(json!({"outcome": "missing"})),
            &said("unavailable"),
        ),
        (
            &hands_in,
            told(json!({"outcome": "torn"})),
            &said("unavailable"),
        ),
        (&hands_in, told(past), &said("unavailable")),
        (&hands_in, json!({"receipt": null}), &said("unavailable")),
        (&hands_in, repeated, &said("unavailable")),
        (&hands_in, refused("already_exists"), &said("unavailable")),
        (&hands_in, contradicted, &said("unavailable")),
        (
            &retires,
            told(json!({"outcome": "done", "order": 3})),
            &written,
        ),
        (&retires, done(7, 3), &said("unavailable")),
        (
            &retires,
            told(json!({"outcome": "done"})),
            &said("unavailable"),
        ),
        (&hands_in, tokens, &said("unavailable")),
        (&retires, stands(7, 3), &said("unavailable")),
        (&retires, stands(8, 2), &said("unavailable")),
        (&retires, stands(8, 3), &said("unavailable")),
        (&retires, stands(8, 4), &named("changed", &pair("doc-1", 8))),
        (&retires, stands(7, 4), &named("changed", &pair("doc-1", 7))),
        (&hands_in, stands(8, 2), &said("unavailable")),
        (&hands_in, stands(8, 1 << 53), &said("unavailable")),
        (&retires, unordered, &said("unavailable")),
        (&retires, merged, &said("unavailable")),
        (
            &retires,
            told(json!({"outcome": "retired", "order": 3})),
            &said("unavailable"),
        ),
        (
            &retires,
            told(json!({"outcome": "stands"})),
            &said("unavailable"),
        ),
    ] {
        let seam = Paged::of(&daemon, usize::MAX, Loss::Answers(answer.clone()));
        let gateway = Gateway::with_daemon(daemon.config(), seam).with_clock(start);
        let host = Host::of(gateway, "s-1").await;
        assert_eq!(
            host.write("a-lamp", form.clone()).await,
            *expected,
            "{form} {answer}"
        );
    }
}

/// A library's caller asks a binding what it allows: of the source a Find and a `write` on version 2, where Bind listed the
/// operation, and never a Read. Rejects an answer that goes by the source's name alone.
#[tokio::test]
async fn a_binding_says_what_it_allows_of_the_source() {
    let daemon = Daemon::start().await;
    let (every, mut no_find, mut first) = (binding("s-1"), binding("s-2"), binding("s-3"));
    no_find.operations.retain(|allowed| allowed != "find");
    first.versions = vec![1];
    for (request, find, write) in [
        (every, true, true),
        (no_find, false, true),
        (first, false, false),
    ] {
        let mut gateway = daemon.unhurried();
        let handle = handle_of(&gateway.bind(&request).await);
        let binding = gateway.binding(&handle).expect("a binding");
        let allows = [Operation::Find, Operation::Write, Operation::Read]
            .map(|of| binding.allows(SOURCE, of));
        assert_eq!(allows, [find, write, false], "{request:?}");
    }
}

/// The log's line of a `write` names the form where it is one of the source, whatever the answer, beside the members of
/// every other line, and holds no key, no field and no `write_id`. A line of another `write` names none. Rejects a line that
/// names the form of what took effect alone.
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
