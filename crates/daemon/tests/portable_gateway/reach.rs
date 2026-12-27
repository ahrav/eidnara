//! Version 2 of the contract on the gateway: one binding that a `reach` gives the memory of further workspaces. The
//! first tests run against the fixture daemon, whose count of connections and whose own store are the witnesses.

use std::path::Path;
use std::time::Duration;

use portable_gateway::{Daemon as _, Route, Rows, Wire};

use super::{ALPHA_ROOT, BETA_ROOT, Daemon, decoded};

/// The object ids of the first page of `route`'s memory.
async fn page(wire: &Wire, route: &Route) -> Vec<String> {
    let page = (wire.read(route, Rows::Tip(None), Duration::from_secs(5))).await;
    let page = decoded(&page.expect("a page"));
    let rows = page["rows"].as_array().unwrap_or_else(|| panic!("{page}"));
    (rows.iter())
        .map(|row| row["object"]["object_id"].as_str().unwrap().to_owned())
        .collect()
}

/// KTD11 at the seam: a route opened beside another takes no connection of the daemon and is bound to its own root, and
/// its close ends it alone. The daemon counts the connections it activated, so one that was opened and ended counts too.
#[tokio::test]
async fn a_route_opened_beside_another_shares_its_connection_and_closes_alone() {
    let daemon = Daemon::start().await;
    daemon.plugin_put(Path::new(ALPHA_ROOT), "in-alpha").await;
    daemon.plugin_put(Path::new(BETA_ROOT), "in-beta").await;
    let wire = Wire::at(&daemon.fixture.connection_file());
    let first = (wire.open(Path::new(ALPHA_ROOT), "gw-first").await).expect("the first route");
    let activated = daemon.activated_connections().await;
    let beside = wire.open_beside(&first, Path::new(BETA_ROOT), "gw-beside");
    let beside = beside.await.expect("a route beside the first");
    assert_eq!(page(&wire, &first).await, ["in-alpha"]);
    assert_eq!(page(&wire, &beside).await, ["in-beta"]);
    wire.close_beside(beside).await;
    assert_eq!(page(&wire, &first).await, ["in-alpha"]);
    assert_eq!(daemon.activated_connections().await, activated);
}
