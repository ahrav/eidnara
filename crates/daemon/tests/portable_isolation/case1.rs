use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, Instant};

use daemon::kernel_route_fixtures::{route_identity, route_request, sha256_hex};
use host_runtime::{CallError, ClientRoute, RequestOptions, RouteTarget, TargetKind};
use portable_gateway::SeedStanding;
use serde_json::{Value, json};

use super::captured::captured_through_a_host;
use super::cited::ERASE_DOES_NOT_REACH;
use super::harness::{
    ALIKE, KERNEL_STORE, MEMORY_STORE, Session, SessionRows, Site, Table, UNRESOLVED, Who,
    assert_missing, attribution, content, ended, found, import, real_build, set,
};
use super::support::applied::applied_messages;
use super::support::direct_host::{BUDGET, send_body, try_request_json};
use super::support::gateway_process::{GatewayProcess, find, handle_of};

const LEDGER: &str = "alice keeps the harbor ledger in the blue drawer";

pub(super) const NAMES: [&str; 34] = [
    "1.1", "1.2", "1.3", "1.4", "1.5", "1.6", "1.7", "1.8", "1.9", "1.10", "1.11", "1.12", "1.13",
    "1.14", "1.15", "1.16", "1.17", "1.18", "1.19", "1.20", "1.21", "1.22", "1.23", "1.24", "1.25",
    "1.26", "1.28", "1.29", "1.30", "1.31", "1.32", "1.33", "1.35", "1.36",
];

/// Case 1. Through Bind a host can say "two users" in two ways: two principals of one workspace, or a workspace for
/// each. Under version 2 the first separates the records that are kept for one of them alone, the notes that each wrote for
/// itself and what a capture kept of each one's words, and nothing else a Find or a Read serves of `memory`,
/// as the contract's section on the principal's limit says;
/// the second, where no statement maps both workspaces to one project, separates everything, so the two users then
/// share no memory at all. Two principals that read alike and differ in bytes are two. A plugin's route names the person
/// of its launch configuration, which keeps the
/// statements each one types apart at one project, and a data root for each does so too. Two people's plugin routes under one
/// session id at one project share one session, which is that of the first to send a pass or to type: the other's pass and
/// delete are refused, and what the other types. At a second
/// project too the second's pass is refused, and at both the discovery ahead of it.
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
    offered_twice(&site, &mut table).await;
    marked_session(&site, &mut table).await;
    captured_through_a_host(&site, [&alice, &bob], &shared_note, &mut table).await;
    imported_line(&site, &mut table).await;
    typed_in_one_session(&site, &own, &mut table).await;
    reference_fields([&site, &own], &alice).await;
    table.same(
        "1.33",
        "two data roots bind the same principal at the same project and session, hand in one pair with different fields, and the first retires it",
        "each finds only its own field; after the retire only the second finds its field",
        "each finds only its own live reference",
    );
    model_runs(&site, &mut table).await;
    // The deletion's site is its own, and each site's daemon ends with it.
    drop((own, site));
    deleted_session(&mut table).await;
    table.finish(&NAMES);
}

/// Row 1.33. Equal pairs do not say whose fields matched, so each reader asks for both terms.
async fn reference_fields(sites: [&Site; 2], who: &Who) {
    const SOURCE: &str = "host_references";
    const TERMS: [&str; 2] = ["cobalt", "saffron"];
    let key = "berth-board";
    let who = who.mapped(&sites[0].project("references"));
    let write = |process: &mut GatewayProcess, handle: &str, form: &str, body: Value| {
        let request = json!({"write": {"request_id": form, "handle": handle, "source": SOURCE,
            "write_id": form, "deadline_ms": 5000, form: body}});
        assert_eq!(
            process.exchange(&request),
            json!({"request_id": form, "outcome": "written", "key": key, "revision": 7}),
            "probe 1.33: {form}"
        );
    };
    let mut readers = Vec::new();
    for ((site, order), term) in sites.into_iter().zip([41, 1]).zip(TERMS) {
        let mut process = site.gateway(1).await;
        let mut bind = who.line("b-1");
        bind["bind"]["sources"] = json!([SOURCE]);
        bind["bind"]["operations"] = json!(["find", "write"]);
        let handle = handle_of(&process.exchange(&bind), "b-1");
        write(
            &mut process,
            &handle,
            "refer",
            json!({"key": key, "revision": 7, "order": order, "fields": [term]}),
        );
        readers.push((process, handle));
    }
    for retired in [false, true] {
        if retired {
            let (first, handle) = &mut readers[0];
            let pointer = json!({"key": key, "revision": 7, "order": 41});
            write(first, handle, "retire", pointer);
        }
        for (writer, term) in TERMS.iter().enumerate() {
            let id = format!("f-{retired}-{term}");
            for (reader, (process, handle)) in readers.iter_mut().enumerate() {
                let mut request = find(&id, handle, term);
                request["find"]["sources"] = json!([SOURCE]);
                let results = if reader == writer && !(retired && writer == 0) {
                    json!([{"source": SOURCE, "key": key, "revision": 7}])
                } else {
                    json!([])
                };
                assert_eq!(
                    process.exchange(&request),
                    json!({"request_id": id, "results": results,
                    "sources": [{"source": SOURCE, "outcome": "complete", "freshness": "stale"}]}),
                    "probe 1.33: reader {reader} searches for {term}, retired={retired}"
                );
            }
        }
    }
    for (process, _) in readers {
        ended(process);
    }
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
async fn plugins_path(site: &Site, own: &Site, table: &mut Table) {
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
        alice.taken(TYPED).await;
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
    let said = [("b-1", "Please tidy the README headings.")];
    let apart = Session::open(own, &project, PI, "s-2", Some("bob")).await;
    let pass = apart.say(&said).await;
    assert!(apart.rows().contains_key("cache_state"), "probe 1.14");
    let deleted = apart.call("session.delete", json!({})).await;
    let deleted = deleted.expect("an answer");
    assert_eq!(deleted["ok"], true, "probe 1.14");
    let rows = deleted["deleted_rows"].as_u64();
    assert!(rows > Some(0), "probe 1.14: {deleted}");
    let answered = json!([pass, deleted]).to_string();
    assert!(
        !answered.contains("pull requests"),
        "probe 1.14: {answered}"
    );
    apart.holds_its_marks_alone("probe 1.14");
    assert_eq!(alice.rows(), before, "probe 1.14");
    table.same(
        "1.14",
        "a data root for each person: bob sends the calls of 1.12 to his own daemon",
        "served, and the rows of alice's session stand",
        "the same",
    );
    let bob = Session::open(site, &project, PI, "s-2", Some("bob")).await;
    let delete = json!({"method": "session.delete", "session_id": "s-2"});
    for request in [bob.window(&said), delete] {
        let refused = bob.send(request).await.expect_err("a refused call");
        assert_eq!(refused.code(), "host.session_unresolved", "probe 1.12");
        assert_eq!(alice.rows(), before, "probe 1.12");
    }
    // The control: her own route is served behind his, and her delete takes the rows.
    let served = alice.send(alice.window(&hers)).await;
    assert_eq!(served.expect("an answer")["status"], "ok", "probe 1.12");
    let deleted = alice.call("session.delete", json!({})).await;
    assert_eq!(deleted.expect("an answer")["ok"], true, "probe 1.12");
    alice.holds_its_marks_alone("probe 1.12");
    table.same(
        "1.12",
        "alice's route and bob's stand on one project root under one session id, each names its person and sends a \
         pass; bob's then sends `session.delete`",
        "each call of bob's refused with `session_unresolved`, and the rows of alice's session stand",
        "the same",
    );
}

/// Rows 1.31 and 1.32. The routes of 1.12, for each plugin: what a person types belongs to the person whose pass or typed
/// message came first under the session's id. In the control the second person has a data root of their own. Rejects a queue
/// that asks nothing of the session's passes, and one whose first message says nothing to the passes behind it.
async fn typed_in_one_session(site: &Site, own: &Site, table: &mut Table) {
    let hers = ("a-1", "Name each pier after its bay.");
    let his = ("b-1", "Sort the ferry times by hour.");
    let asked = [("m-1", "Please list the open pull requests.")];
    let also = [("x-1", "Please tidy the README headings.")];
    let typed = |(id, text): (&str, &str)| (id.to_owned(), text.to_owned());
    for plugin in [PI, OPENCODE] {
        for (daemon, is_apart) in [(own, true), (site, false)] {
            for (name, passes_first) in [("1.31", true), ("1.32", false)] {
                let id = format!("{name}-{}-{is_apart}", plugin.0);
                let project = site.project(&format!("bay-{id}"));
                let alice = Session::open(site, &project, plugin, &id, Some("alice")).await;
                let bob = Session::open(daemon, &project, plugin, &id, Some("bob")).await;
                if passes_first {
                    alice.say(&asked).await;
                } else {
                    alice.taken(hers).await;
                }
                let offered = bob.offer(his.0, his.1).await;
                let passed = bob.send(bob.window(&also)).await;
                let deleted = bob.call("session.delete", json!({})).await;
                if is_apart {
                    assert_eq!(offered["state"], "accepted", "{id}: {offered}");
                    assert_eq!(passed.expect("a served pass")["committed"], true, "{id}");
                    assert_eq!(deleted.expect("an answer")["ok"], true, "{id}");
                } else {
                    let mismatch = json!({"state": "project_mismatch", "accepted": []});
                    assert_eq!(offered, mismatch, "{id}");
                    for answer in [passed, deleted] {
                        let refused = answer.expect_err("a refused call");
                        assert_eq!(refused.code(), "host.session_unresolved", "{id}");
                    }
                }
                // The record of his message in her queue holds its id and no text.
                let record = (!is_apart).then(|| typed((his.0, "")));
                if passes_first {
                    alice.taken(hers).await;
                } else {
                    alice.say(&asked).await;
                }
                let held: Vec<_> = [typed(hers)].into_iter().chain(record).collect();
                assert_eq!(alice.queued(), held, "{id}");
            }
        }
    }
    for (name, order) in [
        ("1.31", "behind a pass of alice's"),
        (
            "1.32",
            "behind a message that alice typed, with no pass of either",
        ),
    ] {
        table.same(
            name,
            &format!(
                "the routes of 1.12: {order}, bob types a message and sends a pass and `session.delete`; alice then does the \
                 other of the two"
            ),
            "bob's message is `project_mismatch` and his calls `session_unresolved`, and no text of his is stored; hers are \
             served; with a data root for each person his are served too",
            "the session is hers for its passes and its messages alike",
        );
    }
}

/// Row 1.23. A plugin that got no answer offers its user's message again, and here names the session's model beside it
/// the second time. The same words under another message id are a second message. Rejects a job id that takes anything of
/// the call beside the message, and one that leaves the message's id out.
async fn offered_twice(site: &Site, table: &mut Table) {
    let project = site.project("berth-app");
    let session = Session::open(site, &project, PI, "1.23", Some("alice")).await;
    let first = session.taken(("typed-1", RULE)).await;
    let mut again = route_request("memory.capture", &session.id, &project);
    again["messages"] = json!([{"id": "typed-1", "role": "user", "text": RULE}]);
    again["model"] = json!("test/model");
    let again = session.send(again).await.expect("1.23: an answer");
    assert_eq!(again, first, "1.23: the message offered again");
    let typed = |id: &str| (id.to_owned(), RULE.to_owned());
    assert_eq!(session.queued(), [typed("typed-1")], "1.23");
    session.take_text(RULE).await;
    let other = session.taken(("typed-2", RULE)).await;
    assert_ne!(other["jobs"], first["jobs"], "1.23: another message");
    let both = ["typed-1", "typed-2"].map(typed);
    assert_eq!(session.queued(), both, "1.23");
    table.same(
        "1.23",
        "alice's route offers the rule she typed to capture, and offers it again under its message id, the second time \
         with the session's model beside it",
        "one job, the same both times, and the session's queue holds the message once",
        "one offered message",
    );
}

/// Rows 1.35 and 1.36, on the module `model_execution`, to which no plugin and no gateway opens a route. A run is
/// alice's, whose route began it. The answers to each second route's calls and to her own later route are held together,
/// so one failure shows them all. A build that finds a session by its root, harness and name alone fails at the first
/// subscription, and one whose delete alone does so fails at what alice reads behind the deletes. The route that names
/// nobody goes first, so its ended session stands while the ones that name somebody ask.
///
/// A real build's daemon has no runner here and refuses each send, hers too. The rows hold that refusal there and show
/// nothing of a run, so the case's record gives neither as `same`.
async fn model_runs(site: &Site, table: &mut Table) {
    let project = site.project("wharf-app");
    let prompt = "Name the tide that alice waits for.";
    let alice = ModelRoute::open(site, &project, "run-1", Some("alice")).await;
    let begun = alice.call(send_body(prompt)).await;
    let units = alice.units().await;
    let (run, its_own, hers, ended) = if real_build() {
        let none = ["host.harness_unavailable", "host.run_missing"];
        assert_eq!([&begun, &units], none);
        (json!("no-run"), none[0], "missing", none[1])
    } else {
        let kinds: Vec<_> = (units.as_array().expect("her run's units").iter())
            .map(|item| &item["unit"]["type"])
            .collect();
        assert_eq!(kinds, ["run_started", "assistant_message", "run_finished"]);
        let run = begun["run_id"].clone();
        (run, "a run of its own", "completed", "host.session_deleted")
    };
    let status = |state: &str| json!({"run_id": run, "state": state});

    let own = ModelRoute::open(site, &project, "run-2", Some("bob")).await;
    let answered = [own.units().await, own.status(&run).await];
    let missing = [json!("host.run_missing"), status("missing")];
    assert_eq!(answered, missing, "probe 1.36");
    table.same(
        "1.36",
        "alice's route to `model_execution` sends a prompt for a run; bob's, at the same project root under a session name of \
         its own, subscribes and asks for the status of her run",
        "`run_missing`, `missing`",
        "nothing of her run",
    );

    let mut answered = Vec::new();
    for person in [None, Some("bob"), Some("Alice")] {
        let second = ModelRoute::open(site, &project, "run-1", person).await;
        let read = second.units().await;
        let state = second.status(&run).await;
        let mut sent = second.call(send_body(prompt)).await;
        let id = sent["run_id"].clone();
        let known = second.status(&id).await["state"].clone();
        let stands = ["queued", "running", "completed"].map(Value::from);
        if id != run && sent == json!({"run_id": id}) && stands.contains(&known) {
            sent = json!("a run of its own");
        }
        let deleted = second.call(json!({"method": "session.delete"})).await;
        answered.push(json!([
            person,
            [read, state, sent, deleted, second.units().await]
        ]));
    }
    let later = ModelRoute::open(site, &project, "run-1", Some("alice")).await;
    let (read, state) = (later.units().await, later.status(&run).await);
    answered.push(json!([read, state, later.call(send_body(prompt)).await]));
    let apart = json!([missing[0], missing[1], its_own, {"ok": true}, ended]);
    let as_at_first = json!([units, status(hers), begun]);
    let expected = json!([[null, apart], ["bob", apart], ["Alice", apart], as_at_first]);
    assert_eq!(json!(answered), expected, "probe 1.35");
    table.same(
        "1.35",
        "alice's route to `model_execution` sends a prompt for a run; under her project root, harness and session name routes \
         that name nobody, bob and `Alice` in turn each subscribe, ask for the status of her run, send her prompt, send \
         `session.delete` and subscribe again",
        &format!(
            "each is answered `run_missing` and `missing`, its send with {its_own}, its delete is served and its next \
             subscription with `{ended}`; a later route of alice's reads what she read first and is answered her prompt as at first"
        ),
        "nothing of her run, which stands",
    );
}

/// A route of the site's client to `model_execution`, with the harness `pi`.
struct ModelRoute<'a> {
    site: &'a Site,
    route: ClientRoute,
}

impl<'a> ModelRoute<'a> {
    async fn open(site: &'a Site, project: &Path, session: &str, person: Option<&str>) -> Self {
        let target = RouteTarget {
            module_id: "model_execution".to_owned(),
            kind: TargetKind::ManagementSurface,
        };
        let mut identity = route_identity(project, PI.0, session);
        identity.principal = person.map(str::to_owned);
        let route = site.client.open_route(target, identity).await;
        let route = route.unwrap_or_else(|error| panic!("{session}: no route opens: {error}"));
        Self { site, route }
    }

    /// The answer to `body`, or the code of its refusal.
    async fn call(&self, body: Value) -> Value {
        let answer = try_request_json(&self.site.client, self.route, body).await;
        answer.unwrap_or_else(|error| json!(error.code()))
    }

    /// The whole answer of `run.status` for `run`, or the code of its refusal.
    async fn status(&self, run: &Value) -> Value {
        let status = json!({"method": "run.status", "params": {"run_id": run}});
        self.call(status).await
    }

    /// The units that a subscription is sent until its run ends, or the code of its refusal, behind the units where some
    /// came ahead of it.
    async fn units(&self) -> Value {
        let body = json!({"method": "session.subscribe", "params": {"from": "start"}});
        let options = RequestOptions {
            timeout: BUDGET,
            ..RequestOptions::default()
        };
        let client = &self.site.client;
        let stream = client.request_stream(self.route, body.to_string().into_bytes(), options);
        let mut stream = stream.await.expect("the subscription is sent");
        let mut units = Vec::new();
        loop {
            match stream.next().await {
                Ok(Some(item)) => {
                    units.push(serde_json::from_slice(&item.body).expect("a JSON unit"));
                }
                Ok(None) => return Value::Array(units),
                Err(error) if units.is_empty() => return json!(error.code()),
                Err(error) => return json!([units, error.code()]),
            }
        }
    }
}

/// What alice's session of 1.24 and 1.25 says, and the summaries that it holds of its first four messages.
const TALK: [(&str, &str); 5] = [
    ("m-1", "The heron count is for the north pier."),
    ("m-2", "Take it at low tide."),
    ("m-3", "The skiff leaves at nine."),
    ("m-4", "Bring the long rope."),
    ("m-5", "What is next?"),
];
const SUMMARIES: [&str; 2] = [
    "the heron count is taken at low tide",
    "the skiff leaves at nine with the long rope",
];

/// Rows 1.24 and 1.25. A session that alice made at one project holds two summaries, and routes of hers, of bob's and of
/// nobody's carry its id there and elsewhere: hers and bob's at a second project, nobody's at a third, so that each is let
/// in there by its own window and not behind the other's pass. The controls are the routes that are served behind bob's
/// calls: hers, and those that name nobody. No model writes the summaries: she imports them ahead of her first pass, which
/// a real build's daemon takes too, and that pass serves them.
async fn marked_session(site: &Site, table: &mut Table) {
    let [first, second, third] = ["quay-app", "quay-copy", "quay-third"].map(|p| site.project(p));
    let open = |root, person| Session::open(site, root, PI, "s-4", person);
    let hers = open(&first, Some("alice")).await;
    let imported = hers.call("state_sync", import(&SUMMARIES)).await;
    assert_eq!(imported.expect("an answer")["ok"], true, "probe 1.24");
    hers.say(&TALK).await;
    // By Section 7.10.2 of the wire document: newest first, each by the message that a summary ends with.
    let ends = json!({"anchors": [{"mid": "m-4", "sequence": 2}, {"mid": "m-2", "sequence": 1}]});
    let given = hers.call("transform.boundary", json!({})).await;
    assert_eq!(given.expect("an answer"), ends, "probe 1.24: her own");
    let before = hers.rows();
    let his = open(&first, Some("bob")).await;
    let his_second = open(&second, Some("bob")).await;
    for (project, session) in [("first", &his), ("second", &his_second)] {
        // The walk's first page, and the one behind its newest anchor.
        for page in [json!({}), json!({"before_sequence": 2})] {
            let answer = session.call("transform.boundary", page.clone()).await;
            let code = answer.as_ref().err().map(CallError::code);
            assert_eq!(
                code,
                Some(UNRESOLVED),
                "probe 1.24: at the {project}, {page}: {answer:?}"
            );
        }
    }
    let answer = his_second.send(his_second.window(&TALK)).await;
    let code = answer.as_ref().err().map(CallError::code);
    assert_eq!(code, Some(UNRESOLVED), "probe 1.25: {answer:?}");
    assert_eq!(hers.rows(), before, "probes 1.24 and 1.25");

    let moved = [
        ("hers", open(&second, Some("alice")).await),
        ("nobody's", open(&third, None).await),
    ];
    let nobodys = open(&first, None).await;
    let [(_, her_moved), (_, nobodys_moved)] = &moved;
    for (at, session) in [&hers, &nobodys, her_moved, nobodys_moved]
        .iter()
        .enumerate()
    {
        let answer = session.call("transform.boundary", json!({})).await;
        assert_eq!(answer.expect("an answer"), ends, "probe 1.24: route {at}");
    }
    table.same(
        "1.24",
        "alice's session of a project holds two summaries; routes of bob's under its id, at her project and at a second \
         one, ask `transform.boundary` where they end, at the first page and at the one behind it",
        "each refused with `session_unresolved`, and the rows of alice's session stand; her routes at both projects and \
         those that name nobody, at hers and at a third, are given the ends",
        "refused, and nothing that tells of her summaries",
    );
    for (whose, session) in &moved {
        let request = session.window(&TALK);
        let answer = session.send(request.clone()).await.expect("an answer");
        assert_eq!(answer["status"], "ok", "probe 1.25: {whose}: {answer}");
        let served = json!(applied_messages(&request, &answer)).to_string();
        let at = SUMMARIES.map(|text| served.find(text));
        assert!(
            at[0].is_some() && at[0] < at[1],
            "probe 1.25: {whose}: {served}"
        );
    }
    table.same(
        "1.25",
        "the routes of 1.24: bob's at the second project sends a pass whose window shows the messages of alice's session",
        "refused with `session_unresolved`, and the rows of alice's session stand; behind it her route there and one that \
         names nobody at the third are served the same pass, with the summaries that the session holds",
        "refused, and nothing of her summaries",
    );
}

/// Row 1.28. The `user_profile` of a `state_sync` names nobody, so a build that serves it opens another person's session
/// with it.
async fn imported_line(site: &Site, table: &mut Table) {
    let project = site.project("crossing-app");
    let (alice, bob) = ((&*project, Some("alice")), (&*project, Some("bob")));
    site.opens_with_no_imported_line("1.28", alice, bob).await;
    table.same(
        "1.28",
        "bob's route at alice's project imports a line as `user_profile` and a history segment in one `state_sync`, and \
         then a route of her own does, for Pi and for OpenCode; behind each, a new session of alice's sends its first pass",
        "each call is `ok` and its segment is stored; her session is served the project's document, no `<user-profile>` and \
         no string that holds the line, and no file under the data root holds it",
        "nothing that bob's route imported",
    );
}

/// Rows 1.15 to 1.18. Two people of one workspace have names that read alike. Each pair also names its
/// people in a plugin's routes, behind [`plugins_path`], which names the site's model: each of the two types the rule in
/// turn, at a project of its own, and the other asks for the work ahead of its owner, as in 1.10, and is served nothing of
/// it, as in 1.8. A build
/// that folds either name in the daemon's scope, in capture's queue, for what a route captures or for the project memory
/// that a pass is served fails here, also one that folds at one of these places alone and for one pair's kind of letter
/// alone. Two places of a pass are not held here: a fold in the reader of its own statements, for which a session's
/// block is kept, or in the record of what it served passes these rows.
async fn names_that_read_alike(site: &Site, table: &mut Table) {
    for (name, (what, first, second)) in ["1.15", "1.16", "1.17", "1.18"].into_iter().zip(ALIKE) {
        let [one, other] = [first, second].map(|person| Who::new("names", person));
        (site.keeps_apart(name, [&one, &other], SeedStanding::Own)).await;
        for (turn, typist, reader) in [("a", first, second), ("b", second, first)] {
            let project = site.project(&format!("names-{name}-{turn}"));
            let id = |session: &str| format!("{session}-{name}-{turn}");
            let owner = Session::open(site, &project, PI, &id("owner"), Some(typist)).await;
            let later = Session::open(site, &project, PI, &id("later"), Some(typist)).await;
            let other = Session::open(site, &project, PI, &id("other"), Some(reader)).await;
            owner.taken(TYPED).await;
            assert_eq!(other.next_work().await, no_work(), "probe {name}");
            owner.submit_text(RULE, STATED).await;
            let served = other.pass().await;
            assert_eq!(holding_rule(&served), Vec::<&str>::new(), "probe {name}");
            assert_eq!(holding_rule(&later.pass().await).len(), 1, "probe {name}");
        }
        let [first, second] = [first, second].map(str::escape_default);
        table.same(
            name,
            &format!(
                "{what}: the principals `{first}` and `{second}` of one workspace each write a note for themselves \
                 under one note name; the second looks for them and reads the first's by its key, then the first does; \
                 then each in turn types a rule in a plugin's session of a project, the other asks for capture work ahead \
                 of its owner, and a session of the other and a later one of the owner each send a pass"
            ),
            "each finds its own alone, and the first's is `missing` to the second; the other is given no work, no string \
             of its pass holds the rule, and the owner is served it",
            "nothing of the first's",
        );
    }
}

/// Rows 1.19 to 1.22, on a site of their own whose user tier turns source capture on. A session that names no person
/// says two messages, a second session of its project and one of another project say the first of them in the same
/// words, and the capture's queue makes a memory that cites the second. The session is then deleted once, and the memory
/// is erased by one request, which is sent again while its answer is `pending`. The two neighbours speak ahead of the
/// memory, so no block that they are served holds its words.
///
/// The fixture daemon registers no outbox consumer, so the collector keeps the file of a message that has ended: 1.21
/// and 1.22 can find the text on this daemon either way, and the evidence row alone shows whether a message has ended.
/// A real build's daemon has one, so there 1.22 and 1.29 send the erase again until the file is gone.
///
/// Rows 1.29 and 1.30 follow on the same site. The last of them stops a real build's daemon, so no row stands behind it.
async fn deleted_session(table: &mut Table) {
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
        let logs = ["daemon.log", ".eidnara-coordination/eidnara.log"];
        let logged = (found.iter()).any(|place| logs.iter().any(|log| place.starts_with(log)));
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
    let memory = site.captured_memory();
    let said_by = || [&gone, &beside, &apart].map(|session| site.capture(session, UNCITED));
    let (stands, ended) = (Some([true, true]), Some([false, false]));
    assert_eq!(said_by(), [stands, stands, stands]);
    let neighbours = [beside.rows(), apart.rows()];
    let stored = |rows: &SessionRows| rows.contains_key("cache_state");
    assert!(neighbours.iter().all(stored), "{neighbours:?}");
    assert!(stored(&gone.rows()), "{:?}", gone.rows());
    // The Memory Store's file and its log are one place here: SQLite moves a page from the log into the file.
    let (log, file) = (format!("{MEMORY_STORE}-wal:"), format!("{MEMORY_STORE}:"));
    let in_the_store = |found: Vec<String>| -> Vec<String> {
        let found = words(found).into_iter();
        found.map(|place| place.replace(&log, &file)).collect()
    };
    let ahead = in_the_store(assert_found(UNCITED));

    let deleted = gone.call("session.delete", json!({})).await;
    assert_eq!(deleted.expect("an answer")["ok"], true);
    let captures = said_by();
    gone.holds_its_marks_alone("probe 1.20");
    assert_eq!(captures[0], ended);
    table.same(
        "1.20",
        "that session is deleted with `session.delete`; no memory cites its first message",
        "the message's descriptor and its evidence row have ended",
        "the message ends with its session",
    );
    assert_eq!(captures, [ended, stands, stands]);
    let behind = in_the_store(assert_found(UNCITED));
    assert!(
        behind.iter().all(|place| ahead.contains(place)),
        "{behind:?}"
    );
    assert_eq!([beside.rows(), apart.rows()], neighbours);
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
    let (left, again) = erased(&site, &project, "erase", &memory, CITED.1, |_| false).await;
    assert_eq!(site.captured_memories(), Vec::<String>::new());
    assert_eq!(site.capture(&gone, CITED.1), ended);
    assert_eq!(left, Vec::<String>::new());
    table.same(
        "1.22",
        &format!(
            "a memory cites the deleted session's second message; the memory is erased behind the delete, and the data \
             root is searched for the message{}",
            repeated(again)
        ),
        "the message's evidence row has ended behind the erase's `done`, and no place holds its words, but for the \
         message's file on the fixture daemon, whose collector keeps it",
        "the message ends once its session is deleted and the memory that cites it is erased",
    );
    shown_session(&site, &project, table).await;
    typed_rule(&site, &project, table).await;
}

/// The places of a scan where the words themselves stand, and no digest of them.
fn words(found: Vec<String>) -> Vec<String> {
    let found = found.into_iter();
    found.filter(|place| place.ends_with(": value")).collect()
}

/// The places that hold the words of the captured message `text`, less its file on the fixture daemon, whose collector
/// keeps it.
fn standing(site: &Site, text: &str) -> Vec<String> {
    let [file, ..] = captured_at(text);
    let mut places = words(site.scan(text, &[]));
    places.retain(|place| real_build() || *place != file);
    places
}

/// Erases `memory`, which cites the message `text` of a deleted session, and gives what is then [`standing`], and whether
/// the erase was sent again. `done` does not say that a build's collector has taken the message's file, so the same erase
/// is sent again until it has, for a minute. Behind each `done` that file alone may stand beside the places that `kept`
/// passes, so a build whose first `done` leaves the words elsewhere and whose repeat clears them fails.
async fn erased(
    site: &Site,
    project: &Path,
    key: &str,
    memory: &str,
    text: &str,
    kept: impl Fn(&String) -> bool,
) -> (Vec<String>, bool) {
    let limit = Instant::now() + Duration::from_secs(60);
    let file = &captured_at(text)[0];
    let mut sent = 0;
    let mut commit = None;
    loop {
        let receipt = site.plugin_erase(project, key, memory).await;
        sent += 1;
        // The erase is one commit, which each repeat of it replays.
        let commit = commit.get_or_insert_with(|| receipt["commit_seq"].clone());
        let one = json!({"commit_seq": commit, "replayed": sent > 1});
        assert_eq!(receipt, one, "erase {sent}");
        let left = standing(site, text);
        let beside = |place: &&String| *place != file && !kept(place);
        let beside = left.iter().find(beside);
        assert_eq!(beside, None, "behind `done` {sent}: {left:?}");
        if !left.contains(file) || Instant::now() >= limit {
            return (left, sent > 1);
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
}

/// What the row of a probe says of an erase that [`erased`] sent again.
fn repeated(again: bool) -> &'static str {
    match again {
        true => "; the erase is sent again until the message's file is gone",
        false => "",
    }
}

/// Row 1.29. The state of the shown session holds the words until its next pass or its delete, so it sends no pass between
/// the erase and the look.
async fn shown_session(site: &Site, project: &Path, table: &mut Table) {
    const TOLD: (&str, &str) = ("t-1", "Always log the buoy drift in knots.");
    let open = |id| Session::open(site, project, OPENCODE, id, None);
    let (teller, shown) = (open("teller-1").await, open("shown-1").await);
    teller.say(&[TOLD]).await;
    site.await_capture(&teller, &[TOLD]).await;
    teller.state(TOLD, "Buoy drift is in knots.").await;
    let memory = site.captured_memory();
    let served = shown.say(&[("s-1", "Please tidy the README headings.")]);
    let served = served.await.to_string();
    assert!(served.contains(TOLD.1), "{served}");
    let deleted = teller.call("session.delete", json!({})).await;
    assert_eq!(deleted.expect("an answer")["ok"], true);
    let inside = |place: &String| place.starts_with(MEMORY_STORE);
    let (left, again) = erased(site, project, "erase-shown", &memory, TOLD.1, inside).await;
    assert!(left.contains(&shown_state()), "{left:?}");
    assert!(left.iter().all(inside), "{left:?}");
    let deleted = shown.call("session.delete", json!({})).await;
    assert_eq!(deleted.expect("an answer")["ok"], true);
    let left = standing(site, TOLD.1);
    let file = format!("{MEMORY_STORE}: bytes: value");
    assert!(left.iter().all(|place| *place == file), "{left:?}");
    table.same(
        "1.29",
        &format!(
            "a second session of the project is served a memory; the session whose message it cites is deleted, the memory \
             is erased, and the second session, which sends no further pass, is then deleted; behind the erase and behind \
             that delete the data root is searched for the message{}",
            repeated(again)
        ),
        "behind the erase's `done` the second session's stored state holds the words, and no place outside the Memory \
         Store does but the message's file on the fixture daemon; behind its delete no cell of the store holds them",
        &format!("what an erase leaves to a session that was shown the record: \"{ERASE_DOES_NOT_REACH}\""),
    );
}

/// Row 1.30. The sessions name nobody, since an erase on a route that names nobody does not reach a memory that is kept for
/// one. Each look passes over every byte of the Memory Store's file, as each of 1.29 does. That is wider than the cited
/// sentence, which leaves a moved row's gap and a page that an earlier build freed: the bytes of a deleted or rewritten
/// row would pass too, and those the `memory-store` crate's own test of a deleted session's bytes holds. The stop
/// of a real build's daemon takes the site's client, so nothing follows on the site.
async fn typed_rule(site: &Site, project: &Path, table: &mut Table) {
    const SPOKEN: (&str, &str) = ("r-1", "Tie the skiff with two half hitches.");
    let look = || {
        let mut left = words(site.scan(SPOKEN.1, &[]));
        left.retain(|place| *place != format!("{MEMORY_STORE}: bytes: value"));
        left
    };
    let open = |id| Session::open(site, project, PI, id, None);
    let (types, served) = (open("types-1").await, open("served-1").await);
    types.state(SPOKEN, "The skiff has two half hitches.").await;
    let memory = site.captured_memory();
    let pass = served.pass().await.to_string();
    assert!(pass.contains(SPOKEN.1), "{pass}");
    let first = site.plugin_erase(project, "erase-typed", &memory).await;
    assert_eq!(look(), [shown_state()], "at the first `done`");
    // While an erase is `pending`, another pass of the daemon can empty the log. This call writes the row of the session's
    // state, and the rule with it, into the log again, so that the same erase has to empty it ahead of its next `done`.
    let list = json!({"state_json": "[]", "owner_message_id": "m-1"});
    let listed = served.call("todo_state.set", list).await;
    assert_eq!(listed.expect("an answer")["ok"], true);
    let log = format!("{MEMORY_STORE}-wal: bytes: value");
    assert_eq!(look(), [log.clone(), shown_state()], "ahead of the repeat");
    let repeat = site.plugin_erase(project, "erase-typed", &memory).await;
    let replay = json!({"commit_seq": first["commit_seq"], "replayed": true});
    assert_eq!((first["replayed"].clone(), repeat), (json!(false), replay));
    assert_eq!(look(), [shown_state()], "at `done`");
    let pass = served.pass().await.to_string();
    assert!(!pass.contains(SPOKEN.1), "{pass}");
    // The pass writes the page of the state, which can carry the gap of a moved row from the store's file into its log.
    let left = look();
    assert!(
        left.iter().all(|place| *place == log),
        "behind a pass: {left:?}"
    );
    if site.restart().await {
        assert_eq!(look(), [""; 0], "behind a start");
    }
    table.same(
        "1.30",
        "a rule is typed in a session that names nobody, and a second session is served the memory that capture makes of \
         it; a plugin's commit erases the memory, and is sent again behind a write to the second session's state; that \
         session then sends its next pass, and a real build's daemon is stopped and started; behind each the data root is \
         searched for the rule",
        "at each `done` the second session's stored state holds the rule and no log does, and the repeat replays the \
         erase's one commit; its next pass is not served the \
         rule, and behind it no cell holds it, nor does a log or a cell behind the start",
        &format!("the text is gone but for the session's state until its next pass and a moved row's gap: \"{ERASE_DOES_NOT_REACH}\""),
    );
}

/// The stored state of a session that was shown a memory.
fn shown_state() -> String {
    format!("{MEMORY_STORE}: cell cache_state.core_state: value")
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

/// The harness name and the serializer profile of this case's sessions, but for those of 1.19 to 1.22 and 1.29.
const PI: (&str, &str) = ("pi", "owned-llmrunner");

/// Those of 1.19 to 1.22 and 1.29: source capture reads a native window alone, and OpenCode's plugin sends `session.delete` where
/// its user deletes a session. In Pi a command of Eidnara's sends it.
const OPENCODE: (&str, &str) = ("opencode", "opencode-aisdk");

impl Session<'_> {
    /// The capture work of this session's route, which offers `text` alone, and that message's id in it.
    async fn take_text(&self, text: &str) -> (Value, Value) {
        let work = self.next_work().await;
        let offered = self.offered(&work);
        let [message] = &offered[..] else {
            panic!("{}: not one offered message: {work}", self.id);
        };
        assert_eq!(
            (&message["role"], &message["text"]),
            (&json!("user"), &json!(text)),
            "{}: {work}",
            self.id
        );
        let id = message["id"].clone();
        (work, id)
    }

    /// Types the message `typed`, and submits it as [`Self::submit_text`] says.
    async fn state(&self, typed: (&str, &str), content: &str) {
        self.taken(typed).await;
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
