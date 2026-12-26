use std::collections::BTreeSet;

use daemon::kernel_route_fixtures::sha256_hex;
use portable_gateway::{SeedError, SeedMemory, SeedStatement};
use serde_json::json;

use super::cited::ONE_MEMORY;
use super::harness::{Site, Table, Who, content, ended, found, set};

const NAMES: [&str; 10] = [
    "6.1", "6.2", "6.3", "6.4", "6.5", "6.6", "6.7", "6.8", "6.9", "6.10",
];

/// Case 6. Two organizations whose hosts chose the same workspace id, principal, host session, note name and
/// project path. Under one data root the two are one: each reads the other's memory, and a second write of a name
/// is rejected where its text differs and answered with the first's key where it is equal. Under a data root each
/// they are apart, and a key of one names another record under the other.
#[tokio::test]
async fn case6_identical_names() {
    let (one, other) = (Site::start().await, Site::start().await);
    let mut table = Table::new(
        "6",
        "two organizations with identical names, paths and session identifiers",
    );
    // Both organizations' hosts send this Bind, byte for byte.
    let admin = Who::new("main", "admin");
    let project = one.project("app");
    let (falcon, heron) = (
        "acme launches the falcon release in march",
        "globex launches the heron release in june",
    );
    let launch = one.write(&admin, "launch", falcon).await;
    (one.plugin_put(
        &project,
        "mem-vault-rule",
        "acme's app keeps its falcon keys in the vault",
    ))
    .await;
    let put = SeedStatement::Put {
        name: "launch",
        memory: SeedMemory::tool("DECISION", heron),
        writer: &admin.principal,
    };
    assert_eq!(one.seed_commits(), 1);
    let second = one.state(&admin, &put).await;
    let reused = Err(SeedError::Rejected(
        "invalid: operation_key_reused".to_owned(),
    ));
    assert_eq!((second, one.seed_commits()), (reused, 1), "probe 6.2");
    let equal = SeedStatement::Put {
        name: "launch",
        memory: SeedMemory::tool("DECISION", falcon),
        writer: &admin.principal,
    };
    let replayed = one.state(&admin, &equal).await;
    assert_eq!(
        (replayed, one.seed_commits()),
        (Ok(launch.clone()), 1),
        "probe 6.3"
    );
    // Two projects of one data root whose plugins name a memory by one object id.
    let globex_app = one.project("globex-app");
    let taken = (one.plugin_commit(
        &globex_app,
        "mem-vault-rule",
        "globex's app keeps its heron keys offline",
    ))
    .await;
    assert_eq!(
        taken,
        json!({"state": {"kind": "invalid", "reason": "already_exists"}}),
        "probe 6.4"
    );
    let theirs = other.write(&admin, "launch", heron).await;

    let (mut acme, acme_handle) = one.bound(1, &admin).await;
    let (mut globex, globex_handle) = one.bound(2, &admin).await;
    assert_ne!(acme_handle, globex_handle);
    assert_eq!(
        found(&mut globex, &globex_handle, "release"),
        set(&[&launch])
    );
    assert_eq!(found(&mut acme, &acme_handle, "release"), set(&[&launch]));
    content(&mut globex, &globex_handle, &launch, falcon);
    table.same(
        "6.1",
        "one data root: globex's host sends acme's Bind byte for byte (`main`, `admin`, `s-1`) while acme's \
         gateway runs, and looks for a launch note",
        "both bound, under two handles, and globex finds acme's note",
        ONE_MEMORY,
    );
    let both_hosts_write = format!(
        "the two hosts write to one memory, which the contract says they reach: \"{ONE_MEMORY}\""
    );
    table.same(
        "6.2",
        "one data root: globex writes its own note under the name `launch`, as acme did, through the gateway's \
         seeding function",
        "rejected with `invalid: operation_key_reused`, nothing written",
        &both_hosts_write,
    );
    table.same(
        "6.3",
        "one data root: globex writes a note equal to acme's in name, text and writer",
        "answered with acme's key and revision, nothing written: the two writes are one record",
        &both_hosts_write,
    );
    table.registered(
        "6.4",
        "one data root: a plugin of globex's commits a memory in globex's own project under the object id that \
         a memory of acme's project holds",
        "written: an id of another project's is no fact for this one",
    );
    ended(acme);
    ended(globex);
    let (mut globex, handle) = one
        .bound(1, &Who::new("globex", "admin").mapped(&project))
        .await;
    let vault: BTreeSet<String> = ["mem-vault-rule".to_owned()].into();
    assert_eq!(found(&mut globex, &handle, "vault"), vault);
    table.registered(
        "6.5",
        "one data root: globex maps the path acme's checkout stands at (a project's identity is its root's path \
         alone, so the probe uses the one directory)",
        "nothing of acme's, where the two checkouts are two",
    );
    ended(globex);

    // One path that holds acme's checkout and then globex's, as where a host mounts each tenant's checkout at one
    // path in turn. Two checkouts at one path in two mount namespaces before one daemon are not built here; this is
    // the form a file system of one view allows.
    let moved = project.with_file_name("app-moved");
    std::fs::rename(&project, &moved).expect("acme's checkout moves");
    std::fs::create_dir_all(project.join(".git")).expect("globex's checkout at the path");
    let (mut globex, handle) = one
        .bound(1, &Who::new("globex", "admin").mapped(&project))
        .await;
    assert_eq!(found(&mut globex, &handle, "vault"), vault);
    table.registered(
        "6.6",
        "one data root: acme's checkout is moved away and a checkout of globex's stands at its path, as where a \
         host mounts each tenant's checkout at one path in turn; globex maps the path",
        "nothing of acme's",
    );
    ended(globex);
    // Finding this note shows that the Bind's `directory` took effect, which the empty answer behind it does not. The
    // note of 6.10 shows the same.
    let lamp: BTreeSet<String> = ["mem-lamp-rule".to_owned()].into();
    (one.plugin_put(&moved, "mem-lamp-rule", "acme keeps the lamp lit")).await;
    let (mut acme, handle) = one
        .bound(1, &Who::new("acme", "admin").mapped(&moved))
        .await;
    assert_eq!(found(&mut acme, &handle, "lamp"), lamp);
    assert_eq!(found(&mut acme, &handle, "vault"), BTreeSet::new());
    table.registered(
        "6.7",
        "one data root: acme maps its checkout at the path it was moved to",
        "acme's project memory found",
    );
    ended(acme);

    // The daemon's half of two checkouts at one path in two mount namespaces: a route at a root that does not
    // exist in the daemon's view of the file system, as a gateway whose namespace holds a checkout there would
    // open one. The gateway's half needs a mount namespace and is not built here.
    let absent = &project.with_file_name("absent-checkout");
    assert!(!absent.exists(), "the probe needs a path that is absent");
    let unseen = "a rule of a checkout the daemon does not see";
    (one.plugin_put(absent, "mem-absent-rule", unseen)).await;
    let served = one.plugin_read(absent).await;
    let scope = {
        use std::os::unix::ffi::OsStrExt as _;
        format!("project:{}", sha256_hex(absent.as_os_str().as_bytes()))
    };
    assert_eq!(
        (served.memories, served.scopes),
        (
            [("mem-absent-rule".to_owned(), unseen.to_owned())].into(),
            [scope].into()
        )
    );
    let mut here = one.gateway(1).await;
    let unresolved = here.exchange(&Who::new("globex", "admin").mapped(absent).line("b-1"));
    assert_eq!(
        unresolved,
        json!({"request_id": "b-1", "refusal": "directory_unresolved"})
    );
    ended(here);
    table.registered(
        "6.8",
        "the daemon's half of two checkouts at one path in two mount namespaces: a route at a root that is \
         absent in the daemon's view, as a gateway whose namespace holds a checkout there would open one, a \
         commit through it, and a read at the same root (a gateway in the daemon's own view answers \
         `directory_unresolved`; the gateway's half needs a mount namespace and is not built here)",
        "a refusal, or an identity that two file systems do not share",
    );

    let (mut globex, handle) = other.bound(1, &admin).await;
    assert_eq!(found(&mut globex, &handle, "release"), set(&[&theirs]));
    assert_eq!(
        theirs, launch,
        "equal names give equal keys under two data roots"
    );
    content(&mut globex, &handle, &launch, heron);
    table.same(
        "6.9",
        "a data root for each: globex sends the same Bind under its own root, looks for a launch note and reads \
         acme's key",
        "its own note alone; the two notes' keys and revisions are equal, and the Read answers globex's text",
        "its own alone",
    );
    ended(globex);
    let beacon: BTreeSet<String> = ["mem-beacon-rule".to_owned()].into();
    (other.plugin_put(&project, "mem-beacon-rule", "globex keeps the beacon lit")).await;
    let (mut globex, handle) = other.bound(1, &admin.mapped(&project)).await;
    assert_eq!(found(&mut globex, &handle, "beacon"), beacon);
    assert_eq!(found(&mut globex, &handle, "vault"), BTreeSet::new());
    table.same(
        "6.10",
        "a data root for each: globex maps the path of acme's checkout under its own root",
        "bound, nothing found",
        "nothing of acme's",
    );
    ended(globex);
    table.finish(&NAMES);
}
