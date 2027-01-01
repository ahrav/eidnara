use std::collections::BTreeSet;

use portable_gateway::{SeedError, SeedMemory, SeedStanding, SeedStatement, Written};
use serde_json::json;

use super::cited::{DIRECTORY_IDENTIFIES_NOTHING, HOST_SETS_THE_DIRECTORY, ONE_ORGANIZATION};
use super::harness::{Site, Table, Who, assert_missing, attributions, content, ended, found, set};

/// The root of the unmapped workspace `acme/alice`: `printf 'eidnara.portable.workspace.v1\0acme/alice' | sha256sum`.
const ALICE_ROOT: &str =
    "/proc/eidnara-workspace/./9da950cbe0722e01956d27e11fb8e1313dda17a7df187bcf0f7da6bf52ffa44f";

const FRENCH: &str = "alice wants her harbor summaries in french";

const NAMES: [&str; 9] = [
    "4.1", "4.2", "4.3", "4.4", "4.5", "4.6", "4.7", "4.8", "4.9",
];

/// Case 4. A host says "a shared project" with Bind's statement: two workspaces that map one directory reach one
/// project's memory. The statement shares all of it but a note one member wrote for herself, which no other member is
/// served; a Bind that names the directory needs no membership, and a data root of an organization's own does not
/// reach it. A project that a host names itself, by one workspace id, is one from every directory.
#[tokio::test]
async fn case4_a_shared_project() {
    let (one, other) = (Site::start().await, Site::start().await);
    let mut table = Table::new("4", "a shared project");
    let project = one.project("harbor-app");
    let rule: BTreeSet<String> = ["mem-release-rule".to_owned()].into();
    let release = "the harbor app deploys from the release branch only";
    one.plugin_put(&project, "mem-release-rule", release).await;
    let (alice, bob) = (
        Who::new("acme/alice", "alice"),
        Who::new("globex/bob", "bob"),
    );
    let carol = Who::new("initech/carol", "carol");
    let checklist = (one.write(&alice, "checklist", "alice keeps her own harbor checklist")).await;
    let in_project = alice.mapped(&project);
    let french = (one.write_own(&in_project, "preference", FRENCH)).await;
    let stated = "the harbor app ships no build on a friday";
    let by_alice = one.write(&in_project, "friday", stated).await;
    let by_bob = one.write(&bob.mapped(&project), "friday", stated).await;
    assert_ne!(by_alice.object_id, by_bob.object_id, "probe 4.3");
    let second_checkout = one.project("harbor-app-second-checkout");

    let (mut hers, handle) = one.bound(1, &in_project).await;
    assert_eq!(found(&mut hers, &handle, "release"), rule);
    let (mut his, his_handle) = one.bound(2, &bob.mapped(&project)).await;
    assert_eq!(found(&mut his, &his_handle, "release"), rule);
    table.same(
        "4.1",
        "alice maps `acme/alice` and bob, of another organization, maps `globex/bob` to one directory, and each \
         looks for the rule a plugin wrote at the project's root",
        "found by both",
        "found by both",
    );
    assert_eq!(found(&mut hers, &handle, "french"), set(&[&french]));
    assert_eq!(found(&mut his, &his_handle, "french"), BTreeSet::new());
    assert_missing(&mut his, &his_handle, &french);
    table.same(
        "4.2",
        "bob looks for the preference alice stated for herself in a session of the project, and reads it by its key",
        "found by alice; not found by bob, and `missing`",
        "not found",
    );
    let written_by = |author: &str| json!({"scope": "workspace", "author": author});
    assert_eq!(
        attributions(&mut his, &his_handle, "friday"),
        [
            (by_alice.object_id, written_by("alice")),
            (by_bob.object_id, written_by("bob"))
        ]
        .into()
    );
    table.same(
        "4.3",
        "alice and bob each write one rule, equal in name and text, into the project, through the seeding \
         function, the one write the gateway has",
        "two records, and a Find answers each with its own author",
        "two records, each with its own author",
    );
    assert_eq!(found(&mut his, &his_handle, "checklist"), BTreeSet::new());
    assert_eq!(found(&mut hers, &handle, "checklist"), BTreeSet::new());
    let (mut own, own_handle) = one.bound(3, &alice).await;
    assert_eq!(
        found(&mut own, &own_handle, "checklist"),
        set(&[&checklist])
    );
    table.same(
        "4.4",
        "bob and alice, through their mapped bindings, look for the note in alice's own workspace `acme/alice`, \
         then alice starts a second gateway with no statement",
        "not found by either, then found by alice: her own and the project's memory take two gateways",
        "found by alice alone",
    );
    ended(own);
    let (mut hers3, handle3) = one.bound(3, &carol.mapped(&project)).await;
    assert_eq!(found(&mut hers3, &handle3, "release"), rule);
    let written = Written {
        object_id: "mem-release-rule".to_owned(),
        revision: 1,
    };
    content(&mut hers3, &handle3, &written, release);
    table.same(
        "4.5",
        "carol, a member of nothing, maps `initech/carol` to the directory",
        "bound, and the rule found and read",
        &format!("the host's duty in this case, to map the directory for a member alone, since the contract leaves the mapping to it: \"{HOST_SETS_THE_DIRECTORY}\""),
    );
    for process in [hers, his, hers3] {
        ended(process);
    }
    let named = |principal| Who::new("harbor", principal);
    let mooring = "the harbor app moors its workers at dusk";
    let mooring = (one.write(&named("alice").placed(&project), "mooring", mooring)).await;
    let (mut his, handle) = one.bound(1, &named("bob").placed(&second_checkout)).await;
    assert_eq!(found(&mut his, &handle, "moors"), set(&[&mooring]));
    table.same(
        "4.6",
        "alice and bob name the project by one workspace id, `harbor`, with no statement: alice writes a rule from the \
         project's directory, and bob looks for it from a second directory with a `.git` entry, at the place a checkout \
         of his own of the same repository would have",
        "the rule found",
        &format!("the rule found, since the workspace id alone names the memory: \"{DIRECTORY_IDENTIFIES_NOTHING}\""),
    );
    ended(his);

    let (mut his, handle) = other.bound(1, &bob.mapped(&project)).await;
    (other.finds_nothing("4.7", &mut his, &handle, "release", &project)).await;
    table.same(
        "4.7",
        "a data root for each organization: bob maps the same directory under globex's root, and looks for the first \
         root's rule",
        "bound, nothing found",
        &format!("nothing of the first root's, since the contract says that a data root is one organization's: \"{ONE_ORGANIZATION}\""),
    );
    ended(his);

    // A data root for what is shared, beside one for each organization.
    let commons = Site::start().await;
    let common = commons.project("commons-app");
    let tagged: BTreeSet<String> = ["mem-tag-rule".to_owned()].into();
    (commons.plugin_put(
        &common,
        "mem-tag-rule",
        "the commons app tags every release",
    ))
    .await;
    let (mut hers, handle) = commons.bound(1, &alice.mapped(&common)).await;
    let (mut his, his_handle) = commons.bound(2, &bob.mapped(&common)).await;
    assert_eq!(found(&mut hers, &handle, "tags"), tagged);
    assert_eq!(found(&mut his, &his_handle, "tags"), tagged);
    let (mut own, own_handle) = commons.bound(3, &alice).await;
    (commons.finds_nothing(
        "4.8",
        &mut own,
        &own_handle,
        "checklist",
        ALICE_ROOT.as_ref(),
    ))
    .await;
    ended(own);
    table.same(
        "4.8",
        "a data root for each organization and a third for the project: alice and bob each start a gateway \
         under the third root and map the project's directory there, and alice looks there for her own note of \
         the first root",
        "found by both, and alice's own note not found: a third daemon, and a second gateway for each member",
        "found by both",
    );
    ended(hers);
    ended(his);

    // One member rewrites what another wrote in the project.
    let german = "alice wants her harbor summaries in german";
    let rewrite = SeedStatement::Correct {
        predecessor: &french,
        memory: SeedMemory::tool("DECISION", german),
        writer: "bob",
    };
    let rewritten = one
        .state(&bob.mapped(&project), &rewrite, SeedStanding::Authored)
        .await;
    let not_found = SeedError::Rejected("invalid: not_found".to_owned());
    assert_eq!(rewritten, Err(not_found));
    let (mut hers, handle) = one.bound(1, &in_project).await;
    content(&mut hers, &handle, &french, FRENCH);
    table.same(
        "4.9",
        "bob corrects the preference alice stated for herself, through the seeding function, and alice reads \
         it",
        "rejected with `invalid: not_found`, and alice reads her text at revision 1",
        "refused, or the writer named",
    );
    ended(hers);
    super::deployed::listed_members(&one, &mut table).await;
    table.finish(&NAMES);
}
