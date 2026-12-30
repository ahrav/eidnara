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

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use memory_store::{BlockIdentity, MemoryStore, MemoryStoreError, ModuleMeta};
use serde_json::Value;

use crate::codec;
use crate::injection::{id_digest, is_prompt};
use crate::memory_capture::execution_id;
use crate::retained_size::{ARC_ALLOCATION_OVERHEAD_BYTES, btree_map_allocation_bytes};
use crate::tool_vocabulary::{QUESTION_TOOL, is_injected_todo_tool, repeats_its_call};
use crate::transform::{TransformRequest, carries_synthetic_todo};
use crate::wire::{BlockKind, IngressMessage, WireBlock};

/// Stands in a row where the SHA-256 of a block's canonical bytes stands for any other block. The Kernel takes it there in an origin of a review.
pub(crate) use kernel::TRANSIENT_DIGEST;

/// Stands on a tool part of a cut row whose result is no source unit, while what the person typed into it still is one.
pub(crate) const IS_WITHHELD: &str = "eidnara-withheld";

/// The name that a codec gives a tool whose record names none.
pub(crate) const UNNAMED_TOOL: &str = "tool";

/// The two paths that refuse a write made while a transient result waits for its answer: the memory tool's, a `kernel.commit`, and the note tool's.
pub(crate) const MEMORY_WRITE: &str = "memory_write";
pub(crate) const NOTE_WRITE: &str = "note_write";
/// What the note tool answers there. The plugins print the same sentence for the memory tool's refusal (`MEMORY_STATE_GUIDANCE` in `kernel-client/state.ts`).
pub(crate) const REFUSED_WRITE: &str = "Nothing was written, because this request holds the result of a tool whose results the user's configuration keeps out of Eidnara; answer first, then make the write in a later turn and leave out everything that this result told you.";

/// The least size, in tokens, that a row or the summarizer is given of what is withheld. Below it a few bytes tell a
/// `true` from a `false`, or a number of three digits from one of four.
pub(crate) const LEAST_SHOWN_TOKENS: usize = 16;

/// The size that a row and the summarizer are given of a result or an answer of `tokens` tokens that is withheld: one
/// number, rounded up. An exact count of bytes or of tokens tells such texts apart, and a token count does so also
/// between two of one length. The rounding is the Padmé rule of PURBs (Nikitin et al., 2019): a length keeps its
/// exponent and as many bits behind it as the exponent has, so that a size past the least one is shown less than an
/// eighth over and tells O(log log n) bits of the length.
pub(crate) fn shown_size(tokens: usize) -> usize {
    let padded = match tokens.checked_ilog2() {
        Some(exponent) if exponent > 0 => {
            let step = 1_usize << (exponent - (exponent.ilog2() + 1));
            tokens.div_ceil(step).saturating_mul(step)
        }
        _ => tokens,
    };
    padded.max(LEAST_SHOWN_TOKENS)
}

/// The least run of bytes of a transient result that a later block repeats for the block to be withheld with it.
pub(crate) const REPEATED_RUN_BYTES: usize = 24;

/// What the transient results of one window said, as the runs of `run` bytes in their texts, each by a rolling hash.
/// White space of any length counts as one blank. It is made anew in each walk of a window and stands in no row: once
/// the window no longer holds a result, nothing is known of what it said.
pub(crate) struct Repeats {
    run: usize,
    runs: HashSet<u64>,
}

impl Repeats {
    pub(crate) fn of_runs(run: usize) -> Self {
        let runs = HashSet::new();
        Self { run, runs }
    }

    /// Takes in each text that `value` holds.
    pub(crate) fn take(&mut self, value: &Value) {
        let (run, runs) = (self.run, &mut self.runs);
        each_text(value, &mut |text| {
            each_run(text, run, |hash| {
                runs.insert(hash);
                false
            })
        });
    }

    /// Whether a text of `value` repeats a run that was taken in.
    pub(crate) fn holds(&self, value: &Value) -> bool {
        !self.runs.is_empty()
            && each_text(value, &mut |text| {
                each_run(text, self.run, |hash| self.runs.contains(&hash))
            })
    }

    fn take_block(&mut self, block: &WireBlock) {
        if let Ok(value) = serde_json::to_value(block.kind()) {
            self.take(&value);
        }
    }

    fn holds_block(&self, block: &WireBlock) -> bool {
        !self.runs.is_empty()
            && serde_json::to_value(block.kind()).is_ok_and(|value| self.holds(&value))
    }
}

/// Calls `visit` with each string in `value` until it answers true, and answers whether it did.
fn each_text(value: &Value, visit: &mut dyn FnMut(&str) -> bool) -> bool {
    match value {
        Value::String(text) => visit(text),
        Value::Array(items) => items.iter().any(|item| each_text(item, visit)),
        Value::Object(fields) => fields.values().any(|field| each_text(field, visit)),
        _ => false,
    }
}

/// Calls `visit` with the hash of each run of `run` bytes in `text`, white space of any length taken as one blank, until
/// it answers true, and answers whether it did.
fn each_run(text: &str, run: usize, mut visit: impl FnMut(u64) -> bool) -> bool {
    const BASE: u64 = 0x0000_0100_0000_01b3;
    let top = BASE.wrapping_pow(run.saturating_sub(1) as u32);
    let mut held: VecDeque<u8> = VecDeque::with_capacity(run);
    let (mut hash, mut was_blank) = (0_u64, false);
    for byte in text.bytes() {
        let is_blank = byte.is_ascii_whitespace();
        if is_blank && was_blank {
            continue;
        }
        was_blank = is_blank;
        let byte = if is_blank { b' ' } else { byte };
        if held.len() == run
            && let Some(out) = held.pop_front()
        {
            hash = hash.wrapping_sub((u64::from(out) + 1).wrapping_mul(top));
        }
        hash = hash.wrapping_mul(BASE).wrapping_add(u64::from(byte) + 1);
        held.push_back(byte);
        if held.len() == run && visit(hash) {
            return true;
        }
    }
    false
}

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
    /// The first message of the harness's array, by the beginning of its [`id_digest`].
    pub(crate) first: Option<&'a str>,
    /// Whether the folds were reset since.
    pub(crate) is_reset: bool,
}

/// The transient answers of one window. A transient answer is the first assistant message, or the first step of one that holds several, that the model made behind a transient result: of it no text, no reasoning, no argument of a call and no digest is kept.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct TransientAnswers {
    /// The indexes of what is withheld, by the id of the message that holds it: an answer's blocks but for the results of its calls, and the result of a call that it repeats ([`repeats_its_call`]).
    blocks: Arc<BTreeMap<String, BTreeSet<usize>>>,
    /// The ids of the assistant messages whose step the model did not end ([`is_not_ended`]).
    not_ended: Arc<BTreeSet<String>>,
    /// The [`place_of`] the window's last message, where the window holds a transient result that no assistant message answers.
    pub(crate) waits_behind: Option<String>,
    /// The calls whose results are withheld because they repeat a transient result ([`Repeats`]), by the id of the call.
    repeats: Arc<BTreeSet<String>>,
}

impl TransientAnswers {
    /// Walks `messages` in their order. `native` holds the harness's own rows. `known` holds the stored identities of the messages: where a fold, or the harness's own compaction, has taken the result or a part of its run, the answer is known by the word that a pass has stored of it, also once the user's list leaves its tool out. Without a listed tool there is none.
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
        let ids = |is: &dyn Fn(&Value) -> bool| -> BTreeSet<String> {
            let rows = native.iter().filter(|row| is(row));
            rows.filter_map(|row| Some(row_id(row, tools)?.into_owned()))
                .collect()
        };
        let not_ended = ids(&is_not_ended);
        let bare = ids(&has_no_block);
        let runs = native.iter().filter_map(|row| runs_a_command(row));
        let runs: BTreeSet<&str> = runs.collect();
        let commands = ids(&|row| is_a_persons_command(row, &runs));
        let resumes_at = last.resumes_at(messages, known);
        let mut is_awaited = resumes_at == Some(0);
        let mut blocks: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
        // The calls so far whose results repeat them, by the id of their execution, and whether each is withheld.
        let mut repeated: BTreeMap<&str, bool> = BTreeMap::new();
        // What the transient results of the window said so far. A later block of the model or of a tool that repeats a
        // run of it is withheld as a block of an answer is: the mark follows the content past the first answer.
        let mut said = Repeats::of_runs(REPEATED_RUN_BYTES);
        let mut repeats = BTreeSet::new();
        for (at, message) in messages.iter().enumerate() {
            let is_the_models = is_the_models(message) && !commands.contains(&message.mid);
            let is_broken_off = message.ck.meta.errored || not_ended.contains(&message.mid);
            let stored = known.get(&message.mid).map_or(&[][..], Vec::as_slice);
            let content = message.ck.content();
            let mut withheld = withheld_before(content, stored);
            let mut is_withheld = is_the_models && is_awaited;
            // Whether a call of the step itself has brought a transient result, which the next step answers.
            let mut opens_the_next = false;
            let (mut says, mut has_answered) = (false, false);
            if is_withheld && bare.contains(&message.mid) {
                blocks.insert(message.mid.clone(), BTreeSet::new());
                (is_awaited, has_answered) = (is_broken_off, !is_broken_off);
            } else if content.is_empty() && stored.iter().any(is_of_an_answer) {
                blocks.insert(message.mid.clone(), BTreeSet::new());
            }
            for (index, block) in content.iter().enumerate() {
                let kind = block.kind();
                if let BlockKind::ToolResult {
                    id,
                    tool_name,
                    provider_executed,
                    ..
                } = kind
                {
                    let is_of_an_answer = match repeated.get(execution_id(block, id)) {
                        Some(is_withheld) => *is_withheld,
                        // A fold has taken its call.
                        None => {
                            repeats_its_call(tool_name)
                                && stored.get(index).is_some_and(is_the_word)
                        }
                    };
                    if is_of_an_answer {
                        withheld.insert(index);
                    }
                    if tools.marks(block) {
                        said.take_block(block);
                        is_awaited = true;
                        // The provider ran the tool within the step, and what stands behind the result answers it.
                        if *provider_executed && is_the_models {
                            (is_withheld, says) = (true, false);
                        } else {
                            opens_the_next = true;
                        }
                    } else if said.holds_block(block) {
                        withheld.insert(index);
                        repeats.insert(id.clone());
                    }
                    continue;
                }
                if is_mark(kind, "step-start") {
                    is_withheld = is_the_models && is_awaited;
                    (opens_the_next, says) = (false, false);
                }
                if is_withheld || (is_the_models && said.holds_block(block)) {
                    withheld.insert(index);
                }
                if let BlockKind::ToolCall { id, name, .. } = kind
                    && repeats_its_call(name)
                {
                    repeated.insert(execution_id(block, id), withheld.contains(&index));
                }
                says |= !matches!(kind, BlockKind::Opaque(_));
                // What broke off behind a step that has its own end is a later one.
                if is_withheld && says && (!is_broken_off || is_mark(kind, "step-finish")) {
                    (is_awaited, has_answered) = (opens_the_next, true);
                }
            }
            if !withheld.is_empty() {
                blocks.insert(message.mid.clone(), withheld);
            }
            is_awaited |= resumes_at == Some(at + 1) && !has_answered;
        }
        let newest = messages.last().map(|message| place_of(&message.mid));
        let newest = newest.or_else(|| last.waits_behind.map(str::to_owned));
        Self {
            blocks: Arc::new(blocks),
            not_ended: Arc::new(not_ended),
            waits_behind: newest.filter(|_| is_awaited),
            repeats: Arc::new(repeats),
        }
    }

    /// The answers in the window of `request`, by what `store` holds of its session.
    pub(crate) fn in_window(
        store: &MemoryStore,
        request: &TransformRequest,
        meta: &ModuleMeta,
    ) -> Result<Self, MemoryStoreError> {
        let mids = request.messages.iter().map(|message| message.mid.as_str());
        let mids: Vec<_> = mids.collect();
        let mut known = store.load_block_identities(&request.session_id, &mids)?;
        // A conversation that goes on under a new key takes over in this very pass what is stored under the ones before it.
        let mut taken_over = None;
        if request.lineage_switched {
            let hops = request
                .constituents
                .iter()
                .rev()
                .map(|(earlier, ..)| earlier);
            for earlier in hops.take(5).chain([&request.prior_conversation_key]) {
                for (mid, stored) in store.load_block_identities(earlier, &mids)? {
                    known.entry(mid).or_insert(stored);
                }
                if meta.last_committed_pass_at_ms == 0 && taken_over.is_none() {
                    let earlier = store.load_meta(earlier)?;
                    taken_over = Some(earlier).filter(|meta| meta.transient_behind.is_some());
                }
            }
        }
        let mut last = LastWindow::of(taken_over.as_ref().unwrap_or(meta));
        // A new key begins behind a compaction, whatever its summary looks like.
        last.is_reset &= taken_over.is_none();
        let native = request.native_messages.as_deref().unwrap_or_default();
        let tools = &request.transient_tools;
        Ok(Self::of(&request.messages, native, tools, &known, last))
    }

    /// The rows of `window`, OpenCode's or Pi's, without what the model said in the answers, and how many rows hold one. The results of an answer's calls stay, but for a to-do list. A `question` call keeps what it asked and its result, by which the person's typed answer is told, under the mark that no unit is made of the result itself ([`IS_WITHHELD`]).
    pub(crate) fn cut_from(
        &self,
        mut window: Vec<Arc<Value>>,
        tools: &TransientTools,
    ) -> (Vec<Arc<Value>>, usize) {
        let mut answers = 0;
        if self.is_empty() {
            return (window, answers);
        }
        for row in &mut window {
            if !row_id(row, tools).is_some_and(|id| self.include(&id)) {
                continue;
            }
            answers += 1;
            let row = Arc::make_mut(row);
            // Pi's to-do tool keeps the list here too.
            if let Some(details) = row.pointer_mut("/message/details") {
                *details = Value::Null;
            }
            if let Some(said) = row.pointer_mut("/message/content")
                && said.is_string()
            {
                *said = Value::Null;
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
                    // What a call printed that repeats a transient result goes as that result goes.
                    let is_repeat = text("callID").is_some_and(|call| self.repeats.contains(call));
                    if is_repeat
                        && let Some(state) = part.get_mut("state").and_then(Value::as_object_mut)
                    {
                        for of_a_result in ["output", "error", "attachments", "title", "metadata"] {
                            state.remove(of_a_result);
                        }
                    }
                    if is_question {
                        part[IS_WITHHELD] = Value::Bool(true);
                    } else if let Some(input) = part.pointer_mut("/state/input") {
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
            mid.capacity() + btree_map_allocation_bytes::<usize, ()>(blocks.len())
        };
        2 * ARC_ALLOCATION_OVERHEAD_BYTES
            + btree_map_allocation_bytes::<String, BTreeSet<usize>>(self.blocks.len())
            + self.blocks.iter().map(of_message).sum::<usize>()
            + btree_map_allocation_bytes::<String, ()>(self.not_ended.len())
            + self.not_ended.iter().map(String::capacity).sum::<usize>()
            + self.waits_behind.as_ref().map_or(0, String::capacity)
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

impl<'a> LastWindow<'a> {
    pub(crate) fn of(meta: &'a ModuleMeta) -> Self {
        let behind = meta.transient_behind.as_deref();
        let behind = behind.map(|behind| behind.strip_suffix(SUFFIX_FOLLOWS).unwrap_or(behind));
        let kept = behind.and_then(|behind| behind.split_once('@'));
        Self {
            waits_behind: kept.map(|(_, behind)| behind).or(behind),
            first: match kept {
                Some((first, _)) => Some(first).filter(|first| !first.is_empty()),
                None => meta.first_message_digest.as_deref(),
            },
            is_reset: kept.is_some(),
        }
    }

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
        let front = messages.iter().find(|one| !one.ck.content().is_empty());
        let is_compacted = front
            .is_some_and(|front| front.ck.meta.summary || codec::pi::is_reserved_id(&front.mid));
        // Behind an undo of the very first turn the next prompt stands alone. A compaction leaves its summary ahead of one.
        // Behind a reset no fold has taken a message, so what is gone was taken back or comes later, but for a compaction.
        let is_alone = matches!(messages, [only] if is_prompt(only));
        if (is_alone || self.is_reset) && !is_compacted {
            return None;
        }
        let was_seen = messages.iter().any(|message| {
            let digest = id_digest(&message.mid);
            known.contains_key(&message.mid)
                || self.first.is_some_and(|first| digest.starts_with(first))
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
const SUFFIX_FOLLOWS: char = '+';

/// What the session's state keeps of the wait that `answers` leave ([`ModuleMeta::transient_behind`]).
pub(crate) fn stored_wait(answers: &TransientAnswers, suffix_follows: bool) -> Option<String> {
    let mut behind = answers.waits_behind.clone()?;
    behind.extend(suffix_follows.then_some(SUFFIX_FOLLOWS));
    Some(behind)
}

/// Whether `meta` says that the step under way answers a transient result. Where later messages followed the window, it does not know that.
pub(crate) fn step_answers(meta: &ModuleMeta) -> bool {
    let behind = meta.transient_behind.as_deref();
    behind.is_some_and(|behind| !behind.ends_with(SUFFIX_FOLLOWS))
}

/// Whether the model made `message`: the daemon's own to-do pair and a harness's own summary are no answers.
fn is_the_models(message: &IngressMessage) -> bool {
    message.ck.role == "assistant"
        && !message.ck.meta.synthetic
        && !message.ck.meta.summary
        && !carries_synthetic_todo(message)
}

/// Whether `kind` is a part of OpenCode that marks a step under the name `mark`.
fn is_mark(kind: &BlockKind, mark: &str) -> bool {
    matches!(kind, BlockKind::Opaque(part) if part.kind == mark && part.source["harness"] == "opencode")
}

/// Whether the stored identity of a block holds the fixed word.
fn is_the_word(stored: &BlockIdentity) -> bool {
    stored.byte_fingerprint == TRANSIENT_DIGEST
}

/// Whether the stored identity is of what the model said in a transient answer.
fn is_of_an_answer(stored: &BlockIdentity) -> bool {
    stored.kind_tag != "tool_result" && is_the_word(stored)
}

/// The blocks of `content` that stand in an answer by the word that an earlier pass has `stored` of it: each behind such a block in its step. Where a block was taken out or put in since, so that the kinds do not line up, each that the model said is one.
fn withheld_before(content: &[WireBlock], stored: &[BlockIdentity]) -> BTreeSet<usize> {
    if !stored.iter().any(is_of_an_answer) {
        return BTreeSet::new();
    }
    let mut both = stored.iter().zip(content);
    let lines_up = stored.len() <= content.len()
        && both.all(|(stored, block)| stored.kind_tag == block.kind().tag());
    let mut is_behind = false;
    let said = content.iter().enumerate().filter(|(index, block)| {
        is_behind &= !is_mark(block.kind(), "step-start");
        is_behind |= stored.get(*index).is_some_and(is_of_an_answer);
        (is_behind || !lines_up) && !matches!(block.kind(), BlockKind::ToolResult { .. })
    });
    said.map(|(index, _)| index).collect()
}

/// The id of `row`, a native row of OpenCode or Pi, as its codec gives it to the message.
fn row_id<'r>(row: &'r Value, tools: &TransientTools) -> Option<Cow<'r, str>> {
    match row.get("message") {
        Some(_) => codec::pi::row_id(row).map(Cow::Borrowed),
        None => Some(codec::opencode::message_key(row, tools)),
    }
}

/// Whether `row`, a native row of OpenCode or Pi, is of a step that the model did not end: the person aborted it in Pi, or its process ended in OpenCode. A step that failed or was aborted in OpenCode has the codec's own mark.
fn is_not_ended(row: &Value) -> bool {
    row.pointer("/message/stopReason").and_then(Value::as_str) == Some("aborted")
        || (row.pointer("/info/role").and_then(Value::as_str) == Some("assistant")
            && row
                .pointer("/info/time/completed")
                .and_then(Value::as_f64)
                .is_none())
}

/// Whether `row` is an assistant's in Pi whose content is a text and no list, or a list of nothing. The codec gives it no block, and source capture reads the text. Such a row of OpenCode can be of a request that the provider refused.
fn has_no_block(row: &Value) -> bool {
    let content = row.pointer("/message/content");
    content.is_some_and(|content| content.is_string() || content == &Value::Array(Vec::new()))
        && row.pointer("/message/role").and_then(Value::as_str) == Some("assistant")
}

/// The id of `row` where it is the message of OpenCode under which the person ran a command: the line that says so, or the command that runs in a subagent.
fn runs_a_command(row: &Value) -> Option<&str> {
    codec::opencode::host_line_id(row).or_else(|| {
        let id = row.pointer("/info/id").and_then(Value::as_str);
        id.filter(|_| has_part(row, "subtask"))
    })
}

/// Whether `row` is what OpenCode writes of a command that the person ran under one of the messages `runs`. The model had no step in it.
fn is_a_persons_command(row: &Value, runs: &BTreeSet<&str>) -> bool {
    let parent = row.pointer("/info/parentID").and_then(Value::as_str);
    parent.is_some_and(|parent| runs.contains(parent)) && !has_part(row, "step-start")
}

fn has_part(row: &Value, kind: &str) -> bool {
    let parts = row.get("parts").and_then(Value::as_array);
    let mut parts = parts.into_iter().flatten();
    parts.any(|part| part.get("type").and_then(Value::as_str) == Some(kind))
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
