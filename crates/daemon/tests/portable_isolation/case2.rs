use serde_json::json;

use super::harness::{Site, Table, Who, assert_missing, content, ended, found, set};

const NAMES: [&str; 5] = ["2.1", "2.2", "2.3", "2.4", "2.5"];

/// Case 2. A host says "a team" as a workspace, and a member of two teams holds two gateways. Each gateway takes one
/// of the connections the daemon admits for all of its clients, so where the gateways of some members and one plugin
/// hold them all, the next member's Bind is refused.
#[tokio::test]
async fn case2_two_overlapping_teams() {
    let site = Site::start().await;
    let mut table = Table::new("2", "two overlapping teams");
    let member = |team: &str, principal: &str| Who::new(team, principal);
    let x_note = (site.write(
        &member("team-x", "alice"),
        "plan",
        "team x ships the lantern build on fridays",
    ))
    .await;
    let y_note = (site.write(
        &member("team-y", "carol"),
        "plan",
        "team y ships the lantern build on mondays",
    ))
    .await;

    let (mut alice, handle) = site.bound(1, &member("team-x", "alice")).await;
    assert_eq!(found(&mut alice, &handle, "lantern"), set(&[&x_note]));
    assert_missing(&mut alice, &handle, &y_note);
    table.same(
        "2.1",
        "alice, of team x alone, binds `team-x`, looks for both teams' notes and reads team y's by its key",
        "team x's alone, `missing`",
        "team x's alone, `missing`",
    );
    let (mut carol, handle) = site.bound(2, &member("team-y", "carol")).await;
    assert_eq!(found(&mut carol, &handle, "lantern"), set(&[&y_note]));
    content(
        &mut carol,
        &handle,
        &y_note,
        "team y ships the lantern build on mondays",
    );
    table.same(
        "2.2",
        "carol, of team y alone, binds `team-y` and looks for both teams' notes",
        "team y's alone",
        "team y's alone",
    );

    let (mut bob_x, x_handle) = site.bound(3, &member("team-x", "bob")).await;
    let second = bob_x.exchange(&member("team-y", "bob").line("b-2"));
    assert_eq!(
        second,
        json!({"request_id": "b-2", "refusal": "already_bound"})
    );
    let (mut bob_y, y_handle) = site.bound(4, &member("team-y", "bob")).await;
    assert_eq!(found(&mut bob_x, &x_handle, "lantern"), set(&[&x_note]));
    assert_eq!(found(&mut bob_y, &y_handle, "lantern"), set(&[&y_note]));
    table.same(
        "2.3",
        "bob, of both teams, sends a Bind of `team-y` to his gateway of `team-x`, then starts a second gateway \
         and sends the Find to both",
        "`already_bound`, then team x's note from one gateway and team y's from the other",
        "both teams' notes",
    );

    // The test's client, as a plugin's would, the four gateways and further ones of carol's hold each connection that
    // the daemon admits.
    let admitted = host_runtime::HostLimits::default().max_connections as u64;
    let mut further = Vec::new();
    for held in 5..admitted {
        let (process, _) = site.bound(held, &member("team-y", "carol")).await;
        further.push(process);
    }
    let mut dave = site.gateway(admitted).await;
    let refused = dave.exchange(&member("team-x", "dave").line("b-1"));
    assert_eq!(
        refused,
        json!({"request_id": "b-1", "refusal": "daemon_busy"})
    );
    table.registered(
        "2.4",
        "dave, of team x, binds while the gateways of alice, carol and bob and one plugin hold each of the daemon's \
         connections",
        "bound: another member's bindings take nothing from dave",
    );
    further.extend([alice, carol, bob_x, bob_y, dave]);
    for process in further {
        ended(process);
    }

    // Two teams that work in two directories of one checkout.
    let checkout = site.project("mono");
    let (x_dir, y_dir) = (checkout.join("team-x"), checkout.join("team-y"));
    std::fs::create_dir(&x_dir).expect("team x's directory");
    std::fs::create_dir(&y_dir).expect("team y's directory");
    let signing = (site.write(
        &member("team-x", "alice").mapped(&x_dir),
        "signing",
        "team x rotates the signing key each month",
    ))
    .await;
    let (mut carol, handle) = site
        .bound(1, &member("team-y", "carol").mapped(&y_dir))
        .await;
    assert_eq!(found(&mut carol, &handle, "signing"), set(&[&signing]));
    table.registered(
        "2.5",
        "two teams in two directories of one checkout: carol maps `mono/team-y` and looks for the note alice \
         wrote through a Bind that maps `mono/team-x`",
        "not found",
    );
    ended(carol);
    table.finish(&NAMES);
}
