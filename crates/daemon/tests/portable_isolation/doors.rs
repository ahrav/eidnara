//! Seat h621 (outside, explore, fields), on its own branch: the daemon's connections are all of its clients'. One
//! person's gateways hold every one that the test's own client leaves, bound and idle, and the test prints what the next
//! client of each kind is answered: a gateway's Bind of another workspace, a plugin's client that connects, and the
//! operator's read of a count. It asserts what the default branch answers today and holds no build to another answer.

use host_runtime::Client;
use serde_json::json;

use super::harness::{Site, Who};

#[tokio::test]
async fn a_client_that_comes_behind_sixteen_finds_no_connection() {
    let site = Site::start().await;
    let mut held = Vec::new();
    // The test's own client holds one of the sixteen.
    for n in 0..15 {
        let mut who = Who::new("ward", "mirel");
        who.host_session = format!("s-{n}");
        let (process, _) = site.bound(16, &who).await;
        held.push(process);
    }
    let mut late = site.gateway(16).await;
    let refused = late.exchange(&Who::new("annex", "tovik").line("b-1"));
    eprintln!("h621 another person's Bind behind sixteen: {refused}");
    assert_eq!(refused["refusal"], "daemon_busy", "{refused}");
    let connection = site.config().connection_file().to_path_buf();
    let plugin = Client::connect(connection).await;
    let code = plugin.as_ref().err().map(|error| error.code().to_owned());
    eprintln!("h621 a plugin's client that connects behind sixteen: {code:?}");
    assert!(
        plugin.is_err(),
        "a seventeenth client was given a connection"
    );
    let show = portable_gateway::WorkspaceShow {
        workspace: "annex".to_owned(),
        directory: None,
    };
    let shown = show.send(&site.config()).await.map(|shown| json!(shown));
    eprintln!("h621 the operator's count behind sixteen: {shown:?}");
    assert_eq!(shown, Err("daemon_busy".to_owned()));
    super::harness::ended(late);
    for process in held {
        super::harness::ended(process);
    }
}
