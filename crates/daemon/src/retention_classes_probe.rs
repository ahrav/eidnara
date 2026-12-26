//! Retention-class probe of the outside seat h148 (explore, system). A measurement harness that stands on
//! the seat's branch alone: it captures one made-up corpus through the daemon's own transform pass, source
//! publication and memory capture, and prints where the bytes of the sources stand and what a read of a
//! memory's cited evidence answers. Run by hand:
//! `cargo test -p daemon --all-features --lib --locked retention_classes_probe -- --ignored --nocapture`.

use super::*;
use sha2::{Digest, Sha256};

/// One made-up source of the corpus, as the probe expects to find it captured.
struct Made {
    /// `short_message`, `long_message`, `tool_output` or `file_content`.
    kind: &'static str,
    /// The Pi row id of the record that holds the source's text.
    row_id: String,
    text: String,
    /// The sentence a memory quotes, for a user message.
    quote: Option<String>,
}

const WORDS: &[&str] = &[
    "build", "cache", "deploy", "index", "lease", "route", "shard", "token", "queue", "ledger",
    "probe", "socket", "window", "digest", "commit", "branch", "review", "fixture", "daemon",
    "kernel", "source", "memory", "policy", "budget", "anchor", "scope", "render", "stream",
    "packet", "worker", "thread", "config", "status", "result", "error", "retry", "limit", "store",
    "table", "column", "value",
];

/// A deterministic word stream: the same seed gives the same text on every run and host.
struct Words(u64);

impl Words {
    fn next(&mut self) -> &'static str {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        WORDS[((self.0 >> 33) as usize) % WORDS.len()]
    }

    fn between(&mut self, low: usize, high: usize) -> usize {
        self.next();
        low + ((self.0 >> 20) as usize) % (high - low + 1)
    }

    /// Text of about `bytes` bytes in lines of about `line` bytes.
    fn text(&mut self, bytes: usize, line: usize) -> String {
        let mut text = String::with_capacity(bytes + 16);
        let mut column = 0;
        while text.len() < bytes {
            let word = self.next();
            text.push_str(word);
            column += word.len() + 1;
            if column >= line {
                text.push('\n');
                column = 0;
            } else {
                text.push(' ');
            }
        }
        text
    }
}

/// The corpus: 150 short user messages, 20 long ones, 90 tool outputs and 40 file contents, as the Pi rows of
/// one session. Sizes follow what a session produces: a typed line of 40 to 300 bytes, a pasted message of 2
/// to 6 KiB, a command's output of 0.3 to 6 KiB with every tenth of 20 to 40 KiB, a file of 3 to 30 KiB.
fn corpus() -> (Vec<Value>, Vec<Made>) {
    let mut words = Words(0x1480_0148);
    let mut rows = Vec::new();
    let mut made = Vec::new();
    let mut stamp = 1_700_000_000_000u64;
    let mut parent: Option<String> = None;
    let push = |rows: &mut Vec<Value>, id: &str, parent: &mut Option<String>, message: Value| {
        rows.push(pi_row(id, parent.as_deref(), message));
        *parent = Some(id.to_owned());
    };
    for turn in 0..170 {
        stamp += 1_000;
        let user_id = format!("h148-u{turn:03}");
        let quote = format!(
            "Rule {turn}: keep the {} {} under {} entries.",
            words.next(),
            words.next(),
            words.between(10, 9_000)
        );
        let (kind, text) = if turn % 8 == 7
            && made
                .iter()
                .filter(|m: &&Made| m.kind == "long_message")
                .count()
                < 20
        {
            let before = words.between(900, 2_800);
            let after = words.between(900, 2_800);
            let text = format!(
                "{}\n{quote}\n{}",
                words.text(before, 90),
                words.text(after, 90)
            );
            ("long_message", text)
        } else {
            let lead = words.between(0, 220);
            let text = if lead < 12 {
                quote.clone()
            } else {
                format!("{} {quote}", words.text(lead, 400).trim_end())
            };
            ("short_message", text)
        };
        push(
            &mut rows,
            &user_id,
            &mut parent,
            json!({"role":"user","content":text,"timestamp":stamp}),
        );
        made.push(Made {
            kind,
            row_id: user_id,
            text,
            quote: Some(quote),
        });
        if made
            .iter()
            .filter(|m| m.kind == "tool_output" || m.kind == "file_content")
            .count()
            >= 130
        {
            continue;
        }
        let tools = made
            .iter()
            .filter(|m| m.kind == "tool_output" || m.kind == "file_content")
            .count();
        let file = tools % 13 < 4;
        let call = format!("call-{turn:03}");
        let assistant_id = format!("h148-a{turn:03}");
        let (name, arguments) = if file {
            (
                "read",
                json!({"path": format!("src/{}_{turn}.rs", words.next())}),
            )
        } else {
            (
                "bash",
                json!({"command": format!("cargo {} --{}", words.next(), words.next())}),
            )
        };
        stamp += 100;
        let said = format!("Checking the {} of turn {turn}.", words.next());
        push(
            &mut rows,
            &assistant_id,
            &mut parent,
            json!({"role":"assistant","timestamp":stamp,"stopReason":"toolUse","usage":{},"content":[
                {"type":"text","text":said},
                {"type":"toolCall","id":call,"name":name,"arguments":arguments}]}),
        );
        made.push(Made {
            kind: "assistant_text",
            row_id: assistant_id,
            text: said,
            quote: None,
        });
        stamp += 100;
        let bytes = if file {
            words.between(3_000, 30_000)
        } else if tools % 10 == 9 {
            words.between(20_000, 40_000)
        } else {
            words.between(300, 6_000)
        };
        let text = words.text(bytes, if file { 100 } else { 72 });
        let result_id = format!("h148-t{turn:03}");
        push(
            &mut rows,
            &result_id,
            &mut parent,
            json!({"role":"toolResult","toolCallId":call,"toolName":name,"isError":false,"timestamp":stamp,
                   "content":[{"type":"text","text":text}]}),
        );
        made.push(Made {
            kind: if file { "file_content" } else { "tool_output" },
            row_id: result_id,
            text,
            quote: None,
        });
    }
    (rows, made)
}

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// Publishes the window pass after pass until a pass publishes nothing new; returns the passes run.
async fn publish_corpus(handler: &Handler, rows: &[Value]) -> usize {
    let store = kernel_store(handler);
    let mut passes = 0;
    let mut last = usize::MAX;
    loop {
        passes += 1;
        pass(handler, pi_request(rows, &format!("base-{passes}"))).await;
        settle(handler).await;
        let now = live(&store, OccurrenceClass::Messages).len()
            + live(&store, OccurrenceClass::RawToolSpans).len();
        if now == last {
            return passes;
        }
        last = now;
        assert!(passes < 400, "the corpus never settled");
    }
}

/// Queues the user messages for memory capture in leases of eight and answers each with one memory a
/// message, quoting the message's rule; returns how many submissions were processed.
async fn capture_memories(
    handler: &Handler,
    made: &[Made],
    range: std::ops::Range<usize>,
) -> usize {
    let users: Vec<&Made> = made.iter().filter(|m| m.quote.is_some()).collect();
    let mut processed = 0;
    for chunk in users[range].chunks(8) {
        let messages: Vec<(&str, &str)> = chunk
            .iter()
            .map(|m| (m.row_id.as_str(), m.text.as_str()))
            .collect();
        let quotes: Vec<&str> = chunk.iter().map(|m| m.quote.as_deref().unwrap()).collect();
        let state = capture_quotes(handler, &messages, &quotes).await;
        assert_eq!(state, "processed", "a capture lease was not processed");
        processed += 1;
    }
    processed
}

/// Bytes and files under `root`, by the first two path components.
fn disk(root: &Path) -> BTreeMap<String, (u64, u64)> {
    fn walk(dir: &Path, root: &Path, into: &mut BTreeMap<String, (u64, u64)>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(meta) = std::fs::symlink_metadata(&path) else {
                continue;
            };
            if meta.is_dir() {
                walk(&path, root, into);
            } else if meta.is_file() {
                let relative = path.strip_prefix(root).unwrap();
                let mut parts = relative
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy().into_owned());
                let first = parts.next().unwrap_or_default();
                let second = parts.next().unwrap_or_default();
                let key = if first == "project" {
                    first
                } else if second == "objects" || parts.next().is_some() {
                    format!("{first}/{second}/**")
                } else {
                    format!("{first}/{second}")
                };
                let slot = into.entry(key).or_default();
                slot.0 += meta.len();
                slot.1 += 1;
            }
        }
    }
    let mut into = BTreeMap::new();
    walk(root, root, &mut into);
    into
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap().flatten() {
        let path = entry.path();
        let target = to.join(entry.file_name());
        let meta = std::fs::symlink_metadata(&path).unwrap();
        if meta.is_dir() {
            copy_tree(&path, &target);
        } else if meta.is_file() {
            std::fs::copy(&path, &target).unwrap();
        }
    }
}

/// The live descriptors of the two captured classes by the corpus kind their bytes belong to:
/// descriptors, the bytes their evidence rows record, and the distinct digests behind them.
fn sources_by_kind(store: &KernelStore, made: &[Made]) -> BTreeMap<String, (u64, u64, u64)> {
    let kinds: BTreeMap<String, &'static str> = made
        .iter()
        .map(|m| (sha256_hex(m.text.as_bytes()), m.kind))
        .collect();
    let mut seen = std::collections::BTreeSet::new();
    let mut by_kind: BTreeMap<String, (u64, u64, u64)> = BTreeMap::new();
    for class in [OccurrenceClass::Messages, OccurrenceClass::RawToolSpans] {
        for row in live(store, class) {
            let kind = kinds
                .get(&row.detail.artifact_digest)
                .copied()
                .unwrap_or("other");
            let slot = by_kind
                .entry(format!("{}/{kind}", class.code()))
                .or_default();
            slot.0 += 1;
            slot.1 += row.byte_length;
            if seen.insert(row.detail.artifact_digest.clone()) {
                slot.2 += 1;
            }
        }
    }
    by_kind
}

/// What a read of each memory's cited evidence answers through `read_artifact`, the call the MemoryReviewer's
/// readers make: counts of citation reasons, cited memories, evidence ids, rows still live, reads that
/// returned bytes, bytes that hash to the cited digest, bytes that hold the memory's quote, bytes equal to the
/// message as it was sent, and each refusal kind.
fn read_evidence(store: &KernelStore, dir: &Path, made: &[Made]) -> Value {
    let db = kernel_db(dir);
    let decisions = captured_decisions(dir);
    let by_row: BTreeMap<&str, &Made> = made.iter().map(|m| (m.row_id.as_str(), m)).collect();
    let mut counts: BTreeMap<String, u64> = BTreeMap::new();
    let mut add = |name: &str, amount: u64| *counts.entry(name.to_owned()).or_default() += amount;
    for (message, decision) in &decisions {
        add(
            &format!(
                "citation:{}",
                decision.rationale["citation"].as_str().unwrap_or("none")
            ),
            1,
        );
        if decision.events.is_empty() {
            continue;
        }
        add("memories_citing", 1);
        let source = by_row[message.as_str()];
        // What the memory keeps of its source by itself: the quotation in its own rationale.
        let kept = decision.rationale["quote"].as_str().unwrap_or_default();
        add("memory_quote_bytes", kept.len() as u64);
        add("cited_source_bytes", source.text.len() as u64);
        if kept == source.text {
            add("memory_quote_is_the_whole_source", 1);
        }
        for (_, evidence_id) in &decision.events {
            let evidence_id = evidence_id.clone().unwrap();
            add("evidence_ids", 1);
            let (digest, live, length): (String, bool, i64) = db
                .query_row(
                    "SELECT artifact_digest,invalidated_commit_seq IS NULL,byte_length FROM evidence_meta WHERE evidence_id=?1",
                    [&evidence_id],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )
                .unwrap();
            if live {
                add("rows_live", 1);
            }
            if digest == sha256_hex(source.text.as_bytes()) && length == source.text.len() as i64 {
                add("row_digest_and_length_match_the_message", 1);
            }
            match store.read_artifact(&ArtifactHandle {
                digest: digest.clone(),
                evidence_id,
            }) {
                Ok(bytes) => {
                    add("reads_with_bytes", 1);
                    if sha256_hex(&bytes) == digest {
                        add("bytes_hash_to_digest", 1);
                    }
                    let text = String::from_utf8_lossy(&bytes);
                    if text.contains(source.quote.as_deref().unwrap()) {
                        add("bytes_hold_the_quote", 1);
                    }
                    if bytes == source.text.as_bytes() {
                        add("bytes_equal_the_message", 1);
                    }
                }
                Err(error) => add(&format!("refused:{:?}", error.kind()), 1),
            }
        }
    }
    json!(counts)
}

fn print_state(label: &str, handler: &Handler, dir: &Path, made: &[Made]) {
    let store = kernel_store(handler);
    println!("H148 [{label}] disk (bytes, files) by place under the data root:");
    for (place, (bytes, files)) in disk(dir) {
        println!("H148 [{label}]   {place:<34} {bytes:>10} {files:>6}");
    }
    println!(
        "H148 [{label}] live descriptors by class/kind (descriptors, evidence bytes, distinct digests):"
    );
    for (kind, (rows, bytes, digests)) in sources_by_kind(&store, made) {
        println!("H148 [{label}]   {kind:<34} {rows:>6} {bytes:>10} {digests:>6}");
    }
    println!(
        "H148 [{label}] evidence read: {}",
        read_evidence(&store, dir, made)
    );
}

/// The baseline of the three classes: every source kept whole, as the default branch keeps it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "measurement"]
async fn retention_classes_probe() {
    let (handler, dir, project) = capture_handler(citing_config(true), true).await;
    crate::memory_capture::head_fixtures::repository(&project, 1);
    let (rows, made) = corpus();
    snapshot(dir.path(), "empty");
    for kind in [
        "short_message",
        "long_message",
        "assistant_text",
        "tool_output",
        "file_content",
    ] {
        let of_kind: Vec<&Made> = made.iter().filter(|m| m.kind == kind).collect();
        let bytes: usize = of_kind.iter().map(|m| m.text.len()).sum();
        let largest = of_kind.iter().map(|m| m.text.len()).max().unwrap_or(0);
        let smallest = of_kind.iter().map(|m| m.text.len()).min().unwrap_or(0);
        println!(
            "H148 corpus {kind:<15} sources {:>4} bytes {bytes:>9} smallest {smallest:>6} largest {largest:>6}",
            of_kind.len()
        );
    }
    bind_pi(&handler, &project, capture_config(true));
    let started = Instant::now();
    let passes = publish_corpus(&handler, &rows).await;
    println!(
        "H148 published in {passes} passes, {} ms; capture report {}",
        started.elapsed().as_millis(),
        report(&handler)
    );
    let store = kernel_store(&handler);
    steady(&store);
    print_state("sources-only", &handler, dir.path(), &made);
    snapshot(dir.path(), "sources");
    bind_pi(&handler, &project, citing_config(true));
    let users = made.iter().filter(|m| m.quote.is_some()).count();
    let leases = capture_memories(&handler, &made, 0..users).await;
    println!("H148 memory capture: {leases} leases processed");
    steady(&store);
    print_state("whole", &handler, dir.path(), &made);
    snapshot(dir.path(), "whole");
    println!(
        "H148 [whole] sources a reader with the bytes in hand confirms against the row: {} of {}",
        verified_with_bytes_in_hand(&store, &source_evidence(&store), &made),
        made.len()
    );
    println!(
        "H148 [whole] a causality record that names a kept source as its exact-retained evidence: {}",
        causality_over(&store, dir.path())
    );
    println!("H148 [whole] search reader: {}", hold_and_export(&store));
    println!(
        "H148 [whole] {}",
        backup_and_restore(&store, dir.path(), "whole")
    );
}

/// A corpus captured and kept whole: the handler, its data root, the project, the window and the sources.
struct Whole {
    handler: Handler,
    dir: tempfile::TempDir,
    project: PathBuf,
    rows: Vec<Value>,
    made: Vec<Made>,
}

/// Captures the corpus as [`retention_classes_probe`] does and leaves the last `held_back` user messages out
/// of memory capture, for a capture a scenario runs later.
async fn build_whole(held_back: usize) -> Whole {
    let (handler, dir, project) = capture_handler(citing_config(true), true).await;
    crate::memory_capture::head_fixtures::repository(&project, 1);
    let (rows, made) = corpus();
    bind_pi(&handler, &project, capture_config(true));
    publish_corpus(&handler, &rows).await;
    bind_pi(&handler, &project, citing_config(true));
    let users = made.iter().filter(|m| m.quote.is_some()).count();
    capture_memories(&handler, &made, 0..users - held_back).await;
    Whole {
        handler,
        dir,
        project,
        rows,
        made,
    }
}

fn probe_intent(operation: &str, key: &str) -> kernel::CommitIntent {
    kernel::CommitIntent {
        producer: "h148-probe".to_owned(),
        operation_key: format!("{operation}:{key}"),
        request_digest: sha256_hex(format!("{operation}:{key}").as_bytes()),
        actor: "h148".to_owned(),
        cause: operation.to_owned(),
    }
}

/// The evidence id, digest and byte length behind every live descriptor of the two captured classes.
fn source_evidence(store: &KernelStore) -> Vec<(String, String, u64)> {
    [OccurrenceClass::Messages, OccurrenceClass::RawToolSpans]
        .into_iter()
        .flat_map(|class| live(store, class))
        .map(|row| {
            (
                row.detail.evidence_id,
                row.detail.artifact_digest,
                row.byte_length,
            )
        })
        .collect()
}

const CONSUMER: &str = "h148-search";

/// What the search projection's reader meets: a hold over every live descriptor's evidence, then the export
/// of each descriptor's exact text in pages. Returns one line; the hold is released behind it.
fn hold_and_export(store: &KernelStore) -> String {
    use std::num::{NonZeroU64, NonZeroUsize};
    let _ = store.commit(probe_intent("consumer", CONSUMER), |envelope| {
        envelope.register_outbox_consumer(CONSUMER, now_ms())?;
        Ok(String::new())
    });
    let binding = kernel::SourceHoldBinding {
        consumer_id: CONSUMER.to_owned(),
        lease_epoch: store.lease_epoch(),
        source_policy_version: "h148-policy".to_owned(),
    };
    let hold = match store.capture_source_hold(
        &binding,
        kernel::SourceHoldBounds {
            max_descriptor_rows: NonZeroUsize::new(8_192).unwrap(),
            admission: kernel::SourceHoldAdmission {
                max_references: NonZeroUsize::new(8_192).unwrap(),
                max_encoded_bytes: NonZeroU64::new(64 << 20).unwrap(),
            },
            expiry_ms: NonZeroU64::new(86_400_000).unwrap(),
        },
    ) {
        Ok(hold) => hold,
        Err(error) => return format!("hold refused: {error:?}"),
    };
    let bounds = kernel::SourcePageBounds {
        max_rows: NonZeroUsize::new(64).unwrap(),
        max_encoded_bytes: NonZeroU64::new(8 << 20).unwrap(),
        max_decoded_bytes: NonZeroU64::new(8 << 20).unwrap(),
        max_row_bytes: NonZeroU64::new(128 << 10).unwrap(),
    };
    let (mut rows, mut text, mut pages, mut cursor) = (0usize, 0usize, 0usize, None);
    let outcome = loop {
        match store.export_source_page(
            &binding,
            &hold.hold_id,
            hold.captured_at,
            kernel::ExportWindow::Snapshot,
            cursor.as_ref(),
            bounds,
        ) {
            Ok(page) => {
                pages += 1;
                rows += page.rows.len();
                text += page
                    .rows
                    .iter()
                    .filter_map(|row| row.text.as_ref())
                    .map(String::len)
                    .sum::<usize>();
                match page.next {
                    Some(next) => cursor = Some(next),
                    None => break "the export ended".to_owned(),
                }
            }
            Err(kernel::SourceExportError::BytesUnavailable { kind, .. }) => {
                break format!("a page failed: BytesUnavailable({kind:?})");
            }
            Err(error) => break format!("a page failed: {error:?}"),
        }
    };
    let status = match store.source_hold_status(&binding, &hold.hold_id, now_ms()) {
        Ok(_) => "valid".to_owned(),
        Err(error) => format!("{error:?}"),
    };
    let released = store.release_source_hold(&binding, &hold.hold_id, now_ms());
    format!(
        "hold over {} evidence rows, {} bytes, its status check: {status}; {pages} pages, {rows} rows, {text} bytes of text exported; {outcome}; hold released {}",
        hold.references,
        hold.encoded_bytes,
        released.is_ok()
    )
}

/// A backup whose pin lasts a day, then a restore of that backup; one line. The pin is released behind it.
fn backup_and_restore(store: &KernelStore, dir: &Path, label: &str) -> String {
    let backups = dir.join(format!("backups-{label}"));
    std::fs::create_dir_all(&backups).unwrap();
    std::fs::set_permissions(
        &backups,
        <std::fs::Permissions as std::os::unix::fs::PermissionsExt>::from_mode(0o700),
    )
    .unwrap();
    let started = Instant::now();
    let backup = match store.backup(kernel::BackupRequest {
        destination_directory: backups,
        deadline: Instant::now() + Duration::from_secs(120),
        capture_pin_expires_at: Some(now_ms() + 86_400_000),
    }) {
        Ok(backup) => backup,
        Err(error) => return format!("backup refused: {error:?}"),
    };
    let backup_ms = started.elapsed().as_millis();
    let size = std::fs::metadata(&backup.destination_path)
        .map(|meta| meta.len())
        .unwrap_or(0);
    let restore = store.restore(&backup.destination_path);
    if let Some(pin) = &backup.capture_pin_id {
        let _ = store.release_capture_pin(pin, now_ms());
    }
    format!(
        "backup of {size} bytes at commit {} lists {} live evidence rows ({backup_ms} ms); restore of it: {restore:?}",
        backup.captured_commit_seq,
        backup.evidence_refs.len()
    )
}

/// How a reader that brings a source's bytes from where the source stands checks them against the store's
/// row: the row answers the length for the evidence and digest pair, and the digest is the bytes' SHA-256.
/// Returns how many of the corpus's sources the row confirms.
fn verified_with_bytes_in_hand(
    store: &KernelStore,
    evidence: &[(String, String, u64)],
    made: &[Made],
) -> usize {
    let by_digest: BTreeMap<&str, &str> = evidence
        .iter()
        .map(|(id, digest, _)| (digest.as_str(), id.as_str()))
        .collect();
    made.iter()
        .filter(|source| {
            let digest = sha256_hex(source.text.as_bytes());
            by_digest.get(digest.as_str()).is_some_and(|evidence_id| {
                store
                    .artifact_byte_length(&ArtifactHandle {
                        digest: digest.clone(),
                        evidence_id: (*evidence_id).to_owned(),
                    })
                    .ok()
                    .flatten()
                    == Some(source.text.len() as u64)
            })
        })
        .count()
}

/// Appends to the window a user message and a tool result whose texts equal those of two captured sources.
fn window_with_equal_bytes(rows: &[Value], made: &[Made]) -> Vec<Value> {
    let message = made.iter().find(|m| m.kind == "short_message").unwrap();
    let output = made.iter().find(|m| m.kind == "tool_output").unwrap();
    let mut window = rows.to_vec();
    let last = rows.last().unwrap()["id"].as_str().unwrap().to_owned();
    let stamp = 1_700_000_900_000u64;
    window.push(pi_row(
        "h148-dup-u",
        Some(&last),
        json!({"role":"user","content":message.text,"timestamp":stamp}),
    ));
    window.push(pi_row(
        "h148-dup-a",
        Some("h148-dup-u"),
        json!({"role":"assistant","timestamp":stamp + 100,"stopReason":"toolUse","usage":{},"content":[
            {"type":"text","text":"Checking the same output again."},
            {"type":"toolCall","id":"call-dup","name":"bash","arguments":{"command":"cargo again"}}]}),
    ));
    window.push(pi_row(
        "h148-dup-t",
        Some("h148-dup-a"),
        json!({"role":"toolResult","toolCallId":"call-dup","toolName":"bash","isError":false,"timestamp":stamp + 200,
               "content":[{"type":"text","text":output.text}]}),
    ));
    window
}

/// Publishes `window` and says what became of the two equal-bytes units: whether each has a live descriptor
/// and what a read of its evidence answers.
async fn publish_equal_bytes(handler: &Handler, window: &[Value], label: &str) {
    let store = kernel_store(handler);
    let before = source_evidence(&store).len();
    for pass_number in 0..3 {
        pass(handler, pi_request(window, &format!("dup-{pass_number}"))).await;
        settle(handler).await;
    }
    let after = source_evidence(&store).len();
    println!(
        "H148 [{label}] equal bytes under a new identity: live descriptors {before} -> {after}"
    );
    for class in [OccurrenceClass::Messages, OccurrenceClass::RawToolSpans] {
        for row in live(&store, class) {
            let named = identity_of(&row).iter().any(|(_, value)| {
                *value == "h148-dup-u" || *value == "h148-dup-a" || *value == "call-dup"
            });
            if !named {
                continue;
            }
            let read = store
                .read_artifact(&ArtifactHandle {
                    digest: row.detail.artifact_digest.clone(),
                    evidence_id: row.detail.evidence_id.clone(),
                })
                .map(|bytes| bytes.len())
                .map_err(|error| error.kind());
            println!(
                "H148 [{label}]   new {} descriptor of {} bytes: read of its evidence {read:?}",
                class.code(),
                row.byte_length
            );
        }
    }
    let report = report(handler);
    println!(
        "H148 [{label}]   capture report: units_published {} units_refused_terminal {} kernel_error {}",
        report["units_published"], report["units_refused_terminal"], report["kernel_error"]
    );
}

fn purge_request(evidence_id: &str) -> kernel::ArtifactDeletionRequest {
    kernel::ArtifactDeletionRequest {
        intent: probe_intent("purge", evidence_id),
        identity: kernel::ArtifactDeletionIdentity::EvidenceId(evidence_id.to_owned()),
        kind: kernel::ArtifactDeletionKind::Purge,
        operator_id: Some("h148".to_owned()),
        target_locator: Some("probe://retention-classes".to_owned()),
        reason: Some("a transient source ends".to_owned()),
        deleted_at: now_ms(),
    }
}

const DAY_MS: i64 = 86_400_000;

/// The class "a reference alone": every source's bytes released behind its memory, the rows kept. The
/// variable `H148_RELEASE_BATCH` sets how many rows one release commit takes (64 where it is unset).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "measurement"]
async fn retention_reference_probe() {
    let Whole {
        handler,
        dir,
        project,
        rows,
        made,
    } = build_whole(8).await;
    let store = kernel_store(&handler);
    let evidence = source_evidence(&store);
    let batch: usize = std::env::var("H148_RELEASE_BATCH")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(64);

    let started = Instant::now();
    let (mut released, mut freed, mut commits) = (0usize, 0u64, 0usize);
    for chunk in evidence.chunks(batch) {
        let ids: Vec<&str> = chunk.iter().map(|(id, _, _)| id.as_str()).collect();
        let done = store
            .release_artifact_bytes(probe_intent("release", ids[0]), &ids)
            .unwrap();
        commits += 1;
        released += done.len();
        freed += done.iter().map(|row| row.bytes_freed).sum::<u64>();
    }
    println!(
        "H148 [reference] released {released} evidence rows in {commits} commits of at most {batch}, {freed} object bytes freed, in {} ms",
        started.elapsed().as_millis()
    );
    println!(
        "H148 [reference] evidence read behind the release: {}",
        read_evidence(&store, dir.path(), &made)
    );

    // A memory written over a source that is a reference alone.
    let users = made.iter().filter(|m| m.quote.is_some()).count();
    capture_memories(&handler, &made, users - 8..users).await;
    steady(&store);
    print_state("reference", &handler, dir.path(), &made);
    snapshot(dir.path(), "reference");
    println!(
        "H148 [reference] sources a reader with the bytes in hand confirms against the row: {} of {}",
        verified_with_bytes_in_hand(&store, &evidence, &made),
        made.len()
    );

    bind_pi(&handler, &project, capture_config(true));
    publish_equal_bytes(
        &handler,
        &window_with_equal_bytes(&rows, &made),
        "reference",
    )
    .await;
    println!(
        "H148 [reference] after equal bytes came back: {}",
        read_evidence(&store, dir.path(), &made)
    );
    println!(
        "H148 [reference] a causality record that names a released source as its exact-retained evidence: {}",
        causality_over(&store, dir.path())
    );
    println!(
        "H148 [reference] search reader: {}",
        hold_and_export(&store)
    );
    let expiry = expire_all(&store, now_ms() + 31 * DAY_MS);
    println!(
        "H148 [reference] expiry sweep 31 days on: {} calls, retired {} retained {}",
        expiry.0, expiry.1, expiry.2
    );
    // The collection 15 days behind the sweep: the objects that equal bytes brought back stand under a
    // digest that a reference row still names.
    steady(&store);
    let gc = store
        .run_staging_maintenance(now_ms() + 46 * DAY_MS)
        .unwrap()
        .artifact_gc;
    let left = disk(dir.path())
        .get("kernel/artifacts/**")
        .copied()
        .unwrap_or_default();
    println!(
        "H148 [reference] collection 15 days behind the sweep: {gc:?}; objects left: {} bytes in {} files; the usage count latched against the walk: {}",
        left.0,
        left.1,
        store.artifact_ingestion_fail_closed()
    );
    let target = made.iter().find(|m| m.kind == "file_content").unwrap();
    let target_digest = sha256_hex(target.text.as_bytes());
    let (target_evidence, _, _) = evidence
        .iter()
        .find(|(_, digest, _)| *digest == target_digest)
        .unwrap();
    let purge = store
        .delete_artifact(purge_request(target_evidence))
        .map(|done| done.affected_object_ids.len())
        .map_err(|error| error.kind());
    let after_purge = store
        .read_artifact(&ArtifactHandle {
            digest: target_digest.clone(),
            evidence_id: target_evidence.clone(),
        })
        .map(|bytes| bytes.len())
        .map_err(|error| error.kind());
    println!(
        "H148 [reference] purge of one released source: {purge:?} objects affected; a read behind it: {after_purge:?}"
    );
    println!(
        "H148 [reference] {}",
        backup_and_restore(&store, dir.path(), "after")
    );

    // A backup's pin holds the bytes of the rows it lists against a release.
    let backups = dir.path().join("backups-pin");
    std::fs::create_dir_all(&backups).unwrap();
    std::fs::set_permissions(
        &backups,
        <std::fs::Permissions as std::os::unix::fs::PermissionsExt>::from_mode(0o700),
    )
    .unwrap();
    let pinned = store
        .backup(kernel::BackupRequest {
            destination_directory: backups,
            deadline: Instant::now() + Duration::from_secs(120),
            capture_pin_expires_at: Some(now_ms() + DAY_MS),
        })
        .unwrap();
    let under_pin = store
        .release_artifact_bytes(
            probe_intent("release-under-pin", &evidence[0].0),
            &[evidence[0].0.as_str()],
        )
        .map_err(|error| error.kind());
    println!("H148 [reference] release of a row under a backup's live pin: {under_pin:?}");
    store
        .release_capture_pin(pinned.capture_pin_id.as_deref().unwrap(), now_ms())
        .unwrap();
    steady(&store);
    print_state("reference-end", &handler, dir.path(), &made);
    snapshot(dir.path(), "reference-end");
    drop(store);
    drop(handler);
    let reopened = reopen_kernel_after_restart(&dir.path().join("kernel")).await;
    let maintenance = reopened
        .run_staging_maintenance(now_ms())
        .map(|done| done.artifact_gc);
    println!(
        "H148 [reference] reopened; maintenance: {maintenance:?}; the usage count latched against the walk: {}",
        reopened.artifact_ingestion_fail_closed()
    );
}

/// The class "transient", as far as the default branch's own calls reach it: the expiry sweep and the
/// collection behind it end the sources no memory cites, and a purge is the one call that ends a cited one.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "measurement"]
async fn retention_transient_probe() {
    let Whole {
        handler,
        dir,
        project,
        rows,
        made,
    } = build_whole(0).await;
    let store = kernel_store(&handler);
    let evidence = source_evidence(&store);
    println!("H148 [whole] search reader: {}", hold_and_export(&store));

    // What a prune does today: the sweep 31 days on, then the collection 15 days behind it.
    let later = now_ms() + 31 * DAY_MS;
    let expiry = expire_all(&store, later);
    println!(
        "H148 [expired] expiry sweep 31 days on: {} calls, retired {} retained {}",
        expiry.0, expiry.1, expiry.2
    );
    let gc = store
        .run_staging_maintenance(later + 15 * DAY_MS)
        .unwrap()
        .artifact_gc;
    println!("H148 [expired] collection with the search consumer behind: {gc:?}");
    let tip = store.tip().unwrap();
    let acknowledged = store.acknowledge_outbox(CONSUMER, tip, now_ms());
    let pruned = store.prune_outbox().map(|done| format!("{done:?}"));
    let gc = store
        .run_staging_maintenance(later + 15 * DAY_MS)
        .unwrap()
        .artifact_gc;
    println!(
        "H148 [expired] consumer acknowledged at {tip}: {acknowledged:?}; outbox prune {pruned:?}; collection: {gc:?}"
    );
    steady(&store);
    print_state("expired", &handler, dir.path(), &made);
    snapshot(dir.path(), "expired");
    println!(
        "H148 [expired] sources a reader with the bytes in hand confirms against the row: {} of {}",
        verified_with_bytes_in_hand(&store, &evidence, &made),
        made.len()
    );

    // A cited source ends by a purge alone: the sweep kept it, and its retirement is refused.
    let cited: Vec<&(String, String, u64)> = {
        let decisions = captured_decisions(dir.path());
        let ids: std::collections::BTreeSet<String> = decisions
            .values()
            .flat_map(|d| d.events.iter().filter_map(|(_, id)| id.clone()))
            .collect();
        evidence
            .iter()
            .filter(|(id, _, _)| ids.contains(id))
            .collect()
    };
    let started = Instant::now();
    let mut outcomes: BTreeMap<String, u64> = BTreeMap::new();
    for (evidence_id, _, _) in &cited {
        let outcome = match store.delete_artifact(purge_request(evidence_id)) {
            Ok(_) => "purged".to_owned(),
            Err(error) => format!("{:?}", error.kind()),
        };
        *outcomes.entry(outcome).or_default() += 1;
    }
    println!(
        "H148 [transient] purge of {} cited sources in {} ms: {outcomes:?}",
        cited.len(),
        started.elapsed().as_millis()
    );
    steady(&store);
    print_state("transient", &handler, dir.path(), &made);
    snapshot(dir.path(), "transient");
    println!(
        "H148 [transient] sources a reader with the bytes in hand confirms against the row: {} of {}",
        verified_with_bytes_in_hand(&store, &evidence, &made),
        made.len()
    );
    bind_pi(&handler, &project, capture_config(true));
    publish_equal_bytes(
        &handler,
        &window_with_equal_bytes(&rows, &made),
        "transient",
    )
    .await;
    println!(
        "H148 [transient] search reader: {}",
        hold_and_export(&store)
    );
    println!(
        "H148 [transient] {}",
        backup_and_restore(&store, dir.path(), "after")
    );
}

/// Runs the harness-capture expiry sweep at `at` until a call finds nothing; returns the calls made and the
/// captures retired and retained. One call ends at most a page of captures.
fn expire_all(store: &KernelStore, at: i64) -> (usize, usize, usize) {
    let (mut calls, mut retired, mut retained) = (0, 0, 0);
    loop {
        let sweep = store.expire_harness_captures(at).unwrap();
        calls += 1;
        if sweep.retired + sweep.retained == 0 {
            return (calls, retired, retained);
        }
        retired += sweep.retired;
        retained += sweep.retained;
        assert!(calls < 1_000, "the expiry sweep never ended");
    }
}

/// Copies the data root to `$H148_OUT/<name>` where the variable is set.
fn snapshot(dir: &Path, name: &str) {
    if let Ok(out) = std::env::var("H148_OUT") {
        copy_tree(dir, &Path::new(&out).join(name));
    }
}

/// Brings the store to the state a caught-up search consumer leaves: the probe's consumer registered,
/// acknowledged at the tip, and the outbox pruned behind it.
fn steady(store: &KernelStore) {
    let _ = store.commit(probe_intent("consumer", CONSUMER), |envelope| {
        envelope.register_outbox_consumer(CONSUMER, now_ms())?;
        Ok(String::new())
    });
    let tip = store.tip().unwrap();
    store.acknowledge_outbox(CONSUMER, tip, now_ms()).unwrap();
    store.prune_outbox().unwrap();
}

/// What the store keeps where source capture is off, as it is by default: each memory, and of its source
/// the words the memory quotes.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "measurement"]
async fn retention_uncaptured_probe() {
    let (handler, dir, project) = capture_handler(citing_config(false), true).await;
    crate::memory_capture::head_fixtures::repository(&project, 1);
    let (_, made) = corpus();
    bind_pi(&handler, &project, citing_config(false));
    let users = made.iter().filter(|m| m.quote.is_some()).count();
    capture_memories(&handler, &made, 0..users).await;
    let store = kernel_store(&handler);
    steady(&store);
    print_state("uncaptured", &handler, dir.path(), &made);
    let decisions = captured_decisions(dir.path());
    let kept: usize = decisions
        .values()
        .map(|decision| {
            decision.rationale["quote"]
                .as_str()
                .unwrap_or_default()
                .len()
        })
        .sum();
    println!(
        "H148 [uncaptured] {} memories keep {kept} bytes of quotation in their own rationale",
        decisions.len()
    );
    snapshot(dir.path(), "uncaptured");
}

/// Runs the corpus's session through the fold: the window grows by 30 rows a step at 90 percent of the
/// context limit, and each step passes until a pass fires no summary. The summarizer's model is the test
/// producer, which answers each prompt with one segment over the prompt's own range. Prints what the fold
/// left in the memory store and copies the data root as `name`.
async fn fold_corpus(memory_enabled: bool, name: &str) {
    let mut config = capture_config(false);
    config.model_chain = default_test_config().model_chain;
    config.memory_enabled = memory_enabled;
    let (handler, dir, project) = capture_handler(config.clone(), true).await;
    bind_pi(&handler, &project, config);
    let store = handler.store().unwrap();
    let (rows, made) = corpus();
    snapshot(dir.path(), &format!("{name}-empty"));
    let (mut passes, mut fires, mut end) = (0usize, 0usize, 0usize);
    while end < rows.len() {
        end = (end + 30).min(rows.len());
        loop {
            passes += 1;
            let window = &rows[..end];
            let decoded = codec::pi::decode_pi_rows(
                &window.iter().cloned().map(Arc::new).collect::<Vec<_>>(),
            )
            .unwrap();
            let mut request = request_with_usage(decoded.messages, 180_000, 200_000);
            request["serializer_profile"] = json!("pi");
            request["native_messages"] = json!(window);
            request["base_revision"] = json!(format!("fold-{passes}"));
            let response = pass(&handler, request).await;
            let fired = response["history_summarizer"]["fired"] == true;
            wait_for_idle(&store).await;
            if !fired {
                break;
            }
            fires += 1;
            assert!(passes < 4_000, "the fold never settled");
        }
    }
    let segments = store.load_history_segments(SESSION).unwrap();
    let covered = segments
        .iter()
        .map(|segment| segment.end_message)
        .max()
        .unwrap_or(0);
    let summary_bytes: usize = segments
        .iter()
        .map(|segment| {
            segment.title.len()
                + segment.content.len()
                + [&segment.p1, &segment.p2, &segment.p3, &segment.p4]
                    .into_iter()
                    .flatten()
                    .map(String::len)
                    .sum::<usize>()
        })
        .sum();
    let transcripts = store
        .load_chunk_transcripts_for_range(SESSION, 0, i64::MAX)
        .unwrap();
    let inflated: usize = transcripts
        .iter()
        .filter_map(|row| row.transcript.as_ref())
        .map(String::len)
        .sum();
    let held = made.iter().filter(|source| {
        transcripts
            .iter()
            .filter_map(|row| row.transcript.as_ref())
            .any(|text| text.contains(source.quote.as_deref().unwrap_or("no quotation")))
    });
    println!(
        "H148 [{name}] memory {}: {passes} passes, {fires} fires; {} rows in the session, {} bytes of source text; {} segments reach message {covered}, {summary_bytes} bytes of summary text; {} transcripts, {inflated} bytes inflated; {} of 170 user messages' rules stand in a transcript",
        if memory_enabled { "on" } else { "off" },
        rows.len(),
        made.iter().map(|source| source.text.len()).sum::<usize>(),
        segments.len(),
        transcripts.len(),
        held.count()
    );
    for (place, (bytes, files)) in disk(dir.path()) {
        println!("H148 [{name}]   {place:<34} {bytes:>10} {files:>6}");
    }
    // A transcript collapses whitespace, so a source is looked for with its own whitespace collapsed.
    let flat = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let kept: String = transcripts
        .iter()
        .filter_map(|row| row.transcript.as_deref())
        .map(flat)
        .collect::<Vec<_>>()
        .join("\n");
    for kind in [
        "short_message",
        "long_message",
        "assistant_text",
        "tool_output",
        "file_content",
    ] {
        let of_kind: Vec<&Made> = made.iter().filter(|source| source.kind == kind).collect();
        let whole = of_kind
            .iter()
            .filter(|source| kept.contains(&flat(&source.text)))
            .count();
        println!(
            "H148 [{name}]   {kind}: {whole} of {} stand whole in a transcript",
            of_kind.len()
        );
    }
    snapshot(dir.path(), name);
    let deleted = delete_on(&handler.core, SESSION).await;
    println!(
        "H148 [{name}] session.delete answered {deleted}; behind it {} segments and {} transcripts stand",
        store.load_history_segments(SESSION).unwrap().len(),
        store
            .load_chunk_transcripts_for_range(SESSION, 0, i64::MAX)
            .unwrap()
            .len()
    );
    snapshot(dir.path(), &format!("{name}-deleted"));
    // The user comes back to the session: the harness sends the whole window again.
    let mut again = 0usize;
    loop {
        passes += 1;
        let decoded =
            codec::pi::decode_pi_rows(&rows.iter().cloned().map(Arc::new).collect::<Vec<_>>())
                .unwrap();
        let mut request = request_with_usage(decoded.messages, 180_000, 200_000);
        request["serializer_profile"] = json!("pi");
        request["native_messages"] = json!(rows);
        request["base_revision"] = json!(format!("fold-{passes}"));
        let response = pass(&handler, request).await;
        let fired = response["history_summarizer"]["fired"] == true;
        wait_for_idle(&store).await;
        if !fired {
            break;
        }
        again += 1;
        assert!(again < 4_000, "the fold never settled");
    }
    let segments = store.load_history_segments(SESSION).unwrap();
    println!(
        "H148 [{name}] the session sent again behind its delete: {again} fires, {} segments reach message {}",
        segments.len(),
        segments
            .iter()
            .map(|segment| segment.end_message)
            .max()
            .unwrap_or(0)
    );
}

/// What "the fold keeps each message of a session" weighs, with memory on and with memory off.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "measurement"]
async fn retention_session_fold_probe() {
    fold_corpus(true, "fold-memory-on").await;
    fold_corpus(false, "fold-memory-off").await;
}

/// What `session.delete` leaves of a session whose sources were captured and whose memories cite them: the
/// call a harness makes when its user deletes the session, and the nearest the store has to "a project
/// whose sessions are not kept".
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "measurement"]
async fn retention_session_delete_probe() {
    let Whole {
        handler, dir, made, ..
    } = build_whole(0).await;
    let store = kernel_store(&handler);
    let evidence = source_evidence(&store);
    let started = Instant::now();
    let deleted = delete_on(&handler.core, SESSION).await;
    println!(
        "H148 [session-deleted] session.delete answered {deleted} in {} ms",
        started.elapsed().as_millis()
    );
    steady(&store);
    print_state("session-deleted", &handler, dir.path(), &made);
    println!(
        "H148 [session-deleted] sources a reader with the bytes in hand confirms against the row: {} of {}",
        verified_with_bytes_in_hand(&store, &evidence, &made),
        made.len()
    );
    snapshot(dir.path(), "session-deleted");
    let gc = store
        .run_staging_maintenance(now_ms() + 15 * DAY_MS)
        .unwrap()
        .artifact_gc;
    println!("H148 [session-deleted] collection 15 days on: {gc:?}");
    steady(&store);
    print_state("session-deleted-collected", &handler, dir.path(), &made);
    snapshot(dir.path(), "session-deleted-collected");
}

/// The row cost of a source on the repository's own frozen Pi session (`testdata/corpus`), a population
/// whose sizes the probe did not choose: the session's message entries published as the corpus is.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "measurement"]
async fn retention_frozen_corpus_probe() {
    let fixture: Value = serde_json::from_slice(
        &std::fs::read(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("testdata/corpus/sessions/pi-0.80.2/mix.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let rows: Vec<Value> = fixture["entries"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|entry| entry["type"] == "message")
        .cloned()
        .collect();
    let (handler, dir, project) = capture_handler(capture_config(true), true).await;
    bind_pi(&handler, &project, capture_config(true));
    snapshot(dir.path(), "frozen-empty");
    let passes = publish_corpus(&handler, &rows).await;
    let store = kernel_store(&handler);
    steady(&store);
    let evidence = source_evidence(&store);
    let report = report(&handler);
    println!(
        "H148 [frozen] {} message entries published in {passes} passes: {} live descriptors, {} bytes of evidence; units_published {} units_unit_too_large {} units_refused_terminal {}",
        rows.len(),
        evidence.len(),
        evidence.iter().map(|(_, _, bytes)| bytes).sum::<u64>(),
        report["units_published"],
        report["units_unit_too_large"],
        report["units_refused_terminal"]
    );
    for (place, (bytes, files)) in disk(dir.path()) {
        println!("H148 [frozen]   {place:<34} {bytes:>10} {files:>6}");
    }
    snapshot(dir.path(), "frozen");
}

/// Records a claim causality of the class `direct_observation` for one captured memory, naming the memory's
/// cited evidence and its digest as the acquisition evidence, and says what the kernel's check of that
/// evidence answered. The commit is rolled back where the check refuses.
fn causality_over(store: &KernelStore, dir: &Path) -> String {
    let decisions = captured_decisions(dir);
    let Some(decision) = decisions
        .values()
        .find(|decision| !decision.events.is_empty())
    else {
        return "no cited memory".to_owned();
    };
    let evidence_id = decision.events[0].1.clone().unwrap();
    let db = kernel_db(dir);
    let digest: String = db
        .query_row(
            "SELECT artifact_digest FROM evidence_meta WHERE evidence_id=?1",
            [&evidence_id],
            |row| row.get(0),
        )
        .unwrap();
    let revision: i64 = db
        .query_row(
            "SELECT source_revision FROM object_registry WHERE object_id=?1",
            [&decision.object_id],
            |row| row.get(0),
        )
        .unwrap();
    drop(db);
    let mut answered = None;
    let committed = store.commit(probe_intent("causality", &decision.object_id), |envelope| {
        let recorded = envelope.record_claim_causality(&kernel::ClaimCausalityRequest {
            subject_object_id: &decision.object_id,
            subject_revision: revision,
            evidence: kernel::CausalEvidence::DirectObservation {
                acquisition_evidence_id: evidence_id.clone(),
                artifact_digest: digest.clone(),
            },
            observed_at: now_ms(),
        });
        let accepted = recorded.is_ok();
        answered = Some(format!("{:?}", recorded.map(|outcome| outcome.operation)));
        if accepted {
            Ok(String::new())
        } else {
            Err(kernel::KernelError::Conflict)
        }
    });
    format!(
        "{}; commit {}",
        answered.unwrap_or_else(|| "not reached".to_owned()),
        if committed.is_ok() {
            "stands"
        } else {
            "rolled back"
        }
    )
}
