//! A route whose root the daemon resolved to another project than the gateway did: the read that the gateway sends
//! behind each route's open tells it, and the route is refused, so no Find, Read or `write` of that route goes to the
//! other project. A route that a daemon whose store is not open leaves unchecked is the exception, which the crate's
//! page states.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use portable_contract::{BindRequest, Refusal};
use portable_gateway::{
    CallFailed, Commit, Daemon as Seam, Gateway, Route, Rows, Unreachable, Wire,
};
use serde_json::json;

use super::write_effects::{Writer, pair_of, put};
use super::{Daemon, ScriptedHost, Unhurried, bind_request, handle_of, mapped, refusal_of, start};

/// The fixture daemon's seam whose `open`, while `swaps` is set, stands a link to `second` in the place of the directory
/// `first` for as long as the daemon opens the route, and puts the directory back before the open returns: both of the
/// gateway's own resolutions then read `first`, and the daemon's reads `second`.
struct Swapping {
    wire: Unhurried,
    first: PathBuf,
    second: PathBuf,
    swaps: Arc<AtomicBool>,
}

impl Seam for Swapping {
    type Route = Route;

    async fn open(
        &self,
        root: &Path,
        session: &str,
        principal: Option<&str>,
    ) -> Result<Route, Unreachable> {
        if !self.swaps.load(Ordering::SeqCst) {
            return self.wire.open(root, session, principal).await;
        }
        let aside = self.first.with_extension("aside");
        std::fs::rename(&self.first, &aside).unwrap();
        std::os::unix::fs::symlink(&self.second, &self.first).unwrap();
        let opened = self.wire.open(root, session, principal).await;
        std::fs::remove_file(&self.first).unwrap();
        std::fs::rename(&aside, &self.first).unwrap();
        opened
    }

    async fn read(
        &self,
        on: &Route,
        rows: Rows<'_>,
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        self.wire.read(on, rows, limit).await
    }

    async fn chain(
        &self,
        on: &Route,
        ids: &[&str],
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        self.wire.chain(on, ids, limit).await
    }

    async fn commit(
        &self,
        on: &Route,
        it: Commit<'_>,
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        self.wire.commit(on, it, limit).await
    }
}

/// The Bind of version 2 that may write, for the existing project at `directory`.
fn writing_at(directory: &Path) -> BindRequest {
    let mut request = mapped("b-1", "ws-swap", directory);
    request.versions = vec![2];
    request.operations.push("write".to_owned());
    request
}

/// The review round's C26. A component of a mapped root is swapped for a link while the daemon opens the route and is
/// back before the gateway resolves the directory again. The Bind is refused, and the store's tip stands; without the
/// read behind the open it was bound, and its `put` answered `written` for a row of the other project. With nothing
/// swapped the same gateway binds, and its `put` stands in its own project.
#[tokio::test]
async fn a_root_that_the_daemon_resolved_elsewhere_is_refused_ahead_of_any_write() {
    let daemon = Daemon::start().await;
    let scratch = std::fs::canonicalize(daemon.scratch.path()).unwrap();
    let (first, second) = (scratch.join("first"), scratch.join("second"));
    std::fs::create_dir_all(first.join(".git")).unwrap();
    std::fs::create_dir_all(second.join(".git")).unwrap();
    let swaps = Arc::new(AtomicBool::new(true));
    let seam = Swapping {
        wire: Unhurried(Wire::at(daemon.fixture.connection_file().as_ref())),
        first: first.clone(),
        second: second.clone(),
        swaps: Arc::clone(&swaps),
    };
    let mut gateway = Gateway::with_daemon(daemon.config(), seam).with_clock(start);
    let tip = daemon.tip().await;
    let refused = gateway.bind(&writing_at(&first)).await;
    assert_eq!(refusal_of(&refused), Refusal::DirectoryUnresolved);
    assert_eq!(daemon.tip().await, tip);

    swaps.store(false, Ordering::SeqCst);
    let handle = handle_of(&gateway.bind(&writing_at(&first)).await);
    let writer = Writer { gateway, handle };
    let (key, _) = pair_of(&writer.write("lamp", put("a velvet harbor")).await);
    assert!(daemon.row(&first, &key).await.is_some());
    assert!(daemon.row(&second, &key).await.is_none());
}

/// What the gateway makes of each answer to the read behind the open, on a host of the test's own. `project_mismatch`
/// refuses a mapped Bind with the word of a directory that moved and an unmapped one with the word of the reserved
/// path, and ends the route; the read names the root that the route was opened with. A daemon whose store is not open
/// answers `unavailable` ahead of the comparison, and the contract says that Bind binds it. Any other answer, as one of
/// no state and one of a state that this read does not give, and a read that the host refuses, end the route, and the
/// Bind is refused as one whose route did not open.
#[tokio::test]
async fn the_daemons_word_of_the_root_it_resolved_decides_the_route() {
    let host = ScriptedHost::start();
    let project = std::fs::canonicalize(host.scratch.path())
        .unwrap()
        .join("project");
    std::fs::create_dir_all(project.join(".git")).unwrap();
    let unmapped = bind_request("b-1", &[1], "ws-alpha", "p-1");
    let cases = [
        (
            mapped("b-1", "ws-alpha", &project),
            Refusal::DirectoryUnresolved,
        ),
        (unmapped.clone(), Refusal::ReservedPathPresent),
    ];
    let shown = |answer: String| *host.script.shown.lock().unwrap() = Some(answer);
    shown(json!({"state": {"kind": "invalid", "reason": "project_mismatch"}}).to_string());
    for (ended, (request, refusal)) in (1..).zip(cases) {
        let mut gateway = Gateway::new(host.config());
        assert_eq!(refusal_of(&gateway.bind(&request).await), refusal);
        host.await_ended(ended).await;
        let (_, opened) = host.opens().pop().expect("an open");
        let sent = host.script.requests.lock().unwrap().pop().expect("a read");
        assert_eq!(sent["method"], "kernel.project.show", "{sent}");
        assert_eq!(sent["project_root"], json!(opened.project_root), "{sent}");
    }
    let closed = json!({"state": {"kind": "unavailable", "reason": "store_unavailable"}});
    shown(closed.to_string());
    let mut gateway = Gateway::new(host.config());
    handle_of(&gateway.bind(&unmapped).await);
    gateway.close().await;
    host.await_ended(3).await;
    let internal = json!({"state": {"kind": "invalid", "reason": "internal"}});
    // The comparison's reason under another kind is no answer of the comparison, and a text or a list holds no state.
    let of_no_kind = json!({"state": {"kind": "conflict", "reason": "project_mismatch"}});
    let unshaped = [
        "no answer of the daemon's".to_owned(),
        internal.to_string(),
        of_no_kind.to_string(),
        json!("a text").to_string(),
        json!([{"state": {"kind": "available"}}]).to_string(),
    ];
    for (ended, answer) in (4..).zip(unshaped) {
        shown(answer);
        let mut gateway = Gateway::new(host.config());
        let refused = gateway.bind(&unmapped).await;
        assert_eq!(refusal_of(&refused), Refusal::DaemonUnreachable);
        host.await_ended(ended).await;
    }
    *host.script.refuses.lock().unwrap() =
        Some(|request| request["method"] == "kernel.project.show");
    let mut gateway = Gateway::new(host.config());
    let refused = gateway.bind(&unmapped).await;
    assert_eq!(refusal_of(&refused), Refusal::DaemonUnreachable);
}
