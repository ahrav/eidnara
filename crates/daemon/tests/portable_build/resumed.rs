//! A host's task that is stopped and started again, on a real build and behind a scripted gateway: what the reference
//! client finds of a project that a directory maps, and what the example `resumed_task` finds there.

use std::ffi::OsString;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use portable_conformance::{BuildProvider, Memory, Provider as _, Statement, Stored};
use portable_contract::MemoryContent;
use serde_json::{Value, json};

use super::resumed_task::{FINDING_AGAIN, OUTDATED_AGAIN, Task, beginning, ended, half_way, said};
use super::{Build, example, run_client};

const QUERY: &str = "kiln glaze";
const SUMMARY: &str = "fire each kiln glaze at the amber mark";
const CORRECTED: &str = "fire each kiln glaze at the cobalt mark";
const RATIONALE: &str = "the shelves warp beyond it";

/// What the example says at each `changed` that it follows.
const CHANGED: &str = "the record changed; reading its current revision";

/// What it says where the client answered its Find or its Read by itself.
const NO_FIND: &str = "no usable answer to the Find came; the gateway's log may show one";
const NO_READ: &str = "no usable answer to the Read came; the gateway's log may show one";

/// States the project `name` below `root`, with a repository entry or with none, and returns its directory.
pub(super) fn project(
    provider: &mut BuildProvider,
    root: &str,
    name: &str,
    has_repository: bool,
) -> PathBuf {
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
pub(super) fn put(
    provider: &mut BuildProvider,
    name: &str,
    summary: &str,
    author: Option<&str>,
) -> Stored {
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
/// correction. The state file holds the pair, the query and what the first start named alone, also behind each start, so a task that saves what it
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
        let link = build.scratch.path().join("link");
        let linked = Task {
            data_root: &link,
            ..task
        };
        let state = linked.stopped_half_way();
        let saved: Value = serde_json::from_str(&state).expect("the state is JSON");
        // Beside the pair and the query, the directory and the data root that the start named, by their real paths. It
        // named the data root through a link, and each later start names it directly.
        let first = json!({"directory": directory.canonicalize().expect("the directory's real path"),
            "data_root": data_root.canonicalize().expect("the data root's real path")});
        let pair = json!({"source": "memory", "key": stored.key, "revision": 1, "query": QUERY, "first": first});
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
            "only a record marked `inferred` is left; no result; a start with no state file takes it",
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
        let none = said(&[&beginning(state_file), "the Find named no result"]);
        assert_eq!(other.ended(), (1, vec![], none), "{principal:?}");
        assert!(!state_file.exists(), "{principal:?}");
    }
    provider.stop().expect("the daemon stops");
}

/// The answer line of a scripted gateway to the task's request `id`, the first being the Bind's.
fn answer(id: usize, mut members: Value) -> String {
    members["request_id"] = format!("c{id}").into();
    members.to_string()
}

fn bound(handle: &str) -> String {
    let bound = json!({"version": 1, "handle": handle.repeat(64),
        "capabilities": [{"source": "memory", "operations": ["find", "read"]}],
        "scope": {"workspace": "resumed-task", "principal": "resumed-task"}});
    answer(1, bound)
}

/// A complete Find that names `keys` at revision 1, one behind `marked ` as `disputed`.
fn found(id: usize, keys: &[&str]) -> String {
    let result = |key: &&str| match key.strip_prefix("marked ") {
        Some(key) => json!({"source": "memory", "key": key, "revision": 1, "label": "disputed"}),
        None => json!({"source": "memory", "key": key, "revision": 1}),
    };
    let results: Vec<Value> = keys.iter().map(result).collect();
    let report = json!({"source": "memory", "outcome": "complete", "freshness": "current"});
    answer(id, json!({"results": results, "sources": [report]}))
}

fn changed(id: usize, key: &str, revision: u64) -> String {
    let changed = json!({"outcome": "changed", "key": key, "revision": revision});
    answer(id, changed)
}

fn text() -> Value {
    json!({"category": "FACT", "summary": "heliotrope", "rationale": ""})
}

fn content(id: usize, revision: u64, label: Option<&str>) -> String {
    let mut provenance = json!({"source_kind": "assistant", "lineage": "l", "scope": "workspace"});
    if let Some(label) = label {
        provenance["label"] = label.into();
    }
    let content = json!({"outcome": "content", "revision": revision, "content": text(),
        "provenance": provenance});
    answer(id, content)
}

/// The command of a scripted gateway, which writes each request line to `log` and gives it the next of `answers`, or
/// nothing where that is empty. It ends at a line that none is left for, and at the end of its input.
pub(super) fn scripted(log: &Path, answers: &[String]) -> Vec<OsString> {
    let serve = r#"while read -r l; do printf '%s\n' "$l" >> "$0"; [ $# -gt 0 ] || exit 0; [ -z "$1" ] || printf '%s\n' "$1"; shift; done"#;
    let shell = ["sh", "-c", serve].map(OsString::from).into_iter();
    let answers = answers.iter().map(OsString::from);
    shell.chain([log.into()]).chain(answers).collect()
}

/// What one start of a task over a scripted gateway names: its principal, its directory and the variable of its
/// data root.
type Start<'a> = (Option<&'a str>, &'a str, Option<(&'a str, &'a str)>);

/// A directory that stands on no host, so the state keeps it as it was given.
const PROJECT: &str = "/dev/null/project";

const PLAIN: Start = (None, PROJECT, None);

/// Runs a start on `state_file` behind a gateway that gives `answers`: its end, and the lines that the gateway got. With
/// no answer the gateway is a program that cannot start, which a start that comes to it says.
fn run(
    (principal, directory, data_root): Start,
    (program, state_file): (&Path, &Path),
    answers: &[String],
) -> ((i32, Vec<Value>, Vec<String>), Vec<String>) {
    let log = state_file.with_extension("requests");
    std::fs::write(&log, "").expect("an empty log");
    let mut command = Command::new(program);
    command.env_remove("XDG_DATA_HOME").env_remove("HOME");
    command.envs(data_root);
    // The gateway goes by `HOME` only where the other variable is not set.
    command.envs(data_root.filter(|it| it.0 != "HOME").map(|_| ("HOME", "/")));
    command.args(principal.map(|name| ["--principal", name]).iter().flatten());
    command.arg(state_file).args([directory, QUERY]);
    command.args(match answers {
        [] => vec!["/dev/null/no-gateway".into()],
        _ => scripted(&log, answers),
    });
    let ended = ended(command);
    let sent = std::fs::read_to_string(&log).expect("the request lines");
    (ended, sent.lines().map(str::to_owned).collect())
}

/// The answers of a first half that saves the record `k`.
fn first_half() -> [String; 3] {
    [bound("a"), found(2, &["k"]), content(3, 1, None)]
}

/// The task's result for the record of `key`, with no label.
fn used(told: &str, key: &str, revision: u64) -> Value {
    json!({"told": told, "source": "memory", "key": key, "revision": revision, "content": text()})
}

/// The first result that the Find names is marked, and the next one is taken in its place. That record has changed by its
/// Read, so the pair that the task saves is the one that it read, and not the Find's. Under an open umask the state file is
/// its owner's alone, and a file of another's beside it stays. On its next binding, under another handle, the task sends a
/// Read of exactly that pair ahead of anything else, and behind `changed` one of the pair that the answer names, under an
/// id of its own. The whole Binds hold what each start offers: version 1 alone, so that the task's own name reaches no
/// record kept for a person of that name, and versions 2 and 3 beside it under a name.
#[test]
fn a_task_saves_the_pair_that_it_read_and_reads_it_first_on_its_next_binding() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let program = example("resumed_task");
    let [state_file, first, second] =
        ["state", "first", "second"].map(|it| scratch.path().join(it));
    let another = scratch.path().join("state.new");
    std::fs::write(&another, "another file").expect("a file beside the state");
    let start = |principal: &[&str], log: &Path, answers: &[String]| {
        let mut command = Command::new("sh");
        command
            .args(["-c", r#"umask 000; exec "$0" "$@""#])
            .arg(&program);
        command.args(principal).arg(&state_file);
        command
            .env_remove("XDG_DATA_HOME")
            .env_remove("HOME")
            .args([PROJECT, QUERY])
            .args(scripted(log, answers));
        let (code, printed, _) = ended(command);
        assert_eq!(code, 0, "{answers:?}");
        let sent = std::fs::read_to_string(log).expect("the request lines");
        let sent: Vec<Value> = (sent.lines())
            .map(|line| serde_json::from_str(line).expect("a request line is JSON"))
            .collect();
        (printed, sent)
    };
    let bind = |versions: &[u32], principal: &str| {
        json!({"bind": {"request_id": "c1", "versions": versions, "workspace": "resumed-task",
            "principal": principal, "host_session": "resumed-task", "sources": ["memory"],
            "operations": ["find", "read"], "directory": PROJECT, "existing_project": true}})
    };
    let read = |id: &str, handle: &str, key: &str, revision: u64| {
        json!({"read": {"request_id": id, "handle": handle.repeat(64), "source": "memory", "key": key,
            "revision": revision, "deadline_ms": 5000}})
    };
    let answers = [
        bound("a"),
        found(2, &["marked late", "k"]).replace("\"revision\":1", "\"revision\":7"),
        changed(3, "other", 2),
        content(4, 2, None),
    ];
    let (printed, sent) = start(&[], &first, &answers);
    assert_eq!(printed, Vec::<Value>::new());
    let find = json!({"find": {"request_id": "c2", "handle": "a".repeat(64), "query": QUERY,
        "sources": ["memory"], "limit": 32, "deadline_ms": 5000}});
    let reads = [read("c3", "a", "k", 7), read("c4", "a", "other", 2)];
    assert_eq!(sent[..2], [bind(&[1], "resumed-task"), find]);
    assert_eq!(sent[2..], reads);
    let saved = std::fs::read(&state_file).expect("the state file");
    let saved: Value = serde_json::from_slice(&saved).expect("the state is JSON");
    let pair = json!({"source": "memory", "key": "other", "revision": 2, "query": QUERY,
        "first": {"directory": PROJECT}});
    assert_eq!(saved, pair);
    let mode = std::fs::metadata(&state_file).expect("the state file");
    assert_eq!(mode.permissions().mode() & 0o777, 0o600);
    let beside = std::fs::read_to_string(&another).expect("the file beside the state");
    let entries = std::fs::read_dir(scratch.path()).expect("the directory");
    assert_eq!((beside.as_str(), entries.count()), ("another file", 3));

    let answers = [bound("b"), changed(2, "last", 3), content(3, 3, None)];
    let (printed, sent) = start(&["--principal", "alice"], &second, &answers);
    assert_eq!(printed, [used("changed", "last", 3)]);
    let reads = [read("c2", "b", "other", 2), read("c3", "b", "last", 3)];
    assert_eq!(sent[0], bind(&[1, 2, 3], "alice"));
    assert_eq!(sent[1..], reads);
}

/// Behind a scripted gateway each end with 1 says one fixed line for its cause and prints nothing: no text of an answer, of
/// the query or of the state file. A task that says one phrase for two causes fails at one of them, and one that follows
/// `changed` with no bound, stops short of the bound or goes by the first key fails at a row. A state file that came to
/// stand since the task looked for one stays as it is. The first half ends with 0 at the end of its input. A
/// record that is gone or marked `outdated`, also behind a `changed`, gives way to the first one with no label, and one that
/// is `disputed` is printed with that label. A usage error exits with 2 behind the call's form alone.
#[test]
fn behind_a_scripted_gateway_each_end_says_its_line() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let program = example("resumed_task");
    let refused = |id| answer(id, json!({"refusal": "malformed_request"}));
    let unsearched = |id, report: Value| answer(id, json!({"results": [], "sources": [report]}));
    let read = |id, outcome: &str| answer(id, json!({"outcome": outcome}));
    let moved = |id| changed(id, ["k", "other"][(id + 1) % 2], 1);
    let state = json!({"source": "memory", "key": "k", "revision": 1, "query": QUERY,
        "first": {"directory": "/project"}});
    let state = state.to_string();
    let kept = scratch.path().join("kept");
    std::fs::write(&kept, &state).expect("the state file");
    let with = |path: &Path, gateway: Vec<OsString>| {
        let mut command = Command::new(&program);
        command.env_remove("XDG_DATA_HOME").env_remove("HOME");
        command.arg(path).args(["/project", QUERY]).args(gateway);
        command
    };
    let null = Path::new("/dev/null");
    // Runs the task on the state file at `path` behind a gateway that binds it and gives each further request line the next
    // of `answers`.
    let task = |path: &Path, answers: &[String]| {
        with(path, scripted(null, &[&[bound("a")], answers].concat()))
    };
    let failed = |phrases: &[&str]| (1, vec![], said(phrases));
    let fresh = scratch.path().join("fresh");
    let find = "the Find was not served; see the gateway's log";
    // An outcome word that the client does not know reads as `unavailable`, which the task sends again.
    let again = "the Find answered `unavailable`; sending it again";
    let read_not_served = "the Read was not served; see the gateway's log";
    let gone = "the record that the Find named is gone";
    #[rustfmt::skip]
    let rows: [(&Path, Vec<String>, &[&str]); 17] = [
        (&fresh, vec![], &[NO_FIND]),
        (&fresh, vec![refused(2)], &[find]),
        (&fresh, vec![unsearched(2, json!({"source": "memory", "outcome": "unavailable"}))], &[again, NO_FIND]),
        (&fresh, vec![unsearched(2, json!({"source": "memory", "outcome": "partial", "gap": "deadline", "freshness": "current"}))], &[find]),
        (&fresh, vec![found(2, &["k"]).replace("complete", "sampled")], &[again, NO_FIND]),
        (&fresh, vec![found(2, &[])], &["the Find named no result"]),
        (&fresh, vec![found(2, &["k"])], &[NO_READ]),
        (&fresh, vec![found(2, &["k"]), read(3, "missing")], &[gone]),
        (&kept, vec![], &[NO_READ]),
        (&kept, vec![read(2, "denied")], &[read_not_served]),
        (&kept, vec![read(2, "missing"), found(3, &["l"]), read(4, "missing")], &[FINDING_AGAIN, gone]),
        (&kept, vec![read(2, "missing"), unsearched(3, json!({"source": "memory", "outcome": "denied"}))], &[FINDING_AGAIN, find]),
        (&kept, vec![read(2, "missing"), found(3, &["l"]), content(4, 1, Some("outdated"))], &[FINDING_AGAIN, "only a record marked `outdated` is left; no result"]),
        (&kept, vec![read(2, "missing"), found(3, &["l", "marked k"]), read(4, "missing")], &[FINDING_AGAIN, "only a record marked `disputed` is left; no result; a start with no state file takes it"]),
        (&kept, (2..=6).map(moved).collect(), &[CHANGED, CHANGED, CHANGED, "the record changed at every Read"]),
        (scratch.path(), vec![], &["the state file was not read"]),
        (&scratch.path().join("absent/state"), vec![found(2, &["k"]), content(3, 1, None)], &["the state file was not written"]),
    ];
    for (path, answers, phrases) in rows {
        // A start that finds no state says so ahead of its other lines.
        let begun = (!path.exists()).then(|| beginning(path));
        let phrases: Vec<&str> = (begun.iter().map(String::as_str))
            .chain(phrases.iter().copied())
            .collect();
        assert_eq!(ended(task(path, &answers)), failed(&phrases), "{answers:?}");
        assert!(!fresh.exists(), "{answers:?}");
    }
    let padded = state.clone() + &" ".repeat(1 << 16);
    for text in [r#"{"heliotrope": 1}"#, &state[..20], &padded] {
        let path = scratch.path().join("unread");
        std::fs::write(&path, text).expect("the state file");
        let no_state = failed(&["the state file holds no state of this task"]);
        assert_eq!(ended(task(&path, &[])), no_state);
    }
    #[rustfmt::skip]
    let gateways = [
        (vec!["/dev/null/no-gateway".into()], "the gateway did not start"),
        (scripted(null, &[]), "the Bind got no usable answer"),
        (scripted(null, &[refused(1)]), "the Bind was refused; see the gateway's log"),
    ];
    for (gateway, phrase) in gateways {
        assert_eq!(ended(with(&kept, gateway)), failed(&[phrase]));
    }
    // This gateway writes its request lines to the state file, so the file comes to stand once the task has found none.
    let taken = scratch.path().join("taken");
    let gateway = scripted(&taken, &[bound("a"), found(2, &["k"]), content(3, 1, None)]);
    let not_written = failed(&[&beginning(&taken), "the state file was not written"]);
    assert_eq!(ended(with(&taken, gateway)), not_written);
    let kept_lines = std::fs::read_to_string(&taken).expect("the file that came first");
    assert_eq!(kept_lines.lines().count(), 3, "{kept_lines}");
    let mut unprinted = task(&kept, &[content(2, 1, None), found(3, &["k"])]);
    let full = std::fs::File::options().write(true).open("/dev/full");
    unprinted.stdout(full.expect("the full device"));
    assert_eq!(ended(unprinted), failed(&["the result was not written"]));

    let half_way = half_way(&fresh);
    let begun = beginning(&fresh);
    let first = [found(2, &["k"]), content(3, 1, None)];
    assert_eq!(
        ended(task(&fresh, &first)),
        (0, vec![], said(&[&begun, &half_way]))
    );
    type Row<'a> = (Vec<String>, &'a str, &'a str, u64, &'a [&'a str]);
    let outdated = |id, revision| content(id, revision, Some("outdated"));
    #[rustfmt::skip]
    let used: [Row; 6] = [
        (vec![read(2, "missing"), found(3, &["marked k", "l", "m"]), outdated(4, 1), content(5, 1, None)], "missing", "m", 1, &[FINDING_AGAIN]),
        (vec![changed(2, "other", 2), read(3, "missing"), found(4, &["l"]), content(5, 1, None)], "changed", "l", 1, &[CHANGED, FINDING_AGAIN]),
        (vec![changed(2, "other", 2), outdated(3, 2), found(4, &["l"]), content(5, 1, None)], "changed", "l", 1, &[CHANGED, OUTDATED_AGAIN]),
        (vec![read(2, "missing"), found(3, &["l"]).replace("\"complete\"", "\"partial\",\"gap\":\"deadline\""), content(4, 1, None)], "missing", "l", 1, &[FINDING_AGAIN]),
        (vec![changed(2, "other", 2), changed(3, "k", 3), changed(4, "other", 4), content(5, 4, None)], "changed", "other", 4, &[CHANGED, CHANGED, CHANGED]),
        (vec![content(2, 1, Some("disputed")), found(3, &["marked k", "marked l"])], "content", "k", 1, &[]),
    ];
    for (answers, told, key, revision, phrases) in used {
        let mut used = json!({"told": told, "source": "memory", "key": key, "revision": revision, "content": text()});
        if phrases.is_empty() {
            used["label"] = "disputed".into();
        }
        let expected = (0, vec![used], said(phrases));
        assert_eq!(ended(task(&kept, &answers)), expected, "{answers:?}");
    }

    let usage = "usage: resumed_task [--principal <name>] <state file> <directory> <query> <gateway program> [<gateway argument>...]";
    let kept = kept.to_str().expect("a UTF-8 path");
    for arguments in [
        &[kept, "/project", QUERY][..],
        &[kept, "project", QUERY, "sh"],
        &["--principal=alice", kept, "/project", QUERY, "sh"],
        &[
            "--principal",
            "alice",
            "--other",
            kept,
            "/project",
            QUERY,
            "sh",
        ],
    ] {
        let mut command = Command::new(&program);
        command.args(arguments);
        assert_eq!(
            ended(command),
            (2, vec![], vec![usage.to_owned()]),
            "{arguments:?}"
        );
    }
}

/// A Bind that met no daemon or a full one, and a Find and a Read that the gateway answered `unavailable`, are sent again,
/// each as it was but for its id: a task that was started beside its daemon prints the record behind two refused Binds.
/// Behind eight the ninth is served. Behind nine the task ends as it would behind one alone, though the gateway would serve
/// a tenth. A task that sends each once ends at the first, and one with no bound takes the tenth. One that leaves out a
/// wait, and one that counts the resends of a start together, fails too, as does one that sends a request again which the
/// gateway left with no answer: that line can still occupy the gateway.
#[test]
fn a_task_sends_again_what_met_no_ready_daemon_or_store_up_to_eight_times() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let task = (&*example("resumed_task"), &*scratch.path().join("state"));
    assert_eq!(run(PLAIN, task, &first_half()).0.0, 0);
    let refused = |id, word: &str| answer(id, json!({"refusal": word}));
    let bound_at = |id| bound("a").replace("\"c1\"", &format!("\"c{id}\""));
    let word = |id, word: &str| answer(id, json!({"outcome": word}));
    let no_store = json!([{"source": "memory", "outcome": "unavailable"}]);
    // A result beside an outcome word that the client does not know is none.
    let unsearched = |id| match id % 2 {
        0 => answer(id, json!({"results": [], "sources": no_store})),
        _ => found(id, &["m"]).replace("complete", "sampled"),
    };
    let rebind = "the Bind found no daemon ready; sending it again";
    let absent = |id| refused(id, "daemon_unreachable");
    let late = [
        absent(1),
        absent(2),
        bound_at(3),
        content(4, 1, None),
        found(5, &["k"]),
    ];
    let [kept, again] =
        [("content", "k"), ("missing", "l")].map(|(told, key)| [used(told, key, 1)]);
    let served = (0, kept.to_vec(), said(&[rebind; 2]));
    assert_eq!(run(PLAIN, task, &late).0, served);

    let gone = [bound("a"), word(2, "missing")];
    let either = |id| refused(id, ["daemon_busy", "daemon_unreachable"][id % 2]);
    type Answer<'a> = &'a dyn Fn(usize) -> String;
    #[rustfmt::skip]
    type Row<'a> = (&'a str, &'a [String], &'a [&'a str], [Answer<'a>; 2], [&'a str; 2], &'a [Value]);
    #[rustfmt::skip]
    let rows: [Row; 3] = [
        (r#"{"bind""#, &[], &[], [&either, &bound_at], [rebind, "the Bind was refused; see the gateway's log"], &kept),
        (r#"{"find""#, &gone, &[FINDING_AGAIN], [&unsearched, &|id| found(id, &["l"])], ["the Find answered `unavailable`; sending it again", "the Find was not served; see the gateway's log"], &again),
        (r#"{"read""#, &late[..3], &[rebind; 2], [&|id| word(id, "unavailable"), &|id| content(id, 1, None)], ["the Read answered `unavailable`; sending it again", "the Read was not served; see the gateway's log"], &kept),
    ];
    for (kind, ahead, said_ahead, [unready, ready], [line, end], record) in rows {
        for (times, code, printed, ends) in [(8, 0, record, &[][..]), (9, 1, &[], &[end])] {
            let next = ahead.len() + 1 + times;
            let mut answers = ahead.to_vec();
            answers.extend((next - times..next).map(unready));
            answers.push(ready(next));
            // The record's Read, where the request is not that one, and the Find behind it.
            let is_read = kind == r#"{"read""#;
            answers.extend((!is_read).then(|| content(next + 1, 1, None)));
            answers.push(found(next + 2 - usize::from(is_read), &["k"]));
            let began = Instant::now();
            let (ended, sent) = run(PLAIN, task, &answers);
            let waited = began.elapsed();
            let expected = [said_ahead, &[line; 8], ends].concat();
            assert_eq!(ended, (code, printed.to_vec(), said(&expected)), "{kind}");
            let waits = (expected.iter().filter(|line| line.contains("sending it"))).count();
            assert!(waited >= Duration::from_millis(250) * waits as u32);
            let requests = (sent.iter().enumerate()).filter(|(_, line)| line.starts_with(kind));
            let requests: Vec<String> = requests
                .map(|(at, line)| line.replace(&format!("\"c{}\"", at + 1), "\"id\""))
                .collect();
            assert_eq!(requests, vec![requests[0].clone(); 9]);
        }
    }
    for (ahead, phrases) in [
        (&gone[..1], &[NO_READ][..]),
        (&gone, &[FINDING_AGAIN, NO_FIND]),
    ] {
        let silent = [ahead, &[String::new(), String::new()]].concat();
        let (end, sent) = run(PLAIN, task, &silent);
        assert_eq!(end, (1, vec![], said(phrases)));
        assert_eq!(sent.len(), ahead.len() + 1, "{sent:?}");
    }
}

/// Behind a `content` the task sends one Find of the query that it saved and prints each other result with no label beside
/// the record, with the times that the Find tells, the earlier and the later alike, and names the one that the user said
/// last where that is later than the record. The record stays the one that it used
/// and is told `content`, and the task says that nothing settles the two. Rejects today's task, which prints the record
/// alone, one that takes the statement with the greater time in its place and one that leaves out a result that is earlier
/// or has no time. Where that Find is not served the record is printed all the same, and the task says what it does not know.
#[test]
fn a_task_prints_what_stands_beside_an_unchanged_record_and_settles_nothing() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let task = (&*example("resumed_task"), &*scratch.path().join("state"));
    let alice = (Some("alice"), PROJECT, None);
    assert_eq!(run(alice, task, &first_half()).0.0, 0);
    let result = |key: &str, said_at_ms: Option<u64>| {
        let mut result = json!({"source": "memory", "key": key, "revision": 1});
        if let Some(at_ms) = said_at_ms {
            result["said_at_ms"] = at_ms.into();
        }
        result
    };
    let (later, earlier, untimed) = (
        result("l", Some(9)),
        result("m", Some(3)),
        result("n", None),
    );
    let mut marked = result("o", Some(8));
    marked["label"] = "inferred".into();
    let results = json!([later, marked, result("k", Some(5)), earlier, untimed]);
    let report = json!({"source": "memory", "outcome": "complete", "freshness": "current"});
    let found = answer(3, json!({"results": results, "sources": [report]}));
    let bound = bound("a").replace("\"version\":1", "\"version\":3");
    let (end, sent) = run(alice, task, &[bound.clone(), content(2, 1, None), found]);
    let mut expected = used("content", "k", 1);
    expected["said_at_ms"] = 5.into();
    expected["beside"] = json!([later, earlier, untimed]);
    expected["said_later"] = "l".into();
    let line = "other records with no label answer the saved query, one of them said later by the clock of the machine where it was typed; nothing says which holds";
    assert_eq!(end, (0, vec![expected], said(&[line])));
    let find: Value = serde_json::from_str(&sent[2]).expect("a request line is JSON");
    assert_eq!((&find["find"]["query"], sent.len()), (&json!(QUERY), 3));

    // A time alone, on either side, says nothing of an order.
    for (own, other) in [(Some(5), None), (None, Some(9)), (Some(5), Some(5))] {
        let results = json!([result("l", other), result("k", own)]);
        let found = answer(3, json!({"results": results, "sources": [report]}));
        let (end, _) = run(alice, task, &[bound.clone(), content(2, 1, None), found]);
        let mut expected = used("content", "k", 1);
        if let Some(at_ms) = own {
            expected["said_at_ms"] = at_ms.into();
        }
        expected["beside"] = json!([result("l", other)]);
        let line = "other records with no label answer the saved query; nothing says which holds";
        assert_eq!(end, (0, vec![expected], said(&[line])), "{own:?} {other:?}");
    }

    let unserved = answer(3, json!({"refusal": "malformed_request"}));
    let (end, _) = run(alice, task, &[bound, content(2, 1, None), unserved]);
    let line = "the Find was not served; see the gateway's log; what stands beside the record is not known";
    assert_eq!(end, (0, vec![used("content", "k", 1)], said(&[line])));
}

/// A second start under another directory or another data root than the first start's names what differs and ends with 1,
/// and its gateway is never started. Behind a `missing` and an outdated record, a start of a task that was begun under a
/// name ends so under another name and under none, and one that adds a name to a task that was begun under none, and sends
/// no Find. A task that finds again there prints a record. Every other start goes on: one under the first start's name,
/// another name whose Read answers `changed` or `content`, behind which it sends no Find either, and another spelling of
/// one path or of the default data root.
#[test]
fn a_start_over_another_memory_takes_no_record_and_names_what_differs() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let program = example("resumed_task");
    let [alice, bob] = ["alice", "bob"].map(|name| (Some(name), PROJECT, None));
    let folder = (None, "/dev/null/other", None);
    let under = |name, path| (None, PROJECT, Some((name, path)));
    let root = under("XDG_DATA_HOME", "/dev/.local/share");
    let missing = |id| answer(id, json!({"outcome": "missing"}));
    let gone = || vec![missing(2), found(3, &["l"]), content(4, 1, None)];
    let again = || (Some(used("missing", "l", 1)), &[FINDING_AGAIN][..]);
    let directory = "this start names another directory than the first start's; no result";
    let data_root = "this start names another data root than the first start's; no result";
    let both = "this start names another directory and another data root than the first start's; no result";
    let [name, outdated] = ["reads `missing`", "is marked outdated"].map(|state| {
        format!("the record {state} under another principal than the first start's; no result")
    });
    type End<'a> = (Option<Value>, &'a [&'a str]);
    #[rustfmt::skip]
    let rows: [(Start, Start, Vec<String>, End, usize); 15] = [
        (PLAIN, folder, gone(), (None, &[directory]), 0),
        (PLAIN, root, gone(), (None, &[data_root]), 0),
        (under("HOME", "/dev"), under("HOME", "/"), gone(), (None, &[data_root]), 0),
        (root, folder, gone(), (None, &[both]), 0),
        (alice, bob, gone(), (None, &[&name]), 2),
        (alice, PLAIN, gone(), (None, &[&name]), 2),
        (alice, bob, vec![changed(2, "other", 2), missing(3)], (None, &[CHANGED, &name]), 3),
        (alice, bob, vec![changed(2, "other", 2), content(3, 2, None)], (Some(used("changed", "other", 2)), &[CHANGED]), 3),
        (alice, bob, vec![content(2, 1, None), found(3, &["l"])], (Some(used("content", "k", 1)), &[]), 2),
        (alice, bob, vec![content(2, 1, Some("outdated")), found(3, &["l"]), content(4, 1, None)], (None, &[&outdated]), 2),
        (PLAIN, bob, vec![content(2, 1, Some("outdated")), found(3, &["l"]), content(4, 1, None)], (None, &[&outdated]), 2),
        (alice, alice, gone(), again(), 4),
        (PLAIN, bob, gone(), (None, &[&name]), 2),
        (root, under("HOME", "/dev"), gone(), again(), 4),
        (under("XDG_DATA_HOME", "/dev/"), under("XDG_DATA_HOME", "/dev/."), gone(), again(), 4),
    ];
    let state_file = |at: usize| scratch.path().join(format!("state-{at}"));
    for (at, (first, now, answers, (record, phrases), requests)) in rows.into_iter().enumerate() {
        let task = (&*program, &*state_file(at));
        assert_eq!(run(first, task, &first_half()).0.0, 0, "{at}");
        let answers = [vec![bound("a")], answers].concat();
        let served = if requests == 0 { 0 } else { answers.len() };
        let (end, sent) = run(now, task, &answers[..served]);
        let code = i32::from(record.is_none());
        assert_eq!(end, (code, Vec::from_iter(record), said(phrases)), "{at}");
        assert_eq!(sent.len(), requests, "{at}: {sent:?}");
    }

    let saved = std::fs::read(state_file(4)).expect("the state file");
    let saved: Value = serde_json::from_slice(&saved).expect("the state is JSON");
    let alices = json!({"directory": PROJECT, "principal": "alice"});
    assert_eq!(saved["first"], alices);
}

/// One byte short of 32 KiB the state is saved whole, and at 32 KiB without what the start named. The task reads no state
/// of that length, so one that saves it whole refuses it at its second start.
#[test]
fn a_state_too_long_with_what_the_start_named_is_saved_without_that() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let program = example("resumed_task");
    let whole = json!({"source": "memory", "key": "k", "revision": 1, "query": QUERY,
        "first": {"directory": PROJECT, "data_root": "/"}});
    let uncompared = "the state holds no first start, so a later start is not compared";
    let fill = (32 << 10) - whole.to_string().len();
    for (length, is_whole) in [(fill - 1, true), (fill, false)] {
        let state_file = scratch.path().join(length.to_string());
        let path = format!("/{}", "x".repeat(length));
        let long = (None, PROJECT, Some(("XDG_DATA_HOME", &*path)));
        let task = (&*program, &*state_file);
        let ((code, _, lines), _) = run(long, task, &first_half());
        let is_said = lines.contains(&said(&[uncompared])[0]);
        assert_eq!((code, is_said), (0, !is_whole), "{lines:?}");
        let saved = std::fs::read_to_string(&state_file).expect("the state file");
        assert_eq!(saved.contains("first"), is_whole, "{length}");
        let nothing = said(&["the state holds no first start; nothing is compared"]);
        let nothing = nothing[usize::from(is_whole)..].to_vec();
        let unchanged = [bound("a"), content(2, 1, None), found(3, &["k"])];
        let (end, _) = run(long, task, &unchanged);
        let record = vec![used("content", "k", 1)];
        assert_eq!(end, (0, record, nothing.clone()), "{length}");
        let chain = [bound("a"), changed(2, "l", 2), content(3, 2, None)];
        let (end, _) = run(long, task, &chain);
        let record = vec![used("changed", "l", 2)];
        let lines = [nothing, said(&[CHANGED])].concat();
        assert_eq!(end, (0, record, lines), "{length}");
    }
}

/// The first start names its directory behind the Bind: the gateway's own start makes the target of the link here, and the
/// state keeps its real path. At the second start the gateway turns the link once the paths were compared, which is seen
/// behind the Bind, and the saved pair is not read there.
#[test]
fn a_link_that_is_turned_ahead_of_the_bind_is_seen_behind_it() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let program = example("resumed_task");
    let root = scratch.path().canonicalize().expect("the real path");
    let [link, target, state_file, log] =
        ["link", "target", "state", "log"].map(|name| root.join(name));
    std::os::unix::fs::symlink(&target, &link).expect("a link to what does not stand yet");
    let start = |act: &str, log: &Path, answers: &[String]| {
        let mut command = Command::new(&program);
        command.env_remove("XDG_DATA_HOME").env_remove("HOME");
        command.args([&state_file, &link]).args([QUERY, "sh", "-c"]);
        command.arg(format!(r#"{act}; exec "$@""#)).arg(&link);
        command.args(scripted(log, answers));
        ended(command)
    };
    let begun = start(
        r#"mkdir "$(readlink "$0")""#,
        Path::new("/dev/null"),
        &first_half(),
    );
    assert_eq!(begun.0, 0, "{begun:?}");
    let saved = std::fs::read_to_string(&state_file).expect("the state file");
    let saved: Value = serde_json::from_str(&saved).expect("the state is JSON");
    assert_eq!(saved["first"], json!({"directory": target}));
    let end = start(
        r#"ln -sfn / "$0""#,
        &log,
        &[bound("a"), content(2, 1, None)],
    );
    let line = "this start names another directory than the first start's; no result";
    assert_eq!(end, (1, vec![], said(&[line])));
    let sent = std::fs::read_to_string(&log).expect("the request lines");
    assert_eq!(sent.lines().count(), 1, "{sent}");
}

/// A state file that is named relatively is said by its absolute path, at the start that finds none and at the half-way
/// line, so that a start in another working directory can name it. A line break in it makes no line of its own there, also
/// not one of those that JavaScript's `^` takes for one, and no other name reads the same.
#[test]
fn a_relative_state_file_is_said_by_its_absolute_path() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let folder = scratch.path().canonicalize().expect("the real path");
    let mut command = Command::new(example("resumed_task"));
    command.args(["st\n\u{2028}\u{2029}ate", PROJECT, QUERY]);
    command.args(scripted(Path::new("/dev/null"), &first_half()));
    command.current_dir(&folder);
    let path = format!(r"{}/st\n\u{{2028}}\u{{2029}}ate", folder.display());
    let begun = format!("no state at `{path}`; beginning the task");
    let lines = said(&[&begun, &format!("half way; the state is in `{path}`")]);
    assert_eq!(ended(command), (0, vec![], lines));
}
