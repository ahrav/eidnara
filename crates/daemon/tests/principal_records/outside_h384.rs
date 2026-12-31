//! Outside seat h384 (explore, fields), for no pull request: the audience of a row along the edges of a commit.
//!
//! A security kernel carries a label along every edge by which one object derives from another (Denning's lattice,
//! "no write down"). The kernel store carries its sensitivity class that way: a successor is classed no lower than
//! its predecessor, and a row no lower than the evidence that it cites. This census asks the same of the audience:
//! for each kind of edge that a `kernel.commit` can lay between a row that one named person alone reads and a row
//! of the whole project, what the commit answers and what a second named person is answered afterwards. Each cell
//! is one printed line that begins `H384|`; the test asserts nothing of the open cells, so that the table of the
//! default branch and the table of a prototype come from one program.

use daemon::kernel_route_fixtures::{
    ingest_begin_request, ingest_finish_request, ingest_page_request, intent, memory_decision_spec,
    seed_domain, sha256_hex,
};
use kernel::{AnchorSpec, AnchorValue, Sensitivity};

use super::*;

/// One cell of the table: the edge, who sent, what was sent, and the answer.
fn cell(edge: &str, who: &str, what: &str, answer: &Value) {
    println!("H384|{edge}|{who}|{what}|{answer}");
}

/// `operation` whose new row names `id` under `member`.
fn naming_under(member: &str, id: &str, mut operation: Value) -> Value {
    operation["spec"][member] = json!(id);
    operation
}

fn observation(key: &str, target: &str, kind: &str) -> Value {
    json!({"op": "insert_observation", "spec": {
        "observation_id": format!("o-{key}"), "object_id": format!("oo-{key}"), "domain_id": "memory",
        "observation_kind": "code_present",
        "payload": {"summary": format!("observation {key}"), "classification": "code_present"},
        "observed_at": 1, "source_id": "lineage", "source_revision": 1,
        "dependencies": [{"dependency_object_id": target, "dependency_kind": kind}]}})
}

/// The bytes of the private source of the row `of`.
fn private_bytes(of: &str) -> Vec<u8> {
    format!("h384 private source of {of}: alice typed that she prefers tabs").into_bytes()
}

/// Ingests `payload` on `reader`'s route as the evidence `evidence-<upload>`, in one page, asserted at `class`.
/// Returns the answer of the finish.
async fn ingest_on(reader: &Reader<'_>, upload: &str, payload: &[u8], class: &str) -> Value {
    let mut begin = ingest_begin_request(reader.root, reader.session, upload, payload, 1);
    begin["request"]["asserted_sensitivity"] = json!(class);
    let begun = reader.daemon.call_on(reader.route, begin).await;
    assert_eq!(begun["state"]["kind"], "available", "{upload}: {begun}");
    let page = ingest_page_request(reader.root, reader.session, upload, 0, payload);
    let staged = reader.daemon.call_on(reader.route, page).await;
    assert_eq!(staged["state"]["kind"], "available", "{upload}: {staged}");
    let finish = ingest_finish_request(reader.root, reader.session, upload);
    reader.daemon.call_on(reader.route, finish).await
}

/// Lays down evidence `evidence-<of>` of `class`, which `owner`'s route ingests, an anchor `anchor-<of>` and a live
/// citer `<of>-citer` of both under the scope of the row `of`: what a row that one person alone reads holds beside
/// its text.
async fn lay_private(daemon: &KernelDaemon, owner: &Reader<'_>, of: &str, class: &str) {
    let finished = ingest_on(owner, of, &private_bytes(of), class).await;
    assert_eq!(finished["state"]["kind"], "available", "{of}: {finished}");
    let store = daemon.store();
    let rows = store.decisions_for_objects_as_of(&[of.to_owned()], store.tip().unwrap());
    let scope = rows.unwrap().remove(0).scope_id.unwrap();
    let anchor = AnchorSpec {
        anchor_id: format!("anchor-{of}"),
        object_id: format!("anchor-object-{of}"),
        domain_id: "memory".into(),
        source_kind: "repo".into(),
        source_id: format!("anchor-{of}"),
        source_revision: 1,
        sensitivity: Sensitivity::Normal,
        value: AnchorValue::ReachableFrom {
            oid: "a".repeat(40),
            captures: Vec::new(),
        },
    };
    let mut citer = memory_decision_spec(&format!("{of}-citer"), &scope, "NAMING", "cites");
    citer.evidence_id = Some(format!("evidence-{of}"));
    citer.anchor_id = Some(format!("anchor-{of}"));
    let written = store.commit(intent(&format!("cite-{of}")), |envelope| {
        envelope.insert_anchor(anchor)?;
        envelope.insert_decision(citer)?;
        Ok(String::new())
    });
    written.unwrap();
}

/// What the store holds of `ids`: scope, class, cited evidence, anchor, author and applicability of each live row.
fn stored(daemon: &KernelDaemon, edge: &str, ids: &[&str]) {
    let ids: Vec<String> = ids.iter().map(|id| (*id).to_owned()).collect();
    let rows = daemon
        .store()
        .decisions_for_objects_as_of(&ids, daemon.tip())
        .unwrap();
    for row in rows {
        let scope = row.scope_id.unwrap_or_default();
        let scope = scope.replace(&daemon.project_digest(), "<project>");
        let told = json!({
            "scope": scope, "class": format!("{:?}", row.sensitivity),
            "evidence_id": row.evidence_id, "anchor_id": row.anchor_id,
            "author": row.attribution.author, "applies_to": row.attribution.applies_to,
        });
        cell(edge, "store", &format!("row {}", row.object_id), &told);
    }
}

/// The egress question of `reader` for the private bytes of `of`, held through the row `owner`.
async fn egress(
    reader: &Reader<'_>,
    of: &str,
    owner: &str,
    destination: &str,
    class: &str,
) -> Value {
    let question = json!({
        "artifact_digest": sha256_hex(&private_bytes(of)), "owning_object_id": owner,
        "destination": destination, "asserted_sensitivity": class,
    });
    reader.call("kernel.egress.decide", question).await
}

/// What each second reader is answered about the private bytes of `of` through `owner`, a row that it reads, and
/// whether its own new row may cite them.
async fn second_readers(edge: &str, readers: &[(&str, &Reader<'_>)], of: &str, owner: &str) {
    for (name, reader) in readers {
        for (destination, class) in [("local", "sensitive"), ("remote", "sensitive")] {
            let what = format!("kernel.egress.decide owner={owner} {destination} asserted={class}");
            let answer = egress(reader, of, owner, destination, class).await;
            cell(edge, name, &what, &answer);
        }
        let key = format!("{edge}-{name}-cites");
        let cites = insert(row(&key, 1, "cites it too"));
        let cites = naming_under("evidence_id", &format!("evidence-{of}"), cites);
        let answer = reader.commit(&key, vec![cites]).await;
        let what = format!("kernel.commit insert_decision evidence_id=evidence-{of}");
        cell(edge, name, &what, &answer);
        let key = format!("{edge}-{name}-names");
        let names = insert(row(&key, 1, "names it too"));
        let names = naming_under("anchor_id", &format!("anchor-{of}"), names);
        let answer = reader.commit(&key, vec![names]).await;
        let what = format!("kernel.commit insert_decision anchor_id=anchor-{of}");
        cell(edge, name, &what, &answer);
    }
}

/// The rows of `answer`, a page of `kernel.read`: of each its id, kind, class, scope and what the row says.
fn rows_of(daemon: &KernelDaemon, answer: &Value) -> Value {
    let rows = answer["rows"].as_array().cloned().unwrap_or_default();
    let told = rows.iter().map(|row| {
        let scope = row["scope_id"].as_str().unwrap_or_default();
        json!({
            "object_id": row["object"]["object_id"], "kind": row["object"]["object_kind"],
            "class": row["object"]["sensitivity"],
            "scope": scope.replace(&daemon.project_digest(), "<project>"),
            "visibility": row["visibility"], "disposition": row["disposition"],
            "decision": row["decision"], "observation": row["observation"],
        })
    });
    json!({"state": answer["state"], "rows": told.collect::<Vec<_>>()})
}

/// The census. `hers-<edge>` is a row that alice alone reads, with private evidence and an anchor that a second row
/// of her own cites. `shared-<edge>` is a row of the project that a route with no name wrote, of the memory tool's
/// lineage but for `i3`, whose fold is judged by lineage first otherwise.
#[tokio::test]
async fn outside_h384_the_audience_along_the_edges_of_a_commit() {
    let daemon = KernelDaemon::start().await;
    seed_domain(&daemon.store());
    let alice = Reader::open(&daemon, 21, daemon.project(), "a", Some("alice")).await;
    let bob = Reader::open(&daemon, 22, daemon.project(), "b", Some("bob")).await;
    let none = Reader::open(&daemon, 23, daemon.project(), "n", None).await;
    let second = [("bob", &bob), ("none", &none)];
    for edge in [
        "b0", "e4", "e4s", "e4b", "e4x", "e5", "e6", "e7", "e8", "e8b", "e9", "i1", "i2", "i3",
        "i4", "i5",
    ] {
        let hers = format!("hers-{edge}");
        let own = insert(alone(row(&hers, 1, "alice prefers tabs")));
        alice.committed(&hers, vec![own]).await;
        let class = if edge == "e4s" { "sensitive" } else { "normal" };
        lay_private(&daemon, &alice, &hers, class).await;
        let shared = format!("shared-{edge}");
        let revision = if edge == "i3" { 5 } else { 1 };
        let spec = row(&shared, revision, "the project indents with spaces");
        let spec = if edge == "i3" {
            spec
        } else {
            of_the_tool(spec)
        };
        none.committed(&shared, vec![insert(spec)]).await;
    }

    // B0. Before any edge is laid: what a second reader is answered of her row, its source and its anchor.
    second_readers("b0", &second, "hers-b0", "hers-b0-citer").await;
    for (name, reader) in second {
        let key = format!("b0-{name}-observes");
        let depends = observation(&key, "hers-b0", "cites");
        let answer = reader.commit(&key, vec![depends]).await;
        let what = "kernel.commit insert_observation depends on hers-b0, cites";
        cell("b0", name, what, &answer);
        let answer = reader.read(json!({"object_ids": ["hers-b0", "hers-b0-citer"]}));
        let answer = rows_of(&daemon, &answer.await);
        cell(
            "b0",
            name,
            "kernel.read object_ids=[hers-b0,hers-b0-citer]",
            &answer,
        );
    }
    // Her own second row, written on her route and served to her, cites the same evidence and anchor: what the
    // rule allows today and the floor keeps.
    let own = insert(alone(row(
        "own-b0",
        1,
        "alice keeps the source of her preference",
    )));
    let own = naming_under("evidence_id", "evidence-hers-b0", own);
    let own = naming_under("anchor_id", "anchor-hers-b0", own);
    let answer = alice.commit("own-b0", vec![own]).await;
    let what = "kernel.commit insert_decision (principal_only) evidence_id=evidence-hers-b0 anchor_id=anchor-hers-b0";
    cell("b0", "alice", what, &answer);
    for (name, reader) in [("alice", &alice), ("bob", &bob), ("none", &none)] {
        for destination in ["local", "remote"] {
            let what =
                format!("kernel.egress.decide owner=own-b0 {destination} asserted=sensitive");
            let answer = egress(reader, "hers-b0", "own-b0", destination, "sensitive").await;
            cell("b0", name, &what, &answer);
        }
    }

    // F0. Evidence at its birth: alice's route ingests it, and no row cites it yet when a second reader's row does.
    let born = ingest_on(&alice, "f0", &private_bytes("f0"), "normal").await;
    let told = json!({"state": born["state"]});
    let what = "kernel.artifact.ingest.begin, page and finish of evidence-f0";
    cell("f0", "alice", what, &told);
    for (name, reader) in second {
        let key = format!("f0-{name}-cites");
        let cites = insert(row(&key, 1, "cites it first"));
        let cites = naming_under("evidence_id", "evidence-f0", cites);
        let answer = reader.commit(&key, vec![cites]).await;
        let what = "kernel.commit insert_decision evidence_id=evidence-f0, which no row cites yet";
        cell("f0", name, what, &answer);
        for destination in ["local", "remote"] {
            let what = format!("kernel.egress.decide owner={key} {destination} asserted=sensitive");
            let answer = egress(reader, "f0", &key, destination, "sensitive").await;
            cell("f0", name, &what, &answer);
        }
    }
    let own = insert(alone(row("own-f0", 1, "alice keeps her source")));
    let own = naming_under("evidence_id", "evidence-f0", own);
    let answer = alice.commit("own-f0", vec![own]).await;
    let what = "kernel.commit insert_decision (principal_only) evidence_id=evidence-f0";
    cell("f0", "alice", what, &answer);
    // F1. The control: a route with no name ingests evidence, and a row of the project from alice's route cites it.
    let born = ingest_on(&none, "f1", &private_bytes("f1"), "normal").await;
    let told = json!({"state": born["state"]});
    let what = "kernel.artifact.ingest.begin, page and finish of evidence-f1";
    cell("f1", "none", what, &told);
    let cites = insert(row("f1-alice-cites", 1, "cites the project's evidence"));
    let cites = naming_under("evidence_id", "evidence-f1", cites);
    let answer = alice.commit("f1-alice-cites", vec![cites]).await;
    let what =
        "kernel.commit insert_decision (project) evidence_id=evidence-f1, which no row cites yet";
    cell("f1", "alice", what, &answer);

    // E4. A row of the project, written from alice's route, cites the evidence that her own row alone cited.
    for edge in ["e4", "e4s"] {
        let of = format!("hers-{edge}");
        let public = format!("pub-{edge}");
        let cites = insert(row(&public, 1, "a note for the project"));
        let cites = naming_under("evidence_id", &format!("evidence-{of}"), cites);
        let answer = alice.commit(&public, vec![cites]).await;
        let what = format!("kernel.commit insert_decision (project) evidence_id=evidence-{of}");
        cell(edge, "alice", &what, &answer);
        stored(&daemon, edge, &[&of, &format!("{of}-citer"), &public]);
        second_readers(edge, &second, &of, &public).await;
        for (name, reader) in second {
            let answer = reader.read(json!({"object_ids": [public]})).await;
            let what = format!("kernel.read object_ids=[{public}]");
            cell(edge, name, &what, &rows_of(&daemon, &answer));
        }
    }

    // E4b. The successor of a row of the project, written from her route, cites her private evidence.
    let next = of_the_tool(row("shared-e4b2", 2, "the project indents with spaces"));
    let next = naming_under(
        "evidence_id",
        "evidence-hers-e4b",
        supersede("shared-e4b", next),
    );
    let answer = alice.commit("e4b", vec![next]).await;
    let what =
        "kernel.commit supersede_decision shared-e4b (project) evidence_id=evidence-hers-e4b";
    cell("e4b", "alice", what, &answer);
    second_readers("e4b", &second, "hers-e4b", "shared-e4b2").await;

    // E4x. Taking it back. Her row of the project cites her private evidence, a second reader's row cites it too,
    // and she then erases every row of hers that cited it: the record of the project and her own.
    let public = insert(row("pub-e4x", 1, "a note for the project"));
    let public = naming_under("evidence_id", "evidence-hers-e4x", public);
    let answer = alice.commit("pub-e4x", vec![public]).await;
    let what = "kernel.commit insert_decision (project) evidence_id=evidence-hers-e4x";
    cell("e4x", "alice", what, &answer);
    second_readers("e4x", &second, "hers-e4x", "pub-e4x").await;
    for target in ["pub-e4x", "hers-e4x-citer", "hers-e4x"] {
        let erase = json!({"op": "erase_decision", "object_id": target, "operator_id": "alice"});
        let answer = alice.commit(&format!("erase-{target}"), vec![erase]).await;
        let told = json!({"state": answer["state"], "erase": answer["erase"]});
        let what = format!("kernel.commit erase_decision {target}");
        cell("e4x", "alice", &what, &told);
    }
    for (name, reader) in second {
        let owner = format!("e4x-{name}-cites");
        for destination in ["local", "remote"] {
            let what = format!(
                "behind her erases: kernel.egress.decide owner={owner} {destination} asserted=sensitive"
            );
            let answer = egress(reader, "hers-e4x", &owner, destination, "sensitive").await;
            cell("e4x", name, &what, &answer);
        }
        let key = format!("e4x-{name}-cites-again");
        let cites = insert(row(&key, 1, "cites it once more"));
        let cites = naming_under("evidence_id", "evidence-hers-e4x", cites);
        let answer = reader.commit(&key, vec![cites]).await;
        let what = "behind her erases: kernel.commit insert_decision evidence_id=evidence-hers-e4x";
        cell("e4x", name, what, &answer);
    }

    // E5. A row of the project, written from alice's route, names the anchor that her own row alone named.
    let names = insert(row("pub-e5", 1, "a note for the project"));
    let names = naming_under("anchor_id", "anchor-hers-e5", names);
    let answer = alice.commit("pub-e5", vec![names]).await;
    let what = "kernel.commit insert_decision (project) anchor_id=anchor-hers-e5";
    cell("e5", "alice", what, &answer);
    stored(&daemon, "e5", &["hers-e5", "hers-e5-citer", "pub-e5"]);
    second_readers("e5", &second, "hers-e5", "pub-e5").await;

    // E6. An observation, which a route always writes for the project, depends on the row that she alone reads.
    let kinds = ["cites", "about", "applicability_target", "implements"];
    for kind in kinds {
        let key = format!("e6-{kind}");
        let depends = observation(&key, "hers-e6", kind);
        let answer = alice.commit(&key, vec![depends]).await;
        let what = format!("kernel.commit insert_observation (project) depends on hers-e6, {kind}");
        cell("e6", "alice", &what, &answer);
    }
    for (name, reader) in second {
        let mut ids: Vec<String> = kinds.iter().map(|kind| format!("oo-e6-{kind}")).collect();
        ids.push("hers-e6".to_owned());
        let answer = reader.read(json!({"object_ids": ids})).await;
        let what = "kernel.read object_ids=[oo-e6-cites,oo-e6-about,oo-e6-applicability_target,oo-e6-implements,hers-e6]";
        cell("e6", name, what, &rows_of(&daemon, &answer));
        let whole = answer["rows"][0].to_string();
        let whole = whole.replace(&daemon.project_digest(), "<project>");
        println!("H384|e6|{name}|the first row of that page, whole|{whole}");
        let names_hers = answer.to_string().contains("hers-e6");
        let told = json!({"the page holds the id hers-e6": names_hers});
        cell(
            "e6",
            name,
            "whether the page names the row that she alone reads",
            &told,
        );
    }

    // E7. An observation of the project cites her private evidence and names her anchor.
    let mut cites = observation("e7", "shared-e7", "about");
    cites["spec"]["evidence_id"] = json!("evidence-hers-e7");
    cites["spec"]["anchor_id"] = json!("anchor-hers-e7");
    let answer = alice.commit("e7", vec![cites]).await;
    let what = "kernel.commit insert_observation (project) evidence_id=evidence-hers-e7 anchor_id=anchor-hers-e7";
    cell("e7", "alice", what, &answer);
    second_readers("e7", &second, "hers-e7", "oo-e7").await;

    // E8. Her own word on a row of the project, a mark that holds for everybody, cites her private evidence.
    let mark = json!({
        "op": "disposition", "object_id": "shared-e8", "event": "contradict",
        "evidence_id": "evidence-hers-e8",
    });
    let hers = json!({"source_kind": "user"});
    let answer = alice.commit_with("e8", vec![mark], hers.clone()).await;
    let what = "kernel.commit disposition contradict on shared-e8, source_kind=user, evidence_id=evidence-hers-e8";
    cell("e8", "alice", what, &answer);
    second_readers("e8", &second, "hers-e8", "shared-e8").await;
    for (name, reader) in second {
        let answer = reader.read(json!({"object_ids": ["shared-e8"]})).await;
        let what = "kernel.read object_ids=[shared-e8]";
        cell("e8", name, what, &rows_of(&daemon, &answer));
    }

    // E8b. The same with a mark that leaves the project's row served: a dispute.
    let mark = json!({
        "op": "disposition", "object_id": "shared-e8b", "event": "mark_disputed",
        "evidence_id": "evidence-hers-e8b",
    });
    let answer = alice.commit_with("e8b", vec![mark], hers.clone()).await;
    let what = "kernel.commit disposition mark_disputed on shared-e8b, source_kind=user, evidence_id=evidence-hers-e8b";
    cell("e8b", "alice", what, &answer);
    second_readers("e8b", &second, "hers-e8b", "shared-e8b").await;
    for (name, reader) in second {
        let answer = reader.read(json!({"object_ids": ["shared-e8b"]})).await;
        let what = "kernel.read object_ids=[shared-e8b]";
        cell("e8b", name, what, &rows_of(&daemon, &answer));
    }

    // E9. A mark on a row of the project names her own row as its approval.
    let mark = json!({
        "op": "disposition", "object_id": "shared-e9", "event": "mark_stale",
        "approval_object_id": "hers-e9",
    });
    let answer = alice.commit_with("e9", vec![mark], hers.clone()).await;
    let what = "kernel.commit disposition mark_stale on shared-e9, source_kind=user, approval_object_id=hers-e9";
    cell("e9", "alice", what, &answer);

    // I1. Her agent replaces a row of the project with a successor that she alone reads.
    let hides = alone(of_the_tool(row("shared-i1b", 2, "tabs after all")));
    let answer = alice
        .commit("i1", vec![supersede("shared-i1", hides)])
        .await;
    let what = "kernel.commit supersede_decision shared-i1 by a successor with principal_only";
    cell("i1", "alice", what, &answer);
    // I2. Her own row takes a successor of the project.
    let widens = row("hers-i2b", 2, "everybody uses tabs");
    let answer = alice.commit("i2", vec![supersede("hers-i2", widens)]).await;
    let what = "kernel.commit supersede_decision hers-i2 by a successor of the project";
    cell("i2", "alice", what, &answer);
    // I3. Her own row is folded into a live row of the project.
    let survivor = row("shared-i3", 5, "the project indents with spaces");
    let answer = alice
        .commit("i3", vec![supersede("hers-i3", survivor)])
        .await;
    let what = "kernel.commit supersede_decision hers-i3 folded into the live shared-i3";
    cell("i3", "alice", what, &answer);
    // I4. Her own word marks a row of the project stale: the documented mark that holds for everybody.
    let mark = json!({"op": "disposition", "object_id": "shared-i4", "event": "mark_stale"});
    let answer = alice.commit_with("i4", vec![mark], hers).await;
    let what = "kernel.commit disposition mark_stale on shared-i4, source_kind=user";
    cell("i4", "alice", what, &answer);
    // I5. Her agent retires a row of the project of the memory tool's lineage: documented.
    let answer = alice.commit("i5", vec![retire_decision("shared-i5")]).await;
    cell(
        "i5",
        "alice",
        "kernel.commit retire_decision shared-i5",
        &answer,
    );
    for (name, reader) in second {
        let ids = json!([
            "shared-i1",
            "hers-i2b",
            "shared-i3",
            "shared-i4",
            "shared-i5"
        ]);
        let answer = reader.read(json!({"object_ids": ids})).await;
        let what = "kernel.read object_ids=[shared-i1,hers-i2b,shared-i3,shared-i4,shared-i5]";
        cell("i", name, what, &rows_of(&daemon, &answer));
    }
    daemon.shutdown().await;
}

/// A measurement, for the research files alone: the wall time of a commit from a route that names a person, of a
/// row of the project that cites evidence which a row of the project already cites, so that the default branch and
/// the floor both take it. Prints one line of the median and the mean of `COMMITS` commits.
#[tokio::test]
#[ignore = "a measurement of the outside seat h384; run it by name with --ignored"]
async fn outside_h384_the_time_of_a_citing_commit() {
    const COMMITS: usize = 400;
    let daemon = KernelDaemon::start().await;
    seed_domain(&daemon.store());
    let alice = Reader::open(&daemon, 21, daemon.project(), "a", Some("alice")).await;
    let none = Reader::open(&daemon, 23, daemon.project(), "n", None).await;
    let shared = insert(of_the_tool(row(
        "shared-t",
        1,
        "the project indents with spaces",
    )));
    none.committed("shared-t", vec![shared]).await;
    lay_private(&daemon, &none, "shared-t", "normal").await;
    let mut micros = Vec::with_capacity(COMMITS);
    for index in 0..COMMITS {
        let key = format!("t-{index}");
        let cites = insert(row(&key, 1, "a note for the project"));
        let cites = naming_under("evidence_id", "evidence-shared-t", cites);
        let cites = naming_under("anchor_id", "anchor-shared-t", cites);
        let started = std::time::Instant::now();
        let answer = alice.commit(&key, vec![cites]).await;
        micros.push(started.elapsed().as_micros());
        assert_eq!(answer["state"]["kind"], "available", "{key}: {answer}");
    }
    micros.sort_unstable();
    let mean = micros.iter().sum::<u128>() / micros.len() as u128;
    let floor = std::env::var("EIDNARA_H384_FLOOR").unwrap_or_else(|_| "unset".to_owned());
    println!(
        "H384T|floor={floor}|commits={COMMITS}|median_us={}|mean_us={mean}|p90_us={}",
        micros[COMMITS / 2],
        micros[COMMITS * 9 / 10]
    );
    daemon.shutdown().await;
}
