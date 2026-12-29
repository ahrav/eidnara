//! The user's list of transient tools, and what stands in a row in the place of such a tool's result.
//!
//! `retention.transient_tools` names the tools of a harness whose results the daemon does not keep. A route holds the
//! list of its bind, and a tool-result block whose own tool name the list matches is a transient result: it goes to the
//! model in the request that carries it, and its text and its digest go into no row, summary, source unit or failure
//! record. Its tag row, where it mints one, keeps its kind, its place and its count of tokens; its identity keeps the
//! fixed word in the place of a digest; and the summarizer is shown its call, its status and its size.
//! Where the list or the user's file cannot be read, every tool result of the route is transient.
//!
//! The model's first answer to a transient result is transient too, whole ([`TransientAnswers`]).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use memory_store::{BlockIdentity, MemoryStore, MemoryStoreError, ModuleMeta};
use serde_json::Value;

use crate::transform::TransformRequest;
use crate::wire::{BlockKind, IngressMessage, WireBlock};

/// Stands in a row where the SHA-256 of a block's canonical bytes stands for any other block. The Kernel takes it there in an origin of a review.
pub(crate) use kernel::TRANSIENT_DIGEST;

/// The name that a codec gives a tool whose record names none.
pub(crate) const UNNAMED_TOOL: &str = "tool";

/// The two paths that refuse a write made while a transient result waits for its answer: the memory tool's, a `kernel.commit`, and the note tool's.
pub(crate) const MEMORY_WRITE: &str = "memory_write";
pub(crate) const NOTE_WRITE: &str = "note_write";
/// What the note tool answers there. The plugins print the same sentence for the memory tool's refusal (`MEMORY_STATE_GUIDANCE` in `kernel-client/state.ts`).
pub(crate) const REFUSED_WRITE: &str = "Nothing was written, because this request holds the result of a tool whose results the user's configuration keeps out of Eidnara; answer first, then make the write in a later turn and leave out everything that this result told you.";

const MAX_ENTRIES: usize = 64;
const MAX_ENTRY_BYTES: usize = 256;
const NO_NAME: &str = "is not a tool name of 1 to 256 bytes, or the beginning of one with a single * behind it, without control characters or {env:} or {file:} references";

/// The transient tools of a route, and which paths have told the log that they left a result of one out.
#[derive(Debug, Clone, Default)]
pub struct TransientTools {
    /// Tool names, and beginnings of them that end in `*`. A file cannot hold the empty beginning, which is every name's.
    names: Arc<[String]>,
    told: Arc<Mutex<BTreeSet<&'static str>>>,
}

/// Two routes of one list are configured the same, whatever each has told the log.
impl PartialEq for TransientTools {
    fn eq(&self, other: &Self) -> bool {
        self.names == other.names
    }
}

impl TransientTools {
    fn of(names: impl Into<Arc<[String]>>) -> Self {
        let (names, told) = (names.into(), Arc::default());
        Self { names, told }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.names.is_empty()
    }

    /// What holds where the list cannot be read.
    pub(crate) fn every() -> Self {
        Self::of(["*".to_owned()])
    }

    /// No tool, for a projection whose blocks reach no row.
    pub(crate) fn none() -> &'static Self {
        static NONE: LazyLock<TransientTools> = LazyLock::new(TransientTools::default);
        &NONE
    }

    /// The list of `tier`, a user's file as it was read, or why it holds none that can be read. A document without the key lists none.
    pub(crate) fn read(tier: Option<&Value>) -> Result<Self, String> {
        Ok(Self::of(names(tier)?))
    }

    /// Whether the results of the tool that a harness reports as `tool_name` are transient. Where the user lists any tool, one that its record does not name is as well, and so is a tool of that very name.
    pub(crate) fn matches(&self, tool_name: &str) -> bool {
        let is_unnamed = tool_name.is_empty() || tool_name == UNNAMED_TOOL;
        (is_unnamed && !self.names.is_empty())
            || self.names.iter().any(|name| match name.strip_suffix('*') {
                Some(beginning) => tool_name.starts_with(beginning),
                None => tool_name == name,
            })
    }

    /// Whether `block` is a transient result: the result of a listed tool, by the name that the result itself holds.
    pub(crate) fn marks(&self, block: &WireBlock) -> bool {
        matches!(block.kind(), BlockKind::ToolResult { tool_name, .. } if self.matches(tool_name))
    }

    /// Lists the tools of `other` too.
    pub(crate) fn add(&mut self, other: &Self) {
        let new = other.names.iter().filter(|name| !self.matches(name));
        self.names = self.names.iter().chain(new).cloned().collect();
    }

    /// The same list for a route that has told the log nothing yet.
    pub(crate) fn for_a_route(&self) -> Self {
        Self::of(Arc::clone(&self.names))
    }

    /// Takes down that the log is told of `path`, and answers whether that is the route's first time.
    pub(crate) fn note_told(&self, path: &'static str) -> bool {
        let mut told = self.told.lock().unwrap_or_else(PoisonError::into_inner);
        told.insert(path)
    }

    /// `record`, a native row of OpenCode or Pi, without what it holds of the results of these tools, or `None` where it
    /// holds none. What stays of a call is its ids, its name, its input, its state and its times.
    pub(crate) fn without_results(&self, record: &Value) -> Option<Value> {
        const OF_A_RESULT: [&str; 6] = [
            "output",
            "error",
            "attachments",
            "title",
            "content",
            "details",
        ];
        fn without(tools: &TransientTools, value: &Value, is_within: bool) -> Value {
            let fields = match value {
                Value::Array(items) => {
                    return items
                        .iter()
                        .map(|item| without(tools, item, is_within))
                        .collect();
                }
                Value::Object(fields) => fields.iter(),
                _ => return value.clone(),
            };
            let is_within = is_within || tools.holds_a_result(value);
            let kept = fields.filter(|(key, _)| !is_within || !OF_A_RESULT.contains(&key.as_str()));
            let kept = kept.map(|(key, value)| match key.as_str() {
                "input" => (key.clone(), value.clone()),
                // A call that the user stopped says so here.
                "metadata" if is_within => (
                    key.clone(),
                    serde_json::json!({ "interrupted": value.get("interrupted") }),
                ),
                _ => (key.clone(), without(tools, value, is_within)),
            });
            Value::Object(kept.collect())
        }
        let parts = record
            .get("parts")
            .and_then(Value::as_array)
            .into_iter()
            .flatten();
        (parts
            .chain(record.get("message"))
            .any(|part| self.holds_a_result(part)))
        .then(|| without(self, record, false))
    }

    /// Whether `part` is a tool part of OpenCode, or a message of Pi with a result, of one of these tools.
    fn holds_a_result(&self, part: &Value) -> bool {
        let says = |key: &str, word: &str| part.get(key).and_then(Value::as_str) == Some(word);
        (says("type", "tool") || says("role", "toolResult"))
            && self.matches(&crate::codec::opencode::tool_name(part))
    }

    pub(crate) fn heap_bytes(&self) -> usize {
        let texts: usize = self.names.iter().map(String::capacity).sum();
        size_of_val(&*self.names) + texts + size_of_val(&*self.told)
    }
}

/// What the last committed pass left of a session: the id of the newest message of its window, and whether that window held a transient result that no assistant message answered.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct LastWindow<'a> {
    pub(crate) newest: Option<&'a str>,
    pub(crate) is_awaited: bool,
}

/// The transient answers of one window. A transient answer is the first assistant message, or the first step of one that holds several, that the model made behind a transient result: of it no text, no reasoning, no argument of a call and no digest is kept.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct TransientAnswers {
    /// The indexes of an answer's blocks, but for the results of its calls, by the id of the message that holds it.
    blocks: Arc<BTreeMap<String, BTreeSet<usize>>>,
    /// Whether the window holds a transient result that no assistant message answers.
    pub(crate) is_awaited: bool,
}

impl TransientAnswers {
    /// Walks `messages` in their order, each beside its row of `native` where the harness has rows of its own. `known` holds the stored identities of the messages: where a fold has taken the result, or a part of its run, the answer is known by the word that a pass has stored of it. Without a listed tool there is none.
    ///
    /// The person's messages between a result and its answer change nothing, and neither does a step that the provider refused, that the person aborted or that ended with its process: nothing of it is kept, and the next one answers.
    pub(crate) fn of(
        messages: &[Arc<IngressMessage>],
        native: &[Arc<Value>],
        tools: &TransientTools,
        known: &BTreeMap<String, Vec<BlockIdentity>>,
        last: LastWindow<'_>,
    ) -> Self {
        if tools.is_empty() {
            return Self::default();
        }
        let is_known = |message: &IngressMessage| {
            known.contains_key(&message.mid) || last.newest == Some(message.mid.as_str())
        };
        let is_paired = native.len() == messages.len();
        let has_known = messages.iter().any(|message| is_known(message));
        let mut is_awaited = last.is_awaited && !has_known;
        let mut blocks: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
        // Whether a step stands ahead: from there on the window shows each result of a run beside its call.
        let mut shows_a_run = false;
        for (index, message) in messages.iter().enumerate() {
            let (meta, content) = (&message.ck.meta, message.ck.content());
            // The daemon's own todo pair and a harness's own summary are no answers.
            let is_the_models = message.ck.role == "assistant" && !meta.synthetic && !meta.summary;
            let is_broken_off = meta.errored || (is_paired && is_not_ended(&native[index]));
            let stored = known.get(&message.mid).map_or(&[][..], Vec::as_slice);
            let mut is_answer = is_the_models && is_awaited;
            let mut withheld = BTreeSet::new();
            let mut is_said = false;
            for (index, block) in content.iter().enumerate() {
                let kind = block.kind();
                if let BlockKind::ToolResult {
                    provider_executed, ..
                } = kind
                {
                    is_awaited |= tools.marks(block);
                    // The provider ran the tool within the step, and what stands behind the result answers it.
                    is_answer |= *provider_executed && is_the_models && is_awaited;
                    continue;
                }
                if matches!(kind, BlockKind::Opaque(part) if part.kind == "step-start") {
                    is_answer = is_the_models && is_awaited;
                }
                let was_withheld = !shows_a_run
                    && stored.get(index).is_some_and(|stored| {
                        stored.kind_tag == kind.tag() && stored.byte_fingerprint == TRANSIENT_DIGEST
                    });
                if is_answer || was_withheld {
                    withheld.insert(index);
                }
                if !is_broken_off && !matches!(kind, BlockKind::Opaque(_)) {
                    is_said = true;
                    is_awaited &= !is_answer;
                }
            }
            shows_a_run |= is_said && is_the_models;
            if !withheld.is_empty() {
                blocks.insert(message.mid.clone(), withheld);
            }
            is_awaited |= last.is_awaited && last.newest == Some(message.mid.as_str());
        }
        Self {
            blocks: Arc::new(blocks),
            is_awaited,
        }
    }

    /// The answers in the window of `request`, by what `store` holds of its session.
    pub(crate) fn in_window(
        store: &MemoryStore,
        request: &TransformRequest,
        meta: Option<&ModuleMeta>,
    ) -> Result<Self, MemoryStoreError> {
        if request.transient_tools.is_empty() {
            return Ok(Self::default());
        }
        let mids = request.messages.iter().map(|message| message.mid.as_str());
        let known = store.load_block_identities(&request.session_id, &mids.collect::<Vec<_>>())?;
        let last = meta.map_or_else(LastWindow::default, |meta| LastWindow {
            newest: (meta.newest_live_block_id.as_deref())
                .and_then(crate::wire::split_block_id)
                .map(|(mid, _)| mid),
            is_awaited: meta.transient_result_waits,
        });
        let native = request.native_messages.as_deref().unwrap_or_default();
        let tools = &request.transient_tools;
        Ok(Self::of(&request.messages, native, tools, &known, last))
    }

    /// The rows of `window`, OpenCode's or Pi's, without what the model said in the answers, and how many rows hold one. The results of an answer's calls stay.
    pub(crate) fn cut_from(&self, mut window: Vec<Arc<Value>>) -> (Vec<Arc<Value>>, usize) {
        let mut answers = 0;
        for row in &mut window {
            let id = row.pointer("/info/id").or_else(|| row.get("id"));
            if !(id.and_then(Value::as_str)).is_some_and(|id| self.include(id)) {
                continue;
            }
            answers += 1;
            let row = Arc::make_mut(row);
            for said in ["/parts", "/message/content"] {
                if let Some(said) = row.pointer_mut(said).and_then(Value::as_array_mut) {
                    said.retain(|part| part.get("type").and_then(Value::as_str) == Some("tool"));
                }
            }
        }
        (window, answers)
    }

    pub(crate) fn heap_bytes(&self) -> usize {
        let of_message = |(mid, blocks): (&String, &BTreeSet<usize>)| {
            mid.capacity()
                + size_of::<(String, BTreeSet<usize>)>()
                + size_of_val(blocks) * blocks.len()
        };
        self.blocks.iter().map(of_message).sum()
    }

    /// Whether the block at `index` of the message `mid` is one of an answer.
    pub(crate) fn hold(&self, mid: &str, index: usize) -> bool {
        (self.blocks.get(mid)).is_some_and(|blocks| blocks.contains(&index))
    }

    /// Whether the message `mid` is an answer, or holds one.
    pub(crate) fn include(&self, mid: &str) -> bool {
        self.blocks.contains_key(mid)
    }
}

/// Whether `row`, a native row of OpenCode or Pi, is of a step that the model did not end: the person aborted it in Pi, or its process ended in OpenCode. A step that failed or was aborted in OpenCode has the codec's own mark.
pub(crate) fn is_not_ended(row: &Value) -> bool {
    row.pointer("/message/stopReason").and_then(Value::as_str) == Some("aborted")
        || row
            .pointer("/info/time")
            .is_some_and(|time| time.is_object() && time.get("completed").is_none())
}

/// The entries of `/retention/transient_tools` in `tier`. The error names the first fault and nothing of the entry. The plugins find the same faults in the same words (`faultOf` in `config/transient-tools.ts`).
fn names(tier: Option<&Value>) -> Result<Vec<String>, String> {
    let tier =
        (tier.and_then(Value::as_object)).ok_or("the file does not read as a JSON object")?;
    let Some(retention) = tier.get("retention") else {
        return Ok(Vec::new());
    };
    let retention = retention.as_object().ok_or("/retention is not an object")?;
    // A misspelled key can be the list that the user wrote.
    if retention.keys().any(|key| key != "transient_tools") {
        return Err("/retention holds a key that the schema does not hold".to_owned());
    }
    let Some(entries) = retention.get("transient_tools") else {
        return Ok(Vec::new());
    };
    let entries = entries
        .as_array()
        .ok_or("/retention/transient_tools is not an array")?;
    if entries.len() > MAX_ENTRIES {
        return Err(format!(
            "/retention/transient_tools holds more than {MAX_ENTRIES} entries"
        ));
    }
    let mut names: Vec<String> = Vec::with_capacity(entries.len());
    for (index, entry) in entries.iter().enumerate() {
        let fault = |what: &str| format!("entry {index} of /retention/transient_tools {what}");
        let name = entry
            .as_str()
            .filter(|name| is_admissible(name))
            .ok_or_else(|| fault(NO_NAME))?;
        if names.iter().any(|earlier| earlier == name) {
            return Err(fault("repeats an earlier one"));
        }
        names.push(name.to_owned());
    }
    Ok(names)
}

fn is_admissible(entry: &str) -> bool {
    let name = entry.strip_suffix('*').unwrap_or(entry);
    !name.is_empty()
        && !name.contains('*')
        && entry.len() <= MAX_ENTRY_BYTES
        && !entry.chars().any(char::is_control)
        && !crate::config::has_variable_reference(entry)
}

/// The warning on a user's file at `path` whose list cannot be read. The plugins write the same words from their own
/// read of the file (`takeUnreadTransientTools` in `config/transient-tools.ts`).
pub(crate) fn unread_line(path: impl std::fmt::Display, cause: &str) -> String {
    format!(
        "{path}: {cause}, so retention.transient_tools cannot be read and every tool's result is transient: Eidnara keeps, summarizes and captures none until you repair the file and start your harness again"
    )
}
