//! The conformance case files through the gateway library, in process, over the fixture daemon: a provider of
//! the conformance crate's interface whose Bind, `reach`, `end`, `write`, `capture`, Find and Read are the library's own, which seeds through the
//! library's seeding function and opens a fresh daemon for each case. Its Bind lists what the library lists, so of the
//! release's files the `stale` cases, the cautions file and the three files that hide a memory alone go unserved, and of
//! version 2's those that `version_2.rs` lists. The lane of draws (`draws.rs`) and the
//! race (`race.rs`) drive the same provider: they state a caution, end the daemon and start another on its state,
//! call from a second set of gateways beside the writes, and end a call's budget at a reading of the gateways' clock.

use std::collections::{HashMap, HashSet};
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use portable_conformance::{
    CAUTIONED_SOURCE, CaseResult, Caution, Lacked, Memory, Needed, NotServed, Opened, Provider,
    ProviderError, Quotation, Sent, SentCapture, Statement, StoreState, Stored, extraction,
    fixtures_dir, load_cases, make_directory, run,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, CONTRACT_VERSION, CaptureAnswer, CaptureBody,
    CaptureOutcome, DEADLINE_MS, EndAnswer, EndBody, EndRequest, FindAnswer, FindBody, FindRequest,
    LeasedWork, Malformed, MemoryContent, Operation, Part, ReachAnswer, ReachBody, ReachRequest,
    ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Refusal, Request, WriteAnswer, WriteBody,
    WriteRequest, decode_request,
};
use portable_gateway::{
    Gateway, GatewayConfig, MemoryAct, MemoryOrder, Received, RecordErase, SeedError, SeedMemory,
    SeedStanding, SeedStatement, Written, seed_as, unmapped_root,
};
use serde_json::{Value, json};

use super::label::disposition;
use super::process::Halted;
use super::sequences::{Rng, sent};
use super::support::direct_host::FixtureProcess;
use super::version_2::{
    makes_a_repository_entry_but_where_none_is_stated, passes_at_version_3,
    passes_but_for_the_operations_it_does_not_list,
};
use super::writes::writes;
use super::{Daemon, bind_request, commit_answer, open_stores, route_on};

/// The principal and host session of a seeded statement that names no author; one that names its author binds as it. Every
/// principal of a workspace reads what a statement with no author writes.
const SEEDER: (&str, &str) = ("conformance-seeder", "conformance-seed");

/// Who orders each erase and each delete.
const OPERATOR: &str = "conformance-operator";

/// The principal a statement binds as, which writes it.
fn writer(author: Option<&String>) -> &str {
    author.map_or(SEEDER.0, String::as_str)
}

/// The host revision the run of the case files passes in, which its report names.
const HOST_REVISION: &str = "gateway-library-conformance-test";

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
    author: Option<String>,
    standing: SeedStanding,
}

/// One case's store: a fixture daemon of its own with the gateway configuration that reaches it, the directories
/// the daemon's state and its case directories stand in, and its gateways. The store holds no client of its own:
/// the daemon admits sixteen connections, and a case binds up to four gateways at once and seeds beside them.
struct Store {
    /// The daemon with its directories, or `None` where another store holds them ([`Library::beside`]).
    daemon: Option<Held>,
    config: GatewayConfig,
    gateways: HashMap<String, Gateway>,
    workspaces: HashMap<String, Workspace>,
    memories: HashMap<String, Kept>,
    scan_bound: Option<u32>,
    puts: usize,
    cautions: usize,
    killed: bool,
    /// The daemon while a store state holds it paused; its drop lets the daemon go.
    halted: Option<Halted>,
    clock: Clock,
    offered: Vec<Part>,
}

/// The clock of a store's gateways: the host's, but during a call whose budget the library ends
/// ([`Library::short_calls_end`]). Through such a call it stands at the instant the call was received, and from a set
/// reading on it stands a day behind that instant, past every deadline.
#[derive(Clone, Default)]
struct Clock(Arc<Mutex<Option<(Instant, usize)>>>);

impl Clock {
    fn now(&self) -> Instant {
        match self.0.lock().expect("the clock").as_mut() {
            None => Instant::now(),
            Some((received, readings)) => {
                *readings = readings.saturating_sub(1);
                let passed = if *readings == 0 { 86_400 } else { 0 };
                *received + Duration::from_secs(passed)
            }
        }
    }

    /// Stands at the present instant, which a call is received at, until its reading of the number `ends`.
    fn stand(&self, ends: usize) -> Instant {
        let received = Instant::now();
        *self.0.lock().expect("the clock") = Some((received, ends));
        received
    }

    /// Is the host's clock again.
    fn run(&self) {
        *self.0.lock().expect("the clock") = None;
    }
}

/// The readings among which [`Library::short_calls_end`] draws the one that ends a call's budget, from the first:
/// some more than a Find or a Read of the lane's stores makes, so that a draw also leaves a call its whole budget.
const READINGS: usize = 24;

/// A store's daemon with the directories it stands in, which it is dropped ahead of.
struct Held {
    fixture: FixtureProcess,
    scratch: tempfile::TempDir,
    state: tempfile::TempDir,
    /// The root of the case's directories.
    _root: tempfile::TempDir,
}

impl Held {
    /// Ends the daemon, which has not ended by itself: a crash ahead of an outage that a case states is none.
    fn kill(&mut self) {
        let ended = self.fixture.kill();
        assert_eq!(ended.signal(), Some(9), "the daemon ended by itself");
    }
}

/// The provider over the gateway library.
pub(super) struct Library {
    runtime: tokio::runtime::Runtime,
    store: Option<Store>,
    /// Whether each Find with a deadline below the longest is received with its budget spent.
    pub(super) short_finds_spent: bool,
    /// Where it draws: each Find and each Read with a deadline below the longest is received on a clock that stands
    /// still and passes the deadline at a reading drawn from the first [`READINGS`], and is sent with the longest
    /// deadline, under which no call to the daemon times out. The call's budget then ends at a place where the
    /// gateway reads its clock, and at none that a timer chooses.
    pub(super) short_calls_end: Option<Rng>,
}

fn failed(what: &str, error: impl std::fmt::Debug) -> ProviderError {
    ProviderError(format!("{what}: {error:?}"))
}

/// The answer of `attempt`, made again for up to ten seconds while it is one `again` names.
async fn repeated<T>(mut attempt: impl AsyncFnMut() -> T, again: impl Fn(&T) -> bool) -> T {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let answer = attempt().await;
        if !again(&answer) || Instant::now() >= deadline {
            return answer;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// `seed`, sent again while the daemon still ends the connection of the call before it: the daemon counts a closed
/// connection for some milliseconds behind its close, so a seed sent right after another's end can find no
/// connection. The route tries such a connect again inside its window and answers `daemon_busy` once the window has
/// passed, and `daemon_unreachable` where another failure of the connect or a route the daemon did not open answers,
/// nothing sent in either case; both
/// are sent again here. The tests' own seeding helper, which sends once, checks the store's tip around a
/// refused attempt through a client of its own; this form holds no connection, since a case binds up to four
/// gateways at once, the seed takes one more, and the daemon admits sixteen connections.
async fn admitted(
    config: &GatewayConfig,
    request: &BindRequest,
    statement: &SeedStatement<'_>,
    standing: SeedStanding,
) -> Result<Written, SeedError> {
    let sent = async || seed_as(config, request, statement, standing).await;
    repeated(sent, |answer| {
        let busy = [Refusal::DaemonUnreachable, Refusal::DaemonBusy];
        matches!(answer, Err(SeedError::Refused(refusal)) if busy.contains(refusal))
    })
    .await
}

/// A client on the daemon at `connection_file`, whose connect is made again as [`admitted`] sends a seed again.
async fn connected(connection_file: &Path) -> Result<host_runtime::Client, ProviderError> {
    let connect = async || host_runtime::Client::connect(connection_file).await;
    let answer = repeated(connect, Result::is_err).await;
    answer.map_err(|error| failed("a plugin's connection", error))
}

/// An operator's `act`, sent again for up to ten seconds while it is `pending` for a cause that a repeat can clear, or
/// refused at a connect as [`admitted`] says of a seed. Every other answer but `done` is the error.
async fn whole(
    act: impl AsyncFnMut() -> Result<Value, String>,
) -> Result<Option<Stored>, ProviderError> {
    let again = |answer: &Result<Value, String>| match answer {
        Ok(answer) => answer["state"] == "pending" && answer["cause"] != "search_projection",
        Err(line) => ["daemon_busy", "daemon_unreachable"]
            .iter()
            .any(|word| line.contains(word)),
    };
    match repeated(act, again).await {
        Ok(answer) if answer["state"] == "done" => Ok(None),
        answer => Err(failed("an operator's act", answer)),
    }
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
            short_finds_spent: false,
            short_calls_end: None,
        }
    }

    /// The reading of the clock that ends the budget of a call with `deadline_ms`, where the library ends it.
    fn ending(&mut self, deadline_ms: u32) -> Option<usize> {
        let draws = self.short_calls_end.as_mut();
        let draws = draws.filter(|_| deadline_ms < DEADLINE_MS.1)?;
        Some(1 + draws.below(READINGS))
    }

    /// The runtime and the open store, apart, so a call can block on the runtime while it holds the store.
    fn parts(&mut self) -> Result<(&tokio::runtime::Runtime, &mut Store), ProviderError> {
        let store = self
            .store
            .as_mut()
            .ok_or_else(|| ProviderError("no store is open".to_owned()))?;
        Ok((&self.runtime, store))
    }

    /// Ends the open store's gateways and its daemon, inside the runtime their clients run on. A daemon that a case left
    /// paused is let go first, so that no close waits on it.
    fn end_store(&mut self) {
        if let Some(mut store) = self.store.take() {
            drop(store.halted.take());
            self.runtime.block_on(async move {
                for (_, gateway) in store.gateways {
                    gateway.close().await;
                }
                drop(store.daemon);
            });
        }
    }

    /// The runtime and the open store, whose daemon no statement made unavailable.
    fn standing(&mut self) -> (&tokio::runtime::Runtime, &mut Store) {
        let (runtime, store) = self.parts().expect("a store is open");
        assert!(!store.killed, "the store was stated unavailable");
        (runtime, store)
    }

    /// The process id of the open store's daemon.
    pub(super) fn daemon_pid(&mut self) -> u32 {
        let held = self.standing().1.daemon.as_ref();
        held.expect("the store's daemon").fixture.pid()
    }

    /// Starts another daemon on the state that the open store's daemon left. It kills that daemon first, unless a statement
    /// that made the store unavailable did. Each gateway stands across it.
    pub(super) fn restart(&mut self) {
        let (runtime, store) = self.parts().expect("a store is open");
        let held = store.daemon.as_mut().expect("the store's daemon");
        if !std::mem::take(&mut store.killed) {
            held.kill();
        }
        runtime.block_on(async {
            let config_home = held.scratch.path().join("config-home");
            held.fixture = open_stores(held.state.path(), &config_home).await.0;
        });
    }

    /// A second set of gateways on the open store, on a runtime of its own, so that its calls run beside a write of
    /// this one. This library's daemon serves both, and this one alone seeds and ends it.
    pub(super) fn beside(&mut self) -> Self {
        let store = self.standing().1;
        let mut second = Self::new();
        second.store = Some(Store::new(None, store.config.clone(), store.scan_bound));
        second
    }
}

impl Drop for Library {
    fn drop(&mut self) {
        self.end_store();
    }
}

impl Store {
    fn new(daemon: Option<Held>, config: GatewayConfig, scan_bound: Option<u32>) -> Self {
        Self {
            daemon,
            config,
            gateways: HashMap::new(),
            workspaces: HashMap::new(),
            memories: HashMap::new(),
            scan_bound,
            puts: 0,
            cautions: 0,
            killed: false,
            halted: None,
            clock: Clock::default(),
            offered: Vec::new(),
        }
    }

    /// The project root a workspace's memory stands under, which a plugin's route names.
    fn project_root(&self, workspace: &str) -> Result<PathBuf, ProviderError> {
        let request = self.seeder(workspace, None)?;
        match request.directory.filter(|_| request.existing_project) {
            Some(directory) => std::fs::canonicalize(directory)
                .map_err(|error| failed("a project directory", error)),
            None => Ok(unmapped_root(workspace)),
        }
    }

    /// The Bind request the seeding function derives the workspace's root and session from.
    fn seeder(
        &self,
        workspace: &str,
        author: Option<&String>,
    ) -> Result<BindRequest, ProviderError> {
        let stated = self.workspaces.get(workspace).ok_or_else(|| {
            ProviderError("a memory of a workspace no statement named".to_owned())
        })?;
        Ok(BindRequest {
            host_session: SEEDER.1.to_owned(),
            directory: stated.directory.clone(),
            existing_project: stated.existing_project,
            ..bind_request("seed", &[1], workspace, writer(author))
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
        let config = self.config.clone();
        let scan_bound = self.scan_bound;
        let clock = self.clock.clone();
        self.gateways.entry(name.to_owned()).or_insert_with(|| {
            let gateway = Gateway::new(config).with_clock(move || clock.now());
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
        let held = Held {
            fixture,
            scratch,
            state,
            _root: root,
        };
        self.store = Some(Store::new(Some(held), config, scan_bound));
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
                has_repository,
            } => {
                if let Some(directory) = directory.as_deref().filter(|_| *resolves) {
                    make_directory(directory, *has_repository)?;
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
                    writer: writer(memory.author.as_ref()),
                };
                let standing = match (&memory.author, memory.own) {
                    (None, true) => {
                        return Err(ProviderError("an own memory names no author".into()));
                    }
                    (Some(_), true) => SeedStanding::Own,
                    (Some(_), false) => SeedStanding::Authored,
                    (None, false) => SeedStanding::Unnamed,
                };
                let request = store.seeder(workspace, memory.author.as_ref())?;
                let head = runtime
                    .block_on(admitted(&config, &request, &put, standing))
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
                    author: memory.author.clone(),
                    standing,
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
                    writer: writer(kept.author.as_ref()),
                };
                let request = store.seeder(&kept.workspace, kept.author.as_ref())?;
                let head = runtime
                    .block_on(admitted(&config, &request, &correct, kept.standing))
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
                    writer: writer(kept.author.as_ref()),
                };
                let request = store.seeder(&kept.workspace, kept.author.as_ref())?;
                runtime
                    .block_on(admitted(&config, &request, &retire, kept.standing))
                    .map_err(|error| failed("a retirement", error))?;
                Ok(None)
            }
            Statement::Erase { key, revision } => {
                let kept = store.kept(key, *revision)?;
                let stated = &store.workspaces[&kept.workspace];
                let erase = RecordErase {
                    workspace: kept.workspace.clone(),
                    directory: (stated.directory.clone()).filter(|_| stated.existing_project),
                    key: key.clone(),
                    operator: OPERATOR.to_owned(),
                    principal: None,
                };
                runtime.block_on(whole(async || erase.send(&config).await))
            }
            Statement::Delete { workspace } => {
                let stated = store.workspaces.get(workspace);
                if stated.is_none_or(|stated| stated.existing_project) {
                    let refused = "a delete of no stated workspace, or of an existing project";
                    return Err(ProviderError(refused.to_owned()));
                }
                let delete = MemoryOrder {
                    act: MemoryAct::Delete,
                    workspace: workspace.clone(),
                    directory: None,
                    operator: OPERATOR.to_owned(),
                };
                // A delete's line is the member `erase` as the daemon sent it, which is what an erase returns.
                runtime.block_on(whole(async || {
                    let (erase, _) = delete.send(&config).await?;
                    Ok(serde_json::to_value(erase).expect("a delete's line is JSON"))
                }))
            }
            // The seeding function states no caution, so this goes as a disposition operation of `kernel.commit` through
            // a plugin's route at the workspace's root. The library's Bind lists no Find on the cautioned source, so the
            // suite sends neither this statement nor a hide; the lane of draws sends this one, each under a key of its own.
            Statement::Caution {
                key,
                revision,
                caution,
            } => {
                if store.killed {
                    return Err(ProviderError("the store is unavailable".to_owned()));
                }
                store.cautions += 1;
                let sent_as = format!("caution-{}", store.cautions);
                let kept = store.kept(key, *revision)?;
                let root = store.project_root(&kept.workspace)?;
                let head = &kept.head.object_id;
                let (event, word) = match caution {
                    Caution::Outdated => ("mark_stale", "stale"),
                    Caution::Disputed => ("mark_disputed", "disputed"),
                };
                let session = "plugin-session";
                runtime.block_on(async {
                    let client = connected(config.connection_file()).await?;
                    let route = route_on(&client, &root, ["opencode", session], None).await;
                    let marks = vec![disposition(head, event)];
                    let answer =
                        commit_answer(&client, route, &root, session, &sent_as, marks).await;
                    // An available answer also holds a mark the daemon denied, and none where it took none.
                    let mark = &answer["dispositions"][0];
                    if answer["state"]["kind"] != "available"
                        || mark["disposition"] != word
                        || mark["denied"] != false
                    {
                        return Err(failed("a caution", answer));
                    }
                    Ok(None)
                })
            }
            Statement::Hide { .. } => Err(ProviderError("the library serves no hide".to_owned())),
        }
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        match state {
            StoreState::Unavailable => {
                let store = self.parts()?.1;
                let Some(held) = &mut store.daemon else {
                    return Err(ProviderError("another store holds the daemon".to_owned()));
                };
                if !store.killed {
                    store.killed = true;
                    held.kill();
                }
                Ok(())
            }
            StoreState::Restarted => {
                self.restart();
                Ok(())
            }
            StoreState::Behind { .. } => Err(ProviderError(
                "the library serves no derived state".to_owned(),
            )),
            StoreState::Paused | StoreState::Resumed => {
                let halted =
                    matches!(state, StoreState::Paused).then(|| Halted::stopped(self.daemon_pid()));
                self.parts()?.1.halted = halted;
                Ok(())
            }
        }
    }

    /// Another daemon in the place of the first, which held the leases.
    fn lapse(&mut self, _work_id: &str) -> Result<(), ProviderError> {
        self.restart();
        Ok(())
    }

    fn work_wait(&self) -> Duration {
        Duration::from_secs(10)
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
        let killed = store.killed;
        let sent = async || store.gateway(gateway).bind(&request).await;
        let again = |answer: &BindAnswer| {
            let busy = [Refusal::DaemonUnreachable, Refusal::DaemonBusy];
            !killed
                && matches!(&answer.body, BindBody::Refused { refusal, .. } if busy.contains(refusal))
        };
        Ok(runtime.block_on(repeated(sent, again)))
    }

    fn reach(
        &mut self,
        gateway: &str,
        request: &Sent<ReachRequest>,
    ) -> Result<ReachAnswer, ProviderError> {
        let request = match decode_request(&request.line()) {
            Ok(Request::Reach(request)) => request,
            Ok(_) => {
                return Err(ProviderError(
                    "a `reach` line decoded as another operation".to_owned(),
                ));
            }
            Err(Malformed { request_id }) => {
                let body = ReachBody::Refused {
                    refusal: Refusal::MalformedRequest,
                };
                return Ok(ReachAnswer { request_id, body });
            }
        };
        let (runtime, store) = self.parts()?;
        Ok(runtime.block_on(store.gateway(gateway).reach(&request)))
    }

    fn end(
        &mut self,
        gateway: &str,
        request: &Sent<EndRequest>,
    ) -> Result<EndAnswer, ProviderError> {
        let request = match decode_request(&request.line()) {
            Ok(Request::End(request)) => request,
            Ok(_) => {
                return Err(ProviderError(
                    "an `end` line decoded as another operation".to_owned(),
                ));
            }
            Err(Malformed { request_id }) => {
                let refusal = Refusal::MalformedRequest;
                let body = EndBody::Refused { refusal };
                return Ok(EndAnswer { request_id, body });
            }
        };
        let (runtime, store) = self.parts()?;
        let gateway = store.gateway(gateway);
        if gateway.lost() {
            return Err(ProviderError("the gateway takes no further line".into()));
        }
        let answer = gateway.end(&request);
        runtime.block_on(gateway.close_ended());
        Ok(answer)
    }

    fn write(
        &mut self,
        gateway: &str,
        request: &Sent<WriteRequest>,
    ) -> Result<WriteAnswer, ProviderError> {
        let line = request.line();
        let received = Instant::now();
        let request = match decode_request(&line) {
            Ok(Request::Write(request)) => request,
            Ok(_) => {
                return Err(ProviderError(
                    "a `write` line decoded as another operation".to_owned(),
                ));
            }
            Err(Malformed { request_id }) => {
                let refusal = Refusal::MalformedRequest;
                let body = WriteBody::Refused { refusal };
                return Ok(WriteAnswer { request_id, body });
            }
        };
        let (runtime, store) = self.parts()?;
        let gateway = store.gateway(gateway);
        if gateway.lost() {
            return Err(ProviderError("the gateway takes no further line".into()));
        }
        Ok(runtime.block_on(gateway.write(&request, received)))
    }

    fn capture(
        &mut self,
        gateway: &str,
        request: &SentCapture,
    ) -> Result<CaptureAnswer, ProviderError> {
        let offered = request.parts();
        let line = request.line();
        let received = Received::now();
        let request = match decode_request(&line) {
            Ok(Request::Capture(request)) => request,
            Ok(_) => {
                return Err(ProviderError(
                    "a `capture` line decoded as another operation".to_owned(),
                ));
            }
            Err(Malformed { request_id }) => {
                let refusal = Refusal::MalformedRequest;
                let body = CaptureBody::Refused { refusal };
                return Ok(CaptureAnswer { request_id, body });
            }
        };
        let (runtime, store) = self.parts()?;
        let gateway = store.gateway(gateway);
        if gateway.lost() {
            return Err(ProviderError("the gateway takes no further line".into()));
        }
        let answer = runtime.block_on(gateway.capture(&request, received));
        // As `BuildProvider` keeps them.
        use CaptureOutcome::{Accepted, Unavailable};
        if let CaptureBody::Answered(Accepted | Unavailable) = answer.body {
            store.offered.extend(offered);
        }
        Ok(answer)
    }

    fn infer(&mut self, work: &LeasedWork, answer: &[Quotation]) -> Result<String, ProviderError> {
        let (_, store) = self.parts()?;
        extraction(work, &store.offered, answer)
    }

    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let line = request.line();
        let mut received = Received::now();
        let mut request = match decode_request(&line) {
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
        if self.short_finds_spent && request.deadline_ms < DEADLINE_MS.1 {
            received.at -= Duration::from_millis(request.deadline_ms.into());
        }
        let ends = self.ending(request.deadline_ms);
        let (runtime, store) = self.parts()?;
        let clock = store.clock.clone();
        if let Some(reading) = ends {
            received.at = clock.stand(reading);
            request.deadline_ms = DEADLINE_MS.1;
        }
        let gateway = store.gateway(gateway);
        let answer = runtime.block_on(gateway.find(&request, received));
        clock.run();
        Ok(answer)
    }

    fn read(
        &mut self,
        gateway: &str,
        request: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let line = request.line();
        let mut received = Instant::now();
        let mut request = match decode_request(&line) {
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
                let since = None;
                return Ok(ReadAnswer {
                    request_id,
                    body,
                    since,
                });
            }
        };
        let ends = self.ending(request.deadline_ms);
        let (runtime, store) = self.parts()?;
        let clock = store.clock.clone();
        if let Some(reading) = ends {
            received = clock.stand(reading);
            request.deadline_ms = DEADLINE_MS.1;
        }
        let gateway = store.gateway(gateway);
        let answer = runtime.block_on(gateway.read(&request, received));
        clock.run();
        Ok(answer)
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
/// cases, which need the derived source the library does not list, and the cautions file and the three files that hide a
/// memory, which need Find on the cautioned source it does not list; they are reported as not served, and the run
/// passes.
#[test]
fn every_case_file_runs_through_the_library() {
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
        "shared-case-2-delayed-search",
    ]);
    assert_eq!(
        unserved, stale_names,
        "the stale cases need the derived source"
    );
    let marked = named(&[
        "label-cautioned",
        "hide",
        "host-records-beside-hidden",
        "shared-case-3-fresh-run-behind-a-hide",
    ]);
    let lacking = |name: &String| {
        (unserved.contains(name).then(|| stale.clone()))
            .or_else(|| marked.contains(name).then(|| cautioned.clone()))
    };
    let mut library = Library::new();
    let report = run(&mut library, &cases, HOST_REVISION);
    assert_eq!(report.contract_version, CONTRACT_VERSION);
    assert_eq!(report.host_revision, HOST_REVISION);
    let loaded: Vec<&str> = cases.iter().map(|case| case.name.as_str()).collect();
    let ran: Vec<&str> = (report.cases.iter())
        .map(|case| case.name.as_str())
        .collect();
    assert_eq!(ran, loaded, "each loaded case runs once, in order");
    let mismatched: Vec<String> = (report.cases.iter())
        .filter_map(|case| {
            let expected = match lacking(&case.name) {
                Some(capability) => CaseResult::NotServed {
                    capability: Lacked::Capability(capability),
                },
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
            Some(NotServed {
                case,
                capability: Lacked::Capability(capability),
            })
        })
        .collect();
    assert_eq!(report.not_served, not_served);
    assert!(report.listed_but_not_served.is_empty());
    assert!(report.passed);
}

/// Version 2's cases pass through the library, but for those that need a word this build lists for no binding, each of which
/// is reported as not served with the word that the case names.
#[test]
fn every_case_of_version_2_that_the_library_serves_passes_through_it() {
    passes_but_for_the_operations_it_does_not_list(&mut Library::new(), "gateway-library");
}

/// Version 3 is version 2 with the references beside it, through the library too.
#[test]
fn the_cases_of_versions_2_and_3_pass_through_the_library_at_version_3() {
    passes_at_version_3(&mut Library::new(), "gateway-library");
}

#[test]
fn the_library_makes_a_repository_entry_but_where_none_is_stated() {
    makes_a_repository_entry_but_where_none_is_stated(&mut Library::new());
}

/// One Find answers each of three people what her host granted of the six scopes, through the library.
#[test]
fn one_find_over_the_six_scopes_passes_through_the_library() {
    super::six_scopes::passes_one_find_over_the_six_scopes(&mut Library::new(), HOST_REVISION);
}

/// A case's restart of the store starts another daemon in place of the first. Rejects a provider that takes the step and
/// leaves its daemon in place, which passes every case file but the two of a return from an outage.
#[test]
fn a_restart_of_the_store_starts_another_daemon() {
    let mut library = Library::new();
    library.open(None).expect("a store opens");
    let ended = library.daemon_pid();
    (library.set_store(&StoreState::Restarted)).expect("the store comes back");
    assert_ne!(library.daemon_pid(), ended);
}

/// States `state` at a daemon that ended by itself, by another signal than the provider's, and is seen ended ahead of the
/// statement.
fn states_at_a_daemon_that_ended(state: &StoreState) {
    let mut library = Library::new();
    library.open(None).expect("a store opens");
    let pid = library.daemon_pid();
    let held = library.standing().1.daemon.as_mut();
    held.expect("the store's daemon").fixture.signal_term();
    let ended = || {
        let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).expect("it is not reaped");
        (stat.rsplit_once(')')).is_some_and(|(_, state)| state.starts_with(" Z"))
    };
    let deadline = Instant::now() + Duration::from_secs(30);
    while !ended() {
        assert!(Instant::now() < deadline, "the daemon runs on");
        std::thread::sleep(Duration::from_millis(5));
    }
    let _ = library.set_store(state);
}

/// A daemon that ended by itself ahead of an outage that a case states fails the statement. Rejects a provider that takes
/// the crash for the outage.
#[test]
#[should_panic(expected = "the daemon ended by itself")]
fn a_daemon_that_ended_ahead_of_a_stated_outage_fails_it() {
    states_at_a_daemon_that_ended(&StoreState::Unavailable);
}

/// Ahead of a pause it fails the statement at once: the wait for the stop reads that the daemon has ended. Rejects a
/// provider that waits on for a stop that never comes.
#[test]
#[should_panic(expected = "the process stands stopped")]
fn a_daemon_that_ended_ahead_of_a_stated_pause_fails_it() {
    states_at_a_daemon_that_ended(&StoreState::Paused);
}

/// Rejects a repeat at a refusal that no repeat clears, at `search_projection` or at an answer with no state, and one that
/// takes the first `pending` for the end.
#[tokio::test]
async fn an_operators_act_is_sent_again_at_a_pending_and_at_a_busy_daemon_alone() {
    let pending = |cause: &str| Ok(json!({"state": "pending", "cause": cause, "joined": []}));
    let refused = |word: &str| Err(format!("erase refused with {word}; nothing was written"));
    for (first, sends) in [
        (pending("claim_artifacts"), 2),
        (refused("daemon_busy"), 2),
        (pending("search_projection"), 1),
        (refused("not_found"), 1),
        (Ok(Value::Null), 1),
    ] {
        let mut answers = vec![Ok(json!({"state": "done", "joined": []})), first.clone()];
        let ended = whole(async || answers.pop().expect("an answer")).await;
        assert_eq!(
            (ended.is_ok(), 2 - answers.len()),
            (sends == 2, sends),
            "{first:?}"
        );
    }
}

/// Find and Read answer behind an erase and a delete as behind a retirement, so the commits of the daemon's store tell
/// them apart. Rejects a provider that seeds a retirement in the place of either act. A delete of an existing project and one
/// of a workspace that no statement names are refused.
#[test]
fn the_library_s_erase_and_delete_are_an_operator_s_commits() {
    let mut library = Library::new();
    library.open(None).expect("a store opens");
    let mut acts = Vec::new();
    for workspace in ["erased", "deleted"] {
        let stated = Statement::workspace(workspace);
        library.seed(&stated).expect("a workspace");
        let memory = Memory {
            content: MemoryContent {
                category: "DECISION".to_owned(),
                summary: "a memory that an operator takes".to_owned(),
                rationale: String::new(),
            },
            writer: "assistant".to_owned(),
            lineage: "test".to_owned(),
            author: None,
            own: false,
        };
        let workspace = workspace.to_owned();
        let put = Statement::Put {
            workspace: workspace.clone(),
            memory,
        };
        let Stored { key, revision } = library.seed(&put).expect("a put").expect("a pair");
        acts.push(if workspace == "erased" {
            Statement::Erase { key, revision }
        } else {
            Statement::Delete { workspace }
        });
    }
    for act in &acts {
        library.seed(act).expect("the act is done");
    }
    let mapped = Statement::Workspace {
        workspace: "mapped".to_owned(),
        directory: Some("/made-up/p".to_owned()),
        existing_project: true,
        resolves: false,
        has_repository: true,
    };
    library.seed(&mapped).expect("a workspace");
    for workspace in ["mapped", "unstated"] {
        let workspace = workspace.to_owned();
        let refused = library.seed(&Statement::Delete { workspace });
        assert!(refused.is_err_and(|error| error.0.contains("no stated workspace")));
    }
    let held = library.standing().1.daemon.as_ref();
    let root = held.expect("the store's daemon").fixture.root();
    let store = rusqlite::Connection::open_with_flags(
        root.join("eidnara/context/kernel/kernel.sqlite"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    );
    let store = store.expect("the kernel's store opens");
    let sql = "SELECT cause FROM commit_log WHERE actor = 'operator' ORDER BY commit_seq";
    let mut commits = store.prepare(sql).expect("the commits are read");
    let causes = commits.query_map([], |row| row.get::<_, String>(0));
    let causes: Vec<String> = causes.and_then(Iterator::collect).expect("the causes");
    assert_eq!(
        causes,
        ["workspace_erase_record", "workspace_delete_memory"]
    );
}

/// A store a case states unavailable twice stays unavailable: before the statements a bound gateway reads a stored
/// memory's content, and behind each of them the same Read answers `unavailable` and a fresh Bind is refused with
/// `daemon_unreachable`. An `end` on the gateway that found its daemon lost has no answer.
#[test]
fn a_store_stated_unavailable_twice_stays_unavailable() {
    let mut library = Library::new();
    library.open(None).expect("a store opens");
    let workspace = Statement::workspace("w");
    library.seed(&workspace).expect("a workspace");
    let memory = Memory {
        content: MemoryContent {
            category: "DECISION".to_owned(),
            summary: "stored before the outage".to_owned(),
            rationale: String::new(),
        },
        writer: "assistant".to_owned(),
        lineage: "test".to_owned(),
        author: None,
        own: false,
    };
    let put = Statement::Put {
        workspace: "w".to_owned(),
        memory,
    };
    let stored = (library.seed(&put).expect("a put")).expect("a stored memory");
    let bind = |library: &mut Library, gateway: &str| {
        let mut request = bind_request("b-1", &[2], "w", "p-1");
        request.operations.push("end".to_owned());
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
        (library.read("g", &sent(request)).expect("a Read")).body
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
    let request = EndRequest {
        request_id: "e-1".to_owned(),
        handle: handle.clone(),
        source: None,
    };
    let refused = library.end("g", &sent(request)).expect_err("no answer");
    assert!(refused.0.contains("no further line"), "{refused:?}");
    let [Request::Write(put), ..] = writes(&handle, "memory", "k") else {
        panic!("a `put` decodes as a `write`");
    };
    let refused = library.write("g", &sent(put)).expect_err("no answer");
    assert!(refused.0.contains("no further line"), "{refused:?}");
    let form = json!({"offer": {"parts": [{"id": "a-kite", "by": "user", "text": "delta"}]}});
    let offer = SentCapture {
        request_id: "c-1".to_owned(),
        handle,
        deadline_ms: 1000,
        form: serde_json::from_value(form).expect("a form"),
    };
    let refused = library.capture("g", &offer).expect_err("no answer");
    assert!(refused.0.contains("no further line"), "{refused:?}");
}
