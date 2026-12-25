//! `kernel.artifact.ingest.finish` on the fixture daemon while a file-size limit refuses a write of the kernel store's
//! log and the payload's own file fits.
//!
//! `prlimit` lowers the soft limit of the daemon alone, to the log's length or a few of its frames above it, and lifts
//! it again. The daemon runs with `SIGXFSZ` ignored, as the shipped host does, so each refused write returns `EFBIG`.

#![cfg(target_os = "linux")]
#![forbid(unsafe_code)]

mod support;

use std::path::PathBuf;
use std::process::Command;

use daemon::kernel_route_fixtures as fixtures;
use host_runtime::{Client, ClientRoute, TargetKind};
use rustix::process::{Pid, Resource, Rlimit, getrlimit, prlimit};
use serde_json::{Value, json};
use support::direct_host::{FixtureProcess, request_json, wait_for_store};
use support::kernel_daemon::{DOMAIN, insert_decision};

const CHILD: &str = "EIDNARA_FINISH_LIMIT_CHILD";
const SESSION: &str = "writer";
const UPLOAD: &str = "small";
const PAYLOAD: &[u8] = b"inside the limit";

/// A page of the log and the frame header ahead of it.
const FRAME_BYTES: u64 = 4_096 + 24;
/// More frames than the reservation's commit writes.
const MOST_FRAMES: u64 = 32;

/// `true` in a child that ignores `SIGXFSZ`, which the daemon it starts inherits; else runs the test `name` in such a
/// child and holds it to a pass.
fn in_a_child_that_ignores_sigxfsz(name: &str) -> bool {
    if std::env::var_os(CHILD).is_some() {
        return true;
    }
    let output = Command::new("sh")
        .args(["-c", "trap '' XFSZ; exec \"$@\"", "sh"])
        .arg(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env(CHILD, "1")
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && said.contains("1 passed"),
        "{said}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    false
}

/// A fixture daemon that holds one upload, staged whole.
struct Staged {
    fixture: FixtureProcess,
    client: Client,
    route: ClientRoute,
    project: PathBuf,
}

impl Staged {
    async fn start() -> Self {
        let fixture = FixtureProcess::start();
        let project = fixture.root().join("project");
        std::fs::create_dir_all(&project).unwrap();
        let client = fixture.client().await;
        let route = fixture
            .open_route(&client, "context", TargetKind::ToolProvider, SESSION)
            .await;
        wait_for_store(&client, route, SESSION).await;
        let staged = Self {
            fixture,
            client,
            route,
            project,
        };
        // The decision's commit makes the domain that the artifact names.
        staged
            .send(fixtures::commit_request(
                &staged.project,
                SESSION,
                "seed",
                vec![insert_decision(1)],
                vec![],
            ))
            .await;
        staged.stage().await;
        staged
    }

    async fn send(&self, request: Value) {
        let answer = request_json(&self.client, self.route, request).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
    }

    /// Sends the upload's begin and its page, which a daemon that holds the upload takes again.
    async fn stage(&self) {
        let mut begin = fixtures::ingest_begin_request(&self.project, SESSION, UPLOAD, PAYLOAD, 1);
        begin["request"]["domain_id"] = json!(DOMAIN);
        self.send(begin).await;
        let page = fixtures::ingest_page_request(&self.project, SESSION, UPLOAD, 0, PAYLOAD);
        self.send(page).await;
    }

    async fn finish(&self) -> Value {
        let finish = fixtures::ingest_finish_request(&self.project, SESSION, UPLOAD);
        request_json(&self.client, self.route, finish).await
    }

    fn database(&self) -> PathBuf {
        self.fixture
            .root()
            .join("eidnara/context/kernel/kernel.sqlite")
    }

    fn log_length(&self) -> u64 {
        let log = self.database().with_extension("sqlite-wal");
        std::fs::metadata(log).unwrap().len()
    }

    /// Sets the daemon's soft file-size limit to `bytes`, and to its hard limit, which it has from the test, for `None`.
    fn limit_file_size(&self, bytes: Option<u64>) {
        let daemon = Pid::from_raw(i32::try_from(self.fixture.pid()).unwrap());
        let maximum = getrlimit(Resource::Fsize).maximum;
        let current = bytes.or(maximum);
        prlimit(daemon, Resource::Fsize, Rlimit { current, maximum }).expect("the limit is set");
    }

    fn count(&self, table: &str) -> i64 {
        let flags = rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY;
        let store = rusqlite::Connection::open_with_flags(self.database(), flags).unwrap();
        let sql = format!("SELECT COUNT(*) FROM {table}");
        store.query_row(&sql, [], |row| row.get(0)).unwrap()
    }

    /// Lifts the limit and holds the same Finish to one stored artifact with no reservation left and no page sent again.
    async fn hold_to_one_artifact_behind_the_limit(self) {
        self.limit_file_size(None);
        let served = self.finish().await;
        assert_eq!(served["state"], json!({"kind": "available"}), "{served}");
        assert_eq!(served["handle"]["digest"], fixtures::sha256_hex(PAYLOAD));
        assert_eq!(self.count("artifact_ingestion_reservations"), 0);
        assert_eq!(self.count("evidence_meta"), 1);
        self.client.close().await.unwrap();
        self.fixture.shutdown();
    }
}

fn refused() -> Value {
    json!({"kind": "unavailable", "reason": "store_unavailable"})
}

/// A Finish whose first write of the log the limit refuses, its reservation's, answers `unavailable` with
/// `store_unavailable` and keeps the upload. A daemon that drops the upload at a refused commit answers the Finish
/// behind the limit `upload_not_found`.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_finish_whose_reservation_the_limit_refuses_is_served_behind_it_with_no_second_upload() {
    const NAME: &str =
        "a_finish_whose_reservation_the_limit_refuses_is_served_behind_it_with_no_second_upload";
    if !in_a_child_that_ignores_sigxfsz(NAME) {
        return;
    }
    let staged = Staged::start().await;
    let limit = staged.log_length();
    assert!(limit > PAYLOAD.len() as u64, "the payload's own file fits");
    staged.limit_file_size(Some(limit));
    let answer = staged.finish().await;
    assert_eq!(answer["state"], refused(), "{answer}");
    assert_eq!(staged.count("artifact_ingestion_reservations"), 0);
    staged.hold_to_one_artifact_behind_the_limit().await;
}

/// A Finish that the limit refuses behind its reservation answers as one refused at the reservation does and keeps the
/// upload, and the reservation that its cleanup could not remove is gone behind the Finish that is served. The limit
/// rises by one frame of the log for each Finish until one leaves a reservation: the first limit with room for the
/// reservation's commit has room for nothing behind it, so the reference and the cleanup are both refused. The upload
/// is staged ahead of each of these Finishes and not behind the last, so the Finish behind the limit shows what the
/// refused reference kept, also of a daemon that drops the upload at a refused reservation.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_finish_refused_behind_its_reservation_is_served_behind_the_limit_and_leaves_none() {
    const NAME: &str =
        "a_finish_refused_behind_its_reservation_is_served_behind_the_limit_and_leaves_none";
    if !in_a_child_that_ignores_sigxfsz(NAME) {
        return;
    }
    let staged = Staged::start().await;
    let length = staged.log_length();
    let mut frames = 0;
    while staged.count("artifact_ingestion_reservations") == 0 {
        frames += 1;
        assert!(frames <= MOST_FRAMES, "no Finish left a reservation");
        staged.stage().await;
        staged.limit_file_size(Some(length + frames * FRAME_BYTES));
        let answer = staged.finish().await;
        assert_eq!(answer["state"], refused(), "{frames} frames: {answer}");
    }
    staged.hold_to_one_artifact_behind_the_limit().await;
}
