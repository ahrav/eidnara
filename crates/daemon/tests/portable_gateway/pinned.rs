//! A route whose root the daemon resolved to another project than the gateway did: the read that the gateway sends
//! behind each route's open tells it, and the route is refused, so no Find, Read or `write` of that route goes to the
//! other project. A route that a daemon whose store is not open leaves unchecked is the exception, which the crate's
//! page states.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use portable_contract::{BindRequest, Refusal};
use portable_gateway::{
    CallFailed, Commit, Daemon as Seam, Gateway, RecordErase, Route, Rows, Unreachable, Wire,
};
use serde_json::{Value, json};

use super::reach::{bind_of, reach_of};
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
/// path, and the operator's erase of one record ahead of its commit, and ends the route; the read names the root that the
/// route was opened with. A daemon whose store is not open answers `unavailable` ahead of the comparison: the contract says
/// that Bind binds it, and the erase is refused, since the store can be open by its commit. Any other answer, as one of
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
    // An erase is taken under the spelling that its route was opened with, so this read alone holds the operator's command
    // to the project that it resolved.
    let erase = RecordErase {
        workspace: "ws-alpha".to_owned(),
        directory: Some(project.to_str().unwrap().to_owned()),
        key: "mem_1".to_owned(),
        operator: "operator-1".to_owned(),
        principal: None,
    };
    let moved = json!({"state": {"kind": "invalid", "reason": "project_mismatch"}});
    let closed = json!({"state": {"kind": "unavailable", "reason": "store_starting"}});
    for (ended, answer, word) in [
        (3, moved, "directory_unresolved"),
        (4, closed, "store_unavailable"),
    ] {
        shown(answer.to_string());
        let refused = erase.send(&host.config()).await;
        let line = format!("erase refused with {word}; nothing was written");
        assert_eq!(refused, Err(line));
        host.await_ended(ended).await;
        let sent = std::mem::take(&mut *host.script.requests.lock().unwrap());
        let methods: Vec<_> = sent.iter().map(|request| &request["method"]).collect();
        assert_eq!(methods, ["kernel.project.show"]);
    }
    let mut gateway = Gateway::new(host.config());
    handle_of(&gateway.bind(&unmapped).await);
    gateway.close().await;
    host.await_ended(5).await;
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
    for (ended, answer) in (6..).zip(unshaped) {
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

/// A `reach` that its caller drops inside the read behind an open leaves that route to the next `reach`, as it leaves each
/// route whose read had answered: the route is in the binding's list from its open on, so the next `reach` closes it
/// ahead of its own open, and Bind's route and the one that is mapped then stand alone. Listed behind the read only, the
/// route stayed open, in no list, until the connection ended. The host here answers the open and holds the read. Ahead
/// of that, a `reach` whose read the daemon answers with `project_mismatch` is refused with the word of the reserved
/// path, as Bind is for an unmapped workspace, and its route ends.
#[tokio::test]
async fn a_reach_dropped_inside_the_read_behind_an_open_leaves_its_route_to_the_next_one() {
    let host = ScriptedHost::start();
    let mut gateway = Gateway::new(host.config());
    let handle = handle_of(&gateway.bind(&bind_of("ws-alpha", &["a"])).await);
    let reach = reach_of(&handle, &[("a", "ws-beta")]);
    let of = |routes: &Mutex<Vec<_>>| routes.lock().unwrap().clone();
    let shown = |answer: Option<Value>| {
        *host.script.shown.lock().unwrap() = answer.map(|answer| answer.to_string());
    };

    shown(Some(
        json!({"state": {"kind": "invalid", "reason": "project_mismatch"}}),
    ));
    let refused = json!(gateway.reach(&reach).await);
    assert_eq!(refused["refusal"], "reserved_path_present", "{refused}");
    host.await_ended(1).await;
    shown(None);

    // Bind's read, the refused one's and the held one, which is on its way when the `reach` is dropped.
    host.script.holds_shown.store(true, Ordering::SeqCst);
    let held = async {
        while host.script.requests.lock().unwrap().len() < 3 {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    };
    tokio::select! {
        answer = gateway.reach(&reach) => panic!("a held read answered {}", json!(answer)),
        held = tokio::time::timeout(Duration::from_secs(10), held) => held.expect("the read is sent"),
    }
    host.script.holds_shown.store(false, Ordering::SeqCst);
    let (opened, ended) = (of(&host.script.admitted), of(&host.script.ended));
    assert_eq!((opened.len(), ended), (3, vec![opened[1]]));

    let reached = json!(gateway.reach(&reach).await);
    assert_eq!(reached["outcome"], "reached", "{reached}");
    host.await_ended(2).await;
    let opened = of(&host.script.admitted);
    assert_eq!(of(&host.script.ended), opened[1..3], "{opened:?}");
    assert_eq!(opened.len(), 4);
}
