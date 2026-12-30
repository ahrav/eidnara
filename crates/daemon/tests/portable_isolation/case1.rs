use std::collections::BTreeSet;

use daemon::kernel_route_fixtures::route_request;
use portable_gateway::SeedStanding;
use serde_json::{Value, json};

use super::harness::{
    ALIKE, KERNEL_STORE, MEMORY_STORE, Session, SessionRows, Site, Table, Who, assert_missing,
    attribution, content, ended, found, real_build, set,
};
use super::support::applied::applied_messages;

const LEDGER: &str = "alice keeps the harbor ledger in the blue drawer";

const NAMES: [&str; 19] = [
    "1.1", "1.2", "1.3", "1.4", "1.5", "1.6", "1.7", "1.8", "1.9", "1.10", "1.11", "1.12", "1.13",
    "1.14", "1.15", "1.16", "1.17", "1.18", "1.19",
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
    offered_twice(&site, &mut table).await;
    table.finish(&NAMES);
}

/// The rule alice types for her own notes.
const RULE: &str = "Write my hand-off notes in French and address them to Alice.";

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
    alice.state_rule().await;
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
        alice.type_rule().await;
        assert_eq!(bob.next_work().await, nothing, "probe {name}");
        alice.take_rule().await;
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

/// Row 1.19. A plugin that got no answer offers its user's message again, and here names the session's model beside it
/// the second time. The same words under another message id are a second message. Rejects a job id that takes anything of
/// the call beside the message, and one that leaves the message's id out.
async fn offered_twice(site: &Site, table: &mut Table) {
    let project = site.project("berth-app");
    let session = Session::open(site, &project, PI, "1.19", Some("alice")).await;
    let first = session.taken(("typed-1", RULE)).await;
    let mut again = route_request("memory.capture", &session.id, &project);
    again["messages"] = json!([{"id": "typed-1", "role": "user", "text": RULE}]);
    again["model"] = json!("test/model");
    let again = session.send(again).await.expect("1.19: an answer");
    assert_eq!(again, first, "1.19: the message offered again");
    let typed = |id: &str| (id.to_owned(), RULE.to_owned());
    assert_eq!(session.queued(), [typed("typed-1")], "1.19");
    // A real build's daemon has no model here, so it gives no work.
    if !real_build() {
        session.take_rule().await;
    }
    let other = session.taken(("typed-2", RULE)).await;
    assert_ne!(other["jobs"], first["jobs"], "1.19: another message");
    let both = ["typed-1", "typed-2"].map(typed);
    assert_eq!(session.queued(), both, "1.19");
    table.same(
        "1.19",
        "alice's route offers the rule she typed to capture, and offers it again under its message id, the second time \
         with the session's model beside it",
        "one job, the same both times, and the session's queue holds the message once",
        "one offered message",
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
        let (sent, answered) = if !real_build() {
            for (turn, typist, reader) in [("a", first, second), ("b", second, first)] {
                let project = site.project(&format!("names-{name}-{turn}"));
                let id = |session: &str| format!("{session}-{name}-{turn}");
                let owner = Session::open(site, &project, PI, &id("owner"), Some(typist)).await;
                let later = Session::open(site, &project, PI, &id("later"), Some(typist)).await;
                let other = Session::open(site, &project, PI, &id("other"), Some(reader)).await;
                owner.type_rule().await;
                assert_eq!(other.next_work().await, no_work(), "probe {name}");
                owner.submit_rule().await;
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

/// The harness name and the serializer profile of this case's sessions.
const PI: (&str, &str) = ("pi", "owned-llmrunner");

impl Session<'_> {
    /// Offers [`RULE`] to capture as the message this session's user typed.
    async fn type_rule(&self) {
        self.taken(("typed-1", RULE)).await;
    }

    /// The capture work of this session's route, which offers [`RULE`] alone, and that message's id in it.
    async fn take_rule(&self) -> (Value, Value) {
        let work = self.next_work().await;
        let offered = self.offered(&work);
        let [message] = &offered[..] else {
            panic!("{}: not one offered message: {work}", self.id);
        };
        assert_eq!(
            (&message["role"], &message["text"]),
            (&json!("user"), &json!(RULE)),
            "{}: {work}",
            self.id
        );
        let id = message["id"].clone();
        (work, id)
    }

    /// Types [`RULE`], and submits it as [`Self::submit_rule`] says.
    async fn state_rule(&self) {
        self.type_rule().await;
        self.submit_rule().await;
    }

    /// Takes the work of [`RULE`] and submits an extraction that the probe writes itself, so it shows nothing of what a model
    /// extracts. `processed` acknowledges the proposal and no stored record: a caller reads the rule back.
    async fn submit_rule(&self) {
        let (work, id) = self.take_rule().await;
        let memory = json!({
            "category": "PROJECT_RULES",
            "content": "Alice's hand-off notes are in French and addressed to her.",
            "quote": RULE,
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
