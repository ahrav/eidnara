//! The day on which one of two people of a workspace leaves, for the rows 5.18 to 5.24 of case 5. Tovik leaves a record, a
//! part that waits, one that is out under a lease, a reference, what his Pi and his OpenCode queued at a mapped project,
//! and an open Pi there. The operator runs `workspace delete-person`. A newcomer is then given his name, with his host's
//! session name and with one of her own, and mirel, who stays, is where she was.

use std::path::Path;
use std::time::{Duration, Instant};

use portable_contract::Author;
use serde_json::{Value, json};

use super::captured::Capturing;
use super::harness::{KERNEL_STORE, MEMORY_STORE, Session, Site, Table, Who, ended, real_build};
use super::support::applied::applied_messages;
use super::support::gateway_process::{ended as run, find, workspace_command};

const OPERATIONS: [&str; 3] = ["capture", "infer", "write"];

/// What tovik leaves, each with a word that nobody else types, behind the row that looks for it: the first four by his
/// host, and the two behind them by a plugin.
const HIS: [(&str, &str); 6] = [
    ("5.18", "the harbour gate shuts at the zqtrecord hour"),
    ("5.19", "the spare oars lie under the zqtwaits tarpaulin"),
    ("5.20", "the night ferry leaves from the zqtleased pier"),
    ("5.21", "zqtreference"),
    ("5.22", "Keep my tide tables in the zqtpi folder."),
    ("5.22", "Keep my knot notes in the zqtopencode folder."),
];
/// A rule that his open session is served in its memory block.
const HIS_RULE: &str = "Write my hand-off notes in the zqtopen style.";
/// What mirel keeps, as he does, and what somebody typed at the project under no name.
const HERS: [&str; 5] = [
    "the lamp room key hangs by the zqmrecord door",
    "the fog horn is tested on the zqmwaits weekday",
    "zqmreference",
    "Keep my radio log in the zqmplugin folder.",
    "Write my shift notes in the zqmopen style.",
];
const NOBODYS: &str = "Keep the chart list in the zqnobody folder.";
/// What tovik wrote for everybody in the workspace, and what he keeps in another one: a record, a reference and a part.
const FOR_ALL: &str = "the tide bell is rung by the zqtforall keeper";
const ANNEX: [&str; 3] = [
    "the annex boiler is lit by the zqtboiler porter",
    "zqtannexreference",
    "the annex stairs are swept on the zqtstairs day",
];

/// Has the host's model make the memory `text` of what its user typed, and hands in a reference with the field `term`.
fn keeps(host: &mut Capturing, text: &str, term: &str) {
    assert_eq!(host.offers(&[(Author::User, text)]), "accepted");
    host.works(&[(Author::User, text)]);
    let refer =
        json!({"key": format!("berth-{term}"), "revision": 1, "order": 1, "fields": [term]});
    let write = json!({"request_id": "w-1", "handle": host.handle, "source": "host_references",
        "write_id": term, "deadline_ms": 5_000, "refer": refer});
    let answer = host.process.exchange(&json!({ "write": write }));
    assert_eq!(answer["outcome"], "written", "{answer}");
}

/// The keys that a Find over the memory and the references answers for the word of `text` that nobody else types.
fn finds(host: &mut Capturing, text: &str) -> Vec<String> {
    let word = text.split(' ').find(|word| word.starts_with("zq"));
    let mut request = find("f-1", &host.handle, word.expect("a word of its own"));
    request["find"]["sources"] = json!(["memory", "host_references"]);
    let answer = host.process.exchange(&request);
    for report in answer["sources"].as_array().expect("reports") {
        assert_eq!(report["outcome"], "complete", "{answer}");
    }
    let results = answer["results"].as_array().expect("results").iter();
    results
        .map(|result| result["key"].as_str().expect("a key").to_owned())
        .collect()
}

/// The operator's act for `name`, sent again as the README says until it says `done`: what was there of the person ahead
/// of the first call, by its line and by `show`. Each answer says `found` where a record `is_kept` under the name, whose
/// row stands behind the act, or where a message waited ahead of that very call, and a `pending` with `records` leaves the
/// member out.
async fn deletes_person(site: &Site, name: &str, is_kept: bool, directory: Option<&Path>) -> Value {
    let mut look = vec!["--principal", name, "--workspace", "ward"];
    let directory = directory.map(|path| path.to_str().expect("a UTF-8 path"));
    look.extend(directory.iter().flat_map(|path| ["--directory", path]));
    let args = [&look[..], &["--operator", "operator"]].concat();
    site.settled(3).await;
    let (_, shown, _) = run(workspace_command(&site.root, "show", &look));
    let there = serde_json::from_str::<Value>(&shown).expect("a line")["person"].take();
    let mut first = None;
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        site.settled(3).await;
        let (status, stdout, stderr) = run(workspace_command(&site.root, "delete-person", &args));
        let line: Value = serde_json::from_str(&stdout).unwrap_or_else(|_| panic!("{stderr}"));
        assert_eq!(
            first.get_or_insert_with(|| line["person"].clone()),
            &there,
            "{line}"
        );
        assert!(
            stderr.contains(&format!("; the person was {name:?} in ")),
            "{stderr}"
        );
        let waited = line["person"]["waiting"].as_u64().expect("a count") > 0;
        let is_cut = line["state"] == "pending" && line["cause"] == "records";
        let found = (!is_cut).then(|| json!(is_kept || waited));
        assert_eq!(line.get("found"), found.as_ref(), "{line}");
        if line["state"] == "done" {
            assert_eq!(status, 0, "{stderr}");
            return there;
        }
        assert!(Instant::now() < deadline, "{line}");
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
}

/// Whether a pass of `session` over `count` messages serves `rule`, as a client applies the answer.
async fn is_served(session: &Session<'_>, count: usize, rule: &str) -> bool {
    let request =
        session.window(&[("m-1", "Tidy the README headings."), ("m-2", "And now?")][..count]);
    let answer = session.send(request.clone()).await.expect("a pass");
    assert_eq!(answer["project_memory"]["kind"], "canonical", "{answer}");
    json!(applied_messages(&request, &answer))
        .to_string()
        .contains(rule)
}

/// The day at the workspace `ward`, or where it is the existing project at `project`, at which Pi and OpenCode work too.
/// Answers what of tovik's was found behind the act, or of the others' was not, each behind its row.
async fn day(site: &Site, project: Option<&Path>) -> Vec<String> {
    let who = |name: &str, session: &str| {
        let host_session = session.to_owned();
        let who = Who {
            host_session,
            ..Who::new("ward", name)
        };
        project.map_or(who.clone(), |project| who.mapped(project))
    };
    let (mut open, mut queues) = (Vec::new(), Vec::new());
    // The store keeps the block that a session was served, so the hosts' records are made behind these passes.
    if let Some(project) = project {
        for (name, rule) in [("tovik", HIS_RULE), ("mirel", HERS[4])] {
            let pi = ("pi", "owned-llmrunner");
            let says = Session::open(site, project, pi, &format!("{name}-says"), Some(name)).await;
            says.state(("typed-1", rule), rule).await;
            let session =
                Session::open(site, project, pi, &format!("{name}-open"), Some(name)).await;
            assert!(is_served(&session, 1, rule).await, "the control: {name}");
            open.push((session, rule));
        }
        for (plugin, (_, his)) in [("pi", "pi"), ("opencode", "opencode-aisdk")]
            .into_iter()
            .zip(&HIS[4..])
        {
            for (name, text) in [
                (Some("tovik"), *his),
                (Some("mirel"), HERS[3]),
                (None, NOBODYS),
            ] {
                let id = format!("{}-{}", name.unwrap_or("nobody"), plugin.0);
                let session = Session::open(site, project, plugin, &id, name).await;
                session.taken(("typed-1", text)).await;
                queues.push((session, text, name != Some("tovik")));
            }
        }
    }
    // No gateway runs while this note is written. A real build publishes copies of it later, so the day waits for them.
    let note = site.write(&who("tovik", "s-1"), "bell", FOR_ALL).await;
    if real_build() {
        site.await_copies(&[&note]).await;
    }
    let annex = Who::new("annex", "tovik");
    let mut there = Capturing::bind(site, 1, &annex, &OPERATIONS).await;
    keeps(&mut there, ANNEX[0], ANNEX[1]);
    assert_eq!(there.offers(&[(Author::User, ANNEX[2])]), "accepted");
    ended(there.process);
    let mut hers = Capturing::bind(site, 1, &who("mirel", "s-1"), &OPERATIONS).await;
    let mut his = Capturing::bind(site, 2, &who("tovik", "s-1"), &OPERATIONS).await;
    keeps(&mut hers, HERS[0], HERS[2]);
    keeps(&mut his, HIS[0].1, HIS[3].1);
    let waits = [(Author::User, HERS[1])];
    assert_eq!(hers.offers(&waits), "accepted");
    let held = hers.leased().expect("a piece of work");
    let held = hers.result(&held, &waits);
    let leased = [(Author::User, HIS[2].1)];
    assert_eq!(his.offers(&leased), "accepted");
    let out = his.leased().expect("a piece of work");
    let late = his.result(&out, &leased);
    assert_eq!(his.offers(&[(Author::User, HIS[1].1)]), "accepted");
    let keys = [HERS[0], HERS[2]].map(|text| finds(&mut hers, text));
    assert_eq!(
        keys.each_ref().map(Vec::len),
        [1, 1],
        "the control: {keys:?}"
    );
    let needles = [&HERS[..], &ANNEX, &[NOBODYS, FOR_ALL, &*keys[0][0]]].concat();
    let stays = || [KERNEL_STORE, MEMORY_STORE].map(|store| site.rows_with(store, &needles));
    let texts = &HIS[..if project.is_some() { 6 } else { 4 }];
    let stand = || {
        let files = site.holding(&texts.iter().map(|(_, text)| *text).collect::<Vec<_>>());
        let files = texts
            .iter()
            .zip(files)
            .filter(|(_, files)| !files.is_empty());
        files
            .map(|((row, text), files)| format!("{row} {text:?} in {files:?}"))
            .collect::<Vec<_>>()
    };
    let before = stays();
    for text in [HERS[0], HERS[2], FOR_ALL, ANNEX[0], ANNEX[1]] {
        let is_decision = |row: &&String| row.starts_with("decisions ");
        let rows = site.rows_with(KERNEL_STORE, &[text]);
        assert!(
            rows.iter().any(|row| is_decision(&row)),
            "the control: {text:?}"
        );
    }
    // A name goes by its bytes: two that a person reads as his are nobody's.
    for name in ["Tovik", "tovik "] {
        let nothing = json!({"kept": 0, "written_for_all": 0, "waiting": 0});
        assert_eq!(
            deletes_person(site, name, false, project).await,
            nothing,
            "{name:?}"
        );
        assert_eq!(
            (stand().len(), stays()),
            (texts.len(), before.clone()),
            "{name:?}"
        );
    }

    let (kept, waiting) = if project.is_some() { (2, 4) } else { (1, 2) };
    let there = json!({"kept": kept, "written_for_all": 1, "waiting": waiting});
    assert_eq!(deletes_person(site, "tovik", true, project).await, there);

    let mut left = stand();
    for (one, next) in before.iter().zip(stays()) {
        let changed = one.symmetric_difference(&next);
        left.extend(changed.map(|row| format!("5.23 a row that is not his changed: {row}")));
    }
    // The answer of his host's model comes late: on one day first through the binding that took the lease, which no `end`
    // reached, and on the other first through a new one under the same names. Either word stores nothing here.
    let mut again = Capturing::bind(site, 3, &who("tovik", "s-1"), &OPERATIONS).await;
    let mut hosts = [&mut his, &mut again];
    hosts.rotate_left(usize::from(project.is_some()));
    for host in hosts {
        let (outcome, answer) = host.sends("result", late.clone());
        assert!(["taken", "expired"].contains(&&*outcome), "{answer}");
        left.extend(stand());
    }
    ended(again.process);
    for session in ["s-1", "s-2"] {
        let mut newcomer = Capturing::bind(site, 3, &who("tovik", session), &OPERATIONS).await;
        while let Some(work) = newcomer.leased() {
            left.push(format!("5.19 {session} is handed {}", work.prompt));
        }
        for (row, text) in texts {
            let keys = finds(&mut newcomer, text);
            left.extend((!keys.is_empty()).then(|| format!("{row} {session} finds {keys:?}")));
        }
        ended(newcomer.process);
    }
    for (session, rule) in open {
        if is_served(&session, 2, rule).await != (rule != HIS_RULE) {
            left.push(format!("5.24 {} and {rule:?}", session.id));
        }
    }
    for (session, text, waits) in queues {
        if session.next_work().await.to_string().contains(text) != waits {
            left.push(format!("5.22 {} and {text:?}", session.id));
        }
    }
    assert_eq!([HERS[0], HERS[2]].map(|text| finds(&mut hers, text)), keys);
    assert_eq!(finds(&mut hers, FOR_ALL), [note.object_id]);
    // Mirel's model was at work when he left: its answer is taken, and her memory stands.
    assert_eq!(finds(&mut hers, HERS[1]), [""; 0]);
    assert_eq!(hers.sends("result", held).0, "taken");
    assert_eq!(finds(&mut hers, HERS[1]).len(), 1);
    ended(hers.process);
    ended(his.process);
    let mut there = Capturing::bind(site, 1, &annex, &OPERATIONS).await;
    assert_eq!(ANNEX.map(|text| finds(&mut there, text).len()), [1, 1, 0]);
    let waits = [(Author::User, ANNEX[2])];
    assert_eq!(there.offers(&waits), "accepted");
    there.works(&waits);
    ended(there.process);
    // Of a name that a waiting part alone stands under, the run that drops it says so, and no run behind it.
    let mut orrin = Capturing::bind(site, 1, &who("orrin", "s-1"), &OPERATIONS).await;
    assert_eq!(
        orrin.offers(&[(Author::User, "the zqorrin net is dry")]),
        "accepted"
    );
    ended(orrin.process);
    for waiting in [1, 0] {
        let there = json!({"kept": 0, "written_for_all": 0, "waiting": waiting});
        assert_eq!(deletes_person(site, "orrin", false, project).await, there);
    }
    left
}

/// Rows 5.18 to 5.24. Each day runs at a data root of its own, and every finding of both is told at once.
pub async fn one_of_two_leaves(table: &mut Table) {
    let (alone, mapped) = (Site::start().await, Site::start().await);
    mapped.name_a_model();
    let mut left = day(&alone, None).await;
    left.extend(day(&mapped, Some(&mapped.project("ward-app"))).await);
    assert!(left.is_empty(), "{left:#?}");
    let gone = "it is neither found nor handed out, and no file under the data root holds it";
    let next = "the next pass is served no rule of his, and mirel's open Pi still hers";
    let as_it_was = "two other spellings of his name find nothing; each of those rows is as it was";
    for (name, what, answered) in [
        ("5.18", "his host's model made a memory", gone),
        ("5.19", "a part that he typed waits to be read", gone),
        (
            "5.20",
            "a part is leased, and its result comes late by two bindings",
            gone,
        ),
        ("5.21", "his host handed in a reference", gone),
        ("5.22", "his Pi and his OpenCode queued a message", gone),
        (
            "5.23",
            "mirel, a nameless message, his note for all and what he keeps in another workspace stay",
            as_it_was,
        ),
        (
            "5.24",
            "his Pi is open, with a rule of his in its block",
            next,
        ),
    ] {
        let probe = format!(
            "{what}; tovik leaves, and the operator runs `workspace delete-person` for him in an unmapped workspace \
             and in a mapped project; a newcomer binds his name, with his host's session name and with her own"
        );
        table.same(
            name,
            &probe,
            answered,
            "nothing of his reaches anybody, and the others lose nothing",
        );
    }
}
