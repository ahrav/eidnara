//! Every reader of the user's configuration file in one daemon, under a configuration home whose name is no UTF-8, and
//! under one that no plugin can hand on as it is.

use super::*;
use crate::memory_reviewer::worker::MemoryReviewerHost;
use host_runtime::model_execution::supervisor::Supervisor;
use memory_reviewer_switch_tests::IdleBackend;
use std::os::unix::ffi::OsStrExt as _;

const CHILD: &str = "EIDNARA_ONE_HOME_TEST_CHILD";

/// Each key stands against its default, so a reader that reads another file, or none, gives another answer.
const USER_FILE: &str = r#"{
    "memory": { "enabled": false, "pasted_text": { "enabled": true } },
    "verifier": { "enabled": true },
    "memory_reviewer": { "enabled": true, "review": "memory", "model": "one/a" }
}"#;

/// What each reader makes of [`USER_FILE`], by the key that it reads there.
const READ: [&str; 10] = [
    "route.memory=false",
    "route.pasted_text=true",
    "route.verifier=true",
    "consent.capture=No { unread: false }",
    "consent.pasted_text=true",
    "consent.review_reads=Memories",
    "verifier.enabled=true",
    "sweep.candidates=true",
    "listing.review=Some(\"one/a\")",
    "listing.memory_by_root=false",
];

/// A daemon as its own start builds it, and one bound project. Prints what each reader read.
async fn print_what_each_reader_reads() {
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
    println!("listing.memory_by_root={}", memory_by_root(&project));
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
    let of_readers = ["route.", "consent.", "verifier.", "sweep.", "listing."];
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
        let (read, _) = child_under(name, variable, &home, scratch.path());
        assert_eq!(read, READ, "{variable}");
    }
}

/// The two homes that a plugin cannot hand on as they are: a name in which its runtime put U+FFFD for bytes that are no
/// UTF-8, and a path that goes up from a directory that is not there. The file of each turns memory on, at the place that
/// the name spells or the folded path gives. Rejects a daemon that reads that file or takes it for missing, one that names
/// no cause, and one that takes any `..` for the sign. `configuration-home.test.ts` holds each plugin to the same homes.
#[tokio::test]
async fn a_home_that_is_not_decoded_or_not_resolved_turns_memory_off() {
    if std::env::var_os(CHILD).is_some() {
        return print_what_each_reader_reads().await;
    }
    const NOT_DECODED: &str =
        "the name of the configuration home is not UTF-8; memory is off until it is";
    const NOT_RESOLVED: &str = "the path of the configuration home goes up with `..` from a directory that is not there; memory is off until that directory exists or the `..` is gone, unless an earlier version of the file that this daemon accepted stands in for it";
    let name = stringify!(a_home_that_is_not_decoded_or_not_resolved_turns_memory_off);
    for (variable, directory) in [("XDG_CONFIG_HOME", ""), ("HOME", ".config")] {
        for (home, stands, sign) in [
            ("home-\u{fffd}", "home-\u{fffd}", Some(NOT_DECODED)),
            ("missing/../cfg", "cfg", Some(NOT_RESOLVED)),
            ("real/../cfg", "cfg", None),
        ] {
            let scratch = tempfile::tempdir().unwrap();
            std::fs::create_dir(scratch.path().join("real")).unwrap();
            let below = Path::new(directory).join("eidnara");
            let tier = scratch.path().join(stands).join(&below);
            std::fs::create_dir_all(&tier).unwrap();
            // The verifier is off by default, so it shows whether the file was read.
            let on = r#"{ "memory": { "enabled": true }, "verifier": { "enabled": true } }"#;
            std::fs::write(tier.join("eidnara.jsonc"), on).unwrap();
            let home = scratch.path().join(home);

            let (read, log) = child_under(name, variable, &home, scratch.path());

            let case = format!("{variable} {}: {read:?}\n{log}", home.display());
            let reads = |line: &str| read.iter().any(|read| read == line);
            assert_eq!(reads("route.memory=true"), sign.is_none(), "{case}");
            assert_eq!(reads("route.memory=false"), sign.is_some(), "{case}");
            assert_eq!(reads("route.verifier=true"), sign.is_none(), "{case}");
            let unread = "consent.capture=No { unread: true }";
            assert_eq!(reads(unread), sign.is_some(), "{case}");
            let file = home.join(below).join("eidnara.jsonc");
            let named = format!("config file {} was not read: ", file.display());
            let warning = sign.map(|sign| format!("{named}{sign}"));
            assert_eq!(log.contains(&named), warning.is_some(), "{case}");
            assert!(log.contains(&warning.unwrap_or_default()), "{case}");
        }
    }
}
