//! The operator's command `eidnara-host workspace import`: what of an exported file stands under another data root behind
//! it, for whom, and what is refused. The scene's 15 memories are those of `export`.

use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use daemon::kernel_route_fixtures::{
    admission, intent, memory_decision_spec, read_request, route_identity, route_request,
    sha256_hex,
};
use host_runtime::{RouteTarget, TargetKind};
use portable_gateway::unmapped_root;
use serde_json::{Value, json};

use super::command::{Scripted, printed};
use super::delete::put;
use super::export::*;
use super::files::{commit, send, send_as, start};
use super::isolation::start_for_seeding;
use super::scene::*;
use super::show::{put_for, stored};
use super::support::direct_host::{FixtureProcess, request_json, wait_for_store};
use super::support::gateway_process::{
    GatewayProcess, bind, ended, find, gateway_command, handle_of, private_dir,
    put as statement_of, read, show_command, text, workspace_command,
};
use super::support::kernel_daemon::retire_decision;
use super::workspaces::{missing, parsed, rows};

pub const NAMED: [&str; 2] = ["--workspace", SUBJECT];
/// The word that lets a line go in with no author where no `--principal` names the author: among the persons of
/// [`import_of`] it stands alone, behind the file, where the usage has it.
const DROP: &str = "--drop-unnamed-authors";
const BOTH: [&str; 2] = ["alice=alice", "bob=bob"];

const STANDS: &str = "eidnara-host workspace: each live memory that this import stored stands here as a seeded statement does: a read labels it as inferred, or as outdated where it is work that was ended or a statement that a later one replaced or made moot\n";
const LEFT_BEHIND: &str =
    "eidnara-host workspace: left behind are records kept for a person whom no --principal named\n";

/// The term of `ada` as `sha256sum` gives it: `printf 'eidnara.principal.v1\0\0\0\0\0\0\0\3ada'`.
const ADA: &str = "principal:87edf5f6150809ab8038697aa85808565cdbe2d21424f6be8bb46a04678fea6d";

/// Two data roots, and the place of a file that goes from the first to the second.
pub struct Roots {
    pub from: PathBuf,
    pub to: PathBuf,
    pub file: PathBuf,
    pub state: tempfile::TempDir,
}

pub fn roots() -> Roots {
    let state = private_dir();
    let root = root_of(&state);
    let [from, to] = ["a", "b"].map(|name| {
        let mut owner_only = std::fs::DirBuilder::new();
        std::os::unix::fs::DirBuilderExt::mode(&mut owner_only, 0o700);
        owner_only.create(root.join(name)).expect("a data root");
        root.join(name)
    });
    let file = root.join("memories");
    Roots {
        from,
        to,
        file,
        state,
    }
}

/// `daemon` once its store is open: until then a read of it is refused.
pub async fn opened(daemon: FixtureProcess) -> FixtureProcess {
    let project = unmapped_root(SUBJECT);
    let request = read_request(&project, "operator", "explicit_search", None);
    send(&daemon, &project, request).await;
    daemon
}

/// Runs the command for the memory that `named` names: its status, its standard output, and its lines on standard error,
/// each less its end, which has to name `root`.
pub fn import_of(root: &Path, named: &[&str], from: &Path, persons: &[&str]) -> Ended {
    let from = from.to_str().unwrap();
    let mut args = [named, &["--operator", OPERATOR, "--from", from]].concat();
    args.extend(persons.iter().flat_map(|names| match *names {
        DROP => vec![DROP],
        names => vec!["--principal", names],
    }));
    ended_by_lines(root, workspace_command(root, "import", &args))
}

/// [`import_of`] into the subject's workspace.
pub fn import_in(root: &Path, from: &Path, persons: &[&str]) -> Ended {
    import_of(root, &NAMED, from, persons)
}

/// The end of an import that carried `[records, revisions, kept for one person]`, and left `left_behind` behind, with the
/// author of each line that the file gives one.
pub fn done(carried: [usize; 3], left_behind: usize) -> Ended {
    done_less(carried, left_behind, 0, 0)
}

/// [`done`] where `dropped` carried lines that the file gives an author stand with none, and `stricter` at a stricter class
/// than the file's.
pub fn done_less(
    [records, revisions, kept]: [usize; 3],
    left_behind: usize,
    dropped: usize,
    stricter: usize,
) -> Ended {
    let line = format!(
        "{{\"records\":{records},\"revisions\":{revisions},\"carried_for_one_person\":{kept},\"left_behind\":{left_behind},\"authors_dropped\":{dropped},\"stored_stricter\":{stricter},\"state\":\"done\"}}\n"
    );
    let said = if left_behind > 0 { LEFT_BEHIND } else { "" };
    (0, line, format!("{STANDS}{said}"))
}

pub fn because(reason: &str) -> Ended {
    refused(&format!("import refused: {reason}"))
}

/// The end of an import of a file that gives `lines` lines of the workspace's memories an author, `persons` of them in
/// all, whom no `--principal` names and whom the daemon would store.
fn unnamed(lines: usize, persons: usize) -> Ended {
    because(&format!(
        "the file gives memories of the workspace authors whom no --principal names (lines that the workspace does not show: {lines}, persons: {persons}); name each person with --principal <old>=<new>, by the new name of an earlier import where one named that person: each line that this run stores then keeps its author, and one that an earlier import stored with no author stays so; --drop-unnamed-authors instead stores each of these lines that is not stored yet with no author for good, and stops at one that an earlier import stored under a name, with the lines ahead of it stored"
    ))
}

/// Archives the workspace that `named` names under `root`, writes its memory to `to` and ends the archive.
pub fn exported(root: &Path, named: &[&str], to: &Path) -> String {
    set(root, "archive", named);
    let (status, _, stderr) = export_of(root, named, to);
    assert_eq!(status, 0, "{stderr}");
    set(root, "restore", named);
    std::fs::read_to_string(to).unwrap()
}

/// The file of an export of the subject whose revisions are `lines`, with a last line that holds.
pub fn whole(lines: &[String]) -> String {
    whole_of(SUBJECT, lines)
}

/// [`whole`] with the first line of the workspace `id`.
pub fn whole_of(id: &str, lines: &[String]) -> String {
    headed(&head(&term_of(&unmapped_root(id))), lines)
}

pub fn headed(head: &str, lines: &[String]) -> String {
    let ahead = [&[head.to_owned()], lines].concat().join("\n") + "\n";
    let digest = sha256_hex(ahead.as_bytes());
    let count = lines.len();
    format!("{ahead}{{\"lines\":{count},\"sha256\":\"{digest}\"}}\n")
}

/// The answer lines to a Read of each of `keys` by a version 2 binding of `person` in the workspace of `named`, which can
/// name a directory.
pub fn read_as(root: &Path, named: &Value, person: &str, keys: &[(String, u64)]) -> Vec<String> {
    let reads = |handle: &str| {
        let keys = keys.iter().enumerate();
        keys.map(|(at, (key, revision))| read(&format!("r-{at}"), handle, key, *revision))
            .collect()
    };
    ask_as(root, named, person, reads)
}

pub fn ask_as(
    root: &Path,
    named: &Value,
    person: &str,
    requests: impl Fn(&str) -> Vec<Value>,
) -> Vec<String> {
    let mut gateway = GatewayProcess::start(root, &[]);
    let mut request = bind("b-1", SUBJECT);
    for (member, value) in named.as_object().unwrap() {
        request["bind"][member] = value.clone();
    }
    // Version 1 serves no record that is kept for one person.
    request["bind"]["versions"] = json!([2]);
    request["bind"]["principal"] = json!(person);
    let handle = handle_of(&gateway.exchange(&request), "b-1");
    let answers = requests(&handle).into_iter().map(|request| {
        gateway.send(request.to_string().as_bytes());
        gateway.answer_line()
    });
    let answers = answers.collect();
    assert_eq!(gateway.finish().0, 0);
    answers
}

/// The keys and the revisions of the scene's 15 memories: the first seven are the workspace's, then alice's and bob's.
fn keys() -> Vec<(String, u64)> {
    let of = |of: &'static str, count: usize| (0..count).map(move |at| format!("{of}{at}"));
    let keys = of("shared", 7).chain(of("hers", 4)).chain(of("his", 4));
    let revision = |key: &String| {
        if ["shared0", "shared1"].contains(&key.as_str()) {
            2
        } else {
            1
        }
    };
    keys.map(|key| (key.clone(), revision(&key))).collect()
}

/// The places in `answers` of those that hold a memory. Each other one is `missing` and tells no more.
fn served(answers: &[String]) -> Vec<usize> {
    let answers = parsed(answers);
    let held = answers.iter().enumerate();
    held.filter(|(_, answer)| {
        let is_content = answer["outcome"] == "content";
        assert!(is_content || missing(answer), "{answer}");
        is_content
    })
    .map(|(at, _)| at)
    .collect()
}

/// The scene's memories go to another data root with both persons named. Each reader there is answered the bytes that the
/// same reader was answered under the first root, for each of the 15 keys at its revision, and an export of the second
/// root's workspace writes the file that came from the first, with the earlier texts and the retired record.
///
/// The second daemon writes no form of its own key to its log.
///
/// Rejects a copy that gives each memory a new key at revision 1, one that leaves out what no read serves, one that
/// stores a line at the end of the wrong record, and one that sends the persons' lines on the workspace's route.
#[tokio::test]
async fn an_import_keeps_keys_and_revisions() {
    let roots = roots();
    let daemons = [start(&roots.from), opened(start(&roots.to)).await];
    lay_fifteen(&daemons[0]).await;
    let looks =
        |root: &Path| ["alice", "bob"].map(|person| read_as(root, &json!({}), person, &keys()));
    let first = looks(&roots.from);
    let file = exported(&roots.from, &NAMED, &roots.file);
    let ended = import_in(&roots.to, &roots.file, &BOTH);
    assert_eq!(ended, done([15, 17, 8], 0));
    let behind = looks(&roots.to);
    assert_eq!(behind, first);
    // The second of the workspace's seven is the retired one.
    let shared = [0, 2, 3, 4, 5, 6];
    assert_eq!(served(&behind[0]), [&shared[..], &[7, 8, 9, 10]].concat());
    assert_eq!(
        served(&behind[1]),
        [&shared[..], &[11, 12, 13, 14]].concat()
    );
    let corrected = &parsed(&behind[0])[0];
    let told = (&corrected["revision"], &corrected["content"]["summary"]);
    assert_eq!(told, (&json!(2), &json!(prose("corrected", 12))));
    let again = roots.state.path().join("again");
    assert_eq!(exported(&roots.to, &NAMED, &again), file);
    let published = std::fs::read(roots.to.join("eidnara/run/connection.json")).unwrap();
    let published: Value = serde_json::from_slice(&published).unwrap();
    let key: Vec<u8> = serde_json::from_value(published["key"].clone()).unwrap();
    let hex: String = key.iter().map(|byte| format!("{byte:02x}")).collect();
    for daemon in daemons {
        daemon.shutdown();
    }
    let logged = std::fs::read_to_string(roots.to.join("daemon.log")).unwrap();
    assert!(!logged.is_empty());
    for form in [hex, published["key"].to_string()] {
        assert!(!logged.to_lowercase().contains(&form), "{logged}");
    }
}

/// One of the two persons has another name under the second root, and the other is not named. Her four memories are
/// served to her new name and to neither old one, and the shared ones to each of the three. The other's four stay in the
/// file and are counted. A later import that names him brings his alone.
///
/// Two persons whom the operator gives one name become one: she reads what was kept for either. A memory that the file
/// keeps for one of the two and gives the other as its author is refused all the same, with no row changed: the two are
/// two in the file.
///
/// Rejects a memory that is carried under the name that it had with no word of the operator's, one that becomes the
/// workspace's, and a count of revisions in the place of records.
#[tokio::test]
async fn an_own_record_is_carried_only_where_its_new_person_is_named() {
    let roots = roots();
    let daemons = [start(&roots.from), opened(start(&roots.to)).await];
    lay_fifteen(&daemons[0]).await;
    exported(&roots.from, &NAMED, &roots.file);
    let ended = import_in(&roots.to, &roots.file, &["alice=ada"]);
    assert_eq!(ended, done([11, 13, 4], 4));
    let shared = [0, 2, 3, 4, 5, 6];
    let [hers, his] = [[7, 8, 9, 10], [11, 12, 13, 14]].map(|own| [&shared[..], &own].concat());
    let read = |person| served(&read_as(&roots.to, &json!({}), person, &keys()));
    assert_eq!(read("ada"), hers);
    for person in ["alice", "bob"] {
        assert_eq!(read(person), shared, "{person}");
    }
    // A name can hold the sign that parts the two.
    let both = import_in(&roots.to, &roots.file, &["alice=ada", "bob=b=b"]);
    assert_eq!(both, done([15, 17, 8], 0));
    assert_eq!(
        (read("b=b"), read("ada"), read("bob")),
        (his, hers, shared.to_vec())
    );
    let two = [("hers9", ALICE), ("his9", BOB)].map(|(id, person)| line(id, 1, "", "live", person));
    std::fs::write(&roots.file, whole(&two)).unwrap();
    let merged = || import_in(&roots.to, &roots.file, &["alice=carol", "bob=carol"]);
    assert_eq!(merged(), done([2, 2, 2], 0));
    let own = ["hers9", "his9"].map(|id| (id.to_owned(), 1));
    let read = |person| served(&read_as(&roots.to, &json!({}), person, &own));
    let read = ["carol", "alice", "bob"].map(read);
    assert_eq!(read, [vec![0, 1], vec![], vec![]]);
    let behind = stored(&roots.to);
    assert_eq!(merged(), done([2, 2, 2], 0));
    let hers = line("hers8", 1, "", "live", ALICE);
    let his = hers.replacen(
        &format!("author\":\"{ALICE}"),
        &format!("author\":\"{BOB}"),
        1,
    );
    std::fs::write(&roots.file, whole(&[his])).unwrap();
    let unlike = "line 2 gives a memory kept for one person another author, or none; leave that person's --principal out, which leaves the memory behind";
    assert_eq!(merged(), because(unlike));
    assert_eq!(stored(&roots.to), behind);
    for daemon in daemons {
        daemon.shutdown();
    }
}

/// Holds the read ahead of an import into the subject to showing none of `ids` and to leaving out `stale` records for a
/// mark.
async fn assert_unshown(daemon: &FixtureProcess, stale: u64, ids: &[&str]) {
    let project = unmapped_root(SUBJECT);
    let ask = route_request("kernel.project.export", "operator", &project);
    let page = send(daemon, &project, ask).await;
    assert_eq!(page["left_out"]["stale"], stale, "{page}");
    let rows = page["rows"].as_array().expect("the page of an export");
    let is_shown = |id: &&str| rows.iter().any(|row| row["object_id"] == **id);
    assert!(!ids.iter().any(is_shown), "{page}");
}

/// A second run with the same words changes no row of either store and prints the same. Where an agent corrected a memory
/// since, and the reader of others marked them as stale, so that the read ahead does not show them, it prints the same and
/// changes no row but the Kernel's own position, which a receipt's replay can move. A run without one
/// of the persons counts that person's memories as left behind, though they stand.
///
/// A `put` of the seeding mode that the first root took is no write of the second: sent again there it is refused, and it
/// changes no row.
///
/// Rejects an import that takes its operation keys from the run, one that compares with what a mark hides, and one that
/// brings the first root's receipts along.
#[tokio::test]
async fn an_import_sent_again_stores_nothing_twice() {
    let (roots, daemons) = seeding_roots().await;
    let project = unmapped_root(SUBJECT);
    lay_fifteen(&daemons[0]).await;
    let seed = |root: &Path| seeded(root, "first", "a seeded lantern");
    let first = seed(&roots.from);
    assert_eq!(
        (first.0, printed(&first.1)["revision"].clone()),
        (0, json!(1)),
        "{}",
        first.2
    );
    exported(&roots.from, &NAMED, &roots.file);
    let once = import_in(&roots.to, &roots.file, &BOTH);
    assert_eq!(once, done([16, 18, 8], 0));
    let behind = stored(&roots.to);
    assert_eq!(import_in(&roots.to, &roots.file, &BOTH), once);
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let from = roots.file.to_str().unwrap();
    let args = [&NAMED[..], &["--operator", OPERATOR, "--from", from]].concat();
    let mut unread = workspace_command(&roots.to, "import", &args);
    let unread = unread.stdout(writer).output().unwrap();
    let said = without_root(&roots.to, &String::from_utf8(unread.stderr).unwrap());
    let unprinted =
        "eidnara-host workspace: the import is done, and its line was not printed: broken pipe\n";
    assert_eq!((unread.status.code(), said.as_str()), (Some(1), unprinted));
    assert_eq!(stored(&roots.to), behind);
    let refused =
        "eidnara-host gateway: seeding rejected (invalid: already_exists); nothing was written\n";
    assert_eq!(seed(&roots.to), (1, String::new(), refused.to_owned()));
    assert_eq!(stored(&roots.to), behind);

    let mut own = supersede("hers0", "hers0-again", 2, "as revised here");
    own["spec"]["principal_only"] = json!(true);
    let answer = send_as(
        &daemons[1],
        &project,
        Some("alice"),
        commit(&project, "revise", vec![own]),
    )
    .await;
    assert_eq!(answer["state"]["kind"], "available", "{answer}");
    let marks = ["shared2", "corrected"].map(|id| mark(id, "mark_stale"));
    put(&daemons[1], &project, "stale", marks.to_vec()).await;
    assert_unshown(&daemons[1], 2, &["shared2", "shared0", "corrected"]).await;
    let memories = || {
        let ([mut kernel, memory], names) = stored(&roots.to);
        let position = kernel.remove("alignment_projection_state");
        assert!(position.is_some());
        (kernel, memory, names)
    };
    let behind = memories();
    assert_eq!(import_in(&roots.to, &roots.file, &BOTH), once);
    assert_eq!(
        import_in(&roots.to, &roots.file, &BOTH[..1]),
        done([12, 14, 4], 4)
    );
    assert_eq!(memories(), behind);
    for daemon in daemons {
        daemon.shutdown();
    }
}

/// Each file that is not one of an export, each target that the import cannot be compared with, and a daemon that is not
/// there is refused in its own line with status 1, and no row and no file under a running daemon's root changes. The
/// target holds the scene's memories by then but one, `shared4`, which stands ahead of most of the faults.
///
/// Rejects a digest that is not looked at, a line that is taken with a member or a word that the form does not know, an
/// import that finds an unlike memory at its own line, behind the ones that it stored, and one that says a memory came
/// along for a person whom it does not stand for. Of the file, it rejects a reader that takes what the decoder takes, so
/// that a `null` in the place of a person makes the memory everyone's; and of the comparison, one that counts a memory of
/// the file's key and text as stored that follows another one here than there, or none, and one that stores a memory in
/// the name of the person whom it is kept for where the file gives it another author, or none.
#[tokio::test]
async fn a_file_that_is_not_whole_is_refused_with_nothing_written() {
    let roots = roots();
    let daemons = [start(&roots.from), opened(start(&roots.to)).await];
    let project = unmapped_root(SUBJECT);
    lay_fifteen(&daemons[0]).await;
    let file = exported(&roots.from, &NAMED, &roots.file);
    let lines: Vec<String> = file.lines().map(str::to_owned).collect();
    let lines = &lines[1..lines.len() - 1];
    let without = [&lines[..4], &lines[5..]].concat();
    std::fs::write(&roots.file, whole(&without)).unwrap();
    assert_eq!(
        import_in(&roots.to, &roots.file, &BOTH),
        done([14, 16, 8], 0)
    );
    put(
        &daemons[1],
        &project,
        "revise",
        vec![supersede("shared3", "revised-here", 2, "as revised here")],
    )
    .await;
    let mut alone = insert("alone", "alone");
    alone["spec"]["source_revision"] = json!(2);
    alone["spec"]["payload"]["rationale"] = json!("");
    put(&daemons[1], &project, "alone", vec![alone]).await;
    let changed = |from: &str, to: &str| {
        assert!(file.contains(from), "{from}");
        file.replacen(from, to, 1)
    };
    let relined = |at: usize, from: &str, to: &str| {
        let mut lines = lines.to_vec();
        assert!(lines[at].contains(from), "{from}");
        lines[at] = lines[at].replacen(from, to, 1);
        whole(&lines)
    };
    let further = |further: String| whole(&[lines, &[further]].concat());
    assert_eq!(whole(lines), file);
    let (cut, form) = ("the file is not whole", "the file is of another form");
    let another = "the workspace holds a memory of the file with another text";
    let history = "the workspace holds a memory of the file with another history";
    let unlike = "line 19 gives a memory kept for one person another author, or none; leave that person's --principal out, which leaves the memory behind";
    let hers = |author: &str| {
        let row = line("hers9", 1, "", "live", ALICE);
        further(row.replacen(&format!(",\"author\":\"{ALICE}\""), author, 1))
    };
    let before = stored(&roots.to);
    let [own_term, other_term] = [SUBJECT, RECEIVER].map(|id| term_of(&unmapped_root(id)));
    let upper = own_term.to_uppercase().replacen("PROJECT", "project", 1);
    let longer = format!("{own_term}0");
    let short = &own_term[..own_term.len() - 1];
    let terms = [short, &format!("{short}g"), &longer, &upper, ALICE].map(head);
    let none = "{\"form\":\"eidnara-workspace-memory\",\"version\":1}".to_owned();
    for first in terms.into_iter().chain([none]) {
        std::fs::write(&roots.file, headed(&first, lines)).unwrap();
        let ended = import_in(&roots.to, &roots.file, &BOTH);
        assert_eq!(ended, because(form), "{first}");
    }
    for (named, bytes, reason) in [
        ("nothing", String::new(), cut),
        ("a part of the head", file[..9].to_owned(), cut),
        ("a part of the term", file[..99].to_owned(), cut),
        ("a changed term", changed(&own_term, &other_term), cut),
        (
            "the head alone",
            file[..file.find('\n').unwrap() + 1].to_owned(),
            cut,
        ),
        ("no last line feed", file[..file.len() - 1].to_owned(), cut),
        (
            "a line that is gone",
            file.replacen(&format!("{}\n", lines[5]), "", 1),
            cut,
        ),
        ("a changed byte", changed("shared20003", "shared20004"), cut),
        (
            "a changed count",
            changed("\"lines\":17", "\"lines\":16"),
            cut,
        ),
        ("a further line", format!("{file}\n"), cut),
        (
            "another form",
            changed("workspace-memory", "workspace-notes"),
            form,
        ),
        (
            "another version",
            changed("\"version\":1", "\"version\":2"),
            form,
        ),
        (
            "a further member",
            relined(2, "{", "{\"scope\":\"zebrine\","),
            form,
        ),
        (
            "an unknown writer",
            relined(2, "\"assistant\"", "\"verifier\""),
            form,
        ),
        (
            "a class that no export holds",
            relined(2, "\"normal\"", "\"secret\""),
            form,
        ),
        (
            "a revision below 0",
            relined(2, "\"revision\":1", "\"revision\":-1"),
            form,
        ),
        (
            "a correction of nothing",
            further(line("new", 2, "shared9", "live", "")),
            form,
        ),
        (
            "a correction of a live one",
            further(line("new", 2, "shared2", "live", "")),
            form,
        ),
        (
            "a second correction",
            further(line("new", 3, "shared0", "live", "")),
            form,
        ),
        (
            "no later revision",
            relined(15, "\"revision\":2", "\"revision\":1"),
            form,
        ),
        (
            "a correction for one person",
            relined(15, "\"live\"", &format!("\"live\",\"own\":\"{ALICE}\"")),
            form,
        ),
        (
            "no correction",
            whole(&[&lines[..15], &lines[16..]].concat()),
            form,
        ),
        (
            "a key twice",
            further(line("shared2", 1, "", "live", "").replacen("dec-shared2", "dec-new", 1)),
            form,
        ),
        (
            "a second id twice",
            relined(2, "dec-shared2", "dec-shared5"),
            form,
        ),
        ("a blank key", relined(6, "\"shared6\"", "\" \""), form),
        (
            "a blank second id",
            relined(6, "\"dec-shared6\"", "\"\""),
            form,
        ),
        (
            "a blank lineage",
            relined(6, "\"eidnara_memory\"", "\"\\t\""),
            form,
        ),
        ("a blank category", relined(6, "\"DECISION\"", "\"\""), form),
        (
            "a null in the place of a person",
            relined(7, &format!("\"own\":\"{ALICE}\""), "\"own\":null"),
            form,
        ),
        (
            "a null in the place of an author",
            relined(6, "\"live\"", "\"live\",\"author\":null"),
            form,
        ),
        (
            "a null in the place of a predecessor",
            relined(6, "\"revision\"", "\"replaces\":null,\"revision\""),
            form,
        ),
        (
            "a person by name",
            relined(7, &format!("\"own\":\"{ALICE}\""), "\"own\":\"alice\""),
            form,
        ),
        (
            "an author by a term that is cut",
            relined(
                6,
                "\"live\"",
                &format!("\"live\",\"author\":\"{}\"", &ALICE[..73]),
            ),
            form,
        ),
        (
            "members in another order",
            {
                let mut lines = lines.to_vec();
                let row: Value = serde_json::from_str(&lines[6]).unwrap();
                lines[6] = row.to_string();
                whole(&lines)
            },
            form,
        ),
        (
            "an array in the place of an object",
            {
                let mut lines = lines.to_vec();
                let row: Value = serde_json::from_str(&lines[6]).unwrap();
                let members = [
                    "object_id",
                    "decision_id",
                    "replaces",
                    "revision",
                    "lineage",
                    "source_kind",
                    "category",
                    "sensitivity",
                    "summary",
                    "rationale",
                    "state",
                    "own",
                    "author",
                ];
                lines[6] = json!(members.map(|member| &row[member])).to_string();
                whole(&lines)
            },
            form,
        ),
        (
            "another second id",
            relined(2, "dec-shared2", "dec-new"),
            history,
        ),
        (
            "another lineage",
            relined(2, "\"eidnara_memory\"", "\"memory_capture\""),
            history,
        ),
        (
            "another writer",
            relined(2, "\"assistant\"", "\"user\""),
            history,
        ),
        (
            "a correction that stands alone here",
            {
                let of_another = [
                    line("first", 1, "", "corrected", ""),
                    line("alone", 2, "first", "live", ""),
                ];
                whole(&[lines, &of_another].concat())
            },
            history,
        ),
        (
            "a correction on another lineage",
            relined(15, "\"eidnara_memory\"", "\"memory_capture\""),
            form,
        ),
        (
            "a correction by another writer",
            relined(15, "\"assistant\"", "\"user\""),
            form,
        ),
        (
            "another rationale",
            relined(5, "shared5why0003", "shared5why0004"),
            another,
        ),
        (
            "a correction of what is retired here",
            {
                let mut lines = lines.to_vec();
                lines[16] =
                    lines[16].replacen("\"state\":\"retired\"", "\"state\":\"corrected\"", 1);
                lines.push(line("later", 3, "retired", "live", ""));
                whole(&lines)
            },
            another,
        ),
        (
            "another text",
            relined(16, "retired0003", "retired0004"),
            another,
        ),
        (
            "another category",
            relined(2, "\"DECISION\"", "\"FACT\""),
            another,
        ),
        (
            "another revision",
            relined(2, "\"revision\":1", "\"revision\":2"),
            another,
        ),
        (
            "a correction of what was revised here",
            {
                let mut lines = lines.to_vec();
                lines[3] = lines[3].replacen("\"live\"", "\"corrected\"", 1);
                lines.push(line("revised-there", 2, "shared3", "live", ""));
                whole(&lines)
            },
            another,
        ),
        (
            "a retirement of what was revised here",
            relined(3, "\"live\"", "\"retired\""),
            another,
        ),
        (
            "a memory kept for her that he wrote",
            hers(&format!(",\"author\":\"{BOB}\"")),
            unlike,
        ),
        ("a memory kept for her with no author", hers(""), unlike),
    ] {
        std::fs::write(&roots.file, bytes).unwrap();
        assert_eq!(
            import_in(&roots.to, &roots.file, &BOTH),
            because(reason),
            "{named}"
        );
        assert_eq!(stored(&roots.to), before, "{named}");
    }
    std::fs::write(&roots.file, &file).unwrap();
    let to_another = import_in(&roots.to, &roots.file, &["alice=eve", "bob=bob"]);
    let kept = "the workspace keeps a memory of the file for another person";
    assert_eq!(to_another, because(kept));
    let shared = relined(7, &format!(",\"own\":\"{ALICE}\""), "");
    std::fs::write(&roots.file, shared).unwrap();
    let to_all = import_in(&roots.to, &roots.file, &BOTH);
    assert_eq!(to_all, because(kept));
    std::fs::write(&roots.file, &file).unwrap();
    let from = roots.state.path().join("first");
    let lines = [
        line("new", 1, "", "live", ""),
        line("hers9", 1, "", "live", ALICE),
    ];
    std::fs::write(&from, whole(&lines)).unwrap();
    let config = portable_gateway::GatewayConfig::new(roots.to.join("eidnara/run/connection.json"));
    // A name that no route takes, and, as the command's own reader of arguments refuses it too, one person under two names.
    for names in [&["a\0b"][..], &["ada", "bea"], &["ada", "ada"]] {
        let named = names
            .iter()
            .map(|new| ("alice".to_owned(), (*new).to_owned()));
        let import = portable_gateway::WorkspaceImport {
            workspace: SUBJECT.to_owned(),
            directory: None,
            from: from.clone(),
            principals: named.collect(),
            drops_unnamed_authors: false,
            takes_id: |_| true,
        };
        let malformed = import.send(&config).await.err();
        let said = "import refused with malformed_request; nothing was written";
        assert_eq!(malformed.as_deref(), Some(said), "{names:?}");
    }
    let absent = roots.state.path().join("absent");
    assert_eq!(
        import_in(&roots.to, &absent, &BOTH),
        refused("import refused with file_not_read")
    );
    assert_eq!(stored(&roots.to), before);
    set(&roots.to, "archive", &NAMED);
    let before = stored(&roots.to);
    assert_eq!(
        import_in(&roots.to, &roots.file, &BOTH),
        because("the workspace is archived")
    );
    assert_eq!(stored(&roots.to), before);
    for daemon in daemons {
        daemon.shutdown();
    }
    let unreached = import_in(&roots.to, &roots.file, &BOTH);
    assert_eq!(unreached, refused("import refused with daemon_unreachable"));
}

/// The end of an import that stopped at a line whose id the data root holds where the import cannot see it, or whose memory
/// was erased under that root.
pub fn held(number: usize, stored: usize) -> Ended {
    let line = format!(
        "eidnara-host workspace: import stopped at line {number}: this data root already holds that memory's id, in another workspace or in a record that is hidden here, or the memory was erased under it, here or in another workspace; {stored} lines are known to be stored\n"
    );
    (1, String::new(), line)
}

/// Under the file's own data root another workspace is given the whole file, and the file's own keeps what it held.
/// Where another workspace of the second root holds
/// the id of the scene's one live correction, the import stops there with the 15 lines ahead of it stored, and a second
/// run says the same and changes no row. A memory that was erased since stays erased, and the lines that stand are
/// counted, those behind it among them. An id that the daemon keeps for its own rows, or in which its scan finds a secret,
/// is refused ahead of the first write, the second id as the first. A stop names the line's place in the whole file and
/// counts neither a retirement nor a line that is left behind.
///
/// Rejects an import that goes on behind a line that it could not store, one that says that nothing was written there,
/// one that takes the other workspace's record for the file's, and one that brings an erased text back.
#[tokio::test]
async fn an_import_stops_at_an_id_that_it_cannot_store() {
    let roots = roots();
    let daemons = [start(&roots.from), opened(start(&roots.to)).await];
    lay_fifteen(&daemons[0]).await;
    let file = exported(&roots.from, &NAMED, &roots.file);
    let beside = ["--workspace", "workspace-b"];
    let import = || import_of(&roots.from, &beside, &roots.file, &BOTH);
    assert_eq!(import(), done([15, 17, 8], 0));
    let unmoved = roots.state.path().join("unmoved");
    assert_eq!(exported(&roots.from, &NAMED, &unmoved), file);
    // An empty workspace's own file stops at an id of the subject's, also at one that is kept for her.
    let hers = [line("hers0", 1, "", "live", ALICE)];
    std::fs::write(&roots.file, whole_of("workspace-d", &hers)).unwrap();
    let before = stored(&roots.from);
    let beside = ["--workspace", "workspace-d"];
    let ended = import_of(&roots.from, &beside, &roots.file, &BOTH);
    assert_eq!((ended, stored(&roots.from)), (held(2, 0), before));
    std::fs::write(&roots.file, file).unwrap();

    let elsewhere = unmapped_root("workspace-b");
    put(
        &daemons[1],
        &elsewhere,
        "theirs",
        vec![insert("corrected", "theirs")],
    )
    .await;
    let theirs = payload(&roots.to, "corrected");
    assert_eq!(import_in(&roots.to, &roots.file, &BOTH), held(17, 15));
    let before = stored(&roots.to);
    assert_eq!(import_in(&roots.to, &roots.file, &BOTH), held(17, 15));
    assert_eq!(stored(&roots.to), before);
    assert_eq!(payload(&roots.to, "corrected"), theirs);

    let third = ["--workspace", "workspace-c"];
    let lines = ["one", "two", "three"].map(|id| line(id, 1, "", "live", ""));
    std::fs::write(&roots.file, whole_of(third[1], &lines)).unwrap();
    assert_eq!(
        import_of(&roots.to, &third, &roots.file, &[]),
        done([3, 3, 0], 0)
    );
    put(
        &daemons[1],
        &unmapped_root("workspace-c"),
        "erase",
        vec![erase("two")],
    )
    .await;
    let before = stored(&roots.to);
    assert_eq!(import_of(&roots.to, &third, &roots.file, &[]), held(3, 2));
    assert_eq!(stored(&roots.to), before);
    assert_eq!(payload(&roots.to, "two"), marker());

    let secret = ["GPG_PASSPHRASE=Zx9", "!kq7"].concat();
    let fifth = line("fifth", 1, "", "live", "");
    let fifth = |id: &str| fifth.replacen("dec-fifth", id, 1);
    let kept =
        "line 4 has an id that the daemon keeps for rows of its own, or in which it finds a secret";
    for (taken, ended) in [
        (line("domain:zebrine", 1, "", "live", ""), because(kept)),
        (fifth("domain:zebrine"), because(kept)),
        (fifth(&secret), because(kept)),
        (line("corrected", 1, "", "live", ""), held(4, 1)),
    ] {
        let lines = [
            line("four", 1, "", "retired", ""),
            line("hers", 1, "", "live", ALICE),
            taken,
            line("five", 1, "", "live", ""),
        ];
        let before = stored(&roots.to);
        std::fs::write(&roots.file, whole_of(third[1], &lines)).unwrap();
        let is_whole = ended != held(4, 1);
        assert_eq!(import_of(&roots.to, &third, &roots.file, &[]), ended);
        assert_eq!(stored(&roots.to) == before, is_whole);
    }
    let decisions = |id: &str| {
        let rows = format!("SELECT count(*) FROM decisions WHERE object_id='{id}'");
        count(&roots.to, &rows)
    };
    let stand = ["four", "hers", "fifth", "five"].map(decisions);
    assert_eq!(stand, [1, 0, 0, 0]);
    let retired =
        "SELECT count(invalidated_commit_seq) FROM object_registry WHERE object_id='four'";
    assert_eq!(count(&roots.to, retired), 1);
    for daemon in daemons {
        daemon.shutdown();
    }
}

/// The workspace holds a memory of its own under the id of the file's correction, and its reader marked it as stale, so
/// the read ahead does not show it. The import stops at the correction. The memory ahead of it stands as a live one that
/// nothing replaced, and the workspace's own is what it was. A second run says the same and changes no row. A correction
/// whose predecessor the workspace holds at a stricter class is stored at that one.
///
/// Rejects a correction that is sent as a `supersede_decision` alone, which closes the memory ahead of it and links it to
/// the workspace's own text, and one that goes at the file's class to a daemon that takes no lower one.
#[tokio::test]
async fn a_correction_joins_no_memory_that_a_mark_hides() {
    let roots = roots();
    let daemon = opened(start(&roots.to)).await;
    let project = unmapped_root(SUBJECT);
    let mut own = insert("corrected", "own");
    own["spec"]["source_revision"] = json!(7);
    let mut stricter = insert("strict", "strict");
    stricter["spec"]["sensitivity"] = json!("sensitive");
    put(&daemon, &project, "own", vec![own, stricter]).await;
    put(
        &daemon,
        &project,
        "stale",
        vec![mark("corrected", "mark_stale")],
    )
    .await;
    assert_unshown(&daemon, 1, &["corrected"]).await;
    let lines = [
        line("strict", 1, "", "corrected", ""),
        line("strict2", 2, "strict", "live", ""),
        line("first", 1, "", "corrected", ""),
        line("corrected", 2, "first", "live", ""),
        line("behind", 1, "", "live", ""),
    ];
    std::fs::write(&roots.file, whole(&lines)).unwrap();
    let import = || import_in(&roots.to, &roots.file, &[]);
    let standing = payload(&roots.to, "corrected");
    assert_eq!(import(), held(5, 3));
    let behind = stored(&roots.to);
    let row = |id: &str| {
        let row = "SELECT ifnull(superseded_by,'-')||' '||source_revision||' '||sensitivity_class
                   FROM object_registry WHERE invalidated_commit_seq IS NULL AND object_id=?1";
        let row = kernel(&roots.to).query_row(row, [id], |row| row.get::<_, String>(0));
        row.unwrap_or_default()
    };
    let rows = ["first", "corrected", "strict", "strict2", "behind"].map(row);
    assert_eq!(rows, ["- 1 normal", "- 7 normal", "", "- 2 sensitive", ""]);
    assert_eq!(payload(&roots.to, "corrected"), standing);
    assert_eq!(import(), held(5, 3));
    assert_eq!(stored(&roots.to), behind);
    daemon.shutdown();
}

/// The workspace holds a live memory with the file's text ahead of the first import, which passes it over and leaves no
/// receipt for it. Once its reader marks it as stale, the same command stops at its line in the words for a hidden record,
/// on every run, and no row changes. The memory that the import did store is counted.
///
/// Rejects an import that writes something for a line that it only compared, and one that prints that the import is done
/// over a memory that it can neither see nor store.
#[tokio::test]
async fn an_import_sent_again_stops_at_a_memory_that_stood_here_first_and_is_hidden_since() {
    let roots = roots();
    let daemon = opened(start(&roots.to)).await;
    let project = unmapped_root(SUBJECT);
    put(&daemon, &project, "own", vec![insert("note", "note")]).await;
    let lines = ["note", "beside"].map(|id| line(id, 1, "", "live", ""));
    std::fs::write(&roots.file, whole(&lines)).unwrap();
    let import = || import_in(&roots.to, &roots.file, &[]);
    assert_eq!(import(), done([2, 2, 0], 0));
    put(&daemon, &project, "stale", vec![mark("note", "mark_stale")]).await;
    assert_unshown(&daemon, 1, &["note"]).await;
    let before = stored(&roots.to);
    for _ in 0..2 {
        assert_eq!(import(), held(2, 1));
        assert_eq!(stored(&roots.to), before);
    }
    daemon.shutdown();
}

/// The workspace holds a live memory that ada wrote. A file that gives the memory no author is passed over where it has
/// the same line, and nothing is written. Where it has the memory retired, or corrected by a line behind it, the import
/// is refused at the line's number with no row changed: so with no author in the file, and so with one whom the run
/// does not name, another person there or the author herself. With another name for that author than the one that
/// stands it is refused as another author's. With
/// her own name the retirement goes through, and the memory is live no longer. A memory that she keeps for herself is
/// held alike: a file that has it retired is refused where nobody names her, though such a line is left behind.
///
/// Rejects an import that retires or corrects a named person's memory by a file that does not know her or by a run that
/// names nobody for it, one that refuses such a file where it changes nothing, and one that refuses a retirement whose
/// author it names.
#[tokio::test]
async fn a_file_with_no_author_changes_no_memory_that_stands_with_one() {
    let roots = roots();
    let daemon = opened(start(&roots.to)).await;
    let project = unmapped_root(SUBJECT);
    let hers = commit(&project, "hers", vec![insert("note", "note")]);
    let answer = send_as(&daemon, &project, Some("ada"), hers).await;
    assert_eq!(answer["state"]["kind"], "available", "{answer}");
    let import = |lines: &[String], persons: &[&str]| {
        std::fs::write(&roots.file, whole(lines)).unwrap();
        import_in(&roots.to, &roots.file, persons)
    };
    let before = stored(&roots.to);
    let stands = import(&[line("note", 1, "", "live", "")], &[]);
    assert_eq!(stands, done([1, 1, 0], 0));
    let unlike = |way: &str| {
        let head =
            "line 2 would change a memory that has an author here, whom this import does not name";
        because(&format!("{head}; {way}"))
    };
    let (none, unnamed) = (
        unlike("the file gives the line no author"),
        unlike("name the line's author with --principal <old>=<new>"),
    );
    assert_eq!(import(&[line("note", 1, "", "retired", "")], &[]), none);
    let corrected = [
        line("note", 1, "", "corrected", ""),
        line("newer", 2, "note", "live", ""),
    ];
    assert_eq!(import(&corrected, &[]), none);
    let retired = [authored(&line("note", 1, "", "retired", ""), BOB)];
    assert_eq!(import(&retired, &[]), unnamed);
    let hers = [authored(&line("note", 1, "", "retired", ""), ADA)];
    assert_eq!(import(&hers, &[]), unnamed);
    let another = because(
        "line 2 stands here with another author than this import names for it; give that person the name that the author has here",
    );
    assert_eq!(import(&retired, &["bob=bea"]), another);
    assert_eq!(stored(&roots.to), before);
    let ended = "SELECT count(invalidated_commit_seq) FROM object_registry WHERE object_id='note'";
    assert_eq!(count(&roots.to, ended), 0);
    assert_eq!(import(&retired, &["bob=ada"]), done([1, 1, 0], 0));
    assert_eq!(count(&roots.to, ended), 1);
    // A memory that ada keeps for herself stands live as well. A file that has it retired, beside a memory of the
    // workspace, is refused where nobody names her, with nothing written; one that has it as it stands leaves it behind.
    put_for(&daemon, &project, "ada", &["own".to_owned()]).await;
    let before = stored(&roots.to);
    let shared = line("shared", 1, "", "live", "");
    let kept = import(&[line("own", 1, "", "retired", ADA), shared.clone()], &[]);
    assert_eq!((kept, stored(&roots.to)), (unnamed, before));
    let left = import(&[line("own", 1, "", "live", ADA), shared], &[]);
    assert_eq!(left, done([1, 1, 0], 1));
    daemon.shutdown();
}

/// A memory that one root's daemon corrected with its one operation and the import of it under another root stand alike:
/// the rows of their ids but for the commits' numbers, what an export says of them, a Read of the key at each revision, and
/// an erase, which joins no other memory to it. The import's own correction is answered from its receipt behind a mark. The
/// texts of the correction are so long that a request that held them twice would pass the daemon's bound.
///
/// Rejects a correction that stands as a merge of two memories, and one that sends its texts twice.
#[tokio::test]
async fn an_imported_correction_stands_as_one_that_the_daemon_made() {
    let roots = roots();
    let daemons = [start(&roots.from), opened(start(&roots.to)).await];
    let project = unmapped_root(SUBJECT);
    put(&daemons[0], &project, "old", vec![insert("old", "old")]).await;
    let mut new = supersede("old", "new", 2, &"s".repeat(500 << 10));
    new["spec"]["payload"]["rationale"] = json!("r".repeat(500 << 10));
    put(&daemons[0], &project, "new", vec![new]).await;
    let file = exported(&roots.from, &NAMED, &roots.file);
    let import = || import_in(&roots.to, &roots.file, &[]);
    assert_eq!(import(), done([1, 2, 0], 0));
    let again = roots.state.path().join("again");
    assert!(exported(&roots.to, &NAMED, &again) == file);
    let registered = |root: &Path| {
        let rows = "SELECT group_concat(object_id||' '||source_id||' '||source_revision||' '||sensitivity_class||' '
                    ||ifnull(superseded_by,'-')||' '||(invalidated_commit_seq IS NULL)) FROM object_registry
                    WHERE object_kind='decision' ORDER BY object_id";
        let rows = kernel(root).query_row(rows, [], |row| row.get::<_, String>(0));
        rows.unwrap()
    };
    let rows = "old eidnara_memory 1 normal new 0,new eidnara_memory 2 normal - 1";
    let roots_of = [&roots.from, &roots.to];
    assert_eq!(roots_of.map(|root| registered(root)), [rows, rows]);
    let keys = [2, 1].map(|revision| ("old".to_owned(), revision));
    let [there, here] = roots_of.map(|root| read_as(root, &json!({}), "ada", &keys));
    assert!(there == here);
    let outcomes = parsed(&here);
    let outcomes = [0, 1].map(|at| outcomes[at]["outcome"].as_str().unwrap());
    assert_eq!(outcomes, ["content", "changed"]);
    put(
        &daemons[1],
        &project,
        "stale",
        vec![mark("new", "mark_stale")],
    )
    .await;
    assert_unshown(&daemons[1], 1, &["old", "new"]).await;
    assert_eq!(import(), done([1, 2, 0], 0));
    assert_eq!(registered(&roots.to), rows);
    for root in roots_of {
        let args = [&NAMED[..], &["--key", "old", "--operator", OPERATOR]].concat();
        let (status, stdout, stderr) = ended(workspace_command(root, "erase-record", &args));
        let line = "{\"joined\":[],\"state\":\"done\"}\n";
        assert_eq!((status, stdout.as_str()), (0, line), "{stderr}");
        assert_eq!(
            ["old", "new"].map(|id| payload(root, id)),
            [marker(), marker()]
        );
    }
    for daemon in daemons {
        daemon.shutdown();
    }
}

/// A memory of each source kind that the daemon takes stands in the file and is read in from it. So does one whose
/// `Expires at` has passed: the file has it as a live one, and a Find leaves it out under either data root.
///
/// Rejects a reader of the file that knows fewer source kinds than the daemon writes, and an export or an import that
/// takes an expired memory for an ended one.
#[tokio::test]
async fn an_import_takes_every_source_kind_and_an_expired_memory() {
    let roots = roots();
    let daemons = [start(&roots.from), opened(start(&roots.to)).await];
    let project = unmapped_root(SUBJECT);
    let kinds = ["assistant", "model", "memory_classifier", "user"];
    for kind in kinds {
        let mut request = commit(&project, kind, vec![insert(kind, kind)]);
        request["source_kind"] = json!(kind);
        let answer = send(&daemons[0], &project, request).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
    }
    let mut expired = insert("expired", "expired");
    expired["spec"]["decision_kind"] = json!("REJECTED_APPROACH");
    expired["spec"]["payload"]["summary"] =
        json!("Trigger: model0001\nRejected strategy: none\nRejection reason: none\nExpires at: 1");
    put(&daemons[0], &project, "expired", vec![expired]).await;
    let file = exported(&roots.from, &NAMED, &roots.file);
    assert_eq!(revisions(&file)[4]["state"], "live", "{file}");
    assert_eq!(import_in(&roots.to, &roots.file, &[]), done([5, 5, 0], 0));
    let again = roots.state.path().join("again");
    assert_eq!(exported(&roots.to, &NAMED, &again), file);
    for root in [&roots.from, &roots.to] {
        let found = ask_as(root, &json!({}), "ada", |handle| {
            vec![find("f-1", handle, "model0001")]
        });
        let found = &parsed(&found)[0];
        let keys: Vec<&Value> = (found["results"].as_array().unwrap().iter())
            .map(|result| &result["key"])
            .collect();
        assert_eq!(keys, ["model"], "{found}");
        let read = read_as(root, &json!({}), "ada", &[("expired".to_owned(), 1)]);
        assert_eq!(served(&read), [0]);
    }
    for daemon in daemons {
        daemon.shutdown();
    }
}

/// The subject is exported and deleted, and the file is imported under the same data root and the same id. While the
/// archive stands the import is refused; behind a restore it stops at its first memory. Each text stays erased.
///
/// Rejects a copy under new keys in the workspace that the file came from, which would make the file a way back from a
/// delete there, and an import that writes a memory to an archived workspace.
#[tokio::test]
async fn an_import_is_no_way_back_from_a_delete() {
    let roots = roots();
    let daemon = start(&roots.from);
    lay_fifteen(&daemon).await;
    let root = &roots.from;
    set(root, "archive", &NAMED);
    assert_eq!(export_in(root, &roots.file).0, 0);
    set(root, "delete-memory", &NAMED);
    let import = || import_in(root, &roots.file, &BOTH);
    assert_eq!(import(), because("the workspace is archived"));
    set(root, "restore", &NAMED);
    let before = stored(root);
    assert_eq!(import(), held(2, 0));
    assert_eq!(stored(root), before);
    for id in ["shared0", "corrected", "retired", "hers0", "his3"] {
        assert_eq!(payload(root, id), marker(), "{id}");
    }
    let left = served(&read_as(root, &json!({}), "alice", &keys()));
    assert_eq!(left, Vec::<usize>::new());
    daemon.shutdown();
}

/// `row`, a line of the file, with `author` as its author's term.
fn authored(row: &str, author: &str) -> String {
    let row = row.strip_suffix('}').unwrap();
    format!("{row},\"author\":\"{author}\"}}")
}

/// Memories of the workspace that a person wrote keep that person as their author where the operator names the person,
/// and so do the corrections of a memory of the memory tool's. For bob's memory, whom the operator does not name, the
/// import is refused until `--drop-unnamed-authors` stands, and then stores it with no author. A correction of another
/// writer's memory loses its author, since the daemon takes none from a route that names a person, and no refusal asks
/// for that name. The line counts both. A memory kept for one person
/// keeps its corrections, its retirement and its author, whoever wrote it, and one of a person who is not named counts
/// once, whatever its revisions.
///
/// A line of a lower class than the one ahead of it is stored at the higher one, and one of another category under that.
/// A memory that stands without its retirement gets it. A masked text stands as it is masked. A second run finds each as
/// it stands.
///
/// Rejects a term that is stored as a name, an import that ends at such a correction, one that compares the classes, and
/// one that takes a retired line for stored where the memory is live. Of the authors, it rejects a refusal that counts
/// the lines of the memory kept for bob, which are left behind, a count of 1, which leaves out the correction, and one
/// of 0 at the second run, which takes a file's author for a stored one.
#[tokio::test]
async fn an_import_keeps_what_the_store_takes_of_each_line() {
    let roots = roots();
    let daemon = opened(start(&roots.to)).await;
    let project = unmapped_root(SUBJECT);
    let captured = |line: String| line.replacen("\"eidnara_memory\"", "\"memory_capture\"", 1);
    let lines = [
        authored(&line("tool", 1, "", "corrected", ""), ALICE),
        captured(line("own", 1, "", "corrected", ALICE)),
        line("his", 1, "", "corrected", BOB),
        authored(&captured(line("typed", 1, "", "corrected", "")), ALICE),
        authored(&line("theirs", 1, "", "live", ""), BOB),
        line("class", 1, "", "corrected", "").replacen("\"normal\"", "\"sensitive\"", 1),
        line("stands", 1, "", "retired", ""),
        authored(&line("tool2", 2, "tool", "retired", ""), ALICE),
        captured(line("own2", 2, "own", "retired", ALICE)),
        line("his2", 2, "his", "live", BOB),
        authored(&captured(line("typed2", 2, "typed", "retired", "")), ALICE),
        line("class2", 4, "class", "live", "").replacen("\"DECISION\"", "\"FACT\"", 1),
        // As an export writes a text in which the running scan finds a secret.
        line("masked", 1, "", "live", "").replacen(
            "masked0003",
            "with GPG_PASSPHRASE=<REDACTED:password> set",
            1,
        ),
    ];
    std::fs::write(&roots.file, whole(&lines)).unwrap();
    put(
        &daemon,
        &project,
        "stands",
        vec![insert("stands", "stands")],
    )
    .await;
    let import = |persons: &[&str]| import_in(&roots.to, &roots.file, persons);
    assert_eq!(import(&["alice=ada"]), unnamed(1, 1));
    let dropped = done_less([7, 11, 1], 1, 2, 1);
    assert_eq!(import(&["alice=ada", DROP]), dropped);
    let before = stored(&roots.to);
    assert_eq!(import(&["alice=ada", DROP]), dropped);
    assert_eq!(stored(&roots.to), before);
    let again = roots.state.path().join("again");
    let rows = revisions(&exported(&roots.to, &NAMED, &again));
    let shown: Vec<Value> = (rows.iter())
        .map(|row| {
            let has = ["object_id", "state", "author"].map(|member| row[member].clone());
            let has = has.map(|value| value.as_str().unwrap_or("-").to_owned());
            let kept = row.get("own").map_or("all", |own| own.as_str().unwrap());
            let words = ["lineage", "sensitivity", "category"].map(|member| row[member].as_str());
            json!([has, kept, words])
        })
        .collect();
    let tool = |id: &str, state: &str, author: &str| {
        json!([
            [id, state, author],
            "all",
            ["eidnara_memory", "normal", "DECISION"]
        ])
    };
    let typed = |id: &str, state: &str, author: &str, kept: &str| {
        json!([
            [id, state, author],
            kept,
            ["memory_capture", "normal", "DECISION"]
        ])
    };
    let class = |id: &str, state: &str, category: &str| {
        json!([
            [id, state, "-"],
            "all",
            ["eidnara_memory", "sensitive", category]
        ])
    };
    let expected = [
        tool("stands", "retired", "-"),
        tool("tool", "corrected", ADA),
        typed("own", "corrected", ADA, ADA),
        typed("typed", "corrected", ADA, "all"),
        tool("theirs", "live", "-"),
        class("class", "corrected", "DECISION"),
        tool("tool2", "retired", ADA),
        typed("own2", "retired", ADA, ADA),
        typed("typed2", "retired", "-", "all"),
        class("class2", "live", "FACT"),
        tool("masked", "live", "-"),
    ];
    assert_eq!(shown, expected);
    daemon.shutdown();
}

/// The first run names nobody and lets alice's memories of the workspace go in with no author, so they are stored so and
/// hers alone is left behind; without `--drop-unnamed-authors` it is refused. The workspace's are marked as stale since,
/// so the read ahead does not show them, and a run with no name and no such word is refused for them again. A run that
/// names her brings
/// hers and changes no row that names one of the others. Where the file has one of the marked memories retired by then, a
/// run that names nobody retires it, and one that names her finds that done. Each run counts her three lines as standing
/// with no author.
///
/// Rejects an import that sends a line that stands on her route alone, where its receipt is not, and stops there for good,
/// and one that takes a retirement's key from the run. Rejects a refusal that counts a person once for each line, and a
/// count of the lines that a run stores in nobody's name by its own words, which reads 0 at the runs that name her.
#[tokio::test]
async fn an_import_that_names_a_further_person_goes_on_behind_a_mark() {
    let roots = roots();
    let daemon = opened(start(&roots.to)).await;
    let project = unmapped_root(SUBJECT);
    let file_with = |said: &str| {
        let lines = [
            authored(&line("said", 1, "", said, ""), ALICE),
            authored(&line("older", 1, "", "corrected", ""), ALICE),
            authored(&line("newer", 2, "older", "live", ""), ALICE),
            line("hers", 1, "", "live", ALICE),
        ];
        std::fs::write(&roots.file, whole(&lines)).unwrap();
    };
    let import = |persons: &[&str]| import_in(&roots.to, &roots.file, persons);
    file_with("live");
    assert_eq!(import(&[]), unnamed(3, 1));
    assert_eq!(import(&[DROP]), done_less([2, 3, 0], 1, 3, 0));
    let marks = ["said", "newer"].map(|id| mark(id, "mark_stale"));
    put(&daemon, &project, "stale", marks.to_vec()).await;
    assert_unshown(&daemon, 2, &["said", "older", "newer"]).await;
    let shared = || {
        let ids = ["said", "older", "newer"];
        let tables = rows(&roots.to).into_values().flatten();
        let named = tables.filter(|row| ids.iter().any(|id| row.contains(id)));
        named.collect::<Vec<_>>()
    };
    let before = shared();
    assert_eq!(import(&[]), unnamed(3, 1));
    let named = done_less([3, 4, 1], 0, 3, 0);
    assert_eq!(import(&["alice=ada"]), named);
    assert_eq!(shared(), before);
    file_with("retired");
    assert_eq!(import(&[DROP]), done_less([2, 3, 0], 1, 3, 0));
    let ended = |id: &str| {
        let ended = format!(
            "SELECT count(invalidated_commit_seq) FROM object_registry WHERE object_id='{id}'"
        );
        count(&roots.to, &ended)
    };
    assert_eq!(["said", "older", "newer"].map(ended), [1, 1, 0]);
    assert_unshown(&daemon, 2, &["said", "older", "newer"]).await;
    let behind = stored(&roots.to);
    assert_eq!(import(&["alice=ada"]), named);
    assert_eq!(stored(&roots.to), behind);
    daemon.shutdown();
}

/// A file gives five lines of the workspace's memories an author. Where no `--principal` names alice and bob, by no name or
/// by a mistyped one, or names one of the two, the import is refused with no row changed. It asks for the author of a typed
/// memory's first line, and not for the one of bob's correction of it, whom the daemon would not store. Under
/// `--drop-unnamed-authors` the lines go in with no author: an import that ended at a memory whose id another workspace
/// holds, with three lines stored, goes on with a file that leaves it out, and counts the lines that it had stored. A later
/// run without that word finds them, is not refused and gives no author back, also where it names both.
///
/// Under another workspace a run that names alice alone stores a file whose one other author is of the correction, and
/// counts that line. A longer file is then refused, with no row changed, where a run gives her another name than the one
/// that stands as the author, and is stored by a run that names bob alone: her lines stand, and his is the missing one.
///
/// Rejects an import that stores in nobody's name what it was not told to, one that refuses for a line that stands or
/// leaves such a line out of its count, a person counted once for each line, a retirement counted beside its line, a name
/// asked for that would not help, a refusal for the memory tool's lineage alone, and a second name for a stored author.
#[tokio::test]
async fn an_import_stores_a_line_with_no_author_only_where_it_is_told_to() {
    let roots = roots();
    let daemon = opened(start(&roots.to)).await;
    let theirs = vec![insert("kept", "theirs")];
    put(&daemon, &unmapped_root("workspace-b"), "theirs", theirs).await;
    let typed = |line: String| line.replacen("\"eidnara_memory\"", "\"memory_capture\"", 1);
    let lines = [
        authored(&line("said", 1, "", "live", ""), ALICE),
        authored(&typed(line("typed", 1, "", "corrected", "")), ALICE),
        authored(&typed(line("typed2", 2, "typed", "live", "")), BOB),
        authored(&line("kept", 1, "", "live", ""), ALICE),
        authored(&line("last", 1, "", "retired", ""), BOB),
    ];
    let write = |lines: &[String]| std::fs::write(&roots.file, whole(lines)).unwrap();
    let import =
        |named: &[&str], persons: &[&str]| import_of(&roots.to, named, &roots.file, persons);
    write(&lines);
    let before = stored(&roots.to);
    for persons in [&[][..], &["alise=ada", "bobb=bob"]] {
        assert_eq!(import(&NAMED, persons), unnamed(4, 2));
    }
    assert_eq!(import(&NAMED, &["alice=ada"]), unnamed(1, 1));
    assert_eq!(stored(&roots.to), before);
    // The word stands ahead of the names here, and behind the file in the runs below.
    assert_eq!(import(&[DROP, "--workspace", SUBJECT], &[]), held(5, 3));
    let holds = |id| format!("SELECT count(*) FROM decisions WHERE object_id='{id}'");
    let held_here = ["said", "typed", "typed2", "last"].map(|id| count(&roots.to, &holds(id)));
    assert_eq!(held_here, [1, 1, 1, 0]);
    let less = [&lines[..3], &lines[4..]].concat();
    write(&less);
    let dropped = done_less([3, 4, 0], 0, 4, 0);
    assert_eq!(import(&NAMED, &[DROP]), dropped);
    let behind = stored(&roots.to);
    for persons in [&[][..], &["alice=ada", "bob=bob"]] {
        assert_eq!(import(&NAMED, persons), dropped);
    }
    assert_eq!(stored(&roots.to), behind);

    write(&lines[..3]);
    assert_eq!(import(&INTO, &["alice=ada"]), done_less([2, 3, 0], 0, 1, 0));
    write(&less);
    let behind = stored(&roots.to);
    let unlike = because(
        "line 2 stands here with another author than this import names for it; give that person the name that the author has here",
    );
    assert_eq!(import(&INTO, &["alice=eve", "bob=bob"]), unlike);
    assert_eq!(stored(&roots.to), behind);
    assert_eq!(import(&INTO, &["bob=bob"]), done_less([3, 4, 0], 0, 1, 0));
    let authors = |named: &[&str]| {
        let file = exported(&roots.to, named, &roots.state.path().join(named[1]));
        let author = |row: &Value| row["author"].as_str().unwrap_or("-").to_owned();
        revisions(&file).iter().map(author).collect::<Vec<_>>()
    };
    assert_eq!(authors(&INTO), [ADA, ADA, "-", BOB]);
    assert_eq!(authors(&NAMED), ["-"; 4]);
    daemon.shutdown();
}

/// The longest key and the longest lineage that this build stores come along, and a file with one byte more in either is
/// refused whole, though the line stands behind one that fits. So is one with a byte more in a category or a summary, ahead
/// of the question for its author, and a summary at the bound is stored. The store of an earlier build can hold such a
/// memory. In a
/// memory that is left behind it refuses nothing, and neither where the workspace holds the memory already. Under another
/// workspace, where a copy's key has 17 bytes more than such a first one, the longest is of 495 bytes;
/// there a rationale counts with the new keys in it. The longest
/// file of an export, whose rows fill the daemon's page, is read, and one of as many revisions as a page holds. One that
/// is longer than any is not, also where what a reader took of it is whole, and neither is one of a revision more.
///
/// Rejects an import that stops at such a line with the ones ahead of it stored, a bound that leaves out what fits, a
/// read of a file whatever its size, and one that takes the first bytes of a longer file for all of it.
#[tokio::test]
async fn a_file_with_a_longer_key_than_the_store_takes_is_refused_whole() {
    let roots = roots();
    let daemon = opened(start(&roots.to)).await;
    let long = |id: usize, lineage: usize, person: &str| {
        let line = line("id", 1, "", "live", person);
        let line = line.replacen("\"id\"", &format!("\"{}\"", "i".repeat(id)), 1);
        line.replacen(
            "\"eidnara_memory\"",
            &format!("\"{}\"", "l".repeat(lineage)),
            1,
        )
    };
    let run = |further: String| {
        let lines = [line("fits", 1, "", "live", ""), further];
        std::fs::write(&roots.file, whole(&lines)).unwrap();
        import_in(&roots.to, &roots.file, &[])
    };
    let before = stored(&roots.to);
    let longer = |number: usize| {
        because(&format!(
            "line {number} has a longer key, lineage, category, summary or rationale than this build stores"
        ))
    };
    let (first, longer) = (longer(2), longer(3));
    assert_eq!(run(long(513, 9, "")), longer);
    assert_eq!(run(long(9, 8193, "")), longer);
    // A category and a summary of one byte more than the store takes, in a line whose author nobody names.
    let summary = prose("wide", 12);
    let wide = |of: &str, bytes: usize| {
        let text = "w ".repeat(bytes / 2) + &"w".repeat(bytes % 2);
        authored(&line("wide", 1, "", "live", ""), ALICE).replacen(of, &text, 1)
    };
    for of in ["DECISION", &summary] {
        assert_eq!(run(wide(of, (512 << 10) + 1)), longer, "{of}");
    }
    assert_eq!(stored(&roots.to), before);
    assert_eq!(run(long(513, 8193, ALICE)), done([1, 1, 0], 1));
    let fits = [line("fits", 1, "", "live", ""), wide(&summary, 512 << 10)];
    std::fs::write(&roots.file, whole(&fits)).unwrap();
    let named = import_in(&roots.to, &roots.file, &["alice=ada"]);
    assert_eq!(named, done([2, 2, 0], 0));
    let elsewhere = |id: usize| {
        std::fs::write(&roots.file, whole(&[long(id, 9, "")])).unwrap();
        import_of(&roots.to, &INTO, &roots.file, &[])
    };
    assert_eq!(elsewhere(496), first);
    assert_eq!(elsewhere(495), done([1, 1, 0], 0));
    let key = new_id(&term_of(&unmapped_root(RECEIVER)), &"i".repeat(495));
    assert_eq!(payload(&roots.to, &key)["summary"], prose("id", 12));
    // The one key that the record names grows by 17 bytes.
    let grown = |bytes: usize| {
        let record = json!({"source": "memory_capture", "restates": "n"}).to_string();
        let record = json!(format!("{record}{}", " ".repeat(bytes - 17 - record.len())));
        let row = line("n", 1, "", "live", "").replace("eidnara_memory", "memory_capture");
        let row = row.replace(&json!(prose("nwhy", 12)).to_string(), &record.to_string());
        std::fs::write(&roots.file, whole(&[line("fits", 1, "", "live", ""), row])).unwrap();
        import_of(&roots.to, &INTO, &roots.file, &[])
    };
    let before = stored(&roots.to);
    assert_eq!(grown((512 << 10) + 1), longer);
    assert_eq!(stored(&roots.to), before);
    assert_eq!(grown(512 << 10), done([2, 2, 0], 0));
    assert_eq!(run(long(512, 8192, "")), done([2, 2, 0], 0));
    let filled = |bytes: usize| {
        let row = line("left", 1, "", "live", ALICE);
        let pad = "p".repeat(bytes - row.len());
        let row = row.replacen("\"rationale\":\"", &format!("\"rationale\":\"{pad}"), 1);
        std::fs::write(&roots.file, whole(&[row])).unwrap();
        import_in(&roots.to, &roots.file, &[])
    };
    // The page's two brackets stand around the row.
    assert_eq!(filled((8 << 20) - 2), done([0, 0, 0], 1));
    let cut = because("the file is not whole");
    assert_eq!(filled((8 << 20) + 256), cut);

    let import = || import_in(&roots.to, &roots.file, &[]);
    let longest = (8 << 20) | 256;
    let padded = |pad: usize| {
        let left = line("left", 1, "", "live", ALICE);
        let pad = format!("\"rationale\":\"{}", "p".repeat(pad));
        let left = left.replacen("\"rationale\":\"", &pad, 1);
        whole(&[line("new", 1, "", "live", ""), left])
    };
    let whole_ahead = padded(longest + 1 - padded(0).len());
    assert_eq!(whole_ahead.len(), longest + 1);
    let before = stored(&roots.to);
    std::fs::write(&roots.file, whole_ahead + "zebrine\n").unwrap();
    assert_eq!(import(), cut);
    let many = |count: usize| {
        let left = (0..count).map(|at| line(&format!("left{at}"), 1, "", "live", ALICE));
        std::fs::write(&roots.file, whole(&left.collect::<Vec<_>>())).unwrap();
    };
    many(8_193);
    assert_eq!(import(), cut);
    many(8_192);
    assert_eq!(import(), done([0, 0, 0], 8_192));
    assert_eq!(stored(&roots.to), before);

    daemon.shutdown();
    let store = kernel::KernelStore::open(roots.to.join("eidnara/context/kernel")).unwrap();
    let scope = term_of(&unmapped_root(SUBJECT));
    let write = |envelope: &mut kernel::Envelope<'_>| {
        let id = "i".repeat(513);
        let mut spec = memory_decision_spec(&id, &scope, "DECISION", &prose("id", 12));
        spec.decision_id = "dec-older".to_owned();
        spec.payload.rationale = prose("idwhy", 12);
        (spec.source_kind, spec.source_id) = ("assistant".to_owned(), "l".repeat(8_193));
        envelope.insert_decision(spec)?;
        let agents = (
            kernel::SourceClass::ModelInference,
            kernel::TaintClass::AssistantInference,
        );
        envelope.record_admission(admission(&id, kernel::EventKind::Other, None, agents))?;
        Ok(String::new())
    };
    let earlier = || store.commit(intent("an earlier build's"), write);
    kernel::earlier_build_ids::admit(earlier).expect("an earlier build's row");
    drop(store);
    let daemon = opened(start(&roots.to)).await;
    let older = long(513, 8193, "").replacen("dec-id", "dec-older", 1);
    let lines = [older, line("beside", 1, "", "live", "")];
    std::fs::write(&roots.file, whole(&lines)).unwrap();
    assert_eq!(import(), done([2, 2, 0], 0));
    daemon.shutdown();
}

/// The daemon's answer to the first pass of a session of `person` in `project`, which holds the session's
/// `<project-memory>` block where there is one.
async fn first_pass(daemon: &FixtureProcess, project: &Path, person: &str) -> String {
    let client = daemon.client().await;
    let target = RouteTarget {
        module_id: "context".to_owned(),
        kind: TargetKind::ToolProvider,
    };
    let mut identity = route_identity(project, "pi", "fresh");
    identity.principal = Some(person.to_owned());
    let route = client.open_route(target, identity).await;
    let route = route.expect("a route opens");
    wait_for_store(&client, route, "fresh").await;
    let content = json!([{"kind": {"type": "text", "text": "Which harbor is open?"}}]);
    let pass = json!({
        "method": "transform", "kind": "transform", "boundary": null, "base_revision": "base-1",
        "serializer_profile": "owned-llmrunner", "session_id": "fresh", "render_config": "config-1",
        "messages": [{"mid": "m-1", "ck": {"role": "user", "content": content}}],
    });
    let answer = request_json(&client, route, pass).await;
    assert_eq!(answer["committed"], true, "{answer}");
    client.close().await.expect("the client closes");
    answer.to_string()
}

/// A sentence that a person typed stands in the first block of another session of hers under the first root. Behind the
/// import her new name's session under the second has no line of it, and a Read and a search there find it, labeled as a
/// statement that the seeding mode wrote there is. Work that was ended, in the form that capture keeps its record, is
/// read `outdated` there. A file that has the sentence corrected stops at that correction in the first place, where the
/// sentence stands as hers.
///
/// Rejects an import that carries the approval of a sentence, one that stores a memory which no search finds, one
/// that loses the record of an end, and one by whose file a statement of a person's own is changed.
#[tokio::test]
async fn an_imported_record_reads_as_a_seeded_statement_does() {
    let roots = roots();
    let [from, to] =
        [&roots.from, &roots.to].map(|root| FixtureProcess::start_folding_at(root.clone()));
    let daemons = [from, opened(to).await];
    let project = unmapped_root(SUBJECT);
    capture_one_and_leave_one(&daemons[0], &project, "alice", CAPTURED, None).await;
    let seed = |root: &Path, author: &str, memory: Value| {
        std::fs::write(root.join("eidnara/portable-seeding.marker"), b"").expect("the marker");
        let statement = json!({"workspace": SUBJECT, "author": author, "own": true,
            "write": {"put": {"name": "seeded", "memory": memory}}});
        let (status, stdout, stderr) =
            ended(gateway_command(root, &["--seed", &statement.to_string()]));
        assert_eq!(status, 0, "{stderr}");
        printed(&stdout)["object_id"].as_str().unwrap().to_owned()
    };
    let mut plan = text("User stated: Next, paint the boathouse.");
    plan["lineage"] = json!("memory_capture");
    let end = json!({"memory": "mem_1", "session": "s2"});
    let record = json!({"source": "memory_capture", "lifetime": "current_work", "ended_by": end});
    plan["rationale"] = json!(record.to_string());
    let plan = seed(&roots.from, "alice", plan);
    let source = first_pass(&daemons[0], &project, "alice").await;
    assert!(source.contains(CAPTURED), "{source}");
    let file = exported(&roots.from, &NAMED, &roots.file);
    let imported = import_in(&roots.to, &roots.file, &["alice=ada"]);
    assert_eq!(imported, done([2, 2, 2], 0));
    let target = first_pass(&daemons[1], &project, "ada").await;
    assert!(!target.contains(CAPTURED), "{target}");

    let seeded = seed(&roots.to, "ada", text("The staging lantern is lit."));
    let key = revisions(&file)[0]["object_id"]
        .as_str()
        .unwrap()
        .to_owned();
    let keys = [key.clone(), seeded, plan].map(|key| (key, 1));
    let [read, seeded, plan] = &parsed(&read_as(&roots.to, &json!({}), "ada", &keys))[..] else {
        panic!("not three answers");
    };
    assert_eq!(plan["provenance"]["label"], "outdated", "{plan}");
    assert!(
        read["content"]["summary"]
            .as_str()
            .unwrap()
            .contains(CAPTURED),
        "{read}"
    );
    assert_eq!(seeded["provenance"]["label"], "inferred", "{seeded}");
    for member in ["label", "scope", "author", "applies_to"] {
        assert_eq!(
            read["provenance"][member], seeded["provenance"][member],
            "{member}"
        );
    }
    let find = |handle: &str| vec![find("f-1", handle, "staging deploy port")];
    let found = &parsed(&ask_as(&roots.to, &json!({}), "ada", find))[0];
    let result = &found["results"][0];
    assert_eq!(
        (&result["key"], &result["label"]),
        (&json!(key), &json!("inferred")),
        "{found}"
    );

    let mut rows = revisions(&file);
    let mut later = rows[0].clone();
    rows[0]["state"] = json!("corrected");
    for (member, value) in [
        ("object_id", json!("later")),
        ("decision_id", json!("dec-later")),
        ("replaces", rows[0]["object_id"].clone()),
        ("revision", json!(2)),
        ("summary", json!("The staging deploy port is 7.")),
    ] {
        later[member] = value;
    }
    rows.push(later);
    let lines = rows.into_iter().map(|row| {
        let row: portable_gateway::Revision = serde_json::from_value(row).unwrap();
        serde_json::to_string(&row).unwrap()
    });
    std::fs::write(&roots.file, whole(&lines.collect::<Vec<_>>())).unwrap();
    let stopped = "eidnara-host workspace: import stopped at line 4: the daemon refused it (invalid: admission_policy); 2 lines are known to be stored\n";
    let returned = import_in(&roots.from, &roots.file, &["alice=alice"]);
    assert_eq!(returned, (1, String::new(), stopped.to_owned()));
    let again = roots.state.path().join("again");
    assert!(exported(&roots.from, &NAMED, &again) == file);
    for daemon in daemons {
        daemon.shutdown();
    }
}

/// A project is exported by its directory and imported by that of a clone at another path, where a session of the clone
/// reads its memories under keys of the clone. A project that was moved is exported once an empty directory stands at its
/// old path, and read in at that path it has its own keys, whatever id stands beside the directory. A directory below the
/// clone's root is refused. A clone in the project's own data root takes the file as well, and the project keeps its own.
///
/// Rejects an import that stores a project's memories under the workspace's id, where no session of the project looks, one
/// that opens a person's route at another root than the project's, and one that tells a project by the id beside it.
#[tokio::test]
async fn a_project_is_imported_by_the_directory_of_a_clone() {
    let roots = roots();
    let daemons = [start(&roots.from), opened(start(&roots.to)).await];
    let [project, clone] = ["project", "clone"].map(|name| roots.state.path().join(name));
    for directory in [&project, &clone] {
        std::fs::create_dir_all(directory.join(".git")).unwrap();
    }
    std::fs::create_dir(clone.join("below")).unwrap();
    let [project, clone] = [project, clone].map(|path| std::fs::canonicalize(path).unwrap());
    put(&daemons[0], &project, "note", vec![insert("note", "note")]).await;
    put_for(&daemons[0], &project, "alice", &["hers".to_owned()]).await;
    let below = clone.join("below");
    let moved = roots.state.path().join("moved");
    std::fs::rename(&project, moved).unwrap();
    let [project, there, below] = [&project, &clone, &below]
        .map(|path| ["--workspace", "desk", "--directory", path.to_str().unwrap()]);
    let gone = export_of(&roots.from, &project, &roots.file);
    assert_eq!(gone, refused("export refused with directory_unresolved"));
    std::fs::create_dir(project[3]).unwrap();
    exported(&roots.from, &project, &roots.file);
    let import = |named: &[&str]| import_of(&roots.to, named, &roots.file, &["alice=ada"]);
    let (given, root) = (below[3], there[3]);
    let inside = format!(
        "import refused: {given} is inside {root}, and the import would mix all memory of {root} with the file's; give that folder if you mean it"
    );
    assert_eq!(import(&below), refused(&inside));
    assert_eq!(import(&there), done([2, 2, 1], 0));
    let beside = import_of(&roots.from, &there, &roots.file, &["alice=ada"]);
    assert_eq!(beside, done([2, 2, 1], 0));
    let shown = |named: &[&str]| printed(&ended(show_command(&roots.to, named)).1);
    let counted = shown(&there);
    assert_eq!(
        (&counted["memories"], &counted["kept_for_one_person"]),
        (&json!(2), &json!(1))
    );
    assert_eq!(shown(&there[..2])["memories"], 0);
    let old = ["note", "hers"].map(|key| (key.to_owned(), 1));
    let new = ["note", "hers"].map(|key| (new_id(&term_of(&clone), key), 1));
    let asked = |root: &Path, directory: &Path, person: &str, keys: &[(String, u64)]| {
        let mapped = json!({"directory": directory, "existing_project": true});
        read_as(root, &mapped, person, keys)
    };
    let keys = [&old[..], &new].concat();
    let read = |root: &Path, directory: &Path, person: &str| {
        served(&asked(root, directory, person, &keys))
    };
    // A key that was kept from ahead of the move leads to the copy, and a copy's key leads nowhere in the first place.
    for root in [&roots.from, &roots.to] {
        assert_eq!(served(&asked(root, &clone, "ada", &new)), [0, 1]);
        let led = parsed(&asked(root, &clone, "ada", &old));
        let led = led
            .iter()
            .map(|answer| (&answer["outcome"], &answer["key"]));
        let [note, hers] = [&new[0].0, &new[1].0].map(|key| json!(key));
        let changed = json!("changed");
        assert_eq!(
            led.collect::<Vec<_>>(),
            [(&changed, &note), (&changed, &hers)]
        );
    }
    assert_eq!(read(&roots.from, Path::new(project[3]), "alice"), [0, 1]);
    let same = ["--workspace", "another-desk", "--directory", project[3]];
    assert_eq!(import(&same), done([2, 2, 1], 0));
    assert_eq!(read(&roots.to, Path::new(project[3]), "ada"), [0, 1]);
    for daemon in daemons {
        daemon.shutdown();
    }
}

/// The project's own file under the second root turns its memory off, and that root has no seeding marker. The import by
/// the project's directory is done all the same. A binding that is made while memory is off finds nothing and reads each
/// pair as missing, and one made once the file turns memory on reads both memories, hers among them.
///
/// Rejects an import that the switch refuses or that asks for the marker there, and one whose write lets a binding that is
/// made while memory is off read.
#[tokio::test]
async fn an_import_writes_into_a_project_whose_memory_is_off() {
    let roots = roots();
    let daemons = [start(&roots.from), opened(start(&roots.to)).await];
    let source = unmapped_root(SUBJECT);
    put(
        &daemons[0],
        &source,
        "note",
        vec![insert("note", "lantern")],
    )
    .await;
    put_for(&daemons[0], &source, "alice", &["hers".to_owned()]).await;
    exported(&roots.from, &NAMED, &roots.file);
    let project = roots.state.path().join("project");
    for directory in [".git", ".eidnara"] {
        std::fs::create_dir_all(project.join(directory)).unwrap();
    }
    let project = std::fs::canonicalize(project).unwrap();
    let memory = |enabled: bool| {
        let file = json!({"memory": {"enabled": enabled}}).to_string();
        std::fs::write(project.join(".eidnara/eidnara.jsonc"), file).unwrap();
    };
    memory(false);
    let named = [
        "--workspace",
        "desk",
        "--directory",
        project.to_str().unwrap(),
    ];
    let import = import_of(&roots.to, &named, &roots.file, &["alice=ada"]);
    assert_eq!(import, done([2, 2, 1], 0));
    assert!(!roots.to.join("eidnara/portable-seeding.marker").exists());
    let mapped = json!({"directory": project, "existing_project": true});
    let keys = ["note", "hers"].map(|key| new_id(&term_of(&project), key));
    let look = || {
        let asked = ask_as(&roots.to, &mapped, "ada", |handle| {
            let reads = [0, 1].map(|at| read(&format!("r-{at}"), handle, &keys[at], 1));
            [&[find("f-1", handle, "lantern0001")], &reads[..]].concat()
        });
        let answers = parsed(&asked);
        let whole = json!([{"source": "memory", "outcome": "complete", "freshness": "current"}]);
        assert_eq!(answers[0]["sources"], whole, "{}", answers[0]);
        let results = answers[0]["results"].as_array().expect("results").iter();
        let found: Vec<Value> = results
            .map(|result| json!([result["key"], result["revision"]]))
            .collect();
        let outcomes = [1, 2].map(|at| answers[at]["outcome"].as_str().unwrap().to_owned());
        (found, outcomes)
    };
    assert_eq!(look(), (vec![], ["missing", "missing"].map(str::to_owned)));
    memory(true);
    let note = vec![json!([keys[0], 1])];
    assert_eq!(look(), (note, ["content", "content"].map(str::to_owned)));
    for daemon in daemons {
        daemon.shutdown();
    }
}

/// The first line goes to a host of the test's own, which reads as an open workspace that holds nothing and does not
/// establish what became of the write: the operator is told so, and that the same command goes on. The line is sent once.
/// The write has one operation, which is marked as carried, and no token; its key and its digest, which leaves that mark
/// out, are worked by `sha256sum`. A line whose id the data
/// root holds is sent once more, where an earlier import that did not name its author has its receipt, and one whose key the
/// daemon knows for another request, as behind an erase, is not. An error ahead of the first write is a refusal, and so are
/// a person's route that does not open and one that the daemon pinned to another project than the one that was read.
///
/// Rejects an import that counts such a line as stored or goes on behind it, one that sends it again in nobody's name, one
/// that says that nothing was written, one that opens or checks a person's route behind its first write, and a key that
/// changes from build to build, behind which a line that a mark hides would be sent as a new one.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_import_tells_a_line_whose_outcome_is_unknown_from_a_refused_one() {
    let roots = roots();
    let none = json!({"hidden": 0, "disputed": 0, "stale": 0, "erased": 0, "joined": 0, "daemon_written": 0});
    let nothing = json!({"state": {"kind": "available"}, "rows": [], "left_out": none, "archive": {"state": "open"}, "snapshot": "0".repeat(64)});
    let host = Scripted::answering(nothing);
    let shown = json!({"state": {"kind": "available"}, "memories": 0, "kept_for_one_principal": 0, "archive": {"state": "open"}});
    let answer = |method, answer| host.answers.lock().unwrap().insert(method, answer);
    answer("kernel.project.show", shown);
    let own = host_runtime::wire_digest().to_owned();
    let (stop, running) = host.serve(&roots.to, Some(own)).await;
    let mut row: Value = serde_json::from_str(&line("one", 1, "", "live", "")).unwrap();
    for (member, value) in [
        ("summary", "S"),
        ("author", ALICE),
        ("rationale", "R"),
        ("sensitivity", "sensitive"),
        ("source_kind", "model"),
    ] {
        row[member] = json!(value);
    }
    let row: portable_gateway::Revision = serde_json::from_value(row).unwrap();
    let row = serde_json::to_string(&row).unwrap();
    let lines = [row, line("two", 1, "", "live", "")];
    std::fs::write(&roots.file, whole(&lines)).unwrap();
    let unknown = "eidnara-host workspace: import stopped at line 2: its outcome is unknown (unrecognized_answer), so run the same command again; 0 lines are known to be stored\n";
    let import = || import_in(&roots.to, &roots.file, &["alice=ada"]);
    assert_eq!(import(), (1, String::new(), unknown.to_owned()));
    // Nobody's and hers.
    assert_eq!(*host.routes.lock().unwrap(), ["cli"; 2]);
    let taken = || std::mem::take(&mut *host.requests.lock().unwrap());
    let methods = |requests: Vec<Value>| -> Vec<String> {
        let methods = requests.iter().map(|request| request["method"].as_str());
        methods.map(|method| method.unwrap().to_owned()).collect()
    };
    let (read, show, write) = (
        "kernel.project.export_page",
        "kernel.project.show",
        "kernel.commit",
    );
    let requests = taken();
    let intent = json!({
        "producer": "eidnara-host", "actor": "operator", "cause": "workspace_import",
        "operation_key": "import-761d72fe988beb06effd0900e06f7335e8767aa5d1550b96eb3a780e59cc40d5",
        "request_digest": "4069950f965cd26df93c0cf808e88437ab2beba7e2568220f906073fce3ed80a",
    });
    let sent = &requests[2];
    assert_eq!((&sent["intent"], &sent["tokens"]), (&intent, &json!([])));
    assert_eq!(sent["operations"][0]["spec"]["carried"], true);
    assert_eq!(methods(requests), [read, show, write]);
    let invalid = |reason: &str| json!({"state": {"kind": "invalid", "reason": reason}});
    answer(write, invalid("already_exists"));
    assert_eq!(import(), held(2, 0));
    assert_eq!(methods(taken()), [read, show, write, write]);
    answer(write, invalid("operation_key_reused"));
    assert_eq!(import(), held(2, 0));
    assert_eq!(methods(taken()), [read, show, write]);
    answer(show, invalid("project_mismatch"));
    assert_eq!(import(), refused("import refused with project_mismatch"));
    assert_eq!(methods(taken()), [read, show]);
    // The line ahead of hers is one that nobody's route takes.
    let lines = [
        line("two", 1, "", "live", ""),
        line("hers", 1, "", "live", ALICE),
    ];
    std::fs::write(&roots.file, whole(&lines)).unwrap();
    host.refuses_persons.store(true, Ordering::SeqCst);
    assert_eq!(import(), refused("import refused with daemon_unreachable"));
    assert_eq!(methods(taken()), [read]);
    *host.answer.lock().unwrap() = Err("server_busy");
    let busy = "import refused with host.server_busy";
    assert_eq!(import(), refused(busy));
    assert_eq!(methods(taken()), [read]);
    stop.cancel();
    running.await.unwrap().expect("the host ends");
}

/// The workspace under the second root that a file is read in under another id by, which held nothing.
pub const RECEIVER: &str = "workspace-in";
pub const INTO: [&str; 2] = ["--workspace", RECEIVER];

/// What the seeding mode says to a statement with no author, which puts a memory of `words` under `name` in the subject.
fn seeded(root: &Path, name: &str, words: &str) -> Ended {
    let statement = statement_of(SUBJECT, name, words);
    ended(gateway_command(root, &["--seed", &statement]))
}

/// [`roots`] with a daemon on each that takes the seeding mode's statements.
async fn seeding_roots() -> (Roots, [FixtureProcess; 2]) {
    let roots = roots();
    let daemons = [
        start_for_seeding(&roots.from).await,
        start_for_seeding(&roots.to).await,
    ];
    (roots, daemons)
}

/// The number of live memories that the workspace of `named` holds under `root`.
fn live(root: &Path, named: &[&str]) -> Value {
    printed(&ended(show_command(root, named)).1)["memories"].clone()
}

/// Four memories that the seeding mode wrote with no author and four that `ada` wrote by the contract's `write` go to
/// another data root under another id. The subject's namesake there then writes each of the eight names itself, and each
/// answer is the one that the first root gave, where no import had been. Each of the two workspaces holds its own eight.
/// Behind that, with another text under each name there, the file is read in whole under a third id. The file that is written
/// there comes back to the first workspace: none of its ids is one of that workspace's, and no row changes.
///
/// Rejects an import that stores the file's keys under another workspace, which takes every name of the file from the
/// workspace whose names they are: there a seeded statement is then refused and a `write` answers `unavailable`. Rejects
/// one that stops, under every id but one, at a name that the file's id has used under this data root, and one that finds
/// what comes back by its whole id alone.
#[tokio::test]
async fn an_import_under_another_id_takes_no_name_from_the_files_own_workspace() {
    let (roots, daemons) = seeding_roots().await;
    let names = ["lamp", "rope", "sail", "tide"];
    let written = |root: &Path, whose: &str| {
        let seeds = names.map(|name| seeded(root, name, &format!("{whose} seeded {name}")));
        let members = json!({"operations": ["read", "write"]});
        let writes = ask_as(root, &members, "ada", |handle| {
            let write = |name: &&str| {
                let summary = format!("{whose} written {name}");
                let content = json!({"category": "FACT", "summary": summary, "rationale": ""});
                json!({"write": {"request_id": format!("w-{name}"), "handle": handle, "source": "memory",
                    "write_id": name, "deadline_ms": 5000, "put": {"content": content}}})
            };
            names.iter().map(write).collect()
        });
        (seeds, writes)
    };
    let first = written(&roots.from, "his");
    let seeds = first.0.iter().filter(|ended| ended.0 == 0).count();
    let writes = parsed(&first.1);
    let writes = writes.iter().filter(|said| said["outcome"] == "written");
    assert_eq!([seeds, writes.count()], [4, 4], "{first:?}");
    let file = exported(&roots.from, &NAMED, &roots.file);
    let imported = import_of(&roots.to, &INTO, &roots.file, &["ada=ada"]);
    assert_eq!(imported, done([8, 8, 0], 0));
    assert_eq!(written(&roots.to, "her"), first);
    assert_eq!([NAMED, INTO].map(|named| live(&roots.to, &named)), [8, 8]);
    let third = ["--workspace", "workspace-c"];
    let imported = import_of(&roots.to, &third, &roots.file, &["ada=ada"]);
    assert_eq!(imported, done([8, 8, 0], 0));
    let back = roots.state.path().join("moved");
    let moved = revisions(&exported(&roots.to, &third, &back));
    let file = revisions(&file);
    assert_eq!(moved, anew(file.clone(), &unmapped_root(third[1])));
    for (row, first) in moved.iter().zip(&file) {
        for id in ["object_id", "decision_id"] {
            let [id, first] = [row, first].map(|row| row[id].as_str().unwrap());
            assert_eq!((id.len(), &id[..28]), (36, &first[..28]));
            assert_ne!(id, first);
        }
    }
    let before = stored(&roots.from);
    let returned = import_in(&roots.from, &back, &["ada=ada"]);
    assert_eq!(returned, done([8, 8, 0], 0));
    assert_eq!(stored(&roots.from), before);
    drop(daemons.map(FixtureProcess::shutdown));
}

/// The id that a copy of the memory of the id `old` has in the workspace of the term `here`. Of `mem_` or `dec_` and 32
/// digits it keeps the first 24, and of any other id the whole, less what a copy has behind it, and `~`. Behind that stand 8
/// digits, or 16, of the SHA-256 over the rule's tag and the two words, each behind its length as eight big-endian bytes.
pub fn new_id(here: &str, old: &str) -> String {
    let is_ours = old.len() == 36 && (old.starts_with("mem_") || old.starts_with("dec_"));
    let (first, mark, digits) = match old.split_once('~') {
        _ if is_ours => (&old[..28], "", 8),
        Some((first, _)) => (first, "~", 16),
        None => (old, "~", 16),
    };
    let mut hashed = b"eidnara.import.copy.v1".to_vec();
    for word in [here, first] {
        hashed.extend((word.len() as u64).to_be_bytes());
        hashed.extend(word.as_bytes());
    }
    format!("{first}{mark}{}", &sha256_hex(&hashed)[..digits])
}

/// `rows` of a file with each of their ids anew for the workspace or the project at `root`, as [`new_id`] gives it.
pub fn anew(mut rows: Vec<Value>, root: &Path) -> Vec<Value> {
    let here = term_of(root);
    for row in &mut rows {
        for member in ["object_id", "decision_id", "replaces"] {
            if let Some(id) = row.get_mut(member) {
                *id = json!(new_id(&here, id.as_str().unwrap()));
            }
        }
    }
    rows
}

/// The scene's memories go to another data root under another id. A second and a third run change no row of either store.
/// An export of that workspace names it in its first line and has the file's records one for one, each id anew by the
/// rule: the ids of the first line are worked by `sha256sum`, and all of them here. A search there shows the new key, by
/// which the memory is erased; behind that the same import stops at its line, and the text stays erased.
///
/// Rejects an import that keeps the file's keys, one whose rule takes in what differs from run to run, which stores each
/// memory again, and a build that changes the rule, which stores a file again that an earlier build has stored.
#[tokio::test]
async fn an_import_under_another_id_gives_each_memory_a_key_of_that_workspace() {
    let roots = roots();
    let daemons = [start(&roots.from), opened(start(&roots.to)).await];
    lay_fifteen(&daemons[0]).await;
    let file = exported(&roots.from, &NAMED, &roots.file);
    let import = || import_of(&roots.to, &INTO, &roots.file, &BOTH);
    assert_eq!(import(), done([15, 17, 8], 0));
    let behind = stored(&roots.to);
    for _ in 0..2 {
        assert_eq!(import(), done([15, 17, 8], 0));
        assert_eq!(stored(&roots.to), behind);
    }
    let moved = exported(&roots.to, &INTO, &roots.state.path().join("moved"));
    let here = term_of(&unmapped_root(RECEIVER));
    assert_eq!(moved.lines().next(), Some(&*head(&here)));
    let moved = revisions(&moved);
    assert_eq!(moved, anew(revisions(&file), &unmapped_root(RECEIVER)));
    assert_eq!(moved[0]["object_id"], "shared0~73257e1258fb0e7b");
    assert_eq!(moved[0]["decision_id"], "dec-shared0~3dfade0a3917c8bb");

    let key = new_id(&here, "shared2");
    let members = json!({"workspace": RECEIVER});
    let found = ask_as(&roots.to, &members, "alice", |handle| {
        vec![find("f-1", handle, "shared20003")]
    });
    let results = parsed(&found)[0]["results"].clone();
    assert_eq!(json!([results[0]["key"], results[1]]), json!([key, null]));
    let shared2 = [&INTO[..], &["--key", &key]].concat();
    set(&roots.to, "erase-record", &shared2);
    assert_eq!(import(), held(4, 16));
    assert_eq!(payload(&roots.to, &key), marker());
    drop(daemons.map(FixtureProcess::shutdown));
}

/// The file goes to another data root under another id, and the one that is written there comes back under the old id. It
/// finds the memories that stand there by the keys that they had, and no row changes. A correction that was made in the
/// other place meanwhile then takes its place behind the memory that it corrects, a memory that was retired there is retired
/// here, and a correction that was made in the old place stays; where both places corrected one memory, the import is refused with no row changed. Behind a delete in the old
/// workspace nothing comes back under that data root: not the first file, not the one that came back, and neither of them
/// under a third id, and each text stays erased. The other data root, which erased nothing, takes the first file under the
/// old id too.
///
/// Rejects an import that stores a second time what came back, one that lets a copy's new key hide that its memory was
/// erased, and one that asks the workspace that it stores into alone what was erased.
#[tokio::test]
async fn a_file_that_comes_back_finds_its_memories_and_is_no_way_back_from_a_delete() {
    let roots = roots();
    let daemons = [start(&roots.from), opened(start(&roots.to)).await];
    let (subject, receiver) = (unmapped_root(SUBJECT), unmapped_root(RECEIVER));
    lay_fifteen(&daemons[0]).await;
    let file = exported(&roots.from, &NAMED, &roots.file);
    let whole = done([15, 17, 8], 0);
    let there = import_of(&roots.to, &INTO, &roots.file, &BOTH);
    assert_eq!(there, whole);
    let place = |name: &str| roots.state.path().join(name);
    exported(&roots.to, &INTO, &place("back"));
    let before = stored(&roots.from);
    assert_eq!(import_in(&roots.from, &place("back"), &BOTH), whole);
    assert_eq!(stored(&roots.from), before);

    let correct = async |old: &str, here: &str, there: &str| {
        let of = |old: &str, new: &str| vec![supersede(old, new, 2, &prose(new, 12))];
        if !here.is_empty() {
            put(&daemons[0], &subject, here, of(old, here)).await;
        }
        if !there.is_empty() {
            let old = new_id(&term_of(&receiver), old);
            put(&daemons[1], &receiver, there, of(&old, there)).await;
        }
    };
    correct("shared2", "", "theirs").await;
    correct("shared3", "ours", "").await;
    let gone = retire_decision(&new_id(&term_of(&receiver), "shared5"));
    put(&daemons[1], &receiver, "gone", vec![gone]).await;
    exported(&roots.to, &INTO, &place("corrected"));
    let corrected = import_in(&roots.from, &place("corrected"), &BOTH);
    assert_eq!(corrected, done([15, 18, 8], 0));
    let told = |file: &str| -> Vec<Value> {
        let members = ["object_id", "state", "replaces", "summary"];
        let rows = revisions(file).into_iter();
        rows.map(|row| json!(members.map(|member| &row[member])))
            .collect()
    };
    let mut expected = told(&file);
    for row in expected.iter_mut() {
        if ["shared2", "shared3"].contains(&row[0].as_str().unwrap()) {
            row[1] = json!("corrected");
        } else if row[0] == "shared5" {
            assert_eq!(row[1], "live");
            row[1] = json!("retired");
        }
    }
    let theirs = new_id(&term_of(&subject), "theirs");
    for (id, old, words) in [("ours", "shared3", "ours"), (&theirs, "shared2", "theirs")] {
        expected.push(json!([id, "live", old, prose(words, 12)]));
    }
    assert_eq!(
        told(&exported(&roots.from, &NAMED, &place("again"))),
        expected
    );
    correct("shared4", "ours4", "theirs4").await;
    exported(&roots.to, &INTO, &place("parted"));
    let before = stored(&roots.from);
    let another = because("the workspace holds a memory of the file with another text");
    assert_eq!(import_in(&roots.from, &place("parted"), &BOTH), another);
    assert_eq!(stored(&roots.from), before);

    for act in ["archive", "delete-memory", "restore"] {
        set(&roots.from, act, &NAMED);
    }
    let before = stored(&roots.from);
    for named in [NAMED, ["--workspace", "workspace-c"]] {
        for from in [&roots.file, &place("back"), &place("parted")] {
            let ended = import_of(&roots.from, &named, from, &BOTH);
            assert_eq!(ended, held(2, 0), "{named:?}");
        }
    }
    assert_eq!(stored(&roots.from), before);
    assert_eq!(payload(&roots.from, "shared2"), marker());
    assert_eq!(import_in(&roots.to, &roots.file, &BOTH), whole);
    assert_eq!([NAMED, INTO].map(|named| live(&roots.to, &named)), [14, 13]);
    drop(daemons.map(FixtureProcess::shutdown));
}

/// A memory that was corrected twice, a retired one and a live one go to another id. A later file of the same workspace has
/// one more correction of the first and the retirement of the live one, and its import finds both. Each export of the
/// target has the records of the file that was read in last, and a Read of the first one's new key answers its newest text.
/// The retired one of a file of the target's own finds the copy that stands, and no row changes.
///
/// Rejects an import that gives a line's own ids anew and keeps the one that it replaces, and one that retires by the
/// file's id or under an operation key made of it.
#[tokio::test]
async fn a_later_file_finds_the_records_that_stand_under_new_keys() {
    let roots = roots();
    let daemon = opened(start(&roots.to)).await;
    let first = [
        line("first", 1, "", "corrected", ""),
        line("gone", 1, "", "retired", ""),
        line("later", 1, "", "live", ""),
        line("second", 2, "first", "corrected", ""),
        line("third", 3, "second", "live", ""),
    ];
    let mut further = first.to_vec();
    further[2] = line("later", 1, "", "retired", "");
    further[4] = line("third", 3, "second", "corrected", "");
    further.push(line("fourth", 4, "third", "live", ""));
    for (lines, name) in [(&first[..], "one"), (&further, "two")] {
        let file = whole(lines);
        std::fs::write(&roots.file, &file).unwrap();
        let ended = import_of(&roots.to, &INTO, &roots.file, &[]);
        assert_eq!(ended, done([3, lines.len(), 0], 0));
        let moved = exported(&roots.to, &INTO, &roots.state.path().join(name));
        let expected = anew(revisions(&file), &unmapped_root(RECEIVER));
        assert_eq!(revisions(&moved), expected);
    }
    std::fs::write(&roots.file, whole_of(RECEIVER, &first[1..2])).unwrap();
    let before = stored(&roots.to);
    let own = import_of(&roots.to, &INTO, &roots.file, &[]);
    assert_eq!((own, stored(&roots.to)), (done([1, 1, 0], 0), before));
    let key = new_id(&term_of(&unmapped_root(RECEIVER)), "first");
    let read = read_as(
        &roots.to,
        &json!({"workspace": RECEIVER}),
        "ada",
        &[(key, 4)],
    );
    let read = &parsed(&read)[0];
    assert_eq!(read["content"]["summary"], prose("fourth", 12), "{read}");
    daemon.shutdown();
}

/// The records that capture keeps of three memories name one another and a memory that the file lacks, in each form of its
/// writers; the id of the one that the file lacks is one that JSON writes with an escape, and one name stands behind a text
/// with a letter of two bytes. Behind an import under another id each name is the new key, by which the memory that contests
/// the first is read, and nothing else is changed: no session, message or evidence that is named as a memory is, no number
/// that no value tree holds, no first of a member that stands twice, no member of another shape than its writers give it (a
/// number or `null` where a name belongs, a text where a list or an object does, a list where an object does), no reason of
/// an agent that revised a captured memory, and no record of a memory that capture did not write. A second run changes no
/// row. A later sentence that replaces the first retires its note. Under the file's own id each record stands as the file
/// has it, and the file that the other workspace wrote finds each there, by the names that it has there.
///
/// Rejects an import that leaves these names as they are: the statement then reads as one that nobody contests, and its
/// note outlives it. Rejects one that ends at a member of another shape, which stores nothing of such a file; one that makes
/// a name's key of its JSON text, where the memory's own is made of its id; one that counts a name's place in letters; and
/// one that gives the names anew under the workspace that the file was written from, where each memory keeps its key.
#[tokio::test]
async fn the_memories_that_a_captured_one_names_are_named_by_their_new_keys() {
    let roots = roots();
    let daemon = opened(FixtureProcess::start_folding_at(roots.to.clone())).await;
    let ids = [
        "said", "report", "ended", "plain", "revised", "note", "found", "quoted",
    ];
    let records = |key: &dyn Fn(&str) -> String| {
        let (source, session) = ("memory_capture", "note");
        let by = |memory: String| json!({"memory": memory, "session": session, "stated_seq": 3, "effect": "moot", "message": "said"});
        let records = [
            json!({"source": source, "session": session, "quote": CAPTURED, "restates": key("note"), "contested_by": by(key("report")), "replaces_observation": {"recorded_seq": 3}}),
            json!({"source": source, "session": session, "contests": [key("said"), " ", key("ab\\sent")], "citation_evidence": ["note"]}),
            json!({"source": source, "session": session, "lead": "n\u{e9}e", "typed_before": key("said"), "ended_by": by(key("report")), "changed_by": by(key("said"))}),
            json!({"source": source, "session": session, "changed_by": {"effect": "moot"}, "restates": 7, "typed_before": null, "contests": "said", "contested_by": ["said"], "ended_by": "said"}),
            json!({"session": session, "restates": "said"}),
            json!({"source": source, "session": session, "restates": "said"}),
            json!({"source": source, "session": session, "restates": "said"}),
            json!({"source": source, "session": session, "restates": "said"}),
        ];
        let wide = r#"{ "wide":1e400, "changed_by":{"memory":"said"}, "wide" :2,"changed_by""#;
        records.map(|record| {
            let record = record.to_string().replace(",\"", " , \"");
            record.replacen("{\"changed_by\"", wide, 1)
        })
    };
    let rows = ids.into_iter().zip(records(&str::to_owned));
    let lines = rows.map(|(id, record)| {
        let mut row = line(id, 1, "", "live", ALICE);
        let why = prose(&format!("{id}why"), 12);
        row = row.replace(&json!(why).to_string(), &json!(record).to_string());
        if id != "note" {
            row = row.replacen("eidnara_memory", "memory_capture", 1);
            row = row.replacen("\"DECISION\"", "\"CONFIG_VALUES\"", 1);
        }
        match id {
            "said" | "note" => row.replacen(&prose(id, 12), CAPTURED, 1),
            "found" => row.replacen("\"CONFIG_VALUES\"", "\"FINDING\"", 1),
            "quoted" => row.replacen("\"assistant\"", "\"user\"", 1),
            _ => row,
        }
    });
    std::fs::write(&roots.file, whole(&lines.collect::<Vec<_>>())).unwrap();
    let import = || import_of(&roots.to, &INTO, &roots.file, &["alice=ada"]);
    assert_eq!(import(), done([8, 8, 8], 0));
    let behind = stored(&roots.to);
    assert_eq!(import(), done([8, 8, 8], 0));
    assert_eq!(stored(&roots.to), behind);
    let project = unmapped_root(RECEIVER);
    let key = |id: &str| new_id(&term_of(&project), id);
    let held = ids.map(|id| payload(&roots.to, &key(id))["rationale"].clone());
    assert_eq!(json!(held), json!(records(&key)));
    let members = json!({"workspace": RECEIVER});
    let read = read_as(&roots.to, &members, "ada", &[(key("report"), 1)]);
    assert_eq!(served(&read), [0]);

    let later = "The staging deploy port is 5432zq.";
    capture_one_and_leave_one(&daemon, &project, "ada", later, Some(CAPTURED)).await;
    let ended = |id: &str| {
        let ended = "SELECT count(invalidated_commit_seq) FROM object_registry WHERE object_id=";
        count(&roots.to, &format!("{ended}'{}'", key(id)))
    };
    assert_eq!(["said", "note", "report"].map(ended), [1, 1, 0]);

    let own = import_in(&roots.to, &roots.file, &["alice=ada"]);
    assert_eq!(own, done([8, 8, 8], 0));
    let held = ids.map(|id| payload(&roots.to, id)["rationale"].clone());
    assert_eq!(json!(held), json!(records(&str::to_owned)));
    // The file that another workspace wrote finds each record here as it stands, by the names that it has here.
    let (desk, back) = (["--workspace", "desk"], roots.state.path().join("back"));
    let there = import_of(&roots.to, &desk, &roots.file, &["alice=ada"]);
    assert_eq!(there, done([8, 8, 8], 0));
    exported(&roots.to, &desk, &back);
    let before = stored(&roots.to);
    assert_eq!(
        import_in(&roots.to, &back, &["ada=ada"]),
        done([8, 8, 8], 0)
    );
    assert_eq!(stored(&roots.to), before);
    daemon.shutdown();
}

/// A project's file is read in through a link to that project's root, beside another id, and keeps its keys. Once the link
/// points to another project, each key is new. The project's file gives new keys in the unmapped workspace `desk`, and that
/// workspace's file in a project beside `desk`. Each record keeps the rest of its two revisions, and an export through the
/// link names the project that it points to.
///
/// Rejects an import or an export that takes the paths as they are given, and an import that compares the ids.
#[tokio::test]
async fn a_file_keeps_its_keys_by_the_real_root_whatever_id_stands_beside_it() {
    let roots = roots();
    let daemon = opened(start(&roots.to)).await;
    let [one, two, three, link] =
        ["one", "two", "three", "link"].map(|name| root_of(&roots.state).join(name));
    let desk = unmapped_root("desk");
    let lines = [
        line("first", 1, "", "corrected", ""),
        line("second", 2, "first", "live", ""),
    ];
    for (from, into, id) in [
        (&one, &one, "another"),
        (&one, &two, "another"),
        (&one, &desk, "desk"),
        (&desk, &three, "desk"),
    ] {
        let mut named = vec!["--workspace", id];
        if into != &desk {
            std::fs::create_dir_all(into.join(".git")).unwrap();
            let _ = std::fs::remove_file(&link);
            std::os::unix::fs::symlink(into, &link).unwrap();
            named.extend(["--directory", link.to_str().unwrap()]);
        }
        let file = headed(&head(&term_of(from)), &lines);
        std::fs::write(&roots.file, &file).unwrap();
        let ended = import_of(&roots.to, &named, &roots.file, &[]);
        assert_eq!(ended, done([1, 2, 0], 0));
        let to = tempfile::tempdir().unwrap();
        let moved = exported(&roots.to, &named, &to.path().join("to"));
        assert_eq!(moved.lines().next(), Some(&*head(&term_of(into))));
        let rows = revisions(&file);
        let expected = if from == into { rows } else { anew(rows, into) };
        assert_eq!(revisions(&moved), expected, "{into:?}");
    }
    daemon.shutdown();
}

/// A file is read in under a second workspace of its data root and under its own id in another one. Behind the erase of one
/// of its memories in the first workspace both copies are read whole, the file is what it was and the first key is missing.
/// Under that data root the file is no way back to the erased text, whatever workspace it is read into, and neither is the
/// file that the copy's workspace writes: each stops at that memory. Once the copy is erased and nothing else, the data
/// root where that happened refuses the memory too, also to the workspace that wrote the file.
///
/// Rejects an erase that reaches a copy or the file, and an import that brings the erased text back under any id.
#[tokio::test]
async fn an_erase_reaches_no_copy_and_no_file_brings_it_back() {
    let roots = roots();
    let daemons = [start(&roots.from), opened(start(&roots.to)).await];
    let notes = ["one", "two"].map(|id| insert(id, id)).to_vec();
    put(&daemons[0], &unmapped_root(SUBJECT), "notes", notes).await;
    let file = exported(&roots.from, &NAMED, &roots.file);
    for root in [&roots.from, &roots.to] {
        let ended = import_of(root, &INTO, &roots.file, &[]);
        assert_eq!(ended, done([2, 2, 0], 0));
    }
    let copied = roots.state.path().join("copied");
    exported(&roots.from, &INTO, &copied);
    let one = [&NAMED[..], &["--key", "one"]].concat();
    set(&roots.from, "erase-record", &one);
    let read = |root: &Path, id: &str, key: &str| {
        let keys = [(key.to_owned(), 1)];
        parsed(&read_as(root, &json!({"workspace": id}), "ada", &keys)).remove(0)
    };
    let new = new_id(&term_of(&unmapped_root(RECEIVER)), "one");
    for root in [&roots.from, &roots.to] {
        let whole = read(root, RECEIVER, &new);
        assert_eq!(whole["content"]["summary"], prose("one", 12));
    }
    assert!(missing(&read(&roots.from, SUBJECT, "one")));
    assert_eq!(std::fs::read_to_string(&roots.file).unwrap(), file);
    let third = ["--workspace", "workspace-c"];
    let before = stored(&roots.from);
    for from in [&roots.file, &copied] {
        // The other memory stands in the first workspace.
        assert_eq!(import_in(&roots.from, from, &[]), held(2, 1));
        assert_eq!(import_of(&roots.from, &third, from, &[]), held(2, 0));
    }
    assert_eq!(stored(&roots.from), before);
    assert_eq!(payload(&roots.from, "one"), marker());

    let copy = [&INTO[..], &["--key", &new]].concat();
    set(&roots.to, "erase-record", &copy);
    let before = stored(&roots.to);
    assert_eq!(import_in(&roots.to, &roots.file, &[]), held(2, 0));
    assert_eq!(stored(&roots.to), before);
    drop(daemons.map(FixtureProcess::shutdown));
}

/// A wrong argument is a usage error with status 2 that repeats no value, and each value at its bound passes the parser. A
/// name can hold `=` behind the first one.
///
/// Rejects a parser that carries a person under one name where the pair is not whole, one that takes the second of two
/// words for one person in silence, one that takes a name of another option for a value, and one that takes the word of
/// no value out of a value's place, so that the word behind it is the value.
#[test]
fn a_wrong_argument_of_import_is_a_usage_error() {
    let state = private_dir();
    let root = root_of(&state);
    let whole = [
        "--workspace",
        "zebrine",
        "--operator",
        "zebrine",
        "--from",
        "zebrine",
    ];
    let pair = "--principal requires <old>=<new>, each of 1 to 256 bytes";
    let wide = format!("zebrine={}", "n".repeat(257));
    let with = |further: &[&'static str]| [&whole[..], further].concat();
    for (args, reason) in [
        (whole[..4].to_vec(), "workspace import requires --from"),
        (whole[2..].to_vec(), "workspace import requires --workspace"),
        (
            [&whole[..2], &whole[4..]].concat(),
            "workspace import requires --operator",
        ),
        (with(&["--principal"]), pair),
        (with(&["--principal", "zebrine"]), pair),
        (with(&["--principal", "=zebrine"]), pair),
        (with(&["--principal", "zebrine="]), pair),
        ([&whole[..], &["--principal", &wide]].concat(), pair),
        (
            with(&["--principal", "zebrine=a", "--principal", "zebrine=b"]),
            "duplicate <old> of --principal",
        ),
        (with(&["--from", "zebrine"]), "duplicate --from"),
        (
            with(&["--to", "zebrine"]),
            "unknown workspace argument: --to",
        ),
        (
            [&whole[..4], &["--from", "--principal", "a=b"]].concat(),
            "--from requires a value",
        ),
        (
            [&whole[..4], &["--from", DROP, "zebrine"]].concat(),
            "--from requires a value",
        ),
        (
            with(&["--principal", DROP, "zebrine=a"]),
            "--principal requires a value",
        ),
        (
            [&whole[..3], &[" "], &whole[4..]].concat(),
            "--operator requires 1 to 512 bytes that are not all blank",
        ),
        (
            with(&["--directory", "zebrine"]),
            "--directory requires an absolute path of at most 4096 bytes",
        ),
    ] {
        let (status, stdout, stderr) = ended(workspace_command(&root, "import", &args));
        assert_eq!((status, stdout.as_str()), (2, ""), "{args:?}: {stderr}");
        let said = format!("eidnara-host: {reason}\nusage: eidnara-host <command>\n");
        assert!(stderr.starts_with(&said), "{args:?}: {stderr}");
        assert!(!stderr.contains("zebrine"), "{stderr}");
    }
    let longest = format!("{}={}", "o".repeat(256), "=".repeat(256));
    let unread = import_in(&root, &root.join("absent"), &[&longest, DROP, "b=c", "c=c"]);
    assert_eq!(unread, refused("import refused with file_not_read"));
}
