//! Rows 6.58 to 6.60: one workspace id, principal and host session at two roots of one data root, on the contract's
//! `capture`. A build whose session with the daemon is made of the three names alone answers the `offer` at the second root
//! `unavailable` in each of them: its capture queue holds a session to the first root that handed a part in under it.

use portable_contract::{Author, LeasedWork};
use portable_gateway::Written;
use serde_json::{Value, json};

use super::captured::Capturing;
use super::harness::{Site, Table, Who, assert_missing, ended, found};

const FIRSTS: &str = "every release is cut from the quarry branch";
const SECONDS: &str = "every release note is kept to the harbor page";

/// A host of the three names `ward`, `alice` and `session`, as `at` binds them.
async fn host(site: &Site, held: u64, session: &str, at: impl Fn(Who) -> Who) -> Capturing {
    let names = Who {
        host_session: session.to_owned(),
        ..Who::new("ward", "alice")
    };
    Capturing::bind(site, held, &at(names), &["capture", "infer"]).await
}

/// The texts of the parts that `work` is made from.
fn sources(work: &LeasedWork) -> Vec<String> {
    let prompt: Value = serde_json::from_str(&work.prompt).expect("a JSON prompt");
    let sources = prompt["messages"].as_array().expect("the sources").iter();
    let text = |source: &Value| source["text"].as_str().expect("a text").to_owned();
    sources.map(text).collect()
}

/// Hands `text` in and works the piece, which is made of it alone; `probe` names the row.
fn states(probe: &str, host: &mut Capturing, text: &str) {
    let typed = [(Author::User, text)];
    assert_eq!(host.offers(&typed), "accepted", "probe {probe}: {text}");
    assert_eq!(sources(&host.works(&typed)), [text], "probe {probe}");
}

fn idles(probe: &str, host: &mut Capturing) {
    let (outcome, work) = host.sends("work", json!({}));
    assert_eq!(outcome, "idle", "probe {probe}: {work}");
}

/// The rows have a data root of their own: a daemon gives out sixteen leases at a time, and other rows of the case leave some
/// standing.
pub async fn at_two_roots(table: &mut Table) {
    let site = Site::start().await;
    two_projects(&site, table).await;
    a_statement_added_or_taken_out(&site, table).await;
    a_renamed_project(&site, table).await;
}

/// Row 6.58. Both parts wait at once under one part id, so a build that keeps one queue, one lease or one identity of a part
/// for the two hands one of them nothing or the other's.
async fn two_projects(site: &Site, table: &mut Table) {
    let [north, south] = ["ward-north", "ward-south"].map(|name| site.project(name));
    let mut first = host(site, 1, "s-1", |names| names.mapped(&north)).await;
    let mut second = host(site, 2, "s-1", |names| names.mapped(&south)).await;
    let (firsts, seconds) = ([(Author::User, FIRSTS)], [(Author::User, SECONDS)]);
    assert_eq!(first.offers(&firsts), "accepted");
    assert_eq!(second.offers(&seconds), "accepted", "probe 6.58");
    assert_eq!(sources(&first.works(&firsts)), [FIRSTS], "probe 6.58");
    assert_eq!(sources(&second.works(&seconds)), [SECONDS], "probe 6.58");
    let mut hosts = [first, second];
    let keys = hosts
        .each_mut()
        .map(|host| found(&mut host.process, &host.handle, "release"));
    for (host, others) in hosts.iter_mut().zip([&keys[1], &keys[0]]) {
        let [object_id] = &Vec::from_iter(others.clone())[..] else {
            panic!("probe 6.58: not one statement: {others:?}");
        };
        let (object_id, revision) = (object_id.clone(), 1);
        let theirs = Written {
            object_id,
            revision,
        };
        assert_missing(&mut host.process, &host.handle, &theirs);
    }
    hosts.into_iter().for_each(|host| ended(host.process));
    table.same(
        "6.58",
        "one data root: two hosts bind `ward`, `alice`, `s-1`, each with the statement that the workspace is the existing \
         project at a directory of its own; each hands in what its user typed, under one part id, works its piece, looks \
         for the statement and reads the other's key",
        "both `offer`s `accepted`, each handed its own part alone, and each finds its own statement alone; the other's is \
         `missing`",
        "each is answered as where it is alone",
    );
}

/// Row 6.59. The part that waited goes to the Bind that is as the one that handed it in, which is the control of the `idle`.
async fn a_statement_added_or_taken_out(site: &Site, table: &mut Table) {
    let project = site.project("ward-stated");
    for (session, is_added) in [("s-2", true), ("s-3", false)] {
        let as_bound = |is_mapped: bool| {
            let project = &project;
            move |names: Who| match is_mapped {
                true => names.mapped(project),
                false => names,
            }
        };
        let mut before = host(site, 1, session, as_bound(!is_added)).await;
        let waits = [(Author::User, FIRSTS)];
        assert_eq!(before.offers(&waits), "accepted");
        ended(before.process);
        let mut behind = host(site, 1, session, as_bound(is_added)).await;
        states("6.59", &mut behind, SECONDS);
        idles("6.59", &mut behind);
        ended(behind.process);
        let mut as_before = host(site, 1, session, as_bound(!is_added)).await;
        assert_eq!(as_before.offers(&waits), "accepted");
        assert_eq!(sources(&as_before.works(&waits)), [FIRSTS], "probe 6.59");
        ended(as_before.process);
    }
    table.same(
        "6.59",
        "one data root: a host binds its three names with no statement and hands a part in, then binds them with the \
         statement that the workspace is an existing project, and another host the other way round; behind the change each \
         hands in and works a part, asks for work once more, and binds as at first",
        "`accepted` and its own part alone, then `idle`; the part that waited is the piece of the Bind that is as the first",
        "the host goes on under its names, and no part of one workspace goes into the other's memory",
    );
}

/// Row 6.60. The part that waited at the old path is the piece of a Bind that maps that path again.
async fn a_renamed_project(site: &Site, table: &mut Table) {
    let old = site.project("ward-old");
    let mut first = host(site, 1, "s-4", |names| names.mapped(&old)).await;
    let waits = [(Author::User, FIRSTS)];
    assert_eq!(first.offers(&waits), "accepted");
    ended(first.process);
    let new = old.with_file_name("ward-new");
    std::fs::rename(&old, &new).expect("the project's directory is renamed");
    let mut behind = host(site, 1, "s-4", |names| names.mapped(&new)).await;
    states("6.60", &mut behind, SECONDS);
    idles("6.60", &mut behind);
    ended(behind.process);
    std::fs::create_dir_all(old.join(".git")).expect("a project at the old path");
    let mut at_the_old = host(site, 1, "s-4", |names| names.mapped(&old)).await;
    assert_eq!(at_the_old.offers(&waits), "accepted");
    assert_eq!(sources(&at_the_old.works(&waits)), [FIRSTS], "probe 6.60");
    ended(at_the_old.process);
    table.same(
        "6.60",
        "one data root: a host maps an existing project and hands a part in; the project's directory is renamed, and the \
         host binds the same names at the new path, hands in and works a part and asks for work once more; then a project \
         stands at the old path again and the host maps that",
        "`accepted` and its own part alone, then `idle`; the part that waited is the piece of the Bind at the old path",
        "the host goes on at the new path, which is a project of its own",
    );
}
