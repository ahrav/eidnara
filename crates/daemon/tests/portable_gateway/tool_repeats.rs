//! A call of `memory_write` sent again where the launch's directory has come to belong to another project, or where a later
//! launch names its workspace by another directory: it has no further effect.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use portable_gateway::RecordErase;
use rustix::fs::{FlockOperation, flock};
use serde_json::{Value, json};

use super::process::started;
use super::support::gateway_process::GatewayProcess;
use super::tool_writes::{answer, write_call};
use super::tools::{read_call, request, result, writing_launch};
use super::write_effects::{WORKSPACE, commits, correct, next, pair_of, put, refused, retire};
use super::write_effects::{Writer, said, store, store_to_change, writing};
use super::{Daemon, assert_no_git_above};

/// [`writing_launch`] of `workspace` for `principal`, mapped to `directory` where one is given.
fn launch(workspace: &str, principal: &str, directory: Option<&Path>) -> String {
    let mut bind: Value = serde_json::from_str(&writing_launch(workspace)).unwrap();
    bind["principal"] = json!(principal);
    if let Some(directory) = directory {
        bind["directory"] = json!(directory);
        bind["existing_project"] = json!(true);
    }
    bind.to_string()
}

/// A new folder of the test's own that holds a folder `folder` and lies in no repository.
fn above(daemon: &Daemon, name: &str) -> PathBuf {
    let scratch = std::fs::canonicalize(daemon.scratch.path()).unwrap();
    std::fs::create_dir_all(scratch.join(name).join("folder")).unwrap();
    assert_no_git_above(&scratch.join(name));
    scratch.join(name)
}

/// Makes `directory` a project's root, as `git init` does.
fn git_init(directory: &Path) {
    std::fs::create_dir(directory.join(".git")).unwrap();
}

/// How many decisions of the text `summary` the store holds, in whatever project.
fn records(daemon: &Daemon, summary: &str) -> i64 {
    let count = "SELECT COUNT(*) FROM decisions \
                 WHERE json_extract(CAST(decision_payload AS TEXT), '$.summary') = ?1";
    let count = store(daemon).query_row(count, [summary], |row| row.get(0));
    count.unwrap()
}

/// A plain gateway of `p-1` in [`WORKSPACE`], mapped to `directory`.
async fn plain(daemon: &Daemon, directory: &Path) -> Writer {
    let mut request = writing(WORKSPACE, "p-1", "s-1");
    request.directory = Some(directory.to_str().unwrap().to_owned());
    request.existing_project = true;
    Writer::of(daemon.unhurried(), &request).await
}

/// The answer that `server` gives to the line it was sent last.
fn told(server: &GatewayProcess) -> Value {
    let reply = server.answer();
    let text = reply["result"]["content"][0]["text"].as_str();
    serde_json::from_str(text.expect("the answer's text")).expect("JSON")
}

/// What happens between two sends of a call, in a folder of [`above`]: the directory of the launch ahead of it, `None` for
/// a launch that maps none; the directory of the launch behind it, once it has happened; and whether the two are one.
type Change = (
    &'static str,
    fn(&Path) -> Option<PathBuf>,
    fn(&Path) -> PathBuf,
    bool,
);

const CHANGES: [Change; 4] = [
    (
        "a repository begins in the directory, which another one held",
        |above| {
            git_init(above);
            Some(above.join("folder"))
        },
        |above| {
            git_init(&above.join("folder"));
            above.join("folder")
        },
        true,
    ),
    (
        "a repository begins above the directory",
        |above| Some(above.join("folder")),
        |above| {
            git_init(above);
            above.join("folder")
        },
        true,
    ),
    (
        "the later launch maps the workspace and the first did not",
        |_| None,
        |above| above.join("folder"),
        false,
    ),
    (
        "the directory is moved, and the later launch names it there",
        |above| Some(above.join("folder")),
        |above| {
            std::fs::rename(above.join("folder"), above.join("moved")).unwrap();
            above.join("moved")
        },
        false,
    ),
];

/// A `put`, a `correct` and a `retire` that took effect are each sent again behind each change: every answer is
/// `write_id_reused`, which names no key, and the store takes no commit. So is another content under a spent `write_id` in the
/// same directory; in another one, which can be another repository's, that is a first write. The key that the first answer
/// named reads `missing`, as another project's does. Rejects a mode that tells a call by the root of its project alone, which
/// made a second record at each change, and one that answers `written` with the other project's key.
#[tokio::test]
async fn a_call_sent_again_from_another_project_writes_nothing() {
    let daemon = Daemon::start().await;
    for (number, (change, before, behind, is_same)) in CHANGES.into_iter().enumerate() {
        let above = above(&daemon, &format!("above-{number}"));
        let workspace = format!("ws-{number}");
        let harbor = format!("harbor {number}");
        let other = put(&format!("another harbor {number}"));
        let first = launch(&workspace, "p-1", before(&above).as_deref());
        let mut server = started(&daemon, &["--tools", &first]).await;
        let kept = write_call(1, "a-lamp", &put(&harbor));
        let kept = pair_of(&answer(&mut server, &kept));
        let pair = write_call(2, "a-stool", &put("a lantern"));
        let pair = pair_of(&answer(&mut server, &pair));
        let corrected = correct(&pair, "a quay");
        let retired = retire(&next(&pair));
        for (write_id, form) in [("a-shelf", &corrected), ("a-chair", &retired)] {
            pair_of(&answer(&mut server, &write_call(3, write_id, form)));
        }
        assert_eq!(server.finish().0, 0);

        let later = launch(&workspace, "p-1", Some(&behind(&above)));
        let mut server = started(&daemon, &["--tools", &later]).await;
        let written = commits(&daemon);
        for (write_id, form) in [
            ("a-lamp", &put(&harbor)),
            ("a-shelf", &corrected),
            ("a-chair", &retired),
        ] {
            let again = answer(&mut server, &write_call(4, write_id, form));
            assert_eq!(again, refused("write_id_reused"), "{change}: {write_id}");
        }
        assert_eq!(commits(&daemon), written, "{change}");
        assert_eq!(records(&daemon, &harbor), 1, "{change}");
        let read = answer(&mut server, &read_call(5, &json!(kept.0), kept.1));
        assert_eq!(read, said("missing"), "{change}");
        let told = answer(&mut server, &write_call(6, "a-lamp", &other));
        if is_same {
            assert_eq!(told, refused("write_id_reused"), "{change}");
            assert_eq!(commits(&daemon), written, "{change}");
        } else {
            pair_of(&told);
        }
        assert_eq!(server.finish().0, 0);
    }
}

/// Another person's call and another workspace's call under a spent `write_id` are writes of their own, and so is another
/// text from another repository to which a launch gives the same workspace name: each answers `written` with a key of its
/// own, and sent again that key. The same text from that other repository is refused, since nothing tells it from a call sent
/// again behind a move. Rejects a mode that leaves the principal, the workspace or the directory out of what tells a call
/// again.
#[tokio::test]
async fn a_write_id_is_spent_for_one_principal_workspace_and_directory() {
    let daemon = Daemon::start().await;
    let above = above(&daemon, "above");
    let folder = above.join("folder");
    let mut keys = Vec::new();
    for (workspace, principal, directory, summary) in [
        (WORKSPACE, "p-1", &folder, "a velvet harbor"),
        (WORKSPACE, "p-2", &folder, "a velvet harbor"),
        (WORKSPACE, "p-1", &above, "a paper lantern"),
        ("ws-other", "p-1", &above.join("new"), "a velvet harbor"),
    ] {
        std::fs::create_dir_all(directory).unwrap();
        let launch = launch(workspace, principal, Some(directory));
        let mut server = started(&daemon, &["--tools", &launch]).await;
        let call = write_call(1, "a-lamp", &put(summary));
        let written = answer(&mut server, &call);
        keys.push(pair_of(&written).0);
        assert_eq!(answer(&mut server, &call), written, "{launch}");
        assert_eq!(server.finish().0, 0);
    }
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), 4, "{keys:?}");
    let launch = launch(WORKSPACE, "p-1", Some(&above.join("new")));
    let mut server = started(&daemon, &["--tools", &launch]).await;
    let call = write_call(1, "a-lamp", &put("a velvet harbor"));
    assert_eq!(answer(&mut server, &call), refused("write_id_reused"));
    assert_eq!(server.finish().0, 0);
}

/// A call that is answered from the receipt of a write which no call of the tool mode made, as a plain gateway's is and an
/// earlier build's was, is told again behind a `git init` too. Rejects a mode that spends a call's key for a new record alone.
#[tokio::test]
async fn a_call_answered_from_an_earlier_receipt_is_told_again_behind_a_git_init() {
    let daemon = Daemon::start().await;
    let above = above(&daemon, "above");
    let folder = above.join("folder");
    let harbor = put("a velvet harbor");
    let plain = plain(&daemon, &folder).await;
    let first = plain.write("a-lamp", harbor.clone()).await;
    let launch = launch(WORKSPACE, "p-1", Some(&folder));
    let call = write_call(1, "a-lamp", &harbor);
    for expected in [first, refused("write_id_reused")] {
        let mut server = GatewayProcess::start(daemon.fixture.root(), &["--tools", &launch]);
        assert_eq!(answer(&mut server, &call), expected);
        assert_eq!(server.finish().0, 0);
        if expected["outcome"] == "written" {
            git_init(&above);
        }
    }
    assert_eq!(records(&daemon, "a velvet harbor"), 1);
}

/// A launch of a folder and one of the folder above it, under another workspace name, each write one text under one
/// `write_id`. Behind a `git init` above, the first launch's call meets a receipt of its own launch and the other launch's in
/// the project that both now have: it is refused, and not told the key of the other's record. Rejects a mode in which the
/// project's receipt answers by itself.
#[tokio::test]
async fn a_call_is_not_answered_with_the_key_of_another_launchs_record() {
    let daemon = Daemon::start().await;
    let above = above(&daemon, "above");
    let call = write_call(1, "a-lamp", &put("a velvet harbor"));
    let launches = [
        launch(WORKSPACE, "p-1", Some(&above.join("folder"))),
        launch("ws-other", "p-1", Some(&above)),
    ];
    let mut keys = Vec::new();
    for launch in &launches {
        let mut server = started(&daemon, &["--tools", launch]).await;
        keys.push(pair_of(&answer(&mut server, &call)).0);
        assert_eq!(server.finish().0, 0);
    }
    assert_ne!(keys[0], keys[1]);
    git_init(&above);
    let mut server = started(&daemon, &["--tools", &launches[0]]).await;
    assert_eq!(answer(&mut server, &call), refused("write_id_reused"));
    assert_eq!(server.finish().0, 0);
    assert_eq!(records(&daemon, "a velvet harbor"), 2);
}

/// The same call reaches the daemon at once from two servers of one launch, of which the later was started behind a `git init`
/// and so has another project. The store's write lock is held for half a second, in which both commits come to wait for it,
/// so that neither sees the other's receipt ahead of its own transaction: one is written and the other refused. Rejects a
/// daemon that looks for the receipt ahead of that transaction alone, where both came in that time.
#[tokio::test]
async fn of_one_call_sent_at_once_from_two_projects_one_is_written() {
    let daemon = Daemon::start().await;
    let above = above(&daemon, "above");
    let launch = launch(WORKSPACE, "p-1", Some(&above.join("folder")));
    let bound = || {
        let mut server = GatewayProcess::start(daemon.fixture.root(), &["--tools", &launch]);
        let list = request(1, "tools/list", json!({})).to_string();
        result(&mut server, &list);
        server
    };
    let first = bound();
    git_init(&above);
    let mut servers = [first, bound()];
    let held = store_to_change(&daemon);
    held.execute_batch("BEGIN IMMEDIATE").unwrap();
    let call = write_call(2, "a-lamp", &put("a velvet harbor"));
    for server in &mut servers {
        server.send(call.as_bytes());
    }
    tokio::time::sleep(Duration::from_millis(500)).await;
    held.execute_batch("ROLLBACK").unwrap();
    let told = servers.each_ref().map(told);
    let count = |member: &str, word: &str| told.iter().filter(|it| it[member] == word).count();
    let [written, reused] = [("outcome", "written"), ("refusal", "write_id_reused")]
        .map(|(member, word)| count(member, word));
    assert_eq!([written, reused], [1, 1], "{told:?}");
    assert_eq!(records(&daemon, "a velvet harbor"), 1);
}

/// The daemon is killed behind the commit of a call and ahead of its answer: the test holds the lock of the file in which
/// the store notes the commits that it answers, for which the daemon waits a quarter of a second. A try in which the answer
/// came first, or no commit, is made again. The call is `unavailable` and its record stands. Sent again on the next daemon,
/// behind a `git init`, it writes nothing. Rejects a daemon that keeps what tells the call again elsewhere than in that
/// commit, as in its memory or in a commit of its own behind it.
#[tokio::test]
async fn a_call_whose_daemon_ended_ahead_of_its_answer_is_told_again_behind_a_git_init() {
    let call = write_call(1, "a-lamp", &put("a velvet harbor"));
    for _ in 0..9 {
        let mut daemon = Daemon::start().await;
        let above = above(&daemon, "above");
        let launch = launch(WORKSPACE, "p-1", Some(&above.join("folder")));
        let mut server = started(&daemon, &["--tools", &launch]).await;
        let noted = daemon.kernel_file().with_file_name("acknowledged-commits");
        let noted = std::fs::File::open(noted).unwrap();
        flock(&noted, FlockOperation::LockExclusive).unwrap();
        server.send(call.as_bytes());
        let stands = |daemon: &Daemon| records(daemon, "a velvet harbor");
        let began = Instant::now();
        while stands(&daemon) == 0 && began.elapsed() < Duration::from_secs(5) {}
        daemon.fixture.kill();
        let reply = server.answer()["result"].take();
        let said = reply["content"][1]["text"].as_str().unwrap();
        if stands(&daemon) == 0 || !said.starts_with("This server's daemon is lost") {
            continue;
        }
        drop((server, noted));

        git_init(&above);
        let Daemon {
            scratch, _state, ..
        } = daemon;
        let daemon = Daemon::start_over(_state).await;
        let mut server = started(&daemon, &["--tools", &launch]).await;
        assert_eq!(answer(&mut server, &call), refused("write_id_reused"));
        assert_eq!(stands(&daemon), 1);
        assert_eq!(server.finish().0, 0);
        drop(scratch);
        return;
    }
    panic!("in no try the daemon ended behind the commit and ahead of its answer");
}

/// What the `put` `a-lamp` of `p-1` in [`WORKSPACE`], mapped to no directory, spends beside its own key. Stores hold it, so it
/// never changes. The digests are worked with `sha256sum` over a tag and each part behind its length in bytes, as eight
/// big-endian bytes: `eidnara.principal.v1` with the principal, and `eidnara.portable.write.call.v1` once with the workspace,
/// its root (`ROOT` of `write.rs`) and the `write_id`, and once with the workspace, an empty text, the `write_id` and the
/// digest of the request as `write.rs` works it.
const SPENT: [&str; 2] = [
    "principal:f258001786e35b2d9119c1a2fe4c68972711b11e91f9bf356338540f6411ebe3:commit:\
     af45f16ec0a1a64bc9d9dbcaccf5627db061b7095cfd89edfea5a12caa509d2a",
    "principal:f258001786e35b2d9119c1a2fe4c68972711b11e91f9bf356338540f6411ebe3:commit:\
     d106061a6fb873ef5ea5d9876807ca1b0f7085accca3ca0dd826d76fcf8f8434",
];

/// The contract's own rule stands for a plain gateway: two mapped projects are two identities, so one `write_id` sent to
/// both is two writes, and sent again to each it answers that one's key. It neither meets what a call of the tool mode
/// spent nor spends any of that. Rejects a build that gives the plain gateway the tool mode's rule, and one that spends
/// another key than the builds ahead of it.
#[tokio::test]
async fn a_plain_gateway_writes_one_write_id_once_in_each_project() {
    let daemon = Daemon::start().await;
    let above = above(&daemon, "above");
    let folder = above.join("folder");
    let harbor = put("a velvet harbor");
    let launch = launch(WORKSPACE, "p-1", None);
    let mut server = started(&daemon, &["--tools", &launch]).await;
    pair_of(&answer(&mut server, &write_call(1, "a-lamp", &harbor)));
    assert_eq!(server.finish().0, 0);
    let spent = || -> Vec<String> {
        let store = store(&daemon);
        let spent = "SELECT operation_key FROM operation_receipts \
                     WHERE operation_key LIKE 'principal:%' ORDER BY operation_key";
        let mut spent = store.prepare(spent).unwrap();
        let spent = spent.query_map([], |row| row.get(0)).unwrap();
        spent.map(Result::unwrap).collect()
    };
    assert_eq!(spent(), SPENT);
    let mut keys = Vec::new();
    for is_within in [false, true] {
        if is_within {
            git_init(&above);
        }
        let plain = plain(&daemon, &folder).await;
        let written = plain.write("a-lamp", harbor.clone()).await;
        keys.push(pair_of(&written).0);
        assert_eq!(plain.write("a-lamp", harbor.clone()).await, written);
    }
    assert_ne!(keys[0], keys[1]);
    assert_eq!(spent(), SPENT);
    assert_eq!(records(&daemon, "a velvet harbor"), 3);
}

/// Behind an erase of a record's text, the `write_id` of the `put` and of the `correct` that wrote it stay spent from another
/// project too, with the erased text and with a guess, and with the erased text behind a move; it comes back into no project. Rejects a build that
/// forgets a call whose text was erased.
#[tokio::test]
async fn an_erased_records_write_ids_stay_spent_from_another_project() {
    let daemon = Daemon::start().await;
    let above = above(&daemon, "above");
    let folder = above.join("folder");
    let launch = launch(WORKSPACE, "p-1", Some(&folder));
    let mut server = started(&daemon, &["--tools", &launch]).await;
    let recorded = put("a velvet harbor");
    let first = pair_of(&answer(&mut server, &write_call(1, "a-lamp", &recorded)));
    let corrected = correct(&first, "a velvet quay");
    pair_of(&answer(&mut server, &write_call(2, "a-stool", &corrected)));
    assert_eq!(server.finish().0, 0);
    let erase = RecordErase {
        workspace: WORKSPACE.to_owned(),
        directory: Some(folder.to_str().unwrap().to_owned()),
        key: first.0.clone(),
        operator: "an operator".to_owned(),
        principal: None,
    };
    erase.send(&daemon.config()).await.expect("the erase");
    let texts = ["a velvet harbor", "a velvet quay", "a guess"];
    let held = || texts.map(|text| records(&daemon, text));
    assert_eq!(held(), [0; 3]);

    git_init(&above);
    let mut server = started(&daemon, &["--tools", &launch]).await;
    let mut again = |write_id: &str, form: &Value| {
        let again = answer(&mut server, &write_call(3, write_id, form));
        assert_eq!(again, refused("write_id_reused"), "{write_id} {form}");
    };
    again("a-lamp", &recorded);
    again("a-lamp", &put("a guess"));
    again("a-stool", &corrected);
    again("a-stool", &correct(&first, "a guess"));
    assert_eq!(server.finish().0, 0);
    std::fs::rename(&folder, above.join("moved")).unwrap();
    let launch = self::launch(WORKSPACE, "p-1", Some(&above.join("moved")));
    let mut server = started(&daemon, &["--tools", &launch]).await;
    for (write_id, form) in [("a-lamp", &recorded), ("a-stool", &corrected)] {
        let again = answer(&mut server, &write_call(4, write_id, form));
        assert_eq!(again, refused("write_id_reused"), "{write_id} {form}");
    }
    assert_eq!(held(), [0; 3]);
    assert_eq!(server.finish().0, 0);
}
