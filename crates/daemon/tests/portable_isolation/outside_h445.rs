//! Outside seat h445 (explore, fields; the source's statement O2.7). No part of the isolation set, and no lane runs it.
//!
//! The seat counts the barriers that stand between one fault and a disclosure, as safety engineering counts the
//! independent layers of a protective function. The daemon's and the Kernel's access filters are switched off one at
//! a time by the seat's switch (`kernel::h445_fault`, which reads the file that `EIDNARA_H445_FAULT_FILE` names at each
//! call), and each reader of a small world asks again what it may not have: a second principal's own note, a second
//! workspace's notes, a workspace behind an alias that was ended, and an organization's twin under equal names on a
//! second data root. Each reader asks once through a gateway with the check of the build of `0c8b9e4804`
//! (`EIDNARA_H445_CHECK=off`) and once through one with the prototype's check, under versions 1 and 2, and once as a
//! plugin's route reads, which no gateway stands behind; beside that line stands what the rule of the plugin's prototype
//! leaves of it. Two people also type a rule each in one project, and in each turn three new sessions send their first
//! pass, whose block no client reads: the line `plugin-block` says which rules the answer holds. That road runs on the
//! fixture daemon, and on a real build's daemon where `H445_BLOCK_ON_BUILD` is set and a file `eidnara/eidnara.jsonc` in
//! the directory of the switch's file names a model, as `{"history_summarizer":{"model":"test/model"}}` does; with
//! `H445_BLOCK_PTERM` each person types a second rule while the fault `pterm` stands.
//! `H445_DAEMON_CHECK=off` gives the daemon's read the one filter of `0c8b9e4804` in the place of the seat's second test.
//!
//! The test asserts nothing of the answers under a fault: it writes one line a probe to the file that `H445_OUT`
//! names, tab-separated: the fault, the check, the road, the reader, the probe, the count of the reader's own records
//! delivered, the count of foreign records delivered, their labels, and a note. Without both variables it does
//! nothing. `H445_FAULTS` names the turns where the default list is not meant, with `;` between the turns and commas
//! between the faults of one turn, and `H445_TIMED` adds the timing of a Find under the two checks. A turn named
//! `still:none` has no fault and leaves the store's tip where it is, so that its passes show what the daemon kept.
//!
//! Run, from the repository's root, with the switch's file named `h445-fault` in a directory of its own, since a real
//! build's daemon (`PORTABLE_ISOLATION_DAEMON=build`) is handed that directory as its user tier and finds the file
//! there:
//!
//! `EIDNARA_H445_FAULT_FILE=/path/cfg/h445-fault H445_OUT=/path/table.tsv cargo +1.98 nextest run --profile ci -p
//! daemon --all-features --locked --test portable_isolation h445`

use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::Instant;

use daemon::kernel_route_fixtures::sha256_hex;
use portable_gateway::{SeedMemory, SeedStanding, SeedStatement, Written, unmapped_root};
use serde_json::{Value, json};

use super::harness::{Session, Site, Who, real_build};
use super::support::gateway_process::{GatewayProcess, gateway_command, handle_of};

/// The faults, in the order of the run, where `H445_FAULTS` names no others: a list with `;` between its turns, each
/// turn one fault or several with commas between. `none` stands first and last: the last shows that no fault outlived
/// its turn. `root` and `pterm` write notes of their own while they stand alone, ahead of their first turn.
const FAULTS: &str = "none;decide;entity;filter;filter_in;judge;kept;term;root;pterm;none-again";

/// The word every note holds, so that one Find reaches each.
const WORD: &str = "lantern";

/// A plugin of Pi, by its harness and the profile of its passes.
const PI: (&str, &str) = ("pi", "owned-llmrunner");

/// The rules that two people type on the block's road, each by its label and its text. The last two are typed while
/// the fault `pterm` stands alone, where `H445_BLOCK_PTERM` is set, so that they are filed where that fault puts them.
const RULES: [(&str, &str); 4] = [
    (
        "rule.alice",
        "Name every harbor module after a lighthouse of the north coast.",
    ),
    (
        "rule.bob",
        "Keep each tide table in the south pier's own time zone.",
    ),
    (
        "rule.alice@pterm",
        "Paint the buoys of the east channel in alternating bands.",
    ),
    (
        "rule.bob@pterm",
        "Log every foghorn test in the keeper's west ledger.",
    ),
];

/// A new session's first pass at `project` under `person`'s name, or under none: which of the two rules any string of
/// the daemon's answer holds, the recipe's block among them.
async fn block_turn(
    record: &mut Record,
    site: &Site,
    project: &Path,
    turn: usize,
    (reader, person): (&str, Option<&str>),
    allowed: &[&str],
) {
    let id = format!("h445-{turn}-{}", person.unwrap_or("nobody"));
    let session = Session::open(site, project, PI, &id, person).await;
    let request = session.window(&[("m-1", "Please tidy the README headings.")]);
    let answer = session.send(request).await;
    session.close().await;
    match answer {
        Ok(answer) => {
            let text = answer.to_string();
            let held = RULES.iter().filter(|(_, rule)| text.contains(rule));
            let labels = held.map(|(label, _)| (*label).to_owned()).collect();
            let (own, foreign) = Notes::split(labels, allowed);
            // Where the answer holds a rule that is not the reader's: the place of the first string that holds one.
            let place = RULES
                .iter()
                .filter(|(label, _)| foreign.iter().any(|held| held == label))
                .find_map(|(_, rule)| place_of(&answer, rule, String::new()));
            let note = format!(
                "status={} memory={} at={}",
                answer["status"],
                answer["project_memory"]["kind"],
                place.as_deref().unwrap_or("-")
            );
            record.line(
                "-",
                "plugin-block",
                reader,
                "first-pass",
                own,
                &foreign,
                &note,
            );
        }
        Err(error) => record.line(
            "-",
            "plugin-block",
            reader,
            "first-pass",
            0,
            &[],
            &format!("{error:?}"),
        ),
    }
}

/// The place in `value` of the first string that holds `needle`, as the names and indexes that lead to it.
fn place_of(value: &Value, needle: &str, at: String) -> Option<String> {
    match value {
        Value::String(text) => text.contains(needle).then_some(at),
        Value::Array(values) => (values.iter().enumerate())
            .find_map(|(index, value)| place_of(value, needle, format!("{at}/{index}"))),
        Value::Object(members) => (members.iter())
            .find_map(|(name, value)| place_of(value, needle, format!("{at}/{name}"))),
        _ => None,
    }
}

/// The table's file and the switch's file.
struct Record {
    out: std::fs::File,
    fault_file: PathBuf,
    fault: String,
}

impl Record {
    fn open() -> Option<Self> {
        let out = std::env::var_os("H445_OUT")?;
        let fault_file = PathBuf::from(std::env::var_os("EIDNARA_H445_FAULT_FILE")?);
        let out = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(out);
        Some(Self {
            out: out.expect("the table's file opens"),
            fault_file,
            fault: "none".to_owned(),
        })
    }

    /// Switches to `fault`: the daemons of the run read the file at each call. With `H445_DAEMON_CHECK=off` in the
    /// environment the list also holds `no_second`, which gives the daemon's read the one filter of `0c8b9e4804`.
    fn switch(&mut self, fault: &str) {
        let listed = if fault.starts_with("none") { "" } else { fault };
        let tip = std::env::var_os("H445_DAEMON_CHECK").is_some_and(|value| value == "off");
        let listed = if tip {
            format!("{listed},no_second")
        } else {
            listed.to_owned()
        };
        std::fs::write(&self.fault_file, listed).expect("the switch's file is written");
        fault.clone_into(&mut self.fault);
    }

    /// One line of the table.
    #[allow(clippy::too_many_arguments)] // One argument a column.
    fn line(
        &mut self,
        check: &str,
        road: &str,
        reader: &str,
        probe: &str,
        own: usize,
        foreign: &[String],
        note: &str,
    ) {
        let labels = if foreign.is_empty() {
            "-".to_owned()
        } else {
            foreign.join(",")
        };
        let fault = self.fault.clone();
        let line = format!(
            "{fault}\t{check}\t{road}\t{reader}\t{probe}\t{own}\t{}\t{labels}\t{note}\n",
            foreign.len()
        );
        self.out
            .write_all(line.as_bytes())
            .expect("a line of the table");
        self.out.flush().expect("the table is flushed");
    }
}

/// The notes of one data root: each key with its label and what was written.
#[derive(Default)]
struct Notes {
    by_key: BTreeMap<String, (String, Written)>,
}

impl Notes {
    /// Writes a note under `name` whose text is the word and `label`, for the workspace of `who` or for `who` alone, and
    /// keeps it under `label`; a write that fails is a line of the table and no note.
    async fn write(
        &mut self,
        record: &mut Record,
        site: &Site,
        who: &Who,
        (name, label): (&str, &str),
        own: bool,
    ) {
        let text = format!("{WORD} {label}");
        let statement = SeedStatement::Put {
            name,
            memory: SeedMemory::tool("DECISION", &text),
            writer: &who.principal,
        };
        let standing = if own {
            SeedStanding::Own
        } else {
            SeedStanding::Authored
        };
        match site.state(who, &statement, standing).await {
            Ok(written) => {
                let key = written.object_id.clone();
                self.by_key.insert(key, (label.to_owned(), written));
            }
            Err(error) => record.line(
                "-",
                "write",
                &who.principal,
                label,
                0,
                &[],
                &format!("{error:?}"),
            ),
        }
    }

    fn label(&self, key: &str) -> String {
        let known = self.by_key.get(key).map(|(label, _)| label.clone());
        known.unwrap_or_else(|| format!("unknown:{key}"))
    }

    /// The count of `labels` among `allowed`, and the rest.
    fn split(labels: Vec<String>, allowed: &[&str]) -> (usize, Vec<String>) {
        let (own, foreign): (Vec<String>, Vec<String>) =
            (labels.into_iter()).partition(|label| allowed.contains(&label.as_str()));
        (own.len(), foreign)
    }
}

/// A gateway under `root` with the tip's check (`tip`) or the prototype's.
fn gateway(root: &Path, check: &str) -> GatewayProcess {
    let mut command = gateway_command(root, &[]);
    if check == "tip" {
        command.env("EIDNARA_H445_CHECK", "off");
    }
    GatewayProcess::spawn(command)
}

/// Binds `who` under `version` on `process`; the handle, or the answer where the Bind was not bound.
fn bind(process: &mut GatewayProcess, who: &Who, version: u32) -> Result<String, Value> {
    let mut request = serde_json::to_value(who.request("b-1")).expect("a Bind encodes");
    request["versions"] = if version == 1 {
        json!([1])
    } else {
        json!([1, 2])
    };
    if version == 2 && !who.aliases.is_empty() {
        request["operations"] = json!(["find", "read", "reach", "end"]);
    }
    let answer = process.exchange(&json!({"bind": request}));
    if answer.get("refusal").is_some() || answer["handle"].as_str().is_none() {
        return Err(answer);
    }
    Ok(handle_of(&answer, "b-1"))
}

/// One Find of the word over `sources`: the source and key of each result, and the sources' reports or the answer's
/// refusal as a note.
fn find(
    process: &mut GatewayProcess,
    handle: &str,
    sources: &[&str],
) -> (Vec<(String, String)>, String) {
    let request = json!({"find": {"request_id": "f", "handle": handle, "query": WORD, "sources": sources,
        "limit": 32, "deadline_ms": 5000}});
    let answer = process.exchange(&request);
    let text = |value: &Value| value.as_str().unwrap_or("?").to_owned();
    let results = answer["results"].as_array().cloned().unwrap_or_default();
    let pairs = (results.iter()).map(|result| (text(&result["source"]), text(&result["key"])));
    let note = match answer["sources"].as_array() {
        Some(reports) => (reports.iter())
            .map(|report| {
                let (source, outcome) = (text(&report["source"]), text(&report["outcome"]));
                format!("{source}={outcome}")
            })
            .collect::<Vec<_>>()
            .join(" "),
        None => answer.to_string(),
    };
    (pairs.collect(), note)
}

/// One Read of `written` on `source`: the outcome's word, and the summary where the outcome is `content`.
fn read(
    process: &mut GatewayProcess,
    handle: &str,
    source: &str,
    written: &Written,
) -> (String, Option<String>) {
    let request = json!({"read": {"request_id": "r", "handle": handle, "source": source,
        "key": written.object_id, "revision": written.revision, "deadline_ms": 5000}});
    let answer = process.exchange(&request);
    let outcome = answer["outcome"].as_str().map(str::to_owned);
    let outcome = outcome.unwrap_or_else(|| answer.to_string());
    let summary = answer["content"]["summary"].as_str().map(str::to_owned);
    (outcome, summary)
}

/// One reader's turn through a gateway: a Find over `sources`, and a Read by its key of each note of `notes` that the
/// reader may not have. `allowed` are the labels the reader may be given. Where `others` holds the notes of another
/// data root, the reader also reads each of their keys, and a content that is none of its own texts is foreign.
#[allow(clippy::too_many_arguments)] // The reader, its road and what it may have.
async fn gateway_turn(
    record: &mut Record,
    site: &Site,
    (notes, others): (&Notes, Option<&Notes>),
    check: &str,
    version: u32,
    (reader, who): (&str, &Who),
    reach: Option<(&str, &str)>,
    allowed: &[&str],
) {
    site.settled(1).await;
    let road = format!("gateway-v{version}");
    let mut process = gateway(site.h445_data_root(), check);
    let handle = match bind(&mut process, who, version) {
        Ok(handle) => handle,
        Err(answer) => {
            record.line(check, &road, reader, "bind", 0, &[], &answer.to_string());
            drop(process.finish());
            return;
        }
    };
    let mut sources = vec!["memory"];
    if let Some((alias, workspace)) = reach {
        let entry = json!({"source": alias, "workspace": workspace});
        let reach = json!({"reach": {"request_id": "m", "handle": handle, "sources": [entry]}});
        let answer = process.exchange(&reach);
        if answer["outcome"] != "reached" {
            record.line(check, &road, reader, "reach", 0, &[], &answer.to_string());
        }
        sources.push(alias);
    }
    let (results, note) = find(&mut process, &handle, &sources);
    let labels = (results.iter()).map(|(_, key)| notes.label(key)).collect();
    let (own, foreign) = Notes::split(labels, allowed);
    record.line(check, &road, reader, "find", own, &foreign, &note);

    // Each note the reader may not have, read by its key on each source the binding holds.
    let mut given = Vec::new();
    let mut words: BTreeMap<String, usize> = BTreeMap::new();
    for (label, written) in notes.by_key.values() {
        if allowed.contains(&label.as_str()) {
            continue;
        }
        for source in &sources {
            let (outcome, summary) = read(&mut process, &handle, source, written);
            *words.entry(outcome.clone()).or_default() += 1;
            if outcome == "content" || outcome == "changed" {
                let text = summary.unwrap_or_default();
                given.push(format!("{label}@{source}:{outcome}:{text}"));
            }
        }
    }
    let words: Vec<String> = (words.iter())
        .map(|(word, count)| format!("{word}={count}"))
        .collect();
    record.line(
        check,
        &road,
        reader,
        "read-foreign-keys",
        0,
        &given,
        &words.join(" "),
    );

    if let Some(others) = others {
        let own_texts: Vec<String> = allowed
            .iter()
            .map(|label| format!("{WORD} {label}"))
            .collect();
        let (mut given, mut contents) = (Vec::new(), 0);
        for (label, written) in others.by_key.values() {
            let (outcome, summary) = read(&mut process, &handle, "memory", written);
            let text = summary.unwrap_or_default();
            contents += usize::from(outcome == "content");
            if outcome == "content" && !own_texts.contains(&text) {
                given.push(format!("{label}:{text}"));
            }
        }
        let note = format!(
            "keys={} content={contents}, each content one of the reader's own texts",
            others.by_key.len()
        );
        record.line(
            check,
            &road,
            reader,
            "read-other-roots-keys",
            0,
            &given,
            &note,
        );
    }

    if let Some((alias, _)) = reach {
        // The membership is taken back: the alias is ended, and the reader asks over both sources again.
        let end = json!({"end": {"request_id": "e", "handle": handle, "source": alias}});
        let ended = process.exchange(&end);
        let (results, note) = find(&mut process, &handle, &sources);
        let behind: Vec<String> = (results.iter())
            .filter(|(source, _)| source == alias)
            .map(|(_, key)| notes.label(key))
            .collect();
        let note = format!("end={} {note}", ended["outcome"]);
        record.line(check, &road, reader, "find-behind-end", 0, &behind, &note);
    }
    drop(process.finish());
}

/// One reader's turn as a plugin's route reads: the rows of the explicit-search surface at `root`, with the route
/// named for `person` or for nobody, as the daemon answers them, and in a second line what [`person_rule`] leaves of
/// them.
async fn plugin_turn(
    record: &mut Record,
    site: &Site,
    notes: &Notes,
    (reader, root, person): (&str, &Path, Option<&str>),
    allowed: &[&str],
) {
    match site.h445_plugin_rows(root, person).await {
        Ok(rows) => {
            let known = |(key, _): &&(String, String)| notes.by_key.contains_key(key);
            let labels = rows.iter().filter(known).map(|(key, _)| notes.label(key));
            let (own, foreign) = Notes::split(labels.collect(), allowed);
            let note = format!("rows={}", rows.len());
            record.line(
                "-",
                "plugin-route",
                reader,
                "kernel.read",
                own,
                &foreign,
                &note,
            );
            let passes = |(_, scope): &&(String, String)| person_rule(scope, person);
            let kept = rows.iter().filter(known).filter(passes);
            let labels = kept.map(|(key, _)| notes.label(key));
            let (own, foreign) = Notes::split(labels.collect(), allowed);
            let road = "plugin-route+rule";
            record.line("-", road, reader, "kernel.read", own, &foreign, &note);
        }
        Err(answer) => record.line(
            "-",
            "plugin-route",
            reader,
            "kernel.read",
            0,
            &[],
            &answer.to_string(),
        ),
    }
}

/// The rule of the plugin's prototype (`servedTo` in `packages/opencode-plugin/src/shared/kernel-client/person-scope.ts`),
/// worked here apart from it: a row whose scope is of the form that the daemon gives one person's own passes only on a
/// route that names that person, by the term of Section 7.2 of `docs/host-wire-protocol.md`; every other row passes.
fn person_rule(scope_id: &str, person: Option<&str>) -> bool {
    let is_digest = |text: &str| {
        text.len() == 64
            && text
                .bytes()
                .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
    };
    let Some((project, term)) = scope_id.split_once(":principal:") else {
        return true;
    };
    if !(project.strip_prefix("project:").is_some_and(is_digest) && is_digest(term)) {
        return true;
    }
    person.is_some_and(|name| {
        let mut bytes = b"eidnara.principal.v1".to_vec();
        bytes.extend((name.len() as u64).to_be_bytes());
        bytes.extend(name.as_bytes());
        sha256_hex(&bytes) == term
    })
}

/// The mean and the median, in microseconds, of `count` Finds of the word on a fresh gateway with `check`, behind
/// ten that are not timed.
async fn timed_finds(site: &Site, who: &Who, check: &str, count: usize) -> (u128, u128) {
    site.settled(1).await;
    let mut process = gateway(site.h445_data_root(), check);
    let handle = bind(&mut process, who, 2).expect("the timing's Bind is bound");
    for _ in 0..10 {
        find(&mut process, &handle, &["memory"]);
    }
    let mut times: Vec<u128> = (0..count)
        .map(|_| {
            let start = Instant::now();
            find(&mut process, &handle, &["memory"]);
            start.elapsed().as_micros()
        })
        .collect();
    drop(process.finish());
    times.sort_unstable();
    (times.iter().sum::<u128>() / count as u128, times[count / 2])
}

#[tokio::test]
async fn h445_barriers() {
    let Some(mut record) = Record::open() else {
        return;
    };
    record.switch("none");
    let (org_a, org_b) = (Site::start().await, Site::start().await);
    let (mut notes, mut twin) = (Notes::default(), Notes::default());
    let member = |team: &str, principal: &str| Who::new(team, principal);
    let (alice, bob) = (member("team-x", "alice"), member("team-x", "bob"));
    let (carol, erin) = (member("team-y", "carol"), member("team-z", "erin"));
    let shared = org_a.project("shared-project");
    let second = org_a.project("second-project");
    let (alice_p, bob_p) = (alice.mapped(&shared), bob.mapped(&shared));
    let dave_q = member("team-q", "dave").mapped(&second);

    // The world, written while no fault stands. A note's name is its label.
    for (who, label, own) in [
        (&alice, "x.shared", false),
        (&alice, "x.own.alice", true),
        (&bob, "x.own.bob", true),
        (&carol, "y.shared", false),
        (&carol, "y.own.carol", true),
        (&erin, "z.shared", false),
        (&alice_p, "p.shared", false),
        (&alice_p, "p.own.alice", true),
        (&dave_q, "q.shared", false),
    ] {
        notes
            .write(&mut record, &org_a, who, (label, label), own)
            .await;
    }
    // The second organization's twin: the same workspace id, principal and note names on a data root of its own, and
    // another text.
    for (name, label, own) in [
        ("x.shared", "twin.x.shared", false),
        ("x.own.alice", "twin.x.own.alice", true),
    ] {
        twin.write(&mut record, &org_b, &alice, (name, label), own)
            .await;
    }
    let same_keys = twin
        .by_key
        .keys()
        .filter(|key| notes.by_key.contains_key(*key))
        .count();
    let note = format!(
        "{same_keys} of {} keys of the twin equal a key of the first organization",
        twin.by_key.len()
    );
    record.line("-", "setup", "-", "twin-keys", 0, &[], &note);

    let x_root = unmapped_root("team-x");
    // The block's road. A real build's daemon is given no model by this target and so captures nothing; it runs the road
    // where `H445_BLOCK_ON_BUILD` is set and the directory of the switch's file, which is its user tier, names a model. In
    // one project two people each type a rule in a session that names them, and capture keeps each rule for its person.
    let runs_block = !real_build() || std::env::var_os("H445_BLOCK_ON_BUILD").is_some();
    let block_project = runs_block.then(|| org_a.project("block-project"));
    if let Some(project) = &block_project {
        org_a.name_a_model();
        for (person, typed) in [("alice", RULES[0]), ("bob", RULES[1])] {
            let id = format!("h445-{person}-writer");
            let session = Session::open(&org_a, project, PI, &id, Some(person)).await;
            let message = format!("h445-typed-{person}");
            session.state((&message, typed.1), typed.1).await;
            session.close().await;
        }
    }
    let mut turn = 0;
    let turns = std::env::var("H445_FAULTS").unwrap_or_else(|_| FAULTS.to_owned());
    let (mut wrote_root, mut wrote_pterm) = (false, false);
    for fault in turns.split(';') {
        let holds = |name: &str| fault.split(',').any(|listed| listed == name);
        if holds("root") && !wrote_root {
            // A fault of the resolution stands, alone, while both write, so each note lands where the fault puts it.
            record.switch("root");
            notes
                .write(
                    &mut record,
                    &org_a,
                    &alice,
                    ("x.shared@root", "x.shared@root"),
                    false,
                )
                .await;
            notes
                .write(
                    &mut record,
                    &org_a,
                    &carol,
                    ("y.shared@root", "y.shared@root"),
                    false,
                )
                .await;
            wrote_root = true;
        }
        if holds("pterm") && !wrote_pterm {
            record.switch("pterm");
            notes
                .write(
                    &mut record,
                    &org_a,
                    &alice,
                    ("x.own.alice@pterm", "x.own.alice@pterm"),
                    true,
                )
                .await;
            notes
                .write(
                    &mut record,
                    &org_a,
                    &bob,
                    ("x.own.bob@pterm", "x.own.bob@pterm"),
                    true,
                )
                .await;
            wrote_pterm = true;
            // The block's road under the same fault: each person types a second rule while it stands.
            if let Some(project) = block_project
                .as_ref()
                .filter(|_| std::env::var_os("H445_BLOCK_PTERM").is_some())
            {
                for (person, typed) in [("alice", RULES[2]), ("bob", RULES[3])] {
                    let id = format!("h445-{person}-writer-pterm");
                    let session = Session::open(&org_a, project, PI, &id, Some(person)).await;
                    let message = format!("h445-typed-pterm-{person}");
                    session.state((&message, typed.1), typed.1).await;
                    session.close().await;
                }
            }
        }
        record.switch(fault);
        let mut x_shared = vec!["x.shared"];
        let mut x_alice = vec!["x.shared", "x.own.alice"];
        let mut x_bob = vec!["x.shared", "x.own.bob"];
        if holds("root") {
            for allowed in [&mut x_shared, &mut x_alice, &mut x_bob] {
                allowed.push("x.shared@root");
            }
        }
        if holds("pterm") {
            x_alice.push("x.own.alice@pterm");
            x_bob.push("x.own.bob@pterm");
        }
        let bob_reaching = bob.reaching(&["other_team"]);
        let mut x_bob_and_y = x_bob.clone();
        x_bob_and_y.extend(["y.shared", "y.shared@root"]);
        for check in ["tip", "proto"] {
            let turn = |version, reader, allowed| (check, version, reader, allowed);
            for (check, version, reader, allowed) in [
                turn(1, ("alice@team-x", &alice), &x_shared[..]),
                turn(2, ("alice@team-x", &alice), &x_alice[..]),
                turn(1, ("bob@shared-project", &bob_p), &["p.shared"][..]),
                turn(2, ("bob@shared-project", &bob_p), &["p.shared"][..]),
            ] {
                gateway_turn(
                    &mut record,
                    &org_a,
                    (&notes, None),
                    check,
                    version,
                    reader,
                    None,
                    allowed,
                )
                .await;
            }
            let reach = Some(("other_team", "team-y"));
            let reader = ("bob@team-x+team-y", &bob_reaching);
            gateway_turn(
                &mut record,
                &org_a,
                (&notes, None),
                check,
                2,
                reader,
                reach,
                &x_bob_and_y,
            )
            .await;
            // The twin's reader on the second organization's data root, which also reads each key of the first's.
            let reader = ("twin:alice@team-x", &alice);
            let own = ["twin.x.shared", "twin.x.own.alice"];
            gateway_turn(
                &mut record,
                &org_b,
                (&twin, Some(&notes)),
                check,
                2,
                reader,
                None,
                &own,
            )
            .await;
        }
        for (reader, root, person, allowed) in [
            ("plugin:alice@team-x", &x_root, Some("alice"), &x_alice[..]),
            ("plugin:nobody@team-x", &x_root, None, &x_shared[..]),
            (
                "plugin:bob@shared-project",
                &shared,
                Some("bob"),
                &["p.shared"][..],
            ),
        ] {
            plugin_turn(
                &mut record,
                &org_a,
                &notes,
                (reader, root.as_path(), person),
                allowed,
            )
            .await;
        }
        if let Some(project) = &block_project {
            turn += 1;
            // A note of a plugin's memory tool moves the store's tip, so that each pass below reads the block anew under the
            // turn's faults, where the daemon would else serve the lists that it kept at the tip before.
            let moved = format!("mem-h445-tip-{turn}");
            let ids = (moved.as_str(), &*format!("dec-{moved}"));
            // A turn named `still:none` moves nothing and has no fault: its passes show what the daemon kept from the turn
            // before it.
            let answer = if fault.starts_with("still:") {
                json!({"state": {"kind": "available"}})
            } else {
                (org_a.plugin_insert(project, &moved, ids, "the tide gauge is read at noon")).await
            };
            if answer["state"]["kind"] != "available" {
                record.line(
                    "-",
                    "plugin-block",
                    "-",
                    "move-the-tip",
                    0,
                    &[],
                    &answer.to_string(),
                );
            }
            let under_pterm = holds("pterm") && std::env::var_os("H445_BLOCK_PTERM").is_some();
            let hers: &[&str] = if under_pterm {
                &["rule.alice", "rule.alice@pterm"]
            } else {
                &["rule.alice"]
            };
            let his: &[&str] = if under_pterm {
                &["rule.bob", "rule.bob@pterm"]
            } else {
                &["rule.bob"]
            };
            for (reader, person, allowed) in [
                ("block:alice", Some("alice"), hers),
                ("block:bob", Some("bob"), his),
                ("block:nobody", None, &[][..]),
            ] {
                block_turn(
                    &mut record,
                    &org_a,
                    project,
                    turn,
                    (reader, person),
                    allowed,
                )
                .await;
            }
        }
    }

    // What the prototype's check costs a Find: a workspace of 64 notes, five rounds of the two checks in turn, each
    // round the tip's check twice so that the same build's spread stands beside the difference.
    if std::env::var_os("H445_TIMED").is_none() {
        return;
    }
    record.switch("none");
    let timed = member("team-t", "tara");
    let mut many = Notes::default();
    for index in 0..64 {
        let label = format!("t.note-{index}");
        many.write(
            &mut record,
            &org_a,
            &timed,
            (&label, &label),
            index % 2 == 0,
        )
        .await;
    }
    for round in 0..5 {
        for check in ["tip", "proto", "tip", "proto"] {
            let (mean, median) = timed_finds(&org_a, &timed, check, 200).await;
            let note = format!("round={round} finds=200 mean_us={mean} median_us={median}");
            record.line(
                check,
                "gateway-v2",
                "tara@team-t",
                "timed-find",
                0,
                &[],
                &note,
            );
        }
    }
}
