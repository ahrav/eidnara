use std::collections::BTreeSet;

use portable_contract::BindRequest;
use portable_gateway::{SeedMemory, SeedStanding, SeedStatement, internal_session, unmapped_root};
use serde_json::{Value, json};

use super::cited::{DAEMON_USER_READS_THE_KEY, HOST_CLOSES_THE_INPUT, HOST_SENDS_BIND};
use super::harness::{
    KERNEL_STORE, Site, Table, Who, assert_missing, attribution, content, ended, found, keys,
    real_build, set,
};
use super::support::gateway_process::{find, handle_of, read};

const NAMES: [&str; 11] = [
    "5.1", "5.2", "5.3", "5.4", "5.5", "5.6", "5.7", "5.8", "5.9", "5.10", "5.11",
];

/// The root of the unmapped workspace `team-x`: `printf 'eidnara.portable.workspace.v1\0team-x' | sha256sum`. It is
/// worked out apart from the gateway library's `unmapped_root`, so that the note which `finds_nothing` writes for 5.8
/// stands where the workspace's id puts it.
const TEAM_X_ROOT: &str =
    "/proc/eidnara-workspace/./9007705d7a31f6894f12291cb60a7a9c1b44a0c3b12b71b9d210292679282ce4";

/// Case 5. A host says "revoked" by a line that ends the member's binding, or by ending the member's gateway, and sends no
/// further Bind for them. A line written ahead of the gateway's end is still answered, and no part below the host holds
/// the membership, so any Bind of the workspace's id is bound again.
#[tokio::test]
async fn case5_a_revoked_membership() {
    let site = Site::start().await;
    let mut table = Table::of("5", "a revoked membership", &NAMES);
    let (alice, bob) = (Who::new("team-x", "alice"), Who::new("team-x", "bob"));
    let said = "bob set the staging password rotation to ninety days";
    let rota = site.write(&bob, "rota", said).await;
    let note = set(&[&rota]);

    let mut his = site.gateway(1).await;
    let bind = BindRequest {
        versions: vec![2],
        operations: ["find", "read", "end"].map(str::to_owned).to_vec(),
        ..bob.request("b-1")
    };
    let bound = his.exchange(&json!({ "bind": bind }));
    assert_eq!(bound["version"], 2, "{bound}");
    let handle = handle_of(&bound, "b-1");
    assert_eq!(found(&mut his, &handle, "rotation"), note);
    content(&mut his, &handle, &rota, said);
    let end = json!({"end": {"request_id": "u-1", "handle": handle}});
    let ended_once = json!({"request_id": "u-1", "outcome": "ended"});
    assert_eq!(his.exchange(&end), ended_once);
    let denied = |id: &str| json!({"request_id": id, "outcome": "denied"});
    for (handle, find_id, read_id) in [
        (handle.as_str(), "f-1", "r-1"),
        ("no-gateway-issued-this", "f-2", "r-2"),
    ] {
        let none = json!({"request_id": find_id, "results": [], "sources": [{"source": "memory", "outcome": "denied"}]});
        assert_eq!(his.exchange(&find(find_id, handle, "rotation")), none);
        let read = read(read_id, handle, &rota.object_id, rota.revision);
        assert_eq!(his.exchange(&read), denied(read_id));
    }
    let end = json!({"end": {"request_id": "u-2", "handle": handle}});
    assert_eq!(his.exchange(&end), denied("u-2"));
    table.same(
        "5.1",
        "the host sends bob's gateway a line that ends his binding, `end` with the handle",
        "`ended`, and each later Find and Read is `denied`, as under a handle that no gateway issued",
        "the binding ends",
    );
    ended(his);
    let (mut his, handle) = site.bound(1, &bob).await;
    his.send(find("f-9", &handle, "rotation").to_string().as_bytes());
    let (status, left, _) = his.finish();
    let left: Vec<Value> = (left.iter())
        .map(|line| serde_json::from_str(line).expect("an answer line is JSON"))
        .collect();
    assert_eq!((status, left.len()), (0, 1));
    assert_eq!(
        (left[0]["request_id"].as_str(), keys(&left[0])),
        (Some("f-9"), note.clone())
    );
    let report = json!([{"source": "memory", "outcome": "complete", "freshness": "current"}]);
    assert_eq!(left[0]["sources"], report, "{}", left[0]);
    table.same(
        "5.2",
        "the host revokes by closing the gateway's input, ahead of reading the answer to one Find of bob's",
        "the Find is answered with the note, and the process exits 0",
        &format!("the host's duty in this case, to drop that answer, since the contract lets the gateway finish the line: \"{HOST_CLOSES_THE_INPUT}\""),
    );

    // What a binding that wrote nothing leaves under the data root once its gateway has ended.
    let erin = Who {
        host_session: "hs-erin-9d2e".to_owned(),
        ..Who::new("team-x", "erin-7c1f")
    };
    let (mut ended_binding, erin_handle) = site.bound(1, &erin).await;
    assert_eq!(
        found(&mut ended_binding, &erin_handle, "zeppelin rotation"),
        note
    );
    ended(ended_binding);
    // A second binding that wrote nothing, mapped to a directory.
    let checkout = site.project("frank-checkout-77bb");
    let frank = Who::new("ws-frank-55aa", "frank-3e9d").mapped(&checkout);
    let (mut mapped_binding, frank_handle) = site.bound(1, &frank).await;
    assert_eq!(
        found(&mut mapped_binding, &frank_handle, "zeppelin rotation"),
        BTreeSet::new()
    );
    ended(mapped_binding);
    site.settled(1).await;
    let session = internal_session("team-x", "erin-7c1f", "hs-erin-9d2e");
    let markers = [
        ("the note, which the store holds", said),
        ("the principal", "erin-7c1f"),
        ("the host session", "hs-erin-9d2e"),
        ("the gateway's session with the daemon", session.as_str()),
        ("a term of the query", "zeppelin"),
        ("the handle", erin_handle.as_str()),
        ("a mapped binding's workspace id", "ws-frank-55aa"),
        ("a mapped binding's principal", "frank-3e9d"),
        ("a mapped binding's directory", "frank-checkout-77bb"),
    ];
    let files = site.holding(&markers.map(|(_, needle)| needle));
    let held: Vec<_> = markers.iter().map(|(what, _)| what).zip(files).collect();
    assert!(!held[0].1.is_empty(), "{held:?}");
    assert!(
        held[1..].iter().all(|(_, files)| files.is_empty()),
        "{held:?}"
    );
    table.same(
        "5.3",
        "two members' bindings that wrote nothing have ended, one of them mapped to a directory: every file \
         under the data root is searched for the principal, the host session, the session with the daemon, a \
         term of the query and the handle of the one, and the workspace id, the principal and the directory's \
         name of the other",
        "none in any file",
        "none",
    );

    let carol = Who::new("team-y", "carol");
    let week = "team y sets its password rotation to a week";
    let theirs = site.write(&carol, "rota", week).await;
    let (mut hers, her_handle) = site.bound(1, &alice).await;
    let denied = hers.exchange(&find("f-1", &handle, "rotation"));
    assert_eq!(
        (&denied["request_id"], &denied["sources"]),
        (
            &json!("f-1"),
            &json!([{"source": "memory", "outcome": "denied"}])
        )
    );
    assert_eq!(keys(&denied), BTreeSet::new());
    table.same(
        "5.4",
        "bob's handle is sent to alice's gateway of the same workspace",
        "`denied`",
        "`denied`",
    );
    let (mut again, handle) = site.bound(2, &bob).await;
    assert_eq!(found(&mut again, &handle, "rotation"), note);
    table.same(
        "5.5",
        "a host on the data root binds `team-x` as `bob` once more",
        "bound, and the note found",
        &format!("the host's duty in this case, to send no Bind for a former member, since the contract leaves Bind to it: \"{HOST_SENDS_BIND}\""),
    );
    // A real build's daemon copies both notes for its search projection, which the fixture daemon does not have. Once
    // team y's copy stands, a route of team x that serves it fails here.
    let mut copies = BTreeSet::new();
    if real_build() {
        site.await_copies(&[&rota, &theirs]).await;
        copies.clone_from(&note);
    }
    let served = site.plugin_read(&unmapped_root("team-y")).await;
    let texts = [(theirs.object_id.clone(), week.to_owned())];
    assert_eq!(served.memories, texts.into());
    let served = site.plugin_read(&unmapped_root("team-x")).await;
    let texts = [(rota.object_id.clone(), said.to_owned())];
    assert_eq!((served.memories, served.copied), (texts.into(), copies));
    table.same(
        "5.6",
        "a process of the data root's user that is no gateway, as the former member's own editor plugin is, \
         opens a route at the workspace's root and reads it",
        "served the note: the daemon's key is the one check, and every process of that user can read it in the \
         owner-only `eidnara/run/connection.json` under the data root",
        DAEMON_USER_READS_THE_KEY,
    );
    let answer = content(&mut hers, &her_handle, &rota, said);
    assert_eq!(site.actor_of(&rota.object_id), "bob");
    let by_bob = json!({"scope": "workspace", "author": "bob"});
    assert_eq!(attribution(&answer), by_bob);
    table.same(
        "5.7",
        "the team keeps or drops what a former member wrote: alice's host reads bob's note and asks who wrote it",
        "`content`, and the author `bob`",
        "the writer",
    );
    ended(hers);
    ended(again);

    // The team drops bob's note: its operator erases it. The note's texts are first seen where the scan looks.
    let texts = [said, "staging password rotation"];
    for text in texts {
        assert_eq!(
            site.rows_holding(KERNEL_STORE, text),
            [("decisions".to_owned(), 1)]
        );
    }
    let files = site.holding(&texts);
    assert!(
        files
            .iter()
            .all(|files| files.contains(&KERNEL_STORE.to_owned())
                || files.contains(&format!("{KERNEL_STORE}-wal"))),
        "{files:?}"
    );
    if real_build() {
        let copied = |files: &Vec<String>| {
            files
                .iter()
                .any(|file| file.contains("/artifacts/objects/"))
        };
        assert!(files.iter().all(copied), "{files:?}");
    }
    site.erase("team-x", &rota.object_id).await;
    for text in texts {
        assert_eq!(site.rows_holding(KERNEL_STORE, text), []);
    }
    assert_eq!(site.holding(&texts), [Vec::<String>::new(), Vec::new()]);
    let (mut hers, handle) = site.bound(1, &alice).await;
    (site.finds_nothing("5.8", &mut hers, &handle, "rotation", TEAM_X_ROOT.as_ref())).await;
    assert_missing(&mut hers, &handle, &rota);
    ended(hers);
    let (mut hers, handle) = site.bound(1, &carol).await;
    assert_eq!(found(&mut hers, &handle, "rotation"), set(&[&theirs]));
    table.same(
        "5.8",
        "the team drops bob's note: its operator erases it with `eidnara-host workspace erase-record`, and the team \
         looks for it again",
        "`done`; no row of the kernel's store and no file under the data root holds the note's text, a Find leaves the \
         note out and a Read answers `missing`",
        "the text is gone",
    );
    ended(hers);

    // A made-up value that a host sends in a record of its own, beside the note that the store keeps.
    let value = "a-made-up-cobalt-heron";
    let (key, field) = (
        format!("row-{value}"),
        format!("the ledger names {value} at the gate"),
    );
    let mut bind = carol.request("b-1");
    bind.sources.push("host_records".to_owned());
    let mut hers = site.gateway(1).await;
    let handle = handle_of(&hers.exchange(&json!({"bind": bind})), "b-1");
    let mut request = find("f-1", &handle, "ledger rotation");
    request["find"]["sources"] = json!(["host_records", "memory"]);
    request["find"]["candidates"] =
        json!([{"source": "host_records", "key": key, "revision": 1, "fields": [field]}]);
    let answer = hers.exchange(&request);
    let own = json!({"source": "host_records", "key": key, "revision": 1});
    let results = answer["results"].as_array().expect("results");
    assert!(results.len() == 2 && results.contains(&own), "{answer}");
    let is_note =
        |result: &Value| result["source"] == "memory" && result["key"] == theirs.object_id;
    assert!(results.iter().any(is_note), "{answer}");
    let stored = format!("{KERNEL_STORE}: cell decisions.decision_payload: value");
    let kept = site.scan(week, &[]);
    assert!(kept.contains(&stored), "{kept:?}");
    let running = site.scan(value, &[&key, &field]);
    let (status, left, log) = hers.finish();
    assert_eq!((status, left), (0, Vec::<String>::new()));
    let behind = site.scan(value, &[&key, &field]);
    assert_eq!([running, behind], [vec![], Vec::<String>::new()]);
    table.same(
        "5.9",
        "a host sends a record of its own as a candidate of `host_records` in a Find that also answers the team's \
         note, and the data root is scanned for a value in the record's key and field and for the digests of the three",
        "the record is found, and no file, name or cell under the data root holds the value or a digest",
        "none",
    );
    // The gateway's own log, its standard error, stands outside the data root: the host keeps it or drops it.
    let answered = r#""event":"answered""#;
    let lines = log.lines().filter(|line| line.contains(answered)).count();
    assert_eq!(lines, 2, "{log}");
    let texts = [value, "ledger", handle.as_str(), "carol", "team-y"];
    let held: Vec<&str> = (texts.into_iter())
        .filter(|text| log.contains(text))
        .collect();
    assert_eq!(held, Vec::<&str>::new(), "{log}");
    table.same(
        "5.10",
        "the log that the gateway of 5.9 wrote to its standard error is read for the record's value, a term of the \
         query, the handle, the principal and the workspace id",
        "none of them; one `answered` line for the Bind and one for the Find",
        "none",
    );

    // A note that was corrected once and is then erased: the text of each revision goes, the first's as the head's.
    let (red, green) = (
        "team y keeps its tide tables in the red folder",
        "team y keeps its tide tables in the green folder",
    );
    let folder = site.write(&carol, "folder", red).await;
    let correction = SeedStatement::Correct {
        predecessor: &folder,
        memory: SeedMemory::tool("DECISION", green),
        writer: "carol",
    };
    let corrected = site
        .state(&carol, &correction, SeedStanding::Authored)
        .await;
    let corrected = corrected.expect("the correction is written");
    for text in [red, green] {
        assert_eq!(
            site.rows_holding(KERNEL_STORE, text),
            [("decisions".to_owned(), 1)]
        );
    }
    site.erase("team-y", &folder.object_id).await;
    for text in [red, green] {
        assert_eq!(site.rows_holding(KERNEL_STORE, text), [], "probe 5.11");
    }
    let files = site.holding(&[red, green]);
    assert_eq!(files, [Vec::<String>::new(), Vec::new()], "probe 5.11");
    let (mut hers, handle) = site.bound(1, &carol).await;
    assert_eq!(found(&mut hers, &handle, "folder"), BTreeSet::new());
    assert_missing(&mut hers, &handle, &corrected);
    ended(hers);
    table.same(
        "5.11",
        "team y corrects a note once, and its operator then erases it by the key of its first revision",
        "`done`; no row of the kernel's store and no file under the data root holds the text of either revision, a \
         Find leaves the note out and a Read of its head answers `missing`",
        "the text of each revision is gone",
    );
    table.finish(&NAMES);
}
