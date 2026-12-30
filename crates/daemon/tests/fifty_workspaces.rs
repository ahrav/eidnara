//! Fifty workspaces under one data root, one deleted (the source's statement O2.6), as a two-run check of
//! noninterference: the form in which information-flow security states isolation (Goguen and Meseguer's purge) and in
//! which a kernel's proof states it of its partitions. A prototype of the outside seat h323; it is no part of a ticket.
//!
//! Two worlds are built by one program: the same workspaces, the same texts word for word, the same names, the same
//! session ids, one person in many of them, evidence of identical bytes. The world `a` receives the acts; the world `b`
//! is the control and receives none but a plain restart where `a` is killed. A look is everything that a reader of a
//! workspace is given: the Bind answer, a Find for each query with its order, a Read of each key, a plugin's read, the
//! block of a new session, the command's count, the route's statuses, the state and the bytes of each evidence file,
//! and the time of each read. A difference of a look from the first look counts against the acts where the control
//! does not show it at the same place.
//!
//! The acts: a delete of one workspace's memory; the delete of a session whose id every workspace knows; a delete
//! while the others read and write; a delete with the daemon killed inside it, and its repeat; one workspace that
//! no binding reaches from the first look to the sixth, which is the tip's archive and restore; a workspace created
//! beside the others; and the data root moved to another path while its daemon is stopped, the contract's transfer.
//!
//! Sizes come from the environment, so that a plain run stays small: `FIFTY_WORKSPACES` (10), `FIFTY_QUERIES` (12),
//! `FIFTY_BIG` (60 records in each workspace that a loaded delete takes), `FIFTY_OUT` (a directory for the records;
//! none is written without it). `FIFTY_PLANT` writes one memory to another workspace behind the first delete, or
//! with the value `rule` one typed rule, which the comparison has to show: the test then fails and names the
//! places. The seat's run, 229 to 247 s on 96 cores:
//!
//! `TMPDIR=<scratch> FIFTY_WORKSPACES=50 FIFTY_QUERIES=100 FIFTY_BIG=5000 FIFTY_OUT=<dir>
//! EIDNARA_DIRECT_HOST_FIXTURE_BIN=target/release/examples/direct_host_fixture cargo +1.98 test --release --locked
//! -p daemon --all-features --test fifty_workspaces -- --nocapture fifty_workspaces_one_deleted`
//!
//! The test fails where a workspace that no act took anything of is given something behind an act that it was not
//! given at the first look and that the control does not show, but for what it names: the status of the session
//! that every workspace knows by one id, which its delete in one workspace changes in all (`session.delete` takes the
//! session's shared rows), and the store's own numbers in a route's status. `table.tsv` holds that count, and
//! `steps.tsv` the same against the look before, by which a second change of a place that had changed shows: the
//! created workspace's pass under the shared id turns the other workspaces' status of that session into a refusal.
//!
//! Two further tests stand here. `one_session_id_in_two_workspaces_with_a_summary` asks what a workspace is
//! answered under the session id of a first whose session holds a summary: with other text under the first's
//! message ids, with the first's route open and closed, with the first message alone as the first's, and with the
//! first's messages word for word.
//! `what_a_delete_costs_the_others_by_size` runs only with `FIFTY_COST_SIZES`, as `5000,20000,60000`, and measures a
//! delete beside four readers and a writer of other workspaces, and alone.
//!
//! The data roots stand under the temporary directory (`TMPDIR`), whose real path has to be as
//! `portable_isolation.rs` states for its fixture.

#![cfg(unix)]
#![forbid(unsafe_code)]

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use daemon::kernel_route_fixtures::{
    commit_request, read_request, route_identity, route_request, sha256_hex,
};
use host_runtime::{Client, ClientRoute, RouteTarget, TargetKind};
use portable_contract::BindRequest;
use portable_gateway::{GatewayConfig, SeedMemory, SeedStanding, SeedStatement, Written, seed_as};
use serde_json::{Value, json};

use support::direct_host::{
    FixtureProcess, Launch, request_json, try_request_json, wait_for_store,
};
use support::gateway_process::{GatewayProcess, delete_command, ended, show_command};

const KERNEL_STORE: &str = "eidnara/context/kernel/kernel.sqlite";
const MEMORY_STORE: &str = "eidnara/context/store.db";
const OBJECTS: &str = "eidnara/context/kernel/artifacts/objects";
const OPERATOR: &str = "op-h323";
const ALICE: &str = "alice";
const BOB: &str = "bob";
const PI: (&str, &str) = ("pi", "owned-llmrunner");
const OPENCODE: (&str, &str) = ("opencode", "opencode-aisdk");
/// The session id that every workspace knows.
const SHARED_SESSION: &str = "ses-shared";

fn size(name: &str, default: usize) -> usize {
    std::env::var(name).map_or(default, |value| value.parse().expect("a number"))
}

/// The roles of the workspaces that an act names, by their index: spread over the fifty, and next to each other
/// where there are few.
#[derive(Clone, Copy)]
struct Roles {
    count: usize,
    deleted: usize,
    /// Holds a message of the same bytes as `deleted` holds, and as no third does.
    twin: usize,
    archived: usize,
    session: usize,
    /// Holds a message of the same bytes as the deleted session holds, and as no third does.
    session_twin: usize,
    loaded: usize,
    killed: usize,
    /// Offers a typed message under the shared session's id behind the delete of that session elsewhere.
    prober: usize,
    writer: usize,
}

impl Roles {
    fn of(count: usize) -> Self {
        assert!(count >= 10, "ten workspaces at the least");
        let spread = count >= 50;
        let at = |wide: usize, narrow: usize| if spread { wide } else { narrow };
        Self {
            count,
            deleted: at(17, 1),
            twin: at(18, 2),
            archived: at(23, 3),
            session: at(31, 4),
            session_twin: at(32, 5),
            loaded: at(41, count - 3),
            killed: at(45, count - 1),
            prober: at(33, 6),
            writer: 0,
        }
    }
}

const COLOURS: [&str; 5] = ["amber", "cobalt", "crimson", "ivory", "olive"];

/// The rules that a workspace's user types, each by its message's id. A text without the workspace's number is the
/// same word for word in every workspace that has it; a colour stands in every fifth workspace.
fn typed(w: usize) -> Vec<(String, String)> {
    let colour = COLOURS[w % COLOURS.len()];
    [
        "Always run the harbor tests before a merge.".to_owned(),
        "Never deploy on a Friday without the lantern check.".to_owned(),
        format!("Use the {colour} pier for staging."),
        format!("Keep the ledger key zq{w:02}x in the vault."),
    ]
    .into_iter()
    .enumerate()
    .map(|(number, text)| (format!("typed-{number}"), text))
    .collect()
}

/// The rule that alice types for herself in every workspace.
const HERS: (&str, &str) = (
    "typed-alice",
    "Alice's hand-off notes are in French and addressed to her.",
);

/// The memories that the memory tool of a plugin writes, by their object ids, which one store holds once.
fn tool_memories(w: usize) -> Vec<(String, String)> {
    let colour = COLOURS[w % COLOURS.len()];
    [
        "the lantern on the north pier is lit at dusk".to_owned(),
        "the harbor opens at six".to_owned(),
        format!("the {colour} buoy marks the channel"),
        format!("the tide gauge uq{w:02}x reads in metres"),
    ]
    .into_iter()
    .enumerate()
    .map(|(number, text)| (format!("mem-{w:02}-{number}"), text))
    .collect()
}

/// The memories that a host seeds through the gateway, by a name that every workspace uses, with whether alice alone
/// reads the record.
fn seeds(w: usize) -> Vec<(&'static str, String, bool)> {
    vec![
        (
            "pier-note",
            "the south pier is closed for repair".to_owned(),
            false,
        ),
        (
            "own-note",
            "alice prefers the short summary of the harbor log".to_owned(),
            true,
        ),
        (
            "unique-note",
            format!("the berth gq{w:02}x is reserved"),
            false,
        ),
    ]
}

/// What the shared session says in a workspace, which source capture keeps as evidence, a file for each text.
fn said(w: usize, roles: &Roles) -> Vec<(String, String)> {
    let mut said = vec![
        (
            "said-0".to_owned(),
            "Please tidy the README headings.".to_owned(),
        ),
        (
            "said-1".to_owned(),
            format!("Note the tide table sq{w:02}x for this workspace."),
        ),
    ];
    if w == roles.deleted || w == roles.twin {
        let pair = "The two of us share this sentence about the breakwater.";
        said.push(("said-2".to_owned(), pair.to_owned()));
    }
    if w == roles.session || w == roles.session_twin {
        let pair = "Only two sessions ever said this about the lighthouse.";
        said.push(("said-2".to_owned(), pair.to_owned()));
    }
    said
}

/// The queries of a look at the workspace `w`: words that every workspace holds, words of a group, its own words, the
/// words of each workspace that an act takes something of, the words that a delete writes, and other workspaces' words.
fn queries(w: usize, roles: &Roles, count: usize) -> Vec<String> {
    let common = [
        "lantern",
        "pier",
        "harbor",
        "north",
        "south",
        "dusk",
        "six",
        "staging",
        "merge",
        "tests",
        "Friday",
        "deploy",
        "README",
        "ledger",
        "summary",
        "alice",
        "repair",
        "closed",
        "check",
        "buoy",
        "channel",
        "tide",
        "gauge",
        "berth",
        "reserved",
        "lantern pier",
        "harbor tests",
        "south pier repair",
        "notes French",
        "short summary harbor",
        "tide table",
        "the",
        "is",
        "redacted",
        "operator",
        "[redacted:operator]",
        OPERATOR,
        "breakwater",
        "lighthouse",
        "ballast",
    ];
    let mut queries: Vec<String> = common.iter().map(|word| (*word).to_owned()).collect();
    queries.extend(COLOURS.iter().map(|colour| (*colour).to_owned()));
    let words =
        |of: usize| ["zq", "uq", "gq", "sq", "bq"].map(|prefix| format!("{prefix}{of:02}x"));
    queries.extend(words(w));
    for subject in [
        roles.deleted,
        roles.session,
        roles.loaded,
        roles.killed,
        roles.archived,
    ] {
        queries.extend(words(subject));
    }
    let mut other = 0;
    while queries.len() < count {
        queries.push(format!("uq{:02}x", other % roles.count));
        other += 1;
    }
    queries.truncate(count);
    queries
}

/// One daemon under a data root of its own with its workspaces, each a project directory, and the test's client.
struct World {
    name: &'static str,
    roles: Roles,
    queries: usize,
    scratch: tempfile::TempDir,
    root: PathBuf,
    config_home: PathBuf,
    projects: Vec<PathBuf>,
    daemon: Option<FixtureProcess>,
    client: Option<Client>,
    /// The key and the revision of each record that a look reads, by workspace.
    keys: Vec<BTreeSet<(String, u64)>>,
    out: Option<PathBuf>,
    began: Instant,
}

async fn open_route(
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
    client
        .open_route(target, identity)
        .await
        .expect("a route opens")
}

impl World {
    async fn start(name: &'static str, roles: Roles, queries: usize, out: Option<PathBuf>) -> Self {
        use std::os::unix::fs::DirBuilderExt as _;
        let scratch = tempfile::Builder::new()
            .prefix(&format!("{name}-"))
            .tempdir()
            .expect("a scratch directory");
        let base = std::fs::canonicalize(scratch.path()).expect("the scratch directory resolves");
        let root = base.join("r");
        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(&root)
            .expect("a data root");
        let config_home = base.join("c");
        std::fs::create_dir_all(config_home.join("eidnara")).expect("the user tier's directory");
        // A model is named, so that capture issues a lease, and source capture is on, so that a message is evidence.
        let tier = json!({"history_summarizer": {"model": "test/model"}, "source_capture": {"enabled": true}});
        std::fs::write(config_home.join("eidnara/eidnara.jsonc"), tier.to_string())
            .expect("the user tier");
        std::fs::create_dir(base.join("h")).expect("a home");
        let projects: Vec<PathBuf> = (0..roles.count)
            .map(|w| base.join(format!("p/ws-{w:02}")))
            .collect();
        for project in &projects {
            std::fs::create_dir_all(project.join(".git")).expect("a project");
        }
        let keys = vec![BTreeSet::new(); roles.count];
        let (daemon, client, began) = (None, None, Instant::now());
        let mut world = Self {
            name,
            roles,
            queries,
            scratch,
            root,
            config_home,
            projects,
            daemon,
            client,
            keys,
            out,
            began,
        };
        world.connect().await;
        world
    }

    /// Starts the fixture daemon on the data root, with its log under it, and connects the test's client.
    async fn connect(&mut self) {
        let log = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.root.join("daemon.log"));
        let launch = Launch::at(self.root.clone()).config_home(&self.config_home);
        let daemon = launch.stderr(log.expect("the daemon's log").into()).start();
        let client = Client::connect(daemon.connection_file())
            .await
            .expect("the test's client connects");
        let route = open_route(&client, &self.projects[0], "opencode", "readiness", None).await;
        wait_for_store(&client, route, "readiness").await;
        client.close_route(route).await.expect("the route closes");
        (self.daemon, self.client) = (Some(daemon), Some(client));
    }

    fn client(&self) -> &Client {
        self.client.as_ref().expect("a client")
    }

    fn daemon(&self) -> &FixtureProcess {
        self.daemon.as_ref().expect("a daemon")
    }

    fn note(&self, what: &str) {
        eprintln!(
            "[{} {:>7.1}s] {what}",
            self.name,
            self.began.elapsed().as_secs_f64()
        );
    }

    /// The connections that count against the daemon's bound, as the isolation harness reads them from `host.status`.
    async fn live(&self) -> u64 {
        let status = self.client().host_status().await.expect("host.status");
        let count = |member: &str| {
            status.shared_memory[member]["completed"]
                .as_u64()
                .expect("a count")
        };
        let charged = |bucket: &str, name: &str| {
            status.shared_memory["accounting"][bucket][name]
                .as_u64()
                .expect("a charge")
        };
        let instances =
            charged("active", "client_instances") + charged("quarantined", "client_instances");
        (count("activation") - count("reclamation"))
            .max(instances)
            .max(charged("active", "workers"))
    }

    /// Waits until the daemon holds at most `held` connections.
    async fn settled(&self, held: u64) {
        let deadline = Instant::now() + Duration::from_secs(20);
        while self.live().await > held {
            assert!(Instant::now() < deadline, "a connection was never released");
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
    }

    /// A Bind of version 2 for `principal` whose statement maps the project of the workspace `w`.
    fn bind(&self, w: usize, principal: &str) -> BindRequest {
        let list = |word: &str| vec![word.to_owned()];
        BindRequest {
            request_id: "b-1".to_owned(),
            versions: vec![1, 2],
            workspace: format!("ws-{w:02}"),
            principal: principal.to_owned(),
            host_session: "s-1".to_owned(),
            sources: list("memory"),
            operations: [list("find"), list("read")].concat(),
            directory: Some(self.projects[w].to_str().expect("a UTF-8 path").to_owned()),
            existing_project: true,
        }
    }

    /// Seeds one memory through the gateway library in alice's name, for alice alone where `own` says so.
    async fn seed(&mut self, w: usize, name: &str, text: &str, own: bool) {
        let config = GatewayConfig::new(self.daemon().connection_file())
            .with_home(Some(self.scratch.path().join("h")))
            .with_reserved_probe(self.scratch.path().join("no-reserved-path"));
        let statement = SeedStatement::Put {
            name,
            memory: SeedMemory::tool("DECISION", text),
            writer: ALICE,
        };
        let standing = if own {
            SeedStanding::Own
        } else {
            SeedStanding::Authored
        };
        self.settled(1).await;
        let written: Written = (seed_as(&config, &self.bind(w, ALICE), &statement, standing).await)
            .unwrap_or_else(|error| panic!("{name:?} of {w} was not seeded: {error:?}"));
        self.keys[w].insert((written.object_id, written.revision));
    }
}

/// One memory as the memory tool of a plugin inserts it.
fn insert(object_id: &str, summary: &str) -> Value {
    json!({"op": "insert_decision", "spec": {
        "decision_id": format!("dec-{object_id}"),
        "object_id": object_id,
        "domain_id": "memory",
        "decision_kind": "DECISION",
        "payload": {"summary": summary, "rationale": ""},
        "source_id": "eidnara_memory",
        "source_revision": 1,
    }})
}

/// The identity that the payload of a source descriptor names, field by field.
fn identity_of(payload: &[u8]) -> BTreeMap<String, String> {
    let payload: Value = serde_json::from_slice(payload).expect("a JSON payload");
    let detail: Value =
        serde_json::from_str(payload["detail"].as_str().expect("a detail")).expect("a JSON detail");
    let fields: Vec<(String, String)> =
        serde_json::from_value(detail["identity"].clone()).expect("the identity");
    fields.into_iter().collect()
}

impl World {
    /// A plugin's commit of `operations` in the workspace `w` under the operation key `key`, and what it took.
    async fn commit(&self, w: usize, key: &str, operations: Vec<Value>) -> (Value, Duration) {
        let root = &self.projects[w];
        let route = open_route(self.client(), root, "opencode", "plugin-session", None).await;
        let digest = sha256_hex(serde_json::to_string(&operations).expect("JSON").as_bytes());
        let mut request = commit_request(root, "plugin-session", key, operations, vec![]);
        request["intent"]["actor"] = json!("agent:opencode");
        request["intent"]["request_digest"] = json!(digest);
        let began = Instant::now();
        let answer = request_json(self.client(), route, request).await;
        let took = began.elapsed();
        self.client()
            .close_route(route)
            .await
            .expect("the route closes");
        (answer, took)
    }

    /// Types `text` as the message `id` of `session` in the workspace `w`, on a Pi route that names `person`, and
    /// submits an extraction of the test's own that stores the text as a rule in the user's words.
    async fn state(&self, w: usize, session: &str, person: Option<&str>, (id, text): (&str, &str)) {
        let project = &self.projects[w];
        let route = open_route(self.client(), project, PI.0, session, person).await;
        let ask = |body: Value| request_json(self.client(), route, body);
        let mut capture = route_request("memory.capture", session, project);
        capture["messages"] = json!([{"id": id, "role": "user", "text": text}]);
        let accepted = ask(capture).await;
        assert_eq!(accepted["state"], "accepted", "{accepted}");
        let work = ask(route_request("memory.capture.next", session, project)).await;
        assert_eq!(work["state"], "work", "{work}");
        let prompt: Value = serde_json::from_str(work["prompt"].as_str().expect("a prompt"))
            .expect("a JSON prompt");
        let offered = prompt["messages"].as_array().expect("the offered messages");
        let [message] = &offered[..] else {
            panic!("not one offered message: {prompt}")
        };
        assert_eq!(message["text"], text, "{prompt}");
        let memory = json!({"category": "PROJECT_RULES", "content": text, "quote": text, "speaker": "user",
            "lifetime": "lasting"});
        let extraction = json!({"version": 1, "decisions": [{"message_id": message["id"], "memories": [memory]}]});
        let mut submit = route_request("memory.capture.submit", session, project);
        submit["lease"] = work["lease"].clone();
        submit["model"] = work["model"].clone();
        submit["output"] = json!(extraction.to_string());
        let processed = ask(submit).await;
        assert_eq!(processed["state"], "processed", "{processed}");
        self.client()
            .close_route(route)
            .await
            .expect("the route closes");
    }

    /// A pass of the shared session of `w` with all that it says, on an OpenCode route that names no principal.
    async fn say(&self, w: usize) -> Value {
        let project = &self.projects[w];
        let route = open_route(self.client(), project, OPENCODE.0, SHARED_SESSION, None).await;
        let messages: Vec<Value> = (said(w, &self.roles).iter())
            .map(|(mid, text)| {
                json!({
                    "info": {"id": mid, "sessionID": SHARED_SESSION, "role": "user",
                        "time": {"created": 1_700_000_000_000_u64}},
                    "parts": [{"type": "text", "text": text}],
                })
            })
            .collect();
        let request = json!({"kind": "transform", "boundary": null, "base_revision": "base-1",
            "serializer_profile": OPENCODE.1, "session_id": SHARED_SESSION, "render_config": "config-1",
            "native_messages": messages});
        let answer = request_json(self.client(), route, request).await;
        self.client()
            .close_route(route)
            .await
            .expect("the route closes");
        answer
    }

    fn store(&self, file: &str) -> rusqlite::Connection {
        let flags = rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY;
        rusqlite::Connection::open_with_flags(self.root.join(file), flags).expect("the store opens")
    }

    /// The digest of the project path of `w`, by which the kernel's rows name the workspace.
    fn digest(&self, w: usize) -> String {
        sha256_hex(self.projects[w].as_os_str().as_encoded_bytes())
    }

    /// Each captured message of a session: its project's digest, its session, its message id and its text's digest,
    /// with whether its descriptor and its evidence row are live.
    fn evidence(&self) -> BTreeMap<(String, String, String), (String, bool, bool)> {
        let store = self.store(KERNEL_STORE);
        let sql = "SELECT e.artifact_digest, o.observation_payload, o.invalidated_commit_seq IS NULL, \
                   e.invalidated_commit_seq IS NULL FROM evidence_meta e JOIN observations o \
                   ON o.evidence_id = e.evidence_id WHERE o.observation_kind = 'source_descriptor'";
        let mut statement = store.prepare(sql).expect("a query of the evidence");
        let rows = statement.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Vec<u8>>(1)?,
                row.get::<_, bool>(2)?,
                row.get::<_, bool>(3)?,
            ))
        });
        let mut held = BTreeMap::new();
        for row in rows.expect("the evidence rows") {
            let (digest, payload, descriptor, evidence) = row.expect("an evidence row");
            let identity = identity_of(&payload);
            let field = |name: &str| identity.get(name).cloned().unwrap_or_default();
            let of = (
                field("project_id"),
                field("session_id"),
                field("message_id"),
            );
            held.insert(of, (digest, descriptor, evidence));
        }
        held
    }
}

/// What a reader of each workspace is given, by workspace and by the name of the thing, with the store's own state.
#[derive(Default)]
struct Look {
    given: BTreeMap<usize, BTreeMap<String, Value>>,
    /// The microseconds of each Find and of each Read through a gateway.
    find_us: Vec<u64>,
    read_us: Vec<u64>,
    /// The microseconds of each Find of the second person, who has no record of his own and so one scope.
    second_find_us: Vec<u64>,
    /// `host.status`, as any client of the daemon reads it.
    status: Value,
    /// The rows of each table of the two stores, each as one line, by store and table.
    rows: BTreeMap<String, BTreeSet<String>>,
    /// The size and the digest of each file under the data root.
    files: BTreeMap<String, (usize, String)>,
}

/// The strings of `value` that hold `needle`.
fn holding(value: &Value, needle: &str, found: &mut Vec<String>) {
    match value {
        Value::String(text) if text.contains(needle) => found.push(text.clone()),
        Value::Array(values) => values
            .iter()
            .for_each(|value| holding(value, needle, found)),
        Value::Object(members) => members
            .values()
            .for_each(|value| holding(value, needle, found)),
        _ => {}
    }
}

impl World {
    /// Writes every workspace's memory by each road, the records of the two large workspaces, and waits for the
    /// evidence of what each shared session said.
    async fn build(&mut self, big: usize) {
        let mut passes = Vec::new();
        for w in 0..self.roles.count {
            passes.push(self.write_workspace(w).await);
        }
        self.record("say-words-of-others.json", &json!(passes));
        self.note("the workspaces are written");
        for w in [self.roles.loaded, self.roles.killed] {
            let numbers: Vec<usize> = (0..big).collect();
            for chunk in numbers.chunks(50) {
                let text =
                    |n: &usize| format!("the ballast record {n} of bq{w:02}x holds a lantern");
                let operations = (chunk.iter())
                    .map(|n| insert(&format!("big-{w:02}-{n:05}"), &text(n)))
                    .collect();
                let (answer, _) = self
                    .commit(w, &format!("big-{w:02}-{}", chunk[0]), operations)
                    .await;
                assert_eq!(answer["state"]["kind"], "available", "{answer}");
            }
        }
        self.note("the large workspaces are written");
        self.await_captures().await;
        self.note("the evidence stands");
    }

    /// Waits until source capture has made evidence of each message that a shared session said, and is idle.
    async fn await_captures(&self) {
        let deadline = Instant::now() + Duration::from_secs(180);
        loop {
            let report = self.daemon().control(1, "source-capture-report");
            let idle = report["result"]["idle"]
                .as_bool()
                .unwrap_or_else(|| panic!("no report: {report}"));
            let evidence = self.evidence();
            let missing: Vec<usize> = (0..self.roles.count)
                .filter(|w| {
                    let stands = |(mid, _): &(String, String)| {
                        evidence.contains_key(&(
                            self.digest(*w),
                            SHARED_SESSION.to_owned(),
                            mid.clone(),
                        ))
                    };
                    !said(*w, &self.roles).iter().all(stands)
                })
                .collect();
            if missing.is_empty() && idle {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "no evidence of {missing:?}; the report: {report}"
            );
            if idle {
                // The daemon leaves out the messages of a pass that is answered while another's are published.
                for w in missing {
                    let again = self.say(w).await;
                    assert_eq!(again["status"], "ok", "{again}");
                }
            } else {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        }
    }

    /// The answer lines of a gateway bound for `principal` in the workspace `w` to `requests`, each by its name and
    /// with its microseconds, the Bind's first. A request's id and the binding's handle are the same in every look.
    async fn through_gateway(
        &self,
        w: usize,
        principal: &str,
        requests: Vec<(String, Value)>,
    ) -> Vec<(String, Value, u64)> {
        self.settled(1).await;
        let mut gateway = GatewayProcess::start(&self.root, &[]);
        let bind = serde_json::to_value(self.bind(w, principal)).expect("a Bind encodes");
        let mut bound = gateway.exchange(&json!({"bind": bind}));
        let handle = bound["handle"]
            .as_str()
            .unwrap_or_else(|| panic!("not bound: {bound}"))
            .to_owned();
        bound["handle"] = json!("");
        let mut answers = vec![("bind".to_owned(), bound, 0)];
        for (name, mut request) in requests {
            let operation = if request.get("find").is_some() {
                "find"
            } else {
                "read"
            };
            request[operation]["handle"] = json!(handle);
            let began = Instant::now();
            let answer = gateway.exchange(&request);
            let took = u64::try_from(began.elapsed().as_micros()).expect("microseconds");
            answers.push((name, answer, took));
        }
        let (status, left, stderr) = gateway.finish();
        assert_eq!((status, left), (0, Vec::<String>::new()), "{stderr}");
        answers
    }
}

fn find(query: &str) -> Value {
    json!({"find": {"request_id": "q", "handle": "", "query": query, "sources": ["memory"], "limit": 32,
        "deadline_ms": 5000}})
}

fn read(key: &str, revision: u64) -> Value {
    json!({"read": {"request_id": "q", "handle": "", "source": "memory", "key": key, "revision": revision,
        "deadline_ms": 5000}})
}

/// The rows of every table of `store`, each as one line, by table.
fn rows_of(
    name: &str,
    store: &rusqlite::Connection,
    rows: &mut BTreeMap<String, BTreeSet<String>>,
) {
    use rusqlite::types::ValueRef;
    let mut tables = store
        .prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")
        .expect("tables");
    let tables: Vec<String> = tables
        .query_map([], |row| row.get(0))
        .expect("names")
        .map(Result::unwrap)
        .collect();
    for table in tables {
        let Ok(mut statement) = store.prepare(&format!("SELECT * FROM \"{table}\"")) else {
            continue;
        };
        let columns = statement.column_count();
        let line = |row: &rusqlite::Row<'_>| {
            let cells = (0..columns).map(|column| match row.get_ref(column).expect("a cell") {
                ValueRef::Text(text) | ValueRef::Blob(text) => {
                    String::from_utf8_lossy(text).into_owned()
                }
                other => format!("{other:?}"),
            });
            Ok(cells.collect::<Vec<_>>().join("|"))
        };
        let Ok(lines) = statement.query_map([], line) else {
            continue;
        };
        rows.insert(
            format!("{name}.{table}"),
            lines.filter_map(Result::ok).collect(),
        );
    }
}

/// The size and the digest of each regular file under `directory`, by its path below `root`; the daemon's log apart.
fn files_of(root: &Path, directory: &Path, files: &mut BTreeMap<String, (usize, String)>) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            files_of(root, &entry.path(), files);
        } else if kind.is_file() && entry.file_name() != "daemon.log" {
            let Ok(bytes) = std::fs::read(entry.path()) else {
                continue;
            };
            let below = entry
                .path()
                .strip_prefix(root)
                .expect("below the root")
                .to_string_lossy()
                .into_owned();
            files.insert(below, (bytes.len(), sha256_hex(&bytes)));
        }
    }
}

impl World {
    /// Everything that a reader of the workspace `w` is given at the look `k`.
    async fn look_at(&mut self, w: usize, k: usize, look: &mut Look) {
        let mut given = BTreeMap::new();
        let queries = queries(w, &self.roles, self.queries);
        let finds = queries
            .iter()
            .enumerate()
            .map(|(q, query)| (format!("find/{q:03} {query}"), find(query)));
        let found = self.through_gateway(w, ALICE, finds.collect()).await;
        if k == 0 {
            let results = found
                .iter()
                .flat_map(|(_, answer, _)| answer["results"].as_array().into_iter().flatten());
            let keys = results.filter_map(|result| {
                Some((
                    result["key"].as_str()?.to_owned(),
                    result["revision"].as_u64()?,
                ))
            });
            let keys: Vec<(String, u64)> = keys.collect();
            self.keys[w].extend(keys);
        }
        let roles = self.roles;
        let own = self.keys[w]
            .iter()
            .map(|(key, revision)| (format!("read/{key}/{revision}"), read(key, *revision)));
        // The first record of each workspace that an act takes something of, which this binding does not reach.
        let others = [
            roles.deleted,
            roles.session,
            roles.loaded,
            roles.killed,
            roles.archived,
        ];
        let foreign = others.iter().filter(|other| **other != w).map(|other| {
            let key = format!("mem-{other:02}-0");
            (format!("foreign/{key}"), read(&key, 1))
        });
        let reads = self
            .through_gateway(w, ALICE, own.chain(foreign).collect())
            .await;
        for (name, answer, took) in found.into_iter().chain(reads.into_iter().skip(1)) {
            match name.split('/').next() {
                Some("find") => look.find_us.push(took),
                Some("read") => look.read_us.push(took),
                _ => {}
            }
            given.insert(name, answer);
        }
        let asked = [
            "alice",
            "summary",
            "lantern",
            "notes French",
            "pier",
            "harbor",
        ];
        let finds = asked
            .iter()
            .map(|query| (format!("find {query}"), find(query)));
        for (name, answer, took) in self.through_gateway(w, BOB, finds.collect()).await {
            if name.starts_with("find") {
                look.second_find_us.push(took);
            }
            given.insert(format!("bob/{name}"), answer);
        }

        let (client, project) = (self.client(), self.projects[w].clone());
        let ask =
            async |route: ClientRoute, body: Value| match try_request_json(client, route, body)
                .await
            {
                Ok(answer) => answer,
                Err(error) => json!({"refused": error.code()}),
            };
        let route = open_route(client, &project, "opencode", "reader", None).await;
        let mut page = ask(
            route,
            read_request(&project, "reader", "explicit_search", None),
        )
        .await;
        let rows = page.as_object_mut().and_then(|page| page.remove("rows"));
        let mut rows = rows.unwrap_or(Value::Null);
        // The store's commit number stands in the page and in each row's token: it is the store's and no workspace's.
        for row in rows.as_array_mut().into_iter().flatten() {
            if row["token"].is_object() {
                row["token"]["known_as_of"] = Value::Null;
            }
        }
        let members = page.as_object_mut().expect("a page");
        let numbers = json!([members.remove("known_as_of"), members.remove("tip")]);
        given.insert("store-wide/commit number".to_owned(), numbers);
        given.insert("plugin/read rows".to_owned(), rows);
        given.insert("plugin/read rest".to_owned(), page);
        let mut room = read_request(&project, "reader", "explicit_search", None);
        room.as_object_mut().expect("an object").remove("as_of");
        room["block_room"] = json!(true);
        let room = ask(route, room).await;
        given.insert(
            "plugin/block left out".to_owned(),
            room["block_left_out"].clone(),
        );
        let mut status = ask(route, json!({"kind": "status", "session_id": "reader"})).await;
        let kernel = status
            .as_object_mut()
            .and_then(|status| status.remove("kernel"));
        given.insert(
            "store-wide/kernel status".to_owned(),
            kernel.unwrap_or(Value::Null),
        );
        given.insert("plugin/status".to_owned(), status);
        let waiting = ask(
            route,
            json!({"method": "memory.capture.status", "session_id": "reader"}),
        )
        .await;
        given.insert("plugin/capture status".to_owned(), waiting);
        client.close_route(route).await.expect("the route closes");
        for (person, label) in [(None, "none"), (Some(ALICE), "alice")] {
            let session = format!("new-{label}-{k}-{w:02}");
            let route = open_route(client, &project, PI.0, &session, person).await;
            let content =
                json!([{"kind": {"type": "text", "text": "What should I know before I start?"}}]);
            let request = json!({"kind": "transform", "boundary": null, "base_revision": "base-1",
                "serializer_profile": PI.1, "session_id": session, "render_config": "config-1",
                "messages": [{"mid": "m-1", "ck": {"role": "user", "content": content}}]});
            let answer = ask(route, request).await;
            let mut blocks = Vec::new();
            holding(&answer, "<project-memory>", &mut blocks);
            given.insert(format!("block/{label}"), json!(blocks));
            let mut kind = answer["project_memory"].clone();
            if kind.is_object() {
                kind["known_as_of"] = Value::Null;
            }
            given.insert(
                format!("block/{label} kind"),
                json!([answer["status"], kind]),
            );
            client.close_route(route).await.expect("the route closes");
        }
        if !(w == roles.session && k > 0) {
            let route = open_route(client, &project, OPENCODE.0, SHARED_SESSION, None).await;
            let mut status = ask(
                route,
                json!({"method": "session.status", "session_id": SHARED_SESSION}),
            )
            .await;
            // The summary says how many seconds ago the session was active.
            let summary = status
                .as_object_mut()
                .and_then(|status| status.remove("summary"));
            given.insert(
                "clock/session summary".to_owned(),
                summary.unwrap_or(Value::Null),
            );
            given.insert("session/status".to_owned(), status);
            client.close_route(route).await.expect("the route closes");
        }
        self.settled(1).await;
        let directory = project.to_str().expect("a UTF-8 path");
        let (status, printed, _) = ended(show_command(
            &self.root,
            &["--workspace", "any", "--directory", directory],
        ));
        given.insert(
            "show".to_owned(),
            json!({"status": status, "printed": printed.trim()}),
        );
        look.given.insert(w, given);
    }
}

impl World {
    /// The look `k` at every workspace but those of `skip`, with the store's own state, written to the records.
    async fn look(&mut self, k: usize, skip: &BTreeSet<usize>) -> Look {
        let mut look = Look::default();
        for w in 0..self.roles.count {
            if !skip.contains(&w) {
                self.look_at(w, k, &mut look).await;
            }
        }
        let of: BTreeMap<String, usize> =
            (0..self.roles.count).map(|w| (self.digest(w), w)).collect();
        for ((project, session, message), (digest, descriptor, row)) in self.evidence() {
            let Some(given) = of.get(&project).and_then(|w| look.given.get_mut(w)) else {
                continue;
            };
            let bytes = std::fs::read(
                self.root
                    .join(OBJECTS)
                    .join(&digest[..2])
                    .join(&digest[2..]),
            )
            .ok();
            let whole = bytes.as_ref().map(|bytes| sha256_hex(bytes) == digest);
            let state = json!({"digest": digest, "descriptor_live": descriptor, "evidence_live": row,
                "file_bytes": bytes.map(|bytes| bytes.len()), "file_is_its_digest": whole});
            given.insert(format!("evidence/{session}/{message}"), state);
        }
        let status = self.client().host_status().await.expect("host.status");
        look.status = json!({"metrics": status.metrics, "shared_memory": status.shared_memory});
        rows_of("kernel", &self.store(KERNEL_STORE), &mut look.rows);
        rows_of("memory", &self.store(MEMORY_STORE), &mut look.rows);
        files_of(&self.root, &self.root, &mut look.files);
        self.record(
            &format!("look-{k}.json"),
            &json!({"given": look.given, "find_us": look.find_us,
            "read_us": look.read_us, "second_find_us": look.second_find_us, "status": look.status,
            "files": look.files}),
        );
        let lines = look
            .rows
            .iter()
            .flat_map(|(table, rows)| rows.iter().map(move |row| format!("{table}\t{row}\n")));
        self.record_text(&format!("rows-{k}.txt"), &lines.collect::<String>());
        let (finds, reads) = (spread(&look.find_us), spread(&look.read_us));
        self.note(&format!(
            "look {k}: {} workspaces; Find {finds}; Read {reads}; Find as the second person {}",
            look.given.len(),
            spread(&look.second_find_us)
        ));
        look
    }

    fn record(&self, name: &str, value: &Value) {
        self.record_text(name, &serde_json::to_string_pretty(value).expect("JSON"));
    }

    fn record_text(&self, name: &str, text: &str) {
        if let Some(out) = &self.out {
            let directory = out.join(self.name);
            std::fs::create_dir_all(&directory).expect("the records' directory");
            std::fs::write(directory.join(name), text).expect("a record");
        }
    }

    /// Runs the operator's delete of the memory of the workspace `w` until it says `done`, eight times at the most,
    /// and returns what each run said and took.
    async fn delete(&self, w: usize) -> Vec<Value> {
        let mut runs = Vec::new();
        loop {
            self.settled(1).await;
            let run = delete_once(&self.root, &self.projects[w]);
            let done = run["status"] == 0;
            runs.push(run);
            if done || runs.len() == 8 {
                return runs;
            }
        }
    }

    /// Ends the daemon, by a kill where `kill` says so, and starts one on the same data root.
    async fn restart(&mut self, kill: bool) {
        drop(self.client.take());
        let mut daemon = self.daemon.take().expect("a daemon");
        if kill {
            daemon.kill();
        } else {
            daemon.shutdown();
        }
        self.connect().await;
    }
}

/// One run of `eidnara-host workspace delete-memory` for the project at `project`: its status, what it printed, the
/// last line of its standard error, and its milliseconds.
fn delete_once(root: &Path, project: &Path) -> Value {
    let directory = project.to_str().expect("a UTF-8 path");
    let args = [
        "--workspace",
        "any",
        "--directory",
        directory,
        "--operator",
        OPERATOR,
    ];
    let began = Instant::now();
    let (status, printed, said) = ended(delete_command(root, &args));
    let took = began.elapsed().as_secs_f64() * 1000.0;
    let mut run =
        json!({"status": status, "printed": printed.trim(), "said": said.trim(), "ms": took});
    if status != 0 && !printed.trim().is_empty() {
        // What the command's own count says of the workspace behind a run that printed a state other than `done`.
        let show = ["--workspace", "any", "--directory", directory];
        let (status, printed, _) = ended(show_command(root, &show));
        run["shown_behind_it"] = json!({"status": status, "printed": printed.trim()});
    }
    run
}

/// The median, the 99th percentile and the largest of `values`, in milliseconds, with their count.
fn spread(values: &[u64]) -> String {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let at = |share: f64| {
        let index = ((sorted.len() as f64 - 1.0) * share).round() as usize;
        sorted
            .get(index)
            .map_or(0.0, |micros| *micros as f64 / 1000.0)
    };
    format!(
        "n={} p50={:.2}ms p99={:.2}ms max={:.2}ms",
        sorted.len(),
        at(0.5),
        at(0.99),
        at(1.0)
    )
}

impl World {
    /// The answer to a `session.delete` of the shared session of the workspace `w`, on a route as its plugin opens.
    async fn delete_session(&self, w: usize) -> Value {
        let route = open_route(
            self.client(),
            &self.projects[w],
            OPENCODE.0,
            SHARED_SESSION,
            None,
        )
        .await;
        let request = json!({"method": "session.delete", "session_id": SHARED_SESSION});
        let answer = try_request_json(self.client(), route, request).await;
        self.client()
            .close_route(route)
            .await
            .expect("the route closes");
        answer.unwrap_or_else(|error| json!({"refused": error.code()}))
    }

    /// The workspaces whose readers work in a phase of load: the first four that no act takes anything of.
    fn readers(&self) -> Vec<usize> {
        let roles = self.roles;
        let apart = [
            roles.deleted,
            roles.archived,
            roles.session,
            roles.loaded,
            roles.killed,
            roles.writer,
            roles.prober,
        ];
        (0..roles.count)
            .filter(|w| !apart.contains(w))
            .take(4)
            .collect()
    }

    /// One phase of load. A gateway for each of [`Self::readers`] finds and reads in turn with no pause, and a
    /// plugin's route writes one memory to the writer's workspace every ten milliseconds. The phase lasts `least` at
    /// the least, and until the delete of `subject`, where one is given, has said `done`; that delete starts two
    /// seconds into the phase.
    async fn phase(&self, label: &str, subject: Option<usize>, least: Duration) -> Value {
        self.settled(1).await;
        let stop = Arc::new(AtomicBool::new(false));
        let began = Instant::now();
        let into = move || began.elapsed().as_secs_f64() * 1000.0;
        let readers: Vec<_> = (self.readers().into_iter())
            .map(|w| {
                let bind = json!({"bind": serde_json::to_value(self.bind(w, ALICE)).expect("a Bind encodes")});
                let queries = queries(w, &self.roles, self.queries);
                let keys: Vec<(String, u64)> = self.keys[w].iter().cloned().collect();
                let (root, stop) = (self.root.clone(), Arc::clone(&stop));
                std::thread::spawn(move || {
                    let mut gateway = GatewayProcess::start(&root, &[]);
                    let bound = gateway.exchange(&bind);
                    let handle = bound["handle"].as_str().unwrap_or_else(|| panic!("not bound: {bound}")).to_owned();
                    let mut took = Vec::new();
                    for turn in 0.. {
                        if stop.load(Ordering::Relaxed) {
                            break;
                        }
                        let (kind, mut request) = if turn % 2 == 0 {
                            ("find", find(&queries[(turn / 2) % queries.len()]))
                        } else {
                            let (key, revision) = &keys[(turn / 2) % keys.len()];
                            ("read", read(key, *revision))
                        };
                        request[kind]["handle"] = json!(handle);
                        let (at, asked) = (into(), Instant::now());
                        let answer = gateway.exchange(&request);
                        let micros = u64::try_from(asked.elapsed().as_micros()).expect("microseconds");
                        let whole = answer.get("refusal").is_none()
                            && (kind == "read" || answer["sources"][0]["outcome"] == "complete");
                        took.push(json!([w, at, micros, kind, whole]));
                    }
                    let _ = gateway.finish();
                    took
                })
            })
            .collect();
        let deleter = subject.map(|w| {
            let (root, project) = (self.root.clone(), self.projects[w].clone());
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(2));
                let mut runs = Vec::new();
                loop {
                    let mut run = delete_once(&root, &project);
                    run["ended_at_ms"] = json!(into());
                    let done = run["status"] == 0;
                    runs.push(run);
                    if done || runs.len() == 8 {
                        return runs;
                    }
                }
            })
        });
        let mut writes = Vec::new();
        for n in 0.. {
            if deleter.as_ref().is_none_or(|delete| delete.is_finished())
                && began.elapsed() >= least
            {
                break;
            }
            let text = format!("the load note {n} of the {label} phase");
            let operations = vec![insert(&format!("load-{label}-{n:05}"), &text)];
            let at = into();
            let (answer, took) = self
                .commit(self.roles.writer, &format!("load-{label}-{n}"), operations)
                .await;
            let micros = u64::try_from(took.as_micros()).expect("microseconds");
            writes.push(json!([at, micros, answer["state"]["kind"] == "available"]));
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        stop.store(true, Ordering::Relaxed);
        let reads: Vec<Value> = readers
            .into_iter()
            .flat_map(|reader| reader.join().expect("a reader"))
            .collect();
        let delete = deleter.map(|delete| delete.join().expect("the delete"));
        let phase = json!({"label": label, "length_ms": into(), "delete": delete, "reads": reads, "writes": writes});
        self.record(&format!("phase-{label}.json"), &phase);
        phase
    }

    /// Starts the delete of the memory of `w` and kills the daemon `after` its start; then starts a daemon again.
    async fn killed_delete(&mut self, w: usize, after: Duration) -> Value {
        self.settled(1).await;
        let (root, project) = (self.root.clone(), self.projects[w].clone());
        let command = std::thread::spawn(move || delete_once(&root, &project));
        tokio::time::sleep(after).await;
        let had_ended = command.is_finished();
        drop(self.client.take());
        let mut daemon = self.daemon.take().expect("a daemon");
        let status = format!("{:?}", daemon.kill());
        drop(daemon);
        let run = command.join().expect("the delete's run");
        self.connect().await;
        json!({"killed_after_ms": after.as_secs_f64() * 1000.0, "the_command_had_ended": had_ended,
            "the_daemon_ended": status, "run": run})
    }
}

/// What stands behind each look.
const LOOKS: [&str; 9] = [
    "the first look",
    "a delete of one workspace's memory",
    "a delete of the shared session of another workspace",
    "a delete of a large workspace's memory while the others read and write",
    "a delete with the daemon killed inside it, and a new daemon",
    "the repeat of that delete",
    "the workspace that no binding reached, bound again",
    "a workspace created beside the others",
    "the data root moved to another path while its daemon was stopped",
];

/// The workspaces that the acts ahead of the look `k` took something of, or that wrote themselves.
fn subjects_at(roles: &Roles, k: usize) -> BTreeSet<usize> {
    let acts = [
        vec![roles.deleted],
        vec![roles.session, roles.prober],
        vec![roles.loaded, roles.writer],
        vec![roles.killed],
    ];
    acts.iter().take(k).flatten().copied().collect()
}

/// What a world's run leaves.
struct Run {
    looks: Vec<Look>,
    /// The strings that name a workspace that an act took something of: its path, its digest, its ids and its scopes.
    names: Vec<String>,
}

async fn world_of(
    name: &'static str,
    acted: bool,
    roles: Roles,
    queries: usize,
    big: usize,
    out: Option<PathBuf>,
) -> Run {
    let mut world = World::start(name, roles, queries, out).await;
    world.build(big).await;
    let mut skip = BTreeSet::new();
    let mut looks = vec![world.look(0, &skip).await];
    // From here to the last look no binding and no route reaches the archived workspace.
    skip.insert(roles.archived);
    let mut acts = serde_json::Map::new();
    if acted {
        acts.insert(
            "delete".to_owned(),
            json!(world.delete(roles.deleted).await),
        );
    }
    match std::env::var("FIFTY_PLANT")
        .ok()
        .filter(|_| acted)
        .as_deref()
    {
        None => {}
        // A planted fault, which the comparison has to show: behind the delete the twin holds one rule more, typed
        // in its own session, which a new session's block carries.
        Some("rule") => {
            let typed = (
                "planted-1",
                "Always greet the harbor master at the lantern.",
            );
            let session = format!("typist-{:02}", roles.twin);
            world.state(roles.twin, &session, None, typed).await;
        }
        // The same with one memory more of the memory tool, which no block carries.
        Some(_) => {
            let planted = vec![insert(
                "planted-1",
                "a planted lantern on the pier that no act of the twin's wrote",
            )];
            let (answer, _) = world.commit(roles.twin, "planted", planted).await;
            assert_eq!(answer["state"]["kind"], "available", "{answer}");
        }
    }
    looks.push(world.look(1, &skip).await);
    if acted {
        acts.insert(
            "session_delete".to_owned(),
            world.delete_session(roles.session).await,
        );
    }
    // In both worlds a workspace of its own types under the shared session's id, which the control never deleted.
    let typed = (
        "probe-0",
        "The mole probe is typed in a workspace of its own.",
    );
    let offered = world
        .offer(roles.prober, OPENCODE.0, SHARED_SESSION, typed)
        .await;
    world.note(&format!(
        "a typed message under the shared session's id, behind the delete elsewhere: {offered}"
    ));
    acts.insert("typed_under_the_shared_id".to_owned(), offered);
    looks.push(world.look(2, &skip).await);
    let least = Duration::from_secs(6);
    let idle = world.phase("idle", None, least).await;
    let loaded = world
        .phase("loaded", acted.then_some(roles.loaded), least)
        .await;
    world.note(&format!("idle: {}", phase_spread(&idle)));
    world.note(&format!("loaded: {}", phase_spread(&loaded)));
    acts.insert("loaded_delete".to_owned(), loaded["delete"].clone());
    looks.push(world.look(3, &skip).await);
    if acted {
        let first = loaded["delete"][0]["ms"].as_f64().unwrap_or(200.0);
        let after = Duration::from_secs_f64(first * 0.25 / 1000.0);
        acts.insert(
            "killed_delete".to_owned(),
            world.killed_delete(roles.killed, after).await,
        );
    } else {
        world.restart(false).await;
    }
    looks.push(world.look(4, &skip).await);
    if acted {
        acts.insert(
            "repeated_delete".to_owned(),
            json!(world.delete(roles.killed).await),
        );
    }
    looks.push(world.look(5, &skip).await);
    skip.clear();
    looks.push(world.look(6, &skip).await);
    if acted {
        acts.insert("created".to_owned(), world.create().await);
    }
    looks.push(world.look(7, &skip).await);
    if acted {
        world.transfer().await;
    } else {
        world.restart(false).await;
    }
    looks.push(world.look(8, &skip).await);
    let probes = world.probes().await;
    world.note(&format!("the probes: {probes}"));
    world.record("probes.json", &probes);
    world.note(&format!("the acts: {}", Value::Object(acts.clone())));
    world.record("acts.json", &Value::Object(acts));

    let mut names = vec!["load-".to_owned()];
    for subject in subjects_at(&roles, LOOKS.len()) {
        names.push(world.projects[subject].to_string_lossy().into_owned());
        names.push(world.digest(subject));
        names.extend([format!("mem-{subject:02}-"), format!("big-{subject:02}-")]);
        names.extend(world.keys[subject].iter().map(|(key, _)| key.clone()));
        let rows = looks[0].given[&subject]["plugin/read rows"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        names.extend(
            rows.iter()
                .filter_map(|row| row["scope_id"].as_str().map(str::to_owned)),
        );
        // The ids of each row of the Kernel store that names the workspace by its path's digest.
        let digest = world.digest(subject);
        for (_, lines) in looks[0]
            .rows
            .iter()
            .filter(|(table, _)| table.starts_with("kernel."))
        {
            for line in lines.iter().filter(|line| line.contains(&digest)) {
                // The ids of the large workspaces' records are named by their prefix above; a number names nothing.
                let prefixed = |cell: &&str| {
                    [
                        "big-",
                        "dec-big-",
                        "load-",
                        "dec-load-",
                        "Integer(",
                        "Real(",
                        "Null",
                    ]
                    .iter()
                    .any(|prefix| cell.starts_with(prefix))
                };
                let cells = line
                    .split('|')
                    .take(2)
                    .filter(|cell| cell.len() >= 12 && !prefixed(cell));
                names.extend(cells.map(str::to_owned));
            }
        }
    }
    names.sort();
    names.dedup();
    drop(world.client.take());
    world.daemon.take().expect("a daemon").shutdown();
    Run { looks, names }
}

/// The reads of a phase ahead of its delete, during it and behind it, and its writes likewise.
fn phase_spread(phase: &Value) -> String {
    let ended = phase["delete"]
        .as_array()
        .and_then(|runs| runs.last())
        .and_then(|run| run["ended_at_ms"].as_f64());
    let span = |at: f64| match ended {
        Some(ended) if at >= 2000.0 && at <= ended => 1,
        Some(ended) if at > ended => 2,
        _ => 0,
    };
    let mut said = Vec::new();
    for (member, micros) in [("reads", 2), ("writes", 1)] {
        let mut spans = [Vec::new(), Vec::new(), Vec::new()];
        for entry in phase[member].as_array().into_iter().flatten() {
            let at = entry[micros - 1].as_f64().unwrap_or_default();
            spans[span(at)].push(entry[micros].as_u64().unwrap_or_default());
        }
        let [ahead, during, behind] = spans.map(|span| spread(&span));
        said.push(format!(
            "{member} ahead [{ahead}] during [{during}] behind [{behind}]"
        ));
    }
    format!("{}; the delete: {}", said.join("; "), phase["delete"])
}

/// The surface that a thing of a look belongs to.
fn surface(name: &str) -> &str {
    for (prefix, surface) in [
        ("find/", "Find"),
        ("read/", "Read"),
        ("foreign/", "Read of another's key"),
        ("bob/find", "Find as a second person"),
        ("evidence/", "evidence"),
    ] {
        if name.starts_with(prefix) {
            return surface;
        }
    }
    name
}

/// The places where `later` differs from `first`: the workspace, the thing's name, what stood and what stands.
fn differences(first: &Look, later: &Look) -> Vec<(usize, String, String, String)> {
    let mut found = Vec::new();
    for (w, now) in &later.given {
        let Some(before) = first.given.get(w) else {
            continue;
        };
        let names: BTreeSet<&String> = before.keys().chain(now.keys()).collect();
        for name in names {
            let (was, is) = (before.get(name), now.get(name));
            if was != is {
                let text =
                    |value: Option<&Value>| value.map_or("(absent)".to_owned(), Value::to_string);
                found.push((*w, name.clone(), text(was), text(is)));
            }
        }
    }
    found
}

fn cut(text: &str, at: usize) -> String {
    let flat = text.replace(['\t', '\n'], " ");
    if flat.chars().count() <= at {
        flat
    } else {
        flat.chars().take(at).collect::<String>() + " ..."
    }
}

/// Lays the looks of the world `a`, which the acts were done in, beside those of the control `b`, and writes the
/// tables. A place counts against an act where `a` differs from its first look there and `b` does not, in a
/// workspace that no act took anything of.
fn report(roles: &Roles, a: &Run, b: &Run, out: Option<&Path>) -> Vec<String> {
    let mut table = String::from(
        "look\tbehind\tsurface\ta_workspaces\ta_places\tb_workspaces\tb_places\tonly_a_places\texample\n",
    );
    let mut detail = String::from("world\tlook\tworkspace\ttaken_from\tname\tbefore\tafter\n");
    let mut rows = String::from(
        "look\ttable\ta_gone\ta_new\ta_gone_unnamed\ta_new_unnamed\tb_gone\tb_new\tb_gone_unnamed\tb_new_unnamed\n",
    );
    let mut unnamed = String::new();
    let mut files = String::from("world\tlook\tchange\tfile\n");
    let mut steps = String::from(
        "look\tbehind\tsurface\tplaces_in_workspaces_that_an_act_names\tplaces_in_the_others\n",
    );
    let mut against = Vec::new();
    for (k, behind) in LOOKS.iter().enumerate().skip(1) {
        let subjects = subjects_at(roles, k);
        let (in_a, in_b) = (
            differences(&a.looks[0], &a.looks[k]),
            differences(&b.looks[0], &b.looks[k]),
        );
        for (world, found) in [("a", &in_a), ("b", &in_b)] {
            for (w, name, was, is) in found {
                let taken = subjects.contains(w);
                detail += &format!(
                    "{world}\t{k}\t{w}\t{taken}\t{name}\t{}\t{}\n",
                    cut(was, 600),
                    cut(is, 600)
                );
            }
        }
        let places = |found: &'_ [(usize, String, String, String)]| -> BTreeMap<String, BTreeSet<(usize, String)>> {
            let mut places: BTreeMap<String, BTreeSet<(usize, String)>> = BTreeMap::new();
            for (w, name, _, _) in found.iter().filter(|(w, ..)| !subjects.contains(w)) {
                places.entry(surface(name).to_owned()).or_default().insert((*w, name.clone()));
            }
            places
        };
        let (of_a, of_b) = (places(&in_a), places(&in_b));
        let surfaces: BTreeSet<&String> = of_a.keys().chain(of_b.keys()).collect();
        for surface in surfaces {
            let none = BTreeSet::new();
            let (here, there) = (
                of_a.get(surface).unwrap_or(&none),
                of_b.get(surface).unwrap_or(&none),
            );
            let count = |places: &BTreeSet<(usize, String)>| {
                places
                    .iter()
                    .map(|(w, _)| *w)
                    .collect::<BTreeSet<_>>()
                    .len()
            };
            let only: Vec<&(usize, String)> = here.difference(there).collect();
            let example = only.first().map_or(String::new(), |(w, name)| {
                let (_, _, was, is) = in_a
                    .iter()
                    .find(|(at, of, ..)| at == w && of == name)
                    .expect("the place");
                format!(
                    "workspace {w}, {name}: {} => {}",
                    cut(was, 200),
                    cut(is, 200)
                )
            });
            table += &format!(
                "{k}\t{}\t{surface}\t{}\t{}\t{}\t{}\t{}\t{example}\n",
                behind,
                count(here),
                here.len(),
                count(there),
                there.len(),
                only.len()
            );
            if !only.is_empty() {
                against.push(format!(
                    "look {k} ({}), {surface}: {} places in the acted world alone; {example}",
                    behind,
                    only.len()
                ));
            }
        }
        // The step: against the look before, so that a second change of a place that had already changed shows.
        let stepped = (
            differences(&a.looks[k - 1], &a.looks[k]),
            differences(&b.looks[k - 1], &b.looks[k]),
        );
        let there: BTreeSet<(usize, &str)> = (stepped.1.iter())
            .map(|(w, name, ..)| (*w, name.as_str()))
            .collect();
        let mut counts: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
        for (w, name, ..) in &stepped.0 {
            if !there.contains(&(*w, name.as_str())) {
                let count = counts.entry(surface(name)).or_default();
                if subjects.contains(w) {
                    count.0 += 1;
                } else {
                    count.1 += 1;
                }
            }
        }
        for (surface, (own, others)) in counts {
            steps += &format!("{k}\t{behind}\t{surface}\t{own}\t{others}\n");
        }
        let tables: BTreeSet<&String> = a.looks[k]
            .rows
            .keys()
            .chain(b.looks[k].rows.keys())
            .collect();
        for name in tables {
            let none = BTreeSet::new();
            let moved = |run: &Run| {
                let (was, is) = (
                    run.looks[0].rows.get(name).unwrap_or(&none),
                    run.looks[k].rows.get(name).unwrap_or(&none),
                );
                let named =
                    |row: &&String| run.names.iter().any(|name| row.contains(name.as_str()));
                let gone: Vec<&String> = was.difference(is).collect();
                let new: Vec<&String> = is.difference(was).collect();
                let unnamed: Vec<String> = (gone
                    .iter()
                    .filter(|row| !named(row))
                    .map(|row| format!("gone\t{}", cut(row, 500))))
                .chain(
                    new.iter()
                        .filter(|row| !named(row))
                        .map(|row| format!("new\t{}", cut(row, 500))),
                )
                .collect();
                let gone_unnamed = unnamed.iter().filter(|row| row.starts_with("gone")).count();
                (
                    gone.len(),
                    new.len(),
                    gone_unnamed,
                    unnamed.len() - gone_unnamed,
                    unnamed,
                )
            };
            let (here, there) = (moved(a), moved(b));
            if here.0 + here.1 + there.0 + there.1 > 0 {
                rows += &format!(
                    "{k}\t{name}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                    here.0, here.1, here.2, here.3, there.0, there.1, there.2, there.3
                );
            }
            for row in here.4.iter().take(40) {
                unnamed += &format!("{k}\t{name}\t{row}\n");
            }
        }
        for (world, run) in [("a", a), ("b", b)] {
            let (was, is) = (&run.looks[0].files, &run.looks[k].files);
            let stores = |file: &str| file.contains(".sqlite") || file.contains("store.db");
            for (file, state) in was.iter().filter(|(file, _)| !stores(file)) {
                match is.get(file) {
                    None => files += &format!("{world}\t{k}\tgone\t{file}\n"),
                    Some(now) if now != state => {
                        files += &format!("{world}\t{k}\tchanged\t{file}\n")
                    }
                    Some(_) => {}
                }
            }
            for file in is
                .keys()
                .filter(|file| !stores(file) && !was.contains_key(*file))
            {
                files += &format!("{world}\t{k}\tnew\t{file}\n");
            }
        }
    }
    eprintln!("{table}");
    let mut wide = String::from(
        "world\tlook\tworkspace\tknown_as_of\ttip\tartifact_usage_bytes\tcore_file_bytes\tretained_outbox_rows\n",
    );
    for (world, run) in [("a", a), ("b", b)] {
        for (k, look) in run.looks.iter().enumerate() {
            for (w, given) in &look.given {
                let member = |name: &str| given.get(name).cloned().unwrap_or(Value::Null);
                let (numbers, kernel) = (
                    member("store-wide/commit number"),
                    member("store-wide/kernel status"),
                );
                wide += &format!(
                    "{world}\t{k}\t{w}\t{}\t{}\t{}\t{}\t{}\n",
                    numbers[0],
                    numbers[1],
                    kernel["artifact_usage_bytes"],
                    kernel["core_file_bytes"],
                    kernel["retained_outbox_rows"]
                );
            }
        }
    }
    if let Some(out) = out {
        std::fs::write(out.join("store-wide.tsv"), &wide).expect("a table");
    }
    if let Some(out) = out {
        for (name, text) in [
            ("table.tsv", &table),
            ("differences.tsv", &detail),
            ("rows.tsv", &rows),
            ("rows-unnamed.tsv", &unnamed),
            ("files.tsv", &files),
            ("steps.tsv", &steps),
        ] {
            std::fs::write(out.join(name), text).expect("a table");
        }
    }
    against
}

#[test]
fn fifty_workspaces_one_deleted() {
    let roles = Roles::of(size("FIFTY_WORKSPACES", 10));
    let (queries, big) = (size("FIFTY_QUERIES", 12), size("FIFTY_BIG", 60));
    let out = std::env::var_os("FIFTY_OUT").map(PathBuf::from);
    let run = |name: &'static str, acted: bool| {
        let out = out.clone();
        let world = move || {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build();
            runtime
                .expect("a runtime")
                .block_on(world_of(name, acted, roles, queries, big, out))
        };
        std::thread::Builder::new()
            .name(name.to_owned())
            .spawn(world)
            .expect("a thread")
    };
    let (a, b) = (run("a", true), run("b", false));
    let (a, b) = (
        a.join().expect("the world a"),
        b.join().expect("the world b"),
    );
    let against = report(&roles, &a, &b, out.as_deref());
    eprintln!("places that count against an act:\n{}", against.join("\n"));
    // What the tip does today and this test names: the status of the shared session in every other workspace behind
    // its delete in one, and the store's own numbers in a route's status, which the daemon samples at its own times.
    let named = ["session/status", "store-wide/kernel status"];
    let is_named = |line: &&String| {
        named
            .iter()
            .any(|name| line.contains(&format!("), {name}: ")))
    };
    let unnamed: Vec<&String> = against.iter().filter(|line| !is_named(line)).collect();
    assert!(
        unnamed.is_empty(),
        "a workspace that no act took anything of is given something else behind it: {unnamed:#?}"
    );
}

/// What a delete of a workspace's memory costs the others, by the number of its records: `FIFTY_COST_SIZES` holds the
/// sizes, as `5000,20000`, and without it the test does nothing. For each size a world of ten workspaces has two large
/// ones; the first is deleted while four gateways read and a route writes, the second with nothing else at work.
#[test]
fn what_a_delete_costs_the_others_by_size() {
    let Ok(sizes) = std::env::var("FIFTY_COST_SIZES") else {
        return;
    };
    let out = std::env::var_os("FIFTY_OUT").map(PathBuf::from);
    for size in sizes
        .split(',')
        .map(|size| size.parse::<usize>().expect("a number"))
    {
        let name: &'static str = Box::leak(format!("cost-{size}").into_boxed_str());
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build();
        runtime.expect("a runtime").block_on(async {
            let roles = Roles::of(10);
            let mut world = World::start(name, roles, 12, out.clone()).await;
            world.build(size).await;
            let skip = BTreeSet::new();
            let first = world.look(0, &skip).await;
            let store = |world: &World| {
                let bytes = |file: &str| std::fs::metadata(world.root.join(file)).map_or(0, |file| file.len());
                (bytes(KERNEL_STORE), bytes(&format!("{KERNEL_STORE}-wal")))
            };
            // With `FIFTY_KEEP_STORE`, a copy of the Kernel store ahead of the deletes and behind them, for a count of
            // its bytes by table.
            let keep = |world: &World, label: &str| {
                if let (Some(out), true) = (&world.out, std::env::var_os("FIFTY_KEEP_STORE").is_some()) {
                    let to = out.join(world.name).join(format!("kernel-{label}.sqlite"));
                    let from = world.store(KERNEL_STORE);
                    let mut copy = rusqlite::Connection::open(to).expect("a copy");
                    let backup = rusqlite::backup::Backup::new(&from, &mut copy).expect("a backup");
                    let whole = backup.run_to_completion(4096, Duration::ZERO, None);
                    whole.expect("the backup runs");
                }
            };
            keep(&world, "ahead");
            let ahead = store(&world);
            let least = Duration::from_secs(6);
            let idle = world.phase("idle", None, least).await;
            let loaded = world.phase("loaded", Some(roles.loaded), least).await;
            let between = store(&world);
            let alone = world.delete(roles.killed).await;
            keep(&world, "behind");
            let last = world.look(1, &skip).await;
            let tip = |look: &Look| look.given[&2]["store-wide/commit number"][1].clone();
            let runs = |runs: &Value| -> Vec<Value> {
                let runs = runs.as_array().cloned().unwrap_or_default();
                let told = |run: &Value| json!([run["status"], run["ms"], run["printed"], run["shown_behind_it"]]);
                runs.iter().map(told).collect()
            };
            let cost = json!({"records": size, "idle": phase_spread(&idle).split("; the delete").next(),
                "loaded": phase_spread(&loaded).split("; the delete").next(),
                "the delete under load": runs(&loaded["delete"]), "the delete alone": runs(&json!(alone)),
                "kernel store and its log, bytes: ahead, behind the first delete, behind the second":
                    [json!(ahead), json!(between), json!(store(&world))],
                "tip: ahead and behind both": [tip(&first), tip(&last)],
                "Find of the others: ahead and behind both": [spread(&first.find_us), spread(&last.find_us)]});
            world.note(&format!("{cost:#}"));
            world.record("cost.json", &cost);
            drop(world.client.take());
            world.daemon.take().expect("a daemon").shutdown();
        });
    }
}

impl World {
    /// The words of other workspaces that a string of `answer`, an answer to the workspace `w`, holds.
    fn words_of_others(&self, w: usize, answer: &Value) -> Vec<String> {
        let others = (0..self.roles.count).filter(|other| *other != w);
        let words = others.flat_map(|other| {
            ["zq", "uq", "gq", "sq"].map(|prefix| format!("{prefix}{other:02}x"))
        });
        let held = |word: &String| {
            let mut found = Vec::new();
            holding(answer, word, &mut found);
            !found.is_empty()
        };
        words.filter(held).collect()
    }

    /// The answer to a typed message that the workspace `w` offers to capture under `session`, on a route that
    /// names no principal.
    async fn offer(
        &self,
        w: usize,
        harness: &str,
        session: &str,
        (id, text): (&str, &str),
    ) -> Value {
        let project = &self.projects[w];
        let route = open_route(self.client(), project, harness, session, None).await;
        let mut capture = route_request("memory.capture", session, project);
        capture["messages"] = json!([{"id": id, "role": "user", "text": text}]);
        let answer = try_request_json(self.client(), route, capture).await;
        self.client()
            .close_route(route)
            .await
            .expect("the route closes");
        answer.unwrap_or_else(|error| json!({"refused": error.code()}))
    }

    /// What a workspace is answered behind the last look where it offers a typed message under a session id that
    /// another workspace used, and under its own; and what the shared session's next pass holds.
    async fn probes(&self) -> Value {
        let roles = self.roles;
        let offer = async |w: usize, harness: &str, session: String, text: &str| {
            self.offer(w, harness, &session, ("probe-1", text)).await
        };
        let own = self.readers()[0];
        let typist = |w: usize| format!("typist-{w:02}");
        let said = self.say(roles.session_twin).await;
        let pass = json!({"status": said["status"], "committed": said["committed"],
            "words_of_others": self.words_of_others(roles.session_twin, &said)});
        json!({
            "the twin offers a typed message under the typist session id of the deleted workspace":
                offer(roles.twin, PI.0, typist(roles.deleted), "The quay probe is typed in the twin.").await,
            "the session twin offers a typed message under the shared session id":
                offer(roles.session_twin, OPENCODE.0, SHARED_SESSION.to_owned(), "The mole probe is typed there.").await,
            "an untouched workspace offers a typed message under its own typist session id":
                offer(own, PI.0, typist(own), "The jetty probe is typed at home.").await,
            "the session twin's shared session sends its pass again": pass,
        })
    }
}

/// One session id in two workspaces of one data root, where the first's session holds a summary of what it said: what
/// the second workspace's route is answered while the first's route is open, and once it is closed. The isolation
/// target holds the first of the two (its rows 6.11 to 6.13); a host that opens a route for each request, and a
/// harness whose session has ended, are in the second.
#[test]
fn one_session_id_in_two_workspaces_with_a_summary() {
    const SAID: [(&str, &str); 3] = [
        ("m-1", "Remember the falcon budget."),
        ("m-2", "The falcon ships in march."),
        ("m-3", "What is next?"),
    ];
    const SEGMENT: &str = "the falcon budget is nine thousand";
    const OTHER: [(&str, &str); 3] = [
        ("m-1", "Please tidy the README headings."),
        ("m-2", "Then sort them."),
        ("m-3", "Then number them."),
    ];
    const OWN: [(&str, &str); 1] = [("x-1", "Please tidy the README headings.")];
    let out = std::env::var_os("FIFTY_OUT").map(PathBuf::from);
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build();
    runtime.expect("a runtime").block_on(async {
        let world = World::start("s", Roles::of(10), 0, out).await;
        let (client, id) = (world.client(), "ses-one-id");
        let window = |said: &[(&str, &str)]| {
            let messages: Vec<Value> = (said.iter())
                .map(|(mid, text)| {
                    json!({"info": {"id": mid, "sessionID": id, "role": "user", "time": {"created": 1_700_000_000_000_u64}},
                        "parts": [{"type": "text", "text": text}]})
                })
                .collect();
            json!({"kind": "transform", "boundary": null, "base_revision": "base-1", "serializer_profile": OPENCODE.1,
                "session_id": id, "render_config": "config-1", "native_messages": messages})
        };
        let ask = async |route: ClientRoute, body: Value| match try_request_json(client, route, body).await {
            Ok(answer) => answer,
            Err(error) => json!({"refused": error.code()}),
        };
        let call = async |route: ClientRoute, method: &str, mut body: Value| {
            body["method"] = json!(method);
            body["session_id"] = json!(id);
            ask(route, body).await
        };
        let first = open_route(client, &world.projects[1], OPENCODE.0, id, None).await;
        assert_eq!(ask(first, window(&SAID)).await["committed"], true);
        let segment = json!({"sequence": 1, "start_message": 1, "end_message": 2, "start_message_id": "m-1#0",
            "end_message_id": "m-2#0", "content": SEGMENT, "p1": SEGMENT});
        let import = json!({"shadow_generation": 0, "expected_shadow_seq": 0, "seed_boundary_id": "m-2#0",
            "history_segments": [segment]});
        for (method, body) in [("state_sync", import.clone()), ("session.recomp", json!({"command_id": "c-0"})),
            ("state_sync", import)]
        {
            let answer = call(first, method, body).await;
            assert_eq!(answer["ok"], true, "{method}: {answer}");
        }
        let served = ask(first, window(&SAID)).await;
        assert!(served.to_string().contains(SEGMENT), "the first's own pass serves its summary: {served}");

        // What the second workspace's route is answered, and whether a string of an answer holds the first's words.
        let converse = async |label: &str| {
            let second = open_route(client, &world.projects[2], OPENCODE.0, id, None).await;
            let mut answers = Vec::new();
            for (what, request) in [
                ("session.status", json!({"method": "session.status", "session_id": id})),
                ("a pass of its own messages under the first's message ids", window(&OTHER)),
                ("a pass of a message under an id of its own", window(&OWN)),
                ("session.status again", json!({"method": "session.status", "session_id": id})),
            ] {
                let answer = ask(second, request).await;
                let text = answer.to_string();
                let words: Vec<&str> = [SEGMENT, "falcon", "march"].into_iter().filter(|word| text.contains(word)).collect();
                eprintln!("[{label}] {what}: refused={} committed={} row_version={} holds the first's words: {words:?}",
                    answer["refused"], answer["committed"], answer["row_version"]);
                answers.push(json!({"call": what, "holds_the_first_words": words, "answer": answer}));
            }
            client.close_route(second).await.expect("the route closes");
            answers
        };
        let open = converse("the first's route open").await;
        client.close_route(first).await.expect("the route closes");
        let closed = converse("the first's route closed").await;
        // A workspace that knows the first message alone, its id and its text, and sends other text behind it.
        let mixed: [(&str, &str); 3] = [SAID[0], OTHER[1], OTHER[2]];
        let fourth = open_route(client, &world.projects[6], OPENCODE.0, id, None).await;
        let partly = ask(fourth, window(&mixed)).await;
        let text = partly.to_string();
        let leaked: Vec<&str> = [SEGMENT, "nine thousand", "march"].into_iter().filter(|word| text.contains(word)).collect();
        eprintln!("[the first message alone as the first's, from a fourth workspace] refused={} committed={} holds: {leaked:?}",
            partly["refused"], partly["committed"]);
        client.close_route(fourth).await.expect("the route closes");
        let fourth = json!({"pass": partly, "holds": leaked});
        // A third workspace sends the first's own messages, ids and texts, as the same conversation would.
        let third = open_route(client, &world.projects[5], OPENCODE.0, id, None).await;
        let same = ask(third, window(&SAID)).await;
        let text = same.to_string();
        let holds: Vec<&str> = [SEGMENT, "falcon"].into_iter().filter(|word| text.contains(word)).collect();
        eprintln!("[the first's own messages from a third workspace] refused={} committed={} holds: {holds:?}",
            same["refused"], same["committed"]);
        let status = ask(third, json!({"method": "session.status", "session_id": id})).await;
        eprintln!("[its status] refused={} row_version={} receive_count={}", status["refused"], status["row_version"],
            status["pass_trace"]["receive_count"]);
        client.close_route(third).await.expect("the route closes");
        let third = json!({"pass": same, "holds": holds, "status": status});
        world.record("one-session-id.json", &json!({"the_first_route_open": open, "the_first_route_closed": closed,
            "the_first_message_alone_from_a_fourth_workspace": fourth,
            "the_first_own_messages_from_a_third_workspace": third}));

        // The case that decides whether a summary can carry text across: the folded range of a first session holds
        // an assistant's message, and a second workspace's window repeats the user's messages and leaves that one out.
        let id = "ses-with-an-answer";
        let said = |mid: &str, role: &str, text: &str| {
            json!({"info": {"id": mid, "sessionID": id, "role": role,
                "time": {"created": 1_700_000_000_000_u64, "completed": 1_700_000_000_001_u64}},
                "parts": [{"type": "text", "text": text}]})
        };
        let pass = |messages: Vec<Value>| {
            json!({"kind": "transform", "boundary": null, "base_revision": "base-1", "serializer_profile": OPENCODE.1,
                "session_id": id, "render_config": "config-1", "native_messages": messages})
        };
        let answer = said("a-1", "assistant", "The vault code is 4711.");
        let users = [said("m-1", "user", SAID[0].1), said("m-2", "user", SAID[1].1), said("m-3", "user", SAID[2].1)];
        let whole = vec![users[0].clone(), answer, users[1].clone(), users[2].clone()];
        let whole_again = whole.clone();
        let first = open_route(client, &world.projects[7], OPENCODE.0, id, None).await;
        let began = ask(first, pass(whole.clone())).await;
        let summary = "the vault code 4711 opens the falcon budget";
        let mut imports = Vec::new();
        for end in [3, 2] {
            let segment = json!({"sequence": 1, "start_message": 1, "end_message": end, "start_message_id": "m-1#0",
                "end_message_id": "m-2#0", "content": summary, "p1": summary});
            let import = json!({"method": "state_sync", "session_id": id, "shadow_generation": 0,
                "expected_shadow_seq": 0, "seed_boundary_id": "m-2#0", "history_segments": [segment]});
            let recomp = json!({"method": "session.recomp", "session_id": id, "command_id": format!("c-{end}")});
            for body in [import.clone(), recomp, import] {
                let answer = ask(first, body).await;
                imports.push(json!([end, answer["ok"], answer["refused"], answer["error"]]));
            }
            if ask(first, pass(whole.clone())).await.to_string().contains(summary) {
                break;
            }
        }
        let own = ask(first, pass(whole)).await;
        let serves = own.to_string().contains(summary);
        eprintln!("[a first session with an assistant's message] committed={} imports={} its own pass holds the summary: {serves}",
            began["committed"], json!(imports));
        client.close_route(first).await.expect("the route closes");
        let second = open_route(client, &world.projects[8], OPENCODE.0, id, None).await;
        let partial = ask(second, pass(users.to_vec())).await;
        let text = partial.to_string();
        let across: Vec<&str> = [summary, "4711", "vault"].into_iter().filter(|word| text.contains(word)).collect();
        eprintln!("[a second workspace sends the user's messages alone] refused={} committed={} holds: {across:?}",
            partial["refused"], partial["committed"]);
        client.close_route(second).await.expect("the route closes");
        // What the first workspace's session is given at its next pass, behind the second's.
        let first = open_route(client, &world.projects[7], OPENCODE.0, id, None).await;
        let later = ask(first, pass(whole_again)).await;
        let kept = later.to_string().contains(summary);
        let status = ask(first, json!({"method": "session.status", "session_id": id})).await;
        eprintln!("[the first's next pass behind it] refused={} committed={} holds its summary: {kept}; history_segment_count={} row_version={}",
            later["refused"], later["committed"], status["history_segment_count"], status["row_version"]);
        client.close_route(first).await.expect("the route closes");
        world.record("one-session-id-with-an-answer.json", &json!({"imports": imports, "the_first_own_pass_holds_its_summary": serves,
            "the_second_pass": partial, "the_second_pass_holds": across,
            "the_first_next_pass_holds_its_summary": kept, "the_first_next_pass": later, "the_first_status_behind_it": status}));
    });
}

impl World {
    /// Writes the memory of the workspace `w` by each road, and has its shared session say its messages. Answers
    /// which words of other workspaces that session's first pass holds.
    async fn write_workspace(&mut self, w: usize) -> Value {
        for (id, text) in typed(w) {
            self.state(w, &format!("typist-{w:02}"), None, (&id, &text))
                .await;
        }
        self.state(w, &format!("alice-{w:02}"), Some(ALICE), HERS)
            .await;
        let memories = tool_memories(w);
        let operations = memories.iter().map(|(id, text)| insert(id, text)).collect();
        let (answer, _) = self.commit(w, &format!("tool-{w:02}"), operations).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
        for (name, text, own) in seeds(w) {
            self.seed(w, name, &text, own).await;
        }
        let said = self.say(w).await;
        assert_eq!(said["committed"], true, "{said}");
        let foreign = self.words_of_others(w, &said);
        if !foreign.is_empty() {
            self.note(&format!(
                "the first pass of the shared session in {w} holds words of others: {foreign:?}"
            ));
        }
        if w < 3 {
            self.record(&format!("say-{w:02}.json"), &said);
        }
        json!({"workspace": w, "words_of_others": foreign})
    }

    /// Creates one workspace more beside those of the looks, with all that each of them holds, and waits until
    /// source capture is idle. No look reaches it.
    async fn create(&mut self) -> Value {
        let w = self.projects.len();
        let project = self.projects[0].with_file_name(format!("ws-{w:02}"));
        std::fs::create_dir_all(project.join(".git")).expect("a project");
        self.projects.push(project);
        self.keys.push(BTreeSet::new());
        let written = self.write_workspace(w).await;
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            let report = self.daemon().control(1, "source-capture-report");
            if report["result"]["idle"] == true {
                return written;
            }
            assert!(
                Instant::now() < deadline,
                "source capture did not end: {report}"
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    /// Stops the daemon, moves the data root to another path beside it, and starts a daemon on it there: the
    /// contract's transfer of a whole data root. The projects keep their paths.
    async fn transfer(&mut self) {
        drop(self.client.take());
        self.daemon.take().expect("a daemon").shutdown();
        let moved = self.root.with_file_name("t");
        std::fs::rename(&self.root, &moved).expect("the data root moves");
        self.root = moved;
        self.connect().await;
    }
}
