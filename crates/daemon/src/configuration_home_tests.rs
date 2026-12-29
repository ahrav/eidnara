//! Every reader of the user's configuration file in one daemon, under a configuration home whose name is no UTF-8.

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
    "memory_reviewer": { "enabled": true, "review": "session", "model": "one/a" }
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
    "sweep.candidates=true",
    "listing.review=Some(\"one/a\")",
    "listing.memory_by_root=Sessions",
    "listing.memory_by_root=Nothing",
];

/// A daemon as its own start builds it, and one bound project. Prints what each reader read.
async fn print_what_each_reader_reads() {
    let data = tempfile::tempdir().unwrap();
    let handler = Handler::new().with_memory_reviewer_host(Arc::new(MemoryReviewerHost {
        supervisor: Arc::new(Supervisor::new(Arc::new(IdleBackend))),
        credentials: Default::default(),
        credential_identities: Default::default(),
        worker_instance: "worker-one-home".to_owned(),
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
    println!("sweep.candidates={}", handler.candidates_enabled()());
    let listed = (worker.projects)();
    let review = listed.first().and_then(|project| project.review.as_ref());
    println!(
        "listing.review={:?}",
        review.map(|review| &review.model_ref)
    );
    let memory_by_root = worker.switched.memory_by_root.as_ref().unwrap();
    println!("listing.memory_by_root={:?}", memory_by_root(&project));
    std::fs::create_dir(project.join(".eidnara")).unwrap();
    let no = r#"{ "memory_reviewer": { "enabled": false } }"#;
    std::fs::write(project.join(".eidnara/eidnara.jsonc"), no).unwrap();
    println!("listing.memory_by_root={:?}", memory_by_root(&project));
}

/// The environment is one for all threads of a process, so the test starts itself as a child under each home. Rejects a
/// reader that takes the home by `std::env::var`: it has no value then, and the reader falls to `$HOME/.config`, where no
/// file stands, or to no home at all.
#[tokio::test]
async fn every_reader_of_the_daemon_takes_one_home() {
    if std::env::var_os(CHILD).is_some() {
        return print_what_each_reader_reads().await;
    }
    let module = module_path!().split_once("::").unwrap().1;
    let name = stringify!(every_reader_of_the_daemon_takes_one_home);
    for (variable, directory) in [("XDG_CONFIG_HOME", ""), ("HOME", ".config")] {
        let scratch = tempfile::tempdir().unwrap();
        let home = scratch
            .path()
            .join(std::ffi::OsStr::from_bytes(b"home-\xff"));
        let tier = home.join(directory).join("eidnara");
        std::fs::create_dir_all(&tier).unwrap();
        std::fs::write(tier.join("eidnara.jsonc"), USER_FILE).unwrap();
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "--nocapture", &format!("{module}::{name}")])
            .env_remove("XDG_CONFIG_HOME")
            .env("HOME", scratch.path())
            .env(CHILD, "1")
            .env(variable, &home)
            .output()
            .unwrap();
        let printed = String::from_utf8_lossy(&child.stdout);
        let stderr = String::from_utf8_lossy(&child.stderr);
        assert!(child.status.success(), "{variable}: {printed}\n{stderr}");
        let of_readers = ["route.", "consent.", "verifier.", "sweep.", "listing."];
        let read: Vec<_> = printed
            .lines()
            .filter(|line| of_readers.iter().any(|reader| line.starts_with(reader)))
            .collect();
        assert_eq!(read, READ, "{variable}");
    }
}
