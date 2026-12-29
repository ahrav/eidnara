//! The operator's command `eidnara-host workspace export` and the routed read behind it (`kernel.project.export`,
//! `docs/host-wire-protocol.md`, Section 7.21): what of a workspace its file holds and leaves out, and what is refused.

use std::collections::BTreeSet;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use daemon::attestation_verifier::attest::Identity;
use daemon::dispatch::PreparedOutcome;
use daemon::kernel_route_fixtures::{
    ensure_route_scope, ingest_request, intent, memory_decision_spec, route_identity,
    route_request, sha256_hex,
};
use daemon::memory_reviewer::settlement::accept_selected_proposal;
use host_runtime::{RouteTarget, TargetKind};
use kernel::{
    ArtifactIngestRequest, DecisionSpec, ProposalAction, ProposalTarget, Sensitivity,
    SettlementEffect,
};
use portable_gateway::unmapped_root;
use rusqlite::Connection;
use serde_json::{Value, json};

use super::delete::{bind_as, put};
use super::files::{commit, send_as, start};
use super::route::write;
use super::scene::*;
use super::show::{put_for, stored};
use super::support::direct_host::{FixtureProcess, request_json, wait_for_store};
use super::support::gateway_process::{ended, workspace_command};
use super::support::kernel_daemon::{
    KernelDaemon, SESSION, StartOptions, commit_request, envelope, retire_decision, state_kind,
};
use super::support::memory_reviewer_publish::{
    PROJECT, activate_module_authority, begin_job, kernel_incarnation, now_ms, proposal,
    publish_proposal,
};

const SUBJECT: &str = "workspace-a";
const METHOD: &str = "kernel.project.export";
/// The most revisions that one export carries.
const BOUND: usize = 8192;
const WRITTEN: &str = "eidnara-host workspace: the file holds this workspace's memories and nothing of another; keep it as you keep the data root\n";

/// The terms of two persons as `sha256sum` gives them: `printf 'eidnara.principal.v1\0\0\0\0\0\0\0\5alice'` and
/// `printf 'eidnara.principal.v1\0\0\0\0\0\0\0\3bob'`.
const ALICE: &str = "principal:87e9eb5ef64cbb861e3b6fdc4ccbc203a68960f1c4335dc2bbbed534c7a63fc5";
const BOB: &str = "principal:7ad01cc4f26b8562fec5952d4870a35c1480dc092762e5cfad59019fa360d78b";

/// A status, a standard output and a standard error.
type Ended = (i32, String, String);

/// Runs the command for the memory that `named` names, with `to` as the file's place.
fn export_of(root: &Path, named: &[&str], to: &Path) -> Ended {
    let to = to.to_str().unwrap();
    let args = [named, &["--operator", OPERATOR, "--to", to]].concat();
    ended(workspace_command(root, "export", &args))
}

fn export_in(root: &Path, to: &Path) -> Ended {
    export_of(root, &["--workspace", SUBJECT], to)
}

/// Runs `workspace archive` or `workspace restore`.
fn set(root: &Path, act: &str, named: &[&str]) {
    let args = [named, &["--operator", OPERATOR]].concat();
    let (status, stdout, stderr) = ended(workspace_command(root, act, &args));
    assert_eq!(status, 0, "{act}: {stdout}{stderr}");
}

fn archive(root: &Path) {
    set(root, "archive", &["--workspace", SUBJECT]);
}

fn refused(line: &str) -> Ended {
    let line = format!("eidnara-host workspace: {line}; nothing was written\n");
    (1, String::new(), line)
}

/// The names in the directory `directory`.
fn names(directory: &Path) -> Vec<String> {
    let entries = std::fs::read_dir(directory).unwrap();
    let mut names: Vec<String> = entries
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

fn root_of(state: &tempfile::TempDir) -> PathBuf {
    std::fs::canonicalize(state.path()).expect("the root resolves")
}

/// The file's line for a revision whose words [`insert`] or [`supersede`] made of its own id: the members in the order of
/// the file's form, `replaces` and the two terms only where they are given.
fn line(id: &str, revision: u64, replaces: &str, state: &str, person: &str) -> String {
    let member = |name: &str, value: &str| match value {
        "" => String::new(),
        value => format!(r#""{name}":"{value}","#),
    };
    let own = member("own", person) + &member("author", person);
    let own = own
        .strip_suffix(',')
        .map_or(String::new(), |own| format!(",{own}"));
    let rationale = if revision == 1 {
        prose(&format!("{id}why"), 12)
    } else {
        String::new()
    };
    format!(
        r#"{{"object_id":"{id}","decision_id":"dec-{id}",{}"revision":{revision},"lineage":"eidnara_memory","source_kind":"assistant","category":"DECISION","sensitivity":"normal","summary":"{}","rationale":"{rationale}","state":"{state}"{own}}}"#,
        member("replaces", replaces),
        prose(id, 12),
    )
}

/// The lines of `file` between its first and its last.
fn revisions(file: &str) -> Vec<Value> {
    let lines: Vec<Value> = (file.lines())
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    lines[1..lines.len() - 1].to_vec()
}

/// Seven memories of the workspace, one of them corrected and one corrected and then retired, and four that each of two
/// persons keeps, beside another workspace's. The printed line and the file are compared whole.
///
/// Rejects a copy through Find and Read, which has neither the retired record nor an earlier text and gives each record a
/// new key at revision 1; a file that names a person; and one that takes the rows of every workspace of the root.
#[tokio::test]
async fn an_export_holds_every_record_with_its_keys_and_revisions() {
    let state = tempfile::tempdir().expect("a state root");
    let root = root_of(&state);
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let to = scratch.path().join("memories.jsonl");
    let daemon = start(&root);
    let project = unmapped_root(SUBJECT);
    let ids = |of: &str, count: usize| (0..count).map(|at| format!("{of}{at}")).collect::<Vec<_>>();
    let shared = ids("shared", 7);
    // Rows of one commit stand in the order of their ids, whatever the order in which it wrote them.
    let written = shared.iter().rev().map(|id| insert(id, id)).collect();
    put(&daemon, &project, "shared", written).await;
    put_for(&daemon, &project, "alice", &ids("hers", 4)).await;
    put_for(&daemon, &project, "bob", &ids("his", 4)).await;
    let elsewhere = unmapped_root("workspace-b");
    put(
        &daemon,
        &elsewhere,
        "theirs",
        vec![insert("zebrine0", "zebrine")],
    )
    .await;
    put_for(&daemon, &elsewhere, "alice", &["zebrine1".to_owned()]).await;
    for (key, operation) in [
        (
            "correct",
            supersede("shared0", "corrected", 2, &prose("corrected", 12)),
        ),
        (
            "again",
            supersede("shared1", "retired", 2, &prose("retired", 12)),
        ),
        ("retire", retire_decision("retired")),
    ] {
        put(&daemon, &project, key, vec![operation]).await;
    }
    archive(&root);

    let (status, stdout, stderr) = export_in(&root, &to);
    assert_eq!((status, stderr.as_str()), (0, WRITTEN), "{stdout}");
    let told = r#"{"records":15,"revisions":17,"retired":1,"kept_for_one_person":8,"left_out":{"hidden":0,"disputed":0,"stale":0,"erased":0,"joined":0,"daemon_written":0},"state":"written"}"#;
    assert_eq!(stdout, format!("{told}\n"));

    let mut lines = vec![r#"{"form":"eidnara-workspace-memory","version":1}"#.to_owned()];
    for (at, id) in shared.iter().enumerate() {
        let state = if at < 2 { "corrected" } else { "live" };
        lines.push(line(id, 1, "", state, ""));
    }
    for (of, person) in [("hers", ALICE), ("his", BOB)] {
        lines.extend(ids(of, 4).iter().map(|id| line(id, 1, "", "live", person)));
    }
    lines.push(line("corrected", 2, "shared0", "live", ""));
    lines.push(line("retired", 2, "shared1", "retired", ""));
    let body: String = lines.iter().map(|line| format!("{line}\n")).collect();
    let digest = sha256_hex(body.as_bytes());
    let whole = format!("{body}{{\"lines\":17,\"sha256\":\"{digest}\"}}\n");
    let file = std::fs::read_to_string(&to).unwrap();
    assert_eq!(file, whole);
    assert!(!file.contains("zebrine"), "{file}");
    let mode = std::fs::metadata(&to).unwrap().permissions().mode();
    assert_eq!(mode & 0o7777, 0o600);
    assert_eq!(names(scratch.path()), ["memories.jsonl"]);
    daemon.shutdown();
}

/// A workspace that was never archived and one whose archive has ended are refused alike, and no file is made.
///
/// Rejects a command that exports what a write can still change, and one that takes an archive which has ended for one.
#[tokio::test]
async fn an_export_of_an_open_workspace_is_refused() {
    let state = tempfile::tempdir().expect("a state root");
    let root = root_of(&state);
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let to = scratch.path().join("memories");
    let daemon = start(&root);
    let project = unmapped_root(SUBJECT);
    put(&daemon, &project, "note", vec![insert("note", "note")]).await;
    let open = refused("archive the workspace first");
    assert_eq!(export_in(&root, &to), open);
    archive(&root);
    // A bare name is taken from the working directory.
    let args = [
        "--workspace",
        SUBJECT,
        "--operator",
        OPERATOR,
        "--to",
        "archived",
    ];
    let mut bare = workspace_command(&root, "export", &args);
    bare.current_dir(scratch.path());
    assert_eq!(ended(bare).0, 0);
    set(&root, "restore", &["--workspace", SUBJECT]);
    assert_eq!(export_in(&root, &to), open);
    assert_eq!(names(scratch.path()), ["archived"]);
    daemon.shutdown();
}

/// Each row of both stores stands byte for byte behind two exports and one that is refused, and the two files are equal.
/// The restore behind them changes the Kernel's rows that the same comparison reads.
///
/// Rejects a read that commits, a command that stores that it ran, one that writes over the first file, a file that
/// differs from run to run, and a line that counts a person's revisions in the place of their records.
#[tokio::test]
async fn an_export_changes_no_byte_of_the_store() {
    let state = tempfile::tempdir().expect("a state root");
    let root = root_of(&state);
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let to = scratch.path().join("memories");
    let daemon = start(&root);
    let project = unmapped_root(SUBJECT);
    put(&daemon, &project, "note", vec![insert("note", "note")]).await;
    put_for(&daemon, &project, "alice", &["hers".to_owned()]).await;
    let mut corrected = supersede("hers", "hers2", 2, "hers, corrected");
    corrected["spec"]["principal_only"] = json!(true);
    let request = commit(&project, "correct", vec![corrected]);
    let answer = send_as(&daemon, &project, Some("alice"), request).await;
    assert_eq!(state_kind(&answer), "available", "{answer}");
    archive(&root);
    let before = stored(&root);
    let (status, stdout, stderr) = export_in(&root, &to);
    let told: Value = serde_json::from_str(&stdout).expect(&stderr);
    let counts = ["records", "revisions", "kept_for_one_person"].map(|count| &told[count]);
    assert_eq!((status, counts), (0, [&json!(2), &json!(3), &json!(1)]));
    let first = std::fs::read(&to).unwrap();
    assert_eq!(export_in(&root, &to), refused("the file exists"));
    assert_eq!(std::fs::read(&to).unwrap(), first);
    let beside = scratch.path().join("beside");
    assert_eq!(export_in(&root, &beside).0, 0);
    assert_eq!(std::fs::read(&beside).unwrap(), first);
    assert_eq!(stored(&root), before);
    set(&root, "restore", &["--workspace", SUBJECT]);
    assert_ne!(stored(&root)[0], before[0]);
    daemon.shutdown();
}

/// Writes the memories `row<n>` of the numbers `rows` in groups of 256, each group in one commit.
async fn lay_rows(daemon: &FixtureProcess, rows: std::ops::Range<usize>) {
    let project = unmapped_root(SUBJECT);
    let rows: Vec<Value> = rows
        .map(|at| {
            let spec = spec(&format!("row{at}"), 1, &format!("row {at}"), "");
            json!({"op": "insert_decision", "spec": spec})
        })
        .collect();
    for part in rows.chunks(256) {
        let key = part[0]["spec"]["object_id"].as_str().unwrap();
        put(daemon, &project, key, part.to_vec()).await;
    }
}

/// A file that stands, a link that leads nowhere, a directory that is not there, a line that nobody reads, a workspace of
/// one revision past the bound of rows, one past the bound of bytes and a daemon that is gone: each is refused in its line
/// and leaves the directory as it was. At the bound of rows, beside a memory that is left out, and close under that of
/// bytes the export passes.
///
/// Rejects a write over a file or through a link, a temporary file that stays, a file whose command ends with status 1, a
/// page that is cut at the bound and read as whole, and a bound that counts what is left out.
#[tokio::test]
async fn an_export_that_fails_leaves_no_file() {
    let state = tempfile::tempdir().expect("a state root");
    let root = root_of(&state);
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let place = |name: &str| scratch.path().join(name);
    let daemon = start(&root);
    lay_rows(&daemon, 0..BOUND).await;
    let project = unmapped_root(SUBJECT);
    let rejected = json!({"op": "disposition", "object_id": "beside", "event": "explicit_reject"});
    put(
        &daemon,
        &project,
        "beside",
        vec![insert("beside", "beside")],
    )
    .await;
    put(&daemon, &project, "reject", vec![rejected]).await;
    archive(&root);

    std::fs::write(place("stands"), "kept").unwrap();
    std::os::unix::fs::symlink(place("nowhere"), place("link")).unwrap();
    let stood = names(scratch.path());
    let exists = refused("the file exists");
    assert_eq!(export_in(&root, &place("stands")), exists);
    assert_eq!(export_in(&root, &place("link")), exists);
    assert_eq!(std::fs::read_to_string(place("stands")).unwrap(), "kept");
    let unwritten = refused("export refused with file_not_written");
    assert_eq!(export_in(&root, &place("absent/memories")), unwritten);
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let to = place("unprinted");
    let args = [
        "--workspace",
        SUBJECT,
        "--operator",
        OPERATOR,
        "--to",
        to.to_str().unwrap(),
    ];
    let output = workspace_command(&root, "export", &args)
        .stdout(writer)
        .output()
        .unwrap();
    let unprinted = (
        output.status.code().unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    );
    let (status, _, line) = refused("export refused with line_not_printed");
    assert_eq!(unprinted, (status, line));
    assert_eq!(names(scratch.path()), stood);

    let fits = export_in(&root, &place("fits"));
    let told: Value = serde_json::from_str(&fits.1).expect(&fits.2);
    assert_eq!(
        (&told["records"], &told["left_out"]["hidden"]),
        (&json!(BOUND), &json!(1))
    );
    set(&root, "restore", &["--workspace", SUBJECT]);
    lay_rows(&daemon, BOUND..BOUND + 1).await;
    archive(&root);
    let stood = names(scratch.path());
    let more = "the workspace holds more than one export can carry (8192 revisions at most)";
    assert_eq!(export_in(&root, &place("more")), refused(more));

    let wide = unmapped_root("wide");
    let named = ["--workspace", "wide"];
    for at in 0..17 {
        if at == 16 {
            set(&root, "archive", &named);
            assert_eq!(export_of(&root, &named, &place("light")).0, 0);
            set(&root, "restore", &named);
        }
        let text = "wide ".repeat(100_000);
        let spec = spec(&format!("wide{at}"), 1, &text, "");
        let insert = json!({"op": "insert_decision", "spec": spec});
        put(&daemon, &wide, &format!("wide{at}"), vec![insert]).await;
    }
    set(&root, "archive", &named);
    let stood = [stood, vec!["light".to_owned()]].concat();
    let heavy = "the workspace holds more than one export can carry (8 MiB of revisions at most)";
    let weighed = export_of(&root, &named, &place("heavy"));
    assert_eq!(weighed, refused(heavy));
    daemon.shutdown();
    let unreached = refused("export refused with daemon_unreachable");
    assert_eq!(export_in(&root, &place("unreached")), unreached);
    let left: BTreeSet<_> = names(scratch.path()).into_iter().collect();
    assert_eq!(left, stood.into_iter().collect());
}

/// Has the Memory Reviewer propose a revision of `memory` and accepts it, by the acceptance's own writer: no other commit
/// can store a row under such an id. Returns that id.
async fn accept_revision(daemon: &KernelDaemon, memory: &str) -> String {
    let (kernel, store) = (daemon.store(), daemon.memory_store().unwrap());
    let digest = daemon.project_digest();
    let generation = activate_module_authority(&store, daemon.project());
    let (incarnation, now) = (kernel_incarnation(&kernel), now_ms());
    let begun = begin_job(&kernel, &store, &digest, &incarnation, generation, 1, now);
    let (tip, states) = kernel.object_states(&[memory.to_owned()]).unwrap();
    let state = states[0].clone().unwrap();
    let mut revision = proposal();
    revision.action = ProposalAction::Revise;
    revision.new_text = Some(prose("reviewed", 12));
    revision.target = ProposalTarget::Memory(kernel::CanonicalTarget {
        object_id: memory.to_owned(),
        source_revision: state.object.source_revision,
        known_as_of: tip,
        commit_token: state.latest_change_commit_seq.unwrap(),
    });
    let target = revision.target.clone();
    publish_proposal(
        &kernel,
        &store,
        &digest,
        &incarnation,
        &begun,
        now,
        revision,
    );
    let identity = begun.job.causal_identity;
    let body = json!({"causal_identity": identity});
    let read = daemon
        .call(envelope("review.read", daemon.project(), body))
        .await;
    let reference = serde_json::from_value(read["reference"].clone()).unwrap();
    let receipt = store
        .lookup_memory_reviewer_receipt(PROJECT, &identity)
        .unwrap();
    let memstore = store.memory_reviewer_store_incarnation().unwrap();
    let live = (incarnation.as_str(), memstore.as_str());
    let accepted = accept_selected_proposal(
        &kernel, receipt, live, &identity, "accept", &reference, &target,
    );
    match accepted.map(|accepted| accepted.settlement.effect) {
        Ok(SettlementEffect::Revised { object_id, .. }) => object_id,
        other => panic!("the review's revision was not accepted: {other:?}"),
    }
}

/// An id in which the running scan finds a secret, put together here so that no scan of this file finds one.
fn flagged() -> String {
    ["AKIA", "Q7RSTUVWXYZ23456"].concat()
}

/// Lays what a store of an earlier build can hold and no routed commit of this one writes: two copies of the memory `kept`,
/// of which one has a flagged object id and one a flagged lineage, a flagged second id for `flaggedfirst`, an admission of
/// an earlier policy for `olderpolicy`, one that keeps `auditonly` from the search, and none for `unadmitted`.
fn lay_as_an_older_build(root: &Path) {
    let flagged = flagged();
    let copies = [
        [&flagged, "a-second-id", "eidnara_memory"],
        ["copied", "a-third-id", &flagged],
    ];
    let raw = Connection::open(root.join(KERNEL_STORE)).unwrap();
    for [object_id, decision_id, lineage] in copies {
        let copy = format!(
            "CREATE TEMP TABLE o AS SELECT * FROM object_registry WHERE object_id='kept';
             UPDATE o SET object_id='{object_id}', source_id='{lineage}';
             INSERT INTO object_registry SELECT * FROM o;
             CREATE TEMP TABLE d AS SELECT * FROM decisions WHERE object_id='kept';
             UPDATE d SET object_id='{object_id}', decision_id='{decision_id}';
             INSERT INTO decisions SELECT * FROM d;
             CREATE TEMP TABLE a AS SELECT * FROM admission_decisions WHERE subject_object_id='kept';
             UPDATE a SET subject_object_id='{object_id}', source_id='{lineage}',
                          admission_decision_id=admission_decision_id||'{decision_id}';
             INSERT INTO admission_decisions SELECT * FROM a;
             DROP TABLE o; DROP TABLE d; DROP TABLE a;"
        );
        raw.execute_batch(&copy).unwrap();
    }
    let policy =
        "UPDATE admission_decisions SET policy_revision=0 WHERE subject_object_id='olderpolicy'";
    assert_eq!(raw.execute(policy, []), Ok(1));
    let audited = "UPDATE admission_decisions SET visibility='audit_only' WHERE subject_object_id='auditonly'";
    assert_eq!(raw.execute(audited, []), Ok(1));
    let earlier = "UPDATE decisions SET decision_id=?1 WHERE object_id='flaggedfirst'";
    assert_eq!(raw.execute(earlier, [&flagged]), Ok(1));
    let admission = "DELETE FROM admission_decisions WHERE subject_object_id='unadmitted'";
    assert_eq!(raw.execute(admission, []), Ok(1));
}

/// The operation that gives the memory `id` the word of `event`.
fn mark(id: &str, event: &str) -> Value {
    let mut mark = json!({"op": "disposition", "object_id": id, "event": event});
    if ["mark_disputed", "contradict"].contains(&event) {
        mark["evidence_ref"] = json!({"path": "src/lib.rs", "git_object_id": "a".repeat(40)});
    }
    mark
}

/// One record or more of each kind that is left out, a retired one that was rejected among them, and the three signs of a
/// daemon's own writer: a source kind, an id, which a later correction does not take away, and a lineage. The attestation
/// of a carried memory is counted nowhere, and the record that a merge made and the one that another was folded into are
/// carried under their own keys as first revisions. An erased record that was merged counts as erased. A row that a build
/// of an earlier policy admitted counts as disputed, and one with an id that the running scan flags, or behind an earlier
/// revision with such an id or without an admission, as hidden. Behind its retirement a record still takes the class of the
/// evidence that it cites, and a mark of the commit that retired it counts.
///
/// Rejects a file that holds a text which no read serves or an id that is a secret, one that drops a record in silence, a
/// retired record that is carried whatever hid it, an attestation that stands in the file as a memory of its own, a folded
/// record that stands as an earlier revision of another, and an export that one row of an older build refuses whole.
#[tokio::test]
async fn an_export_leaves_out_and_counts_what_it_cannot_carry() {
    let daemon = KernelDaemon::start_with(StartOptions {
        harness: "cli".to_owned(),
        ..StartOptions::default()
    })
    .await;
    let kinds = [
        "rejected",
        "contradicted",
        "quarantined",
        "retiredone",
        "disputed",
        "stale",
        "erased",
        "one",
        "two",
        "foldee",
        "reviewable",
        "olderpolicy",
        "unadmitted",
        "auditonly",
        "flaggedfirst",
        "markedlast",
        "kept",
    ];
    write(
        &daemon,
        "write",
        kinds.iter().map(|id| insert(id, id)).collect(),
    )
    .await;
    let mut secret = insert("secret", "secret");
    secret["spec"]["sensitivity"] = json!("secret");
    let merged = prose("merged", 12);
    let marks = [
        mark("rejected", "explicit_reject"),
        mark("retiredone", "explicit_reject"),
        mark("contradicted", "contradict"),
        mark("quarantined", "quarantine"),
        mark("disputed", "mark_disputed"),
        mark("stale", "mark_stale"),
    ];
    let merge = ["one", "two"].map(|from| supersede(from, "merged", 2, &merged));
    // It is live when the older memory is folded into it.
    let survivor = json!({"op": "insert_decision", "spec": spec("survivor", 2, "survivor", "")});
    for (key, operations) in [
        ("secret", vec![secret]),
        ("marks", marks.to_vec()),
        ("retire", vec![retire_decision("retiredone")]),
        ("merge", merge.to_vec()),
        ("survivor", vec![survivor]),
        ("fold", vec![supersede("foldee", "survivor", 2, "unused")]),
        ("erase", vec![erase("erased")]),
        ("erase-joined", vec![erase("two")]),
        (
            "admitted",
            vec![supersede(
                "unadmitted",
                "admitted",
                2,
                &prose("admitted", 12),
            )],
        ),
        (
            "cleanhead",
            vec![supersede(
                "flaggedfirst",
                "cleanhead",
                2,
                &prose("cleanhead", 12),
            )],
        ),
        (
            "marked-and-retired",
            vec![
                mark("markedlast", "mark_stale"),
                retire_decision("markedlast"),
            ],
        ),
    ] {
        write(&daemon, key, operations).await;
    }
    let reviewed = accept_revision(&daemon, "reviewable").await;
    let behind = supersede(&reviewed, "behindreview", 9, &prose("behindreview", 12));
    write(&daemon, "behind", vec![behind]).await;
    let evidence = |key: &str, class: Sensitivity| ArtifactIngestRequest {
        domain_id: "memory".to_owned(),
        ..ingest_request(key, b"the bytes that a memory cites", class)
    };
    daemon
        .store()
        .ingest_artifact(evidence("first", Sensitivity::Normal))
        .unwrap();
    let mut cites = insert("cites", "cites");
    let mut ended = insert("citedretired", "citedretired");
    for cites in [&mut cites, &mut ended] {
        cites["spec"]["evidence_id"] = json!("evidence-first");
    }
    write(&daemon, "cite", vec![cites, ended]).await;
    write(&daemon, "end", vec![retire_decision("citedretired")]).await;
    let uncited = supersede("cites", "uncited", 2, &prose("uncited", 12));
    write(&daemon, "uncite", vec![uncited]).await;
    daemon
        .store()
        .ingest_artifact(evidence("again", Sensitivity::Secret))
        .unwrap();
    let attestation = Identity::of("kept", &"a".repeat(40));
    let laid = daemon.store().commit(intent("laid"), |envelope| {
        let (_, scope) = ensure_route_scope(envelope, daemon.project())?;
        let row = |id: &str, source_kind: &str, source_id: &str| DecisionSpec {
            source_kind: source_kind.to_owned(),
            source_id: source_id.to_owned(),
            ..memory_decision_spec(id, &scope, "DECISION", &prose(&id.replace(':', ""), 12))
        };
        envelope.insert_decision(row("created", "memory_reviewer_proposal", "proposal-1"))?;
        envelope.insert_decision(row("failure", "assistant", "tool_failure:4321"))?;
        envelope.insert_decision(row(
            &attestation.object_id,
            "verifier",
            &attestation.source_id,
        ))?;
        Ok(String::new())
    });
    laid.unwrap();
    lay_as_an_older_build(daemon.data_home());
    let kept = payload(daemon.data_home(), "kept");
    let data = daemon.shutdown_keeping_data().await;

    let root = root_of(&data);
    let project = root.join("project");
    let named = [
        "--workspace",
        "any id",
        "--directory",
        project.to_str().unwrap(),
    ];
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let to = scratch.path().join("memories");
    let daemon = start(&root);
    put(
        &daemon,
        &unmapped_root("workspace-b"),
        "open",
        vec![insert("open", "open")],
    )
    .await;
    set(&root, "archive", &named);
    let (status, stdout, stderr) = export_of(&root, &named, &to);
    assert_eq!((status, stderr.as_str()), (0, WRITTEN), "{stdout}");
    let told = r#"{"records":3,"revisions":3,"retired":0,"kept_for_one_person":0,"left_out":{"hidden":12,"disputed":2,"stale":2,"erased":2,"joined":2,"daemon_written":3},"state":"written"}"#;
    assert_eq!(stdout, format!("{told}\n"));
    let file = std::fs::read_to_string(&to).unwrap();
    let carried = revisions(&file);
    let shown: Vec<_> = carried
        .iter()
        .map(|row| (&row["object_id"], &row["summary"]))
        .collect();
    assert_eq!(
        shown,
        [
            (&json!("kept"), &kept["summary"]),
            (&json!("merged"), &json!(merged)),
            (&json!("survivor"), &json!("survivor")),
        ]
    );
    for row in &carried[1..] {
        assert_eq!(
            (&row["revision"], &row["state"]),
            (&json!(2), &json!("live"))
        );
        assert!(row.get("replaces").is_none(), "{file}");
    }
    let left_out = kinds.iter().filter(|kind| **kind != "kept");
    let flagged = flagged();
    let laid = [
        "secret0",
        "admitted0",
        "cleanhead0",
        "citedretired0",
        "cites0",
        "uncited0",
        "reviewed0",
        "behindreview0",
        "created0",
        "failure0",
        "verattest",
        &flagged,
    ];
    for tag in left_out
        .map(|kind| format!("{kind}0"))
        .chain(laid.map(str::to_owned))
    {
        assert!(
            !file.contains(&tag) && !stderr.contains(&tag),
            "{tag} in {file}"
        );
    }
    daemon.shutdown();
}

/// Has `person` type [`CAPTURED`], which becomes a memory of theirs, and [`WAITING`], which stays in the queue.
async fn capture_one_and_leave_one(daemon: &FixtureProcess, project: &Path, person: &str) {
    let client = daemon.client().await;
    let target = RouteTarget {
        module_id: "context".to_owned(),
        kind: TargetKind::ToolProvider,
    };
    let mut identity = route_identity(project, "pi", "typed");
    identity.principal = Some(person.to_owned());
    let route = client
        .open_route(target, identity)
        .await
        .expect("a route opens");
    wait_for_store(&client, route, "typed").await;
    let call = async |method: &str, state: &str, mut body: Value| {
        body["method"] = json!(method);
        body["session_id"] = json!("typed");
        let answer = request_json(&client, route, body).await;
        assert_eq!(answer["state"], state, "{answer}");
        answer
    };
    let typed =
        |id: &str, text: &str| json!({"messages": [{"id": id, "role": "user", "text": text}]});
    call("memory.capture", "accepted", typed("m-1", CAPTURED)).await;
    let work = call("memory.capture.next", "work", json!({})).await;
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let memory = json!({
        "category": "CONFIG_VALUES", "content": CAPTURED, "quote": CAPTURED,
        "speaker": "user", "lifetime": "lasting",
    });
    let message = &prompt["messages"][0]["id"];
    let decisions = json!([{"message_id": message, "memories": [memory]}]);
    let output = json!({"version": 1, "decisions": decisions}).to_string();
    let answer = json!({"lease": work["lease"], "model": work["model"], "output": output});
    call("memory.capture.submit", "processed", answer).await;
    call("memory.capture", "accepted", typed("m-2", WAITING)).await;
    client.close().await.expect("the client closes");
}

const CAPTURED: &str = "The staging deploy port is 4321zq.";
const WAITING: &str = "The waiting message names harbor 8765zq.";

/// The file holds the captured memory and two others and no further line, no word of a hidden memory, of a message that
/// waits or of another workspace. Less the texts of its lines, it is searched for the daemon's key, the ids of another
/// workspace, the root's path, the workspace's id and digest and a person's name in any case. The store holds the waiting
/// message, the name and the secret. A captured memory's text stands whole, with its session and its message, and a secret
/// that an earlier build stored stands masked.
///
/// Rejects a head that says where the file came from, a name in the place of a term, a line that takes a row's scope or
/// commit along, an export of the statement records or of the queue, and a text given out past the running build's scan.
#[tokio::test]
async fn the_file_never_holds_what_it_must_not() {
    let state = tempfile::tempdir().expect("a state root");
    let root = root_of(&state);
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let to = scratch.path().join("memories");
    let daemon = FixtureProcess::start_folding_at(root.clone());
    let project = unmapped_root(SUBJECT);
    capture_one_and_leave_one(&daemon, &project, "Zelda Quill").await;
    let notes = ["note", "older", "rejected"].map(|id| insert(id, id));
    put(&daemon, &project, "notes", notes.to_vec()).await;
    put(
        &daemon,
        &project,
        "reject",
        vec![mark("rejected", "explicit_reject")],
    )
    .await;
    let elsewhere = unmapped_root("workspace-b");
    put(
        &daemon,
        &elsewhere,
        "theirs",
        vec![insert("theirs", "zebrine")],
    )
    .await;
    daemon.shutdown();
    let secret = ["Zx9", "!kq7"].concat();
    let holds = format!("deploy with GPG_PASSPHRASE={secret} set");
    let older = json!({"summary": holds, "rationale": holds});
    let raw = Connection::open(root.join(KERNEL_STORE)).unwrap();
    let sql = "UPDATE decisions SET decision_payload=CAST(?1 AS BLOB),decision_kind=?2 WHERE object_id='older'";
    assert_eq!(raw.execute(sql, [&older.to_string(), &holds]), Ok(1));
    drop(raw);
    let daemon = start(&root);
    put(&daemon, &elsewhere, "open", vec![insert("open", "open")]).await;
    archive(&root);
    let (status, stdout, stderr) = export_in(&root, &to);
    assert_eq!((status, stderr.as_str()), (0, WRITTEN), "{stdout}");
    let file = std::fs::read_to_string(&to).unwrap();

    let rows = revisions(&file);
    let row = |lineage: &str| rows.iter().find(|row| row["lineage"] == lineage).unwrap();
    let captured = row("memory_capture");
    let kept = payload(&root, captured["object_id"].as_str().unwrap());
    assert_eq!(
        [&captured["summary"], &captured["rationale"]],
        [&kept["summary"], &kept["rationale"]]
    );
    let said = captured["rationale"].as_str().unwrap();
    assert!(said.contains("typed") && said.contains("m-1"), "{said}");
    assert_eq!(
        (&captured["own"], captured["own"].as_str().unwrap().len()),
        (&captured["author"], 74)
    );
    let masked = rows.iter().find(|row| row["object_id"] == "older").unwrap();
    for text in ["category", "summary", "rationale"] {
        assert_eq!(
            masked[text], "deploy with GPG_PASSPHRASE=<REDACTED:password> set",
            "{text}"
        );
    }

    let mut held_ids: Vec<_> = rows.iter().map(|row| &row["object_id"]).collect();
    held_ids.retain(|id| *id != &captured["object_id"]);
    assert_eq!(held_ids, [&json!("note"), &json!("older")]);
    assert_eq!(rows.len(), 3);
    for never in ["8765zq", "zebrine", "rejected0"] {
        assert!(!file.contains(never), "{never} in {file}");
    }
    let mut left = file.clone();
    for row in &rows {
        for text in ["summary", "rationale"] {
            left = left.replace(&row[text].to_string(), "\"\"");
        }
    }
    assert!(!left.contains("4321zq") && !left.contains("m-1"), "{left}");
    let published = std::fs::read(root.join("eidnara/run/connection.json")).unwrap();
    let published: Value = serde_json::from_slice(&published).unwrap();
    let key: Vec<u8> = serde_json::from_value(published["key"].clone()).unwrap();
    assert_eq!(key.len(), 32);
    let hex: String = key.iter().map(|byte| format!("{byte:02x}")).collect();
    let digest = sha256_hex(project.as_os_str().as_encoded_bytes());
    let left = left.to_lowercase();
    for never in [
        &hex,
        &published["key"].to_string(),
        &secret.to_lowercase(),
        &digest,
        "zebrine",
        "theirs",
        "workspace-a",
        "workspace-b",
        &root.to_str().unwrap().to_lowercase(),
        "rejected",
        "8765zq",
        "zelda",
        "quill",
        OPERATOR,
        "user-statements",
        "scope",
        "commit_seq",
    ] {
        assert!(!left.contains(never), "{never} in {left}");
        assert!(
            !stdout.contains(&*secret) && !stderr.contains(&*secret),
            "{stdout}{stderr}"
        );
    }
    let held = |needle: &str| super::support::data_files::holding(&root, &[needle])[0].len();
    assert!(held("8765zq") > 0 && held("Zelda Quill") > 0 && held(&secret) > 0);
    daemon.shutdown();
}

/// The routed answer whole, for an open project whose own file turns memory off, on a route that names no principal and on
/// one that names one: a memory corrected twice, one whose admission raised its class, one of the project that alice wrote
/// and one that is kept for bob. A further member, another project's root, a scope with a term that the daemon writes into
/// none and one that names a second project are each answered without a row.
///
/// Rejects a read bound behind the memory switch, one that refuses an open project, one that follows the route's principal,
/// a memory of the project that is handed over as its author's own, a revision that names the record's first in the place
/// of the one before it, and a part of the rows beside a state that is not `available`.
#[tokio::test]
async fn an_export_is_read_through_a_route_whose_memory_is_off() {
    let daemon = KernelDaemon::start_with(StartOptions {
        harness: "cli".to_owned(),
        project_config: Some(json!({"memory": {"enabled": false}})),
        ..StartOptions::default()
    })
    .await;
    let project = daemon.project();
    write(&daemon, "note", vec![insert("note", "note")]).await;
    write(
        &daemon,
        "correct",
        vec![supersede("note", "noted", 2, "as corrected")],
    )
    .await;
    let personal = vec![insert("personal", "personal")];
    let mut request = commit_request(project, "personal", "personal", personal);
    request["asserted_taint_class"] = json!("personal");
    assert_eq!(state_kind(&daemon.call(request).await), "available");
    let alice = bind_as(&daemon, 8, project, "cli", SESSION, Some("alice")).await;
    let bob = bind_as(&daemon, 9, project, "cli", SESSION, Some("bob")).await;
    let mut his = insert("his", "his");
    his["spec"]["principal_only"] = json!(true);
    let written = vec![insert("written", "written")];
    let again = vec![supersede("noted", "again", 3, "as corrected again")];
    for (route, key, operations) in [(alice, "written", written), (bob, "his", vec![his])] {
        let request = commit_request(project, key, key, operations);
        let answer = daemon.call_on(route, request).await;
        assert_eq!(state_kind(&answer), "available", "{answer}");
    }
    write(&daemon, "again", again).await;
    let read = daemon.read("explicit_search", None, None).await;
    assert_eq!((&read["rows"], &read["tip"]), (&json!([]), &json!(0)));

    let ask = route_request(METHOD, SESSION, project);
    let row = |id: &str, revision: i64, [summary, rationale]: [String; 2], state: &str| {
        json!({
            "object_id": id, "decision_id": format!("dec-{id}"), "revision": revision,
            "lineage": "eidnara_memory", "source_kind": "assistant", "category": "DECISION",
            "sensitivity": "normal", "summary": summary, "rationale": rationale, "state": state,
        })
    };
    let first = row(
        "note",
        1,
        [prose("note", 12), prose("notewhy", 12)],
        "corrected",
    );
    let mut second = row(
        "noted",
        2,
        ["as corrected".to_owned(), String::new()],
        "corrected",
    );
    second["replaces"] = json!("note");
    let texts = |id: &str| [prose(id, 12), prose(&format!("{id}why"), 12)];
    let mut third = row("personal", 1, texts("personal"), "live");
    third["sensitivity"] = json!("sensitive");
    let mut hers = row("written", 1, texts("written"), "live");
    hers["author"] = json!(ALICE);
    let mut his = row("his", 1, texts("his"), "live");
    (his["own"], his["author"]) = (json!(BOB), json!(BOB));
    let last = ["as corrected again".to_owned(), String::new()];
    let mut last = row("again", 3, last, "live");
    last["replaces"] = json!("noted");
    let none = json!({"hidden": 0, "disputed": 0, "stale": 0, "erased": 0, "joined": 0, "daemon_written": 0});
    let whole = json!({
        "state": {"kind": "available"}, "rows": [first, second, third, hers, his, last], "left_out": none,
        "archive": {"state": "open"},
    });
    assert_eq!(daemon.call(ask.clone()).await, whole);
    assert_eq!(daemon.call_on(alice, ask.clone()).await, whole);

    let mut further = ask.clone();
    further["ids"] = json!([]);
    let further = daemon.outcome(further).await;
    assert!(
        matches!(&further, PreparedOutcome::Error { code, .. } if *code == "invalid_params"),
        "the member was taken"
    );
    let elsewhere = tempfile::tempdir().unwrap();
    let mismatch = json!({"kind": "invalid", "reason": "project_mismatch"});
    let answer = daemon
        .call(route_request(METHOD, SESSION, elsewhere.path()))
        .await;
    assert_eq!(answer, json!({"state": mismatch}));
    let further = "INSERT INTO scope_term(scope_id,ordinal,dimension,operator,exact_value)
                   SELECT scope_id,2,'branch','exact','main' FROM scope_term WHERE dimension='entity'";
    let raw = Connection::open(daemon.data_home().join(KERNEL_STORE)).unwrap();
    assert_eq!(raw.execute(further, []), Ok(1));
    let damaged = json!({"kind": "unavailable", "reason": "store_unsupported"});
    assert_eq!(daemon.call(ask.clone()).await, json!({"state": damaged}));
    let second =
        "UPDATE scope_term SET dimension='project',exact_value='another' WHERE dimension='branch'";
    assert_eq!(raw.execute(second, []), Ok(1));
    assert_eq!(daemon.call(ask).await, json!({"state": damaged}));
}

/// A wrong argument is a usage error with status 2 that repeats no value; `--to` in the place of another value is a value
/// left out, also for an act that takes none.
///
/// Rejects a parser that takes the operator for given where none is, or that deletes in the name of an option.
#[test]
fn a_wrong_argument_of_export_is_a_usage_error() {
    let root = tempfile::tempdir().expect("a data root");
    let whole = ["--workspace", "zebrine", "--operator", "zebrine"];
    for (args, reason) in [
        (&whole[..2], "workspace export requires --operator"),
        (&whole[..], "workspace export requires --to"),
        (
            &["--workspace", "zebrine", "--operator", "--to", "zebrine"],
            "--operator requires a value",
        ),
        (
            &[
                "--workspace",
                "zebrine",
                "--operator",
                " ",
                "--to",
                "zebrine",
            ],
            "--operator requires 1 to 512 bytes that are not all blank",
        ),
        (
            &["--workspace", "zebrine", "--key", "zebrine"],
            "unknown workspace argument: --key",
        ),
    ] {
        let (status, stdout, stderr) = ended(workspace_command(root.path(), "export", args));
        assert_eq!((status, stdout.as_str()), (2, ""), "{args:?}: {stderr}");
        let said = format!("eidnara-host: {reason}\nusage: eidnara-host <command>\n");
        assert!(stderr.starts_with(&said), "{args:?}: {stderr}");
        assert!(!stderr.contains("zebrine"), "{stderr}");
    }
    let taken = [
        "--workspace",
        "zebrine",
        "--key",
        "zebrine",
        "--operator",
        "--to",
    ];
    let without_key = [&taken[..2], &taken[4..]].concat();
    for (act, args) in [
        ("erase-record", &taken[..]),
        ("delete-memory", &without_key),
    ] {
        let (status, _, stderr) = ended(workspace_command(root.path(), act, args));
        let said = "eidnara-host: --operator requires a value\n";
        assert!(status == 2 && stderr.starts_with(said), "{act}: {stderr}");
    }
}
