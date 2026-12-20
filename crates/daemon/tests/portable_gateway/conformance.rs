//! The conformance case files through the gateway library, in process, over the fixture daemon: a provider of
//! the conformance crate's interface whose Bind, Find and Read are the library's own, which seeds through the
//! library's seeding function and opens a fresh daemon for each case. Its Bind lists what the library lists, so
//! the `stale` cases alone go unserved.

use std::collections::{HashMap, HashSet};
use std::time::Instant;

use portable_conformance::{
    CaseResult, Needed, NotServed, Opened, Provider, ProviderError, Sent, Statement, StoreState,
    Stored, fixtures_dir, load_cases, run,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, FindAnswer, FindBody, FindRequest, Malformed, Operation,
    ReadAnswer, ReadBody, ReadRequest, Refusal, Request, decode_request,
};
use portable_gateway::{Gateway, Received, SeedMemory, SeedStatement, Written};

use super::{Daemon, admitted, bind_request};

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

/// One case's store: a fixture daemon of its own, the directory its case directories stand in, and its gateways.
struct Store {
    daemon: Daemon,
    /// The directory the daemon's stores stand in, which outlives a daemon so that another can start over them.
    state: tempfile::TempDir,
    _root: tempfile::TempDir,
    gateways: HashMap<String, Gateway>,
    workspaces: HashMap<String, Workspace>,
    memories: HashMap<String, Kept>,
    scan_bound: Option<u32>,
    puts: usize,
    bound: HashSet<String>,
    killed: bool,
}

/// The provider over the gateway library.
pub(super) struct Library {
    runtime: tokio::runtime::Runtime,
    store: Option<Store>,
}

fn failed(what: &str, error: impl std::fmt::Debug) -> ProviderError {
    ProviderError(format!("{what}: {error:?}"))
}

impl Library {
    pub(super) fn new() -> Self {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("a runtime");
        Self {
            runtime,
            store: None,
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
                drop(store.daemon);
            });
        }
    }
}

/// What hides a memory from every binding, for the sibling module's generated sequences.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Hidden {
    /// A rejection of the memory's head.
    Rejected,
    /// A correction into a successor of the class `secret`.
    Secret,
}

impl Library {
    /// Hides the memory stored under `key` at `revision`, its latest, from every binding. The gateway offers no
    /// such write, so the commit goes through a plugin's route at the workspace's root, as the fixture tests of
    /// Find and Read send theirs. A successor keeps its predecessor's source kind, and the fixture's commit is
    /// an assistant's, so a memory another writer wrote is rejected whatever `how` asks.
    pub(super) fn hide(
        &mut self,
        key: &str,
        revision: u64,
        how: Hidden,
    ) -> Result<(), ProviderError> {
        let (runtime, store) = self.parts()?;
        let kept = store.kept(key, revision)?;
        let stated = (store.workspaces.get(&kept.workspace)).ok_or_else(|| {
            ProviderError("a memory of a workspace no statement named".to_owned())
        })?;
        let root = match &stated.directory {
            Some(directory) if stated.existing_project => {
                std::fs::canonicalize(directory).map_err(|error| failed("a project root", error))?
            }
            _ => portable_gateway::unmapped_root(&kept.workspace),
        };
        let head = &kept.head.object_id;
        let operation = if how == Hidden::Secret && kept.source_kind == "assistant" {
            let successor = format!("{head}-secret");
            serde_json::json!({"op": "supersede_decision", "replaced_object_id": head, "spec": {
                "decision_id": format!("dec-{successor}"),
                "object_id": successor,
                "domain_id": "memory",
                "decision_kind": kept.category,
                "payload": {"summary": "hidden by its class", "rationale": ""},
                "source_id": kept.lineage,
                "source_revision": kept.head.revision + 1,
                "sensitivity": "secret",
            }})
        } else {
            serde_json::json!({"op": "disposition", "object_id": head, "event": "explicit_reject"})
        };
        let commit_key = format!("hide-{head}");
        runtime.block_on(store.daemon.commit(&root, &commit_key, vec![operation]));
        Ok(())
    }
}

impl Store {
    /// The root the gateway binds for `workspace`: the project's where a statement maps it, else the unmapped one.
    fn root_of(&self, workspace: &str) -> Result<std::path::PathBuf, ProviderError> {
        let stated = (self.workspaces.get(workspace)).ok_or_else(|| {
            ProviderError("a memory of a workspace no statement named".to_owned())
        })?;
        match &stated.directory {
            Some(directory) if stated.existing_project => {
                std::fs::canonicalize(directory).map_err(|error| failed("a project root", error))
            }
            _ => Ok(portable_gateway::unmapped_root(workspace)),
        }
    }
}

impl Library {
    /// Merges the memories stored under two pairs, each its memory's latest, into one survivor with the text
    /// given: one commit of a plugin's route with two supersessions that name one successor, as the Read
    /// ticket's fixture test writes a merge. The kernel asks a successor to keep its predecessors' source kind
    /// and lineage, and the fixture's commit is an assistant's, so both memories are an assistant's, of one
    /// workspace and one lineage. Returns the survivor's pair; its key is its own object id.
    pub(super) fn merge(
        &mut self,
        first: (&str, u64),
        second: (&str, u64),
        summary: &str,
        rationale: &str,
    ) -> Result<Stored, ProviderError> {
        let (runtime, store) = self.parts()?;
        let (one, other) = (
            store.kept(first.0, first.1)?,
            store.kept(second.0, second.1)?,
        );
        let alike = one.workspace == other.workspace
            && one.lineage == other.lineage
            && one.source_kind == "assistant"
            && other.source_kind == "assistant";
        if !alike {
            return Err(ProviderError(
                "the two memories cannot take one successor".to_owned(),
            ));
        }
        let root = store.root_of(&one.workspace)?;
        let revision = one.head.revision.max(other.head.revision) + 1;
        let survivor = format!("{}-merged", one.head.object_id);
        let spec = serde_json::json!({
            "decision_id": format!("dec-{survivor}"),
            "object_id": survivor,
            "domain_id": "memory",
            "decision_kind": one.category,
            "payload": {"summary": summary, "rationale": rationale},
            "source_id": one.lineage,
            "source_revision": revision,
        });
        let operations: Vec<serde_json::Value> = [one, other]
            .iter()
            .map(|kept| {
                serde_json::json!({"op": "supersede_decision",
                    "replaced_object_id": kept.head.object_id, "spec": spec})
            })
            .collect();
        let kept = Kept {
            workspace: one.workspace.clone(),
            head: Written {
                object_id: survivor.clone(),
                revision,
            },
            category: one.category.clone(),
            source_kind: one.source_kind.clone(),
            lineage: one.lineage.clone(),
        };
        let commit_key = format!("merge-{survivor}");
        runtime.block_on(store.daemon.commit(&root, &commit_key, operations));
        store.memories.insert(survivor.clone(), kept);
        Ok(Stored {
            key: survivor,
            revision,
        })
    }

    /// Ends the store's daemon, by SIGKILL where `crash` holds and by its own shutdown otherwise, and starts
    /// another over the same stores. Every gateway of the store ends with its daemon, as a gateway of release 1
    /// ends once it finds its daemon lost.
    pub(super) fn restart(&mut self, crash: bool) -> Result<(), ProviderError> {
        let Some(store) = self.store.take() else {
            return Err(ProviderError("no store is open".to_owned()));
        };
        let Store {
            daemon,
            state,
            _root,
            gateways,
            workspaces,
            memories,
            scan_bound,
            puts,
            bound: _,
            killed,
        } = store;
        let stores = state.path().to_path_buf();
        let daemon = self.runtime.block_on(async move {
            for (_, gateway) in gateways {
                gateway.close().await;
            }
            let Daemon {
                mut fixture,
                client,
                scratch: _,
            } = daemon;
            let _ = client.close().await;
            if crash || killed {
                if !killed {
                    fixture.kill();
                }
                drop(fixture);
            } else {
                fixture.shutdown();
            }
            Daemon::start_at(stores).await
        });
        self.store = Some(Store {
            daemon,
            state,
            _root,
            gateways: HashMap::new(),
            workspaces,
            memories,
            scan_bound,
            puts,
            bound: HashSet::new(),
            killed: false,
        });
        Ok(())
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
    fn gateway(&mut self, name: &str) -> &mut Gateway {
        let config = self.daemon.config();
        let scan_bound = self.scan_bound;
        self.gateways.entry(name.to_owned()).or_insert_with(|| {
            let gateway = Gateway::new(config);
            match scan_bound {
                Some(rows) => gateway.with_scan_bound(rows as usize),
                None => gateway,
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
        let state = tempfile::tempdir().map_err(|error| failed("a state root", error))?;
        let daemon = (self.runtime).block_on(Daemon::start_at(state.path().to_path_buf()));
        let root = tempfile::tempdir().map_err(|error| failed("a root", error))?;
        let path = root.path().to_str().expect("a UTF-8 root").to_owned();
        self.store = Some(Store {
            daemon,
            state,
            _root: root,
            gateways: HashMap::new(),
            workspaces: HashMap::new(),
            memories: HashMap::new(),
            scan_bound,
            puts: 0,
            bound: HashSet::new(),
            killed: false,
        });
        Ok(Opened { root: path })
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        let (runtime, store) = self.parts()?;
        let config = store.daemon.config();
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
        }
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        match state {
            StoreState::Unavailable => {
                let store = self.parts()?.1;
                if !store.killed {
                    store.daemon.fixture.kill();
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
        if !store.killed {
            let held = 1 + store.bound.len() as u64;
            runtime.block_on(store.daemon.await_live_connections(held));
        }
        let answer = runtime.block_on(store.gateway(gateway).bind(&request));
        if matches!(answer.body, BindBody::Bound { .. }) {
            store.bound.insert(gateway.to_owned());
        }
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
        store.bound.remove(gateway);
        if let Some(gateway) = store.gateways.remove(gateway) {
            runtime.block_on(gateway.close());
        }
        Ok(())
    }
}

/// CF1: every case file of the conformance crate runs through the library. Every case passes but the `stale`
/// cases, which need the derived source the library does not list and are reported as not served, and the run
/// passes.
#[test]
fn every_case_file_runs_through_the_library() {
    let stale = Needed {
        source: "derived".to_owned(),
        operation: Operation::Find,
    };
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let unserved: HashSet<String> = (cases.iter())
        .filter(|case| case.capability.as_ref() == Some(&stale))
        .map(|case| case.name.clone())
        .collect();
    assert!(!unserved.is_empty(), "a case needs the derived source");
    let stale_files = ["find-stale", "find-stale-corrected", "find-stale-retired"];
    let stale_names: HashSet<String> = (stale_files.iter())
        .map(|file| {
            let path = fixtures_dir().join(format!("{file}.json"));
            let text = std::fs::read_to_string(path).expect("a stale case file");
            let case: serde_json::Value = serde_json::from_str(&text).expect("a case");
            case["name"].as_str().expect("a case name").to_owned()
        })
        .collect();
    assert_eq!(
        unserved, stale_names,
        "the stale cases need the derived source"
    );
    let mut library = Library::new();
    let report = run(&mut library, &cases, "gateway-library");
    let loaded: Vec<&str> = cases.iter().map(|case| case.name.as_str()).collect();
    let ran: Vec<&str> = (report.cases.iter())
        .map(|case| case.name.as_str())
        .collect();
    assert_eq!(ran, loaded, "each loaded case runs once, in order");
    let mismatched: Vec<String> = (report.cases.iter())
        .filter_map(|case| {
            let expected = if unserved.contains(&case.name) {
                CaseResult::NotServed {
                    capability: stale.clone(),
                }
            } else {
                CaseResult::Pass
            };
            (case.result != expected).then(|| format!("{}: {:?}", case.name, case.result))
        })
        .collect();
    assert!(mismatched.is_empty(), "{mismatched:#?}");
    let not_served: Vec<NotServed> = (cases.iter())
        .filter(|case| unserved.contains(&case.name))
        .map(|case| NotServed {
            case: case.name.clone(),
            capability: stale.clone(),
        })
        .collect();
    assert_eq!(report.not_served, not_served);
    assert!(report.listed_but_not_served.is_empty());
    assert!(report.passed);
}

#[test]
fn a_store_stated_unavailable_twice_stays_unavailable() {
    let mut library = Library::new();
    library.open(None).expect("a store opens");
    library
        .set_store(&StoreState::Unavailable)
        .expect("the first statement");
    library
        .set_store(&StoreState::Unavailable)
        .expect("the second statement");
}
