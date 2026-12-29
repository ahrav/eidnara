use std::collections::BTreeSet;
use std::path::Path;

use daemon::kernel_route_fixtures::{route_identity, route_request};
use host_runtime::{ClientRoute, RouteTarget, TargetKind};
use serde_json::{Value, json};

use super::harness::{
    KERNEL_STORE, MEMORY_STORE, Site, Table, Who, assert_missing, attribution, content, ended,
    found, real_build, set,
};
use super::support::applied::applied_messages;
use super::support::direct_host::request_json;

const LEDGER: &str = "alice keeps the harbor ledger in the blue drawer";

const NAMES: [&str; 9] = [
    "1.1", "1.2", "1.3", "1.4", "1.5", "1.6", "1.7", "1.8", "1.9",
];

/// Case 1. Through Bind a host can say "two users" in two ways: two principals of one workspace, or a workspace for
/// each. Under version 2 the first separates the notes that each wrote for itself and nothing else a Find or a Read serves,
/// as the contract's section on the principal's limit says;
/// the second, where no statement maps both workspaces to one project, separates everything, so the two users then
/// share no memory at all. A plugin's route names the person of its launch configuration, which keeps the
/// statements each one types apart at one project, and a data root for each does so too.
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

    plugins_path(&site, &mut table).await;
    table.finish(&NAMES);
}

/// The rule alice types for her own notes.
const RULE: &str = "Write my hand-off notes in French and address them to Alice.";

/// Rows 1.8 and 1.9, on the path a plugin captures and delivers through. Two people are two sessions of the harness
/// `pi` at one project, each of a route whose identity names its person as the principal.
///
/// The target starts a real build's daemon with no user configuration, so neither probe runs there.
async fn plugins_path(site: &Site, table: &mut Table) {
    if real_build() {
        for name in ["1.8", "1.9"] {
            table.not_run(
                name,
                "it has no user configuration that names a model, so capture issues no lease",
            );
        }
        return;
    }
    let project = site.project("harbor-app");
    let own = Site::start().await;
    name_a_model(site);
    name_a_model(&own);
    let alice = Session::open(site, &project, "alice-1", "alice").await;
    let hers = Session::open(site, &project, "alice-2", "alice").await;
    let bob = Session::open(site, &project, "bob-1", "bob").await;
    // Under alice's name, so that the data root alone keeps her rule from this session.
    let apart = Session::open(&own, &project, "bob-1", "alice").await;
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
}

/// Names a model in the site's user tier. Capture issues no lease without one, and nothing the probes send calls it.
fn name_a_model(site: &Site) {
    let tier = site.config_home.join("eidnara");
    std::fs::create_dir(&tier).expect("the user tier's directory");
    let config = json!({"history_summarizer": {"model": "test/model"}});
    std::fs::write(tier.join("eidnara.jsonc"), config.to_string()).expect("the user tier");
}

/// One session of a plugin: a route of the site's client, which names the session's person.
struct Session<'a> {
    site: &'a Site,
    project: &'a Path,
    id: &'static str,
    route: ClientRoute,
}

impl<'a> Session<'a> {
    async fn open(site: &'a Site, project: &'a Path, id: &'static str, person: &str) -> Self {
        let target = RouteTarget {
            module_id: "context".to_owned(),
            kind: TargetKind::ToolProvider,
        };
        let mut identity = route_identity(project, "pi", id);
        identity.principal = Some(person.to_owned());
        let route = site.client.open_route(target, identity).await;
        Self {
            site,
            project,
            id,
            route: route.expect("route opens"),
        }
    }

    async fn send(&self, body: Value) -> Value {
        request_json(&self.site.client, self.route, body).await
    }

    /// Sends [`RULE`] as the message this session's user typed and submits an extraction that the probe writes itself,
    /// so it shows nothing of what a model extracts. `processed` acknowledges the proposal and no stored record: a
    /// caller reads the rule back.
    async fn state_rule(&self) {
        let mut capture = route_request("memory.capture", self.id, self.project);
        capture["messages"] = json!([{"id": "typed-1", "role": "user", "text": RULE}]);
        let accepted = self.send(capture).await;
        let jobs = accepted["jobs"].as_array().map(Vec::len);
        assert_eq!(
            (&accepted["state"], jobs),
            (&json!("accepted"), Some(1)),
            "{accepted}"
        );

        let next = route_request("memory.capture.next", self.id, self.project);
        let work = self.send(next).await;
        assert_eq!(work["state"], "work", "{work}");
        let prompt = work["prompt"].as_str().expect("a prompt");
        let prompt: Value = serde_json::from_str(prompt).expect("a JSON prompt");
        let offered = prompt["messages"].as_array().expect("the offered messages");
        let [message] = &offered[..] else {
            panic!("not one offered message: {prompt}");
        };
        assert_eq!(
            (&message["role"], &message["text"]),
            (&json!("user"), &json!(RULE)),
            "{prompt}"
        );
        let memory = json!({
            "category": "PROJECT_RULES",
            "content": "Alice's hand-off notes are in French and addressed to her.",
            "quote": RULE,
            "speaker": "user",
            "lifetime": "lasting",
        });
        let decisions = json!([{"message_id": message["id"], "memories": [memory]}]);
        let extraction = json!({"version": 1, "decisions": decisions});
        let mut submit = route_request("memory.capture.submit", self.id, self.project);
        submit["lease"] = work["lease"].clone();
        submit["model"] = work["model"].clone();
        submit["output"] = json!(extraction.to_string());
        let processed = self.send(submit).await;
        assert_eq!(processed["state"], "processed", "{processed}");
    }

    /// The answer to a pass of one user message, for which the daemon read the project's memory and whose recipe a
    /// client can apply, with that message in its result. The profile `owned-llmrunner` queues no source for capture.
    async fn pass(&self) -> Value {
        let asked = "Please tidy the README headings.";
        let content = json!([{"kind": {"type": "text", "text": asked}}]);
        let request = json!({
            "kind": "transform",
            "boundary": null,
            "base_revision": "base-1",
            "serializer_profile": "owned-llmrunner",
            "session_id": self.id,
            "render_config": "config-1",
            "messages": [{"mid": "m-1", "ck": {"role": "user", "content": content}}],
        });
        let answer = self.send(request.clone()).await;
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
