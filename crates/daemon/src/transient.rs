//! The user's list of transient tools, and what stands in a row in the place of such a tool's result.
//!
//! `retention.transient_tools` names the tools of a harness whose results the daemon does not keep. A route holds the
//! list of its bind, and a tool-result block whose own tool name the list matches is a transient result: it goes to the
//! model in the request that carries it, and its text and its digest go into no row, summary, source unit or failure
//! record. Its tag row, where it mints one, keeps its kind, its place and its count of tokens; its identity keeps the
//! fixed word in the place of a digest; and the summarizer is shown its call, its status and its size.
//! Where the list or the user's file cannot be read, every tool result of the route is transient.

use std::collections::BTreeSet;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use serde_json::Value;

use crate::wire::{BlockKind, WireBlock};

/// Stands in a row where the SHA-256 of a block's canonical bytes stands for any other block. The Kernel takes it there in an origin of a review.
pub(crate) use kernel::TRANSIENT_DIGEST;

/// The name that a codec gives a tool whose record names none.
pub(crate) const UNNAMED_TOOL: &str = "tool";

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

    /// What holds where the list cannot be read.
    pub(crate) fn every() -> Self {
        Self::of(["*".to_owned()])
    }

    /// Whether this is the list of a file that cannot be read. A file cannot hold the empty beginning itself.
    pub(crate) fn is_every(&self) -> bool {
        matches!(&*self.names, [name] if name == "*")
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

/// A prototype of outside seat h298, for one rule: what a pass has withheld stays withheld. The call ids of the results
/// that the last pass of each session held as transient by the word that an earlier pass stored for them, and not by
/// the route's list. Source capture reads the native window by the tools' names, so it asks here by the call's id.
static WITHHELD_BEFORE: LazyLock<Mutex<std::collections::HashMap<String, BTreeSet<String>>>> =
    LazyLock::new(Default::default);

/// Takes down the calls whose results `session_id`'s pass held by an earlier pass's word.
pub(crate) fn note_withheld_before(session_id: &str, calls: Vec<String>) {
    let mut held = (WITHHELD_BEFORE.lock()).unwrap_or_else(PoisonError::into_inner);
    if calls.is_empty() {
        held.remove(session_id);
    } else {
        held.insert(session_id.to_owned(), calls.into_iter().collect());
    }
}

/// Whether the session's last pass held the result of `call_id` by an earlier pass's word.
pub(crate) fn was_withheld_before(session_id: &str, call_id: Option<&str>) -> bool {
    let held = (WITHHELD_BEFORE.lock()).unwrap_or_else(PoisonError::into_inner);
    call_id.is_some_and(|call| (held.get(session_id)).is_some_and(|calls| calls.contains(call)))
}

/// The same prototype's second part, the cause of a word: the results that a session's pass first withheld under a
/// list that could not be read, and that no readable list has named since, by the store's number in the process
/// (`MemoryStore::tag_cache_namespace`), the session and the block. The word of such a result does not hold behind the
/// repair. It stands in a map of the process, so a daemon that ended between takes the word for one that holds.
static UNREAD_ONLY: LazyLock<Mutex<BTreeSet<(u64, String, String)>>> =
    LazyLock::new(Default::default);

/// Takes down, or with `is_only` unset takes back, that `block_id` of `session_id` in `store` is withheld for no cause
/// but a list that could not be read.
pub(crate) fn note_unread_only(store: u64, session_id: &str, block_id: &str, is_only: bool) {
    let mut unread = (UNREAD_ONLY.lock()).unwrap_or_else(PoisonError::into_inner);
    let key = (store, session_id.to_owned(), block_id.to_owned());
    if is_only {
        unread.insert(key);
    } else {
        unread.remove(&key);
    }
}

/// Whether `block_id` of `session_id` in `store` was withheld for no cause but a list that could not be read.
pub(crate) fn was_unread_only(store: u64, session_id: &str, block_id: &str) -> bool {
    let unread = (UNREAD_ONLY.lock()).unwrap_or_else(PoisonError::into_inner);
    unread.contains(&(store, session_id.to_owned(), block_id.to_owned()))
}

/// The same prototype's third part, the way of a word into a child session: the ids of the calls whose results a pass of
/// any session of the store held as transient for a cause that stays. A session that a fork or an edit begins holds no
/// identity of its parent's results, and knows them by their calls. A map of the process as well, by the store's number.
static WITHHELD_CALLS: LazyLock<Mutex<BTreeSet<(u64, String)>>> = LazyLock::new(Default::default);

/// Takes down that the result of `call_id` was withheld in `store` for a cause that stays.
pub(crate) fn note_withheld_call(store: u64, call_id: Option<&str>) {
    if let Some(call) = call_id {
        let mut calls = (WITHHELD_CALLS.lock()).unwrap_or_else(PoisonError::into_inner);
        calls.insert((store, call.to_owned()));
    }
}

/// Whether a pass of a session of `store` withheld the result of `call_id` for a cause that stays.
pub(crate) fn is_withheld_call(store: u64, call_id: Option<&str>) -> bool {
    let calls = (WITHHELD_CALLS.lock()).unwrap_or_else(PoisonError::into_inner);
    call_id.is_some_and(|call| calls.contains(&(store, call.to_owned())))
}
