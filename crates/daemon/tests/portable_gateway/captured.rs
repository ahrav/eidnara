//! What Find and Read serve of a memory whose stored rationale is the capture's own record: the words that were
//! said, `lapsed` beside the label where the record is of what holds no longer, and nothing else the record holds. The rows of the
//! first test, of the one on a rule that a host saved and of the two on a finished plan are written by the daemon's
//! capture, whose model the test plays over `memory.capture.next` and `memory.capture.submit`, as a harness does; the
//! others are seeded.

use std::path::Path;
use std::time::Duration;

use daemon::kernel_route_fixtures::read_request as kernel_read;
use host_runtime::ClientRoute;
use portable_gateway::{Daemon as Seam, Gateway, SeedMemory, SeedStatement};
use serde_json::{Value, json};

use super::find::find_request;
use super::label::{bound_on, read, read_request};
use super::scripted::wall_ms;
use super::support::direct_host::request_json;
use super::write_effects::{self, Pair, Writer, first_pass};
use super::write_receipts::named_route;
use super::{ALPHA_ROOT, Daemon, bind_request, decoded, find, handle_of, seeded, start};

/// The keys of a `complete` Find for `query`, in rank order.
pub(super) async fn found<D: Seam>(gateway: &Gateway<D>, handle: &str, query: &str) -> Vec<String> {
    let answer = decoded(&find(gateway, &find_request(handle, query, 32)).await);
    let complete = json!([{"source": "memory", "outcome": "complete", "freshness": "current"}]);
    assert_eq!(answer["sources"], complete, "{query:?}");
    let results = answer["results"].as_array().expect("a Find's results");
    let key = |result: &Value| result["key"].as_str().expect("a key").to_owned();
    results.iter().map(key).collect()
}

/// The answer of a Read of `key` at revision 1.
async fn answer<D: Seam>(gateway: &Gateway<D>, handle: &str, key: &str) -> Value {
    decoded(&read(gateway, &read_request(handle, key, 1)).await)
}

/// The session and the model of the capture, and what the four messages say: a list item under its line, a sentence
/// of the user's, an assistant's report, and a list item under a lead of two lines, of which the second begins with
/// a capital sigma and a digit.
const SESSION: &str = "violetquay-7";
const MODEL: &str = "glasshouse/teallantern";
const LISTED: &str = "Please fix the retry test. House rules:\n- never push straight to main";
pub(super) const STATED: &str = "Rotate the signing key every ninety days.";
pub(super) const REPORTED: &str = "The gateway listens on port 4321.";
const LEDGER: &str = "Ledger rules:\n\u{3a3}5 sums the ledger.\n- never post a ledger twice";

/// Has the daemon capture the four messages ([`offer`]), with [`extracted`] in the model's place. Only a statement reading names a lead, so the user tier turns it on.
pub(super) async fn capture(daemon: &Daemon) {
    capture_for(daemon, None).await;
}

pub(super) async fn capture_for(daemon: &Daemon, principal: Option<&str>) {
    write_user_file(
        daemon,
        &json!({
            "history_summarizer": {"model": MODEL},
            "memory": {"statement_reading": {"enabled": true}},
        }),
    );
    let messages = json!([
        {"id": "amberfinch-1", "role": "user", "text": STATED},
        {"id": "amberfinch-2", "role": "user", "text": LISTED},
        {"id": "cobaltreed-3", "role": "assistant", "text": REPORTED},
        {"id": "amberfinch-4", "role": "user", "text": LEDGER},
    ]);
    offer(daemon, principal, messages, extracted).await;
}

/// Writes `settings` as the user's file, whose directory does not stand yet.
fn write_user_file(daemon: &Daemon, settings: &Value) {
    let tier = daemon.scratch.path().join("config-home/eidnara");
    std::fs::create_dir(&tier).expect("the user tier's directory");
    std::fs::write(tier.join("eidnara.jsonc"), settings.to_string()).expect("the user tier");
}

/// Has the daemon capture `messages` at `ws-alpha`'s root for `principal`, as Pi's plugin offers them, with `model` in the model's
/// place, until its queue is empty.
async fn offer(
    daemon: &Daemon,
    principal: Option<&str>,
    messages: Value,
    model: impl Fn(&Value) -> Value,
) {
    let route = named_route(daemon, "pi", SESSION, principal).await;
    let call = |method: &str, mut body: Value| {
        body["method"] = json!(method);
        body["session_id"] = json!(SESSION);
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
            "output": model(&prompt).to_string(),
        });
        let submitted = call("memory.capture.submit", submission).await;
        assert_eq!(submitted["state"], "processed", "{submitted}");
    }
    panic!("the capture's queue did not drain");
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
                STATED => Some(statement(STATED, "lasting")),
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

/// The rule that a host saved, and an older sentence of the user's on the same port.
const PORT_RULE: &str = "Use port 5000 for the staging server, not 4321.";
const OLDER_PORT: &str = "Use port 4321 for the staging server.";

/// Hands `text` in as a message that the user typed at `typed_at_ms` in the `session` of `route`, and has it extracted
/// with an answer that replaces the memory of `replaced`, where one is named.
async fn state(
    daemon: &Daemon,
    (route, session): (ClientRoute, &str),
    text: &str,
    typed_at_ms: u64,
    replaced: Option<&str>,
) {
    let call = |method: &str, mut body: Value| {
        body["method"] = json!(method);
        body["session_id"] = json!(session);
        request_json(&daemon.client, route, body)
    };
    let message =
        json!({"id": "typed", "role": "user", "text": text, "created_at_ms": typed_at_ms});
    let taken = call("memory.capture", json!({"messages": [message]})).await;
    assert_eq!(taken["jobs"].as_array().map(Vec::len), Some(1), "{taken}");
    let work = call("memory.capture.next", json!({"model": MODEL})).await;
    let prompt = work["prompt"].as_str().unwrap_or_else(|| panic!("{work}"));
    let prompt: Value = serde_json::from_str(prompt).unwrap();
    let offered = &prompt["existing_memories"][0];
    let is_offered = |replaced| offered["content"].as_str().unwrap().contains(replaced);
    assert!(replaced.is_none_or(is_offered), "{prompt}");
    let memory = json!({
        "category": "CONSTRAINTS", "content": text, "quote": text, "speaker": "user",
        "replaces": offered["id"],
    });
    let output = decided(&prompt, json!([memory])).to_string();
    let submission = json!({"lease": work["lease"], "model": work["model"], "output": output});
    let submitted = call("memory.capture.submit", submission).await;
    assert_eq!(submitted["state"], "processed", "{submitted}");
}

/// A host saves the key of a rule that the user typed in Pi. A sentence that the user typed ahead of it in OpenCode is
/// then handed in and names the rule as replaced. A Read of the saved pair still answers the rule's content, and a Find
/// finds the rule and the sentence. It rejects a daemon that orders the two by their arrival, on which the pair is
/// gone.
#[tokio::test]
async fn a_saved_rule_is_read_behind_an_older_sentence_that_is_handed_in_last() {
    let chain = json!({"history_summarizer": {"model": MODEL}}).to_string();
    let daemon = Daemon::start_beside(Some(&chain)).await;
    let root = Path::new(ALPHA_ROOT);
    let pi = (daemon.route(root, "pi", "pi-port").await, "pi-port");
    let opencode = daemon.route(root, "opencode", "opencode-port").await;
    // The daemon reads no message typed ahead of the change of the user's file, and orders two of one second by their
    // arrival, so the rule is typed once the clock shows a later second.
    let typed_first = wall_ms();
    while wall_ms() / 1_000 == typed_first / 1_000 {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let typed_last = wall_ms();
    state(&daemon, pi, PORT_RULE, typed_last, None).await;
    let (gateway, handle) = bound_on(daemon.gateway(), "ws-alpha").await;
    let saved = found(&gateway, &handle, "5000").await;
    let [key] = saved.as_slice() else {
        panic!("one memory holds the rule: {saved:?}");
    };
    state(
        &daemon,
        (opencode, "opencode-port"),
        OLDER_PORT,
        typed_first,
        Some(PORT_RULE),
    )
    .await;
    let read = answer(&gateway, &handle, key).await;
    assert_eq!(
        (&read["outcome"], &read["content"]["rationale"]),
        (&json!("content"), &json!(PORT_RULE)),
        "{read}"
    );
    let both = found(&gateway, &handle, "4321").await;
    assert!(both.len() == 2 && both.contains(key), "{both:?}");
    let other = both.iter().find(|found| *found != key).unwrap();
    let other = answer(&gateway, &handle, other).await;
    assert_eq!(other["content"]["rationale"], OLDER_PORT, "{other}");
    gateway.close().await;
}

pub(super) const PLAN: &str = "Next, move the retry budget into the client config.";
const BUDGET: &str = "The retry budget is five attempts.";
const DONE: &str = "The retry budget is in the client config now.";

/// Has the daemon capture [`PLAN`] as work in progress, and the lasting [`BUDGET`], from the user's message `text`.
/// Returns the plan's row.
async fn stated_plan(daemon: &Daemon, text: &str) -> Value {
    write_user_file(daemon, &json!({"history_summarizer": {"model": MODEL}}));
    let stated = json!([{"id": "amberfinch-1", "role": "user", "text": text}]);
    offer(daemon, None, stated, |prompt| {
        let memories = json!([
            statement(PLAN, "current_work"),
            statement(BUDGET, "lasting")
        ]);
        decided(prompt, memories)
    })
    .await;
    row_of(daemon, PLAN).await
}

/// Has the daemon capture [`DONE`], a remark that names the plan under `replaces`.
async fn report_done(daemon: &Daemon) {
    let remark = json!([{"id": "amberfinch-2", "role": "user", "text": DONE}]);
    offer(daemon, None, remark, |prompt| {
        let offered = prompt["existing_memories"].as_array().expect("memories");
        let is_plan = |memory: &&Value| memory["content"] == format!("User stated: {PLAN}");
        let mut done = statement(DONE, "status");
        done["replaces"] = offered.iter().find(is_plan).expect("the plan is offered")["id"].clone();
        decided(prompt, json!([done]))
    })
    .await;
}

/// A statement of the user's as the model extracts it, whole, with the class `lifetime`.
fn statement(text: &str, lifetime: &str) -> Value {
    json!({
        "category": "CONSTRAINTS", "content": text, "quote": text, "lifetime": lifetime, "speaker": "user",
    })
}

/// The model's answer that takes `memories` from the one message of `prompt`.
fn decided(prompt: &Value, memories: Value) -> Value {
    let message = &prompt["messages"][0]["id"];
    json!({"version": 1, "decisions": [{"message_id": message, "memories": memories}]})
}

/// Has the daemon capture the plan and then the remark that ends it. Returns the plan's key and the revision of its
/// ended version.
pub(super) async fn ended_plan(daemon: &Daemon) -> Pair {
    let plan = stated_plan(daemon, &format!("{PLAN}\n\n{BUDGET}")).await;
    assert_eq!(plan["labeled"], false, "{plan}");
    let (key, stated_at) = pair_of(&plan);
    report_done(daemon).await;
    let (ended_id, revision) = pair_of(&row_of(daemon, PLAN).await);
    assert_ne!(ended_id, key);
    assert_eq!((stated_at, revision), (1, 2));
    (key, revision)
}

/// The object id and the revision of `row`. The id is the key of a memory that was never superseded.
fn pair_of(row: &Value) -> Pair {
    let object = &row["object"];
    let id = object["object_id"].as_str().expect("an id").to_owned();
    (id, object["source_revision"].as_u64().expect("a revision"))
}

/// A Find's results for a query that the plan, the remark and [`BUDGET`] match, in rank order: of each its pair and its
/// member `label`, `None` where it has none.
async fn labeled<D: Seam>(gateway: &Gateway<D>, handle: &str) -> Vec<(Pair, Option<Value>)> {
    let found = decoded(&find(gateway, &find_request(handle, "move retry budget", 8)).await);
    let results = found["results"].as_array().expect("results").iter();
    let pair = |it: &Value| {
        (
            it["key"].as_str().expect("a key").to_owned(),
            it["revision"].as_u64().expect("a revision"),
        )
    };
    results
        .map(|it| (pair(it), it.get("label").cloned()))
        .collect()
}

/// Reads the plan's `key` at revision 1, at which it was stated, and follows the `changed` pair, which is `current`.
async fn followed<D: Seam>(gateway: &Gateway<D>, handle: &str, current: &Pair) -> Value {
    let moved = answer(gateway, handle, &current.0).await;
    let changed =
        json!({"request_id": "r-1", "outcome": "changed", "key": current.0, "revision": current.1});
    assert_eq!(moved, changed);
    let (key, revision) = (
        moved["key"].as_str().unwrap(),
        moved["revision"].as_u64().unwrap(),
    );
    decoded(&read(gateway, &read_request(handle, key, revision)).await)
}

/// The row that explicit search serves of the user's `statement`.
pub(super) async fn row_of(daemon: &Daemon, statement: &str) -> Value {
    let stored = daemon.read(Path::new(ALPHA_ROOT), None).await;
    let summary = format!("User stated: {statement}");
    let rows = stored["rows"].as_array().expect("rows");
    let row = rows
        .iter()
        .find(|row| row["decision"]["payload"]["summary"] == summary);
    row.unwrap_or_else(|| panic!("no row of {summary:?}: {stored}"))
        .clone()
}

/// O3.1: a plan that the daemon's capture stored and that a later remark of the user ended is found and read `inferred`
/// under its first key, on versions 1 and 2, since its approval was withdrawn and nobody marked it stale, and both say
/// beside the label that it has lapsed. The remark, a capture's record as well, is `inferred` and has not lapsed. The
/// user's standing statement has no label and stands behind both, the plan of more of the query's terms and the newer
/// remark, so the place in a Find is no sign of what holds. It rejects a gateway that labels the ended plan `outdated`,
/// one that gives it as a claim nobody verified and says no more, and one that calls every row of a capture lapsed.
#[tokio::test]
async fn an_ended_plan_is_read_inferred_and_lapsed() {
    let daemon = Daemon::start().await;
    let plan = ended_plan(&daemon).await;
    let [remark, budget] = [row_of(&daemon, DONE).await, row_of(&daemon, BUDGET).await];
    let expected = [
        (plan.clone(), Some(json!("inferred"))),
        (pair_of(&remark), Some(json!("inferred"))),
        (pair_of(&budget), None),
    ];
    for version in [1, 2] {
        let mut gateway = daemon.unhurried().with_clock(start);
        let bound = gateway
            .bind(&bind_request("b-1", &[version], "ws-alpha", "p-1"))
            .await;
        assert_eq!(json!(bound)["version"], version);
        let handle = handle_of(&bound);
        assert_eq!(labeled(&gateway, &handle).await, expected);
        let request = find_request(&handle, "move retry budget", 8);
        let found = decoded(&find(&gateway, &request).await);
        let results = found["results"].as_array().expect("results").iter();
        let lapsed: Vec<_> = results.map(|it| it.get("lapsed")).collect();
        assert_eq!(lapsed, [Some(&json!(true)), None, None], "{found}");
        let read = followed(&gateway, &handle, &plan).await;
        assert_eq!(read["content"]["rationale"], PLAN, "{read}");
        assert_eq!(read["provenance"]["label"], "inferred", "{read}");
        assert_eq!(read["provenance"]["lapsed"], true, "{read}");
        for (key, revision) in [pair_of(&remark), pair_of(&budget)] {
            let read = gateway
                .read(&read_request(&handle, &key, revision), start())
                .await;
            let read = json!(read);
            assert_eq!(read["outcome"], "content", "{read}");
            assert_eq!(read["provenance"].get("lapsed"), None, "{read}");
        }
    }
}

/// The bound of the README's sentence and of the contract's item: a plan that the user wrote as an item of a list is
/// stored as work in progress with no approval, so the remark that it is finished supersedes it and ends nothing. Its
/// key leads to the remark, a claim that nobody verified, and nothing reads `outdated`. It rejects a gateway that labels
/// the memory a finished plan's key leads to `outdated` whatever its own record says.
#[tokio::test]
async fn a_finished_plan_without_an_approval_gives_its_key_to_the_remark() {
    let daemon = Daemon::start().await;
    let plan = stated_plan(&daemon, &format!("{BUDGET}\n\nLater:\n- {PLAN}")).await;
    assert_eq!(plan["labeled"], true, "{plan}");
    let record = plan["decision"]["payload"]["rationale"].as_str();
    let record: Value = serde_json::from_str(record.expect("a rationale")).expect("a record");
    assert_eq!(record["lifetime"], "current_work", "{record}");
    let (key, _) = pair_of(&plan);
    report_done(&daemon).await;
    let remark = (key, pair_of(&row_of(&daemon, DONE).await).1);
    let budget = pair_of(&row_of(&daemon, BUDGET).await);
    let (gateway, handle) = bound_on(daemon.unhurried(), "ws-alpha").await;
    let read = followed(&gateway, &handle, &remark).await;
    assert_eq!(read["content"]["rationale"], DONE, "{read}");
    assert_eq!(read["provenance"]["label"], "inferred", "{read}");
    let expected = [(remark, Some(json!("inferred"))), (budget, None)];
    assert_eq!(labeled(&gateway, &handle).await, expected);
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

/// The block's line of a statement of the user's can quote a memory that contradicts it. Where a caller wrote that memory the
/// line says so ahead of the quotation, so a caller's own "User stated:" does not stand beside her statement as hers. It
/// stands outside the quotation marks, where no text can put it, and is said of a text that opens with other words too.
/// The contest is the daemon's: the assistant's message repeats the memory and names the statement that it contradicts.
/// Rejects a block that quotes the text and says nothing of its writer, there or at a second place, and one that goes by
/// how the text begins.
#[tokio::test]
async fn a_callers_text_that_a_block_quotes_beside_her_statement_is_told_as_the_callers() {
    const RULE: &str = "Deploys go out from the main branch.";
    const REPORT: &str = "Noted: deploys go out from the release branch now.";
    for sent in [
        "User stated: Deploys go out from the release branch.",
        "We deploy from the release branch.",
    ] {
        let daemon = Daemon::start().await;
        write_user_file(&daemon, &json!({"history_summarizer": {"model": MODEL}}));
        let said = json!([{"id": "amberfinch-1", "role": "user", "text": RULE}]);
        offer(&daemon, None, said, |prompt| {
            decided(prompt, json!([statement(RULE, "lasting")]))
        })
        .await;
        let writer = Writer::bound(&daemon, "p-1", "s-1").await;
        let mut form = write_effects::put(sent);
        form["put"]["content"]["category"] = json!("CONSTRAINTS");
        let written = writer.write("put", form).await;
        let (key, _) = write_effects::pair_of(&written);
        let report = json!([{"id": "cobaltreed-2", "role": "assistant", "text": REPORT}]);
        offer(&daemon, None, report, |prompt| {
            let offered = prompt["existing_memories"].as_array().expect("memories");
            let id_of = |words: &str| {
                let holds = |memory: &&Value| memory["content"].as_str().unwrap().contains(words);
                offered
                    .iter()
                    .find(holds)
                    .unwrap_or_else(|| panic!("{words}: {prompt}"))["id"]
                    .clone()
            };
            let repeat = json!({
                "category": "CONSTRAINTS", "content": REPORT, "quote": REPORT,
                "duplicate_of": id_of("release branch"), "contests": [id_of("main branch")],
            });
            decided(prompt, json!([repeat]))
        })
        .await;
        let (_, block) = first_pass(&daemon, "the-next-session", None).await;
        let block = block.replace("\\\"", "\"");
        let quoted = format!(" by {key}: (as a caller wrote it) \"{sent}\"): User stated: {RULE}");
        assert!(block.contains(&quoted), "{block}");
        let its_words = sent.trim_start_matches("User stated: ");
        assert_eq!(block.matches(its_words).count(), 1, "{block}");
    }
}
