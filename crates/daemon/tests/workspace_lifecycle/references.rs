//! A host's pointer to a record of its own (issue #2435; `docs/host-wire-protocol.md`, Section 7.22): what the store
//! keeps of one, and what is left of it behind a newer hand-in, a retirement and a project's delete.
//!
//! Every key and every field is made up. A scan for a word looks for it in clear, in base64 and in hexadecimal under the
//! test's own data root, and each scan that must find nothing stands beside one that found the word, but for the secret
//! that the store refuses.

use std::collections::BTreeSet;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD_NO_PAD;
use daemon::dispatch::PreparedOutcome;
use daemon::kernel_route_fixtures::{
    admission, decision_spec_in_domain, ensure_domain, ensure_route_scope, ingest_request, intent,
    read_request,
};
use host_runtime::RouteHandle;
use kernel::{
    ArtifactGcFault, ArtifactIngestRequest, ArtifactStorageStep, EventKind, Sensitivity,
    SourceClass, TaintClass,
};
use serde_json::{Value, json};

use super::delete::{MEMORY_STORE, bind_as, delete};
use super::scene::*;
use super::support::data_files::holding;
use super::support::kernel_daemon::{
    KernelDaemon, SESSION, commit_request, object_ids, retire_decision, state_kind, state_reason,
};
use super::support::memory_reviewer_publish::now_ms;

/// `word` in clear, in hexadecimal of either case, and in base64 at each of its three places in a group of three bytes,
/// less the characters that a neighbour of the word shares.
fn forms(word: &str) -> [String; 6] {
    let hex = |byte: u8| format!("{byte:02x}");
    let hex: String = word.bytes().map(hex).collect();
    let base64 = |ahead: usize| {
        let bytes = ["\0".repeat(ahead).as_bytes(), word.as_bytes()].concat();
        let encoded = STANDARD_NO_PAD.encode(&bytes);
        encoded[(8 * ahead).div_ceil(6)..8 * bytes.len() / 6].to_owned()
    };
    let capitals = hex.to_uppercase();
    [
        word.to_owned(),
        hex,
        capitals,
        base64(0),
        base64(1),
        base64(2),
    ]
}

/// The files and names under `root` that hold a form of one of `words`, each with the word.
fn places(root: &Path, words: &[&str]) -> BTreeSet<(String, String)> {
    let forms: Vec<_> = (words.iter())
        .flat_map(|word| forms(word).map(|form| (*word, form)))
        .collect();
    let needles: Vec<_> = forms.iter().map(|(_, form)| form.as_str()).collect();
    (forms.iter().zip(holding(root, &needles)))
        .flat_map(|((word, _), files)| files.into_iter().map(|file| (file, (*word).to_owned())))
        .collect()
}

/// Asserts that the Kernel's file or its log holds each word, so that a later scan could find it.
fn assert_stands(root: &Path, words: &[&str]) {
    let places = places(root, words);
    for word in words {
        let of_the_store = |(file, held): &(String, String)| {
            held == word && [KERNEL_STORE, KERNEL_LOG].contains(&file.as_str())
        };
        assert!(places.iter().any(of_the_store), "{word} in {places:?}");
    }
}

/// The answer to a matching page of `domain` for `query` on `route`.
async fn page(daemon: &KernelDaemon, route: RouteHandle, domain: &str, query: &str) -> Value {
    let mut request = read_request(daemon.project(), SESSION, "explicit_search", None);
    request["matching"] = json!(query);
    request["decisions_of"] = json!(domain);
    let answer = daemon.call_on(route, request).await;
    assert_eq!(state_kind(&answer), "available", "{answer}");
    answer
}

async fn send(daemon: &KernelDaemon, route: RouteHandle, key: &str, operation: Value) -> Value {
    let request = commit_request(daemon.project(), key, key, vec![operation]);
    daemon.call_on(route, request).await
}

async fn alice(daemon: &KernelDaemon) -> RouteHandle {
    bind_as(daemon, 8, daemon.project(), "test", SESSION, Some("alice")).await
}

/// The scan finds a word in each form that it looks for. The forms are of `printf 'xxlanternquay' | base64` and
/// `printf 'lanternquay' | xxd -p`, with no `x`, one and two ahead of the word.
#[test]
fn the_scan_finds_a_word_in_each_form() {
    let root = tempfile::tempdir().unwrap();
    for (name, text) in [
        ("clear", "a lanternquay b"),
        ("hex", "6c616e7465726e71756179"),
        ("capitals", "6C616E7465726E71756179"),
        ("base64-0", "bGFudGVybnF1YXk="),
        ("base64-1", "eGxhbnRlcm5xdWF5"),
        ("base64-2", "eHhsYW50ZXJucXVheQ=="),
        ("none", "lantern quay"),
    ] {
        std::fs::write(root.path().join(name), text).unwrap();
    }
    let found = places(root.path(), &["lanternquay"]);
    let found: Vec<_> = found.iter().map(|(file, _)| file.as_str()).collect();
    let forms = ["base64-0", "base64-1", "base64-2", "capitals", "clear"];
    assert_eq!(found, [&forms[..], &["hex"]].concat());
}

/// Why a reference has operations of its own: a decision of any domain that `retire_decision` retired stands under the
/// data root with its words, and a project's delete takes them. A matching page serves the domain that it names, one of
/// the daemon's own among them.
#[tokio::test]
async fn a_retired_decision_keeps_its_words_until_the_delete() {
    let daemon = KernelDaemon::start().await;
    let (root, alice) = (daemon.data_home(), alice(&daemon).await);
    let words = ["lanternquay", "cobaltmooring"];
    let mut row = json!({"op": "insert_decision", "spec": spec("pointer", 1, words[0], words[1])});
    row["spec"]["domain_id"] = json!("a-tests-own");
    row["spec"]["principal_only"] = json!(true);
    let written = send(&daemon, alice, "write", row).await;
    assert_eq!(state_kind(&written), "available", "{written}");
    let served = page(&daemon, alice, "a-tests-own", "cobaltmooring").await;
    assert_eq!(object_ids(&served), ["pointer"]);
    let own = daemon.store().commit(intent("own"), |envelope| {
        let (_, scope) = ensure_route_scope(envelope, daemon.project())?;
        ensure_domain(envelope, "named-files")?;
        let spec = decision_spec_in_domain("file", &scope, "named-files", "record", "ambertiller");
        envelope.insert_decision(spec)?;
        daemon::kernel_route_fixtures::verify_decision(envelope, "file")?;
        Ok(String::new())
    });
    own.unwrap();
    let served = page(&daemon, alice, "named-files", "ambertiller").await;
    assert_eq!(object_ids(&served), ["file"]);

    let retired = send(&daemon, alice, "retire", retire_decision("pointer")).await;
    assert_eq!(state_kind(&retired), "available", "{retired}");
    let served = page(&daemon, alice, "a-tests-own", "cobaltmooring").await;
    assert_eq!(object_ids(&served), [""; 0]);
    assert_stands(root, &words);
    let deleted = send(&daemon, alice, "delete", delete()).await;
    assert_eq!(erased(&deleted), &done());
    assert_eq!(places(root, &words), BTreeSet::new());
}

const REFERENCES: &str = "host-references";

fn refer(key: &str, revision: i64, order: i64, fields: &[&str]) -> Value {
    json!({"op": "refer_reference", "key": key, "revision": revision, "order": order, "fields": fields})
}

fn retire(key: &str, revision: i64, order: i64) -> Value {
    json!({"op": "retire_reference", "key": key, "revision": revision, "order": order})
}

fn named_by(pass: &str, mut refer: Value) -> Value {
    refer["pass"] = json!(pass);
    refer
}

fn begin(pass: &str) -> Value {
    json!({"op": "pass_references", "name": pass})
}

fn close(pass: &str, count: i64) -> Value {
    json!({"op": "pass_references", "name": pass, "count": count})
}

fn passed(retired: usize, more: bool) -> Value {
    json!({"outcome": "passed", "retired": retired, "more": more})
}

/// The members `reference` and `receipt` of the answer to `operation` on `route`, which holds nothing else that a caller
/// could learn of a row or of the checkpoint from.
async fn answered(
    daemon: &KernelDaemon,
    route: RouteHandle,
    key: &str,
    operation: Value,
) -> (Value, Value) {
    let mut answer = send(daemon, route, key, operation).await;
    let (reference, receipt) = (answer["reference"].take(), answer["receipt"].take());
    let whole = json!({
        "state": {"kind": "available"}, "known_as_of": receipt["commit_seq"], "tokens": [], "merged": [],
        "receipt": null, "reference": null,
    });
    assert_eq!(answer, whole, "{key}");
    assert_eq!(receipt.as_object().unwrap().len(), 2, "{receipt}");
    (reference, receipt)
}

async fn told(daemon: &KernelDaemon, route: RouteHandle, key: &str, operation: Value) -> Value {
    answered(daemon, route, key, operation).await.0
}

/// A reference stands as it was handed in.
fn taken(revision: i64, order: i64) -> Value {
    json!({"outcome": "done", "revision": revision, "order": order})
}

fn stands(revision: i64, order: i64) -> Value {
    json!({"outcome": "stands", "revision": revision, "order": order})
}

fn gone(order: i64) -> Value {
    json!({"outcome": "done", "order": order})
}

fn retired(order: i64) -> Value {
    json!({"outcome": "retired", "order": order})
}

fn invalid() -> Value {
    json!({"state": {"kind": "invalid", "reason": "invalid_input"}})
}

/// What the page of a query serves of each reference: the key, and the stored text of the revision and the fields.
async fn served(daemon: &KernelDaemon, route: RouteHandle, query: &str) -> Vec<(String, String)> {
    let page = page(daemon, route, REFERENCES, query).await;
    let rows = page["rows"].as_array().unwrap().iter().map(|row| {
        let text = |member: &str| {
            row["decision"]["payload"][member]
                .as_str()
                .unwrap()
                .to_owned()
        };
        (text("summary"), text("rationale"))
    });
    rows.collect()
}

/// A caller's observation in `domain`.
fn observation(domain: &str) -> Value {
    json!({"op": "insert_observation", "spec": {
        "observation_id": "own", "object_id": "own", "domain_id": domain, "observation_kind": "code_present",
        "payload": {"summary": "own", "classification": "code_present"}, "observed_at": 1,
        "source_id": "own", "source_revision": 1,
    }})
}

/// How many revisions of references the store holds, how many of them are live, and how many hold a text.
fn revisions(root: &Path) -> (i64, i64, i64) {
    let of = |more: &str| {
        let sql =
            "SELECT COUNT(*) FROM decisions d JOIN object_registry o ON o.object_id=d.object_id
                   WHERE o.domain_id='host-references'";
        count(root, &format!("{sql}{more}"))
    };
    let text = r#" AND CAST(decision_payload AS TEXT)<>'{"summary":"[redacted:operator]","rationale":""}'"#;
    (
        of(""),
        of(" AND d.invalidated_commit_seq IS NULL"),
        of(text),
    )
}

/// Counts the truncating checkpoints from here on, each of which fails where `refused` says so.
fn count_tries(daemon: &KernelDaemon, refused: bool) -> Arc<AtomicUsize> {
    let checkpoints = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&checkpoints);
    let errno = refused.then_some(rustix::io::Errno::IO.raw_os_error());
    daemon
        .store()
        .on_storage_step_for_test(ArtifactStorageStep::LogTruncate, move || {
            counted.fetch_add(1, SeqCst);
            errno
        });
    checkpoints
}

/// [`count_tries`] behind a checkpoint that pays what the store owes from its open on, which a maintenance pass of the
/// daemon's own would otherwise try under the count. It holds no more than that: a truncation that a later request of
/// the test leaves owed is tried by such a pass too. The daemon's passes come 30 s apart while they are idle and healthy,
/// as they are in these cases, and 5 s behind one that did work or failed.
fn count_checkpoints(daemon: &KernelDaemon, refused: bool) -> Arc<AtomicUsize> {
    let soon = Instant::now() + Duration::from_secs(20);
    assert_eq!(daemon.store().checkpoint_truncate(soon), Ok(true));
    count_tries(daemon, refused)
}

/// Runs maintenance passes at `now` until the store owes no truncation, by its own answer, at most twenty: one pass
/// makes one try, whose wait of 25 ms a loaded machine can miss. That one pass pays, the Kernel's own tests hold.
pub fn pay(store: &kernel::KernelStore, now: i64) {
    for _ in 0..20 {
        store.run_staging_maintenance(now).unwrap();
        if !store.owes_log_truncation() {
            return;
        }
    }
    panic!("the truncation stayed owed behind twenty passes");
}

/// Behind a retirement neither the key nor a field stands in a file, a name or a cell, a receipt and a change event among
/// them, and the kept order still refuses a late hand-in. Rejects a retirement that leaves the text, and an id, a receipt
/// or a change event that keeps the key.
#[tokio::test]
async fn a_retired_reference_leaves_its_order_and_no_word() {
    let daemon = KernelDaemon::start().await;
    let (root, alice) = (daemon.data_home(), alice(&daemon).await);
    let words = ["lanternquay", "cobaltmooring", "ambertiller"];
    let checkpoints = count_checkpoints(&daemon, false);
    let first = refer(words[0], 3, 7, &["cobaltmooring", "the ambertiller chart"]);
    assert_eq!(
        told(&daemon, alice, "refer", first.clone()).await,
        taken(3, 7)
    );
    assert_eq!(checkpoints.load(SeqCst), 0, "nothing was overwritten");
    assert_stands(root, &words);
    assert_eq!(
        told(&daemon, alice, "retire", retire(words[0], 3, 7)).await,
        gone(7)
    );
    assert_eq!(checkpoints.load(SeqCst), 1);
    assert_eq!(places(root, &words), BTreeSet::new());
    assert_eq!(revisions(root), (1, 0, 0));
    assert_eq!(told(&daemon, alice, "late", first).await, retired(7));
    // Nothing is left to overwrite.
    let again = told(&daemon, alice, "again", retire(words[0], 3, 7)).await;
    assert_eq!(again, gone(7));
    assert_eq!(places(root, &words), BTreeSet::new());
    assert_eq!(checkpoints.load(SeqCst), 1);
}

/// Behind a newer hand-in the earlier fields stand nowhere, and a page serves the new ones: the key in the summary, and
/// the revision and the fields in the rationale, with no name of a member that a query could find. Rejects a correction
/// that keeps the earlier text.
#[tokio::test]
async fn a_newer_reference_leaves_no_word_of_the_earlier_fields() {
    let daemon = KernelDaemon::start().await;
    let (root, alice) = (daemon.data_home(), alice(&daemon).await);
    let earlier = ["cobaltmooring", "ambertiller"];
    let checkpoints = count_checkpoints(&daemon, false);
    told(
        &daemon,
        alice,
        "first",
        refer("lanternquay", 3, 7, &earlier),
    )
    .await;
    assert_stands(root, &earlier);
    let newer = refer("lanternquay", 4, 8, &["russethalyard", "a \"mapleoar\""]);
    assert_eq!(told(&daemon, alice, "newer", newer).await, taken(4, 8));
    assert_eq!(checkpoints.load(SeqCst), 1);
    assert_eq!(places(root, &earlier), BTreeSet::new());
    assert_eq!(revisions(root), (2, 1, 1));
    let page = page(&daemon, alice, REFERENCES, "russethalyard").await;
    assert_eq!(page["rows"][0]["object"]["source_revision"], 8);
    let row = ("lanternquay", r#"[4,["russethalyard","a \"mapleoar\""]]"#);
    let row = [(row.0.to_owned(), row.1.to_owned())];
    for query in ["russethalyard", "mapleoar", "lanternquay"] {
        assert_eq!(served(&daemon, alice, query).await, row, "{query}");
    }
    for query in ["cobaltmooring", "key revision order fields"] {
        assert_eq!(served(&daemon, alice, query).await, [], "{query}");
    }
    // The key of the hand-in that was overwritten is spent, and that of a retirement answers it behind a later hand-in.
    let again = send(
        &daemon,
        alice,
        "first",
        refer("lanternquay", 3, 7, &earlier),
    )
    .await;
    assert_eq!(state_reason(&again), Some("operation_key_reused"));
    let end = retire("lanternquay", 4, 8);
    assert_eq!(told(&daemon, alice, "end", end.clone()).await, gone(8));
    told(
        &daemon,
        alice,
        "last",
        refer("lanternquay", 4, 9, &["mapleoar"]),
    )
    .await;
    let (reference, receipt) = answered(&daemon, alice, "end", end).await;
    assert_eq!((reference, &receipt["replayed"]), (gone(8), &json!(true)));
    assert_eq!(served(&daemon, alice, "mapleoar").await.len(), 1);
}

/// Each answer of the two operations on one key, in order, with what the operation wrote: a hand-in takes effect above
/// the row's order alone, one sent again is answered as the first, a retirement takes out what was handed in at or below
/// its order at any revision and raises no row's order, and every other answer says what stands. Rejects an order that is
/// compared with the host's revision or not at all, and a retirement that compares the revision or raises the order.
#[tokio::test]
async fn each_operation_is_answered_by_what_stands() {
    let daemon = KernelDaemon::start().await;
    let (root, alice) = (daemon.data_home(), alice(&daemon).await);
    let missing = json!({"outcome": "missing"});
    let quay = |revision, order, field| refer("lanternquay", revision, order, &[field]);
    let steps = [
        (retire("lanternquay", 1, 9), missing.clone(), false),
        (quay(1, 5, "cobalt"), taken(1, 5), true),
        (quay(1, 5, "cobalt"), taken(1, 5), false),
        (quay(1, 5, "amber"), stands(1, 5), false),
        (quay(2, 5, "cobalt"), stands(1, 5), false),
        (quay(2, 4, "cobalt"), stands(1, 5), false),
        (quay(1, 4, "cobalt"), stands(1, 5), false),
        // A reader given back at an unchanged revision.
        (quay(1, 6, "cobalt"), taken(1, 6), true),
        // Below the order, as one that is sent again or lands late is, at the revision that stands and at another.
        (retire("lanternquay", 1, 5), stands(1, 6), false),
        (retire("lanternquay", 2, 5), stands(1, 6), false),
        (retire("lanternquay", 1, 6), gone(6), true),
        (retire("lanternquay", 1, 6), gone(6), false),
        (retire("lanternquay", 1, 5), gone(6), false),
        (retire("lanternquay", 9, 9), gone(6), false),
        (quay(1, 6, "cobalt"), retired(6), false),
        (quay(9, 5, "amber"), retired(6), false),
        (quay(1, 7, "cobalt"), taken(1, 7), true),
        (retire("lanternquay", 2, 7), gone(7), true),
        (quay(1, 8, "cobalt"), taken(1, 8), true),
        (retire("lanternquay", 1, 20), gone(8), true),
        (quay(1, 9, "cobalt"), taken(1, 9), true),
        (retire("lanternquay", 2, 20), gone(9), true),
        (quay(1, 10, "cobalt"), taken(1, 10), true),
        (retire("another", 1, 9), missing, false),
        (refer("another", 0, 0, &[]), taken(0, 0), true),
        (refer("another", 0, 0, &[]), taken(0, 0), false),
    ];
    let events = || count(root, "SELECT COUNT(*) FROM change_event");
    for (step, (operation, expected, writes)) in steps.into_iter().enumerate() {
        let (sent, before) = (operation.to_string(), events());
        let answer = told(&daemon, alice, &format!("step-{step}"), operation).await;
        assert_eq!(
            (answer, events() > before),
            (expected, writes),
            "{step}: {sent}"
        );
    }
    assert_eq!(revisions(root), (7, 2, 2));
    // A long row: each hand-in finds the newest stored revision, and that one alone holds a text. The host's revision falls
    // meanwhile, and the order alone decides.
    for order in 11..=40 {
        let key = format!("long-{order}");
        let answer = told(&daemon, alice, &key, quay(50 - order, order, "cobalt")).await;
        assert_eq!(answer, taken(50 - order, order));
        assert_eq!(revisions(root), (order - 3, 2, 2));
    }
    assert_eq!(
        told(&daemon, alice, "last", quay(2, 39, "cobalt")).await,
        stands(10, 40)
    );
    assert_eq!(
        told(&daemon, alice, "end", retire("lanternquay", 10, 40)).await,
        gone(40)
    );
    assert_eq!(revisions(root), (37, 1, 1));
}

/// Two routes hand one key in at orders 4 and 5 at once, a key with no row and one that stands at order 3. The store's one
/// write lock is held until the first of them waits for it, and for a time behind the second's sending, so what either
/// reads ahead of its transaction is old by its turn. The row ends at order 5 whichever goes first, and the fields of
/// the lower orders stand nowhere. Rejects a read and a write in two transactions.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn of_two_hand_ins_at_once_the_higher_order_stands() {
    let daemon = KernelDaemon::start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    let first = alice(&daemon).await;
    let second = bind_as(&daemon, 9, daemon.project(), "test", SESSION, Some("alice")).await;
    let waits = async |more: usize| {
        let until = store.writer_wait_polls_for_test() + more;
        let deadline = Instant::now() + Duration::from_secs(20);
        while store.writer_wait_polls_for_test() < until {
            assert!(Instant::now() < deadline, "no commit waits for the writer");
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    };
    for round in 0..8 {
        let key = format!("quay-{round}");
        let orders = if round % 2 == 0 { [4, 5] } else { [5, 4] };
        let hand_in = |route, order: i64| {
            let field = ["cobaltmooring", "ambertiller"][usize::from(order == 5)];
            let operation = refer(&key, order, order, &[field]);
            let sent = format!("round-{round}-{order}");
            let daemon = &daemon;
            async move { answered(daemon, route, &sent, operation).await }
        };
        if round >= 4 {
            let standing = refer(&key, 3, 3, &["cobaltmooring"]);
            told(&daemon, first, &format!("round-{round}-3"), standing).await;
            assert_stands(root, &["cobaltmooring"]);
        }
        let writer = rusqlite::Connection::open(root.join(KERNEL_STORE)).unwrap();
        writer.busy_timeout(Duration::from_secs(20)).unwrap();
        writer.execute_batch("BEGIN IMMEDIATE").unwrap();
        let (sent, both) = tokio::sync::oneshot::channel();
        let behind = async {
            both.await.unwrap();
            hand_in(second, orders[1]).await
        };
        let release = async {
            waits(1).await;
            sent.send(()).unwrap();
            waits(40).await;
            writer.execute_batch("ROLLBACK").unwrap();
        };
        let (ahead, behind, ()) = tokio::join!(hand_in(first, orders[0]), behind, release);
        let [four, five] = if orders[0] == 4 {
            [ahead, behind]
        } else {
            [behind, ahead]
        };
        let ((four, at_four), (five, at_five)) = (four, five);
        assert_eq!(five, taken(5, 5), "{key}");
        let at = |receipt: &Value| receipt["commit_seq"].as_i64().unwrap();
        let is_first = at(&at_four) < at(&at_five);
        assert_eq!(
            four,
            if is_first { taken(4, 4) } else { stands(5, 5) },
            "{key}"
        );
        let late = refer(&key, 4, 4, &["cobaltmooring"]);
        let late = told(&daemon, first, &format!("round-{round}-late"), late).await;
        assert_eq!(late, stands(5, 5));
    }
    assert_eq!(served(&daemon, first, "ambertiller").await.len(), 8);
    assert_eq!(places(root, &["cobaltmooring"]), BTreeSet::new());
}

/// A project's delete takes a standing reference and a retired one: no word of either stands, no page serves one, and a
/// hand-in takes effect above the kept order alone, whether an operation or the delete ended the row. Rejects a delete
/// that passes the domain over, and a hand-in that takes an ended row for no row.
#[tokio::test]
async fn a_delete_takes_each_reference_and_leaves_its_order() {
    let daemon = KernelDaemon::start().await;
    let (root, alice) = (daemon.data_home(), alice(&daemon).await);
    let words = ["lanternquay", "cobaltmooring", "russethalyard"];
    told(&daemon, alice, "refer", refer(words[0], 3, 7, &[words[1]])).await;
    told(&daemon, alice, "other", refer(words[2], 1, 2, &[])).await;
    assert_stands(root, &words);
    told(&daemon, alice, "retire", retire("russethalyard", 1, 2)).await;
    assert_stands(root, &words[..2]);
    let deleted = send(&daemon, alice, "delete", delete()).await;
    assert_eq!(erased(&deleted), &done());
    assert_eq!(places(root, &words), BTreeSet::new());
    let again = send(&daemon, alice, "refer", refer(words[0], 3, 7, &[words[1]])).await;
    assert_eq!(state_reason(&again), Some("operation_key_reused"));
    assert_eq!(
        served(&daemon, alice, "cobaltmooring lanternquay").await,
        []
    );
    for (key, order) in [(words[0], 7), ("russethalyard", 2)] {
        let at = |order| refer(key, 3, order, &["mapleoar"]);
        let late = told(&daemon, alice, &format!("late-{order}"), at(order)).await;
        assert_eq!(late, retired(order), "{key}");
        assert_eq!(places(root, &[key]), BTreeSet::new());
        let above = told(&daemon, alice, &format!("above-{order}"), at(order + 1)).await;
        assert_eq!(above, taken(3, order + 1), "{key}");
    }
    assert_eq!(served(&daemon, alice, "mapleoar").await.len(), 2);
}

/// A route of an archived project reads no reference, hands none in, retires none and closes no pass, and the restore gives
/// it back.
#[tokio::test]
async fn a_route_of_an_archived_project_reads_no_reference() {
    let daemon = KernelDaemon::start().await;
    let alice = alice(&daemon).await;
    let operator = bind_as(&daemon, 9, daemon.project(), "cli", SESSION, None).await;
    let set = |archived: bool| json!({"op": "archive_project", "operator_id": OPERATOR, "archived": archived});
    told(
        &daemon,
        alice,
        "refer",
        refer("lanternquay", 3, 7, &["cobaltmooring"]),
    )
    .await;
    let stood = served(&daemon, alice, "cobaltmooring").await;
    assert_eq!(stood.len(), 1);
    told(&daemon, alice, "begin", begin("first")).await;
    send(&daemon, operator, "archive", set(true)).await;
    assert_eq!(served(&daemon, alice, "cobaltmooring").await, []);
    for operation in [
        refer("lanternquay", 4, 8, &[]),
        retire("lanternquay", 3, 7),
        begin("second"),
        close("first", 0),
    ] {
        let refused = send(&daemon, alice, "archived", operation).await;
        assert_eq!(state_reason(&refused), Some("admission_policy"));
    }
    send(&daemon, operator, "restore", set(false)).await;
    assert_eq!(served(&daemon, alice, "cobaltmooring").await, stood);
}

/// No other operation of a caller writes the domain, writes a row under an id of a reference, or changes or erases one:
/// each is refused and writes nothing. Rejects a domain or an id that is left out of the daemon's own.
#[tokio::test]
async fn no_other_operation_of_a_caller_reaches_a_reference() {
    let daemon = KernelDaemon::start().await;
    let alice = alice(&daemon).await;
    told(
        &daemon,
        alice,
        "refer",
        refer("lanternquay", 3, 7, &["cobaltmooring"]),
    )
    .await;
    let row = page(&daemon, alice, REFERENCES, "cobaltmooring").await["rows"][0].take();
    let id = row["object"]["object_id"].as_str().unwrap();
    let decision = kernel(daemon.data_home()).query_row(
        "SELECT decision_id FROM decisions WHERE object_id=?1",
        [id],
        |row| row.get::<_, String>(0),
    );
    let decision = decision.unwrap();
    assert!(
        id.starts_with("hrp_") && decision.starts_with("hrd_"),
        "{row}"
    );
    let next = |id: &str| format!("{}2", id.strip_suffix('1').unwrap());
    let hers = |mut operation: Value, domain: &str| {
        operation["spec"]["principal_only"] = json!(true);
        operation["spec"]["domain_id"] = json!(domain);
        operation
    };
    let mut under_decision = hers(insert("own", "own"), "memory");
    under_decision["spec"]["decision_id"] = json!(next(&decision));
    let tip = daemon.tip();
    for (what, operation) in [
        ("the domain", hers(insert("own", "own"), REFERENCES)),
        ("an observation of the domain", observation(REFERENCES)),
        (
            "the next object id",
            hers(insert(&next(id), "own"), "memory"),
        ),
        ("the next decision id", under_decision),
        (
            "a correction",
            hers(supersede(id, "own", 8, "own"), REFERENCES),
        ),
        // At 8 the Kernel would refuse the other domain by itself.
        (
            "a memory in its place",
            hers(supersede(id, "own", 7, "own"), "memory"),
        ),
        ("a retirement", retire_decision(id)),
        (
            "a mark",
            json!({"op": "disposition", "object_id": id, "event": "quarantine"}),
        ),
        ("an erase", erase(id)),
    ] {
        assert_eq!(
            send(&daemon, alice, what, operation).await,
            invalid(),
            "{what}"
        );
    }
    assert_eq!(daemon.tip(), tip);
    assert_eq!(served(&daemon, alice, "cobaltmooring").await.len(), 1);
}

/// A route of another principal and one of none read no reference, on a matching page or a plain one. The other hands the
/// same key in for itself, at an order of its own; the operations are refused on the route of none. Rejects ids that are
/// made without the principal, and a row under the project's scope.
#[tokio::test]
async fn a_reference_is_its_principals_own() {
    let daemon = KernelDaemon::start().await;
    let alice = alice(&daemon).await;
    let bob = bind_as(&daemon, 9, daemon.project(), "test", SESSION, Some("bob")).await;
    let none = bind_as(&daemon, 10, daemon.project(), "test", SESSION, None).await;
    let quay = |order| refer("lanternquay", 3, order, &["cobaltmooring"]);
    told(&daemon, alice, "refer", quay(7)).await;
    let plain = read_request(daemon.project(), SESSION, "explicit_search", None);
    assert_eq!(
        object_ids(&daemon.call_on(alice, plain.clone()).await).len(),
        1
    );
    for route in [bob, none] {
        assert_eq!(
            served(&daemon, route, "cobaltmooring lanternquay").await,
            []
        );
        assert_eq!(
            object_ids(&daemon.call_on(route, plain.clone()).await),
            [""; 0]
        );
    }
    let tip = daemon.tip();
    for operation in [quay(8), retire("lanternquay", 3, 7), begin("k")] {
        assert_eq!(send(&daemon, none, "none", operation).await, invalid());
    }
    assert_eq!(daemon.tip(), tip);
    let missing = told(&daemon, bob, "bob-retire", retire("lanternquay", 3, 7)).await;
    assert_eq!(missing, json!({"outcome": "missing"}));
    assert_eq!(told(&daemon, bob, "bob", quay(1)).await, taken(3, 1));
    assert_eq!(
        told(&daemon, bob, "bob-end", retire("lanternquay", 3, 1)).await,
        gone(1)
    );
    assert_eq!(served(&daemon, alice, "cobaltmooring").await.len(), 1);
}

/// A key or a field in which the store's scan finds a secret is refused, since a page would serve the mask in its place:
/// also where the escapes of the stored form hide it, and where that form joins it from two fields. Nothing is written.
/// The secret is made up and put together here. Rejects a scan of the fields alone or of the stored form alone.
#[tokio::test]
async fn a_reference_that_the_store_would_mask_is_refused() {
    let daemon = KernelDaemon::start().await;
    let (root, alice) = (daemon.data_home(), alice(&daemon).await);
    let secret = ["lantern", "!kq7-9"].concat();
    let shown = format!("GPG_PASSPHRASE={secret}");
    let escaped = json!({"password": secret}).to_string();
    let halves = ["GPG_PASSPHRASE=", &secret, "cobaltmooring"];
    let tip = daemon.tip();
    for (what, operation) in [
        ("two fields", refer("lanternquay", 3, 7, &halves)),
        (
            "an escape",
            refer("lanternquay", 3, 7, &[&escaped, "cobaltmooring"]),
        ),
        ("a key", refer(&shown, 3, 7, &["cobaltmooring"])),
        (
            "a field",
            refer("lanternquay", 3, 7, &["cobaltmooring", &shown]),
        ),
    ] {
        assert_eq!(
            send(&daemon, alice, what, operation).await,
            invalid(),
            "{what}"
        );
    }
    assert_eq!(daemon.tip(), tip);
    // What an earlier build kept under such a key can still be retired.
    let unknown = told(&daemon, alice, "retire", retire(&shown, 3, 7)).await;
    assert_eq!(unknown, json!({"outcome": "missing"}));
    let refused = places(root, &[&secret, "cobaltmooring"]);
    assert_eq!(refused, BTreeSet::new());
    let clean = refer("lanternquay", 3, 7, &["GPG_PASSPHRASE", "cobaltmooring"]);
    assert_eq!(told(&daemon, alice, "clean", clean).await, taken(3, 7));
    assert_stands(root, &["cobaltmooring"]);
}

/// Each member is taken up to its bound and refused past it, and an operation stands alone in its commit and in no
/// preview. The refusals come ahead of the receipt: each is given under a key that a commit has spent.
#[tokio::test]
async fn an_operation_out_of_its_bounds_or_beside_another_is_refused() {
    const MOST: i64 = (1 << 53) - 1;
    let daemon = KernelDaemon::start().await;
    let alice = alice(&daemon).await;
    let (long, half) = ("k".repeat(512), "f".repeat(256));
    let widest = refer(&long, MOST, MOST, &[&half, &half]);
    assert_eq!(
        told(&daemon, alice, "spent", widest).await,
        taken(MOST, MOST)
    );
    let sixteen = refer("k", 0, 0, &["f"; 16]);
    assert_eq!(
        told(&daemon, alice, "sixteen", sixteen.clone()).await,
        taken(0, 0)
    );
    for name in ["n", &long[..128]] {
        let key = |what: &str| format!("{what}-{}", name.len());
        let begun = told(&daemon, alice, &key("begin"), begin(name)).await;
        assert_eq!(begun, json!({"outcome": "begun"}));
        let named = named_by(name, sixteen.clone());
        assert_eq!(told(&daemon, alice, &key("name"), named).await, taken(0, 0));
        let most = told(&daemon, alice, &key("close"), close(name, MOST)).await;
        assert_eq!(most, json!({"outcome": "miscounted", "named": 1}));
    }
    let tip = daemon.tip();
    let (fits, past) = (refer("k", 1, 1, &[]), format!("{long}k"));
    // 257 characters of two bytes each.
    let wide = "\u{e9}".repeat(257);
    for operations in [
        vec![refer("", 1, 1, &[])],
        vec![refer(&past, 1, 1, &[])],
        vec![refer("k", -1, 1, &[])],
        vec![refer("k", MOST + 1, 1, &[])],
        vec![refer("k", 1, -1, &[])],
        vec![refer("k", 1, MOST + 1, &[])],
        vec![refer("k", 1, 1, &[""; 17])],
        vec![refer("k", 1, 1, &[&half, &half, "f"])],
        vec![refer(&wide, 1, 1, &[])],
        vec![refer("k", 1, 1, &[&wide])],
        vec![retire(&wide, 0, 0)],
        vec![retire("", 0, 0)],
        vec![retire(&past, 0, 0)],
        vec![retire("k", -1, 0)],
        vec![retire("k", MOST + 1, 0)],
        vec![retire("k", 0, -1)],
        vec![retire("k", 0, MOST + 1)],
        vec![named_by("", fits.clone())],
        vec![named_by(&long[..129], fits.clone())],
        vec![begin("")],
        vec![begin(&long[..129])],
        vec![close("k", -1)],
        vec![close("k", MOST + 1)],
        vec![begin("k"), fits.clone()],
        vec![fits.clone(), fits.clone()],
        vec![retire("k", 0, 0), insert("own", "own")],
        vec![insert("own", "own"), fits.clone()],
        vec![insert("own", "own"), retire("k", 0, 0)],
    ] {
        let request = commit_request(daemon.project(), "spent", "spent", operations.clone());
        let answer = daemon.call_on(alice, request).await;
        assert_eq!(answer, invalid(), "{operations:?}");
    }
    for operation in [fits, retire("k", 0, 0), begin("k")] {
        let mut preview = commit_request(daemon.project(), "spent", "spent", vec![operation]);
        preview["preview"] = json!(true);
        assert_eq!(daemon.call_on(alice, preview).await, invalid());
    }
    assert_eq!(daemon.tip(), tip);
    let end = told(&daemon, alice, "end", retire(&long, MOST, MOST)).await;
    assert_eq!(end, gone(MOST));
}

/// A checkpoint that fails changes no answer: the earlier text then stands, here in the log alone, until the store's next
/// truncating checkpoint, which is owed and which its maintenance runs. A repeat under the commit's key is
/// answered from its receipt and runs none, and one under the key of a hand-in that was overwritten since is refused.
#[tokio::test]
async fn a_checkpoint_that_fails_leaves_the_text_in_the_log_and_the_answer_as_it_is() {
    let daemon = KernelDaemon::start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    let alice = alice(&daemon).await;
    let words = ["lanternquay", "cobaltmooring"];
    let first = refer(words[0], 3, 7, &[words[1]]);
    let checkpoints = count_checkpoints(&daemon, true);
    told(&daemon, alice, "refer", first.clone()).await;
    // The receipt alone answers so for a key with no row.
    for operation in [retire(words[0], 3, 7), retire("another", 9, 7)] {
        assert_eq!(told(&daemon, alice, "retire", operation).await, gone(7));
        assert_eq!(checkpoints.load(SeqCst), 1);
    }
    let left = words.map(|word| (KERNEL_LOG.to_owned(), word.to_owned()));
    assert_eq!(places(root, &words), BTreeSet::from(left));
    store.on_storage_step_for_test(ArtifactStorageStep::LogTruncate, || None);
    pay(&store, 0);
    assert_eq!(places(root, &words), BTreeSet::new());
    let again = send(&daemon, alice, "refer", first).await;
    assert_eq!(state_reason(&again), Some("operation_key_reused"));
}

/// A deadline that passes behind the commit does not take the checkpoint, since it bounds the commit's admission alone and
/// no repeat would run the checkpoint. The step ahead of it waits here until just behind the request's deadline, which
/// stands midway in the checkpoint's own five seconds, so that a slow host fails neither the commit nor the checkpoint.
#[tokio::test]
async fn a_deadline_that_passes_behind_the_commit_leaves_no_word() {
    let daemon = KernelDaemon::start().await;
    let (root, alice) = (daemon.data_home(), alice(&daemon).await);
    let words = ["lanternquay", "cobaltmooring"];
    told(&daemon, alice, "refer", refer(words[0], 3, 7, &[words[1]])).await;
    assert_stands(root, &words);
    let passed = Instant::now() + Duration::from_millis(2_600);
    let step = ArtifactStorageStep::LogTruncate;
    daemon.store().on_storage_step_for_test(step, move || {
        std::thread::sleep(passed.saturating_duration_since(Instant::now()));
        None
    });
    let operation = vec![retire(words[0], 3, 7)];
    let mut request = commit_request(daemon.project(), "retire", "retire", operation);
    request["deadline_ms"] = json!(2_500);
    let answer = daemon.call_on(alice, request).await;
    assert!(Instant::now() > passed, "no checkpoint ran");
    assert_eq!(answer["reference"], gone(7), "{answer}");
    assert_eq!(places(root, &words), BTreeSet::new());
}

/// A commit that stands can answer an error, here as the record of the commits that were answered refuses a write. The
/// checkpoint has run behind it all the same, since a repeat is answered from the receipt and runs none.
#[tokio::test]
async fn a_commit_that_stands_behind_an_error_leaves_no_word() {
    let daemon = KernelDaemon::start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    let alice = alice(&daemon).await;
    let words = ["lanternquay", "cobaltmooring"];
    told(&daemon, alice, "refer", refer(words[0], 3, 7, &[words[1]])).await;
    assert_stands(root, &words);
    store.fail_commit_record_writes_for_test(true);
    let answer = send(&daemon, alice, "retire", retire(words[0], 3, 7)).await;
    assert_eq!(state_kind(&answer), "unavailable", "{answer}");
    assert_eq!(places(root, &words), BTreeSet::new());
    store.fail_commit_record_writes_for_test(false);
    let (checkpoints, tip) = (count_checkpoints(&daemon, false), daemon.tip());
    let again = answered(&daemon, alice, "retire", retire(words[0], 3, 7)).await;
    assert_eq!(
        again,
        (gone(7), json!({"commit_seq": tip, "replayed": true}))
    );
    assert_eq!((daemon.tip(), checkpoints.load(SeqCst)), (tip, 0));
}

/// A build that knows no reference can retire one with its text, since the store's schema is the same: a retirement and a
/// newer hand-in on this build overwrite it then. The retirement is written past the daemon here.
#[tokio::test]
async fn a_text_that_another_build_left_in_a_retired_row_goes() {
    let daemon = KernelDaemon::start().await;
    let (root, alice) = (daemon.data_home(), alice(&daemon).await);
    let rows = [
        ("lanternquay", "cobaltmooring"),
        ("russethalyard", "mapleoar"),
    ];
    for (row, (key, field)) in rows.into_iter().enumerate() {
        told(
            &daemon,
            alice,
            &format!("first-{row}"),
            refer(key, 3, 7, &[field]),
        )
        .await;
        let served = page(&daemon, alice, REFERENCES, field).await["rows"][0].take();
        let id = served["object"]["object_id"].as_str().unwrap();
        let left = daemon
            .store()
            .commit(intent(&format!("past-{row}")), |envelope| {
                envelope.retire_decision(id)?;
                Ok(String::new())
            });
        left.unwrap();
        assert_stands(root, &[key, field]);
    }
    let checkpoints = count_checkpoints(&daemon, false);
    assert_eq!(
        told(&daemon, alice, "retire", retire("lanternquay", 3, 7)).await,
        gone(7)
    );
    let newer = refer("russethalyard", 3, 8, &["ambertiller"]);
    assert_eq!(told(&daemon, alice, "newer", newer).await, taken(3, 8));
    let left = places(root, &["lanternquay", "cobaltmooring", "mapleoar"]);
    assert_eq!((left, checkpoints.load(SeqCst)), (BTreeSet::new(), 2));
    assert_eq!(served(&daemon, alice, "ambertiller").await.len(), 1);
}

/// One principal's references in two projects are two rows under one key.
#[tokio::test]
async fn a_reference_is_its_projects_own() {
    let daemon = KernelDaemon::start().await;
    let alice = alice(&daemon).await;
    let elsewhere = tempfile::tempdir().unwrap();
    let elsewhere = std::fs::canonicalize(elsewhere.path()).unwrap();
    let there = bind_as(&daemon, 9, &elsewhere, "test", SESSION, Some("alice")).await;
    let quay = |order| refer("lanternquay", 3, order, &["cobaltmooring"]);
    told(&daemon, alice, "refer", quay(7)).await;
    for (key, operation, expected) in [
        (
            "retire",
            retire("lanternquay", 3, 7),
            json!({"outcome": "missing"}),
        ),
        ("refer", quay(1), taken(3, 1)),
        ("end", retire("lanternquay", 3, 1), gone(1)),
    ] {
        let request = commit_request(&elsewhere, key, key, vec![operation]);
        let answer = daemon.call_on(there, request).await;
        assert_eq!(answer["reference"], expected, "{key}: {answer}");
    }
    assert_eq!(served(&daemon, alice, "cobaltmooring").await.len(), 1);
}

/// A member that an operation does not take, a missing one, one of another type and an integer outside the signed 64-bit
/// range are refused as a body that does not parse, with nothing written.
#[tokio::test]
async fn an_operation_of_another_shape_does_not_parse() {
    let daemon = KernelDaemon::start().await;
    let alice = alice(&daemon).await;
    let whole = refer("lanternquay", 3, 8, &["cobaltmooring"]);
    let with = |operation: &Value, member: &str, value: Value| {
        let mut operation = operation.clone();
        operation[member] = value;
        operation
    };
    let mut fewer = whole.clone();
    fewer.as_object_mut().unwrap().remove("fields");
    let end = retire("lanternquay", 3, 8);
    let mut unordered = end.clone();
    unordered.as_object_mut().unwrap().remove("order");
    let tip = daemon.tip();
    for (what, operation) in [
        ("a further member", with(&whole, "label", json!(8))),
        ("a retirement with no order", unordered),
        ("a label of a retirement", with(&end, "label", json!(8))),
        ("no fields", fewer),
        ("a string", with(&whole, "order", json!("8"))),
        ("2^63", with(&whole, "order", json!(1_u64 << 63))),
        ("a pass of null", with(&whole, "pass", json!(null))),
        (
            "a count of null",
            with(&begin("first"), "count", json!(null)),
        ),
    ] {
        let request = commit_request(daemon.project(), what, what, vec![operation]);
        let PreparedOutcome::Error { code, .. } = daemon.outcome_on(alice, request).await else {
            panic!("{what} is taken");
        };
        assert_eq!(code, "invalid_params", "{what}");
    }
    assert_eq!(daemon.tip(), tip);
}

/// A live row names its principal twice. Behind a newer hand-in a plain page at the first snapshot serves that revision
/// with the marker, an empty rationale and neither name, and a matching page there finds no row by the old field.
#[tokio::test]
async fn an_earlier_snapshot_serves_no_text_of_an_overwritten_reference() {
    let daemon = KernelDaemon::start().await;
    let alice = alice(&daemon).await;
    told(
        &daemon,
        alice,
        "first",
        refer("lanternquay", 3, 7, &["cobaltmooring"]),
    )
    .await;
    let first = daemon.tip();
    let plain = read_request(daemon.project(), SESSION, "explicit_search", Some(first));
    let mut matching = plain.clone();
    matching["matching"] = json!("cobaltmooring");
    matching["decisions_of"] = json!(REFERENCES);
    let read = async |request: &Value| {
        let mut answer = daemon.call_on(alice, request.clone()).await;
        assert_eq!(state_kind(&answer), "available", "{answer}");
        let rows = answer["rows"].as_array_mut().unwrap().iter_mut();
        let payloads = rows.map(|row| row["decision"]["payload"].take());
        payloads.collect::<Vec<_>>()
    };
    let live = json!({
        "summary": "lanternquay", "rationale": r#"[3,["cobaltmooring"]]"#, "author": "alice", "applies_to": "alice",
    });
    assert_eq!(read(&plain).await, std::slice::from_ref(&live));
    assert_eq!(read(&matching).await, [live]);
    told(
        &daemon,
        alice,
        "newer",
        refer("lanternquay", 4, 8, &["ambertiller"]),
    )
    .await;
    assert_eq!(read(&plain).await, [marker()]);
    assert_eq!(read(&matching).await, [] as [Value; 0]);
}

/// Where memory is off a plugin's route refuses both operations as it does every write, and a `cli` route takes both.
/// Neither is served a row but on the list that a user asks for.
#[tokio::test]
async fn where_memory_is_off_a_cli_route_alone_takes_the_operations() {
    let off = json!({"memory": {"enabled": false}});
    let daemon = KernelDaemon::start_with_project_config(Some(off)).await;
    let route = async |channel, harness| {
        bind_as(
            &daemon,
            channel,
            daemon.project(),
            harness,
            SESSION,
            Some("alice"),
        )
        .await
    };
    let (plugin, cli) = (route(8, "pi").await, route(9, "cli").await);
    let first = refer("lanternquay", 3, 7, &["cobaltmooring"]);
    assert_eq!(
        told(&daemon, cli, "refer", first.clone()).await,
        taken(3, 7)
    );
    let tip = daemon.tip();
    for operation in [
        first,
        refer("lanternquay", 4, 8, &[]),
        retire("lanternquay", 3, 7),
        begin("first"),
    ] {
        let refused = send(&daemon, plugin, "plugin", operation).await;
        assert_eq!(state_reason(&refused), Some("admission_policy"));
    }
    assert_eq!(daemon.tip(), tip);
    let mut listed = read_request(daemon.project(), SESSION, "explicit_search", None);
    listed["matching"] = json!("cobaltmooring");
    listed["decisions_of"] = json!(REFERENCES);
    listed["user_list"] = json!(true);
    for route in [plugin, cli] {
        let unread = page(&daemon, route, REFERENCES, "cobaltmooring").await;
        let of = |member: &str| unread[member].clone();
        assert_eq!(
            [of("rows"), of("tip"), of("known_as_of")],
            [json!([]), json!(0), json!(0)]
        );
        let answer = daemon.call_on(route, listed.clone()).await;
        assert_eq!(object_ids(&answer).len(), 1, "{answer}");
    }
    assert_eq!(
        told(&daemon, cli, "retire", retire("lanternquay", 3, 7)).await,
        gone(7)
    );
}

/// Moves the one decision that the store holds into its file, and answers a reader that stands on that snapshot.
fn reader_of_the_stores_file(daemon: &KernelDaemon) -> rusqlite::Connection {
    let soon = Instant::now() + Duration::from_secs(20);
    assert_eq!(daemon.store().checkpoint_truncate(soon), Ok(true));
    let reader = kernel(daemon.data_home());
    reader.execute_batch("BEGIN").unwrap();
    let held = reader.query_row("SELECT COUNT(*) FROM decisions", [], |row| {
        row.get::<_, i64>(0)
    });
    assert_eq!(held, Ok(1));
    reader
}

/// A hand-in that an earlier checkpoint moved into the store's file, and `operation` sent while a reader stands on that
/// snapshot: it is answered `answer` all the same, its checkpoint is held back, and the hand-in's field stands in the
/// store's file. Answers the reader and the route that sent both.
async fn overwritten_under_a_reader(
    daemon: &KernelDaemon,
    operation: Value,
    answer: Value,
) -> (rusqlite::Connection, RouteHandle) {
    let (root, alice) = (daemon.data_home(), alice(daemon).await);
    let first = refer("lanternquay", 3, 7, &["cobaltmooring"]);
    told(daemon, alice, "refer", first).await;
    let reader = reader_of_the_stores_file(daemon);
    assert_eq!(told(daemon, alice, "over", operation).await, answer);
    let left = (KERNEL_STORE.to_owned(), "cobaltmooring".to_owned());
    assert_eq!(places(root, &["cobaltmooring"]), BTreeSet::from([left]));
    (reader, alice)
}

/// A reader that stands on the hand-in's snapshot holds the checkpoint back, and the retirement is answered all the same.
/// An earlier checkpoint had moved the hand-in into the store's file, so its words stand there. The truncation is owed
/// (issue #2443): the maintenance behind the reader's end pays it, and no file under the data root holds the
/// retired reference's key or field then. The row is as the retirement left it: its kept order refuses a late hand-in.
/// Rejects a store that keeps the words until another overwrite or an erase comes.
#[tokio::test]
async fn a_maintenance_pass_behind_the_reader_leaves_no_word_of_a_retired_reference() {
    let daemon = KernelDaemon::start().await;
    let (root, words) = (daemon.data_home(), ["lanternquay", "cobaltmooring"]);
    let retirement = retire(words[0], 3, 7);
    let (reader, alice) = overwritten_under_a_reader(&daemon, retirement, gone(7)).await;
    let left = words.map(|word| (KERNEL_STORE.to_owned(), word.to_owned()));
    assert_eq!(places(root, &words), BTreeSet::from(left));
    drop(reader);
    pay(&daemon.store(), 0);
    assert_eq!(places(root, &words), BTreeSet::new());
    let late = refer(words[0], 3, 7, &["cobaltmooring"]);
    assert_eq!(told(&daemon, alice, "late", late).await, retired(7));
}

/// The same for a second hand-in: the pass leaves no word of the field that it overwrote, and a page serves the new
/// revision and field alone.
#[tokio::test]
async fn a_maintenance_pass_behind_the_reader_leaves_no_word_of_an_overwritten_field() {
    let daemon = KernelDaemon::start().await;
    let newer = refer("lanternquay", 4, 8, &["ambertiller"]);
    let (reader, alice) = overwritten_under_a_reader(&daemon, newer, taken(4, 8)).await;
    drop(reader);
    pay(&daemon.store(), 0);
    assert_eq!(
        places(daemon.data_home(), &["cobaltmooring"]),
        BTreeSet::new()
    );
    let row = (
        "lanternquay".to_owned(),
        r#"[4,["ambertiller"]]"#.to_owned(),
    );
    assert_eq!(served(&daemon, alice, "ambertiller").await, [row]);
    assert_eq!(served(&daemon, alice, "cobaltmooring").await, []);
}

/// Writes `first`, whose texts are `lanternquay` and `cobaltmooring`, and sends `overwrite`, an operator's, while a reader
/// holds the log: the answer is `pending`, and the words stand in the store's file. The maintenance behind the reader's
/// end leaves neither of them under the data root, with no repeat of the command. Rejects a command that marks nothing.
async fn a_pass_takes_what_the_reader_held_back(first: Value, overwrite: Value) {
    let daemon = KernelDaemon::start().await;
    let (root, store, alice) = (daemon.data_home(), daemon.store(), alice(&daemon).await);
    let words = ["lanternquay", "cobaltmooring"];
    pay(&store, 0);
    let written = send(&daemon, alice, "first", first).await;
    assert_eq!(state_kind(&written), "available", "{written}");
    let reader = reader_of_the_stores_file(&daemon);
    let held_back = send(&daemon, alice, "over", overwrite).await;
    assert_eq!(erased(&held_back), &pending("write_ahead_log"));
    let left = words.map(|word| (KERNEL_STORE.to_owned(), word.to_owned()));
    assert_eq!(places(root, &words), BTreeSet::from(left));
    drop(reader);
    pay(&store, 0);
    assert_eq!(places(root, &words), BTreeSet::new());
}

#[tokio::test]
async fn a_maintenance_pass_behind_the_reader_leaves_no_word_of_a_deleted_project() {
    let first = refer("lanternquay", 3, 7, &["cobaltmooring"]);
    a_pass_takes_what_the_reader_held_back(first, delete()).await;
}

/// A memory whose two texts are `lanternquay` and `cobaltmooring`.
fn memory() -> Value {
    json!({"op": "insert_decision", "spec": spec("note", 1, "lanternquay", "cobaltmooring")})
}

#[tokio::test]
async fn a_maintenance_pass_behind_the_reader_leaves_no_word_of_an_erased_memory() {
    a_pass_takes_what_the_reader_held_back(memory(), erase("note")).await;
}

/// Whether the Memory Store owes a truncation of its log. This leaves no time to try one. A pass of the daemon's own can
/// pay ahead of the look, unless a reader holds the log.
pub fn memory_store_owes(daemon: &KernelDaemon) -> bool {
    let memory = daemon.memory_store().unwrap();
    !matches!(memory.truncate_cleared_captures(Duration::ZERO), Ok(false))
}

/// An erase that stands can end ahead of its own checkpoint. Here the record of the answered commits refuses a write, or
/// the record cannot be read behind the commit: the store's readers are held from the commit's wait for the writer on,
/// until the settlement has waited in vain. The answer is `unavailable`, the words stand, and the maintenance takes them
/// with no repeat. The Memory Store owes a truncation of its log too. Rejects a mark that the settlement sets, and one
/// behind a commit that answered alone.
#[tokio::test]
async fn a_maintenance_pass_leaves_no_word_of_an_erase_that_ended_ahead_of_its_checkpoint() {
    for (is_settling, reason) in [(false, "store_unavailable"), (true, "store_busy")] {
        let daemon = KernelDaemon::start().await;
        let (root, store, alice) = (daemon.data_home(), daemon.store(), alice(&daemon).await);
        let words = ["lanternquay", "cobaltmooring"];
        pay(&store, 0);
        send(&daemon, alice, "first", memory()).await;
        assert!(!memory_store_owes(&daemon));
        let reader = rusqlite::Connection::open(root.join(MEMORY_STORE)).unwrap();
        let snapshot = "BEGIN; SELECT COUNT(*) FROM cache_state";
        reader.execute_batch(snapshot).unwrap();
        let (hold, ended) = std::sync::mpsc::channel::<()>();
        let holder = is_settling.then(|| {
            let writer = rusqlite::Connection::open(root.join(KERNEL_STORE)).unwrap();
            writer.execute_batch("BEGIN IMMEDIATE").unwrap();
            let (store, ahead) = (daemon.store(), store.writer_wait_polls_for_test());
            std::thread::spawn(move || {
                let deadline = Instant::now() + Duration::from_secs(20);
                while store.writer_wait_polls_for_test() == ahead {
                    assert!(Instant::now() < deadline, "no commit waits for the writer");
                    std::thread::sleep(Duration::from_millis(1));
                }
                store.with_readers_held_for_test(|| {
                    writer.execute_batch("ROLLBACK").unwrap();
                    let _ = ended.recv();
                });
            })
        });
        store.fail_commit_record_writes_for_test(!is_settling);
        let answer = send(&daemon, alice, "erase", erase("note")).await;
        store.fail_commit_record_writes_for_test(false);
        drop(hold);
        if let Some(holder) = holder {
            holder.join().unwrap();
        }
        let unavailable = json!({"state": {"kind": "unavailable", "reason": reason}});
        assert_eq!((answer, payload(root, "note")), (unavailable, marker()));
        assert_stands(root, &words);
        pay(&store, 0);
        assert_eq!(places(root, &words), BTreeSet::new(), "{reason}");
        assert!(memory_store_owes(&daemon), "{reason}");
    }
}

/// A delete that finds nothing to overwrite owes nothing, also where its own checkpoint fails. Rejects a mark at each
/// delete.
#[tokio::test]
async fn a_delete_that_overwrites_nothing_owes_no_truncation() {
    let daemon = KernelDaemon::start().await;
    let (store, alice) = (daemon.store(), alice(&daemon).await);
    pay(&store, 0);
    count_tries(&daemon, true);
    let deleted = send(&daemon, alice, "delete", delete()).await;
    assert_eq!(erased(&deleted), &pending("write_ahead_log"));
    assert!(!store.owes_log_truncation());
}

/// A pass whose truncation a reader holds back, and one whose checkpoint cannot run, fail nothing. Either leaves the
/// truncation owed, and the next pass pays it. Rejects a try whose failure fails the pass, and a try that clears what it
/// did not pay. How long the try waits for the reader, the Kernel's own test holds.
#[tokio::test]
async fn a_pass_that_cannot_truncate_fails_nothing_and_leaves_the_truncation_owed() {
    let daemon = KernelDaemon::start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    let retirement = retire("lanternquay", 3, 7);
    let (reader, _) = overwritten_under_a_reader(&daemon, retirement, gone(7)).await;
    let held_back = count_tries(&daemon, false);
    store.run_staging_maintenance(0).unwrap();
    drop(reader);
    let refused = count_tries(&daemon, true);
    store.run_staging_maintenance(0).unwrap();
    assert_stands(root, &["cobaltmooring"]);
    let paid = count_tries(&daemon, false);
    pay(&store, 0);
    let tries = [&held_back, &refused, &paid].map(|tries| tries.load(SeqCst));
    assert_eq!((tries[0], tries[1], tries[2] > 0), (1, 1, true));
    assert_eq!(places(root, &["cobaltmooring"]), BTreeSet::new());
}

/// An object that no row names, old enough at `past_grace` of the test below for the walk to reclaim it.
fn orphan(daemon: &KernelDaemon, bytes: &str) {
    let object = super::claims::object(daemon, bytes);
    let shard = object.parent().unwrap();
    std::fs::create_dir_all(shard).unwrap();
    std::fs::set_permissions(shard, std::fs::Permissions::from_mode(0o700)).unwrap();
    std::fs::write(&object, bytes).unwrap();
}

/// By the rule of the owed truncation (`run_staging_maintenance` of the Kernel), a pass whose walk of the artifacts
/// failed runs no checkpoint, and neither does one whose walk counted a candidate that failed: the truncation stays
/// owed, and the pass whose walk answers pays it. The walk fails here as it reclaims an object that no row names, and
/// the candidate at its unlink. Rejects a try that runs whatever the walk answered or counted, and a failure that
/// takes the truncation for paid.
#[tokio::test]
async fn a_pass_whose_artifact_walk_fails_leaves_the_truncation_owed() {
    let daemon = KernelDaemon::start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    let retirement = retire("lanternquay", 3, 7);
    drop(
        overwritten_under_a_reader(&daemon, retirement, gone(7))
            .await
            .0,
    );
    orphan(&daemon, "an object that no row names");
    let (tries, past_grace) = (count_tries(&daemon, false), now_ms() + 2 * 60 * 60 * 1_000);
    let fault = ArtifactGcFault::AfterReclaiming;
    let stopped = store.run_staging_maintenance_with_fault_for_test(past_grace, fault);
    assert_eq!(stopped.unwrap_err(), kernel::KernelError::Fault);
    let fault = ArtifactGcFault::Unlink;
    let counted = store.run_staging_maintenance_with_fault_for_test(past_grace, fault);
    let failed = counted.unwrap().artifact_gc.failed_candidates;
    assert_eq!((failed, tries.load(SeqCst)), (1, 0));
    assert_stands(root, &["cobaltmooring"]);
    pay(&store, past_grace);
    let words = ["lanternquay", "cobaltmooring"];
    assert_eq!(
        (tries.load(SeqCst) > 0, places(root, &words)),
        (true, BTreeSet::new())
    );
}

/// A store owes a truncation from its open on, since the build before it can have ended with one unpaid. Here the reader
/// outlives the first daemon, whose close then leaves the log and the store's file as they are, and the next daemon's
/// passes pay.
#[tokio::test]
async fn a_store_that_opens_behind_an_unpaid_truncation_pays_it() {
    let daemon = KernelDaemon::start().await;
    let retirement = retire("lanternquay", 3, 7);
    let (reader, _) = overwritten_under_a_reader(&daemon, retirement, gone(7)).await;
    let data = daemon.shutdown_keeping_data().await;
    drop(reader);
    let daemon = KernelDaemon::start_in(data, None).await;
    let (root, words) = (daemon.data_home(), ["lanternquay", "cobaltmooring"]);
    assert_stands(root, &words);
    pay(&daemon.store(), 0);
    assert_eq!(places(root, &words), BTreeSet::new());
}

/// Where nothing is owed a pass runs no checkpoint: the store's maintenance pays what it owes from its open on, a hand-in
/// that overwrote nothing owes none, and a request whose own checkpoint emptied the log leaves nothing owed, an erase and a
/// delete that are `done` among them, in the Memory Store neither, and nothing is owed there behind an archive. Rejects a
/// pass that runs a checkpoint each time, a mark at every commit, and a debt that the request's own checkpoint does not
/// clear. A mark at an archive it rejects only where no pass of the daemon's own paid it ahead of the look.
#[tokio::test]
async fn a_pass_that_owes_no_truncation_runs_no_checkpoint() {
    let daemon = KernelDaemon::start().await;
    let (store, alice) = (daemon.store(), alice(&daemon).await);
    pay(&store, 0);
    let checkpoints = count_tries(&daemon, false);
    store.run_staging_maintenance(0).unwrap();
    assert_eq!(checkpoints.load(SeqCst), 0);
    let first = refer("lanternquay", 3, 7, &["cobaltmooring"]);
    told(&daemon, alice, "refer", first).await;
    store.run_staging_maintenance(0).unwrap();
    assert_eq!(checkpoints.load(SeqCst), 0, "nothing was overwritten");
    told(&daemon, alice, "retire", retire("lanternquay", 3, 7)).await;
    assert_eq!(checkpoints.load(SeqCst), 1, "the request's own");
    store.run_staging_maintenance(0).unwrap();
    assert_eq!(checkpoints.load(SeqCst), 1);
    for id in ["note", "other"] {
        send(&daemon, alice, id, insert(id, id)).await;
    }
    for (key, operation) in [("erase", erase("note")), ("delete", delete())] {
        let answer = send(&daemon, alice, key, operation).await;
        assert_eq!(erased(&answer), &done());
        assert!(!store.owes_log_truncation(), "{key}");
        assert!(!memory_store_owes(&daemon), "{key}");
    }
    let archive = json!({"op": "archive_project", "operator_id": OPERATOR, "archived": true});
    let archived = send(&daemon, alice, "archive", archive).await;
    assert_eq!(state_kind(&archived), "available", "{archived}");
    assert!(!memory_store_owes(&daemon));
}

/// A principal's name in which the store's scan finds a secret is refused as an author, so a hand-in on its route is
/// refused and writes nothing. The secret is made up and put together here.
#[tokio::test]
async fn a_principal_whose_name_holds_a_secret_hands_nothing_in() {
    let daemon = KernelDaemon::start().await;
    let name = ["alice GPG_PASSPHRASE=lantern", "!kq7-9"].concat();
    let route = bind_as(&daemon, 8, daemon.project(), "test", SESSION, Some(&name)).await;
    let tip = daemon.tip();
    let first = refer("lanternquay", 3, 7, &["cobaltmooring"]);
    assert_eq!(send(&daemon, route, "refer", first).await, invalid());
    assert_eq!(daemon.tip(), tip);
}

/// The object id of the first stored revision under `key` for alice, by Section 7.2's digest of her name and
/// `sha256sum`'s of the two parts, each behind its length.
fn first_id(daemon: &KernelDaemon, key: &str) -> String {
    format!("hrp_{}_1", digest_of(daemon, &[key]))
}

/// SHA-256 over Alice's reader key and `parts`, each behind its length.
fn digest_of(daemon: &KernelDaemon, parts: &[&str]) -> String {
    use sha2::Digest as _;
    const ALICE: &str =
        "principal:87e9eb5ef64cbb861e3b6fdc4ccbc203a68960f1c4335dc2bbbed534c7a63fc5";
    let mut digest = sha2::Sha256::new();
    let reader = format!("{}:{ALICE}", daemon.project_digest());
    for part in [&[&*reader], parts].concat() {
        digest.update((part.len() as u64).to_le_bytes());
        digest.update(part);
    }
    format!("{:x}", digest.finalize())
}

/// A row that a caller of an earlier build stored under a derived id is no reference: both operations are refused as an
/// insert under a held id is, whether the row is live or ended, and leave it as it stands; an artifact there can name any source kind. Rejects a
/// build that takes whatever holds the id for a reference, and one that goes by the source kind alone.
#[tokio::test]
async fn a_row_of_another_writer_under_a_derived_id_is_left_as_it_stands() {
    let daemon = KernelDaemon::start().await;
    let (alice, store) = (alice(&daemon).await, daemon.store());
    let domain = store.commit(intent("domain"), |envelope| {
        ensure_domain(envelope, "memory")?;
        Ok(String::new())
    });
    domain.unwrap();
    let artifact = ArtifactIngestRequest {
        domain_id: "memory".to_owned(),
        object_id: first_id(&daemon, "artifact"),
        object_kind: "decision".to_owned(),
        source_kind: "host_reference".to_owned(),
        ..ingest_request("artifact", b"cobaltmooring", Sensitivity::Normal)
    };
    store.ingest_artifact(artifact).unwrap();
    let tip = daemon.tip();
    for operation in [
        refer("artifact", 1, 0, &[]),
        refer("artifact", 1, 9, &[]),
        retire("artifact", 1, 9),
    ] {
        let refused = send(&daemon, alice, "refused", operation).await;
        assert_eq!(state_reason(&refused), Some("already_exists"));
    }
    assert_eq!(daemon.tip(), tip);
    for key in ["live", "ended"] {
        let id = first_id(&daemon, key);
        let planted = store.commit(intent(key), |envelope| {
            let (_, scope) = ensure_route_scope(envelope, daemon.project())?;
            ensure_domain(envelope, "memory")?;
            let spec = decision_spec_in_domain(&id, &scope, "memory", "DECISION", "cobaltmooring");
            envelope.insert_decision(spec)?;
            Ok(String::new())
        });
        planted.unwrap();
        if key == "ended" {
            let ended = store.commit(intent("end"), |envelope| {
                envelope.retire_decision(&id)?;
                Ok(String::new())
            });
            ended.unwrap();
        }
        let (tip, stood) = (daemon.tip(), payload(daemon.data_home(), &id));
        for operation in [
            refer(key, 1, 0, &[]),
            refer(key, 1, 9, &[]),
            retire(key, 1, 9),
        ] {
            let refused = send(&daemon, alice, "refused", operation).await;
            assert_eq!(state_reason(&refused), Some("already_exists"), "{key}");
        }
        assert_eq!(
            (daemon.tip(), payload(daemon.data_home(), &id)),
            (tip, stood)
        );
    }
}

/// A row of the domain that a caller of an earlier build stored can look like a reference in all but its source kind, by
/// which a reader of one page tells the two apart. Rejects a reference that is stored under a caller's source kind.
#[tokio::test]
async fn a_page_tells_a_reference_from_a_callers_row_of_the_domain_by_the_source_kind() {
    let daemon = KernelDaemon::start().await;
    let alice = alice(&daemon).await;
    told(
        &daemon,
        alice,
        "refer",
        refer("lanternquay", 3, 7, &["cobaltmooring"]),
    )
    .await;
    let planted = daemon.store().commit(intent("plant"), |envelope| {
        let (_, scope) = ensure_route_scope(envelope, daemon.project())?;
        let mut spec =
            decision_spec_in_domain("own", &scope, REFERENCES, "host_reference", "lanternquay");
        spec.payload.rationale = r#"[3,["cobaltmooring"]]"#.to_owned();
        envelope.insert_decision(spec)?;
        let classes = (SourceClass::ModelInference, TaintClass::AssistantInference);
        envelope.record_admission(admission("own", EventKind::Other, None, classes))?;
        Ok(String::new())
    });
    planted.unwrap();
    let served = page(&daemon, alice, REFERENCES, "cobaltmooring").await;
    let of = |row: &Value, member: &str| row["decision"]["payload"][member].clone();
    let rows = served["rows"].as_array().unwrap();
    let texts = |row| [of(row, "summary"), of(row, "rationale")];
    assert_eq!(rows.len(), 2, "{served}");
    assert_eq!(texts(&rows[0]), texts(&rows[1]));
    let kinds = |row: &Value| {
        let id = row["object"]["object_id"].as_str().unwrap().to_owned();
        (
            id == first_id(&daemon, "lanternquay"),
            row["object"]["source_kind"] == "host_reference",
        )
    };
    let told_apart: BTreeSet<_> = rows.iter().map(kinds).collect();
    assert_eq!(told_apart, BTreeSet::from([(false, false), (true, true)]));
}

/// A mark that another build recorded on a reference bars a successor in the Kernel and no hand-in: a higher order takes
/// effect, as it does behind a retirement, and leaves no word of the row that stood. Rejects a hand-in that supersedes.
#[tokio::test]
async fn a_reference_that_another_build_marked_gives_way_to_a_higher_order() {
    let daemon = KernelDaemon::start().await;
    let (root, alice) = (daemon.data_home(), alice(&daemon).await);
    let classes = (SourceClass::ModelInference, TaintClass::AssistantInference);
    for kind in [
        EventKind::Quarantine,
        EventKind::ExplicitReject,
        EventKind::Contradict,
    ] {
        let (key, sent) = (format!("{kind:?}"), format!("{kind:?}-newer"));
        told(&daemon, alice, &key, refer(&key, 3, 7, &["cobaltmooring"])).await;
        let marked = daemon.store().commit(intent(&key), |envelope| {
            envelope.record_admission(admission(&first_id(&daemon, &key), kind, None, classes))?;
            Ok(String::new())
        });
        marked.unwrap();
        assert_eq!(served(&daemon, alice, "cobaltmooring").await, []);
        let newer = refer(&key, 3, 8, &["ambertiller"]);
        assert_eq!(told(&daemon, alice, &sent, newer).await, taken(3, 8));
        assert_eq!(places(root, &["cobaltmooring"]), BTreeSet::new());
        assert_eq!(served(&daemon, alice, &key).await.len(), 1);
    }
}

/// An operation that fails behind its overwrite changes nothing and runs no checkpoint. Here another row holds the next
/// decision id, which a caller of an earlier build could store.
#[tokio::test]
async fn an_operation_that_fails_behind_its_overwrite_runs_no_checkpoint() {
    let daemon = KernelDaemon::start().await;
    let alice = alice(&daemon).await;
    told(
        &daemon,
        alice,
        "refer",
        refer("lanternquay", 3, 7, &["cobaltmooring"]),
    )
    .await;
    let next = first_id(&daemon, "lanternquay").replace("hrp_", "hrd_");
    let next = format!("{}2", next.strip_suffix('1').unwrap());
    let planted = daemon.store().commit(intent("plant"), |envelope| {
        let (_, scope) = ensure_route_scope(envelope, daemon.project())?;
        ensure_domain(envelope, "memory")?;
        let mut spec = decision_spec_in_domain("own", &scope, "memory", "DECISION", "own");
        spec.decision_id = next;
        envelope.insert_decision(spec)?;
        Ok(String::new())
    });
    planted.unwrap();
    let (checkpoints, tip) = (count_checkpoints(&daemon, false), daemon.tip());
    let newer = refer("lanternquay", 4, 8, &["ambertiller"]);
    let refused = send(&daemon, alice, "newer", newer).await;
    assert_eq!(state_reason(&refused), Some("already_exists"));
    assert_eq!((daemon.tip(), checkpoints.load(SeqCst)), (tip, 0));
    assert_eq!(served(&daemon, alice, "cobaltmooring").await.len(), 1);
}

/// A reference's operation under the key and digest of another operation's commit is not answered as that commit is, since
/// the answer would tell of no reference. Rejects an `available` answer with no member `reference`.
#[tokio::test]
async fn the_receipt_of_another_operation_answers_no_reference() {
    let daemon = KernelDaemon::start().await;
    let alice = alice(&daemon).await;
    let written = send(&daemon, alice, "note", insert("note", "note")).await;
    assert_eq!(state_kind(&written), "available", "{written}");
    let tip = daemon.tip();
    for operation in [
        refer("lanternquay", 3, 7, &[]),
        retire("lanternquay", 3, 7),
        begin("first"),
    ] {
        let refused = send(&daemon, alice, "note", operation).await;
        assert_eq!(state_reason(&refused), Some("operation_key_reused"));
    }
    assert_eq!(daemon.tip(), tip);
}

/// A rationale of a reference's form whose first string holds a secret behind an escape, and that a scan of the whole
/// does not find: what an earlier scanner let pass.
fn let_pass(revision: i64) -> String {
    let secret = ["lantern", "!kq7-9"].concat();
    json!([
        revision,
        [json!({"password": secret}).to_string(), "cobaltmooring"]
    ])
    .to_string()
}

/// Puts `rationale` into the stored payload of the decision `id`, past the scan that the Kernel makes of what it stores.
fn store_as_an_older_build(daemon: &KernelDaemon, id: &str, rationale: &str) {
    let store = rusqlite::Connection::open(daemon.data_home().join(KERNEL_STORE)).unwrap();
    let sql = "UPDATE decisions SET decision_payload=CAST(json_set(CAST(decision_payload AS TEXT),'$.rationale',?1)
                 AS BLOB) WHERE object_id=?2";
    assert_eq!(store.execute(sql, [rationale, id]).unwrap(), 1);
}

const WITHHELD: &str = "<REDACTED:secret>";

/// A plain and a matching page withhold the revision and all fields of a reference in which this build finds a secret, and
/// serve its order. A query finds it by its key and by no word of a clean field. Rejects a mask of the stored array alone,
/// which serves the secret, and one of the served row that the term test does not read.
#[tokio::test]
async fn a_page_withholds_the_fields_of_a_reference_that_an_older_scanner_let_pass() {
    let daemon = KernelDaemon::start().await;
    let alice = alice(&daemon).await;
    told(
        &daemon,
        alice,
        "refer",
        refer("lanternquay", 3, 7, &["cobaltmooring"]),
    )
    .await;
    let id = first_id(&daemon, "lanternquay");
    store_as_an_older_build(&daemon, &id, &let_pass(3));
    let plain = read_request(daemon.project(), SESSION, "explicit_search", None);
    let plain = daemon.call_on(alice, plain).await;
    for answer in [plain, page(&daemon, alice, REFERENCES, "lanternquay").await] {
        assert_eq!(object_ids(&answer), [&*id]);
        let row = &answer["rows"][0];
        assert_eq!(row["decision"]["payload"]["rationale"], WITHHELD);
        assert_eq!(row["object"]["source_revision"], 7);
    }
    assert_eq!(served(&daemon, alice, "cobaltmooring").await, []);
}

/// A rationale of that form is withheld in the domain `memory` too, and a clean one beside it is served as it is stored.
/// Rejects a rule that goes by the domain, and one that withholds each rationale of the form.
#[tokio::test]
async fn a_page_withholds_a_memorys_rationale_of_the_form_and_serves_a_clean_one_as_it_is_stored() {
    let daemon = KernelDaemon::start().await;
    let alice = alice(&daemon).await;
    let clean = r#"[ 3, ["a \"quoted\" word","cobaltmooring"] ]"#;
    let written = daemon.store().commit(intent("memories"), |envelope| {
        let (_, scope) = ensure_route_scope(envelope, daemon.project())?;
        ensure_domain(envelope, "memory")?;
        let classes = (SourceClass::ModelInference, TaintClass::AssistantInference);
        for id in ["clean", "older"] {
            let mut spec = decision_spec_in_domain(id, &scope, "memory", "DECISION", "lanternquay");
            spec.payload.rationale = clean.to_owned();
            envelope.insert_decision(spec)?;
            envelope.record_admission(admission(id, EventKind::Other, None, classes))?;
        }
        Ok(String::new())
    });
    written.unwrap();
    store_as_an_older_build(&daemon, "older", &let_pass(3));
    let plain = read_request(daemon.project(), SESSION, "explicit_search", None);
    let plain = daemon.call_on(alice, plain).await;
    for answer in [plain, page(&daemon, alice, "memory", "lanternquay").await] {
        let rows = answer["rows"].as_array().unwrap().iter();
        let of = |row: &Value| {
            row["decision"]["payload"]["rationale"]
                .as_str()
                .unwrap()
                .to_owned()
        };
        let served: BTreeSet<_> = rows.map(of).collect();
        assert_eq!(
            served,
            BTreeSet::from([clean.to_owned(), WITHHELD.to_owned()])
        );
    }
    let found = page(&daemon, alice, "memory", "cobaltmooring").await;
    assert_eq!(object_ids(&found), ["clean"]);
}

/// A close retires each reference from ahead of the begin whose key nothing named since: neither the key nor its field
/// stands in a file behind it, and the key's order does. It leaves one that the pass named with no row written, at the order
/// that stood and below it, one that another pass named so, which began ahead of it, and the resend of no pass. Rejects a
/// close that goes by the rows alone, one that asks for the marks of its own pass alone, and one that leaves a word. The
/// pass has the name of the key that it retires, whose row none of its own receipts marks.
#[tokio::test]
async fn a_close_leaves_no_word_of_what_nothing_named_since_the_begin() {
    let daemon = KernelDaemon::start().await;
    let (root, alice) = (daemon.data_home(), alice(&daemon).await);
    let sent = AtomicUsize::new(0);
    let tell = async |operation| {
        let key = format!("send-{}", sent.fetch_add(1, SeqCst));
        told(&daemon, alice, &key, operation).await
    };
    let quay = |key, order| refer(key, 1, order, &["cobaltmooring"]);
    for key in ["below", "equal", "resent", "theirs"] {
        tell(quay(key, 5)).await;
    }
    let first = "lanternquay";
    tell(refer(first, 1, 5, &["cobaltmooring", "ambertiller"])).await;
    for pass in ["second", first] {
        assert_eq!(tell(begin(pass)).await, json!({"outcome": "begun"}));
    }
    assert_eq!(tell(named_by(first, quay("equal", 5))).await, taken(1, 5));
    assert_eq!(tell(named_by(first, quay("below", 4))).await, stands(1, 5));
    assert_eq!(
        tell(named_by("second", quay("theirs", 5))).await,
        taken(1, 5)
    );
    assert_eq!(tell(quay("resent", 5)).await, taken(1, 5));
    let words = [first, "ambertiller"];
    assert_stands(root, &words);
    assert_eq!(tell(close(first, 2)).await, passed(1, false));
    assert_eq!(places(root, &words), BTreeSet::new());
    let rows = served(&daemon, alice, "cobaltmooring").await;
    let keys: BTreeSet<_> = rows.iter().map(|(key, _)| &**key).collect();
    assert_eq!(keys, BTreeSet::from(["below", "equal", "resent", "theirs"]));
    assert_eq!(tell(quay(first, 5)).await, retired(5));
}

/// A close over more references than one commit retires says that more can be left, and the same operation goes on. A
/// `refer` between two of them keeps its reference, and one that names the pass changes no count of it. Rejects a close
/// that retires every row in one commit, one that is done at its bound, and one whose later part counts again. One over as
/// many as the bound has none left, and says so.
#[tokio::test]
async fn a_close_goes_on_behind_its_bound() {
    let daemon = KernelDaemon::start().await;
    let (root, alice) = (daemon.data_home(), alice(&daemon).await);
    let quay = |at: usize| refer(&format!("quay-{at}"), 1, 1, &["cobaltmooring"]);
    for at in 0..258 {
        told(&daemon, alice, &format!("refer-{at}"), quay(at)).await;
    }
    told(&daemon, alice, "begin", begin("first")).await;
    let part = told(&daemon, alice, "close", close("first", 0)).await;
    assert_eq!(part, passed(256, true));
    assert_eq!(revisions(root), (258, 2, 2));
    let miscounted = told(&daemon, alice, "another", close("first", 1)).await;
    assert_eq!(miscounted, json!({"outcome": "miscounted", "named": 0}));
    let rows = served(&daemon, alice, "cobaltmooring").await;
    let left = refer(&rows[0].0, 1, 1, &["cobaltmooring"]);
    told(&daemon, alice, "named", named_by("first", left)).await;
    let rest = told(&daemon, alice, "close-again", close("first", 0)).await;
    assert_eq!(rest, passed(1, false));
    assert_eq!(served(&daemon, alice, "cobaltmooring").await, rows[..1]);
    for at in 300..555 {
        told(&daemon, alice, &format!("refer-{at}"), quay(at)).await;
    }
    told(&daemon, alice, "begin-again", begin("second")).await;
    let whole = told(&daemon, alice, "close-second", close("second", 0)).await;
    assert_eq!(whole, passed(256, false));
}

/// The receipts that a pass leaves beside those of its commits, by their keys, which stores hold for good: each digest is
/// worked here. Rejects a layout that writer and reader change together.
#[tokio::test]
async fn a_pass_leaves_these_receipts() {
    let daemon = KernelDaemon::start().await;
    let alice = alice(&daemon).await;
    let quay = |key| refer(key, 1, 1, &["cobaltmooring"]);
    for (at, operation) in [
        quay("named"),
        quay("plain"),
        quay("plain"),
        begin("first"),
        named_by("first", quay("named")),
        quay("plain"),
        close("first", 1),
    ]
    .into_iter()
    .enumerate()
    {
        told(&daemon, alice, &format!("send-{at}"), operation).await;
    }
    let tip = daemon.tip();
    let of = |parts: &[&str]| digest_of(&daemon, parts)[..32].to_owned();
    let (none, first) = (of(&[]), of(&["pass", "first"]));
    let expected = BTreeSet::from([
        format!("{none}:ever"),
        format!("{first}:begun"),
        format!("{}:{first}:{}", of(&["named"]), tip - 2),
        format!("{}:{none}:{}", of(&["plain"]), tip - 1),
        format!("{first}:taken"),
        format!("{first}:ended"),
    ]);
    let kernel = kernel(daemon.data_home());
    let sql = "SELECT operation_key FROM operation_receipts WHERE producer='host_reference'";
    let mut keys = kernel.prepare(sql).unwrap();
    let keys = keys.query_map([], |row| row.get(0)).unwrap();
    assert_eq!(
        keys.collect::<Result<BTreeSet<String>, _>>().unwrap(),
        expected
    );
}

/// An operation key tells its commit whether or not a send of it holds a `pass`: behind the first send each other one is
/// answered from that receipt, writes nothing and names no key. Rejects a `pass` that is a part of the key.
#[tokio::test]
async fn a_spent_operation_key_answers_for_a_refer_with_a_pass_and_without() {
    let daemon = KernelDaemon::start().await;
    let alice = alice(&daemon).await;
    told(&daemon, alice, "begin", begin("first")).await;
    let quay = |key| refer(key, 1, 1, &["cobaltmooring"]);
    let of_first = |key| named_by("first", quay(key));
    assert_eq!(
        told(&daemon, alice, "bare", quay("bare")).await,
        taken(1, 1)
    );
    assert_eq!(
        told(&daemon, alice, "named", of_first("named")).await,
        taken(1, 1)
    );
    let tip = daemon.tip();
    for (key, operation) in [
        ("bare", of_first("bare")),
        ("bare", of_first("another")),
        ("named", quay("another")),
        ("named", named_by("second", quay("named"))),
    ] {
        assert_eq!(told(&daemon, alice, key, operation).await, taken(1, 1));
        assert_eq!(daemon.tip(), tip, "{key}");
    }
    let miscounted = told(&daemon, alice, "close", close("first", 2)).await;
    assert_eq!(miscounted, json!({"outcome": "miscounted", "named": 1}));
}

/// A close retires the very rows that it found: a row of another writer under the next id of a key, which a build without
/// the references could store, bars it from nothing and stays, and so does a reference of another domain under the scope of
/// this principal. Rejects a close that looks the newest row of a key up, and one that goes by the source kind alone.
#[tokio::test]
async fn a_close_retires_the_rows_it_found_and_no_other() {
    let daemon = KernelDaemon::start().await;
    let (root, alice) = (daemon.data_home(), alice(&daemon).await);
    let beside = first_id(&daemon, "quay").replace("_1", "_2");
    let plant = async |id: &str, scope: Option<String>, kind: &str| {
        let planted = daemon.store().commit(intent(id), |envelope| {
            let (_, own) = ensure_route_scope(envelope, daemon.project())?;
            ensure_domain(envelope, "memory")?;
            let scope = scope.unwrap_or(own);
            let mut spec = decision_spec_in_domain(id, &scope, "memory", "DECISION", "ambertiller");
            spec.source_kind = kind.to_owned();
            envelope.insert_decision(spec)?;
            Ok(String::new())
        });
        planted.unwrap();
    };
    plant(&beside, None, "assistant").await;
    for key in ["quay", "pier"] {
        told(&daemon, alice, key, refer(key, 1, 1, &["cobaltmooring"])).await;
    }
    let sql = "SELECT scope_id FROM decisions WHERE decision_kind='host_reference' LIMIT 1";
    let hers = kernel(root).query_row(sql, [], |row| row.get(0)).unwrap();
    plant("of-another-domain", Some(hers), "host_reference").await;
    told(&daemon, alice, "begin", begin("first")).await;
    let closed = told(&daemon, alice, "close", close("first", 0)).await;
    assert_eq!(closed, passed(2, false));
    assert_eq!(served(&daemon, alice, "cobaltmooring").await, []);
    let live = "SELECT COUNT(*) FROM decisions d JOIN object_registry o ON o.object_id=d.object_id
                WHERE d.invalidated_commit_seq IS NULL AND o.invalidated_commit_seq IS NULL
                  AND CAST(d.decision_payload AS TEXT) LIKE '%ambertiller%'";
    assert_eq!(count(root, live), 2);
}
