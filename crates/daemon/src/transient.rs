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
//! answer to one. So is, while a tool is listed or the list cannot be read, and in a session that has withheld something, each
//! summary that the harness made itself: it can repeat a result, and nothing tells whether it does or whether one of these
//! tools ran.
//!
//! What a pass has withheld stays so whatever the list names later, by the fixed word in its stored identity, once the
//! session's state says that a pass has withheld something ([`ModuleMeta::has_withheld`]). A word that stands for want of a
//! readable list alone has a mark ([`BlockIdentity::unread_list`]), by which it is let go of behind the repair.
//!
//! A line of a transient result that comes back behind it, word for word, is cut out of what is kept ([`repeated_lines`]).
//!
//! `retention.transient_scope` says how far this reaches in a session. Under `"session"` the wait for the first answer
//! does not end: each later step of the model is a transient answer, and each later result one that brings what a
//! transient one held, until the session ends. A command that the person ran goes by the list there too, with its output.

use std::borrow::Cow;
use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use memory_store::{BlockIdentity, MemoryStore, MemoryStoreError, ModuleMeta, TagRow};
use regex::Regex;
use serde_json::Value;

use crate::codec;
use crate::healing::SerializerProfile;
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
/// The entry of a list that could not be read. A file cannot hold it.
const EVERY: &str = "*";
const MAX_ENTRY_BYTES: usize = 256;
const NO_NAME: &str = "is not a tool name of 1 to 256 bytes, or the beginning of one with a single * behind it, without control characters or {env:} or {file:} references";
/// The warning on a scope that is neither value, behind the file's path, in the plugins' words too.
const NO_SCOPE: &str = "/retention/transient_scope is neither \"answer\" nor \"session\", so it counts as \"session\": from the first result of a tool in retention.transient_tools on, Eidnara keeps nothing that the agent or a tool says in a session, until you repair the file and start your harness again";

/// The transient tools of a route, and which paths have told the log that they left a result of one out.
#[derive(Debug, Clone, Default)]
pub struct TransientTools {
    /// Tool names, and beginnings of them that end in `*`. A file cannot hold the empty beginning, which is every name's.
    names: Arc<[String]>,
    /// Whether `retention.transient_scope` is `"session"`, or counts as that: behind the first transient result of a session no step of the model and no tool result is kept until the session ends, but for a command that the person ran, which goes by the list. It holds where the list names a tool ([`Self::latches`]).
    to_the_end: bool,
    told: Arc<Mutex<BTreeSet<&'static str>>>,
}

/// Two routes are configured the same where they hold one list, to the session's end or not: on a route that lists no tool the scope has no effect, whatever each has told the log.
impl PartialEq for TransientTools {
    fn eq(&self, other: &Self) -> bool {
        self.names == other.names && self.latches() == other.latches()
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

    /// Whether the read gave no tool and no scope, so that a later read of its file has nothing of it to hold.
    pub(crate) fn says_nothing(&self) -> bool {
        self.names.is_empty() && !self.to_the_end
    }

    /// Whether a transient result begins a wait that does not end: under the scope of the session, where a tool is listed or
    /// the list cannot be read.
    fn latches(&self) -> bool {
        self.to_the_end && !self.is_empty()
    }

    /// Every tool, under the scope of the answer: what holds where the list cannot be read and nothing names the scope. A
    /// read gives the scope of the session with it where something does ([`Self::read`]).
    pub(crate) fn every() -> Self {
        Self::of([EVERY.to_owned()], false)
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

    /// The list and the scope of `tier`, a user's file as it was read, with what a warning says of it behind the file's path
    /// where one of the two cannot be read. A document without the keys lists none, under the scope of the answer. A scope of
    /// another value counts as `"session"` and leaves the list as it reads, and a list that cannot be read is every tool
    /// under the scope that its key gives. Where `retention` holds a key that the schema does not hold, which can be the
    /// scope misspelled, it is every tool under the scope of the session. Where the file is no object, or its `retention`
    /// is none, the scope goes by `names_scope`: whether the file's text holds the key's name, or could not be read.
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

    /// The list without what [`Self::every`] leaves in it, under its scope.
    pub(crate) fn as_read(&self) -> Self {
        let read = self.names.iter().filter(|name| *name != EVERY).cloned();
        Self::of(read.collect::<Vec<_>>(), self.to_the_end)
    }

    /// Lists the tools of `other` too, under the wider scope of the two. What [`Self::every`] leaves stands beside the
    /// names that were read, by which a later walk tells what is withheld for want of a readable list alone.
    pub(crate) fn add(&mut self, other: &Self) {
        let new = other.names.iter().filter(|name| !self.names.contains(name));
        self.names = self.names.iter().chain(new).cloned().collect();
        self.to_the_end |= other.to_the_end;
    }

    /// This list, of one read of a file, beside `other`, which stands for an earlier read of it, under the wider scope of the
    /// two. A list that cannot be read stands in the place of what was listed, and not beside it. One that was read lists
    /// the tools of `other` too, without what [`Self::every`] left there: the file reads again.
    pub(crate) fn beside(mut self, other: &Self) -> Self {
        match self.is_unread() {
            true => self.to_the_end |= other.to_the_end,
            false => self.add(&other.as_read()),
        }
        self
    }

    /// What the note tool answers to a write that is refused beside a transient result of this list.
    pub(crate) fn refusal(&self) -> &'static str {
        match self.latches() {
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
    /// The last message of its window, by its [`place_of`], where that window held a transient result that no assistant message answered, or, under the scope of the session, where the session waits to its end, whatever that window held.
    pub(crate) waits_behind: Option<&'a str>,
    /// The first message of the harness's array, by the beginning of its [`id_digest`]: 16 digits, or 8 behind a reset. A shorter one tells nothing, so there is none then.
    pub(crate) first: Option<&'a str>,
    /// Whether the folds were reset since.
    pub(crate) is_reset: bool,
    /// Whether that wait does not end only because the list could not be read ([`UNREAD_ONLY`]).
    pub(crate) unread_only: bool,
}

/// The transient answers of one window, and the harness's own summaries in it, of which as little is kept. A transient answer is the first assistant message, or the first step of one that holds several, that the model made behind a transient result, and under the scope of the session each later one too: of it no text, no reasoning, no argument of a call and no digest is kept. A result that brings what a transient one held stands here too, whether or not the list names its own tool.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct TransientAnswers {
    /// The indexes of what is withheld, by the id of the message that holds it: an answer's blocks but for the results of its calls, the result of a call that it repeats ([`repeats_its_call`]), a shell line of the user's that is a transient result, and a result that brings what a transient one held.
    blocks: Arc<BTreeMap<String, BTreeSet<usize>>>,
    /// The calls whose results bring what a transient one held, or were withheld under an earlier list, by the id of the message that holds the result and the result's index there. One that repeats an answer's call is not among them.
    bringing: Arc<BTreeMap<String, BTreeMap<usize, String>>>,
    /// The ids of the summaries that the harness made itself, also of one that its codec leaves out of the messages. Each block of one is withheld, whichever indexes `blocks` has of it.
    summaries: Arc<BTreeSet<String>>,
    /// The ids of the assistant messages whose step the model did not end ([`is_not_ended`]).
    not_ended: Arc<BTreeSet<String>>,
    /// What repeats a line of a transient result ahead of it, by the id of the message. No such block is withheld.
    repeats: Arc<BTreeMap<String, Arc<Cuts>>>,
    /// What the pass's look found, for the passes behind it.
    pub(crate) looked: Arc<Looked>,
    /// The [`place_of`] the window's last message, where the window holds a transient result that no assistant message answers, or the session waits to its end ([`Self::is_latched`]).
    pub(crate) waits_behind: Option<String>,
    /// Whether that wait is one that does not end, under the scope of the session.
    is_latched: bool,
    /// Set where the user's list cannot be read, or where a stored block has the mark of such a list.
    unread: Option<Arc<Unread>>,
}

/// What tells what is withheld for want of a readable list alone: under a list that cannot be read, and behind the repair, where no pass has taken up an answer that was withheld so. It is taken up with its result alone, so one whose result an earlier window showed without it stays out.
#[derive(Debug, PartialEq)]
struct Unread {
    /// The list as far as it was read, and what stays withheld under that.
    read: TransientTools,
    staying: TransientAnswers,
    /// Whether the list cannot be read now, and whether the window begins as that of the last pass did.
    is_now: bool,
    begins_as_before: bool,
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
        let none = Looked::new();
        let (no, rows) = (|_: &str| false, || -> &[TagRow] { &[] });
        let sums = BTreeSet::new();
        Self::walk(
            messages, native, tools, known, last, &none, &no, &rows, None, sums,
        )
    }

    /// Walks `messages` in their order. `native` holds the harness's own rows. `known` holds the stored identities of the messages: where a fold, or the harness's own compaction, has taken the result or a part of its run, the answer is known by the word that a pass has stored of it, also once the user's list leaves its tool out or names no tool any more. A session that has withheld nothing on a route that lists no tool has none, and is not walked. `waits` says whether a session waits for the answer to a transient result. It is asked of the session that a result names as its subagent's until a pass has stored the result, since that session can go on later. Behind the repair of a list that could not be read, a result that was withheld for want of one alone is let go of unless something else withholds it, and so is each answer behind such a result. With `read` it goes by that part of `tools` alone, by which the messages have their ids, and tells what stays withheld whatever the repaired list names. So no word that has the mark of an unreadable list counts then, and the file counts to which any result was saved that no pass has kept, since no later pass can tell whose copy a call has read once the result has left the window. `looked` is what the look of the session's last pass in this process found, and `history` gives the session's tag rows, which it reads when it is asked first. `summaries` are the ids of the harness's own, each of which is withheld whole, under each list that the walk is given.
    ///
    /// The person's messages between a result and its answer change nothing, and neither does a step that the provider refused, that the person aborted or that ended with its process: nothing of it is kept, and the next one answers. Under the scope of the session ([`TransientTools::read`]) no answer ends the wait, and each later result but that of a command that the person ran brings what a transient one held.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn walk<'w>(
        messages: &'w [Arc<IngressMessage>],
        native: &'w [Arc<Value>],
        tools: &TransientTools,
        known: &BTreeMap<String, Vec<BlockIdentity>>,
        last: LastWindow<'_>,
        looked: &'w Looked,
        waits: &dyn Fn(&str) -> bool,
        history: &'w dyn Fn() -> &'w [TagRow],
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
        // Under the scope of the session no wait ends: one that the last pass left goes on from where it is awaited again.
        // One that stands for want of a readable list alone goes on while the list cannot be read, and is none in what stays
        // under the list as far as it was read. Behind the repair it is none where the window begins whole, which then tells
        // what is awaited. Where the front of the window has gone, nobody can tell which tool began the wait, and it goes on.
        let is_over = last.unread_only
            && match tools.is_unread() {
                true => read.is_some(),
                false => last.begins_whole(messages),
            };
        let latches = tools.latches();
        let resumes_at = (!is_over).then(|| last.resumes_at(messages, known, latches));
        let resumes_at = resumes_at.flatten();
        let mut is_awaited = resumes_at == Some(0);
        let mut goes_on_at = resumes_at.filter(|_| latches);
        let mut is_latched = false;
        let mut blocks: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
        // The calls so far whose results repeat them, by the id of their execution, and whether each is withheld.
        let mut repeated: BTreeMap<&str, bool> = BTreeMap::new();
        let rows = native.iter().map(|row| Some((row_id(row, tools)?, &**row)));
        let rows: BTreeMap<_, _> = rows.flatten().collect();
        let (tools, takes_each_copy) = (read.unwrap_or(tools), read.is_some());
        let mut bringing: BTreeMap<String, BTreeMap<usize, String>> = BTreeMap::new();
        // The files to which the harness saved a transient result so far, those of the results that are kept, and the texts in the arguments of each call.
        let (mut copies, mut kept_copies) = (BTreeSet::new(), BTreeSet::new());
        let mut arguments: BTreeMap<&str, (usize, Vec<&str>)> = BTreeMap::new();
        let mut look = Look::new(looked, history);
        // A kept result that has left the window names a file by the harness's last notice in its stored text. A tool can print such a notice too, and then that file is kept.
        let has_named = |path: &str| {
            history().iter().any(|row| {
                let text = String::from_utf8_lossy(&row.source_bytes);
                let has_left = split_block_id(&row.block_id)
                    .is_some_and(|(mid, _)| !messages.iter().any(|message| message.mid == mid));
                row.kind == "tool_result"
                    && has_left
                    && noticed_copy(&text).is_some_and(|copy| is_path(path, copy))
            })
        };
        let mut repeats = BTreeMap::new();
        // A line that was cut for want of a readable list alone comes back behind the repair where the window begins as it did
        // then and no result that stays withheld stands ahead. Else nobody can tell of which result the line is.
        let begins_as_before = last.begins_whole(messages);
        let lets_a_cut_go = !tools.is_unread() && (takes_each_copy || begins_as_before);
        let is_cut = |is_first: bool| {
            move |at: &BlockIdentity| {
                at.byte_fingerprint == REPEATS && !(at.unread_list && lets_a_cut_go && is_first)
            }
        };
        // The number of the step under way, whether the model has said something in it and ended it, and the number of the last step that answers a result which was let go of behind the repair. The first step has the number 1 where nothing stands ahead of the window, and else 0, by which nothing is let go of. A fold and a compaction take the front of a window. So once a step has ended, or where the window begins whole, the results that a later answer can be to all stand in it, and one that still withholds the answer sets `is_awaited` for it. In any other place the word of the answer stays, since nobody can tell whose result it was to.
        let mut step = usize::from(last.begins_whole(messages));
        // The calls that have no result yet, and the number of the step that answers each. A message that has lost one stands here without an id, so no result ends it.
        let (mut has_ended, mut freed, mut open) = (false, 0, Vec::new());
        // Whether the walk has let go of each result that the step under way answers, so that a wait for such a result is none.
        let is_freed = |freed: usize, step: usize, open: &[(Option<&str>, usize)]| {
            freed >= step.max(1) && !open.iter().any(|(_, by)| *by >= step.max(1))
        };
        for (at, message) in messages.iter().enumerate() {
            is_latched |= goes_on_at.is_some_and(|from| from <= at);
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
            // The word is read of each message but a shell line, which goes by the list: an answer is known by it under any
            // role.
            let is_line = content.iter().any(|block| block.shell_output.is_some());
            let said = if is_line { &[] } else { stored };
            let mut withheld = withheld_before(content, said);
            let mut cuts = Cuts::new();
            withheld.retain(|index| !takes_each_copy || !marked(*index));
            // A row of Pi without a block has no stored word. Behind it the last pass left the wait that goes on, so it was
            // withheld there, unless the walk has let go of the result that it answers.
            let is_the_waits = goes_on_at == Some(at + 1)
                && bare.contains(&message.mid)
                && !is_freed(freed, step, &open);
            let mut is_withheld = is_the_models && (is_awaited || is_latched || is_the_waits);
            // Whether a call of the step itself has brought a transient result, which the next step answers.
            let mut opens_the_next = false;
            let (mut says, mut has_answered) = (false, false);
            // What stands behind a withheld block in its step is of the same answer.
            let mut is_behind = false;
            if is_withheld && bare.contains(&message.mid) {
                blocks.insert(message.mid.clone(), BTreeSet::new());
                (is_awaited, has_answered) = (is_broken_off, !is_broken_off);
            } else if content.is_empty()
                && (stored.iter().any(is_cut(look.is_first()))
                    || stored.iter().any(is_of_an_answer)
                        && !((takes_each_copy
                            || freed >= step.max(1) && !open.iter().any(|(_, by)| *by == step))
                            && marked(0))
                    || bare.contains(&message.mid) && repeats_bare(&mut look, &message.mid, row))
            {
                blocks.insert(message.mid.clone(), BTreeSet::new());
            }
            has_ended = bare.contains(&message.mid) && !is_broken_off;
            for (index, block) in content.iter().enumerate() {
                let kind = block.kind();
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
                // The message behind which the last pass left such a wait can have gained a step since: each block of it that
                // no pass has stored is behind the wait. The wait is none where the walk has let go of the result that it was for.
                if goes_on_at == Some(at + 1) && stored.get(index).is_none() && !is_latched {
                    match is_freed(freed, step, &open) {
                        true => goes_on_at = None,
                        false => (is_latched, is_withheld) = (true, is_withheld || is_the_models),
                    }
                }
                if block.shell_output.is_some() && tools.marks(block) {
                    is_awaited = true;
                    is_latched |= tools.latches();
                    withheld.insert(index);
                    copies.extend(saved_copies(row, Default::default()));
                    look.pass_by(texts_of(block));
                } else if block.shell_output.is_some() {
                    kept_copies.extend(own_copy(row, Default::default(), SHELL_TOOL));
                }
                if block.shell_output.is_some() && lets_go(index, block) && own() {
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
                    let call = execution_id(block, id);
                    // Two calls can have one id, and a result ends the newest.
                    if let Some(newest) = open.iter().rposition(|(id, _)| *id == Some(call)) {
                        open.remove(newest);
                    }
                    let is_same = |one: &&WireBlock| matches!(one.kind(), BlockKind::ToolResult { id: it, .. } if it == id);
                    let part = (call, content[..index].iter().filter(is_same).count());
                    let is_new = (stored.get(index)).is_none_or(|at| at.kind_tag != "tool_result");
                    // One that was withheld for want of a readable list alone was never kept.
                    let is_unkept =
                        is_new || marked(index) && stored.get(index).is_some_and(is_the_word);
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
                    // The model can be shown another text than the error.
                    let mut shown = texts_of(block);
                    let error = row.and_then(|row| codec::opencode::error(row, part));
                    shown.extend(error.filter(|error| !shown.contains(error)));
                    // What a pass has withheld stays so once a fold has taken the file's name, or the list its tool.
                    let is_known = !tools.marks(block) && !is_of_an_answer;
                    let brings_one = names_one
                        || (is_known && was_kept_as(is_held, content, stored, index))
                        || (is_new && report.is_some_and(waits))
                        || (is_unkept
                            && !tools.is_empty()
                            && saved_results(&texts).any(is_of_another))
                        || (is_known && is_latched && !commands.contains(&message.mid));
                    // A call that names the file of its own result has read no earlier one.
                    if takes_its_copy() {
                        copies.extend(saved_copies(row, part));
                    }
                    if is_known && !brings_one {
                        kept_copies.extend(own_copy(row, part, tool_name));
                        // A `question` holds what the person typed, and the output of a command that she ran is hers.
                        if tool_name != QUESTION_TOOL && !commands.contains(&message.mid) {
                            let was_cut =
                                was_kept_as(is_cut(look.is_first()), content, stored, index);
                            let found = look.cuts((&message.mid, index), &shown, was_cut);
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
                        is_latched |= tools.latches();
                        look.pass_by(shown);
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
                    is_withheld = is_the_models && (is_awaited || is_latched);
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
                if is_the_models && !withheld.contains(&index) {
                    let was_cut = was_kept_as(is_cut(look.is_first()), content, stored, index);
                    let found = look.cuts((&message.mid, index), &texts_of(block), was_cut);
                    cuts.extend(found.map(|found| (index, found)));
                }
                is_behind |= withheld.contains(&index);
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
                    let answered_by = (step + 1) * usize::from(ends(index));
                    open.push((Some(execution_id(block, id)), answered_by));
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
            // A summary of the harness's own is withheld whole.
            if !cuts.is_empty() && !summaries.contains(&message.mid) {
                repeats.insert(message.mid.clone(), Arc::new(cuts));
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
            let is_freed = is_freed(freed, step, &open);
            is_awaited |= resumes_at == Some(at + 1) && !has_answered && !is_freed;
            if goes_on_at == Some(at + 1) && is_freed && !is_latched {
                goes_on_at = None;
            }
        }
        let has_a_mark = known.values().flatten().any(|block| block.unread_list);
        let newest = messages.last().map(|message| place_of(&message.mid));
        let newest = newest.or_else(|| last.waits_behind.map(str::to_owned));
        is_latched |= goes_on_at.is_some();
        for mid in &summaries {
            blocks.entry(mid.clone()).or_default();
        }
        let unread = (tools.is_unread() || has_a_mark && read.is_none()).then(|| {
            let (read, stored) = (tools.as_read(), known.clone());
            let (part, summaries) = (Some(&read), summaries.clone());
            let staying = Self::walk(
                messages, native, tools, known, last, looked, waits, history, part, summaries,
            );
            Arc::new(Unread {
                read,
                staying,
                is_now: tools.is_unread(),
                begins_as_before,
                stored,
            })
        });
        Self {
            blocks: Arc::new(blocks),
            bringing: Arc::new(bringing),
            summaries: Arc::new(summaries),
            not_ended: Arc::new(not_ended),
            repeats: Arc::new(repeats),
            // What a list that cannot be read has cut is not remembered: it can come back.
            looked: match &unread {
                Some(unread) if tools.is_unread() => Arc::clone(&unread.staying.looked),
                _ => Arc::new(look.found),
            },
            waits_behind: newest.filter(|_| is_awaited || is_latched),
            is_latched,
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
                Some(_) if identity.byte_fingerprint == REPEATS => {
                    let is_new = !stored.iter().any(|at| at.byte_fingerprint == REPEATS);
                    !(unread.is_now && (is_new || unread.begins_as_before))
                        || unread.staying.hold(mid, index)
                        || unread.staying.is_cut(mid, index)
                }
                Some(block) => unread.read.marks(block) || unread.staying.hold(mid, index),
                None => unread.staying.include(mid),
            };
            identity.unread_list = is_a_word(identity) && !stays;
            let kept = stored.get(index).filter(|_| identity.unread_list);
            if let Some(kept) =
                kept.and_then(|kept| own(index).filter(|own| *own == kept.byte_fingerprint))
            {
                identity.byte_fingerprint = kept;
            }
        }
    }

    /// The answers in the window of `request`, by what `store` holds of its session and its last pass has `looked` at, and the harness's own summaries in it. A session that has withheld nothing on a route that lists no tool has neither, whoever asks.
    pub(crate) fn in_window(
        store: &MemoryStore,
        request: &TransformRequest,
        meta: &ModuleMeta,
        looked: &Looked,
    ) -> Result<Self, MemoryStoreError> {
        let tools = &request.transient_tools;
        if tools.is_empty() && !meta.has_withheld {
            return Ok(Self::default());
        }
        let mids = request.messages.iter().map(|message| message.mid.as_str());
        let mids: Vec<_> = mids.collect();
        let mut known = store.load_block_identities(&request.session_id, &mids)?;
        // A conversation that goes on under a new key takes over in this very pass what is stored under the ones before it.
        // A key is new that has neither committed a pass nor had its folds reset, which leaves no time of a pass. It takes the
        // wait of the newest key before it that holds one, and none where a newer one has committed a pass or was reset.
        let mut taken_over = None;
        let mut is_settled = meta.last_committed_pass_at_ms != 0 || meta.revert_epoch != 0;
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
                if !is_settled {
                    let earlier = store.load_meta(earlier)?;
                    is_settled = earlier.transient_behind.is_some()
                        || earlier.last_committed_pass_at_ms != 0
                        || earlier.revert_epoch != 0;
                    taken_over = Some(earlier).filter(|meta| meta.transient_behind.is_some());
                }
            }
        }
        let mut last = LastWindow::of(taken_over.as_ref().unwrap_or(meta));
        // A new key begins behind a compaction, whatever its summary looks like.
        last.is_reset &= taken_over.is_none();
        let native = request.native_messages.as_deref().unwrap_or_default();
        // A state that cannot be read counts as one that waits.
        let waits = |session: &str| store.load_transient_wait(session).unwrap_or(true);
        let rows = OnceCell::new();
        let read = || store.load_tags_for_session(&request.session_id);
        let history = || rows.get_or_init(read).as_deref().unwrap_or_default();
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
        let answers = Self::walk(
            messages, native, tools, &known, last, looked, &waits, &history, None, summaries,
        );
        // What was asked of rows that could not be read was answered for none.
        rows.into_inner().transpose()?;
        Ok(answers)
    }

    /// The rows of `window`, OpenCode's or Pi's, without the harness's own summaries, without the lines of a transient result that a message repeats and without what the model said in the answers, and how many rows hold something else that is withheld. The results of an answer's calls stay, but for a to-do list. A `question` call keeps what it asked and its result, by which the person's typed answer is told, under the mark that no unit is made of the result itself ([`IS_WITHHELD`]). A result of OpenCode that brings what a transient one held has the mark too, and the rest of its message stays where that is no answer.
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
            let Some(mid) = id_of(row) else {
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
        let of_stored = |block: &BlockIdentity| {
            size_of_val(block) + block.kind_tag.capacity() + block.byte_fingerprint.capacity()
        };
        let of_unread = |unread: &Arc<Unread>| {
            let mids = unread.stored.keys().map(String::capacity).sum::<usize>();
            let blocks = unread.stored.values().flatten().map(of_stored);
            unread.staying.heap_bytes() + mids + blocks.sum::<usize>()
        };
        let calls = self.bringing.values().flat_map(BTreeMap::values);
        let ids = self.bringing.keys().chain(calls.clone());
        let of_repeat = |(mid, cuts): (&String, &Arc<Cuts>)| {
            mid.capacity() + ARC_ALLOCATION_OVERHEAD_BYTES + repeated_lines::heap_bytes_of(cuts)
        };
        let mids = self.not_ended.iter().chain(&*self.summaries);
        6 * ARC_ALLOCATION_OVERHEAD_BYTES
            + self.unread.as_ref().map_or(0, of_unread)
            + btree_map_allocation_bytes::<String, Arc<Cuts>>(self.repeats.len())
            + self.repeats.iter().map(of_repeat).sum::<usize>()
            + repeated_lines::heap_bytes(&self.looked)
            + btree_map_allocation_bytes::<String, BTreeMap<usize, String>>(self.bringing.len())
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
        self.blocks.is_empty() && self.repeats.is_empty()
    }

    /// The ids of the messages that hold something withheld.
    #[cfg(test)]
    pub(crate) fn mids(&self) -> impl Iterator<Item = &str> {
        self.blocks.keys().map(String::as_str)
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
        self.is_a_summary(mid)
            || (self.blocks.get(mid)).is_some_and(|blocks| blocks.contains(&index))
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
        let unread_only = behind.is_some_and(|behind| behind.ends_with(UNREAD_ONLY));
        let behind = behind.map(|behind| behind.trim_end_matches([SUFFIX_FOLLOWS, UNREAD_ONLY]));
        let kept = behind.and_then(|behind| behind.split_once('@'));
        Self {
            waits_behind: kept.map(|(_, behind)| behind).or(behind),
            first: match kept {
                Some((first, _)) => Some(first),
                None => meta.first_message_digest.as_deref(),
            }
            .filter(|first| first.len() >= 8),
            is_reset: kept.is_some(),
            unread_only,
        }
    }

    /// Whether `messages` begin with the first message of the harness's array, so that nothing has left the window.
    fn begins_whole(&self, messages: &[Arc<IngressMessage>]) -> bool {
        let front = front_of(messages).filter(|front| !is_a_summary(front));
        let digest = front.map(|front| id_digest(&front.mid));
        digest.is_some_and(|digest| self.first.is_some_and(|first| digest.starts_with(first)))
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
/// Stands behind the place where the wait does not end only because the list could not be read. It takes the place of
/// [`SUFFIX_FOLLOWS`], which such a wait never has.
const UNREAD_ONLY: char = '?';

/// What the session's state keeps of the wait that `answers` leave ([`ModuleMeta::transient_behind`]). A wait that does not end goes by no later message.
pub(crate) fn stored_wait(answers: &TransientAnswers, suffix_follows: bool) -> Option<String> {
    let mut behind = answers.waits_behind.clone()?;
    // What stays under the list as far as it was read tells whether the wait would not end under a readable list either.
    let unread = answers.unread.as_ref().filter(|unread| unread.is_now);
    let suffix = match answers.is_latched {
        true if unread.is_some_and(|unread| !unread.staying.is_latched) => Some(UNREAD_ONLY),
        true => None,
        false => suffix_follows.then_some(SUFFIX_FOLLOWS),
    };
    behind.extend(suffix);
    Some(behind)
}

/// Whether `meta` says that the step under way answers a transient result, or stands behind one under the scope of the session. Where later messages followed the window of a wait that ends with an answer, it does not know that; a wait that does not end has no mark of later messages, so the step counts.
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

/// Whether the stored identity of a block holds the word that stays whatever the list names later.
pub(crate) fn is_held(stored: &BlockIdentity) -> bool {
    is_the_word(stored) && !stored.unread_list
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

/// Whether a pass has `stored` the block at `index` of `content` under one of the words that `is_one` takes. Where a block was taken out or put in since, it is one that the word of any of its kind there can be of.
fn was_kept_as(
    is_one: impl Fn(&BlockIdentity) -> bool,
    content: &[WireBlock],
    stored: &[BlockIdentity],
    index: usize,
) -> bool {
    let kind = content[index].kind().tag();
    let is_one = |at: &BlockIdentity| at.kind_tag == kind && is_one(at);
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
    let begins_one = |one: char| one.is_whitespace() || "\"'`=(<[{,;:".contains(one);
    let ahead = text.strip_suffix(copy);
    ahead.is_some_and(|ahead| ahead.is_empty() || ahead.ends_with(begins_one))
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

/// The entries of `/retention/transient_tools`, where the file holds the key. The error names the first fault and nothing of the entry. The plugins find the same faults in the same words (`faultOfList` in `config/transient-tools.ts`).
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
/// then holds. The plugins write the same words from their own read of the file (`unreadLine` in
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
