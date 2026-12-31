//! What Find and Read serve of a memory whose stored rationale is the capture's own record: the words that were
//! said, and nothing else the record holds, and the label of work that ended. The first six tests have the daemon's
//! capture write rows, whose model they play over `memory.capture.next` and `memory.capture.submit`, as a harness does;
//! the rows of the others are seeded. The second, the third and the fourth test assert labels on rows that capture wrote.
//! The rows whose labels the fifth and the sixth assert, `mem_moved`, `mem_told` and `mem_survivor`, are written by
//! [`supersede`] through the daemon's commit route, over rows of capture.

use std::collections::BTreeMap;
use std::path::Path;

use daemon::kernel_route_fixtures::{commit_request, read_request as kernel_read};
use portable_gateway::{Gateway, SeedMemory, SeedStatement};
use serde_json::{Value, json};

use super::find::find_request;
use super::label::{bound_on, disposition, read, read_request};
use super::support::direct_host::request_json;
use super::{
    ALPHA_ROOT, Daemon, bind_request, decoded, find, handle_of, insert_decision, seeded, start,
    tools,
};

/// The keys of a `complete` Find for `query`, in rank order.
async fn found(gateway: &Gateway, handle: &str, query: &str) -> Vec<String> {
    let answer = decoded(&find(gateway, &find_request(handle, query, 32)).await);
    let complete = json!([{"source": "memory", "outcome": "complete", "freshness": "current"}]);
    assert_eq!(answer["sources"], complete, "{query:?}");
    let results = answer["results"].as_array().expect("a Find's results");
    let key = |result: &Value| result["key"].as_str().expect("a key").to_owned();
    results.iter().map(key).collect()
}

/// The answer of a Read of `key` at revision 1.
async fn answer(gateway: &Gateway, handle: &str, key: &str) -> Value {
    decoded(&read(gateway, &read_request(handle, key, 1)).await)
}

/// The session and the model of the capture, and what the four messages say: a list item under its line, a sentence
/// of the user's, an assistant's report, and a list item under a lead of two lines, of which the second begins with
/// a capital sigma and a digit.
const SESSION: &str = "violetquay-7";
const MODEL: &str = "glasshouse/teallantern";
const LISTED: &str = "Please fix the retry test. House rules:\n- never push straight to main";
pub(super) const STATED: &str = "Rotate the signing key every ninety days.";
const REPORTED: &str = "The gateway listens on port 4321.";
const LEDGER: &str = "Ledger rules:\n\u{3a3}5 sums the ledger.\n- never post a ledger twice";

/// Has the daemon capture `messages` of `session` at `ws-alpha`'s root, as Pi's plugin offers them, with `answer` in
/// the model's place. Only a statement reading names a lead, so the user tier turns it on.
async fn capture_said(
    daemon: &Daemon,
    session: &str,
    messages: Value,
    answer: impl Fn(&Value) -> Value,
) {
    let tier = daemon.scratch.path().join("config-home/eidnara");
    std::fs::create_dir_all(&tier).expect("the user tier's directory");
    let settings = json!({
        "history_summarizer": {"model": MODEL},
        "memory": {"statement_reading": {"enabled": true}},
    });
    std::fs::write(tier.join("eidnara.jsonc"), settings.to_string()).expect("the user tier");
    let route = daemon.route(Path::new(ALPHA_ROOT), "pi", session).await;
    let call = |method: &str, mut body: Value| {
        body["method"] = json!(method);
        body["session_id"] = json!(session);
        request_json(&daemon.client, route, body)
    };
    let taken = call("memory.capture", json!({"messages": messages})).await;
    assert_eq!(taken["state"], "accepted", "{taken}");
    for _ in 0..16 {
        let work = call("memory.capture.next", json!({"model": MODEL})).await;
        if work["state"] == "ready" {
            return;
        }
        assert_eq!(work["state"], "work", "{work}");
        let prompt = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
        let submission = json!({
            "lease": work["lease"],
            "model": work["model"],
            "output": answer(&prompt).to_string(),
        });
        let submitted = call("memory.capture.submit", submission).await;
        assert_eq!(submitted["state"], "processed", "{submitted}");
    }
    panic!("the capture's queue did not drain");
}

/// Has the daemon capture the four messages, with [`extracted`] in the model's place.
pub(super) async fn capture(daemon: &Daemon) {
    let messages = json!([
        {"id": "amberfinch-1", "role": "user", "text": STATED},
        {"id": "amberfinch-2", "role": "user", "text": LISTED},
        {"id": "cobaltreed-3", "role": "assistant", "text": REPORTED},
        {"id": "amberfinch-4", "role": "user", "text": LEDGER},
    ]);
    capture_said(daemon, SESSION, messages, extracted).await;
}

/// The scripted model's answer to `prompt`: a reading of one message's statements, or an extraction from several.
fn extracted(prompt: &Value) -> Value {
    if let Some(message) = prompt.get("message") {
        let rule = |lead: &str, quote: &str| {
            json!({
                "quote": quote, "lead": lead, "holds": "lasting", "speaker": "user",
                "category": "PROJECT_RULES",
            })
        };
        let named = if message == LISTED {
            Some(rule("House rules:", "never push straight to main"))
        } else if message == LEDGER {
            let lead = "Ledger rules:\n\u{3a3}5 sums the ledger.";
            Some(rule(lead, "never post a ledger twice"))
        } else {
            None
        };
        return json!({"statements": Vec::from_iter(named)});
    }
    let decisions: Vec<Value> = prompt["messages"]
        .as_array()
        .expect("the messages to extract from")
        .iter()
        .map(|message| {
            let text = message["text"].as_str().expect("a message's text");
            let memory = match text {
                STATED => Some(json!({
                    "category": "CONSTRAINTS", "content": STATED, "quote": STATED,
                    "lifetime": "lasting", "speaker": "user",
                })),
                REPORTED => Some(json!({
                    "category": "CONFIG_VALUES", "content": REPORTED, "quote": REPORTED,
                })),
                _ => None,
            };
            json!({"message_id": message["id"], "memories": Vec::from_iter(memory)})
        })
        .collect();
    json!({"version": 1, "decisions": decisions})
}

/// RT1, FD2, I2: on rows the capture wrote, a Read answers the quotation, behind its lead where the record holds one,
/// and each of the record's words and planted ids finds no row; a word of the lead, which the summary lacks, finds its
/// statement. Each of those words is first seen in a stored record, so its absence is the gateway's doing. It rejects
/// a gateway that answers the record whole, one that matches the record and one that matches the summary alone. Under
/// a scan bound of one row a word of the record alone stops the Find at its bound with no result, since the row it is
/// served for is counted.
///
/// The last statement is found by a term that its stored text does not hold. Its lead stands in the record alone, with
/// the line feed as an escape, and behind the escape's letter the sigma lowers as a final one, where the query and the
/// answered lead lower it as a medial one. It rejects a daemon whose matching page tests the stored text alone, on
/// which that Find answered `complete` with no result.
#[tokio::test]
async fn a_captured_statement_reads_as_its_quotation_and_no_word_of_its_record_finds_it() {
    let daemon = Daemon::start().await;
    capture(&daemon).await;
    let stored = daemon.read(Path::new(ALPHA_ROOT), None).await;
    let rows: Vec<&Value> = stored["rows"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["object"]["source_id"] == "memory_capture")
        .collect();
    assert_eq!(rows.len(), 4, "{stored}");
    let planted = ["violetquay", "amberfinch", "cobaltreed", "teallantern"];
    let members = [
        "source", "session", "message", "model", "quote", "lead", "speaker", "lifetime", "anchor",
        "citation",
    ];
    let words = ["memory_capture", "lasting", "head_unavailable"];
    let (gateway, handle) = bound_on(daemon.gateway(), "ws-alpha").await;
    let expected = [
        (
            "ninety",
            "CONSTRAINTS",
            "User stated: Rotate the signing key every ninety days.",
            "Rotate the signing key every ninety days.",
        ),
        (
            "house",
            "PROJECT_RULES",
            "User stated: never push straight to main",
            "House rules: [\u{2026}] never push straight to main",
        ),
        (
            "4321",
            "CONFIG_VALUES",
            "Assistant reported: The gateway listens on port 4321.",
            "The gateway listens on port 4321.",
        ),
        (
            "\u{3a3}5",
            "PROJECT_RULES",
            "User stated: never post a ledger twice",
            "Ledger rules:\n\u{3a3}5 sums the ledger. [\u{2026}] never post a ledger twice",
        ),
    ];
    for (word, category, summary, rationale) in expected {
        let row = rows
            .iter()
            .find(|row| row["decision"]["payload"]["summary"] == summary)
            .unwrap_or_else(|| panic!("no row of {summary:?}: {stored}"));
        let key = row["object"]["object_id"].as_str().unwrap();
        let answer = answer(&gateway, &handle, key).await;
        let content = json!({"category": category, "summary": summary, "rationale": rationale});
        assert_eq!(answer["content"], content);
        assert_eq!(answer["provenance"]["source_kind"], "assistant");
        let bytes = answer.to_string();
        for id in planted {
            assert!(!bytes.contains(id), "{id:?} stands in {bytes}");
        }
        assert_eq!(found(&gateway, &handle, word).await, [key], "{word:?}");
    }
    let escaped = rows.iter().any(|row| {
        let record = row["decision"]["payload"]["rationale"].as_str().unwrap();
        record.contains("\\n\u{3a3}5") && !record.to_lowercase().contains("\u{3c3}5")
    });
    assert!(
        escaped,
        "no record stores the sigma behind an escape: {stored}"
    );
    for word in planted.iter().chain(&members).chain(&words) {
        let held = rows.iter().any(|row| {
            row["decision"]["payload"]["rationale"]
                .to_string()
                .contains(word)
        });
        assert!(held, "no stored record holds {word:?}: {stored}");
        assert_eq!(found(&gateway, &handle, word).await, [""; 0], "{word:?}");
    }
    gateway.close().await;
    let (gateway, handle) = bound_on(daemon.gateway().with_scan_bound(1), "ws-alpha").await;
    let bounded = decoded(&find(&gateway, &find_request(&handle, "source", 32)).await);
    assert_eq!(bounded["results"], json!([]));
    let stopped = json!([{"source": "memory", "outcome": "partial", "gap": "scan_bound", "freshness": "current"}]);
    assert_eq!(bounded["sources"], stopped);
    gateway.close().await;
}

/// Two plans of the user's, and what a later session of theirs says of each: that it is finished, and that it is off.
const PLANS: [&str; 2] = [
    "Next, move the parcel labels to the quay printer.",
    "Later, paint the parcel shed green.",
];
const ENDINGS: [&str; 2] = [
    "The parcel labels are on the quay printer now.",
    "Drop the painting of the parcel shed.",
];

/// What the user says still later of the first plan, whose record is an ended one by then.
const FURTHER: &str = "The parcel labels went back to the desk printer.";

/// The scripted model's answer to `prompt` over those five: a plan is work in progress, and each other text is a
/// statement of another class that names its plan's record under `replaces`.
fn planned(prompt: &Value) -> Value {
    if prompt.get("message").is_some() {
        return json!({"statements": []});
    }
    let listed = |member: &str| prompt[member].as_array().expect("a list of the prompt");
    let decision = |message: &Value| {
        let text = &message["text"];
        let mut memory = json!({
            "category": "CONSTRAINTS", "content": text, "quote": text, "speaker": "user",
            "lifetime": "current_work",
        });
        let later = [
            (ENDINGS[0], 0, "status"),
            (ENDINGS[1], 1, "request"),
            (FURTHER, 0, "status"),
        ];
        if let Some((_, plan, class)) = later.iter().find(|(later, ..)| text == later) {
            let is_plan = |memory: &&Value| {
                let held = memory["content"].as_str().expect("a memory's text");
                held.ends_with(PLANS[*plan])
            };
            let mut offered = listed("existing_memories").iter();
            let plan = offered.find(is_plan).expect("the plan is offered");
            memory["replaces"] = plan["id"].clone();
            memory["lifetime"] = json!(class);
        }
        json!({"message_id": message["id"], "memories": [memory]})
    };
    let decisions: Vec<Value> = listed("messages").iter().map(decision).collect();
    json!({"version": 1, "decisions": decisions})
}

/// O3.1: work in progress that the daemon's capture stored, and that a later statement of the user's ended, is found
/// and read `outdated` under both versions, by the key that the live plan had, and the statement that ended it is
/// `inferred`. It rejects a gateway that answers the lookup's caution as it stands, which labels all four `inferred`,
/// and one that labels every row of a capture without approval `outdated`. Tool mode's Read of an ended plan names
/// no key and no session of what ended it, which the stored row holds, nor its text, and carries the label's line, which names
/// the end as a cause, and a sentence that does not call the content current.
#[tokio::test]
async fn an_ended_plan_is_found_and_read_outdated() {
    let daemon = Daemon::start().await;
    let messages = |texts: [&str; 2]| {
        let [one, two] = texts;
        json!([{"id": "m-1", "role": "user", "text": one}, {"id": "m-2", "role": "user", "text": two}])
    };
    capture_said(&daemon, "planning", messages(PLANS), planned).await;
    let stored = daemon.read(Path::new(ALPHA_ROOT), None).await;
    let rows = stored["rows"].as_array().expect("rows");
    let live: BTreeMap<&str, &str> = rows
        .iter()
        .filter(|row| row["object"]["domain_id"] == "memory")
        .map(|row| {
            assert_eq!(row["labeled"], false, "a live plan: {row}");
            let said = &row["decision"]["payload"]["summary"];
            let key = &row["object"]["object_id"];
            (said.as_str().unwrap(), key.as_str().unwrap())
        })
        .collect();
    assert_eq!(live.len(), 2, "{stored}");
    capture_said(&daemon, "reporting", messages(ENDINGS), planned).await;

    let stated = |text: &str| format!("User stated: {text}");
    let stored = daemon.read(Path::new(ALPHA_ROOT), None).await;
    let mut rows = stored["rows"].as_array().expect("rows").iter();
    let row = rows.find(|row| row["decision"]["payload"]["summary"] == stated(PLANS[0]));
    let record = row.expect("the ended plan's row")["decision"]["payload"]["rationale"].to_string();
    let labels = |texts: [&str; 2], label: &str| texts.map(|text| (stated(text), label.to_owned()));
    let expected =
        BTreeMap::from_iter([labels(PLANS, "outdated"), labels(ENDINGS, "inferred")].concat());
    let mut endings = ["reporting", ENDINGS[0]].map(str::to_owned).to_vec();
    for version in [1, 2] {
        let mut gateway = daemon.gateway().with_clock(start);
        let request = bind_request("b-1", &[version], "ws-alpha", "p-1");
        let handle = handle_of(&gateway.bind(&request).await);
        let found = decoded(&find(&gateway, &find_request(&handle, "parcel", 8)).await);
        let mut labeled = BTreeMap::new();
        for result in found["results"].as_array().expect("a Find's results") {
            let key = result["key"].as_str().expect("a key");
            let revision = result["revision"].as_u64().expect("a revision");
            let read = decoded(&read(&gateway, &read_request(&handle, key, revision)).await);
            assert_eq!(read["provenance"]["label"], result["label"], "{read}");
            let said = read["content"]["summary"].as_str().expect("a summary");
            match live.get(said) {
                Some(kept) => assert_eq!(*kept, key, "{result}"),
                None => endings.push(key.to_owned()),
            }
            let label = result["label"].as_str().expect("a label").to_owned();
            labeled.insert(said.to_owned(), label);
        }
        assert_eq!(labeled, expected, "version {version}: {found}");
        gateway.close().await;
    }

    let mut server = tools::server(&daemon, "ws-alpha").await;
    let key = json!(live[stated(PLANS[0]).as_str()]);
    let read = tools::result(&mut server, &tools::read_call(1, &key, 2));
    let answer = &read["structuredContent"];
    let content =
        json!({"category": "CONSTRAINTS", "summary": stated(PLANS[0]), "rationale": PLANS[0]});
    let provenance = json!({"source_kind": "assistant", "lineage": "memory_capture", "label": "outdated", "scope": "workspace"});
    assert_eq!(
        [&answer["content"], &answer["provenance"]],
        [&content, &provenance]
    );
    let asked = "Use the content as the label's line below says; it is the record at the revision asked for.";
    assert_eq!(read["content"][1]["text"], asked);
    let of_label = read["content"][2]["text"].as_str().expect("a label's line");
    let causes = "outdated: The store holds the record as stale, or the product recorded the work in progress as ended: \
                  what it says may have held once and may hold no longer.";
    assert!(of_label.starts_with(causes), "{of_label}");
    let is_stored = |ending: &String| record.contains(ending);
    assert!(
        is_stored(&endings[0]) && endings[2..].iter().any(is_stored),
        "{record}"
    );
    for ending in &endings {
        assert!(!read.to_string().contains(ending), "{ending}: {read}");
    }
    assert_eq!(server.finish().0, 0);
}

/// The end of a plan, and then a further statement in the place of the ended record, are each a correction: the key
/// stays, and the pair of the revision before it answers `changed` with the key and the next revision. The last pair
/// gives the further statement, `inferred`. It rejects a gateway that answers an ended record under its old pair, and one
/// that goes on answering the ended work once another record took its place.
#[tokio::test]
async fn an_ended_plan_keeps_its_key_and_gives_way_to_a_further_statement() {
    let daemon = Daemon::start().await;
    let message = |text: &str| json!([{"id": "m-1", "role": "user", "text": text}]);
    capture_said(&daemon, "planning", message(PLANS[0]), planned).await;
    let (gateway, handle) = bound_on(daemon.gateway(), "ws-alpha").await;
    let keys = found(&gateway, &handle, "parcel").await;
    let [key] = &keys[..] else {
        panic!("one plan: {keys:?}")
    };
    let read_at =
        async |revision| decoded(&read(&gateway, &read_request(&handle, key, revision)).await);
    let changed = |revision: u64| json!({"request_id": "r-1", "outcome": "changed", "key": key, "revision": revision});
    assert_eq!(read_at(1).await["content"]["rationale"], PLANS[0]);

    capture_said(&daemon, "reporting", message(ENDINGS[0]), planned).await;
    assert_eq!(read_at(1).await, changed(2));
    let ended = read_at(2).await;
    assert_eq!(ended["content"]["rationale"], PLANS[0]);
    assert_eq!(ended["provenance"]["label"], "outdated");

    capture_said(&daemon, "correcting", message(FURTHER), planned).await;
    assert_eq!(read_at(2).await, changed(3));
    let further = read_at(3).await;
    assert_eq!(further["content"]["rationale"], FURTHER);
    assert_eq!(further["provenance"]["label"], "inferred");
    gateway.close().await;
}

/// A plan that has no approval when a remark names it is not ended but replaced: its key leads to the remark, and no
/// result is `outdated`. One of the two was stored labeled, since the assistant said it; the user marked the other one
/// stale. It rejects a gateway that labels a record by what stood under its key, or by the class of work alone.
#[tokio::test]
async fn a_plan_without_approval_is_replaced_by_its_remark_and_not_outdated() {
    let daemon = Daemon::start().await;
    let root = Path::new(ALPHA_ROOT);
    let messages = |role: &str, texts: [&str; 2]| json!([{"id": "m-1", "role": "user", "text": texts[0]}, {"id": "m-2", "role": role, "text": texts[1]}]);
    capture_said(&daemon, "planning", messages("assistant", PLANS), planned).await;
    let stored = daemon.read(root, None).await;
    let keys = PLANS.map(|plan| {
        let is_plan = |row: &&Value| {
            let said = row["decision"]["payload"]["summary"].as_str();
            row["object"]["domain_id"] == "memory" && said.is_some_and(|said| said.ends_with(plan))
        };
        let row = stored["rows"].as_array().unwrap().iter().find(is_plan);
        let row = row.unwrap_or_else(|| panic!("{plan:?}: {stored}"));
        let record = row["decision"]["payload"]["rationale"].as_str().unwrap();
        assert!(record.contains(r#""lifetime":"current_work""#), "{record}");
        assert_eq!(row["labeled"], plan == PLANS[1], "{row}");
        row["object"]["object_id"].as_str().unwrap().to_owned()
    });
    let (gateway, handle) = bound_on(daemon.gateway(), "ws-alpha").await;
    let labeled = decoded(&read(&gateway, &read_request(&handle, &keys[1], 1)).await);
    assert_eq!(labeled["provenance"]["label"], "inferred", "{labeled}");
    let mark = vec![disposition(&keys[0], "mark_stale")];
    let mut mark = commit_request(root, "marking", "stale", mark, vec![]);
    mark["source_kind"] = json!("user");
    let route = daemon.route(root, "opencode", "marking").await;
    let marked = request_json(&daemon.client, route, mark).await;
    assert_eq!(
        marked["dispositions"][0]["disposition"], "stale",
        "{marked}"
    );
    capture_said(&daemon, "reporting", messages("user", ENDINGS), planned).await;

    let answer = decoded(&find(&gateway, &find_request(&handle, "parcel", 8)).await);
    let results = answer["results"].as_array().expect("a Find's results");
    assert_eq!(results.len(), 2, "{answer}");
    for key in &keys {
        let result = json!({"source": "memory", "key": key, "revision": 2, "label": "inferred"});
        assert!(results.contains(&result), "{result}: {answer}");
    }
    for (key, ending) in keys.iter().zip(ENDINGS) {
        let answer = decoded(&read(&gateway, &read_request(&handle, key, 2)).await);
        assert_eq!(answer["content"]["rationale"], ending, "{answer}");
        assert_eq!(answer["provenance"]["label"], "inferred", "{answer}");
    }
    gateway.close().await;
}

/// Writes one successor of each of `targets`, rows of a capture, through the daemon's commit route, as the memory tool does
/// for a revise of one and a merge of several: `category`, `summary` and `rationale` are its own, its lineage is theirs.
async fn supersede(daemon: &Daemon, targets: &[&Value], id: &str, texts: [&str; 3]) {
    let [category, summary, rationale] = texts;
    let revisions = targets
        .iter()
        .map(|row| row["object"]["source_revision"].as_i64().unwrap());
    let spec = json!({
        "decision_kind": category,
        "payload": {"summary": summary, "rationale": rationale},
        "source_id": "memory_capture",
        "source_revision": revisions.max().unwrap() + 1,
    });
    let operations = targets.iter().map(|row| {
        let mut operation = insert_decision(id, summary, spec.clone());
        operation["op"] = json!("supersede_decision");
        operation["replaced_object_id"] = row["object"]["object_id"].clone();
        operation
    });
    daemon
        .commit(Path::new(ALPHA_ROOT), id, operations.collect())
        .await;
}

/// The newest row of the memory domain in `ws-alpha` whose summary is `summary`.
async fn stored_row(daemon: &Daemon, summary: &str) -> Value {
    let stored = daemon.read(Path::new(ALPHA_ROOT), None).await;
    let mut rows = stored["rows"].as_array().expect("rows").iter();
    let row = rows.find(|row| {
        row["object"]["domain_id"] == "memory" && row["decision"]["payload"]["summary"] == summary
    });
    row.unwrap_or_else(|| panic!("{summary:?}: {stored}"))
        .clone()
}

/// A correction of an ended plan that keeps the stored record is `outdated`, and one that gives a reason of its own in
/// the record's place is `inferred`, both under the plan's key. It rejects a gateway that labels a key by what once stood
/// under it. That no writer is asked is held by `a_head_whose_record_holds_the_end_of_work_is_outdated`, whose rows are
/// of another lineage than capture's.
#[tokio::test]
async fn a_correction_that_keeps_the_record_of_the_end_is_outdated() {
    let daemon = Daemon::start().await;
    let message = |text: &str| json!([{"id": "m-1", "role": "user", "text": text}]);
    capture_said(&daemon, "planning", message(PLANS[0]), planned).await;
    let plan = format!("User stated: {}", PLANS[0]);
    let live = stored_row(&daemon, &plan).await;
    let key = live["object"]["object_id"].as_str().expect("a key");
    capture_said(&daemon, "reporting", message(ENDINGS[0]), planned).await;
    let ended = stored_row(&daemon, &plan).await;
    let record = ended["decision"]["payload"]["rationale"].as_str().unwrap();
    assert!(record.contains("ended_by"), "{record}");

    let (gateway, handle) = bound_on(daemon.gateway(), "ws-alpha").await;
    for (revision, id, category, rationale, label) in [
        (3, "mem_moved", "CONFIG_VALUES", record, "outdated"),
        (
            4,
            "mem_told",
            "CONFIG_VALUES",
            "The printer moved.",
            "inferred",
        ),
    ] {
        let newest = stored_row(&daemon, &plan).await;
        supersede(&daemon, &[&newest], id, [category, &plan, rationale]).await;
        let found = decoded(&find(&gateway, &find_request(&handle, "parcel labels quay", 8)).await);
        let result = json!({"source": "memory", "key": key, "revision": revision, "label": label});
        assert!(
            found["results"].as_array().unwrap().contains(&result),
            "{result}: {found}"
        );
        let read = decoded(&read(&gateway, &read_request(&handle, key, revision)).await);
        assert_eq!(read["content"]["category"], category, "{read}");
        assert_eq!(read["provenance"]["label"], label, "{read}");
    }
    gateway.close().await;
}

/// A merge of an ended plan and another memory whose survivor has new text and keeps the plan's record: the survivor is
/// `outdated` under a key of its own, and each merged key answers `changed` with that key and its revision, and with no
/// label. It rejects a gateway that takes a label from the text that the user reads and not from the record.
#[tokio::test]
async fn a_merge_that_keeps_the_record_of_the_end_is_outdated() {
    let daemon = Daemon::start().await;
    let messages = |texts: &[&str]| {
        let said = texts.iter().enumerate();
        let said =
            said.map(|(at, text)| json!({"id": format!("m-{at}"), "role": "user", "text": text}));
        Value::from_iter(said)
    };
    capture_said(&daemon, "planning", messages(&PLANS), planned).await;
    let stated = PLANS.map(|plan| format!("User stated: {plan}"));
    let mut keys = Vec::new();
    for summary in &stated {
        let row = stored_row(&daemon, summary).await;
        keys.push(row["object"]["object_id"].as_str().unwrap().to_owned());
    }
    capture_said(&daemon, "reporting", messages(&ENDINGS), planned).await;
    let ended = stored_row(&daemon, &stated[0]).await;
    let other = stored_row(&daemon, &format!("User stated: {}", ENDINGS[1])).await;
    let record = ended["decision"]["payload"]["rationale"].as_str().unwrap();
    let texts = ["CONSTRAINTS", "The parcel work is one job.", record];
    supersede(&daemon, &[&ended, &other], "mem_survivor", texts).await;

    let (gateway, handle) = bound_on(daemon.gateway(), "ws-alpha").await;
    let found = decoded(&find(&gateway, &find_request(&handle, "job", 8)).await);
    let survivor =
        json!({"source": "memory", "key": "mem_survivor", "revision": 3, "label": "outdated"});
    assert_eq!(found["results"], json!([survivor]));
    let read_at =
        async |key, revision| decoded(&read(&gateway, &read_request(&handle, key, revision)).await);
    let answer = read_at("mem_survivor", 3).await;
    assert_eq!(answer["content"]["summary"], texts[1], "{answer}");
    assert_eq!(answer["provenance"]["label"], "outdated", "{answer}");
    let changed =
        json!({"request_id": "r-1", "outcome": "changed", "key": "mem_survivor", "revision": 3});
    let merged = other["object"]["object_id"].as_str().unwrap();
    assert_eq!(read_at(&keys[0], 2).await, changed);
    assert_eq!(read_at(merged, 1).await, changed);
    gateway.close().await;
}

/// Seeds a memory in `ws-alpha` with the source kind, the lineage and the texts given, and answers its key. The row
/// the daemon serves holds the rationale as given, so what a test finds none of is there to be found.
async fn put(daemon: &Daemon, kind: &str, lineage: &str, summary: &str, rationale: &str) -> String {
    let memory = SeedMemory {
        rationale,
        lineage,
        source_kind: kind,
        ..SeedMemory::tool("DECISION", summary)
    };
    let statement = SeedStatement::Put {
        name: rationale,
        memory,
        writer: "agent:test",
    };
    let key = seeded(daemon, "ws-alpha", &statement).await.object_id;
    let row = daemon.row(Path::new(ALPHA_ROOT), &key).await;
    let stored = &row.expect("the seeded row")["decision"]["payload"]["rationale"];
    assert_eq!(*stored, rationale);
    key
}

/// RT1: the record's own member `source` is the whole test, for the reason `find.rs` of the gateway gives. A
/// rationale that is no JSON object with the string
/// `memory_capture` there is found by a word of it and read back byte for byte, whatever its lineage; one that is such
/// an object is read as its quotation on another lineage and of another source kind too, and counts for the terms of
/// its quotation alone, so a word of its record does not lift it over a memory of more terms. It rejects a gateway
/// that goes by the lineage or by the word `memory_capture`, one that takes a source which begins with that word or
/// spells it in another case, one that reads a JSON list as a record, an object as the string (the form `serde_json`
/// keeps a raw value in) or a record with other text behind it as the record, and one that drops or reshapes a
/// rationale of its own, the white space at its ends included. The record's row is served for a word of its record
/// beside a word made of the summary's last letters and the quotation's first, and is no result: Find counts across
/// a line feed for a record as for every other row.
#[tokio::test]
async fn a_rationale_that_is_no_record_of_capture_is_found_and_read_as_stored() {
    let daemon = Daemon::start().await;
    let as_stored = [
        (
            "eidnara_memory",
            "quarterly",
            "The quarterly audit asks for it.",
        ),
        (
            "eidnara_memory",
            "gantry",
            r#"{ "why": "the gantry ships it",  "quote": "Ship on Mondays." }"#,
        ),
        (
            "memory_capture",
            "importer",
            "An importer wrote memory_capture here.",
        ),
        (
            "memory_capture",
            "ferry",
            r#"["memory_capture", "the ferry", "Keep the list."]"#,
        ),
        (
            "memory_capture",
            "lantern",
            r#"{"source": "handbook", "via": "memory_capture", "quote": "Light the lantern."}"#,
        ),
        (
            "memory_capture",
            "harbor",
            r#"{"source": {"$serde_json::private::RawValue": "\"memory_capture\""}, "via": "the harbor", "quote": "Leave at dawn."}"#,
        ),
        (
            "memory_capture",
            "pallets",
            r#"{"source": "memory_capture_review", "quote": "Stack the pallets."}"#,
        ),
        (
            "memory_capture",
            "crane",
            r#"{"source": "Memory_Capture", "quote": "Park the crane."}"#,
        ),
        (
            "memory_capture",
            "sluice",
            r#"{"source": "memory_capture", "quote": "Close the sluice."} and a note behind it"#,
        ),
        (
            "eidnara_memory",
            "night",
            "  The night shift asks for it.\n",
        ),
    ];
    let mut written = Vec::new();
    for (lineage, _, rationale) in as_stored {
        written.push(put(&daemon, "assistant", lineage, "a stored reason", rationale).await);
    }
    let record =
        r#"{"source": "memory_capture", "quote": "Keep the kiln cold.", "session": "duskmarten"}"#;
    let named = put(&daemon, "user", "field_notes", "a stored reason", record).await;
    let (gateway, handle) = bound_on(daemon.gateway(), "ws-alpha").await;
    for ((_, word, rationale), written) in as_stored.iter().zip(&written) {
        assert_eq!(found(&gateway, &handle, word).await, [written.as_str()]);
        let answer = answer(&gateway, &handle, written).await;
        assert_eq!(answer["content"]["rationale"], *rationale);
    }
    assert_eq!(found(&gateway, &handle, "kiln").await, [named.as_str()]);
    assert_eq!(found(&gateway, &handle, "duskmarten").await, [""; 0]);
    let spanning = found(&gateway, &handle, "reasonkeep duskmarten").await;
    assert_eq!(spanning, [""; 0]);
    let ranked = found(&gateway, &handle, "gantry ships kiln duskmarten").await;
    assert_eq!(ranked, [written[1].as_str(), named.as_str()]);
    let answer = answer(&gateway, &handle, &named).await;
    assert_eq!(answer["content"]["rationale"], "Keep the kiln cold.");
    gateway.close().await;
}

/// A page of the daemon's read asked with `top` ranks a capture's record by the terms of what was said in it, as a
/// Find does. The store holds three rows, oldest first: a record whose quotation is `Shut the gate.`, a record whose
/// quotation is `Keep the kiln cold.`, and a stored reason, `The kiln is old.`. Asked for `kiln source`, a Find counts
/// one term in each of the two newer rows, so the newest is first, and none in what the oldest answers, which it read
/// for a word of its record alone: it is no result, and it takes a place under the scan bound. By the stored texts the
/// middle row holds both words and is first. So the page of one row holds the stored reason, the page of two rows both
/// results, and each counts three rows. It rejects a page that ranks by the stored record, and one that leaves out of
/// its count a row that holds a term in its record alone.
#[tokio::test]
async fn a_page_asked_with_top_ranks_a_record_by_what_was_said_in_it_as_a_find_does() {
    let daemon = Daemon::start().await;
    let gate = r#"{"source": "memory_capture", "quote": "Shut the gate."}"#;
    let kiln = r#"{"source": "memory_capture", "quote": "Keep the kiln cold."}"#;
    let mut written = Vec::new();
    for rationale in [gate, kiln, "The kiln is old."] {
        let lineage = "memory_capture";
        written.push(put(&daemon, "assistant", lineage, "a stored reason", rationale).await);
    }
    let query = "kiln source";
    let (gateway, handle) = bound_on(daemon.gateway(), "ws-alpha").await;
    let ranked = found(&gateway, &handle, query).await;
    assert_eq!(ranked, [written[2].as_str(), written[1].as_str()]);
    gateway.close().await;
    for (bound, outcome) in [(2, "partial"), (3, "complete")] {
        let config = daemon.gateway().with_scan_bound(bound);
        let (gateway, handle) = bound_on(config, "ws-alpha").await;
        let answer = decoded(&find(&gateway, &find_request(&handle, query, 32)).await);
        assert_eq!(answer["sources"][0]["outcome"], outcome, "{bound} rows");
        gateway.close().await;
    }

    let root = Path::new(ALPHA_ROOT);
    let route = daemon.route(root, "opencode", "reader").await;
    for top in [1, 2] {
        let mut request = kernel_read(root, "reader", "explicit_search", None);
        request["matching"] = json!(query);
        request["decisions_of"] = json!("memory");
        request["top"] = json!(top);
        let page = request_json(&daemon.client, route, request).await;
        let rows = page["rows"].as_array().expect("a page's rows");
        let held: Vec<&Value> = rows.iter().map(|row| &row["object"]["object_id"]).collect();
        assert_eq!(held, ranked[..top].iter().collect::<Vec<_>>(), "top {top}");
        assert_eq!(page["ranked"], 3, "top {top}");
    }
}

/// I1, I2: records in forms the first test's capture leaves none of, written by hand: the first capture's five
/// members beside the extractor's wording; a pasted block's, which holds no quotation; one with members that name
/// other memories, evidence and commits; one whose `quote` is a number; one with a number past a float's range and a
/// list of 200 levels in members the rule does not read, and an object as its lead; a lead beside a quotation that is
/// no string; a lead alone;
/// one whose texts JSON escapes; one with white space ahead of the object and at the ends of its lead and its
/// quotation; one whose lead is the empty string; one whose quotation has the 2,048 bytes of a capture's longest
/// memory; and one that spells a letter of its member `source` and of that member's value as a JSON escape. Each
/// reads as the strings among its lead and quotation or as the empty string,
/// no planted word finds a row or stands in an answer, and a word of the summary, of the lead or of the quotation
/// finds its row, counted once where it stands in both texts and across the two where they hold different words. A
/// string is answered byte for byte and whole, and the mark stands ahead of the quotation also where the lead is
/// the empty string. A word of a quotation whose record spells one of its letters as a JSON escape finds its row,
/// though the stored text does not hold the word: it rejects a daemon whose matching page tests the stored text
/// alone, or a record's lead and not its quotation.
#[tokio::test]
async fn records_of_earlier_captures_read_as_their_quotation_or_as_nothing() {
    let daemon = Daemon::start().await;
    let longest = "Seal the crates ".repeat(128);
    let records = [
        (
            "Staging uses port 5151.",
            json!({
                "source": "memory_capture", "session": "ambersloe", "message": "birchtern",
                "model": "test/dunewren", "quote": "Point staging at port 5151.",
            }).to_string(),
            "Point staging at port 5151.",
        ),
        (
            "The deploy steps:\n1. build\n2. ship",
            json!({
                "source": "memory_capture", "session": "elmgrouse", "message": "fernstoat",
                "model": "test/heathmole", "lifetime": "lasting", "speaker": "user",
            }).to_string(),
            "",
        ),
        (
            "User stated: Tag releases from the main branch.",
            json!({
                "source": "memory_capture", "session": "iriscrake", "message": "junipershrew",
                "quote": "Tag releases from the main branch.",
                "restates": "mem_kelpotter", "contests": ["mem_larchpipit"],
                "contested_by": {"memory": "mem_mosslinnet", "stated_seq": 918_273, "session": "s"},
                "changed_by": {"effect": "replaced", "memory": "mem_oaksiskin", "session": "s", "message": "m"},
                "ended_by": {"memory": "mem_pinedunlin", "session": "s"},
                "replaces_observation": {"recorded_seq": 564_738},
                "citation": "cited", "citation_evidence": ["ev_quincewhimbrel"],
            }).to_string(),
            "Tag releases from the main branch.",
        ),
        (
            "The build number is fixed.",
            json!({"source": "memory_capture", "session": "s", "quote": 777_123}).to_string(),
            "",
        ),
        (
            "A first note.",
            format!(
                r#"{{"source": "memory_capture", "session": "larkbunting", "far": 1e400, "deep": {}{}, "lead": {{"$serde_json::private::RawValue": "\"siskinlark\""}}, "quote": "Count the crates."}}"#,
                "[".repeat(200),
                "]".repeat(200)
            ),
            "Count the crates.",
        ),
        (
            "A second note.",
            r#"{"source": "memory_capture", "lead": "Caravan rules:", "quote": {"$serde_json::private::RawValue": "\"wrenthrush\""}}"#.to_owned(),
            "Caravan rules:",
        ),
        (
            "A third note.",
            json!({"source": "memory_capture", "lead": "Orchard rules:"}).to_string(),
            "Orchard rules:",
        ),
        (
            "A fourth note.",
            json!({
                "source": "memory_capture", "lead": "Shipping rules:\nKeep them.",
                "quote": "Never ship \"hotfix\" builds from C:\\temp.",
            })
            .to_string(),
            "Shipping rules:\nKeep them. [\u{2026}] Never ship \"hotfix\" builds from C:\\temp.",
        ),
        (
            "A fifth note.",
            concat!(
                "\n  ",
                r#"{"source": "memory_capture", "lead": "  Yard rules:\t", "quote": " Stack the p\u0061llets.\n"}"#
            )
            .to_owned(),
            "  Yard rules:\t [\u{2026}]  Stack the pallets.\n",
        ),
        (
            "A sixth note.",
            json!({"source": "memory_capture", "lead": "", "quote": "Lock the shed."}).to_string(),
            " [\u{2026}] Lock the shed.",
        ),
        (
            "A seventh note.",
            json!({"source": "memory_capture", "quote": longest}).to_string(),
            longest.as_str(),
        ),
        (
            "An eighth note.",
            r#"{"sou\u0072ce": "m\u0065mory_capture", "quote": "Wind the clock."}"#.to_owned(),
            "Wind the clock.",
        ),
    ];
    let planted = "ambersloe birchtern dunewren elmgrouse fernstoat heathmole iriscrake junipershrew \
                   mem_kelpotter mem_larchpipit mem_mosslinnet 918273 mem_oaksiskin mem_pinedunlin 564738 \
                   ev_quincewhimbrel 777123 larkbunting siskinlark wrenthrush";
    let planted: Vec<&str> = planted.split(' ').collect();
    let mut written = Vec::new();
    for (summary, record, _) in &records {
        written.push(put(&daemon, "assistant", "memory_capture", summary, record).await);
    }
    let (gateway, handle) = bound_on(daemon.gateway(), "ws-alpha").await;
    for ((summary, _, rationale), written) in records.iter().zip(&written) {
        let answer = answer(&gateway, &handle, written).await;
        let content = json!({"category": "DECISION", "summary": summary, "rationale": rationale});
        assert_eq!(answer["content"], content);
        let bytes = answer.to_string();
        for id in &planted {
            assert!(!bytes.contains(id), "{id:?} stands in {bytes}");
        }
    }
    assert!(
        records[7].1.contains("nKeep"),
        "the stored record escapes the line feed"
    );
    assert!(
        !records[8].1.contains("pallets"),
        "the stored record spells a letter of the word as an escape"
    );
    let finds: [(&str, &[usize]); 12] = [
        ("point", &[0]),
        ("uses", &[0]),
        ("deploy", &[1]),
        ("caravan", &[5]),
        ("orchard", &[6]),
        ("keep", &[7]),
        ("hotfix", &[7]),
        ("temp", &[7]),
        ("nkeep", &[]),
        ("pallets", &[8]),
        ("uses point deploy", &[0, 1]),
        ("staging port build deploy", &[1, 0, 7, 3]),
    ];
    for (query, places) in finds {
        let keys: Vec<&str> = places.iter().map(|&at| written[at].as_str()).collect();
        assert_eq!(found(&gateway, &handle, query).await, keys, "{query:?}");
    }
    for word in &planted {
        let held = records.iter().any(|(_, record, _)| record.contains(word));
        assert!(held, "no record holds {word:?}");
        assert_eq!(found(&gateway, &handle, word).await, [""; 0], "{word:?}");
    }
    gateway.close().await;
}
