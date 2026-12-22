//! The conformance case files through the gateway library, in process, over the fixture daemon: a provider of
//! the conformance crate's interface whose Bind, Find and Read are the library's own, which seeds through the
//! library's seeding function and opens a fresh daemon for each case. Its Bind lists what the library lists, so
//! the `stale` cases, the cautions file and the hide file alone go unserved.

use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use portable_conformance::{
    CAUTIONED_SOURCE, CaseResult, Memory, Needed, NotServed, Opened, Provider, ProviderError, Sent,
    Statement, StoreState, Stored, fixtures_dir, load_cases, run,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, FindAnswer, FindBody, FindRequest, Malformed, MemoryContent,
    Operation, ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Refusal, Request, decode_request,
};
use portable_gateway::{
    Gateway, GatewayConfig, Pooled, Received, SeedError, SeedMemory, SeedStatement, Wire, Written,
    seed,
};

use super::support::direct_host::FixtureProcess;
use super::{Daemon, bind_request};

/// The principal and host session every seeded statement binds as. Every principal of a workspace reads the
/// workspace's whole memory, so the cases' principals read what these write.
const SEEDER: (&str, &str) = ("conformance-seeder", "conformance-seed");

/// What the provider remembers of a workspace a case states.
struct Workspace {
    directory: Option<String>,
    existing_project: bool,
}

/// What the provider remembers of a memory it stored: its workspace, its head and the names a correction keeps.
struct Kept {
    workspace: String,
    head: Written,
    category: String,
    source_kind: String,
    lineage: String,
}

/// A gateway of the library as a case reaches it: release 1's, which keeps its connection for its binding's life,
/// or the pooled one of the outside seat h72, which is told that it has no request behind each of its answers, so
/// that it holds no connection between two requests of a case.
enum Served {
    Held(Box<Gateway>),
    Pooled(Box<Gateway<Pooled<Wire>>>),
}

impl Served {
    async fn bind(&mut self, request: &BindRequest) -> BindAnswer {
        match self {
            Self::Held(gateway) => gateway.bind(request).await,
            Self::Pooled(gateway) => {
                let answer = gateway.bind(request).await;
                gateway.idle().await;
                answer
            }
        }
    }

    async fn find(&self, request: &FindRequest, received: Received) -> FindAnswer {
        match self {
            Self::Held(gateway) => gateway.find(request, received).await,
            Self::Pooled(gateway) => {
                let answer = gateway.find(request, received).await;
                gateway.idle().await;
                answer
            }
        }
    }

    async fn read(&self, request: &ReadRequest, received: Instant) -> ReadAnswer {
        match self {
            Self::Held(gateway) => gateway.read(request, received).await,
            Self::Pooled(gateway) => {
                let answer = gateway.read(request, received).await;
                gateway.idle().await;
                answer
            }
        }
    }

    async fn close(self) {
        match self {
            Self::Held(gateway) => gateway.close().await,
            Self::Pooled(gateway) => gateway.close().await,
        }
    }
}

/// One case's store: a fixture daemon of its own with the gateway configuration that reaches it, the directories
/// the daemon's state and its case directories stand in, and its gateways. The store holds no client of its own:
/// the daemon admits five connections, and a case binds up to four gateways at once and seeds beside them.
struct Store {
    fixture: FixtureProcess,
    config: GatewayConfig,
    _dirs: [tempfile::TempDir; 3],
    gateways: HashMap<String, Served>,
    /// Whether the store's gateways are the pooled ones.
    pooled: bool,
    workspaces: HashMap<String, Workspace>,
    memories: HashMap<String, Kept>,
    scan_bound: Option<u32>,
    puts: usize,
    killed: bool,
}

/// The provider over the gateway library.
struct Library {
    runtime: tokio::runtime::Runtime,
    store: Option<Store>,
    /// Whether each store's gateways are the pooled ones.
    pooled: bool,
}

fn failed(what: &str, error: impl std::fmt::Debug) -> ProviderError {
    ProviderError(format!("{what}: {error:?}"))
}

/// `seed`, sent again while the daemon still ends the connection of the call before it: the daemon counts a closed
/// connection for some milliseconds behind its close, so a seed sent right after another's end can find no
/// connection. The route tries such a connect again inside its window and answers `daemon_busy` once the window has
/// passed, and `daemon_unreachable` where another failure of the connect or a route the daemon did not open answers,
/// nothing sent in either case; both
/// are sent again here. The tests' own seeding helper, which sends once, checks the store's tip around a
/// refused attempt through a client of its own; this form holds no connection, since a case binds up to four
/// gateways at once, the seed takes one more, and the daemon admits five connections.
async fn admitted(
    config: &GatewayConfig,
    request: &BindRequest,
    statement: &SeedStatement<'_>,
) -> Result<Written, SeedError> {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        match seed(config, request, statement).await {
            Err(SeedError::Refused(Refusal::DaemonUnreachable | Refusal::DaemonBusy))
                if Instant::now() < deadline =>
            {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            answer => return answer,
        }
    }
}

impl Library {
    fn new() -> Self {
        Self::of(false)
    }

    /// The provider over pooled gateways where `pooled` is set, and else over release 1's.
    fn of(pooled: bool) -> Self {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("a runtime");
        Self {
            runtime,
            store: None,
            pooled,
        }
    }

    /// The runtime and the open store, apart, so a call can block on the runtime while it holds the store.
    fn parts(&mut self) -> Result<(&tokio::runtime::Runtime, &mut Store), ProviderError> {
        let store = self
            .store
            .as_mut()
            .ok_or_else(|| ProviderError("no store is open".to_owned()))?;
        Ok((&self.runtime, store))
    }

    /// Ends the open store's gateways and its daemon, inside the runtime their clients run on.
    fn end_store(&mut self) {
        if let Some(store) = self.store.take() {
            self.runtime.block_on(async move {
                for (_, gateway) in store.gateways {
                    gateway.close().await;
                }
                drop(store.fixture);
            });
        }
    }
}

impl Drop for Library {
    fn drop(&mut self) {
        self.end_store();
    }
}

impl Store {
    /// The Bind request the seeding function derives the workspace's root and session from.
    fn seeder(&self, workspace: &str) -> Result<BindRequest, ProviderError> {
        let stated = self.workspaces.get(workspace).ok_or_else(|| {
            ProviderError("a memory of a workspace no statement named".to_owned())
        })?;
        Ok(BindRequest {
            host_session: SEEDER.1.to_owned(),
            directory: stated.directory.clone(),
            existing_project: stated.existing_project,
            ..bind_request("seed", &[1], workspace, SEEDER.0)
        })
    }

    /// The kept memory stored under `key` at `revision`, its latest.
    fn kept(&self, key: &str, revision: u64) -> Result<&Kept, ProviderError> {
        self.memories
            .get(key)
            .filter(|kept| kept.head.revision == revision)
            .ok_or_else(|| ProviderError("no memory is stored under that pair".to_owned()))
    }

    /// The gateway `name`, started at its first call.
    fn gateway(&mut self, name: &str) -> &mut Served {
        let config = self.config.clone();
        let scan_bound = self.scan_bound.map(|rows| rows as usize);
        let pooled = self.pooled;
        self.gateways.entry(name.to_owned()).or_insert_with(|| {
            if pooled {
                let gateway = Gateway::pooled(config);
                Served::Pooled(Box::new(match scan_bound {
                    Some(rows) => gateway.with_scan_bound(rows),
                    None => gateway,
                }))
            } else {
                let gateway = Gateway::new(config);
                Served::Held(Box::new(match scan_bound {
                    Some(rows) => gateway.with_scan_bound(rows),
                    None => gateway,
                }))
            }
        })
    }
}

impl Provider for Library {
    fn build_identity(&self) -> String {
        "the portable gateway library over the daemon's fixture, in process".to_owned()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.end_store();
        let daemon = self.runtime.block_on(Daemon::start());
        let config = daemon.config();
        let Daemon {
            fixture,
            client,
            scratch,
            _state: state,
        } = daemon;
        self.runtime.block_on(async move { drop(client) });
        let root = tempfile::tempdir().map_err(|error| failed("a root", error))?;
        let path = root.path().to_str().expect("a UTF-8 root").to_owned();
        self.store = Some(Store {
            fixture,
            config,
            _dirs: [scratch, state, root],
            gateways: HashMap::new(),
            pooled: self.pooled,
            workspaces: HashMap::new(),
            memories: HashMap::new(),
            scan_bound,
            puts: 0,
            killed: false,
        });
        Ok(Opened { root: path })
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        let (runtime, store) = self.parts()?;
        let config = store.config.clone();
        match statement {
            Statement::Workspace {
                workspace,
                directory,
                existing_project,
                resolves,
            } => {
                if let Some(directory) = directory.as_deref().filter(|_| *resolves) {
                    std::fs::create_dir_all(format!("{directory}/.git"))
                        .map_err(|error| failed("a project directory", error))?;
                }
                let stated = Workspace {
                    directory: directory.clone(),
                    existing_project: *existing_project,
                };
                store.workspaces.insert(workspace.clone(), stated);
                Ok(None)
            }
            Statement::Put { workspace, memory } => {
                store.puts += 1;
                let name = format!("put-{}", store.puts);
                let put = SeedStatement::Put {
                    name: &name,
                    memory: SeedMemory {
                        category: &memory.content.category,
                        summary: &memory.content.summary,
                        rationale: &memory.content.rationale,
                        source_kind: &memory.writer,
                        lineage: &memory.lineage,
                    },
                    writer: SEEDER.0,
                };
                let request = store.seeder(workspace)?;
                let head = runtime
                    .block_on(admitted(&config, &request, &put))
                    .map_err(|error| failed("a put", error))?;
                let stored = Stored {
                    key: head.object_id.clone(),
                    revision: head.revision,
                };
                let kept = Kept {
                    workspace: workspace.clone(),
                    head,
                    category: memory.content.category.clone(),
                    source_kind: memory.writer.clone(),
                    lineage: memory.lineage.clone(),
                };
                store.memories.insert(stored.key.clone(), kept);
                Ok(Some(stored))
            }
            Statement::Correct {
                key,
                revision,
                summary,
                rationale,
            } => {
                let kept = store.kept(key, *revision)?;
                let correct = SeedStatement::Correct {
                    predecessor: &kept.head,
                    memory: SeedMemory {
                        category: &kept.category,
                        summary,
                        rationale,
                        source_kind: &kept.source_kind,
                        lineage: &kept.lineage,
                    },
                    writer: SEEDER.0,
                };
                let request = store.seeder(&kept.workspace)?;
                let head = runtime
                    .block_on(admitted(&config, &request, &correct))
                    .map_err(|error| failed("a correction", error))?;
                let stored = Stored {
                    key: key.clone(),
                    revision: head.revision,
                };
                store.memories.get_mut(key).expect("kept").head = head;
                Ok(Some(stored))
            }
            Statement::Retire { key, revision } => {
                let kept = store.kept(key, *revision)?;
                let retire = SeedStatement::Retire {
                    memory: &kept.head,
                    writer: SEEDER.0,
                };
                let request = store.seeder(&kept.workspace)?;
                runtime
                    .block_on(admitted(&config, &request, &retire))
                    .map_err(|error| failed("a retirement", error))?;
                Ok(None)
            }
            // The daemon serves the disposition operations of `kernel.commit` that make Find and Read answer `outdated`
            // and `disputed`; this provider refuses both statements because it seeds through the library's seeding
            // function alone, so its Bind lists no Find on the cautioned source and no case sends it either statement.
            Statement::Caution { .. } | Statement::Hide { .. } => Err(ProviderError(
                "the library serves no caution and no hide".to_owned(),
            )),
        }
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        match state {
            StoreState::Unavailable => {
                let store = self.parts()?.1;
                if !store.killed {
                    store.fixture.kill();
                    store.killed = true;
                }
                Ok(())
            }
            StoreState::Behind { .. } => Err(ProviderError(
                "the library serves no derived state".to_owned(),
            )),
        }
    }

    fn bind(
        &mut self,
        gateway: &str,
        request: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        let request = match decode_request(&request.line()) {
            Ok(Request::Bind(request)) => request,
            Ok(_) => {
                return Err(ProviderError(
                    "a Bind line decoded as another operation".to_owned(),
                ));
            }
            Err(Malformed { request_id }) => {
                let body = BindBody::Refused {
                    refusal: Refusal::MalformedRequest,
                    versions: None,
                };
                return Ok(BindAnswer { request_id, body });
            }
        };
        let (runtime, store) = self.parts()?;
        // The daemon counts a closed connection for some milliseconds behind its close, so a Bind that follows a
        // seed or a close can find no connection while one is about to be free: the route tries it again inside
        // its window and answers `daemon_busy` where the release comes later, or `daemon_unreachable` where another
        // failure of the connect or a route the daemon did not open answers. While the daemon runs, such a Bind is
        // sent again.
        let deadline = Instant::now() + Duration::from_secs(10);
        let answer = loop {
            let answer = runtime.block_on(store.gateway(gateway).bind(&request));
            let refused_for_connection = matches!(
                answer.body,
                BindBody::Refused {
                    refusal: Refusal::DaemonUnreachable | Refusal::DaemonBusy,
                    ..
                }
            );
            if !refused_for_connection || store.killed || Instant::now() >= deadline {
                break answer;
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        Ok(answer)
    }

    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let line = request.line();
        let received = Received::now();
        let request = match decode_request(&line) {
            Ok(Request::Find(request)) => request,
            Ok(_) => {
                return Err(ProviderError(
                    "a Find line decoded as another operation".to_owned(),
                ));
            }
            Err(Malformed { request_id }) => {
                let body = FindBody::Refused {
                    refusal: Refusal::MalformedRequest,
                };
                return Ok(FindAnswer { request_id, body });
            }
        };
        let (runtime, store) = self.parts()?;
        let gateway = store.gateway(gateway);
        Ok(runtime.block_on(gateway.find(&request, received)))
    }

    fn read(
        &mut self,
        gateway: &str,
        request: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let line = request.line();
        let received = Instant::now();
        let request = match decode_request(&line) {
            Ok(Request::Read(request)) => request,
            Ok(_) => {
                return Err(ProviderError(
                    "a Read line decoded as another operation".to_owned(),
                ));
            }
            Err(Malformed { request_id }) => {
                let body = ReadBody::Refused {
                    refusal: Refusal::MalformedRequest,
                };
                return Ok(ReadAnswer { request_id, body });
            }
        };
        let (runtime, store) = self.parts()?;
        let gateway = store.gateway(gateway);
        Ok(runtime.block_on(gateway.read(&request, received)))
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        let (runtime, store) = self.parts()?;
        if let Some(gateway) = store.gateways.remove(gateway) {
            runtime.block_on(gateway.close());
        }
        Ok(())
    }
}

/// CF1: every case file of the conformance crate runs through the library. Every case passes but the `stale`
/// cases, which need the derived source the library does not list, and the cautions file and the hide file, which
/// need Find on the cautioned source it does not list; they are reported as not served, and the run passes.
#[test]
fn every_case_file_runs_through_the_library() {
    every_case_runs(Library::new());
}

/// The same case files give the same results through the pooled gateway of the outside seat h72, which holds no
/// connection between two requests of a case: no case of the release set tells it from release 1's gateway.
///
/// Planted and failing this test: a pooled gateway that asks for a connection once and no more, which answers
/// `unavailable` in eight cases where its request follows another gateway's give-back or a seed.
#[test]
fn every_case_file_runs_through_pooled_gateways() {
    every_case_runs(Library::of(true));
}

/// Runs every case file through `library` and holds each case to its result, as CF1 states.
fn every_case_runs(mut library: Library) {
    let stale = Needed {
        source: "derived".to_owned(),
        operation: Operation::Find,
    };
    let cautioned = Needed {
        source: CAUTIONED_SOURCE.to_owned(),
        operation: Operation::Find,
    };
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let unserved: HashSet<String> = (cases.iter())
        .filter(|case| case.capability.as_ref() == Some(&stale))
        .map(|case| case.name.clone())
        .collect();
    assert!(!unserved.is_empty(), "a case needs the derived source");
    let named = |files: &[&str]| -> HashSet<String> {
        (files.iter())
            .map(|file| {
                let path = fixtures_dir().join(format!("{file}.json"));
                let text = std::fs::read_to_string(path).expect("a case file");
                let case: serde_json::Value = serde_json::from_str(&text).expect("a case");
                case["name"].as_str().expect("a case name").to_owned()
            })
            .collect()
    };
    let stale_names = named(&[
        "find-stale",
        "find-stale-corrected",
        "find-stale-retired",
        "find-stale-scan-bound",
    ]);
    assert_eq!(
        unserved, stale_names,
        "the stale cases need the derived source"
    );
    let marked = named(&["label-cautioned", "hide"]);
    let lacking = |name: &String| {
        (unserved.contains(name).then(|| stale.clone()))
            .or_else(|| marked.contains(name).then(|| cautioned.clone()))
    };
    let report = run(&mut library, &cases, "gateway-library");
    let loaded: Vec<&str> = cases.iter().map(|case| case.name.as_str()).collect();
    let ran: Vec<&str> = (report.cases.iter())
        .map(|case| case.name.as_str())
        .collect();
    assert_eq!(ran, loaded, "each loaded case runs once, in order");
    let mismatched: Vec<String> = (report.cases.iter())
        .filter_map(|case| {
            let expected = match lacking(&case.name) {
                Some(capability) => CaseResult::NotServed { capability },
                None => CaseResult::Pass,
            };
            (case.result != expected).then(|| format!("{}: {:?}", case.name, case.result))
        })
        .collect();
    assert!(mismatched.is_empty(), "{mismatched:#?}");
    let not_served: Vec<NotServed> = (cases.iter())
        .filter_map(|case| {
            let capability = lacking(&case.name)?;
            let case = case.name.clone();
            Some(NotServed { case, capability })
        })
        .collect();
    assert_eq!(report.not_served, not_served);
    assert!(report.listed_but_not_served.is_empty());
    assert!(report.passed);
}

/// A store a case states unavailable twice stays unavailable: before the statements a bound gateway reads a stored
/// memory's content, and behind each of them the same Read answers `unavailable` and a fresh Bind is refused with
/// `daemon_unreachable`.
#[test]
fn a_store_stated_unavailable_twice_stays_unavailable() {
    let mut library = Library::new();
    library.open(None).expect("a store opens");
    let workspace = Statement::Workspace {
        workspace: "w".to_owned(),
        directory: None,
        existing_project: false,
        resolves: true,
    };
    library.seed(&workspace).expect("a workspace");
    let memory = Memory {
        content: MemoryContent {
            category: "DECISION".to_owned(),
            summary: "stored before the outage".to_owned(),
            rationale: String::new(),
        },
        writer: "assistant".to_owned(),
        lineage: "test".to_owned(),
    };
    let put = Statement::Put {
        workspace: "w".to_owned(),
        memory,
    };
    let stored = (library.seed(&put).expect("a put")).expect("a stored memory");
    let sent = |request| Sent {
        request,
        extra: serde_json::Map::new(),
    };
    let bind = |library: &mut Library, gateway: &str| {
        let request = bind_request("b-1", &[1], "w", "p-1");
        (library.bind(gateway, &sent(request)).expect("a Bind")).body
    };
    let BindBody::Bound { handle, .. } = bind(&mut library, "g") else {
        panic!("the first Bind is refused");
    };
    let read = |library: &mut Library| {
        let request = ReadRequest {
            request_id: "r-1".to_owned(),
            handle: handle.clone(),
            source: "memory".to_owned(),
            key: stored.key.clone(),
            revision: stored.revision,
            deadline_ms: 5000,
        };
        let sent = Sent {
            request,
            extra: serde_json::Map::new(),
        };
        (library.read("g", &sent).expect("a Read")).body
    };
    let before = read(&mut library);
    assert!(
        matches!(before, ReadBody::Answered(ReadOutcome::Content { .. })),
        "{before:?}"
    );
    for statement in ["the first statement", "the second statement"] {
        (library.set_store(&StoreState::Unavailable)).expect(statement);
        let after = read(&mut library);
        assert_eq!(
            after,
            ReadBody::Answered(ReadOutcome::Unavailable),
            "behind {statement}"
        );
        let refused = bind(&mut library, "h");
        assert!(
            matches!(
                refused,
                BindBody::Refused {
                    refusal: Refusal::DaemonUnreachable,
                    ..
                }
            ),
            "behind {statement}: {refused:?}"
        );
    }
}
