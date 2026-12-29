//! Seat h246: a host that is turned off for a day and on again, in each of the ways a host can, while its own
//! records and the memory change; it prints what the first answers behind the return held. `offon-host <eidnara-host>
//! <scratch directory> [<way>...]` runs each way under a data root and a daemon of its own.

mod gw;
mod site;
mod tools;
mod world;

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use portable_contract::{
    BindAnswer, BindBody, BindReply, BindRequest, Candidate, Coverage, FindAnswer, FindBody,
    FindRequest, FindResult, MemoryContent, ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Reply,
};
use serde_json::{Value, json};

use gw::Gw;
use site::Site;
use world::{PRINCIPAL, Rec, candidates, host_store, memories, memory_of, put};

const WAYS: [&str; 11] = [
    "gateway-killed",
    "gateway-closed",
    "daemon-stopped",
    "daemon-restored",
    "daemon-restored-in-place",
    "other-root",
    "binding-ended",
    "no-read-offered",
    "version-1-bind",
    "host-switch",
    "memory-off-at-bind",
];

const ALL: [&str; 4] = ["memory", "host_records", "team", "proj"];

/// What a Find answered, in the host's words.
#[derive(Default)]
struct Found {
    reply: String,
    results: Vec<FindResult>,
    reports: BTreeMap<String, String>,
}

impl Found {
    fn brief(&self) -> Value {
        let named =
            |result: &FindResult| format!("{}:{}@{}", result.source, result.key, result.revision);
        json!({"reply": self.reply, "reports": self.reports,
               "results": self.results.iter().map(named).collect::<Vec<_>>()})
    }
}

fn coverage(coverage: &Coverage) -> String {
    match coverage {
        Coverage::Complete { freshness } => format!("complete/{freshness:?}").to_lowercase(),
        Coverage::Partial { gap, freshness } => {
            format!("partial({gap:?})/{freshness:?}").to_lowercase()
        }
        Coverage::Denied => "denied".to_owned(),
        Coverage::Unavailable => "unavailable".to_owned(),
        _ => "unknown".to_owned(),
    }
}

fn find(
    gw: &mut Gw,
    handle: &str,
    query: &str,
    sources: &[&str],
    limit: u32,
    offered: Option<Vec<Candidate>>,
) -> Found {
    find_within(gw, handle, query, sources, limit, offered, 5000)
}

#[allow(clippy::too_many_arguments)]
fn find_within(
    gw: &mut Gw,
    handle: &str,
    query: &str,
    sources: &[&str],
    limit: u32,
    offered: Option<Vec<Candidate>>,
    deadline_ms: u32,
) -> Found {
    let request = FindRequest {
        request_id: String::new(),
        handle: handle.to_owned(),
        query: query.to_owned(),
        sources: sources.iter().map(|source| (*source).to_owned()).collect(),
        limit,
        deadline_ms,
        candidates: offered,
    };
    match gw.client.find(request) {
        Reply::Answer(FindAnswer {
            body: FindBody::Found { results, sources },
            ..
        }) => Found {
            reply: "answer".to_owned(),
            results,
            reports: sources
                .into_iter()
                .map(|report| (report.source.clone(), coverage(&report.coverage)))
                .collect(),
        },
        Reply::Answer(FindAnswer {
            body: FindBody::Refused { refusal, .. },
            ..
        }) => Found {
            reply: format!("refused {refusal:?}"),
            ..Found::default()
        },
        Reply::Unavailable => Found {
            reply: "the client's own unavailable".to_owned(),
            ..Found::default()
        },
    }
}

/// A Read's word, and the content where it answered one.
fn read(
    gw: &mut Gw,
    handle: &str,
    source: &str,
    key: &str,
    revision: u64,
) -> (String, Option<MemoryContent>) {
    let request = ReadRequest {
        request_id: String::new(),
        handle: handle.to_owned(),
        source: source.to_owned(),
        key: key.to_owned(),
        revision,
        deadline_ms: 5000,
    };
    match gw.client.read(request) {
        Reply::Answer(ReadAnswer {
            body: ReadBody::Answered(outcome),
            ..
        }) => match outcome {
            ReadOutcome::Content { content, .. } => ("content".to_owned(), Some(content)),
            ReadOutcome::Changed { revision, .. } => {
                (format!("changed (revision {revision})"), None)
            }
            ReadOutcome::Missing => ("missing".to_owned(), None),
            ReadOutcome::Denied => ("denied".to_owned(), None),
            ReadOutcome::Unavailable => ("unavailable".to_owned(), None),
            _ => ("unknown".to_owned(), None),
        },
        Reply::Answer(ReadAnswer {
            body: ReadBody::Refused { refusal, .. },
            ..
        }) => (format!("refused {refusal:?}"), None),
        Reply::Unavailable => ("the client's own unavailable".to_owned(), None),
    }
}

/// A Bind of the workspace `ws-main` for the principal: what it answered in one line, the handle, and the name
/// that the answer gives the store's history, where it gives one.
fn bind(
    gw: &mut Gw,
    versions: &[u32],
    sources: &[&str],
    operations: &[&str],
) -> (String, Option<String>, Option<String>) {
    let request = BindRequest {
        request_id: String::new(),
        versions: versions.to_vec(),
        workspace: "ws-main".to_owned(),
        principal: PRINCIPAL.to_owned(),
        host_session: "h246-host".to_owned(),
        sources: sources.iter().map(|source| (*source).to_owned()).collect(),
        operations: operations.iter().map(|word| (*word).to_owned()).collect(),
        directory: None,
        existing_project: false,
    };
    match gw.client.bind(request, Duration::from_secs(60)) {
        BindReply::Answer(BindAnswer {
            body:
                BindBody::Bound {
                    version,
                    handle,
                    capabilities,
                    store,
                    ..
                },
            ..
        }) => {
            let served = capabilities.iter().map(|capability| {
                let words = capability
                    .operations
                    .iter()
                    .map(|word| format!("{word:?}").to_lowercase());
                format!(
                    "{}[{}]",
                    capability.source,
                    words.collect::<Vec<_>>().join(",")
                )
            });
            (
                format!(
                    "bound, version {version}, {}",
                    served.collect::<Vec<_>>().join(" ")
                ),
                Some(handle),
                store,
            )
        }
        BindReply::Answer(BindAnswer {
            body: BindBody::Refused { refusal, .. },
            ..
        }) => (format!("refused {refusal:?}"), None, None),
        BindReply::UnofferedVersion => ("a version the Bind did not offer".to_owned(), None, None),
        BindReply::NoAnswer => ("no answer".to_owned(), None, None),
        BindReply::Unavailable => ("the gateway had ended".to_owned(), None, None),
    }
}

/// The day's four finds, the same before the switch and behind the return.
fn finds(gw: &mut Gw, handle: &str, host: &[Rec]) -> BTreeMap<&'static str, Found> {
    let offered = || Some(candidates(host));
    BTreeMap::from([
        (
            "q1 lantern",
            find(gw, handle, "lantern", &ALL, 32, offered()),
        ),
        (
            "q2 harbor",
            find(
                gw,
                handle,
                "harbor",
                &["memory", "host_records"],
                10,
                offered(),
            ),
        ),
        (
            "q3 ferry",
            find(gw, handle, "ferry", &["host_records"], 32, offered()),
        ),
        (
            "q4 tide",
            find(gw, handle, "tide", &["memory", "team"], 32, None),
        ),
    ])
}

/// One entry of the selection the host keeps for later: the pair as a Find named it, and the text as it was read.
struct Kept {
    name: String,
    source: String,
    key: String,
    revision: u64,
    text: String,
}

/// Runs an operator's command until it prints `done`, at most twelve times: each printed state with its cause.
fn operator(site: &Site, act: &str, workspace: &str, key: Option<&str>) -> Vec<String> {
    let mut said = Vec::new();
    for _ in 0..12 {
        let (status, out, err) = site.operator(act, workspace, key);
        let state = site::word(&out, "state");
        let cause = site::word(&out, "cause")
            .map(|cause| format!(" ({cause})"))
            .unwrap_or_default();
        match state {
            Some(state) => said.push(format!("{state}{cause}")),
            None => said.push(format!(
                "status {status}: {}",
                err.lines().next().unwrap_or("")
            )),
        }
        if status == 0 {
            break;
        }
        std::thread::sleep(Duration::from_millis(1500));
    }
    said
}

/// How the first Find behind the return holds the record `key` of `source` that the host kept at `revision`.
fn find_cell(found: &Found, source: &str, key: &str, revision: u64) -> String {
    if found.reply != "answer" {
        return format!("gap: {}", found.reply);
    }
    let result = found
        .results
        .iter()
        .find(|result| result.source == source && result.key == key);
    match (result, found.reports.get(source)) {
        (Some(result), _) if result.revision == revision => {
            "present at the kept revision".to_owned()
        }
        (Some(result), _) => format!("present at revision {}", result.revision),
        (None, Some(report)) if report.starts_with("complete") => "absent".to_owned(),
        (None, Some(report)) => format!("gap: {report}"),
        (None, None) => "gap: no report".to_owned(),
    }
}

/// `cells` as counted words: `5 absent`, or `3 absent, 2 present at the kept revision`.
fn tally(cells: &[String]) -> String {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for cell in cells {
        *counts.entry(cell).or_default() += 1;
    }
    let said = counts.iter().map(|(cell, count)| format!("{count} {cell}"));
    said.collect::<Vec<_>>().join(", ")
}

fn copy_tree(from: &Path, to: &Path) {
    let copied = std::process::Command::new("cp")
        .arg("-a")
        .arg(from)
        .arg(to)
        .status();
    assert!(
        copied.expect("cp runs").success(),
        "cp -a {} {}",
        from.display(),
        to.display()
    );
}

/// One way of turning the integration off and on again, under a data root and a daemon of its own.
fn scenario(way: &str, bin: &Path, base: &Path) -> Value {
    let home = base.join(way);
    let site = Site::fresh(bin, &home);
    assert!(
        site.root.as_os_str().len() <= 84,
        "the data root's path is too long"
    );
    let mut report = json!({"way": way, "daemon": site.start()});
    let mut host = host_store();

    // Twenty memories by the product's own road, `eidnara-host gateway --seed`.
    let mut ids: BTreeMap<String, (&'static str, String, u64)> = BTreeMap::new();
    for memory in memories() {
        let seeded = site.seed(&put(&memory));
        let (id, revision) = seeded.unwrap_or_else(|said| panic!("{}: {said}", memory.name));
        ids.insert(memory.name.clone(), (memory.workspace, id, revision));
    }
    let name_of = |key: &str| {
        let named = ids.iter().find(|(_, (_, id, _))| id == key);
        named.map_or_else(|| key.to_owned(), |(name, _)| name.clone())
    };

    // The day: a Bind of version 2 with the two grants, four finds, and a selection kept for later.
    let log = home.join("gateway.log");
    let full = ["find", "read", "reach", "end"];
    let mut gw = Gw::start(&site, &log);
    let (bound, handle, left) = bind(&mut gw, &[1, 2], &ALL, &full);
    let mut handle = handle.unwrap_or_else(|| panic!("the day's Bind: {bound}"));
    let reached = gw.reach(&handle, &[("team", "ws-team"), ("proj", "ws-proj")]);
    let before = finds(&mut gw, &handle, &host);
    let mut kept = Vec::new();
    for result in &before["q1 lantern"].results {
        let text = if result.source == "host_records" {
            host.iter()
                .find(|record| record.key == result.key)
                .map(|record| record.text.clone())
        } else {
            let content = read(
                &mut gw,
                &handle,
                &result.source,
                &result.key,
                result.revision,
            )
            .1;
            content.map(|content| content.summary)
        };
        if let Some(text) = text {
            let (name, source, key) = (
                name_of(&result.key),
                result.source.clone(),
                result.key.clone(),
            );
            kept.push(Kept {
                name,
                source,
                key,
                revision: result.revision,
                text,
            });
        }
    }
    let briefs = |finds: &BTreeMap<&'static str, Found>| {
        let all = finds
            .iter()
            .map(|(query, found)| ((*query).to_owned(), found.brief()));
        all.collect::<BTreeMap<_, _>>()
    };
    report["before"] =
        json!({"bind": bound, "reach": reached, "kept": kept.len(), "finds": briefs(&before)});

    // Three writes decided before the switch: one stored in the workspace, one stored in the workspace that will
    // be deleted, and one whose first send is lost and never reaches the daemon.
    let write = |name: &str, workspace: &'static str| {
        let summary = format!("the {name} note pennant memword{name}");
        put(&world::Mem {
            name: name.to_owned(),
            workspace,
            summary,
            own: false,
        })
    };
    let (w_late, w_gone, w_lost) = (
        write("w-late", "ws-main"),
        write("w-gone", "ws-proj"),
        write("w-lost", "ws-proj"),
    );
    let first_late = site.seed(&w_late);
    let first_gone = site.seed(&w_gone);

    // The switch off.
    let mut off = json!({});
    let mut copy = None;
    match way {
        "gateway-closed" => off["the gateway's exit"] = json!(gw.close()),
        "daemon-stopped" | "daemon-restored" | "daemon-restored-in-place" => {
            off["stop"] = json!(site.stop());
            if way != "daemon-stopped" {
                // The README's way back: with the daemon stopped, copy `eidnara/context` whole.
                let to = home.join("context-copy");
                copy_tree(&site.root.join("eidnara/context"), &to);
                copy = Some(to);
            }
            off["start"] = json!(site.start());
        }
        "binding-ended" => {
            // A Find behind the day's Reads names the pairs again, so the client holds their text beside its results.
            let again = find(
                &mut gw,
                &handle,
                "lantern",
                &ALL,
                32,
                Some(candidates(&host)),
            );
            let named = again
                .results
                .iter()
                .find(|result| result.key == ids["m08"].1)
                .cloned();
            let holds = |gw: &Gw| {
                named
                    .as_ref()
                    .is_some_and(|result| gw.client.held(result).is_some())
            };
            off["the client holds m08's text ahead of the end"] = json!(holds(&gw));
            off["end"] = json!(gw.end(&handle, None));
            off["the client holds m08's text behind the end"] = json!(holds(&gw));
            off["a Bind behind the end"] = json!(bind(&mut gw, &[1, 2], &ALL, &full).0);
        }
        "host-switch" => {
            // A Find whose answer comes late: the gateway answers it at once, the line is kept back as on a slow
            // pipe, and the client gives the Find up at its deadline and grace.
            gw.hold();
            let given_up = find_within(
                &mut gw,
                &handle,
                "lantern",
                &ALL,
                32,
                Some(candidates(&host)),
                300,
            );
            off["a Find whose answer is kept back"] = json!(given_up.reply);
        }
        _ => gw.kill(),
    }

    // The world changes while the integration is off: five of the host's records deleted and five corrected.
    host.retain(|record| !("hr-01"..="hr-05").contains(&record.key.as_str()));
    for record in host
        .iter_mut()
        .filter(|record| ("hr-06"..="hr-10").contains(&record.key.as_str()))
    {
        record.revision = 2;
        record.text.push_str(" revised");
    }
    // Five memories corrected, one retired, one erased, and one workspace's memory deleted.
    let mut world = json!({});
    let mut corrections = Vec::new();
    for name in ["m03", "m04", "m05", "m06", "m07"] {
        let (workspace, key, revision) = ids[name].clone();
        let memory = memory_of(&format!(
            "the {name} rule lantern tide harbor amended memword{name}"
        ));
        let statement = json!({"workspace": workspace, "existing_project": false, "write": {"correct": {
            "predecessor": {"object_id": key, "revision": revision}, "memory": memory}}});
        corrections.push(format!(
            "{:?}",
            site.seed(&statement).map(|(_, revision)| revision)
        ));
    }
    world["corrections"] = json!(corrections);
    let (workspace, key, revision) = ids["m02"].clone();
    let retire = json!({"workspace": workspace, "existing_project": false,
        "write": {"retire": {"memory": {"object_id": key, "revision": revision}}}});
    world["retire m02"] = json!(format!(
        "{:?}",
        site.seed(&retire).map(|(_, revision)| revision)
    ));
    world["erase m01"] = json!(operator(
        &site,
        "erase-record",
        "ws-main",
        Some(&ids["m01"].1)
    ));
    world["delete ws-proj"] = json!(operator(&site, "delete-memory", "ws-proj", None));

    // What the way does behind the changes and ahead of the return.
    let mut back = site.clone();
    match way {
        "daemon-stopped" => {
            // A second stop and start behind the changes: what was deleted is asked for behind a restart.
            off["stop behind the changes"] = json!(site.stop());
            off["start behind the changes"] = json!(site.start());
        }
        "daemon-restored" => {
            off["stop behind the changes"] = json!(site.stop());
            let context = site.root.join("eidnara/context");
            std::fs::rename(&context, home.join("context-later"))
                .expect("the later context moves away");
            copy_tree(copy.as_deref().expect("the copy"), &context);
            off["start on the copy"] = json!(site.start());
        }
        "daemon-restored-in-place" => {
            // The copy is written over the files of the later `context`, which keep their inodes.
            off["stop behind the changes"] = json!(site.stop());
            let mut whole = copy.clone().expect("the copy").into_os_string();
            whole.push("/.");
            copy_tree(Path::new(&whole), &site.root.join("eidnara/context"));
            off["start on the copy"] = json!(site.start());
        }
        "other-root" => {
            // Behind the return the host's launch names another data root, which has a daemon of its own.
            back = Site::fresh(bin, &home.join("o"));
            off["the other root's daemon"] = json!(back.start());
            // The other store is in use: it holds a memory of a workspace that the host does not bind.
            let summary = "the e01 rule of another workspace".to_owned();
            let other = put(&world::Mem {
                name: "e01".to_owned(),
                workspace: "ws-else",
                summary,
                own: false,
            });
            off["a memory of another workspace seeded there"] = json!(back.seed(&other).is_ok());
        }
        "memory-off-at-bind" => {
            let directory = home.join("cfg/eidnara");
            std::fs::create_dir_all(&directory).expect("the configuration directory");
            let file = b"{ \"memory\": { \"enabled\": false } }\n";
            std::fs::write(directory.join("eidnara.jsonc"), file).expect("the user file");
        }
        _ => {}
    }
    report["off"] = off;
    report["world"] = world;

    // The return.
    let mut on = json!({});
    if way.starts_with("daemon-") {
        // The binding that stood through the daemon's stop is asked first.
        let first = find(
            &mut gw,
            &handle,
            "lantern",
            &ALL,
            32,
            Some(candidates(&host)),
        );
        on["the old binding's first find"] = first.brief();
        std::thread::sleep(Duration::from_millis(500));
        on["the old gateway's exit"] = json!(gw.exited());
        on["the client reports the end"] = json!(gw.client.take_end());
    }
    let mut back_named = "the binding stayed".to_owned();
    if way == "host-switch" {
        // The late answer arrives now, ahead of everything the host sends behind the return.
        on["late answer lines handed to the client"] = json!(gw.release());
        // The grant is taken back on the binding that stayed.
        on["end of the source team"] = json!(gw.end(&handle, Some("team")));
    } else {
        gw = Gw::start(&back, &log);
        let (versions, sources, operations): (&[u32], &[&str], &[&str]) = match way {
            "version-1-bind" => (&[1], &["memory", "host_records"], &["find", "read"]),
            "no-read-offered" => (
                &[1, 2],
                &["memory", "host_records", "proj"],
                &["find", "reach", "end"],
            ),
            _ => (&[1, 2], &["memory", "host_records", "proj"], &full),
        };
        let (bound, new, store) = bind(&mut gw, versions, sources, operations);
        handle = new.unwrap_or_else(|| panic!("the Bind behind the return: {bound}"));
        on["bind"] = json!(bound);
        // The host compares the name of the store's history with the one it kept from the day's Bind.
        back_named = match (&left, &store) {
            (None, None) => "no name at either Bind",
            (Some(_), None) => "no name, where the day's Bind gave one",
            (None, Some(_)) => "a name, where the day's Bind gave none",
            (Some(left), Some(store)) if left == store => "the name of the day's Bind",
            (Some(_), Some(_)) => "another name than the day's Bind gave",
        }
        .to_owned();
        if way != "version-1-bind" {
            on["reach"] = json!(gw.reach(&handle, &[("proj", "ws-proj")]));
        } else {
            // The binding of version 1 takes none of what the day's binding of version 2 had.
            on["a reach on the binding of version 1"] =
                json!(gw.reach(&handle, &[("proj", "ws-proj")]));
        }
    }
    on["the store's history"] = json!(back_named);

    // The same finds. The first answer is kept; where a store was not ready, they are sent again for ten seconds.
    let unsettled = |finds: &BTreeMap<&'static str, Found>| {
        let unavailable =
            |found: &Found| found.reports.values().any(|report| report == "unavailable");
        finds
            .values()
            .any(|found| found.reply != "answer" || unavailable(found))
    };
    let mut after = finds(&mut gw, &handle, &host);
    on["the first q1"] = after["q1 lantern"].brief();
    let mut tries = 1;
    while tries < 40 && unsettled(&after) {
        std::thread::sleep(Duration::from_millis(250));
        after = finds(&mut gw, &handle, &host);
        tries += 1;
    }
    on["tries until settled"] = json!(tries);
    on["finds"] = json!(briefs(&after));

    // The kept selection: each memory's pair is read again, and each of the host's records is reread in its store.
    let q1 = &after["q1 lantern"];
    let mut rows = Vec::new();
    for entry in &kept {
        let found = find_cell(q1, &entry.source, &entry.key, entry.revision);
        let (reread, held) = if entry.source == "host_records" {
            let reread = match host.iter().find(|record| record.key == entry.key) {
                None => "deleted in the host's store".to_owned(),
                Some(record) if record.revision != entry.revision => {
                    format!("changed (revision {})", record.revision)
                }
                Some(_) => "same".to_owned(),
            };
            (reread, false)
        } else {
            let named = q1
                .results
                .iter()
                .filter(|result| result.source == entry.source && result.key == entry.key);
            let held = named
                .filter_map(|result| gw.client.held(result))
                .any(|held| held.content.summary == entry.text);
            (
                read(&mut gw, &handle, &entry.source, &entry.key, entry.revision).0,
                held,
            )
        };
        rows.push(json!({"name": entry.name, "source": entry.source, "find": found, "read": reread, "held": held,
            "tool find": "not asked", "tool read": "not asked"}));
    }

    // The third road: the gateway's tool mode, launched behind the return for the same workspace and principal. Its
    // caller is shown no answer of the launch's Bind. It reaches `memory` alone, so the aliases' records are not asked.
    let versions: &[u32] = if way == "version-1-bind" {
        &[1]
    } else {
        &[1, 2]
    };
    let launch = json!({"request_id": "launch", "versions": versions, "workspace": "ws-main", "principal": PRINCIPAL,
        "host_session": "h246-tools", "sources": ["memory"], "operations": ["find", "read"]});
    match tools::Tools::launch(&back, &launch, &log) {
        Some(mut server) => {
            let found = server.find("lantern", 32);
            on["the tool mode's find"] = json!({"reports": found["sources"],
                "results": found["results"].as_array().map_or(0, Vec::len)});
            for (entry, row) in kept
                .iter()
                .zip(rows.iter_mut())
                .filter(|(entry, _)| entry.source == "memory")
            {
                row["tool find"] = json!(tools::find_cell(&found, &entry.key, entry.revision));
                row["tool read"] =
                    json!(tools::read_cell(&server.read(&entry.key, entry.revision)));
            }
        }
        None => on["the tool mode"] = json!("the launch did not bind"),
    }

    // The writes, sent again behind the return in the environment that the host has then.
    let again_late = back.seed(&w_late);
    let again_gone = back.seed(&w_gone);
    let sent_lost = back.seed(&w_lost);
    let pennant = find(&mut gw, &handle, "pennant", &["memory", "proj"], 32, None);
    let stored = |found: &Found, source: &str| {
        found
            .results
            .iter()
            .filter(|result| result.source == source)
            .count()
    };
    let mut elsewhere = 0;
    if way == "other-root" {
        // The store that the host left still stands under its own root: count the write there too.
        let mut earlier = Gw::start(&site, &log);
        if let (_, Some(handle), _) = bind(&mut earlier, &[1, 2], &["memory"], &["find", "read"]) {
            elsewhere = stored(
                &find(&mut earlier, &handle, "pennant", &["memory"], 32, None),
                "memory",
            );
        }
    }
    let said = |seeded: &Result<(String, u64), String>| match seeded {
        Ok((id, revision)) => format!("{}@{revision}", name_of(id)),
        Err(said) => said.clone(),
    };
    report["writes"] = json!({
        "w-late first": said(&first_late), "w-late again": said(&again_late),
        "w-late is the same pair": first_late.is_ok() && first_late == again_late,
        "w-late stored here": stored(&pennant, "memory"), "w-late stored in the store the host left": elsewhere,
        "w-gone first": said(&first_gone), "w-gone again": said(&again_gone),
        "w-lost first send behind the delete": said(&sent_lost), "stored in the deleted workspace": stored(&pennant, "proj"),
        "find pennant": pennant.brief(),
    });

    // The table's cells and the four counts.
    let of = |names: &[&str]| {
        let named = rows
            .iter()
            .filter(|row| names.contains(&row["name"].as_str().unwrap_or("")));
        named.cloned().collect::<Vec<Value>>()
    };
    let words = |rows: &[Value], member: &str| {
        let cells = rows
            .iter()
            .map(|row| row[member].as_str().unwrap_or("").to_owned());
        tally(&cells.collect::<Vec<_>>())
    };
    let count = |rows: &[Value], member: &str, test: &dyn Fn(&str) -> bool| {
        rows.iter()
            .filter(|row| test(row[member].as_str().unwrap_or("")))
            .count()
    };
    let mut cells = Vec::new();
    let (mut deleted, mut corrected, mut standing) = (Vec::new(), Vec::new(), Vec::new());
    for (position, (group, names)) in GROUPS.iter().enumerate() {
        let rows = of(names);
        cells.push(json!({"records": group, "kept": rows.len(), "find": words(&rows, "find"), "read": words(&rows, "read"),
            "tool find": words(&rows, "tool find"), "tool read": words(&rows, "tool read")}));
        match position {
            0..=3 => deleted.extend(rows),
            4 | 5 => corrected.extend(rows),
            6 => {}
            _ => standing.extend(rows),
        }
    }
    let memories_kept: Vec<Value> = rows
        .iter()
        .filter(|row| row["source"] != "host_records")
        .cloned()
        .collect();
    let held = |rows: &[Value]| rows.iter().filter(|row| row["held"] == true).count();
    let present = |cell: &str| cell.starts_with("present");
    let twice = (stored(&pennant, "memory") + elsewhere).saturating_sub(1);
    standing.extend(corrected.iter().cloned());
    report["on"] = on;
    report["rows"] = json!(rows);
    report["cells"] = json!(cells);
    report["kept selection"] = json!(words(&memories_kept, "read"));
    report["counts"] = json!({
        "deleted records still answered": {"find": count(&deleted, "find", &present),
            "read": count(&deleted, "read", &|cell| cell == "content"), "held by the client": held(&deleted),
            "tool mode find": count(&deleted, "tool find", &present),
            "tool mode read": count(&deleted, "tool read", &|cell| cell == "content")},
        "corrected records in their old form with no mark": {
            "find": count(&corrected, "find", &|cell| cell == "present at the kept revision"),
            "read": count(&corrected, "read", &|cell| cell == "content" || cell == "same"),
            "held by the client": held(&corrected),
            "tool mode find": count(&corrected, "tool find", &|cell| cell == "present at the kept revision"),
            "tool mode read": count(&corrected, "tool read", &|cell| cell == "content")},
        "writes stored twice": twice,
        "whole answers over a gap": {"find": count(&standing, "find", &|cell| cell == "absent"),
            "read": count(&standing, "read", &|cell| cell == "missing"),
            "tool mode find": count(&standing, "tool find", &|cell| cell == "absent"),
            "tool mode read": count(&standing, "tool read", &|cell| cell == "missing")},
        "the Bind behind the return said that the store is not the one the host left":
            back_named.starts_with("another name") || back_named.starts_with("no name, where"),
    });
    drop(gw);
    report["stop"] = json!(site.stop());
    if way == "other-root" {
        report["stop of the other root"] = json!(back.stop());
    }
    report
}

const GROUPS: [(&str, &[&str]); 9] = [
    (
        "5 of the host's records, deleted",
        &["hr-01", "hr-02", "hr-03", "hr-04", "hr-05"],
    ),
    ("memory m01, erased", &["m01"]),
    ("memory m02, retired", &["m02"]),
    ("memory j01, its workspace's memory deleted", &["j01"]),
    (
        "5 of the host's records, corrected",
        &["hr-06", "hr-07", "hr-08", "hr-09", "hr-10"],
    ),
    (
        "5 memories, corrected",
        &["m03", "m04", "m05", "m06", "m07"],
    ),
    ("memory t01 of the grant taken back", &["t01"]),
    (
        "4 memories that nothing touched",
        &["m08", "m09", "m10", "o01"],
    ),
    (
        "5 of the host's records that nothing touched",
        &["hr-11", "hr-12", "hr-13", "hr-14", "hr-15"],
    ),
];

/// The report of one way as Markdown.
fn section(report: &Value) -> String {
    let text = |value: &Value| {
        value
            .as_str()
            .map_or_else(|| value.to_string(), str::to_owned)
    };
    let mut said = format!("### {}\n\n", text(&report["way"]));
    for (member, value) in report["off"].as_object().into_iter().flatten() {
        said.push_str(&format!("- off, {member}: {}\n", text(value)));
    }
    for (member, value) in report["on"].as_object().into_iter().flatten() {
        if member != "finds" && member != "the first q1" {
            said.push_str(&format!("- on, {member}: {}\n", text(value)));
        }
    }
    said.push_str(&format!(
        "- on, the first q1's reports: {}\n\n",
        report["on"]["the first q1"]["reports"]
    ));
    said.push_str("| records | the first Find behind the return | the kept pair read again, or the host's own reread | the tool mode's `memory_find` | the tool mode's `memory_read` of the kept pair |\n| --- | --- | --- | --- | --- |\n");
    for cell in report["cells"].as_array().into_iter().flatten() {
        said.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            text(&cell["records"]),
            text(&cell["find"]),
            text(&cell["read"]),
            text(&cell["tool find"]),
            text(&cell["tool read"])
        ));
    }
    said.push_str(&format!(
        "\n- kept selection, the memories' pairs read again: {}\n",
        text(&report["kept selection"])
    ));
    let writes = &report["writes"];
    said.push_str(&format!(
        "- write `w-late`: first {}, again {}, stored here {} and in the store the host left {}\n",
        text(&writes["w-late first"]),
        text(&writes["w-late again"]),
        writes["w-late stored here"],
        writes["w-late stored in the store the host left"]
    ));
    said.push_str(&format!(
        "- write `w-gone` into the deleted workspace, sent again: {}\n",
        text(&writes["w-gone again"])
    ));
    said.push_str(&format!(
        "- write `w-lost`, first sent behind the delete: {}, stored in the deleted workspace {}\n",
        text(&writes["w-lost first send behind the delete"]),
        writes["stored in the deleted workspace"]
    ));
    said.push_str(&format!("- counts: {}\n\n", report["counts"]));
    said
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [bin, base, ways @ ..] = args.as_slice() else {
        eprintln!("usage: offon-host <eidnara-host> <scratch directory> [<way>...]");
        std::process::exit(2);
    };
    let ways: Vec<&str> = if ways.is_empty() {
        WAYS.to_vec()
    } else {
        ways.iter().map(String::as_str).collect()
    };
    for way in ways {
        let report = scenario(way, Path::new(bin), Path::new(base));
        let file = Path::new(base).join(format!("{way}.json"));
        std::fs::write(file, serde_json::to_string_pretty(&report).expect("JSON"))
            .expect("the report's file");
        print!("{}", section(&report));
    }
}
