//! A host's task that is stopped and started again, on a real build and behind a scripted gateway: what the reference
//! client finds of a project that a directory maps, and what the example `resumed_task` finds there.

use std::ffi::OsString;
use std::os::unix::fs::PermissionsExt as _;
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

/// The command of a scripted gateway, which writes each request line to `log` and gives it the next of `answers`. It ends
/// at a line that none is left for, and at the end of its input.
fn scripted(log: &Path, answers: &[String]) -> Vec<OsString> {
    let serve = r#"while read -r l; do printf '%s\n' "$l" >> "$0"; [ $# -gt 0 ] || exit 0; printf '%s\n' "$1"; shift; done"#;
    let shell = ["sh", "-c", serve].map(OsString::from).into_iter();
    let answers = answers.iter().map(OsString::from);
    shell.chain([log.into()]).chain(answers).collect()
}

/// The first result that the Find names is marked, and the next one is taken in its place. That record has changed by its
/// Read, so the pair that the task saves is the one that it read, and not the Find's. Under an open umask the state file is
/// its owner's alone, and a file of another's beside it stays. On its next binding, under another handle, the task sends a
/// Read of exactly that pair ahead of anything else, and behind `changed` one of the pair that the answer names, under an
/// id of its own. The whole Binds hold what each start offers: version 1 alone, so that the task's own name reaches no
/// record kept for a person of that name, and version 2 beside it under a name.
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
            .args(["/project", QUERY])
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
            "operations": ["find", "read"], "directory": "/project", "existing_project": true}})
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
    let pair = json!({"source": "memory", "key": "other", "revision": 2, "query": QUERY});
    assert_eq!(saved, pair);
    let mode = std::fs::metadata(&state_file).expect("the state file");
    assert_eq!(mode.permissions().mode() & 0o777, 0o600);
    let beside = std::fs::read_to_string(&another).expect("the file beside the state");
    let entries = std::fs::read_dir(scratch.path()).expect("the directory");
    assert_eq!((beside.as_str(), entries.count()), ("another file", 3));

    let answers = [bound("b"), changed(2, "last", 3), content(3, 3, None)];
    let used = json!({"told": "changed", "source": "memory", "key": "last", "revision": 3, "content": text()});
    let (printed, sent) = start(&["--principal", "alice"], &second, &answers);
    assert_eq!(printed, [used]);
    let reads = [read("c2", "b", "other", 2), read("c3", "b", "last", 3)];
    assert_eq!(sent[0], bind(&[1, 2], "alice"));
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
    let state = json!({"source": "memory", "key": "k", "revision": 1, "query": QUERY}).to_string();
    let kept = scratch.path().join("kept");
    std::fs::write(&kept, &state).expect("the state file");
    let with = |path: &Path, gateway: Vec<OsString>| {
        let mut command = Command::new(&program);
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
    let read_not_served = "the Read was not served; see the gateway's log";
    let gone = "the record that the Find named is gone";
    #[rustfmt::skip]
    let rows: [(&Path, Vec<String>, &[&str]); 17] = [
        (&fresh, vec![], &[find]),
        (&fresh, vec![refused(2)], &[find]),
        (&fresh, vec![unsearched(2, json!({"source": "memory", "outcome": "unavailable"}))], &[find]),
        (&fresh, vec![unsearched(2, json!({"source": "memory", "outcome": "partial", "gap": "deadline", "freshness": "current"}))], &[find]),
        (&fresh, vec![found(2, &["k"]).replace("complete", "sampled"), content(3, 1, None)], &[find]),
        (&fresh, vec![found(2, &[])], &["the Find named no result"]),
        (&fresh, vec![found(2, &["k"])], &[read_not_served]),
        (&fresh, vec![found(2, &["k"]), read(3, "missing")], &[gone]),
        (&kept, vec![], &[read_not_served]),
        (&kept, vec![read(2, "denied")], &[read_not_served]),
        (&kept, vec![read(2, "missing"), found(3, &["l"]), read(4, "missing")], &[FINDING_AGAIN, gone]),
        (&kept, vec![read(2, "missing"), found(3, &["l"]).replace("complete", "sampled"), content(4, 1, None)], &[FINDING_AGAIN, find]),
        (&kept, vec![read(2, "missing"), found(3, &["l"]), content(4, 1, Some("outdated"))], &[FINDING_AGAIN, "only a record marked `outdated` is left; no result"]),
        (&kept, vec![read(2, "missing"), found(3, &["l", "marked k"]), read(4, "missing")], &[FINDING_AGAIN, "only a record marked `disputed` is left; no result"]),
        (&kept, (2..=6).map(moved).collect(), &[CHANGED, CHANGED, CHANGED, "the record changed at every Read"]),
        (scratch.path(), vec![], &["the state file was not read"]),
        (&scratch.path().join("absent/state"), vec![found(2, &["k"]), content(3, 1, None)], &["the state file was not written"]),
    ];
    for (path, answers, phrases) in rows {
        assert_eq!(ended(task(path, &answers)), failed(phrases), "{answers:?}");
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
    let not_written = failed(&["the state file was not written"]);
    assert_eq!(ended(with(&taken, gateway)), not_written);
    let kept_lines = std::fs::read_to_string(&taken).expect("the file that came first");
    assert_eq!(kept_lines.lines().count(), 3, "{kept_lines}");
    let mut unprinted = task(&kept, &[content(2, 1, None)]);
    let full = std::fs::File::options().write(true).open("/dev/full");
    unprinted.stdout(full.expect("the full device"));
    assert_eq!(ended(unprinted), failed(&["the result was not written"]));

    let half_way = format!("half way; the state is in `{}`", fresh.display());
    let first = [found(2, &["k"]), content(3, 1, None)];
    assert_eq!(ended(task(&fresh, &first)), (0, vec![], said(&[&half_way])));
    type Row<'a> = (Vec<String>, &'a str, &'a str, u64, &'a [&'a str]);
    let outdated = |id, revision| content(id, revision, Some("outdated"));
    #[rustfmt::skip]
    let used: [Row; 6] = [
        (vec![read(2, "missing"), found(3, &["marked k", "l", "m"]), outdated(4, 1), content(5, 1, None)], "missing", "m", 1, &[FINDING_AGAIN]),
        (vec![changed(2, "other", 2), read(3, "missing"), found(4, &["l"]), content(5, 1, None)], "changed", "l", 1, &[CHANGED, FINDING_AGAIN]),
        (vec![changed(2, "other", 2), outdated(3, 2), found(4, &["l"]), content(5, 1, None)], "changed", "l", 1, &[CHANGED, FINDING_AGAIN]),
        (vec![read(2, "missing"), found(3, &["l"]).replace("\"complete\"", "\"partial\",\"gap\":\"deadline\""), content(4, 1, None)], "missing", "l", 1, &[FINDING_AGAIN]),
        (vec![changed(2, "other", 2), changed(3, "k", 3), changed(4, "other", 4), content(5, 4, None)], "changed", "other", 4, &[CHANGED, CHANGED, CHANGED]),
        (vec![content(2, 1, Some("disputed"))], "content", "k", 1, &[]),
    ];
    for (answers, told, key, revision, phrases) in used {
        let mut used = json!({"told": told, "source": "memory", "key": key, "revision": revision, "content": text()});
        if phrases.is_empty() {
            used["label"] = "disputed".into();
        }
        let expected = (0, vec![used], said(phrases));
        assert_eq!(ended(task(&kept, &answers)), expected, "{answers:?}");
    }

    let usage = "usage: resumed_task [--listing] [--since] [--principal <name>] <state file> <directory> <query> <gateway program> [<gateway argument>...]";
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

/// The listing of the prototype `--listing` behind a scripted gateway. A first half saves the keys that its Find named
/// only where the answer is every record that matches, complete and below the limit of 32; behind a cut answer and
/// behind a partial one it says so and saves the pair and the query alone. A second start whose own Find is cut marks
/// the records that it names since: such a record can have matched all along. A task that saves a cut listing, and one
/// that leaves the mark out, fail here.
#[test]
fn a_listing_is_saved_of_a_whole_answer_alone_and_a_cut_answer_is_marked() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let program = example("resumed_task");
    let log = scratch.path().join("log");
    let run = |state: &Path, answers: &[String]| {
        let mut command = Command::new(&program);
        command.arg("--listing").arg(state);
        command
            .args(["/project", QUERY])
            .args(scripted(&log, answers));
        ended(command)
    };
    let saved = |state: &Path| -> Value {
        let saved = std::fs::read(state).expect("the state file");
        serde_json::from_slice(&saved).expect("the state is JSON")
    };
    let half_way = |state: &Path| format!("half way; the state is in `{}`", state.display());
    let no_listing = "the query's answer is cut or not complete; the state holds no listing";
    let pair = json!({"source": "memory", "key": "k", "revision": 1, "query": QUERY});

    let others: Vec<String> = (0..29).map(|at| format!("o{at}")).collect();
    let mut full = vec!["k", "l", "m"];
    full.extend(others.iter().map(String::as_str));
    assert_eq!(full.len(), 32);
    let partial = found(2, &["k", "l"]).replace("\"complete\"", "\"partial\",\"gap\":\"deadline\"");
    for (name, find) in [("cut", found(2, &full)), ("partial", partial)] {
        let state = scratch.path().join(name);
        let ended = run(&state, &[bound("a"), find, content(3, 1, None)]);
        let said = said(&[no_listing, &half_way(&state)]);
        assert_eq!(ended, (0, vec![], said), "{name}");
        assert_eq!(saved(&state), pair, "{name}");
    }

    let state = scratch.path().join("whole");
    let whole = [bound("a"), found(2, &["k", "l"]), content(3, 1, None)];
    assert_eq!(run(&state, &whole), (0, vec![], said(&[&half_way(&state)])));
    let mut listed = pair.clone();
    listed["named"] = json!(["k", "l"]);
    assert_eq!(saved(&state), listed);

    // The second start reads its pair, asks again, and reads each key that the listing does not hold: `n` ahead of its
    // record, and the 29 others behind it. Every text of this gateway is the same, so each is 100 hundredths alike.
    let mut now = vec!["n", "k", "l"];
    now.extend(others.iter().map(String::as_str));
    let mut answers = vec![bound("b"), content(2, 1, None), found(3, &now)];
    answers.extend((4..34).map(|id| content(id, 1, None)));
    let (code, printed, told) = run(&state, &answers);
    let record = |key: &str| json!({"told": "content", "source": "memory", "key": key, "revision": 1, "content": text()});
    let since = |key: &str, ahead: bool| {
        let mut since = record(key);
        since["ahead"] = ahead.into();
        since["alike"] = 100.into();
        since
    };
    let mut expected = record("k");
    let behind = others.iter().map(|key| since(key, false));
    expected["named_since"] = std::iter::once(since("n", true)).chain(behind).collect();
    expected["named_since_cut"] = true.into();
    assert_eq!((code, printed), (0, vec![expected]));
    let names = "the saved query names records that it did not name at the first half";
    assert_eq!(told, said(&[names]));
}

/// A second start with a listing prints the record that it used also where a part of asking again is not served: a Find
/// that answers `unavailable`, and a Read of a record named since that does. Each says its line, and the status is 0. A
/// task that ends with 1 there has lost a result that the task without a listing prints.
#[test]
fn a_listing_that_is_not_served_takes_nothing_from_the_task_s_result() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let program = example("resumed_task");
    let log = scratch.path().join("log");
    let state = scratch.path().join("state");
    let saved =
        json!({"source": "memory", "key": "k", "revision": 1, "query": QUERY, "named": ["k"]});
    std::fs::write(&state, saved.to_string()).expect("the state file");
    let unavailable = |id| answer(id, json!({"outcome": "unavailable"}));
    let no_find = answer(
        3,
        json!({"results": [], "sources": [{"source": "memory", "outcome": "unavailable"}]}),
    );
    let used = json!({"told": "content", "source": "memory", "key": "k", "revision": 1, "content": text()});
    let rows = [
        (
            vec![bound("a"), content(2, 1, None), no_find],
            "the saved query was not asked again: the Find was not served",
        ),
        (
            vec![
                bound("a"),
                content(2, 1, None),
                found(3, &["n", "k"]),
                unavailable(4),
            ],
            "a record that the saved query names since was not read",
        ),
    ];
    for (answers, line) in rows {
        let mut command = Command::new(&program);
        command.arg("--listing").arg(&state);
        command
            .args(["/project", QUERY])
            .args(scripted(&log, &answers));
        assert_eq!(
            ended(command),
            (0, vec![used.clone()], said(&[line])),
            "{line}"
        );
    }
}
