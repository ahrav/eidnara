//! The gateway of the portable contract: it connects to a daemon that already runs, answers Bind with a binding
//! of one workspace or with one refusal word, answers Find over the workspace's memory, and seeds test memory
//! through the daemon's commit.
//!
//! The gateway is trusted code. It reaches the daemon through the internal client, which holds the daemon's key;
//! no value this crate returns carries that key, and the crate writes no log. It never starts a daemon and sends
//! no start request: it connects to the connection file its caller names, and every route it opens is on the
//! module `context` with harness `cli`, which takes no part in the daemon's background work.
//!
//! Bind, Find and [`seed`] take a request the contract crate's `decode_request` accepted, or one built in code to
//! the same bounds; they check again only the fields that decide the workspace's identity.
//!
//! The serving path reaches the daemon through the seam [`Daemon`] alone: a route's open at Bind, and for Find
//! the pages of `kernel.read`, one `kernel.chain` and the reads of the results' heads. [`Wire`] is the seam over
//! the internal client.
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
//! parent of the project. For an unmapped root it would take a directory `/proc/eidnara-workspace/<hex64>`, which
//! neither a lookup nor a `mkdir` can reach where `/proc` is the process file system. On a host where `/proc` is
//! an ordinary directory, the gateway probes `/proc/eidnara-workspace` before the open and again behind it, so
//! only a directory that comes and goes inside the window escapes; the same holds for every [`seed`] call. The
//! probe speaks for the daemon only where both processes see one filesystem.

#![forbid(unsafe_code)]
// The library writes no log line: no print or debug macro passes the repository's clippy run.
#![deny(clippy::print_stdout, clippy::print_stderr, clippy::dbg_macro)]

mod find;
mod identity;
mod route;
mod seed;

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use portable_contract::{
    BindAnswer, BindBody, BindRequest, BindingScope, Capability, Coverage, FindAnswer, FindBody,
    FindRequest, Operation, Refusal, SERVED_VERSIONS, SourceReport, choose_version,
};
use subtle::ConstantTimeEq as _;

pub use find::{DEFAULT_SCAN_BOUND, Received};
pub use identity::{RESERVED_PATH, internal_session, unmapped_root};
pub use route::{CallFailed, Daemon, NextPage, Route, Rows, Unreachable, Wire};
pub use seed::{SeedError, SeedStatement, Written, seed};

use find::{Clock, Taken};
use identity::Identity;

/// The one source a build of release 1 serves: the workspace's memory.
pub const MEMORY_SOURCE: &str = "memory";

const MEMORY_DOMAIN: &str = "memory";

const AVAILABLE: &str = "available";

/// The operations the build serves on [`MEMORY_SOURCE`].
const SERVED_OPERATIONS: [Operation; 2] = [Operation::Find, Operation::Read];

/// Where a gateway finds its daemon and the paths its identity rules read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GatewayConfig {
    connection_file: PathBuf,
    reserved_probe: PathBuf,
    home: Option<PathBuf>,
}

impl GatewayConfig {
    /// A configuration for the daemon at `connection_file`, probing [`RESERVED_PATH`] and taking the home
    /// directory as the plugins find it: `HOME` where it is set, else the user's account entry.
    pub fn new(connection_file: impl Into<PathBuf>) -> Self {
        Self {
            connection_file: connection_file.into(),
            reserved_probe: PathBuf::from(RESERVED_PATH),
            home: std::env::home_dir(),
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

/// The binding a Bind grants: one workspace, as one principal, served what both the host and the build allow.
pub struct Binding<D: Daemon = Wire> {
    handle: String,
    version: u32,
    scope: BindingScope,
    /// The operations of [`MEMORY_SOURCE`] the host allowed and the build serves.
    served: Vec<Operation>,
    project_root: PathBuf,
    route: D::Route,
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

    /// The root the binding's route was opened with. The daemon's scope id for the binding's rows is `project:`
    /// and the SHA-256 of this path's bytes.
    pub fn project_root(&self) -> &Path {
        &self.project_root
    }

    /// Whether the binding serves `operation` on `source`: the host allowed both, and the build serves them.
    pub fn allows(&self, source: &str, operation: Operation) -> bool {
        source == MEMORY_SOURCE && self.served.contains(&operation)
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
    /// What the answer's calls of this gateway's Finds took, which the next Find's scan leaves them.
    answers: Mutex<Taken>,
    binding: Option<Binding<D>>,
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
    pub async fn close(self) {
        if let Some(binding) = self.binding {
            binding.route.close().await;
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
            answers: Mutex::default(),
            binding: None,
        }
    }

    /// An unbound gateway that reaches the daemon through `daemon`, so a test can script the daemon's answers.
    #[cfg(feature = "test-support")]
    pub fn with_daemon(config: GatewayConfig, daemon: D) -> Self {
        Self::on(config, daemon)
    }

    /// The same gateway measuring its deadlines on `clock`, so a test can make time pass as a call takes it. The
    /// instants a caller passes in [`Received`] are then instants of `clock`.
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

    /// The same gateway with a scan bound of `rows` rows of the binding's memory: a scan ranks at most `rows` of them, in serving order, and stops with the gap `scan_bound` at the next one; rows of other kinds and rows past the contract's bounds do not count. The
    /// bound is no promise about time.
    pub fn with_scan_bound(self, rows: usize) -> Self {
        Self {
            scan_bound: rows,
            ..self
        }
    }

    /// Answers a Bind request with a binding or with one refusal, checked in the contract's order:
    /// `malformed_request` for the fields of the identity, `already_bound`, `unsupported_version`,
    /// `directory_unresolved` or `reserved_path_present`, `daemon_unreachable`.
    ///
    /// Bind writes nothing. A refused Bind leaves the gateway as it was, so a second Bind leaves the first binding
    /// serving, and an unbound gateway stays open to another Bind.
    ///
    /// # Panics
    ///
    /// Panics when the operating system's random source fails, since no handle can then be made.
    #[must_use = "the answer carries the binding's only handle"]
    pub async fn bind(&mut self, request: &BindRequest) -> BindAnswer {
        let refused = |refusal, versions| BindAnswer {
            request_id: Some(request.request_id.clone()),
            body: BindBody::Refused { refusal, versions },
        };
        if let Err(refusal) = Identity::of(request) {
            return refused(refusal, None);
        }
        if self.binding.is_some() {
            return refused(Refusal::AlreadyBound, None);
        }
        let Some(version) = choose_version(&request.versions, SERVED_VERSIONS) else {
            return refused(Refusal::UnsupportedVersion, Some(SERVED_VERSIONS.to_vec()));
        };
        let (route, project_root) = match route::open(&self.daemon, &self.config, request).await {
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
            route,
        });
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

    /// Answers a Find received at `received`, checked in the contract's order: a request that carries
    /// `candidates` is refused with `malformed_request`, since no source of this build takes them; an unknown
    /// handle, a Find before Bind and a binding that does not allow Find answer `denied` for every requested
    /// source; then each source the binding does not serve Find on answers `denied`, and the memory source is
    /// searched. Nothing is sent to the daemon before the search.
    ///
    /// The search reads the explicit-search surface of the binding's project page by page at the first page's
    /// snapshot, keeps the memory decisions within the contract's bounds and that have not expired at
    /// `received`, ranks them with the contract crate's reference function, cuts at the limit, takes each result's
    /// key from one chain lookup, and leaves out a result whose chain names another object as its head, or whose row no read by id serves, so no record hidden
    /// before the first read by id is returned. The whole Find has one budget, `deadline_ms` from `received`: the
    /// first page and the answer's calls get what is left of it as their time limit, and a later page is sent only
    /// while the time left holds a page as this Find's pages took and the answer's calls as this gateway's earlier
    /// Finds measured them, so a scan the deadline ends answers `partial` with `deadline` over the rows it read; a
    /// daemon lost at any call answers the Find `unavailable`. Find writes nothing and keeps no row beyond its
    /// answer, which holds no store position, score or count of rows read.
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
            Some(binding) if request.sources.iter().any(|source| source == MEMORY_SOURCE) => {
                find::search(
                    &self.daemon,
                    &binding.route,
                    &self.clock,
                    &self.answers,
                    request,
                    received,
                    self.scan_bound,
                )
                .await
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
}
