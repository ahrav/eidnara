//! What a refusal tells. A plugin's client hands the message of a refusal to its model, and the cases of the target read a
//! refusal by its code alone. Here one person's session stands at one project, with a window, two imported summaries, a
//! to-do list and a note, and a second person's routes and a second project's send each call that a plugin sends: under
//! her session id and under one of their own, first on the store as it stands and then with one table of the Memory
//! Store renamed at a time, which is this test's own fault in the store of its own daemon, so that the calls reach the
//! refusals that hand on a store's error. No message of a refusal holds a word of her texts, her name or, at the second
//! project, her project's path.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::{Duration, Instant};

use daemon::kernel_route_fixtures::{read_request, route_request};
use serde_json::{Value, json};

use super::harness::{MEMORY_STORE, Session, Site, import, real_build};
use super::support::egress_tap as tap;

/// The harness name and the serializer profile of a plugin's session here.
const PI: (&str, &str) = ("pi", "owned-llmrunner");

/// What the first person says, imports, lists and notes: each text holds one made-up word that nothing else holds.
const HERS: [&str; 6] = [
    "Prune the pippinwold rows by the north wall.",
    "Keep the russetmere ladders in the long shed.",
    "the medlarfen crates were counted at dusk",
    "the quincehollow press was oiled in spring",
    "mail the bramleywick ledger to the cooper",
    "Graft the costardlea scions before the frost.",
];

/// The made-up word of each of [`HERS`].
const WORDS: [&str; 6] = [
    "pippinwold",
    "russetmere",
    "medlarfen",
    "quincehollow",
    "bramleywick",
    "costardlea",
];

/// Each call that a route of `session` sends here, by a name for the table: the calls of a plugin's hooks and tools,
/// with the first project's root `first` where a call names a project, and an update and a dismissal of each note
/// of `notes`. A delete of the session is the last.
fn requests(session: &Session<'_>, first: &Path, notes: &[i64]) -> Vec<(String, Value)> {
    let named = |method: &str, mut body: Value| {
        body["method"] = json!(method);
        body["session_id"] = json!(session.id);
        (method.to_owned(), body)
    };
    let tool = |action: &str, mut arguments: Value| {
        arguments["action"] = json!(action);
        let call = json!({"name": "eidnara_note", "arguments": arguments});
        (format!("eidnara_note {action}"), call)
    };
    let surface = json!({
        "prompt_surface_config_identity": "{\"guidanceOverridePath\":\"guidance.md\"}",
        "prompt_surface_guidance_override": "Name the vineyard in each reply.",
        "prompt_surface_model_key": "anthropic/m",
        "prompt_surface_tool_descriptions": {"eidnara_note": "Keeps the vineyard notes."},
    });
    let mut capture = route_request("memory.capture", &session.id, session.project);
    capture["messages"] =
        json!([{"id": "typed-9", "role": "user", "text": "Count the vineyard rows before noon."}]);
    let first = first.to_str().expect("a UTF-8 path");
    let authority =
        json!({"context_store_uuid": "ctx-orchard", "domain": "notes", "project": first});
    let mut prepare = authority.clone();
    prepare["checksum_expected"] = json!("0".repeat(64));
    prepare["generation"] = json!(1);
    prepare["phase"] = json!("begin");
    let mut seed = authority;
    seed["rows"] = json!([]);
    let window = session.window(&[("m-9", "Please list the rows by their number.")]);
    let read = read_request(session.project, &session.id, "explicit_search", None);
    let next = route_request("memory.capture.next", &session.id, session.project);
    let mut all = vec![
        ("transform".to_owned(), window),
        named("transform.boundary", json!({})),
        named("transform.boundary", json!({"before_sequence": 2})),
        named("session.status", json!({})),
        named("session.flush", json!({})),
        named("session.wrapup", json!({"command_id": "c-w"})),
        named("session.recomp", json!({"command_id": "c-r"})),
        named(
            "todo_state.set",
            json!({"owner_message_id": "x-9", "state_json": "[]"}),
        ),
        named(
            "agent_drops.append",
            json!({"command_id": "c-d", "drop": "1"}),
        ),
        named(
            "state_sync",
            import(&["the second's own summary of its rows"]),
        ),
        named("guidance.get", surface.clone()),
        named("manifest.get", surface),
        ("memory.capture".to_owned(), capture),
        ("memory.capture.next".to_owned(), next),
        ("kernel.read".to_owned(), read),
        (
            "status".to_owned(),
            json!({"kind": "status", "session_id": session.id}),
        ),
        named("authority.prepare", prepare),
        named("authority.seed", seed),
        tool("read", json!({})),
        tool(
            "write",
            json!({"content": "Tie the vines before the wind."}),
        ),
    ];
    for note in notes {
        let changed = json!({"note_id": note, "content": "Changed by the second."});
        all.push(tool("update", changed));
        all.push(tool("dismiss", json!({"note_id": note})));
    }
    all.push(named("session.delete", json!({})));
    all
}

/// How often one refusal was answered, on which states of the store and to which calls.
type Tally<'a> = (usize, Vec<&'a str>, Vec<&'a str>);

/// One call's end: the route that sent it, the call, the state of the store, and the refusal's code and message, or
/// `None` where the call was answered.
struct End {
    damage: String,
    route: &'static str,
    call: String,
    refusal: Option<(String, String)>,
}

/// Sends each call of [`requests`] on each of `routes` and keeps its end under the state `state` of the store.
async fn sends(
    routes: &[(&'static str, Session<'_>)],
    first: &Path,
    state: &str,
    ends: &mut Vec<End>,
) {
    for (route, session) in routes {
        for (call, body) in requests(session, first, &[1, 2, 3]) {
            // A tool's error is an answer, whose text the plugin hands to the model as it does a refusal's message.
            let refusal = match session.answered(body).await {
                Ok(answer) if answer["isError"] == true => {
                    let text = answer["content"][0]["text"].as_str().unwrap_or_default();
                    Some(("a tool's error".to_owned(), text.to_owned()))
                }
                Ok(_) => None,
                Err(error) => {
                    let message = error.raw_message_for_test().unwrap_or(error.message());
                    Some((error.code().to_owned(), message.to_owned()))
                }
            };
            ends.push(End {
                damage: state.to_owned(),
                route,
                call,
                refusal,
            });
        }
    }
}

#[tokio::test]
async fn a_refusal_tells_of_no_other_persons_text_name_or_path() {
    let site = Site::start().await;
    if !real_build() {
        site.name_a_model();
    }
    let first = site.project("orchard-app");
    let second = site.project("vineyard-app");
    let first_path = first.to_str().expect("a UTF-8 path").to_owned();

    // The first person's session: two imported summaries, a window, a to-do list and a note.
    let alice = Session::open(&site, &first, PI, "orchard-1", Some("alice")).await;
    let imported = alice.call("state_sync", import(&[HERS[2], HERS[3]])).await;
    assert_eq!(imported.expect("an answer")["ok"], true);
    let said = [
        ("m-1", HERS[0]),
        ("m-2", HERS[1]),
        ("m-3", "The third row is the longest."),
        ("m-4", "Bring the long shears."),
        ("m-5", "What is next?"),
    ];
    alice.say(&said).await;
    let list = json!([{"content": HERS[4], "status": "pending", "priority": "high"}]).to_string();
    let listed = json!({"state_json": list, "owner_message_id": "x-1"});
    let listed = alice.call("todo_state.set", listed).await;
    listed.expect("her to-do list is set");
    let write =
        json!({"name": "eidnara_note", "arguments": {"action": "write", "content": HERS[5]}});
    let noted = alice.send(write).await.expect("her note is written");
    assert_eq!(noted["isError"], false, "{noted}");

    let routes = [
        (
            "bob at her project under her session id",
            Session::open(&site, &first, PI, "orchard-1", Some("bob")).await,
        ),
        (
            "bob at her project under a session id of his own",
            Session::open(&site, &first, PI, "orchard-2", Some("bob")).await,
        ),
        (
            "bob at a second project under her session id",
            Session::open(&site, &second, PI, "orchard-1", Some("bob")).await,
        ),
        (
            "a route that names nobody at a second project under her session id",
            Session::open(&site, &second, PI, "orchard-1", None).await,
        ),
    ];

    let path = site.store_file(MEMORY_STORE);
    let damaging = rusqlite::Connection::open(&path).expect("the Memory Store opens");
    damaging
        .busy_timeout(Duration::from_secs(10))
        .expect("a wait for the store's lock");
    let tables: Vec<String> = {
        let sql = "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name";
        let mut statement = damaging.prepare(sql).expect("the store's tables");
        let names = statement
            .query_map([], |row| row.get(0))
            .expect("the store's tables");
        names
            .collect::<rusqlite::Result<_>>()
            .expect("a table's name")
    };
    let only = std::env::var("PORTABLE_ISOLATION_DAMAGE").ok();
    if std::env::var_os("PORTABLE_ISOLATION_SCHEMA").is_some() {
        let mut statement = damaging
            .prepare("SELECT sql FROM sqlite_master WHERE type = 'table' ORDER BY name")
            .expect("the store's schema");
        let tables = statement.query_map([], |row| row.get::<_, String>(0));
        for sql in tables.expect("the store's schema").flatten() {
            println!(
                "refusal-schema {}",
                sql.split_whitespace().collect::<Vec<_>>().join(" ")
            );
        }
    }
    let damages = tables.iter().filter(|table| match &only {
        Some(only) => only.split(',').any(|named| named == table.as_str()),
        None => true,
    });
    let damages: Vec<Option<&String>> = std::iter::once(None).chain(damages.map(Some)).collect();

    let mut ends: Vec<End> = Vec::new();
    let mut undamaged = Vec::new();
    let mut died = None;
    let mut states_run = 0;
    for damage in damages {
        let started = Instant::now();
        let state = damage.map_or("as it stands".to_owned(), |table| {
            format!("without `{table}`")
        });
        if let Some(table) = damage {
            let renamed = format!("ALTER TABLE \"{table}\" RENAME TO \"{table}_h508\"");
            if let Err(error) = damaging.execute_batch(&renamed) {
                undamaged.push(format!("{table}: {error}"));
                continue;
            }
        }
        sends(&routes, &first, &state, &mut ends).await;
        if let Some(table) = damage {
            let restored = format!("ALTER TABLE \"{table}_h508\" RENAME TO \"{table}\"");
            damaging
                .execute_batch(&restored)
                .expect("the table gets its name back");
        }
        println!("refusal-run {state}: {} ms", started.elapsed().as_millis());
        states_run += 1;
        if site.client.host_status().await.is_err() {
            died = Some(state);
            break;
        }
    }

    // One value of her rows at a time does not decode: a JSON string that holds her text, where the store reads
    // another form. A decode's error can quote the value that it met.
    let undecodable = json!(HERS[0]).to_string();
    let values = [
        ("cache_state", "meta"),
        ("cache_state", "core_state"),
        ("history_segments", "claims"),
        ("pass_trace", "scheduler_history"),
    ];
    for (table, column) in values {
        if died.is_some() || only.as_deref().is_some_and(|only| only != "rows") {
            break;
        }
        let state = format!("with her `{table}.{column}` undecodable");
        let kept: Vec<(i64, rusqlite::types::Value)> = {
            let sql = format!("SELECT rowid, {column} FROM {table} WHERE session_id = 'orchard-1'");
            let mut statement = damaging.prepare(&sql).expect("her rows");
            let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)));
            rows.expect("her rows")
                .collect::<rusqlite::Result<_>>()
                .expect("a row of hers")
        };
        let damaged = format!("UPDATE {table} SET {column} = ?1 WHERE session_id = 'orchard-1'");
        let changed = damaging
            .execute(&damaged, [&undecodable])
            .expect("her rows change");
        sends(&routes, &first, &state, &mut ends).await;
        // The control: her own route meets the value.
        let own = [
            (
                "session.status",
                alice.call("session.status", json!({})).await,
            ),
            (
                "transform.boundary",
                alice.call("transform.boundary", json!({})).await,
            ),
            ("transform", alice.answered(alice.window(&said)).await),
        ];
        for (call, answer) in own {
            let refusal = answer.err().map(|error| {
                let message = error.raw_message_for_test().unwrap_or(error.message());
                (error.code().to_owned(), message.to_owned())
            });
            ends.push(End {
                damage: state.clone(),
                route: "alice herself, the control",
                call: call.to_owned(),
                refusal,
            });
        }
        for (rowid, value) in kept {
            let restored = format!("UPDATE {table} SET {column} = ?1 WHERE rowid = ?2");
            let restored = damaging.execute(&restored, (value, rowid));
            assert_eq!(restored.expect("her row gets its value back"), 1);
        }
        println!("refusal-run {state}: {changed} rows");
        states_run += 1;
        if site.client.host_status().await.is_err() {
            died = Some(state);
        }
    }

    // Each distinct refusal, with how often it was answered, on how many states of the store and to which calls.
    let mut distinct: BTreeMap<(&str, &str), Tally<'_>> = BTreeMap::new();
    let mut tells = Vec::new();
    let mut controls = Vec::new();
    for end in &ends {
        let hers = end.route.starts_with("alice");
        let Some((code, message)) = &end.refusal else {
            continue;
        };
        let (count, states, calls) = distinct.entry((code, message)).or_default();
        *count += 1;
        if hers {
            controls.push(format!("{}: {}: {code}: {message}", end.damage, end.call));
        }
        if !states.contains(&&*end.damage) {
            states.push(&end.damage);
        }
        if !calls.contains(&&*end.call) {
            calls.push(&end.call);
        }
        let elsewhere = end.route.contains("second project");
        let told = !hers
            && (WORDS.iter().any(|word| message.contains(word))
                || message.contains("alice")
                || (elsewhere && message.contains(&first_path)));
        if told {
            tells.push(format!(
                "{}: {}: {}: {code}: {message}",
                end.damage, end.route, end.call
            ));
        }
    }
    let refused = ends.iter().filter(|end| end.refusal.is_some()).count();
    let kind = if real_build() { "build" } else { "fixture" };
    println!(
        "\n### The refusals of {} calls on {} states of the Memory Store ({kind}): {refused} refusals, {} distinct\n",
        ends.len(),
        states_run,
        distinct.len()
    );
    for ((code, message), (count, states, calls)) in &distinct {
        let message = message.replace(&first_path, "<her project>");
        println!(
            "REFUSAL\t{count}\t{}\t{}\t{code}\t{message}\t{}",
            states.len(),
            calls.len(),
            calls.join(", ")
        );
    }
    println!("refusal-tables {tables:?}");
    println!("refusal-undamaged {undamaged:#?}");
    println!("refusal-controls {controls:#?}");
    println!("refusal-daemon-ended {died:?}");
    let crossings = tap::crossings();
    println!("crossings-of-the-tap {crossings:#?}");
    tap::flush(&format!("refused-{kind}.tap.jsonl"));
    tap::list(&format!("refused-{kind}.crossings.txt"), &crossings);
    assert_eq!(tells, Vec::<String>::new());
    let in_a_refusal: Vec<&String> = (crossings.iter())
        .filter(|class| class.contains(":error."))
        .collect();
    assert_eq!(in_a_refusal, Vec::<&String>::new());
    assert_eq!(died, None, "the daemon ended under the test's own damage");
}
