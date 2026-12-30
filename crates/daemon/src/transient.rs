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
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use aho_corasick::{AhoCorasickBuilder, AhoCorasickKind};
use memory_store::{
    BlockIdentity, MemoryStore, MemoryStoreError, ModuleMeta, OutputKind, ResultBlockKind,
};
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
    /// The blocks that hold [`CUT_LINE`] in the place of a line that repeats what the window withholds ([`Self::cut_repeats`]), by the id of their message.
    cut: Arc<BTreeMap<String, BTreeSet<usize>>>,
    /// The ids of the calls whose results are withheld though their tools are not listed: each repeats a line of what the window withholds ([`withhold_repeats`]), or is the result of a to-do call of an answer.
    repeated_results: Arc<BTreeSet<String>>,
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
                        is_awaited = true;
                        // The provider ran the tool within the step, and what stands behind the result answers it.
                        if *provider_executed && is_the_models {
                            (is_withheld, says) = (true, false);
                        } else {
                            opens_the_next = true;
                        }
                    }
                    continue;
                }
                if is_mark(kind, "step-start") {
                    is_withheld = is_the_models && is_awaited;
                    (opens_the_next, says) = (false, false);
                }
                if is_withheld {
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
        if REPEATS == Repeats::WithholdBlocks {
            withhold_repeats(
                messages,
                tools,
                &commands,
                &mut blocks,
                LEAST_REPEATED_BYTES,
                1,
            );
        }
        // OpenCode keeps a result in the part of its call, so the cut of a row knows a withheld result by its call.
        let repeated_results =
            placed(messages).filter_map(|(at, index, block)| match block.kind() {
                BlockKind::ToolResult { id, .. }
                    if !tools.marks(block)
                        && (blocks.get(&messages[at].mid))
                            .is_some_and(|held| held.contains(&index)) =>
                {
                    Some(id.clone())
                }
                _ => None,
            });
        let repeated_results = Arc::new(repeated_results.collect());
        let newest = messages.last().map(|message| place_of(&message.mid));
        let newest = newest.or_else(|| last.waits_behind.map(str::to_owned));
        Self {
            blocks: Arc::new(blocks),
            not_ended: Arc::new(not_ended),
            waits_behind: newest.filter(|_| is_awaited),
            cut: Arc::default(),
            repeated_results,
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
                    // What the person typed into a question is the person's own, and its part keeps the mark below.
                    let repeats = !is_question
                        && text("callID").is_some_and(|call| self.repeated_results.contains(call));
                    if is_question {
                        part[IS_WITHHELD] = Value::Bool(true);
                    } else if let Some(input) = part.pointer_mut("/state/input") {
                        *input = Value::Null;
                    }
                    // The part of a call whose result is withheld keeps what the part of a listed tool's call keeps.
                    if let Some(state) = part.get_mut("state").and_then(Value::as_object_mut)
                        && repeats
                    {
                        state.retain(|member, _| {
                            !["output", "error", "attachments", "title", "metadata"]
                                .contains(&member.as_str())
                        });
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
            + ARC_ALLOCATION_OVERHEAD_BYTES
            + btree_map_allocation_bytes::<String, BTreeSet<usize>>(self.cut.len())
            + self.cut.iter().map(of_message).sum::<usize>()
            + ARC_ALLOCATION_OVERHEAD_BYTES
            + btree_map_allocation_bytes::<String, ()>(self.repeated_results.len())
            + (self.repeated_results.iter())
                .map(String::capacity)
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

    /// Whether the block at `index` of the message `mid` holds a cut line: a later pass knows it by the fixed word.
    pub(crate) fn is_cut(&self, mid: &str, index: usize) -> bool {
        (self.cut.get(mid)).is_some_and(|blocks| blocks.contains(&index))
    }

    /// Whether the message `mid` holds a cut line. What the harness offers of its text for memory holds the line whole.
    pub(crate) fn holds_a_cut(&self, mid: &str) -> bool {
        self.cut.contains_key(mid)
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

/// The least length, in bytes, of a line of a withheld text that a later block can repeat. A shorter line is an everyday
/// word or a brace, and a block that holds one says nothing of the text.
pub(crate) const LEAST_REPEATED_BYTES: usize = 24;

/// What a pass does with a block that repeats a line of what its window withholds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Repeats {
    /// The block is withheld whole, as an answer is ([`withhold_repeats`], one round). Every reader of the pass asks
    /// the gate that stands, and the rows that a pass serves are as they were.
    WithholdBlocks,
    /// The line is cut out of the daemon's copy of the window and the block stays ([`TransientAnswers::cut_repeats`]).
    /// It takes 13 of 10,000 bytes where the form by blocks takes whole files, and it is no form to ship: a pass
    /// makes the rows of tagged blocks from that copy, so the model is served the mark in the place of the line.
    CutLines,
}

/// The form that a pass of this build uses.
pub(crate) const REPEATS: Repeats = Repeats::WithholdBlocks;

/// Calls `take` with each string of `value`, the names of its members among them.
fn texts_of_value<'v>(value: &'v Value, take: &mut dyn FnMut(&'v str)) {
    match value {
        Value::String(text) => take(text),
        Value::Array(items) => {
            for item in items {
                texts_of_value(item, take);
            }
        }
        Value::Object(members) => {
            for (name, member) in members {
                take(name);
                texts_of_value(member, take);
            }
        }
        _ => {}
    }
}

/// Calls `take` with each text of `block` that a row, a summary or a source can keep: what a text or a reasoning says,
/// what a call is given, and what a result prints.
fn texts_of_block<'b>(block: &'b WireBlock, take: &mut dyn FnMut(&'b str)) {
    match block.kind() {
        BlockKind::Text { text } | BlockKind::Reasoning { text, .. } => take(text),
        BlockKind::ToolCall { input, .. } => texts_of_value(input, take),
        BlockKind::ToolResult { output, .. } => match &output.kind {
            OutputKind::Text { text } | OutputKind::ErrorText { text } => take(text),
            OutputKind::Json { value } | OutputKind::ErrorJson { value } => {
                texts_of_value(value, take);
            }
            OutputKind::ExecutionDenied { reason } => {
                if let Some(reason) = reason {
                    take(reason);
                }
            }
            OutputKind::Content { blocks } | OutputKind::ErrorContent { blocks } => {
                for block in blocks {
                    if let ResultBlockKind::Text { text } = &block.kind {
                        take(text);
                    }
                }
            }
        },
        _ => {}
    }
}

/// The lines of `text` that a later block can repeat: each without the blanks around it, of `least` bytes or more.
pub(crate) fn repeatable_lines(text: &str, least: usize) -> impl Iterator<Item = &str> {
    text.lines()
        .map(str::trim)
        .filter(move |line| line.len() >= least)
}

/// The most of a line, in bytes, that a later block is searched for. A longer line, as a file in one line is, is known by
/// its beginning, which bounds the machine that the search builds.
const MOST_SEARCHED_BYTES: usize = 256;

/// The beginning of `line` that a later block is searched for.
pub(crate) fn beginning_of(line: &str) -> &str {
    &line[..line.floor_char_boundary(MOST_SEARCHED_BYTES)]
}

/// Each block of `messages` beside its place: the index of its message, and its own index in that message.
fn placed(messages: &[Arc<IngressMessage>]) -> impl Iterator<Item = (usize, usize, &WireBlock)> {
    messages.iter().enumerate().flat_map(|(at, message)| {
        let content = message.ck.content().iter().enumerate();
        content.map(move |(index, block)| (at, index, block))
    })
}

/// Withholds each block of `messages` that repeats a line of what the window withholds already: of a transient result,
/// of an answer in `blocks`, or of a block that this walk has withheld for the same cause. The block stands behind the
/// first transient result, and it is a result of a tool that is not listed, or what the model said or gave a call. It
/// repeats a line where one of its texts holds the line whole, of `least` bytes or more, word for word. What the person
/// typed or ran is the person's own, and stays. Nothing of the lines is kept: the window of each pass holds them while
/// the result stands in it. What the model said in a block that a pass has withheld is known again by the word that the
/// pass stored of it, as an answer is. A result of a tool that is not listed is withheld while a pass sees what it
/// repeats, and no longer.
///
/// Answers how many blocks it withheld. Each of `rounds` rounds takes the lines of what the round before it withheld
/// too; a pass makes one, since each further one withholds blocks for what they share with a block that only repeated.
pub(crate) fn withhold_repeats(
    messages: &[Arc<IngressMessage>],
    tools: &TransientTools,
    commands: &BTreeSet<String>,
    blocks: &mut BTreeMap<String, BTreeSet<usize>>,
    least: usize,
    rounds: usize,
) -> usize {
    let is_held = |blocks: &BTreeMap<String, BTreeSet<usize>>, mid: &str, index: usize| {
        blocks.get(mid).is_some_and(|held| held.contains(&index))
    };
    let Some(first) = placed(messages).find(|(.., block)| tools.marks(block)) else {
        return 0;
    };
    let first = (first.0, first.1);
    let mut withheld = 0;
    for _ in 0..rounds {
        let mut lines: Vec<&str> = Vec::new();
        for (at, index, block) in placed(messages) {
            if tools.marks(block) || is_held(blocks, &messages[at].mid, index) {
                texts_of_block(block, &mut |text| {
                    lines.extend(repeatable_lines(text, least).map(beginning_of));
                });
            }
        }
        lines.sort_unstable();
        lines.dedup();
        // A machine that is built in time linear in the lines: a table of every state by every byte is not, for a line
        // of one letter many times.
        let mut search = AhoCorasickBuilder::new();
        search.kind(Some(AhoCorasickKind::ContiguousNFA));
        let Ok(search) = search.build(&lines) else {
            return withheld;
        };
        let mut found = Vec::new();
        for (at, index, block) in placed(messages) {
            let message = &messages[at];
            let is_a_persons = commands.contains(&message.mid);
            let can_repeat = match block.kind() {
                BlockKind::ToolResult { .. } => !is_a_persons,
                BlockKind::Text { .. }
                | BlockKind::Reasoning { .. }
                | BlockKind::ToolCall { .. } => is_the_models(message) && !is_a_persons,
                _ => false,
            };
            if !can_repeat
                || (at, index) <= first
                || tools.marks(block)
                || is_held(blocks, &message.mid, index)
            {
                continue;
            }
            let mut repeats = false;
            texts_of_block(block, &mut |text| repeats |= search.is_match(text));
            if repeats {
                found.push((message.mid.clone(), index));
            }
        }
        if found.is_empty() {
            return withheld;
        }
        withheld += found.len();
        for (mid, index) in found {
            blocks.entry(mid).or_default().insert(index);
        }
    }
    withheld
}

/// Stands in a kept text in the place of a line that repeats what the window withholds. It tells no length.
pub(crate) const CUT_LINE: &str = "[line withheld]";

/// The search for the lines of what `messages` withhold: of each transient result, and of each block that `is_held`.
/// `None` where they hold no line of `least` bytes or more.
fn lines_withheld(
    messages: &[Arc<IngressMessage>],
    tools: &TransientTools,
    is_held: &dyn Fn(&str, usize) -> bool,
    least: usize,
) -> Option<aho_corasick::AhoCorasick> {
    let mut lines: Vec<&str> = Vec::new();
    for (at, index, block) in placed(messages) {
        if tools.marks(block) || is_held(&messages[at].mid, index) {
            texts_of_block(block, &mut |text| {
                lines.extend(repeatable_lines(text, least).map(beginning_of));
            });
        }
    }
    lines.sort_unstable();
    lines.dedup();
    let mut search = AhoCorasickBuilder::new();
    search.kind(Some(AhoCorasickKind::ContiguousNFA));
    search.build(&lines).ok().filter(|_| !lines.is_empty())
}

/// Puts [`CUT_LINE`] in the place of each line of `text` that holds a line of `search`. Answers whether it cut one.
fn cut_lines(text: &mut String, search: &aho_corasick::AhoCorasick) -> bool {
    if !search.is_match(text.as_str()) {
        return false;
    }
    let mut kept = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        if search.is_match(line) {
            kept.push_str(CUT_LINE);
            kept.push_str(if line.ends_with('\n') { "\n" } else { "" });
        } else {
            kept.push_str(line);
        }
    }
    *text = kept;
    true
}

/// Cuts the lines out of each string of `value`, as [`cut_lines`] does.
fn cut_lines_in_value(value: &mut Value, search: &aho_corasick::AhoCorasick) -> bool {
    match value {
        Value::String(text) => cut_lines(text, search),
        Value::Array(items) => items
            .iter_mut()
            .fold(false, |cut, item| cut_lines_in_value(item, search) | cut),
        Value::Object(members) => members.values_mut().fold(false, |cut, member| {
            cut_lines_in_value(member, search) | cut
        }),
        _ => false,
    }
}

/// Cuts the lines out of each text of `block` that a row, a summary or a source can keep.
fn cut_lines_in_block(block: &mut WireBlock, search: &aho_corasick::AhoCorasick) -> bool {
    match block.kind_mut() {
        BlockKind::Text { text } | BlockKind::Reasoning { text, .. } => cut_lines(text, search),
        BlockKind::ToolCall { input, .. } => cut_lines_in_value(input, search),
        BlockKind::ToolResult { output, .. } => match &mut output.kind {
            OutputKind::Text { text } | OutputKind::ErrorText { text } => cut_lines(text, search),
            OutputKind::Json { value } | OutputKind::ErrorJson { value } => {
                cut_lines_in_value(value, search)
            }
            OutputKind::ExecutionDenied { reason } => reason
                .as_mut()
                .is_some_and(|reason| cut_lines(reason, search)),
            OutputKind::Content { blocks } | OutputKind::ErrorContent { blocks } => blocks
                .iter_mut()
                .fold(false, |cut, block| match &mut block.kind {
                    ResultBlockKind::Text { text } => cut_lines(text, search) | cut,
                    _ => cut,
                }),
        },
        _ => false,
    }
}

/// The ids of the messages of OpenCode under which the person ran a command: the model had no step in them.
fn persons_commands(native: &[Arc<Value>], tools: &TransientTools) -> BTreeSet<String> {
    let runs = native.iter().filter_map(|row| runs_a_command(row));
    let runs: BTreeSet<&str> = runs.collect();
    let rows = native.iter().filter(|row| is_a_persons_command(row, &runs));
    rows.filter_map(|row| Some(row_id(row, tools)?.into_owned()))
        .collect()
}

impl TransientAnswers {
    /// Cuts each line that repeats what the window withholds out of the blocks of `messages` that stand behind the
    /// first transient result, and out of their rows in `native`, and takes down which blocks hold a cut. Such a block
    /// is a result of a tool that is not listed, or what the model said or gave a call; what the person typed or ran
    /// stays. A line repeats where it holds a line of a transient result or of an answer whole, of
    /// [`LEAST_REPEATED_BYTES`] or more, word for word. The rows that the harness holds are its own, so the model gets
    /// each line. The daemon keeps the rest of the block and nothing of the line: no digest, no length.
    ///
    /// The window of each pass holds the lines while the result stands in it. Once the result has left it, what the
    /// model said in a cut block is known by the fixed word that stands for its digest, as an answer is, and is
    /// withheld whole; a result of a tool that is not listed is then shown as it is.
    pub(crate) fn cut_repeats(
        &mut self,
        messages: &mut [Arc<IngressMessage>],
        native: Option<&mut Vec<Arc<Value>>>,
        tools: &TransientTools,
    ) {
        let Some(first) = placed(messages).find(|(.., block)| tools.marks(block)) else {
            return;
        };
        let first = (first.0, first.1);
        let is_held = |mid: &str, index: usize| self.hold(mid, index);
        let Some(search) = lines_withheld(messages, tools, &is_held, LEAST_REPEATED_BYTES) else {
            return;
        };
        let commands = native.as_deref();
        let commands =
            commands.map_or_else(BTreeSet::new, |native| persons_commands(native, tools));
        let mut cut: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
        for (at, slot) in messages.iter_mut().enumerate() {
            let message = Arc::clone(slot);
            let is_a_persons = commands.contains(&message.mid);
            let is_said = is_the_models(&message) && !is_a_persons;
            let mut rebuilt: Option<IngressMessage> = None;
            for (index, block) in message.ck.content().iter().enumerate() {
                let can_repeat = match block.kind() {
                    BlockKind::ToolResult { .. } => !is_a_persons,
                    BlockKind::Text { .. }
                    | BlockKind::Reasoning { .. }
                    | BlockKind::ToolCall { .. } => is_said,
                    _ => false,
                };
                if !can_repeat
                    || (at, index) <= first
                    || tools.marks(block)
                    || self.hold(&message.mid, index)
                {
                    continue;
                }
                let mut repeats = false;
                texts_of_block(block, &mut |text| repeats |= search.is_match(text));
                if !repeats {
                    continue;
                }
                let rebuilt = rebuilt.get_or_insert_with(|| IngressMessage::clone(&message));
                if cut_lines_in_block(&mut rebuilt.ck.content_mut()[index], &search) {
                    cut.entry(message.mid.clone()).or_default().insert(index);
                }
            }
            if let Some(rebuilt) = rebuilt {
                *slot = Arc::new(rebuilt);
            }
        }
        for row in native.into_iter().flatten() {
            let holds_a_cut = row_id(row, tools).is_some_and(|id| cut.contains_key(id.as_ref()));
            if holds_a_cut {
                cut_lines_in_value(Arc::make_mut(row), &search);
            }
        }
        self.cut = Arc::new(cut);
    }
}
