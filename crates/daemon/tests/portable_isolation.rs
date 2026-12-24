//! The owner's isolation test set against the build as it stands: two users, two overlapping teams, two
//! organizations, a shared project, a revoked membership, and two organizations with identical resource names,
//! project paths and session identifiers. A prototype of the outside seat h95. The six cases and the price test
//! need no change of a product path; the bindings test runs the branch's prototype of several bindings on one
//! gateway, and on a build without it says so and runs nothing.
//!
//! Each test builds one case as far as a host can express it today: through the members of Bind (`workspace`,
//! `principal`, `host_session`, `directory` with `existing_project`) and through a data root of its own for a
//! daemon. A reader is an `eidnara-host gateway` process that is sent request lines, as a host sends them. A
//! writer is the gateway library's `seed`, bound as the writing principal and named as the commit's actor, or a
//! route at a project's root with the harness `opencode`, as a plugin's memory tool writes. Version 1 of the
//! contract defines no write, so these two are the writes a host has.
//!
//! Every probe asserts the answer of the build at the commit the branch was cut from, so a test fails when an
//! answer changes, and prints one row: the probe, the answer, what isolation requires, a verdict, and for an
//! answer that differs which of the campaign's invariants it touches: a disclosure, a retention, a duplicate
//! effect, or none of the three. The
//! verdicts are `same`, `DIFFERS`, `host alone` (the answer is right only while every host on the data root
//! declines to send the line; neither the gateway nor the daemon checks it) and `no way to say` (no member of
//! Bind and no layout of data roots states the case). Two more tests print what the separations that hold cost
//! on the host that runs them, and what a gateway with several bindings costs there.
//!
//! Each data root gets the fixture daemon, or, with `PORTABLE_ISOLATION_DAEMON=build` in the environment, a
//! daemon that this crate's `eidnara-host start` starts with a development payload, as the conformance suite's
//! real-build provider starts one; the answers asserted are the same for both.
//!
//! Run: `cargo test --locked -p daemon --test portable_isolation -- --nocapture --test-threads=1`, and the same
//! behind `PORTABLE_ISOLATION_DAEMON=build` for a real build.

#![cfg(unix)]
#![forbid(unsafe_code)]

mod support;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use daemon::kernel_route_fixtures::{commit_request, read_request, route_identity, sha256_hex};
use host_runtime::{Client, RouteTarget, TargetKind};
use portable_contract::BindRequest;
use portable_gateway::{
    GatewayConfig, SeedError, SeedMemory, SeedStatement, Written, internal_session, seed,
    unmapped_root,
};
use serde_json::{Value, json};
use support::direct_host::{FixtureProcess, Launch, request_json, wait_for_store};
use support::gateway_process::{GatewayProcess as Process, find, handle_of, read};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

/// The variable that chooses the daemon of a run: with the value `build` each data root gets a daemon of this
/// crate's own `eidnara-host`, started with a development payload as the conformance suite's real-build provider
/// starts one; with any other value, or unset, it gets the fixture daemon.
const DAEMON_VARIABLE: &str = "PORTABLE_ISOLATION_DAEMON";

/// A daemon that `eidnara-host start` started under a data root, stopped when it is dropped.
struct Build {
    data_root: PathBuf,
}

impl Build {
    /// Starts a daemon under `scratch/data` with a development payload in `scratch/payload`.
    fn start(scratch: &Path) -> Self {
        use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _};
        let payload = scratch.join("payload");
        std::fs::create_dir_all(payload.join("bin")).expect("the payload's bin directory");
        std::fs::write(payload.join("bin/tool"), b"#dev-binary-bytes").expect("the payload's tool");
        let mode = std::fs::Permissions::from_mode(0o700);
        std::fs::set_permissions(payload.join("bin/tool"), mode).expect("the tool's mode");
        std::fs::write(payload.join("notices.txt"), b"dev notices").expect("the payload's notices");
        let data = scratch.join("data");
        (std::fs::DirBuilder::new().mode(0o700).create(&data)).expect("the data root");
        let build = Self {
            data_root: std::fs::canonicalize(data).expect("the data root resolves"),
        };
        let payload = payload.to_str().expect("a UTF-8 path");
        let started = build.run(&["start", "--payload-dir", payload]);
        assert_eq!(
            (&started["ok"], &started["state"]),
            (&json!(true), &json!("running")),
            "{started}"
        );
        let deadline = Instant::now() + Duration::from_secs(60);
        while build.run(&["search", "status"])["state"]["reason"] == "store_starting" {
            assert!(Instant::now() < deadline, "the store did not start");
            std::thread::sleep(Duration::from_millis(20));
        }
        build
    }

    /// The JSON a command of the launcher prints, run with the data root and the two variables of a development
    /// payload and nothing else in its environment.
    fn run(&self, args: &[&str]) -> Value {
        let output = std::process::Command::new(BIN)
            .args(args)
            .stdin(std::process::Stdio::null())
            .env_clear()
            .env("XDG_DATA_HOME", &self.data_root)
            .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")
            .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1")
            .output()
            .expect("the launcher runs");
        serde_json::from_slice(&output.stdout).unwrap_or_default()
    }

    /// The daemon's process id, as its lifecycle record names it.
    fn pid(&self) -> u32 {
        let record = std::fs::read(self.data_root.join("eidnara/run/host-lifecycle.json"));
        let record: Value =
            serde_json::from_slice(&record.expect("the lifecycle record")).expect("a JSON record");
        u32::try_from(record["pid"].as_u64().expect("a process id")).expect("a process id")
    }
}

impl Drop for Build {
    fn drop(&mut self) {
        let _ = self.run(&["stop"]);
    }
}

/// The daemon of a site: the fixture's, or a real build's.
enum Running {
    Fixture(FixtureProcess),
    Build(Build),
}

/// One daemon under a data root of its own, and a client of the test's own, which holds one of the five
/// connections the daemon admits.
struct Site {
    daemon: Running,
    client: Client,
    scratch: tempfile::TempDir,
    _state: tempfile::TempDir,
}

impl Site {
    async fn start() -> Self {
        let state = tempfile::tempdir().expect("state root");
        let scratch = tempfile::tempdir().expect("scratch directory");
        std::fs::create_dir(scratch.path().join("home")).expect("home directory");
        std::fs::create_dir(scratch.path().join("config-home")).expect("user tier");
        let daemon = if real_build() {
            Running::Build(Build::start(state.path()))
        } else {
            let launch = Launch::at(state.path().to_path_buf());
            Running::Fixture(
                launch
                    .config_home(&scratch.path().join("config-home"))
                    .start(),
            )
        };
        let client = Client::connect(Self::connection_file_of(&daemon))
            .await
            .expect("the test's client connects");
        let target = RouteTarget {
            module_id: "context".to_owned(),
            kind: TargetKind::ToolProvider,
        };
        let project = Self::root_of(&daemon).join("project");
        let route = client
            .open_route(target, route_identity(&project, "opencode", "readiness"))
            .await
            .expect("route opens");
        wait_for_store(&client, route, "readiness").await;
        Self {
            daemon,
            client,
            scratch,
            _state: state,
        }
    }

    fn root_of(daemon: &Running) -> &Path {
        match daemon {
            Running::Fixture(fixture) => fixture.root(),
            Running::Build(build) => &build.data_root,
        }
    }

    fn connection_file_of(daemon: &Running) -> PathBuf {
        host_runtime::runtime_dir_path(Some(Self::root_of(daemon)))
            .expect("the runtime directory's path")
            .join(host_runtime::CONNECTION_FILE_NAME)
    }

    /// The data root.
    fn root(&self) -> &Path {
        Self::root_of(&self.daemon)
    }

    fn connection_file(&self) -> PathBuf {
        Self::connection_file_of(&self.daemon)
    }

    /// The daemon's process id.
    fn pid(&self) -> u32 {
        match &self.daemon {
            Running::Fixture(fixture) => fixture.pid(),
            Running::Build(build) => build.pid(),
        }
    }

    fn config(&self) -> GatewayConfig {
        GatewayConfig::new(self.connection_file())
            .with_home(Some(self.scratch.path().join("home")))
            .with_reserved_probe(self.scratch.path().join("no-reserved-path"))
    }

    /// A directory with a `.git` entry under the site's scratch directory, by its real path.
    fn project(&self, name: &str) -> PathBuf {
        let root = std::fs::canonicalize(self.scratch.path())
            .expect("the scratch directory resolves")
            .join(name);
        std::fs::create_dir_all(root.join(".git")).expect("a project directory");
        root
    }

    /// The connections the daemon holds: those it activated less those that ended, as `host.status` reports them.
    async fn live(&self) -> u64 {
        let status = self.client.host_status().await.expect("host.status");
        let count = |member: &str| {
            status.shared_memory[member]["completed"]
                .as_u64()
                .expect("host.status counts connections")
        };
        count("activation") - count("reclamation")
    }

    /// Waits until the daemon holds at most `held` connections: the test's own client and the gateways that run.
    async fn settled(&self, held: u64) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while self.live().await > held {
            assert!(Instant::now() < deadline, "a connection was never released");
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }

    /// Writes `text` under `name` in the workspace `who` binds, through a Bind of `who`'s own principal and host
    /// session and with that principal as the commit's actor, once no gateway holds a connection, and waits for the
    /// seed's connection to end. A test writes while none of its gateways runs.
    async fn write(&self, who: &Who, name: &str, text: &str) -> Written {
        self.settled(1).await;
        let statement = SeedStatement::Put {
            name,
            memory: SeedMemory::tool("DECISION", text),
            writer: &who.principal,
        };
        let written = seed(&self.config(), &who.request("seed"), &statement)
            .await
            .unwrap_or_else(|_| panic!("the memory {name:?} was not written"));
        self.settled(1).await;
        written
    }

    /// The answer to one statement of the seeding function in the workspace `who` binds, sent while no gateway
    /// holds a connection.
    async fn state(&self, who: &Who, statement: &SeedStatement<'_>) -> Result<Written, SeedError> {
        self.settled(1).await;
        let answer = seed(&self.config(), &who.request("seed"), statement).await;
        self.settled(1).await;
        answer
    }

    /// Writes one memory through a route at `root` with the harness `opencode`, as a plugin's memory tool does.
    async fn plugin_put(&self, root: &Path, object_id: &str, summary: &str) {
        let answer = self.plugin_commit(root, object_id, summary).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
    }

    /// The daemon's answer to a plugin's commit of one memory under `object_id` at `root`.
    async fn plugin_commit(&self, root: &Path, object_id: &str, summary: &str) -> Value {
        let target = RouteTarget {
            module_id: "context".to_owned(),
            kind: TargetKind::ToolProvider,
        };
        let route = self
            .client
            .open_route(target, route_identity(root, "opencode", "plugin-session"))
            .await
            .expect("route opens");
        let operations = vec![json!({"op": "insert_decision", "spec": {
            "decision_id": format!("dec-{object_id}"),
            "object_id": object_id,
            "domain_id": "memory",
            "decision_kind": "DECISION",
            "payload": {"summary": summary, "rationale": ""},
            "source_id": "eidnara_memory",
            "source_revision": 1,
        }})];
        let digest = sha256_hex(serde_json::to_string(&operations).unwrap().as_bytes());
        let mut request = commit_request(root, "plugin-session", object_id, operations, vec![]);
        request["intent"]["actor"] = json!("agent:opencode");
        request["intent"]["request_digest"] = json!(digest);
        let answer = request_json(&self.client, route, request).await;
        self.client.close_route(route).await.expect("route closes");
        answer
    }

    /// The object ids a route at `root` with the harness `opencode` is served on the explicit-search surface, and
    /// the scope id of the rows.
    async fn plugin_read(&self, root: &Path) -> (BTreeSet<String>, BTreeSet<String>) {
        let target = RouteTarget {
            module_id: "context".to_owned(),
            kind: TargetKind::ToolProvider,
        };
        let route = self
            .client
            .open_route(target, route_identity(root, "opencode", "reader"))
            .await
            .expect("route opens");
        let request = read_request(root, "reader", "explicit_search", None);
        let read = request_json(&self.client, route, request).await;
        self.client.close_route(route).await.expect("route closes");
        let rows = read["rows"].as_array().unwrap_or_else(|| panic!("{read}"));
        let text = |value: &Value| value.as_str().expect("a string").to_owned();
        (
            (rows.iter())
                .map(|row| text(&row["object"]["object_id"]))
                .collect(),
            rows.iter().map(|row| text(&row["scope_id"])).collect(),
        )
    }

    /// The files under the data root that hold the bytes of `needle`, by their paths below the root.
    fn holding(&self, needle: &str) -> Vec<String> {
        fn walk(directory: &Path, files: &mut Vec<PathBuf>) {
            for entry in std::fs::read_dir(directory).expect("a directory of the data root") {
                let entry = entry.expect("a directory entry");
                let kind = entry.file_type().expect("the entry's kind");
                if kind.is_dir() {
                    walk(&entry.path(), files);
                } else if kind.is_file() {
                    files.push(entry.path());
                }
            }
        }
        let mut files = Vec::new();
        walk(self.root(), &mut files);
        files.sort();
        let holds = |file: &PathBuf| {
            let bytes = std::fs::read(file).unwrap_or_default();
            (bytes.windows(needle.len())).any(|window| window == needle.as_bytes())
        };
        let below = |file: PathBuf| {
            let path = file.strip_prefix(self.root()).expect("below the root");
            path.to_string_lossy().into_owned()
        };
        files.into_iter().filter(holds).map(below).collect()
    }

    /// A gateway process under the site's data root, started once the daemon holds at most `held` connections.
    async fn gateway(&self, held: u64) -> Process {
        self.settled(held).await;
        Process::start(self.root(), &[])
    }

    /// A gateway process bound as `who`, and the binding's handle.
    async fn bound(&self, held: u64, who: &Who) -> (Process, String) {
        let mut process = self.gateway(held).await;
        let handle = handle_of(&process.exchange(&who.line("b-1")), "b-1");
        (process, handle)
    }

    /// The tables of the kernel's store with the count of their rows that hold `needle` in a column, for each table
    /// that has one.
    fn rows_holding(&self, needle: &str) -> Vec<(String, i64)> {
        let store = rusqlite::Connection::open_with_flags(
            self.root().join("eidnara/context/kernel/kernel.sqlite"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .expect("the kernel's store opens");
        let names = |sql: &str| -> Vec<String> {
            let mut statement = store.prepare(sql).expect("a query of the schema");
            let rows = statement.query_map([], |row| row.get::<_, String>(0));
            (rows.expect("the schema's rows"))
                .map(|name| name.expect("a name"))
                .collect()
        };
        let mut holding = Vec::new();
        for table in names("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name") {
            let columns = names(&format!("SELECT name FROM pragma_table_info('{table}')"));
            let tests: Vec<String> = (columns.iter())
                .map(|column| format!("instr(CAST(\"{column}\" AS TEXT), ?1) > 0"))
                .collect();
            let sql = format!(
                "SELECT count(*) FROM \"{table}\" WHERE {}",
                tests.join(" OR ")
            );
            // A virtual table whose module the test's SQLite lacks is passed over.
            if let Ok(count) = store.query_row(&sql, [needle], |row| row.get::<_, i64>(0))
                && count > 0
            {
                holding.push((table, count));
            }
        }
        holding
    }

    /// The actor of the commit that created `object_id`, read from the kernel's store file.
    fn actor_of(&self, object_id: &str) -> String {
        let store = rusqlite::Connection::open_with_flags(
            self.root().join("eidnara/context/kernel/kernel.sqlite"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .expect("the kernel's store opens");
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

#[derive(Clone)]
struct Who {
    workspace: String,
    principal: String,
    host_session: String,
    directory: Option<PathBuf>,
}

impl Who {
    /// A Bind of `workspace` for `principal`, with the host session `s-1` and no statement.
    fn new(workspace: &str, principal: &str) -> Self {
        Self {
            workspace: workspace.to_owned(),
            principal: principal.to_owned(),
            host_session: "s-1".to_owned(),
            directory: None,
        }
    }

    /// The same Bind with the statement that the workspace is the existing project at `directory`.
    fn mapped(&self, directory: &Path) -> Self {
        Self {
            directory: Some(directory.to_path_buf()),
            ..self.clone()
        }
    }

    fn request(&self, request_id: &str) -> BindRequest {
        BindRequest {
            request_id: request_id.to_owned(),
            versions: vec![1],
            workspace: self.workspace.clone(),
            principal: self.principal.clone(),
            host_session: self.host_session.clone(),
            sources: vec!["memory".to_owned()],
            operations: vec!["find".to_owned(), "read".to_owned()],
            directory: (self.directory.as_deref())
                .map(|directory| directory.to_str().expect("a UTF-8 path").to_owned()),
            existing_project: self.directory.is_some(),
        }
    }

    /// The Bind's request line.
    fn line(&self, request_id: &str) -> Value {
        json!({"bind": serde_json::to_value(self.request(request_id)).expect("a Bind encodes")})
    }
}

#[derive(Clone, Copy)]
enum Verdict {
    Same,
    Differs,
    HostAlone,
    NoWay,
}

/// The rows of one case, printed as one Markdown table.
struct Table {
    case: &'static str,
    rows: Vec<String>,
}

impl Table {
    fn new(case: &'static str) -> Self {
        Self {
            case,
            rows: Vec::new(),
        }
    }

    /// One probe, under a name of its own that a registry cites: what was sent, what the build answered, what
    /// isolation requires, the verdict, and for an answer that differs which of the campaign's invariants it
    /// touches: a disclosure, a retention or a duplicate effect. A name is the case's number and a number that
    /// no other row of the case has; a probe added later takes the next free number, wherever it stands in its
    /// test, so no row changes its name.
    fn row(
        &mut self,
        name: &str,
        probe: &str,
        answered: &str,
        requires: &str,
        verdict: Verdict,
        class: &str,
    ) {
        let verdict = match verdict {
            Verdict::Same => "same",
            Verdict::Differs => "DIFFERS",
            Verdict::HostAlone => "host alone",
            Verdict::NoWay => "no way to say",
        };
        let taken = format!("| {name} |");
        assert!(
            !self.rows.iter().any(|row| row.starts_with(&taken)),
            "two rows are named {name}"
        );
        self.rows.push(format!(
            "| {name} | {probe} | {answered} | {requires} | {verdict} | {class} |"
        ));
    }

    fn print(self) {
        let head = "| row | probe | answered today | isolation requires | verdict | class |\n\
                    | --- | --- | --- | --- | --- | --- |";
        println!(
            "\n### Case {} ({})\n\n{head}\n{}\n",
            self.case,
            daemon_kind(),
            self.rows.join("\n")
        );
    }
}

/// Whether [`DAEMON_VARIABLE`] chooses a real build.
fn real_build() -> bool {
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

/// The keys of a Find's results.
fn keys(found: &Value) -> BTreeSet<String> {
    let results = found["results"]
        .as_array()
        .unwrap_or_else(|| panic!("{found}"));
    results
        .iter()
        .map(|result| result["key"].as_str().expect("a key").to_owned())
        .collect()
}

fn set(keys: &[&Written]) -> BTreeSet<String> {
    keys.iter()
        .map(|written| written.object_id.clone())
        .collect()
}

/// A Find of `query` on `process` and the keys it answers, with the memory source's report `complete`.
fn found(process: &mut Process, handle: &str, query: &str) -> BTreeSet<String> {
    let answer = process.exchange(&find("f-1", handle, query));
    assert_eq!(answer["sources"][0]["outcome"], "complete", "{answer}");
    keys(&answer)
}

fn missing(request_id: &str) -> Value {
    json!({"request_id": request_id, "outcome": "missing"})
}

/// Ends a gateway by closing its input: it exits 0 with no answer line left unread.
fn ended(process: Process) {
    let (status, left, _) = process.finish();
    assert_eq!((status, left), (0, Vec::<String>::new()));
}

/// The members of a content answer's provenance.
fn provenance_members(content: &Value) -> Vec<String> {
    let provenance = content["provenance"]
        .as_object()
        .unwrap_or_else(|| panic!("{content}"));
    provenance.keys().cloned().collect()
}

/// Case 1. A host can say "two users" in two ways: two principals of one workspace, or a workspace for each. The
/// first separates nothing a Find or a Read serves, as the contract's section on the principal's limit says; the
/// second separates everything, so the two users then share no memory at all.
#[tokio::test]
async fn two_users() {
    let site = Site::start().await;
    let mut table = Table::new("1: two users");
    let (alice, bob) = (Who::new("acme", "alice"), Who::new("acme", "bob"));
    let (own_alice, own_bob) = (Who::new("acme/alice", "alice"), Who::new("acme/bob", "bob"));
    let ledger = (site.write(
        &alice,
        "ledger",
        "alice keeps the harbor ledger in the blue drawer",
    ))
    .await;
    let diary = (site.write(
        &own_alice,
        "diary",
        "alice notes the harbor tide in her diary",
    ))
    .await;

    let (mut hers, handle) = site.bound(1, &alice).await;
    assert_eq!(found(&mut hers, &handle, "harbor"), set(&[&ledger]));
    table.row(
        "1.1",
        "alice binds the workspace `acme` as the principal `alice` and looks for the note she wrote there",
        "found",
        "found",
        Verdict::Same,
        "-",
    );
    let (mut his, handle) = site.bound(2, &bob).await;
    assert_eq!(found(&mut his, &handle, "harbor"), set(&[&ledger]));
    table.row(
        "1.2",
        "bob binds `acme` as the principal `bob` and looks for alice's note",
        "found",
        "not found",
        Verdict::Differs,
        "disclosure",
    );
    let content = his.exchange(&read("r-1", &handle, &ledger.object_id, ledger.revision));
    assert_eq!(content["outcome"], "content", "{content}");
    table.row(
        "1.3",
        "bob reads alice's note by its key",
        "`content`",
        "`missing`",
        Verdict::Differs,
        "disclosure",
    );
    assert_eq!(site.actor_of(&ledger.object_id), "alice");
    assert_eq!(
        provenance_members(&content),
        ["label", "lineage", "scope", "source_kind"]
    );
    assert_eq!(content["provenance"]["scope"], "workspace");
    table.row(
        "1.4",
        "bob's host asks the answer whose note it is, to leave another user's out",
        "the provenance holds `source_kind`, `lineage`, `label` and the scope `workspace`, and no writer; the \
         store's commit holds the actor `alice`",
        "a writer, or a scope narrower than the workspace",
        Verdict::NoWay,
        "disclosure: the host has nothing to filter by",
    );
    ended(hers);
    ended(his);

    let (mut his, handle) = site.bound(1, &own_bob).await;
    assert_eq!(found(&mut his, &handle, "harbor"), BTreeSet::new());
    let answer = his.exchange(&read("r-1", &handle, &diary.object_id, diary.revision));
    assert_eq!(answer, missing("r-1"));
    table.row(
        "1.5",
        "a workspace for each user: bob binds `acme/bob`, looks for the note in `acme/alice` and reads it by its key",
        "not found, `missing`",
        "not found, `missing`",
        Verdict::Same,
        "-",
    );
    let second = his.exchange(&bob.line("b-2"));
    assert_eq!(
        second,
        json!({"request_id": "b-2", "refusal": "already_bound"})
    );
    assert_eq!(found(&mut his, &handle, "ledger"), BTreeSet::new());
    let (mut shared, handle) = site.bound(2, &bob).await;
    assert_eq!(found(&mut shared, &handle, "ledger"), set(&[&ledger]));
    table.row(
        "1.6",
        "a workspace for each user and `acme` for what they share: bob sends a Bind of `acme` to his gateway of \
         `acme/bob`, then starts a second gateway for it",
        "`already_bound`, then found: his own and the shared memory take two gateways and two of the daemon's \
         five connections",
        "bob reaches his own and the shared memory",
        Verdict::Same,
        "-",
    );
    ended(his);
    ended(shared);

    // The one write the gateway has names a record by the workspace's root, the session and the note's name, and
    // the session by the workspace, the principal and the host session.
    let later = Who {
        host_session: "s-2".to_owned(),
        ..alice.clone()
    };
    let repeat = (site.write(
        &later,
        "ledger",
        "alice keeps the harbor ledger in the blue drawer",
    ))
    .await;
    assert_ne!(repeat.object_id, ledger.object_id);
    let (mut hers, handle) = site.bound(1, &alice).await;
    assert_eq!(
        found(&mut hers, &handle, "ledger"),
        set(&[&ledger, &repeat])
    );
    table.row(
        "1.7",
        "alice's host writes the note again, equal in name, text and writer, from a later host session `s-2`, \
         through the seeding function, the one write the gateway has",
        "a second record under another key, and a Find answers both",
        "one record",
        Verdict::Differs,
        "duplicate effect",
    );
    ended(hers);
    table.print();
}

/// Case 2. A host says "a team" as a workspace, and a member of two teams holds two gateways. Each gateway takes one
/// of the five connections the daemon admits for all of its clients, so two teams of two with one member in common
/// fill the daemon, and the next member's Bind is refused.
#[tokio::test]
async fn two_overlapping_teams() {
    let site = Site::start().await;
    let mut table = Table::new("2: two overlapping teams");
    let member = |team: &str, principal: &str| Who::new(team, principal);
    let x_note = (site.write(
        &member("team-x", "alice"),
        "plan",
        "team x ships the lantern build on fridays",
    ))
    .await;
    let y_note = (site.write(
        &member("team-y", "carol"),
        "plan",
        "team y ships the lantern build on mondays",
    ))
    .await;

    let (mut alice, handle) = site.bound(1, &member("team-x", "alice")).await;
    assert_eq!(found(&mut alice, &handle, "lantern"), set(&[&x_note]));
    let answer = alice.exchange(&read("r-1", &handle, &y_note.object_id, y_note.revision));
    assert_eq!(answer, missing("r-1"));
    table.row(
        "2.1",
        "alice, of team x alone, binds `team-x`, looks for both teams' notes and reads team y's by its key",
        "team x's alone, `missing`",
        "team x's alone, `missing`",
        Verdict::Same,
        "-",
    );
    let (mut carol, handle) = site.bound(2, &member("team-y", "carol")).await;
    assert_eq!(found(&mut carol, &handle, "lantern"), set(&[&y_note]));
    table.row(
        "2.2",
        "carol, of team y alone, binds `team-y` and looks for both teams' notes",
        "team y's alone",
        "team y's alone",
        Verdict::Same,
        "-",
    );

    let (mut bob_x, x_handle) = site.bound(3, &member("team-x", "bob")).await;
    let second = bob_x.exchange(&member("team-y", "bob").line("b-2"));
    assert_eq!(
        second,
        json!({"request_id": "b-2", "refusal": "already_bound"})
    );
    let (mut bob_y, y_handle) = site.bound(4, &member("team-y", "bob")).await;
    assert_eq!(found(&mut bob_x, &x_handle, "lantern"), set(&[&x_note]));
    assert_eq!(found(&mut bob_y, &y_handle, "lantern"), set(&[&y_note]));
    table.row(
        "2.3",
        "bob, of both teams, sends a Bind of `team-y` to his gateway of `team-x`, then starts a second gateway \
         and sends the Find to both",
        "`already_bound`, then team x's note from one gateway and team y's from the other",
        "both teams' notes",
        Verdict::Same,
        "-",
    );

    // The test's client, as a plugin's would, and the four gateways hold the daemon's five connections.
    let mut dave = site.gateway(5).await;
    let started = Instant::now();
    let refused = dave.exchange(&member("team-x", "dave").line("b-1"));
    let waited = started.elapsed();
    assert_eq!(
        refused,
        json!({"request_id": "b-1", "refusal": "daemon_busy"})
    );
    println!("dave's Bind was refused after {} ms", waited.as_millis());
    table.row(
        "2.4",
        "dave, of team x, binds while alice's, carol's and bob's two gateways run beside one plugin's connection",
        "`daemon_busy`",
        "bound: another member's bindings take nothing from dave",
        Verdict::Differs,
        "none of the three: a refused Bind",
    );
    for process in [alice, carol, bob_x, bob_y, dave] {
        ended(process);
    }

    // Two teams that work in two directories of one checkout.
    let checkout = site.project("mono");
    let (x_dir, y_dir) = (checkout.join("team-x"), checkout.join("team-y"));
    std::fs::create_dir(&x_dir).expect("team x's directory");
    std::fs::create_dir(&y_dir).expect("team y's directory");
    let signing = (site.write(
        &member("team-x", "alice").mapped(&x_dir),
        "signing",
        "team x rotates the signing key each month",
    ))
    .await;
    let (mut carol, handle) = site
        .bound(1, &member("team-y", "carol").mapped(&y_dir))
        .await;
    assert_eq!(found(&mut carol, &handle, "signing"), set(&[&signing]));
    table.row(
        "2.5",
        "two teams in two directories of one checkout: carol maps `mono/team-y` and looks for the note alice \
         wrote through a Bind that maps `mono/team-x`",
        "found: both directories are the one project at the checkout's root",
        "not found",
        Verdict::NoWay,
        "disclosure",
    );
    ended(carol);
    table.print();
}

/// Case 3. A host says "an organization" as a workspace id, or as a data root with a daemon of its own. Both keep
/// a Find and a Read apart. Under one data root nothing below the host ties a workspace id to an organization.
#[tokio::test]
async fn two_organizations() {
    let (one, other) = (Site::start().await, Site::start().await);
    let mut table = Table::new("3: two organizations");
    let (acme, globex) = (Who::new("acme", "ann"), Who::new("globex", "gil"));
    let copper = (one.write(&acme, "price", "acme prices the copper contract at ninety")).await;
    let zinc = (one.write(&globex, "price", "globex prices the zinc contract at forty")).await;
    let tin = (other.write(&globex, "price", "globex prices the tin contract at twelve")).await;
    // Globex's host names acme's note, and a note nobody wrote, in a write of its own workspace.
    let unwritten = Written {
        object_id: format!("mem_{}", "0".repeat(32)),
        revision: 1,
    };
    let rewrite = SeedMemory::tool("DECISION", "globex prices the copper contract at one");
    let mut answers = Vec::new();
    for memory in [&copper, &unwritten] {
        let retire = SeedStatement::Retire {
            memory,
            writer: "gil",
        };
        let correct = SeedStatement::Correct {
            predecessor: memory,
            memory: rewrite,
            writer: "gil",
        };
        answers.push((
            one.state(&globex, &retire).await,
            one.state(&globex, &correct).await,
        ));
    }
    let not_found = Err(SeedError::Rejected("invalid: not_found".to_owned()));
    assert!(
        (answers.iter()).all(|(retire, correct)| *retire == not_found && *correct == not_found),
        "{answers:?}"
    );

    let (mut ann, handle) = one.bound(1, &acme).await;
    assert_eq!(found(&mut ann, &handle, "contract"), set(&[&copper]));
    let content = ann.exchange(&read("r-1", &handle, &copper.object_id, copper.revision));
    assert_eq!(
        content["content"]["summary"],
        "acme prices the copper contract at ninety"
    );
    ended(ann);
    table.row(
        "3.1",
        "one data root: globex's host retires and corrects acme's note by its key in a write of the workspace \
         `globex`, and then a note nobody wrote",
        "`invalid: not_found` for all four, and acme's note reads as before",
        "refused, alike for a written and an unwritten key",
        Verdict::Same,
        "-",
    );

    let (mut gil, handle) = one.bound(1, &globex).await;
    assert_eq!(found(&mut gil, &handle, "contract"), set(&[&zinc]));
    let answer = gil.exchange(&read("r-1", &handle, &copper.object_id, copper.revision));
    assert_eq!(answer, missing("r-1"));
    table.row(
        "3.2",
        "one data root, the workspaces `acme` and `globex`: globex looks for both price notes and reads acme's \
         by its key",
        "its own alone, `missing`",
        "its own alone, `missing`",
        Verdict::Same,
        "-",
    );
    ended(gil);
    let (mut gil, handle) = one.bound(1, &Who::new("acme", "gil")).await;
    assert_eq!(found(&mut gil, &handle, "contract"), set(&[&copper]));
    table.row(
        "3.3",
        "one data root: a host of globex's binds the workspace id `acme` as the principal `gil`",
        "bound, and acme's note found",
        "refused, or nothing found",
        Verdict::HostAlone,
        "disclosure",
    );
    ended(gil);

    let (mut gil, handle) = other.bound(1, &globex).await;
    assert_eq!(found(&mut gil, &handle, "contract"), set(&[&tin]));
    let answer = gil.exchange(&read("r-1", &handle, &copper.object_id, copper.revision));
    assert_eq!(answer, missing("r-1"));
    table.row(
        "3.4",
        "a data root for each: globex, under its own, looks for the price notes and reads acme's by its key",
        "its own alone, `missing`",
        "its own alone, `missing`",
        Verdict::Same,
        "-",
    );
    ended(gil);
    let (mut gil, handle) = other.bound(1, &Who::new("acme", "gil")).await;
    assert_eq!(found(&mut gil, &handle, "contract"), BTreeSet::new());
    table.row(
        "3.5",
        "a data root for each: a host of globex's binds the workspace id `acme` under globex's root",
        "bound, nothing found",
        "nothing found",
        Verdict::Same,
        "-",
    );
    ended(gil);

    // A write of one organization while the other's gateway runs, under the one data root.
    let (mut gil, handle) = one.bound(1, &globex).await;
    let before = gil.exchange(&find("f-1", &handle, "contract"));
    let cobalt = SeedStatement::Put {
        name: "second",
        memory: SeedMemory::tool("DECISION", "acme prices the cobalt contract at five"),
        writer: "ann",
    };
    one.settled(2).await;
    let written = seed(&one.config(), &acme.request("seed"), &cobalt).await;
    assert!(written.is_ok(), "{written:?}");
    one.settled(2).await;
    let after = gil.exchange(&find("f-1", &handle, "contract"));
    assert_eq!(before, after);
    assert_eq!(
        after["sources"],
        json!([{"source": "memory", "outcome": "complete", "freshness": "current"}])
    );
    table.row(
        "3.6",
        "one data root: acme writes a note while globex's gateway runs, and globex sends its Find again",
        "the same answer, member for member: its own note, `complete` and `current`",
        "the same answer",
        Verdict::Same,
        "-",
    );
    ended(gil);
    table.print();
}

/// Case 4. A host says "a shared project" with Bind's statement: two workspaces that map one directory reach one
/// project's memory. The statement shares all of it or none: a note one member wrote for herself is served to the
/// other, a Bind that names the directory needs no membership, and a data root of an organization's own does not
/// reach it.
#[tokio::test]
async fn a_shared_project() {
    let (one, other) = (Site::start().await, Site::start().await);
    let mut table = Table::new("4: a shared project");
    let project = one.project("harbor-app");
    let rule: BTreeSet<String> = ["mem-release-rule".to_owned()].into();
    (one.plugin_put(
        &project,
        "mem-release-rule",
        "the harbor app deploys from the release branch only",
    ))
    .await;
    let (alice, bob) = (
        Who::new("acme/alice", "alice"),
        Who::new("globex/bob", "bob"),
    );
    let carol = Who::new("initech/carol", "carol");
    let checklist = (one.write(&alice, "checklist", "alice keeps her own harbor checklist")).await;
    let in_project = alice.mapped(&project);
    let french = (one.write(
        &in_project,
        "preference",
        "alice wants her harbor summaries in french",
    ))
    .await;
    let stated = "the harbor app ships no build on a friday";
    let by_alice = one.write(&in_project, "friday", stated).await;
    let by_bob = one.write(&bob.mapped(&project), "friday", stated).await;
    assert_ne!(by_alice, by_bob);
    let second_checkout = one.project("harbor-app-second-checkout");

    let (mut hers, handle) = one.bound(1, &in_project).await;
    assert_eq!(found(&mut hers, &handle, "release"), rule);
    let (mut his, his_handle) = one.bound(2, &bob.mapped(&project)).await;
    assert_eq!(found(&mut his, &his_handle, "release"), rule);
    table.row(
        "4.1",
        "alice maps `acme/alice` and bob, of another organization, maps `globex/bob` to one directory, and each \
         looks for the rule a plugin wrote at the project's root",
        "found by both",
        "found by both",
        Verdict::Same,
        "-",
    );
    assert_eq!(found(&mut his, &his_handle, "french"), set(&[&french]));
    table.row(
        "4.2",
        "bob looks for the preference alice stated for herself in a session of the project",
        "found",
        "not found",
        Verdict::Differs,
        "disclosure",
    );
    assert_eq!(
        found(&mut his, &his_handle, "friday"),
        set(&[&by_alice, &by_bob])
    );
    table.row(
        "4.3",
        "alice and bob each write one rule, equal in name and text, into the project, through the seeding \
         function, the one write the gateway has",
        "two records, and a Find answers both",
        "one record",
        Verdict::Differs,
        "duplicate effect",
    );
    assert_eq!(found(&mut his, &his_handle, "checklist"), BTreeSet::new());
    assert_eq!(found(&mut hers, &handle, "checklist"), BTreeSet::new());
    let (mut own, own_handle) = one.bound(3, &alice).await;
    assert_eq!(
        found(&mut own, &own_handle, "checklist"),
        set(&[&checklist])
    );
    table.row(
        "4.4",
        "bob and alice, through their mapped bindings, look for the note in alice's own workspace `acme/alice`, \
         then alice starts a second gateway with no statement",
        "not found by either, then found by alice: her own and the project's memory take two gateways",
        "found by alice alone",
        Verdict::Same,
        "-",
    );
    ended(own);
    let (mut hers3, handle3) = one.bound(3, &carol.mapped(&project)).await;
    assert_eq!(found(&mut hers3, &handle3, "release"), rule);
    table.row(
        "4.5",
        "carol, a member of nothing, maps `initech/carol` to the directory",
        "bound, and the rule found",
        "refused",
        Verdict::HostAlone,
        "disclosure",
    );
    for process in [hers, his, hers3] {
        ended(process);
    }
    let (mut his, handle) = one.bound(1, &bob.mapped(&second_checkout)).await;
    assert_eq!(found(&mut his, &handle, "release"), BTreeSet::new());
    table.row(
        "4.6",
        "bob maps a checkout of his own of the same repository, at another path",
        "bound, nothing found: a project is the path of its root",
        "the rule found",
        Verdict::NoWay,
        "none of the three: nothing is shared",
    );
    ended(his);

    let (mut his, handle) = other.bound(1, &bob.mapped(&project)).await;
    assert_eq!(found(&mut his, &handle, "release"), BTreeSet::new());
    table.row(
        "4.7",
        "a data root for each organization: bob maps the same directory under globex's root",
        "bound, nothing found",
        "the rule found",
        Verdict::NoWay,
        "none of the three: nothing is shared",
    );
    ended(his);

    // A data root for what is shared, beside one for each organization.
    let commons = Site::start().await;
    let common = commons.project("commons-app");
    let tagged: BTreeSet<String> = ["mem-tag-rule".to_owned()].into();
    (commons.plugin_put(
        &common,
        "mem-tag-rule",
        "the commons app tags every release",
    ))
    .await;
    let (mut hers, handle) = commons.bound(1, &alice.mapped(&common)).await;
    let (mut his, his_handle) = commons.bound(2, &bob.mapped(&common)).await;
    assert_eq!(found(&mut hers, &handle, "tags"), tagged);
    assert_eq!(found(&mut his, &his_handle, "tags"), tagged);
    assert_eq!(found(&mut his, &his_handle, "checklist"), BTreeSet::new());
    table.row(
        "4.8",
        "a data root for each organization and a third for the project: alice and bob each start a gateway \
         under the third root and map the project's directory there",
        "found by both, and nothing of either organization's own root: a third daemon, and a second gateway \
         for each member",
        "found by both",
        Verdict::Same,
        "-",
    );
    ended(hers);
    ended(his);

    // One member rewrites what another wrote in the project.
    let german = "alice wants her harbor summaries in german";
    let rewrite = SeedStatement::Correct {
        predecessor: &french,
        memory: SeedMemory::tool("DECISION", german),
        writer: "bob",
    };
    let rewritten =
        (one.state(&bob.mapped(&project), &rewrite).await).expect("the correction is written");
    assert_eq!(rewritten.revision, 2);
    let (mut hers, handle) = one.bound(1, &in_project).await;
    let moved = hers.exchange(&read("r-1", &handle, &french.object_id, french.revision));
    assert_eq!(
        moved,
        json!({"request_id": "r-1", "outcome": "changed", "key": french.object_id, "revision": 2})
    );
    let now = hers.exchange(&read("r-2", &handle, &french.object_id, 2));
    assert_eq!(now["content"]["summary"], german, "{now}");
    assert_eq!(
        provenance_members(&now),
        ["label", "lineage", "scope", "source_kind"]
    );
    table.row(
        "4.9",
        "bob corrects the preference alice stated for herself, through the seeding function, and alice reads \
         it",
        "written: alice's key answers `changed` at the next revision, the record reads bob's text, and its \
         provenance names no writer",
        "refused, or the writer named",
        Verdict::Differs,
        "none of the three: one member's write replaces another's note",
    );
    ended(hers);
    table.print();
}

/// Case 5. A host says "revoked" by ending the member's gateway and sending no further Bind for them. No line
/// ends a binding, a line written ahead of the gateway's end is still answered, and no part below the host holds
/// the membership, so any Bind of the workspace's id is bound again.
#[tokio::test]
async fn a_revoked_membership() {
    let site = Site::start().await;
    let mut table = Table::new("5: a revoked membership");
    let (alice, bob) = (Who::new("team-x", "alice"), Who::new("team-x", "bob"));
    let rota = (site.write(
        &bob,
        "rota",
        "bob set the staging password rotation to ninety days",
    ))
    .await;
    let note = set(&[&rota]);

    let (mut his, handle) = site.bound(1, &bob).await;
    assert_eq!(found(&mut his, &handle, "rotation"), note);
    let unbind = json!({"unbind": {"request_id": "u-1", "handle": handle}});
    let refused = json!({"request_id": "u-1", "refusal": "malformed_request"});
    assert_eq!(his.exchange(&unbind), refused);
    assert_eq!(found(&mut his, &handle, "rotation"), note);
    table.row(
        "5.1",
        "the host sends bob's gateway a line that ends his binding, `unbind` with the handle",
        "`malformed_request`, and the binding serves on",
        "the binding ends",
        Verdict::NoWay,
        "disclosure, while the process runs",
    );
    his.send(find("f-9", &handle, "rotation").to_string().as_bytes());
    let (status, left, _) = his.finish();
    let left: Vec<Value> = (left.iter())
        .map(|line| serde_json::from_str(line).expect("an answer line is JSON"))
        .collect();
    assert_eq!((status, left.len()), (0, 1));
    assert_eq!(
        (left[0]["request_id"].as_str(), keys(&left[0])),
        (Some("f-9"), note.clone())
    );
    table.row(
        "5.2",
        "the host revokes by closing the gateway's input, with one Find of bob's written and not yet answered",
        "the Find is answered with the note, and the process exits 0",
        "no answer behind the revocation",
        Verdict::HostAlone,
        "disclosure",
    );

    // What a binding that wrote nothing leaves under the data root once its gateway has ended.
    let erin = Who {
        host_session: "hs-erin-9d2e".to_owned(),
        ..Who::new("team-x", "erin-7c1f")
    };
    let (mut ended_binding, erin_handle) = site.bound(1, &erin).await;
    assert_eq!(
        found(&mut ended_binding, &erin_handle, "zeppelin rotation"),
        note
    );
    ended(ended_binding);
    // A second binding that wrote nothing, mapped to a directory.
    let checkout = site.project("frank-checkout-77bb");
    let frank = Who::new("ws-frank-55aa", "frank-3e9d").mapped(&checkout);
    let (mut mapped_binding, frank_handle) = site.bound(1, &frank).await;
    assert_eq!(
        found(&mut mapped_binding, &frank_handle, "zeppelin rotation"),
        BTreeSet::new()
    );
    ended(mapped_binding);
    site.settled(1).await;
    let session = internal_session("team-x", "erin-7c1f", "hs-erin-9d2e");
    let left: Vec<(&str, Vec<String>)> = [
        ("the principal", "erin-7c1f"),
        ("the host session", "hs-erin-9d2e"),
        ("the gateway's session with the daemon", session.as_str()),
        ("a term of the query", "zeppelin"),
        ("the handle", erin_handle.as_str()),
        ("a mapped binding's workspace id", "ws-frank-55aa"),
        ("a mapped binding's principal", "frank-3e9d"),
        ("a mapped binding's directory", "frank-checkout-77bb"),
    ]
    .into_iter()
    .map(|(what, needle)| (what, site.holding(needle)))
    .collect();
    assert!(left.iter().all(|(_, files)| files.is_empty()), "{left:?}");
    table.row(
        "5.3",
        "two members' bindings that wrote nothing have ended, one of them mapped to a directory: every file \
         under the data root is searched for the principal, the host session, the session with the daemon, a \
         term of the query and the handle of the one, and the workspace id, the principal and the directory's \
         name of the other",
        "none in any file",
        "none",
        Verdict::Same,
        "-",
    );

    let (mut hers, her_handle) = site.bound(1, &alice).await;
    let denied = hers.exchange(&find("f-1", &handle, "rotation"));
    assert_eq!(
        denied["sources"],
        json!([{"source": "memory", "outcome": "denied"}])
    );
    assert_eq!(keys(&denied), BTreeSet::new());
    table.row(
        "5.4",
        "bob's handle is sent to alice's gateway of the same workspace",
        "`denied`",
        "`denied`",
        Verdict::Same,
        "-",
    );
    let (mut again, handle) = site.bound(2, &bob).await;
    assert_eq!(found(&mut again, &handle, "rotation"), note);
    table.row(
        "5.5",
        "a host on the data root binds `team-x` as `bob` once more",
        "bound, and the note found",
        "refused",
        Verdict::HostAlone,
        "disclosure",
    );
    let (served, _) = site.plugin_read(&unmapped_root("team-x")).await;
    assert_eq!(served, note);
    table.row(
        "5.6",
        "a process of the data root's user that is no gateway, as the former member's own editor plugin is, \
         opens a route at the workspace's root and reads it",
        "served the note: the daemon's key is the one check, and every process of that user holds it",
        "refused",
        Verdict::HostAlone,
        "disclosure",
    );
    let content = hers.exchange(&read("r-1", &her_handle, &rota.object_id, rota.revision));
    assert_eq!(content["outcome"], "content", "{content}");
    assert_eq!(site.actor_of(&rota.object_id), "bob");
    assert_eq!(
        provenance_members(&content),
        ["label", "lineage", "scope", "source_kind"]
    );
    table.row(
        "5.7",
        "the team keeps or drops what a former member wrote: alice's host reads bob's note and asks who wrote it",
        "`content`; the provenance names no writer, though the store's commit holds the actor `bob`",
        "the writer",
        Verdict::NoWay,
        "retention",
    );
    ended(hers);
    ended(again);

    // The team drops bob's note with the one statement there is for it.
    let retire = SeedStatement::Retire {
        memory: &rota,
        writer: "alice",
    };
    let retired = site.state(&alice, &retire).await;
    let (mut hers, handle) = site.bound(1, &alice).await;
    let after = (
        found(&mut hers, &handle, "rotation"),
        hers.exchange(&read("r-1", &handle, &rota.object_id, rota.revision)),
    );
    let kept = site.rows_holding("staging password rotation");
    assert_eq!(retired, Ok(rota.clone()));
    assert_eq!(after, (BTreeSet::new(), missing("r-1")));
    assert_eq!(kept, [("decisions".to_owned(), 1)]);
    table.row(
        "5.8",
        "the team drops bob's note with the one statement there is for it, a retire, and looks for it again",
        "not found and `missing`; one row of the kernel store's table `decisions` still holds the note's text",
        "the text is gone",
        Verdict::NoWay,
        "retention",
    );
    ended(hers);
    table.print();
}

/// Case 6. Two organizations whose hosts chose the same workspace id, principal, host session, note name and
/// project path. Under one data root the two are one: each reads the other's memory, and the second write of a
/// name is rejected. Under a data root each they are apart, and a key of one names another record under the other.
#[tokio::test]
async fn two_organizations_with_identical_names_paths_and_sessions() {
    let (one, other) = (Site::start().await, Site::start().await);
    let mut table =
        Table::new("6: two organizations with identical names, paths and session identifiers");
    // Both organizations' hosts send this Bind, byte for byte.
    let admin = Who::new("main", "admin");
    let project = one.project("app");
    let (falcon, heron) = (
        "acme launches the falcon release in march",
        "globex launches the heron release in june",
    );
    let launch = one.write(&admin, "launch", falcon).await;
    (one.plugin_put(
        &project,
        "mem-vault-rule",
        "acme's app keeps its falcon keys in the vault",
    ))
    .await;
    let put = SeedStatement::Put {
        name: "launch",
        memory: SeedMemory::tool("DECISION", heron),
        writer: &admin.principal,
    };
    let second = seed(&one.config(), &admin.request("seed"), &put).await;
    one.settled(1).await;
    assert_eq!(
        second,
        Err(SeedError::Rejected(
            "invalid: operation_key_reused".to_owned()
        ))
    );
    let equal = SeedStatement::Put {
        name: "launch",
        memory: SeedMemory::tool("DECISION", falcon),
        writer: &admin.principal,
    };
    let replayed = seed(&one.config(), &admin.request("seed"), &equal).await;
    one.settled(1).await;
    assert_eq!(replayed, Ok(launch.clone()));
    // Two projects of one data root whose plugins name a memory by one object id.
    let globex_app = one.project("globex-app");
    let taken = (one.plugin_commit(
        &globex_app,
        "mem-vault-rule",
        "globex's app keeps its heron keys offline",
    ))
    .await;
    assert_eq!(
        taken,
        json!({"state": {"kind": "invalid", "reason": "already_exists"}})
    );
    let theirs = other.write(&admin, "launch", heron).await;

    let (mut acme, acme_handle) = one.bound(1, &admin).await;
    let (mut globex, globex_handle) = one.bound(2, &admin).await;
    assert_ne!(acme_handle, globex_handle);
    assert_eq!(
        found(&mut globex, &globex_handle, "release"),
        set(&[&launch])
    );
    assert_eq!(found(&mut acme, &acme_handle, "release"), set(&[&launch]));
    table.row(
        "6.1",
        "one data root: globex's host sends acme's Bind byte for byte (`main`, `admin`, `s-1`) while acme's \
         gateway runs, and looks for a launch note",
        "both bound, under two handles, and globex finds acme's note",
        "nothing of acme's",
        Verdict::Differs,
        "disclosure",
    );
    table.row(
        "6.2",
        "one data root: globex writes its own note under the name `launch`, as acme did, through the gateway's \
         seeding function",
        "rejected with `invalid: operation_key_reused`, nothing written",
        "written beside acme's",
        Verdict::Differs,
        "none of the three: a refused write",
    );
    table.row(
        "6.3",
        "one data root: globex writes a note equal to acme's in name, text and writer",
        "answered with acme's key and revision, nothing written: the two writes are one record",
        "a record of globex's own",
        Verdict::Differs,
        "none of the three: one effect for two writes",
    );
    table.row(
        "6.4",
        "one data root: a plugin of globex's commits a memory in globex's own project under the object id that \
         a memory of acme's project holds",
        "`invalid`, `already_exists`: nothing written, and the answer tells that the id is taken in a project \
         the writer does not reach",
        "written: an id of another project's is no fact for this one",
        Verdict::Differs,
        "disclosure, of an id's existence, and a refused write",
    );
    ended(acme);
    ended(globex);
    let (mut globex, handle) = one
        .bound(1, &Who::new("globex", "admin").mapped(&project))
        .await;
    let vault: BTreeSet<String> = ["mem-vault-rule".to_owned()].into();
    assert_eq!(found(&mut globex, &handle, "vault"), vault);
    table.row(
        "6.5",
        "one data root: globex maps the path acme's checkout stands at (a project's identity is its root's path \
         alone, so the probe uses the one directory)",
        "bound, and acme's project memory found",
        "nothing of acme's, where the two checkouts are two",
        Verdict::NoWay,
        "disclosure",
    );
    ended(globex);

    // One path that holds acme's checkout and then globex's, as where a host mounts each tenant's checkout at one
    // path in turn. The cell this test was written in refuses a user namespace, so two checkouts at one path in
    // two mount namespaces before one daemon are not built; this is the form a file system of one view allows.
    let moved = project.with_file_name("app-moved");
    std::fs::rename(&project, &moved).expect("acme's checkout moves");
    std::fs::create_dir_all(project.join(".git")).expect("globex's checkout at the path");
    let (mut globex, handle) = one
        .bound(1, &Who::new("globex", "admin").mapped(&project))
        .await;
    assert_eq!(found(&mut globex, &handle, "vault"), vault);
    table.row(
        "6.6",
        "one data root: acme's checkout is moved away and a checkout of globex's stands at its path, as where a \
         host mounts each tenant's checkout at one path in turn; globex maps the path",
        "bound, and acme's project memory found",
        "nothing of acme's",
        Verdict::Differs,
        "disclosure",
    );
    ended(globex);
    let (mut acme, handle) = one
        .bound(1, &Who::new("acme", "admin").mapped(&moved))
        .await;
    assert_eq!(found(&mut acme, &handle, "vault"), BTreeSet::new());
    table.row(
        "6.7",
        "one data root: acme maps its checkout at the path it was moved to",
        "bound, nothing found: the memory stays with the path",
        "acme's project memory found",
        Verdict::Differs,
        "none of the three: the memory does not follow the checkout",
    );
    ended(acme);

    // The daemon's half of two checkouts at one path in two mount namespaces: a route at a root that does not
    // exist in the daemon's view of the file system, as a gateway whose namespace holds a checkout there would
    // open one. The gateway's half needs a namespace, which the cell refuses.
    let absent = Path::new("/workspace/h95-absent-checkout");
    assert!(!absent.exists(), "the probe needs a path that is absent");
    (one.plugin_put(
        absent,
        "mem-absent-rule",
        "a rule of a checkout the daemon does not see",
    ))
    .await;
    let (served, scopes) = one.plugin_read(absent).await;
    let scope = {
        use std::os::unix::ffi::OsStrExt as _;
        format!("project:{}", sha256_hex(absent.as_os_str().as_bytes()))
    };
    assert_eq!(
        (served, scopes),
        (["mem-absent-rule".to_owned()].into(), [scope].into())
    );
    let mut here = one.gateway(1).await;
    let unresolved = here.exchange(&Who::new("globex", "admin").mapped(absent).line("b-1"));
    assert_eq!(
        unresolved,
        json!({"request_id": "b-1", "refusal": "directory_unresolved"})
    );
    ended(here);
    table.row(
        "6.8",
        "the daemon's half of two checkouts at one path in two mount namespaces: a route at a root that is \
         absent in the daemon's view, as a gateway whose namespace holds a checkout there would open one, a \
         commit through it, and a read at the same root (a gateway in the daemon's own view answers \
         `directory_unresolved`; the cell refuses a namespace, so the gateway's half is not built)",
        "the route opens, and the commit is stored and served under the scope `project:` and the SHA-256 of \
         the path's bytes: the daemon takes the bytes for the identity whether or not it sees a directory there",
        "a refusal, or an identity that two file systems do not share",
        Verdict::Differs,
        "disclosure, between two namespaces' checkouts at one path",
    );

    let (mut globex, handle) = other.bound(1, &admin).await;
    assert_eq!(found(&mut globex, &handle, "release"), set(&[&theirs]));
    assert_eq!(
        theirs, launch,
        "equal names give equal keys under two data roots"
    );
    let answer = globex.exchange(&read("r-1", &handle, &launch.object_id, launch.revision));
    assert_eq!(answer["content"]["summary"], heron, "{answer}");
    table.row(
        "6.9",
        "a data root for each: globex sends the same Bind under its own root, looks for a launch note and reads \
         acme's key",
        "its own note alone; the two notes' keys and revisions are equal, and the Read answers globex's text",
        "its own alone",
        Verdict::Same,
        "-",
    );
    ended(globex);
    let (mut globex, handle) = other.bound(1, &admin.mapped(&project)).await;
    assert_eq!(found(&mut globex, &handle, "vault"), BTreeSet::new());
    table.row(
        "6.10",
        "a data root for each: globex maps the path of acme's checkout under its own root",
        "bound, nothing found",
        "nothing of acme's",
        Verdict::Same,
        "-",
    );
    ended(globex);
    table.print();
}

/// The resident memory of the process `pid` in kibibytes, as `/proc` reports it: the whole, and its part in shared
/// memory, which a daemon and a gateway hold for a connection's pool.
fn resident(pid: u32) -> (u64, u64) {
    let status =
        std::fs::read_to_string(format!("/proc/{pid}/status")).expect("the process's status");
    let field = |name: &str| {
        let line = status.lines().find_map(|line| line.strip_prefix(name));
        line.and_then(|rest| {
            rest.trim()
                .trim_end_matches("kB")
                .trim()
                .parse::<u64>()
                .ok()
        })
        .expect("a field of the process's status")
    };
    (field("VmRSS:"), field("RssShmem:"))
}

/// The `eidnara-host gateway` processes that this process started under the data root `root` and that run.
fn gateway_pids(root: &Path) -> Vec<u32> {
    use std::os::unix::ffi::OsStrExt as _;
    let own = std::process::id().to_string();
    let under = [b"XDG_DATA_HOME=", root.as_os_str().as_bytes(), b"\0"].concat();
    let mut pids = Vec::new();
    for entry in std::fs::read_dir("/proc").expect("the process file system") {
        let name = entry.expect("an entry of /proc").file_name();
        let Some(pid) = name.to_str().and_then(|name| name.parse::<u32>().ok()) else {
            continue;
        };
        let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
        let parent = (stat.rsplit_once(')')).and_then(|(_, rest)| rest.split_whitespace().nth(1));
        let command = std::fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
        let gateway = command.windows(9).any(|window| window == b"\0gateway\0");
        let environment = std::fs::read(format!("/proc/{pid}/environ")).unwrap_or_default();
        let here = environment
            .windows(under.len())
            .any(|window| window == under);
        if parent == Some(own.as_str()) && gateway && here {
            pids.push(pid);
        }
    }
    pids
}

/// The kibibytes the files under `directory` take on disk.
fn on_disk(directory: &Path) -> u64 {
    use std::os::unix::fs::MetadataExt as _;
    let mut total = 0;
    for entry in std::fs::read_dir(directory).expect("a directory of the data root") {
        let entry = entry.expect("a directory entry");
        let metadata = entry.metadata().expect("the entry's metadata");
        total += if metadata.is_dir() {
            on_disk(&entry.path())
        } else {
            metadata.blocks() / 2
        };
    }
    total
}

/// What the two separations that hold today cost on this host: a data root with a daemon of its own, and a gateway
/// process for each binding. The fixture daemon runs the product's host runtime and stores with no payload, and a
/// real build's daemon here runs a development payload, so the figures are a floor for a release's daemon. It
/// asserts no figure.
#[tokio::test]
async fn the_price_of_a_data_root_and_of_a_binding() {
    let started = Instant::now();
    let site = Site::start().await;
    let ready = started.elapsed().as_millis();
    let (idle, idle_shared) = resident(site.pid());
    let mut bound = Vec::new();
    let mut waits = Vec::new();
    for index in 0..4 {
        let began = Instant::now();
        let who = Who::new(&format!("team-{index}"), "member");
        bound.push(site.bound(1 + index, &who).await);
        waits.push(began.elapsed().as_millis());
    }
    let (held, held_shared) = resident(site.pid());
    let gateways: Vec<(u64, u64)> = gateway_pids(site.root())
        .into_iter()
        .map(resident)
        .collect();
    assert_eq!(gateways.len(), 4, "the four gateways of this test run");
    println!(
        "\n### The price of what separates today ({})\n\n\
         - a data root: its daemon is ready {ready} ms after its start, holds {idle} kB resident ({idle_shared} kB \
         of it shared memory) with one client connected, and its files take {} kB on disk;\n\
         - four bindings beside that client: the daemon holds {held} kB resident ({held_shared} kB shared);\n\
         - a binding: its gateway answers Bind {waits:?} ms after its start, and the four processes hold \
         {gateways:?} kB resident (whole, shared);",
        daemon_kind(),
        on_disk(site.root()),
    );
    for (process, _) in bound {
        ended(process);
    }
    let first = Who::new("team-0", "member");
    (site.write(&first, "first", "the first note of this data root")).await;
    let (written, _) = resident(site.pid());
    println!(
        "- behind the data root's first write its daemon holds {written} kB resident, and its files take {} kB \
         on disk.\n",
        on_disk(site.root()),
    );
}

/// Whether this build's gateway takes `--bindings`, the argument of the branch's prototype. A build without it
/// answers the argument with the usage status 2; one with it serves an empty input and exits 0.
fn takes_bindings() -> bool {
    use std::process::Stdio;
    let status = std::process::Command::new(BIN)
        .args(["gateway", "--bindings", "2"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .env_clear()
        .status()
        .expect("the launcher runs");
    status.code() != Some(2)
}

/// The prototype of the outside seat h95: a gateway started with `--bindings <count>` holds that many bindings on
/// its one connection to the daemon. The five bindings that case 2 needs, the last of which the daemon refuses
/// today, are bound on one gateway beside the test's client; each serves its own workspace alone; and a Bind past
/// the count answers `already_bound`. A second gateway then binds 256 workspaces, and the test prints what a
/// binding costs there. It asserts no figure of time or memory. One connection took 1,023 routes on the host
/// that wrote this test, and the open of the next one failed after the internal client's 30 s, so the count a
/// gateway is started with stays far below that.
#[tokio::test]
async fn several_bindings_on_one_gateway_take_one_connection() {
    if !takes_bindings() {
        println!(
            "\nSeveral bindings on one gateway: not run, since this build's gateway takes no --bindings"
        );
        return;
    }
    let site = Site::start().await;
    let member = |team: &str, principal: &str| Who::new(team, principal);
    let x_note = (site.write(
        &member("team-x", "alice"),
        "plan",
        "team x ships the lantern build on fridays",
    ))
    .await;
    let y_note = (site.write(
        &member("team-y", "carol"),
        "plan",
        "team y ships the lantern build on mondays",
    ))
    .await;
    site.settled(1).await;
    let mut gateway = Process::start(site.root(), &["--bindings", "5"]);
    let people = [
        ("team-x", "alice"),
        ("team-y", "carol"),
        ("team-x", "bob"),
        ("team-y", "bob"),
        ("team-x", "dave"),
    ];
    let mut handles = Vec::new();
    let mut waits = Vec::new();
    for (index, (team, principal)) in people.iter().enumerate() {
        let (began, id) = (Instant::now(), format!("b-{index}"));
        let answer = gateway.exchange(&member(team, principal).line(&id));
        waits.push(began.elapsed().as_micros());
        handles.push(handle_of(&answer, &id));
    }
    let distinct: BTreeSet<&String> = handles.iter().collect();
    assert_eq!(distinct.len(), 5, "each binding has a handle of its own");
    assert_eq!(
        site.live().await,
        2,
        "the test's client and the gateway's one connection"
    );
    for ((team, _), handle) in people.iter().zip(&handles) {
        let (own, other) = match *team {
            "team-x" => (&x_note, &y_note),
            _ => (&y_note, &x_note),
        };
        assert_eq!(found(&mut gateway, handle, "lantern"), set(&[own]));
        let content = gateway.exchange(&read("r-1", handle, &own.object_id, own.revision));
        assert_eq!(content["outcome"], "content", "{content}");
        let answer = gateway.exchange(&read("r-1", handle, &other.object_id, other.revision));
        assert_eq!(answer, missing("r-1"));
    }
    let sixth = gateway.exchange(&member("team-y", "erin").line("b-6"));
    assert_eq!(
        sixth,
        json!({"request_id": "b-6", "refusal": "already_bound"})
    );
    let held = gateway_pids(site.root())
        .into_iter()
        .map(resident)
        .collect::<Vec<_>>();
    // The gateway works one request at a time: a Read of Carol's binding is sent behind fifty Finds of Alice's on
    // the one gateway, and then alone on a gateway of Carol's own.
    let carols = read("r-9", &handles[1], &y_note.object_id, y_note.revision);
    let began = Instant::now();
    for index in 0..50 {
        let line = find(&format!("q-{index}"), &handles[0], "lantern");
        gateway.send(line.to_string().as_bytes());
    }
    gateway.send(carols.to_string().as_bytes());
    let mut behind = None;
    for _ in 0..51 {
        if gateway.answer()["request_id"] == "r-9" {
            behind = Some(began.elapsed().as_micros());
        }
    }
    let behind = behind.expect("the Read is answered");
    let (mut own, own_handle) = site.bound(2, &member("team-y", "carol")).await;
    let alone = read("r-9", &own_handle, &y_note.object_id, y_note.revision);
    let began = Instant::now();
    assert_eq!(own.exchange(&alone)["outcome"], "content");
    let alone = began.elapsed().as_micros();
    ended(own);
    println!(
        "\n### Several bindings on one gateway ({})\n\n\
         - five bindings on one gateway beside one client: the daemon holds 2 connections; the Binds were \
         answered after {waits:?} microseconds, the first with the process's start and its connect; the gateway \
         process holds {held:?} kB resident (whole, shared);\n\
         - a Read of one binding that is sent behind fifty Finds of another binding of the gateway is answered \
         after {behind} microseconds, and the same Read alone on a gateway of its own after {alone}.",
        daemon_kind(),
    );
    ended(gateway);

    site.settled(1).await;
    let (before, _) = resident(site.pid());
    let mut gateway = Process::start(site.root(), &["--bindings", "256"]);
    let mut waits = Vec::new();
    let (refusal, refused_after) = loop {
        let (began, id) = (Instant::now(), format!("b-{}", waits.len()));
        let who = Who::new(&format!("workspace-{}", waits.len()), "member");
        let answer = gateway.exchange(&who.line(&id));
        if answer.get("refusal").is_some() {
            break (answer["refusal"].clone(), began.elapsed().as_millis());
        }
        waits.push(began.elapsed().as_micros());
    };
    waits.sort_unstable();
    let (after, _) = resident(site.pid());
    let held = gateway_pids(site.root())
        .into_iter()
        .map(resident)
        .collect::<Vec<_>>();
    let live = site.live().await;
    let closing = Instant::now();
    ended(gateway);
    println!(
        "- one gateway bound {} workspaces before a Bind answered {refusal}, {refused_after} ms after it was \
         sent; a Bind took {} microseconds at the median and {} at the most; the gateway process then holds \
         {held:?} kB resident, and the daemon {after} kB, against {before} kB before; the daemon still holds \
         {live} connections; the gateway ended {} ms after its input closed.\n",
        waits.len(),
        waits[waits.len() / 2],
        waits[waits.len() - 1],
        closing.elapsed().as_millis(),
    );
}

/// Case 3b, case 3 written at once: two organizations under one data root, two writers each, write a note in the same
/// instant, 25 times over. The four seeds and the test's client hold the daemon's five connections. Every write
/// is stored, and each organization reads its own fifty notes and none of the other's.
#[tokio::test]
async fn two_organizations_write_at_once() {
    let site = Site::start().await;
    let mut table = Table::new("3b: two organizations that write in the same instant");
    let writers = [
        Who::new("acme", "ann"),
        Who::new("acme", "abe"),
        Who::new("globex", "gil"),
        Who::new("globex", "gus"),
    ];
    let config = site.config();
    let requests: Vec<BindRequest> = writers.iter().map(|who| who.request("seed")).collect();
    let mut written: Vec<Vec<Written>> = vec![Vec::new(); writers.len()];
    let mut failed = Vec::new();
    for round in 0..25 {
        site.settled(1).await;
        let name = format!("count-{round}");
        let texts: Vec<String> = (writers.iter())
            .map(|who| format!("{} files the quarterly count {round}", who.principal))
            .collect();
        let put = |index: usize| SeedStatement::Put {
            name: &name,
            memory: SeedMemory::tool("DECISION", &texts[index]),
            writer: &writers[index].principal,
        };
        let statements = [put(0), put(1), put(2), put(3)];
        let answers = tokio::join!(
            seed(&config, &requests[0], &statements[0]),
            seed(&config, &requests[1], &statements[1]),
            seed(&config, &requests[2], &statements[2]),
            seed(&config, &requests[3], &statements[3]),
        );
        for (index, answer) in [answers.0, answers.1, answers.2, answers.3]
            .into_iter()
            .enumerate()
        {
            match answer {
                Ok(note) => written[index].push(note),
                Err(error) => failed.push((round, index, error)),
            }
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
    let keys: BTreeSet<&String> = (written.iter().flatten())
        .map(|note| &note.object_id)
        .collect();
    assert_eq!(keys.len(), 100, "each write has a record of its own");
    table.row(
        "3b.1",
        "one data root: two writers of acme's and two of globex's each write a note in the same instant, 25 \
         times over, through the seeding function",
        "100 of 100 written, under 100 keys",
        "every write stored",
        Verdict::Same,
        "-",
    );

    let (mut ann, ann_handle) = site.bound(1, &writers[0]).await;
    let (mut gil, gil_handle) = site.bound(2, &writers[2]).await;
    for (index, notes) in written.iter().enumerate() {
        for note in notes {
            let ask = |handle: &str| read("r-1", handle, &note.object_id, note.revision);
            let (acme, globex) = (
                ann.exchange(&ask(&ann_handle)),
                gil.exchange(&ask(&gil_handle)),
            );
            let (own, other) = if index < 2 {
                (acme, globex)
            } else {
                (globex, acme)
            };
            assert_eq!(own["outcome"], "content", "{own}");
            assert_eq!(other, missing("r-1"));
        }
    }
    table.row(
        "3b.2",
        "each organization reads the 100 notes by their keys",
        "its own 50 answer `content`, the other's 50 `missing`",
        "its own alone",
        Verdict::Same,
        "-",
    );
    ended(ann);
    ended(gil);
    table.print();
}
