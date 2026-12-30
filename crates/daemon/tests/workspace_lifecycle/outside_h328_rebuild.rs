//! The index thrown away under a running daemon (outside seat h328, lens explore, word system; a harness for
//! findings and a measurement, and no change of a ticket).
//!
//! A store whose history took things out in every way that this rig can drive, then the search projection rebuilt by
//! the product while readers and writers work. The daemon runs in this test's process, as in `evidence.rs`, so that
//! the sweep of expired captures takes its time from the test and the host's clock stays as it is. The roles are
//! ignored tests that do nothing without `H328_CASE`; `outside-h328/run.sh` starts them. Nothing here asserts an
//! outcome that the product has to hold: a role fails only where it could not be run, and writes what it saw to
//! `<case>/<role>.json`.
//!
//! `cargo test --locked --release -p daemon --all-features --test workspace_lifecycle --no-run`

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use daemon::claim_sources::ClaimMaterializer;
use daemon::dispatch::PreparedOutcome;
use daemon::harness_sources::{
    HARNESS_CAPTURE_RETENTION_MS, Harness, SessionIdentity, SourcePublisher, opencode_units,
};
use daemon::kernel_route_fixtures::{ensure_domain, ensure_route_scope, intent, sha256_hex};
use daemon::projection_gates::ProjectionHook;
use daemon::projection_lifecycle::ControlState;
use daemon::search_lifecycle_owner::{SearchLifecycleOwner, SliceEvent};
use host_runtime::RouteHandle;
use kernel::{
    ArtifactHandle, DecisionEventPayload, DecisionEventSpec, KernelError, KernelStore,
    ProviderEgress, Sensitivity,
};
use rusqlite::{Connection, OpenFlags};
use serde_json::{Map, Value, json};

use super::claims::{NOW, OBJECTS};
use super::delete::bind_as;
use super::projection::{FAMILIES, SEEDS};
use super::scene::*;
use super::support::data_files::rows_holding;
use super::support::embedding_fixtures::{identity, kernel_incarnation_id};
use super::support::kernel_daemon::{
    KernelDaemon, SESSION, StartOptions, commit_request, envelope, retire_decision,
};
use super::support::memory_reviewer_publish::now_ms;
use super::support::projection_gate::{campaign_json, manifest_json_with, write_records};

const DAY: i64 = 24 * 60 * 60 * 1000;
const HOUR: u64 = 60 * 60 * 1000;
/// The session whose messages a `session.delete` takes in the seed, and the one that a delete takes inside a rebuild.
const GONE: &str = "h328-session-gone";
const LATE: &str = "h328-session-late";

/// The sum of the clock's steps of this process.
static OFFSET: AtomicI64 = AtomicI64::new(0);

fn pass(by: i64) {
    kernel::test_clock::step(by);
    OFFSET.fetch_add(by, Ordering::SeqCst);
}

fn now() -> i64 {
    now_ms() + OFFSET.load(Ordering::SeqCst)
}

/// The limits of `crates/daemon/examples/search_admission_records/records.rs`, which size a manifest for a store that
/// grows: the fixture's own (1,000,000 for each, a reader lag of 4 commits) refuse a corpus of more than a megabyte.
fn manifest_limits() -> Vec<(&'static str, u64)> {
    let evidence: u64 = 4 << 30;
    let text = 2 * evidence;
    let descriptors = evidence / 4096;
    let projection = 8 * evidence;
    let lag = std::env::var("H328_LAG").map_or(1024, |lag| lag.parse().unwrap());
    vec![
        ("local_transaction_rows", 12 * descriptors),
        ("export_page_rows", descriptors),
        ("capture_reference_count", descriptors),
        ("pending_count", descriptors),
        ("pending_bytes", 256 * descriptors),
        ("catchup_batch_source_bytes", text),
        ("export_live_decoded_bytes", 2 * text),
        ("local_transaction_bytes", 4 * text),
        ("catchup_batch_encoded_bytes", 2 * text),
        (
            "capture_disk_bytes",
            (4 * evidence).max(2 * 5 * (projection + (64 << 10))),
        ),
        ("export_page_encoded_bytes", 1 << 20),
        ("export_row_standalone_encoded_bytes", 1 << 20),
        ("capture_hold_expiry_ms", 30 * 24 * HOUR),
        ("supervisor_slice_ms", HOUR),
        ("B_recovery_ms", 4 * HOUR),
        ("B_authorized_recovery_ms", 4 * HOUR),
        ("physical_drain_ms", 4 * HOUR),
        ("catchup_lag_commits", lag),
    ]
}

/// The daemon over the data root `d` of the case: a fresh root with the records that let the lifecycle's owner build a
/// projection, or the root that an earlier process left, which the start recovers.
async fn start(case: &Path, fresh: bool) -> KernelDaemon {
    let root = case.join("d");
    let named = || {
        let mut named = tempfile::Builder::new();
        let named = named.prefix("d").rand_bytes(0);
        named.tempdir_in(case).expect("the data root")
    };
    let data = if fresh {
        let data = named();
        let context = data.path().join("eidnara").join("context");
        drop(KernelStore::open(context.join("kernel")).unwrap());
        let identity = identity(&kernel_incarnation_id(&context));
        let hooks = manifest_json_with(&identity, &ProjectionHook::ALL, &manifest_limits());
        write_records(data.path(), &hooks, &campaign_json(&identity));
        data
    } else {
        // `KernelDaemon` takes a temporary directory alone: one is made at the root's name and the root put back.
        let aside = case.join("d.aside");
        std::fs::rename(&root, &aside).unwrap();
        let data = named();
        std::fs::rename(&aside, &root).unwrap();
        data
    };
    let options = StartOptions {
        data: Some(data),
        harness: "opencode".to_owned(),
        // With `H328_CLAIMS` the daemon runs its own claim slices, one ahead of each lifecycle slice, as shipped.
        claim_sources: own_claims(),
        ..StartOptions::default()
    };
    let daemon = KernelDaemon::start_with(options).await;
    let installed = daemon.handler().set_query_route_limits(Some(limits()));
    installed.expect("the query route's limits");
    if fresh {
        ClaimMaterializer::register(&daemon.store(), NOW).unwrap();
    }
    daemon
}

/// Publishes `text` as the user message `id` of the session `session` in the workspace `project`, observed at `at`, as
/// the daemon's own source capture publishes one. Answers the evidence and the descriptor's object.
fn capture(
    store: &KernelStore,
    project: &Path,
    session: &str,
    id: &str,
    text: &str,
    at: i64,
) -> Result<(String, String), String> {
    let domain = "harness-capture";
    let mut route = None;
    let key = format!(
        "{id}:{}:{}:{}",
        project.display(),
        std::process::id(),
        now_ms()
    );
    let seeded = store.commit(intent(&key), |envelope| {
        ensure_domain(envelope, domain)?;
        route = Some(ensure_route_scope(envelope, project)?);
        Ok(String::new())
    });
    seeded.map_err(|error| format!("the scope: {error:?}"))?;
    let (project_id, scope) = route.ok_or("no route's project")?;
    let identity = SessionIdentity {
        project_id,
        harness: Harness::OpenCode,
        session_id: session.to_owned(),
    };
    let message = json!({
        "info": {"id": id, "sessionID": session, "role": "user", "time": {"created": 100}},
        "parts": [{"type": "text", "text": text}],
    });
    let units = opencode_units(&identity, &message).map_err(|error| format!("{error:?}"))?;
    let publisher = SourcePublisher {
        kernel: store,
        domain_id: domain,
        scope_id: Some(&scope),
        egress: ProviderEgress::LocalOnly,
        sensitivity: Sensitivity::Sensitive,
    };
    let published = publisher.publish(&units[0], at);
    let published = published.map_err(|error| format!("the capture: {error:?}"))?;
    Ok((published.evidence_id, published.object_id))
}

/// Has the live decision `decision_id` cite the evidence, as a captured memory's citation does. With `dry` the commit
/// is given up behind the citation, so that the answer tells whether the evidence can be cited and nothing is written.
fn cite(store: &KernelStore, decision_id: &str, evidence: &str, dry: bool, tag: &str) -> String {
    let key = format!("cite:{decision_id}:{evidence}:{dry}:{tag}");
    let mut appended = None;
    let cited = store.commit(intent(&key), |envelope| {
        let event = DecisionEventSpec {
            event_kind: "memory_capture_citation".to_string(),
            payload: DecisionEventPayload {
                summary: "cites the captured source message block".to_string(),
            },
            evidence_id: Some(evidence.to_string()),
            recorded_at: now(),
        };
        let done = envelope.append_decision_event(decision_id, event);
        appended = Some(
            done.as_ref()
                .map(|_| ())
                .map_err(|error| format!("{error:?}")),
        );
        done?;
        if dry {
            return Err(KernelError::InvalidInput);
        }
        Ok(String::new())
    });
    match (dry, appended, cited) {
        (true, Some(Ok(())), _) => "yes".to_owned(),
        (true, Some(Err(error)), _) => format!("no ({error})"),
        (false, _, Ok(_)) => "cited".to_owned(),
        (_, _, Err(error)) => format!("no ({error:?})"),
        (true, None, Ok(_)) => "no attempt".to_owned(),
    }
}

/// The state of a commit's answer, with the erase's own member where it has one.
fn said(answer: &Value) -> String {
    if let Some(error) = answer["error"].as_str() {
        return format!(
            "error {error}: {}",
            answer["message"].as_str().unwrap_or("")
        );
    }
    if answer["ok"] == true {
        return "ok".to_owned();
    }
    let state = &answer["state"];
    let mut said = state["kind"].as_str().unwrap_or("?").to_owned();
    if let Some(reason) = state["reason"].as_str() {
        said = format!("{said}:{reason}");
    }
    if let Some(erase) = answer["erase"]["state"].as_str() {
        said = format!("{said}, erase {erase}");
        if let Some(cause) = answer["erase"]["cause"].as_str() {
            said = format!("{said} ({cause})");
        }
    }
    if said == "?" {
        answer.to_string()
    } else {
        said
    }
}

/// The lifecycle's record in one word, with its attempt where it has one.
fn record(daemon: &KernelDaemon) -> String {
    let Some(owner) = daemon.handler().search_lifecycle() else {
        return "no owner".to_owned();
    };
    let record = format!("{:?}", owner.lifecycle_record());
    let word = record
        .split(['(', ' ', '{'])
        .next()
        .unwrap_or("?")
        .to_owned();
    match current(&owner) {
        Some(attempt) => format!("{word} {attempt}"),
        None => word,
    }
}

/// The attempt that the lifecycle's record brought to the current family.
fn current(owner: &SearchLifecycleOwner) -> Option<String> {
    match owner.lifecycle_record() {
        ControlState::Current(intent) => Some(intent.attempt_id),
        _ => None,
    }
}

/// Has the materializer publish what the commits so far ask of it, as the lifecycle's own claim slice does and
/// under that slice's bounds. The daemon of this rig runs no claim slice of its own, so that a tip moves only where
/// the rig moves it.
/// Whether the daemon of this run drives the claim consumer itself.
fn own_claims() -> bool {
    std::env::var_os("H328_CLAIMS").is_some()
}

fn materialize(store: &KernelStore) -> String {
    use daemon::claim_sources::MaterializationEnd;
    if own_claims() {
        return "left to the daemon's own slices".to_owned();
    }
    let bounds = daemon::search_lifecycle_owner::CLAIM_SLICE_BOUNDS.commits;
    for _ in 0..100_000 {
        let report =
            ClaimMaterializer::new(store, ProviderEgress::LocalOnly).run_episode(bounds, NOW);
        let report = match report {
            Ok(report) => report,
            Err(error) => return format!("failed: {error:?}"),
        };
        if !matches!(report.end, MaterializationEnd::ReachedTarget) {
            return format!("ended {:?}", report.end);
        }
        if store
            .tip()
            .is_ok_and(|tip| tip == report.acknowledged_through)
        {
            return "level".to_owned();
        }
    }
    "not level after 100,000 episodes".to_owned()
}

struct World {
    daemon: KernelDaemon,
    /// The second workspace's root, and the route of its session that stands.
    elsewhere: PathBuf,
    theirs_kept: RouteHandle,
    /// The route of the first workspace's session that a delete takes inside a rebuild.
    late: RouteHandle,
    /// The evidence and the descriptors of the seed, by name.
    seed: Value,
    /// When the role began, which every sample and event counts from.
    began: Instant,
}

/// The memories of the first workspace by what the seed does with each, and the messages by their name.
const MEMORIES: [&str; 10] = [
    "keep", "citer", "erased", "corrold", "corrnew", "retired", "stale", "rejected", "disputed",
    "latera",
];
const MESSAGES: [&str; 6] = ["same", "plain", "expired", "expiring", "gone", "late"];

/// The words of the message or the memory `tag`.
fn words(tag: &str) -> String {
    prose(tag, 12)
}

impl World {
    fn store(&self) -> Arc<KernelStore> {
        self.daemon.store()
    }

    fn root(&self) -> &Path {
        self.daemon.data_home()
    }

    fn at(&self) -> u128 {
        self.began.elapsed().as_millis()
    }

    /// The answer on `route`, or on the daemon's own; an error of the route is answered as a value.
    async fn call(&self, route: Option<RouteHandle>, request: Value) -> Value {
        let outcome = match route {
            Some(route) => self.daemon.outcome_on(route, request).await,
            None => self.daemon.outcome(request).await,
        };
        match outcome {
            PreparedOutcome::Response(output) => {
                let mut bytes = Vec::new();
                output.measure().unwrap().write_to(&mut bytes).unwrap();
                serde_json::from_slice(&bytes).unwrap()
            }
            PreparedOutcome::Error { code, message } => json!({"error": code, "message": message}),
            PreparedOutcome::Streamed => json!({"error": "streamed"}),
        }
    }

    async fn commit(&self, key: &str, operations: Vec<Value>) -> Value {
        let request = commit_request(self.daemon.project(), key, key, operations);
        self.call(None, request).await
    }

    fn evidence(&self, name: &str) -> Option<String> {
        self.seed[name]["evidence"].as_str().map(str::to_owned)
    }

    async fn routes(daemon: &KernelDaemon, elsewhere: &Path) -> [RouteHandle; 4] {
        let ours = daemon.project().to_owned();
        [
            daemon.bind_root_as(9, elsewhere, "opencode").await,
            bind_as(daemon, 10, elsewhere, "opencode", "h328-b-kept", None).await,
            bind_as(daemon, 11, &ours, "opencode", GONE, None).await,
            bind_as(daemon, 12, &ours, "opencode", LATE, None).await,
        ]
    }

    /// A fresh case. In the first workspace: ten memories, of which one is erased, one corrected, one retired, one
    /// marked stale, one rejected and one contradicted; six messages, of which one is cited, one has expired and is
    /// swept, one is of a session that is then deleted, one will expire and one is of a session that a later delete
    /// takes. In the second workspace: a message of the bytes that the first workspace's cited message has, in a
    /// session that the second workspace then deletes, a message and a memory of its own that stand. With `fill`,
    /// that many more memories and as many more messages of the first workspace, which stand. A projection is built
    /// over all of it by the daemon's own registration.
    async fn seeded(case: &Path, fill: usize) -> Self {
        let began = Instant::now();
        let daemon = start(case, true).await;
        let elsewhere = case.join("w2");
        std::fs::create_dir_all(&elsewhere).unwrap();
        let [theirs, theirs_kept, gone, late] = Self::routes(&daemon, &elsewhere).await;
        let (store, at) = (daemon.store(), now());
        let ours = daemon.project().to_owned();
        let mut seed = json!({"at": at, "fill": fill, "told": {}});
        let mut world = Self {
            daemon,
            elsewhere: elsewhere.clone(),
            theirs_kept,
            late,
            seed: Value::Null,
            began,
        };
        let retention = HARNESS_CAPTURE_RETENTION_MS;
        let captures = [
            ("same", &ours, SESSION, "same", at),
            ("plain", &ours, SESSION, "plain", at),
            ("expired", &ours, SESSION, "expired", at - retention - DAY),
            (
                "expiring",
                &ours,
                SESSION,
                "expiring",
                at - retention + DAY / 48,
            ),
            ("gone", &ours, GONE, "gone", at),
            ("late", &ours, LATE, "late", at),
            ("seeded", &elsewhere, SESSION, "same", at + DAY),
            ("theirs", &elsewhere, "h328-b-kept", "theirs", at),
        ];
        for (name, project, session, tag, observed) in captures {
            let id = format!("msg-{name}");
            let made = capture(&store, project, session, &id, &words(tag), observed);
            seed[name] = match made {
                Ok((evidence, descriptor)) => {
                    json!({"evidence": evidence, "descriptor": descriptor})
                }
                Err(error) => json!({"failed": error}),
            };
        }
        for id in MEMORIES.iter().filter(|id| **id != "corrnew") {
            let answer = world.commit(id, vec![insert(id, id)]).await;
            seed["told"][format!("insert {id}")] = said(&answer).into();
        }
        let theirs_insert = commit_request(
            &elsewhere,
            "theirkeep",
            "theirkeep",
            vec![insert("theirkeep", "theirkeep")],
        );
        seed["told"]["insert theirkeep"] =
            said(&world.call(Some(theirs), theirs_insert).await).into();
        let cited = seed["same"]["evidence"].as_str().unwrap().to_owned();
        seed["told"]["cite"] = cite(&store, "dec-citer", &cited, false, "seed").into();
        world.fill(fill, 0).await;
        seed["told"]["materialized"] = materialize(&store).into();
        // What takes things out, each in the product's own way.
        let oid = "0123456789abcdef0123456789abcdef01234567";
        let mark = |id: &str, event: &str| {
            let mut operation = json!({"op": "disposition", "object_id": id, "event": event});
            if event == "contradict" {
                operation["evidence_ref"] = json!({"path": "src/lib.rs", "git_object_id": oid});
            }
            operation
        };
        let takes = [
            ("erase", erase("erased")),
            (
                "correct",
                supersede("corrold", "corrnew", 2, &words("corrnew")),
            ),
            ("retire", retire_decision("retired")),
            ("stale", mark("stale", "mark_stale")),
            ("reject", mark("rejected", "explicit_reject")),
            ("contradict", mark("disputed", "contradict")),
        ];
        for (key, operation) in takes {
            let answer = world.commit(key, vec![operation]).await;
            seed["told"][key] = said(&answer).into();
        }
        let delete = |session: &str| json!({"method": "session.delete", "session_id": session});
        seed["told"]["delete the session gone"] =
            said(&world.call(Some(gone), delete(GONE)).await).into();
        seed["told"]["the second workspace deletes its session"] =
            said(&world.call(Some(theirs), delete(SESSION)).await).into();
        let swept = store.expire_harness_captures(now());
        seed["told"]["sweep"] = match swept {
            Ok(swept) => format!("retired {} kept {}", swept.retired, swept.retained),
            Err(error) => format!("failed: {error:?}"),
        }
        .into();
        seed["told"]["materialized again"] = materialize(&store).into();
        seed["told"]["erase repeated"] =
            said(&world.commit("erase", vec![erase("erased")]).await).into();
        seed["told"]["first build"] = settle(&world.daemon, 600).await.into();
        seed["told"]["seeded in ms"] = json!(began.elapsed().as_millis() as u64);
        std::fs::write(
            case.join("seed.json"),
            serde_json::to_string_pretty(&seed).unwrap(),
        )
        .unwrap();
        world.seed = seed;
        world
    }

    /// `count` memories and as many messages of the first workspace from the number `from` on, which stand: each of
    /// words that no other row holds. A memory's two texts have 12 words each and a message has 60.
    async fn fill(&self, count: usize, from: usize) {
        let store = self.store();
        let ours = self.daemon.project().to_owned();
        let rows: Vec<Value> = (from..from + count)
            .map(|row| {
                let id = format!("fill{row}m");
                insert(&id, &id)
            })
            .collect();
        for (part, rows) in rows.chunks(128).enumerate() {
            let key = format!("fill-{from}-{part}");
            let answer = self.commit(&key, rows.to_vec()).await;
            assert_eq!(answer["state"]["kind"], "available", "{answer}");
        }
        for row in from..from + count {
            let (id, text) = (format!("msg-fill{row}"), prose(&format!("fill{row}t"), 60));
            capture(&store, &ours, SESSION, &id, &text, now()).expect("a filling message");
        }
    }

    /// The case behind an end of the process: a daemon that recovers the root, and the seed's record.
    async fn reopened(case: &Path) -> Self {
        let began = Instant::now();
        let seed = std::fs::read_to_string(case.join("seed.json")).expect("the seed's record");
        let daemon = start(case, false).await;
        let elsewhere = case.join("w2");
        let [_, theirs_kept, _, late] = Self::routes(&daemon, &elsewhere).await;
        Self {
            daemon,
            elsewhere,
            theirs_kept,
            late,
            seed: serde_json::from_str(&seed).unwrap(),
            began,
        }
    }
}

/// The limits of `query_route_handler.rs`, so that a `retrieval.query` ranks the family's rows.
fn limits() -> daemon::query_route::QueryRouteLimits {
    use std::num::NonZeroUsize;

    use retrieval::fusion::{FusionParameters, LaneWeights};

    let of = |count: usize| NonZeroUsize::new(count).unwrap();
    let weights = LaneWeights {
        exact: 1.0,
        lexical: 1.0,
        dense: 1.0,
    };
    daemon::query_route::QueryRouteLimits {
        query_bytes: of(256),
        probes: of(16),
        lexical_scan_rows: of(256),
        lexical_accepted: of(64),
        lexical_qualifying_matches: of(10_000),
        lexical_rank_budget: of(15_000),
        validation_batch: of(16),
        exact_page_rows: of(16),
        exact_pages: of(4),
        fused_union: of(64),
        result_rows: of(32),
        response_bytes: of(1 << 16),
        deadline_ceiling: Duration::from_secs(20),
        fusion: FusionParameters::new(weights, 60.0).unwrap(),
        dense: None,
    }
}

/// Lets the lifecycle's owner run its own slices until its record has stood at a current family for 300 ms, and
/// answers in words where it does not within `within` seconds.
async fn settle(daemon: &KernelDaemon, within: u64) -> String {
    if let Some(owner) = daemon.handler().search_lifecycle() {
        owner.wake_slices_for_test();
    }
    tokio::time::sleep(Duration::from_millis(150)).await;
    let (started, mut since) = (Instant::now(), Instant::now());
    while since.elapsed() < Duration::from_millis(300) {
        if !record(daemon).starts_with("Current") {
            since = Instant::now();
        }
        if started.elapsed() > Duration::from_secs(within) {
            return format!("no current family within {within} s ({})", record(daemon));
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    format!(
        "at a current family after {} ms",
        started.elapsed().as_millis()
    )
}

/// Sends the operator's rebuild and answers the attempt it recorded, or the answer in words.
async fn request_rebuild(daemon: &KernelDaemon) -> Result<String, String> {
    let request = envelope("search.lifecycle.rebuild", daemon.project(), json!({}));
    let recorded = match daemon.outcome(request).await {
        PreparedOutcome::Response(output) => output.json_for_test().unwrap().clone(),
        PreparedOutcome::Error { code, message } => json!({"error": code, "message": message}),
        PreparedOutcome::Streamed => json!({"error": "streamed"}),
    };
    if recorded["kind"] != "recorded" {
        return Err(format!("the request answered {recorded}"));
    }
    Ok(recorded["attempt_id"].as_str().unwrap().to_owned())
}

/// Waits until the record is current at the attempt `attempt`, and answers how long that took.
async fn until_current(daemon: &KernelDaemon, attempt: &str, within: u64) -> String {
    let started = Instant::now();
    let want = format!("Current {attempt}");
    while record(daemon) != want {
        if started.elapsed() > Duration::from_secs(within) {
            return format!("not current within {within} s ({})", record(daemon));
        }
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
    format!("current after {} ms", started.elapsed().as_millis())
}

/// Whether the object of the bytes `text` stands whole under the data root `root`.
fn object_stands(root: &Path, text: &str) -> &'static str {
    let digest = sha256_hex(text.as_bytes());
    let object = root.join(OBJECTS).join(&digest[..2]).join(&digest[2..]);
    match std::fs::read(object) {
        Ok(bytes) if bytes == text.as_bytes() => "stands",
        Ok(_) => "stands with other bytes",
        Err(_) => "gone",
    }
}

/// In how many of the projection's databases below `root` a cell holds `needle`: of the families, and of the seeds.
fn cells(root: &Path, needle: &str) -> String {
    let mut counts = Vec::new();
    for (directory, database) in [(FAMILIES, "search/search.sqlite"), (SEEDS, "search.sqlite")] {
        let (mut stores, mut holding, mut unread) = (0, 0, 0);
        for entry in std::fs::read_dir(root.join(directory))
            .into_iter()
            .flatten()
            .flatten()
        {
            let path = entry.path().join(database);
            if !path.exists() {
                continue;
            }
            stores += 1;
            let read_only = OpenFlags::SQLITE_OPEN_READ_ONLY;
            let open = if directory == SEEDS {
                let flags = read_only | OpenFlags::SQLITE_OPEN_URI;
                Connection::open_with_flags(storage::immutable_uri(&path), flags)
            } else {
                Connection::open_with_flags(&path, read_only)
            };
            match open {
                // A database that a build in work has half written holds no table, which `rows_holding` panics at.
                Ok(store) => {
                    let held = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        !rows_holding(&store, needle).is_empty()
                    }));
                    match held {
                        Ok(true) => holding += 1,
                        Ok(false) => {}
                        Err(_) => unread += 1,
                    }
                }
                Err(_) => unread += 1,
            }
        }
        let place = if directory == FAMILIES {
            "families"
        } else {
            "seeds"
        };
        let unread = if unread > 0 {
            format!(" ({unread} unread)")
        } else {
            String::new()
        };
        counts.push(format!("{holding} of {stores} {place}{unread}"));
    }
    counts.join(", ")
}

fn word(live: Option<bool>) -> &'static str {
    match live {
        Some(true) => "live",
        Some(false) => "ended",
        None => "no row",
    }
}

impl World {
    /// A read of the stored bytes `text` by the evidence `evidence`.
    fn evidence_read(&self, evidence: &str, text: &str) -> String {
        let handle = ArtifactHandle {
            digest: sha256_hex(text.as_bytes()),
            evidence_id: evidence.to_owned(),
        };
        match self.store().read_artifact(&handle) {
            Ok(bytes) if bytes == text.as_bytes() => "the text".to_owned(),
            Ok(_) => "other bytes".to_owned(),
            Err(error) => format!("no ({:?})", error.kind()),
        }
    }

    /// Whether the evidence and the descriptor of the seed's capture `name` are live.
    fn standing(&self, name: &str) -> String {
        let Some(evidence) = self.evidence(name) else {
            return "not seeded".to_owned();
        };
        let descriptor = self.seed[name]["descriptor"].as_str().unwrap().to_owned();
        let store = kernel(self.root());
        let live = |sql: &str, id: &str| -> Option<bool> {
            store.query_row(sql, [id], |row| row.get(0)).ok()
        };
        let sql = "SELECT invalidated_commit_seq IS NULL FROM evidence_meta WHERE evidence_id=?1";
        let evidence = live(sql, &evidence);
        let sql = "SELECT invalidated_commit_seq IS NULL FROM observations WHERE object_id=?1";
        format!(
            "evidence {}, descriptor {}",
            word(evidence),
            word(live(sql, &descriptor))
        )
    }

    async fn read(&self, more: Value) -> Value {
        let mut request = json!({
            "method": "kernel.read",
            "session_id": SESSION,
            "project_root": self.daemon.project().to_str().unwrap(),
            "surface": "explicit_search",
            "as_of": null,
            "gated": false,
        });
        for (key, value) in more.as_object().unwrap() {
            request[key] = value.clone();
        }
        self.call(None, request).await
    }

    /// What a read's answer holds of the memory `object`.
    fn row_of(read: &Value, object: &str) -> String {
        let Some(rows) = read["rows"].as_array() else {
            return format!("no answer ({})", said(read));
        };
        let Some(row) = rows.iter().find(|row| row["object"]["object_id"] == object) else {
            return format!("no row of {}", rows.len());
        };
        match row["decision"]["payload"]["summary"].as_str() {
            None => "a row with no text".to_owned(),
            Some("[redacted:operator]") => "the marker".to_owned(),
            Some(_) => "its words".to_owned(),
        }
    }

    /// One `retrieval.query` for two words of `text` on `route` under `deadline_ms`: what it answered, and whether
    /// the answer holds an entry.
    async fn query(
        &self,
        route: Option<RouteHandle>,
        root: &Path,
        text: &str,
        destination: &str,
        deadline_ms: u64,
    ) -> (String, bool) {
        let asked: Vec<&str> = text.split(' ').take(2).collect();
        let session = if route.is_some() {
            "h328-b-kept"
        } else {
            SESSION
        };
        let request = json!({
            "method": "retrieval.query",
            "session_id": session,
            "project_root": root.to_str().unwrap(),
            "query": asked.join(" "),
            "remaining_ms": deadline_ms,
            "destination": destination,
        });
        let answer = self.call(route, request).await;
        // An entry holds no text: it names an occurrence, and a memory by its record. The words asked for are of one
        // text alone, so an entry is that text's row.
        let entries: Vec<String> = (answer["entries"].as_array().into_iter().flatten())
            .map(|entry| {
                let occurrence = entry["occurrence_id"].as_str().unwrap_or("?");
                let occurrence = &occurrence[..8.min(occurrence.len())];
                let of = &entry["canonical"];
                match of["decision_object_id"].as_str() {
                    Some(record) => {
                        let visibility = of["visibility"].as_str().unwrap_or("?");
                        format!(
                            "{occurrence}:{record}@{}/{visibility}",
                            of["source_revision"]
                        )
                    }
                    None => occurrence.to_owned(),
                }
            })
            .collect();
        let holds = !entries.is_empty();
        let kind = answer["kind"].as_str().unwrap_or("?");
        let mut told = format!("{kind} {} [{}]", entries.len(), entries.join(" "));
        for member in ["terminal", "reason", "error"] {
            if let Some(value) = answer[member].as_str() {
                told = format!("{told} {value}");
            }
        }
        if answer["degraded"] == true {
            told = format!("{told} degraded");
        }
        (told, holds)
    }

    /// [`Self::query`] in the first workspace, in words.
    async fn ask(&self, tag: &str, destination: &str) -> String {
        let ours = self.daemon.project().to_owned();
        let (told, holds) = self
            .query(None, &ours, &words(tag), destination, 5_000)
            .await;
        format!("{told}, {}", if holds { "served" } else { "nothing" })
    }

    /// [`Self::query`] in the second workspace, on the route of its session that stands.
    async fn ask_theirs(&self, tag: &str) -> String {
        let (told, holds) = self
            .query(
                Some(self.theirs_kept),
                &self.elsewhere,
                &words(tag),
                "local",
                5_000,
            )
            .await;
        format!("{told}, {}", if holds { "served" } else { "nothing" })
    }

    /// The fixed questions, each answered in words that hold no id of this run.
    async fn questions(&self) -> Map<String, Value> {
        let (root, store) = (self.root().to_owned(), self.store());
        let mut told = Map::new();
        let mut tell = |question: String, answer: String| {
            told.insert(question, answer.into());
        };
        for object in MEMORIES.iter().chain(&["theirkeep"]) {
            let by_id = self.read(json!({"object_ids": [object]})).await;
            tell(format!("K-id {object}"), Self::row_of(&by_id, object));
            let asked: Vec<String> = prose(object, 2).split(' ').map(str::to_owned).collect();
            let search = json!({"matching": asked.join(" "), "decisions_of": "memory"});
            tell(
                format!("K-words {object}"),
                Self::row_of(&self.read(search).await, object),
            );
            tell(format!("Q {object}"), self.ask(object, "local").await);
            tell(format!("Q2 {object}"), self.ask_theirs(object).await);
            tell(format!("F {object}"), cells(&root, &words(object)));
        }
        for tag in MESSAGES.iter().chain(&["theirs"]) {
            tell(format!("Q {tag}"), self.ask(tag, "local").await);
            tell(format!("Q-remote {tag}"), self.ask(tag, "remote").await);
            tell(format!("Q2 {tag}"), self.ask_theirs(tag).await);
            tell(format!("F {tag}"), cells(&root, &words(tag)));
            tell(
                format!("object {tag}"),
                object_stands(&root, &words(tag)).to_owned(),
            );
        }
        for name in MESSAGES.iter().chain(&["seeded", "theirs"]) {
            let Some(evidence) = self.evidence(name) else {
                tell(format!("E {name}"), "not seeded".to_owned());
                continue;
            };
            let tag = if *name == "seeded" { "same" } else { name };
            tell(
                format!("E {name}"),
                self.evidence_read(&evidence, &words(tag)),
            );
            tell(
                format!("C {name}"),
                cite(&store, "dec-keep", &evidence, true, "probe"),
            );
            tell(format!("rows {name}"), self.standing(name));
        }
        let sql = "SELECT COUNT(*) FROM observations WHERE observation_kind='source_descriptor'
                   AND invalidated_commit_seq IS NULL";
        let live: i64 = kernel(&root)
            .query_row(sql, [], |row| row.get(0))
            .unwrap_or(-1);
        tell("live source descriptors".to_owned(), live.to_string());
        tell(
            "the tip".to_owned(),
            store.tip().map_or("?".to_owned(), |tip| tip.to_string()),
        );
        tell(
            "the lifecycle's record".to_owned(),
            record(&self.daemon).split(' ').next().unwrap().to_owned(),
        );
        told
    }
}

/// Readers at work: each thread asks without a pause until it is told to stop, and keeps one line an answer:
/// the thread, the reader, what was asked for, the millisecond at which it was asked, how long the answer took, what
/// it said, and whether it held a word of the text asked for.
struct Load {
    stop: Arc<AtomicBool>,
    threads: Vec<std::thread::JoinHandle<Vec<String>>>,
}

const ASKED: [&str; 16] = [
    "keep", "same", "plain", "erased", "corrold", "corrnew", "retired", "stale", "rejected",
    "disputed", "expired", "expiring", "gone", "late", "latera", "theirs",
];

impl Load {
    fn start(world: &Arc<World>, readers: usize, deadline_ms: u64) -> Self {
        Self::start_with(world, readers, deadline_ms, true)
    }

    /// `readers` readers of the search, and with `others` one of each other reader beside them.
    fn start_with(world: &Arc<World>, readers: usize, deadline_ms: u64, others: bool) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let runtime = tokio::runtime::Handle::current();
        let mut threads = Vec::new();
        let mut spawn = |name: String, kind: &'static str| {
            let (world, stop, runtime) = (world.clone(), stop.clone(), runtime.clone());
            threads.push(std::thread::spawn(move || {
                let mut lines = Vec::new();
                let mut turn = 0_usize;
                while !stop.load(Ordering::SeqCst) {
                    let (asked_at, started) = (world.at(), Instant::now());
                    let (tag, told, holds) = runtime.block_on(world.one(kind, turn, deadline_ms));
                    let took = started.elapsed().as_micros();
                    lines.push(format!(
                        "{name}\t{kind}\t{tag}\t{asked_at}\t{took}\t{told}\t{holds}"
                    ));
                    turn += 1;
                }
                lines
            }));
        };
        for reader in 0..readers {
            spawn(format!("q{reader}"), "Q");
        }
        if others {
            spawn("q2".to_owned(), "Q2");
            spawn("k".to_owned(), "K");
            spawn("kg".to_owned(), "K-gated");
            spawn("ka".to_owned(), "K-auto");
            spawn("ec".to_owned(), "EC");
        }
        Self { stop, threads }
    }

    fn stopped(self) -> Vec<String> {
        self.stop.store(true, Ordering::SeqCst);
        let mut lines = Vec::new();
        for thread in self.threads {
            lines.extend(
                thread
                    .join()
                    .unwrap_or_else(|_| vec!["a reader's thread panicked".to_owned()]),
            );
        }
        lines
    }
}

impl World {
    /// One question of the reader `kind` at its `turn`: what it asked for, what it was told, and whether the answer
    /// held a word of the text asked for.
    async fn one(&self, kind: &str, turn: usize, deadline_ms: u64) -> (String, String, bool) {
        let ours = self.daemon.project().to_owned();
        match kind {
            "Q" => {
                let tag = ASKED[turn % ASKED.len()];
                let (told, holds) = self
                    .query(None, &ours, &words(tag), "local", deadline_ms)
                    .await;
                (tag.to_owned(), told, holds)
            }
            "Q2" => {
                let tag = ["same", "theirs", "theirkeep", "keep", "plain"][turn % 5];
                let route = Some(self.theirs_kept);
                let (told, holds) = self
                    .query(route, &self.elsewhere, &words(tag), "local", deadline_ms)
                    .await;
                (tag.to_owned(), told, holds)
            }
            // The gated read that a session's block is made of: how many rows, or the state in the place of rows.
            "K-auto" => {
                let read = self
                    .read(json!({"surface": "auto_inject", "gated": true}))
                    .await;
                let told = match read["rows"].as_array() {
                    Some(rows) => format!("rows {}", rows.len()),
                    None => format!("no answer ({})", said(&read)),
                };
                tokio::time::sleep(Duration::from_millis(5)).await;
                ("block".to_owned(), told, read["rows"].is_array())
            }
            "K" | "K-gated" => {
                let tag = ["keep", "erased", "latera", "corrold", "corrnew"][turn % 5];
                let asked: Vec<String> = prose(tag, 2).split(' ').map(str::to_owned).collect();
                // A gated read takes no words, so it is asked for the record by its id.
                let more = if kind == "K" {
                    json!({"matching": asked.join(" "), "decisions_of": "memory"})
                } else {
                    json!({"object_ids": [tag], "gated": true})
                };
                let read = self.read(more).await;
                let told = Self::row_of(&read, tag);
                let holds = told == "its words";
                tokio::time::sleep(Duration::from_millis(5)).await;
                (tag.to_owned(), told, holds)
            }
            _ => {
                let name = ["same", "plain", "expiring", "late", "gone", "expired"][turn % 6];
                let Some(evidence) = self.evidence(name) else {
                    return (name.to_owned(), "not seeded".to_owned(), false);
                };
                let cited = cite(&self.store(), "dec-keep", &evidence, true, "load");
                let read = self.evidence_read(&evidence, &words(name));
                let holds = read == "the text";
                tokio::time::sleep(Duration::from_millis(5)).await;
                (name.to_owned(), format!("C {cited}; E {read}"), holds)
            }
        }
    }
}

/// The events of a role: the lifecycle's record at each change, as a thread reads it every two milliseconds, each
/// point that a slice passes, and what the role itself did, each with its millisecond.
#[derive(Clone, Default)]
struct Events(Arc<Mutex<Vec<String>>>);

impl Events {
    fn say(&self, at: u128, what: String) {
        self.0.lock().unwrap().push(format!("{at}\t{what}"));
    }

    fn watch(&self, world: &Arc<World>, stop: &Arc<AtomicBool>) -> std::thread::JoinHandle<()> {
        let (events, watched, stop) = (self.clone(), world.clone(), stop.clone());
        if let Some(owner) = world.daemon.handler().search_lifecycle() {
            let (events, began) = (self.clone(), world.began);
            owner.tap_slice_events_for_test(move |event: &SliceEvent| {
                let event = format!("{event:?}");
                let event = event
                    .split(['{', '('])
                    .next()
                    .unwrap_or("?")
                    .trim()
                    .to_owned();
                events.say(began.elapsed().as_millis(), format!("slice {event}"));
            });
        }
        std::thread::spawn(move || {
            let mut last = String::new();
            while !stop.load(Ordering::SeqCst) {
                let now = record(&watched.daemon);
                if now != last {
                    events.say(watched.at(), format!("record {now}"));
                    last = now;
                }
                std::thread::sleep(Duration::from_millis(2));
            }
        })
    }
}

impl World {
    /// What a writer does while a rebuild runs, and what it was told, with the milliseconds it took.
    async fn inside(&self, name: &str) -> String {
        let (store, started) = (self.store(), Instant::now());
        let delete = |session: &str| json!({"method": "session.delete", "session_id": session});
        let told = match name {
            // Half an hour and a minute pass, which is past the deadline of the capture `expiring`, and the sweep runs.
            "expire" => {
                pass(DAY / 48 + 60_000);
                let swept = match store.expire_harness_captures(now()) {
                    Ok(swept) => format!("sweep retired {} kept {}", swept.retired, swept.retained),
                    Err(error) => format!("sweep failed: {error:?}"),
                };
                format!("{swept}, materializer {}", materialize(&store))
            }
            // The sweep alone, at the clock as it stands.
            "sweep" => match store.expire_harness_captures(now()) {
                Ok(swept) => format!("sweep retired {} kept {}", swept.retired, swept.retained),
                Err(error) => format!("sweep failed: {error:?}"),
            },
            "materialize" => format!("materializer {}", materialize(&store)),
            "delete" => {
                let answer = said(&self.call(Some(self.late), delete(LATE)).await);
                format!("{answer}, materializer {}", materialize(&store))
            }
            "erase" => {
                let answer = said(&self.commit("erase-latera", vec![erase("latera")]).await);
                format!("{answer}, materializer {}", materialize(&store))
            }
            "commit" => {
                let id = format!("added{}", self.at());
                let answer = said(&self.commit(&id, vec![insert(&id, &id)]).await);
                format!("{answer}, materializer {}", materialize(&store))
            }
            "collect" => match store.run_staging_maintenance(now()) {
                Ok(done) => format!("collector took {}", done.artifact_gc.reclaimed_objects),
                Err(error) => format!("collector failed: {error:?}"),
            },
            other => panic!("no operation {other}"),
        };
        format!("{told} ({} ms)", started.elapsed().as_millis())
    }

    /// The files of the search projection below the data root, each with its size.
    fn index_files(&self) -> Vec<(PathBuf, u64)> {
        fn walk(directory: &Path, found: &mut Vec<(PathBuf, u64)>) {
            for entry in std::fs::read_dir(directory).into_iter().flatten().flatten() {
                let path = entry.path();
                if path.is_dir() && !path.is_symlink() {
                    walk(&path, found);
                } else {
                    let size = entry.metadata().map_or(0, |meta| meta.len());
                    found.push((path, size));
                }
            }
        }
        let mut found = Vec::new();
        for directory in [FAMILIES, SEEDS, "search-lifecycle/"] {
            walk(&self.root().join(directory), &mut found);
        }
        found.sort();
        found
    }

    /// Removes a part of the index under the running daemon: `dir:<name>` a whole directory below the data root,
    /// `file:<suffix>` each file of the index whose path ends so. Answers what it removed.
    fn remove(&self, what: &str) -> String {
        let root = self.root().to_owned();
        if let Some(directory) = what.strip_prefix("dir:") {
            let gone = std::fs::remove_dir_all(root.join(directory));
            return format!(
                "{directory}: {}",
                gone.map_or_else(|error| error.to_string(), |()| "removed".to_owned())
            );
        }
        // `seed:<name>` and `family:<name>` take each file of that name of a seed or of a family alone.
        let (below, suffix) = match what.split_once(':') {
            Some(("seed", name)) => (SEEDS, name),
            Some(("family", name)) => (FAMILIES, name),
            Some(("file", suffix)) => ("", suffix),
            _ => panic!("dir:, file:, seed: or family:"),
        };
        let mut removed = Vec::new();
        for (path, size) in self.index_files() {
            let named = path.strip_prefix(&root).unwrap().display().to_string();
            let is_named = below.is_empty() || path.file_name().is_some_and(|name| name == suffix);
            if named.starts_with(below) && named.ends_with(suffix) && is_named {
                let gone = std::fs::remove_file(&path);
                removed.push(format!(
                    "{named} ({size} bytes): {}",
                    gone.map_or_else(|e| e.to_string(), |()| "removed".to_owned())
                ));
            }
        }
        if removed.is_empty() {
            format!("no file ends {suffix}")
        } else {
            removed.join("; ")
        }
    }
}

fn env_number(name: &str, default: u64) -> u64 {
    std::env::var(name).map_or(default, |value| value.parse().unwrap())
}

impl World {
    /// Damages the newest seed or the newest family under the running daemon and answers what it did: `flip` one
    /// byte of the seed's database where it lies, `swap` a copy of the database with one other byte into its place,
    /// `add` a file to the seed's directory, `family-flip` one byte of the family's database where it lies.
    fn damage(&self, how: &str) -> String {
        use std::io::{Read as _, Seek as _, SeekFrom, Write as _};
        let (below, name) = if how == "family-flip" {
            (FAMILIES, "search/search.sqlite")
        } else {
            (SEEDS, "search.sqlite")
        };
        let root = self.root().to_owned();
        let newest = (self.index_files().into_iter())
            .map(|(path, _)| path)
            .filter(|path| {
                path.strip_prefix(&root).unwrap().starts_with(below) && path.ends_with(name)
            })
            .max_by_key(|path| {
                std::fs::metadata(path)
                    .and_then(|meta| meta.modified())
                    .ok()
            });
        let Some(path) = newest else {
            return "no database".to_owned();
        };
        let flip = |file: &Path| -> std::io::Result<()> {
            let mut file = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(file)?;
            let mut byte = [0_u8];
            file.seek(SeekFrom::Start(4096 + 17))?;
            file.read_exact(&mut byte)?;
            file.seek(SeekFrom::Start(4096 + 17))?;
            file.write_all(&[byte[0] ^ 0x55])?;
            file.sync_all()
        };
        let done = match how {
            "flip" | "family-flip" => flip(&path),
            "swap" => {
                let beside = path.with_extension("swap");
                std::fs::copy(&path, &beside)
                    .and_then(|_| flip(&beside))
                    .and_then(|()| std::fs::rename(&beside, &path))
            }
            "add" => std::fs::write(path.with_file_name("stray"), b"stray"),
            other => panic!("no damage {other}"),
        };
        let named = path.strip_prefix(&root).unwrap().display().to_string();
        format!(
            "{how} {named}: {}",
            done.map_or_else(|error| error.to_string(), |()| "done".to_owned())
        )
    }

    /// A search for a memory and for a message that stand, and one in the second workspace, in words.
    async fn quick(&self) -> String {
        let (keep, same) = (
            self.ask("keep", "local").await,
            self.ask("same", "local").await,
        );
        format!(
            "Q keep: {keep} | Q same: {same} | Q2 theirs: {}",
            self.ask_theirs("theirs").await
        )
    }
}

/// Seeds a case, or reopens the one that `H328_REOPEN` says an earlier process left, and takes the steps of
/// `H328_STEPS` in their order. Writes `<case>/<H328_OUT>.json` (each probe's answers and what each step said),
/// `.samples.tsv` (one line an answer of a reader at work) and `.events.tsv`.
#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
#[ignore = "a role of the outside seat h328's harness, started by its driver"]
async fn h328_run() {
    let Some(case) = std::env::var_os("H328_CASE").map(PathBuf::from) else {
        return;
    };
    let steps = std::env::var("H328_STEPS").expect("H328_STEPS names the steps");
    let out = std::env::var("H328_OUT").unwrap_or_else(|_| "run".to_owned());
    let (readers, deadline) = (
        env_number("H328_READERS", 4) as usize,
        env_number("H328_DEADLINE_MS", 2_000),
    );
    let fill = env_number("H328_FILL", 0) as usize;
    let mut world = Arc::new(if std::env::var_os("H328_REOPEN").is_some() {
        World::reopened(&case).await
    } else {
        World::seeded(&case, fill).await
    });
    let (events, mut phases, mut samples) = (Events::default(), Map::new(), Vec::new());
    let write = |phases: &Map<String, Value>, samples: &[String], events: &Events| {
        let text = serde_json::to_string_pretty(&Value::Object(phases.clone())).unwrap();
        std::fs::write(case.join(format!("{out}.json")), text).unwrap();
        std::fs::write(
            case.join(format!("{out}.samples.tsv")),
            samples.join("\n") + "\n",
        )
        .unwrap();
        let events = events.0.lock().unwrap().join("\n") + "\n";
        std::fs::write(case.join(format!("{out}.events.tsv")), events).unwrap();
    };
    phases.insert("seed".to_owned(), world.seed["told"].clone());
    let stop = Arc::new(AtomicBool::new(false));
    let mut watcher = Some(events.watch(&world, &stop));
    for (number, step) in steps.split(',').enumerate() {
        let (name, argument) = step.split_once('=').unwrap_or((step, ""));
        let (began, at) = (Instant::now(), world.at());
        events.say(at, format!("step {step}"));
        let told: Value = match name {
            "probe" => Value::Object(world.questions().await),
            "files" => {
                let root = world.root().to_owned();
                let files = world.index_files().into_iter().map(|(path, size)| {
                    format!("{} {size}", path.strip_prefix(&root).unwrap().display())
                });
                json!(files.collect::<Vec<_>>())
            }
            // The operator's rebuild, waited for until the record is current or the seconds named have passed.
            "rebuild" => match request_rebuild(&world.daemon).await {
                Ok(attempt) => {
                    let within = argument.parse().unwrap_or(1_800);
                    until_current(&world.daemon, &attempt, within).await.into()
                }
                Err(told) => told.into(),
            },
            // The operator's way out of a record that does not advance: a disable, or an authorized recovery.
            "disable" | "recover" => {
                let body = if name == "recover" {
                    json!({"authorization_ref": "operator:h328"})
                } else {
                    json!({})
                };
                let method = format!("search.lifecycle.{name}");
                let request = envelope(&method, world.daemon.project(), body);
                let answer = world.call(None, request).await;
                let word = |member: &str| answer[member].as_str().unwrap_or("-").to_owned();
                format!(
                    "{} {} {} {}",
                    word("kind"),
                    word("terminal"),
                    word("reason"),
                    word("error")
                )
                .into()
            }
            // What the operator's status says: the record, the admission and the progress.
            "status" => {
                let request =
                    envelope("search.lifecycle.status", world.daemon.project(), json!({}));
                world.call(None, request).await
            }
            // Readers at work for a second and a half, the operator's rebuild with the writers named behind `=`
            // at work inside it, and readers still at work for a second and a half behind the current record.
            "load-rebuild" | "abort-in-rebuild" => {
                let load = Load::start(&world, readers, deadline);
                tokio::time::sleep(Duration::from_millis(1_500)).await;
                events.say(world.at(), "the rebuild is requested".to_owned());
                let requested = request_rebuild(&world.daemon).await;
                events.say(world.at(), format!("the request answered {requested:?}"));
                let mut told = Vec::new();
                if name == "abort-in-rebuild" {
                    tokio::time::sleep(Duration::from_millis(argument.parse().unwrap())).await;
                    events.say(
                        world.at(),
                        format!("the process ends, the record {}", record(&world.daemon)),
                    );
                    samples.extend(load.stopped());
                    phases.insert(format!("{number} {step}"), "the process ended here".into());
                    write(&phases, &samples, &events);
                    std::process::abort();
                }
                for writer in argument.split('+').filter(|writer| !writer.is_empty()) {
                    let said = world.inside(writer).await;
                    events.say(world.at(), format!("{writer}: {said}"));
                    told.push(format!("{writer}: {said}"));
                }
                if let Ok(attempt) = &requested {
                    told.push(until_current(&world.daemon, attempt, 1_800).await);
                }
                events.say(world.at(), "the record is current".to_owned());
                tokio::time::sleep(Duration::from_millis(1_500)).await;
                samples.extend(load.stopped());
                format!("{requested:?}; {}", told.join("; ")).into()
            }
            // Readers at work across a commit, as behind a restart, where a commit has the daemon rebuild by itself:
            // until the record is current at another attempt than before, or the milliseconds named have passed.
            "load-commit" => {
                let before = record(&world.daemon);
                let load = Load::start(&world, readers, deadline);
                tokio::time::sleep(Duration::from_millis(1_500)).await;
                events.say(world.at(), "the rebuild is requested".to_owned());
                let said = world.inside("commit").await;
                events.say(world.at(), format!("commit: {said}"));
                let bound = Duration::from_millis(argument.parse().unwrap());
                let waited = Instant::now();
                let mut now = record(&world.daemon);
                while (now == before || !now.starts_with("Current")) && waited.elapsed() < bound {
                    tokio::time::sleep(Duration::from_millis(2)).await;
                    now = record(&world.daemon);
                }
                events.say(world.at(), "the record is current".to_owned());
                tokio::time::sleep(Duration::from_millis(1_500)).await;
                samples.extend(load.stopped());
                format!(
                    "{said}; from {before} to {now} in {} ms",
                    waited.elapsed().as_millis()
                )
                .into()
            }
            // Readers at work with nothing else for the milliseconds named: the same build against itself. Behind
            // `x`, how many readers of the search ask, and nobody else.
            "load" => {
                let (ms, alone) = argument.split_once('x').unwrap_or((argument, ""));
                let load = match alone.parse::<usize>() {
                    Ok(alone) => Load::start_with(&world, alone, deadline, false),
                    Err(_) => Load::start(&world, readers, deadline),
                };
                tokio::time::sleep(Duration::from_millis(ms.parse().unwrap())).await;
                samples.extend(load.stopped());
                "asked".into()
            }
            // Readers at work across a removal and for the milliseconds named behind `@`.
            "load-remove" => {
                let (what, wait) = argument.split_once('@').expect("what@ms");
                let load = Load::start(&world, readers, deadline);
                tokio::time::sleep(Duration::from_millis(1_000)).await;
                let removed = world.remove(what);
                events.say(world.at(), format!("removed {removed}"));
                tokio::time::sleep(Duration::from_millis(wait.parse().unwrap())).await;
                samples.extend(load.stopped());
                removed.into()
            }
            "remove" => world.remove(argument).into(),
            "damage" => world.damage(argument).into(),
            "q" => world.quick().await.into(),
            // Waits until the newest family holds no embedding job that is still to do, as a reader of its file.
            "embedded" => {
                let waited = Instant::now();
                let sql =
                    "SELECT COUNT(*) FROM embedding_jobs WHERE state IN ('pending','admitted')";
                loop {
                    let newest = (world.index_files().into_iter())
                        .filter(|(path, _)| path.ends_with("search/search.sqlite"))
                        .max_by_key(|(path, _)| {
                            std::fs::metadata(path)
                                .and_then(|meta| meta.modified())
                                .ok()
                        });
                    let open = newest.and_then(|(path, _)| {
                        Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).ok()
                    });
                    let left: Option<i64> =
                        open.and_then(|store| store.query_row(sql, [], |row| row.get(0)).ok());
                    if left == Some(0) || waited.elapsed() > Duration::from_secs(900) {
                        break format!(
                            "{left:?} jobs left after {} ms",
                            waited.elapsed().as_millis()
                        )
                        .into();
                    }
                    tokio::time::sleep(Duration::from_millis(500)).await;
                }
            }
            // The days named pass on the clock that the daemon and the Kernel read; the host's clock stays.
            "days" => {
                pass(argument.parse::<i64>().unwrap() * DAY);
                format!(
                    "the clock stands {} days ahead",
                    OFFSET.load(Ordering::SeqCst) / DAY
                )
                .into()
            }
            "inside" => world.inside(argument).await.into(),
            "wait" => {
                tokio::time::sleep(Duration::from_millis(argument.parse().unwrap())).await;
                record(&world.daemon).into()
            }
            "wake" => {
                if let Some(owner) = world.daemon.handler().search_lifecycle() {
                    owner.wake_slices_for_test();
                }
                "woken".into()
            }
            "settle" => settle(&world.daemon, argument.parse().unwrap_or(1_800))
                .await
                .into(),
            "erase-again" => {
                said(&world.commit("erase-latera", vec![erase("latera")]).await).into()
            }
            "restart" => {
                stop.store(true, Ordering::SeqCst);
                watcher.take().map(std::thread::JoinHandle::join);
                let Ok(ended) = Arc::try_unwrap(world) else {
                    panic!("a reader still holds the world");
                };
                let began = ended.began;
                let data = ended.daemon.shutdown_keeping_data().await;
                std::mem::forget(data);
                let mut reopened = World::reopened(&case).await;
                reopened.began = began;
                world = Arc::new(reopened);
                stop.store(false, Ordering::SeqCst);
                watcher = Some(events.watch(&world, &stop));
                "started again".into()
            }
            other => panic!("no step {other}"),
        };
        events.say(
            world.at(),
            format!("step {step} took {} ms", began.elapsed().as_millis()),
        );
        phases.insert(format!("{number} {step}"), told);
        // The answers of each step's readers stand in a file of that step.
        if !samples.is_empty() {
            let of_step = case.join(format!("{out}.{number}.samples.tsv"));
            std::fs::write(of_step, samples.join("\n") + "\n").unwrap();
            samples.clear();
        }
        write(&phases, &samples, &events);
    }
    stop.store(true, Ordering::SeqCst);
    std::process::exit(0);
}
