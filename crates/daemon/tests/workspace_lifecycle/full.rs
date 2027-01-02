//! The operator's `workspace` commands and the seeding line at a daemon whose sixteen connections other clients hold, and
//! the clients at a daemon whose places for such commands are taken (`docs/host-wire-protocol.md`, Section 7.7).

use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use daemon::kernel_route_fixtures::{route_identity, route_request};
use host_runtime::{Client, RequestOptions, RouteTarget, TargetKind};
use portable_gateway::unmapped_root;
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

/// The line that each of `children` printed, in their order. Each has to end with 0.
fn lines(step: &str, children: Vec<Child>) -> Vec<Value> {
    let ended = children.into_iter().map(|child| {
        let output = child.wait_with_output().expect("the command ends");
        let (status, text) = (output.status.code(), String::from_utf8_lossy);
        let said = (text(&output.stdout), text(&output.stderr));
        // The README promises a program one line there.
        assert!(said.1.lines().count() <= 1, "{step}: {}", said.1);
        (status == Some(0))
            .then(|| printed(&said.0))
            .ok_or_else(|| said.1.into_owned())
    });
    let (done, refused): (Vec<_>, Vec<_>) = ended.partition(Result::is_ok);
    let refused: Vec<String> = refused.into_iter().filter_map(Result::err).collect();
    assert!(
        refused.is_empty(),
        "{step}: {} refused: {refused:?}",
        refused.len()
    );
    done.into_iter().filter_map(Result::ok).collect()
}

/// A client on each of the sixteen connections that the daemon has for its clients, each of which answers.
async fn sixteen_clients(daemon: &FixtureProcess) -> Vec<Client> {
    let mut clients = Vec::new();
    for index in 0..16 {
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

/// Sixteen clients of a neighbour hold every connection for clients. Fifteen other workspaces are each written to,
/// archived, exported, opened again, handed over, read, and deleted, all fifteen at once at each step, and no line is
/// refused. The clients stay connected and are served behind it, and a seventeenth client is told that the daemon is full.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fifteen_workspaces_live_their_lives_beside_sixteen_clients_of_a_neighbour() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = start_for_seeding(&root).await;
    let clients = sixteen_clients(&daemon).await;
    let all = |name: &str| -> Vec<String> { (0..15).map(|at| format!("{name}-{at}")).collect() };
    let (ours, moved, files) = (all("workspace"), all("moved"), all("file"));
    let act = |act: &str, workspace: &String, more: &[&str]| {
        let args = ["--workspace", workspace, "--operator", OPERATOR];
        workspace_command(&root, act, &[&args, more].concat())
    };
    let step =
        |name: &str, command: &dyn Fn(usize) -> Command| lines(name, started((0..15).map(command)));
    let file = |at: usize| root.join(&files[at]).to_str().unwrap().to_owned();
    let show =
        |workspaces: &[String], at: usize| show_command(&root, &["--workspace", &workspaces[at]]);

    let written = step("seed", &|at| {
        seeding_command(
            &root,
            &put(&ours[at], "note", &format!("the words of note {at}")),
        )
    });
    let archived = step("archive", &|at| act("archive", &ours[at], &[]));
    assert!(
        archived.iter().all(|line| line["state"] == "archived"),
        "{archived:?}"
    );
    let exported = step("export", &|at| {
        act("export", &ours[at], &["--to", &file(at)])
    });
    assert!(
        exported.iter().all(|line| line["records"] == 1),
        "{exported:?}"
    );
    step("restore", &|at| act("restore", &ours[at], &[]));
    let imported = step("import", &|at| {
        act("import", &moved[at], &["--from", &file(at)])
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

    served(&clients).await;
    let more = Client::connect(daemon.connection_file()).await;
    assert!(more.expect_err("each place is taken").is_daemon_full());
}

/// Starts `command` with its standard error on a terminal, and gives the child and what it wrote there once it has ended.
fn at_a_terminal(mut command: Command) -> (Child, std::thread::JoinHandle<String>) {
    use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
    let screen = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY).expect("a terminal");
    grantpt(&screen).and_then(|()| unlockpt(&screen)).unwrap();
    let name = ptsname(&screen, Vec::new()).expect("the terminal's name");
    let mut side = std::fs::OpenOptions::new();
    let side = side.write(true).open(name.to_str().unwrap());
    let side = side.expect("its other side");
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(side);
    let child = command.spawn().expect("the command starts");
    // The command's own copy goes here, so that the read below ends with the child.
    drop(command);
    let read = std::thread::spawn(move || {
        let mut said = Vec::new();
        // A terminal whose other side is closed ends the read with an error.
        let _ = std::io::Read::read_to_end(&mut std::fs::File::from(screen), &mut said);
        String::from_utf8(said).expect("UTF-8")
    });
    (child, read)
}

/// Two commands that take long hold both places that the daemon keeps for commands, and forty more wait for their turn.
/// Sixteen clients then connect and are served, and no command has ended by then. Once one of the two long ones ends, each
/// of the forty runs and has written the one line that a program reads, and a command at a terminal has said there once
/// that it waits. Rejects a daemon whose commands take the clients' connections where their own are taken, and one in
/// which a waiting command holds one of the thirty-two slots in which a client signs in.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_row_of_commands_that_wait_shuts_out_no_client() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = start_for_seeding(&root).await;
    let long = || Client::connect_command(daemon.connection_file(), |_| true, Duration::ZERO);
    let first = long().await.expect("a place of a command");
    let second = long().await.expect("the other place");
    let command = |at: usize| show_command(&root, &["--workspace", &format!("workspace-{at}")]);
    let mut waiting = started((0..40).map(command));
    let (person, screen) = at_a_terminal(command(40));
    waiting.push(person);
    let begun = Instant::now();
    // Longer than the two seconds behind which a command says that it waits, and than the second that a client waits.
    while begun.elapsed() < Duration::from_secs(5) {
        for client in sixteen_clients(&daemon).await {
            client.close().await.expect("the client closes");
        }
    }
    for (at, child) in waiting.iter_mut().enumerate() {
        let ended = child.try_wait().expect("the command's state");
        assert_eq!(
            ended, None,
            "command {at} ended, and both places were taken"
        );
    }
    first.close().await.expect("the long command ends");
    let clients = sixteen_clients(&daemon).await;
    lines("show", waiting);
    served(&clients).await;
    second.close().await.expect("the other long command ends");
    let said = screen.join().expect("the terminal is read");
    let said: Vec<&str> = said.lines().collect();
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(
        said[0].ends_with("waiting for one, for up to a minute"),
        "{said:?}"
    );
    assert!(
        said[1].starts_with("eidnara-host workspace: read; "),
        "{said:?}"
    );
}

/// The daemon's answer on `client` to `method`, or the code of its refusal. `harness` is the route's.
async fn answer(client: &Client, harness: &str, method: &str) -> Result<Value, String> {
    let root = unmapped_root("workspace-a");
    let target = RouteTarget {
        module_id: "context".to_owned(),
        kind: TargetKind::ToolProvider,
    };
    let identity = route_identity(&root, harness, "session-1");
    let route = client.open_route(target, identity).await;
    let route = route.map_err(|error| error.code().to_owned())?;
    let body = route_request(method, "session-1", &root).to_string();
    let options = RequestOptions::default();
    let answer = client.request(route, body.into_bytes(), options).await;
    client.close_route(route).await.expect("the route closes");
    let answer = answer.map_err(|error| error.code().to_owned())?;
    Ok(serde_json::from_slice(&answer.body).expect("a JSON answer"))
}

/// A program that says falsely that it is an operator's command has the two places and no session: no route of a harness
/// opens for it, and on a route of its own each method but the three of the commands and the seeding line is refused,
/// where a client's connection is served. It cannot stop the daemon either. Rejects a daemon that counts such a connection
/// among the commands and serves it as a client.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_connection_that_says_it_is_a_command_has_no_session() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = start_for_seeding(&root).await;
    let file = daemon.connection_file();
    let command = Client::connect_command(&file, |_| true, Duration::ZERO).await;
    let command = command.expect("a place of a command");
    let client = daemon.client().await;

    for harness in ["opencode", "pi", "claude-code"] {
        let refused = answer(&command, harness, "kernel.project.show").await;
        assert_eq!(
            refused,
            Err("host.unsupported_operation".to_owned()),
            "{harness}"
        );
    }
    let served = answer(&client, "opencode", "kernel.project.show").await;
    assert_eq!(
        served.expect("a session's route")["state"]["kind"],
        "available"
    );

    for method in [
        "kernel.read",
        "session.status",
        "session.delete",
        "memory.capture",
        "transform",
    ] {
        let refused = answer(&command, "cli", method).await;
        let code = "host.method_not_open_to_a_command".to_owned();
        assert_eq!(refused, Err(code), "{method}");
    }
    let read = answer(&client, "cli", "kernel.read")
        .await
        .map_err(|code| code.contains("command"));
    assert_ne!(read, Err(true), "a client's read is judged as a read");
    for method in ["kernel.project.show", "kernel.project.export"] {
        let served = answer(&command, "cli", method).await.expect(method);
        assert_eq!(served["state"]["kind"], "available", "{method}: {served}");
    }
    let refused = command
        .host_shutdown()
        .await
        .expect_err("no command stops the daemon");
    assert_eq!(refused.code(), "host.unsupported_operation");
    client.host_status().await.expect("the daemon serves on");
}
