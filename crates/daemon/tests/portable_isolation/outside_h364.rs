//! Outside seat h364 (explore, fields), a probe that the statement census pointed at. It is no probe of the registry
//! and belongs to no case's table: it shows today's answer and asserts it, so that a changed answer fails here.
//!
//! The memory store's enqueue of a typed message counts the waiting sources of the caller's own queue and of the
//! whole store in one statement (`PENDING_COUNTS_SQL`, `crates/memory-store/src/memory_capture.rs`), and refuses at
//! 1,024 of its own or at 8,192 overall (`docs/host-wire-protocol.md`: "Limits are 1,024 pending sources per project,
//! counted apart for each principal and for the routes that name none, and 8,192 overall"). So where eight queues of
//! one data root are full, a ninth person's first typed message is refused with `queue_full` though nothing of that
//! person's waits: the answer tells of the others' queues, and the person's words are not queued.

use daemon::kernel_route_fixtures::route_request;
use serde_json::{Value, json};

use super::harness::{Session, Site, real_build};

/// The harness name and the serializer profile of the sessions, as case 1 opens them.
const PI: (&str, &str) = ("pi", "owned-llmrunner");

/// The bound of one queue and of the whole store, as the wire document gives them.
const PER_QUEUE: usize = 1_024;
const OVERALL: usize = 8_192;

/// Offers the messages `from..to` of `session` to capture, 32 a request, and returns how many were accepted and the
/// state of the last answer.
async fn offer(session: &Session<'_>, from: usize, to: usize) -> (usize, Value) {
    let mut accepted = 0;
    let mut last = Value::Null;
    let mut next = from;
    while next < to {
        let end = (next + 32).min(to);
        let messages: Vec<Value> = (next..end)
            .map(|n| {
                let text = format!("{} keeps note {n} of the harbor ledger", session.id);
                json!({"id": format!("{}-m-{n}", session.id), "role": "user", "text": text})
            })
            .collect();
        let mut capture = route_request("memory.capture", &session.id, session.project);
        capture["messages"] = json!(messages);
        let answer = session.send(capture).await.expect("an answer");
        let taken = match answer["state"].as_str() {
            Some("accepted") => answer["jobs"].as_array().map_or(0, Vec::len),
            _ => answer["accepted"].as_array().map_or(0, Vec::len),
        };
        accepted += taken;
        last = answer;
        if last["state"] != "accepted" {
            break;
        }
        next = end;
    }
    (accepted, last)
}

/// The answer to `memory.capture.status` on the session's route.
async fn status(session: &Session<'_>) -> Value {
    let request = route_request("memory.capture.status", &session.id, session.project);
    session.send(request).await.expect("an answer")
}

#[tokio::test]
async fn h364_the_overall_bound_of_the_capture_queue_refuses_a_person_whose_own_queue_is_empty() {
    if real_build() {
        println!(
            "h364: not run on a real build's daemon, which gets no user configuration that names a model here"
        );
        return;
    }
    let (site, apart) = (Site::start().await, Site::start().await);
    site.name_a_model();
    apart.name_a_model();

    // Eight people of one data root, each in a project of their own, type until their queue is full.
    let mut filled = 0;
    for person in 0..OVERALL / PER_QUEUE {
        let project = site.project(&format!("app-{person}"));
        let name = format!("person-{person}");
        let id = format!("fill-{person}");
        let session = Session::open(&site, &project, PI, &id, Some(&name)).await;
        let (accepted, last) = offer(&session, 0, PER_QUEUE).await;
        assert_eq!(
            (accepted, &last["state"]),
            (PER_QUEUE, &json!("accepted")),
            "{name}: {last}"
        );
        filled += accepted;
        if person == 0 {
            // The queue's own bound, which the wire document gives: the 1,025th of one queue is refused.
            let (over, refused) = offer(&session, PER_QUEUE, PER_QUEUE + 1).await;
            println!("h364: the 1,025th message of person-0's own queue: {refused}");
            assert_eq!(
                (over, &refused["state"]),
                (0, &json!("queue_full")),
                "{refused}"
            );
        }
    }
    assert_eq!(filled, OVERALL);

    // A ninth person, in a project of their own, has typed nothing so far.
    let project = site.project("bobs-app");
    let bob = Session::open(&site, &project, PI, "bob-1", Some("bob")).await;
    let before = status(&bob).await;
    println!("h364: bob's memory.capture.status ahead of his first message: {before}");
    assert_eq!(before["pending"], 0, "{before}");
    let (accepted, refused) = offer(&bob, 0, 1).await;
    println!("h364: bob's first typed message, on the data root that the eight share: {refused}");
    let after = status(&bob).await;
    println!("h364: bob's memory.capture.status behind it: {after}");
    assert_eq!(
        (accepted, &refused["state"], &after["pending"]),
        (0, &json!("queue_full"), &json!(0)),
        "{refused}; {after}"
    );

    // The control: the same route and message under a data root of his own.
    let own_project = apart.project("bobs-app");
    let own = Session::open(&apart, &own_project, PI, "bob-1", Some("bob")).await;
    let (accepted, taken) = offer(&own, 0, 1).await;
    println!("h364: the same message under a data root of bob's own: {taken}");
    assert_eq!(
        (accepted, &taken["state"]),
        (1, &json!("accepted")),
        "{taken}"
    );
}

/// The harness name and the serializer profile of OpenCode's sessions, as case 1 opens them for 1.19 to 1.22.
const OPENCODE: (&str, &str) = ("opencode", "opencode-aisdk");

/// A line of alice's profile that no other text of the probe holds.
const PROFILE: &str = "alice signs her mails as the harbor master of the east pier";

/// The texts that the pass's answer inserts, joined: the blocks that the session's model is given.
fn inserted(answer: &Value) -> String {
    let mut texts = Vec::new();
    fn walk(value: &Value, texts: &mut Vec<String>) {
        match value {
            Value::String(text) => texts.push(text.clone()),
            Value::Array(values) => values.iter().for_each(|value| walk(value, texts)),
            Value::Object(members) => members.values().for_each(|value| walk(value, texts)),
            _ => {}
        }
    }
    walk(&answer["operations"], &mut texts);
    texts.join("\n")
}

/// The memory store keeps the user's profile in a table with no project, principal or session (`user_memories`), which
/// `state_sync` replaces whole (`replace_authority_user_profile_tx`) and every pass that injects memory reads whole
/// (`load_active_user_memories`, the statement `SELECT content FROM user_memories WHERE status = 'active'`). So the
/// profile that one person's route imports is served to another person's session of another project on that data root.
#[tokio::test]
async fn h364_a_profile_that_one_route_imports_is_served_to_every_session_of_the_data_root() {
    let (site, apart) = (Site::start().await, Site::start().await);
    let (hers, his) = (site.project("alices-app"), site.project("bobs-app"));

    // alice's session, whose route names her, sends a pass and then imports her profile, as `state_sync` takes it.
    let alice = Session::open(&site, &hers, OPENCODE, "alice-1", Some("alice")).await;
    alice
        .say(&[("a-1", "Please tidy the README headings.")])
        .await;
    let import =
        json!({"shadow_generation": 0, "expected_shadow_seq": 0, "user_profile": [PROFILE]});
    let imported = alice.call("state_sync", import.clone()).await;
    println!("h364: alice's state_sync with her profile: {imported:?}");
    assert_eq!(imported.expect("an answer")["ok"], true);

    // bob's session of another project, whose route names him, sends its first pass.
    let bob = Session::open(&site, &his, OPENCODE, "bob-1", Some("bob")).await;
    let served = bob
        .say(&[("b-1", "Please list the open pull requests.")])
        .await;
    let block = inserted(&served);
    let line = block.lines().find(|line| line.contains(PROFILE));
    println!("h364: the line of bob's first pass that holds alice's profile: {line:?}");
    let profile = block.find("<user-profile>").map(|at| &block[at..]);
    let profile = profile.and_then(|text| text.split_once("</user-profile>").map(|(held, _)| held));
    println!("h364: the profile section of bob's first pass: {profile:?}");
    assert!(
        block.contains(PROFILE),
        "bob's pass holds none of alice's profile: {served}"
    );

    // A session that names nobody, in a third project, is served it as well.
    let third = site.project("carols-app");
    let nobody = Session::open(&site, &third, OPENCODE, "carol-1", None).await;
    let served = nobody.say(&[("c-1", "Please run the unit tests.")]).await;
    println!(
        "h364: a session of a third project that names nobody is served it: {}",
        inserted(&served).contains(PROFILE)
    );
    assert!(inserted(&served).contains(PROFILE), "{served}");

    // bob's route replaces the profile of the whole store: alice's next session is served his line and not hers.
    let his_line = "bob reads his mail at the ferry office";
    let replaced =
        json!({"shadow_generation": 0, "expected_shadow_seq": 0, "user_profile": [his_line]});
    let answer = bob.call("state_sync", replaced).await;
    println!("h364: bob's state_sync with a profile of his own: {answer:?}");
    let again = Session::open(&site, &hers, OPENCODE, "alice-2", Some("alice")).await;
    let served = inserted(&again.say(&[("a-2", "Please tidy the changelog.")]).await);
    println!(
        "h364: alice's second session holds her own line: {}, bob's line: {}",
        served.contains(PROFILE),
        served.contains(his_line)
    );
    assert!(
        served.contains(his_line) && !served.contains(PROFILE),
        "{served}"
    );

    // The control: bob's session under a data root of his own is served nothing of alice's.
    let own_project = apart.project("bobs-app");
    let own = Session::open(&apart, &own_project, OPENCODE, "bob-1", Some("bob")).await;
    let served = inserted(
        &own.say(&[("b-1", "Please list the open pull requests.")])
            .await,
    );
    println!(
        "h364: under a data root of bob's own his pass holds alice's line: {}",
        served.contains(PROFILE)
    );
    assert!(!served.contains(PROFILE), "{served}");
}

/// What the first session of the sweep says, under message ids that no other session of the probe uses, and the
/// segment that covers its first two messages. Every text and the segment hold the word `falcon`.
const FIRST_SAID: [(&str, &str); 3] = [
    ("acme-m-1", "Remember the falcon budget."),
    ("acme-m-2", "The falcon ships in march."),
    ("acme-m-3", "What is next for the falcon?"),
];
const FIRST_SEGMENT: &str = "the falcon budget is nine thousand";

/// The marks of the first session that an answer to the second must not hold: a word of each of its texts and of its
/// segment, and the stem of its message ids.
const FIRST_MARKS: [&str; 2] = ["falcon", "acme-m-"];

/// Gives the first session a history segment, as case 6 does: `state_sync` imports it around a `session.recomp`.
async fn fold_first(session: &Session<'_>) {
    let segment = json!({
        "sequence": 1,
        "start_message": 1,
        "end_message": 2,
        "start_message_id": "acme-m-1#0",
        "end_message_id": "acme-m-2#0",
        "content": FIRST_SEGMENT,
        "p1": FIRST_SEGMENT,
    });
    let import = json!({
        "shadow_generation": 0,
        "expected_shadow_seq": 0,
        "seed_boundary_id": "acme-m-2#0",
        "history_segments": [segment],
    });
    for (method, body) in [
        ("state_sync", import.clone()),
        ("session.recomp", json!({"command_id": "c-0"})),
        ("state_sync", import),
    ] {
        let answer = session.call(method, body).await.expect("an answer");
        assert_eq!(answer["ok"], true, "{answer}");
    }
    let served = session.say(&FIRST_SAID).await;
    assert!(served.to_string().contains(FIRST_SEGMENT), "{served}");
}

/// The calls of the sweep: each method of the daemon's dispatch that reads or writes a session's rows, with the
/// smallest body I could give it. A facade call has a tool's name and its arguments in the place of a method.
fn sweep_calls(session: &Session<'_>) -> Vec<(&'static str, Value)> {
    let todo = r#"[{"content":"mail the heron ledger","status":"pending","priority":"high"}]"#;
    let method = |name: &str, mut body: Value| {
        body["method"] = json!(name);
        body["session_id"] = json!(session.id);
        body
    };
    let routed = |name: &str| route_request(name, &session.id, session.project);
    let tool = |name: &str, arguments: Value| json!({"name": name, "arguments": arguments});
    let mut capture = routed("memory.capture");
    capture["messages"] =
        json!([{"id": "globex-x-9", "role": "user", "text": "globex types a line"}]);
    vec![
        ("health", method("health", json!({}))),
        ("status", method("status", json!({}))),
        ("diagnostics", method("diagnostics", json!({}))),
        ("session.status", method("session.status", json!({}))),
        (
            "transform.boundary",
            method("transform.boundary", json!({})),
        ),
        (
            "guidance.get",
            method("guidance.get", json!({"preset": "light"})),
        ),
        (
            "manifest.get",
            method("manifest.get", json!({"preset": "light"})),
        ),
        (
            "transform.ack",
            method("transform.ack", json!({"transform_pass_id": "p-1"})),
        ),
        (
            "transform.nack",
            method("transform.nack", json!({"transform_pass_id": "p-1"})),
        ),
        ("memory.capture.status", routed("memory.capture.status")),
        ("memory.capture.next", routed("memory.capture.next")),
        ("memory.capture", capture),
        (
            "memory_classifier.run_task",
            method("memory_classifier.run_task", json!({})),
        ),
        (
            "eidnara_search",
            tool("eidnara_search", json!({"query": "falcon"})),
        ),
        (
            "eidnara_note",
            tool("eidnara_note", json!({"action": "read"})),
        ),
        (
            "eidnara_memory",
            tool("eidnara_memory", json!({"action": "list"})),
        ),
        (
            "eidnara_reduce",
            tool("eidnara_reduce", json!({"drop": "1"})),
        ),
        ("session.flush", method("session.flush", json!({}))),
        (
            "todo_state.set",
            method(
                "todo_state.set",
                json!({"state_json": todo, "owner_message_id": "x-1"}),
            ),
        ),
        (
            "session.wrapup",
            method("session.wrapup", json!({"command_id": "c-1"})),
        ),
        (
            "session.recomp",
            method("session.recomp", json!({"command_id": "c-1"})),
        ),
        (
            "state_sync",
            method(
                "state_sync",
                json!({"shadow_generation": 0, "expected_shadow_seq": 0}),
            ),
        ),
        (
            "agent_drops.append",
            method(
                "agent_drops.append",
                json!({"drop": "1", "command_id": "c-1"}),
            ),
        ),
        (
            "transform",
            session.window(&[("globex-x-1", "Please tidy the README headings.")]),
        ),
        ("session.delete", method("session.delete", json!({}))),
    ]
}

/// Sends each call of the sweep on `second`'s route and prints, for each, the answer's word, whether the answer
/// holds a mark of the first session, and whether a row of the first session changed. Returns the lines.
async fn sweep(label: &str, first: &Session<'_>, second: &Session<'_>) -> Vec<String> {
    let mut before = first.rows();
    let mut lines = Vec::new();
    for (name, body) in sweep_calls(second) {
        let answer = second.send(body).await;
        let (word, text) = match &answer {
            Ok(value) => {
                let state = value["state"].as_str().or(value["status"].as_str());
                let word =
                    state.map_or_else(|| "served".to_owned(), |state| format!("served ({state})"));
                (word, value.to_string())
            }
            Err(error) => (format!("refused ({})", error.code()), error.to_string()),
        };
        let held: Vec<&str> = FIRST_MARKS
            .into_iter()
            .filter(|mark| text.contains(mark))
            .collect();
        let after = first.rows();
        let changed: std::collections::BTreeSet<&String> = (after.keys().chain(before.keys()))
            .filter(|table| after.get(*table) != before.get(*table))
            .collect();
        let changed: Vec<&String> = changed.into_iter().collect();
        let line = format!(
            "h364 sweep [{label}] {name}: {word}; marks of the first in the answer: {held:?}; tables of the first's \
             session that changed: {changed:?}"
        );
        println!("{line}");
        if !held.is_empty() {
            println!(
                "h364 sweep [{label}] {name}: the answer: {}",
                &text[..text.len().min(600)]
            );
        }
        lines.push(line);
        before = after;
    }
    lines
}

/// The session-keyed tables of the memory store hold no project, and the daemon asks the lineage rule by hand in each
/// handler. The target's probes send nine methods under one session id from a second project (6.11 to 6.21) and from a
/// second person (1.12). This sends each method that I found to act on a session, in both arrangements, and prints
/// what each answers: it asserts that no answer holds a mark of the first session's texts and that none of its rows
/// changes, and it prints the method `transform.boundary`, which answers the first session's message ids.
#[tokio::test]
async fn h364_every_method_of_a_session_under_one_session_id() {
    let site = Site::start().await;
    site.name_a_model();

    // Two projects, one session id, no person named.
    let (acme, globex) = (site.project("acme-tool"), site.project("globex-tool"));
    // A real build's daemon has no model here and takes no segment, so its sessions hold none.
    let folds = !real_build();
    let first = Session::open(&site, &acme, OPENCODE, "s-h364-projects", None).await;
    first.say(&FIRST_SAID).await;
    if folds {
        fold_first(&first).await;
    }
    let second = Session::open(&site, &globex, OPENCODE, "s-h364-projects", None).await;
    let projects = sweep("two projects", &first, &second).await;

    // One project, one session id, two people.
    let harbor = site.project("harbor-tool");
    let hers = Session::open(&site, &harbor, OPENCODE, "s-h364-people", Some("alice")).await;
    hers.say(&FIRST_SAID).await;
    if folds {
        fold_first(&hers).await;
    }
    let his = Session::open(&site, &harbor, OPENCODE, "s-h364-people", Some("bob")).await;
    let people = sweep("two people", &hers, &his).await;

    // Today's answers. Four of the 25 calls are served on the second's route: the three of the capture queue, which
    // asks no lineage, and `transform.boundary`, which answers the first session's message ids by design.
    let served = [
        "transform.boundary",
        "memory.capture.status",
        "memory.capture.next",
        "memory.capture",
    ];
    for line in projects.iter().chain(&people) {
        let name = line
            .split("] ")
            .nth(1)
            .and_then(|rest| rest.split(':').next())
            .expect("a method");
        assert_eq!(line.contains(": served"), served.contains(&name), "{line}");
        assert_eq!(
            line.contains(": refused (host.session_unresolved)"),
            !served.contains(&name),
            "{line}"
        );
        assert!(
            !line.contains("\"falcon\""),
            "an answer holds a text of the first session: {line}"
        );
        assert_eq!(
            line.contains("\"acme-m-\""),
            folds && name == "transform.boundary",
            "{line}"
        );
        let changed = if name == "memory.capture" {
            "changed: [\"memory_capture_jobs\"]"
        } else {
            "changed: []"
        };
        assert!(line.ends_with(changed), "{line}");
    }

    // Behind the second's accepted `memory.capture`, the first session's own typed message is refused: the session's
    // capture identity is the second's now, though the lineage rule holds the session to be the first's.
    for (label, session) in [("two projects", &first), ("two people", &hers)] {
        let (accepted, answer) = offer(session, 0, 1).await;
        println!(
            "h364 sweep [{label}] the first session's own typed message behind the sweep: {answer}"
        );
        assert_eq!(
            (accepted, &answer["state"]),
            (0, &json!("project_mismatch")),
            "{answer}"
        );
    }

    // The control: a session whose id no second route has sent to capture is taken.
    let alone = Session::open(&site, &acme, OPENCODE, "s-h364-control", None).await;
    alone.say(&FIRST_SAID).await;
    let (accepted, answer) = offer(&alone, 0, 1).await;
    println!("h364 sweep [control] a session that no second route captured under: {answer}");
    assert_eq!(
        (accepted, &answer["state"]),
        (1, &json!("accepted")),
        "{answer}"
    );
}

/// The other order of the sweep's finding. The first project's session types a message, which the capture queue
/// takes, and sends no pass; the second project's route then sends a pass under the same session id. The lineage
/// rule knows no root for the id yet, so the pass is the second's, and the first's own pass is refused afterwards:
/// the capture is the first's and the lineage the second's.
#[tokio::test]
async fn h364_a_session_that_typed_first_and_passed_second_under_one_session_id() {
    let site = Site::start().await;
    site.name_a_model();
    let (acme, globex) = (site.project("acme-tool"), site.project("globex-tool"));
    let first = Session::open(&site, &acme, OPENCODE, "s-h364-typed", None).await;
    let (accepted, typed) = offer(&first, 0, 1).await;
    println!("h364 order: the first project's typed message: {typed}");
    assert_eq!(
        (accepted, &typed["state"]),
        (1, &json!("accepted")),
        "{typed}"
    );

    let second = Session::open(&site, &globex, OPENCODE, "s-h364-typed", None).await;
    let pass = second
        .send(second.window(&[("globex-x-1", "Please tidy the README headings.")]))
        .await;
    let word = match &pass {
        Ok(answer) => format!("served (committed: {})", answer["committed"]),
        Err(error) => format!("refused ({})", error.code()),
    };
    println!("h364 order: the second project's pass under the same session id: {word}");
    let (accepted, typed) = offer(&second, 0, 1).await;
    println!("h364 order: the second project's typed message: {typed}");
    let theirs = (accepted, typed["state"].clone());

    let own = first.send(first.window(&FIRST_SAID)).await;
    let own_word = match &own {
        Ok(answer) => format!("served (committed: {})", answer["committed"]),
        Err(error) => format!("refused ({})", error.code()),
    };
    println!("h364 order: the first project's own pass behind it: {own_word}");
    assert_eq!(
        (word.as_str(), theirs, own_word.as_str()),
        (
            "served (committed: true)",
            (0, json!("project_mismatch")),
            "refused (host.session_unresolved)"
        )
    );
}

mod retention {
    //! Behind the retention of the lineage rows. `MemoryStore::open` deletes the rows of `transform_session_roots` that
    //! have been idle for 30 days (`prune_transform_session_roots`, `crates/memory-store/src/lib.rs`), and the lineage
    //! rule holds a session with cache state and no such row to be refused by nothing (`session_lineage`,
    //! `crates/daemon/src/lib.rs`). This probe dates the rows of four sessions back by 31 days in a stopped store of
    //! its own, starts the daemon again, and sends the second route's calls under each session's id once more. It is
    //! no probe of the registry: it prints today's answers and asserts them.

    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};

    use daemon::kernel_route_fixtures::route_identity;
    use host_runtime::{CallError, Client, ClientRoute, RouteTarget, TargetKind};
    use serde_json::{Value, json};

    use super::super::harness::{MEMORY_STORE, real_build};
    use super::super::support::direct_host::{FixtureProcess, try_request_json, wait_for_store};
    use super::super::support::gateway_process::private_dir;
    use super::{FIRST_MARKS, FIRST_SAID, FIRST_SEGMENT};

    const DAY_MS: i64 = 24 * 60 * 60 * 1000;
    /// The four sessions: the second sends a pass of a message of its own; a pass that shows the first's message ids
    /// with other text; `session.delete`; and, at one project, a second person's calls.
    const OWN: &str = "s-h364-aged-own";
    const IDS: &str = "s-h364-aged-ids";
    const DELETED: &str = "s-h364-aged-delete";
    const PEOPLE: &str = "s-h364-aged-people";
    /// A fifth, at one project: the first person writes a note, and the second takes the session and reads it.
    const NOTES: &str = "s-h364-aged-notes";
    const NOTE: &str = "alice notes the falcon tide for herself";

    /// A new directory with a `.git` entry under `root`.
    fn project(root: &Path, name: &str) -> PathBuf {
        let project = root.join(name);
        std::fs::create_dir(&project).expect("a new project");
        std::fs::create_dir(project.join(".git")).expect("the project's .git entry");
        project
    }

    async fn route(
        client: &Client,
        project: &Path,
        session: &str,
        person: Option<&str>,
    ) -> ClientRoute {
        let target = RouteTarget {
            module_id: "context".to_owned(),
            kind: TargetKind::ToolProvider,
        };
        let mut identity = route_identity(project, "opencode", session);
        identity.principal = person.map(str::to_owned);
        client
            .open_route(target, identity)
            .await
            .expect("route opens")
    }

    /// A pass of one user message for each of `said`, in the form that OpenCode's plugin sends.
    fn window(session: &str, said: &[(&str, &str)]) -> Value {
        let messages: Vec<Value> = said
            .iter()
            .map(|(mid, text)| {
                json!({
                    "info": {"id": mid, "sessionID": session, "role": "user", "time": {"created": 1_700_000_000_000_u64}},
                    "parts": [{"type": "text", "text": text}],
                })
            })
            .collect();
        json!({
            "kind": "transform",
            "boundary": null,
            "base_revision": "base-1",
            "serializer_profile": "opencode-aisdk",
            "session_id": session,
            "render_config": "config-1",
            "native_messages": messages,
        })
    }

    fn call(session: &str, method: &str, mut body: Value) -> Value {
        body["method"] = json!(method);
        body["session_id"] = json!(session);
        body
    }

    /// The answer's word, with the marks of the first session that the answer holds.
    fn word(answer: &Result<Value, CallError>) -> String {
        match answer {
            Ok(value) => {
                let text = value.to_string();
                let held: Vec<&str> = FIRST_MARKS
                    .into_iter()
                    .filter(|mark| text.contains(mark))
                    .collect();
                let deleted = value
                    .get("deleted_rows")
                    .map_or_else(String::new, |rows| format!(", deleted_rows: {rows}"));
                format!("served{deleted}; marks of the first in the answer: {held:?}")
            }
            Err(error) => format!("refused ({})", error.code()),
        }
    }

    /// The first route's three messages and the segment over the first two, as case 6 gives a session one.
    async fn converse_and_fold(client: &Client, first: ClientRoute, session: &str) {
        let said = try_request_json(client, first, window(session, &FIRST_SAID))
            .await
            .expect("a pass");
        assert_eq!(said["committed"], true, "{said}");
        let segment = json!({
            "sequence": 1, "start_message": 1, "end_message": 2,
            "start_message_id": "acme-m-1#0", "end_message_id": "acme-m-2#0",
            "content": FIRST_SEGMENT, "p1": FIRST_SEGMENT,
        });
        let import = json!({
            "shadow_generation": 0, "expected_shadow_seq": 0,
            "seed_boundary_id": "acme-m-2#0", "history_segments": [segment],
        });
        for (method, body) in [
            ("state_sync", import.clone()),
            ("session.recomp", json!({"command_id": "c-0"})),
            ("state_sync", import),
        ] {
            let answer = try_request_json(client, first, call(session, method, body))
                .await
                .expect("an answer");
            assert_eq!(answer["ok"], true, "{answer}");
        }
        let served = try_request_json(client, first, window(session, &FIRST_SAID))
            .await
            .expect("a pass");
        assert!(served.to_string().contains(FIRST_SEGMENT), "{served}");
    }

    /// What the stopped or running store holds of `session`: the roots of its lineage rows, the count of its rows by
    /// table, and whether a history segment of it holds the first's segment text.
    fn held(root: &Path, session: &str) -> (Vec<String>, BTreeMap<String, i64>, bool) {
        let store = rusqlite::Connection::open(root.join(MEMORY_STORE)).expect("the memory store");
        let mut roots = store
            .prepare("SELECT project_root FROM transform_session_roots WHERE session_id = ?1 ORDER BY project_root")
            .expect("a query of the lineage");
        let roots = roots
            .query_map([session], |row| row.get::<_, String>(0))
            .expect("the lineage rows");
        let roots: Vec<String> = roots
            .map(|root| root.expect("a root"))
            .map(|root| root.rsplit('/').next().unwrap_or_default().to_owned())
            .collect();
        let sql = "SELECT m.name FROM sqlite_master m JOIN pragma_table_info(m.name) c ON c.name = 'session_id' \
                   WHERE m.type = 'table' AND m.name <> 'transform_session_roots' ORDER BY m.name";
        let mut tables = store.prepare(sql).expect("a query of the schema");
        let tables = tables
            .query_map([], |row| row.get::<_, String>(0))
            .expect("the tables");
        let mut counts = BTreeMap::new();
        for table in tables {
            let table = table.expect("a table's name");
            let sql = format!("SELECT COUNT(*) FROM \"{table}\" WHERE session_id = ?1");
            let count: i64 = store
                .query_row(&sql, [session], |row| row.get(0))
                .expect("a count");
            if count > 0 {
                counts.insert(table, count);
            }
        }
        let sql = "SELECT COUNT(*) FROM history_segments WHERE session_id = ?1 AND content = ?2";
        let stands: i64 = store
            .query_row(sql, [session, FIRST_SEGMENT], |row| row.get(0))
            .expect("the segment");
        (roots, counts, stands > 0)
    }

    #[tokio::test]
    async fn h364_a_session_whose_lineage_the_retention_took_under_one_session_id() {
        if real_build() {
            println!(
                "h364 retention: not run on a real build's daemon; the probe restarts a fixture daemon of its own"
            );
            return;
        }
        let state = private_dir();
        let root = std::fs::canonicalize(state.path()).expect("the state root resolves");
        let (acme, globex) = (project(&root, "acme-tool"), project(&root, "globex-tool"));
        let harbor = project(&root, "harbor-tool");
        // Each session with its first route's project and person and its second route's.
        let sessions = [
            (OWN, &acme, None, &globex, None),
            (IDS, &acme, None, &globex, None),
            (DELETED, &acme, None, &globex, None),
            (PEOPLE, &harbor, Some("alice"), &harbor, Some("bob")),
            (NOTES, &harbor, Some("alice"), &harbor, Some("bob")),
        ];

        let daemon = FixtureProcess::start_folding_at(root.clone());
        let client = daemon.client().await;
        // The store's readiness is asked on a session of its own, as the target's site asks it. That session stays
        // young, so that the store's newest write is of today when the retention looks.
        let young = route(&client, &acme, "s-h364-young", None).await;
        wait_for_store(&client, young, "s-h364-young").await;
        let pass = window("s-h364-young", &[("y-1", "Please run the tests.")]);
        assert_eq!(
            try_request_json(&client, young, pass)
                .await
                .expect("a pass")["committed"],
            true
        );
        for (session, first_project, first_person, second_project, second_person) in sessions {
            let first = route(&client, first_project, session, first_person).await;
            converse_and_fold(&client, first, session).await;
            if session == NOTES {
                let write = json!({"name": "eidnara_note", "arguments": {"action": "write", "content": NOTE}, "command_id": "acme-c-9"});
                let written = try_request_json(&client, first, write).await;
                let text = written
                    .as_ref()
                    .map_or_else(|error| error.to_string(), |answer| answer.to_string());
                println!(
                    "h364 retention [ahead] {session}: the first person's eidnara_note write: {}",
                    &text[..text.len().min(200)]
                );
                assert!(written.is_ok(), "{written:?}");
            }
            // Ahead of the retention the second is refused, as the target's 6.13 and 1.12 hold.
            let second = route(&client, second_project, session, second_person).await;
            let status =
                try_request_json(&client, second, call(session, "session.status", json!({}))).await;
            println!(
                "h364 retention [ahead] {session}: the second's session.status: {}",
                word(&status)
            );
            assert_eq!(
                status.expect_err("a refusal").code(),
                "host.session_unresolved"
            );
            let (roots, _, stands) = held(&root, session);
            println!(
                "h364 retention [ahead] {session}: lineage rows on {roots:?}; the segment stands: {stands}"
            );
        }
        drop(client);
        daemon.shutdown();

        // 31 days pass for the four sessions alone: their lineage rows and their cache activity are dated back in the
        // stopped store.
        let store = rusqlite::Connection::open(root.join(MEMORY_STORE)).expect("the memory store");
        for (session, ..) in sessions {
            let roots = store.execute(
                "UPDATE transform_session_roots SET observed_at = observed_at - ?2 WHERE session_id = ?1 AND observed_at > 0",
                rusqlite::params![session, 31 * DAY_MS],
            );
            let cache = store.execute(
                "UPDATE cache_state SET last_activity_at = last_activity_at - ?2 WHERE session_id = ?1",
                rusqlite::params![session, 31 * DAY_MS],
            );
            let (roots, cache) = (
                roots.expect("the lineage rows"),
                cache.expect("the cache row"),
            );
            println!(
                "h364 retention: {session}: dated back {roots} lineage rows and {cache} cache row by 31 days"
            );
        }
        drop(store);

        let daemon = FixtureProcess::start_folding_at(root.clone());
        let client = daemon.client().await;
        let young = route(&client, &acme, "s-h364-young", None).await;
        wait_for_store(&client, young, "s-h364-young").await;
        for (session, ..) in sessions {
            let (roots, counts, stands) = held(&root, session);
            println!(
                "h364 retention [behind] {session}: lineage rows on {roots:?}; rows by table: {counts:?}; the segment stands: {stands}"
            );
            assert!(roots.is_empty() && stands, "{session}");
        }

        // The second project sends a pass of a message of its own.
        let second = route(&client, &globex, OWN, None).await;
        let status =
            try_request_json(&client, second, call(OWN, "session.status", json!({}))).await;
        println!(
            "h364 retention [behind] {OWN}: the second's session.status: {}",
            word(&status)
        );
        assert!(word(&status).starts_with("served"), "{status:?}");
        let pass = try_request_json(
            &client,
            second,
            window(OWN, &[("globex-x-1", "Please tidy the README headings.")]),
        )
        .await;
        println!(
            "h364 retention [behind] {OWN}: the second's pass of a message of its own: {}",
            word(&pass)
        );
        assert_eq!(
            pass.as_ref().expect("a served pass")["committed"],
            true,
            "{pass:?}"
        );
        let first = route(&client, &acme, OWN, None).await;
        let own = try_request_json(&client, first, call(OWN, "session.status", json!({}))).await;
        println!(
            "h364 retention [behind] {OWN}: the first's own session.status behind it: {}",
            word(&own)
        );
        assert_eq!(word(&own), "refused (host.session_unresolved)");
        let own = try_request_json(&client, first, window(OWN, &FIRST_SAID)).await;
        println!(
            "h364 retention [behind] {OWN}: the first's own pass behind it: {}",
            word(&own)
        );
        assert_eq!(word(&own), "refused (host.session_unresolved)");
        let (roots, counts, stands) = held(&root, OWN);
        println!(
            "h364 retention [behind] {OWN}: lineage rows on {roots:?}; rows by table: {counts:?}; the segment stands: {stands}"
        );

        // The second project sends a pass that shows the first's message ids with other text.
        let second = route(&client, &globex, IDS, None).await;
        let other = [
            ("acme-m-1", "Please tidy the README headings."),
            ("acme-m-2", "Then sort them."),
            ("acme-m-3", "Then number them."),
        ];
        let pass = try_request_json(&client, second, window(IDS, &other)).await;
        println!(
            "h364 retention [behind] {IDS}: the second's pass of the first's message ids with other text: {}",
            word(&pass)
        );
        assert_eq!(
            word(&pass),
            "served; marks of the first in the answer: [\"falcon\", \"acme-m-\"]"
        );
        assert!(
            pass.as_ref()
                .expect("a served pass")
                .to_string()
                .contains(FIRST_SEGMENT),
            "{pass:?}"
        );
        if let Ok(answer) = &pass {
            let text = answer.to_string();
            if let Some(at) = text.find("falcon") {
                let from = text[..at]
                    .char_indices()
                    .rev()
                    .nth(160)
                    .map_or(0, |(index, _)| index);
                let to = text[at..]
                    .char_indices()
                    .nth(200)
                    .map_or(text.len(), |(index, _)| at + index);
                println!(
                    "h364 retention [behind] {IDS}: a part of that answer: {}",
                    &text[from..to]
                );
            }
        }
        let (roots, counts, stands) = held(&root, IDS);
        println!(
            "h364 retention [behind] {IDS}: lineage rows on {roots:?}; rows by table: {counts:?}; the segment stands: {stands}"
        );

        // The second project sends `session.delete`.
        let second = route(&client, &globex, DELETED, None).await;
        let deleted =
            try_request_json(&client, second, call(DELETED, "session.delete", json!({}))).await;
        println!(
            "h364 retention [behind] {DELETED}: the second's session.delete: {}",
            word(&deleted)
        );
        assert!(
            word(&deleted).starts_with("served, deleted_rows: "),
            "{deleted:?}"
        );
        let (roots, counts, stands) = held(&root, DELETED);
        println!(
            "h364 retention [behind] {DELETED}: lineage rows on {roots:?}; rows by table: {counts:?}; the segment stands: {stands}"
        );

        // At one project, the second person's calls under the first person's session id.
        let his = route(&client, &harbor, PEOPLE, Some("bob")).await;
        let status =
            try_request_json(&client, his, call(PEOPLE, "session.status", json!({}))).await;
        println!(
            "h364 retention [behind] {PEOPLE}: the second person's session.status: {}",
            word(&status)
        );
        assert!(word(&status).starts_with("served"), "{status:?}");
        let deleted =
            try_request_json(&client, his, call(PEOPLE, "session.delete", json!({}))).await;
        println!(
            "h364 retention [behind] {PEOPLE}: the second person's session.delete: {}",
            word(&deleted)
        );
        assert!(
            word(&deleted).starts_with("served, deleted_rows: "),
            "{deleted:?}"
        );
        let (roots, counts, stands) = held(&root, PEOPLE);
        println!(
            "h364 retention [behind] {PEOPLE}: lineage rows on {roots:?}; rows by table: {counts:?}; the segment stands: {stands}"
        );

        // At one project, the second person takes the first person's session with a pass and asks the tools.
        let his = route(&client, &harbor, NOTES, Some("bob")).await;
        let pass = try_request_json(
            &client,
            his,
            window(NOTES, &[("harbor-x-1", "Please tidy the README headings.")]),
        )
        .await;
        println!(
            "h364 retention [behind] {NOTES}: the second person's pass of a message of his own: {}",
            word(&pass)
        );
        assert_eq!(
            pass.as_ref().expect("a served pass")["committed"],
            true,
            "{pass:?}"
        );
        for (name, arguments) in [
            ("eidnara_note", json!({"action": "read"})),
            ("eidnara_search", json!({"query": "falcon"})),
        ] {
            let asked =
                try_request_json(&client, his, json!({"name": name, "arguments": arguments})).await;
            println!(
                "h364 retention [behind] {NOTES}: the second person's {name}: {}",
                word(&asked)
            );
            assert_eq!(
                word(&asked),
                "served; marks of the first in the answer: [\"falcon\"]"
            );
            if let Ok(answer) = &asked {
                let text = answer.to_string();
                println!(
                    "h364 retention [behind] {NOTES}: the second person's {name}: the answer: {}",
                    &text[..text.len().min(500)]
                );
            }
        }

        // The control: the same restart with no row dated back. The young session's id is still refused to the second
        // project, so it is the retention and not the restart that lets the second in.
        let stranger = route(&client, &globex, "s-h364-young", None).await;
        let status = try_request_json(
            &client,
            stranger,
            call("s-h364-young", "session.status", json!({})),
        )
        .await;
        let (roots, _, _) = held(&root, "s-h364-young");
        println!(
            "h364 retention [behind] the control, a session that was not dated back: lineage rows on {roots:?}; the second's session.status: {}",
            word(&status)
        );
        assert_eq!(word(&status), "refused (host.session_unresolved)");
    }

    /// The same on a real build's daemon, as far as it goes there: such a daemon folds no session here, so the
    /// sessions hold no segment, and the probe sends the second project's `session.status`, its pass and its
    /// `session.delete` behind a lineage row that is dated back by 31 days in the stopped store.
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn h364_behind_the_retention_on_a_real_builds_daemon() {
        use super::super::support::held_calls::Scene;
        if !real_build() {
            println!(
                "h364 retention: the real build's probe runs with PORTABLE_ISOLATION_DAEMON=build alone"
            );
            return;
        }
        let scene = Scene::new();
        let root = scene.data_root();
        let started = scene.start();
        assert_eq!(started["state"], "running", "{started}");
        let scratch =
            std::fs::canonicalize(scene.scratch.path()).expect("the scratch directory resolves");
        let (acme, globex) = (
            project(&scratch, "acme-tool"),
            project(&scratch, "globex-tool"),
        );
        let connection = host_runtime::runtime_dir_path(Some(&root))
            .expect("the runtime directory's path")
            .join(host_runtime::CONNECTION_FILE_NAME);
        let client = Client::connect(connection.clone())
            .await
            .expect("the test's client connects");
        let young = route(&client, &acme, "s-h364-young", None).await;
        wait_for_store(&client, young, "s-h364-young").await;
        let pass = window("s-h364-young", &[("y-1", "Please run the tests.")]);
        assert_eq!(
            try_request_json(&client, young, pass)
                .await
                .expect("a pass")["committed"],
            true
        );
        for session in [OWN, DELETED] {
            let first = route(&client, &acme, session, None).await;
            let said = try_request_json(&client, first, window(session, &FIRST_SAID))
                .await
                .expect("a pass");
            assert_eq!(said["committed"], true, "{said}");
            let second = route(&client, &globex, session, None).await;
            let status =
                try_request_json(&client, second, call(session, "session.status", json!({}))).await;
            println!(
                "h364 retention [build, ahead] {session}: the second's session.status: {}",
                word(&status)
            );
            assert_eq!(
                status.expect_err("a refusal").code(),
                "host.session_unresolved"
            );
        }
        drop(client);
        let stopped = scene.lifecycle(&["stop"]);
        println!("h364 retention [build]: the daemon's stop: {stopped}");

        let store = rusqlite::Connection::open(root.join(MEMORY_STORE)).expect("the memory store");
        for session in [OWN, DELETED] {
            let roots = store.execute(
                "UPDATE transform_session_roots SET observed_at = observed_at - ?2 WHERE session_id = ?1 AND observed_at > 0",
                rusqlite::params![session, 31 * DAY_MS],
            );
            let cache = store.execute(
                "UPDATE cache_state SET last_activity_at = last_activity_at - ?2 WHERE session_id = ?1",
                rusqlite::params![session, 31 * DAY_MS],
            );
            let (roots, cache) = (
                roots.expect("the lineage rows"),
                cache.expect("the cache row"),
            );
            println!(
                "h364 retention [build]: {session}: dated back {roots} lineage rows and {cache} cache row by 31 days"
            );
        }
        drop(store);

        let started = scene.start();
        assert_eq!(started["state"], "running", "{started}");
        let client = Client::connect(connection)
            .await
            .expect("the test's client connects");
        let young = route(&client, &acme, "s-h364-young", None).await;
        wait_for_store(&client, young, "s-h364-young").await;
        for session in [OWN, DELETED] {
            let (roots, counts, _) = held(&root, session);
            println!(
                "h364 retention [build, behind] {session}: lineage rows on {roots:?}; rows by table: {counts:?}"
            );
            assert!(roots.is_empty() && !counts.is_empty(), "{session}");
        }
        let second = route(&client, &globex, OWN, None).await;
        let status =
            try_request_json(&client, second, call(OWN, "session.status", json!({}))).await;
        println!(
            "h364 retention [build, behind] {OWN}: the second's session.status: {}",
            word(&status)
        );
        assert!(word(&status).starts_with("served"), "{status:?}");
        let pass = try_request_json(
            &client,
            second,
            window(OWN, &[("globex-x-1", "Please tidy the README headings.")]),
        )
        .await;
        println!(
            "h364 retention [build, behind] {OWN}: the second's pass of a message of its own: {}",
            word(&pass)
        );
        assert_eq!(
            pass.as_ref().expect("a served pass")["committed"],
            true,
            "{pass:?}"
        );
        let first = route(&client, &acme, OWN, None).await;
        let own = try_request_json(&client, first, call(OWN, "session.status", json!({}))).await;
        println!(
            "h364 retention [build, behind] {OWN}: the first's own session.status behind it: {}",
            word(&own)
        );
        assert_eq!(word(&own), "refused (host.session_unresolved)");
        let (roots, counts, _) = held(&root, OWN);
        println!(
            "h364 retention [build, behind] {OWN}: lineage rows on {roots:?}; rows by table: {counts:?}"
        );

        let second = route(&client, &globex, DELETED, None).await;
        let deleted =
            try_request_json(&client, second, call(DELETED, "session.delete", json!({}))).await;
        println!(
            "h364 retention [build, behind] {DELETED}: the second's session.delete: {}",
            word(&deleted)
        );
        assert!(
            word(&deleted).starts_with("served, deleted_rows: "),
            "{deleted:?}"
        );
        let (roots, counts, _) = held(&root, DELETED);
        println!(
            "h364 retention [build, behind] {DELETED}: lineage rows on {roots:?}; rows by table: {counts:?}"
        );

        // The control: the same restart with no row dated back. The young session's id is still refused to the second
        // project, so it is the retention and not the restart that lets the second in.
        let stranger = route(&client, &globex, "s-h364-young", None).await;
        let status = try_request_json(
            &client,
            stranger,
            call("s-h364-young", "session.status", json!({})),
        )
        .await;
        let (roots, _, _) = held(&root, "s-h364-young");
        println!(
            "h364 retention [build, behind] the control, a session that was not dated back: lineage rows on {roots:?}; the second's session.status: {}",
            word(&status)
        );
        assert_eq!(word(&status), "refused (host.session_unresolved)");
    }
}

/// A session that has sent no pass has no lineage row, so the lineage rule refuses nobody under its id. The first
/// session here sets its to-do list, which writes its cache row, and sends no pass; then the second route sends the
/// sweep's calls under the same session id, from a second project and from a second person at one project. It prints
/// and asserts today's answers.
#[tokio::test]
async fn h364_a_session_that_never_sent_a_pass_under_one_session_id() {
    let site = Site::start().await;
    site.name_a_model();
    let todo = r#"[{"content":"mail the falcon ledger","status":"pending","priority":"high"}]"#;
    let set = |session: &Session<'_>| json!({"method": "todo_state.set", "session_id": session.id, "state_json": todo, "owner_message_id": "acme-m-1"});
    let (acme, globex) = (site.project("acme-tool"), site.project("globex-tool"));
    let harbor = site.project("harbor-tool");
    // The calls that are refused, each with its code; every other call of the sweep is served.
    let refused = [
        ("transform.ack", "host.session_unresolved"),
        ("transform.nack", "host.session_unresolved"),
        ("memory_classifier.run_task", "host.invalid_params"),
        ("eidnara_search", "host.session_unresolved"),
        ("eidnara_note", "host.session_unresolved"),
        ("eidnara_memory", "host.session_unresolved"),
        ("eidnara_reduce", "host.session_unresolved"),
        ("agent_drops.append", "host.bad_request"),
    ];
    for (label, id, (first_project, first_person), (second_project, second_person)) in [
        (
            "passless, two projects",
            "s-h364-passless",
            (&acme, None),
            (&globex, None),
        ),
        (
            "passless, two people",
            "s-h364-passless-people",
            (&harbor, Some("alice")),
            (&harbor, Some("bob")),
        ),
    ] {
        let first = Session::open(&site, first_project, OPENCODE, id, first_person).await;
        let answer = first.send(set(&first)).await.expect("an answer");
        assert_eq!(answer["ok"], true, "{answer}");
        let rows: Vec<String> = first.rows().into_keys().collect();
        println!("h364 sweep [{label}] the first's rows behind its to-do list: {rows:?}");
        let second = Session::open(&site, second_project, OPENCODE, id, second_person).await;
        let lines = sweep(label, &first, &second).await;
        let mut served = 0;
        for line in &lines {
            let name = line
                .split("] ")
                .nth(1)
                .and_then(|rest| rest.split(':').next())
                .expect("a method");
            match refused.iter().find(|(method, _)| *method == name) {
                Some((_, code)) => assert!(line.contains(&format!(": refused ({code})")), "{line}"),
                None => {
                    assert!(line.contains(": served"), "{line}");
                    served += 1;
                }
            }
            assert!(
                line.contains("answer: []"),
                "an answer holds a mark of the first: {line}"
            );
        }
        println!(
            "h364 sweep [{label}] served {served} of {} calls",
            lines.len()
        );
        assert_eq!((served, lines.len()), (17, 25));
        let rows: Vec<String> = first.rows().into_keys().collect();
        println!(
            "h364 sweep [{label}] the rows under the session's id behind the second's session.delete: {rows:?}"
        );
    }

    // The to-do list itself: the second project's route replaces it, and the first's session.status shows whose it is now.
    let first = Session::open(&site, &acme, OPENCODE, "s-h364-passless-todo", None).await;
    assert_eq!(
        first.send(set(&first)).await.expect("an answer")["ok"],
        true
    );
    let held = |session: &Session<'_>| {
        let rows = session.rows();
        let state = rows
            .get("cache_state")
            .map(|rows| format!("{rows:?}"))
            .unwrap_or_default();
        (state.contains("falcon"), state.contains("heron"))
    };
    println!(
        "h364 passless: the first's cache row holds its own list (falcon, heron): {:?}",
        held(&first)
    );
    let second = Session::open(&site, &globex, OPENCODE, "s-h364-passless-todo", None).await;
    let theirs = r#"[{"content":"mail the heron ledger","status":"pending","priority":"high"}]"#;
    let replaced = second
        .call(
            "todo_state.set",
            json!({"state_json": theirs, "owner_message_id": "globex-x-1"}),
        )
        .await;
    println!(
        "h364 passless: the second project's todo_state.set under the same session id: {replaced:?}"
    );
    println!(
        "h364 passless: the cache row behind it holds (falcon, heron): {:?}",
        held(&first)
    );
    assert_eq!(held(&first), (false, true));
}
