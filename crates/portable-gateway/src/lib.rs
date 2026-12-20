//! The gateway of the portable contract: it connects to a daemon that already runs, answers Bind with a binding
//! of one workspace or with one refusal word, answers Find and Read over the workspace's memory, and seeds test
//! memory through the daemon's commit. [`serve`] frames the three as a process does, one line in and one line out.
//!
//! The gateway is trusted code. It reaches the daemon through the internal client, which holds the daemon's key;
//! no value this crate returns carries that key, and the crate writes no log of its own.
//! [`serve`] sends diagnostics to the caller's writer.
//! It never starts a daemon and sends no start request: it connects to the connection file its caller names, and
//! every route it opens is on the module `context` with harness `cli`, which takes no part in the daemon's
//! background work.
//!
//! Bind, Find, Read and [`seed`] take a request the contract crate's `decode_request` accepted, or one built in
//! code that it would accept; Bind and [`seed`] refuse a request built in code outside those rules with
//! `malformed_request`.
//!
//! The serving path reaches the daemon through the seam [`Daemon`] alone: a route's open at Bind; for Find the
//! pages of `kernel.read`, one `kernel.chain` and the reads of the results' heads; for Read a `kernel.chain` of
//! the key and the read of its head by id, and where a head's read returns a complete page with no row a further
//! `kernel.chain` and the read of a head that moved, then a last `kernel.chain`: at most three lookups and two
//! reads. No path calls
//! the daemon's batch eligibility method, which tells a foreign or hidden id from an unwritten one. [`Wire`] is
//! the seam over the internal client.
//!
//! # What Read serves
//!
//! Read reads the head of the key's chain before it compares keys or revisions, so a key whose head the binding
//! may not see answers `missing` as an unwritten key does, whatever revision it holds; one whose record moves
//! twice to another live head while one Read works can answer `unavailable`. A memory of the class `sensitive` is
//! read as any other memory of the workspace, as the plugins' explicit search serves it: the provenance's label is
//! the mark of the row's visibility, the class adds none of its own, and the provenance holds no member for it. The
//! surface hides the class `secret` and a rejected row. Three residuals stand:
//!
//! - A head the lookup reports as not live, or at a revision outside the contract's range, is answered `missing`
//!   from the lookup alone, with no read of the head; only a head the lookup reports as live at a revision of the
//!   contract is read.
//! - A key never written, a key of another workspace and a key of the binding's own workspace whose head is
//!   hidden answer equal in every field, and the count of daemon calls behind them is not: one call for the
//!   first two, three for the third (the lookup, the read, a second lookup), and five where its head moves once
//!   during the Read. Timing below the deadline is outside the contract's promise, and the difference concerns
//!   records of the binding's own workspace alone.
//! - A key that the lookup answers `unresolved` in the binding's own workspace (its hop bound, its row total or
//!   its reply's byte cap) answers `unavailable` whether its head is hidden or not, since the lookup's answer is
//!   decided ahead of the head's read. The backward step counts rows the binding may not see, so a visible record
//!   with enough hidden predecessors could answer `unavailable`; it takes tens of thousands of such rows and stays
//!   inside the binding's own workspace.
//!
//! # Runtime and connections
//!
//! A Bind or a [`seed`] call that goes on to the connection, and a [`Gateway::close`] of a bound gateway, run on a
//! Tokio runtime with its I/O and time drivers enabled, and panic outside one. The connect needs the runtime from
//! its first step, which waits under a deadline, so this holds also where no connection file stands and the call
//! ends in `daemon_unreachable`. A refusal decided before the connection, and closing an unbound
//! gateway, need none. A successful Bind starts its client's tasks on the runtime that polled it, which must keep
//! running until the binding is closed or dropped. Where it stops first, those tasks end with it and no request
//! is served, while the client's bridge thread, which holds the connection's rings, can park again with nothing to
//! wake it: the daemon may then keep the connection taken until the gateway is dropped, and [`Gateway::binding`]
//! still answers.
//!
//! Each Bind and each [`seed`] call takes one of the daemon's connections from its authenticated connect, ahead of
//! the route's open, and a bound gateway keeps it until [`Gateway::close`] or its drop. Closing a bound gateway,
//! dropping one, and the return of a seed start the connection's end, which the daemon completes on its own side
//! afterwards. A Bind or a seed that is dropped before it returns is not among them: the internal client's connect
//! can then leave the daemon's connection taken. The daemon
//! admits a bounded number of connections, shared with the plugins' clients and retiring none for idleness, so a
//! Bind or a seed that finds them all taken, also one sent right after another's close, is refused with
//! `daemon_unreachable`.
//!
//! # Identity
//!
//! A workspace reaches the daemon as a project root, and the daemon's scope for it is `project:` and the SHA-256
//! of that root's bytes. Two derivations give the root, and a stored memory is reached again only under the same
//! bytes, so neither changes:
//!
//! - A Bind that states `existing_project` maps the workspace to the project at its directory. The directory's
//!   real path is resolved, and the root is the nearest directory at or above it that holds an entry named
//!   `.git` (a directory, a file, or a link that leads to one), or the real path itself where none does. This is
//!   the rule of `resolveProjectRootDirectory` in `packages/opencode-plugin/src/features/context/project-identity.ts`,
//!   so the mapped workspace reaches the project a plugin started in that directory binds. A real path that is
//!   the home directory, or whose root is, is refused, since the plugins bind no project there by default.
//! - Every other workspace gets [`unmapped_root`]: `/proc/eidnara-workspace/./` and a digest of the workspace id.
//!   The process file system holds no name the kernel does not give it, and a resolved path never holds a `.`
//!   component, so no directory and no plugin produces this root.
//!
//! # The resolution window
//!
//! The gateway resolves a root, and the daemon resolves it again when the route opens; between the two, which
//! spans the connection's handshake and the route's open, a change of the filesystem moves the identity the
//! daemon binds. For a mapped root, a component swapped for a link does that, which needs write access to a
//! parent of the project; the gateway resolves the directory again behind the open and refuses with
//! `directory_unresolved` where the root differs, so only a swap that comes and goes between the two resolutions
//! escapes, and so does a difference between the daemon's view of the file system and the gateway's. For an
//! unmapped root it would take a directory `/proc/eidnara-workspace/<hex64>`, which neither a lookup nor a
//! `mkdir` can reach where `/proc` is the process file system. What remains for it is a machine with no process
//! file system at `/proc`, where something appears at `/proc/eidnara-workspace` between the gateway's probe and
//! the daemon's own resolution, or a process with mount rights in the daemon's namespace that covers `/proc`.
//! The gateway probes before the open and again behind it, so only a path that comes and goes inside the window
//! escapes; the same holds for every [`seed`] call. The probe speaks for the daemon only where both processes see
//! one filesystem. The cure for the mapped residual, which a later release may take, is the daemon pinning the
//! identity it admitted, carried in the route's admission facts.

#![forbid(unsafe_code)]
// The library writes no log line: no print or debug macro, and no call of a standard stream or of the host's log
// writer (`clippy.toml`), passes the repository's clippy run.
#![deny(
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::dbg_macro,
    clippy::disallowed_methods
)]

mod find;
mod identity;
mod read;
mod route;
mod seed;
mod serve;

use std::fmt;
use std::marker::PhantomData;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use portable_contract::{
    BindAnswer, BindBody, BindRequest, BindingScope, Capability, Coverage, FindAnswer, FindBody,
    FindRequest, Operation, ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Refusal,
    SERVED_VERSIONS, SourceReport, choose_version,
};
use subtle::ConstantTimeEq as _;

pub use find::{DEFAULT_SCAN_BOUND, Received};
pub use identity::{RESERVED_PATH, internal_session, unmapped_root};
#[cfg(feature = "test-support")]
pub use route::HARNESS;
pub use route::{CallFailed, Daemon, NextPage, Reopen, Route, Rows, Unreachable, Wire};
pub use seed::{SeedError, SeedLine, SeedMemory, SeedStatement, Written, seed};
pub use serve::{Served, serve};

use find::Clock;
use identity::Identity;

/// The one source a build of release 1 serves: the workspace's memory.
pub const MEMORY_SOURCE: &str = "memory";

const MEMORY_DOMAIN: &str = "memory";

const AVAILABLE: &str = "available";

/// The operations the build serves on [`MEMORY_SOURCE`].
const SERVED_OPERATIONS: [Operation; 2] = [Operation::Find, Operation::Read];

/// Where a gateway finds its daemon and the paths its identity rules read.
#[derive(Debug, Clone)]
pub struct GatewayConfig {
    connection_file: PathBuf,
    reserved_probe: PathBuf,
    home: Option<PathBuf>,
    #[cfg(feature = "test-support")]
    between_resolutions: Option<Hook>,
}

/// A test's step between the gateway's two resolutions of a workspace's identity.
#[cfg(feature = "test-support")]
#[derive(Clone)]
struct Hook(std::sync::Arc<dyn Fn() + Send + Sync>);

#[cfg(feature = "test-support")]
impl fmt::Debug for Hook {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Hook")
    }
}

impl GatewayConfig {
    /// A configuration for the daemon at `connection_file`, probing [`RESERVED_PATH`] and taking the home
    /// directory as the plugins find it: `HOME` where it is set, else the user's account entry.
    pub fn new(connection_file: impl Into<PathBuf>) -> Self {
        Self {
            connection_file: connection_file.into(),
            reserved_probe: PathBuf::from(RESERVED_PATH),
            home: std::env::home_dir(),
            #[cfg(feature = "test-support")]
            between_resolutions: None,
        }
    }

    /// The same configuration running `hook` once a route stands and before the identity is derived again, so a
    /// test can change the file system between the gateway's two resolutions.
    #[cfg(feature = "test-support")]
    pub fn with_between_resolutions(self, hook: impl Fn() + Send + Sync + 'static) -> Self {
        Self {
            between_resolutions: Some(Hook(std::sync::Arc::new(hook))),
            ..self
        }
    }

    /// Runs the test's step between the two resolutions, where one is set.
    fn between_resolutions(&self) {
        #[cfg(feature = "test-support")]
        if let Some(Hook(hook)) = &self.between_resolutions {
            hook();
        }
    }

    /// The same configuration with `home` as the home directory of the user the gateway runs as, or none, so a test
    /// can construct the home directory's cases.
    #[cfg(feature = "test-support")]
    pub fn with_home(self, home: Option<PathBuf>) -> Self {
        Self { home, ..self }
    }

    /// The same configuration probing `probe` in place of [`RESERVED_PATH`], so a test can construct the probe's
    /// presence; the unmapped root stays under [`RESERVED_PATH`].
    #[cfg(feature = "test-support")]
    pub fn with_reserved_probe(self, probe: impl Into<PathBuf>) -> Self {
        Self {
            reserved_probe: probe.into(),
            ..self
        }
    }

    /// The daemon's connection file.
    pub fn connection_file(&self) -> &Path {
        &self.connection_file
    }

    /// The path whose presence refuses an unmapped Bind.
    pub fn reserved_probe(&self) -> &Path {
        &self.reserved_probe
    }

    /// The home directory of the user the gateway runs as, where it has one.
    pub fn home(&self) -> Option<&Path> {
        self.home.as_deref()
    }
}

/// The answer to a lookup of a handle this gateway does not hold, also before any Bind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Denied;

/// How long a bound gateway keeps the connection of the daemon that its Bind took. Prototype of the outside seat
/// h20: the daemon admits five connections for all its clients, so a gateway that keeps one while it has no
/// request holds a fifth of them idle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Hold {
    /// Until the gateway closes, or until a [`Releaser`] returns it. The default, and the build's rule today.
    #[default]
    Bound,
    /// Until the answer of the request it served: Bind, each Find and each Read end their route, and the next
    /// Find or Read opens it again.
    Request,
    /// Bind ends its route; a Find or a Read keeps the one it opened until a [`Releaser`] returns it, as a serving
    /// loop does once its input was silent for a time, so the requests of one burst share one connection.
    Burst,
}

/// The pause between two attempts to open a binding's route again while the daemon has no connection to give.
const REOPEN_PAUSE: Duration = Duration::from_millis(5);

/// How long a request waits for a connection of a daemon that has none to give, unless the gateway is given
/// another wait: the window the busy-daemon change (#1363) gives Bind. The request's own deadline bounds it too.
pub const DEFAULT_REOPEN_WAIT: Duration = Duration::from_millis(60);

/// The binding a Bind grants: one workspace, as one principal, served what both the host and the build allow.
pub struct Binding<D: Daemon = Wire> {
    handle: String,
    version: u32,
    scope: BindingScope,
    /// The operations of [`MEMORY_SOURCE`] the host allowed and the build serves.
    served: Vec<Operation>,
    project_root: PathBuf,
    /// The internal session Bind derived, which every route of the binding is opened with.
    session: String,
    /// Whether the workspace's root lies under the reserved path, which is probed around each open.
    unmapped: bool,
    /// The id of the daemon that Bind's route reached; a route opened again must reach the same one.
    instance: Vec<u8>,
    daemon: PhantomData<fn() -> D>,
}

/// Returns a bound gateway's connection to the daemon while the gateway has no request, as a serving loop does
/// once its input was silent for a time. The next Find or Read opens the route again.
pub struct Releaser {
    route: Arc<Mutex<Option<Route>>>,
}

impl Releaser {
    /// Ends the route the gateway holds, where it holds one. Call it between two requests only: a request in
    /// work has taken its route out of the gateway's hold, and returns it there afterwards.
    pub async fn release(&self) {
        let held = self.route.lock().ok().and_then(|mut held| held.take());
        if let Some(route) = held {
            route.close().await;
        }
    }
}

impl<D: Daemon> fmt::Debug for Binding<D> {
    /// Leaves out the handle, which names the binding to anyone who holds it, the scope and the workspace's root.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Binding")
            .field("version", &self.version)
            .finish_non_exhaustive()
    }
}

impl<D: Daemon> Binding<D> {
    /// The contract version of the binding.
    pub fn version(&self) -> u32 {
        self.version
    }

    /// The workspace and the principal the binding acts for.
    pub fn scope(&self) -> &BindingScope {
        &self.scope
    }

    /// The root the gateway resolved and sent when the binding's route opened. The daemon's scope id for the
    /// binding's rows is `project:` followed by the SHA-256 of the root the daemon resolves from it, which is this
    /// path's bytes while the daemon sees the file system as the gateway does; the crate's section on the resolution
    /// window names where the two can differ.
    pub fn project_root(&self) -> &Path {
        &self.project_root
    }

    /// Whether the binding serves `operation` on `source`: the host allowed both, and the build serves them.
    pub fn allows(&self, source: &str, operation: Operation) -> bool {
        source == MEMORY_SOURCE && self.served.contains(&operation)
    }
}

/// The word a refusal, a coverage or a Read's outcome other than its content carries on the line.
pub(crate) fn word(value: &impl serde::Serialize) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(word)) => word,
        Ok(value) => value["outcome"].as_str().unwrap_or("unknown").to_owned(),
        Err(_) => "unknown".to_owned(),
    }
}

/// What the build serves, whatever a request allowed: [`MEMORY_SOURCE`] with Find and Read.
pub fn capabilities() -> Vec<Capability> {
    vec![Capability {
        source: MEMORY_SOURCE.to_owned(),
        operations: SERVED_OPERATIONS.to_vec(),
        candidates: false,
    }]
}

/// A gateway: one daemon, reached through the seam `D`, and at most one binding.
pub struct Gateway<D: Daemon = Wire> {
    config: GatewayConfig,
    daemon: D,
    clock: Clock,
    scan_bound: usize,
    binding: Option<Binding<D>>,
    /// The binding's route while the gateway holds a connection of the daemon; a request takes it out for its work.
    route: Arc<Mutex<Option<D::Route>>>,
    hold: Hold,
    reopen_wait: Duration,
    /// Set where a Find or a Read finds the daemon lost, as [`Gateway::lost`] states.
    lost: AtomicBool,
}

impl<D: Daemon> fmt::Debug for Gateway<D> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Gateway")
            .field("binding", &self.binding)
            .finish_non_exhaustive()
    }
}

impl Gateway {
    /// An unbound gateway on the daemon at the configured connection file, with the scan bound
    /// [`DEFAULT_SCAN_BOUND`]. Nothing reaches the daemon before a Bind.
    pub fn new(config: GatewayConfig) -> Self {
        let daemon = Wire::new(config.connection_file());
        Self::on(config, daemon)
    }

    /// Ends the binding's route and its daemon client.
    ///
    /// # Panics
    ///
    /// Panics where a binding's client is closed outside a Tokio runtime with its I/O and time drivers.
    pub async fn close(self) {
        if let Some(route) = self.held() {
            route.close().await;
        }
    }

    /// A handle that returns the gateway's connection while it has no request.
    pub fn releaser(&self) -> Releaser {
        Releaser {
            route: Arc::clone(&self.route),
        }
    }
}

impl<D: Daemon> Gateway<D> {
    fn on(config: GatewayConfig, daemon: D) -> Self {
        Self {
            config,
            daemon,
            clock: Arc::new(std::time::Instant::now),
            scan_bound: DEFAULT_SCAN_BOUND,
            binding: None,
            route: Arc::new(Mutex::new(None)),
            hold: Hold::Bound,
            reopen_wait: DEFAULT_REOPEN_WAIT,
            lost: AtomicBool::new(false),
        }
    }

    /// The same gateway keeping its daemon connection as `hold` states.
    pub fn with_hold(self, hold: Hold) -> Self {
        Self { hold, ..self }
    }

    /// The same gateway whose request waits at most `wait`, and no longer than its own deadline, for a connection
    /// of a daemon that has none to give.
    pub fn with_reopen_wait(self, wait: Duration) -> Self {
        Self {
            reopen_wait: wait,
            ..self
        }
    }

    /// The route the gateway holds, taken out of its hold.
    fn held(&self) -> Option<D::Route> {
        self.route.lock().ok().and_then(|mut held| held.take())
    }

    /// The binding's route for one request: the one the gateway holds, or a route opened again at the root and
    /// with the session Bind resolved, on the daemon Bind reached. `None` answers the request `unavailable`: the
    /// workspace's identity no longer stands as Bind resolved it; no daemon answers at the connection file, or
    /// another daemon than Bind's does, which both mark the gateway lost; or the daemon had no connection to give
    /// until the gateway's wait or the request's budget ended, which leaves the gateway serving.
    async fn checkout(
        &self,
        binding: &Binding<D>,
        received: Instant,
        deadline_ms: u32,
    ) -> Option<D::Route> {
        if let Some(route) = self.held() {
            return Some(route);
        }
        // A gateway that found its daemon lost sends nothing more.
        if self.lost() {
            return None;
        }
        let deadline = received.checked_add(Duration::from_millis(deadline_ms.into()))?;
        let deadline = deadline.min(received.checked_add(self.reopen_wait)?);
        // The binding's identity as it stood at Bind: nothing at the reserved path for an unmapped root, and a
        // mapped root that still resolves to itself, checked before the open and again behind it, as Bind does.
        let stands = || {
            if binding.unmapped {
                !identity::reserved_path_present(self.config.reserved_probe())
            } else {
                std::fs::canonicalize(&binding.project_root)
                    .is_ok_and(|real| real.as_os_str() == binding.project_root.as_os_str())
            }
        };
        loop {
            if !stands() {
                return None;
            }
            match self
                .daemon
                .reopen(&binding.project_root, &binding.session)
                .await
            {
                Ok(route) if self.daemon.instance(&route) != binding.instance => {
                    self.daemon.close(route).await;
                    self.lost.store(true, Ordering::Relaxed);
                    return None;
                }
                Ok(route) if stands() => return Some(route),
                Ok(route) => {
                    self.daemon.close(route).await;
                    return None;
                }
                Err(Reopen::Down) => {
                    self.lost.store(true, Ordering::Relaxed);
                    return None;
                }
                Err(Reopen::Busy) => {}
            }
            if deadline.saturating_duration_since((self.clock)()) <= REOPEN_PAUSE {
                return None;
            }
            tokio::time::sleep(REOPEN_PAUSE).await;
        }
    }

    /// Takes back the route of a request that is answered: kept for the next request, or ended where the gateway
    /// holds no connection between requests. A gateway that holds its connection keeps its route behind a lost
    /// daemon too, as it did before the hold was a choice.
    async fn checkin(&self, route: D::Route) {
        self.keep(route, self.hold != Hold::Request).await;
    }

    async fn keep(&self, route: D::Route, kept: bool) {
        if !kept {
            self.daemon.close(route).await;
        } else if let Ok(mut held) = self.route.lock() {
            *held = Some(route);
        }
    }

    /// An unbound gateway that reaches the daemon through `daemon`, so a test can script the daemon's answers.
    #[cfg(feature = "test-support")]
    pub fn with_daemon(config: GatewayConfig, daemon: D) -> Self {
        Self::on(config, daemon)
    }

    /// The same gateway measuring its deadlines on `clock`, so a test can make time pass as a call takes it. The
    /// instants a caller passes in [`Received`] and to [`Gateway::read`] are then instants of `clock`.
    #[cfg(feature = "test-support")]
    pub fn with_clock(
        self,
        clock: impl Fn() -> std::time::Instant + Send + Sync + 'static,
    ) -> Self {
        Self {
            clock: Arc::new(clock),
            ..self
        }
    }

    /// The same gateway with a scan bound of `rows` rows of the binding's memory: a scan ranks at most `rows` of them,
    /// in serving order, and stops with the gap `scan_bound` at the next one; rows of other kinds and rows past the
    /// contract's bounds do not count. The
    /// bound is no promise about time.
    pub fn with_scan_bound(self, rows: usize) -> Self {
        Self {
            scan_bound: rows,
            ..self
        }
    }

    /// Answers a Bind request with a binding or with one refusal, checked in the contract's order:
    /// `malformed_request` for a request the contract's decoder would refuse, `already_bound`, `unsupported_version`,
    /// `directory_unresolved` or `reserved_path_present`, `daemon_unreachable`.
    ///
    /// Bind writes nothing. A refused Bind leaves the gateway as it was, so a second Bind leaves the first binding
    /// serving, and an unbound gateway stays open to another Bind.
    ///
    /// # Panics
    ///
    /// Panics when the operating system's random source fails, since no handle can then be made, and where a Bind
    /// that goes on to the connection, whether or not a daemon answers there, runs outside a Tokio runtime with its
    /// I/O and time drivers.
    #[must_use = "the answer carries the binding's only handle"]
    pub async fn bind(&mut self, request: &BindRequest) -> BindAnswer {
        let refused = |refusal, versions| BindAnswer {
            request_id: Some(request.request_id.clone()),
            body: BindBody::Refused { refusal, versions },
        };
        let identity = match Identity::of(request) {
            Ok(identity) => identity,
            Err(malformed) => {
                return BindAnswer {
                    request_id: malformed.request_id,
                    body: BindBody::Refused {
                        refusal: Refusal::MalformedRequest,
                        versions: None,
                    },
                };
            }
        };
        if self.binding.is_some() {
            return refused(Refusal::AlreadyBound, None);
        }
        let Some(version) = choose_version(&request.versions, SERVED_VERSIONS) else {
            return refused(Refusal::UnsupportedVersion, Some(SERVED_VERSIONS.to_vec()));
        };
        let (route, project_root) = match route::open(&self.daemon, &self.config, &identity).await {
            Ok(opened) => opened,
            Err(refusal) => return refused(refusal, None),
        };
        let served = if request.sources.iter().any(|source| source == MEMORY_SOURCE) {
            SERVED_OPERATIONS
                .into_iter()
                .filter(|operation| request.allows(*operation))
                .collect()
        } else {
            Vec::new()
        };
        let handle = identity::new_handle();
        let scope = BindingScope {
            workspace: request.workspace.clone(),
            principal: request.principal.clone(),
        };
        self.binding = Some(Binding {
            handle: handle.clone(),
            version,
            scope: scope.clone(),
            served,
            project_root,
            session: identity.session(),
            unmapped: identity.unmapped(),
            instance: self.daemon.instance(&route),
            daemon: PhantomData,
        });
        self.keep(route, self.hold == Hold::Bound).await;
        BindAnswer {
            request_id: Some(request.request_id.clone()),
            body: BindBody::Bound {
                version,
                handle,
                capabilities: capabilities(),
                scope,
            },
        }
    }

    /// The binding `handle` names. An unknown handle, and any handle before a Bind, answers [`Denied`]. The lookup
    /// is a synchronous read of the gateway's own state, so it never reaches the daemon.
    pub fn binding(&self, handle: &str) -> Result<&Binding<D>, Denied> {
        self.binding
            .as_ref()
            .filter(|binding| bool::from(binding.handle.as_bytes().ct_eq(handle.as_bytes())))
            .ok_or(Denied)
    }

    /// A Find or Read marks the daemon lost when it detects a closed connection.
    pub(crate) fn lost(&self) -> bool {
        self.lost.load(Ordering::Relaxed)
    }

    /// Answers a Find received at `received`, checked in the contract's order: a request that carries
    /// `candidates` is refused with `malformed_request`, since no source of this build takes them; an unknown
    /// handle, a Find before Bind and a binding that does not allow Find answer `denied` for every requested
    /// source; then each source the binding does not serve Find on answers `denied`, and the memory source is
    /// searched. Nothing is sent to the daemon before the search.
    ///
    /// The search reads the explicit-search surface of the binding's project page by page at the first page's
    /// snapshot, keeps the memory decisions within the contract's bounds and that have not expired at
    /// `received`, ranks them with the contract crate's reference function, cuts at the limit, takes each result's
    /// key from a chain lookup, asking again for the ids a lookup leaves `unresolved` behind its first id, and leaves
    /// out a result whose chain names another object as its head, or whose row no read by id serves, so no record
    /// hidden before the first read by id is returned. The whole Find has one budget, `deadline_ms` from `received`,
    /// and each call to the daemon gets what is left of it as its time limit; a daemon lost at a call while the
    /// budget lasts answers the Find `unavailable`, and a Find whose budget has ended answers by the deadline's rule,
    /// whatever its last call met. Find writes nothing and keeps no row beyond its answer, which holds no store
    /// position, score or count of rows read.
    #[must_use = "the answer is Find's only output"]
    pub async fn find(&self, request: &FindRequest, received: Received) -> FindAnswer {
        let request_id = Some(request.request_id.clone());
        if request.candidates.is_some() {
            return FindAnswer {
                request_id,
                body: FindBody::Refused {
                    refusal: Refusal::MalformedRequest,
                },
            };
        }
        let binding = self
            .binding(&request.handle)
            .ok()
            .filter(|binding| binding.allows(MEMORY_SOURCE, Operation::Find));
        let (results, coverage) = match binding {
            // A query with no ranking term reads no row, so it takes no connection either.
            Some(_)
                if request.sources.iter().any(|source| source == MEMORY_SOURCE)
                    && portable_contract::query_terms(&request.query).is_empty() =>
            {
                let current = portable_contract::Freshness::Current;
                (Vec::new(), Coverage::Complete { freshness: current })
            }
            Some(binding) if request.sources.iter().any(|source| source == MEMORY_SOURCE) => {
                match self
                    .checkout(binding, received.at, request.deadline_ms)
                    .await
                {
                    Some(route) => {
                        let found = find::search(
                            &self.daemon,
                            &route,
                            &self.clock,
                            &self.lost,
                            request,
                            received,
                            self.scan_bound,
                        )
                        .await;
                        self.checkin(route).await;
                        found
                    }
                    None => (Vec::new(), Coverage::Unavailable),
                }
            }
            _ => (Vec::new(), Coverage::Denied),
        };
        let sources = request
            .sources
            .iter()
            .map(|source| SourceReport {
                source: source.clone(),
                coverage: if source == MEMORY_SOURCE {
                    coverage
                } else {
                    Coverage::Denied
                },
            })
            .collect();
        FindAnswer {
            request_id,
            body: FindBody::Found { results, sources },
        }
    }

    /// Answers a Read received at `received`, an instant of the gateway's clock. An unknown handle, a Read before
    /// Bind, a binding that does not allow Read and a source the binding does not serve Read on answer `denied`,
    /// decided from the gateway's own state with no daemon call.
    ///
    /// Otherwise the key is resolved through one chain lookup and its live head is read by id at the tip on the
    /// explicit-search surface, before keys or revisions are compared: a key that leads to no record, to a head
    /// that is not live or whose revision lies outside the contract's range, or to a head that no read serves or
    /// that is no memory the contract serves answers `missing`, whatever revision the request holds. Where the
    /// read returns a complete page with no row, the key is looked up once
    /// more: the same head answers `missing`, and a head that moved is read and answered from the new state; where
    /// that read returns no row either, the same rule decides once more, and a head that moved again to another
    /// live head answers `unavailable`. Then a key that is not the head's current key, or another revision than the
    /// head's, answers `changed` with the current key and revision; the current key at an equal revision answers
    /// the head's content and provenance from that same read. The Read has one budget, `deadline_ms` from
    /// `received`; a spent budget, a daemon lost at any call, a call the daemon answers with an error, an answer
    /// that holds no page or chain, a head's page that is truncated and holds no row or that holds a row of another
    /// id or more than one row, a chain state the gateway does not know and a lookup that passes its bounds
    /// answer `unavailable`. Read writes nothing and keeps nothing beyond its answer.
    #[must_use = "the answer is Read's only output"]
    pub async fn read(&self, request: &ReadRequest, received: std::time::Instant) -> ReadAnswer {
        let binding = self
            .binding(&request.handle)
            .ok()
            .filter(|binding| binding.allows(&request.source, Operation::Read));
        let outcome = match binding {
            Some(binding) => match self.checkout(binding, received, request.deadline_ms).await {
                Some(route) => {
                    let outcome = read::read(
                        &self.daemon,
                        &route,
                        &self.clock,
                        &self.lost,
                        request,
                        received,
                    )
                    .await;
                    self.checkin(route).await;
                    outcome
                }
                None => ReadOutcome::Unavailable,
            },
            None => ReadOutcome::Denied,
        };
        ReadAnswer {
            request_id: Some(request.request_id.clone()),
            body: ReadBody::Answered(outcome),
        }
    }
}
