//! The gateway's one way to the daemon: the seam [`Daemon`], which offers a route's open, the ungated
//! `kernel.read` of the explicit-search surface and a chain lookup through `kernel.chain`, and nothing else; and
//! [`Wire`], the seam over the internal client.
//!
//! The serving path reaches the daemon through the seam alone. The seeding function, which no request of the
//! contract reaches, sends its commit through a [`Route`] of its own: one of [`Wire`], or in the seeding mode one
//! of a client whose single discovery the mode's latch checks.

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

/// The route could not be opened. Each failed attempt is judged alone: a connect by the internal client's failure
/// code, and a route's open by its failure alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unreachable {
    /// The connect failed with `setup_failed`, which the internal client makes behind the daemon's authentication:
    /// as a rule, a running daemon that gave the connect no connection, in release 1 because every connection of
    /// the daemon is in use or its rings' charge is not yet refunded; the client also makes the code for some local
    /// setup failures, which read as busy too. A route's open, as Bind and the seeding function make it, tries the
    /// connect again inside [`BUSY_WINDOW`].
    Busy,
    /// Every other failure: no daemon answered at the connection file, the connect failed with another code, known
    /// or not, or the daemon did not open the route, which the internal client retries itself and whose last error
    /// does not show whether the cause passes by itself. No attempt follows.
    Down,
}

/// The time from the first connect of a route's open within which a further connect may start after one that
/// failed with [`Unreachable::Busy`], attempts and pauses both counted. An attempt that starts inside it runs to its
/// own answer.
pub const BUSY_WINDOW: Duration = Duration::from_millis(60);

/// The pause between two connects of one route's open.
const PAUSE: Duration = Duration::from_millis(5);

/// The failure of a connect whose internal client answered `code`.
fn connect_failed(code: &str) -> Unreachable {
    if code == "setup_failed" {
        Unreachable::Busy
    } else {
        Unreachable::Down
    }
}

/// A call that gave no page or chain answer. The variant says what became of the connection, which is what Find
/// needs to know: `Answered` where it stands, `Unanswered` where it ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallFailed {
    /// The call failed while the connection to the daemon stands: the daemon or the host answered it with an error,
    /// its time limit passed, or the internal client refused this one call and sent nothing, as it does while its
    /// pending calls, its queued bytes or its writer's queue are at their bound and for a body past its bound.
    Answered,
    /// The route or the connection to the daemon ended before the call got an answer.
    Unanswered,
}

/// The codes of a call whose route or connection has ended: the host's for a channel it no longer knows and for a route
/// it closes, a daemon handler's for a call it ends on its route's cancellation, the internal client's for a connection
/// it retired or a route no longer live, and every code the client settles a connection's pending calls with when it
/// retires or closes the connection (the codes its `retire` and `settle_all` are called with). A code this list lacks
/// reads as a standing connection, so a test holds the list to the client's source.
const ROUTE_ENDED: [&str; 23] = [
    "host.unknown_channel",
    "host.cancelled",
    "host.request_cancelled",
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
}

/// The daemon at a connection file, reached through the internal client, which holds the daemon's key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wire {
    connection_file: PathBuf,
    /// Prototype: whether a scan's `kernel.read` asks for the memory domain's decisions alone, and in which form. It
    /// is read once from the environment variable `EIDNARA_PROTOTYPE_MEMORY_ROWS`, so one build measures every
    /// form: unset for the whole surface, `query` for the selection in the kernel query, and any other value for
    /// the selection behind the kernel's chunks.
    memory_rows: Option<bool>,
    /// Prototype: the rows a scan's first page asks for, each later page asking twice the page before it up to the
    /// read route's 8,192; read once from `EIDNARA_PROTOTYPE_PAGE_ROWS`, and unset for the route's own page.
    first_page_rows: Option<usize>,
}

/// Prototype: the rows the next page of the scan in hand asks for. A gateway process holds one binding and works
/// one request at a time, so one scan runs at a time.
static NEXT_PAGE_ROWS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The most rows one page of the daemon's read holds.
const ROUTE_PAGE_ROWS: usize = 8_192;

impl Wire {
    pub(crate) fn new(connection_file: &Path) -> Self {
        Self {
            connection_file: connection_file.to_path_buf(),
            memory_rows: std::env::var_os("EIDNARA_PROTOTYPE_MEMORY_ROWS")
                .map(|form| form == "query"),
            first_page_rows: std::env::var("EIDNARA_PROTOTYPE_PAGE_ROWS")
                .ok()
                .and_then(|rows| rows.parse().ok())
                .filter(|rows| (1..=ROUTE_PAGE_ROWS).contains(rows)),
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

impl Daemon for Wire {
    type Route = Route;

    async fn open(&self, root: &Path, session: &str) -> Result<Route, Unreachable> {
        let client = Client::connect(&self.connection_file)
            .await
            .map_err(|error| connect_failed(error.code()))?;
        Route::opened(client, root, session).await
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
        if let Some(in_query) = self
            .memory_rows
            .filter(|_| !matches!(rows, Rows::Objects { .. }))
        {
            body["decisions_of"] = json!(crate::MEMORY_DOMAIN);
            body["in_query"] = json!(in_query);
        }
        if let Some(first) = self.first_page_rows {
            use std::sync::atomic::Ordering;
            let asked = match rows {
                Rows::Tip => Some(first),
                Rows::Next(_) => Some(NEXT_PAGE_ROWS.load(Ordering::Relaxed).max(first)),
                Rows::Objects { .. } => None,
            };
            if let Some(asked) = asked {
                NEXT_PAGE_ROWS.store((asked * 2).min(ROUTE_PAGE_ROWS), Ordering::Relaxed);
                body["max_rows"] = json!(asked);
            }
        }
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
/// refusals for the identity first, then `daemon_busy` or `daemon_unreachable` when the route does not open.
///
/// A connect that the daemon refuses with [`Unreachable::Busy`] is tried again after a pause on a timer, as long as
/// [`BUSY_WINDOW`] has not passed since the first attempt started, and answers `daemon_busy` once it has; an attempt
/// that fails otherwise answers `daemon_unreachable` at once. A failed attempt leaves no route, and no attempt
/// starts a daemon.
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
    open_with(config, identity, async |root: &Path, session: &str| {
        daemon.open(root, session).await
    })
    .await
}

/// [`open`] with `open_route` in place of a daemon's open. Each attempt calls a clone of `open_route`: a bound of
/// `AsyncFn` in its place leaves the future of a caller such as [`seed`](crate::seed) failing the `Send` check of
/// the daemon's tests.
pub(crate) async fn open_with<R>(
    config: &GatewayConfig,
    identity: &Identity<'_>,
    open_route: impl AsyncFnOnce(&Path, &str) -> Result<R, Unreachable> + Clone,
) -> Result<(R, PathBuf), Refusal> {
    let derive = || {
        identity.check_reserved(config)?;
        identity.project_root(config)
    };
    let project_root = derive()?;
    let session = identity.session();
    let started = tokio::time::Instant::now();
    let route = loop {
        match open_route.clone()(&project_root, &session).await {
            Ok(route) => break route,
            Err(Unreachable::Down) => return Err(Refusal::DaemonUnreachable),
            Err(Unreachable::Busy) => {
                let paused = tokio::time::Instant::now() + PAUSE;
                tokio::time::sleep_until(paused.min(started + BUSY_WINDOW)).await;
            }
        }
        if started.elapsed() >= BUSY_WINDOW {
            return Err(Refusal::DaemonBusy);
        }
    };
    config.between_resolutions();
    match derive() {
        Ok(root) if root.as_os_str() == project_root.as_os_str() => Ok((route, project_root)),
        Ok(_moved) => Err(Refusal::DirectoryUnresolved),
        Err(refusal) => Err(refusal),
    }
}

impl Route {
    /// The route of `client` at `root` with `session`, on the module `context` with harness `cli`; the client is
    /// closed where the route does not open.
    pub(crate) async fn opened(
        client: Client,
        root: &Path,
        session: &str,
    ) -> Result<Self, Unreachable> {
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
            Ok(route) => Ok(Self {
                client,
                route,
                project_root: root.to_path_buf(),
                session: session.to_owned(),
            }),
            Err(_) => {
                let _ = client.close().await;
                Err(Unreachable::Down)
            }
        }
    }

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
    use std::collections::VecDeque;
    use std::path::Path;
    use std::sync::Mutex;
    use std::time::Duration;

    use portable_contract::{BindRequest, Refusal};
    use tokio::time::Instant;

    use super::{
        BUSY_WINDOW, CallFailed, Daemon, Failure, PAUSE, Rows, SendOutcome, Unreachable,
        connect_failed, failure_of, open,
    };
    use crate::GatewayConfig;
    use crate::identity::Identity;

    /// Each code the internal client's connect answers, and one it does not define: only `setup_failed`, which the
    /// client makes behind the daemon's authentication, is a daemon that gave no connection.
    #[test]
    fn a_connect_is_busy_only_where_the_client_answers_setup_failed() {
        let cases = [
            ("setup_failed", Unreachable::Busy),
            ("handshake_timeout", Unreachable::Down),
            ("discovery_failed", Unreachable::Down),
            ("discovery_replaced", Unreachable::Down),
            ("discovery_insecure", Unreachable::Down),
            ("dial_failed", Unreachable::Down),
            ("authentication_failed", Unreachable::Down),
            ("connection_retired", Unreachable::Down),
            ("a_code_the_client_does_not_define", Unreachable::Down),
        ];
        for (code, failure) in cases {
            assert_eq!(connect_failed(code), failure, "{code}");
        }
    }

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
            "queued_byte_capacity",
            "pending_capacity",
            "body_too_large",
            "unexpected_stream",
        ] {
            assert_eq!(kind(refused), CallFailed::Answered, "{refused}");
        }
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
                CallFailed::Unanswered,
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
        async fn open_unmapped(&self) -> (Result<(), Refusal>, usize) {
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
        async fn schedule(&self) -> (Result<(), Refusal>, Vec<u128>, u128) {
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

        async fn open(&self, _root: &Path, _session: &str) -> Result<(), Unreachable> {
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
        let (busy, unreachable) = (Err(Refusal::DaemonBusy), Err(Refusal::DaemonUnreachable));
        let always_busy = (0..12).map(|attempt| attempt * 5).collect::<Vec<_>>();
        // `starts` and `answered` measure milliseconds from the first attempt.
        #[rustfmt::skip]
        let cases = [
            (Refusing::new([Busy, Busy]), Ok(()), vec![0, 5, 10], 10),
            (Refusing::new([Busy, Down, Busy]), unreachable, vec![0, 5], 5),
            (Refusing::new([Down]), unreachable, vec![0], 0),
            (Refusing::new([Busy; 1000]), busy, always_busy, 60),
            (Refusing::timed([(ms(25), Err(Busy)); 10]), busy, vec![0, 30], 60),
            (Refusing::timed([(ms(27), Err(Busy)), (ms(25), Err(Busy))]), busy, vec![0, 32], 60),
            (Refusing::timed([(ms(29), Err(Busy)); 2]), busy, vec![0, 34], 63),
            (Refusing::timed([(ms(54), Err(Busy))]), Ok(()), vec![0, 59], 59),
            (Refusing::timed([(ms(55), Err(Busy))]), busy, vec![0], 60),
            (Refusing::timed([(ms(0), Err(Busy)), (ms(80), Ok(()))]), Ok(()), vec![0, 5], 85),
            (Refusing::timed([(ms(0), Err(Busy)), (ms(80), Err(Down))]), unreachable, vec![0, 5], 85),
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
