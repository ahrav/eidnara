//! The gateway of the portable contract: it connects to a daemon that already runs, answers Bind with a binding
//! of one workspace or with one refusal word, and seeds test memory through the daemon's commit.
//!
//! The gateway is trusted code. It reaches the daemon through the internal client, which holds the daemon's key;
//! no value this crate returns carries that key, and the crate writes no log. It never starts a daemon and sends
//! no start request: it connects to the connection file its caller names, and every route it opens is on the
//! module `context` with harness `cli`, which takes no part in the daemon's background work.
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
//! - Every other workspace gets [`unmapped_root`]: `/eidnara-workspace/./` and a digest of the workspace id. A
//!   resolved path never holds a `.` component, so no directory and no plugin produces this root.
//!
//! # The reserved-path window
//!
//! An unmapped Bind is refused while `/eidnara-workspace` exists. Between that probe and the daemon's own
//! resolution of the root at route open, a directory `/eidnara-workspace/<hex64>` could appear; the daemon would
//! then resolve the root to that directory's real path, and the new binding would take that directory's
//! identity instead of the workspace's. The window is a residual of this design: closing it needs the daemon to
//! read the identity from the route's admission facts at bind, a change of the daemon and its wire.

mod identity;
mod seed;

use std::fmt;
use std::path::{Path, PathBuf};

use host_runtime::{Client, ClientRoute, RouteIdentity, RouteTarget, TargetKind};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, BindingScope, Capability, Operation, Refusal,
    SERVED_VERSIONS, choose_version,
};
use subtle::ConstantTimeEq as _;

pub use identity::{RESERVED_PATH, internal_session, unmapped_root};
pub use seed::{SeedError, Statement, Written, seed};

/// The one source a build of release 1 serves: the workspace's memory.
pub const MEMORY_SOURCE: &str = "memory";

/// The module every route of the gateway is opened on.
const MODULE: &str = "context";

/// The harness every route of the gateway is bound with, as any command-line client binds.
const HARNESS: &str = "cli";

/// Where a gateway finds its daemon and the paths its identity rules read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GatewayConfig {
    /// The daemon's connection file.
    pub connection_file: PathBuf,
    /// The path whose presence refuses an unmapped Bind: [`RESERVED_PATH`] in a deployment. Only the probe moves;
    /// the unmapped root stays under [`RESERVED_PATH`].
    pub reserved_probe: PathBuf,
    /// The home directory of the user the gateway runs as, or `None` where it has none.
    pub home: Option<PathBuf>,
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
}

/// The answer to a lookup of a handle this gateway does not hold, also before any Bind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Denied;

/// One route to the daemon, on a client of its own, bound to a workspace's root and session.
pub(crate) struct Route {
    client: Client,
    route: ClientRoute,
    project_root: PathBuf,
    session: String,
}

impl Route {
    /// Connects to the daemon at `connection_file` and opens a route with `project_root` and `session`; `None`
    /// when either step fails.
    async fn open(connection_file: &Path, project_root: PathBuf, session: String) -> Option<Self> {
        let client = Client::connect(connection_file).await.ok()?;
        let target = RouteTarget {
            module_id: MODULE.to_owned(),
            kind: TargetKind::ToolProvider,
        };
        let identity = RouteIdentity {
            project_root: project_root.clone(),
            harness: HARNESS.to_owned(),
            session: session.clone(),
            consumer_module_id: None,
            consumer_launch_nonce: None,
            consumer_capabilities: Vec::new(),
            admission_facts: None,
            credential_fingerprints: Default::default(),
        };
        match client.open_route(target, identity).await {
            Ok(route) => Some(Self {
                client,
                route,
                project_root,
                session,
            }),
            Err(_) => {
                let _ = client.close().await;
                None
            }
        }
    }

    /// Ends the route and its client.
    async fn close(self) {
        let _ = self.client.close().await;
    }
}

/// The binding a Bind grants: one workspace, as one principal, with what the host allowed.
pub struct Binding {
    handle: String,
    version: u32,
    scope: BindingScope,
    sources: Vec<String>,
    operations: Vec<String>,
    route: Route,
}

impl fmt::Debug for Binding {
    /// Leaves out the handle, which names the binding to anyone who holds it, and the workspace's root.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Binding")
            .field("version", &self.version)
            .finish_non_exhaustive()
    }
}

impl Binding {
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
        &self.route.project_root
    }

    /// Whether the binding serves `operation` on `source`: the host allowed both, and the build serves them.
    pub fn allows(&self, source: &str, operation: Operation) -> bool {
        source == MEMORY_SOURCE
            && matches!(operation, Operation::Find | Operation::Read)
            && self.sources.iter().any(|allowed| allowed == source)
            && self
                .operations
                .iter()
                .any(|allowed| allowed == operation.word())
    }
}

/// What the build serves, whatever a request allowed: [`MEMORY_SOURCE`] with Find and Read.
pub fn capabilities() -> Vec<Capability> {
    vec![Capability {
        source: MEMORY_SOURCE.to_owned(),
        operations: vec![Operation::Find, Operation::Read],
        candidates: false,
    }]
}

/// A gateway: one daemon connection file, and at most one binding.
pub struct Gateway {
    config: GatewayConfig,
    binding: Option<Binding>,
}

impl fmt::Debug for Gateway {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Gateway")
            .field("binding", &self.binding)
            .finish_non_exhaustive()
    }
}

impl Gateway {
    /// An unbound gateway. Nothing reaches the daemon before a Bind.
    pub fn new(config: GatewayConfig) -> Self {
        Self {
            config,
            binding: None,
        }
    }

    /// Answers a decoded Bind request with a binding or with one refusal, checked in the contract's order:
    /// `malformed_request`, `already_bound`, `unsupported_version`, `directory_unresolved` or
    /// `reserved_path_present`, `daemon_unreachable`.
    ///
    /// Bind writes nothing. A refused Bind leaves the gateway as it was, so a second Bind leaves the first binding
    /// serving, and an unbound gateway stays open to another Bind.
    ///
    /// # Panics
    ///
    /// Panics when the operating system's random source fails, since no handle can then be made.
    pub async fn bind(&mut self, request: &BindRequest) -> BindAnswer {
        let refused = |refusal, versions| BindAnswer {
            request_id: Some(request.request_id.clone()),
            body: BindBody::Refused { refusal, versions },
        };
        let statement = match identity::Statement::of(request) {
            Ok(statement) => statement,
            Err(refusal) => return refused(refusal, None),
        };
        if self.binding.is_some() {
            return refused(Refusal::AlreadyBound, None);
        }
        let Some(version) = choose_version(&request.versions, SERVED_VERSIONS) else {
            return refused(Refusal::UnsupportedVersion, Some(SERVED_VERSIONS.to_vec()));
        };
        let project_root = match statement.project_root(&self.config) {
            Ok(root) => root,
            Err(refusal) => return refused(refusal, None),
        };
        let session = internal_session(
            &request.workspace,
            &request.principal,
            &request.host_session,
        );
        let Some(route) = Route::open(&self.config.connection_file, project_root, session).await
        else {
            return refused(Refusal::DaemonUnreachable, None);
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
            sources: request.sources.clone(),
            operations: request.operations.clone(),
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

    /// The binding `handle` names. An unknown handle, and any handle before a Bind, answers [`Denied`]; the lookup
    /// reads the gateway's own state alone and never reaches the daemon.
    pub fn binding(&self, handle: &str) -> Result<&Binding, Denied> {
        self.binding
            .as_ref()
            .filter(|binding| bool::from(binding.handle.as_bytes().ct_eq(handle.as_bytes())))
            .ok_or(Denied)
    }

    /// Ends the binding's route and its daemon client.
    pub async fn close(self) {
        if let Some(binding) = self.binding {
            binding.route.close().await;
        }
    }
}
