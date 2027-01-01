//! What a `write` of the gateway leaves in the store of the fixture daemon, and what it answers: under each cause of a
//! refusal, sent again, behind an erase, and beside the product's own capture and memory tool.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use portable_contract::{BindRequest, Operation, Request, WriteRequest, decode_request};
use portable_gateway::{
    CallFailed, Commit, Daemon as Seam, Gateway, MemoryAct, MemoryOrder, RecordErase, Route, Rows,
    SeedMemory, SeedStanding, SeedStatement, Unreachable, Wire, seed_as,
};
use rusqlite::config::DbConfig;
use rustix::process::Signal;
use serde_json::{Value, json};

use super::captured::{REPORTED, STATED, capture_for, found};
use super::find::find_request;
use super::label::{disposition, read_request};
use super::memory_off::{OFF, ON, checkout, end, project_tier, switch_memory, user_tier};
use super::own::flagged;
use super::process::started;
use super::read::supersede;
use super::support::gateway_process::{self, WAIT};
use super::write_receipts::named_route;
use super::{ALPHA_ROOT, Daemon, bind_request, decoded, handle_of, insert_decision, mapped};
use super::{Unhurried, request_json, start};

pub(super) const WORKSPACE: &str = "ws-alpha";

/// A key and a revision, as an answer names them.
pub(super) type Pair = (String, u64);

/// The Bind of a binding of version 2 that may write.
pub(super) fn writing(workspace: &str, principal: &str, host_session: &str) -> BindRequest {
    let mut request = BindRequest {
        host_session: host_session.to_owned(),
        ..bind_request("b-1", &[2], workspace, principal)
    };
    request.operations.push("write".to_owned());
    request
}

/// A gateway bound to write, whose clock stands still, so that no work of the fixture spends a budget.
pub(super) struct Writer<D: Seam = Unhurried> {
    pub(super) gateway: Gateway<D>,
    pub(super) handle: String,
}

impl Writer {
    pub(super) async fn bound(daemon: &Daemon, principal: &str, host_session: &str) -> Self {
        let request = writing(WORKSPACE, principal, host_session);
        Self::of(daemon.unhurried(), &request).await
    }
}

impl<D: Seam> Writer<D> {
    pub(super) async fn of(gateway: Gateway<D>, request: &BindRequest) -> Self {
        let mut gateway = gateway.with_clock(start);
        let handle = handle_of(&gateway.bind(request).await);
        Self { gateway, handle }
    }

    /// The keys that a `complete` Find of `query` answers.
    pub(super) async fn found(&self, query: &str) -> Vec<String> {
        found(&self.gateway, &self.handle, query).await
    }

    /// The answer to the write `write_id` of `form`, less its request id.
    pub(super) async fn write(&self, write_id: &str, form: Value) -> Value {
        self.write_within(write_id, form, 5000).await
    }

    pub(super) async fn write_within(&self, write_id: &str, form: Value, deadline: u32) -> Value {
        let request = write_request(&self.handle, write_id, form, deadline);
        let answer = self.gateway.write(&request, start()).await;
        let mut answer = serde_json::to_value(answer).unwrap();
        assert_eq!(
            answer.as_object_mut().unwrap().remove("request_id"),
            Some(json!("w-1"))
        );
        answer
    }

    /// The answer to a Read of `pair`, less its request id.
    pub(super) async fn read(&self, (key, revision): &Pair) -> Value {
        let request = read_request(&self.handle, key, *revision);
        let answer = self.gateway.read(&request, start()).await;
        let mut answer = serde_json::to_value(answer).unwrap();
        answer.as_object_mut().unwrap().remove("request_id");
        answer
    }
}

/// The request `w-1` of the write `write_id` under `handle`, as its line decodes.
pub(super) fn write_request(
    handle: &str,
    write_id: &str,
    form: Value,
    deadline_ms: u32,
) -> WriteRequest {
    let mut body = json!({"request_id": "w-1", "handle": handle, "source": "memory",
        "write_id": write_id, "deadline_ms": deadline_ms});
    let form = form.as_object().expect("a form").clone();
    body.as_object_mut().unwrap().extend(form);
    match decode_request(json!({"write": body}).to_string().as_bytes()) {
        Ok(Request::Write(request)) => request,
        other => panic!("no `write`: {other:?}"),
    }
}

fn content(summary: &str) -> Value {
    json!({"category": "DECISION", "summary": summary, "rationale": "a copper reason"})
}

pub(super) fn put(summary: &str) -> Value {
    json!({"put": {"content": content(summary)}})
}

pub(super) fn correct((key, revision): &Pair, summary: &str) -> Value {
    json!({"correct": {"key": key, "revision": revision, "content": content(summary)}})
}

pub(super) fn retire((key, revision): &Pair) -> Value {
    json!({"retire": {"key": key, "revision": revision}})
}

pub(super) fn named(outcome: &str, (key, revision): &Pair) -> Value {
    json!({"outcome": outcome, "key": key, "revision": revision})
}

pub(super) fn said(outcome: &str) -> Value {
    json!({"outcome": outcome})
}

pub(super) fn refused(refusal: &str) -> Value {
    json!({"refusal": refusal})
}

/// The pair of a `written` answer.
pub(super) fn pair_of(answer: &Value) -> Pair {
    assert_eq!(answer["outcome"], "written", "{answer}");
    let key = answer["key"].as_str().expect("a key").to_owned();
    (key, answer["revision"].as_u64().expect("a revision"))
}

pub(super) fn next((key, revision): &Pair) -> Pair {
    (key.clone(), revision + 1)
}

/// The kernel's store of the running daemon, to read what a write left there.
fn store(daemon: &Daemon) -> rusqlite::Connection {
    let only_reads = rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY;
    rusqlite::Connection::open_with_flags(daemon.kernel_file(), only_reads).unwrap()
}

/// That store for a change beside the kernel's own writes. A store that does not stand there is made by no open.
fn store_to_change(daemon: &Daemon) -> rusqlite::Connection {
    let existing = rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE;
    let store = rusqlite::Connection::open_with_flags(daemon.kernel_file(), existing).unwrap();
    // The triggers of `object_registry` take no change of a source kind.
    let triggers = DbConfig::SQLITE_DBCONFIG_ENABLE_TRIGGER;
    assert!(!store.set_db_config(triggers, false).unwrap());
    store
}

/// The commits that the store holds, whichever memory is off.
pub(super) fn commits(daemon: &Daemon) -> i64 {
    let count = "SELECT COUNT(*) FROM commit_log";
    let count = store(daemon).query_row(count, [], |row| row.get(0));
    count.unwrap()
}

/// The stored actors of the commits that `write`s made, in their order.
fn actors(daemon: &Daemon) -> Vec<String> {
    let store = store(daemon);
    let of_writes =
        "SELECT actor FROM commit_log WHERE cause = 'portable_write' ORDER BY commit_seq";
    let mut rows = store.prepare(of_writes).unwrap();
    let actors = rows.query_map([], |row| row.get(0)).unwrap();
    actors.map(Result::unwrap).collect()
}

/// An operator's `act` on the workspace of these tests, as `eidnara-host workspace` sends it.
pub(super) async fn order(daemon: &Daemon, act: MemoryAct) {
    let order = MemoryOrder {
        act,
        workspace: WORKSPACE.to_owned(),
        directory: None,
        operator: "an operator".to_owned(),
    };
    order.send(&daemon.config()).await.expect("the act");
}

/// Sets a column of the one row of a table that `at` names by the object id `id`.
fn plant(daemon: &Daemon, id: &str, [table, column, at]: [&str; 3], value: &str) {
    let update = format!("UPDATE {table} SET {column} = ?1 WHERE {at} = ?2");
    assert_eq!(
        store_to_change(daemon)
            .execute(&update, [value, id])
            .unwrap(),
        1
    );
}

/// Protects the record of the object `id` as an accepted statement protects one, by the class of its admission.
pub(super) fn protect(daemon: &Daemon, id: &str) {
    let set = "UPDATE admission_decisions SET source_class = 'explicit_user', taint_class = 'user_explicit' \
               WHERE subject_object_id = ?1";
    assert_eq!(store_to_change(daemon).execute(set, [id]).unwrap(), 1);
}

/// The object id of the one live memory whose summary is `summary`, whoever may read it.
pub(super) fn object_of(daemon: &Daemon, summary: &str) -> String {
    let query = "SELECT o.object_id FROM decisions d JOIN object_registry o ON o.object_id = d.object_id \
                 WHERE o.domain_id = 'memory' AND o.invalidated_commit_seq IS NULL \
                 AND json_extract(CAST(d.decision_payload AS TEXT), '$.summary') = ?1";
    let object = store(daemon).query_one(query, [summary], |row| row.get(0));
    object.unwrap_or_else(|error| panic!("no one row of {summary:?}: {error}"))
}

/// R3: a `write` that its binding does not allow answers `denied` for a written, a retired and an unwritten key, under a
/// spent and a new `write_id`, in one answer, and the daemon's store takes no commit. The write behind them is the control
/// of the count.
#[tokio::test]
async fn a_denied_write_moves_no_commit_whatever_it_names() {
    let daemon = Daemon::start().await;
    let writer = Writer::bound(&daemon, "p-1", "s-1").await;
    let kept = pair_of(&writer.write("kept", put("a velvet harbor")).await);
    let gone = pair_of(&writer.write("gone", put("a paper lantern")).await);
    pair_of(&writer.write("gone-again", retire(&gone)).await);
    let unwritten = ("unwritten".to_owned(), 1);
    let tip = daemon.tip().await;

    let with = |change: &dyn Fn(&mut BindRequest)| {
        let mut request = writing(WORKSPACE, "p-1", "s-1");
        change(&mut request);
        request
    };
    let sources = |names: &[&str]| names.iter().map(|name| name.to_string()).collect();
    let version_1 = with(&|bind| bind.versions = vec![1]);
    let not_listed = with(&|bind| bind.operations.retain(|word| word != "write"));
    let no_memory = with(&|bind| bind.sources = sources(&["team"]));
    let allowed = with(&|bind| bind.sources = sources(&["memory", "team", "host_records"]));
    for (bind, source, handle) in [
        (Some(&version_1), "memory", None),
        (Some(&not_listed), "memory", None),
        (Some(&no_memory), "memory", None),
        (Some(&no_memory), "team", None),
        (Some(&allowed), "team", None),
        (Some(&allowed), "host_records", None),
        (Some(&allowed), "memory", Some("another-handle")),
        (None, "memory", Some("another-handle")),
    ] {
        let mut gateway = daemon.gateway();
        let bound = match bind {
            Some(bind) => {
                let bound = handle_of(&gateway.bind(bind).await);
                let binding = gateway.binding(&bound).unwrap();
                let is_taken = handle.is_some();
                assert_eq!(binding.allows(source, Operation::Write), is_taken);
                bound
            }
            None => String::new(),
        };
        let mut forms = vec![put("a velvet harbor")];
        for pair in [&kept, &gone, &unwritten] {
            forms.extend([correct(pair, "a velvet harbor"), retire(pair)]);
        }
        let ids = ["kept", "new"];
        for (form, write_id) in (forms.iter()).flat_map(|form| ids.map(|id| (form, id))) {
            let mut request = write_request(handle.unwrap_or(&bound), write_id, form.clone(), 5000);
            request.source = source.to_owned();
            let answer = json!(gateway.write(&request, Instant::now()).await);
            let denied = json!({"request_id": "w-1", "outcome": "denied"});
            assert_eq!(answer, denied, "{source} {request:?}");
        }
        gateway.close().await;
    }
    assert_eq!(daemon.tip().await, tip);
    pair_of(&writer.write("new", put("a third text")).await);
    assert_eq!(daemon.tip().await, tip + 1);
}

/// R5: what the store holds of a record that a `put` started, less its texts, ids and times, equals what it holds of the
/// one that the memory tool's `create` started, but for the producer's audit words and the author. The fixture sends the
/// `create` as the plugin's own tests hold the tool to it. The kinds and classes
/// are named here, so a change of both fails too.
#[tokio::test]
async fn a_put_is_stored_as_the_memory_tools_create_is() {
    let daemon = Daemon::start().await;
    let writer = Writer::bound(&daemon, "p-1", "s-1").await;
    daemon.plugin_put(Path::new(ALPHA_ROOT), "tool-made").await;
    let (key, _) = pair_of(&writer.write("made", put("a velvet harbor")).await);
    let stored = |id: &str| -> Vec<String> {
        let columns = "c.producer, o.domain_id, o.source_kind, o.source_id, o.source_revision, o.sensitivity_class, \
             d.scope_id, a.source_class, a.taint_class, a.event_kind, a.maturity, a.effective_maturity, \
             a.disposition, a.visibility, a.outcome, a.reason, a.sensitivity_class";
        let query = format!(
            "SELECT {columns} FROM object_registry o JOIN commit_log c ON c.commit_seq = o.created_commit_seq \
             JOIN decisions d ON d.object_id = o.object_id \
             JOIN admission_decisions a ON a.subject_object_id = o.object_id WHERE o.object_id = ?1"
        );
        let text = |row: &rusqlite::Row<'_>, at| {
            let value: rusqlite::types::Value = row.get(at)?;
            Ok(format!("{value:?}"))
        };
        let row = store(&daemon).query_one(&query, [id], |row| {
            (0..17)
                .map(|at| text(row, at))
                .collect::<rusqlite::Result<_>>()
        });
        row.expect("one row of one admission")
    };
    let (tool, contract) = (stored("tool-made"), stored(&key));
    assert_eq!(contract, tool);
    for (at, word) in [
        (0, "plugin"),
        (1, "memory"),
        (2, "assistant"),
        (3, "eidnara_memory"),
    ] {
        assert_eq!(contract[at], format!("Text({word:?})"));
    }
    assert_eq!(
        contract[7..9],
        ["Text(\"model_inference\")", "Text(\"assistant_inference\")"]
    );
    let read = writer.read(&(key, 1)).await;
    let provenance = json!({"source_kind": "assistant", "lineage": "eidnara_memory", "label": "inferred",
        "scope": "workspace", "author": "p-1"});
    assert_eq!(read["provenance"], provenance);
}

/// R4, R7: a write sent again answers as the first did, in each form, with another deadline and from another host session:
/// behind a later correction, behind the retirement and behind a killed daemon. Other members under its `write_id` are
/// refused, whichever form they take, another principal's write of the same `write_id` is a record of its own, and of all
/// that nothing but the last commits.
#[tokio::test]
async fn a_write_sent_again_answers_as_the_first_did_whatever_became_of_its_record() {
    let mut daemon = Daemon::start().await;
    let writer = Writer::bound(&daemon, "p-1", "s-1").await;
    let first = pair_of(&writer.write("put", put("a velvet harbor")).await);
    let (second, third) = (next(&first), next(&next(&first)));
    let sends = [
        ("put", put("a velvet harbor"), &first),
        ("correct", correct(&first, "a velvet quay"), &second),
        ("later", correct(&second, "a velvet pier"), &third),
        ("retire", retire(&third), &third),
    ];
    for at in 1..sends.len() {
        let (write_id, form, pair) = &sends[at];
        let answer = writer.write(write_id, form.clone()).await;
        assert_eq!(answer, named("written", pair), "{write_id}");
        let tip = daemon.tip().await;
        let later = Writer::bound(&daemon, "p-1", &format!("s-{at}-later")).await;
        for (write_id, form, pair) in &sends[..=at] {
            let again = later.write_within(write_id, form.clone(), 2500).await;
            assert_eq!(again, named("written", pair), "{write_id} behind {at}");
            for other in [
                put("a woollen harbor"),
                correct(&first, "a woollen quay"),
                correct(&third, "a velvet quay"),
                retire(&first),
            ] {
                let answer = later.write(write_id, other).await;
                assert_eq!(answer, refused("write_id_reused"), "{write_id} behind {at}");
            }
        }
        assert_eq!(daemon.tip().await, tip, "a write sent again wrote");
    }

    daemon.fixture.kill();
    let daemon = Daemon::start_over(daemon._state).await;
    let tip = daemon.tip().await;
    let writer = Writer::bound(&daemon, "p-1", "s-2").await;
    for (write_id, form, pair) in &sends {
        let again = writer.write(write_id, form.clone()).await;
        assert_eq!(again, named("written", pair), "{write_id} behind a restart");
    }
    assert_eq!(writer.found("velvet").await, [""; 0]);
    assert_eq!(daemon.tip().await, tip);
    let other = Writer::bound(&daemon, "p-2", "s-2").await;
    let theirs = pair_of(&other.write("put", put("a velvet harbor")).await);
    assert_ne!(theirs.0, first.0);
    assert_eq!(writer.found("velvet").await, [&*theirs.0]);
    assert_eq!(daemon.tip().await, tip + 1);
}

/// The prototype of the outside seat h499. A `write` that names a basis takes effect only while each pair of it is
/// current: behind a correction of one of them a `put`, a `correct` and a `retire` answer `changed` with the pair that
/// stands, wherever the list names the old pair, and commit nothing, and over the pair that stands each is written. A
/// retired record and a key never written in a basis answer `missing`. The write's own pair is judged as it was: a
/// `correct` of an old pair over a current basis answers `changed` with its own record's pair. A write sent again is
/// answered from its receipt also once its basis has moved, and its `write_id` over another basis, or over none, is
/// another write. A mark on a record of the basis is no part of a pair and stops no write. The expected answers are
/// this comment's, worked from the pairs that the writes ahead of each answered.
#[tokio::test]
async fn a_write_over_a_basis_takes_effect_only_while_each_pair_of_it_is_current() {
    let daemon = Daemon::start().await;
    let writer = Writer::bound(&daemon, "p-1", "s-1").await;
    let first = pair_of(&writer.write("a", put("a velvet harbor")).await);
    let second = pair_of(&writer.write("b", put("a woollen quay")).await);
    let both = over(&[&first, &second], put("a copper pier"));
    let made = pair_of(&writer.write("c", both.clone()).await);
    assert_eq!(writer.found("pier").await, [&*made.0]);

    let other = Writer::bound(&daemon, "p-1", "s-2").await;
    let stands = next(&first);
    let corrected = other.write("a2", correct(&first, "a velvet wharf"));
    assert_eq!(corrected.await, named("written", &stands));
    let tip = daemon.tip().await;
    for (write_id, form) in [
        ("d", put("an iron pier")),
        ("e", correct(&second, "an iron quay")),
        ("f", retire(&made)),
    ] {
        for basis in [[&first, &second], [&second, &first]] {
            let answer = writer.write(write_id, over(&basis, form.clone())).await;
            assert_eq!(answer, named("changed", &stands), "{write_id}");
        }
    }
    // The write's own pair, over a basis that is current.
    let own = over(&[&stands], correct(&first, "an iron harbor"));
    assert_eq!(writer.write("g", own).await, named("changed", &stands));
    assert_eq!(
        daemon.tip().await,
        tip,
        "a write that was told `changed` wrote"
    );
    assert_eq!(writer.found("iron").await, [""; 0]);

    // The first write, sent again behind the correction of its basis, and its `write_id` over another basis and none.
    assert_eq!(writer.write("c", both).await, named("written", &made));
    for form in [
        over(&[&stands, &second], put("a copper pier")),
        put("a copper pier"),
    ] {
        assert_eq!(writer.write("c", form).await, refused("write_id_reused"));
    }
    assert_eq!(daemon.tip().await, tip);

    // Over the pairs that stand, behind a person's mark on one of them.
    let mark = vec![disposition(&second.0, "mark_stale")];
    daemon.commit(Path::new(ALPHA_ROOT), "mark", mark).await;
    assert_eq!(
        writer.read(&second).await["provenance"]["label"],
        "outdated"
    );
    let current = [&stands, &second];
    let put_over = over(&current, put("an iron pier"));
    let pier = pair_of(&writer.write("d2", put_over).await);
    let correct_over = over(&current, correct(&second, "an iron quay"));
    let quay = writer.write("e2", correct_over).await;
    assert_eq!(quay, named("written", &next(&second)));
    let retire_over = over(&[&stands, &next(&second)], retire(&made));
    assert_eq!(
        writer.write("f2", retire_over).await,
        named("written", &made)
    );
    assert_eq!(daemon.tip().await, tip + 4);
    assert_eq!(writer.found("pier").await, [&*pier.0]);

    // A record that was retired, and a key never written.
    let unwritten = ("unwritten".to_owned(), 1);
    for gone in [&made, &unwritten] {
        let answer = writer.write("h", over(&[&stands, gone], put("a tin pier")));
        assert_eq!(answer.await, said("missing"));
    }
    assert_eq!(daemon.tip().await, tip + 4);
}

/// `form` with `pairs` as its basis.
fn over(pairs: &[&Pair], mut form: Value) -> Value {
    let pair = |(key, revision): &&Pair| json!({"key": key, "revision": revision});
    form["basis"] = Value::Array(pairs.iter().map(pair).collect());
    form
}

/// What lands in the store between the reading of a write's basis and its commit.
enum Lands {
    /// A person's mark on this object.
    Mark(String),
    /// A correction of this object, the head of a record at its first revision.
    Correction(String),
    /// A fold of the first object into the second, a live record at its third revision with this summary: a survivor
    /// stands at a later revision than the record folded into it.
    Fold(String, String, &'static str),
}

/// A seam that lets one change land, once, when the gateway sends a commit that carries tokens: behind the reading of a
/// write's basis and ahead of the commit that rests on it. It counts the commits that carry tokens.
struct AheadOfTheCommit<'a> {
    wire: Wire,
    daemon: &'a Daemon,
    lands: Arc<Mutex<Option<Lands>>>,
    commits: Arc<AtomicUsize>,
}

impl Seam for AheadOfTheCommit<'_> {
    type Route = Route;

    async fn open(
        &self,
        root: &Path,
        session: &str,
        principal: Option<&str>,
    ) -> Result<Route, Unreachable> {
        self.wire.open(root, session, principal).await
    }

    async fn read(&self, on: &Route, rows: Rows<'_>, _: Duration) -> Result<Vec<u8>, CallFailed> {
        self.wire.read(on, rows, WAIT).await
    }

    async fn chain(&self, on: &Route, ids: &[&str], _: Duration) -> Result<Vec<u8>, CallFailed> {
        self.wire.chain(on, ids, WAIT).await
    }

    async fn commit(&self, on: &Route, it: Commit<'_>, _: Duration) -> Result<Vec<u8>, CallFailed> {
        if !it.tokens.is_empty() {
            self.commits.fetch_add(1, Ordering::SeqCst);
            let lands = self.lands.lock().unwrap().take();
            let alpha = Path::new(ALPHA_ROOT);
            match lands {
                Some(Lands::Mark(id)) => {
                    let mark = vec![disposition(&id, "mark_stale")];
                    self.daemon.commit(alpha, "a mark between", mark).await;
                }
                Some(Lands::Correction(id)) => {
                    let correction = vec![supersede(&id, "corrected-between", "a tin wharf", 2)];
                    let key = "a correction between";
                    self.daemon.commit(alpha, key, correction).await;
                }
                Some(Lands::Fold(folded, survivor, summary)) => {
                    let fold = vec![supersede(&folded, &survivor, summary, 3)];
                    self.daemon.commit(alpha, "a fold between", fold).await;
                }
                None => {}
            }
        }
        self.wire.commit(on, it, WAIT).await
    }
}

/// The prototype of the outside seat h499, at the one moment that no client rule reaches: a change that lands behind the
/// reading of a write's basis and ahead of its commit. A correction of a record of the basis there is refused by the
/// daemon's check of the tokens, inside the commit: the gateway had read the pair as current and sent its commit, and
/// the write still answers `changed` with the pair that stands and stores nothing. A gateway that judged the basis by
/// its own reading alone would store the record here. A fold of a record of the basis into another live record there is
/// told in the same way, with the survivor's key and revision, which are not the pair's. A person's mark there is no
/// part of a pair and stops no write: the record is written, with the mark beside it. The store's tip moves by the
/// change that landed and, behind the mark, by the write.
#[tokio::test]
async fn a_change_between_the_reading_of_a_basis_and_the_commit_is_told_or_passed_over() {
    let daemon = Daemon::start().await;
    let plain = Writer::bound(&daemon, "p-1", "s-1").await;
    let first = pair_of(&plain.write("a", put("a velvet harbor")).await);
    let second = pair_of(&plain.write("b", put("a woollen quay")).await);
    let racing = async |lands: Lands, session: &str| {
        let lands = Arc::new(Mutex::new(Some(lands)));
        let commits = Arc::new(AtomicUsize::new(0));
        let seam = AheadOfTheCommit {
            wire: Wire::at(daemon.fixture.connection_file().as_ref()),
            daemon: &daemon,
            lands: Arc::clone(&lands),
            commits: Arc::clone(&commits),
        };
        let gateway = Gateway::with_daemon(daemon.config(), seam);
        let writer = Writer::of(gateway, &writing(WORKSPACE, "p-1", session)).await;
        (writer, lands, commits)
    };

    let tip = daemon.tip().await;
    let (writer, lands, _) = racing(Lands::Mark(second.0.clone()), "s-mark").await;
    let form = over(&[&first, &second], put("a tin pier"));
    let pier = pair_of(&writer.write("m", form).await);
    assert!(lands.lock().unwrap().is_none(), "the mark landed");
    assert_eq!(plain.read(&second).await["provenance"]["label"], "outdated");
    assert_eq!(plain.found("pier").await, [&*pier.0]);
    assert_eq!(daemon.tip().await, tip + 2);

    let (writer, lands, commits) = racing(Lands::Correction(first.0.clone()), "s-correct").await;
    let form = over(&[&first, &second], put("a zinc pier"));
    let stands = next(&first);
    assert_eq!(writer.write("c", form).await, named("changed", &stands));
    assert!(lands.lock().unwrap().is_none(), "the correction landed");
    assert_eq!(commits.load(Ordering::SeqCst), 1);
    assert_eq!(plain.found("zinc").await, [""; 0]);
    assert_eq!(daemon.tip().await, tip + 3);
    let read = plain.read(&stands).await;
    assert_eq!(read["content"]["summary"], "a tin wharf");

    let lamps = vec![
        insert_decision("fold-g", "a copper lamp", json!({})),
        insert_decision("fold-s", "a brass lamp", json!({"source_revision": 3})),
    ];
    daemon.commit(Path::new(ALPHA_ROOT), "lamps", lamps).await;
    let (folded, survivor) = (("fold-g".to_owned(), 1), ("fold-s".to_owned(), 3));
    assert_eq!(plain.read(&folded).await["outcome"], "content");
    let tip = daemon.tip().await;
    let lands = Lands::Fold(folded.0.clone(), survivor.0.clone(), "a brass lamp");
    let (writer, lands, commits) = racing(lands, "s-fold").await;
    let form = over(&[&folded, &second], put("a lead pier"));
    assert_eq!(writer.write("f", form).await, named("changed", &survivor));
    assert!(lands.lock().unwrap().is_none(), "the fold landed");
    assert_eq!(commits.load(Ordering::SeqCst), 1);
    assert_eq!(plain.found("lead").await, [""; 0]);
    assert_eq!(daemon.tip().await, tip + 1);
}

/// The prototype of the outside seat h499: a record that one principal alone reads stands in a basis as it stands in a
/// Read. Its principal's write over it takes effect, by the daemon's check of a token for a record of that scope, and
/// another principal's write over it answers `missing`, as over a key never written, and commits nothing.
#[tokio::test]
async fn a_record_of_one_principal_stands_in_that_principals_basis_alone() {
    let daemon = Daemon::start().await;
    let bind = bind_request("s", &[1], WORKSPACE, "p-1");
    let note = SeedStatement::Put {
        name: "own",
        memory: SeedMemory::tool("DECISION", "a silk kite"),
        writer: "p-1",
    };
    let own = seed_as(&daemon.config(), &bind, &note, SeedStanding::Own).await;
    let own: Pair = (own.expect("the note is written").object_id, 1);
    let hers = Writer::bound(&daemon, "p-1", "s-1").await;
    let his = Writer::bound(&daemon, "p-2", "s-2").await;
    assert_eq!(hers.read(&own).await["provenance"]["scope"], "principal");
    assert_eq!(his.read(&own).await, said("missing"));

    let made = pair_of(&hers.write("hers", over(&[&own], put("a tin kite"))).await);
    assert_eq!(hers.found("tin").await, [&*made.0]);
    let tip = daemon.tip().await;
    let answer = his.write("his", over(&[&own], put("a zinc kite"))).await;
    assert_eq!(answer, said("missing"));
    assert_eq!(daemon.tip().await, tip);
}

/// A write that took effect is answered so also once its record is protected, where a new change of the pair is refused
/// and commits nothing.
#[tokio::test]
async fn a_correct_sent_again_is_written_also_once_its_record_is_protected() {
    let daemon = Daemon::start().await;
    let writer = Writer::bound(&daemon, "p-1", "s-1").await;
    let first = pair_of(&writer.write("put", put("a velvet harbor")).await);
    let form = correct(&first, "a velvet quay");
    let second = pair_of(&writer.write("correct", form.clone()).await);
    let head = object_of(&daemon, "a velvet quay");
    protect(&daemon, &head);
    let tip = daemon.tip().await;
    assert_eq!(
        writer.write("correct", form).await,
        named("written", &second)
    );
    for change in [correct(&second, "a velvet pier"), retire(&second)] {
        let answer = writer.write("new", change).await;
        assert_eq!(answer, refused("record_protected"));
    }
    assert_eq!(daemon.tip().await, tip);
    assert_eq!(writer.read(&second).await["outcome"], "content");
}

/// KTD9: behind an erase of a record's text, the `put` and the `correct` that wrote revisions of it are refused under
/// their `write_id`, with the erased text and with another, and store nothing; so no answer confirms a guess of the text.
/// A `retire` that took effect is answered as it was. A new `put` is the control that the store takes a write.
#[tokio::test]
async fn behind_an_erase_a_write_that_wrote_the_text_is_refused_and_a_retire_is_not() {
    let daemon = Daemon::start().await;
    let writer = Writer::bound(&daemon, "p-1", "s-1").await;
    let first = pair_of(&writer.write("put", put("a velvet harbor")).await);
    let second = next(&first);
    pair_of(
        &writer
            .write("correct", correct(&first, "a velvet quay"))
            .await,
    );
    pair_of(&writer.write("retire", retire(&second)).await);
    let erase = RecordErase {
        workspace: WORKSPACE.to_owned(),
        directory: None,
        key: first.0.clone(),
        operator: "an operator".to_owned(),
        principal: None,
    };
    let erased = erase.send(&daemon.config()).await.expect("the erase");
    assert!(
        ["done", "pending"]
            .map(Value::from)
            .contains(&erased["state"]),
        "{erased}"
    );
    let rows = || -> i64 {
        let count = "SELECT COUNT(*) FROM decisions";
        store(&daemon)
            .query_row(count, [], |row| row.get(0))
            .unwrap()
    };
    let (tip, stored) = (daemon.tip().await, rows());
    let again = Writer::bound(&daemon, "p-1", "s-2").await;
    for (write_id, form) in [
        ("put", put("a velvet harbor")),
        ("put", put("a guess")),
        ("correct", correct(&first, "a velvet quay")),
        ("correct", correct(&first, "a guess")),
    ] {
        let answer = again.write(write_id, form.clone()).await;
        assert_eq!(answer, refused("write_id_reused"), "{write_id} {form}");
    }
    assert_eq!(
        again.write("retire", retire(&second)).await,
        named("written", &second)
    );
    assert_eq!((daemon.tip().await, rows()), (tip, stored));
    pair_of(&again.write("new", put("a paper lantern")).await);
    assert_eq!(rows(), stored + 1);
    // The erase leaves the principal's name with each commit of a write.
    assert_eq!(actors(&daemon), ["p-1"; 4]);
}

/// KTD4: a binding made while memory is off writes nothing, by the project's own file and, over a workspace that no
/// statement maps, by the user's; it answers `denied` also for a write that took effect, which a binding made while memory
/// is on answers as before. A binding keeps the switch that it was made under, whichever way the file changes behind it,
/// also where its first write comes behind the change, and behind an archive of the workspace and its restore. The first
/// writes go into a store that holds no commit.
#[tokio::test]
async fn a_binding_made_while_memory_is_off_writes_nothing_until_it_ends() {
    for is_mapped in [true, false] {
        let daemon = Daemon::start().await;
        let directory = checkout(&daemon, "checkout");
        let mut request = writing(WORKSPACE, "p-1", "s-1");
        let tier: PathBuf = if is_mapped {
            let of_project = mapped("b-1", WORKSPACE, &directory);
            (request.directory, request.existing_project) = (of_project.directory, true);
            project_tier(&daemon, &directory)
        } else {
            user_tier(&daemon, &directory)
        };
        let made_on = Writer::of(daemon.unhurried(), &request).await;
        switch_memory(&daemon, &directory, &tier, OFF).await;
        let made_off = Writer::of(daemon.unhurried(), &request).await;
        // Its first write comes once the file turns memory on again.
        let silent = Writer::of(daemon.unhurried(), &request).await;
        assert_eq!(commits(&daemon), 0, "the store holds a commit");
        assert_eq!(
            made_off.write("put", put("a velvet harbor")).await,
            said("denied")
        );
        assert_eq!(commits(&daemon), 0, "a denied write");
        let first = pair_of(&made_on.write("put", put("a velvet harbor")).await);
        assert!(commits(&daemon) > 0);
        switch_memory(&daemon, &directory, &tier, ON).await;
        if !is_mapped {
            // Each act has a connection of its own, which a later exact count of the ended ones must not meet.
            let ended = daemon.ended_connections().await;
            order(&daemon, MemoryAct::Archive).await;
            order(&daemon, MemoryAct::Restore).await;
            daemon.await_ended_connections(ended + 2).await;
        }
        let tip = commits(&daemon);
        let unwritten = ("unwritten".to_owned(), 1);
        for form in [
            put("a velvet harbor"),
            retire(&first),
            correct(&unwritten, "a kite"),
        ] {
            for (id, off) in [("put", &made_off), ("new", &silent)] {
                assert_eq!(off.write(id, form.clone()).await, said("denied"));
            }
        }
        let again = Writer::of(daemon.unhurried(), &request).await;
        let answer = again.write("put", put("a velvet harbor")).await;
        assert_eq!(answer, named("written", &first));
        assert_eq!(commits(&daemon), tip, "a write sent again");
        assert_eq!(again.found("velvet").await, [&*first.0]);
        for writer in [made_on, made_off, silent, again] {
            end(&daemon, writer.gateway).await;
        }
    }
}

/// An operator's archive turns the memory off for a binding that wrote ahead of it as for one made behind it: each `write` is
/// `denied` and stores nothing, one that took effect among them. Behind the restore the same two bindings write again.
#[tokio::test]
async fn an_archive_denies_each_write_until_its_restore() {
    let daemon = Daemon::start().await;
    let ahead = Writer::bound(&daemon, "p-1", "s-1").await;
    let first = pair_of(&ahead.write("put", put("a velvet harbor")).await);
    order(&daemon, MemoryAct::Archive).await;
    let behind = Writer::bound(&daemon, "p-1", "s-2").await;
    let stored = commits(&daemon);
    let later = correct(&first, "a velvet quay");
    for (id, form) in [
        ("put", put("a velvet harbor")),
        ("new", put("a paper lantern")),
        ("correct", later.clone()),
        ("retire", retire(&first)),
    ] {
        for writer in [&ahead, &behind] {
            let answer = writer.write(id, form.clone()).await;
            assert_eq!(answer, said("denied"), "{form}");
        }
    }
    assert_eq!(commits(&daemon), stored);
    order(&daemon, MemoryAct::Restore).await;
    for writer in [&ahead, &behind] {
        let answer = writer.write("put", put("a velvet harbor")).await;
        assert_eq!(answer, named("written", &first));
    }
    let answer = behind.write("correct", later).await;
    assert_eq!(answer, named("written", &next(&first)));
}

/// The refusals and the look-up of an earlier write rest on no Read of the binding's: one whose Bind did not list `read`
/// answers `missing` and `changed` as a Read would, and its Read is `denied`.
#[tokio::test]
async fn a_binding_that_lists_no_read_is_told_changed_and_missing() {
    let daemon = Daemon::start().await;
    let mut request = writing(WORKSPACE, "p-1", "s-1");
    request.operations = vec!["write".to_owned()];
    let writer = Writer::of(daemon.unhurried(), &request).await;
    let first = pair_of(&writer.write("put", put("a velvet harbor")).await);
    let second = pair_of(
        &writer
            .write("correct", correct(&first, "a velvet quay"))
            .await,
    );
    let unwritten = ("unwritten".to_owned(), 1);
    // The later revision's own object id, which is no key: the record keeps the first one's.
    let head = (object_of(&daemon, "a velvet quay"), second.1);
    let tip = daemon.tip().await;
    for (form, answer) in [
        (correct(&head, "a kite"), named("changed", &second)),
        (retire(&head), named("changed", &second)),
        (retire(&unwritten), said("missing")),
        (correct(&unwritten, "a kite"), said("missing")),
        (correct(&first, "a kite"), named("changed", &second)),
        (retire(&first), named("changed", &second)),
        (retire(&next(&second)), named("changed", &second)),
    ] {
        assert_eq!(writer.write("new", form.clone()).await, answer, "{form}");
    }
    let again = writer.write("correct", correct(&first, "a velvet quay"));
    assert_eq!(again.await, named("written", &second));
    for pair in [&unwritten, &first, &second] {
        assert_eq!(writer.read(pair).await, said("denied"));
    }
    assert_eq!(daemon.tip().await, tip);
}

/// The first pass of a session of the harness `pi` that starts now at the workspace's root, as its plugin asks for it:
/// its whole answer, and the memory's block in it.
async fn first_pass(daemon: &Daemon, session: &str, principal: Option<&str>) -> (String, String) {
    let route = named_route(daemon, "pi", session, principal).await;
    let asked = json!([{"kind": {"type": "text", "text": "what holds here?"}}]);
    let pass = json!({
        "kind": "transform",
        "boundary": null,
        "base_revision": "base-1",
        "serializer_profile": "owned-llmrunner",
        "session_id": session,
        "render_config": "config-1",
        "messages": [{"mid": "m-1", "ck": {"role": "user", "content": asked}}],
    });
    let answer = request_json(&daemon.client, route, pass).await;
    assert_eq!(answer["committed"], true, "{answer}");
    let answer = answer.to_string();
    let from = answer.split_once("<project-memory>");
    let block = from.and_then(|(_, from)| from.split_once("</project-memory>"));
    let block = block.expect("the memory's block").0.to_owned();
    (answer, block)
}

/// KTD10, I1: no `write` changes what capture recorded, whether the person typed it or the assistant reported it, nor what
/// it recorded of a command that failed: a `correct` and a `retire` are refused and commit nothing, for the records of the
/// project and, where capture's route names a principal, for those kept for that principal, which the daemon alone would
/// let the principal change. The next session is given the person's rule in its block and none of the caller's words,
/// those of a `put` among them.
#[tokio::test]
async fn a_rule_the_person_typed_stands_in_the_next_session_behind_every_write() {
    for principal in [None, Some("p-1")] {
        let daemon = Daemon::start().await;
        capture_for(&daemon, principal).await;
        let writer = Writer::bound(&daemon, "p-1", "s-1").await;
        let stated = object_of(&daemon, &format!("User stated: {STATED}"));
        let reported = object_of(&daemon, &format!("Assistant reported: {REPORTED}"));
        let mut captured = vec![stated, reported];
        for lineage in ["tool_failure", "tool_failure:a-command"] {
            let note = SeedStatement::Put {
                name: lineage,
                memory: SeedMemory::tool("TOOL_FAILURE", lineage),
                writer: "p-1",
            };
            let standing = principal.map_or(SeedStanding::Authored, |_| SeedStanding::Own);
            let bind = bind_request("s", &[1], WORKSPACE, "p-1");
            let written = seed_as(&daemon.config(), &bind, &note, standing).await;
            let id = written.expect("the note is written").object_id;
            plant(
                &daemon,
                &id,
                ["object_registry", "source_id", "object_id"],
                lineage,
            );
            let of_class = ["admission_decisions", "source_id", "subject_object_id"];
            plant(&daemon, &id, of_class, lineage);
            captured.push(id);
        }
        let tip = daemon.tip().await;
        for captured in captured.into_iter().map(|id| (id, 1)) {
            let read = writer.read(&captured).await;
            let scope = if principal.is_some() {
                "principal"
            } else {
                "workspace"
            };
            assert_eq!(read["provenance"]["scope"], scope, "{read}");
            for form in [correct(&captured, "a velvet harbor"), retire(&captured)] {
                let answer = writer.write("new", form).await;
                assert_eq!(answer, refused("record_protected"), "{read}");
            }
        }
        assert_eq!(daemon.tip().await, tip);
        // Of a category that the block shows, as the person's rule is.
        let mut unasked = put("a velvet harbor");
        unasked["put"]["content"]["category"] = json!("CONSTRAINTS");
        pair_of(&writer.write("new", unasked).await);
        let (pass, block) = first_pass(&daemon, "the-next-session", principal).await;
        assert!(block.contains(STATED), "{block}");
        assert!(
            !pass.contains("velvet") && !pass.contains("copper"),
            "{pass}"
        );
    }
}

/// A `correct` that the commit could not write as the record's next revision is refused and commits nothing: at the last
/// revision, of a source kind that the commit does not take, of a shared record that names whom it applies to, and of a
/// principal's own record that names nobody or another than the binding's principal. A
/// `retire` of each goes to the daemon. Each source kind that the commit takes is corrected and kept, and so is the scope
/// of the principal's own record; sent again, each is known again.
#[tokio::test]
async fn a_correct_that_could_not_keep_what_its_record_is_is_refused() {
    let daemon = Daemon::start().await;
    let writer = Writer::bound(&daemon, "p-1", "s-1").await;
    let last = 9_007_199_254_740_991_u64;
    let operation = insert_decision(
        "at-the-last",
        "a tin kite",
        json!({"source_revision": last}),
    );
    daemon
        .commit(Path::new(ALPHA_ROOT), "at-the-last", vec![operation])
        .await;
    let of_kind = async |kind: &str| {
        let pair = pair_of(
            &writer
                .write(&format!("of {kind}"), put("a silk kite"))
                .await,
        );
        plant(
            &daemon,
            &pair.0,
            ["object_registry", "source_kind", "object_id"],
            kind,
        );
        let of_class = ["admission_decisions", "source_kind", "subject_object_id"];
        plant(&daemon, &pair.0, of_class, kind);
        pair
    };
    // A lineage that opens as a failure's does and is none, which the daemon lets its principal change.
    let bind = bind_request("s", &[1], WORKSPACE, "p-1");
    let own_named = async |name: &str| {
        let memory = SeedMemory {
            lineage: "tool_failures",
            ..SeedMemory::tool("DECISION", "a silk kite")
        };
        let (name, writer) = (name, "p-1");
        let note = SeedStatement::Put {
            name,
            memory,
            writer,
        };
        let own = seed_as(&daemon.config(), &bind, &note, SeedStanding::Own).await;
        (own.expect("the note is written").object_id, 1)
    };
    let own = own_named("own").await;
    for (kind, scope) in [
        ("assistant", "workspace"),
        ("model", "workspace"),
        ("memory_classifier", "workspace"),
        ("user", "workspace"),
        ("assistant", "principal"),
    ] {
        let pair = if scope == "principal" {
            own.clone()
        } else {
            of_kind(kind).await
        };
        let (id, form) = (
            format!("correct {kind} {scope}"),
            correct(&pair, "a wool kite"),
        );
        let written = named("written", &next(&pair));
        let applies_to = (scope == "principal").then_some("p-1");
        let before = writer.read(&pair).await["provenance"]["applies_to"].clone();
        assert_eq!(before, json!(applies_to), "{id}");
        assert_eq!(writer.write(&id, form.clone()).await, written, "{id}");
        let provenance = writer.read(&next(&pair)).await["provenance"].clone();
        assert_eq!(provenance["applies_to"], json!(applies_to), "{id}");
        let lineage = if scope == "principal" {
            "tool_failures"
        } else {
            "eidnara_memory"
        };
        // No `write` makes a record approved as the user's own statement: each kept kind is inferred behind a `correct`.
        let kept = ["source_kind", "scope", "lineage", "label"];
        let kept = kept.map(|member| provenance[member].clone());
        assert_eq!(kept, [kind, scope, lineage, "inferred"].map(Value::from));
        // The look-up that knows it again names neither.
        let tip = daemon.tip().await;
        assert_eq!(writer.write(&id, form).await, written, "{id} again");
        assert_eq!(daemon.tip().await, tip, "{id} again");
    }
    let kind = of_kind("memory_reviewer_proposal").await;
    let names = pair_of(&writer.write("names", put("a wax kite")).await);
    let payload =
        json!({"summary": "a wax kite", "rationale": "", "author": "p-1", "applies_to": "p-2"});
    super::own::plant(&daemon, &names.0, &payload.to_string());
    // The review round's C18: a principal's own record that names nobody to apply to, or another than the binding's
    // principal, whom the commit would write in that name's place.
    let (nobodys, anothers) = (own_named("nobody's").await, own_named("another's").await);
    for (pair, applies_to) in [(&nobodys, None), (&anothers, Some("p-2"))] {
        let mut payload = json!({"summary": "a silk kite", "rationale": "", "author": "p-1"});
        if let Some(name) = applies_to {
            payload["applies_to"] = json!(name);
        }
        super::own::plant(&daemon, &pair.0, &payload.to_string());
    }
    let unkept = [
        ("at-the-last".to_owned(), last),
        kind,
        names,
        nobodys,
        anothers,
    ];
    for pair in unkept {
        assert_eq!(writer.read(&pair).await["outcome"], "content", "{pair:?}");
        let tip = daemon.tip().await;
        let answer = writer
            .write("correct", correct(&pair, "a velvet harbor"))
            .await;
        assert_eq!(answer, refused("record_protected"), "{pair:?}");
        assert_eq!(daemon.tip().await, tip);
        let answer = writer
            .write(&format!("retire {}", pair.0), retire(&pair))
            .await;
        assert_eq!(answer, named("written", &pair));
    }
}

/// A `correct` of a record that a person marked is its next revision with a label of its own, `inferred`: the mark stood on
/// the revision that it was made of.
#[tokio::test]
async fn a_correct_of_a_marked_record_has_the_label_of_a_new_one() {
    let daemon = Daemon::start().await;
    let writer = Writer::bound(&daemon, "p-1", "s-1").await;
    for (event, label) in [("mark_stale", "outdated"), ("mark_disputed", "disputed")] {
        let first = pair_of(&writer.write(event, put("a velvet harbor")).await);
        let mark = vec![disposition(&first.0, event)];
        daemon.commit(Path::new(ALPHA_ROOT), event, mark).await;
        assert_eq!(writer.read(&first).await["provenance"]["label"], label);
        let form = correct(&first, "a velvet quay");
        let second = pair_of(&writer.write(&format!("{event} again"), form).await);
        assert_eq!(
            writer.read(&second).await["provenance"]["label"],
            "inferred"
        );
    }
}

/// A principal's name in which the daemon's scan finds a secret writes no revision: the daemon refuses a `put` and a
/// `correct` with a word that names no cause, and the gateway answers `unavailable`. A `retire`, which writes no revision, takes
/// effect, and the store holds the name with the secret masked.
#[tokio::test]
async fn a_principal_that_the_scan_flags_puts_and_corrects_nothing() {
    let daemon = Daemon::start().await;
    let writer = Writer::bound(&daemon, "p-1", "s-1").await;
    let first = pair_of(&writer.write("put", put("a velvet harbor")).await);
    let flagged = Writer::bound(&daemon, &flagged("alice"), "s-1").await;
    let tip = daemon.tip().await;
    for form in [put("a paper lantern"), correct(&first, "a velvet quay")] {
        assert_eq!(flagged.write("new", form).await, said("unavailable"));
    }
    assert_eq!(daemon.tip().await, tip);
    assert_eq!(
        flagged.write("new", retire(&first)).await,
        named("written", &first)
    );
    let actors = actors(&daemon);
    let [_, masked] = &actors[..] else {
        panic!("two writes: {actors:?}");
    };
    assert!(
        masked.starts_with("alice ") && !masked.contains("lantern"),
        "{masked}"
    );
}

/// One `put` under one `write_id` by one principal is one write for the unmapped workspace and another for the project that
/// the statement maps it to, also from one directory.
#[tokio::test]
async fn a_put_with_the_statement_and_one_without_it_are_two_writes() {
    let daemon = Daemon::start().await;
    let mut request = writing(WORKSPACE, "p-1", "s-1");
    request.directory = mapped("b-1", WORKSPACE, &checkout(&daemon, "checkout")).directory;
    let unmapped = Writer::of(daemon.unhurried(), &request).await;
    request.existing_project = true;
    let of_project = Writer::of(daemon.unhurried(), &request).await;
    let mut keys = vec![];
    for writer in [&unmapped, &of_project] {
        let (key, _) = pair_of(&writer.write("put", put("a velvet harbor")).await);
        assert_eq!(writer.found("velvet").await, [&*key]);
        keys.push(key);
    }
    assert_ne!(keys[0], keys[1]);
}

/// Over a store that holds no commit, a Bind, a Find and a Read of version 1 create no memory, and a `correct` and a `retire`
/// of a key that was never written create none either. The `put` behind them is the control: it creates the first.
#[tokio::test]
async fn a_put_alone_creates_the_memory_of_an_unmapped_workspace() {
    let daemon = Daemon::start().await;
    let unwritten = ("unwritten".to_owned(), 1);
    let bind = bind_request("b-1", &[1], WORKSPACE, "p-1");
    let reader = Writer::of(daemon.unhurried(), &bind).await;
    assert_eq!(reader.found("velvet").await, [""; 0]);
    assert_eq!(reader.read(&unwritten).await, said("missing"));
    let writer = Writer::bound(&daemon, "p-1", "s-1").await;
    for form in [correct(&unwritten, "a velvet quay"), retire(&unwritten)] {
        assert_eq!(writer.write("new", form).await, said("missing"));
    }
    assert_eq!(commits(&daemon), 0);
    let (key, _) = pair_of(&writer.write("new", put("a velvet harbor")).await);
    assert_eq!(reader.found("velvet").await, [key]);
}

/// A summary that opens as capture's readings of a user do is stored as the caller sent it, and labeled as any `put` is. A
/// rationale in the form that capture stores is answered, and matched, as a captured record's is: by what was said. Another
/// principal of the workspace reads the same, and is told by the author, the lineage and the label that no capture wrote it.
#[tokio::test]
async fn a_put_that_reads_as_captures_own_is_the_callers_text() {
    let daemon = Daemon::start().await;
    let writer = Writer::bound(&daemon, "p-1", "s-1").await;
    let other = Writer::bound(&daemon, "p-2", "s-2").await;
    let summary = "User stated: the harbor is velvet";
    let mut form = put(summary);
    let record = json!({"source": "memory_capture", "lead": "a brass bell", "quote": "rings twice", "turn": "kestrel"});
    form["put"]["content"]["rationale"] = json!(record.to_string());
    let pair = pair_of(&writer.write("put", form).await);
    let content = json!({"category": "DECISION", "summary": summary,
        "rationale": "a brass bell [\u{2026}] rings twice"});
    let provenance = json!({"author": "p-1", "label": "inferred", "lineage": "eidnara_memory",
        "scope": "workspace", "source_kind": "assistant"});
    for reader in [writer, other] {
        let read = reader.read(&pair).await;
        assert_eq!(read["content"], content, "{read}");
        assert_eq!(read["provenance"], provenance, "{read}");
        assert_eq!(reader.found("brass").await, [&*pair.0]);
        assert_eq!(reader.found("kestrel").await, [""; 0]);
    }
}

/// A `correct` stores a rationale of that form as it was sent, and a Read answers the empty text where the object holds
/// nothing that was said. A caller that sends back what it read stores that text in the object's place.
#[tokio::test]
async fn a_correct_that_sends_back_what_was_read_stores_no_object() {
    let daemon = Daemon::start().await;
    let writer = Writer::bound(&daemon, "p-1", "s-1").await;
    let stored = |summary: &str| -> String {
        let query = "SELECT json_extract(CAST(decision_payload AS TEXT), '$.rationale') FROM decisions \
                     WHERE object_id = ?1";
        let id = object_of(&daemon, summary);
        let rationale = store(&daemon).query_row(query, [id], |row| row.get(0));
        rationale.unwrap()
    };
    let mut pair = pair_of(&writer.write("put", put("a velvet harbor")).await);
    let object = r#"{"source":"memory_capture","turn":"kestrel"}"#;
    for (summary, sent) in [("a velvet quay", object), ("a velvet pier", "")] {
        let mut form = correct(&pair, summary);
        form["correct"]["content"]["rationale"] = json!(sent);
        pair = pair_of(&writer.write(summary, form).await);
        assert_eq!(stored(summary), sent);
        let read = writer.read(&pair).await;
        assert_eq!(read["content"]["rationale"], "", "{read}");
        assert_eq!(writer.found("kestrel").await, [""; 0]);
    }
}

/// The daemon keeps a shared record of another lineage than the memory tool's from every route that names a principal, also
/// with no approval behind it: the gateway tells its refusal of both forms as `record_protected`.
#[tokio::test]
async fn a_shared_record_of_another_lineage_is_protected() {
    let daemon = Daemon::start().await;
    let writer = Writer::bound(&daemon, "p-1", "s-1").await;
    let note = insert_decision("a-note", "a tin kite", json!({"source_id": "notes"}));
    let root = Path::new(ALPHA_ROOT);
    daemon.commit(root, "a-note", vec![note]).await;
    let (pair, tip) = (("a-note".to_owned(), 1), daemon.tip().await);
    for form in [correct(&pair, "a velvet harbor"), retire(&pair)] {
        let answer = writer.write("new", form).await;
        assert_eq!(answer, refused("record_protected"));
    }
    assert_eq!(daemon.tip().await, tip);
    assert_eq!(writer.read(&pair).await["outcome"], "content");
}

/// The line of a write under `handle`, with `request_id`.
fn line(request_id: &str, handle: &str, write_id: &str, form: Value) -> Value {
    let mut request = write_request(handle, write_id, form, 5000);
    request.request_id = request_id.to_owned();
    json!(Request::Write(request))
}

/// R4: the gateway is ended once the store's tip has moved, before its answer is read, and the daemon stays. The same
/// write through a new gateway process answers `written`, moves the tip no further and leaves one record.
#[tokio::test]
async fn a_write_whose_answer_was_lost_with_its_gateway_is_written_once() {
    let daemon = Daemon::start().await;
    let bind = json!(Request::Bind(writing(WORKSPACE, "p-1", "s-1")));
    let form = put("a velvet harbor");
    let mut lost = started(&daemon, &[]).await;
    let handle = gateway_process::handle_of(&lost.exchange(&bind), "b-1");
    let tip = daemon.tip().await;
    lost.send(
        line("w-1", &handle, "lamp", form.clone())
            .to_string()
            .as_bytes(),
    );
    let moves = async {
        while daemon.tip().await == tip {
            tokio::task::yield_now().await;
        }
    };
    let moves = tokio::time::timeout(WAIT, moves).await;
    moves.expect("the first send is committed");
    lost.signal(Signal::KILL);
    lost.wait_for_exit("the gateway was killed");
    let moved = daemon.tip().await;
    assert_eq!(moved, tip + 1, "the first send alone is committed");

    let mut again = started(&daemon, &[]).await;
    let handle = gateway_process::handle_of(&again.exchange(&bind), "b-1");
    let written = again.exchange(&line("w-2", &handle, "lamp", form));
    assert_eq!(
        (&written["outcome"], &written["revision"]),
        (&json!("written"), &json!(1))
    );
    assert_eq!(daemon.tip().await, moved);
    let query = find_request(&handle, "velvet", 32);
    let found = again.exchange(&json!(Request::Find(query)));
    assert_eq!(
        found["results"].as_array().map(Vec::len),
        Some(1),
        "{found}"
    );
    assert_eq!(found["results"][0]["key"], written["key"]);
    assert_eq!(again.finish().0, 0);
}

/// KTD13: the gateway's log names each write by its request id and the word it answered, and holds no text, key,
/// `write_id`, handle or name of one.
#[tokio::test]
async fn the_log_of_a_write_holds_its_word_and_nothing_that_it_sent_or_was_told() {
    let daemon = Daemon::start().await;
    let mut gateway = started(&daemon, &[]).await;
    let bind = writing(WORKSPACE, "a-tall-principal", "a-long-session");
    let handle = gateway_process::handle_of(&gateway.exchange(&json!(Request::Bind(bind))), "b-1");
    let first = gateway.exchange(&line("w-0", &handle, "a-lamp", put("a velvet harbor")));
    let first = pair_of(&first);
    let unwritten = ("a-key-of-nobody".to_owned(), 7);
    let sends = [
        ("a-lamp", put("a velvet harbor"), "written"),
        ("a-lamp", put("a woollen harbor"), "write_id_reused"),
        ("a-stool", correct(&first, "a velvet quay"), "written"),
        ("a-shelf", correct(&first, "a velvet pier"), "changed"),
        ("a-shelf", retire(&unwritten), "missing"),
        ("a-shelf", retire(&next(&first)), "written"),
    ];
    let mut words = vec!["bound", "written"];
    for (at, (write_id, form, word)) in sends.into_iter().enumerate() {
        let answer = gateway.exchange(&line(&format!("w-{}", at + 1), &handle, write_id, form));
        let said = answer.get("outcome").or(answer.get("refusal"));
        assert_eq!(said, Some(&json!(word)), "{answer}");
        words.push(word);
    }
    let denied = gateway.exchange(&line(
        "w-7",
        "another-handle",
        "a-lamp",
        put("a velvet kite"),
    ));
    assert_eq!(denied["outcome"], "denied");
    words.push("denied");
    let (status, _, log) = gateway.finish();
    assert_eq!(status, 0);
    let mut lines: Vec<Value> = log.lines().map(|line| decoded(line.as_bytes())).collect();
    assert_eq!(lines.pop(), Some(json!({"event": "input_ended"})));
    let logged: Vec<&str> = lines
        .iter()
        .map(|line| line["outcome"].as_str().unwrap())
        .collect();
    assert_eq!(logged, words);
    for (at, line) in lines.iter().enumerate().skip(1) {
        let members: Vec<&String> = line.as_object().unwrap().keys().collect();
        assert_eq!(members.len(), 5, "{line}");
        assert_eq!(line["request_id"], format!("w-{}", at - 1), "{line}");
    }
    let sent = [
        "velvet",
        "woollen",
        "copper",
        "DECISION",
        "a-lamp",
        "a-stool",
        "a-shelf",
        "a-tall-principal",
        "a-long-session",
        WORKSPACE,
        "a-key-of-nobody",
        &first.0,
        &handle,
        "another-handle",
    ];
    for held in sent {
        assert!(!log.contains(held), "{held} stands in {log}");
    }
}

/// A gateway whose daemon is gone answers the `write` that meets it `unavailable`, and ends with status 1 and its input
/// still open.
#[tokio::test]
async fn a_write_that_finds_the_daemon_gone_ends_the_gateway() {
    let mut daemon = Daemon::start().await;
    let mut gateway = started(&daemon, &[]).await;
    let bind = json!(Request::Bind(writing(WORKSPACE, "p-1", "s-1")));
    let handle = gateway_process::handle_of(&gateway.exchange(&bind), "b-1");
    let first = gateway.exchange(&line("w-1", &handle, "lamp", put("a velvet harbor")));
    pair_of(&first);
    daemon.fixture.kill();
    let lost = gateway.exchange(&line("w-2", &handle, "stool", put("a paper lantern")));
    assert_eq!(lost, json!({"request_id": "w-2", "outcome": "unavailable"}));
    gateway.wait_for_exit("the gateway waited for input behind the loss");
    let (status, _, log) = gateway.finish();
    assert_eq!(status, 1, "{log}");
    assert!(log.contains("daemon_lost"), "{log}");
}

/// The operation key of the write `write_id` by `principal` in `ws-alpha`, worked apart from the gateway: the SHA-256 of
/// the tag and of each part behind its length as eight big-endian bytes.
pub(super) fn operation_key(principal: &str, write_id: &str) -> String {
    let mut bytes = b"eidnara.portable.write.v1".to_vec();
    for part in [ALPHA_ROOT, principal, write_id] {
        bytes.extend((part.len() as u64).to_be_bytes());
        bytes.extend(part.as_bytes());
    }
    daemon::kernel_route_fixtures::sha256_hex(&bytes)
}

/// The review round's C3. An object of the project holds a write's operation key as its id, live, superseded or retired.
/// A `correct` and a `retire` under that `write_id` are judged by their own pair: written once, and answered again from
/// the receipt. A stale pair and an unwritten key, which reach the second look-up, get their own words and write nothing.
/// A look-up whose token named the key met a conflict at such an object, and each of these answered `unavailable` at
/// every send.
#[tokio::test]
async fn an_object_under_a_writes_operation_key_decides_nothing_of_the_write() {
    let vector = "b97a31caecaa5294b165e9bb6cf21814d686f92120ae1dbf967bfb1ac713841c";
    assert_eq!(operation_key("p-1", "lamp"), vector);
    let daemon = Daemon::start().await;
    let writer = Writer::bound(&daemon, "p-1", "s-1").await;
    let root = Path::new(ALPHA_ROOT);
    let plant = async |id: &str, state: &str| {
        let held = operation_key("p-1", id);
        let insert = insert_decision(&held, "an unrelated ledger", json!({}));
        daemon
            .commit(root, &format!("plant {id}"), vec![insert])
            .await;
        let mut later = insert_decision(&format!("later {id}"), "a later ledger", json!({}));
        later["spec"]["source_revision"] = json!(2);
        later["op"] = json!("supersede_decision");
        later["replaced_object_id"] = json!(held);
        let change = match state {
            "superseded" => later,
            "retired" => json!({"op": "retire_decision", "object_id": held}),
            _ => return,
        };
        daemon
            .commit(root, &format!("change {id}"), vec![change])
            .await;
    };
    for state in ["live", "superseded", "retired"] {
        for is_retire in [false, true] {
            let id = format!("{state} {is_retire}");
            plant(&id, state).await;
            let first = pair_of(&writer.write(&format!("first {id}"), put(&id)).await);
            let (form, written) = match is_retire {
                true => (retire(&first), first.clone()),
                false => (correct(&first, "a velvet quay"), next(&first)),
            };
            let tip = daemon.tip().await;
            for _ in 0..2 {
                let answer = writer.write(&id, form.clone()).await;
                assert_eq!(answer, named("written", &written), "{id}");
                assert_eq!(daemon.tip().await, tip + 1, "{id}");
            }
        }
    }
    plant("stale", "live").await;
    plant("unwritten", "live").await;
    let first = pair_of(&writer.write("first", put("a velvet harbor")).await);
    let second = pair_of(
        &writer
            .write("second", correct(&first, "a velvet quay"))
            .await,
    );
    let tip = daemon.tip().await;
    let stale = writer.write("stale", retire(&first)).await;
    assert_eq!(stale, named("changed", &second));
    let unwritten = ("never-written".to_owned(), 1);
    let missing = writer
        .write("unwritten", correct(&unwritten, "a paper lantern"))
        .await;
    assert_eq!(missing, said("missing"));
    assert_eq!(daemon.tip().await, tip);
}
