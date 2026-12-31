//! Whose class governs bytes on a route: the strictest that its own project has given them, under any principal and by
//! any reference, live or ended, and never another project's.

use super::*;

/// One session on one project, with the principal that its route names.
struct Asker<'a> {
    daemon: &'a Daemon,
    route: RouteHandle,
    root: &'a Path,
    session: String,
}

impl<'a> Asker<'a> {
    async fn open(
        daemon: &'a Daemon,
        channel: u16,
        root: &'a Path,
        principal: Option<&str>,
    ) -> Self {
        let (route, session) = (
            RouteHandle { channel, epoch: 1 },
            format!("session-{channel}"),
        );
        let mut identity = route_identity(root, "test", &session);
        identity.principal = principal.map(str::to_owned);
        let bound = daemon.handler.bind(route, identity).await;
        assert!(matches!(bound, BindOutcome::Accept));
        Self {
            daemon,
            route,
            root,
            session,
        }
    }

    async fn call(&self, request: Value) -> Value {
        let answer = self.daemon.call(self.route, request).await;
        assert_state(&answer, "available", None);
        answer
    }

    async fn commit(&self, key: &str, operation: Value) {
        let request = commit_request(self.root, &self.session, key, vec![operation], vec![]);
        self.call(request).await;
    }

    /// Ingests `payload` as the evidence `evidence-{key}` at `class`, and returns its digest.
    async fn ingest(&self, key: &str, payload: &str, class: Class) -> String {
        let bytes = payload.as_bytes();
        let mut begin = ingest_begin_request(self.root, &self.session, key, bytes, 1);
        begin["request"]["asserted_sensitivity"] = json!(class.0);
        begin["request"]["provider_egress"] = json!(class.1);
        self.call(begin).await;
        self.call(ingest_page_request(self.root, &self.session, key, 0, bytes))
            .await;
        self.call(ingest_finish_request(self.root, &self.session, key))
            .await;
        sha256_hex(bytes)
    }

    /// What the route is answered of `digest` under the decision `index`: the egress decision and the batch's verdict,
    /// for `local` and for `remote`.
    async fn asks(&self, index: i64, digest: &str) -> [Value; 4] {
        let object = format!("decision-object-{index}");
        let candidate =
            json!({"object_id": object, "source_revision": index, "artifact_digest": digest});
        let mut answers = [Value::Null, Value::Null, Value::Null, Value::Null];
        for (at, to) in ["local", "remote"].into_iter().enumerate() {
            // Asserted at the strictest class, so no answer is the assertion's.
            let decide = egress_request(self.root, &self.session, digest, to, "secret", &object);
            answers[2 * at] = self.call(decide).await["decision"].take();
            let batch = eligibility_request(self.root, &self.session, to, vec![candidate.clone()]);
            answers[2 * at + 1] = self.call(batch).await["verdicts"][0]["verdict"].take();
        }
        answers
    }
}

/// A sensitivity and a provider permission as an ingest declares them.
type Class = (&'static str, &'static str);

const OPEN: Class = ("normal", "remote_allowed");
const SECRET_CLASS: Class = ("secret", "remote_allowed");
const LOCAL_ONLY: Class = ("normal", "local_only");

/// The answers of [`Asker::asks`] under each of the three.
fn open() -> [Value; 4] {
    [json!("allowed"), json!("ok"), json!("allowed"), json!("ok")]
}

fn secret() -> [Value; 4] {
    let withheld = json!("provider_sensitive");
    [
        refused("secret"),
        withheld.clone(),
        refused("secret"),
        withheld,
    ]
}

fn local_only() -> [Value; 4] {
    let withheld = json!("provider_sensitive");
    [
        json!("allowed"),
        json!("ok"),
        refused("provider_restricted"),
        withheld,
    ]
}

/// In one project a reference of one principal governs the routes of the others and one that names none, also where it is
/// a reference of a record that the daemon keeps for that principal alone. The verdicts that stood in the batch's cache
/// are not served again. The class then stands behind each road by which a route could lower it: another principal's
/// laxer reference, the retirement of the stricter record and its erase, each with a laxer reference behind it. It
/// rejects a fold by the scope of the writer and a verdict that is kept.
#[tokio::test]
async fn a_holder_cannot_lower_its_own_class() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let root = daemon.project.clone();
    let nobody = Asker::open(&daemon, 20, &root, None).await;
    let alice = Asker::open(&daemon, 21, &root, Some("alice")).await;
    let bob = Asker::open(&daemon, 22, &root, Some("bob")).await;
    for (from, class, governed) in [(10, SECRET_CLASS, secret()), (20, LOCAL_ONLY, local_only())] {
        let payload = format!("made-up bytes of one project, case {from}");
        let digest = nobody.ingest(&format!("{from}"), &payload, OPEN).await;
        let shared = citing_decision(from, &format!("evidence-{from}"));
        nobody.commit(&format!("shared-{from}"), shared).await;
        for asker in [&nobody, &bob] {
            assert_eq!(asker.asks(from, &digest).await, open(), "{class:?}");
        }

        let strict = format!("strict-{from}");
        alice.ingest(&strict, &payload, class).await;
        let mut hers = citing_decision(from + 1, &format!("evidence-{strict}"));
        hers["spec"]["principal_only"] = json!(true);
        alice.commit(&strict, hers).await;
        for asker in [&nobody, &bob] {
            assert_eq!(asker.asks(from, &digest).await, governed, "{class:?}");
        }

        let object = format!("decision-object-{}", from + 1);
        let retire = json!({"op": "retire_decision", "object_id": object});
        let erase = json!({"op": "erase_decision", "object_id": object, "operator_id": "test"});
        for (index, ended) in [
            (from + 2, None),
            (from + 3, Some(retire)),
            (from + 4, Some(erase)),
        ] {
            if let Some(operation) = ended {
                alice.commit(&format!("end-{index}"), operation).await;
            }
            bob.ingest(&format!("{index}"), &payload, OPEN).await;
            let later = citing_decision(index, &format!("evidence-{index}"));
            bob.commit(&format!("later-{index}"), later).await;
            for owner in [from, index] {
                let answers = bob.asks(owner, &digest).await;
                assert_eq!(answers, governed, "{class:?}, owner {owner} behind {index}");
            }
        }
    }
    daemon.handler.shutdown().await.unwrap();
}

/// A reference that has ended governs the project's live one where it was the stricter, on each axis. It rejects a fold
/// over live references alone.
#[tokio::test]
async fn an_ended_reference_governs_the_live_one() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    let root = daemon.project.clone();
    let asker = Asker::open(&daemon, 20, &root, None).await;
    for (index, class, governed) in [(1, SECRET_CLASS, secret()), (2, LOCAL_ONLY, local_only())] {
        let payload = format!("made-up bytes under an ended reference, case {index}");
        let ended = format!("ended-{index}");
        asker.ingest(&ended, &payload, class).await;
        let retired = store.commit(intent(&ended), |envelope| {
            envelope.retire_evidence(&format!("evidence-object-{ended}"))?;
            Ok(String::new())
        });
        retired.unwrap();
        let digest = asker.ingest(&format!("live-{index}"), &payload, OPEN).await;
        let live = citing_decision(index, &format!("evidence-live-{index}"));
        asker.commit(&format!("live-{index}"), live).await;
        assert_eq!(asker.asks(index, &digest).await, governed, "{class:?}");

        // The live row can be one that names no holder, onto which no ingest of the project wrote its class.
        let payload = format!("made-up bytes of nobody's live row, case {index}");
        let unnamed = format!("unnamed-{index}");
        let request = ingest_request(&unnamed, payload.as_bytes(), Sensitivity::Normal);
        store.ingest_artifact(request).unwrap();
        let ended = format!("ended-beside-{index}");
        let digest = asker.ingest(&ended, &payload, class).await;
        let retired = store.commit(intent(&ended), |envelope| {
            envelope.retire_evidence(&format!("evidence-object-{ended}"))?;
            Ok(String::new())
        });
        retired.unwrap();
        let index = index + 2;
        let live = citing_decision(index, &format!("evidence-{unnamed}"));
        asker.commit(&unnamed, live).await;
        assert_eq!(asker.asks(index, &digest).await, governed, "{class:?}");
    }
    daemon.handler.shutdown().await.unwrap();
}

/// A verdict that the batch keeps for one project is not served to another for the same candidate and digest, where both
/// hold the bytes. It rejects a cache whose key names no reader.
#[tokio::test]
async fn a_kept_verdict_is_its_own_projects() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let root = daemon.project.clone();
    let other_root = daemon._data.path().join("project-b");
    fs::create_dir_all(&other_root).unwrap();
    let ours = Asker::open(&daemon, 20, &root, None).await;
    let theirs = Asker::open(&daemon, 21, &other_root, None).await;
    let payload = "made-up bytes that two projects hold";
    let digest = ours.ingest("ours", payload, OPEN).await;
    theirs.ingest("theirs", payload, SECRET_CLASS).await;
    let cites = [(&ours, 1, "ours"), (&theirs, 2, "theirs")];
    for (asker, index, key) in cites {
        let decision = citing_decision(index, &format!("evidence-{key}"));
        asker.commit(key, decision).await;
    }
    let judged = async |asker: &Asker<'_>, index: i64, destination: &str| {
        let candidate = json!({
            "object_id": format!("decision-object-{index}"),
            "source_revision": index,
            "artifact_digest": digest,
        });
        let batch = eligibility_request(asker.root, &asker.session, destination, vec![candidate]);
        let answer = asker.call(batch).await;
        answer["verdicts"][0]["verdict"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    // Each decision is asked about by its own project first.
    for (index, asked) in [
        (1, [(&ours, "ok"), (&theirs, "wrong_scope")]),
        (2, [(&theirs, "provider_sensitive"), (&ours, "wrong_scope")]),
    ] {
        for destination in ["local", "remote"] {
            for sent in ["first", "again"] {
                for (asker, verdict) in asked {
                    let judged = judged(asker, index, destination).await;
                    assert_eq!(judged, verdict, "{index} to {destination}, {sent}");
                }
            }
        }
    }
    daemon.handler.shutdown().await.unwrap();
}

/// A memory that the automatic surfaces serve, admitted on an observation of the code, stays on them where another
/// project ingests its bytes under a stricter class, on either axis and at `secret`. It leaves them where its own
/// project's later reference is stricter, as the reviewer's read of a project file is, which declares `sensitive` and
/// local-only. It rejects a fold across holders, and none inside one.
#[tokio::test]
async fn the_automatic_surface_keeps_a_rule_against_another_holders_reference_and_loses_it_to_its_own()
 {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    daemon
        .commit("seed", vec![insert_decision(1)], vec![])
        .await;
    let scope_id = daemon.project_scope_id().await;
    let root = daemon.project.clone();
    let other_root = daemon._data.path().join("project-b");
    fs::create_dir_all(&other_root).unwrap();
    let ours = Asker::open(&daemon, 20, &root, None).await;
    let theirs = Asker::open(&daemon, 21, &other_root, None).await;
    let payload = "made-up bytes behind a rule of one project";
    ours.ingest("rule", payload, OPEN).await;
    let lineage = "verified-lineage";
    let written = store.commit(intent("rule"), |envelope| {
        envelope.insert_observation(code_observation(10, lineage))?;
        let mut spec = store_decision(10, &scope_id, lineage);
        spec.evidence_id = Some("evidence-rule".to_owned());
        envelope.insert_decision(spec)?;
        envelope.record_admission(admission(
            "store-decision-object-10",
            EventKind::CodeObserved,
            Some("observation-object-10"),
            (SourceClass::TrustedLocalCode, TaintClass::CurrentCode),
        ))?;
        Ok(String::new())
    });
    written.unwrap();
    let served = async |surface: &str| {
        let read = daemon.read(surface, None).await;
        assert_state(&read, "available", None);
        object_ids(&read).contains(&"store-decision-object-10".to_owned())
    };
    let surfaces = ["auto_inject", "auto_search"];
    for surface in surfaces {
        assert!(served(surface).await, "{surface}");
    }
    for (key, class) in [
        ("sensitive", ("sensitive", "local_only")),
        ("secret", SECRET_CLASS),
    ] {
        theirs.ingest(key, payload, class).await;
        for surface in surfaces {
            assert!(served(surface).await, "{surface} behind their {key}");
        }
    }
    ours.ingest("file", payload, ("sensitive", "local_only"))
        .await;
    for surface in surfaces {
        assert!(!served(surface).await, "{surface} behind its own");
    }
    assert!(served("explicit_search").await);
    daemon.handler.shutdown().await.unwrap();
}

/// Lays two ways in which a record rests on the evidence `evidence_id`: `decision-3` by its support, and a decision of
/// its own, in the scope `scope_id`, by the observation that admitted it.
fn supported_and_observed(store: &kernel::KernelStore, scope_id: &str, evidence_id: &str) {
    let rests = store.commit(intent("rests"), |envelope| {
        let event = kernel::DecisionEventSpec {
            event_kind: "memory_reviewer_support".to_owned(),
            payload: kernel::DecisionEventPayload {
                summary: "supported".to_owned(),
            },
            evidence_id: Some(evidence_id.to_owned()),
            recorded_at: 1,
        };
        envelope.append_decision_event("decision-3", event)?;
        let lineage = "verified-lineage";
        let mut observed = code_observation(10, lineage);
        observed.evidence_id = Some(evidence_id.to_owned());
        envelope.insert_observation(observed)?;
        envelope.insert_decision(store_decision(10, scope_id, lineage))?;
        envelope.record_admission(admission(
            "store-decision-object-10",
            EventKind::CodeObserved,
            Some("observation-object-10"),
            (SourceClass::TrustedLocalCode, TaintClass::CurrentCode),
        ))?;
        Ok(String::new())
    });
    rests.unwrap();
}

/// A record that an earlier build let rest on another project's evidence is governed by that evidence's class too, in
/// each of the three ways, also where the other project alone makes it stricter later. The project's own reference to
/// the bytes keeps its class, and a record on that one is served. It rejects a view that passes over a cited row for
/// being another project's.
#[tokio::test]
async fn a_record_that_rests_on_another_projects_evidence_follows_its_class() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    let root = daemon.project.clone();
    let other_root = daemon._data.path().join("project-b");
    fs::create_dir_all(&other_root).unwrap();
    let ours = Asker::open(&daemon, 20, &root, None).await;
    let theirs = Asker::open(&daemon, 21, &other_root, None).await;
    let payload = "made-up bytes that both projects hold behind records of one";
    theirs.ingest("theirs", payload, OPEN).await;
    ours.ingest("ours", payload, OPEN).await;
    let own = vec![insert_decision(1), insert_decision(3)];
    assert_state(&daemon.commit("own", own, vec![]).await, "available", None);
    ours.commit("control", citing_decision(4, "evidence-ours"))
        .await;
    let scope_id = daemon.project_scope_id().await;
    let db = rusqlite::Connection::open(store.db_path_for_test()).unwrap();
    let cite = "UPDATE decisions SET evidence_id='evidence-theirs' WHERE decision_id='decision-1'";
    assert_eq!(db.execute(cite, []), Ok(1));
    supported_and_observed(&store, &scope_id, "evidence-theirs");
    let resting = [
        "decision-object-1",
        "decision-object-3",
        "store-decision-object-10",
    ];
    for stricter in [false, true] {
        if stricter {
            theirs.ingest("stricter", payload, SECRET_CLASS).await;
        }
        let listed = object_ids(&daemon.read("explicit_search", None).await);
        assert!(
            listed.contains(&"decision-object-4".to_owned()),
            "{listed:?}"
        );
        for id in resting {
            let mut by_id = read_request(&root, SESSION, "explicit_search", None);
            by_id["object_ids"] = json!([id]);
            let read = object_ids(&daemon.call(daemon.route, by_id).await);
            let served = [listed.contains(&id.to_owned()), !read.is_empty()];
            assert_eq!(served, [!stricter; 2], "{id}, {stricter}");
        }
    }
    let class = "SELECT sensitivity_class FROM evidence_meta WHERE evidence_id='evidence-ours'";
    let class: String = db.query_row(class, [], |row| row.get(0)).unwrap();
    assert_eq!(class, "normal");
    daemon.handler.shutdown().await.unwrap();
}

/// A record is hidden by the class that its own project has given the bytes behind it, also where the evidence that it
/// rests on is a row which the project's ingest does not write: another project's, which a record of an earlier build can
/// cite, laid here by hand, or one that names no holder. That holds for each way in which a record rests on evidence: its
/// own row, its support, and the observation that admitted it. Each record is served ahead of the project's `secret`, and
/// one on other bytes behind it as well. It rejects a view that asks the class of the cited row alone.
#[tokio::test]
async fn a_projects_class_hides_its_record_of_evidence_that_is_not_its_own() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    let root = daemon.project.clone();
    let other_root = daemon._data.path().join("project-b");
    fs::create_dir_all(&other_root).unwrap();
    let ours = Asker::open(&daemon, 20, &root, None).await;
    let theirs = Asker::open(&daemon, 21, &other_root, None).await;
    let payload = "made-up bytes behind records of one project";
    theirs.ingest("theirs", payload, OPEN).await;
    let unnamed = ingest_request("unnamed", payload.as_bytes(), Sensitivity::Normal);
    store.ingest_artifact(unnamed).unwrap();
    let elsewhere = "made-up bytes that the other project alone made secret";
    let unnamed = ingest_request("elsewhere", elsewhere.as_bytes(), Sensitivity::Normal);
    store.ingest_artifact(unnamed).unwrap();
    theirs
        .ingest("theirs-secret", elsewhere, SECRET_CLASS)
        .await;
    let own = (1..=5).map(insert_decision).collect();
    assert_state(&daemon.commit("own", own, vec![]).await, "available", None);
    let scope_id = daemon.project_scope_id().await;
    let db = rusqlite::Connection::open(store.db_path_for_test()).unwrap();
    let cites = [
        (1, "evidence-theirs"),
        (2, "evidence-unnamed"),
        (4, "evidence-elsewhere"),
    ];
    for (index, evidence_id) in cites {
        let cite = "UPDATE decisions SET evidence_id=?1 WHERE object_id=?2";
        let object_id = format!("decision-object-{index}");
        assert_eq!(db.execute(cite, [evidence_id, &object_id]).unwrap(), 1);
    }
    supported_and_observed(&store, &scope_id, "evidence-unnamed");
    let served = async || object_ids(&daemon.read("explicit_search", None).await);
    let all = [1, 2, 3, 4, 5].map(|index| format!("decision-object-{index}"));
    let admitted = "store-decision-object-10".to_owned();
    let before = served().await;
    for id in all.iter().chain([&admitted]) {
        assert!(before.contains(id), "{id} of {before:?}");
    }

    ours.ingest("ours", payload, SECRET_CLASS).await;
    // The two rows of the evidence are no reference of the project's, so they keep their class.
    for id in ["evidence-theirs", "evidence-unnamed"] {
        let class = "SELECT sensitivity_class FROM evidence_meta WHERE evidence_id=?1";
        let class: String = db.query_row(class, [id], |row| row.get(0)).unwrap();
        assert_eq!(class, "normal", "{id}");
    }
    let behind = served().await;
    for id in all[..3].iter().chain([&admitted]) {
        assert!(!behind.contains(id), "{id} of {behind:?}");
        let mut by_id = read_request(&root, SESSION, "explicit_search", None);
        by_id["object_ids"] = json!([id]);
        let read = daemon.call(daemon.route, by_id).await;
        assert!(object_ids(&read).is_empty(), "{id} by its id");
    }
    for id in &all[3..] {
        assert!(behind.contains(id), "{id} of {behind:?}");
    }
    daemon.handler.shutdown().await.unwrap();
}
