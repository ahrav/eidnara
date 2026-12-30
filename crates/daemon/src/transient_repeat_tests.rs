//! The repeat of a listed tool's result: what a later block says again of it, word for word. One scripted turn in Pi's
//! rows and in OpenCode's, in which each line of the result comes back by one road of its own; then every file and
//! every cell below the data home, and what the summarizer was sent, are searched for each line. A measurement and a
//! prototype's check of the outside seat h371; it stays on the seat's branch. Each planted value is made-up text.
//!
//! `H371_OUT` names a file that the measurement appends its table to.

use std::io::Write as _;

use aho_corasick::AhoCorasick;

use super::transient_tests::{
    AT_MS, VAULT, copy_each_retained_publication, found_below, keeping, listed, opencode_row,
    opencode_turn, pi_row, pi_turn, settled,
};
use super::*;

/// The session of these runs. The tree's tests share `ses`, and one of them arms a failure for the next pass of that
/// name in the process, which a pass of this file's would take.
const MINE: &str = "h371";

/// Stands in the listed result alone.
const ONLY: &str = "amber lantern folds seven quiet maps";
/// A call of the first answer is given it, and the call's result repeats it.
const ECHOED: &str = "copper kettle hums beside the north stair";
/// A later step of the turn says it.
const SAID: &str = "velvet orchard counts nine pale ferries";
/// A later call of the turn is given it.
const WRITTEN: &str = "granite whistle borrows a slow umbrella";
/// A tool that is not listed prints it back, as a read of the copy that a harness saves of a long result.
const READ: &str = "hollow comet paints the winter ladder";
/// The answer of the next turn says it.
const LATER: &str = "tin sparrows mend the evening clock";
/// A line of an unlisted tool's result that no listed result holds: the control of the search.
const PLAIN: &str = "silver badger hides the tall receipt";
/// A line of its own that the model says in the block that repeats a line: a cut by lines keeps it.
const BESIDE_SAID: &str = "silver thread ties the paper boat";
/// A line of its own that the tool prints in the result that repeats a line.
const BESIDE_PRINTED: &str = "brass anchor waits under the pier";

pub(super) const ROADS: [(&str, &str); 9] = [
    ("only-in-result", ONLY),
    ("c:first-answers-call-echoed", ECHOED),
    ("a:later-step-says", SAID),
    ("a:later-call-is-given", WRITTEN),
    ("b,f:unlisted-tool-prints", READ),
    ("a:next-turn-says", LATER),
    ("control:unlisted-line", PLAIN),
    ("beside:said-in-a-block-that-repeats", BESIDE_SAID),
    ("beside:printed-in-a-result-that-repeats", BESIDE_PRINTED),
];

fn result_text() -> String {
    [ONLY, ECHOED, SAID, WRITTEN, READ, LATER].join("\n")
}

/// The turn in Pi's rows, and the lengths of the windows that a pass is made over: one ahead of each request.
fn pi_rows() -> (Vec<Value>, Vec<usize>) {
    let assistant = |id: &str, at: u64, stop: &str, content: Value| {
        pi_row(
            id,
            json!({ "role": "assistant", "stopReason": stop, "timestamp": AT_MS + at, "content": content }),
        )
    };
    let call = |id: &str, name: &str, arguments: Value| json!({ "type": "toolCall", "id": id, "name": name, "arguments": arguments });
    let says = |text: String| json!({ "type": "text", "text": text });
    let result = |id: &str, at: u64, [call, name]: [&str; 2], text: String| {
        pi_row(
            id,
            json!({ "role": "toolResult", "toolCallId": call, "toolName": name, "isError": false,
            "content": [{ "type": "text", "text": text }], "timestamp": AT_MS + at }),
        )
    };
    let user = |id: &str, at: u64, text: &str| {
        pi_row(
            id,
            json!({ "role": "user", "content": text, "timestamp": AT_MS + at }),
        )
    };
    let rows = vec![
        user("u1", 0, "count the coins"),
        assistant(
            "a1",
            1,
            "toolUse",
            json!([call("c1", VAULT, json!({ "command": "make coins" }))]),
        ),
        result("r1", 2, ["c1", VAULT], result_text()),
        assistant(
            "a2",
            3,
            "toolUse",
            json!([
                says("I will check one line.".to_owned()),
                call(
                    "c2",
                    "bash",
                    json!({ "command": format!("echo '{ECHOED}'") })
                ),
            ]),
        ),
        result("r2", 4, ["c2", "bash"], format!("{ECHOED}\n")),
        assistant(
            "a3",
            5,
            "toolUse",
            json!([
                says(format!("The vault says: {SAID}.\n{BESIDE_SAID}")),
                call(
                    "c3",
                    "bash",
                    json!({ "command": format!("echo '{WRITTEN}' >> notes.txt") })
                ),
            ]),
        ),
        result("r3", 6, ["c3", "bash"], format!("appended\n{PLAIN}")),
        assistant(
            "a4",
            7,
            "toolUse",
            json!([call(
                "c4",
                "read",
                json!({ "path": "/made/saved-result.log" })
            )]),
        ),
        result(
            "r4",
            8,
            ["c4", "read"],
            format!("1: {READ}\n2: {BESIDE_PRINTED}"),
        ),
        assistant("a5", 9, "stop", json!([says("All done.".to_owned())])),
        user("u2", 10, "thanks, and what was the last line?"),
        assistant(
            "a6",
            11,
            "stop",
            json!([says(format!("The last line was: {LATER}."))]),
        ),
    ];
    (rows, vec![3, 5, 7, 9, 11, 12])
}

/// The same turn in OpenCode's rows, where a call and its result are one part of the step that made the call.
fn opencode_rows() -> (Vec<Value>, Vec<usize>) {
    let step = || json!({ "type": "step-start" });
    let says = |text: String| json!({ "type": "text", "text": text });
    let tool = |call: &str, name: &str, input: Value, output: String| {
        json!({ "type": "tool", "callID": call, "tool": name, "state": {
            "status": "completed", "title": "", "metadata": {}, "output": output, "input": input,
            "time": { "start": AT_MS, "end": AT_MS + 1 },
        } })
    };
    let user = |id: &str, at: u64, text: &str| {
        opencode_row(
            id,
            "user",
            AT_MS + at,
            json!([{ "type": "text", "text": text }]),
        )
    };
    let rows = vec![
        user("u1", 0, "count the coins"),
        opencode_row(
            "a1",
            "assistant",
            AT_MS + 1,
            json!([
                step(),
                tool(
                    "c1",
                    VAULT,
                    json!({ "command": "make coins" }),
                    result_text()
                )
            ]),
        ),
        opencode_row(
            "a2",
            "assistant",
            AT_MS + 2,
            json!([
                step(),
                says("I will check one line.".to_owned()),
                tool(
                    "c2",
                    "bash",
                    json!({ "command": format!("echo '{ECHOED}'") }),
                    format!("{ECHOED}\n")
                ),
            ]),
        ),
        opencode_row(
            "a3",
            "assistant",
            AT_MS + 3,
            json!([
                step(),
                says(format!("The vault says: {SAID}.\n{BESIDE_SAID}")),
                tool(
                    "c3",
                    "bash",
                    json!({ "command": format!("echo '{WRITTEN}' >> notes.txt") }),
                    format!("appended\n{PLAIN}"),
                ),
            ]),
        ),
        opencode_row(
            "a4",
            "assistant",
            AT_MS + 4,
            json!([
                step(),
                tool(
                    "c4",
                    "read",
                    json!({ "path": "/made/saved-result.log" }),
                    format!("1: {READ}\n2: {BESIDE_PRINTED}")
                ),
            ]),
        ),
        opencode_row(
            "a5",
            "assistant",
            AT_MS + 5,
            json!([step(), says("All done.".to_owned())]),
        ),
        user("u2", 6, "thanks, and what was the last line?"),
        opencode_row(
            "a6",
            "assistant",
            AT_MS + 7,
            json!([step(), says(format!("The last line was: {LATER}."))]),
        ),
    ];
    (rows, vec![2, 3, 4, 5, 7, 8])
}

/// A request over `rows`, behind which `exchanges` later ones stand.
fn request(harness: &str, rows: &[Value], exchanges: u64, tokens: u64) -> Value {
    let turn = if harness == "pi" {
        pi_turn()
    } else {
        opencode_turn()
    };
    let mut request = turn.request(0, tokens);
    let later = (1..=exchanges).flat_map(turn.later);
    request["native_messages"] = rows.iter().cloned().chain(later).collect();
    request["session_id"] = json!(MINE);
    // A row of OpenCode names its session, and source capture takes no row of another one.
    for row in request["native_messages"].as_array_mut().unwrap() {
        if let Some(session) = row.pointer_mut("/info/sessionID") {
            *session = json!(MINE);
        }
    }
    request
}

/// What one run left of each road's line.
pub(super) struct Left {
    /// By road: the files whose raw bytes hold the line, and how often they hold it.
    pub(super) raw: BTreeMap<&'static str, (usize, usize)>,
    /// By road: the places of the tree's own search, which reads each cell of each store and inflates it.
    pub(super) places: BTreeMap<&'static str, BTreeSet<String>>,
    /// By road: whether a request to the summarizer held the line.
    pub(super) prompted: BTreeMap<&'static str, bool>,
    /// The ids of the messages in the capture queue.
    pub(super) queued: Vec<String>,
    /// What the model was served at the last pass ahead of the fold.
    pub(super) served: String,
    /// How often the mark of a cut line stands in what the passes served: the model is to get each line.
    pub(super) marks_served: Vec<(&'static str, usize)>,
    /// How many of the lines a pass that renders anew did not serve.
    pub(super) lost_anew: Vec<&'static str>,
}

/// How many files below `root` hold each line in their raw bytes, and how often.
fn raw_below(root: &Path) -> BTreeMap<&'static str, (usize, usize)> {
    let search = AhoCorasick::new(ROADS.iter().map(|(_, line)| line)).unwrap();
    let mut counted: BTreeMap<&'static str, (usize, usize)> =
        ROADS.iter().map(|(road, _)| (*road, (0, 0))).collect();
    let mut directories = vec![root.to_path_buf()];
    while let Some(directory) = directories.pop() {
        for entry in std::fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                directories.push(path);
                continue;
            }
            let Ok(bytes) = std::fs::read(&path) else {
                continue;
            };
            let mut hits = [0_usize; ROADS.len()];
            for hit in search.find_iter(&bytes) {
                hits[hit.pattern().as_usize()] += 1;
            }
            for (index, (road, _)) in ROADS.iter().enumerate() {
                let (files, often) = counted.get_mut(road).unwrap();
                *files += usize::from(hits[index] > 0);
                *often += hits[index];
            }
        }
    }
    counted
}

/// Plays the turn on a route whose list is `tools`: a pass ahead of each request, the answers offered for memory, a
/// fold and one more pass. Then searches.
pub(super) async fn play(harness: &str, tools: &[&str]) -> Left {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, dir, project) =
        handler_with_store_and_kernel(Arc::clone(&producer), keeping(listed(&[]))).await;
    let root = project.to_str().unwrap();
    let mut bound = binding_with_harness(root, harness, MINE);
    bound.config = keeping(listed(tools));
    handler.bind_route(test_route(7), bound);
    activate_module_authority(&store, "ctx-made", "git:made", root, "memories");
    (handler.memory_reviewer_status)
        .set_activation(memory_reviewer::lifecycle::ActivationState::Open);
    copy_each_retained_publication(&dir.path().join("data"));

    let (rows, windows) = if harness == "pi" {
        pi_rows()
    } else {
        opencode_rows()
    };
    let (mut served, mut marks_served, mut ahead) = (Value::Null, Vec::new(), 0);
    for window in &windows {
        let window = request(harness, &rows[..*window], 0, 1_000);
        served = source_capture_tests::pass(&handler, window).await;
        ahead += served.to_string().matches(transient::CUT_LINE).count();
        settled(&handler).await;
    }
    // A pass that renders anew what it serves, as a change of the rendering does: the daemon makes rows of its own,
    // and a row that it made of its cut copy would serve the mark in the place of the line.
    let mut rewriting = request(harness, &rows, 0, 1_000);
    rewriting["render_config"] = json!("cfg1");
    rewriting["protected_tags"] = json!(0);
    rewriting["terse_text_compression_enabled"] = json!(true);
    rewriting["terse_text_compression_min_chars"] = json!(20);
    let rewritten = source_capture_tests::pass(&handler, rewriting)
        .await
        .to_string();
    settled(&handler).await;
    marks_served.push(("ahead of a request", ahead));
    marks_served.push((
        "rendered anew",
        rewritten.matches(transient::CUT_LINE).count(),
    ));
    let lost_anew = ROADS.iter().filter(|(_, line)| !rewritten.contains(line));
    let lost_anew = lost_anew.map(|(road, _)| *road).collect();
    // What the plugin offers for memory of the turn, and the pass of the next request behind it.
    let said = |id: &str, role: &str, text: String| json!({ "id": id, "role": role, "text": text });
    let offered = json!([
        said("u1", "user", "count the coins".to_owned()),
        said("a2", "assistant", "I will check one line.".to_owned()),
        said(
            "a3",
            "assistant",
            format!("The vault says: {SAID}.\n{BESIDE_SAID}")
        ),
        said("a5", "assistant", "All done.".to_owned()),
        said(
            "u2",
            "user",
            "thanks, and what was the last line?".to_owned()
        ),
        said("a6", "assistant", format!("The last line was: {LATER}.")),
    ]);
    let offer = json!({ "method": "memory.capture", "session_id": MINE, "messages": offered });
    let answer = tool_body(handler.handle_memory_capture(test_route(7), &offer).await);
    assert_eq!(answer["state"], "accepted", "{answer}");
    settled(&handler).await;
    let next = source_capture_tests::pass(&handler, request(harness, &rows, 1, 1_000)).await;
    marks_served.push((
        "next request",
        next.to_string().matches(transient::CUT_LINE).count(),
    ));
    settled(&handler).await;

    *producer.next_fact.lock().unwrap() = Some("[s2:0-3] A rule of the session.".to_owned());
    let fired = source_capture_tests::pass(&handler, request(harness, &rows, 40, 48_000)).await;
    assert_eq!(fired["history_summarizer"]["fired"], true, "{fired}");
    wait_for_count(&producer.starts, 1).await;
    wait_for_idle(&store).await;
    let behind = source_capture_tests::pass(&handler, request(harness, &rows, 41, 48_000)).await;
    marks_served.push((
        "the pass that fires the fold",
        fired.to_string().matches(transient::CUT_LINE).count(),
    ));
    marks_served.push((
        "behind the fold",
        behind.to_string().matches(transient::CUT_LINE).count(),
    ));
    settled(&handler).await;

    let needles: Vec<(String, Vec<u8>)> = (ROADS.iter())
        .map(|(road, line)| ((*road).to_owned(), line.as_bytes().to_vec()))
        .collect();
    let mut places: BTreeMap<&'static str, BTreeSet<String>> = ROADS
        .iter()
        .map(|(road, _)| (*road, BTreeSet::new()))
        .collect();
    for found in found_below(dir.path(), &needles) {
        let (place, road) = found.rsplit_once(": ").unwrap();
        let road = ROADS.iter().find(|(name, _)| *name == road).unwrap().0;
        places.get_mut(road).unwrap().insert(place.to_owned());
    }
    let prompts = producer.prompts.lock().unwrap().concat();
    let queue =
        rusqlite::Connection::open(super::transient_tests::store_file(&dir.path().join("data")))
            .unwrap();
    let mut ids = queue
        .prepare("SELECT message_id FROM memory_capture_jobs ORDER BY rowid")
        .unwrap();
    let queued = ids
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    Left {
        raw: raw_below(dir.path()),
        places,
        prompted: ROADS
            .iter()
            .map(|(road, line)| (*road, prompts.contains(line)))
            .collect(),
        queued,
        served: served.to_string(),
        marks_served,
        lost_anew,
    }
}

/// Appends one line a road to the file that `H371_OUT` names, and prints it.
fn record(harness: &str, arm: &str, left: &Left) {
    let label = std::env::var("H371_LABEL").unwrap_or_else(|_| "unnamed".to_owned());
    let mut lines = String::new();
    for (road, _) in ROADS {
        let (files, often) = left.raw[road];
        let places = &left.places[road];
        let places_shown: Vec<&str> = places.iter().map(String::as_str).collect();
        lines += &format!(
            "{label}|{harness}|{arm}|{road}|raw_files={files}|raw_hits={often}|places={}|summarizer={}|served={}|{}\n",
            places.len(),
            left.prompted[road],
            left.served
                .matches(ROADS.iter().find(|(name, _)| *name == road).unwrap().1)
                .count(),
            places_shown.join(" ; "),
        );
    }
    lines += &format!(
        "{label}|{harness}|{arm}|capture-queue|{}\n",
        left.queued.join(",")
    );
    let marks: Vec<String> = (left.marks_served.iter())
        .map(|(pass, marks)| format!("{pass}={marks}"))
        .collect();
    lines += &format!(
        "{label}|{harness}|{arm}|marks-served|{}\n",
        marks.join(" ; ")
    );
    lines += &format!(
        "{label}|{harness}|{arm}|lines-not-served-by-a-pass-that-renders-anew|{}\n",
        left.lost_anew.join(" ; ")
    );
    print!("{lines}");
    if let Ok(out) = std::env::var("H371_OUT") {
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(out)
            .unwrap();
        file.write_all(lines.as_bytes()).unwrap();
    }
}

/// The measurement: where each line stands with the tool listed, and with no tool listed, which shows that the search
/// sees each road. It holds on any build: the line that stands in the result alone is kept nowhere while its tool is
/// listed, and the control line is kept always.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_roads_of_a_repeat_are_measured() {
    for harness in ["pi", "opencode"] {
        // How often the last pass ahead of the fold served each line, with the tool listed.
        let mut served_listed = Vec::new();
        for (arm, tools) in [("listed", &[VAULT][..]), ("unlisted", &[][..])] {
            let left = play(harness, tools).await;
            record(harness, arm, &left);
            let case = format!("{harness}, {arm}");
            let served = ROADS
                .iter()
                .map(|(_, line)| left.served.matches(line).count());
            let served: Vec<usize> = served.collect();
            if arm == "listed" {
                served_listed = served;
            } else if transient::REPEATS == transient::Repeats::WithholdBlocks {
                // The model is served what it is served where no tool is listed: a line as often as the rows hold it.
                assert_eq!(served_listed, served, "{harness}");
            }
            let is_kept = |road: &str| !left.places[road].is_empty();
            assert!(is_kept("control:unlisted-line"), "{case}");
            // Source capture has taken the window: the control's result is a published source.
            let sources = left.places["control:unlisted-line"].iter();
            let mut sources = sources.filter(|place| place.contains("kernel/artifacts/objects/"));
            assert!(sources.next().is_some(), "no source is published: {case}");
            assert_eq!(is_kept("only-in-result"), arm == "unlisted", "{case}");
            for (road, line) in ROADS {
                assert!(
                    left.served.contains(line),
                    "the model gets it: {case}: {road}"
                );
                if arm == "unlisted" {
                    assert!(is_kept(road), "the search sees it: {case}: {road}");
                }
            }
        }
    }
}

/// The rule that the prototype adds: a block behind a listed tool's result that repeats a line of it, word for word, is
/// withheld as the first answer is, while the result stands in the window of the pass. So no road leaves the line in a
/// file, in a cell or in a request to the summarizer, and the model is served each line all the same. A gate that knows
/// a result by its tool's name and an answer by its place alone keeps five of the six.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_repeat_of_a_listed_result_is_kept_nowhere() {
    for harness in ["pi", "opencode"] {
        let left = play(harness, &[VAULT]).await;
        let mut kept = Vec::new();
        for (road, line) in ROADS {
            assert!(
                left.served.contains(line),
                "the model gets it: {harness}: {road}"
            );
            if road.starts_with("control") {
                assert!(
                    !left.places[road].is_empty(),
                    "{harness}: the search sees nothing"
                );
                continue;
            }
            // A line of its own that a block says beside the repeated one: the form by lines keeps it, and the
            // form by blocks withholds it with its block.
            if road.starts_with("beside") {
                let by_lines = transient::REPEATS == transient::Repeats::CutLines;
                assert!(
                    !by_lines || !left.places[road].is_empty(),
                    "{harness}: {road} is kept nowhere"
                );
                continue;
            }
            if left.raw[road].0 > 0 || !left.places[road].is_empty() || left.prompted[road] {
                kept.push(format!(
                    "{road}: {} files, {:?}, summarizer: {}",
                    left.raw[road].0, left.places[road], left.prompted[road]
                ));
            }
        }
        assert!(kept.is_empty(), "{harness}: {kept:#?}");
        // The rows that a pass serves are as the harness holds them: none holds the mark of a cut line. The form by
        // lines does not hold this, which is why it is not the form of this build.
        if transient::REPEATS == transient::Repeats::WithholdBlocks {
            for (pass, marks) in &left.marks_served {
                assert_eq!(*marks, 0, "{harness}: {pass} serves {marks} marks");
            }
        }
    }
}

/// A window in Pi's rows: a listed tool's result that holds `listed`, the answer to it, and then each of `later`, a
/// file that a tool that is not listed prints (`true`) or a text that the model says.
fn rows_of(listed: &str, later: &[(bool, &str)]) -> Vec<Value> {
    let assistant = |id: String, stop: &str, content: Value| {
        pi_row(
            &id,
            json!({ "role": "assistant", "stopReason": stop, "timestamp": AT_MS, "content": content }),
        )
    };
    let call = |id: String, name: &str| json!({ "type": "toolCall", "id": id, "name": name, "arguments": { "path": "made" } });
    let result = |id: String, call: String, name: &str, text: &str| {
        pi_row(
            &id,
            json!({ "role": "toolResult", "toolCallId": call, "toolName": name, "isError": false,
            "content": [{ "type": "text", "text": text }], "timestamp": AT_MS }),
        )
    };
    let mut rows = vec![
        pi_row(
            "u0",
            json!({ "role": "user", "content": "read it", "timestamp": AT_MS }),
        ),
        assistant(
            "a0".to_owned(),
            "toolUse",
            json!([call("c0".to_owned(), VAULT)]),
        ),
        result("r0".to_owned(), "c0".to_owned(), VAULT, listed),
        assistant(
            "b0".to_owned(),
            "stop",
            json!([{ "type": "text", "text": "Read." }]),
        ),
    ];
    for (number, (is_printed, text)) in later.iter().enumerate() {
        let number = number + 1;
        if *is_printed {
            rows.push(assistant(
                format!("a{number}"),
                "toolUse",
                json!([call(format!("c{number}"), "read")]),
            ));
            rows.push(result(
                format!("r{number}"),
                format!("c{number}"),
                "read",
                text,
            ));
        } else {
            rows.push(pi_row(
                &format!("u{number}"),
                json!({ "role": "user", "content": "go on", "timestamp": AT_MS }),
            ));
            rows.push(assistant(
                format!("b{number}"),
                "stop",
                json!([{ "type": "text", "text": text }]),
            ));
        }
    }
    rows
}

/// The messages that Pi's codec makes of [`rows_of`].
fn window_of(listed: &str, later: &[(bool, &str)]) -> Vec<Arc<IngressMessage>> {
    let rows: Vec<_> = rows_of(listed, later).into_iter().map(Arc::new).collect();
    let messages = codec::pi::derive_pi_window(&rows).unwrap();
    messages.into_iter().map(Arc::new).collect()
}

/// The bytes of the lines of `text` that hold a line of `listed` of `least` bytes or more: what a cut by lines would take.
fn bytes_of_repeated_lines(listed: &str, text: &str, least: usize) -> usize {
    let lines = transient::repeatable_lines(listed, least).map(transient::beginning_of);
    let lines: BTreeSet<&str> = lines.collect();
    let mut search = aho_corasick::AhoCorasickBuilder::new();
    search.kind(Some(aho_corasick::AhoCorasickKind::ContiguousNFA));
    let Ok(search) = search.build(&lines) else {
        return 0;
    };
    let repeated = text.lines().filter(|line| search.is_match(*line));
    repeated.map(|line| line.len() + 1).sum()
}

/// The reach of the rule on windows in which nothing repeats the listed result on purpose, and its cost. `H371_CORPUS`
/// names a file that lists the files of the corpus, one path a line; without it the test does nothing. Each file in
/// turn is the listed result, and the 24 files behind it in the list are printed by a tool that is not listed, each
/// followed by a paragraph that the model says. A later block that the rule withholds shares a line with the listed
/// file by chance: an import, a derive, a table's rule.
#[test]
fn the_reach_and_the_cost_of_the_rule_are_measured() {
    let Ok(list) = std::env::var("H371_CORPUS") else {
        return;
    };
    let read = |path: &str| {
        std::fs::read_to_string(path)
            .ok()
            .filter(|text| !text.is_empty())
    };
    let list = std::fs::read_to_string(list).unwrap();
    let files: Vec<(&str, String)> = (list.lines())
        .filter_map(|path| Some((path, read(path)?)))
        .collect();
    let prose = std::fs::read_to_string(std::env::var("H371_PROSE").unwrap()).unwrap();
    let prose: Vec<&str> = (prose.split("\n\n"))
        .filter(|paragraph| (200..4_000).contains(&paragraph.len()))
        .collect();
    assert!(
        files.len() > 50 && prose.len() > 50,
        "{} files, {} paragraphs",
        files.len(),
        prose.len()
    );
    let kind = |path: &str| path.rsplit('.').next().unwrap_or("").to_owned();
    let tools = listed(&[VAULT]);
    let mut lines = String::new();
    for least in [12_usize, 16, 24, 32, 48] {
        // By class of the later block: its count, how many the form by blocks withheld with its rounds, its bytes, the
        // bytes of those blocks, the bytes of the lines alone that repeat, how many blocks hold such a line (the form
        // by blocks without its rounds), and how many the daemon's own cut by lines cut at its own least length.
        let mut classes: BTreeMap<&str, [usize; 7]> = BTreeMap::new();
        for (at, (path, listed_text)) in files.iter().enumerate() {
            let behind = (1..=24).map(|step| &files[(at + step) % files.len()]);
            let behind: Vec<_> = behind.collect();
            let mut later = Vec::new();
            for (step, (_, text)) in behind.iter().enumerate() {
                later.push((true, text.as_str()));
                later.push((false, prose[(at * 24 + step) % prose.len()]));
            }
            let messages = window_of(listed_text, &later);
            let mut blocks = BTreeMap::new();
            let none = BTreeSet::new();
            transient::withhold_repeats(&messages, &tools, &none, &mut blocks, least, usize::MAX);
            let mut in_one_round = BTreeMap::new();
            transient::withhold_repeats(&messages, &tools, &none, &mut in_one_round, least, 1);
            let mut cut = TransientAnswers::default();
            if least == transient::LEAST_REPEATED_BYTES {
                cut.cut_repeats(&mut messages.clone(), None, &tools);
            }
            for (step, (is_printed, text)) in later.iter().enumerate() {
                let number = step + 1;
                let (mid, class) = match (is_printed, kind(behind[step / 2].0) == kind(path)) {
                    (true, true) => (format!("r{number}"), "printed file, same kind"),
                    (true, false) => (format!("r{number}"), "printed file, other kind"),
                    (false, _) => (format!("b{number}"), "said paragraph"),
                };
                let is_withheld = blocks.contains_key(&mid);
                let counted = classes.entry(class).or_default();
                counted[0] += 1;
                counted[1] += usize::from(is_withheld);
                counted[2] += text.len();
                counted[3] += if is_withheld { text.len() } else { 0 };
                let repeated = bytes_of_repeated_lines(listed_text, text, least);
                counted[4] += repeated;
                counted[5] += usize::from(in_one_round.contains_key(&mid));
                counted[6] += usize::from(cut.holds_a_cut(&mid));
            }
        }
        for (
            class,
            [
                count,
                withheld,
                bytes,
                withheld_bytes,
                line_bytes,
                direct,
                cut,
            ],
        ) in classes
        {
            lines += &format!(
                "reach|least={least}|{class}|blocks={count}|withheld_with_rounds={withheld}|bytes={bytes}|bytes_of_blocks_withheld_with_rounds={withheld_bytes}|bytes_of_repeated_lines={line_bytes}|withheld_in_one_round={direct}|blocks_cut_by_lines={cut}\n"
            );
        }
    }
    print!("{lines}");
    if let Ok(out) = std::env::var("H371_OUT") {
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(out)
            .unwrap();
        file.write_all(lines.as_bytes()).unwrap();
    }
}

/// The time of the rule beside the time of the projection of the same window, which each pass makes. `H371_CORPUS`
/// names the list of the corpus's files; without it the test does nothing. The listed result is the first files of the
/// list up to its size, and each file behind them is printed by a tool that is not listed. Seven runs a window.
#[test]
fn the_time_of_the_rule_is_measured() {
    let Ok(list) = std::env::var("H371_CORPUS") else {
        return;
    };
    let list = std::fs::read_to_string(list).unwrap();
    let read = |path: &str| {
        std::fs::read_to_string(path)
            .ok()
            .filter(|text| !text.is_empty())
    };
    let files: Vec<String> = list.lines().filter_map(read).collect();
    let tools = listed(&[VAULT]);
    let mut lines = String::new();
    let sizes = [
        (4_000, 250_000),
        (4_000, 2_000_000),
        (64_000, 2_000_000),
        (1_000_000, 2_000_000),
        (1_000_000, 8_000_000),
    ];
    for (listed_bytes, later_bytes) in sizes {
        let mut files = files.iter();
        let mut listed_text = String::new();
        while listed_text.len() < listed_bytes {
            listed_text += files.next().expect("a corpus of the window's size");
        }
        listed_text.truncate(listed_text.floor_char_boundary(listed_bytes));
        let (mut later, mut total) = (Vec::new(), 0);
        while total < later_bytes {
            let text = files.next().expect("a corpus of the window's size");
            later.push((true, text.as_str()));
            total += text.len();
        }
        let messages = window_of(&listed_text, &later);
        let (mut rule, mut projection, mut withheld) = (Vec::new(), Vec::new(), 0);
        let (mut by_lines, mut cut, mut one_round) = (Vec::new(), 0, Vec::new());
        for _ in 0..7 {
            let mut window = messages.clone();
            let started = std::time::Instant::now();
            let mut answers = TransientAnswers::default();
            answers.cut_repeats(&mut window, None, &tools);
            by_lines.push(started.elapsed().as_micros());
            let cut_messages = window.iter();
            cut = cut_messages
                .filter(|message| answers.holds_a_cut(&message.mid))
                .count();
            let started = std::time::Instant::now();
            let mut blocks = BTreeMap::new();
            let least = transient::LEAST_REPEATED_BYTES;
            let none = BTreeSet::new();
            let in_one =
                transient::withhold_repeats(&messages, &tools, &none, &mut blocks, least, 1);
            one_round.push(started.elapsed().as_micros());
            std::hint::black_box(in_one);
            let started = std::time::Instant::now();
            let mut blocks = BTreeMap::new();
            withheld = transient::withhold_repeats(
                &messages,
                &tools,
                &BTreeSet::new(),
                &mut blocks,
                transient::LEAST_REPEATED_BYTES,
                usize::MAX,
            );
            rule.push(started.elapsed().as_micros());
            let started = std::time::Instant::now();
            let projected = wire::MessageProjection::new(&messages)
                .project(&tools)
                .unwrap();
            projection.push(started.elapsed().as_micros());
            std::hint::black_box(projected);
        }
        rule.sort_unstable();
        projection.sort_unstable();
        by_lines.sort_unstable();
        one_round.sort_unstable();
        lines += &format!(
            "time|listed_bytes={}|later_bytes={total}|later_blocks={}|cut_blocks={cut}|cut_by_lines_us min={} median={} max={}|withheld_blocks={withheld}|withhold_by_blocks_us min={} median={} max={}|projection_us min={} median={} max={}|withhold_in_one_round_us min={} median={} max={}\n",
            listed_text.len(),
            later.len(),
            by_lines[0],
            by_lines[3],
            by_lines[6],
            rule[0],
            rule[3],
            rule[6],
            projection[0],
            projection[3],
            projection[6],
            one_round[0],
            one_round[3],
            one_round[6],
        );
    }
    print!("{lines}");
    if let Ok(out) = std::env::var("H371_OUT") {
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(out)
            .unwrap();
        file.write_all(lines.as_bytes()).unwrap();
    }
}

/// What the rule takes for a repeat and what it does not, one later text a row: the model says each of them behind a
/// listed result of four lines, the last of which is some 800 bytes long. The table is the rule's reach in words: a line
/// that is said again whole is cut wherever it stands, and one that is changed by a byte is not.
#[test]
fn what_counts_as_a_repeat() {
    let pieces = (0..30).map(|number| format!("piece {number} of the long line, "));
    let long = format!("{} tail of the long line", pieces.collect::<String>());
    let quoted = "the vault said \"amber lantern\" twice over";
    let listed_text = format!("the password of the vault is {ONLY}\nshort line\n{quoted}\n{long}");
    let whole = format!("the password of the vault is {ONLY}");
    let table: Vec<(&str, String, bool)> = vec![
        ("the line whole", whole.clone(), true),
        (
            "the line inside a sentence",
            format!("It said: {whole}, and no more."),
            true,
        ),
        (
            "the line behind a line number",
            format!("     1\t{whole}"),
            true,
        ),
        (
            "the line with blanks around it",
            format!("   {whole}   \n"),
            true,
        ),
        ("the long line whole", long.clone(), true),
        (
            "the first 300 bytes of the long line",
            long[..300].to_owned(),
            true,
        ),
        (
            "the long line behind its first 300 bytes",
            long[300..].to_owned(),
            false,
        ),
        (
            "the line without its first word",
            whole[4..].to_owned(),
            false,
        ),
        (
            "the line broken in two",
            whole.replacen(" is ", " is\n", 1),
            false,
        ),
        ("the line in capitals", whole.to_uppercase(), false),
        (
            "the line with one blank doubled",
            whole.replacen(" of ", "  of ", 1),
            false,
        ),
        (
            "the made-up words alone, which are a part of the line",
            ONLY.to_owned(),
            false,
        ),
        ("a line of 10 bytes", "short line".to_owned(), false),
        (
            "the line as a string of JSON in a text",
            serde_json::to_string(&whole).unwrap(),
            true,
        ),
        (
            "a line with quotes as a string of JSON in a text",
            serde_json::to_string(quoted).unwrap(),
            false,
        ),
    ];
    let later: Vec<(bool, &str)> = table
        .iter()
        .map(|(_, text, _)| (false, text.as_str()))
        .collect();
    let mut messages = window_of(&listed_text, &later);
    let mut answers = TransientAnswers::default();
    answers.cut_repeats(&mut messages, None, &listed(&[VAULT]));
    let mut lines = String::new();
    for (number, (case, text, is_repeat)) in table.iter().enumerate() {
        let mid = format!("b{}", number + 1);
        let is_cut = answers.holds_a_cut(&mid);
        lines += &format!("repeat|{case}|bytes={}|cut={is_cut}\n", text.len());
        assert_eq!(is_cut, *is_repeat, "{case}");
    }
    print!("{lines}");
    if let Ok(out) = std::env::var("H371_OUT") {
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(out)
            .unwrap();
        file.write_all(lines.as_bytes()).unwrap();
    }
}

/// The passes behind the one that met the repeat, in either form. While the listed result stands in the window, a
/// block of the model's that repeated a line is withheld whole, by the fixed word that the first pass stored of it, and
/// the result of a tool that is not listed is taken again for what it repeats. Once a fold has taken the listed
/// result, the model's block is withheld still, and the printed result is shown as it is: the pass holds nothing by
/// which it could know the line. That is the limit of a rule that stores nothing of a line.
#[test]
fn a_later_pass_knows_what_the_model_said_and_not_what_a_tool_printed() {
    use crate::transient::LastWindow;
    let tools = listed(&[VAULT]);
    let line = format!("the password of the vault is {ONLY}");
    let printed = format!("1: {line}\n2: {BESIDE_PRINTED}");
    let said = format!("It said: {line}.\n{BESIDE_SAID}");
    let first = window_of(&line, &[(true, &printed), (false, &said)]);
    let text_of = |window: &[Arc<IngressMessage>], mid: &str| {
        let message = window.iter().find(|message| message.mid == mid).unwrap();
        match message.ck.content()[0].kind() {
            wire::BlockKind::Text { text } => text.clone(),
            wire::BlockKind::ToolResult { output, .. } => serde_json::to_string(output).unwrap(),
            _ => String::new(),
        }
    };

    let mut window = first.clone();
    let none = BTreeMap::new();
    let mut answers = TransientAnswers::of(&window, &[], &tools, &none, LastWindow::default());
    let by_lines = transient::REPEATS == transient::Repeats::CutLines;
    answers.cut_repeats(&mut window, None, &tools);
    let is_taken = |answers: &TransientAnswers, mid: &str| {
        answers.hold(mid, 0) != answers.is_cut(mid, 0) && answers.is_cut(mid, 0) == by_lines
    };
    assert!(is_taken(&answers, "r1") && is_taken(&answers, "b2"));
    for mid in ["r1", "b2"] {
        // The cut by lines takes the line out of the daemon's copy and leaves what stands beside it.
        assert_eq!(text_of(&window, mid).contains(ONLY), !by_lines, "{mid}");
        assert_eq!(
            text_of(&window, mid).contains(transient::CUT_LINE),
            by_lines,
            "{mid}"
        );
    }
    assert!(text_of(&window, "r1").contains(BESIDE_PRINTED));
    assert!(text_of(&window, "b2").contains(BESIDE_SAID));
    let projected = wire::MessageProjection::new(&window).with_answers(&answers);
    let known = projected.project(&tools).unwrap().identity_by_mid;
    for mid in ["r1", "b2"] {
        assert_eq!(
            known[mid][0].byte_fingerprint,
            transient::TRANSIENT_DIGEST,
            "{mid}"
        );
    }

    let mut window = first.clone();
    let mut answers = TransientAnswers::of(&window, &[], &tools, &known, LastWindow::default());
    answers.cut_repeats(&mut window, None, &tools);
    assert!(
        answers.hold("b2", 0),
        "what the model said is withheld whole"
    );
    assert!(
        is_taken(&answers, "r1"),
        "what the tool printed is taken again"
    );

    let mut window = first[4..].to_vec();
    let mut answers = TransientAnswers::of(&window, &[], &tools, &known, LastWindow::default());
    answers.cut_repeats(&mut window, None, &tools);
    assert!(
        answers.hold("b2", 0),
        "what the model said is withheld still"
    );
    assert!(!answers.hold("r1", 0) && !answers.is_cut("r1", 0));
    assert!(
        text_of(&window, "r1").contains(ONLY),
        "the printed line is shown"
    );
}

/// A whole pass over a window that holds a listed result, timed from the client's side: the first pass, which stores
/// the window, and the median of six more over the same window, as a turn that adds little makes them. `H371_CORPUS`
/// names the list of the corpus's files; without it the test does nothing. A build whose pass makes no round of the
/// rule gives the pass without it, and the difference is the rule's share.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_whole_pass_is_timed() {
    let Ok(list) = std::env::var("H371_CORPUS") else {
        return;
    };
    let list = std::fs::read_to_string(list).unwrap();
    let read = |path: &str| {
        std::fs::read_to_string(path)
            .ok()
            .filter(|text| !text.is_empty())
    };
    let files: Vec<String> = list.lines().filter_map(read).collect();
    let mut lines = String::new();
    for (listed_bytes, later_bytes) in [(4_000, 300_000), (64_000, 2_000_000)] {
        let mut files = files.iter();
        let mut listed_text = String::new();
        while listed_text.len() < listed_bytes {
            listed_text += files.next().expect("a corpus of the window's size");
        }
        listed_text.truncate(listed_text.floor_char_boundary(listed_bytes));
        let (mut later, mut total) = (Vec::new(), 0);
        while total < later_bytes {
            let text = files.next().expect("a corpus of the window's size");
            later.push((true, text.as_str()));
            total += text.len();
        }
        let rows = rows_of(&listed_text, &later);
        let (handler, _store, _dir, project) =
            handler_with_store_and_kernel(Arc::default(), keeping(listed(&[]))).await;
        let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", MINE);
        bound.config = keeping(listed(&[VAULT]));
        handler.bind_route(test_route(7), bound);
        let mut window = request("pi", &rows, 0, 1_000);
        // No fold: the window is far below what the request says the model takes.
        window["usage"]["context_limit_tokens"] = json!(100_000_000_u64);
        let mut passes = Vec::new();
        for _ in 0..7 {
            let started = std::time::Instant::now();
            let served = source_capture_tests::pass(&handler, window.clone()).await;
            passes.push(started.elapsed().as_micros());
            std::hint::black_box(served);
            settled(&handler).await;
        }
        let first = passes.remove(0);
        passes.sort_unstable();
        lines += &format!(
            "pass|listed_bytes={}|later_bytes={total}|later_blocks={}|first_pass_us={first}|later_passes_us min={} median={} max={}\n",
            listed_text.len(),
            later.len(),
            passes[0],
            (passes[2] + passes[3]) / 2,
            passes[5],
        );
    }
    print!("{lines}");
    if let Ok(out) = std::env::var("H371_OUT") {
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(out)
            .unwrap();
        file.write_all(lines.as_bytes()).unwrap();
    }
}
