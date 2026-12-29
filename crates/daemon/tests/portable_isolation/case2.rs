use portable_contract::BindRequest;
use portable_gateway::Written;
use serde_json::json;

use super::cited::DIRECTORY_IDENTIFIES_NOTHING;
use super::harness::{
    Site, Table, Who, assert_missing, content, ended, found, found_over, keys, reached, set,
};
use super::support::gateway_process::{find, handle_of, read};

/// The root of the unmapped workspace `team-y`: `printf 'eidnara.portable.workspace.v1\0team-y' | sha256sum`.
const TEAM_Y_ROOT: &str =
    "/proc/eidnara-workspace/./7f9fdb0c5d41ebae6e3aa2fa4475f56500c8023fb1d908863937f147adf8a88d";

const NAMES: [&str; 7] = ["2.1", "2.2", "2.3", "2.4", "2.5", "2.6", "2.7"];

/// Case 2. A host says "a team" as a workspace, and a member of two teams holds one gateway: its Bind names one team's
/// workspace, and one `reach` maps an alias to the other's. Each gateway takes one of the connections the daemon admits
/// for all of its clients, whatever it reaches, so a member of two teams takes no more of them than a member of one. As
/// many members as the daemon admits connections still fill it. A team's workspace id names its memory wherever its
/// members work, so two teams in one checkout stay two.
#[tokio::test]
async fn case2_two_overlapping_teams() {
    let site = Site::start().await;
    let mut table = Table::of("2", "two overlapping teams", &NAMES);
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

    let bob = member("team-x", "bob").reaching(&["other_team"]);
    let (mut bob, bob_handle) = site.bound(3, &bob).await;
    let second = bob.exchange(&member("team-y", "bob").line("b-2"));
    assert_eq!(
        second,
        json!({"request_id": "b-2", "refusal": "already_bound"})
    );
    reached(&mut bob, &bob_handle, &[("other_team", "team-y")]);
    let both = found_over(&mut bob, &bob_handle, &["memory", "other_team"], "lantern");
    let of = |source: &str, note: &Written| (source.to_owned(), note.object_id.clone());
    assert_eq!(
        both,
        [of("memory", &x_note), of("other_team", &y_note)].into()
    );
    table.same(
        "2.3",
        "bob, of both teams, sends a Bind of `team-y` to his gateway of `team-x`, then one `reach` that maps an alias to \
         `team-y`, and sends one Find over both",
        "`already_bound`, `reached`, then both teams' notes in one answer, each under its source",
        "both teams' notes",
    );

    // The test's client, as a plugin's would, the three gateways and further ones of carol's hold each connection that
    // the daemon admits but one.
    let admitted = host_runtime::HostLimits::default().max_connections as u64;
    let mut further = Vec::new();
    for held in 4..admitted - 1 {
        let (process, _) = site.bound(held, &member("team-y", "carol")).await;
        further.push(process);
    }
    let (dave, _) = site.bound(admitted - 1, &member("team-x", "dave")).await;
    assert_eq!(site.live().await, admitted);
    let mut erin = site.gateway(admitted).await;
    let refused = erin.exchange(&member("team-x", "erin").line("b-1"));
    assert_eq!(
        refused,
        json!({"request_id": "b-1", "refusal": "daemon_busy"})
    );
    table.same(
        "2.4",
        "dave, of team x, binds while one plugin and the gateways of alice, carol and bob, whose one gateway reaches both \
         teams, hold each of the daemon's connections but one",
        "bound; the daemon then counts each of its connections as held, and the next member's Bind answers `daemon_busy`",
        "bound: a member of two teams takes one connection. As many members as the daemon admits connections still fill it",
    );
    further.extend([alice, carol, bob, dave, erin]);
    for process in further {
        ended(process);
    }

    // Two teams that work in two directories of one checkout.
    let checkout = site.project("mono");
    let (x_dir, y_dir) = (checkout.join("team-x"), checkout.join("team-y"));
    std::fs::create_dir(&x_dir).expect("team x's directory");
    std::fs::create_dir(&y_dir).expect("team y's directory");
    let signing = (site.write(
        &member("team-x", "alice").placed(&x_dir),
        "signing",
        "team x rotates the signing key each month",
    ))
    .await;
    let (mut carol, handle) = site
        .bound(1, &member("team-y", "carol").placed(&y_dir))
        .await;
    (site.finds_nothing("2.5", &mut carol, &handle, "signing", TEAM_Y_ROOT.as_ref())).await;
    let (mut bob, handle) = site.bound(2, &member("team-x", "bob").placed(&x_dir)).await;
    assert_eq!(found(&mut bob, &handle, "signing"), set(&[&signing]));
    table.same(
        "2.5",
        "two teams in two directories of one checkout, each with its workspace id, its directory and no statement: \
         carol binds `team-y` at `mono/team-y` and looks for the note alice wrote through a Bind of `team-x` at \
         `mono/team-x`, and bob, of team x, looks for it at `mono/team-x`",
        "not found by carol, found by bob",
        &format!("not found by carol, since the workspace id alone names the memory: \"{DIRECTORY_IDENTIFIES_NOTHING}\""),
    );
    ended(carol);
    ended(bob);

    // A member of both teams whose host takes the second team back: its Bind allows `reach` and `end` and lists one
    // alias.
    let frank = BindRequest {
        operations: ["find", "read", "reach", "end"].map(str::to_owned).to_vec(),
        ..member("team-x", "frank")
            .reaching(&["other_team"])
            .request("b-1")
    };
    let mut frank_gateway = site.gateway(1).await;
    let frank_handle = handle_of(&frank_gateway.exchange(&json!({ "bind": frank })), "b-1");
    let over = |handle: &str, id: &str, alias: &str| {
        let mut request = find(id, handle, "lantern");
        request["find"]["sources"] = json!(["memory", alias]);
        request
    };
    let own_alone = |alias: &str| {
        json!([
            {"source": "memory", "outcome": "complete", "freshness": "current"},
            {"source": alias, "outcome": "denied"},
        ])
    };
    // An alias that the Bind did not list.
    let unlisted = json!({"reach": {"request_id": "h-1", "handle": frank_handle,
        "sources": [{"source": "third_team", "workspace": "team-y"}]}});
    assert_eq!(
        frank_gateway.exchange(&unlisted),
        json!({"request_id": "h-1", "outcome": "denied"})
    );
    let answer = frank_gateway.exchange(&over(&frank_handle, "f-1", "third_team"));
    assert_eq!(answer["sources"], own_alone("third_team"), "{answer}");
    assert_eq!(keys(&answer), set(&[&x_note]));
    table.same(
        "2.7",
        "frank's host sends a `reach` that maps `team-y` to an alias that his Bind did not list, then one Find over \
         `memory` and that alias",
        "`denied`, then team x's note alone, with the alias `denied`",
        "`denied`, and team x's note alone",
    );
    reached(
        &mut frank_gateway,
        &frank_handle,
        &[("other_team", "team-y")],
    );
    let both = found_over(
        &mut frank_gateway,
        &frank_handle,
        &["memory", "other_team"],
        "lantern",
    );
    assert_eq!(
        both,
        [of("memory", &x_note), of("other_team", &y_note)].into()
    );
    let end = json!({"end": {"request_id": "u-1", "handle": frank_handle, "source": "other_team"}});
    assert_eq!(
        frank_gateway.exchange(&end),
        json!({"request_id": "u-1", "outcome": "ended"})
    );
    let answer = frank_gateway.exchange(&over(&frank_handle, "f-2", "other_team"));
    assert_eq!(answer["sources"], own_alone("other_team"), "{answer}");
    assert_eq!(keys(&answer), set(&[&x_note]));
    let mut by_key = read("r-1", &frank_handle, &y_note.object_id, y_note.revision);
    by_key["read"]["source"] = json!("other_team");
    assert_eq!(
        frank_gateway.exchange(&by_key),
        json!({"request_id": "r-1", "outcome": "denied"})
    );
    table.same(
        "2.6",
        "frank leaves team y: his host maps `team-y` to the alias by a `reach`, finds both teams' notes, sends an \
         `end` that names the alias, and then one Find over both and a Read of team y's note under the alias",
        "`reached`, both notes, `ended`; then team x's note alone with the alias `denied`, and the Read `denied`",
        "nothing of team y's behind the `end`",
    );
    ended(frank_gateway);
    table.finish(&NAMES);
}
