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

/// The pointers of the user's list and of its block in the user's file.
pub(crate) const LIST_POINTERS: [&str; 2] = ["/retention", "/retention/transient_tools"];

/// The first of [`LIST_POINTERS`] whose key the document `json` holds more than once, the block's ahead of the list's.
/// The last block alone would stand, and the tools that an earlier one lists would be kept, so a list that stands twice
/// is one that cannot be read. The read of a tier tells of its first eight repeated keys alone, so this reads the two by
/// itself. Of a block that stands once it reads the list. The plugins find the same in `listTwice` of
/// `config/fold-authority.ts`.
pub(crate) fn list_twice(json: &str) -> Option<&'static str> {
    use serde::de::{DeserializeSeed, Deserializer, IgnoredAny, MapAccess, Visitor};
    /// The document's own object where `0` is `true`, and a `retention` block of it otherwise.
    struct Block(bool);
    impl<'de> DeserializeSeed<'de> for Block {
        type Value = Option<&'static str>;
        fn deserialize<D: Deserializer<'de>>(self, from: D) -> Result<Self::Value, D::Error> {
            from.deserialize_any(self)
        }
    }
    impl<'de> Visitor<'de> for Block {
        type Value = Option<&'static str>;
        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("a JSON value")
        }
        fn visit_bool<E>(self, _: bool) -> Result<Self::Value, E> {
            Ok(None)
        }
        fn visit_i64<E>(self, _: i64) -> Result<Self::Value, E> {
            Ok(None)
        }
        fn visit_u64<E>(self, _: u64) -> Result<Self::Value, E> {
            Ok(None)
        }
        fn visit_f64<E>(self, _: f64) -> Result<Self::Value, E> {
            Ok(None)
        }
        fn visit_str<E>(self, _: &str) -> Result<Self::Value, E> {
            Ok(None)
        }
        fn visit_unit<E>(self) -> Result<Self::Value, E> {
            Ok(None)
        }
        fn visit_seq<A: serde::de::SeqAccess<'de>>(
            self,
            mut seq: A,
        ) -> Result<Self::Value, A::Error> {
            while seq.next_element::<IgnoredAny>()?.is_some() {}
            Ok(None)
        }
        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let [block, list] = LIST_POINTERS;
            let (name, own) = match self.0 {
                true => ("retention", block),
                false => ("transient_tools", list),
            };
            let (mut seen, mut inside) = (0, None);
            while let Some(key) = map.next_key::<String>()? {
                if key != name {
                    map.next_value::<IgnoredAny>()?;
                    continue;
                }
                seen += 1;
                if self.0 {
                    inside = map.next_value_seed(Block(false))?;
                } else {
                    map.next_value::<IgnoredAny>()?;
                }
            }
            Ok(if seen > 1 { Some(own) } else { inside })
        }
    }
    let mut document = serde_json::Deserializer::from_str(json);
    Block(true).deserialize(&mut document).ok().flatten()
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
