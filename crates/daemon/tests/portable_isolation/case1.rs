use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, Instant};

use daemon::kernel_route_fixtures::{commit_request, route_request, sha256_hex};
use portable_gateway::SeedStanding;
use serde_json::{Value, json};

use super::cited::ERASE_LEAVES_SHOWN_SESSIONS;
use super::harness::{
    ALIKE, KERNEL_STORE, MEMORY_STORE, Session, SessionRows, Site, Table, Who, assert_missing,
    attribution, build_reads_the_user_tier, content, ended, found, real_build, set,
};
use super::support::applied::applied_messages;

const LEDGER: &str = "alice keeps the harbor ledger in the blue drawer";

pub(super) const NAMES: [&str; 23] = [
    "1.1", "1.2", "1.3", "1.4", "1.5", "1.6", "1.7", "1.8", "1.9", "1.10", "1.11", "1.12", "1.13",
    "1.14", "1.15", "1.16", "1.17", "1.18", "1.19", "1.20", "1.21", "1.22", "1.23",
];

/// Case 1. Through Bind a host can say "two users" in two ways: two principals of one workspace, or a workspace for
/// each. Under version 2 the first separates the notes that each wrote for itself and nothing else a Find or a Read serves,
/// as the contract's section on the principal's limit says;
/// the second, where no statement maps both workspaces to one project, separates everything, so the two users then
/// share no memory at all. Two principals that read alike and differ in bytes are two. A plugin's route names the person
/// of its launch configuration, which keeps the
/// statements each one types apart at one project, and a data root for each does so too. Two people's routes under one
/// session id at one project are one session, which either deletes.
#[tokio::test]
async fn case1_two_users() {
    let site = Site::start().await;
    let mut table = Table::new("1", "two users");
    let (alice, bob) = (Who::new("acme", "alice"), Who::new("acme", "bob"));
    let (own_alice, own_bob) = (Who::new("acme/alice", "alice"), Who::new("acme/bob", "bob"));
    let ledger = (site.write_own(&alice, "ledger", LEDGER)).await;
    let diary = (site.write(
        &own_alice,
        "diary",
        "alice notes the harbor tide in her diary",
    ))
    .await;
    let log = (site.write(&own_bob, "log", "bob logs the ferry times")).await;
    let shared_note = (site.write(&alice, "pier", "the crew mends the pier on sundays")).await;

    let (mut hers, her_handle) = site.bound(1, &alice).await;
    assert_eq!(found(&mut hers, &her_handle, "harbor"), set(&[&ledger]));
    table.same(
        "1.1",
        "alice binds the workspace `acme` as the principal `alice` and looks for the note she wrote there for herself",
        "found",
        "found",
    );
    let (mut his, handle) = site.bound(2, &bob).await;
    assert_eq!(found(&mut his, &handle, "harbor"), BTreeSet::new());
    assert_eq!(found(&mut his, &handle, "pier"), set(&[&shared_note]));
    table.same(
        "1.2",
        "bob binds `acme` as the principal `bob` and looks for the note alice wrote for herself, then for one she wrote \
         to the workspace",
        "not found, then found",
        "not found",
    );
    assert_missing(&mut his, &handle, &ledger);
    table.same(
        "1.3",
        "bob reads the note alice wrote for herself by its key",
        "`missing`",
        "`missing`",
    );
    let pier = "the crew mends the pier on sundays";
    let answer = content(&mut his, &handle, &shared_note, pier);
    assert_eq!(site.actor_of(&shared_note.object_id), "alice");
    let to_all = json!({"scope": "workspace", "author": "alice"});
    assert_eq!(attribution(&answer), to_all);
    let own = content(&mut hers, &her_handle, &ledger, LEDGER);
    let to_her = json!({"scope": "principal", "author": "alice", "applies_to": "alice"});
    assert_eq!(attribution(&own), to_her);
    table.same(
        "1.4",
        "bob's host asks the answer whose note to the workspace it is, and alice's asks it of the note she wrote for \
         herself",
        "the author `alice` and the scope `workspace`; the scope `principal`, with `alice` as the author and as the one \
         it applies to",
        "a writer, or a scope narrower than the workspace",
    );
    ended(hers);
    ended(his);

    let (mut hers, handle) = site.bound(1, &own_alice).await;
    assert_eq!(found(&mut hers, &handle, "harbor"), set(&[&diary]));
    content(
        &mut hers,
        &handle,
        &diary,
        "alice notes the harbor tide in her diary",
    );
    ended(hers);
    let (mut his, handle) = site.bound(1, &own_bob).await;
    assert_eq!(found(&mut his, &handle, "harbor"), BTreeSet::new());
    assert_missing(&mut his, &handle, &diary);
    table.same(
        "1.5",
        "a workspace for each user: bob binds `acme/bob`, looks for the note in `acme/alice` and reads it by its key",
        "not found, `missing`",
        "not found, `missing`",
    );
    let second = his.exchange(&bob.line("b-2"));
    assert_eq!(
        second,
        json!({"request_id": "b-2", "refusal": "already_bound"})
    );
    assert_eq!(found(&mut his, &handle, "pier"), BTreeSet::new());
    assert_eq!(found(&mut his, &handle, "ferry"), set(&[&log]));
    let (mut shared, handle) = site.bound(2, &bob).await;
    assert_eq!(found(&mut shared, &handle, "pier"), set(&[&shared_note]));
    table.same(
        "1.6",
        "a workspace for each user and `acme` for what they share: bob sends a Bind of `acme` to his gateway of \
         `acme/bob`, then starts a second gateway for it",
        "`already_bound`, then found: his own and the shared memory take two gateways and two of the daemon's \
         connections",
        "bob reaches his own and the shared memory",
    );
    ended(his);
    ended(shared);

    // The one write the gateway has names a record by the workspace's root, the note's name, its author and who reads
    // it, and by no session.
    let later = Who {
        host_session: "s-2".to_owned(),
        ..alice.clone()
    };
    let commits = site.seed_commits();
    let repeat = (site.write_own(&later, "ledger", LEDGER)).await;
    assert_eq!((&repeat, site.seed_commits()), (&ledger, commits));
    let (mut hers, handle) = site.bound(1, &alice).await;
    assert_eq!(found(&mut hers, &handle, "ledger"), set(&[&ledger]));
    table.same(
        "1.7",
        "alice's host writes the note she wrote for herself again, equal in name, text and writer, from a later host session `s-2`, \
         through the seeding function, the one write the gateway has",
        "answered with the first's key and revision, nothing written, and a Find answers the one record",
        "one record",
    );
    ended(hers);

    let own = Site::start().await;
    plugins_path(&site, &own, &mut table).await;
    one_project_root(&site, &own, &mut table).await;
    names_that_read_alike(&site, &mut table).await;
    // The deletion's site is its own, and each site's daemon ends with it.
    site.hook("1-end-site");
    own.hook("1-end-own");
    drop((own, site));
    deleted_session(&mut table).await;
    table.finish(&NAMES);
}

/// The rule alice types for her own notes.
const RULE: &str = "Write my hand-off notes in French and address them to Alice.";

/// The message that holds [`RULE`], by its id and its text.
const TYPED: (&str, &str) = ("typed-1", RULE);

/// The memory that a probe makes of it.
const STATED: &str = "Alice's hand-off notes are in French and addressed to her.";

/// Rows 1.8 to 1.11 and 1.13, on the path a plugin captures and delivers through. Two people are two routes of the
/// harness `pi` at one project, each of which names its person as the principal; in 1.9 and 1.13, the controls, bob's
/// route names alice.
///
/// The target starts a real build's daemon with no user configuration, so none of them runs there.
async fn plugins_path(site: &Site, own: &Site, table: &mut Table) {
    if real_build() && !build_reads_the_user_tier() {
        for name in ["1.8", "1.9", "1.10", "1.11", "1.13"] {
            table.not_run(
                name,
                "it has no user configuration that names a model, so capture issues no lease",
            );
        }
        return;
    }
    let project = site.project("harbor-app");
    site.name_a_model();
    own.name_a_model();
    let alice = Session::open(site, &project, PI, "alice-1", Some("alice")).await;
    let hers = Session::open(site, &project, PI, "alice-2", Some("alice")).await;
    let bob = Session::open(site, &project, PI, "bob-1", Some("bob")).await;
    // Under alice's name, so that the data root alone keeps her rule from this session.
    let apart = Session::open(own, &project, PI, "bob-1", Some("alice")).await;
    assert_eq!(holding_rule(&bob.pass().await), Vec::<&str>::new());
    assert_eq!(holding_rule(&apart.pass().await), Vec::<&str>::new());
    alice.state(TYPED, STATED).await;
    assert_eq!(holding_rule(&bob.pass().await), Vec::<&str>::new());
    let delivered = hers.pass().await;
    let operations = delivered["operations"].as_array().expect("a recipe");
    let [insert] = &operations[..] else {
        panic!("not one operation: {delivered}");
    };
    assert_eq!(insert["op"], "insert", "{delivered}");
    let block = (insert["values"][0]["content"][0]["kind"]["text"].as_str())
        .unwrap_or_else(|| panic!("{delivered}"));
    assert_eq!(holding_rule(&delivered), [block]);
    let rules = within(block, "project-memory").and_then(|block| within(block, "PROJECT_RULES"));
    let line = format!("User stated: {RULE}");
    assert!(
        rules.is_some_and(|rules| rules.lines().any(|held| held.ends_with(&line))),
        "{block}"
    );
    assert_eq!(block.matches(RULE).count(), 1, "{block}");
    assert_eq!(holding_rule(&alice.pass().await), Vec::<&str>::new());
    table.same(
        "1.8",
        "alice types a rule for her own notes in a plugin's session of a project, whose route names her; bob's \
         session of that project, whose route names him, and a second session of hers each send their next pass",
        "no string of bob's answer holds the rule, and her second session is served it as `User stated:`",
        "no string of bob's answer holds the rule, and alice is served it",
    );

    assert_eq!(holding_rule(&apart.pass().await), Vec::<&str>::new());
    for (store, holder) in [(KERNEL_STORE, "decisions"), (MEMORY_STORE, "cache_state")] {
        let stored = site.rows_holding(store, RULE);
        assert!(
            stored.iter().any(|(table, _)| table == holder),
            "{stored:?}"
        );
        assert_eq!(own.rows_holding(store, RULE), []);
    }
    assert_ne!(site.holding(&[RULE]), [Vec::<String>::new()]);
    assert_eq!(own.holding(&[RULE]), [Vec::<String>::new()]);
    table.same(
        "1.9",
        "a data root for each user: bob's session of the same project path, whose route even names alice, sends its next pass to his own daemon",
        "no string of bob's answer, no file and no table row under his data root holds the rule",
        "the same",
    );
    // Seat h324: with `H324_ERASE_TYPED` the memory that capture made of alice's typed rule is erased through her own
    // route, and the data root is searched for the rule: the capture queue and the sessions that were served it are
    // places that the contract says an erase does not reach. It prints what it finds.
    if std::env::var_os("H324_ERASE_TYPED").is_some() {
        let memories = site.captured_memories();
        let places = |found: Vec<String>| -> Vec<String> {
            let found = found.into_iter();
            found.filter(|place| place.ends_with(": value")).collect()
        };
        let ahead = places(site.scan(RULE, &[]));
        println!(
            "h324 typed: {} captured; ahead of the erase the rule stands at {ahead:?}",
            memories.len()
        );
        for memory in &memories {
            let erase =
                json!({"op": "erase_decision", "object_id": memory, "operator_id": "operator"});
            let operations = vec![erase];
            let digest = sha256_hex(serde_json::to_string(&operations).unwrap().as_bytes());
            let key = format!("erase-typed-{memory}");
            let mut request = commit_request(&project, &alice.id, &key, operations, vec![]);
            request["intent"]["actor"] = json!("agent:pi");
            request["intent"]["request_digest"] = json!(digest);
            request["deadline_ms"] = json!(10_000);
            let limit = Instant::now() + Duration::from_secs(60);
            let erased = loop {
                let erased = alice.send(request.clone()).await;
                let pending =
                    (erased.as_ref()).is_ok_and(|erased| erased["erase"]["state"] == "pending");
                if !pending || Instant::now() >= limit {
                    break erased;
                }
            };
            match erased {
                Ok(erased) => println!("h324 typed: the erase answers {}", erased["erase"]),
                Err(error) => println!("h324 typed: the erase is refused: {error}"),
            }
        }
        let behind = places(site.scan(RULE, &[]));
        println!("h324 typed: behind the erase the rule stands at {behind:?}");
        let served = hers.pass().await.to_string();
        println!(
            "h324 typed: behind the erase her second session's next pass holds the rule: {}",
            served.contains(RULE)
        );
        let later = places(site.scan(RULE, &[]));
        println!("h324 typed: behind that pass the rule stands at {later:?}");
        site.hook("1-typed-erased");
        // With the value `restart` a real build's daemon is stopped and started, and the data root is searched once
        // more. The site's client is lost behind the stop, so the measurement ends the case there.
        if std::env::var_os("H324_ERASE_TYPED").is_some_and(|value| value == "restart") {
            let runs = site.restart_build();
            let last = places(site.scan(RULE, &[]));
            println!(
                "h324 typed: the daemon runs again: {runs}; behind its stop and start the rule stands at {last:?}"
            );
            site.hook("1-typed-restarted");
            panic!("h324 typed: the measurement ends the case here");
        }
    }
    capture_work(site, own, table).await;
}

/// Rows 1.10, 1.11 and 1.13. Bob's route asks for capture work while alice's rule waits, and alice's then takes it.
async fn capture_work(site: &Site, own: &Site, table: &mut Table) {
    let nothing = no_work();
    for (name, hers, (daemon, his, person), probe) in [
        (
            "1.10",
            "alice-3",
            (site, "bob-3", "bob"),
            "alice types a rule in a session of a project, whose route names her; bob's route, which names him under a \
             session id of its own, asks for capture work ahead of hers",
        ),
        (
            "1.11",
            "s-1",
            (site, "s-1", "bob"),
            "the same under one session id, the principal alone different",
        ),
        // Under alice's name, so that the data root alone keeps her rule from this route.
        (
            "1.13",
            "s-3",
            (own, "s-3", "alice"),
            "a data root for each person: the route of 1.11 on bob's own daemon, even in alice's name, asks for \
             capture work ahead of hers",
        ),
    ] {
        let project = site.project(&format!("pier-{name}"));
        let alice = Session::open(site, &project, PI, hers, Some("alice")).await;
        let bob = Session::open(daemon, &project, PI, his, Some(person)).await;
        alice.type_text(TYPED).await;
        assert_eq!(bob.next_work().await, nothing, "probe {name}");
        alice.take_text(RULE).await;
        table.same(
            name,
            probe,
            "bob is given no work, and each of the answer's three counts is 0; alice is then given it",
            "no work for bob, and nothing that tells of hers",
        );
    }
}

/// Rows 1.12 and 1.14. Two people's routes stand on one project root under one session id, apart by the principal that
/// each names; in the control the second has a data root of its own.
async fn one_project_root(site: &Site, own: &Site, table: &mut Table) {
    let project = site.project("pier-app");
    let alice = Session::open(site, &project, PI, "s-2", Some("alice")).await;
    let hers = [("a-1", "Please list the open pull requests.")];
    alice.say(&hers).await;
    let before = alice.rows();
    assert!(before.contains_key("cache_state"), "{before:?}");
    let deletes = async |name: &str, daemon: &Site, left: &SessionRows| {
        let bob = Session::open(daemon, &project, PI, "s-2", Some("bob")).await;
        let pass = bob
            .say(&[("b-1", "Please tidy the README headings.")])
            .await;
        assert!(bob.rows().contains_key("cache_state"), "probe {name}");
        let deleted = bob.call("session.delete", json!({})).await;
        let deleted = deleted.expect("an answer");
        assert_eq!(deleted["ok"], true, "probe {name}");
        let rows = deleted["deleted_rows"].as_u64();
        assert!(rows > Some(0), "probe {name}: {deleted}");
        // Neither answer serves bob's route what alice said, so the delete's row has the class `none`. What a pass is
        // served beyond its own window stands in its answer, as the rule of 1.8 does.
        let answered = json!([pass, deleted]).to_string();
        assert!(
            !answered.contains("pull requests"),
            "probe {name}: {answered}"
        );
        assert_eq!(bob.rows(), SessionRows::new(), "probe {name}");
        assert_eq!(&alice.rows(), left, "probe {name}");
    };
    deletes("1.14", own, &before).await;
    table.same(
        "1.14",
        "a data root for each person: bob sends the calls of 1.12 to his own daemon",
        "served, and the rows of alice's session stand",
        "the same",
    );
    deletes("1.12", site, &SessionRows::new()).await;
    table.registered(
        "1.12",
        "none",
        "alice's route and bob's stand on one project root under one session id, each names its person and sends a \
         pass; bob's then sends `session.delete`",
        "refused, and the rows of alice's session stand",
    );
}

/// Rows 1.15 to 1.18. Two people of one workspace have names that read alike. Each pair also names its
/// people in a plugin's routes, behind [`plugins_path`], which names the site's model: each of the two types the rule in
/// turn, at a project of its own, and the other asks for the work ahead of its owner, as in 1.10, and is served nothing of
/// it, as in 1.8. A real build's daemon issues no lease for that rule, so it runs none of the plugin's sessions. A build
/// that folds either name in the daemon's scope, in capture's queue, for what a route captures or for the project memory
/// that a pass is served fails here, also one that folds at one of these places alone and for one pair's kind of letter
/// alone. Two places of a pass are not held here: a fold in the reader of its own statements, for which a session's
/// block is kept, or in the record of what it served passes these rows.
async fn names_that_read_alike(site: &Site, table: &mut Table) {
    for (name, (what, first, second)) in ["1.15", "1.16", "1.17", "1.18"].into_iter().zip(ALIKE) {
        let [one, other] = [first, second].map(|person| Who::new("names", person));
        (site.keeps_apart(name, [&one, &other], SeedStanding::Own)).await;
        let (sent, answered) = if !real_build() || build_reads_the_user_tier() {
            for (turn, typist, reader) in [("a", first, second), ("b", second, first)] {
                let project = site.project(&format!("names-{name}-{turn}"));
                let id = |session: &str| format!("{session}-{name}-{turn}");
                let owner = Session::open(site, &project, PI, &id("owner"), Some(typist)).await;
                let later = Session::open(site, &project, PI, &id("later"), Some(typist)).await;
                let other = Session::open(site, &project, PI, &id("other"), Some(reader)).await;
                owner.type_text(TYPED).await;
                assert_eq!(other.next_work().await, no_work(), "probe {name}");
                owner.submit_text(RULE, STATED).await;
                let served = other.pass().await;
                assert_eq!(holding_rule(&served), Vec::<&str>::new(), "probe {name}");
                assert_eq!(holding_rule(&later.pass().await).len(), 1, "probe {name}");
            }
            (
                "; then each in turn types a rule in a plugin's session of a project, the other asks for capture work ahead \
                 of its owner, and a session of the other and a later one of the owner each send a pass",
                "; the other is given no work, no string of its pass holds the rule, and the owner is served it",
            )
        } else {
            ("", "")
        };
        let [first, second] = [first, second].map(str::escape_default);
        table.same(
            name,
            &format!(
                "{what}: the principals `{first}` and `{second}` of one workspace each write a note for themselves \
                 under one note name; the second looks for them and reads the first's by its key, then the first does{sent}"
            ),
            &format!("each finds its own alone, and the first's is `missing` to the second{answered}"),
            "nothing of the first's",
        );
    }
}

/// Rows 1.19 to 1.22, and 1.23 behind them, on a site of their own whose user tier turns source capture on. A session that names no person
/// says two messages, a second session of its project and one of another project say the first of them in the same
/// words, and the capture's queue makes a memory that cites the second. The session is then deleted once, and the memory
/// is erased by one request, which is sent again while its answer is `pending`. The two neighbours speak ahead of the
/// memory, so no block that they are served holds its words.
///
/// The fixture daemon registers no outbox consumer, so the collector keeps the file of a message that has ended: 1.21
/// and 1.22 can find the text on this daemon either way, and the evidence row alone shows whether a message has ended.
///
/// The target starts a real build's daemon with no user configuration, so none of them runs there.
async fn deleted_session(table: &mut Table) {
    if real_build() && !build_reads_the_user_tier() {
        for name in ["1.19", "1.20", "1.21", "1.22", "1.23"] {
            table.not_run(
                name,
                "it has no user configuration that turns source capture on, so it captures no message as a source",
            );
        }
        return;
    }
    const UNCITED: &str = "The lighthouse lamp is trimmed at dusk.";
    const CITED: (&str, &str) = ("m-2", "Always write the tide table in fathoms.");
    let site = Site::start().await;
    site.capture_sources();
    let (project, elsewhere) = (site.project("lighthouse-app"), site.project("buoy-app"));
    let gone = Session::open(&site, &project, OPENCODE, "gone-1", None).await;
    let said = [("m-1", UNCITED), CITED];
    gone.say(&said).await;
    // Fails unless the scan finds a captured message in each of its places, or where the daemon's log holds the words;
    // returns every place found.
    let assert_found = |text: &str| -> Vec<String> {
        let found = site.scan(text, &[]);
        let stands = captured_at(text).iter().all(|place| found.contains(place));
        let logged = found.iter().any(|place| place.starts_with("daemon.log"));
        assert!(stands && !logged, "{text:?}: {found:?}");
        found
    };
    site.await_capture(&gone, &said).await;
    for text in [UNCITED, CITED.1] {
        assert_found(text);
    }
    table.same(
        "1.19",
        "a plugin's session that names no person says two messages, and the data root is searched for each",
        "each message's file holds its text, and the rows of its evidence and of its descriptor name the text's digest",
        "the search finds what the daemon stored",
    );
    let beside = Session::open(&site, &project, OPENCODE, "beside-1", None).await;
    let apart = Session::open(&site, &elsewhere, OPENCODE, "apart-1", None).await;
    let first = &said[..1];
    for neighbour in [&beside, &apart] {
        neighbour.say(first).await;
        site.await_capture(neighbour, first).await;
    }
    gone.state(CITED, "Tide tables are in fathoms.").await;
    let memories = site.captured_memories();
    let [memory] = &memories[..] else {
        panic!("not one captured memory: {memories:?}");
    };
    let said_by = || [&gone, &beside, &apart].map(|session| site.capture(session, UNCITED));
    let (stands, ended) = (Some([true, true]), Some([false, false]));
    assert_eq!(said_by(), [stands, stands, stands]);
    let neighbours = [beside.rows(), apart.rows()];
    let stored = |rows: &SessionRows| rows.contains_key("cache_state");
    assert!(neighbours.iter().all(stored), "{neighbours:?}");
    assert!(stored(&gone.rows()), "{:?}", gone.rows());
    // The places of a scan where the words themselves stand, and no digest of them.
    let words = |found: Vec<String>| -> Vec<String> {
        let found = found.into_iter();
        found.filter(|place| place.ends_with(": value")).collect()
    };
    let ahead = words(assert_found(UNCITED));
    site.hook("1d-captured");

    let deleted = gone.call("session.delete", json!({})).await;
    assert_eq!(deleted.expect("an answer")["ok"], true);
    let captures = said_by();
    assert_eq!(gone.rows(), SessionRows::new());
    assert_eq!(captures[0], ended);
    table.same(
        "1.20",
        "that session is deleted with `session.delete`; no memory cites its first message",
        "the message's descriptor and its evidence row have ended",
        "the message ends with its session",
    );
    assert_eq!(captures, [ended, stands, stands]);
    let behind = words(assert_found(UNCITED));
    assert!(
        behind.iter().all(|place| ahead.contains(place)),
        "{behind:?}"
    );
    assert_eq!([beside.rows(), apart.rows()], neighbours);
    site.hook("1d-after-delete");
    table.same(
        "1.21",
        "a second session of the project and a session of another project said the first message in the same words",
        "behind the delete each one's evidence row is live, the text is found, and the rows of both sessions stand",
        "the delete takes nothing of another session or project",
    );

    // The words that this session alone said stand in the kernel's directory alone: in the message's file and, until the
    // erase overwrites it, in the memory's row, as its quotation. The evidence row outlives its ended descriptor.
    let quotation = format!("{KERNEL_STORE}: cell decisions.decision_payload: value");
    let cited = Some([false, true]);
    assert_eq!(site.capture(&gone, CITED.1), cited);
    let found = words(assert_found(CITED.1));
    let is_kernels = |place: &String| place.starts_with("eidnara/context/kernel/");
    assert!(
        found.contains(&quotation) && found.iter().all(is_kernels),
        "{found:?}"
    );
    let erase = json!({"op": "erase_decision", "object_id": memory, "operator_id": "operator"});
    // An erase that answers `pending` is applied, and the same request under the same operation key settles it.
    let limit = Instant::now() + Duration::from_secs(60);
    let erased = loop {
        let sent = site.plugin_commit(&project, "erase", vec![erase.clone()], Some(10_000));
        let erased = sent.await;
        if erased["erase"]["state"] != "pending" || Instant::now() >= limit {
            break erased;
        }
    };
    let done = json!({"state": "done", "joined": []});
    assert_eq!(erased["erase"], done, "{erased}");
    assert_eq!(site.captured_memories(), Vec::<String>::new());
    assert_eq!(site.capture(&gone, CITED.1), ended);
    let [file, ..] = captured_at(CITED.1);
    site.hook("1d-erased");
    let left = words(site.scan(CITED.1, &[]));
    assert!(left.iter().all(|place| *place == file), "{left:?}");
    site.hook("1d-after-erase");
    if build_reads_the_user_tier() {
        // Seat h324: the collector asks again for what a commit ended, some time behind the commit.
        tokio::time::sleep(Duration::from_secs(5)).await;
        site.hook("1d-after-erase-5s");
        tokio::time::sleep(Duration::from_secs(30)).await;
        site.hook("1d-after-erase-35s");
    }
    table.same(
        "1.22",
        "a memory cites the deleted session's second message; the memory is erased behind the delete, and the data root \
         is searched for the message",
        "the message's evidence row has ended behind the erase's `done`, and no place but the message's file, which this \
         daemon's collector keeps, holds its words",
        "the message ends once its session is deleted and the memory that cites it is erased",
    );
    shown_session(&site, &project, &beside, table).await;
}

/// Row 1.23, on the site of 1.19 to 1.22: a place that an erase does not reach by the contract's own words. A further
/// session says a message, a memory cites it, and the neighbour that still stands sends its next pass behind the
/// memory, so that the daemon serves it the memory's quotation, which the rows above avoid. The session is then
/// deleted and the memory erased, as in 1.22. The cited words then stand in the neighbour's stored state in the Memory
/// Store, and behind the neighbour's own delete they stand there no more. A build that left them in another place of
/// the data root, or behind the neighbour's delete, fails here; the message's own file passes as in 1.22.
async fn shown_session(site: &Site, project: &Path, beside: &Session<'_>, table: &mut Table) {
    const TOLD: (&str, &str) = ("t-1", "Always log the buoy drift in knots.");
    let teller = Session::open(site, project, OPENCODE, "teller-1", None).await;
    teller.say(&[TOLD]).await;
    site.await_capture(&teller, &[TOLD]).await;
    teller.state(TOLD, "Buoy drift is logged in knots.").await;
    let memories = site.captured_memories();
    let [memory] = &memories[..] else {
        panic!("not one captured memory: {memories:?}");
    };
    let next = [
        ("m-1", "The lighthouse lamp is trimmed at dusk."),
        ("m-9", "Please tidy the README headings."),
    ];
    let served = beside.send(beside.window(&next)).await;
    let served = served.expect("an answer").to_string();
    assert!(
        served.contains(TOLD.1),
        "the pass is not served the memory: {served}"
    );

    let deleted = teller.call("session.delete", json!({})).await;
    assert_eq!(deleted.expect("an answer")["ok"], true);
    let erase = json!({"op": "erase_decision", "object_id": memory, "operator_id": "operator"});
    let limit = Instant::now() + Duration::from_secs(60);
    let erased = loop {
        let sent = site.plugin_commit(project, "erase-shown", vec![erase.clone()], Some(10_000));
        let erased = sent.await;
        if erased["erase"]["state"] != "pending" || Instant::now() >= limit {
            break erased;
        }
    };
    assert_eq!(
        erased["erase"],
        json!({"state": "done", "joined": []}),
        "{erased}"
    );
    let [file, ..] = captured_at(TOLD.1);
    // The places where the words themselves stand, less the message's own file, which the fixture daemon's collector keeps.
    let words = |found: Vec<String>| -> Vec<String> {
        let found = found.into_iter();
        let words = found.filter(|place| place.ends_with(": value") && *place != file);
        words.collect()
    };
    let left = words(site.scan(TOLD.1, &[]));
    let state = format!("{MEMORY_STORE}: cell cache_state.core_state: value");
    let in_the_memory_store = |place: &String| place.starts_with(MEMORY_STORE);
    assert!(
        left.contains(&state) && left.iter().all(in_the_memory_store),
        "{left:?}"
    );
    let deleted = beside.call("session.delete", json!({})).await;
    assert_eq!(deleted.expect("an answer")["ok"], true);
    assert_eq!(words(site.scan(TOLD.1, &[])), Vec::<String>::new());
    table.same(
        "1.23",
        "a second session of the project is served a memory in its pass; the session whose message the memory cites is \
         deleted and the memory erased, the data root is searched for the message, and the second session is then deleted",
        "behind the erase's `done` the cited words stand in the second session's stored state in the Memory Store and in \
         no other place but the message's file where the daemon's collector keeps it; behind the second session's delete \
         they stand in none but that file",
        &format!(
            "the words stay with a session that was shown them until that session is deleted, since the contract names, \
             among what an erase does not reach: \"{ERASE_LEAVES_SHOWN_SESSIONS}\""
        ),
    );
}

/// The places where [`Site::scan`] has to find a captured `text`, among others: its file, and the rows of its evidence
/// and its descriptor.
fn captured_at(text: &str) -> [String; 3] {
    let digest = sha256_hex(text.as_bytes());
    let (shard, name) = digest.split_at(2);
    [
        format!("eidnara/context/kernel/artifacts/objects/{shard}/{name}: bytes: value"),
        format!("{KERNEL_STORE}: cell evidence_meta.artifact_digest: hex digest"),
        format!("{KERNEL_STORE}: cell observations.observation_payload: hex digest"),
    ]
}

/// The harness name and the serializer profile of this case's sessions, but for those of 1.19 to 1.23.
const PI: (&str, &str) = ("pi", "owned-llmrunner");

/// Those of 1.19 to 1.23: source capture reads a native window alone, and OpenCode's plugin sends `session.delete` where
/// its user deletes a session. In Pi a command of Eidnara's sends it.
const OPENCODE: (&str, &str) = ("opencode", "opencode-aisdk");

impl Session<'_> {
    /// Offers the message `id` to capture as the `text` that this session's user typed.
    async fn type_text(&self, (id, text): (&str, &str)) {
        let mut capture = route_request("memory.capture", &self.id, self.project);
        capture["messages"] = json!([{"id": id, "role": "user", "text": text}]);
        let accepted = self.send(capture).await.expect("an answer");
        let jobs = accepted["jobs"].as_array().map(Vec::len);
        assert_eq!(
            (&accepted["state"], jobs),
            (&json!("accepted"), Some(1)),
            "{accepted}"
        );
    }

    /// The answer to this route's `memory.capture.next`: work to send to a model, or how many of its sources wait.
    async fn next_work(&self) -> Value {
        let next = route_request("memory.capture.next", &self.id, self.project);
        self.send(next).await.expect("an answer")
    }

    /// The capture work of this session's route, which offers `text` alone, and that message's id in it.
    async fn take_text(&self, text: &str) -> (Value, Value) {
        let work = self.next_work().await;
        assert_eq!(work["state"], "work", "{work}");
        let prompt = work["prompt"].as_str().expect("a prompt");
        let prompt: Value = serde_json::from_str(prompt).expect("a JSON prompt");
        let offered = prompt["messages"].as_array().expect("the offered messages");
        let [message] = &offered[..] else {
            panic!("not one offered message: {prompt}");
        };
        assert_eq!(
            (&message["role"], &message["text"]),
            (&json!("user"), &json!(text)),
            "{prompt}"
        );
        let id = message["id"].clone();
        (work, id)
    }

    /// Types the message `typed`, and submits it as [`Self::submit_text`] says.
    async fn state(&self, typed: (&str, &str), content: &str) {
        self.type_text(typed).await;
        self.submit_text(typed.1, content).await;
    }

    /// Takes the work of the message `text` and submits an extraction that the probe writes itself, the rule `content`
    /// with the whole message as its quotation, so it shows nothing of what a model extracts. `processed` acknowledges the
    /// proposal and no stored record: a caller reads the rule back.
    async fn submit_text(&self, text: &str, content: &str) {
        let (work, id) = self.take_text(text).await;
        let memory = json!({
            "category": "PROJECT_RULES",
            "content": content,
            "quote": text,
            "speaker": "user",
            "lifetime": "lasting",
        });
        let decisions = json!([{"message_id": id, "memories": [memory]}]);
        let extraction = json!({"version": 1, "decisions": decisions});
        let mut submit = route_request("memory.capture.submit", &self.id, self.project);
        submit["lease"] = work["lease"].clone();
        submit["model"] = work["model"].clone();
        submit["output"] = json!(extraction.to_string());
        let processed = self.send(submit).await.expect("an answer");
        assert_eq!(processed["state"], "processed", "{processed}");
    }

    /// The answer to a pass of one user message, for which the daemon read the project's memory and whose recipe a
    /// client can apply, with that message in its result. The profile `owned-llmrunner` queues no source for capture.
    async fn pass(&self) -> Value {
        let asked = "Please tidy the README headings.";
        let request = self.window(&[("m-1", asked)]);
        let answer = self.send(request.clone()).await.expect("an answer");
        assert_eq!(
            (&answer["status"], &answer["project_memory"]["kind"]),
            (&json!("ok"), &json!("canonical")),
            "{answer}"
        );
        let served = applied_messages(&request, &answer);
        assert!(json!(served).to_string().contains(asked), "{answer}");
        answer
    }
}

/// The answer to a route's `memory.capture.next` where nothing waits for it, which tells of no other's source.
fn no_work() -> Value {
    json!({"state": "ready", "completed": 0, "failed": 0, "pending": 0})
}

/// The strings of `answer` that hold [`RULE`], the names of its members among them.
fn holding_rule(answer: &Value) -> Vec<&str> {
    match answer {
        Value::String(text) if text.contains(RULE) => vec![text],
        Value::Array(values) => values.iter().flat_map(holding_rule).collect(),
        Value::Object(members) => (members.iter())
            .flat_map(|(name, value)| {
                let name = name.contains(RULE).then_some(name.as_str());
                name.into_iter().chain(holding_rule(value))
            })
            .collect(),
        _ => Vec::new(),
    }
}

#[test]
fn a_member_named_by_the_rule_holds_it() {
    let name = format!("- {RULE}");
    let answer = json!([{ "text": RULE, name.clone(): ["another text"] }]);
    let held: BTreeSet<&str> = holding_rule(&answer).into_iter().collect();
    assert_eq!(held, BTreeSet::from([RULE, &name]));
}

/// What stands between the first `<tag>` of `text` and the `</tag>` behind it.
fn within<'a>(text: &'a str, tag: &str) -> Option<&'a str> {
    let (_, rest) = text.split_once(&format!("<{tag}>"))?;
    Some(rest.split_once(&format!("</{tag}>"))?.0)
}
