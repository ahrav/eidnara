//! A move of one workspace's memory by `workspace export` and `workspace import`, at the edges at which it has to stop
//! ahead of its first write, and what it says of a line that the receiving store keeps in another way than the file.

use std::path::Path;

use daemon::kernel_route_fixtures::{route_request, sha256_hex};
use host_runtime::wire_digest;
use portable_gateway::unmapped_root;
use rusqlite::Connection;
use serde_json::{Value, json};

use super::command::Scripted;
use super::delete::put;
use super::export::*;
use super::files::{send_as, start};
use super::import::{
    NAMED, because, done, done_less, held, import_in, import_of, opened, roots, whole, whole_of,
};
use super::scene::*;
use super::show::{put_for, stored};
use super::support::gateway_process::private_dir;

/// Runs each statement of `sql`, a damage that no write of a daemon's does, on the Kernel store under `root`.
pub fn damage(root: &Path, sql: &str) {
    let raw = Connection::open(root.join(KERNEL_STORE)).unwrap();
    raw.pragma_update(None, "foreign_keys", false).unwrap();
    for sql in sql.split(';') {
        assert!(raw.execute(sql, []).unwrap() > 0, "{sql}");
    }
}

/// `line` with `text` in the place of its member `member`'s.
pub fn with(line: &str, member: &str, text: &str) -> String {
    let row: Value = serde_json::from_str(line).unwrap();
    let old = format!("\"{member}\":{}", row[member]);
    line.replacen(&old, &format!("\"{member}\":{}", json!(text)), 1)
}

/// The list of a set of files, as an export writes it, over the SHA-256 of each of `files`, which it puts beside it.
fn listed(to: &Path, files: &[String]) {
    let digests = (1..).zip(files).map(|(nth, file)| {
        std::fs::write(format!("{}.{nth}", to.display()), file).unwrap();
        sha256_hex(file.as_bytes())
    });
    let digests: Vec<_> = digests.collect();
    let list = format!(
        "{{\"form\":\"eidnara-workspace-memory-files\",\"version\":1,\"snapshot\":\"s\",\"count\":{},\"files\":{}}}\n",
        files.len(),
        json!(digests)
    );
    std::fs::write(to, list).unwrap();
}

/// A record says three times who reads it: by the id of its scope, by that scope's terms and by the name that it stores.
/// Where one of the three says another than the rest, in each way that a damage can have it, each method of the daemon
/// answers the one word and no row, and the export makes no file. So it is where the scope lost the term of its project,
/// by which alone its rows are found, or is gone itself, and where her record has another author than her or none, which no import takes. Each
/// time it is healed the same export carries her record for her alone.
///
/// Rejects an export that reads the terms alone, in whose file her record stands as everyone's, one that compares any two
/// of the three, one that writes a file without her record and says nothing, and one whose file no import can carry.
#[tokio::test]
async fn a_record_whose_own_metadata_disagree_on_its_reader_is_not_exported() {
    let state = private_dir();
    let root = root_of(&state);
    let daemon = start(&root);
    let project = unmapped_root(SUBJECT);
    put(&daemon, &project, "note", vec![insert("note", "note")]).await;
    put_for(&daemon, &project, "alice", &["hers".to_owned()]).await;
    set(&root, "archive", &NAMED);
    let shared = term_of(&project);
    let hers = format!("{shared}:{ALICE}");
    std::fs::create_dir(root.join("out")).unwrap();
    let to = root.join("out/memories");
    let scope =
        |of: &str, id: &str| format!("UPDATE decisions SET scope_id='{of}' WHERE object_id='{id}'");
    let name = |old: &str, new: &str| {
        format!(
            "UPDATE decisions SET decision_payload=CAST(replace(CAST(decision_payload AS TEXT),'{old}','{new}') AS BLOB) WHERE object_id='hers' AND instr(decision_payload,CAST('{old}' AS BLOB))>0"
        )
    };
    let term = |old: &str, new: &str| {
        format!("UPDATE scope_term SET exact_value='{new}' WHERE exact_value='{old}'")
    };
    let gone = format!("DELETE FROM scope_term WHERE exact_value='{ALICE}'");
    let back = format!(
        "INSERT INTO scope_term(scope_id,ordinal,dimension,operator,exact_value) VALUES('{hers}',1,'entity','exact','{ALICE}')"
    );
    let [named, other, unnamed] = [
        "applies_to\":\"alice",
        "applies_to\":\"bob",
        "applied\":\"alice",
    ];
    let [author, bobs, nobodys] = ["author\":\"alice", "author\":\"bob", "authored\":\"alice"];
    let (digest, zeros) = (shared.replacen("project:", "", 1), "0".repeat(64));
    let moved = |of: &str, old: &str, new: &str| {
        format!(
            "UPDATE scope_term SET exact_value='{new}' WHERE scope_id='{of}' AND exact_value='{old}'"
        )
    };
    let projects = "dimension='project' AND scope_id";
    let lost = format!("DELETE FROM scope_term WHERE {projects}='{hers}'");
    let found = format!(
        "INSERT INTO scope_term(scope_id,ordinal,dimension,operator,exact_value) VALUES('{hers}',0,'project','exact','{digest}')"
    );
    let renamed = |old: &str, new: &str| {
        format!(
            "UPDATE scope_term SET scope_id='{new}' WHERE scope_id='{old}';UPDATE scopes SET scope_id='{new}' WHERE scope_id='{old}'"
        )
    };
    let unsupported = refused("export refused with store_unsupported");
    let formless = refused("the store gives a memory in a form that no import takes");
    for (damaged, healed) in [
        (lost, found),
        (renamed(&hers, "gone"), renamed("gone", &hers)),
        (moved(&hers, &digest, &zeros), moved(&hers, &zeros, &digest)),
        (
            moved(&shared, &digest, &zeros),
            moved(&shared, &zeros, &digest),
        ),
        (name(author, bobs), name(bobs, author)),
        (name(author, nobodys), name(nobodys, author)),
        (
            format!("{gone};{}", name(named, unnamed)),
            format!("{back};{}", name(unnamed, named)),
        ),
        (gone, back),
        (scope(&shared, "hers"), scope(&hers, "hers")),
        (scope(&hers, "note"), scope(&shared, "note")),
        (term(ALICE, BOB), term(BOB, ALICE)),
        (name(named, other), name(other, named)),
        (name(named, unnamed), name(unnamed, named)),
    ] {
        damage(&root, &damaged);
        let ended = export_in(&root, &to);
        let is_gates = damaged.contains("author");
        let word = if is_gates { &formless } else { &unsupported };
        assert_eq!(&ended, word, "{damaged}");
        assert!(names(&root.join("out")).is_empty(), "{damaged}");
        for method in ["kernel.project.export", "kernel.project.export_page"] {
            let mut ask = route_request(method, "operator", &project);
            if method.ends_with("page") {
                (ask["after"], ask["snapshot"]) = (json!(""), json!(""));
            }
            let answer = send_as(&daemon, &project, None, ask).await;
            let none = json!({"state": {"kind": "unavailable", "reason": "store_unsupported"}});
            if is_gates {
                // The daemon tells what stands; that no import takes it is the export's to say.
                let owners = [0, 1].map(|at| &answer["rows"][at]["own"]);
                assert_eq!(json!(owners), json!([null, ALICE]), "{damaged}: {answer}");
            } else {
                assert_eq!(answer, none, "{damaged}: {method}");
            }
        }
        damage(&root, &healed);
        assert_eq!(export_in(&root, &to).0, 0, "{healed}");
        let rows = revisions(&std::fs::read_to_string(&to).unwrap());
        let owners = [0, 1].map(|at| (&rows[at]["object_id"], &rows[at]["own"]));
        assert_eq!(json!(owners), json!([["note", null], ["hers", ALICE]]));
        std::fs::remove_file(&to).unwrap();
    }
    daemon.shutdown();
}

/// A store, or a host in the daemon's place, that answers what the import refuses gives no file: a category of no word, a
/// corrected revision that no later one replaces, also where the memory is past what one file holds, more revisions or more
/// bytes in one answer than a file holds, a state whose name no list takes, and a second id that stands in two files of one set. With an id of its own the same set is
/// written.
///
/// Rejects an export that ends as `written` with a file that this build's own import takes for one of another form or for
/// none that is whole, and one that holds each file of a set to the form and not all of them together.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_export_writes_no_file_that_its_own_import_refuses() {
    let roots = roots();
    let daemon = start(&roots.from);
    let project = unmapped_root(SUBJECT);
    let notes = ["one", "two"].map(|id| insert(id, id)).to_vec();
    put(&daemon, &project, "notes", notes).await;
    set(&roots.from, "archive", &NAMED);
    let blank = "UPDATE decisions SET decision_kind=' ' WHERE object_id='two'";
    damage(&roots.from, blank);
    let broken = refused("the store gives a memory in a form that no import takes");
    let stood = names(roots.state.path());
    assert_eq!(export_in(&roots.from, &roots.file), broken);
    daemon.shutdown();

    let none = json!({"hidden": 0, "disputed": 0, "stale": 0, "erased": 0, "joined": 0, "daemon_written": 0});
    let row: Value = serde_json::from_str(&line("one", 1, "", "corrected", "")).unwrap();
    let archive = json!({"state": "archived", "operator_id": OPERATOR, "at_ms": 1});
    let available = json!({"kind": "available"});
    let over = json!({"state": available, "over": "rows", "archive": archive});
    let host = Scripted::answering(
        json!({"state": available, "rows": [row], "left_out": none, "archive": archive, "snapshot": "a".repeat(64)}),
    );
    let own = Some(wire_digest().to_owned());
    let (stop, running) = host.serve(&roots.to, own).await;
    assert_eq!(export_in(&roots.to, &roots.file), broken);
    let whole = ("kernel.project.export", over);
    host.answers.lock().unwrap().extend([whole]);
    assert_eq!(export_in(&roots.to, &roots.file), broken);

    let last = "n8192";
    let rows = |second_id: &str| -> Vec<Value> {
        let lines = (0..=8192).map(|nth| line(&format!("n{nth}"), 1, "", "live", ""));
        let mut rows: Vec<Value> = lines
            .map(|line| serde_json::from_str(&line).unwrap())
            .collect();
        rows[8192]["decision_id"] = json!(second_id);
        rows
    };
    let page = |rows: &[Value]| json!({"state": available, "rows": rows, "left_out": none, "archive": archive, "snapshot": "a".repeat(64)});
    let answer = |method: &'static str, answer: Value| {
        host.answers.lock().unwrap().insert(method, answer);
    };
    let wide = (0..17).map(|nth| {
        let row = line(&format!("w{nth}"), 1, "", "live", "");
        serde_json::from_str(&with(&row, "summary", &"s".repeat(512 << 10))).unwrap()
    });
    let unread = refused("export refused with unrecognized_answer");
    for rows in [rows("dec-own"), wide.collect()] {
        answer("kernel.project.export", page(&rows));
        assert_eq!(export_in(&roots.to, &roots.file), unread);
    }
    answer(
        "kernel.project.export",
        json!({"state": available, "over": "rows", "archive": archive}),
    );
    let set = |second_id: &str, snapshot: &str| {
        let rows = rows(second_id);
        let mut pages = [page(&rows[..8192]), page(&rows[8192..])];
        pages[0]["next"] = rows[8191]["object_id"].clone();
        for page in &mut pages {
            page["snapshot"] = json!(snapshot);
        }
        *host.queue.lock().unwrap() = pages.into();
        export_in(&roots.to, &roots.file)
    };
    let (state, last) = ("a".repeat(64), format!("dec-{last}"));
    assert_eq!(set("dec-n0", &state), broken);
    assert_eq!(set(&last, &"a".repeat(65)), unread);
    assert_eq!(names(roots.state.path()), stood);
    assert_eq!(set(&last, &state).0, 0);
    let file = |nth: &str| {
        let place = format!("{}{nth}", roots.file.display());
        std::fs::read_to_string(place).unwrap()
    };
    assert_eq!([".1", ".2"].map(|nth| file(nth).lines().count()), [8194, 3]);
    assert!(file("").contains("\"count\":2"));
    stop.cancel();
    running.await.unwrap().expect("the host ends");
}

/// A correction that the file gives a lower class than the revision ahead of it stands at the higher one, and the
/// operator's line counts it, at the first run and at the next. Where the workspace holds the two at the lower class
/// already, nothing is counted.
///
/// Rejects an import that prints `done` and no word of the line that is more restricted here than in the file, and one that
/// counts by the class that it would have stored a line at which stands.
#[tokio::test]
async fn an_import_counts_each_line_that_stands_at_a_stricter_class() {
    let roots = roots();
    let daemon = opened(start(&roots.to)).await;
    let old = line("old", 1, "", "corrected", "");
    let lines = [
        with(&old, "sensitivity", "sensitive"),
        line("beside", 1, "", "live", ""),
        line("new", 2, "old", "live", ""),
    ];
    let other = ["--workspace", "workspace-b"];
    let project = unmapped_root(other[1]);
    std::fs::write(&roots.file, whole(&lines)).unwrap();
    for _ in 0..2 {
        let ended = import_in(&roots.to, &roots.file, &[]);
        assert_eq!(ended, done_less([2, 3, 0], 0, 0, 1));
    }
    let ids = ["first", "second"];
    put(&daemon, &project, "first", vec![insert(ids[0], ids[0])]).await;
    let second = supersede(ids[0], ids[1], 2, &prose(ids[1], 12));
    put(&daemon, &project, "second", vec![second]).await;
    let first = line(ids[0], 1, "", "corrected", "");
    let lines = [
        with(&first, "sensitivity", "sensitive"),
        line(ids[1], 2, ids[0], "live", ""),
    ];
    std::fs::write(&roots.file, whole_of(other[1], &lines)).unwrap();
    let ended = import_of(&roots.to, &other, &roots.file, &[]);
    assert_eq!(ended, done([1, 2, 0], 0));
    daemon.shutdown();
}

/// Of a correction with the longest summary, each length of its rationale is stored whole or refused ahead of the line in
/// front of it, and the longest that is stored makes a request of 1 MiB, the most that the daemon takes.
///
/// Rejects a check of each text alone, behind which the line in front is stored and the same file stops at the correction
/// on every run, and a bound that refuses a line that the daemon takes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_line_past_one_commits_bytes_is_refused_ahead_of_the_first() {
    let roots = roots();
    let daemon = opened(start(&roots.to)).await;
    let text = "s".repeat(512 << 10);
    let lines = |tag: usize| {
        let [ahead, old, new] = ["ahead", "old", "new"].map(|id| format!("{id}{tag}"));
        let long = with(&line(&new, 2, &old, "live", ""), "summary", &text);
        [
            line(&ahead, 1, "", "live", ""),
            line(&old, 1, "", "corrected", ""),
            with(&long, "rationale", &"r".repeat(tag)),
        ]
    };
    let is_stored = |bytes: usize| {
        // Each length goes to a workspace of its own, since one holds no more than a page.
        let id = format!("workspace-{bytes}");
        std::fs::write(&roots.file, whole_of(&id, &lines(bytes))).unwrap();
        let named = ["--workspace", &id];
        let (status, _, stderr) = import_of(&roots.to, &named, &roots.file, &[]);
        let stand = format!("SELECT count(*) FROM decisions WHERE object_id GLOB '*[dw]{bytes}'");
        let stand = count(&roots.to, &stand);
        let is_whole = (status, stand) == (0, 3);
        let is_refused = stand == 0 && stderr.contains("refused: line 4 is longer than one commit");
        assert!(is_whole || is_refused, "{bytes}: {stand} stored, {stderr}");
        is_whole
    };
    let (mut fits, mut over) = (500_000, 524_288);
    assert!(is_stored(fits) && !is_stored(over));
    while over - fits > 1 {
        let bytes = (fits + over) / 2;
        *(if is_stored(bytes) {
            &mut fits
        } else {
            &mut over
        }) = bytes;
    }
    daemon.shutdown();

    // A host in the daemon's place shows the correction's request.
    let [_, old, new] = lines(fits);
    let stands = old.replacen("\"corrected\"", "\"live\"", 1);
    let none = json!({"hidden": 0, "disputed": 0, "stale": 0, "erased": 0, "joined": 0, "daemon_written": 0});
    let host = Scripted::answering(json!({
        "state": {"kind": "available"}, "rows": [serde_json::from_str::<Value>(&stands).unwrap()],
        "left_out": none, "archive": {"state": "open"}, "snapshot": "s",
    }));
    let (stop, running) = host
        .serve(&roots.from, Some(wire_digest().to_owned()))
        .await;
    std::fs::write(&roots.file, whole(&[old, new])).unwrap();
    import_in(&roots.from, &roots.file, &[]);
    let sent = host.requests.lock().unwrap().pop().expect("a request");
    assert_eq!(sent["method"], "kernel.commit");
    assert_eq!(sent.to_string().len(), 1 << 20);
    stop.cancel();
    running.await.unwrap().expect("the host ends");
}

/// Another memory that the workspace shows has the second id of a line of the file. The import is refused with no row
/// changed, where the line is a memory's first and where it corrects one. In a set the number of the line counts the
/// revisions of each file on behind those of the ones ahead. A set of two files of which each holds the id once is none.
/// Where a mark hides that memory no read tells of it, so the import stops at the line with the one ahead stored, and a
/// second run says the same and changes no row.
///
/// Rejects an import that compares the first ids alone: it stores the line ahead and stops at the next, on every run; and
/// one that tells the operator of a memory that the workspace hides.
#[tokio::test]
async fn a_second_id_that_another_memory_shows_is_refused_ahead_of_the_first_write() {
    let roots = roots();
    let daemon = opened(start(&roots.to)).await;
    let mut other = insert("other", "other");
    other["spec"]["decision_id"] = json!("dec-clash");
    put(&daemon, &unmapped_root(SUBJECT), "other", vec![other]).await;
    let before = stored(&roots.to);
    let ahead = line("ahead", 1, "", "live", "");
    let first = [ahead.clone(), line("clash", 1, "", "live", "")];
    let corrects = [
        line("ahead", 1, "", "corrected", ""),
        line("clash", 2, "ahead", "live", ""),
    ];
    for lines in [first, corrects] {
        std::fs::write(&roots.file, whole(&lines)).unwrap();
        let ended = import_in(&roots.to, &roots.file, &[]);
        let taken = "line 3 has the second id of another memory that the workspace holds";
        assert_eq!((ended, stored(&roots.to)), (because(taken), before.clone()));
    }
    let [fits, clash] = ["fits", "clash"].map(|id| line(id, 1, "", "live", ""));
    let twin = with(&line("twin", 1, "", "live", ""), "decision_id", "dec-ahead");
    let number = "line 4 has the second id of another memory that the workspace holds";
    for (second, said) in [
        (whole(&[fits, clash.clone()]), number),
        (whole(&[twin]), "the file is of another form"),
    ] {
        listed(&roots.file, &[whole(std::slice::from_ref(&ahead)), second]);
        let ended = import_in(&roots.to, &roots.file, &[]);
        assert_eq!((ended, stored(&roots.to)), (because(said), before.clone()));
    }

    let stale = vec![mark("other", "mark_stale")];
    put(&daemon, &unmapped_root(SUBJECT), "stale", stale).await;
    let hidden = payload(&roots.to, "other");
    std::fs::write(&roots.file, whole(&[ahead, clash])).unwrap();
    assert_eq!(import_in(&roots.to, &roots.file, &[]), held(3, 1));
    let behind = stored(&roots.to);
    assert_eq!(import_in(&roots.to, &roots.file, &[]), held(3, 1));
    assert_eq!(stored(&roots.to), behind);
    let of = |id: &str| format!("SELECT count(*) FROM decisions WHERE object_id='{id}'");
    let stand = ["ahead", "clash", "other"].map(|id| count(&roots.to, &of(id)));
    assert_eq!((stand, payload(&roots.to, "other")), ([1, 0, 1], hidden));
    daemon.shutdown();
}

/// The file holds a text in which the receiving build's scan finds a secret, so the store masks it at the import. The same
/// import sent again knows its own line and changes no row, also for a person's memory. Where the file says something else
/// beside the mark, another revision, or words in the mark's place in which the scan finds nothing, the line is another
/// text, and the import is refused ahead of the new line in front of it, though a receipt for the line stands. So it is where
/// the file is the same and the workspace's text has changed.
///
/// Rejects an import that takes its own masked line for another text, and one that takes another text for its own, as by a
/// receipt or by the mark alone.
#[tokio::test]
async fn an_import_sent_again_knows_a_line_that_the_store_masked() {
    let roots = roots();
    let daemon = opened(start(&roots.to)).await;
    let secret = ["Zx9", "!kq7"].concat();
    let unmasked = |id: &str, person: &str| {
        let text = format!("with GPG_PASSPHRASE={secret} set");
        with(&line(id, 1, "", "live", person), "summary", &text)
    };
    let lines = [
        line("ahead", 1, "", "live", ""),
        unmasked("masked", ""),
        unmasked("hers", ALICE),
    ];
    std::fs::write(&roots.file, whole(&lines)).unwrap();
    let import = || import_in(&roots.to, &roots.file, &["alice=ada"]);
    assert_eq!(import(), done([3, 3, 1], 0));
    let text = payload(&roots.to, "masked")["summary"].clone();
    assert_eq!(text, "with GPG_PASSPHRASE=<REDACTED:password> set");
    let behind = stored(&roots.to);
    assert_eq!(import(), done([3, 3, 1], 0));
    assert_eq!(stored(&roots.to), behind);
    let another = because("the workspace holds a memory of the file with another text");
    let masked = &lines[1];
    let holds = |text: &str| with(masked, "summary", text);
    for unlike in [
        masked.replacen("\"revision\":1", "\"revision\":2", 1),
        with(masked, "category", "FACT"),
        holds(&format!("with GPG_PASSPHRASE={secret} unset")),
        holds(&format!("and with GPG_PASSPHRASE={secret} set")),
        holds("with GPG_PASSPHRASE= set"),
        with(&line("ahead", 1, "", "live", ""), "summary", "another text"),
    ] {
        let new = line("new", 1, "", "live", "");
        assert!(!lines.contains(&unlike), "{unlike}");
        std::fs::write(&roots.file, whole(&[new, unlike.clone()])).unwrap();
        assert_eq!(import(), another, "{unlike}");
        assert_eq!(stored(&roots.to), behind, "{unlike}");
    }
    damage(
        &roots.to,
        "UPDATE decisions SET decision_payload=CAST(replace(CAST(decision_payload AS TEXT),'with GPG','less GPG') AS BLOB) WHERE object_id='masked' AND instr(decision_payload,CAST('with GPG' AS BLOB))>0",
    );
    let behind = stored(&roots.to);
    let new = line("new", 1, "", "live", "");
    std::fs::write(&roots.file, whole(&[&[new], &lines[..]].concat())).unwrap();
    assert_eq!((import(), stored(&roots.to)), (another, behind));
    daemon.shutdown();
}
