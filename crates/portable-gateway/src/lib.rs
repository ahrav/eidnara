//! The gateway of the portable contract: it connects to a daemon that already runs, answers Bind with a binding
//! of one workspace or with one refusal word, gives a binding of version 2 the memory of further workspaces by one
//! `reach`, answers Find and Read over the memory the binding reaches, Find over the records its host sends with it and
//! Find over the references that hosts handed in for its principal,
//! takes what a `capture` hands in to the daemon's one capture queue and leases the queue's model work to the host,
//! ends the binding or one source of it by an `end`, writes to the memory of the binding's own workspace or to those
//! references by a `write`,
//! and seeds test memory, and erases one memory, deletes a workspace's, archives, restores, counts or writes them to a
//! file, or stores those of such a file, for an operator, through the daemon.
//! [`serve`] frames the seven as
//! a process does, one line in and one line out; [`serve_arrivals`] does the same over the lines an [`Ingress`] reads
//! ahead, and sheds a line its client gave up. [`serve_tools`] binds once from its launch and serves Find and Read as
//! two tools of the Model Context Protocol, and `write` as a third where the binding serves it.
//!
//! The gateway is trusted code. It reaches the daemon through the internal client, which holds the daemon's key;
//! no value this crate returns carries that key, and the crate writes no log of its own.
//! [`serve`], [`serve_arrivals`] and [`serve_tools`] send diagnostics to the caller's writer.
//! It never starts a daemon and sends no start request: it connects to the connection file its caller names, and
//! every route it opens is on the module `context` with harness `cli`, which takes no part in the daemon's
//! background work. A `capture` alone queues anything on it, and is leased the waiting parts of its own session alone. A
//! `work` can also finish the commit of a result that another session of the workspace and the principal handed back, of
//! which its answer tells nothing.
//!
//! Bind, `reach`, `end`, Find, Read, `write`, `capture` and [`seed`] take a request the contract crate's `decode_request`
//! accepted, or one built in code that it would accept; Bind, `reach`, `end`, `write` and [`seed`] refuse a request built in code outside those
//! rules with `malformed_request`.
//!
//! The serving path reaches the daemon through the seam [`Daemon`] alone: a route's open at Bind and one for each entry
//! of a `reach`, with the close of those where the `reach` is refused behind one, and behind an `end` the close of each
//! route it ended; for Find, on the route of each source
//! it searches, the
//! pages of `kernel.read`, the chain lookups of `kernel.chain`, a first for every result it keeps, on version 2
//! with the memories equal to the last of them, and then one for
//! the results the lookup before left `unresolved` behind its first id, so at most one lookup for each kept result, and
//! the reads of the results' heads; for Read a
//! `kernel.chain` of the key and the read of its head by id, and where a head's read returns a complete page with
//! no row a further `kernel.chain` and the read of a head that moved, then a last `kernel.chain`: at most three
//! lookups and two reads. A `write` sends `kernel.commit`: a `put` once, and a `correct` and a `retire` up to three times,
//! two of which ask for a receipt alone, beside the calls of at most two Reads. A `kernel.read` of no object goes ahead of
//! each `write` that the binding allows and that was not shed, which tells whether its memory is on. A Find of
//! `host_references` reads its pages of `kernel.read` ahead of the memory's, and once its results by id behind them. The
//! daemon tests at most 8,192 live records of the route for a page, those of every domain, so these pages grow in number
//! with the workspace's memory as well as with the references, and those of the memory with both. A
//! `refer` and a `retire` of that source send one `kernel.commit` and no Read. A `capture` takes at most one step of the
//! capture queue, on the route of Bind's own workspace. No path calls the
//! daemon's batch eligibility
//! method, which tells a foreign or hidden id from an unwritten one. [`Wire`] is the seam over the internal client.
//!
//! # What a binding reaches
//!
//! A binding reaches its own workspace under the source `memory`, where Bind's `sources` lists it, and on version 2 each
//! workspace that its one `reach` mapped, under the alias the host chose. Each has a route of its own, and all of them
//! share the one connection that Bind opened. On version 2 each route names the binding's principal, so it is served the
//! records that this principal alone reads beside those that every principal of the workspace reads, and an answer says of
//! each record of memory which of the two it is, who wrote it and whom it applies to, as stored; on version 1 no route
//! names one, a result says none of it, and a Read says that the workspace reads the record. The aliases live in the
//! gateway's process, each until an `end` names it, and end with the binding. A source that an `end` named is as one that
//! Bind did not list. A Find
//! or a Read of any other source answers `denied` from the gateway's own state, but for a Find of `host_records` on a
//! binding whose Bind listed it and allows Find, which has no route, and, on version 2, for a Find of `host_references`
//! that Bind allows, which reads rows of the principal's own on Bind's route. The tool mode serves neither source. No member of
//! a Find or a Read changes the
//! map: the source's name selects within it. A code that a call on an alias's route gets because that route ended makes
//! its source `unavailable`, and the gateway serves on; the end of the connection, and of Bind's own route, marks the
//! daemon lost, and so does the end of the connection that a `reach`, or the close behind an `end`, meets or causes.
//!
//! # What Read serves
//!
//! Read reads the head of the key's chain before it compares keys or revisions, so a key that the lookup resolves to
//! a head the binding may not see answers `missing` as an unwritten key does, whatever revision it holds, except on a
//! damaged store: where a scope or record that the lookup or the head's read goes through does not load (the head's
//! read goes through the project terms of every scope of the store), that call can fail, and Read then answers
//! `unavailable`; one whose record moves twice to another live head while one Read works can answer `unavailable`. A
//! memory of the class `sensitive` is read as any other memory of the workspace, as the plugins' explicit search serves
//! it: the provenance's label is the caution the lookup that resolved the key read for its head, the class adds none of
//! its own, and the provenance holds no member for it. The surface hides the class `secret` and a memory the store
//! marks `rejected`, `contradicted` or `quarantined`.
//!
//! A rationale is answered as the daemon serves it, with the secrets masked that its build knows, but for one case: a
//! JSON object whose member `source` is the string `memory_capture`, the record that the product's capture keeps of a
//! memory, with ids of the session, the message and other memories. Read answers what was said: the record's `lead` and `quote`, each where it decodes as a string,
//! joined by ` […] ` where both do, and the empty string where neither does. The mark is the gateway's and no word of
//! the message. Find counts the terms it takes from a query in the summary and that same text. A record that is no whole
//! JSON object, as one that the store's redaction cut short, is answered and matched as served, with the ids ahead of
//! the cut.
//!
//! The daemon's matching page tests the record as it serves it and, beside it, what was said in it, so it serves every
//! row whose answered text holds a term. The served record holds words the answered text does not: a row
//! can be read and counted against the scan bound for a word of the record alone; it is then no result, and beside
//! other words it counts without that one, so a Find of such a word can read further pages before it settles, up to
//! its bound or its deadline.
//!
//! Four residuals stand:
//!
//! - A head the lookup reports as not live, at a revision outside the contract's range, or live under a current
//!   key outside a key's 1 to 512 bytes, is answered `missing` from the lookup alone, with no read of the head;
//!   only a head the lookup reports as live, under a current key of a key's length and at a revision of the
//!   contract, is read.
//! - On a store whose scopes and records load, a key never written, a key of another workspace and a key of
//!   the binding's own workspace that the lookup resolves to a hidden head answer equal in every field, and the count
//!   of daemon calls behind them is not: one call for the first two, three for the third (the lookup, the read, a
//!   second lookup), and five where its head moves once during the Read. That difference in calls concerns records of
//!   the binding's own workspace alone; what time can tell of other workspaces stands in the contract's section on
//!   timing.
//! - A key that the lookup answers `unresolved` in the binding's own workspace (its hop bound, its row total or
//!   its reply's byte cap) answers `unavailable` whether its head is hidden or not, since the lookup's answer is
//!   decided ahead of the head's read. The backward step counts rows the binding may not see, so a visible record
//!   with enough hidden predecessors could answer `unavailable`; it takes tens of thousands of such rows and stays
//!   inside the binding's own workspace.
//! - On a damaged store a key under a scope whose stored terms do not load can fail the lookup, and Read then answers
//!   `unavailable`, where a key never written answers `missing`; the contract's sixth exception under what no answer
//!   reveals names it.
//!
//! # Runtime and connections
//!
//! What this section says of a [`seed`] call holds for a [`RecordErase::send`], a [`MemoryOrder::send`], a
//! [`WorkspaceShow::send`], a [`WorkspaceExport::send`] and a [`WorkspaceImport::send`] too. A
//! Bind or a [`seed`] call that goes
//! on to the connection, and a [`Gateway::close`] of a bound gateway, run on a
//! Tokio runtime with its I/O and time drivers enabled, and panic outside one. The connect needs the runtime from
//! its first step, which waits under a deadline, so this holds also where no connection file stands and the call
//! ends in `daemon_unreachable`. A refusal decided before the connection, and closing an unbound
//! gateway, need none. A `reach` that goes on to a route's open needs the runtime too, and so does
//! [`Gateway::close_ended`] where an `end` left it a route. A successful Bind starts its
//! client's tasks on the runtime that polled it, which must keep
//! running until the binding is closed or dropped. Where it stops first, those tasks end with it and no request
//! is served, while the client's bridge thread, which holds the connection's rings, can park again with nothing to
//! wake it: the daemon may then keep the connection taken until the gateway is dropped, and [`Gateway::binding`]
//! still answers.
//!
//! Find, Read, `write` and `capture` calls through [`Wire`] panic outside a Tokio runtime with its time driver enabled.
//!
//! Each Bind and each [`seed`] call whose connect the daemon admits takes one of the daemon's connections from its
//! authenticated connect, ahead of the route's open, and a bound gateway keeps it until [`Gateway::close`] or its
//! drop, whatever a `reach` maps, or until [`Gateway::close_ended`] behind an `end` of the whole binding. Closing a bound
//! gateway, dropping one, the return of a Bind refused behind its
//! connect, and the return of
//! a seed start the connection's end, which the daemon completes on its own side
//! afterwards. So does a Bind or a seed that is dropped before it returns: the internal client's connect, dropped
//! at any of its suspensions, retires what it set up, and so does the client it returned, in its drop, so the daemon
//! releases the connection. A `reach` that is dropped before it returns maps nothing, and the routes it had opened, at
//! most 16, stay on the binding's connection until the next `reach` closes them, ahead of its first open,
//! [`Gateway::close_ended`] does behind an `end`, or that connection ends. The daemon
//! admits a bounded number of connections, shared with the plugins' clients and retiring none for idleness. A Bind
//! or a [`seed`] call whose connect the internal client answers `setup_failed`, as it does as a rule while the
//! daemon has no connection to give, and also where this process fails to set the connection up behind the daemon's
//! grant (for example an event descriptor, the bridge thread or the ring's attach), starts the connect again after a
//! pause while [`BUSY_WINDOW`] has not passed since its first attempt started. A daemon without one waits a second
//! for it by itself, so its answer comes behind the window and no second attempt follows. The call returns `daemon_busy` where every attempt that
//! started inside the window was busy, and `daemon_unreachable` at once for an attempt that fails otherwise, one
//! that runs past the internal client's time limit for a connect among them, at whatever step of the connect; an
//! attempt that started inside the window and is given a connection goes on to the route's open, also where it
//! ends behind the window. [`SeedLine::seed`] connects once: a connect that fails before the publication it read
//! is accepted, where the discovery fails or the publication names another setup socket, is rejected with
//! `seeding_publication_foreign`, and any other failed connect is refused with `daemon_unreachable` at once.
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
//! `directory_unresolved` where the root differs. A swap that comes and goes between the two resolutions, and a
//! difference between the daemon's view of the file system and the gateway's, are told by the daemon itself: behind
//! each route's open the gateway sends one `kernel.project.show`, which the daemon answers with `project_mismatch`
//! where the root it resolved is not, byte for byte, the root the gateway named, and the route is then closed and
//! refused, with `directory_unresolved` for a mapped root and `reserved_path_present` for an unmapped one. The daemon
//! holds its resolution since the open and resolves again for no request, so a route that passed is the named
//! project's for every Find, Read, `write` and `capture` on it.
//!
//! What remains is a daemon whose Kernel store is not open when the route opens: it answers that read `unavailable`
//! ahead of the comparison, Bind still binds, as the contract says of such a daemon, and the route stands unchecked for
//! as long as it stands. A read behind the open that fails, or whose answer is neither of those states nor the
//! comparison's, closes the route, and the Bind answers `daemon_unreachable`. On an unchecked route whose root the daemon
//! resolved elsewhere, once the store has opened, a
//! version 2
//! binding's source answers `unavailable` where a page of it holds a row, since the gateway tells a shared record and a
//! principal's own by its own root; a page with none reads as one of a workspace with no record; a `put` is stored in
//! the project that the daemon resolved and answers `written`, as a `refer` is, and a `correct` or a `retire` answers from
//! that project's state.
//! For an
//! unmapped root it would take a directory `/proc/eidnara-workspace/<hex64>`, which neither a lookup nor a
//! `mkdir` can reach where `/proc` is the process file system. What remains for it is a machine with no process
//! file system at `/proc`, where something appears at `/proc/eidnara-workspace` between the gateway's probe and
//! the daemon's own resolution, or a process with mount rights in the daemon's namespace that covers `/proc`.
//! The gateway probes before the open and again behind it, and the daemon's answer to the read behind the open tells a
//! path that comes and goes inside the window; the same holds for every [`seed`], [`RecordErase::send`], [`MemoryOrder::send`],
//! [`WorkspaceShow::send`], [`WorkspaceExport::send`] and [`WorkspaceImport::send`] call, and for each
//! entry of a `reach`, whose
//! roots are all resolved ahead of its first open and each once more behind its own. The probe speaks for the daemon only
//! where both processes see
//! one filesystem. The cure for the residual of a store that is not open, which a later release may take, is the daemon
//! refusing at the route's open a root that it resolved elsewhere than its caller did.

#![forbid(unsafe_code)]
// The library writes no log line: no print or debug macro, and no call of a standard stream or of the host's log
// writer (`clippy.toml`), passes the repository's clippy run.
#![deny(
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::dbg_macro,
    clippy::disallowed_methods
)]

mod capture;
mod delete;
mod erase;
mod export;
mod find;
mod identity;
mod import;
mod memory_file;
mod read;
mod route;
mod seed;
mod serve;
mod show;
mod tools;
mod write;

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;

use portable_contract::{
    BindAnswer, BindBody, BindRequest, BindingScope, CONTRACT_VERSION, CONTRACT_VERSION_2,
    Capability, CaptureAnswer, CaptureBody, CaptureForm, CaptureOutcome, CaptureRequest, Coverage,
    EndAnswer, EndBody, EndOutcome, EndRequest, FindAnswer, FindBody, FindRequest,
    HOST_RECORDS_SOURCE, HOST_REFERENCES_SOURCE, Label, Malformed, OfferForm, Operation,
    ReachAnswer, ReachBody, ReachOutcome, ReachRequest, ReadAnswer, ReadBody, ReadOutcome,
    ReadRequest, Refusal, Request, Retention, SERVED_VERSIONS, SourceReport, Unsupported,
    UnsupportedReason, WriteAnswer, WriteBody, WriteForm, WriteOutcome, WriteRequest,
    choose_version, has_host_prefix,
};
use subtle::ConstantTimeEq as _;

pub use capture::LEASE_MS;
pub use delete::{MemoryAct, MemoryOrder, Settled};
pub use erase::RecordErase;
pub use export::{EXPORT_BOUNDS, Exported, LeftOut, WorkspaceExport};
pub use find::{DEFAULT_SCAN_BOUND, Received, said};
pub use identity::{RESERVED_PATH, internal_session, unmapped_root};
pub use import::{Imported, WorkspaceImport};
pub use memory_file::{Revision, RevisionState};
#[cfg(feature = "test-support")]
pub use route::HARNESS;
pub use route::{
    BUSY_WINDOW, Best, CallFailed, CaptureStep, Cause, Commit, Daemon, HandedIn, Matching,
    NextPage, Route, Rows, Unreachable, Wire,
};
pub use seed::{
    FOREIGN_PUBLICATION, Intent, NO_MARKER, SEEDING_MARKER, SeedError, SeedLine, SeedMemory,
    SeedStanding, SeedStatement, Written, seed, seed_as,
};
pub use serve::{ANOTHER_BUILD, Arrival, Ingress, Served, serve, serve_arrivals};
pub use show::{Shown, WorkspaceShow};
pub use tools::{ToolLaunch, serve_tools};

use find::{Budget, Clock, Met, Source};
use identity::Identity;
use route::NotOpened;

/// The source of the memory of Bind's own workspace, the one source a build of release 1 serves.
pub const MEMORY_SOURCE: &str = "memory";

const MEMORY_DOMAIN: &str = "memory";

const AVAILABLE: &str = "available";

/// The operations the build serves on [`MEMORY_SOURCE`]. An alias has the first two alone. A `write` has a rule of its
/// own, [`Binding::write_source`].
const SERVED_OPERATIONS: [Operation; 3] = [Operation::Find, Operation::Read, Operation::Capture];

/// The word of Bind's `operations` by which a host allows a binding its one `reach`.
const REACH: &str = "reach";

/// The word of Bind's `operations` by which a host allows a binding its `end`s.
const END: &str = "end";

/// The word of Bind's `operations` by which a host allows a binding model work that the host runs.
const INFER: &str = "infer";

/// The word of Bind's `operations` by which a host asks to be told, in the member `moved` of a later Find's or Read's
/// answer, of each pair that the binding was answered `content` for and that has moved (prototype of the outside
/// seat h572; the word is the seat's own choice). A binding that does not list it is served as before.
const WATCH: &str = "watch";

/// Where a gateway finds its daemon, the paths its identity rules read, and the data root that its log names.
#[derive(Debug, Clone)]
pub struct GatewayConfig {
    connection_file: PathBuf,
    reserved_probe: PathBuf,
    home: Option<PathBuf>,
    data_root: Option<String>,
    #[cfg(feature = "test-support")]
    between_resolutions: Option<Hook>,
    #[cfg(feature = "test-support")]
    behind_the_latch: Option<Hook>,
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
            data_root: None,
            #[cfg(feature = "test-support")]
            between_resolutions: None,
            #[cfg(feature = "test-support")]
            behind_the_latch: None,
        }
    }

    /// The same configuration with `data_root`, the directory whose memory the gateway serves, which its log
    /// names on the line of a bound Bind and on that of a tool launch, lossily where the path is not UTF-8.
    pub fn with_data_root(self, data_root: &Path) -> Self {
        let data_root = Some(data_root.to_string_lossy().into_owned());
        Self { data_root, ..self }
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

    /// The same configuration running `hook` once the seeding mode has found its marker, before it connects, and
    /// once more behind the judgment of the publication its connect read, before the dial, so a test can change the
    /// marked root's publication ahead of that one read and behind it.
    #[cfg(feature = "test-support")]
    pub fn with_behind_the_latch(self, hook: impl Fn() + Send + Sync + 'static) -> Self {
        Self {
            behind_the_latch: Some(Hook(std::sync::Arc::new(hook))),
            ..self
        }
    }

    /// Runs the test's step of the seeding mode's latch, where one is set.
    fn behind_the_latch(&self) {
        #[cfg(feature = "test-support")]
        if let Some(Hook(hook)) = &self.behind_the_latch {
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

/// The binding a Bind grants: one workspace, as one principal, served what both the host and the build allow, and the
/// workspaces that its one `reach` mapped.
pub struct Binding<D: Daemon = Wire> {
    handle: String,
    version: u32,
    scope: BindingScope,
    host_session: String,
    /// The names Bind's `sources` listed, of which the tool mode keeps `memory` alone, less each that an `end` named.
    sources: Vec<String>,
    /// The operations the host allowed and the build serves on this binding: Find and Read on every source it reaches, and
    /// Capture, which a binding of version 2 with `infer` alone has, on [`MEMORY_SOURCE`].
    served: Vec<Operation>,
    /// Whether Bind's `operations` listed `reach`.
    lists_reach: bool,
    /// Whether Bind's `operations` listed `end`.
    lists_end: bool,
    /// Whether Bind's `operations` listed `write`.
    lists_write: bool,
    /// Whether Bind's `operations` listed `watch`.
    lists_watch: bool,
    project_root: PathBuf,
    memory: Reached<D::Route>,
    /// Each alias that the binding's one `reach` mapped and no `end` named, with what it reaches; `None` until a `reach`
    /// answers `reached`.
    reached: Option<Vec<(String, Reached<D::Route>)>>,
    /// The routes of a `reach` that has not answered, one that was dropped among them.
    opening: Vec<D::Route>,
}

/// The memory of one workspace as a binding reaches it: its route, and the scope of its shared rows, as
/// [`Source::shared_scope`] holds it.
struct Reached<R> {
    route: R,
    shared_scope: Option<String>,
}

impl<R> Reached<R> {
    /// The memory at `root` that `route`, opened for `identity`, reaches.
    fn of(route: R, root: &Path, identity: &Identity<'_>) -> Self {
        let names_principal = identity.route_principal().is_some();
        Self {
            route,
            shared_scope: names_principal.then(|| identity::shared_scope(root)),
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

    /// The root of Bind's own workspace, the source `memory`, as the gateway resolved and sent it when the binding's route
    /// opened; an alias's rows stand under the root of its own workspace. The daemon's scope id for the rows of `memory`
    /// is `project:` followed by the SHA-256 of the root the daemon resolves from it, which is this
    /// path's bytes while the daemon sees the file system as the gateway does; the crate's section on the resolution
    /// window names where the two can differ.
    pub fn project_root(&self) -> &Path {
        &self.project_root
    }

    /// Whether the binding serves `operation` on `source`: the binding reaches the source, the host allowed the
    /// operation, and the build serves it. A `write` is served on a binding of version 2 alone, and of [`MEMORY_SOURCE`]
    /// and [`HOST_REFERENCES_SOURCE`] alone, each in its own forms.
    pub fn allows(&self, source: &str, operation: Operation) -> bool {
        // [`HOST_RECORDS_SOURCE`] has no route.
        self.source(source, operation).is_some()
            || operation == Operation::Write && self.write_source(source).is_some()
            || source == HOST_REFERENCES_SOURCE
                && operation == Operation::Find
                && self.references_to_find().is_some()
            || source == HOST_RECORDS_SOURCE
                && operation == Operation::Find
                && self.served.contains(&operation)
                && self.lists(source)
    }

    /// The source of memory `name`, where the binding serves `operation` on it.
    fn source<'a>(&'a self, name: &'a str, operation: Operation) -> Option<Source<'a, D::Route>> {
        let is_own = name == MEMORY_SOURCE;
        if !self.served.contains(&operation) || operation == Operation::Capture && !is_own {
            return None;
        }
        self.memory_of(name)
    }

    /// The source `name`, where the binding takes a `write` of it, by its own fields: it is of version 2, Bind listed
    /// `write`, and the source is [`MEMORY_SOURCE`] as the binding lists it, and so no alias, or the references.
    fn write_source<'a>(&'a self, name: &'a str) -> Option<Source<'a, D::Route>> {
        let serves_write = self.version == CONTRACT_VERSION_2 && self.lists_write;
        match name {
            _ if !serves_write => None,
            MEMORY_SOURCE => self.memory_of(name),
            HOST_REFERENCES_SOURCE => self.references(),
            _ => None,
        }
    }

    /// [`HOST_REFERENCES_SOURCE`], where the binding is of version 2 and lists it: rows of the principal's own that Bind's
    /// own route reads.
    fn references(&self) -> Option<Source<'_, D::Route>> {
        let is_reached = self.version == CONTRACT_VERSION_2 && self.lists(HOST_REFERENCES_SOURCE);
        is_reached.then_some(Source {
            name: HOST_REFERENCES_SOURCE,
            route: &self.memory.route,
            is_own: true,
            shared_scope: self.memory.shared_scope.as_deref(),
        })
    }

    /// The references, where the binding serves Find.
    fn references_to_find(&self) -> Option<Source<'_, D::Route>> {
        self.references()
            .filter(|_| self.served.contains(&Operation::Find))
    }

    /// The source of memory `name`, where the binding reaches it.
    fn memory_of<'a>(&'a self, name: &'a str) -> Option<Source<'a, D::Route>> {
        let is_own = name == MEMORY_SOURCE;
        let memory = if is_own {
            self.lists(name).then_some(&self.memory)
        } else {
            let mut reached = self.reached.iter().flatten();
            reached.find_map(|(alias, memory)| (alias == name).then_some(memory))
        }?;
        Some(Source {
            name,
            route: &memory.route,
            is_own,
            shared_scope: memory.shared_scope.as_deref(),
        })
    }

    /// Whether the binding holds `name` among its `sources`.
    fn lists(&self, name: &str) -> bool {
        self.sources.iter().any(|source| source == name)
    }

    /// [`capture::unkept`] of the class that Bind's answer names for each source that a part of `form` states: none for one
    /// that Bind's `sources` does not list and for one that no capability does, as an alias.
    fn unkept(&self, form: &CaptureForm) -> Option<CaptureBody> {
        let CaptureForm::Offer(OfferForm { parts }) = form else {
            return None;
        };
        let class = |name: &String| {
            let mut served = capabilities(self.version).into_iter();
            let own = served.find(|of| of.source == *name && self.lists(name))?;
            Some(own.retention_class())
        };
        let named = parts.iter().filter_map(|part| part.source.as_ref());
        capture::unkept(named.map(class))
    }

    /// Whether the binding takes `request`, a `reach` under its handle: it is of version 2, Bind listed `reach`, it lists
    /// each alias, none of which begins `host_`, and no `reach` has mapped it.
    fn takes(&self, request: &ReachRequest) -> bool {
        self.version == CONTRACT_VERSION_2
            && self.lists_reach
            && self.reached.is_none()
            && (request.sources.iter())
                .all(|entry| self.lists(&entry.source) && !has_host_prefix(&entry.source))
    }

    /// Whether `handle` names the binding, compared in a time that tells nothing of where the two differ.
    fn is_named(&self, handle: &str) -> bool {
        self.handle.as_bytes().ct_eq(handle.as_bytes()).into()
    }
}

/// The word a refusal, a coverage, the outcome of a `reach`, an `end`, a `write` or a `capture`, or a Read's outcome
/// other than its content carries on the line.
pub(crate) fn word(value: &impl serde::Serialize) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(word)) => word,
        Ok(value) => value["outcome"].as_str().unwrap_or("unknown").to_owned(),
        Err(_) => "unknown".to_owned(),
    }
}

/// What the build serves by a source's name on a binding of `version`, whatever a request allowed: [`MEMORY_SOURCE`]
/// with Find, Read, Capture and `write`, of which no binding of version 1 has the last two, [`HOST_RECORDS_SOURCE`]
/// with Find over the candidates a request carries, and under version 2 alone [`HOST_REFERENCES_SOURCE`] with Find and
/// `write`. No capability lists an alias, `reach`, `end` or `infer`, nor an
/// operation that this build does not serve. Under version 2 each capability
/// names its retention class, a constant of the build; version 1 has
/// no such member. The two versions list the same sources with `candidates`.
pub(crate) fn capabilities(version: u32) -> Vec<Capability> {
    let class = |class| (version == CONTRACT_VERSION_2).then_some(class);
    let mut capabilities = vec![
        Capability {
            source: MEMORY_SOURCE.to_owned(),
            operations: [&SERVED_OPERATIONS[..], &[Operation::Write]].concat(),
            candidates: false,
            retention: class(Retention::Durable),
        },
        Capability {
            source: HOST_RECORDS_SOURCE.to_owned(),
            operations: vec![Operation::Find],
            candidates: true,
            retention: class(Retention::Transient),
        },
    ];
    if version == CONTRACT_VERSION_2 {
        capabilities.push(Capability {
            source: HOST_REFERENCES_SOURCE.to_owned(),
            operations: vec![Operation::Find, Operation::Write],
            candidates: false,
            retention: Some(Retention::Reference),
        });
    }
    capabilities
}

/// The ranges step of a Find's `candidates`: absent, or each entry names a source that takes candidates and the Find
/// asks one that does.
fn takes_candidates(version: u32, request: &FindRequest) -> bool {
    let Some(entries) = &request.candidates else {
        return true;
    };
    let served = capabilities(version);
    let takes = |source: &String| {
        (served.iter()).any(|capability| capability.candidates && capability.source == *source)
    };
    request.sources.iter().any(takes) && entries.iter().all(|entry| takes(&entry.source))
}

/// A gateway: one daemon, reached through the seam `D`, and at most one binding.
pub struct Gateway<D: Daemon = Wire> {
    config: GatewayConfig,
    daemon: D,
    clock: Clock,
    scan_bound: usize,
    binding: Option<Binding<D>>,
    /// An `end` has ended the gateway's binding, so it takes no other.
    is_over: bool,
    /// Whether the next Bind keeps no source but [`MEMORY_SOURCE`], whatever sources it lists, and lists that capability
    /// alone: [`serve_tools`] sets it for its launch's Bind, and each Bind takes it, a refused one too.
    binds_memory_alone: bool,
    /// The routes that an `end` ended, until [`Gateway::close_ended`] has closed each.
    ended: Vec<D::Route>,
    met: Met,
    /// The gateway's log has named the daemon's other build, which it does once.
    named_another_build: bool,
    /// The pairs that the binding was answered `content` for and that no later answer has named as moved, the oldest
    /// first, at most [`HELD_MOST`] (prototype of the outside seat h572).
    held: Vec<Held>,
    /// The state of the store at which every pair of `held` was last seen to stand.
    held_at: u64,
    /// How many pages the gateway had read when it last looked for moved pairs.
    held_pages: u64,
    /// The pairs forgotten at the bound since the last answer that could name them.
    unwatched: Vec<Held>,
}

/// The most pairs a gateway remembers for its binding; the oldest is forgotten first, and is then told of by no answer.
const HELD_MOST: usize = 256;

/// A pair that the binding was answered `content` for, and the label of that answer.
struct Held {
    source: String,
    key: String,
    revision: u64,
    label: Option<Label>,
}

/// One entry of an answer's `moved` member: a pair that the binding was answered `content` for, with what has become
/// of it. `changed`, beside the pair that a Read would name, and `missing` are what a Read of it would answer now.
/// `content` says that a Read would answer its content under another label than the binding was answered, the one
/// beside it, or under none where none stands beside it. `unwatched` says that the gateway has forgotten the pair at
/// its bound, so no later answer tells of it. An entry holds no text.
#[derive(Debug, serde::Serialize)]
pub(crate) struct Moved {
    source: String,
    key: String,
    revision: u64,
    outcome: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    current: Option<Pair>,
    #[serde(skip_serializing_if = "Option::is_none")]
    label: Option<Label>,
}

#[derive(Debug, serde::Serialize)]
struct Pair {
    key: String,
    revision: u64,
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

    /// Ends the binding's connection, and with it every route of the binding.
    ///
    /// # Panics
    ///
    /// Panics where a binding's client is closed outside a Tokio runtime with its I/O and time drivers.
    pub async fn close(self) {
        // Behind an `end` of the binding whose routes still wait, each of them holds the connection.
        let route = self.binding.map(|binding| binding.memory.route);
        if let Some(route) = route.or_else(|| self.ended.into_iter().next()) {
            route.close().await;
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
            is_over: false,
            binds_memory_alone: false,
            ended: Vec::new(),
            met: Met::default(),
            named_another_build: false,
            held: Vec::new(),
            held_at: 0,
            held_pages: 0,
            unwatched: Vec::new(),
        }
    }

    /// Remembers that the binding `handle` was answered `content` for the pair under `label`, in the place of an
    /// earlier pair of its key, where its Bind listed `watch`. The pair that the bound pushes out is kept for the
    /// next answer to name as `unwatched`.
    pub(crate) fn hold(
        &mut self,
        handle: &str,
        source: &str,
        key: &str,
        revision: u64,
        label: Option<Label>,
    ) {
        if !self.watches(handle) {
            return;
        }
        let was_empty = self.held.is_empty();
        self.forget(source, key);
        self.held.push(Held {
            source: source.to_owned(),
            key: key.to_owned(),
            revision,
            label,
        });
        if self.held.len() > HELD_MOST {
            let oldest = self.held.remove(0);
            self.unwatched.push(oldest);
        }
        if was_empty {
            // The pair's head was read by the last page, at the state that page named.
            self.held_at = self.met.tip.load(Ordering::Relaxed);
        }
    }

    /// Whether `handle` is the binding's and its Bind listed `watch`.
    fn watches(&self, handle: &str) -> bool {
        self.binding(handle)
            .is_ok_and(|binding| binding.lists_watch)
    }

    /// Forgets the pair of `key`, of which the answer to a Read of that key has just told.
    pub(crate) fn forget(&mut self, source: &str, key: &str) {
        self.held
            .retain(|held| !(held.source == source && held.key == key));
    }

    /// The remembered pairs that a Read would now answer `changed` or `missing`, each of which is then forgotten, for
    /// the answer to a request of the binding `handle` that was received at `received` with `deadline_ms`.
    ///
    /// Nothing is asked of the daemon while the state that the last page named, which the request's own reads have
    /// just brought up to date, is the one at which the pairs were last seen to stand: no commit has landed since,
    /// and the route is served as it was. Where it is another, each
    /// 64 remembered pairs of a source take one chain lookup and one read of their heads ([`read::standing`]), within
    /// what is left of the request's own budget. A pair that got no verdict stays remembered and is judged again with
    /// the next answer; a pair of a source that the binding no longer reads is forgotten and not named. A request
    /// whose own work read no page, as a Find with no term or a Read that a lookup alone answers, is followed by one
    /// read of no row, which names the store's state.
    pub(crate) async fn moved(
        &mut self,
        handle: &str,
        received: std::time::Instant,
        deadline_ms: u32,
    ) -> Vec<Moved> {
        let read_no_page = self.met.pages.load(Ordering::Relaxed) == self.held_pages;
        let mut moved = self
            .judged_again(handle, received, deadline_ms, read_no_page)
            .await;
        self.held_pages = self.met.pages.load(Ordering::Relaxed);
        moved.extend(self.unwatched.drain(..).map(|held| Moved {
            source: held.source,
            key: held.key,
            revision: held.revision,
            outcome: "unwatched",
            current: None,
            label: None,
        }));
        moved
    }

    async fn judged_again(
        &mut self,
        handle: &str,
        received: std::time::Instant,
        deadline_ms: u32,
        read_no_page: bool,
    ) -> Vec<Moved> {
        if self.held.is_empty() {
            return Vec::new();
        }
        // The calls below are the gateway's own and no part of the request: what they meet of the daemon, a lost
        // connection among it, marks nothing, so the request's answer and the gateway's next one stand as without
        // them.
        let marks = Met::default();
        let Some(budget) = Budget::starting(received, deadline_ms, &self.clock, &marks) else {
            return Vec::new();
        };
        let Ok(binding) = self.binding(handle) else {
            return Vec::new();
        };
        let mut tip = self.met.tip.load(Ordering::Relaxed);
        if read_no_page {
            let Some(source) = binding.source(&self.held[0].source, Operation::Read) else {
                return Vec::new();
            };
            let nothing = route::Rows::Objects {
                ids: &[],
                as_of: None,
            };
            let Ok(Some(_)) = find::page(&self.daemon, &source, &budget, nothing).await else {
                return Vec::new();
            };
            tip = marks.tip.load(Ordering::Relaxed);
        }
        if tip == self.held_at {
            return Vec::new();
        }
        // One verdict for each remembered pair, in the order of `held`: `Err` where its source is no longer read.
        let mut verdicts: Vec<Option<Result<read::Standing, ()>>> =
            self.held.iter().map(|_| None).collect();
        let mut oldest: Option<u64> = None;
        let mut names: Vec<&str> = self.held.iter().map(|held| held.source.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        for name in names {
            let places: Vec<usize> = (0..self.held.len())
                .filter(|at| self.held[*at].source == name)
                .collect();
            let Some(source) = binding.source(name, Operation::Read) else {
                for at in places {
                    verdicts[at] = Some(Err(()));
                }
                continue;
            };
            let pairs: Vec<(&str, u64)> = (places.iter())
                .map(|at| (self.held[*at].key.as_str(), self.held[*at].revision))
                .collect();
            let (standings, seen) = read::standing(&self.daemon, &source, &budget, &pairs).await;
            if let Some(seen) = seen {
                oldest = Some(oldest.map_or(seen, |at| at.min(seen)));
            }
            for (at, standing) in places.into_iter().zip(standings) {
                verdicts[at] = standing.map(Ok);
            }
        }
        let is_whole = verdicts.iter().all(Option::is_some);
        let mut moved = Vec::new();
        let mut kept = Vec::with_capacity(self.held.len());
        for (held, verdict) in std::mem::take(&mut self.held).into_iter().zip(verdicts) {
            let (outcome, current, label) = match verdict {
                None => {
                    kept.push(held);
                    continue;
                }
                Some(Ok(read::Standing::Current(label))) if label == held.label => {
                    kept.push(held);
                    continue;
                }
                // The pair stands under another label than the binding was answered: it is named once, and stays
                // remembered under the label it has now.
                Some(Ok(read::Standing::Current(label))) => {
                    moved.push(Moved {
                        source: held.source.clone(),
                        key: held.key.clone(),
                        revision: held.revision,
                        outcome: "content",
                        current: None,
                        label,
                    });
                    kept.push(Held { label, ..held });
                    continue;
                }
                Some(Err(())) => continue,
                Some(Ok(read::Standing::Changed { key, revision })) => {
                    ("changed", Some(Pair { key, revision }), None)
                }
                Some(Ok(read::Standing::Missing)) => ("missing", None, None),
            };
            moved.push(Moved {
                source: held.source,
                key: held.key,
                revision: held.revision,
                outcome,
                current,
                label,
            });
        }
        self.held = kept;
        if is_whole {
            self.held_at = oldest.unwrap_or(tip);
        }
        moved
    }

    /// An unbound gateway that reaches the daemon through `daemon`, so a test can script the daemon's answers.
    #[cfg(feature = "test-support")]
    pub fn with_daemon(config: GatewayConfig, daemon: D) -> Self {
        Self::on(config, daemon)
    }

    /// The same gateway measuring its deadlines on `clock`, so a test can make time pass as a call takes it. The
    /// instants a caller passes in [`Received`], to [`Gateway::read`] and to [`Gateway::write`] are then instants of `clock`.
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

    /// The same gateway with a scan bound of `rows` rows of one source's memory whose served or answered text holds a
    /// term a Find takes from its query: the scan of each source, by itself, counts at most `rows` of them,
    /// in serving order, and stops at the next one, with the gap `scan_bound` unless it holds `limit` rows that each
    /// hold every such term, in the summary and the answered rationale together, and that next row is of an
    /// older commit than each of them. Rows of other kinds and rows whose revision, source kind, lineage or served text
    /// is past its bound do not count; a row counts whatever its key. The references of a Find are counted by themselves, each
    /// that holds a term of the query, and the next one behind `rows` of them sets the gap. The bound is no promise about time.
    pub fn with_scan_bound(self, rows: usize) -> Self {
        Self {
            scan_bound: rows,
            ..self
        }
    }

    /// Answers a Bind request with a binding or with one refusal, checked in the contract's order:
    /// `malformed_request` for a request the contract's decoder would refuse, and for one that would bind version 2 with a
    /// NUL in its principal, `already_bound`, `unsupported_version`,
    /// `directory_unresolved` or `reserved_path_present`, `daemon_unreachable` or `daemon_busy`.
    ///
    /// Bind writes nothing. A refused Bind leaves the gateway as it was, so a second Bind leaves the first binding
    /// serving, and an unbound gateway stays open to another Bind. One whose binding an `end` has ended takes no other.
    ///
    /// # Panics
    ///
    /// Panics when the operating system's random source fails, since no handle can then be made, and where a Bind
    /// that goes on to the connection, whether or not a daemon answers there, runs outside a Tokio runtime with its
    /// I/O and time drivers.
    #[must_use = "the answer carries the binding's only handle"]
    pub async fn bind(&mut self, request: &BindRequest) -> BindAnswer {
        self.bind_with_cause(request, &mut None).await
    }

    /// [`Gateway::bind`] for a caller that logs: `cause` holds behind it why the Bind answered `daemon_unreachable`,
    /// and `None` under any other answer.
    pub(crate) async fn bind_with_cause(
        &mut self,
        request: &BindRequest,
        cause: &mut Option<Cause>,
    ) -> BindAnswer {
        *cause = None;
        let binds_memory_alone = std::mem::take(&mut self.binds_memory_alone);
        let refused = |refusal, versions| BindAnswer {
            request_id: Some(request.request_id.clone()),
            body: BindBody::Refused { refusal, versions },
        };
        let version = choose_version(&request.versions, SERVED_VERSIONS);
        let identity = if version == Some(CONTRACT_VERSION_2) {
            Identity::named(request)
        } else {
            Identity::of(request)
        };
        let identity = match identity {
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
        if self.binding.is_some() || self.is_over {
            return refused(Refusal::AlreadyBound, None);
        }
        let Some(version) = version else {
            return refused(Refusal::UnsupportedVersion, Some(SERVED_VERSIONS.to_vec()));
        };
        let (route, project_root) = match route::open(&self.daemon, &self.config, &identity).await {
            Ok(opened) => opened,
            Err((refusal, why)) => {
                if why == Some(Cause::AnotherBuild) {
                    *self.met.another_build.get_mut() = true;
                }
                *cause = why;
                return refused(refusal, None);
            }
        };
        let lists = |word: &str| request.operations.iter().any(|listed| listed == word);
        let asks_capture = version == CONTRACT_VERSION_2 && request.allows(Operation::Capture);
        let served = (SERVED_OPERATIONS.into_iter())
            .filter(|operation| match operation {
                Operation::Capture => asks_capture && lists(INFER),
                _ => request.allows(*operation),
            })
            .collect();
        let unsupported = (asks_capture && !lists(INFER)).then_some(Unsupported {
            operation: Operation::Capture,
            reason: UnsupportedReason::NeedsInference,
        });
        let handle = identity::new_handle();
        let scope = BindingScope {
            workspace: request.workspace.clone(),
            principal: request.principal.clone(),
        };
        let (mut sources, mut capabilities) = (request.sources.clone(), capabilities(version));
        if binds_memory_alone {
            sources.retain(|source| source == MEMORY_SOURCE);
            capabilities.retain(|capability| capability.source == MEMORY_SOURCE);
        }
        self.binding = Some(Binding {
            handle: handle.clone(),
            version,
            scope: scope.clone(),
            host_session: request.host_session.clone(),
            sources,
            served,
            lists_reach: lists(REACH),
            lists_end: lists(END),
            lists_write: request.allows(Operation::Write),
            lists_watch: lists(WATCH),
            memory: Reached::of(route, &project_root, &identity),
            project_root,
            reached: None,
            opening: Vec::new(),
        });
        BindAnswer {
            request_id: Some(request.request_id.clone()),
            body: BindBody::Bound {
                version,
                handle,
                capabilities,
                unsupported: Vec::from_iter(unsupported),
                scope,
            },
        }
    }

    /// Answers a `reach`, which maps each of its aliases to a workspace, all of them or none, and once for a binding.
    ///
    /// It is checked in the contract's order, with no call to the daemon: `malformed_request` for a request the
    /// contract's decoder would refuse; `denied` for an unknown handle, a `reach` before Bind, and where the binding is
    /// of version 1, its Bind listed no `reach` or not each alias, an entry names a source that begins `host_`, an `end` has
    /// ended one of them, or a `reach` has mapped it; then each entry's
    /// workspace under Bind's rules, with Bind's refusal for the first one that fails, or `malformed_request` for one
    /// that resolves to the root of an entry ahead of it or of Bind's own workspace. A route then opens for each entry on
    /// the binding's connection. Where one does not open, or its root moved behind the open, each route this call opened
    /// is closed and the answer is Bind's word for it.
    ///
    /// A `reach` that is denied or refused changes nothing, and a refused one leaves the binding open to another, unless
    /// an open or a close finds the connection ended: that marks the gateway lost, as a Find that finds it does. The trusted
    /// host alone sends a `reach`: the gateway checks its handle and its aliases and not who sent it. The
    /// daemon reads the configuration that turns memory off for a workspace as its route opens, and at no later time. An
    /// operator's archive of the workspace reaches a route that stands.
    ///
    /// # Panics
    ///
    /// A `reach` that goes on to a route's open panics outside a Tokio runtime with its I/O and time drivers.
    #[must_use = "only the answer tells whether the aliases are mapped"]
    pub async fn reach(&mut self, request: &ReachRequest) -> ReachAnswer {
        if let Err(Malformed { request_id }) = identity::decodes(&Request::Reach(request.clone())) {
            let refusal = Refusal::MalformedRequest;
            let body = ReachBody::Refused { refusal };
            return ReachAnswer { request_id, body };
        }
        self.reach_with_cause(request, &mut None).await
    }

    /// [`Gateway::reach`] of a request that decoded, for a caller that logs, as [`Gateway::bind_with_cause`] is for Bind.
    pub(crate) async fn reach_with_cause(
        &mut self,
        request: &ReachRequest,
        cause: &mut Option<Cause>,
    ) -> ReachAnswer {
        *cause = None;
        let body = match self.map_aliases(request).await {
            Ok(outcome) => ReachBody::Answered { outcome },
            Err((refusal, why)) => {
                *cause = why;
                ReachBody::Refused { refusal }
            }
        };
        let request_id = Some(request.request_id.clone());
        ReachAnswer { request_id, body }
    }

    /// Maps the entries of a `reach` that decodes, as [`Gateway::reach`] states.
    async fn map_aliases(&mut self, request: &ReachRequest) -> Result<ReachOutcome, NotOpened> {
        let binding = (self.binding.as_mut())
            .filter(|binding| binding.is_named(&request.handle) && binding.takes(request));
        let Some(binding) = binding else {
            return Ok(ReachOutcome::Denied);
        };
        let mut entries: Vec<(Identity<'_>, PathBuf)> = Vec::with_capacity(request.sources.len());
        for entry in &request.sources {
            let identity =
                Identity::of_entry(entry, &binding.scope.principal, &binding.host_session);
            let root = (identity.resolved(&self.config)).map_err(|refusal| (refusal, None))?;
            // Compared as bytes, since `Path` equality skips the `.` component of an unmapped root.
            let is_root = |taken: &Path| taken.as_os_str() == root.as_os_str();
            if is_root(&binding.project_root) || entries.iter().any(|(_, taken)| is_root(taken)) {
                return Err((Refusal::MalformedRequest, None));
            }
            entries.push((identity, root));
        }
        let (first, opening) = (&binding.memory.route, &mut binding.opening);
        let (daemon, config, met) = (&self.daemon, &self.config, &self.met);
        // Those of an `end` whose caller has not closed them go ahead of the first open, as a dropped `reach`'s do.
        route::close_all_beside(daemon, met, &mut self.ended).await;
        route::open_all_beside(daemon, config, met, first, &entries, opening).await?;
        let aliases = request.sources.iter().map(|entry| entry.source.clone());
        let opened = binding.opening.drain(..).zip(&entries);
        let reached = opened.map(|(route, (identity, root))| Reached::of(route, root, identity));
        binding.reached = Some(aliases.zip(reached).collect());
        Ok(ReachOutcome::Reached)
    }

    /// Answers an `end` of the binding, or of its one `source`, from the gateway's own state: it changes that state
    /// and answers, with no call to the daemon. The caller sends the answer, and then lets [`Gateway::close_ended`] close
    /// the routes this left.
    ///
    /// It answers `malformed_request` for a request the contract's decoder would refuse, and `denied` for an unknown
    /// handle, an `end` before Bind or behind an `end` of the binding, and where the binding is of version 1 or its Bind
    /// listed no `end`. With a `source` the answer is `ended` whatever stood under the name: the binding lists it no
    /// longer, so a Find and a Read of it, and a `reach` that names it, are `denied`. Without one the handle names no
    /// binding from then on, and the gateway takes no other.
    #[must_use = "only the answer tells whether anything is ended"]
    pub fn end(&mut self, request: &EndRequest) -> EndAnswer {
        if let Err(Malformed { request_id }) = identity::decodes(&Request::End(request.clone())) {
            let refusal = Refusal::MalformedRequest;
            let body = EndBody::Refused { refusal };
            return EndAnswer { request_id, body };
        }
        let binding = (self.binding.as_mut()).filter(|binding| {
            let serves_end = binding.version == CONTRACT_VERSION_2 && binding.lists_end;
            binding.is_named(&request.handle) && serves_end
        });
        let outcome = match (binding, &request.source) {
            (None, _) => EndOutcome::Denied,
            // No route is of a name that the binding does not list, those of a dropped `reach` among them.
            (Some(binding), Some(source)) if !binding.sources.contains(source) => EndOutcome::Ended,
            (Some(binding), Some(source)) => {
                binding.sources.retain(|listed| listed != source);
                // A dropped `reach` may have opened the alias's route, and no later one that names it would close it.
                self.ended.append(&mut binding.opening);
                if let Some(reached) = &mut binding.reached {
                    let ended = reached.extract_if(.., |(alias, _)| alias == source);
                    self.ended.extend(ended.map(|(_, memory)| memory.route));
                }
                EndOutcome::Ended
            }
            (Some(_), None) => {
                self.is_over = true;
                if let Some(binding) = self.binding.take() {
                    // The last goes first, so Bind's own route goes behind the others, those of an earlier `end` too.
                    self.ended.insert(0, binding.memory.route);
                    self.ended.extend(binding.opening);
                    let reached = binding.reached.into_iter().flatten();
                    self.ended.extend(reached.map(|(_, memory)| memory.route));
                }
                EndOutcome::Ended
            }
        };
        let request_id = Some(request.request_id.clone());
        let body = EndBody::Answered { outcome };
        EndAnswer { request_id, body }
    }

    /// Answers a `write` received at `received`, an instant of the gateway's clock. It answers `malformed_request` for a
    /// request the contract's decoder would refuse. An unknown handle, a `write` before
    /// Bind, one that the binding does not take ([`Binding::allows`]), a `refer` of `memory`, and a `put` and a `correct` of
    /// [`HOST_REFERENCES_SOURCE`] answer `denied`, decided from the binding's fields and the form
    /// with no daemon call. A `write` of a binding made while memory was off answers `denied` too, and so does one of a
    /// workspace that is archived, which each `write` asks the daemon ahead of its commit. One whose question fails, or
    /// comes too late to be asked, is `unavailable` and sends no commit.
    ///
    /// Otherwise a `put` adds a record as the memory tool writes one, with the binding's principal as its author, a
    /// `correct` writes the next revision of the pair's record under its source kind, lineage and scope, and a `retire`
    /// retires that record, each by one `kernel.commit` on Bind's own route. A `write` that took effect before in the same
    /// store, under the same workspace identity, principal and `write_id`, answers `written` as it did, and one with other
    /// members, or whose text was
    /// erased since, is refused with `write_id_reused`; both come ahead of what the pair says now. A pair that is not the
    /// head's answers `changed` or `missing`, as a Read of it does. A change that the daemon's policy refuses, one of a
    /// record that capture wrote, and a
    /// `correct` that the commit cannot write as the record's next revision, is refused with `record_protected`.
    /// Everything else answers `unavailable`, behind which the `write` may stand: a spent budget, a call that failed, an
    /// answer that does not establish the commit, and every other refusal of the daemon, as of a text or a principal that
    /// its store does not take.
    ///
    /// Of [`HOST_REFERENCES_SOURCE`] a `refer` keeps the reference and a `retire` takes it out, each by one `kernel.commit`
    /// under an operation key of its own, so the `write_id` tells nothing and each send is judged by what stands: `written`
    /// where the store holds what it asks for, `changed` with the revision that stands, or `missing`. A `refer` whose key or
    /// field, or whose principal's name, the store would mask answers `denied`, and so does one whose key holds a mark of the
    /// store's, which no Find could tell from a masked key. The daemon can work on behind a commit that
    /// overwrote an earlier text, past the deadline too: the answer is then `unavailable`, and the same `write` sent again
    /// tells what stands.
    ///
    /// The one budget is `deadline_ms` from `received`, and what is left of it bounds the daemon's wait to begin the
    /// commit too. The gateway keeps
    /// nothing of the request.
    ///
    /// Two states of the store that this build's own writes do not make are not told apart from a call that failed.
    /// The ids of a new record and of a correction's successor are taken from the `write_id`'s operation key, so they
    /// name the same record at every send. Where a row of the store already holds the id of a `put`'s record, or a
    /// retired or foreign row that of a correction's successor, the answer is `unavailable` at every send and nothing is
    /// written; another `write_id` writes. Where a live record of the same lineage already stands at the id that a
    /// `correct` derives, the daemon folds the corrected record into it: the answer is `unavailable`, the first
    /// record's text leaves the workspace's reads, the correction's text is not kept, and sending the same `correct`
    /// again changes nothing. Both take a holder of the daemon's key who places a row at a digest of 128 bits on purpose.
    /// A third state answers `written`, and not `unavailable`, where a Read of the pair answers `missing`: a `retire`
    /// whose record a person's mark hid between the Read of its pair and its commit takes effect.
    ///
    /// A caller that drops the future this returns gets no answer, and the write may stand all the same: a commit
    /// that was sent is taken back by nothing. It is to be read as `unavailable`.
    ///
    /// # Panics
    ///
    /// A call that a `write` sends through [`Wire`] panics outside a Tokio runtime with its time driver enabled, and a
    /// `refer` or a `retire` of [`HOST_REFERENCES_SOURCE`] where the operating system's random source fails.
    #[must_use = "the answer is the only output of a `write`"]
    pub async fn write(&self, request: &WriteRequest, received: std::time::Instant) -> WriteAnswer {
        if let Err(Malformed { request_id }) = identity::decodes(&Request::Write(request.clone())) {
            let refusal = Refusal::MalformedRequest;
            let body = WriteBody::Refused { refusal };
            return WriteAnswer { request_id, body };
        }
        self.write_decoded(request, received).await
    }

    /// [`Gateway::write`] of a request that decoded, for a caller that decoded it.
    pub(crate) async fn write_decoded(
        &self,
        request: &WriteRequest,
        received: std::time::Instant,
    ) -> WriteAnswer {
        let binding = self.binding(&request.handle).ok();
        // Step 4 denies a form that is none of the source's as it denies a source.
        let is_of_source = match request.form {
            WriteForm::Put(_) | WriteForm::Correct(_) => request.source == MEMORY_SOURCE,
            WriteForm::Refer(_) => request.source == HOST_REFERENCES_SOURCE,
            WriteForm::Retire(_) => true,
        };
        let binding = binding.filter(|_| is_of_source);
        let allowed = binding.and_then(|it| Some((it, it.write_source(&request.source)?)));
        let body = match allowed {
            None => WriteBody::Answered(WriteOutcome::Denied),
            Some((binding, source)) => {
                let writer = write::Writer {
                    source,
                    root: &binding.project_root.to_string_lossy(),
                    principal: &binding.scope.principal,
                };
                let (daemon, clock, met) = (&self.daemon, &self.clock, &self.met);
                write::write(daemon, &writer, clock, met, request, received).await
            }
        };
        let request_id = Some(request.request_id.clone());
        WriteAnswer { request_id, body }
    }

    /// Answers a `capture` received at `received`. An unknown handle, a `capture` before Bind and a binding that does not
    /// serve one answer `denied`, decided from the gateway's own state with no call to the daemon. So is an `offer` with a
    /// part whose `source` is an alias, mapped or not, or one that Bind's `sources` does not list or the build does not serve.
    /// Else an `offer` with a part whose `source` has another class than `durable` in Bind's answer is refused with
    /// `unsupported_use`, decided so too; no part of either is taken in.
    ///
    /// Otherwise each form is at most one step of the daemon's capture queue, on the route of Bind's own workspace, within
    /// the one budget, `deadline_ms` from `received`. An `offer` queues its parts of `user` and of `assistant` as messages
    /// of that role, dated at `received`, and keeps nothing of a part of `tool` or of white space alone; one with no other
    /// part is `accepted` with no call. A `work` answers a lease of the daemon's, with its token as `work_id`, or `idle`
    /// where the daemon gives none out. A `result` is `taken` where the daemon settled the lease with it, whether it hands an
    /// output or an outcome back, and `expired`
    /// where it knows no such lease of this binding's workspace, principal and host session, or, with no call, where
    /// `work_id` has not the form of one. The daemon's `disabled`, its word where capture is turned off, is `denied`,
    /// whatever the form. Such a `denied` stores nothing of an
    /// output, but can end the lease that a `result` names, and a `work` can have finished the commit of an earlier result. A
    /// statement is kept for the binding's principal alone. A
    /// spent budget, a look at the user's file that got no answer in time, a `result` under a lease whose earlier `result` is
    /// still being settled, a full queue, a store that failed, a host session that the daemon still knows under another root of the
    /// workspace, a call that failed and an answer that says none of the above are
    /// `unavailable`.
    ///
    /// # Panics
    ///
    /// As [`Gateway::read`] does.
    #[must_use = "the answer is the only output of a `capture`"]
    pub async fn capture(&self, request: &CaptureRequest, received: Received) -> CaptureAnswer {
        let served = self.binding(&request.handle).ok().and_then(|binding| {
            let source = binding.source(MEMORY_SOURCE, Operation::Capture)?;
            Some((source, binding.unkept(&request.form)))
        });
        let body = match served {
            None => CaptureBody::Answered(CaptureOutcome::Denied),
            Some((_, Some(unkept))) => unkept,
            Some((source, None)) => CaptureBody::Answered(
                capture::capture(
                    &self.daemon,
                    source.route,
                    &self.clock,
                    &self.met,
                    request,
                    received,
                )
                .await,
            ),
        };
        CaptureAnswer {
            request_id: Some(request.request_id.clone()),
            body,
        }
    }

    /// Closes each route that an `end` ended, once its answer is sent. A close that finds or causes the end of the
    /// connection marks the gateway lost, as a Find that finds it does. Where the caller drops this, the routes whose
    /// close had not begun wait for the next call. The one whose close had begun is not awaited again: the client keeps its
    /// frame queued, and that call does not tell whether it was sent.
    ///
    /// # Panics
    ///
    /// With a route to close, outside a Tokio runtime with its I/O and time drivers.
    pub async fn close_ended(&mut self) {
        route::close_all_beside(&self.daemon, &self.met, &mut self.ended).await;
    }

    /// The binding `handle` names. An unknown handle, any handle before a Bind, and one whose binding an `end` has ended
    /// answer [`Denied`]. The lookup
    /// is a synchronous read of the gateway's own state, so it never reaches the daemon.
    pub fn binding(&self, handle: &str) -> Result<&Binding<D>, Denied> {
        self.binding
            .as_ref()
            .filter(|binding| binding.is_named(handle))
            .ok_or(Denied)
    }

    /// Whether the log is to name the daemon's other build now: at the first call behind the mark, and never again.
    pub(crate) fn take_another_build(&mut self) -> bool {
        *self.met.another_build.get_mut() && !std::mem::replace(&mut self.named_another_build, true)
    }

    /// The instant a request is taken up: on the gateway's clock, and as wall time.
    pub(crate) fn received(&self) -> Received {
        Received {
            at: (self.clock)(),
            ..Received::now()
        }
    }

    /// Whether a call, or a close behind an `end`, found the connection, or a call Bind's own route, ended; the end of an
    /// alias's route is no loss of the gateway. [`serve`] takes no line of a lost gateway, and a caller that takes its
    /// requests itself ends it there as well.
    pub fn lost(&self) -> bool {
        self.met.lost.load(Ordering::Relaxed)
    }

    /// Answers a Find received at `received`, checked in the contract's order: a request whose `candidates` the build's
    /// capabilities do not take is refused with `malformed_request`; an unknown handle, a Find before Bind and a
    /// binding that does not allow Find answer `denied` for every requested source; then each source the binding does
    /// not serve Find on answers `denied`, and the others are searched. A Find sends the daemon nothing where it searches
    /// neither a source of memory nor [`HOST_REFERENCES_SOURCE`].
    ///
    /// The candidates are ranked first, from the request alone and against the terms the memory is searched with, and
    /// their source reports `complete`, or `unavailable` where the budget ends before they are ranked. Under version 2 a
    /// Find that carries no `candidates` member offers none to search, and their source reports `unavailable` whatever the
    /// query holds; an empty list is the host's word that it has none. Their results
    /// and those of every source of memory are one list, cut once at the limit: more distinct terms first, then a memory
    /// ahead of a candidate, the newer memory first, and of two memories of one commit the one whose source stands earlier
    /// in the request's `sources`, or on version 2, of two of one source, the one of the lesser key. A memory within the cut
    /// that the search leaves out leaves its place empty; a source
    /// whose scan the deadline ends ranks no memory, and the memories of a source are results only where their rows were
    /// confirmed by then, so where the deadline ends a scan the candidates within the cut stand alone. Where a first page
    /// fails or the daemon refuses the source's root with time left, the other sources' results stand beside its
    /// `unavailable`. A daemon lost during
    /// the search answers no result, the candidates' among them, and `unavailable` for each source that was searched.
    ///
    /// The references of the binding's principal are read next, by their pages at the tip, and ranked as the candidates are,
    /// by their fields alone and against the same terms. Their source reports `stale` wherever a term was searched. The scan
    /// bound counts those whose key, revision or fields hold a term, the newest first. The memory is then searched at the
    /// state that they
    /// were read at, and behind it one read tells which references of the cut still stand: another is left out, with
    /// `read_interrupted`. All are left out where that read fails, with the same gap, and where the budget has ended by then,
    /// with `deadline`. A gap that was set earlier stays.
    ///
    /// The search takes its terms from the query, without the stop words that the contract's document lists for this
    /// build where another term stands and the other terms, joined by spaces, take at most 4,096 bytes. It reads each
    /// source in the
    /// order of the request's `sources`, every one at the first snapshot that one of them answers above 0. It counts the
    /// memory decisions whose served or answered text holds one of them, of the explicit-search surface of the
    /// source's project, page by page at that
    /// snapshot, of which it reads at least each page's best `limit`, leaving out of the count those whose revision, source
    /// kind, lineage or served text is past its bound, keeps those that have not expired at
    /// `received` and whose summary or answered rationale (the section "What Read serves") holds one of them, ranks them by
    /// those terms in the reference function's order, cuts at the limit, with equal ranks of
    /// two sources in the order of the request's `sources`, on version 1 ahead of any test of a key and on version 2 with
    /// those of one source in the order of their keys, reads no further page of a source
    /// once it holds `limit` rows that each hold every one of the terms, in those two texts together, and the
    /// position to read on from is of an
    /// older commit than each of them, takes each result's
    /// key and label from a chain lookup, which on version 2 also names the equal memories of the last one's source just
    /// behind the limit, so that their keys tell which are within it, asking again for the ids of the results alone that a
    /// lookup leaves `unresolved` behind its first id,
    /// leaves out on version 2 every one of those equal memories where their keys do not tell which are within the limit,
    /// and leaves out a result whose stored author or applicability is out of an answer's bounds on version 2, whose chain
    /// names another object as its head, or whose row no read by id serves, or
    /// whose row that read serves with the labeled mark where the lookup gave no caution, so no record hidden before
    /// the first read by id is returned and none is answered with no label for want of a word. The whole Find has
    /// one budget, `deadline_ms` from `received`, and each call to the daemon gets what is left of it as its time
    /// limit; a daemon lost at a call answers the Find `unavailable` whatever time is left, a source whose own route
    /// alone ended answers `unavailable` beside the others, and a Find whose budget
    /// has ended otherwise answers by the deadline's rule, whatever its last call met. Find writes nothing and keeps
    /// no row beyond its answer, which holds no store position, score or count of rows read.
    ///
    /// # Panics
    ///
    /// A call that a Find sends through [`Wire`] builds a timer of the Tokio runtime for its time limit, so it
    /// panics outside a Tokio runtime with its time driver enabled, as the crate's runtime section says.
    #[must_use = "the answer is Find's only output"]
    pub async fn find(&self, request: &FindRequest, received: Received) -> FindAnswer {
        let request_id = Some(request.request_id.clone());
        // Where no binding is held version 1's list stands in: both versions list the same sources with `candidates`.
        let version = (self.binding.as_ref()).map_or(CONTRACT_VERSION, |held| held.version);
        if !takes_candidates(version, request) {
            return FindAnswer {
                request_id,
                body: FindBody::Refused {
                    refusal: Refusal::MalformedRequest,
                },
            };
        }
        let binding = self.binding(&request.handle).ok();
        let memories: Vec<_> = (request.sources.iter())
            .filter_map(|source| binding?.source(source, Operation::Find))
            .collect();
        let asks_host_records = request.sources.iter().any(|it| it == HOST_RECORDS_SOURCE)
            && binding.is_some_and(|it| it.allows(HOST_RECORDS_SOURCE, Operation::Find));
        // Under version 2 a Find with no `candidates` member offers no record to search.
        let has_candidates =
            asks_host_records && (version == CONTRACT_VERSION || request.candidates.is_some());
        let candidates = has_candidates.then(|| request.candidates.as_deref().unwrap_or_default());
        let orders_by_key = binding.is_some_and(|it| it.version == CONTRACT_VERSION_2);
        let asks_references = (request.sources.iter()).any(|it| it == HOST_REFERENCES_SOURCE);
        let references =
            (binding.filter(|_| asks_references)).and_then(Binding::references_to_find);
        let searched = find::search(
            &self.daemon,
            &memories,
            references.as_ref(),
            &self.clock,
            &self.met,
            &find::Query::new(request, received, candidates, orders_by_key),
            self.scan_bound,
        )
        .await;
        let reports = (request.sources.iter()).map(|source| {
            let position = memories.iter().position(|memory| memory.name == source);
            let coverage = match position {
                Some(position) => searched.coverages[position],
                None if asks_host_records && source == HOST_RECORDS_SOURCE => {
                    searched.of_candidates
                }
                None if references.is_some() && source == HOST_REFERENCES_SOURCE => {
                    searched.of_references
                }
                None => Coverage::Denied,
            };
            let source = source.clone();
            SourceReport { source, coverage }
        });
        let (results, sources) = (searched.results, reports.collect());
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
    /// explicit-search surface, before keys or revisions are compared: a key that leads to no record, or to a head
    /// that is not live, whose current key lies outside a key's 1 to 512 bytes or whose revision lies outside the
    /// contract's range, answers `missing` from the lookup alone, and a head that no read serves or that is no
    /// memory the contract serves answers `missing` too, whatever revision the request holds. Where the
    /// read returns a complete page with no row, the key is looked up once
    /// more: the same head answers `missing`, and a head that moved is read and answered from the new state; where
    /// that read returns no row either, the same rule decides once more, and a head that moved again to another
    /// live head answers `unavailable`. The second and the third lookup hold the head they name to the first's
    /// checks, so one that is not live, whose current key lies outside a key's bytes or whose revision lies outside
    /// the contract's range answers `missing` there too. Then a key that is not the head's current key, or another
    /// revision than the
    /// head's, answers `changed` with the current key and revision; the current key at an equal revision answers
    /// the head's content, its rationale as the section "What Read serves" gives it, and provenance from that same
    /// read, with the label the lookup that resolved the key gave
    /// the head. The Read has one budget, `deadline_ms` from
    /// `received`; a spent budget, a daemon lost at any call, the end of the source's own route,
    /// a call the daemon answers with an error, an answer
    /// that holds no page or chain, a head's page that is truncated and holds no row or that holds a row of another
    /// id or more than one row, a head's row at another revision than the lookup before its read named, a head's
    /// row that the contract serves with the labeled mark where that lookup gave no caution, a chain state the
    /// gateway does not know and a lookup that passes its bounds answer `unavailable`. Read writes nothing and keeps
    /// nothing beyond its answer.
    ///
    /// # Panics
    ///
    /// A call that a Read sends through [`Wire`] builds a timer of the Tokio runtime for its time limit, so it
    /// panics outside a Tokio runtime with its time driver enabled, as the crate's runtime section says for Find.
    #[must_use = "the answer is Read's only output"]
    pub async fn read(&self, request: &ReadRequest, received: std::time::Instant) -> ReadAnswer {
        let source = (self.binding(&request.handle).ok())
            .and_then(|binding| binding.source(&request.source, Operation::Read));
        let outcome = match source {
            Some(source) => {
                read::read(
                    &self.daemon,
                    &source,
                    &self.clock,
                    &self.met,
                    request,
                    received,
                )
                .await
            }
            None => ReadOutcome::Denied,
        };
        ReadAnswer {
            request_id: Some(request.request_id.clone()),
            body: ReadBody::Answered(outcome),
        }
    }
}
