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
            "vault(make coins); error; bytes=43",
            "vault; completed; bytes=39",
        ],
        results: vec![
            "error: amber lantern folds seven quiet maps",
            "copper kettle hums beside the north stair",
            "velvet orchard counts nine pale ferries",
            "granite whistle borrows a slow umbrella",
        ],
        beside: vec!["hollow comet paints the winter ladder"],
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
            "vault(make coins); completed; bytes=36",
            "mcp__made__ledger(make coins); error; bytes=41",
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
            "vault(make coins); completed; bytes=47",
            "mcp__made__ledger; error; bytes=52",
        ],
        results: vec![
            "amber lantern folds seven quiet maps",
            "copper kettle hums beside the north stair",
            "granite whistle borrows a slow umbrella",
        ],
        beside: vec!["tin sparrows mend the evening clock"],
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

    /// The SHA-256 of each result block's canonical bytes.
    fn digests(&self) -> Vec<Vec<u8>> {
        let messages = self.messages();
        let blocks = messages.iter().flat_map(|message| message.ck.content());
        blocks
            .filter(|block| matches!(block.kind(), BlockKind::ToolResult { .. }))
            .map(|block| {
                let sorted = serde_json::to_value(block).unwrap();
                sha2::Sha256::digest(serde_json::to_vec(&sorted).unwrap()).to_vec()
            })
            .collect()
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
fn each_cell(path: &Path, mut look: impl FnMut(&str, &[u8])) {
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
/// count for nothing there: its size is no function of what the row may hold. Unlisted, the longer result shows.
#[test]
fn a_divergence_behind_a_transient_result_counts_nothing_of_it() {
    let traced = |words: &str, answered: &str, tools: &TransientTools| -> String {
        let mut first = made_window(1, words);
        let said = json!({ "mid": "b1", "ordinal": 4, "ck": { "role": "assistant", "meta": { "harness_id": "b1" },
            "content": [{ "kind": { "type": "text", "text": answered } }] } });
        first.messages[3] = Arc::new(serde_json::from_value(said).unwrap());
        let later = json!({ "mid": "u2", "ordinal": 5, "ck": { "role": "user",
            "content": [{ "kind": { "type": "text", "text": "go on" } }] } });
        (first.messages).push(serde_json::from_value(later).unwrap());
        let mut second = first.clone();
        let answer = json!({ "mid": "u2", "ordinal": 5, "ck": { "role": "user",
            "content": [{ "kind": { "type": "text", "text": "go on twice" } }] } });
        let answer: IngressMessage = serde_json::from_value(answer).unwrap();
        *second.messages.last_mut().unwrap() = Arc::new(answer);
        let rows = rows_behind(&[&first, &second], tools).into_iter();
        let mut traced = rows.filter(|(cell, _)| cell == "pass_trace.first_divergence");
        traced.next_back().unwrap().1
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
        (&vault, "completed; bytes=36"),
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
    for tools in [listed(&[VAULT]), listed(&[])] {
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
    }
}

/// A session that descends from another counts its messages on from that one's, so the pass takes its window anew. The
/// new window has the list too. A pass that took it without one left the digest of the result.
#[tokio::test]
async fn a_pass_that_descends_from_another_session_keeps_nothing_of_a_listed_tool() {
    let words = "amber lantern folds seven quiet maps";
    let (target, source) = ("made-target", "made-source");
    for tools in [listed(&[VAULT]), listed(&[])] {
        let is_listed = tools.matches(VAULT);
        let (handler, store, _dir, project) =
            handler_with_store(Arc::default(), default_test_config());
        for (channel, session) in [(7, target), (8, source)] {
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
        let mut request = native_cache_request(target, window, Vec::new());
        request.tool_present = true;
        request.lineage_switched = true;
        request.descent_edge_id = 101;
        request.prior_conversation_key = source.to_owned();
        (request.prior_epoch, request.new_epoch) = (epoch, epoch + 1);
        request.constituents = vec![(source.to_owned(), target.to_owned(), epoch + 1)];
        request.compaction_observed = true;
        let request = serde_json::to_value(request).unwrap();
        let served = call_transform_request(&handler, request).await;
        assert_eq!(
            served["lineage_descent_disposition"], "descended",
            "{served}"
        );

        let identities = store.all_block_identities_for_test(target);
        let word = &identities["a1"][1].byte_fingerprint;
        assert_eq!(word == TRANSIENT_DIGEST, is_listed, "{word}");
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

/// Both adapters: a result of a listed tool is no source unit, whatever its content, and is counted once a pass, also
/// where it has several texts. The rest of its record is published. An answer that the user typed into a listed
/// `question` call stands in its result and goes with it. An image in the result of a listed tool is no refusal.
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
    // What only a unit needs is not asked of a result that is left out.
    let mut no_unit = opencode_turn();
    no_unit.rows[1]["parts"][1]["state"]["output"] = json!({ "said": "amber" });
    no_unit.rows[1]["parts"][2]["state"]["time"].take();
    let vaults = || listed(&[VAULT, "mcp__made__*"]);
    for (case, turn, tools, left_out, kept) in [
        // Two of Pi's three calls are the answers to the result ahead of them, and are counted with the results.
        ("pi", pi_turn(), vaults(), 5, (1, 0)),
        ("pi, unlisted", pi_turn(), listed(&["other"]), 0, (1, 4)),
        ("pi, an image", with_image, vaults(), 5, (1, 0)),
        ("opencode", opencode_turn(), vaults(), 3, (2, 0)),
        ("opencode, no text", no_unit, vaults(), 3, (2, 0)),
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
}

/// The failed command of a listed tool is no fact, by the name that the result has and not the one of its call, and the
/// count says so. A run of it that passes marks no earlier fact resolved, while the tool is listed. Nor does it under
/// another list, since its call stands in what was withheld as the answer to the first run. Without a list both are read as any other's.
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
        ("it fails", is_not(), &failed, 1, 1, false),
        ("it passes, listed", is_listed(), &then_passed, 2, 1, false),
        (
            "it passes, behind another list",
            is_not(),
            &then_passed,
            2,
            1,
            false,
        ),
        ("it passes", listed(&[]), &then_passed, 2, 1, true),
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
}

/// A failed command of a listed tool counts by the mark that Pi gives it, whatever its result holds: a count that asked
/// for one text of a size that a fact can have would tell of the result.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_count_of_failed_commands_is_no_function_of_their_results() {
    let text = |text: String| json!({ "type": "text", "text": text });
    let image = json!({ "type": "image", "data": "bWFkZSB1cA==", "mimeType": "image/png" });
    for (content, name) in [
        (json!([]), Some(VAULT)),
        (json!([text("error: amber".to_owned())]), Some(VAULT)),
        (json!([text("amber ".repeat(20_000))]), Some(VAULT)),
        (
            json!([text("amber".to_owned()), text("maps".to_owned())]),
            Some(VAULT),
        ),
        (json!([image]), Some(VAULT)),
        // The record names no tool.
        (json!([text("error: amber".to_owned())]), None),
    ] {
        let (handler, store, _dir, project) =
            handler_with_store_and_kernel(Arc::default(), keeping(listed(&[]))).await;
        let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", SESSION);
        bound.config = keeping(listed(&[VAULT]));
        handler.bind_route(test_route(7), bound);
        let mut request = pi_turn().request(0, 1_000);
        let rows = request["native_messages"].as_array_mut().unwrap();
        rows.truncate(3);
        rows[2]["message"]["content"] = content.clone();
        rows[2]["message"]["toolName"] = json!(name);
        source_capture_tests::pass(&handler, request).await;
        settled(&handler).await;
        let counts = counts_in_host_status(&handler).await;
        assert_eq!(counts["transient_failed_command"], 1, "{content}");
        let mut tags = store.load_tags_for_session(SESSION).unwrap().into_iter();
        assert!(tags.all(|row| row.kind != "tool_result" || row.source_bytes.is_empty()));
        assert_eq!(
            store.all_block_identities_for_test(SESSION)["r1"][0].byte_fingerprint,
            TRANSIENT_DIGEST
        );
    }
}

/// What a handoff holds of the window is charged and shown while it waits. The size of a transient result is no part of
/// that, and one past the bound keeps no other message of the window from being captured.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_handoff_is_charged_nothing_of_a_transient_result() {
    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(Arc::default(), keeping(listed(&[]))).await;
    let charged = |turn: &Turn, size: usize, tools: TransientTools| {
        let mut rows = turn.rows.clone();
        let big = json!("a".repeat(size));
        // Each place where a harness keeps something of a result.
        match turn.profile {
            SerializerProfile::Pi => {
                rows[2]["message"]["content"][0]["text"] = big.clone();
                rows[2]["message"]["details"] = json!({ "diff": big });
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
    for turn in [pi_turn(), opencode_turn()] {
        let tools = || listed(&[VAULT]);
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

/// Two routes, each opened over the user's own file as the host opens one, with two passes each. The parent reads what
/// the process writes to its log: one line a path for each route, which names the path, and nowhere a planted text or a
/// digest of one. A guard that a route's copy of the configuration shares with the next one leaves the second silent.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_log_names_each_path_once_for_a_route() {
    use std::io::{BufRead, Write};
    if std::env::var_os(LOG_CHILD).is_some() {
        let (mut handler, _store, dir, project) =
            handler_with_store_and_kernel(Arc::default(), default_test_config()).await;
        let home = dir.path().join("home");
        std::fs::create_dir_all(home.join("eidnara")).unwrap();
        let user = json!({
            "retention": { "transient_tools": [VAULT, "mcp__made__*"] },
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
            for _ in 0..2 {
                source_capture_tests::pass(&handler, pi_turn().request(0, 1_000)).await;
                settled(&handler).await;
            }
        }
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
    for (needle, bytes) in pi_turn().needles() {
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
        assert_eq!(told, 2, "{path}: {log}");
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
            { "type": "text", "text": "So it stands." },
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
    for (of, ahead, tools, has_summarizer, around) in [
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
        for tools in [tools, TransientTools::default()] {
            let is_listed = !tools.is_empty();
            let case = format!("{of}, {} ahead, {has_summarizer}, {is_listed}", ahead.len());
            let producer = Arc::new(ProducerState::default());
            let (handler, store, dir, project) =
                handler_with_store_and_kernel(Arc::clone(&producer), keeping(listed(&[]))).await;
            let mut turn = behind_a_summary(of, &text);
            let mut bound = binding_with_harness(project.to_str().unwrap(), turn.harness, SESSION);
            bound.config = keeping(tools);
            if !has_summarizer {
                bound.config.model_chain.clear();
            }
            handler.bind_route(test_route(7), bound);
            let summary = usize::from(turn.harness == "opencode");
            // OpenCode's message without an id is named by a hash.
            let name = sha256_hex(turn.rows[summary].to_string().as_bytes())[..24].to_owned();
            let mut needles: Vec<_> = RETOLD
                .iter()
                .chain([&OLDER, &THOUGHT])
                .map(|text| (text.to_string(), text.as_bytes().to_vec()))
                .collect();
            needles.push(("the name".to_owned(), name.into_bytes()));
            let messages = turn.messages();
            let blocks = messages[summary].ck.content().iter();
            let blocks: Vec<_> = blocks
                .map(|block| serde_json::to_value(block).unwrap().to_string())
                .collect();
            for whole in blocks.iter().chain([&text]) {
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
            let mut rows = Vec::new();
            for _ in 0..2 {
                let served = source_capture_tests::pass(&handler, turn.request(0, 1_000)).await;
                settled(&handler).await;
                let whole = json!(text).to_string();
                assert!(
                    served.to_string().contains(whole.trim_matches('"')),
                    "{case}: {served}"
                );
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
            let id = messages[summary].mid.as_str();
            if is_listed && of != "a summary without an id" {
                let stored = &store.all_block_identities_for_test(SESSION)[id];
                let stored = stored
                    .iter()
                    .map(|block| [&*block.kind_tag, &*block.byte_fingerprint]);
                let kinds: &[&str] = match turn.harness {
                    "pi" => &["text"],
                    _ => &["opaque", "reasoning", "text", "text"],
                };
                let words: Vec<_> = kinds.iter().map(|kind| [*kind, TRANSIENT_DIGEST]).collect();
                assert_eq!(stored.collect::<Vec<_>>(), words, "{case}");
                let tag = tags.get(&*format!("{id}#{}", blocks.len() - 1));
                let is_sized =
                    tag.is_some_and(|tag| tag.source_bytes.is_empty() && tag.token_count > 0);
                assert_eq!(is_sized, has_summarizer, "{case}: {tag:?}");
            }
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
            let has_result = ahead.iter().any(|row| row.to_string().contains(VAULT));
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
                let prompts = producer.prompts.lock().unwrap().concat();
                let sized = format!("[harness summary withheld; bytes={}]", text.len() + around);
                assert_eq!(prompts.contains(&sized), is_listed, "{case}: {prompts}");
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
    }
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

/// A session that the harness folds has no row of a transient result that stands in a message of its own: neither a tag, nor
/// an identity.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_session_that_the_harness_folds_has_no_row_of_a_transient_result() {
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
            identities.contains_key("r1"),
            has_summarizer,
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

/// Source capture withholds what a summary says. The settled result of a tool that is not listed is a source of its own, also
/// where it stands in the summary's message.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_unlisted_tools_result_in_a_summary_is_a_source_and_the_summarys_text_is_none() {
    let mut turn = behind_a_summary("a summary", RETOLD[0]);
    turn.rows[1]["parts"].as_array_mut().unwrap().push(json!({
        "type": "tool", "callID": "c7", "tool": "lathe", "state": {
            "status": "completed", "title": "", "metadata": {}, "input": {}, "output": RETOLD[1],
            "time": { "start": AT_MS + 5, "end": AT_MS + 6 } } }));
    let (handler, _store, dir) = behind_a_pass(&turn, true, &Arc::default()).await;
    let needles = RETOLD.map(|text| (text.to_owned(), text.as_bytes().to_vec()));
    let found = found_below(&dir.path().join("kernel"), &needles);
    assert!(
        found.iter().any(|found| found.ends_with(RETOLD[1])),
        "{found:#?}"
    );
    assert!(
        !found.iter().any(|found| found.ends_with(RETOLD[0])),
        "{found:#?}"
    );
    assert_eq!(published(&handler).1, 1);
}

/// OpenCode gives each message an id. Of two summaries without one that differ in what they say alone, a route with a listed
/// tool makes one name, since the name says nothing of the text, and a route without one makes two.
#[test]
fn a_summary_without_an_id_is_named_by_nothing_that_it_says() {
    let [ours, others] = [RETOLD[0], RETOLD[1]]
        .map(|text| behind_a_summary("a summary without an id", text).rows[1].take());
    let name = |row, tools| codec::opencode::message_key(row, tools).into_owned();
    let (some, none) = (listed(&[VAULT]), listed(&[]));
    assert_eq!(name(&ours, &some), name(&others, &some));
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
}

/// The class of a window asks for the list itself: without one there is no summary to withhold, whoever asks.
#[test]
fn a_window_on_a_route_without_a_list_withholds_nothing() {
    let turn = behind_a_summary("compactionSummary", RETOLD[0]);
    let dir = tempfile::tempdir().unwrap();
    let store = crate::transform::tests::store(dir.path());
    let mut request: TransformRequest = serde_json::from_value(turn.request(0, 1_000)).unwrap();
    for (tools, is_listed) in [(listed(&[]), false), (listed(&[VAULT]), true)] {
        request.transient_tools = tools;
        let found = TransientAnswers::in_window(&store, &request, &Default::default()).unwrap();
        assert_eq!(
            found.is_a_summary("eidnara:compactionSummary:c0ffee00"),
            is_listed
        );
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
/// message of the window from being captured. The row itself goes on, and the adapter refuses it as ever.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_handoff_is_charged_nothing_of_a_withheld_summary_of_pis() {
    let (handler, store, _dir, project) =
        handler_with_store_and_kernel(Arc::default(), keeping(listed(&[]))).await;
    let charged = |of: &str, size: usize, tools: TransientTools| {
        let turn = behind_a_summary(of, &"a".repeat(size));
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
            transient_answers: TransientAnswers::in_window(&store, &request, &Default::default())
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
            let whole = json!(text).to_string();
            let is_whole = served.to_string().contains(whole.trim_matches('"'));
            assert_eq!(is_whole, is_listed, "{case}: {served}");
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

/// The trace of a pass says which served block changed and how much stood ahead of it. A withheld summary counts for nothing
/// there, and a change of what it says is none. Without the list its size shows, and so does the change.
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
    assert!(!short[1].contains("compactionSummary"), "{short:?}");
    let (short, longer) = (traced("a word", false).await, traced(&long, false).await);
    assert_ne!(longer[0], short[0]);
    assert!(short[1].contains("compactionSummary"), "{short:?}");
}
