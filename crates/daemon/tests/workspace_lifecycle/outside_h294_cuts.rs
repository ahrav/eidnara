//! Every cut (outside seat h294, lens explore, word system; a harness for a finding and no change of a ticket).
//!
//! Six operations of the local evidence contract, each stopped behind each of its file-changing system calls. The
//! daemon runs in this test's process, as in `evidence.rs`, so that an expiry takes its clock from the test. A driver
//! outside (`outside-h294/drive.sh`) starts the role [`h294_run`] under a tracer (`outside-h294/cutter.c`) that counts
//! the calls on files under the case's data root from the instant the role creates the file `arm`, and kills the
//! process behind the N-th. The role [`h294_check`] then starts a daemon over what the kill left, asks one fixed set of
//! questions behind the start, behind a rebuild, behind the operation sent again, and behind a hundred days of the
//! daemon's own passes, and writes the answers to `check.json`.
//!
//! Both roles are ignored tests that do nothing without `H294_CASE`. Nothing here asserts an outcome that the product
//! has to hold: a role fails only where it could not be run.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::{Duration, Instant};

use daemon::claim_sources::ClaimMaterializer;
use daemon::dispatch::PreparedOutcome;
use daemon::harness_sources::{Harness, SessionIdentity, SourcePublisher, opencode_units};
use daemon::kernel_route_fixtures::{ensure_domain, ensure_route_scope, intent, sha256_hex};
use daemon::projection_gates::ProjectionHook;
use daemon::projection_lifecycle::ControlState;
use daemon::search_lifecycle_owner::SearchLifecycleOwner;
use host_runtime::RouteHandle;
use kernel::{
    ArtifactHandle, DecisionEventPayload, DecisionEventSpec, KernelError, KernelStore,
    ProviderEgress, Sensitivity,
};
use rusqlite::{Connection, OpenFlags};
use serde_json::{Map, Value, json};

use super::claims::{NOW, OBJECTS, materialize};
use super::projection::{FAMILIES, SEEDS};
use super::scene::*;
use super::support::data_files::rows_holding;
use super::support::embedding_fixtures::{identity, kernel_incarnation_id};
use super::support::kernel_daemon::{KernelDaemon, SESSION, StartOptions, commit_request};
use super::support::memory_reviewer_publish::now_ms;
use super::support::projection_gate::{campaign_json, manifest_json, write_records};

const DAY: i64 = 24 * 60 * 60 * 1000;
/// The sum of the clock's steps of this process.
static OFFSET: AtomicI64 = AtomicI64::new(0);

fn step(by: i64, case: &Path) {
    kernel::test_clock::step(by);
    let offset = OFFSET.fetch_add(by, Ordering::SeqCst) + by;
    std::fs::write(case.join("clock"), offset.to_string()).unwrap();
}

fn now() -> i64 {
    now_ms() + OFFSET.load(Ordering::SeqCst)
}

/// The words of the shared bytes, of the uncited capture, and of a memory.
fn same() -> String {
    prose("same", 12)
}

fn plain() -> String {
    prose("plain", 12)
}

struct World {
    daemon: KernelDaemon,
    case: PathBuf,
    /// The second workspace's root and its route.
    elsewhere: PathBuf,
    theirs: RouteHandle,
    /// The evidence and the descriptors of the seed, by name.
    seed: Value,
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
        let hooks = manifest_json(&identity, &ProjectionHook::ALL);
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

/// Publishes `text` as the user message `id` of the session [`SESSION`] in the workspace `project`, observed at `at`, as
/// the daemon's own source capture publishes one. Answers the evidence and the descriptor's object.
fn capture(
    store: &KernelStore,
    project: &Path,
    id: &str,
    text: &str,
    at: i64,
) -> Result<(String, String), String> {
    let domain = "harness-capture";
    let mut route = None;
    // The scope's commit answers its route to the closure alone, so each attempt sends it under a key of its own:
    // a replayed receipt would run no closure. The capture's own receipt is keyed by the unit.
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
    let session = SessionIdentity {
        project_id,
        harness: Harness::OpenCode,
        session_id: SESSION.to_owned(),
    };
    let message = json!({
        "info": {"id": id, "sessionID": SESSION, "role": "user", "time": {"created": 100}},
        "parts": [{"type": "text", "text": text}],
    });
    let units = opencode_units(&session, &message).map_err(|error| format!("{error:?}"))?;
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
fn cite(store: &KernelStore, decision_id: &str, evidence: &str, dry: bool) -> String {
    let key = format!("cite:{decision_id}:{evidence}:{dry}");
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

impl World {
    fn store(&self) -> Arc<KernelStore> {
        self.daemon.store()
    }

    fn root(&self) -> &Path {
        self.daemon.data_home()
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

    fn handle(&self, evidence: &str, text: &str) -> ArtifactHandle {
        ArtifactHandle {
            digest: sha256_hex(text.as_bytes()),
            evidence_id: evidence.to_owned(),
        }
    }
}

/// The attempt that the lifecycle's record brought to the current family.
fn current(owner: &SearchLifecycleOwner) -> Option<String> {
    match owner.lifecycle_record() {
        ControlState::Current(intent) => Some(intent.attempt_id),
        _ => None,
    }
}

/// The lifecycle's record in one word and its attempt.
fn record(daemon: &KernelDaemon) -> String {
    let owner = daemon.handler().search_lifecycle();
    let record = owner.map(|owner| format!("{:?}", owner.lifecycle_record()));
    let record = record.unwrap_or_else(|| "no owner".to_owned());
    record
        .split(['(', ' ', '{'])
        .next()
        .unwrap_or("?")
        .to_owned()
}

/// Has the operator's request rebuild the projection, as `projection::rebuild` does, and answers in words where a
/// step does not come within its bound.
async fn rebuild(daemon: &KernelDaemon) -> String {
    let bound = Duration::from_secs(40);
    if tokio::time::timeout(bound, daemon.hold_slice(current))
        .await
        .is_err()
    {
        return format!("no current family within 40 s ({})", record(daemon));
    }
    let request = super::support::kernel_daemon::envelope(
        "search.lifecycle.rebuild",
        daemon.project(),
        json!({}),
    );
    let recorded = match daemon.outcome(request).await {
        PreparedOutcome::Response(output) => output.json_for_test().unwrap().clone(),
        PreparedOutcome::Error { code, message } => json!({"error": code, "message": message}),
        PreparedOutcome::Streamed => json!({"error": "streamed"}),
    };
    if recorded["kind"] != "recorded" {
        return format!("the request answered {recorded}");
    }
    let attempt = recorded["attempt_id"].as_str().unwrap().to_owned();
    let rebuilt = move |owner: &SearchLifecycleOwner| current(owner).filter(|it| *it == attempt);
    match tokio::time::timeout(bound, daemon.hold_slice(rebuilt)).await {
        Ok(_) => "rebuilt".to_owned(),
        Err(_) => format!("recorded, not current within 40 s ({})", record(daemon)),
    }
}

impl World {
    /// A fresh case: one message of the shared bytes that the memory `citer` cites, one uncited message, the memory
    /// `note`, with `grant` a message of the shared bytes in the second workspace, and a projection built over all.
    async fn seeded(case: &Path, grant: bool) -> Self {
        let daemon = start(case, true).await;
        let elsewhere = case.join("w2");
        std::fs::create_dir_all(&elsewhere).unwrap();
        let theirs = daemon.bind_root_as(9, &elsewhere, "opencode").await;
        let (store, at) = (daemon.store(), now_ms());
        let named = |(evidence, descriptor): (String, String)| json!({"evidence": evidence, "descriptor": descriptor});
        let cited = capture(&store, daemon.project(), "msg-cited", &same(), at).unwrap();
        let uncited = capture(&store, daemon.project(), "msg-plain", &plain(), at).unwrap();
        let mut seed = json!({"at": at, "grant": grant});
        if grant {
            let seeded = capture(&store, &elsewhere, "msg-seeded", &same(), at + DAY).unwrap();
            seed["seeded"] = named(seeded);
        }
        let mut world = Self {
            daemon,
            case: case.to_owned(),
            elsewhere,
            theirs,
            seed: Value::Null,
        };
        for id in ["citer", "note"] {
            let answer = world.commit(id, vec![insert(id, id)]).await;
            assert_eq!(answer["state"]["kind"], "available", "{answer}");
        }
        assert_eq!(cite(&store, "dec-citer", &cited.0, false), "cited");
        (seed["cited"], seed["plain"]) = (named(cited), named(uncited));
        materialize(&store);
        assert_eq!(rebuild(&world.daemon).await, "rebuilt");
        std::fs::write(case.join("seed.json"), seed.to_string()).unwrap();
        world.seed = seed;
        world
    }

    /// The case behind a kill: the clock where the killed process had it, and a daemon that recovers the root.
    async fn reopened(case: &Path) -> Self {
        if let Ok(offset) = std::fs::read_to_string(case.join("clock")) {
            step(offset.trim().parse().unwrap(), case);
        }
        let seed = std::fs::read_to_string(case.join("seed.json")).expect("the seed's record");
        let daemon = start(case, false).await;
        let elsewhere = case.join("w2");
        let theirs = daemon.bind_root_as(9, &elsewhere, "opencode").await;
        Self {
            daemon,
            case: case.to_owned(),
            elsewhere,
            theirs,
            seed: serde_json::from_str(&seed).unwrap(),
        }
    }

    fn retain_until(&self, evidence: &str) -> Option<i64> {
        let sql = "SELECT retain_until FROM evidence_meta WHERE evidence_id=?1";
        let store = kernel(self.root());
        store
            .query_row(sql, [evidence], |row| row.get(0))
            .ok()
            .flatten()
    }

    /// One operation of the six, under the keys that a second sending repeats, and what the product said.
    async fn operate(&self, name: &str) -> String {
        let store = self.store();
        let delete = json!({"method": "session.delete", "session_id": SESSION});
        match name {
            "expiry" => {
                let cited = self.evidence("cited").unwrap();
                let by = self
                    .retain_until(&cited)
                    .map_or(0, |deadline| deadline - now());
                if by > 0 {
                    step(by, &self.case);
                }
                let swept = match store.expire_harness_captures(now()) {
                    Ok(swept) => format!("sweep retired {} kept {}", swept.retired, swept.retained),
                    Err(error) => format!("sweep failed: {error:?}"),
                };
                materialize(&store);
                let collected = match store.run_staging_maintenance(now()) {
                    Ok(done) => format!("collector took {}", done.artifact_gc.reclaimed_objects),
                    Err(error) => format!("collector failed: {error:?}"),
                };
                format!("{swept}, {collected}")
            }
            "erase" | "project-erase" => {
                let (key, operation) = match name {
                    "erase" => ("erase", erase("citer")),
                    _ => (
                        "delete",
                        json!({"op": "erase_project", "operator_id": OPERATOR}),
                    ),
                };
                let first = self.commit(key, vec![operation.clone()]).await;
                materialize(&store);
                let second = self.commit(key, vec![operation]).await;
                format!("{}; repeated: {}", said(&first), said(&second))
            }
            // The erase to its `done`: the erase, the claim consumer, the repeat, a rebuild, and the repeat that answers
            // `done` behind it, so that the calls of that last answer are cut as well.
            "erase-done" => {
                let first = self.commit("erase", vec![erase("citer")]).await;
                materialize(&store);
                let rebuilt = rebuild(&self.daemon).await;
                let last = self.commit("erase", vec![erase("citer")]).await;
                format!("{}; {rebuilt}; repeated: {}", said(&first), said(&last))
            }
            "session-delete" => {
                let answer = said(&self.call(None, delete).await);
                materialize(&store);
                answer
            }
            "rebuild" => rebuild(&self.daemon).await,
            // The operator's way out of a record that does not advance: a disable, then an authorized recovery, until
            // the record is current.
            "disable-recover" => {
                let project = self.daemon.project();
                let mut told = Vec::new();
                let recover = json!({"authorization_ref": "operator:h294"});
                for (method, body) in [
                    ("search.lifecycle.disable", json!({})),
                    ("search.lifecycle.recover", recover),
                ] {
                    let request = super::support::kernel_daemon::envelope(method, project, body);
                    let answer = self.call(None, request).await;
                    let word = |member: &str| answer[member].as_str().unwrap_or("-").to_owned();
                    told.push(format!(
                        "{} {} {}",
                        word("kind"),
                        word("terminal"),
                        word("reason")
                    ));
                }
                let bound = Duration::from_secs(40);
                let current = tokio::time::timeout(bound, self.daemon.hold_slice(current)).await;
                told.push(if current.is_ok() {
                    "current".to_owned()
                } else {
                    record(&self.daemon)
                });
                told.join(" | ")
            }
            "cite" => {
                let inserted = self
                    .commit("citer2", vec![insert("citer2", "citer2")])
                    .await;
                let cited = cite(
                    &store,
                    "dec-citer2",
                    &self.evidence("cited").unwrap(),
                    false,
                );
                materialize(&store);
                format!("{}, {cited}", said(&inserted))
            }
            // A citation of the capture that nothing cites yet, by a memory of its own.
            "cite-plain" => {
                let inserted = self
                    .commit("citer3", vec![insert("citer3", "citer3")])
                    .await;
                let cited = cite(
                    &store,
                    "dec-citer3",
                    &self.evidence("plain").unwrap(),
                    false,
                );
                materialize(&store);
                format!("{}, {cited}", said(&inserted))
            }
            "grant" => {
                let granted = capture(&store, &self.elsewhere, "msg-grant", &same(), now());
                materialize(&store);
                granted.map_or_else(|error| error, |_| "captured".to_owned())
            }
            "revoke" => {
                let answer = said(&self.call(Some(self.theirs), delete).await);
                materialize(&store);
                answer
            }
            // Thirty-one days pass and nothing else is done: past the deadline of each capture and of each hold.
            "month" => {
                step(31 * DAY, &self.case);
                "a month passed".to_owned()
            }
            "none" => "nothing".to_owned(),
            other => panic!("no operation {other}"),
        }
    }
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

/// The files below `directory`, by their paths below it.
fn files(directory: &Path, below: &str, found: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let name = format!("{below}/{}", entry.file_name().to_string_lossy());
        if entry.path().is_dir() {
            files(&entry.path(), &name, found);
        } else {
            found.push(name);
        }
    }
}

/// What the files alone tell, with no store opened: the two objects, and the files of the artifact store that are no
/// object.
fn files_tell(root: &Path) -> Map<String, Value> {
    let mut tell = Map::new();
    tell.insert(
        "object of the shared bytes".into(),
        object_stands(root, &same()).into(),
    );
    tell.insert(
        "object of the uncited capture".into(),
        object_stands(root, &plain()).into(),
    );
    let artifacts = root.join(OBJECTS).parent().unwrap().to_owned();
    let mut all = Vec::new();
    files(&artifacts, "", &mut all);
    let objects = all
        .iter()
        .filter(|file| file.starts_with("/objects/"))
        .count();
    let mut strays: Vec<String> = (all.into_iter())
        .filter(|file| !file.starts_with("/objects/"))
        .map(|file| file.split('/').take(3).collect::<Vec<_>>().join("/"))
        .collect();
    strays.sort();
    strays.dedup();
    tell.insert("objects".into(), objects.into());
    tell.insert(
        "artifact files that are no object".into(),
        strays.join(" ").into(),
    );
    tell
}

fn word(live: Option<bool>) -> &'static str {
    match live {
        Some(true) => "live",
        Some(false) => "ended",
        None => "no row",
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
                // A database that a killed build left half written holds no table, which `rows_holding` panics at.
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

impl World {
    fn evidence_read(&self, evidence: &str, text: &str) -> String {
        match self.store().read_artifact(&self.handle(evidence, text)) {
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

    /// The rows of evidence of the shared bytes that the seed did not make: live or ended, and what a read by each says.
    fn later_rows(&self) -> String {
        let known: Vec<String> = (["cited", "seeded"].iter())
            .filter_map(|name| self.evidence(name))
            .collect();
        let sql = "SELECT evidence_id, invalidated_commit_seq IS NULL FROM evidence_meta
                   WHERE artifact_digest=?1 ORDER BY rowid";
        let store = kernel(self.root());
        let mut statement = store.prepare(sql).unwrap();
        let rows = statement.query_map([sha256_hex(same().as_bytes())], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, bool>(1)?))
        });
        let rows: Vec<String> = (rows.unwrap().map(Result::unwrap))
            .filter(|(evidence, _)| !known.contains(evidence))
            .map(|(evidence, live)| {
                format!(
                    "{} and read: {}",
                    word(Some(live)),
                    self.evidence_read(&evidence, &same())
                )
            })
            .collect();
        if rows.is_empty() {
            "none".to_owned()
        } else {
            rows.join("; ")
        }
    }

    /// The registry's objects by kind: how many are live and how many ended.
    fn kinds(&self) -> String {
        let sql = "SELECT object_kind, SUM(invalidated_commit_seq IS NULL), SUM(invalidated_commit_seq IS NOT NULL)
                   FROM object_registry GROUP BY object_kind ORDER BY object_kind";
        let store = kernel(self.root());
        let Ok(mut statement) = store.prepare(sql) else {
            return "no answer".to_owned();
        };
        let rows = statement.query_map([], |row| {
            let (kind, live, ended): (String, i64, i64) = (row.get(0)?, row.get(1)?, row.get(2)?);
            Ok(format!("{kind} {live} live {ended} ended"))
        });
        let rows: Vec<String> = rows
            .map(|rows| rows.flatten().collect())
            .unwrap_or_default();
        rows.join(", ")
    }

    fn count(&self, sql: &str, of: &[&str]) -> i64 {
        let store = kernel(self.root());
        store
            .query_row(sql, rusqlite::params_from_iter(of), |row| row.get(0))
            .unwrap_or(-1)
    }
}

impl World {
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
            return "no row".to_owned();
        };
        match row["decision"]["payload"]["summary"].as_str() {
            None => "a row with no text".to_owned(),
            Some("[redacted:operator]") => "the marker".to_owned(),
            Some(_) => "its words".to_owned(),
        }
    }

    /// One `retrieval.query` for two words of `text` on `route`, and whether the answer holds a word of the text.
    async fn query(&self, route: Option<RouteHandle>, root: &Path, text: &str) -> String {
        let words: Vec<&str> = text.split(' ').take(2).collect();
        let request = json!({
            "method": "retrieval.query",
            "session_id": SESSION,
            "project_root": root.to_str().unwrap(),
            "query": words.join(" "),
            "remaining_ms": 5_000,
            "destination": "local",
        });
        let answer = self.call(route, request).await;
        let whole = answer.to_string();
        let holds = text.split(' ').any(|word| whole.contains(word));
        let entries = answer["entries"].as_array().map_or(0, Vec::len);
        let kind = answer["kind"].as_str().unwrap_or("?");
        let mut told = format!("{kind}, {entries} entries");
        for member in ["terminal", "reason", "error"] {
            if let Some(value) = answer[member].as_str() {
                told = format!("{told}, {member} {value}");
            }
        }
        format!(
            "{told}, {}",
            if holds {
                "holds its words"
            } else {
                "holds none of its words"
            }
        )
    }

    /// The fixed questions, each answered in words that hold no id of this run.
    async fn questions(&self) -> Map<String, Value> {
        let (root, store) = (self.root().to_owned(), self.store());
        let mut told = files_tell(&root);
        let mut tell = |question: &str, answer: String| {
            told.insert(question.to_owned(), answer.into());
        };
        let cited = self.evidence("cited").unwrap();
        tell(
            "read by the cited capture's evidence",
            self.evidence_read(&cited, &same()),
        );
        let uncited = self.evidence("plain").unwrap();
        tell(
            "read by the uncited capture's evidence",
            self.evidence_read(&uncited, &plain()),
        );
        let seeded = self.evidence("seeded");
        let seeded = seeded.map_or("not seeded".to_owned(), |it| {
            self.evidence_read(&it, &same())
        });
        tell("read by the second workspace's seeded evidence", seeded);
        for (name, of) in [
            ("cited", "the cited capture"),
            ("plain", "the uncited capture"),
        ] {
            tell(of, self.standing(name));
        }
        tell(
            "the second workspace's seeded capture",
            self.standing("seeded"),
        );
        tell("later evidence of the shared bytes", self.later_rows());
        tell(
            "a new citation of the cited capture",
            cite(&store, "dec-note", &cited, true),
        );
        for object in ["citer", "citer2", "citer3", "note"] {
            let by_id = self.read(json!({"object_ids": [object]})).await;
            tell(
                &format!("memory {object} by id"),
                Self::row_of(&by_id, object),
            );
            let words: Vec<String> = prose(object, 2).split(' ').map(str::to_owned).collect();
            let search = json!({"matching": words.join(" "), "decisions_of": "memory"});
            let by_words = self.read(search).await;
            tell(
                &format!("memory {object} by words"),
                Self::row_of(&by_words, object),
            );
        }
        let ours = self.daemon.project().to_owned();
        let texts = [
            ("the shared bytes", same()),
            ("the uncited capture's words", plain()),
            ("the citing memory's words", prose("citer", 12)),
            ("the second citing memory's words", prose("citer2", 12)),
            ("the note's words", prose("note", 12)),
        ];
        for (of, text) in &texts {
            tell(
                &format!("query for {of}"),
                self.query(None, &ours, text).await,
            );
        }
        let theirs = self
            .query(Some(self.theirs), &self.elsewhere, &same())
            .await;
        tell("query for the shared bytes, second workspace", theirs);
        let sources = "SELECT COUNT(*) FROM observations o JOIN evidence_meta e ON e.evidence_id=o.evidence_id
                       WHERE e.artifact_digest=?1 AND o.observation_kind='source_descriptor'
                         AND o.invalidated_commit_seq IS NULL";
        let rows = "SELECT COUNT(*) FROM evidence_meta WHERE artifact_digest=?1
                    AND (invalidated_commit_seq IS NULL)=(?2='live')";
        for (of, text) in &texts {
            let (held, digest) = (cells(&root, text), sha256_hex(text.as_bytes()));
            let live = self.count(sources, &[&digest]);
            let verdict = match (held.starts_with("0 of"), live) {
                (true, 0) | (false, 1..) => "agrees",
                (false, _) => "HOLDS A ROW WHOSE SOURCE IS GONE",
                (true, _) => "LACKS A ROW WHOSE SOURCE STANDS",
            };
            tell(&format!("cells with {of}"), held);
            tell(&format!("live descriptors of {of}"), live.to_string());
            tell(
                &format!("the index against the sources of {of}"),
                verdict.to_owned(),
            );
            let (live, ended) = (
                self.count(rows, &[&digest, "live"]),
                self.count(rows, &[&digest, "ended"]),
            );
            tell(
                &format!("rows of evidence of {of}"),
                format!("{live} live, {ended} ended"),
            );
        }
        let sql =
            "SELECT COUNT(*) FROM decisions WHERE object_id=?1 AND invalidated_commit_seq IS NULL";
        tell(
            "live decisions citer2",
            self.count(sql, &["citer2"]).to_string(),
        );
        let sql = "SELECT COUNT(*) FROM decision_events WHERE evidence_id=?1";
        tell(
            "citations of the cited capture",
            self.count(sql, &[&cited]).to_string(),
        );
        tell(
            "citations of the uncited capture",
            self.count(sql, &[&uncited]).to_string(),
        );
        tell(
            "a new citation of the uncited capture",
            cite(&store, "dec-note", &uncited, true),
        );
        // A recount that takes nothing from the questions above: the registry's objects by kind, live and ended, the
        // holds that stand, and the references they keep.
        tell("objects of the registry by kind", self.kinds());
        let sql = "SELECT COUNT(*) FROM capture_pins WHERE released_at IS NULL";
        tell("holds that stand", self.count(sql, &[]).to_string());
        let sql = "SELECT COUNT(*) FROM capture_pin_refs WHERE released_at IS NULL";
        tell(
            "references of holds that stand",
            self.count(sql, &[]).to_string(),
        );
        tell("the lifecycle's record", record(&self.daemon));
        told
    }
}

fn spawn(world: &Arc<World>, name: &str) -> std::thread::JoinHandle<String> {
    let (world, name) = (world.clone(), name.to_owned());
    let runtime = tokio::runtime::Handle::current();
    std::thread::spawn(move || runtime.block_on(world.operate(&name)))
}

fn joined(thread: std::thread::JoinHandle<String>) -> String {
    thread.join().unwrap_or_else(|panic| {
        let text = panic.downcast_ref::<String>().cloned();
        let text = text.or_else(|| panic.downcast_ref::<&str>().map(|text| (*text).to_owned()));
        format!("PANIC: {}", text.unwrap_or_default())
    })
}

fn case() -> Option<(PathBuf, Vec<String>)> {
    let case = PathBuf::from(std::env::var_os("H294_CASE")?);
    let operations = std::env::var("H294_OPS").expect("H294_OPS names the operations");
    Some((case, operations.split(',').map(str::to_owned).collect()))
}

/// Seeds a case, creates `arm`, and runs the first operation of `H294_OPS`. With a second operation, that one is begun
/// once the tracer has created `held` (the first stands at a call's exit) or the first has ended, and `release` is
/// created once the second has answered or `H294_WAIT_MS` have passed.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "a role of the outside seat h294's harness, started by its driver"]
async fn h294_run() {
    let Some((case, operations)) = case() else {
        return;
    };
    let say = |line: String| {
        use std::io::Write as _;
        let run = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(case.join("run.txt"));
        writeln!(run.unwrap(), "{line}").unwrap();
    };
    let world = Arc::new(World::seeded(&case, std::env::var_os("H294_GRANT").is_some()).await);
    say("seeded".to_owned());
    std::fs::write(case.join("arm"), b"").unwrap();
    let started = Instant::now();
    let first = spawn(&world, &operations[0]);
    if let Some(second) = operations.get(1) {
        let held = case.join("held");
        while !held.exists() && !first.is_finished() {
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
        let stands = held.exists();
        let wait = std::env::var("H294_WAIT_MS").map_or(3000, |ms| ms.parse().unwrap());
        let (begun, mut second) = (Instant::now(), Some(spawn(&world, second)));
        while !second.as_ref().unwrap().is_finished()
            && begun.elapsed() < Duration::from_millis(wait)
        {
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
        if second.as_ref().unwrap().is_finished() {
            let answer = joined(second.take().unwrap());
            say(format!(
                "second, first held {stands}: answered in {} ms: {answer}",
                begun.elapsed().as_millis()
            ));
        } else {
            say(format!(
                "second, first held {stands}: no answer in {wait} ms"
            ));
        }
        std::fs::write(case.join("release"), b"").unwrap();
        say(format!("first: {}", joined(first)));
        if let Some(second) = second {
            say(format!("second, behind the first: {}", joined(second)));
        }
    } else {
        let answer = joined(first);
        say(format!(
            "first: {answer} in {} ms",
            started.elapsed().as_millis()
        ));
    }
    std::fs::write(case.join("done"), b"").unwrap();
    std::process::exit(0);
}

/// Starts a daemon over what a run left and writes what the questions answer: of the files alone, behind the start,
/// behind a rebuild, behind the operations sent again, and a hundred days of the daemon's passes on.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "a role of the outside seat h294's harness, started by its driver"]
async fn h294_check() {
    let Some((case, operations)) = case() else {
        return;
    };
    let mut phases = Map::new();
    let mut write = |phase: &str, asked: Map<String, Value>| {
        phases.insert(phase.to_owned(), Value::Object(asked));
        let text = serde_json::to_string_pretty(&Value::Object(phases.clone())).unwrap();
        std::fs::write(case.join("check.json"), text).unwrap();
    };
    write("killed", files_tell(&case.join("d")));
    let world = World::reopened(&case).await;
    let store = world.store();
    materialize(&store);
    let settled = settle(&world.daemon).await;
    let mut asked = world.questions().await;
    asked.insert("the lifecycle's own slices".into(), settled.into());
    write("started", asked);
    let rebuilt = rebuild(&world.daemon).await;
    let mut asked = world.questions().await;
    asked.insert("the rebuild".into(), rebuilt.into());
    write("rebuilt", asked);

    let mut again = Vec::new();
    for operation in &operations {
        again.push(format!("{operation}: {}", world.operate(operation).await));
    }
    materialize(&store);
    let rebuilt = rebuild(&world.daemon).await;
    for operation in operations
        .iter()
        .filter(|operation| operation.contains("erase"))
    {
        let answer = world.operate(operation).await;
        again.push(format!("{operation} behind the rebuild: {answer}"));
    }
    let mut asked = world.questions().await;
    asked.insert("sent again".into(), again.join(" | ").into());
    asked.insert("the rebuild".into(), rebuilt.into());
    write("sent again", asked);

    // The daemon's passes at a hundred days, with a rebuild behind the first sweep, and twenty days on, twice.
    let (mut passes, mut rebuilt) = (Vec::new(), String::new());
    for days in [100, 20, 20] {
        kernel::test_clock::step(days * DAY);
        OFFSET.fetch_add(days * DAY, Ordering::SeqCst);
        let swept = store.expire_harness_captures(now());
        let swept = swept.map(|swept| format!("retired {} kept {}", swept.retired, swept.retained));
        materialize(&store);
        if days == 100 {
            rebuilt = rebuild(&world.daemon).await;
        }
        let collected = store.run_staging_maintenance(now());
        let collected = collected.map(|done| done.artifact_gc.reclaimed_objects);
        passes.push(format!(
            "+{days} d: sweep {swept:?}, collector {collected:?}"
        ));
    }
    let mut asked = world.questions().await;
    asked.insert("the passes".into(), passes.join(" | ").into());
    asked.insert("the rebuild".into(), rebuilt.into());
    write("a hundred days on", asked);
    std::process::exit(0);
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

/// Lets the lifecycle's owner run its own slices behind a start, until its record has stood at a current family for
/// 300 ms, and answers in words where it does not within 40 s.
async fn settle(daemon: &KernelDaemon) -> String {
    if let Some(owner) = daemon.handler().search_lifecycle() {
        owner.wake_slices_for_test();
    }
    tokio::time::sleep(Duration::from_millis(150)).await;
    let (started, mut since) = (Instant::now(), Instant::now());
    while since.elapsed() < Duration::from_millis(300) {
        if record(daemon) != "Current" {
            since = Instant::now();
        }
        if started.elapsed() > Duration::from_secs(40) {
            return format!("no current family within 40 s ({})", record(daemon));
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    "at a current family".to_owned()
}

/// What the operator's requests and an erase answer over what a run left, in the order of an operator who finds the
/// projection not advancing: the status, an erase, a rebuild, a disable and a recovery, an abandon, a second start.
/// Writes `probe.txt`.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "a role of the outside seat h294's harness, started by its driver"]
async fn h294_probe() {
    let Some((case, _)) = case() else {
        return;
    };
    let say = |line: String| {
        use std::io::Write as _;
        let probe = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(case.join("probe.txt"));
        writeln!(probe.unwrap(), "{line}").unwrap();
    };
    let listing = |root: &Path| {
        let mut found = Vec::new();
        files(&root.join(SEEDS), "", &mut found);
        found.sort();
        let empty: Vec<String> = (std::fs::read_dir(root.join(SEEDS))
            .into_iter()
            .flatten()
            .flatten())
        .filter(|entry| {
            std::fs::read_dir(entry.path()).is_ok_and(|mut inside| inside.next().is_none())
        })
        .map(|entry| {
            format!(
                "/{} (an empty directory)",
                entry.file_name().to_string_lossy()
            )
        })
        .collect();
        format!("{} {}", found.join(" "), empty.join(" "))
    };
    say(format!(
        "the seeds' directory behind the kill: {}",
        listing(&case.join("d"))
    ));
    let mut world = World::reopened(&case).await;
    let prune_first = std::env::var_os("H294_PRUNE_FIRST").is_some();
    let (operators, pruned_behind) = if prune_first {
        ("third", "first")
    } else {
        ("second", "second")
    };
    for round in ["first", "second", "third"] {
        let operator = |method: &'static str, body: Value| {
            let request =
                super::support::kernel_daemon::envelope(method, world.daemon.project(), body);
            world.call(None, request)
        };
        let status = |answer: Value| {
            let record = &answer["record"];
            format!(
                "record state {} cause {} attempt {}, admission {}, terminal {}",
                record["state"],
                record["cause"],
                record["attempt_id"],
                answer["admission"]["state"],
                answer["terminal"]
            )
        };
        tokio::time::sleep(Duration::from_secs(2)).await;
        say(format!(
            "{round} start, status: {}",
            status(operator("search.lifecycle.status", json!({})).await)
        ));
        say(format!(
            "{round} start, query for the note's words: {}",
            world
                .query(None, world.daemon.project(), &prose("note", 12))
                .await
        ));
        say(format!(
            "{round} start, erase of citer: {}",
            world.operate("erase").await
        ));
        let rebuild = operator("search.lifecycle.rebuild", json!({})).await;
        say(format!("{round} start, rebuild: {rebuild}"));
        tokio::time::sleep(Duration::from_secs(3)).await;
        say(format!(
            "{round} start, status 3 s on: {}",
            status(operator("search.lifecycle.status", json!({})).await)
        ));
        if round == operators {
            let disabled = operator("search.lifecycle.disable", json!({})).await;
            say(format!(
                "disable: kind {} terminal {} reason {}",
                disabled["kind"], disabled["terminal"], disabled["reason"]
            ));
            let recover = json!({"authorization_ref": "operator:h294"});
            let recovered = operator("search.lifecycle.recover", recover).await;
            say(format!(
                "recover: kind {} terminal {} reason {}",
                recovered["kind"], recovered["terminal"], recovered["reason"]
            ));
            let abandon =
                json!({"operator_id": "operator-1", "reason": "the record does not advance"});
            let abandoned = operator("search.lifecycle.abandon", abandon).await;
            say(format!(
                "abandon: kind {} terminal {} reason {}",
                abandoned["kind"], abandoned["terminal"], abandoned["reason"]
            ));
            let rebuild = operator("search.lifecycle.rebuild", json!({})).await;
            say(format!("rebuild behind them: {rebuild}"));
            tokio::time::sleep(Duration::from_secs(5)).await;
            say(format!(
                "status 5 s on: {}",
                status(operator("search.lifecycle.status", json!({})).await)
            ));
            say(format!(
                "the status whole: {}",
                operator("search.lifecycle.status", json!({})).await
            ));
            say(format!("erase of citer: {}", world.operate("erase").await));
            say(format!("the seeds' directory: {}", listing(world.root())));
        }
        say(format!("the seeds' directory: {}", listing(world.root())));
        if round == "third" {
            tokio::time::sleep(Duration::from_secs(4)).await;
            say(format!(
                "third start, status 7 s on: {}",
                status(operator("search.lifecycle.status", json!({})).await)
            ));
            say(format!(
                "third start, erase of citer behind the rebuild: {}",
                world.operate("erase").await
            ));
            say(format!("the seeds' directory: {}", listing(world.root())));
            break;
        }
        // A further start over the same root. Ahead of the third, the launcher's prune as `eidnara-host start
        // --payload-dir` runs it (`settle_installed`), which keeps what the projection's record pins.
        let data = world.daemon.shutdown_keeping_data().await;
        if round == pruned_behind {
            let home = data.path();
            let pruned = match host_runtime::LifecycleTransactionLock::acquire_exclusive(Some(home))
            {
                Err(error) => format!("no transaction lock: {error:?}"),
                Ok(transaction) => {
                    let pins =
                        daemon::projection_lifecycle::ProjectionLifecycle::protected_generations(
                            home,
                            &transaction,
                        );
                    match pins {
                        Err(error) => format!(
                            "the pins cannot be read ({error:?}), so the launcher prunes nothing"
                        ),
                        Ok(pins) => {
                            let store = host_runtime::generation::GenerationStore::open(Some(home));
                            let report = store.and_then(|store| store.prune(&pins));
                            format!("{report:?} with {} pinned", pins.len())
                        }
                    }
                }
            };
            say(format!("the launcher's prune: {pruned}"));
            say(format!("the seeds' directory behind it: {}", listing(home)));
        }
        let options = StartOptions {
            data: Some(data),
            harness: "opencode".to_owned(),
            ..StartOptions::default()
        };
        world.daemon = KernelDaemon::start_with(options).await;
        world
            .daemon
            .handler()
            .set_query_route_limits(Some(limits()))
            .unwrap();
        world.theirs = world
            .daemon
            .bind_root_as(9, &world.elsewhere, "opencode")
            .await;
    }
    std::process::exit(0);
}
