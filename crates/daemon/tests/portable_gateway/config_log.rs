//! What the daemon's log says of the user's configuration file: the file at the start, also where it is absent, and one
//! line at each change of what the daemon took from it for memory. Each line begins with a UTC time.

use std::time::{Duration, Instant};

use super::memory_off::{OFF, ON, checkout, project_tier, switch_memory, user_tier};
use super::support::direct_host::Launch;
use super::support::log_time::text_of;
use super::{Daemon, handle_of, mapped};

/// The loads of the configuration behind [`Daemon::start_beside`] and two [`bind`]s: the start's readiness route is one.
const LOADS: usize = 3;

/// The clock in the form of the log's times, which order as their texts do.
fn clock() -> String {
    chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

/// Binds one gateway to the project `name`, which loads the configuration once, and ends it.
async fn bind(daemon: &Daemon, name: &str) {
    let mut gateway = daemon.gateway();
    let request = mapped("b-1", &format!("ws-{name}"), &checkout(daemon, name));
    handle_of(&gateway.bind(&request).await);
    gateway.close().await;
}

/// Ends `daemon`, prints its log under `state`, and answers the texts of the lines, but for the memory reviewer's one.
/// Each line's time lies between `began` and now.
async fn texts(daemon: Daemon, state: &str, began: &str) -> Vec<String> {
    let Daemon {
        fixture, client, ..
    } = daemon;
    client.close().await.expect("client closes");
    let log = fixture.shutdown().stderr;
    println!("== {state}\n{log}");
    let ended = clock();
    let texts = log.lines().map(|line| {
        let text = text_of(line).unwrap_or_else(|| panic!("no time heads {line:?}"));
        let time = line.split(' ').next().unwrap();
        assert!((began..=&*ended).contains(&time), "{began} {ended}: {line}");
        text.to_owned()
    });
    texts
        .filter(|text| !text.starts_with("daemon: memory_reviewer activation gate closed: "))
        .collect()
}

/// In each of five states the log names the user's file once, however many loads follow, and a refused file's
/// warnings stand at each load, but for the one on its list of transient tools, which stands once. A line at each Bind
/// fails here.
#[tokio::test]
async fn the_log_names_the_users_file_and_says_what_follows_for_memory() {
    for (state, content, said, unread_lists, warnings) in [
        ("absent", None, "is absent and leaves memory on", 0, 0),
        (
            "off",
            Some(OFF),
            "was read whole and turns memory off",
            0,
            0,
        ),
        (
            "a block twice",
            Some(r#"{ "retention": { "transient_tools": ["vault"] }, "retention": {} }"#),
            "was read whole and leaves memory on",
            1,
            0,
        ),
        (
            "no object",
            Some("[]"),
            "was not read whole and turns memory off",
            1,
            2,
        ),
        (
            "cut short",
            Some(r#"{ "memory": { "enabled": "#),
            "was not read whole and turns memory off",
            1,
            3,
        ),
    ] {
        let began = clock();
        let daemon = Daemon::start_beside(content).await;
        let file = user_tier(&daemon, daemon.scratch.path());
        bind(&daemon, "checkout").await;
        bind(&daemon, "checkout").await;
        let (warned, others): (Vec<_>, Vec<_>) = texts(daemon, state, &began)
            .await
            .into_iter()
            .partition(|text| text.starts_with("daemon: config warning: "));
        let file = file.display();
        assert_eq!(
            others,
            [format!(
                "daemon: the user's configuration file {file} {said}"
            )]
        );
        let named = |text: &&String| text.contains(&file.to_string());
        assert_eq!(
            warned.iter().any(|text| named(&text)),
            unread_lists + warnings > 0
        );
        let (lists, others): (Vec<_>, Vec<_>) =
            (warned.iter()).partition(|text| text.contains("every tool's result is transient"));
        assert_eq!(lists.len(), unread_lists, "{state}: {warned:#?}");
        assert_eq!(others.len(), warnings * LOADS, "{state}: {warned:#?}");
    }
}

/// The user's file appears, changes, moves to the tier's other filename and goes while the daemon runs: each change has
/// a line at the first Bind behind it, and none at a second. A line at the start alone fails here, one that waits for a
/// second Bind, and one that leaves out a change of the file's name. So does one that leaves out a change of the file's
/// state under which memory stays on, and one that is written once for all, since the third change brings the second
/// line back. A project whose own file turns memory off is bound while the user's leaves it on, and the log gains no
/// line: neither one on the project's file nor the project's verdict as the user's. The memory tool's answer there is
/// the control that the daemon reads that file.
#[tokio::test]
async fn the_log_holds_one_line_at_each_change_of_the_users_file() {
    let began = clock();
    let daemon = Daemon::start().await;
    let file = user_tier(&daemon, daemon.scratch.path());
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    bind(&daemon, "checkout").await;
    std::fs::write(&file, ON).unwrap();
    bind(&daemon, "checkout").await;
    std::fs::write(&file, OFF).unwrap();
    bind(&daemon, "checkout").await;
    bind(&daemon, "checkout").await;
    std::fs::write(&file, ON).unwrap();
    bind(&daemon, "checkout").await;
    let muted = checkout(&daemon, "muted");
    switch_memory(&daemon, &muted, &project_tier(&daemon, &muted), OFF).await;
    bind(&daemon, "muted").await;
    bind(&daemon, "checkout").await;
    let other = file.with_extension("json");
    std::fs::rename(&file, &other).unwrap();
    bind(&daemon, "checkout").await;
    std::fs::remove_file(&other).unwrap();
    bind(&daemon, "checkout").await;
    std::fs::write(&file, OFF).unwrap();
    bind(&daemon, "checkout").await;
    let expected = [
        (&file, "is absent and leaves memory on"),
        (&file, "was read whole and leaves memory on"),
        (&file, "was read whole and turns memory off"),
        (&file, "was read whole and leaves memory on"),
        (&other, "was read whole and leaves memory on"),
        (&file, "is absent and leaves memory on"),
        (&file, "was read whole and turns memory off"),
    ]
    .map(|(file, said)| {
        format!(
            "daemon: the user's configuration file {} {said}",
            file.display()
        )
    });
    let texts = texts(
        daemon,
        "absent, true, false, true, true by another name, absent, and false",
        &began,
    )
    .await;
    assert_eq!(texts, expected);
}

/// A daemon that no route has reached names the user's file, absent or there, at a UTC time where its own zone is
/// another. A log whose first line waits for a load, and one in local time, fail here.
#[test]
fn the_log_names_the_users_file_ahead_of_any_route() {
    for (content, said) in [
        (None, "is absent and leaves memory on"),
        (Some(OFF), "was read whole and turns memory off"),
    ] {
        let state = tempfile::tempdir().unwrap();
        let config_home = tempfile::tempdir().unwrap();
        let file = config_home.path().join("eidnara/eidnara.jsonc");
        if let Some(content) = content {
            std::fs::create_dir(file.parent().unwrap()).unwrap();
            std::fs::write(&file, content).unwrap();
        }
        let log = tempfile::NamedTempFile::new().unwrap();
        let began = clock();
        let daemon = Launch::at(state.path().to_path_buf())
            .config_home(config_home.path())
            .env("TZ", "Asia/Tokyo")
            .stderr(log.reopen().unwrap().into())
            .start();
        let expected = format!(
            "daemon: the user's configuration file {} {said}",
            file.display()
        );
        let deadline = Instant::now() + Duration::from_secs(10);
        let written = || std::fs::read_to_string(log.path()).unwrap();
        let named = |line: &&str| text_of(line) == Some(&expected);
        let line = loop {
            if let Some(line) = written().lines().find(named) {
                break line.to_owned();
            }
            assert!(Instant::now() < deadline, "{expected}: {}", written());
            std::thread::sleep(Duration::from_millis(20));
        };
        let time = line.split(' ').next().unwrap();
        assert!((&*began..=&*clock()).contains(&time), "{began}: {line}");
        daemon.shutdown();
    }
}

/// The line on a list that cannot be read stands once for each state of the file: where its fault is another one, where the
/// file was written anew with the same fault, and where it was repaired and broken again. One line for all, one at each
/// Bind, and one version's line left out beside another's that comes twice fail here.
#[tokio::test]
async fn the_log_holds_one_line_on_an_unread_list_for_each_state_of_the_file() {
    const TWICE: &str = r#"{ "retention": { "transient_tools": ["vault"] }, "retention": {} }"#;
    const NO_LIST: &str = r#"{ "retention": { "transient_tools": "vault" } }"#;
    let began = clock();
    let daemon = Daemon::start_beside(Some(TWICE)).await;
    let file = user_tier(&daemon, daemon.scratch.path());
    for (age, content) in (1..).zip([NO_LIST, NO_LIST, ON, TWICE]) {
        std::fs::write(&file, content).unwrap();
        // Two writes of one text can fall into one tick of the file system's clock.
        let written = std::time::SystemTime::now() - Duration::from_secs(3600 * age);
        (std::fs::File::options().write(true).open(&file).unwrap())
            .set_modified(written)
            .unwrap();
        bind(&daemon, "checkout").await;
        bind(&daemon, "checkout").await;
    }
    let log = texts(daemon, "an unread list", &began).await;
    let twice = "/retention stands more than once, so";
    let no_list = "/retention/transient_tools is not an array, so";
    // The scratch directory's name can hold any words.
    let path = format!("{}: ", file.display());
    let told = log.iter().filter_map(|text| {
        let (_, fault) = text.split_once(&path)?;
        let is_of = |cause: &&&str| fault.starts_with(**cause);
        [twice, no_list].iter().find(is_of).copied()
    });
    let told: Vec<_> = told.collect();
    assert_eq!(told, [twice, no_list, no_list, twice], "{log:#?}");
}
