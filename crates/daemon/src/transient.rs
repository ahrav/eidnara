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
//! row and the summarizer have the line with its output's size in the output's place, or whole where it gave none.
//!
//! The model's first answer to a transient result is transient too, whole ([`TransientAnswers`]). So is a result that brings
//! what a transient one held: that of a later call whose arguments name the file that the harness's row of a transient result
//! ahead of it in the window names as that of the whole, and the report of a subagent whose session still waits for the
//! answer to one.
//!
//! A line of a transient result that comes back behind it, word for word, is cut out of what is kept ([`repeated_lines`]).
//!
//! `retention.transient_scope` says how far this reaches in a session. Under `"session"` the wait for the first answer
//! does not end: each later step of the model is a transient answer, and each later result one that brings what a
//! transient one held, until the session ends.

use std::borrow::Cow;
use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use memory_store::{BlockIdentity, MemoryStore, MemoryStoreError, ModuleMeta, TagRow};
use regex::Regex;
use serde_json::Value;

use crate::codec;
use crate::injection::{id_digest, is_prompt};
use crate::memory_capture::execution_id;
use crate::repeated_lines::{self, Cuts, Lines, Look, Looked, strings, texts_of};
use crate::retained_size::{ARC_ALLOCATION_OVERHEAD_BYTES, btree_map_allocation_bytes};
use crate::tool_vocabulary::{QUESTION_TOOL, is_injected_todo_tool, repeats_its_call};
use crate::transform::{TransformRequest, carries_synthetic_todo};
use crate::wire::{BlockKind, IngressMessage, WireBlock, split_block_id};

/// Stands in a row where the SHA-256 of a block's canonical bytes stands for any other block. The Kernel takes it there in an origin of a review.
pub(crate) use kernel::TRANSIENT_DIGEST;

/// Stands there for a block that repeats a line of a transient result, so that no later pass takes it for an answer.
pub(crate) const REPEATS: &str = "transient-line";

/// Stands on a tool part of a cut row whose result is no source unit, while what the person typed into it still is one.
pub(crate) const IS_WITHHELD: &str = "eidnara-withheld";

/// The name that a codec gives a tool whose record names none.
pub(crate) const UNNAMED_TOOL: &str = "tool";
/// The tool whose result the output of a shell line is that the user ran.
const SHELL_TOOL: &str = "bash";

/// The two paths that refuse a write made while a transient result waits for its answer: the memory tool's, a `kernel.commit`, and the note tool's.
pub(crate) const MEMORY_WRITE: &str = "memory_write";
pub(crate) const NOTE_WRITE: &str = "note_write";
/// What the note tool answers there. The plugins print the same sentence for the memory tool's refusal (`MEMORY_STATE_GUIDANCE` in `kernel-client/state.ts`).
pub(crate) const REFUSED_WRITE: &str = "Nothing was written, because this request holds the result of a tool whose results the user's configuration keeps out of Eidnara; answer first, then make the write in a later turn and leave out everything that this result told you.";
/// What both answer where the list holds to the session's end, so that no later turn's write is taken (`REFUSED_TO_THE_END` in `kernel-client/state.ts`).
const REFUSED_TO_THE_END: &str = "Nothing was written. The user's configuration keeps the result of a tool that this session called out of Eidnara, and a memory or a note could repeat it. Answer first, then try the write once in a later turn, without anything that the result told you. If that is refused as well, do not try again unless the user asks for it: the refusal can hold for the rest of the session.";

const MAX_ENTRIES: usize = 64;
const MAX_ENTRY_BYTES: usize = 256;
const NO_NAME: &str = "is not a tool name of 1 to 256 bytes, or the beginning of one with a single * behind it, without control characters or {env:} or {file:} references";
/// The warning on a scope that is neither value, behind the file's path, in the plugins' words too.
const NO_SCOPE: &str = "/retention/transient_scope is neither \"answer\" nor \"session\", so it counts as \"session\": from the first result of a tool in retention.transient_tools on, Eidnara keeps nothing that the agent or a tool says in a session, until you repair the file and start your harness again";

/// The transient tools of a route, and which paths have told the log that they left a result of one out.
#[derive(Debug, Clone, Default)]
pub struct TransientTools {
    /// Tool names, and beginnings of them that end in `*`. A file cannot hold the empty beginning, which is every name's.
    names: Arc<[String]>,
    /// Whether `retention.transient_scope` is `"session"`, or counts as that: behind the first transient result of a session no step of the model and no tool result is kept until the session ends.
    to_the_end: bool,
    told: Arc<Mutex<BTreeSet<&'static str>>>,
}

/// Two routes of one list and one scope are configured the same, whatever each has told the log.
impl PartialEq for TransientTools {
    fn eq(&self, other: &Self) -> bool {
        self.names == other.names && self.to_the_end == other.to_the_end
    }
}

impl TransientTools {
    fn of(names: impl Into<Arc<[String]>>, to_the_end: bool) -> Self {
        let (names, told) = (names.into(), Arc::default());
        Self {
            names,
            to_the_end,
            told,
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.names.is_empty()
    }

    /// Every tool, under the scope of the answer: what holds where the list cannot be read and nothing names the scope.
    pub(crate) fn every() -> Self {
        Self::of(["*".to_owned()], false)
    }

    /// No tool, for a projection whose blocks reach no row.
    pub(crate) fn none() -> &'static Self {
        static NONE: LazyLock<TransientTools> = LazyLock::new(TransientTools::default);
        &NONE
    }

    /// The list and the scope of `tier`, a user's file as it was read, with what a warning says of it behind the file's path
    /// where one of the two cannot be read. A document without the keys lists none, under the scope of the answer. A scope of
    /// another value counts as `"session"` and leaves the list as it reads, and a list that cannot be read is every tool
    /// under the scope that its key gives. Where the file is no object, or its `retention` is none, the scope goes by
    /// `names_scope`: whether the file's text holds the key's name, or could not be read.
    pub(crate) fn read(tier: Option<&Value>, names_scope: bool) -> (Self, Option<String>) {
        let every = |to_the_end, cause: &str| {
            let tools = Self {
                to_the_end,
                ..Self::every()
            };
            (tools, Some(unread_line(cause, to_the_end)))
        };
        let Some(tier) = tier.and_then(Value::as_object) else {
            return every(names_scope, "the file does not read as a JSON object");
        };
        let Some(retention) = tier.get("retention") else {
            return Default::default();
        };
        let Some(retention) = retention.as_object() else {
            return every(names_scope, "/retention is not an object");
        };
        // A misspelled key can be the list that the user wrote, or the scope.
        let is_known = |key: &String| key == "transient_tools" || key == "transient_scope";
        if !retention.keys().all(is_known) {
            return every(true, "/retention holds a key that the schema does not hold");
        }
        let scope = retention.get("transient_scope").map(Value::as_str);
        let to_the_end = !matches!(scope, None | Some(Some("answer")));
        match names(retention.get("transient_tools")) {
            Ok(names) => {
                let is_neither = to_the_end && scope != Some(Some("session"));
                let fault = is_neither.then(|| NO_SCOPE.to_owned());
                (Self::of(names, to_the_end), fault)
            }
            Err(cause) => every(to_the_end, &cause),
        }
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
    /// tool that called one, or a shell line of the user's where [`SHELL_TOOL`] is listed.
    pub(crate) fn marks(&self, block: &WireBlock) -> bool {
        match block.kind() {
            BlockKind::ToolResult { tool_name, .. } => {
                let called_tools = block.called_tools.iter().map(String::as_str);
                self.match_a_result(tool_name, called_tools)
            }
            _ => block.shell_output.is_some() && self.matches(SHELL_TOOL),
        }
    }

    /// Lists the tools of `other` too, under the wider scope of the two. Where `other` lists every tool, that is the list.
    pub(crate) fn add(&mut self, other: &Self) {
        let new = other.names.iter().filter(|name| !self.matches(name));
        self.names = match other.names.iter().any(|name| name == "*") {
            true => Arc::clone(&other.names),
            false => self.names.iter().chain(new).cloned().collect(),
        };
        self.to_the_end |= other.to_the_end;
    }

    /// What the note tool answers to a write that is refused beside a transient result of this list.
    pub(crate) fn refusal(&self) -> &'static str {
        match self.to_the_end {
            true => REFUSED_TO_THE_END,
            false => REFUSED_WRITE,
        }
    }

    /// The same list for a route that has told the log nothing yet.
    pub(crate) fn for_a_route(&self) -> Self {
        Self::of(Arc::clone(&self.names), self.to_the_end)
    }

    /// Takes down that the log is told of `path`, and answers whether that is the route's first time.
    pub(crate) fn note_told(&self, path: &'static str) -> bool {
        let mut told = self.told.lock().unwrap_or_else(PoisonError::into_inner);
        told.insert(path)
    }

    /// `record`, a native row of OpenCode or Pi, without what it holds of the results of these tools, or `None` where it
    /// holds none. What stays of a call is its ids, its name, its input, its state and its times. Of a result of Pi's, the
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
        let parts = record
            .get("parts")
            .and_then(Value::as_array)
            .into_iter()
            .flatten();
        (parts
            .chain(record.get("message"))
            .any(|part| self.holds_a_result(part)))
        .then(|| without(self, record, false, false))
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

/// The transient answers of one window. A transient answer is the first assistant message, or the first step of one that holds several, that the model made behind a transient result: of it no text, no reasoning, no argument of a call and no digest is kept. A result that brings what a transient one held stands here too, whether or not the list names its own tool.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct TransientAnswers {
    /// The indexes of what is withheld, by the id of the message that holds it: an answer's blocks but for the results of its calls, the result of a call that it repeats ([`repeats_its_call`]), a shell line of the user's that is a transient result, and a result that brings what a transient one held.
    blocks: Arc<BTreeMap<String, BTreeSet<usize>>>,
    /// The calls whose results bring what a transient one held, or were withheld under an earlier list, by the id of the message that holds the result and the result's index there. One that repeats an answer's call is not among them.
    bringing: Arc<BTreeMap<String, BTreeMap<usize, String>>>,
    /// The ids of the assistant messages whose step the model did not end ([`is_not_ended`]).
    not_ended: Arc<BTreeSet<String>>,
    /// What repeats a line of a transient result ahead of it, by the id of the message. No such block is withheld.
    repeats: Arc<BTreeMap<String, Arc<Cuts>>>,
    /// What the pass's look found, for the passes behind it.
    pub(crate) looked: Arc<Looked>,
    /// The [`place_of`] the window's last message, where the window holds a transient result that no assistant message answers.
    pub(crate) waits_behind: Option<String>,
    /// Whether that wait is one that does not end, under the scope of the session.
    is_latched: bool,
}

impl TransientAnswers {
    /// [`Self::walk`] where no subagent's session waits.
    #[cfg(test)]
    pub(crate) fn of(
        messages: &[Arc<IngressMessage>],
        native: &[Arc<Value>],
        tools: &TransientTools,
        known: &BTreeMap<String, Vec<BlockIdentity>>,
        last: LastWindow<'_>,
    ) -> Self {
        let none = Looked::new();
        let (no, rows) = (|_: &str| false, || -> &[TagRow] { &[] });
        Self::walk(messages, native, tools, known, last, &none, &no, &rows)
    }

    /// Walks `messages` in their order. `native` holds the harness's own rows. `known` holds the stored identities of the messages: where a fold, or the harness's own compaction, has taken the result or a part of its run, the answer is known by the word that a pass has stored of it, also once the user's list leaves its tool out. Without a listed tool there is none. `waits` says whether a session waits for the answer to a transient result. It is asked of the session that a result names as its subagent's until a pass has stored the result, since that session can go on later. `looked` is what the look of the session's last pass in this process found, and `history` gives the session's tag rows, which it reads when it is asked first.
    ///
    /// The person's messages between a result and its answer change nothing, and neither does a step that the provider refused, that the person aborted or that ended with its process: nothing of it is kept, and the next one answers. Under the scope of the session ([`TransientTools::read`]) no answer ends the wait, and each later result but that of a command that the person ran brings what a transient one held.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn walk<'w>(
        messages: &'w [Arc<IngressMessage>],
        native: &[Arc<Value>],
        tools: &TransientTools,
        known: &BTreeMap<String, Vec<BlockIdentity>>,
        last: LastWindow<'_>,
        looked: &'w Looked,
        waits: &dyn Fn(&str) -> bool,
        history: &'w dyn Fn() -> &'w [TagRow],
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
        let resumes_at = last.resumes_at(messages, known, tools.to_the_end);
        let mut is_awaited = resumes_at == Some(0);
        // Under the scope of the session no wait ends: one that the last pass left goes on from where it is awaited again.
        let goes_on_at = resumes_at.filter(|_| tools.to_the_end);
        let mut is_latched = false;
        let mut blocks: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
        // The calls so far whose results repeat them, by the id of their execution, and whether each is withheld.
        let mut repeated: BTreeMap<&str, bool> = BTreeMap::new();
        let rows = native.iter().map(|row| Some((row_id(row, tools)?, &**row)));
        let rows: BTreeMap<_, _> = rows.flatten().collect();
        let mut bringing: BTreeMap<String, BTreeMap<usize, String>> = BTreeMap::new();
        // The files to which the harness saved a transient result so far, those of the results that are kept, and the texts in the arguments of each call.
        let (mut copies, mut kept_copies) = (BTreeSet::new(), BTreeSet::new());
        let mut arguments: BTreeMap<&str, (usize, Vec<&str>)> = BTreeMap::new();
        let mut look = Look::new(looked, history);
        // A kept result that has left the window names a file by the harness's last notice in its stored text. A tool can print such a notice too, and then that file is kept.
        let has_named = |path: &str| {
            history().iter().any(|row| {
                let text = String::from_utf8_lossy(&row.source_bytes);
                let mid = split_block_id(&row.block_id).map_or("", |(mid, _)| mid);
                row.kind == "tool_result"
                    && noticed_copy(&text).is_some_and(|copy| is_path(path, copy))
                    && !messages.iter().any(|message| message.mid == mid)
            })
        };
        let mut repeats = BTreeMap::new();
        for (at, message) in messages.iter().enumerate() {
            is_latched |= goes_on_at.is_some_and(|from| from <= at);
            is_awaited |= is_latched;
            let is_the_models = is_the_models(message) && !commands.contains(&message.mid);
            let is_broken_off = message.ck.meta.errored || not_ended.contains(&message.mid);
            let stored = known.get(&message.mid).map_or(&[][..], Vec::as_slice);
            let content = message.ck.content();
            let row = rows.get(&*message.mid).copied();
            // The word is read of each message but a shell line, which goes by the list: an answer is known by it under any
            // role.
            let is_line = content.iter().any(|block| block.shell_output.is_some());
            let said = if is_line { &[] } else { stored };
            let mut withheld = withheld_before(content, said);
            let mut cuts = Cuts::new();
            let mut is_withheld = is_the_models && is_awaited;
            // Whether a call of the step itself has brought a transient result, which the next step answers.
            let mut opens_the_next = false;
            let (mut says, mut has_answered) = (false, false);
            if is_withheld && bare.contains(&message.mid) {
                blocks.insert(message.mid.clone(), BTreeSet::new());
                (is_awaited, has_answered) = (is_broken_off, !is_broken_off);
            } else if content.is_empty()
                && (stored.iter().any(is_of_an_answer)
                    || stored.iter().any(|at| at.byte_fingerprint == REPEATS)
                    || (bare.contains(&message.mid) && repeats_bare(&mut look, &message.mid, row)))
            {
                blocks.insert(message.mid.clone(), BTreeSet::new());
            }
            for (index, block) in content.iter().enumerate() {
                let kind = block.kind();
                // The message behind which the last pass left such a wait can have gained a step since.
                is_latched |= goes_on_at == Some(at + 1) && stored.get(index).is_none();
                is_awaited |= is_latched;
                if block.shell_output.is_some() && tools.marks(block) {
                    is_awaited = true;
                    is_latched |= tools.to_the_end;
                    withheld.insert(index);
                    copies.extend(saved_copies(row, Default::default()));
                    look.pass_by(block);
                } else if block.shell_output.is_some() {
                    kept_copies.extend(own_copy(row, Default::default(), SHELL_TOOL));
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
                        }
                    };
                    let call = execution_id(block, id);
                    let is_same = |one: &&WireBlock| matches!(one.kind(), BlockKind::ToolResult { id: it, .. } if it == id);
                    let part = (call, content[..index].iter().filter(is_same).count());
                    let is_new = (stored.get(index)).is_none_or(|at| at.kind_tag != "tool_result");
                    // The codec makes no call of a part of OpenCode whose id an earlier message has, so the part itself is asked.
                    let mut texts = Vec::new();
                    match row.and_then(|row| codec::opencode::input(row, part)) {
                        Some(input) => strings(input, &mut texts),
                        None => texts.extend(arguments.get(call).iter().flat_map(|given| &given.1)),
                    }
                    let is_named = |copy: &&str| texts.iter().any(|text| text.contains(copy));
                    let names_one = copies.iter().any(is_named);
                    // No result of the session tells whose a saved file is that a subagent was handed.
                    let is_of_another = |(path, _): (&str, &str)| {
                        let is_it = |copy: &&str| is_path(path, copy);
                        !kept_copies.iter().any(is_it) && !has_named(path)
                    };
                    let report = reporting_session(row, part);
                    // What a pass has withheld stays so once a fold has taken the file's name, or the list its tool.
                    let is_known = !tools.marks(block) && !is_of_an_answer;
                    let brings_one = names_one
                        || (is_known && was_kept_as(TRANSIENT_DIGEST, content, stored, index))
                        || (is_new && report.is_some_and(waits))
                        || (is_new && saved_results(&texts).any(is_of_another))
                        || (is_known && is_latched && !commands.contains(&message.mid));
                    if is_known && !brings_one {
                        kept_copies.extend(own_copy(row, part, tool_name));
                        // A `question` holds what the person typed, and the output of a command that she ran is hers.
                        if tool_name != QUESTION_TOOL && !commands.contains(&message.mid) {
                            let was_cut = was_kept_as(REPEATS, content, stored, index);
                            let mut texts = texts_of(block);
                            let error = row.and_then(|row| codec::opencode::error(row, part));
                            texts.extend(error.filter(|error| !texts.contains(error)));
                            let found = look.cuts((&message.mid, index), &texts, was_cut);
                            cuts.extend(found.map(|found| (index, found)));
                        }
                    } else {
                        copies.extend(saved_copies(row, part));
                        if report.is_some() {
                            copies.extend(saved_results(&texts_of(block)).map(|(_, name)| name));
                        }
                    }
                    if is_of_an_answer || brings_one {
                        withheld.insert(index);
                    }
                    if brings_one && !is_of_an_answer {
                        let calls = bringing.entry(message.mid.clone()).or_default();
                        calls.insert(index, call.to_owned());
                    }
                    if brings_one || tools.marks(block) {
                        is_awaited = true;
                        is_latched |= tools.to_the_end;
                        look.pass_by(block);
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
                if is_the_models && !withheld.contains(&index) {
                    let was_cut = was_kept_as(REPEATS, content, stored, index);
                    let found = look.cuts((&message.mid, index), &texts_of(block), was_cut);
                    cuts.extend(found.map(|found| (index, found)));
                }
                if let BlockKind::ToolCall { id, name, .. } = kind
                    && repeats_its_call(name)
                {
                    repeated.insert(execution_id(block, id), withheld.contains(&index));
                }
                if let BlockKind::ToolCall { id, input, .. } = kind {
                    // A later turn can use an id again. Two calls of one message of Pi under one id cannot be told apart by their results.
                    let given = arguments.entry(execution_id(block, id)).or_default();
                    if given.0 != at {
                        *given = (at, Vec::new());
                    }
                    strings(input, &mut given.1);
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
            if !cuts.is_empty() {
                repeats.insert(message.mid.clone(), Arc::new(cuts));
            }
            is_awaited |= resumes_at == Some(at + 1) && !has_answered;
        }
        let newest = messages.last().map(|message| place_of(&message.mid));
        let newest = newest.or_else(|| last.waits_behind.map(str::to_owned));
        is_latched |= goes_on_at.is_some();
        Self {
            blocks: Arc::new(blocks),
            bringing: Arc::new(bringing),
            not_ended: Arc::new(not_ended),
            repeats: Arc::new(repeats),
            looked: Arc::new(look.found),
            waits_behind: newest.filter(|_| is_awaited || is_latched),
            is_latched,
        }
    }

    /// The answers in the window of `request`, by what `store` holds of its session and its last pass has `looked` at.
    pub(crate) fn in_window(
        store: &MemoryStore,
        request: &TransformRequest,
        meta: &ModuleMeta,
        looked: &Looked,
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
        // A state that cannot be read counts as one that waits.
        let waits = |session: &str| store.load_transient_wait(session).unwrap_or(true);
        let rows = OnceCell::new();
        let read = || store.load_tags_for_session(&request.session_id);
        let history = || &**rows.get_or_init(|| read().unwrap_or_default());
        let messages = &request.messages;
        Ok(Self::walk(
            messages, native, tools, &known, last, looked, &waits, &history,
        ))
    }

    /// The rows of `window`, OpenCode's or Pi's, without the lines of a transient result that a message repeats and without what the model said in the answers, and how many rows hold something withheld. The results of an answer's calls stay, but for a to-do list. A `question` call keeps what it asked and its result, by which the person's typed answer is told, under the mark that no unit is made of the result itself ([`IS_WITHHELD`]). A result of OpenCode that brings what a transient one held has the mark too, and the rest of its message stays where that is no answer.
    pub(crate) fn cut_from(
        &self,
        mut window: Vec<Arc<Value>>,
        tools: &TransientTools,
    ) -> (Vec<Arc<Value>>, usize) {
        let mut answers = 0;
        if self.is_empty() {
            return (window, answers);
        }
        // No unit comes of a result of Pi's that goes with its call or brings what a transient one held. A row of Pi holds one
        // result alone, so it goes whole, with the list that a to-do result keeps in its `details`, and is counted here alone.
        let all = window.len();
        window.retain(|row| {
            row.pointer("/message/role") != Some(&Value::from("toolResult"))
                || row.get("parts").is_some()
                || !row_id(row, tools).is_some_and(|id| self.include(&id))
        });
        answers += all - window.len();
        for row in &mut window {
            let Some(mid) = row_id(row, tools).map(Cow::into_owned) else {
                continue;
            };
            if let Some(cuts) = self.cuts_of(&mid) {
                // What a part is known by stays, or a listed tool's would not be known any more.
                const SAID: [&str; 4] = ["/text", "/thinking", "/arguments", "/state"];
                let lines = Lines::of_cuts(cuts.values().flatten());
                let row = Arc::make_mut(row);
                for said in ["/parts", "/message/content"] {
                    let parts = row.pointer_mut(said).and_then(Value::as_array_mut);
                    for part in parts.into_iter().flatten() {
                        // The part of a `question` holds what the person typed.
                        if part["type"] != "tool" || part["tool"] != QUESTION_TOOL {
                            lines.cut_out_of(part, &SAID);
                        }
                    }
                }
            }
            if !self.include(&mid) {
                continue;
            }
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
        let calls = self.bringing.values().flat_map(BTreeMap::values);
        let ids = self.bringing.keys().chain(calls.clone());
        let of_repeat = |(mid, cuts): (&String, &Arc<Cuts>)| {
            mid.capacity() + ARC_ALLOCATION_OVERHEAD_BYTES + repeated_lines::heap_bytes_of(cuts)
        };
        5 * ARC_ALLOCATION_OVERHEAD_BYTES
            + btree_map_allocation_bytes::<String, Arc<Cuts>>(self.repeats.len())
            + self.repeats.iter().map(of_repeat).sum::<usize>()
            + repeated_lines::heap_bytes(&self.looked)
            + btree_map_allocation_bytes::<String, BTreeMap<usize, String>>(self.bringing.len())
            + btree_map_allocation_bytes::<usize, String>(calls.count())
            + ids.map(String::capacity).sum::<usize>()
            + btree_map_allocation_bytes::<String, BTreeSet<usize>>(self.blocks.len())
            + self.blocks.iter().map(of_message).sum::<usize>()
            + btree_map_allocation_bytes::<String, ()>(self.not_ended.len())
            + self.not_ended.iter().map(String::capacity).sum::<usize>()
            + self.waits_behind.as_ref().map_or(0, String::capacity)
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.blocks.is_empty() && self.repeats.is_empty()
    }

    /// The ids of the messages that hold something withheld.
    pub(crate) fn mids(&self) -> impl Iterator<Item = &str> {
        self.blocks.keys().map(String::as_str)
    }

    /// The ids of the messages that repeat a line of a transient result.
    pub(crate) fn repeating_mids(&self) -> impl Iterator<Item = &str> {
        self.repeats.keys().map(String::as_str)
    }

    /// What a reader cuts out of what it keeps of the message `mid`, where a block of it repeats a line of a transient result.
    pub(crate) fn cuts_of(&self, mid: &str) -> Option<&Arc<Cuts>> {
        self.repeats.get(mid)
    }

    /// Whether the block at `index` of the message `mid` repeats such a line.
    pub(crate) fn is_cut(&self, mid: &str, index: usize) -> bool {
        self.cuts_of(mid)
            .is_some_and(|cuts| cuts.contains_key(&index))
    }

    /// Whether the block at `index` of the message `mid` is withheld.
    pub(crate) fn hold(&self, mid: &str, index: usize) -> bool {
        (self.blocks.get(mid)).is_some_and(|blocks| blocks.contains(&index))
    }

    /// Whether something of the message `mid` is withheld here, or it is an answer without a block.
    pub(crate) fn include(&self, mid: &str) -> bool {
        self.blocks.contains_key(mid)
    }

    /// Whether the message `mid` is an answer, or holds one, or the result of its to-do call, or is a transient shell line. One in which nothing is withheld but a result that brings what a transient one held is none.
    pub(crate) fn is_an_answer(&self, mid: &str) -> bool {
        let bringing = self.bringing.get(mid).map_or(0, BTreeMap::len);
        (self.blocks.get(mid)).is_some_and(|blocks| blocks.is_empty() || blocks.len() > bringing)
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

    /// The place in `messages` where the answer that the last pass left to come is awaited again: behind the last message that it had, or at the beginning where a fold or the harness's compaction has taken all that it had. A turn that the user took back leaves none, but for a wait that does not end (`to_the_end`), which goes on behind the last message that a pass has stored.
    fn resumes_at(
        &self,
        messages: &[Arc<IngressMessage>],
        known: &BTreeMap<String, Vec<BlockIdentity>>,
        to_the_end: bool,
    ) -> Option<usize> {
        let behind = self.waits_behind?;
        let is_last = |message: &Arc<IngressMessage>| place_of(&message.mid) == behind;
        if let Some(at) = messages.iter().rposition(is_last) {
            return Some(at + 1);
        }
        if to_the_end {
            let is_stored = |message: &Arc<IngressMessage>| known.contains_key(&message.mid);
            return Some(messages.iter().rposition(is_stored).map_or(0, |at| at + 1));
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

/// What the session's state keeps of the wait that `answers` leave ([`ModuleMeta::transient_behind`]). A wait that does not end goes by no later message.
pub(crate) fn stored_wait(answers: &TransientAnswers, suffix_follows: bool) -> Option<String> {
    let mut behind = answers.waits_behind.clone()?;
    behind.extend((suffix_follows && !answers.is_latched).then_some(SUFFIX_FOLLOWS));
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

/// Whether the blocks of `content` are those that a pass has `stored`, and what came behind them.
fn line_up(content: &[WireBlock], stored: &[BlockIdentity]) -> bool {
    let mut both = stored.iter().zip(content);
    stored.len() <= content.len()
        && both.all(|(stored, block)| stored.kind_tag == block.kind().tag())
}

/// Whether `stored` holds a word in the place of a digest: what it stands for tells of a transient result.
pub(crate) fn is_a_word(stored: &BlockIdentity) -> bool {
    is_the_word(stored) || stored.byte_fingerprint == REPEATS
}

/// Whether a pass has `stored` the block at `index` of `content` as `word`. Where a block was taken out or put in since, it is one that the word of any of its kind there can be of.
fn was_kept_as(word: &str, content: &[WireBlock], stored: &[BlockIdentity], index: usize) -> bool {
    let kind = content[index].kind().tag();
    let is_one = |at: &BlockIdentity| at.kind_tag == kind && at.byte_fingerprint == word;
    stored.iter().any(is_one)
        && (stored.get(index).is_some_and(is_one) || !line_up(content, stored))
}

/// The blocks of `content` that stand in an answer by the word that an earlier pass has `stored` of it: each behind such a block in its step. Where a block was taken out or put in since, so that the kinds do not line up, each that the model said is one.
fn withheld_before(content: &[WireBlock], stored: &[BlockIdentity]) -> BTreeSet<usize> {
    if !stored.iter().any(is_of_an_answer) {
        return BTreeSet::new();
    }
    let lines_up = line_up(content, stored);
    let mut is_behind = false;
    let said = content.iter().enumerate().filter(|(index, block)| {
        is_behind &= !is_mark(block.kind(), "step-start");
        is_behind |= stored.get(*index).is_some_and(is_of_an_answer);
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

/// Where `texts` hold a path to which a harness saves a long result: the text up to the end of the path, and the path's end.
fn saved_results<'t>(texts: &[&'t str]) -> impl Iterator<Item = (&'t str, &'t str)> {
    static SAVED: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(codec::SAVED_RESULT).expect("a pattern"));
    texts.iter().flat_map(|text| {
        let found = SAVED.find_iter(text);
        found.map(|name| (&text[..name.end()], name.as_str()))
    })
}

/// Whether the path at the end of `text` is `copy`, and no longer one that ends so.
fn is_path(text: &str, copy: &str) -> bool {
    let is_of_a_path = |one: char| one.is_alphanumeric() || "/._-~".contains(one);
    (text.strip_suffix(copy)).is_some_and(|ahead| !ahead.ends_with(is_of_a_path))
}

/// The file that the harness's last notice in `text` names as that of the whole result.
fn noticed_copy(text: &str) -> Option<&str> {
    static NOTICE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(codec::SAVED_NOTICE).expect("a pattern"));
    let path = NOTICE.captures_iter(text).last()?.name("path")?.as_str();
    saved_results(&[path]).next().map(|(path, _)| path)
}

/// The file to which the harness saved the result of `call` in `row`, or a shell line's, by its own record. Pi's shell tool
/// names it in the text alone behind a timeout or an abort. Another tool's text can quote such a notice, and names none.
fn own_copy<'r>(row: Option<&'r Value>, call: (&str, usize), tool_name: &str) -> Option<&'r str> {
    let pis = row.filter(|row| row.get("parts").is_none());
    let pis = pis.and_then(|row| row.get("message"));
    let is_noticed = pis.is_some_and(|pis| codec::pi::recorded_copy(pis).is_none());
    let own = saved_copies(row, call).pop();
    own.filter(|_| !is_noticed || tool_name == SHELL_TOOL)
}

/// Whether the message `mid`, whose `row` is one of Pi with a text and no block, repeats a line.
fn repeats_bare(look: &mut Look<'_>, mid: &str, row: Option<&Value>) -> bool {
    let text = row.and_then(|row| row.pointer("/message/content")?.as_str());
    (look.cuts((mid, 0), &[text.unwrap_or_default()], false)).is_some()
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

/// The entries of `/retention/transient_tools`, where the file holds the key. The error names the first fault and nothing of the entry. The plugins find the same faults in the same words (`faultOf` in `config/transient-tools.ts`).
fn names(entries: Option<&Value>) -> Result<Vec<String>, String> {
    let Some(entries) = entries else {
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

/// What a warning says, behind the path of a user's file, of a list that cannot be read for `cause`, under the scope that
/// then holds. The plugins write the same words from their own read of the file (`takeUnreadTransientTools` in
/// `config/transient-tools.ts`).
fn unread_line(cause: &str, to_the_end: bool) -> String {
    let of_the_agent = match to_the_end {
        true => ", and nothing that the agent says behind the first one in a session,",
        false => "",
    };
    format!(
        "{cause}, so retention.transient_tools cannot be read and every tool's result is transient: Eidnara keeps, summarizes and captures none{of_the_agent} until you repair the file and start your harness again"
    )
}
