//! An unmapped workspace's root, read as a name the file system cannot hold.
//!
//! #1324 (K4) gives a workspace that maps no directory the root `/eidnara-workspace/./<hex64>`. The daemon keeps
//! the spelling of a root that does not resolve, so the workspace's identity is the digest of those bytes for as
//! long as no directory stands at `/eidnara-workspace/<hex64>`; the gateway probes for `/eidnara-workspace` at
//! Bind and refuses while it exists, and #1332 carries the time between that probe and the daemon's own
//! resolution as a residual.
//!
//! A kernel keeps a name out of a namespace by giving it a form the namespace cannot hold. Two such roots are
//! valid route identities on the host wire, and the tests hold each to what the idea needs of the tree: the
//! wire admits it, the daemon keeps its spelling, and no call resolves or creates it.
//!
//! - `/proc/eidnara-workspace/./<hex64>`, the specification's root moved under the process file system. That
//!   file system holds only the names the kernel gives it: a lookup of another name and a `mkdir` of it both
//!   answer that no such entry exists. The daemon reads that root as it reads the specification's, a directory
//!   that is absent, so a bind logs nothing.
//! - A root of exactly 4,096 bytes in one component. Linux resolves and creates no path of 4,096 bytes or more
//!   (`PATH_MAX` counts the ending NUL), and the wire admits a `project_root` of up to 4,096 bytes, so this is
//!   the one length that is a route identity and no path. The daemon's read of a project config file under it
//!   fails as a file that cannot be read, so each bind logs two config warnings.
//!
//! The tests run against the host process over its wire. The last shows what the specification's root does
//! once its directory exists, under a scratch directory that stands where `/` stands on a machine.

#![cfg(target_os = "linux")]
#![forbid(unsafe_code)]

mod support;

use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use daemon::kernel_route_fixtures::{commit_request, read_request, sha256_hex};
use host_runtime::{CallError, Client, ClientRoute, RouteIdentity, RouteTarget, TargetKind};
use serde_json::{Value, json};
use support::direct_host::{FixtureProcess, request_json, wait_for_store};

/// `ENOENT`: the process file system's answer to a lookup and to a `mkdir` of a name it does not hold.
const NO_ENTRY: i32 = 2;

/// `ENAMETOOLONG`: the kernel's answer to a path of `PATH_MAX` bytes or more, before any lookup.
const NAME_TOO_LONG: i32 = 36;

/// The lower-case SHA-256 that #1332 derives an unmapped workspace's root from: the tag, one zero byte and the
/// workspace id.
fn workspace_hex(workspace: &str) -> String {
    let mut bytes = b"eidnara.portable.workspace.v1\0".to_vec();
    bytes.extend_from_slice(workspace.as_bytes());
    sha256_hex(&bytes)
}

/// The specification's root under the process file system, a function of the workspace id alone.
fn proc_root(workspace: &str) -> PathBuf {
    PathBuf::from(format!(
        "/proc/eidnara-workspace/./{}",
        workspace_hex(workspace)
    ))
}

/// A root of 4,096 bytes in one component, a function of the workspace id alone.
fn longest_root(workspace: &str) -> PathBuf {
    let mut root = format!("/eidnara-workspace.{}.", workspace_hex(workspace));
    root.push_str(&"0".repeat(4096 - root.len()));
    PathBuf::from(root)
}

/// The scope id of rows written under `root` when the daemon keeps its spelling: `project:` and the SHA-256 of
/// the root's bytes.
fn scope_of(root: &Path) -> String {
    format!("project:{}", sha256_hex(root.as_os_str().as_bytes()))
}

async fn open(
    client: &Client,
    root: &Path,
    harness: &str,
    session: &str,
) -> Result<ClientRoute, CallError> {
    let target = RouteTarget {
        module_id: "context".to_owned(),
        kind: TargetKind::ToolProvider,
    };
    let identity = RouteIdentity {
        project_root: root.to_path_buf(),
        harness: harness.to_owned(),
        session: session.to_owned(),
        consumer_module_id: None,
        consumer_launch_nonce: None,
        consumer_capabilities: Vec::new(),
        admission_facts: None,
        credential_fingerprints: std::collections::BTreeMap::new(),
    };
    client.open_route(target, identity).await
}

/// Commits one memory named `name` through `route`.
async fn write(client: &Client, route: ClientRoute, root: &Path, session: &str, name: &str) {
    let spec = json!({
        "decision_id": format!("decision-{name}"),
        "object_id": format!("memory-{name}"),
        "domain_id": "memory",
        "decision_kind": "PROJECT_RULES",
        "payload": {"summary": format!("A memory named {name}."), "rationale": ""},
        "source_id": format!("lineage-{name}"),
        "source_revision": 1,
    });
    let operations = vec![json!({"op": "insert_decision", "spec": spec})];
    let request = commit_request(root, session, name, operations, vec![]);
    let committed = request_json(client, route, request).await;
    assert_eq!(committed["state"]["kind"], "available", "{committed}");
}

async fn read(client: &Client, route: ClientRoute, root: &Path, session: &str) -> Value {
    let request = read_request(root, session, "explicit_search", None);
    request_json(client, route, request).await
}

/// The object id and scope id of each row a read serves.
fn served(read: &Value) -> Vec<(String, String)> {
    let rows = read["rows"].as_array().unwrap_or_else(|| panic!("{read}"));
    rows.iter()
        .map(|row| {
            let field = |value: &Value| value.as_str().expect("a string").to_owned();
            (field(&row["object"]["object_id"]), field(&row["scope_id"]))
        })
        .collect()
}

/// Binds both workspaces' roots as the gateway binds, with harness `cli`, and holds each to its own identity:
/// the rows written under a root carry the digest of its bytes, and neither workspace reads the other's rows.
async fn each_root_is_its_own_identity(client: &Client, root: &Path, other: &Path) {
    let session = "ws-a-session";
    let route = open(client, root, "cli", session)
        .await
        .expect("the wire admits the root");
    wait_for_store(client, route, session).await;
    write(client, route, root, session, "first").await;
    assert_eq!(
        served(&read(client, route, root, session).await),
        [("memory-first".to_owned(), scope_of(root))]
    );
    let other_session = "ws-b-session";
    let other_route = open(client, other, "cli", other_session)
        .await
        .expect("a second workspace binds");
    assert_eq!(
        served(&read(client, other_route, other, other_session).await),
        []
    );
    write(client, other_route, other, other_session, "second").await;
    assert_eq!(
        served(&read(client, other_route, other, other_session).await),
        [("memory-second".to_owned(), scope_of(other))]
    );
    assert_ne!(scope_of(root), scope_of(other));
}

#[tokio::test]
async fn a_root_under_the_process_file_system_binds_with_no_warning_and_cannot_be_made() {
    let root = proc_root("ws-a");
    let resolved = fs::canonicalize(&root).expect_err("the root does not resolve");
    assert_eq!(resolved.raw_os_error(), Some(NO_ENTRY));
    let created = fs::create_dir_all(&root).expect_err("the root cannot be made");
    assert_eq!(created.raw_os_error(), Some(NO_ENTRY));

    let fixture = FixtureProcess::start();
    let client = fixture.client().await;
    each_root_is_its_own_identity(&client, &root, &proc_root("ws-b")).await;
    drop(client);
    let log = fixture.shutdown().stderr;
    assert!(!log.contains("config warning"), "{log}");
}

#[tokio::test]
async fn a_root_of_4096_bytes_binds_with_config_warnings_and_can_never_be_a_path() {
    let root = longest_root("ws-a");
    assert_eq!(root.as_os_str().len(), 4096);
    // The kernel refuses the path before any lookup, whatever stands in the file system and whoever asks.
    let resolved = fs::canonicalize(&root).expect_err("the root never resolves");
    assert_eq!(resolved.raw_os_error(), Some(NAME_TOO_LONG));
    let created = fs::create_dir_all(&root).expect_err("the root can never be made");
    assert_eq!(created.raw_os_error(), Some(NAME_TOO_LONG));

    let fixture = FixtureProcess::start();
    let client = fixture.client().await;
    each_root_is_its_own_identity(&client, &root, &longest_root("ws-b")).await;
    // One byte more is no route identity, so 4,096 bytes is the one length that is an identity and no path.
    let longer = PathBuf::from(format!("{}0", root.display()));
    let refused = open(&client, &longer, "cli", "ws-long-session")
        .await
        .expect_err("the wire refuses 4,097 bytes");
    assert_eq!(refused.code(), "invalid_identity");
    drop(client);
    // The daemon looks for a project's config file under each root it binds, and a path too long to read is
    // to it a file that cannot be read, where a missing one is no file.
    let log = fixture.shutdown().stderr;
    assert!(log.contains("File name too long (os error 36)"), "{log}");
}

#[tokio::test]
async fn the_specifications_root_binds_as_a_directorys_project_once_the_directory_exists() {
    let fixture = FixtureProcess::start();
    let client = fixture.client().await;
    // `reserved` stands where `/eidnara-workspace` stands on a machine.
    let reserved = fs::canonicalize(fixture.root())
        .unwrap()
        .join("eidnara-workspace");
    let hex = workspace_hex("ws-a");
    let spelled = PathBuf::from(format!("{}/./{hex}", reserved.display()));
    let directory = reserved.join(&hex);

    // While nothing stands there the root keeps its spelling, `.` component and all.
    let first = "ws-a-first";
    let before = open(&client, &spelled, "cli", first)
        .await
        .expect("the unresolved root binds");
    wait_for_store(&client, before, first).await;
    write(&client, before, &spelled, first, "before").await;
    assert_eq!(
        served(&read(&client, before, &spelled, first).await),
        [("memory-before".to_owned(), scope_of(&spelled))]
    );

    // The directory appears, by one `mkdir -p` of whoever may write there.
    fs::create_dir_all(&directory).unwrap();

    // The binding made before it keeps the identity it took at its bind, the digest of the spelling.
    assert_eq!(
        served(&read(&client, before, &spelled, first).await),
        [("memory-before".to_owned(), scope_of(&spelled))]
    );

    // A binding made after it under the same spelling is the directory's project. It reads none of the
    // workspace's memory, and a route opened in that directory, as a plugin opens one, reads what it writes.
    let second = "ws-a-second";
    let after = open(&client, &spelled, "cli", second)
        .await
        .expect("the resolved root binds");
    assert_eq!(served(&read(&client, after, &spelled, second).await), []);
    write(&client, after, &spelled, second, "after").await;
    let taken = [("memory-after".to_owned(), scope_of(&directory))];
    assert_eq!(served(&read(&client, after, &spelled, second).await), taken);
    assert_ne!(scope_of(&directory), scope_of(&spelled));
    let plugin = "plugin-session";
    let inside = open(&client, &directory, "opencode", plugin)
        .await
        .expect("a route opens in the directory");
    assert_eq!(
        served(&read(&client, inside, &directory, plugin).await),
        taken
    );
    drop(client);
    fixture.shutdown();
}
