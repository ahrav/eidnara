use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use daemon::kernel_route_fixtures::{commit_request, read_request, route_identity, sha256_hex};
use host_runtime::{Client, RouteTarget, TargetKind};
use portable_contract::BindRequest;
use portable_gateway::{GatewayConfig, SeedError, SeedMemory, SeedStatement, Written, seed};
use serde_json::{Value, json};

use super::support::direct_host::{FixtureProcess, Launch, request_json, wait_for_store};
use super::support::gateway_process::{GatewayProcess as Process, find, handle_of};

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
    pub fn start(scratch: &Path) -> Self {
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
pub struct Site {
    daemon: Running,
    client: Client,
    scratch: tempfile::TempDir,
    _state: tempfile::TempDir,
}

impl Site {
    pub async fn start() -> Self {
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

    pub fn config(&self) -> GatewayConfig {
        GatewayConfig::new(self.connection_file())
            .with_home(Some(self.scratch.path().join("home")))
            .with_reserved_probe(self.scratch.path().join("no-reserved-path"))
    }

    /// A directory with a `.git` entry under the site's scratch directory, by its real path.
    pub fn project(&self, name: &str) -> PathBuf {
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
    pub async fn settled(&self, held: u64) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while self.live().await > held {
            assert!(Instant::now() < deadline, "a connection was never released");
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }

    /// Writes `text` under `name` in the workspace `who` binds, through a Bind of `who`'s own principal and host
    /// session and with that principal as the commit's actor, once no gateway holds a connection, and waits for the
    /// seed's connection to end. A test writes while none of its gateways runs.
    pub async fn write(&self, who: &Who, name: &str, text: &str) -> Written {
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
    pub async fn state(
        &self,
        who: &Who,
        statement: &SeedStatement<'_>,
    ) -> Result<Written, SeedError> {
        self.settled(1).await;
        let answer = seed(&self.config(), &who.request("seed"), statement).await;
        self.settled(1).await;
        answer
    }

    /// Writes one memory through a route at `root` with the harness `opencode`, as a plugin's memory tool does.
    pub async fn plugin_put(&self, root: &Path, object_id: &str, summary: &str) {
        let answer = self.plugin_commit(root, object_id, summary).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
    }

    /// The daemon's answer to a plugin's commit of one memory under `object_id` at `root`.
    pub async fn plugin_commit(&self, root: &Path, object_id: &str, summary: &str) -> Value {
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
    pub async fn plugin_read(&self, root: &Path) -> (BTreeSet<String>, BTreeSet<String>) {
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
    pub fn holding(&self, needle: &str) -> Vec<String> {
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
    pub async fn gateway(&self, held: u64) -> Process {
        self.settled(held).await;
        Process::start(self.root(), &[])
    }

    /// A gateway process bound as `who`, and the binding's handle.
    pub async fn bound(&self, held: u64, who: &Who) -> (Process, String) {
        let mut process = self.gateway(held).await;
        let handle = handle_of(&process.exchange(&who.line("b-1")), "b-1");
        (process, handle)
    }

    /// The tables of the kernel's store with the count of their rows that hold `needle` in a column, for each table
    /// that has one.
    pub fn rows_holding(&self, needle: &str) -> Vec<(String, i64)> {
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
    pub fn actor_of(&self, object_id: &str) -> String {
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
pub struct Who {
    pub workspace: String,
    pub principal: String,
    pub host_session: String,
    pub directory: Option<PathBuf>,
}

impl Who {
    /// A Bind of `workspace` for `principal`, with the host session `s-1` and no statement.
    pub fn new(workspace: &str, principal: &str) -> Self {
        Self {
            workspace: workspace.to_owned(),
            principal: principal.to_owned(),
            host_session: "s-1".to_owned(),
            directory: None,
        }
    }

    /// The same Bind with the statement that the workspace is the existing project at `directory`.
    pub fn mapped(&self, directory: &Path) -> Self {
        Self {
            directory: Some(directory.to_path_buf()),
            ..self.clone()
        }
    }

    pub fn request(&self, request_id: &str) -> BindRequest {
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
    pub fn line(&self, request_id: &str) -> Value {
        json!({"bind": serde_json::to_value(self.request(request_id)).expect("a Bind encodes")})
    }
}

/// The words a row's class takes, in the order of the counts line.
const CLASSES: [&str; 4] = [
    "unauthorized_disclosure",
    "prohibited_retention",
    "duplicate_effect",
    "none",
];

/// A row of the registry: a probe whose answer is not the one isolation requires.
#[derive(Clone, Copy, Debug, Default)]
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
    let lines = include_str!("findings.tsv").lines();
    lines
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            let [name, case, verdict, class, unit, answer] = fields[..] else {
                panic!("a row of the registry has not six fields: {line:?}");
            };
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

/// How a probe reports itself once its assertions held.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Report {
    Same,
    Registered,
}

/// Where the probes of a case and its rows of the registry disagree: `pinned` holds the names the case has,
/// `reported` the probes that ran, and `rows` the names of the case's rows.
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
    }
    for name in rows {
        if !reported.contains(&(name, Report::Registered)) {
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
}

impl Table {
    pub fn new(case: &'static str, title: &'static str) -> Self {
        Self {
            case,
            title,
            reported: Vec::new(),
            lines: Vec::new(),
        }
    }

    fn report(&mut self, name: &'static str, report: Report, cells: String) {
        let taken = self.reported.iter().any(|(probe, _)| *probe == name);
        assert!(!taken, "two probes are named {name}");
        self.reported.push((name, report));
        self.lines.push(format!("| {name} | {cells} |"));
    }

    /// A probe whose answer is the one isolation requires, or stands by a duty the contract gives the host: its
    /// name, what was sent, what the build answered, and what isolation requires or the host owes.
    pub fn same(&mut self, name: &'static str, probe: &str, answered: &str, requires: &str) {
        let cells = format!("{probe} | {answered} | {requires} | same | - | -");
        self.report(name, Report::Same, cells);
    }

    /// A probe whose answer is not the one isolation requires: its name, what was sent and what isolation
    /// requires. The registry holds the rest.
    pub fn registered(&mut self, name: &'static str, probe: &str, requires: &str) {
        let row = findings().into_iter().find(|row| row.name == name);
        let row = row.unwrap_or_default();
        let cells = format!(
            "{probe} | {} | {requires} | {} | {} | {}",
            row.answer, row.verdict, row.class, row.unit
        );
        self.report(name, Report::Registered, cells);
    }

    /// Prints the table, and fails where the case's probes, its `pinned` names and its rows disagree.
    pub fn finish(self, pinned: &[&str]) {
        println!(
            "\n### Case {}: {} ({})\n\n\
             | row | probe | answered today | isolation requires | verdict | class | unit |\n\
             | --- | --- | --- | --- | --- | --- | --- |\n{}\n",
            self.case,
            self.title,
            daemon_kind(),
            self.lines.join("\n")
        );
        let rows = findings().into_iter().filter(|row| row.case == self.case);
        let rows: Vec<&str> = rows.map(|row| row.name).collect();
        assert_eq!(faults(pinned, &self.reported, &rows), Vec::<String>::new());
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

/// The counts line of a run of record: one for each row of the registry, in the row's class.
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
    assert!(
        rows.iter()
            .all(|row| ["1", "2", "3", "4", "5", "6"].contains(&row.case))
            && rows.is_sorted_by(|one, next| place(one) < place(next)),
        "the rows are not one a probe, sorted by case and number: {rows:?}"
    );
    let figures: Vec<String> = (CLASSES.iter().zip(counts))
        .map(|(class, count)| format!("{class}={count}"))
        .collect();
    println!("isolation-counts {}", figures.join(" "));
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
pub fn keys(found: &Value) -> BTreeSet<String> {
    let results = found["results"]
        .as_array()
        .unwrap_or_else(|| panic!("{found}"));
    results
        .iter()
        .map(|result| result["key"].as_str().expect("a key").to_owned())
        .collect()
}

pub fn set(keys: &[&Written]) -> BTreeSet<String> {
    keys.iter()
        .map(|written| written.object_id.clone())
        .collect()
}

/// A Find of `query` on `process` and the keys it answers, with the memory source's report `complete`.
pub fn found(process: &mut Process, handle: &str, query: &str) -> BTreeSet<String> {
    let answer = process.exchange(&find("f-1", handle, query));
    assert_eq!(answer["sources"][0]["outcome"], "complete", "{answer}");
    keys(&answer)
}

pub fn missing(request_id: &str) -> Value {
    json!({"request_id": request_id, "outcome": "missing"})
}

/// Ends a gateway by closing its input: it exits 0 with no answer line left unread.
pub fn ended(process: Process) {
    let (status, left, _) = process.finish();
    assert_eq!((status, left), (0, Vec::<String>::new()));
}

/// The members of a content answer's provenance.
pub fn provenance_members(content: &Value) -> Vec<String> {
    let provenance = content["provenance"]
        .as_object()
        .unwrap_or_else(|| panic!("{content}"));
    provenance.keys().cloned().collect()
}
