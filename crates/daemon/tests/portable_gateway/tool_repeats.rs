//! A call of `memory_write` sent again where the launch's directory has come to belong to another project, or where a
//! later launch names the workspace by another directory: it has no further effect.

use std::path::{Path, PathBuf};

use portable_gateway::RecordErase;
use serde_json::{Value, json};

use super::process::started;
use super::tool_writes::{answer, write_call};
use super::tools::{read_call, writing_launch};
use super::write_effects::{WORKSPACE, commits, correct, next, pair_of, put, refused, retire};
use super::write_effects::{Writer, said, store, writing};
use super::{Daemon, assert_no_git_above};

/// [`writing_launch`] of `workspace` for `principal`, mapped to `directory` where one is given.
pub(super) fn launch(workspace: &str, principal: &str, directory: Option<&Path>) -> String {
    let mut bind: Value = serde_json::from_str(&writing_launch(workspace)).unwrap();
    bind["principal"] = json!(principal);
    if let Some(directory) = directory {
        bind["directory"] = json!(directory);
        bind["existing_project"] = json!(true);
    }
    bind.to_string()
}

/// A new folder of the test's own that holds a folder `folder` and lies in no repository.
pub(super) fn above(daemon: &Daemon, name: &str) -> PathBuf {
    let scratch = std::fs::canonicalize(daemon.scratch.path()).unwrap();
    std::fs::create_dir_all(scratch.join(name).join("folder")).unwrap();
    assert_no_git_above(&scratch.join(name));
    scratch.join(name)
}

/// Makes `directory` a project's root, as `git init` does.
pub(super) fn git_init(directory: &Path) {
    std::fs::create_dir(directory.join(".git")).unwrap();
}

/// How many decisions of the text `summary` the store holds, in whatever project.
pub(super) fn records(daemon: &Daemon, summary: &str) -> i64 {
    let count = "SELECT COUNT(*) FROM decisions \
                 WHERE json_extract(CAST(decision_payload AS TEXT), '$.summary') = ?1";
    let count = store(daemon).query_row(count, [summary], |row| row.get(0));
    count.unwrap()
}

/// What happens between two sends of a call, in a folder of [`above`]: the directory of the launch ahead of it, `None` for
/// a launch that maps none, and, once it has happened, the directory of the launch behind it.
type Change = (
    &'static str,
    fn(&Path) -> Option<PathBuf>,
    fn(&Path) -> PathBuf,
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
    ),
    (
        "a repository begins above the directory",
        |above| Some(above.join("folder")),
        |above| {
            git_init(above);
            above.join("folder")
        },
    ),
    (
        "the later launch maps the workspace and the first did not",
        |_| None,
        |above| above.join("folder"),
    ),
    (
        "the directory is moved, and the later launch names it there",
        |above| Some(above.join("folder")),
        |above| {
            std::fs::rename(above.join("folder"), above.join("moved")).unwrap();
            above.join("moved")
        },
    ),
];

/// A `put`, a `correct` and a `retire` that took effect are each sent again behind each change, equal or with another
/// content: every answer is `write_id_reused`, which names no key, and the store takes no commit. The key that the first
/// answer named reads `missing` there, as another project's does. A call under a new `write_id` is the control that the
/// launch behind the change writes, in a project that held no such record. Rejects a mode that tells a call by the root of its project
/// alone, which made a second record at each change, and one that answers `written` with the other project's key.
#[tokio::test]
async fn a_call_sent_again_from_another_project_writes_nothing() {
    let daemon = Daemon::start().await;
    for (number, (change, before, behind)) in CHANGES.into_iter().enumerate() {
        let above = above(&daemon, &format!("above-{number}"));
        let workspace = format!("ws-{number}");
        let first = launch(&workspace, "p-1", before(&above).as_deref());
        let mut server = started(&daemon, &["--tools", &first]).await;
        let harbor = format!("harbor {number}");
        let kept = pair_of(&answer(
            &mut server,
            &write_call(1, "a-lamp", &put(&harbor)),
        ));
        let pair = pair_of(&answer(
            &mut server,
            &write_call(2, "a-stool", &put("a lantern")),
        ));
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
            ("a-lamp", &put("another harbor")),
            ("a-lamp", &retired),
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
        let new = write_call(6, "a-bench", &put(&harbor));
        pair_of(&answer(&mut server, &new));
        assert_eq!(records(&daemon, &harbor), 2, "{change}");
        assert_eq!(server.finish().0, 0);
    }
}

/// Another person's call, and a call of another workspace, under a `write_id` that is spent is a write of its own, also in
/// one project: each answers `written` with a key of its own, and sent again that key. Rejects a mode that leaves the principal or the
/// workspace out of what tells a call again.
#[tokio::test]
async fn a_write_id_is_spent_for_one_principal_and_one_workspace() {
    let daemon = Daemon::start().await;
    let folder = above(&daemon, "above").join("folder");
    let call = write_call(1, "a-lamp", &put("a velvet harbor"));
    let mut keys = Vec::new();
    for (workspace, principal, directory) in [
        (WORKSPACE, "p-1", None),
        (WORKSPACE, "p-2", None),
        (WORKSPACE, "p-3", Some(&*folder)),
        ("ws-other", "p-1", None),
    ] {
        let launch = launch(workspace, principal, directory);
        let mut server = started(&daemon, &["--tools", &launch]).await;
        let written = answer(&mut server, &call);
        keys.push(pair_of(&written).0);
        assert_eq!(answer(&mut server, &call), written, "{launch}");
        assert_eq!(server.finish().0, 0);
    }
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), 4, "{keys:?}");
    assert_eq!(records(&daemon, "a velvet harbor"), 4);
}

/// What the call `a-lamp` of `p-1` in [`WORKSPACE`] spends beside its own key. Stores hold it, so it never changes. Both
/// digests are worked with `sha256sum` over a tag and each part behind its length in bytes, as eight big-endian bytes:
/// `eidnara.principal.v1` with the principal, and `eidnara.portable.write.call.v1` with the workspace and the `write_id`.
const SPENT: &str = "principal:f258001786e35b2d9119c1a2fe4c68972711b11e91f9bf356338540f6411ebe3:commit:\
                     43a6716f4e01f9ca2ee2df07cf5b71e97e293074aad7a2e78f45ae7e463abff4";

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
    let spent = "SELECT group_concat(operation_key) FROM operation_receipts \
                 WHERE operation_key LIKE 'principal:%'";
    let spent = || -> String {
        store(&daemon)
            .query_row(spent, [], |row| row.get(0))
            .unwrap()
    };
    assert_eq!(spent(), SPENT);
    let mut keys = Vec::new();
    for is_within in [false, true] {
        if is_within {
            git_init(&above);
        }
        let mut request = writing(WORKSPACE, "p-1", "s-1");
        request.directory = Some(folder.to_str().unwrap().to_owned());
        request.existing_project = true;
        let plain = Writer::of(daemon.unhurried(), &request).await;
        let written = plain.write("a-lamp", harbor.clone()).await;
        keys.push(pair_of(&written).0);
        assert_eq!(plain.write("a-lamp", harbor.clone()).await, written);
    }
    assert_ne!(keys[0], keys[1]);
    assert_eq!(spent(), SPENT);
    assert_eq!(records(&daemon, "a velvet harbor"), 3);
}

/// Behind an erase of a record's text, the `write_id` of the `put` and of the `correct` that wrote it stay spent from another
/// project too, with the erased text and with a guess, and the text comes back into no project. Rejects a build that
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
    for (write_id, form) in [
        ("a-lamp", &recorded),
        ("a-lamp", &put("a guess")),
        ("a-stool", &corrected),
        ("a-stool", &correct(&first, "a guess")),
    ] {
        let again = answer(&mut server, &write_call(3, write_id, form));
        assert_eq!(again, refused("write_id_reused"), "{write_id} {form}");
    }
    assert_eq!(held(), [0; 3]);
    assert_eq!(server.finish().0, 0);
}
