//! The gateway of the portable contract: it connects to a daemon that already runs, answers Bind with a binding
//! of one workspace or with one refusal word, and seeds test memory through the daemon's commit.
//!
//! The gateway is trusted code. It reaches the daemon through the internal client, which holds the daemon's key;
//! no value this crate returns carries that key, and the crate writes no log. It never starts a daemon and sends
//! no start request: it connects to the connection file its caller names, and every route it opens is on the
//! module `context` with harness `cli`, which takes no part in the daemon's background work.
//!
//! Bind and [`seed`] take a request the contract crate's `decode_request` accepted, or one built in code that it
//! would accept; a request built in code outside those rules is refused with `malformed_request`.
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

mod identity;
mod route;
mod seed;

use std::fmt;
use std::path::{Path, PathBuf};

use portable_contract::{
    BindAnswer, BindBody, BindRequest, BindingScope, Capability, Operation, Refusal,
    SERVED_VERSIONS, choose_version,
};
use subtle::ConstantTimeEq as _;

pub use identity::{RESERVED_PATH, internal_session, unmapped_root};
#[cfg(feature = "test-support")]
pub use route::HARNESS;
pub use seed::{SeedError, SeedStatement, Written, seed};

use identity::Identity;
use route::Route;

/// The one source a build of release 1 serves: the workspace's memory.
pub const MEMORY_SOURCE: &str = "memory";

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

/// The binding a Bind grants: one workspace, as one principal, served what both the host and the build allow.
pub struct Binding {
    handle: String,
    version: u32,
    scope: BindingScope,
    /// The operations of [`MEMORY_SOURCE`] the host allowed and the build serves.
    served: Vec<Operation>,
    route: Route,
}

impl fmt::Debug for Binding {
    /// Leaves out the handle, which names the binding to anyone who holds it, the scope and the workspace's root.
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

    /// The root the gateway resolved and sent when the binding's route opened. The daemon's scope id for the
    /// binding's rows is `project:` followed by the SHA-256 of the root the daemon resolves from it, which is this
    /// path's bytes while the daemon sees the file system as the gateway does; the crate's section on the resolution
    /// window names where the two can differ.
    pub fn project_root(&self) -> &Path {
        self.route.project_root()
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
        let route = match Route::open(&self.config, &identity).await {
            Ok(route) => route,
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
    pub fn binding(&self, handle: &str) -> Result<&Binding, Denied> {
        self.binding
            .as_ref()
            .filter(|binding| bool::from(binding.handle.as_bytes().ct_eq(handle.as_bytes())))
            .ok_or(Denied)
    }

    /// Ends the binding's route and its daemon client.
    ///
    /// # Panics
    ///
    /// Panics where a binding's client is closed outside a Tokio runtime with its I/O and time drivers.
    pub async fn close(self) {
        if let Some(binding) = self.binding {
            binding.route.close().await;
        }
    }
}
