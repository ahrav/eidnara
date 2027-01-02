//! Rows 6.58 to 6.60: one workspace id, principal and host session at two roots of one data root, on the contract's
//! `capture`. A build whose capture queue holds a session to the first root that handed a part in under it answers each
//! `offer` at the second root `unavailable`.

use std::path::{Path, PathBuf};

use portable_conformance::{Quotation, Speaker, extraction};
use portable_contract::{Author, LeasedWork, Part};
use serde_json::{Value, json};

use super::captured::Capturing;
use super::harness::{Site, Table, Who, ended, found};

/// Five parts that a user typed: the id, the text and the word that no other one holds.
const TYPED: [(&str, &str, &str); 5] = [
    ("p-1", "the first release is cut from the quarry", "quarry"),
    ("p-2", "the second release waits for the harbor", "harbor"),
    ("p-3", "the third release is signed by lantern", "lantern"),
    ("p-4", "the fourth release goes past the meadow", "meadow"),
    ("p-5", "the fifth release ends at the orchard", "orchard"),
];

/// A host of the three names `ward-` and `session`, `alice` and `session`, with the statement of a project at `root`, or
/// with none.
async fn host(site: &Site, held: u64, session: &str, root: Option<&Path>) -> Capturing {
    let names = Who {
        host_session: session.to_owned(),
        ..Who::new(&format!("ward-{session}"), "alice")
    };
    let who = root.map_or_else(|| names.clone(), |root| names.mapped(root));
    let mut host = Capturing::bind(site, held, &who, &["capture", "infer"]).await;
    // What the host's model is shown to quote from, whichever binding handed it in.
    let part = |(id, text, _): (&str, &str, &str)| Part {
        id: id.to_owned(),
        by: Author::User,
        text: text.to_owned(),
        source: None,
    };
    host.offered = TYPED.map(part).to_vec();
    host
}

/// Hands in the parts of [`TYPED`] at `places`, in one `offer`, which is `accepted`; `probe` names the row.
fn offers(probe: &str, host: &mut Capturing, places: &[usize]) {
    let parts: Vec<&Part> = places.iter().map(|at| &host.offered[*at]).collect();
    let (outcome, _) = host.sends("offer", json!({ "parts": parts }));
    assert_eq!(outcome, "accepted", "probe {probe}: {places:?}");
}

/// The next piece, which is made of the parts at `places` alone.
fn leased(probe: &str, host: &mut Capturing, places: &[usize]) -> LeasedWork {
    let (outcome, work) = host.sends("work", json!({}));
    assert_eq!(outcome, "work", "probe {probe}: {work}");
    let work: LeasedWork = serde_json::from_value(work).expect("leased work");
    let prompt: Value = serde_json::from_str(&work.prompt).expect("a JSON prompt");
    let sources = prompt["messages"].as_array().expect("the sources").iter();
    let sources: Vec<&Value> = sources.map(|source| &source["text"]).collect();
    let texts: Vec<&str> = places.iter().map(|at| TYPED[*at].1).collect();
    assert_eq!(sources, texts, "probe {probe}");
    work
}

/// The outcome of the `result` of a model that quotes each part at `places` whole as the user's words.
fn hands_back(host: &mut Capturing, work: &LeasedWork, places: &[usize]) -> String {
    let quotes = places.iter().map(|at| Quotation {
        id: TYPED[*at].0.to_owned(),
        quote: TYPED[*at].1.to_owned(),
        speaker: Speaker::User,
    });
    let quotes: Vec<Quotation> = quotes.collect();
    let output = extraction(work, &host.offered, &quotes).expect("an extraction");
    let result = json!({"work_id": work.work_id, "output": output});
    host.sends("result", result).0
}

fn works(probe: &str, host: &mut Capturing, places: &[usize]) {
    let work = leased(probe, host, places);
    assert_eq!(hands_back(host, &work, places), "taken", "probe {probe}");
}

/// Nothing more waits for the host, and of the five statements it finds those at `places`, each once.
fn holds_alone(probe: &str, host: &mut Capturing, places: &[usize]) {
    let (outcome, work) = host.sends("work", json!({}));
    assert_eq!(outcome, "idle", "probe {probe}: {work}");
    for (at, (.., word)) in TYPED.iter().enumerate() {
        let statements = found(&mut host.process, &host.handle, word).len();
        let expected = usize::from(places.contains(&at));
        assert_eq!(statements, expected, "probe {probe}: {word}");
    }
}

/// The rows have a data root of their own: a daemon gives out sixteen leases at a time, and other rows of the case leave some
/// standing.
pub async fn at_two_roots(table: &mut Table) {
    let site = Site::start().await;
    two_projects(&site, table).await;
    let [added, taken_out] = ["ward-added", "ward-taken-out"].map(|name| site.project(name));
    goes_on("6.59", &site, "s-2", [None, Some(&added)], || {}).await;
    goes_on("6.59", &site, "s-3", [Some(&taken_out), None], || {}).await;
    table.same(
        "6.59",
        "one data root: a host hands in three parts with no statement and works the first; it binds the same names with the \
         statement that the workspace is an existing project, and hands all its parts in, those three and two more; then it \
         binds as at first and hands the five in again. Another host does so the other way round",
        "each `offer` is `accepted`; the second binding is handed the two new parts alone, the last one the two that waited; \
         each statement is found once, where its part was handed in first",
        "no part takes effect twice, and none goes into the memory of another workspace",
    );
    let old = site.project("ward-old");
    let new = old.with_file_name("ward-new");
    let moves = || rename(&old, &new);
    goes_on("6.60", &site, "s-4", [Some(&old), Some(&new)], moves).await;
    table.same(
        "6.60",
        "one data root: as 6.59, where the project's directory is renamed between the first two bindings and a project stands \
         at the old path again ahead of the third",
        "as 6.59",
        "the project at the new path is one of its own, and no part takes effect twice",
    );
}

/// Renames the project at `old` to `new` and makes an empty one at `old`.
fn rename(old: &Path, new: &PathBuf) {
    std::fs::rename(old, new).expect("the project's directory is renamed");
    std::fs::create_dir_all(old.join(".git")).expect("a project at the old path");
}

/// Row 6.58. Each part has the id of the other's. Both leases stand at once, and neither host's `result` ends the other's.
async fn two_projects(site: &Site, table: &mut Table) {
    let [north, south] = ["ward-north", "ward-south"].map(|name| site.project(name));
    let mut first = host(site, 1, "s-1", Some(&north)).await;
    let mut second = host(site, 2, "s-1", Some(&south)).await;
    second.offered[1].id = TYPED[0].0.to_owned();
    offers("6.58", &mut first, &[0]);
    offers("6.58", &mut second, &[1]);
    let work = leased("6.58", &mut first, &[0]);
    let others = leased("6.58", &mut second, &[1]);
    for (host, work) in [(&mut first, &others), (&mut second, &work)] {
        let result = json!({"work_id": work.work_id, "outcome": "cancelled"});
        assert_eq!(host.sends("result", result).0, "expired", "probe 6.58");
    }
    assert_eq!(hands_back(&mut first, &work, &[0]), "taken", "probe 6.58");
    second.offered[1].id = TYPED[1].0.to_owned();
    assert_eq!(
        hands_back(&mut second, &others, &[1]),
        "taken",
        "probe 6.58"
    );
    holds_alone("6.58", &mut first, &[0]);
    holds_alone("6.58", &mut second, &[1]);
    ended(first.process);
    ended(second.process);
    table.same(
        "6.58",
        "one data root: two hosts bind one workspace id, principal and host session, each with the statement that the workspace is the existing \
         project at a directory of its own; each hands in what its user typed, under one part id, and takes its piece; each \
         hands a `result` back under the other's lease and then under its own, and looks for both statements",
        "both `offer`s `accepted`, each handed its own part alone, `expired` under the other's lease, and each finds its own \
         statement alone",
        "each is answered as where it is alone",
    );
}

/// A host whose binding changes from the first of `roots` to the second, behind `changes`, and back. A build that knows a part
/// again at its own root alone reads the first three a second time; one that hands work out by the names alone gives the
/// second binding what waits for the first.
async fn goes_on(
    probe: &str,
    site: &Site,
    session: &str,
    roots: [Option<&Path>; 2],
    changes: impl FnOnce(),
) {
    let mut before = host(site, 1, session, roots[0]).await;
    offers(probe, &mut before, &[0]);
    works(probe, &mut before, &[0]);
    offers(probe, &mut before, &[1, 2]);
    ended(before.process);
    changes();
    let mut behind = host(site, 1, session, roots[1]).await;
    offers(probe, &mut behind, &[0, 1, 2, 3, 4]);
    works(probe, &mut behind, &[3, 4]);
    holds_alone(probe, &mut behind, &[3, 4]);
    ended(behind.process);
    let mut as_before = host(site, 1, session, roots[0]).await;
    works(probe, &mut as_before, &[1, 2]);
    offers(probe, &mut as_before, &[0, 1, 2, 3, 4]);
    holds_alone(probe, &mut as_before, &[0, 1, 2]);
    ended(as_before.process);
}
