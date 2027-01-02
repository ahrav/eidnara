//! What the six cases share: a site (a daemon under a data root of its own, the test's client, its gateways and two of
//! the writes a host has), a plugin's session, the members of a Bind, the registry's reader, the check of a case's names
//! against its rows, the list of the probes that look for what an act leaves behind and the writer of a case's record,
//! with the tests of that check, of the list, of the writer, of the registry, of the site, of the gateway process's
//! reader and of the helpers that read an answer.

use std::any::Any;
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::io::ErrorKind;
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::PermissionsExt as _;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime};

use daemon::kernel_route_fixtures::{
    commit_request, egress_request, eligibility_request, ingest_begin_request,
    ingest_finish_request, ingest_page_request, read_request, route_identity, route_request,
    sha256_hex,
};
use eval_core::RetentionPlace::{Answers, Client as Held, Files, Rows};
use eval_core::{
    IsolationClass, IsolationDaemon, IsolationRecord, ProbeReport, RetentionPlace, carries,
    parse_isolation_record,
};
use host_runtime::{CallError, Client, ClientRoute, RouteTarget, TargetKind};
use portable_contract::BindRequest;
use portable_gateway::{
    GatewayConfig, SeedError, SeedMemory, SeedStanding, SeedStatement, Written, seed_as,
};
use serde_json::{Value, json};

use super::cited::{ruled_lines, ruled_of, ruling};
use super::deployed::{answered_by, siblings_of};
use super::support::data_files::{self, files_holding, listing};
use super::support::direct_host::{
    FixtureProcess, Launch, request_json, try_request_json, wait_for_store,
};
pub use super::support::gateway_process::ALIKE;
use super::support::gateway_process::{
    GatewayProcess as Process, ended as run, erase_command, find, handle_of, private_dir, read,
};

/// The variable that chooses the daemon of a run: with the value `build` each data root gets a daemon of this
/// crate's own `eidnara-host`, started with a development payload as the conformance suite's real-build provider
/// starts one; with any other value, or unset, it gets the fixture daemon.
const DAEMON_VARIABLE: &str = "PORTABLE_ISOLATION_DAEMON";

/// The variable that names a directory for the case tests' records, one file a case and daemon, which the evaluator's
/// report of a run reads. The directory stands ahead of the run and holds no record of the case and daemon. Unset, no
/// record is written.
const RECORD_VARIABLE: &str = "PORTABLE_ISOLATION_RECORD";

/// The fixture daemon and the directory of its data root.
type Fixture = (FixtureProcess, tempfile::TempDir);

/// A daemon of the run's kind, which ends when it is dropped, and its data root. The fixture daemon writes its log
/// under the data root, as a real build's does.
fn start_daemon(config_home: &Path) -> (Box<dyn Any>, PathBuf) {
    if real_build() {
        return start_build(config_home);
    }
    let state = private_dir();
    // The fixture daemon closes its root at its start, so the mode it was made with shows ahead of that alone.
    assert_eq!(mode_of(state.path()), 0o700, "the state root's mode");
    let root = std::fs::canonicalize(state.path()).expect("the state root resolves");
    let log = std::fs::File::create(root.join("daemon.log")).expect("the daemon's log");
    let launch = Launch::at(root.clone()).config_home(config_home);
    let start = AssertUnwindSafe(|| launch.stderr(log.into()).start());
    let fixture = catch_unwind(start).unwrap_or_else(|_| {
        let log = std::fs::read_to_string(root.join("daemon.log")).unwrap_or_default();
        panic!("the fixture daemon did not start; its log: {log}")
    });
    let fixture: Fixture = (fixture, state);
    (Box::new(fixture), root)
}

/// The permission bits of `directory`.
fn mode_of(directory: &Path) -> u32 {
    let metadata = std::fs::metadata(directory).expect("the directory's metadata");
    metadata.permissions().mode() & 0o777
}

/// A daemon that `eidnara-host start` started with a development payload.
#[cfg(target_os = "linux")]
fn start_build(config_home: &Path) -> (Box<dyn Any>, PathBuf) {
    let mut scene = super::support::held_calls::Scene::new();
    scene.config_home = Some(config_home.to_path_buf());
    let root = scene.data_root();
    let started = scene.start();
    assert_eq!(
        (&started["ok"], &started["state"]),
        (&json!(true), &json!("running")),
        "{started}"
    );
    (Box::new(scene), root)
}

#[cfg(not(target_os = "linux"))]
fn start_build(_config_home: &Path) -> (Box<dyn Any>, PathBuf) {
    panic!("{DAEMON_VARIABLE}=build serves Linux x64 gnu alone");
}

/// A route at `root` with a plugin's harness name, which names `person` as its principal where one is given.
pub async fn open_route(
    client: &Client,
    root: &Path,
    harness: &str,
    session: &str,
    person: Option<&str>,
) -> ClientRoute {
    let target = RouteTarget {
        module_id: "context".to_owned(),
        kind: TargetKind::ToolProvider,
    };
    let mut identity = route_identity(root, harness, session);
    identity.principal = person.map(str::to_owned);
    let route = client.open_route(target, identity).await;
    route.unwrap_or_else(|error| panic!("{session}: no route opens: {error}"))
}

/// The values of a session's rows, by their table.
pub type SessionRows = BTreeMap<String, Vec<Vec<rusqlite::types::Value>>>;

/// One session of a plugin: a route of the site's client, with the serializer profile of its passes.
pub struct Session<'a> {
    site: &'a Site,
    pub project: &'a Path,
    profile: &'static str,
    pub id: String,
    /// The person that the session's route names.
    person: Option<String>,
    route: ClientRoute,
}

impl<'a> Session<'a> {
    /// `plugin` holds the harness name and the serializer profile.
    pub async fn open(
        site: &'a Site,
        project: &'a Path,
        plugin: (&'static str, &'static str),
        id: &str,
        person: Option<&str>,
    ) -> Self {
        let (harness, profile) = plugin;
        Self {
            site,
            project,
            profile,
            id: id.to_owned(),
            person: person.map(str::to_owned),
            route: open_route(&site.client, project, harness, id, person).await,
        }
    }

    /// Closes the session's route, as a plugin does at its end.
    pub async fn close(self) {
        let closed = self.site.client.close_route(self.route).await;
        closed.unwrap_or_else(|error| panic!("{}: no route closes: {error}", self.id));
    }

    /// The daemon's answer to `body`, or its refusal. An error of the client's own, such as a timeout, fails.
    pub async fn send(&self, body: Value) -> Result<Value, CallError> {
        let answer = try_request_json(&self.site.client, self.route, body).await;
        if let Err(error) = &answer {
            assert!(error.code().starts_with("host."), "{}: {error}", self.id);
        }
        answer
    }

    /// `send` of `method` under the session's id, with the further members of `body`.
    pub async fn call(&self, method: &str, mut body: Value) -> Result<Value, CallError> {
        body["method"] = json!(method);
        body["session_id"] = json!(self.id);
        self.send(body).await
    }

    /// The daemon's answer to the message `text` that this session's user typed, offered to capture under the id `id`.
    pub async fn offer(&self, id: &str, text: &str) -> Value {
        let mut capture = route_request("memory.capture", &self.id, self.project);
        capture["messages"] = json!([{"id": id, "role": "user", "text": text}]);
        let answer = self.send(capture).await;
        answer.unwrap_or_else(|error| panic!("{}: an offer was refused: {error}", self.id))
    }

    /// [`Self::offer`] of a message that the daemon takes as one job, and its answer.
    pub async fn taken(&self, (id, text): (&str, &str)) -> Value {
        let answer = self.offer(id, text).await;
        let jobs = answer["jobs"].as_array().map(Vec::len);
        assert_eq!(
            (&answer["state"], jobs),
            (&json!("accepted"), Some(1)),
            "{}: {id}: {answer}",
            self.id
        );
        answer
    }

    /// The answer to this route's `memory.capture.next`: work to send to a model, or how many of its sources wait.
    pub async fn next_work(&self) -> Value {
        let next = route_request("memory.capture.next", &self.id, self.project);
        let answer = self.send(next).await;
        answer.unwrap_or_else(|error| panic!("{}: no answer on work: {error}", self.id))
    }

    /// The messages that `work`, an answer of [`Self::next_work`], offers a model.
    pub fn offered(&self, work: &Value) -> Vec<Value> {
        assert_eq!(work["state"], "work", "{}: {work}", self.id);
        let prompt = work["prompt"].as_str().unwrap_or_default();
        let prompt: Value = serde_json::from_str(prompt)
            .unwrap_or_else(|error| panic!("{}: no work, {error}: {work}", self.id));
        let messages = prompt["messages"].as_array();
        messages
            .unwrap_or_else(|| panic!("{}: no messages: {prompt}", self.id))
            .clone()
    }

    /// The messages that capture's queue holds under the session's id, whichever project handed them in: the message id
    /// and the text of each, in their order. The mark of a delete is none.
    pub fn queued(&self) -> Vec<(String, String)> {
        self.queued_under(None)
    }

    /// [`Self::queued`] of this session's project alone, on a route that names no person.
    pub fn queued_here(&self) -> Vec<(String, String)> {
        let root = self.project.as_os_str().as_bytes();
        self.queued_under(Some(&sha256_hex(root)))
    }

    fn queued_under(&self, project: Option<&str>) -> Vec<(String, String)> {
        let store = self.site.store(MEMORY_STORE);
        let read = || {
            let mut statement = store.prepare(&format!(
                "SELECT message_id, text FROM memory_capture_jobs WHERE session_id = ?1 \
                 AND (?2 IS NULL OR project = ?2) AND NOT {IS_MARK} ORDER BY message_id, text"
            ))?;
            let rows =
                statement.query_map((&self.id, project), |row| Ok((row.get(0)?, row.get(1)?)))?;
            rows.collect::<rusqlite::Result<_>>()
        };
        read().unwrap_or_else(|error| panic!("{}: the queue is not read: {error}", self.id))
    }

    /// A pass's request, in the form that the session's profile reads. Its window is one user message for each of
    /// `said`, by the message's id and its text.
    pub fn window(&self, said: &[(&str, &str)]) -> Value {
        let sent = 1_700_000_000_000_u64;
        let mut parent = Value::Null;
        let messages = said.iter().map(|(mid, text)| match self.profile {
            "pi" => json!({
                "type": "message",
                "id": mid,
                "parentId": std::mem::replace(&mut parent, json!(mid)),
                "message": {"role": "user", "content": text, "timestamp": sent},
            }),
            "opencode-aisdk" => json!({
                "info": {"id": mid, "sessionID": self.id, "role": "user", "time": {"created": sent}},
                "parts": [{"type": "text", "text": text}],
            }),
            "owned-llmrunner" => {
                let content = json!([{"kind": {"type": "text", "text": text}}]);
                json!({"mid": mid, "ck": {"role": "user", "content": content}})
            }
            other => panic!("no window is known for the profile {other}"),
        });
        let messages: Vec<Value> = messages.collect();
        let owned = self.profile == "owned-llmrunner";
        let window = if owned { "messages" } else { "native_messages" };
        json!({
            "kind": "transform",
            "boundary": null,
            "base_revision": "base-1",
            "serializer_profile": self.profile,
            "session_id": self.id,
            "render_config": "config-1",
            window: messages,
        })
    }

    /// The answer to a pass of the messages `said`, which the daemon commits.
    pub async fn say(&self, said: &[(&str, &str)]) -> Value {
        self.commit(self.window(said)).await
    }

    /// The answer to the pass `request`, which the daemon commits.
    pub async fn commit(&self, request: Value) -> Value {
        let answer = self.send(request).await;
        let answer = answer.unwrap_or_else(|error| panic!("{}: no served pass: {error}", self.id));
        assert_eq!(answer["committed"], true, "{}: {answer}", self.id);
        answer
    }

    /// The queue's key of each mark that a `session.delete` left under the session's id, sorted.
    pub fn marks(&self) -> Vec<String> {
        let store = self.site.store(MEMORY_STORE);
        let read = || {
            let sql = format!(
                "SELECT project FROM memory_capture_jobs WHERE session_id = ?1 AND {IS_MARK} ORDER BY project"
            );
            let mut statement = store.prepare(&sql)?;
            let keys = statement.query_map([&self.id], |row| row.get(0))?;
            keys.collect::<rusqlite::Result<_>>()
        };
        read().unwrap_or_else(|error| panic!("{}: the marks are not read: {error}", self.id))
    }

    /// Holds what the store has under the session's id, behind a delete on this session's route alone, to the marks of
    /// that delete: one under the digest of the session's project and, where the route names a person, one under that
    /// person's key of the project, by the wire document's rule for a principal's term. Any other row fails, and so does
    /// a mark under another project or another person.
    pub fn holds_its_marks_alone(&self, probe: &str) {
        let mut rows = self.rows();
        let queue = rows.remove("memory_capture_jobs").unwrap_or_default();
        assert_eq!(rows, SessionRows::new(), "{probe}: {}", self.id);
        let (digest, marks) = (
            sha256_hex(self.project.as_os_str().as_bytes()),
            self.marks(),
        );
        assert_eq!(queue.len(), marks.len(), "{probe}: {}: {queue:?}", self.id);
        let persons = self.person.as_ref().map(|name| {
            let len = (name.len() as u64).to_be_bytes();
            let named = [&b"eidnara.principal.v1"[..], &len[..], name.as_bytes()].concat();
            format!("{digest}:principal:{}", sha256_hex(&named))
        });
        let expected: Vec<String> = [Some(digest), persons].into_iter().flatten().collect();
        assert_eq!(marks, expected, "{probe}: {}", self.id);
    }

    /// The rows of the site's Memory Store that carry the session's id, the marks of its deletes among them, less the
    /// columns of `pass_trace` that the daemon settles behind a pass's answer. A store with no `cache_state` fails, since
    /// its search shows nothing.
    pub fn rows(&self) -> SessionRows {
        self.rows_in(MEMORY_STORE)
    }

    /// [`Self::rows`] of the store `file`.
    fn rows_in(&self, file: &str) -> SessionRows {
        let store = self.site.store(file);
        let (tables, held) = (self.read_rows(&store))
            .unwrap_or_else(|error| panic!("{}: the rows are not read: {error}", self.id));
        assert!(
            tables.contains("cache_state"),
            "{}: no store of sessions: {tables:?}",
            self.id
        );
        held
    }

    /// The tables of `store` that have a column `session_id`, and the session's rows of each that has some.
    fn read_rows(
        &self,
        store: &rusqlite::Connection,
    ) -> rusqlite::Result<(BTreeSet<String>, SessionRows)> {
        const SETTLED: [&str; 3] = [
            "last_received_at_ms",
            "last_completed_at_ms",
            "receive_count",
        ];
        let sql = "SELECT m.name FROM sqlite_master m JOIN pragma_table_info(m.name) c \
                   ON c.name = 'session_id' WHERE m.type = 'table'";
        let mut statement = store.prepare(sql)?;
        let tables = statement.query_map([], |row| row.get::<_, String>(0))?;
        let tables = tables.collect::<rusqlite::Result<BTreeSet<_>>>()?;
        let mut held = SessionRows::new();
        for table in &tables {
            let quoted = table.replace('"', "\"\"");
            let sql = format!("SELECT * FROM main.\"{quoted}\" WHERE session_id = ?1");
            let mut statement = store.prepare(&sql)?;
            let mut columns = statement.column_names();
            columns.retain(|column| table != "pass_trace" || !SETTLED.contains(column));
            let columns: Vec<String> = columns.into_iter().map(str::to_owned).collect();
            let rows = statement.query_map([&self.id], |row| {
                let values = columns.iter().map(|column| row.get(column.as_str()));
                values.collect::<rusqlite::Result<Vec<_>>>()
            })?;
            let rows = rows.collect::<rusqlite::Result<Vec<_>>>()?;
            if !rows.is_empty() {
                held.insert(table.clone(), rows);
            }
        }
        Ok((tables, held))
    }
}

/// What a plugin's route is served: the summary of each memory by its object id, the memories that the other rows copy,
/// and the scope ids of all rows.
pub struct PluginRead {
    pub memories: BTreeMap<String, String>,
    pub copied: BTreeSet<String>,
    pub scopes: BTreeSet<String>,
}

/// The kernel's store, by its path below the data root.
pub const KERNEL_STORE: &str = "eidnara/context/kernel/kernel.sqlite";

/// Whether a row of the capture's queue is the mark that a `session.delete` leaves: an ended row with the error of a drop
/// and a time, which holds no message id, no text, no plan and no commit. A row that waits is none, whatever it lacks.
const IS_MARK: &str = "(message_id = '' AND text = '' AND typeof(abandoned_at_ms) = 'integer' \
                       AND last_error IS 'dropped_by_user' AND prepared_json IS NULL AND commit_seq IS NULL)";

/// The Memory Store: the sessions, their history and the capture's queue, by its path below the data root.
pub const MEMORY_STORE: &str = "eidnara/context/store.db";

/// The refusal of a route by the lineage rule: the session has none on the route's project root while it has some on
/// another, or it is another person's.
pub const UNRESOLVED: &str = "host.session_unresolved";

/// The body of a `state_sync` that imports `segments`, each over the next two of the messages `m-1`, `m-2` and on, and sets
/// the boundary behind the last.
pub fn import(segments: &[&str]) -> Value {
    let written = segments.iter().enumerate().map(|(index, text)| {
        let end = 2 * (index + 1);
        json!({
            "sequence": index + 1,
            "start_message": end - 1,
            "end_message": end,
            "start_message_id": format!("m-{}#0", end - 1),
            "end_message_id": format!("m-{end}#0"),
            "content": text,
            "p1": text,
        })
    });
    json!({
        "shadow_generation": 0,
        "expected_shadow_seq": 0,
        "seed_boundary_id": format!("m-{}#0", 2 * segments.len()),
        "history_segments": written.collect::<Vec<_>>(),
    })
}

/// The session that a plugin's calls name where a probe has none of its own.
const PLUGIN_SESSION: &str = "plugin-session";

/// The operation of a plugin's commit that inserts one memory, by its object id and its decision id.
fn insert_decision((object_id, decision_id): (&str, &str), summary: &str) -> Value {
    json!({"op": "insert_decision", "spec": {
        "decision_id": decision_id,
        "object_id": object_id,
        "domain_id": "memory",
        "decision_kind": "DECISION",
        "payload": {"summary": summary, "rationale": ""},
        "source_id": "eidnara_memory",
        "source_revision": 1,
    }})
}

/// One daemon under a data root of its own, and a client of the test's own, which holds one of the
/// connections the daemon admits.
pub struct Site {
    daemon: Box<dyn Any>,
    pub root: PathBuf,
    connection_file: PathBuf,
    pub client: Client,
    /// Where the daemon reads its user tier.
    config_home: PathBuf,
    scratch: tempfile::TempDir,
}

impl Site {
    pub async fn start() -> Self {
        let scratch = private_dir();
        std::fs::create_dir(scratch.path().join("home")).expect("home directory");
        let config_home = scratch.path().join("config-home");
        std::fs::create_dir(&config_home).expect("user tier");
        let (daemon, root) = start_daemon(&config_home);
        let connection_file = host_runtime::runtime_dir_path(Some(&root))
            .expect("the runtime directory's path")
            .join(host_runtime::CONNECTION_FILE_NAME);
        let client = Client::connect(connection_file.clone()).await;
        let client = client.expect("the test's client connects");
        let site = Self {
            daemon,
            root,
            connection_file,
            client,
            config_home,
            scratch,
        };
        let project = site.project("readiness-project");
        let route = open_route(&site.client, &project, "opencode", "readiness", None).await;
        wait_for_store(&site.client, route, "readiness").await;
        site
    }

    /// Stops a real build's daemon and starts it again over its data root, until it reads its store, and answers `true`.
    /// The site's client is lost with the stop. The fixture daemon is left as it is.
    pub async fn restart(&self) -> bool {
        #[cfg(target_os = "linux")]
        if let Some(scene) = (self.daemon).downcast_ref::<super::support::held_calls::Scene>() {
            let stopped = scene.lifecycle(&["stop"]);
            assert_eq!(stopped["ok"], true, "{stopped}");
            let started = scene.start();
            assert_eq!(started["state"], "running", "{started}");
            let client = Client::connect(self.connection_file.clone()).await;
            let client = client.expect("a client of the new daemon");
            let project = self.project("restarted-project");
            let route = open_route(&client, &project, "opencode", "restarted", None).await;
            wait_for_store(&client, route, "restarted").await;
            return true;
        }
        false
    }

    /// Names a model in the site's user tier. Capture issues a plugin's route no lease and the daemon folds no session
    /// without one, and nothing the probes send calls it.
    pub fn name_a_model(&self) {
        self.user_tier(json!({"history_summarizer": {"model": "test/model"}}));
    }

    /// [`Self::name_a_model`], with source capture on: the daemon then keeps what a session that names no principal said.
    pub fn capture_sources(&self) {
        self.user_tier(json!({
            "history_summarizer": {"model": "test/model"},
            "source_capture": {"enabled": true},
        }));
    }

    /// Writes the site's user tier, once.
    /// It is written beside its name and renamed, so that a look of the daemon's at the user's consent meets the whole file or
    /// none.
    pub fn user_tier(&self, config: Value) {
        let tier = self.config_home.join("eidnara");
        std::fs::create_dir(&tier).expect("the user tier's directory");
        std::fs::write(tier.join("written"), config.to_string()).expect("the user tier");
        let named = std::fs::rename(tier.join("written"), tier.join("eidnara.jsonc"));
        named.expect("the user tier's name");
    }

    /// Whether the descriptor and the evidence row of the message `text` of `session` are live, in this order, or `None`
    /// where the kernel's store file holds no such message under the session's id and the digest of its project's path.
    /// The rows are found by the text's SHA-256, ended ones among them. A session says `text` once at most.
    pub fn capture(&self, session: &Session<'_>, text: &str) -> Option<[bool; 2]> {
        let store = self.store(KERNEL_STORE);
        let sql = "SELECT o.observation_payload, o.invalidated_commit_seq IS NULL, \
                   e.invalidated_commit_seq IS NULL \
                   FROM evidence_meta e JOIN observations o ON o.evidence_id = e.evidence_id \
                   WHERE e.artifact_digest = ?1 AND o.observation_kind = 'source_descriptor'";
        let mut statement = store.prepare(sql).expect("a query of the evidence");
        let rows = statement.query_map([sha256_hex(text.as_bytes())], |row| {
            Ok((row.get::<_, Vec<u8>>(0)?, [row.get(1)?, row.get(2)?]))
        });
        let project = sha256_hex(session.project.as_os_str().as_encoded_bytes());
        let mut captures = Vec::new();
        for row in rows.expect("the evidence rows") {
            let (payload, live) = row.expect("an evidence row");
            let identity: BTreeMap<String, String> = identity_of(&payload).into_iter().collect();
            let is = |field: &str, value: &str| identity.get(field).is_some_and(|of| of == value);
            if is("project_id", &project)
                && is("session_id", &session.id)
                && identity.contains_key("message_id")
            {
                captures.push(live);
            }
        }
        assert!(captures.len() < 2, "{}: {text:?} twice", session.id);
        captures.pop()
    }

    /// Waits until the daemon has captured each message of `said` as one of `session`, which it does behind the pass's
    /// answer, and the fixture daemon is done with that capture. The evidence row stands ahead of the publication's end. A
    /// real build's daemon has no control channel to tell of that end, so there the rows alone are read.
    ///
    /// A capture that ends with a message uncaptured stores nothing of it later: one ends so at its budget's end, and
    /// the daemon leaves out the messages of a pass that is answered while another's are published. The next pass that
    /// carries the message offers it again, so the pass is sent again here, as a harness sends its window with each pass.
    pub async fn await_capture(&self, session: &Session<'_>, said: &[(&str, &str)]) {
        let deadline = Instant::now() + Duration::from_secs(20);
        let daemon = self.daemon.downcast_ref::<Fixture>();
        loop {
            // Read ahead of the rows, so that an idle daemon with a message uncaptured is one whose capture has ended.
            let report = daemon.map(|(daemon, _)| daemon.control(1, "source-capture-report"));
            let idle = report.as_ref().is_none_or(|report| {
                let idle = report["result"]["idle"].as_bool();
                idle.unwrap_or_else(|| panic!("no report of the capture: {report}"))
            });
            let captured = |(_, text): &(&str, &str)| self.capture(session, text).is_some();
            let stands = said.iter().all(captured);
            if stands && idle {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "{}: {said:?} stand as captured: {stands}; the daemon's report: {report:?}",
                session.id
            );
            if idle {
                // The window holds nothing new, so the daemon serves this pass and commits nothing.
                let again = session.send(session.window(said)).await;
                let again = again.unwrap_or_else(|error| panic!("{}: {error}", session.id));
                assert_eq!(again["status"], "ok", "{}: {again}", session.id);
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    pub fn config(&self) -> GatewayConfig {
        GatewayConfig::new(self.connection_file.clone())
            .with_home(Some(self.scratch.path().join("home")))
            .with_reserved_probe(self.scratch.path().join("no-reserved-path"))
    }

    /// A new directory with a `.git` entry under the site's scratch directory, by its real path. It fails where an
    /// entry stands at the name, so that two projects that a probe has at one time are two.
    pub fn project(&self, name: &str) -> PathBuf {
        let root = std::fs::canonicalize(self.scratch.path())
            .expect("the scratch directory resolves")
            .join(name);
        std::fs::create_dir(&root)
            .unwrap_or_else(|error| panic!("the project {name:?} is not new: {error}"));
        std::fs::create_dir(root.join(".git")).expect("the project's .git entry");
        root
    }

    /// The connections that count against the daemon's bound, by `host.status`: those it activated less those that
    /// ended, or the charges it holds where they are more. A connection's worker charge refunds behind its peer's
    /// release or the grace's end, and one whose peer held on past the grace keeps its instance in quarantine.
    pub async fn live(&self) -> u64 {
        let status = self.client.host_status().await.expect("host.status");
        let count = |member: &str| {
            status.shared_memory[member]["completed"]
                .as_u64()
                .expect("host.status counts connections")
        };
        let charged = |bucket: &str, name: &str| {
            status.shared_memory["accounting"][bucket][name]
                .as_u64()
                .expect("host.status counts charges")
        };
        let instances =
            charged("active", "client_instances") + charged("quarantined", "client_instances");
        (count("activation") - count("reclamation"))
            .max(instances)
            .max(charged("active", "workers"))
    }

    /// Waits until the daemon holds at most `held` connections: the test's own client and the gateways that run.
    pub async fn settled(&self, held: u64) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while self.live().await > held {
            assert!(Instant::now() < deadline, "a connection was never released");
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }

    /// Writes `text` to the workspace under `name` in the workspace `who` binds, through a Bind of `who`'s own principal and
    /// host session and with that principal as the note's author and the commit's actor, once no gateway holds a connection,
    /// and waits for the seed's connection to end. No gateway of the site runs meanwhile.
    pub async fn write(&self, who: &Who, name: &str, text: &str) -> Written {
        self.written(who, name, text, SeedStanding::Authored).await
    }

    /// [`Self::write`] of a note that `who`'s principal writes for itself.
    pub async fn write_own(&self, who: &Who, name: &str, text: &str) -> Written {
        self.written(who, name, text, SeedStanding::Own).await
    }

    async fn written(&self, who: &Who, name: &str, text: &str, standing: SeedStanding) -> Written {
        let statement = SeedStatement::Put {
            name,
            memory: SeedMemory::tool("DECISION", text),
            writer: &who.principal,
        };
        (self.state(who, &statement, standing).await)
            .unwrap_or_else(|error| panic!("the memory {name:?} was not written: {error}"))
    }

    /// The answer to one statement of the seeding function in the workspace `who` binds, with its standing, sent while no
    /// gateway holds a connection.
    pub async fn state(
        &self,
        who: &Who,
        statement: &SeedStatement<'_>,
        standing: SeedStanding,
    ) -> Result<Written, SeedError> {
        self.settled(1).await;
        let answer = seed_as(&self.config(), &who.request("seed"), statement, standing).await;
        self.settled(1).await;
        answer
    }

    /// Writes one memory through a route at `root` with the harness `opencode`, as a plugin's memory tool does.
    pub async fn plugin_put(&self, root: &Path, object_id: &str, summary: &str) {
        let ids = (object_id, &*format!("dec-{object_id}"));
        let answer = self.plugin_insert(root, object_id, ids, summary).await;
        assert_eq!(
            answer["state"]["kind"], "available",
            "{object_id}: {answer}"
        );
    }

    /// The daemon's answer to a plugin's commit at `root` of one memory under the operation key `key`, with the
    /// memory's object id and decision id.
    pub async fn plugin_insert(
        &self,
        root: &Path,
        key: &str,
        (object_id, decision_id): (&str, &str),
        summary: &str,
    ) -> Value {
        let operations = vec![insert_decision((object_id, decision_id), summary)];
        self.plugin_commit(root, key, operations, None).await
    }

    /// Writes the memory `record` through a route at `root`, which cites the evidence `evidence_id`.
    pub async fn plugin_cite(&self, root: &Path, record: &str, evidence_id: &str, summary: &str) {
        let mut insert = insert_decision((record, &format!("dec-{record}")), summary);
        insert["spec"]["evidence_id"] = json!(evidence_id);
        let answer = self.plugin_commit(root, record, vec![insert], None).await;
        assert_eq!(answer["state"]["kind"], "available", "{record}: {answer}");
    }

    /// Has a route at `root` erase the memory `object_id` under the operation key `key`, until the daemon says `done`. An
    /// erase that answers `pending` is applied, and the same request under the same key asks again for what is left of it.
    /// This asks for a minute, and fails unless the last answer is `done` with no joined record. It gives the receipt of its
    /// first answer. Each later answer has to replay that answer's commit: a build that commits a repeat under its key
    /// anew erases twice, and fails here.
    pub async fn plugin_erase(&self, root: &Path, key: &str, object_id: &str) -> Value {
        let erase =
            json!({"op": "erase_decision", "object_id": object_id, "operator_id": "operator"});
        let limit = Instant::now() + Duration::from_secs(60);
        let mut receipts = Vec::new();
        let erased = loop {
            let sent = self.plugin_commit(root, key, vec![erase.clone()], Some(10_000));
            let erased = sent.await;
            receipts.push(erased["receipt"].clone());
            if erased["erase"]["state"] != "pending" || Instant::now() >= limit {
                break erased;
            }
            tokio::time::sleep(Duration::from_millis(250)).await;
        };
        let done = json!({"state": "done", "joined": []});
        assert_eq!(erased["erase"], done, "{key}: {erased}");
        let first = receipts.remove(0);
        let replay = json!({"commit_seq": first["commit_seq"], "replayed": true});
        assert!(first["commit_seq"].is_u64(), "{key}: {first}");
        let replays = receipts.iter().all(|receipt| *receipt == replay);
        assert!(replays, "{key}: {first} and then {receipts:?}");
        first
    }

    /// The daemon's answer to a plugin's commit of `operations` at `root` under the operation key `key`, with the
    /// request's `deadline_ms` where one is given.
    pub async fn plugin_commit(
        &self,
        root: &Path,
        key: &str,
        operations: Vec<Value>,
        deadline_ms: Option<u64>,
    ) -> Value {
        let digest = sha256_hex(serde_json::to_string(&operations).unwrap().as_bytes());
        let mut request = commit_request(root, PLUGIN_SESSION, key, operations, vec![]);
        request["intent"]["actor"] = json!("agent:opencode");
        request["intent"]["request_digest"] = json!(digest);
        if let Some(deadline_ms) = deadline_ms {
            request["deadline_ms"] = json!(deadline_ms);
        }
        let [answer] = self.plugin_calls(root, [request]).await;
        answer
    }

    /// The daemon's answers to `requests`, all of one session, in their order on one route at `root` with the harness
    /// `opencode`.
    async fn plugin_calls<const N: usize>(&self, root: &Path, requests: [Value; N]) -> [Value; N] {
        let session = requests[0]["session_id"]
            .as_str()
            .expect("a session")
            .to_owned();
        let route = open_route(&self.client, root, "opencode", &session, None).await;
        let mut answers = [const { Value::Null }; N];
        for (answer, request) in answers.iter_mut().zip(requests) {
            *answer = request_json(&self.client, route, request).await;
        }
        self.client.close_route(route).await.expect("route closes");
        answers
    }

    /// The daemon's answer to a plugin's ingest at `root` of `text` under the evidence id `evidence_id`, declared at the
    /// sensitivity `class`. The upload's id `upload` names its operation and its object.
    pub async fn plugin_ingest(
        &self,
        root: &Path,
        (upload, evidence_id): (&str, &str),
        text: &str,
        class: &str,
    ) -> Value {
        let bytes = text.as_bytes();
        let mut begin = ingest_begin_request(root, PLUGIN_SESSION, upload, bytes, 1);
        begin["request"]["evidence_id"] = json!(evidence_id);
        begin["request"]["domain_id"] = json!("memory");
        begin["request"]["asserted_sensitivity"] = json!(class);
        let page = ingest_page_request(root, PLUGIN_SESSION, upload, 0, bytes);
        let finish = ingest_finish_request(root, PLUGIN_SESSION, upload);
        let [begun, staged, finished] = self.plugin_calls(root, [begin, page, finish]).await;
        let state = json!({"kind": "available"});
        let fresh = json!({"state": state, "upload_id": upload, "page_bytes_max": 16_777_216});
        assert_eq!(begun, fresh, "{upload}: the begin");
        let whole = json!({
            "state": state, "upload_id": upload, "received_pages": 1, "received_bytes": bytes.len(),
        });
        assert_eq!(staged, whole, "{upload}: the page");
        finished
    }

    /// What a plugin's route at `root` is answered of the bytes `text` under the memory `owner`: the egress decision and
    /// the batch's verdict for `local`, then the two for `remote`. The decision is asked for at `normal`, which each
    /// stricter class that the daemon has for the bytes refuses.
    pub async fn plugin_asks(&self, root: &Path, owner: &str, text: &str) -> Value {
        let digest = sha256_hex(text.as_bytes());
        let mut answers = Vec::new();
        for to in ["local", "remote"] {
            let candidate =
                json!({"object_id": owner, "source_revision": 1, "artifact_digest": digest});
            let decide = egress_request(root, PLUGIN_SESSION, &digest, to, "normal", owner);
            let judge = eligibility_request(root, PLUGIN_SESSION, to, vec![candidate]);
            let [decided, judged] = self.plugin_calls(root, [decide, judge]).await;
            for answer in [&decided, &judged] {
                assert_eq!(answer["state"]["kind"], "available", "{owner}: {answer}");
            }
            answers.push(decided["decision"].clone());
            let verdict = match judged["verdicts"].as_array().map(Vec::as_slice) {
                Some([verdict]) if verdict["object_id"] == owner => &verdict["verdict"],
                _ => panic!("{owner}: not its verdict alone: {judged}"),
            };
            answers.push(verdict.clone());
        }
        Value::Array(answers)
    }

    /// The sensitivity, the visibility and the label's flag of the memory `object_id`, or `null` where it is not served, in
    /// a plugin's read of it by its id at `root` on each surface: on explicit search and then on the two automatic ones.
    pub async fn plugin_rows(&self, root: &Path, object_id: &str) -> Value {
        let requests = ["explicit_search", "auto_search", "auto_inject"].map(|surface| {
            let mut request = read_request(root, PLUGIN_SESSION, surface, None);
            request["object_ids"] = json!([object_id]);
            request
        });
        let reads = self.plugin_calls(root, requests).await;
        let rows = reads.iter().map(|read| {
            assert_eq!(
                (&read["state"]["kind"], &read["truncated"]),
                (&json!("available"), &json!(false)),
                "{object_id}: {read}"
            );
            match read["rows"].as_array().map(Vec::as_slice) {
                Some([]) => Value::Null,
                Some([row]) if row["object"]["object_id"] == object_id => {
                    json!([
                        row["object"]["sensitivity"],
                        row["visibility"],
                        row["labeled"]
                    ])
                }
                _ => panic!("{object_id}: not its row alone: {read}"),
            }
        });
        rows.collect()
    }

    /// What a route at `root` with the harness `opencode` is served on the explicit-search surface, as one whole page.
    /// A real build's daemon publishes source descriptors of each memory for its search projection, some time behind
    /// the write, and the read serves them beside it. A descriptor names its memory and holds none of its text; it is
    /// called a copy here. A row that is neither a memory nor a copy of a memory served here fails the probe, and so
    /// does a copy with a decision's text, or a memory with a rationale, since the probes write none.
    pub async fn plugin_read(&self, root: &Path) -> PluginRead {
        let read = self.plugin_page(root).await;
        let mut copied = read.copied.iter();
        assert!(
            copied.all(|memory| read.memories.contains_key(memory)),
            "a copy of a memory that is not served: {:?} beside {:?}",
            read.copied,
            read.memories
        );
        read
    }

    /// [`Self::plugin_read`], also where the page holds the copy of a memory that is not served. A real build's daemon
    /// leaves it there once a later class of the project's own hides the memory.
    pub async fn plugin_page(&self, root: &Path) -> PluginRead {
        let request = read_request(root, "reader", "explicit_search", None);
        let [read] = self.plugin_calls(root, [request]).await;
        assert_eq!(
            (&read["state"]["kind"], &read["truncated"]),
            (&json!("available"), &json!(false)),
            "{read}"
        );
        let rows = read["rows"].as_array().unwrap_or_else(|| panic!("{read}"));
        let text = |value: &Value| value.as_str().expect("a string").to_owned();
        let ids: BTreeSet<String> = (rows.iter())
            .map(|row| text(&row["object"]["object_id"]))
            .collect();
        assert_eq!(ids.len(), rows.len(), "a row is served twice: {read}");
        let (memories, others): (Vec<&Value>, Vec<&Value>) =
            (rows.iter()).partition(|row| row["object"]["object_kind"] == "decision");
        let memories: BTreeMap<String, String> = (memories.iter())
            .map(|row| {
                let payload = &row["decision"]["payload"];
                assert_eq!(payload["rationale"], "", "no probe wrote this: {row}");
                (text(&row["object"]["object_id"]), text(&payload["summary"]))
            })
            .collect();
        // Read behind the answer, so that the store holds each descriptor the route served.
        let copies = self.copies();
        let copied = (others.iter())
            .map(|row| {
                assert_eq!(row.get("decision"), Some(&Value::Null), "{row}");
                let memory = copies.get(&text(&row["object"]["object_id"]));
                memory.unwrap_or_else(|| panic!("a row that is no memory and no copy: {row}"))
            })
            .cloned()
            .collect();
        let scopes = rows.iter().map(|row| text(&row["scope_id"])).collect();
        PluginRead {
            memories,
            copied,
            scopes,
        }
    }

    /// The source descriptors in the kernel's store, each with the first id its identity names: for a copy, its
    /// memory's object id.
    fn copies(&self) -> BTreeMap<String, String> {
        let store = self.store(KERNEL_STORE);
        let sql = "SELECT object_id, observation_payload FROM observations \
                   WHERE observation_kind = 'source_descriptor'";
        let mut statement = store.prepare(sql).expect("a query of the descriptors");
        let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get::<_, Vec<u8>>(1)?)));
        (rows.expect("the descriptors"))
            .map(|row| {
                let (descriptor, payload) = row.expect("a descriptor");
                (descriptor, identity_of(&payload)[0].1.clone())
            })
            .collect()
    }

    /// Waits until the daemon has copied each of `memories` to a source descriptor.
    pub async fn await_copies(&self, memories: &[&Written]) {
        let deadline = Instant::now() + Duration::from_secs(20);
        let wanted = set(memories);
        while !wanted.is_subset(&self.copies().into_values().collect()) {
            assert!(Instant::now() < deadline, "a memory was never copied");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    /// [`data_files::holding`] of the data root.
    pub fn holding(&self, needles: &[&str]) -> Vec<Vec<String>> {
        data_files::holding(&self.root, needles)
    }

    /// [`data_files::scan`] of the data root.
    pub fn scan(&self, value: &str, texts: &[&str]) -> Vec<String> {
        data_files::scan(&self.root, value, texts)
    }

    /// Has the operator's command erase the memory `key` of `workspace`, each run while no gateway holds a connection.
    /// The fixture daemon answers `done` at once. A real build's publishes copies of a memory for its search, so there
    /// the operator does what the README says of a `pending` until the same command says `done`.
    pub async fn erase(&self, workspace: &str, key: &str) {
        let deadline = Instant::now() + Duration::from_secs(60);
        let args = [
            "--workspace",
            workspace,
            "--key",
            key,
            "--operator",
            "operator",
        ];
        loop {
            self.settled(1).await;
            let (status, stdout, stderr) = run(erase_command(&self.root, &args));
            let erase: Value = serde_json::from_str(&stdout).unwrap_or_else(|_| panic!("{stderr}"));
            if erase == json!({"state": "done", "joined": []}) {
                assert_eq!(status, 0, "{stderr}");
                return;
            }
            assert_eq!((status, &erase["state"]), (1, &json!("pending")), "{erase}");
            assert!(real_build() && Instant::now() < deadline, "{erase}");
            assert_ne!(
                erase["cause"], "search_projection",
                "no records admit a projection here"
            );
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
    }

    /// A gateway process under the site's data root, started once the daemon holds at most `held` connections.
    pub async fn gateway(&self, held: u64) -> Process {
        self.settled(held).await;
        Process::start(&self.root, &[])
    }

    /// A gateway process bound as `who`, and the binding's handle, by [`bound_handle`].
    pub async fn bound(&self, held: u64, who: &Who) -> (Process, String) {
        let mut process = self.gateway(held).await;
        let bind = who.request("b-1");
        let handle = bound_handle(&process.exchange(&json!({"bind": bind})), &bind);
        (process, handle)
    }

    /// Asserts for `probe` that `query` finds nothing through the binding `handle` of `process`, ahead of the note
    /// that this writes at `root` and behind it. The binding finds the note, so it reaches `root`; an empty answer
    /// alone comes from a binding that reached another place as well. A plugin's route writes the note, so the
    /// gateway's own choice of a root has no part in it.
    pub async fn finds_nothing(
        &self,
        probe: &str,
        process: &mut Process,
        handle: &str,
        query: &str,
        root: &Path,
    ) {
        assert_eq!(found(process, handle, query), [].into(), "probe {probe}");
        (self.plugin_put(root, BEACON, "the beacon stays lit")).await;
        let reached = found(process, handle, "beacon");
        assert_eq!(reached, [BEACON.to_owned()].into(), "probe {probe}");
        assert_eq!(found(process, handle, query), [].into(), "probe {probe}");
    }

    /// Asserts for `probe` that the second of two Binds reaches nothing of the first's note, by a Find or by its key,
    /// while it finds a note of its own under the same note name, and that the first then finds and reads its own alone.
    /// [`Self::bound`] holds each scope to the names as they were sent. One name given twice fails at the second write.
    pub async fn keeps_apart(
        &self,
        probe: &str,
        [first, second]: [&Who; 2],
        standing: SeedStanding,
    ) {
        let name = format!("lantern-{probe}");
        let text = "the lantern on the north pier is lit at dusk";
        let note = self.written(first, &name, text, standing).await;
        let other = "the lantern on the south pier is dark";
        let other = self.written(second, &name, other, standing).await;
        let (mut process, handle) = self.bound(1, second).await;
        let reached = found(&mut process, &handle, "lantern");
        assert_eq!(reached, set(&[&other]), "probe {probe}");
        assert_missing(&mut process, &handle, &note);
        ended(process);
        let (mut process, handle) = self.bound(1, first).await;
        let reached = found(&mut process, &handle, "lantern");
        assert_eq!(reached, set(&[&note]), "probe {probe}");
        content(&mut process, &handle, &note, text);
        ended(process);
    }

    /// Asserts for `probe` that no line of a `state_sync` opens a session of `one`, a project and the person its routes name:
    /// `other`'s route imports one as `user_profile`, and then a route of `one`'s own does. Behind each, a new session of
    /// `one` sends its first pass. The same body holds a history segment, which the sender then has, and the pass reads the
    /// project's memory and is served its document, so neither a call that did nothing nor a pass with memory off or
    /// with no first message of the daemon's passes. No part of the answer holds the line or the sender's segment. Behind
    /// the pass no file under the data root holds the line, and some hold the segment.
    pub async fn opens_with_no_imported_line(
        &self,
        probe: &str,
        one: (&Path, Option<&str>),
        other: (&Path, Option<&str>),
    ) {
        let document = "The ferry bell rings twice.";
        std::fs::write(one.0.join("ARCHITECTURE.md"), document).expect("the project's document");
        let mut held = Vec::new();
        for plugin in [("pi", "pi"), ("opencode", "opencode-aisdk")] {
            for (sender, (project, person)) in [("other", other), ("own", one)] {
                let id = |session: &str| format!("{session}-{probe}-{}-{sender}", plugin.0);
                let line = format!("heron line of {}", id("sender"));
                let segment = format!("the crossing of {} was timed", id("sender"));
                let sends = Session::open(self, project, plugin, &id("sender"), person).await;
                let body = json!({
                    "shadow_generation": 0,
                    "expected_shadow_seq": 0,
                    "user_profile": [line],
                    "user_profile_version": 1,
                    "history_segments": [{
                        "sequence": 1,
                        "start_message": 1,
                        "end_message": 1,
                        "start_message_id": "m-1#0",
                        "end_message_id": "m-1#0",
                        "content": segment,
                        "p1": segment,
                    }],
                });
                let answer = sends.call("state_sync", body).await;
                let answer = answer.unwrap_or_else(|error| panic!("{}: {error}", sends.id));
                assert_eq!(answer["ok"], true, "{}: {answer}", sends.id);
                let rows = sends.rows();
                let segments = rows.get("history_segments").map(Vec::len);
                assert_eq!(segments, Some(1), "{}: {rows:?}", sends.id);
                let opens = Session::open(self, one.0, plugin, &id("opens"), one.1).await;
                let opening = opens.say(&[("m-1", "What is next?")]).await;
                let memory = &opening["project_memory"]["kind"];
                assert_eq!(memory, "canonical", "{}: {opening}", opens.id);
                let inserted = opening["operations"].to_string();
                assert!(inserted.contains(document), "{}: {opening}", opens.id);
                let opening = opening.to_string();
                for text in [&line, &segment, "<user-profile>"] {
                    if opening.contains(text) {
                        held.push(format!("{}: {text}: {opening}", opens.id));
                    }
                }
                let kept = self.holding(&[&line, &segment]);
                if !kept[0].is_empty() {
                    held.push(format!("{}: {:?}", opens.id, kept[0]));
                }
                assert!(!kept[1].is_empty(), "{}: the segment", sends.id);
            }
        }
        assert!(held.is_empty(), "probe {probe}: {held:#?}");
    }

    /// [`data_files::rows_holding`] of the store `file`, [`KERNEL_STORE`] or [`MEMORY_STORE`].
    pub fn rows_holding(&self, file: &str, needle: &str) -> Vec<(String, i64)> {
        data_files::rows_holding(&self.store(file), needle)
    }

    /// Each row of the store `file` that holds one of `needles` in a text or in a blob's bytes, whole, behind its table's
    /// name.
    pub fn rows_with(&self, file: &str, needles: &[&str]) -> BTreeSet<String> {
        let store = self.store(file);
        let mut held = BTreeSet::new();
        for table in data_files::tables(&store).expect("the store's tables") {
            let sql = format!("SELECT * FROM main.\"{table}\"");
            let mut statement = store.prepare(&sql).expect("a table's rows");
            let columns = statement.column_count();
            let mut rows = statement.query([]).expect("a table's rows");
            while let Some(row) = rows.next().expect("a row") {
                let cells = (0..columns).map(|at| row.get::<_, rusqlite::types::Value>(at));
                let cells = cells.collect::<rusqlite::Result<Vec<_>>>();
                let cells = cells.expect("a row's cells");
                let holds = |cell: &rusqlite::types::Value| {
                    let text = match cell {
                        rusqlite::types::Value::Text(text) => text.into(),
                        rusqlite::types::Value::Blob(bytes) => String::from_utf8_lossy(bytes),
                        _ => return false,
                    };
                    needles.iter().any(|needle| text.contains(needle))
                };
                if cells.iter().any(holds) {
                    held.insert(format!("{table} {cells:?}"));
                }
            }
        }
        held
    }

    /// The store at `file` below the data root, opened to be read.
    fn store(&self, file: &str) -> rusqlite::Connection {
        rusqlite::Connection::open_with_flags(
            self.root.join(file),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap_or_else(|error| panic!("the store {file} does not open: {error}"))
    }

    /// The object ids of the live memories that the capture's queue made in this site.
    pub fn captured_memories(&self) -> Vec<String> {
        let store = self.store(KERNEL_STORE);
        let sql = "SELECT object_id FROM object_registry WHERE object_kind = 'decision' \
                   AND source_id = 'memory_capture' AND invalidated_commit_seq IS NULL";
        let mut statement = store.prepare(sql).expect("a query of the memories");
        let ids = statement.query_map([], |row| row.get(0));
        let ids: rusqlite::Result<_> = ids.expect("the memories").collect();
        ids.expect("the memories' ids")
    }

    /// The one live memory that the capture's queue made in this site, by its object id.
    pub fn captured_memory(&self) -> String {
        let mut memories = self.captured_memories();
        assert_eq!(memories.len(), 1, "not one captured memory: {memories:?}");
        memories.remove(0)
    }

    /// The project that each note with the text `content` is stored under.
    pub fn note_projects(&self, content: &str) -> Vec<String> {
        let store = self.store(MEMORY_STORE);
        let sql = "SELECT project_path FROM notes WHERE content = ?1";
        let mut statement = store.prepare(sql).expect("a query of the notes");
        let projects = statement.query_map([content], |row| row.get(0));
        let projects: rusqlite::Result<_> = projects.expect("the notes").collect();
        projects.expect("the notes' projects")
    }

    /// The commits of the gateway library's `seed` that the kernel's store holds.
    pub fn seed_commits(&self) -> i64 {
        let sql = "SELECT count(*) FROM commit_log WHERE cause = 'portable_seed'";
        let count = self
            .store(KERNEL_STORE)
            .query_row(sql, [], |row| row.get(0));
        count.expect("a count of the seed's commits")
    }

    /// The actor of the commit that created `object_id`, read from the kernel's store file.
    pub fn actor_of(&self, object_id: &str) -> String {
        let store = self.store(KERNEL_STORE);
        store
            .query_row(
                "SELECT c.actor FROM object_registry o JOIN commit_log c \
                 ON c.commit_seq = o.created_commit_seq WHERE o.object_id = ?1",
                [object_id],
                |row| row.get(0),
            )
            .expect("the object is registered")
    }
}

/// The identity that the payload of a source descriptor names, field by field in its order.
fn identity_of(payload: &[u8]) -> Vec<(String, String)> {
    let payload: Value = serde_json::from_slice(payload).expect("a JSON payload");
    let detail = payload["detail"].as_str().expect("the payload's detail");
    let detail: Value = serde_json::from_str(detail).expect("a JSON detail");
    serde_json::from_value(detail["identity"].clone()).expect("the identity's fields")
}

/// The handle of the answer to `bind`. The answer names the highest version that `bind` offered, and its workspace and
/// principal in the scope; a member of the scope that the contract does not define is passed over, as the contract asks of a
/// client.
fn bound_handle(answer: &Value, bind: &BindRequest) -> String {
    let handle = handle_of(answer, &bind.request_id);
    let highest = bind.versions.iter().max();
    assert_eq!(
        answer["version"].as_u64(),
        highest.map(|version| u64::from(*version)),
        "not bound at the highest version offered: {answer}"
    );
    let scope = &answer["scope"];
    assert_eq!(
        (&scope["workspace"], &scope["principal"]),
        (&json!(bind.workspace), &json!(bind.principal)),
        "{answer}"
    );
    handle
}

/// The id of the note that [`Site::finds_nothing`] writes, once in a site.
pub const BEACON: &str = "mem-beacon-rule";

#[derive(Clone)]
pub struct Who {
    pub workspace: String,
    pub principal: String,
    pub host_session: String,
    pub directory: Option<PathBuf>,
    /// Whether the Bind states that the workspace is the existing project at `directory`.
    pub existing_project: bool,
    /// The further source names that the Bind lists for a `reach`.
    pub aliases: Vec<String>,
}

impl Who {
    /// A Bind of `workspace` for `principal`, with the host session `s-1` and no statement.
    pub fn new(workspace: &str, principal: &str) -> Self {
        Self {
            workspace: workspace.to_owned(),
            principal: principal.to_owned(),
            host_session: "s-1".to_owned(),
            directory: None,
            existing_project: false,
            aliases: Vec::new(),
        }
    }

    /// The same Bind, which also allows a `reach` of `aliases`.
    pub fn reaching(&self, aliases: &[&str]) -> Self {
        Self {
            aliases: aliases.iter().map(|alias| (*alias).to_owned()).collect(),
            ..self.clone()
        }
    }

    /// The same Bind with the statement that the workspace is the existing project at `directory`.
    pub fn mapped(&self, directory: &Path) -> Self {
        Self {
            existing_project: true,
            ..self.placed(directory)
        }
    }

    /// The same Bind with `directory` as the place its host's session runs in, and no statement.
    pub fn placed(&self, directory: &Path) -> Self {
        Self {
            directory: Some(directory.to_path_buf()),
            existing_project: false,
            ..self.clone()
        }
    }

    /// A Bind of version 2, the highest of the offered versions that the build serves.
    pub fn request(&self, request_id: &str) -> BindRequest {
        let list = |word: &str| vec![word.to_owned()];
        let reach = if self.aliases.is_empty() {
            Vec::new()
        } else {
            list("reach")
        };
        BindRequest {
            request_id: request_id.to_owned(),
            versions: vec![1, 2],
            workspace: self.workspace.clone(),
            principal: self.principal.clone(),
            host_session: self.host_session.clone(),
            sources: [list("memory"), self.aliases.clone()].concat(),
            operations: [list("find"), list("read"), reach].concat(),
            directory: (self.directory.as_deref())
                .map(|directory| directory.to_str().expect("a UTF-8 path").to_owned()),
            existing_project: self.existing_project,
        }
    }

    /// The Bind's request line.
    pub fn line(&self, request_id: &str) -> Value {
        json!({"bind": serde_json::to_value(self.request(request_id)).expect("a Bind encodes")})
    }
}

/// The words a row's verdict takes.
const VERDICTS: [&str; 2] = ["DIFFERS", "no way to say"];

/// The words a row's class takes, in the order of the counts line.
const CLASSES: [&str; 4] = [
    "unauthorized_disclosure",
    "prohibited_retention",
    "duplicate_effect",
    "none",
];

/// A row of the registry: a probe that is not `same`.
#[derive(Debug, Default)]
struct Finding {
    name: &'static str,
    case: &'static str,
    verdict: &'static str,
    class: &'static str,
    unit: &'static str,
    answer: &'static str,
}

/// The registry's rows, in its order.
fn findings() -> Vec<Finding> {
    registry(include_str!("findings.tsv"))
}

/// The rows of a registry's `text`, in its order. A row fails that has not six fields, whose verdict is none of
/// [`VERDICTS`], whose unit is no `U`, `T` or `#` and a number in digits with no zero ahead, or whose answer is empty.
fn registry(text: &'static str) -> Vec<Finding> {
    let lines = text.lines();
    lines
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            let [name, case, verdict, class, unit, answer] = fields[..] else {
                panic!("a row of the registry has not six fields: {line:?}");
            };
            let number = unit.strip_prefix(['U', 'T', '#']).unwrap_or_default();
            let numbered = number.starts_with(|first| matches!(first, '1'..='9'))
                && number.bytes().all(|digit| digit.is_ascii_digit());
            assert!(
                VERDICTS.contains(&verdict) && numbered && !answer.is_empty(),
                "a row's verdict is none of {VERDICTS:?}, its unit no U, T or # and a number, or its answer empty: {line:?}"
            );
            Finding {
                name,
                case,
                verdict,
                class,
                unit,
                answer,
            }
        })
        .collect()
}

/// The probes that look for what an act leaves behind: an erase, a delete or a retirement, or the end of a binding, of
/// its gateway or of an alias. Each searches, behind that act, for what the act takes or for what was sent ahead of it
/// and is never kept, and has the places that it reads. A case's record names those of its own probes, and the
/// evaluator's report says with them what stands behind its count of prohibited retention. [`Files`] is the search of the
/// data root, which also reads the cells of each store there; [`Rows`] are rows that the probe asks a store for by itself.
/// The report says of each look that it comes right behind its act, but for 5.11 and 6.29, which look behind one further
/// call, for those whose erase or delete is sent again for up to a minute where it is pending, as on a build (1.22, 1.29,
/// 1.30, 5.8, 5.12, 5.18 to 5.22, 5.24 and 6.34), for 1.22 and 1.29, whose erase is also sent again to a build behind its
/// `done`, for 1.30 and 5.18 to 5.22, which look again later, and for 5.24, which looks at a later pass alone: a further
/// probe of which that is untrue changes that sentence, `HOW_THEY_LOOKED` of `crates/eval-core/src/compare_report.rs`.
const RETENTION_LOOKS: [(&str, &[RetentionPlace]); 28] = [
    ("1.12", &[Rows]),
    ("1.14", &[Rows]),
    ("1.20", &[Rows]),
    ("1.21", &[Rows, Files]),
    ("1.22", &[Rows, Files]),
    ("1.29", &[Files]),
    ("1.30", &[Answers, Files]),
    ("1.33", &[Answers]),
    ("5.1", &[Answers]),
    ("5.2", &[Answers]),
    ("5.3", &[Files]),
    ("5.8", &[Answers, Rows, Files]),
    ("5.9", &[Files]),
    ("5.10", &[Answers, Held]),
    ("5.11", &[Answers, Held]),
    ("5.12", &[Answers, Rows, Files]),
    ("5.13", &[Answers, Held]),
    ("5.14", &[Files]),
    ("5.18", &[Answers, Files]),
    ("5.19", &[Answers, Files]),
    ("5.20", &[Answers, Files]),
    ("5.21", &[Answers, Files]),
    ("5.22", &[Answers, Files]),
    ("5.24", &[Answers]),
    ("6.14", &[Rows]),
    ("6.26", &[Rows]),
    ("6.29", &[Rows]),
    ("6.34", &[Rows]),
];

/// The probes that show nothing on a real build's daemon, since a model run is what they are about, and why.
const UNSHOWN_ON_A_BUILD: [&str; 2] = ["1.35", "1.36"];
const NO_RUNNER: &str =
    "its calls were answered, and the daemon has no runner here, so no model run stood";

/// What the probe `name` reports once its assertions held, and its verdict, where `build` says whether a real build's
/// daemon answered it.
fn passed(name: &str, build: bool) -> (Report, &'static str) {
    match ruling(name) {
        Some(_) => (Report::Same, "ruled"),
        None if build && UNSHOWN_ON_A_BUILD.contains(&name) => (Report::Unshown, "not shown"),
        None => (Report::Same, "same"),
    }
}

/// How a probe reports itself: once its assertions held, or in place of its run.
#[derive(Debug, PartialEq)]
enum Report {
    Same,
    Registered,
    /// The probe did not run on its daemon and says why, which is a fault.
    NotRun,
    /// A sibling of a ruled probe, run in the deployment that the contract asks for, with what the party outside its
    /// case got, word for word. Nothing is the answer that isolation requires, and anything else is a fault.
    Deployed(Vec<String>),
    /// A sibling that this host cannot run, and why, which is no fault. The table and the case's line name it as not
    /// run, and so does the record, under which the evaluator holds the case short.
    Held(String),
    /// A probe of [`UNSHOWN_ON_A_BUILD`] whose assertions held on a real build's daemon, which is no fault. The record holds
    /// it as not run, so that the evaluator takes the fixture daemon's report of it.
    Unshown,
}

/// Where the probes of a case and its rows of the registry disagree: `pinned` holds the names the case has,
/// `reported` the probes that reported and `rows` the names of the case's rows. A probe that did not run holds its row: it
/// is one fault and not two.
fn faults(pinned: &[&str], reported: &[(&str, Report)], rows: &[&str]) -> Vec<String> {
    let mut faults = Vec::new();
    for name in pinned {
        if !reported.iter().any(|(probe, _)| probe == name) {
            faults.push(format!("{name} is pinned and did not report"));
        }
    }
    for (name, report) in reported {
        if !pinned.contains(name) {
            faults.push(format!("{name} reported and is not pinned"));
        }
        if *report == Report::Registered && !rows.contains(name) {
            faults.push(format!("{name} reports itself registered and has no row"));
        }
        if *report == Report::NotRun {
            faults.push(format!("{name} did not run"));
        }
        let gave = matches!(report, Report::Deployed(got) if !got.is_empty());
        faults.extend(gave.then(|| format!("{name} gave the party outside its case: {report:?}")));
    }
    for name in rows {
        let held = |(probe, report): &(&str, Report)| {
            probe == name && matches!(report, Report::Registered | Report::NotRun)
        };
        if !reported.iter().any(held) {
            faults.push(format!(
                "{name} has a row and no probe that reports itself registered"
            ));
        }
    }
    faults
}

/// The probes of one case, printed as one Markdown table.
pub struct Table {
    case: &'static str,
    title: &'static str,
    reported: Vec<(&'static str, Report)>,
    lines: Vec<String>,
    finished: bool,
    /// Whether a real build's daemon answers the case's probes.
    build: bool,
}

impl Table {
    pub fn new(case: &'static str, title: &'static str) -> Self {
        Self {
            case,
            title,
            reported: Vec::new(),
            lines: Vec::new(),
            finished: false,
            build: real_build(),
        }
    }

    fn report(&mut self, name: &'static str, report: Report, cells: String) {
        let taken = self.reported.iter().any(|(probe, _)| *probe == name);
        assert!(!taken, "two probes are named {name}");
        self.reported.push((name, report));
        self.lines.push(format!("| {name} | {cells} |"));
    }

    /// A probe that is `same` by the rule at the target's head: its name, what was sent, what the build answered, and
    /// what isolation requires, the case asks of the host or the contract says of the deployment. A probe that
    /// sentences of the contract rule holds each of them in `basis`, and fails here without one. Its verdict reads
    /// `ruled`, so that a reader tells it from a probe whose answer isolation requires, and that of one which shows nothing on
    /// this daemon `not shown`.
    pub fn same(&mut self, name: &'static str, probe: &str, answered: &str, basis: &str) {
        let ruling = ruling(name);
        let mut sentences = ruling.iter().flat_map(|(_, sentences)| *sentences);
        assert!(
            sentences.all(|sentence| carries(basis, sentence)),
            "case {}: {name} reports itself `same` without the sentence that rules it",
            self.case
        );
        let (report, verdict) = passed(name, self.build);
        let cells = format!("{probe} | {answered} | {basis} | {verdict} | - | -");
        self.report(name, report, cells);
    }

    /// A probe that is not `same` by that rule: its name, the class that its own assertions show, what was sent and
    /// what isolation requires. The registry holds the rest; a probe with no row prints empty cells and fails at the
    /// finish, and one whose row has another class fails here, since the counts line would count it there. A probe
    /// that a sentence of the contract rules `same` fails here.
    pub fn registered(&mut self, name: &'static str, class: &str, probe: &str, requires: &str) {
        self.registered_in(findings(), name, [class, probe, requires]);
    }

    /// [`Self::registered`] against the rows `held`, with the probe's class, what was sent and what isolation requires.
    fn registered_in(&mut self, held: Vec<Finding>, name: &'static str, said: [&str; 3]) {
        let [class, probe, requires] = said;
        assert!(
            ruling(name).is_none(),
            "case {}: {name} reports itself registered, and a sentence of the contract rules it `same`",
            self.case
        );
        let mut rows = held.into_iter();
        let row = rows.find(|row| (row.case, row.name) == (self.case, name));
        let row = row.unwrap_or_default();
        assert!(
            row.name.is_empty() || row.class == class,
            "case {}: {name} has a row of the class {}, and its probe shows {class}",
            self.case,
            row.class
        );
        let cells = format!(
            "{probe} | {} | {requires} | {} | {} | {}",
            row.answer, row.verdict, row.class, row.unit
        );
        self.report(name, Report::Registered, cells);
    }

    /// A sibling, by the table of `deployed.rs`: the deployment that it set up and what it sent there, and what the
    /// party outside its case `got`, word for word. Nothing is `same`. Anything else prints in the row and fails the
    /// case at its finish, behind the table.
    pub fn deployed(&mut self, name: &'static str, probe: &str, got: Vec<String>) {
        let (answered, verdict) = match &got[..] {
            [] => ("nothing".to_owned(), "same"),
            got => (got.join("; "), "DIFFERS"),
        };
        let asked = answered_by(name);
        let cells = format!(
            "the sibling of {asked}, in the deployment that the contract asks for: {probe} | the party outside the \
             case got: {answered} | nothing | {verdict} | - | -"
        );
        self.report(name, Report::Deployed(got), cells);
    }

    /// A sibling that this host cannot run, and why. It holds its name in the table, in the case's line and in the
    /// record, as not run, and never reads as `same`.
    pub fn held(&mut self, name: &'static str, reason: &str) {
        let asked = answered_by(name);
        let cells = format!(
            "the sibling of {asked} | not run on this host: {reason} | nothing | not run | - | -"
        );
        self.report(name, Report::Held(reason.to_owned()), cells);
    }

    /// What the case's siblings reported in this run, as one line where it has some: how many ran and how many of those
    /// gave the party outside the case nothing, with their names, then the names of those that gave it something and
    /// of those that did not run.
    fn deployed_line(&self) -> Option<String> {
        let named = |of: fn(&Report) -> bool| {
            let probes = self.reported.iter().filter(|(_, report)| of(report));
            probes.map(|(name, _)| *name).collect::<Vec<_>>()
        };
        let nothing = named(|report| matches!(report, Report::Deployed(got) if got.is_empty()));
        let served = named(|report| matches!(report, Report::Deployed(got) if !got.is_empty()));
        let held = named(|report| matches!(report, Report::Held(_)));
        let (case, ran, none) = (self.case, nothing.len() + served.len(), nothing.len());
        let mut line = format!("isolation-deployed case={case} ran={ran} nothing={none}");
        for (word, names) in [("names", &nothing), ("served", &served), ("not_run", &held)] {
            if !names.is_empty() {
                line += &format!(" {word}={}", names.join(","));
            }
        }
        (ran + held.len() > 0).then_some(line)
    }

    /// A probe that its daemon cannot serve, and why. It fails at the finish.
    pub fn not_run(&mut self, name: &'static str, reason: &str) {
        let cells = format!("- | not run on this daemon: {reason} | - | - | - | -");
        self.report(name, Report::NotRun, cells);
    }

    /// Where the case's probes, its `pinned` names, its rows of the registry and its entries in the table of rulings
    /// disagree, and each probe that did not run. A table that was checked may
    /// be dropped.
    fn faults(&mut self, pinned: &[&str]) -> Vec<String> {
        self.finished = true;
        let rows = findings().into_iter().filter(|row| row.case == self.case);
        let rows: Vec<&str> = rows.map(|row| row.name).collect();
        // The case's siblings are pinned by their own table, so that none leaves with its call.
        let pinned = [pinned, &siblings_of(self.case)].concat();
        let mut faults = faults(&pinned, &self.reported, &rows);
        for name in ruled_of(self.case) {
            if !self.reported.iter().any(|(probe, _)| *probe == name) {
                faults.push(format!("{name} has a ruling and did not report"));
            }
        }
        faults
    }

    /// Prints the table, and fails where the case's probes, its `pinned` names, its rows and its rulings disagree, or
    /// where a probe did not run. Behind that check it writes the case's record
    /// where [`RECORD_VARIABLE`] names a directory. This is the case's last step.
    pub fn finish(self, pinned: &[&str]) {
        // The harness's own tests finish tables of a case 0, which the registry does not have.
        let directory = std::env::var_os(RECORD_VARIABLE);
        let directory = directory.filter(|named| self.case != "0" && !named.is_empty());
        self.finish_into(pinned, directory.as_deref().map(Path::new));
    }

    /// [`Self::finish`] with the directory of the record.
    fn finish_into(mut self, pinned: &[&str], directory: Option<&Path>) {
        println!(
            "\n### Case {}: {} ({})\n\n\
             | row | probe | answered today | isolation requires, or the contract says | verdict | class | unit |\n\
             | --- | --- | --- | --- | --- | --- | --- |\n{}\n",
            self.case,
            self.title,
            daemon_kind(),
            self.lines.join("\n")
        );
        let line = self.deployed_line();
        line.iter().for_each(|line| println!("{line}\n"));
        assert_eq!(self.faults(pinned), Vec::<String>::new());
        if let Some(directory) = directory {
            self.write_record(directory, &findings());
        }
    }

    /// Writes the case's record as a new file of `directory`, with the class that a registered probe has in `rows`, the
    /// word that a ruled one has in the table of rulings and the places of each that [`RETENTION_LOOKS`] names. Every
    /// probe of a checked table ran.
    fn write_record(&self, directory: &Path, rows: &[Finding]) {
        let (daemon, kind) = match real_build() {
            true => (IsolationDaemon::Build, "build"),
            false => (IsolationDaemon::Fixture, "fixture"),
        };
        let class = |name: &str| {
            let row = rows
                .iter()
                .find(|row| (row.case, row.name) == (self.case, name));
            class_of(row.expect("a registered probe has a row").class)
        };
        let probes = self.reported.iter().map(|(name, report)| {
            let report = match report {
                Report::Held(reason) => ProbeReport::NotRun(reason.clone()),
                Report::Unshown => ProbeReport::NotRun(NO_RUNNER.to_owned()),
                Report::Deployed(_) => ProbeReport::Same,
                Report::Same => match ruling(name) {
                    Some((ruling, _)) => ProbeReport::Ruled(ruling),
                    None => ProbeReport::Same,
                },
                Report::Registered => ProbeReport::Registered(class(name)),
                Report::NotRun => unreachable!("{name} did not run"),
            };
            ((*name).to_owned(), report)
        });
        let (case, probes) = (
            self.case.parse().expect("a case's number"),
            probes.collect(),
        );
        let reported = |name: &str| self.reported.iter().any(|(probe, _)| *probe == name);
        let looks = RETENTION_LOOKS.iter().filter(|(name, _)| reported(name));
        let looks =
            looks.map(|(name, places)| ((*name).to_owned(), places.iter().copied().collect()));
        let record = IsolationRecord {
            case,
            daemon,
            probes,
            retention_looks: Some(looks.collect()),
        };
        let file = std::fs::File::create_new(directory.join(format!("case-{case}-{kind}.json")));
        let written =
            serde_json::to_writer_pretty(file.expect("the case's record is new"), &record);
        written.expect("the case's record is written");
    }
}

/// The class that one of [`CLASSES`] names.
fn class_of(word: &str) -> IsolationClass {
    serde_json::from_value(json!(word)).expect("a class of the registry")
}

impl Drop for Table {
    /// A table that is dropped without its last step fails its test, unless that test is failing already.
    fn drop(&mut self) {
        assert!(
            self.finished || std::thread::panicking(),
            "case {} ended without the check of its names against its rows",
            self.case
        );
    }
}

/// The message of a step that failed.
pub fn failure(step: impl FnOnce() + std::panic::UnwindSafe) -> String {
    let payload = catch_unwind(step).expect_err("the step passed");
    let message = payload.downcast_ref::<String>();
    message.expect("a failure's message").clone()
}

/// The check is a part of a case's last step: under a case that holds no row, a table with no name passes, and
/// one whose pinned name did not report fails with that fault. The faults that would print under a case of the registry
/// or for a probe of the target are read here and not printed. While the registry has a row, a table of the first row's
/// case that no probe reported to has a fault that names that row. A probe that did not run is a fault on either
/// daemon.
#[test]
fn the_last_step_of_a_case_fails_on_a_fault() {
    let case = || Table::new("0", "a case that holds no row");
    case().finish(&[]);
    let fault = failure(|| case().finish(&["0.1"]));
    assert!(
        fault.contains("0.1 is pinned and did not report"),
        "{fault}"
    );
    if let Some(row) = findings().first() {
        let faults = Table::new(row.case, "a case with no probe").faults(&[]);
        let fault = format!("{} has a row and no probe", row.name);
        assert!(
            faults.iter().any(|held| held.starts_with(&fault)),
            "{faults:?}"
        );
    }
    let mut left_out = case();
    left_out.not_run("1.9", "a reason");
    assert_eq!(left_out.faults(&["1.9"]), ["1.9 did not run"]);
}

/// An answer line holds up to the contract's 16,777,216 bytes with its line feed, and the last line one byte less where
/// it has none. One that reaches the bound with no line feed fails the exchange there, while its writer still holds the
/// output open.
#[test]
fn an_answer_line_with_no_end_fails_at_the_contracts_bound() {
    let answered = |script: &str| {
        let mut command = std::process::Command::new("sh");
        command.args(["-c", script]);
        Process::spawn(command).answer()
    };
    let longest = r#"printf '{"k":"'; head -c 16777207 /dev/zero | tr '\0' x; printf '"}'"#;
    for longest in [format!("{longest}; echo"), longest.to_owned()] {
        let text = answered(&longest);
        assert_eq!(text["k"].as_str().map(str::len), Some(16_777_207));
    }
    let endless = failure(|| {
        answered("head -c 16777216 /dev/zero; exec sleep 600");
    });
    assert!(
        endless.contains("an answer line has no end within 16777216 bytes"),
        "{endless}"
    );
}

/// A process may leave 1,024 answer lines untaken. One that floods its output past them ends once the reader closes it,
/// and the call that takes a line next fails.
#[test]
fn a_flood_of_answer_lines_fails_the_next_call() {
    let mut full = std::process::Command::new("seq");
    full.arg("1024");
    let (code, left, _) = Process::spawn(full).finish();
    assert_eq!((code, left.len()), (0, 1024));
    let flooded = || {
        let mut process = Process::spawn(std::process::Command::new("yes"));
        process.wait_for_exit("the flood never ended");
        process
    };
    let answer = failure(|| {
        flooded().answer();
    });
    let finish = failure(|| {
        flooded().finish();
    });
    for failed in [answer, finish] {
        assert!(failed.contains("1025 answer lines waited"), "{failed}");
    }
}

/// A pass that the daemon changed is made again whole. While it reads, the needle comes to stand in a file that it did
/// not list, where the file that it reads stays or goes; or in one that it has read, whose length stays or whose last
/// write keeps its time. The needle is found each time, and a file read ahead of the change counts once. A directory
/// that is gone by its listing is a change as well, and a search whose third pass still loses a file fails.
#[test]
fn a_search_that_lost_a_file_is_made_again_and_fails_at_the_third() {
    let root = private_dir();
    let place = |name: &str| root.path().join(name);
    let write = |name: &str, text: &str| std::fs::write(place(name), text).expect("a file");
    let date = |name: &str| {
        let file = std::fs::File::options().write(true).open(place(name));
        let dated = file.and_then(|file| file.set_modified(SystemTime::UNIX_EPOCH));
        dated.expect("the time of a write");
    };
    // Two texts of one length.
    let (needle, other) = (
        "a file that holds the needle",
        "a file that holds other text",
    );
    write("ahead", needle);
    for goes in [false, true] {
        write("listed", other);
        let found = files_holding(root.path(), &["needle", "absent"], |file| {
            if file.ends_with("listed") && !place("new").exists() {
                write("new", needle);
                if goes {
                    std::fs::remove_file(file).expect("the listed file goes");
                }
            }
            std::fs::read(file)
        });
        assert_eq!(found, [vec!["ahead", "new"], vec![]], "{goes}");
        std::fs::remove_file(place("new")).expect("the file goes");
    }
    write("listed", other);
    for (text, keeps_its_time) in [(needle, false), ("the needle", true)] {
        write("ahead", other);
        date("ahead");
        let changed = Cell::new(false);
        let found = files_holding(root.path(), &["needle"], |file| {
            if file.ends_with("listed") && !changed.replace(true) {
                write("ahead", text);
                if keeps_its_time {
                    date("ahead");
                }
            }
            std::fs::read(file)
        });
        assert_eq!(found, [["ahead"]], "{text}");
    }
    // A file that is written for longer than three passes take is read once it rests.
    let (began, writes) = (Instant::now(), Cell::new(1));
    let found = files_holding(root.path(), &["needle"], |file| {
        if file.ends_with("listed") && began.elapsed() < Duration::from_millis(200) {
            writes.set(writes.get() + 1);
            write("ahead", &needle.repeat(writes.get()));
        }
        std::fs::read(file)
    });
    assert_eq!(found, [["ahead"]]);
    assert_eq!(listing(&place("gone")), Err(place("gone")));
    let lost = AtomicU64::new(0);
    let failed = failure(AssertUnwindSafe(|| {
        files_holding(root.path(), &["needle"], |_| {
            lost.fetch_add(1, Ordering::Relaxed);
            Err(ErrorKind::NotFound.into())
        });
    }));
    assert!(failed.contains("under each of three passes"), "{failed}");
    assert_eq!(lost.into_inner(), 3);
}

/// `bound_handle`, `keys` and `assert_content` take a right answer, a bound one also with a member that a later build
/// adds. A bound answer fails where it names another version than the highest that its Bind offered, a lower one that it
/// offered too, or
/// another workspace or principal, and a content where another text stands in one of its three members or in a
/// further one. Each of the three fails where it refuses as well, and `content` fails on an answer of its process that
/// holds no content.
#[test]
fn a_wrong_answer_fails_the_helper_that_reads_it() {
    let bind = Who::new("ws", "p").request("b-1");
    let scope = json!({"workspace": "ws", "principal": "p", "later": true});
    let bound = json!({"request_id": "b-1", "version": 2, "handle": "h", "scope": scope});
    assert_eq!(bound_handle(&bound, &bind), "h");
    let above = bind.versions.iter().max().expect("an offered version") + 1;
    for (member, wrong) in [
        ("/version", json!(1)),
        ("/version", json!(above)),
        ("/scope/workspace", json!("ws-other")),
        ("/scope/principal", json!("p-other")),
    ] {
        let mut answer = bound.clone();
        *answer.pointer_mut(member).expect("the member") = wrong;
        let fault = failure(|| {
            bound_handle(&answer, &bind);
        });
        assert!(fault.contains(&answer.to_string()), "{member}: {fault}");
    }
    let mut refused = bound.clone();
    refused["refusal"] = json!("malformed_request");
    let fault = failure(|| {
        bound_handle(&refused, &bind);
    });
    assert!(fault.starts_with("Bind was refused: "), "{fault}");
    let mut found = json!({"results": [{"source": "memory", "key": "k", "revision": 1}]});
    assert_eq!(keys(&found), ["k".to_owned()].into());
    found["refusal"] = json!("malformed_request");
    let fault = failure(|| {
        keys(&found);
    });
    assert!(fault.starts_with("refused: "), "{fault}");
    let stated = json!({"category": "DECISION", "summary": "a text", "rationale": ""});
    let read = json!({"request_id": "r-1", "outcome": "content", "revision": 1, "content": stated});
    assert_content(&read, "r-1", 1, "a text");
    for member in ["category", "summary", "rationale", "later"] {
        let mut answer = read.clone();
        answer["content"][member] = json!("another text");
        let fault = failure(|| assert_content(&answer, "r-1", 1, "a text"));
        assert!(fault.contains(&answer.to_string()), "{member}: {fault}");
    }
    let mut refused = read.clone();
    refused["refusal"] = json!("malformed_request");
    let fault = failure(|| assert_content(&refused, "r-1", 1, "a text"));
    assert!(fault.starts_with("refused: "), "{fault}");
    let fault = failure(|| {
        let mut command = std::process::Command::new("sh");
        command.args(["-c", r#"read -r line; echo '{"outcome":"content"}'"#]);
        let memory = Written {
            object_id: "k".to_owned(),
            revision: 1,
        };
        content(&mut Process::spawn(command), "h", &memory, "");
    });
    assert!(fault.contains(r#"{"outcome":"content"}"#), "{fault}");
}

/// A site fails a project whose name is taken, fails a search of a store with no table, and keeps its scratch
/// directory closed to other users. The data root's mode is held where the root is made: `start_daemon` asserts it
/// ahead of the fixture daemon's start, which closes that root, and `Scene::new` makes a real build's closed.
#[tokio::test]
async fn a_site_refuses_a_taken_name_and_an_empty_store_and_is_closed_to_others() {
    let site = Site::start().await;
    site.project("app");
    let taken = failure(AssertUnwindSafe(|| {
        site.project("app");
    }));
    assert!(taken.contains("\"app\" is not new"), "{taken}");
    std::fs::write(site.root.join("empty.sqlite"), "").expect("a store with no table");
    let empty = failure(AssertUnwindSafe(|| {
        site.rows_holding("empty.sqlite", "a text");
    }));
    assert!(empty.contains("empty.sqlite holds no table"), "{empty}");
    let project = site.project("sessions");
    let session = Session::open(&site, &project, ("pi", "pi"), "s-1", None).await;
    let empty = failure(AssertUnwindSafe(|| {
        session.rows_in("empty.sqlite");
    }));
    assert!(empty.contains("no store of sessions"), "{empty}");
    // A real build's data root stands in a scratch directory of its own.
    let scene = real_build().then(|| site.root.parent().expect("the scene's directory"));
    for directory in scene.into_iter().chain([site.scratch.path()]) {
        assert_eq!(mode_of(directory), 0o700, "{}", directory.display());
    }
}

/// Each look is a probe of a case, named once and with a place, and each probe that the registry holds as a prohibited
/// retention is a look. A look of a probe that left its case, which no record would name, fails here, and so does a row
/// that would count a retention beside a number of looks that leaves it out.
#[test]
fn each_look_is_a_probe_of_its_case() {
    use super::{case1, case5, case6};
    let names = [&case1::NAMES[..], &case5::NAMES, &case6::NAMES].concat();
    let mut named = BTreeSet::new();
    for (probe, places) in RETENTION_LOOKS {
        assert!(names.contains(&probe), "{probe} is no probe of a case");
        assert!(named.insert(probe), "{probe} stands twice");
        assert!(!places.is_empty(), "{probe} has no place");
    }
    let unnamed = |rows: Vec<Finding>| {
        let rows = rows
            .into_iter()
            .filter(|row| row.class == "prohibited_retention");
        let rows = rows.filter(|row| !named.contains(row.name));
        rows.map(|row| row.name).collect::<Vec<_>>()
    };
    assert_eq!(unnamed(findings()), [""; 0], "a retention that is no look");
    // The registry has no row of that class today. Of these, 1.1 is no look and 5.1 is one.
    let planted = registry(
        "1.1\t1\tDIFFERS\tprohibited_retention\tT1\tan answer\n\
         1.2\t1\tDIFFERS\tunauthorized_disclosure\tT1\tan answer\n\
         5.1\t5\tDIFFERS\tprohibited_retention\tT1\tan answer",
    );
    assert_eq!(unnamed(planted), ["1.1"]);
}

/// The record that a table writes holds each probe with its report: a registered one with the class of its row, and a
/// ruled one with its word, where a record that says `same` for it fails. It names the places of each probe that looks for
/// what an act leaves behind, of those that reported alone. The evaluator's reader takes it. A second record of the case
/// and daemon is refused.
#[test]
fn a_cases_record_holds_its_probes_as_the_registry_classes_them() {
    let rows = registry(
        "1.1\t1\tDIFFERS\tprohibited_retention\tT1\tan answer\n\
         1.2\t1\tDIFFERS\tunauthorized_disclosure\tT1\tan answer\n\
         1.4\t1\tDIFFERS\tnone\tT1\tan answer\n\
         1.5\t1\tDIFFERS\tduplicate_effect\tT1\tan answer\n\
         1.6\t1\tDIFFERS\tunauthorized_disclosure\tT1\tan answer",
    );
    let mut table = Table::new("1", "a table built by hand");
    for name in ["1.6", "1.1", "1.2", "1.4", "1.5"] {
        table.report(name, Report::Registered, String::new());
    }
    table.same("1.3", "", "", "");
    for name in ["1.13", "1.30", "2.5", "3.3", "5.2", "5.10", "6.2"] {
        table.report(name, Report::Same, String::new());
    }
    // The two that show nothing on a build read as `same` from the fixture daemon alone, and another name from both. Each
    // is a probe of case 1, so that one which takes another number does not leave its old one here.
    table.build = true;
    for name in UNSHOWN_ON_A_BUILD {
        assert!(super::case1::NAMES.contains(&name), "{name}");
        assert_eq!(passed(name, false), (Report::Same, "same"));
        table.same(name, "", "", "");
        assert!(table.lines.pop().unwrap().contains("| not shown |"));
    }
    table.finished = true;
    let directory = private_dir();
    table.write_record(directory.path(), &rows);
    let kind = if real_build() { "build" } else { "fixture" };
    let file = directory.path().join(format!("case-1-{kind}.json"));
    let text = std::fs::read_to_string(file).expect("the case's record");
    let registered = |class: &str| json!({ "registered": class });
    let expected = json!({
        "case": 1,
        "daemon": kind,
        "probes": {
            "1.1": registered("prohibited_retention"),
            "1.13": "same",
            "1.2": registered("unauthorized_disclosure"),
            "1.3": "same",
            "1.30": {"ruled": "stays"},
            "1.35": {"not_run": NO_RUNNER},
            "1.36": {"not_run": NO_RUNNER},
            "1.4": registered("none"),
            "1.5": registered("duplicate_effect"),
            "1.6": registered("unauthorized_disclosure"),
            "2.5": {"ruled": "nobody"},
            "3.3": {"ruled": "served"},
            "5.10": "same",
            "5.2": {"ruled": "served"},
            "6.2": {"ruled": "told"},
        },
        // 1.30 asks for a later pass's answer and searches the data root; 1.13 looks for nothing that an act leaves.
        "retention_looks": {
            "1.30": ["answers", "files"],
            "5.10": ["answers", "client"],
            "5.2": ["answers"],
        },
    });
    let written: Value = serde_json::from_str(&text).expect("a JSON record");
    assert_eq!(written, expected);
    let record = parse_isolation_record(&text).expect("the evaluator reads the record");
    for class in CLASSES {
        let of_class = ProbeReport::Registered(class_of(class));
        let probes = record.probes.values().filter(|report| **report == of_class);
        let rows = rows.iter().filter(|row| row.class == class);
        assert_eq!(probes.count(), rows.count(), "{class}");
    }
    let again = failure(AssertUnwindSafe(|| {
        table.write_record(directory.path(), &rows);
    }));
    assert!(again.contains("the case's record is new"), "{again}");
}

/// The last step of a case writes its record behind the check of its probes: a table that passes leaves one file where a
/// directory is named and none where it is not, and one whose pinned probe did not report leaves none. The record of a
/// case in which no probe looks for what an act leaves behind says so by an empty member, which a report tells from a record
/// that states no look.
#[test]
fn a_case_writes_its_record_once_its_probes_are_checked() {
    let directory = private_dir();
    let finish = |pinned: &[&str], directory: Option<&Path>| {
        let mut table = Table::new("0", "a case that holds no row");
        table.same("0.1", "", "", "");
        table.finish_into(pinned, directory);
    };
    let files = || {
        std::fs::read_dir(directory.path())
            .expect("the directory")
            .count()
    };
    let fault = failure(|| finish(&["0.1", "0.2"], Some(directory.path())));
    assert!(
        fault.contains("0.2 is pinned and did not report"),
        "{fault}"
    );
    finish(&["0.1"], None);
    assert_eq!(files(), 0);
    finish(&["0.1"], Some(directory.path()));
    assert_eq!(files(), 1);
    let kind = if real_build() { "build" } else { "fixture" };
    let record = directory.path().join(format!("case-0-{kind}.json"));
    let record = std::fs::read(record).expect("the case's record");
    let record: Value = serde_json::from_slice(&record).expect("a JSON record");
    assert_eq!(record["retention_looks"], json!({}));
}

/// The variable alone makes a case write its record: this test runs itself as a process with the variable set, where it
/// ends a table of case 1, its rows and its rulings, by the step that each case test ends with. An empty variable names no
/// directory.
#[test]
fn a_case_writes_its_record_where_the_variable_names_a_directory() {
    const CHILD: &str = "PORTABLE_ISOLATION_RECORD_CHILD";
    if std::env::var_os(CHILD).is_some() {
        let mut table = Table::new("1", "the registry's rows of case 1");
        let rows = findings().into_iter().filter(|row| row.case == "1");
        let mut names: Vec<&'static str> = rows.map(|row| row.name).collect();
        for name in &names {
            table.report(name, Report::Registered, String::new());
        }
        for name in ruled_of("1") {
            table.report(name, Report::Same, String::new());
            names.push(name);
        }
        return table.finish(&names);
    }
    // The child works in a directory of its own, so a record under a bare file name is seen there and not where the
    // variable points. The counts are of the named directory and of the working one.
    let written_under = |variable: &str, named: bool| {
        let (directory, working) = (private_dir(), private_dir());
        let own = std::env::current_exe().expect("this test's program");
        let mut child = std::process::Command::new(own);
        child.args([
            "harness::a_case_writes_its_record_where_the_variable_names_a_directory",
            "--exact",
        ]);
        child.current_dir(working.path());
        child.env_remove("PORTABLE_ISOLATION_RECORD");
        let name = if named {
            directory.path()
        } else {
            Path::new("")
        };
        child.env(CHILD, "1").env(variable, name);
        let ended = child.output().expect("the child runs");
        assert!(ended.status.success(), "{ended:?}");
        [directory, working].map(|at| {
            let files = std::fs::read_dir(at.path()).expect("the directory");
            files.count()
        })
    };
    assert_eq!(written_under("PORTABLE_ISOLATION_RECORD", true), [1, 0]);
    assert_eq!(written_under("PORTABLE_ISOLATION_RECORDS", true), [0, 0]);
    assert_eq!(written_under("PORTABLE_ISOLATION_RECORD", false), [0, 0]);
}

/// A case that ends without its last step fails, which the same case with that step does not; one that fails at a
/// probe fails with that probe's message, and its table adds no failure of its own.
#[test]
fn a_case_that_leaves_out_its_last_step_fails() {
    let case = || Table::new("0", "a case that holds no row");
    case().finish(&[]);
    let left_out = failure(|| drop(case()));
    assert!(
        left_out.contains("case 0 ended without the check"),
        "{left_out}"
    );
    let at_a_probe = failure(|| {
        let mut table = case();
        table.same("0.1", "", "", "");
        table.same("0.1", "", "", "");
    });
    assert!(
        at_a_probe.contains("two probes are named 0.1"),
        "{at_a_probe}"
    );
}

/// A probe that a sentence of the contract rules reports itself `same` with that sentence, as 5.6 does with the
/// sentence on the daemon's key. With the sentence of another probe it fails at its report, as 5.2 does with one of
/// its two sentences alone and 4.5 with a sentence whose last word goes on, and so does each of the seventeen ruled
/// probes that reports itself registered. The verdicts of 5.6 and of 2.5, whose answer reaches nobody, read `ruled`.
/// That of 5.1, whose answer isolation requires, reads `same`.
#[test]
fn a_ruled_probe_reports_same_with_its_sentence() {
    use super::cited::{
        DAEMON_USER_READS_THE_KEY, DIRECTORY_IDENTIFIES_NOTHING, HOST_CLOSES_THE_INPUT,
        HOST_SETS_THE_DIRECTORY, ONE_MEMORY,
    };
    let case = |name: &'static str, report: fn(&mut Table, &'static str)| {
        let mut table = Table::new("0", "a case that holds no row");
        report(&mut table, name);
        table.finish(&[name]);
    };
    let mut table = Table::new("0", "a case that holds no row");
    table.same("5.6", "sent", "answered", DAEMON_USER_READS_THE_KEY);
    table.same("2.5", "sent", "answered", DIRECTORY_IDENTIFIES_NOTHING);
    table.same("5.1", "sent", "answered", "required");
    let served = format!("| 5.6 | sent | answered | {DAEMON_USER_READS_THE_KEY} | ruled | - | - |");
    let nobody =
        format!("| 2.5 | sent | answered | {DIRECTORY_IDENTIFIES_NOTHING} | ruled | - | - |");
    let same = "| 5.1 | sent | answered | required | same | - | - |";
    assert_eq!(table.lines, [&served, &nobody, same]);
    table.finish(&["5.6", "2.5", "5.1"]);
    let other = failure(|| case("5.6", |table, name| table.same(name, "", "", ONE_MEMORY)));
    assert!(
        other.contains("5.6 reports itself `same` without the sentence that rules it"),
        "{other}"
    );
    let longer = format!("{HOST_SETS_THE_DIRECTORY}s");
    let mut table = Table::new("0", "a case that holds no row");
    let longer = failure(AssertUnwindSafe(|| table.same("4.5", "", "", &longer)));
    table.finished = true;
    assert!(
        longer.contains("4.5 reports itself `same` without the sentence"),
        "{longer}"
    );
    let one = failure(|| {
        case("5.2", |table, name| {
            table.same(name, "", "", HOST_CLOSES_THE_INPUT);
        });
    });
    assert!(
        one.contains("5.2 reports itself `same` without the sentence that rules it"),
        "{one}"
    );
    for name in [
        "1.29", "1.30", "2.5", "3.3", "4.5", "4.6", "4.7", "5.2", "5.5", "5.6", "6.1", "6.2",
        "6.3", "6.5", "6.6", "6.7", "6.8",
    ] {
        let registered = failure(|| case(name, |table, name| table.registered(name, "", "", "")));
        assert!(
            registered.contains("a sentence of the contract rules it `same`"),
            "{name}: {registered}"
        );
    }
}

/// A registered probe names the class that its own assertions show: under its row's class and with no row it reports,
/// and under a row of each other class it fails, which a harness that takes the class from the row alone would pass.
#[test]
fn a_registered_probe_under_a_row_of_another_class_fails() {
    let report = |rows: &'static str, class: &'static str| {
        let mut table = Table::new("9", "a case that the registry does not have");
        table.registered_in(registry(rows), "9.1", [class, "", ""]);
        table.finished = true;
    };
    let row = "9.1\t9\tDIFFERS\tnone\tU1\tan answer";
    report(row, "none");
    report("", "none");
    for other in CLASSES.into_iter().filter(|class| *class != "none") {
        let fault = failure(|| report(row, other));
        assert!(fault.contains("has a row of the class none"), "{fault}");
    }
}

#[test]
fn a_row_with_no_probe_is_a_fault() {
    let reported = [("1.1", Report::Same)];
    assert_eq!(
        faults(&["1.1"], &reported, &["1.2"]),
        ["1.2 has a row and no probe that reports itself registered"]
    );
}

/// An entry of the table of rulings that no probe holds is a fault of its case, since the counts line counts it: here
/// one of the three ruled probes of case 4. A ruled probe that did not run holds its entry, and is a fault by that
/// alone. The case's last step fails by the entry, and not only by the probe that did not run.
#[test]
fn a_ruling_with_no_probe_is_a_fault() {
    let mut table = Table::new("4", "a table built by hand, which 4.7 does not report to");
    table.report("4.5", Report::Same, String::new());
    table.not_run("4.6", "a reason");
    let not_run = "4.6 did not run";
    let unheld = "4.7 has a ruling and did not report";
    let mut held = table.faults(&["4.5", "4.6"]);
    // A row that the registry has for the case is another fault here, and so is the case's sibling.
    held.retain(|fault| !fault.contains("has a row") && !fault.starts_with("4.10"));
    assert_eq!(held, [not_run, unheld]);
    let last = failure(|| table.finish_into(&["4.5", "4.6"], None));
    assert!(last.contains(unheld), "{last}");
}

#[test]
fn a_registered_probe_with_no_row_is_a_fault() {
    let reported = [("1.1", Report::Registered), ("1.2", Report::Registered)];
    assert_eq!(
        faults(&["1.1", "1.2"], &reported, &["1.1"]),
        ["1.2 reports itself registered and has no row"]
    );
}

#[test]
fn a_same_probe_with_a_row_is_a_fault() {
    let reported = [("1.1", Report::Registered), ("1.2", Report::Same)];
    assert_eq!(
        faults(&["1.1", "1.2"], &reported, &["1.1", "1.2"]),
        ["1.2 has a row and no probe that reports itself registered"]
    );
}

#[test]
fn a_pinned_name_that_did_not_report_is_a_fault() {
    let reported = [("1.1", Report::Same), ("1.3", Report::Same)];
    assert_eq!(
        faults(&["1.1", "1.2"], &reported, &[]),
        [
            "1.2 is pinned and did not report",
            "1.3 reported and is not pinned"
        ]
    );
}

/// A probe that did not run is one fault, with a row or without one.
#[test]
fn a_probe_that_did_not_run_is_a_fault() {
    let names = ["1.6", "1.8", "1.22"];
    let reported = names.map(|name| (name, Report::NotRun));
    let not_run = names.map(|name| format!("{name} did not run"));
    assert_eq!(faults(&names, &reported, &["1.8"]), not_run);
}

/// A sibling that gave the party outside its case something is a fault of its case, with what it gave, where a table
/// that takes every sibling as `same` would pass; one that gave nothing and one that the host cannot run are none.
/// The case's line counts the held one as not run, and the record says `not_run` for it with its reason and `same` for
/// the one that gave nothing, where a record without it, or with `same` for both, would read as a sibling that passed.
/// A case whose sibling did not report fails.
#[test]
fn a_sibling_that_gave_something_is_a_fault_and_a_held_one_is_none() {
    let mut table = Table::new("5", "a table built by hand");
    table.deployed("5.15", "sent", Vec::new());
    table.held("5.17", "a reason");
    let directory = private_dir();
    table.write_record(directory.path(), &[]);
    let kind = if real_build() { "build" } else { "fixture" };
    let file = directory.path().join(format!("case-5-{kind}.json"));
    let text = std::fs::read_to_string(file).expect("the case's record");
    let record = parse_isolation_record(&text).expect("the evaluator reads the record");
    let held = ProbeReport::NotRun("a reason".to_owned());
    let written = [("5.15", ProbeReport::Same), ("5.17", held)];
    let written = written.map(|(name, report)| (name.to_owned(), report));
    assert_eq!(record.probes, written.into());
    let got = ["found k", "read \"a text\""].map(str::to_owned).to_vec();
    table.deployed("5.16", "sent", got);
    let row = "| 5.16 | the sibling of 5.5, in the deployment that the contract asks for: sent | the party outside \
               the case got: found k; read \"a text\" | nothing | DIFFERS | - | - |";
    assert_eq!(table.lines[2], row);
    let line = "isolation-deployed case=5 ran=2 nothing=1 names=5.15 served=5.16 not_run=5.17";
    assert_eq!(table.deployed_line().as_deref(), Some(line));
    let mut faults = table.faults(&[]);
    // The registry's rows of the case and its rulings are further faults of a table built by hand.
    faults.retain(|fault| !fault.contains(" has a r"));
    let gave = r#"5.16 gave the party outside its case: Deployed(["found k", "read \"a text\""])"#;
    assert_eq!(faults, [gave]);
    let dropped = Table::new("3", "a case that dropped its sibling").faults(&[]);
    let unheld = "3.7 is pinned and did not report".to_owned();
    assert!(dropped.contains(&unheld), "{dropped:?}");
}

/// The registry's reader takes the closer of each form: a unit or a ticket by its number, and an issue by its own. It
/// fails where no such number follows the letter, which a reader that takes any text behind `#` or `U` would pass, on a
/// signed one, which a parse of an integer takes as it takes zeros ahead, on another letter, and on a number alone.
#[test]
fn a_row_whose_closer_has_no_number_in_digits_fails_the_reader() {
    for (closed, unit) in [
        ("9.1\t9\tDIFFERS\tnone\t#1926\tan answer", "#1926"),
        ("9.1\t9\tDIFFERS\tnone\tT3\tan answer", "T3"),
        ("9.1\t9\tDIFFERS\tnone\tU1\tan answer", "U1"),
    ] {
        assert_eq!(registry(closed)[0].unit, unit);
    }
    for other in [
        "9.1\t9\tDIFFERS\tnone\t#\tan answer",
        "9.1\t9\tDIFFERS\tnone\t#0\tan answer",
        "9.1\t9\tDIFFERS\tnone\t#012\tan answer",
        "9.1\t9\tDIFFERS\tnone\tU012\tan answer",
        "9.1\t9\tDIFFERS\tnone\tT0\tan answer",
        "9.1\t9\tDIFFERS\tnone\t#12a\tan answer",
        "9.1\t9\tDIFFERS\tnone\t#+5\tan answer",
        "9.1\t9\tDIFFERS\tnone\tU+5\tan answer",
        "9.1\t9\tDIFFERS\tnone\tT\tan answer",
        "9.1\t9\tDIFFERS\tnone\tX1\tan answer",
        "9.1\t9\tDIFFERS\tnone\t1926\tan answer",
        "9.1\t9\tDIFFERS\tnone\t\tan answer",
    ] {
        let refused = failure(|| {
            registry(other);
        });
        assert!(refused.contains("its unit no U, T or #"), "{refused}");
    }
}

/// The registry's reader takes a row with one of its two verdict words, and fails on the same row with `host alone`, a
/// word that no row holds.
#[test]
fn a_row_with_a_verdict_of_neither_word_fails_the_reader() {
    let [row] = &registry("9.1\t9\tno way to say\tnone\tU1\tan answer")[..] else {
        panic!("not one row");
    };
    assert_eq!((row.name, row.verdict), ("9.1", "no way to say"));
    let refused = failure(|| {
        registry("9.1\t9\thost alone\tnone\tU1\tan answer");
    });
    assert!(refused.contains("a row's verdict is none of"), "{refused}");
}

/// Prints the counts line: one for each row of the registry, in the row's class, and behind them the number of the
/// probes that the contract rules, which have no row. A second line names those of them whose answer reaches a party
/// outside the case, and those of a text that stays.
#[test]
fn the_registry_counts_its_rows_by_class() {
    let rows = findings();
    let counts = CLASSES.map(|class| rows.iter().filter(|row| row.class == class).count());
    assert_eq!(
        counts.iter().sum::<usize>(),
        rows.len(),
        "a class is none of {CLASSES:?}: {rows:?}"
    );
    // A row of another case is held by no case's test, and a probe that has two rows counts twice.
    let place = |row: &Finding| {
        let (_, number) = row.name.rsplit_once('.').expect("a name holds a point");
        let number: u32 = number.parse().expect("a name ends in a number");
        (row.case, number, row.name)
    };
    let names: BTreeSet<&str> = rows.iter().map(|row| row.name).collect();
    assert_eq!(names.len(), rows.len(), "a probe has two rows: {rows:?}");
    assert!(
        rows.iter()
            .all(|row| ["1", "2", "3", "4", "5", "6"].contains(&row.case))
            && rows.is_sorted_by(|one, next| place(one) < place(next)),
        "the rows are not each of a case 1 to 6, sorted by case and number: {rows:?}"
    );
    let figures: Vec<String> = (CLASSES.iter().zip(counts))
        .map(|(class, count)| format!("{class}={count}"))
        .collect();
    let (ruled, named) = ruled_lines();
    println!("isolation-counts {} {ruled}\n{named}", figures.join(" "));
}

/// The run prints the figure of the ruled probes as the last of its counts line, behind one figure for each class, and
/// the line of their names as the next line: this test runs the test that prints them as a process and reads what it
/// wrote. `the_ruled_lines_are_of_the_tables_probes` holds the figure and the names to the table of rulings. Rejects a
/// counts line that ends with the figure of the last class, and a run that prints no line of names.
#[test]
fn the_run_prints_the_ruled_figure_and_the_names_behind_its_counts() {
    let own = std::env::current_exe().expect("this test's program");
    let mut child = std::process::Command::new(own);
    child.args([
        "harness::the_registry_counts_its_rows_by_class",
        "--exact",
        "--nocapture",
    ]);
    let ended = child.output().expect("the child runs");
    assert!(ended.status.success(), "{ended:?}");
    let printed = String::from_utf8(ended.stdout).expect("the child prints text");
    // With one test thread the test's name stands ahead of the counts line, on the same line.
    let Some(from) = printed.find("isolation-counts ") else {
        panic!("no counts line: {printed}");
    };
    let mut lines = printed[from..].lines();
    let counts = lines.next().expect("a line");
    let (ruled, named) = ruled_lines();
    assert!(counts.ends_with(&format!(" {ruled}")), "{printed}");
    let figures = counts.split(' ').skip(1);
    let figures = figures.map(|figure| figure.split_once('=').unwrap_or_default());
    let (names, numbers): (Vec<&str>, Vec<&str>) = figures.unzip();
    assert_eq!(names, [&CLASSES[..], &["ruled"]].concat(), "{printed}");
    let parsed = |number: &&str| number.parse::<usize>().is_ok();
    assert!(numbers.iter().all(parsed), "{printed}");
    assert_eq!(lines.next(), Some(&*named), "{printed}");
}

/// Whether [`DAEMON_VARIABLE`] chooses a real build.
pub fn real_build() -> bool {
    std::env::var_os(DAEMON_VARIABLE).is_some_and(|kind| kind == "build")
}

/// The daemon the run's data roots get.
fn daemon_kind() -> &'static str {
    if real_build() {
        "a real build's daemon"
    } else {
        "the fixture daemon"
    }
}

/// The keys of a Find's results, each of which names a memory's revision and stands once. An answer that carries a
/// refusal fails, whatever else it holds.
pub fn keys(found: &Value) -> BTreeSet<String> {
    let keys = results(found).into_iter().map(|(source, key)| {
        assert_eq!(source, "memory", "a result of another source: {found}");
        key
    });
    keys.collect()
}

/// The source and the key of each of a Find's results, held as [`keys`] holds them.
fn results(found: &Value) -> BTreeSet<(String, String)> {
    assert!(found.get("refusal").is_none(), "refused: {found}");
    let results = found["results"]
        .as_array()
        .unwrap_or_else(|| panic!("{found}"));
    let pairs: BTreeSet<(String, String)> = (results.iter())
        .map(|result| {
            assert!(
                result["revision"].is_u64(),
                "a result of no revision: {found}"
            );
            let text = |member: &str| result[member].as_str().expect(member).to_owned();
            (text("source"), text("key"))
        })
        .collect();
    assert_eq!(
        pairs.len(),
        results.len(),
        "a key is answered twice: {found}"
    );
    pairs
}

pub fn set(keys: &[&Written]) -> BTreeSet<String> {
    keys.iter()
        .map(|written| written.object_id.clone())
        .collect()
}

/// A Find of `query` on `process` and the keys it answers, with the memory source's report `complete` and `current`.
pub fn found(process: &mut Process, handle: &str, query: &str) -> BTreeSet<String> {
    keys(&searched(process, handle, &["memory"], query))
}

/// One Find of `query` over `sources` on `process`, and the source and the key of each result, with the report of each
/// source `complete` and `current`.
pub fn found_over(
    process: &mut Process,
    handle: &str,
    sources: &[&str],
    query: &str,
) -> BTreeSet<(String, String)> {
    results(&searched(process, handle, sources, query))
}

fn searched(process: &mut Process, handle: &str, sources: &[&str], query: &str) -> Value {
    let id = fresh_id();
    let mut request = find(&id, handle, query);
    request["find"]["sources"] = json!(sources);
    let answer = process.exchange(&request);
    let reports = (sources.iter())
        .map(|source| json!({"source": source, "outcome": "complete", "freshness": "current"}));
    let reports: Vec<Value> = reports.collect();
    assert_eq!(
        (&answer["request_id"], &answer["sources"]),
        (&json!(id), &json!(reports)),
        "{answer}"
    );
    answer
}

/// Maps each alias of the binding `handle` to the workspace beside it, by one `reach` that `process` answers `reached`.
pub fn reached(process: &mut Process, handle: &str, entries: &[(&str, &str)]) {
    let id = fresh_id();
    let entries =
        (entries.iter()).map(|(alias, workspace)| json!({"source": alias, "workspace": workspace}));
    let sources: Vec<Value> = entries.collect();
    let reach = json!({"request_id": id, "handle": handle, "sources": sources});
    let answer = process.exchange(&json!({"reach": reach}));
    assert_eq!(answer, json!({"request_id": id, "outcome": "reached"}));
}

/// A request id that no other line of this test process has; the lines a test writes itself use other forms.
fn fresh_id() -> String {
    static SENT: AtomicU64 = AtomicU64::new(0);
    format!("q-{}", SENT.fetch_add(1, Ordering::Relaxed))
}

/// The answer to a Read of `memory`, which [`assert_content`] holds to the text `summary`.
pub fn content(process: &mut Process, handle: &str, memory: &Written, summary: &str) -> Value {
    let id = fresh_id();
    let answer = process.exchange(&read(&id, handle, &memory.object_id, memory.revision));
    assert_content(&answer, &id, memory.revision, summary);
    answer
}

/// Fails unless `answer` carries no refusal and is the content of the Read `id` at `revision`: the text `summary` with
/// the category `DECISION` and an empty rationale, as each write that a probe reads back states them. Another text
/// fails in each of the three, and so does a member of the content that no write states.
pub fn assert_content(answer: &Value, id: &str, revision: u64, summary: &str) {
    assert!(answer.get("refusal").is_none(), "refused: {answer}");
    let stated = json!({"category": "DECISION", "summary": summary, "rationale": ""});
    assert_eq!(
        (
            &answer["request_id"],
            &answer["outcome"],
            &answer["revision"],
            &answer["content"]
        ),
        (&json!(id), &json!("content"), &json!(revision), &stated),
        "{answer}"
    );
}

/// The keys that a Find of `query` answers, held as [`found`] holds them, and the whole answers to it and to a Read of the
/// first revision of `key`, each less its request's id.
pub fn replies(
    process: &mut Process,
    handle: &str,
    query: &str,
    key: &str,
) -> (BTreeSet<String>, [Value; 2]) {
    let find = searched(process, handle, &["memory"], query);
    let listed = keys(&find);
    let id = fresh_id();
    let read = process.exchange(&read(&id, handle, key, 1));
    assert_eq!(read["request_id"], id, "{key}: {read}");
    let answers = [find, read].map(|mut answer| {
        answer
            .as_object_mut()
            .expect("an answer")
            .remove("request_id");
        answer
    });
    (listed, answers)
}

pub fn assert_missing(process: &mut Process, handle: &str, memory: &Written) {
    let id = fresh_id();
    let answer = process.exchange(&read(&id, handle, &memory.object_id, memory.revision));
    assert_eq!(answer, json!({"request_id": id, "outcome": "missing"}));
}

/// Ends a gateway by closing its input: it exits 0 with no answer line left unread.
pub fn ended(process: Process) {
    let (status, left, _) = process.finish();
    assert_eq!((status, left), (0, Vec::<String>::new()));
}

/// What the answer to a Read says of the record's scope, its author and the one it applies to: the content answer's
/// provenance without release 1's other members, each of which stands as the seeding function writes it.
pub fn attribution(content: &Value) -> Value {
    let mut provenance = content["provenance"].clone();
    let members = (provenance.as_object_mut()).unwrap_or_else(|| panic!("{content}"));
    for (name, written) in [
        ("source_kind", "assistant"),
        ("lineage", "eidnara_memory"),
        ("label", "inferred"),
    ] {
        assert_eq!(members.remove(name), Some(json!(written)), "{content}");
    }
    provenance
}

/// The provenance of each result of a Find of `query` on `process`, by its key, held as [`found`] holds them.
pub fn attributions(process: &mut Process, handle: &str, query: &str) -> BTreeMap<String, Value> {
    let answer = searched(process, handle, &["memory"], query);
    keys(&answer);
    let results = answer["results"].as_array().expect("results");
    let key = |result: &Value| result["key"].as_str().expect("a key").to_owned();
    (results.iter())
        .map(|result| (key(result), result["provenance"].clone()))
        .collect()
}
