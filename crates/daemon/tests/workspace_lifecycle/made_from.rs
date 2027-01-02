//! What was made from a memory hears of its correction and of its erase: the records of an agent that quote it. The rules are
//! typed and captured, the records written by a gateway's `write` or by the daemon's `kernel.commit`, and the erase is the
//! operator's command.

use std::path::PathBuf;

use daemon::kernel_route_fixtures::route_identity;
use host_runtime::{Client, ClientRoute, RouteTarget, TargetKind};
use portable_gateway::unmapped_root;
use serde_json::{Value, json};

use super::command::erase_in;
use super::files::{commit, send_as};
use super::scene::*;
use super::support::data_files::scan;
use super::support::direct_host::{FixtureProcess, request_json, wait_for_store};
use super::support::gateway_process::{GatewayProcess, bind, find, handle_of, read};

const WORKSPACE: &str = "workspace-a";
const NAMED: [&str; 4] = ["--workspace", WORKSPACE, "--principal", "ana"];

const RULE: &str = "Database migrations for the billing service always run through the brindlevoe pipeline on Tuesdays.";
/// It says the first ten words of [`RULE`] again, and not the rest.
const CORRECTION: &str =
    "Database migrations for the billing service always run through no gate at all on Fridays.";

type Route = (Client, ClientRoute);

/// A data root with its daemon, and the route on which a person types.
struct Scene {
    root: PathBuf,
    daemon: FixtureProcess,
    typing: Route,
    _state: tempfile::TempDir,
}

impl Scene {
    async fn start(person: Option<&str>) -> Self {
        let state = tempfile::tempdir().expect("a state root");
        let root = std::fs::canonicalize(state.path()).expect("the root resolves");
        let daemon = FixtureProcess::start_folding_at(root.clone());
        let client = daemon.client().await;
        let target = RouteTarget {
            module_id: "context".to_owned(),
            kind: TargetKind::ToolProvider,
        };
        let mut identity = route_identity(&unmapped_root(WORKSPACE), "pi", "typed");
        identity.principal = person.map(str::to_owned);
        let route = client.open_route(target, identity).await;
        let route = route.expect("a route opens");
        wait_for_store(&client, route, "typed").await;
        Self {
            root,
            daemon,
            typing: (client, route),
            _state: state,
        }
    }

    /// Has the person type `text` and the model take it as a lasting rule. It replaces the memory that says the first of
    /// `replaced`, and the model names those that say the others as further ones of the same old value.
    async fn types(&self, text: &str, replaced: &[&str]) {
        let (client, route) = &self.typing;
        let call = async |method: &str, state: &str, mut body: Value| {
            body["method"] = json!(method);
            body["session_id"] = json!("typed");
            let answer = request_json(client, *route, body).await;
            assert_eq!(answer["state"], state, "{answer}");
            answer
        };
        let id = format!("m-{}", text.len());
        let message = json!({"id": id, "role": "user", "text": text});
        call("memory.capture", "accepted", json!({"messages": [message]})).await;
        let work = call("memory.capture.next", "work", json!({})).await;
        let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
        let mut memory = json!({"category": "PROJECT_RULES", "content": text, "quote": text,
            "speaker": "user", "lifetime": "lasting"});
        let listed = prompt["existing_memories"].as_array().unwrap();
        let id_of = |old: &&str| {
            let holds = |it: &&Value| it["can_replace"] == true && it.to_string().contains(old);
            let it = listed.iter().find(holds);
            it.unwrap_or_else(|| panic!("{old}: {listed:#?}"))["id"].clone()
        };
        let mut ids = replaced.iter().map(id_of);
        if let Some(first) = ids.next() {
            memory["replaces"] = first;
            memory["also_replaces"] = ids.collect();
        }
        let message = &prompt["messages"][0]["id"];
        let output =
            json!({"version": 1, "decisions": [{"message_id": message, "memories": [memory]}]});
        let answer =
            json!({"lease": work["lease"], "model": work["model"], "output": output.to_string()});
        call("memory.capture.submit", "processed", answer).await;
    }

    /// A gateway's binding of `person`, whose requests are sent one by one.
    fn binds(&self, person: &str) -> Bound {
        let mut gateway = GatewayProcess::start(&self.root, &[]);
        let mut request = bind("b-1", WORKSPACE);
        request["bind"]["versions"] = json!([2]);
        request["bind"]["principal"] = json!(person);
        request["bind"]["operations"] = json!(["find", "read", "write"]);
        let handle = handle_of(&gateway.exchange(&request), "b-1");
        Bound {
            gateway,
            handle,
            sent: 0,
        }
    }

    /// The daemon's answer to `operations` of `person`, sent as the memory tool sends them.
    async fn commits(&self, person: Option<&str>, key: &str, operations: Vec<Value>) -> Value {
        let project = unmapped_root(WORKSPACE);
        let request = commit(&project, key, operations);
        send_as(&self.daemon, &project, person, request).await
    }
}

struct Bound {
    gateway: GatewayProcess,
    handle: String,
    sent: usize,
}

impl Bound {
    /// Writes a record with the two texts and answers its key.
    fn puts(&mut self, summary: &str, rationale: &str) -> String {
        self.sent += 1;
        let id = format!("w-{}", self.sent);
        let content =
            json!({"category": "PROJECT_RULES", "summary": summary, "rationale": rationale});
        let answer =
            self.gateway
                .exchange(&json!({"write": {"request_id": id, "handle": self.handle,
            "source": "memory", "write_id": format!("{}-{id}", self.handle), "deadline_ms": 5000,
            "put": {"content": content}}}));
        assert_eq!(answer["outcome"], "written", "{answer}");
        answer["key"].as_str().unwrap().to_owned()
    }

    /// The label of `key` at its first revision, which a Find of `word` in it tells as a Read of it does.
    fn label(&mut self, key: &str, word: &str) -> Value {
        let answer = self.gateway.exchange(&read("r-1", &self.handle, key, 1));
        assert_eq!(answer["outcome"], "content", "{answer}");
        let mut request = find("f-1", &self.handle, word);
        request["find"]["limit"] = json!(32);
        let found = self.gateway.exchange(&request);
        assert_eq!(found["sources"][0]["outcome"], "complete", "{found}");
        let results = found["results"].as_array().unwrap();
        let result = results.iter().find(|result| result["key"] == key);
        let result = result.unwrap_or_else(|| panic!("{key}: {found}"));
        let label = &answer["provenance"]["label"];
        assert_eq!(&result["label"], label, "{key}");
        label.clone()
    }
}

/// What an agent makes of [`RULE`], each with a word that a Find of it takes and whether the correction reaches it.
fn made() -> [(String, String, &'static str, bool); 8] {
    let quoting = |text: String| (text, "Kept for the release.".to_owned());
    let shouted = RULE.to_uppercase().replace(' ', "  ");
    let wrapped = RULE.replace("run through", "run\n  through");
    [
        (quoting(format!("In her words: \"{RULE}\"")), "words", true),
        (quoting(shouted), "MIGRATIONS", true),
        (quoting(format!("- {wrapped}")), "migrations", true),
        (
            quoting(format!("Two to keep: {RULE} Lint ahead of a push.")),
            "lint",
            true,
        ),
        (
            ("See why.".to_owned(), format!("She said: {RULE}")),
            "see",
            true,
        ),
        // It quotes what the correction says too.
        (
            quoting("Database migrations for the billing service always run first.".to_owned()),
            "first",
            false,
        ),
        // It says the same in other words, and shares the subject with the rule.
        (
            quoting("Take the Brindlevoe step for it.".to_owned()),
            "step",
            false,
        ),
        (
            quoting(
                "Database migrations for the billing service are announced a day ahead.".to_owned(),
            ),
            "announced",
            false,
        ),
    ]
    .map(|((summary, rationale), word, is_reached)| (summary, rationale, word, is_reached))
}

/// Ana corrects a rule that she typed. Each record of her agent that quotes what the correction no longer says reads
/// `outdated` from then on, in capitals, over two lines and beside another rule as well, and one that quotes only what still
/// holds, or says it in other words, stays `inferred`. Her own other rule that shares the words is hers and keeps no label.
/// What bob wrote, who cannot read her rule, and what was written under no name stay as they are: a mark there would tell of
/// it. Rejects a build that marks nothing, as
/// the one before this, a look for a shorter run, one for the old words alone, one that takes a rule of hers, and one that
/// takes another person's record.
#[tokio::test]
async fn a_correction_outdates_what_was_quoted_of_the_rule() {
    let scene = Scene::start(Some("ana")).await;
    scene.types(RULE, &[]).await;
    let own = RULE.replace(
        "Tuesdays.",
        "Tuesdays, and the ledger is read only until they end.",
    );
    scene.types(&own, &[]).await;
    let (mut ana, mut bob) = (scene.binds("ana"), scene.binds("bob"));
    let quotes = made().map(|(summary, rationale, word, is_reached)| {
        let key = ana.puts(&summary, &rationale);
        assert_eq!(ana.label(&key, word), "inferred", "{summary}");
        (key, word, is_reached)
    });
    let bobs = bob.puts(&format!("From the handbook: {RULE}"), "");
    let nobodys = json!({"op": "insert_decision", "spec": spec("nobodys", 1, &format!("From a guide: {RULE}"), "")});
    scene.commits(None, "nobodys", vec![nobodys]).await;

    scene.types(CORRECTION, &[RULE]).await;
    for (key, word, is_reached) in &quotes {
        let expected = if *is_reached { "outdated" } else { "inferred" };
        assert_eq!(ana.label(key, word), expected, "{word}");
    }
    assert_eq!(bob.label(&bobs, "handbook"), "inferred");
    assert_eq!(bob.label("nobodys", "guide"), "inferred");
    let sql = "SELECT COUNT(*) FROM admission_decisions a JOIN decisions d ON d.object_id=a.subject_object_id
               WHERE a.event_kind='mark_stale' AND instr(d.decision_payload,'User stated')>0";
    assert_eq!(count(&scene.root, sql), 0, "her own rules carry no mark");
}

/// One sentence replaces the rule that nobody's agent wrote and the rule that the user typed in other words. What quotes the
/// one and what quotes the other reads `outdated`, and a record whose text the same commit wrote anew does not. Rejects a look for the
/// words of the first alone, and one that passes over a memory whose place a statement of another lineage took.
#[tokio::test]
async fn a_correction_outdates_the_quotes_of_each_memory_that_it_replaces() {
    const NOTED: &str = "The brindlevoe pipeline is the one road for a billing migration, and it opens on Tuesdays.";
    let scene = Scene::start(None).await;
    scene.types(RULE, &[]).await;
    let insert = |id: &str, text: String| {
        let mut spec = spec(id, 1, &text, "");
        spec["decision_kind"] = json!("PROJECT_RULES");
        json!({"op": "insert_decision", "spec": spec})
    };
    let records = vec![
        insert("note", NOTED.to_owned()),
        insert("of-note", format!("Noted before: {NOTED}")),
        insert("of-rule", format!("In the user's words: {RULE}")),
        insert(
            "apart",
            "The ledger is read only until the migrations end.".to_owned(),
        ),
    ];
    for (at, record) in records.into_iter().enumerate() {
        let answer = scene
            .commits(None, &format!("write-{at}"), vec![record])
            .await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
    }
    scene.types(CORRECTION, &[NOTED, RULE]).await;
    let sql = "SELECT group_concat(id,' ') FROM (SELECT d.object_id AS id FROM decisions d JOIN admission_decisions a
               ON a.subject_object_id=d.object_id WHERE d.invalidated_commit_seq IS NULL AND a.event_kind='mark_stale' ORDER BY id)";
    let marked = kernel(&scene.root).query_row(sql, [], |row| row.get::<_, String>(0));
    assert_eq!(marked.as_deref(), Ok("of-note of-rule"));
}

/// The erase of a rule names the records that quote it, by their keys, and changes no byte of them. It is
/// `pending` while one of them stands, and a repeat says the same, though no row tells the words of the rule by then. With
/// `--with-quotes` the same command takes them whole, and behind its `done` no file holds the words. The record that bob alone
/// reads holds them as well: no answer names or counts it, and it stands. Rejects the `done` of the build before this one, a
/// list that is made behind the overwrite, one that is forgotten with the first answer, and one over every person's records.
#[tokio::test]
async fn an_erase_names_what_quotes_the_memory_and_takes_it_where_it_is_told_to() {
    let scene = Scene::start(Some("ana")).await;
    scene.types(RULE, &[]).await;
    let sql = "SELECT object_id FROM object_registry WHERE source_id='memory_capture'";
    let rule: String = (kernel(&scene.root).query_row(sql, [], |row| row.get(0))).unwrap();
    let mut ana = scene.binds("ana");
    let quote = ana.puts(&format!("In her words: {RULE}"), "");
    ana.puts("Take the Brindlevoe step for it.", "");
    let second = ana.puts("A reading of it.", &format!("She said: {RULE}"));
    let mut his =
        json!({"op": "insert_decision", "spec": spec("his", 1, &format!("His: {RULE}"), "")});
    his["spec"]["principal_only"] = json!(true);
    scene.commits(Some("bob"), "his", vec![his]).await;

    let mut keys = [quote, second];
    keys.sort();
    let stands = json!({"state": "pending", "cause": "quotes", "joined": [], "quotes": keys});
    for _ in 0..2 {
        let (status, mut erase, line) = erase_in(&scene.root, &NAMED, &rule);
        erase["quotes"]
            .as_array_mut()
            .unwrap()
            .sort_by_key(Value::to_string);
        assert_eq!((status, &erase), (1, &stands), "{line}");
        assert!(line.contains("--with-quotes"), "{line}");
        for key in &keys {
            assert_ne!(payload(&scene.root, key), marker());
        }
    }
    let taken = erase_in(
        &scene.root,
        &[&NAMED[..], &["--with-quotes"]].concat(),
        &rule,
    );
    assert_eq!((taken.0, &taken.1), (0, &done()), "{}", taken.2);
    for key in &keys {
        assert_eq!(payload(&scene.root, key), marker());
    }
    let (status, erase, _) = erase_in(&scene.root, &NAMED, &rule);
    assert_eq!((status, erase), (0, done()));
    let holds =
        "SELECT object_id FROM decisions WHERE instr(decision_payload,'brindlevoe pipeline')>0";
    let holds = kernel(&scene.root).query_row(holds, [], |row| row.get::<_, String>(0));
    assert_eq!(holds.as_deref(), Ok("his"));
    let held = scan(&scene.root, "brindlevoe pipeline", &[]);
    assert!(
        held.iter().all(|place| place.starts_with(KERNEL_STORE)),
        "{held:#?}"
    );
}

/// What many records say alike makes none of them a quote of another: the labels, the expiry and a short reason of a rejected
/// approach, the label of what a user stated, a heading, and the reason that an agent gives for each. One that quotes the
/// strategy or the reason of the erased record in what it says is named. Rejects a look for a summary as it is stored, and
/// one for a reason in a reason.
#[tokio::test]
async fn an_erase_names_no_memory_for_the_words_that_many_memories_share() {
    let scene = Scene::start(None).await;
    const WHY: &str = "The user said so in the review of the release plan on Monday.";
    let rejected = |of: &str, strategy: &str| {
        format!(
            "Trigger: {of}\nRejected strategy: {strategy}\nRejection reason: it is far too slow\nExpires at: 1803686400000"
        )
    };
    let strategy = "squash the whole ledger history into one commit";
    for (id, kind, summary, rationale) in [
        (
            "erased",
            "REJECTED_APPROACH",
            &*rejected("the ledger", strategy),
            WHY,
        ),
        (
            "like",
            "REJECTED_APPROACH",
            &*rejected("the archive", "drop the oldest shards"),
            WHY,
        ),
        ("quote", "PROJECT_RULES", &*format!("Never {strategy}."), ""),
        (
            "why",
            "PROJECT_RULES",
            &*format!("Behind the ledger rule: {WHY}"),
            "",
        ),
        (
            "rule",
            "PROJECT_RULES",
            "User stated: Run tests before a push.",
            "stated",
        ),
        (
            "other",
            "PROJECT_RULES",
            "User stated: Run tests on two hosts.",
            "stated",
        ),
        ("short", "PROJECT_RULES", "Use tabs.", "said"),
        ("shorter", "PROJECT_RULES", "Use tabs.", "said"),
    ] {
        let mut spec = spec(id, 1, summary, rationale);
        spec["decision_kind"] = json!(kind);
        let insert = json!({"op": "insert_decision", "spec": spec});
        let answer = scene.commits(None, id, vec![insert]).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
    }
    let named = ["--workspace", WORKSPACE];
    for (key, expected) in [
        ("erased", quoted(done(), &["quote", "why"])),
        ("rule", done()),
        ("short", done()),
    ] {
        let (_, erase, line) = erase_in(&scene.root, &named, key);
        assert_eq!(erase, expected, "{key}: {line}");
    }
}
