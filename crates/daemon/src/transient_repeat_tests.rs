//! A line of a listed tool's result that comes back later, word for word, by each road on which it can. Every file and
//! cell below the data home and each request to the summarizer are searched for it. Each planted value is made-up text.

use super::transient_tests::{
    AT_MS, VAULT, copy_each_retained_publication, each_below, found_below, keeping, listed,
    opencode_row, opencode_turn, pi_row, pi_turn, settled,
};
use super::*;
use crate::healing::SerializerProfile;

/// These runs have a session of their own: a test of the tree arms a failure for the next pass of `ses`.
const MINE: &str = "repeat";
/// Stands in a kept text in the place of the line.
const MARK: &str = "[line withheld]";

/// Stands in the listed result alone.
const ONLY: &str = "amber lantern folds seven quiet maps";
const ECHOED: &str = "copper kettle hums beside the north stair";
const SAID: &str = "velvet orchard counts nine pale ferries";
const WRITTEN: &str = "granite whistle borrows a slow umbrella";
const READ: &str = "hollow comet paints the winter ladder";
const FAILED: &str = "pewter clock argues with the narrow rain";
const LATER: &str = "tin sparrows mend the evening clock";
const LISTED: &str = "ivory needle mends the harbor flag";
const SENT: &str = "crooked lantern swings past the mill.png";
const THOUGHT: &str = "scarlet drum warms the hidden cellar";
/// A line that no listed result holds, in a block with no other line, and one beside each kind of line that is cut.
const PLAIN: &str = "silver badger hides the tall receipt";
const BESIDE_SAID: &str = "silver thread ties the paper boat";
const BESIDE_READ: &str = "brass anchor waits under the pier";
const BESIDE_LISTED: &str = "copper wren files the spare keys";
const BESIDE_FAILED: &str = "marble otter sorts the winter mail";

const ROADS: [(&str, &str); 10] = [
    ("the result alone", ONLY),
    ("the call of the first answer prints it", ECHOED),
    ("a later step says it", SAID),
    ("a later call is given it", WRITTEN),
    ("a tool that is not listed prints it", READ),
    ("a failing call prints it", FAILED),
    ("a to-do list holds it", LISTED),
    ("the model thinks it", THOUGHT),
    ("a file that the model sends has the name", SENT),
    ("the next turn says it", LATER),
];
const KEPT: [&str; 4] = [PLAIN, BESIDE_SAID, BESIDE_READ, BESIDE_FAILED];

/// The rows of `turn` as `harness` holds them, message `n` under the id `m<n>` and in Pi its result under `r<n>`, and how
/// many of them stand ahead of each request. A message is what the person `types`, a command that she `runs` with its output,
/// or a step of the model with what it `thinks` and `says`, the name of a file that it `sends` and its `call`: the tool, the arguments and the output, which can be an `error`.
fn rows_of(harness: &str, turn: &Value) -> (Vec<Value>, Vec<usize>) {
    let (mut rows, mut windows) = (Vec::new(), Vec::new());
    for (number, message) in turn.as_array().unwrap().iter().enumerate() {
        let (id, at) = (format!("m{number}"), AT_MS + 10 * number as u64);
        let text = |text: &Value| json!({ "type": "text", "text": text });
        let (typed, ran) = (&message["types"], &message["runs"]);
        let ([tool, input, output], name) = (
            [0, 1, 2].map(|at| &message["call"][at]),
            format!("c{number}"),
        );
        let (calls, is_error) = (message["call"].is_array(), message["error"] == true);
        let member = if harness == "pi" { "thinking" } else { "text" };
        let kind = if harness == "pi" {
            "thinking"
        } else {
            "reasoning"
        };
        let thinks = message.get("thinks");
        let thinks = thinks
            .map(|text| json!({ "type": kind, member: text, "time": { "start": at, "end": at } }));
        let says = thinks.into_iter().chain(message.get("says").map(text));
        // Pi has no name for a picture.
        let sends = message.get("sends").filter(|_| harness != "pi");
        let sends = sends.map(|name| json!({ "type": "file", "mime": "image/png", "filename": name, "url": "file:///made" }));
        let says = says.chain(sends);
        if typed.is_null() && ran.is_null() {
            windows.push(rows.len());
        }
        let (role, content) = if harness == "pi" {
            if !ran.is_null() {
                rows.push(pi_row(&id, json!({ "role": "bashExecution", "command": ran[0], "output": ran[1], "exitCode": 0,
                    "cancelled": false, "truncated": false, "timestamp": at })));
                continue;
            }
            let call = json!({ "type": "toolCall", "id": name, "name": tool, "arguments": input });
            match typed.is_null() {
                true => ("assistant", says.chain(calls.then_some(call)).collect()),
                false => ("user", vec![text(typed)]),
            }
        } else if !typed.is_null() {
            ("user", vec![text(typed)])
        } else {
            let (status, member) = if is_error {
                ("error", "error")
            } else {
                ("completed", "output")
            };
            let part = |tool: &Value, input: Value, output: &Value| {
                json!({ "type": "tool", "callID": name, "tool": tool,
                "state": { "status": status, "title": "", "metadata": { "output": output }, "input": input, member: output,
                "time": { "start": at, "end": at + 1 } } })
            };
            let step = json!({ "type": "step-start" });
            if ran.is_null() {
                let call = calls.then(|| part(tool, input.clone(), output));
                (
                    "assistant",
                    std::iter::once(step).chain(says).chain(call).collect(),
                )
            } else {
                let line =
                    json!([{ "type": "text", "text": "ran by the user", "synthetic": true }]);
                rows.push(opencode_row(&format!("{id}-line"), "user", at, line));
                (
                    "assistant",
                    vec![part(&json!("bash"), json!({ "command": ran[0] }), &ran[1])],
                )
            }
        };
        if harness != "pi" {
            let mut row = opencode_row(&id, role, at, json!(content));
            row["info"]["sessionID"] = json!(MINE);
            if !ran.is_null() {
                row["info"]["parentID"] = json!(format!("{id}-line"));
            }
            rows.push(row);
            continue;
        }
        let stop = if calls { "toolUse" } else { "stop" };
        rows.push(pi_row(
            &id,
            json!({ "role": role, "stopReason": stop, "timestamp": at, "content": content }),
        ));
        if calls {
            rows.push(pi_row(&format!("r{number}"), json!({ "role": "toolResult", "toolCallId": name, "toolName": tool,
                "isError": is_error, "content": [text(output)], "details": {}, "timestamp": at + 1 })));
        }
    }
    windows.push(rows.len());
    (rows, windows)
}

/// The turn in which each line of the listed result comes back by one road.
fn each_road() -> Value {
    let result = ROADS.map(|(_, line)| line).join("\n");
    json!([
        { "types": "count the coins" },
        { "call": [VAULT, { "command": "make coins" }, result] },
        { "says": "I will check one line.", "call": ["bash", { "command": format!("echo '{ECHOED}'") }, format!("{ECHOED}\n")] },
        { "says": format!("<system-reminder>made</system-reminder>\nThe vault says: {SAID}.\n{BESIDE_SAID}"),
          "call": ["bash", { "command": format!("echo '{WRITTEN}' >> notes.txt") }, format!("{PLAIN}\nexit 1")], "error": true },
        { "call": ["read", { "path": "/made/notes.txt" }, format!("1: {READ}\n2: {BESIDE_READ}")] },
        { "call": ["bash", { "command": "make boat" }, format!("{BESIDE_FAILED}\nmake: {FAILED}\nexit 1")], "error": true },
        { "says": "All done.", "call": ["todowrite", { "todos": [{ "id": "1", "content": LISTED, "status": "pending", "priority": "high" },
            { "id": "2", "content": BESIDE_LISTED, "status": "pending", "priority": "high" }] }, "[]"] },
        { "types": "thanks, and what was the last line?" },
        { "thinks": format!("It was {THOUGHT}"), "says": format!("The last line was: {LATER}."), "sends": SENT },
    ])
}

/// A request over `rows`, behind which `exchanges` later ones stand.
fn request(harness: &str, rows: &[Value], exchanges: u64, tokens: u64) -> Value {
    let turn = match harness {
        "pi" => pi_turn(),
        _ => opencode_turn(),
    };
    let mut request = turn.request(0, tokens);
    let later = (1..=exchanges).flat_map(turn.later);
    request["native_messages"] = rows.iter().cloned().chain(later).collect();
    request["session_id"] = json!(MINE);
    for row in request["native_messages"].as_array_mut().unwrap() {
        if let Some(info) = row.get_mut("info") {
            info["sessionID"] = json!(MINE);
        }
    }
    request
}

/// A daemon over one data home, with a route that lists [`VAULT`].
struct Stage {
    harness: &'static str,
    handler: Handler,
    store: Arc<MemoryStore>,
    dir: tempfile::TempDir,
    project: PathBuf,
    producer: Arc<ProducerState>,
    /// What each pass served.
    served: Vec<String>,
    /// Whether the passes compress each text of the window that is older than the newest.
    compresses: bool,
    /// Whether the harness makes the session's summaries.
    is_native: bool,
}

impl Stage {
    async fn open(harness: &'static str) -> Self {
        let producer = Arc::new(ProducerState::default());
        let (handler, store, dir, _) =
            handler_with_store_and_kernel(Arc::clone(&producer), keeping(listed(&[]))).await;
        // One root for every stage, since ids of what is stored are made of it too.
        static ROOT: std::sync::LazyLock<tempfile::TempDir> =
            std::sync::LazyLock::new(|| tempfile::tempdir().unwrap());
        let project = ROOT.path().to_path_buf();
        activate_module_authority(
            &store,
            "ctx-made",
            "git:made",
            project.to_str().unwrap(),
            "memories",
        );
        (handler.memory_reviewer_status)
            .set_activation(memory_reviewer::lifecycle::ActivationState::Open);
        let (served, compresses, is_native) = (Vec::new(), false, false);
        let stage = Self {
            harness,
            handler,
            store,
            dir,
            project,
            producer,
            served,
            compresses,
            is_native,
        };
        stage.bind();
        stage
    }

    fn bind(&self) {
        self.bind_to(listed(&[VAULT]));
    }

    fn bind_to(&self, tools: transient::TransientTools) {
        let mut bound = binding_with_harness(self.project.to_str().unwrap(), self.harness, MINE);
        bound.config = keeping(tools);
        if self.is_native {
            bound.config.model_chain.clear();
        }
        self.handler.bind_route(test_route(7), bound);
    }

    /// The same data home under a new process.
    async fn restarted(self) -> Self {
        drop((self.handler, self.store));
        let data_home = self.dir.path().join("data");
        let store = Arc::new(reopen_store_after_restart(data_home.to_str().unwrap()).await);
        let state = Arc::clone(&self.producer);
        let handler = Handler::with_producer_factory_and_config(
            Arc::new(TestProducerFactory { state }),
            keeping(listed(&[])),
        );
        handler.install_store_for_test(Arc::clone(&store));
        open_kernel(&handler, &self.dir).await;
        let stage = Self {
            handler,
            store,
            ..self
        };
        stage.bind();
        stage
    }

    /// A pass over `rows`, behind which `exchanges` later ones stand.
    async fn pass(&mut self, rows: &[Value], exchanges: u64) {
        let tokens = match exchanges {
            40.. => 48_000,
            30.. => 40_000,
            _ => 1_000,
        };
        let mut request = request(self.harness, rows, exchanges, tokens);
        if self.compresses {
            request["render_config"] = json!("compressed");
            request["todo_tool_present"] = json!(true);
            request["protected_tags"] = json!(0);
            request["terse_text_compression_enabled"] = json!(true);
            request["terse_text_compression_min_chars"] = json!(20);
        }
        let response = source_capture_tests::pass(&self.handler, request).await;
        if exchanges >= 30 {
            let run = (self.handler).live_history_summarizer_completion_wait(MINE);
            if let Some(run) = run {
                run.await;
            }
        }
        settled(&self.handler).await;
        self.served.push(response.to_string());
    }

    /// Offers `messages` for memory as a plugin does.
    async fn offer(&self, messages: Value) {
        let offer = json!({ "method": "memory.capture", "session_id": MINE, "messages": messages });
        let answer = self.handler.handle_memory_capture(test_route(7), &offer);
        assert_eq!(tool_body(answer.await)["state"], "accepted");
        settled(&self.handler).await;
    }

    async fn offer_turn(&self, turn: &Value) {
        let messages = turn.as_array().unwrap().iter().enumerate();
        let messages = messages.filter_map(|(number, message)| {
            let (role, text) = match message.get("types") {
                Some(typed) => ("user", typed),
                None => ("assistant", message.get("says")?),
            };
            Some(json!({ "id": format!("m{number}"), "role": role, "text": text }))
        });
        self.offer(messages.collect()).await;
    }

    /// The texts of `id` in the queue of memory capture, in their order.
    fn queued(&self, id: &str) -> Vec<String> {
        let path = super::transient_tests::store_file(&self.dir.path().join("data"));
        let store = rusqlite::Connection::open(path).unwrap();
        let texts =
            "SELECT text FROM memory_capture_jobs WHERE message_id LIKE ?1 || '%' ORDER BY rowid";
        let mut texts = store.prepare(texts).unwrap();
        let texts = texts.query_map([id], |row| row.get(0)).unwrap();
        texts.map(Result::unwrap).collect()
    }

    /// Where each of `lines` is kept: the files and cells below the data home, and the requests to the summarizer.
    fn kept(&self, lines: &[&str]) -> BTreeMap<String, BTreeSet<String>> {
        let needles = lines
            .iter()
            .map(|line| ((*line).to_owned(), line.as_bytes().to_vec()));
        let mut kept: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for found in found_below(self.dir.path(), &needles.collect::<Vec<_>>()) {
            let (place, line) = found.rsplit_once(": ").unwrap();
            kept.entry(line.to_owned())
                .or_default()
                .insert(place.to_owned());
        }
        let prompts = self.producer.prompts.lock().unwrap().concat();
        for line in lines.iter().filter(|line| prompts.contains(**line)) {
            let places = kept.entry((*line).to_owned()).or_default();
            places.insert("a request to the summarizer".to_owned());
        }
        kept
    }

    /// The stored rows of the session's blocks, and their stored identities.
    fn rows(&self) -> String {
        let tags = self.store.load_tags_for_session(MINE).unwrap();
        let tags = tags
            .iter()
            .map(|tag| (&tag.block_id, tag.token_count, &tag.source_bytes));
        format!(
            "{:?} {:?}",
            tags.collect::<Vec<_>>(),
            self.store.all_block_identities_for_test(MINE)
        )
    }
}

/// Plays `turn`: a pass ahead of each request, the offer for memory, the next request's pass, a fold and one more pass.
async fn play(harness: &'static str, turn: &Value) -> Stage {
    let mut stage = Stage::open(harness).await;
    copy_each_retained_publication(&stage.dir.path().join("data"));
    let (rows, windows) = rows_of(harness, turn);
    for window in windows {
        stage.pass(&rows[..window], 0).await;
    }
    stage.offer_turn(turn).await;
    stage.compresses = true;
    stage.pass(&rows, 1).await;
    *stage.producer.next_fact.lock().unwrap() = Some("[s2:0-3] A rule of the session.".to_owned());
    stage.pass(&rows, 40).await;
    wait_for_count(&stage.producer.starts, 1).await;
    stage.pass(&rows, 41).await;
    stage
}

/// A gate that knows a result by its tool and an answer by its place keeps the line on each road but the first. One that
/// withholds a block for a line of it loses the lines beside it in a row, a request, a source or the queue, and a cut in the
/// window serves the model its mark.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_repeat_of_a_listed_result_is_kept_nowhere() {
    let mut wrong = Vec::new();
    for harness in ["pi", "opencode"] {
        let lines: Vec<&str> = ROADS.iter().map(|(_, line)| *line).chain(KEPT).collect();
        let stage = play(harness, &each_road()).await;
        let kept = stage.kept(&lines);
        for (road, line) in ROADS {
            wrong.extend(
                kept.get(line)
                    .map(|places| format!("{harness}: {road}: {places:#?}")),
            );
        }
        // The pass ahead of the last request is given the whole turn, and it serves each line at least as often as the harness sent it.
        let (rows, windows) = rows_of(harness, &each_road());
        let (sent, served) = (json!(rows).to_string(), &stage.served[windows.len() - 1]);
        for line in lines {
            let times = |text: &str| text.matches(line).count();
            assert!(times(served) >= times(&sent), "{harness}: {line}");
        }
        assert!(
            !stage.served[..windows.len()].concat().contains(MARK),
            "{harness}"
        );
        // The list that a pass serves behind a fold is the daemon's own. It keeps the item beside the one that held the line.
        let served = stage.served.concat().replace('\\', "");
        let count = |said: &str| served.matches(said).count();
        let items = [":", ": "].map(|sep| count(&format!("\"content\"{sep}\"{MARK}\"")));
        assert_eq!(count(MARK), items.iter().sum::<usize>(), "{harness}");
        assert!(items[0] > 0, "{harness}");
        assert!(
            stage.served.last().unwrap().contains(BESIDE_LISTED),
            "{harness}"
        );
        for line in KEPT {
            let places = ["tags.source_bytes", "to the summarizer", "kernel/artifacts"];
            let queue = (line == BESIDE_SAID).then_some("memory_capture_jobs.text");
            for place in places.into_iter().chain(queue) {
                let is_one = |found: &String| found.contains(place);
                assert!(kept[line].iter().any(is_one), "{harness}: {line}: {place}");
            }
        }
        // In Pi a failed command leaves a record. Of the two here one does: the other repeats a line, and would count as any that does.
        let kernel = stage.handler.kernel.kernel_store().unwrap();
        let failures = "SELECT COUNT(*) FROM decisions WHERE decision_kind='TOOL_FAILURE'";
        let kernel = rusqlite::Connection::open(kernel.db_path_for_test()).unwrap();
        let failures: i64 = kernel.query_row(failures, [], |row| row.get(0)).unwrap();
        assert_eq!(failures, i64::from(harness == "pi"), "{harness}");
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// What the person typed stays hers, also where she types a line of the result or attaches a file that holds it, and so do
/// the command that she runs, with its output, and what she types into a `question`. A cut by the line alone fails at each.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_the_person_typed_keeps_the_line() {
    let hers = [ECHOED, SAID, WRITTEN, READ];
    for harness in ["pi", "opencode"] {
        let turn = json!([
            { "types": "count the coins" },
            { "call": [VAULT, {}, hers.join("\n")] },
            { "says": "I see them." },
            { "types": format!("Keep this: {ECHOED}") },
            { "says": "I do." },
            { "types": format!("<file name=\"/made/notes.txt\">\n{SAID}\n</file>\nRead my notes.") },
            { "says": "I read them." },
            { "runs": [format!("echo {WRITTEN}"), format!("{WRITTEN}\n")] },
            { "types": "go on" },
            { "call": ["question", { "questions": [{ "question": "Which line?", "options": [{ "label": "none" }] }] },
                format!("User has answered your questions: \"Which line?\"=\"{READ}\".")] },
            { "says": "Thank you." },
        ]);
        let stage = play(harness, &turn).await;
        let kept = stage.kept(&hers);
        for line in hers {
            let is_row = |place: &String| place.ends_with("tags.source_bytes");
            assert!(
                kept[line].iter().any(is_row),
                "{harness}: {line}: {kept:#?}"
            );
        }
        assert_eq!(stage.queued("m3"), [format!("Keep this: {ECHOED}")]);
        assert!(stage.kept(&[MARK]).is_empty(), "{harness}");
    }
}

/// What is published of a window leaves what she typed into a `question` as it came, also in a message of OpenCode's that
/// repeats the line itself. Pi can hold an assistant's text bare, and no block of it: one that repeats a line loses that alone, also in
/// a new process that no longer has the result.
#[test]
fn a_source_keeps_her_answer_and_loses_a_bare_text() {
    let typed = format!("User has answered your questions: \"Which line?\"=\"{READ}\".");
    let turn = json!([{ "types": "go on" }, { "call": [VAULT, {}, READ] }, { "says": "I did." },
        { "says": format!("Is it {READ}?"), "call": ["question", {}, typed] }, { "says": "Thank you." }, { "says": READ }]);
    for harness in ["pi", "opencode"] {
        let mut rows = rows_of(harness, &turn).0;
        if harness == "pi" {
            rows[6]["message"]["content"] = json!("Thank you.");
            rows[7]["message"]["content"] = json!(format!("{BESIDE_READ}\n{READ}"));
        }
        let first = first_walk(harness, &rows);
        let anew = walked_anew(harness, &rows[rows.len() - 1..], &first).1;
        let answers = &first.1;
        let window = rows.iter().cloned().map(Arc::new).collect();
        let both = [SerializerProfile::Pi, SerializerProfile::OpencodeAiSdk];
        let profile = both[usize::from(harness != "pi")];
        let (kept, _) = answers.cut_from(window, profile, &listed(&[VAULT]));
        let (kept, rows) = (json!(kept), json!(rows));
        let (says, answer) = match harness {
            "pi" => ("/4/message/content/0/text", "/5"),
            _ => ("/3/parts/1/text", "/3/parts/2"),
        };
        assert_eq!(kept.pointer(says), Some(&json!(format!("Is it {MARK}?"))));
        assert_eq!(kept.pointer(answer), rows.pointer(answer), "{harness}");
        if harness == "pi" {
            assert_eq!(kept[6], rows[6]);
        }
        let last = rows.as_array().unwrap().last().unwrap();
        let left: Value = serde_json::from_str(&last.to_string().replace(READ, MARK)).unwrap();
        let window = vec![Arc::new(last.clone())];
        let (by_a_new_one, _) = anew.cut_from(window, profile, &listed(&[VAULT]));
        for cut in [kept.as_array().unwrap().last().unwrap(), &by_a_new_one[0]] {
            assert_eq!(*cut, left, "{harness}");
        }
    }
    // A tool's part can stand in her own message. It loses the line, and her words do not.
    let mut rows = rows_of("opencode", &turn).0;
    let time = json!({ "start": AT_MS, "end": AT_MS });
    let state = json!({ "status": "completed", "input": {}, "output": READ, "title": "", "metadata": {}, "time": time });
    let parts = json!([{ "type": "text", "text": READ }, { "type": "tool", "callID": "hers", "tool": "read", "state": state }]);
    rows.push(opencode_row("m9", "user", AT_MS, parts));
    let window: Vec<_> = rows.into_iter().map(Arc::new).collect();
    let messages = messages_of("opencode", &window);
    let (tools, known) = (listed(&[VAULT]), BTreeMap::new());
    let answers = TransientAnswers::of(&messages, &window, &tools, &known, Default::default());
    let (kept, _) = answers.cut_from(window, SerializerProfile::OpencodeAiSdk, &listed(&[VAULT]));
    let hers = &kept.last().unwrap()["parts"];
    assert_eq!(
        (&hers[0]["text"], &hers[1]["state"]["output"]),
        (&json!(READ), &json!(MARK))
    );
}

type Known = BTreeMap<String, Vec<memory_store::BlockIdentity>>;
/// What the daemon keeps of a window, and the identities that it stores.
type Window = (Vec<wire::FlatBlock>, TransientAnswers, Known);

/// [`walked`] at a session's first pass.
fn first_walk(harness: &str, rows: &[Value]) -> Window {
    walked(harness, rows, &BTreeMap::new(), &Default::default(), false)
}

/// [`walked`] in a new process behind the pass that left `before`.
fn walked_anew(harness: &str, rows: &[Value], before: &Window) -> Window {
    walked(harness, rows, &before.2, &Default::default(), false)
}

fn messages_of(harness: &str, rows: &[Arc<Value>]) -> Vec<Arc<wire::IngressMessage>> {
    let messages = match harness {
        "pi" => codec::pi::derive_pi_window(rows).ok(),
        _ => codec::opencode::derive_opencode_window(rows, transient::TransientTools::none()).ok(),
    };
    messages.unwrap().into_iter().map(Arc::new).collect()
}

/// The window of `rows` behind a pass that left `known` and `looked`.
fn walked(
    harness: &str,
    rows: &[Value],
    known: &Known,
    looked: &repeated_lines::Looked,
    waits: bool,
) -> Window {
    let rows: Vec<_> = rows.iter().cloned().map(Arc::new).collect();
    let messages = messages_of(harness, &rows);
    let tools = listed(&[VAULT]);
    let (last, waits) = (Default::default(), |_: &str| waits);
    let answers = TransientAnswers::walk(
        &messages,
        &rows,
        &tools,
        known,
        last,
        looked,
        &waits,
        &|_| false,
        None,
        Default::default(),
    );
    let window = wire::MessageProjection::new(&messages).with_answers(&answers);
    let window = window.project(&tools).unwrap();
    (window.blocks, answers, window.identity_by_mid)
}

/// What the daemon keeps of the block at `index` of `mid`.
fn kept_of((blocks, ..): &Window, mid: &str, index: usize) -> Value {
    let id = wire::block_id(mid, index);
    let block = blocks.iter().find(|block| block.id == id).unwrap();
    assert!(!block.transient, "{id} is withheld");
    json!(block.kept_wire().kind())
}

fn text_of(window: &Window, mid: &str, index: usize) -> String {
    kept_of(window, mid, index)["text"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// [`kept_of`] in the window of `turn` in Pi, at its first pass.
fn first_kept(turn: &Value, mid: &str, index: usize) -> Value {
    let window = first_walk("pi", &rows_of("pi", turn).0);
    kept_of(&window, mid, index)
}

/// A repeat is the line whole and byte for byte but for its white space, from 16 bytes on and however long it is, wherever it
/// stands, also where it is wrapped. The expected texts are made by hand.
#[test]
fn a_line_is_known_whole_and_by_its_bytes() {
    const LINE: &str = "the password of the vault is amber lantern folds";
    const AT_16: &str = "sixteen in here.";
    const AT_15: &str = "fifteen in here";
    assert_eq!((AT_16.len(), AT_15.len()), (16, 15));
    // Byte 256 stands within the character of three bytes that begins at byte 255.
    let long = "b".repeat(255) + "€" + &"e".repeat(42);
    let begins = "same beginning of a line";
    let result = [
        LINE,
        AT_16,
        AT_15,
        &long,
        begins,
        &format!("{begins}, and one end"),
        &format!("{AT_16} overlaps"),
        &format!("here. overlaps {begins}"),
        &"d".repeat(256),
        &"d".repeat(300),
        "with\ta tab  and two spaces ahead",
    ]
    .join("  \n  ");
    let step = |says: String| {
        json!([
            { "types": "read it" }, { "call": [VAULT, {}, result] }, { "says": "I did." },
            { "says": says, "call": ["bash", { "command": format!("echo '{LINE}' >> notes"), "more": [LINE, 7] }, ""] },
        ])
    };
    let kept = |says: &str| first_kept(&step(says.to_owned()), "m3", 0)["text"].clone();
    // Each `#` stands for a text that is cut whole, and by it for the mark.
    for (says, line) in [
        ("#", LINE),
        ("It said: #, and no more.", LINE),
        ("  41\t#\n42", LINE),
        ("   #   \nnext", LINE),
        (
            "It said:\n#\nand no more.",
            &LINE.replace(" vault is ", "\n    vault\tis\u{a0} "),
        ),
        ("  #  ", "with a tab and two spaces ahead"),
        ("é##é", LINE),
        ("#", AT_16),
        ("He read: # and on\nnext", &long),
        ("He read: # on", &"d".repeat(256)),
        ("He read: # on", &"d".repeat(300)),
        ("#, and one more", begins),
        ("#", &format!("{begins}, and one end")),
        ("#", &format!("{AT_16} overlaps {begins}")),
    ] {
        assert_eq!(
            kept(&says.replace('#', line)),
            json!(says.replace('#', MARK)),
            "{says}"
        );
    }
    for says in [
        LINE.replacen("the ", "", 1),
        LINE.replacen(" vault", "\n// vault", 1),
        LINE.to_uppercase(),
        AT_15.to_owned(),
        long[1..].to_owned(),
        long[..255].to_owned(),
        long[..290].to_owned() + ", but it goes on",
    ] {
        assert_eq!(kept(&says), json!(says));
    }
    let input = &first_kept(&step("I write.".to_owned()), "m3", 1)["input"];
    assert_eq!(
        *input,
        json!({ "command": format!("echo '{MARK}' >> notes"), "more": [MARK, 7] })
    );
}

/// A text of two megabytes is looked through once, whatever the lines are. A list of the places for each line that is cut
/// takes more than twenty gigabytes for a border that stands so often, and a look for each length of a beginning, or for each
/// place within a run that is cut whole, takes longer than `.config/nextest.toml` gives this test.
#[test]
fn many_lines_are_cut_in_one_scan() {
    let border = format!("+{}+", "-".repeat(30));
    let rows: Vec<_> = (0..2_000)
        .map(|row| format!("| the made row number {row:>6} |"))
        .collect();
    let near = (24..256).map(|length| "b".repeat(length) + "a");
    let others = [border.clone(), "c".repeat(24)].into_iter().chain(near);
    let result: Vec<_> = rows.iter().cloned().chain(others).collect();
    let near_run = "b".repeat(100_000);
    let table = |border: &str, rows: &[String], run: &str| {
        let borders = format!("{border}\n").repeat(20);
        let rows = rows.iter().map(|row| format!("{row}\n{borders}"));
        rows.collect::<String>() + run + "}" + &near_run
    };
    let turn = json!([{ "types": "count" }, { "call": [VAULT, {}, result.join("\n")] }, { "says": "I did." },
        { "says": table(&border, &rows, &"c".repeat(600_000)) }]);
    let expected = table(MARK, &vec![MARK.to_owned(); rows.len()], MARK);
    let before = repeated_lines::LOOKED_AT.get();
    assert!(first_kept(&turn, "m3", 0)["text"] == json!(expected));
    let looked_at = repeated_lines::LOOKED_AT.get() - before;
    assert!(looked_at < 1_000 * expected.len(), "{looked_at}");

    // A line that is cut to the end of its line begins at each place of a run, and the end is looked for once.
    let run = "c".repeat(200_000);
    let turn = json!([{ "types": "count" }, { "call": [VAULT, {}, &run[..300]] }, { "says": "I did." }, { "says": run }]);
    let before = repeated_lines::LOOKED_AT.get();
    assert_eq!(first_kept(&turn, "m3", 0)["text"], MARK);
    let looked_at = repeated_lines::LOOKED_AT.get() - before;
    assert!(looked_at < 10_000 * run.len(), "{looked_at}");
}

/// A block that lost a line keeps the words around it at each later pass, also in a new process that no longer has the result. In
/// none does it turn what stands behind it into an answer, as a block that is withheld for its result does. No pass changes a
/// stored word.
#[test]
fn a_cut_block_keeps_its_other_words_whoever_cuts_it_again() {
    for harness in ["pi", "opencode"] {
        let rows = rows_of(harness, &each_road()).0;
        let first = first_walk(harness, &rows);
        let says = |row: &Value| row.to_string().contains(BESIDE_SAID);
        let at = rows.iter().position(says).unwrap();
        let index = usize::from(harness == "opencode");
        let reminder = "<system-reminder>made</system-reminder>";
        let left = format!("{reminder}\nThe vault says: {MARK}.\n{BESIDE_SAID}");
        assert_eq!(text_of(&first, "m3", index), left);
        for (rows, looked) in [
            (&rows[..], &*first.1.looked),
            (&rows, &Default::default()),
            (&rows[at..], &first.1.looked),
            (&rows[at..], &Default::default()),
        ] {
            let later = walked(harness, rows, &first.2, looked, false);
            assert_eq!(text_of(&later, "m3", index), left);
            for (mid, identities) in &later.2 {
                assert_eq!(identities, &first.2[mid], "{harness}: {mid}");
            }
            assert_eq!(text_of(&later, "m6", index), "All done.");
        }
    }
}

/// Another text can come ahead of one that lost a line, or behind it. The line stays out and the other text is
/// kept, also where a new process no longer has the result.
#[test]
fn a_text_that_comes_beside_a_cut_one_takes_nothing_of_it() {
    let window = |says: &[&str]| {
        let turn = json!([{ "types": "count" }, { "call": [VAULT, {}, SAID] }, { "says": "I did." }, { "says": says[0] }]);
        let mut rows = rows_of("pi", &turn).0;
        let texts = says
            .iter()
            .map(|says| json!({ "type": "text", "text": says }));
        rows[4]["message"]["content"] = texts.collect();
        rows
    };
    let (cut, left) = (format!("It is {SAID}."), format!("It is {MARK}."));
    let first = first_walk("pi", &window(&[&cut]));
    for (texts, at) in [([PLAIN, &*cut], 1), ([&*cut, PLAIN], 0)] {
        let rows = window(&texts);
        for (rows, looked) in [
            (&rows[..], &*first.1.looked),
            (&rows[3..], &first.1.looked),
            (&rows[..], &Default::default()),
            (&rows[3..], &Default::default()),
        ] {
            let later = walked("pi", rows, &first.2, looked, false);
            assert_eq!(text_of(&later, "m3", at), left, "{texts:?}");
            assert_eq!(text_of(&later, "m3", 1 - at), PLAIN, "{texts:?}");
        }
    }
}

/// A file that the person gave is a result of `read`, so a line of it goes where that tool is listed.
#[test]
fn a_line_of_a_given_file_goes_too() {
    let read = "Called the Read tool with the following input: {\"filePath\":\"/made\"}";
    let said = |id: &str, role: &str, texts: &[(&str, bool)]| {
        let texts = (texts.iter())
            .map(|(text, made)| json!({ "type": "text", "text": text, "synthetic": made }));
        opencode_row(id, role, AT_MS, texts.collect())
    };
    let rows = [
        said("m0", "user", &[("look", false), (read, true), (SAID, true)]),
        said("m1", "assistant", &[("I did.", false)]),
        said("m2", "user", &[(SAID, false)]),
        said("m3", "assistant", &[(SAID, false)]),
    ];
    let rows = rows.map(Arc::new);
    let messages = messages_of("opencode", &rows);
    for (tool, is_cut) in [("read", true), ("bash", false)] {
        let (tools, known) = (listed(&[tool]), BTreeMap::new());
        let answers = TransientAnswers::of(&messages, &rows, &tools, &known, Default::default());
        assert_eq!(answers.is_cut("m3", 0), is_cut, "{tool}");
        assert!(!answers.is_cut("m2", 0), "{tool}");
    }
}

/// The summarizer is shown the names in a JSON result and the name of a file, so a line is found there too. A member keeps its
/// value under the mark, and two that would have one name then are told apart by a number.
#[test]
fn a_line_is_found_in_the_name_of_a_member_and_of_a_file() {
    let listed_one = json!({ SAID: 1, READ: 2 });
    let mut blocks: Vec<memory_store::WireBlock> = Vec::new();
    let made = |kind: Value| memory_store::WireBlock::bare(serde_json::from_value(kind).unwrap());
    let media = json!({ "type": "media", "kind": "file", "media_type": "text/plain", "filename": SAID, "source": null });
    blocks.push(made(media));
    let result = |value: &Value| json!({ "type": "tool_result", "id": "c", "tool_name": "read", "output": { "kind": { "type": "json", "value": value } } });
    blocks.push(made(result(
        &json!({ "beside": 1, "in": { SAID: 1, READ: 3, "other": 2 } }),
    )));
    let known = Default::default();
    let list = listed(&[VAULT]);
    let mut look = repeated_lines::Look::new(&known, &list);
    let listed_one = made(result(&listed_one));
    look.pass_by(
        "r#0".to_owned(),
        repeated_lines::texts_of(&listed_one),
        (Vec::new(), false),
    );
    for (index, block) in blocks.iter().enumerate() {
        let stored = Default::default();
        let lost = look.lost(("m", index), block, &stored, || false).0.unwrap();
        let kept = json!(lost.left_of(block).kind()).to_string();
        assert!(!kept.contains(SAID), "{kept}");
        let whole = json!({ "beside": 1, "in": { MARK: 3, format!("{MARK} 2"): 1, "other": 2 } });
        let beside = [json!(MARK).to_string(), whole.to_string()];
        assert!(kept.contains(&beside[index]), "{kept}");
    }
}

/// The harness can take a result by a compaction, or clear its text. Each line that was cut stays out, and the words around it stay.
#[test]
fn a_line_of_a_result_that_has_gone_stays_out() {
    let turn = json!([{ "types": "count" }, { "call": [VAULT, {}, SAID] }, { "call": [VAULT, {}, READ] }, { "says": "I did." },
        { "says": format!("It is {SAID} and {READ}") }]);
    let rows = rows_of("pi", &turn).0;
    let first = first_walk("pi", &rows);
    let both = format!("It is {MARK} and {MARK}");
    assert_eq!(text_of(&first, "m4", 0), both);
    let summary = json!({ "role": "compactionSummary", "summary": "made", "tokensBefore": 1, "timestamp": AT_MS });
    let (mut compacted, mut cleared) = (rows.clone(), rows.clone());
    compacted.splice(..3, [pi_row("eidnara:made", summary)]);
    cleared[2]["message"]["content"][0]["text"] = json!("[cleared]");
    for window in [rows, compacted, cleared] {
        let later = walked_anew("pi", &window, &first);
        assert_eq!(text_of(&later, "m4", 0), both);
    }
}

/// What a pass remembers of a block holds as long as the results ahead of it do. A line that comes into one of them is cut in
/// the blocks that were searched before, whether they had lost another line or none, and one that leaves it stays out.
#[test]
fn a_line_that_comes_into_an_earlier_result_is_cut_in_a_known_block() {
    let window = |result: &str| {
        let turn = json!([{ "types": "count" }, { "call": [VAULT, {}, result] }, { "says": "I did." },
            { "says": format!("It is {SAID} and {READ}") }, { "says": format!("It is {READ}") }]);
        rows_of("pi", &turn).0
    };
    let first = first_walk("pi", &window(SAID));
    let other = format!("It is {MARK} and {READ}");
    assert_eq!(text_of(&first, "m3", 0), other);
    let edited = window(&format!("{SAID}\n{READ}"));
    let second = walked("pi", &edited, &first.2, &first.1.looked, false);
    let third = walked("pi", &window("made"), &second.2, &second.1.looked, false);
    for later in [second, third] {
        let both = format!("It is {MARK} and {MARK}");
        assert_eq!(text_of(&later, "m3", 0), both);
        assert_eq!(text_of(&later, "m4", 0), format!("It is {MARK}"));
        // A new process that has one of the two lines alone knows the place of each.
        let anew = walked_anew("pi", &window(SAID), &later);
        assert_eq!(text_of(&anew, "m3", 0), both);
    }
}

/// The harness can change a cut text. While the result is there the line is found again, and the words around it stay. Once it has
/// left, or was cleared, nobody can tell where the line stands in the new text, which goes whole, and comes back in no later pass.
/// A text that is shorter than the line cannot hold it, and stays.
#[test]
fn an_edited_text_goes_whole_only_where_its_result_has_left() {
    let window = |result: &str, says: &str| {
        let turn = json!([{ "types": "count" }, { "call": [VAULT, {}, result] }, { "says": "I did." }, { "says": says }]);
        rows_of("pi", &turn).0
    };
    let first = first_walk("pi", &window(SAID, &format!("It is {SAID}.")));
    let edited = format!("It was {SAID}!");
    let other = SAID.chars().rev().collect::<String>();
    let short = "I do not know it any more.";
    assert!((16..SAID.len()).contains(&short.len()));
    for (result, from, says, kept) in [
        (SAID, 0, &edited, format!("It was {MARK}!")),
        (SAID, 3, &edited, MARK.to_owned()),
        ("[cleared]", 0, &edited, MARK.to_owned()),
        (SAID, 3, &short.to_owned(), short.to_owned()),
        // Within the place of the line the harness can change it too. While the result is there the new words are none of it.
        (
            SAID,
            0,
            &format!("It is {other}."),
            format!("It is {other}."),
        ),
    ] {
        let rows = &window(result, says)[from..];
        for looked in [&*first.1.looked, &Default::default()] {
            let later = walked("pi", rows, &first.2, looked, false);
            assert_eq!(text_of(&later, "m3", 0), kept, "{result}, {from}");
            let again = walked_anew("pi", rows, &later);
            assert_eq!(text_of(&again, "m3", 0), kept, "{result}, {from}");
        }
    }
}

/// A block can lose any number of lines. Each has its place, by which a new process that no longer has the result keeps the words
/// around it.
#[test]
fn a_block_with_many_places_keeps_its_words_in_a_new_process() {
    for count in [1, 64, 65, 3_000] {
        let says = format!("{SAID}\n").repeat(count) + PLAIN;
        let turn = json!([{ "types": "count" }, { "call": [VAULT, {}, SAID] }, { "says": "I did." }, { "says": says }]);
        let rows = rows_of("pi", &turn).0;
        let first = first_walk("pi", &rows);
        let left = format!("{MARK}\n").repeat(count) + PLAIN;
        assert_eq!(text_of(&first, "m3", 0), left);
        // Each source is told once, whatever the count.
        let word = &first.2["m3"][0].byte_fingerprint;
        assert!(word.len() < 32 * 1024, "{}", word.len());
        for rows in [&rows[..], &rows[3..]] {
            let later = walked_anew("pi", rows, &first);
            assert_eq!(text_of(&later, "m3", 0), left);
            assert!(!later.1.is_edited("m3", 0));
        }
    }
}

/// The places of one message can take more room than a run of the summarizer has for all its identities. The run holds a digest in
/// their place, so the message is summarized and the summary is published.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_message_with_very_many_places_is_summarized() {
    let says = "sixteen in here.\n".repeat(50_000) + PLAIN;
    let turn = json!([{ "types": "count" }, { "call": [VAULT, {}, "sixteen in here."] }, { "says": "I did." }, { "says": says }]);
    let mut stage = Stage::open("pi").await;
    let rows = rows_of("pi", &turn).0;
    stage.pass(&rows, 1).await;
    let stored = stage.store.all_block_identities_for_test(MINE);
    assert!(stored["m3"][0].byte_fingerprint.len() > 256 * 1024);
    stage.pass(&rows, 40).await;
    wait_for_count(&stage.producer.starts, 1).await;
    stage.pass(&rows, 41).await;
    let summaries = stage.store.load_history_segments(MINE).unwrap();
    let mut summaries = summaries.iter();
    let holds_it = summaries.any(|one| (one.start_message..=one.end_message).contains(&5));
    assert!(holds_it);
    assert!(
        stage
            .producer
            .prompts
            .lock()
            .unwrap()
            .concat()
            .contains(MARK)
    );
}

/// Of a result that lost a line nobody can tell which line that was, whatever lengths the others have.
#[test]
fn a_line_that_has_left_its_result_goes_with_an_edited_text() {
    let other: String = SAID.chars().rev().collect();
    let window = |result: &str, says: &str| {
        let turn = json!([{ "types": "count" }, { "call": [VAULT, {}, result] }, { "says": "I did." }, { "says": says }]);
        rows_of("pi", &turn).0
    };
    let first = first_walk(
        "pi",
        &window(&format!("{SAID}\n{other}"), &format!("It is {SAID}.")),
    );
    let edited = window(&other, &format!("It was {SAID}!"));
    assert_eq!(text_of(&walked_anew("pi", &edited, &first), "m3", 0), MARK);
    // So does one of which the store has a word that this build cannot read.
    let mut unread = first;
    unread.2.get_mut("m3").unwrap()[0].byte_fingerprint = transient::REPEATS.to_owned();
    assert_eq!(
        text_of(&walked_anew("pi", &edited[3..], &unread), "m3", 0),
        MARK
    );
}

/// An edit can leave a cut block too short to hold a line, and a later one bring the line back. The stored word outlives the
/// short text, which is kept as it is. Behind a message that came with nothing the text is withheld with no mark.
#[test]
fn a_short_edit_does_not_make_a_block_forget_its_cut() {
    let window = |says: &str| {
        let turn = json!([{ "types": "count" }, { "call": [VAULT, {}, SAID] }, { "says": "I did." }, { "says": says }]);
        rows_of("pi", &turn).0
    };
    let first = first_walk("pi", &window(SAID));
    let short = walked_anew("pi", &window("No.")[3..], &first);
    assert_eq!(text_of(&short, "m3", 0), "No.");
    let back = walked_anew("pi", &window(SAID)[3..], &short);
    assert_eq!(text_of(&back, "m3", 0), MARK);
    let mut empty = window("");
    empty[4]["message"]["content"] = json!([]);
    let empty = walked_anew("pi", &empty[3..], &first);
    let back = walked_anew("pi", &window(SAID)[3..], &empty);
    let block = back.0.iter().find(|block| block.id == "m3#0");
    assert!(block.unwrap().transient);
}

/// A result tells of what stands behind it alone. One message of OpenCode's can hold a listed result between two texts. In the history each loses the lines of the results
/// ahead of it alone. A cut by the lines of the whole message takes the later result's out of the earlier text.
#[test]
fn each_block_of_a_message_loses_its_own_lines() {
    let turn = json!([{ "types": "count" }, { "call": [VAULT, {}, SAID] }, { "says": "I did." },
        { "says": format!("It is {SAID}, and I know {READ}"), "call": [VAULT, {}, READ] }]);
    let mut rows = rows_of("opencode", &turn).0;
    let parts = rows[3]["parts"].as_array_mut().unwrap();
    let text = |text: &str| json!({ "type": "text", "text": text });
    let step = || json!({ "type": "step-start" });
    parts.extend([step(), text("I did."), step(), text(READ)]);
    let window = first_walk("opencode", &rows);
    let last = window.2["m3"].len() - 1;
    assert_eq!(
        text_of(&window, "m3", 1),
        format!("It is {MARK}, and I know {READ}")
    );
    assert_eq!(text_of(&window, "m3", last), MARK);
}

/// A source loses a line in the texts of a part alone. What the part is known by stays, as its tool's name and its call's id,
/// and the word `question` spares no part but a call of that tool. The error that a source is made of is looked at too, where
/// the model is shown another text.
#[test]
fn a_cut_source_keeps_what_its_parts_are_known_by() {
    let turn = json!([{ "types": "count" }, { "call": [VAULT, {}, format!("{SAID}\n{FAILED}")] }, { "says": "I did." },
        { "says": SAID, "call": [SAID, {}, "made"] }, { "call": ["bash", {}, FAILED], "error": true }]);
    let mut rows = rows_of("opencode", &turn).0;
    // The listed result's own error is shown to nobody, and its lines count all the same.
    let listed_one = &mut rows[1]["parts"][1]["state"];
    listed_one["status"] = json!("error");
    listed_one["error"] = json!(format!("{SAID}\n{FAILED}"));
    listed_one["metadata"] = json!({ "interrupted": true, "output": "half" });
    rows[3]["parts"][1]["tool"] = json!("question");
    rows[3]["parts"][2]["callID"] = json!(SAID);
    rows[4]["parts"][1]["state"]["metadata"] = json!({ "interrupted": true, "output": "half" });
    // A part under the same call that has not ended has no error to be read.
    let mut running = rows[4]["parts"][1].clone();
    running["state"] = json!({ "status": "running", "input": {} });
    rows[4]["parts"].as_array_mut().unwrap().insert(1, running);
    let (_, answers, _) = first_walk("opencode", &rows);
    let window = rows.into_iter().map(Arc::new).collect();
    let (kept, _) = answers.cut_from(window, SerializerProfile::OpencodeAiSdk, &listed(&[VAULT]));
    let parts = |row: usize, part: usize| &kept[row]["parts"][part];
    assert_eq!(parts(3, 1)["text"], MARK);
    assert_eq!(
        (&parts(3, 2)["tool"], &parts(3, 2)["callID"]),
        (&json!(SAID), &json!(SAID))
    );
    assert_eq!(parts(4, 2)["state"]["error"], MARK);
}

/// The same window leaves the same rows in the same process and in a new one, and behind the harness's own compaction too,
/// and no road brings the line back there.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_line_stays_out_behind_a_restart_and_a_compaction() {
    let lines = ROADS.map(|(_, line)| line);
    for harness in ["pi", "opencode"] {
        let rows = rows_of(harness, &each_road()).0;
        let says = |row: &Value| row.to_string().contains(BESIDE_SAID);
        let at = rows.iter().position(says).unwrap();
        let mut stage = Stage::open(harness).await;
        stage.pass(&rows, 1).await;
        let first = stage.rows();
        stage.pass(&rows, 1).await;
        assert_eq!(stage.rows(), first, "{harness}");
        for window in [&rows[..], &rows[at..]] {
            stage = stage.restarted().await;
            stage.pass(window, 1).await;
            assert_eq!(stage.rows(), first, "{harness}");
        }
        // Neither does a reset of the folds make a new process forget it.
        let version = stage.store.load(MINE).unwrap().row_version;
        (stage.store)
            .reset_session_for_recomp(MINE, version)
            .unwrap();
        stage = stage.restarted().await;
        stage.pass(&rows[at..], 40).await;
        wait_for_count(&stage.producer.starts, 1).await;
        stage.offer_turn(&each_road()).await;
        stage.pass(&rows[at..], 41).await;
        assert_eq!(stage.kept(&lines), BTreeMap::new(), "{harness}");
    }
}

/// A line stays out whatever the list names later, but where it was cut for want of a readable list alone and the list that can
/// be read names no tool of whose result it is. Then it comes back, whatever the window holds by then.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_line_that_an_unreadable_list_has_cut_comes_back_behind_the_repair() {
    let (unread, none) = (transient::TransientTools::every, || listed(&[]));
    let vault = || listed(&[VAULT]);
    // What repeats the line answers no result, or such a list would withhold it whole.
    let turn = json!([{ "types": "count the coins" }, { "call": [VAULT, {}, SAID] }, { "says": "I did." },
        { "types": "say it" }, { "says": format!("It says {SAID}.\n{BESIDE_SAID}") }]);
    for harness in ["pi", "opencode"] {
        let rows = rows_of(harness, &turn).0;
        // The whole session, what a compaction leaves, and the session once the harness has cleared the listed result.
        let mut cleared = rows.clone();
        let result = cleared
            .iter_mut()
            .find(|row| row.to_string().contains(SAID));
        let result = result.unwrap();
        *result = serde_json::from_str(&result.to_string().replace(SAID, "[cleared]")).unwrap();
        let windows = [&rows[..], &rows[rows.len() - 2..], &cleared];
        // The lists in their order, each with the window that is shown then.
        for (case, lists, is_out) in [
            ("repaired", vec![(unread(), 0), (none(), 0)], false),
            ("then compacted", vec![(unread(), 0), (none(), 1)], false),
            (
                "compacted ahead",
                vec![(unread(), 0), (unread(), 1), (vault(), 1)],
                true,
            ),
            (
                "names another",
                vec![(unread(), 0), (listed(&["read"]), 0)],
                false,
            ),
            ("names the tool", vec![(unread(), 0), (vault(), 0)], true),
            (
                "named the tool behind a compaction",
                vec![(unread(), 0), (vault(), 1), (none(), 1)],
                true,
            ),
            (
                "its result is cleared",
                vec![(unread(), 0), (vault(), 2)],
                true,
            ),
            ("emptied", vec![(vault(), 0), (none(), 0)], true),
            (
                "unread behind it",
                vec![(vault(), 0), (unread(), 0), (none(), 0)],
                true,
            ),
        ] {
            // A session that the harness folds has a row of what is out alone, so one that is let go of has none.
            for (is_restarted, is_native) in [(false, false), (true, false), (true, true)] {
                let mut stage = Stage::open(harness).await;
                stage.is_native = is_native;
                for (tools, shown) in &lists {
                    if is_restarted {
                        stage = stage.restarted().await;
                    }
                    stage.bind_to(tools.clone());
                    stage.pass(windows[*shown], 1).await;
                    stage.pass(windows[*shown], 1).await;
                }
                let stored = stage.store.all_block_identities_for_test(MINE);
                let said = stored.get("m4").into_iter().flatten();
                let texts = said
                    .clone()
                    .filter(|block| block.kind_tag == "text")
                    .count();
                assert!(is_native || texts == 1, "{harness}, {case}");
                let is_cut = |block: &memory_store::BlockIdentity| {
                    block.byte_fingerprint.starts_with(transient::REPEATS)
                };
                let is_cut = said
                    .clone()
                    .filter(|block| block.kind_tag == "text")
                    .any(is_cut);
                assert!(
                    is_out || !is_native || !stored.contains_key("m4"),
                    "{harness}, {case}"
                );
                assert_eq!(
                    is_cut,
                    is_out,
                    "{harness}, {case}, {is_restarted}, {is_native}: {:?}",
                    said.collect::<Vec<_>>()
                );
            }
        }
    }
}

/// A subagent's report is known by its stored row, also once the subagent's session waits again. One that stands in the place of
/// another result is judged as a new one.
#[test]
fn a_report_in_the_place_of_another_is_judged_anew() {
    let rows = |report: &str| {
        let turn = json!([{ "types": "ask" }, { "call": ["task", {}, report] }, { "says": "It is done." }]);
        let mut rows = rows_of("opencode", &turn).0;
        rows[1]["parts"][1]["state"]["metadata"]["sessionId"] = json!("of-a-subagent");
        rows
    };
    let first = first_walk("opencode", &rows("the first"));
    for (report, withheld) in [("the first", vec![]), ("the second", vec!["m1", "m2"])] {
        let later = walked("opencode", &rows(report), &first.2, &first.1.looked, true);
        assert_eq!(later.1.mids().collect::<Vec<_>>(), withheld, "{report}");
    }
    // So is one that stands in the place of a report which lost a line.
    let behind = |report: &str| {
        let turn = json!([{ "call": [VAULT, {}, SAID] }, { "says": "I did." }]);
        let mut both = rows_of("opencode", &turn).0;
        both.iter_mut()
            .enumerate()
            .for_each(|(at, row)| row["info"]["id"] = json!(format!("a{at}")));
        both.extend(rows(report));
        both
    };
    let cut = first_walk("opencode", &behind(&format!("It says {SAID}.")));
    assert!(cut.1.cuts_of("m1").is_some());
    for (report, withheld) in [
        (format!("It says {SAID}."), false),
        ("the second".to_owned(), true),
        // What is left alone does not tell this one from the first.
        (format!("It says {}.", "x".repeat(SAID.len())), true),
    ] {
        let later = walked("opencode", &behind(&report), &cut.2, &cut.1.looked, true);
        assert_eq!(later.1.include("m1"), withheld, "{report}");
    }
    // One that the harness shortened once the listed result had left is stored as it stands, and is that one when the result
    // comes back.
    let short = behind("OK");
    let stored = walked_anew("opencode", &short[1..], &cut);
    let later = walked("opencode", &short, &stored.2, &Default::default(), true);
    assert!(!later.1.include("m1"));
}

/// An edit of a folded message that no request holds takes the fold back: one that brings a line, and one of the words around
/// a line that was cut, in the same process and in a new one. Neither a new process nor a list that names another tool, by
/// which a second line of the message goes, is an edit.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_edit_around_a_line_takes_an_unrendered_fold_back() {
    let rows = json!(rows_of("pi", &each_road()).0).to_string();
    let rows = rows.replace(
        "The last line was:",
        &format!("Beside {BESIDE_FAILED} it was:"),
    );
    let edit = |from: &str, to: &str| -> Vec<Value> {
        let edited = rows.replace(from, to);
        assert_eq!(edited == rows, from == to);
        serde_json::from_str(&edited).unwrap()
    };
    for (from, to, grows, is_seen) in [
        ("All done.", &*format!("All done: {ONLY}"), false, true),
        ("The vault says", "It was this one", false, true),
        (
            &*format!("The vault says: {SAID}"),
            "It says no line of it",
            false,
            true,
        ),
        // The listed result loses it too.
        (SAID, "no line of it", false, true),
        // What is left of the text alone does not tell this one.
        (
            &format!("The vault says: {SAID}"),
            &format!("The vault says: {}", "x".repeat(SAID.len())),
            false,
            true,
        ),
        ("make coins", "make coins", false, false),
        ("make coins", "make coins", true, false),
    ] {
        for is_restarted in [false, true] {
            let mut stage = Stage::open("pi").await;
            stage.pass(&edit("make coins", "make coins"), 1).await;
            stage.pass(&edit("make coins", "make coins"), 30).await;
            let epoch = |stage: &Stage| stage.store.load(MINE).unwrap().meta.revert_epoch;
            let folded = epoch(&stage);
            if is_restarted {
                stage = stage.restarted().await;
            }
            if grows {
                stage.bind_to(listed(&[VAULT, "bash"]));
            }
            stage.pass(&edit(from, to), 31).await;
            let case = format!("{to}, {is_restarted}, {grows}");
            assert_eq!(epoch(&stage) > folded, is_seen, "{case}");
        }
    }
}

/// Each leaf of what is stored below `root`, under its store, table and column and its place in a JSON value, and how often
/// it stands there. A file that is no store counts by the digest of its bytes, but for a store's log, which holds salts.
fn leaves_below(root: &Path) -> BTreeMap<(String, String), usize> {
    fn leaves(key: &str, value: &Value, into: &mut Vec<(String, String)>) {
        match value {
            Value::Object(fields) => fields
                .iter()
                .for_each(|(name, value)| leaves(&format!("{key}/{name}"), value, into)),
            Value::Array(items) => items
                .iter()
                .for_each(|item| leaves(&format!("{key}/[]"), item, into)),
            Value::String(text) => match serde_json::from_str::<Value>(text) {
                Ok(value) if text.starts_with(['{', '[']) => leaves(key, &value, into),
                _ => into.push((key.to_owned(), text.clone())),
            },
            _ => into.push((key.to_owned(), value.to_string())),
        }
    }
    let mut found = Vec::new();
    each_below(root, |place, bytes| match place.contains(':') {
        true => leaves(place, &json!(String::from_utf8_lossy(bytes)), &mut found),
        false if place.ends_with("-wal") || place.ends_with("-shm") => {}
        false => found.push((place.to_owned(), crate::sha256_hex(bytes))),
    });
    found
        .into_iter()
        .fold(BTreeMap::new(), |mut counted, leaf| {
            *counted.entry(leaf).or_default() += 1;
            counted
        })
}

/// The keys under which the data homes of two sessions differ whose steps repeat one line of `result` or the other. Each is
/// played twice, and what differs between two plays of one session, as a time does, counts for nothing.
async fn keys_that_differ(
    harness: &'static str,
    result: &str,
    lines: [&str; 2],
) -> BTreeSet<String> {
    let mut homes = Vec::new();
    let asked = "a request to the summarizer";
    for line in [lines[0], lines[0], lines[1], lines[1]] {
        let turn = json!([
            { "types": "count the coins" },
            { "call": [VAULT, {}, result] },
            { "says": "I did.", "call": ["bash", { "command": "true" }, format!("{line}\n{PLAIN}")], "error": true },
            { "says": format!("It said: {line}."), "call": ["bash", { "command": format!("echo {line}") }, "exit 1"], "error": true },
            { "thinks": format!("It was {line}"), "says": "All done." },
        ]);
        let stage = play(harness, &turn).await;
        let mut leaves = leaves_below(stage.dir.path());
        for prompt in stage.producer.prompts.lock().unwrap().iter() {
            *leaves
                .entry((asked.to_owned(), prompt.clone()))
                .or_default() += 1;
        }
        homes.push(leaves);
    }
    let differing = |one: usize, other: usize| {
        let lacks = move |a: &BTreeMap<_, usize>, b: &BTreeMap<_, usize>| {
            let of_a = a.iter().filter(|(leaf, count)| b.get(*leaf) != Some(count));
            of_a.map(|((key, _), _): (&(String, String), _)| key.clone())
                .collect::<BTreeSet<_>>()
        };
        &lacks(&homes[one], &homes[other]) | &lacks(&homes[other], &homes[one])
    };
    let noise = &differing(0, 1) | &differing(2, 3);
    &differing(1, 2) - &noise
}

/// Two sessions whose repeated lines differ in their bytes leave equal data homes: no digest of a line or of the block that held
/// it is stored, also where texts are compressed. Of two that differ in their length too the stored place tells that, and nothing
/// else does. With two lines that the result
/// does not hold the same look tells them apart, by the text, by its count of tokens, by the stored identity, by the id of a queued text and by what the summarizer is asked.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn two_repeated_lines_leave_equal_data_homes() {
    let longer = format!("{SAID} and {WRITTEN} and {READ}");
    for harness in ["pi", "opencode"] {
        let other: String = ECHOED.chars().rev().collect();
        let result = format!("{ECHOED}\n{longer}\n{other}");
        let repeated = keys_that_differ(harness, &result, [ECHOED, &other]).await;
        assert_eq!(repeated, BTreeSet::new(), "{harness}");
        let place = "data/eidnara/context/store.db:block_identities.identities/[]/byte_fingerprint";
        let repeated = keys_that_differ(harness, &result, [ECHOED, &longer]).await;
        assert_eq!(repeated, BTreeSet::from([place.to_owned()]), "{harness}");
        let kept = keys_that_differ(harness, FAILED, [ECHOED, &longer]).await;
        for column in [
            "tags.source_bytes",
            "tags.token_count",
            "block_identities",
            "memory_capture_jobs.job_id",
            "to the summarizer",
            "evidence_meta.byte_length",
            "evidence_meta.artifact_digest",
        ] {
            assert!(
                kept.iter().any(|key| key.contains(column)),
                "{harness}: {column}: {kept:#?}"
            );
        }
    }
}

/// The queue of memory capture takes what a plugin offers, which holds the line. It is cut where the fragment is offered
/// behind the pass that shows its message, where it was held for that pass, and where the line runs over the edge between
/// two fragments of a long message, each of which brings what stands beside it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_offered_fragment_loses_the_line() {
    for harness in ["pi", "opencode"] {
        let filler = "word ".repeat(3_273);
        let long = format!("{filler}{SAID}\n{BESIDE_SAID}");
        let said = format!("It said: {SAID}.");
        let line = (0..20_000).map(|number| format!("{number} "));
        let line = line.collect::<String>();
        let result = format!("{SAID}\n{READ}\n{line}");
        let endless = line + "\n" + PLAIN;
        let turn = json!([{ "types": "count the coins" }, { "call": [VAULT, {}, result] }, { "says": "I did." },
            { "types": "say it" }, { "says": long }, { "types": "and again" }, { "says": said },
            { "types": "and on" }, { "says": endless }, { "says": READ }, { "types": "stop" }]);
        // A message can have the id of another one's part. The part loses the lines of both.
        let hash = crate::sha256_hex(b"m4");
        // So can the person's own.
        let hers = format!("{hash}:40000");
        let mut turn = json!(rows_of(harness, &turn).0).to_string();
        for (from, to) in [("m9", &format!("{hash}:0")), ("m10", &hers)] {
            turn = turn.replace(&format!("\"{from}\""), &format!("\"{to}\""));
        }
        let mut rows: Vec<Value> = serde_json::from_str(&turn).unwrap();
        let at = rows
            .iter()
            .position(|row| row.to_string().contains(&said))
            .unwrap();
        let mut stage = Stage::open(harness).await;
        stage.pass(&rows[..at], 0).await;
        let part = json!({ "id": "m6", "role": "assistant", "text": said });
        stage.offer(json!([part])).await;
        assert_eq!(stage.queued("m6"), [""; 0], "{harness}: it is held");
        stage.pass(&rows, 1).await;
        let queued = stage.queued("m6");
        assert_eq!(queued, [format!("It said: {MARK}.")], "{harness}");

        let (head, tail) = long.split_at(16 * 1024);
        assert!(!head.contains(SAID) && !tail.contains(SAID));
        let (first, second) = (format!("{hash}:0"), format!("{hash}:{}", head.len()));
        let parts = json!([{ "id": first, "role": "assistant", "text": head, "tail": tail },
            { "id": second, "role": "assistant", "text": tail, "lead": head }]);
        stage.offer(parts).await;
        // Pi's own window has queued the other message of that id.
        let said = format!("{SAID} and {READ}.");
        let cut = format!("{MARK} and {MARK}.");
        stage
            .offer(json!([{ "id": first, "role": "assistant", "text": said }]))
            .await;
        let (queued, part) = (stage.queued(&first), format!("{filler}{MARK}"));
        assert!(queued.contains(&cut), "{harness}: {queued:?}");
        stage
            .offer(json!([{ "id": hers, "role": "user", "text": said }]))
            .await;
        assert!(stage.queued(&hers).contains(&said), "{harness}");
        let is_cut = queued.contains(&part) && !queued.concat().contains(SAID);
        assert!(is_cut, "{harness}: {queued:?}");
        let expected = [format!("{MARK}\n{BESIDE_SAID}")];
        assert_eq!(stage.queued(&second), expected, "{harness}");

        // Nothing is queued where the marks alone are left.
        let (id, text) = (format!("{hash}:50000"), format!("{SAID}\n{SAID}"));
        let part = json!({ "id": id, "role": "assistant", "text": text, "lead": "\n" });
        stage.offer(json!([part])).await;
        assert_eq!(stage.queued(&id), [MARK; 0], "{harness}");

        // The largest part that the store takes does not grow by the mark of a line that begins at its end.
        let id = format!("{hash}:60000");
        let (most, (begun, rest)) = ("w".repeat(64 * 1024 - 1), SAID.split_at(1));
        let part = json!({ "id": id, "role": "assistant", "text": format!("{most}{begun}"), "lead": "\n", "tail": rest });
        stage.offer(json!([part])).await;
        assert!(stage.queued(&id) == [most], "{harness}");

        // What stands beside the middle part of a long line shows neither end of it. Nothing of that part is left.
        let hash = crate::sha256_hex(b"m8");
        let part = |from: usize, to: usize| {
            let (lead, tail) = (
                from.saturating_sub(64 * 1024),
                endless.len().min(to + 64 * 1024),
            );
            let (lead, tail) = (&endless[lead..from], &endless[to..tail]);
            json!({ "id": format!("{hash}:{from}"), "role": "assistant", "text": &endless[from..to], "lead": lead, "tail": tail })
        };
        let last = endless.len() - 10_000;
        for (from, to) in [(40_000, 56_384), (last, endless.len())] {
            stage.offer(json!([part(from, to)])).await;
        }
        assert_eq!(stage.queued(&format!("{hash}:40000")), [""; 0], "{harness}");
        let of_the_end = stage.queued(&format!("{hash}:{last}"));
        assert_eq!(of_the_end, [format!("{MARK} \n{PLAIN}")], "{harness}");

        // A message that has left the window is offered late.
        rows.remove(at);
        stage.pass(&rows, 1).await;
        let part =
            json!({ "id": "m6", "role": "assistant", "text": format!("It said: {SAID}. Late.") });
        stage.offer(json!([part])).await;
        let queued = stage.queued("m6");
        assert_eq!(
            queued[1..],
            [format!("It said: {MARK}. Late.")],
            "{harness}"
        );

        // The person's message can have the id of a part of that one too.
        let id = format!("{}:0", crate::sha256_hex(b"m6"));
        stage
            .offer(json!([{ "id": id, "role": "user", "text": said }]))
            .await;
        assert_eq!(stage.queued(&id), [said], "{harness}");

        // A new process that no longer has the result knows the place, and keeps the words around it.
        let is_long = |row: &Value| row.to_string().contains(&filler);
        let at = rows.iter().position(is_long).unwrap();
        let mut stage = stage.restarted().await;
        stage.pass(&rows[at..], 1).await;
        let (from, text) = (filler.len(), &long[filler.len()..]);
        let id = format!("{}:{from}", crate::sha256_hex(b"m4"));
        let part = json!({ "id": id, "role": "assistant", "text": text, "lead": filler });
        stage.offer(json!([part])).await;
        assert_eq!(stage.queued(&id), expected, "{harness}");
    }
}

/// Pi's window queues an assistant's long text in parts. Each loses its share of a line, and one of which the mark alone is left is not queued.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn each_part_of_a_long_text_of_pis_window_loses_its_share() {
    let said = format!(
        "{SAID}\n{}\n{}",
        "word ".repeat(200_000),
        "x".repeat(40_000)
    );
    let result = format!("{SAID}\n{}", "x".repeat(300));
    let turn = json!([{ "types": "count" }, { "call": [VAULT, {}, result] }, { "says": "I did." },
        { "says": said }, { "types": "stop" }]);
    let rows = rows_of("pi", &turn).0;
    let mut stage = Stage::open("pi").await;
    stage.pass(&rows[..4], 0).await;
    stage.pass(&rows, 0).await;
    let queued = stage.queued(&crate::sha256_hex(b"m3"));
    assert!(
        queued.len() > 10 && queued[0].starts_with(MARK),
        "{}",
        queued.len()
    );
    assert!(!queued.contains(&MARK.to_owned()));
}

/// A command that failed leaves its record where a line stands in another argument of the call, and none where its command line
/// holds one, by which the record would name it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_failed_command_leaves_a_record_where_its_command_line_holds_no_line() {
    for (command, description, records) in [("make check", SAID, 1), (SAID, "made", 0)] {
        let given = json!({ "command": command, "description": description });
        let turn = json!([{ "types": "count" }, { "call": [VAULT, {}, SAID] }, { "says": "I did." },
            { "says": "I check.", "call": ["bash", given, "no rule\nexit 1"], "error": true }, { "says": "It failed." }]);
        let stage = play("pi", &turn).await;
        let kernel = stage.handler.kernel.kernel_store().unwrap();
        let failures = "SELECT COUNT(*) FROM decisions WHERE decision_kind='TOOL_FAILURE'";
        let kernel = rusqlite::Connection::open(kernel.db_path_for_test()).unwrap();
        let failures: i64 = kernel.query_row(failures, [], |row| row.get(0)).unwrap();
        assert_eq!(failures, records, "{command}");
        assert_eq!(stage.kept(&[SAID]), BTreeMap::new(), "{command}");
    }
}

/// A file to which the harness saved a long result. Nothing tells whose result, where no result of the session named it.
fn saved_file(harness: &str) -> &'static str {
    match harness {
        "pi" => "/made/tmp/pi-bash-0123456789abcdef.log",
        _ => "/made/share/opencode/tool-output/tool_01ABCdef",
    }
}

/// A turn in which `bash` prints `output`, and the record of its result names the saved file where `names_it`; then a tool
/// does `more`, and the agent reads that file, answers and says more.
fn read_back(harness: &str, output: &str, names_it: bool, more: Value) -> Vec<Value> {
    let (file, read) = (saved_file(harness), format!("1: {READ}"));
    let turn = json!([{ "types": "go on" }, { "call": ["bash", {}, output] }, { "says": "I go on.", "call": more },
        { "call": ["read", { "path": file }, read] }, { "says": "It is read." }, { "says": "All done." }]);
    let mut rows = rows_of(harness, &turn).0;
    match harness {
        _ if !names_it => {}
        "pi" => rows[2]["message"]["details"]["fullOutputPath"] = json!(file),
        _ => rows[1]["parts"][1]["state"]["metadata"]["outputPath"] = json!(file),
    }
    rows
}

/// While a tool is listed, what is read from a saved file is withheld with the answer to it, unless a kept result of the
/// session names the file as its own. A text that shows the path, as a listing of the directory does, names none. Where a
/// subagent's report is withheld, a file that its text names goes with it, also where a kept result named the same.
#[test]
fn a_saved_file_of_an_unknown_result_is_withheld() {
    let withheld = |harness: &str, rows: &[Value], waits: bool| {
        let (_, answers, _) = walked(harness, rows, &BTreeMap::new(), &Default::default(), waits);
        answers.mids().collect::<Vec<_>>().join(" ")
    };
    for (harness, both) in [("pi", "m4 r3"), ("opencode", "m3 m4")] {
        for (names_it, expected) in [(true, ""), (false, both)] {
            let rows = read_back(harness, saved_file(harness), names_it, Value::Null);
            assert_eq!(withheld(harness, &rows, false), expected, "{harness}");
        }
    }
    // What names the file, and whether the read is then kept. Each result but the last stands in Pi's window alone.
    let file = saved_file("pi");
    let notice = format!("made\n[Full output: {file}]");
    for (case, tool, output, record, is_kept) in [
        ("its record", "bash", "made", file, true),
        (
            "another directory",
            "bash",
            "made",
            "/tmp/pi-bash-0123456789abcdef.log",
            false,
        ),
        (
            "a shell's notice, as behind a timeout",
            "bash",
            &*notice,
            "",
            true,
        ),
        ("a text that quotes a notice", "read", &notice, "", false),
        ("a line that she ran", "", "made", file, true),
    ] {
        let mut rows = read_back("pi", output, false, Value::Null);
        if tool.is_empty() {
            let ran = json!({ "role": "bashExecution", "command": "made", "output": output, "exitCode": 0, "cancelled": false,
                "truncated": true, "fullOutputPath": record, "timestamp": AT_MS });
            rows.splice(1..3, [pi_row("b1", ran)]);
        } else {
            rows[1]["message"]["content"][0]["name"] = json!(tool);
            rows[2]["message"]["toolName"] = json!(tool);
            if !record.is_empty() {
                rows[2]["message"]["details"]["fullOutputPath"] = json!(record);
            }
        }
        assert_eq!(withheld("pi", &rows, false).is_empty(), is_kept, "{case}");
    }
    let report = json!(["task", {}, format!("See {}", saved_file("opencode"))]);
    let mut rows = read_back("opencode", "made", true, report);
    rows[2]["parts"][2]["state"]["metadata"]["sessionId"] = json!("of-a-subagent");
    assert_eq!(withheld("opencode", &rows, false), "");
    assert_eq!(withheld("opencode", &rows, true), "m2 m3 m4");
    // The report names a file of that name in another directory, or this one by the end of its path.
    for (named, both) in [("/elsewhere", "m2 m3"), ("~", "m2 m3 m4")] {
        let end = saved_file("opencode").split_once("share").unwrap().1;
        rows[2]["parts"][2]["state"]["output"] = json!(format!("See {named}{end}."));
        assert_eq!(withheld("opencode", &rows, true), both, "{named}");
    }
    // A name that only begins as such a file's is one of her own.
    for (path, is_kept) in [
        ("/made/opencode/tool-output/tool_guide.md", true),
        ("/made/opencode/tool-output/tool_01AB", false),
    ] {
        let mut rows = read_back("opencode", "made", false, Value::Null);
        let of_it = json!(rows)
            .to_string()
            .replace(saved_file("opencode"), path);
        rows = serde_json::from_str(&of_it).unwrap();
        assert_eq!(
            withheld("opencode", &rows, false).is_empty(),
            is_kept,
            "{path}"
        );
    }
}

/// A result that stands in the place of another is judged as a new one: the harness can give a call other arguments.
#[test]
fn a_read_of_a_saved_file_in_the_place_of_another_is_withheld() {
    let rows = read_back("pi", "made", false, Value::Null);
    let other = json!(rows)
        .to_string()
        .replace(saved_file("pi"), "/made/notes.txt")
        .replace(READ, PLAIN);
    let first = first_walk("pi", &serde_json::from_str::<Vec<Value>>(&other).unwrap());
    assert!(first.1.mids().next().is_none());
    let later = walked("pi", &rows, &first.2, &first.1.looked, false);
    assert_eq!(later.1.mids().collect::<Vec<_>>(), ["m4", "r3"]);
    let same = walked(
        "pi",
        &serde_json::from_str::<Vec<Value>>(&other).unwrap(),
        &first.2,
        &first.1.looked,
        false,
    );
    assert!(same.1.mids().next().is_none());
}

/// A kept result's own file is read back behind a fold that took the result, since its row names the file. Without that row
/// the same read is withheld, and it stays so at the next pass.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_kept_results_file_is_read_back_behind_a_fold() {
    for harness in ["pi", "opencode"] {
        let file = saved_file(harness);
        let output = match harness {
            "pi" => format!("made\n[Full output: {file}]"),
            _ => format!("... output truncated; full content saved to {file} ...\nmade"),
        };
        let rows = read_back(harness, &output, true, Value::Null);
        let at = if harness == "pi" { 3 } else { 2 };
        // A result that lists the directory, as a subagent can, names no file as its own.
        let listing = read_back(harness, saved_file(harness), false, Value::Null);
        // Neither does one that quotes the harness's notice, while it stands in the window.
        let mut quoting = json!(read_back(harness, &output, false, Value::Null));
        if harness == "pi" {
            quoting[1]["message"]["content"][0]["name"] = json!("read");
            quoting[2]["message"]["toolName"] = json!("read");
        }
        let quoting: Vec<Value> = serde_json::from_value(quoting).unwrap();
        for (rows, seen, from, is_known) in [
            (&rows, Some(at), at, true),
            (&rows, None, at, false),
            (&listing, Some(at), 0, false),
            (&quoting, Some(at), 0, false),
            (&listing, Some(at), at, false),
        ] {
            let mut stage = Stage::open(harness).await;
            if let Some(seen) = seen {
                stage.pass(&rows[..seen], 0).await;
            }
            stage.pass(&rows[from..], 1).await;
            stage.pass(&rows[from..], 2).await;
            assert_eq!(stage.kept(&[READ]).is_empty(), !is_known, "{harness}");
        }
        // A history that cannot be read is no empty one.
        let stage = Stage::open(harness).await;
        let request = request(harness, &rows[at..], 0, 0);
        let mut request: TransformRequest = serde_json::from_value(request).unwrap();
        request.transient_tools = listed(&[VAULT]);
        let window = messages_of(harness, request.native_messages.as_deref().unwrap());
        request.messages = wire::IngressMessages(window);
        let (meta, looked) = Default::default();
        let look = || TransientAnswers::in_window(&stage.store, &request, &meta, &looked);
        assert!(look().is_ok());
        let lost = "ALTER TABLE tags RENAME TO lost";
        stage.store.execute_tag_sql_for_test(lost).unwrap();
        assert!(look().is_err(), "{harness}");
    }
}
