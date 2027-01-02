//! The keys of one memory in the workspaces that an exported file took it to: which of them reads where, which memory a
//! workspace takes beside one that it holds, and what a host is told of a key that was erased in another workspace. The
//! keys have the form of Eidnara's own writers, `mem_` and 32 digits, but where a test says so.

use portable_gateway::unmapped_root;
use serde_json::{Value, json};

use super::delete::put;
use super::export::*;
use super::files::{commit, send, start};
use super::import::{
    INTO, NAMED, RECEIVER, ask_as, because, done, exported, held, import_in, import_of, new_id,
    opened, read_as, roots, whole,
};
use super::moved::{damage, with};
use super::scene::*;
use super::show::stored;
use super::support::gateway_process::{find, read};
use super::workspaces::{missing, parsed};

/// A key of Eidnara's own form whose first 24 digits are `digit`'s and whose last 8 are `end`.
fn key(digit: char, end: &str) -> String {
    format!("mem_{}{end}", digit.to_string().repeat(24))
}

/// A memory goes from its workspace to one in another data root, and from there to a third workspace, which stands beside
/// the first. Its key keeps its form and its first 24 digits, and the three differ. In each of the three the key that it
/// has there reads it. By the first key and by the other copy's a Read in a copy's workspace is answered `changed`, with
/// the key that the memory has there and its revision, also where the revision asked for is the same one; so are a `correct`
/// and a `retire`, which write nothing, and the key that they name then takes the correction. The copies' keys are missing
/// in the first workspace, which holds another memory too, and an unwritten one is in each.
///
/// Rejects a copy whose key takes another form, one whose key is made of the key that the file gives it, so that the
/// third workspace knows the first key no longer, a Read that answers a key of 24 like digits with what it finds first, and
/// one that answers a pair of another workspace with content: each of the two can then have a text of its own at it.
#[tokio::test]
async fn a_key_from_ahead_of_a_move_reads_the_memory_where_it_went() {
    let roots = roots();
    let daemons = [start(&roots.from), opened(start(&roots.to)).await];
    let (first, beside) = (key('a', "01234567"), key('b', "01234567"));
    let again = supersede(&first, "again", 3, &prose("again", 12));
    let subject = unmapped_root(SUBJECT);
    put(
        &daemons[0],
        &subject,
        "first",
        [&first, &beside].map(|id| insert(id, id)).to_vec(),
    )
    .await;
    put(&daemons[0], &subject, "again", vec![again]).await;
    exported(&roots.from, &NAMED, &roots.file);
    assert_eq!(
        import_of(&roots.to, &INTO, &roots.file, &[]),
        done([2, 3, 0], 0)
    );
    let onward = roots.state.path().join("onward");
    exported(&roots.to, &INTO, &onward);
    let third = ["--workspace", "workspace-c"];
    assert_eq!(
        import_of(&roots.from, &third, &onward, &[]),
        done([2, 3, 0], 0)
    );

    let here = |workspace: &str| new_id(&term_of(&unmapped_root(workspace)), &first);
    let (second_key, third_key) = (here(RECEIVER), here(third[1]));
    for copy in [&second_key, &third_key] {
        assert_eq!((copy.len(), &copy[..28]), (36, &first[..28]));
        assert!(
            copy[28..].bytes().all(|digit| digit.is_ascii_hexdigit()),
            "{copy}"
        );
        assert_ne!(copy, &first);
    }
    assert_ne!(second_key, third_key);
    let unwritten = key('c', "01234567");
    let keys = [&first, &second_key, &third_key, &unwritten].map(|key| (key.clone(), 3));
    let look = |root, workspace: &str, own: &str| {
        let answers = parsed(&read_as(
            root,
            &json!({"workspace": workspace}),
            "ada",
            &keys,
        ));
        let words = answers.iter().map(|answer| {
            let word = answer["outcome"].as_str().unwrap().to_owned();
            match word.as_str() {
                "content" => assert_eq!(answer["content"]["summary"], prose("again", 12)),
                "changed" => {
                    assert_eq!(json!([answer["key"], answer["revision"]]), json!([own, 3]))
                }
                _ => assert!(missing(answer), "{answer}"),
            }
            word
        });
        words.collect::<Vec<_>>()
    };
    let (content, changed, none) = ("content", "changed", "missing");
    let at_home = look(&roots.from, SUBJECT, &first);
    assert_eq!(at_home, [content, none, none, none]);
    let second = look(&roots.to, RECEIVER, &second_key);
    assert_eq!(second, [changed, content, changed, none]);
    let at_third = look(&roots.from, third[1], &third_key);
    assert_eq!(at_third, [changed, changed, content, none]);

    let members = json!({"workspace": RECEIVER, "operations": ["read", "write"]});
    let answers = ask_as(&roots.to, &members, "ada", |handle| {
        let write = |id: &str, form: &str, key: &str| {
            let content =
                json!({"category": "FACT", "summary": "as the host has it", "rationale": ""});
            let mut pair = json!({"key": key, "revision": 3});
            if form == "correct" {
                pair["content"] = content;
            }
            json!({"write": {"request_id": id, "handle": handle, "source": "memory", "write_id": id,
                "deadline_ms": 5000, form: pair}})
        };
        vec![
            read("r-1", handle, &first, 1),
            write("w-1", "correct", &first),
            write("w-2", "retire", &first),
            write("w-3", "correct", &second_key),
            read("r-2", handle, &second_key, 4),
        ]
    });
    let answers = parsed(&answers);
    for (answer, id) in answers.iter().zip(["r-1", "w-1", "w-2"]) {
        let led = json!({"request_id": id, "outcome": "changed", "key": second_key, "revision": 3});
        assert_eq!(answer, &led);
    }
    let written =
        json!({"request_id": "w-3", "outcome": "written", "key": second_key, "revision": 4});
    assert_eq!(answers[3], written);
    let now = &answers[4]["content"]["summary"];
    assert_eq!(now, "as the host has it", "{answers:?}");
    drop(daemons.map(super::support::direct_host::FixtureProcess::shutdown));
}

/// The workspace holds a memory whose key has the first 24 digits of one of the file's and another text. The import is
/// refused ahead of the line in front of it. Where a mark of the reader hides the one that stands, the import stops at the
/// line. Neither changes a row, and so no key there is one of two memories.
///
/// Rejects an import that stores a copy beside what it holds under another of the memory's keys, which would bring back
/// what a reader marked as stale.
#[tokio::test]
async fn a_workspace_takes_no_second_memory_of_the_same_digits() {
    let roots = roots();
    let daemon = opened(start(&roots.to)).await;
    let (own, theirs) = (key('a', "01234567"), key('a', "89abcdef"));
    let receiver = unmapped_root(RECEIVER);
    put(&daemon, &receiver, "own", vec![insert(&own, "own")]).await;
    let mut before = stored(&roots.to);
    let import = |lines: &[String]| {
        std::fs::write(&roots.file, whole(lines)).unwrap();
        import_of(&roots.to, &INTO, &roots.file, &[])
    };
    let lines = [
        line("ahead", 1, "", "live", ""),
        line(&theirs, 1, "", "live", ""),
    ];
    let another = because("the workspace holds a memory of the file with another text");
    assert_eq!((import(&lines), stored(&roots.to)), (another, before));
    put(&daemon, &receiver, "stale", vec![mark(&own, "mark_stale")]).await;
    before = stored(&roots.to);
    assert_eq!(
        (import(&lines[1..]), stored(&roots.to)),
        (held(2, 0), before)
    );
    daemon.shutdown();
}

/// A memory is erased in one workspace, and a host of another one of the same data root holds its key and the key of a
/// copy of it. Each answer to that host, to a Find, a Read and a `write`, is byte for byte what it was ahead of the erase,
/// and what a key that nobody wrote is answered. An import of the memory into that workspace is refused to the operator.
///
/// The erase of a copy takes no key from a workspace that writes a memory of its own under it: that is no import.
///
/// Rejects a daemon that answers a host's write by what was erased elsewhere, and one that refuses each row whose memory
/// has an erased copy, by which one workspace could tell what another erased.
#[tokio::test]
async fn no_host_is_told_what_another_workspace_erased() {
    let roots = roots();
    let daemons = [start(&roots.from), opened(start(&roots.to)).await];
    let (subject, receiver) = (unmapped_root(SUBJECT), unmapped_root(RECEIVER));
    let first = key('a', "01234567");
    put(
        &daemons[0],
        &subject,
        "first",
        vec![insert(&first, "first")],
    )
    .await;
    put(
        &daemons[0],
        &receiver,
        "theirs",
        vec![insert("theirs", "theirs")],
    )
    .await;
    exported(&roots.from, &NAMED, &roots.file);
    let here = term_of(&receiver);
    let look = |key: &str| -> Vec<String> {
        let keys = [key.to_owned(), new_id(&here, key)];
        let members = json!({"workspace": RECEIVER, "operations": ["find", "read", "write"]});
        ask_as(&roots.from, &members, "ada", |handle| {
            let change = |form: Value| {
                let mut write = json!({"request_id": "w-1", "handle": handle, "source": "memory", "write_id": "w", "deadline_ms": 5000});
                write
                    .as_object_mut()
                    .unwrap()
                    .extend(form.as_object().unwrap().clone());
                json!({"write": write})
            };
            let content = json!({"category": "FACT", "summary": "mine", "rationale": ""});
            let asks = keys.iter().flat_map(|key| {
                let correct = json!({"correct": {"key": key, "revision": 1, "content": content}});
                let retire = json!({"retire": {"key": key, "revision": 1}});
                [read("r-1", handle, key, 1), change(correct), change(retire)]
            });
            [find("f-1", handle, "first0003")]
                .into_iter()
                .chain(asks)
                .collect()
        })
    };
    let ahead = look(&first);
    assert!(parsed(&ahead[1..]).iter().all(missing), "{ahead:?}");
    let one = [&NAMED[..], &["--key", &first]].concat();
    set(&roots.from, "erase-record", &one);
    assert_eq!(look(&first), ahead);
    assert_eq!(look(&key('c', "01234567")), ahead);
    let before = stored(&roots.from);
    let import = import_of(&roots.from, &INTO, &roots.file, &[]);
    assert_eq!((import, stored(&roots.from)), (held(2, 0), before));

    assert_eq!(
        import_of(&roots.to, &INTO, &roots.file, &[]),
        done([1, 1, 0], 0)
    );
    let copy = new_id(&here, &first);
    set(
        &roots.to,
        "erase-record",
        &[&INTO[..], &["--key", &copy]].concat(),
    );
    assert_eq!(import_in(&roots.to, &roots.file, &[]), held(2, 0));
    put(
        &daemons[1],
        &subject,
        "first",
        vec![insert(&first, "first")],
    )
    .await;
    drop(daemons.map(super::support::direct_host::FixtureProcess::shutdown));
}

/// The keys of an import's memories are told apart by what opens the keys of one memory. A key that only begins like the
/// file's is another memory's: where the workspace holds such a one, where another workspace erased one, and where one stands
/// ahead of it in the same file, the file is stored whole. Two memories of one file whose keys open alike are of no file
/// that an export writes, and where a caller of the daemon gave a workspace two such, the import of either is refused with
/// nothing written. So is the import of a memory whose second id opens as the one of another memory that stands there,
/// under each workspace. A row that is to take the place of another is none that an import carries.
///
/// Rejects a check that goes by the beginning of a key, an import that gives two memories one key and counts both, one that
/// takes the first of two memories for the file's, one that stores a second id behind which no export of the workspace is
/// written, and a daemon that folds a memory into one that stands by the word of a file.
#[tokio::test]
async fn an_import_knows_a_memory_by_what_opens_its_key_and_by_no_less() {
    let roots = roots();
    let daemon = opened(start(&roots.to)).await;
    let (subject, receiver) = (unmapped_root(SUBJECT), unmapped_root(RECEIVER));
    let draft = |id: &str| vec![insert(id, "draft")];
    put(&daemon, &subject, "draft", draft("note~draft")).await;
    put(&daemon, &receiver, "erased", draft("note~erased")).await;
    let erased = [&INTO[..], &["--key", "note~erased"]].concat();
    set(&roots.to, "erase-record", &erased);
    let import = |lines: &[String]| {
        std::fs::write(&roots.file, whole(lines)).unwrap();
        import_in(&roots.to, &roots.file, &[])
    };
    let notes = ["note~0123456789abcde", "note"].map(|id| line(id, 1, "", "live", ""));
    assert_eq!(import(&notes), done([2, 2, 0], 0));

    let (one, two) = (key('a', "01234567"), key('a', "89abcdef"));
    let [one, two] = [one, two].map(|id| line(&id, 1, "", "live", ""));
    let before = stored(&roots.to);
    let formless = because("the file is of another form");
    assert_eq!(import(&[one.clone(), two]), formless);
    assert_eq!(stored(&roots.to), before);

    let second = |end: &str| key('d', end).replacen("mem_", "dec_", 1);
    let other = with(
        &line("other", 1, "", "live", ""),
        "decision_id",
        &second("89abcdef"),
    );
    for (named, project, end) in [(NAMED, &subject, "01234567"), (INTO, &receiver, "76543210")] {
        let mut held = insert(&format!("held-{end}"), "held");
        held["spec"]["decision_id"] = json!(second(end));
        put(&daemon, project, "held", vec![held]).await;
        let before = stored(&roots.to);
        let lines = [line("new", 1, "", "live", ""), other.clone()];
        std::fs::write(&roots.file, whole(&lines)).unwrap();
        let taken = because("line 3 has the second id of another memory that the workspace holds");
        assert_eq!(import_of(&roots.to, &named, &roots.file, &[]), taken);
        assert_eq!(stored(&roots.to), before);
    }

    let pair = ["01234567", "89abcdef"].map(|end| insert(&key('a', end), end));
    put(&daemon, &subject, "pair", pair.to_vec()).await;
    let before = stored(&roots.to);
    let alike = because(
        "the workspace holds two memories whose keys open alike, and the file has that memory or names it",
    );
    assert_eq!(import(&[line("new", 1, "", "live", ""), one]), alike);
    assert_eq!(stored(&roots.to), before);

    let mut fold = supersede("note", "note~draft", 2, "another");
    fold["spec"]["carried"] = json!(true);
    let answer = send(&daemon, &subject, commit(&subject, "fold", vec![fold])).await;
    let state = json!({"kind": "invalid", "reason": "invalid_input"});
    assert_eq!(answer["state"], state, "{answer}");
    assert_eq!(stored(&roots.to), before);
    daemon.shutdown();
}

/// A copy of a memory's first revision stands in a second workspace of the data root, and a third one takes the memory's
/// correction behind its own copy. Once the memory is erased in the first workspace, the file with the correction is no way
/// into the second: the copy that stands is passed over, the import stops at the correction, and no row changes. A fourth
/// workspace takes nothing of it, also where damage has the erased revision as live again in one of the store's tables.
///
/// Rejects an import that asks for an erase at a memory's first line alone, one that takes no correction behind a copy, and
/// a store that takes an erased text for one that stands.
#[tokio::test]
async fn a_correction_that_was_erased_comes_behind_no_copy_of_its_memory() {
    let roots = roots();
    let daemon = opened(start(&roots.to)).await;
    let subject = unmapped_root(SUBJECT);
    let (first, second) = (key('a', "01234567"), key('b', "01234567"));
    let file = |name: &str| roots.state.path().join(name);
    let import =
        |id: &str, name: &str| import_of(&roots.to, &["--workspace", id], &file(name), &[]);
    put(&daemon, &subject, "first", vec![insert(&first, "first")]).await;
    exported(&roots.to, &NAMED, &file("first"));
    for id in [RECEIVER, "workspace-c"] {
        assert_eq!(import(id, "first"), done([1, 1, 0], 0));
    }
    let later = supersede(&first, &second, 2, &prose("second", 12));
    put(&daemon, &subject, "second", vec![later]).await;
    exported(&roots.to, &NAMED, &file("second"));
    assert_eq!(import("workspace-c", "second"), done([1, 2, 0], 0));

    let one = [&NAMED[..], &["--key", &first]].concat();
    set(&roots.to, "erase-record", &one);
    let before = stored(&roots.to);
    assert_eq!(import(RECEIVER, "second"), held(3, 1));
    assert_eq!(import("workspace-d", "second"), held(2, 0));
    assert_eq!(stored(&roots.to), before);
    let live =
        format!("UPDATE decisions SET invalidated_commit_seq=NULL WHERE object_id='{first}'");
    damage(&roots.to, &live);
    let before = stored(&roots.to);
    assert_eq!(import("workspace-d", "second"), held(2, 0));
    assert_eq!(stored(&roots.to), before);
    daemon.shutdown();
}
