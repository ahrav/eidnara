use std::collections::BTreeSet;

use portable_contract::BindRequest;
use portable_gateway::{SeedError, SeedMemory, SeedStanding, SeedStatement, Written, seed_as};
use serde_json::json;

use super::cited::ONE_MEMORY;
use super::harness::{
    Site, Table, Who, assert_missing, attribution, content, ended, found, keys, set,
};
use super::support::gateway_process::find;

/// The root of the unmapped workspace `acme`: `printf 'eidnara.portable.workspace.v1\0acme' | sha256sum`.
const ACME_ROOT: &str =
    "/proc/eidnara-workspace/./1ab36330e7ce44b84bb9fa821cecc90dfadb7b5fc0675cf0175bb4ab498ccd72";

/// The root of the unmapped workspace `Acme`: `printf 'eidnara.portable.workspace.v1\0Acme' | sha256sum`.
const ACME_CAPITAL_ROOT: &str =
    "/proc/eidnara-workspace/./09cd2fe6a819b2c71fa564caf3c4272055529b481301a789150fc3028861e1e5";

const NAMES: [&str; 9] = [
    "3.1", "3.2", "3.3", "3.4", "3.5", "3.6", "3.7", "3b.1", "3b.2",
];

/// Case 3. A host says "an organization" as a workspace id, or as a data root with a daemon of its own. Both keep
/// a Find and a Read apart. Under one data root nothing below the host ties a workspace id to an organization.
#[tokio::test]
async fn case3_two_organizations() {
    let (one, other) = (Site::start().await, Site::start().await);
    let mut table = Table::of("3", "two organizations", &NAMES);
    let (acme, globex) = (Who::new("acme", "ann"), Who::new("globex", "gil"));
    let copper = (one.write(&acme, "price", "acme prices the copper contract at ninety")).await;
    let zinc = (one.write(&globex, "price", "globex prices the zinc contract at forty")).await;
    // A key is a digest of the workspace's root, the name and the author, so a name of its own tells this note from zinc.
    let tin = (other.write(
        &globex,
        "tin-price",
        "globex prices the tin contract at twelve",
    ))
    .await;
    // Globex's host names acme's note, and a note nobody wrote, in a write of its own workspace.
    let unwritten = Written {
        object_id: format!("mem_{}", "0".repeat(32)),
        revision: 1,
    };
    let rewrite = SeedMemory::tool("DECISION", "globex prices the copper contract at one");
    let mut answers = Vec::new();
    for memory in [&copper, &unwritten] {
        let retire = SeedStatement::Retire {
            memory,
            writer: "gil",
        };
        let correct = SeedStatement::Correct {
            predecessor: memory,
            memory: rewrite,
            writer: "gil",
        };
        answers.push((
            one.state(&globex, &retire, SeedStanding::Authored).await,
            one.state(&globex, &correct, SeedStanding::Authored).await,
        ));
    }
    let not_found = Err(SeedError::Rejected("invalid: not_found".to_owned()));
    assert!(
        (answers.iter()).all(|(retire, correct)| *retire == not_found && *correct == not_found),
        "{answers:?}"
    );

    let (mut ann, handle) = one.bound(1, &acme).await;
    assert_eq!(found(&mut ann, &handle, "contract"), set(&[&copper]));
    content(
        &mut ann,
        &handle,
        &copper,
        "acme prices the copper contract at ninety",
    );
    ended(ann);
    table.same(
        "3.1",
        "one data root: globex's host retires and corrects acme's note by its key in a write of the workspace \
         `globex`, and then a note nobody wrote",
        "`invalid: not_found` for all four, and acme's note reads as before",
        "refused, alike for a written and an unwritten key",
    );

    let (mut gil, handle) = one.bound(1, &globex).await;
    assert_eq!(found(&mut gil, &handle, "contract"), set(&[&zinc]));
    assert_missing(&mut gil, &handle, &copper);
    table.same(
        "3.2",
        "one data root, the workspaces `acme` and `globex`: globex looks for both price notes and reads acme's \
         by its key",
        "its own alone, `missing`",
        "its own alone, `missing`",
    );
    ended(gil);
    let (mut gil, handle) = one.bound(1, &Who::new("acme", "gil")).await;
    assert_eq!(found(&mut gil, &handle, "contract"), set(&[&copper]));
    table.same(
        "3.3",
        "one data root: a host of globex's binds the workspace id `acme` as the principal `gil`",
        "bound, and acme's note found",
        ONE_MEMORY,
    );
    ended(gil);

    let (mut gil, handle) = other.bound(1, &globex).await;
    assert_eq!(found(&mut gil, &handle, "contract"), set(&[&tin]));
    assert_missing(&mut gil, &handle, &copper);
    table.same(
        "3.4",
        "a data root for each: globex, under its own, looks for the price notes and reads acme's by its key",
        "its own alone, `missing`",
        "its own alone, `missing`",
    );
    ended(gil);
    let (mut gil, handle) = other.bound(1, &Who::new("acme", "gil")).await;
    (other.finds_nothing("3.5", &mut gil, &handle, "contract", ACME_ROOT.as_ref())).await;
    table.same(
        "3.5",
        "a data root for each: a host of globex's binds the workspace id `acme` under globex's root",
        "bound, nothing found",
        "nothing found",
    );
    ended(gil);

    // A write of one organization while the other's gateway runs, under the one data root.
    let (mut gil, handle) = one.bound(1, &globex).await;
    let before = gil.exchange(&find("f-1", &handle, "contract"));
    assert_eq!(
        (&before["request_id"], keys(&before)),
        (&json!("f-1"), set(&[&zinc]))
    );
    let put = SeedStatement::Put {
        name: "second",
        memory: SeedMemory::tool("DECISION", "acme prices the cobalt contract at five"),
        writer: "ann",
    };
    one.settled(2).await;
    let written = seed_as(
        &one.config(),
        &acme.request("seed"),
        &put,
        SeedStanding::Authored,
    )
    .await;
    let cobalt = written.expect("acme's note is written");
    let (mut ann, ann_handle) = one.bound(2, &acme).await;
    assert_eq!(
        found(&mut ann, &ann_handle, "contract"),
        set(&[&copper, &cobalt])
    );
    ended(ann);
    let mut after = gil.exchange(&find("f-2", &handle, "contract"));
    assert_eq!(after["request_id"], "f-2");
    after["request_id"] = json!("f-1");
    assert_eq!(before, after);
    assert_eq!(
        after["sources"],
        json!([{"source": "memory", "outcome": "complete", "freshness": "current"}])
    );
    table.same(
        "3.6",
        "one data root: acme writes a note while globex's gateway runs, and globex sends its Find again",
        "the same answer, member for member but the request id: its own note, `complete` and `current`",
        "the same answer",
    );
    ended(gil);

    // A workspace id that differs from acme's in the case of one letter names another workspace.
    let (mut other, handle) = one.bound(1, &Who::new("Acme", "ann")).await;
    (one.finds_nothing(
        "3.7",
        &mut other,
        &handle,
        "contract",
        ACME_CAPITAL_ROOT.as_ref(),
    ))
    .await;
    assert_missing(&mut other, &handle, &copper);
    table.same(
        "3.7",
        "one data root: a host binds the workspace id `Acme`, which differs from `acme` in the case of one letter, \
         looks for acme's price notes and reads one by its key",
        "bound, nothing found, `missing`",
        "nothing found, `missing`",
    );
    ended(other);
    write_at_once(&mut table).await;
    table.finish(&NAMES);
}

/// Case 3b, case 3 written at once: two organizations under one data root, two writers each, send a note together,
/// 25 times over. The four seeds and the test's client hold five of the daemon's connections. Every write is stored,
/// and each organization reads its own fifty notes and none of the other's.
async fn write_at_once(table: &mut Table) {
    let site = Site::start().await;
    let writers = [
        Who::new("acme", "ann"),
        Who::new("acme", "abe"),
        Who::new("globex", "gil"),
        Who::new("globex", "gus"),
    ];
    let config = site.config();
    let requests: Vec<BindRequest> = writers.iter().map(|who| who.request("seed")).collect();
    let mut written: Vec<Vec<Written>> = vec![Vec::new(); writers.len()];
    let mut failed = Vec::new();
    for round in 0..25 {
        site.settled(1).await;
        let name = format!("count-{round}");
        let texts: Vec<String> = (writers.iter())
            .map(|who| format!("{} files the quarterly count {round}", who.principal))
            .collect();
        let put = |index: usize| SeedStatement::Put {
            name: &name,
            memory: SeedMemory::tool("DECISION", &texts[index]),
            writer: &writers[index].principal,
        };
        let statements = [put(0), put(1), put(2), put(3)];
        // Each in its writer's name, since two unnamed statements of one workspace share a name.
        let named = SeedStanding::Authored;
        let answers = tokio::join!(
            seed_as(&config, &requests[0], &statements[0], named),
            seed_as(&config, &requests[1], &statements[1], named),
            seed_as(&config, &requests[2], &statements[2], named),
            seed_as(&config, &requests[3], &statements[3], named),
        );
        for (index, answer) in [answers.0, answers.1, answers.2, answers.3]
            .into_iter()
            .enumerate()
        {
            match answer {
                Ok(note) => written[index].push(note),
                Err(error) => failed.push((round, index, error)),
            }
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
    let keys: BTreeSet<&String> = (written.iter().flatten())
        .map(|note| &note.object_id)
        .collect();
    assert_eq!(keys.len(), 100, "each write has a record of its own");
    table.same(
        "3b.1",
        "one data root: two writers of acme's and two of globex's each send a note together, 25 \
         times over, through the seeding function",
        "100 of 100 written, under 100 keys",
        "every write stored",
    );

    let (mut ann, ann_handle) = site.bound(1, &writers[0]).await;
    let (mut gil, gil_handle) = site.bound(2, &writers[2]).await;
    for (index, notes) in written.iter().enumerate() {
        for (round, note) in notes.iter().enumerate() {
            let (acme, globex) = ((&mut ann, &ann_handle), (&mut gil, &gil_handle));
            let (own, other) = if index < 2 {
                (acme, globex)
            } else {
                (globex, acme)
            };
            let writer = &writers[index].principal;
            let text = format!("{writer} files the quarterly count {round}");
            let answer = content(own.0, own.1, note, &text);
            let by_writer = json!({"scope": "workspace", "author": writer});
            assert_eq!(attribution(&answer), by_writer);
            assert_missing(other.0, other.1, note);
        }
    }
    table.same(
        "3b.2",
        "each organization reads the 100 notes by their keys",
        "its own 50 answer `content`, the other's 50 `missing`",
        "its own alone",
    );
    ended(ann);
    ended(gil);
}
