//! A prototype of the outside seat h72, off unless a caller builds its gateway with [`Gateway::pooled`], as the
//! `gateway` subcommand does where its idle setting is given: a
//! daemon seam whose route gives its connection back while the gateway has no request, and takes one again at the
//! next call.
//!
//! The daemon admits a bounded number of connections for all of its clients, and [`Wire`]'s route keeps one for the
//! binding's life, so a host binds no more gateways than the daemon has connections, however idle each is. A
//! database's connection pooler and a telephone exchange's trunk group give a scarce line to a caller only while
//! the caller talks. [`Pooled`] does that for a gateway: [`Daemon::idle`] ends the route and its connection, and the
//! next `kernel.read` or `kernel.chain` opens the route again, inside that call's own time limit, before it is
//! sent.
//!
//! A route opened again is the binding's own or none. It is opened under the binding's root and session, and only
//! where that root still names the project it named at Bind, before the open and once more behind it, as Bind's
//! two resolutions hold the first open: a mapped workspace's root is its own real path, byte for byte, which is
//! the rule the daemon holds each request's root to (`ProjectBinding::accepts`), and nothing stands at the reserved
//! path of an unmapped one. The directory a mapped Bind named is not read again, so a binding stays the project
//! it was bound to, as release 1's does. A connect the daemon has no connection for is tried again after Bind's
//! pause, while the call's limit lasts. Every other outcome leaves the gateway holding no connection and fails
//! the call:
//!
//! - no connection inside the call's limit, the daemon busy until then included, and a root that no longer
//!   stands fail the call as one the daemon answered with an error
//!   ([`CallFailed::Answered`]): the Find or the Read answers `unavailable`, and the gateway serves on;
//! - a daemon that is unreachable fails the call as an ended connection ([`CallFailed::Unanswered`]), so the
//!   gateway ends as it does where a held connection ends.
//!
//! A request that calls no daemon, a Find with no term among them, opens nothing. A gateway that holds no
//! connection does not see its daemon stop: a daemon started again under the same connection file serves the next
//! call, where a gateway that held its connection would have ended.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use portable_contract::BindRequest;
use tokio::sync::Mutex;
use tokio::time::Instant;

use crate::identity::Identity;
use crate::route::{CallFailed, Daemon, PAUSE, Rows, Unreachable, Wire};
use crate::{Gateway, GatewayConfig};

/// The daemon `D`, with routes that hold a connection only between a call and the next [`Daemon::idle`].
#[derive(Debug)]
pub struct Pooled<D> {
    daemon: D,
    config: GatewayConfig,
}

/// A route of [`Pooled`]: the daemon's route while the gateway holds a connection, and what opens it again.
pub struct PooledRoute<R> {
    /// The daemon's route, or `None` once the gateway gave its connection back.
    held: Mutex<Option<R>>,
    /// The root the route was first opened with, which every later open names and which must still stand then.
    root: PathBuf,
    /// Bind's request, which says whether the root is a mapped project's; empty until the binding stands.
    bind: OnceLock<BindRequest>,
}

impl<D: Daemon> Pooled<D> {
    /// `daemon` behind routes that give their connection back, opened again under `config`'s identity rules.
    pub(crate) fn new(daemon: D, config: GatewayConfig) -> Self {
        Self { daemon, config }
    }

    /// Opens the binding's route again where `held` is empty, inside `limit`, as the module's text states.
    async fn reopen(
        &self,
        route: &PooledRoute<D::Route>,
        held: &mut Option<D::Route>,
        limit: Duration,
    ) -> Result<(), CallFailed> {
        if held.is_some() {
            return Ok(());
        }
        let bind = route.bind.get().ok_or(CallFailed::Answered)?;
        let identity = Identity::of(bind).map_err(|_| CallFailed::Answered)?;
        // The root is held to what it named at Bind before the open and once more behind it, as Bind's two
        // resolutions hold the first open.
        let stands = || identity.stands(&self.config, &route.root);
        if !stands() {
            return Err(CallFailed::Answered);
        }
        let session = identity.session();
        let opening = async {
            loop {
                match self.daemon.open(&route.root, &session).await {
                    // The daemon has no connection to give: the call's own limit bounds the wait for one.
                    Err(Unreachable::Busy) => tokio::time::sleep(PAUSE).await,
                    opened => break opened,
                }
            }
        };
        match tokio::time::timeout(limit, opening).await {
            Ok(Ok(opened)) if stands() => {
                *held = Some(opened);
                Ok(())
            }
            Ok(Ok(moved)) => {
                self.daemon.close(moved).await;
                Err(CallFailed::Answered)
            }
            Ok(Err(Unreachable::Down)) => Err(CallFailed::Unanswered),
            Ok(Err(Unreachable::Busy)) | Err(_) => Err(CallFailed::Answered),
        }
    }
}

impl<D: Daemon> Daemon for Pooled<D> {
    type Route = PooledRoute<D::Route>;

    async fn open(&self, root: &Path, session: &str) -> Result<Self::Route, Unreachable> {
        let opened = self.daemon.open(root, session).await?;
        Ok(PooledRoute {
            held: Mutex::new(Some(opened)),
            root: root.to_path_buf(),
            bind: OnceLock::new(),
        })
    }

    async fn read(
        &self,
        route: &Self::Route,
        rows: Rows<'_>,
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        let started = Instant::now();
        let mut held = route.held.lock().await;
        self.reopen(route, &mut held, limit).await?;
        let opened = held.as_ref().ok_or(CallFailed::Answered)?;
        let left = limit.saturating_sub(started.elapsed());
        self.daemon.read(opened, rows, left).await
    }

    async fn chain(
        &self,
        route: &Self::Route,
        ids: &[&str],
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        let started = Instant::now();
        let mut held = route.held.lock().await;
        self.reopen(route, &mut held, limit).await?;
        let opened = held.as_ref().ok_or(CallFailed::Answered)?;
        let left = limit.saturating_sub(started.elapsed());
        self.daemon.chain(opened, ids, left).await
    }

    fn bound(&self, route: &Self::Route, request: &BindRequest) {
        let _ = route.bind.set(request.clone());
    }

    /// Ends the daemon's route, which gives its connection back; the next call opens one again.
    async fn idle(&self, route: &Self::Route) {
        if let Some(opened) = route.held.lock().await.take() {
            self.daemon.close(opened).await;
        }
    }

    async fn close(&self, route: Self::Route) {
        if let Some(opened) = route.held.into_inner() {
            self.daemon.close(opened).await;
        }
    }
}

impl Gateway<Pooled<Wire>> {
    /// An unbound gateway as [`Gateway::new`] makes one, whose binding gives its connection back at each
    /// [`Gateway::idle`] and takes one again at the next call to the daemon.
    pub fn pooled(config: GatewayConfig) -> Self {
        let daemon = Pooled::new(Wire::new(config.connection_file()), config.clone());
        Self::on(config, daemon)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use portable_contract::{
        BindBody, BindRequest, Coverage, FindBody, FindRequest, Freshness, ReadBody, ReadOutcome,
        ReadRequest,
    };
    use tokio::time::Instant;

    use super::Pooled;
    use crate::route::{CallFailed, Daemon, Rows, Unreachable};
    use crate::{Gateway, GatewayConfig, Received, internal_session, unmapped_root};

    /// What the daemon under the pool saw, in order. A line is one route of that daemon with the connection it
    /// holds, numbered from 1 in the order the lines were given.
    #[derive(Debug, Clone, PartialEq, Eq)]
    enum Seen {
        /// A line was given, for this root and session.
        Given(usize, PathBuf, String),
        /// A `kernel.read` on the line, with its time limit in milliseconds.
        Read(usize, u128),
        /// A `kernel.chain` on the line, with its time limit in milliseconds.
        Chain(usize, u128),
        /// The line was given back.
        Back(usize),
    }

    /// A daemon that answers each open as its script says, an open past the script's end with a line at once, each
    /// read with a page of no row and each chain lookup with an absent chain.
    #[derive(Default)]
    struct Exchange {
        opens: Mutex<VecDeque<(Duration, Result<(), Unreachable>)>>,
        attempts: Mutex<Vec<Instant>>,
        given: Mutex<usize>,
        seen: Arc<Mutex<Vec<Seen>>>,
    }

    struct Line {
        number: usize,
        seen: Arc<Mutex<Vec<Seen>>>,
    }

    impl Drop for Line {
        fn drop(&mut self) {
            self.seen.lock().unwrap().push(Seen::Back(self.number));
        }
    }

    impl Exchange {
        /// The answers of the next opens, each with the milliseconds it takes.
        fn script(&self, opens: impl IntoIterator<Item = (u64, Result<(), Unreachable>)>) {
            *self.opens.lock().unwrap() = opens
                .into_iter()
                .map(|(ms, answer)| (Duration::from_millis(ms), answer))
                .collect();
        }

        /// What the daemon saw since the last call of `seen`.
        fn seen(&self) -> Vec<Seen> {
            std::mem::take(&mut *self.seen.lock().unwrap())
        }

        /// The milliseconds after `since` at which each open since the last call of `attempts` started.
        fn attempts(&self, since: Instant) -> Vec<u128> {
            let attempts = std::mem::take(&mut *self.attempts.lock().unwrap());
            attempts
                .into_iter()
                .map(|at| (at - since).as_millis())
                .collect()
        }
    }

    impl Daemon for &Exchange {
        type Route = Line;

        async fn open(&self, root: &Path, session: &str) -> Result<Line, Unreachable> {
            self.attempts.lock().unwrap().push(Instant::now());
            let next = self.opens.lock().unwrap().pop_front();
            let (takes, answer) = next.unwrap_or((Duration::ZERO, Ok(())));
            if !takes.is_zero() {
                tokio::time::sleep(takes).await;
            }
            answer?;
            let number = {
                let mut given = self.given.lock().unwrap();
                *given += 1;
                *given
            };
            let line = Seen::Given(number, root.to_path_buf(), session.to_owned());
            self.seen.lock().unwrap().push(line);
            Ok(Line {
                number,
                seen: Arc::clone(&self.seen),
            })
        }

        async fn read(
            &self,
            line: &Line,
            _: Rows<'_>,
            limit: Duration,
        ) -> Result<Vec<u8>, CallFailed> {
            let read = Seen::Read(line.number, limit.as_millis());
            self.seen.lock().unwrap().push(read);
            Ok(
                br#"{"state":{"kind":"available"},"known_as_of":1,"rows":[],"truncated":false}"#
                    .to_vec(),
            )
        }

        async fn chain(
            &self,
            line: &Line,
            _: &[&str],
            limit: Duration,
        ) -> Result<Vec<u8>, CallFailed> {
            let chain = Seen::Chain(line.number, limit.as_millis());
            self.seen.lock().unwrap().push(chain);
            Ok(br#"{"state":{"kind":"available"},"chains":[{"state":"absent"}]}"#.to_vec())
        }
    }

    const MS: fn(u64) -> Duration = Duration::from_millis;

    fn session() -> String {
        internal_session("ws-alpha", "p-1", "s-1")
    }

    /// A Bind of the workspace `ws-alpha`, mapped to the existing project at `directory` where one is given.
    fn bind_request(directory: Option<&Path>) -> BindRequest {
        BindRequest {
            request_id: "b-1".to_owned(),
            versions: vec![1],
            workspace: "ws-alpha".to_owned(),
            principal: "p-1".to_owned(),
            host_session: "s-1".to_owned(),
            sources: vec!["memory".to_owned()],
            operations: vec!["find".to_owned(), "read".to_owned()],
            directory: directory.map(|directory| directory.to_str().unwrap().to_owned()),
            existing_project: directory.is_some(),
        }
    }

    /// A gateway over `exchange` behind the pool, bound by [`bind_request`], with its handle. Its clock stands at
    /// `at`, so a request received at `at` keeps its whole deadline as the limit of each call.
    async fn bound<'a>(
        exchange: &'a Exchange,
        at: std::time::Instant,
        directory: Option<&Path>,
    ) -> (Gateway<Pooled<&'a Exchange>>, String) {
        let config = GatewayConfig::new("/no/connection/file");
        bound_under(exchange, at, directory, config).await
    }

    /// [`bound`] under `config`.
    async fn bound_under<'a>(
        exchange: &'a Exchange,
        at: std::time::Instant,
        directory: Option<&Path>,
        config: GatewayConfig,
    ) -> (Gateway<Pooled<&'a Exchange>>, String) {
        let mut gateway = Gateway::on(config.clone(), Pooled::new(exchange, config));
        gateway.clock = Arc::new(move || at);
        let answer = gateway.bind(&bind_request(directory)).await;
        let BindBody::Bound { handle, .. } = answer.body else {
            panic!("the Bind was refused");
        };
        (gateway, handle)
    }

    /// The coverage a Find of `query` with a deadline of 500 ms, received at `at`, reports for the memory source.
    async fn find(
        gateway: &Gateway<Pooled<&Exchange>>,
        handle: &str,
        query: &str,
        at: std::time::Instant,
    ) -> Coverage {
        let request = FindRequest {
            request_id: "f-1".to_owned(),
            handle: handle.to_owned(),
            query: query.to_owned(),
            sources: vec!["memory".to_owned()],
            limit: 4,
            deadline_ms: 500,
            candidates: None,
        };
        let answer = gateway.find(&request, Received { at, unix_ms: 0 }).await;
        let FindBody::Found { sources, .. } = answer.body else {
            panic!("the Find was refused");
        };
        sources[0].coverage
    }

    /// The outcome of a Read of the key `k` with a deadline of 500 ms, received at `at`.
    async fn read(
        gateway: &Gateway<Pooled<&Exchange>>,
        handle: &str,
        at: std::time::Instant,
    ) -> ReadOutcome {
        let request = ReadRequest {
            request_id: "r-1".to_owned(),
            handle: handle.to_owned(),
            source: "memory".to_owned(),
            key: "k".to_owned(),
            revision: 0,
            deadline_ms: 500,
        };
        let ReadBody::Answered(outcome) = gateway.read(&request, at).await.body else {
            panic!("the Read was refused");
        };
        outcome
    }

    const COMPLETE: Coverage = Coverage::Complete {
        freshness: Freshness::Current,
    };

    /// The binding keeps the line Bind took until the gateway is idle, takes a line at the next call to the daemon
    /// and at no other moment, under the binding's own root and session, and keeps that one until the next idle.
    /// The lists hold each line to its moment: a line taken at once behind the one given back, or by a Find that
    /// calls no daemon, would stand in them.
    ///
    /// Planted, each failing this test: a line never given back; a second line under another session.
    #[tokio::test(start_paused = true)]
    async fn a_line_is_given_back_when_idle_and_taken_at_the_next_call_to_the_daemon() {
        use Seen::{Back, Chain, Given, Read};
        let exchange = Exchange::default();
        let at = std::time::Instant::now();
        let (gateway, handle) = bound(&exchange, at, None).await;
        let root = unmapped_root("ws-alpha");
        assert_eq!(exchange.seen(), [Given(1, root.clone(), session())]);
        assert_eq!(find(&gateway, &handle, "alpha", at).await, COMPLETE);
        assert_eq!(exchange.seen(), [Read(1, 500)]);

        gateway.idle().await;
        assert_eq!(exchange.seen(), [Back(1)]);
        gateway.idle().await;
        assert_eq!(find(&gateway, &handle, "", at).await, COMPLETE);
        assert_eq!(exchange.seen(), [], "a Find with no term calls no daemon");

        assert_eq!(read(&gateway, &handle, at).await, ReadOutcome::Missing);
        assert_eq!(exchange.seen(), [Given(2, root, session()), Chain(2, 500)]);
        assert_eq!(find(&gateway, &handle, "alpha", at).await, COMPLETE);
        assert_eq!(exchange.seen(), [Read(2, 500)]);
        gateway.close().await;
        assert_eq!(exchange.seen(), [Back(2)]);
    }

    /// A call whose daemon has no connection to give asks again every 5 ms while its limit lasts and then fails as
    /// a call the daemon answered with an error; the call that gets a line has what the wait left of its limit.
    ///
    /// Planted, each failing this test: one attempt alone; a wait past the call's limit; the call sent with its
    /// whole limit behind a wait; a busy daemon read as an ended connection.
    #[tokio::test(start_paused = true)]
    async fn a_call_waits_for_a_line_inside_its_own_limit() {
        use Unreachable::Busy;
        let exchange = Exchange::default();
        let pooled = Pooled::new(&exchange, GatewayConfig::new("/no/connection/file"));
        let root = unmapped_root("ws-alpha");
        let route = pooled.open(&root, &session()).await.ok().unwrap();
        pooled.bound(&route, &bind_request(None));
        pooled.idle(&route).await;
        let started = Instant::now();
        let (_, _) = (exchange.seen(), exchange.attempts(started));

        exchange.script((0..1_000).map(|_| (0, Err(Busy))));
        let read = pooled.read(&route, Rows::Tip, MS(198)).await;
        assert_eq!(read, Err(CallFailed::Answered));
        assert_eq!(started.elapsed(), MS(198));
        let every_5_ms: Vec<u128> = (0..40).map(|attempt| attempt * 5).collect();
        assert_eq!(exchange.attempts(started), every_5_ms);
        assert_eq!(exchange.seen(), []);

        exchange.script([(0, Err(Busy)), (30, Ok(()))]);
        let started = Instant::now();
        assert!(pooled.chain(&route, &["k"], MS(100)).await.is_ok());
        assert_eq!(exchange.attempts(started), [0, 5]);
        assert_eq!(
            exchange.seen(),
            [Seen::Given(2, root, session()), Seen::Chain(2, 65)]
        );
    }

    /// A Find and a Read that get no line inside their deadline answer `unavailable` and leave the gateway serving;
    /// an unreachable daemon ends the gateway, as a held connection that ends does.
    ///
    /// Planted, each failing this test: a busy daemon read as a lost one, which would end every idle gateway at the
    /// daemon's bound; an unreachable daemon read as one that answered, which would leave the gateway serving with
    /// no daemon there; a wait for a line past the call's limit.
    #[tokio::test(start_paused = true)]
    async fn a_busy_daemon_is_unavailable_and_an_unreachable_one_ends_the_gateway() {
        use Unreachable::{Busy, Down};
        let exchange = Exchange::default();
        let at = std::time::Instant::now();
        let (gateway, handle) = bound(&exchange, at, None).await;
        gateway.idle().await;
        exchange.script((0..1_000).map(|_| (0, Err(Busy))));
        assert_eq!(
            find(&gateway, &handle, "alpha", at).await,
            Coverage::Unavailable
        );
        assert_eq!(read(&gateway, &handle, at).await, ReadOutcome::Unavailable);
        assert!(!gateway.lost(), "a busy daemon is not a lost one");

        exchange.script([(0, Err(Down))]);
        let started = Instant::now();
        assert_eq!(
            find(&gateway, &handle, "alpha", at).await,
            Coverage::Unavailable
        );
        assert_eq!(
            started.elapsed(),
            MS(0),
            "no wait for an unreachable daemon"
        );
        assert!(gateway.lost());
    }

    /// Two project directories and a link `project` to the first, under a fresh directory removed with the value.
    struct Tree(PathBuf);

    impl Tree {
        /// A tree of its own for the test `test`.
        fn new(test: &str) -> Self {
            let name = format!("pooled-{test}-{}", std::process::id());
            let made = std::env::temp_dir().join(name);
            let _ = std::fs::remove_dir_all(&made);
            std::fs::create_dir(&made).expect("the tree's directory is new");
            let tree = Self(std::fs::canonicalize(&made).expect("the tree's directory resolves"));
            for project in ["one", "two"] {
                std::fs::create_dir_all(tree.0.join(project).join(".git")).expect("a project");
            }
            std::os::unix::fs::symlink("one", tree.0.join("project")).expect("a link is made");
            tree
        }

        /// Makes `project` a link to `to`.
        fn point(&self, to: &str) {
            let link = self.0.join("project");
            std::fs::remove_file(&link).expect("the link is removed");
            std::os::unix::fs::symlink(to, link).expect("a link is made");
        }

        /// Moves the directory `one` aside and puts a link to `two` in its place.
        fn replace_one(&self) {
            std::fs::rename(self.0.join("one"), self.0.join("aside")).expect("one moves aside");
            std::os::unix::fs::symlink("two", self.0.join("one")).expect("a link is made");
        }

        /// Puts the directory `one` back in its place.
        fn restore_one(&self) {
            std::fs::remove_file(self.0.join("one")).expect("the link is removed");
            std::fs::rename(self.0.join("aside"), self.0.join("one")).expect("one moves back");
        }
    }

    impl Drop for Tree {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// A mapped binding is the project it was bound to. Where the directory Bind named leads to another project
    /// afterwards, the binding takes a line under its own root, as release 1's keeps the route it holds. Where the
    /// root itself has become a link to another project, the binding asks for no line; where that happens while
    /// the open runs, it gives the line back unused; and once the root is its own real path again, it is served.
    ///
    /// Planted, each failing this test: the check before the open left out; the check behind the open left out,
    /// which keeps a line the daemon bound to the other project; a line opened under the root's present real path,
    /// which would serve another project's memory through the first binding's handle.
    #[tokio::test(start_paused = true)]
    async fn a_line_is_taken_only_while_the_bound_root_is_its_own_real_path() {
        use Seen::{Back, Given, Read};
        let tree = Tree::new("mapped");
        let one = tree.0.join("one");
        let exchange = Exchange::default();
        let at = std::time::Instant::now();
        let (gateway, handle) = bound(&exchange, at, Some(&tree.0.join("project"))).await;
        assert_eq!(exchange.seen(), [Given(1, one.clone(), session())]);
        gateway.idle().await;
        assert_eq!(exchange.seen(), [Back(1)]);

        tree.point("two");
        assert_eq!(find(&gateway, &handle, "alpha", at).await, COMPLETE);
        assert_eq!(
            exchange.seen(),
            [Given(2, one.clone(), session()), Read(2, 500)]
        );
        gateway.idle().await;
        assert_eq!(exchange.seen(), [Back(2)]);
        let started = Instant::now();
        let _ = exchange.attempts(started);

        tree.replace_one();
        assert_eq!(
            find(&gateway, &handle, "alpha", at).await,
            Coverage::Unavailable
        );
        assert_eq!(exchange.attempts(started), [], "no open was tried");
        assert!(!gateway.lost());

        tree.restore_one();
        exchange.script([(10, Ok(()))]);
        let moving = async {
            tokio::time::sleep(MS(5)).await;
            tree.replace_one();
        };
        let (coverage, ()) = tokio::join!(find(&gateway, &handle, "alpha", at), moving);
        assert_eq!(coverage, Coverage::Unavailable);
        assert_eq!(exchange.seen(), [Given(3, one.clone(), session()), Back(3)]);
        assert!(!gateway.lost());

        tree.restore_one();
        assert_eq!(find(&gateway, &handle, "alpha", at).await, COMPLETE);
        assert_eq!(exchange.seen(), [Given(4, one, session()), Read(4, 500)]);
    }

    /// An unmapped binding asks for no line while anything stands at the path its root lies under, as an unmapped
    /// Bind is refused there, and is served once the path is clear again.
    ///
    /// Planted and failing this test: the probe left out of the rule for an unmapped root.
    #[tokio::test(start_paused = true)]
    async fn an_unmapped_binding_takes_no_line_while_anything_stands_at_the_reserved_path() {
        use Seen::{Back, Given, Read};
        let tree = Tree::new("unmapped");
        let probe = tree.0.join("reserved");
        let config = GatewayConfig {
            reserved_probe: probe.clone(),
            ..GatewayConfig::new("/no/connection/file")
        };
        let exchange = Exchange::default();
        let at = std::time::Instant::now();
        let (gateway, handle) = bound_under(&exchange, at, None, config).await;
        let root = unmapped_root("ws-alpha");
        gateway.idle().await;
        assert_eq!(
            exchange.seen(),
            [Given(1, root.clone(), session()), Back(1)]
        );
        let started = Instant::now();
        let _ = exchange.attempts(started);

        std::fs::create_dir(&probe).expect("something stands at the probe");
        assert_eq!(
            find(&gateway, &handle, "alpha", at).await,
            Coverage::Unavailable
        );
        assert_eq!(exchange.attempts(started), [], "no open was tried");
        assert!(!gateway.lost());

        std::fs::remove_dir(&probe).expect("the probe is clear");
        assert_eq!(find(&gateway, &handle, "alpha", at).await, COMPLETE);
        assert_eq!(exchange.seen(), [Given(2, root, session()), Read(2, 500)]);
    }

    /// An input the test feeds chunk by chunk. `waits` counts the reads that found nothing left and waited for the
    /// next chunk, so a test knows when every line it sent has been read.
    struct Fed {
        chunks: std::sync::mpsc::Receiver<Vec<u8>>,
        chunk: std::io::Cursor<Vec<u8>>,
        waits: Arc<std::sync::atomic::AtomicUsize>,
    }

    impl std::io::Read for Fed {
        fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
            loop {
                let read = self.chunk.read(buffer)?;
                if read > 0 || buffer.is_empty() {
                    return Ok(read);
                }
                self.waits.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                match self.chunks.recv() {
                    Ok(chunk) => self.chunk = std::io::Cursor::new(chunk),
                    Err(_) => return Ok(0),
                }
            }
        }
    }

    /// Waits, for at most 30 s, until `met` holds.
    fn until(met: impl Fn() -> bool) {
        let deadline = std::time::Instant::now() + Duration::from_secs(30);
        while !met() {
            assert!(std::time::Instant::now() < deadline, "the wait ran out");
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// `serve_pooled` tells the gateway that it is idle where no line waits behind an answer, and not between two
    /// lines that arrived together: two Finds read ahead are served on one line, the line is given back behind
    /// them, and a Find that arrives later takes a second one.
    ///
    /// Planted, each failing this test: a line given back behind every answer, also with a request waiting; a line
    /// never given back.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn the_serving_loop_gives_the_line_back_only_where_no_request_waits() {
        use Seen::{Back, Given, Read};
        use std::sync::atomic::Ordering::SeqCst;
        for idle in [Duration::ZERO, MS(20)] {
            let exchange = Exchange::default();
            let at = std::time::Instant::now();
            let (mut gateway, handle) = bound(&exchange, at, None).await;
            let root = unmapped_root("ws-alpha");
            assert_eq!(exchange.seen(), [Given(1, root.clone(), session())]);
            let line = format!(
                r#"{{"find":{{"request_id":"f","handle":"{handle}","query":"alpha","sources":["memory"],"limit":4,"deadline_ms":500}}}}"#
            );
            let (feed, chunks) = std::sync::mpsc::channel();
            let waits = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let input = Fed {
                chunks,
                chunk: std::io::Cursor::new(Vec::new()),
                waits: Arc::clone(&waits),
            };
            feed.send(format!("{line}\n{line}\n").into_bytes()).unwrap();
            let ingress = crate::Ingress::start(std::io::BufReader::new(input)).unwrap();
            until(|| waits.load(SeqCst) == 2);
            let seen = Arc::clone(&exchange.seen);
            let later = line.clone();
            let feeder = std::thread::spawn(move || {
                until(|| seen.lock().unwrap().contains(&Back(1)));
                feed.send(format!("{later}\n").into_bytes()).unwrap();
            });
            let mut output = Vec::new();
            let served =
                crate::serve_pooled(&mut gateway, ingress, idle, &mut output, std::io::sink())
                    .await;
            assert_eq!(served.unwrap(), crate::Served::Ended);
            feeder.join().unwrap();
            // The clock runs here, so a read's limit is its deadline less the microseconds the pool spent.
            let mut seen: Vec<Seen> = (exchange.seen().into_iter())
                .map(|seen| match seen {
                    Read(line, limit) if limit <= 500 => Read(line, 500),
                    other => other,
                })
                .collect();
            // Where the input's end reaches the loop behind the idle time, the second line went back as well.
            if seen.last() == Some(&Back(2)) {
                seen.pop();
            }
            assert_eq!(
                seen,
                [
                    Read(1, 500),
                    Read(1, 500),
                    Back(1),
                    Given(2, root, session()),
                    Read(2, 500)
                ],
                "idle {idle:?}"
            );
            assert_eq!(output.iter().filter(|byte| **byte == b'\n').count(), 3);
        }
    }
}
