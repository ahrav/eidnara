#![cfg(unix)]

mod support;

use std::io::{BufRead, Write};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use host_runtime::{Client, ClientRoute, RequestOptions, RouteIdentity, RouteTarget, TargetKind};
use support::TestHost;

const ROLE_ENV: &str = "EIDNARA_SHM_FAILURE_ROLE";
const PUBLICATION_ENV: &str = "EIDNARA_SHM_FAILURE_PUBLICATION";
const BUDGET: Duration = Duration::from_secs(10);
const RSS_TOLERANCE_BYTES: u64 = 1024 * 1024;

async fn serial_failure_test() -> tokio::sync::OwnedSemaphorePermit {
    static SERIAL: std::sync::OnceLock<std::sync::Arc<tokio::sync::Semaphore>> =
        std::sync::OnceLock::new();
    SERIAL
        .get_or_init(|| std::sync::Arc::new(tokio::sync::Semaphore::new(1)))
        .clone()
        .acquire_owned()
        .await
        .expect("failure-test semaphore remains open")
}

#[test]
#[ignore = "client role for shared-memory failure tests"]
fn shm_role_client() {
    let Ok(role) = std::env::var(ROLE_ENV) else {
        return;
    };
    let publication = PathBuf::from(std::env::var_os(PUBLICATION_ENV).expect("publication path"));
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("client runtime");
    runtime.block_on(async move {
        if role == "setup" {
            let info = host_runtime::read_connection_file(&publication).expect("discover host");
            let mut stream = tokio::net::UnixStream::connect(&info.setup_socket)
                .await
                .expect("connect setup socket");
            host_runtime::authenticate_client(&mut stream, &info, BUDGET)
                .await
                .expect("authenticate setup socket");
            let deadline = tokio::time::Instant::now() + BUDGET;
            let (_grant, _descriptors) =
                host_runtime::setup_socket::receive_grant(&mut stream, deadline)
                    .await
                    .expect("receive ring grant before activation");
            announce("READY setup");
            std::future::pending::<()>().await;
        }

        let deadline = Instant::now() + BUDGET;
        let client = loop {
            match Client::connect(&publication).await {
                Ok(client) => break client,
                Err(_) if Instant::now() < deadline => {
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                Err(error) => panic!("activate ring: {error}"),
            }
        };
        if role == "active" {
            let route = client
                .open_route(
                    RouteTarget {
                        module_id: support::LINKED_MODULE_ID.to_owned(),
                        kind: TargetKind::ToolProvider,
                    },
                    RouteIdentity {
                        project_root: PathBuf::from("/tmp/shm-failure-mode"),
                        harness: "failure-mode".to_owned(),
                        session: "active".to_owned(),
                        principal: None,
                        consumer_module_id: None,
                        consumer_launch_nonce: None,
                        consumer_capabilities: Vec::new(),
                        admission_facts: None,
                        credential_fingerprints: Default::default(),
                        provider_addresses: Default::default(),
                    },
                )
                .await
                .expect("open route");
            let request = client.request(
                route,
                support::mode_body(serde_json::json!({"mode": "hang"})),
                RequestOptions {
                    timeout: Duration::from_secs(3600),
                    cancellation: None,
                    binary: false,
                },
            );
            tokio::pin!(request);
            tokio::select! {
                result = &mut request => panic!("active request settled before kill: {result:?}"),
                () = tokio::time::sleep(Duration::from_millis(100)) => announce("READY active"),
            }
            std::future::pending::<()>().await;
        }
        announce("READY idle");
        std::future::pending::<()>().await;
    });
}

fn announce(message: &str) {
    println!("{message}");
    std::io::stdout().flush().expect("flush role barrier");
}

struct Victim(Child);

impl Victim {
    fn spawn(publication: &Path, role: &str) -> Self {
        let child = Command::new(std::env::current_exe().expect("test executable"))
            .args(["--ignored", "--exact", "shm_role_client", "--nocapture"])
            .env(ROLE_ENV, role)
            .env(PUBLICATION_ENV, publication)
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("spawn victim");
        let mut victim = Self(child);
        let stdout = victim.0.stdout.take().expect("victim stdout");
        let expected = format!("READY {role}");
        let (announced, barrier) = std::sync::mpsc::channel();
        // `BufRead::lines()` cannot time out; the reader lets `recv_timeout` bound the wait, and
        // a timeout drops `victim`, whose `Drop` kills the child. A reader that reports is joined
        // here, so it never adds to the thread peak of the cycle's kill and probe.
        let reader = std::thread::Builder::new()
            .name("shm-victim-readiness".to_owned())
            .spawn(move || {
                for line in std::io::BufReader::new(stdout).lines() {
                    let Ok(line) = line else { break };
                    if line == expected {
                        let _ = announced.send(true);
                        return;
                    }
                }
                let _ = announced.send(false);
            })
            .expect("spawn readiness reader");
        match barrier.recv_timeout(BUDGET) {
            Ok(true) => reader.join().map(|()| victim).expect("reader joins"),
            Ok(false) => panic!("victim exited before {role}"),
            Err(_) => panic!("victim did not reach {role} within {BUDGET:?}"),
        }
    }

    fn kill(mut self) {
        self.0.kill().expect("SIGKILL victim");
        let status = self.0.wait().expect("reap victim");
        assert_eq!(status.signal(), Some(libc::SIGKILL));
    }
}

impl Drop for Victim {
    fn drop(&mut self) {
        if self.0.try_wait().ok().flatten().is_none() {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

async fn connect_after_reclamation(path: &Path) -> Client {
    let deadline = Instant::now() + BUDGET;
    loop {
        match Client::connect(path).await {
            Ok(client) => return client,
            Err(_) if Instant::now() < deadline => {
                tokio::time::sleep(Duration::from_millis(20)).await
            }
            Err(error) => panic!("ring capacity was not reclaimed: {error}"),
        }
    }
}

/// Waits for `host` to dispatch before killing, so the `active` case cannot
/// degrade into an idle disconnect.
async fn crash_victim(host: &TestHost, role: &str) {
    let dispatched_before = host.handler.dispatch_count();
    let victim = Victim::spawn(&host.publication_path(), role);
    if role == "active" {
        let deadline = Instant::now() + BUDGET;
        while host.handler.dispatch_count() == dispatched_before {
            assert!(
                Instant::now() < deadline,
                "host never dispatched the active request"
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }
    victim.kill();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn clean_close_returns_exact_single_connection_capacity() {
    let _serial = serial_failure_test().await;
    let host = TestHost::start_with(|config| config.limits.max_connections = 1).await;
    let client = Client::connect(host.publication_path()).await.unwrap();
    client.close().await.unwrap();
    let replacement = connect_after_reclamation(&host.publication_path()).await;
    replacement.close().await.unwrap();
    host.shutdown_gracefully().await;
}

/// A client that comes while the one place is taken waits, and gets it when the other client closes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_connect_waits_for_a_place_that_is_taken_when_it_comes() {
    let _serial = serial_failure_test().await;
    let host = TestHost::start_with(|config| config.limits.max_connections = 1).await;
    let path = host.publication_path();
    let first = Client::connect(&path).await.expect("the one place");
    let second = tokio::spawn(async move { Client::connect(path).await });
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(!second.is_finished(), "the second client waits");
    first.close().await.unwrap();
    let second = second.await.unwrap().expect("the place of the first");
    second.close().await.unwrap();
    host.shutdown_gracefully().await;
}

/// The wait for a place runs while the client signs in, as the client's own two seconds do. One that signs in behind it
/// hears at once that the daemon is full.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_wait_for_a_place_counts_from_the_accept() {
    let _serial = serial_failure_test().await;
    let wait = Duration::from_millis(1_900);
    let host = TestHost::start_with(|config| {
        config.limits.max_connections = 1;
        config.timing.auth_deadline = BUDGET;
        config.timing.place_wait = wait;
    })
    .await;
    let path = host.publication_path();
    let info = host_runtime::read_connection_file(&path).unwrap();
    let first = Client::connect(&path).await.expect("the one place");
    let late = tokio::net::UnixStream::connect(&info.setup_socket).await;
    let mut late = late.expect("the accept");
    tokio::time::sleep(wait).await;
    let begun = tokio::time::Instant::now();
    let signed_in = host_runtime::authenticate_client(&mut late, &info, BUDGET).await;
    signed_in.expect("the proof exchange");
    let answer = host_runtime::setup_socket::activate_client(&mut late, begun + BUDGET).await;
    assert!(matches!(
        answer,
        Err(host_runtime::setup_socket::SetupError::Full)
    ));
    let waited = begun.elapsed();
    assert!(waited < wait / 2, "{waited:?} behind the sign-in");
    first.close().await.unwrap();
    host.shutdown_gracefully().await;
}

/// Twenty clients in a row take the one place, each right behind the close of the one ahead of it. The place is mostly back
/// by the time the next one asks, so `a_connect_waits_for_a_place_that_is_taken_when_it_comes` holds the wait for the
/// permit, and `a_place_whose_rings_a_peer_still_holds_is_told_as_full` the wait for the memory of the rings.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_connect_right_behind_a_close_waits_for_the_place() {
    let _serial = serial_failure_test().await;
    let host = TestHost::start_with(|config| config.limits.max_connections = 1).await;
    for turn in 0..20 {
        let client = Client::connect(host.publication_path())
            .await
            .unwrap_or_else(|error| panic!("turn {turn}: {error}"));
        client.close().await.unwrap();
    }
    host.shutdown_gracefully().await;
}

/// A peer that has left the setup socket and still holds its rings keeps their memory and no permit. The next client hears
/// that the daemon is full, and no socket that closes without a word. One that still waits when they are let go of gets
/// the place: a host that takes one look for their memory refuses it at once.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_place_whose_rings_a_peer_still_holds_is_told_as_full() {
    let _serial = serial_failure_test().await;
    let host = TestHost::start_with(|config| config.limits.max_connections = 1).await;
    let mut setup = support::raw_client::RawClient::connect_setup_only(&host.info)
        .await
        .expect("the proof exchange")
        .into_stream();
    let deadline = tokio::time::Instant::now() + BUDGET;
    let rings = host_runtime::setup_socket::activate_client(&mut setup, deadline)
        .await
        .expect("the grant");
    drop(setup);
    let refused = Client::connect(host.publication_path())
        .await
        .expect_err("the rings are held");
    assert!(refused.is_daemon_full(), "{refused}");
    let path = host.publication_path();
    let next = tokio::spawn(async move { Client::connect(path).await });
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(!next.is_finished(), "the next client waits for the rings");
    drop(rings);
    let next = next.await.unwrap().expect("the rings are let go of");
    next.close().await.unwrap();
    host.shutdown_gracefully().await;
}

/// A client in the process of the host has a place where every other one is taken, and takes none from the others. No
/// other client gets that place, and a second client of the process has none.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_client_of_the_hosts_own_process_has_a_place_beside_all_others() {
    let _serial = serial_failure_test().await;
    let host = TestHost::start_with(|config| {
        config.limits.max_connections = 1;
        config.limits.own_connections = 1;
    })
    .await;
    let path = host.publication_path();
    let own = Client::connect_own(&path).await.expect("its own place");
    let other = Client::connect(&path).await.expect("the other place");
    for taken in [
        Client::connect_own(&path).await,
        Client::connect(&path).await,
    ] {
        assert!(taken.expect_err("both are taken").is_daemon_full());
    }
    own.close().await.unwrap();
    let refused = Client::connect(&path).await.expect_err("it is kept");
    assert!(refused.is_daemon_full(), "{refused}");
    let again = Client::connect_own(&path).await.expect("it is free again");
    again.close().await.unwrap();
    other.close().await.unwrap();
    host.shutdown_gracefully().await;
}

/// Opens a route of `root` on `client`, as a command-line client does.
async fn route_of(client: &Client, root: &str) -> Result<ClientRoute, String> {
    let target = RouteTarget {
        module_id: support::LINKED_MODULE_ID.to_owned(),
        kind: TargetKind::ToolProvider,
    };
    let identity = RouteIdentity {
        project_root: PathBuf::from(root),
        harness: "cli".to_owned(),
        session: "of a holder".to_owned(),
        principal: None,
        consumer_module_id: None,
        consumer_launch_nonce: None,
        consumer_capabilities: Vec::new(),
        admission_facts: None,
        credential_fingerprints: Default::default(),
        provider_addresses: Default::default(),
    };
    let opened = client.open_route(target, identity).await;
    opened.map_err(|error| error.code().to_owned())
}

/// What the host answers a route of a holder that has as many connections as one may have.
const HOLDER_FULL: &str = "host.connections_full";

/// Waits until a route of `root` opens on a connection of its own, as where another one has just ended.
async fn next_of(path: &Path, root: &str) -> Client {
    let begun = Instant::now();
    loop {
        let client = Client::connect(path).await.expect("a place among all");
        match route_of(&client, root).await {
            Ok(_) => return client,
            Err(code) => assert_eq!(code, HOLDER_FULL),
        }
        client.close().await.expect("the refused one closes");
        assert!(begun.elapsed() < BUDGET, "no place of {root} came back");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

/// Two of four connections are the most that one holder has. A third of its own is told so at its first route, opens no
/// other one behind that, and is closed by the host, so that it takes no place of the others: another holder gets its two.
/// A connection counts for the holder of the first route that stands on it, whatever it opens beside that one, and still
/// does once it has closed them all. An operator's command for the same holder counts for none.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_holder_has_half_of_the_connections() {
    let _serial = serial_failure_test().await;
    let host = TestHost::start_with(|config| {
        config.limits.max_connections = 4;
        config.limits.command_connections = 1;
    })
    .await;
    let path = host.publication_path();
    let (first, second) = (next_of(&path, "/one").await, next_of(&path, "/one").await);
    let beside = route_of(&first, "/two").await.expect("a route beside it");
    first.close_route(beside).await.expect("it closes");
    let operators = command(&path).await.expect("the place of a command");
    route_of(&operators, "/one").await.expect("no client's");
    let third = Client::connect(&path).await.expect("a place among all");
    let asked = tokio::join!(route_of(&third, "/one"), route_of(&third, "/two"));
    assert_eq!(asked.0.expect_err("the third of two"), HOLDER_FULL);
    assert_eq!(asked.1.expect_err("behind a refusal"), HOLDER_FULL);
    let closed = Instant::now();
    while third.is_live() {
        assert!(closed.elapsed() < BUDGET, "the host keeps the connection");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    let others = (next_of(&path, "/two").await, next_of(&path, "/two").await);
    others.0.close().await.unwrap();
    let last = Client::connect(&path).await.expect("a place among all");
    assert_eq!(route_of(&last, "/one").await.unwrap_err(), HOLDER_FULL);
    second.close().await.unwrap();
    let next = next_of(&path, "/one").await;
    for client in [first, next, others.1, last, third, operators] {
        let _ = client.close().await;
    }
    host.shutdown_gracefully().await;
}

/// A connection whose routes have all closed counts for the holder that it had, and the first route that it opens behind that
/// decides anew: a look at a folder ahead of the project that holds it does not settle whose the connection is.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_connection_without_a_route_counts_until_its_next_one_decides() {
    let _serial = serial_failure_test().await;
    let host = TestHost::start_with(|config| config.limits.max_connections = 3).await;
    let path = host.publication_path();
    let is_taken = async |root: &str| {
        let other = Client::connect(&path).await.expect("a place among all");
        let opened = route_of(&other, root).await;
        other.close().await.expect("it closes");
        opened.is_err_and(|code| code == HOLDER_FULL)
    };
    let client = Client::connect(&path).await.expect("a place among all");
    let folder = route_of(&client, "/one/folder").await.expect("its route");
    client.close_route(folder).await.expect("it closes");
    let begun = Instant::now();
    while host.handler.route_gones().is_empty() {
        assert!(begun.elapsed() < BUDGET, "the route stays");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert!(is_taken("/one/folder").await, "the connection still counts");
    route_of(&client, "/one").await.expect("the next route");
    assert!(is_taken("/one").await, "it counts for the next holder");
    assert!(!is_taken("/one/folder").await, "and for the first no more");
    client.close().await.unwrap();
    host.shutdown_gracefully().await;
}

/// Connects as an operator's command, once.
async fn command(path: &Path) -> Result<Client, host_runtime::ClientError> {
    Client::connect_command(path, |_| true).await
}

/// Connects as an operator's command as soon as a place that another one gave back is free.
async fn next_command(path: &Path) -> Client {
    let begun = Instant::now();
    loop {
        match command(path).await {
            Ok(client) => return client,
            Err(error) => assert!(begun.elapsed() < BUDGET, "no place came back: {error}"),
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

/// How long the host of `path` takes to tell a command that it is full: the least of three asks, so that one stall of this
/// process does not count for the host.
async fn told_full_in(path: &Path) -> Duration {
    let mut least = Duration::MAX;
    for _ in 0..3 {
        let begun = Instant::now();
        let refused = command(path)
            .await
            .expect_err("each place of a command is taken");
        assert!(refused.is_daemon_full(), "{refused}");
        least = least.min(begun.elapsed());
    }
    least
}

/// An operator's command has a place where the one of the clients is taken, and takes none of theirs where its own is
/// taken. No client gets its place. One that finds it taken is told so at once, where a client would wait for 1.9
/// seconds in the host, and the next one gets it once the first has ended.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_command_has_a_place_beside_all_clients_and_takes_none_of_theirs() {
    let _serial = serial_failure_test().await;
    let wait = Duration::from_millis(1_900);
    let host = TestHost::start_with(|config| {
        config.limits.max_connections = 1;
        config.limits.command_connections = 1;
        config.timing.place_wait = wait;
    })
    .await;
    let path = host.publication_path();
    let first = command(&path).await.expect("its own place");
    let told = told_full_in(&path).await;
    assert!(told < wait / 2, "{told:?}");
    let client = Client::connect(&path).await.expect("the client's place");
    first.close().await.unwrap();
    next_command(&path).await.close().await.unwrap();
    let refused = Client::connect(&path).await.expect_err("it is kept");
    assert!(refused.is_daemon_full(), "{refused}");
    client.close().await.unwrap();
    host.shutdown_gracefully().await;
}

/// A command that is gone and whose process still holds its rings keeps their memory and no permit. The next command is
/// told at once all the same, and gets the place once they are let go of.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_command_does_not_wait_in_the_host_for_the_rings_of_one_that_is_gone() {
    let _serial = serial_failure_test().await;
    let wait = Duration::from_millis(1_900);
    let host = TestHost::start_with(|config| {
        config.limits.max_connections = 1;
        config.limits.command_connections = 1;
        config.timing.place_wait = wait;
    })
    .await;
    let said = serde_json::json!({"role": "client", "command": true});
    let gone = support::raw_client::RawClient::connect_setup_only_saying(&host.info, said).await;
    let mut setup = gone.expect("the proof exchange").into_stream();
    let deadline = tokio::time::Instant::now() + BUDGET;
    let rings = host_runtime::setup_socket::activate_client(&mut setup, deadline).await;
    let rings = rings.expect("the grant");
    drop(setup);
    // Long enough for the host to see the close, which gives the permit back.
    tokio::time::sleep(Duration::from_millis(300)).await;
    let path = host.publication_path();
    let told = told_full_in(&path).await;
    assert!(told < wait / 2, "{told:?}");
    drop(rings);
    next_command(&path).await.close().await.unwrap();
    host.shutdown_gracefully().await;
}

/// A host that keeps no place for commands, as one of an earlier build, counts one among its clients.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_host_that_keeps_no_place_for_commands_counts_one_among_its_clients() {
    let _serial = serial_failure_test().await;
    let host = TestHost::start_with(|config| {
        config.limits.max_connections = 1;
        config.limits.command_connections = 0;
    })
    .await;
    let path = host.publication_path();
    let only = command(&path).await.expect("the one place");
    let refused = Client::connect(&path).await.expect_err("it is taken");
    assert!(refused.is_daemon_full(), "{refused}");
    only.close().await.unwrap();
    host.shutdown_gracefully().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn setup_active_and_idle_sigkill_each_return_exact_capacity() {
    let _serial = serial_failure_test().await;
    for role in ["setup", "active", "idle"] {
        let host = TestHost::start_with(|config| config.limits.max_connections = 1).await;
        crash_victim(&host, role).await;
        let replacement = connect_after_reclamation(&host.publication_path()).await;
        replacement.close().await.unwrap();
        host.shutdown_gracefully().await;
    }
}

#[test]
fn repeated_crashes_do_not_ratchet_single_connection_capacity() {
    let _serial = support::process_resources::wait_on_calling_thread(serial_failure_test());
    support::process_resources::serial_blocking_runtime().block_on(async {
        let host = TestHost::start_with(|config| config.limits.max_connections = 1).await;
        // The test records the baseline after one crash cycle so first-cycle setup
        // does not affect a measured cycle.
        crash_victim(&host, "active").await;
        connect_after_reclamation(&host.publication_path())
            .await
            .close()
            .await
            .unwrap();
        let baseline = support::process_resources::stabilize(std::process::id(), BUDGET).await;

        for cycle in 0..12 {
            crash_victim(&host, if cycle % 2 == 0 { "active" } else { "idle" }).await;
            let probe = connect_after_reclamation(&host.publication_path()).await;
            probe.close().await.unwrap();
            // Readmission alone would still pass while descriptors, mappings, or
            // threads ratchet on every kill.
            support::process_resources::await_envelope(
                std::process::id(),
                baseline,
                RSS_TOLERANCE_BYTES,
                BUDGET,
                &format!("crash cycle {cycle}"),
            )
            .await;
        }
        host.shutdown_gracefully().await;
    });
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn exact_capacity_succeeds_and_plus_one_creates_no_ring_resources() {
    let _serial = serial_failure_test().await;
    let host = TestHost::start_with(|config| config.limits.max_connections = 2).await;
    let first = Client::connect(host.publication_path()).await.unwrap();
    let second = Client::connect(host.publication_path()).await.unwrap();
    let before = support::process_resources::observe(std::process::id()).unwrap();

    assert!(Client::connect(host.publication_path()).await.is_err());
    support::process_resources::await_envelope(
        std::process::id(),
        before,
        RSS_TOLERANCE_BYTES,
        BUDGET,
        "rejected +1 attempt",
    )
    .await;

    first.close().await.unwrap();
    second.close().await.unwrap();
    host.shutdown_gracefully().await;
}

async fn echo_route(client: &Client, session: &str) -> host_runtime::ClientRoute {
    client
        .open_route(
            RouteTarget {
                module_id: support::echo_host::ECHO_MODULE_ID.to_owned(),
                kind: TargetKind::ToolProvider,
            },
            RouteIdentity {
                project_root: PathBuf::from("/tmp/shm-restart"),
                harness: "failure-mode".to_owned(),
                session: session.to_owned(),
                principal: None,
                consumer_module_id: None,
                consumer_launch_nonce: None,
                consumer_capabilities: Vec::new(),
                admission_facts: None,
                credential_fingerprints: Default::default(),
                provider_addresses: Default::default(),
            },
        )
        .await
        .unwrap_or_else(|error| panic!("open {session} route: {error}"))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn daemon_restart_discards_old_rings_and_accepts_fresh_client() {
    let _serial = serial_failure_test().await;
    let data_root = tempfile::tempdir().expect("data root");
    let body = support::mode_body(serde_json::json!({"mode": "echo"}));
    let publication;
    // Keep the stale client connected: connection cleanup would reclaim its
    // ring before restart.
    let (stale, stale_route) = {
        let host = support::echo_host::InProcessHost::start(data_root.path());
        publication = host.publication.clone();
        let stale = Client::connect(&publication).await.unwrap();
        let route = echo_route(&stale, "stale").await;
        let response = stale
            .request(route, body.clone(), RequestOptions::default())
            .await
            .expect("first-generation ring request");
        assert_eq!(response.body, body, "stale ring served its own request");
        (stale, route)
    };
    let stale_daemon = stale.daemon_id();

    let host = support::echo_host::InProcessHost::start(data_root.path());
    assert!(
        stale
            .request(stale_route, body.clone(), RequestOptions::default())
            .await
            .is_err(),
        "stale generation stayed usable across the restart"
    );

    let fresh = connect_after_reclamation(&publication).await;
    // A successor that republished the predecessor's identity would hand this
    // client the discarded generation.
    assert_ne!(
        stale_daemon,
        fresh.daemon_id(),
        "successor reused the predecessor daemon identity"
    );
    let route = echo_route(&fresh, "fresh").await;
    let response = fresh
        .request(route, body.clone(), RequestOptions::default())
        .await
        .expect("successor ring request");
    assert_eq!(response.body, body);
    fresh.close().await.unwrap();
    drop(stale);
    drop(host);
}

/// Every connection that the default limits admit serves a request while the others are open, one more is refused, and
/// a closed one makes room. Two of an operator's commands stand beside the sixteen of the clients, and a third is refused.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn thirty_two_connections_serve_side_by_side_and_one_more_is_refused() {
    let _serial = serial_failure_test().await;
    let data_root = tempfile::tempdir().expect("data root");
    let host = support::echo_host::InProcessHost::start(data_root.path());
    let mut clients = Vec::new();
    for index in 0..32 {
        let client = Client::connect(&host.publication)
            .await
            .unwrap_or_else(|error| panic!("connection {index}: {error}"));
        let route = echo_route(&client, &format!("side-by-side-{index}")).await;
        clients.push((client, route));
    }
    let mut commands = Vec::new();
    for index in 0..2 {
        let connected = command(&host.publication).await;
        let connected = connected.unwrap_or_else(|error| panic!("command {index}: {error}"));
        connected.host_status().await.expect("a command is served");
        commands.push(connected);
    }
    let refused = Client::connect(&host.publication)
        .await
        .expect_err("one connection more is refused");
    assert_eq!(
        (refused.code(), refused.is_daemon_full()),
        ("setup_failed", true)
    );
    for (index, (client, route)) in clients.iter().enumerate() {
        let body = support::mode_body(serde_json::json!({"mode": "echo", "index": index}));
        let response = client
            .request(*route, body.clone(), RequestOptions::default())
            .await
            .unwrap_or_else(|error| panic!("request {index}: {error}"));
        assert_eq!(response.body, body, "connection {index}");
    }
    let third = command(&host.publication).await;
    assert!(third.expect_err("both are taken").is_daemon_full());
    for command in commands {
        command.close().await.unwrap();
    }
    let (closed, _) = clients.pop().expect("thirty-two clients");
    closed.close().await.unwrap();
    let next = Client::connect(&host.publication)
        .await
        .expect("the place of the closed one");
    next.close().await.unwrap();
}
