//! The operator's command `eidnara-host workspace import`: what of an exported file it stores under another data root, for
//! whom, and what is refused.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use daemon::kernel_route_fixtures::{read_request, route_identity, sha256_hex};
use portable_gateway::unmapped_root;
use serde_json::{Value, json};

use super::command::{Scripted, bound_as, printed};
use super::delete::put;
use super::export::*;
use super::files::send_as;
use super::isolation::{printed_pair, seed, start_for_seeding};
use super::scene::*;
use super::show::{put_for, stored};
use super::support::direct_host::{FixtureProcess, request_json, wait_for_store};
use super::support::gateway_process::{
    GatewayProcess, ended, find, handle_of, private_dir, read, show_command, workspace_command,
};
use super::workspaces::{OF_THE_STORE, missing};

const NAMED: [&str; 2] = ["--workspace", SUBJECT];
const BOTH: [&str; 2] = ["alice=alice", "bob=bob"];

/// Runs the command for the memory that `named` names.
pub fn import_of(root: &Path, named: &[&str], from: &Path, people: &[&str]) -> Ended {
    let from = from.to_str().unwrap();
    let mut args = [named, &["--operator", OPERATOR, "--from", from]].concat();
    args.extend(people.iter().flat_map(|pair| ["--principal", pair]));
    ended(workspace_command(root, "import", &args))
}

/// The two streams of an import that is done.
pub fn done(records: u64, revisions: u64, carried: u64, left: u64) -> Ended {
    let line = format!(
        "{{\"records\":{records},\"revisions\":{revisions},\"carried_for_one_person\":{carried},\"left_behind\":{left},\"state\":\"done\"}}\n"
    );
    let mut said = "eidnara-host workspace: each memory stands here as a seeded statement does: a read labels it as inferred; a search finds it, and it stands in no session's project-memory block\n".to_owned();
    if left > 0 {
        said += "eidnara-host workspace: left behind are records kept for a person whom no --principal named\n";
    }
    (0, line, said)
}

/// The streams of an import that is done and names `count` memories that lost their author.
fn without_author(count: u64, (status, line, said): Ended) -> Ended {
    let clause = format!(
        " block; {count} of them without their author, since no `--principal` names that person\n"
    );
    (status, line, said.replacen(" block\n", &clause, 1))
}

/// An import that refuses the file or the target for `reason`.
fn not_taken(reason: &str) -> Ended {
    refused(&format!("import refused: {reason}"))
}

/// An import that stops at an id which the data root holds elsewhere.
fn held_elsewhere(line: u64, stored: u64) -> Ended {
    let line = format!(
        "eidnara-host workspace: import stopped at line {line}: this data root already holds that memory's id, in another workspace or in a record that is hidden here; {stored} lines are stored\n"
    );
    (1, String::new(), line)
}

/// Archives the memory that `named` names, writes it to `to` and ends the archive. Returns the file's text.
pub fn hand_out(root: &Path, named: &[&str], to: &Path) -> String {
    set(root, "archive", named);
    let (status, _, stderr) = export_of(root, named, to);
    assert_eq!(status, 0, "{stderr}");
    set(root, "restore", named);
    std::fs::read_to_string(to).unwrap()
}

/// A whole file of `lines`.
fn file_of(lines: &[Value]) -> String {
    let mut file = "{\"form\":\"eidnara-workspace-memory\",\"version\":1}\n".to_owned();
    for line in lines {
        file += &format!("{line}\n");
    }
    let (count, digest) = (lines.len(), sha256_hex(file.as_bytes()));
    file + &format!("{{\"lines\":{count},\"sha256\":\"{digest}\"}}\n")
}

/// A live line of the workspace's own record `id`.
fn line_of(id: &str) -> Value {
    json!({
        "object_id": id, "decision_id": format!("{id}, its second id"), "revision": 0, "lineage": "eidnara_memory",
        "source_kind": "assistant", "category": "DECISION", "sensitivity": "normal", "summary": prose(id, 12),
        "rationale": "", "state": "live",
    })
}

/// The answers to a Read of each of `keys` by a binding of `person` to the subject, less the request's own id.
fn read_as(root: &Path, person: &str, keys: &[(String, u64)]) -> Vec<Value> {
    let mut gateway = GatewayProcess::start(root, &[]);
    let bound = gateway.exchange(&bound_as((SUBJECT, person)));
    let handle = handle_of(&bound, "b-1");
    let numbered = keys.iter().enumerate();
    let answers = numbered.map(|(at, (key, revision))| {
        let mut answer = gateway.exchange(&read(&format!("r-{at}"), &handle, key, *revision));
        answer["request_id"] = Value::Null;
        answer
    });
    let answers = answers.collect();
    assert_eq!(gateway.finish().0, 0);
    answers
}

/// Two data roots, each with its daemon, and the file of the memories that [`lay_records`] laid under the first.
struct Roots {
    first: PathBuf,
    second: PathBuf,
    file: PathBuf,
    text: String,
    source: FixtureProcess,
    target: FixtureProcess,
    _state: tempfile::TempDir,
}

impl Roots {
    async fn lay() -> Self {
        let state = private_dir();
        let [first, second] = ["a", "b"].map(|name| root_of(&state).join(name));
        for root in [&first, &second] {
            let mut owner_only = std::fs::DirBuilder::new();
            std::os::unix::fs::DirBuilderExt::mode(&mut owner_only, 0o700);
            owner_only.create(root).unwrap();
        }
        let source = start_for_seeding(&first).await;
        let target = start_for_seeding(&second).await;
        lay_records(&source).await;
        let file = root_of(&state).join("memories");
        let text = hand_out(&first, &NAMED, &file);
        Self {
            first,
            second,
            file,
            text,
            source,
            target,
            _state: state,
        }
    }

    /// The place of a file that holds `text`.
    fn file_with(&self, name: &str, text: impl AsRef<[u8]>) -> PathBuf {
        let place = self.file.with_file_name(name);
        std::fs::write(&place, text).unwrap();
        place
    }

    fn end(self) {
        self.source.shutdown();
        self.target.shutdown();
    }
}

/// The key and the revision of each record of [`lay_records`].
fn keys_of(prefix: &str, count: usize) -> Vec<(String, u64)> {
    (0..count)
        .map(|at| {
            let is_second = prefix == "shared" && at < 2;
            (format!("{prefix}{at}"), if is_second { 2 } else { 1 })
        })
        .collect()
}

/// Behind an import with both persons named, each of them is answered a Read of each of the 15 keys as under the first
/// data root, byte for byte: ten records at the source's revision, the corrected one at its second, and nothing for the
/// retired one and the other's four. An export of the target gives the first file again, the earlier texts and the retired
/// record among its lines.
///
/// Rejects a copy that gives each record a new key at revision 1, one without the earlier texts, and one that brings a
/// retired record back.
#[tokio::test]
async fn an_import_keeps_keys_and_revisions() {
    let roots = Roots::lay().await;
    let keys = [keys_of("shared", 7), keys_of("hers", 4), keys_of("his", 4)].concat();
    let served = |root: &Path| ["alice", "bob"].map(|person| read_as(root, person, &keys));
    let told = served(&roots.first);
    let moved = json!({"request_id": null, "outcome": "changed", "key": "shared0", "revision": 2});
    let earlier = |root: &Path| read_as(root, "alice", &[("shared0".to_owned(), 1)]).remove(0);
    assert_eq!(earlier(&roots.first), moved);
    for answers in &told {
        let content = answers
            .iter()
            .filter(|answer| answer["outcome"] == "content");
        assert_eq!((answers.len(), content.count()), (15, 10), "{answers:?}");
        assert_eq!(answers[0]["revision"], 2, "{answers:?}");
    }
    let imported = import_of(&roots.second, &NAMED, &roots.file, &BOTH);
    assert_eq!(imported, done(15, 17, 8, 0));
    assert_eq!(served(&roots.second), told);
    assert_eq!(earlier(&roots.second), moved);
    let again = hand_out(&roots.second, &NAMED, &roots.file.with_file_name("again"));
    assert_eq!(again, roots.text);
    roots.end();
}

/// With one person named under a new name and the other not, the new name is served the first one's four records, with
/// that name as their author, and the old names are served none of the eight. The commit log names her as the actor of her
/// four lines. No line of the target holds the second one's records, and the operator is told that four are left.
///
/// Rejects a carry under the same name with no word of the operator's, since that name can be another person here, one
/// that stores a person's record for the whole workspace, and an audit that names the program where a person's route wrote.
#[tokio::test]
async fn an_own_record_is_carried_only_where_its_new_person_is_named() {
    let roots = Roots::lay().await;
    let imported = import_of(&roots.second, &NAMED, &roots.file, &["alice=ada=1"]);
    assert_eq!(imported, done(11, 13, 4, 4));
    // The commit log names the new person as the actor of each of her four lines, and the program for the ten others.
    let commits = |of: &str| {
        let sql = "SELECT COUNT(*) FROM commit_log WHERE producer='eidnara-host' AND cause='workspace_import'";
        count(&roots.second, &format!("{sql}{of}"))
    };
    let by_actor = [" AND actor='ada=1'", " AND actor='eidnara-host'", ""].map(commits);
    assert_eq!(by_actor, [4, 10, 14]);
    let own = [keys_of("hers", 4), keys_of("his", 4)].concat();
    let hers = read_as(&roots.second, "ada=1", &own);
    for (at, answer) in hers[..4].iter().enumerate() {
        let provenance = &answer["provenance"];
        assert_eq!(
            answer["content"]["summary"],
            prose(&format!("hers{at}"), 12)
        );
        assert_eq!(
            [&provenance["author"], &provenance["applies_to"]],
            ["ada=1", "ada=1"]
        );
    }
    let others = ["alice", "bob", "carol"].map(|person| read_as(&roots.second, person, &own));
    let none = others.iter().flatten().chain(&hers[4..]);
    assert_eq!(none.filter(|answer| missing(answer)).count(), 28);
    let shared = keys_of("shared", 7);
    let common = read_as(&roots.second, "carol", &shared);
    assert_eq!(common, read_as(&roots.first, "carol", &shared));
    let target = hand_out(&roots.second, &NAMED, &roots.file.with_file_name("again"));
    let lines = revisions(&target);
    assert_eq!(lines.len(), 13);
    assert!(
        !target.contains("his0") && !target.contains(ALICE),
        "{target}"
    );
    roots.end();
}

/// What [`stored`] finds under `root`, less the store's own position: the daemon moves it behind a commit of its own time.
fn standing_in(root: &Path) -> ([BTreeMap<String, Vec<String>>; 2], Vec<PathBuf>) {
    let (mut rows, names) = stored(root);
    rows[0].retain(|table, _| !OF_THE_STORE.contains(&table.as_str()));
    (rows, names)
}

/// The first run's line is read by nobody, so it says so, and it is done: the rows of both stores under the target and the
/// names under it are equal behind a second run. They are behind a third as well, ahead of which the user of the target
/// rejected an imported memory: no read shows that one, and its line is answered from its receipt. A Put of the seeding mode
/// that the first data root took is refused under the second, which holds the memory's id, and stores nothing. One whose
/// memory was left behind is stored there, and the first data root still answers it from its receipt.
///
/// Rejects an import that prints ahead of its writes, one whose keys differ from run to run, one that brings back a memory
/// that the user rejected since, and a target that answers a write from the first data root's receipt.
#[tokio::test]
async fn an_import_sent_again_stores_nothing_twice() {
    let roots = Roots::lay().await;
    let (first, second) = (&roots.first, &roots.second);
    let write = super::isolation::put("seeded", "a seeded statement");
    let write = json!({"workspace": SUBJECT, "write": write});
    let sent = seed(first, &write);
    assert_eq!(sent.0, 0, "{}", sent.2);
    let file = roots.file.with_file_name("seeded");
    hand_out(first, &NAMED, &file);
    let told = done(16, 18, 8, 0);
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let args = ["--operator", OPERATOR, "--from", file.to_str().unwrap()];
    let people = ["--principal", BOTH[0], "--principal", BOTH[1]];
    let args = [&NAMED[..], &args, &people].concat();
    let unread = workspace_command(second, "import", &args)
        .stdout(writer)
        .output()
        .unwrap();
    let said =
        "eidnara-host workspace: the import is done, and its line was not printed: broken pipe\n";
    let unread = (
        unread.status.code(),
        String::from_utf8(unread.stderr).unwrap(),
    );
    assert_eq!(unread, (Some(1), said.to_owned()));
    let behind = standing_in(second);
    assert_eq!(import_of(second, &NAMED, &file, &BOTH), told);
    assert_eq!(standing_in(second), behind);

    let mut own = json!({"workspace": SUBJECT, "write": super::isolation::put("own", "her note")});
    (own["author"], own["own"]) = (json!("alice"), json!(true));
    let hers = seed(first, &own);
    assert_eq!(hers.0, 0, "{}", hers.2);
    let left = roots.file.with_file_name("left");
    hand_out(first, &NAMED, &left);
    assert_eq!(
        import_of(second, &NAMED, &left, &["bob=bob"]),
        done(12, 14, 4, 5)
    );
    assert_eq!(seed(second, &own), hers);
    assert_eq!(seed(first, &own), hers);
    let behind = standing_in(second);

    let taken =
        "eidnara-host gateway: seeding rejected (invalid: already_exists); nothing was written\n";
    assert_eq!(seed(second, &write), (1, String::new(), taken.to_owned()));
    assert_eq!(standing_in(second), behind);
    assert_eq!(seed(first, &write), sent);

    let project = unmapped_root(SUBJECT);
    let reject = mark("shared2", "explicit_reject");
    put(&roots.target, &project, "reject", vec![reject]).await;
    let behind = standing_in(second);
    assert_eq!(import_of(second, &NAMED, &file, &BOTH), told);
    assert_eq!(standing_in(second), behind);
    let rejected = read_as(second, "alice", &[("shared2".to_owned(), 1)]);
    assert!(missing(&rejected[0]), "{rejected:?}");
    roots.end();
}

/// Asserts that an import of `file` ends with `expected` and changes no row of the stores under `root`.
fn assert_refused(root: &Path, named: &[&str], file: &Path, people: &[&str], expected: Ended) {
    let ahead = standing_in(root);
    assert_eq!(import_of(root, named, file, people), expected);
    assert_eq!(standing_in(root), ahead, "{expected:?}");
}

/// A file that is cut or has another byte, a whole file ahead of further bytes or a byte past the bound, one of another
/// form, of another version, with a word that the form does not know or with a corrected line that nothing replaces, one
/// with an id on two lines, with an id, a lineage or a text that no commit takes, and one that is not there; a target that
/// is archived, that holds a key with another text, as the correction of another line or for another person, or that
/// holds more than a page or would with the file; a run behind the erase of an imported memory; the file's own data root,
/// into another workspace and, behind a delete, into the same one and into that other one, which brings nothing back; and
/// a daemon that is gone. Each ends with status 1 and its own line, and no row changes.
///
/// Rejects a reader that takes a part of a file for the whole, one that finds a line's fault behind the first write, a
/// second text, a second predecessor or a second person under one key in silence, a page bound that is asked of the file
/// or of the target alone, and an erased or a deleted memory that comes back.
#[tokio::test]
async fn a_file_that_is_not_whole_is_refused_with_nothing_written() {
    let roots = Roots::lay().await;
    let (first, second, text) = (&roots.first, &roots.second, &roots.text);
    let lines = revisions(text);
    let changed = |at: usize, member: &str, value: Value| {
        let mut lines = lines.clone();
        lines[at][member] = value;
        file_of(&lines)
    };
    let (not_whole, other_form) = ("the file is not whole", "the file is of another form");
    let unfit =
        |line| format!("the file holds a memory that this build does not store (line {line})");
    let (long_id, long_lineage, long_text) = (unfit(17), unfit(7), unfit(4));
    let mut long = lines.clone();
    long[3]["rationale"] = json!("x".repeat(8 << 20));
    long[3]["source_kind"] = json!("verifier");
    let half = text.lines().take(9).map(|line| format!("{line}\n"));
    for (file, reason) in [
        (text[..text.len() / 2].to_owned(), not_whole),
        (half.collect(), not_whole),
        (text.lines().next().unwrap().to_owned() + "\n", not_whole),
        (changed(8, "own", Value::Null), other_form),
        (changed(8, "author", Value::Null), other_form),
        (changed(3, "replaces", Value::Null), other_form),
        (text.trim_end().to_owned(), not_whole),
        (text.replacen("\"lines\":17", "\"lines\":16", 1), not_whole),
        (file_of(&long), other_form),
        (changed(15, "revision", json!(1)), other_form),
        (changed(15, "lineage", json!("a-note")), other_form),
        (changed(15, "source_kind", json!("user")), other_form),
        (changed(0, "state", json!("live")), other_form),
        (text.replacen("shared30000", "shared30001", 1), not_whole),
        (
            text.replacen("workspace-memory", "workspace-notes", 1),
            other_form,
        ),
        (
            text.replacen("\"version\":1", "\"version\":2", 1),
            other_form,
        ),
        (changed(3, "source_kind", json!("verifier")), other_form),
        (changed(3, "sensitivity", json!("secret")), other_form),
        (changed(3, "person", json!("alice")), other_form),
        (changed(3, "state", json!("corrected")), other_form),
        (changed(15, "replaces", json!("shared3")), other_form),
        (changed(15, "own", json!(ALICE)), other_form),
        (
            changed(16, "object_id", json!("x".repeat(513))),
            long_id.as_str(),
        ),
        (
            changed(6, "lineage", json!("x".repeat(8193))),
            long_lineage.as_str(),
        ),
        (
            changed(3, "summary", json!("x".repeat((512 << 10) + 1))),
            long_text.as_str(),
        ),
        (
            changed(3, "rationale", json!("x".repeat((512 << 10) + 1))),
            long_text.as_str(),
        ),
        (
            file_of(&[lines.as_slice(), &lines[3..4]].concat()),
            other_form,
        ),
    ] {
        let file = roots.file_with("refused", file);
        assert_refused(second, &NAMED, &file, &BOTH, not_taken(reason));
    }
    let absent = roots.file.with_file_name("absent");
    let unread = refused("import refused with file_not_read");
    assert_refused(second, &NAMED, &absent, &BOTH, unread);
    let other = ["--workspace", "workspace-b"];
    assert_refused(first, &other, &roots.file, &BOTH, held_elsewhere(1, 0));
    set(second, "archive", &NAMED);
    let archived = not_taken("the workspace is archived");
    assert_refused(second, &NAMED, &roots.file, &BOTH, archived);
    set(second, "restore", &NAMED);

    let done = done(15, 17, 8, 0);
    // A whole file of `length` bytes, by spaces behind its last revision.
    let whole = |length: usize| {
        let body = roots.text.rsplitn(3, '\n').last().unwrap();
        let body = format!("{body}{}\n", " ".repeat(length - roots.text.len()));
        let digest = sha256_hex(body.as_bytes());
        format!("{body}{{\"lines\":17,\"sha256\":\"{digest}\"}}\n")
    };
    // The page of an export holds at most 8 MiB of lines, and the first and the last line of its file stand in a ninth.
    let most = 9 << 20;
    assert_eq!(whole(most).len(), most);
    let further = "a further line\n";
    for longer in [
        whole(most + 1) + further,
        whole(most) + further,
        whole(most + 1),
    ] {
        let longer = roots.file_with("longer", longer);
        assert_refused(second, &NAMED, &longer, &BOTH, not_taken(not_whole));
    }
    let longest = roots.file_with("longest", whole(most));
    assert_eq!(import_of(second, &NAMED, &longest, &BOTH), done);
    let ahead = |text: String| {
        let lines = [vec![line_of("fresh")], revisions(&text)].concat();
        roots.file_with("another", file_of(&lines))
    };
    let text = not_taken("the workspace holds a memory of the file with another text");
    for (member, value) in [
        ("summary", json!("another text")),
        ("rationale", json!("another text")),
        ("category", json!("CONSTRAINT")),
        ("revision", json!(2)),
        ("decision_id", json!("another id")),
        ("lineage", json!("a-note")),
        ("source_kind", json!("user")),
    ] {
        let another = ahead(changed(3, member, value));
        assert_refused(second, &NAMED, &another, &BOTH, text.clone());
    }
    // The shown line as the correction of one that the target lacks.
    let mut before = line_of("before");
    before["state"] = json!("corrected");
    let mut corrects = [vec![before], lines.clone()].concat();
    corrects[4]["replaces"] = json!("before");
    let corrects = roots.file_with("another", file_of(&corrects));
    assert_refused(second, &NAMED, &corrects, &BOTH, text);
    let person = not_taken("the workspace holds a memory of the file for another person");
    let again = ahead(roots.text.clone());
    assert_refused(second, &NAMED, &again, &["alice=ada"], person);
    let project = unmapped_root(SUBJECT);
    put(&roots.target, &project, "erase", vec![erase("shared4")]).await;
    assert_refused(second, &NAMED, &roots.file, &BOTH, held_elsewhere(5, 16));

    set(first, "delete-memory", &NAMED);
    for named in [&NAMED, &other] {
        assert_refused(first, named, &roots.file, &BOTH, held_elsewhere(1, 0));
    }
    let keys = [keys_of("shared", 7), keys_of("hers", 4)].concat();
    let gone = read_as(first, "alice", &keys);
    assert!(gone.iter().all(missing), "{gone:?}");

    let page = |count: usize| {
        let mut lines: Vec<Value> = (0..count).map(|at| line_of(&format!("n{at}"))).collect();
        lines[0]["object_id"] = json!("bom_reserved");
        lines.extend_from_slice(&revisions(&roots.text)[2..4]);
        roots.file_with("page", file_of(&lines))
    };
    let more = not_taken("the workspace holds more than one import can read");
    assert_refused(second, &NAMED, &page(8192 - 15), &BOTH, more.clone());
    let refused_line =
        "eidnara-host workspace: import stopped at line 1 with invalid_input; 2 lines are stored\n";
    let refused_line = (1, String::new(), refused_line.to_owned());
    assert_refused(second, &NAMED, &page(8192 - 16), &BOTH, refused_line);

    let wide = ["--workspace", "wide"];
    for at in 0..19 {
        let spec = spec(&format!("wide{at}"), 1, &"\" ".repeat(150_000), "");
        let insert = json!({"op": "insert_decision", "spec": spec});
        put(
            &roots.target,
            &unmapped_root("wide"),
            &format!("wide{at}"),
            vec![insert],
        )
        .await;
    }
    assert_refused(second, &wide, &roots.file, &BOTH, more);
    let (second, file) = (second.clone(), roots.file.clone());
    let Roots {
        source,
        target,
        _state,
        ..
    } = roots;
    source.shutdown();
    target.shutdown();
    let unreached = refused("import refused with daemon_unreachable");
    assert_refused(&second, &NAMED, &file, &BOTH, unreached);
}

/// The daemon's store fails one write in the middle of a run: the line names the revision and how many of the file's stand.
/// Behind the repair the same command stores the others, and the target gives the file that it was given, no line of it
/// twice.
///
/// Rejects a run that says that nothing was written where a part was, and one that starts again from the first line and
/// stops there.
#[tokio::test]
async fn a_run_that_stopped_goes_on_with_the_same_command() {
    let roots = Roots::lay().await;
    let raw = rusqlite::Connection::open(roots.second.join(KERNEL_STORE)).unwrap();
    let fails = "CREATE TRIGGER fails BEFORE INSERT ON object_registry WHEN NEW.object_id='his1'
                 BEGIN SELECT json('{'); END";
    raw.execute_batch(fails).unwrap();
    let import = || import_of(&roots.second, &NAMED, &roots.file, &BOTH);
    let (status, stdout, stderr) = import();
    assert_eq!((status, stdout.as_str()), (1, ""), "{stderr}");
    let ahead = "eidnara-host workspace: import stopped at line 13 with ";
    let behind = "; 12 lines are stored; run the same command again\n";
    let word = (stderr.strip_prefix(ahead)).and_then(|line| line.strip_suffix(behind));
    assert!(
        word.is_some_and(|word| !word.contains([' ', ';'])),
        "{stderr}"
    );
    let part = roots.file.with_file_name("part");
    let part = revisions(&hand_out(&roots.second, &NAMED, &part));
    let mut ahead = revisions(&roots.text)[..12].to_vec();
    for corrected in &mut ahead[..2] {
        corrected["state"] = json!("live");
    }
    assert_eq!(part, ahead);
    raw.execute_batch("DROP TRIGGER fails").unwrap();
    assert_eq!(import(), done(15, 17, 8, 0));
    let again = roots.file.with_file_name("again");
    assert_eq!(hand_out(&roots.second, &NAMED, &again), roots.text);
    roots.end();
}

/// A host that answers the read of the target as told, and the read that holds a route to its root with the same words, in
/// which the two numbers of that read are missing: the import is refused and sends no commit over the person's route.
///
/// Rejects an import that takes the root of a person's route on trust, whose records the daemon would then store where that
/// route is pinned.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn no_commit_goes_over_a_route_whose_root_is_not_confirmed() {
    let state = private_dir();
    let root = root_of(&state);
    let page = json!({"state": {"kind": "available"}, "rows": [], "left_out": {}, "archive": {"state": "open"}});
    let host = Scripted {
        answer: Arc::new(Mutex::new(Ok(page))),
        requests: Arc::default(),
        routes: Arc::default(),
    };
    let own = host_runtime::wire_digest().to_owned();
    let (stop, running) = host.serve(&root, Some(own)).await;
    let file = root.join("memories");
    let mut hers = line_of("hers");
    hers["own"] = json!(ALICE);
    std::fs::write(&file, file_of(&[hers])).unwrap();
    let told = import_of(&root, &NAMED, &file, &["alice=ada"]);
    assert_eq!(told, refused("import refused with unrecognized_answer"));
    let requests = std::mem::take(&mut *host.requests.lock().unwrap());
    let methods: Vec<&Value> = requests.iter().map(|request| &request["method"]).collect();
    assert_eq!(methods, ["kernel.project.export", "kernel.project.show"]);
    stop.cancel();
    running.await.unwrap().expect("the host ends");
}

/// The term of `ada` as `sha256sum` gives it, in the way of [`ALICE`].
const ADA: &str = "principal:87edf5f6150809ab8038697aa85808565cdbe2d21424f6be8bb46a04678fea6d";

/// A record of the workspace names its new author on its first line, and on a later one only where it is of the agent's
/// memory tool; an author whom no `--principal` names is left out. A line of a lower class than the one before it stands
/// at that one's class, and one of another category in its own. A line that stands live where the file retires it, as
/// behind a run that stopped there, is retired by the next run. An id that is the daemon's own stops the run at its line.
/// A run that names an author whom an earlier one did not finds that one's receipt for a memory that no read shows since,
/// and counts a record as without its author where any of its lines lacks the author.
///
/// Rejects a correction sent on the route of a person whom the daemon refuses it, an author's old name or term under the
/// new data root, a line number among the carried lines alone, a run that takes a line for done by its text alone, one
/// that can never carry a person's records once their shared memory is rejected, a memory stored without its author
/// where the daemon refused that author's name, and a count of lost authors by each record's last line alone.
#[tokio::test]
async fn a_line_is_stored_by_the_rules_of_the_target() {
    let state = private_dir();
    let root = root_of(&state);
    let daemon = start_for_seeding(&root).await;
    let file = root.join("memories");
    let line = |id: &str, author: &str, lineage: &str, changes: Value| {
        let mut line = line_of(id);
        (line["author"], line["lineage"]) = (json!(author), json!(lineage));
        for (member, value) in changes.as_object().unwrap() {
            line[member] = value.clone();
        }
        line
    };
    let behind = |id: &str| json!({"replaces": id, "revision": 7, "category": "CONSTRAINT"});
    let first = json!({"state": "corrected", "sensitivity": "sensitive"});
    let tool = "eidnara_memory";
    let masked = "deploys with GPG_PASSPHRASE=<REDACTED:password> set";
    let mut lines = vec![
        line("note", ALICE, "a-note", first.clone()),
        line("note2", ALICE, "a-note", behind("note")),
        line("tool", ALICE, tool, first),
        line("tool2", ALICE, tool, behind("tool")),
        line("ended", ALICE, "a-note", json!({"state": "retired"})),
        line("his", BOB, tool, json!({})),
        line(
            "last",
            BOB,
            tool,
            json!({"source_kind": "user", "summary": masked}),
        ),
    ];
    for (id, person) in [("hers", ALICE), ("theirs", BOB)] {
        let own = json!({"own": person, "state": "corrected"});
        lines.push(line(id, person, tool, own));
        let ended = json!({"own": person, "state": "retired", "replaces": id, "revision": 2});
        lines.push(line(&format!("{id}2"), person, tool, ended));
    }
    let import = |lines: &[Value], people: &[&str]| {
        std::fs::write(&file, file_of(lines)).unwrap();
        import_of(&root, &NAMED, &file, people)
    };
    let export = || {
        let again = root.join("again");
        let shown = revisions(&hand_out(&root, &NAMED, &again));
        std::fs::remove_file(again).unwrap();
        shown
    };
    assert_eq!(import(&[], &[]), done(0, 0, 0, 0));
    assert_eq!(
        import(&lines, &["alice=ada"]),
        without_author(2, done(6, 9, 1, 1))
    );
    let mut expected = lines[..9].to_vec();
    for at in [7, 8] {
        expected[at]["own"] = json!(ADA);
    }
    for at in [0, 2, 3, 4, 7, 8] {
        expected[at]["author"] = json!(ADA);
    }
    for at in [1, 5, 6] {
        expected[at].as_object_mut().unwrap().remove("author");
    }
    for at in [1, 3] {
        expected[at]["sensitivity"] = json!("sensitive");
    }
    assert_eq!(export(), expected);

    lines[6]["state"] = json!("retired");
    expected[6]["state"] = json!("retired");
    assert_eq!(
        import(&lines, &["alice=ada"]),
        without_author(2, done(6, 9, 1, 1))
    );
    assert_eq!(export(), expected);

    lines.push(line("bom_reserved", BOB, tool, json!({})));
    let stopped = "eidnara-host workspace: import stopped at line 12 with invalid_input; 9 lines are stored\n";
    assert_eq!(
        import(&lines, &["alice=ada"]),
        (1, String::new(), stopped.to_owned())
    );
    assert_eq!(export(), expected);

    let name = format!("alice={}", flagged());
    let refused =
        "eidnara-host workspace: import stopped at line 1 with invalid_input; 0 lines are stored\n";
    let refused = (1, String::new(), refused.to_owned());
    let named = line("named", ALICE, tool, json!({}));
    assert_eq!(import(std::slice::from_ref(&named), &[&name]), refused);
    assert_eq!(export(), expected);
    // The second run names nobody, and the author that the first one stored stands.
    for people in [&["alice=ada"][..], &[]] {
        let told = import(std::slice::from_ref(&named), people);
        assert_eq!(told, done(1, 1, 0, 0));
    }
    let elsewhere = ["--workspace", "workspace-b"];
    let stopped = import_of(&root, &elsewhere, &file, &["alice=ada"]);
    assert_eq!(stopped, held_elsewhere(1, 0));

    let lines = [
        line("open", ALICE, tool, json!({"state": "corrected"})),
        line("open2", ALICE, tool, behind("open")),
        line("both", ALICE, tool, json!({"state": "corrected"})),
        line("both2", BOB, tool, behind("both")),
        line("mixed", BOB, tool, json!({"state": "corrected"})),
        line("mixed2", ALICE, tool, behind("mixed")),
        line("kept", ALICE, tool, json!({"own": ALICE})),
    ];
    assert_eq!(import(&lines, &[]), without_author(3, done(3, 6, 0, 1)));
    let reject = vec![mark("open2", "explicit_reject")];
    put(&daemon, &unmapped_root(SUBJECT), "reject", reject).await;
    // Of `both` the last line lacks its author, of `mixed` the first one.
    let told = without_author(2, done(4, 7, 1, 0));
    assert_eq!(import(&lines, &["alice=ada"]), told);
    daemon.shutdown();
}

/// The term of the name of 256 bytes `n`, in the way of [`ALICE`]: `printf 'eidnara.principal.v1\0\0\0\0\0\0\1\0'` and the
/// name.
const LONGEST: &str = "principal:741fa2293209eb06d3be8a6076a77184836a80ef5298e6b7ea126c61fd9acb7f";

/// A key of 512 bytes, a lineage of 8,192, a text of 512 KiB and a name of 256 bytes are the longest that a commit and a
/// Bind take. A file that holds them is stored whole, the record of the person with the longest name among them, and the
/// target gives the file's lines again.
///
/// Rejects a bound that is asked one byte early: it refuses a memory that the daemon of the first data root stored, or a
/// name that a Bind takes.
#[tokio::test]
async fn a_memory_of_the_longest_lengths_is_carried() {
    let state = private_dir();
    let root = root_of(&state);
    let daemon = start_for_seeding(&root).await;
    let mut keyed = line_of(&"k".repeat(512));
    keyed["lineage"] = json!("l".repeat(8192));
    let mut wide = line_of("wide");
    wide["summary"] = json!("x".repeat(512 << 10));
    let mut hers = line_of("hers");
    (hers["own"], hers["author"]) = (json!(ALICE), json!(ALICE));
    hers["rationale"] = json!("x".repeat(512 << 10));
    let mut lines = [keyed, wide, hers];
    let file = root.join("memories");
    std::fs::write(&file, file_of(&lines)).unwrap();
    let name = "n".repeat(256);
    let people = [format!("alice={name}"), format!("{name}=bob")];
    let people = people.each_ref().map(String::as_str);
    assert_eq!(import_of(&root, &NAMED, &file, &people), done(3, 3, 1, 0));
    (lines[2]["own"], lines[2]["author"]) = (json!(LONGEST), json!(LONGEST));
    let shown = revisions(&hand_out(&root, &NAMED, &root.join("again")));
    assert_eq!(shown, lines);
    daemon.shutdown();
}

/// A project that is handed out by its directory is taken in by the directory of a clone at another path, where a look by
/// that directory counts its memories, and nothing stands under the id that was typed beside it. A directory below the
/// clone's root is refused.
///
/// Rejects an import that stores a project's memories under an id that no session of the project reads.
#[tokio::test]
async fn a_project_is_handed_over_by_its_directory() {
    let roots = Roots::lay().await;
    let project = |name: &str| {
        let project = roots.file.with_file_name(name);
        std::fs::create_dir_all(project.join(".git")).unwrap();
        project
    };
    let (project, clone) = (project("project"), project("clone"));
    let notes = ["one", "two"].map(|id| insert(id, id));
    put(&roots.source, &project, "notes", notes.to_vec()).await;
    put_for(&roots.source, &project, "alice", &["three".to_owned()]).await;
    let below = clone.join(".git");
    let [from, to, below] = [&project, &clone, &below].map(|directory| {
        [
            "--workspace",
            "any id",
            "--directory",
            directory.to_str().unwrap(),
        ]
    });
    let file = roots.file.with_file_name("handed");
    hand_out(&roots.first, &from, &file);
    let inside = format!(
        "import refused: {0}/.git is inside {0}, and the import would add to all memory of {0}; give that folder if you mean it",
        clone.display()
    );
    assert_refused(&roots.second, &below, &file, &[], refused(&inside));
    let imported = import_of(&roots.second, &to, &file, &["alice=ada"]);
    assert_eq!(imported, done(3, 3, 1, 0));
    let count = |named: &[&str]| {
        let (_, line, _) = ended(show_command(&roots.second, named));
        serde_json::from_str::<Value>(&line).unwrap()["memories"].clone()
    };
    assert_eq!((count(&to), count(&to[..2])), (json!(3), json!(0)));
    roots.end();
}

/// The answer to a pass of a new session of `person`, whose text holds the session's `<project-memory>` block.
async fn pass(daemon: &FixtureProcess, project: &Path, person: &str) -> String {
    let client = daemon.client().await;
    let target = host_runtime::RouteTarget {
        module_id: "context".to_owned(),
        kind: host_runtime::TargetKind::ToolProvider,
    };
    let mut identity = route_identity(project, "pi", "asks");
    identity.principal = Some(person.to_owned());
    let route = client.open_route(target, identity).await.unwrap();
    wait_for_store(&client, route, "asks").await;
    let content = json!([{"kind": {"type": "text", "text": "Please tidy the headings."}}]);
    let request = json!({
        "kind": "transform", "boundary": null, "base_revision": "base-1", "session_id": "asks",
        "serializer_profile": "owned-llmrunner", "render_config": "config-1",
        "messages": [{"mid": "m-1", "ck": {"role": "user", "content": content}}],
    });
    let answer = request_json(&client, route, request).await;
    let served = (&answer["status"], &answer["project_memory"]["kind"]);
    assert_eq!(served, (&json!("ok"), &json!("canonical")), "{answer}");
    client.close().await.expect("the client closes");
    answer.to_string()
}

/// A fact that alice stated stands approved in the source, and her next session there has it in its block. Behind the
/// import her Read of it gives the label that her Read of a statement seeded into the target gives, a Find returns it, and
/// no part of her next pass holds it.
///
/// Rejects an import that makes a memory stand as approved with no statement of the user's beside it, and one that no
/// search finds.
#[tokio::test]
async fn an_imported_record_reads_as_a_seeded_statement_does() {
    let states = [(); 2].map(|()| private_dir());
    let [first, second] = states.each_ref().map(root_of);
    let [source, target] =
        [&first, &second].map(|root| FixtureProcess::start_folding_at(root.clone()));
    let project = unmapped_root(SUBJECT);
    capture_one_and_leave_one(&source, &project, "alice").await;
    let block = pass(&source, &project, "alice").await;
    assert!(
        block.contains("<project-memory>") && block.contains(CAPTURED),
        "{block}"
    );
    let file = first.join("memories");
    let lines = revisions(&hand_out(&first, &NAMED, &file));
    assert_eq!(lines.len(), 1, "{lines:?}");
    let key = (lines[0]["object_id"].as_str().unwrap().to_owned(), 1);
    let label = |root: &Path, key: &(String, u64)| {
        let answer = read_as(root, "alice", std::slice::from_ref(key)).remove(0);
        assert_eq!(answer["outcome"], "content", "{answer}");
        answer["provenance"]["label"].clone()
    };
    assert_ne!(label(&first, &key), "inferred");

    let read = read_request(&project, "operator", "explicit_search", None);
    send_as(&target, &project, None, read).await;
    let imported = import_of(&second, &NAMED, &file, &["alice=alice"]);
    assert_eq!(imported, done(1, 1, 1, 0));
    std::fs::write(second.join("eidnara/portable-seeding.marker"), b"").unwrap();
    let write = super::isolation::put("seeded", "a seeded statement");
    let write = json!({"workspace": SUBJECT, "write": write});
    let seeded = printed_pair(&printed(&seed(&second, &write).1));
    assert_eq!(label(&second, &key), "inferred");
    assert_eq!(label(&second, &seeded), "inferred");
    let block = pass(&target, &project, "alice").await;
    assert!(!block.contains("4321zq"), "{block}");
    let mut gateway = GatewayProcess::start(&second, &[]);
    let bound = gateway.exchange(&bound_as((SUBJECT, "alice")));
    let handle = handle_of(&bound, "b-1");
    let found = gateway.exchange(&find("f-1", &handle, "staging deploy"));
    assert_eq!(found["results"][0]["key"], key.0, "{found}");
    assert_eq!(gateway.finish().0, 0);
    source.shutdown();
    target.shutdown();
}

/// A wrong argument is a usage error with status 2 that repeats no value: a pair with no `=`, with an empty side or with a
/// name past a Bind's bound, one old name twice, `--principal` in the place of another value, and a workspace, a directory
/// or an operator that no other act of the entry takes.
///
/// Rejects a parser that takes the last of two new names, one that drops a pair which it cannot read, and one that sends
/// on an id which the entry refuses everywhere else.
#[test]
fn a_wrong_argument_of_import_is_a_usage_error() {
    let state = tempfile::tempdir().expect("a data root");
    let root = root_of(&state);
    let whole = [
        "--workspace",
        "zebrine",
        "--operator",
        "zebrine",
        "--from",
        "zebrine",
    ];
    let wide = format!("zebrine={}", "n".repeat(257));
    let (wide_id, wide_operator) = ("w".repeat(257), "o".repeat(513));
    let operator = "--operator requires 1 to 512 bytes that are not all blank";
    let pair = "--principal requires <old>=<new>, each of 1 to 256 bytes";
    for (args, further, reason) in [
        (&whole[..4], &[][..], "workspace import requires --from"),
        (&whole[..2], &[], "workspace import requires --operator"),
        (&whole[2..], &[], "workspace import requires --workspace"),
        (
            &whole[2..],
            &["--workspace", &wide_id],
            "--workspace requires 1 to 256 bytes",
        ),
        (
            &whole,
            &["--directory", "zebrine"],
            "--directory requires an absolute path of at most 4096 bytes",
        ),
        (
            &whole[4..],
            &["--workspace", "w", "--operator", " "],
            operator,
        ),
        (
            &whole[4..],
            &["--workspace", "w", "--operator", &wide_operator],
            operator,
        ),
        (&whole, &["--principal", "zebrine"], pair),
        (&whole, &["--principal", "zebrine="], pair),
        (&whole, &["--principal", "=zebrine"], pair),
        (&whole, &["--principal", &wide], pair),
        (&whole, &["--principal"], pair),
        (
            &whole,
            &["--principal", "zebrine=a", "--principal", "zebrine=b"],
            "--principal names one <old> twice",
        ),
        (
            &whole[..4],
            &["--from", "--principal", "zebrine=a"],
            "--from requires a value",
        ),
        (&whole, &["--from", "zebrine"], "duplicate --from"),
        (
            &whole,
            &["--to", "zebrine"],
            "unknown workspace argument: --to",
        ),
    ] {
        let args = [args, further].concat();
        let (status, stdout, stderr) = ended(workspace_command(&root, "import", &args));
        assert_eq!((status, stdout.as_str()), (2, ""), "{args:?}: {stderr}");
        let said = format!("eidnara-host: {reason}\nusage: eidnara-host <command>\n");
        assert!(stderr.starts_with(&said), "{args:?}: {stderr}");
        assert!(!stderr.contains("zebrine"), "{stderr}");
    }
}
