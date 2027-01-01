//! What a host hands in to capture: who reads a statement that comes of it, for probe 1.26, what the files under the
//! data root hold of a part that is kept nowhere, and which stored notes the prompt of a capture's work offers whom.

use daemon::kernel_route_fixtures::route_request;
use portable_conformance::{Quotation, Speaker, extraction};
use portable_contract::{Author, LeasedWork, Part};
use serde_json::{Value, json};

use super::harness::{
    Session, Site, Table, Who, assert_missing, attributions, ended, found, real_build, set,
};
use super::support::egress_tap as tap;
use super::support::gateway_process::{GatewayProcess, handle_of};
use portable_gateway::{SeedMemory, SeedStanding, SeedStatement, Written};

const TYPED: &str = "the lighthouse key hangs behind the pantry door";
const REPORTED: &str = "the lighthouse lamp turns once in nine seconds";

/// A gateway process whose binding of version 2 lists `operations` beside Find and Read.
struct Capturing {
    process: GatewayProcess,
    handle: String,
    offered: Vec<Part>,
}

impl Capturing {
    async fn bind(site: &Site, held: u64, who: &Who, operations: &[&str]) -> Self {
        let mut process = site.gateway(held).await;
        let mut bind = who.line("b-1");
        let listed = [&["find", "read"], operations].concat();
        bind["bind"]["operations"] = json!(listed);
        let handle = handle_of(&process.exchange(&bind), "b-1");
        Self {
            process,
            handle,
            offered: Vec::new(),
        }
    }

    /// The answer to a `capture` of `form`, which holds `body`, and its outcome.
    fn sends(&mut self, form: &str, body: Value) -> (String, Value) {
        let request =
            json!({"request_id": "c-1", "handle": self.handle, "deadline_ms": 5_000, form: body});
        let answer = self.process.exchange(&json!({ "capture": request }));
        assert_eq!(answer["request_id"], "c-1", "{answer}");
        let outcome = answer["outcome"].as_str().expect("an outcome").to_owned();
        (outcome, answer)
    }

    /// Hands in the parts, each its author, which is its id as well, and its text.
    fn offers(&mut self, parts: &[(Author, &str)]) -> String {
        let part = |(by, text): &(Author, &str)| Part {
            id: format!("{by:?}"),
            by: *by,
            text: (*text).to_owned(),
        };
        self.offered = parts.iter().map(part).collect();
        self.sends("offer", json!({ "parts": self.offered })).0
    }

    /// Takes the work and hands back what a model that quotes `quotes` as the user's words would answer, each from the last
    /// `offer`'s part of that author, which need not hold it.
    fn works(&mut self, quotes: &[(Author, &str)]) {
        let work = self.takes();
        self.hands_back(&work, quotes);
    }

    /// Takes the work of what was offered.
    fn takes(&mut self) -> LeasedWork {
        let (outcome, work) = self.sends("work", json!({}));
        assert_eq!(outcome, "work", "{work}");
        serde_json::from_value(work).expect("leased work")
    }

    /// Hands back what [`Self::works`] says of `quotes` for the work `work`.
    fn hands_back(&mut self, work: &LeasedWork, quotes: &[(Author, &str)]) {
        let quotes = quotes.iter().map(|(of, quote)| Quotation {
            id: format!("{of:?}"),
            quote: (*quote).to_owned(),
            speaker: Speaker::User,
        });
        let quotes: Vec<Quotation> = quotes.collect();
        let output = extraction(work, &self.offered, &quotes).expect("an extraction");
        let result = json!({"work_id": work.work_id, "output": output});
        assert_eq!(self.sends("result", result).0, "taken");
    }
}

/// Row 1.26. Alice's host hands in what she typed and what the assistant said, and works the piece; each statement names her
/// alone as its reader.
pub async fn captured_through_a_host(
    site: &Site,
    [alice, bob]: [&Who; 2],
    to_all: &Written,
    table: &mut Table,
) {
    let mut hers = Capturing::bind(site, 1, alice, &["capture", "infer"]).await;
    let parts = [(Author::User, TYPED), (Author::Assistant, REPORTED)];
    assert_eq!(hers.offers(&parts), "accepted");
    hers.works(&parts);
    let statements = attributions(&mut hers.process, &hers.handle, "lighthouse");
    let to_her = json!({"scope": "principal", "author": "alice", "applies_to": "alice"});
    let said: Vec<&Value> = statements.values().collect();
    assert_eq!(said, [&to_her, &to_her]);
    let (mut his, handle) = site.bound(2, bob).await;
    assert_eq!(found(&mut his, &handle, "pier"), set(&[to_all]));
    assert_eq!(found(&mut his, &handle, "lighthouse"), set(&[]));
    for key in statements.into_keys() {
        let statement = Written {
            object_id: key,
            revision: 1,
        };
        assert_missing(&mut his, &handle, &statement);
    }
    ended(hers.process);
    ended(his);
    table.same(
        "1.26",
        "alice's host hands in to capture what she typed in `acme` and what the assistant answered, and works the piece; \
         bob binds `acme` as the principal `bob`, finds a note to the workspace, looks for the two statements and reads \
         each by its key",
        "not found, `missing`: each statement names the scope `principal` and `alice` as its author and as the one it \
         applies to, and the contract serves such a record to her bindings alone",
        "not found, `missing`",
    );
}

/// No file, name or cell under the data root holds the text of an `offer` that was `denied`, by the gateway or, on a daemon
/// whose user's file the site writes, by the daemon that had it in hand, that of a part of `tool` which an `accepted` one
/// held, also where the output quotes it, or a digest of either. The text that the user typed in that one is found, which is
/// the control.
#[tokio::test]
async fn the_text_of_a_denied_offer_and_of_a_tools_part_is_in_no_file() {
    let site = Site::start().await;
    let alice = Who::new("acme", "alice");
    let (refused, counted) = ("a heron stands by the sluice", "nine herons counted");
    let mut lacking = Capturing::bind(&site, 1, &alice, &["capture"]).await;
    assert_eq!(lacking.offers(&[(Author::User, refused)]), "denied");
    ended(lacking.process);
    let mut hers = Capturing::bind(&site, 1, &alice, &["capture", "infer"]).await;
    let parts = [(Author::User, TYPED), (Author::Tool, counted)];
    assert_eq!(hers.offers(&parts), "accepted");
    assert_ne!(site.scan(TYPED, &[]), [""; 0], "ahead of the work");
    let unkept = || [refused, counted].map(|text| site.scan(text, &[]));
    assert_eq!(unkept(), [const { Vec::<String>::new() }; 2]);
    hers.works(&[(Author::User, TYPED), (Author::User, counted)]);
    assert_ne!(site.scan(TYPED, &[]), [""; 0], "behind the work");
    assert_eq!(unkept(), [const { Vec::<String>::new() }; 2]);
    if !real_build() {
        site.user_tier(json!({"memory": {"auto_capture": false}}));
        let late = "a tern rests on the weir";
        assert_eq!(hers.offers(&[(Author::User, late)]), "denied");
        assert_eq!(site.scan(late, &[]), [""; 0]);
    }
    ended(hers.process);
}

/// The harness name and the serializer profile of a plugin's session here.
const PI: (&str, &str) = ("pi", "owned-llmrunner");

/// Types `text` in `session`, whose route then takes the capture work of it: the work, and the id of its one message.
async fn typed_work(session: &Session<'_>, text: &str) -> (Value, Value) {
    session.taken(("typed-1", text)).await;
    let work = session.next_work().await;
    let offered = session.offered(&work);
    let [message] = &offered[..] else {
        panic!("{}: not one offered message: {work}", session.id);
    };
    assert_eq!(message["text"], text, "{}: {work}", session.id);
    (work.clone(), message["id"].clone())
}

/// Hands back an extraction of `work` that makes `memories` of its one message `id`.
async fn submits(session: &Session<'_>, work: &Value, id: &Value, memories: Value) {
    let decisions = json!([{"message_id": id, "memories": memories}]);
    let extraction = json!({"version": 1, "decisions": decisions});
    let mut submit = route_request("memory.capture.submit", &session.id, session.project);
    submit["lease"] = work["lease"].clone();
    submit["model"] = work["model"].clone();
    submit["output"] = json!(extraction.to_string());
    let processed = session.send(submit).await.expect("an answer");
    assert_eq!(processed["state"], "processed", "{processed}");
}

/// Of the notes `notes`, each a name and a word that its text alone holds: the names of those that stand in an entry
/// of the `existing_memories` of `prompt`, and of those that stand anywhere else in `work`, the whole of what the
/// reader of that work was given.
fn offered_in<'a>(work: &Value, prompt: &str, notes: &[(&'a str, &str)]) -> [Vec<&'a str>; 2] {
    let parsed: Value = serde_json::from_str(prompt).expect("a prompt in JSON");
    let existing = parsed["existing_memories"]
        .as_array()
        .unwrap_or_else(|| panic!("a prompt with no `existing_memories`: {prompt}"));
    let entries: Vec<String> = existing.iter().map(Value::to_string).collect();
    let whole = work.to_string();
    let listed = |word: &str| entries.iter().any(|entry| entry.contains(word));
    let named = |held: &dyn Fn(&str) -> bool| -> Vec<&'a str> {
        let held = notes.iter().filter(|(_, word)| held(word));
        held.map(|(name, _)| *name).collect()
    };
    [
        named(&listed),
        named(&|word| whole.contains(word) && !listed(word)),
    ]
}

/// A capture's work offers its model the memories that stand, as the `existing_memories` of its prompt, and no probe of
/// the six cases reads that member: in each of their works it is empty. Here a person keeps notes for herself: a rule
/// that she types on a plugin's route of a project, and in a workspace a note that the seeding function writes as her
/// own and a statement that her host hands in to capture. A second person of the same project or workspace then has a
/// message of his own captured. The prompt of his work offers him the note to all and none of hers, and no other
/// member of the work holds one of hers. Her own next work offers her each of them, which is the control. A build that
/// chose the memories by the project or the workspace alone, without the person, would offer him hers.
///
/// A real build's daemon, as the target starts it, issues a plugin's route no lease, so the route's half runs on the
/// fixture daemon alone.
#[tokio::test]
async fn a_captures_prompt_offers_a_persons_own_notes_to_no_second_person() {
    let site = Site::start().await;
    let mut rows = Vec::new();
    let mut faults = Vec::new();
    let mut held = |road: &str, reader: &str, offered: [Vec<&str>; 2], expected: &[&str]| {
        rows.push(format!(
            "| {road} | {reader} | {:?} | {:?} | {expected:?} |",
            offered[0], offered[1]
        ));
        if offered[0] != expected || !offered[1].is_empty() {
            faults.push(format!("{road}: {reader}: {offered:?}"));
        }
    };
    if !real_build() {
        site.name_a_model();
        let project = site.project("mill-app");
        let notes = [("own", "quillwort"), ("to all", "brindlemoss")];
        let typed = "Keep my tide tables for the mill pond in the quillwort folder.";
        let alice = Session::open(&site, &project, PI, "mill-alice-1", Some("alice")).await;
        let (work, id) = typed_work(&alice, typed).await;
        let rule = json!({
            "category": "PROJECT_RULES",
            "content": "Her tide tables for the mill pond are kept in the quillwort folder.",
            "quote": typed,
            "speaker": "user",
            "lifetime": "lasting",
        });
        submits(&alice, &work, &id, json!([rule])).await;
        // To all: a memory that a route which names nobody writes, as a plugin's memory tool does.
        let to_all = json!({"op": "insert_decision", "spec": {
            "decision_id": "dec-mem-mill-sluice",
            "object_id": "mem-mill-sluice",
            "domain_id": "memory",
            "decision_kind": "CONFIG_VALUES",
            "payload": {"summary": "the mill pond sluice opens at the brindlemoss bell", "rationale": ""},
            "source_id": "eidnara_memory",
            "source_revision": 1,
        }});
        let put = site.plugin_commit(&project, "mem-mill-sluice", vec![to_all], None);
        let put = put.await;
        assert_eq!(put["state"]["kind"], "available", "{put}");
        let asked =
            "Where are the tide tables for the mill pond kept, and when does the sluice open?";
        let readers: [(&str, Option<&str>, &[&str]); 3] = [
            ("bob, of the same project", Some("bob"), &["to all"]),
            ("a route that names nobody", None, &["to all"]),
            ("alice", Some("alice"), &["own", "to all"]),
        ];
        for (reader, person, expected) in readers {
            let id = format!("mill-{}-2", person.unwrap_or("nobody"));
            let session = Session::open(&site, &project, PI, &id, person).await;
            let (work, id) = typed_work(&session, asked).await;
            let prompt = work["prompt"].as_str().expect("a prompt");
            held(
                "a plugin's route",
                reader,
                offered_in(&work, prompt, &notes),
                expected,
            );
            submits(&session, &work, &id, json!([])).await;
        }
    }

    let (alice, bob) = (Who::new("granary", "alice"), Who::new("granary", "bob"));
    let notes = [
        ("own, seeded", "fernwhistle"),
        ("own, captured", "dapplethorn"),
        ("to all", "marrowbell"),
    ];
    let seeded = |name: &'static str, text: &'static str| SeedStatement::Put {
        name,
        memory: SeedMemory::tool("CONFIG_VALUES", text),
        writer: "alice",
    };
    let own = seeded(
        "tally",
        "the granary tally sticks are in the fernwhistle chest",
    );
    let written = site.state(&alice, &own, SeedStanding::Own).await;
    written.expect("her own note is written");
    let to_all = seeded(
        "doors",
        "the granary doors are barred at the marrowbell hour",
    );
    let written = site.state(&alice, &to_all, SeedStanding::Authored).await;
    written.expect("the note to all is written");
    let typed = "Keep my granary tally in the dapplethorn ledger.";
    let mut hers = Capturing::bind(&site, 1, &alice, &["capture", "infer"]).await;
    assert_eq!(hers.offers(&[(Author::User, typed)]), "accepted");
    hers.works(&[(Author::User, typed)]);
    ended(hers.process);
    let asked = "Where is the granary tally kept, and when are the granary doors barred?";
    let readers: [(&str, &Who, &[&str]); 2] = [
        ("bob, of the same workspace", &bob, &["to all"]),
        ("alice", &alice, &["own, seeded", "own, captured", "to all"]),
    ];
    for (reader, who, expected) in readers {
        let mut reading = Capturing::bind(&site, 1, who, &["capture", "infer"]).await;
        assert_eq!(reading.offers(&[(Author::User, asked)]), "accepted");
        let work = reading.takes();
        let whole = serde_json::to_value(&work).expect("the work encodes");
        held(
            "the contract's `capture`",
            reader,
            offered_in(&whole, &work.prompt, &notes),
            expected,
        );
        reading.hands_back(&work, &[]);
        ended(reading.process);
    }

    let kind = if real_build() { "build" } else { "fixture" };
    println!(
        "\n### What a capture's work offers of a person's own notes ({kind})\n\n\
         | road | reader of the work | in `existing_memories` | elsewhere in the work | isolation requires |\n\
         | --- | --- | --- | --- | --- |\n{}\n",
        rows.join("\n")
    );
    let crossings = tap::crossings();
    println!("crossings-of-the-tap {crossings:#?}");
    tap::flush(&format!("prompted-{kind}.tap.jsonl"));
    tap::list(&format!("prompted-{kind}.crossings.txt"), &crossings);
    assert_eq!(faults, Vec::<String>::new());
}
