//! The repeat of a listed tool's result: what a later block says again of it, word for word. One scripted turn in Pi's
//! rows and in OpenCode's, in which each line of the result comes back by one road of its own; then every file and
//! every cell below the data home, and what the summarizer was sent, are searched for each line. A measurement and a
//! prototype's check of the outside seat h371; it stays on the seat's branch. Each planted value is made-up text.
//!
//! `H371_OUT` names a file that the measurement appends its table to.

use std::io::Write as _;

use aho_corasick::AhoCorasick;

use super::transient_tests::{
    AT_MS, SESSION, VAULT, copy_each_retained_publication, found_below, keeping, listed,
    opencode_row, opencode_turn, pi_row, pi_turn, settled,
};
use super::*;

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

pub(super) const ROADS: [(&str, &str); 7] = [
    ("only-in-result", ONLY),
    ("c:first-answers-call-echoed", ECHOED),
    ("a:later-step-says", SAID),
    ("a:later-call-is-given", WRITTEN),
    ("b,f:unlisted-tool-prints", READ),
    ("a:next-turn-says", LATER),
    ("control:unlisted-line", PLAIN),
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
                says(format!("The vault says: {SAID}.")),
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
        result("r4", 8, ["c4", "read"], format!("1: {READ}\n2: end")),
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
                says(format!("The vault says: {SAID}.")),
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
                    format!("1: {READ}\n2: end")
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
    let mut bound = binding_with_harness(root, harness, SESSION);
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
    let mut served = Value::Null;
    for window in &windows {
        let window = request(harness, &rows[..*window], 0, 1_000);
        served = source_capture_tests::pass(&handler, window).await;
        settled(&handler).await;
    }
    // What the plugin offers for memory of the turn, and the pass of the next request behind it.
    let said = |id: &str, role: &str, text: String| json!({ "id": id, "role": role, "text": text });
    let offered = json!([
        said("u1", "user", "count the coins".to_owned()),
        said("a2", "assistant", "I will check one line.".to_owned()),
        said("a3", "assistant", format!("The vault says: {SAID}.")),
        said("a5", "assistant", "All done.".to_owned()),
        said(
            "u2",
            "user",
            "thanks, and what was the last line?".to_owned()
        ),
        said("a6", "assistant", format!("The last line was: {LATER}.")),
    ]);
    let offer = json!({ "method": "memory.capture", "session_id": SESSION, "messages": offered });
    let answer = tool_body(handler.handle_memory_capture(test_route(7), &offer).await);
    assert_eq!(answer["state"], "accepted", "{answer}");
    settled(&handler).await;
    source_capture_tests::pass(&handler, request(harness, &rows, 1, 1_000)).await;
    settled(&handler).await;

    *producer.next_fact.lock().unwrap() = Some("[s2:0-3] A rule of the session.".to_owned());
    let fired = source_capture_tests::pass(&handler, request(harness, &rows, 40, 48_000)).await;
    assert_eq!(fired["history_summarizer"]["fired"], true, "{fired}");
    wait_for_count(&producer.starts, 1).await;
    wait_for_idle(&store).await;
    source_capture_tests::pass(&handler, request(harness, &rows, 41, 48_000)).await;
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
            "{label}|{harness}|{arm}|{road}|raw_files={files}|raw_hits={often}|places={}|summarizer={}|{}\n",
            places.len(),
            left.prompted[road],
            places_shown.join(" ; "),
        );
    }
    lines += &format!(
        "{label}|{harness}|{arm}|capture-queue|{}\n",
        left.queued.join(",")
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
        for (arm, tools) in [("listed", &[VAULT][..]), ("unlisted", &[][..])] {
            let left = play(harness, tools).await;
            record(harness, arm, &left);
            let case = format!("{harness}, {arm}");
            let is_kept = |road: &str| !left.places[road].is_empty();
            assert!(is_kept("control:unlisted-line"), "{case}");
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
            if left.raw[road].0 > 0 || !left.places[road].is_empty() || left.prompted[road] {
                kept.push(format!(
                    "{road}: {} files, {:?}, summarizer: {}",
                    left.raw[road].0, left.places[road], left.prompted[road]
                ));
            }
        }
        assert!(kept.is_empty(), "{harness}: {kept:#?}");
    }
}

/// A window in Pi's rows: a listed tool's result that holds `listed`, the answer to it, and then each of `later`, a
/// file that a tool that is not listed prints (`true`) or a text that the model says.
fn window_of(listed: &str, later: &[(bool, &str)]) -> Vec<Arc<IngressMessage>> {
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
    let rows: Vec<_> = rows.into_iter().map(Arc::new).collect();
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
        // By class of the later block: its count, how many the rule withheld, its bytes, the bytes of the withheld
        // blocks, and the bytes of the lines alone that repeat.
        let mut classes: BTreeMap<&str, [usize; 5]> = BTreeMap::new();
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
            transient::withhold_repeats(&messages, &tools, &BTreeSet::new(), &mut blocks, least);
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
                counted[4] += bytes_of_repeated_lines(listed_text, text, least);
            }
        }
        for (class, [count, withheld, bytes, withheld_bytes, line_bytes]) in classes {
            lines += &format!(
                "reach|least={least}|{class}|blocks={count}|withheld={withheld}|bytes={bytes}|bytes_of_withheld_blocks={withheld_bytes}|bytes_of_repeated_lines={line_bytes}\n"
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
        for _ in 0..7 {
            let started = std::time::Instant::now();
            let mut blocks = BTreeMap::new();
            withheld = transient::withhold_repeats(
                &messages,
                &tools,
                &BTreeSet::new(),
                &mut blocks,
                transient::LEAST_REPEATED_BYTES,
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
        lines += &format!(
            "time|listed_bytes={}|later_bytes={total}|later_blocks={}|withheld={withheld}|rule_us min={} median={} max={}|projection_us min={} median={} max={}\n",
            listed_text.len(),
            later.len(),
            rule[0],
            rule[3],
            rule[6],
            projection[0],
            projection[3],
            projection[6],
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
