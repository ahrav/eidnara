//! The gateway's one way to the daemon: the seam [`Daemon`], which offers a route's open, the ungated
//! `kernel.read` of the explicit-search surface and a chain lookup through `kernel.chain`, and nothing else; and
//! [`Wire`], the seam over the internal client.
//!
//! The serving path reaches the daemon through the seam alone. The seeding function, which no request of the
//! contract reaches, sends its commit through a [`Route`] of [`Wire`] of its own.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::time::Duration;

use host_runtime::{
    Client, ClientRoute, RequestOptions, RouteIdentity, RouteTarget, SendOutcome, TargetKind,
};
use portable_contract::Refusal;
use serde_json::{Value, json};

use crate::GatewayConfig;
use crate::identity::Identity;

/// The module every route of the gateway is opened on.
const MODULE: &str = "context";

/// The harness every route of the gateway is bound with, as any command-line client binds.
pub const HARNESS: &str = "cli";

/// The surface every page of a scan reads: the one the plugins' explicit search reads.
const SURFACE: &str = "explicit_search";

/// The host's error codes that the wire defines as answered before any dispatch.
const NOT_DISPATCHED: [&str; 2] = ["host.server_busy", "host.unknown_channel"];

/// The route could not be opened: no daemon answered at the connection file, or it refused the route.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unreachable;

/// Why a bound gateway's route did not open again for a request ([`Daemon::reopen`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reopen {
    /// A running daemon authenticated the connect and gave it no connection (the internal client's
    /// `setup_failed`): as a rule every connection of the daemon is in use, so a later attempt may pass.
    Busy,
    /// Every other failure: no daemon answered at the connection file, or it did not open the route.
    Down,
}

/// A call that gave no page or chain answer. The variant says what became of the connection, which is what Find
/// needs to know: `Answered` where it stands, `Unanswered` where it ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallFailed {
    /// The call failed while the connection to the daemon stands: the daemon or the host answered it with an error,
    /// its time limit passed, or the internal client refused this one call and sent nothing, as it does while its
    /// queue or its pending calls are full and for a body past its bound.
    Answered,
    /// The route or the connection to the daemon ended before the call got an answer.
    Unanswered,
}

/// The codes of a call whose route or connection has ended: the host's for a channel it no longer knows and for a
/// route it closes, the internal client's for a connection it retired or a route no longer live, and every code the
/// client settles a connection's pending calls with when it retires or closes the connection (the codes its
/// `retire` and `settle_all` are called with). A code this list lacks reads as a standing connection, so a test
/// holds the list to the client's source.
const ROUTE_ENDED: [&str; 22] = [
    "host.unknown_channel",
    "host.cancelled",
    "connection_retired",
    "client_closed",
    "generation_retired",
    "route_not_live",
    "route_gone",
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
}

impl From<Failure> for CallFailed {
    /// A call whose route or connection has ended got no answer; every other failure, a passed time limit, an error
    /// of the host and a refusal of the client for this call alone among them, leaves the connection standing.
    fn from(failure: Failure) -> Self {
        let (Failure::NoEffect(code) | Failure::Unknown(code)) = failure;
        if ROUTE_ENDED.contains(&code.as_str()) {
            Self::Unanswered
        } else {
            Self::Answered
        }
    }
}

/// Where a later page of a scan continues: the first page's snapshot, and the last row read so far in serving
/// order, by its `created_commit_seq` and `object_id`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NextPage {
    pub as_of: u64,
    pub created_commit_seq: u64,
    pub object_id: String,
}

/// The rows a call of `kernel.read` on the explicit-search surface asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rows<'a> {
    /// The first page of the surface at the tip.
    Tip,
    /// A later page of a scan.
    Next(&'a NextPage),
    /// `Objects` reads rows for `ids`, 1 to 64 of them, at snapshot `as_of`, or at the tip when `as_of` is `None`.
    Objects {
        ids: &'a [&'a str],
        as_of: Option<u64>,
    },
}

/// The daemon as the gateway reaches it. Each call takes the time left to the operation as its limit, and each
/// answer is the daemon's response body, which the gateway decodes.
pub trait Daemon: Sync {
    /// A route bound to one project root and session.
    type Route: Send + Sync;

    /// Opens a route on the module `context` with harness `cli`, at `root` with `session`.
    fn open(
        &self,
        root: &Path,
        session: &str,
    ) -> impl Future<Output = Result<Self::Route, Unreachable>> + Send;

    /// The ungated `kernel.read` of the explicit-search surface for `rows`.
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

    /// Opens again the route of a binding that returned its connection, at the root and with the session its
    /// Bind resolved. A seam that does not tell a busy daemon from a lost one answers [`Reopen::Down`].
    fn reopen(
        &self,
        root: &Path,
        session: &str,
    ) -> impl Future<Output = Result<Self::Route, Reopen>> + Send {
        async move {
            self.open(root, session)
                .await
                .map_err(|Unreachable| Reopen::Down)
        }
    }

    /// Ends `route` and returns its connection to the daemon. A seam with nothing to end drops the route.
    fn close(&self, route: Self::Route) -> impl Future<Output = ()> + Send {
        async move { drop(route) }
    }

    /// The id of the daemon that authenticated `route`'s connection, which a binding pins at Bind and holds every
    /// later route to. A seam that stands for one daemon answers no bytes.
    fn instance(&self, _route: &Self::Route) -> Vec<u8> {
        Vec::new()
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
    /// identities only.
    #[cfg(feature = "test-support")]
    pub fn at(connection_file: &Path) -> Self {
        Self::new(connection_file)
    }
}

impl Wire {
    /// The connect and the route's open behind [`Daemon::open`] and [`Daemon::reopen`].
    async fn connect(&self, root: &Path, session: &str) -> Result<Route, Reopen> {
        let client = Client::connect(&self.connection_file)
            .await
            .map_err(|error| {
                if error.code() == "setup_failed" {
                    Reopen::Busy
                } else {
                    Reopen::Down
                }
            })?;
        let target = RouteTarget {
            module_id: MODULE.to_owned(),
            kind: TargetKind::ToolProvider,
        };
        let route_identity = RouteIdentity {
            project_root: root.to_path_buf(),
            harness: HARNESS.to_owned(),
            session: session.to_owned(),
            consumer_module_id: None,
            consumer_launch_nonce: None,
            consumer_capabilities: Vec::new(),
            admission_facts: None,
            credential_fingerprints: Default::default(),
        };
        match client.open_route(target, route_identity).await {
            Ok(route) => Ok(Route {
                client,
                route,
                project_root: root.to_path_buf(),
                session: session.to_owned(),
            }),
            Err(_) => {
                let _ = client.close().await;
                Err(Reopen::Down)
            }
        }
    }
}

impl Daemon for Wire {
    type Route = Route;

    async fn open(&self, root: &Path, session: &str) -> Result<Route, Unreachable> {
        self.connect(root, session).await.map_err(|_| Unreachable)
    }

    async fn reopen(&self, root: &Path, session: &str) -> Result<Route, Reopen> {
        self.connect(root, session).await
    }

    async fn close(&self, route: Route) {
        route.close().await;
    }

    fn instance(&self, route: &Route) -> Vec<u8> {
        route.client.daemon_id().to_vec()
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
        match rows {
            Rows::Tip => {}
            Rows::Next(next) => {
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
        route.send(&body, limit).await.map_err(CallFailed::from)
    }

    async fn chain(
        &self,
        route: &Route,
        ids: &[&str],
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        let mut body = route.body("kernel.chain");
        body["ids"] = json!(ids);
        route.send(&body, limit).await.map_err(CallFailed::from)
    }
}

/// Why a request through a route gave no answer to read.
pub(crate) enum Failure {
    /// The request was not sent, or the host refused it before dispatching it: it took no effect.
    NoEffect(String),
    /// The request may have reached the daemon and taken effect.
    Unknown(String),
}

/// One route of [`Wire`], bound to a workspace's root and session. The client inside holds the daemon's key, and
/// nothing here hands the client out.
pub struct Route {
    client: Client,
    route: ClientRoute,
    project_root: PathBuf,
    session: String,
}

/// Opens a route through `daemon` with the root and the session `identity`'s request derives. It answers Bind's
/// refusals for the identity first, then `daemon_unreachable` when the route does not open.
///
/// The identity is derived once more behind the daemon's resolution, and the route is dropped, which ends it, and
/// refused where it no longer stands: for an unmapped workspace while anything stands at the reserved path, and for
/// a mapped one where its directory no longer resolves to the root the route was opened with. A change that comes
/// and goes between the two resolutions is the residual the crate's documentation names.
pub(crate) async fn open<D: Daemon>(
    daemon: &D,
    config: &GatewayConfig,
    identity: &Identity<'_>,
) -> Result<(D::Route, PathBuf), Refusal> {
    let derive = || {
        identity.check_reserved(config)?;
        identity.project_root(config)
    };
    let project_root = derive()?;
    let session = identity.session();
    let route = daemon
        .open(&project_root, &session)
        .await
        .map_err(|Unreachable| Refusal::DaemonUnreachable)?;
    config.between_resolutions();
    match derive() {
        Ok(root) if root.as_os_str() == project_root.as_os_str() => Ok((route, project_root)),
        Ok(_moved) => Err(Refusal::DirectoryUnresolved),
        Err(refusal) => Err(refusal),
    }
}

impl Route {
    /// The root the route was opened with.
    pub(crate) fn project_root(&self) -> &Path {
        &self.project_root
    }

    /// The session the route was opened with.
    pub(crate) fn session(&self) -> &str {
        &self.session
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
    /// whether the request may have taken effect.
    async fn send(&self, body: &Value, limit: Duration) -> Result<Vec<u8>, Failure> {
        let options = RequestOptions {
            timeout: limit,
            ..RequestOptions::default()
        };
        let response = self
            .client
            .request(self.route, body.to_string().into_bytes(), options)
            .await
            .map_err(|error| failure_of(error.outcome(), error.code()))?;
        Ok(response.body)
    }

    /// Sends one request body under the client's default budget and decodes its JSON answer.
    pub(crate) async fn request(&self, body: &Value) -> Result<Value, Failure> {
        let body = self.send(body, RequestOptions::default().timeout).await?;
        serde_json::from_slice(&body).map_err(|_| Failure::Unknown("unparsed_answer".to_owned()))
    }

    /// Ends the route and its client.
    pub(crate) async fn close(self) {
        let _ = self.client.close().await;
    }
}

/// A request the client did not send, or one the host refused before dispatching it, took no effect; every other
/// failure may have.
fn failure_of(outcome: SendOutcome, code: &str) -> Failure {
    if outcome == SendOutcome::NotSent || NOT_DISPATCHED.contains(&code) {
        Failure::NoEffect(code.to_owned())
    } else {
        Failure::Unknown(code.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::{CallFailed, Failure, SendOutcome, failure_of};

    #[test]
    fn only_an_unsent_or_undispatched_request_took_no_effect() {
        let cases = [
            (SendOutcome::NotSent, "client_closed", true),
            (SendOutcome::NotSent, "deadline_expired", true),
            (SendOutcome::Terminal, "host.server_busy", true),
            (SendOutcome::Terminal, "host.unknown_channel", true),
            (SendOutcome::Terminal, "host.invalid_params", false),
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
    fn a_call_fails_with_its_connection_standing_unless_the_connection_ended() {
        let kind = |code: &str| CallFailed::from(Failure::Unknown(code.to_owned()));
        assert_eq!(kind("deadline_expired"), CallFailed::Answered);
        assert_eq!(kind("host.server_busy"), CallFailed::Answered);
        assert_eq!(kind("host.unknown_channel"), CallFailed::Unanswered);
        assert_eq!(kind("write_failed"), CallFailed::Unanswered);
        assert_eq!(kind("eof"), CallFailed::Unanswered);
        assert_eq!(kind("host.cancelled"), CallFailed::Unanswered);
        for refused in [
            "writer_queue_full",
            "pending_capacity",
            "body_too_large",
            "unexpected_stream",
        ] {
            assert_eq!(kind(refused), CallFailed::Answered, "{refused}");
        }
        let closed = CallFailed::from(Failure::NoEffect("client_closed".to_owned()));
        assert_eq!(closed, CallFailed::Unanswered);
    }
}
