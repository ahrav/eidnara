//! Seat h621 (outside, explore, fields), on its own branch: the day on which one of two people of a project leaves, on a
//! plugin's routes. Alice names herself, states a rule of her own and is served it; then her routes close, and a route
//! that names nobody, and one that names bob, come to her project and to her session's id. The test prints what each is
//! answered and holds the build to one sentence of the README's Configuration: "Eidnara saves captured statements under
//! that name and delivers them only to sessions of the same project that name the same principal."

use daemon::kernel_route_fixtures::route_request;
use serde_json::{Value, json};

use super::harness::{Session, Site};
use super::support::applied::applied_messages;

const PI: (&str, &str) = ("pi", "owned-llmrunner");
const OPENCODE: (&str, &str) = ("opencode", "owned-llmrunner");
/// What alice types, each with a word that nobody else types.
const RULE: &str = "Write my hand-off notes in French and address them to Alice zqa01.";
const WAITS: &str = "Keep my draft letters in the green folder zqa02.";
const ASKED: &str = "Please tidy the README headings.";

/// The strings of `answer` that hold `needle`, the names of its members among them.
fn holding<'a>(answer: &'a Value, needle: &str) -> Vec<&'a str> {
    match answer {
        Value::String(text) if text.contains(needle) => vec![text],
        Value::Array(values) => values
            .iter()
            .flat_map(|value| holding(value, needle))
            .collect(),
        Value::Object(members) => (members.iter())
            .flat_map(|(name, value)| {
                let name = name.contains(needle).then_some(name.as_str());
                name.into_iter().chain(holding(value, needle))
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// Takes the work of the one message `text` and submits an extraction that quotes it whole as the user's words.
async fn submit(session: &Session<'_>, text: &str) {
    let work = session.next_work().await;
    let offered = session.offered(&work);
    let [message] = &offered[..] else {
        panic!("{}: not one offered message: {work}", session.id);
    };
    assert_eq!(message["text"], json!(text), "{work}");
    let memory = json!({"category": "PROJECT_RULES", "content": text, "quote": text, "speaker": "user",
        "lifetime": "lasting"});
    let decisions = json!([{"message_id": message["id"], "memories": [memory]}]);
    let extraction = json!({"version": 1, "decisions": decisions});
    let mut submit = route_request("memory.capture.submit", &session.id, session.project);
    submit["lease"] = work["lease"].clone();
    submit["model"] = work["model"].clone();
    submit["output"] = json!(extraction.to_string());
    let processed = session.send(submit).await.expect("an answer");
    assert_eq!(processed["state"], "processed", "{processed}");
}

/// A pass of the messages `said`: the answer or the refusal's code, and how often each of alice's words stands in what a
/// client that applies the answer sends on.
async fn pass(session: &Session<'_>, said: &[(&str, &str)]) -> (String, [usize; 2]) {
    let request = session.window(said);
    match session.send(request.clone()).await {
        Err(refused) => (format!("refused: {}", refused.code()), [0, 0]),
        Ok(answer) => {
            let served = json!(applied_messages(&request, &answer)).to_string();
            let whole = answer.to_string();
            let count = |word: &str| {
                served
                    .matches(word)
                    .count()
                    .max(whole.matches(word).count())
            };
            let kind = answer["project_memory"]["kind"].as_str().unwrap_or("none");
            let word = format!("status {}, project_memory {kind}", answer["status"]);
            (word, [count("zqa01"), count("zqa02")])
        }
    }
}

#[tokio::test]
async fn the_day_one_of_two_leaves() {
    let site = Site::start().await;
    site.name_a_model();
    let project = site.project("ward-app");
    let first = Session::open(&site, &project, PI, "alice-1", Some("alice")).await;
    first.taken(("typed-1", RULE)).await;
    submit(&first, RULE).await;
    let second = Session::open(&site, &project, PI, "alice-2", Some("alice")).await;
    let hers = pass(&second, &[("m-1", ASKED)]).await;
    eprintln!("h621 alice's second session, first pass: {hers:?}");
    assert_eq!(hers.1[0], 1, "the control: alice is served her rule once");
    // One message of hers still waits on the day she leaves.
    first.taken(("typed-2", WAITS)).await;
    first.close().await;
    second.close().await;

    // The day after: a route that names nobody comes to her session's id, then to a session of its own; then bob.
    let mut seen = Vec::new();
    for (who, id, person) in [
        ("nobody, at alice's session id", "alice-2", None),
        ("nobody, at a session of its own", "nobody-1", None),
        ("bob, at alice's session id", "alice-2", Some("bob")),
        ("bob, at a session of his own", "bob-1", Some("bob")),
        ("alice again, at her session id", "alice-2", Some("alice")),
    ] {
        let session = Session::open(&site, &project, PI, id, person).await;
        let served = pass(
            &session,
            &[("m-1", ASKED), ("m-2", "And list the open pull requests.")],
        )
        .await;
        let work = session.next_work().await;
        let offered = if work["state"] == "work" {
            json!(session.offered(&work))
        } else {
            work.clone()
        };
        let waits = holding(&offered, "zqa02").len();
        eprintln!("h621 {who}: pass {served:?}; capture work: {offered}");
        seen.push((who, served, waits));
        session.close().await;
    }
    for (who, (_, [rule, waiting]), work) in &seen {
        if who.starts_with("alice") {
            continue;
        }
        assert_eq!(
            (*rule, *waiting, *work),
            (0, 0, 0),
            "{who} is served a word that alice alone typed: her rule {rule} times in its pass, her waiting message \
             {waiting} times there and {work} times in its capture work"
        );
    }
}

/// What mirel and tovik type in the workspace `ward`, each with a word that nobody else types.
const HER_RULE: &str = "Show me every diff in the pager zqm01.";
const HER_WAITING: &str = "Open every report for me in the viewer zqm02.";
const HIS_RULE: &str = "Start every branch name with the prefix zqt01.";
const HIS_WAITING: &str = "Write every commit title in the present tense zqt02.";
const HIS_LEASED: &str = "Open every report for me in the viewer zqt03.";

/// A gateway process whose binding of version 2 lists `capture`, `infer` and `end` beside Find and Read.
pub(super) struct Host {
    pub(super) process: super::support::gateway_process::GatewayProcess,
    handle: String,
}

impl Host {
    pub(super) async fn bind(site: &Site, held: u64, who: &super::harness::Who) -> Self {
        let mut process = site.gateway(held).await;
        let mut bind = who.line("b-1");
        bind["bind"]["operations"] = json!(["find", "read", "capture", "infer", "end"]);
        let handle = super::support::gateway_process::handle_of(&process.exchange(&bind), "b-1");
        Self { process, handle }
    }

    /// The answer to the request `kind` with the members of `body` beside the handle.
    pub(super) fn asks(&mut self, kind: &str, mut body: Value) -> Value {
        body["request_id"] = json!("q-1");
        body["handle"] = json!(self.handle);
        if kind != "end" {
            body["deadline_ms"] = json!(5_000);
        }
        self.process.exchange(&json!({ kind: body }))
    }

    /// Hands in what the user typed, and answers the outcome.
    pub(super) fn offers(&mut self, id: &str, text: &str) -> Value {
        let parts = json!([{"id": id, "by": "user", "text": text}]);
        self.asks("capture", json!({"offer": {"parts": parts}}))["outcome"].take()
    }

    /// The texts of the parts that a `work` hands this host, or none where it is `idle`.
    pub(super) fn handed(&mut self) -> (Value, Vec<String>) {
        let work = self.asks("capture", json!({"work": {}}));
        let prompt = work["prompt"].as_str().unwrap_or("{}");
        let prompt: Value = serde_json::from_str(prompt).expect("a JSON prompt");
        let texts = prompt["messages"].as_array().cloned().unwrap_or_default();
        let text = |source: &Value| source["text"].as_str().expect("a text").to_owned();
        let texts = texts.iter().map(text).collect();
        (work, texts)
    }

    /// Hands in `text`, takes its work and hands back an extraction that quotes it whole as the user's words.
    pub(super) fn states(&mut self, id: &str, text: &str) {
        assert_eq!(self.offers(id, text), "accepted");
        let (work, texts) = self.handed();
        assert_eq!(texts, [text], "{work}");
        let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
        let memory =
            json!({"category": "CONFIG_VALUES", "content": text, "quote": text, "speaker": "user"});
        let decisions = json!([{"message_id": prompt["messages"][0]["id"], "memories": [memory]}]);
        let output = json!({"version": 1, "decisions": decisions}).to_string();
        let result = json!({"result": {"work_id": work["work_id"], "output": output}});
        assert_eq!(self.asks("capture", result)["outcome"], "taken");
    }

    /// The keys that a Find of `query` answers.
    pub(super) fn finds(&mut self, query: &str) -> Vec<String> {
        let found = self.asks(
            "find",
            json!({"query": query, "sources": ["memory"], "limit": 8}),
        );
        let results = found["results"].as_array().expect("results").iter();
        results
            .map(|result| result["key"].as_str().expect("a key").to_owned())
            .collect()
    }
}

/// The day on which one of two people of a workspace leaves, on the contract's road and the operator's. Tovik's host ends
/// his binding and the operator erases the one record that was kept for him; a part that he typed still waits to be read
/// for memory and another is out with his host's model, and the text of both stands under the data root: that is the
/// control, and what the default branch leaves, where the delete of the whole workspace's memory alone takes it. The
/// prototype's `workspace drop-waiting --principal` takes both. Rejects a drop that takes what waits of every person
/// (mirel is still handed her part), one that takes a memory (her record is found), one that leaves a part of his (no
/// file holds either, and a newcomer's host under his names is handed nothing), and one that leaves the lease that is
/// out its effect (its late result stores no record).
#[tokio::test]
async fn what_waits_under_the_name_of_one_who_left_is_dropped_for_him_alone() {
    use super::harness::Who;
    let site = Site::start().await;
    let (mirel, tovik) = (Who::new("ward", "mirel"), Who::new("ward", "tovik"));
    let mut hers = Host::bind(&site, 1, &mirel).await;
    let mut his = Host::bind(&site, 2, &tovik).await;
    hers.states("m-1", HER_RULE);
    his.states("t-1", HIS_RULE);
    let her_record = hers.finds("zqm01");
    let [his_record] = &his.finds("zqt01")[..] else {
        panic!("not one record of his");
    };
    let his_record = his_record.clone();
    assert_eq!(hers.offers("m-2", HER_WAITING), "accepted");
    // One part of his is out with his host's model when he leaves, and one was handed in behind that lease.
    assert_eq!(his.offers("t-2", HIS_LEASED), "accepted");
    let (leased, texts) = his.handed();
    assert_eq!(texts, [HIS_LEASED], "{leased}");
    assert_eq!(his.offers("t-3", HIS_WAITING), "accepted");

    // He leaves: the host ends his binding and his gateway, and the operator erases what was kept for him.
    assert_eq!(his.asks("end", json!({}))["outcome"], "ended");
    super::harness::ended(his.process);
    let erase = portable_gateway::RecordErase {
        workspace: "ward".to_owned(),
        directory: None,
        key: his_record,
        operator: "operator".to_owned(),
        principal: Some("tovik".to_owned()),
    };
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    loop {
        let erased = erase.send(&site.config()).await.expect("an erase");
        if erased["state"] == "done" {
            break;
        }
        assert!(std::time::Instant::now() < deadline, "{erased}");
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
    }
    let none = Vec::<String>::new();
    let stands = |text: &str| site.scan(text, &[]);
    assert_ne!(
        stands(HIS_WAITING),
        none,
        "the control: what he typed and no model read still stands"
    );
    eprintln!(
        "h621 behind `end` and the erase, what he typed still waits: {:?}",
        stands(HIS_WAITING)
    );

    let drop = portable_gateway::WaitingDrop {
        workspace: "ward".to_owned(),
        directory: None,
        principal: "tovik".to_owned(),
    };
    let dropped = drop.send(&site.config()).await.expect("a drop");
    assert_eq!(
        json!(dropped),
        json!({"waited": 2, "dropped": 2, "state": "done"})
    );
    assert_eq!(
        [stands(HIS_WAITING), stands(HIS_LEASED)],
        [none.clone(), none.clone()]
    );
    let again = drop.send(&site.config()).await.expect("a second drop");
    assert_eq!(
        json!(again),
        json!({"waited": 0, "dropped": 0, "state": "done"})
    );

    // What is hers stands: her record is found, and her part is handed to her host alone.
    assert_eq!(hers.finds("zqm01"), her_record);
    let mut newcomer = Host::bind(&site, 2, &tovik).await;
    let (work, texts) = newcomer.handed();
    assert_eq!(
        (&work["outcome"], texts),
        (&json!("idle"), none.clone()),
        "{work}"
    );
    assert_eq!(
        newcomer.finds("zqt01 zqt02 branch prefix commit title"),
        none
    );
    // The answer of his host's model comes late, through the binding that names him again: it stores nothing.
    let prompt: Value = serde_json::from_str(leased["prompt"].as_str().unwrap()).unwrap();
    let memory = json!({"category": "CONFIG_VALUES", "content": HIS_LEASED, "quote": HIS_LEASED, "speaker": "user"});
    let decisions = json!([{"message_id": prompt["messages"][0]["id"], "memories": [memory]}]);
    let output = json!({"version": 1, "decisions": decisions}).to_string();
    let late = json!({"result": {"work_id": leased["work_id"], "output": output}});
    let answer = newcomer.asks("capture", late);
    eprintln!("h621 the late result of the lease that was out, behind the drop: {answer}");
    assert_eq!(newcomer.finds("zqt03 report viewer"), none);
    assert_eq!(stands(HIS_LEASED), none);
    let (work, texts) = hers.handed();
    assert_eq!(texts, [HER_WAITING], "{work}");
    super::harness::ended(newcomer.process);
    super::harness::ended(hers.process);
}

/// What bob types and no model reads, at the project that alice leaves.
const BOBS: &str = "Keep my test notes in the red folder zqb01.";
/// What somebody who names nobody types there.
const NOBODYS: &str = "Keep the build notes in the grey folder zqn01.";

/// The operator's drop at a project that a plugin's sessions work in takes what Pi or OpenCode queued under the name of
/// the one who left, and that alone: bob's message and one that was typed under no name wait on, and each is still handed
/// to a route of its own name. Rejects a drop that asks the queue of the gateway's own harness alone, or of one plugin
/// alone (alice's route would still be handed her message), and one that takes the queue of the project whatever the name.
#[tokio::test]
async fn the_operators_drop_takes_what_a_plugins_session_queued_under_that_name_alone() {
    for plugin in [PI, OPENCODE] {
        let site = Site::start().await;
        site.name_a_model();
        let project = site.project("ward-app");
        let alice = Session::open(&site, &project, plugin, "alice-1", Some("alice")).await;
        let bob = Session::open(&site, &project, plugin, "bob-1", Some("bob")).await;
        let nobody = Session::open(&site, &project, plugin, "nobody-1", None).await;
        alice.taken(("typed-2", WAITS)).await;
        bob.taken(("typed-3", BOBS)).await;
        nobody.taken(("typed-4", NOBODYS)).await;
        let drop = portable_gateway::WaitingDrop {
            workspace: "ward-app".to_owned(),
            directory: Some(project.to_str().expect("a UTF-8 path").to_owned()),
            principal: "alice".to_owned(),
        };
        let dropped = drop.send(&site.config()).await.expect("a drop");
        eprintln!(
            "h621 the operator's drop at a project where {} queued a message under the name: {}",
            plugin.0,
            json!(dropped)
        );
        assert_eq!(
            json!(dropped),
            json!({"waited": 1, "dropped": 1, "state": "done"}),
            "{}",
            plugin.0
        );
        let work = alice.next_work().await;
        assert_ne!(work["state"], "work", "{work}");
        assert_eq!(site.scan(WAITS, &[]), Vec::<String>::new());
        for (session, word) in [(&bob, "zqb01"), (&nobody, "zqn01")] {
            let work = session.next_work().await;
            let offered = json!(session.offered(&work));
            assert_eq!(holding(&offered, word).len(), 1, "{offered}");
        }
    }
}
