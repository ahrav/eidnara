//! Every reader of the user's configuration file in one daemon, under a configuration home whose name is no UTF-8, and
//! under one that no plugin can hand on as it is.

use super::*;
use crate::memory_reviewer::worker::MemoryReviewerHost;
use host_runtime::model_execution::supervisor::Supervisor;
use memory_reviewer_switch_tests::IdleBackend;
use std::os::unix::ffi::OsStrExt as _;

const CHILD: &str = "EIDNARA_ONE_HOME_TEST_CHILD";

/// Each key but `review` stands against its default, so a reader that reads another file, or none, gives another answer.
const USER_FILE: &str = r#"{
    "memory": { "enabled": false, "pasted_text": { "enabled": true } },
    "verifier": { "enabled": true },
    "memory_reviewer": { "enabled": true, "review": "session", "model": "one/a" },
    "project_docs": { "files": ["ONE.md"] }
}"#;

/// What each reader makes of [`USER_FILE`], by the key that it reads there.
const READ: [&str; 11] = [
    "route.memory=false",
    "route.pasted_text=true",
    "route.verifier=true",
    "consent.capture=No { unread: false }",
    "consent.pasted_text=true",
    "consent.review_reads=Sessions",
    "verifier.enabled=true",
    "documents.listed=Some([DocumentPath(\"ONE.md\")])",
    "listing.review=Some(\"one/a\")",
    "sweep.candidates=true, behind a project's no true",
    "listing.memory_by_root=Sessions, behind a project's no Nothing",
];

/// What each reader answers where no file is read. With memory on in [`USER_FILE`] each one answers otherwise.
const UNREAD: [&str; 11] = [
    "route.memory=false",
    "route.pasted_text=false",
    "route.verifier=false",
    "consent.capture=No { unread: true }",
    "consent.pasted_text=false",
    "consent.review_reads=Nothing",
    "verifier.enabled=false",
    "documents.listed=None",
    "listing.review=None",
    "sweep.candidates=false, behind a project's no false",
    "listing.memory_by_root=Nothing, behind a project's no Nothing",
];

/// A daemon as its own start builds it, with its data directory and its worker.
async fn started() -> (
    tempfile::TempDir,
    Handler,
    Arc<crate::memory_reviewer::worker::Worker>,
) {
    let data = tempfile::tempdir().unwrap();
    let handler = Handler::new().with_memory_reviewer_host(Arc::new(MemoryReviewerHost {
        supervisor: Arc::new(Supervisor::new(Arc::new(IdleBackend))),
        credentials: Default::default(),
        credential_identities: Default::default(),
        worker_instance: "worker-one-home".to_owned(),
        names_bedrock_endpoint: false,
    }));
    let descriptor = dev_descriptor_at(data.path().to_str().unwrap());
    handler.begin_store_open(descriptor).unwrap();
    let until = Instant::now() + Duration::from_secs(30);
    let worker = loop {
        if let Some(worker) = handler.memory_reviewer_worker.get() {
            break Arc::clone(worker);
        }
        assert!(Instant::now() < until, "{:?}", handler.kernel.state());
        tokio::time::sleep(Duration::from_millis(10)).await;
    };
    (data, handler, worker)
}

fn scope_of(project: &Path) -> crate::memory_reviewer::worker::RootScope {
    let bound = kernel_routes::ProjectBinding::new(project);
    crate::memory_reviewer::worker::RootScope {
        project_root: project.to_owned(),
        project_digest: bound.digest().to_owned(),
        scope_id: bound.scope_id(),
        bound: true,
    }
}

/// A daemon as its own start builds it, and one bound project. Prints what each reader read.
async fn print_what_each_reader_reads() {
    crate::memory_capture::stepped_clock::SteppedClock::new().holds_here();
    let (data, handler, worker) = started().await;
    let project = data.path().join("project");
    std::fs::create_dir(&project).unwrap();
    let identity = kernel_route_fixtures::route_identity(&project, "pi", "ses");
    let bound = handler.bind(test_route(7), identity).await;
    assert!(matches!(bound, BindOutcome::Accept));

    let route = handler.config_loader()(&project);
    // With one test thread the harness leaves its line open ahead of the test.
    println!();
    println!("route.memory={}", route.memory_enabled);
    println!("route.pasted_text={}", route.memory_pasted_text);
    println!("route.verifier={}", route.verifier_enabled);
    println!("consent.capture={:?}", handler.capture_consent.word());
    println!("consent.pasted_text={}", handler.pasted_text.enabled());
    println!("consent.review_reads={:?}", handler.review_reads.word());
    println!(
        "verifier.enabled={}",
        verifier_task::enabled_reader()(&project)
    );
    println!("documents.listed={:?}", handler.listed_documents().word());
    let sweep = handler.candidates_enabled();
    let sweeps = sweep();
    // The worker runs passes of its own from its start, and the first listing of a switched root gives the root its
    // authority in several writes. This listing has the worker to itself, so no pass stands between those writes.
    let _no_pass = tokio::time::timeout(Duration::from_secs(30), worker.switched.serial.lock())
        .await
        .expect("the pass at work ends");
    let listed = (worker.projects)();
    let review = listed.first().and_then(|project| project.review.as_ref());
    println!(
        "listing.review={:?}",
        review.map(|review| &review.model_ref)
    );
    let memory_by_root = worker.switched.memory_by_root.as_ref().unwrap();
    let root = scope_of(&project);
    std::fs::write(project.join("a-file"), "").unwrap();
    let reads = memory_by_root(&root);
    std::fs::create_dir(project.join(".eidnara")).unwrap();
    let no = r#"{ "memory_reviewer": { "enabled": false } }"#;
    std::fs::write(project.join(".eidnara/eidnara.jsonc"), no).unwrap();
    let behind_it = memory_by_root(&root);
    let identity = kernel_route_fixtures::route_identity(&project, "pi", "ses-behind");
    let bound = handler.bind(test_route(8), identity).await;
    assert!(matches!(bound, BindOutcome::Accept));
    println!(
        "sweep.candidates={sweeps}, behind a project's no {}",
        sweep()
    );
    println!("listing.memory_by_root={reads:?}, behind a project's no {behind_it:?}");
}

/// Runs the test `name` of this module again as a child, with `variable` naming its configuration home. Gives what the
/// child's readers printed, and its log.
fn child_under(name: &str, variable: &str, home: &Path, scratch: &Path) -> (Vec<String>, String) {
    let module = module_path!().split_once("::").unwrap().1;
    let child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "--nocapture", &format!("{module}::{name}")])
        .env_remove("XDG_CONFIG_HOME")
        .env("HOME", scratch)
        .env(CHILD, "1")
        .env(variable, home)
        .output()
        .unwrap();
    let printed = String::from_utf8_lossy(&child.stdout);
    let stderr = String::from_utf8_lossy(&child.stderr).into_owned();
    assert!(child.status.success(), "{variable}: {printed}\n{stderr}");
    let of_readers = [
        "route.",
        "consent.",
        "verifier.",
        "documents.",
        "sweep.",
        "listing.",
    ];
    let read = printed
        .lines()
        .filter(|line| of_readers.iter().any(|reader| line.starts_with(reader)))
        .map(str::to_owned)
        .collect();
    (read, stderr)
}

/// The environment is one for all threads of a process, so the test starts itself as a child under each home. Rejects a
/// reader that takes the home by `std::env::var`: it has no value then, and the reader falls to `$HOME/.config`, where no
/// file stands, or to no home at all.
#[tokio::test]
async fn every_reader_of_the_daemon_takes_one_home() {
    if std::env::var_os(CHILD).is_some() {
        return print_what_each_reader_reads().await;
    }
    let name = stringify!(every_reader_of_the_daemon_takes_one_home);
    for (variable, directory) in [("XDG_CONFIG_HOME", ""), ("HOME", ".config")] {
        let scratch = tempfile::tempdir().unwrap();
        let home = scratch
            .path()
            .join(std::ffi::OsStr::from_bytes(b"home-\xff"));
        let tier = home.join(directory).join("eidnara");
        std::fs::create_dir_all(&tier).unwrap();
        std::fs::write(tier.join("eidnara.jsonc"), USER_FILE).unwrap();
        let (read, log) = child_under(name, variable, &home, scratch.path());
        assert_eq!(read, READ, "{variable}: {log}");

        let of_memories = USER_FILE.replacen("session", "memory", 1);
        std::fs::write(tier.join("eidnara.jsonc"), of_memories).unwrap();
        let (read, log) = child_under(name, variable, &home, scratch.path());
        let mut expected = READ;
        expected[5] = "consent.review_reads=Memories";
        expected[10] = "listing.memory_by_root=Nothing, behind a project's no Nothing";
        assert_eq!(read, expected, "{variable}, with memory off: {log}");
    }
}

/// The worker's looks at more projects than one cache holds, as after a day of many. Behind them the route of the first one still goes by the version of its file that stood ahead of the break. Rejects looks that load through the routes' cache, and ones that write the line on the user's file a second time.
#[tokio::test]
async fn a_pass_over_many_projects_leaves_what_their_routes_hold() {
    let name = stringify!(a_pass_over_many_projects_leaves_what_their_routes_hold);
    if std::env::var_os(CHILD).is_none() {
        let scratch = tempfile::tempdir().unwrap();
        let tier = scratch.path().join("home/eidnara");
        std::fs::create_dir_all(&tier).unwrap();
        let on = USER_FILE.replacen("\"enabled\": false", "\"enabled\": true", 1);
        std::fs::write(tier.join("eidnara.jsonc"), on).unwrap();
        let home = scratch.path().join("home");
        let (_, log) = child_under(name, "XDG_CONFIG_HOME", &home, scratch.path());
        let of_the_file = log.matches("the user's configuration file").count();
        assert_eq!(of_the_file, 1, "a look writes no line of its own: {log}");
        return;
    }
    let (data, handler, worker) = started().await;
    crate::memory_capture::stepped_clock::SteppedClock::new().holds_here();
    let looks = worker.switched.memory_by_root.as_ref().unwrap();
    let projects: Vec<PathBuf> = (0..10)
        .map(|at| data.path().join(format!("project-{at}")))
        .collect();
    let write = |project: &Path, text: &str| {
        std::fs::create_dir_all(project.join(".eidnara")).unwrap();
        std::fs::write(project.join(".eidnara/eidnara.jsonc"), text).unwrap();
    };
    for project in &projects {
        write(project, r#"{ "execute_threshold_percentage": 70 }"#);
    }
    let of_the_route = handler.config_loader();
    let is_held = |project: &Path| {
        let config = of_the_route(project);
        (config.execute_threshold_percentage, config.memory_enabled)
    };
    assert_eq!(is_held(&projects[0]), (70.0, true));
    for project in &projects {
        assert_eq!(
            looks(&scope_of(project)),
            crate::config::ReviewReads::Sessions
        );
    }
    let (answers, answer) = std::sync::mpsc::channel();
    let read = std::thread::scope(|scope| {
        let at_the_routes = handler.config.lock().unwrap();
        scope.spawn(|| answers.send(looks(&scope_of(&projects[1]))));
        let read = answer.recv_timeout(Duration::from_secs(30));
        drop(at_the_routes);
        read
    });
    let sessions = crate::config::ReviewReads::Sessions;
    assert_eq!(read, Ok(sessions), "no look waits for a route");
    write(&projects[0], "{");
    assert_eq!(
        is_held(&projects[0]),
        (70.0, true),
        "the version before it stands in"
    );
}

/// The two homes that a plugin cannot hand on as they are: a name in which its runtime put U+FFFD for bytes that are no
/// UTF-8, and a path that goes up from a directory that is not there. The file of each turns memory and each grant on, at
/// the place that the name spells or the folded path gives. Rejects a daemon in which any reader reads that file or takes
/// it for missing, and one that takes any `..` for the sign. `configuration-home.test.ts` holds each plugin to the same
/// homes, and `a_home_that_is_not_followed_is_told_with_its_cause` of `config.rs` the warnings.
#[tokio::test]
async fn a_home_that_is_not_decoded_or_not_resolved_turns_memory_off() {
    if std::env::var_os(CHILD).is_some() {
        return print_what_each_reader_reads().await;
    }
    let name = stringify!(a_home_that_is_not_decoded_or_not_resolved_turns_memory_off);
    let on = USER_FILE.replacen("\"enabled\": false", "\"enabled\": true", 1);
    for (variable, directory) in [("XDG_CONFIG_HOME", ""), ("HOME", ".config")] {
        for (home, stands, is_read) in [
            ("home-\u{fffd}", "home-\u{fffd}", false),
            ("missing/../cfg", "cfg", false),
            ("real/../cfg", "cfg", true),
        ] {
            let scratch = tempfile::tempdir().unwrap();
            std::fs::create_dir(scratch.path().join("real")).unwrap();
            let tier = scratch.path().join(stands).join(directory).join("eidnara");
            std::fs::create_dir_all(&tier).unwrap();
            std::fs::write(tier.join("eidnara.jsonc"), &on).unwrap();
            let home = scratch.path().join(home);

            let (read, log) = child_under(name, variable, &home, scratch.path());

            let case = format!("{variable} {}: {read:?}\n{log}", home.display());
            if is_read {
                let other = |(read, unread): (&String, &str)| read != unread;
                assert!(read.iter().zip(UNREAD).all(other), "{case}");
                assert_eq!((read.len(), &*read[7]), (READ.len(), READ[7]), "{case}");
            } else {
                assert_eq!(read, UNREAD, "{case}");
            }
        }
    }
}
