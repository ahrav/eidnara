//! A workspace past one page of `kernel.project.export` (`docs/host-wire-protocol.md`, Section 7.23): where a page ends,
//! what the pages of one `snapshot` share and which request is refused, and the file that the operator's commands write
//! and read of such a workspace. The fixture daemon answers the pages, but for the run of changes between two pages,
//! which a handler in the test's process answers, and for the conflicts in a row, which a host of the test's own gives.

use std::path::Path;

use daemon::dispatch::PreparedOutcome;
use daemon::kernel_route_fixtures::{route_identity, route_request};
use portable_gateway::unmapped_root;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use super::command::{Scripted, erase_in};
use super::delete::put;
use super::export::*;
use super::files::{commit, send_as, start};
use super::import::{
    INTO, NAMED, RECEIVER, Roots, anew, because, done, exported, headed, import_in, import_of,
    opened, roots, whole,
};
use super::route::write;
use super::scene::*;
use super::show::{put_for, stored};
use super::support::direct_host::{FixtureProcess, request_json};
use super::support::kernel_daemon::{
    KernelDaemon, SESSION, StartOptions, commit_request, retire_decision, state_kind,
};
use super::workspaces::rows;

const METHOD: &str = "kernel.project.export_page";

/// The request of `session` for the first page of `project`, or for the one behind the row `after` of the answer `of`.
fn ask(session: &str, project: &Path, behind: Option<(&str, &Value)>) -> Value {
    let mut ask = route_request(METHOD, session, project);
    let (after, of) = behind.map_or((json!(""), json!("")), |(after, of)| {
        (json!(after), of["snapshot"].clone())
    });
    (ask["after"], ask["snapshot"]) = (after, of);
    ask
}

/// The answer of `daemon` to the request for a page of `project`, over a route of its own that names nobody.
async fn paged(daemon: &FixtureProcess, project: &Path, behind: Option<(&str, &Value)>) -> Value {
    send_as(daemon, project, None, ask("operator", project, behind)).await
}

/// `page` with `rows` in the place of its own and no `next`: what a later page of the same state answers.
fn later(page: &Value, rows: Value) -> Value {
    let mut later = page.clone();
    later["rows"] = rows;
    later.as_object_mut().unwrap().remove("next");
    later
}

/// The object ids of the rows of `page`, in their order.
fn ids_of(page: &Value) -> Vec<&str> {
    let rows = page["rows"].as_array().expect("rows");
    rows.iter()
        .map(|row| row["object_id"].as_str().unwrap())
        .collect()
}

/// The row of an answer that is the file's `line`.
fn row(line: String) -> Value {
    serde_json::from_str(&line).expect("a line")
}

/// Writes a memory for each of `ids` in groups of 256, each group in one commit. Rows of one commit stand in the order of
/// their ids.
async fn lay(daemon: &FixtureProcess, project: &Path, ids: &[String]) {
    for part in ids.chunks(256) {
        let written = part.iter().map(|id| insert(id, id)).collect();
        put(daemon, project, &part[0], written).await;
    }
}

/// The files of the export at `to`: the one that stands there, or those that its list names, in the list's order.
fn files_at(to: &Path) -> Vec<String> {
    let first = std::fs::read_to_string(to).unwrap();
    let Ok(list) = serde_json::from_str::<Value>(&first) else {
        return vec![first];
    };
    let part = |nth| std::fs::read_to_string(format!("{}.{nth}", to.display())).unwrap();
    (1..=list["count"].as_u64().expect("a count"))
        .map(part)
        .collect()
}

/// Stores the export of the subject at `roots.file`, one file or a list with its files, under the other data root: in
/// the workspace of the file's own id, whose export is then the same files byte for byte, and under another id, whose
/// export holds the files' lines with each id anew. Each import runs twice, and the second changes no row; the rows of a
/// neighbour there stand byte for byte behind each.
async fn hand_over(roots: &Roots, daemon: &FixtureProcess, counts: [usize; 2]) {
    let theirs = unmapped_root("workspace-b");
    let shared = vec![insert("zebrine0", "zebrine")];
    put(daemon, &theirs, "theirs", shared).await;
    put_for(daemon, &theirs, "alice", &["zebrine1".to_owned()]).await;
    let neighbour = || {
        let rows = rows(&roots.to).into_values().flatten();
        rows.filter(|row| row.contains("zebrine"))
            .collect::<Vec<_>>()
    };
    let (stood, files) = (neighbour(), files_at(&roots.file));
    assert!(stood.len() > 3, "{stood:?}");
    let all = |files: &[String]| -> Vec<Value> {
        let lines = files.iter().flat_map(|file| revisions(file));
        lines.collect()
    };
    for (named, back) in [(NAMED, "back"), (INTO, "back-in")] {
        let back = roots.state.path().join(back);
        let told = done([counts[0], counts[1], 0], 0);
        assert_eq!(import_of(&roots.to, &named, &roots.file, &[]), told);
        let before = stored(&roots.to);
        assert_eq!(import_of(&roots.to, &named, &roots.file, &[]), told);
        assert_eq!(stored(&roots.to), before);
        exported(&roots.to, &named, &back);
        let read = files_at(&back);
        if named == NAMED {
            assert!(read == files, "the files that were read back differ");
        } else {
            let there = unmapped_root(RECEIVER);
            let head = head(&term_of(&there));
            assert!(read.iter().all(|file| file.lines().next() == Some(&head)));
            assert!(all(&read) == anew(all(&files), &there));
        }
        assert_eq!(neighbour(), stood);
    }
}

/// 8,192 carried rows beside a memory that is left out are one page with no `next`, and the page behind its last row is
/// empty. With a row more the first page names its last row and the second holds the one row behind it, with the counts,
/// the archive and the `snapshot` of the first. Those 8,193 memories of one revision each are exported as two files of
/// whole memories and a list that names the state, the count and each file's digest; the second file is stored by
/// itself as a file of today is, a list whose file is missing or changed, or that names
/// one file twice, is refused with nothing written, and the files are handed over. A
/// record whose correction stands behind the cut has a row on each page, and one whose correction there is marked stale
/// has a row on neither and is counted on both. An import into that workspace, which holds a correction's two rows on
/// two pages, finds each line of its own export there.
///
/// Rejects a page that is cut past or ahead of 8,192 rows, one that skips its first row or repeats the row ahead of it,
/// a record judged by the rows of one page alone, a `next` on a last page, an import that reads its target's first
/// page for all of it, a list that is trusted without its files, and a file of a set that a reader of one file refuses.
#[tokio::test]
async fn a_page_ends_with_its_8192nd_row_and_judges_a_record_whole() {
    let roots = roots();
    let daemons = [start(&roots.from), opened(start(&roots.to)).await];
    let project = unmapped_root(SUBJECT);
    let page = async |behind| paged(&daemons[0], &project, behind).await;
    let ids: Vec<String> = (0..=BOUND).map(|at| format!("row{at:05}")).collect();
    lay(&daemons[0], &project, &ids[..BOUND]).await;
    let rejected = vec![
        insert("beside", "beside"),
        mark("beside", "explicit_reject"),
    ];
    for (key, operation) in ["beside", "reject"].into_iter().zip(rejected) {
        put(&daemons[0], &project, key, vec![operation]).await;
    }
    let only = page(None).await;
    assert_eq!(ids_of(&only), ids[..BOUND]);
    assert_eq!(
        (only.get("next"), &only["left_out"]["hidden"]),
        (None, &json!(1))
    );
    let behind_the_last = page(Some((&ids[BOUND - 1], &only))).await;
    assert_eq!(behind_the_last, later(&only, json!([])));

    lay(&daemons[0], &project, &ids[BOUND..]).await;
    let first = page(None).await;
    assert_eq!(ids_of(&first), ids[..BOUND]);
    assert_eq!(first["next"], json!(ids[BOUND - 1]));
    let second = page(Some((&ids[BOUND - 1], &first))).await;
    let one = row(line(&ids[BOUND], 1, "", "live", ""));
    assert_eq!(second, later(&first, json!([one])));
    let lines: Vec<String> = ids.iter().map(|id| line(id, 1, "", "live", "")).collect();
    set(&roots.from, "archive", &NAMED);
    let archived = page(None).await;
    assert_eq!(export_of(&roots.from, &NAMED, &roots.file).0, 0);
    set(&roots.from, "restore", &NAMED);
    // The files hold whole memories in their order: 8,192 of one revision fill the first.
    let parts = [whole(&lines[..BOUND]), whole(&lines[BOUND..])];
    assert!(files_at(&roots.file) == parts, "the files differ");
    let digests = parts
        .each_ref()
        .map(|part| format!("{:x}", Sha256::digest(part)));
    let list = format!(
        "{{\"form\":\"eidnara-workspace-memory-files\",\"version\":1,\"snapshot\":{},\"count\":2,\"files\":{}}}\n",
        archived["snapshot"],
        json!(digests)
    );
    assert_eq!(std::fs::read_to_string(&roots.file).unwrap(), list);
    // The second file is a whole file to a reader that knows no list, and the list does not go on without it.
    let second = roots.state.path().join("memories.2");
    let alone = import_of(&roots.to, &["--workspace", "alone"], &second, &[]);
    assert_eq!(alone, done([1, 1, 0], 0));
    let (away, before) = (roots.state.path().join("away"), stored(&roots.to));
    std::fs::rename(&second, &away).unwrap();
    let lacks = because("file 2 of 2 is missing or is not the one that the list names");
    assert_eq!(import_in(&roots.to, &roots.file, &[]), lacks);
    std::fs::write(&second, &parts[0]).unwrap();
    assert_eq!(import_in(&roots.to, &roots.file, &[]), lacks);
    // A list that names the first file twice, by its digest, is no list of an export. Neither is one that names an
    // empty file twice, which holds no line that a second time would show.
    let twice = roots.state.path().join("twice");
    let formless = because("the file is of another form");
    for file in [&parts[0], &whole(&[])] {
        for nth in [".1", ".2"] {
            std::fs::write(format!("{}{nth}", twice.display()), file).unwrap();
        }
        let digest = format!("{:x}", Sha256::digest(file));
        let repeated = list
            .replace(&digests[0], &digest)
            .replace(&digests[1], &digest);
        std::fs::write(&twice, repeated).unwrap();
        assert_eq!(import_in(&roots.to, &twice, &[]), formless);
    }
    // So is one whose two files hold one second id under two first ones.
    let both = ["one", "two"]
        .map(|id| whole(&[line(id, 1, "", "live", "").replace("dec-two", "dec-one")]));
    for (nth, file) in [".1", ".2"].into_iter().zip(&both) {
        std::fs::write(format!("{}{nth}", twice.display()), file).unwrap();
    }
    let named = both
        .each_ref()
        .map(|file| format!("{:x}", Sha256::digest(file)));
    let shared = list
        .replace(&digests[0], &named[0])
        .replace(&digests[1], &named[1]);
    std::fs::write(&twice, shared).unwrap();
    assert_eq!(import_in(&roots.to, &twice, &[]), formless);
    assert_eq!(stored(&roots.to), before);
    std::fs::rename(&away, &second).unwrap();
    hand_over(&roots, &daemons[1], [BOUND + 1, BOUND + 1]).await;

    for (at, again) in ["again0", "again1"].into_iter().enumerate() {
        let corrected = supersede(&ids[at], again, 2, &prose(again, 12));
        put(&daemons[0], &project, again, vec![corrected]).await;
    }
    let stale = vec![mark("again1", "mark_stale")];
    put(&daemons[0], &project, "stale", stale).await;
    let first = page(None).await;
    let carried: Vec<&str> = ids
        .iter()
        .map(String::as_str)
        .filter(|id| *id != ids[1])
        .collect();
    assert_eq!(
        (ids_of(&first), &first["next"]),
        (carried, &json!(ids[BOUND]))
    );
    assert_eq!(first["rows"][0], row(line(&ids[0], 1, "", "corrected", "")));
    assert_eq!(first["left_out"]["stale"], json!(1));
    let second = page(Some((&ids[BOUND], &first))).await;
    let across = row(line("again0", 2, &ids[0], "live", ""));
    assert_eq!(second, later(&first, json!([across])));
    let more = roots.state.path().join("more");
    set(&roots.from, "archive", &NAMED);
    let (_, told, _) = export_of(&roots.from, &NAMED, &more);
    set(&roots.from, "restore", &NAMED);
    let counted = r#"{"records":8192,"revisions":8193,"retired":0,"kept_for_one_person":0,"left_out":{"hidden":1,"disputed":0,"stale":1,"erased":0,"joined":0,"daemon_written":0},"files":2,"state":"written"}"#;
    assert_eq!(told, format!("{counted}\n"));
    let before = stored(&roots.from);
    assert_eq!(
        import_in(&roots.from, &more, &[]),
        done([BOUND, BOUND + 1, 0], 0)
    );
    assert_eq!(stored(&roots.from), before);
    for daemon in daemons {
        daemon.shutdown();
    }
}

/// A list names two files, and in the second one's place stands a FIFO that nobody writes to. The import ends with its
/// line for a file that is missing, with no daemon asked. An import that waited there for a writer would not end: this
/// test gives it none, and a run that does not return ends as a failure (`.config/nextest.toml`).
///
/// Rejects an import that opens a file of a set with a wait for a FIFO's writer.
#[test]
fn a_fifo_among_the_files_of_a_set_is_not_waited_for() {
    let roots = roots();
    let parts = ["one", "two"].map(|id| whole(&[line(id, 1, "", "live", "")]));
    let digests = parts
        .each_ref()
        .map(|part| format!("{:x}", Sha256::digest(part)));
    let list = format!(
        "{{\"form\":\"eidnara-workspace-memory-files\",\"version\":1,\"snapshot\":\"{}\",\"count\":2,\"files\":{}}}\n",
        "0".repeat(64),
        json!(digests)
    );
    std::fs::write(&roots.file, list).unwrap();
    let member = |nth: usize| format!("{}.{nth}", roots.file.display());
    std::fs::write(member(1), &parts[0]).unwrap();
    let mode = rustix::fs::Mode::RUSR | rustix::fs::Mode::WUSR;
    let fifo = rustix::fs::FileType::Fifo;
    rustix::fs::mknodat(rustix::fs::CWD, member(2), fifo, mode, 0).unwrap();
    let lacks = because("file 2 of 2 is missing or is not the one that the list names");
    assert_eq!(import_in(&roots.to, &roots.file, &[]), lacks);
}

/// The file's line of the memory `id` that holds `summary` alone.
fn plain(id: &str, summary: &str) -> String {
    let summary = json!(summary);
    format!(
        r#"{{"object_id":"{id}","decision_id":"dec-{id}","revision":1,"lineage":"eidnara_memory","source_kind":"assistant","category":"DECISION","sensitivity":"normal","summary":{summary},"rationale":"","state":"live"}}"#
    )
}

/// Nineteen rows whose array is 8 MiB of JSON to the byte, brackets and commas among them, are one page, and their
/// export is one file, as before. With one byte more the last of them opens a second page, far under 8,192 rows; the
/// export is then two files, the second with the one memory that the first has no room for, and they are handed over.
///
/// Rejects a bound that counts a text's bytes in the place of its JSON or leaves the commas out, a page that holds the
/// row that passes the bound, a set of files for a memory that one file holds, and a file past the bound of one.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_page_ends_ahead_of_the_row_that_brings_it_past_8_mib() {
    let roots = roots();
    let daemons = [start(&roots.from), opened(start(&roots.to)).await];
    let wide = "\" ".repeat(150_000);
    let mut lines = Vec::new();
    for (workspace, further) in [("workspace-exact", 0), (SUBJECT, 1)] {
        let project = unmapped_root(workspace);
        let ids: Vec<String> = (0..19).map(|at| format!("wide{further}{at:02}")).collect();
        lines = ids.iter().map(|id| plain(id, &wide)).collect::<Vec<_>>();
        let held = lines[..18].iter().map(|line| line.len() + 1).sum::<usize>() + 1;
        let room = (8 << 20) - held - 1 - plain(&ids[18], "").len();
        lines[18] = plain(&ids[18], &"p".repeat(room + further));
        for (id, line) in ids.iter().zip(&lines) {
            let spec = spec(id, 1, row(line.clone())["summary"].as_str().unwrap(), "");
            let written = vec![json!({"op": "insert_decision", "spec": spec})];
            put(&daemons[0], &project, id, written).await;
        }
        let page = async |behind| paged(&daemons[0], &project, behind).await;
        let rows: Vec<Value> = lines.iter().cloned().map(row).collect();
        let first = page(None).await;
        if further == 0 {
            assert_eq!(first["rows"].to_string().len(), 8 << 20);
            assert!(first["rows"] == json!(rows) && first.get("next").is_none());
            let exact = roots.state.path().join("exact");
            let file = exported(&roots.from, &["--workspace", workspace], &exact);
            let head = head(&term_of(&project));
            assert!(file == headed(&head, &lines), "the file of 8 MiB differs");
            continue;
        }
        assert!(first["rows"] == json!(rows[..18]), "the first page differs");
        assert_eq!(first["next"], json!(ids[17]));
        let second = page(Some((&ids[17], &first))).await;
        assert!(
            second == later(&first, json!(rows[18..])),
            "the second page differs"
        );
    }
    exported(&roots.from, &NAMED, &roots.file);
    let parts = [whole(&lines[..18]), whole(&lines[18..])];
    assert!(files_at(&roots.file) == parts, "the two files differ");
    hand_over(&roots, &daemons[1], [19, 19]).await;
    for daemon in daemons {
        daemon.shutdown();
    }
}

/// A write to another project between two pages leaves the `snapshot`, and the second page is answered. An `after` that
/// names no carried row of the project answers `invalid:not_found`: an id never written, a row of another project and a
/// row of a record that is left out. Behind each change of the project itself, the second page under the first one's
/// `snapshot` answers the conflict and no other member, also where its `after` names no row, and a new first page names
/// another state: a correction, a retirement, one of a row behind the cut, which leaves the first page as it was, an
/// erase of a record that was left out, which moves a count alone, an erase, a mark that leaves a record out, a class
/// that an admission raises, an archive, its end, a second archive and the delete of the project's memory.
///
/// Rejects a state that is the store's tip, one of the first page's rows, of the rows or of the counts alone, a page of a
/// state that has moved, a look for `after` ahead of the state's check, and a place among the rows that are left out.
#[tokio::test]
async fn a_page_of_another_state_than_the_first_is_refused() {
    let daemon = KernelDaemon::start_with(StartOptions {
        harness: "cli".to_owned(),
        ..StartOptions::default()
    })
    .await;
    let project = daemon.project().to_owned();
    let wide = "\" ".repeat(150_000);
    let ids: Vec<String> = (0..22).map(|at| format!("wide{at:02}")).collect();
    for id in &ids {
        let written = json!({"op": "insert_decision", "spec": spec(id, 1, &wide, "")});
        write(&daemon, id, vec![written]).await;
    }
    write(&daemon, "stale", vec![mark(&ids[3], "mark_stale")]).await;
    let page = |behind: Option<(&str, &Value)>| daemon.call(ask(SESSION, &project, behind));
    let mut first = page(None).await;
    assert_eq!(first["next"], json!(ids[18]));
    // A body holds both members as strings, both empty or neither; the method of today answers the same project whole
    // or, as here, with `over`, and takes neither member.
    let with = |after: Value, of: Value| {
        let mut ask = ask(SESSION, &project, None);
        (ask["after"], ask["snapshot"]) = (after, of);
        ask
    };
    let today = route_request("kernel.project.export", SESSION, &project);
    let over =
        json!({"state": {"kind": "available"}, "over": "bytes", "archive": {"state": "open"}});
    assert_eq!(daemon.call(today.clone()).await, over);
    let mut membered = today;
    membered["after"] = json!("");
    let of = first["snapshot"].clone();
    for untaken in [
        membered,
        route_request(METHOD, SESSION, &project),
        with(json!(ids[0]), json!("")),
        with(json!(""), of.clone()),
        with(Value::Null, Value::Null),
        with(json!(1), of),
    ] {
        let refused = daemon.outcome(untaken.clone()).await;
        assert!(
            matches!(&refused, PreparedOutcome::Error { code, .. } if *code == "invalid_params"),
            "{untaken} was taken"
        );
    }
    let elsewhere = tempfile::tempdir().unwrap();
    let route = daemon.bind_root(9, elsewhere.path()).await;
    let theirs = vec![insert("theirs", "theirs")];
    let theirs = commit_request(elsewhere.path(), "theirs", "theirs", theirs);
    assert_eq!(
        state_kind(&daemon.call_on(route, theirs).await),
        "available"
    );
    let rows: Vec<Value> = ids[19..].iter().map(|id| row(plain(id, &wide))).collect();
    let second = page(Some((&ids[18], &first))).await;
    assert!(
        second == later(&first, json!(rows)),
        "the second page differs"
    );

    let archive = |archived: bool| {
        vec![json!({"op": "archive_project", "operator_id": OPERATOR, "archived": archived})]
    };
    let raised = "UPDATE admission_decisions SET sensitivity_class='sensitive'
                  WHERE subject_object_id='wide05'";
    let conflict = json!({"state": {"kind": "conflict", "reason": "known_as_of_advanced"}});
    let missing = json!({"state": {"kind": "invalid", "reason": "not_found"}});
    let changes = [
        ("correct", vec![supersede(&ids[0], "again", 2, "again")]),
        ("retire", vec![retire_decision(&ids[1])]),
        ("later", vec![retire_decision(&ids[20])]),
        ("counted", vec![erase(&ids[3])]),
        ("erase", vec![erase(&ids[2])]),
        ("mark", vec![mark(&ids[4], "mark_stale")]),
        ("raise", Vec::new()),
        ("archive", archive(true)),
        ("restore", archive(false)),
        ("archive again", archive(true)),
        (
            "delete",
            vec![json!({"op": "erase_project", "operator_id": OPERATOR})],
        ),
    ];
    for (key, operations) in changes {
        for after in ["zebrine", "theirs", &ids[3]] {
            assert_eq!(page(Some((after, &first))).await, missing, "{after} {key}");
        }
        if operations.is_empty() {
            let raw = rusqlite::Connection::open(daemon.data_home().join(KERNEL_STORE)).unwrap();
            assert_eq!(raw.execute(raised, []), Ok(1));
        } else {
            // A second archive in the millisecond of the first would have its time.
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            write(&daemon, key, operations).await;
        }
        for after in [ids[18].as_str(), "zebrine"] {
            assert_eq!(page(Some((after, &first))).await, conflict, "{after} {key}");
        }
        let moved = page(None).await;
        assert_ne!(moved["snapshot"], first["snapshot"], "{key}");
        first["snapshot"] = moved["snapshot"].clone();
        assert!(key != "later" || first == moved, "the first page moved");
        first = moved;
    }
    assert_eq!(
        (&first["rows"], &first["left_out"]["erased"]),
        (&json!([]), &json!(22))
    );
}

/// A host that refuses the second page four times is asked for four first pages and no more: the export ends with the
/// line that says so and leaves the directory as it was, and the import ends with its own. Behind three refusals the
/// export writes the file of the fourth reading alone, as one file where one holds it, each reading with a first row
/// and a `snapshot` of its own, and an import whose first reading showed its one line sends that line where the second
/// does not. The first page is asked with two empty strings, and a second page behind the first one's last row and
/// under its `snapshot`; one that fails with another word, one of another `snapshot`, one that holds no row or the row
/// ahead of it again, pages that end with one row twice, a `next` that is no string or not the page's last row, and a
/// row with a `null` in a person's place each end the command with nothing written, and so do an export's pages that
/// give one second id twice or a correction ahead of the row that it replaces. A workspace that is open at
/// the second reading is told to be archived, an archived target ends the import at its first page, a file that stands
/// at the place ends the export ahead of its first, the list of a set that was read behind a refusal names the state
/// of that reading, a set whose list cannot be taken back keeps its files, one file behind the pages whose line
/// cannot be printed is taken back, two pages of one state that count apart or stand under two archives and an
/// answer of today's method with one second id twice give no file, and the answers of today's method, of a
/// first page and of the page behind it that the host gives
/// behind the 30 seconds of a request's default are waited for.
///
/// Rejects a command that reads on without end, one that keeps the rows of a reading that was refused, one that gives up
/// at the first refusal, a second page that names no state, a part of the pages taken as the whole, a row written
/// twice, a list with the state of a reading that was refused, files taken away behind a name that stays, and a request
/// of either method, or for a later page, under the default limit.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_command_begins_again_three_times_where_the_workspace_changes() {
    let state = super::support::gateway_process::private_dir();
    let root = root_of(&state);
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let to = scratch.path().join("memories");
    let host = Scripted::answering(Value::Null);
    let (stop, running) = host
        .serve(&root, Some(host_runtime::wire_digest().to_owned()))
        .await;
    let nothing = json!({"hidden": 0, "disputed": 0, "stale": 0, "erased": 0, "joined": 0, "daemon_written": 0});
    let id = |reading: usize| format!("first{reading}");
    let page = |ids: &[String], archive: &Value, reading: usize| {
        let rows: Vec<Value> = ids
            .iter()
            .map(|id| row(line(id, 1, "", "retired", ALICE)))
            .collect();
        let snapshot = format!("{reading:064x}");
        json!({"state": {"kind": "available"}, "rows": rows, "left_out": nothing, "archive": archive, "snapshot": snapshot})
    };
    let first = |reading: usize, archive: &Value| {
        let mut first = page(&[id(reading)], archive, reading);
        first["next"] = json!(id(reading));
        first
    };
    let last = |reading: usize, archive: &Value| page(&["second".to_owned()], archive, reading);
    let archived = json!({"state": "archived", "operator_id": OPERATOR, "at_ms": 1});
    let open = json!({"state": "open"});
    let conflict = json!({"state": {"kind": "conflict", "reason": "known_as_of_advanced"}});
    let queue = |pages: Vec<Value>| *host.queue.lock().unwrap() = pages.into();
    // Four readings, each refused at its second page, but for the last, which `ends` answers.
    let script = |archive: &Value, ends: &Value| {
        let readings = (1..=4).flat_map(|reading| [first(reading, archive), conflict.clone()]);
        queue(readings.take(7).chain([ends.clone()]).collect());
    };
    let taken = || std::mem::take(&mut *host.requests.lock().unwrap());
    // The places that the pages were asked at; an export asks the method of today once ahead of them, which says `over`.
    let asked = || {
        let pages = taken()
            .into_iter()
            .filter(|request| request["method"] == METHOD);
        pages
            .map(|request| (request["after"].clone(), request["snapshot"].clone()))
            .collect::<Vec<_>>()
    };
    let over = json!({"state": {"kind": "available"}, "over": "rows", "archive": archived});
    (host.answers.lock().unwrap()).insert("kernel.project.export", over.clone());
    let places: Vec<(Value, Value)> = (1..=4)
        .flat_map(|reading| {
            let second = (json!(id(reading)), json!(format!("{reading:064x}")));
            [(json!(""), json!("")), second]
        })
        .collect();
    let said = |line: &str| {
        (
            1,
            String::new(),
            format!("eidnara-host workspace: {line}\n"),
        )
    };
    let empty = Vec::<String>::new();

    script(&archived, &conflict);
    let changed = "the workspace changed while it was read; nothing was written; run the command again when nothing is changed there";
    assert_eq!(export_in(&root, &to), said(changed));
    assert_eq!(
        (asked(), names(scratch.path())),
        (places.clone(), empty.clone())
    );
    let file = scratch.path().join("file");
    std::fs::write(&file, whole(&[line(&id(1), 1, "", "live", "")])).unwrap();
    script(&open, &conflict);
    let again = "import refused: the workspace changed while it was read; nothing was written; run the same command again";
    assert_eq!(import_in(&root, &file, &[]), said(again));
    assert_eq!(asked(), places);
    script(&archived, &last(4, &archived));
    let (status, stdout, _) = export_in(&root, &to);
    let told = r#"{"records":2,"revisions":2,"retired":2,"kept_for_one_person":2,"left_out":{"hidden":0,"disputed":0,"stale":0,"erased":0,"joined":0,"daemon_written":0},"state":"written"}"#;
    assert_eq!((status, stdout), (0, format!("{told}\n")));
    // What the pages hold behind the method's `over` is one file's worth here, so it goes as one file with no list.
    let fourth = [id(4), "second".to_owned()].map(|id| line(&id, 1, "", "retired", ALICE));
    assert_eq!(
        (asked(), std::fs::read_to_string(&to).unwrap()),
        (places, whole(&fourth))
    );

    queue(vec![first(1, &open), conflict.clone(), page(&[], &open, 2)]);
    assert_eq!(import_in(&root, &file, &[]).0, 1);
    let requests = taken();
    let methods = requests.iter().map(|request| request["method"].as_str());
    let sent = [METHOD, METHOD, METHOD, "kernel.commit"].map(Some);
    assert_eq!(methods.collect::<Vec<_>>(), sent);
    assert_eq!(
        requests[3]["operations"][0]["spec"]["object_id"],
        json!(id(1))
    );

    let busy = json!({"state": {"kind": "unavailable", "reason": "store_busy"}});
    let astray = |archive: &Value| {
        let [mut numbered, mut elsewhere] = [first(1, archive), first(1, archive)];
        (numbered["next"], elsewhere["next"]) = (json!(7), json!("zebrine"));
        let mut nobodys = last(1, archive);
        nobodys["rows"][0]["own"] = Value::Null;
        // A page behind a `next` that holds no row, and one that holds the row ahead of it again. Pages that end with
        // one row twice turn back, with rows among them that the import's file does not name.
        let again = page(&[id(1), "second".to_owned()], archive, 1);
        let turn = |id: &str| {
            let mut turn = page(&[id.to_owned()], archive, 1);
            turn["next"] = json!(id);
            turn
        };
        let unrecognized = [
            vec![first(1, archive), last(2, archive)],
            vec![first(1, archive), page(&[], archive, 1)],
            vec![first(1, archive), again],
            vec![turn("x"), turn("y"), turn("x")],
            vec![numbered],
            vec![elsewhere],
            vec![nobodys],
        ];
        let unrecognized = unrecognized.map(|pages| (pages, "unrecognized_answer"));
        [(vec![first(1, archive), busy.clone()], "store_busy")]
            .into_iter()
            .chain(unrecognized)
    };
    let (other, stand) = (scratch.path().join("other"), ["file", "memories"]);
    for (pages, word) in astray(&archived) {
        let asks = pages.len();
        queue(pages);
        let ended = refused(&format!("export refused with {word}"));
        assert_eq!(export_in(&root, &other), ended);
        assert_eq!(
            (asked().len(), names(scratch.path())),
            (asks, stand.map(str::to_owned).to_vec())
        );
    }
    for (pages, word) in astray(&open) {
        let asks = pages.len();
        queue(pages);
        let ended = said(&format!("import refused with {word}; nothing was written"));
        assert_eq!((import_in(&root, &file, &[]), asked().len()), (ended, asks));
    }
    // No export's pages give one second id under two rows, or a correction ahead of the row that it replaces.
    let mut shared = last(1, &archived);
    shared["rows"][0]["decision_id"] = json!(format!("dec-{}", id(1)));
    let mut early = page(&[], &archived, 1);
    early["rows"] = json!([row(line("newer", 2, "older", "retired", ALICE))]);
    early["next"] = json!("newer");
    let late = page(&["older".to_owned()], &archived, 1);
    // Nor do two pages of one state count what is left out apart, or stand under two archives.
    let [mut counted, mut aged] = [last(1, &archived), last(1, &archived)];
    (counted["left_out"]["stale"], aged["archive"]["at_ms"]) = (json!(1), json!(2));
    for pages in [
        vec![first(1, &archived), shared],
        vec![early, late],
        vec![first(1, &archived), counted],
        vec![first(1, &archived), aged],
    ] {
        queue(pages);
        let ended = refused("export refused with unrecognized_answer");
        assert_eq!(export_in(&root, &other), ended);
        assert_eq!(
            (asked().len(), names(scratch.path())),
            (2, stand.map(str::to_owned).to_vec())
        );
    }
    // An archived target ends the import at its first page, and a file that stands at the export's place ends the
    // export ahead of its first.
    queue(vec![first(1, &archived)]);
    let archived_target = refused("import refused: the workspace is archived");
    assert_eq!(
        (import_in(&root, &file, &[]), asked().len()),
        (archived_target, 1)
    );
    assert_eq!(
        (export_in(&root, &to), asked().len()),
        (refused("the file exists"), 0)
    );
    // The answer of today's method is held to the reader's rule as the pages are: one second id under two rows.
    let mut doubled = last(1, &archived);
    let rows = [id(1), "second".to_owned()].map(|id| row(line(&id, 1, "", "retired", ALICE)));
    doubled["rows"] = json!(rows);
    doubled["rows"][1]["decision_id"] = json!(format!("dec-{}", id(1)));
    doubled.as_object_mut().unwrap().remove("snapshot");
    (host.answers.lock().unwrap()).insert("kernel.project.export", doubled);
    let formless = refused("export refused with unrecognized_answer");
    assert_eq!((export_in(&root, &other), asked().len()), (formless, 0));
    (host.answers.lock().unwrap()).insert("kernel.project.export", over);
    queue(vec![first(1, &archived), conflict.clone(), first(2, &open)]);
    assert_eq!(
        export_in(&root, &other),
        refused("archive the workspace first")
    );
    assert_eq!(asked().len(), 3);
    // Behind a refusal, a memory of two files: its list names the state of the reading that was written.
    let wide = |id: &str| {
        let mut wide = page(&[], &archived, 2);
        wide["rows"] = json!([row(plain(id, &"w".repeat(5 << 20)))]);
        wide
    };
    let two = || {
        let mut ahead = wide("wide1");
        ahead["next"] = json!("wide1");
        [ahead, wide("wide2")]
    };
    let [ahead, behind] = two();
    queue(vec![first(1, &archived), conflict, ahead, behind]);
    let set = scratch.path().join("set");
    assert_eq!(export_in(&root, &set).0, 0);
    let list: Value = serde_json::from_str(&std::fs::read_to_string(&set).unwrap()).unwrap();
    assert_eq!(
        (&list["snapshot"], &list["count"], asked().len()),
        (&json!(format!("{:064x}", 2)), &json!(2), 4)
    );
    // The line of such a set cannot be printed, and another file stands in the list's place by then: nothing is taken
    // back behind a name that stays, so the set's files stand beside it.
    queue(two().into());
    let publication = host_runtime::runtime_dir_path(Some(&root)).unwrap();
    let publication = publication.join(host_runtime::CONNECTION_FILE_NAME);
    let config = portable_gateway::GatewayConfig::new(publication);
    let kept = portable_gateway::WorkspaceExport {
        workspace: SUBJECT.to_owned(),
        directory: None,
        to: scratch.path().join("kept"),
    };
    let said = kept.send(&config, |_| {
        std::fs::remove_file(&kept.to).unwrap();
        std::fs::write(&kept.to, "theirs").unwrap();
        Err(std::io::Error::other("no reader"))
    });
    let remains = "export refused with line_not_printed; a file of this export may remain at the place that --to names or beside it: delete it";
    assert_eq!(said.await, Err(remains.to_owned()));
    let stay = ["file", "kept", "kept.1", "kept.2", "memories"];
    assert_eq!(names(scratch.path())[..5], stay);
    // The line of one file behind the pages cannot be printed either: that file is taken back.
    queue(vec![first(1, &archived), last(1, &archived)]);
    let one = portable_gateway::WorkspaceExport {
        to: scratch.path().join("one"),
        ..kept
    };
    let unprinted = one.send(&config, |_| Err(std::io::Error::other("no reader")));
    let taken_back = "export refused with line_not_printed; nothing was written";
    assert_eq!(unprinted.await, Err(taken_back.to_owned()));
    assert!(!one.to.exists(), "the file stands");
    taken();
    // The host answers the method of today, the first page and the one behind it, each behind the 30 seconds that a
    // request has by default.
    *host.wait.lock().unwrap() = std::time::Duration::from_secs(31);
    queue(vec![first(1, &archived)]);
    *host.answer.lock().unwrap() = Ok(last(1, &archived));
    assert_eq!(export_in(&root, &other).0, 0);
    assert_eq!(asked().len(), 2);
    stop.cancel();
    running.await.unwrap().expect("the host ends");
}

/// One memory of 8,300 revisions and 11,700 memories of one revision each are 20,000 revisions, which the route answers
/// on three pages of one `snapshot`: the memory's rows stand on the first two. That memory has no file of the form, so
/// the export ends with its line and leaves no name. Marked as stale it is left out and stays where it is, and the other
/// memories go as two files: a memory whose correction is the last revision of all stands whole in the first, and the
/// files are handed over. An erase of the long memory overwrites each of its revisions, and the export counts it as
/// erased. A long memory that is retired with no mark on it keeps the export of its workspace refused, takes no mark,
/// and is left out once it is erased.
///
/// Rejects an export that stops at its first page, a file that holds a part of a memory, a line that counts the last
/// file alone, a memory that is cut where a file ends, an erase that leaves a revision of a long memory with its
/// text, a mark that a retired memory takes, and an export that carries or refuses an erased memory.
#[tokio::test]
async fn a_workspace_of_three_pages_is_handed_over_whole() {
    let roots = roots();
    let daemons = [start(&roots.from), opened(start(&roots.to)).await];
    let project = unmapped_root(SUBJECT);
    let long: Vec<String> = (0..8_300).map(|at| format!("long{at:04}")).collect();
    let rest: Vec<String> = (8_300..20_000).map(|at| format!("row{at:05}")).collect();
    let first = vec![insert(&long[0], &long[0])];
    put(&daemons[0], &project, &long[0], first).await;
    // One route takes the chain, a commit for each revision.
    let (client, identity) = (
        daemons[0].client().await,
        route_identity(&project, "cli", "operator"),
    );
    let target = host_runtime::RouteTarget {
        module_id: "context".to_owned(),
        kind: host_runtime::TargetKind::ToolProvider,
    };
    let chain = client
        .open_route(target, identity)
        .await
        .expect("a route opens");
    for (pair, revision) in long.windows(2).zip(2..) {
        let corrected = supersede(&pair[0], &pair[1], revision, &prose(&pair[1], 12));
        let request = commit(&project, &pair[1], vec![corrected]);
        let answer = request_json(&client, chain, request).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
    }
    client.close_route(chain).await.expect("the route closes");
    lay(&daemons[0], &project, &rest).await;

    let (mut pages, mut behind) = (Vec::new(), None::<(String, Value)>);
    loop {
        let after = behind.as_ref().map(|(after, of)| (after.as_str(), of));
        let page = paged(&daemons[0], &project, after).await;
        assert!(behind.is_none_or(|(_, of)| of["snapshot"] == page["snapshot"]));
        pages.push(page["rows"].as_array().unwrap().len());
        let Some(next) = page["next"].as_str() else {
            break;
        };
        behind = Some((next.to_owned(), page.clone()));
    }
    assert_eq!(pages, [BOUND, BOUND, 20_000 - 2 * BOUND]);
    set(&roots.from, "archive", &NAMED);
    let long_memory = "a memory of the workspace is longer than one file carries (8192 revisions or 8 MiB of them)";
    let ended = export_of(&roots.from, &NAMED, &roots.file);
    assert_eq!(ended, refused(long_memory));
    assert_eq!(names(roots.state.path()), ["a", "b"]);
    set(&roots.from, "restore", &NAMED);
    // A mark on the long memory leaves it out, and it stays where it is.
    let stale = vec![mark(&long[8_299], "mark_stale")];
    put(&daemons[0], &project, "stale", stale).await;
    let again = supersede(&rest[0], "again", 2, &prose("again", 12));
    put(&daemons[0], &project, "again", vec![again]).await;
    set(&roots.from, "archive", &NAMED);
    let (status, stdout, stderr) = export_of(&roots.from, &NAMED, &roots.file);
    let told = r#"{"records":11700,"revisions":11701,"retired":0,"kept_for_one_person":0,"left_out":{"hidden":0,"disputed":0,"stale":1,"erased":0,"joined":0,"daemon_written":0},"files":2,"state":"written"}"#;
    assert_eq!((status, stdout), (0, format!("{told}\n")), "{stderr}");
    set(&roots.from, "restore", &NAMED);
    // The corrected memory's two revisions and the 8,190 memories behind its first fill the first file.
    let one = |id: &String| line(id, 1, "", "live", "");
    let mut first = vec![line(&rest[0], 1, "", "corrected", "")];
    first.extend(rest[1..BOUND - 1].iter().map(one));
    first.push(line("again", 2, &rest[0], "live", ""));
    let second: Vec<String> = rest[BOUND - 1..].iter().map(one).collect();
    assert!(
        files_at(&roots.file) == [whole(&first), whole(&second)],
        "the two files differ"
    );
    hand_over(&roots, &daemons[1], [11_700, 11_701]).await;
    // An erase overwrites each of the long memory's revisions, and the export counts it as erased then.
    let with_text = |ids: &str| {
        let erased = r#"{"summary":"[redacted:operator]","rationale":""}"#;
        let texts = format!(
            "SELECT count(*) FROM decisions WHERE object_id GLOB '{ids}*' AND CAST(decision_payload AS TEXT)<>'{erased}'"
        );
        count(&roots.from, &texts)
    };
    assert_eq!(with_text("long"), 8_300);
    assert_eq!(erase_in(&roots.from, &NAMED, &long[0]).0, 0);
    assert_eq!(with_text("long"), 0);
    set(&roots.from, "archive", &NAMED);
    let erased = export_of(&roots.from, &NAMED, &roots.state.path().join("erased"));
    let told = told.replace("\"stale\":1,\"erased\":0", "\"stale\":0,\"erased\":1");
    assert_eq!((erased.0, erased.1), (0, format!("{told}\n")));
    // In a workspace of its own, a memory of 19 wide revisions passes 8 MiB and is retired, with no mark on it: the
    // export is refused, a mark finds no live memory, and the erase alone leaves it out.
    let (heavy, named) = (unmapped_root("heavy"), ["--workspace", "heavy"]);
    let (wide, to) = ("\" ".repeat(150_000), roots.state.path().join("heavy"));
    let ids: Vec<String> = (0..19).map(|at| format!("heavy{at:02}")).collect();
    let first = json!({"op": "insert_decision", "spec": spec(&ids[0], 1, &wide, "")});
    put(&daemons[0], &heavy, &ids[0], vec![first]).await;
    for (pair, revision) in ids.windows(2).zip(2..) {
        let corrected = supersede(&pair[0], &pair[1], revision, &wide);
        put(&daemons[0], &heavy, &pair[1], vec![corrected]).await;
    }
    let retired = vec![retire_decision(&ids[18])];
    put(&daemons[0], &heavy, "retire", retired).await;
    set(&roots.from, "archive", &named);
    assert_eq!(export_of(&roots.from, &named, &to), refused(long_memory));
    set(&roots.from, "restore", &named);
    let stale = commit(&heavy, "stale", vec![mark(&ids[18], "mark_stale")]);
    let unmarked = send_as(&daemons[0], &heavy, None, stale).await;
    assert_eq!(
        unmarked["state"],
        json!({"kind": "invalid", "reason": "not_found"})
    );
    assert_eq!(erase_in(&roots.from, &named, &ids[0]).0, 0);
    assert_eq!(with_text("heavy"), 0);
    set(&roots.from, "archive", &named);
    let (status, stdout, _) = export_of(&roots.from, &named, &to);
    let none = r#"{"records":0,"revisions":0,"retired":0,"kept_for_one_person":0,"left_out":{"hidden":0,"disputed":0,"stale":0,"erased":1,"joined":0,"daemon_written":0},"state":"written"}"#;
    assert_eq!((status, stdout), (0, format!("{none}\n")));
    for daemon in daemons {
        daemon.shutdown();
    }
}

/// A row that an earlier build stored with three texts of 512 KiB that escape six to one is past 8 MiB as JSON. The page
/// ahead of it ends with the row before it, and its own holds it alone and names it, since a row stands behind. That
/// row's text cannot be read, which fails its own page and no page ahead of it.
///
/// Rejects a page of no row, which would name no next one, and a page that reads a further row behind one past the
/// bound.
#[tokio::test]
async fn a_row_past_8_mib_stands_alone_on_its_page() {
    let daemon = KernelDaemon::start_with(StartOptions {
        harness: "cli".to_owned(),
        ..StartOptions::default()
    })
    .await;
    let project = daemon.project().to_owned();
    for id in ["ahead", "heavy", "last"] {
        write(&daemon, id, vec![insert(id, id)]).await;
    }
    let text = "\u{1}".repeat(512 << 10);
    let payload = json!({"summary": text, "rationale": text}).to_string();
    let heavier =
        "UPDATE decisions SET decision_kind=?1,decision_payload=?2 WHERE object_id='heavy'";
    let raw = rusqlite::Connection::open(daemon.data_home().join(KERNEL_STORE)).unwrap();
    let written = raw.execute(heavier, rusqlite::params![text, payload.as_bytes()]);
    assert_eq!(written, Ok(1));
    let torn = "UPDATE decisions SET decision_payload=x'7b' WHERE object_id='last'";
    assert_eq!(raw.execute(torn, []), Ok(1));
    let page = |behind: Option<(&str, &Value)>| daemon.call(ask(SESSION, &project, behind));
    let first = page(None).await;
    assert_eq!(
        (ids_of(&first), &first["next"]),
        (vec!["ahead"], &json!("ahead"))
    );
    let second = page(Some(("ahead", &first))).await;
    assert_eq!(
        (ids_of(&second), &second["next"]),
        (vec!["heavy"], &json!("heavy"))
    );
    assert!(second["rows"].to_string().len() > 8 << 20);
    let third = page(Some(("heavy", &first))).await;
    let damaged = json!({"kind": "unavailable", "reason": "store_unsupported"});
    assert_eq!(third, json!({"state": damaged}));
}

/// Two stores hold one project's memories alike, written and retired in one order, and in the second another project's
/// commits stand between them. Both answer the same page under the same `snapshot`.
///
/// Rejects a state that holds a number of the store's commits, by which a caller would learn of another project's.
#[tokio::test]
async fn a_snapshot_holds_no_number_of_the_stores_commits() {
    let mut pages = Vec::new();
    for is_shared in [false, true] {
        let daemon = KernelDaemon::start_with(StartOptions {
            harness: "cli".to_owned(),
            ..StartOptions::default()
        })
        .await;
        let elsewhere = tempfile::tempdir().unwrap();
        let route = daemon.bind_root(9, elsewhere.path()).await;
        let own = [
            ("one", insert("one", "one")),
            ("two", insert("two", "two")),
            ("retire", retire_decision("one")),
        ];
        for (key, operation) in own {
            let theirs = vec![insert(&format!("their-{key}"), "theirs")];
            let theirs = commit_request(elsewhere.path(), key, key, theirs);
            if is_shared {
                assert_eq!(
                    state_kind(&daemon.call_on(route, theirs).await),
                    "available"
                );
            }
            write(&daemon, key, vec![operation]).await;
        }
        pages.push(daemon.call(ask(SESSION, daemon.project(), None)).await);
    }
    assert_eq!(ids_of(&pages[0]), ["one", "two"]);
    assert_eq!(pages[0], pages[1]);
}
