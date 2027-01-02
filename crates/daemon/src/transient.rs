//! The user's list of transient tools, and what stands in a row in the place of such a tool's result.
//!
//! `retention.transient_tools` names the tools of a harness whose results the daemon does not keep. A route holds the
//! list of its bind, and a tool-result block whose own tool name the list matches, or whose tool called one that it
//! matches ([`WireBlock::called_tools`]), is a transient result: it goes to the
//! model in the request that carries it, and its text and its digest go into no row, summary, source unit or failure
//! record. Its tag row, where it mints one, keeps its kind, its place and its count of tokens; its identity keeps the
//! fixed word in the place of a digest; and the summarizer is shown its call, its status, its size and that its output was
//! withheld.
//! Where the list or the user's file cannot be read, every tool result of the route is transient.
//!
//! A shell line that the user ran, which a codec marks by [`WireBlock::shell_output`], is a result of [`SHELL_TOOL`]. Its
//! row and the summarizer have the line with its output's size in the output's place, or whole where it gave none. What was
//! read of a file that the user gave with a message, which a codec marks by [`WireBlock::given_file`], is a result of
//! [`FILE_TOOL`] in the same way. The message is the user's all the same and no answer, so what they typed in it is kept.
//!
//! The model's first answer to a transient result is transient too, whole ([`TransientAnswers`]). So is a result that brings
//! what a transient one held: that of a later call whose arguments name the file that the harness's row of a transient result
//! ahead of it in the window names as that of the whole, and the report of a subagent whose session still waits for the
//! answer to one. So is, while a tool is listed or the list cannot be read, and in a session that has withheld something, each
//! summary that the harness made itself: it can repeat a result, and nothing tells whether it does or whether one of these
//! tools ran.
//!
//! What a pass has withheld stays so whatever the list names later, by the fixed word in its stored identity, once the
//! session's state says that a pass has withheld something ([`ModuleMeta::has_withheld`]). A word that stands for want of a
//! readable list alone has a mark ([`BlockIdentity::unread_list`]), by which it is let go of behind the repair.
//!
//! A fork, a clone and an edit are sessions of their own, for which the store holds no such word. So each withheld result of a
//! call that has the word for good leaves a digest of that call in the store, and a session that the store does not know asks
//! by it what an earlier session of the project withheld, until a window of it has reached the end of the array
//! ([`withheld_ahead`]).

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use memory_store::{BlockIdentity, MemoryStore, MemoryStoreError, ModuleMeta};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer};
use serde_json::Value;

use crate::codec;
use crate::healing::SerializerProfile;
use crate::injection::{id_digest, is_prompt};
use crate::kernel_routes::ProjectBinding;
use crate::memory_capture::execution_id;
use crate::retained_size::{ARC_ALLOCATION_OVERHEAD_BYTES, btree_map_allocation_bytes};
use crate::tool_vocabulary::{QUESTION_TOOL, is_injected_todo_tool, repeats_its_call};
use crate::transform::{TransformRequest, carries_synthetic_todo};
use crate::wire::{BlockKind, FlatProjection, IngressMessage, WireBlock};

/// Stands in a row where the SHA-256 of a block's canonical bytes stands for any other block. The Kernel takes it there in an origin of a review.
pub(crate) use kernel::TRANSIENT_DIGEST;

/// Stands on a tool part of a cut row whose result is no source unit, while what the person typed into it still is one.
pub(crate) const IS_WITHHELD: &str = "eidnara-withheld";

/// The name that a codec gives a tool whose record names none.
pub(crate) const UNNAMED_TOOL: &str = "tool";
/// The tool whose result the output of a shell line is that the user ran.
const SHELL_TOOL: &str = "bash";
/// The tool whose result what was read of a file is that the user gave.
pub(crate) const FILE_TOOL: &str = "read";

/// The two paths that refuse a write made while a transient result waits for its answer, or that says that it answers one ([`Answers`]): the memory tool's, a `kernel.commit`, and the note tool's.
pub(crate) const MEMORY_WRITE: &str = "memory_write";
pub(crate) const NOTE_WRITE: &str = "note_write";
/// What the note tool answers there. The plugins print the same sentence for the memory tool's refusal (`MEMORY_STATE_GUIDANCE` in `kernel-client/state.ts`).
pub(crate) const REFUSED_WRITE: &str = "Nothing was written, because this request holds the result of a tool whose results the user's configuration keeps out of Eidnara; answer first, then make the write in a later turn and leave out everything that this result told you.";

const MAX_ENTRIES: usize = 64;
/// The entry of a list that could not be read. A file cannot hold it.
const EVERY: &str = "*";
const MAX_ENTRY_BYTES: usize = 256;
/// The most ids or names in one list of a write's `answers`.
const MAX_ANSWERED: usize = 1024;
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
        Self::of([EVERY.to_owned()])
    }

    /// Whether the user's list could not be read, by what [`Self::every`] leaves of that. It can stand beside a list that was read.
    pub(crate) fn is_unread(&self) -> bool {
        self.names.iter().any(|name| name == EVERY)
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

    /// Whether the results of the tool that a harness reports as `tool_name` are transient. Where the user lists any tool, one that its record does not name is as well, and so is a tool of that very name. A result can be transient by another tool too, one that its own called: [`Self::marks`] answers for a result.
    pub(crate) fn matches(&self, tool_name: &str) -> bool {
        let is_unnamed = tool_name.is_empty() || tool_name == UNNAMED_TOOL;
        (is_unnamed && !self.names.is_empty())
            || self.names.iter().any(|name| match name.strip_suffix('*') {
                Some(beginning) => tool_name.starts_with(beginning),
                None => tool_name == name,
            })
    }

    /// Whether a result is transient that names `tool_name` and whose tool called `called_tools` ([`WireBlock::called_tools`]).
    fn match_a_result<'n>(
        &self,
        tool_name: &str,
        called_tools: impl IntoIterator<Item = &'n str>,
    ) -> bool {
        self.matches(tool_name) || called_tools.into_iter().any(|name| self.matches(name))
    }

    /// Whether `block` is a transient result: the result of a listed tool, by the name that the result itself holds, or of a
    /// tool that called one, a shell line of the user's where [`SHELL_TOOL`] is listed, or a file that they gave where
    /// [`FILE_TOOL`] is.
    pub(crate) fn marks(&self, block: &WireBlock) -> bool {
        match block.kind() {
            BlockKind::ToolResult { tool_name, .. } => {
                let called_tools = block.called_tools.iter().map(String::as_str);
                self.match_a_result(tool_name, called_tools)
            }
            _ if block.given_file.is_some() => self.matches(FILE_TOOL),
            _ => block.shell_output.is_some() && self.matches(SHELL_TOOL),
        }
    }

    /// The list without what [`Self::every`] leaves in it.
    fn as_read(&self) -> Self {
        let read = self.names.iter().filter(|name| *name != EVERY).cloned();
        Self::of(read.collect::<Vec<_>>())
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
    /// holds none. What stays of a call is its ids, its name, its input, its state and its times. Of a file that the user gave
    /// its name stays, its size in the place of its text, and a picture of Pi's whole, of which no source is made; files of Pi's
    /// that follow each other keep the first name and one size. Of a result of Pi's, the
    /// record of the calls that its tool made goes whole, since a script can hand a result on in them: what stands in its
    /// place cannot be read, by which the row is known for such a result still.
    pub(crate) fn without_results(&self, record: &Value) -> Option<Value> {
        const OF_A_RESULT: [&str; 6] = [
            "output",
            "error",
            "attachments",
            "title",
            "content",
            "details",
        ];
        fn without(tools: &TransientTools, value: &Value, is_within: bool, is_pis: bool) -> Value {
            let fields = match value {
                Value::Array(items) => {
                    return items
                        .iter()
                        .map(|item| without(tools, item, is_within, is_pis))
                        .collect();
                }
                Value::Object(fields) => fields.iter(),
                _ => return value.clone(),
            };
            let is_within = is_within || tools.holds_a_result(value);
            let kept = fields.filter(|(key, _)| !is_within || !OF_A_RESULT.contains(&key.as_str()));
            let kept = kept.map(|(key, value)| match key.as_str() {
                "input" => (key.clone(), value.clone()),
                "nestedCalls" if is_pis => (key.clone(), Value::Null),
                // A call that the user stopped says so here.
                "metadata" if is_within => (
                    key.clone(),
                    serde_json::json!({ "interrupted": value.get("interrupted") }),
                ),
                _ => (key.clone(), without(tools, value, is_within, is_pis)),
            });
            Value::Object(kept.collect())
        }
        if self.is_empty() {
            return None;
        }
        // Pi's own row, which holds no parts: a result, or a shell line where [`SHELL_TOOL`] is one of these tools. The word
        // `bashExecution` and a record of calls say nothing in a part of OpenCode, or deeper in a row.
        if record.get("parts").is_none() {
            let message = record.get("message")?;
            if message["role"] == "user" && self.matches(FILE_TOOL) {
                return codec::pi::without_given_files(record);
            }
            let is_one = match message["role"].as_str() {
                Some("bashExecution") => self.matches(SHELL_TOOL),
                Some("toolResult") => self.match_a_result(
                    codec::pi::result_name(message),
                    codec::pi::called_tools(message),
                ),
                _ => false,
            };
            if !is_one {
                return None;
            }
            let fields = record.as_object()?.iter();
            let cut = fields
                .map(|(key, value)| (key.clone(), without(self, value, key == "message", true)));
            return Some(Value::Object(cut.collect()));
        }
        let without_files = (self.matches(FILE_TOOL))
            .then(|| codec::opencode::without_given_files(record))
            .flatten();
        let record = without_files.as_ref().unwrap_or(record);
        let parts = record
            .get("parts")
            .and_then(Value::as_array)
            .into_iter()
            .flatten();
        (parts
            .chain(record.get("message"))
            .any(|part| self.holds_a_result(part)))
        .then(|| without(self, record, false, false))
        .or(without_files)
    }

    /// Whether `part`, of OpenCode, is a tool part, or says that it is a result as Pi's do, of one of these tools by the name that it holds itself.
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

/// What the last committed pass left of a session, and what other sessions left that is of its window.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct LastWindow<'a> {
    /// The last message of its window, by its [`place_of`], where that window held a transient result that no assistant message answered.
    pub(crate) waits_behind: Option<&'a str>,
    /// The first message of the harness's array, by the beginning of its [`id_digest`]: 16 digits, or 8 behind a reset. A shorter one tells nothing, so there is none then.
    pub(crate) first: Option<&'a str>,
    /// Whether the folds were reset since.
    pub(crate) is_reset: bool,
    /// The calls of the window whose results an earlier session withheld, where the pass asks for them ([`withheld_ahead`]).
    pub(crate) withheld_ahead: Option<&'a BTreeMap<String, bool>>,
}

/// The transient answers of one window, and the harness's own summaries in it, of which as little is kept. A transient answer is the first assistant message, or the first step of one that holds several, that the model made behind a transient result: of it no text, no reasoning, no argument of a call and no digest is kept. A result that brings what a transient one held stands here too, whether or not the list names its own tool.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct TransientAnswers {
    /// The indexes of what is withheld, by the id of the message that holds it: an answer's blocks but for the results of its calls, the result of a call that it repeats ([`repeats_its_call`]), a shell line of the user's that is a transient result, and a result that brings what a transient one held.
    blocks: Arc<BTreeMap<String, BTreeSet<usize>>>,
    /// The calls whose results bring what a transient one held, or were withheld under an earlier list, by the id of the message that holds the result and the result's index there. One that repeats an answer's call is not among them.
    bringing: Arc<BTreeMap<String, BTreeMap<usize, String>>>,
    /// The results that are withheld for nothing but that they repeat an answer's call, by the id of the message and the index there: what the model says behind one is no transient answer.
    repeating: Arc<BTreeSet<(String, usize)>>,
    /// The ids of the summaries that the harness made itself, also of one that its codec leaves out of the messages. Each block of one is withheld, whichever indexes `blocks` has of it.
    summaries: Arc<BTreeSet<String>>,
    /// The ids of the assistant messages whose step the model did not end ([`is_not_ended`]).
    not_ended: Arc<BTreeSet<String>>,
    /// The [`place_of`] the window's last message, where the window holds a transient result that no assistant message answers.
    pub(crate) waits_behind: Option<String>,
    /// Set where the user's list cannot be read, or where a stored block has the mark of such a list.
    unread: Option<Arc<Unread>>,
}

/// What tells what is withheld for want of a readable list alone: under a list that cannot be read, and behind the repair, where no pass has taken up an answer that was withheld so. It is taken up with its result alone, so one whose result an earlier window showed without it stays out.
#[derive(Debug, PartialEq)]
struct Unread {
    /// The list as far as it was read, and what stays withheld under that.
    read: TransientTools,
    staying: TransientAnswers,
    /// What earlier passes have stored of the window's messages.
    stored: BTreeMap<String, Vec<BlockIdentity>>,
}

impl TransientAnswers {
    /// [`Self::walk`] where no subagent's session waits and no row is a harness's own summary.
    #[cfg(test)]
    pub(crate) fn of(
        messages: &[Arc<IngressMessage>],
        native: &[Arc<Value>],
        tools: &TransientTools,
        known: &BTreeMap<String, Vec<BlockIdentity>>,
        last: LastWindow<'_>,
    ) -> Self {
        Self::walk(
            messages,
            native,
            tools,
            known,
            last,
            &|_| false,
            None,
            BTreeSet::new(),
        )
    }

    /// Walks `messages` in their order. `native` holds the harness's own rows. `known` holds the stored identities of the messages: where a fold, or the harness's own compaction, has taken the result or a part of its run, the answer is known by the word that a pass has stored of it, also once the user's list leaves its tool out or names no tool any more. A session that has withheld nothing on a route that lists no tool has none, and is not walked unless another session withheld a call of its window. `waits` says whether a session waits for the answer to a transient result. It is asked of the session that a result names as its subagent's until a pass has stored the result, since that session can go on later. Behind the repair of a list that could not be read, a result that was withheld for want of one alone is let go of unless something else withholds it, and so is each answer behind such a result. With `read` it goes by that part of `tools` alone, by which the messages have their ids, and tells what stays withheld whatever the repaired list names. So no word that has the mark of an unreadable list counts then, and the file counts to which any result was saved that no pass has kept, since no later pass can tell whose copy a call has read once the result has left the window. `summaries` are the ids of the harness's own, each of which is withheld whole, under each list that the walk is given.
    ///
    /// The person's messages between a result and its answer change nothing, and neither does a step that the provider refused, that the person aborted or that ended with its process: nothing of it is kept, and the next one answers.
    #[allow(clippy::too_many_arguments)]
    fn walk(
        messages: &[Arc<IngressMessage>],
        native: &[Arc<Value>],
        tools: &TransientTools,
        known: &BTreeMap<String, Vec<BlockIdentity>>,
        last: LastWindow<'_>,
        waits: &dyn Fn(&str) -> bool,
        read: Option<&TransientTools>,
        summaries: BTreeSet<String>,
    ) -> Self {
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
        let rows = native.iter().map(|row| Some((row_id(row, tools)?, &**row)));
        let rows: BTreeMap<_, _> = rows.flatten().collect();
        let (tools, takes_each_copy) = (read.unwrap_or(tools), read.is_some());
        let mut bringing: BTreeMap<String, BTreeMap<usize, String>> = BTreeMap::new();
        let mut repeating = BTreeSet::new();
        // The files to which the harness saved a transient result so far, and whether each call names one.
        let (mut copies, mut naming) = (BTreeSet::new(), BTreeMap::new());
        // The number of the step under way, whether the model has said something in it and ended it, and the number of the last step that answers a result which was let go of behind the repair. The first step has the number 1 where nothing stands ahead of the window, and else 0, by which nothing is let go of. A fold and a compaction take the front of a window. So once a step has ended, or where the window begins whole, the results that a later answer can be to all stand in it, and one that still withholds the answer sets `is_awaited` for it. In any other place the word of the answer stays, since nobody can tell whose result it was to.
        let mut step = usize::from(last.begins_whole(messages));
        // The calls that have no result yet, and the number of the step that answers each. A message that has lost one stands here without an id, so no result ends it.
        let (mut has_ended, mut freed, mut open) = (false, 0, Vec::new());
        for (at, message) in messages.iter().enumerate() {
            let is_the_models = is_the_models(message) && !commands.contains(&message.mid);
            let is_broken_off = message.ck.meta.errored || not_ended.contains(&message.mid);
            // A summary is told by its row alone: the word that a pass has stored of its blocks says nothing of a result in it.
            let stored = (known.get(&message.mid)).filter(|_| !summaries.contains(&message.mid));
            let stored = stored.map_or(&[][..], Vec::as_slice);
            let content = message.ck.content();
            let row = rows.get(&*message.mid).copied();
            step += usize::from(std::mem::take(&mut has_ended));
            // A block that came behind the stored ones goes by the last of them.
            let newest = stored.last().filter(|_| !stored.iter().any(is_held));
            let marked = |at: usize| stored.get(at).or(newest).is_some_and(|one| one.unread_list);
            // Of a message that has lost a part, as far as the kinds of its blocks tell, nobody can say which result is gone. So nothing in it lets an answer go, and the next step is as one behind a call without a result.
            let is_all = line_up(content, stored);
            // Whether the step of the block at a place has its own end, also where the message broke off behind it.
            let ends = |at: usize| {
                let is_one =
                    |kind: &&BlockKind| is_mark(kind, "step-start") || is_mark(kind, "step-finish");
                let end = || content[at..].iter().map(WireBlock::kind).find(is_one);
                !is_broken_off || end().is_some_and(|kind| is_mark(kind, "step-finish"))
            };
            let lets_go = |index, block| is_all && marked(index) && !tools.marks(block);
            let mut withheld = withheld_before(message, stored);
            withheld.retain(|index| !takes_each_copy || !marked(*index));
            let mut is_withheld = is_the_models && is_awaited;
            // Whether a call of the step itself has brought a transient result, which the next step answers.
            let mut opens_the_next = false;
            let (mut says, mut has_answered) = (false, false);
            // What stands behind a withheld block in its step is of the same answer.
            let mut is_behind = false;
            if is_withheld && bare.contains(&message.mid) {
                blocks.insert(message.mid.clone(), BTreeSet::new());
                (is_awaited, has_answered) = (is_broken_off, !is_broken_off);
            } else if content.is_empty()
                && stored.iter().any(is_of_an_answer)
                && !((takes_each_copy
                    || freed >= step.max(1) && !open.iter().any(|(_, by)| *by == step))
                    && marked(0))
            {
                blocks.insert(message.mid.clone(), BTreeSet::new());
            }
            has_ended = bare.contains(&message.mid) && !is_broken_off;
            for (index, block) in content.iter().enumerate() {
                let kind = block.kind();
                // The message of a given file is the user's own, so it waits for an answer and is none.
                is_awaited |= block.given_file.is_some() && tools.marks(block);
                // One that was changed since is as new. The word is the digest of nothing.
                let digest = || crate::wire::block_digest(block);
                let is_kept = |kept: &BlockIdentity| kept.byte_fingerprint == digest();
                // What came into the place of a marked one tells nothing of that one's answer. The word tells of no change.
                let own =
                    || matches!(stored.get(index), Some(at) if is_the_word(at) || is_kept(at));
                let takes_its_copy = || takes_each_copy && !stored.get(index).is_some_and(is_kept);
                if block.shell_output.is_some() && takes_its_copy() {
                    copies.extend(saved_copies(row, Default::default()));
                }
                if block.shell_output.is_some() && tools.marks(block) {
                    is_awaited = true;
                    withheld.insert(index);
                    copies.extend(saved_copies(row, Default::default()));
                }
                if block.result_place().is_some() && lets_go(index, block) && own() {
                    freed = freed.max(step);
                }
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
                                && !(takes_each_copy && marked(index))
                        }
                    };
                    // Whether another session withheld it, and whether only because it repeats an answer's call.
                    let found = (last.withheld_ahead.filter(|_| !tools.marks(block)))
                        .and_then(|ahead| ahead.get(&call_digest(block)?));
                    let is_of_an_answer = is_of_an_answer || found == Some(&true);
                    let call = execution_id(block, id);
                    // Two calls can have one id, and a result ends the newest.
                    if let Some(newest) = open.iter().rposition(|(id, _)| *id == Some(call)) {
                        // A step that broke off and has a result has run its calls, so one of its own without a result has lost it.
                        let has_run = open.remove(newest).1 == 0;
                        let place = |call: &str| naming.get(call).map(|(at, _)| *at);
                        let is_lost = |(id, by): &&mut (Option<&str>, usize)| {
                            has_run && *by == 0 && id.and_then(place) == place(call)
                        };
                        let lost = open.iter_mut().filter(is_lost);
                        lost.for_each(|(_, by)| *by = step);
                    }
                    let is_same = |one: &&WireBlock| matches!(one.kind(), BlockKind::ToolResult { id: it, .. } if it == id);
                    let part = (call, content[..index].iter().filter(is_same).count());
                    let is_new = (stored.get(index)).is_none_or(|at| at.kind_tag != "tool_result");
                    // The codec makes no call of a part of OpenCode whose id an earlier message has, so the part itself is asked.
                    let names_one = match row.and_then(|row| codec::opencode::input(row, part)) {
                        Some(input) => copies.iter().any(|copy| holds(input, copy)),
                        None => naming.get(call).is_some_and(|(_, names_one)| *names_one),
                    };
                    // What a pass has withheld stays so once a fold has taken the file's name, or the list its tool. What another session withheld for a cause of its own is a transient result whatever else it is, so an answer to it comes next.
                    let is_known = !tools.marks(block) && !is_of_an_answer;
                    let brings_one = names_one
                        || (is_known && was_withheld(content, stored, index))
                        || found == Some(&false)
                        || (is_new && reporting_session(row, part).is_some_and(waits));
                    // A call that names the file of its own result has read no earlier one.
                    if takes_its_copy() {
                        copies.extend(saved_copies(row, part));
                    }
                    if is_of_an_answer || brings_one {
                        withheld.insert(index);
                        copies.extend(saved_copies(row, part));
                    }
                    if brings_one && !is_of_an_answer {
                        let calls = bringing.entry(message.mid.clone()).or_default();
                        calls.insert(index, call.to_owned());
                    }
                    if is_of_an_answer && !brings_one && !tools.marks(block) {
                        repeating.insert((message.mid.clone(), index));
                    }
                    if brings_one || tools.marks(block) {
                        is_awaited = true;
                        copies.extend(saved_copies(row, part));
                        // The provider ran the tool within the step, and what stands behind the result answers it.
                        if *provider_executed && is_the_models {
                            (is_withheld, says) = (true, false);
                        } else {
                            opens_the_next = true;
                        }
                    }
                    if !brings_one && lets_go(index, block) && own() {
                        // The next step answers what a call of this one brought. What the provider ran is answered by what the
                        // same step says behind it, or else by the next one too.
                        let is_here = *provider_executed;
                        freed =
                            freed.max(step + usize::from(is_the_models && !is_here && ends(index)));
                        (says, has_ended) = (says && !is_here, has_ended && !is_here);
                    }
                    continue;
                }
                if is_mark(kind, "step-start") {
                    // The step that has ended can be the answer to the result that the stored wait is for.
                    has_answered |= has_ended && step > 0 && freed == step;
                    step += usize::from(std::mem::take(&mut has_ended));
                    is_withheld = is_the_models && is_awaited;
                    (opens_the_next, says, is_behind) = (false, false, false);
                }
                // Where a result of the step ahead is gone, it can be a listed tool's.
                if freed >= step.max(1) && lets_go(index, block) && !is_behind {
                    let is_whole = !open.iter().any(|(_, answered_by)| *answered_by == step);
                    _ = is_whole && withheld.remove(&index);
                }
                if is_withheld {
                    withheld.insert(index);
                }
                is_behind |= withheld.contains(&index);
                if let BlockKind::ToolCall { id, name, .. } = kind
                    && repeats_its_call(name)
                {
                    repeated.insert(execution_id(block, id), withheld.contains(&index));
                }
                if let BlockKind::ToolCall { id, input, .. } = kind {
                    // A later turn can use an id again. Two calls of one message of Pi under one id cannot be told apart by their results.
                    let names_one = copies.iter().any(|copy| holds(input, copy));
                    let answered_by = (step + 1) * usize::from(ends(index));
                    open.push((Some(execution_id(block, id)), answered_by));
                    let named = naming.entry(execution_id(block, id)).or_insert((at, false));
                    *named = (at, names_one || *named == (at, true));
                }
                says |= !matches!(kind, BlockKind::Opaque(_));
                has_ended |=
                    is_the_models && says && (!is_broken_off || is_mark(kind, "step-finish"));
                // What broke off behind a step that has its own end is a later one.
                if is_withheld && says && (!is_broken_off || is_mark(kind, "step-finish")) {
                    (is_awaited, has_answered) = (opens_the_next, true);
                }
            }
            if !withheld.is_empty() {
                blocks.insert(message.mid.clone(), withheld);
            }
            // The stored wait ends with the result that it was for, unless a result of that step is gone.
            // By the kinds of its calls and results alone: one in the place of another is not told, and a text or a mark that
            // came or went is none of them. What a command of the person's has lost is answered in the step under way.
            let is_one = |tag: &&str| tag.starts_with("tool_");
            let mut has = content.iter().map(|one| one.kind().tag()).filter(is_one);
            let mut had = stored.iter().map(|one| &*one.kind_tag).filter(is_one);
            if had.any(|part| has.next() != Some(part)) {
                open.push((None, step + usize::from(has_ended)));
            }
            let is_freed = freed >= step.max(1) && !open.iter().any(|(_, by)| *by >= step.max(1));
            is_awaited |= resumes_at == Some(at + 1) && !has_answered && !is_freed;
        }
        let has_a_mark = known.values().flatten().any(|block| block.unread_list);
        let newest = messages.last().map(|message| place_of(&message.mid));
        let newest = newest.or_else(|| last.waits_behind.map(str::to_owned));
        for mid in &summaries {
            blocks.entry(mid.clone()).or_default();
        }
        let unread = (tools.is_unread() || has_a_mark && read.is_none()).then(|| {
            let (read, stored) = (tools.as_read(), known.clone());
            let (part, summaries) = (Some(&read), summaries.clone());
            let staying = Self::walk(messages, native, tools, known, last, waits, part, summaries);
            Arc::new(Unread {
                read,
                staying,
                stored,
            })
        });
        Self {
            blocks: Arc::new(blocks),
            bringing: Arc::new(bringing),
            repeating: Arc::new(repeating),
            summaries: Arc::new(summaries),
            not_ended: Arc::new(not_ended),
            waits_behind: newest.filter(|_| is_awaited),
            unread,
        }
    }

    /// Marks those words of `identities`, of the blocks in `content` of the message `mid`, that stand for want of a readable list
    /// alone. Where an earlier pass has stored the block's `own` digest, that stands beside the mark: no word is written over it.
    pub(crate) fn mark_unread(
        &self,
        mid: &str,
        content: &[WireBlock],
        identities: &mut [BlockIdentity],
        own: impl Fn(usize) -> Option<String>,
    ) {
        let Some(unread) = &self.unread else {
            return;
        };
        let stored = unread.stored.get(mid).map_or(&[][..], Vec::as_slice);
        for (index, identity) in identities.iter_mut().enumerate() {
            let stays = match content.get(index) {
                Some(block) => unread.read.marks(block) || unread.staying.hold(mid, index),
                None => unread.staying.include(mid),
            };
            identity.unread_list = is_the_word(identity) && !stays;
            let kept = stored.get(index).filter(|_| identity.unread_list);
            if let Some(kept) =
                kept.and_then(|kept| own(index).filter(|own| *own == kept.byte_fingerprint))
            {
                identity.byte_fingerprint = kept;
            }
        }
    }

    /// The answers in the window of `request`, by what `store` holds of its session and by what was withheld `ahead` of that ([`withheld_ahead`]), and the harness's own summaries in it. A session that has withheld nothing on a route that lists no tool has neither, whoever asks, unless another session withheld a call of its window.
    pub(crate) fn in_window(
        store: &MemoryStore,
        request: &TransformRequest,
        meta: &ModuleMeta,
        (keys, mut ahead): (&[String], BTreeMap<String, bool>),
        native: &[Arc<Value>],
    ) -> Result<Self, MemoryStoreError> {
        let tools = &request.transient_tools;
        if tools.is_empty() && !meta.has_withheld && ahead.is_empty() {
            return Ok(Self::default());
        }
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
        // A message that has no id of its own, or is synthetic, is not known again by what is stored of it, and the word of a result that repeats its call does not say whether the list named its tool.
        let repeats = |block: &WireBlock| matches!(block.kind(), BlockKind::ToolResult { tool_name, .. } if repeats_its_call(tool_name));
        let unknown = (request.messages.iter()).filter(|it| {
            it.ck.meta.synthetic
                || codec::opencode::is_hashed_key(&it.mid)
                || it.ck.content().iter().any(repeats)
        });
        // A cause of its own that another session had goes ahead of this one's word that the result only repeats its call.
        let own = withheld_ahead(store, keys, Some(&request.session_id), unknown)?;
        for (call, repeats) in own {
            *ahead.entry(call).or_insert(true) &= repeats;
        }
        last.withheld_ahead = Some(&ahead).filter(|ahead| !ahead.is_empty());
        // A state that cannot be read counts as one that waits.
        // A call that another session withheld turns the rule on a subagent's report on for no other result of this window.
        let has_rule = !tools.is_empty() || meta.has_withheld;
        let waits = |session: &str| has_rule && store.load_transient_wait(session).unwrap_or(true);
        // Each walk of the pass is told the same of one session.
        let asked = std::cell::RefCell::new(BTreeMap::new());
        let waits =
            |id: &str| *(asked.borrow_mut().entry(id.to_owned())).or_insert_with(|| waits(id));
        let profile = SerializerProfile::parse(&request.serializer_profile);
        let summaries = native.iter().filter_map(|row| {
            let profile = profile.filter(|profile| codec::is_harness_summary(*profile, row))?;
            Some(codec::native_id(profile, row, tools)?.into_owned())
        });
        let (summaries, messages) = (summaries.collect(), &request.messages);
        Ok(Self::walk(
            messages, native, tools, &known, last, &waits, None, summaries,
        ))
    }

    /// The rows of `window`, OpenCode's or Pi's, without the harness's own summaries and without what the model said in the answers, and how many rows hold something else that is withheld. The results of an answer's calls stay, but for a to-do list. A `question` call keeps what it asked and its result, by which the person's typed answer is told, under the mark that no unit is made of the result itself ([`IS_WITHHELD`]). A result of OpenCode that brings what a transient one held has the mark too, and the rest of its message stays where that is no answer.
    pub(crate) fn cut_from(
        &self,
        mut window: Vec<Arc<Value>>,
        profile: SerializerProfile,
        tools: &TransientTools,
    ) -> (Vec<Arc<Value>>, usize) {
        let mut answers = 0;
        if self.is_empty() {
            return (window, answers);
        }
        let id_of = |row: &Value| Some(codec::native_id(profile, row, tools)?.into_owned());
        window.retain(|row| !id_of(row).is_some_and(|id| self.is_a_summary(&id)));
        // No unit comes of a result of Pi's that goes with its call or brings what a transient one held. A row of Pi holds one
        // result alone, so it goes whole, with the list that a to-do result keeps in its `details`, and is counted here alone.
        let all = window.len();
        window.retain(|row| {
            row.pointer("/message/role") != Some(&Value::from("toolResult"))
                || row.get("parts").is_some()
                || !id_of(row).is_some_and(|id| self.include(&id))
        });
        answers += all - window.len();
        for row in &mut window {
            let Some(mid) = id_of(row).filter(|mid| self.include(mid)) else {
                continue;
            };
            // No source is made of a shell line of Pi, so none is left out. A row with parts is OpenCode's, whatever else it
            // holds.
            let role = row.pointer("/message/role").and_then(Value::as_str);
            if role == Some("bashExecution") && row.get("parts").is_none() {
                continue;
            }
            answers += 1;
            let row = Arc::make_mut(row);
            let parts = row.get_mut("parts").and_then(Value::as_array_mut);
            if let Some((parts, calls)) = parts.zip(self.bringing.get(&mid)) {
                let is_one = |id: &str| calls.values().any(|call| call == id);
                for part in parts {
                    if part["callID"].as_str().is_some_and(is_one) {
                        part[IS_WITHHELD] = Value::Bool(true);
                    }
                }
                if !self.is_an_answer(&mid) {
                    continue;
                }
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
        let of_stored = |block: &BlockIdentity| {
            size_of_val(block) + block.kind_tag.capacity() + block.byte_fingerprint.capacity()
        };
        let of_unread = |unread: &Arc<Unread>| {
            let mids = unread.stored.keys().map(String::capacity).sum::<usize>();
            let blocks = unread.stored.values().flatten().map(of_stored);
            unread.staying.heap_bytes() + mids + blocks.sum::<usize>()
        };
        let calls = self.bringing.values().flat_map(BTreeMap::values);
        let repeating = self.repeating.iter().map(|(mid, _)| mid);
        let ids = (self.bringing.keys()).chain(calls.clone()).chain(repeating);
        let mids = self.not_ended.iter().chain(&*self.summaries);
        5 * ARC_ALLOCATION_OVERHEAD_BYTES
            + self.unread.as_ref().map_or(0, of_unread)
            + btree_map_allocation_bytes::<String, BTreeMap<usize, String>>(self.bringing.len())
            + btree_map_allocation_bytes::<(String, usize), ()>(self.repeating.len())
            + btree_map_allocation_bytes::<usize, String>(calls.count())
            + ids.map(String::capacity).sum::<usize>()
            + btree_map_allocation_bytes::<String, BTreeSet<usize>>(self.blocks.len())
            + self.blocks.iter().map(of_message).sum::<usize>()
            + btree_map_allocation_bytes::<String, ()>(self.not_ended.len())
            + btree_map_allocation_bytes::<String, ()>(self.summaries.len())
            + mids.map(String::capacity).sum::<usize>()
            + self.waits_behind.as_ref().map_or(0, String::capacity)
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }

    /// The ids of the messages that hold something withheld.
    #[cfg(test)]
    pub(crate) fn mids(&self) -> impl Iterator<Item = &str> {
        self.blocks.keys().map(String::as_str)
    }

    /// Whether the block at `index` of the message `mid` is withheld.
    pub(crate) fn hold(&self, mid: &str, index: usize) -> bool {
        self.is_a_summary(mid)
            || (self.blocks.get(mid)).is_some_and(|blocks| blocks.contains(&index))
    }

    /// Whether the block at `index` of `mid`, which is withheld, stays so behind the repair of a list that cannot be read.
    fn withholds_for_good(&self, mid: &str, index: usize, block: &WireBlock) -> bool {
        let stays =
            |unread: &Arc<Unread>| unread.read.marks(block) || unread.staying.hold(mid, index);
        self.unread.as_ref().is_none_or(stays)
    }

    /// Whether the result at `index` of `mid` is withheld for nothing but that it repeats an answer's call, as far as that stays.
    fn only_repeats(&self, mid: &str, index: usize) -> bool {
        let staying = self.unread.as_ref().map_or(self, |unread| &unread.staying);
        staying.repeating.contains(&(mid.to_owned(), index))
    }

    /// Whether the message `mid` is a summary that the harness made itself and that this window withholds.
    pub(crate) fn is_a_summary(&self, mid: &str) -> bool {
        self.summaries.contains(mid)
    }

    /// Whether something of the message `mid` is withheld here, or it is an answer without a block or a harness's own summary.
    pub(crate) fn include(&self, mid: &str) -> bool {
        self.blocks.contains_key(mid)
    }

    /// Whether the message `mid` is an answer, or holds one, or the result of its to-do call, or is a transient shell line or a harness's own summary that is withheld. One in which nothing is withheld but a result that brings what a transient one held is none.
    pub(crate) fn is_an_answer(&self, mid: &str) -> bool {
        let bringing = self.bringing.get(mid).map_or(0, BTreeMap::len);
        self.is_a_summary(mid)
            || (self.blocks.get(mid))
                .is_some_and(|blocks| blocks.is_empty() || blocks.len() > bringing)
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
                Some((first, _)) => Some(first),
                None => meta.first_message_digest.as_deref(),
            }
            .filter(|first| first.len() >= 8),
            is_reset: kept.is_some(),
            withheld_ahead: None,
        }
    }

    /// Whether `messages` begin with the first message of the harness's array, so that nothing has left the window.
    fn begins_whole(&self, messages: &[Arc<IngressMessage>]) -> bool {
        let front = front_of(messages).filter(|front| !is_a_summary(front));
        let digest = front.map(|front| id_digest(&front.mid));
        digest.is_some_and(|digest| self.first.is_some_and(|first| digest.starts_with(first)))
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
        let is_compacted = front_of(messages).is_some_and(is_a_summary);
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

/// The first message of a window that counts. OpenCode's own compaction message holds no block, so it can stand behind that.
fn front_of(messages: &[Arc<IngressMessage>]) -> Option<&Arc<IngressMessage>> {
    messages.iter().find(|one| !one.ck.content().is_empty())
}

/// Whether `message` is what a harness's own compaction leaves at the front.
fn is_a_summary(message: &Arc<IngressMessage>) -> bool {
    message.ck.meta.summary || codec::pi::is_reserved_id(&message.mid)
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

/// What a memory or note write says of the results that the step answers which makes it: their tools, each tool that one of
/// them called or whose saved output it read, and the sessions of the subagents whose reports are among them (Section 7.21 of
/// `docs/host-wire-protocol.md`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Answers {
    results: Vec<String>,
    pub(crate) tools: Vec<String>,
    sessions: Vec<String>,
}

/// Reads the member `answers` and holds it to its bounds.
pub(crate) fn read_answers<'de, D: Deserializer<'de>>(
    member: D,
) -> Result<Option<Answers>, D::Error> {
    // By itself a struct is read from an array too.
    let member = Value::Object(Deserialize::deserialize(member)?);
    let answers: Answers = serde_json::from_value(member).map_err(D::Error::custom)?;
    for list in [&answers.results, &answers.tools, &answers.sessions] {
        if list.len() > MAX_ANSWERED || list.iter().any(|text| text.len() > MAX_ENTRY_BYTES) {
            return Err(D::Error::custom("answers is beyond its bounds"));
        }
    }
    Ok(Some(answers))
}

impl Answers {
    /// The sessions among them that wait for the answer to a transient result, or `None` where a pass has withheld one of the
    /// results in `session`, which stays so whatever the list names later, or the store cannot tell.
    pub(crate) fn waiting(self, store: &MemoryStore, session: &str) -> Option<Vec<String>> {
        let places = || self.results.iter().filter_map(|at| at.rsplit_once('#'));
        let mids: Vec<_> = places().map(|(mid, _)| mid).collect();
        let known = store.load_block_identities(session, &mids).ok()?;
        for (mid, place) in places() {
            let blocks = known.get(mid).into_iter().flatten();
            let mut results = blocks.filter(|at| at.kind_tag == "tool_result");
            if (place.parse().ok()).is_some_and(|at| results.nth(at).is_some_and(is_held)) {
                return None;
            }
        }
        let waits = |one: &String| store.load_transient_wait(one).unwrap_or(true);
        Some(self.sessions.into_iter().filter(waits).collect())
    }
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

/// Whether the stored identity of a block holds the word that stays whatever the list names later.
pub(crate) fn is_held(stored: &BlockIdentity) -> bool {
    is_the_word(stored) && !stored.unread_list
}

/// Whether the stored identity is of what the model said in a transient answer. A digest beside the mark of an unreadable list tells of one too.
fn is_of_an_answer(stored: &BlockIdentity) -> bool {
    stored.kind_tag != "tool_result" && (is_the_word(stored) || stored.unread_list)
}

/// The digest by which the store names the call of a result, in hex: of the JSON array of its id, as the harness wrote it where the codec shortened that, and of the name of its tool as the result itself holds it. Stored rows go by this exact form, so a change of it forgets them. `None` for any other block.
fn call_digest(block: &WireBlock) -> Option<String> {
    let BlockKind::ToolResult { id, tool_name, .. } = block.kind() else {
        return None;
    };
    Some(digest_of_call(execution_id(block, id), tool_name))
}

fn digest_of_call(id: &str, tool: &str) -> String {
    let call = serde_json::to_string(&[id, tool]).expect("two strings are serializable");
    crate::wire::fingerprint(&call)
}

/// The key of the digests that a pass stores on a route of `project`, by its digest, that names `person`, or nobody.
pub(crate) fn keeper_key(project: &str, person: Option<&str>) -> String {
    person.map_or_else(
        || project.to_owned(),
        |person| format!("{project}:{person}"),
    )
}

/// The keys under which a route asks: those of the calls that its own person withheld, and those of a route that names nobody.
pub(crate) fn keeper_keys(reader: &ProjectBinding) -> Vec<String> {
    let keys = [None, reader.principal_term()].map(|person| keeper_key(reader.digest(), person));
    keys.into_iter()
        .take(1 + usize::from(reader.principal_term().is_some()))
        .collect()
}

/// What a hand-in says that a message of the model's or a to-do list answers: the call of each result, by the id and the tool that the harness gives it (Section 7.9 of `docs/host-wire-protocol.md`). Read into the digests by which the store knows a call.
pub(crate) fn read_answered<'de, D: Deserializer<'de>>(
    member: D,
) -> Result<BTreeSet<String>, D::Error> {
    let calls = Vec::<BTreeMap<String, String>>::deserialize(member)?;
    let digest = |call: &BTreeMap<String, String>| {
        let (id, tool) = (call.get("id")?, call.get("tool")?);
        let is_one = call.len() == 2 && id.len().max(tool.len()) <= MAX_ENTRY_BYTES;
        is_one.then(|| digest_of_call(id, tool))
    };
    let calls = Some(calls).filter(|calls| calls.len() <= MAX_ANSWERED);
    let digests = calls.and_then(|calls| calls.iter().map(digest).collect());
    digests
        .ok_or_else(|| D::Error::custom("answered_calls is of another form or beyond its bounds"))
}

/// Whether a to-do list answers a result that a pass has withheld: `answers` holds the calls that its step says it answers. One that was withheld only because it repeats its call says nothing of the list.
pub(crate) fn answers_withheld(
    store: &MemoryStore,
    reader: &ProjectBinding,
    answers: &BTreeSet<String>,
) -> Result<bool, MemoryStoreError> {
    let withheld = store.withheld_among(&keeper_keys(reader), None, answers)?;
    Ok(withheld.values().any(|repeats| !repeats))
}

/// The calls whose results `projection` withholds for a cause that stays, and of each whether that is alone that it repeats an answer's call. A synthetic message has no stored identity.
pub(crate) fn withheld_calls(
    projection: &FlatProjection,
    request: &TransformRequest,
) -> BTreeMap<String, bool> {
    let answers = &request.transient_answers;
    let transient = projection.blocks.iter().filter(|block| block.transient);
    let withheld = transient.filter(|block| {
        let message = projection.identity_by_mid.get(&block.mid);
        let own = message.and_then(|blocks| blocks.get(block.block_index));
        own.map_or_else(
            || answers.withholds_for_good(&block.mid, block.block_index, &block.wire),
            is_held,
        )
    });
    let mut calls = BTreeMap::new();
    for block in withheld {
        if let Some(call) = call_digest(&block.wire) {
            let repeats = answers.only_repeats(&block.mid, block.block_index);
            *calls.entry(call).or_insert(true) &= repeats;
        }
    }
    calls
}

/// The calls in `messages`, of the window of a pass that asks, whose results some session under one of `keys` ([`keeper_keys`]) has withheld, or `by` has where it names one. It asks for nothing where the window has no result. A pass asks until the store has seen the end of its session's array ([`ModuleMeta::end_unseen`]): the first pass of a fork, a clone and an edit does, and so does each later one while its windows are cut.
pub(crate) fn withheld_ahead<'m>(
    store: &MemoryStore,
    keys: &[String],
    by: Option<&str>,
    messages: impl Iterator<Item = &'m Arc<IngressMessage>>,
) -> Result<BTreeMap<String, bool>, MemoryStoreError> {
    // Each key by which the store can know a call, and the call.
    let mut calls = BTreeMap::new();
    for message in messages {
        let mut before = None;
        for (index, block) in message.ck.content().iter().enumerate() {
            if matches!(block.kind(), BlockKind::ToolCall { .. }) {
                before = Some(block);
            }
            let Some(call) = call_digest(block) else {
                continue;
            };
            if by.is_none() {
                let before = before.map(crate::wire::block_digest);
                let keys = memory_store::earlier_word_keys(&message.mid, index, before.as_deref());
                calls.extend(keys.into_iter().map(|key| (key, call.clone())));
            }
            calls.insert(call.clone(), call);
        }
    }
    let found = store.withheld_among(keys, by, &calls.keys().cloned().collect())?;
    let mut withheld = BTreeMap::new();
    for (key, repeats) in found {
        *withheld.entry(calls[&key].clone()).or_insert(true) &= repeats;
    }
    Ok(withheld)
}

/// The native rows of `request`, for the walk and for source capture. Both tell a row of OpenCode by its parts, and one of Pi's has none, so what stands there in a row of Pi is left out.
pub(crate) fn native_rows(request: &TransformRequest, is_pis: bool) -> Vec<Arc<Value>> {
    let mut rows = request.native_messages.clone().unwrap_or_default();
    for row in (rows.iter_mut()).filter(|row| is_pis && row.get("parts").is_some()) {
        if let Value::Object(row) = Arc::make_mut(row) {
            row.remove("parts");
        }
    }
    rows
}

/// Whether the blocks of `content` are those that a pass has `stored`, and what came behind them.
fn line_up(content: &[WireBlock], stored: &[BlockIdentity]) -> bool {
    let mut both = stored.iter().zip(content);
    stored.len() <= content.len()
        && both.all(|(stored, block)| stored.kind_tag == block.kind().tag())
}

/// Whether a pass has `stored` the fixed word of the result at `index` of `content`, without the mark of an unreadable list. Where a block was taken out or put in since, it is one that the word of any result there can be of.
fn was_withheld(content: &[WireBlock], stored: &[BlockIdentity], index: usize) -> bool {
    let is_one = |at: &BlockIdentity| at.kind_tag == "tool_result" && is_held(at);
    match line_up(content, stored) {
        true => stored.get(index).is_some_and(is_one),
        false => stored.iter().any(is_one),
    }
}

/// The blocks of `content` that stand in an answer by the word that an earlier pass has `stored` of it, under any role: each behind such a block in its step. Where a block was taken out or put in since, so that the kinds do not line up, each that the model said is one. A shell line and what was read of a given file go by the list, so their own word says nothing. A message of the person's, or one that holds such a block, is an answer only where every word stored of it is an answer's: another can be that of a file, which an edit has moved or taken out. Beside such a block the kinds have to line up too, but for a word that no file leaves, as of a call.
fn withheld_before(message: &IngressMessage, stored: &[BlockIdentity]) -> BTreeSet<usize> {
    let content = message.ck.content();
    let goes_by_the_list = |block: &WireBlock| block.result_place().is_some();
    let is_said = |index: usize| {
        stored.get(index).is_some_and(is_of_an_answer)
            && !content.get(index).is_some_and(goes_by_the_list)
    };
    let lines_up = line_up(content, stored);
    let holds_one = content.iter().any(goes_by_the_list);
    let can_be_a_files =
        |at: &BlockIdentity| ["text", "media", "tool_result"].contains(&&*at.kind_tag);
    let is_all_said = (stored.iter()).all(|at| at.kind_tag == "tool_result" || is_of_an_answer(at))
        && (lines_up || !holds_one || !stored.iter().all(can_be_a_files));
    let is_a_persons = holds_one || message.ck.role == "user";
    if !(0..stored.len()).any(is_said) || (is_a_persons && !is_all_said) {
        return BTreeSet::new();
    }
    let mut is_behind = false;
    let said = content.iter().enumerate().filter(|(index, block)| {
        is_behind &= !is_mark(block.kind(), "step-start");
        is_behind |= is_said(*index);
        (is_behind || !lines_up) && !matches!(block.kind(), BlockKind::ToolResult { .. })
    });
    said.map(|(index, _)| index).collect()
}

/// The files that `row` names as those of the whole result of `call`, or of a shell line, whether or not it shows that shortened. A tool's own output can hold the form of a notice, so what cannot be a file's whole path is none.
fn saved_copies<'r>(row: Option<&'r Value>, call: (&str, usize)) -> Vec<&'r str> {
    let parts = row.and_then(|row| row.get("parts"));
    let mut copies = match row.and_then(|row| row.get("message")) {
        Some(message) if parts.is_none() => codec::pi::saved_copies(message),
        _ => Vec::from_iter(row.and_then(|row| codec::opencode::saved_copy(row, call))),
    };
    copies.retain(|copy| Path::new(copy).is_absolute() && Path::new(copy).file_name().is_some());
    copies
}

/// The session of the subagent whose answer the result of `call` in `row` brings, where the harness names one.
fn reporting_session<'r>(row: Option<&'r Value>, call: (&str, usize)) -> Option<&'r str> {
    codec::opencode::reporting_session(row?, call)
}

/// Whether a text of a call's `arguments` holds `path`.
fn holds(arguments: &Value, path: &str) -> bool {
    match arguments {
        Value::String(text) => text.contains(path),
        Value::Array(items) => items.iter().any(|item| holds(item, path)),
        Value::Object(fields) => fields.values().any(|value| holds(value, path)),
        _ => false,
    }
}

/// The id of `row`, a native row of OpenCode or Pi, as its codec gives it to the message. A row with parts is OpenCode's, whatever else it holds.
fn row_id<'r>(row: &'r Value, tools: &TransientTools) -> Option<Cow<'r, str>> {
    match row.get("message").filter(|_| row.get("parts").is_none()) {
        Some(_) => codec::pi::row_id(row).map(Cow::Borrowed),
        None => Some(codec::opencode::message_key(row, tools)),
    }
}

/// Whether `row`, a native row of OpenCode or Pi, is of a step that the model did not end: the person aborted it in Pi, or its process ended in OpenCode. A step that failed or was aborted in OpenCode has the codec's own mark. A row with a message and no parts is Pi's and each other row is OpenCode's, whatever else it holds, as in [`row_id`].
fn is_not_ended(row: &Value) -> bool {
    let pis = row.get("message").filter(|_| row.get("parts").is_none());
    pis.is_some_and(|pis| pis.get("stopReason").and_then(Value::as_str) == Some("aborted"))
        || (pis.is_none()
            && row.pointer("/info/role").and_then(Value::as_str) == Some("assistant")
            && row
                .pointer("/info/time/completed")
                .and_then(Value::as_f64)
                .is_none())
}

/// Whether `row` is an assistant's in Pi whose content is a text and no list, or a list of nothing. The codec gives it no block, and source capture reads the text. Such a row of OpenCode can be of a request that the provider refused. A row with parts is none of Pi's.
fn has_no_block(row: &Value) -> bool {
    let content = row.pointer("/message/content");
    content.is_some_and(|content| content.is_string() || content == &Value::Array(Vec::new()))
        && row.pointer("/message/role").and_then(Value::as_str) == Some("assistant")
        && row.get("parts").is_none()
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
