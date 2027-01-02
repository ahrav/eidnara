//! The keys of one memory in the workspaces that an exported file took it to: which of them reads where, which memory a
//! workspace takes beside one that it holds, and what a host is told of a key that was erased in another workspace. The
//! keys have the form of Eidnara's own writers, `mem_` and 32 digits, but where a test says so.

use portable_gateway::unmapped_root;
use serde_json::{Value, json};

use super::delete::put;
use super::export::*;
use super::files::start;
use super::import::{
    INTO, NAMED, RECEIVER, ask_as, because, done, exported, held, import_in, import_of, new_id,
    opened, read_as, roots, whole,
};
use super::scene::*;
use super::show::stored;
use super::support::gateway_process::{find, read};
use super::workspaces::{missing, parsed};

/// A key of Eidnara's own form whose first 24 digits are `digit`'s and whose last 8 are `end`.
fn key(digit: char, end: &str) -> String {
    format!("mem_{}{end}", digit.to_string().repeat(24))
}

/// A memory goes from its workspace to one in another data root, and from there to a third workspace, which stands beside
/// the first. Its key keeps its form and its first 24 digits, and the three differ. The first key reads the memory at its
/// revision in each of the three, and the second workspace's in the third. A revision behind the present one is
/// answered as changed, with the key that the memory has there. A host corrects the memory by the key that it kept. The
/// second workspace's key is missing in the first, which holds another memory too, and an unwritten one is in each.
///
/// Rejects a copy whose key takes another form, one whose key is made of the key that the file gives it, so that the
/// third workspace knows the first key no longer, and a Read that answers a key of 24 like digits with what it finds first.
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
    let look = |root, workspace: &str| {
        let answers = parsed(&read_as(
            root,
            &json!({"workspace": workspace}),
            "ada",
            &keys,
        ));
        answers
            .iter()
            .map(|answer| answer["content"]["summary"] == prose("again", 12))
            .collect::<Vec<_>>()
    };
    assert_eq!(look(&roots.from, SUBJECT), [true, false, false, false]);
    assert_eq!(look(&roots.to, RECEIVER), [true, true, true, false]);
    assert_eq!(look(&roots.from, third[1]), [true, true, true, false]);
    let at_home = read_as(&roots.from, &json!({}), "ada", &keys[1..]);
    assert!(parsed(&at_home).iter().all(missing), "{at_home:?}");

    let members = json!({"workspace": RECEIVER, "operations": ["read", "write"]});
    let answers = ask_as(&roots.to, &members, "ada", |handle| {
        let content = json!({"category": "FACT", "summary": "as the host has it", "rationale": ""});
        let correct = json!({"write": {"request_id": "w-1", "handle": handle, "source": "memory", "write_id": "w",
            "deadline_ms": 5000, "correct": {"key": first, "revision": 3, "content": content}}});
        vec![
            read("r-1", handle, &first, 1),
            correct,
            read("r-2", handle, &first, 4),
        ]
    });
    let answers = parsed(&answers);
    let changed = json!([
        answers[0]["outcome"],
        answers[0]["key"],
        answers[0]["revision"]
    ]);
    assert_eq!(changed, json!(["changed", second_key, 3]), "{answers:?}");
    assert_eq!(answers[1]["outcome"], "written", "{answers:?}");
    assert_eq!(
        answers[2]["content"]["summary"], "as the host has it",
        "{answers:?}"
    );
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
