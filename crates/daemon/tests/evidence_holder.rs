//! Who holds an evidence row: the project that wrote it, read back from the Kernel (issue #2142).
//!
//! Each project is a directory of its own, and what a test expects of it is the SHA-256 of that directory's canonical
//! bytes. The rows are read from the store's file by the statements below, which share nothing with the Kernel's read.

mod support;

use std::fs::Permissions;
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use daemon::claim_sources::{
    ClaimBlocked, ClaimExclusion, ClaimMaterializer, ClaimSubject, MaterializationEnd,
    MaterializationReport, claim_units,
};
use daemon::dispatch::PreparedOutcome;
use daemon::harness_sources::{
    PublishError, Representation, SourcePublisher, SourceUnit, publish_batch,
    set_before_descriptor_commit_for_test,
};
use daemon::kernel_route_fixtures as fixtures;
use daemon::memory_reviewer::broker::{EvidenceBroker, QuestionTemplate, RunBinding};
use daemon::memory_reviewer::project_text::{InspectionBinding, ProjectText, ProtectedLocations};
use host_runtime::{BindOutcome, CompositeComponent as _, RouteHandle};
use kernel::source_identity::{HARNESSES, OccurrenceClass};
use kernel::{
    ArtifactDeletionIdentity, ArtifactDeletionKind, ArtifactDeletionRequest, ArtifactDestination,
    ArtifactErrorKind, ArtifactGcFault, ArtifactStorageStep, DecisionSpec, EventKind, KernelError,
    KernelStore, MemoryReviewerHoldBinding, ProviderEgress, Sensitivity, SourceClass, TaintClass,
};
use rusqlite::{Connection, OpenFlags};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use support::kernel_daemon::{KernelDaemon, StartOptions};
use support::memory_reviewer_publish::now_ms;
use support::query_route::commit_bounds;

const NOW: i64 = 1_700_000_000_000;
/// The bytes that each writer stores for each project, so that no digest of them tells two rows apart.
const TEXT: &str = "Keep the harbour lights on until the last boat is in.";

/// A row that cites an evidence row.
#[derive(Debug)]
struct Citer {
    kind: String,
    /// The exact `project` term of its scope.
    project: Option<String>,
    commit: i64,
}

/// An evidence row with its commit and that commit's key.
#[derive(Debug)]
struct Row {
    evidence_id: String,
    commit: i64,
    key: String,
    citers: Vec<Citer>,
}

impl Row {
    /// The project that the store names for the row once the commits up to `at` stand: the one its key opens with, or
    /// the one term of the descriptors that cite it.
    fn named_at(&self, at: i64) -> Option<String> {
        let key = self.key.strip_prefix("curcap:").unwrap_or(&self.key);
        let digest = key.split(':').next().unwrap();
        if digest.len() == 64 && digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Some(digest.to_owned());
        }
        // A descriptor behind the row's commit is of the two-commit path alone.
        let last = match self.key.starts_with("source-evidence:") {
            true => at,
            false => self.commit,
        };
        let cited = |citer: &&Citer| citer.kind == "source_descriptor" && citer.commit <= last;
        self.citers.iter().find(cited)?.project.clone()
    }
}

/// A directory that is a project, and the digest it is known by.
struct Project {
    root: PathBuf,
    digest: String,
    channel: u16,
}

struct Fixture {
    daemon: KernelDaemon,
    projects: [Project; 2],
    _config: tempfile::TempDir,
}

fn digest_of(root: &Path) -> String {
    let canonical = std::fs::canonicalize(root).unwrap();
    format!("{:x}", Sha256::digest(canonical.as_os_str().as_bytes()))
}

impl Fixture {
    async fn start() -> Self {
        let config = tempfile::tempdir().unwrap();
        std::fs::create_dir(config.path().join("eidnara")).unwrap();
        std::fs::write(
            config.path().join("eidnara/eidnara.jsonc"),
            r#"{"source_capture": {"enabled": true}}"#,
        )
        .unwrap();
        let daemon = KernelDaemon::start_with(StartOptions {
            harness: "pi".to_owned(),
            config_home: Some(config.path().to_path_buf()),
            ..StartOptions::default()
        })
        .await;
        fixtures::seed_domain(&daemon.store());
        ClaimMaterializer::register(&daemon.store(), NOW).unwrap();
        let project = |name: &str, channel| {
            let root = daemon.data_home().join(name);
            std::fs::create_dir(&root).unwrap();
            std::fs::write(root.join("notes.txt"), TEXT).unwrap();
            let digest = digest_of(&root);
            Project {
                root,
                digest,
                channel,
            }
        };
        let projects = [project("harbour", 21), project("lighthouse", 22)];
        let fixture = Self {
            daemon,
            projects,
            _config: config,
        };
        for project in &fixture.projects {
            fixture.bind(project.channel, &project.root, None).await;
        }
        fixture
    }

    /// Binds a route of a session of its own at `root`, as `principal` where one is given.
    async fn bind(&self, channel: u16, root: &Path, principal: Option<&str>) -> RouteHandle {
        let route = RouteHandle { channel, epoch: 1 };
        let mut identity = fixtures::route_identity(root, "pi", &session(channel));
        identity.principal = principal.map(str::to_owned);
        let bound = self.daemon.handler().bind(route, identity).await;
        assert!(matches!(bound, BindOutcome::Accept), "{}", root.display());
        route
    }

    fn store(&self) -> Arc<KernelStore> {
        self.daemon.store()
    }

    fn db(&self) -> Connection {
        let path = self.store().db_path_for_test().to_path_buf();
        Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap()
    }

    /// The evidence rows that the commits behind `after` wrote.
    fn rows_behind(&self, after: i64) -> Vec<Row> {
        let db = self.db();
        let mut evidence = db
            .prepare(
                "SELECT e.evidence_id,e.created_commit_seq,c.operation_key
                 FROM evidence_meta e JOIN commit_log c ON c.commit_seq=e.created_commit_seq
                 WHERE e.created_commit_seq>?1 ORDER BY e.created_commit_seq,e.evidence_id",
            )
            .unwrap();
        let mut citing = db
            .prepare(
                "SELECT r.kind,t.exact_value,r.at FROM (
                     SELECT observation_kind AS kind,scope_id,created_commit_seq AS at FROM observations WHERE evidence_id=?1
                     UNION ALL SELECT 'decision',scope_id,created_commit_seq FROM decisions WHERE evidence_id=?1
                     UNION ALL SELECT 'admission',NULL,commit_seq FROM admission_decisions WHERE evidence_id=?1
                 ) r LEFT JOIN scope_term t
                   ON t.scope_id=r.scope_id AND t.dimension='project' AND t.operator='exact'
                 ORDER BY r.at,r.kind",
            )
            .unwrap();
        let rows = evidence.query_map([after], |row| {
            let evidence_id: String = row.get(0)?;
            let citers = citing.query_map([&evidence_id], |row| {
                Ok(Citer {
                    kind: row.get(0)?,
                    project: row.get(1)?,
                    commit: row.get(2)?,
                })
            })?;
            Ok(Row {
                citers: citers.collect::<Result<_, _>>()?,
                evidence_id,
                commit: row.get(1)?,
                key: row.get(2)?,
            })
        });
        rows.unwrap().map(Result::unwrap).collect()
    }
}

fn session(channel: u16) -> String {
    format!("session-{channel}")
}

/// The four production writers of evidence, each called as the daemon calls it.
impl Fixture {
    async fn call(&self, route: RouteHandle, request: Value) {
        let answer = self.daemon.call_on(route, request).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
    }

    /// `kernel.artifact.ingest` of [`TEXT`] on `route`, bound at `root`.
    async fn ingest(&self, route: RouteHandle, root: &Path, upload: &str) {
        let (session, text) = (session(route.channel), TEXT.as_bytes());
        for request in [
            fixtures::ingest_begin_request(root, &session, upload, text, 1),
            fixtures::ingest_page_request(root, &session, upload, 0, text),
            fixtures::ingest_finish_request(root, &session, upload),
        ] {
            self.call(route, request).await;
        }
    }

    /// The reviewer's read of `notes.txt` below `root`, under a hold on `anchor`.
    fn review(&self, route: RouteHandle, root: &Path, anchor: &str) {
        let (store, now) = (self.store(), now_ms());
        let sql = "SELECT database_incarnation_id FROM kernel_format_marker";
        let hold = MemoryReviewerHoldBinding {
            project_digest: self
                .daemon
                .handler()
                .project_digest_for_test(route)
                .unwrap(),
            kernel_incarnation: self.db().query_row(sql, [], |row| row.get(0)).unwrap(),
            memstore_incarnation: "m".repeat(32),
            subject: format!("job-{}", route.channel),
            generation: 1,
        };
        let retain_until = now + 60 * 60 * 1_000;
        let held = store
            .acquire_execution_hold(&hold, &[anchor.to_owned()], retain_until)
            .unwrap();
        let run = RunBinding {
            hold: hold.clone(),
            hold_id: held.hold_id,
            destination: ArtifactDestination::Local,
        };
        let mut broker = EvidenceBroker::new(run, QuestionTemplate::ExtractedFacts).unwrap();
        let binding = InspectionBinding {
            hold,
            domain_id: fixtures::DOMAIN.to_owned(),
            scope_id: None,
            retain_until,
        };
        let protected = self.daemon.data_home().join("eidnara");
        let protected = ProtectedLocations::new([protected]).unwrap();
        let mut text = ProjectText::open(root, &protected, binding).unwrap();
        text.read(&store, &mut broker, "notes.txt", None, now)
            .unwrap();
    }

    /// A pass of the route's session whose one user message is [`TEXT`], with the source capture behind its response.
    async fn capture(&self, route: RouteHandle) {
        let session = session(route.channel);
        let row = json!({
            "type": "message",
            "id": format!("{session}-message"),
            "parentId": null,
            "message": {"role": "user", "content": TEXT, "timestamp": NOW},
        });
        let request = json!({
            "method": "transform",
            "kind": "transform",
            "boundary": null,
            "base_revision": "base-1",
            "session_id": session,
            "serializer_profile": "pi",
            "render_config": "holder",
            "native_messages": [row],
            "usage": {"current_total_input_tokens": 100, "context_limit_tokens": 200_000},
        });
        let mut outcome = self.daemon.outcome_on(route, request).await;
        let after = outcome.take_after_response();
        assert!(
            matches!(outcome, PreparedOutcome::Response(_)),
            "{outcome:?}"
        );
        after.expect("a capture behind the response").run();
        let mut polls = 0_u32;
        while !self.daemon.handler().source_capture_report_for_test().1 {
            polls += 1;
            assert!(polls < 100_000, "the capture runs on");
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    fn decide(&self, root: &Path, objects: &[(&str, &str)]) {
        decide(&self.store(), root, TEXT, objects);
    }

    fn run_episode(&self) -> MaterializationReport {
        run_episode(&self.store())
    }

    fn materialize(&self) {
        let report = self.run_episode();
        let reached = matches!(report.end, MaterializationEnd::ReachedTarget);
        assert!(reached && report.published > 0, "{report:?}");
    }
}

/// Commits a decision whose summary is `text` for each of `objects`, which name their domains, under the scope of
/// `root`, all in one commit.
fn decide(store: &KernelStore, root: &Path, text: &str, objects: &[(&str, &str)]) {
    let decided = store.commit(fixtures::intent(objects[0].0), |envelope| {
        let (_, scope) = fixtures::ensure_route_scope(envelope, root)?;
        for (object, domain) in objects {
            fixtures::ensure_domain(envelope, domain)?;
            let spec = fixtures::memory_decision_spec(object, &scope, "PROJECT_RULES", text);
            envelope.insert_decision(DecisionSpec {
                domain_id: (*domain).to_owned(),
                ..spec
            })?;
            let classes = (SourceClass::ExplicitUser, TaintClass::UserExplicit);
            envelope.record_admission(fixtures::admission(
                object,
                EventKind::Other,
                None,
                classes,
            ))?;
        }
        Ok(String::new())
    });
    decided.unwrap();
}

fn run_episode(store: &KernelStore) -> MaterializationReport {
    ClaimMaterializer::new(store, ProviderEgress::LocalOnly)
        .run_episode(commit_bounds(), NOW)
        .unwrap()
}

/// An id of a domain that a decision may stand in and the artifact store refuses, so that a batch with a unit of it is
/// refused and its units are published one at a time.
fn refused_domain() -> String {
    "d".repeat(1025)
}

fn route(project: &Project) -> RouteHandle {
    let channel = project.channel;
    RouteHandle { channel, epoch: 1 }
}

/// The evidence rows that `write` leaves, each held to `project` by the store's rows at every commit from its own to the
/// call's last, and by the Kernel's read.
async fn held(fixture: &Fixture, project: &Project, what: &str, write: impl Future) -> Vec<Row> {
    let before = fixture.daemon.tip();
    write.await;
    let (rows, last) = (fixture.rows_behind(before), fixture.daemon.tip());
    assert!(!rows.is_empty(), "{what} wrote no evidence");
    let (store, digest) = (fixture.store(), Some(project.digest.clone()));
    for row in &rows {
        for commit in row.commit..=last {
            assert_eq!(row.named_at(commit), digest, "{what} at {commit}: {row:?}");
        }
        let holder = store.evidence_holder(&row.evidence_id).unwrap();
        assert_eq!(holder, digest, "{what}: {row:?}");
    }
    rows
}

/// The class of the row `evidence_id` on both axes.
fn class_of(db: &Connection, evidence_id: &str) -> (String, String) {
    let sql =
        "SELECT sensitivity_class,provider_egress_class FROM evidence_meta WHERE evidence_id=?1";
    db.query_row(sql, [evidence_id], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
}

/// Rejects a read by a whole `scope_id`, a `domain_id` or a `source_id`, which name no digest or are equal for both
/// projects, and a materializer that publishes a refused batch's unit in two commits. The second project's earlier
/// reference to the same bytes keeps its class behind each writer of the first, which rejects one that names no holder
/// to the store, whose fold then writes every row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_production_writer_leaves_a_row_whose_holder_is_read_back() {
    let fixture = Fixture::start().await;
    let long = refused_domain();
    let other = &fixture.projects[1];
    fixture.ingest(route(other), &other.root, "early").await;
    let class = |id: &str| class_of(&fixture.db(), id);
    let strict = ("sensitive".to_owned(), "local_only".to_owned());
    for (project, name) in fixture.projects.iter().zip(["a", "b"]) {
        let apart = |what: &str| {
            if name == "a" {
                let open = ("normal".to_owned(), "remote_allowed".to_owned());
                assert_eq!(class("evidence-early"), open, "behind {what}");
            }
        };
        let (route, root) = (route(project), project.root.as_path());
        let upload = format!("upload-{name}");
        let rows = held(&fixture, project, "a route's ingest", async {
            fixture.ingest(route, root, &upload).await;
        });
        let anchor = rows.await.remove(0).evidence_id;
        let review = async { fixture.review(route, root, &anchor) };
        held(&fixture, project, "the reviewer's read", review).await;
        assert_eq!(class(&format!("evidence-{upload}")), strict);
        apart("the reviewer's read");
        held(&fixture, project, "a capture", fixture.capture(route)).await;
        apart("a capture");
        let claim = format!("claim-{name}");
        let batch = async {
            fixture.decide(root, &[(&claim, "memory")]);
            fixture.materialize();
        };
        let rows = held(&fixture, project, "a batch of claims", batch).await;
        apart("a batch of claims");
        // A batch commits both units of the claim together.
        assert_eq!(
            (rows.len(), rows[0].commit),
            (2, rows[1].commit),
            "{rows:?}"
        );
        let [alone, refused] = ["alone", "refused"].map(|which| format!("{which}-{name}"));
        let one_at_a_time = async {
            fixture.decide(root, &[(&alone, "memory"), (&refused, &long)]);
            fixture.materialize();
        };
        let rows = held(&fixture, project, "a claim alone", one_at_a_time).await;
        apart("a claim alone");
        assert_eq!(rows.len(), 2, "{rows:?}");
        assert_ne!(rows[0].commit, rows[1].commit, "{rows:?}");
    }
    // One batch holds a claim of each project, the first of which says one text twice, so that a unit's place in the
    // batch is not its row's place among the new rows, and then a claim under a scope that names no project. The rows
    // stand in one commit, and each reads its own project, or none.
    let before = fixture.daemon.tip();
    let decided = fixture
        .store()
        .commit(fixtures::intent("both"), |envelope| {
            let mut branch = fixtures::project_scope_spec("a-branch", "main");
            branch.terms[0].dimension = "branch".to_owned();
            envelope.insert_scope(branch)?;
            let mut claims = Vec::new();
            for (project, claim) in fixture
                .projects
                .iter()
                .zip([("both-0", TEXT), ("both-1", "")])
            {
                let (_, scope) = fixtures::ensure_route_scope(envelope, &project.root)?;
                claims.push((claim.0, scope, claim.1));
            }
            claims.push(("both-2", "a-branch".to_owned(), ""));
            for (object, scope, rationale) in claims {
                let mut spec =
                    fixtures::memory_decision_spec(object, &scope, "PROJECT_RULES", TEXT);
                spec.payload.rationale = rationale.to_owned();
                envelope.insert_decision(spec)?;
                let classes = (SourceClass::ExplicitUser, TaintClass::UserExplicit);
                let admitted = fixtures::admission(object, EventKind::Other, None, classes);
                envelope.record_admission(admitted)?;
            }
            Ok(String::new())
        });
    decided.unwrap();
    fixture.materialize();
    let rows = fixture.rows_behind(before);
    let together = rows.iter().all(|row| row.commit == rows[0].commit);
    assert!(rows.len() == 6 && together, "{rows:?}");
    let digests = fixture.projects.iter().map(|project| Some(&project.digest));
    for digest in digests.chain([None]) {
        let held = |row: &&Row| {
            let holder = fixture.store().evidence_holder(&row.evidence_id).unwrap();
            holder.as_ref() == digest && row.named_at(row.commit).as_ref() == digest
        };
        assert_eq!(rows.iter().filter(held).count(), 2, "{digest:?}: {rows:?}");
    }
    // Every writer stored the same bytes, for both projects.
    let digests: i64 = fixture
        .db()
        .query_row(
            "SELECT COUNT(DISTINCT artifact_digest) FROM evidence_meta",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(digests, 1);
}

/// Rejects a read by whichever row cites the evidence. The citing row is written in the store itself, as a build ahead
/// of issue #2162 took it: a new record cites no evidence that another project holds.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_citing_row_of_another_project_names_no_holder() {
    let fixture = Fixture::start().await;
    let [first, second] = &fixture.projects;
    let store = fixture.store();
    fixture.ingest(route(first), &first.root, "first").await;
    // A row that no writer named a holder for, so that the citing row alone names a project.
    let unheld = fixtures::ingest_request("unheld", TEXT.as_bytes(), Sensitivity::Normal);
    store.ingest_artifact(unheld).unwrap();
    for (evidence, holder) in [
        ("evidence-first", Some(first.digest.clone())),
        ("evidence-unheld", None),
    ] {
        let object = format!("cites-{evidence}");
        let key = format!("{}:commit:{object}", second.digest);
        let cited = store.commit(fixtures::intent(&key), |envelope| {
            let (_, scope) = fixtures::ensure_route_scope(envelope, &second.root)?;
            fixtures::ensure_domain(envelope, fixtures::MEMORY_DOMAIN)?;
            let summary = "The lights are on.";
            let mut spec = fixtures::memory_decision_spec(&object, &scope, "DECISION", summary);
            spec.evidence_id = Some(evidence.to_owned());
            envelope.insert_decision(spec)?;
            Ok(String::new())
        });
        cited.unwrap();
        let rows = fixture.rows_behind(0);
        let row = rows.iter().find(|row| row.evidence_id == evidence).unwrap();
        let citing = row.citers.iter().find(|citer| citer.kind == "decision");
        assert_eq!(citing.unwrap().project.as_ref(), Some(&second.digest));
        assert_eq!(store.evidence_holder(evidence).unwrap(), holder, "{row:?}");
    }
}

/// Rejects a holder read from the part of a route's key behind the project's digest.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn two_principals_of_one_project_are_one_holder() {
    let fixture = Fixture::start().await;
    let project = &fixture.projects[0];
    fixture
        .ingest(route(project), &project.root, "nobody")
        .await;
    let named = fixture.bind(31, &project.root, Some("ada")).await;
    fixture.ingest(named, &project.root, "ada").await;
    let rows = fixture.rows_behind(0);
    let keys: Vec<&str> = rows.iter().map(|row| row.key.as_str()).collect();
    assert_eq!(keys.len(), 2);
    assert!(
        !keys[0].contains(":principal:") && keys[1].contains(":principal:"),
        "{keys:?}"
    );
    for row in &rows {
        let holder = fixture.store().evidence_holder(&row.evidence_id).unwrap();
        assert_eq!(holder.as_ref(), Some(&project.digest), "{row:?}");
    }
}

/// Rejects a guess for a row whose writer named nobody, the publisher's key read as a holder, and a second evidence row
/// for a unit whose first one was retained alone.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_row_whose_holder_cannot_be_read_says_so() {
    let fixture = Fixture::start().await;
    let (store, project) = (fixture.store(), &fixture.projects[0]);
    let unheld = fixtures::ingest_request("unheld", TEXT.as_bytes(), Sensitivity::Normal);
    store.ingest_artifact(unheld).unwrap();
    assert_eq!(store.evidence_holder("evidence-unheld").unwrap(), None);
    assert_eq!(
        store.evidence_holder("evidence-nobody-wrote").unwrap(),
        None
    );

    // One claim goes through a batch and the other alone, since its commit holds a decision that a batch refuses.
    let long = refused_domain();
    for claims in [
        vec![("batched", "memory")],
        vec![("alone", "memory"), ("refused", &*long)],
    ] {
        fixture.decide(&project.root, &claims);
        let claim = claims[0].0;
        let publish = publisher_of(&store, claim);
        let before = fixture.daemon.tip();
        cut_short(&store, &publish);
        let rows = fixture.rows_behind(before);
        assert_eq!((rows.len(), rows[0].citers.len()), (1, 0), "{rows:?}");
        let retained = rows[0].evidence_id.clone();
        assert_eq!(store.evidence_holder(&retained).unwrap(), None);

        let staged = store.staged_artifacts_for_test();
        fixture.materialize();
        // The retained bytes are cited and not offered to the store again.
        assert_eq!(store.staged_artifacts_for_test() - staged, 1);
        let rows = fixture.rows_behind(before);
        // The claim has two units, and the first of them is the row that was retained alone.
        assert_eq!(rows.len(), 2, "{rows:?}");
        assert_eq!(rows[0].evidence_id, retained);
        assert_eq!(rows[0].named_at(rows[0].commit), None);
        assert_eq!(
            rows[0].named_at(fixture.daemon.tip()).as_ref(),
            Some(&project.digest)
        );
        for row in &rows {
            let holder = store.evidence_holder(&row.evidence_id).unwrap();
            assert_eq!(holder.as_ref(), Some(&project.digest), "{row:?}");
        }
    }

    // An earlier build's publication that reached its second commit.
    fixture.decide(&project.root, &[("earlier", "memory")]);
    let before = fixture.daemon.tip();
    publisher_of(&store, "earlier")();
    let rows = fixture.rows_behind(before);
    assert_eq!(rows[0].named_at(rows[0].commit), None);
    let holder = store.evidence_holder(&rows[0].evidence_id).unwrap();
    assert_eq!(holder.as_ref(), Some(&project.digest));
}

/// Runs `publish` as an earlier build whose process ends between the two commits of the first unit.
fn cut_short(store: &Arc<KernelStore>, publish: impl Fn()) {
    let ends = || panic!("the process ends between the two commits");
    set_before_descriptor_commit_for_test(store, Some(Arc::new(ends)));
    let cut = std::panic::catch_unwind(std::panic::AssertUnwindSafe(publish));
    set_before_descriptor_commit_for_test(store, None);
    assert!(cut.is_err());
}

/// Publishes the units of the decision `object` one at a time, each in two commits.
fn publisher_of(store: &KernelStore, object: &str) -> impl Fn() {
    publisher_as(store, object, ProviderEgress::LocalOnly, None)
}

/// [`publisher_of`] under another egress policy or revision, as another writer may have published them.
fn publisher_as(
    store: &KernelStore,
    object: &str,
    egress: ProviderEgress,
    revision: Option<&str>,
) -> impl Fn() {
    let ids = [object.to_owned()];
    let decisions = store.decisions_for_objects_as_of(&ids, store.tip().unwrap());
    let decision = decisions.unwrap().remove(0);
    let (_, states) = store.object_states(&ids).unwrap();
    let subject = ClaimSubject::from_object(&states[0].as_ref().unwrap().object).unwrap();
    let mut units = claim_units(&subject, &decision).unwrap().units;
    for unit in &mut units {
        unit.revision = revision.map_or(unit.revision.clone(), str::to_owned);
    }
    move || {
        let publisher = SourcePublisher {
            kernel: store,
            domain_id: &subject.domain_id,
            scope_id: decision.scope_id.as_deref(),
            egress,
            sensitivity: subject.sensitivity,
        };
        for unit in &units {
            publisher.publish(unit, NOW).unwrap();
        }
    }
}

/// Rejects a holder taken from the root as a route or a session spells it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_route_whose_root_is_a_spelling_through_a_link_is_one_holder_with_its_capture() {
    let fixture = Fixture::start().await;
    let project = &fixture.projects[0];
    let link = fixture.daemon.data_home().join("by-the-sea");
    symlink(fixture.daemon.data_home(), &link).unwrap();
    let spelled = link.join(project.root.file_name().unwrap());
    let route = fixture.bind(32, &spelled, None).await;
    fixture.ingest(route, &spelled, "linked").await;
    fixture.review(route, &spelled, "evidence-linked");
    fixture.capture(route).await;
    let rows = fixture.rows_behind(0);
    assert_eq!(rows.len(), 3, "{rows:?}");
    for row in &rows {
        let holder = fixture.store().evidence_holder(&row.evidence_id).unwrap();
        assert_eq!(holder.as_ref(), Some(&project.digest), "{row:?}");
    }
}

/// A claim that is refused for good is left out and the next one is published, whatever refused it. Rejects a refusal
/// that the one commit answers as one to be tried again, behind which the consumer passes no later commit, and one that
/// leaves the evidence of an earlier run alone for good.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_claim_refused_for_good_is_passed_and_leaves_no_evidence_alone() {
    let fixture = Fixture::start().await;
    let (store, root) = (fixture.store(), fixture.projects[0].root.as_path());
    // Its bytes were purged.
    let purged = "The harbour master has left.";
    let standing = fixtures::ingest_request("earlier", purged.as_bytes(), Sensitivity::Normal);
    let digest = store.ingest_artifact(standing).unwrap().digest;
    let purge = deletion(digest, ArtifactDeletionKind::Purge);
    store.delete_artifact(purge).unwrap();
    decide(&store, root, purged, &[("purged", "memory")]);
    // Its key holds another request's receipt.
    fixture.decide(root, &[("reused", "memory")]);
    publisher_as(&store, "reused", ProviderEgress::RemoteAllowed, None)();
    // A newer revision of its lineage stands, and an earlier run retained its first unit alone.
    fixture.decide(root, &[("overtaken", "memory")]);
    publisher_as(&store, "overtaken", ProviderEgress::LocalOnly, Some("9"))();
    let before = fixture.daemon.tip();
    cut_short(&store, publisher_of(&store, "overtaken"));
    let retained = fixture.rows_behind(before).remove(0).evidence_id;
    fixture.decide(root, &[("next", "memory")]);

    let report = fixture.run_episode();
    assert!(
        matches!(report.end, MaterializationEnd::ReachedTarget),
        "{report:?}"
    );
    assert_eq!(report.published, 2, "{report:?}");
    let left_out: Vec<&str> = (report.exclusions.iter())
        .filter(|(_, why)| matches!(why, ClaimExclusion::PublicationRefused(_)))
        .map(|(object, _)| object.as_str())
        .collect();
    let refused = ["purged", "reused", "overtaken"].map(|object| [object; 2]);
    assert_eq!(left_out, refused.concat());
    let live = "SELECT invalidated_commit_seq IS NULL FROM evidence_meta WHERE evidence_id=?1";
    let live: bool = (fixture.db())
        .query_row(live, [&retained], |row| row.get(0))
        .unwrap();
    assert!(!live, "{retained} stands with no descriptor");
}

/// A claim over the store `store` of `dir`, which cannot take it now, is refused with the store's own reason, `kind`,
/// which the daemon's log and its search status give, and is published once `lift` has ended what refused it. Rejects a
/// reason that names the batch's error, which is one for all of these.
fn refused_now_and_published_later(
    dir: &tempfile::TempDir,
    store: KernelStore,
    kind: ArtifactErrorKind,
    lift: impl FnOnce(KernelStore) -> KernelStore,
) {
    let root = dir.path().join("harbour");
    std::fs::create_dir(&root).unwrap();
    ClaimMaterializer::register(&store, NOW).unwrap();
    decide(&store, &root, TEXT, &[("claim", "memory")]);
    let before = store.tip().unwrap();
    match run_episode(&store).end {
        MaterializationEnd::Blocked(ClaimBlocked::Publish {
            error: PublishError::Artifact(refused),
            ..
        }) => assert_eq!(refused, kind),
        end => panic!("{end:?}"),
    }
    assert_eq!(store.tip().unwrap(), before);

    let store = lift(store);
    let report = run_episode(&store);
    let reached = matches!(report.end, MaterializationEnd::ReachedTarget);
    assert!(reached && report.published == 2, "{report:?}");
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY;
    let db = Connection::open_with_flags(store.db_path_for_test(), flags).unwrap();
    let mut published = db
        .prepare("SELECT evidence_id FROM evidence_meta WHERE evidence_id GLOB 'srcev:*'")
        .unwrap();
    let published = published.query_map([], |row| row.get(0)).unwrap();
    let published: Vec<String> = published.map(Result::unwrap).collect();
    assert_eq!(published.len(), 2);
    for evidence_id in published {
        let holder = store.evidence_holder(&evidence_id).unwrap();
        assert_eq!(holder, Some(digest_of(&root)));
    }
}

/// [`refused_now_and_published_later`] where `step` of the artifact store fails with `errno`.
fn refused_at(step: ArtifactStorageStep, errno: rustix::io::Errno, kind: ArtifactErrorKind) {
    let dir = tempfile::tempdir().unwrap();
    let store = KernelStore::open(dir.path().join("kernel")).unwrap();
    store.on_storage_step_for_test(step, move || Some(errno.raw_os_error()));
    refused_now_and_published_later(&dir, store, kind, |store| {
        store.on_storage_step_for_test(step, || None);
        store
    });
}

#[test]
fn a_claim_that_finds_no_free_file_descriptor_is_refused_by_that_name_and_published_later() {
    let kind = ArtifactErrorKind::IngestionFailClosed;
    refused_at(
        ArtifactStorageStep::TempCreate,
        rustix::io::Errno::MFILE,
        kind,
    );
}

/// The disk is full where the bytes are written, and then where they are given their place in the store.
#[test]
fn a_claim_that_finds_the_disk_full_is_refused_by_that_name_and_published_later() {
    let kind = ArtifactErrorKind::StorageExhausted;
    for step in [ArtifactStorageStep::TempCreate, ArtifactStorageStep::Rename] {
        refused_at(step, rustix::io::Errno::NOSPC, kind);
    }
}

/// A write of the store that fails for no lack of room closes its ingestion until it is opened again, and the claim that
/// comes behind it is refused by that name. Rejects a closed store named by the batch's error alone.
#[test]
fn a_claim_that_finds_the_ingestion_closed_is_refused_by_that_name_and_published_later() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("kernel");
    let store = KernelStore::open(&path).unwrap();
    let failed = rustix::io::Errno::IO.raw_os_error();
    store.on_storage_step_for_test(ArtifactStorageStep::TempCreate, move || Some(failed));
    let kind = ArtifactErrorKind::IngestionFailClosed;
    refused_now_and_published_later(&dir, store, kind, |store| {
        drop(store);
        KernelStore::open(&path).unwrap()
    });
}

/// Other bytes stand in the store under the digest of the claim's text. Rejects a damaged object named by the batch's
/// error alone.
#[test]
fn a_claim_whose_bytes_stand_damaged_in_the_store_is_refused_by_that_name_and_published_later() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("kernel");
    let store = KernelStore::open(&path).unwrap();
    let digest = format!("{:x}", Sha256::digest(TEXT));
    let shard = path.join("artifacts/objects").join(&digest[..2]);
    let object = shard.join(&digest[2..]);
    std::fs::create_dir_all(&shard).unwrap();
    std::fs::set_permissions(&shard, Permissions::from_mode(0o700)).unwrap();
    std::fs::write(&object, "The harbour lights are out.").unwrap();
    std::fs::set_permissions(&object, Permissions::from_mode(0o600)).unwrap();
    refused_now_and_published_later(&dir, store, ArtifactErrorKind::CorruptObject, |store| {
        drop(store);
        std::fs::remove_file(&object).unwrap();
        KernelStore::open(&path).unwrap()
    });
}

#[test]
fn a_claim_that_finds_the_store_at_its_cap_is_refused_by_that_name_and_published_later() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("kernel");
    let store = KernelStore::open_with_artifact_cap_for_test(&path, 8).unwrap();
    refused_now_and_published_later(&dir, store, ArtifactErrorKind::Capacity, |store| {
        drop(store);
        KernelStore::open(&path).unwrap()
    });
}

#[test]
fn a_claim_whose_bytes_are_being_reclaimed_is_refused_by_that_name_and_published_later() {
    let dir = tempfile::tempdir().unwrap();
    let store = KernelStore::open(dir.path().join("kernel")).unwrap();
    fixtures::seed_domain(&store);
    let ended = fixtures::ingest_request("ended", TEXT.as_bytes(), Sensitivity::Normal);
    let digest = store.ingest_artifact(ended).unwrap().digest;
    store
        .delete_artifact(deletion(digest, ArtifactDeletionKind::Delete))
        .unwrap();
    let past_grace = now_ms() + 16 * 24 * 60 * 60 * 1_000;
    let stopped = store
        .run_staging_maintenance_with_fault_for_test(past_grace, ArtifactGcFault::AfterReclaiming);
    assert!(stopped.is_err());
    let kind = ArtifactErrorKind::ReclaimInProgress;
    refused_now_and_published_later(&dir, store, kind, |store| {
        store.run_staging_maintenance(past_grace).unwrap();
        store
    });
}

/// What refuses the commit of a claim published alone and proves nothing of the claim is named as it is, and the claim is
/// tried again. Rejects the `InvalidInput` that stands for each refusal of a descriptor, and a constraint taken for a
/// reused identity, behind which the claim would be left out for good.
#[test]
fn a_claim_whose_commit_the_store_refuses_says_so_and_is_published_later() {
    let failure = "injected_store_failure()";
    refused_commit("observations", failure, KernelError::Io);
    refused_commit("admission_decisions", failure, KernelError::Io);
    let constraint = "RAISE(ABORT,'a constraint')";
    refused_commit("admission_decisions", constraint, KernelError::Conflict);
}

fn refused_commit(table: &str, refusal: &str, named: KernelError) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("harbour");
    std::fs::create_dir(&root).unwrap();
    let store = KernelStore::open(dir.path().join("kernel")).unwrap();
    ClaimMaterializer::register(&store, NOW).unwrap();
    decide(&store, &root, TEXT, &[("claim", "memory")]);
    let before = store.tip().unwrap();
    let db = Connection::open(store.db_path_for_test()).unwrap();
    db.execute_batch(&format!(
        "CREATE TRIGGER publication_failure BEFORE INSERT ON {table} WHEN NEW.evidence_id IS NOT NULL
         BEGIN SELECT {refusal}; END;"
    ))
    .unwrap();
    let report = run_episode(&store);
    match report.end {
        MaterializationEnd::Blocked(ClaimBlocked::Publish {
            error:
                PublishError::Kernel {
                    error,
                    evidence: None,
                },
            ..
        }) => assert_eq!(error, named, "{table}"),
        end => panic!("{table}: {end:?}"),
    }
    assert_eq!(store.tip().unwrap(), before);
    db.execute_batch("DROP TRIGGER publication_failure")
        .unwrap();
    assert_eq!(run_episode(&store).published, 2);
}

fn deletion(digest: String, kind: ArtifactDeletionKind) -> ArtifactDeletionRequest {
    let purge = |text: &str| (kind == ArtifactDeletionKind::Purge).then(|| text.to_owned());
    ArtifactDeletionRequest {
        intent: fixtures::intent("deletion"),
        identity: ArtifactDeletionIdentity::Digest(digest),
        kind,
        operator_id: purge("operator"),
        target_locator: purge("incident://harbour"),
        reason: purge("left"),
        deleted_at: now_ms(),
    }
}

/// A claim refused for good whose earlier evidence cannot be retired now is tried again, until both have ended. Rejects a
/// claim left out while the evidence of an earlier run stands with no descriptor, which nothing would retire later.
#[test]
fn a_claim_refused_for_good_waits_for_the_end_of_its_retained_evidence() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("harbour");
    std::fs::create_dir(&root).unwrap();
    let store = Arc::new(KernelStore::open(dir.path().join("kernel")).unwrap());
    ClaimMaterializer::register(&store, NOW).unwrap();
    decide(&store, &root, TEXT, &[("claim", "memory")]);
    publisher_as(&store, "claim", ProviderEgress::LocalOnly, Some("9"))();
    cut_short(&store, publisher_of(&store, "claim"));
    let db = Connection::open(store.db_path_for_test()).unwrap();
    db.execute_batch(
        "CREATE TRIGGER retirement_failure BEFORE UPDATE OF invalidated_commit_seq ON evidence_meta
         BEGIN SELECT injected_store_failure(); END;",
    )
    .unwrap();
    let report = run_episode(&store);
    match report.end {
        MaterializationEnd::Blocked(ClaimBlocked::Publish {
            error:
                PublishError::Kernel {
                    error,
                    evidence: Some(evidence),
                },
            ..
        }) => assert_eq!(
            (error, evidence.retired),
            (KernelError::Io, Some(Err(KernelError::Io)))
        ),
        end => panic!("{end:?}"),
    }
    db.execute_batch("DROP TRIGGER retirement_failure").unwrap();
    let report = run_episode(&store);
    assert!(
        matches!(report.end, MaterializationEnd::ReachedTarget),
        "{report:?}"
    );
    let alone =
        "SELECT COUNT(*) FROM evidence_meta e WHERE e.invalidated_commit_seq IS NULL AND NOT EXISTS
                 (SELECT 1 FROM observations o WHERE o.evidence_id=e.evidence_id)";
    let alone: i64 = db.query_row(alone, [], |row| row.get(0)).unwrap();
    assert_eq!(alone, 0);
}

/// A claim refused for good whose earlier evidence another live row cites is left out, and that evidence stays for the
/// row that cites it. Rejects a retirement that a citation refuses taken for one to be tried again, behind which the
/// consumer passes no later commit.
#[test]
fn a_claim_refused_for_good_leaves_the_evidence_that_another_row_cites() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("harbour");
    std::fs::create_dir(&root).unwrap();
    let store = Arc::new(KernelStore::open(dir.path().join("kernel")).unwrap());
    ClaimMaterializer::register(&store, NOW).unwrap();
    decide(&store, &root, TEXT, &[("claim", "memory")]);
    publisher_as(&store, "claim", ProviderEgress::LocalOnly, Some("9"))();
    cut_short(&store, publisher_of(&store, "claim"));
    let db = Connection::open(store.db_path_for_test()).unwrap();
    let retained = "SELECT evidence_id FROM evidence_meta WHERE created_commit_seq=?1";
    let retained: String = db
        .query_row(retained, [store.tip().unwrap()], |row| row.get(0))
        .unwrap();
    let cited = store.commit(fixtures::intent("citer"), |envelope| {
        let (_, scope) = fixtures::ensure_route_scope(envelope, &root)?;
        let spec = fixtures::memory_decision_spec("citer", &scope, "PROJECT_RULES", "Lit.");
        envelope.insert_decision(DecisionSpec {
            evidence_id: Some(retained.clone()),
            ..spec
        })?;
        let classes = (SourceClass::ExplicitUser, TaintClass::UserExplicit);
        envelope.record_admission(fixtures::admission(
            "citer",
            EventKind::Other,
            None,
            classes,
        ))?;
        Ok(String::new())
    });
    cited.unwrap();

    let report = run_episode(&store);
    let reached = matches!(report.end, MaterializationEnd::ReachedTarget);
    assert!(reached && report.published == 2, "{report:?}");
    let refused = ClaimExclusion::PublicationRefused(Representation::DecisionSummary);
    assert!(report.exclusions.contains(&("claim".to_owned(), refused)));
    let live = "SELECT invalidated_commit_seq IS NULL FROM evidence_meta WHERE evidence_id=?1";
    let live: bool = db.query_row(live, [&retained], |row| row.get(0)).unwrap();
    assert!(live, "{retained} was retired under the row that cites it");
}

/// A claim's summary and its rationale are one text, and an earlier run retained the summary's row alone, which was
/// retired since. A batch has the rationale cite that row and is refused; alone, the rationale is published with a row of
/// its own, and the summary alone is left out, as it was before. Rejects a new unit left out for a row that is not its
/// own.
#[test]
fn a_new_unit_beside_a_retired_row_of_equal_text_is_published_with_a_row_of_its_own() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("harbour");
    std::fs::create_dir(&root).unwrap();
    let store = Arc::new(KernelStore::open(dir.path().join("kernel")).unwrap());
    ClaimMaterializer::register(&store, NOW).unwrap();
    let decided = store.commit(fixtures::intent("claim"), |envelope| {
        let (_, scope) = fixtures::ensure_route_scope(envelope, &root)?;
        fixtures::ensure_domain(envelope, "memory")?;
        let mut spec = fixtures::memory_decision_spec("claim", &scope, "PROJECT_RULES", TEXT);
        spec.payload.rationale = TEXT.to_owned();
        envelope.insert_decision(spec)?;
        let classes = (SourceClass::ExplicitUser, TaintClass::UserExplicit);
        envelope.record_admission(fixtures::admission(
            "claim",
            EventKind::Other,
            None,
            classes,
        ))?;
        Ok(String::new())
    });
    decided.unwrap();
    cut_short(&store, publisher_of(&store, "claim"));
    let db = Connection::open(store.db_path_for_test()).unwrap();
    let object = "SELECT object_id FROM evidence_meta";
    let object: String = db.query_row(object, [], |row| row.get(0)).unwrap();
    let retired = store.commit(fixtures::intent("retire"), |envelope| {
        envelope.retire_evidence(&object)?;
        Ok(String::new())
    });
    retired.unwrap();

    let report = run_episode(&store);
    let reached = matches!(report.end, MaterializationEnd::ReachedTarget);
    assert!(reached && report.published == 2, "{report:?}");
    let refused = ClaimExclusion::PublicationRefused(Representation::DecisionSummary);
    assert_eq!(report.exclusions, [("claim".to_owned(), refused)]);
    let mut live = db
        .prepare("SELECT evidence_id FROM evidence_meta WHERE invalidated_commit_seq IS NULL")
        .unwrap();
    let live = live.query_map([], |row| row.get(0)).unwrap();
    let live: Vec<String> = live.map(Result::unwrap).collect();
    assert_eq!(live.len(), 2, "{live:?}");
    for evidence_id in live {
        let holder = store.evidence_holder(&evidence_id).unwrap();
        assert_eq!(holder, Some(digest_of(&root)));
    }
}

/// A release that published a claim in two commits was cut short between them, and its project then declared the same bytes
/// `secret`, by a reference that has ended since. The row that stood alone is read for no project then, and keeps its
/// class. The next pass describes it, which names the project, and the row takes the class that the project gave the
/// bytes: no answer rests on the laxer one. It rejects a descriptor that names a holder and folds nothing.
#[test]
fn a_row_cut_short_takes_its_projects_class_with_its_descriptor() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("harbour");
    std::fs::create_dir(&root).unwrap();
    let store = Arc::new(KernelStore::open(dir.path().join("kernel")).unwrap());
    ClaimMaterializer::register(&store, NOW).unwrap();
    decide(&store, &root, TEXT, &[("claim", "memory")]);
    cut_short(&store, publisher_of(&store, "claim"));
    let db = Connection::open(store.db_path_for_test()).unwrap();
    let sql = "SELECT evidence_id FROM evidence_meta";
    let retained: String = db.query_row(sql, [], |row| row.get(0)).unwrap();
    let left = class_of(&db, &retained);
    assert_ne!(left.0, "secret");

    let project = kernel::ProjectScope::new(&digest_of(&root)).unwrap();
    let mut strict = fixtures::ingest_request("strict", TEXT.as_bytes(), Sensitivity::Secret);
    strict.domain_id = "memory".to_owned();
    strict.intent.operation_key = format!("{}:artifact_ingest:strict", project.digest());
    let handle = store.ingest_artifact_held_by(strict, &project).unwrap();
    let ended = store.commit(fixtures::intent("end"), |envelope| {
        envelope.retire_evidence("evidence-object-strict")?;
        Ok(String::new())
    });
    ended.unwrap();
    assert_eq!(store.evidence_holder(&retained), Ok(None));
    assert_eq!(class_of(&db, &retained), left);

    run_episode(&store);
    let holder = store.evidence_holder(&retained).unwrap();
    assert_eq!(holder.as_deref(), Some(project.digest()));
    assert_eq!(class_of(&db, &retained), ("secret".to_owned(), left.1));
    let facts = store.artifact_egress_facts_for(&project, &handle, ArtifactDestination::Local);
    let secret = kernel::EligibilityDeniedReason::Secret;
    let denied = kernel::ArtifactEligibility::Denied(secret);
    assert_eq!(facts.unwrap().eligibility, denied);
}

/// The message `id` of the project `digest`, whose text is [`TEXT`].
fn message(digest: &str, id: &str) -> SourceUnit {
    let field = |value: &str| value.to_owned();
    SourceUnit {
        class: OccurrenceClass::Messages,
        identity: vec![
            ("project_id", field(digest)),
            ("harness", field(HARNESSES[0])),
            ("session_id", field("session")),
            ("message_id", field(id)),
            ("block_index", field("0")),
        ],
        revision: field("1"),
        representation: Representation::Text,
        text: field(TEXT),
        role: field("user"),
        not_typed: false,
        outcome: None,
    }
}

/// A batch of messages of equal text, of which an earlier run retained the second and the third alone: each is described
/// by its own row, the first by the second's, and no other is written. Then one whose receipt names another row. Rejects an owner taken by its place
/// in the batch, behind which a retained row would have no holder for good, and a receipt that is cited unread.
#[test]
fn a_retained_row_is_cited_by_its_own_unit_wherever_it_stands_in_a_batch() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("harbour");
    std::fs::create_dir(&root).unwrap();
    let store = Arc::new(KernelStore::open(dir.path().join("kernel")).unwrap());
    fixtures::seed_domain(&store);
    let mut scope = String::new();
    let scoped = store.commit(fixtures::intent("scope"), |envelope| {
        scope = fixtures::ensure_route_scope(envelope, &root)?.1;
        Ok(String::new())
    });
    scoped.unwrap();
    let publisher = SourcePublisher {
        kernel: &store,
        domain_id: fixtures::DOMAIN,
        scope_id: Some(&scope),
        egress: ProviderEgress::LocalOnly,
        sensitivity: Sensitivity::Sensitive,
    };
    let digest = digest_of(&root);
    let units = ["fresh", "retained", "also-retained"].map(|id| message(&digest, id));
    for retained in &units[1..] {
        cut_short(&store, || drop(publisher.publish(retained, NOW)));
    }
    let batch = [0, 1, 2].map(|unit| (&publisher, &units[unit]));
    let published = publish_batch(&store, Vec::new(), &batch, NOW, None).unwrap();
    assert_eq!(published[0].evidence_id, published[1].evidence_id);
    assert_ne!(published[1].evidence_id, published[2].evidence_id);
    for retained in &published[1..] {
        let holder = store.evidence_holder(&retained.evidence_id).unwrap();
        assert_eq!(holder, Some(digest.clone()));
    }
    let db = Connection::open(store.db_path_for_test()).unwrap();
    let rows = "SELECT COUNT(*) FROM evidence_meta";
    let rows: i64 = db.query_row(rows, [], |row| row.get(0)).unwrap();
    assert_eq!(rows, 2);

    let damaged = message(&digest, "damaged");
    cut_short(&store, || drop(publisher.publish(&damaged, NOW)));
    let rewritten = "UPDATE operation_receipts SET result_payload=?1
                     WHERE operation_key GLOB 'source-evidence:*' AND commit_seq=?2";
    let changed = db.execute(
        rewritten,
        rusqlite::params![published[0].evidence_id.as_bytes(), store.tip().unwrap()],
    );
    assert_eq!(changed.unwrap(), 1);
    let refused = publish_batch(&store, Vec::new(), &[(&publisher, &damaged)], NOW, None);
    assert_eq!(refused.unwrap_err().error, KernelError::Conflict);
}

/// Rejects a batch that is refused, or named by the unit's identity, where the scope names a set of projects.
#[test]
fn a_message_under_a_scope_of_two_projects_is_published_and_has_no_readable_holder() {
    let dir = tempfile::tempdir().unwrap();
    let store = KernelStore::open(dir.path().join("kernel")).unwrap();
    fixtures::seed_domain(&store);
    let digest = digest_of(dir.path());
    let scoped = store.commit(fixtures::intent("scope"), |envelope| {
        let mut scope = fixtures::project_scope_spec("two", &digest);
        scope.terms[0].operator = "set".to_owned();
        scope.terms[0].exact_value = None;
        scope.terms[0].set_values = Some(vec![digest.clone(), "b".repeat(64)]);
        envelope.insert_scope(scope)?;
        Ok(String::new())
    });
    scoped.unwrap();
    let publisher = SourcePublisher {
        kernel: &store,
        domain_id: fixtures::DOMAIN,
        scope_id: Some("two"),
        egress: ProviderEgress::LocalOnly,
        sensitivity: Sensitivity::Sensitive,
    };
    let unit = message(&digest, "message");
    let published = publish_batch(&store, Vec::new(), &[(&publisher, &unit)], NOW, None);
    let evidence_id = &published.unwrap()[0].evidence_id;
    assert_eq!(store.evidence_holder(evidence_id).unwrap(), None);
}

/// Rejects a claim whose commit stood and was not acknowledged and is then left out, or published twice.
#[test]
fn a_claim_whose_durable_commit_was_not_acknowledged_is_replayed() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("harbour");
    std::fs::create_dir(&root).unwrap();
    let store = KernelStore::open(dir.path().join("kernel")).unwrap();
    ClaimMaterializer::register(&store, NOW).unwrap();
    decide(
        &store,
        &root,
        TEXT,
        &[("claim", "memory"), ("refused", &refused_domain())],
    );
    store.fail_commit_record_writes_for_test(true);
    let report = run_episode(&store);
    let blocked = matches!(report.end, MaterializationEnd::Blocked(_));
    assert!(blocked && report.published == 0, "{report:?}");
    store.fail_commit_record_writes_for_test(false);
    let report = run_episode(&store);
    let reached = matches!(report.end, MaterializationEnd::ReachedTarget);
    assert!(
        reached && (report.published, report.replayed) == (1, 1),
        "{report:?}"
    );
    let db = Connection::open(store.db_path_for_test()).unwrap();
    let rows = "SELECT COUNT(*) FROM evidence_meta";
    let rows: i64 = db.query_row(rows, [], |row| row.get(0)).unwrap();
    assert_eq!(rows, 2);
}

/// Rejects a claim that is refused, or given a guessed holder, where its scope names no project.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_claim_whose_scope_names_no_project_is_published_and_has_no_readable_holder() {
    let fixture = Fixture::start().await;
    let store = fixture.store();
    let placed = store.commit(fixtures::intent("branch"), |envelope| {
        let mut scope = fixtures::project_scope_spec("a-branch", "main");
        scope.terms[0].dimension = "branch".to_owned();
        envelope.insert_scope(scope)?;
        fixtures::ensure_domain(envelope, "memory")?;
        let spec = fixtures::memory_decision_spec("branch", "a-branch", "PROJECT_RULES", TEXT);
        envelope.insert_decision(spec)?;
        let classes = (SourceClass::ExplicitUser, TaintClass::UserExplicit);
        envelope.record_admission(fixtures::admission(
            "branch",
            EventKind::Other,
            None,
            classes,
        ))?;
        Ok(String::new())
    });
    placed.unwrap();
    fixture.materialize();
    let rows = fixture.rows_behind(0);
    assert_eq!(rows.len(), 2, "{rows:?}");
    for row in &rows {
        assert_eq!(store.evidence_holder(&row.evidence_id).unwrap(), None);
    }
}
