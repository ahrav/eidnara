//! The results of a user's transient tools, from the user's file to every row and file below a data home. Each planted
//! value is made-up text.

use aho_corasick::AhoCorasick;

use super::*;
use crate::transient::{TRANSIENT_DIGEST, TransientTools};

pub(super) const SESSION: &str = "ses";
/// Listed by its whole name.
pub(super) const VAULT: &str = "vault";
/// Listed by its beginning.
const LEDGER: &str = "mcp__made__ledger";

pub(super) fn listed(names: &[&str]) -> TransientTools {
    TransientTools::read(Some(&json!({ "retention": { "transient_tools": names } }))).unwrap()
}

/// Every consent under which a result is kept is on.
pub(super) fn keeping(transient_tools: TransientTools) -> DaemonConfig {
    DaemonConfig {
        transient_tools,
        memory_auto_capture: true,
        source_capture_enabled: true,
        ..default_test_config()
    }
}

/// A window of one harness: a turn that calls the two tools, and what the request names beside it.
#[derive(Clone)]
pub(super) struct Turn {
    profile: SerializerProfile,
    harness: &'static str,
    /// The member of the request that holds the rows.
    member: &'static str,
    rows: Vec<Value>,
    /// How the summarizer is shown a result of the turn, where it is transient. A call that answers an earlier one shows no command.
    shown: [&'static str; 2],
    /// The texts of the results.
    results: Vec<&'static str>,
    /// What a harness keeps of a result beside its text.
    beside: Vec<&'static str>,
    /// The ids of the messages in which the model answers a shell line of the person's own, or a script.
    answers: Vec<&'static str>,
    /// A later exchange of the user and the assistant, by its number.
    pub(super) later: fn(u64) -> [Value; 2],
}

pub(super) const AT_MS: u64 = 1_700_000_000_000;

pub(super) fn pi_row(id: &str, message: Value) -> Value {
    json!({ "type": "message", "id": id, "parentId": "parent", "message": message })
}

/// Pi: a failed command, a result that is a list of blocks, as a tool of an MCP server gives, and one over Pi's bound,
/// which keeps a copy in its `details`.
pub(super) fn pi_turn() -> Turn {
    let calls = |id: &str, call: &str, name: &str| {
        let call = json!({ "type": "toolCall", "id": call, "name": name, "arguments": { "command": "make coins" } });
        pi_row(
            id,
            json!({ "role": "assistant", "stopReason": "toolUse", "timestamp": AT_MS + 1, "content": [call] }),
        )
    };
    let result =
        |id: &str, call: &str, name: &str, is_error: bool, texts: &[&str], details: Value| {
            let content: Vec<Value> = (texts.iter())
                .map(|text| json!({ "type": "text", "text": text }))
                .collect();
            pi_row(
                id,
                json!({
                    "role": "toolResult", "toolCallId": call, "toolName": name, "isError": is_error,
                    "content": content, "details": details, "timestamp": AT_MS + 3,
                }),
            )
        };
    let rows = vec![
        pi_row(
            "u1",
            json!({ "role": "user", "content": "count the coins", "timestamp": AT_MS }),
        ),
        calls("a1", "c1", VAULT),
        result(
            "r1",
            "c1",
            VAULT,
            true,
            &["error: amber lantern folds seven quiet maps"],
            json!({}),
        ),
        calls("a2", "c2", LEDGER),
        result(
            "r2",
            "c2",
            LEDGER,
            false,
            &[
                "copper kettle hums beside the north stair",
                "velvet orchard counts nine pale ferries",
            ],
            json!({ "server": "made", "tool": "ledger" }),
        ),
        calls("a3", "c3", VAULT),
        result(
            "r3",
            "c3",
            VAULT,
            false,
            &["granite whistle borrows a slow umbrella"],
            json!({ "truncation": { "truncated": true, "content": "hollow comet paints the winter ladder" } }),
        ),
    ];
    Turn {
        profile: SerializerProfile::Pi,
        harness: "pi",
        member: "native_messages",
        rows,
        shown: [
            "vault(make coins); error; bytes=43; output withheld",
            "vault; completed; bytes=39; output withheld",
        ],
        results: vec![
            "error: amber lantern folds seven quiet maps",
            "copper kettle hums beside the north stair",
            "velvet orchard counts nine pale ferries",
            "granite whistle borrows a slow umbrella",
        ],
        beside: vec!["hollow comet paints the winter ladder"],
        answers: vec![],
        later: |number| {
            let [asks, answers] = later_ids(number);
            let filler = "word ".repeat(800);
            [
                pi_row(
                    &asks,
                    json!({ "role": "user", "content": format!("ask {number} {filler}"), "timestamp": AT_MS + number * 10 }),
                ),
                pi_row(
                    &answers,
                    json!({
                        "role": "assistant", "stopReason": "stop", "timestamp": AT_MS + number * 10 + 1,
                        "content": [{ "type": "text", "text": format!("answer {number} {filler}") }],
                    }),
                ),
            ]
        },
    }
}

fn later_ids(number: u64) -> [String; 2] {
    [format!("lu{number}"), format!("la{number}")]
}

/// OpenCode: a completed call whose output stands in its `metadata` too, a failed one, and one with an attachment.
pub(super) fn opencode_turn() -> Turn {
    let tool = |call: &str, name: &str, state: Value| {
        let mut state = state;
        state["input"] = json!({ "command": "make coins" });
        state["time"] = json!({ "start": AT_MS + 2, "end": AT_MS + 3 });
        json!({ "type": "tool", "callID": call, "tool": name, "state": state })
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
                tool("c1", VAULT, json!({
                    "status": "completed", "title": "",
                    "output": "amber lantern folds seven quiet maps",
                    "metadata": { "output": "hollow comet paints the winter ladder" },
                })),
                tool("c2", LEDGER, json!({
                    "status": "error", "error": "copper kettle hums beside the north stair",
                })),
                tool("c3", VAULT, json!({
                    "status": "completed", "title": "", "metadata": {},
                    "output": "granite whistle borrows a slow umbrella",
                    "attachments": [{ "type": "file", "mime": "image/png",
                        "url": "data:image/png;base64,dmVsdmV0b3JjaGFyZGNvdW50c25pbmU=" }],
                })),
            ]),
        ),
    ];
    Turn {
        profile: SerializerProfile::OpencodeAiSdk,
        harness: "opencode",
        member: "native_messages",
        rows,
        shown: [
            "vault(make coins); completed; bytes=36; output withheld",
            "mcp__made__ledger(make coins); error; bytes=41; output withheld",
        ],
        results: vec![
            "amber lantern folds seven quiet maps",
            "copper kettle hums beside the north stair",
            "granite whistle borrows a slow umbrella",
        ],
        beside: vec![
            "hollow comet paints the winter ladder",
            "dmVsdmV0b3JjaGFyZGNvdW50c25pbmU=",
        ],
        answers: vec![],
        later: |number| {
            let [asks, answers] = later_ids(number);
            let filler = "word ".repeat(800);
            let text = |text: String| json!([{ "type": "text", "text": text }]);
            [
                opencode_row(
                    &asks,
                    "user",
                    AT_MS + number * 10,
                    text(format!("ask {number} {filler}")),
                ),
                opencode_row(
                    &answers,
                    "assistant",
                    AT_MS + number * 10 + 1,
                    text(format!("answer {number} {filler}")),
                ),
            ]
        },
    }
}

pub(super) fn opencode_row(id: &str, role: &str, at_ms: u64, parts: Value) -> Value {
    let time = match role {
        "user" => json!({ "created": at_ms }),
        _ => json!({ "created": at_ms, "completed": at_ms + 5 }),
    };
    json!({ "info": { "id": id, "sessionID": SESSION, "role": role, "time": time }, "parts": parts })
}

/// The output kinds that neither codec builds, which a caller of the daemon's own message form can send.
fn owned_turn() -> Turn {
    let row = |mid: &str, role: &str, content: Value| json!({ "mid": mid, "ck": { "role": role, "content": content, "meta": { "harness_id": mid } } });
    let text = |text: String| json!([{ "kind": { "type": "text", "text": text } }]);
    let call = |id: &str, name: &str| json!({ "kind": { "type": "tool_call", "id": id, "name": name, "input": { "command": "make coins" } } });
    let result = |mid: &str, call: &str, name: &str, kind: Value| {
        row(
            mid,
            "tool",
            json!([{ "kind": { "type": "tool_result", "id": call, "tool_name": name, "output": { "kind": kind } } }]),
        )
    };
    let rows = vec![
        row("u1", "user", text("count the coins".to_owned())),
        row("a1", "assistant", json!([call("c1", VAULT)])),
        result(
            "r1",
            "c1",
            VAULT,
            json!({ "type": "json", "value": { "said": "amber lantern folds seven quiet maps" } }),
        ),
        row("a2", "assistant", json!([call("c2", LEDGER)])),
        result(
            "r2",
            "c2",
            LEDGER,
            json!({ "type": "error_json", "value": { "said": "copper kettle hums beside the north stair" } }),
        ),
        row("a3", "assistant", json!([call("c3", VAULT)])),
        result(
            "r3",
            "c3",
            VAULT,
            json!({ "type": "execution_denied", "reason": "granite whistle borrows a slow umbrella" }),
        ),
        // A fold keeps a system message that it covers as it is.
        row("a4", "assistant", json!([call("c4", VAULT)])),
        row(
            "s1",
            "system",
            json!([
                { "kind": { "type": "text", "text": "a rule of the house" } },
                { "kind": { "type": "tool_result", "id": "c4", "tool_name": VAULT, "output": { "kind": { "type": "text", "text": "tin sparrows mend the evening clock" } } } },
            ]),
        ),
    ];
    Turn {
        profile: SerializerProfile::parse("owned-llmrunner").unwrap(),
        harness: "daemon-test",
        member: "messages",
        rows,
        shown: [
            "vault(make coins); completed; bytes=47; output withheld",
            "mcp__made__ledger; error; bytes=52; output withheld",
        ],
        results: vec![
            "amber lantern folds seven quiet maps",
            "copper kettle hums beside the north stair",
            "granite whistle borrows a slow umbrella",
        ],
        beside: vec!["tin sparrows mend the evening clock"],
        answers: vec![],
        later: |number| {
            let filler = "word ".repeat(800);
            let [asks, answers] = later_ids(number);
            let row = |mid: String, role: &str, text: String| {
                json!({ "mid": mid, "ck": { "role": role,
                "content": [{ "kind": { "type": "text", "text": text } }], "meta": { "harness_id": mid } } })
            };
            [
                row(asks, "user", format!("ask {number} {filler}")),
                row(answers, "assistant", format!("answer {number} {filler}")),
            ]
        },
    }
}

impl Turn {
    /// The window behind `exchanges` later exchanges.
    fn window(&self, exchanges: u64) -> Vec<Value> {
        let later = (1..=exchanges).flat_map(self.later);
        self.rows.iter().cloned().chain(later).collect()
    }

    pub(super) fn request(&self, exchanges: u64, tokens: u64) -> Value {
        json!({
            "kind": "transform", "boundary": null, "base_revision": "test-base",
            "serializer_profile": self.profile.wire_id(), "session_id": SESSION, "render_config": "cfg0", "tool_present": true,
            "usage": ModuleUsage {
                current_total_input_tokens: tokens,
                context_limit_tokens: 50_000,
                ..ModuleUsage::default()
            },
            self.member: self.window(exchanges),
        })
    }

    fn messages(&self) -> Vec<Arc<IngressMessage>> {
        let decoded = match self.profile {
            SerializerProfile::Pi => {
                let rows: Vec<_> = self.rows.iter().cloned().map(Arc::new).collect();
                codec::pi::decode_pi_rows(&rows).unwrap().messages
            }
            SerializerProfile::OpencodeAiSdk => codec::decode_opencode(&self.rows).messages,
            _ => serde_json::from_value(json!(self.rows)).unwrap(),
        };
        decoded.into_iter().map(Arc::new).collect()
    }

    /// The SHA-256 of the canonical bytes of each result block, of each shell line, of each block of the person's that holds
    /// one of the texts, and of each block of an answer to one.
    fn digests(&self) -> Vec<Vec<u8>> {
        let messages = self.messages();
        let blocks = messages.iter().flat_map(|message| {
            let is_answer = self.answers.iter().any(|mid| *mid == message.mid);
            let blocks = message.ck.content().iter();
            blocks.filter(move |block| {
                is_answer
                    || matches!(block.kind(), BlockKind::ToolResult { .. })
                    || block.shell_output.is_some()
                    || (message.ck.role == "user" && {
                        let said = serde_json::to_string(block).unwrap();
                        let mut texts = self.results.iter().chain(&self.beside);
                        texts.any(|text| said.contains(text))
                    })
            })
        });
        blocks.map(digest_of).collect()
    }

    /// What no place may hold: each planted text and its SHA-256, and that of each result block, each digest by a run of its
    /// first 16 bytes. The run begins behind the first byte, since the name of an object's file does.
    fn needles(&self) -> Vec<(String, Vec<u8>)> {
        let texts = || self.results.iter().chain(&self.beside);
        let of_texts = texts().map(|text| {
            (
                format!("{text:?}"),
                sha2::Sha256::digest(text.as_bytes()).to_vec(),
            )
        });
        let of_blocks = self
            .digests()
            .into_iter()
            .enumerate()
            .map(|(index, digest)| (format!("block {index}"), digest));
        let digests = of_texts.chain(of_blocks).flat_map(|(of, digest)| {
            let half = digest[1..16].to_vec();
            [
                (format!("the hex digest of {of}"), hex(&half).into_bytes()),
                (format!("the raw digest of {of}"), half),
            ]
        });
        texts()
            .map(|text| (format!("{text:?}"), text.as_bytes().to_vec()))
            .chain(digests)
            .collect()
    }
}

/// The SHA-256 of the canonical bytes of `block`.
pub(super) fn digest_of(block: &WireBlock) -> Vec<u8> {
    let sorted = serde_json::to_value(block).unwrap();
    sha2::Sha256::digest(serde_json::to_vec(&sorted).unwrap()).to_vec()
}

pub(super) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Where the needles stand below `root`, as `place: needle`: in a file's bytes or its path, and in each cell of each
/// SQLite file, inflated too where it is deflated.
pub(super) fn found_below(root: &Path, needles: &[(String, Vec<u8>)]) -> BTreeSet<String> {
    let search = AhoCorasick::new(needles.iter().map(|(_, bytes)| bytes)).unwrap();
    let mut found = BTreeSet::new();
    let mut look = |place: &str, bytes: &[u8]| {
        for hit in search.find_overlapping_iter(bytes) {
            found.insert(format!("{place}: {}", needles[hit.pattern().as_usize()].0));
        }
    };
    let mut directories = vec![root.to_path_buf()];
    while let Some(directory) = directories.pop() {
        for entry in std::fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            let name = path.strip_prefix(root).unwrap().display().to_string();
            look(&name, name.as_bytes());
            if path.is_dir() {
                directories.push(path);
                continue;
            }
            if !path.is_file() {
                continue;
            }
            let bytes = std::fs::read(&path).unwrap();
            look(&name, &bytes);
            if bytes.starts_with(b"SQLite format 3\0") {
                each_cell(&path, |cell, bytes| look(&format!("{name}:{cell}"), bytes));
            }
        }
    }
    found
}

/// Calls `look` with each value of the store at `path` under `table.column`, and with a blob's inflated bytes.
pub(crate) fn each_cell(path: &Path, mut look: impl FnMut(&str, &[u8])) {
    use rusqlite::types::ValueRef;
    use std::io::Read;
    let flags = rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY;
    let store = rusqlite::Connection::open_with_flags(path, flags).unwrap();
    let mut tables = store
        .prepare("SELECT name FROM sqlite_master WHERE type='table'")
        .unwrap();
    let tables: Vec<String> = tables
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert!(!tables.is_empty());
    for table in tables {
        let mut rows = store
            .prepare(&format!("SELECT * FROM \"{table}\""))
            .unwrap();
        let columns: Vec<String> = (rows.column_names().iter())
            .map(|column| format!("{table}.{column}"))
            .collect();
        let mut rows = rows.query([]).unwrap();
        while let Some(row) = rows.next().unwrap() {
            for (index, column) in columns.iter().enumerate() {
                match row.get_ref(index).unwrap() {
                    ValueRef::Integer(number) => look(column, number.to_string().as_bytes()),
                    ValueRef::Text(text) => look(column, text),
                    ValueRef::Blob(blob) => {
                        look(column, blob);
                        let mut inflated = Vec::new();
                        let _ = flate2::read::DeflateDecoder::new(blob).read_to_end(&mut inflated);
                        look(&format!("{column} inflated"), &inflated);
                    }
                    _ => {}
                }
            }
        }
    }
}

pub(super) fn store_file(data: &Path) -> PathBuf {
    sqlite_store_path(data.to_str().unwrap(), DEFAULT_MODULE_ID).into()
}

/// Has the store below `data` copy each publication that a fold retains, since it drops the row once the fold is
/// published. The copies are deflated as the rows are, and the scan reads them.
pub(super) fn copy_each_retained_publication(data: &Path) {
    rusqlite::Connection::open(store_file(data))
        .unwrap()
        .execute_batch(
            "CREATE TABLE made_copies(payload BLOB);
             CREATE TRIGGER made_copy AFTER INSERT ON history_summarizer_pending_publications
             BEGIN INSERT INTO made_copies VALUES (NEW.payload_deflate); END;",
        )
        .unwrap();
}

/// A session behind its first turn, a drop of a result, a fold and one more pass.
struct Kept {
    /// Where a needle stood behind the turn, or behind the fold.
    found: BTreeSet<String>,
    /// Where what the summarizer is shown of a result stood behind the turn, and behind the fold.
    sized: [BTreeSet<String>; 2],
    /// The tag rows of the turn's results.
    tags: Vec<memory_store::TagRow>,
    /// The digests that the identities of the turn's result blocks hold.
    identities: Vec<String>,
    /// What the summarizer was sent.
    prompts: String,
    /// The turn's answer, which goes to the model.
    served: String,
    counts: Value,
}

/// Waits for what a pass left to do: the queue's checkpoint, the failure recorder and source capture.
pub(super) async fn settled(handler: &Handler) {
    source_capture_tests::settle(handler).await;
    for _ in 0..3_000 {
        if handler.tasks.is_empty() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("the work behind a pass did not end");
}

async fn keep(turn: &Turn, transient_tools: TransientTools) -> Kept {
    let producer = Arc::new(ProducerState::default());
    // The list is the bound route's alone.
    let unlisted = keeping(TransientTools::default());
    let (handler, store, dir, project) =
        handler_with_store_and_kernel(Arc::clone(&producer), unlisted).await;
    let root = project.to_str().unwrap();
    let mut bound = binding_with_harness(root, turn.harness, SESSION);
    bound.config = keeping(transient_tools);
    handler.bind_route(test_route(7), bound);
    // With an owner on record and the review's gate open, a fold that finds a fact keeps its publication until it is
    // reviewed.
    activate_module_authority(&store, "ctx-made", "git:made", root, "memories");
    (handler.memory_reviewer_status)
        .set_activation(memory_reviewer::lifecycle::ActivationState::Open);
    copy_each_retained_publication(&dir.path().join("data"));

    let needles = turn.needles();
    let served = source_capture_tests::pass(&handler, turn.request(0, 1_000)).await;
    settled(&handler).await;
    let mut found = found_below(dir.path(), &needles);
    let shown = turn
        .shown
        .map(|shown| (shown.to_owned(), shown.as_bytes().to_vec()));
    let sized_ahead = found_below(dir.path(), &shown);
    let mut tags = store.load_tags_for_session(SESSION).unwrap();
    tags.retain(|row| row.kind == "tool_result");
    let stored = store.all_block_identities_for_test(SESSION);
    let results = stored.values().flatten();
    let identities = results
        .filter(|block| block.kind_tag == "tool_result")
        .map(|block| block.byte_fingerprint.clone())
        .collect();

    if let Some(tag) = tags.first() {
        let dropped = handler
            .handle_agent_drops_value(
                test_route(7),
                json!({ "method": "agent_drops.append", "session_id": SESSION,
                    "drop": tag.tag_number.to_string(), "command_id": "made-drop" }),
            )
            .await;
        assert_eq!(tool_body(dropped)["queued"], 1);
        // Another rendering takes what is queued and stands behind the protected tags.
        let mut request = turn.request(1, 1_000);
        request["render_config"] = json!("cfg1");
        request["protected_tags"] = json!(0);
        let behind = source_capture_tests::pass(&handler, request).await;
        // Source capture takes one pass at a time and counts nothing of one that comes meanwhile.
        settled(&handler).await;
        let behind = behind.to_string();
        assert!(!behind.contains(turn.results[0]), "{behind}");
        assert!(behind.contains(turn.results[1]), "{behind}");
    }
    // The fact cites the message that stands ahead of the first result, or holds it.
    *producer.next_fact.lock().unwrap() = Some("[s2:0-3] A rule of the session.".to_owned());
    let fired = source_capture_tests::pass(&handler, turn.request(40, 48_000)).await;
    assert_eq!(fired["history_summarizer"]["fired"], true, "{fired}");
    wait_for_count(&producer.starts, 1).await;
    wait_for_idle(&store).await;
    // Source capture takes one pass of a session at a time.
    settled(&handler).await;
    source_capture_tests::pass(&handler, turn.request(41, 48_000)).await;
    settled(&handler).await;
    assert!(!store.load_history_segments(SESSION).unwrap().is_empty());
    let state = store.load(SESSION).unwrap().meta.history_summarizer;
    assert_eq!(state.memory_reviewer_nonadmission.latest, None);
    let mut jobs = 0;
    each_cell(&store_file(&dir.path().join("data")), |cell, _| {
        jobs += usize::from(cell == "memory_reviewer_jobs.state")
    });
    assert_eq!(jobs, 1, "the fact beside the result is up for review");
    let sized = [sized_ahead, found_below(dir.path(), &shown)];
    found.extend(found_below(dir.path(), &needles));
    let prompts = producer.prompts.lock().unwrap().concat();
    let counts = handler.source_capture.report(false, now_ms());
    Kept {
        found,
        sized,
        tags,
        identities,
        prompts,
        served: served.to_string(),
        counts,
    }
}

/// Each output kind that a result can have is planted: behind the turn, a drop, the fold and one more pass no file, no
/// cell of a store and no inflated cell holds a planted text or a digest of a result. What stands is the row's kind,
/// its place and its count of tokens, the fixed word, and the call. A cut that keeps a digest, or that misses a kind,
/// leaves one. The same turn unlisted keeps each result as ever, which also shows that the scan sees it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_listed_tools_result_is_stored_in_no_row() {
    for (turn, tagged) in [(pi_turn(), 3), (opencode_turn(), 3), (owned_turn(), 0)] {
        let case = turn.harness;
        let kept = keep(&turn, listed(&[VAULT, "mcp__made__*"])).await;
        assert_eq!(kept.found, BTreeSet::new(), "{case}");
        assert_eq!(kept.tags.len(), tagged, "{case}");
        for tag in &kept.tags {
            assert!(
                tag.source_bytes.is_empty() && tag.token_count > 0,
                "{case}: {tag:?}"
            );
        }
        assert_eq!(
            kept.identities,
            vec![TRANSIENT_DIGEST; turn.digests().len()],
            "{case}"
        );
        assert!(
            kept.prompts.contains("make coins"),
            "{case}: {}",
            kept.prompts
        );
        for text in turn.results.iter().chain(&turn.beside) {
            assert!(!kept.prompts.contains(text), "{case}: {}", kept.prompts);
        }
        // The publication that a fold retains holds what the summarizer was shown, and nothing holds it ahead of that. So
        // a result without a row of its own, as each of the last turn is, has its size there alone.
        let [ahead, behind] = &kept.sized;
        assert_eq!(*ahead, BTreeSet::new(), "{case}");
        for shown in turn.shown {
            assert!(kept.prompts.contains(shown), "{case}: {}", kept.prompts);
            let place = format!("made_copies.payload inflated: {shown}");
            let is_published = behind.iter().any(|found| found.ends_with(&place));
            assert!(is_published, "{case}: {behind:#?}");
        }
        let is_a_publication = |found: &String| {
            found.contains("made_copies.") || found.contains("pending_publications.")
        };
        assert!(behind.iter().all(is_a_publication), "{case}: {behind:#?}");
        let counts: Vec<i64> = kept.tags.iter().map(|tag| tag.token_count).collect();

        let results = kept.counts["transient_source_capture"].as_u64().unwrap();
        assert_eq!(results > 0, tagged > 0, "{case}: {}", kept.counts);
        // The model gets each result all the same.
        for text in &turn.results {
            assert!(kept.served.contains(text), "{case}: {}", kept.served);
        }

        let kept = keep(&turn, TransientTools::default()).await;
        let digests: Vec<String> = turn.digests().iter().map(|digest| hex(digest)).collect();
        assert_eq!(kept.identities, digests, "{case}");
        for text in &turn.results {
            assert!(kept.prompts.contains(text), "{case}: {}", kept.prompts);
            let place = format!(": {text:?}");
            assert!(
                kept.found.iter().any(|found| found.ends_with(&place)),
                "{case}: {text}"
            );
        }
        // The scan sees each place that it has cleared above.
        let stored = [
            "store.db:tags.source_bytes: \"",
            "store.db:block_identities.identities: the hex digest of block",
            "store.db:made_copies.payload inflated: \"",
            "store.db:made_copies.payload inflated: the hex digest of block",
            "kernel.sqlite:evidence_meta.artifact_digest: the hex digest of \"",
        ];
        let covered = ["store.db:covered_system_messages.content: \"tin"];
        for place in if tagged > 0 { &stored[..] } else { &covered } {
            let is_found = kept.found.iter().any(|found| found.contains(place));
            assert!(is_found, "{case}: {place}: {:#?}", kept.found);
        }
        // The name of an object's file is the digest of its bytes, split behind the first.
        let mut objects = kept
            .found
            .iter()
            .filter(|found| found.contains("/objects/"));
        let is_named = objects.any(|found| found.contains(": the hex digest of \""));
        assert_eq!(is_named, tagged > 0, "{case}: {:#?}", kept.found);
        assert_eq!(kept.tags.len(), tagged, "{case}");
        let durable: Vec<i64> = kept.tags.iter().map(|tag| tag.token_count).collect();
        assert_eq!(counts, durable, "{case}");
        // The row of a result with several texts holds the first.
        let texts = turn
            .results
            .iter()
            .filter(|text| !text.starts_with("velvet"));
        for (tag, text) in kept.tags.iter().zip(texts) {
            let stored = String::from_utf8_lossy(&tag.source_bytes);
            assert_eq!(stored, *text, "{case}: {}", tag.block_id);
        }
        assert_eq!(kept.counts["transient_source_capture"], 0, "{case}");
    }
}

/// The record of Pi's on the result of a script that called [`LEDGER`] twice, each time in vain, between two files read.
fn nested_calls() -> Value {
    json!({ "complete": true, "calls": [
        { "id": "c1/1", "name": "read", "arguments": {}, "status": "ok", "durationMs": 1 },
        { "id": "c1/2", "name": LEDGER, "arguments": {}, "status": "error", "durationMs": 1,
            "error": "hollow comet paints the winter ladder" },
        { "id": "c1/3", "name": LEDGER, "arguments": {}, "status": "error", "durationMs": 1 },
        { "id": "c1/4", "name": "read", "arguments": {}, "status": "ok", "durationMs": 1 },
    ] })
}

/// Pi, where two scripts print what the tools of `record` gave them. The second one stands in the answer to the first.
fn script_turn(record: Value) -> Turn {
    let says = |id: &str, at: u64, call: &str, words: &str| {
        let content = json!([
            { "type": "text", "text": words },
            { "type": "toolCall", "id": call, "name": "codemode", "arguments": { "code": "text(await tools.made())" } },
        ]);
        pi_row(
            id,
            json!({ "role": "assistant", "stopReason": "toolUse", "timestamp": AT_MS + at, "content": content }),
        )
    };
    let prints = |id: &str, at: u64, call: &str, text: &str| {
        pi_row(
            id,
            json!({ "role": "toolResult", "toolCallId": call, "toolName": "codemode", "isError": false,
                "content": [{ "type": "text", "text": text }], "nestedCalls": record, "timestamp": AT_MS + at }),
        )
    };
    let results = vec![
        "amber lantern folds seven quiet maps",
        "copper kettle hums beside the north stair",
    ];
    let answer = "granite whistle borrows a slow umbrella";
    let mut turn = pi_turn();
    turn.rows.truncate(1);
    turn.rows.extend([
        says("a1", 1, "c1", "I count them."),
        prints("r1", 2, "c1", results[0]),
        says("a2", 3, "c2", answer),
        prints("r2", 4, "c2", results[1]),
    ]);
    turn.shown = [
        "codemode; completed; bytes=36",
        "[answer withheld; bytes=39] / TC: codemode",
    ];
    (turn.results, turn.beside) = (
        results,
        vec!["hollow comet paints the winter ladder", answer],
    );
    turn
}

/// What a listed tool returns to a script stands in no row, summary or source unit, whether its calls succeeded, as the
/// first script's did, or failed, as the second one's did. Neither does their error in the record, the tool's name there,
/// or the model's answer, with its blocks' digests, though `codemode` is not listed and each script called another tool
/// first. The first script's call of the listed tool is the last of 256, the most that Pi records in full. The words that
/// begin and end a text are needles of their own. The model is served the results that came, each
/// behind its tag, as where the list names another server's tool. Rejects a rule by the result's own name, by the first
/// call, by the first calls up to a bound, by all calls or by the failed ones, one that the mark of a block or source
/// capture's reader leaves out, and a cut in what the harness sends.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_listed_tool_behind_a_script_is_stored_in_no_row() {
    let mut turn = script_turn(nested_calls());
    let call = |at: usize, name: &str| json!({ "id": format!("c1/{at}"), "name": name, "arguments": {}, "status": "ok" });
    let mut calls: Vec<Value> = (1..256).map(|at| call(at, "read")).collect();
    calls.push(call(256, LEDGER));
    turn.rows[2]["message"]["nestedCalls"]["calls"] = json!(calls);
    turn.answers = vec!["a2"];
    let ends = [
        "amber lantern",
        "quiet maps",
        "copper kettle",
        "north stair",
        "granite whistle",
        "slow umbrella",
    ];
    turn.beside.extend(ends);
    turn.beside.push(LEDGER);
    let kept = keep(&turn, listed(&["mcp__made__*"])).await;
    assert_eq!(kept.found, BTreeSet::new());
    assert_eq!(kept.identities, [TRANSIENT_DIGEST; 2]);
    let stored: Vec<_> = kept.tags.iter().map(|tag| &tag.source_bytes[..]).collect();
    assert_eq!(stored, [b""; 2]);
    for shown in turn.shown.into_iter().chain([
        "codemode; completed; bytes=36; output withheld",
        "codemode; completed; bytes=41; output withheld",
    ]) {
        assert!(kept.prompts.contains(shown), "{}", kept.prompts);
    }
    for text in turn.results.iter().chain(&turn.beside) {
        assert!(!kept.prompts.contains(text), "{}", kept.prompts);
    }
    // Both results and both answers at each of the four passes; the second answer comes behind the first pass.
    assert_eq!(kept.counts["transient_source_capture"], 4 * 4 - 1);
    assert_eq!(kept.counts["adapter_refused"], 0);

    let other = keep(&turn, listed(&["mcp__other__*"])).await;
    assert_eq!(kept.served, other.served);
    let served: Value = serde_json::from_str(&kept.served).unwrap();
    for (id, sent, tag) in [("r1", 2, 3), ("r2", 4, 5)] {
        let mut expected = turn.rows[sent].clone();
        let text = expected["message"]["content"][0]["text"].take();
        expected["message"]["content"][0]["text"] =
            json!(format!("§{tag}§ {}", text.as_str().unwrap()));
        let rows = served["native_messages"].as_array().unwrap();
        let row = rows.iter().find(|row| row["id"] == id).unwrap();
        assert_eq!(row["message"], expected["message"]);
    }
    // The scan sees what it has cleared above, but for the name, which no row holds under any list.
    for needle in ends
        .iter()
        .map(|end| format!("{end:?}"))
        .chain(["digest of block 1".to_owned()])
    {
        let is_found = other.found.iter().any(|found| found.ends_with(&needle));
        assert!(is_found, "{needle}: {:#?}", other.found);
    }
    assert!(!other.found.iter().any(|found| found.contains(LEDGER)));
}

/// A script that called no listed tool is kept byte for byte: in its row, its identity, the summary and the source
/// units. The identity is that of the same result without the record. Rejects a rule that takes every script for a listed
/// tool's, and a block that serializes the names.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_script_that_called_no_listed_tool_is_kept() {
    let turn = script_turn(nested_calls());
    let kept = keep(&turn, listed(&["mcp__other__*", "mcp__made__ledgers"])).await;
    let mut bare = script_turn(Value::Null);
    for row in &mut bare.rows {
        row["message"]
            .as_object_mut()
            .unwrap()
            .remove("nestedCalls");
    }
    let digests: Vec<String> = bare.digests().iter().map(|digest| hex(digest)).collect();
    assert_eq!(kept.identities, digests);
    assert_eq!(kept.tags.len(), 2);
    for (tag, text) in kept.tags.iter().zip(&turn.results) {
        assert_eq!(tag.source_bytes, text.as_bytes());
        assert!(kept.prompts.contains(text), "{}", kept.prompts);
        let unit =
            format!("kernel.sqlite:evidence_meta.artifact_digest: the hex digest of {text:?}");
        let is_published = kept.found.iter().any(|found| found.ends_with(&unit));
        assert!(is_published, "{:#?}", kept.found);
    }
    assert_eq!(kept.counts["transient_source_capture"], 0);
}

/// A record that is not whole, or that names no tool for a call, can leave out the call of a listed tool, so the script's
/// output is kept only where the list is empty. A whole record without a call is of no listed tool. Its own name lists a
/// result whatever its record says. Rejects a rule by the names alone, one that takes any record for a listed tool's, one
/// that asks the record in the place of the own name, and one that does not ask whether the list is empty. Each record is
/// judged at the mark of its block, and the first, the last and the one that is `null` by what two scripts leave in the
/// store.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_script_whose_record_is_not_whole_is_kept_under_an_empty_list_alone() {
    let with = |key: &str, value: Value| {
        let mut record = nested_calls();
        record[key] = value;
        record
    };
    let records = [
        (with("complete", json!(false)), false),
        (with("complete", json!("true")), false),
        (json!({ "calls": [] }), false),
        (json!({ "complete": true }), false),
        (
            with("calls", json!([{ "name": "read" }, { "id": "c1/2" }])),
            false,
        ),
        (with("calls", json!([{ "name": 7 }])), false),
        (with("calls", json!([{ "name": "" }])), false),
        (with("calls", json!([{ "name": "tool" }])), false),
        (json!([]), false),
        (json!(null), false),
        (with("calls", json!([])), true),
        (nested_calls(), true),
    ];
    let last = records.len() - 1;
    let called = &script_turn(nested_calls()).messages()[2];
    assert_eq!(*called.ck.content()[0].called_tools, [LEDGER, "read"]);
    for (at, (record, of_no_listed_tool)) in records.into_iter().enumerate() {
        let turn = script_turn(record.clone());
        let messages = turn.messages();
        for (tools, is_kept) in [
            (listed(&["mcp__other__*"]), of_no_listed_tool),
            (listed(&["codemode"]), false),
            (listed(&[]), true),
        ] {
            let result = &messages[2].ck.content()[0];
            assert_eq!(tools.marks(result), !is_kept, "{record}");
            if at != 0 && at != last && !record.is_null() {
                continue;
            }
            let (handler, store, _dir, project) =
                handler_with_store_and_kernel(Arc::default(), keeping(listed(&[]))).await;
            let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", SESSION);
            bound.config = keeping(tools);
            handler.bind_route(test_route(7), bound);
            source_capture_tests::pass(&handler, turn.request(0, 1_000)).await;
            settled(&handler).await;
            let mut tags = store.load_tags_for_session(SESSION).unwrap();
            tags.retain(|row| row.kind == "tool_result");
            let texts: Vec<_> = tags.iter().map(|tag| &tag.source_bytes[..]).collect();
            let kept = |index: usize| if is_kept { turn.results[index] } else { "" };
            assert_eq!(
                texts,
                [0, 1].map(|index| kept(index).as_bytes()),
                "{record}"
            );
            // Of the source units and of what is left out: two results, and the answer to the first.
            let counts = if is_kept { (2, 0) } else { (0, 3) };
            let left_out = &counts_in_host_status(&handler).await["transient_source_capture"];
            assert_eq!(published(&handler).1, counts.0, "{record}");
            assert_eq!(*left_out, counts.1, "{record}");
        }
    }
}

const FILES: &str =
    include_str!("../../../packages/opencode-plugin/src/config/__fixtures__/transient-tools.json");

/// The configuration of a route in `project` under the user's own file with `user`, with the load's warnings.
fn load(home: &Path, user: &str, project: &Path) -> (Arc<DaemonConfig>, Vec<String>) {
    std::fs::create_dir_all(home.join("eidnara")).unwrap();
    std::fs::write(home.join("eidnara/eidnara.jsonc"), user).unwrap();
    let reader = config::tiers_with_the_users_in(home);
    config::ConfigCache::load_for_project(&Mutex::default(), &*reader, project)
}

/// A project's list changes nothing, whatever it names, beside a user's list and without one, and draws one warning. A
/// key that a project can set would add its tool, or take the user's off.
#[test]
fn a_projects_file_cannot_name_a_transient_tool() {
    let project = tempfile::tempdir().unwrap();
    std::fs::create_dir(project.path().join(".eidnara")).unwrap();
    for theirs in [json!([LEDGER]), json!([]), json!("vault")] {
        let text = json!({ "retention": { "transient_tools": theirs } }).to_string();
        std::fs::write(project.path().join(".eidnara/eidnara.jsonc"), text).unwrap();
        for (user, own) in [
            (
                r#"{ "retention": { "transient_tools": ["vault"] } }"#,
                listed(&[VAULT]),
            ),
            ("{}", TransientTools::default()),
        ] {
            let home = tempfile::tempdir().unwrap();
            let (config, warnings) = load(home.path(), user, project.path());
            assert_eq!(config.transient_tools, own, "{user} under {theirs}");
            assert_eq!(
                warnings,
                [
                    "ignoring /retention/transient_tools from project tier; setting is user-tier only"
                ]
            );
        }
    }
}

/// Each file of the shared table, as the route's load reads it. A list that fell back to durable where it cannot be read
/// would match no tool there, and a warning in other words would not be the line that the plugins' loaders give.
#[test]
fn a_list_that_cannot_be_read_makes_every_result_transient() {
    let table: Value = serde_json::from_str(FILES).unwrap();
    let texts = |row: &Value, key: &str| -> Vec<String> {
        serde_json::from_value(row[key].clone()).unwrap()
    };
    for row in table["rows"].as_array().unwrap() {
        let name = &row["name"];
        let (home, project) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let (config, warnings) = load(home.path(), row["user"].as_str().unwrap(), project.path());
        if row["cause"].is_null() {
            for tool in texts(row, "transient") {
                assert!(config.transient_tools.matches(&tool), "{name}: {tool}");
            }
            for tool in texts(row, "kept") {
                assert!(!config.transient_tools.matches(&tool), "{name}: {tool}");
            }
        } else {
            for tool in ["vault", "Bash", "mcp__other__read", "zeta"] {
                assert!(config.transient_tools.matches(tool), "{name}: {tool}");
            }
        }
        let path = home.path().join("eidnara/eidnara.jsonc");
        let line = row["cause"].as_str().map(|cause| {
            let line = table["line"].as_str().unwrap();
            line.replace("{path}", path.to_str().unwrap())
                .replace("{cause}", cause)
        });
        let named: Vec<&String> = (warnings.iter())
            .filter(|warning| warning.contains("transient"))
            .collect();
        assert_eq!(
            named,
            line.iter().collect::<Vec<_>>(),
            "{name}: {warnings:?}"
        );
        assert_eq!(warnings.first(), line.as_ref(), "{name}");
    }
}

/// A user's file that the daemon refuses for another key keeps what it says of tools, beside the list of the document
/// that stands in for it, and one that is broken behind a whole one makes every result transient all the same. A list
/// that the user has repaired holds, though the document that stands in has the broken one: a line on that would name a
/// fault that the file does not have.
#[test]
fn a_refused_file_keeps_its_list_and_a_broken_one_behind_a_whole_one_lists_every_tool() {
    let (home, project) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let reader = config::tiers_with_the_users_in(home.path());
    let cache = Mutex::default();
    let file = home.path().join("eidnara/eidnara.jsonc");
    std::fs::create_dir(file.parent().unwrap()).unwrap();
    let load_warned = |text: &str| {
        std::fs::write(&file, text).unwrap();
        config::ConfigCache::load_for_project(&cache, &*reader, project.path())
    };
    let load = |text: &str| load_warned(text).0;
    let whole = load(r#"{ "retention": { "transient_tools": ["vault"] } }"#);
    assert_eq!(whole.transient_tools, listed(&[VAULT]));
    let refused = load(
        r#"{ "retention": { "transient_tools": ["ledger"] }, "compaction": { "enabled": "no" } }"#,
    );
    assert_ne!(refused.admission, config::ConfigAdmission::Admitted);
    assert_eq!(refused.transient_tools, listed(&[VAULT, "ledger"]));
    assert_eq!(load("{").transient_tools, TransientTools::every());

    let unread = load(r#"{ "retention": { "transient_tools": "vault" } }"#);
    assert_eq!(unread.admission, config::ConfigAdmission::Admitted);
    assert_eq!(unread.transient_tools, TransientTools::every());
    let (repaired, warnings) = load_warned(
        r#"{ "retention": { "transient_tools": ["vault"] }, "compaction": { "enabled": "no" } }"#,
    );
    assert_ne!(repaired.admission, config::ConfigAdmission::Admitted);
    assert_eq!(repaired.transient_tools, listed(&[VAULT]));
    let is_told = warnings.iter().any(|warning| warning.contains("transient"));
    assert!(!is_told, "{warnings:?}");
}

/// A file that cannot be looked up is none that was read, though the file beside it gives an opt-out that holds.
#[test]
fn a_file_that_cannot_be_looked_up_lists_every_tool() {
    let (home, project) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let base = home.path().join("eidnara");
    std::fs::create_dir(&base).unwrap();
    std::os::unix::fs::symlink("eidnara.jsonc", base.join("eidnara.jsonc")).unwrap();
    let beside = r#"{ "memory": { "enabled": false } }"#;
    std::fs::write(base.join("eidnara.json"), beside).unwrap();
    let reader = config::tiers_with_the_users_in(home.path());
    let cache = Mutex::default();
    let (config, warnings) =
        config::ConfigCache::load_for_project(&cache, &*reader, project.path());
    assert!(!config.memory_enabled, "{warnings:?}");
    assert_eq!(config.transient_tools, TransientTools::every());
    assert!(
        warnings[0].contains("every tool's result is transient"),
        "{warnings:?}"
    );
}

/// A save that moves the user's file aside leaves none for an instant. The list that was read holds for a route that
/// opens then, whose open looks once more, and a file that stays away is taken for removed. That goes also for a file that
/// is refused or cannot be parsed, over an admitted one that lists nothing. An `eidnara.json` below it adds its own tools,
/// or every tool where it cannot be read, also where an admitted opt-out of memory stands in for the file.
#[test]
fn a_list_stands_while_its_file_is_moved_aside() {
    let (home, project) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let reader = config::tiers_with_the_users_in(home.path());
    let file = home.path().join("eidnara/eidnara.jsonc");
    let below = file.with_extension("json");
    std::fs::create_dir(file.parent().unwrap()).unwrap();
    let lists = |list: Value| json!({ "retention": { "transient_tools": list } });
    let beside = |key: &str, value: Value| {
        let mut user = lists(json!([VAULT]));
        user[key] = value;
        user.to_string()
    };
    let one = || listed(&[VAULT]);
    let every = TransientTools::every;
    let none = TransientTools::default;
    for (user, json, stands, gone, removed) in [
        (
            lists(json!([VAULT])).to_string(),
            None,
            one(),
            one(),
            none(),
        ),
        (
            lists(json!(VAULT)).to_string(),
            None,
            every(),
            every(),
            none(),
        ),
        ("{".to_owned(), None, every(), every(), none()),
        (
            beside("compaction", json!({ "enabled": "no" })),
            None,
            one(),
            one(),
            none(),
        ),
        (
            lists(json!([VAULT])).to_string(),
            Some("{}".to_owned()),
            one(),
            one(),
            none(),
        ),
        (
            lists(json!([VAULT])).to_string(),
            Some("{".to_owned()),
            one(),
            every(),
            every(),
        ),
        (
            beside("memory", json!({ "enabled": false })),
            Some("{".to_owned()),
            one(),
            every(),
            every(),
        ),
        (
            lists(json!([VAULT])).to_string(),
            Some(lists(json!(["bash"])).to_string()),
            one(),
            listed(&["bash", VAULT]),
            listed(&["bash"]),
        ),
    ] {
        let cache = Mutex::default();
        let load = || config::ConfigCache::load_for_project(&cache, &*reader, project.path());
        std::fs::write(&file, "{}").unwrap();
        assert_eq!(load().0.transient_tools, none());
        std::fs::write(&file, &user).unwrap();
        assert_eq!(load().0.transient_tools, stands, "{user}");
        std::fs::remove_file(&file).unwrap();
        if let Some(text) = &json {
            std::fs::write(&below, text).unwrap();
        }
        let (aside, warnings) = load();
        assert_eq!(aside.transient_tools, gone, "{user} over {json:?}");
        assert!(aside.opt_out_missing, "{user} over {json:?}");
        let names_the_json = warnings.first().is_some_and(|line| {
            line.contains("eidnara.json: ") && line.contains("every tool's result is transient")
        });
        assert_eq!(names_the_json, json.as_deref() == Some("{"), "{warnings:?}");
        std::thread::sleep(config::REMOVAL_WAIT);
        assert_eq!(load().0.transient_tools, removed, "{user} over {json:?}");
        let _ = std::fs::remove_file(&below);
    }
}

/// An open looks twice where the first look misses a project's opt-out. The second look finds the user's file gone and an
/// `eidnara.json` in its place that cannot be read, so the route that it binds has every tool listed.
#[tokio::test]
async fn a_route_binds_by_the_file_that_its_last_look_found() {
    let (mut handler, _store, dir, project) =
        handler_with_store(Arc::default(), default_test_config());
    let home = dir.path().join("home");
    let user = home.join("eidnara/eidnara.jsonc");
    let theirs = project.join(".eidnara/eidnara.jsonc");
    for (file, text) in [
        (
            &user,
            r#"{ "retention": { "transient_tools": ["vault"] } }"#,
        ),
        (&theirs, r#"{ "memory": { "enabled": false } }"#),
    ] {
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    let (read, looks) = (
        config::tiers_with_the_users_in(&home),
        Arc::new(AtomicUsize::new(0)),
    );
    let (counted, file) = (Arc::clone(&looks), user.clone());
    let core = Arc::get_mut(&mut handler.core).expect("the handler is not shared yet");
    core.fixed_config = None;
    core.tier_reader = Arc::new(move |project_root, held| {
        if project_root.is_none() && counted.fetch_add(1, Ordering::SeqCst) == 2 {
            std::fs::remove_file(&file).unwrap();
            std::fs::write(file.with_extension("json"), "{").unwrap();
        }
        read(project_root, held)
    });
    for (matches_all, looked) in [(false, 1), (true, 3)] {
        let identity = kernel_route_fixtures::route_identity(&project, "pi", SESSION);
        assert!(matches!(
            handler.bind(test_route(7), identity).await,
            BindOutcome::Accept
        ));
        let bound = handler
            .resolve_binding(test_route(7), SESSION)
            .unwrap_or_else(|_| panic!("a bound route"));
        assert!(bound.config.transient_tools.matches(VAULT));
        assert_eq!(bound.config.transient_tools.matches("abacus"), matches_all);
        assert_eq!(looks.load(Ordering::SeqCst), looked);
        let _ = std::fs::remove_file(&theirs);
    }
}

/// A window of one turn, the `number`th, that calls [`VAULT`], whose result says `words`, or is `output`.
fn made_window(number: u64, words: &str) -> TransformRequest {
    made_window_of(number, json!({ "type": "text", "text": words }))
}

fn made_window_of(number: u64, output: Value) -> TransformRequest {
    let message = |mid: &str, ordinal: u64, role: &str, kind: Value| {
        let (mid, ordinal) = (format!("{mid}{number}"), ordinal + (number - 1) * 4);
        serde_json::from_value(json!({ "mid": mid, "ordinal": ordinal, "ck": { "role": role, "content": [{ "kind": kind }] } })).unwrap()
    };
    let text = |text: &str| json!({ "type": "text", "text": text });
    let messages = vec![
        message("u", 1, "user", text("count the coins")),
        message(
            "a",
            2,
            "assistant",
            json!({ "type": "tool_call", "id": format!("c{number}"), "name": VAULT, "input": {} }),
        ),
        message(
            "r",
            3,
            "tool",
            json!({ "type": "tool_result", "id": format!("c{number}"), "tool_name": VAULT, "output": { "kind": output } }),
        ),
        message("b", 4, "assistant", text("counted")),
    ];
    let mut request = crate::transform::tests::req(SESSION, "cfg0", messages);
    request.serializer_profile = "opencode-aisdk".to_owned();
    request.tool_present = true;
    request
}

/// Every value of a store that a pass over each of `windows` ran on, at one time of the clock, but for the ids and times
/// that a store draws itself.
fn rows_behind(windows: &[&TransformRequest], tools: &TransientTools) -> Vec<(String, String)> {
    use crate::transform::tests::{pctx, store};
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    let mut ctx = pctx("git:made", "/nonexistent-docs", 0);
    ctx.transient_tools = tools;
    for window in windows {
        let mut window = TransformRequest::clone(window);
        let last = crate::transient::LastWindow::default();
        window.transient_answers =
            TransientAnswers::of(&window.messages, &[], tools, &BTreeMap::new(), last);
        transform::transform_with_projection(&store, &window, &ctx).unwrap();
    }
    let mut rows = Vec::new();
    each_cell(&dir.path().join("store.db"), |cell, bytes| {
        let is_drawn = ["incarnation_id", "_at", "_at_ms"]
            .iter()
            .any(|end| cell.ends_with(end))
            || cell.ends_with("_id")
                && (cell.starts_with("scan_") || cell.starts_with("field_scans"));
        if !is_drawn {
            rows.push((cell.to_owned(), String::from_utf8_lossy(bytes).into_owned()));
        }
    });
    rows
}

/// A pass over the same window leaves the rows of its blocks as they stand. And no row at all is a function of a
/// transient result's words: a window that says other words of one length leaves the same store, so no digest stands
/// there, also none that is mixed with other blocks. The same two windows unlisted leave two stores.
#[test]
fn a_pass_run_again_writes_the_same_rows() {
    // The answer says what the result says.
    let [first, other] = ["seven amber maps", "amber seven maps"].map(|words| {
        let mut window = made_window(1, words);
        let todos = json!({ "todos": [{ "id": "1", "content": words, "status": "pending", "priority": "high" }] });
        let said = json!({ "mid": "b1", "ordinal": 4, "ck": { "role": "assistant", "content": [
            { "kind": { "type": "reasoning", "text": words } }, { "kind": { "type": "text", "text": words } },
            { "kind": { "type": "tool_call", "id": "t1", "name": "todowrite", "input": todos } }] } });
        window.messages[3] = Arc::new(serde_json::from_value(said).unwrap());
        let list = json!({ "mid": "b2", "ordinal": 5, "ck": { "role": "tool", "content": [
            { "kind": { "type": "tool_result", "id": "t1", "tool_name": "todowrite", "output": { "kind": { "type": "text", "text": words } } } }] } });
        window.messages.push(serde_json::from_value(list).unwrap());
        window
    });
    let tools = listed(&[VAULT]);
    let once = rows_behind(&[&first], &tools);
    assert_eq!(rows_behind(&[&other], &tools), once);
    // A result that mints no tag has no count either, whatever its length, and none reads as one that was dropped.
    let denied = ["no", "[dropped 1]", "amber lantern folds seven quiet maps"]
        .map(|reason| made_window_of(1, json!({ "type": "execution_denied", "reason": reason })));
    let of_each = |tools| {
        denied
            .each_ref()
            .map(|window| rows_behind(&[window], tools))
    };
    let [short, dropped, long] = of_each(&tools);
    assert_eq!((&dropped, &long), (&short, &short));
    let [short, dropped, long] = of_each(&TransientTools::default());
    assert!(short != dropped && short != long);
    let twice = rows_behind(&[&first, &first], &tools);
    let other_words = rows_behind(&[&first, &other], &tools);
    assert_eq!(other_words, twice);
    // The session's own state counts its passes.
    let of_blocks = |rows: Vec<(String, String)>| -> Vec<(String, String)> {
        let tables = ["tags.", "block_identities."];
        rows.into_iter()
            .filter(|(cell, _)| tables.iter().any(|table| cell.starts_with(table)))
            .collect()
    };
    let once = of_blocks(once);
    assert!(once.iter().any(|(_, text)| text.contains("r1")), "{once:?}");
    assert_eq!(of_blocks(twice), once);
    // The state of the session holds a digest of the tail, which no search for one of a result finds.
    let kept = TransientTools::default();
    let [ours, others] = [&first, &other].map(|window| {
        let rows = rows_behind(&[window], &kept).into_iter();
        let is_state = |(cell, _): &(String, String)| cell.starts_with("cache_state.");
        rows.partition::<Vec<_>, _>(is_state)
    });
    assert_ne!(ours.0, others.0);
    assert_ne!(ours.1, others.1);
    // A script's output is a transient result by the record of its calls alone, and no row is a function of its words
    // either. Rejects a fingerprint of a script's served result that keeps a digest, which no search for a digest of the
    // result's own text finds.
    let [first, other] = [first, other].map(of_a_script);
    let twice = rows_behind(&[&first, &first], &tools);
    assert_eq!(rows_behind(&[&first, &other], &tools), twice);
    assert_eq!(of_blocks(twice), of_blocks(rows_behind(&[&first], &tools)));
    let unlisted = listed(&["other"]);
    let twice = rows_behind(&[&first, &first], &unlisted);
    assert_ne!(rows_behind(&[&first, &other], &unlisted), twice);
}

/// `window`, where the tool [`VAULT`] is a script: its call and its result have the name `codemode`, which these tests list
/// nowhere, and the result has the names that Pi's codec reads of a record of one call, of [`VAULT`].
fn of_a_script(mut window: TransformRequest) -> TransformRequest {
    let record = json!({ "nestedCalls": { "calls": [{ "name": VAULT }], "complete": true } });
    for message in window.messages.iter_mut() {
        for block in Arc::make_mut(message).ck.content_mut() {
            let kind = block.kind_mut();
            let is_the_result =
                matches!(kind, BlockKind::ToolResult { tool_name, .. } if tool_name == VAULT);
            if let BlockKind::ToolCall { name, .. }
            | BlockKind::ToolResult {
                tool_name: name, ..
            } = kind
                && name == VAULT
            {
                *name = "codemode".to_owned();
            }
            if is_the_result {
                let names = codec::pi::called_tools(&record).into_iter();
                block.called_tools = names.map(Into::into).collect();
            }
        }
    }
    window
}

/// The call of a listed tool is kept as any call is: its identity, and what stands of its arguments once the daemon has
/// reduced it, whole up to 500 bytes and shortened above.
#[test]
fn a_listed_tools_call_is_kept_with_its_arguments_as_any_call_is() {
    use crate::transform::tests::{pctx, req, store};
    let kept = |tools: &TransientTools, with_answers: bool| {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        let long = "copper kettle hums ".repeat(40);
        let inputs = [
            json!({ "command": "make coins" }),
            json!({ "command": long }),
        ];
        let message = |mid: String, ordinal: usize, role: &str, kind: Value| -> IngressMessage {
            let ck = json!({ "role": role, "content": [{ "kind": kind }] });
            serde_json::from_value(json!({ "mid": mid, "ordinal": ordinal, "ck": ck })).unwrap()
        };
        let text = |text: &str| json!({ "type": "text", "text": text });
        let mut messages = vec![message("u".to_owned(), 1, "user", text("count the coins"))];
        for (number, input) in inputs.iter().enumerate() {
            let id = format!("c{number}");
            let call = json!({ "type": "tool_call", "id": id, "name": VAULT, "input": input });
            let result = json!({ "type": "tool_result", "id": id, "tool_name": VAULT,
                "output": { "kind": text(&"amber lantern folds ".repeat(2_000)) } });
            let ordinal = messages.len() + 1;
            messages.push(message(format!("a{number}"), ordinal, "assistant", call));
            messages.push(message(format!("r{number}"), ordinal + 1, "tool", result));
        }
        for ordinal in messages.len() + 1..messages.len() + 9 {
            messages.push(message(
                format!("t{ordinal}"),
                ordinal,
                "user",
                text("go on"),
            ));
        }
        let mut request = req(SESSION, "cfg0", messages);
        (request.serializer_profile, request.tool_present) = ("opencode-aisdk".to_owned(), true);
        request.protected_tags = 0;
        if with_answers {
            let last = crate::transient::LastWindow::default();
            request.transient_answers =
                TransientAnswers::of(&request.messages, &[], tools, &BTreeMap::new(), last);
        }
        let mut ctx = pctx("git:made", "/nonexistent-docs", 0);
        ctx.transient_tools = tools;
        let covered = [stored_comp(1, 1, 1, "u", "the coins")];
        store.append_history_segments(SESSION, &covered).unwrap();
        transform::transform_with_projection(&store, &request, &ctx).unwrap();
        // Usage near the window's limit has the daemon reduce the oldest tools.
        request.usage = Some(ModuleUsage {
            current_total_input_tokens: 90_000,
            context_limit_tokens: 100_000,
            ..ModuleUsage::default()
        });
        transform::transform_with_projection(&store, &request, &ctx).unwrap();
        let units = store.load(SESSION).unwrap().core.frozen_units;
        let identities = store.all_block_identities_for_test(SESSION);
        ["a0", "a1"].map(|mid| {
            let key = format!("red:{mid}#0");
            let unit = units.iter().find(|unit| unit.key == key);
            let payload = unit.map(|unit| unit.frozen_payload.clone());
            (
                identities[mid].clone(),
                payload.unwrap_or_else(|| panic!("{key}: {units:#?}")),
            )
        })
    };
    let tools = listed(&[VAULT]);
    let any = kept(&TransientTools::default(), false);
    assert_eq!(kept(&tools, false), any);
    // The second call answers the first one's result, so nothing stands of its arguments.
    let [first, (identity, payload)] = kept(&tools, true);
    assert_eq!(first, any[0]);
    assert_eq!(identity[0].byte_fingerprint, "transient");
    assert_eq!(payload, "null");
    let [(identity, short), (_, long)] = any;
    assert_eq!(identity[0].kind_tag, "tool_call");
    assert_eq!(short, r#"{"command":"make coins"}"#);
    assert!(
        long.starts_with(r#"{"command":"coppe"#) && long.len() < 100,
        "{long}"
    );
}

/// Where a later text changes, the trace of the pass says how much stood ahead of it. A transient result and its answer
/// count for nothing there: its size is no function of what the row may hold. Unlisted, the longer result shows. So it
/// is with a script's output, which is such a result by the record of its calls. Rejects a fingerprint of a script's
/// served result that keeps its size.
#[test]
fn a_divergence_behind_a_transient_result_counts_nothing_of_it() {
    let traced_of = |words: &str, answered: &str, tools: &TransientTools, is_a_script: bool| {
        let mut first = made_window(1, words);
        let said = json!({ "mid": "b1", "ordinal": 4, "ck": { "role": "assistant", "meta": { "harness_id": "b1" },
            "content": [{ "kind": { "type": "text", "text": answered } }] } });
        first.messages[3] = Arc::new(serde_json::from_value(said).unwrap());
        let later = json!({ "mid": "u2", "ordinal": 5, "ck": { "role": "user",
            "content": [{ "kind": { "type": "text", "text": "go on" } }] } });
        (first.messages).push(serde_json::from_value(later).unwrap());
        if is_a_script {
            first = of_a_script(first);
        }
        let mut second = first.clone();
        let answer = json!({ "mid": "u2", "ordinal": 5, "ck": { "role": "user",
            "content": [{ "kind": { "type": "text", "text": "go on twice" } }] } });
        let answer: IngressMessage = serde_json::from_value(answer).unwrap();
        *second.messages.last_mut().unwrap() = Arc::new(answer);
        let rows = rows_behind(&[&first, &second], tools).into_iter();
        let mut traced = rows.filter(|(cell, _)| cell == "pass_trace.first_divergence");
        traced.next_back().unwrap().1
    };
    let traced = |words: &str, answered: &str, tools: &TransientTools| {
        traced_of(words, answered, tools, false)
    };
    let (short, long) = (
        "amber maps",
        "amber lantern folds seven quiet maps ".repeat(9),
    );
    let tools = listed(&[VAULT]);
    let depth = traced(short, short, &tools);
    assert!(depth.contains("content_changed"), "{depth}");
    assert_eq!(traced(&long, short, &tools), depth);
    assert_eq!(traced(short, &long, &tools), depth);
    let kept = TransientTools::default();
    let depth = traced(short, short, &kept);
    assert_ne!(traced(&long, short, &kept), depth);
    assert_ne!(traced(short, &long, &kept), depth);
    // The script's own name, `codemode`, stands on neither list.
    let script = |words: &str, answered: &str, tools: &TransientTools| {
        traced_of(words, answered, tools, true)
    };
    let depth = script(short, short, &tools);
    assert!(depth.contains("content_changed"), "{depth}");
    assert_eq!(script(&long, short, &tools), depth);
    assert_eq!(script(short, &long, &tools), depth);
    let unlisted = listed(&["other"]);
    let depth = script(short, short, &unlisted);
    assert_ne!(script(&long, short, &unlisted), depth);
}

/// The boundary prices a transient result by what the summarizer is shown of it, also where a route that did not list
/// the tool has left the whole outcome in the cache.
#[test]
fn the_boundary_is_shown_the_status_and_the_size_of_a_transient_result() {
    let window = made_window(1, "amber lantern folds seven quiet maps");
    let cache = Mutex::new(BoundaryTokenCache::new(BOUNDARY_TOKEN_CACHE_BUDGET_BYTES));
    let vault = listed(&[VAULT]);
    for (tools, shown) in [
        (
            &TransientTools::default(),
            "amber lantern folds seven quiet maps",
        ),
        (&vault, "completed; bytes=36; output withheld"),
    ] {
        let projection = transform::window_projection(&window)
            .project(tools)
            .unwrap();
        let boundary = boundary_messages(&window, &projection, &cache);
        let outcomes: Vec<_> = (boundary.messages.iter())
            .flat_map(|message| &message.blocks)
            .filter_map(|block| match &block.kind {
                SelKind::ToolResult { outcome, .. } => outcome.clone(),
                _ => None,
            })
            .collect();
        assert_eq!(outcomes.len(), 1);
        assert!(outcomes[0].contains(shown), "{outcomes:?}");
        assert_eq!(outcomes[0].contains("amber"), !tools.matches(VAULT));
        (cache.lock().unwrap()).replace(&window.session_id, boundary.token_cache_snapshot);
    }
}

/// A fold that the user asks for shows the summarizer as much as one that the window forces.
#[tokio::test]
async fn a_wrapup_shows_the_summarizer_no_text_of_a_listed_tool() {
    let words = "amber lantern folds seven quiet maps";
    for tools in [listed(&[VAULT]), listed(&[]), TransientTools::every()] {
        let is_listed = tools.matches(VAULT);
        let producer = Arc::new(ProducerState::default());
        let (handler, store, _dir, project) =
            handler_with_store(Arc::clone(&producer), default_test_config());
        let mut bound = binding(project.to_str().unwrap(), SESSION);
        bound.config = keeping(tools.clone());
        handler.bind_route(test_route(7), bound);
        let turn = made_window(1, words).messages.into_iter();
        let later = wrapup_messages(80, 800).into_iter().skip(4);
        let messages = turn.map(Arc::unwrap_or_clone).chain(later).collect();
        cache_wrapup_messages(&handler, messages);
        // The window that a pass under another list left is none for this route.
        let relist = |tools: TransientTools| {
            let mut snapshots = handler.transform_snapshots.lock().unwrap();
            let Some(TransformSnapshot::Ready { request, .. }) = snapshots.entries.get_mut(SESSION)
            else {
                panic!("a wrapup has a window");
            };
            Arc::make_mut(request).transient_tools = tools;
        };
        let other = if is_listed {
            listed(&[])
        } else {
            listed(&[VAULT])
        };
        relist(other);
        let asked = json!({ "method": "session.wrapup", "session_id": SESSION });
        let body = tool_body(handler.dispatch_value(test_route(7), asked).await);
        assert_eq!(body["reason"], "snapshot_stale", "{body}");
        assert!(producer.prompts.lock().unwrap().is_empty());
        relist(tools.clone());
        // The identities as a pass over the window under this list leaves them.
        let window = made_window(1, words);
        let window = transform::window_projection(&window)
            .project(&tools)
            .unwrap();
        store.upsert_block_identities_for_test(SESSION, window.identity_by_mid);
        let asked = json!({ "method": "session.wrapup", "session_id": SESSION });
        let body = tool_body(handler.dispatch_value(test_route(7), asked).await);
        assert_eq!(body["disposition"], "completed", "{body}");
        let prompts = producer.prompts.lock().unwrap().concat();
        assert_eq!(prompts.contains(words), !is_listed, "{prompts}");
        assert!(prompts.contains("; completed; bytes=36"), "{prompts}");
        let is_said = prompts.contains("; completed; bytes=36; output withheld");
        assert_eq!(is_said, is_listed, "{prompts}");
    }
}

/// Each form of a wrapup's answer counts the results that it withheld among the messages that it compacted, and says
/// nothing at none. The numbers are those of the turns that hold a listed result, which the model answers; the twentieth
/// stands behind all that is compacted, and in the failed rows the fifteenth stands behind the one round that ran. A count
/// over the session, or up to where the wrapup meant to go, has these too; one that begins at the window's front has the
/// earlier ones again in the second wrapup; one of messages takes two results for one; one of all results has the one of
/// a tool that is not listed; one of all marked blocks has the answers; one that goes by the list alone misses the
/// result of a `question` call inside an answer; and one of results by their kind misses a shell line that the person ran
/// in Pi, whose output is withheld where the list takes `bash` and nowhere else. A message that holds given files counts
/// once: one of texts misses a picture in OpenCode, and one of marks takes a file and its address for two.
/// The messages without a number are such as a harness plays back unmarked: they count among the messages, as they did, and
/// hold no result that the wrapup compacted.
#[tokio::test]
async fn a_wrapup_says_how_many_results_it_withheld() {
    use history_summarizer_producer::{HistorySummarizerCallFailure, HistorySummarizerSendOutcome};
    let two = "; 2 tool results were withheld from the summary";
    let one = "; 1 tool result was withheld from the summary";
    let next = "takes effect on your next message";
    let stopped = "wrapup stopped permanently";
    let list = &[VAULT][..];
    let (gone, fails) = (Some("host.unknown_module"), Some("host.made_up"));
    // The code is that with which each start behind the first round fails.
    for (names, turns, beside, code, disposition, withheld, ends) in [
        (
            list,
            &[1, 16][..],
            "at the end",
            None,
            "completed",
            two,
            next,
        ),
        (list, &[1], "", None, "completed", one, next),
        (list, &[1], "a question", None, "completed", two, next),
        (list, &[1], "a second result", None, "completed", two, next),
        (list, &[1], "a kept result", None, "completed", one, next),
        (list, &[1], "a synthetic pair", None, "completed", one, next),
        (&["bash"], &[], "a shell line", None, "completed", one, next),
        (
            &[VAULT, "bash"],
            &[1],
            "a shell line",
            None,
            "completed",
            two,
            next,
        ),
        (list, &[1], "a shell line", None, "completed", one, next),
        (&["read"], &[], "a given file", None, "completed", one, next),
        (&["read"], &[], "a named file", None, "completed", two, next),
        (&["read"], &[], "a picture", None, "completed", one, next),
        (list, &[], "a picture", None, "completed", "", next),
        (list, &[], "an unnumbered pair", None, "completed", "", next),
        (list, &[], "", None, "completed", "", next),
        (&[], &[1, 2], "", None, "completed", "", next),
        (list, &[1, 2, 15], "", gone, "failed", two, stopped),
        (list, &[1, 2, 15], "", fails, "retryable", two, next),
    ] {
        let case = format!("{names:?} {turns:?} {beside} {disposition}");
        let tools = listed(names);
        let producer = Arc::new(ProducerState::default());
        let (handler, store, _dir, project) =
            handler_with_store(Arc::clone(&producer), default_test_config());
        *handler.unknown_module_retry_delay.lock().unwrap() = Some(Duration::ZERO);
        let mut bound = binding(project.to_str().unwrap(), SESSION);
        bound.config = keeping(tools.clone());
        handler.bind_route(test_route(7), bound);

        let mut messages = wrapup_messages(80, 800);
        for number in turns.iter().chain(&[20]) {
            let turn = made_window(*number, "amber lantern folds seven quiet maps").messages;
            for message in turn {
                let at = message.ordinal as usize - 1;
                messages[at] = Arc::unwrap_or_clone(message);
            }
        }
        // Puts calls and their results, by id and tool, into two messages that follow each other.
        let mut put = |at: usize, calls: &[(&str, &str)], is_synthetic: bool| {
            let call = |(id, name): &(&str, &str)| json!({ "kind": { "type": "tool_call", "id": id, "name": name, "input": {} } });
            let result = |(id, name): &(&str, &str)| {
                json!({ "kind": { "type": "tool_result", "id": id, "tool_name": name,
                "output": { "kind": { "type": "text", "text": "the third" } } } })
            };
            let calling: Vec<_> = calls.iter().map(call).collect();
            let answering: Vec<_> = calls.iter().map(result).collect();
            for (at, role, content) in [(at, "assistant", calling), (at + 1, "tool", answering)] {
                messages[at].ck =
                    serde_json::from_value(json!({ "role": role, "content": content })).unwrap();
                messages[at].ck.meta.synthetic = is_synthetic;
            }
        };
        match beside {
            // The model's answer to the first result is the fourth message.
            "a question" => put(3, &[("q", "question")], false),
            "a second result" => put(1, &[("c1", VAULT), ("c2", VAULT)], false),
            "a kept result" => put(1, &[("c1", VAULT), ("c2", "bash")], false),
            "a synthetic pair" => put(32, &[("s", VAULT)], true),
            "a shell line" | "a given file" | "a named file" | "a picture" | "" => {}
            // One message, as OpenCode's codec makes of a call and its result: two with one number are no window.
            "an unnumbered pair" => {
                let said = json!({ "kind": { "type": "text", "text": "the third" } });
                let pair = json!([
                    { "kind": { "type": "tool_call", "id": "s", "name": VAULT, "input": {} } },
                    { "kind": { "type": "tool_result", "id": "s", "tool_name": VAULT, "output": said } },
                ]);
                let unnumbered = json!({ "mid": "z", "ordinal": 0, "ck": { "role": "assistant", "content": pair } });
                messages.insert(0, serde_json::from_value(unnumbered).unwrap());
            }
            "at the end" => put(58, &[("e", VAULT)], false),
            other => panic!("no such row: {other}"),
        }
        cache_wrapup_messages(&handler, messages);
        // The request and the identities as a pass over the window under this list leaves them.
        let window = {
            let mut snapshots = handler.transform_snapshots.lock().unwrap();
            let Some(TransformSnapshot::Ready { request, .. }) = snapshots.entries.get_mut(SESSION)
            else {
                panic!("a wrapup has a window");
            };
            let request = Arc::make_mut(request);
            // The thirty-first message, as its codec gives the row: no JSON holds the codec's mark of the output. The
            // model's answer to the line is the next message.
            let pis = |row: Value| {
                let rows = [Arc::new(pi_row("b", row))];
                codec::pi::decode_pi_rows(&rows).unwrap().messages
            };
            let [line, read] = read_parts("/w", "the third");
            let sent = json!({ "type": "file", "mime": "image/png", "url": "data:image/png;base64,bWFkZQ==" });
            let opencodes = |parts: Value| {
                codec::decode_opencode(&[opencode_row("b", "user", AT_MS, parts)]).messages
            };
            let given = match beside {
                "a shell line" => pis(
                    json!({ "role": "bashExecution", "command": "ls", "output": "the third",
                    "exitCode": 0, "cancelled": false, "truncated": false, "timestamp": AT_MS }),
                ),
                "a given file" => {
                    let text = json!({ "type": "text", "text": "<file name=\"/w\">\nthe third\n</file>\n" });
                    let image =
                        json!({ "type": "image", "data": "bWFkZQ==", "mimeType": "image/png" });
                    pis(json!({ "role": "user", "content": [text, image], "timestamp": AT_MS }))
                }
                "a named file" => opencodes(json!([line, read, sent])),
                "a picture" => opencodes(json!([line, sent])),
                _ => Vec::new(),
            };
            if let Some(given) = given.into_iter().next() {
                // The named file is given in two messages.
                Arc::make_mut(
                    &mut request.messages[32 - 2 * usize::from(beside != "a named file")],
                )
                .ck = given.ck.clone();
                Arc::make_mut(&mut request.messages[30]).ck = given.ck;
            }
            let last = crate::transient::LastWindow::default();
            request.transient_answers =
                TransientAnswers::of(&request.messages, &[], &tools, &BTreeMap::new(), last);
            request.transient_tools = tools.clone();
            transform::window_projection(request).project(&tools)
        };
        store.upsert_block_identities_for_test(SESSION, window.unwrap().identity_by_mid);
        if let Some(code) = code {
            let state = Arc::clone(&producer);
            let fail_the_next = move || {
                let failure = || {
                    let terminal = HistorySummarizerSendOutcome::Terminal;
                    let failure = HistorySummarizerCallFailure::untagged(terminal, code, "made");
                    Err(HistorySummarizerProducerError::Call(failure))
                };
                (state.start_errors.lock().unwrap()).extend([failure(), failure()]);
            };
            *producer.on_await_output.lock().unwrap() = Some(Box::new(fail_the_next));
        }
        let wrapup = async |asked: Value| {
            let body = tool_body(handler.dispatch_value(test_route(7), asked).await);
            let segments = store.load_history_segments(SESSION).unwrap();
            let end = segments.last().map_or(0, |segment| segment.end_message);
            (body, end, segments.len())
        };

        let asked = json!({ "method": "session.wrapup", "session_id": SESSION });
        let (body, end, segments) = wrapup(asked.clone()).await;
        assert_eq!(body["disposition"], disposition, "{case}: {body}");
        // The last message ahead of the watermark, or of the one round that ran.
        assert_eq!(end == 60, code.is_none(), "{case}: {end}");
        let compacted = match beside {
            "a synthetic pair" => end - 2,
            "an unnumbered pair" => end + 1,
            _ => end,
        };
        let begins =
            format!("compacted {compacted} messages into {segments} history_segments{withheld}; ");
        let said = body["summary"].as_str().unwrap();
        let rest = said
            .strip_prefix(&begins)
            .unwrap_or_else(|| panic!("{case}: {said}"));
        // Only an answer that asks for another try says more, which is why.
        assert_eq!(rest == ends, disposition != "retryable", "{case}: {said}");
        assert!(
            rest.ends_with(ends) && !rest.contains("withheld"),
            "{case}: {said}"
        );
        if beside == "at the end" {
            let mut again = asked;
            again["keep"] = json!(1);
            let (body, last, all) = wrapup(again).await;
            let (compacted, segments) = (last - end, all - segments);
            assert!(last >= 64, "{case}: {last}");
            assert_eq!(
                body["summary"],
                format!(
                    "compacted {compacted} messages into {segments} history_segments{one}; {next}"
                ),
                "{case}"
            );
        }
    }
}

/// A session that descends from another counts its messages on from that one's, so the pass takes its window anew. The
/// new window has the list too. A pass that took it without one left the digest of the result. The descendant asks what other
/// sessions have withheld until it has shown its own end, though its source has shown the end of another array.
#[tokio::test]
async fn a_pass_that_descends_from_another_session_keeps_nothing_of_a_listed_tool() {
    let words = "amber lantern folds seven quiet maps";
    let (target, source) = ("made-target", "made-source");
    for (tools, is_anothers, is_cut, is_known, is_tried) in [
        (listed(&[VAULT]), false, false, false, false),
        (listed(&[]), false, false, false, false),
        (listed(&[]), true, false, false, false),
        (listed(&[]), true, true, false, false),
        (listed(&[]), true, false, true, false),
        (listed(&[]), true, true, true, false),
        (listed(&[]), true, false, true, true),
    ] {
        let is_withheld = is_anothers || tools.matches(VAULT);
        let (handler, store, _dir, project) =
            handler_with_store(Arc::default(), default_test_config());
        let vault = listed(&[VAULT]);
        for (channel, session, tools) in [
            (7, target, &tools),
            (8, source, &tools),
            (9, "made-other", &vault),
        ] {
            let mut bound = binding(project.to_str().unwrap(), session);
            bound.config = keeping(tools.clone());
            handler.bind_route(test_route(channel), bound);
        }
        let prior = (1..=10).map(|ordinal| ck(&format!("prior-{ordinal}"), ordinal, "a turn"));
        let request = native_cache_request(source, prior.collect(), Vec::new());
        let request = serde_json::to_value(request).unwrap();
        let served = call_transform_request_on_channel(&handler, 8, request).await;
        assert_eq!(served["status"], "ok", "{served}");
        let ends = [stored_comp(1, 1, 6, "prior-6", "one through six")];
        store.append_history_segments(source, &ends).unwrap();
        let epoch = store.load(source).unwrap().meta.revert_epoch;
        let turn = json!({ "mid": "a1", "ordinal": 2, "ck": { "role": "assistant", "meta": { "harness_id": "a1" }, "content": [
            { "kind": { "type": "tool_call", "id": "c1", "name": VAULT, "input": {} } },
            { "kind": { "type": "tool_result", "id": "c1", "tool_name": VAULT,
                "output": { "kind": { "type": "text", "text": words } } } },
        ] } });
        let window = vec![
            lineage_summary_user(),
            serde_json::from_value(turn).unwrap(),
        ];
        if is_anothers {
            let request = native_cache_request("made-other", window[1..].to_vec(), Vec::new());
            let request = serde_json::to_value(request).unwrap();
            call_transform_request_on_channel(&handler, 9, request).await;
        }
        if is_known {
            let first = vec![ck("earlier", 1, "a turn")];
            let request = native_cache_request(target, first, Vec::new());
            let request = serde_json::to_value(request).unwrap();
            call_transform_request(&handler, request).await;
            assert!(!store.load(target).unwrap().meta.end_unseen);
        }
        let mut request = native_cache_request(target, window, Vec::new());
        request.tool_present = true;
        request.lineage_switched = true;
        request.descent_edge_id = 101;
        request.prior_conversation_key = source.to_owned();
        (request.prior_epoch, request.new_epoch) = (epoch, epoch + 1);
        request.constituents = vec![(source.to_owned(), target.to_owned(), epoch + 1)];
        request.compaction_observed = true;
        let mut request = serde_json::to_value(request).unwrap();
        let whole = request.clone();
        if is_cut {
            request["native_messages"].as_array_mut().unwrap().pop();
            request["suffix_follows"] = json!(true);
        }
        if is_tried {
            // A source that an earlier build wrote can be read once that build has gone on in it.
            let known = store.load(source).unwrap().meta.newest_live_ordinal;
            let set = |ordinal: u64| {
                let set = "UPDATE cache_state SET row_version=row_version+1,
                    meta=json_set(meta, '$.newest_live_ordinal', ?1) WHERE session_id='made-source'";
                let set =
                    store.with_fenced_conn_for_test(|conn| conn.execute(set, [ordinal as i64]));
                assert_eq!(set.unwrap(), 1);
            };
            set(0);
            let passed = call_transform_request(&handler, request.clone()).await;
            assert_eq!(passed["action"], "PASSTHROUGH", "{passed}");
            let tried = store.load(target).unwrap().meta;
            assert_eq!(tried.lineage_descent_counters.pending_build_skew, 1);
            set(known);
        }
        let served = call_transform_request(&handler, request).await;
        assert_eq!(
            served["lineage_descent_disposition"], "descended",
            "{served}"
        );
        if is_cut {
            call_transform_request(&handler, whole).await;
        }

        let identities = store.all_block_identities_for_test(target);
        let word = &identities["a1"][1].byte_fingerprint;
        assert_eq!(word == TRANSIENT_DIGEST, is_withheld, "{word}");
    }
}

/// A switch under another edge is no descent where the session has folds of its own, and where the harness folds. So its pass asks for nothing that another
/// session withheld, and keeps a result under the same call.
#[tokio::test]
async fn an_edge_into_a_session_with_folds_asks_for_nothing() {
    for is_native in [false, true] {
        let (handler, store, _dir, project) =
            handler_with_store(Arc::default(), default_test_config());
        for (channel, session, tools) in [(7, SESSION, &[][..]), (9, "made-other", &[VAULT])] {
            let mut bound = binding(project.to_str().unwrap(), session);
            bound.config = keeping(listed(tools));
            if is_native {
                bound.config.model_chain.clear();
            }
            handler.bind_route(test_route(channel), bound);
        }
        let turn = json!({ "mid": "a1", "ordinal": 9, "ck": { "role": "assistant", "meta": { "harness_id": "a1" }, "content": [
        { "kind": { "type": "tool_call", "id": "c1", "name": VAULT, "input": {} } },
        { "kind": { "type": "tool_result", "id": "c1", "tool_name": VAULT,
            "output": { "kind": { "type": "text", "text": "amber lantern" } } } },
    ] } });
        let turn: IngressMessage = serde_json::from_value(turn).unwrap();
        let sent = |session: &str, window: Vec<IngressMessage>| {
            serde_json::to_value(native_cache_request(session, window, Vec::new())).unwrap()
        };
        let withheld = sent("made-other", vec![turn.clone()]);
        call_transform_request_on_channel(&handler, 9, withheld).await;
        let window = Vec::from_iter((1..=8).map(|at| ck(&format!("m{at}"), at, "a turn")));
        call_transform_request(&handler, sent(SESSION, window.clone())).await;
        let ends = [stored_comp(1, 1, 4, "m4", "one through four")];
        if !is_native {
            store.append_history_segments(SESSION, &ends).unwrap();
        }
        call_transform_request(&handler, sent(SESSION, window.clone())).await;
        let meta = store.load(SESSION).unwrap().meta;
        assert!(!meta.end_unseen);
        assert_eq!(meta.coverage_ordinal.is_none(), is_native);
        let mut switched = sent(SESSION, [&window[..], &[turn]].concat());
        for (member, value) in [
            ("lineage_switched", json!(true)),
            ("descent_edge_id", json!(101)),
            ("prior_conversation_key", json!("made-prior")),
            ("new_epoch", json!(1)),
            ("compaction_observed", json!(true)),
        ] {
            switched[member] = value;
        }
        let served = call_transform_request(&handler, switched).await;
        assert_ne!(
            served["lineage_descent_disposition"], "descended",
            "{served}"
        );
        // Where the harness folds, a result that is kept has no stored identity.
        let stored = store.all_block_identities_for_test(SESSION);
        let is_kept = |blocks: &Vec<memory_store::BlockIdentity>| {
            blocks[1].byte_fingerprint != TRANSIENT_DIGEST
        };
        assert_eq!(
            stored.get("a1").map(is_kept),
            (!is_native).then_some(true),
            "native: {is_native}"
        );
    }
}

/// A route holds the list of its bind. The tool is listed at the second bind and taken off at the third: a result that
/// comes under the list has a row without its text, and one that came ahead of it keeps the row that it has. The change
/// of the list is no edit of a result, so what was dropped of the session stays dropped.
#[test]
fn a_list_changed_at_the_next_bind_holds_from_there() {
    use crate::transform::tests::{pctx, store};
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    let window = |turns: u64| {
        let mut request = made_window(1, "made up result 1");
        for number in 2..=turns {
            let turn = made_window(number, &format!("made up result {number}"));
            request.messages.extend(turn.messages);
        }
        request
    };
    // Another tool's name keeps this one's results as an empty list does.
    let binds = [listed(&[]), listed(&[VAULT]), listed(&["abacus"])];
    for (bind, tools) in binds.iter().enumerate() {
        let mut ctx = pctx("git:made", "/nonexistent-docs", 0);
        ctx.transient_tools = tools;
        if bind == 0 {
            ctx.injected_reductions = vec![transform::ReductionDecision {
                target_id: "r1#0".to_owned(),
                kind: "drop".to_owned(),
                payload: "[dropped 1]".to_owned(),
            }];
        }
        transform::transform_with_projection(&store, &window(bind as u64 + 1), &ctx).unwrap();
        let stored = store.load(SESSION).unwrap();
        let dropped = stored
            .core
            .frozen_units
            .iter()
            .any(|unit| unit.key == "red:r1#0");
        assert!(dropped, "bind {bind}: the drop stands");
    }
    let tags = store.load_tags_for_session(SESSION).unwrap();
    let kept: Vec<(&str, &str)> = (tags.iter())
        .filter(|row| row.kind == "tool_result")
        .map(|row| {
            (
                row.block_id.as_str(),
                std::str::from_utf8(&row.source_bytes).unwrap(),
            )
        })
        .collect();
    assert_eq!(
        kept,
        [
            ("r1#0", "made up result 1"),
            ("r2#0", ""),
            ("r3#0", "made up result 3")
        ]
    );
    let identities = store.all_block_identities_for_test(SESSION);
    assert_ne!(identities["r3"][0].byte_fingerprint, TRANSIENT_DIGEST);
}

/// The counters of source capture as `host.status` gives them to a client.
pub(super) async fn counts_in_host_status(handler: &Handler) -> Value {
    let metrics = handler.health().await.metrics.expect("context metrics");
    let report = host_runtime::HealthReport {
        status: host_runtime::HealthStatus::Ok,
        detail: None,
        metrics: Some(
            json!({ "components": { "context": { "status": "ok", "metrics": metrics } } }),
        ),
    };
    let state = json!({ "state": "healthy" });
    let status = host_runtime::host_status_response_json(&report, state, None);
    let status: Value = serde_json::from_slice(&status).unwrap();
    status["metrics"]["components"]["context"]["metrics"]["source_capture"].clone()
}

/// The texts of the user's messages and the count of tool spans that source capture has published.
fn published(handler: &Handler) -> (usize, usize) {
    use kernel::source_identity::OccurrenceClass::{Messages, RawToolSpans};
    let store = handler.kernel.kernel_store().unwrap();
    let count = |class| source_capture_tests::live(&store, class).len();
    (count(Messages), count(RawToolSpans))
}

/// A row is cut by its own harness's words. A part of OpenCode that says what a result of Pi's does stays whole, alone and
/// beside a listed tool's, whose call keeps an argument of the name that a record of calls has for them: an id is made of
/// that row. A result of Pi's goes by `toolName`, and not by a member that names a tool in OpenCode. Rejects a cut by the
/// record in any row, one that takes a call's `arguments` for a result's, and one that reads a result's name as
/// OpenCode's codec does.
#[test]
fn a_row_is_cut_by_the_words_of_its_own_harness() {
    let record = json!({ "calls": [{ "name": VAULT }], "complete": true });
    let other = json!({ "type": "tool", "role": "toolResult", "tool": "other", "nestedCalls": record,
        "state": { "output": "seven amber maps" } });
    let row = |parts: Value| json!({ "info": { "role": "assistant" }, "parts": parts });
    let tools = listed(&[VAULT]);
    assert_eq!(tools.without_results(&row(json!([other]))), None);
    let args = json!({ "arguments": "make coins" });
    let result = json!({ "type": "tool", "tool": VAULT, "args": args, "nestedCalls": record, "output": "nine pale ferries" });
    let call = json!({ "type": "tool", "tool": VAULT, "args": args, "nestedCalls": record });
    let cut = tools.without_results(&row(json!([result, other])));
    assert_eq!(cut, Some(row(json!([call, other]))));
    // So two rows without an id have two where that argument differs, or the output of the tool that is not listed, and one
    // where the listed tool's does.
    let with = |place: &str, text: &str| {
        let mut row = row(json!([result, other]));
        *row.pointer_mut(place).unwrap() = json!(text);
        codec::opencode::message_key(&row, &tools).into_owned()
    };
    for (place, is_named_by_it) in [
        ("/parts/0/args/arguments", true),
        ("/parts/1/state/output", true),
        ("/parts/0/output", false),
    ] {
        assert_eq!(
            with(place, "a") != with(place, "b"),
            is_named_by_it,
            "{place}"
        );
    }

    let result = |own: &str, other: &str| {
        pi_row(
            "r1",
            json!({ "role": "toolResult", "toolName": own, "tool": other, "content": "seven amber maps" }),
        )
    };
    assert_eq!(tools.without_results(&result("other", VAULT)), None);
    let mut cut = result(VAULT, "other");
    cut["message"].as_object_mut().unwrap().remove("content");
    assert_eq!(tools.without_results(&result(VAULT, "other")), Some(cut));
    // One that names no tool is of none that is known to be off the list.
    let mut unnamed = result(VAULT, "other");
    unnamed["message"]
        .as_object_mut()
        .unwrap()
        .remove("toolName");
    let cut = tools.without_results(&unnamed).unwrap();
    assert_eq!(cut["message"].get("content"), None);
    assert_eq!(listed(&[]).without_results(&unnamed), None);
}

/// Both adapters: a result of a listed tool is no source unit, whatever its content, and is counted once a pass, also
/// where it has several texts. The rest of its record is published. An answer that the user typed into a listed
/// `question` call stands in its result and goes with it. An image in the result of a listed tool is no refusal, and
/// neither is a result of Pi's that names no tool, where the list holds one. A to-do result that goes with its call counts
/// once, also where it is a listed tool's by its record or its own name. What only a unit needs is asked of no result that
/// is left out, a script's by its record among them. Rejects a reader of Pi's rows that checks the parent or the mark of
/// a failure ahead of the list.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn source_capture_publishes_no_unit_of_a_listed_tool() {
    let question = || {
        let mut turn = opencode_turn();
        turn.rows[1]["parts"] = json!([
            { "type": "text", "text": "I ask." },
            { "id": "prt_1", "sessionID": SESSION, "messageID": "a1", "type": "tool", "callID": "c1", "tool": "question", "state": {
                "status": "completed", "title": "",
                "input": { "questions": [{ "question": "Which coin?", "options": [{ "label": "copper" }] }] },
                "metadata": { "answers": [["a pale silver one"]] },
                "output": "User has answered your questions: \"Which coin?\"=\"a pale silver one\". You can now continue with the user's answers in mind.",
                "time": { "start": now_ms() - 2, "end": now_ms() - 1 },
            } },
        ]);
        turn
    };
    let asked_in_an_answer = || {
        let mut turn = question();
        let call = json!([{ "type": "step-start" }, { "type": "tool", "callID": "c0", "tool": VAULT, "state": {
            "status": "completed", "title": "", "input": {}, "metadata": {}, "output": "made",
            "time": { "start": now_ms() - 4, "end": now_ms() - 3 } } }]);
        turn.rows
            .insert(1, opencode_row("a0", "assistant", AT_MS, call));
        turn
    };
    let failed_in_an_answer = || {
        let mut turn = asked_in_an_answer();
        let state = &mut turn.rows[2]["parts"][1]["state"];
        (state["status"], state["error"]) = (json!("error"), json!("nobody came"));
        turn
    };
    let mut with_image = pi_turn();
    (with_image.rows[4]["message"]["content"]
        .as_array_mut()
        .unwrap())
    .push(json!({ "type": "image", "data": "bWFkZSB1cA==", "mimeType": "image/png" }));
    let mut no_name = pi_turn();
    no_name.rows[2]["message"]["toolName"].take();
    let todos = |called: &str| {
        let mut turn = pi_turn();
        turn.rows.truncate(5);
        turn.rows[3]["message"]["content"][0]["name"] = json!("todowrite");
        turn.rows[4]["message"]["toolName"] = json!("todowrite");
        turn.rows[4]["message"]["nestedCalls"] =
            json!({ "calls": [{ "name": called }], "complete": true });
        turn
    };
    // Each harness's result says what the other's does of a listed tool, and is of one that is not.
    let mut of_opencode = pi_turn();
    of_opencode.rows[2]["message"]["toolName"] = json!("other");
    of_opencode.rows[2]["message"]["tool"] = json!(VAULT);
    let mut of_pi = opencode_turn();
    let part = &mut of_pi.rows[1]["parts"][3];
    (part["tool"], part["role"]) = (json!("other"), json!("toolResult"));
    part["nestedCalls"] = json!({ "calls": [{ "name": VAULT }], "complete": true });
    // What only a unit needs is not asked of a result that is left out.
    let mut no_unit = opencode_turn();
    no_unit.rows[1]["parts"][1]["state"]["output"] = json!({ "said": "amber" });
    no_unit.rows[1]["parts"][2]["state"]["time"].take();
    // Nor of a script's result that its record leaves out: one does not say whether it failed, and one has no parent.
    let no_unit_of_pi = || {
        let mut turn = script_turn(nested_calls());
        turn.rows[2]["message"]["isError"].take();
        turn.rows[4]["parentId"].take();
        turn
    };
    let vaults = || listed(&[VAULT, "mcp__made__*"]);
    let [given, named] = turns_with("ten");
    for (case, turn, tools, left_out, kept) in [
        // The message with the file is a unit, and the model's answer to it is none.
        ("pi, a given file", given, listed(&["read"]), 1, (5, 0)),
        ("opencode, a file", named, listed(&["read"]), 1, (5, 0)),
        // Two of Pi's three calls are the answers to the result ahead of them, and are counted with the results.
        ("pi", pi_turn(), vaults(), 5, (1, 0)),
        ("pi, unlisted", pi_turn(), listed(&["other"]), 0, (1, 4)),
        ("pi, an image", with_image, vaults(), 5, (1, 0)),
        // The result and the call behind it, which answers it.
        ("pi, no name", no_name, listed(&["other"]), 2, (1, 3)),
        // A result, the call that answers it, and that call's own result.
        ("pi, a list", todos("other"), vaults(), 3, (1, 0)),
        (
            "pi, a list by a listed tool",
            todos(VAULT),
            vaults(),
            3,
            (1, 0),
        ),
        (
            "pi, a listed list",
            todos("other"),
            listed(&[VAULT, "todowrite"]),
            3,
            (1, 0),
        ),
        // Two results, and the call between them, which answers the first of these.
        ("pi, a word of opencode", of_opencode, vaults(), 3, (1, 1)),
        ("opencode, words of pi", of_pi, vaults(), 2, (2, 1)),
        ("opencode", opencode_turn(), vaults(), 3, (2, 0)),
        ("opencode, no text", no_unit, vaults(), 3, (2, 0)),
        // Two results, and the call between them, which answers the first.
        (
            "pi, a script, no unit",
            no_unit_of_pi(),
            vaults(),
            3,
            (2, 0),
        ),
        (
            "opencode, unlisted",
            opencode_turn(),
            listed(&[]),
            0,
            (2, 3),
        ),
        ("a question", question(), listed(&["question"]), 1, (2, 0)),
        ("a question, unlisted", question(), vaults(), 0, (3, 1)),
        // An answer that asks it: what it says goes, the question in the tool's output with it, and the typed answer stays.
        (
            "a question in an answer",
            asked_in_an_answer(),
            vaults(),
            2,
            (2, 0),
        ),
        // One that nobody answered ends in an error, which is a result of the call all the same.
        (
            "a failed question in an answer",
            failed_in_an_answer(),
            vaults(),
            2,
            (1, 0),
        ),
    ] {
        // The list is the bound route's alone.
        let (handler, _store, _dir, project) =
            handler_with_store_and_kernel(Arc::default(), keeping(listed(&[]))).await;
        let mut bound = binding_with_harness(project.to_str().unwrap(), turn.harness, SESSION);
        bound.config = keeping(tools);
        handler.bind_route(test_route(7), bound);
        for pass in 1..=2 {
            source_capture_tests::pass(&handler, turn.request(0, 1_000)).await;
            settled(&handler).await;
            let counts = counts_in_host_status(&handler).await;
            assert_eq!(
                counts["transient_source_capture"],
                left_out * pass,
                "{case}: {counts}"
            );
            assert_eq!(counts["adapter_refused"], 0, "{case}: {counts}");
            assert_eq!(published(&handler), kept, "{case}");
        }
    }
    // The control: off the list each of the script's two results is asked for what a unit needs, and is refused.
    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(Arc::default(), keeping(listed(&[]))).await;
    let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", SESSION);
    bound.config = keeping(listed(&["other"]));
    handler.bind_route(test_route(7), bound);
    source_capture_tests::pass(&handler, no_unit_of_pi().request(0, 1_000)).await;
    settled(&handler).await;
    let counts = counts_in_host_status(&handler).await;
    assert_eq!(counts["adapter_refused"], 2, "{counts}");
}

/// A row of OpenCode is read by its parts, whatever it holds beside them. Where the row of an answer, and each part in
/// it, also says the role that Pi gives a shell line, source capture publishes and counts what it does without that: the
/// answer's text is no source where `vault` is listed, and a part of a tool off the list is one where `bash` is. A pass
/// over each row with such a member keeps the answer's text; a cut of each object that says the role loses the parts.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn source_capture_reads_a_row_of_opencode_by_its_parts() {
    let answered = |says_pis_role: bool| {
        let mut turn = opencode_turn();
        let call = json!([{ "type": "step-start" }, { "type": "tool", "callID": "c0", "tool": VAULT, "state": {
            "status": "completed", "title": "", "input": {}, "metadata": {}, "output": "made",
            "time": { "start": now_ms() - 4, "end": now_ms() - 3 } } }]);
        turn.rows
            .insert(1, opencode_row("a0", "assistant", AT_MS, call));
        if says_pis_role {
            turn.rows[2]["message"] = json!({ "role": "bashExecution" });
            for part in turn.rows[2]["parts"].as_array_mut().unwrap() {
                part["role"] = json!("bashExecution");
            }
        }
        turn
    };
    // Both texts with the four calls; and the user's one text, since the assistant's is the answer to `c0`.
    for (tools, texts, spans) in [("bash", 2, Some(4)), (VAULT, 1, None)] {
        let mut seen = Vec::new();
        for says_pis_role in [false, true] {
            let turn = answered(says_pis_role);
            let (handler, _store, _dir, project) =
                handler_with_store_and_kernel(Arc::default(), keeping(listed(&[]))).await;
            let mut bound = binding_with_harness(project.to_str().unwrap(), turn.harness, SESSION);
            bound.config = keeping(listed(&[tools]));
            handler.bind_route(test_route(7), bound);
            source_capture_tests::pass(&handler, turn.request(0, 1_000)).await;
            settled(&handler).await;
            let counts = counts_in_host_status(&handler).await;
            let left_out = counts["transient_source_capture"].clone();
            assert_eq!(counts["adapter_refused"], 0, "{tools}: {counts}");
            seen.push((left_out, published(&handler)));
        }
        assert_eq!(seen[0].1.0, texts, "{tools}: {seen:?}");
        assert!(
            spans.is_none_or(|spans| seen[0].1.1 == spans),
            "{tools}: {seen:?}"
        );
        assert_eq!(seen[1], seen[0], "{tools}");
    }
}

/// The failed command of a listed tool is no fact, by the name that the result has and not the one of its call, and the
/// count says so. It stays none under another list and under an empty one, since what was withheld when it came stays so.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_listed_tools_failed_command_is_no_fact() {
    let (handler, store, _dir, project) =
        handler_with_store_and_kernel(Arc::default(), keeping(listed(&[]))).await;
    let run = |number: u64, is_error: bool, text: &str| {
        let at = AT_MS + number * 100;
        [
            pi_row(
                &format!("a{number}"),
                json!({ "role": "assistant", "stopReason": "toolUse", "timestamp": at, "content": [
                    { "type": "toolCall", "id": format!("c{number}"), "name": "alias", "arguments": { "command": "make coins" } },
                ] }),
            ),
            pi_row(
                &format!("r{number}"),
                json!({ "role": "toolResult", "toolCallId": format!("c{number}"), "toolName": VAULT, "isError": is_error,
                    "content": [{ "type": "text", "text": text }], "timestamp": at + 1 }),
            ),
        ]
    };
    let asks = pi_row(
        "u1",
        json!({ "role": "user", "content": "make them", "timestamp": AT_MS }),
    );
    let failed = [
        vec![asks],
        run(1, true, "error: amber lantern folds").to_vec(),
    ]
    .concat();
    let then_passed = [failed.clone(), run(2, false, "made nine").to_vec()].concat();
    let (is_listed, is_not) = (|| listed(&["vau*"]), || listed(&["alias"]));
    for (step, tools, rows, left_out, facts, resolved) in [
        ("it fails, listed", is_listed(), &failed, 1, 0, false),
        ("it fails", is_not(), &failed, 2, 0, false),
        ("it passes, listed", is_listed(), &then_passed, 3, 0, false),
        (
            "it passes, behind another list",
            is_not(),
            &then_passed,
            4,
            0,
            false,
        ),
        (
            "it passes, behind no list",
            listed(&[]),
            &then_passed,
            5,
            0,
            false,
        ),
    ] {
        let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", SESSION);
        bound.config = keeping(tools);
        handler.bind_route(test_route(7), bound);
        let mut request = pi_turn().request(0, 1_000);
        request["native_messages"] = json!(rows);
        source_capture_tests::pass(&handler, request).await;
        settled(&handler).await;
        // The row of the first run came while the tool was listed, under the name of its result.
        let tags = store.load_tags_for_session(SESSION).unwrap();
        let first = tags.iter().find(|tag| tag.block_id == "r1#0").unwrap();
        assert!(first.source_bytes.is_empty(), "{step}: {first:?}");
        let counts = counts_in_host_status(&handler).await;
        assert_eq!(
            counts["transient_failed_command"], left_out,
            "{step}: {counts}"
        );
        let served =
            memory_auto_delivery_tests::served_memory_rows(&handler, (7, SESSION), &project).await;
        assert_eq!(served.len(), facts, "{step}: {served:?}");
        assert_eq!(
            json!(served).to_string().contains("Resolved"),
            resolved,
            "{step}: {served:?}"
        );
    }
    // Where the tool was never listed the same two runs leave one fact, resolved by the second.
    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(Arc::default(), keeping(listed(&[]))).await;
    let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", SESSION);
    bound.config = keeping(listed(&[]));
    handler.bind_route(test_route(7), bound);
    let mut request = pi_turn().request(0, 1_000);
    request["native_messages"] = json!(then_passed);
    source_capture_tests::pass(&handler, request).await;
    settled(&handler).await;
    let served =
        memory_auto_delivery_tests::served_memory_rows(&handler, (7, SESSION), &project).await;
    assert_eq!(served.len(), 1, "{served:?}");
    assert!(json!(served).to_string().contains("Resolved"));
}

/// A failed command of a listed tool counts by the mark that Pi gives it, whatever its result holds: a count that asked
/// for one text of a size that a fact can have would tell of the result. No fact is made of one, also where the listed tool
/// stands in the record of calls alone; the same record under another list makes one.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_count_of_failed_commands_is_no_function_of_their_results() {
    let text = |text: String| json!({ "type": "text", "text": text });
    let image = json!({ "type": "image", "data": "bWFkZSB1cA==", "mimeType": "image/png" });
    let error = || json!([text("error: amber".to_owned())]);
    for (content, name, list, left_out) in [
        (json!([]), Some(VAULT), VAULT, 1),
        (error(), Some(VAULT), VAULT, 1),
        (
            json!([text("amber ".repeat(20_000))]),
            Some(VAULT),
            VAULT,
            1,
        ),
        (
            json!([text("amber".to_owned()), text("maps".to_owned())]),
            Some(VAULT),
            VAULT,
            1,
        ),
        (json!([image]), Some(VAULT), VAULT, 1),
        // The record names no tool.
        (error(), None, VAULT, 1),
        // A tool that is not listed and called the listed one.
        (error(), Some("runner"), VAULT, 1),
        (error(), Some("runner"), "other", 0),
    ] {
        let (handler, store, _dir, project) =
            handler_with_store_and_kernel(Arc::default(), keeping(listed(&[]))).await;
        let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", SESSION);
        bound.config = keeping(listed(&[list]));
        handler.bind_route(test_route(7), bound);
        let mut request = pi_turn().request(0, 1_000);
        let rows = request["native_messages"].as_array_mut().unwrap();
        rows.truncate(3);
        rows[2]["message"]["content"] = content.clone();
        rows[2]["message"]["toolName"] = json!(name);
        if name == Some("runner") {
            rows[1]["message"]["content"][0]["name"] = json!(name);
            rows[2]["message"]["nestedCalls"] =
                json!({ "calls": [{ "name": VAULT }], "complete": true });
        }
        source_capture_tests::pass(&handler, request).await;
        settled(&handler).await;
        let counts = counts_in_host_status(&handler).await;
        assert_eq!(counts["transient_failed_command"], left_out, "{content}");
        let facts =
            memory_auto_delivery_tests::served_memory_rows(&handler, (7, SESSION), &project).await;
        assert_eq!(facts.len(), 1 - left_out, "{content}: {facts:?}");
        let kernel = handler.kernel.kernel_store().unwrap();
        let written: i64 = rusqlite::Connection::open(kernel.db_path_for_test())
            .unwrap()
            .query_row(
                "SELECT COUNT(*) FROM decisions WHERE decision_kind='TOOL_FAILURE'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(written, i64::from(left_out == 0), "{content}");
        if left_out == 0 {
            continue;
        }
        let mut tags = store.load_tags_for_session(SESSION).unwrap().into_iter();
        assert!(tags.all(|row| row.kind != "tool_result" || row.source_bytes.is_empty()));
        assert_eq!(
            store.all_block_identities_for_test(SESSION)["r1"][0].byte_fingerprint,
            TRANSIENT_DIGEST
        );
    }
}

/// What a handoff holds of the window is charged and shown while it waits. The size of a transient result is no part of
/// that, and one past the bound keeps no other message of the window from being captured. A script's output is such a
/// result by the record of its calls, whose own size is no part of it either: not by a call's error, arguments or name, and
/// not where it cannot be read. The address of a file that the person gave in OpenCode holds the file, and counts as little.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_handoff_is_charged_nothing_of_a_transient_result() {
    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(Arc::default(), keeping(listed(&[]))).await;
    let charged = |turn: &Turn, size: usize, tools: TransientTools| {
        let mut rows = turn.rows.clone();
        let big = json!("a".repeat(size));
        // Each place where a harness keeps something of a result.
        match turn.profile {
            _ if turn.results.is_empty() => {
                rows[2]["parts"][3]["url"] =
                    json!(format!("data:text/plain;base64,{}", "a".repeat(size)));
            }
            SerializerProfile::Pi if rows[2]["message"]["role"] == "bashExecution" => {
                rows[2]["message"]["output"] = big;
            }
            SerializerProfile::Pi => {
                rows[2]["message"]["content"][0]["text"] = big.clone();
                rows[2]["message"]["details"] = json!({ "diff": big });
                // The word for a tool in OpenCode.
                rows[2]["message"]["tool"] = json!("other");
                if turn.results.len() == 2 {
                    let record = &mut rows[2]["message"]["nestedCalls"];
                    if record.is_string() {
                        *record = big;
                    } else {
                        let call = &mut record["calls"][1];
                        assert_eq!(call["name"], LEDGER);
                        call["error"] = big.clone();
                        call["arguments"] = json!({ "note": big });
                        record["calls"][0]["name"] = big;
                    }
                }
            }
            _ => {
                let state = &mut rows[1]["parts"][1]["state"];
                for place in ["output", "error", "title"] {
                    state[place] = big.clone();
                }
                state["metadata"] = json!({ "preview": big });
                state["attachments"] = json!([{ "url": big }]);
            }
        }
        let held = handler.source_capture.offer(source_capture::Offer {
            profile: turn.profile,
            session_id: SESSION.to_owned(),
            project: kernel_routes::ProjectBinding::new(&project),
            window: rows.into_iter().map(Arc::new).collect(),
            epoch: handler.source_capture.epoch(),
            documents: None,
            candidates: false,
            transient_tools: tools,
            transient_answers: TransientAnswers::default(),
        });
        held.map(|_held| handler.source_capture.report(false, now_ms())["retained_bytes"].clone())
    };
    let line = pi_shell_turn("ls", "seven amber maps", "I go on.");
    let script = script_turn(nested_calls());
    let [_, named] = turns_with("ten");
    for (turn, tool) in [
        (named, "read"),
        (pi_turn(), VAULT),
        (opencode_turn(), VAULT),
        (script, LEDGER),
        (script_turn(json!("no record")), LEDGER),
        (line, "bash"),
    ] {
        let tools = || listed(&[tool]);
        let small = charged(&turn, 1, tools());
        assert!(small.is_some());
        assert_eq!(charged(&turn, 40 << 20, tools()), small);
        assert_eq!(charged(&turn, 40 << 20, listed(&[])), None);
        assert_ne!(
            charged(&turn, 1_000, listed(&[])),
            charged(&turn, 1, listed(&[]))
        );
    }
}

/// A row of OpenCode without an id gets one from a hash of what it holds. That is a key of the session's rows, so no part
/// of it comes of a transient result, and two calls still have two. A result whose record names no tool is of none that
/// is known to be off the list.
#[tokio::test]
async fn a_message_without_an_id_is_named_by_nothing_of_a_transient_result() {
    let stored = async |words: &str, name: Option<&str>, tools: TransientTools| {
        let (handler, store, _dir, project) =
            handler_with_store(Arc::default(), default_test_config());
        let mut bound = binding_with_harness(project.to_str().unwrap(), "opencode", SESSION);
        bound.config = keeping(tools);
        handler.bind_route(test_route(7), bound);
        let mut turn = opencode_turn();
        let answer = &mut turn.rows[1];
        answer["info"].as_object_mut().unwrap().remove("id");
        answer["parts"].as_array_mut().unwrap().truncate(2);
        answer["parts"][1]["state"]["output"] = json!(words);
        answer["parts"][1]["state"]["metadata"]["output"] = json!(words);
        match name {
            Some(name) => answer["parts"][1]["tool"] = json!(name),
            None => drop(answer["parts"][1].as_object_mut().unwrap().remove("tool")),
        }
        let mut twin = answer.clone();
        twin["parts"][1]["callID"] = json!("c9");
        turn.rows.push(twin);
        let served = call_transform_request(&handler, turn.request(1, 1_000)).await;
        assert!(served.to_string().contains(words), "{served}");
        let rows = store.all_block_identities_for_test(SESSION);
        let mut named: Vec<_> = rows
            .into_iter()
            .filter(|(mid, _)| mid.starts_with("opencode-hash-"))
            .collect();
        assert_eq!(named.len(), 2, "{served}");
        // The answer names each as the store does, so each is the row that came and none that was made of it.
        for (mid, _) in &named {
            assert!(served.to_string().contains(mid.as_str()), "{mid}: {served}");
        }
        named.sort_by(|a, b| a.0.cmp(&b.0));
        named
    };
    for name in [Some(VAULT), None] {
        let of = async |tools: fn() -> TransientTools| {
            (
                stored("amber maps", name, tools()).await,
                stored("silver map", name, tools()).await,
            )
        };
        let (ours, others) = of(|| listed(&[VAULT])).await;
        assert_eq!(ours, others, "{name:?}");
        let (ours, others) = of(|| listed(&[])).await;
        assert_ne!(ours, others, "{name:?}");
        assert_ne!(ours[0].0, others[0].0, "{name:?}");
    }
}

const LOG_CHILD: &str = "EIDNARA_TRANSIENT_LOG_CHILD";
const LOG_END: &str = "the last line of the child that leaves results out";

/// What the child of the log's test sends beside [`pi_turn`]: a shell line of the person's own, and its answer. The words
/// that begin and end each are needles of their own, so that a part of either in a line of the log is found.
fn logged_shell_turn() -> Turn {
    let mut turn = pi_shell_turn(
        "ls",
        "brass heron paints the quiet harbour",
        "willow engine counts six pale drums",
    );
    turn.rows.drain(..2);
    turn.rows[2]["id"] = json!("a9");
    turn.answers = vec!["a9"];
    let ends = [
        "brass heron",
        "quiet harbour",
        "willow engine",
        "pale drums",
    ];
    turn.beside.extend(ends);
    turn
}

/// The child's script, whose record of calls alone names a listed tool, with texts that no other row of the child holds.
fn logged_script_turn() -> Turn {
    let mut turn = script_turn(nested_calls());
    (turn.results, turn.beside) = (
        vec!["maple anchor sings beneath the chalk tower"],
        vec!["cedar lizard sorts eleven dusty bells"],
    );
    turn.rows = vec![turn.rows[1].clone(), turn.rows[2].clone()];
    turn.rows[0]["id"] = json!("a8");
    turn.rows[0]["message"]["content"][1]["id"] = json!("c8");
    turn.rows[1]["id"] = json!("r8");
    let result = &mut turn.rows[1]["message"];
    result["toolCallId"] = json!("c8");
    result["content"][0]["text"] = json!(turn.results[0]);
    result["nestedCalls"]["calls"][1]["error"] = json!(turn.beside[0]);
    turn
}

/// Two routes, each opened over the user's own file as the host opens one, with two passes each, and a third for a fork behind
/// an empty list. The parent reads what
/// the process writes to its log: one line a path for each route, which names the path, and nowhere a planted text or a
/// digest of one. A guard that a route's copy of the configuration shares with the next one leaves the second silent.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_log_names_each_path_once_for_a_route() {
    use std::io::{BufRead, Write};
    if std::env::var_os(LOG_CHILD).is_some() {
        let (mut handler, store, dir, project) =
            handler_with_store_and_kernel(Arc::default(), default_test_config()).await;
        let home = dir.path().join("home");
        std::fs::create_dir_all(home.join("eidnara")).unwrap();
        let user = json!({
            "retention": { "transient_tools": [VAULT, "mcp__made__*", "bash"] },
            "source_capture": { "enabled": true }, "memory": { "auto_capture": true },
            "history_summarizer": { "model": "made/up" },
        });
        std::fs::write(home.join("eidnara/eidnara.jsonc"), user.to_string()).unwrap();
        // A file that has stood for this long is merged once, and each open is served that one configuration.
        std::thread::sleep(config::RECENT_CHANGE_MARGIN + Duration::from_millis(100));
        let core = Arc::get_mut(&mut handler.core).expect("the handler is not shared yet");
        core.fixed_config = None;
        core.tier_reader = config::tiers_with_the_users_in(&home);
        for _ in 0..2 {
            let identity = kernel_route_fixtures::route_identity(&project, "pi", SESSION);
            let bound = handler.bind(test_route(7), identity).await;
            assert!(matches!(bound, BindOutcome::Accept));
            let mut turn = pi_turn();
            turn.rows.extend(logged_script_turn().rows);
            turn.rows.extend(logged_shell_turn().rows);
            for _ in 0..2 {
                source_capture_tests::pass(&handler, turn.request(0, 1_000)).await;
                settled(&handler).await;
            }
        }
        // A fork of that session withholds the same under no list of its own, and its route tells the log as each other does.
        let (turn, of) = (pi_turn(), (&*project, "fork"));
        let to = (listed(&[]), false);
        pass_of(&handler, &turn, of, to, (&turn.rows, false)).await;
        assert_eq!(withheld_of(&store, "fork"), [true; 3]);
        // The process stays until its parent has read this line: an exit drops what the writer has still queued. Where the
        // writer has dropped the line, the parent waits for the end of the process.
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_secs(60));
            std::process::exit(1);
        });
        reportln!("{LOG_END}");
        let _ = std::io::stdin().read_line(&mut String::new());
        return;
    }
    let module = module_path!().split_once("::").unwrap().1;
    let name = stringify!(the_log_names_each_path_once_for_a_route);
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "--nocapture", &format!("{module}::{name}")])
        .env(LOG_CHILD, "1")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let log = std::io::BufReader::new(child.stderr.take().unwrap());
    let mut lines = Vec::new();
    for line in log.lines().map(Result::unwrap) {
        let is_last = line.ends_with(LOG_END);
        lines.push(line);
        if is_last {
            child.stdin.take().unwrap().write_all(b"\n").unwrap();
        }
    }
    assert!(child.wait().unwrap().success(), "{lines:#?}");
    let log = lines.join("\n");
    let turns = [pi_turn(), logged_script_turn(), logged_shell_turn()];
    let needles = turns.map(|turn| turn.needles());
    for (needle, bytes) in needles.into_iter().flatten() {
        let is_there = memchr::memmem::find(log.as_bytes(), &bytes).is_some();
        assert!(!is_there, "{needle}: {log}");
    }
    // A pass that holds such a result tells no count of bytes: that of its tag would be the result's own.
    let mut timed = lines
        .iter()
        .filter(|line| line.contains(" tag_mint_new="))
        .peekable();
    assert!(
        timed
            .peek()
            .is_some_and(|line| !line.contains(" tag_mint_new=0 ")),
        "{log}"
    );
    for line in timed {
        let is_silent =
            line.contains(" tokenize_bytes=0 ") && line.contains(" tag_mint_tokenized_bytes=0 ");
        assert!(is_silent, "{line}");
    }
    for path in ["transient_source_capture", "transient_failed_command"] {
        let line =
            format!("daemon: left out a transient tool's result or the answer to one: {path}");
        let told = lines.iter().filter(|told| told.ends_with(&line)).count();
        assert_eq!(told, 3, "{path}: {log}");
    }
}

/// What a harness's own summary says in the tests below: the words of a result of [`pi_turn`] and of [`opencode_turn`], the
/// same in other words, and what no result said.
const RETOLD: [&str; 3] = [
    "granite whistle borrows a slow umbrella",
    "a stone pipe takes a lazy parasol on loan",
    "plum anvils drift over the quiet harbor",
];
/// What the older of OpenCode's two summaries says, and the reasoning that each of the two holds.
const OLDER: &str = "birch ladders hum below a narrow moon";
const THOUGHT: &str = "cedar bells count the sleeping boats";
/// The second text of each.
const SECOND: &str = "So it stands.";
/// What an extension of Pi's says in a row of its own, which stands under a reserved id as a summary does.
const CUSTOM: &str = "ivory gulls fold the evening paper";

/// The window that opens with a summary of the harness's own, of the kind `of`, that says `text`, and one exchange behind
/// it. OpenCode's opens with its newest compaction, whose step ended by `stop` in one kind alone, and an older one's summary stands
/// third, where the codec leaves it out of the messages. The one without an id has no `info` either, so its members stand
/// beside its parts.
fn behind_a_summary(of: &str, text: &str) -> Turn {
    if let "compactionSummary" | "branchSummary" = of {
        let mut turn = pi_turn();
        let said = [json!({ "type": "text", "text": "I go on." })];
        turn.rows = vec![
            pi_row(
                &format!("eidnara:{of}:c0ffee00"),
                json!({ "role": of, "summary": text, "timestamp": AT_MS + 5 }),
            ),
            pi_row(
                "eidnara:custom:c0ffee01",
                json!({ "role": "custom", "customType": "made", "content": CUSTOM, "display": true, "timestamp": AT_MS + 6 }),
            ),
            pi_row(
                "u2",
                json!({ "role": "user", "content": "go on", "timestamp": AT_MS + 6 }),
            ),
            pi_row(
                "a9",
                json!({ "role": "assistant", "stopReason": "stop", "timestamp": AT_MS + 7, "content": said }),
            ),
        ];
        return turn;
    }
    let says = |text: &str| json!([{ "type": "text", "text": text }]);
    let summary = |id: &str, finish: &str, text: &str| {
        let parts = json!([
            { "type": "step-start" }, { "type": "reasoning", "text": THOUGHT }, { "type": "text", "text": text },
            { "type": "text", "text": SECOND },
        ]);
        let mut row = opencode_row(id, "assistant", AT_MS + 5, parts);
        row["info"]["summary"] = json!(true);
        row["info"]["finish"] = json!(finish);
        row
    };
    let finish = if of == "a summary that ended" {
        "stop"
    } else {
        "length"
    };
    let mut newest = summary("s2", finish, text);
    if of == "a summary without an id" {
        let mut row = newest["info"].take();
        row.as_object_mut().unwrap().remove("id");
        row["parts"] = newest["parts"].take();
        newest = row;
    }
    let mut turn = opencode_turn();
    turn.rows = vec![
        opencode_row("c2", "user", AT_MS + 4, json!([{ "type": "compaction" }])),
        newest,
        summary("s1", "stop", OLDER),
        opencode_row("u2", "user", AT_MS + 6, says("go on")),
        opencode_row("a9", "assistant", AT_MS + 7, says("I go on.")),
    ];
    turn
}

/// A summary that the harness made itself can repeat a listed tool's result, and nothing tells whether it does. So while a
/// tool is listed, or the list cannot be read, no file and no cell below the data home holds a word of one, whatever it
/// says and whatever stood ahead of it: a listed tool's result, other messages, or nothing, as in a fork that Pi opens with
/// Eidnara's own history of the first session. The summarizer is shown its size, and the model gets it whole. A second pass
/// leaves the rows as they stand. A rule for one kind, for a summary that holds a result's bytes, for the messages without
/// the rows that the codec leaves out, or for a session in which the tool ran, each keeps a text that is looked for here. With no
/// tool listed the texts are kept, which also shows that the scan sees their places.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_harnesss_own_summary_is_stored_in_no_row_while_a_tool_is_listed() {
    let text = format!(
        "<session-history>\n## 1-2 · counted\n{}\n</session-history>",
        RETOLD.join("\n")
    );
    let vault = || listed(&[VAULT]);
    let ordinary = |turn: fn() -> Turn| (turn().later)(1).to_vec();
    // The words that Pi puts around a summary for the model are counted too: 107 bytes, or 99 for a branch. OpenCode's has a
    // second text of 13, and the one size stands for both.
    // Pi compacts behind a file that the user gave with a message, ahead of the answer, and the summary retells the file.
    let given = turns_with(RETOLD[0])[0].rows[..3].to_vec();
    for (of, ahead, tools, has_summarizer, around) in [
        ("compactionSummary", given, listed(&["read"]), true, 107),
        ("compactionSummary", pi_turn().rows, vault(), true, 107),
        ("compactionSummary", vec![], vault(), true, 107),
        (
            "branchSummary",
            ordinary(pi_turn),
            TransientTools::every(),
            true,
            99,
        ),
        (
            "a summary",
            opencode_turn().rows,
            TransientTools::every(),
            true,
            13,
        ),
        ("a summary", opencode_turn().rows, vault(), false, 13),
        ("a summary that ended", vec![], vault(), true, 13),
        ("a summary without an id", vec![], vault(), true, 13),
    ] {
        let mut sizes = Vec::new();
        for tools in [tools, TransientTools::default()] {
            let is_listed = !tools.is_empty();
            let case = format!("{of}, {} ahead, {has_summarizer}, {is_listed}", ahead.len());
            let producer = Arc::new(ProducerState::default());
            let (handler, store, dir, project) =
                handler_with_store_and_kernel(Arc::clone(&producer), keeping(listed(&[]))).await;
            let mut turn = behind_a_summary(of, &text);
            let mut bound = binding_with_harness(project.to_str().unwrap(), turn.harness, SESSION);
            bound.config = keeping(tools.clone());
            if !has_summarizer {
                bound.config.model_chain.clear();
            }
            handler.bind_route(test_route(7), bound);
            // With an owner on record and the review's gate open, a fold that finds a fact retains its publication.
            let root = project.to_str().unwrap();
            activate_module_authority(&store, "ctx-made", "git:made", root, "memories");
            (handler.memory_reviewer_status)
                .set_activation(memory_reviewer::lifecycle::ActivationState::Open);
            copy_each_retained_publication(&dir.path().join("data"));
            *producer.next_fact.lock().unwrap() =
                Some("[s2:0-3] A rule of the session.".to_owned());
            let summary = usize::from(turn.harness == "opencode");
            // OpenCode's message without an id is named by a hash.
            let name = sha256_hex(turn.rows[summary].to_string().as_bytes())[..24].to_owned();
            let mut needles: Vec<_> = RETOLD
                .iter()
                .chain([&OLDER, &THOUGHT, &SECOND])
                .map(|text| (text.to_string(), text.as_bytes().to_vec()))
                .collect();
            needles.push(("the name".to_owned(), name.into_bytes()));
            let messages = turn.messages();
            let blocks = messages[summary].ck.content().iter();
            let blocks: Vec<_> = blocks
                .map(|block| serde_json::to_value(block).unwrap().to_string())
                .collect();
            let texts = [&*text, OLDER, THOUGHT, SECOND];
            for whole in blocks.iter().map(String::as_str).chain(texts) {
                let half = sha2::Sha256::digest(whole)[1..16].to_vec();
                needles.push(("a digest".to_owned(), hex(&half).into_bytes()));
                needles.push(("a digest".to_owned(), half));
            }

            let window = std::mem::take(&mut turn.rows);
            if !ahead.is_empty() {
                turn.rows = ahead.clone();
                source_capture_tests::pass(&handler, turn.request(0, 1_000)).await;
                settled(&handler).await;
            }
            turn.rows = window;
            let says = summary_texts(of, &text);
            let mut rows = Vec::new();
            for _ in 0..2 {
                let served = source_capture_tests::pass(&handler, turn.request(0, 1_000)).await;
                settled(&handler).await;
                assert_eq!(said_by(&served, RETOLD[0]), [&*says], "{case}");
                let tags = store.load_tags_for_session(SESSION).unwrap();
                rows.push(format!(
                    "{tags:?} {:?}",
                    store.all_block_identities_for_test(SESSION)
                ));
            }
            assert_eq!(rows[0], rows[1], "{case}");
            let tags = store.load_tags_for_session(SESSION).unwrap();
            let tags: BTreeMap<_, _> = tags.iter().map(|tag| (&*tag.block_id, tag)).collect();
            // What stands of it is its place, its kind and its count of tokens, and the fixed word. The words of the user and of the extension stand as ever.
            let id = codec::native_id(turn.profile, &turn.rows[summary], &tools).unwrap();
            if is_listed {
                let stored = &store.all_block_identities_for_test(SESSION)[&*id];
                let stored = stored
                    .iter()
                    .map(|block| [&*block.kind_tag, &*block.byte_fingerprint]);
                let kinds: &[&str] = match turn.harness {
                    "pi" => &["text"],
                    _ => &["opaque", "reasoning", "text", "text"],
                };
                let words: Vec<_> = kinds.iter().map(|kind| [*kind, TRANSIENT_DIGEST]).collect();
                assert_eq!(stored.collect::<Vec<_>>(), words, "{case}");
            }
            let of_block = |index: usize| {
                let tag = tags.get(&*format!("{id}#{index}"))?;
                assert_eq!(tag.source_bytes.is_empty(), is_listed, "{case}: {tag:?}");
                Some((index, tag.kind.clone(), tag.token_count))
            };
            let sized: Vec<_> = (0..blocks.len()).filter_map(of_block).collect();
            let expected = if has_summarizer { says.len() } else { 0 };
            assert_eq!(sized.len(), expected, "{case}: {sized:?}");
            sizes.push(sized);
            for message in &messages[summary + 1..] {
                let is_kept = |tag: &&memory_store::TagRow| !tag.source_bytes.is_empty();
                let is_kept = tags
                    .get(&*format!("{}#0", message.mid))
                    .is_some_and(is_kept);
                let is_user = message.ck.role == "user";
                assert!(
                    !has_summarizer || !is_user || is_kept,
                    "{case}: {}",
                    message.mid
                );
            }
            // Where no listed tool ran, source capture has skipped no result and no answer.
            let has_result = ahead.iter().any(|row| row.to_string().contains(RETOLD[0]));
            let counts = counts_in_host_status(&handler).await;
            let skipped = counts["transient_source_capture"].as_u64().unwrap();
            assert_eq!(skipped > 0, is_listed && has_result, "{case}: {counts}");
            let mut found = found_below(dir.path(), &needles);
            if has_summarizer {
                let fired = source_capture_tests::pass(&handler, turn.request(40, 48_000)).await;
                assert_eq!(
                    fired["history_summarizer"]["fired"], true,
                    "{case}: {fired}"
                );
                wait_for_count(&producer.starts, 1).await;
                wait_for_idle(&store).await;
                settled(&handler).await;
                found.extend(found_below(dir.path(), &needles));
                let prompts = producer.prompts.lock().unwrap().clone();
                let labels = prompts
                    .iter()
                    .map(|prompt| prompt.matches("[harness summary withheld;").count());
                assert_eq!(labels.max(), Some(usize::from(is_listed)), "{case}");
                let prompts = prompts.concat();
                let sized = format!("[harness summary withheld; bytes={}]", text.len() + around);
                assert_eq!(prompts.contains(&sized), is_listed, "{case}: {prompts}");
                let has_second = !is_listed && turn.harness == "opencode";
                assert_eq!(prompts.contains(SECOND), has_second, "{case}: {prompts}");
                assert!(!prompts.contains(THOUGHT), "{case}: {prompts}");
                let retained = if is_listed { &sized } else { RETOLD[1] };
                let retained = [("it".to_owned(), retained.as_bytes().to_vec())];
                let retained = found_below(dir.path(), &retained);
                let is_copied =
                    |found: &String| found.ends_with("store.db:made_copies.payload inflated: it");
                assert!(retained.iter().any(is_copied), "{case}: {retained:#?}");
                // The answer to the listed result ahead has its own label.
                let answer = prompts.contains("[answer withheld; bytes=8]");
                assert_eq!(answer, is_listed && has_result, "{case}: {prompts}");
                for text in RETOLD {
                    assert_eq!(prompts.contains(text), !is_listed, "{case}: {prompts}");
                }
            }
            if is_listed {
                assert_eq!(found, BTreeSet::new(), "{case}");
                continue;
            }
            let is_kept = |place: &str, text: &str| {
                found
                    .iter()
                    .any(|found| found.contains(place) && found.ends_with(text))
            };
            assert_eq!(
                is_kept("store.db:block_identities.", "a digest"),
                has_summarizer,
                "{case}: {found:#?}"
            );
            for text in &RETOLD[1..] {
                assert_eq!(
                    is_kept("store.db:tags.source_bytes", text),
                    has_summarizer,
                    "{case}: {found:#?}"
                );
                assert_eq!(
                    is_kept("/objects/", text),
                    of.starts_with("a summary") && !of.ends_with("an id"),
                    "{case}: {found:#?}"
                );
            }
            assert_eq!(
                is_kept("/objects/", OLDER),
                turn.harness == "opencode",
                "{case}: {found:#?}"
            );
            assert_eq!(
                is_kept("store.db:tags.", "the name"),
                of == "a summary without an id",
                "{case}: {found:#?}"
            );
        }
        assert_eq!(sizes[0], sizes[1], "{of}");
    }
}

/// The texts that the model is given of a summary of the kind `of` that says `text`: Pi puts its own words around it.
fn summary_texts(of: &str, text: &str) -> Vec<String> {
    let (ahead, behind) = match of {
        "compactionSummary" => (
            "The conversation history before this point was compacted into the following summary:\n\n<summary>\n",
            "\n</summary>",
        ),
        "branchSummary" => (
            "The following is a summary of a branch that this conversation came back from:\n\n<summary>\n",
            "</summary>",
        ),
        _ => return vec![text.to_owned(), SECOND.to_owned()],
    };
    vec![format!("{ahead}{text}{behind}")]
}

/// The texts that the model is given of each message in which one holds `word`, in their order and without the daemon's tags
/// ahead of them.
fn said_by(served: &Value, word: &str) -> Vec<Vec<String>> {
    let rows = served["native_messages"].as_array().unwrap().iter();
    let texts = rows.map(|row| {
        let said = row.get("parts").unwrap_or(&row["message"]["content"]);
        let parts = said.as_array().into_iter().flatten();
        let texts = parts.filter(|part| part["type"] == "text");
        let texts = texts.map(|part| part["text"].as_str().unwrap());
        texts
            .map(|text| {
                text.split_once("§ ")
                    .map_or(text, |(_, text)| text)
                    .to_owned()
            })
            .collect::<Vec<_>>()
    });
    texts
        .filter(|texts| texts.iter().any(|text| text.contains(word)))
        .collect()
}

/// Whose words are kept where they repeat a listed tool's result: the user's own, and those that OpenCode hands the parent
/// of a subagent as the result of `task`, unless that tool is listed too. A rule that looks for the words of a result, or
/// that takes the result of `task` for a summary, fails one of the first two.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn words_that_repeat_a_listed_tools_result_are_kept_unless_their_own_tool_is_listed() {
    let found_behind = async |repeats: Value, tools: &[&str]| {
        let (handler, _store, dir, project) =
            handler_with_store_and_kernel(Arc::default(), keeping(listed(&[]))).await;
        let mut turn = opencode_turn();
        turn.rows.push(repeats);
        let mut bound = binding_with_harness(project.to_str().unwrap(), turn.harness, SESSION);
        bound.config = keeping(listed(tools));
        handler.bind_route(test_route(7), bound);
        source_capture_tests::pass(&handler, turn.request(0, 1_000)).await;
        settled(&handler).await;
        found_below(
            dir.path(),
            &[("it".to_owned(), RETOLD[0].as_bytes().to_vec())],
        )
    };
    let text = format!("It says: {}", RETOLD[0]);
    let user = opencode_row(
        "u2",
        "user",
        AT_MS + 9,
        json!([{ "type": "text", "text": text }]),
    );
    // The model's answer to the first result, which is withheld, stands ahead of the call.
    let task = opencode_row(
        "a2",
        "assistant",
        AT_MS + 9,
        json!([
            { "type": "step-start" }, { "type": "text", "text": "I ask another." },
            { "type": "tool", "callID": "c9", "tool": "task", "state": {
                "status": "completed", "title": "", "metadata": {}, "input": { "prompt": "count" }, "output": text,
                "time": { "start": AT_MS + 9, "end": AT_MS + 10 } } },
        ]),
    );
    let kept = "data/eidnara/context/store.db:tags.source_bytes: it";
    assert!(found_behind(user, &[VAULT]).await.contains(kept));
    assert!(found_behind(task.clone(), &[VAULT]).await.contains(kept));
    assert_eq!(found_behind(task, &[VAULT, "task"]).await, BTreeSet::new());
}

/// A bound handler over the rows of `turn`, behind one pass, on a route that lists [`VAULT`].
async fn behind_a_pass(
    turn: &Turn,
    has_summarizer: bool,
    producer: &Arc<ProducerState>,
) -> (Handler, Arc<MemoryStore>, tempfile::TempDir) {
    let (handler, store, dir, project) =
        handler_with_store_and_kernel(Arc::clone(producer), keeping(listed(&[]))).await;
    let mut bound = binding_with_harness(project.to_str().unwrap(), turn.harness, SESSION);
    bound.config = keeping(listed(&[VAULT]));
    if !has_summarizer {
        bound.config.model_chain.clear();
    }
    handler.bind_route(test_route(7), bound);
    source_capture_tests::pass(&handler, turn.request(0, 1_000)).await;
    settled(&handler).await;
    (handler, store, dir)
}

/// A session that the harness folds has no tag of a transient result that stands in a message of its own. Its identity
/// holds the fixed word in both kinds of session: by it a later pass knows the result once the list names its tool no more.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_session_that_the_harness_folds_has_no_tag_of_a_transient_result() {
    let mut turn = pi_turn();
    turn.rows.truncate(3);
    for has_summarizer in [true, false] {
        let (_handler, store, _dir) = behind_a_pass(&turn, has_summarizer, &Arc::default()).await;
        let tags = store.load_tags_for_session(SESSION).unwrap();
        assert_eq!(
            tags.iter().any(|tag| tag.block_id == "r1#0"),
            has_summarizer
        );
        let identities = store.all_block_identities_for_test(SESSION);
        assert_eq!(
            identities["r1"][0].byte_fingerprint, TRANSIENT_DIGEST,
            "{identities:?}"
        );
    }
}

/// A client of the daemon's own message form can mark a message as a summary. That alone withholds nothing: only a native row
/// of Pi or OpenCode tells the daemon of one.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_message_that_a_client_marks_as_a_summary_is_kept_as_any_other() {
    let mut turn = owned_turn();
    turn.rows = vec![
        json!({ "mid": "s1", "ck": { "role": "assistant", "content": [{ "kind": { "type": "text", "text": RETOLD[0] } }],
            "meta": { "harness_id": "s1", "summary": true } } }),
        json!({ "mid": "u2", "ck": { "role": "user", "content": [{ "kind": { "type": "text", "text": "go on" } }],
            "meta": { "harness_id": "u2" } } }),
    ];
    let producer = Arc::default();
    let (handler, store, _dir) = behind_a_pass(&turn, true, &producer).await;
    let block = json!({ "kind": { "text": RETOLD[0], "type": "text" } }).to_string();
    let identity = &store.all_block_identities_for_test(SESSION)["s1"][0];
    assert_eq!(identity.byte_fingerprint, sha256_hex(block.as_bytes()));
    // This form of a message has no tag row, so its text is read where a fold does.
    source_capture_tests::pass(&handler, turn.request(40, 48_000)).await;
    wait_for_count(&producer.starts, 1).await;
    wait_for_idle(&store).await;
    let prompts = producer.prompts.lock().unwrap().concat();
    assert!(prompts.contains(RETOLD[0]), "{prompts}");
}

/// Source capture takes nothing of a withheld summary's message: neither what it says nor the settled result of a tool that is
/// not listed, in the newest summary and in an older one that the codec leaves out of the messages, at the first pass, at the
/// same one again and under another list, nor that of a listed tool once the list names another one alone. A cut of the texts
/// alone publishes each of them. The word that a pass stored of an unlisted tool's result opens no wait, so the model's answer behind the summary is kept at each pass. Without a list all is kept.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_withheld_summary_gives_no_source_whatever_it_holds() {
    let needles = RETOLD.map(|text| (text.to_owned(), text.as_bytes().to_vec()));
    for (tool, lists) in [
        ("lathe", [&[VAULT][..], &[VAULT], &["other"]]),
        (VAULT, [&[VAULT], &["other"], &["other"]]),
        ("lathe", [&[], &[], &[]]),
    ] {
        let mut turn = behind_a_summary("a summary", RETOLD[0]);
        for (row, output) in [(1, RETOLD[1]), (2, RETOLD[2])] {
            turn.rows[row]["parts"].as_array_mut().unwrap().push(json!({
                "type": "tool", "callID": format!("c{row}7"), "tool": tool, "state": {
                    "status": "completed", "title": "", "metadata": {}, "input": {}, "output": output,
                    "time": { "start": AT_MS + 5, "end": AT_MS + 6 } } }));
        }
        let case = format!("{tool}, {lists:?}");
        let (handler, store, dir, project) = handler_for(&turn, lists[0], false).await;
        // A first pass stands while the summary is being written, and keeps no row of it ahead of its end.
        let mut begun = turn.request(0, 1_000);
        begun["mid_turn"] = json!(true);
        let mut rows = turn.rows[..2].to_vec();
        rows[1]["info"].as_object_mut().unwrap().remove("finish");
        begun[turn.member] = json!(rows);
        source_capture_tests::pass(&handler, begun).await;
        settled(&handler).await;
        for tools in lists {
            bind_list(&handler, &turn, &project, tools, false);
            pass_over(&handler, &turn, &turn.rows).await;
            let answer = &store.all_block_identities_for_test(SESSION)["a9"][0];
            let is_withheld = answer.byte_fingerprint == TRANSIENT_DIGEST;
            assert_eq!(is_withheld, tool == VAULT, "{case}, {tools:?}");
        }
        let found = found_below(&dir.path().join("kernel"), &needles);
        for text in RETOLD {
            let is_a_source = found.iter().any(|found| found.ends_with(text));
            assert_eq!(
                is_a_source,
                lists[0].is_empty(),
                "{case}, {text}: {found:#?}"
            );
        }
    }
}

/// Memory takes nothing of a withheld summary that a client offers, and holds nothing of it for a later pass, while it takes
/// the model's answer behind it. A hold that knows the answers alone takes the summary.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn memory_takes_nothing_of_a_withheld_summary_that_is_offered() {
    let turn = behind_a_summary("a summary", RETOLD[0]);
    let (handler, _store, _dir) = behind_a_pass(&turn, true, &Arc::default()).await;
    for (id, text, jobs) in [("s2", RETOLD[0], 0), ("a9", "I go on.", 1)] {
        let said = json!({ "id": id, "role": "assistant", "text": text });
        let offered =
            json!({ "method": "memory.capture", "session_id": SESSION, "messages": [said] });
        let answer = tool_body(handler.handle_memory_capture(test_route(7), &offered).await);
        assert_eq!(answer["state"], "accepted", "{id}: {answer}");
        assert_eq!(
            answer["jobs"].as_array().unwrap().len(),
            jobs,
            "{id}: {answer}"
        );
        let hold = handler.route_hold(test_route(7)).unwrap();
        assert_eq!(memory_capture::lock_hold(&hold).held_ids().len(), 0, "{id}");
    }
}

/// Where the harness folds, a pass reads the identities of the withheld messages that its window still has as messages. That
/// of an older summary which the codec leaves out by now is not read, so a row that cannot be read fails no pass.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn no_identity_is_read_of_a_summary_that_is_no_message_any_more() {
    let turn = behind_a_summary("a summary that ended", RETOLD[0]);
    let (handler, store, dir) = behind_a_pass(&turn, false, &Arc::default()).await;
    assert!(
        store
            .all_block_identities_for_test(SESSION)
            .contains_key("s2")
    );
    let broken = rusqlite::Connection::open(store_file(&dir.path().join("data"))).unwrap();
    let broke = broken.execute(
        "UPDATE block_identities SET identities='no list' WHERE mid='s2'",
        [],
    );
    assert_eq!(broke.unwrap(), 1);
    let mut later = turn.clone();
    let mut newest = turn.rows[1].clone();
    newest["info"]["id"] = json!("s3");
    let front = [turn.rows[0].clone(), newest, turn.rows[1].clone()];
    later.rows.splice(0..2, front);
    let served = source_capture_tests::pass(&handler, later.request(0, 1_000)).await;
    assert_eq!(served["status"], "ok", "{served}");
}

/// OpenCode gives each message an id. Of two summaries without one that differ in what they say alone, a route with a listed
/// tool makes one name, since the name says nothing of the text, and a route without one makes two. What else the row holds
/// stays part of the name.
#[test]
fn a_summary_without_an_id_is_named_by_nothing_that_it_says() {
    let [ours, others] = [RETOLD[0], RETOLD[1]]
        .map(|text| behind_a_summary("a summary without an id", text).rows[1].take());
    let mut later = ours.clone();
    later["time"]["created"] = json!(AT_MS + 9);
    let name = |row, tools| codec::opencode::message_key(row, tools).into_owned();
    let (some, none) = (listed(&[VAULT]), listed(&[]));
    assert_eq!(name(&ours, &some), name(&others, &some));
    assert_ne!(name(&ours, &some), name(&later, &some));
    assert_ne!(name(&ours, &none), name(&others, &none));
}

/// Which rows are summaries, and which id each has, is for the codec of the window to say. A member that a row has beside
/// that codec's own makes no other harness's row of it: OpenCode's summary stays one beside a `message`, also for source
/// capture, and a user's row of Pi beside OpenCode's marks is none.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_summary_is_told_by_the_codec_of_its_window_alone() {
    let text = vec![("it".to_owned(), RETOLD[0].as_bytes().to_vec())];
    let mut opencode = behind_a_summary("a summary", RETOLD[0]);
    opencode.rows[1]["message"] = json!({ "role": "user" });
    let (_handler, _store, dir) = behind_a_pass(&opencode, true, &Arc::default()).await;
    assert_eq!(found_below(dir.path(), &text), BTreeSet::new());

    let mut pi = pi_turn();
    pi.rows.truncate(1);
    pi.rows[0]["message"]["content"] = json!(RETOLD[0]);
    pi.rows[0]["summary"] = json!(true);
    pi.rows[0]["info"] = json!({ "summary": true });
    let (_handler, _store, dir) = behind_a_pass(&pi, true, &Arc::default()).await;
    let found = found_below(dir.path(), &text);
    for place in ["store.db:tags.source_bytes", "/objects/"] {
        assert!(
            found.iter().any(|found| found.contains(place)),
            "{place}: {found:#?}"
        );
    }

    // Nor does such a member of a row of Pi give it another message's id: the summary is withheld, and that message is kept.
    let mut named = behind_a_summary("compactionSummary", RETOLD[0]);
    named.rows[0]["parts"] = json!([]);
    named.rows[0]["info"] = json!({ "id": "u2" });
    let (_handler, store, dir) = behind_a_pass(&named, true, &Arc::default()).await;
    assert_eq!(found_below(dir.path(), &text), BTreeSet::new());
    let tags = store.load_tags_for_session(SESSION).unwrap();
    let user = tags.iter().find(|tag| tag.block_id == "u2#0").unwrap();
    assert_eq!(user.source_bytes, b"go on");
}

/// The class of a window asks for the list itself, and for whether the session has withheld something: without either there
/// is no summary to withhold, whoever asks. In a session that has withheld something a summary is withheld under an empty
/// list too, since it can repeat what a pass withheld.
#[test]
fn a_window_on_a_route_without_a_list_withholds_nothing() {
    let turn = behind_a_summary("compactionSummary", RETOLD[0]);
    let dir = tempfile::tempdir().unwrap();
    let store = crate::transform::tests::store(dir.path());
    let mut request: TransformRequest = serde_json::from_value(turn.request(0, 1_000)).unwrap();
    let has_withheld = ModuleMeta {
        has_withheld: true,
        ..Default::default()
    };
    for (tools, meta, is_withheld) in [
        (listed(&[]), ModuleMeta::default(), false),
        (listed(&[VAULT]), ModuleMeta::default(), true),
        (listed(&[]), has_withheld, true),
    ] {
        request.transient_tools = tools;
        let found = TransientAnswers::in_window(
            &store,
            &request,
            &meta,
            (&[], BTreeMap::new()),
            &transient::native_rows(&request, false),
        )
        .unwrap();
        assert_eq!(
            found.is_a_summary("eidnara:compactionSummary:c0ffee00"),
            is_withheld
        );
    }
}

/// A summary that the harness makes behind an emptied list can repeat what a pass of its session withheld. So in a session
/// that has withheld something no file and no cell holds a word of it, as while the tool was listed. In a session that
/// withheld nothing the same summary is kept, which also shows that the scan sees its places. A daemon that asks the route's
/// list alone keeps the summary of the first session too.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_harnesss_own_summary_stays_out_behind_an_emptied_list_where_a_pass_has_withheld() {
    // The summary repeats the listed tool's last result and says more of its own, which stands nowhere else.
    let texts = [(RETOLD[2].to_owned(), RETOLD[2].as_bytes().to_vec())];
    for (of, turn) in [
        ("compactionSummary", pi_turn as fn() -> Turn),
        ("a summary", opencode_turn),
    ] {
        for first in [&[VAULT][..], &[]] {
            let (turn, summary) = (turn(), behind_a_summary(of, &RETOLD.join("\n")));
            let (handler, _store, dir, project) = handler_for(&turn, first, false).await;
            pass_over(&handler, &turn, &turn.rows).await;
            bind_list(&handler, &turn, &project, &[], false);
            pass_over(&handler, &summary, &summary.rows).await;
            let found = found_below(dir.path(), &texts);
            assert_eq!(found.is_empty(), !first.is_empty(), "{of}: {found:#?}");
        }
    }
}

/// The search for a hint asks what the user's newest message says, and stores what it found. A withheld summary that ends the
/// window is no such question. Without the list it is one, as before.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn no_hint_is_looked_for_by_what_a_withheld_summary_says() {
    let mut turn = behind_a_summary("compactionSummary", &RETOLD.join(". "));
    turn.rows.truncate(1);
    for tools in [listed(&[VAULT]), listed(&[])] {
        let is_listed = !tools.is_empty();
        let (handler, store, _dir, project) =
            handler_with_store_and_kernel(Arc::default(), keeping(listed(&[]))).await;
        let mut bound = binding_with_harness(project.to_str().unwrap(), turn.harness, SESSION);
        bound.config = keeping(tools);
        bound.config.auto_search.enabled = true;
        handler.bind_route(test_route(7), bound);
        for _ in 0..2 {
            source_capture_tests::pass(&handler, turn.request(0, 1_000)).await;
        }
        let hints = store.load_user_hints(SESSION).unwrap();
        assert_eq!(hints.is_empty(), is_listed, "{hints:?}");
    }
}

/// Nor is the size of a summary that Pi made itself part of what a handoff holds, so one past the bound keeps no other
/// message of the window from being captured. Neither is what else its row holds.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_handoff_is_charged_nothing_of_a_withheld_summary_of_pis() {
    let (handler, store, _dir, project) =
        handler_with_store_and_kernel(Arc::default(), keeping(listed(&[]))).await;
    let charged = |of: &str, size: usize, tools: TransientTools| {
        let mut turn = behind_a_summary(of, &"a".repeat(size));
        turn.rows[0]["message"]["details"] = json!("b".repeat(size));
        let mut request: TransformRequest = serde_json::from_value(turn.request(0, 1_000)).unwrap();
        request.transient_tools = tools.clone();
        let held = handler.source_capture.offer(source_capture::Offer {
            profile: turn.profile,
            session_id: SESSION.to_owned(),
            project: kernel_routes::ProjectBinding::new(&project),
            window: turn.rows.iter().cloned().map(Arc::new).collect(),
            epoch: handler.source_capture.epoch(),
            documents: None,
            candidates: false,
            transient_answers: TransientAnswers::in_window(
                &store,
                &request,
                &Default::default(),
                (&[], BTreeMap::new()),
                &transient::native_rows(&request, false),
            )
            .unwrap(),
            transient_tools: tools,
        });
        held.map(|_held| handler.source_capture.report(false, now_ms())["retained_bytes"].clone())
    };
    for of in ["compactionSummary", "branchSummary"] {
        let small = charged(of, 1, listed(&[VAULT]));
        assert!(small.is_some(), "{of}");
        assert_eq!(charged(of, 40 << 20, listed(&[VAULT])), small, "{of}");
        assert_eq!(charged(of, 40 << 20, listed(&[])), None, "{of}");
    }
}

/// Two rewrites of a message's text are stored for the passes to come: its terse form, and what is left behind the cut of a
/// reminder. Of a withheld summary neither is made, so the model gets its text and nothing stands of it. Without the list
/// both are made, which also shows that the scan sees their place.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn no_rewrite_of_a_withheld_summary_is_stored() {
    let text = format!(
        "<system-reminder>made up</system-reminder>\nquillfeather. {}",
        "It is really just a very long word. ".repeat(20)
    );
    let needle = vec![("it".to_owned(), b"quillfeather".to_vec())];
    for of in ["compactionSummary", "a summary"] {
        for is_listed in [true, false] {
            let case = format!("{of}, listed: {is_listed}");
            let turn = behind_a_summary(of, &text);
            let (handler, _store, dir, project) =
                handler_with_store_and_kernel(Arc::default(), keeping(listed(&[]))).await;
            let mut bound = binding_with_harness(project.to_str().unwrap(), turn.harness, SESSION);
            bound.config = keeping(listed(if is_listed { &[VAULT] } else { &[] }));
            handler.bind_route(test_route(7), bound);
            source_capture_tests::pass(&handler, turn.request(0, 1_000)).await;
            let mut rewriting = turn.request(1, 1_000);
            rewriting["render_config"] = json!("cfg1");
            rewriting["protected_tags"] = json!(0);
            rewriting["terse_text_compression_enabled"] = json!(true);
            rewriting["terse_text_compression_min_chars"] = json!(100);
            let served = source_capture_tests::pass(&handler, rewriting).await;
            settled(&handler).await;
            let said = said_by(&served, "quillfeather");
            let whole = summary_texts(of, &text);
            assert_eq!(said.len(), 1, "{case}: {said:?}");
            assert_eq!(said[0] == whole, is_listed, "{case}: {said:?}");
            assert_eq!(said[0][1..], whole[1..], "{case}");
            let found = found_below(dir.path(), &needle);
            let is_frozen = found
                .iter()
                .any(|found| found.contains("cache_state.core_state"));
            assert_eq!(
                (found.is_empty(), is_frozen),
                (is_listed, !is_listed),
                "{case}: {found:#?}"
            );
        }
    }
}

/// The trace of a pass says which served block changed and how much stood ahead of it. The size of a withheld summary does not
/// show there, and a change of what it says is none, at any block. Without the list its size shows, and so does the change.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_divergence_behind_a_withheld_summary_counts_nothing_of_it() {
    let traced = async |text: &str, is_listed: bool| {
        let mut turn = behind_a_summary("compactionSummary", text);
        let (handler, _store, dir, project) =
            handler_with_store_and_kernel(Arc::default(), keeping(listed(&[]))).await;
        let mut bound = binding_with_harness(project.to_str().unwrap(), turn.harness, SESSION);
        bound.config = keeping(listed(if is_listed { &[VAULT] } else { &[] }));
        handler.bind_route(test_route(7), bound);
        source_capture_tests::pass(&handler, turn.request(0, 1_000)).await;
        let mut traces = Vec::new();
        for (row, member, words) in [(2, "content", "go on twice"), (0, "summary", "other words")] {
            turn.rows[row]["message"][member] = json!(words);
            source_capture_tests::pass(&handler, turn.request(0, 1_000)).await;
            let mut trace = String::new();
            each_cell(&store_file(&dir.path().join("data")), |cell, bytes| {
                if cell == "pass_trace.first_divergence" {
                    trace = String::from_utf8_lossy(bytes).into_owned();
                }
            });
            traces.push(trace);
        }
        traces
    };
    let long = "a long word ".repeat(90);
    let (short, longer) = (traced("a word", true).await, traced(&long, true).await);
    assert!(short[0].contains("u2#0"), "{short:?}");
    assert_eq!(longer, short);
    assert_eq!(short[1], "");
    let (short, longer) = (traced("a word", false).await, traced(&long, false).await);
    assert_ne!(longer[0], short[0]);
    assert!(short[1].contains("compactionSummary"), "{short:?}");
}

/// A turn of Pi in which the person runs `command` with `!`, which says `output`, asks on, and is answered with `answer`.
fn pi_shell_turn(command: &str, output: &'static str, answer: &'static str) -> Turn {
    let said = |id: &str, at_ms: u64, text: &str| {
        pi_row(
            id,
            json!({ "role": "assistant", "stopReason": "stop", "timestamp": AT_MS + at_ms,
                "content": [{ "type": "text", "text": text }] }),
        )
    };
    let asked = |id: &str, at_ms: u64, text: &str| {
        pi_row(
            id,
            json!({ "role": "user", "content": text, "timestamp": AT_MS + at_ms }),
        )
    };
    let line = json!({ "role": "bashExecution", "command": command, "output": output, "exitCode": 2,
        "cancelled": false, "truncated": false, "timestamp": AT_MS + 2 });
    // The size is the output's own, in bytes; a line that gave none has Pi's words in its place.
    let size = match output.len() {
        0 => "(no output)",
        bytes => format!("[output withheld; bytes={bytes}]").leak(),
    };
    Turn {
        rows: vec![
            asked("u1", 0, "count the coins"),
            said("a1", 1, "Run it yourself."),
            pi_row("b1", line),
            asked("u2", 3, "go on"),
            said("a2", 4, answer),
        ],
        shown: [size, "Command exited with code 2"],
        results: vec![output],
        beside: vec![answer],
        answers: vec!["a2"],
        ..pi_turn()
    }
}

/// A shell line that the person runs with `!` in Pi is a row of its own with the command and its output in one text, and
/// names no tool. Where the list takes `bash`, by its name, by its beginning or since it cannot be read, that output and the
/// answer behind it are found nowhere below the data home behind a pass, a fold and one more pass. The stored line and the
/// summarizer's hold the command and how it ended, and the model gets the bytes that it gets with no list. A rule that
/// compares the entries with the word misses the second list and the third; one that takes the line for a result without
/// a name takes the last one too. The words that begin and end the output and the answer are needles of their own, and so
/// is the digest of the answer's block, so that a part of either, or the answer's identity, is found too.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_shell_line_of_the_persons_own_is_kept_as_a_result_of_bash_is() {
    let [output, answer] = [
        "granite whistle borrows a slow umbrella",
        "velvet orchard counts nine pale ferries",
    ];
    let ends = [
        "granite whistle",
        "slow umbrella",
        "velvet orchard",
        "pale ferries",
    ];
    let mut turn = pi_shell_turn("make coins", output, answer);
    turn.beside.extend(ends);
    let native = |kept: &Kept| {
        let served: Value = serde_json::from_str(&kept.served).unwrap();
        served["native_messages"].clone()
    };
    let plain = keep(&turn, TransientTools::default()).await;
    let line =
        |output: &str| format!("Ran `make coins` ``` {output} ``` Command exited with code 2");
    let sent = json!(format!("```\n{output}\n```\n\nCommand exited with code 2")).to_string();
    assert!(
        plain.served.contains(sent.trim_matches('"')),
        "{}",
        plain.served
    );
    for tools in [listed(&["bash"]), listed(&["ba*"]), TransientTools::every()] {
        let kept = keep(&turn, tools.clone()).await;
        assert_eq!(kept.found, BTreeSet::new(), "{tools:?}");
        assert_eq!(native(&kept), native(&plain), "{tools:?}");
        let shown = line("[output withheld; bytes=39]");
        assert!(kept.prompts.contains(&shown), "{tools:?}: {}", kept.prompts);
        let words = output.split(' ').chain(answer.split(' '));
        for word in words.filter(|word| word.len() > 5) {
            assert!(
                !kept.prompts.contains(word),
                "{tools:?}: {word}: {}",
                kept.prompts
            );
        }
        for shown in turn.shown {
            let place = format!("data/eidnara/context/store.db:tags.source_bytes: {shown}");
            assert!(
                kept.sized[0].contains(&place),
                "{tools:?}: {:?}",
                kept.sized
            );
        }
        // Each pass leaves the answer out of source capture. The line was no source, so it is no skip either.
        assert_eq!(kept.counts["transient_source_capture"], 3, "{tools:?}");
        assert_eq!(kept.counts["adapter_refused"], 3, "{tools:?}");
    }
    let other = keep(&turn, listed(&[VAULT])).await;
    let shown = line(&format!("[not typed: \"{output}\"]"));
    for kept in [&plain, &other] {
        assert_eq!(native(kept), native(&plain));
        assert!(kept.prompts.contains(&shown), "{}", kept.prompts);
        for text in [output, answer].into_iter().chain(ends) {
            let place = format!("data/eidnara/context/store.db:tags.source_bytes: {text:?}");
            assert!(kept.found.contains(&place), "{:#?}", kept.found);
        }
        // The line's block and the answer's.
        for block in [0, 1] {
            let digest = format!(
                "data/eidnara/context/store.db:block_identities.identities: the hex digest of block {block}"
            );
            assert!(kept.found.contains(&digest), "{:#?}", kept.found);
        }
        assert_eq!(kept.counts["transient_source_capture"], 0);
        assert_eq!(kept.counts["adapter_refused"], 3);
    }
}

/// A turn of `harness` in which the person gives files with a message of `content`, a text of Pi and pictures, or parts of
/// OpenCode, and is answered. `lines` are the files', `beside` what else holds them, and `shown` what a row has.
fn given_turn(
    base: Turn,
    content: Value,
    shown: [&'static str; 2],
    lines: &[&'static str],
    mut beside: Vec<&'static str>,
) -> Turn {
    beside.push("velvet orchard counts nine pale ferries");
    let answer = beside[beside.len() - 1];
    let words = ["hello", "Ask on.", "", answer, "go on", "I go on."];
    let at = match base.harness {
        "pi" => "/message/content",
        _ => "/parts",
    };
    let rows = (100..103)
        .flat_map(base.later)
        .zip(words)
        .map(|(mut row, words)| {
            let said = json!([{ "type": "text", "text": words }]);
            *row.pointer_mut(at).unwrap() = if words.is_empty() {
                content.clone()
            } else {
                said
            };
            row
        });
    let (rows, results, answers) = (rows.collect(), lines.to_vec(), vec!["la101"]);
    Turn {
        rows,
        shown,
        results,
        beside,
        answers,
        ..base
    }
}

/// The parts that OpenCode 1.19.6 makes of a file which the person gives: its line, and what it read.
pub(super) fn read_parts(path: &str, read: &str) -> [Value; 2] {
    let line =
        format!("Called the Read tool with the following input: {{\"filePath\":\"{path}\"}}");
    [&*line, read].map(|text| json!({ "type": "text", "synthetic": true, "text": text }))
}

/// A turn of each harness in which the person gives one file that holds `words`, and types one word beside it. OpenCode's
/// holds the file as its address too.
fn turns_with(words: &str) -> [Turn; 2] {
    let text = |text: &str| json!({ "type": "text", "text": text });
    let pis = json!([text(&format!(
        "<file name=\"/w/a\">\n{words}\n</file>\ncount"
    ))]);
    let url = format!("data:text/plain;base64,{}", words.replace(' ', ""));
    let file = json!({ "type": "file", "mime": "text/plain", "filename": "a", "url": url });
    let [line, read] = read_parts("/w/a", words);
    let opencodes = json!([text("count"), line, read, file]);
    [(pi_turn(), pis), (opencode_turn(), opencodes)]
        .map(|(base, content)| given_turn(base, content, [""; 2], &[], vec![]))
}

/// A file that the person gives with a message stands in their own message: in Pi in a block ahead of what was typed, in
/// OpenCode in parts that it marks as its own. Where the list takes `read`, no file and no cell holds a line of one, its
/// base64, or a digest, behind a pass, a fold and one more pass, while the row, the summarizer and the captured source hold
/// what was typed, and the model gets the bytes of a pass with no list. Under `bash` all stands as with no list. A rule that
/// knows a result by its kind keeps the lines, and one that runs to the last `</file>` loses the typed line.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_file_that_the_person_gave_is_kept_by_its_name_and_its_size_alone() {
    const WHISTLE: &str = "granite whistle borrows a slow umbrella";
    const KETTLE: &str = "copper kettle hums beside the north stair";
    const COMET: &str = "hollow comet paints the winter ladder";
    const TYPED: &str = "count the coins\n</file>\nand say so";
    const PICTURE: &str = "dmVsdmV0b3JjaGFyZGNvdW50c25pbmU=";
    const SENT: &str = "Z3Jhbml0ZSB3aGlzdGxlIGJvcnJvd3MgYSBzbG93IHVtYnJlbGxhCg==";
    let typed = json!({ "type": "text", "text": TYPED });
    let notes = &*format!("<file name=\"/w/no\ntes.md\">\n{WHISTLE}\n</file>\n");
    let other = &*format!("<file name=\"/w/b.md\">\n{KETTLE}\n</file>\n");
    let picture = |hints: &str| format!("<file name=\"/w/p.png\">{hints}</file>\n");
    let (bare, sized) = (&*picture(""), &*picture(COMET));
    let (named, pictured) = (
        "<file name=\"/w/no\ntes.md\">\n",
        "<file name=\"/w/p.png\">",
    );
    let both = &[WHISTLE, KETTLE][..];
    let mut turns = Vec::new();
    for (given, name, bytes, lines, marked) in [
        ([notes, "", ""], named, 39, &both[..1], 2),
        ([notes, bare, other], named, 141, both, 3),
        ([bare, notes, ""], pictured, 74, &both[..1], 3),
        ([sized, "", ""], pictured, 37, &[COMET], 3),
    ] {
        let text = given.concat() + TYPED;
        let image = json!({ "type": "image", "data": PICTURE, "mimeType": "image/png" });
        // Pi's content is a bare text too, and another extension can put a picture ahead of the text.
        let said = json!({ "type": "text", "text": text });
        let content = match given {
            [_, "", ""] if marked == 2 => json!(text),
            [_, _, ""] => json!([image, said]),
            _ => json!([said, image]),
        };
        let end = if given == [sized, "", ""] { "" } else { "\n" };
        let shown = format!("{name}[output withheld; bytes={bytes}]{end}</file>\n{TYPED}").leak();
        let shown = [shown, TYPED];
        let turn = given_turn(pi_turn(), content, shown, lines, vec![PICTURE]);
        turns.push((turn, marked));
    }
    let file = |mime: &str, url: &str| json!({ "type": "file", "mime": mime, "filename": "given", "url": url });
    let [mut line, read] = read_parts("/w/a", &format!("1: {WHISTLE}\n2: {KETTLE}\n"));
    // Another plugin can take the line out of what the model is sent.
    let [mut pictures, _] = read_parts("/w/p.png", "");
    (line["ignored"], pictures["ignored"]) = (json!(true), json!(true));
    let (kept, sent) = (
        file("image/png", "file:///w/a"),
        file("image/png", &format!("data:image/png;base64,{PICTURE}")),
    );
    let parts = json!([typed, pictures, sent, line, read, kept]);
    let shown = ["[output withheld; bytes=88]", TYPED];
    let turn = given_turn(opencode_turn(), parts, shown, both, vec![PICTURE]);
    turns.push((turn, 3));
    // A whole reminder in an older text is left out of what the model is sent, in a cut that is stored. The app sends a text
    // file ahead of what OpenCode says of it.
    let read = format!("{WHISTLE}\n<system-reminder>\n{COMET}\n</system-reminder>\n");
    let [line, read] = read_parts("notes.md", &read);
    let sent = file("text/plain", &format!("data:text/plain;base64,{SENT}"));
    let parts = json!([sent, line, read, typed]);
    let (shown, beside) = (["[output withheld; bytes=115]", TYPED], vec![COMET, SENT]);
    let turn = given_turn(opencode_turn(), parts, shown, &both[..1], beside);
    turns.push((turn, 3));
    // An editor attaches a file as a text of the message's own, which the plugin has a record of.
    let attached = json!({ "type": "text", "text": format!("[/w/a:4]\n{WHISTLE}\n{KETTLE}"), "metadata": { "eidnara-attachment": true } });
    let shown = ["[/w/a:4]\n[output withheld; bytes=81]", TYPED];
    let parts = json!([typed, attached]);
    turns.push((given_turn(opencode_turn(), parts, shown, both, vec![]), 2));
    for (case, (turn, marked)) in turns.iter().enumerate() {
        let native = |kept: &Kept| {
            let served: Value = serde_json::from_str(&kept.served).unwrap();
            served["native_messages"].clone()
        };
        let plain = keep(turn, TransientTools::default()).await;
        // The model is sent each planted text that the turn's own rows hold.
        let (sent, rows) = (native(&plain).to_string(), json!(turn.rows).to_string());
        for text in [json!(TYPED).to_string().trim_matches('"')]
            .iter()
            .chain(&turn.results)
            .chain(&turn.beside)
        {
            assert_eq!(
                sent.contains(text),
                rows.contains(text),
                "{case}: {text}: {sent}"
            );
        }
        let kept = keep(turn, listed(&["read"])).await;
        assert_eq!(kept.found, BTreeSet::new(), "{case}");
        assert_eq!(native(&kept), native(&plain), "{case}");
        for shown in turn.shown {
            let place = format!("data/eidnara/context/store.db:tags.source_bytes: {shown}");
            assert!(kept.sized[0].contains(&place), "{case}: {:#?}", kept.sized);
            let words = shown.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(
                kept.prompts.contains(&words),
                "{case}: {words}: {}",
                kept.prompts
            );
        }
        let other = keep(turn, listed(&["bash"])).await;
        assert_eq!(native(&other), native(&plain), "{case}");
        // The summarizer is shown the message as with no list, with the file and what was typed.
        assert_eq!(other.prompts, plain.prompts, "{case}");
        let words = TYPED.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(other.prompts.contains(&words), "{case}: {}", other.prompts);
        for text in turn.results.iter().chain(&turn.beside) {
            assert!(!kept.prompts.contains(text), "{case}: {}", kept.prompts);
        }
        for line in &turn.results {
            assert!(other.prompts.contains(line), "{case}: {}", other.prompts);
        }
        assert!(
            other.prompts.contains(turn.beside.last().unwrap()),
            "{case}"
        );
        // The source of the message is what was typed, and of one of OpenCode it never was more but for what an editor attached.
        let source = |found: &BTreeSet<String>, text: &str| {
            let mut objects = found.iter().filter(|found| found.contains("/objects/"));
            objects.any(|found| found.ends_with(&format!(": {text}")))
        };
        // A job of source capture can come to its own deadline, and a later pass makes the source then.
        let has_it = kept.sized.iter().any(|found| source(found, TYPED));
        assert!(has_it, "{case}: {:#?}", kept.sized);
        let line = format!("{:?}", turn.results[0]);
        let is_own = turn.harness == "pi" || *marked == 2;
        assert_eq!(source(&other.found, &line), is_own, "{case}");
        // The scan sees what it has cleared above: a row of the text, and each block with a file in it and the answer's.
        let row = format!("tags.source_bytes: {line}");
        assert!(
            other.found.iter().any(|found| found.ends_with(&row)),
            "{case}"
        );
        assert_eq!(turn.digests().len(), *marked, "{case}");
        for block in 0..*marked {
            let digest = format!("block_identities.identities: the hex digest of block {block}");
            let is_found = other.found.iter().any(|found| found.ends_with(&digest));
            assert!(is_found, "{case}: {block}: {:#?}", other.found);
        }
    }
}

/// A pass stores the fixed word of what it withheld of the person's own message. A walk that reads it there withholds what
/// was typed. What was read goes by the list alone, and the answer stays withheld while the list names any tool.
#[test]
fn a_given_file_goes_by_the_list_and_not_by_its_stored_word() {
    for (turn, of_a_file) in turns_with("ten").iter().zip([vec![0], vec![2, 3]]) {
        let messages = turn.messages();
        let stored = |tools: &TransientTools, known: &_| {
            let answers = TransientAnswers::of(&messages, &[], tools, known, Default::default());
            let projection = wire::MessageProjection::new(&messages).with_answers(&answers);
            (projection.project(tools).unwrap().identity_by_mid, answers)
        };
        // What was withheld for want of a readable list alone is taken up again behind its repair, with the answer.
        let (unread, _) = stored(&TransientTools::every(), &BTreeMap::new());
        let (_, answers) = stored(&listed(&["bash"]), &unread);
        assert!(!answers.include("lu101") && !answers.include("la101"));
        let mut known = BTreeMap::new();
        for (tools, withheld) in [
            (TransientTools::every(), &of_a_file),
            (listed(&["rea*"]), &of_a_file),
            (listed(&["read"]), &of_a_file),
            (listed(&["bash"]), &vec![]),
        ] {
            // A pass with nothing stored, and one behind the pass ahead.
            for known in [&BTreeMap::new(), &known] {
                let last = Default::default();
                let answers = TransientAnswers::of(&messages, &[], &tools, known, last);
                let has_one = !withheld.is_empty() || !known.is_empty();
                let mids = answers.mids().collect::<Vec<_>>();
                assert_eq!(mids, ["la101"][..usize::from(has_one)], "{tools:?}");
                let projection = wire::MessageProjection::new(&messages).with_answers(&answers);
                let projection = projection.project(&tools).unwrap();
                let own = (projection.blocks.iter()).filter(|block| block.mid == "lu101");
                let own = own
                    .filter(|block| block.transient)
                    .map(|block| block.block_index);
                assert_eq!(own.collect::<Vec<_>>(), *withheld, "{tools:?}");
            }
            (known, _) = stored(&tools, &known);
        }
    }
}

/// An answer that comes again under the user's role is known by its stored word, also with a file behind it, whatever the
/// list names. Typed words stay the person's where one of two files has gone from their message or stands ahead of them now.
#[test]
fn a_stored_answer_stays_one_beside_a_given_file() {
    let [line, read] = read_parts("/w/a", "ten");
    let said = json!({ "type": "text", "text": "I go on." });
    let word = |kind: &str, print: &str| memory_store::BlockIdentity {
        kind_tag: kind.to_owned(),
        byte_fingerprint: print.to_owned(),
        unread_list: false,
    };
    let (typed, given) = (word("text", "a digest"), word("text", TRANSIENT_DIGEST));
    let with_thought = vec![word("reasoning", TRANSIENT_DIGEST), given.clone()];
    let one_file = vec![typed.clone(), typed.clone(), given.clone()];
    let two_files = [one_file.clone(), vec![typed, given.clone()]].concat();
    for (stored, parts, at, is_one) in [
        (vec![given], vec![&said, &line, &read], 0, true),
        (with_thought, vec![&said, &line, &read], 0, true),
        (two_files, vec![&said, &line, &read], 0, false),
        (one_file.clone(), vec![&line, &read, &said], 2, false),
        (one_file, vec![&said], 0, false),
    ] {
        let rows = [opencode_row("u1", "user", AT_MS, json!(parts))];
        let messages = codec::decode_opencode(&rows).messages.into_iter();
        let messages = Vec::from_iter(messages.map(Arc::new));
        let known = BTreeMap::from([("u1".to_owned(), stored)]);
        for name in ["read", "bash"] {
            let (tools, last) = (listed(&[name]), Default::default());
            let answers = TransientAnswers::of(&messages, &[], &tools, &known, last);
            assert_eq!(answers.hold("u1", at), is_one, "{name}");
        }
    }
}

/// The same words of a given file in another order leave the same store, also behind the number that the daemon puts into
/// the text, which takes the codec's mark away.
#[test]
fn a_given_file_leaves_the_same_rows_whatever_it_says() {
    let windows = |words: &str| {
        turns_with(words).map(|turn| {
            let mut request = crate::transform::tests::req(SESSION, "cfg0", vec![]);
            request.serializer_profile = turn.profile.wire_id().to_owned();
            request.messages = turn.messages().into_iter().collect();
            request.tool_present = true;
            request
        })
    };
    let other = windows("amber seven maps");
    for (first, other) in windows("seven amber maps").iter().zip(&other) {
        for (name, is_told) in [("read", false), (VAULT, true)] {
            let rows = |window| rows_behind(&[window], &listed(&[name]));
            assert_eq!(
                rows(first) != rows(other),
                is_told,
                "{} {name}",
                first.serializer_profile
            );
        }
    }
}

/// What the summarizer and the store have of a transient shell line, behind a fold. A line without an output says so in
/// Pi's words and has no mark. A command of two lines that holds a secret stands masked in the row, with its line breaks,
/// and on one line in the summarizer's text, each with the output's size in its place. A mark at an empty output, a row
/// that skips the store's scan, a row made from the summarizer's line, and a line that is cleaned of what a host puts into
/// the user's words fail here.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_transient_shell_line_is_masked_in_its_row_and_folded_for_the_summarizer() {
    let output = "granite whistle borrows a slow umbrella";
    // Made at run time, so that no line of this file holds a name and a value together.
    let secret = ["password", "hunter-two\nmake coins"].join("=");
    for (command, output, row, line) in [
        (
            "true",
            "",
            "Ran `true`\n(no output)\n\nCommand exited with code 2",
            "Ran `true` (no output) Command exited with code 2",
        ),
        (
            secret.as_str(),
            output,
            "Ran `password=<REDACTED:password>\nmake coins`\n```\n[output withheld; bytes=39]\n```\n\nCommand exited with code 2",
            " make coins` ``` [output withheld; bytes=39] ``` Command exited with code 2",
        ),
        (
            "echo '<system-reminder>count</system-reminder>'",
            output,
            "Ran `echo '<system-reminder>count</system-reminder>'`\n```\n[output withheld; bytes=39]\n```\n\nCommand exited with code 2",
            "Ran `echo '<system-reminder>count</system-reminder>'` ``` [output withheld; bytes=39] ``` Command",
        ),
    ] {
        let producer = Arc::new(ProducerState::default());
        let (handler, store, _dir, project) = handler_with_store_and_kernel(
            Arc::clone(&producer),
            keeping(TransientTools::default()),
        )
        .await;
        let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", SESSION);
        bound.config = keeping(listed(&["bash"]));
        handler.bind_route(test_route(7), bound);
        let turn = pi_shell_turn(command, output, "I go on.");
        source_capture_tests::pass(&handler, turn.request(0, 1_000)).await;
        source_capture_tests::pass(&handler, turn.request(40, 48_000)).await;
        wait_for_count(&producer.starts, 1).await;
        wait_for_idle(&store).await;
        settled(&handler).await;
        let tags = store.load_tags_for_session(SESSION).unwrap();
        let tag = tags.iter().find(|tag| tag.block_id == "b1#0").unwrap();
        assert_eq!(std::str::from_utf8(&tag.source_bytes).unwrap(), row);
        let prompts = producer.prompts.lock().unwrap().concat();
        assert!(prompts.contains(line), "{prompts}");
        assert_eq!(prompts.contains("[output withheld"), !output.is_empty());
        assert!(output.is_empty() || !prompts.contains(output), "{prompts}");
    }
}

/// No row holds a byte of what the line said, or a digest that goes by the order of its words: a line and an answer of
/// the same words in another order leave the same store, also behind a pass that had the first ones. What a row has of
/// the output is its size in bytes, and the tag's count of tokens is of the whole line, as that of a transient result is.
/// A pass run again
/// writes the same tags and identities. The place of the output is where Pi put it, also
/// where the command holds the same word, and a line that gave none says so. The identities of the line and of the answer
/// hold the fixed word. With another tool listed the row is Pi's text whole.
#[test]
fn a_transient_shell_line_leaves_the_same_rows_whatever_it_said() {
    let window = |turn: Turn| {
        let mut request = crate::transform::tests::req(SESSION, "cfg0", vec![]);
        request.messages = turn.messages().into_iter().collect();
        (request.serializer_profile, request.tool_present) = ("pi".to_owned(), true);
        request
    };
    let [first, other] = ["seven amber maps", "amber seven maps"]
        .map(|words| window(pi_shell_turn("ls", words, words)));
    let bash = listed(&["bash"]);
    let once = rows_behind(&[&first], &bash);
    assert_eq!(rows_behind(&[&other], &bash), once);
    let words = once.iter().filter(|(cell, text)| {
        cell == "block_identities.identities" && text.contains(r#""byte_fingerprint":"transient""#)
    });
    assert_eq!(words.count(), 2);
    let twice = rows_behind(&[&first, &first], &bash);
    assert_eq!(rows_behind(&[&first, &other], &bash), twice);
    let of_blocks = |rows: &[(String, String)]| -> Vec<(String, String)> {
        let is_of_one = |(cell, _): &&(String, String)| {
            cell.starts_with("tags.") || cell.starts_with("block_identities.")
        };
        rows.iter().filter(is_of_one).cloned().collect()
    };
    assert_eq!(of_blocks(&twice), of_blocks(&once));
    let vault = listed(&[VAULT]);
    assert_ne!(
        rows_behind(&[&first], &vault),
        rows_behind(&[&other], &vault)
    );
    assert_eq!(
        rows_behind(&[&first], &vault),
        rows_behind(&[&first], &listed(&[]))
    );

    let texts_behind = |window: &TransformRequest, tools: &TransientTools| {
        let rows = rows_behind(&[window], tools).into_iter();
        let texts = rows.filter(|(cell, _)| cell == "tags.source_bytes");
        texts.skip(2).map(|(_, text)| text).collect::<Vec<_>>()
    };
    for (command, output, whole, withheld) in [
        (
            "echo done",
            "done",
            "Ran `echo done`\n```\ndone\n```\n\nCommand exited with code 2",
            "Ran `echo done`\n```\n[output withheld; bytes=4]\n```\n\nCommand exited with code 2",
        ),
        (
            "cat größe",
            "drei Körbe",
            "Ran `cat größe`\n```\ndrei Körbe\n```\n\nCommand exited with code 2",
            "Ran `cat größe`\n```\n[output withheld; bytes=11]\n```\n\nCommand exited with code 2",
        ),
        (
            "true",
            "",
            "Ran `true`\n(no output)\n\nCommand exited with code 2",
            "Ran `true`\n(no output)\n\nCommand exited with code 2",
        ),
    ] {
        let window = window(pi_shell_turn(command, output, "I go on."));
        for (tools, line, answer) in [(&bash, withheld, ""), (&vault, whole, "I go on.")] {
            let texts = texts_behind(&window, tools);
            assert_eq!(texts, [line, "go on", answer], "{command}: {tools:?}");
        }
    }
    // A line that the person runs with `!!` goes to no model, so nothing of it is kept and nothing answers it.
    let mut unsent = pi_shell_turn("ls", "seven amber maps", "I go on.");
    unsent.rows[2]["message"]["excludeFromContext"] = json!(true);
    let unsent = window(unsent);
    for tools in [&bash, &vault] {
        assert_eq!(texts_behind(&unsent, tools), ["go on", "I go on."]);
    }
}

/// The call and the result `id` of a tool that is on no list, in Pi.
fn unlisted_exchange(id: &str) -> [Value; 2] {
    let call = json!([{ "type": "toolCall", "id": "c-made", "name": "lathe", "arguments": {} }]);
    let made = json!([{ "type": "text", "text": "made" }]);
    [
        pi_row(
            "made",
            json!({ "role": "assistant", "stopReason": "toolUse", "timestamp": AT_MS, "content": call }),
        ),
        pi_row(
            id,
            json!({ "role": "toolResult", "toolCallId": "c-made", "toolName": "lathe", "isError": false,
                "content": made, "timestamp": AT_MS }),
        ),
    ]
}

/// Once `bash` has gone from the list the line is kept again, as a result is, whatever word a pass has stored of it. The
/// answer behind it stays withheld, whatever the list names. The line alone goes by the list: the word of a line and of an
/// answer are one, so each other message under an id that holds it is withheld, whatever its role. A rule that reads the
/// word under an assistant's message alone keeps an answer that comes again under another role.
#[test]
fn a_shell_line_goes_by_the_list_and_not_by_its_stored_word() {
    let messages = pi_shell_turn("ls", "seven amber maps", "I go on.").messages();
    let words = ["b1", "a2"].map(|mid| {
        let word = memory_store::BlockIdentity {
            kind_tag: "text".to_owned(),
            byte_fingerprint: TRANSIENT_DIGEST.to_owned(),
            ..Default::default()
        };
        (mid.to_owned(), vec![word])
    });
    let answers = |tools: &TransientTools| {
        let last = crate::transient::LastWindow::default();
        TransientAnswers::of(&messages, &[], tools, &BTreeMap::from(words.clone()), last)
    };
    assert_eq!(
        answers(&listed(&["bash"])).mids().collect::<Vec<_>>(),
        ["a2", "b1"]
    );
    // The answer comes again under the user's role, in a window that the line has left.
    let mut replayed = pi_shell_turn("ls", "seven amber maps", "I go on.");
    replayed.rows[4]["message"] =
        json!({ "role": "user", "content": "I go on.", "timestamp": AT_MS + 4 });
    replayed.rows.remove(2);
    let (replayed, known) = (replayed.messages(), BTreeMap::from(words.clone()));
    let last = crate::transient::LastWindow::default();
    let replayed = TransientAnswers::of(&replayed, &[], &listed(&[VAULT]), &known, last);
    assert_eq!(replayed.mids().collect::<Vec<_>>(), ["a2"]);
    // What stands under the line's id and is no line is withheld by the word, as an answer is.
    let mut typed = pi_shell_turn("ls", "seven amber maps", "I go on.");
    typed.rows[2]["message"] = json!({ "role": "user", "content": "a rule", "timestamp": AT_MS });
    let (typed, known) = (typed.messages(), BTreeMap::from(words.clone()));
    let last = crate::transient::LastWindow::default();
    let typed = TransientAnswers::of(&typed, &[], &listed(&["bash"]), &known, last);
    assert_eq!(typed.mids().collect::<Vec<_>>(), ["a2", "b1"]);
    assert_eq!(
        answers(&listed(&[VAULT])).mids().collect::<Vec<_>>(),
        ["a2"]
    );
    // Where both were withheld for want of a readable list alone, the answer goes by the repaired list as the line does.
    let unread = words.clone().map(|(mid, mut word)| {
        word[0].unread_list = true;
        (mid, word)
    });
    for (tools, expected) in [(&[VAULT], &[][..]), (&["bash"], &["a2", "b1"])] {
        let (last, known) = (Default::default(), BTreeMap::from(unread.clone()));
        let answers = TransientAnswers::of(&messages, &[], &listed(tools), &known, last);
        assert_eq!(answers.mids().collect::<Vec<_>>(), expected);
    }
    // The line that the repaired list names stays withheld behind another result that is let go of too.
    let mut both = pi_shell_turn("ls", "seven amber maps", "I go on.");
    let ahead = unlisted_exchange("r0");
    both.rows.splice(2..2, ahead);
    let mut known = BTreeMap::from(unread.clone());
    let result = memory_store::BlockIdentity {
        kind_tag: "tool_result".to_owned(),
        ..unread[0].1[0].clone()
    };
    known.insert("r0".to_owned(), vec![result]);
    let answers = TransientAnswers::of(
        &both.messages(),
        &[],
        &listed(&["bash"]),
        &known,
        Default::default(),
    );
    assert_eq!(answers.mids().collect::<Vec<_>>(), ["a2", "b1"]);
    // Ahead of the line stands nothing of the model's here. Where the session begins with it nothing can have left the window,
    // and where it does not, nobody can tell what the answer was to.
    let first = crate::injection::id_digest("b1");
    // A beginning of its digest that no build stores tells nothing.
    for (first, expected) in [
        (Some(&*first), &[][..]),
        (Some(&first[..8]), &[]),
        (Some(&first[..7]), &["a2"]),
        (Some(""), &["a2"]),
        (None, &["a2"]),
    ] {
        let meta = ModuleMeta {
            first_message_digest: first.map(str::to_owned),
            ..Default::default()
        };
        let last = crate::transient::LastWindow::of(&meta);
        let known = BTreeMap::from(unread.clone());
        let answers = TransientAnswers::of(&messages[2..], &[], &listed(&[VAULT]), &known, last);
        assert_eq!(answers.mids().collect::<Vec<_>>(), expected);
    }
}

/// Under a list that cannot be read each word has the mark that no readable entry and nothing else withholds its block, and
/// it is written over no digest that still is the block's unless a readable entry or another rule withholds the block too. Each case names what the mark is not to go by: the name of the
/// result's tool alone, also where a script of Pi's called the tool that is named, or the place of a block in a message to which one came since.
#[test]
fn a_word_is_marked_that_stands_for_want_of_a_readable_list_alone() {
    let every = TransientTools::every;
    let mut beside = listed(&[VAULT]);
    beside.add(&every());
    let known = |mid: &str, blocks: Value| -> BTreeMap<String, Vec<memory_store::BlockIdentity>> {
        serde_json::from_value(json!({ mid: blocks })).unwrap()
    };
    let block = |kind: &str, digest: &str| json!({ "kind_tag": kind, "byte_fingerprint": digest });
    let copy = copy_turn("a command that ended");
    let mut own_copy = copy_turn("opencode");
    own_copy.rows[1]["parts"][0]["state"]["input"] = json!({ "filePath": COPY });
    let script = script_turn(json!({ "calls": [{ "name": VAULT }], "complete": true }));
    let plain = pi_turn();
    let [named, own] = [0, 1].map(|at| hex(&plain.digests()[at]));
    let beside_too = beside.clone();
    // The answer's own digest stands between the two.
    let [saved, read] = [0, 2].map(|at| hex(&copy.digests()[at]));
    let kept = |digest: &str| json!([block("tool_result", digest)]);
    let known_too =
        serde_json::from_value(json!({ "r1": kept(&saved), "r2": kept(&read) })).unwrap();
    let mut two = opencode_turn();
    two.rows[1]["parts"].as_array_mut().unwrap().truncate(2);
    let held = [block("text", "a digest"), block("tool_result", "transient")];
    for (case, turn, tools, known, id, digest, is_marked) in [
        (
            "new",
            &plain,
            every(),
            BTreeMap::new(),
            ("r2", 0),
            "transient",
            true,
        ),
        (
            "the readable part names it",
            &plain,
            beside.clone(),
            BTreeMap::new(),
            ("r1", 0),
            "transient",
            false,
        ),
        (
            "the readable part names a tool that its script called",
            &script,
            beside.clone(),
            BTreeMap::new(),
            ("r1", 0),
            "transient",
            false,
        ),
        (
            "its script called a tool, and no part is readable",
            &script,
            every(),
            BTreeMap::new(),
            ("r1", 0),
            "transient",
            true,
        ),
        (
            "the readable part names another",
            &plain,
            beside,
            BTreeMap::new(),
            ("r2", 0),
            "transient",
            true,
        ),
        (
            "withheld ahead of that",
            &plain,
            every(),
            known("r2", json!([held[1]])),
            ("r2", 0),
            "transient",
            false,
        ),
        (
            "kept ahead of that",
            &plain,
            every(),
            known("r2", json!([block("tool_result", &own)])),
            ("r2", 0),
            &own,
            true,
        ),
        (
            "kept, and changed since",
            &plain,
            every(),
            known("r2", json!([block("tool_result", "other")])),
            ("r2", 0),
            "transient",
            true,
        ),
        (
            "kept ahead of that, and the readable part names it",
            &plain,
            beside_too,
            known("r1", json!([block("tool_result", &named)])),
            ("r1", 0),
            "transient",
            false,
        ),
        (
            "a part was put in ahead of a withheld one",
            &two,
            every(),
            known("a1", json!(held)),
            ("a1", 2),
            "transient",
            false,
        ),
        (
            "it was read from the copy of a new one",
            &copy,
            every(),
            BTreeMap::new(),
            ("r2", 0),
            "transient",
            false,
        ),
        (
            "it was read from the copy of one that was kept",
            &copy,
            every(),
            known_too,
            ("r2", 0),
            &*read,
            true,
        ),
        (
            "its own call names the file to which it was saved",
            &own_copy,
            every(),
            BTreeMap::new(),
            ("a1", 1),
            "transient",
            true,
        ),
        (
            "it was read from the copy of one that was changed since",
            &copy,
            every(),
            known("r1", json!([block("tool_result", "other")])),
            ("r2", 0),
            "transient",
            false,
        ),
        (
            "it was read from the copy of a withheld one",
            &copy,
            every(),
            known("r1", json!([held[1]])),
            ("r2", 0),
            "transient",
            false,
        ),
    ] {
        let rows: Vec<_> = turn.rows.iter().cloned().map(Arc::new).collect();
        let messages = turn.messages();
        let answers = TransientAnswers::of(&messages, &rows, &tools, &known, Default::default());
        let projection = wire::MessageProjection::new(&messages).with_answers(&answers);
        let stored = projection.project(&tools).unwrap().identity_by_mid;
        let block = &stored[id.0][id.1];
        assert_eq!(
            (&*block.byte_fingerprint, block.unread_list),
            (digest, is_marked),
            "{case}"
        );
    }
}

/// A result whose own call names the file to which the harness saved it was read from no earlier one. So it comes back behind
/// the repair of an unreadable list, with its answer: each is a source then, and has its digest where Eidnara folds.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_result_whose_call_names_its_own_file_comes_back_behind_the_repair() {
    let mut turn = copy_turn("opencode");
    turn.rows[1]["parts"][0]["state"]["input"] = json!({ "filePath": COPY });
    turn.rows.truncate(4);
    for is_native in [false, true] {
        let (handler, store, dir, project) = handler_for(&turn, &[], is_native).await;
        let is_source = |text: &str| {
            let half = hex(&sha2::Sha256::digest(text.as_bytes())[1..16]);
            let found = found_below(dir.path(), &[("it".to_owned(), half.into_bytes())]);
            let mut found = found.iter();
            found.any(|found| found.ends_with("evidence_meta.artifact_digest: it"))
        };
        let mut held = Vec::new();
        for tools in [TransientTools::every(), listed(&[])] {
            let mut bound = binding_with_harness(project.to_str().unwrap(), turn.harness, SESSION);
            bound.config = keeping(tools);
            if is_native {
                bound.config.model_chain.clear();
            }
            handler.bind_route(test_route(7), bound);
            pass_over(&handler, &turn, &turn.rows).await;
            let rows = store.all_block_identities_for_test(SESSION).into_iter();
            let is_word =
                |block: &memory_store::BlockIdentity| block.byte_fingerprint == TRANSIENT_DIGEST;
            let words = rows.filter(|(_, row)| row.iter().any(is_word));
            let sources = [turn.results[0], "It is long."].map(is_source);
            held.push((words.map(|(mid, _)| mid).collect::<Vec<_>>(), sources));
        }
        let expected = [(vec!["a1", "a2"], [false; 2]), (vec![], [true; 2])];
        assert_eq!(
            held,
            expected.map(|(mids, are)| (mids.into_iter().map(str::to_owned).collect(), are)),
            "{is_native}"
        );
        let rows = store.all_block_identities_for_test(SESSION);
        let of_both = ["a1", "a2"]
            .into_iter()
            .filter_map(|mid| rows.get(mid)?.last());
        let stored: Vec<_> = of_both
            .map(|block| block.byte_fingerprint.clone())
            .collect();
        let digests = turn.digests().into_iter().map(|digest| hex(&digest));
        let digests: Vec<_> = digests.filter(|_| !is_native).collect();
        assert_eq!(stored, digests, "{is_native}");
    }
}

/// The answer behind the line, in each form that Pi can give it, is withheld whole and ends the wait, and it is known again
/// by the row that a pass has stored of it once the line has left the window.
#[test]
fn each_form_of_an_answer_behind_a_transient_shell_line_is_withheld() {
    let text = json!({ "type": "text", "text": "I go on." });
    let marked = json!([text, { "type": "step-start" }, text]);
    for (content, blocks) in [
        (json!("I go on."), 0),
        (json!([]), 0),
        (json!([text]), 1),
        (marked, 3),
    ] {
        let mut turn = pi_shell_turn("ls", "seven amber maps", "");
        turn.rows[4]["message"]["content"] = content.clone();
        let mut known = BTreeMap::new();
        // With the line, and without it.
        for from in [2, 3] {
            let rows: Vec<_> = turn.rows[from..].iter().cloned().map(Arc::new).collect();
            let messages = codec::pi::derive_pi_window(&rows).unwrap();
            let messages: Vec<_> = messages.into_iter().map(Arc::new).collect();
            let bash = listed(&["bash"]);
            let last = crate::transient::LastWindow::default();
            let answers = TransientAnswers::of(&messages, &rows, &bash, &known, last);
            assert!(answers.include("a2"), "{content}");
            assert!(
                (0..blocks).all(|index| answers.hold("a2", index)),
                "{content}"
            );
            assert_eq!(answers.waits_behind, None, "{content}");
            let projection = wire::MessageProjection::new(&messages).with_answers(&answers);
            known = projection.project(&bash).unwrap().identity_by_mid;
        }
    }
}

/// While the newest committed window ends on such a line, or on what the person said behind it, a note and a memory are
/// refused, as behind a result. The model's answer lets them through. A mark that the list knows and the walk does not
/// refuses none.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_note_and_a_memory_are_refused_behind_a_transient_shell_line() {
    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(Arc::default(), keeping(listed(&["bash"]))).await;
    let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", SESSION);
    bound.config = keeping(listed(&["bash"]));
    handler.bind_route(test_route(7), bound);
    let mut turn = pi_shell_turn("make coins", "nine", "I go on.");
    let mut silent = turn.rows[4].clone();
    silent["message"]["content"] = json!([]);
    // Behind the answer another line, and an answer that says nothing.
    (turn.rows).extend([turn.rows[2].clone(), silent]);
    (turn.rows[5]["id"], turn.rows[6]["id"]) = (json!("b2"), json!("a3"));
    for (shown, is_refused) in [
        (2, false),
        (3, true),
        (4, true),
        (5, false),
        (6, true),
        (7, false),
    ] {
        let mut request = turn.request(0, 1_000);
        request["native_messages"] = json!(turn.rows[..shown]);
        source_capture_tests::pass(&handler, request).await;
        let refuses = writes_are_refused(&handler, &project, &shown.to_string()).await;
        assert_eq!(refuses, is_refused, "{shown}");
    }
}

/// The same holds of the answer to a file that the person gave. Behind it, in the next turn, both are taken.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_note_and_a_memory_are_refused_in_the_answer_to_a_given_file() {
    for turn in turns_with("ten") {
        let (handler, _store, _dir, project) =
            handler_with_store_and_kernel(Arc::default(), keeping(listed(&["read"]))).await;
        let mut bound = binding_with_harness(project.to_str().unwrap(), turn.harness, SESSION);
        bound.config = keeping(listed(&["read"]));
        handler.bind_route(test_route(7), bound);
        for (shown, is_refused) in [(1, false), (3, true), (4, false), (5, false)] {
            let mut request = turn.request(0, 1_000);
            request["native_messages"] = json!(turn.rows[..shown]);
            source_capture_tests::pass(&handler, request).await;
            let refuses = writes_are_refused(&handler, &project, &shown.to_string()).await;
            assert_eq!(refuses, is_refused, "{} {shown}", turn.harness);
        }
    }
}

/// Whether a memory and a note that the assistant writes on route 7, the memory under `key`, are refused for a transient
/// result that waits for its answer. Both are, each in its own words, or both are taken.
async fn writes_are_refused(handler: &Handler, project: &Path, key: &str) -> bool {
    let operation = json!({ "op": "insert_decision", "spec": { "decision_id": format!("dec-{key}"),
        "object_id": format!("mem-{key}"), "domain_id": "memory", "decision_kind": "CONSTRAINTS",
        "payload": { "summary": format!("keep {key} coins"), "rationale": "" }, "source_id": "eidnara_memory", "source_revision": 1 } });
    let commit = json!({ "method": "kernel.commit", "session_id": SESSION, "project_root": project,
        "intent": { "producer": "plugin", "operation_key": key, "actor": "assistant", "cause": "made",
            "request_digest": sha256_hex(operation.to_string().as_bytes()) },
        "tokens": [], "operations": [operation], "source_kind": "assistant" });
    let memory = tool_body(handler.dispatch_value(test_route(7), commit).await);
    let refusal =
        json!({ "kind": "invalid", "reason": "unsupported_retention", "path": "memory_write" });
    let is_refused = memory["state"] == refusal;
    let is_taken = memory["state"]["kind"] == "available";
    assert_eq!(is_taken, !is_refused, "{key}: {memory}");
    let note = json!({ "name": "eidnara_note", "arguments": { "action": "write", "content": "count again" } });
    let note = tool_body(handler.dispatch_value(test_route(7), note).await);
    assert_eq!(note["isError"], is_refused, "{key}: {note}");
    let says_why = note
        .to_string()
        .contains("unsupported_retention (note_write)");
    assert_eq!(says_why, is_refused, "{key}: {note}");
    is_refused
}

/// A row of OpenCode or Pi has ended its step by what its own harness says of it, whatever it holds of the other's. A row
/// with parts is OpenCode's: the completed answer behind a listed result is the answer also where it holds a message
/// whose stop reason is Pi's word for a step that the person broke off. A row with a message and no parts is Pi's: its
/// answer is one also where it holds an `info` as OpenCode writes of a step whose process ended. The wait ends with the
/// answer, so a note and a memory are taken once it has come, and the model's next step is kept. A read of Pi's stop
/// reason, or of OpenCode's `info`, in each row leaves the wait open, refuses both and withholds the next step too.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_answer_ends_the_wait_whatever_its_row_holds_of_the_other_harness() {
    let vault = listed(&[VAULT]);
    let of_pi = json!({ "stopReason": "aborted" });
    let of_opencode = json!({ "role": "assistant", "time": { "created": AT_MS } });
    let cases: [(fn() -> Turn, _, _); 2] = [
        (opencode_turn, "message", of_pi),
        (pi_turn, "info", of_opencode),
    ];
    for (turn, member, beside) in cases {
        let (handler, _store, _dir, project) =
            handler_with_store_and_kernel(Arc::default(), keeping(vault.clone())).await;
        let mut bound = binding_with_harness(project.to_str().unwrap(), turn().harness, SESSION);
        bound.config = keeping(vault.clone());
        handler.bind_route(test_route(7), bound);
        // The window ends on the result, on its answer `la1`, and on the model's next step `la2`: which of the two hold
        // something withheld, and whether a write is refused.
        let mut seen = Vec::new();
        for behind in [0, 1, 3] {
            let mut turn = turn();
            let ([_, mut answer], [asks, next]) = ((turn.later)(1), (turn.later)(2));
            answer[member] = beside.clone();
            let shown = turn.rows.len() + behind;
            turn.rows.extend([answer, asks, next]);
            turn.rows.truncate(shown);
            let rows: Vec<_> = turn.rows.iter().cloned().map(Arc::new).collect();
            let last = crate::transient::LastWindow::default();
            let answers =
                TransientAnswers::of(&turn.messages(), &rows, &vault, &BTreeMap::new(), last);
            let withheld = answers.mids().filter(|mid| mid.starts_with("la"));
            let withheld: Vec<_> = withheld.map(str::to_owned).collect();
            source_capture_tests::pass(&handler, turn.request(0, 1_000)).await;
            let refuses = writes_are_refused(&handler, &project, &behind.to_string()).await;
            seen.push((behind, withheld, refuses));
        }
        let answer = vec!["la1".to_owned()];
        let expected = [
            (0, vec![], true),
            (1, answer.clone(), false),
            (3, answer, false),
        ];
        assert_eq!(seen, expected, "{member}");
    }
}

/// A shell line under a published fold gets another command and another output under its id. Where the list takes `bash` no
/// pass sees that, since the line's stored identity is the fixed word, and the fold stands. With another tool listed the
/// first pass that sees it removes the fold, which also shows that the change is one.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_change_of_a_transient_shell_line_under_a_fold_is_not_seen() {
    let line = |command: &str, output: &'static str| {
        let mut turn = pi_shell_turn(command, output, "");
        turn.rows.swap_remove(2)
    };
    let asked = |id: &str| {
        let message = json!({ "role": "user", "content": id, "timestamp": AT_MS });
        pi_row(id, message)
    };
    for (tools, folds) in [(&["bash"], 1), (&[VAULT], 0)] {
        let turn = pi_turn();
        let (handler, store, _dir, _project) = handler_for(&turn, tools, false).await;
        let shown = [asked("m1"), line("ls", "seven amber maps"), asked("m3")];
        pass_over(&handler, &turn, &shown).await;
        // As if this daemon had published the fold, whose messages the pass has recorded.
        let fold = stored_comp(1, 1, 2, "b1", "one");
        store.replace_history_segments(SESSION, &[fold]).unwrap();
        let mut loaded = store.load(SESSION).unwrap();
        loaded.meta.history_identity_runs = vec![(1, 1)];
        store
            .commit(SESSION, loaded.row_version, &loaded.core, &loaded.meta)
            .unwrap();
        let changed = [asked("m1"), line("pwd", "nine quiet ferries"), asked("m3")];
        pass_over(&handler, &turn, &changed).await;
        let stand = store.load_history_segments(SESSION).unwrap().len();
        assert_eq!(stand, folds, "{tools:?}");
    }
}

/// A line that comes in under the numbers of a stored fold is one that no run has read. A pass of a switched session leaves
/// it unknown, and the next one removes the fold and serves the line, whether the list takes `bash` or not. A line that
/// is kept known, as an answer is, stands under the fold's numbers unseen, and neither the model nor the summarizer gets
/// it. So is a message of OpenCode that holds a text of its own and a read of the saved copy.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_transient_shell_line_under_the_numbers_of_a_fold_is_served() {
    let said = |id: &str| {
        pi_row(
            id,
            json!({ "role": "user", "content": id, "timestamp": AT_MS }),
        )
    };
    let line = pi_shell_turn("ls", "seven amber maps", "")
        .rows
        .swap_remove(2);
    let in_pi = (pi_turn(), ["m1", "m2", "m3", "m4", "m5"].map(said), line);
    let mut copied = copy_turn("opencode").rows;
    let text = |text: &str| json!([{ "type": "text", "text": text }]);
    let mut whole =
        ["m1", "m2", "m3", "m4", "m5"].map(|id| opencode_row(id, "user", AT_MS, text(id)));
    // The shortened result, and behind it in the same message the step that answers it.
    let step = json!({ "type": "step-start" });
    whole[1] = opencode_row(
        "m2",
        "assistant",
        AT_MS,
        json!([
            step,
            copied[1]["parts"][0].take(),
            step,
            text("It is long.")[0]
        ]),
    );
    let mut read = opencode_row("b1", "assistant", AT_MS, text("I read it."));
    let parts = read["parts"].as_array_mut().unwrap();
    parts.push(copied[4]["parts"][0].take());
    parts[1]["state"]["output"] = json!("seven amber maps");
    let in_opencode = (opencode_turn(), whole, read);
    for ((turn, whole, line), tools) in [
        (&in_pi, listed(&[VAULT])),
        (&in_pi, listed(&["bash"])),
        (&in_opencode, listed(&[VAULT])),
    ] {
        let request = |rows: &[Value], boundary: Value| {
            let mut request = turn.request(0, 1_000);
            (request["native_messages"], request["boundary"]) = (json!(rows), boundary);
            request
        };
        let (handler, store, _dir, project) =
            handler_with_store_and_kernel(Arc::default(), keeping(TransientTools::default())).await;
        let mut bound = binding_with_harness(project.to_str().unwrap(), turn.harness, SESSION);
        bound.config = keeping(tools.clone());
        handler.bind_route(test_route(7), bound);
        let folds = [
            stored_comp(1, 1, 2, "m2", "one"),
            stored_comp(2, 3, 4, "m4", "two"),
        ];
        store.replace_history_segments(SESSION, &folds).unwrap();
        source_capture_tests::pass(&handler, request(whole, Value::Null)).await;
        // As if this daemon had published the two folds, whose messages the pass has recorded.
        let mut loaded = store.load(SESSION).unwrap();
        loaded.meta.history_identity_runs = vec![(1, 2)];
        store
            .commit(SESSION, loaded.row_version, &loaded.core, &loaded.meta)
            .unwrap();
        let moved = [&whole[1..2], std::slice::from_ref(line), &whole[3..]].concat();
        let mut switched = request(&moved, json!({ "mid": "m2", "sequence": 1 }));
        for (member, value) in [
            ("lineage_switched", json!(true)),
            ("descent_edge_id", json!(1)),
            ("prior_conversation_key", json!("prior")),
            ("prior_epoch", json!(1)),
            ("new_epoch", json!(2)),
            ("constituents", json!([["prior", SESSION, 2]])),
        ] {
            switched[member] = value;
        }
        let waits = source_capture_tests::pass(&handler, switched).await;
        assert_eq!(store.load_history_segments(SESSION).unwrap().len(), 2);
        let known = store.all_block_identities_for_test(SESSION);
        assert!(!known.contains_key("b1"), "{tools:?}: {known:?}");
        let served =
            source_capture_tests::pass(&handler, request(&moved, waits["boundary"].clone())).await;
        assert!(
            served.to_string().contains("seven amber maps"),
            "{tools:?}: {served}"
        );
        assert_eq!(
            store.load_history_segments(SESSION).unwrap().len(),
            1,
            "{tools:?}"
        );
    }
}

/// Of the native rows that source capture is handed, the answers are cut and counted and a shell line is not. A to-do result
/// goes whole, also one that a caller sends without its `content`.
#[test]
fn the_cut_for_source_capture_counts_no_shell_line() {
    let bash = listed(&["bash"]);
    let mut turn = pi_shell_turn("ls", "seven amber maps", "I go on.");
    let call = json!({ "type": "toolCall", "id": "t1", "name": "todowrite", "arguments": { "todos": [] } });
    turn.rows[4]["message"]["content"] = json!([call]);
    turn.rows.push(pi_row(
        "r2",
        json!({ "role": "toolResult", "toolCallId": "t1", "toolName": "todowrite", "isError": false,
            "details": { "todos": ["amber"] }, "timestamp": AT_MS + 5 }),
    ));
    let rows: Vec<_> = turn.rows.iter().cloned().map(Arc::new).collect();
    let last = crate::transient::LastWindow::default();
    let answers = TransientAnswers::of(&turn.messages(), &rows, &bash, &BTreeMap::new(), last);
    let (cut, left_out) = answers.cut_from(rows.clone(), SerializerProfile::Pi, &bash);
    assert_eq!(left_out, 2);
    assert_eq!(cut[2], rows[2]);
    assert_eq!(cut[4]["message"]["content"], json!([]));
    assert_eq!(cut.len(), 5);
}

/// What source capture is handed loses the output of Pi's own row of a shell line where the list takes `bash`, and of no
/// other thing that says Pi's word for such a row: a part of OpenCode keeps what a tool off the list said, alone and
/// beside a part of `bash`.
#[test]
fn the_cut_of_a_shell_lines_output_is_for_pis_own_row() {
    let bash = listed(&["bash"]);
    let line = pi_shell_turn("ls", "seven amber maps", "I go on.")
        .rows
        .remove(2);
    let cut = bash.without_results(&line).unwrap();
    assert_eq!(cut["message"]["command"], "ls");
    assert_eq!(cut["message"].get("output"), None);
    assert_eq!([&cut["id"], &cut["type"]], ["b1", "message"]);
    assert_eq!(listed(&[VAULT]).without_results(&line), None);
    let part = |tool: &str| {
        let state = json!({ "status": "completed", "input": {}, "output": "seven amber maps" });
        json!({ "type": "tool", "tool": tool, "callID": tool, "role": "bashExecution", "state": state })
    };
    let alone = opencode_row("a2", "assistant", AT_MS, json!([part("read")]));
    assert_eq!(bash.without_results(&alone), None);
    let beside = opencode_row(
        "a3",
        "assistant",
        AT_MS,
        json!([part("bash"), part("read")]),
    );
    let cut = bash.without_results(&beside).unwrap();
    assert_eq!(cut["parts"][0]["state"].get("output"), None);
    assert_eq!(cut["parts"][1], beside["parts"][1]);
    // A row without an id is named by a hash of what it holds: the role takes nothing out of that either.
    let unnamed = |output: &str| {
        let mut row = alone.clone();
        row["info"].as_object_mut().unwrap().remove("id");
        row["parts"][0]["state"]["output"] = json!(output);
        row
    };
    let name = |output: &str, tools: &TransientTools| {
        codec::opencode::message_key(&unnamed(output), tools).into_owned()
    };
    assert_eq!(name("amber", &bash), name("amber", &listed(&[])));
    assert_ne!(name("amber", &bash), name("other", &bash));
}

/// A row of OpenCode without an id is named by a hash, which holds nothing of a file that the person gave where the list
/// takes `read`: not of its text and not of its address. It goes by what was typed and by the size still, and where a listed
/// result stands beside the file, neither is in it.
#[test]
fn a_row_without_an_id_is_named_without_the_file_that_it_holds() {
    let name = |words: &str, url: &str, output: &str, typed: &str, tools: &TransientTools| {
        let text = json!({ "type": "text", "text": typed });
        let tool = json!({ "type": "tool", "tool": "read", "state": { "output": output } });
        let file = json!({ "type": "file", "mime": "text/plain", "url": format!("data:{url}") });
        let [line, read] = read_parts("/w/a", words);
        let row = json!({ "info": { "role": "user" }, "parts": [text, line, read, file, tool] });
        codec::opencode::message_key(&row, tools).into_owned()
    };
    for (names, is_told) in [(&["read"][..], false), (&["bash"], true), (&[], true)] {
        let tools = listed(names);
        let first = name("ten", "one", "amber", "count", &tools);
        for other in [
            name("two", "one", "amber", "count", &tools),
            name("ten", "another", "amber", "count", &tools),
            name("ten", "one", "maps", "count", &tools),
        ] {
            assert_eq!(first != other, is_told, "{names:?}");
        }
        for other in [
            name("ten", "one", "amber", "weigh", &tools),
            name("three", "one", "amber", "count", &tools),
        ] {
            assert_ne!(first, other, "{names:?}");
        }
    }
}

/// A row with parts is OpenCode's, whatever it holds beside them. The answer behind a listed result is withheld, cut and
/// counted also where its row holds a member named as Pi names a shell line, with an id beside it as a row of Pi has one
/// or without, and where it holds a message as Pi's answer without a block has one. A pass over each row with Pi's
/// role, an id read as Pi's, and a row taken for a bare answer each keep the answer's text.
#[test]
fn an_answer_of_opencode_is_cut_whatever_its_row_holds_beside_its_parts() {
    let vault = listed(&[VAULT]);
    let line = json!({ "role": "bashExecution" });
    let bare = json!({ "role": "assistant", "content": "I go on." });
    let result = json!({ "role": "toolResult" });
    for (message, has_an_id) in [
        (&line, true),
        (&line, false),
        (&bare, true),
        (&result, true),
    ] {
        let case = format!("{message} {has_an_id}");
        let state = json!({ "status": "completed", "input": {}, "output": "made",
            "time": { "start": AT_MS, "end": AT_MS } });
        let call = json!([{ "type": "tool", "callID": "c0", "tool": VAULT, "state": state }]);
        let said =
            json!([{ "type": "step-start" }, { "type": "text", "text": "seven amber maps" }]);
        let mut answer = opencode_row("a2", "assistant", AT_MS + 9, said);
        answer["message"] = message.clone();
        if has_an_id {
            answer["id"] = json!("a2");
        }
        let rows = [opencode_row("a1", "assistant", AT_MS, call), answer];
        let messages = codec::decode_opencode(&rows).messages;
        let messages: Vec<_> = messages.into_iter().map(Arc::new).collect();
        let rows: Vec<_> = rows.into_iter().map(Arc::new).collect();
        let last = crate::transient::LastWindow::default();
        let answers = TransientAnswers::of(&messages, &rows, &vault, &BTreeMap::new(), last);
        assert!(answers.hold("a2", 1), "{case}");
        let (cut, left_out) = answers.cut_from(rows, SerializerProfile::OpencodeAiSdk, &vault);
        assert_eq!(left_out, 1, "{case}");
        assert_eq!(cut[1]["parts"], json!([]), "{case}");
    }
}

/// A session that Pi folds stores an identity for the line and for the answer behind it, each with the fixed word, and for
/// nothing else, and a pass run again leaves them as they stand. With another tool listed it stores none.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_session_that_pi_folds_stores_the_fixed_word_of_a_transient_shell_line() {
    let bash: &[&str] = &["a2", "b1"];
    for (tools, stored) in [(listed(&["bash"]), bash), (listed(&[VAULT]), &[])] {
        let (handler, store, _dir, project) =
            handler_with_store_and_kernel(Arc::default(), keeping(TransientTools::default())).await;
        let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", SESSION);
        bound.config = keeping(tools);
        bound.config.model_chain.clear();
        handler.bind_route(test_route(7), bound);
        let turn = pi_shell_turn("ls", "seven amber maps", "I go on.");
        for _ in 0..2 {
            source_capture_tests::pass(&handler, turn.request(0, 1_000)).await;
            assert_eq!(store.load(SESSION).unwrap().meta.eidnara_folds, Some(false));
            let identities = store.all_block_identities_for_test(SESSION);
            assert_eq!(identities.keys().collect::<Vec<_>>(), stored);
            for blocks in identities.values() {
                assert_eq!(blocks.len(), 1);
                assert_eq!(blocks[0].byte_fingerprint, TRANSIENT_DIGEST);
            }
        }
    }
}

/// Where the harness saved the whole of a result that it shortened.
const COPY: &str = "/made/saved/tool_1";

/// A turn in which a listed tool's result is shortened and names [`COPY`], the model answers it, and the model reads the
/// file in a later turn and says something of it. `form` is OpenCode's, or one of Pi's: the result of a command that ended
/// by itself, whose `details` name the file, of one that failed, of one that ran out of time, and of a `!` line of the user's.
fn copy_turn(form: &str) -> Turn {
    let (short, read, answer) = (
        "hollow comet paints the winter ladder",
        "amber lantern folds seven quiet maps",
        "velvet orchard counts nine pale ferries",
    );
    let shown = ["bytes=36; output withheld", "[answer withheld; bytes=39]"];
    if form == "opencode" {
        let tool = |call: &str, name: &str, input: Value, output: &str, metadata: Value| {
            json!({ "type": "tool", "callID": call, "tool": name, "state": { "status": "completed", "title": "",
                "input": input, "output": output, "metadata": metadata, "time": { "start": AT_MS + 2, "end": AT_MS + 3 } } })
        };
        let said = |id: &str, role: &str, text: &str| {
            opencode_row(id, role, AT_MS, json!([{ "type": "text", "text": text }]))
        };
        let saved = json!({ "truncated": true, "outputPath": COPY });
        let first = tool("c1", VAULT, json!({}), short, saved);
        let input = json!({ "filePath": COPY, "offset": 9 });
        return Turn {
            rows: vec![
                said("u1", "user", "count the coins"),
                opencode_row("a1", "assistant", AT_MS, json!([first])),
                said("a2", "assistant", "It is long."),
                said("u2", "user", "go on"),
                opencode_row(
                    "a3",
                    "assistant",
                    AT_MS,
                    json!([tool("c2", "read", input, read, json!({}))]),
                ),
                said("a4", "assistant", answer),
            ],
            shown,
            results: vec![short, read],
            beside: vec![answer],
            answers: vec!["a2", "a4"],
            ..opencode_turn()
        };
    }
    let calls = |id: &str, call: &str, name: &str, arguments: Value| {
        let call = json!({ "type": "toolCall", "id": call, "name": name, "arguments": arguments });
        pi_row(
            id,
            json!({ "role": "assistant", "stopReason": "toolUse", "timestamp": AT_MS + 1, "content": [call] }),
        )
    };
    let result = |id: &str, call: &str, name: &str, text: String, details: Value| {
        let is_error = text.contains("Command ");
        pi_row(
            id,
            json!({ "role": "toolResult", "toolCallId": call, "toolName": name, "isError": is_error, "details": details,
                "content": [{ "type": "text", "text": text }], "timestamp": AT_MS + 2 }),
        )
    };
    let said = |id: &str, text: &str| {
        pi_row(
            id,
            json!({ "role": "assistant", "stopReason": "stop", "timestamp": AT_MS + 3, "content": [{ "type": "text", "text": text }] }),
        )
    };
    let notice = format!("{short}\n\n[Showing lines 9-12 of 12. Full output: {COPY}]");
    let first = match form {
        "a command that ended" => result(
            "r1",
            "c1",
            VAULT,
            short.to_owned(),
            json!({ "fullOutputPath": COPY }),
        ),
        "a command that failed" => result(
            "r1",
            "c1",
            VAULT,
            notice + "\n\nCommand exited with code 2",
            json!({ "fullOutputPath": COPY }),
        ),
        "a command that ran out of time" => result(
            "r1",
            "c1",
            VAULT,
            notice + "\n\nCommand timed out after 5 seconds",
            json!({}),
        ),
        "a shell line" => pi_row(
            "r1",
            json!({ "role": "bashExecution", "command": "make coins", "output": short, "exitCode": 0,
                "cancelled": false, "truncated": true, "fullOutputPath": COPY, "timestamp": AT_MS + 2 }),
        ),
        _ => panic!("{form}"),
    };
    let ask = |id: &str, text: &str| {
        pi_row(
            id,
            json!({ "role": "user", "content": text, "timestamp": AT_MS }),
        )
    };
    let made = match form {
        "a shell line" => said("a1", "Run it yourself."),
        _ => calls("a1", "c1", VAULT, json!({})),
    };
    let rows = vec![
        ask("u1", "count the coins"),
        made,
        first,
        said("a2", "It is long."),
        ask("u2", "go on"),
        calls("a3", "c2", "read", json!({ "path": COPY, "offset": 9 })),
        result("r2", "c2", "read", read.to_owned(), json!({})),
        said("a4", answer),
    ];
    // The first row of a result is the one of the read where the user ran the command.
    let results = match form {
        "a shell line" => vec![read, short],
        _ => vec![short, read],
    };
    Turn {
        rows,
        shown,
        results,
        beside: vec![answer],
        answers: vec!["a2", "a4"],
        ..pi_turn()
    }
}

/// What the agent reads from the file to which its harness saved a listed tool's shortened result, and the model's answer
/// to that, are found nowhere below the data home behind a pass, a fold and one more pass, and the summarizer is shown
/// their sizes alone. The model gets each result as it gets it with no list. A daemon that goes by the tool's name keeps the
/// read, one that marks the row alone leaves it to source capture or to the summarizer, and one that knows the file by one
/// harness's member misses the other four forms. With another tool listed each stands where it stood before.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_read_of_the_saved_copy_of_a_listed_result_is_stored_in_no_row() {
    let native = |kept: &Kept| {
        let served: Value = serde_json::from_str(&kept.served).unwrap();
        served["native_messages"].clone()
    };
    for form in [
        "opencode",
        "a command that ended",
        "a command that failed",
        "a command that ran out of time",
        "a shell line",
    ] {
        let turn = copy_turn(form);
        let kept = keep(&turn, listed(&[VAULT, "bash"])).await;
        assert_eq!(kept.found, BTreeSet::new(), "{form}");
        for shown in turn.shown {
            assert!(kept.prompts.contains(shown), "{form}: {}", kept.prompts);
        }
        for text in turn.results.iter().chain(&turn.beside) {
            assert!(!kept.prompts.contains(text), "{form}: {}", kept.prompts);
        }
        let plain = keep(&turn, listed(&["other"])).await;
        assert_eq!(native(&kept), native(&plain), "{form}");
        for text in &turn.results {
            assert!(kept.served.contains(text), "{form}: {}", kept.served);
        }
        let read = "amber lantern folds seven quiet maps";
        assert!(plain.prompts.contains(read), "{form}: {}", plain.prompts);
        for place in ["store.db:tags.source_bytes: ", "store.db-wal: "] {
            for text in [read, turn.beside[0]] {
                let place = format!("{place}{text:?}");
                let is_found = plain.found.iter().any(|found| found.ends_with(&place));
                assert!(is_found, "{form}: {place}: {:#?}", plain.found);
            }
        }
        let unit = format!("evidence_meta.artifact_digest: the hex digest of {read:?}");
        let is_a_source = plain.found.iter().any(|found| found.ends_with(&unit));
        assert!(is_a_source, "{form}: {:#?}", plain.found);
        // The two answers' own blocks and the two results', so that the search for their digests is known to find one.
        let identities = "store.db:block_identities.identities: the hex digest of block";
        let of_blocks = |found: &&String| found.contains(identities);
        let count = plain.found.iter().filter(of_blocks).count();
        assert_eq!(count, 4, "{form}: {:#?}", plain.found);
    }
}

/// The turn of [`copy_turn`] in which `tool` is the one that names the file, with `arguments`, and in Pi fails where `is_error`.
fn copy_turn_by(form: &str, tool: &str, arguments: Value, is_error: bool) -> Turn {
    let mut turn = copy_turn(form);
    if form == "opencode" {
        let part = &mut turn.rows[4]["parts"][0];
        part["tool"] = json!(tool);
        part["state"]["input"] = arguments;
        return turn;
    }
    let call = &mut turn.rows[5]["message"]["content"][0];
    call["name"] = json!(tool);
    call["arguments"] = arguments;
    let result = &mut turn.rows[6]["message"];
    result["toolName"] = json!(tool);
    result["isError"] = json!(is_error);
    turn
}

/// A handler with a route of the turn's harness whose list is `tools`. Where `is_native` the harness folds its session.
async fn handler_for(
    turn: &Turn,
    tools: &[&str],
    is_native: bool,
) -> (Handler, Arc<MemoryStore>, tempfile::TempDir, PathBuf) {
    let (handler, store, dir, project) =
        handler_with_store_and_kernel(Arc::default(), keeping(listed(&[]))).await;
    bind_list(&handler, turn, &project, tools, is_native);
    (handler, store, dir, project)
}

fn bind_list(handler: &Handler, turn: &Turn, project: &Path, tools: &[&str], is_native: bool) {
    bind_session(handler, turn, (project, SESSION), listed(tools), is_native);
}

fn bind_session(
    handler: &Handler,
    turn: &Turn,
    (project, session): (&Path, &str),
    tools: TransientTools,
    is_native: bool,
) {
    let mut bound = binding_with_harness(project.to_str().unwrap(), turn.harness, session);
    bound.config = keeping(tools);
    if is_native {
        bound.config.model_chain.clear();
    }
    handler.bind_route(test_route(7), bound);
}

/// Leaves the store as an earlier build left it: with the word of each withheld result, and nothing of its call.
pub(super) fn forget_calls(store: &MemoryStore) {
    for forget in [
        "DELETE FROM block_identities WHERE instr(session_id, char(0))",
        "UPDATE cache_state SET row_version=row_version+1, meta=json_remove(meta, '$.keeps_calls')",
    ] {
        let forgotten = store.with_fenced_conn_for_test(|conn| conn.execute(forget, []));
        assert!(forgotten.unwrap() > 0);
    }
}

/// The store below `dir`, closed with its handler and opened once more, and a second handler over it.
pub(super) async fn opened_again(
    handler: Handler,
    store: Arc<MemoryStore>,
    producer: &Arc<ProducerState>,
    dir: &Path,
) -> (Handler, Arc<MemoryStore>) {
    drop((handler, store));
    let data = dir.join("data");
    let store = Arc::new(reopen_store_after_restart(data.to_str().unwrap()).await);
    let handler = second_over(&store, producer, dir).await;
    (handler, store)
}

/// A second handler over `store`, with a Kernel of its own below `dir`.
async fn second_over(
    store: &Arc<MemoryStore>,
    producer: &Arc<ProducerState>,
    dir: &Path,
) -> Handler {
    let second = Handler::with_producer_factory_config_resolver(
        Arc::new(TestProducerFactory {
            state: Arc::clone(producer),
        }),
        keeping(TransientTools::default()),
        Arc::new(MissingSessionResolver),
    );
    second.install_store_for_test(Arc::clone(store));
    second.kernel.set_expected(true);
    let root = dir.join("second");
    (second.kernel)
        .open(root, StoreOpenPolicy::default(), second.cancel.clone())
        .await;
    second
}

async fn pass_over(handler: &Handler, turn: &Turn, rows: &[Value]) {
    let mut request = turn.request(0, 1_000);
    request[turn.member] = json!(rows);
    source_capture_tests::pass(handler, request).await;
    settled(handler).await;
}

/// The result is withheld whatever tool names the file, wherever in its arguments: in a command, in a subagent's prompt or
/// in a list. A rule for `read`, or for a path that is an argument of its own, misses these. So it is where the model reads
/// the file at once, in its first answer to the shortened result, whose own text and call are withheld with it. A rule that
/// asks one question of a message that is an answer and holds such a read keeps one of the two. A message of OpenCode can
/// hold several steps, and there the read can stand in a later step of the message that holds the shortened result. A walk
/// that knows a file only from the message behind the one that named it keeps that read.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn each_tool_that_names_the_saved_copy_is_withheld() {
    for (form, between) in [("opencode", 2..4), ("a command that ended", 3..5)] {
        let mut at_once = copy_turn(form);
        at_once.rows.drain(between);
        let mut turns = Vec::new();
        if form == "opencode" {
            let said = json!({ "type": "text", "text": "tin sparrows mend the evening clock" });
            let parts = at_once.rows[2]["parts"].as_array_mut().unwrap();
            parts.insert(0, said);
            at_once.beside.push("tin sparrows mend the evening clock");
            let mut in_one = copy_turn(form);
            in_one.rows.truncate(5);
            let read = in_one.rows.pop().unwrap()["parts"][0].take();
            in_one.rows.pop();
            let parts = in_one.rows[1]["parts"].as_array_mut().unwrap();
            parts.extend([json!({ "type": "step-start" }), read]);
            // What is left behind the message is the answer to the read.
            (in_one.beside, in_one.answers) = (vec!["It is long."], vec!["a2"]);
            turns.push(("read, in a later step of one message", in_one));
        }
        turns.push(("read, at once", at_once));
        for (tool, arguments) in [
            ("grep", json!({ "pattern": "maps", "path": COPY })),
            (
                "bash",
                json!({ "command": format!("sed -n 9p {COPY} | head") }),
            ),
            (
                "task",
                json!({ "description": "look", "prompt": format!("Tell me line 9 of {COPY}.") }),
            ),
            (
                "many",
                json!({ "files": [{ "of": ["/made/other", COPY] }] }),
            ),
        ] {
            turns.push((tool, copy_turn_by(form, tool, arguments, false)));
        }
        for (tool, turn) in turns {
            for (tools, is_listed) in [(&[VAULT][..], true), (&["other"], false)] {
                let (handler, _store, dir, _project) = handler_for(&turn, tools, false).await;
                pass_over(&handler, &turn, &turn.rows).await;
                let found = found_below(dir.path(), &turn.needles());
                assert_eq!(found.is_empty(), is_listed, "{form}, {tool}: {found:#?}");
            }
        }
    }
}

/// The walk over `turn` where [`VAULT`] is listed.
fn answers_in(turn: &Turn) -> TransientAnswers {
    answers_under(turn, &[VAULT])
}

/// The walk over `turn` where `tools` are listed.
fn answers_under(turn: &Turn, tools: &[&str]) -> TransientAnswers {
    let rows: Vec<_> = turn.rows.iter().cloned().map(Arc::new).collect();
    let last = crate::transient::LastWindow::default();
    let (messages, tools) = (turn.messages(), listed(tools));
    TransientAnswers::of(&messages, &rows, &tools, &BTreeMap::new(), last)
}

/// The ids of the messages of `turn` that hold something withheld where [`VAULT`] is listed.
fn withheld_in(turn: &Turn) -> Vec<String> {
    answers_in(turn).mids().map(str::to_owned).collect()
}

/// The path counts as it is written, in a value of the arguments. A bare name or a relative spelling of the file names none,
/// and neither does a key. OpenCode names the file of a result that it did not shorten too, and that one counts. A daemon
/// that knows the file by its name, one that searches the arguments as one text, and a codec that takes the path of a
/// shortened result alone each fail at one of the three. Pi opens the file of a `!` line on the raw bytes, so its row can
/// name one where it says that the output was not shortened, and that one counts as well.
#[test]
fn the_saved_copy_is_named_by_its_whole_path_in_a_value() {
    for (arguments, truncated, expected) in [
        (json!({ "filePath": "tool_1" }), true, &["a2"][..]),
        (json!({ "filePath": "../saved/tool_1" }), true, &["a2"]),
        (json!({ "files": { (COPY): 9 } }), true, &["a2"]),
        (json!({ "filePath": COPY }), false, &["a2", "a3", "a4"]),
    ] {
        let mut turn = copy_turn_by("opencode", "read", arguments.clone(), false);
        turn.rows[1]["parts"][0]["state"]["metadata"]["truncated"] = json!(truncated);
        assert_eq!(withheld_in(&turn), expected, "{arguments}");
    }
    let mut turn = copy_turn("a shell line");
    turn.rows[2]["message"]["truncated"] = json!(false);
    let withheld = answers_under(&turn, &["bash"]);
    // The line, the answer to it, the read and the answer to that.
    assert_eq!(
        withheld.mids().collect::<Vec<_>>(),
        ["a2", "a4", "r1", "r2"]
    );
}

/// Where the record of a result names no file, each notice of Pi's in its text does: the shell tool's, and that of a
/// server's tool or a script, whose path ends ahead of a remark. Each counts, since the tool's own output can hold one ahead
/// of Pi's, so a read of the file that the first one names is withheld beside the read of the other's. A walk that takes
/// the first notice alone, or the last, keeps one of the two. Words that only look like one name none, or a text of the
/// tool's own could take each later result along. A path can hold a parenthesis of its own, and only Pi's remark ends it,
/// or a read of a file beside it would be withheld and the whole path would be known by its beginning.
#[test]
fn a_notice_of_pi_names_the_saved_copy_and_nothing_like_it_does() {
    let mut turn = copy_turn("a command that ran out of time");
    let [mut calls, mut result] = [turn.rows[5].clone(), turn.rows[6].clone()];
    (calls["id"], result["id"]) = (json!("a5"), json!("r5"));
    calls["message"]["content"][0]["id"] = json!("c5");
    calls["message"]["content"][0]["arguments"]["path"] = json!("/made/other");
    result["message"]["toolCallId"] = json!("c5");
    turn.rows.extend([calls, result]);
    for (notice, is_one) in [
        (
            "[Showing last 9.0KB of line 7 (line is 99.0KB). Full output: /made/saved/tool_1]",
            true,
        ),
        (
            "[Showing lines 9-12 of 12 (50.0KB limit). Full output: /made/saved/tool_1]",
            true,
        ),
        (
            "[Full output: /made/saved/tool_1 (read with offset/limit)]",
            true,
        ),
        (
            "[Full output: /made/saved/tool_1 (read it with offset/limit)]",
            true,
        ),
        (
            "[Could not save the full output: no room at /made/saved/tool_1]",
            false,
        ),
        ("Full output: /made/saved/tool_1", false),
        ("[Full output: tool_1]", false),
        ("[Full output: /]", false),
    ] {
        turn.rows[2]["message"]["content"][0]["text"] =
            json!(format!("[Full output: /made/other]\n\n{notice}\n\nmore"));
        let expected: &[&str] = if is_one {
            &["a2", "a4", "r2", "r5"]
        } else {
            &["a2", "r5"]
        };
        assert_eq!(withheld_in(&turn), expected, "{notice}");
    }
    for (read, expected) in [
        ("/made/saved (old)/tool_1", &["a2", "a4", "r2"][..]),
        (COPY, &["a2"]),
    ] {
        turn.rows[2]["message"]["content"][0]["text"] =
            json!("[Showing lines 9-12 of 12. Full output: /made/saved (old)/tool_1]");
        turn.rows[5]["message"]["content"][0]["arguments"]["path"] = json!(read);
        assert_eq!(withheld_in(&turn), expected, "{read}");
    }
    // A script's long output is saved as a tool's is, and its file is one where the script called a listed tool.
    turn.rows[5]["message"]["content"][0]["arguments"]["path"] = json!("/made/saved (old)/tool_1");
    turn.rows[2]["message"]["toolName"] = json!("codemode");
    for (called, expected) in [(VAULT, &["a2", "a4", "r2"][..]), ("other", &[])] {
        turn.rows[2]["message"]["nestedCalls"] =
            json!({ "calls": [{ "name": called }], "complete": true });
        assert_eq!(withheld_in(&turn), expected, "{called}");
    }
}

/// A read of the file can be shortened and saved again, and the read of that file is withheld as well. A read of another
/// file is none, also under the id of a call that named the first, and the file of a result that is not withheld is any other.
#[test]
fn a_read_of_a_copy_of_the_copy_is_withheld() {
    let mut turn = copy_turn("opencode");
    // A row with parts is OpenCode's, whatever else it holds.
    turn.rows[1]["message"] = json!({ "role": "toolResult" });
    let mut again = turn.rows[4].clone();
    again["info"]["id"] = json!("a5");
    again["parts"][0]["callID"] = json!("c3");
    again["parts"][0]["state"]["input"]["filePath"] = json!("/made/saved/tool_9");
    turn.rows[4]["parts"][0]["state"]["metadata"]["outputPath"] = json!("/made/saved/tool_9");
    turn.rows.push(again);
    assert_eq!(withheld_in(&turn), ["a2", "a3", "a4", "a5"]);
    // The first file stays known beside the second: a read of it behind both is withheld too. Its message answers the
    // read ahead of it, so the result itself is asked for. A walk that keeps the newest file alone keeps it.
    let mut first_again = turn.clone();
    let mut once_more = turn.rows[6].clone();
    once_more["info"]["id"] = json!("a6");
    once_more["parts"][0]["callID"] = json!("c4");
    once_more["parts"][0]["state"]["input"]["filePath"] = json!(COPY);
    first_again.rows.push(once_more.clone());
    assert!(answers_in(&first_again).hold("a6", 1));
    once_more["parts"][0]["state"]["input"]["filePath"] = json!("/made/notes.md");
    first_again.rows[7] = once_more;
    assert!(!answers_in(&first_again).hold("a6", 1));
    turn.rows[4]["parts"][0]["state"]["input"]["filePath"] = json!("/made/notes.md");
    assert_eq!(withheld_in(&turn), ["a2"]);

    // The codec makes no call of a part under an id that an earlier message has, so the part itself says what it named.
    turn.rows[6]["parts"][0]["callID"] = json!("c2");
    turn.rows[6]["parts"][0]["state"]["input"]["filePath"] = json!(COPY);
    assert_eq!(withheld_in(&turn), ["a2", "a5"]);
    turn.rows[4]["parts"][0]["state"]["input"]["filePath"] = json!(COPY);
    turn.rows[6]["parts"][0]["state"]["input"]["filePath"] = json!("/made/notes.md");
    assert_eq!(withheld_in(&turn), ["a2", "a3", "a4"]);

    let mut turn = copy_turn("a command that ended");
    let [mut calls, mut result] = [turn.rows[5].clone(), turn.rows[6].clone()];
    (calls["id"], result["id"]) = (json!("a5"), json!("r5"));
    calls["message"]["content"][0]["arguments"]["path"] = json!("/made/notes.md");
    turn.rows.extend([calls, result]);
    assert_eq!(withheld_in(&turn), ["a2", "a4", "r2"]);
}

/// Where a provider gives one id to two calls of one message, no result says of which it is, so both are withheld where
/// either call names the file, in either order. A rule by the later call keeps the read where that one names another file.
/// A part of OpenCode holds a call with its result, so there each result goes by its own part, and the text beside two that
/// are withheld is no answer, whether or not the list names the reading tool. A walk that leaves a listed tool's read out
/// of what brings a withheld result takes that text for an answer.
#[test]
fn of_two_calls_under_one_id_either_names_the_saved_copy() {
    for is_first in [true, false] {
        let mut turn = copy_turn("a command that ended");
        let content = turn.rows[5]["message"]["content"].as_array_mut().unwrap();
        let mut other = content[0].clone();
        other["arguments"]["path"] = json!("/made/notes.md");
        content.insert(usize::from(is_first), other);
        let mut result = turn.rows[6].clone();
        result["id"] = json!("r3");
        turn.rows.insert(7, result);
        assert_eq!(withheld_in(&turn), ["a2", "a4", "r2", "r3"], "{is_first}");
    }

    let mut turn = copy_turn("opencode");
    let part = turn.rows[4]["parts"][0].clone();
    turn.rows[4]["parts"] = json!([{ "type": "text", "text": "I read it." }, part, part]);
    let answers = answers_in(&turn);
    let held: Vec<bool> = (0..4).map(|index| answers.hold("a3", index)).collect();
    // The text, the one call and the two results.
    assert_eq!(held, [false, false, true, true]);
    assert!(!answers.is_an_answer("a3"));
    assert!(answers.is_an_answer("a4"));
    // So it is where the list names the reading tool too: the text beside its results is no answer there either.
    let both = answers_under(&turn, &[VAULT, "read"]);
    let held: Vec<bool> = (0..4).map(|index| both.hold("a3", index)).collect();
    assert_eq!(held, [false, false, true, true]);
    assert!(!both.is_an_answer("a3"));
    assert!(both.is_an_answer("a4"));
    for (at, expected) in [(1, [false, true]), (2, [true, false])] {
        let mut turn = turn.clone();
        turn.rows[4]["parts"][at]["state"]["input"]["filePath"] = json!("/made/notes.md");
        let answers = answers_in(&turn);
        assert_eq!([2, 3].map(|index| answers.hold("a3", index)), expected);
    }
}

/// A to-do list or a question in the first answer is withheld with it, and Pi can shorten its result and save it as any
/// other's. A read of that file is withheld too. A walk that takes the file down only of a result that brings a transient
/// one keeps the read. So it is once another list, or none, names a tool and the first result has left the window.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_read_of_the_copy_of_a_repeating_result_is_withheld() {
    for name in ["todowrite", "question"] {
        let mut turn = copy_turn_by("a command that ended", name, json!({ "asks": [] }), false);
        turn.rows.drain(3..5);
        turn.rows[4]["message"]["details"] = json!({ "fullOutputPath": "/made/saved/tool_9" });
        let of_the_read = copy_turn_by(
            "a command that ended",
            "read",
            json!({ "path": "/made/saved/tool_9" }),
            false,
        );
        let [mut calls, mut result, mut said] = [5, 6, 7].map(|at| of_the_read.rows[at].clone());
        (calls["id"], result["id"], said["id"]) = (json!("a5"), json!("r5"), json!("a6"));
        calls["message"]["content"][0]["id"] = json!("c5");
        result["message"]["toolCallId"] = json!("c5");
        let read = "tin sparrows mend the evening clock";
        result["message"]["content"][0]["text"] = json!(read);
        turn.rows.extend([calls, result, said]);
        assert_eq!(withheld_in(&turn), ["a3", "a6", "r2", "r5"], "{name}");

        // A first pass over the turn up to that result, and one behind it that has the read and the shortened result no more.
        for tools in [&["other"][..], &[]] {
            let (handler, _store, dir, project) = handler_for(&turn, &[VAULT], false).await;
            pass_over(&handler, &turn, &turn.rows[..5]).await;
            bind_list(&handler, &turn, &project, tools, false);
            pass_over(&handler, &turn, &turn.rows[3..]).await;
            let found = found_below(dir.path(), &[(read.to_owned(), read.as_bytes().to_vec())]);
            assert_eq!(found, BTreeSet::new(), "{name}, {tools:?}");
        }
    }
}

/// A to-do list or a question in the first answer repeats its call and is withheld with it, and the step behind it is kept.
/// Where the call names the saved copy, its result is a transient one as any other's is, and the step behind it answers it.
#[test]
fn a_repeating_call_that_names_the_saved_copy_has_an_answer_of_its_own() {
    let said = |id: &str| {
        let content = json!([{ "type": "text", "text": "I go on." }]);
        pi_row(
            id,
            json!({ "role": "assistant", "stopReason": "stop", "timestamp": AT_MS + 9, "content": content }),
        )
    };
    for name in ["todowrite", "question"] {
        for (path, expected) in [
            (COPY, &["a3", "a4", "r2"][..]),
            ("/made/notes.md", &["a3", "r2"]),
        ] {
            let arguments = json!({ "asks": [{ "content": format!("read {path}") }] });
            let mut turn = copy_turn_by("a command that ended", name, arguments, false);
            // The call stands in the first answer.
            turn.rows.drain(3..5);
            turn.rows.push(said("a5"));
            assert_eq!(withheld_in(&turn), expected, "{name}, {path}");
        }
    }
}

/// A command of a tool that is not listed names the file in a later step, behind the answer to the shortened result, and
/// fails. It leaves no fact and is counted as left out. With another tool listed it leaves one, and so does a recorder that
/// asks for the tool's name and for the call's message alone.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_failed_command_that_names_the_saved_copy_is_no_fact() {
    let command = json!({ "command": format!("sed -n 9p {COPY}") });
    let turn = copy_turn_by("a command that ended", "bash", command, true);
    for (tools, left_out, facts) in [(&[VAULT][..], 1, 0), (&["other"], 0, 1)] {
        let (handler, _store, _dir, project) = handler_for(&turn, tools, false).await;
        pass_over(&handler, &turn, &turn.rows).await;
        let counts = counts_in_host_status(&handler).await;
        assert_eq!(counts["transient_failed_command"], left_out, "{counts}");
        let served =
            memory_auto_delivery_tests::served_memory_rows(&handler, (7, SESSION), &project).await;
        assert_eq!(served.len(), facts, "{served:?}");
    }
}

/// A run that passes while its tool is listed marks no earlier fact resolved, though a run that failed ahead of the list left
/// one, and none does once another tool alone is listed, or none, behind that. A run whose tool was never listed does.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_run_that_passes_while_its_tool_is_listed_resolves_no_fact() {
    let command = json!({ "command": "make coins" });
    let mut turn = copy_turn_by("a command that ended", "bash", command, true);
    let failed = turn.rows.clone();
    let [mut calls, mut result] = [turn.rows[5].clone(), turn.rows[6].clone()];
    (calls["id"], result["id"]) = (json!("a5"), json!("r5"));
    calls["message"]["content"][0]["id"] = json!("c5");
    result["message"]["toolCallId"] = json!("c5");
    result["message"]["isError"] = json!(false);
    result["message"]["timestamp"] = json!(AT_MS + 9);
    turn.rows.extend([calls, result]);
    // Behind another list the run is known by its stored word alone.
    let once_listed: &[&[&str]] = &[&["other", "bash"], &["other"], &[]];
    for (lists, resolved) in [(once_listed, false), (&[&[]], true)] {
        let (handler, _store, _dir, project) = handler_for(&turn, &["other"], false).await;
        pass_over(&handler, &turn, &failed).await;
        for tools in lists {
            bind_list(&handler, &turn, &project, tools, false);
            pass_over(&handler, &turn, &turn.rows).await;
            let served =
                memory_auto_delivery_tests::served_memory_rows(&handler, (7, SESSION), &project)
                    .await;
            assert_eq!(served.len(), 1, "{served:?}");
            assert_eq!(json!(served).to_string().contains("Resolved"), resolved);
        }
    }
}

/// What a person typed into OpenCode's `question` goes by the list alone: once the list names another tool alone, it is a
/// source as it is with no list, while the tool's own output stays withheld, also once no tool is listed.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_typed_answer_goes_by_the_list_while_its_tools_output_stays_withheld() {
    let typed = "a pale silver one";
    let output = format!(
        "User has answered your questions: \"Which coin?\"=\"{typed}\". You can now continue with the user's answers in mind."
    );
    let mut turn = opencode_turn();
    turn.rows[1]["parts"] = json!([{ "id": "prt_1", "sessionID": SESSION, "messageID": "a1", "type": "tool", "callID": "c1",
        "tool": "question", "state": { "status": "completed", "title": "", "output": output,
            "input": { "questions": [{ "question": "Which coin?", "options": [{ "label": "copper" }] }] },
            "metadata": { "answers": [[typed]] }, "time": { "start": now_ms() - 2, "end": now_ms() - 1 } } }]);
    let digest = |of: &str, text: &str| {
        let half = hex(&sha2::Sha256::digest(text.as_bytes())[1..16]);
        (of.to_owned(), half.into_bytes())
    };
    let needles = [digest("the words", typed), digest("the output", &output)];
    let sources = |dir: &tempfile::TempDir| -> Vec<bool> {
        let found = found_below(dir.path(), &needles);
        let is_one = |of: &str| {
            let unit = format!("evidence_meta.artifact_digest: {of}");
            found.iter().any(|found| found.ends_with(&unit))
        };
        vec![is_one("the words"), is_one("the output")]
    };
    let (handler, _store, dir, project) = handler_for(&turn, &["question", VAULT], false).await;
    for (tools, expected) in [
        (&["question", VAULT][..], [false, false]),
        (&[VAULT], [true, false]),
        (&[], [true, false]),
    ] {
        bind_list(&handler, &turn, &project, tools, false);
        pass_over(&handler, &turn, &turn.rows).await;
        assert_eq!(sources(&dir), expected, "{tools:?}");
    }
    // So they do where the list is emptied at once.
    let (handler, _store, dir, project) = handler_for(&turn, &["question", VAULT], false).await;
    pass_over(&handler, &turn, &turn.rows).await;
    bind_list(&handler, &turn, &project, &[], false);
    pass_over(&handler, &turn, &turn.rows).await;
    assert_eq!(sources(&dir), [true, false]);
    // Where the tool was never listed both are sources.
    let (handler, _store, dir, _project) = handler_for(&turn, &[], false).await;
    pass_over(&handler, &turn, &turn.rows).await;
    assert_eq!(sources(&dir), [true, true]);
}

/// OpenCode holds a call and its result in one message, which is the turn's newest while the model answers. A listed result
/// that only that pass has shown stays withheld under another list too, so the pass stores its word though it stores no
/// other row of a message that the turn can still be writing. So it does with no tool listed.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_last_listed_result_of_a_turn_stays_withheld_under_another_list() {
    let turn = copy_turn("opencode");
    for tools in [&["other"][..], &[]] {
        let (handler, _store, dir, project) = handler_for(&turn, &[VAULT], false).await;
        let mut request = turn.request(0, 1_000);
        request[turn.member] = json!(turn.rows[..2]);
        request["mid_turn"] = json!(true);
        source_capture_tests::pass(&handler, request).await;
        settled(&handler).await;
        bind_list(&handler, &turn, &project, tools, false);
        pass_over(&handler, &turn, &turn.rows[..4]).await;
        let found = found_below(dir.path(), &turn.needles());
        assert_eq!(found, BTreeSet::new(), "{tools:?}");
    }
}

/// What stands beside such a read is kept as ever: in one message of OpenCode the text, the read of another file and that of
/// the saved output of a tool that is not listed, in the same directory. Each stands in its row, is a source and is shown to
/// the summarizer, and the text is taken for memory. A rule by the directory, by each later call or by the message takes one
/// of them along.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_stands_beside_a_read_of_the_saved_copy_is_kept() {
    let [text, saved, file] = [
        "I read all three.",
        "copper kettle hums beside the north stair",
        "granite whistle borrows a slow umbrella",
    ];
    let mut turn = copy_turn("opencode");
    let part = |call: &str, path: &str, output: &str| {
        let mut part = turn.rows[4]["parts"][0].clone();
        part["callID"] = json!(call);
        part["state"]["input"]["filePath"] = json!(path);
        part["state"]["output"] = json!(output);
        part
    };
    let mut lathe = turn.rows[1]["parts"][0].clone();
    lathe["tool"] = json!("lathe");
    lathe["callID"] = json!("c0");
    lathe["state"]["output"] = json!("made of tin");
    lathe["state"]["metadata"]["outputPath"] = json!("/made/saved/tool_2");
    let parts = json!([
        { "type": "text", "text": text },
        part("c2", COPY, turn.results[1]),
        part("c3", "/made/saved/tool_2", saved),
        part("c4", "/made/notes.md", file),
    ]);
    turn.rows[4]["parts"] = parts;
    turn.rows[1]["parts"]
        .as_array_mut()
        .unwrap()
        .insert(0, lathe);
    let producer = Arc::new(ProducerState::default());
    let (handler, store, dir, project) =
        handler_with_store_and_kernel(Arc::clone(&producer), keeping(listed(&[]))).await;
    bind_list(&handler, &turn, &project, &[VAULT], false);
    pass_over(&handler, &turn, &turn.rows).await;
    // The turn holds more results than the withheld ones, so these are searched for by their texts alone.
    let withheld = turn.needles().into_iter();
    let withheld: Vec<_> = withheld.filter(|(of, _)| !of.contains("block")).collect();
    assert_eq!(found_below(dir.path(), &withheld), BTreeSet::new());

    let identities = store.all_block_identities_for_test(SESSION);
    let is_the_word =
        |block: &memory_store::BlockIdentity| block.byte_fingerprint == TRANSIENT_DIGEST;
    let words = identities["a3"].iter().map(is_the_word);
    // The text, and each call ahead of its result.
    let expected = [false, false, true, false, false, false, false];
    assert_eq!(words.collect::<Vec<_>>(), expected);
    let tags = store.load_tags_for_session(SESSION).unwrap();
    for (block, stored) in [("a3#0", text), ("a3#4", saved), ("a3#6", file)] {
        let tag = tags.iter().find(|tag| tag.block_id == block).unwrap();
        assert_eq!(
            String::from_utf8_lossy(&tag.source_bytes),
            stored,
            "{block}"
        );
    }
    let digest = |text: &str| {
        let half = hex(&sha2::Sha256::digest(text.as_bytes())[1..16]);
        (text.to_owned(), half.into_bytes())
    };
    let sources = found_below(dir.path(), &[text, saved, file].map(digest));
    for text in [text, saved, file] {
        let unit = format!("kernel.sqlite:evidence_meta.artifact_digest: {text}");
        assert!(
            sources.iter().any(|found| found.ends_with(&unit)),
            "{unit}: {sources:#?}"
        );
    }
    let offered = |id: &str, text: &str| {
        json!({ "method": "memory.capture", "session_id": SESSION,
            "messages": [{ "id": id, "role": "assistant", "text": text }] })
    };
    for (id, said, jobs) in [("a3", text, 1), ("a4", turn.beside[0], 0)] {
        let request = offered(id, said);
        let answer = handler.handle_memory_capture(test_route(7), &request).await;
        let answer = tool_body(answer);
        assert_eq!(
            answer["jobs"].as_array().unwrap().len(),
            jobs,
            "{id}: {answer}"
        );
    }

    let fired = source_capture_tests::pass(&handler, turn.request(40, 48_000)).await;
    assert_eq!(fired["history_summarizer"]["fired"], true, "{fired}");
    wait_for_count(&producer.starts, 1).await;
    wait_for_idle(&store).await;
    let prompts = producer.prompts.lock().unwrap().concat();
    for text in [text, saved, file] {
        assert!(prompts.contains(text), "{text}: {prompts}");
    }
    assert!(!prompts.contains(turn.results[1]), "{prompts}");
}

/// A fold keeps the text of a system message that it covers. A result in one that an earlier pass withheld stays out of it
/// behind another list, as it stays out of each other place, and the rule beside it stands. A daemon that asks the new list
/// alone there stores it with the fold.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_fold_under_another_list_keeps_no_withheld_result_of_a_system_message() {
    let turn = owned_turn();
    let producer = Arc::new(ProducerState::default());
    let (handler, store, dir, project) =
        handler_with_store_and_kernel(Arc::clone(&producer), keeping(listed(&[]))).await;
    bind_list(&handler, &turn, &project, &[VAULT, LEDGER], false);
    pass_over(&handler, &turn, &turn.rows).await;
    bind_list(&handler, &turn, &project, &["other"], false);
    let fired = source_capture_tests::pass(&handler, turn.request(40, 48_000)).await;
    assert_eq!(fired["history_summarizer"]["fired"], true, "{fired}");
    wait_for_count(&producer.starts, 1).await;
    wait_for_idle(&store).await;
    source_capture_tests::pass(&handler, turn.request(41, 48_000)).await;
    settled(&handler).await;
    assert_eq!(found_below(dir.path(), &turn.needles()), BTreeSet::new());
    let rule = [("it".to_owned(), b"a rule of the house".to_vec())];
    let kept = found_below(dir.path(), &rule);
    let is_covered = |found: &String| found.contains("covered_system_messages.content");
    assert!(kept.iter().any(is_covered), "{kept:#?}");
}

/// The tool that reads the saved copy can be listed too. Once it is off the list and the shortened result has left the
/// window, the read stays withheld all the same, also where the harness folds. A walk that goes by the list alone there
/// stores no row of it, so nothing tells the next pass. So it does with no tool listed.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_listed_tools_read_of_the_saved_copy_stays_withheld_once_its_tool_is_off_the_list() {
    let turn = copy_turn("a command that ended");
    for is_native in [false, true] {
        for tools in [&[VAULT][..], &[]] {
            let case = format!("native: {is_native}, {tools:?}");
            let (handler, store, dir, project) =
                handler_for(&turn, &[VAULT, "read"], is_native).await;
            pass_over(&handler, &turn, &turn.rows).await;
            let stored = store.all_block_identities_for_test(SESSION);
            assert_eq!(stored["r1"][0].byte_fingerprint, TRANSIENT_DIGEST, "{case}");
            assert_eq!(stored["r2"][0].byte_fingerprint, TRANSIENT_DIGEST, "{case}");
            bind_list(&handler, &turn, &project, tools, is_native);
            pass_over(&handler, &turn, &turn.rows[4..]).await;
            let found = found_below(dir.path(), &turn.needles());
            assert_eq!(found, BTreeSet::new(), "{case}");
        }
    }
}

/// What a pass has withheld stays withheld, in a session that Eidnara folds and in one that its harness folds: behind the
/// same pass again and a reset, whose rows are the same, once the harness's compaction has taken the shortened result, and
/// where the list names other tools alone, here the old name with one letter changed, or none. A daemon that asks anew at
/// each pass keeps the read at the first window without the file's name.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_a_pass_has_withheld_stays_withheld_whatever_the_list_names() {
    let turn = copy_turn("a command that ended");
    let compacted = &turn.rows[4..];
    for is_native in [false, true] {
        for tools in [&["vaulr"][..], &[]] {
            let case = format!("native: {is_native}, {tools:?}");
            let (handler, store, dir, project) = handler_for(&turn, &[VAULT], is_native).await;
            let rows = || {
                let tags = store.load_tags_for_session(SESSION).unwrap().into_iter();
                let tags: Vec<_> = tags.map(|tag| (tag.block_id, tag.source_bytes)).collect();
                (store.all_block_identities_for_test(SESSION), tags)
            };
            pass_over(&handler, &turn, &turn.rows).await;
            let first = rows();
            assert_eq!(
                first.0["r2"][0].byte_fingerprint, TRANSIENT_DIGEST,
                "{case}"
            );
            pass_over(&handler, &turn, &turn.rows).await;
            assert_eq!(rows(), first, "{case}, again");
            let version = store.load(SESSION).unwrap().row_version;
            store.reset_session_for_recomp(SESSION, version).unwrap();
            pass_over(&handler, &turn, &turn.rows).await;
            assert_eq!(rows(), first, "{case}, behind a reset");

            let needles = turn.needles();
            pass_over(&handler, &turn, compacted).await;
            assert_eq!(found_below(dir.path(), &needles), BTreeSet::new(), "{case}");
            bind_list(&handler, &turn, &project, tools, is_native);
            for window in [&turn.rows[..], compacted] {
                pass_over(&handler, &turn, window).await;
            }
            assert_eq!(found_below(dir.path(), &needles), BTreeSet::new(), "{case}");
        }
    }
}

/// What a pass withheld of a listed tool stays out of every row, file, source and summary once the list is empty, and once it
/// names the tool again behind that: of one result that nobody has answered yet and of several, in a session that Eidnara
/// folds and in one that its harness folds, and behind a reset of the folds. A pass run again leaves the same rows. It rejects a daemon that holds a stored
/// word only while the list names some tool, one that knows a withheld result by the rows of its own folds alone, and one
/// whose reset forgets that the session has withheld something.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_a_pass_has_withheld_stays_out_behind_an_empty_list() {
    let first: &[&str] = &[VAULT, LEDGER];
    for (harness, whole, first_result) in [
        ("pi", pi_turn as fn() -> Turn, 3),
        ("opencode", opencode_turn, 2),
    ] {
        let one = || {
            let mut turn = whole();
            turn.rows.truncate(first_result);
            if harness == "opencode" {
                turn.rows[1]["parts"].as_array_mut().unwrap().truncate(2);
            }
            turn.results.truncate(1);
            turn.beside.truncate(usize::from(harness == "opencode"));
            turn
        };
        for (window, turn) in [("one", one()), ("several", whole())] {
            for is_native in [false, true] {
                for later in [&[&[][..]][..], &[&[], first]] {
                    let case = format!("{harness}, {window}, native: {is_native}, {later:?}");
                    let producer = Arc::new(ProducerState::default());
                    let unlisted = keeping(listed(&[]));
                    let (handler, store, dir, project) =
                        handler_with_store_and_kernel(Arc::clone(&producer), unlisted).await;
                    bind_list(&handler, &turn, &project, first, is_native);
                    pass_over(&handler, &turn, &turn.rows).await;
                    let rows = || {
                        let tags = store.load_tags_for_session(SESSION).unwrap().into_iter();
                        let tags: Vec<_> =
                            tags.map(|tag| (tag.block_id, tag.source_bytes)).collect();
                        (store.all_block_identities_for_test(SESSION), tags)
                    };
                    let withheld = rows();
                    if window == "several" {
                        let version = store.load(SESSION).unwrap().row_version;
                        store.reset_session_for_recomp(SESSION, version).unwrap();
                    }
                    // A pass over a turn that was taken back withholds nothing, and forgets nothing of what came before.
                    pass_over(&handler, &turn, &turn.rows[..1]).await;
                    for tools in later {
                        bind_list(&handler, &turn, &project, tools, is_native);
                        for _ in 0..2 {
                            pass_over(&handler, &turn, &turn.rows).await;
                            assert_eq!(rows(), withheld, "{case}");
                        }
                    }
                    let folding =
                        source_capture_tests::pass(&handler, turn.request(40, 48_000)).await;
                    assert_eq!(folding["history_summarizer"]["fired"], !is_native, "{case}");
                    if !is_native {
                        wait_for_count(&producer.starts, 1).await;
                        wait_for_idle(&store).await;
                        assert!(
                            !store.load_history_segments(SESSION).unwrap().is_empty(),
                            "{case}"
                        );
                    }
                    source_capture_tests::pass(&handler, turn.request(41, 48_000)).await;
                    settled(&handler).await;
                    let found = found_below(dir.path(), &turn.needles());
                    assert_eq!(found, BTreeSet::new(), "{case}");
                    let prompts = producer.prompts.lock().unwrap().concat();
                    assert_eq!(prompts.contains("output withheld"), !is_native, "{case}");
                    for text in turn.results.iter().chain(&turn.beside) {
                        assert!(!prompts.contains(text), "{case}: {prompts}");
                    }
                }
            }
        }
    }
}

/// A state of the session that does not decode can hide that an answer is awaited. So behind an emptied list nothing is made of
/// the window of such a pass, no source and no fact, also of an answer that no stored row tells of. A walk that goes by the
/// stored rows alone keeps the failed command of that answer.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_state_that_does_not_decode_gives_out_nothing_that_was_withheld() {
    for is_native in [false, true] {
        let turn = pi_turn();
        let (handler, store, dir, project) = handler_for(&turn, &[VAULT, LEDGER], is_native).await;
        pass_over(&handler, &turn, &turn.rows).await;
        let foreign = r#"UPDATE cache_state SET meta=json_remove(meta,'$.initialized'), row_version=row_version+1"#;
        let changed = store.with_fenced_conn_for_test(|conn| conn.execute(foreign, []));
        assert_eq!(changed.unwrap(), 1);
        assert!(store.load_meta(SESSION).is_err());
        bind_list(&handler, &turn, &project, &[], is_native);
        // The window behind the harness's compaction holds an answer that no pass has shown, to a result that is gone. The
        // state alone tells of that, so nothing of the window is taken.
        let mut compacted = turn.request(0, 1_000);
        let run = json!([{ "type": "toolCall", "id": "cn", "name": "bash", "arguments": { "command": "make coins" } }]);
        let run = json!({ "role": "assistant", "stopReason": "toolUse", "timestamp": now_ms(), "content": run });
        let failed = format!("error: {}\n\nCommand exited with code 2", turn.results[0]);
        let failed = json!([{ "type": "text", "text": failed }]);
        let failed = json!({ "role": "toolResult", "toolCallId": "cn", "toolName": "bash", "isError": true,
            "content": failed, "timestamp": now_ms() });
        compacted["native_messages"] = json!([pi_row("new1", run), pi_row("new2", failed)]);
        // In a session that has withheld nothing the failed command is a fact.
        let (other, _store, other_dir, _project) = handler_for(&turn, &[], is_native).await;
        source_capture_tests::pass(&other, compacted.clone()).await;
        settled(&other).await;
        let command = [(String::new(), turn.results[0].as_bytes().to_vec())];
        let facts = found_below(other_dir.path(), &command);
        assert!(
            (facts.iter()).any(|place| place.contains("decisions.decision_payload")),
            "{facts:#?}"
        );
        for boundary in [Value::Null, json!({ "mid": "r1", "sequence": 99 })] {
            for mut request in [turn.request(1, 1_000), compacted.clone()] {
                request["boundary"] = boundary.clone();
                let asked = handler.handle_transform_for_test(test_route(7), request);
                let told = match asked.await {
                    PreparedOutcome::Error { code, .. } => code,
                    answer => tool_body(answer).to_string(),
                };
                assert_eq!(told, "session_state_unsupported", "{is_native}");
                settled(&handler).await;
            }
        }
        assert_eq!(
            found_below(dir.path(), &turn.needles()),
            BTreeSet::new(),
            "{is_native}"
        );
        // A window that the daemon does not place is answered ahead of the state, and source capture follows that answer.
        let said = json!([{ "type": "text", "text": turn.results[0] }]);
        let said = json!({ "role": "assistant", "stopReason": "stop", "timestamp": now_ms(), "content": said });
        let asked = json!({ "role": "user", "content": "go on", "timestamp": now_ms() });
        let mut unplaced = turn.request(0, 1_000);
        unplaced["native_messages"] = json!([pi_row("new1", said), pi_row("new2", asked)]);
        unplaced["boundary"] = json!({ "mid": "new1", "sequence": 99 });
        let half = hex(&sha2::Sha256::digest(turn.results[0].as_bytes())[1..16]);
        let source = [(String::new(), half.into_bytes())];
        for (handler, dir, is_source) in [(&other, &other_dir, true), (&handler, &dir, false)] {
            if !is_source {
                let foreign = "UPDATE cache_state SET meta=json_set(meta,'$.initialized',json('true'),'$.last_render_config',5), row_version=row_version+1";
                let changed = store.with_fenced_conn_for_test(|conn| conn.execute(foreign, []));
                assert_eq!(changed.unwrap(), 1);
                assert!(store.load_meta(SESSION).is_err());
            }
            let served = source_capture_tests::pass(handler, unplaced.clone()).await;
            assert_eq!(
                served["status"], "boundary_unknown",
                "{is_native}: {served}"
            );
            settled(handler).await;
            let found = found_below(dir.path(), &source);
            assert_eq!(!found.is_empty(), is_source, "{is_native}: {found:#?}");
        }
    }
}

/// The row by which a withheld result is known again stands behind each change that is not of it: a window whose message has
/// lost its parts for a pass, also where the row holds a mark beside the permanent word, and the adoption of the harness's
/// folds by a window that does not show the message. A daemon that deletes the row with the mark, or each row at the
/// adoption, keeps the listed tool's results once the list is empty.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_row_of_a_withheld_result_outlives_an_edit_and_an_adoption() {
    let mut beside = listed(&[VAULT]);
    beside.add(&TransientTools::every());
    // The parts of the message that the edit leaves, or none where a pass adopts the folds.
    for (turn, tools, left) in [
        (opencode_turn(), beside, Some(&[0][..])),
        (opencode_turn(), listed(&[VAULT]), None),
        (pi_turn(), listed(&[VAULT]), None),
    ] {
        let case = format!("{}, left: {left:?}", turn.harness);
        let (handler, store, dir, project) = handler_for(&turn, &[], true).await;
        let mut bound = binding_with_harness(project.to_str().unwrap(), turn.harness, SESSION);
        bound.config = keeping(tools);
        bound.config.model_chain.clear();
        handler.bind_route(test_route(7), bound);
        pass_over(&handler, &turn, &turn.rows).await;
        let mut other = turn.rows.clone();
        if let Some(left) = left {
            other[1]["parts"] = left
                .iter()
                .map(|at| turn.rows[1]["parts"][at].clone())
                .collect();
        } else {
            other.truncate(1);
            let loaded = store.load(SESSION).unwrap();
            let mut legacy = loaded.meta.clone();
            assert_eq!(legacy.eidnara_folds.take(), Some(false), "{case}");
            store
                .commit(SESSION, loaded.row_version, &loaded.core, &legacy)
                .unwrap();
        }
        bind_list(&handler, &turn, &project, &[], true);
        pass_over(&handler, &turn, &other).await;
        assert_eq!(
            store.load(SESSION).unwrap().meta.eidnara_folds,
            Some(false),
            "{case}"
        );
        let rows = store.all_block_identities_for_test(SESSION).into_values();
        let held = rows.flatten().filter(crate::transient::is_held).count();
        assert!(held >= 2, "{case}: {held}");
        pass_over(&handler, &turn, &turn.rows).await;
        // Each row that the adoption left has its place in the order of the passes again.
        let unplaced = "SELECT count(*) FROM block_identities WHERE scan_version<0";
        let unplaced = store.with_fenced_conn_for_test(|conn| {
            conn.query_row(unplaced, [], |row| row.get::<_, i64>(0))
        });
        assert_eq!(unplaced.unwrap(), 0, "{case}");
        let ledger = turn.results[1];
        let texts = turn
            .results
            .iter()
            .chain(&turn.beside)
            .filter(|text| **text != ledger);
        let texts = texts.filter(|text| !text.starts_with("velvet"));
        let texts: Vec<_> = texts
            .map(|text| (text.to_string(), text.as_bytes().to_vec()))
            .collect();
        assert_eq!(found_below(dir.path(), &texts), BTreeSet::new(), "{case}");
        let source = hex(&sha2::Sha256::digest(texts[0].1.as_slice())[1..16]);
        let source = [("the source".to_owned(), source.into_bytes())];
        assert_eq!(found_below(dir.path(), &source), BTreeSet::new(), "{case}");
    }
}

/// A message of OpenCode can lose parts and gain the result of a listed tool. Its row is the one of what it shows then, so that
/// result stays withheld once the list is empty. A daemon that keeps the longer row of before has no word of it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_listed_result_that_came_as_other_parts_went_stays_withheld_behind_an_empty_list() {
    let mut beside = listed(&[VAULT]);
    beside.add(&TransientTools::every());
    let turn = opencode_turn();
    let (handler, store, dir, project) = handler_for(&turn, &[], true).await;
    let mut bound = binding_with_harness(project.to_str().unwrap(), turn.harness, SESSION);
    bound.config = keeping(beside);
    bound.config.model_chain.clear();
    handler.bind_route(test_route(7), bound);
    let [mut before, mut behind] = [turn.rows.clone(), turn.rows.clone()];
    let parts = &turn.rows[1]["parts"];
    before[1]["parts"] = json!([parts[0], parts[2], parts[0], parts[0]]);
    behind[1]["parts"] = json!([parts[0], parts[3]]);
    pass_over(&handler, &turn, &before).await;
    let row = || store.all_block_identities_for_test(SESSION)["a1"].clone();
    assert!(row().len() == 5 && row()[2].unread_list, "{:?}", row());
    let listed_one = turn.results[2];
    let half = hex(&sha2::Sha256::digest(listed_one.as_bytes())[1..16]);
    let needles = [
        (listed_one.to_owned(), listed_one.as_bytes().to_vec()),
        ("its digest".to_owned(), half.into_bytes()),
    ];
    for tools in [&[VAULT][..], &[], &[]] {
        bind_list(&handler, &turn, &project, tools, true);
        pass_over(&handler, &turn, &behind).await;
        assert_eq!(row().len(), 3, "{tools:?}");
        assert!(crate::transient::is_held(&row()[2]), "{tools:?}");
        assert_eq!(
            found_below(dir.path(), &needles),
            BTreeSet::new(),
            "{tools:?}"
        );
    }
}

/// A digest that stands beside the mark outlives a reset of the folds and a pass that takes its message for the one which
/// the turn can still be writing, so the repair behind either takes the answer up with its result. A reset, or such a pass,
/// that keeps the rows with the fixed word alone writes the word over the digest at the next pass.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_digest_with_the_mark_outlives_a_reset_and_the_turns_newest_message() {
    let mut turn = pi_turn();
    turn.rows.truncate(5);
    for is_reset in [true, false] {
        let (handler, store, _dir, project) = handler_for(&turn, &[], false).await;
        pass_over(&handler, &turn, &turn.rows).await;
        let digests = |mark: bool| {
            let mut rows = store.all_block_identities_for_test(SESSION);
            rows.values_mut()
                .flatten()
                .for_each(|block| block.unread_list &= mark);
            rows
        };
        let kept = digests(true);
        let bind = |tools: TransientTools| {
            let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", SESSION);
            bound.config = keeping(tools);
            handler.bind_route(test_route(7), bound);
        };
        bind(TransientTools::every());
        for _ in 0..2 {
            let mut request = turn.request(0, 1_000);
            request["mid_turn"] = json!(!is_reset);
            source_capture_tests::pass(&handler, request).await;
            settled(&handler).await;
            let rows = digests(true);
            let marked: Vec<_> = rows.iter().filter(|(_, row)| row[0].unread_list).collect();
            assert_eq!(marked.len(), 3, "{is_reset}: {rows:?}");
            assert_eq!(digests(false), kept, "{is_reset}");
            // Each row has its place in the order of the passes again.
            let unplaced = "SELECT count(*) FROM block_identities WHERE scan_version<0";
            let unplaced = store.with_fenced_conn_for_test(|conn| {
                conn.query_row(unplaced, [], |row| row.get::<_, i64>(0))
            });
            assert_eq!(unplaced.unwrap(), 0, "{is_reset}");
            if is_reset {
                let version = store.load(SESSION).unwrap().row_version;
                store.reset_session_for_recomp(SESSION, version).unwrap();
                let left = digests(true);
                assert!(
                    marked.iter().all(|(mid, row)| left[*mid] == **row),
                    "{left:?}"
                );
            }
        }
        bind(listed(&[]));
        pass_over(&handler, &turn, &turn.rows).await;
        assert_eq!(digests(true), kept, "{is_reset}");
        assert_eq!(store.load(SESSION).unwrap().meta.transient_behind, None);
    }
}

/// An empty list costs a session that withheld nothing no statement and no byte: a pass asks for the stored identities twice
/// where Eidnara folds and never where the harness does, as it did before a session had the mark, and no row holds the mark.
/// Its statements on the session's state are as many as they were. The same passes of a session that withheld something ask more often, which shows that the count sees the walk. It rejects
/// a walk on every pass.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_empty_list_costs_a_session_that_withheld_nothing_nothing() {
    let turn = pi_turn();
    for (is_native, asked, behind_a_withheld_one) in [(false, 2, 3), (true, 0, 3)] {
        for (tools, expected) in [(&[][..], asked), (&[VAULT], behind_a_withheld_one)] {
            let case = format!("native: {is_native}, {tools:?}");
            let (handler, store, dir, project) = handler_for(&turn, tools, is_native).await;
            pass_over(&handler, &turn, &turn.rows).await;
            if !tools.is_empty() {
                bind_list(&handler, &turn, &project, &[], is_native);
            }
            store.start_statement_work_ledger();
            source_capture_tests::pass(&handler, turn.request(1, 1_000)).await;
            let work = store.take_statement_work();
            let reads = work
                .iter()
                .filter(|work| work.sql.contains("SELECT mid, identities"));
            assert_eq!(reads.count(), expected, "{case}");
            if tools.is_empty() {
                let of_the_state = work.iter().filter(|work| work.sql.contains("cache_state"));
                // One of them is no cost of the list: it asks whether the turn stores another state than the one it found.
                assert_eq!(
                    of_the_state.count(),
                    if is_native { 13 } else { 14 },
                    "{case}"
                );
            }
            settled(&handler).await;
            let marks = ["has_withheld", "unread_list"].map(|mark| (mark.to_owned(), mark.into()));
            let found = found_below(&dir.path().join("data"), &marks);
            assert_eq!(found.is_empty(), tools.is_empty(), "{case}: {found:#?}");
        }
    }
}

/// What a pass withheld only because the list could not be read comes back behind the repair: the result of a tool that the
/// repaired list does not name has its digest again, is a source and is shown to the summarizer, and so is the answer to it.
/// The result of a tool that it names stays out for good, also under a later empty list, and so does one that a list had
/// named before it could not be read, or beside that. Under a list that cannot be read at all no word is written over a digest that
/// stands, and a run that begins there still publishes. Each pass run again leaves the same rows. It rejects a word without its
/// cause, a cause that a new daemon over the same store forgets, one that a list which names the tool leaves standing, and a
/// row that withholds the answer once more when a compaction has taken its result.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_an_unreadable_list_withheld_comes_back_behind_the_repair() {
    let (unread, none, vault) = (TransientTools::every, || listed(&[]), || listed(&[VAULT]));
    let beside = || {
        let mut tools = vault();
        tools.add(&unread());
        tools
    };
    // The lists of the binds in their order, and whether what the listed tool gave stays out.
    let cases = [
        ("named by the repair", vec![unread(), vault()], true),
        ("not named", vec![unread(), none()], false),
        ("named, then empty", vec![unread(), vault(), none()], true),
        ("named ahead", vec![vault(), unread(), none()], true),
        ("named beside", vec![beside(), none()], true),
        ("twice", vec![unread(), none(), unread(), none()], false),
        ("kept ahead", vec![none(), unread()], false),
    ];
    let pi = (pi_turn as fn() -> Turn, ["a2#0", "r1#0", "r3#0"].as_slice());
    let opencode = (opencode_turn as fn() -> Turn, ["a1#2", "a1#6"].as_slice());
    for (turn, of_the_vault) in [pi, opencode] {
        let turn = turn();
        // The second tool's result, and what the listed one gave.
        let (ledger, mut vaults) = (turn.results[1], turn.results.clone());
        vaults.retain(|text| *text != ledger && !text.starts_with("velvet"));
        vaults.extend(&turn.beside);
        for ((case, lists, is_out), is_native) in
            (cases.iter()).flat_map(|case| [(case, false), (case, true)])
        {
            // The last list comes to a second handler over the same store, but where each comes in one process.
            let is_restarted = !["twice", "kept ahead"].contains(case);
            let case = format!("{}, {case}, native: {is_native}", turn.harness);
            let producer = Arc::new(ProducerState::default());
            let (first, store, dir, project) =
                handler_with_store_and_kernel(Arc::clone(&producer), keeping(none())).await;
            let second = second_over(&store, &producer, dir.path()).await;
            let mut handler = &first;
            let rows = || store.all_block_identities_for_test(SESSION);
            let mut earlier = None;
            for (at, tools) in lists.iter().enumerate() {
                if is_restarted && at + 1 == lists.len() {
                    handler = &second;
                }
                let mut bound =
                    binding_with_harness(project.to_str().unwrap(), turn.harness, SESSION);
                bound.config = keeping(tools.clone());
                if is_native {
                    bound.config.model_chain.clear();
                }
                handler.bind_route(test_route(7), bound);
                pass_over(handler, &turn, &turn.rows).await;
                let stored = rows();
                pass_over(handler, &turn, &turn.rows).await;
                assert_eq!(rows(), stored, "{case}, {at}, again");
                // Where Eidnara folds, the digests of a list that names no tool stand under one that cannot be read.
                let of_the_blocks = stored
                    .values()
                    .flatten()
                    .map(|block| block.byte_fingerprint.clone());
                let digests: Vec<_> = of_the_blocks.collect();
                if let Some((true, earlier)) = &earlier
                    && !is_native
                {
                    assert_eq!(&digests, earlier, "{case}, {at}: a digest stands");
                }
                earlier = Some((*tools == none() && !is_out, digests));
            }
            let is_unread = lists.last() == Some(&unread());
            let words = |is_word: &dyn Fn(&memory_store::BlockIdentity) -> bool| -> Vec<String> {
                let rows = rows().into_iter();
                let ids = rows.flat_map(|(mid, blocks)| {
                    let own = blocks
                        .iter()
                        .enumerate()
                        .filter(|(_, block)| is_word(block));
                    own.map(|(index, _)| format!("{mid}#{index}"))
                        .collect::<Vec<_>>()
                });
                ids.collect()
            };
            if !(is_native && is_unread) {
                let expected = if *is_out { of_the_vault } else { &[] };
                let stored = words(&|block| block.byte_fingerprint == TRANSIENT_DIGEST);
                assert_eq!(stored, expected, "{case}");
                // Each result and each answer has the mark there, and nothing else.
                let marked = match (is_unread, turn.harness) {
                    (false, _) => vec![],
                    (_, "pi") => vec!["a2#0", "a3#0", "r1#0", "r2#0", "r3#0"],
                    _ => vec!["a1#2", "a1#4", "a1#6"],
                };
                assert_eq!(words(&|block| block.unread_list), marked, "{case}");
                let digest = hex(&turn.digests()[1]);
                let has_its_digest = words(&|block| block.byte_fingerprint == digest).len() == 1;
                assert_eq!(
                    has_its_digest,
                    !is_native || turn.harness == "opencode" && *is_out,
                    "{case}"
                );
            }
            if turn.harness == "pi" && is_native && !is_unread {
                // Pi's compaction takes the second result and leaves the answer to it, which is no answer any more.
                pass_over(handler, &turn, &turn.rows[5..]).await;
                assert!(!rows().contains_key("a3"), "{case}");
            }
            if !is_native {
                let folding = source_capture_tests::pass(handler, turn.request(40, 48_000)).await;
                assert_eq!(folding["history_summarizer"]["fired"], true, "{case}");
                wait_for_count(&producer.starts, 1).await;
                wait_for_idle(&store).await;
                assert!(
                    !store.load_history_segments(SESSION).unwrap().is_empty(),
                    "{case}"
                );
                source_capture_tests::pass(handler, turn.request(41, 48_000)).await;
                let prompts = producer.prompts.lock().unwrap().concat();
                assert_eq!(prompts.contains(ledger), !is_unread, "{case}: {prompts}");
                let is_shown = !is_out && !is_unread;
                // The turn ends on a result of the listed tool, which the model answers in the first later exchange.
                let is_answer = rows()["la1"][0].byte_fingerprint == TRANSIENT_DIGEST;
                assert_eq!(is_answer, !is_shown, "{case}");
                assert_eq!(
                    prompts.contains(turn.results[0]),
                    is_shown,
                    "{case}: {prompts}"
                );
            }
            settled(handler).await;
            let sources = |text: &str| {
                let half = hex(&sha2::Sha256::digest(text.as_bytes())[1..16]);
                let found = found_below(dir.path(), &[("it".to_owned(), half.into_bytes())]);
                found
                    .iter()
                    .any(|found| found.ends_with("evidence_meta.artifact_digest: it"))
            };
            assert!(sources(ledger), "{case}");
            if *is_out {
                let texts = vaults
                    .iter()
                    .map(|text| (text.to_string(), text.as_bytes().to_vec()));
                let found = found_below(dir.path(), &texts.collect::<Vec<_>>());
                assert_eq!(found, BTreeSet::new(), "{case}");
            } else {
                assert!(sources(turn.results[0]), "{case}");
            }
        }
    }
}

/// The rows as a session of its own holds them: OpenCode gives each message of a fork another id, and Pi keeps the ids.
fn rows_of(session: &str, rows: &[Value]) -> Vec<Value> {
    let mut rows = rows.to_vec();
    for info in rows.iter_mut().filter_map(|row| row.get_mut("info")) {
        if let Some(id) = info["id"].as_str() {
            info["id"] = json!(format!("{session}-{id}"));
        } else {
            info.as_object_mut().unwrap().remove("id");
        }
        info["sessionID"] = json!(session);
    }
    rows
}

/// A pass of `session` over `rows`, on a route of `project` whose list is `tools`.
pub(super) async fn pass_of(
    handler: &Handler,
    turn: &Turn,
    of: (&Path, &str),
    (tools, is_native): (TransientTools, bool),
    (rows, is_cut): (&[Value], bool),
) {
    bind_session(handler, turn, of, tools, is_native);
    pass_as(handler, turn, of.1, (rows, is_cut)).await;
}

/// The same on the route that stands.
async fn pass_as(handler: &Handler, turn: &Turn, session: &str, (rows, is_cut): (&[Value], bool)) {
    let mut request = turn.request(0, 1_000);
    request["session_id"] = json!(session);
    request[turn.member] = json!(rows_of(session, rows));
    request["suffix_follows"] = json!(is_cut);
    source_capture_tests::pass(handler, request).await;
    settled(handler).await;
}

/// The sessions for which the store holds the digest of a call whose result they withheld, one for each such row.
fn keepers(store: &MemoryStore) -> Vec<String> {
    let select =
        "SELECT substr(mid, 66) FROM block_identities WHERE instr(session_id, char(0)) ORDER BY 1";
    let rows = store.with_conn_for_test(|conn| {
        (conn.prepare(select)?.query_map([], |row| row.get(0))?).collect()
    });
    rows.unwrap()
}

/// Whether each result of `session` is withheld, in the order of its stored rows.
fn withheld_of(store: &MemoryStore, session: &str) -> Vec<bool> {
    let rows = store.all_block_identities_for_test(session);
    let results = rows
        .values()
        .flatten()
        .filter(|block| block.kind_tag == "tool_result");
    results
        .map(|block| block.byte_fingerprint == TRANSIENT_DIGEST)
        .collect()
}

async fn delete(handler: &Handler, turn: &Turn, project: &Path, session: &str) {
    bind_session(handler, turn, (project, session), listed(&[]), false);
    let deleted = source_capture_tests::delete_session(handler, session).await;
    assert_eq!(deleted["ok"], true, "{session}");
}

/// A second session over the window of one that withheld its results, as a fork is, or over a part of it, as an edit leaves it,
/// keeps them out of every row, file, source and summary though no tool is listed any more, also once the list names tools
/// again and behind a second handler over the same store. It stores what the first session stored, also of each answer to such a
/// result, and a pass run again leaves the same rows. It rejects a daemon that
/// knows a withheld result by the rows of its own session alone, and a question by the ids of the first session's messages,
/// which an OpenCode fork does not keep.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_fork_keeps_out_what_its_first_session_withheld() {
    let first: &[&str] = &[VAULT, LEDGER];
    for whole in [pi_turn(), opencode_turn()] {
        let mut part = whole.clone();
        match whole.harness {
            "pi" => part.rows.truncate(5),
            _ => part.rows[1]["parts"].as_array_mut().unwrap().truncate(3),
        }
        for ((window, turn, results), is_native) in [("whole", &whole, 3), ("part", &part, 2)]
            .into_iter()
            .flat_map(|one| [(one, false), (one, true)])
        {
            for (lists, is_restarted) in [
                (&[&[][..]][..], false),
                (&[&[]], true),
                (&[&[], first], false),
                (&[&[], first], true),
                (&[&["other"]], true),
            ] {
                let case = format!(
                    "{}, {window}, native: {is_native}, {lists:?}, restarted: {is_restarted}",
                    turn.harness
                );
                let producer = Arc::new(ProducerState::default());
                let unlisted = keeping(listed(&[]));
                let (one, store, dir, project) =
                    handler_with_store_and_kernel(Arc::clone(&producer), unlisted).await;
                let to = (listed(first), is_native);
                pass_of(&one, &whole, (&project, "first"), to, (&whole.rows, false)).await;
                assert_eq!(keepers(&store), ["first"; 3], "{case}");
                let (handler, store) = match is_restarted {
                    true => opened_again(one, store, &producer, dir.path()).await,
                    false => (one, store),
                };
                let handler = &handler;
                let mut stored = None;
                for tools in lists {
                    bind_list(handler, turn, &project, tools, is_native);
                    for _ in 0..2 {
                        pass_over(handler, turn, &turn.rows).await;
                        let rows = (
                            store.all_block_identities_for_test(SESSION),
                            keepers(&store),
                        );
                        assert_eq!(*stored.get_or_insert_with(|| rows.clone()), rows, "{case}");
                    }
                }
                assert_eq!(withheld_of(&store, SESSION), vec![true; results], "{case}");
                let mut first = store.all_block_identities_for_test("first");
                for (mid, blocks) in store.all_block_identities_for_test(SESSION) {
                    let theirs = first
                        .remove(&mid)
                        .or_else(|| first.remove(&format!("first-{mid}")));
                    let theirs = theirs.unwrap();
                    assert!(theirs.starts_with(&blocks), "{case}: {mid}");
                    assert!(window == "part" || theirs == blocks, "{case}: {mid}");
                }
                assert!(window == "part" || first.is_empty(), "{case}: {first:?}");
                assert_eq!(keepers(&store).len(), 3 + results, "{case}");
                let folding = source_capture_tests::pass(handler, turn.request(40, 48_000)).await;
                assert_eq!(folding["history_summarizer"]["fired"], !is_native, "{case}");
                if !is_native {
                    wait_for_count(&producer.starts, 1).await;
                    wait_for_idle(&store).await;
                    let segments = store.load_history_segments(SESSION).unwrap();
                    assert!(!segments.is_empty(), "{case}");
                }
                let served = source_capture_tests::pass(handler, turn.request(41, 48_000)).await;
                settled(handler).await;
                assert_eq!(served["status"], "ok", "{case}");
                let found = found_below(dir.path(), &whole.needles());
                assert_eq!(found, BTreeSet::new(), "{case}");
                let prompts = producer.prompts.lock().unwrap().concat();
                assert_eq!(prompts.contains("output withheld"), !is_native, "{case}");
                for text in whole.results.iter().chain(&whole.beside) {
                    assert!(!prompts.contains(text), "{case}: {prompts}");
                }
            }
        }
    }
}

/// The first pass of a session that the store does not know asks what was withheld ahead of it, and no other does. One whose
/// window is cut ahead of the array's end leaves the question to the next as well, also behind a reset of the folds, until a
/// window has reached the end. So a long fork withholds a result that only its later windows show. A window without a result
/// asks nothing. The question costs the same over 5,000 more rows of the project, and a session that withholds nothing writes
/// none. It rejects a question at every pass, one at the first pass alone, and one that reads the project's rows.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_session_asks_what_was_withheld_ahead_of_it_until_it_has_seen_the_end() {
    let turn = pi_turn();
    let made =
        "WITH RECURSIVE made(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM made WHERE i < 5000)
        INSERT INTO block_identities (session_id, mid, identities)";
    // Other calls of the project, and the same call in other sessions, where its result only repeats it.
    let more = [
        "SELECT (SELECT MIN(session_id) FROM block_identities WHERE instr(session_id, char(0))),
            printf('%04x%060d:made', i * 13, 0), '[]' FROM made",
        "SELECT session_id, substr(mid, 1, 64) || ';made ' || i, '[]' FROM made,
            (SELECT * FROM block_identities WHERE instr(session_id, char(0)) AND substr(mid, 65) = ':first' LIMIT 1)",
    ];
    for is_native in [false, true] {
        let (handler, store, _dir, project) = handler_for(&turn, &[], is_native).await;
        let whole = &turn.rows[..];
        let mut costs: BTreeMap<&str, [u64; 2]> = BTreeMap::new();
        for (session, tools, windows) in [
            (
                "first",
                &[VAULT][..],
                &[(whole, false, 1), (whole, true, 0), (whole, false, 0)][..],
            ),
            (
                "begins empty",
                &[],
                &[(&whole[..1], false, 0), (whole, false, 0)],
            ),
            ("a fork", &[], &[(whole, false, 1), (whole, false, 0)]),
            (
                "a fork over more",
                &[],
                &[(whole, false, 1), (whole, false, 0)],
            ),
            (
                "a long fork",
                &[],
                &[
                    (&whole[..1], true, 0),
                    (&whole[..3], true, 1),
                    (whole, false, 1),
                    (whole, true, 0),
                    (whole, false, 0),
                ],
            ),
        ] {
            if session == "a fork over more" {
                for more in more {
                    let more = format!("{made} {more}");
                    let added = store.with_fenced_conn_for_test(|conn| conn.execute(&more, []));
                    assert_eq!(added.unwrap(), 5_000);
                }
            }
            for (at, (rows, is_cut, expected)) in windows.iter().enumerate() {
                if [("a long fork", 2), ("begins empty", 1)].contains(&(session, at)) {
                    let version = store.load(session).unwrap().row_version;
                    store.reset_session_for_recomp(session, version).unwrap();
                }
                store.start_statement_work_ledger();
                let to = (listed(tools), is_native);
                pass_of(&handler, &turn, (&project, session), to, (rows, *is_cut)).await;
                let work = store.take_statement_work();
                let asks = (work.iter()).filter(|work| work.sql.contains("json_each(?2) AS asked"));
                assert_eq!(
                    asks.count(),
                    *expected,
                    "{session}, {at}, native: {is_native}"
                );
                // Each statement over the table counts, whatever asks it.
                let on_the_table = work
                    .iter()
                    .filter(|work| work.sql.contains("block_identities"));
                let sum = on_the_table.fold([0, 0], |[rows, steps], work| {
                    [rows + work.rows, steps + work.vm_steps]
                });
                costs.entry(session).or_insert(sum);
            }
        }
        assert_eq!(
            costs["a fork"], costs["a fork over more"],
            "native: {is_native}"
        );
        let keepers = keepers(&store);
        assert!(keepers.contains(&"first".to_owned()));
        assert!(!keepers.contains(&"begins empty".to_owned()));
        // Where the harness folds, the other tool's result has no row.
        let mut withheld = withheld_of(&store, "a long fork");
        withheld.retain(|is_withheld| *is_withheld);
        assert_eq!(withheld.len(), 2, "native: {is_native}");
    }
}

/// What was withheld is one call of one tool in one project, whatever its result says. A call with the same id and another
/// tool's name is kept, and so are another call of the same tool, also one whose id begins alike, and the same call in another
/// project, where a fork withholds it. The row holds a digest of the two names and nothing else. It rejects a row that is
/// known by the call's id alone, by the tool's name alone, by a shortened id or by the result, and one name for every project.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_call_of_another_tool_or_another_project_is_kept() {
    for mut turn in [pi_turn(), opencode_turn()] {
        let is_pi = turn.harness == "pi";
        turn.rows.truncate(if is_pi { 3 } else { 2 });
        if !is_pi {
            turn.rows[1]["parts"].as_array_mut().unwrap().truncate(2);
        }
        let with = |rows: &[Value], from: &str, to: &str| -> Vec<Value> {
            let rows = json!(rows).to_string().replace(from, to);
            serde_json::from_str(&rows).unwrap()
        };
        turn.rows = with(&turn.rows, "\"c1\"", "\"c1|one\"");
        let (handler, store, dir, project) = handler_for(&turn, &[], false).await;
        let elsewhere = dir.path().join("elsewhere");
        std::fs::create_dir_all(&elsewhere).unwrap();
        let link = dir.path().join("link");
        std::os::unix::fs::symlink(&project, &link).unwrap();
        let to = (listed(&[VAULT]), false);
        pass_of(
            &handler,
            &turn,
            (&project, "first"),
            to,
            (&turn.rows, false),
        )
        .await;
        let row = "SELECT session_id || ' ' || mid || ' ' || identities FROM block_identities WHERE instr(session_id, char(0))";
        let row = store.with_conn_for_test(|conn| conn.query_row(row, [], |row| row.get(0)));
        let row: String = row.unwrap();
        let digest = |text: &str| hex(&sha2::Sha256::digest(text));
        let bound = digest(project.canonicalize().unwrap().to_str().unwrap());
        let call = digest(r#"["c1|one","vault"]"#);
        assert_eq!(
            row,
            format!("eidnara\0withheld-call:{bound} {call}:first []")
        );
        for (session, project, rows, is_withheld) in [
            ("a fork", &project, turn.rows.clone(), true),
            ("a fork through a link", &link, turn.rows.clone(), true),
            (
                "another result",
                &project,
                with(&turn.rows, "lantern", "candle"),
                true,
            ),
            (
                "another tool",
                &project,
                with(&turn.rows, "\"vault\"", "\"other\""),
                false,
            ),
            (
                "another call",
                &project,
                with(&turn.rows, "c1|one", "c1|two"),
                false,
            ),
            ("another project", &elsewhere, turn.rows.clone(), false),
        ] {
            let to = (listed(&[]), false);
            pass_of(&handler, &turn, (project, session), to, (&rows, false)).await;
            let case = format!("{}, {session}", turn.harness);
            assert_eq!(withheld_of(&store, session), [is_withheld], "{case}");
        }
    }
}

/// A part that is marked as synthetic gives its message no stored identity. Its result is withheld in a fork all the same, also
/// where a broken file stood between, and in its own session once the list is empty. Each new call of one is stored.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_withheld_result_of_a_synthetic_part_stays_withheld() {
    let mut turn = opencode_turn();
    let parts = turn.rows[1]["parts"].as_array_mut().unwrap();
    parts.remove(0);
    for part in parts {
        part["synthetic"] = json!(true);
    }
    for (session, is_broken, is_native) in [
        ("first", false, false),
        ("a fork", false, false),
        ("a fork", true, false),
        ("a fork", false, true),
    ] {
        let case = format!("{session}, {is_broken}, {is_native}");
        let (handler, store, dir, project) = handler_for(&turn, &[], is_native).await;
        let to = |tools| (tools, is_native);
        let rows = (&*turn.rows, false);
        let tools = || listed(&[VAULT, LEDGER]);
        pass_of(&handler, &turn, (&project, "first"), to(tools()), rows).await;
        if is_broken {
            let broken = TransientTools::every();
            pass_of(&handler, &turn, (&project, session), to(broken), rows).await;
        }
        pass_of(&handler, &turn, (&project, session), to(listed(&[])), rows).await;
        let found = found_below(dir.path(), &turn.needles());
        assert_eq!(found, BTreeSet::new(), "{case}");
        // The harness runs the call again under another id, and nothing else of the window changes.
        let before = keepers(&store).len();
        let mut again = turn.rows.clone();
        again[1]["parts"][0]["callID"] = json!("made-again");
        pass_of(
            &handler,
            &turn,
            (&project, "first"),
            to(tools()),
            (&again, false),
        )
        .await;
        assert_eq!(keepers(&store).len(), before + 1, "{case}");
    }
}

/// A message of OpenCode without an id is another one once its contents change. What was withheld in it is known by its call
/// then, in the fork that has seen its end and in the session itself.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_withheld_result_stays_withheld_in_a_message_that_has_no_id() {
    let mut turn = opencode_turn();
    turn.rows[1]["info"].as_object_mut().unwrap().remove("id");
    for session in ["first", "a fork"] {
        let (handler, _store, dir, project) = handler_for(&turn, &[], false).await;
        let to = (listed(&[VAULT, LEDGER]), false);
        let rows = (&*turn.rows, false);
        pass_of(&handler, &turn, (&project, "first"), to, rows).await;
        let to = (listed(&[]), false);
        pass_of(&handler, &turn, (&project, session), to, rows).await;
        let mut later = turn.rows.clone();
        later[1]["parts"][0]["text"] = json!("I count them once more.");
        pass_as(&handler, &turn, session, (&later, false)).await;
        let found = found_below(dir.path(), &turn.needles());
        assert_eq!(found, BTreeSet::new(), "{session}");
    }
}

/// What an earlier build withheld, and stored by its word alone, is kept out of a fork: once the session has had a pass of this
/// build, also one that finds nothing else to store, and where it has had none, once the store was opened. Another result of
/// the fork is kept then.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_fork_keeps_out_what_an_earlier_build_withheld() {
    for turn in [pi_turn(), opencode_turn()] {
        for (is_native, is_opened) in [(false, false), (true, false), (false, true), (true, true)] {
            let case = format!("{}, {is_native}, {is_opened}", turn.harness);
            let (handler, store, dir, project) = handler_for(&turn, &[], is_native).await;
            let rows = (&*turn.rows, false);
            for _ in 0..2 {
                let to = (listed(&[VAULT, LEDGER]), is_native);
                pass_of(&handler, &turn, (&project, "first"), to, rows).await;
            }
            forget_calls(&store);
            let (handler, _store) = match is_opened {
                true => opened_again(handler, store, &Arc::default(), dir.path()).await,
                false => {
                    pass_as(&handler, &turn, "first", rows).await;
                    (handler, store)
                }
            };
            let to = (listed(&[]), is_native);
            pass_of(&handler, &turn, (&project, "a fork"), to, rows).await;
            let found = found_below(dir.path(), &turn.needles());
            assert_eq!(found, BTreeSet::new(), "{case}");
        }
        // A result that the first session kept is kept, and so is one that it withheld for want of a readable list alone.
        for (tools, holds) in [(listed(&[VAULT]), true), (TransientTools::every(), false)] {
            let (handler, store, dir, project) = handler_for(&turn, &[], false).await;
            let rows = (&*turn.rows, false);
            pass_of(&handler, &turn, (&project, "first"), (tools, false), rows).await;
            if holds {
                forget_calls(&store);
            }
            let (handler, store) = opened_again(handler, store, &Arc::default(), dir.path()).await;
            let to = (listed(&[]), false);
            pass_of(&handler, &turn, (&project, "a fork"), to, rows).await;
            let first = withheld_of(&store, "first");
            assert!(first.contains(&true) && first.contains(&false) == holds);
            let expected: Vec<bool> = first.iter().map(|withheld| *withheld && holds).collect();
            assert_eq!(
                withheld_of(&store, "a fork"),
                expected,
                "{}, {holds}",
                turn.harness
            );
        }
    }
}

/// The rows that a session wrote of the calls it withheld stand behind a reset and go with its `session.delete`. A fork that had its
/// first pass holds rows of its own, so it and a fork of it still withhold, and so does the deleted session where it begins
/// anew. Once each of these sessions is deleted nothing of them stands, and a fork made then keeps the result, as does one of a
/// session that an earlier build withheld in. It rejects rows that nothing ends, a delete that takes another session's, and a
/// fork that holds none.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_a_fork_goes_by_ends_with_each_session_that_withheld_it() {
    let turn = pi_turn();
    let elsewhere = "INSERT INTO block_identities (session_id, mid, identities)
        SELECT MIN(session_id) || '0', MIN(mid), '[]' FROM block_identities WHERE instr(session_id, char(0))";
    for is_native in [false, true] {
        let (handler, store, _dir, project) = handler_for(&turn, &[], is_native).await;
        let passes = |session: &'static str, tools: &[&str]| {
            let to = (listed(tools), is_native);
            pass_of(
                &handler,
                &turn,
                (&project, session),
                to,
                (&turn.rows, false),
            )
        };
        passes("first", &[VAULT, LEDGER]).await;
        let version = store.load("first").unwrap().row_version;
        store.reset_session_for_recomp("first", version).unwrap();
        assert_eq!(keepers(&store), ["first"; 3], "native: {is_native}");
        // Its name ends as a row of the first session does.
        passes("fork:first", &[]).await;
        let added = store.with_fenced_conn_for_test(|conn| conn.execute(elsewhere, []));
        assert_eq!(added.unwrap(), 1);
        delete(&handler, &turn, &project, "first").await;
        assert_eq!(keepers(&store), ["fork:first"; 3], "native: {is_native}");
        passes("fork:first", &[]).await;
        passes("its fork", &[]).await;
        // The deleted session begins anew under its id.
        passes("first", &[]).await;
        for session in ["fork:first", "its fork", "first"] {
            assert_eq!(withheld_of(&store, session), [true; 3], "{session}");
            delete(&handler, &turn, &project, session).await;
        }
        assert!(keepers(&store).is_empty(), "native: {is_native}");
        passes("too late", &[]).await;
        // An earlier build stored the word alone.
        passes("earlier", &[VAULT, LEDGER]).await;
        let forget = "DELETE FROM block_identities WHERE instr(session_id, char(0))";
        let forgotten = store.with_fenced_conn_for_test(|conn| conn.execute(forget, []));
        assert_eq!(forgotten.unwrap(), 3);
        passes("its late fork", &[]).await;
        for session in ["too late", "its late fork"] {
            // Where the harness folds, a kept result has no row.
            let kept = vec![false; if is_native { 0 } else { 3 }];
            assert_eq!(
                withheld_of(&store, session),
                kept,
                "{session}, native: {is_native}"
            );
        }
    }
}

/// A result that was withheld only for want of a readable list leaves no row, so a fork behind the repair keeps it as its first
/// session does. Once a list that can be read names its tool it has one. A fork whose own list cannot be read at its first pass
/// asks all the same, so behind its repair it takes up again the other tool's result alone. It rejects a fork that withholds
/// what the repair gave back, and one that gives back what its first session withheld for good.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_an_unreadable_list_withheld_is_kept_out_of_no_fork() {
    let turn = pi_turn();
    let (handler, store, _dir, project) = handler_for(&turn, &[], false).await;
    let passes = |session: &'static str, tools: TransientTools| {
        let to = (tools, false);
        pass_of(
            &handler,
            &turn,
            (&project, session),
            to,
            (&turn.rows, false),
        )
    };
    passes("first", TransientTools::every()).await;
    assert_eq!(withheld_of(&store, "first"), [true; 3]);
    assert!(keepers(&store).is_empty());
    passes("fork ahead", listed(&[])).await;
    assert_eq!(withheld_of(&store, "fork ahead"), [false; 3]);
    passes("first", listed(&[VAULT])).await;
    assert_eq!(keepers(&store), ["first"; 2]);
    passes("fork behind", listed(&[])).await;
    passes("unread fork", TransientTools::every()).await;
    assert_eq!(withheld_of(&store, "unread fork"), [true; 3]);
    passes("unread fork", listed(&[])).await;
    for session in ["first", "fork behind", "unread fork"] {
        assert_eq!(
            withheld_of(&store, session),
            [true, false, true],
            "{session}"
        );
    }
}

/// A result whose own tool no list names is withheld in a fork too: a read of the saved copy of a listed one, over a window that
/// no longer shows whose copy it is, and the output of a script that called a listed tool. A daemon that stores the calls of
/// listed tools alone keeps both there.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_fork_keeps_out_a_result_whose_own_tool_no_list_names() {
    let script = script_turn(json!({ "calls": [{ "name": VAULT }], "complete": true }));
    for (turn, from, withheld) in [
        (copy_turn("a command that ended"), 4, &[true][..]),
        (script, 0, &[true, true]),
    ] {
        for is_native in [false, true] {
            let (handler, store, _dir, project) = handler_for(&turn, &[], is_native).await;
            let to = (listed(&[VAULT]), is_native);
            pass_of(
                &handler,
                &turn,
                (&project, "first"),
                to,
                (&turn.rows, false),
            )
            .await;
            bind_list(&handler, &turn, &project, &[], is_native);
            pass_over(&handler, &turn, &turn.rows[from..]).await;
            assert_eq!(
                withheld_of(&store, SESSION),
                withheld,
                "{from}, native: {is_native}"
            );
        }
    }
}

/// A pass that cannot ask what was withheld ahead of it is refused, since its window can hold such a result. It leaves the
/// session as unknown as it was, so the same pass behind the repair asks and withholds, and it queues nothing of the window.
/// Only a read of the stored calls fails here. It rejects a failed question that is taken for an empty answer, and a refusal
/// that leaves a state.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_pass_whose_question_fails_is_refused() {
    let turn = pi_turn();
    let (handler, store, dir, project) = handler_for(&turn, &[], true).await;
    let to = (listed(&[VAULT, LEDGER]), true);
    pass_of(
        &handler,
        &turn,
        (&project, "first"),
        to,
        (&turn.rows, false),
    )
    .await;
    bind_list(&handler, &turn, &project, &[], true);
    let beside = rusqlite::Connection::open(store_file(&dir.path().join("data"))).unwrap();
    let broken = "ALTER TABLE block_identities RENAME TO set_aside;
        CREATE VIEW block_identities AS SELECT session_id, identities, scan_version,
            CASE WHEN instr(session_id, char(0)) THEN json(mid) ELSE mid END AS mid FROM set_aside;
        CREATE TRIGGER made_pass INSTEAD OF DELETE ON block_identities BEGIN SELECT 1; END";
    beside.execute_batch(broken).unwrap();
    let asked = handler.handle_transform_for_test(test_route(7), turn.request(1, 1_000));
    assert_eq!(error_code(asked.await), "transform_failed");
    settled(&handler).await;
    assert!(!store.has_cache_state(SESSION).unwrap());
    let said = [("the answer".to_owned(), b"answer 1 word".to_vec())];
    assert_eq!(found_below(dir.path(), &said), BTreeSet::new());
    let repaired = "DROP VIEW block_identities; ALTER TABLE set_aside RENAME TO block_identities";
    beside.execute_batch(repaired).unwrap();
    pass_over(&handler, &turn, &turn.rows).await;
    assert_eq!(withheld_of(&store, SESSION), [true; 3]);
}

/// A row of Pi's that holds `parts` beside its message is a result all the same, so a fork makes no source of one that the first
/// session withheld, and none of the model's answer, which an old row holds as one text. What the person said beside it is one.
/// A cut or a walk that tells the harness by the parts leaves one of the two in.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_fork_makes_no_source_of_a_pi_result_with_parts_beside_it() {
    const ANSWER: &str = "tin sparrows mend the evening clock";
    for parts in [json!([]), json!([{ "type": "text", "text": "made" }])] {
        let mut turn = pi_turn();
        let answer = json!({ "role": "assistant", "stopReason": "stop", "timestamp": AT_MS + 9, "content": ANSWER });
        let last = turn.rows.len();
        turn.rows.push(pi_row("a9", answer));
        let (handler, _store, dir, project) = handler_for(&turn, &[], true).await;
        let to = (listed(&[VAULT, LEDGER]), true);
        pass_of(
            &handler,
            &turn,
            (&project, "first"),
            to,
            (&turn.rows, false),
        )
        .await;
        for at in [2, 4, 6, last] {
            turn.rows[at]["parts"] = parts.clone();
        }
        turn.rows[0]["message"]["content"] = json!("count the spoons");
        bind_list(&handler, &turn, &project, &[], true);
        pass_over(&handler, &turn, &turn.rows).await;
        let said = [("what she said".to_owned(), b"count the spoons".to_vec())];
        let sources = found_below(&dir.path().join("kernel/artifacts"), &said);
        assert!(!sources.is_empty(), "{parts}");
        let mut needles = turn.needles();
        needles.push(("what the model said".to_owned(), ANSWER.as_bytes().to_vec()));
        let found = found_below(dir.path(), &needles);
        assert_eq!(found, BTreeSet::new(), "{parts}");
    }
}

/// A project is the one that the route was bound to. Its link is turned ahead of the first session's pass: a fork over the
/// bound project withholds the result all the same, and a session of the project that the link names now keeps it. A daemon that
/// resolves the path anew at the commit turns the two round.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_withheld_call_stays_with_the_project_of_the_bind() {
    let turn = pi_turn();
    let (handler, store, dir, project) = handler_for(&turn, &[], false).await;
    let [link, other] = ["link", "other"].map(|name| dir.path().join(name));
    std::fs::create_dir_all(&other).unwrap();
    std::os::unix::fs::symlink(&project, &link).unwrap();
    let tools = listed(&[VAULT, LEDGER]);
    bind_session(&handler, &turn, (&link, "first"), tools, false);
    std::fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink(&other, &link).unwrap();
    pass_as(&handler, &turn, "first", (&turn.rows, false)).await;
    for (session, project, is_withheld) in [("a fork", &project, true), ("another", &other, false)]
    {
        let to = (listed(&[]), false);
        pass_of(&handler, &turn, (project, session), to, (&turn.rows, false)).await;
        assert_eq!(withheld_of(&store, session), [is_withheld; 3], "{session}");
    }
}
