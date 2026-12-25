//! What a lifecycle command says of the daemon when another lifecycle transaction holds the lock.
//!
//! `stop` and `restart` give the lock a short wait and then refuse with `lifecycle_busy`. The refusal's `state` is
//! read by a person as the first word behind the command's name (`Daemon stop: stopped (lifecycle_busy)`) and by a
//! script as the `state` field, so it has to be what the root's own evidence shows. The probe reads that evidence
//! without the transaction lock, and the same command line reads it for `status`.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]

use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::Value;

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

fn run(root: &Path, args: &[&str]) -> (i32, Value) {
    let output = Command::new(BIN)
        .args(args)
        .env_clear()
        .env("XDG_DATA_HOME", root)
        .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")
        .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("eidnara-host runs");
    let stdout = String::from_utf8(output.stdout).expect("stdout is UTF-8");
    let value = serde_json::from_str(stdout.trim()).unwrap_or_else(|error| {
        panic!(
            "one JSON result expected ({error}): {stdout:?} {:?}",
            String::from_utf8_lossy(&output.stderr)
        )
    });
    (output.status.code().expect("an exit code"), value)
}

/// The words of a result that a reader goes by.
fn words(value: &Value) -> (bool, String, String) {
    (
        value["ok"].as_bool().expect("ok"),
        value["state"].as_str().expect("state").to_owned(),
        value["reason"].as_str().expect("reason").to_owned(),
    )
}

#[test]
fn a_command_refused_for_a_busy_lock_does_not_call_a_serving_daemon_stopped() {
    if !cfg!(debug_assertions) {
        panic!("the development payload starts through the self-exec switch of a debug build");
    }
    let scratch = tempfile::tempdir().expect("scratch");
    let data = scratch.path().join("data");
    let payload = scratch.path().join("payload");
    std::fs::create_dir_all(payload.join("bin")).expect("payload dir");
    std::fs::write(payload.join("bin/tool"), b"#dev-binary-bytes").expect("payload file");
    std::fs::set_permissions(
        payload.join("bin/tool"),
        std::fs::Permissions::from_mode(0o700),
    )
    .expect("payload mode");
    let payload = payload.to_str().expect("payload path");

    let (code, started) = run(&data, &["start", "--payload-dir", payload]);
    assert_eq!(
        (code, words(&started)),
        (0, (true, "running".to_owned(), "started".to_owned())),
        "{started}"
    );

    // Another lifecycle transaction, as a harness's start or a second terminal's restart holds it.
    let held = host_runtime::LifecycleTransactionLock::acquire_exclusive(Some(&data))
        .expect("the test holds the transaction lock");
    let (_, probed) = run(&data, &["probe"]);
    let (stop_code, stop) = run(&data, &["stop"]);
    let (restart_code, restart) = run(&data, &["restart", "--payload-dir", payload]);
    drop(held);
    let (_, stopped) = run(&data, &["stop"]);

    assert_eq!(
        words(&probed),
        (true, "running".to_owned(), "healthy".to_owned()),
        "the probe reads the serving daemon while the lock is held: {probed}"
    );
    assert_eq!(
        words(&stopped),
        (true, "stopped".to_owned(), "stopped".to_owned()),
        "cleanup: {stopped}"
    );
    let refused = (false, "running".to_owned(), "lifecycle_busy".to_owned());
    assert_eq!((stop_code, words(&stop)), (1, refused.clone()), "{stop}");
    assert_eq!((restart_code, words(&restart)), (1, refused), "{restart}");
}
