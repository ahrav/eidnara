//! The gateway's one way to the daemon: the seam [`Daemon`], which offers a route's open and close, a further route's
//! open on the first one's connection, the ungated `kernel.read` of the explicit-search surface, a chain lookup
//! through `kernel.chain`, the `kernel.commit` of a `write` and the three steps of the capture queue, and nothing else;
//! and [`Wire`], the seam over the internal client.
//!
//! The serving path reaches the daemon through the seam alone. The seeding function and an operator's acts, which no
//! request of the contract reaches, each send their request through a [`Route`] of their own: one of [`Wire`], or in the
//! seeding mode one of a client whose single discovery the mode's latch checks.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use host_runtime::{
    CLIENT_ROUTE_OPEN_TIMEOUT, Client, ClientError, ClientRoute, ConnectionInfo, RequestOptions,
    RouteIdentity, RouteTarget, SendOutcome, TargetKind, is_own_wire,
};
use portable_contract::Refusal;
use serde::Serialize;
use serde_json::{Value, json};

use crate::find::Met;
use crate::identity::Identity;
use crate::seed::{Intent, body_of};
use crate::{AVAILABLE, GatewayConfig};

/// The module every route of the gateway is opened on.
const MODULE: &str = "context";

/// The harness every route of the gateway is bound with, as any command-line client binds.
pub const HARNESS: &str = "cli";

/// The surface every page of a scan reads: the one the plugins' explicit search reads.
const SURFACE: &str = "explicit_search";

/// The daemon's refusal of a request whose members or values it does not take.
pub(crate) const INVALID_PARAMS: &str = "host.invalid_params";

/// The host's error codes of a request that took no effect: two that the wire defines as answered before any
/// dispatch, and the daemon's refusal of a `kernel.commit` it does not take, such as one over its cap of 1 MiB, which
/// it answers ahead of the write.
const NOT_DISPATCHED: [&str; 3] = ["host.server_busy", "host.unknown_channel", INVALID_PARAMS];

/// The route could not be opened. Each failed attempt is judged alone: a connect by the internal client's failure
/// code, and a route's open by its failure and by what the daemon's `host.status` says of its build ahead of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unreachable {
    /// The connect failed with `setup_failed`, which the internal client makes behind the daemon's authentication:
    /// as a rule, a running daemon that gave the connect no connection because every connection of
    /// the daemon is in use and none came back within the second for which it waits; the client also makes the code
    /// for some local setup failures, which read as busy too. A route's open, as Bind and the seeding function make it, tries the
    /// connect again inside [`BUSY_WINDOW`].
    Busy,
    /// The daemon refused the route, since the project has as many of its connections as one may have. The connection is
    /// closed, so a wait for one that another client of the project gives back holds none of the others'. The open tries
    /// again inside [`FULL_WINDOW`].
    Full,
    /// Every other failure: no daemon answered at the connection file, the connect failed with another code, known
    /// or not, or the daemon did not open the route, which the internal client retries itself and whose last error
    /// does not show whether the cause passes by itself. No attempt follows.
    Down(Cause),
    /// The route opened, and the daemon resolved its root to another project than the root names: a read behind the open
    /// asks the daemon, which holds its own resolution since the open. Where the open itself finds it, the route is closed;
    /// where the read behind a further route's open finds it ([`Daemon::held`]), the route stays open for its holder to
    /// close. No attempt follows.
    Moved,
}

/// Why an attempt ended [`Unreachable::Down`], as the gateway's log names it behind `daemon_unreachable`: the step that
/// failed. Each but the last three is the internal client's code of that name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Cause {
    /// No publication of this data root's daemon was read: none stands, it does not decode, or the one there names
    /// another data root's socket, which the log does not tell apart.
    DiscoveryFailed,
    /// The publication was replaced while it was read.
    DiscoveryReplaced,
    /// The publication, or a directory above it, has a type, an owner, a mode or a link count that discovery refuses.
    DiscoveryInsecure,
    /// The connect to the published setup socket failed, as it does behind a killed daemon.
    DialFailed,
    /// The connect ran past the internal client's limit, at whatever step, as it does beside a halted daemon.
    HandshakeTimeout,
    /// What answered at the socket did not pass the authentication.
    AuthenticationFailed,
    /// The connection was retired while it was set up, or had ended by the time a `reach` opened no further route on it.
    ConnectionRetired,
    /// The connect failed with a code the gateway does not know.
    ConnectFailed,
    /// The connect succeeded, and `host.status` or `route.open` failed, or both succeeded and the read behind the open,
    /// `kernel.project.show`, failed, ran past its limit or answered no state that the gateway knows: the daemon had
    /// admitted the route then. The open closes its own route, and a further route, which [`Daemon::held`] refused, stays
    /// open for its holder to close.
    RouteNotOpened,
    /// The connect succeeded, and the daemon answered `host.status` with another wire word than this build's or with
    /// none. No route was asked for.
    AnotherBuild,
}

/// Why a route's open answered no route: Bind's refusal, and with `daemon_unreachable` the cause of the attempt
/// that ended it.
pub(crate) type NotOpened = (Refusal, Option<Cause>);

/// The time from the first connect of a route's open within which a further connect may start after one that
/// failed with [`Unreachable::Busy`], attempts and pauses both counted. An attempt that starts inside it runs to its
/// own answer. A daemon that has no connection to give waits a second for one before it says so, longer than this, so
/// a second attempt follows a connect that failed at once, for a fault of this process.
pub const BUSY_WINDOW: Duration = Duration::from_millis(60);

/// The pause between two connects of one route's open.
const PAUSE: Duration = Duration::from_millis(5);

/// [`BUSY_WINDOW`] and [`PAUSE`] for an attempt that failed with [`Unreachable::Full`]: as long as the daemon itself waits
/// for a connection where all of them are in use.
const FULL_WINDOW: Duration = Duration::from_secs(1);
const FULL_PAUSE: Duration = Duration::from_millis(50);

/// How long an operator's command waits in silence for one of the places that the daemon keeps for such commands, and how
/// long in all: twice the longest time that one call waits for its answer.
pub(crate) const COMMAND_WAITS: [Duration; 2] = [Duration::from_secs(2), Duration::from_secs(60)];

/// The least and the longest pause between two connects of a command that waits for a place.
const COMMAND_PAUSES: [Duration; 2] = [Duration::from_millis(50), Duration::from_secs(1)];

/// The file name of the setup socket a daemon binds in its runtime directory.
const SETUP_SOCKET: &str = "setup.sock";

/// The rule by which both modes of the gateway take the publication read at `connection_file`: it names the setup
/// socket of that file's own directory, compared as paths. A copy of a data root made while its daemon runs holds a
/// publication that leads to that daemon, and this rule refuses it. A publication names its socket by an absolute
/// path, so `connection_file` is made absolute here, ahead of the connect that reads it: a working directory that
/// moves behind this call changes no judgment. An empty path, which a gateway with no data root holds, takes no
/// publication.
pub(crate) fn own_publication(connection_file: &Path) -> impl Fn(&ConnectionInfo) -> bool {
    let own = std::path::absolute(connection_file).map(|file| file.with_file_name(SETUP_SOCKET));
    move |publication| own.as_deref().ok() == Some(Path::new(&publication.setup_socket))
}

/// The failure of a connect whose internal client answered `code`. A publication the gateway rejects as another
/// data root's reads as an absent one, so the log does not tell that another root's daemon was published there.
fn connect_failed(code: &str) -> Unreachable {
    let cause = match code {
        "setup_failed" => return Unreachable::Busy,
        "discovery_failed" | "discovery_rejected" => Cause::DiscoveryFailed,
        "discovery_replaced" => Cause::DiscoveryReplaced,
        "discovery_insecure" => Cause::DiscoveryInsecure,
        "dial_failed" => Cause::DialFailed,
        "handshake_timeout" => Cause::HandshakeTimeout,
        "authentication_failed" => Cause::AuthenticationFailed,
        "connection_retired" => Cause::ConnectionRetired,
        _ => Cause::ConnectFailed,
    };
    Unreachable::Down(cause)
}

/// A call that gave no answer. The variant says what became of the connection, which is what Find
/// needs to know: `RouteEnded` where the route alone ended, as far as the code tells, `Unanswered` where the connection
/// ended, and any other where both stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallFailed {
    /// The call failed while the connection to the daemon stands: the daemon or the host answered it with an error,
    /// its time limit passed, or the internal client refused this one call and sent nothing, as it does while its
    /// pending calls, its queued bytes or its writer's queue are at their bound and for a body past its bound.
    Answered,
    /// The daemon refused the call with `invalid_params`; the connection and the route stand as behind
    /// [`Self::Answered`].
    InvalidParams,
    /// The call's route ended before the call got an answer, by a code that says nothing of its connection.
    RouteEnded,
    /// The connection to the daemon ended before the call got an answer.
    Unanswered,
}

/// The codes of a call whose route has ended: the host's for a channel it no longer knows and for a route it closes, a
/// daemon handler's for a call it ends on its route's cancellation, and the internal client's for a route no longer live.
/// A connection that ends beside the call can give one of them too, which [`CallFailed::on`] tells by what the client
/// knows of its connection.
const ROUTE_ENDED: [&str; 5] = [
    "host.unknown_channel",
    "host.cancelled",
    "host.request_cancelled",
    "route_not_live",
    "route_gone",
];

/// The codes of a call whose connection has ended: the internal client's for a connection it retired, and every code the
/// client settles a connection's pending calls with when it retires or closes the connection (the codes its `retire` and
/// `settle_all` are called with). A code that neither this list nor [`ROUTE_ENDED`] holds reads as a standing connection,
/// so a test holds this list, and the codes of the other that the client makes, to the client's source.
const CONNECTION_ENDED: [&str; 18] = [
    "connection_retired",
    "client_closed",
    "generation_retired",
    "eof",
    "write_failed",
    "connection_goodbye",
    "protocol_violation",
    "invalid_route_response",
    "correlations_exhausted",
    "control_capacity_exhausted",
    "stranded_route_cleanup_failed",
    "route_close_timeout",
    "shutdown_timeout",
    "owner_drop",
    "owner_close",
    "owner_close_dropped",
    "invalid_shutdown_response",
    "invalid_host_status_response",
];

impl CallFailed {
    /// What a call that failed with the client's or the host's `code` is read as.
    #[cfg(feature = "test-support")]
    pub fn of_code(code: &str) -> Self {
        Self::from(Failure::Unknown(code.to_owned()))
    }

    /// The same failure on a connection that `is_live` or has ended, as far as its client knows: a route that ended with
    /// its connection is the connection's loss.
    fn on(self, is_live: bool) -> Self {
        match self {
            Self::RouteEnded if !is_live => Self::Unanswered,
            failed => failed,
        }
    }
}

impl From<Failure> for CallFailed {
    /// A call whose route or connection has ended got no answer; every other failure, a passed time limit, an error
    /// of the host and a refusal of the client for this call alone among them, leaves both standing.
    fn from(failure: Failure) -> Self {
        let (Failure::NoEffect(code) | Failure::Unknown(code)) = failure;
        if ROUTE_ENDED.contains(&code.as_str()) {
            Self::RouteEnded
        } else if CONNECTION_ENDED.contains(&code.as_str()) {
            Self::Unanswered
        } else if code == INVALID_PARAMS {
            Self::InvalidParams
        } else {
            Self::Answered
        }
    }
}

/// Where a page of a scan starts that reads at a snapshot: the first page's snapshot, and the position the page before
/// it answered to read on from. That is a served row's `created_commit_seq` and `object_id`, or a commit with an empty
/// `object_id`, ahead of that commit's first row, where the daemon stopped testing records between two commits. For a
/// snapshot's first page, one read once more or the first of a source that a Find reads at the snapshot another of its
/// sources answered, it is the commit one above the snapshot, or the last one that the daemon's signed numbers hold, with an
/// empty `object_id`, ahead of its every row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NextPage {
    pub as_of: u64,
    pub created_commit_seq: u64,
    pub object_id: String,
}

impl NextPage {
    /// The place ahead of every row of the snapshot `as_of`: the page behind it is the snapshot's first.
    pub(crate) fn first_of(as_of: u64) -> Self {
        Self {
            as_of,
            created_commit_seq: as_of.saturating_add(1).min(i64::MAX.unsigned_abs()),
            object_id: String::new(),
        }
    }

    pub(crate) fn position(&self) -> (u64, &str) {
        (self.created_commit_seq, &self.object_id)
    }
}

/// What a page of a scan asks for: of the decisions of the domain `decisions_of`, those whose served or answered text
/// holds a term of the query `matching`; with `best`, the best of them alone, and without it, or where the daemon does
/// not rank the page, at most `max_rows` of them in serving order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Matching<'a> {
    pub decisions_of: &'a str,
    pub matching: &'a str,
    pub max_rows: usize,
    pub best: Option<Best>,
}

/// The ask for a ranked page: the best `top` rows of its walk, of those a scan counts, beside their count. With a `room`
/// above 0, no more than the rows the scan can still count, a page whose walk kept no more decisions than that answers
/// their number, `ranked_at_most`, in place of the count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Best {
    pub top: usize,
    pub room: u64,
}

/// The rows a call of `kernel.read` on the explicit-search surface asks for. A page of a scan holds rows its
/// [`Matching`] asks for, as every page of a Find's scan does, or every row of the surface where it has none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rows<'a> {
    /// The first page of the surface at the tip.
    Tip(Option<Matching<'a>>),
    /// A page of a scan behind a position: a later page, or the first page of a snapshot ([`NextPage`]), which can be the
    /// route's first call of the scan.
    Next(&'a NextPage, Option<Matching<'a>>),
    /// `Objects` reads rows for `ids`, at most 64 of them, at snapshot `as_of`, or at the tip when `as_of` is `None`.
    /// With none, the page tells the state the route reads alone: 0 where its memory is off.
    Objects {
        ids: &'a [&'a str],
        as_of: Option<u64>,
    },
}

impl Rows<'_> {
    /// The rows a ranked page is asked for, asked without `top`; `None` where they are asked for so already.
    pub(crate) fn whole(mut self) -> Option<Self> {
        let (Self::Tip(Some(asked)) | Self::Next(_, Some(asked))) = &mut self else {
            return None;
        };
        asked.best.take()?;
        Some(self)
    }
}

/// One `kernel.commit` of a `write`: an operation alone, under the identity by which the daemon tells it sent again,
/// which each send of a reference's has for itself.
pub struct Commit<'a> {
    /// Its actor is the principal of the binding.
    pub intent: Intent<'a>,
    /// Over the members of the request alone, and nothing that was read from the store. Of a reference it is over the
    /// operation key alone.
    pub request_digest: &'a str,
    /// The memory tool's, but for a `correct` of a head that was read, which keeps the head's.
    pub source_kind: &'a str,
    /// One operation of `kernel.commit`, as its body holds it.
    pub operation: Value,
    /// Whether it asks for the receipt alone. Its one token, at snapshot 0, then names the empty id, which neither a
    /// decision nor an observation can have, so the daemon refuses such a commit ahead of its operation with
    /// `invalid:not_found`, whatever the store holds, and answers it only where its key is spent.
    pub is_look_up: bool,
}

/// A step of the daemon's capture queue on one route.
#[derive(Clone, Copy)]
pub enum CaptureStep<'a> {
    /// `memory.capture`: queues the messages, 1 to 32 of them.
    HandIn(&'a [HandedIn<'a>]),
    /// `memory.capture.next`: leases a piece of the model work that the queue needs.
    Next,
    /// `memory.capture.submit`: hands back what came of the piece under `lease`, a model's output or, as the error, the
    /// daemon's word for why there is none.
    Submit {
        lease: &'a str,
        result: Result<&'a str, &'static str>,
    },
}

/// A message as `memory.capture` takes it.
#[derive(Serialize)]
pub struct HandedIn<'a> {
    pub id: String,
    /// `user` or `assistant`.
    pub role: &'static str,
    pub text: &'a str,
    /// When the part was handed in, by which the daemon leaves it out or not, as [`Received`](crate::Received) says.
    pub created_at_ms: u64,
}

/// The daemon as the gateway reaches it. Each call takes the time left to the operation as its limit, and each
/// answer is the daemon's response body, which the gateway decodes.
pub trait Daemon: Sync {
    /// A route bound to one project root and session.
    type Route: Send + Sync;

    /// Opens a route on the module `context` with harness `cli`, at `root` with `session`, whose identity names `principal`
    /// where there is one: such a route alone is served the records that this principal alone reads.
    fn open(
        &self,
        root: &Path,
        session: &str,
        principal: Option<&str>,
    ) -> impl Future<Output = Result<Self::Route, Unreachable>> + Send;

    /// Opens a further route at `root` with `session` and `principal` on the connection of `first`, a route that
    /// [`Daemon::open`] gave.
    /// The further route takes no connection of its own and ends with that one. A connection that has ended answers
    /// [`Cause::ConnectionRetired`]. The default, for an implementation whose callers send no `reach`, panics.
    fn open_beside(
        &self,
        _first: &Self::Route,
        _root: &Path,
        _session: &str,
        _principal: Option<&str>,
    ) -> impl Future<Output = Result<Self::Route, Unreachable>> + Send {
        async { panic!("{} opens no further route", std::any::type_name::<Self>()) }
    }

    /// Asks the daemon, for `route`, which [`Daemon::open_beside`] gave, whether the root it resolved is the root the
    /// route was opened at, as [`Daemon::open`] asks for its own route ahead of its answer. An error refuses the route
    /// and leaves it open, for its holder to close. The default, for an implementation that resolves no root, holds
    /// every route.
    fn held(&self, _route: &Self::Route) -> impl Future<Output = Result<(), Unreachable>> + Send {
        async { Ok(()) }
    }

    /// Ends `route`, which [`Daemon::open`] or [`Daemon::open_beside`] gave, and no other route of its connection, unless
    /// the close cannot be sent: then the connection ends. It answers whether the connection still stands, once the close is
    /// sent: the daemon frees the route behind that. A second close of one route sends nothing. The default, for an
    /// implementation whose callers send no `reach` and no `end`, panics.
    fn close_beside(&self, _route: &Self::Route) -> impl Future<Output = bool> + Send {
        async { panic!("{} closes no route", std::any::type_name::<Self>()) }
    }

    /// The ungated `kernel.read` of the explicit-search surface for `rows`. A Find's scan reads on from a truncated
    /// page only at the `next` the page answers, which the daemon gives a page with a [`Matching`] alone, so an
    /// implementation that drops the ask gives its truncated pages one.
    fn read(
        &self,
        route: &Self::Route,
        rows: Rows<'_>,
        limit: Duration,
    ) -> impl Future<Output = Result<Vec<u8>, CallFailed>> + Send;

    /// `kernel.chain` for `ids`, 1 to 64 of them. The answer holds one entry per id, in the order of `ids`, and Find
    /// pairs entries with ids by position.
    fn chain(
        &self,
        route: &Self::Route,
        ids: &[&str],
        limit: Duration,
    ) -> impl Future<Output = Result<Vec<u8>, CallFailed>> + Send;

    /// [`Daemon::chain`] with the request's member `"head_hidden": true`, which asks the daemon to report each live head
    /// that the explicit-search surface serves no row of. Read alone asks. The default sends [`Daemon::chain`], whose
    /// answer reports no head as hidden, so a Read through it reads each live head.
    fn chain_saying_hidden(
        &self,
        route: &Self::Route,
        ids: &[&str],
        limit: Duration,
    ) -> impl Future<Output = Result<Vec<u8>, CallFailed>> + Send {
        self.chain(route, ids, limit)
    }

    /// `kernel.commit` of `commit`, with `limit` as the time the daemon may wait to begin it too. An error leaves open
    /// whether the commit took effect. The default, for an
    /// implementation whose callers send no `write` that their binding allows, panics.
    fn commit(
        &self,
        _route: &Self::Route,
        _commit: Commit<'_>,
        _limit: Duration,
    ) -> impl Future<Output = Result<Vec<u8>, CallFailed>> + Send {
        async { panic!("{} commits nothing", std::any::type_name::<Self>()) }
    }

    /// Takes `step` on `route`, as a caller whose user sees no notice. The default, for an implementation whose callers
    /// send no `capture`, panics.
    fn capture(
        &self,
        _route: &Self::Route,
        _step: CaptureStep<'_>,
        _limit: Duration,
    ) -> impl Future<Output = Result<Vec<u8>, CallFailed>> + Send {
        async { panic!("{} captures nothing", std::any::type_name::<Self>()) }
    }
}

/// The daemon at a connection file, reached through the internal client, which holds the daemon's key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wire {
    connection_file: PathBuf,
}

impl Wire {
    pub(crate) fn new(connection_file: &Path) -> Self {
        Self {
            connection_file: connection_file.to_path_buf(),
        }
    }

    /// The daemon whose connection file is `connection_file`, so a test can wrap the seam; a production gateway
    /// reaches its daemon through [`Gateway::new`](crate::Gateway::new) alone, which opens routes for Bind's
    /// identities and those of its `reach` only.
    #[cfg(feature = "test-support")]
    pub fn at(connection_file: &Path) -> Self {
        Self::new(connection_file)
    }
}

impl Daemon for Wire {
    type Route = Route;

    async fn open(
        &self,
        root: &Path,
        session: &str,
        principal: Option<&str>,
    ) -> Result<Route, Unreachable> {
        let own = own_publication(&self.connection_file);
        let client = Client::connect_accepting(&self.connection_file, own)
            .await
            .map_err(|error| connect_failed(error.code()))?;
        Route::opened(client, root, session, principal).await
    }

    async fn open_beside(
        &self,
        first: &Route,
        root: &Path,
        session: &str,
        principal: Option<&str>,
    ) -> Result<Route, Unreachable> {
        let opened = Route::on(&first.client, root, session, principal).await;
        let ended = Unreachable::Down(Cause::ConnectionRetired);
        let is_live = first.client.is_live();
        opened.map_err(|failed| if is_live { failed } else { ended })
    }

    async fn held(&self, route: &Route) -> Result<(), Unreachable> {
        let held = route.held().await;
        let ended = Unreachable::Down(Cause::ConnectionRetired);
        let is_live = route.client.is_live();
        held.map_err(|failed| if is_live { failed } else { ended })
    }

    async fn close_beside(&self, route: &Route) -> bool {
        let _ = route.client.close_route(route.route).await;
        route.client.is_live()
    }

    async fn read(
        &self,
        route: &Route,
        rows: Rows<'_>,
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        let mut body = route.body("kernel.read");
        body["surface"] = json!(SURFACE);
        body["gated"] = json!(false);
        if let Rows::Tip(Some(asked)) | Rows::Next(_, Some(asked)) = rows {
            body["decisions_of"] = json!(asked.decisions_of);
            body["matching"] = json!(asked.matching);
            body["max_rows"] = json!(asked.max_rows);
            if let Some(best) = asked.best {
                body["top"] = json!(best.top);
                body["room"] = json!(best.room);
            }
        }
        match rows {
            Rows::Tip(_) => {}
            Rows::Next(next, _) => {
                body["as_of"] = json!(next.as_of);
                body["before"] = json!({
                    "created_commit_seq": next.created_commit_seq,
                    "object_id": next.object_id,
                });
            }
            Rows::Objects { ids, as_of } => {
                body["object_ids"] = json!(ids);
                if let Some(as_of) = as_of {
                    body["as_of"] = json!(as_of);
                }
            }
        }
        route.call(&body, limit).await
    }

    async fn chain(
        &self,
        route: &Route,
        ids: &[&str],
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        let mut body = route.body("kernel.chain");
        body["ids"] = json!(ids);
        route.call(&body, limit).await
    }

    async fn chain_saying_hidden(
        &self,
        route: &Route,
        ids: &[&str],
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        let mut body = route.body("kernel.chain");
        body["ids"] = json!(ids);
        body["head_hidden"] = json!(true);
        route.call(&body, limit).await
    }

    async fn commit(
        &self,
        route: &Route,
        commit: Commit<'_>,
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        let (intent, digest, kind) = (&commit.intent, commit.request_digest, commit.source_kind);
        let operations = Value::Array(vec![commit.operation]);
        let mut body = body_of(route, intent, digest, kind, operations);
        body["deadline_ms"] = json!(limit.as_millis() as u64);
        if commit.is_look_up {
            body["tokens"] = json!([{"object_id": "", "known_as_of": 0}]);
        }
        route.call(&body, limit).await
    }

    async fn capture(
        &self,
        route: &Route,
        step: CaptureStep<'_>,
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        let body = match step {
            CaptureStep::HandIn(messages) => {
                let mut body = route.body("memory.capture");
                body["messages"] = json!(messages);
                body
            }
            CaptureStep::Next => {
                let mut body = route.body("memory.capture.next");
                body["unattended"] = json!(true);
                body
            }
            CaptureStep::Submit { lease, result } => {
                let mut body = route.body("memory.capture.submit");
                body["unattended"] = json!(true);
                body["lease"] = json!(lease);
                match result {
                    Ok(output) => body["output"] = json!(output),
                    Err(error) => body["error"] = json!(error),
                }
                body
            }
        };
        route.call(&body, limit).await
    }
}

/// Why a request through a route gave no answer to read.
pub(crate) enum Failure {
    /// The request was not sent, the host refused it before dispatching it, or the daemon refused it with
    /// `host.invalid_params`: it took no effect.
    NoEffect(String),
    /// The request may have reached the daemon and taken effect.
    Unknown(String),
}

/// One route of [`Wire`], bound to a workspace's root and session. The client inside holds the daemon's key, and
/// nothing here hands the client out.
pub struct Route {
    /// The connection, which every route of one gateway shares.
    client: Arc<Client>,
    route: ClientRoute,
    project_root: PathBuf,
    session: String,
}

/// Opens a route through `daemon` with the root, the session and the principal `identity` gives. It answers Bind's
/// refusals for the identity first, then `daemon_busy` or `daemon_unreachable` when the route does not open.
///
/// A connect that the daemon refuses with [`Unreachable::Busy`] is tried again after a pause on a timer, as long as
/// [`BUSY_WINDOW`] has not passed since the first attempt started, and answers `daemon_busy` once it has; an attempt
/// that fails otherwise answers `daemon_unreachable` at once. One that the daemon refuses with [`Unreachable::Full`] is
/// tried again in the same way inside [`FULL_WINDOW`]. A failed attempt leaves no route, and no attempt
/// starts a daemon.
///
/// The identity is derived once more behind the daemon's resolution, and the route is dropped, which ends it, and
/// refused where it no longer stands: for an unmapped workspace while anything stands at the reserved path, and for
/// a mapped one where its directory no longer resolves to the root the route was opened with. A change that comes
/// and goes between the two resolutions is told by the daemon's own resolution, which [`Unreachable::Moved`] reports
/// and which is refused with the same word; what remains is the residual the crate's documentation names.
pub(crate) async fn open<D: Daemon>(
    daemon: &D,
    config: &GatewayConfig,
    identity: &Identity<'_>,
) -> Result<(D::Route, PathBuf), NotOpened> {
    open_with(
        config,
        identity,
        async |root: &Path, session: &str, principal: Option<&str>| {
            daemon.open(root, session, principal).await
        },
    )
    .await
}

/// [`open`] for an operator's command on one workspace, on a connection of [`connect_command`].
pub(crate) async fn open_command(
    config: &GatewayConfig,
    identity: &Identity<'_>,
) -> Result<(Route, PathBuf), NotOpened> {
    let own = own_publication(config.connection_file());
    let open_route = async |root: &Path, session: &str, principal: Option<&str>| {
        let connected = connect_command(config, &own).await;
        let client = connected.map_err(|error| connect_failed(error.code()))?;
        Route::opened(client, root, session, principal).await
    };
    open_with(config, identity, open_route).await
}

/// The connection of an operator's command, which takes none of those that the daemon has for its clients. Where other
/// commands hold each place that the daemon keeps for them, it asks again until the time of [`COMMAND_WAITS`] has passed,
/// and tells `config` once that it waits, and then that the wait is over. It asks the more seldom the longer it waits:
/// each ask takes one of the slots in which every client signs in, for the moment of its own sign-in. Each ask reads the
/// daemon's publication anew and has `accept` judge it.
pub(crate) async fn connect_command(
    config: &GatewayConfig,
    accept: impl Fn(&ConnectionInfo) -> bool + Send + Sync,
) -> Result<Client, ClientError> {
    let [silent, whole] = config.command_waits;
    let [least, longest] = COMMAND_PAUSES;
    let (begun, mut is_told) = (tokio::time::Instant::now(), false);
    let connected = loop {
        let connected = Client::connect_command(config.connection_file(), &accept).await;
        if !matches!(&connected, Err(error) if error.is_daemon_full()) {
            break connected;
        }
        let waited = begun.elapsed();
        if waited >= silent && !is_told {
            is_told = true;
            (config.told_of_a_wait)(true);
        }
        tokio::time::sleep((waited / 8).clamp(least, longest)).await;
        if begun.elapsed() >= whole {
            break connected;
        }
    };
    if is_told {
        (config.told_of_a_wait)(false);
    }
    connected
}

/// [`open`] with `open_route` in place of a daemon's open.
pub(crate) async fn open_with<R>(
    config: &GatewayConfig,
    identity: &Identity<'_>,
    open_route: impl AsyncFnOnce(&Path, &str, Option<&str>) -> Result<R, Unreachable> + Clone,
) -> Result<(R, PathBuf), NotOpened> {
    let project_root = (identity.resolved(config)).map_err(|refusal| (refusal, None))?;
    let route = open_at(&project_root, identity, open_route).await?;
    still_at(config, identity, &project_root)?;
    Ok((route, project_root))
}

/// Opens a route for each of `entries`, an identity and the root it resolved to, on the connection of `first` and in
/// their order, each held to its root behind its open as [`open`] holds Bind's. The routes stand all together or not at
/// all: the first entry that fails answers its refusal, once each route this call opened is closed. `routes` holds them,
/// each from its open on and so ahead of the read that holds it to its root, so where the caller drops this future they
/// stay there, and the next call closes them ahead of its first open. A
/// connection that an open or a close finds ended marks `met` lost.
pub(crate) async fn open_all_beside<D: Daemon>(
    daemon: &D,
    config: &GatewayConfig,
    met: &Met,
    first: &D::Route,
    entries: &[(Identity<'_>, PathBuf)],
    routes: &mut Vec<D::Route>,
) -> Result<(), NotOpened> {
    close_all_beside(daemon, met, routes).await;
    for (identity, project_root) in entries {
        let open_route = async |root: &Path, session: &str, principal: Option<&str>| {
            daemon.open_beside(first, root, session, principal).await
        };
        let opened = open_at(project_root, identity, open_route).await;
        let stands = match opened.map(|route| routes.push(route)) {
            Ok(()) => match daemon.held(&routes[routes.len() - 1]).await {
                Ok(()) => still_at(config, identity, project_root),
                Err(Unreachable::Down(cause)) => Err((Refusal::DaemonUnreachable, Some(cause))),
                Err(Unreachable::Moved) => Err((identity.moved(), None)),
                Err(Unreachable::Busy | Unreachable::Full) => Err((Refusal::DaemonBusy, None)),
            },
            Err(refused) => Err(refused),
        };
        if let Err(refused) = stands {
            let has_ended = refused.1 == Some(Cause::ConnectionRetired);
            met.lost.fetch_or(has_ended, Ordering::Relaxed);
            close_all_beside(daemon, met, routes).await;
            return Err(refused);
        }
    }
    Ok(())
}

/// Closes each of `routes`, the last first, which holds a route until its close is sent. A close that finds or causes the
/// end of the connection marks `met` lost.
pub(crate) async fn close_all_beside<D: Daemon>(daemon: &D, met: &Met, routes: &mut Vec<D::Route>) {
    while let Some(route) = routes.last() {
        let stands = daemon.close_beside(route).await;
        met.lost.fetch_or(!stands, Ordering::Relaxed);
        routes.pop();
    }
}

/// The route `open_route` opens at `project_root` with the session and the principal of `identity`, tried as [`open`]
/// states. Each attempt calls a clone of
/// `open_route`: a bound of `AsyncFn` in its place leaves the future of a caller such as [`seed`](crate::seed) failing
/// the `Send` check of the daemon's tests.
async fn open_at<R>(
    project_root: &Path,
    identity: &Identity<'_>,
    open_route: impl AsyncFnOnce(&Path, &str, Option<&str>) -> Result<R, Unreachable> + Clone,
) -> Result<R, NotOpened> {
    let (session, principal) = (identity.session(), identity.route_principal());
    let started = tokio::time::Instant::now();
    loop {
        let (window, pause) = match open_route.clone()(project_root, &session, principal).await {
            Ok(route) => return Ok(route),
            Err(Unreachable::Down(cause)) => {
                return Err((Refusal::DaemonUnreachable, Some(cause)));
            }
            Err(Unreachable::Moved) => return Err((identity.moved(), None)),
            Err(Unreachable::Busy) => (BUSY_WINDOW, PAUSE),
            Err(Unreachable::Full) => (FULL_WINDOW, FULL_PAUSE),
        };
        let paused = tokio::time::Instant::now() + pause;
        tokio::time::sleep_until(paused.min(started + window)).await;
        if started.elapsed() >= window {
            return Err((Refusal::DaemonBusy, None));
        }
    }
}

/// Derives `identity` once more behind its route's open, and refuses it where it no longer stands at `project_root`.
fn still_at(
    config: &GatewayConfig,
    identity: &Identity<'_>,
    project_root: &Path,
) -> Result<(), NotOpened> {
    config.between_resolutions();
    match identity.resolved(config) {
        Ok(root) if root.as_os_str() == project_root.as_os_str() => Ok(()),
        Ok(_moved) => Err((Refusal::DirectoryUnresolved, None)),
        Err(refusal) => Err((refusal, None)),
    }
}

impl Route {
    /// The route of `client` at `root` with `session`, on the module `context` with harness `cli`, whose identity names
    /// `principal` where there is one; the client is
    /// closed where the route does not open. A daemon of another build is asked for no route.
    pub(crate) async fn opened(
        client: Client,
        root: &Path,
        session: &str,
        principal: Option<&str>,
    ) -> Result<Self, Unreachable> {
        let client = Arc::new(client);
        let opening = async {
            let down = |cause| Err(Unreachable::Down(cause));
            match client.host_status().await {
                Ok(status) if is_own_wire(status.wire_digest.as_deref()) => {
                    let route = Self::on(&client, root, session, principal).await?;
                    route.held().await.map(|()| route)
                }
                Ok(_) => down(Cause::AnotherBuild),
                Err(_) => down(Cause::RouteNotOpened),
            }
        };
        // One bound for both: the contract's document says how long a host waits for a Bind.
        let opened = (tokio::time::timeout(CLIENT_ROUTE_OPEN_TIMEOUT, opening).await)
            .unwrap_or(Err(Unreachable::Down(Cause::RouteNotOpened)));
        if opened.is_err() {
            let _ = client.close().await;
        }
        opened
    }

    /// A route on the connection `client` at `root` with `session`; the connection stays as it is where the route does
    /// not open. Its daemon is of this build, as [`Route::opened`] found it. The route is not yet [`Route::held`] to its
    /// root.
    async fn on(
        client: &Arc<Client>,
        root: &Path,
        session: &str,
        principal: Option<&str>,
    ) -> Result<Self, Unreachable> {
        let target = RouteTarget {
            module_id: MODULE.to_owned(),
            kind: TargetKind::ToolProvider,
        };
        let route_identity = RouteIdentity {
            project_root: root.to_path_buf(),
            harness: HARNESS.to_owned(),
            session: session.to_owned(),
            principal: principal.map(str::to_owned),
            consumer_module_id: None,
            consumer_launch_nonce: None,
            consumer_capabilities: Vec::new(),
            admission_facts: None,
            credential_fingerprints: Default::default(),
            provider_addresses: Default::default(),
        };
        match client.open_route(target, route_identity).await {
            Ok(route) => Ok(Self {
                client: Arc::clone(client),
                route,
                project_root: root.to_path_buf(),
                session: session.to_owned(),
            }),
            Err(error) if error.code() == "host.connections_full" => Err(Unreachable::Full),
            Err(_) => Err(Unreachable::Down(Cause::RouteNotOpened)),
        }
    }

    /// Behind the open, one `kernel.project.show` asks the daemon whether the root it resolved is the route's, byte for
    /// byte: the daemon holds that resolution for as long as the route stands and reads the file system for no later
    /// request, so a route that passes is the named project's for every read and write on it. The answer
    /// `project_mismatch` refuses the route as one that [`Unreachable::Moved`]. An `unavailable` state, as of a store that
    /// is not open, which the daemon answers ahead of the comparison, leaves the route standing and unchecked, since the
    /// contract says that Bind binds such a daemon. Every other end of that read, a call that failed and an answer of no
    /// such shape among them, refuses the route as one that did not open. A refused route is closed by its holder: Bind's
    /// with its connection, and one of a `reach` from the list that holds it since its open, so the route of a `reach`
    /// that its caller drops during this read is closed by the next one.
    async fn held(&self) -> Result<(), Unreachable> {
        let shown = self.request(&self.body("kernel.project.show")).await;
        let state = &shown.as_ref().unwrap_or(&Value::Null)["state"];
        let moved = json!({"kind": "invalid", "reason": "project_mismatch"});
        match state["kind"].as_str() {
            Some(AVAILABLE | "unavailable") => Ok(()),
            _ if *state == moved => Err(Unreachable::Moved),
            _ => Err(Unreachable::Down(Cause::RouteNotOpened)),
        }
    }

    /// The root the route was opened with.
    pub(crate) fn project_root(&self) -> &Path {
        &self.project_root
    }

    /// A request body of `method` for the route's session and root.
    pub(crate) fn body(&self, method: &str) -> Value {
        json!({
            "method": method,
            "session_id": self.session,
            "project_root": self.project_root.to_string_lossy(),
        })
    }

    /// Sends one request body with `limit` as the total budget of the call. A failure names the client's code and
    /// whether the request may have taken effect. The time that encoding the body takes is taken from `limit`, and a
    /// call whose limit is spent by then is not sent. That narrows what can begin behind a deadline and does not end
    /// it: the daemon counts its own bound from its receipt, and a pause can fall behind this check.
    async fn send(&self, body: &Value, limit: Duration) -> Result<Vec<u8>, Failure> {
        let entered = tokio::time::Instant::now();
        let bytes = body.to_string().into_bytes();
        let options = RequestOptions {
            timeout: limit.saturating_sub(entered.elapsed()),
            ..RequestOptions::default()
        };
        let response = self
            .client
            .request(self.route, bytes, options)
            .await
            .map_err(|error| failure_of(error.outcome(), error.code()))?;
        Ok(response.body)
    }

    /// [`Route::send`] for a call of the seam.
    async fn call(&self, body: &Value, limit: Duration) -> Result<Vec<u8>, CallFailed> {
        let answer = self.send(body, limit).await;
        answer.map_err(|failure| CallFailed::from(failure).on(self.client.is_live()))
    }

    /// Sends one request body under the client's default budget and decodes its JSON answer.
    pub(crate) async fn request(&self, body: &Value) -> Result<Value, Failure> {
        let body = self.send(body, RequestOptions::default().timeout).await?;
        serde_json::from_slice(&body).map_err(|_| Failure::Unknown("unparsed_answer".to_owned()))
    }

    /// Ends the route's client, and with it every route of the connection.
    pub(crate) async fn close(self) {
        let _ = self.client.close().await;
    }
}

/// A request the client did not send, one the host refused before dispatching it, or one the daemon refused with
/// `host.invalid_params` took no effect; every other failure may have.
fn failure_of(outcome: SendOutcome, code: &str) -> Failure {
    if outcome == SendOutcome::NotSent || NOT_DISPATCHED.contains(&code) {
        Failure::NoEffect(code.to_owned())
    } else {
        Failure::Unknown(code.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::path::Path;
    use std::sync::Mutex;
    use std::time::Duration;

    use portable_contract::{BindRequest, Refusal};
    use tokio::time::Instant;

    use super::{
        BUSY_WINDOW, CallFailed, Cause, ConnectionInfo, Daemon, Failure, NotOpened, PAUSE, Rows,
        SendOutcome, Unreachable, Value, connect_failed, failure_of, open, own_publication,
    };
    use crate::GatewayConfig;
    use crate::identity::Identity;

    /// Each code the internal client's connect answers, and one it does not define: only `setup_failed`, which the
    /// client makes behind the daemon's authentication, is a daemon that gave no connection. Every other failure keeps
    /// the code as its cause, a rejected publication as an absent one and an undefined code as `connect_failed`.
    #[test]
    fn a_connect_is_busy_only_where_the_client_answers_setup_failed() {
        // A cause is compared by its word in the log.
        let read = |code| match connect_failed(code) {
            Unreachable::Busy => None,
            Unreachable::Down(cause) => Some(serde_json::to_value(cause).unwrap()),
            Unreachable::Full | Unreachable::Moved => unreachable!("a connect opens no route"),
        };
        let cases = [
            ("setup_failed", None),
            ("handshake_timeout", Some("handshake_timeout")),
            ("discovery_failed", Some("discovery_failed")),
            ("discovery_replaced", Some("discovery_replaced")),
            ("discovery_insecure", Some("discovery_insecure")),
            ("discovery_rejected", Some("discovery_failed")),
            ("dial_failed", Some("dial_failed")),
            ("authentication_failed", Some("authentication_failed")),
            ("connection_retired", Some("connection_retired")),
            ("a_code_the_client_does_not_define", Some("connect_failed")),
        ];
        for (code, failure) in cases {
            assert_eq!(read(code), failure.map(Value::from), "{code}");
        }
    }

    #[test]
    fn a_publication_is_taken_only_where_it_names_the_socket_beside_its_connection_file() {
        let here = std::env::current_dir().unwrap();
        // The crate's source directory exists, and `climbing` spells it through `..`.
        assert!(here.join("src").is_dir(), "{here:?} holds no src");
        let (working, climbing) = (here.join("setup.sock"), here.join("src/../src/setup.sock"));
        let (working, climbing) = (working.to_str().unwrap(), climbing.to_str().unwrap());
        // The socket beside the working directory itself, which an empty path joined to that directory would name.
        let beside = here.with_file_name("setup.sock");
        let beside = beside.to_str().unwrap();
        let cases = [
            ("/a/run/connection.json", "/a/run/setup.sock", true),
            ("/a/run/connection.json", "/a//run/./setup.sock", true),
            ("/a/run/connection.json", "/b/run/setup.sock", false),
            ("/a/run/connection.json", "/a/run/other.sock", false),
            ("/a/run/connection.json", "/a/run/b/setup.sock", false),
            ("/a/run/connection.json", "/a/x/../run/setup.sock", false),
            ("src/connection.json", climbing, false),
            ("connection.json", working, true),
            ("", working, false),
            ("", beside, false),
        ];
        for (connection_file, setup_socket, taken) in cases {
            let publication = ConnectionInfo {
                setup_socket: setup_socket.to_owned(),
                key: Vec::new(),
                daemon_id: Default::default(),
                pid: 0,
                daemon_ver: String::new(),
                wire_digest: None,
            };
            assert_eq!(
                own_publication(Path::new(connection_file))(&publication),
                taken,
                "{connection_file:?} {setup_socket}"
            );
        }
    }

    #[test]
    fn only_an_unsent_or_undispatched_request_took_no_effect() {
        let cases = [
            (SendOutcome::NotSent, "client_closed", true),
            (SendOutcome::NotSent, "deadline_expired", true),
            (SendOutcome::Terminal, "host.server_busy", true),
            (SendOutcome::Terminal, "host.unknown_channel", true),
            (SendOutcome::Terminal, "host.invalid_params", true),
            (SendOutcome::Terminal, "handler_failed", false),
            (SendOutcome::OutcomeUnknown, "connection_lost", false),
        ];
        for (outcome, code, no_effect) in cases {
            let failure = failure_of(outcome, code);
            let (Failure::NoEffect(named) | Failure::Unknown(named)) = &failure;
            assert_eq!(named, code);
            assert_eq!(
                matches!(failure, Failure::NoEffect(_)),
                no_effect,
                "{outcome:?} {code}"
            );
        }
    }

    #[test]
    fn a_call_fails_with_its_route_and_its_connection_standing_unless_one_ended() {
        let kind = |code: &str| CallFailed::from(Failure::Unknown(code.to_owned()));
        assert_eq!(kind("deadline_expired"), CallFailed::Answered);
        assert_eq!(kind("host.server_busy"), CallFailed::Answered);
        assert_eq!(kind("host.unknown_channel"), CallFailed::RouteEnded);
        assert_eq!(kind("write_failed"), CallFailed::Unanswered);
        assert_eq!(kind("eof"), CallFailed::Unanswered);
        assert_eq!(kind("host.cancelled"), CallFailed::RouteEnded);
        for refused in [
            "writer_queue_full",
            "queued_byte_capacity",
            "pending_capacity",
            "body_too_large",
            "unexpected_stream",
        ] {
            assert_eq!(kind(refused), CallFailed::Answered, "{refused}");
        }
        // A route that ended as its connection did is the connection's loss, and no other failure is.
        let on = |code, is_live| kind(code).on(is_live);
        assert_eq!(on("route_not_live", true), CallFailed::RouteEnded);
        assert_eq!(on("route_not_live", false), CallFailed::Unanswered);
        assert_eq!(on("host.server_busy", false), CallFailed::Answered);
        let closed = CallFailed::from(Failure::NoEffect("client_closed".to_owned()));
        assert_eq!(closed, CallFailed::Unanswered);
        for (outcome, code, expected) in [
            (
                SendOutcome::NotSent,
                "writer_queue_full",
                CallFailed::Answered,
            ),
            (
                SendOutcome::Terminal,
                "host.server_busy",
                CallFailed::Answered,
            ),
            (
                SendOutcome::Terminal,
                "host.unknown_channel",
                CallFailed::RouteEnded,
            ),
        ] {
            let failure = failure_of(outcome, code);
            assert!(matches!(failure, Failure::NoEffect(_)), "{code}");
            assert_eq!(CallFailed::from(failure), expected, "{code}");
        }
    }

    /// A daemon double for route opens. Each `script` entry specifies the delay and result for one route open
    /// attempt. `Refusing` records attempt starts on Tokio's paused test clock.
    struct Refusing {
        script: Mutex<VecDeque<(Duration, Result<(), Unreachable>)>>,
        starts: Mutex<Vec<Instant>>,
    }

    impl Refusing {
        /// Attempts that fail as `failures` give, each at once.
        fn new(failures: impl IntoIterator<Item = Unreachable>) -> Self {
            Self::timed(
                failures
                    .into_iter()
                    .map(|failure| (Duration::ZERO, Err(failure))),
            )
        }

        fn timed(script: impl IntoIterator<Item = (Duration, Result<(), Unreachable>)>) -> Self {
            Self {
                script: Mutex::new(script.into_iter().collect()),
                starts: Mutex::new(Vec::new()),
            }
        }

        /// Bind's route open for an unmapped workspace, and the attempts it made.
        async fn open_unmapped(&self) -> (Result<(), NotOpened>, usize) {
            let request = BindRequest {
                request_id: "b-1".to_owned(),
                versions: vec![1],
                workspace: "ws-alpha".to_owned(),
                principal: "p-1".to_owned(),
                host_session: "s-1".to_owned(),
                sources: vec!["memory".to_owned()],
                operations: vec!["find".to_owned()],
                directory: None,
                existing_project: false,
            };
            let identity = Identity::of(&request).ok().unwrap();
            let config = GatewayConfig::new("/no/connection/file");
            let opened = open(self, &config, &identity).await.map(|_| ());
            (opened, self.starts.lock().unwrap().len())
        }

        /// `schedule` returns the open result, millisecond offsets from the first attempt's start, and elapsed
        /// milliseconds for `open_unmapped`.
        async fn schedule(&self) -> (Result<(), NotOpened>, Vec<u128>, u128) {
            let started = Instant::now();
            let (opened, _) = self.open_unmapped().await;
            let answered = started.elapsed().as_millis();
            let starts = self.starts.lock().unwrap();
            let after = starts.iter().map(|start| (*start - starts[0]).as_millis());
            (opened, after.collect(), answered)
        }
    }

    impl Daemon for Refusing {
        type Route = ();

        async fn open(
            &self,
            _root: &Path,
            _session: &str,
            _: Option<&str>,
        ) -> Result<(), Unreachable> {
            self.starts.lock().unwrap().push(Instant::now());
            let next = self.script.lock().unwrap().pop_front();
            let (takes, answer) = next.unwrap_or((Duration::ZERO, Ok(())));
            // An attempt of no duration answers without yielding, so only the route's open can yield between two.
            if !takes.is_zero() {
                tokio::time::sleep(takes).await;
            }
            answer
        }

        async fn read(&self, _: &(), _: Rows<'_>, _: Duration) -> Result<Vec<u8>, CallFailed> {
            unreachable!("the open alone is tried")
        }

        async fn chain(&self, _: &(), _: &[&str], _: Duration) -> Result<Vec<u8>, CallFailed> {
            unreachable!("the open alone is tried")
        }
    }

    #[tokio::test(start_paused = true)]
    async fn bind_tries_a_busy_connect_again_inside_the_window_alone() {
        use Unreachable::{Busy, Down};
        let ms = Duration::from_millis;
        let busy = Err((Refusal::DaemonBusy, None));
        let unreachable = |cause| Err((Refusal::DaemonUnreachable, Some(cause)));
        let dial = Cause::DialFailed;
        let always_busy = (0..12).map(|attempt| attempt * 5).collect::<Vec<_>>();
        // `starts` and `answered` measure milliseconds from the first attempt.
        #[rustfmt::skip]
        let cases = [
            (Refusing::new([Busy, Busy]), Ok(()), vec![0, 5, 10], 10),
            (Refusing::new([Busy, Down(dial), Busy]), unreachable(dial), vec![0, 5], 5),
            (Refusing::new([Down(Cause::RouteNotOpened)]), unreachable(Cause::RouteNotOpened), vec![0], 0),
            // A root that the daemon resolved elsewhere is refused at once, for a workspace of its own identity with the
            // word of the reserved path.
            (Refusing::new([Busy, Unreachable::Moved, Busy]), Err((Refusal::ReservedPathPresent, None)), vec![0, 5], 5),
            (Refusing::new([Busy; 1000]), busy, always_busy, 60),
            (Refusing::timed([(ms(25), Err(Busy)); 10]), busy, vec![0, 30], 60),
            (Refusing::timed([(ms(27), Err(Busy)), (ms(25), Err(Busy))]), busy, vec![0, 32], 60),
            (Refusing::timed([(ms(29), Err(Busy)); 2]), busy, vec![0, 34], 63),
            (Refusing::timed([(ms(54), Err(Busy))]), Ok(()), vec![0, 59], 59),
            (Refusing::timed([(ms(55), Err(Busy))]), busy, vec![0], 60),
            (Refusing::timed([(ms(0), Err(Busy)), (ms(80), Ok(()))]), Ok(()), vec![0, 5], 85),
            (Refusing::timed([(ms(0), Err(Busy)), (ms(80), Err(Down(dial)))]), unreachable(dial), vec![0, 5], 85),
            // A project that has its share is asked again for a second, twenty times at the most.
            (Refusing::timed([(ms(10), Err(Unreachable::Full))]), Ok(()), vec![0, 60], 60),
            (Refusing::timed([(ms(10), Err(Unreachable::Full)); 30]), busy, (0..17).map(|at| at * 60).collect(), 1_000),
            (Refusing::timed([(ms(10), Err(Unreachable::Full)), (ms(1), Err(Busy))]), busy, vec![0, 60], 61),
        ];
        for (daemon, outcome, starts, answered) in cases {
            assert_eq!(daemon.schedule().await, (outcome, starts, answered));
        }
    }

    /// The 5 ms retry pause lets `ticking` finish its 1 ms sleep before `open_unmapped` returns.
    #[tokio::test(start_paused = true)]
    async fn the_pause_between_two_attempts_yields_to_the_runtime() {
        let ticked = std::cell::Cell::new(false);
        let daemon = Refusing::new([Unreachable::Busy, Unreachable::Busy]);
        let opening = async { (daemon.open_unmapped().await, ticked.get()) };
        let ticking = async {
            tokio::time::sleep(Duration::from_millis(1)).await;
            ticked.set(true);
        };
        let ((opened, seen), ()) = tokio::join!(opening, ticking);
        assert_eq!(opened, (Ok(()), 3));
        assert!(seen, "no task ran during the pauses");
    }

    #[test]
    fn the_contract_document_states_the_window_and_the_pause() {
        use host_runtime::{
            CLIENT_HANDSHAKE_TIMEOUT, CLIENT_ROUTE_OPEN_TIMEOUT, CLIENT_SHUTDOWN_TIMEOUT,
        };
        let document = include_str!("../../../docs/portable-contract.md");
        let seconds = |bound: Duration| {
            assert_eq!(
                bound.subsec_nanos(),
                0,
                "the document states {bound:?} in whole seconds"
            );
            bound.as_secs()
        };
        let joined = document.split_whitespace().collect::<Vec<_>>().join(" ");
        for stated in [
            format!(
                "after a pause of {} ms while {} ms have not passed since its first attempt started",
                PAUSE.as_millis(),
                BUSY_WINDOW.as_millis()
            ),
            format!(
                "bounds at {} s for a connect",
                seconds(CLIENT_HANDSHAKE_TIMEOUT)
            ),
            format!(
                "route, which the internal client bounds at {} s",
                seconds(CLIENT_ROUTE_OPEN_TIMEOUT)
            ),
            format!(
                "close, which the internal client bounds at {} s",
                seconds(CLIENT_SHUTDOWN_TIMEOUT)
            ),
        ] {
            assert!(joined.contains(&stated), "the document states {stated:?}");
        }
    }
}
