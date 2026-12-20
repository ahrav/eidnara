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

/// A call that gave no page or chain answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallFailed {
    /// The call failed while the connection to the daemon stands: the daemon answered it with an error, or its time
    /// limit passed.
    Answered,
    /// The connection to the daemon ended before the call got an answer.
    Unanswered,
}

/// The codes of a call whose route or connection has ended: the host's for a channel it no longer knows and for a
/// route it closes, the internal client's for a connection it retired or a route no longer live, and the codes the
/// client settles a connection's pending calls with when it retires the connection.
const ROUTE_ENDED: [&str; 18] = [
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
];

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
    /// `Objects` reads rows for `ids` at snapshot `as_of`, or at the tip when `as_of` is `None`.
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

    /// `kernel.chain` for `ids`. The answer holds one entry per id, in the order of `ids`, and Find pairs entries
    /// with ids by position.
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

impl Daemon for Wire {
    type Route = Route;

    async fn open(&self, root: &Path, session: &str) -> Result<Route, Unreachable> {
        let client = Client::connect(&self.connection_file)
            .await
            .map_err(|error| connect_failed(error.code()))?;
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
                Err(Unreachable::Down)
            }
        }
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
    let derive = || {
        identity.check_reserved(config)?;
        identity.project_root(config)
    };
    let project_root = derive()?;
    let session = identity.session();
    let started = tokio::time::Instant::now();
    let route = loop {
        match daemon.open(&project_root, &session).await {
            Ok(route) => break route,
            Err(Unreachable::Down) => return Err(Refusal::DaemonUnreachable),
            Err(Unreachable::Busy) => tokio::time::sleep(PAUSE).await,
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
    use std::time::{Duration, Instant};

    use portable_contract::{BindRequest, Refusal};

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
            "pending_capacity",
            "body_too_large",
            "unexpected_stream",
        ] {
            assert_eq!(kind(refused), CallFailed::Answered, "{refused}");
        }
        let closed = CallFailed::from(Failure::NoEffect("client_closed".to_owned()));
        assert_eq!(closed, CallFailed::Unanswered);
    }

    /// A daemon whose route's opens answer as `script` gives, one entry for each attempt, each after its time, and
    /// open at once when it is spent. It records when each attempt started.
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

        /// How long after the first attempt each later one started.
        fn started_after_the_first(&self) -> Vec<Duration> {
            let starts = self.starts.lock().unwrap();
            starts.iter().map(|start| *start - starts[0]).collect()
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

    /// A busy connect is tried again inside the window and binds once one passes; each attempt is judged alone, so
    /// one that fails otherwise ends the Bind with `daemon_unreachable`, and a first such failure has no second try.
    /// Attempts and pauses both count toward the window, no attempt starts once it has passed, an attempt in flight
    /// runs to its own answer, and the Bind answers `daemon_busy` past it.
    #[tokio::test]
    async fn bind_tries_a_busy_connect_again_inside_the_window_alone() {
        use Unreachable::{Busy, Down};
        assert_eq!(
            Refusing::new([Busy, Busy]).open_unmapped().await,
            (Ok(()), 3)
        );
        let refused = Err(Refusal::DaemonUnreachable);
        assert_eq!(
            Refusing::new([Busy, Down, Busy]).open_unmapped().await,
            (refused, 2)
        );
        assert_eq!(Refusing::new([Down]).open_unmapped().await, (refused, 1));

        let daemon = Refusing::new([Busy; 1000]);
        let started = Instant::now();
        let (opened, attempts) = daemon.open_unmapped().await;
        assert_eq!(opened, Err(Refusal::DaemonBusy));
        assert!(started.elapsed() >= BUSY_WINDOW);
        let starts = daemon.started_after_the_first();
        assert!(
            starts.iter().all(|start| *start < BUSY_WINDOW),
            "{starts:?}"
        );
        // Every attempt but the first starts behind a pause of at least its length.
        let most = BUSY_WINDOW.as_millis() / PAUSE.as_millis();
        assert!(
            (2..=most).contains(&(attempts as u128)),
            "{attempts} attempts"
        );

        // Busy attempts that each take 25 ms: the second starts at about 30 ms, and a third could start only at 60. A
        // runner that lags 30 ms past the first leaves room for one attempt alone.
        let slow = (Duration::from_millis(25), Err(Busy));
        let daemon = Refusing::timed([slow; 10]);
        let (opened, attempts) = daemon.open_unmapped().await;
        assert_eq!(opened, Err(Refusal::DaemonBusy));
        assert!(matches!(attempts, 1 | 2), "{attempts} attempts");

        // An attempt that started inside the window and answers past it is not cut.
        let late = (Duration::from_millis(80), Ok(()));
        let daemon = Refusing::timed([(Duration::ZERO, Err(Busy)), late]);
        let started = Instant::now();
        assert_eq!(daemon.open_unmapped().await, (Ok(()), 2));
        assert!(started.elapsed() >= Duration::from_millis(80));
    }

    /// The pause between two attempts awaits a timer: a task of the same runtime runs during it. A pause that blocks
    /// the thread would let the route's open finish before the task's first tick.
    #[tokio::test]
    async fn the_pause_between_two_attempts_yields_to_the_runtime() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let ticks = AtomicUsize::new(0);
        let done = std::sync::atomic::AtomicBool::new(false);
        let daemon = Refusing::new([Unreachable::Busy, Unreachable::Busy]);
        let opening = async {
            let opened = daemon.open_unmapped().await;
            done.store(true, Ordering::SeqCst);
            (opened, ticks.load(Ordering::SeqCst))
        };
        let ticking = async {
            while !done.load(Ordering::SeqCst) {
                tokio::time::sleep(Duration::from_millis(1)).await;
                ticks.fetch_add(1, Ordering::SeqCst);
            }
        };
        let ((opened, seen), ()) = tokio::join!(opening, ticking);
        assert_eq!(opened, (Ok(()), 3));
        assert!(seen > 0, "no tick ran during the pauses");
    }

    /// The contract document states the window and the pause of the route's open.
    #[test]
    fn the_contract_document_states_the_window_and_the_pause() {
        let document = include_str!("../../../docs/portable-contract.md");
        let stated = format!(
            "window of {} ms from its first attempt, with a pause of {} ms between attempts",
            BUSY_WINDOW.as_millis(),
            PAUSE.as_millis()
        );
        let joined = document.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(joined.contains(&stated), "the document states {stated:?}");
    }
}
