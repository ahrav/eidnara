//! The operator's `workspace` commands and the seeding line at a daemon whose connections other clients hold, and
//! the clients at a daemon whose places for such commands are taken (`docs/host-wire-protocol.md`, Section 7.7).

use std::io::Read as _;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use daemon::kernel_route_fixtures::{route_identity, route_request};
use host_runtime::{Client, HostLimits, RequestOptions, RouteTarget, TargetKind};
use portable_contract::Refusal;
use portable_gateway::{
    FOREIGN_PUBLICATION, GatewayConfig, MemoryAct, MemoryOrder, NO_MARKER, SEEDING_MARKER,
    SeedError, SeedLine, unmapped_root,
};
use serde_json::{Value, json};

use super::command::printed;
use super::isolation::start_for_seeding;
use super::scene::*;
use super::support::direct_host::FixtureProcess;
use super::support::gateway_process::{put, seeding_command, show_command, workspace_command};

/// Starts each of `commands` ahead of the first one's end.
fn started(commands: impl IntoIterator<Item = Command>) -> Vec<Child> {
    let start = |mut command: Command| {
        command.stdin(Stdio::null());
        command.stdout(Stdio::piped()).stderr(Stdio::piped());
        command.spawn().expect("the command starts")
    };
    commands.into_iter().map(start).collect()
}

/// The line that each of `children` printed, in their order. Each has to end with 0, and a `workspace` command with the one
/// line on standard error that the README promises a program, which says the outcome; a seeding line writes none there.
fn lines(step: &str, children: Vec<Child>) -> Vec<Value> {
    let ended = children.into_iter().map(|child| {
        let output = child.wait_with_output().expect("the command ends");
        let text = |bytes| String::from_utf8(bytes).expect("UTF-8 output");
        (
            output.status.code(),
            text(output.stdout),
            text(output.stderr),
        )
    });
    let (done, refused): (Vec<_>, Vec<_>) = ended.partition(|(status, ..)| *status == Some(0));
    assert!(
        refused.is_empty(),
        "{step}: {} refused: {refused:?}",
        refused.len()
    );
    let line = |(_, stdout, stderr): (_, String, String)| {
        let said: Vec<&str> = stderr.lines().collect();
        assert_eq!(said.len(), usize::from(step != "seed"), "{step}: {stderr}");
        let is_outcome = |line: &&str| {
            line.starts_with("eidnara-host workspace: ") && line.contains("; data root: ")
        };
        assert!(said.iter().all(is_outcome), "{step}: {stderr}");
        printed(&stdout)
    };
    done.into_iter().map(line).collect()
}

/// A client on each of the connections that the daemon has for its clients, each of which answers.
async fn all_clients(daemon: &FixtureProcess) -> Vec<Client> {
    let mut clients = Vec::new();
    for index in 0..HostLimits::default().max_connections {
        let client = Client::connect(daemon.connection_file()).await;
        clients.push(client.unwrap_or_else(|error| panic!("client {index}: {error}")));
    }
    served(&clients).await;
    clients
}

async fn served(clients: &[Client]) {
    for (index, client) in clients.iter().enumerate() {
        let status = client.host_status().await;
        status.unwrap_or_else(|error| panic!("client {index} is not served: {error}"));
    }
}

/// Both places that the daemon keeps for an operator's commands, each held as by a command that takes long.
async fn both_places(daemon: &FixtureProcess) -> [Client; 2] {
    let take = || Client::connect_command(daemon.connection_file(), |_| true);
    let first = take().await.expect("a place of a command");
    [first, take().await.expect("the other place")]
}

/// A neighbour's clients hold every connection for clients. Fifteen other workspaces are each written to,
/// archived, exported, opened again, handed over, read, and deleted, fifteen lines started at once at each step, and none
/// is refused. Each workspace that took a file over holds the words of its own file. The clients stay connected and are
/// served behind it, and one client more is told that the daemon is full.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fifteen_workspaces_live_their_lives_beside_a_neighbours_clients_on_each_connection() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = start_for_seeding(&root).await;
    let clients = all_clients(&daemon).await;
    let all = |name: &str| -> Vec<String> { (0..15).map(|at| format!("{name}-{at}")).collect() };
    let (ours, moved) = (all("workspace"), all("moved"));
    let act = |act: &str, workspace: &String, more: &[&str]| {
        let args = ["--workspace", workspace, "--operator", OPERATOR];
        workspace_command(&root, act, &[&args, more].concat())
    };
    let step =
        |name: &str, command: &dyn Fn(usize) -> Command| lines(name, started((0..15).map(command)));
    let file = |name: &str, at: usize| format!("{}/{name}-{at}", root.display());
    let show =
        |workspaces: &[String], at: usize| show_command(&root, &["--workspace", &workspaces[at]]);
    let words = |at: usize| format!("the words of note {at}, and of no other");

    let written = step("seed", &|at| {
        seeding_command(&root, &put(&ours[at], "note", &words(at)))
    });
    let archived = step("archive", &|at| act("archive", &ours[at], &[]));
    assert!(
        archived.iter().all(|line| line["state"] == "archived"),
        "{archived:?}"
    );
    let exported = step("export", &|at| {
        act("export", &ours[at], &["--to", &file("out", at)])
    });
    assert!(
        exported.iter().all(|line| line["records"] == 1),
        "{exported:?}"
    );
    step("restore", &|at| act("restore", &ours[at], &[]));
    let imported = step("import", &|at| {
        act("import", &moved[at], &["--from", &file("out", at)])
    });
    assert!(
        imported.iter().all(|line| line["records"] == 1),
        "{imported:?}"
    );
    let erased = step("erase-record", &|at| {
        let key = written[at]["object_id"].as_str().expect("the written id");
        act("erase-record", &ours[at], &["--key", key])
    });
    assert!(erased.iter().all(|line| *line == done()), "{erased:?}");
    let deleted = step("delete-memory", &|at| act("delete-memory", &ours[at], &[]));
    assert!(deleted.iter().all(|line| *line == done()), "{deleted:?}");
    for (workspaces, memories) in [(&ours, 0), (&moved, 1)] {
        let shown = step("show", &|at| show(workspaces, at));
        let expected = json!({"memories": memories, "kept_for_one_person": 0, "state": "open"});
        assert!(shown.iter().all(|line| *line == expected), "{shown:?}");
    }
    step("archive", &|at| act("archive", &moved[at], &[]));
    step("export", &|at| {
        act("export", &moved[at], &["--to", &file("moved", at)])
    });
    for at in 0..15 {
        let held = std::fs::read_to_string(file("moved", at)).expect("the exported file");
        assert!(held.contains(&words(at)), "moved-{at} holds {held}");
    }

    served(&clients).await;
    let more = Client::connect(daemon.connection_file()).await;
    assert!(more.expect_err("each place is taken").is_daemon_full());
}

/// Starts `command` with its standard error on a terminal, and gives the child and each piece of what it writes there,
/// until it has ended.
fn at_a_terminal(mut command: Command) -> (Child, Receiver<String>) {
    use rustix::fs::OFlags;
    use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
    use std::os::unix::fs::OpenOptionsExt as _;
    let screen = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY).expect("a terminal");
    grantpt(&screen).and_then(|()| unlockpt(&screen)).unwrap();
    let name = ptsname(&screen, Vec::new()).expect("the terminal's name");
    let mut side = std::fs::OpenOptions::new();
    let side = side
        .write(true)
        .custom_flags(OFlags::NOCTTY.bits().cast_signed());
    let side = side.open(name.to_str().unwrap()).expect("its other side");
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(side);
    let child = command.spawn().expect("the command starts");
    // The command's own copy goes here, so that the read below ends with the child.
    drop(command);
    let (tell, said) = channel();
    std::thread::spawn(move || {
        let (mut screen, mut piece) = (std::fs::File::from(screen), [0; 1024]);
        // A terminal whose other side is closed ends the read with an error.
        while let Ok(length @ 1..) = screen.read(&mut piece) {
            let _ = tell.send(String::from_utf8_lossy(&piece[..length]).into_owned());
        }
    });
    (child, said)
}

/// Two commands that take long hold both places that the daemon keeps for commands, and forty more wait for their turn.
/// A client on each connection then connects and is served, again and again, until a command at a terminal has said there that it
/// waits, and no command has ended by then. Once one of the two long ones ends, each of the forty runs and has written the
/// one line that a program reads, and the one at the terminal has blanked its words and left the same one line. Rejects a
/// daemon whose commands take the clients' connections where their own are taken, and one in which a waiting command holds
/// one of the thirty-two slots in which a client signs in.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_row_of_commands_that_wait_shuts_out_no_client() {
    const WAITS: &str = "eidnara-host: waiting for a free place at the daemon, for up to a minute";
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = start_for_seeding(&root).await;
    let [first, second] = both_places(&daemon).await;
    let command = |at: usize| show_command(&root, &["--workspace", &format!("workspace-{at}")]);
    let mut waiting = started((0..40).map(command));
    let (mut person, screen) = at_a_terminal(command(40));
    let (begun, mut said) = (Instant::now(), String::new());
    while !said.contains(WAITS) {
        assert!(
            begun.elapsed() < Duration::from_secs(50),
            "nobody is told: {said:?}"
        );
        for client in all_clients(&daemon).await {
            client.close().await.expect("the client closes");
        }
        said.extend(screen.try_iter());
    }
    for (at, child) in waiting.iter_mut().chain([&mut person]).enumerate() {
        let ended = child.try_wait().expect("the command's state");
        assert_eq!(
            ended, None,
            "command {at} ended, and both places were taken"
        );
    }
    first.close().await.expect("the long command ends");
    let clients = all_clients(&daemon).await;
    let shown = lines("show", waiting);
    let nothing = json!({"memories": 0, "kept_for_one_person": 0, "state": "open"});
    assert!(shown.iter().all(|line| *line == nothing), "{shown:?}");
    served(&clients).await;
    second.close().await.expect("the other long command ends");
    assert!(person.wait().expect("the command ends").success());
    said.extend(screen.iter());
    // A terminal starts its line anew at each carriage return, and the blanks cover the words.
    let blank = " ".repeat(WAITS.len());
    let left = said.strip_prefix(&format!("{WAITS}\r{blank}\r"));
    let left = left.unwrap_or_else(|| panic!("the words stay: {said:?}"));
    assert!(
        left.starts_with("eidnara-host workspace: read; "),
        "{said:?}"
    );
    assert_eq!(left.lines().count(), 1, "{said:?}");
}

/// The commits of the Kernel store.
fn commits(root: &std::path::Path) -> i64 {
    count(root, "SELECT count(*) FROM commit_log")
}

/// Where both places stay taken to the end of a command's wait, an archive is refused with `daemon_busy` and the seeding
/// line with `daemon_unreachable`, no sooner than that end, each has told once that it waits and once that the wait is
/// over, and neither wrote anything.
/// The wait is shortened here; a command's own is two seconds of silence and a minute in all, as the README says.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_command_that_gets_no_place_to_the_end_of_its_wait_writes_nothing() {
    static TOLD: AtomicUsize = AtomicUsize::new(0);
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = start_for_seeding(&root).await;
    let held = both_places(&daemon).await;
    let config = GatewayConfig::new(daemon.connection_file());
    let defaults = format!("{config:?}");
    assert!(defaults.contains("command_waits: [2s, 60s]"), "{defaults}");
    let [silent, whole] = [200, 600].map(Duration::from_millis);
    let config = config
        .with_command_waits([silent, whole])
        .with_told_of_a_wait(|waits| {
            TOLD.fetch_add(if waits { 1 } else { 100 }, Ordering::SeqCst);
        });
    let order = MemoryOrder {
        act: MemoryAct::Archive,
        workspace: "workspace-a".to_owned(),
        directory: None,
        operator: OPERATOR.to_owned(),
    };
    let before = commits(&root);
    let begun = Instant::now();
    let archived = order.send(&config).await.map(|(_, done)| done);
    assert_eq!(
        archived,
        Err("archive refused with daemon_busy; nothing was written".to_owned())
    );
    assert!(begun.elapsed() >= whole, "{:?}", begun.elapsed());
    assert_eq!(TOLD.load(Ordering::SeqCst), 101);

    let line = SeedLine::parse(&put("workspace-a", "note", "never written")).expect("a statement");
    let begun = Instant::now();
    let seeded = line.seed(&config, &root.join("eidnara")).await;
    assert_eq!(seeded, Err(SeedError::Refused(Refusal::DaemonUnreachable)));
    assert!(begun.elapsed() >= whole, "{:?}", begun.elapsed());
    assert_eq!(TOLD.load(Ordering::SeqCst), 202);
    assert_eq!(commits(&root), before, "a refused command writes nothing");
    for client in held {
        client.close().await.expect("the long command ends");
    }
    line.seed(&config, &root.join("eidnara"))
        .await
        .expect("the same statement is written now");
}

/// A seeding line that waits for its turn is held to the marker and to the publication as they stand at each ask: a marker
/// that is taken away meanwhile, and a publication that is, each end it by its own word, and nothing is written. Rejects a
/// wait that goes by the first look.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_seeding_line_that_waits_goes_by_the_marker_and_the_publication_of_each_ask() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = start_for_seeding(&root).await;
    let _held = both_places(&daemon).await;
    let managed = root.join("eidnara");
    let line = SeedLine::parse(&put("workspace-a", "note", "never written")).expect("a statement");
    let before = commits(&root);
    for (path, word) in [
        (managed.join(SEEDING_MARKER), NO_MARKER),
        (daemon.connection_file(), FOREIGN_PUBLICATION),
    ] {
        let (steps, aside) = (AtomicUsize::new(0), path.with_extension("aside"));
        let away = (path.clone(), aside.clone());
        let config =
            GatewayConfig::new(daemon.connection_file()).with_behind_the_latch(move || {
                // The first step is behind the first look at the marker, the second behind the judgment of the first ask.
                if steps.fetch_add(1, Ordering::SeqCst) == 1 {
                    std::fs::rename(&away.0, &away.1).expect("the file goes");
                }
            });
        let seeded = line.seed(&config, &managed).await;
        assert_eq!(seeded, Err(SeedError::Rejected(word.to_owned())));
        std::fs::rename(&aside, &path).expect("the file comes back");
    }
    assert_eq!(
        commits(&root),
        before,
        "a rejected statement writes nothing"
    );
}

/// The daemon's answer on `client` to the bytes `body`, or the code of its refusal. `harness` is the route's.
async fn answer(client: &Client, harness: &str, body: Vec<u8>) -> Result<Value, String> {
    let root = unmapped_root("workspace-a");
    let target = RouteTarget {
        module_id: "context".to_owned(),
        kind: TargetKind::ToolProvider,
    };
    let identity = route_identity(&root, harness, "session-1");
    let route = client.open_route(target, identity).await;
    let route = route.map_err(|error| error.code().to_owned())?;
    let answer = client.request(route, body, RequestOptions::default()).await;
    client.close_route(route).await.expect("the route closes");
    let answer = answer.map_err(|error| error.code().to_owned())?;
    Ok(serde_json::from_slice(&answer.body).expect("a JSON answer"))
}

/// A program that says falsely that it is an operator's command has the two places and no session: no route of a harness
/// opens for it, and on a route of its own each method but those of an operator is refused, where a client's connection is
/// served. So is a body that names no method, and the last of two names counts, as everywhere. Rejects a daemon that counts
/// such a connection among the commands and serves it as a client.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_connection_that_says_it_is_a_command_has_no_session() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = start_for_seeding(&root).await;
    let [command, _] = both_places(&daemon).await;
    let client = daemon.client().await;
    let asked = |method: &str| {
        let request = route_request(method, "session-1", &unmapped_root("workspace-a"));
        request.to_string().into_bytes()
    };
    for harness in ["opencode", "pi", "claude-code"] {
        let refused = answer(&command, harness, asked("kernel.project.show")).await;
        assert_eq!(
            refused,
            Err("host.unsupported_operation".to_owned()),
            "{harness}"
        );
    }
    let served = answer(&client, "opencode", asked("kernel.project.show")).await;
    assert_eq!(
        served.expect("a session's route")["state"]["kind"],
        "available"
    );

    let refusal = || Err("host.method_not_open_to_a_command".to_owned());
    for method in [
        "kernel.read",
        "session.status",
        "session.delete",
        "memory.capture",
        "transform",
    ] {
        assert_eq!(
            answer(&command, "cli", asked(method)).await,
            refusal(),
            "{method}"
        );
        assert_ne!(
            answer(&client, "cli", asked(method)).await,
            refusal(),
            "{method}"
        );
    }
    for body in [
        r#"{"session_id":"session-1"}"#,
        r#"{"method":7}"#,
        r#"["kernel.project.show"]"#,
        r#"{"name":"memory","arguments":{}}"#,
        r#"{"method":"kernel.project.show","method":"kernel.read"}"#,
        "no JSON",
    ] {
        assert_eq!(
            answer(&command, "cli", body.into()).await,
            refusal(),
            "{body}"
        );
    }
    // A whole pass is decoded on a way of its own, ahead of the tree in which every other body's method is looked up.
    let message = json!({"mid": "m1", "ordinal": 1, "ck": {"role": "user",
        "content": [{"kind": {"type": "text", "text": "a made-up message"}}],
        "meta": {"harness_id": "m1"}}});
    let pass = json!({
        "method": "transform", "kind": "transform", "boundary": null, "base_revision": "r1",
        "serializer_profile": "owned-llmrunner", "session_id": "session-1", "render_config": "made-up",
        "usage": {"current_total_input_tokens": 10, "context_limit_tokens": 100_000},
        "messages": [message],
    });
    let pass = pass.to_string().into_bytes();
    assert_eq!(answer(&command, "cli", pass.clone()).await, refusal());
    let passed = answer(&client, "cli", pass).await.expect("a client's pass");
    assert_eq!(passed["committed"], true, "{passed}");
    for method in ["kernel.project.show", "kernel.project.export"] {
        let served = answer(&command, "cli", asked(method)).await.expect(method);
        assert_eq!(served["state"]["kind"], "available", "{method}: {served}");
    }
    let asked = json!({"method": "search.lifecycle.status"})
        .to_string()
        .into_bytes();
    let served = answer(&command, "cli", asked.clone()).await;
    assert_eq!(served, answer(&client, "cli", asked).await);
    assert_ne!(
        served,
        refusal(),
        "every route that holds the key has the search's operations"
    );
}
