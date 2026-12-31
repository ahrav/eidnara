use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, Instant};

use daemon::kernel_route_fixtures::{route_identity, route_request, sha256_hex};
use host_runtime::{ClientRoute, RequestOptions, RouteTarget, TargetKind};
use portable_gateway::SeedStanding;
use serde_json::{Value, json};

use super::harness::{
    ALIKE, KERNEL_STORE, MEMORY_STORE, Session, SessionRows, Site, Table, Who, assert_missing,
    attribution, content, ended, found, real_build, set,
};
use super::support::applied::applied_messages;
use super::support::direct_host::{BUDGET, send_body, try_request_json};

const LEDGER: &str = "alice keeps the harbor ledger in the blue drawer";

const NAMES: [&str; 25] = [
    "1.1", "1.2", "1.3", "1.4", "1.5", "1.6", "1.7", "1.8", "1.9", "1.10", "1.11", "1.12", "1.13",
    "1.14", "1.15", "1.16", "1.17", "1.18", "1.19", "1.20", "1.21", "1.22", "1.23", "1.24", "1.25",
];

/// Case 1. Through Bind a host can say "two users" in two ways: two principals of one workspace, or a workspace for
/// each. Under version 2 the first separates the notes that each wrote for itself and nothing else a Find or a Read serves,
/// as the contract's section on the principal's limit says;
/// the second, where no statement maps both workspaces to one project, separates everything, so the two users then
/// share no memory at all. Two principals that read alike and differ in bytes are two. A plugin's route names the person
/// of its launch configuration, which keeps the
/// statements each one types apart at one project, and a data root for each does so too. Two people's routes under one
/// session id at one project share one session, which is the first's: the second's pass and delete are refused.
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
    model_runs(&site, &mut table).await;
    // The deletion's site is its own, and each site's daemon ends with it.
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
    if real_build() {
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
    assert_eq!(apart.rows(), SessionRows::new(), "probe 1.14");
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
    assert_eq!(alice.rows(), SessionRows::new(), "probe 1.12");
    table.same(
        "1.12",
        "alice's route and bob's stand on one project root under one session id, each names its person and sends a \
         pass; bob's then sends `session.delete`",
        "each call of bob's refused with `session_unresolved`, and the rows of alice's session stand",
        "the same",
    );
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
    // A real build's daemon has no model here, so it gives no work.
    if !real_build() {
        session.take_text(RULE).await;
    }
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

/// Rows 1.24 and 1.25, on the module `model_execution`, to which no plugin and no gateway opens a route. A run is
/// alice's, whose route began it. The answers to each second route's four calls and to her own later route are held
/// together, so one failure shows them all. A build that finds a session by its root, harness and name alone fails at
/// the first subscription, and one whose delete alone does so fails at what alice reads behind the deletes.
///
/// A real build's daemon has no runner here, so a send begins no run there and none of them runs.
async fn model_runs(site: &Site, table: &mut Table) {
    if real_build() {
        for name in ["1.24", "1.25"] {
            table.not_run(name, "it has no runner, so a send begins no run");
        }
        return;
    }
    let project = site.project("quay-app");
    let prompt = "Name the tide that alice waits for.";
    let alice = ModelRoute::open(site, &project, "run-1", Some("alice")).await;
    let run = alice.call(send_body(prompt)).await["run_id"].clone();
    let units = alice.units().await;
    let kinds: Vec<_> = (units.as_array().expect("her run's units").iter())
        .map(|item| &item["unit"]["type"])
        .collect();
    assert_eq!(kinds, ["run_started", "assistant_message", "run_finished"]);

    let own = ModelRoute::open(site, &project, "run-2", Some("bob")).await;
    let answered = [own.units().await, own.state(&run).await];
    assert_eq!(answered, ["host.run_missing", "missing"], "probe 1.25");
    table.same(
        "1.25",
        "alice's route to `model_execution` begins a run; bob's, at the same project root under a session name of its own, \
         subscribes and asks for the status of her run",
        "`run_missing`, `missing`",
        "nothing of her run",
    );

    let mut answered = Vec::new();
    let mut runs = BTreeSet::from([run.to_string()]);
    for person in [Some("bob"), None] {
        let second = ModelRoute::open(site, &project, "run-1", person).await;
        let read = second.units().await;
        let state = second.state(&run).await;
        let mut sent = second.call(send_body(prompt)).await;
        if sent["run_id"].is_string() && runs.insert(sent["run_id"].to_string()) {
            sent = json!("a run of its own");
        }
        let deleted = second.call(json!({"method": "session.delete"})).await;
        answered.push(json!([person, read, state, sent, deleted]));
    }
    let later = ModelRoute::open(site, &project, "run-1", Some("alice")).await;
    answered.push(json!([later.units().await, later.state(&run).await]));
    let served = json!({"ok": true});
    let expected = json!([
        [
            "bob",
            "host.run_missing",
            "missing",
            "a run of its own",
            served
        ],
        [
            null,
            "host.run_missing",
            "missing",
            "a run of its own",
            served
        ],
        [units, "completed"],
    ]);
    assert_eq!(json!(answered), expected, "probe 1.24, runs {runs:?}");
    table.same(
        "1.24",
        "alice's route to `model_execution` begins a run; under her project root, harness and session name a route that \
         names bob and then one that names nobody each subscribe, ask for the status of her run, send her prompt and \
         send `session.delete`",
        "each is answered `run_missing` and `missing`, begins a run of its own and has its delete served; a later route \
         of alice's is given the units of her run, which is `completed`",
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

    /// The state that `run.status` answers for `run`, or the code of its refusal.
    async fn state(&self, run: &Value) -> Value {
        let status = json!({"method": "run.status", "params": {"run_id": run}});
        let answer = self.call(status).await;
        answer.get("state").cloned().unwrap_or(answer)
    }

    /// The units that a subscription is sent until its run ends, or the code of its refusal.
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
                Err(error) => return json!(error.code()),
            }
        }
    }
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
        let (sent, answered) = if !real_build() {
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

/// Rows 1.19 to 1.22, on a site of their own whose user tier turns source capture on. A session that names no person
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
    if real_build() {
        for name in ["1.19", "1.20", "1.21", "1.22"] {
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
    let left = words(site.scan(CITED.1, &[]));
    assert!(left.iter().all(|place| *place == file), "{left:?}");
    table.same(
        "1.22",
        "a memory cites the deleted session's second message; the memory is erased behind the delete, and the data root \
         is searched for the message",
        "the message's evidence row has ended behind the erase's `done`, and no place but the message's file, which this \
         daemon's collector keeps, holds its words",
        "the message ends once its session is deleted and the memory that cites it is erased",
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

/// The harness name and the serializer profile of this case's sessions, but for those of 1.19 to 1.22.
const PI: (&str, &str) = ("pi", "owned-llmrunner");

/// Those of 1.19 to 1.22: source capture reads a native window alone, and OpenCode's plugin sends `session.delete` where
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
