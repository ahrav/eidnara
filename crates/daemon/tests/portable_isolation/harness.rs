//! What the six cases share: a site (a daemon under a data root of its own, the test's client, its gateways and two
//! of the writes a host has), the members of a Bind, the registry's reader, and the check of a case's names against
//! its rows, with the tests of that check, of the registry, of the site and of the gateway process's reader.

use std::any::Any;
use std::collections::{BTreeMap, BTreeSet};
use std::os::unix::fs::PermissionsExt as _;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use daemon::kernel_route_fixtures::{commit_request, read_request, route_identity, sha256_hex};
use host_runtime::{Client, ClientRoute, RouteTarget, TargetKind};
use portable_contract::BindRequest;
use portable_gateway::{GatewayConfig, SeedError, SeedMemory, SeedStatement, Written, seed};
use serde_json::{Value, json};

use super::cited::ruling;
use super::support::direct_host::{Launch, request_json, wait_for_store};
use super::support::gateway_process::{GatewayProcess as Process, find, handle_of, read};

/// The variable that chooses the daemon of a run: with the value `build` each data root gets a daemon of this
/// crate's own `eidnara-host`, started with a development payload as the conformance suite's real-build provider
/// starts one; with any other value, or unset, it gets the fixture daemon.
const DAEMON_VARIABLE: &str = "PORTABLE_ISOLATION_DAEMON";

/// A daemon of the run's kind, which ends when it is dropped, and its data root. The fixture daemon writes its log
/// under the data root, as a real build's does.
fn start_daemon(config_home: &Path) -> (Box<dyn Any>, PathBuf) {
    if real_build() {
        return start_build();
    }
    let state = closed_directory();
    let root = std::fs::canonicalize(state.path()).expect("the state root resolves");
    let log = std::fs::File::create(root.join("daemon.log")).expect("the daemon's log");
    let launch = Launch::at(root.clone()).config_home(config_home);
    let start = AssertUnwindSafe(|| launch.stderr(log.into()).start());
    let fixture = catch_unwind(start).unwrap_or_else(|_| {
        let log = std::fs::read_to_string(root.join("daemon.log")).unwrap_or_default();
        panic!("the fixture daemon did not start; its log: {log}")
    });
    (Box::new((fixture, state)), root)
}

/// A temporary directory that is closed to other users from its creation on.
fn closed_directory() -> tempfile::TempDir {
    let mode = std::fs::Permissions::from_mode(0o700);
    let directory = tempfile::Builder::new().permissions(mode).tempdir();
    directory.expect("a temporary directory")
}

/// A daemon that `eidnara-host start` started with a development payload.
#[cfg(target_os = "linux")]
fn start_build() -> (Box<dyn Any>, PathBuf) {
    let scene = super::support::held_calls::Scene::new();
    let root = scene.data_root();
    let mode = std::fs::Permissions::from_mode(0o700);
    std::fs::set_permissions(&root, mode).expect("the data root's mode");
    let started = scene.start();
    assert_eq!(
        (&started["ok"], &started["state"]),
        (&json!(true), &json!("running")),
        "{started}"
    );
    (Box::new(scene), root)
}

#[cfg(not(target_os = "linux"))]
fn start_build() -> (Box<dyn Any>, PathBuf) {
    panic!("{DAEMON_VARIABLE}=build serves Linux x64 gnu alone");
}

/// A route at `root` with the harness `opencode`, as a plugin opens one.
async fn open_route(client: &Client, root: &Path, session: &str) -> ClientRoute {
    let target = RouteTarget {
        module_id: "context".to_owned(),
        kind: TargetKind::ToolProvider,
    };
    let identity = route_identity(root, "opencode", session);
    let route = client.open_route(target, identity).await;
    route.expect("route opens")
}

/// What a plugin's route is served: the text of each memory by its object id, the memories that the other rows copy,
/// and the scope ids of all rows.
pub struct PluginRead {
    pub memories: BTreeMap<String, String>,
    pub copied: BTreeSet<String>,
    pub scopes: BTreeSet<String>,
}

/// The kernel's store, by its path below the data root.
pub const KERNEL_STORE: &str = "eidnara/context/kernel/kernel.sqlite";

/// The Memory Store: the sessions, their history and the capture's queue, by its path below the data root.
pub const MEMORY_STORE: &str = "eidnara/context/store.db";

/// One daemon under a data root of its own, and a client of the test's own, which holds one of the
/// connections the daemon admits.
pub struct Site {
    _daemon: Box<dyn Any>,
    root: PathBuf,
    connection_file: PathBuf,
    pub client: Client,
    /// Where the fixture daemon reads its user tier; a real build's daemon gets none.
    pub config_home: PathBuf,
    scratch: tempfile::TempDir,
}

impl Site {
    pub async fn start() -> Self {
        let scratch = closed_directory();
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
            _daemon: daemon,
            root,
            connection_file,
            client,
            config_home,
            scratch,
        };
        let project = site.project("readiness-project");
        let route = open_route(&site.client, &project, "readiness").await;
        wait_for_store(&site.client, route, "readiness").await;
        site
    }

    pub fn config(&self) -> GatewayConfig {
        GatewayConfig::new(self.connection_file.clone())
            .with_home(Some(self.scratch.path().join("home")))
            .with_reserved_probe(self.scratch.path().join("no-reserved-path"))
    }

    /// A new directory with a `.git` entry under the site's scratch directory, by its real path. A name that the site
    /// has given already fails, so that two projects of a probe are two.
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
    async fn live(&self) -> u64 {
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

    /// Writes `text` under `name` in the workspace `who` binds, through a Bind of `who`'s own principal and host
    /// session and with that principal as the commit's actor, once no gateway holds a connection, and waits for the
    /// seed's connection to end. No gateway of the site runs meanwhile.
    pub async fn write(&self, who: &Who, name: &str, text: &str) -> Written {
        let statement = SeedStatement::Put {
            name,
            memory: SeedMemory::tool("DECISION", text),
            writer: &who.principal,
        };
        (self.state(who, &statement).await)
            .unwrap_or_else(|error| panic!("the memory {name:?} was not written: {error}"))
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
        let route = open_route(&self.client, root, "plugin-session").await;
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

    /// What a route at `root` with the harness `opencode` is served on the explicit-search surface, as one whole page.
    /// A real build's daemon publishes source descriptors of each memory for its search projection, some time behind
    /// the write, and the read serves them beside it. A descriptor names its memory and holds none of its text; it is
    /// called a copy here. A row that is neither a memory nor a copy of a memory served here fails the probe.
    pub async fn plugin_read(&self, root: &Path) -> PluginRead {
        let route = open_route(&self.client, root, "reader").await;
        let request = read_request(root, "reader", "explicit_search", None);
        let read = request_json(&self.client, route, request).await;
        self.client.close_route(route).await.expect("route closes");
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
                let summary = &row["decision"]["payload"]["summary"];
                (text(&row["object"]["object_id"]), text(summary))
            })
            .collect();
        // Read behind the answer, so that the store holds each descriptor the route served.
        let copies = self.copies();
        let copied = (others.iter())
            .map(|row| {
                let memory = copies.get(&text(&row["object"]["object_id"]));
                let memory = memory.filter(|memory| memories.contains_key(*memory));
                memory.unwrap_or_else(|| {
                    panic!("a row that is no memory and no copy of one served: {row}")
                })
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
                let payload: Value = serde_json::from_slice(&payload).expect("a JSON payload");
                let detail = payload["detail"].as_str().expect("the payload's detail");
                let detail: Value = serde_json::from_str(detail).expect("a JSON detail");
                let memory = detail["identity"][0][1].as_str().expect("an id");
                (descriptor, memory.to_owned())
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

    /// For each of `needles`, the regular files under the data root that hold its bytes, by their paths below the root.
    pub fn holding(&self, needles: &[&str]) -> Vec<Vec<String>> {
        files_holding(&self.root, needles, |file| std::fs::read(file))
    }

    /// A gateway process under the site's data root, started once the daemon holds at most `held` connections.
    pub async fn gateway(&self, held: u64) -> Process {
        self.settled(held).await;
        Process::start(&self.root, &[])
    }

    /// A gateway process bound as `who`, and the binding's handle. The answer names a version that the Bind offered,
    /// and the Bind's workspace and principal as its scope.
    pub async fn bound(&self, held: u64, who: &Who) -> (Process, String) {
        let mut process = self.gateway(held).await;
        let answer = process.exchange(&who.line("b-1"));
        let handle = handle_of(&answer, "b-1");
        let offered = who.request("b-1").versions;
        assert!(
            offered.iter().any(|version| answer["version"] == *version),
            "bound at a version that is none of {offered:?}: {answer}"
        );
        assert_eq!(
            answer["scope"],
            json!({"workspace": who.workspace, "principal": who.principal}),
            "{answer}"
        );
        (process, handle)
    }

    /// The tables of the store `file`, [`KERNEL_STORE`] or [`MEMORY_STORE`], with the count of their rows that hold
    /// `needle` in a column, for each table that has one. A store with no table fails, since a search of it shows nothing.
    pub fn rows_holding(&self, file: &str, needle: &str) -> Vec<(String, i64)> {
        let store = self.store(file);
        let names = |sql: &str| -> Vec<String> {
            let mut statement = store.prepare(sql).expect("a query of the schema");
            let rows = statement.query_map([], |row| row.get::<_, String>(0));
            (rows.expect("the schema's rows"))
                .map(|name| name.expect("a name"))
                .collect()
        };
        let tables = names("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name");
        assert!(!tables.is_empty(), "the store {file} holds no table");
        let mut holding = Vec::new();
        for table in tables {
            let columns = names(&format!("SELECT name FROM pragma_table_info('{table}')"));
            let tests: Vec<String> = (columns.iter())
                .map(|column| format!("instr(CAST(\"{column}\" AS TEXT), ?1) > 0"))
                .collect();
            let sql = format!(
                "SELECT count(*) FROM \"{table}\" WHERE {}",
                tests.join(" OR ")
            );
            let count = store.query_row(&sql, [needle], |row| row.get(0));
            let count: i64 = count.expect("a count of the table's rows");
            if count > 0 {
                holding.push((table, count));
            }
        }
        holding
    }

    /// The store at `file` below the data root, opened to be read.
    fn store(&self, file: &str) -> rusqlite::Connection {
        rusqlite::Connection::open_with_flags(
            self.root.join(file),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap_or_else(|error| panic!("the store {file} does not open: {error}"))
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

/// For each of `needles`, the regular files below `root` that hold its bytes, by their paths below it, as `read` reads
/// them. A daemon may exchange a file meanwhile, so a pass in which a file was gone by its read is made again, and the
/// third such pass fails; any other failure to read fails.
fn files_holding(
    root: &Path,
    needles: &[&str],
    read: impl Fn(&Path) -> std::io::Result<Vec<u8>>,
) -> Vec<Vec<String>> {
    fn walk(directory: &Path, files: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(directory).expect("a directory of the data root") {
            let entry = entry.expect("a directory entry");
            let kind = entry.file_type().expect("the entry's kind");
            if kind.is_dir() {
                walk(&entry.path(), files);
            } else if kind.is_file() {
                files.push(entry.path());
            } else {
                assert!(!kind.is_symlink(), "{:?} is a link", entry.path());
            }
        }
    }
    // What one pass found, or the file that was gone by its read.
    let pass = || {
        let mut files = Vec::new();
        walk(root, &mut files);
        files.sort();
        let mut holding = vec![Vec::new(); needles.len()];
        for file in files {
            let bytes = match read(&file) {
                Ok(bytes) => bytes,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Err(file),
                Err(error) => panic!("{} was not read: {error}", file.display()),
            };
            let below = file.strip_prefix(root).expect("below the root");
            for (holding, needle) in holding.iter_mut().zip(needles) {
                if (bytes.windows(needle.len())).any(|window| window == needle.as_bytes()) {
                    holding.push(below.to_string_lossy().into_owned());
                }
            }
        }
        Ok(holding)
    };
    let mut gone = Vec::new();
    while gone.len() < 3 {
        match pass() {
            Ok(holding) => return holding,
            Err(file) => gone.push(file),
        }
    }
    panic!("a file was gone by its read in each of three passes: {gone:?}")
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
    let lines = include_str!("findings.tsv").lines();
    lines
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            let [name, case, verdict, class, unit, answer] = fields[..] else {
                panic!("a row of the registry has not six fields: {line:?}");
            };
            let number = unit.strip_prefix('U').map(str::parse::<u32>);
            assert!(
                VERDICTS.contains(&verdict) && matches!(number, Some(Ok(_))) && !answer.is_empty(),
                "a row's verdict is none of {VERDICTS:?}, its unit no U and a number, or its answer empty: {line:?}"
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

/// How a probe reports itself: once its assertions held, or in place of its run.
#[derive(Debug, PartialEq)]
enum Report {
    Same,
    Registered,
    /// The probe did not run on this daemon and says why, which [`NOT_RUN_ON_A_BUILD`] allows on a real build's.
    NotRun,
}

/// The probes that a real build's daemon, as the target starts it, does not run, each with whether it has a row. The
/// pull request that removes the row of 1.8 changes its entry.
const NOT_RUN_ON_A_BUILD: [(&str, bool); 2] = [("1.8", true), ("1.9", false)];

/// Where the probes of a case and its rows of the registry disagree: `pinned` holds the names the case has,
/// `reported` the probes that reported, `rows` the names of the case's rows, and `real_build` whether the daemon is a
/// real build's. A probe that did not run holds its row on either daemon: where it is a fault, it is one and not two.
fn faults(
    pinned: &[&str],
    reported: &[(&str, Report)],
    rows: &[&str],
    real_build: bool,
) -> Vec<String> {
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
        let allowed = real_build && NOT_RUN_ON_A_BUILD.contains(&(*name, rows.contains(name)));
        if *report == Report::NotRun && !allowed {
            faults.push(format!(
                "{name} did not run, which NOT_RUN_ON_A_BUILD does not allow here"
            ));
        }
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
}

impl Table {
    pub fn new(case: &'static str, title: &'static str) -> Self {
        Self {
            case,
            title,
            reported: Vec::new(),
            lines: Vec::new(),
            finished: false,
        }
    }

    fn report(&mut self, name: &'static str, report: Report, cells: String) {
        let taken = self.reported.iter().any(|(probe, _)| *probe == name);
        assert!(!taken, "two probes are named {name}");
        self.reported.push((name, report));
        self.lines.push(format!("| {name} | {cells} |"));
    }

    /// A probe that is `same` by the rule at the target's head: its name, what was sent, what the build answered, and
    /// what isolation requires, the case asks of the host or the contract says of the deployment. A probe that a
    /// sentence of the contract rules holds that sentence in `basis`, and fails here without it.
    pub fn same(&mut self, name: &'static str, probe: &str, answered: &str, basis: &str) {
        assert!(
            ruling(name).is_none_or(|sentence| basis.contains(sentence)),
            "case {}: {name} reports itself `same` without the sentence that rules it",
            self.case
        );
        let cells = format!("{probe} | {answered} | {basis} | same | - | -");
        self.report(name, Report::Same, cells);
    }

    /// A probe that is not `same` by that rule: its name, what was sent and what isolation requires. The registry
    /// holds the rest; a probe with no row prints empty cells and fails at the finish. A probe that a sentence of the
    /// contract rules `same` fails here.
    pub fn registered(&mut self, name: &'static str, probe: &str, requires: &str) {
        assert!(
            ruling(name).is_none(),
            "case {}: {name} reports itself registered, and a sentence of the contract rules it `same`",
            self.case
        );
        let mut rows = findings().into_iter();
        let row = rows.find(|row| (row.case, row.name) == (self.case, name));
        let row = row.unwrap_or_default();
        let cells = format!(
            "{probe} | {} | {requires} | {} | {} | {}",
            row.answer, row.verdict, row.class, row.unit
        );
        self.report(name, Report::Registered, cells);
    }

    /// A probe that a real build's daemon, as the target starts it, cannot serve, and why. It fails at the finish
    /// unless [`NOT_RUN_ON_A_BUILD`] allows it on this daemon.
    pub fn not_run(&mut self, name: &'static str, reason: &str) {
        let cells = format!("- | not run on this daemon: {reason} | - | - | - | -");
        self.report(name, Report::NotRun, cells);
    }

    /// Where the case's probes, its `pinned` names and its rows of the registry disagree, and each probe that did not run
    /// and that this daemon does not leave out. The call counts as the case's last step, so the table may drop behind it.
    fn faults(&mut self, pinned: &[&str]) -> Vec<String> {
        self.finished = true;
        let rows = findings().into_iter().filter(|row| row.case == self.case);
        let rows: Vec<&str> = rows.map(|row| row.name).collect();
        faults(pinned, &self.reported, &rows, real_build())
    }

    /// Prints the table, and fails where the case's probes, its `pinned` names and its rows disagree, or where a probe
    /// did not run that this daemon does not leave out.
    pub fn finish(mut self, pinned: &[&str]) {
        println!(
            "\n### Case {}: {} ({})\n\n\
             | row | probe | answered today | isolation requires, or the contract says | verdict | class | unit |\n\
             | --- | --- | --- | --- | --- | --- | --- |\n{}\n",
            self.case,
            self.title,
            daemon_kind(),
            self.lines.join("\n")
        );
        assert_eq!(self.faults(pinned), Vec::<String>::new());
    }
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
fn failure(step: impl FnOnce() + std::panic::UnwindSafe) -> String {
    let payload = catch_unwind(step).expect_err("the step passed");
    let message = payload.downcast_ref::<String>();
    message.expect("a failure's message").clone()
}

/// The check is a part of a case's last step: under a case that holds no row, a table with no name passes, and
/// one whose pinned name did not report fails with that fault. The faults that would print under a case of the registry
/// or for a probe of the target are read here and not printed. While the registry has a row, a table of the first row's
/// case that no probe reported to has a fault that names that row. A probe that a real build's daemon leaves out is a
/// fault on the fixture daemon alone.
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
    let not_run = "1.9 did not run, which NOT_RUN_ON_A_BUILD does not allow here";
    let held: &[&str] = if real_build() { &[] } else { &[not_run] };
    assert_eq!(left_out.faults(&["1.9"]), held);
}

/// An answer line holds up to the contract's 16,777,216 bytes with its line feed. One that reaches the bound with no
/// line feed fails the exchange there, while its writer still holds the output open.
#[test]
fn an_answer_line_with_no_end_fails_at_the_contracts_bound() {
    let answered = |script: &str| {
        let mut command = std::process::Command::new("sh");
        command.args(["-c", script]);
        Process::spawn(command).answer()
    };
    let longest = answered("printf 1; head -c 16777214 /dev/zero | tr '\\0' ' '; echo");
    assert_eq!(longest, json!(1));
    let endless = failure(|| {
        answered("head -c 16777216 /dev/zero; exec sleep 600");
    });
    assert!(
        endless.contains("an answer line has no end within 16777216 bytes"),
        "{endless}"
    );
}

/// A pass that lost a file is made again whole: a file that moves between its listing and its read is found at its new
/// place, and a file read ahead of the loss counts once. A search whose third pass still loses a file fails.
#[test]
fn a_search_that_lost_a_file_is_made_again_and_fails_at_the_third() {
    let root = closed_directory();
    let place = |name: &str| root.path().join(name);
    for name in ["ahead", "moves"] {
        std::fs::write(place(name), "a file that holds the needle").expect("a file");
    }
    let found = files_holding(root.path(), &["needle", "absent"], |file| {
        if file.ends_with("moves") {
            std::fs::rename(file, place("moved")).expect("the file moves");
        }
        std::fs::read(file)
    });
    assert_eq!(found, [vec!["ahead", "moved"], vec![]]);
    let lost = AtomicU64::new(0);
    let failed = failure(AssertUnwindSafe(|| {
        files_holding(root.path(), &["needle"], |_| {
            lost.fetch_add(1, Ordering::Relaxed);
            Err(std::io::ErrorKind::NotFound.into())
        });
    }));
    assert!(failed.contains("in each of three passes"), "{failed}");
    assert_eq!(lost.into_inner(), 3);
}

/// A site gives a project's name once, fails a search of a store with no table, and keeps its scratch directory closed to
/// other users. The mode of the data root shows nothing here: the fixture daemon closes its own at its start, and
/// `start_build` a real build's ahead of it.
#[tokio::test]
async fn a_site_gives_a_name_once_searches_no_empty_store_and_is_closed_to_others() {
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
    assert!(
        empty.contains("the store empty.sqlite holds no table"),
        "{empty}"
    );
    let scratch = std::fs::metadata(site.scratch.path()).expect("the scratch directory's metadata");
    assert_eq!(scratch.permissions().mode() & 0o777, 0o700);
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
/// sentence on the daemon's key. With the sentence of another probe it fails at its report, and so does each of the
/// nine ruled probes that reports itself registered.
#[test]
fn a_ruled_probe_reports_same_with_its_sentence() {
    use super::cited::{DAEMON_USER_READS_THE_KEY, ONE_MEMORY};
    let case = |name: &'static str, report: fn(&mut Table, &'static str)| {
        let mut table = Table::new("0", "a case that holds no row");
        report(&mut table, name);
        table.finish(&[name]);
    };
    case("5.6", |table, name| {
        table.same(name, "", "", DAEMON_USER_READS_THE_KEY);
    });
    let other = failure(|| case("5.6", |table, name| table.same(name, "", "", ONE_MEMORY)));
    assert!(
        other.contains("5.6 reports itself `same` without the sentence that rules it"),
        "{other}"
    );
    for name in [
        "3.3", "4.5", "4.7", "5.2", "5.5", "5.6", "6.1", "6.2", "6.3",
    ] {
        let registered = failure(|| case(name, |table, name| table.registered(name, "", "")));
        assert!(
            registered.contains("a sentence of the contract rules it `same`"),
            "{name}: {registered}"
        );
    }
}

#[test]
fn a_row_with_no_probe_is_a_fault() {
    let reported = [("1.1", Report::Same)];
    for real_build in [false, true] {
        assert_eq!(
            faults(&["1.1"], &reported, &["1.2"], real_build),
            ["1.2 has a row and no probe that reports itself registered"]
        );
    }
}

#[test]
fn a_registered_probe_with_no_row_is_a_fault() {
    let reported = [("1.1", Report::Registered), ("1.2", Report::Registered)];
    for real_build in [false, true] {
        assert_eq!(
            faults(&["1.1", "1.2"], &reported, &["1.1"], real_build),
            ["1.2 reports itself registered and has no row"]
        );
    }
}

#[test]
fn a_same_probe_with_a_row_is_a_fault() {
    let reported = [("1.1", Report::Registered), ("1.2", Report::Same)];
    for real_build in [false, true] {
        assert_eq!(
            faults(&["1.1", "1.2"], &reported, &["1.1", "1.2"], real_build),
            ["1.2 has a row and no probe that reports itself registered"]
        );
    }
}

#[test]
fn a_pinned_name_that_did_not_report_is_a_fault() {
    let reported = [("1.1", Report::Same), ("1.3", Report::Same)];
    for real_build in [false, true] {
        assert_eq!(
            faults(&["1.1", "1.2"], &reported, &[], real_build),
            [
                "1.2 is pinned and did not report",
                "1.3 reported and is not pinned"
            ]
        );
    }
}

/// A probe that did not run is a fault on the fixture daemon, with a row or without one. On a real build's daemon 1.8
/// may report so while it has its row and 1.9 while it has none, and no other probe may. The registry has these rows.
#[test]
fn a_probe_that_did_not_run_is_a_fault_but_for_two_on_a_real_build() {
    let faults = |names: [&str; 2], rows: &[&str], real_build| {
        let reported = names.map(|name| (name, Report::NotRun));
        faults(&names, &reported, rows, real_build)
    };
    let not_run =
        |name| format!("{name} did not run, which NOT_RUN_ON_A_BUILD does not allow here");
    let two = ["1.8", "1.9"];
    assert_eq!(faults(two, &["1.8"], true), Vec::<String>::new());
    assert_eq!(faults(two, &["1.8"], false), two.map(not_run));
    assert_eq!(faults(two, &[], true), [not_run("1.8")]);
    assert_eq!(faults(two, &["1.9"], true), two.map(not_run));
    let others = ["1.6", "1.7"];
    assert_eq!(faults(others, &["1.7"], true), others.map(not_run));
    for (name, row) in NOT_RUN_ON_A_BUILD {
        assert_eq!(
            findings().iter().any(|held| held.name == name),
            row,
            "{name}"
        );
    }
}

/// Prints the counts line: one for each row of the registry, in the row's class.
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
    println!("isolation-counts {}", figures.join(" "));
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
    assert!(found.get("refusal").is_none(), "refused: {found}");
    let results = found["results"]
        .as_array()
        .unwrap_or_else(|| panic!("{found}"));
    let keys: BTreeSet<String> = (results.iter())
        .map(|result| {
            let whole = result["source"] == "memory" && result["revision"].is_u64();
            assert!(whole, "a result of no memory's revision: {found}");
            result["key"].as_str().expect("a key").to_owned()
        })
        .collect();
    assert_eq!(
        keys.len(),
        results.len(),
        "a key is answered twice: {found}"
    );
    keys
}

pub fn set(keys: &[&Written]) -> BTreeSet<String> {
    keys.iter()
        .map(|written| written.object_id.clone())
        .collect()
}

/// A Find of `query` on `process` and the keys it answers, with the memory source's report `complete` and `current`.
pub fn found(process: &mut Process, handle: &str, query: &str) -> BTreeSet<String> {
    let id = fresh_id();
    let answer = process.exchange(&find(&id, handle, query));
    let report = json!([{"source": "memory", "outcome": "complete", "freshness": "current"}]);
    assert_eq!(
        (&answer["request_id"], &answer["sources"]),
        (&json!(id), &report),
        "{answer}"
    );
    keys(&answer)
}

/// A request id that no other line of this test process has; the lines a test writes itself use other forms.
fn fresh_id() -> String {
    static SENT: AtomicU64 = AtomicU64::new(0);
    format!("q-{}", SENT.fetch_add(1, Ordering::Relaxed))
}

/// The answer to a Read of `memory`, which is its content with the text `summary` and carries no refusal.
pub fn content(process: &mut Process, handle: &str, memory: &Written, summary: &str) -> Value {
    let id = fresh_id();
    let answer = process.exchange(&read(&id, handle, &memory.object_id, memory.revision));
    assert!(answer.get("refusal").is_none(), "refused: {answer}");
    assert_eq!(
        (
            &answer["request_id"],
            &answer["outcome"],
            &answer["revision"]
        ),
        (&json!(id), &json!("content"), &json!(memory.revision)),
        "{answer}"
    );
    assert_eq!(answer["content"]["summary"], summary, "{answer}");
    answer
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

/// The members of a content answer's provenance.
pub fn provenance_members(content: &Value) -> Vec<String> {
    let provenance = content["provenance"]
        .as_object()
        .unwrap_or_else(|| panic!("{content}"));
    provenance.keys().cloned().collect()
}
