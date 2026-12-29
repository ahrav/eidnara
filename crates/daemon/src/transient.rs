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

use crate::harness_sources::QUESTION_TOOL;
use crate::injection::id_digest;
use crate::tool_vocabulary::is_injected_todo_tool;
use crate::transform::{TransformRequest, carries_synthetic_todo};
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

/// What the last committed pass left of a session.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct LastWindow<'a> {
    /// The last message of its window, by its [`place_of`], where that window held a transient result that no assistant message answered.
    pub(crate) waits_behind: Option<&'a str>,
    /// The first message of the harness's array, by its [`id_digest`].
    pub(crate) first: Option<&'a str>,
}

/// The transient answers of one window. A transient answer is the first assistant message, or the first step of one that holds several, that the model made behind a transient result: of it no text, no reasoning, no argument of a call and no digest is kept.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct TransientAnswers {
    /// The indexes of what is withheld, by the id of the message that holds it: an answer's blocks but for the results of its calls, and the result of a to-do call, which repeats the list that the call was given.
    blocks: Arc<BTreeMap<String, BTreeSet<usize>>>,
    /// The ids of the assistant messages whose step the model did not end ([`is_not_ended`]).
    not_ended: Arc<BTreeSet<String>>,
    /// The [`place_of`] the window's last message, where the window holds a transient result that no assistant message answers.
    pub(crate) waits_behind: Option<String>,
}

impl TransientAnswers {
    /// Walks `messages` in their order. `native` holds the harness's own rows. `known` holds the stored identities of the messages: where a fold, or the harness's own compaction, has taken the result or a part of its run, the answer is known by the word that a pass has stored of it. Without a listed tool there is none.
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
        let not_ended = native.iter().filter(|row| is_not_ended(row));
        let not_ended: BTreeSet<String> = not_ended.filter_map(|row| row_id(row)).collect();
        let is_broken_off =
            |message: &IngressMessage| message.ck.meta.errored || not_ended.contains(&message.mid);
        let behind = last.waits_behind;
        let last = LastWindow {
            waits_behind: behind.map(|behind| behind.trim_end_matches(SUFFIX_FOLLOWS)),
            ..last
        };
        let resumes_at = last.resumes_at(messages, known);
        let mut is_awaited = resumes_at == Some(0);
        let mut blocks: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
        let mut withheld_lists: BTreeSet<&str> = BTreeSet::new();
        // Whether a step that the model ended stands ahead, and whether the window shows a result of it that was listed when
        // a pass withheld it. That result then says itself what its answer is now, and the answer's stored word says nothing.
        let (mut has_step, mut shows_its_results) = (false, false);
        for (at, message) in messages.iter().enumerate() {
            let content = message.ck.content();
            let is_the_models = is_the_models(message);
            let is_broken_off = is_broken_off(message);
            let stored = known.get(&message.mid).map_or(&[][..], Vec::as_slice);
            let has_the_word = |index: usize, kind: &BlockKind| {
                stored.get(index).is_some_and(|stored| {
                    stored.kind_tag == kind.tag() && stored.byte_fingerprint == TRANSIENT_DIGEST
                })
            };
            let mut step = Step::behind(is_the_models && is_awaited);
            // Whether a call of the step itself has brought a transient result, which the next step answers.
            let mut opens_the_next = false;
            let mut has_answered = false;
            let mut withheld = BTreeSet::new();
            for (index, block) in content.iter().enumerate() {
                let kind = block.kind();
                if let BlockKind::ToolResult {
                    id,
                    tool_name,
                    provider_executed,
                    ..
                } = kind
                {
                    let is_cut_from_its_call =
                        !has_step && is_injected_todo_tool(tool_name) && has_the_word(index, kind);
                    if withheld_lists.remove(id.as_str()) || is_cut_from_its_call {
                        withheld.insert(index);
                    }
                    if tools.marks(block) {
                        is_awaited = true;
                        // The provider ran the tool within the step, and what stands behind the result answers it.
                        if *provider_executed && is_the_models {
                            step = Step::Answers;
                        } else {
                            opens_the_next = true;
                        }
                    }
                    continue;
                }
                if matches!(kind, BlockKind::Opaque(part) if part.kind == "step-start") {
                    step = Step::behind(is_the_models && is_awaited);
                    opens_the_next = false;
                }
                if step != Step::Durable || (!shows_its_results && has_the_word(index, kind)) {
                    withheld.insert(index);
                    if let BlockKind::ToolCall { id, name, .. } = kind
                        && is_injected_todo_tool(name)
                    {
                        withheld_lists.insert(id);
                    }
                }
                if step == Step::Answers && !is_broken_off && is_said(kind) {
                    step = Step::HasAnswered;
                    is_awaited = opens_the_next;
                    has_answered = true;
                }
            }
            if !withheld.is_empty() {
                blocks.insert(message.mid.clone(), withheld);
            }
            is_awaited |= resumes_at == Some(at + 1) && !has_answered;
            let is_step = is_the_models
                && !is_broken_off
                && content.iter().any(|block| is_said(block.kind()));
            let mut content = content.iter().enumerate();
            let shows_a_result = content.any(|(index, block)| {
                let kind = block.kind();
                matches!(kind, BlockKind::ToolResult { .. })
                    && has_the_word(index, kind)
                    && !blocks
                        .get(&message.mid)
                        .is_some_and(|own| own.contains(&index))
            });
            shows_its_results =
                (shows_its_results && !is_step) || ((is_step || has_step) && shows_a_result);
            has_step |= is_step;
        }
        let newest = messages.last().map(|message| place_of(&message.mid));
        let newest = newest.or_else(|| last.waits_behind.map(str::to_owned));
        Self {
            blocks: Arc::new(blocks),
            not_ended: Arc::new(not_ended),
            waits_behind: newest.filter(|_| is_awaited),
        }
    }

    /// The answers in the window of `request`, by what `store` holds of its session.
    pub(crate) fn in_window(
        store: &MemoryStore,
        request: &TransformRequest,
        meta: &ModuleMeta,
    ) -> Result<Self, MemoryStoreError> {
        let mids = request.messages.iter().map(|message| message.mid.as_str());
        let known = store.load_block_identities(&request.session_id, &mids.collect::<Vec<_>>())?;
        let last = LastWindow {
            waits_behind: meta.transient_behind.as_deref(),
            first: meta.first_message_digest.as_deref(),
        };
        let native = request.native_messages.as_deref().unwrap_or_default();
        let tools = &request.transient_tools;
        Ok(Self::of(&request.messages, native, tools, &known, last))
    }

    /// The rows of `window`, OpenCode's or Pi's, without what the model said in the answers, and how many rows hold one. The results of an answer's calls stay, but for a to-do list. A `question` call keeps what it asked, by which the person's typed answer is told.
    pub(crate) fn cut_from(&self, mut window: Vec<Arc<Value>>) -> (Vec<Arc<Value>>, usize) {
        let mut answers = 0;
        for row in &mut window {
            if !row_id(row).is_some_and(|id| self.include(&id)) {
                continue;
            }
            answers += 1;
            let row = Arc::make_mut(row);
            // Pi's to-do tool keeps the list here too.
            if let Some(details) = row.pointer_mut("/message/details") {
                *details = Value::Null;
            }
            for said in ["/parts", "/message/content"] {
                let Some(said) = row.pointer_mut(said).and_then(Value::as_array_mut) else {
                    continue;
                };
                said.retain_mut(|part| {
                    let text = |name| part.get(name).and_then(Value::as_str);
                    let is_kept = text("type") == Some("tool")
                        && !text("tool").is_some_and(is_injected_todo_tool);
                    let is_question = text("tool") == Some(QUESTION_TOOL);
                    let input = part.pointer_mut("/state/input").filter(|_| !is_question);
                    if let Some(input) = input {
                        *input = Value::Null;
                    }
                    is_kept
                });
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
        let not_ended = self.not_ended.iter();
        self.blocks.iter().map(of_message).sum::<usize>()
            + not_ended
                .map(|mid| mid.capacity() + size_of::<String>())
                .sum::<usize>()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }

    /// The ids of the messages that hold something withheld.
    pub(crate) fn mids(&self) -> impl Iterator<Item = &str> {
        self.blocks.keys().map(String::as_str)
    }

    /// Whether the block at `index` of the message `mid` is withheld.
    pub(crate) fn hold(&self, mid: &str, index: usize) -> bool {
        (self.blocks.get(mid)).is_some_and(|blocks| blocks.contains(&index))
    }

    /// Whether the message `mid` is an answer, or holds one, or the result of its to-do call.
    pub(crate) fn include(&self, mid: &str) -> bool {
        self.blocks.contains_key(mid)
    }

    /// Whether the message `mid` can still come to hold an answer.
    pub(crate) fn is_not_ended(&self, mid: &str) -> bool {
        self.not_ended.contains(mid)
    }
}

/// What a step of the model's is to a transient result ahead of it. It answers with the first thing said, and once: a result of its own calls waits for the next step.
#[derive(Clone, Copy, PartialEq)]
enum Step {
    Durable,
    Answers,
    HasAnswered,
}

impl Step {
    fn behind(is_awaited: bool) -> Self {
        if is_awaited {
            Self::Answers
        } else {
            Self::Durable
        }
    }
}

impl LastWindow<'_> {
    /// The place in `messages` where the answer that the last pass left to come is awaited again: behind the last message that it had, or at the beginning where a fold or the harness's compaction has taken all that it had. A turn that the user took back leaves none.
    fn resumes_at(
        &self,
        messages: &[Arc<IngressMessage>],
        known: &BTreeMap<String, Vec<BlockIdentity>>,
    ) -> Option<usize> {
        let behind = self.waits_behind?;
        let is_last = |message: &Arc<IngressMessage>| place_of(&message.mid) == behind;
        if let Some(at) = messages.iter().rposition(is_last) {
            return Some(at + 1);
        }
        // OpenCode's own compaction message holds no block, so the first one that counts can stand behind it.
        let was_seen = messages.iter().any(|message| {
            known.contains_key(&message.mid) || Some(&*id_digest(&message.mid)) == self.first
        });
        (!was_seen).then_some(0)
    }
}

/// The message `mid` as the session's state names it: the first half of its [`id_digest`], since that state has a bound.
pub(crate) fn place_of(mid: &str) -> String {
    let mut place = id_digest(mid);
    place.truncate(8);
    place
}

/// Stands behind the place in the session's state where later messages followed the window. The answer is among them, or the user's next words are.
pub(crate) const SUFFIX_FOLLOWS: char = '+';

/// Whether the model made `message`: the daemon's own to-do pair and a harness's own summary are no answers.
fn is_the_models(message: &IngressMessage) -> bool {
    message.ck.role == "assistant"
        && !message.ck.meta.synthetic
        && !message.ck.meta.summary
        && !carries_synthetic_todo(message)
}

/// Whether a block of the model's own is a text, a reasoning or a call, and no mark of the harness's.
fn is_said(kind: &BlockKind) -> bool {
    !matches!(kind, BlockKind::Opaque(_) | BlockKind::ToolResult { .. })
}

/// The id of `row`, a native row of OpenCode or Pi, which is its message's.
fn row_id(row: &Value) -> Option<String> {
    let id = row.pointer("/info/id").or_else(|| row.get("id"));
    id.and_then(Value::as_str).map(str::to_owned)
}

/// Whether `row`, a native row of OpenCode or Pi, is of a step that the model did not end: the person aborted it in Pi, or its process ended in OpenCode. A step that failed or was aborted in OpenCode has the codec's own mark.
fn is_not_ended(row: &Value) -> bool {
    row.pointer("/message/stopReason").and_then(Value::as_str) == Some("aborted")
        || (row.pointer("/info/role").and_then(Value::as_str) == Some("assistant")
            && row
                .pointer("/info/time")
                .is_some_and(|time| time.is_object() && time.get("completed").is_none()))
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
