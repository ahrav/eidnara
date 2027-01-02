//! What `release/production-inputs.lock.json` holds for the platform that the test runs on.

use serde_json::Value;

/// The lock's `platforms` entry of the row of `release/host-release.json` whose addon target is this program's.
pub fn locked_platform(lock: &Value) -> Value {
    let contract: Value =
        serde_json::from_str(include_str!("../../../../release/host-release.json"))
            .expect("the release contract parses");
    let own = format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH);
    let libc = if cfg!(target_env = "gnu") {
        "glibc"
    } else {
        ""
    };
    let row = contract["platforms"]["supported"]
        .as_array()
        .expect("the contract lists its supported platforms")
        .iter()
        .find(|row| row["native_target"] == own.as_str() && row["libc"] == libc)
        .unwrap_or_else(|| panic!("{own} is not a supported platform"));
    lock["platforms"][row["target"].as_str().expect("the row's target")].clone()
}
