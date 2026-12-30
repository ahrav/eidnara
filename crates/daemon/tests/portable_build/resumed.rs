//! A host's task that is stopped and started again, on a real build: what the reference client finds of a project that a
//! directory maps, and what the example `resumed_task` finds there.

use std::path::{Path, PathBuf};
use std::process::Command;

use portable_conformance::{BuildProvider, Memory, Provider as _, Statement, Stored};
use portable_contract::MemoryContent;
use serde_json::{Value, json};

use super::resumed_task::{FINDING_AGAIN, Task, ended, said};
use super::{Build, example, run_client};

const QUERY: &str = "kiln glaze";
const SUMMARY: &str = "fire each kiln glaze at the amber mark";
const CORRECTED: &str = "fire each kiln glaze at the cobalt mark";
const RATIONALE: &str = "the shelves warp beyond it";

/// What the example says at each `changed` that it follows.
const CHANGED: &str = "the record changed; reading its current revision";

/// States the project `name` below `root`, with a repository entry or with none, and returns its directory.
fn project(provider: &mut BuildProvider, root: &str, name: &str, has_repository: bool) -> PathBuf {
    let directory = format!("{root}/{name}");
    let stated = Statement::Workspace {
        workspace: name.to_owned(),
        directory: Some(directory.clone()),
        existing_project: true,
        resolves: true,
        has_repository,
    };
    provider.seed(&stated).expect("the project is stated");
    directory.into()
}

/// Seeds a memory of the project `name`, `author`'s own where one is given.
fn put(provider: &mut BuildProvider, name: &str, summary: &str, author: Option<&str>) -> Stored {
    let memory = Memory {
        content: MemoryContent {
            category: "DECISION".to_owned(),
            summary: summary.to_owned(),
            rationale: RATIONALE.to_owned(),
        },
        writer: "assistant".to_owned(),
        lineage: "test".to_owned(),
        author: author.map(str::to_owned),
        own: author.is_some(),
    };
    let workspace = name.to_owned();
    let stored = provider.seed(&Statement::Put { workspace, memory });
    stored.expect("the memory is seeded").expect("a pair")
}

/// The task's result for the memory of `key` with `summary`, which this build serves as `inferred`.
fn result(told: &str, key: &str, revision: u64, summary: &str) -> Value {
    let content = json!({"category": "DECISION", "summary": summary, "rationale": RATIONALE});
    json!({"told": told, "source": "memory", "key": key, "revision": revision, "label": "inferred",
        "content": content})
}

/// The reference client binds a workspace of its own and maps no project: for a decision stated in a project that a
/// directory maps, its Find is complete and names no result, and it exits with 1, also under the workspace id that the
/// project was stated with.
#[test]
fn the_reference_client_names_no_result_for_a_decision_of_a_mapped_project() {
    let build = Build::new();
    let mut provider = build.provider();
    let root = provider.open(None).expect("the build starts").root;
    project(&mut provider, &root, "mapped", true);
    put(&mut provider, "mapped", SUMMARY, None);
    let client = example("reference_client");
    let (code, lines, said, _) = run_client(&client, &build.data_root(), "mapped", QUERY);
    assert_eq!(code, 1, "{lines:?}");
    assert_eq!(said, ["reference_client: the Find named no result"]);
    let complete = json!([{"source": "memory", "outcome": "complete", "freshness": "current"}]);
    assert_eq!(lines[1]["results"], json!([]), "{lines:?}");
    assert_eq!(lines[1]["sources"], complete, "{lines:?}");
    provider.stop().expect("the daemon stops");
}

/// In a checkout and in a directory with no repository, a task that is killed at its half-way line and started again
/// prints the unchanged record, told `content`, and once it was corrected the correction, told `changed`. A task that
/// binds its own workspace id finds nothing here, and one that prints a text it saved prints the first one behind the
/// correction. The state file holds the pair and the query alone, also behind each start, so a task that saves what it
/// read fails too.
///
/// This build serves each record that its seeding writes as `inferred`. So once the record is retired the task finds one
/// that matches and takes none: it says which mark is left, prints no result and exits with 1. A task that takes the
/// first result prints that record. One that finds by the query it is given then, and not by the saved one, names none.
#[test]
fn a_stopped_task_prints_the_correction_and_its_state_file_holds_no_text() {
    let build = Build::new();
    let data_root = build.data_root();
    let mut provider = build.provider();
    let root = provider.open(None).expect("the build starts").root;
    let program = example("resumed_task");
    for (name, has_repository) in [("checkout", true), ("folder", false)] {
        let directory = project(&mut provider, &root, name, has_repository);
        assert_eq!(directory.join(".git").exists(), has_repository, "{name}");
        let stored = put(&mut provider, name, SUMMARY, None);
        let state_file = build.scratch.path().join(format!("{name}.json"));
        let task = Task {
            program: &program,
            principal: None,
            state_file: &state_file,
            directory: &directory,
            query: QUERY,
            data_root: &data_root,
        };
        let state = task.stopped_half_way();
        let saved: Value = serde_json::from_str(&state).expect("the state is JSON");
        let pair = json!({"source": "memory", "key": stored.key, "revision": 1, "query": QUERY});
        assert_eq!(saved, pair, "{name}");
        let again = Task {
            query: "zulu",
            ..task
        };
        let unchanged = result("content", &stored.key, 1, SUMMARY);
        assert_eq!(again.ended(), (0, vec![unchanged], vec![]), "{name}");
        let correct = Statement::Correct {
            key: stored.key.clone(),
            revision: stored.revision,
            summary: CORRECTED.to_owned(),
            rationale: RATIONALE.to_owned(),
        };
        let corrected = provider.seed(&correct).expect("the memory is corrected");
        let changed = result("changed", &stored.key, 2, CORRECTED);
        assert_eq!(
            again.ended(),
            (0, vec![changed], said(&[CHANGED])),
            "{name}"
        );

        let Stored { key, revision } = corrected.expect("a pair");
        let retire = Statement::Retire { key, revision };
        provider.seed(&retire).expect("the memory is retired");
        put(&mut provider, name, SUMMARY, None);
        let said = said(&[
            FINDING_AGAIN,
            "only a record marked `inferred` is left; no result",
        ]);
        assert_eq!(again.ended(), (1, vec![], said), "{name}");
        let kept = std::fs::read_to_string(&state_file).expect("the state file");
        assert_eq!(kept, state, "{name}");
    }
    provider.stop().expect("the daemon stops");
}

/// A record that a person keeps for herself is reached by the task under her name alone: under another name and under
/// none its Find names no result, so it leaves no state file. A task that drops the name, or that names it and offers
/// version 1 alone, fails at the first row, and one that binds every start under one name at the others.
#[test]
fn a_task_reaches_a_persons_own_record_under_her_name_alone() {
    let build = Build::new();
    let data_root = build.data_root();
    let mut provider = build.provider();
    let root = provider.open(None).expect("the build starts").root;
    let directory = project(&mut provider, &root, "kiln", true);
    let own = put(&mut provider, "kiln", SUMMARY, Some("alice"));
    let program = example("resumed_task");
    let task = Task {
        program: &program,
        principal: Some("alice"),
        state_file: &build.scratch.path().join("hers"),
        directory: &directory,
        query: QUERY,
        data_root: &data_root,
    };
    task.stopped_half_way();
    let used = result("content", &own.key, 1, SUMMARY);
    assert_eq!(task.ended(), (0, vec![used], vec![]));
    for (principal, name) in [(Some("bob"), "his"), (None, "nobodys")] {
        let state_file = &build.scratch.path().join(name);
        let other = Task {
            principal,
            state_file,
            ..task
        };
        let none = said(&["the Find named no result"]);
        assert_eq!(other.ended(), (1, vec![], none), "{principal:?}");
        assert!(!state_file.exists(), "{principal:?}");
    }
    provider.stop().expect("the daemon stops");
}

/// Behind a scripted gateway each end with 1 says one fixed line for its cause and prints nothing: no text of an answer, of
/// the query or of the state file. A task that says one phrase for two causes fails at one of them, and one that follows
/// `changed` with no bound, or at the first key, fails at that row. The first half ends with 0 at the end of its input. A
/// record that was marked since the Find gives way to the next one with no label. A usage error exits with 2 behind the
/// call's form alone.
#[test]
fn behind_a_scripted_gateway_each_end_says_its_line() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let program = example("resumed_task");
    let answer = |id: usize, mut members: Value| {
        members["request_id"] = format!("c{id}").into();
        members.to_string()
    };
    let bound = answer(
        1,
        json!({"version": 1, "handle": "a".repeat(64),
            "capabilities": [{"source": "memory", "operations": ["find", "read"]}],
            "scope": {"workspace": "resumed-task", "principal": "resumed-task"}}),
    );
    let refused = |id| answer(id, json!({"refusal": "malformed_request"}));
    let found = |id, keys: &[&str]| {
        let result = |key: &&str| match key.strip_prefix("marked ") {
            Some(key) => {
                json!({"source": "memory", "key": key, "revision": 1, "label": "disputed"})
            }
            None => json!({"source": "memory", "key": key, "revision": 1}),
        };
        let results: Vec<Value> = keys.iter().map(result).collect();
        let report = json!({"source": "memory", "outcome": "complete", "freshness": "current"});
        answer(id, json!({"results": results, "sources": [report]}))
    };
    let unsearched = |id, report: Value| answer(id, json!({"results": [], "sources": [report]}));
    let read = |id, outcome: &str| answer(id, json!({"outcome": outcome}));
    let changed = |id| {
        let key = ["k", "other"][(id + 1) % 2];
        answer(id, json!({"outcome": "changed", "key": key, "revision": 1}))
    };
    let text = json!({"category": "FACT", "summary": "heliotrope", "rationale": ""});
    let content = |id, label: Value| {
        let mut provenance =
            json!({"source_kind": "assistant", "lineage": "l", "scope": "workspace"});
        if !label.is_null() {
            provenance["label"] = label;
        }
        let content = json!({"outcome": "content", "revision": 1, "content": text,
            "provenance": provenance});
        answer(id, content)
    };
    let state = json!({"source": "memory", "key": "k", "revision": 1, "query": QUERY}).to_string();
    let kept = scratch.path().join("kept");
    std::fs::write(&kept, &state).expect("the state file");
    let with = |path: &Path, directory: &str, gateway: &[&str]| {
        let mut command = Command::new(&program);
        command.arg(path).args([directory, QUERY]).args(gateway);
        command
    };
    // Runs the task on the state file at `path` behind a gateway that binds it and gives each further request line the next
    // of `answers`.
    let task = |path: &Path, answers: &[String]| {
        let mut gateway = format!("read -r l; echo '{bound}'\n");
        for answer in answers {
            gateway += &format!("read -r l; echo '{answer}'\n");
        }
        with(path, "/project", &["sh", "-c", &(gateway + "read -r l")])
    };
    let failed = |phrases: &[&str]| (1, vec![], said(phrases));

    let fresh = scratch.path().join("fresh");
    let no_state = "the state file holds no state of this task";
    let find = "the Find was not served; see the gateway's log";
    let read_not_served = "the Read was not served; see the gateway's log";
    let gone = "the record that the Find named is gone";
    #[rustfmt::skip]
    let rows: [(&Path, Vec<String>, &[&str]); 15] = [
        (&fresh, vec![], &[find]),
        (&fresh, vec![refused(2)], &[find]),
        (&fresh, vec![unsearched(2, json!({"source": "memory", "outcome": "unavailable"}))], &[find]),
        (&fresh, vec![unsearched(2, json!({"source": "memory", "outcome": "partial", "gap": "deadline", "freshness": "current"}))], &[find]),
        (&fresh, vec![found(2, &[])], &["the Find named no result"]),
        (&fresh, vec![found(2, &["k"])], &[read_not_served]),
        (&fresh, vec![found(2, &["k"]), read(3, "missing")], &[gone]),
        (&kept, vec![], &[read_not_served]),
        (&kept, vec![read(2, "denied")], &[read_not_served]),
        (&kept, vec![read(2, "missing"), found(3, &["l"]), read(4, "missing")], &[FINDING_AGAIN, gone]),
        (&kept, vec![read(2, "missing"), found(3, &["l"]), content(4, "outdated".into())], &[FINDING_AGAIN, "only a record marked `outdated` is left; no result"]),
        (&kept, vec![read(2, "missing"), found(3, &["l", "marked k"]), read(4, "missing")], &[FINDING_AGAIN, "only a record marked `disputed` is left; no result"]),
        (&kept, (2..=6).map(changed).collect(), &[CHANGED, CHANGED, CHANGED, "the record changed at every Read"]),
        (scratch.path(), vec![], &["the state file was not read"]),
        (&scratch.path().join("absent/state"), vec![found(2, &["k"]), content(3, Value::Null)], &["the state file was not written"]),
    ];
    for (path, answers, phrases) in rows {
        assert_eq!(ended(task(path, &answers)), failed(phrases), "{answers:?}");
        assert!(!fresh.exists(), "{answers:?}");
    }
    for text in [r#"{"heliotrope": 1}"#, &state[..20]] {
        let path = scratch.path().join("unread");
        std::fs::write(&path, text).expect("the state file");
        assert_eq!(ended(task(&path, &[])), failed(&[no_state]));
    }
    let refusing = format!("read -r l; echo '{}'", refused(1));
    #[rustfmt::skip]
    let gateways: [(&[&str], &str); 3] = [
        (&["/dev/null/no-gateway"], "the gateway did not start"),
        (&["sh", "-c", "read -r l"], "the Bind got no usable answer"),
        (&["sh", "-c", &refusing], "the Bind was refused; see the gateway's log"),
    ];
    for (gateway, phrase) in gateways {
        assert_eq!(ended(with(&kept, "/project", gateway)), failed(&[phrase]));
    }
    let mut unprinted = task(&kept, &[content(2, Value::Null)]);
    let full = std::fs::File::options().write(true).open("/dev/full");
    unprinted.stdout(full.expect("the full device"));
    assert_eq!(ended(unprinted), failed(&["the result was not written"]));

    let half_way = format!("half way; the state is in `{}`", fresh.display());
    let first = [found(2, &["k"]), content(3, Value::Null)];
    assert_eq!(ended(task(&fresh, &first)), (0, vec![], said(&[&half_way])));
    let marked = [
        read(2, "missing"),
        found(3, &["marked k", "l", "m"]),
        content(4, "outdated".into()),
        content(5, Value::Null),
    ];
    let next =
        json!({"told": "missing", "source": "memory", "key": "m", "revision": 1, "content": text});
    let expected = (0, vec![next], said(&[FINDING_AGAIN]));
    assert_eq!(ended(task(&kept, &marked)), expected);

    let usage = "usage: resumed_task [--principal <name>] <state file> <directory> <query> <gateway program> [<gateway argument>...]";
    for (directory, gateway) in [("/project", &[][..]), ("project", &["sh"])] {
        let expected = (2, vec![], vec![usage.to_owned()]);
        assert_eq!(ended(with(&kept, directory, gateway)), expected);
    }
}
