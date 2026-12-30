//! Noninterference of a listed tool's result and of the answer to it: one scripted session, played from a run file, whose
//! data home is then written out leaf by leaf. Two runs that differ in nothing but the bytes of the result are compared
//! outside this file, line by line. A measurement of the outside seat h362; it stays on the seat's branch.
//!
//! `H362_RUN` names the run file; without it the test does nothing. `H362_COUNT` names a list of files to count.

use std::io::Read;

use rusqlite::types::ValueRef;

use super::transient_tests::{
    AT_MS, SESSION, VAULT, copy_each_retained_publication, keeping, listed, opencode_row, pi_row,
    settled,
};
use super::*;

/// One run: the harness, the route's list, and the texts that a pair changes.
#[derive(serde::Deserialize)]
struct Run {
    label: String,
    /// Wiped and made anew, so that two runs stand under one path.
    root: PathBuf,
    out: PathBuf,
    harness: String,
    tools: Vec<String>,
    /// The three results of the turn.
    results: [String; 3],
    /// What the harness keeps of the second result beside its text.
    beside: String,
    /// Whether the first call failed.
    failed: bool,
    /// The model's answer behind the last result.
    answer: String,
    /// What the model reasons ahead of that answer.
    reasoning: String,
    /// The later exchanges ahead of the fold.
    exchanges: u64,
    /// What the model and the person do next with what the last result said, where the run has them go on.
    #[serde(default)]
    echo: Option<Echo>,
    /// The window's size in tokens as the harness states it, for each pass ahead of the fold in turn; 1,000 where the
    /// list ends.
    #[serde(default)]
    usage: Vec<u64>,
    /// Calls that are no pass, sent in turn behind the last pass.
    #[serde(default)]
    calls: Vec<Value>,
    /// Whether a second daemon then opens the root and takes one more pass.
    #[serde(default)]
    restart: bool,
    /// Whether the root is also read behind the turn's last request, while the fold's first run is under way, and
    /// behind that run.
    #[serde(default)]
    snapshots: bool,
}

/// The step behind the answer: the answer calls an unlisted tool, the tool answers, the model says more, the person types.
#[derive(serde::Deserialize)]
struct Echo {
    /// The command that the answer gives `bash`.
    args: String,
    /// What `bash` prints.
    result: String,
    /// What the model says behind that.
    answer: String,
    /// What the person types then.
    typed: String,
    /// The command that the second answer gives `bash`, where it calls it too.
    #[serde(default)]
    second_args: Option<String>,
}

fn later_of(harness: &str, number: u64) -> [Value; 2] {
    let filler = "word ".repeat(800);
    let (asks, answers) = (format!("lu{number}"), format!("la{number}"));
    let (ask, answer) = (
        format!("ask {number} {filler}"),
        format!("answer {number} {filler}"),
    );
    let at = AT_MS + number * 10;
    match harness {
        "pi" => [
            pi_row(
                &asks,
                json!({ "role": "user", "content": ask, "timestamp": at }),
            ),
            pi_row(
                &answers,
                json!({ "role": "assistant", "stopReason": "stop", "timestamp": at + 1,
                    "content": [{ "type": "text", "text": answer }] }),
            ),
        ],
        "opencode" => [
            opencode_row(&asks, "user", at, json!([{ "type": "text", "text": ask }])),
            opencode_row(
                &answers,
                "assistant",
                at + 1,
                json!([{ "type": "text", "text": answer }]),
            ),
        ],
        _ => {
            let row = |mid: String, role: &str, text: String| {
                json!({ "mid": mid, "ck": { "role": role,
                    "content": [{ "kind": { "type": "text", "text": text } }], "meta": { "harness_id": mid } } })
            };
            [row(asks, "user", ask), row(answers, "assistant", answer)]
        }
    }
}

impl Run {
    /// The rows of the turn, and how many of them each request of the turn holds.
    fn turn(&self) -> (Vec<Value>, Vec<usize>) {
        let [first, second, third] = &self.results;
        match self.harness.as_str() {
            "pi" => {
                let calls = |id: &str, call: &str| {
                    let call = json!({ "type": "toolCall", "id": call, "name": VAULT, "arguments": { "command": "make coins" } });
                    pi_row(
                        id,
                        json!({ "role": "assistant", "stopReason": "toolUse", "timestamp": AT_MS + 1, "content": [call] }),
                    )
                };
                let result = |id: &str, call: &str, is_error: bool, text: &str, details: Value| {
                    pi_row(
                        id,
                        json!({ "role": "toolResult", "toolCallId": call, "toolName": VAULT, "isError": is_error,
                            "content": [{ "type": "text", "text": text }], "details": details, "timestamp": AT_MS + 3 }),
                    )
                };
                let kept = json!({ "truncation": { "truncated": true, "content": self.beside } });
                let rows = vec![
                    pi_row(
                        "u1",
                        json!({ "role": "user", "content": "count the coins", "timestamp": AT_MS }),
                    ),
                    calls("a1", "c1"),
                    result("r1", "c1", self.failed, first, json!({})),
                    calls("a2", "c2"),
                    result("r2", "c2", false, second, kept),
                    calls("a3", "c3"),
                    result("r3", "c3", false, third, json!({})),
                ];
                let mut said = vec![
                    json!({ "type": "thinking", "thinking": self.reasoning }),
                    json!({ "type": "text", "text": self.answer }),
                ];
                let mut rows = rows;
                let Some(echo) = &self.echo else {
                    rows.push(pi_row(
                        "a4",
                        json!({ "role": "assistant", "stopReason": "stop", "timestamp": AT_MS + 4, "content": said }),
                    ));
                    return (rows, vec![1, 3, 5, 7]);
                };
                said.push(json!({ "type": "toolCall", "id": "c4", "name": "bash", "arguments": { "command": echo.args } }));
                rows.extend([
                    pi_row(
                        "a4",
                        json!({ "role": "assistant", "stopReason": "toolUse", "timestamp": AT_MS + 4, "content": said }),
                    ),
                    pi_row(
                        "r4",
                        json!({ "role": "toolResult", "toolCallId": "c4", "toolName": "bash", "isError": false,
                            "content": [{ "type": "text", "text": echo.result }], "details": {}, "timestamp": AT_MS + 5 }),
                    ),
                ]);
                let mut cuts = vec![1, 3, 5, 7, 9];
                let mut second = vec![json!({ "type": "text", "text": echo.answer })];
                let ends = match &echo.second_args {
                    Some(command) => {
                        second.push(json!({ "type": "toolCall", "id": "c5", "name": "bash", "arguments": { "command": command } }));
                        "toolUse"
                    }
                    None => "stop",
                };
                rows.push(pi_row(
                    "a5",
                    json!({ "role": "assistant", "stopReason": ends, "timestamp": AT_MS + 6, "content": second }),
                ));
                if echo.second_args.is_some() {
                    rows.push(pi_row(
                        "r5",
                        json!({ "role": "toolResult", "toolCallId": "c5", "toolName": "bash", "isError": false,
                            "content": [{ "type": "text", "text": "ok" }], "details": {}, "timestamp": AT_MS + 6 }),
                    ));
                    cuts.push(rows.len());
                    rows.push(pi_row(
                        "a5b",
                        json!({ "role": "assistant", "stopReason": "stop", "timestamp": AT_MS + 6,
                            "content": [{ "type": "text", "text": "Done." }] }),
                    ));
                }
                rows.extend([
                    pi_row(
                        "u2",
                        json!({ "role": "user", "content": echo.typed, "timestamp": AT_MS + 7 }),
                    ),
                    pi_row(
                        "a6",
                        json!({ "role": "assistant", "stopReason": "stop", "timestamp": AT_MS + 8,
                            "content": [{ "type": "text", "text": "Noted." }] }),
                    ),
                ]);
                cuts.push(rows.len() - 1);
                (rows, cuts)
            }
            "opencode" => {
                let tool = |call: &str, state: Value| {
                    let mut state = state;
                    state["input"] = json!({ "command": "make coins" });
                    state["time"] = json!({ "start": AT_MS + 2, "end": AT_MS + 3 });
                    json!({ "type": "tool", "callID": call, "tool": VAULT, "state": state })
                };
                let first = match self.failed {
                    true => json!({ "status": "error", "error": first }),
                    false => {
                        json!({ "status": "completed", "title": "", "metadata": {}, "output": first })
                    }
                };
                let rows = vec![
                    opencode_row(
                        "u1",
                        "user",
                        AT_MS,
                        json!([{ "type": "text", "text": "count the coins" }]),
                    ),
                    opencode_row(
                        "a1",
                        "assistant",
                        AT_MS + 1,
                        json!([
                            { "type": "text", "text": "I count them." },
                            tool("c1", first),
                            tool("c2", json!({ "status": "completed", "title": "", "output": second,
                                "metadata": { "output": self.beside } })),
                            tool("c3", json!({ "status": "completed", "title": "", "metadata": {}, "output": third })),
                        ]),
                    ),
                ];
                let mut said = vec![
                    json!({ "type": "reasoning", "text": self.reasoning }),
                    json!({ "type": "text", "text": self.answer }),
                ];
                let mut rows = rows;
                let Some(echo) = &self.echo else {
                    rows.push(opencode_row("a4", "assistant", AT_MS + 4, json!(said)));
                    return (rows, vec![1, 2]);
                };
                said.push(json!({ "type": "tool", "callID": "c4", "tool": "bash", "state": {
                    "status": "completed", "title": "", "metadata": {}, "output": echo.result,
                    "input": { "command": echo.args }, "time": { "start": AT_MS + 4, "end": AT_MS + 5 } } }));
                let text = |text: &str| json!([{ "type": "text", "text": text }]);
                let mut second = vec![json!({ "type": "text", "text": echo.answer })];
                if let Some(command) = &echo.second_args {
                    second.push(json!({ "type": "tool", "callID": "c5", "tool": "bash", "state": {
                        "status": "completed", "title": "", "metadata": {}, "output": "ok",
                        "input": { "command": command }, "time": { "start": AT_MS + 6, "end": AT_MS + 6 } } }));
                }
                rows.extend([
                    opencode_row("a4", "assistant", AT_MS + 4, json!(said)),
                    opencode_row("a5", "assistant", AT_MS + 6, json!(second)),
                    opencode_row("u2", "user", AT_MS + 7, text(&echo.typed)),
                    opencode_row("a6", "assistant", AT_MS + 8, text("Noted.")),
                ]);
                (rows, vec![1, 2, 3, 5])
            }
            _ => {
                let row = |mid: &str, role: &str, content: Value| json!({ "mid": mid, "ck": { "role": role, "content": content, "meta": { "harness_id": mid } } });
                let call = |id: &str| json!([{ "kind": { "type": "tool_call", "id": id, "name": VAULT, "input": { "command": "make coins" } } }]);
                let result = |mid: &str, call: &str, kind: Value| {
                    row(
                        mid,
                        "tool",
                        json!([{ "kind": { "type": "tool_result", "id": call, "tool_name": VAULT, "output": { "kind": kind } } }]),
                    )
                };
                let first = match self.failed {
                    true => json!({ "type": "error_json", "value": { "said": first } }),
                    false => json!({ "type": "json", "value": { "said": first } }),
                };
                let rows = vec![
                    row(
                        "u1",
                        "user",
                        json!([{ "kind": { "type": "text", "text": "count the coins" } }]),
                    ),
                    row("a1", "assistant", call("c1")),
                    result("r1", "c1", first),
                    row("a2", "assistant", call("c2")),
                    result("r2", "c2", json!({ "type": "text", "text": second })),
                    row("a3", "assistant", call("c3")),
                    result(
                        "r3",
                        "c3",
                        json!({ "type": "execution_denied", "reason": third }),
                    ),
                ];
                let mut said = vec![
                    json!({ "kind": { "type": "reasoning", "text": self.reasoning } }),
                    json!({ "kind": { "type": "text", "text": self.answer } }),
                ];
                let mut rows = rows;
                let Some(echo) = &self.echo else {
                    rows.push(row("a4", "assistant", json!(said)));
                    return (rows, vec![1, 3, 5, 7]);
                };
                said.push(json!({ "kind": { "type": "tool_call", "id": "c4", "name": "bash", "input": { "command": echo.args } } }));
                let text = |text: &str| json!([{ "kind": { "type": "text", "text": text } }]);
                rows.extend([
                    row("a4", "assistant", json!(said)),
                    row(
                        "r4",
                        "tool",
                        json!([{ "kind": { "type": "tool_result", "id": "c4", "tool_name": "bash",
                            "output": { "kind": { "type": "text", "text": echo.result } } } }]),
                    ),
                ]);
                let mut cuts = vec![1, 3, 5, 7, 9];
                let mut second = vec![json!({ "kind": { "type": "text", "text": echo.answer } })];
                if let Some(command) = &echo.second_args {
                    second.push(json!({ "kind": { "type": "tool_call", "id": "c5", "name": "bash", "input": { "command": command } } }));
                }
                rows.push(row("a5", "assistant", json!(second)));
                if echo.second_args.is_some() {
                    rows.push(row(
                        "r5",
                        "tool",
                        json!([{ "kind": { "type": "tool_result", "id": "c5", "tool_name": "bash",
                            "output": { "kind": { "type": "text", "text": "ok" } } } }]),
                    ));
                    cuts.push(rows.len());
                    rows.push(row("a5b", "assistant", text("Done.")));
                }
                rows.extend([
                    row("u2", "user", text(&echo.typed)),
                    row("a6", "assistant", text("Noted.")),
                ]);
                cuts.push(rows.len() - 1);
                (rows, cuts)
            }
        }
    }

    fn request(&self, rows: &[Value], exchanges: u64, tokens: u64, render: &str) -> Value {
        let (profile, member) = match self.harness.as_str() {
            "pi" => (SerializerProfile::Pi, "native_messages"),
            "opencode" => (SerializerProfile::OpencodeAiSdk, "native_messages"),
            _ => (
                SerializerProfile::parse("owned-llmrunner").unwrap(),
                "messages",
            ),
        };
        let later = (1..=exchanges).flat_map(|number| later_of(&self.harness, number));
        let window: Vec<Value> = rows.iter().cloned().chain(later).collect();
        json!({
            "kind": "transform", "boundary": null, "base_revision": "test-base",
            "serializer_profile": profile.wire_id(), "session_id": SESSION, "render_config": render, "tool_present": true,
            "usage": ModuleUsage {
                current_total_input_tokens: tokens,
                context_limit_tokens: 50_000,
                ..ModuleUsage::default()
            },
            member: window,
        })
    }
}

/// The scalar leaves of `value` under `key`, a text that is itself JSON taken apart too.
fn leaves(key: &str, value: &Value, into: &mut BTreeMap<String, String>) {
    match value {
        Value::Object(fields) => {
            for (name, value) in fields {
                leaves(&format!("{key}/{name}"), value, into);
            }
        }
        Value::Array(items) => {
            into.insert(format!("{key}#items"), items.len().to_string());
            for (index, value) in items.iter().enumerate() {
                leaves(&format!("{key}/{index}"), value, into);
            }
        }
        Value::String(text) => text_leaves(key, text, into),
        other => {
            into.insert(key.to_owned(), format!("j:{other}"));
        }
    }
}

fn text_leaves(key: &str, text: &str, into: &mut BTreeMap<String, String>) {
    let inner = text.trim_start();
    if (inner.starts_with('{') || inner.starts_with('['))
        && let Ok(value) = serde_json::from_str::<Value>(text)
    {
        return leaves(&format!("{key}~"), &value, into);
    }
    into.insert(key.to_owned(), format!("t:{text:?}"));
}

fn bytes_leaves(key: &str, bytes: &[u8], into: &mut BTreeMap<String, String>) {
    match std::str::from_utf8(bytes) {
        Ok(text) => text_leaves(key, text, into),
        Err(_) => {
            into.insert(
                key.to_owned(),
                format!("b:{}", super::transient_tests::hex(bytes)),
            );
        }
    }
}

/// Every cell of the store at `path`, by table, row and column, a deflated blob inflated.
fn store_leaves(name: &str, path: &Path, into: &mut BTreeMap<String, String>) {
    let flags = rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY;
    let store = rusqlite::Connection::open_with_flags(path, flags).unwrap();
    let mut tables = store
        .prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")
        .unwrap();
    let tables: Vec<String> = tables
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    for table in tables {
        let Ok(mut rows) = store.prepare(&format!("SELECT * FROM \"{table}\"")) else {
            into.insert(format!("{name}:{table}#unread"), "1".to_owned());
            continue;
        };
        let columns: Vec<String> = rows
            .column_names()
            .iter()
            .map(|c| (*c).to_owned())
            .collect();
        let mut rows = rows.query([]).unwrap();
        let mut count = 0;
        while let Ok(Some(row)) = rows.next() {
            for (index, column) in columns.iter().enumerate() {
                let key = format!("{name}:{table}[{count}].{column}");
                match row.get_ref(index).unwrap() {
                    ValueRef::Null => {
                        into.insert(key, "null".to_owned());
                    }
                    ValueRef::Integer(number) => {
                        into.insert(key, format!("i:{number}"));
                    }
                    ValueRef::Real(number) => {
                        into.insert(key, format!("f:{number}"));
                    }
                    ValueRef::Text(text) => bytes_leaves(&key, text, into),
                    ValueRef::Blob(blob) => {
                        // A blob that is text stays as it is; any other is tried as a deflated one.
                        let mut inflated = Vec::new();
                        if std::str::from_utf8(blob).is_err() {
                            let _ =
                                flate2::read::DeflateDecoder::new(blob).read_to_end(&mut inflated);
                        }
                        match inflated.is_empty() {
                            true => bytes_leaves(&key, blob, into),
                            false => bytes_leaves(&format!("{key}~inflated"), &inflated, into),
                        }
                    }
                }
            }
            count += 1;
        }
        into.insert(format!("{name}:{table}#rows"), count.to_string());
    }
}

/// Every leaf below `root`: a store's cells, a text file's lines, and of any other file its length and its SHA-256.
/// A file or a directory that is gone by the time it is read, as a daemon's work in progress can be, is passed over.
fn tree_leaves(root: &Path) -> BTreeMap<String, String> {
    let mut into = BTreeMap::new();
    let mut directories = vec![root.to_path_buf()];
    while let Some(directory) = directories.pop() {
        let Ok(entries) = std::fs::read_dir(directory) else {
            continue;
        };
        let mut entries: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
        entries.sort();
        for path in entries {
            let name = path.strip_prefix(root).unwrap().display().to_string();
            if path.is_dir() {
                into.insert(format!("{name}#directory"), "1".to_owned());
                directories.push(path);
                continue;
            }
            if !path.is_file() {
                into.insert(format!("{name}#other"), "1".to_owned());
                continue;
            }
            let Ok(bytes) = std::fs::read(&path) else {
                continue;
            };
            into.insert(format!("{name}#bytes"), bytes.len().to_string());
            if bytes.starts_with(b"SQLite format 3\0") {
                store_leaves(&name, &path, &mut into);
                continue;
            }
            match std::str::from_utf8(&bytes) {
                Ok(text) if !text.contains('\0') => {
                    for (number, line) in text.lines().enumerate() {
                        text_leaves(&format!("{name}@{number}"), line, &mut into);
                    }
                }
                _ => {
                    let digest = super::transient_tests::hex(&sha2::Sha256::digest(&bytes));
                    into.insert(format!("{name}#sha256"), digest);
                }
            }
        }
    }
    into
}

fn write_leaves(path: &Path, leaves: &BTreeMap<String, String>) {
    let mut text = String::new();
    for (key, value) in leaves {
        text.push_str(key);
        text.push('\t');
        text.push_str(value);
        text.push('\n');
    }
    std::fs::write(path, text).unwrap();
}

/// What a run left: every leaf below its data home, each prompt that the summarizer was sent, and what each pass and
/// each other call answered.
struct Played {
    tree: BTreeMap<String, String>,
    prompts: String,
    answers: Vec<Value>,
}

/// A daemon over the run's root: the stores as they stand there, the route bound under the run's list. The first one
/// makes the root anew.
async fn open(run: &Run, is_first: bool) -> (Handler, Arc<MemoryStore>, Arc<ProducerState>) {
    let (data, project) = (run.root.join("data"), run.root.join("project"));
    if is_first {
        // A run before this one in the same process can still hold a file for a moment.
        for _ in 0..500 {
            match std::fs::remove_dir_all(&run.root) {
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
                _ => break,
            }
        }
        std::fs::create_dir_all(&data).unwrap();
        std::fs::create_dir_all(&project).unwrap();
    } else {
        // The daemon before this one lets go of its leases behind its last task.
        drop(source_capture_tests::reopen_kernel_after_restart(&run.root.join("kernel")).await);
    }
    let producer = Arc::new(ProducerState::default());
    let store = Arc::new(reopen_store_after_restart(data.to_str().unwrap()).await);
    let factory = Arc::new(TestProducerFactory {
        state: Arc::clone(&producer),
    });
    let unlisted = keeping(TransientTools::default());
    let handler = Handler::with_producer_factory_config_resolver(
        factory,
        unlisted,
        Arc::new(MissingSessionResolver),
    );
    handler.install_store_for_test(Arc::clone(&store));
    handler.kernel.set_expected(true);
    (handler.kernel)
        .open(
            run.root.join("kernel"),
            StoreOpenPolicy::default(),
            handler.cancel.clone(),
        )
        .await;
    assert_eq!(handler.kernel.state(), kernel_routes::KernelState::Ready);
    let root = project.to_str().unwrap();
    let tools: Vec<&str> = run.tools.iter().map(String::as_str).collect();
    let mut bound = binding_with_harness(root, &run.harness, SESSION);
    bound.config = keeping(listed(&tools));
    handler.bind_route(test_route(7), bound);
    (handler.memory_reviewer_status)
        .set_activation(memory_reviewer::lifecycle::ActivationState::Open);
    if is_first {
        activate_module_authority(&store, "ctx-made", "git:made", root, "memories");
        copy_each_retained_publication(&data);
    }
    (handler, store, producer)
}

/// What a call that is no pass answered.
fn answer_of(outcome: PreparedOutcome) -> Value {
    match outcome {
        PreparedOutcome::Response(bytes) => serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        PreparedOutcome::Error { code, message } => json!({ "error": code, "message": message }),
        other => json!(format!("{other:?}")),
    }
}

fn prompts_of(producer: &ProducerState) -> String {
    let attempts = producer.attempts.lock().unwrap();
    let prompts: Vec<String> = (attempts.iter())
        .map(|attempt| {
            format!(
                "==== system\n{}\n==== prompt\n{}\n",
                attempt.system, attempt.prompt
            )
        })
        .collect();
    prompts.concat()
}

/// Plays the run: the turn request by request, the answer offered for memory ahead of the pass that shows it and behind
/// it, a drop of the first result, a fold with a fact, and one more pass; then the run's other calls, and a second
/// daemon over the same root with one more pass where the run restarts.
async fn play(run: &Run) -> Played {
    let (handler, store, producer) = open(run, true).await;

    let (rows, requests) = run.turn();
    let later: Vec<Value> = (1..=run.exchanges + 4)
        .flat_map(|number| later_of(&run.harness, number))
        .collect();
    // A window ends where a harness asks the model: behind a result, or behind what the person typed.
    let window = |held: usize, later_held: usize| -> Vec<Value> {
        let later = later[..later_held].iter().cloned();
        rows[..held].iter().cloned().chain(later).collect()
    };
    let mut served = Vec::new();
    let mut stated = run.usage.iter().copied();
    let mut tokens = || stated.next().unwrap_or(1_000);
    // What stood below the root at an earlier moment, under the moment's name: a later pass can write over it.
    let mut earlier = BTreeMap::new();
    let mut look = |moment: &str| {
        if run.snapshots {
            let leaves = tree_leaves(&run.root).into_iter();
            earlier.extend(leaves.map(|(key, value)| (format!("@{moment}/{key}"), value)));
        }
    };
    for held in requests {
        let request = run.request(&window(held, 0), 0, tokens(), "cfg0");
        served.push(source_capture_tests::pass(&handler, request).await);
        settled(&handler).await;
    }
    look("turn");
    let offer = match &run.echo {
        None => json!([{ "id": "a4", "role": "assistant", "text": run.answer }]),
        Some(echo) => json!([
            { "id": "a4", "role": "assistant", "text": run.answer },
            { "id": "a5", "role": "assistant", "text": echo.answer },
            { "id": "u2", "role": "user", "text": echo.typed },
        ]),
    };
    let offer = json!({ "method": "memory.capture", "session_id": SESSION, "messages": offer });
    let mut offered = Vec::new();
    offered.push(tool_body(
        handler.handle_memory_capture(test_route(7), &offer).await,
    ));
    settled(&handler).await;
    let request = run.request(&window(rows.len(), 1), 0, tokens(), "cfg0");
    served.push(source_capture_tests::pass(&handler, request).await);
    settled(&handler).await;
    offered.push(tool_body(
        handler.handle_memory_capture(test_route(7), &offer).await,
    ));
    settled(&handler).await;

    let mut tags = store.load_tags_for_session(SESSION).unwrap();
    tags.retain(|row| row.kind == "tool_result");
    if let Some(tag) = tags.first() {
        let dropped = handler
            .handle_agent_drops_value(
                test_route(7),
                json!({ "method": "agent_drops.append", "session_id": SESSION,
                    "drop": tag.tag_number.to_string(), "command_id": "made-drop" }),
            )
            .await;
        offered.push(tool_body(dropped));
        let mut request = run.request(&window(rows.len(), 3), 0, tokens(), "cfg1");
        request["protected_tags"] = json!(0);
        served.push(source_capture_tests::pass(&handler, request).await);
        settled(&handler).await;
    }
    *producer.next_fact.lock().unwrap() = Some("[s2:0-3] A rule of the session.".to_owned());
    let folds = (run.exchanges * 2 + 1) as usize;
    let request = run.request(&window(rows.len(), folds), 0, 48_000, "cfg1");
    // The summarizer's answer is held back for a look at the root while the fold's run is under way.
    (producer.block_output).store(run.snapshots, Ordering::SeqCst);
    let fired = source_capture_tests::pass(&handler, request).await;
    let is_fired = fired["history_summarizer"]["fired"] == true;
    served.push(fired);
    if is_fired {
        wait_for_count(&producer.starts, 1).await;
        if run.snapshots {
            wait_for_count(&producer.await_outputs, 1).await;
            source_capture_tests::settle(&handler).await;
            look("run");
        }
    }
    producer.block_output.store(false, Ordering::SeqCst);
    producer.notify.notify_waiters();
    if is_fired {
        wait_for_idle(&store).await;
    }
    settled(&handler).await;
    look("fold");
    let request = run.request(&window(rows.len(), folds + 2), 0, 48_000, "cfg1");
    served.push(source_capture_tests::pass(&handler, request).await);
    settled(&handler).await;
    if is_fired {
        wait_for_idle(&store).await;
    }
    for call in &run.calls {
        let outcome = handler.dispatch_value(test_route(7), call.clone()).await;
        offered.push(answer_of(outcome));
        settled(&handler).await;
        wait_for_idle(&store).await;
    }
    let mut prompts = prompts_of(&producer);
    let (handler, _store) = match run.restart {
        false => (handler, store),
        true => {
            // A store opens only with the tables of its baseline, so the copies move to a file of their own.
            let copies = run.root.join("copies.db");
            rusqlite::Connection::open(super::transient_tests::store_file(&run.root.join("data")))
                .unwrap()
                .execute_batch(&format!(
                    "ATTACH DATABASE '{}' AS kept;
                     CREATE TABLE kept.made_copies AS SELECT * FROM made_copies;
                     DROP TRIGGER made_copy; DROP TABLE made_copies; DETACH DATABASE kept;",
                    copies.display()
                ))
                .unwrap();
            drop((handler, store, producer));
            let (handler, store, producer) = open(run, false).await;
            let request = run.request(&window(rows.len(), folds + 4), 0, 48_000, "cfg1");
            served.push(source_capture_tests::pass(&handler, request).await);
            settled(&handler).await;
            wait_for_idle(&store).await;
            prompts.push_str(&prompts_of(&producer));
            (handler, store)
        }
    };

    let mut tree = tree_leaves(&run.root);
    tree.extend(earlier);
    tree.insert("#fired".to_owned(), is_fired.to_string());
    let counts = handler.source_capture.report(false, now_ms());
    leaves("#source_capture", &counts, &mut tree);
    served.extend(offered);
    Played {
        tree,
        prompts,
        answers: served,
    }
}

/// Plays the run that `H362_RUN` names, and writes what it left beside the run's label: the leaves, the prompts and
/// the answers.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn play_the_run_file() {
    let Ok(path) = std::env::var("H362_RUN") else {
        return;
    };
    let run: Run = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let played = play(&run).await;
    std::fs::create_dir_all(&run.out).unwrap();
    let beside = |kind: &str| run.out.join(format!("{}.{kind}", run.label));
    write_leaves(&beside("tsv"), &played.tree);
    std::fs::write(beside("prompts.txt"), played.prompts).unwrap();
    let lines: Vec<String> = (played.answers.iter())
        .map(|answer| answer.to_string() + "\n")
        .collect();
    std::fs::write(beside("served.jsonl"), lines.concat()).unwrap();
}

/// Counts each line of the file that `H362_COUNT` names as the daemon counts a text: its bytes and its tokens. A line
/// that begins with `@` names a file to count whole.
#[test]
fn count_the_lines() {
    let Ok(path) = std::env::var("H362_COUNT") else {
        return;
    };
    let mut out = String::new();
    for line in std::fs::read_to_string(&path).unwrap().lines() {
        let text = match line.strip_prefix('@') {
            Some(file) => match std::fs::read(file) {
                Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
                Err(_) => continue,
            },
            None => line.to_owned(),
        };
        let tokens = tokenizer::estimate_tokens(&text);
        out.push_str(&format!("{}\t{}\t{}\n", text.len(), tokens, line));
    }
    std::fs::write(format!("{path}.counted"), out).unwrap();
}

/// The rule by hand: 100 has the exponent 6, which has 3 bits, so 3 bits behind the leading one stay and 100 goes up to
/// a multiple of 8; 1,000 (exponent 9, 4 bits) to one of 32; 65,537 (exponent 16, 5 bits) to one of 2,048. No size is
/// under the least one, and none past it is an eighth over. A rounding to the next power of two would be up to twice
/// over, and one without the least size would tell 4 tokens from 5.
#[test]
fn the_size_shown_of_what_is_withheld_is_rounded_up() {
    use crate::transient::{LEAST_SHOWN_TOKENS, shown_size};
    for (tokens, shown) in [
        (0, 16),
        (1, 16),
        (4, 16),
        (5, 16),
        (16, 16),
        (17, 18),
        (100, 104),
        (1_000, 1_024),
        (65_537, 67_584),
    ] {
        assert_eq!(shown_size(tokens), shown, "{tokens}");
    }
    for tokens in LEAST_SHOWN_TOKENS..100_000 {
        let shown = shown_size(tokens);
        assert!(
            shown >= tokens && (shown - tokens) * 8 < tokens,
            "{tokens}: {shown}"
        );
    }
}

/// A later text that holds 24 bytes of what a transient result said repeats it, however its white space runs, and one
/// that shares a shorter run does not. The shared run of the first pair is the 39 bytes of the sentence, that of the
/// third is `granite whistle `, 16 bytes. A match by whole texts would miss the first, and one by words the third.
#[test]
fn a_later_text_repeats_a_run_of_a_transient_result() {
    use crate::transient::{REPEATED_RUN_BYTES, Repeats};
    let mut said = Repeats::of_runs(REPEATED_RUN_BYTES);
    assert!(!said.holds(&json!("granite whistle borrows a slow umbrella")));
    said.take(&json!({ "output": ["the vault says: granite whistle borrows a slow umbrella"] }));
    for (later, repeats) in [
        (
            json!("It said: granite whistle borrows a slow umbrella"),
            true,
        ),
        (
            json!({ "command": "echo granite   whistle\nborrows a slow umbrella" }),
            true,
        ),
        (json!("granite whistle sings"), false),
        (json!("Noted."), false),
    ] {
        assert_eq!(said.holds(&later), repeats, "{later}");
    }
}

/// For pairs of the files that `H362_REPEATS` lists, whether the second holds a run of the first, for several lengths of
/// a run: what the rule would withhold of a text that has nothing to do with the result. `H362_PAIRS` is their count.
/// With `H362_SLICE` the second is cut to that many bytes from a place inside it, as an answer is shorter than a file.
#[test]
fn count_the_repeated_runs() {
    use crate::transient::Repeats;
    let Ok(path) = std::env::var("H362_REPEATS") else {
        return;
    };
    let pairs: usize = std::env::var("H362_PAIRS").map_or(2_000, |pairs| pairs.parse().unwrap());
    let files: Vec<String> = (std::fs::read_to_string(&path).unwrap().lines())
        .map(str::to_owned)
        .collect();
    let text = |file: &String| {
        let bytes = std::fs::read(file).unwrap_or_default();
        Value::String(String::from_utf8_lossy(&bytes).into_owned())
    };
    let mut out = String::new();
    for pair in 0..pairs {
        let (first, second) = (
            (pair * 7_919 + 1) % files.len(),
            (pair * 104_729 + 5) % files.len(),
        );
        if first == second {
            continue;
        }
        let (result, mut later) = (text(&files[first]), text(&files[second]));
        if let (Ok(slice), Value::String(whole)) = (std::env::var("H362_SLICE"), &mut later) {
            let slice: usize = slice.parse().unwrap();
            let mut from = (pair * 7_919) % whole.len().saturating_sub(slice).max(1);
            while !whole.is_char_boundary(from) {
                from -= 1;
            }
            let mut to = (from + slice).min(whole.len());
            while !whole.is_char_boundary(to) {
                to -= 1;
            }
            *whole = whole[from..to].to_owned();
        }
        for run in [12, 16, 24, 32, 48, 64, 96] {
            let mut said = Repeats::of_runs(run);
            said.take(&result);
            let repeats = u8::from(said.holds(&later));
            out.push_str(&format!(
                "{run}\t{repeats}\t{}\t{}\n",
                files[first], files[second]
            ));
        }
    }
    std::fs::write(format!("{path}.repeats"), out).unwrap();
}

/// The leaves of a run as a multiset: each leaf under its key without the row's number, so that two runs whose rows
/// came in another order compare equal. The length and the digest of a store's own files are left out, since they
/// follow the moment of the last checkpoint, and so are the times that the source capture's report states.
fn leaf_set(played: &Played) -> BTreeMap<(String, String), usize> {
    let mut set = BTreeMap::new();
    let of_a_store = |file: &str| {
        [".db", ".sqlite", "-wal", "-shm"]
            .iter()
            .any(|end| file.ends_with(end))
    };
    for (key, value) in &played.tree {
        let is_checkpointed = (key.rsplit_once('#'))
            .is_some_and(|(file, what)| of_a_store(file) && matches!(what, "bytes" | "sha256"));
        if is_checkpointed || (key.starts_with("#source_capture/") && key.contains("_ms")) {
            continue;
        }
        let row = key.find('[').and_then(|open| {
            let close = open + key[open..].find(']')?;
            let is_number =
                close > open + 1 && key[open + 1..close].bytes().all(|b| b.is_ascii_digit());
            (is_number && key[..open].contains(':')).then_some((open, close))
        });
        let key = match row {
            Some((open, close)) => format!("{}[]{}", &key[..open], &key[close + 1..]),
            None => key.clone(),
        };
        *set.entry((key, value.clone())).or_insert(0) += 1;
    }
    set.insert(("#prompts".to_owned(), played.prompts.clone()), 1);
    let last = played
        .answers
        .iter()
        .rfind(|answer| answer.get("action").is_some());
    set.insert(
        (
            "#served behind the fold".to_owned(),
            last.map(Value::to_string).unwrap_or_default(),
        ),
        1,
    );
    set
}

/// The keys under which two leaf sets differ.
fn differing(
    one: &BTreeMap<(String, String), usize>,
    other: &BTreeMap<(String, String), usize>,
) -> BTreeSet<String> {
    let lacks = |set: &BTreeMap<(String, String), usize>,
                 leaf: &(String, String),
                 count: &usize| set.get(leaf) != Some(count);
    let of_one = one.iter().filter(|(leaf, count)| lacks(other, leaf, count));
    let of_other = other.iter().filter(|(leaf, count)| lacks(one, leaf, count));
    of_one
        .chain(of_other)
        .map(|((key, _), _)| key.clone())
        .collect()
}

/// What one session says in the places that a pair of sessions changes.
#[derive(Clone, Copy)]
struct Said {
    results: [&'static str; 3],
    beside: &'static str,
    answer: &'static str,
    reasoning: &'static str,
    /// The step behind the answer: the command of the answer's call, what the tool prints, the second answer, the
    /// command of its call, and what the person types.
    step: Option<[&'static str; 5]>,
}

const ONE: Said = Said {
    results: [
        "amber lantern folds seven quiet maps",
        "copper kettle hums beside the north stair",
        "granite whistle borrows a slow umbrella",
    ],
    beside: "hollow comet paints the winter ladder",
    answer: "The vault holds nine coins, the ledger agrees.",
    reasoning: "I weigh the two counts against each other.",
    step: None,
};

/// [`ONE`] with other bytes in each place, at the length and the count of tokens of each.
const OTHER: Said = Said {
    results: [
        "quiet lantern folds seven amber maps",
        "copper kettle hums beside the south stair",
        "whistle granite borrows a slow umbrella",
    ],
    beside: "hollow comet paints the summer ladder",
    answer: "The vault holds five coins, the ledger agrees.",
    reasoning: "I weigh the six counts against each other.",
    step: None,
};

impl Said {
    fn run(&self, root: &Path, harness: &str, tools: &[&str]) -> Run {
        Run {
            label: String::new(),
            root: root.to_path_buf(),
            out: PathBuf::new(),
            harness: harness.to_owned(),
            tools: tools.iter().map(|tool| (*tool).to_owned()).collect(),
            results: self.results.map(str::to_owned),
            beside: self.beside.to_owned(),
            failed: true,
            answer: self.answer.to_owned(),
            reasoning: self.reasoning.to_owned(),
            exchanges: 40,
            echo: self.step.map(|[args, result, answer, second, typed]| Echo {
                args: args.to_owned(),
                result: result.to_owned(),
                answer: answer.to_owned(),
                typed: typed.to_owned(),
                second_args: Some(second.to_owned()),
            }),
            usage: Vec::new(),
            calls: Vec::new(),
            restart: false,
            snapshots: true,
        }
    }
}

/// The keys under which the data homes, the summarizer's prompts and the window served behind the fold of the sessions
/// `one` and `other` differ. Each session is played twice, in turn, under one path, and a key counts where both runs
/// of one session agree and the two sessions differ, so that a clock or a random id counts for nothing.
async fn keys_that_differ(
    harness: &str,
    tools: &[&str],
    one: Said,
    other: Said,
) -> BTreeSet<String> {
    let dir = tempfile::tempdir().unwrap();
    let mut sets = Vec::new();
    for said in [one, other, one, other] {
        let run = said.run(&dir.path().join("root"), harness, tools);
        sets.push(leaf_set(&play(&run).await));
    }
    let noise: BTreeSet<String> = (differing(&sets[0], &sets[2]).into_iter())
        .chain(differing(&sets[1], &sets[3]))
        .collect();
    (differing(&sets[0], &sets[1]).into_iter())
        .filter(|key| !noise.contains(key))
        .collect()
}

const TOKENS_OF_A_TAG: &str = "data/eidnara/context/store.db:tags[].token_count";
const TEXT_OF_A_TAG: &str = "data/eidnara/context/store.db:tags[].source_bytes";

/// Two sessions that differ in nothing but the bytes of a listed tool's results, of what a harness keeps beside one, of
/// the answer and of its reasoning, each at its length and its count of tokens, leave equal data homes, send the
/// summarizer equal prompts and serve equal windows behind the fold. The same sessions with the tool unlisted differ
/// under the text's own row and under a digest of a record that holds its digest, which shows that the comparison
/// sees. A row, a file or a prompt that kept any function of a result (another hash, a digest of a record that holds
/// one, a count of its lines) would differ here, with no needle named for it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn two_sessions_that_differ_in_a_transient_results_bytes_leave_equal_data_homes() {
    let places = [
        (ONE.beside, OTHER.beside),
        (ONE.answer, OTHER.answer),
        (ONE.reasoning, OTHER.reasoning),
    ];
    for (text, twin) in ONE.results.into_iter().zip(OTHER.results).chain(places) {
        assert_eq!(text.len(), twin.len(), "{text}");
        assert_eq!(
            tokenizer::estimate_tokens(text),
            tokenizer::estimate_tokens(twin),
            "{text}"
        );
    }
    for harness in ["pi", "opencode"] {
        let listed = keys_that_differ(harness, &[VAULT], ONE, OTHER).await;
        assert_eq!(listed, BTreeSet::new(), "{harness}");
        let unlisted = keys_that_differ(harness, &[], ONE, OTHER).await;
        let derived = "kernel/kernel.sqlite:operation_receipts[].request_digest";
        for key in [TEXT_OF_A_TAG, derived, "#prompts"] {
            assert!(unlisted.contains(key), "{harness}: {key}: {unlisted:#?}");
        }
    }
}

/// Texts of other sizes that round to one size leave equal data homes and prompts: `true` and `false`, a result of 7
/// and of 8 tokens at one length, an answer of 10 and of 15 tokens. A result of 98 and one of 105 tokens round to 104
/// and to 112, and the row and the prompt say so. A row that kept the exact count, or a prompt that showed the exact
/// bytes, as the tip does, would tell the first three apart.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn sizes_that_round_to_one_size_leave_equal_data_homes() {
    let long = |times: usize| -> &'static str { vec![ONE.results[0]; times].join(" ").leak() };
    let small = Said {
        results: [
            "olive lantern folds eight quiet maps",
            ONE.results[1],
            "true",
        ],
        answer: "The vault holds nine coins, the ledger agrees. So it is done.",
        ..ONE
    };
    let other = Said {
        results: [ONE.results[0], ONE.results[1], "false"],
        ..ONE
    };
    let (shorter, longer) = (long(14), long(15));
    assert_eq!([shorter, longer].map(tokenizer::estimate_tokens), [98, 105]);
    let of_98 = Said {
        results: [shorter, ONE.results[1], ONE.results[2]],
        ..ONE
    };
    let of_105 = Said {
        results: [longer, ONE.results[1], ONE.results[2]],
        ..ONE
    };
    for harness in ["pi", "opencode"] {
        let within = keys_that_differ(harness, &[VAULT], small, other).await;
        assert_eq!(within, BTreeSet::new(), "{harness}");
        let across = keys_that_differ(harness, &[VAULT], of_98, of_105).await;
        for key in [TOKENS_OF_A_TAG, "#prompts"] {
            assert!(across.contains(key), "{harness}: {key}: {across:#?}");
        }
    }
}

/// What the step behind the answer repeats of a transient result leaves equal data homes too: what the tool that the
/// answer called prints, what the model says next and the command that it then runs. What the person types is the
/// person's, and stands in its row. A mark that ends with the first answer, as the tip's does, keeps each of the three.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_the_next_step_repeats_of_a_transient_result_is_withheld() {
    const FIRST: &str = ONE.results[2];
    const SECOND: &str = OTHER.results[2];
    let typed = "Go on.";
    let step = |text: &'static str, typed: &'static str| -> Option<[&'static str; 5]> {
        let said = |ahead: &str| -> &'static str { format!("{ahead}{text}").leak() };
        Some([
            said("echo "),
            text,
            said("It said: "),
            said("printf %s "),
            typed,
        ])
    };
    let one = Said {
        step: step(FIRST, typed),
        ..ONE
    };
    let other = Said {
        results: [ONE.results[0], ONE.results[1], SECOND],
        step: step(SECOND, typed),
        ..ONE
    };
    let typed_too = Said {
        step: step(
            SECOND,
            "Keep in mind: whistle granite borrows a slow umbrella",
        ),
        ..other
    };
    for harness in ["pi", "opencode"] {
        let repeated = keys_that_differ(harness, &[VAULT], one, other).await;
        assert_eq!(repeated, BTreeSet::new(), "{harness}");
        let typed = keys_that_differ(harness, &[VAULT], other, typed_too).await;
        assert!(typed.contains(TEXT_OF_A_TAG), "{harness}: {typed:#?}");
    }
}
