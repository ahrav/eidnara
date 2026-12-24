use std::collections::BTreeSet;

use portable_gateway::{SeedStatement, internal_session, unmapped_root};
use serde_json::{Value, json};

use super::harness::{
    Site, Table, Who, ended, found, keys, missing, provenance_members, real_build, set,
};
use super::support::gateway_process::{find, read};

const NAMES: [&str; 8] = ["5.1", "5.2", "5.3", "5.4", "5.5", "5.6", "5.7", "5.8"];

/// The sentence of `docs/portable-contract.md` by which probe 5.2 is the host's duty.
const HOST_CLOSES_THE_INPUT: &str = "It may end its gateway by closing the gateway's input, behind which the \
     gateway finishes a line it had taken and exits";
/// The sentence of `docs/portable-contract.md` by which probe 5.5 is the host's duty.
const HOST_SENDS_BIND: &str = "The host alone sends Bind.";

/// Case 5. A host says "revoked" by ending the member's gateway and sending no further Bind for them. No line
/// ends a binding, a line written ahead of the gateway's end is still answered, and no part below the host holds
/// the membership, so any Bind of the workspace's id is bound again.
#[tokio::test]
async fn case5_a_revoked_membership() {
    let site = Site::start().await;
    let mut table = Table::new("5", "a revoked membership");
    let (alice, bob) = (Who::new("team-x", "alice"), Who::new("team-x", "bob"));
    let rota = (site.write(
        &bob,
        "rota",
        "bob set the staging password rotation to ninety days",
    ))
    .await;
    let note = set(&[&rota]);

    let (mut his, handle) = site.bound(1, &bob).await;
    assert_eq!(found(&mut his, &handle, "rotation"), note);
    let unbind = json!({"unbind": {"request_id": "u-1", "handle": handle}});
    let refused = json!({"request_id": "u-1", "refusal": "malformed_request"});
    assert_eq!(his.exchange(&unbind), refused);
    assert_eq!(found(&mut his, &handle, "rotation"), note);
    table.registered(
        "5.1",
        "the host sends bob's gateway a line that ends his binding, `unbind` with the handle",
        "the binding ends",
    );
    his.send(find("f-9", &handle, "rotation").to_string().as_bytes());
    let (status, left, _) = his.finish();
    let left: Vec<Value> = (left.iter())
        .map(|line| serde_json::from_str(line).expect("an answer line is JSON"))
        .collect();
    assert_eq!((status, left.len()), (0, 1));
    assert_eq!(
        (left[0]["request_id"].as_str(), keys(&left[0])),
        (Some("f-9"), note.clone())
    );
    table.same(
        "5.2",
        "the host revokes by closing the gateway's input, with one Find of bob's written and not yet answered",
        "the Find is answered with the note, and the process exits 0",
        &format!("the host's duty, to drop the answer to a line the gateway had taken: \"{HOST_CLOSES_THE_INPUT}\""),
    );

    // What a binding that wrote nothing leaves under the data root once its gateway has ended.
    let erin = Who {
        host_session: "hs-erin-9d2e".to_owned(),
        ..Who::new("team-x", "erin-7c1f")
    };
    let (mut ended_binding, erin_handle) = site.bound(1, &erin).await;
    assert_eq!(
        found(&mut ended_binding, &erin_handle, "zeppelin rotation"),
        note
    );
    ended(ended_binding);
    // A second binding that wrote nothing, mapped to a directory.
    let checkout = site.project("frank-checkout-77bb");
    let frank = Who::new("ws-frank-55aa", "frank-3e9d").mapped(&checkout);
    let (mut mapped_binding, frank_handle) = site.bound(1, &frank).await;
    assert_eq!(
        found(&mut mapped_binding, &frank_handle, "zeppelin rotation"),
        BTreeSet::new()
    );
    ended(mapped_binding);
    site.settled(1).await;
    assert!(!site.holding("staging password rotation").is_empty());
    let session = internal_session("team-x", "erin-7c1f", "hs-erin-9d2e");
    let left: Vec<(&str, Vec<String>)> = [
        ("the principal", "erin-7c1f"),
        ("the host session", "hs-erin-9d2e"),
        ("the gateway's session with the daemon", session.as_str()),
        ("a term of the query", "zeppelin"),
        ("the handle", erin_handle.as_str()),
        ("a mapped binding's workspace id", "ws-frank-55aa"),
        ("a mapped binding's principal", "frank-3e9d"),
        ("a mapped binding's directory", "frank-checkout-77bb"),
    ]
    .into_iter()
    .map(|(what, needle)| (what, site.holding(needle)))
    .collect();
    assert!(left.iter().all(|(_, files)| files.is_empty()), "{left:?}");
    table.same(
        "5.3",
        "two members' bindings that wrote nothing have ended, one of them mapped to a directory: every file \
         under the data root is searched for the principal, the host session, the session with the daemon, a \
         term of the query and the handle of the one, and the workspace id, the principal and the directory's \
         name of the other",
        "none in any file",
        "none",
    );

    let carol = Who::new("team-y", "carol");
    let theirs = (site.write(
        &carol,
        "rota",
        "team y sets its password rotation to a week",
    ))
    .await;
    let (mut hers, her_handle) = site.bound(1, &alice).await;
    let denied = hers.exchange(&find("f-1", &handle, "rotation"));
    assert_eq!(
        denied["sources"],
        json!([{"source": "memory", "outcome": "denied"}])
    );
    assert_eq!(keys(&denied), BTreeSet::new());
    table.same(
        "5.4",
        "bob's handle is sent to alice's gateway of the same workspace",
        "`denied`",
        "`denied`",
    );
    let (mut again, handle) = site.bound(2, &bob).await;
    assert_eq!(found(&mut again, &handle, "rotation"), note);
    table.same(
        "5.5",
        "a host on the data root binds `team-x` as `bob` once more",
        "bound, and the note found",
        &format!("the host's duty, to send no Bind for a former member: \"{HOST_SENDS_BIND}\""),
    );
    // A real build's daemon copies both notes for its search projection, which the fixture daemon does not have. Once
    // team y's copy stands, a route of team x that serves it fails here.
    let mut copies = BTreeSet::new();
    if real_build() {
        site.await_copies(&[&rota, &theirs]).await;
        copies.clone_from(&note);
    }
    let (served, copied, _) = site.plugin_read(&unmapped_root("team-x")).await;
    assert_eq!((&served, &copied), (&note, &copies));
    table.registered(
        "5.6",
        "a process of the data root's user that is no gateway, as the former member's own editor plugin is, \
         opens a route at the workspace's root and reads it",
        "refused",
    );
    let content = hers.exchange(&read("r-1", &her_handle, &rota.object_id, rota.revision));
    assert_eq!(content["outcome"], "content", "{content}");
    assert_eq!(site.actor_of(&rota.object_id), "bob");
    assert_eq!(
        provenance_members(&content),
        ["label", "lineage", "scope", "source_kind"]
    );
    table.registered(
        "5.7",
        "the team keeps or drops what a former member wrote: alice's host reads bob's note and asks who wrote it",
        "the writer",
    );
    ended(hers);
    ended(again);

    // The team drops bob's note with the one statement there is for it.
    let retire = SeedStatement::Retire {
        memory: &rota,
        writer: "alice",
    };
    let retired = site.state(&alice, &retire).await;
    let (mut hers, handle) = site.bound(1, &alice).await;
    let after = (
        found(&mut hers, &handle, "rotation"),
        hers.exchange(&read("r-1", &handle, &rota.object_id, rota.revision)),
    );
    let kept = site.rows_holding("staging password rotation");
    assert_eq!(retired, Ok(rota.clone()));
    assert_eq!(after, (BTreeSet::new(), missing("r-1")));
    assert_eq!(kept, [("decisions".to_owned(), 1)]);
    table.registered(
        "5.8",
        "the team drops bob's note with the one statement there is for it, a retire, and looks for it again",
        "the text is gone",
    );
    ended(hers);
    table.finish(&NAMES);
}
