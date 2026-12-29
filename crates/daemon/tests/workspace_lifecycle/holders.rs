//! The same bytes held for two reasons, and one reason taken away at a time (outside seat h273, lens explore, word
//! fields; a prototype for a finding and no change of a ticket).
//!
//! The Kernel's artifact store keeps one object for equal bytes. Each scenario of [`SCENARIOS`] gives one text to
//! several holders (a captured message of a session, a memory whose own text it is, a memory that cites a captured
//! message), ends them one at a time in a given order, and writes down behind every step what each holder still reads,
//! whether the object's file stands, and what an independent recount of the reasons says ([`World::recount`]): the
//! recount reads the store's rows as `fsck` recounts the links of an inode, and takes nothing from the code that
//! deletes. Behind the last step the clock of the tests is stepped along a fixed list of instants with the daemon's own
//! maintenance behind each, until the file is gone.
//!
//! Nothing here asserts an outcome that the product has to hold: the test prints a table and fails only where a
//! scenario could not be run. `H273_TABLE` names a file that receives the table.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use daemon::claim_sources::ClaimMaterializer;
use daemon::dispatch::PreparedOutcome;
use daemon::harness_sources::{Harness, SessionIdentity, SourcePublisher, opencode_units};
use daemon::kernel_route_fixtures::{
    admission, ensure_domain, ensure_route_scope, intent, memory_decision_spec, route_identity,
    sha256_hex,
};
use host_runtime::{BindOutcome, CompositeComponent as _, RouteHandle};
use kernel::{
    ArtifactHandle, DecisionEventPayload, DecisionEventSpec, DecisionSpec, EventKind, KernelError,
    KernelStore, ProviderEgress, Sensitivity, SourceClass, TaintClass,
};
use rusqlite::{Connection, OpenFlags};
use serde_json::{Value, json};

use super::claims::{NOW, OBJECTS, materialize};
use super::projection::{FAMILIES, rebuild, start_as};
use super::scene::*;
use super::support::data_files::rows_holding;
use super::support::kernel_daemon::{KernelDaemon, SESSION, StartOptions, commit_request};
use super::support::memory_reviewer_publish::now_ms;
use super::support::stepped_clock::CLOCK;

const MINUTE: i64 = 60_000;
const DAY: i64 = 24 * 60 * MINUTE;
const OTHER_SESSION: &str = "stage1-session-two";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Ws {
    Ours,
    Theirs,
}

/// One holder of the bytes.
#[derive(Clone, Debug)]
enum Holder {
    /// A captured message of a session: its evidence and its descriptor's object.
    Capture {
        ws: Ws,
        session: &'static str,
        handle: ArtifactHandle,
        descriptor: String,
    },
    /// A memory of other words that cites a captured message.
    Citer {
        ws: Ws,
        object: String,
        cited: ArtifactHandle,
    },
    /// A memory whose own text is the bytes.
    Memory { ws: Ws, object: String },
    /// A memory whose own text is the bytes and that the user stated: the automatic surfaces serve it.
    Stated { ws: Ws, object: String },
}

/// A way in which the product ends a holder.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Way {
    /// `session.delete` of the capture's session.
    SessionDelete,
    /// The capture's thirty days: the clock is stepped to its deadline and the maintenance runs.
    Expiry,
    /// `erase_decision` of the memory, repeated behind the claim consumer.
    EraseRecord,
    /// `erase_project` of the holder's workspace, repeated behind the claim consumer.
    EraseProject,
    /// `supersede_decision`: the memory gets other words.
    Correct,
    /// `disposition` `mark_stale` as the user's command sends it.
    Mark,
    /// `retire_decision`: the memory is forgotten and its text is kept.
    Retire,
}

/// What stands between two steps.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Between {
    Nothing,
    /// The daemon is shut down and started over the same data root.
    Restart,
    /// The search projection is thrown away and rebuilt by the operator's request.
    Rebuild,
}

struct World {
    daemon: Option<KernelDaemon>,
    /// The second workspace's root, in its resolved form.
    elsewhere: PathBuf,
    _elsewhere: tempfile::TempDir,
    theirs: RouteHandle,
    other_session: RouteHandle,
    projection: bool,
    text: String,
    /// The erases so far, each to be repeated under its key behind a rebuild.
    erases: Vec<(Ws, String, Value)>,
    /// The sum of the clock's steps, taken back when the world ends.
    offset: i64,
}

impl Drop for World {
    fn drop(&mut self) {
        kernel::test_clock::step(-self.offset);
    }
}

impl World {
    async fn start(projection: bool) -> Self {
        let daemon = if projection {
            start_as("opencode").await
        } else {
            let options = StartOptions {
                harness: "opencode".to_owned(),
                ..StartOptions::default()
            };
            let daemon = KernelDaemon::start_with(options).await;
            ClaimMaterializer::register(&daemon.store(), NOW).unwrap();
            daemon
        };
        let holder = tempfile::tempdir().unwrap();
        let elsewhere = holder.path().canonicalize().unwrap();
        let (theirs, other_session) = Self::bind(&daemon, &elsewhere).await;
        Self {
            daemon: Some(daemon),
            elsewhere,
            _elsewhere: holder,
            theirs,
            other_session,
            projection,
            text: prose("same", 12),
            erases: Vec::new(),
            offset: 0,
        }
    }

    /// The routes beside the daemon's own: the second workspace's, and one of a second session of the first workspace.
    async fn bind(daemon: &KernelDaemon, elsewhere: &Path) -> (RouteHandle, RouteHandle) {
        let theirs = daemon.bind_root_as(9, elsewhere, "opencode").await;
        let other = RouteHandle {
            channel: 10,
            epoch: 1,
        };
        let identity = route_identity(daemon.project(), "opencode", OTHER_SESSION);
        let bound = daemon.handler().bind(other, identity).await;
        assert!(matches!(bound, BindOutcome::Accept));
        (theirs, other)
    }

    async fn restart(&mut self) {
        let data = self.daemon.take().unwrap().shutdown_keeping_data().await;
        let options = StartOptions {
            data: Some(data),
            harness: "opencode".to_owned(),
            ..StartOptions::default()
        };
        let daemon = KernelDaemon::start_with(options).await;
        (self.theirs, self.other_session) = Self::bind(&daemon, &self.elsewhere).await;
        self.daemon = Some(daemon);
    }

    fn daemon(&self) -> &KernelDaemon {
        self.daemon.as_ref().unwrap()
    }

    fn store(&self) -> Arc<KernelStore> {
        self.daemon().store()
    }

    /// The instant of the clock that the Kernel and the daemon read.
    fn now(&self) -> i64 {
        now_ms() + self.offset
    }

    fn step(&mut self, by: i64) {
        kernel::test_clock::step(by);
        self.offset += by;
    }

    fn root(&self, ws: Ws) -> &Path {
        match ws {
            Ws::Ours => self.daemon().project(),
            Ws::Theirs => &self.elsewhere,
        }
    }

    async fn call(&self, ws: Ws, request: Value) -> Value {
        let route = match ws {
            Ws::Ours => None,
            Ws::Theirs => Some(self.theirs),
        };
        self.call_on(route, request).await
    }

    /// The answer on `route`, or on the daemon's own; an error of the route is answered as a value, so that a
    /// scenario writes it down.
    async fn call_on(&self, route: Option<RouteHandle>, request: Value) -> Value {
        let outcome = match route {
            Some(route) => self.daemon().outcome_on(route, request).await,
            None => self.daemon().outcome(request).await,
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

    async fn commit(&self, ws: Ws, key: &str, operations: Vec<Value>) -> Value {
        let request = commit_request(self.root(ws), key, key, operations);
        self.call(ws, request).await
    }
}

fn cite(
    store: &KernelStore,
    decision_id: &str,
    evidence: &str,
    at: i64,
) -> Result<(), KernelError> {
    // The kind and the summary of a captured memory's citation (`memory_capture/cite.rs` of the daemon).
    let key = format!("cite:{decision_id}:{evidence}");
    let cited = store.commit(intent(&key), |envelope| {
        let event = DecisionEventSpec {
            event_kind: "memory_capture_citation".to_string(),
            payload: DecisionEventPayload {
                summary: "cites the captured source message block".to_string(),
            },
            evidence_id: Some(evidence.to_string()),
            recorded_at: at,
        };
        envelope.append_decision_event(decision_id, event)?;
        Ok(String::new())
    });
    cited.map(|_| ())
}

impl Holder {
    fn ws(&self) -> Ws {
        match self {
            Self::Capture { ws, .. }
            | Self::Citer { ws, .. }
            | Self::Memory { ws, .. }
            | Self::Stated { ws, .. } => *ws,
        }
    }
}

impl World {
    /// Publishes the text as the user message `id` of `session` in `ws`, observed at `at`, as the daemon's own source
    /// capture publishes one. With a `mark` the part is a command's stored body and no typed line.
    fn capture(
        &self,
        ws: Ws,
        session: &'static str,
        id: &str,
        at: i64,
        mark: Option<Value>,
    ) -> Holder {
        let store = self.store();
        let project = self.root(ws).to_path_buf();
        let domain = "harness-capture";
        let mut route = None;
        let key = format!("{id}:{session}:{}", project.display());
        let seeded = store.commit(intent(&key), |envelope| {
            ensure_domain(envelope, domain)?;
            route = Some(ensure_route_scope(envelope, &project)?);
            Ok(String::new())
        });
        seeded.expect("the domain and the scope");
        let (project_id, scope) = route.expect("the route's project");
        let identity = SessionIdentity {
            project_id,
            harness: Harness::OpenCode,
            session_id: session.to_owned(),
        };
        let mut part = json!({"type": "text", "text": self.text});
        if let Some(mark) = mark {
            part["metadata"] = json!({"eidnara-typed": mark});
        }
        let message = json!({
            "info": {"id": id, "sessionID": session, "role": "user", "time": {"created": 100}},
            "parts": [part],
        });
        let units = opencode_units(&identity, &message).expect("the message's units");
        let publisher = SourcePublisher {
            kernel: &store,
            domain_id: domain,
            scope_id: Some(&scope),
            egress: ProviderEgress::LocalOnly,
            sensitivity: Sensitivity::Sensitive,
        };
        let published = publisher.publish(&units[0], at).expect("the capture");
        Holder::Capture {
            ws,
            session,
            handle: ArtifactHandle {
                digest: sha256_hex(self.text.as_bytes()),
                evidence_id: published.evidence_id,
            },
            descriptor: published.object_id,
        }
    }

    /// Writes the memory `object` of `kind` whose summary is the text, and has the claim consumer publish it.
    async fn memory(&self, ws: Ws, object: &str, kind: &str) -> Holder {
        let mut spec = spec(object, 1, &self.text, "");
        spec["decision_kind"] = json!(kind);
        let operations = vec![json!({"op": "insert_decision", "spec": spec})];
        let answer = self.commit(ws, object, operations).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
        materialize(&self.store());
        Holder::Memory {
            ws,
            object: object.to_owned(),
        }
    }

    /// Writes the memory `object` of words of its own and has it cite the captured message.
    async fn citer(&self, ws: Ws, object: &str, capture: &Holder) -> Holder {
        let Holder::Capture { handle, .. } = capture else {
            panic!("a capture is cited");
        };
        let answer = self.commit(ws, object, vec![insert(object, object)]).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
        let decision = format!("dec-{object}");
        cite(&self.store(), &decision, &handle.evidence_id, self.now()).expect("the citation");
        materialize(&self.store());
        Holder::Citer {
            ws,
            object: object.to_owned(),
            cited: handle.clone(),
        }
    }
}

fn said(answer: &Value) -> String {
    // The state of a commit's answer, with the erase's own member where it has one.
    let state = &answer["state"];
    let mut said = state["kind"].as_str().unwrap_or("?").to_owned();
    if let Some(reason) = state["reason"].as_str() {
        let _ = write!(said, ":{reason}");
    }
    if let Some(erase) = answer["erase"]["state"].as_str() {
        let _ = write!(said, ", erase {erase}");
        if let Some(cause) = answer["erase"]["cause"].as_str() {
            let _ = write!(said, " ({cause})");
        }
    }
    said
}

impl World {
    fn retain_until(&self, evidence: &str) -> Option<i64> {
        let sql = "SELECT retain_until FROM evidence_meta WHERE evidence_id=?1";
        let store = kernel(self.daemon().data_home());
        store.query_row(sql, [evidence], |row| row.get(0)).unwrap()
    }

    /// The daemon's maintenance at the clock's instant, in the order of `kernel_slice` (the reviewer's lifecycle): the
    /// sweep of the harness captures, then the collector. The claim consumer runs between the two, as the daemon's own
    /// runs all the time. With `H273_PRODUCT` the pass is the daemon's own (`sweep_and_sample`), whole, with the claim
    /// consumer ahead of it and behind it; started with `EIDNARA_H273_RELEASE`, that pass holds the prototype of the
    /// Kernel's `unowned_evidence`.
    fn pass(&self) -> String {
        let (store, now) = (self.store(), self.now());
        if std::env::var_os("H273_PRODUCT").is_some() {
            return self.own_pass();
        }
        let swept = match store.expire_harness_captures(now) {
            Ok(swept) => format!("sweep retired {} kept {}", swept.retired, swept.retained),
            Err(error) => format!("sweep failed: {error:?}"),
        };
        materialize(&store);
        let released = self.release();
        let collected = match store.run_staging_maintenance(now) {
            Ok(done) => format!("collector took {}", done.artifact_gc.reclaimed_objects),
            Err(error) => format!("collector failed: {error:?}"),
        };
        format!("{swept}{released}, {collected}")
    }

    /// Ends `holder` in `way` and answers what the product said, or `None` where the way is none of the holder's.
    async fn end(&mut self, holder: &Holder, way: Way, ordinal: usize) -> Option<String> {
        let said = match (holder, way) {
            (Holder::Capture { ws, session, .. }, Way::SessionDelete) => {
                let request = json!({"method": "session.delete", "session_id": session});
                let answer = if *session == OTHER_SESSION {
                    self.call_on(Some(self.other_session), request).await
                } else {
                    self.call(*ws, request).await
                };
                if answer["ok"] == true {
                    "ok".to_owned()
                } else {
                    answer.to_string()
                }
            }
            (Holder::Capture { handle, .. }, Way::Expiry) => {
                let deadline = self.retain_until(&handle.evidence_id)?;
                let by = deadline - self.now();
                if by > 0 {
                    self.step(by);
                }
                self.pass()
            }
            (
                Holder::Memory { ws, object }
                | Holder::Stated { ws, object }
                | Holder::Citer { ws, object, .. },
                Way::EraseRecord,
            ) => {
                let key = format!("erase-{ordinal}");
                let first = self.commit(*ws, &key, vec![erase(object)]).await;
                materialize(&self.store());
                let second = self.commit(*ws, &key, vec![erase(object)]).await;
                self.erases.push((*ws, key, erase(object)));
                format!("{}; repeated: {}", said(&first), said(&second))
            }
            (holder, Way::EraseProject) => {
                let key = format!("delete-{ordinal}");
                let delete = json!({"op": "erase_project", "operator_id": OPERATOR});
                let first = self.commit(holder.ws(), &key, vec![delete.clone()]).await;
                materialize(&self.store());
                let second = self.commit(holder.ws(), &key, vec![delete.clone()]).await;
                self.erases.push((holder.ws(), key, delete));
                format!("{}; repeated: {}", said(&first), said(&second))
            }
            (
                Holder::Memory { ws, object }
                | Holder::Stated { ws, object }
                | Holder::Citer { ws, object, .. },
                Way::Correct,
            ) => {
                let words = prose(&format!("{object}again"), 12);
                let correction = supersede(object, &format!("{object}-2"), 2, &words);
                let key = format!("correct-{ordinal}");
                said(&self.commit(*ws, &key, vec![correction]).await)
            }
            (
                Holder::Memory { ws, object }
                | Holder::Stated { ws, object }
                | Holder::Citer { ws, object, .. },
                Way::Mark,
            ) => {
                let key = format!("mark-{ordinal}");
                let stale =
                    json!({"op": "disposition", "object_id": object, "event": "mark_stale"});
                let mut request = commit_request(self.root(*ws), &key, &key, vec![stale]);
                request["source_kind"] = json!("user");
                request["intent"]["actor"] = json!("user:opencode");
                request["intent"]["cause"] = json!("/eidnara-memory-mark");
                let answer = self.call(*ws, request).await;
                let denied = &answer["dispositions"][0]["denied"];
                format!("{}, denied {denied}", said(&answer))
            }
            (
                Holder::Memory { ws, object }
                | Holder::Stated { ws, object }
                | Holder::Citer { ws, object, .. },
                Way::Retire,
            ) => {
                let key = format!("retire-{ordinal}");
                let retire = json!({"op": "retire_decision", "object_id": object});
                said(&self.commit(*ws, &key, vec![retire]).await)
            }
            _ => return None,
        };
        materialize(&self.store());
        let released = self.release();
        Some(format!("{said}{released}"))
    }
}

struct Recount {
    file: bool,
    /// Live evidence of the bytes that a live descriptor owns, a live row cites or a pin holds.
    held: usize,
    /// Live evidence of the bytes that nothing owns, cites or pins, and the latest deadline among it.
    unowned: usize,
    unowned_until: Option<i64>,
    /// Ended evidence of the bytes, and the latest instant at which a row of it ended.
    ended: usize,
    last_end: Option<i64>,
}

impl Recount {
    /// The verdict in words, with instants as days from `from`.
    fn verdict(&self, from: i64) -> String {
        let days = |at: i64| format!("{:+.1} d", (at - from) as f64 / DAY as f64);
        let rows = format!(
            "{} held, {} live but unowned, {} ended",
            self.held, self.unowned, self.ended
        );
        match (self.file, self.held > 0) {
            (true, true) => format!("consistent: file stands under a holder ({rows})"),
            (false, false) => format!("consistent: file gone, no holder ({rows})"),
            (false, true) => format!("VIOLATION: file gone under a holder ({rows})"),
            (true, false) if self.unowned > 0 => {
                let until = self.unowned_until.map_or("no deadline".to_owned(), days);
                format!(
                    "LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline {until} ({rows})"
                )
            }
            (true, false) => {
                let since = self.last_end.map_or("?".to_owned(), days);
                format!(
                    "LEFT: file stands, no holder and no live row; last row ended at {since} ({rows})"
                )
            }
        }
    }
}

impl World {
    fn file(&self) -> bool {
        let digest = sha256_hex(self.text.as_bytes());
        let objects = self.daemon().data_home().join(OBJECTS);
        let object = objects.join(&digest[..2]).join(&digest[2..]);
        std::fs::read(object).is_ok_and(|bytes| bytes == self.text.as_bytes())
    }

    /// Counts the reasons for the text's object from the store's rows, with no call into the code that deletes.
    fn recount(&self) -> Recount {
        let sql = "SELECT e.invalidated_commit_seq IS NULL, e.retain_until,
              (SELECT COUNT(*) FROM observations o WHERE o.evidence_id=e.evidence_id
                AND o.observation_kind='source_descriptor' AND o.invalidated_commit_seq IS NULL)
            + (SELECT COUNT(*) FROM observations o WHERE o.evidence_id=e.evidence_id
                AND o.observation_kind<>'source_descriptor' AND o.invalidated_commit_seq IS NULL)
            + (SELECT COUNT(*) FROM decisions d WHERE d.evidence_id=e.evidence_id
                AND d.invalidated_commit_seq IS NULL)
            + (SELECT COUNT(*) FROM decision_events v JOIN decisions d ON d.decision_id=v.decision_id
                WHERE v.evidence_id=e.evidence_id AND d.invalidated_commit_seq IS NULL)
            + (SELECT COUNT(*) FROM asserted_edges a WHERE a.evidence_id=e.evidence_id
                AND a.invalidated_commit_seq IS NULL)
            + (SELECT COUNT(*) FROM capture_pin_refs r JOIN capture_pins p USING(capture_pin_id)
                WHERE r.evidence_id=e.evidence_id AND COALESCE(r.released_at,p.released_at) IS NULL),
              (SELECT c.recorded_at FROM commit_log c WHERE c.commit_seq=e.invalidated_commit_seq)
            FROM evidence_meta e WHERE e.artifact_digest=?1";
        let store = kernel(self.daemon().data_home());
        let mut statement = store.prepare(sql).unwrap();
        let digest = sha256_hex(self.text.as_bytes());
        let rows = statement.query_map([digest], |row| {
            let live: bool = row.get(0)?;
            let until: Option<i64> = row.get(1)?;
            let reasons: i64 = row.get(2)?;
            let ended_at: Option<i64> = row.get(3)?;
            Ok((live, until, reasons, ended_at))
        });
        let mut recount = Recount {
            file: self.file(),
            held: 0,
            unowned: 0,
            unowned_until: None,
            ended: 0,
            last_end: None,
        };
        for row in rows.unwrap() {
            match row.unwrap() {
                (true, _, reasons, _) if reasons > 0 => recount.held += 1,
                (true, until, ..) => {
                    recount.unowned += 1;
                    recount.unowned_until = recount.unowned_until.max(until);
                }
                (false, _, _, ended_at) => {
                    recount.ended += 1;
                    recount.last_end = recount.last_end.max(ended_at);
                }
            }
        }
        recount
    }
}

impl World {
    /// One read of `surface` on the workspace's route, of `ids` where some are named.
    async fn read(&self, ws: Ws, surface: &str, ids: Option<&[&str]>) -> Value {
        let mut request = json!({
            "method": "kernel.read",
            "session_id": SESSION,
            "project_root": self.root(ws).to_str().unwrap(),
            "surface": surface,
            "as_of": null,
            "gated": false,
        });
        if let Some(ids) = ids {
            request["object_ids"] = json!(ids);
        }
        self.call(ws, request).await
    }

    /// What a read's answer holds of `object`.
    fn row_of(&self, read: &Value, object: &str) -> String {
        let Some(rows) = read["rows"].as_array() else {
            return format!("no answer ({})", read["error"]);
        };
        let Some(row) = rows.iter().find(|row| row["object"]["object_id"] == object) else {
            return "no row".to_owned();
        };
        let words = match row["decision"]["payload"]["summary"].as_str() {
            None => "no text",
            Some(summary) if summary == self.text => "text",
            Some("[redacted:operator]") => "marker",
            Some(_) => "its own words",
        };
        let object = &row["object"];
        let source = object["source_id"].as_str().unwrap_or("?");
        format!(
            "{words} (source {source}, revision {})",
            object["source_revision"]
        )
    }

    fn evidence_read(&self, handle: &ArtifactHandle) -> String {
        match self.store().read_artifact(handle) {
            Ok(bytes) if bytes == self.text.as_bytes() => "yes".to_owned(),
            Ok(_) => "other bytes".to_owned(),
            Err(error) => format!("no ({:?})", error.kind()),
        }
    }

    /// The roads by which `holder` gets the text now, in words.
    async fn reads(&self, holder: &Holder) -> String {
        let root = self.daemon().data_home().to_path_buf();
        match holder {
            Holder::Capture {
                handle, descriptor, ..
            } => {
                let sql =
                    "SELECT invalidated_commit_seq IS NULL FROM observations WHERE object_id=?1";
                let live: bool =
                    (kernel(&root).query_row(sql, [descriptor], |row| row.get(0))).unwrap();
                let descriptor = if live { "live" } else { "retired" };
                format!(
                    "evidence read: {}; descriptor {descriptor}",
                    self.evidence_read(handle)
                )
            }
            Holder::Citer { ws, object, cited } => {
                let by_id = self.read(*ws, "explicit_search", Some(&[object])).await;
                let sql = "SELECT COUNT(*) FROM decision_events v JOIN decisions d ON d.decision_id=v.decision_id
                           WHERE v.evidence_id=?1 AND d.object_id=?2 AND d.invalidated_commit_seq IS NULL";
                let ids = [&cited.evidence_id, object];
                let cites: i64 = (kernel(&root).query_row(sql, ids, |row| row.get(0))).unwrap();
                format!(
                    "memory by id: {}; live citations: {cites}; cited evidence read: {}",
                    self.row_of(&by_id, object),
                    self.evidence_read(cited)
                )
            }
            Holder::Stated { ws, object } => self.stated_reads(*ws, object).await,
            Holder::Memory { ws, object } => {
                let by_id = self.read(*ws, "explicit_search", Some(&[object])).await;
                let list = self.read(*ws, "explicit_search", None).await;
                let block = self.read(*ws, "auto_inject", None).await;
                // The claims that the consumer published of the memory: descriptors of the bytes that name its id. The
                // descriptor's detail is a JSON string inside the payload's JSON, so its quotes stand escaped.
                let sql =
                    "SELECT e.evidence_id,o.invalidated_commit_seq IS NULL FROM observations o
                           JOIN evidence_meta e ON e.evidence_id=o.evidence_id
                           WHERE e.artifact_digest=?1 AND o.observation_kind='source_descriptor'
                             AND instr(CAST(o.observation_payload AS TEXT), ?2) > 0";
                let digest = sha256_hex(self.text.as_bytes());
                let claims: Vec<(String, bool)> = {
                    let store = kernel(&root);
                    let mut statement = store.prepare(sql).unwrap();
                    let named = format!("\\\"{object}\\\"");
                    let rows = statement
                        .query_map([&digest, &named], |row| Ok((row.get(0)?, row.get(1)?)));
                    rows.unwrap().map(Result::unwrap).collect()
                };
                let live = claims.iter().filter(|(_, live)| *live).count();
                let read = (claims.iter())
                    .filter(|(evidence_id, _)| {
                        let handle = ArtifactHandle {
                            digest: digest.clone(),
                            evidence_id: evidence_id.clone(),
                        };
                        self.evidence_read(&handle) == "yes"
                    })
                    .count();
                format!(
                    "by id: {}; list: {}; block read: {}; claims: {live} of {} live, {read} read by evidence",
                    self.row_of(&by_id, object),
                    self.row_of(&list, object),
                    self.row_of(&block, object),
                    claims.len()
                )
            }
        }
    }
}

impl World {
    /// Repeats each erase so far under its key, behind the claim consumer, and answers what each said.
    async fn repeat_erases(&self) -> String {
        materialize(&self.store());
        let mut said_all = Vec::new();
        for (ws, key, operation) in &self.erases {
            said_all.push(said(&self.commit(*ws, key, vec![operation.clone()]).await));
        }
        materialize(&self.store());
        if said_all.is_empty() {
            "none was made".to_owned()
        } else {
            said_all.join("; ")
        }
    }

    /// The tables of the search families that hold the text, each with the count of its rows.
    fn family_cells(&self) -> String {
        let root = self.daemon().data_home();
        let Ok(entries) = std::fs::read_dir(root.join(FAMILIES)) else {
            return "no family".to_owned();
        };
        let mut found = Vec::new();
        for entry in entries {
            let database = entry.unwrap().path().join("search/search.sqlite");
            if database.exists() {
                let flags = OpenFlags::SQLITE_OPEN_READ_ONLY;
                let store = Connection::open_with_flags(&database, flags).unwrap();
                let held = rows_holding(&store, &self.text).into_iter();
                found.extend(held.map(|(table, rows)| format!("{table}: {rows}")));
            }
        }
        if found.is_empty() {
            "no cell holds the text".to_owned()
        } else {
            found.join(", ")
        }
    }

    /// Runs the maintenance once a day behind the last end, for a hundred days, and answers the first day at which
    /// the file was gone.
    fn leaves(&mut self) -> String {
        if !self.file() {
            return "gone with the end itself".to_owned();
        }
        let ended = self.now();
        for day in 0..=100 {
            if day > 0 {
                self.step(DAY);
            }
            let pass = self.pass();
            if !self.file() {
                return format!("gone at the maintenance {day} d behind the last end ({pass})");
            }
        }
        let verdict = self.recount().verdict(ended);
        format!("stands 100 d behind the last end; {verdict}")
    }
}

/// The holders of one scenario.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Plant {
    /// A captured message in each of two workspaces.
    TwoWorkspaces,
    /// A captured message in each of two sessions of one workspace.
    TwoSessions,
    /// A typed message and a command's stored body of the same words, in one session.
    TypedAndPasted,
    /// One captured message that two memories cite.
    TwoCiters,
    /// One captured message that one memory cites.
    CaptureAndCiter,
    /// Two memories of one workspace with the same words: a note (`DECISION`) and a rule (`PROJECT_RULES`).
    NoteAndRule,
    /// The note and the rule written in one commit, so that the claim consumer publishes both in one batch.
    NoteAndRuleTogether,
    /// A memory in each of two workspaces with the same words.
    TwoMemories,
    /// A captured message in one workspace and a memory of the same words in the other.
    CaptureAndMemory,
    /// The controls: one captured message alone, and one memory alone.
    OneCapture,
    OneMemory,
    /// A memory that the user stated, of the same words, in each of two workspaces: the block's read serves it.
    TwoStated,
    /// Two memories that the user stated, of the same words, in one workspace.
    TwoStatedTogether,
}

impl World {
    /// Plants the holders, each with its name in the table. Of two captures the one of `older` was observed ten days
    /// ahead of the other, which is observed now: the clock stands still, since a step under the first build of a
    /// projection ends that build.
    async fn plant(&mut self, plant: Plant, older: usize) -> Vec<(&'static str, Holder)> {
        let pair = |world: &mut Self, mut first: (Ws, &'static str, &'static str, Option<Value>, &'static str),
                    mut second: (Ws, &'static str, &'static str, Option<Value>, &'static str)| {
            if older == 1 {
                std::mem::swap(&mut first, &mut second);
            }
            let (ws, session, id, mark, name) = first;
            let first = (name, world.capture(ws, session, id, world.now() - 10 * DAY, mark));
            let (ws, session, id, mark, name) = second;
            let second = (name, world.capture(ws, session, id, world.now(), mark));
            if older == 1 {
                vec![second, first]
            } else {
                vec![first, second]
            }
        };
        match plant {
            Plant::TwoWorkspaces => pair(
                self,
                (Ws::Ours, SESSION, "msg-a", None, "capture of workspace 1"),
                (Ws::Theirs, SESSION, "msg-b", None, "capture of workspace 2"),
            ),
            Plant::TwoSessions => pair(
                self,
                (Ws::Ours, SESSION, "msg-a", None, "capture of session 1"),
                (
                    Ws::Ours,
                    OTHER_SESSION,
                    "msg-b",
                    None,
                    "capture of session 2",
                ),
            ),
            Plant::TypedAndPasted => pair(
                self,
                (Ws::Ours, SESSION, "msg-typed", None, "typed message"),
                (
                    Ws::Ours,
                    SESSION,
                    "msg-body",
                    Some(json!("/release v2")),
                    "stored body",
                ),
            ),
            Plant::TwoCiters | Plant::CaptureAndCiter => {
                let capture = self.capture(Ws::Ours, SESSION, "msg-c", self.now(), None);
                let mut holders = vec![("cited capture", capture.clone())];
                holders.push((
                    "citing memory 1",
                    self.citer(Ws::Ours, "m-one", &capture).await,
                ));
                if plant == Plant::TwoCiters {
                    holders.push((
                        "citing memory 2",
                        self.citer(Ws::Ours, "m-two", &capture).await,
                    ));
                }
                holders
            }
            Plant::NoteAndRuleTogether => {
                // One commit and one page of the claim consumer: units of equal words cite one evidence there.
                let (mut note, mut rule) = (
                    spec("note-a", 1, &self.text, ""),
                    spec("rule-b", 1, &self.text, ""),
                );
                note["decision_kind"] = json!("DECISION");
                rule["decision_kind"] = json!("PROJECT_RULES");
                let operations = vec![
                    json!({"op": "insert_decision", "spec": note}),
                    json!({"op": "insert_decision", "spec": rule}),
                ];
                let answer = self.commit(Ws::Ours, "together", operations).await;
                assert_eq!(answer["state"]["kind"], "available", "{answer}");
                materialize(&self.store());
                let memory = |object: &str| Holder::Memory {
                    ws: Ws::Ours,
                    object: object.to_owned(),
                };
                vec![("note", memory("note-a")), ("rule", memory("rule-b"))]
            }
            Plant::NoteAndRule => vec![
                ("note", self.memory(Ws::Ours, "note-a", "DECISION").await),
                (
                    "rule",
                    self.memory(Ws::Ours, "rule-b", "PROJECT_RULES").await,
                ),
            ],
            Plant::TwoMemories => vec![
                (
                    "memory of workspace 1",
                    self.memory(Ws::Ours, "ours-a", "DECISION").await,
                ),
                (
                    "memory of workspace 2",
                    self.memory(Ws::Theirs, "theirs-b", "DECISION").await,
                ),
            ],
            Plant::CaptureAndMemory => vec![
                (
                    "capture of workspace 1",
                    self.capture(Ws::Ours, SESSION, "msg-a", self.now(), None),
                ),
                (
                    "memory of workspace 2",
                    self.memory(Ws::Theirs, "theirs-b", "DECISION").await,
                ),
            ],
            Plant::OneCapture => vec![(
                "capture",
                self.capture(Ws::Ours, SESSION, "msg-a", self.now(), None),
            )],
            Plant::OneMemory => {
                vec![("memory", self.memory(Ws::Ours, "alone-a", "DECISION").await)]
            }
            Plant::TwoStated => vec![
                (
                    "stated memory of workspace 1",
                    self.stated(Ws::Ours, "ours-a"),
                ),
                (
                    "stated memory of workspace 2",
                    self.stated(Ws::Theirs, "theirs-b"),
                ),
            ],
            Plant::TwoStatedTogether => vec![
                ("first stated memory", self.stated(Ws::Ours, "first-a")),
                ("second stated memory", self.stated(Ws::Ours, "second-b")),
            ],
        }
    }
}

struct Scenario {
    id: &'static str,
    plant: Plant,
    /// Of two captures, the index of the one that is observed ten days ahead of the other.
    older: usize,
    /// Each step ends the holder of that index in that way.
    steps: &'static [(usize, Way)],
    /// What stands behind the first step.
    between: Between,
}

/// One line of a scenario: what each holder reads, whether the file stands, and the recount.
async fn line(
    world: &World,
    holders: &[(&'static str, Holder)],
    step: &str,
    what: &str,
    started: i64,
    out: &mut String,
) {
    let mut reads = Vec::new();
    for (name, holder) in holders {
        reads.push(format!("{name}: {}", world.reads(holder).await));
    }
    let recount = world.recount();
    let file = if recount.file { "stands" } else { "gone" };
    let mut verdict = recount.verdict(started);
    if world.projection {
        let _ = write!(verdict, "; families: {}", world.family_cells());
    }
    let reads = reads.join("<br>");
    let _ = writeln!(out, "| {step} | {what} | {reads} | {file} | {verdict} |");
}

/// Runs one scenario and answers its lines of the table, and behind them its one row of the summary: what the side
/// that was left reads behind the first end and what stands between, what the ended side still gets, and whether and
/// when the file leaves.
async fn run(scenario: &'static Scenario) -> (String, String) {
    let projection = scenario.between == Between::Rebuild;
    let mut world = World::start(projection).await;
    let holders = world.plant(scenario.plant, scenario.older).await;
    materialize(&world.store());
    if projection {
        rebuild(world.daemon()).await;
    }
    let started = world.now();
    let mut out = String::new();
    let steps: Vec<String> = (scenario.steps.iter())
        .map(|(index, way)| format!("{} by {way:?}", holders[*index].0))
        .collect();
    let _ = writeln!(
        out,
        "### {} ({:?}, {:?} behind the first end): {}\n",
        scenario.id,
        scenario.plant,
        scenario.between,
        steps.join(", then ")
    );
    let _ = writeln!(
        out,
        "| step | ended, and what the product said | each holder then | file | recount of the reasons |"
    );
    let _ = writeln!(out, "|---|---|---|---|---|");
    line(&world, &holders, "0", "planted", started, &mut out).await;
    let mut row = format!("| {} | {} | not run", scenario.id, scenario.plant.words());
    for (ordinal, (index, way)) in scenario.steps.iter().enumerate() {
        let (name, holder) = &holders[*index];
        let step = (ordinal + 1).to_string();
        let Some(said) = world.end(holder, *way, ordinal).await else {
            let _ = writeln!(
                out,
                "| {step} | {name} by {way:?}: not a way of this holder | | | |"
            );
            break;
        };
        let days = (world.now() - started) as f64 / DAY as f64;
        let what = format!("{name} by {way:?} at {days:+.1} d: {said}");
        line(&world, &holders, &step, &what, started, &mut out).await;
        if ordinal == 0 {
            match scenario.between {
                Between::Nothing => {}
                Between::Restart => {
                    world.restart().await;
                    line(
                        &world,
                        &holders,
                        "1r",
                        "daemon restarted",
                        started,
                        &mut out,
                    )
                    .await;
                }
                Between::Rebuild => {
                    rebuild(world.daemon()).await;
                    line(
                        &world,
                        &holders,
                        "1r",
                        "projection rebuilt",
                        started,
                        &mut out,
                    )
                    .await;
                }
            }
            let mut left = Vec::new();
            for (other, holder) in holders.iter().filter(|(other, _)| other != name) {
                left.push(format!("{other}: {}", world.reads(holder).await));
            }
            let between = match scenario.between {
                Between::Nothing => "",
                Between::Restart => ", then a restart",
                Between::Rebuild => ", then a rebuild of the projection",
            };
            let file = if world.file() { "stands" } else { "gone" };
            let later: Vec<String> = steps[1..].to_vec();
            row = format!(
                "| {} | {} | {name} by {way:?}: {said}{between} | {} | {} | {file} | {} ",
                scenario.id,
                scenario.plant.words(),
                left.join("<br>"),
                world.reads(holder).await,
                if later.is_empty() {
                    "none".to_owned()
                } else {
                    later.join(", then ")
                },
            );
        }
    }
    if projection {
        rebuild(world.daemon()).await;
        line(
            &world,
            &holders,
            "r",
            "projection rebuilt",
            started,
            &mut out,
        )
        .await;
        let said = format!(
            "each erase repeated under its key: {}",
            world.repeat_erases().await
        );
        line(&world, &holders, "rr", &said, started, &mut out).await;
    }
    let census = world.census();
    let leaves = world.leaves();
    let _ = writeln!(
        out,
        "| last | when the file leaves | {leaves} | | behind the last end: {census}; a hundred days on: {} |",
        world.census()
    );
    let _ = write!(row, "| {leaves} |");
    (out, row)
}

/// The table: every scenario of [`SCENARIOS`], or those whose id begins with `H273_ONLY`, one behind the other, since
/// the stepped clock is the process's.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn two_holders_lose_one_reason_at_a_time() {
    let _clock = CLOCK.lock().await;
    let only = std::env::var("H273_ONLY").ok();
    let mut table = String::new();
    let mut rows = String::from(
        "| id | holders of the bytes | ended first, and what the product said | the side that was left then reads | the \
         ended side then gets | file then | ended later | when the file leaves |\n|---|---|---|---|---|---|---|---|\n",
    );
    for scenario in SCENARIOS {
        if only
            .as_deref()
            .is_some_and(|only| !scenario.id.starts_with(only))
        {
            continue;
        }
        let began = std::time::Instant::now();
        match tokio::spawn(run(scenario)).await {
            Ok((lines, row)) => {
                table.push_str(&lines);
                let _ = writeln!(rows, "{row}");
            }
            Err(panic) => {
                let _ = writeln!(table, "### {} DID NOT RUN: {panic}", scenario.id);
                let _ = writeln!(rows, "| {} | did not run | | | | | | |", scenario.id);
            }
        }
        let _ = writeln!(table, "\n(ran in {:.1} s)\n", began.elapsed().as_secs_f64());
    }
    println!("{table}\n{rows}");
    if let Ok(path) = std::env::var("H273_TABLE") {
        std::fs::write(&path, &table).unwrap();
        std::fs::write(format!("{path}.rows"), &rows).unwrap();
    }
}

const fn scenario(
    id: &'static str,
    plant: Plant,
    older: usize,
    steps: &'static [(usize, Way)],
    between: Between,
) -> Scenario {
    Scenario {
        id,
        plant,
        older,
        steps,
        between,
    }
}

use Between::{Nothing, Rebuild, Restart};
use Way::{Correct, EraseProject, EraseRecord, Expiry, Mark, Retire, SessionDelete};

const SCENARIOS: &[Scenario] = &[
    // Two workspaces, a captured message each.
    scenario(
        "W01",
        Plant::TwoWorkspaces,
        0,
        &[(0, SessionDelete), (1, SessionDelete)],
        Nothing,
    ),
    scenario(
        "W02",
        Plant::TwoWorkspaces,
        0,
        &[(1, SessionDelete), (0, SessionDelete)],
        Nothing,
    ),
    scenario(
        "W03",
        Plant::TwoWorkspaces,
        0,
        &[(0, Expiry), (1, Expiry)],
        Nothing,
    ),
    scenario(
        "W04",
        Plant::TwoWorkspaces,
        1,
        &[(1, Expiry), (0, Expiry)],
        Nothing,
    ),
    scenario(
        "W05",
        Plant::TwoWorkspaces,
        0,
        &[(0, SessionDelete), (1, Expiry)],
        Nothing,
    ),
    scenario(
        "W06",
        Plant::TwoWorkspaces,
        0,
        &[(0, Expiry), (1, SessionDelete)],
        Nothing,
    ),
    scenario(
        "W07",
        Plant::TwoWorkspaces,
        0,
        &[(0, EraseProject), (1, SessionDelete)],
        Nothing,
    ),
    scenario(
        "W08",
        Plant::TwoWorkspaces,
        0,
        &[(0, SessionDelete), (1, SessionDelete)],
        Restart,
    ),
    scenario(
        "W09",
        Plant::TwoWorkspaces,
        0,
        &[(0, SessionDelete), (1, SessionDelete)],
        Rebuild,
    ),
    scenario(
        "W10",
        Plant::TwoWorkspaces,
        0,
        &[(0, Expiry), (1, Expiry)],
        Restart,
    ),
    scenario(
        "W11",
        Plant::TwoWorkspaces,
        0,
        &[(0, Expiry), (1, Expiry)],
        Rebuild,
    ),
    // Two sessions of one workspace, a captured message each.
    scenario(
        "S01",
        Plant::TwoSessions,
        0,
        &[(0, SessionDelete), (1, SessionDelete)],
        Nothing,
    ),
    scenario(
        "S02",
        Plant::TwoSessions,
        0,
        &[(1, SessionDelete), (0, SessionDelete)],
        Nothing,
    ),
    scenario(
        "S03",
        Plant::TwoSessions,
        0,
        &[(0, Expiry), (1, SessionDelete)],
        Nothing,
    ),
    scenario(
        "S04",
        Plant::TwoSessions,
        0,
        &[(1, SessionDelete), (0, Expiry)],
        Nothing,
    ),
    scenario(
        "S05",
        Plant::TwoSessions,
        0,
        &[(0, SessionDelete), (1, SessionDelete)],
        Restart,
    ),
    scenario(
        "S06",
        Plant::TwoSessions,
        0,
        &[(0, SessionDelete), (1, SessionDelete)],
        Rebuild,
    ),
    // A typed message and a stored body of the same words, in one session.
    scenario(
        "T01",
        Plant::TypedAndPasted,
        0,
        &[(0, Expiry), (1, Expiry)],
        Nothing,
    ),
    scenario(
        "T02",
        Plant::TypedAndPasted,
        1,
        &[(1, Expiry), (0, Expiry)],
        Nothing,
    ),
    scenario(
        "T03",
        Plant::TypedAndPasted,
        0,
        &[(0, SessionDelete), (1, SessionDelete)],
        Nothing,
    ),
    // One captured message that two memories cite.
    scenario(
        "C01",
        Plant::TwoCiters,
        0,
        &[(0, SessionDelete), (1, EraseRecord), (2, EraseRecord)],
        Nothing,
    ),
    scenario(
        "C02",
        Plant::TwoCiters,
        0,
        &[(1, EraseRecord), (2, EraseRecord), (0, SessionDelete)],
        Nothing,
    ),
    scenario(
        "C03",
        Plant::TwoCiters,
        0,
        &[(1, EraseRecord), (0, SessionDelete), (2, EraseRecord)],
        Nothing,
    ),
    scenario(
        "C04",
        Plant::TwoCiters,
        0,
        &[(0, Expiry), (1, EraseRecord), (2, EraseRecord)],
        Nothing,
    ),
    scenario(
        "C05",
        Plant::TwoCiters,
        0,
        &[(1, EraseRecord), (2, EraseRecord), (0, Expiry)],
        Nothing,
    ),
    scenario(
        "C06",
        Plant::TwoCiters,
        0,
        &[(0, SessionDelete), (1, Correct), (2, EraseRecord)],
        Nothing,
    ),
    scenario(
        "C07",
        Plant::TwoCiters,
        0,
        &[(0, SessionDelete), (1, Mark), (2, EraseRecord)],
        Nothing,
    ),
    scenario(
        "C08",
        Plant::TwoCiters,
        0,
        &[(0, SessionDelete), (1, EraseProject)],
        Nothing,
    ),
    scenario(
        "C09",
        Plant::TwoCiters,
        0,
        &[(0, SessionDelete), (1, EraseRecord), (2, EraseRecord)],
        Restart,
    ),
    scenario(
        "C10",
        Plant::TwoCiters,
        0,
        &[(0, SessionDelete), (1, EraseRecord), (2, EraseRecord)],
        Rebuild,
    ),
    // One captured message that one memory cites.
    scenario(
        "K01",
        Plant::CaptureAndCiter,
        0,
        &[(0, SessionDelete), (1, EraseRecord)],
        Nothing,
    ),
    scenario(
        "K02",
        Plant::CaptureAndCiter,
        0,
        &[(1, EraseRecord), (0, SessionDelete)],
        Nothing,
    ),
    scenario(
        "K03",
        Plant::CaptureAndCiter,
        0,
        &[(0, Expiry), (1, EraseRecord)],
        Nothing,
    ),
    scenario(
        "K04",
        Plant::CaptureAndCiter,
        0,
        &[(1, EraseRecord), (0, Expiry)],
        Nothing,
    ),
    scenario(
        "K05",
        Plant::CaptureAndCiter,
        0,
        &[(0, SessionDelete), (1, Correct)],
        Nothing,
    ),
    scenario(
        "K06",
        Plant::CaptureAndCiter,
        0,
        &[(0, SessionDelete), (1, Mark)],
        Nothing,
    ),
    scenario(
        "K07",
        Plant::CaptureAndCiter,
        0,
        &[(0, SessionDelete), (1, EraseProject)],
        Nothing,
    ),
    // A note and a rule of the same words, in one workspace.
    scenario(
        "N01",
        Plant::NoteAndRule,
        0,
        &[(0, EraseRecord), (1, EraseRecord)],
        Nothing,
    ),
    scenario(
        "N02",
        Plant::NoteAndRule,
        0,
        &[(1, EraseRecord), (0, EraseRecord)],
        Nothing,
    ),
    scenario(
        "N03",
        Plant::NoteAndRule,
        0,
        &[(0, Correct), (1, EraseRecord)],
        Nothing,
    ),
    scenario(
        "N04",
        Plant::NoteAndRule,
        0,
        &[(0, Mark), (1, EraseRecord)],
        Nothing,
    ),
    scenario(
        "N05",
        Plant::NoteAndRule,
        0,
        &[(0, EraseRecord), (1, Correct)],
        Nothing,
    ),
    scenario("N06", Plant::NoteAndRule, 0, &[(0, EraseProject)], Nothing),
    scenario(
        "N07",
        Plant::NoteAndRule,
        0,
        &[(0, EraseRecord), (1, EraseRecord)],
        Restart,
    ),
    scenario(
        "N08",
        Plant::NoteAndRule,
        0,
        &[(0, EraseRecord), (1, EraseRecord)],
        Rebuild,
    ),
    // A memory of the same words in each of two workspaces.
    scenario(
        "M01",
        Plant::TwoMemories,
        0,
        &[(0, EraseRecord), (1, EraseRecord)],
        Nothing,
    ),
    scenario(
        "M02",
        Plant::TwoMemories,
        0,
        &[(1, EraseRecord), (0, EraseRecord)],
        Nothing,
    ),
    scenario(
        "M03",
        Plant::TwoMemories,
        0,
        &[(0, EraseProject), (1, EraseProject)],
        Nothing,
    ),
    scenario(
        "M04",
        Plant::TwoMemories,
        0,
        &[(0, Correct), (1, EraseRecord)],
        Nothing,
    ),
    scenario(
        "M05",
        Plant::TwoMemories,
        0,
        &[(0, EraseProject), (1, EraseRecord)],
        Restart,
    ),
    // A captured message in one workspace and a memory of the same words in the other.
    scenario(
        "X01",
        Plant::CaptureAndMemory,
        0,
        &[(0, SessionDelete), (1, EraseRecord)],
        Nothing,
    ),
    scenario(
        "X02",
        Plant::CaptureAndMemory,
        0,
        &[(1, EraseRecord), (0, SessionDelete)],
        Nothing,
    ),
    scenario(
        "X03",
        Plant::CaptureAndMemory,
        0,
        &[(0, Expiry), (1, EraseRecord)],
        Nothing,
    ),
    scenario(
        "X04",
        Plant::CaptureAndMemory,
        0,
        &[(1, EraseRecord), (0, Expiry)],
        Nothing,
    ),
    scenario(
        "X05",
        Plant::CaptureAndMemory,
        0,
        &[(1, Correct), (0, SessionDelete)],
        Nothing,
    ),
    scenario(
        "X06",
        Plant::CaptureAndMemory,
        0,
        &[(1, Correct), (0, SessionDelete), (1, EraseRecord)],
        Nothing,
    ),
    // What a correction and a retirement leave, and what the erase of the same record then takes.
    scenario(
        "N09",
        Plant::NoteAndRule,
        0,
        &[(0, Correct), (1, EraseRecord), (0, EraseRecord)],
        Nothing,
    ),
    scenario(
        "N10",
        Plant::NoteAndRule,
        0,
        &[(0, Retire), (1, Retire)],
        Nothing,
    ),
    scenario(
        "N11",
        Plant::NoteAndRule,
        0,
        &[(0, Retire), (1, Retire), (0, EraseRecord), (1, EraseRecord)],
        Nothing,
    ),
    scenario(
        "M06",
        Plant::TwoMemories,
        0,
        &[(0, Correct), (1, EraseRecord), (0, EraseRecord)],
        Nothing,
    ),
    scenario(
        "N12",
        Plant::NoteAndRuleTogether,
        0,
        &[(0, EraseRecord), (1, EraseRecord)],
        Nothing,
    ),
    scenario(
        "N13",
        Plant::NoteAndRuleTogether,
        0,
        &[(1, EraseRecord), (0, EraseRecord)],
        Nothing,
    ),
    scenario(
        "N14",
        Plant::NoteAndRuleTogether,
        0,
        &[(0, Correct), (1, EraseRecord)],
        Nothing,
    ),
    // The controls with one holder.
    scenario("O01", Plant::OneCapture, 0, &[(0, Expiry)], Nothing),
    scenario("O02", Plant::OneCapture, 0, &[(0, SessionDelete)], Nothing),
    scenario("O03", Plant::OneCapture, 0, &[(0, SessionDelete)], Rebuild),
    scenario("O04", Plant::OneCapture, 0, &[(0, Expiry)], Rebuild),
    scenario("O05", Plant::OneMemory, 0, &[(0, EraseRecord)], Nothing),
    scenario("O06", Plant::OneMemory, 0, &[(0, Correct)], Nothing),
    scenario("O07", Plant::OneMemory, 0, &[(0, Retire)], Nothing),
    scenario("O08", Plant::OneMemory, 0, &[(0, Mark)], Nothing),
    // The block's read and the search by words, with memories that the automatic surfaces serve.
    scenario(
        "B01",
        Plant::TwoStated,
        0,
        &[(0, EraseRecord), (1, EraseRecord)],
        Nothing,
    ),
    scenario(
        "B02",
        Plant::TwoStated,
        0,
        &[(1, EraseProject), (0, EraseProject)],
        Nothing,
    ),
    scenario(
        "B03",
        Plant::TwoStated,
        0,
        &[(0, Mark), (1, EraseRecord)],
        Nothing,
    ),
    scenario(
        "B04",
        Plant::TwoStated,
        0,
        &[(0, EraseRecord), (1, EraseRecord)],
        Restart,
    ),
    scenario(
        "B05",
        Plant::TwoStated,
        0,
        &[(0, Correct), (1, Retire)],
        Nothing,
    ),
    scenario(
        "B06",
        Plant::TwoStatedTogether,
        0,
        &[(0, EraseRecord), (1, EraseRecord)],
        Nothing,
    ),
    scenario(
        "B07",
        Plant::TwoStatedTogether,
        0,
        &[(1, EraseRecord), (0, EraseRecord)],
        Rebuild,
    ),
    scenario(
        "K08",
        Plant::CaptureAndCiter,
        0,
        &[(0, SessionDelete), (1, Retire)],
        Nothing,
    ),
    scenario(
        "K09",
        Plant::CaptureAndCiter,
        0,
        &[(1, Retire), (0, SessionDelete)],
        Nothing,
    ),
    scenario(
        "K10",
        Plant::CaptureAndCiter,
        0,
        &[(0, SessionDelete), (1, EraseRecord)],
        Restart,
    ),
    scenario(
        "K11",
        Plant::CaptureAndCiter,
        0,
        &[(0, SessionDelete), (1, EraseRecord)],
        Rebuild,
    ),
];

const UNOWNED: &str = "e.invalidated_commit_seq IS NULL
    AND EXISTS(SELECT 1 FROM observations o WHERE o.evidence_id=e.evidence_id
               AND o.observation_kind='source_descriptor' AND o.invalidated_commit_seq IS NOT NULL)
    AND NOT EXISTS(SELECT 1 FROM observations o WHERE o.evidence_id=e.evidence_id
                   AND o.invalidated_commit_seq IS NULL)
    AND NOT EXISTS(SELECT 1 FROM decisions d WHERE d.evidence_id=e.evidence_id
                   AND d.invalidated_commit_seq IS NULL)
    AND NOT EXISTS(SELECT 1 FROM decision_events v JOIN decisions d ON d.decision_id=v.decision_id
                   WHERE v.evidence_id=e.evidence_id AND d.invalidated_commit_seq IS NULL)
    AND NOT EXISTS(SELECT 1 FROM asserted_edges a WHERE a.evidence_id=e.evidence_id
                   AND a.invalidated_commit_seq IS NULL)
    AND NOT EXISTS(SELECT 1 FROM capture_pin_refs r JOIN capture_pins p USING(capture_pin_id)
                   WHERE r.evidence_id=e.evidence_id AND COALESCE(r.released_at,p.released_at) IS NULL)";

/// The readers' horizon, as a database's vacuum has one: each of the evidence's descriptors was retired at or behind
/// the checkpoint of every registered consumer of the commit log, so that no consumer has yet to read a snapshot in
/// which a descriptor of it stood. With no consumer registered nothing is behind the horizon, as the collector holds
/// it for an artifact.
const BEHIND_HORIZON: &str = "AND NOT EXISTS(SELECT 1 FROM observations o WHERE o.evidence_id=e.evidence_id
    AND o.observation_kind='source_descriptor'
    AND o.invalidated_commit_seq>COALESCE((SELECT MIN(checkpoint_commit_seq) FROM outbox_consumers),-1))";

impl World {
    /// The live evidence of the whole store whose every descriptor is retired and that no live row cites and no pin
    /// holds: its object id and its artifact's digest and length. [`UNOWNED`] is the recount's rule, in SQL of its own.
    fn unowned(&self) -> Vec<(String, String, i64)> {
        self.unowned_where("")
    }

    /// [`Self::unowned`], narrowed by `more`, a further condition on the evidence `e`.
    fn unowned_where(&self, more: &str) -> Vec<(String, String, i64)> {
        let sql = format!(
            "SELECT e.object_id,e.artifact_digest,e.byte_length FROM evidence_meta e WHERE {UNOWNED} {more}
             ORDER BY e.object_id"
        );
        let store = kernel(self.daemon().data_home());
        let mut statement = store.prepare(&sql).unwrap();
        let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)));
        rows.unwrap().map(Result::unwrap).collect()
    }

    /// The census of [`Self::unowned`] in words.
    fn census(&self) -> String {
        let unowned = self.unowned();
        let bytes: i64 = unowned.iter().map(|(_, _, bytes)| bytes).sum();
        format!(
            "{} live evidence rows that nothing owns or cites, {bytes} bytes",
            unowned.len()
        )
    }

    /// The prototype, where `H273_RELEASE` is set: releases the evidence of [`Self::unowned`] that stands behind the
    /// readers' horizon ([`BEHIND_HORIZON`]) in one commit, by the Kernel's own retirement, which refuses evidence
    /// that a live row cites, and hands each artifact to the collector, as a session's delete and an erase do for
    /// what is their own. Answers what it did, for the table.
    fn release(&self) -> String {
        if std::env::var_os("H273_RELEASE").is_none() {
            return String::new();
        }
        let unowned = self.unowned_where(BEHIND_HORIZON);
        if unowned.is_empty() {
            return String::new();
        }
        let (store, now) = (self.store(), self.now());
        let mut released = 0;
        let key = format!("h273-release:{now}:{}", store.tip().unwrap());
        let committed = store.commit(intent(&key), |envelope| {
            for (object_id, ..) in &unowned {
                let standing = envelope.evidence_standing(object_id)?;
                if standing.is_some_and(|standing| standing.retirable) {
                    envelope.retire_evidence(object_id)?;
                    released += 1;
                }
            }
            Ok(String::new())
        });
        if let Err(error) = committed {
            return format!("; prototype release failed: {error:?}");
        }
        // The claim consumer passes the release's commit, as the daemon's own does, ahead of the hand-over.
        materialize(&store);
        let mut taken = 0;
        let mut digests: Vec<&String> = unowned.iter().map(|(_, digest, _)| digest).collect();
        digests.sort();
        digests.dedup();
        for digest in digests {
            let wait = std::time::Instant::now() + std::time::Duration::from_secs(5);
            taken += usize::from(store.reclaim_artifact(digest, now, wait) == Ok(true));
        }
        format!("; prototype released {released} rows, {taken} artifacts gone")
    }
}

impl World {
    /// The objects of the artifact store: how many files, and their bytes.
    fn objects(&self) -> (usize, u64) {
        let (mut files, mut bytes) = (0, 0);
        let Ok(shards) = std::fs::read_dir(self.daemon().data_home().join(OBJECTS)) else {
            return (0, 0);
        };
        for shard in shards {
            let Ok(entries) = std::fs::read_dir(shard.unwrap().path()) else {
                continue;
            };
            for entry in entries {
                let meta = entry.unwrap().metadata().unwrap();
                if meta.is_file() {
                    files += 1;
                    bytes += meta.len();
                }
            }
        }
        (files, bytes)
    }

    /// How many source descriptors are live.
    fn live_descriptors(&self) -> i64 {
        let sql = "SELECT COUNT(*) FROM observations
                   WHERE observation_kind='source_descriptor' AND invalidated_commit_seq IS NULL";
        count(self.daemon().data_home(), sql)
    }
}

/// What corrections leave in the artifact store, measured: one memory of about 1,300 bytes is corrected fifty times,
/// each time into other words, with the claim consumer behind every commit. The lines give the objects and the live
/// descriptors behind the corrections, a hundred days of daily maintenance later, and behind an erase of the record.
/// With `H273_RELEASE` the prototype runs behind every correction and in every maintenance.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn corrections_leave_an_artifact_each() {
    let _clock = CLOCK.lock().await;
    let mut world = World::start(false).await;
    let words = |round: usize| prose(&format!("round{round}x"), 100);
    let first = json!({"op": "insert_decision", "spec": spec("rule-0", 1, &words(0), "")});
    assert_eq!(
        said(&world.commit(Ws::Ours, "rule-0", vec![first]).await),
        "available"
    );
    materialize(&world.store());
    let mut out = String::new();
    let mut state = |world: &World, at: &str| {
        let (files, bytes) = world.objects();
        let _ = writeln!(
            out,
            "{at}: {files} objects, {bytes} bytes; {} live descriptors; {}",
            world.live_descriptors(),
            world.census()
        );
    };
    state(&world, "one memory, no correction");
    for round in 1..=50 {
        let (replaced, next) = (format!("rule-{}", round - 1), format!("rule-{round}"));
        let correction = supersede(&replaced, &next, round as i64 + 1, &words(round));
        let answer = world.commit(Ws::Ours, &next, vec![correction]).await;
        assert_eq!(said(&answer), "available", "{answer}");
        materialize(&world.store());
        world.release();
    }
    state(&world, "behind 50 corrections");
    for _ in 0..100 {
        world.step(DAY);
        world.pass();
    }
    state(&world, "100 days of daily maintenance later");
    let record = Holder::Memory {
        ws: Ws::Ours,
        object: "rule-50".to_owned(),
    };
    let erased = world.end(&record, Way::EraseRecord, 0).await.unwrap();
    state(&world, &format!("behind an erase of the record ({erased})"));
    println!("{out}");
    if let Ok(path) = std::env::var("H273_MEASURE") {
        std::fs::write(path, &out).unwrap();
    }
}

/// An expiry whose instant lies inside the commit of a memory that cites the source, by the stepped clock, in three
/// orders. The Kernel has one writer, so a sweep stands wholly ahead of the citing commit or wholly behind it; what
/// can lie inside the commit is the deadline's instant.
///
/// `inside`: the clock stands a minute short of the deadline when the citing commit begins and a minute past it when
/// the commit's own write runs; the sweep runs behind the commit. `sweep first`: the sweep runs at the deadline's own
/// millisecond, and the citation is sent behind it. `late`: the deadline is a day gone, no sweep has run, the
/// citation commits, and the sweep runs behind it.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn an_expiry_inside_the_citing_commit() {
    let _clock = CLOCK.lock().await;
    let mut out = String::new();
    for order in ["inside", "sweep first", "late"] {
        let mut world = World::start(false).await;
        let capture = world.capture(Ws::Ours, SESSION, "msg-c", world.now(), None);
        let Holder::Capture { handle, .. } = capture.clone() else {
            unreachable!();
        };
        let answer = world
            .commit(Ws::Ours, "m-one", vec![insert("m-one", "m-one")])
            .await;
        assert_eq!(said(&answer), "available", "{answer}");
        materialize(&world.store());
        let citer = Holder::Citer {
            ws: Ws::Ours,
            object: "m-one".to_owned(),
            cited: handle.clone(),
        };
        let holders = [("cited capture", capture), ("citing memory", citer)];
        let deadline = world.retain_until(&handle.evidence_id).unwrap();
        let store = world.store();
        let _ = writeln!(out, "### expiry and citation, {order}\n");
        let _ = writeln!(
            out,
            "| step | what was done, and what the product said | each holder then | file | recount of the reasons |"
        );
        let _ = writeln!(out, "|---|---|---|---|---|");
        let said = match order {
            "inside" => {
                world.step(deadline - MINUTE - world.now());
                let key = format!("cite:dec-m-one:{}", handle.evidence_id);
                let cited = store.commit(intent(&key), |envelope| {
                    kernel::test_clock::step(2 * MINUTE);
                    let event = DecisionEventSpec {
                        event_kind: "memory_capture_citation".to_string(),
                        payload: DecisionEventPayload {
                            summary: "cites the captured source message block".to_string(),
                        },
                        evidence_id: Some(handle.evidence_id.clone()),
                        recorded_at: deadline,
                    };
                    envelope.append_decision_event("dec-m-one", event)?;
                    Ok(String::new())
                });
                world.offset += 2 * MINUTE;
                let sql = "SELECT recorded_at FROM commit_log WHERE operation_key=?1";
                let recorded: i64 =
                    (kernel(world.daemon().data_home()).query_row(sql, [&key], |row| row.get(0)))
                        .unwrap();
                format!(
                    "citing commit: {:?}, recorded {} ms from the deadline; then {}",
                    cited.map(|_| "committed"),
                    recorded - deadline,
                    world.pass()
                )
            }
            "sweep first" => {
                world.step(deadline - world.now());
                let swept = store.expire_harness_captures(deadline).unwrap();
                let cited = cite(&store, "dec-m-one", &handle.evidence_id, world.now());
                format!(
                    "sweep at the deadline's millisecond retired {} kept {}; then the citing commit: {:?}",
                    swept.retired,
                    swept.retained,
                    cited.map(|()| "committed")
                )
            }
            _ => {
                world.step(deadline + DAY - world.now());
                let cited = cite(&store, "dec-m-one", &handle.evidence_id, world.now());
                format!(
                    "citing commit a day behind the deadline: {:?}; then {}",
                    cited.map(|()| "committed"),
                    world.pass()
                )
            }
        };
        line(&world, &holders, "1", &said, deadline, &mut out).await;
        let leaves = world.leaves();
        let _ = writeln!(out, "| last | when the file leaves | {leaves} | | |\n");
    }
    println!("{out}");
    if let Ok(path) = std::env::var("H273_EXPIRY") {
        std::fs::write(path, &out).unwrap();
    }
}

impl Plant {
    fn words(self) -> &'static str {
        match self {
            Self::TwoWorkspaces => "two workspaces, a captured message each",
            Self::TwoSessions => "two sessions of one workspace, a captured message each",
            Self::TypedAndPasted => "one session: a typed message and a command's stored body",
            Self::TwoCiters => "one captured message that two memories cite",
            Self::CaptureAndCiter => "one captured message that one memory cites",
            Self::NoteAndRule => "one workspace: a note and a rule of the same words",
            Self::NoteAndRuleTogether => {
                "one workspace: a note and a rule of the same words, written in one commit"
            }
            Self::TwoMemories => "two workspaces, a memory of the same words each",
            Self::CaptureAndMemory => {
                "a captured message in one workspace, a memory of the same words in the other"
            }
            Self::OneCapture => "control: one captured message alone",
            Self::OneMemory => "control: one memory alone",
            Self::TwoStated => {
                "two workspaces, a memory of the same words each, stated by the user"
            }
            Self::TwoStatedTogether => {
                "one workspace: two memories of the same words, stated by the user"
            }
        }
    }
}

/// What the recount costs, measured beside the collector's own pass on the same store: `H273_ROWS` captured messages
/// of words of their own in one session (1,000 where it is unset). Every
/// message stands live and owned, so the recount reads every live row and finds none. Five readings each.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn the_recount_is_timed_beside_the_collector() {
    let _clock = CLOCK.lock().await;
    let rows: usize = (std::env::var("H273_ROWS").ok())
        .and_then(|rows| rows.parse().ok())
        .unwrap_or(1_000);
    let mut world = World::start(false).await;
    let planted = std::time::Instant::now();
    for row in 0..rows {
        world.text = prose(&format!("bulk{row}x"), 12);
        world.capture(Ws::Ours, SESSION, &format!("msg-{row}"), world.now(), None);
    }
    let planted = planted.elapsed();
    materialize(&world.store());
    let mut out = format!(
        "{rows} captured messages planted in {:.1} s\n",
        planted.as_secs_f64()
    );
    let mut timed = |name: &str, run: &dyn Fn() -> String| {
        let mut readings = Vec::new();
        let mut last = String::new();
        for _ in 0..5 {
            let began = std::time::Instant::now();
            last = run();
            readings.push(began.elapsed().as_secs_f64() * 1_000.0);
        }
        readings.sort_by(f64::total_cmp);
        let _ = writeln!(
            out,
            "{name}: min {:.1} ms, median {:.1} ms, max {:.1} ms ({last})",
            readings[0], readings[2], readings[4]
        );
    };
    timed("recount of the whole store", &|| world.census());
    let (store, now) = (world.store(), world.now());
    timed("collector's pass", &|| {
        let done = store.run_staging_maintenance(now).unwrap();
        format!("took {} objects", done.artifact_gc.reclaimed_objects)
    });
    timed("sweep of the harness captures", &|| {
        let swept = store.expire_harness_captures(now).unwrap();
        format!("retired {} kept {}", swept.retired, swept.retained)
    });
    let (files, bytes) = world.objects();
    let _ = writeln!(out, "{files} objects, {bytes} bytes");
    println!("{out}");
    if let Ok(path) = std::env::var("H273_COST") {
        std::fs::write(path, &out).unwrap();
    }
}

impl World {
    /// Writes the memory `object` whose summary is the text as a statement of the user's, admitted as explicit user
    /// text (as `a_delete_takes_a_decision_admitted_as_explicit_user_text` of `delete.rs` admits one), so that the
    /// automatic surfaces serve it, and has the claim consumer publish it.
    fn stated(&self, ws: Ws, object: &str) -> Holder {
        let (store, root, text) = (self.store(), self.root(ws).to_path_buf(), self.text.clone());
        let stated = store.commit(intent(&format!("stated:{object}")), |envelope| {
            let (_, scope) = ensure_route_scope(envelope, &root)?;
            ensure_domain(envelope, "memory")?;
            envelope.insert_decision(DecisionSpec {
                source_kind: "user".to_owned(),
                ..memory_decision_spec(object, &scope, "adr_accepted", &text)
            })?;
            let user = (SourceClass::ExplicitUser, TaintClass::UserExplicit);
            envelope.record_admission(admission(object, EventKind::AcceptedAdr, None, user))?;
            Ok(String::new())
        });
        stated.expect("the stated memory");
        materialize(&store);
        Holder::Stated {
            ws,
            object: object.to_owned(),
        }
    }

    /// The matching page of the workspace's memories for two words of the text: the search by words that the
    /// portable Find scans by.
    async fn search(&self, ws: Ws) -> Value {
        let words: Vec<&str> = self.text.split(' ').take(2).collect();
        let request = json!({
            "method": "kernel.read",
            "session_id": SESSION,
            "project_root": self.root(ws).to_str().unwrap(),
            "surface": "explicit_search",
            "as_of": null,
            "gated": false,
            "matching": words.join(" "),
            "decisions_of": "memory",
        });
        self.call(ws, request).await
    }

    /// The roads of a stated memory: by id, the list, the read behind the block, and the search by words.
    async fn stated_reads(&self, ws: Ws, object: &str) -> String {
        let by_id = self.read(ws, "explicit_search", Some(&[object])).await;
        let list = self.read(ws, "explicit_search", None).await;
        let block = self.read(ws, "auto_inject", None).await;
        let search = self.search(ws).await;
        format!(
            "by id: {}; list: {}; block read: {}; search by words: {}",
            self.row_of(&by_id, object),
            self.row_of(&list, object),
            self.row_of(&block, object),
            self.row_of(&search, object)
        )
    }
}

impl World {
    /// One pass of the daemon's own maintenance (`sweep_and_sample`) at the clock's instant, whole, with the claim
    /// consumer ahead of it and behind it, and what it said.
    fn own_pass(&self) -> String {
        let (store, now) = (self.store(), self.now());
        materialize(&store);
        let memory = self.daemon().memory_store().expect("the Memory Store");
        let pass = daemon::memory_reviewer::lifecycle::sweep_and_sample(
            &memory,
            Some(&store),
            now,
            None,
            &|| false,
        );
        materialize(&store);
        match pass {
            Some(pass) => format!(
                "the daemon's own pass: sweep retired {} kept {}, healthy {}",
                pass.harness_expiry.retired, pass.harness_expiry.retained, pass.healthy
            ),
            None => "the daemon's own pass was cancelled".to_owned(),
        }
    }
}

/// The acceptance test of the finding `OUTSIDE-explore-order-of-ends`. A session's delete and the end of the memory
/// that cites one of its messages, by an erase, by a correction and by a retirement, each in both orders, and one
/// pass of the daemon's own maintenance behind them: the message's evidence reads nothing and its file is gone. It
/// rejects an end of a citation that leaves the evidence of a deleted session live to its deadline, which the default
/// branch does in the order of the delete first for all three ends, and the head of #2286 for the correction and the
/// retirement; with the process started under `EIDNARA_H273_RELEASE` it passes.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
#[ignore = "fails on the default branch in the order of the delete first"]
async fn acceptance_a_delete_and_an_erase_take_the_cited_message_in_either_order() {
    let _clock = CLOCK.lock().await;
    let mut left = Vec::new();
    let orders = [EraseRecord, Correct, Retire].into_iter().flat_map(|end| {
        [
            [(0, SessionDelete), (1, end)],
            [(1, end), (0, SessionDelete)],
        ]
    });
    for steps in orders {
        let mut world = World::start(false).await;
        let holders = world.plant(Plant::CaptureAndCiter, 0).await;
        for (ordinal, (index, way)) in steps.iter().enumerate() {
            let ended = world.end(&holders[*index].1, *way, ordinal).await;
            ended.expect("a way of the holder");
        }
        world.own_pass();
        let Holder::Capture { handle, .. } = &holders[0].1 else {
            unreachable!();
        };
        let (file, read) = (world.file(), world.evidence_read(handle));
        if file || read == "yes" {
            left.push(format!(
                "{steps:?}: the file stands: {file}; the evidence read answers the text: {read}"
            ));
        }
    }
    assert!(left.is_empty(), "{left:#?}");
}

/// The acceptance test of the finding `OUTSIDE-explore-dead-claims`. One memory is corrected into other words, and
/// behind the claim consumer and one pass of the daemon's own maintenance no live evidence stands without a
/// descriptor or a citation, and the old words' file is gone. It rejects a correction that leaves the old words'
/// evidence live for good, which the default branch does; with the process started under `EIDNARA_H273_RELEASE` it
/// passes.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
#[ignore = "fails on the default branch"]
async fn acceptance_a_correction_leaves_no_evidence_without_an_owner() {
    let _clock = CLOCK.lock().await;
    let mut world = World::start(false).await;
    let holders = world.plant(Plant::OneMemory, 0).await;
    let corrected = world.end(&holders[0].1, Way::Correct, 0).await;
    assert_eq!(corrected.as_deref(), Some("available"));
    world.own_pass();
    assert_eq!(
        (world.unowned().len(), world.file()),
        (0, false),
        "{}",
        world.census()
    );
}

/// The acceptance test of the second case of the finding `OUTSIDE-explore-days-on-disk`. Under a current search
/// projection a session is deleted, the projection is rebuilt, and one pass of the daemon's own maintenance runs: the
/// deleted session's uncited message has no file. It rejects a delete whose artifact stands to the ended capture's
/// deadline because a hold pinned it at the delete and nothing asked again, which the default branch does; with the
/// process started under `EIDNARA_H273_RELEASE` it passes.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
#[ignore = "fails on the default branch"]
async fn acceptance_a_deleted_sessions_file_goes_once_the_projection_is_rebuilt() {
    let _clock = CLOCK.lock().await;
    let mut world = World::start(true).await;
    let holders = world.plant(Plant::OneCapture, 0).await;
    materialize(&world.store());
    rebuild(world.daemon()).await;
    let deleted = world.end(&holders[0].1, Way::SessionDelete, 0).await;
    assert_eq!(deleted.as_deref(), Some("ok"));
    rebuild(world.daemon()).await;
    let pass = world.own_pass();
    assert!(!world.file(), "the file stands behind {pass}");
}
