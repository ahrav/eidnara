//! Bind's `store` under version 2: the name that the daemon gives its store's history, answered only where the
//! binding's route reads a store. The daemon here is a double of the gateway's seam that names a history and answers
//! the one page that Bind asks for.

use std::path::Path;
use std::time::Duration;

use portable_contract::BindBody;
use portable_gateway::{CallFailed, Daemon, Gateway, GatewayConfig, Rows, Unreachable};
use serde_json::json;

use super::bind_request;

/// What the double's read answers.
#[derive(Clone, Copy)]
enum Page {
    /// A page that stands at this commit.
    At(u64),
    /// The read fails, as while the store is not open.
    Fails,
    /// No page is to be asked for.
    Unasked,
}

/// A daemon that names its store's history as `name`, where it names one.
#[derive(Clone, Copy)]
struct Named {
    name: Option<&'static str>,
    page: Page,
}

impl Daemon for Named {
    type Route = ();

    async fn open(&self, _: &Path, _: &str, _: Option<&str>) -> Result<(), Unreachable> {
        Ok(())
    }

    async fn read(&self, (): &(), rows: Rows<'_>, _: Duration) -> Result<Vec<u8>, CallFailed> {
        let of_no_object = matches!(
            rows,
            Rows::Objects {
                ids: [],
                as_of: None
            }
        );
        assert!(
            of_no_object,
            "Bind asks for the page of no object at the tip alone"
        );
        match self.page {
            Page::At(commit) => {
                let page = json!({"state": "current", "known_as_of": commit, "rows": [], "truncated": false});
                Ok(page.to_string().into_bytes())
            }
            Page::Fails => Err(CallFailed::Answered),
            Page::Unasked => panic!("a daemon that names no history is asked for no page"),
        }
    }

    async fn chain(&self, (): &(), _: &[&str], _: Duration) -> Result<Vec<u8>, CallFailed> {
        panic!("Bind follows no chain")
    }

    fn history(&self) -> Option<String> {
        self.name.map(str::to_owned)
    }
}

/// The `store` of the bound answer that a gateway on `daemon` gives a Bind of `versions`.
async fn store_of(daemon: Named, versions: &[u32]) -> Option<String> {
    let scratch = tempfile::tempdir().unwrap();
    let config = GatewayConfig::new(scratch.path().join("connection.json"))
        .with_home(None)
        .with_reserved_probe(scratch.path().join("no-reserved-path"));
    let mut gateway = Gateway::with_daemon(config, daemon);
    let answer = gateway
        .bind(&bind_request("b-1", versions, "ws-alpha", "p-1"))
        .await;
    match answer.body {
        BindBody::Bound { store, .. } => store,
        refused => panic!("the Bind is bound: {refused:?}"),
    }
}

/// A gateway that answered the name wherever the daemon gives one would tell a host that a binding made while memory
/// is off, whose page stands at 0, reaches the store it kept keys of; one that answered it under version 1 would send a
/// member that version 1 does not define.
#[tokio::test]
async fn a_bind_names_the_store_under_version_2_alone_and_only_where_its_route_reads_one() {
    let named = |page| Named {
        name: Some("0f3a"),
        page,
    };
    assert_eq!(
        store_of(named(Page::At(7)), &[1, 2]).await.as_deref(),
        Some("0f3a")
    );
    assert_eq!(store_of(named(Page::At(0)), &[1, 2]).await, None);
    assert_eq!(store_of(named(Page::Fails), &[1, 2]).await, None);
    assert_eq!(store_of(named(Page::Unasked), &[1]).await, None);
    let unnamed = Named {
        name: None,
        page: Page::Unasked,
    };
    assert_eq!(store_of(unnamed, &[1, 2]).await, None);
}
