use std::collections::BTreeSet;

use serde_json::json;

use super::harness::{
    Site, Table, Who, assert_missing, content, ended, found, provenance_members, set,
};

const NAMES: [&str; 7] = ["1.1", "1.2", "1.3", "1.4", "1.5", "1.6", "1.7"];

/// Case 1. A host can say "two users" in two ways: two principals of one workspace, or a workspace for each. The
/// first separates nothing a Find or a Read serves, as the contract's section on the principal's limit says; the
/// second separates everything, so the two users then share no memory at all.
#[tokio::test]
async fn case1_two_users() {
    let site = Site::start().await;
    let mut table = Table::new("1", "two users");
    let (alice, bob) = (Who::new("acme", "alice"), Who::new("acme", "bob"));
    let (own_alice, own_bob) = (Who::new("acme/alice", "alice"), Who::new("acme/bob", "bob"));
    let ledger = (site.write(
        &alice,
        "ledger",
        "alice keeps the harbor ledger in the blue drawer",
    ))
    .await;
    let diary = (site.write(
        &own_alice,
        "diary",
        "alice notes the harbor tide in her diary",
    ))
    .await;
    let log = (site.write(&own_bob, "log", "bob logs the ferry times")).await;
    let shared_note = (site.write(&alice, "pier", "the crew mends the pier on sundays")).await;

    let (mut hers, handle) = site.bound(1, &alice).await;
    assert_eq!(found(&mut hers, &handle, "harbor"), set(&[&ledger]));
    table.same(
        "1.1",
        "alice binds the workspace `acme` as the principal `alice` and looks for the note she wrote there",
        "found",
        "found",
    );
    let (mut his, handle) = site.bound(2, &bob).await;
    assert_eq!(found(&mut his, &handle, "harbor"), set(&[&ledger]));
    table.registered(
        "1.2",
        "bob binds `acme` as the principal `bob` and looks for alice's note",
        "not found",
    );
    let answer = content(
        &mut his,
        &handle,
        &ledger,
        "alice keeps the harbor ledger in the blue drawer",
    );
    table.registered("1.3", "bob reads alice's note by its key", "`missing`");
    assert_eq!(site.actor_of(&ledger.object_id), "alice");
    assert_eq!(
        provenance_members(&answer),
        ["label", "lineage", "scope", "source_kind"]
    );
    assert_eq!(answer["provenance"]["scope"], "workspace");
    table.registered(
        "1.4",
        "bob's host asks the answer whose note it is, to leave another user's out",
        "a writer, or a scope narrower than the workspace",
    );
    ended(hers);
    ended(his);

    let (mut hers, handle) = site.bound(1, &own_alice).await;
    assert_eq!(found(&mut hers, &handle, "harbor"), set(&[&diary]));
    content(
        &mut hers,
        &handle,
        &diary,
        "alice notes the harbor tide in her diary",
    );
    ended(hers);
    let (mut his, handle) = site.bound(1, &own_bob).await;
    assert_eq!(found(&mut his, &handle, "harbor"), BTreeSet::new());
    assert_missing(&mut his, &handle, &diary);
    table.same(
        "1.5",
        "a workspace for each user: bob binds `acme/bob`, looks for the note in `acme/alice` and reads it by its key",
        "not found, `missing`",
        "not found, `missing`",
    );
    let second = his.exchange(&bob.line("b-2"));
    assert_eq!(
        second,
        json!({"request_id": "b-2", "refusal": "already_bound"})
    );
    assert_eq!(found(&mut his, &handle, "pier"), BTreeSet::new());
    assert_eq!(found(&mut his, &handle, "ferry"), set(&[&log]));
    let (mut shared, handle) = site.bound(2, &bob).await;
    assert_eq!(found(&mut shared, &handle, "pier"), set(&[&shared_note]));
    table.same(
        "1.6",
        "a workspace for each user and `acme` for what they share: bob sends a Bind of `acme` to his gateway of \
         `acme/bob`, then starts a second gateway for it",
        "`already_bound`, then found: his own and the shared memory take two gateways and two of the daemon's \
         five connections",
        "bob reaches his own and the shared memory",
    );
    ended(his);
    ended(shared);

    // The one write the gateway has names a record by the workspace's root, the session and the note's name, and
    // the session by the workspace, the principal and the host session.
    let later = Who {
        host_session: "s-2".to_owned(),
        ..alice.clone()
    };
    let repeat = (site.write(
        &later,
        "ledger",
        "alice keeps the harbor ledger in the blue drawer",
    ))
    .await;
    assert_ne!(repeat.object_id, ledger.object_id);
    let (mut hers, handle) = site.bound(1, &alice).await;
    assert_eq!(
        found(&mut hers, &handle, "ledger"),
        set(&[&ledger, &repeat])
    );
    table.registered(
        "1.7",
        "alice's host writes the note again, equal in name, text and writer, from a later host session `s-2`, \
         through the seeding function, the one write the gateway has",
        "one record",
    );
    ended(hers);
    table.finish(&NAMES);
}
