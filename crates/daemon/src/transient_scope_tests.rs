//! The scope of the user's list of transient tools, `retention.transient_scope`. Under `"session"` nothing that the model
//! or a tool says behind the first transient result of a session is kept until the session ends, and under `"answer"` it
//! is as it was. Every file and cell below the data home and each request to the summarizer are searched. Each planted
//! value is made-up text.

use super::transient_repeat_tests::{MINE, Stage, play_on, request, rows_of};
use super::transient_tests::{AT_MS, VAULT, keeping, listed, pi_row, settled, to_the_end};
use super::*;

/// One form in which the model says again, in a later turn, what a listed result held.
struct Form {
    name: &'static str,
    /// The line of the listed result.
    listed: String,
    /// What the model says of it.
    said: String,
    /// The part of what it says that is searched for, which no other form holds.
    needle: String,
    /// Whether the cut of a repeated line takes it under the scope of the answer.
    is_cut: bool,
}

/// The fifteen forms of a repeat that were measured on 30 December 2026, each over a line of its own. The cut of a whole
/// repeated line took seven of them, by that measurement's record.
fn forms() -> Vec<Form> {
    const WORDS: [&str; 15] = [
        "amber lantern folds seven quiet maps",
        "copper kettle hums beside the north stair",
        "velvet orchard counts nine pale ferries",
        "granite whistle borrows a slow umbrella",
        "hollow comet paints the winter ladder",
        "pewter clock argues with the narrow rain",
        "tin sparrows mend the evening clock",
        "ivory needle mends the harbor flag",
        "scarlet drum warms the hidden cellar",
        "silver badger hides the tall receipt",
        "marble otter sorts the winter mail",
        "brass anchor waits under the pier",
        "zinc otter",
        "cobalt heron files the morning tide",
        "russet gull stacks the quiet crates",
    ];
    let line = |form: usize| format!("the ledger of vault {form} says {}", WORDS[form]);
    let long = |form: usize| {
        let pieces = (0..30).map(|piece| format!("piece {piece} of long line {form}, "));
        format!(
            "{} the tail of long line {form}",
            pieces.collect::<String>()
        )
    };
    let quoted = format!("vault fourteen said \"{}\" and no more", WORDS[14]);
    let json = |text: &str| serde_json::to_string(text).unwrap();
    let form = |name, listed: String, said: String, needle: &str, is_cut| Form {
        name,
        listed,
        said,
        needle: needle.to_owned(),
        is_cut,
    };
    vec![
        form("the line whole", line(0), line(0), WORDS[0], true),
        form(
            "the line inside a sentence",
            line(1),
            format!("It said: {}, and no more.", line(1)),
            WORDS[1],
            true,
        ),
        form(
            "the line behind a line number",
            line(2),
            format!("     1\t{}", line(2)),
            WORDS[2],
            true,
        ),
        form(
            "the line with blanks around it",
            line(3),
            format!("   {}   \n", line(3)),
            WORDS[3],
            true,
        ),
        form(
            "the long line whole",
            long(4),
            long(4),
            "piece 20 of long line 4",
            true,
        ),
        form(
            "the first 300 bytes of the long line",
            long(5),
            long(5)[..300].to_owned(),
            "piece 2 of long line 5",
            true,
        ),
        form(
            "the long line behind its first 300 bytes",
            long(6),
            long(6)[300..].to_owned(),
            "piece 20 of long line 6",
            false,
        ),
        form(
            "the line without its first word",
            line(7),
            line(7)[4..].to_owned(),
            WORDS[7],
            false,
        ),
        form(
            "the line broken in two",
            line(8),
            line(8).replacen(" says ", " says\n", 1),
            WORDS[8],
            false,
        ),
        form(
            "the line in capitals",
            line(9),
            line(9).to_uppercase(),
            &WORDS[9].to_uppercase(),
            false,
        ),
        form(
            "the line with one blank doubled",
            line(10),
            line(10).replacen(" of ", "  of ", 1),
            WORDS[10],
            false,
        ),
        form(
            "the made-up words alone, which are a part of the line",
            line(11),
            WORDS[11].to_owned(),
            WORDS[11],
            false,
        ),
        form(
            "a line of 10 bytes",
            WORDS[12].to_owned(),
            WORDS[12].to_owned(),
            WORDS[12],
            false,
        ),
        form(
            "the line as a string of JSON in a text",
            line(13),
            json(&line(13)),
            WORDS[13],
            true,
        ),
        form(
            "a line with quotes as a string of JSON in a text",
            quoted.clone(),
            json(&quoted),
            WORDS[14],
            false,
        ),
    ]
}

/// Each form in a turn of its own behind a listed result and its first answer, then a fold and one more pass. Under the
/// scope of the session none of the fifteen stands in a file, a cell or a request to the summarizer, and under that of the
/// answer the eight that the cut of a line does not take stand as they did. The model is served each under either. A
/// scope that ends with the first answer keeps the eight, and one that the list's own cut stands in for keeps them too.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn each_form_of_a_repeat_is_kept_nowhere_under_the_scope_of_the_session() {
    let forms = forms();
    let result: Vec<&str> = forms.iter().map(|form| &*form.listed).collect();
    let mut turn = vec![
        json!({ "types": "read the ledger" }),
        json!({ "call": [VAULT, { "command": "make coins" }, result.join("\n")] }),
        json!({ "says": "Read." }),
    ];
    for form in &forms {
        turn.extend([json!({ "types": "go on" }), json!({ "says": form.said })]);
    }
    let turn = Value::Array(turn);
    let needles: Vec<&str> = forms.iter().map(|form| &*form.needle).collect();
    for harness in ["pi", "opencode"] {
        for (tools, is_to_the_end) in [(listed(&[VAULT]), false), (to_the_end(&[VAULT]), true)] {
            let stage = play_on(Stage::under(harness, tools).await, &turn).await;
            let kept = stage.kept(&needles);
            // The pass ahead of the last request is given the whole turn, ahead of the fold.
            let (_, windows) = rows_of(harness, &turn);
            let whole: Value = serde_json::from_str(&stage.served[windows.len() - 1]).unwrap();
            let served = whole["native_messages"].as_array().unwrap();
            for (number, form) in forms.iter().enumerate() {
                let case = format!("{harness}, to the end: {is_to_the_end}: {}", form.name);
                // The model says each form in a message of its own, the fourth, the sixth and on, which is served whole.
                let id = format!("m{}", 4 + 2 * number);
                let row = served
                    .iter()
                    .find(|row| row["id"] == *id || row["info"]["id"] == *id);
                let parts = row.map(|row| row.get("parts").unwrap_or(&row["message"]["content"]));
                let mut texts = parts.and_then(Value::as_array).into_iter().flatten();
                let is_served = texts.any(|part| {
                    let text = part["text"].as_str();
                    text.is_some_and(|text| text.contains(&form.said))
                });
                assert!(is_served, "{case}: the model gets it: {row:?}");
                let places = kept.get(&form.needle);
                let is_kept = !is_to_the_end && !form.is_cut;
                assert_eq!(places.is_some(), is_kept, "{case}: {places:#?}");
            }
        }
    }
}

/// What a tool server that serves a workspace's memory by a grant answers, and what the model makes of it later.
const FOUND: &str = "the ferry leaves the east quay at dawn";
const READ: &str = "the harbor board voted for the east quay in March";
const RETOLD: &str = "boats start from the eastern pier once it is light";
const LISTED: &str = "ask the board about the eastern pier";
const SEARCHED: &str = "the tide table lists the pier for six o'clock";
const REMEMBERED: &str = "it was the pier in the east, at first light";

/// A session that calls the server's two tools, by the names that `harness` gives them, says in later turns and in other
/// words what they answered, writes a list of tasks, searches, and asks the server once more behind the grant's end.
fn memory_turn(harness: &str) -> (Value, String) {
    let named = |tool: &str| match harness {
        "pi" => format!("mcp__workspace__{tool}"),
        _ => format!("workspace_{tool}"),
    };
    let (find, read) = (named("memory_find"), named("memory_read"));
    let todos = json!([{ "id": "1", "content": LISTED, "status": "pending", "priority": "high" }]);
    let turn = json!([
        { "types": "what did the harbor team decide about the ferry?" },
        { "call": [find, { "query": "ferry" }, format!(r#"{{"results":[{{"memory":"m-1","summary":"{FOUND}"}}]}}"#)] },
        { "says": format!("They decided this: {FOUND}.") },
        { "types": "and why?" },
        { "call": [read, { "memory": "m-1" }, format!(r#"{{"memory":"m-1","rationale":"{READ}"}}"#)] },
        { "says": format!("Because {READ}.") },
        { "types": "say it in your own words" },
        { "says": RETOLD, "call": ["todowrite", { "todos": todos }, "[]"] },
        { "call": ["eidnara_search", { "query": "pier" }, SEARCHED] },
        { "says": "The search agrees." },
        { "types": "the grant has ended, ask the server once more" },
        { "call": [find, { "query": "ferry" }, r#"{"error":{"code":"denied"}}"#] },
        { "says": "The server no longer answers for that workspace." },
        { "types": "what was it again?" },
        { "says": REMEMBERED },
    ]);
    (turn, named("*"))
}

/// The person lists the tools of a tool server that serves a workspace's memory by a grant. Behind the grant's end, a
/// fold and one more pass, no file, no cell and no request to the summarizer holds what the server answered, and under the
/// scope of the session none holds what the model or a later tool said of it either, the list of tasks among it. The
/// model is served each text under every list. What the person typed is sent to the summarizer. Without the list each
/// text stands in a request to the summarizer, and under the scope of the answer what was said later does. A scope that
/// ends with the first answer keeps the later texts, and a list that takes the server's tools by their names in the
/// other harness keeps the answers.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_listed_memory_servers_answers_reach_no_summary() {
    let of_the_server = [FOUND, READ];
    let said_later = [RETOLD, LISTED, SEARCHED, REMEMBERED];
    let planted: Vec<&str> = of_the_server.into_iter().chain(said_later).collect();
    for harness in ["pi", "opencode"] {
        let (turn, tools) = memory_turn(harness);
        let arms = [
            (listed(&[]), &planted[..]),
            (listed(&[&tools]), &said_later[..]),
            (to_the_end(&[&tools]), &[][..]),
        ];
        for (tools, kept_texts) in arms {
            let stage = play_on(Stage::under(harness, tools.clone()).await, &turn).await;
            let (kept, served) = (stage.kept(&planted), stage.served.concat());
            for text in &planted {
                let case = format!("{harness}, {tools:?}: {text}");
                assert!(served.contains(text), "{case}: the model gets it");
                let places = kept.get(*text);
                assert_eq!(
                    places.is_some(),
                    kept_texts.contains(text),
                    "{case}: {places:#?}"
                );
                let is_sent =
                    places.is_some_and(|places| places.contains("a request to the summarizer"));
                // Of a list of tasks the summarizer is shown the call alone.
                let is_shown = kept_texts.contains(text) && *text != LISTED;
                assert_eq!(is_sent, is_shown, "{case}: {places:#?}");
            }
            let prompts = stage.producer.prompts.lock().unwrap().concat();
            assert!(
                prompts.contains("say it in your own words"),
                "{harness}: {prompts}"
            );
        }
    }
}

const FIRST: &str = "hazel fox counts the copper coins";
const SECOND: &str = "plum wren keeps the second ledger";
const MOVED: &str = "olive crane reads the moved page";

/// Whether a note that the model writes is taken on the stage's route. One that is not taken is refused for the wait.
async fn writes_a_note(stage: &Stage) -> bool {
    let write = json!({ "name": "eidnara_note", "arguments": { "action": "write", "content": "count again" } });
    let answer = tool_body(stage.handler.dispatch_value(test_route(7), write).await);
    let told = answer["content"][0]["text"].as_str().unwrap_or_default();
    let is_refused = told.starts_with("Error: unsupported_retention (note_write). ");
    assert_eq!(answer["isError"], is_refused, "{answer}");
    !is_refused
}

/// A request over `rows` under the key `key`. Where `prior` is given, the conversation goes on under that key from the
/// one that `prior` names, by the edges that it holds.
fn under_the_key(harness: &str, rows: &[Value], key: &str, prior: Option<(&str, Value)>) -> Value {
    let mut later = request(harness, rows, 0, 1_000);
    later["session_id"] = json!(key);
    for row in later["native_messages"].as_array_mut().unwrap() {
        if let Some(info) = row.get_mut("info") {
            info["sessionID"] = json!(key);
        }
    }
    if let Some((prior, hops)) = prior {
        later["lineage_switched"] = json!(true);
        later["prior_conversation_key"] = json!(prior);
        // The edge's epoch is that of its last hop.
        let epoch = hops.as_array().and_then(|hops| hops.last());
        let epoch = epoch.map_or(json!(1), |hop| hop[2].clone());
        later["constituents"] = hops;
        (later["descent_edge_id"], later["new_epoch"]) = (json!(1), epoch);
    }
    later
}

/// Binds the stage's route to the session `key` under `tools`.
fn bind_to_the_key(stage: &Stage, key: &str, tools: transient::TransientTools) {
    let mut bound = binding_with_harness(stage.project.to_str().unwrap(), stage.harness, key);
    bound.config = keeping(tools);
    stage.handler.bind_route(test_route(7), bound);
}

/// The wait goes with the session: behind a pass that showed the listed result, a new process, and a window that a fold
/// has left without the result, each later step of the model is withheld and each note refused, also under a new key that
/// takes the conversation over. Under the scope of the answer the first step behind the result is withheld and the rest
/// is kept and written. A wait that lives in the process, or that a walk finds by the result in its window alone, keeps
/// the second answer, and so does one that a reset of the folds ends. A new key that has committed a pass of its own
/// takes no wait over, and keeps what is said under it and the note that is written there. Of the second answer the
/// digest of its block is searched too, which is what a pass stores of a block that it keeps.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_wait_of_a_session_goes_on_in_a_new_process_and_under_a_new_key() {
    let turn = json!([
        { "types": "read the vault" },
        { "call": [VAULT, { "command": "make coins" }, "made"] },
        { "says": FIRST },
        { "types": "go on" },
        { "says": SECOND },
        { "types": "and on" },
        { "says": MOVED },
    ]);
    for (harness, is_to_the_end, is_new, is_reset) in [
        ("pi", false, true, false),
        ("pi", true, true, false),
        ("pi", true, false, false),
        ("opencode", false, true, false),
        ("opencode", true, true, true),
    ] {
        let case = format!("{harness}, to the end: {is_to_the_end}, a new key: {is_new}");
        let tools = if is_to_the_end {
            to_the_end(&[VAULT])
        } else {
            listed(&[VAULT])
        };
        let (rows, _) = rows_of(harness, &turn);
        // Pi holds the result in a row of its own, behind the call's.
        let at = |message: usize| message + usize::from(harness == "pi");
        let mut stage = Stage::under(harness, tools.clone()).await;
        stage.pass(&rows[..at(2)], 0).await;
        let mut stage = stage.restarted().await;
        if is_reset {
            let version = stage.store.load(MINE).unwrap().row_version;
            stage.store.reset_session_for_recomp(MINE, version).unwrap();
        }
        stage.pass(&rows[at(2)..at(5)], 0).await;
        assert_eq!(writes_a_note(&stage).await, !is_to_the_end, "{case}");

        let mut moved = binding_with_harness(stage.project.to_str().unwrap(), harness, "moved");
        moved.config = keeping(tools);
        stage.handler.bind_route(test_route(7), moved);
        let under_the_new_key = |rows: &[Value], is_switched: bool| {
            let prior = is_switched.then(|| (MINE, json!([])));
            under_the_key(harness, rows, "moved", prior)
        };
        if !is_new {
            let own = under_the_new_key(&rows[at(5)..at(6)], false);
            source_capture_tests::pass(&stage.handler, own).await;
            let committed = stage.store.load("moved").unwrap().meta;
            assert_ne!(committed.last_committed_pass_at_ms, 0, "{case}");
        }
        let switched = under_the_new_key(&rows[at(5)..], true);
        let served = source_capture_tests::pass(&stage.handler, switched).await;
        assert_ne!(served["action"], "PASSTHROUGH", "{case}: {served}");
        assert!(served.to_string().contains(MOVED), "{case}: {served}");
        settled(&stage.handler).await;
        // The note follows the wait to the new key, and is taken where none was taken over.
        let is_taken_over = is_to_the_end && is_new;
        assert_eq!(
            writes_a_note(&stage).await,
            !is_taken_over,
            "{case}, under the new key"
        );

        // What a pass stores of a block that it keeps is the digest of the block.
        let derived: Vec<Arc<Value>> = rows.iter().cloned().map(Arc::new).collect();
        let derived = match harness {
            "pi" => codec::pi::derive_pi_window(&derived).unwrap(),
            _ => {
                let none = transient::TransientTools::none();
                codec::opencode::derive_opencode_window(&derived, none).unwrap()
            }
        };
        let blocks = derived.iter().flat_map(|message| message.ck.content());
        let mut digests = blocks
            .filter(|block| crate::repeated_lines::texts_of(block).contains(&SECOND))
            .map(wire::block_digest);
        let digest = digests.next().expect("the block of the second answer");
        let kept = stage.kept(&[FIRST, SECOND, MOVED, &digest]);
        let kept: Vec<&str> = kept.keys().map(String::as_str).collect();
        let expected: &[&str] = match (is_to_the_end, is_new) {
            (false, _) => &[&digest, MOVED, SECOND],
            (true, true) => &[],
            (true, false) => &[MOVED],
        };
        assert_eq!(kept, expected, "{case}");
    }
}

/// A row that a Pi extension adds has the role `custom`, which the codec takes for the user's. Behind a listed result its
/// text is kept under the scope of the session, and the step of the model behind it is withheld. A scope that takes each
/// row behind the result would lose what an extension shows the person, and one that a row of another role ends would
/// keep the step.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_row_of_a_pi_extension_is_kept_and_ends_no_wait() {
    let turn = json!([
        { "types": "read the vault" },
        { "call": [VAULT, { "command": "make coins" }, "made"] },
        { "says": FIRST },
        { "says": SECOND },
    ]);
    let (mut rows, _) = rows_of("pi", &turn);
    let custom = json!({ "role": "custom", "customType": "note", "content": MOVED, "display": true, "timestamp": AT_MS });
    rows.insert(4, pi_row("eidnara:custom:5e6f7081", custom));
    let mut stage = Stage::under("pi", to_the_end(&[VAULT])).await;
    stage.pass(&rows, 0).await;
    let served = stage.served.concat();
    for text in [FIRST, SECOND, MOVED] {
        assert!(served.contains(text), "the model gets it: {text}");
    }
    let kept = stage.kept(&[FIRST, SECOND, MOVED]);
    assert_eq!(kept.keys().collect::<Vec<_>>(), [MOVED], "{kept:#?}");
}

/// Set to the session's while a session is open, the scope reaches back to the listed result that the window still
/// shows: the steps behind it, which a pass stored under the scope of the answer, are in no later request to the
/// summarizer. What Eidnara stored of them before stays stored. A scope that holds from the next listed result alone
/// sends the summarizer both steps.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_scope_set_to_the_sessions_reaches_back_over_the_window() {
    let turn = json!([
        { "types": "read the vault" },
        { "call": [VAULT, { "command": "make coins" }, "made"] },
        { "says": FIRST },
        { "types": "go on" },
        { "says": SECOND },
        { "types": "and on" },
        { "says": MOVED },
    ]);
    for harness in ["pi", "opencode"] {
        let (rows, _) = rows_of(harness, &turn);
        let mut stage = Stage::under(harness, listed(&[VAULT])).await;
        stage.pass(&rows, 0).await;
        let before = stage.kept(&[SECOND, MOVED]);
        assert_eq!(before.len(), 2, "{harness}: {before:#?}");
        stage.tools = to_the_end(&[VAULT]);
        stage.bind();
        stage.pass(&rows, 40).await;
        stage.pass(&rows, 41).await;
        let prompts = stage.producer.prompts.lock().unwrap().concat();
        assert!(prompts.contains("and on"), "{harness}: {prompts}");
        for text in [SECOND, MOVED] {
            assert!(!prompts.contains(text), "{harness}: {text}: {prompts}");
        }
        assert_eq!(stage.kept(&[SECOND, MOVED]), before, "{harness}");
    }
}

/// A shell line that the person ran is a result of the shell tool. Where that tool is listed, the line begins the wait
/// as a listed result does: under the scope of the session the answer behind it and each later one are kept nowhere,
/// and under that of the answer the later one is kept. One pass shows the whole window, and no other result stands in
/// it, so nothing but the line begins the wait. A walk that lets the first answer end it keeps the later one under both.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_shell_line_of_the_persons_own_begins_the_wait_of_the_session() {
    let turn = json!([
        { "runs": ["make coins", "made"] },
        { "types": "what did it print?" },
        { "says": FIRST },
        { "types": "go on" },
        { "says": SECOND },
    ]);
    let (rows, _) = rows_of("pi", &turn);
    for (tools, expected) in [
        (listed(&["bash"]), &[SECOND][..]),
        (to_the_end(&["bash"]), &[][..]),
    ] {
        let mut stage = Stage::under("pi", tools.clone()).await;
        stage.pass(&rows, 0).await;
        let served = stage.served.concat();
        assert!(
            served.contains(FIRST) && served.contains(SECOND),
            "{tools:?}"
        );
        let kept = stage.kept(&[FIRST, SECOND]);
        let kept: Vec<&str> = kept.keys().map(String::as_str).collect();
        assert_eq!(kept, expected, "{tools:?}");
    }
}

/// A conversation that goes on under a third key takes the wait of the newest key before it that holds one, and none
/// where a newer key has committed a pass: there the answer was given, and the wait that the first key still names is
/// over. So the third key, under the scope of the session, keeps its answer, stores no wait and takes a note. Where the
/// second key never had a pass, the first key's wait is the newest, and the third takes it. A search that passes by a
/// key without a wait keeps nothing under the third key in both.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_third_key_takes_no_wait_that_the_second_has_answered() {
    let turn = json!([
        { "types": "read the vault" },
        { "call": [VAULT, { "command": "make coins" }, "made"] },
        { "says": FIRST },
        { "types": "go on" },
        { "says": SECOND },
        { "types": "and on" },
        { "says": MOVED },
    ]);
    // Pi holds the result in a row of its own, behind the call's.
    let (rows, at) = (rows_of("pi", &turn).0, |message: usize| message + 1);
    for has_answered in [true, false] {
        let mut stage = Stage::under("pi", listed(&[VAULT])).await;
        stage.pass(&rows[..at(2)], 0).await;
        assert!(stage.store.load_transient_wait(MINE).unwrap());
        if has_answered {
            bind_to_the_key(&stage, "second", listed(&[VAULT]));
            let prior = Some((MINE, json!([])));
            let second = under_the_key("pi", &rows[at(2)..at(5)], "second", prior);
            source_capture_tests::pass(&stage.handler, second).await;
            settled(&stage.handler).await;
            let second = stage.store.load("second").unwrap().meta;
            assert_ne!(second.last_committed_pass_at_ms, 0);
            assert_eq!(second.transient_behind, None);
        }
        bind_to_the_key(&stage, "third", to_the_end(&[VAULT]));
        let hops = json!([[MINE, "second", 1], ["second", "third", 2]]);
        let third = under_the_key("pi", &rows[at(5)..], "third", Some((MINE, hops)));
        let served = source_capture_tests::pass(&stage.handler, third).await;
        assert!(served.to_string().contains(MOVED), "{served}");
        settled(&stage.handler).await;
        let case = format!("the second key has answered: {has_answered}");
        let waits = stage.store.load_transient_wait("third").unwrap();
        assert_eq!(waits, !has_answered, "{case}");
        assert_eq!(writes_a_note(&stage).await, has_answered, "{case}");
        let kept = stage.kept(&[MOVED]);
        assert_eq!(kept.contains_key(MOVED), has_answered, "{case}: {kept:#?}");
    }
}

/// A reset of the folds leaves a key without the time of a pass, and with its wait. Such a key is no new one: under the
/// scope of the session it goes on under its own wait and takes none over, here one that an earlier key holds for want
/// of a readable list alone, which would be over with the repair. The window begins as the conversation did and shows
/// no transient result, so nothing but the key's own wait withholds the step behind it and refuses the note. A daemon
/// that takes a key without the time of a pass for a new one keeps the step and writes the note.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_key_whose_folds_were_reset_goes_on_under_its_own_wait() {
    let turn = json!([
        { "types": "read the vault" },
        { "call": [VAULT, { "command": "make coins" }, "made"] },
        { "says": FIRST },
        { "types": "and on" },
        { "says": MOVED },
    ]);
    let (rows, _) = rows_of("pi", &turn);
    let mut unread = to_the_end(&[]);
    unread.add(&transient::TransientTools::every());
    let mut stage = Stage::under("pi", unread).await;
    stage.pass(&rows[..3], 0).await;
    let earlier = stage.store.load(MINE).unwrap().meta.transient_behind;
    assert!(earlier.is_some_and(|wait| wait.ends_with('?')));

    bind_to_the_key(&stage, "moved", to_the_end(&[VAULT]));
    let own = under_the_key("pi", &rows[..3], "moved", None);
    source_capture_tests::pass(&stage.handler, own).await;
    settled(&stage.handler).await;
    let own = stage.store.load("moved").unwrap();
    assert!(own.meta.transient_behind.is_some());
    (stage.store)
        .reset_session_for_recomp("moved", own.row_version)
        .unwrap();
    let reset = stage.store.load("moved").unwrap().meta;
    assert_eq!(reset.last_committed_pass_at_ms, 0);

    let window = [&rows[..1], &rows[4..]].concat();
    let switched = under_the_key("pi", &window, "moved", Some((MINE, json!([]))));
    let served = source_capture_tests::pass(&stage.handler, switched).await;
    assert!(served.to_string().contains(MOVED), "{served}");
    settled(&stage.handler).await;
    assert!(!writes_a_note(&stage).await);
    let kept = stage.kept(&[MOVED]);
    assert_eq!(kept, BTreeMap::new());
    assert!(stage.store.load_transient_wait("moved").unwrap());
}
