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
            let (kept, served) = (stage.kept(&needles), stage.served.concat());
            for form in &forms {
                let case = format!("{harness}, to the end: {is_to_the_end}: {}", form.name);
                assert!(served.contains(&form.needle), "{case}: the model gets it");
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
/// scope of the session none holds what the model or a later tool said of it either, the list of tasks among it; the
/// session's search answers with none of it. What the person typed is sent to the summarizer. Without the list each
/// text stands in a request to the summarizer, and under the scope of the answer what was said later does. A scope that
/// ends with the first answer keeps the later texts, and a list that takes the server's tools by their names in the
/// other harness keeps the answers.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_listed_memory_servers_answers_reach_no_summary_and_no_search() {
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
            let kept = stage.kept(&planted);
            for text in &planted {
                let case = format!("{harness}, {tools:?}: {text}");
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
            let words = json!({ "query": "ferry quay pier board east light", "match": "words" });
            let search = json!({ "name": "eidnara_search", "arguments": words });
            let answer = stage.handler.dispatch_value(test_route(7), search).await;
            let answer = tool_body(answer).to_string();
            for text in planted.iter().filter(|text| !kept_texts.contains(text)) {
                assert!(
                    !answer.contains(text),
                    "{harness}, {tools:?}: {text}: {answer}"
                );
            }
        }
    }
}

const FIRST: &str = "hazel fox counts the copper coins";
const SECOND: &str = "plum wren keeps the second ledger";
const MOVED: &str = "olive crane reads the moved page";

/// Whether a note that the model writes is taken on the stage's route.
async fn writes_a_note(stage: &Stage) -> bool {
    let write = json!({ "name": "eidnara_note", "arguments": { "action": "write", "content": "count again" } });
    let answer = tool_body(stage.handler.dispatch_value(test_route(7), write).await);
    answer["isError"] == false
}

/// The wait goes with the session: behind a pass that showed the listed result, a new process, and a window that a fold
/// has left without the result, each later step of the model is withheld and each note refused, also under a new key that
/// takes the conversation over. Under the scope of the answer the first step behind the result is withheld and the rest
/// is kept and written. A wait that lives in the process, or that a walk finds by the result in its window alone, keeps
/// the second answer, and so does one that a reset of the folds ends. A new key that has committed a pass of its own
/// takes no wait over, and keeps what is said under it.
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
        let at = |message: usize| message + usize::from(harness == "pi" && message > 1);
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
            let mut later = request(harness, rows, 0, 1_000)
                .to_string()
                .replace(MINE, "moved");
            if is_switched {
                later = later.replacen(
                    '{',
                    r#"{"lineage_switched":true,"descent_edge_id":1,"new_epoch":1,"#,
                    1,
                );
            }
            let mut later: Value = serde_json::from_str(&later).unwrap();
            if is_switched {
                later["prior_conversation_key"] = json!(MINE);
            }
            later
        };
        if !is_new {
            let own = under_the_new_key(&rows[at(5)..at(6)], false);
            source_capture_tests::pass(&stage.handler, own).await;
        }
        let switched = under_the_new_key(&rows[at(5)..], true);
        let served = source_capture_tests::pass(&stage.handler, switched).await;
        assert_ne!(served["action"], "PASSTHROUGH", "{case}: {served}");
        settled(&stage.handler).await;

        let kept = stage.kept(&[FIRST, SECOND, MOVED]);
        let kept: Vec<&str> = kept.keys().map(String::as_str).collect();
        let expected: &[&str] = match (is_to_the_end, is_new) {
            (false, _) => &[MOVED, SECOND],
            (true, true) => &[],
            (true, false) => &[MOVED],
        };
        assert_eq!(kept, expected, "{case}");
    }
}

/// A row that a Pi extension adds has the role `custom`, which the codec takes for the user's. Under the scope of the
/// session it is kept nowhere behind a listed result, also in a later turn and once a fold has taken the result, and the
/// model is served it; it ends no wait, and what the person types behind it is sent to the summarizer. Ahead of the first
/// listed result it is kept, and so it is under the scope of the answer. A scope that goes by the role that the codec gives
/// keeps it, one that takes each row in the person's place loses what she typed, and one that holds without a listed
/// result loses the earlier row.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_row_of_a_pi_extension_is_kept_nowhere_behind_a_listed_result() {
    const AHEAD: &str = "the almanac opens at the spring tide";
    const TYPED: &str = "now write the report for the harbor office";
    let custom = |id: &str, text: &str| {
        let row = json!({ "role": "custom", "customType": "note", "content": text, "display": true, "timestamp": AT_MS });
        pi_row(id, row)
    };
    let turn = json!([
        { "types": "read the vault" },
        { "call": [VAULT, { "command": "make coins" }, "made"] },
        { "says": FIRST },
        { "says": SECOND },
        { "types": TYPED },
        { "says": "Done." },
    ]);
    let arms = [
        (listed(&[VAULT]), &[AHEAD, MOVED, SECOND, TYPED][..]),
        (to_the_end(&[VAULT]), &[AHEAD, TYPED][..]),
    ];
    for (tools, kept_texts) in arms {
        let (mut rows, _) = rows_of("pi", &turn);
        rows.insert(4, custom("eidnara:custom:5e6f7081", MOVED));
        rows.insert(1, custom("eidnara:custom:5e6f7080", AHEAD));
        let mut stage = Stage::under("pi", tools.clone()).await;
        stage.pass(&rows, 0).await;
        *stage.producer.next_fact.lock().unwrap() = Some("[s2:0-3] A rule.".to_owned());
        stage.pass(&rows, 40).await;
        wait_for_count(&stage.producer.starts, 1).await;
        stage.pass(&rows, 41).await;
        assert!(stage.served[0].contains(MOVED), "the model gets it");
        let kept = stage.kept(&[AHEAD, FIRST, MOVED, SECOND, TYPED]);
        let mut expected = kept_texts.to_vec();
        expected.sort_unstable();
        assert_eq!(
            kept.keys().collect::<Vec<_>>(),
            expected,
            "{tools:?}: {kept:#?}"
        );
        let prompts = stage.producer.prompts.lock().unwrap().concat();
        assert!(prompts.contains(TYPED), "{tools:?}");
    }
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

/// What the agent writes into a project document behind a listed result, under the scope of the session, goes into no stored
/// prompt and no captured source: not behind this session's next fold, not in another session of the project, and not behind a
/// restart, where the store alone knows of the wait. What the document held ahead of the result is in the prompt that was
/// composed then. Under the scope of the answer, and where no session met a listed result, the new text is kept, as without
/// a list. Nor does a route read it whose own path named another project at its bind and leads to this one by now. Rejects a
/// rule that goes by the session that wrote, one that the process alone knows, one that leaves out every document under the
/// scope, one that looks at the writing call, since a command writes here that names no document, one that goes by the
/// project that the route was bound in, and one where a pass notes its wait only as it reads a document.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_project_document_that_changed_behind_a_listed_result_is_kept_nowhere() {
    const BEFORE: &str = "boats start from the west quay at noon";
    const WRITTEN: &str = "barges start from the north lock behind the noon bell";
    let met = |tool: &str| {
        json!([
            { "types": "read the vault" },
            { "call": [tool, { "command": "make coins" }, "the ferry leaves the east quay at dawn"] },
            { "call": ["bash", { "command": "make docs" }, "ok"] },
            { "says": "Done." },
        ])
    };
    for harness in ["pi", "opencode"] {
        for (tools, tool, is_kept) in [
            (to_the_end(&[VAULT]), VAULT, false),
            (to_the_end(&[VAULT]), "lathe", true),
            (listed(&[VAULT]), VAULT, true),
        ] {
            let case = format!("{harness}, {tools:?}, {tool}");
            let mut stage = Stage::under(harness, tools.clone()).await;
            let path = stage.project.join("ARCHITECTURE.md");
            std::fs::write(&path, format!("# Ferries\n\n{BEFORE}\n")).unwrap();
            let (rows, windows) = rows_of(harness, &met(tool));
            for window in &windows[..2] {
                stage.pass(&rows[..*window], 0).await;
            }
            std::fs::write(&path, format!("# Ferries\n\n{WRITTEN}\n")).unwrap();
            let links = tempfile::tempdir().unwrap();
            let (elsewhere, link) = (links.path().join("elsewhere"), links.path().join("link"));
            std::fs::create_dir(&elsewhere).unwrap();
            let other = async |stage: &Stage, session: &str, root: &Path| {
                let mut bound = binding_with_harness(root.to_str().unwrap(), harness, session);
                bound.config = keeping(tools.clone());
                stage.handler.bind_route(test_route(9), bound);
                if root == link {
                    std::fs::remove_file(&link).unwrap();
                    std::os::unix::fs::symlink(&stage.project, &link).unwrap();
                }
                let (rows, _) = rows_of(harness, &json!([{ "types": "what leaves when?" }]));
                let mut asked = request(harness, &rows, 0, 1_000);
                asked["session_id"] = json!(session);
                for row in asked["native_messages"].as_array_mut().unwrap() {
                    if let Some(info) = row.get_mut("info") {
                        info["sessionID"] = json!(session);
                    }
                }
                let served =
                    source_capture_tests::pass_on(&stage.handler, test_route(9), asked).await;
                settled(&stage.handler).await;
                served.to_string()
            };
            // The pass that met the result read no document.
            let served = other(&stage, "at-once", &stage.project).await;
            assert_eq!(
                served.contains(WRITTEN),
                is_kept,
                "{case}, at once: {served}"
            );
            stage.pass(&rows, 1).await;
            *stage.producer.next_fact.lock().unwrap() = Some("[s2:0-3] A rule.".to_owned());
            stage.pass(&rows, 40).await;
            wait_for_count(&stage.producer.starts, 1).await;
            stage.pass(&rows, 41).await;
            let served = other(&stage, "another", &stage.project).await;
            assert_eq!(served.contains(WRITTEN), is_kept, "{case}: {served}");
            std::os::unix::fs::symlink(&elsewhere, &link).unwrap();
            let served = other(&stage, "by-a-link", &link).await;
            assert_eq!(
                served.contains(WRITTEN),
                is_kept,
                "{case}, linked: {served}"
            );
            let stage = stage.restarted().await;
            let served = other(&stage, "a-third", &stage.project).await;
            assert_eq!(
                served.contains(WRITTEN),
                is_kept,
                "{case}, restarted: {served}"
            );
            let kept = stage.kept(&[BEFORE, WRITTEN]);
            assert!(kept.contains_key(BEFORE), "{case}: {kept:#?}");
            assert_eq!(kept.contains_key(WRITTEN), is_kept, "{case}: {kept:#?}");
            std::fs::remove_file(&path).unwrap();
        }
    }
}

/// Nothing keeps a listed result out of a file that the agent writes, so each answer says where it can have written one: from
/// its first use of a tool that can, behind the first listed result, on, for as long as the window shows the use, also where a
/// new process finds the wait in the store alone. A write ahead of that result is none, a command that the person ran is
/// not the agent's, and under the scope of the answer, where no wait lasts, and without a list nothing is said. Under a list
/// that cannot be read every result counts. Rejects a look that goes by the writing tool alone, one that finds the
/// listed result in its window alone, one that takes the person's command for the agent's, and one that holds for each scope.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_answer_says_that_the_agent_can_have_written_behind_a_listed_result() {
    let wrote = json!({ "path": "notes.txt" });
    let turn = json!([
        { "types": "read the vault" },
        { "call": ["write", wrote, "ok"] },
        { "call": ["edit", wrote, "ok"] },
        { "call": [VAULT, { "command": "make coins" }, "made"] },
        { "says": FIRST },
        { "runs": ["make docs", "done"] },
        { "says": SECOND },
        { "call": ["codemode", { "code": "save()" }, "ok"] },
        { "says": MOVED },
    ]);
    let broken = json!({ "retention": { "transient_tools": 5, "transient_scope": "session" } });
    let (vault, unread) = (
        [VAULT],
        transient::TransientTools::read(Some(&broken), false).0,
    );
    for harness in ["pi", "opencode"] {
        for (tools, first) in [
            (to_the_end(&vault), Some(8)),
            (unread.clone(), Some(3)),
            (listed(&vault), None),
            (to_the_end(&["lathe"]), None),
        ] {
            let case = format!("{harness}, {tools:?}");
            let mut stage = Stage::under(harness, tools).await;
            for shown in 1..=turn.as_array().unwrap().len() {
                let (rows, _) = rows_of(harness, &json!(turn.as_array().unwrap()[..shown]));
                stage.pass(&rows, 0).await;
                let served: Value = serde_json::from_str(stage.served.last().unwrap()).unwrap();
                let says = served
                    .get("can_have_written")
                    .is_some_and(|says| says == true);
                assert_eq!(
                    says,
                    first.is_some_and(|first| first <= shown),
                    "{case}, {shown}"
                );
            }
            let mut stage = Stage::under(harness, stage.tools.clone()).await;
            let (rows, _) = rows_of(harness, &turn);
            let at = |text: &str| rows.iter().position(|row| row.to_string().contains(text));
            let (behind, writes) = (at(SECOND).unwrap(), at("codemode").unwrap());
            stage.pass(&rows[..writes], 0).await;
            let mut stage = stage.restarted().await;
            stage.pass(&rows[behind..], 0).await;
            let says = stage.served.last().unwrap();
            let says = says.contains(r#""can_have_written":true"#);
            assert_eq!(says, first.is_some(), "{case}, restarted");
        }
    }
}
