//! `workspace export` with no word of a person: the whole workspace with what each person keeps for herself, read by
//! `host.project.export_page` on no route (`docs/host-wire-protocol.md`, Section 7.26). What its file holds line by line
//! stands in `export.rs`.

use std::path::Path;
use std::time::Duration;

use daemon::kernel_route_fixtures::{route_identity, route_request, sha256_hex};
use host_runtime::ProjectPage;
use portable_gateway::unmapped_root;
use serde_json::{Value, json};

use super::delete::put;
use super::export::*;
use super::files::{commit, send_as, start};
use super::import::{NAMED, done, import_in, opened, roots};
use super::scene::*;
use super::show::put_for;
use super::support::direct_host::FixtureProcess;

/// The session of [`send_as`].
const SESSION: &str = "operator";

/// The answer of `daemon` to the page of `project` behind the row and the state `behind`.
async fn page(daemon: &FixtureProcess, project: &Path, behind: Option<(&str, &Value)>) -> Value {
    let (after, of) = behind.map_or(("", ""), |(after, of)| {
        (after, of["snapshot"].as_str().unwrap())
    });
    let asked = ProjectPage {
        project: sha256_hex(project.to_str().unwrap().as_bytes()),
        after: after.to_owned(),
        snapshot: of.to_owned(),
    };
    let client = daemon.client().await;
    let answer = client
        .project_export_page(&asked, Duration::from_secs(60))
        .await;
    client.close().await.expect("the connection closes");
    answer.expect("the host answers")
}

/// What `person`, or a route that names nobody, is answered by `kernel.project.export`: the rows, and the sum of the
/// counts of `left_out`.
async fn own_export(daemon: &FixtureProcess, project: &Path, person: Option<&str>) -> (Value, u64) {
    let request = route_request("kernel.project.export", SESSION, project);
    let mut answer = send_as(daemon, project, person, request).await;
    let left_out = answer["left_out"].as_object().expect("the counts");
    let counted = left_out.values().map(|count| count.as_u64().unwrap()).sum();
    (answer["rows"].take(), counted)
}

/// The code of the error that answers `request` on a route of `person`'s, or of nobody's.
async fn refused_as(
    daemon: &FixtureProcess,
    project: &Path,
    person: Option<&str>,
    request: Value,
) -> String {
    let client = daemon.client().await;
    let target = host_runtime::RouteTarget {
        module_id: "context".to_owned(),
        kind: host_runtime::TargetKind::ToolProvider,
    };
    let mut identity = route_identity(project, "cli", SESSION);
    identity.principal = person.map(str::to_owned);
    let route = client
        .open_route(target, identity)
        .await
        .expect("a route opens");
    let request = request.to_string().into_bytes();
    let answer = client.request(route, request, Default::default()).await;
    client.close().await.expect("the connection closes");
    answer.err().expect("no answer").code().to_owned()
}

/// The file of a workspace with two persons' memories goes into an empty data root with both named, and there each of them
/// reads on her own route the rows that she read before, and a route of a third person or of nobody reads the workspace's
/// alone and counts nothing of the others. An import that names one of them leaves the other's behind and counts them.
///
/// Rejects a file that holds the records of the persons without whose they are, which then are everyone's or nobody's, and
/// an import that gives one person's to another.
#[tokio::test]
async fn a_whole_file_gives_each_person_her_own_in_the_new_place() {
    let roots = roots();
    let daemons = [start(&roots.from), opened(start(&roots.to)).await];
    let project = unmapped_root(SUBJECT);
    lay_fifteen(&daemons[0]).await;
    let hidden = vec![
        insert("hers-hidden", "hidden"),
        mark("hers-hidden", "explicit_reject"),
    ];
    for (key, mut operation) in ["hidden", "reject"].into_iter().zip(hidden) {
        if key == "hidden" {
            operation["spec"]["principal_only"] = json!(true);
        }
        let request = commit(&project, key, vec![operation]);
        let answer = send_as(&daemons[0], &project, Some("alice"), request).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
    }
    let readers = [Some("alice"), Some("bob"), Some("carol"), None];
    let mut before = Vec::new();
    for reader in readers {
        before.push(own_export(&daemons[0], &project, reader).await);
    }
    let held = before
        .iter()
        .map(|(rows, left)| (rows.as_array().unwrap().len(), *left));
    assert_eq!(held.collect::<Vec<_>>(), [(13, 1), (13, 0), (9, 0), (9, 0)]);

    set(&roots.from, "archive", &NAMED);
    let (status, told, said) = export_whole(&roots.from, &NAMED, &roots.file);
    let told: Value = serde_json::from_str(&told).expect("one line");
    assert_eq!((status, said), (0, written_whole(2)));
    assert_eq!(told["left_out"]["hidden"], json!(1));

    let alone = import_in(&roots.to, &roots.file, &["alice=alice", "bob=bob"]);
    assert_eq!(alone, done([15, 17, 8], 0));
    for (reader, (rows, _)) in readers.into_iter().zip(before) {
        let there = own_export(&daemons[1], &project, reader).await;
        assert_eq!(there, (rows, 0), "{reader:?}");
    }
}

/// A whole workspace past one page is asked in two, both of one state: where a person writes a memory of her own between
/// them, or a person's is erased, the second answers the conflict. The command then writes two files and their list. A
/// project of which nothing is stored has one page without a row.
///
/// Rejects a state that is named by the workspace's own rows, also where it holds what is left out of everyone's, whose
/// second page is of another memory than the first without a word, and a read that stops at the first page.
#[tokio::test]
async fn the_pages_of_a_whole_workspace_are_of_one_state_of_everyones_rows() {
    let roots = roots();
    let daemon = start(&roots.from);
    let project = unmapped_root(SUBJECT);
    put(&daemon, &project, "ours", vec![insert("ours", "ours")]).await;
    let hers: Vec<String> = (0..BOUND).map(|at| format!("hers{at:05}")).collect();
    for part in hers.chunks(256) {
        let kept = part.iter().map(|id| {
            let mut own = insert(id, id);
            own["spec"]["principal_only"] = json!(true);
            own
        });
        let request = commit(&project, &part[0], kept.collect());
        let answer = send_as(&daemon, &project, Some("alice"), request).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
    }
    let first = page(&daemon, &project, None).await;
    let rows = first["rows"].as_array().expect("rows");
    assert_eq!((rows.len(), &rows[0]["object_id"]), (BOUND, &json!("ours")));
    assert_eq!(
        (&rows[1]["object_id"], &rows[1]["own"]),
        (&json!(hers[0]), &json!(ALICE))
    );
    let next = first["next"].as_str().expect("a page stands behind");
    assert_eq!(next, hers[BOUND - 2]);
    let second = page(&daemon, &project, Some((next, &first))).await;
    assert_eq!(second["rows"].as_array().map(Vec::len), Some(1));
    assert_eq!(
        (&second["rows"][0]["object_id"], second.get("next")),
        (&json!(hers[BOUND - 1]), None)
    );
    assert_eq!(second["snapshot"], first["snapshot"]);
    // Neither change is one of what a route of nobody's reads.
    let nobodys = own_export(&daemon, &project, None).await;
    let conflict = json!({"state": {"kind": "conflict", "reason": "known_as_of_advanced"}});
    put_for(&daemon, &project, "bob", &["his".to_owned()]).await;
    let moved = page(&daemon, &project, Some((next, &first))).await;
    assert_eq!(moved, conflict);
    let first = page(&daemon, &project, None).await;
    let request = commit(&project, "erase", vec![erase(&hers[7])]);
    let answer = send_as(&daemon, &project, Some("alice"), request).await;
    assert_eq!(erased(&answer)["state"], "done", "{answer}");
    let moved = page(&daemon, &project, Some((next, &first))).await;
    assert_eq!(moved, conflict);
    assert_eq!(own_export(&daemon, &project, None).await, nobodys);

    let open = export_whole(&roots.from, &NAMED, &roots.file);
    assert_eq!(open, refused("archive the workspace first"));
    set(&roots.from, "archive", &NAMED);
    let (status, told, said) = export_whole(&roots.from, &NAMED, &roots.file);
    let told: Value = serde_json::from_str(&told).expect("one line");
    assert_eq!((status, said), (0, written_whole(2)));
    let counts = ["records", "kept_for_one_person", "files"].map(|name| told[name].as_u64());
    assert_eq!(
        counts,
        [BOUND + 1, BOUND, 2].map(|count| Some(count as u64))
    );
    assert_eq!(told["left_out"]["erased"], json!(1));

    let nothing = page(&daemon, Path::new("/made-up/elsewhere"), None).await;
    assert_eq!((&nothing["rows"], nothing.get("next")), (&json!([]), None));
}

/// The operation stands on no route: one that names it, or a page's digest, is refused there, whoever asks.
///
/// Rejects a daemon that answers the operation of the host as a method of a route.
#[tokio::test]
async fn no_route_is_answered_the_whole_export() {
    let roots = roots();
    let daemon = opened(start(&roots.from)).await;
    let project = unmapped_root(SUBJECT);
    put_for(&daemon, &project, "alice", &["hers".to_owned()]).await;
    for reader in [None, Some("bob"), Some("alice")] {
        for method in ["host.project.export_page", "kernel.project.export_page"] {
            let mut request = route_request(method, SESSION, &project);
            request["project"] = json!(sha256_hex(project.to_str().unwrap().as_bytes()));
            (request["after"], request["snapshot"]) = (json!(""), json!(""));
            let code = refused_as(&daemon, &project, reader, request).await;
            assert_eq!(
                code,
                if method.starts_with("host") {
                    "host.unrecognized_request_shape"
                } else {
                    "host.invalid_params"
                }
            );
        }
    }
}
