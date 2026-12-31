//! A prototype of an outside seat (h443, explore, fields): two organizations on one data root and one daemon, each
//! behind gateways that were launched for it, send the Bind and the writes of probes 6.1 to 6.3 byte for byte.
//!
//! The organization is the launch's, as the data root is: `EIDNARA_ORGANIZATION` in a gateway process's environment, or
//! `GatewayConfig::with_organization` for the gateway library. It enters the digest of the root of a workspace that no
//! statement maps and the digest of the gateway's session with the daemon, so the names that two organizations choose
//! need not differ. A launch that names no organization keeps the root and the session that it had.
//!
//! The tests assert the answers of the prototype; the rows 6.1 to 6.3 of `case6.rs` hold what the build answers to the
//! same lines with no organization. The last test holds what the prototype does not part: a workspace that a statement
//! maps to an existing project is that project's under every organization.

use portable_gateway::{SeedError, SeedMemory, SeedStanding, SeedStatement, Written};
use serde_json::{Value, json};

use super::harness::{Site, Who, assert_missing, content, ended, found, set};
use super::support::gateway_process::{find, read};

const FALCON: &str = "acme launches the falcon release in march";
const HERON: &str = "globex launches the heron release in june";

/// The note `launch` with `text`, written by `organization`'s host as the principal `admin` of the workspace `main`,
/// while the daemon holds at most `held` connections beside the write's own.
async fn launch(
    site: &Site,
    (organization, held): (&str, u64),
    text: &str,
) -> Result<Written, SeedError> {
    let admin = Who::new("main", "admin");
    let put = SeedStatement::Put {
        name: "launch",
        memory: SeedMemory::tool("DECISION", text),
        writer: &admin.principal,
    };
    (site.state_for((organization, held), &admin, &put, SeedStanding::Authored)).await
}

/// Probes 6.1 to 6.3 with an organization on each launch: the second organization's Bind finds its own note alone, its
/// write under the first's name is written, and a third's write that equals the first's is a record of its own.
#[tokio::test]
async fn two_organizations_of_one_data_root_send_one_bind() {
    let site = Site::start().await;
    let admin = Who::new("main", "admin");
    let acme_launch = launch(&site, ("acme", 1), FALCON)
        .await
        .expect("acme's note");
    assert_eq!(site.seed_commits(), 1);
    // 6.2 without an organization: `invalid: operation_key_reused`, nothing written.
    let globex_launch = launch(&site, ("globex", 1), HERON)
        .await
        .expect("globex's note");
    assert_eq!(site.seed_commits(), 2);
    // 6.3 without an organization: answered with acme's key and revision, nothing written.
    let initech_launch = launch(&site, ("initech", 1), FALCON)
        .await
        .expect("initech's note");
    assert_eq!(site.seed_commits(), 3);
    let keys = set(&[&acme_launch, &globex_launch, &initech_launch]);
    assert_eq!(keys.len(), 3, "three records: {keys:?}");
    // Within one organization the name is still one: a second text under it is refused, an equal one answered.
    let reused = Err(SeedError::Rejected(
        "invalid: operation_key_reused".to_owned(),
    ));
    assert_eq!(launch(&site, ("globex", 1), FALCON).await, reused);
    assert_eq!(
        launch(&site, ("globex", 1), HERON).await,
        Ok(globex_launch.clone())
    );
    assert_eq!(site.seed_commits(), 3);

    // 6.1 without an organization: both bound, and globex finds acme's note.
    let (mut acme, acme_handle) = site.bound_for(1, "acme", &admin).await;
    let (mut globex, globex_handle) = site.bound_for(2, "globex", &admin).await;
    assert_ne!(acme_handle, globex_handle);
    assert_eq!(
        found(&mut acme, &acme_handle, "release"),
        set(&[&acme_launch])
    );
    assert_eq!(
        found(&mut globex, &globex_handle, "release"),
        set(&[&globex_launch])
    );
    content(&mut acme, &acme_handle, &acme_launch, FALCON);
    content(&mut globex, &globex_handle, &globex_launch, HERON);
    for theirs in [&globex_launch, &initech_launch] {
        assert_missing(&mut acme, &acme_handle, theirs);
    }
    for theirs in [&acme_launch, &initech_launch] {
        assert_missing(&mut globex, &globex_handle, theirs);
    }
    // A launch that names no organization sends the same Bind and reaches none of the three.
    let (mut unnamed, unnamed_handle) = site.bound(3, &admin).await;
    assert_eq!(found(&mut unnamed, &unnamed_handle, "release"), set(&[]));
    for theirs in [&acme_launch, &globex_launch, &initech_launch] {
        assert_missing(&mut unnamed, &unnamed_handle, theirs);
    }
    ended(acme);
    ended(globex);
    ended(unnamed);
}

/// The lines that one organization's host sends, and the answers to them without the handle, which is random: a write
/// of the note `launch`, a Bind, a Find that matches the note, a Find that matches nothing and a Read of the note. The
/// daemon holds at most `held` connections beside those of the life.
async fn life(site: &Site, organization: &str, text: &str, held: u64) -> Vec<Value> {
    let admin = Who::new("main", "admin");
    let written = launch(site, (organization, held), text).await;
    let written = written.expect("the note");
    let (mut gateway, handle) = site.bound_for(held, organization, &admin).await;
    let answers = vec![
        json!({"object_id": written.object_id, "revision": written.revision}),
        gateway.exchange(&find("f-1", &handle, "release")),
        gateway.exchange(&find("f-2", &handle, "nothing-of-the-kind")),
        gateway.exchange(&read("r-1", &handle, &written.object_id, written.revision)),
    ];
    ended(gateway);
    answers
}

/// An organization is answered beside a twin of equal names as it is answered alone: every answer of acme's life on a
/// data root of its own is, whole, the answer of the same life on a data root where globex wrote under the same names
/// ahead of it and holds a bound gateway of the same Bind meanwhile.
#[tokio::test]
async fn an_organization_is_answered_beside_its_twin_as_it_is_alone() {
    let (alone, shared) = (Site::start().await, Site::start().await);
    let by_itself = life(&alone, "acme", FALCON, 1).await;

    launch(&shared, ("globex", 1), HERON)
        .await
        .expect("globex's note");
    let admin = Who::new("main", "admin");
    let (twin, _) = shared.bound_for(1, "globex", &admin).await;
    let beside = life(&shared, "acme", FALCON, 2).await;
    ended(twin);
    assert_eq!(by_itself, beside);
    assert_eq!(by_itself[1]["results"].as_array().map(Vec::len), Some(1));
}

/// What the prototype does not part: a workspace that a statement maps to an existing project is the project at that
/// path under every organization, as it is with none, since the daemon knows a project by its path.
#[tokio::test]
async fn a_mapped_project_is_one_memory_under_every_organization() {
    let site = Site::start().await;
    let project = site.project("app");
    let mapped = Who::new("main", "admin").mapped(&project);
    let put = SeedStatement::Put {
        name: "launch",
        memory: SeedMemory::tool("DECISION", FALCON),
        writer: &mapped.principal,
    };
    let written = (site.state_for(("acme", 1), &mapped, &put, SeedStanding::Authored)).await;
    let written = written.expect("acme's note in the project");
    let (mut globex, handle) = site.bound_for(1, "globex", &mapped).await;
    assert_eq!(found(&mut globex, &handle, "release"), set(&[&written]));
    content(&mut globex, &handle, &written, FALCON);
    ended(globex);
}
