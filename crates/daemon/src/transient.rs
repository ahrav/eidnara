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
use memory_store::{OutputKind, ResultBlockKind, ToolOutput};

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
    /// Where a harness saved the whole of a transient result that it cut, and the calls that name such a file. Held
    /// for the route's life and in memory alone.
    saved: Arc<Mutex<SavedCopies>>,
}

/// The files that hold the whole of a transient result, as the cut result names them, and the ids of the calls whose
/// arguments name one of them. The result of such a call is the transient tool's bytes under another tool's name.
#[derive(Debug, Default)]
struct SavedCopies {
    paths: BTreeSet<String>,
    calls: BTreeSet<String>,
}

/// Two routes of one list are configured the same, whatever each has told the log.
impl PartialEq for TransientTools {
    fn eq(&self, other: &Self) -> bool {
        self.names == other.names
    }
}

impl TransientTools {
    fn of(names: impl Into<Arc<[String]>>) -> Self {
        let (names, told, saved) = (names.into(), Arc::default(), Arc::default());
        Self { names, told, saved }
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

    /// Whether `block` is a transient result: the result of a listed tool, by the name that the result itself holds, or
    /// the result of a call whose arguments name the file where a harness saved the whole of such a result. A call and
    /// the cut result that names its copy are taken down as they pass, so the blocks of a window are asked in their order.
    pub(crate) fn marks(&self, block: &WireBlock) -> bool {
        if self.names.is_empty() {
            return false;
        }
        match block.kind() {
            BlockKind::ToolResult {
                tool_name, output, ..
            } if self.matches(tool_name) => {
                self.note_saved_copies(output);
                true
            }
            BlockKind::ToolResult { id, .. } => self.reads_a_saved_copy(id),
            BlockKind::ToolCall { id, input, .. } => {
                self.note_call(id, input);
                false
            }
            _ => false,
        }
    }

    /// Whether the call `id` named the saved copy of a transient result in its arguments. A route with no list holds none.
    pub(crate) fn reads_a_saved_copy(&self, id: &str) -> bool {
        if self.names.is_empty() {
            return false;
        }
        let saved = self.saved.lock().unwrap_or_else(PoisonError::into_inner);
        saved.calls.contains(id)
    }

    /// Takes down the files that `output`, the result of a listed tool, names as its saved copy.
    fn note_saved_copies(&self, output: &ToolOutput) {
        let text = text_of(output);
        let mut paths = saved_copies(&text).peekable();
        if paths.peek().is_none() {
            return;
        }
        let mut saved = self.saved.lock().unwrap_or_else(PoisonError::into_inner);
        for path in paths {
            if !saved.paths.contains(path) {
                saved.paths.insert(path.to_owned());
            }
        }
    }

    /// Takes down the call `id` where a text of its `input` holds the path of a saved copy.
    fn note_call(&self, id: &str, input: &Value) {
        let mut saved = self.saved.lock().unwrap_or_else(PoisonError::into_inner);
        if saved.paths.is_empty() || saved.calls.contains(id) {
            return;
        }
        if names_one_of(input, &saved.paths) {
            saved.calls.insert(id.to_owned());
        }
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

    /// Whether `part` is a tool part of OpenCode, or a message of Pi with a result, of one of these tools, or of a call
    /// that named the saved copy of such a result.
    fn holds_a_result(&self, part: &Value) -> bool {
        let says = |key: &str, word: &str| part.get(key).and_then(Value::as_str) == Some(word);
        let call = || {
            let id = part.get("callID").or_else(|| part.get("toolCallId"));
            id.and_then(Value::as_str)
        };
        (says("type", "tool") || says("role", "toolResult"))
            && (self.matches(&crate::codec::opencode::tool_name(part))
                || call().is_some_and(|id| self.reads_a_saved_copy(id)))
    }

    pub(crate) fn heap_bytes(&self) -> usize {
        let texts: usize = self.names.iter().map(String::capacity).sum();
        size_of_val(&*self.names) + texts + size_of_val(&*self.told)
    }
}

/// The texts of `output`, one behind the other.
fn text_of(output: &ToolOutput) -> String {
    match &output.kind {
        OutputKind::Text { text } | OutputKind::ErrorText { text } => text.clone(),
        OutputKind::Content { blocks } | OutputKind::ErrorContent { blocks } => blocks
            .iter()
            .filter_map(|block| match &block.kind {
                ResultBlockKind::Text { text } => Some(text.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

/// The files that `text`, a result that a harness cut, names as holding the whole of it: OpenCode writes
/// `Full output saved to: <path>` and Pi `Full output: <path>]`. A path is absolute and names a file below a directory.
fn saved_copies(text: &str) -> impl Iterator<Item = &str> {
    const LEADS: [&str; 2] = ["Full output saved to: ", "Full output: "];
    LEADS.into_iter().flat_map(move |lead| {
        text.match_indices(lead).filter_map(move |(at, _)| {
            let rest = &text[at + lead.len()..];
            let end = rest
                .find(|c: char| c.is_whitespace() || c == ']')
                .unwrap_or(rest.len());
            let path = &rest[..end];
            (path.starts_with('/') && path[1..].contains('/') && !path.ends_with('/'))
                .then_some(path)
        })
    })
}

/// Whether a text of `input`, at any depth, holds one of `paths`.
fn names_one_of(input: &Value, paths: &BTreeSet<String>) -> bool {
    match input {
        Value::String(text) => paths.iter().any(|path| text.contains(path.as_str())),
        Value::Array(items) => items.iter().any(|item| names_one_of(item, paths)),
        Value::Object(fields) => fields.values().any(|value| names_one_of(value, paths)),
        _ => false,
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

#[cfg(test)]
mod saved_copy_tests {
    use serde_json::json;

    use super::*;

    const COPY: &str = "/home/made/.local/share/opencode/tool-output/tool_made1";

    fn listed(names: &[&str]) -> TransientTools {
        TransientTools::read(Some(&json!({ "retention": { "transient_tools": names } }))).unwrap()
    }

    fn call(id: &str, name: &str, input: Value) -> WireBlock {
        WireBlock::bare(BlockKind::ToolCall {
            id: id.to_owned(),
            name: name.to_owned(),
            input,
            provider_executed: false,
        })
    }

    fn result(id: &str, name: &str, text: &str) -> WireBlock {
        WireBlock::bare(BlockKind::ToolResult {
            id: id.to_owned(),
            tool_name: name.to_owned(),
            output: ToolOutput::bare(OutputKind::Text {
                text: text.to_owned(),
            }),
            provider_executed: false,
        })
    }

    /// A wrong build marks by the tool's name alone, and keeps the read of the copy and the search in it.
    #[test]
    fn the_result_of_a_call_that_names_the_saved_copy_of_a_transient_result_is_transient() {
        let tools = listed(&["vault"]);
        let cut = format!(
            "head of it\n\n...5191597 bytes truncated...\n\nThe tool call succeeded but the output was truncated. Full output saved to: {COPY}\nUse the Task tool"
        );
        // A window in its order: the listed call and its cut result, a read of the copy, a search in it, and a read of another file.
        let window = [
            (call("c1", "vault", json!({})), false),
            (result("c1", "vault", &cut), true),
            (
                call("c2", "read", json!({ "filePath": COPY, "offset": 10 })),
                false,
            ),
            (result("c2", "read", "the middle of it"), true),
            (
                call(
                    "c3",
                    "bash",
                    json!({ "command": format!("grep -n coin {COPY} | head") }),
                ),
                false,
            ),
            (result("c3", "bash", "12: coin"), true),
            (
                call(
                    "c4",
                    "read",
                    json!({ "filePath": "/home/made/project/README.md" }),
                ),
                false,
            ),
            (result("c4", "read", "a file of the project"), false),
        ];
        for (block, is_transient) in &window {
            assert_eq!(tools.marks(block), *is_transient, "{block:?}");
        }
        // A later pass whose window begins behind the cut result still knows the call.
        assert!(tools.marks(&window[3].0));

        // Pi's line at the end of what `bash` kept.
        let pi = listed(&["bash"]);
        let kept = "tail of it\n\n[Showing lines 9-12 of 12 (50.0KB limit). Full output: /tmp/pi-bash-made.log]";
        assert!(pi.marks(&result("p1", "bash", kept)));
        assert!(!pi.marks(&call(
            "p2",
            "read",
            json!({ "path": "/tmp/pi-bash-made.log", "offset": 3 })
        )));
        assert!(pi.marks(&result("p2", "read", "the middle of it")));
    }

    /// A wrong build takes a copy down for a tool that is not listed, for a route that never saw it, or for a path that names every file.
    #[test]
    fn a_saved_copy_is_none_of_an_unlisted_tool_and_none_for_another_route() {
        let cut = format!("Full output saved to: {COPY}\n");
        let none = TransientTools::default();
        assert!(!none.marks(&result("c1", "vault", &cut)));
        none.marks(&call("c2", "read", json!({ "filePath": COPY })));
        assert!(!none.marks(&result("c2", "read", "the middle of it")));

        let tools = listed(&["vault"]);
        assert!(!tools.marks(&result("c1", "probe", &cut)));
        tools.marks(&call("c2", "read", json!({ "filePath": COPY })));
        assert!(!tools.marks(&result("c2", "read", "the middle of it")));

        assert!(tools.marks(&result("c3", "vault", &cut)));
        let next = tools.for_a_route();
        next.marks(&call("c4", "read", json!({ "filePath": COPY })));
        assert!(!next.marks(&result("c4", "read", "the middle of it")));

        let loose = listed(&["vault"]);
        let names_no_file =
            "Full output saved to: /\nFull output: relative/path]\nFull output: /top]";
        assert!(loose.marks(&result("c5", "vault", names_no_file)));
        loose.marks(&call("c6", "read", json!({ "filePath": "/etc/hostname" })));
        assert!(!loose.marks(&result("c6", "read", "a host")));
    }

    /// A wrong build strips a native row by the tool's name alone, and source capture is handed the read's output.
    #[test]
    fn a_native_row_of_a_read_of_the_saved_copy_is_kept_without_its_result() {
        let tools = listed(&["vault"]);
        tools.marks(&result(
            "c1",
            "vault",
            &format!("Full output saved to: {COPY}\n"),
        ));
        tools.marks(&call("c2", "read", json!({ "filePath": COPY })));
        let state = |path: &str, output: &str| json!({ "status": "completed", "input": { "filePath": path }, "output": output, "title": "read" });
        let row = json!({ "info": { "id": "m1" }, "parts": [
            { "type": "tool", "tool": "read", "callID": "c2", "state": state(COPY, "the middle of it") },
            { "type": "tool", "tool": "read", "callID": "c9", "state": state("/home/made/project/README.md", "a file of the project") },
        ] });
        let kept = tools.without_results(&row).unwrap();
        assert_eq!(
            kept["parts"][0]["state"],
            json!({ "status": "completed", "input": { "filePath": COPY } })
        );
        assert_eq!(kept["parts"][1], row["parts"][1]);
    }
}
