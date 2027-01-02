//! The label of a found or read memory against the fixture daemon, each state built as the product builds it: a
//! memory as the memory tool writes it is `inferred`; one marked stale and one disputed by a disposition operation
//! of `kernel.commit` are `outdated` and `disputed`; one verified, by the fixture's control command, carries no
//! label. A memory disputed between a Find's pinned read and its lookup is found `disputed`, a corrected memory
//! whose successor is disputed is found and read `disputed` under its first key, and another workspace's disputed
//! memory with the same text changes no byte of this workspace's answers.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use portable_contract::{ReadAnswer, ReadRequest};
use portable_gateway::{
    CallFailed, Daemon as Seam, Gateway, Route, Rows, SeedMemory, SeedStatement, Unreachable, Wire,
    Written,
};
use serde_json::{Value, json};

use super::find::find_request;
use super::{ALPHA_ROOT, BETA_ROOT, Daemon, bind_request, decoded, find, handle_of, seeded, start};

/// The query every memory of these tests matches.
const QUERY: &str = "release caution";

/// The git object id the dispute's repository reference names.
const EVIDENCE_OID: &str = "0123456789abcdef0123456789abcdef01234567";

/// Seeds a memory as the memory tool writes one, in the unmapped workspace `workspace`.
pub(super) async fn put(daemon: &Daemon, workspace: &str, name: &str, text: &str) -> Written {
    let statement = SeedStatement::Put {
        name,
        memory: SeedMemory::tool("DECISION", text),
        writer: "agent:test",
    };
    seeded(daemon, workspace, &statement).await
}

/// A disposition operation of `kernel.commit`. The two events a dispute files, `mark_disputed` and `contradict`, must
/// cite evidence; this one cites a repository file.
pub(super) fn disposition(object_id: &str, event: &str) -> Value {
    let mut operation = json!({"op": "disposition", "object_id": object_id, "event": event});
    if matches!(event, "mark_disputed" | "contradict") {
        operation["evidence_ref"] = json!({"path": "src/lib.rs", "git_object_id": EVIDENCE_OID});
    }
    operation
}

impl Daemon {
    /// Records `event` on `object_id` through a plugin's route at `root`, and checks the disposition it left.
    pub(super) async fn dispose(
        &self,
        root: &Path,
        object_id: &str,
        event: &str,
        disposition_word: &str,
    ) {
        let key = format!("{event}-{object_id}");
        let answer = self
            .commit(root, &key, vec![disposition(object_id, event)])
            .await;
        assert_eq!(
            answer["dispositions"][0]["disposition"], disposition_word,
            "{answer}"
        );
    }

    /// Commits a verified memory by the fixture's control command, in the project scope of the memory `anchor`.
    pub(super) fn verified(&self, anchor: &str, object_id: &str, text: &str) {
        let command = json!({"id": 1, "command": {
            "name": "memory-seed",
            "anchor": anchor,
            "object_id": object_id,
            "category": "DECISION",
            "text": text,
        }});
        let answer = self.fixture.control_raw(format!("{command}\n").as_bytes());
        assert_eq!(answer["ok"], true, "{answer}");
        assert_eq!(answer["result"]["visibility"], "automatic", "{answer}");
    }
}

pub(super) fn read_request(handle: &str, key: &str, revision: u64) -> ReadRequest {
    ReadRequest {
        request_id: "r-1".to_owned(),
        handle: handle.to_owned(),
        source: "memory".to_owned(),
        key: key.to_owned(),
        revision,
        deadline_ms: 5_000,
    }
}

/// The bytes of a Read's answer, received at [`start`].
pub(super) async fn read<D: Seam>(gateway: &Gateway<D>, request: &ReadRequest) -> Vec<u8> {
    let answer: ReadAnswer = gateway.read(request, start()).await;
    serde_json::to_vec(&answer).unwrap()
}

/// A result of `written` with `label`, or with no label where it is `None`.
fn result(written: &Written, label: Option<&str>) -> Value {
    let mut result =
        json!({"source": "memory", "key": written.object_id, "revision": written.revision});
    if let Some(label) = label {
        result["label"] = json!(label);
    }
    result
}

fn found(results: Vec<Value>) -> Value {
    let complete = json!({"source": "memory", "outcome": "complete", "freshness": "current", "waiting": {"outcome": "none"}});
    json!({"request_id": "f-1", "results": results, "sources": [complete]})
}

/// The label of a Read's content answer, or `None` where its provenance holds none.
fn read_label(answer: &[u8]) -> Option<String> {
    let answer = decoded(answer);
    assert_eq!(answer["outcome"], "content", "{answer}");
    answer["provenance"]
        .get("label")
        .map(|label| label.as_str().unwrap().to_owned())
}

/// `gateway` bound to the unmapped workspace `workspace`, and its handle.
pub(super) async fn bound_on<D: Seam>(
    mut gateway: Gateway<D>,
    workspace: &str,
) -> (Gateway<D>, String) {
    gateway = gateway.with_clock(start);
    let handle = handle_of(
        &gateway
            .bind(&bind_request("b-1", &[1], workspace, "p-1"))
            .await,
    );
    (gateway, handle)
}

/// Each state once, through Find and Read: a memory the memory tool wrote is `inferred`, one marked stale
/// `outdated`, one disputed `disputed`, and one verified by the fixture's control command has no label. The rows a
/// Find scans carry the store's one labeled mark for the first three alike, so only the caution tells them apart.
/// A corrected memory whose successor is disputed is found and read under its first key `disputed`: the caution is
/// the head's, not that of the object the key names.
#[tokio::test]
async fn each_caution_is_found_and_read_with_its_word() {
    let daemon = Daemon::start().await;
    let alpha = Path::new(ALPHA_ROOT);
    let inferred = put(
        &daemon,
        "ws-alpha",
        "inferred",
        "release caution, as written",
    )
    .await;
    let stale = put(&daemon, "ws-alpha", "stale", "release caution, now stale").await;
    let disputed = put(&daemon, "ws-alpha", "disputed", "release caution, disputed").await;
    daemon
        .dispose(alpha, &stale.object_id, "mark_stale", "stale")
        .await;
    daemon
        .dispose(alpha, &disputed.object_id, "mark_disputed", "disputed")
        .await;
    let corrected = put(
        &daemon,
        "ws-alpha",
        "corrected",
        "release caution, to correct",
    )
    .await;
    let correction = SeedStatement::Correct {
        predecessor: &corrected,
        memory: SeedMemory::tool("DECISION", "release caution, corrected and disputed"),
        writer: "agent:test",
    };
    let successor = seeded(&daemon, "ws-alpha", &correction).await;
    daemon
        .dispose(alpha, &successor.object_id, "mark_disputed", "disputed")
        .await;
    let corrected = Written {
        revision: successor.revision,
        ..corrected
    };
    assert_eq!(corrected.revision, 2);
    let verified = Written {
        object_id: format!("mem_{}", "0b".repeat(16)),
        revision: 1,
    };
    daemon.verified(
        &inferred.object_id,
        &verified.object_id,
        "release caution, verified",
    );
    let marks = [
        (&inferred, true),
        (&stale, true),
        (&disputed, true),
        (&successor, true),
        (&verified, false),
    ];
    for (written, labeled) in marks {
        let row = daemon.row(alpha, &written.object_id).await.expect("served");
        assert_eq!(row["labeled"], labeled, "{row}");
    }

    let (gateway, handle) = bound_on(daemon.gateway(), "ws-alpha").await;
    let answer = find(&gateway, &find_request(&handle, QUERY, 8)).await;
    assert_eq!(
        decoded(&answer),
        found(vec![
            result(&verified, None),
            result(&corrected, Some("disputed")),
            result(&disputed, Some("disputed")),
            result(&stale, Some("outdated")),
            result(&inferred, Some("inferred")),
        ])
    );
    let labels = [
        (&inferred, Some("inferred")),
        (&stale, Some("outdated")),
        (&disputed, Some("disputed")),
        (&corrected, Some("disputed")),
        (&verified, None),
    ];
    for (written, label) in labels {
        let request = read_request(&handle, &written.object_id, written.revision);
        let answer = read(&gateway, &request).await;
        assert_eq!(
            read_label(&answer).as_deref(),
            label,
            "{}",
            written.object_id
        );
    }
    gateway.close().await;
}

/// The five disposition events side by side, a fresh memory for each and one that no event marked. Find returns the
/// unmarked memory `inferred`, the disputed one `disputed` and the stale one `outdated`, newest first, and Read
/// serves the same labels; a memory rejected, contradicted or quarantined reads byte for byte as a key never written
/// and is no result. The hidden three are newer than two of the served three and match the query alike, so one that
/// took a place under the limit of three, or counted against the scan bound of three, would push a served one out.
#[tokio::test]
async fn each_disposition_event_labels_a_memory_or_hides_it() {
    let daemon = Daemon::start().await;
    let alpha = Path::new(ALPHA_ROOT);
    let rows = [
        ("mark_stale", Some("stale"), Some("outdated")),
        ("mark_disputed", Some("disputed"), Some("disputed")),
        ("explicit_reject", Some("rejected"), None),
        ("contradict", Some("contradicted"), None),
        ("quarantine", Some("quarantined"), None),
        ("no event", None, Some("inferred")),
    ];
    let mut memories = Vec::new();
    for (event, disposition, label) in rows {
        let memory = put(&daemon, "ws-alpha", event, "release caution").await;
        if let Some(disposition) = disposition {
            daemon
                .dispose(alpha, &memory.object_id, event, disposition)
                .await;
        }
        memories.push((event, memory, label));
    }

    let (gateway, handle) = bound_on(daemon.gateway().with_scan_bound(3), "ws-alpha").await;
    let never_written = format!("mem_{}", "0d".repeat(16));
    let unwritten = read(&gateway, &read_request(&handle, &never_written, 1)).await;
    assert_eq!(
        decoded(&unwritten),
        json!({"request_id": "r-1", "outcome": "missing"})
    );
    for (event, memory, label) in &memories {
        let request = read_request(&handle, &memory.object_id, memory.revision);
        let answer = read(&gateway, &request).await;
        let reply = decoded(&answer);
        if let Some(label) = *label {
            assert_eq!(reply["outcome"], "content", "{event}: {reply}");
            assert_eq!(reply["provenance"]["label"], label, "{event}: {reply}");
        } else {
            assert!(answer == unwritten, "{event}: {reply}");
        }
    }
    let served = (memories.iter().rev())
        .filter(|(_, _, label)| label.is_some())
        .map(|(_, memory, label)| result(memory, *label))
        .collect();
    let answer = find(&gateway, &find_request(&handle, QUERY, 3)).await;
    assert_eq!(decoded(&answer), found(served));
    gateway.close().await;
}

/// A seam that disputes one memory, once, when the Find's chain lookup is sent: after the pinned read that scanned
/// the memory and before the lookup reads its caution.
struct DisputeAtTheLookup<'a> {
    wire: Wire,
    daemon: &'a Daemon,
    target: Arc<Mutex<Option<String>>>,
}

impl Seam for DisputeAtTheLookup<'_> {
    type Route = Route;

    async fn open(
        &self,
        root: &Path,
        session: &str,
        principal: Option<&str>,
    ) -> Result<Route, Unreachable> {
        self.wire.open(root, session, principal).await
    }

    async fn read(
        &self,
        route: &Route,
        rows: Rows<'_>,
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        self.wire.read(route, rows, limit).await
    }

    async fn waiting(&self, on: &Route, limit: Duration) -> Result<Vec<u8>, CallFailed> {
        self.wire.waiting(on, limit).await
    }

    async fn chain(
        &self,
        route: &Route,
        ids: &[&str],
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        let target = self.target.lock().unwrap().take();
        if let Some(target) = target {
            let alpha = Path::new(ALPHA_ROOT);
            self.daemon
                .dispose(alpha, &target, "mark_disputed", "disputed")
                .await;
        }
        self.wire.chain(route, ids, limit).await
    }
}

/// A memory disputed between a Find's pinned read and its lookup is found `disputed`: the label is the caution the
/// lookup read at the tip, not the mark of the row the scan read. The scan read the memory `inferred`, as a Find
/// before the dispute answers it.
#[tokio::test]
async fn a_memory_disputed_before_the_lookup_is_found_disputed() {
    let daemon = Daemon::start().await;
    let memory = put(
        &daemon,
        "ws-alpha",
        "racing",
        "release caution, about to be disputed",
    )
    .await;
    let (gateway, handle) = bound_on(daemon.gateway(), "ws-alpha").await;
    let before = find(&gateway, &find_request(&handle, QUERY, 4)).await;
    assert_eq!(
        decoded(&before),
        found(vec![result(&memory, Some("inferred"))])
    );
    gateway.close().await;

    let target = Arc::new(Mutex::new(Some(memory.object_id.clone())));
    let seam = DisputeAtTheLookup {
        wire: Wire::at(&daemon.fixture.connection_file()),
        daemon: &daemon,
        target: Arc::clone(&target),
    };
    let gateway = Gateway::with_daemon(daemon.config(), seam);
    let (gateway, handle) = bound_on(gateway, "ws-alpha").await;
    let answer = find(&gateway, &find_request(&handle, QUERY, 4)).await;
    assert!(target.lock().unwrap().is_none(), "the dispute ran");
    assert_eq!(
        decoded(&answer),
        found(vec![result(&memory, Some("disputed"))])
    );
}

/// The bytes of this workspace's Find and of its Read of each result.
async fn answers(gateway: &Gateway, handle: &str, written: &[&Written]) -> Vec<Vec<u8>> {
    let mut answers = vec![find(gateway, &find_request(handle, QUERY, 8)).await];
    for memory in written {
        let request = read_request(handle, &memory.object_id, memory.revision);
        answers.push(read(gateway, &request).await);
    }
    answers
}

/// O2.3: another workspace's memories, among them a disputed one with the same text as this workspace's memories,
/// change no label and no byte of this workspace's Find and Read answers. This workspace holds the text twice, once
/// `inferred` and once verified with no label, so a foreign record that added a caution to either would show. The
/// other workspace's own Find answers its memories `outdated` and `disputed`, so its dispositions took effect.
#[tokio::test]
async fn another_workspaces_disputed_memory_changes_no_byte_of_an_answer() {
    let daemon = Daemon::start().await;
    let text = "release caution, the same text in both workspaces";
    let own = put(&daemon, "ws-alpha", "twin", text).await;
    let verified = Written {
        object_id: format!("mem_{}", "0c".repeat(16)),
        revision: 1,
    };
    daemon.verified(&own.object_id, &verified.object_id, text);
    let (gateway, handle) = bound_on(daemon.gateway(), "ws-alpha").await;
    let before = answers(&gateway, &handle, &[&own, &verified]).await;
    assert_eq!(
        decoded(&before[0]),
        found(vec![
            result(&verified, None),
            result(&own, Some("inferred")),
        ])
    );
    assert_eq!(read_label(&before[1]).as_deref(), Some("inferred"));
    assert_eq!(read_label(&before[2]), None);
    // The seeds below count the connections the daemon has ended, so this gateway's is counted first.
    let ended = daemon.ended_connections().await;
    gateway.close().await;
    daemon.await_ended_connections(ended + 1).await;

    let beta = Path::new(BETA_ROOT);
    let twin = put(&daemon, "ws-beta", "twin", text).await;
    let other = put(
        &daemon,
        "ws-beta",
        "other",
        "release caution, stale elsewhere",
    )
    .await;
    daemon
        .dispose(beta, &twin.object_id, "mark_disputed", "disputed")
        .await;
    daemon
        .dispose(beta, &other.object_id, "mark_stale", "stale")
        .await;
    let (gateway, handle) = bound_on(daemon.gateway(), "ws-beta").await;
    let elsewhere = decoded(&find(&gateway, &find_request(&handle, QUERY, 8)).await);
    assert_eq!(
        elsewhere,
        found(vec![
            result(&other, Some("outdated")),
            result(&twin, Some("disputed")),
        ])
    );
    gateway.close().await;

    let (gateway, handle) = bound_on(daemon.gateway(), "ws-alpha").await;
    let after = answers(&gateway, &handle, &[&own, &verified]).await;
    assert_eq!(after, before);
    gateway.close().await;
}
