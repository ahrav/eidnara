//! A record that the binding may not see changes nothing in an answer where the store is damaged under it. Each test asks
//! the same with such a record and without, over the fixture daemon, and changes the kernel's file as a damaged byte of
//! it would.

use std::path::Path;

use portable_gateway::{Daemon as Seam, SeedStanding};
use rusqlite::config::DbConfig;
use serde_json::{Value, json};

use super::find::find_request;
use super::own::{note, state};
use super::write_effects::{Pair, WORKSPACE, Writer, pair_of, put, retire, said, writing};
use super::{ALPHA_ROOT, Daemon, decoded, find, insert_decision};

/// The word that each memory here holds and each Find asks for.
const WORD: &str = "ledger";

/// The kernel's file, for a change that no writer of the kernel makes.
fn file(daemon: &Daemon) -> rusqlite::Connection {
    let store = rusqlite::Connection::open(daemon.kernel_file()).expect("the kernel's store opens");
    for check in [
        DbConfig::SQLITE_DBCONFIG_ENABLE_FKEY,
        DbConfig::SQLITE_DBCONFIG_ENABLE_TRIGGER,
    ] {
        store.set_db_config(check, false).unwrap();
    }
    store
}

async fn bound(daemon: &Daemon, workspace: &str, principal: &str) -> Writer {
    Writer::of(daemon.unhurried(), &writing(workspace, principal, "s")).await
}

/// The bytes of the answer of a Find of [`WORD`], and the answers of Reads of `pairs`, less their request ids.
async fn answers<D: Seam>(reader: &Writer<D>, pairs: &[&Pair]) -> (String, Vec<Value>) {
    let request = find_request(&reader.handle, WORD, 4);
    let found = String::from_utf8(find(&reader.gateway, &request).await).unwrap();
    let mut read = Vec::new();
    for pair in pairs {
        read.push(reader.read(pair).await);
    }
    (found, read)
}

/// The word of the one source's report in the bytes of a Find's answer.
fn report(found: &str) -> Value {
    decoded(found.as_bytes())["sources"][0]["outcome"].clone()
}

fn never_written() -> Pair {
    ("never-written".to_owned(), 1)
}

/// A memory that every principal of `ws-alpha` reads.
async fn shared(daemon: &Daemon, text: &str) -> Pair {
    let writer = bound(daemon, WORKSPACE, "p-1").await;
    pair_of(&writer.write(text, put(text)).await)
}

/// A memory of `ws-alpha` that `principal` alone reads.
async fn own(daemon: &Daemon, principal: &str, text: &str) -> Pair {
    let hers = note(text, text, principal);
    let written = state(daemon, principal, &hers, SeedStanding::Own);
    (written.await.expect("a note of her own").object_id, 1)
}

async fn theirs(daemon: &Daemon) -> Pair {
    let writer = bound(daemon, "ws-beta", "p-1").await;
    pair_of(&writer.write("theirs", put("their ledger")).await)
}

/// The memories of `ws-alpha` that the store hides from everyone: a rejected one, a secret one and a retired one.
async fn hidden(daemon: &Daemon) -> [(&'static str, Pair); 3] {
    let root = Path::new(ALPHA_ROOT);
    let rejected = shared(daemon, "the rejected ledger").await;
    (daemon.dispose(root, &rejected.0, "explicit_reject", "rejected")).await;
    let secret = insert_decision(
        "is-secret",
        "the secret ledger",
        json!({"sensitivity": "secret"}),
    );
    daemon.commit(root, "secret", vec![secret]).await;
    let retired = shared(daemon, "the retired ledger").await;
    let writer = bound(daemon, WORKSPACE, "p-1").await;
    let gone = writer.write("gone", retire(&retired)).await;
    assert_eq!(gone["outcome"], "written");
    let secret = ("is-secret".to_owned(), 1);
    [
        ("rejected", rejected),
        ("secret", secret),
        ("retired", retired),
    ]
}

/// Runs `damage`, a statement whose one parameter is the id of the scope of `record`, asks, and puts the terms back.
async fn under_a_damaged_scope<T>(
    daemon: &Daemon,
    record: &Pair,
    damage: &str,
    asks: impl Future<Output = T>,
) -> T {
    let store = file(daemon);
    let scope = "SELECT scope_id FROM decisions WHERE object_id=?1";
    let scope: String = store
        .query_row(scope, [&record.0], |row| row.get(0))
        .unwrap();
    let keep = "DROP TABLE IF EXISTS temp.kept; CREATE TEMP TABLE kept AS SELECT * FROM scope_term";
    store.execute_batch(keep).unwrap();
    assert_eq!(store.execute(damage, [&scope]), Ok(1), "{damage}");
    let answered = asks.await;
    let heal = "DELETE FROM scope_term; INSERT INTO scope_term SELECT * FROM temp.kept";
    store.execute_batch(heal).unwrap();
    answered
}

/// What a damaged byte or cell can leave of a scope's project term.
const PROJECT_TERM: [&str; 9] = [
    "UPDATE scope_term SET set_values=x'' WHERE scope_id=?1 AND dimension='project'",
    "UPDATE scope_term SET set_values=CAST('[' AS BLOB) WHERE scope_id=?1 AND dimension='project'",
    "UPDATE scope_term SET exact_value=NULL WHERE scope_id=?1 AND dimension='project'",
    "UPDATE scope_term SET exact_value=CAST(x'ff' AS TEXT) WHERE scope_id=?1 AND dimension='project'",
    "UPDATE scope_term SET exact_value=NULL,payload=x'ff' WHERE scope_id=?1 AND dimension='project'",
    "UPDATE scope_term SET operator='set',exact_value=NULL,set_values=CAST('[' AS BLOB)
      WHERE scope_id=?1 AND dimension='project'",
    "UPDATE scope_term SET operator='fxact',payload=x'ff' WHERE scope_id=?1 AND dimension='project'",
    "UPDATE scope_term SET payload=x'ff' WHERE scope_id=?1 AND dimension='project'",
    "UPDATE scope_term SET dimension=CAST(x'70726f6a656374ff' AS TEXT)
      WHERE scope_id=?1 AND dimension='project'",
];

/// The same of the term by which a scope names one principal.
const PRINCIPAL_TERM: [&str; 4] = [
    "UPDATE scope_term SET payload=x'ff' WHERE scope_id=?1 AND dimension='entity'",
    "UPDATE scope_term SET exact_value=NULL,payload=x'ff' WHERE scope_id=?1 AND dimension='entity'",
    "UPDATE scope_term SET exact_value=CAST(x'ff' AS TEXT) WHERE scope_id=?1 AND dimension='entity'",
    "UPDATE scope_term SET set_values=CAST('[' AS BLOB) WHERE scope_id=?1 AND dimension='entity'",
];

/// Gives `count` further principals of the workspace a scope each, as the one that the record `of` of one principal stands
/// under: with more than 512 of them the daemon keeps no list of the scopes that can name the project.
fn principals(daemon: &Daemon, of: &Pair, count: usize) {
    let id = "substr(own,1,length(own)-64)||who";
    let laid = file(daemon).execute_batch(&format!(
        "BEGIN IMMEDIATE;
         CREATE TEMP TABLE n AS
           WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<{count})
           SELECT (SELECT scope_id FROM decisions WHERE object_id='{}') AS own, printf('%064x',i) AS who FROM n;
         INSERT INTO object_registry
           SELECT {id},object_kind,domain_id,source_kind,{id},source_revision,created_commit_seq,NULL,NULL,
                  sensitivity_class FROM temp.n,object_registry WHERE object_id=own;
         INSERT INTO scopes SELECT {id},{id},domain_id,created_commit_seq,NULL,NULL,sensitivity_class
           FROM temp.n,scopes WHERE scope_id=own;
         INSERT INTO scope_term(scope_id,ordinal,dimension,operator,exact_value)
           SELECT {id},ordinal,dimension,operator,
                  CASE dimension WHEN 'entity' THEN 'principal:'||who ELSE exact_value END
           FROM temp.n,scope_term WHERE scope_id=own;
         DROP TABLE temp.n;
         COMMIT;",
        of.0
    ));
    laid.expect("the principals");
}

/// E7, E48: where the scope of another workspace, or that of another principal's own notes in the same workspace, does not
/// load, no answer of a reader changes by a byte: not her Find, not a Read of her own memory, of the hidden key or of a key
/// never written, on a binding that asked ahead of the damage and on one bound since, at version 1 and at version 2; also
/// in a store that holds 600 further principals' scopes, past the 512 of which the daemon keeps a list. The reader whose
/// scope it is meets the damage: her Find is `unavailable` and so is the Read of her record.
///
/// It rejects a build that lists the scopes by a statement which any scope's stored set can fail, one that judges each
/// scope of the project by a load of all its terms, and one that fails the lookup of a key by its scope.
#[tokio::test]
async fn another_readers_scope_that_does_not_load_changes_no_answer() {
    let daemon = Daemon::start().await;
    let seen = shared(&daemon, "the ledger of the harbour").await;
    let theirs = theirs(&daemon).await;
    let hers = own(&daemon, "p-2", "her own ledger").await;
    let never = never_written();
    let pairs = [&seen, &theirs, &hers, &never];
    let both_versions = async || {
        let request = super::bind_request("b-1", &[1], WORKSPACE, "p-1");
        [
            Writer::of(daemon.unhurried(), &request).await,
            bound(&daemon, WORKSPACE, "p-1").await,
        ]
    };
    let damaged = [
        (&theirs, "ws-beta", "p-1", &PROJECT_TERM[..]),
        (&hers, WORKSPACE, "p-2", &PROJECT_TERM[..]),
        (&hers, WORKSPACE, "p-2", &PRINCIPAL_TERM[..]),
    ];
    for further in [0, 600] {
        if further > 0 {
            principals(&daemon, &hers, further);
        }
        let held = both_versions().await;
        let mut whole = Vec::new();
        for reader in &held {
            let (found, read) = answers(reader, &pairs).await;
            assert_eq!(report(&found), "complete");
            assert_eq!(read[0]["outcome"], "content");
            assert_eq!(read[1..], ["missing"; 3].map(said));
            whole.push((found, read));
        }
        for (record, workspace, principal, damages) in damaged {
            for damage in damages {
                let asks = async {
                    let fresh = both_versions().await;
                    for (at, reader) in held.iter().chain(&fresh).enumerate() {
                        let got = answers(reader, &pairs).await;
                        let case = format!("{further} further, reader {at}: {damage}");
                        assert_eq!(got, whole[at % 2], "{case}");
                    }
                    answers(&bound(&daemon, workspace, principal).await, &[record]).await
                };
                let (found, read) = under_a_damaged_scope(&daemon, record, damage, asks).await;
                assert_eq!(report(&found), "unavailable", "its reader: {damage}");
                assert_eq!(read, [said("unavailable")], "its reader: {damage}");
            }
        }
    }
}

/// E7: where the scope of the reader's own records does not load, she is told so of each record she may see, and of no
/// other: her Find is `unavailable` whether or not hidden records stand under the scope, and a Read of a hidden key answers
/// as one of a key never written. So it is for the scope of the workspace and for that of her own notes, the second with a
/// note she reads and with a rejected one alone.
#[tokio::test]
async fn the_readers_own_scope_that_does_not_load_is_told_of_what_she_may_see_alone() {
    let daemon = Daemon::start().await;
    let root = Path::new(ALPHA_ROOT);
    let seen = shared(&daemon, "the ledger of the harbour").await;
    let hidden = hidden(&daemon).await;
    let noted = own(&daemon, "p-2", "her own ledger").await;
    let rejected = own(&daemon, "p-3", "her own rejected ledger").await;
    let route = super::route_on(&daemon.client, root, ["opencode", "s"], Some("p-3")).await;
    let reject = vec![super::label::disposition(&rejected.0, "explicit_reject")];
    let disposed = (daemon.commit_through(route, root, "s", "rejects", reject)).await;
    assert_eq!(disposed["dispositions"][0]["disposition"], "rejected");
    let never = never_written();
    let whole = bound(&daemon, WORKSPACE, "p-1").await;
    assert_eq!(report(&answers(&whole, &[]).await.0), "complete");
    for damage in PROJECT_TERM {
        let asks = async {
            let reader = bound(&daemon, WORKSPACE, "p-1").await;
            let (found, read) = answers(&reader, &[&seen, &never]).await;
            assert_eq!(report(&found), "unavailable", "{damage}");
            assert_eq!(read, [said("unavailable"), said("missing")], "{damage}");
            for (kind, key) in &hidden {
                assert_eq!(
                    reader.read(key).await,
                    said("missing"),
                    "a {kind} one: {damage}"
                );
            }
        };
        under_a_damaged_scope(&daemon, &seen, damage, asks).await;
    }
    for (principal, record, outcome) in [
        ("p-2", &noted, "unavailable"),
        ("p-3", &rejected, "missing"),
    ] {
        for damage in PROJECT_TERM.iter().chain(&PRINCIPAL_TERM) {
            let asks = async {
                let reader = bound(&daemon, WORKSPACE, principal).await;
                answers(&reader, &[&seen, record, &never]).await
            };
            let (found, read) = under_a_damaged_scope(&daemon, record, damage, asks).await;
            assert_eq!(report(&found), "unavailable", "{principal}: {damage}");
            assert_eq!(read[0]["outcome"], "content", "{principal}: {damage}");
            assert_eq!(
                read[1..],
                [said(outcome), said("missing")],
                "{principal}: {damage}"
            );
        }
    }
}

/// The columns of a memory's rows, each with what a damaged byte can leave there.
const COLUMNS: [(&str, &str, &str); 25] = [
    ("decisions", "object_id", "CAST(x'ff' AS TEXT)"),
    ("decisions", "decision_id", "CAST(x'ff' AS TEXT)"),
    ("decisions", "decision_payload", "x'ff'"),
    ("decisions", "decision_kind", "CAST(x'ff' AS TEXT)"),
    ("decisions", "scope_id", "CAST(x'ff' AS TEXT)"),
    ("decisions", "superseded_by", "CAST(x'ff' AS TEXT)"),
    ("object_registry", "object_kind", "CAST(x'ff' AS TEXT)"),
    ("object_registry", "domain_id", "CAST(x'ff' AS TEXT)"),
    ("object_registry", "source_kind", "CAST(x'ff' AS TEXT)"),
    ("object_registry", "source_id", "CAST(x'ff' AS TEXT)"),
    ("object_registry", "source_revision", "-5"),
    ("object_registry", "superseded_by", "CAST(x'ff' AS TEXT)"),
    (
        "object_registry",
        "sensitivity_class",
        "CAST(x'ff' AS TEXT)",
    ),
    ("admission_decisions", "visibility", "CAST(x'ff' AS TEXT)"),
    ("admission_decisions", "disposition", "CAST(x'ff' AS TEXT)"),
    ("admission_decisions", "outcome", "CAST(x'ff' AS TEXT)"),
    ("admission_decisions", "maturity", "CAST(x'ff' AS TEXT)"),
    (
        "admission_decisions",
        "effective_maturity",
        "CAST(x'ff' AS TEXT)",
    ),
    ("admission_decisions", "source_class", "CAST(x'ff' AS TEXT)"),
    ("admission_decisions", "taint_class", "CAST(x'ff' AS TEXT)"),
    ("admission_decisions", "source_id", "CAST(x'ff' AS TEXT)"),
    (
        "admission_decisions",
        "approval_object_id",
        "CAST(x'ff' AS TEXT)",
    ),
    ("admission_decisions", "evidence_id", "CAST(x'ff' AS TEXT)"),
    ("admission_decisions", "policy_revision", "9"),
    ("admission_decisions", "reason", "CAST(x'ff' AS TEXT)"),
];

/// E7: a hidden record whose own rows are damaged, one column at a time, changes no byte of a Find, and a Read of its key
/// answers as one of a key never written: a rejected one, a secret one, a retired one, one of another workspace and one of
/// another principal. It rejects a build that reads a key's registry row ahead of its scope's test, one that reads the
/// row of a record ahead of its admissions, and one that fails a Find at each row whose own id does not read. A row with
/// such an id that is a memory she may see is told: her Find is `unavailable`, where a build that passes over each such
/// row calls itself complete without it.
#[tokio::test]
async fn a_hidden_record_whose_rows_are_damaged_reads_as_one_never_written() {
    let daemon = Daemon::start().await;
    let seen = shared(&daemon, "the ledger of the harbour").await;
    let mut unseen = Vec::from(hidden(&daemon).await);
    unseen.push(("other workspace's", theirs(&daemon).await));
    unseen.push((
        "other principal's",
        own(&daemon, "p-2", "her own ledger").await,
    ));
    let reader = bound(&daemon, WORKSPACE, "p-1").await;
    let never = never_written();
    let whole = answers(&reader, &[&seen, &never, &never]).await;
    assert_eq!(
        (report(&whole.0), &whole.1[0]["outcome"]),
        (json!("complete"), &json!("content"))
    );
    let store = file(&daemon);
    let id_of_hers = |from: &str, to: &str| {
        let set = format!("UPDATE decisions SET object_id={to} WHERE object_id={from}");
        assert_eq!(store.execute(&set, [&seen.0]), Ok(1));
    };
    id_of_hers("?1", "CAST(x'ff' AS TEXT)");
    let (found, _) = answers(&reader, &[]).await;
    assert_eq!(report(&found), "unavailable");
    id_of_hers("CAST(x'ff' AS TEXT)", "?1");
    for (table, column, left) in COLUMNS {
        let by = match table {
            "admission_decisions" => "subject_object_id",
            _ => "object_id",
        };
        for (kind, record) in &unseen {
            let keep = format!(
                "DROP TABLE IF EXISTS temp.kept;
                 CREATE TEMP TABLE kept AS SELECT rowid AS at,{column} AS was FROM {table} WHERE {by}='{}'",
                record.0
            );
            store.execute_batch(&keep).unwrap();
            let set = |value: &str| {
                let set = format!(
                    "UPDATE {table} SET {column}={value} WHERE rowid IN (SELECT at FROM temp.kept)"
                );
                store.execute(&set, []).unwrap()
            };
            assert!(set(left) > 0, "{table}.{column}");
            let got = answers(&reader, &[&seen, record, &never]).await;
            assert_eq!(got, whole, "{table}.{column} of the {kind} one");
            set(&format!(
                "(SELECT was FROM temp.kept WHERE at={table}.rowid)"
            ));
        }
    }
}
