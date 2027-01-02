//! A development payload whose manifest binds its files, as an installed package's does.

use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

pub fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::Digest as _;
    format!("{:x}", sha2::Sha256::digest(bytes))
}

/// The sha256 of a file's bytes, streamed through `std::io::copy`.
pub fn file_sha256(path: &Path) -> String {
    use sha2::Digest as _;
    let mut file = std::fs::File::open(path).expect("payload file opens");
    let mut hasher = sha2::Sha256::new();
    std::io::copy(&mut file, &mut hasher).expect("payload file reads");
    format!("{:x}", hasher.finalize())
}

/// Writes a development payload bound by `payload-manifest.json`: `program` as the launcher and one notices file, which
/// holds `said`. Two payloads of one program that say another thing differ in their manifests alone.
/// Returns the digest of the manifest's bytes.
pub fn write_payload_bound_to(dir: &Path, program: &Path, said: &str) -> String {
    let launcher = dir.join("payload/bin/eidnara-host");
    let notices = dir.join("payload/notices.txt");
    std::fs::create_dir_all(launcher.parent().expect("launcher parent")).expect("payload dirs");
    std::fs::copy(program, &launcher).expect("copy the launcher into the payload");
    std::fs::set_permissions(&launcher, std::fs::Permissions::from_mode(0o755))
        .expect("launcher mode");
    std::fs::write(&notices, said).expect("payload notices");
    std::fs::set_permissions(&notices, std::fs::Permissions::from_mode(0o644))
        .expect("notices mode");
    let entry = |path: &Path, rel: &str, mode: &str| {
        serde_json::json!({
            "path": rel,
            "type": "file",
            "size": std::fs::metadata(path).expect("payload file metadata").len(),
            "mode": mode,
            "sha256": file_sha256(path),
        })
    };
    let version = daemon::release_contract::RELEASE_VERSION;
    let manifest = serde_json::json!({
        "schema": "eidnara.payload-manifest/v1",
        "release": {"id": "eidnara-host-release", "version": version},
        "release_contract_sha256": daemon::release_contract::release_contract_sha256(),
        "production_inputs_lock_sha256": daemon::production_inputs::production_inputs_lock_sha256(),
        "mode": "development",
        "package": {"name": "@eidnara/host-linux-x64-gnu", "version": version, "target": "linux-x64-gnu"},
        "platform_floor": {},
        "local_embeddings": "absent",
        "launcher": "payload/bin/eidnara-host",
        "files": [
            entry(&launcher, "payload/bin/eidnara-host", "755"),
            entry(&notices, "payload/notices.txt", "644"),
        ],
    });
    let bytes = serde_json::to_vec(&manifest).expect("payload manifest serializes");
    std::fs::write(dir.join("payload-manifest.json"), &bytes).expect("payload manifest");
    sha256_hex(&bytes)
}
