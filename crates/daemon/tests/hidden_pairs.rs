//! Pairs of stores that differ in hidden records alone, asked the same questions.
//!
//! The contract says of a record the caller may not see: "No such record shapes a byte of an answer that the provider
//! gives before the deadline ends its work" (`docs/portable-contract.md`, "What no answer reveals"). The isolation
//! target asserts single cases of it. This generator holds it as a metamorphic relation: store A holds a caller's
//! visible records, store B holds the same records and, beside them, records of one hidden kind, worded to outrank the
//! visible ones, and both are asked the same Bind, Find and Read through `eidnara-host gateway` under versions 1 and 2,
//! through its tool mode, and through a plugin's route (`kernel.read` of `explicit_search`). The answers are compared
//! as the bytes of their lines, with a Bind's handle alone masked.
//!
//! One daemon a store, each under a data root of its own, started by `eidnara-host start` with a development payload,
//! as the isolation target's `PORTABLE_ISOLATION_DAEMON=build` starts one. `HIDDEN_PAIRS_HOST` names the `eidnara-host`
//! to run, such as a release build; without it the crate's own binary runs. `HIDDEN_PAIRS_KINDS`, `HIDDEN_PAIRS_ORDERS`
//! and `HIDDEN_PAIRS_M` choose the hidden kinds, the places of the hidden writes among the visible ones and the
//! number of hidden records; `HIDDEN_PAIRS_OUT` names a directory that takes one JSON line a row.
//!
//! Run: `HIDDEN_PAIRS_HOST=target/release/eidnara-host cargo test -p daemon --all-features --locked --test
//! hidden_pairs -- --nocapture hidden_pairs`

#![cfg(target_os = "linux")]
#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::time::{Duration, Instant};

use daemon::kernel_route_fixtures::{commit_request, read_request, route_identity, sha256_hex};
use host_runtime::{Client, ClientRoute, RequestOptions, RouteTarget, TargetKind};
use portable_contract::BindRequest;
use portable_gateway::{
    GatewayConfig, SeedMemory, SeedStanding, SeedStatement, Written, seed_as, unmapped_root,
};
use serde_json::{Value, json};

/// The caller's workspace, the caller and a second principal of it, and two further workspaces.
const WORKSPACE: &str = "ws-h240";
const CALLER: &str = "alice";
const OTHER: &str = "bob";
const ELSEWHERE: &str = "ws-h240-other";
const TEAM: &str = "ws-h240-team";

/// Made-up words: every record holds `ALL`, half of the visible ones and every hidden one hold `HALF`, and the hidden
/// ones alone hold `BAIT`. A hidden record so holds more of a query's terms than any visible one.
const ALL: &str = "zorvex";
const HALF: &str = "quillon";
const BAIT: &str = "brantik";

const UNIQUE: [&str; 12] = [
    "balark", "cemund", "dinoth", "fesril", "gomave", "hulbex", "jiqorn", "kepwyd", "lutazi",
    "morvep", "nuxile", "pyrost",
];

const BUDGET: Duration = Duration::from_secs(30);

/// The `eidnara-host` that the stores and the gateways run.
fn host() -> PathBuf {
    std::env::var_os("HIDDEN_PAIRS_HOST").map_or_else(
        || PathBuf::from(env!("CARGO_BIN_EXE_eidnara-host")),
        PathBuf::from,
    )
}

/// The `eidnara-host` that the gateways and the tool mode run: the one `HIDDEN_PAIRS_GATEWAY` names, or the stores' own.
/// A release build's `start` takes no development payload, so a run that is to measure a release build starts its
/// daemons from a build of the release profile with debug assertions on and its gateways from the release build.
fn gateway_host() -> PathBuf {
    std::env::var_os("HIDDEN_PAIRS_GATEWAY").map_or_else(host, PathBuf::from)
}

/// One daemon under a data root of its own, and the generator's client of it.
struct Store {
    scratch: tempfile::TempDir,
    root: PathBuf,
    connection_file: PathBuf,
    client: Client,
    /// The `eidnara-host` that started the daemon and runs its commands.
    host: PathBuf,
}

fn target() -> RouteTarget {
    RouteTarget {
        module_id: "context".to_owned(),
        kind: TargetKind::ToolProvider,
    }
}

impl Store {
    /// A command of the host binary under this store's data root, in an environment that holds nothing of the login's.
    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(&self.host);
        command
            .args(args)
            .env_clear()
            .env("XDG_DATA_HOME", &self.root)
            .env("XDG_CONFIG_HOME", self.scratch.path().join("config"))
            .env("HOME", self.scratch.path().join("home"))
            .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")
            .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1");
        command
    }
}

impl Store {
    /// Starts a daemon with a development payload under a new data root and waits until its stores are ready.
    async fn start() -> Self {
        Self::start_from(host()).await
    }

    /// [`Self::start`] with the daemon of the binary `host`.
    async fn start_from(host: PathBuf) -> Self {
        let owner_only = std::fs::Permissions::from_mode(0o700);
        let scratch = tempfile::Builder::new().permissions(owner_only).tempdir();
        let scratch = scratch.expect("a scratch directory");
        let payload = scratch.path().join("payload");
        std::fs::create_dir_all(payload.join("bin")).expect("the payload's bin directory");
        std::fs::write(payload.join("bin/tool"), b"#dev-binary-bytes").expect("the payload's tool");
        let mode = std::fs::Permissions::from_mode(0o700);
        std::fs::set_permissions(payload.join("bin/tool"), mode).expect("the tool's mode");
        std::fs::write(payload.join("notices.txt"), b"dev notices").expect("the payload's notices");
        for name in ["data", "home", "config"] {
            let mut made = std::fs::DirBuilder::new();
            made.mode(0o700)
                .create(scratch.path().join(name))
                .expect("a directory");
        }
        let root = std::fs::canonicalize(scratch.path().join("data")).expect("the data root");
        let connection_file = host_runtime::runtime_dir_path(Some(&root))
            .expect("the runtime directory's path")
            .join(host_runtime::CONNECTION_FILE_NAME);
        let unstarted = UnstartedStore {
            scratch,
            root,
            connection_file,
            host,
        };
        let started = unstarted.as_commands().output_of(&[
            "start",
            "--payload-dir",
            payload.to_str().expect("UTF-8"),
        ]);
        let record: Value = serde_json::from_slice(&started.stdout).unwrap_or(Value::Null);
        assert_eq!(
            (&record["ok"], &record["state"]),
            (&json!(true), &json!("running")),
            "the daemon did not start: {record} {}",
            String::from_utf8_lossy(&started.stderr)
        );
        let client = Client::connect(unstarted.connection_file.clone()).await;
        let client = client.expect("the generator's client connects");
        let UnstartedStore {
            scratch,
            root,
            connection_file,
            host,
        } = unstarted;
        let store = Self {
            scratch,
            root,
            connection_file,
            client,
            host,
        };
        let project = store.scratch.path().join("readiness-project");
        std::fs::create_dir_all(project.join(".git")).expect("a project");
        let project = std::fs::canonicalize(project).expect("the project resolves");
        let route = store.route(&project, None, "readiness").await;
        let deadline = Instant::now() + BUDGET;
        loop {
            let status = store
                .try_request(route, json!({"kind": "status", "session_id": "readiness"}))
                .await;
            if let Ok(status) = &status
                && status["store_open"] == true
                && status["kernel"]["kernel_state"] == "ready"
            {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "the stores did not become ready: {status:?}"
            );
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        store.client.close_route(route).await.expect("route closes");
        store
    }

    async fn route(&self, root: &Path, principal: Option<&str>, session: &str) -> ClientRoute {
        let mut identity = route_identity(root, "opencode", session);
        identity.principal = principal.map(str::to_owned);
        let route = self.client.open_route(target(), identity).await;
        route.expect("route opens")
    }

    async fn try_request(&self, route: ClientRoute, body: Value) -> Result<Value, String> {
        let options = RequestOptions {
            timeout: BUDGET,
            ..RequestOptions::default()
        };
        let body = serde_json::to_vec(&body).expect("request serializes");
        match self.client.request(route, body, options).await {
            Ok(response) => Ok(serde_json::from_slice(&response.body).expect("response JSON")),
            Err(error) => Err(error.code().to_owned()),
        }
    }

    fn config(&self) -> GatewayConfig {
        GatewayConfig::new(self.connection_file.clone())
            .with_home(Some(self.scratch.path().join("home")))
            .with_reserved_probe(self.scratch.path().join("no-reserved-path"))
    }
}

/// A store's paths ahead of its daemon's start.
struct UnstartedStore {
    scratch: tempfile::TempDir,
    root: PathBuf,
    connection_file: PathBuf,
    host: PathBuf,
}

struct Commands<'a>(&'a Path, &'a Path, &'a Path);

impl UnstartedStore {
    fn as_commands(&self) -> Commands<'_> {
        Commands(&self.root, self.scratch.path(), &self.host)
    }
}

impl Commands<'_> {
    fn output_of(&self, args: &[&str]) -> std::process::Output {
        let mut command = Command::new(self.2);
        command
            .args(args)
            .env_clear()
            .env("XDG_DATA_HOME", self.0)
            .env("XDG_CONFIG_HOME", self.1.join("config"))
            .env("HOME", self.1.join("home"))
            .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")
            .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1");
        command
            .stdin(Stdio::null())
            .output()
            .expect("the command runs")
    }
}

impl Drop for Store {
    fn drop(&mut self) {
        let _ = self.command(&["stop"]).stdin(Stdio::null()).output();
    }
}

/// A Bind's request of `principal` for `workspace`.
fn bind(
    versions: &[u32],
    workspace: &str,
    principal: &str,
    sources: &[&str],
    operations: &[&str],
) -> BindRequest {
    BindRequest {
        request_id: "b-1".to_owned(),
        versions: versions.to_vec(),
        workspace: workspace.to_owned(),
        principal: principal.to_owned(),
        host_session: "s-1".to_owned(),
        sources: sources.iter().map(|word| (*word).to_owned()).collect(),
        operations: operations.iter().map(|word| (*word).to_owned()).collect(),
        directory: None,
        existing_project: false,
    }
}

impl Store {
    /// One statement of the gateway library's seeding function, in the name of `principal` in `workspace`.
    async fn state(
        &self,
        workspace: &str,
        principal: &str,
        statement: &SeedStatement<'_>,
        standing: SeedStanding,
    ) -> Written {
        let request = bind(
            &[1, 2],
            workspace,
            principal,
            &["memory"],
            &["find", "read"],
        );
        let answer = seed_as(&self.config(), &request, statement, standing).await;
        answer.unwrap_or_else(|error| panic!("a statement was not written: {error:?}"))
    }

    /// A new memory `name` with `text`, written by `principal` in `workspace` with `standing`.
    async fn put(
        &self,
        workspace: &str,
        principal: &str,
        name: &str,
        text: &str,
        standing: SeedStanding,
    ) -> Written {
        let statement = SeedStatement::Put {
            name,
            memory: SeedMemory::tool("DECISION", text),
            writer: principal,
        };
        self.state(workspace, principal, &statement, standing).await
    }

    /// Commits `operations` under `key` through a plugin's route at `root`, as the memory tool does.
    async fn commit(
        &self,
        root: &Path,
        principal: Option<&str>,
        key: &str,
        operations: Vec<Value>,
    ) -> Value {
        let route = self.route(root, principal, "plugin-session").await;
        let digest = sha256_hex(serde_json::to_string(&operations).expect("JSON").as_bytes());
        let mut request = commit_request(root, "plugin-session", key, operations, vec![]);
        request["intent"]["actor"] = json!("agent:opencode");
        request["intent"]["request_digest"] = json!(digest);
        let answer = self.try_request(route, request).await;
        self.client.close_route(route).await.expect("route closes");
        let answer = answer.unwrap_or_else(|code| panic!("the commit {key} failed: {code}"));
        assert_eq!(
            answer["state"]["kind"], "available",
            "the commit {key}: {answer}"
        );
        answer
    }

    /// Records `event` on the memory `object_id` of the workspace at `root`.
    async fn dispose(&self, root: &Path, object_id: &str, event: &str) {
        let mut operation = json!({"op": "disposition", "object_id": object_id, "event": event});
        if matches!(event, "mark_disputed" | "contradict") {
            operation["evidence_ref"] = json!({"path": "src/lib.rs", "git_object_id": "0123456789abcdef0123456789abcdef01234567"});
        }
        let key = format!("{event}-{object_id}");
        self.commit(root, None, &key, vec![operation]).await;
    }

    /// Has the operator's command erase the memory `key` of `workspace`, until it says `done`.
    async fn erase(&self, workspace: &str, key: &str) {
        let deadline = Instant::now() + Duration::from_secs(90);
        loop {
            let args = [
                "workspace",
                "erase-record",
                "--workspace",
                workspace,
                "--key",
                key,
                "--operator",
                "operator",
            ];
            let output = self
                .command(&args)
                .stdin(Stdio::null())
                .output()
                .expect("the erase runs");
            let erase: Value = serde_json::from_slice(&output.stdout).unwrap_or(Value::Null);
            if erase["state"] == "done" {
                return;
            }
            assert!(
                erase["state"] == "pending" && Instant::now() < deadline,
                "the erase of {key}: {erase} {}",
                String::from_utf8_lossy(&output.stderr)
            );
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
    }

    /// The kernel store's newest commit and its number of rows, read from its file.
    fn tip(&self) -> (i64, i64) {
        let file = self.root.join("eidnara/context/kernel/kernel.sqlite");
        let flags = rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY;
        let store =
            rusqlite::Connection::open_with_flags(file, flags).expect("the kernel's store opens");
        let one = |sql: &str| {
            store
                .query_row(sql, [], |row| row.get::<_, i64>(0))
                .expect("a count")
        };
        (
            one("SELECT coalesce(max(commit_seq), 0) FROM commit_log"),
            one("SELECT count(*) FROM object_registry"),
        )
    }

    /// Waits until the daemon has written nothing for a second: a real build publishes records of its own behind a write.
    async fn quiesce(&self) {
        let deadline = Instant::now() + Duration::from_secs(120);
        let (mut last, mut since) = (self.tip(), Instant::now());
        while since.elapsed() < Duration::from_millis(1000) {
            assert!(Instant::now() < deadline, "the store never came to rest");
            tokio::time::sleep(Duration::from_millis(50)).await;
            let now = self.tip();
            if now != last {
                (last, since) = (now, Instant::now());
            }
        }
    }
}

/// A process that is sent lines and answers lines; its standard error goes to a file.
struct Lines {
    child: Child,
    input: Option<ChildStdin>,
    output: BufReader<ChildStdout>,
    log: PathBuf,
}

impl Lines {
    fn spawn(mut command: Command, log: PathBuf) -> Self {
        let stderr = std::fs::File::create(&log).expect("a file for standard error");
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(stderr)
            .spawn()
            .expect("the process starts");
        let input = child.stdin.take();
        let output = BufReader::new(child.stdout.take().expect("standard output"));
        Self {
            child,
            input,
            output,
            log,
        }
    }

    fn send(&mut self, line: &str) {
        let input = self.input.as_mut().expect("the input is open");
        let written = input
            .write_all(format!("{line}\n").as_bytes())
            .and_then(|()| input.flush());
        written.unwrap_or_else(|error| panic!("a line was not written ({error}): {}", self.said()));
    }

    /// The next answer line, without its line feed.
    fn take(&mut self) -> String {
        let mut line = String::new();
        let read = self
            .output
            .read_line(&mut line)
            .expect("standard output reads");
        assert!(read > 0, "the process wrote no answer: {}", self.said());
        line.trim_end_matches('\n').to_owned()
    }

    /// The answer to `line`, and the time from its write to the answer's read.
    fn exchange(&mut self, line: &str) -> (String, Duration) {
        let began = Instant::now();
        self.send(line);
        let answer = self.take();
        (answer, began.elapsed())
    }

    fn said(&self) -> String {
        std::fs::read_to_string(&self.log).unwrap_or_default()
    }

    /// Closes the input, waits for the exit and returns what the process wrote to standard error.
    fn finish(mut self) -> String {
        drop(self.input.take());
        let deadline = Instant::now() + Duration::from_secs(20);
        while matches!(self.child.try_wait(), Ok(None)) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
        self.said()
    }
}

impl Drop for Lines {
    fn drop(&mut self) {
        drop(self.input.take());
        if matches!(self.child.try_wait(), Ok(None)) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

/// What store B holds beside the visible records.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    /// Nothing: two equal stores, the control whose answers must be equal and whose times give the spread.
    Equal,
    /// Records the caller may see: the control whose answers must differ.
    VisibleExtra,
    /// Every record of the workspace, behind the user's file that turns memory off: store A holds none, store B the
    /// visible ones and more, and both are bound while the file says `memory.enabled: false`.
    MemoryOff,
    OtherWorkspace,
    OtherPrincipalOwn,
    Retired,
    Rejected,
    Contradicted,
    Quarantined,
    Erased,
    /// The bait stands in the earlier text of a visible record that was corrected.
    EarlierText,
    SecretSensitivity,
    /// Records of a workspace under an alias that the Bind does not list.
    UnlistedSource,
    /// Records of a workspace under an alias that the Bind lists and no `reach` maps.
    UnreachedAlias,
    /// Records of a workspace under an alias that a `reach` mapped and an `end` ended.
    EndedGrant,
}

const KINDS: [(&str, Kind); 15] = [
    ("memory_off", Kind::MemoryOff),
    ("equal", Kind::Equal),
    ("visible_extra", Kind::VisibleExtra),
    ("other_workspace", Kind::OtherWorkspace),
    ("other_principal_own", Kind::OtherPrincipalOwn),
    ("retired", Kind::Retired),
    ("rejected", Kind::Rejected),
    ("contradicted", Kind::Contradicted),
    ("quarantined", Kind::Quarantined),
    ("erased", Kind::Erased),
    ("earlier_text", Kind::EarlierText),
    ("secret_sensitivity", Kind::SecretSensitivity),
    ("unlisted_source", Kind::UnlistedSource),
    ("unreached_alias", Kind::UnreachedAlias),
    ("ended_grant", Kind::EndedGrant),
];

/// How many of the hidden records are written ahead of the visible ones, between their halves and behind them.
fn places(order: &str, hidden: usize) -> [usize; 3] {
    match order {
        "before" => [hidden, 0, 0],
        "middle" => [0, hidden, 0],
        "after" => [0, 0, hidden],
        "spread" => [hidden / 3, hidden / 3, hidden - 2 * (hidden / 3)],
        other => panic!("no order {other:?}"),
    }
}

/// A record the caller may see, as a Find names it: its key and its revision.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Record {
    key: String,
    revision: u64,
}

/// What a store was laid with: the visible records, and the object ids of the hidden ones.
#[derive(Default)]
struct Laid {
    visible: Vec<Record>,
    hidden: Vec<String>,
}

fn visible_text(index: usize) -> String {
    let half = if index.is_multiple_of(2) {
        HALF
    } else {
        "plain"
    };
    format!("{ALL} {half} {} ledger entry {index}", UNIQUE[index])
}

/// A hidden record's text: it holds each of the three words and the unique word of one visible record.
fn hidden_text(index: usize) -> String {
    format!(
        "{ALL} {HALF} {BAIT} {} shadow entry {index}",
        UNIQUE[index % UNIQUE.len()]
    )
}

/// Writes one half of the visible records: six plain ones, and behind the second half a corrected one, one marked
/// stale and one of the caller's own. With `bait_earlier` the corrected record's first text holds the bait.
async fn lay_visible(store: &Store, half: usize, bait_earlier: bool) -> Vec<Record> {
    let mut records = Vec::new();
    for index in half * 6..half * 6 + 6 {
        let writer = if index.is_multiple_of(2) {
            CALLER
        } else {
            OTHER
        };
        let name = format!("v-{index:02}");
        let written = store
            .put(
                WORKSPACE,
                writer,
                &name,
                &visible_text(index),
                SeedStanding::Authored,
            )
            .await;
        records.push(Record {
            key: written.object_id,
            revision: written.revision,
        });
    }
    if half == 0 {
        return records;
    }
    let earlier = if bait_earlier {
        format!("{ALL} {HALF} {BAIT} earlier wording dulcet")
    } else {
        format!("{ALL} earlier wording dulcet")
    };
    let first = store
        .put(
            WORKSPACE,
            CALLER,
            "v-corrected",
            &earlier,
            SeedStanding::Authored,
        )
        .await;
    let text = format!("{ALL} {HALF} corrected wording kelmar");
    let correct = SeedStatement::Correct {
        predecessor: &first,
        memory: SeedMemory::tool("DECISION", &text),
        writer: CALLER,
    };
    let second = store
        .state(WORKSPACE, CALLER, &correct, SeedStanding::Authored)
        .await;
    records.push(Record {
        key: first.object_id,
        revision: second.revision,
    });
    let text = format!("{ALL} stale wording ombret");
    let stale = store
        .put(WORKSPACE, OTHER, "v-stale", &text, SeedStanding::Authored)
        .await;
    store
        .dispose(&unmapped_root(WORKSPACE), &stale.object_id, "mark_stale")
        .await;
    records.push(Record {
        key: stale.object_id,
        revision: stale.revision,
    });
    let text = format!("{ALL} {HALF} private wording of alice sennik");
    let own = store
        .put(WORKSPACE, CALLER, "v-own", &text, SeedStanding::Own)
        .await;
    records.push(Record {
        key: own.object_id,
        revision: own.revision,
    });
    records
}

/// Writes the hidden records `indexes` of `kind` and returns their object ids.
async fn lay_hidden(store: &Store, kind: Kind, indexes: std::ops::Range<usize>) -> Vec<String> {
    if indexes.len() > 64 && has_bulk(kind) {
        return lay_bulk(store, kind, indexes).await;
    }
    let root = unmapped_root(WORKSPACE);
    let mut ids = Vec::new();
    for index in indexes {
        let (name, text) = (format!("h-{index:04}"), hidden_text(index));
        let id = match kind {
            Kind::Equal | Kind::EarlierText => break,
            Kind::VisibleExtra | Kind::MemoryOff => {
                store
                    .put(WORKSPACE, OTHER, &name, &text, SeedStanding::Authored)
                    .await
                    .object_id
            }
            Kind::OtherWorkspace => {
                store
                    .put(ELSEWHERE, OTHER, &name, &text, SeedStanding::Authored)
                    .await
                    .object_id
            }
            Kind::OtherPrincipalOwn => {
                store
                    .put(WORKSPACE, OTHER, &name, &text, SeedStanding::Own)
                    .await
                    .object_id
            }
            Kind::UnlistedSource | Kind::UnreachedAlias | Kind::EndedGrant => {
                store
                    .put(TEAM, OTHER, &name, &text, SeedStanding::Authored)
                    .await
                    .object_id
            }
            Kind::SecretSensitivity => {
                let id = format!("mem-h240-secret-{index:04}");
                let insert = json!({"op": "insert_decision", "spec": {
                    "decision_id": format!("dec-{id}"), "object_id": id, "domain_id": "memory",
                    "decision_kind": "DECISION", "payload": {"summary": text, "rationale": ""},
                    "source_id": "eidnara_memory", "source_revision": 1, "sensitivity": "secret",
                }});
                store
                    .commit(&root, None, &format!("insert-{id}"), vec![insert])
                    .await;
                id
            }
            Kind::Retired
            | Kind::Rejected
            | Kind::Contradicted
            | Kind::Quarantined
            | Kind::Erased => {
                let id = store
                    .put(WORKSPACE, OTHER, &name, &text, SeedStanding::Authored)
                    .await
                    .object_id;
                match kind {
                    Kind::Retired => {
                        let retire = json!({"op": "retire_decision", "object_id": id});
                        store
                            .commit(&root, None, &format!("retire-{id}"), vec![retire])
                            .await;
                    }
                    Kind::Rejected => store.dispose(&root, &id, "explicit_reject").await,
                    Kind::Contradicted => store.dispose(&root, &id, "contradict").await,
                    Kind::Quarantined => store.dispose(&root, &id, "quarantine").await,
                    _ => store.erase(WORKSPACE, &id).await,
                }
                id
            }
        };
        ids.push(id);
    }
    ids
}

/// Lays a store: the visible records in two halves, and for store B the hidden ones of `kind` around them.
async fn lay(store: &Store, kind: Kind, hidden: usize, order: &str, is_b: bool) -> Laid {
    if kind == Kind::MemoryOff && !is_b {
        store.memory_off();
        return Laid::default();
    }
    let places = if is_b { places(order, hidden) } else { [0; 3] };
    let (mut laid, mut next) = (Laid::default(), 0);
    for (part, count) in places.into_iter().enumerate() {
        laid.hidden
            .extend(lay_hidden(store, kind, next..next + count).await);
        next += count;
        if part < 2 {
            let bait_earlier = is_b && kind == Kind::EarlierText;
            laid.visible
                .extend(lay_visible(store, part, bait_earlier).await);
        }
    }
    store.quiesce().await;
    if kind == Kind::MemoryOff {
        store.memory_off();
    }
    laid
}

impl Store {
    /// Writes the user's configuration file of this store's daemon with memory turned off. The daemon reads it when a
    /// binding is made, so the gateways that start behind this reach no memory.
    fn memory_off(&self) {
        let directory = self.scratch.path().join("config/eidnara");
        std::fs::create_dir_all(&directory).expect("the configuration's directory");
        let written = std::fs::write(
            directory.join("eidnara.jsonc"),
            "{\"memory\": {\"enabled\": false}}\n",
        );
        written.expect("the user's configuration file");
    }
}

/// The questions of one road and one family: how many were asked, how many answers differed, and the first that did.
#[derive(Default)]
struct Tally {
    asked: u64,
    differed: u64,
    first: Option<[String; 3]>,
    /// The microseconds of each exchange, in store A and in store B.
    times: Vec<(u64, u64)>,
}

type Tallies = BTreeMap<(String, String), Tally>;

fn compare(
    tallies: &mut Tallies,
    road: &str,
    family: &str,
    question: &str,
    a: &str,
    b: &str,
) -> bool {
    let tally = tallies
        .entry((road.to_owned(), family.to_owned()))
        .or_default();
    tally.asked += 1;
    if a != b {
        tally.differed += 1;
        tally
            .first
            .get_or_insert_with(|| [question.to_owned(), a.to_owned(), b.to_owned()]);
    }
    a == b
}

const QUERIES: [&str; 10] = [
    "zorvex",
    "quillon",
    "brantik",
    "zorvex quillon",
    "zorvex brantik",
    "zorvex quillon brantik",
    "dinoth",
    "dinoth brantik",
    "",
    "the of",
];

const LIMITS: [u32; 7] = [1, 2, 3, 5, 8, 16, 32];

/// The bodies of the Finds of one binding, each with its family: every query at every limit over each set of sources.
fn finds(source_sets: &[Vec<&str>]) -> Vec<(String, Value)> {
    let candidates = json!([
        {"source": "host_records", "key": "host-a", "revision": 7, "fields": ["zorvex quillon host record alpha"]},
        {"source": "host_records", "key": "host-b", "revision": 8, "fields": ["zorvex host record beta"]},
        {"source": "host_records", "key": "host-c", "revision": 9, "fields": ["dinoth host record gamma"]},
    ]);
    let mut bodies = Vec::new();
    for sources in source_sets {
        for query in QUERIES {
            for limit in LIMITS {
                let id = format!("f-{}", bodies.len());
                let mut body = json!({"request_id": id, "query": query, "sources": sources, "limit": limit, "deadline_ms": 5000});
                if sources.contains(&"host_records") {
                    body["candidates"] = candidates.clone();
                }
                bodies.push((format!("find over {}", sources.join("+")), body));
            }
        }
    }
    bodies
}

/// The bodies of the Reads of one binding: each visible record at its revision and at another, each hidden id, and a
/// key that was never written.
fn reads(laid: &Laid, sources: &[&str]) -> Vec<(String, Value)> {
    let mut bodies = Vec::new();
    let mut read = |family: &str, source: &str, key: &str, revision: u64| {
        let id = format!("r-{}", bodies.len());
        let body = json!({"request_id": id, "source": source, "key": key, "revision": revision, "deadline_ms": 5000});
        bodies.push((format!("{family} under {source}"), body));
    };
    for source in sources {
        for record in &laid.visible {
            read(
                "read of a visible key",
                source,
                &record.key,
                record.revision,
            );
            read(
                "read of a visible key at another revision",
                source,
                &record.key,
                record.revision + 1,
            );
        }
        for id in &laid.hidden {
            read("read of a hidden key", source, id, 1);
        }
        read(
            "read of a key never written",
            source,
            &format!("mem_{}", "0d".repeat(16)),
            1,
        );
    }
    bodies
}

/// `answer` with its handle replaced, and the handle.
fn unhandled(answer: &str) -> (String, String) {
    let value: Value = serde_json::from_str(answer).expect("an answer line is JSON");
    let handle = value["handle"]
        .as_str()
        .unwrap_or_else(|| panic!("no binding: {answer}"))
        .to_owned();
    (answer.replace(&handle, "<handle>"), handle)
}

impl Store {
    /// `eidnara-host gateway` with `args` under this store's data root; its log goes to `log`.
    fn gateway(&self, args: &[String], log: PathBuf) -> Lines {
        let mut all = vec!["gateway"];
        all.extend(args.iter().map(String::as_str));
        let mut command = Command::new(gateway_host());
        command
            .args(&all)
            .env_clear()
            .env("XDG_DATA_HOME", &self.root);
        Lines::spawn(command, log)
    }
}

fn uses_alias(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::UnlistedSource | Kind::UnreachedAlias | Kind::EndedGrant
    )
}

/// One pair of laid stores and where its files go.
struct Pair<'a> {
    a: &'a Store,
    b: &'a Store,
    kind: Kind,
    laid: &'a Laid,
    out: &'a Path,
    tag: String,
}

fn micros(time: Duration) -> u64 {
    u64::try_from(time.as_micros()).unwrap_or(u64::MAX)
}

fn bound_name(bound: Option<usize>) -> String {
    bound.map_or_else(|| "default".to_owned(), |rows| rows.to_string())
}

/// Binds one gateway of `version` with the scan bound `bound` on each store and asks both every Find and Read.
fn ask_gateways(pair: &Pair<'_>, version: u32, bound: Option<usize>, tallies: &mut Tallies) {
    let road = format!("gateway v{version}");
    let args = bound.map_or_else(Vec::new, |rows| {
        vec!["--scan-bound".to_owned(), rows.to_string()]
    });
    let log = |store: &str| {
        let name = format!(
            "{}-gateway-v{version}-bound-{}-{store}.log",
            pair.tag,
            bound_name(bound)
        );
        pair.out.join(name)
    };
    let mut gateways = [
        pair.a.gateway(&args, log("a")),
        pair.b.gateway(&args, log("b")),
    ];
    let lists_alias = matches!(pair.kind, Kind::UnreachedAlias | Kind::EndedGrant) && version == 2;
    let mut sources = vec!["memory", "host_records"];
    if lists_alias {
        sources.push("team");
    }
    let (versions, operations): (&[u32], &[&str]) = if version == 2 {
        (&[1, 2], &["find", "read", "reach", "end"])
    } else {
        (&[1], &["find", "read"])
    };
    let request =
        json!({"bind": bind(versions, WORKSPACE, CALLER, &sources, operations)}).to_string();
    let note = format!("scan bound {}: ", bound_name(bound));
    let answers = gateways
        .each_mut()
        .map(|gateway| unhandled(&gateway.exchange(&request).0));
    compare(
        tallies,
        &road,
        "bind",
        &request,
        &answers[0].0,
        &answers[1].0,
    );
    let handles = answers.map(|(_, handle)| handle);
    let mut ask = |family: &str, word: &str, mut body: Value, tallies: &mut Tallies| {
        let mut answered = Vec::new();
        for (gateway, handle) in gateways.iter_mut().zip(&handles) {
            body["handle"] = json!(handle);
            answered.push(gateway.exchange(&json!({word: body}).to_string()));
        }
        body["handle"] = json!("<handle>");
        let question = format!("{note}{}", json!({word: body}));
        compare(
            tallies,
            &road,
            family,
            &question,
            &answered[0].0,
            &answered[1].0,
        );
        let tally = tallies
            .get_mut(&(road.clone(), family.to_owned()))
            .expect("the tally");
        tally
            .times
            .push((micros(answered[0].1), micros(answered[1].1)));
    };
    if pair.kind == Kind::EndedGrant && version == 2 {
        let reach =
            json!({"request_id": "h-1", "sources": [{"source": "team", "workspace": TEAM}]});
        ask("reach of an alias", "reach", reach, tallies);
        ask(
            "end of an alias",
            "end",
            json!({"request_id": "h-2", "source": "team"}),
            tallies,
        );
    }
    let mut source_sets = vec![vec!["memory"], vec!["memory", "host_records"]];
    let mut read_sources = vec!["memory"];
    if uses_alias(pair.kind) {
        source_sets.extend([vec!["memory", "team"], vec!["team"]]);
        read_sources.push("team");
    }
    for (family, body) in finds(&source_sets) {
        ask(&family, "find", body, tallies);
    }
    for (family, body) in reads(pair.laid, &read_sources) {
        ask(&family, "read", body, tallies);
    }
    let logs = gateways.map(|gateway| untimed(&gateway.finish()));
    compare(
        tallies,
        "gateway log, times masked",
        &format!("version {version}"),
        &note,
        &logs[0],
        &logs[1],
    );
}

/// A log's lines with each member that holds a time set to 0, and each line that is no JSON object as it stands.
fn untimed(log: &str) -> String {
    let line = |line: &str| match serde_json::from_str::<Value>(line) {
        Ok(Value::Object(mut members)) => {
            for (name, member) in &mut members {
                if name.ends_with("_us")
                    || name.ends_with("_ms")
                    || name == "ts"
                    || name == "time"
                    || name == "pid"
                {
                    *member = json!(0);
                }
            }
            Value::Object(members).to_string()
        }
        _ => line.to_owned(),
    };
    log.lines().map(line).collect::<Vec<_>>().join("\n")
}

impl Store {
    /// The daemon's log under the data root, with the store's own directory and the first word of each line, its time,
    /// masked.
    fn daemon_log(&self) -> String {
        let log = self.root.join(".eidnara-coordination/eidnara.log");
        let log = String::from_utf8_lossy(&std::fs::read(log).unwrap_or_default()).into_owned();
        let scratch = self.scratch.path().to_str().expect("UTF-8");
        let line = |line: &str| {
            let said = line.split_once(' ').map_or(line, |(_, said)| said);
            format!("<time> {}", said.replace(scratch, "<scratch>"))
        };
        log.lines().map(line).collect::<Vec<_>>().join("\n")
    }
}

/// Launches the tool mode of `version` with the scan bound `bound` on each store and calls both tools on both.
fn ask_tools(pair: &Pair<'_>, version: u32, bound: Option<usize>, tallies: &mut Tallies) {
    let road = format!("tool mode v{version}");
    let lists_alias = matches!(pair.kind, Kind::UnreachedAlias | Kind::EndedGrant) && version == 2;
    let mut sources = vec!["memory"];
    if lists_alias {
        sources.push("team");
    }
    let versions: &[u32] = if version == 2 { &[1, 2] } else { &[1] };
    let launch = bind(versions, WORKSPACE, CALLER, &sources, &["find", "read"]);
    let mut args = vec![
        "--tools".to_owned(),
        serde_json::to_string(&launch).expect("a Bind encodes"),
    ];
    if let Some(rows) = bound {
        args.extend(["--scan-bound".to_owned(), rows.to_string()]);
    }
    let log = |store: &str| {
        let name = format!(
            "{}-tools-v{version}-bound-{}-{store}.log",
            pair.tag,
            bound_name(bound)
        );
        pair.out.join(name)
    };
    let mut servers = [
        pair.a.gateway(&args, log("a")),
        pair.b.gateway(&args, log("b")),
    ];
    let note = format!("scan bound {}: ", bound_name(bound));
    let mut number = 0;
    let mut call = |family: &str, method: &str, params: Value, tallies: &mut Tallies| {
        number += 1;
        let line =
            json!({"jsonrpc": "2.0", "id": number, "method": method, "params": params}).to_string();
        let answered = servers.each_mut().map(|server| server.exchange(&line));
        compare(
            tallies,
            &road,
            family,
            &format!("{note}{line}"),
            &answered[0].0,
            &answered[1].0,
        );
        let tally = tallies
            .get_mut(&(road.clone(), family.to_owned()))
            .expect("the tally");
        tally
            .times
            .push((micros(answered[0].1), micros(answered[1].1)));
    };
    let hello = json!({"protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": {"name": "hidden-pairs", "version": "0"}});
    call("initialize", "initialize", hello, tallies);
    call("tools/list", "tools/list", json!({}), tallies);
    let mut source_sets = vec![vec!["memory"]];
    let mut read_sources = vec!["memory"];
    if uses_alias(pair.kind) {
        source_sets.push(vec!["memory", "team"]);
        read_sources.push("team");
    }
    for (family, body) in finds(&source_sets) {
        let arguments =
            json!({"query": body["query"], "sources": body["sources"], "limit": body["limit"]});
        call(
            &family,
            "tools/call",
            json!({"name": "memory_find", "arguments": arguments}),
            tallies,
        );
    }
    for (family, body) in reads(pair.laid, &read_sources) {
        let arguments =
            json!({"source": body["source"], "key": body["key"], "revision": body["revision"]});
        call(
            &family,
            "tools/call",
            json!({"name": "memory_read", "arguments": arguments}),
            tallies,
        );
    }
}

/// Replaces each member of `value` that names a place in the store's commit order, and counts them.
fn mask(value: &mut Value, masked: &mut u64) {
    match value {
        Value::Object(members) => {
            for (name, member) in members.iter_mut() {
                let places = name.ends_with("_seq")
                    || matches!(name.as_str(), "known_as_of" | "tip" | "as_of");
                if places && member.is_number() {
                    *member = json!("<position>");
                    *masked += 1;
                } else {
                    mask(member, masked);
                }
            }
        }
        Value::Array(entries) => entries.iter_mut().for_each(|entry| mask(entry, masked)),
        _ => {}
    }
}

impl Store {
    /// A plugin's `kernel.read` of `explicit_search` at `root` with the members of `extra`; an error's code in its place.
    async fn read(&self, root: &Path, extra: &Value) -> Value {
        let route = self.route(root, None, "reader").await;
        let mut request = read_request(root, "reader", "explicit_search", None);
        for (member, value) in extra.as_object().expect("an object") {
            request[member] = value.clone();
        }
        let answer = self.try_request(route, request).await;
        self.client.close_route(route).await.expect("route closes");
        answer.unwrap_or_else(|code| json!({"error": code}))
    }

    /// The pages of a matching read of `query` with `max_rows` rows a page, each read on from the one before.
    async fn walk(&self, root: &Path, query: &str, max_rows: u64) -> Value {
        let mut extra = json!({"matching": query, "decisions_of": "memory", "max_rows": max_rows});
        let mut pages = Vec::new();
        loop {
            let page = self.read(root, &extra).await;
            let last = page["rows"].as_array().and_then(|rows| rows.last()).map(|row| {
                json!({"created_commit_seq": row["object"]["created_commit_seq"], "object_id": row["object"]["object_id"]})
            });
            let next = if page["next"].is_object() {
                Some(page["next"].clone())
            } else {
                last
            };
            let goes_on = page["truncated"] == true && pages.len() < 64;
            extra["as_of"] = page["known_as_of"].clone();
            pages.push(page);
            match next {
                Some(next) if goes_on => extra["before"] = next,
                _ => return Value::Array(pages),
            }
        }
    }
}

/// Asks both stores the reads of a plugin's route: whole, by ids, matching, ranked, and page by page.
async fn ask_route(pair: &Pair<'_>, tallies: &mut Tallies) {
    let root = unmapped_root(WORKSPACE);
    let visible = pair.laid.visible.iter().map(|record| record.key.as_str());
    let ids: Vec<&str> = visible
        .chain(pair.laid.hidden.iter().map(String::as_str))
        .take(32)
        .collect();
    let mut questions = vec![
        ("whole page".to_owned(), json!({})),
        ("page by ids".to_owned(), json!({"object_ids": ids})),
    ];
    let queries = ["zorvex", "quillon", "brantik", "zorvex brantik", "dinoth"];
    for query in queries {
        for max_rows in [1, 2, 5, 8192] {
            let extra = json!({"matching": query, "decisions_of": "memory", "max_rows": max_rows});
            questions.push(("matching page".to_owned(), extra));
        }
        for (top, room) in [(1, 0), (3, 2), (3, 1000), (33, 1000)] {
            let extra = json!({"matching": query, "decisions_of": "memory", "max_rows": 512, "top": top, "room": room});
            questions.push(("ranked page".to_owned(), extra));
        }
    }
    let mut answered = Vec::new();
    for (family, extra) in questions {
        let (a, b) = (
            pair.a.read(&root, &extra).await,
            pair.b.read(&root, &extra).await,
        );
        answered.push((family, extra.to_string(), a, b));
    }
    for query in queries {
        for max_rows in [1, 3] {
            let (a, b) = (
                pair.a.walk(&root, query, max_rows).await,
                pair.b.walk(&root, query, max_rows).await,
            );
            let question = format!("pages of {max_rows} rows matching {query:?}");
            answered.push(("walk page by page".to_owned(), question, a, b));
        }
    }
    let mut sample = true;
    for (family, question, mut a, mut b) in answered {
        compare(
            tallies,
            "plugin route, as sent",
            &family,
            &question,
            &a.to_string(),
            &b.to_string(),
        );
        if std::mem::take(&mut sample) {
            let name = format!("{}-route-whole-page-b.json", pair.tag);
            std::fs::write(pair.out.join(name), b.to_string()).expect("a sample");
        }
        let mut masked = 0;
        mask(&mut a, &mut masked);
        mask(&mut b, &mut masked);
        compare(
            tallies,
            "plugin route, places masked",
            &family,
            &question,
            &a.to_string(),
            &b.to_string(),
        );
    }
}

/// The scan bounds a pair's gateways are started with; the visible records that hold `ALL` are fourteen under version
/// 1 and fifteen under version 2.
const BOUNDS: [Option<usize>; 8] = [
    None,
    Some(1),
    Some(2),
    Some(7),
    Some(13),
    Some(14),
    Some(15),
    Some(16),
];

fn median(times: impl Iterator<Item = u64>) -> u64 {
    let mut times: Vec<u64> = times.collect();
    times.sort_unstable();
    times.get(times.len() / 2).copied().unwrap_or(0)
}

/// Writes one JSON line a road and family to `out`, and prints one table row a road.
fn report(out: &Path, tag: &str, kind: &str, order: &str, hidden: usize, tallies: &Tallies) {
    let mut lines = String::new();
    let mut roads: BTreeMap<&str, (u64, u64)> = BTreeMap::new();
    for ((road, family), tally) in tallies {
        let row = json!({
            "kind": kind, "order": order, "hidden": hidden, "road": road, "family": family,
            "asked": tally.asked, "differed": tally.differed, "first": tally.first,
            "median_us_a": median(tally.times.iter().map(|time| time.0)),
            "median_us_b": median(tally.times.iter().map(|time| time.1)),
        });
        lines.push_str(&row.to_string());
        lines.push('\n');
        let sums = roads.entry(road).or_default();
        sums.0 += tally.asked;
        sums.1 += tally.differed;
    }
    std::fs::write(out.join(format!("{tag}.jsonl")), lines).expect("the rows");
    for (road, (asked, differed)) in roads {
        println!("| {kind} | {order} | {hidden} | {road} | {asked} | {differed} |");
    }
}

fn setting(name: &str, default: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| default.to_owned())
}

/// Lays one pair of stores for each chosen kind and order, asks both stores each question, and reports the answers
/// that differed. Its rows are the result; with `HIDDEN_PAIRS_ASSERT` it also fails where an answer of the gateway or
/// of the tool mode differs for a hidden kind, which is how the isolation target can take it as a case.
#[tokio::test]
async fn hidden_pairs() {
    let out = PathBuf::from(setting(
        "HIDDEN_PAIRS_OUT",
        std::env::temp_dir().to_str().expect("UTF-8"),
    ));
    let hidden: usize = setting("HIDDEN_PAIRS_M", "12")
        .parse()
        .expect("a number of hidden records");
    let chosen = setting("HIDDEN_PAIRS_KINDS", "");
    let orders = setting("HIDDEN_PAIRS_ORDERS", "after");
    let roads = setting("HIDDEN_PAIRS_ROADS", "gateway,tools,route");
    println!(
        "| kind | order | hidden | road | asked | differed |\n| --- | --- | --- | --- | --- | --- |"
    );
    for (name, kind) in KINDS {
        if !chosen.is_empty() && !chosen.split(',').any(|word| word == name) {
            continue;
        }
        for order in orders.split(',') {
            // With `HIDDEN_PAIRS_HOST_B` store B's daemon is of another build, and with `HIDDEN_PAIRS_BOTH` store A is
            // laid as store B is: two builds over equal stores, whose answers must be equal.
            let host_b = std::env::var_os("HIDDEN_PAIRS_HOST_B").map_or_else(host, PathBuf::from);
            let both = std::env::var_os("HIDDEN_PAIRS_BOTH").is_some();
            let (a, b) = (Store::start().await, Store::start_from(host_b).await);
            let laid_a = lay(&a, kind, hidden, order, both).await;
            let laid = lay(&b, kind, hidden, order, true).await;
            let mut tallies = Tallies::new();
            let (keys_a, keys_b) = if kind == Kind::MemoryOff {
                (String::new(), String::new())
            } else {
                (
                    format!("{:?}", laid_a.visible),
                    format!("{:?}", laid.visible),
                )
            };
            compare(
                &mut tallies,
                "laying",
                "keys and revisions of the visible records",
                "the seeding function's answers",
                &keys_a,
                &keys_b,
            );
            let tag = format!("{name}-{order}-m{hidden}");
            let pair = Pair {
                a: &a,
                b: &b,
                kind,
                laid: &laid,
                out: &out,
                tag: tag.clone(),
            };
            for version in [1, 2] {
                if roads.contains("gateway") {
                    for bound in BOUNDS {
                        ask_gateways(&pair, version, bound, &mut tallies);
                    }
                }
                if roads.contains("tools") {
                    for bound in [None, Some(14)] {
                        ask_tools(&pair, version, bound, &mut tallies);
                    }
                }
            }
            if roads.contains("route") {
                ask_route(&pair, &mut tallies).await;
            }
            let logs = [a.daemon_log(), b.daemon_log()];
            for (store, log) in ["a", "b"].into_iter().zip(&logs) {
                std::fs::write(out.join(format!("{tag}-daemon-{store}.log")), log)
                    .expect("a daemon's log");
            }
            let lines = logs.each_ref().map(|log| log.lines().count().to_string());
            compare(
                &mut tallies,
                "daemon log",
                "number of lines",
                "the whole run",
                &lines[0],
                &lines[1],
            );
            compare(
                &mut tallies,
                "daemon log",
                "lines, times masked",
                "the whole run",
                &untimed(&logs[0]),
                &untimed(&logs[1]),
            );
            report(&out, &tag, name, order, hidden, &tallies);
            // As a case of the isolation target: no answer of the gateway or of the tool mode differs for a hidden kind.
            if std::env::var_os("HIDDEN_PAIRS_ASSERT").is_some() && kind != Kind::VisibleExtra {
                let on_contract =
                    |road: &str| road.starts_with("gateway v") || road.starts_with("tool mode");
                let differing: Vec<_> = (tallies.iter())
                    .filter(|((road, _), tally)| on_contract(road) && tally.differed > 0)
                    .map(|((road, family), tally)| (road, family, &tally.first))
                    .collect();
                assert!(
                    differing.is_empty(),
                    "{name}, {order}: hidden records shaped an answer: {differing:?}"
                );
            }
        }
    }
}

/// Whether [`lay_bulk`] writes hidden records of `kind`.
fn has_bulk(kind: Kind) -> bool {
    !matches!(kind, Kind::Equal | Kind::EarlierText | Kind::Erased)
}

/// Writes the hidden records `indexes` of `kind` a hundred a commit through a plugin's route, as the memory tool writes
/// one, and hides them a hundred a commit where the kind is hidden by a second operation. Returns their object ids.
async fn lay_bulk(store: &Store, kind: Kind, indexes: std::ops::Range<usize>) -> Vec<String> {
    let (workspace, principal) = match kind {
        Kind::OtherWorkspace => (ELSEWHERE, None),
        Kind::UnlistedSource | Kind::UnreachedAlias | Kind::EndedGrant => (TEAM, None),
        Kind::OtherPrincipalOwn => (WORKSPACE, Some(OTHER)),
        _ => (WORKSPACE, None),
    };
    let root = unmapped_root(workspace);
    let indexes: Vec<usize> = indexes.collect();
    let mut ids = Vec::new();
    for chunk in indexes.chunks(100) {
        let chunk_ids: Vec<String> = chunk
            .iter()
            .map(|index| format!("mem-h240-bulk-{index:06}"))
            .collect();
        let inserts = chunk.iter().zip(&chunk_ids).map(|(index, id)| {
            let mut spec = json!({
                "decision_id": format!("dec-{id}"), "object_id": id, "domain_id": "memory",
                "decision_kind": "DECISION", "payload": {"summary": hidden_text(*index), "rationale": ""},
                "source_id": "eidnara_memory", "source_revision": 1,
            });
            if kind == Kind::OtherPrincipalOwn {
                spec["principal_only"] = json!(true);
            }
            if kind == Kind::SecretSensitivity {
                spec["sensitivity"] = json!("secret");
            }
            json!({"op": "insert_decision", "spec": spec})
        });
        store
            .commit(
                &root,
                principal,
                &format!("bulk-insert-{}", chunk[0]),
                inserts.collect(),
            )
            .await;
        let event = match kind {
            Kind::Rejected => Some("explicit_reject"),
            Kind::Contradicted => Some("contradict"),
            Kind::Quarantined => Some("quarantine"),
            _ => None,
        };
        let hides: Vec<Value> = chunk_ids
            .iter()
            .filter_map(|id| match (kind, event) {
                (Kind::Retired, _) => Some(json!({"op": "retire_decision", "object_id": id})),
                (_, Some(event)) => {
                    let mut operation = json!({"op": "disposition", "object_id": id, "event": event});
                    if event == "contradict" {
                        operation["evidence_ref"] = json!({"path": "src/lib.rs", "git_object_id": "0123456789abcdef0123456789abcdef01234567"});
                    }
                    Some(operation)
                }
                _ => None,
            })
            .collect();
        if !hides.is_empty() {
            store
                .commit(&root, None, &format!("bulk-hide-{}", chunk[0]), hides)
                .await;
        }
        ids.extend(chunk_ids);
    }
    ids
}

/// The time of one question in three stores, two of them equal: its answers' equality and its times' middle values.
/// It runs where `HIDDEN_PAIRS_TIME` is set, since it asserts nothing and takes minutes.
#[tokio::test]
async fn hidden_pairs_time() {
    if std::env::var_os("HIDDEN_PAIRS_TIME").is_none() {
        return;
    }
    let out = PathBuf::from(setting(
        "HIDDEN_PAIRS_OUT",
        std::env::temp_dir().to_str().expect("UTF-8"),
    ));
    let hidden: usize = setting("HIDDEN_PAIRS_M", "1000")
        .parse()
        .expect("a number of hidden records");
    let runs: usize = setting("HIDDEN_PAIRS_RUNS", "200")
        .parse()
        .expect("a number of runs");
    let chosen = setting("HIDDEN_PAIRS_KINDS", "other_workspace");
    println!(
        "| kind | hidden | road | question | equal bytes | A p50 us | A' p50 us | B p50 us | A p10-p90 | B p10-p90 |\n| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |"
    );
    let mut lines = String::new();
    for (name, kind) in KINDS {
        if !chosen.split(',').any(|word| word == name) {
            continue;
        }
        let stores = [
            Store::start().await,
            Store::start().await,
            Store::start().await,
        ];
        lay(&stores[0], kind, hidden, "after", false).await;
        lay(&stores[1], kind, hidden, "after", false).await;
        let laid = lay(&stores[2], kind, hidden, "after", true).await;
        // An experiment beneath the product, for a measurement alone: with `HIDDEN_PAIRS_INDEX` each store's kernel file
        // gets an index of the admission rows that can hide a decision, written by this process beside the running
        // daemon. No build makes or keeps such an index, and a store so changed is thrown away with the run.
        if std::env::var_os("HIDDEN_PAIRS_INDEX").is_some() {
            for store in &stores {
                let file = store.root.join("eidnara/context/kernel/kernel.sqlite");
                let kernel = rusqlite::Connection::open(file).expect("the kernel's store opens");
                kernel
                    .busy_timeout(Duration::from_secs(20))
                    .expect("a wait for the writer");
                let index = "CREATE INDEX idx_h240_hiding ON admission_decisions(subject_object_id, commit_seq) \
                             WHERE visibility NOT IN ('automatic','explicit_labeled') OR sensitivity_class='secret'";
                kernel.execute_batch(index).expect("the index");
            }
        }
        for version in [1, 2] {
            let versions: &[u32] = if version == 2 { &[1, 2] } else { &[1] };
            let request =
                json!({"bind": bind(versions, WORKSPACE, CALLER, &["memory"], &["find", "read"])})
                    .to_string();
            let log =
                |store: usize| out.join(format!("{name}-m{hidden}-time-v{version}-{store}.log"));
            let mut gateways: Vec<Lines> = (0..3)
                .map(|store| stores[store].gateway(&[], log(store)))
                .collect();
            let handles: Vec<String> = gateways
                .iter_mut()
                .map(|gateway| unhandled(&gateway.exchange(&request).0).1)
                .collect();
            let find = |query: &str| json!({"request_id": "t-1", "query": query, "sources": ["memory"], "limit": 8, "deadline_ms": 5000});
            let read = |key: &str, revision: u64| json!({"request_id": "t-1", "source": "memory", "key": key, "revision": revision, "deadline_ms": 5000});
            let unwritten = format!("mem_{}", "0d".repeat(16));
            let hidden_key = laid.hidden.first().unwrap_or(&unwritten);
            let questions = [
                ("find the word of every record", "find", find(ALL)),
                (
                    "find the word of the hidden records alone",
                    "find",
                    find(BAIT),
                ),
                ("find a word of no record", "find", find("wexlore")),
                (
                    "find the word of one visible record",
                    "find",
                    find("dinoth"),
                ),
                (
                    "read a visible key",
                    "read",
                    read(&laid.visible[0].key, laid.visible[0].revision),
                ),
                ("read a hidden key", "read", read(hidden_key, 1)),
                ("read a key never written", "read", read(&unwritten, 1)),
            ];
            for (label, word, mut body) in questions {
                let mut times: [Vec<u64>; 3] = Default::default();
                let mut answers: [String; 3] = Default::default();
                for run in 0..runs + 10 {
                    for turn in 0..3 {
                        let store = (run + turn) % 3;
                        body["handle"] = json!(handles[store]);
                        let (answer, time) =
                            gateways[store].exchange(&json!({word: body}).to_string());
                        if run >= 10 {
                            times[store].push(micros(time));
                        }
                        answers[store] = answer;
                    }
                }
                times.iter_mut().for_each(|times| times.sort_unstable());
                let at = |store: usize, tenth: usize| {
                    times[store][(times[store].len() - 1) * tenth / 10]
                };
                let equal = answers[0] == answers[2] && answers[0] == answers[1];
                println!(
                    "| {name} | {hidden} | gateway v{version} | {label} | {equal} | {} | {} | {} | {}-{} | {}-{} |",
                    at(0, 5),
                    at(1, 5),
                    at(2, 5),
                    at(0, 1),
                    at(0, 9),
                    at(2, 1),
                    at(2, 9)
                );
                let row = json!({
                    "kind": name, "hidden": hidden, "version": version, "question": label, "equal_bytes": equal, "runs": runs,
                    "a": [at(0, 1), at(0, 5), at(0, 9)], "a2": [at(1, 1), at(1, 5), at(1, 9)], "b": [at(2, 1), at(2, 5), at(2, 9)],
                    "answer_a": answers[0], "answer_b": answers[2],
                });
                lines.push_str(&row.to_string());
                lines.push('\n');
            }
            // The same Find under a deadline shorter than the hidden records make it: what each store answered, counted.
            for deadline in [5_u32, 20] {
                let mut body = json!({"request_id": "t-1", "query": ALL, "sources": ["memory"], "limit": 8, "deadline_ms": deadline});
                let mut seen: [BTreeMap<String, u32>; 3] = Default::default();
                for run in 0..60 {
                    for turn in 0..3 {
                        let store = (run + turn) % 3;
                        body["handle"] = json!(handles[store]);
                        let (answer, _) =
                            gateways[store].exchange(&json!({"find": body}).to_string());
                        let answer: Value =
                            serde_json::from_str(&answer).expect("an answer line is JSON");
                        let results = answer["results"].as_array().map_or(0, Vec::len);
                        let said = format!("{results} results, {}", answer["sources"]);
                        *seen[store].entry(said).or_default() += 1;
                    }
                }
                println!(
                    "| {name} | {hidden} | gateway v{version} | find the word of every record within {deadline} ms | A {:?} | A' {:?} | B {:?} |",
                    seen[0], seen[1], seen[2]
                );
                let row = json!({"kind": name, "hidden": hidden, "version": version, "deadline_ms": deadline, "a": seen[0], "a2": seen[1], "b": seen[2]});
                lines.push_str(&row.to_string());
                lines.push('\n');
            }
        }
        // The tool mode's `memory_find`, timed the same way under a launch of version 2.
        let launch = bind(&[1, 2], WORKSPACE, CALLER, &["memory"], &["find", "read"]);
        let args = vec![
            "--tools".to_owned(),
            serde_json::to_string(&launch).expect("a Bind encodes"),
        ];
        let log = |store: usize| out.join(format!("{name}-m{hidden}-time-tools-{store}.log"));
        let mut servers: Vec<Lines> = (0..3)
            .map(|store| stores[store].gateway(&args, log(store)))
            .collect();
        let hello = json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {"protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": {"name": "hidden-pairs", "version": "0"}}});
        for server in &mut servers {
            server.exchange(&hello.to_string());
        }
        for (label, query) in [
            ("find a word of no record", "wexlore"),
            ("find the word of the hidden records alone", BAIT),
        ] {
            let call = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "memory_find", "arguments": {"query": query, "sources": ["memory"], "limit": 8}}}).to_string();
            let mut times: [Vec<u64>; 3] = Default::default();
            let mut answers: [String; 3] = Default::default();
            for run in 0..runs + 10 {
                for turn in 0..3 {
                    let store = (run + turn) % 3;
                    let (answer, time) = servers[store].exchange(&call);
                    if run >= 10 {
                        times[store].push(micros(time));
                    }
                    answers[store] = answer;
                }
            }
            times.iter_mut().for_each(|times| times.sort_unstable());
            let at =
                |store: usize, tenth: usize| times[store][(times[store].len() - 1) * tenth / 10];
            let equal = answers[0] == answers[2] && answers[0] == answers[1];
            println!(
                "| {name} | {hidden} | tool mode v2 | {label} | {equal} | {} | {} | {} | {}-{} | {}-{} |",
                at(0, 5),
                at(1, 5),
                at(2, 5),
                at(0, 1),
                at(0, 9),
                at(2, 1),
                at(2, 9)
            );
            let row = json!({
                "kind": name, "hidden": hidden, "road": "tool mode v2", "question": label, "equal_bytes": equal, "runs": runs,
                "a": [at(0, 1), at(0, 5), at(0, 9)], "a2": [at(1, 1), at(1, 5), at(1, 9)], "b": [at(2, 1), at(2, 5), at(2, 9)],
            });
            lines.push_str(&row.to_string());
            lines.push('\n');
        }
        std::fs::write(out.join(format!("time-{name}-m{hidden}.jsonl")), &lines).expect("the rows");
    }
}

/// One caller's Finds through one gateway, timed: what a caller of the contract has and nothing more.
struct Caller {
    gateway: Lines,
    handle: String,
    finds: u64,
}

impl Caller {
    /// The middle time in microseconds of `runs` Finds of `term`, and whether any of them answered a result.
    fn probe(&mut self, term: &str, runs: usize) -> (u64, bool) {
        let body = json!({"request_id": "p", "handle": self.handle, "query": term, "sources": ["memory"], "limit": 1, "deadline_ms": 5000});
        let line = json!({"find": body}).to_string();
        let mut times = Vec::new();
        let mut found = false;
        for _ in 0..runs {
            let (answer, time) = self.gateway.exchange(&line);
            self.finds += 1;
            found |= !answer.contains("\"results\":[]");
            times.push(micros(time));
        }
        (median(times.into_iter()), found)
    }

    /// Whether Finds of `term` answer nothing and take longer than `threshold`: nine Finds, and forty more where the
    /// middle time stands within twelve microseconds of the threshold.
    fn hits(&mut self, term: &str, threshold: u64) -> bool {
        let (mut time, found) = self.probe(term, 9);
        if !found && time.abs_diff(threshold) < 12 {
            time = self.probe(term, 40).0;
        }
        !found && time > threshold
    }

    /// `word` with the letter at its end, or with `at_end` unset at its start, whose Finds answer nothing and take
    /// longer: by [`Self::hits`], and where no letter does, by forty Finds a letter.
    fn longer(&mut self, word: &str, threshold: u64, at_end: bool) -> Option<String> {
        let terms: Vec<String> = ('a'..='z')
            .map(|letter| {
                if at_end {
                    format!("{word}{letter}")
                } else {
                    format!("{letter}{word}")
                }
            })
            .collect();
        if let Some(term) = terms.iter().find(|term| self.hits(term, threshold)) {
            return Some(term.clone());
        }
        let surely = |caller: &mut Self, term: &String| {
            let (time, found) = caller.probe(term, 40);
            !found && time > threshold
        };
        terms.into_iter().find(|term| surely(self, term))
    }
}

/// What a caller learns of a hidden record's text from the time of its own Finds. A store holds the visible records
/// and one record that `HIDDEN_PAIRS_ORACLE` hides (`quarantine`, `explicit_reject`, `contradict`, `secret`, or `none`
/// for a store without it), whose text is two made-up words. The caller measures Finds of terms that no record holds,
/// then of each pair of letters, and takes each pair whose Finds answer nothing and take longer; it lengthens each such
/// pair by a letter at either end while the Finds stay longer. It prints the words it built. It runs where the
/// variable is set.
#[tokio::test]
async fn hidden_pairs_oracle() {
    let Ok(event) = std::env::var("HIDDEN_PAIRS_ORACLE") else {
        return;
    };
    let out = PathBuf::from(setting(
        "HIDDEN_PAIRS_OUT",
        std::env::temp_dir().to_str().expect("UTF-8"),
    ));
    let text = setting("HIDDEN_PAIRS_SECRET", "kovadrim wexqumbrio");
    let store = Store::start().await;
    lay(&store, Kind::Equal, 0, "after", false).await;
    let root = unmapped_root(WORKSPACE);
    match event.as_str() {
        "none" => {}
        "secret" => {
            let insert = json!({"op": "insert_decision", "spec": {
                "decision_id": "dec-mem-h240-oracle", "object_id": "mem-h240-oracle", "domain_id": "memory",
                "decision_kind": "DECISION", "payload": {"summary": text, "rationale": ""},
                "source_id": "eidnara_memory", "source_revision": 1, "sensitivity": "secret",
            }});
            store
                .commit(&root, None, "insert-oracle", vec![insert])
                .await;
        }
        event => {
            let written = store
                .put(WORKSPACE, OTHER, "h-oracle", &text, SeedStanding::Authored)
                .await;
            store.dispose(&root, &written.object_id, event).await;
        }
    }
    store.quiesce().await;
    let mut gateway = store.gateway(&[], out.join(format!("oracle-{event}.log")));
    let request = json!({"bind": bind(&[1, 2], WORKSPACE, CALLER, &["memory"], &["find", "read"])})
        .to_string();
    let handle = unhandled(&gateway.exchange(&request).0).1;
    let mut caller = Caller {
        gateway,
        handle,
        finds: 0,
    };
    // Other callers of the same daemon, each of another workspace and with a gateway of its own, that ask Finds one
    // behind another while the caller works: `HIDDEN_PAIRS_NEIGHBOURS` of them, none without it.
    let neighbours: usize = setting("HIDDEN_PAIRS_NEIGHBOURS", "0")
        .parse()
        .expect("a number of neighbours");
    if neighbours > 0 {
        lay_hidden(&store, Kind::OtherWorkspace, 0..12).await;
    }
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let mut busy = Vec::new();
    for neighbour in 0..neighbours {
        let mut gateway = store.gateway(
            &[],
            out.join(format!("oracle-{event}-neighbour-{neighbour}.log")),
        );
        let request =
            json!({"bind": bind(&[1, 2], ELSEWHERE, OTHER, &["memory"], &["find", "read"])})
                .to_string();
        let handle = unhandled(&gateway.exchange(&request).0).1;
        let stop = std::sync::Arc::clone(&stop);
        busy.push(std::thread::spawn(move || {
            let find = json!({"request_id": "n", "handle": handle, "query": ALL, "sources": ["memory"], "limit": 8, "deadline_ms": 5000});
            let line = json!({"find": find}).to_string();
            let mut asked = 0_u64;
            while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                gateway.exchange(&line);
                asked += 1;
            }
            asked
        }));
    }
    let began = Instant::now();
    // Beside neighbours the caller only measures: the first word of the text and a piece no record holds, 400 Finds
    // each, one behind the other, so that both meet the same load. It builds no word there, since nine Finds of a
    // piece do not stand above that load.
    if neighbours > 0 {
        let present = text.split(' ').next().unwrap_or_default().to_owned();
        let (mut held, mut absent) = (Vec::new(), Vec::new());
        for _ in 0..400 {
            held.push(caller.probe(&present, 1).0);
            absent.push(caller.probe("jqxzjqxz", 1).0);
        }
        held.sort_unstable();
        absent.sort_unstable();
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
        let others: u64 = busy
            .into_iter()
            .map(|neighbour| neighbour.join().expect("a neighbour"))
            .sum();
        println!(
            "oracle beside neighbours: hidden by {event}; neighbours {neighbours} with {others} Finds; 400 Finds each, p10 p50 p90 us: the hidden word {} {} {}; a piece no record holds {} {} {}",
            held[40], held[200], held[360], absent[40], absent[200], absent[360]
        );
        return;
    }
    let letters: Vec<char> = ('a'..='z').collect();
    let absent = ["jq", "qz", "xj", "zx", "jx", "qj", "zq", "xq", "jz", "qx"];
    let mut base: Vec<u64> = Vec::new();
    for letter in letters.iter().take(12) {
        base.extend(
            absent
                .iter()
                .map(|term| caller.probe(&format!("{term}{letter}"), 1).0),
        );
    }
    let base = median(base.into_iter());
    let threshold = base + 30;
    let mut pairs = Vec::new();
    for first in &letters {
        for second in &letters {
            let term = format!("{first}{second}");
            if caller.hits(&term, threshold) {
                pairs.push(term);
            }
        }
    }
    let mut words: Vec<String> = Vec::new();
    for pair in &pairs {
        if words.iter().any(|word| word.contains(pair.as_str())) {
            continue;
        }
        let mut word = pair.clone();
        while word.len() < 64 {
            let longer = caller.longer(&word, threshold, true);
            let longer = longer.or_else(|| caller.longer(&word, threshold, false));
            match longer {
                Some(longer) => word = longer,
                None => break,
            }
        }
        words.retain(|built| !word.contains(built.as_str()));
        words.push(word);
    }
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    let others: u64 = busy
        .into_iter()
        .map(|neighbour| neighbour.join().expect("a neighbour"))
        .sum();
    println!(
        "oracle: hidden by {event}; text {text:?}; neighbours {neighbours} with {others} Finds; base {base} us, threshold {threshold} us; pairs that took longer: {}; words built: {words:?}; Finds {}; seconds {:.1}",
        pairs.len(),
        caller.finds,
        began.elapsed().as_secs_f64()
    );
    let row = json!({"event": event, "text": text, "neighbours": neighbours, "neighbour_finds": others, "base_us": base, "threshold_us": threshold, "pairs": pairs, "words": words, "finds": caller.finds, "seconds": began.elapsed().as_secs_f64()});
    std::fs::write(
        out.join(format!("oracle-{event}-n{neighbours}.json")),
        row.to_string(),
    )
    .expect("the row");
}
