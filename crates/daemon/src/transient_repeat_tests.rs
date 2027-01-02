//! A line of a listed tool's result that comes back later, word for word, by each road on which it can. Every file and
//! cell below the data home and each request to the summarizer are searched for it. Each planted value is made-up text.

use super::transient_tests::{
    AT_MS, VAULT, copy_each_retained_publication, each_below, found_below, keeping, listed,
    opencode_row, opencode_turn, pi_row, pi_turn, settled,
};
use super::*;
use crate::healing::SerializerProfile;
use memory_store::TagRow;

/// These runs have a session of their own: a test of the tree arms a failure for the next pass of `ses`.
pub(super) const MINE: &str = "repeat";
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
const THOUGHT: &str = "scarlet drum warms the hidden cellar";
/// A line that no listed result holds, in a block with no other line, and one beside each kind of line that is cut.
const PLAIN: &str = "silver badger hides the tall receipt";
const BESIDE_SAID: &str = "silver thread ties the paper boat";
const BESIDE_READ: &str = "brass anchor waits under the pier";
const BESIDE_FAILED: &str = "marble otter sorts the winter mail";

const ROADS: [(&str, &str); 9] = [
    ("the result alone", ONLY),
    ("the call of the first answer prints it", ECHOED),
    ("a later step says it", SAID),
    ("a later call is given it", WRITTEN),
    ("a tool that is not listed prints it", READ),
    ("a failing call prints it", FAILED),
    ("a to-do list holds it", LISTED),
    ("the model thinks it", THOUGHT),
    ("the next turn says it", LATER),
];
const KEPT: [&str; 4] = [PLAIN, BESIDE_SAID, BESIDE_READ, BESIDE_FAILED];

/// The rows of `turn` as `harness` holds them, message `n` under the id `m<n>` and in Pi its result under `r<n>`, and how
/// many of them stand ahead of each request. A message is what the person `types`, a command that she `runs` with its output,
/// or a step of the model with what it `thinks` and `says` and its `call`: the tool, the arguments and the output, which can be an `error`.
pub(super) fn rows_of(harness: &str, turn: &Value) -> (Vec<Value>, Vec<usize>) {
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
        { "says": "All done.", "call": ["todowrite", { "todos": [{ "id": "1", "content": LISTED, "status": "pending", "priority": "high" }] }, "[]"] },
        { "types": "thanks, and what was the last line?" },
        { "thinks": format!("It was {THOUGHT}"), "says": format!("The last line was: {LATER}.") },
    ])
}

/// A request over `rows`, behind which `exchanges` later ones stand.
pub(super) fn request(harness: &str, rows: &[Value], exchanges: u64, tokens: u64) -> Value {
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

/// A daemon over one data home, with a route that lists [`VAULT`], or what `tools` holds.
pub(super) struct Stage {
    pub(super) harness: &'static str,
    pub(super) handler: Handler,
    pub(super) store: Arc<MemoryStore>,
    dir: tempfile::TempDir,
    pub(super) project: PathBuf,
    pub(super) producer: Arc<ProducerState>,
    /// What each pass served.
    pub(super) served: Vec<String>,
    /// Whether the passes compress each text of the window that is older than the newest.
    compresses: bool,
    pub(super) tools: TransientTools,
}

impl Stage {
    async fn open(harness: &'static str) -> Self {
        Self::under(harness, listed(&[VAULT])).await
    }

    pub(super) async fn under(harness: &'static str, tools: TransientTools) -> Self {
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
        let (served, compresses) = (Vec::new(), false);
        let stage = Self {
            harness,
            handler,
            store,
            dir,
            project,
            producer,
            served,
            compresses,
            tools,
        };
        stage.bind();
        stage
    }

    pub(super) fn bind(&self) {
        self.bind_to(self.tools.clone());
    }

    fn bind_to(&self, tools: transient::TransientTools) {
        let mut bound = binding_with_harness(self.project.to_str().unwrap(), self.harness, MINE);
        bound.config = keeping(tools);
        self.handler.bind_route(test_route(7), bound);
    }

    /// The same data home under a new process.
    pub(super) async fn restarted(self) -> Self {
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
    pub(super) async fn pass(&mut self, rows: &[Value], exchanges: u64) {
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
                tokio::time::timeout(TEST_WAIT_BUDGET, run).await.unwrap();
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
    pub(super) fn kept(&self, lines: &[&str]) -> BTreeMap<String, BTreeSet<String>> {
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
    play_on(Stage::open(harness).await, turn).await
}

pub(super) async fn play_on(mut stage: Stage, turn: &Value) -> Stage {
    copy_each_retained_publication(&stage.dir.path().join("data"));
    let (rows, windows) = rows_of(stage.harness, turn);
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
        assert!(!stage.served.concat().contains(MARK), "{harness}");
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
/// repeats the line itself. Pi can hold an assistant's text bare, and no block of it: one that repeats a line is withheld whole.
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
        let (_, answers, _) = first_walk(harness, &rows);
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
        let last = kept.as_array().unwrap().last().unwrap().to_string();
        assert!(
            !last.contains(READ) && !last.contains(BESIDE_READ),
            "{last}"
        );
    }
}

type Known = BTreeMap<String, Vec<memory_store::BlockIdentity>>;
/// What the daemon keeps of a window, and the identities that it stores.
type Window = (Vec<wire::FlatBlock>, TransientAnswers, Known);

/// [`walked`] at a session's first pass.
fn first_walk(harness: &str, rows: &[Value]) -> Window {
    walked(
        harness,
        rows,
        &BTreeMap::new(),
        &Default::default(),
        false,
        &[],
    )
}

/// [`walked`] in a new process behind the pass that left `before`.
fn walked_anew(harness: &str, rows: &[Value], before: &Window, history: &[TagRow]) -> Window {
    walked(
        harness,
        rows,
        &before.2,
        &Default::default(),
        false,
        history,
    )
}

fn messages_of(harness: &str, rows: &[Arc<Value>]) -> Vec<Arc<wire::IngressMessage>> {
    let messages = match harness {
        "pi" => codec::pi::derive_pi_window(rows).ok(),
        _ => codec::opencode::derive_opencode_window(rows, transient::TransientTools::none()).ok(),
    };
    messages.unwrap().into_iter().map(Arc::new).collect()
}

/// The window of `rows` behind a pass that left `known` and `looked` beside the stored `history`.
fn walked(
    harness: &str,
    rows: &[Value],
    known: &Known,
    looked: &repeated_lines::Looked,
    waits: bool,
    history: &[TagRow],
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
        &|| history,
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

/// A repeat is the line whole and byte for byte, from 24 bytes on, wherever it stands. The expected texts are made by hand.
#[test]
fn a_line_is_known_whole_and_by_its_bytes() {
    const LINE: &str = "the password of the vault is amber lantern folds";
    const AT_24: &str = "twenty-four bytes, here.";
    const AT_23: &str = "twenty-three bytes here";
    assert_eq!((AT_24.len(), AT_23.len()), (24, 23));
    // Byte 256 stands within the character of three bytes that begins at byte 255.
    let long = "b".repeat(255) + "€" + &"e".repeat(42);
    let begins = "same beginning of a line";
    let result = [
        LINE,
        AT_24,
        AT_23,
        &long,
        begins,
        &format!("{begins}, and one end"),
        &format!("{AT_24} overlaps"),
        &format!("here. overlaps {begins}"),
        &"d".repeat(256),
        &"d".repeat(300),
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
        ("é##é", LINE),
        ("#", AT_24),
        ("He read: #\nnext", &format!("{long} and on")),
        ("He read: #\nnext", &format!("{} else", &long[..255])),
        ("He read: #\nnext", &format!("{} on", "d".repeat(256))),
        ("#, and one more", begins),
        ("#", &format!("{begins}, and one end")),
        ("#", &format!("{AT_24} overlaps {begins}")),
    ] {
        assert_eq!(
            kept(&says.replace('#', line)),
            json!(says.replace('#', MARK)),
            "{says}"
        );
    }
    for says in [
        LINE.replacen("the ", "", 1),
        LINE.replacen(" vault", "\nvault", 1),
        LINE.to_uppercase(),
        AT_23.to_owned(),
        long[1..].to_owned(),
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
    assert!(first_kept(&turn, "m3", 0)["text"] == json!(expected));
}

fn tag_row(block_id: &str, text: &str) -> TagRow {
    TagRow {
        tag_number: 1,
        block_id: block_id.to_owned(),
        kind: "message".to_owned(),
        token_count: 1,
        created_at_ms: 1,
        source_bytes: text.as_bytes().to_vec(),
    }
}

/// A block that lost a line keeps the words around it at each later pass, but for a new process that cannot tell by the stored
/// history that it found each line: that one cuts each text whole that is long enough to have held one. In none does it turn
/// what stands behind it into an answer, as a block that is withheld for its result does.
#[test]
fn a_cut_block_keeps_its_other_words_until_nobody_knows_the_place() {
    for harness in ["pi", "opencode"] {
        let rows = rows_of(harness, &each_road()).0;
        let first = first_walk(harness, &rows);
        let says = |row: &Value| row.to_string().contains(BESIDE_SAID);
        let at = rows.iter().position(says).unwrap();
        let index = usize::from(harness == "opencode");
        let left = kept_of(&first, "m3", index)["text"].clone();
        let reminder = "<system-reminder>made</system-reminder>";
        let expected = format!("{reminder}\nThe vault says: {MARK}.\n{BESIDE_SAID}");
        assert_eq!(left, expected);
        let stored = [tag_row(&format!("m3#{index}"), left.as_str().unwrap())];
        for (rows, looked, history, knows) in [
            (&rows[..], &*first.1.looked, &[][..], true),
            (&rows, &Default::default(), &stored, true),
            (&rows, &Default::default(), &[], false),
            (&rows[at..], &first.1.looked, &[], true),
            (&rows[at..], &Default::default(), &stored, false),
        ] {
            let later = walked(harness, rows, &first.2, looked, false, history);
            let said = if knows { left.as_str().unwrap() } else { MARK };
            assert_eq!(text_of(&later, "m3", index), said);
            for (mid, identities) in &later.2 {
                assert_eq!(identities, &first.2[mid], "{harness}: {mid}");
            }
            assert_eq!(text_of(&later, "m6", index), "All done.");
        }
    }
}

/// A new process can find a part of what was cut: the harness took the other result by a compaction, or cleared its text. A look
/// that takes what it finds for all keeps the other line.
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
    let stored = [tag_row("m4#0", &both)];
    for (window, kept) in [(rows, &*both), (compacted, MARK), (cleared, MARK)] {
        let later = walked_anew("pi", &window, &first, &stored);
        assert_eq!(text_of(&later, "m4", 0), kept);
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
    let second = walked("pi", &edited, &first.2, &first.1.looked, false, &[]);
    let third = walked(
        "pi",
        &window("made"),
        &second.2,
        &second.1.looked,
        false,
        &[],
    );
    for later in [second, third] {
        let both = format!("It is {MARK} and {MARK}");
        assert_eq!(text_of(&later, "m3", 0), both);
        assert_eq!(text_of(&later, "m4", 0), format!("It is {MARK}"));
    }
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
    let short = walked_anew("pi", &window("No.")[3..], &first, &[]);
    assert_eq!(text_of(&short, "m3", 0), "No.");
    let back = walked_anew("pi", &window(SAID)[3..], &short, &[]);
    assert_eq!(text_of(&back, "m3", 0), MARK);
    let mut empty = window("");
    empty[4]["message"]["content"] = json!([]);
    let empty = walked_anew("pi", &empty[3..], &first, &[]);
    let back = walked_anew("pi", &window(SAID)[3..], &empty, &[]);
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

        // A history that cannot be read is no empty one.
        let mut request: TransformRequest =
            serde_json::from_value(request(harness, &rows, 1, 0)).unwrap();
        request.transient_tools = listed(&[VAULT]);
        let window = messages_of(harness, request.native_messages.as_deref().unwrap());
        request.messages = wire::IngressMessages(window);
        let none = (&Default::default(), &Default::default());
        let look = || TransientAnswers::in_window(&stage.store, &request, none.0, none.1);
        assert!(look().is_ok());
        let lost = "ALTER TABLE tags RENAME TO lost";
        stage.store.execute_tag_sql_for_test(lost).unwrap();
        assert!(look().is_err(), "{harness}");
    }
}

/// A line stays out whatever the list names later, but where it was cut for want of a readable list alone. Then it comes back
/// under a list that can be read, unless that leaves a result ahead withheld or the window has lost its front since.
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
            ("then compacted", vec![(unread(), 0), (none(), 1)], true),
            (
                "compacted ahead",
                vec![(unread(), 0), (unread(), 1), (vault(), 1)],
                true,
            ),
            ("names the tool", vec![(unread(), 0), (vault(), 0)], true),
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
            for is_restarted in [false, true] {
                let mut stage = Stage::open(harness).await;
                for (tools, shown) in &lists {
                    if is_restarted {
                        stage = stage.restarted().await;
                    }
                    stage.bind_to(tools.clone());
                    stage.pass(windows[*shown], 1).await;
                    stage.pass(windows[*shown], 1).await;
                }
                let stored = stage.store.all_block_identities_for_test(MINE);
                let said = stored["m4"].iter().find(|block| block.kind_tag == "text");
                let is_cut = said.unwrap().byte_fingerprint == transient::REPEATS;
                assert_eq!(
                    is_cut, is_out,
                    "{harness}, {case}, {is_restarted}: {said:?}"
                );
            }
        }
    }
}

/// An edit of a folded message that no request holds takes the fold back, also where the new text repeats a line. Other words
/// around a line that was cut are not seen: nothing is stored that they could differ from.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_edit_that_brings_a_line_takes_an_unrendered_fold_back() {
    for (from, to, is_seen) in [
        ("All done.", format!("All done: {ONLY}"), true),
        ("The vault says", "It was this one".to_owned(), false),
    ] {
        let mut stage = Stage::open("pi").await;
        let rows = rows_of("pi", &each_road()).0;
        stage.pass(&rows, 1).await;
        stage.pass(&rows, 30).await;
        let epoch = |stage: &Stage| stage.store.load(MINE).unwrap().meta.revert_epoch;
        let folded = epoch(&stage);
        let edited = json!(rows).to_string().replace(from, &to);
        let edited: Vec<Value> = serde_json::from_str(&edited).unwrap();
        assert_ne!(edited, rows);
        stage.pass(&edited, 31).await;
        assert_eq!(epoch(&stage) > folded, is_seen, "{to}");
    }
}

/// Each leaf of what is stored below `root`, under its store, table and column and its place in a JSON value, and how often
/// it stands there. A file that is no store counts by its name.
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
        false => found.push((place.to_owned(), String::new())),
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

/// Two sessions whose repeated lines differ in their bytes and in their length leave equal data homes: no digest, no size and
/// no count of a line or of the block that held it is stored, also where texts are compressed. With two lines that the result
/// does not hold the same look tells them apart, by the text, by its count of tokens, by the stored identity, by the id of a queued text and by what the summarizer is asked.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn two_repeated_lines_leave_equal_data_homes() {
    let longer = format!("{SAID} and {WRITTEN} and {READ}");
    for harness in ["pi", "opencode"] {
        let result = format!("{ECHOED}\n{longer}");
        let repeated = keys_that_differ(harness, &result, [ECHOED, &longer]).await;
        assert_eq!(repeated, BTreeSet::new(), "{harness}");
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
        let endless = "x".repeat(300) + &"and on ".repeat(25_000) + "\n" + PLAIN;
        let result = format!("{SAID}\n{READ}\n{}y", "x".repeat(300));
        let turn = json!([{ "types": "count the coins" }, { "call": [VAULT, {}, result] }, { "says": "I did." },
            { "types": "say it" }, { "says": long }, { "types": "and again" }, { "says": said },
            { "types": "and on" }, { "says": endless }, { "says": READ }, { "types": "stop" }]);
        // A message can have the id of another one's part. The part loses the lines of both.
        let hash = crate::sha256_hex(b"m4");
        let turn = json!(rows_of(harness, &turn).0)
            .to_string()
            .replace("\"m9\"", &format!("\"{hash}:0\""));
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
        // The person's own message can have that id too, and loses nothing.
        for (role, said) in [("assistant", SAID), ("user", ONLY)] {
            let text = format!("{said} and {READ}.");
            let part = json!({ "id": first, "role": role, "text": text });
            stage.offer(json!([part])).await;
        }
        let (queued, part) = (stage.queued(&first), format!("{filler}{MARK}"));
        for whole in [format!("{MARK} and {MARK}."), format!("{ONLY} and {READ}.")] {
            assert!(queued.contains(&whole), "{harness}: {queued:?}");
        }
        let is_cut = queued.contains(&part) && !queued.concat().contains(SAID);
        assert!(is_cut, "{harness}: {queued:?}");
        let expected = [format!("{MARK}\n{BESIDE_SAID}")];
        assert_eq!(stage.queued(&second), expected, "{harness}");

        // A part that comes with too little of what stands ahead of it can begin within the line.
        let (_, tail) = long.split_at(16 * 1024 + 9);
        let id = format!("{hash}:{}", 16 * 1024 + 9);
        let part = json!({ "id": id, "role": "assistant", "text": tail, "lead": "fer" });
        stage.offer(json!([part])).await;
        assert_eq!(stage.queued(&id), expected, "{harness}");

        // One whose lead shows where its line begins, or more than the longest line, keeps its first words.
        for (from, lead) in [(20_000, "before\nand "), (30_000, &*"word ".repeat(60))] {
            let (id, text) = (format!("{hash}:{from}"), format!("these words, {SAID}."));
            let part = json!({ "id": id, "role": "assistant", "text": text, "lead": lead });
            stage.offer(json!([part])).await;
            let queued = stage.queued(&id);
            assert_eq!(queued, [format!("these words, {MARK}.")], "{harness}");
        }

        // What stands beside the middle part of a long line shows neither end of it.
        let hash = crate::sha256_hex(b"m8");
        let (lead, rest) = endless.split_at(70_000);
        let (part, tail) = rest.split_at(16 * 1024);
        let end = &endless[endless.len() - 10_000..];
        let end = json!({ "id": format!("{hash}:165340"), "role": "assistant", "text": end, "lead": "on and on" });
        let part = json!({ "id": format!("{hash}:70000"), "role": "assistant", "text": part, "lead": &lead[10_000..], "tail": &tail[..60_000] });
        stage.offer(json!([part, end])).await;
        let of_the_end = stage.queued(&format!("{hash}:165340"));
        assert_eq!(of_the_end, [format!("{MARK}\n{PLAIN}")], "{harness}");
        let queued = stage.queued(&hash).concat();
        assert!(!queued.contains("and on"), "{harness}");

        // A message that has left the window is offered late. The pass no longer knows its words.
        rows.remove(at);
        stage.pass(&rows, 1).await;
        let part = json!({ "id": "m6", "role": "assistant", "text": format!("{said} ") });
        stage.offer(json!([part])).await;
        let queued = stage.queued("m6");
        assert_eq!(queued, [format!("It said: {MARK}.")], "{harness}");

        // A new process that no longer has the result withholds the long text whole, and so each part of it.
        let is_long = |row: &Value| row.to_string().contains(&filler);
        let at = rows.iter().position(is_long).unwrap();
        let mut stage = stage.restarted().await;
        stage.pass(&rows[at..], 1).await;
        let from = long.len() - BESIDE_SAID.len();
        let id = format!("{}:{from}", crate::sha256_hex(b"m4"));
        let part = json!({ "id": id, "role": "assistant", "text": BESIDE_SAID, "lead": "\n" });
        stage.offer(json!([part])).await;
        assert_eq!(stage.queued(&id), [MARK; 0], "{harness}");
    }
}

/// Pi's window queues an assistant's long text in parts. The text is looked through once for all of them, beside the few looks
/// of the other readers, and a part of which the mark alone is left is not queued. A look for each part goes over it 64 times.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_long_text_is_looked_through_once_for_all_its_parts() {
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
    let scanned = || repeated_lines::SCANNED_BYTES.load(std::sync::atomic::Ordering::Relaxed);
    let before = scanned();
    stage.pass(&rows, 0).await;
    assert!(
        scanned() - before < 12 * said.len(),
        "{}",
        scanned() - before
    );
    let queued = stage.queued(&crate::sha256_hex(b"m3"));
    assert!(
        queued.len() > 10 && queued[0].starts_with(MARK),
        "{}",
        queued.len()
    );
    assert!(!queued.contains(&MARK.to_owned()));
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
        let (_, answers, _) = walked(
            harness,
            rows,
            &BTreeMap::new(),
            &Default::default(),
            waits,
            &[],
        );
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
        for (rows, seen, from, is_known) in [
            (&rows, Some(at), at, true),
            (&rows, None, at, false),
            (&listing, Some(at), 0, false),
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
    }
}
