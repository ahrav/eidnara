//! A host's pointer to a record of its own (`docs/host-wire-protocol.md`, Section 7.22): what the data root holds of one
//! behind each write, a retirement and a project's delete, and who is served it. The words of the tests are made up.
//! [`standing_words`] searches for a word in clear, in hexadecimal and in base64.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use base64::Engine as _;
use daemon::dispatch::PreparedOutcome;
use daemon::kernel_route_fixtures::{
    admission, decision_spec_in_domain, ensure_domain, ensure_route_scope, ingest_begin_request,
    intent, sha256_hex,
};
use host_runtime::RouteHandle;
use kernel::{ArtifactStorageStep, EventKind, SourceClass, TaintClass};
use rusqlite::Connection;
use serde_json::{Value, json};
use tokio::sync::Semaphore;

use super::delete::{bind_as, delete};
use super::scene::*;
use super::support::data_files::holding;
use super::support::kernel_daemon::{
    KernelDaemon, SESSION, candidate, commit_request, object_ids, retire_decision, state_kind,
    state_reason,
};

/// A route that names a principal, or none.
struct Host<'a> {
    daemon: &'a KernelDaemon,
    root: &'a Path,
    route: RouteHandle,
    sent: AtomicUsize,
}

impl<'a> Host<'a> {
    /// A route on the daemon's own project.
    async fn open(daemon: &'a KernelDaemon, channel: u16, principal: Option<&str>) -> Self {
        Self::open_at(daemon, daemon.project(), channel, "test", principal).await
    }

    async fn open_at(
        daemon: &'a KernelDaemon,
        root: &'a Path,
        channel: u16,
        harness: &str,
        principal: Option<&str>,
    ) -> Self {
        Self {
            daemon,
            root,
            route: bind_as(daemon, channel, root, harness, SESSION, principal).await,
            sent: AtomicUsize::new(0),
        }
    }

    /// [`Self::ask`] of an operation that is taken.
    async fn send(&self, operation: Value) -> Value {
        let answer = self.ask(operation).await;
        assert_eq!(state_kind(&answer), "available", "{answer}");
        answer
    }

    /// Sends `operation` under an operation key of its own, which holds no text of it: the Kernel refuses a key in which it
    /// finds a secret with the same word that a refused operation is answered.
    async fn ask(&self, operation: Value) -> Value {
        let sent = self.sent.fetch_add(1, Ordering::Relaxed);
        let key = format!("{}-{sent}", self.route.channel);
        self.commit(&key, vec![operation]).await
    }

    async fn commit(&self, key: &str, operations: Vec<Value>) -> Value {
        let request = commit_request(self.root, key, key, operations);
        self.daemon.call_on(self.route, request).await
    }

    async fn committed(&self, key: &str, operations: Vec<Value>) -> Value {
        let answer = self.commit(key, operations).await;
        assert_eq!(state_kind(&answer), "available", "{key}: {answer}");
        answer
    }

    /// A matching page of `domain`.
    async fn page(&self, words: &str, domain: &str) -> Value {
        self.read(json!({"matching": words, "decisions_of": domain}))
            .await
    }

    /// A `kernel.read` with `members` beside its surface.
    async fn read(&self, members: Value) -> Value {
        let mut request = json!({
            "method": "kernel.read", "session_id": SESSION, "project_root": self.root,
            "surface": "explicit_search", "gated": false,
        });
        for (member, value) in members.as_object().unwrap() {
            request[member] = value.clone();
        }
        let page = self.daemon.call_on(self.route, request).await;
        assert_eq!(state_kind(&page), "available", "{page}");
        page
    }
}

/// `word` as it is, in hexadecimal, and in base64 at each of the three places where it can begin in an encoded text.
fn forms(word: &str) -> Vec<String> {
    let hex = word.bytes().map(|byte| format!("{byte:02x}")).collect();
    let base64 = (0..3).map(|ahead: usize| {
        let text = [&[0; 3][..ahead], word.as_bytes()].concat();
        let encoded = base64::engine::general_purpose::STANDARD_NO_PAD.encode(&text);
        // The characters that the word alone decides.
        encoded[(ahead * 8).div_ceil(6)..text.len() * 8 / 6].to_owned()
    });
    [word.to_owned(), hex].into_iter().chain(base64).collect()
}

/// Which of `words` stand under `root`, in any form.
fn standing_words<'a>(root: &Path, words: &[&'a str]) -> Vec<&'a str> {
    let forms: Vec<_> = words.iter().map(|word| forms(word)).collect();
    let needles: Vec<&str> = forms.iter().flatten().map(String::as_str).collect();
    let found = holding(root, &needles);
    let mut found = found.chunks(forms[0].len());
    let mut stands = |_: &&&str| found.next().unwrap().iter().any(|files| !files.is_empty());
    words.iter().filter(|word| stands(word)).copied().collect()
}

/// A decision of a domain that a caller names, which `retire_decision` ends, still stands under the data root with its
/// words; the project's delete takes them. So a plain retirement is no way to end a pointer, and the search that must
/// find nothing in the tests below finds what stands, in each form. A matching page serves a row of any domain that it
/// names, one of the daemon's own among them.
#[tokio::test]
async fn a_retired_decision_keeps_its_words_until_the_projects_delete() {
    let encoded = tempfile::tempdir().unwrap();
    for (at, form) in forms("quillmarsh").iter().enumerate() {
        std::fs::write(encoded.path().join("text"), form).unwrap();
        assert_eq!(
            standing_words(encoded.path(), &["quillmarsh"]),
            ["quillmarsh"],
            "{at}"
        );
    }
    assert_eq!(
        forms("quillmarsh")[1..],
        [
            "7175696c6c6d61727368",
            "cXVpbGxtYXJza",
            "F1aWxsbWFyc2",
            "xdWlsbG1hcnNo"
        ]
    );

    let daemon = KernelDaemon::start().await;
    let root = daemon.data_home();
    let alice = Host::open(&daemon, 21, Some("alice")).await;
    let words = ["quillmarsh", "tarnfeather", "ossuaryglen"];
    let mut pointer = spec("pointer", 1, "tarnfeather ossuaryglen", "quillmarsh");
    pointer["domain_id"] = json!("a-tests-own");
    pointer["principal_only"] = json!(true);
    let insert = json!({"op": "insert_decision", "spec": pointer});
    alice.committed("insert", vec![insert]).await;
    let page = alice.page("tarnfeather", "a-tests-own").await;
    assert_eq!(object_ids(&page), ["pointer"]);
    let written = daemon.store().commit(intent("daemons"), |envelope| {
        let (_, scope) = ensure_route_scope(envelope, daemon.project())?;
        ensure_domain(envelope, "named-files")?;
        let row = (
            "file",
            "named-files",
            "named_file_use",
            "docs/tarnfeather.md",
        );
        envelope.insert_decision(decision_spec_in_domain(row.0, &scope, row.1, row.2, row.3))?;
        let model = (SourceClass::ModelInference, TaintClass::AssistantInference);
        envelope.record_admission(admission(row.0, EventKind::Other, None, model))?;
        Ok(String::new())
    });
    written.unwrap();
    let page = alice.page("tarnfeather", "named-files").await;
    assert_eq!(object_ids(&page), ["file"]);

    alice
        .committed("retire", vec![retire_decision("pointer")])
        .await;
    let page = alice.page("tarnfeather", "a-tests-own").await;
    assert_eq!(object_ids(&page), [""; 0]);
    assert_eq!(standing_words(root, &words), words);
    assert_eq!(payload(root, "pointer")["rationale"], "quillmarsh");
    let deleted = alice.committed("delete", vec![delete()]).await;
    assert_eq!(
        (erased(&deleted), standing_words(root, &words)),
        (&done(), vec![])
    );
}

const DOMAIN: &str = "host-references";

fn refer(key: &str, revision: i64, order: i64, fields: &[&str]) -> Value {
    json!({"op": "refer_reference", "key": key, "revision": revision, "order": order, "fields": fields})
}

fn retire(key: &str, revision: i64) -> Value {
    json!({"op": "retire_reference", "key": key, "revision": revision})
}

fn written(revision: i64, order: i64) -> Value {
    json!({"outcome": "written", "revision": revision, "order": order})
}

fn changed(revision: i64, order: i64) -> Value {
    json!({"outcome": "changed", "revision": revision, "order": order})
}

fn retired(order: i64) -> Value {
    json!({"outcome": "retired", "order": order})
}

/// The host's key, its revision and its fields in each row of a page, and the row's order.
fn references(page: &Value) -> Vec<(String, i64)> {
    let rows = page["rows"].as_array().unwrap().iter().map(|row| {
        let kinds = [
            &row["object"]["source_kind"],
            &row["decision"]["decision_kind"],
        ];
        assert_eq!(kinds, ["host_reference"; 2], "{row}");
        assert_eq!(row["object"]["domain_id"], DOMAIN, "{row}");
        // The row names nobody.
        let payload = row["decision"]["payload"].as_object().unwrap();
        assert_eq!(payload.keys().collect::<Vec<_>>(), ["rationale", "summary"]);
        let rationale = row["decision"]["payload"]["rationale"].as_str().unwrap();
        let kept: Value = serde_json::from_str(rationale).unwrap();
        let fields: Vec<&str> = (kept[2].as_array().unwrap().iter())
            .map(|field| field.as_str().unwrap())
            .collect();
        assert_eq!(row["decision"]["payload"]["summary"], fields.join("\n"));
        let order = row["object"]["source_revision"].as_i64().unwrap();
        (rationale.to_owned(), order)
    });
    rows.collect()
}

/// Behind a `retire_reference` neither the key nor a word of a field stands under the data root, and the order does: a
/// hand-in at it or below it is refused. Another reference of the principal stands as it was. The answer comes behind the
/// checkpoint, so the log is empty.
///
/// Rejects a plain retirement, which keeps both; an id, a receipt or a change event that holds the key; and a commit with
/// no checkpoint behind it.
#[tokio::test]
async fn a_retired_reference_leaves_its_order_and_neither_key_nor_field() {
    let daemon = KernelDaemon::start().await;
    let root = daemon.data_home();
    let alice = Host::open(&daemon, 21, Some("alice")).await;
    let words = ["vesselthorn", "larkmoss", "brackenwell"];
    let fields = ["ledger larkmoss", "owner brackenwell"];
    let answer = alice.send(refer("vesselthorn/41", 3, 4, &fields)).await;
    assert_eq!(answer["reference"], written(3, 4));
    assert_eq!(
        (&answer["tokens"], &answer["merged"]),
        (&json!([]), &json!([]))
    );
    alice
        .send(refer("cairnfold/7", 1, 9, &["juniperlode"]))
        .await;
    let page = alice.page("larkmoss", DOMAIN).await;
    let kept = r#"["vesselthorn/41",3,["ledger larkmoss","owner brackenwell"]]"#;
    assert_eq!(references(&page), [(kept.to_owned(), 4)]);
    assert_eq!(
        alice.page("vesselthorn", DOMAIN).await["rows"],
        page["rows"]
    );
    assert_eq!(standing_words(root, &words), words);

    let answer = alice.send(retire("vesselthorn/41", 3)).await;
    assert_eq!(answer["reference"], retired(4));
    assert_eq!(standing_words(root, &words), [""; 0]);
    assert_eq!(std::fs::metadata(daemon.kernel_log()).unwrap().len(), 0);
    assert_eq!(
        references(&alice.page("larkmoss vesselthorn", DOMAIN).await),
        []
    );
    let tip = daemon.tip();
    for order in [0, 3, 4] {
        let answer = alice.send(refer("vesselthorn/41", 5, order, &fields)).await;
        assert_eq!(answer["reference"], retired(4), "{order}");
    }
    assert_eq!((daemon.tip(), standing_words(root, &words)), (tip, vec![]));
    let stands = ["cairnfold", "juniperlode"];
    assert_eq!(standing_words(root, &stands), stands);
    assert_eq!(
        references(&alice.page("juniperlode", DOMAIN).await).len(),
        1
    );
}

/// Behind a newer `refer_reference` no word of the older fields stands under the data root, and a matching page serves
/// the newer ones.
///
/// Rejects a supersede that keeps the earlier text, as `supersede_decision` does.
#[tokio::test]
async fn a_newer_hand_in_takes_the_words_of_the_older_fields() {
    let daemon = KernelDaemon::start().await;
    let root = daemon.data_home();
    let alice = Host::open(&daemon, 21, Some("alice")).await;
    let (older, newer) = (["larkmoss", "brackenwell"], ["thistlecairn"]);
    alice.send(refer("vesselthorn/41", 3, 4, &older)).await;
    assert_eq!(standing_words(root, &older), older);
    let answer = alice.send(refer("vesselthorn/41", 6, 5, &newer)).await;
    assert_eq!(answer["reference"], written(6, 5));
    assert_eq!(standing_words(root, &older), [""; 0]);
    let kept = (r#"["vesselthorn/41",6,["thistlecairn"]]"#.to_owned(), 5);
    assert_eq!(
        references(&alice.page("thistlecairn", DOMAIN).await),
        [kept]
    );
    assert_eq!(references(&alice.page("larkmoss", DOMAIN).await), []);
}

/// A reader that holds a snapshot of the log keeps the checkpoint back: the rows are overwritten and the answer is the
/// same, while the older words stand in the store's files. The same request sent again runs the checkpoint again and
/// clears them.
///
/// Rejects a checkpoint behind a first answer alone.
#[tokio::test]
async fn a_checkpoint_that_is_held_back_leaves_the_older_words_to_the_next_one() {
    let daemon = KernelDaemon::start().await;
    let root = daemon.data_home();
    let alice = Host::open(&daemon, 21, Some("alice")).await;
    alice
        .send(refer("vesselthorn/41", 3, 4, &["larkmoss"]))
        .await;
    // The test's own connection moves the log into the store's file, as the store's own does every so often.
    let reader = Connection::open(root.join(KERNEL_STORE)).unwrap();
    let snapshot = "PRAGMA wal_checkpoint(PASSIVE); BEGIN; SELECT COUNT(*) FROM decisions";
    reader.execute_batch(snapshot).unwrap();
    let newer = vec![refer("vesselthorn/41", 6, 5, &["brackenwell"])];
    let answer = alice.committed("newer", newer.clone()).await;
    assert_eq!(answer["reference"], written(6, 5));
    let files = [KERNEL_STORE, KERNEL_LOG].map(str::to_owned);
    assert_eq!(holding(root, &["larkmoss"]), [files]);
    let rows =
        "SELECT COUNT(*) FROM decisions WHERE instr(CAST(decision_payload AS TEXT),'larkmoss')";
    assert_eq!(count(root, rows), 0);
    drop(reader);
    let again = alice.committed("newer", newer).await;
    assert_eq!(again["receipt"]["replayed"], true);
    let words = ["larkmoss", "brackenwell"];
    assert_eq!(standing_words(root, &words), ["brackenwell"]);
    alice.send(retire("vesselthorn/41", 6)).await;
    assert_eq!(
        standing_words(root, &["larkmoss", "brackenwell", "vesselthorn"]),
        [""; 0]
    );
}

/// Each sentence of the order's rule with its answer, and whether it made a commit. One that wrote nothing has no
/// receipt.
///
/// Rejects an order by revision, the last to arrive, a hand-in at an equal order that takes effect, and an answer of a
/// refusal that a commit stands behind.
#[tokio::test]
async fn the_order_decides_between_two_hand_ins() {
    let daemon = KernelDaemon::start().await;
    let alice = Host::open(&daemon, 21, Some("alice")).await;
    let (key, fields) = ("vesselthorn/41", &["larkmoss", "brackenwell"][..]);
    let missing = json!({"outcome": "missing"});
    for (at, (operation, expected, writes)) in [
        (retire(key, 3), missing.clone(), false),
        (refer(key, 3, 4, fields), written(3, 4), true),
        (refer(key, 3, 4, fields), written(3, 4), false),
        (refer(key, 3, 4, &["larkmoss"]), changed(3, 4), false),
        (
            refer(key, 3, 4, &["larkmoss\nbrackenwell"]),
            changed(3, 4),
            false,
        ),
        (refer(key, 9, 4, fields), changed(3, 4), false),
        (refer(key, 9, 3, fields), changed(3, 4), false),
        (refer(key, 3, 3, fields), changed(3, 4), false),
        // The revision is compared for equality alone: a lower one at a higher order is the newer hand-in.
        (refer(key, 2, 7, fields), written(2, 7), true),
        (refer(key, 2, 8, fields), written(2, 8), true),
        (retire(key, 3), changed(2, 8), false),
        (retire("vesselthorn/4", 2), missing, false),
        (retire(key, 2), retired(8), true),
        (retire(key, 2), retired(8), false),
        (retire(key, 5), retired(8), false),
        (refer(key, 2, 8, fields), retired(8), false),
        (refer(key, 2, 9, fields), written(2, 9), true),
        (retire(key, 2), retired(9), true),
        (
            refer(key, 0, (1 << 53) - 1, &[]),
            written(0, (1 << 53) - 1),
            true,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let tip = daemon.tip();
        let answer = alice.send(operation).await;
        assert_eq!(answer["reference"], expected, "{at}");
        assert_eq!(daemon.tip() - tip, i64::from(writes), "{at}");
        if writes {
            assert_eq!(
                [&answer["tokens"], &answer["merged"]],
                [&json!([]); 2],
                "{at}"
            );
        } else {
            let whole = json!({"state": {"kind": "available"}, "reference": expected});
            assert_eq!(answer, whole, "{at}");
        }
    }
}

/// A key that was handed in again and again, with retirements between, has one live row and no text in any other, and
/// each hand-in finds the newest: the one of the order before it changes nothing.
#[tokio::test]
async fn a_key_of_many_hand_ins_has_one_live_row() {
    let daemon = KernelDaemon::start().await;
    let root = daemon.data_home();
    let alice = Host::open(&daemon, 21, Some("alice")).await;
    let holds = "SELECT COUNT(*) FROM object_registry o JOIN decisions d ON d.object_id=o.object_id
                 WHERE o.domain_id='host-references' AND ";
    let text = format!("{holds} CAST(d.decision_payload AS TEXT) NOT LIKE '%[redacted:operator]%'");
    let live = format!("{holds} o.invalidated_commit_seq IS NULL");
    for order in 1..=20 {
        let answer = alice
            .send(refer("vesselthorn/41", 1, order, &["larkmoss"]))
            .await;
        assert_eq!(answer["reference"], written(1, order));
        let late = alice
            .send(refer("vesselthorn/41", 2, order - 1, &["larkmoss"]))
            .await;
        assert_eq!(late["reference"], changed(1, order));
        assert_eq!((count(root, &text), count(root, &live)), (1, 1), "{order}");
        if order % 3 == 0 {
            let answer = alice.send(retire("vesselthorn/41", 1)).await;
            assert_eq!(answer["reference"], retired(order));
            assert_eq!((count(root, &text), count(root, &live)), (0, 0), "{order}");
        }
    }
    assert_eq!(count(root, &format!("{holds} 1")), 20);
    let live = object_ids(&alice.page("larkmoss", DOMAIN).await);
    assert!(
        live.len() == 1 && live[0].ends_with("_19"),
        "counted from 0: {live:?}"
    );
}

/// Where the truncation of the log fails, the answer is as where it succeeds, and the same request sent again clears
/// the older word.
///
/// Rejects an answer that a failed checkpoint turns into an error, behind a commit that stands.
#[tokio::test]
async fn a_failed_checkpoint_leaves_the_answer_as_it_is() {
    let daemon = KernelDaemon::start().await;
    let root = daemon.data_home();
    let alice = Host::open(&daemon, 21, Some("alice")).await;
    alice
        .send(refer("vesselthorn/41", 3, 4, &["larkmoss"]))
        .await;
    let fails = Arc::new(AtomicUsize::new(1));
    let failing = Arc::clone(&fails);
    // An input or output error of the first truncation alone.
    (daemon.store()).on_storage_step_for_test(ArtifactStorageStep::LogTruncate, move || {
        (failing.swap(0, Ordering::SeqCst) > 0).then_some(5)
    });
    let newer = vec![refer("vesselthorn/41", 6, 5, &["brackenwell"])];
    let answer = alice.committed("newer", newer.clone()).await;
    assert_eq!(answer["reference"], written(6, 5));
    assert_eq!(fails.load(Ordering::SeqCst), 0, "the truncation was tried");
    let words = ["larkmoss", "brackenwell"];
    assert_eq!(standing_words(root, &words), words);
    let again = alice.committed("newer", newer).await;
    assert_eq!(again["reference"], written(6, 5));
    assert_eq!(standing_words(root, &words), ["brackenwell"]);
}

/// The request's deadline passes behind the commit and ahead of the checkpoint: the checkpoint runs all the same, and no
/// older word stands behind the answer. The hook stands at that point and waits the deadline out there. Where a loaded
/// machine spends the deadline ahead of the commit, the request is refused and the next try has twice the time, up to 2 s:
/// the checkpoint's own wait of 5 s runs while the hook stands, so the hook has to end well inside it.
///
/// Rejects a checkpoint that waits for the writer by the deadline of the request, which then never runs.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_deadline_behind_the_commit_does_not_skip_the_checkpoint() {
    let daemon = KernelDaemon::start().await;
    let root = daemon.data_home();
    let alice = Host::open(&daemon, 21, Some("alice")).await;
    alice
        .send(refer("vesselthorn/41", 3, 4, &["larkmoss"]))
        .await;
    let mut tries = (0..20).map(|number| (number, 250_u64 << number.min(3)));
    let answer = loop {
        let (number, within_ms) = tries.next().expect("one of 20 tries commits in time");
        let wait = Duration::from_millis(within_ms);
        (daemon.store()).on_storage_step_for_test(ArtifactStorageStep::LogTruncate, move || {
            std::thread::sleep(wait);
            None
        });
        let key = format!("within-{number}");
        let newer = vec![refer("vesselthorn/41", 6, 5, &["brackenwell"])];
        let mut request = commit_request(daemon.project(), &key, &key, newer);
        request["deadline_ms"] = json!(within_ms);
        let answer = daemon.call_on(alice.route, request).await;
        if state_kind(&answer) == "available" {
            break answer;
        }
    };
    assert_eq!(answer["reference"], written(6, 5));
    assert!(answer.get("receipt").is_some(), "{answer}");
    let words = ["larkmoss", "brackenwell"];
    assert_eq!(standing_words(root, &words), ["brackenwell"]);
}

/// Under an archive of the workspace a route of the principal reads no reference, on a matching page, on a plain one or by
/// its id, and either operation is refused as every write is, with nothing written and the reference left as it is. So it
/// is on a `cli` route of the principal, which memory off does not refuse. Behind the restore the reference is read
/// again, and an archived workspace's delete takes its words.
///
/// Rejects an operation on a reference that is taken under an archive as an operator's is.
#[tokio::test]
async fn an_archived_workspaces_route_reads_no_reference() {
    let daemon = KernelDaemon::start().await;
    let root = daemon.data_home();
    let alice = Host::open(&daemon, 21, Some("alice")).await;
    let hers = Host::open_at(&daemon, daemon.project(), 22, "cli", Some("alice")).await;
    alice
        .send(refer("vesselthorn/41", 3, 4, &["larkmoss"]))
        .await;
    let stands = [(r#"["vesselthorn/41",3,["larkmoss"]]"#.to_owned(), 4)];
    let page = alice.page("larkmoss", DOMAIN).await;
    assert_eq!(references(&page), stands);
    let id = object_ids(&page).remove(0);
    let archive = |archived: bool| json!({"op": "archive_project", "operator_id": "operator-1", "archived": archived});
    let words = ["vesselthorn", "larkmoss", "brackenwell"];

    hers.send(archive(true)).await;
    let tip = daemon.tip();
    for host in [&alice, &hers] {
        for members in [
            json!({"matching": "larkmoss", "decisions_of": DOMAIN}),
            json!({}),
            json!({"object_ids": [id]}),
        ] {
            assert_eq!(
                host.read(members.clone()).await["rows"],
                json!([]),
                "{members}"
            );
        }
        for operation in [
            refer("vesselthorn/41", 6, 5, &["brackenwell"]),
            retire("vesselthorn/41", 3),
        ] {
            let refused = json!({"state": {"kind": "invalid", "reason": "admission_policy"}});
            assert_eq!(host.ask(operation).await, refused);
        }
    }
    assert_eq!(daemon.tip(), tip);
    assert_eq!(standing_words(root, &words), words[..2]);

    hers.send(archive(false)).await;
    for host in [&alice, &hers] {
        assert_eq!(references(&host.page("larkmoss", DOMAIN).await), stands);
    }
    hers.send(archive(true)).await;
    let deleted = hers.send(delete()).await;
    assert_eq!(
        (erased(&deleted), standing_words(root, &words)),
        (&done(), vec![])
    );
}

/// What a repeat under one operation key answers. A retirement answers from its receipt what it did, also where a newer
/// hand-in stands and behind a project's delete. A hand-in does until its row is overwritten, by a newer one, a
/// retirement or a delete, and its key is refused as a reused one from then on. One that wrote nothing spent no key and
/// is judged anew. A second operation under a spent key is not written: it is answered from the first one's receipt, or
/// refused where its digest is another. The receipts hold numbers alone.
///
/// Rejects a repeat that takes effect twice, one that tells what stands now, and a receipt with the key or a field.
#[tokio::test]
async fn a_request_sent_again_under_its_key_takes_effect_once() {
    let daemon = KernelDaemon::start().await;
    let root = daemon.data_home();
    let alice = Host::open(&daemon, 21, Some("alice")).await;
    let key = "vesselthorn/41";
    let end = vec![retire(key, 3)];
    let missing = alice.committed("end", end.clone()).await;
    assert_eq!(missing["reference"], json!({"outcome": "missing"}));
    let first = vec![refer(key, 3, 4, &["larkmoss"])];
    let sent = alice.committed("first", first.clone()).await;
    assert_eq!(sent["known_as_of"], sent["receipt"]["commit_seq"]);
    let tip = daemon.tip();
    let again = alice.committed("first", first.clone()).await;
    assert_eq!(
        (&again["reference"], daemon.tip()),
        (&sent["reference"], tip)
    );
    assert_eq!(again["receipt"]["replayed"], true);

    // The same digest with another operation, and another digest.
    let other = vec![refer("cairnfold/7", 1, 1, &["juniperlode"])];
    let taken = alice.committed("first", other.clone()).await;
    assert_eq!(
        (&taken["reference"], &taken["receipt"]["replayed"]),
        (&written(3, 4), &json!(true))
    );
    let request = commit_request(daemon.project(), "first", "another", other);
    let refused = daemon.call_on(alice.route, request).await;
    assert_eq!(state_reason(&refused), Some("operation_key_reused"));
    assert_eq!(
        (daemon.tip(), standing_words(root, &["cairnfold"])),
        (tip, vec![])
    );

    // The request that found nothing takes effect now, and its own repeats are answered from its receipt.
    let ended = alice.committed("end", end.clone()).await;
    assert_eq!(
        (&ended["reference"], &ended["receipt"]["replayed"]),
        (&retired(4), &json!(false))
    );
    let is_reused = async |key: &str, operations: &Vec<Value>| {
        let answer = alice.commit(key, operations.clone()).await;
        assert_eq!(state_reason(&answer), Some("operation_key_reused"), "{key}");
    };
    is_reused("first", &first).await;
    let second = vec![refer(key, 3, 5, &["larkmoss"])];
    alice.committed("second", second.clone()).await;
    let third = vec![refer(key, 6, 6, &["brackenwell"])];
    alice.committed("third", third.clone()).await;
    is_reused("second", &second).await;
    let page = alice.page("brackenwell", DOMAIN).await;
    for deleted in [false, true] {
        if deleted {
            alice.committed("delete", vec![delete()]).await;
            is_reused("third", &third).await;
        }
        let tip = daemon.tip();
        let again = alice.committed("end", end.clone()).await;
        assert_eq!(
            (&again["reference"], &again["receipt"]),
            (
                &retired(4),
                &json!({"commit_seq": ended["receipt"]["commit_seq"], "replayed": true})
            )
        );
        assert_eq!(daemon.tip(), tip);
        let stands = &alice.page("brackenwell", DOMAIN).await["rows"];
        let expected = if deleted { &json!([]) } else { &page["rows"] };
        assert_eq!(stands, expected, "{deleted}");
    }

    let store = kernel(root);
    let sql = "SELECT CAST(result_payload AS TEXT) FROM operation_receipts
               WHERE instr(CAST(result_payload AS TEXT),'reference') ORDER BY commit_seq";
    let mut receipts = store.prepare(sql).unwrap();
    let receipts = receipts
        .query_map([], |row| row.get::<_, String>(0))
        .unwrap();
    let kept: Vec<Value> = receipts
        .map(|kept| serde_json::from_str(&kept.unwrap()).unwrap())
        .collect();
    let expected = [
        json!({"touched": [], "merged": [], "reference": written(3, 4)}),
        json!({"touched": [], "merged": [], "reference": retired(4), "overwrote": true}),
        json!({"touched": [], "merged": [], "reference": written(3, 5)}),
        json!({"touched": [], "merged": [], "reference": written(6, 6), "overwrote": true}),
    ];
    assert_eq!(kept, expected);
}

/// A page at an `as_of` ahead of an overwrite serves the row as an erased one, by its id and on a plain page: the marker,
/// an empty rationale and the order that it had. The older word finds no row there, though it stood at that commit.
///
/// Rejects a snapshot that still tells the older text, and an older row that takes the newer order.
#[tokio::test]
async fn a_page_at_an_earlier_commit_serves_the_marker_of_an_overwritten_row() {
    let daemon = KernelDaemon::start().await;
    let alice = Host::open(&daemon, 21, Some("alice")).await;
    alice
        .send(refer("vesselthorn/41", 3, 4, &["larkmoss"]))
        .await;
    let ids = object_ids(&alice.page("larkmoss", DOMAIN).await);
    let earlier = daemon.tip();
    alice
        .send(refer("vesselthorn/41", 6, 5, &["brackenwell"]))
        .await;
    for mut members in [json!({"object_ids": ids}), json!({})] {
        members["as_of"] = json!(earlier);
        let page = alice.read(members).await;
        assert_eq!(object_ids(&page), ids);
        let row = &page["rows"][0];
        assert_eq!(row["decision"]["payload"], marker());
        assert_eq!(row["object"]["source_revision"], 4);
    }
    let page = json!({"matching": "larkmoss", "decisions_of": DOMAIN, "as_of": earlier});
    assert_eq!(alice.read(page).await["rows"], json!([]));
}

/// Two references whose fields join to one summary are read apart by their rationale, and a page is served for the digits
/// of a revision. A plain page holds a principal's references beside the memories, and none for another principal.
#[tokio::test]
async fn a_served_row_tells_its_fields_by_the_rationale_alone() {
    let daemon = KernelDaemon::start().await;
    let alice = Host::open(&daemon, 21, Some("alice")).await;
    let bob = Host::open(&daemon, 22, Some("bob")).await;
    alice
        .send(refer("apart", 4321, 1, &["larkmoss", "brackenwell"]))
        .await;
    alice
        .send(refer("joined", 2, 2, &["larkmoss\nbrackenwell"]))
        .await;
    let page = alice.page("larkmoss", DOMAIN).await;
    let summaries = [0, 1].map(|row| &page["rows"][row]["decision"]["payload"]["summary"]);
    assert_eq!(summaries, ["larkmoss\nbrackenwell"; 2]);
    let apart = (r#"["apart",4321,["larkmoss","brackenwell"]]"#.to_owned(), 1);
    let joined = (r#"["joined",2,["larkmoss\nbrackenwell"]]"#.to_owned(), 2);
    assert_eq!(references(&page), [joined, apart.clone()]);
    assert_eq!(references(&alice.page("4321", DOMAIN).await), [apart]);

    alice.send(insert("note", "note")).await;
    let domains = |page: &Value| -> Vec<String> {
        let rows = page["rows"].as_array().unwrap().iter();
        rows.map(|row| row["object"]["domain_id"].as_str().unwrap().to_owned())
            .collect()
    };
    let plain = domains(&alice.read(json!({})).await);
    assert_eq!(plain, ["memory", DOMAIN, DOMAIN]);
    assert_eq!(domains(&bob.read(json!({})).await), ["memory"]);
}

/// Two routes of one principal hand in one key at the orders 4 and 5 at once: another connection holds the store's write
/// lock while the first waits for it with the store's own writer in hand, and the second is let go behind that. So the
/// first commits first, in the one order and in the other, and the row ends at the order 5.
///
/// The store gives up a wait for that lock behind 5 s. So a round in which a loaded machine holds it for over 2 s is not
/// judged and is taken again, for at most 20 rounds in all.
///
/// Rejects an operation that compares the order in one transaction and writes in another: the second would have read
/// that nothing stands.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn of_two_hand_ins_at_once_the_higher_order_stands() {
    let daemon = KernelDaemon::start().await;
    let alice = Host::open(&daemon, 21, Some("alice")).await;
    let again = Host::open(&daemon, 22, Some("alice")).await;
    // The domain and the scope stand, so that the two meet at the key alone.
    alice.send(refer("cairnfold/7", 1, 1, &[])).await;
    let store = daemon.store();
    let longest = Duration::from_secs(2);
    let (mut judged, mut rounds) = (0, 0..20);
    while judged < 6 {
        let round = (rounds.next()).expect("6 of 20 rounds hold the lock for at most 2 s");
        let key = format!("vesselthorn/{round}");
        let orders = if judged % 2 == 0 { [4, 5] } else { [5, 4] };
        let gates = [(); 2].map(|()| Arc::new(Semaphore::new(0)));
        let submitted = Arc::new(AtomicUsize::new(0));
        let ask = async |host: &Host<'_>, order: i64, gate: &Arc<Semaphore>| {
            let operation = refer(&key, order, order, &["larkmoss"]);
            let name = format!("race-{round}-{order}");
            let mut request = commit_request(daemon.project(), &name, &name, vec![operation]);
            // The most that a commit can have: its time runs while the test holds it at the gate and behind the lock.
            request["deadline_ms"] = json!(30_000);
            let (gate, submitted) = (Arc::clone(gate), Arc::clone(&submitted));
            let unit = (daemon.handler())
                .dispatch_value_for_test_gated(host.route, request, gate, submitted);
            match unit.await {
                PreparedOutcome::Response(output) => output.json_for_test().unwrap().clone(),
                _ => panic!("no answer to {name}"),
            }
        };
        let hold = async {
            let writer = Connection::open(store.db_path_for_test()).unwrap();
            let held = Instant::now();
            let until = async |is_so: &dyn Fn() -> bool| {
                while !is_so() && held.elapsed() <= longest {
                    tokio::time::sleep(Duration::from_millis(1)).await;
                }
            };
            writer.execute_batch("BEGIN IMMEDIATE").unwrap();
            until(&|| submitted.load(Ordering::SeqCst) == 2).await;
            gates[0].add_permits(1);
            until(&|| !store.writer_is_free_for_test()).await;
            gates[1].add_permits(1);
            // Each waits a millisecond between two polls and the count is of both, so 10 more give the second, let go here,
            // the time to begin and to wait behind the first.
            let polls = store.writer_wait_polls_for_test();
            until(&|| store.writer_wait_polls_for_test() >= polls + 10).await;
            writer.execute_batch("ROLLBACK").unwrap();
            held.elapsed()
        };
        let (first, second, held) = tokio::join!(
            ask(&alice, orders[0], &gates[0]),
            ask(&again, orders[1], &gates[1]),
            hold
        );
        if held > longest {
            continue;
        }
        judged += 1;
        let expected = if orders == [4, 5] {
            [written(4, 4), written(5, 5)]
        } else {
            [written(5, 5), changed(5, 5)]
        };
        let answers = [&first["reference"], &second["reference"]];
        assert_eq!(answers, [&expected[0], &expected[1]], "{round}");
        let stands = alice.send(refer(&key, 1, 0, &[])).await;
        assert_eq!(stands["reference"], changed(5, 5));
    }
}

/// A project's delete takes the words of each principal's references. Behind it the order stands: a hand-in at it is
/// refused and one above it takes effect. A reference of the same principal in another project stands as it was.
///
/// Rejects a domain that the delete passes over, an order that goes with the text, and a delete by principal.
#[tokio::test]
async fn a_projects_delete_takes_the_references_and_leaves_the_order() {
    let daemon = KernelDaemon::start().await;
    let root = daemon.data_home();
    let alice = Host::open(&daemon, 21, Some("alice")).await;
    let bob = Host::open(&daemon, 22, Some("bob")).await;
    let words = ["vesselthorn", "larkmoss", "cairnfold", "juniperlode"];
    alice
        .send(refer("vesselthorn/41", 3, 4, &["larkmoss"]))
        .await;
    bob.send(refer("cairnfold/7", 1, 9, &["juniperlode"])).await;
    assert_eq!(standing_words(root, &words), words);
    let elsewhere = tempfile::tempdir().unwrap();
    let elsewhere = std::fs::canonicalize(elsewhere.path()).unwrap();
    let away = Host::open_at(&daemon, &elsewhere, 24, "test", Some("alice")).await;
    away.send(refer("thistlecairn", 2, 7, &["quillmarsh"]))
        .await;
    let stands = [(r#"["thistlecairn",2,["quillmarsh"]]"#.to_owned(), 7)];
    assert_eq!(references(&away.page("quillmarsh", DOMAIN).await), stands);
    let nobody = Host::open(&daemon, 23, None).await;
    let deleted = nobody.committed("delete", vec![delete()]).await;
    assert_eq!(
        (erased(&deleted), standing_words(root, &words)),
        (&done(), vec![])
    );
    assert_eq!(references(&away.page("quillmarsh", DOMAIN).await), stands);
    let kept = alice
        .send(refer("vesselthorn/41", 3, 4, &["larkmoss"]))
        .await;
    assert_eq!(kept["reference"], retired(4));
    assert_eq!(standing_words(root, &words), [""; 0]);
    let above = alice
        .send(refer("vesselthorn/41", 3, 5, &["larkmoss"]))
        .await;
    assert_eq!(above["reference"], written(3, 5));
    assert_eq!(references(&alice.page("larkmoss", DOMAIN).await).len(), 1);
    assert_eq!(
        bob.send(retire("cairnfold/7", 1)).await["reference"],
        retired(9)
    );
}

/// The daemon alone writes the domain and the ids of its rows. A caller's row in it, a caller's row of another domain
/// under the id of a reference, a caller's change or erase of one, and an artifact that names the domain or its source
/// kind are refused, and the reference stands. `reserved_rows.rs` of the gateway's tests holds each prefix.
#[tokio::test]
async fn no_other_operation_writes_or_erases_a_reference() {
    let daemon = KernelDaemon::start().await;
    let alice = Host::open(&daemon, 21, Some("alice")).await;
    alice
        .send(refer("vesselthorn/41", 3, 4, &["larkmoss"]))
        .await;
    let page = alice.page("larkmoss", DOMAIN).await;
    let object = &page["rows"][0]["object"];
    let held = object["object_id"].as_str().unwrap().to_owned();
    let digest = object["source_id"].as_str().unwrap();
    assert_eq!(
        (held.clone(), digest.len()),
        (format!("hrp_{digest}_0"), 64)
    );
    let decision = "SELECT COUNT(*) FROM decisions WHERE decision_id='hrd_'||substr(object_id,5)
                    AND object_id LIKE 'hrp@_%' ESCAPE '@'";
    assert_eq!(count(daemon.data_home(), decision), 1);
    let own = |object_id: &str, decision_id: &str, domain: &str| {
        let mut row = spec(object_id, 1, "a caller's words", "");
        row["decision_id"] = json!(decision_id);
        row["domain_id"] = json!(domain);
        row["principal_only"] = json!(true);
        json!({"op": "insert_decision", "spec": row})
    };
    let mut successor = own("free", "free", DOMAIN);
    successor["op"] = json!("supersede_decision");
    successor["replaced_object_id"] = json!(held);
    let tip = daemon.tip();
    for operation in [
        own("free", "free", DOMAIN),
        own(&held, "free", "memory"),
        successor,
        retire_decision(&held),
        json!({"op": "disposition", "object_id": held, "event": "mark_stale"}),
        erase(&held),
    ] {
        let sent = operation.to_string();
        let answer = alice.ask(operation).await;
        assert_eq!(
            state_reason(&answer),
            Some("invalid_input"),
            "{sent}: {answer}"
        );
    }
    for (at, field, value) in [
        ("domain", "domain_id", DOMAIN),
        ("kind", "source_kind", "host_reference"),
    ] {
        let mut begin = ingest_begin_request(daemon.project(), SESSION, at, b"text", 1);
        begin["request"][field] = json!(value);
        let answer = daemon.call_on(alice.route, begin).await;
        assert_eq!(
            state_reason(&answer),
            Some("invalid_input"),
            "{at}: {answer}"
        );
    }
    // Of a row that a route does not read it is told what it is told of none.
    let bob = Host::open(&daemon, 22, Some("bob")).await;
    for operation in [retire_decision(&held), erase(&held)] {
        let answer = bob.ask(operation).await;
        assert_eq!(state_reason(&answer), Some("not_found"), "{answer}");
    }
    assert_eq!(daemon.tip(), tip);
    assert_eq!(alice.page("larkmoss", DOMAIN).await["rows"], page["rows"]);
    // The same requests are taken where they name none of these.
    alice.send(own("free", "free", "memory")).await;
    let begin = ingest_begin_request(daemon.project(), SESSION, "free", b"text", 1);
    let answer = daemon.call_on(alice.route, begin).await;
    assert_eq!(state_kind(&answer), "available", "{answer}");
}

/// In a store where callers of an earlier build wrote rows under the ids that the domain's own row can take, live or
/// retired, that row takes the first id that none holds, and references are kept. Where all nine are held, a hand-in is
/// refused and writes nothing.
#[tokio::test]
async fn the_domains_row_passes_an_id_that_an_older_row_holds() {
    let ids = || {
        let further = (0..8).map(|number| format!("hrr_{number}"));
        std::iter::once("domain:host-references".to_owned()).chain(further)
    };
    for held in [2, 9] {
        let daemon = KernelDaemon::start().await;
        let older = daemon.store().commit(intent("older"), |envelope| {
            for id in ids().take(held) {
                envelope.insert_domain(kernel::DomainSpec {
                    domain_id: format!("of-{id}"),
                    object_id: id.clone(),
                    name: id.clone(),
                    source_kind: "fixture".to_owned(),
                    source_id: id,
                    source_revision: 1,
                    sensitivity: kernel::Sensitivity::Normal,
                })?;
            }
            Ok(String::new())
        });
        older.unwrap();
        let retired = daemon.store().commit(intent("retired"), |envelope| {
            envelope.retire_domain("domain:host-references")?;
            Ok(String::new())
        });
        retired.unwrap();
        let alice = Host::open(&daemon, 21, Some("alice")).await;
        let tip = daemon.tip();
        let answer = alice
            .ask(refer("vesselthorn/41", 3, 4, &["larkmoss"]))
            .await;
        if held == 9 {
            assert_eq!(state_reason(&answer), Some("already_exists"), "{answer}");
            assert_eq!(daemon.tip(), tip);
            continue;
        }
        assert_eq!(answer["reference"], written(3, 4));
        let sql =
            "SELECT COUNT(*) FROM domains WHERE domain_id='host-references' AND object_id='hrr_1'";
        assert_eq!(count(daemon.data_home(), sql), 1);
    }
}

/// A row that another writer laid under the id of a key's first row, as a caller of an earlier build could, is no
/// reference, live or retired: each operation on the key is refused, tells nothing of the row and leaves it as it is.
///
/// Rejects an operation that answers the row's order or its text as the key's, and one that overwrites or ends it.
#[tokio::test]
async fn a_row_of_another_writer_under_a_references_id_is_none() {
    for is_live in [true, false] {
        let daemon = KernelDaemon::start().await;
        let root = daemon.data_home();
        let alice = Host::open(&daemon, 21, Some("alice")).await;
        // The digest is of the JSON array of `<project>:principal:<term>` and the key; the term is worked by `sha256sum`
        // in the tests of a principal's records.
        let term = "87e9eb5ef64cbb861e3b6fdc4ccbc203a68960f1c4335dc2bbbed534c7a63fc5";
        let named = format!(
            r#"["{}:principal:{term}","vesselthorn/41"]"#,
            daemon.project_digest()
        );
        let id = format!("hrp_{}_0", sha256_hex(named.as_bytes()));
        let laid = daemon.store().commit(intent("laid"), |envelope| {
            let (_, scope) = ensure_route_scope(envelope, daemon.project())?;
            ensure_domain(envelope, DOMAIN)?;
            let mut row = decision_spec_in_domain(&id, &scope, DOMAIN, "DECISION", "larkmoss");
            row.payload.rationale = r#"["vesselthorn/41",3,["larkmoss"]]"#.to_owned();
            envelope.insert_decision(row)?;
            Ok(String::new())
        });
        laid.unwrap();
        if !is_live {
            let retired = daemon.store().commit(intent("retired"), |envelope| {
                envelope.retire_decision(&id)?;
                Ok(String::new())
            });
            retired.unwrap();
        }
        let stood = (daemon.tip(), payload(root, &id));
        for operation in [
            refer("vesselthorn/41", 3, 1, &["larkmoss"]),
            refer("vesselthorn/41", 3, 2, &["larkmoss"]),
            retire("vesselthorn/41", 3),
        ] {
            let answer = alice.ask(operation).await;
            let refused = json!({"state": {"kind": "invalid", "reason": "already_exists"}});
            assert_eq!(answer, refused, "{is_live}");
        }
        assert_eq!((daemon.tip(), payload(root, &id)), stood);
        let other = alice.send(refer("cairnfold/7", 3, 1, &[])).await;
        assert_eq!(other["reference"], written(3, 1));
    }
}

/// A reference is its principal's own. A route of another one and a route that names none read no row, by a matching page
/// or by its id, and one principal's key says nothing of another's, nor of its own in another project. The operations are
/// refused on a route that names none. A route whose memory is off reads none of its own either.
///
/// Rejects a row under the workspace's scope, and an id made of the key without the principal or without the project.
#[tokio::test]
async fn a_reference_is_read_on_a_route_of_its_principal_alone() {
    let daemon = KernelDaemon::start().await;
    let alice = Host::open(&daemon, 21, Some("alice")).await;
    let bob = Host::open(&daemon, 22, Some("bob")).await;
    let nobody = Host::open(&daemon, 23, None).await;
    alice
        .send(refer("vesselthorn/41", 3, 4, &["larkmoss"]))
        .await;
    let hers = object_ids(&alice.page("larkmoss", DOMAIN).await);
    assert_eq!(hers.len(), 1);
    let by_id = json!({
        "method": "kernel.read", "session_id": SESSION, "project_root": daemon.project(),
        "surface": "explicit_search", "gated": false, "object_ids": hers,
    });
    let read = daemon.call_on(alice.route, by_id.clone()).await;
    assert_eq!(object_ids(&read), hers);
    // No surface that a session is given without asking serves it, to its principal either.
    for surface in ["auto_inject", "auto_search"] {
        let mut automatic = by_id.clone();
        automatic["surface"] = json!(surface);
        let read = daemon.call_on(alice.route, automatic).await;
        assert_eq!(read["rows"], json!([]), "{surface}: {read}");
    }
    for other in [&bob, &nobody] {
        assert_eq!(
            references(&other.page("larkmoss vesselthorn", DOMAIN).await),
            []
        );
        let read = daemon.call_on(other.route, by_id.clone()).await;
        assert_eq!(read["rows"], json!([]), "{read}");
    }
    // The key is a spent one, whose receipt a later check would answer from.
    nobody
        .committed("spent", vec![insert("note", "note")])
        .await;
    let tip = daemon.tip();
    for operation in [
        refer("vesselthorn/41", 3, 5, &[]),
        retire("vesselthorn/41", 3),
    ] {
        let answer = nobody.commit("spent", vec![operation]).await;
        assert_eq!(state_reason(&answer), Some("invalid_input"), "{answer}");
    }
    let missing = bob.send(retire("vesselthorn/41", 3)).await;
    assert_eq!(
        (&missing["reference"], daemon.tip()),
        (&json!({"outcome": "missing"}), tip)
    );
    let his = bob
        .send(refer("vesselthorn/41", 1, 1, &["juniperlode"]))
        .await;
    assert_eq!(his["reference"], written(1, 1));
    assert_eq!(
        object_ids(&alice.page("larkmoss juniperlode", DOMAIN).await),
        hers
    );

    let elsewhere = tempfile::tempdir().unwrap();
    let elsewhere = std::fs::canonicalize(elsewhere.path()).unwrap();
    let away = Host::open_at(&daemon, &elsewhere, 24, "test", Some("alice")).await;
    let missing = away.send(retire("vesselthorn/41", 3)).await;
    assert_eq!(missing["reference"], json!({"outcome": "missing"}));
    let apart = away
        .send(refer("vesselthorn/41", 1, 1, &["juniperlode"]))
        .await;
    assert_eq!(apart["reference"], written(1, 1));
    assert_eq!(
        object_ids(&alice.page("larkmoss juniperlode", DOMAIN).await),
        hers
    );

    // The host's own seeding route commits where memory is off.
    let off = json!({"memory": {"enabled": false}});
    let daemon = KernelDaemon::start_with_project_config(Some(off)).await;
    let off = Host::open_at(&daemon, daemon.project(), 21, "cli", Some("alice")).await;
    off.send(refer("vesselthorn/41", 3, 4, &["larkmoss"])).await;
    assert_eq!(
        standing_words(daemon.data_home(), &["larkmoss"]),
        ["larkmoss"]
    );
    assert_eq!(off.page("larkmoss", DOMAIN).await["rows"], json!([]));
}

/// The classes that a caller asserts decide nothing of the row: under a taint that would make a caller's own row
/// sensitive, the reference is served as any.
#[tokio::test]
async fn a_callers_classes_decide_nothing_of_a_reference() {
    let daemon = KernelDaemon::start().await;
    let alice = Host::open(&daemon, 21, Some("alice")).await;
    let mut row = spec("note", 1, "larkmoss", "");
    row["principal_only"] = json!(true);
    for (key, operation, domain, served) in [
        (
            "note",
            json!({"op": "insert_decision", "spec": row}),
            "memory",
            "sensitive",
        ),
        (
            "reference",
            refer("vesselthorn/41", 3, 4, &["larkmoss"]),
            DOMAIN,
            "normal",
        ),
    ] {
        let mut request = commit_request(daemon.project(), key, key, vec![operation]);
        request["asserted_taint_class"] = json!("personal");
        let answer = daemon.call_on(alice.route, request).await;
        assert_eq!(state_kind(&answer), "available", "{answer}");
        let page = alice.page("larkmoss", domain).await;
        assert_eq!(page["rows"][0]["object"]["sensitivity"], served, "{page}");
    }
}

/// The id of a reference can be made of a guess of its key, so `kernel.eligibility.batch` tells a route that is not its
/// principal's of one that stands, of one that was replaced and of a retired one what it tells of an id never written,
/// whatever order is guessed. The principal's own route is told of the one that stands.
///
/// Rejects the verdicts that the Kernel gives ahead of the scope's.
#[tokio::test]
async fn no_verdict_tells_another_route_of_a_reference() {
    let daemon = KernelDaemon::start().await;
    let alice = Host::open(&daemon, 21, Some("alice")).await;
    let bob = Host::open(&daemon, 22, Some("bob")).await;
    let nobody = Host::open(&daemon, 23, None).await;
    for (key, order) in [
        ("vesselthorn/41", 4),
        ("vesselthorn/41", 5),
        ("cairnfold/7", 9),
    ] {
        alice.send(refer(key, 1, order, &["larkmoss"])).await;
    }
    alice.send(retire("cairnfold/7", 1)).await;
    let sql = "SELECT group_concat(object_id||' '||source_revision) FROM object_registry
               WHERE domain_id='host-references' AND object_kind='decision'";
    let rows: String = (kernel(daemon.data_home()).query_row(sql, [], |row| row.get(0))).unwrap();
    let rows = rows.split(',').map(|row| row.split_once(' ').unwrap());
    let mut asked: Vec<Value> = rows
        .flat_map(|(id, order)| {
            let order: i64 = order.parse().unwrap();
            [order, order + 1].map(|order| candidate(id, order))
        })
        .collect();
    assert_eq!(asked.len(), 6);
    asked.push(candidate(&format!("hrp_{}_0", "0".repeat(64)), 1));
    // Rows that a caller of an earlier build wrote in the project. Of the one whose id begins otherwise each route is told.
    let older = ["hrd_older", "hrr_older", "older"];
    let laid = daemon.store().commit(intent("older"), |envelope| {
        let (_, scope) = ensure_route_scope(envelope, daemon.project())?;
        ensure_domain(envelope, "memory")?;
        for id in older {
            let row = decision_spec_in_domain(id, &scope, "memory", "DECISION", "older");
            envelope.insert_decision(row)?;
        }
        Ok(String::new())
    });
    laid.unwrap();
    asked.extend(older.map(|id| candidate(id, 2)));
    let told = async |host: &Host<'_>| {
        let request = json!({
            "method": "kernel.eligibility.batch", "session_id": SESSION, "project_root": host.root,
            "destination": "local", "candidates": asked,
        });
        let answer = daemon.call_on(host.route, request).await;
        answer["verdicts"].clone()
    };
    // The one that stands is the newest hand-in's, asked at its order.
    let live = object_ids(&alice.page("larkmoss", DOMAIN).await).remove(0);
    let expected = |own: bool| -> Value {
        let verdicts = asked.iter().map(|asked| {
            let (id, order) = (&asked["object_id"], &asked["source_revision"]);
            let verdict = if id == "older" {
                "stale"
            } else if own && *id == *live && *order == 5 {
                "ok"
            } else {
                "retracted"
            };
            json!({"object_id": id, "verdict": verdict})
        });
        verdicts.collect()
    };
    for other in [&bob, &nobody] {
        assert_eq!(told(other).await, expected(false));
    }
    assert_eq!(told(&alice).await, expected(true));
    assert!(expected(true) != expected(false), "{live} is asked for");
}

/// A key or a field in which the store's scanner finds a secret is refused, with nothing written, so that no page
/// returns a masked key. So are two fields of which each is clean, where the scanner finds one in the text of both, and a
/// key and a field, where it finds one in the rationale alone. The refusal is given ahead of the receipt of a spent key.
/// The controls are the parts of the two pairs, each apart.
#[tokio::test]
async fn a_reference_that_the_store_would_mask_is_refused() {
    let daemon = KernelDaemon::start().await;
    let root = daemon.data_home();
    let alice = Host::open(&daemon, 21, Some("alice")).await;
    let secret = ["Zx9", "!kq7", "lantern"].concat();
    let masked = format!("GPG_PASSPHRASE={secret}");
    alice.committed("spent", vec![insert("note", "note")]).await;
    let tip = daemon.tip();
    for operation in [
        refer(&masked, 1, 1, &["larkmoss"]),
        refer("vesselthorn/41", 1, 1, &["larkmoss", &masked]),
        refer("vesselthorn/41", 1, 1, &["DB_PASSWORD=", &secret]),
        refer("DB_PASSWORD=", 1, 1, &[&secret]),
    ] {
        for key in ["fresh", "spent"] {
            let answer = alice.commit(key, vec![operation.clone()]).await;
            assert_eq!(
                answer["state"],
                json!({"kind": "invalid", "reason": "invalid_input"})
            );
        }
    }
    assert_eq!(
        (daemon.tip(), standing_words(root, &["larkmoss"])),
        (tip, vec![])
    );
    assert_eq!(standing_words(root, &[&secret]), [""; 0]);
    for (order, field) in [(1, "DB_PASSWORD="), (2, &secret)] {
        let answer = alice
            .send(refer("vesselthorn/41", 1, order, &[field]))
            .await;
        assert_eq!(answer["reference"], written(1, order));
    }
    let answer = alice.send(refer("DB_PASSWORD=", 1, 1, &[])).await;
    assert_eq!(answer["reference"], written(1, 1));
}

/// Each bound with the value at it and the value behind it, and the shapes of a commit that no reference stands in. A
/// refusal is given ahead of the receipt, also under a key that a commit has spent, and writes nothing.
#[tokio::test]
async fn a_reference_outside_its_bounds_is_refused_ahead_of_the_receipt() {
    let daemon = KernelDaemon::start().await;
    let alice = Host::open(&daemon, 21, Some("alice")).await;
    let most = (1_i64 << 53) - 1;
    let (long, wide) = ("k".repeat(512), "f".repeat(512));
    let sixteen = [""; 16];
    alice.send(refer(&long, most, most, &[&wide])).await;
    alice.send(refer("k", 0, 0, &sixteen)).await;
    for (key, value) in [(&*long, most), ("k", 0)] {
        let answer = alice.send(retire(key, value)).await;
        assert_eq!(answer["reference"], retired(value));
    }
    alice.committed("spent", vec![insert("note", "note")]).await;
    let tip = daemon.tip();
    let good = || refer("k", 1, 1, &[]);
    for operations in [
        vec![refer("", 1, 1, &[])],
        vec![refer(&format!("{long}k"), 1, 1, &[])],
        vec![refer(&"\u{e9}".repeat(257), 1, 1, &[])],
        vec![refer("k", -1, 1, &[])],
        vec![refer("k", most + 1, 1, &[])],
        vec![refer("k", 1, -1, &[])],
        vec![refer("k", 1, most + 1, &[])],
        vec![refer("k", 1, 1, &[""; 17])],
        vec![refer("k", 1, 1, &[&wide, "f"])],
        vec![retire("", 1)],
        vec![retire(&format!("{long}k"), 1)],
        vec![retire("k", -1)],
        vec![retire("k", most + 1)],
        vec![good(), good()],
        vec![good(), insert("other", "other")],
        vec![retire_decision("note"), retire("k", 0)],
    ] {
        for key in ["fresh", "spent"] {
            let answer = alice.commit(key, operations.clone()).await;
            assert_eq!(
                state_reason(&answer),
                Some("invalid_input"),
                "{operations:?}: {answer}"
            );
        }
    }
    for operation in [good(), retire("k", 0)] {
        let mut preview = commit_request(daemon.project(), "fresh", "fresh", vec![operation]);
        preview["preview"] = json!(true);
        let answer = daemon.call_on(alice.route, preview).await;
        assert_eq!(state_reason(&answer), Some("invalid_input"));
    }
    // The request's own source kind is one that every caller has, and neither that of the rows nor an unknown one.
    for source_kind in ["host_reference", "larkmoss"] {
        let mut request = commit_request(daemon.project(), "fresh", "fresh", vec![good()]);
        request["source_kind"] = json!(source_kind);
        let answer = daemon.call_on(alice.route, request).await;
        assert_eq!(state_reason(&answer), Some("invalid_input"));
    }
    // A body is malformed where a member is none that the operations have, is missing, or is of another type.
    let changed = |mut operation: Value, member: &str, value: Value| {
        operation[member] = value;
        operation
    };
    let without = |mut operation: Value, member: &str| {
        assert!(operation.as_object_mut().unwrap().remove(member).is_some());
        operation
    };
    let mut malformed = Vec::new();
    for (operation, members) in [
        (good(), &["key", "revision", "order", "fields"][..]),
        (retire("k", 0), &["key", "revision"]),
    ] {
        malformed.push(changed(operation.clone(), "principal", json!("bob")));
        for member in members {
            malformed.push(without(operation.clone(), member));
            malformed.push(changed(operation.clone(), member, json!(true)));
        }
        for number in [json!(1.5), json!(1_u64 << 63)] {
            malformed.push(changed(operation.clone(), "revision", number));
        }
    }
    malformed.push(changed(good(), "fields", json!([1])));
    for operation in malformed {
        let sent = operation.to_string();
        let request = commit_request(daemon.project(), "fresh", "fresh", vec![operation]);
        match daemon.outcome_on(alice.route, request).await {
            PreparedOutcome::Error { code, .. } => assert_eq!(code, "invalid_params", "{sent}"),
            _ => panic!("taken: {sent}"),
        }
    }
    assert_eq!(daemon.tip(), tip);
}
