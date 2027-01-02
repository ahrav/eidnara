//! The producer freezes replacements only after cache busts.
//!
//! Builders and transition logic are pure. Callers supply persisted task-list state and the
//! frozen synthetic unit. The capture helper mutates only caller-owned
//! [`memory_store::ModuleMeta`], so the same pass can commit it with the cache-state transition.

use crate::codec::pi::is_reserved_id;
#[cfg(test)]
use crate::selection::SelMessageRole;
use crate::selection::{SelItem, SelKind};
use crate::tool_vocabulary::{TODO_TOOL, is_injected_todo_tool};
use crate::wire::{FlatBlock, IngressMessage, MessageProjection, split_block_id};
use memory_store::{
    BlockKind, FrozenSyntheticTodoPair, HarnessMeta, ModuleMeta, OutputKind, ProviderExtras,
    TodoPlace, ToolOutput, WireBlock, WireMessage,
};
use serde::Serialize;
#[cfg(test)]
use serde_json::Value;
use sha2::{Digest, Sha256};

const SYNTHETIC_CALL_ID_PREFIX: &str = "synthetic_todo_";
const DEFAULT_PRIORITY: &str = "medium";
const COMPLETED_STATUS: &str = "completed";
const TERMINAL_STATUSES: &[&str] = &["completed", "cancelled"];
const TITLE_DONE_STATUSES: &[&str] = &["completed"];
pub(crate) const SYNTHETIC_TIMESTAMP: i64 = 0;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct TodoItem {
    content: String,
    status: String,
    priority: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct TodoInput {
    todos: Vec<TodoItem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct TodoMetadata {
    todos: Vec<TodoItem>,
    truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct SyntheticTime {
    start: i64,
    end: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct SyntheticState {
    status: &'static str,
    input: TodoInput,
    output: String,
    title: String,
    metadata: TodoMetadata,
    time: SyntheticTime,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntheticTodo {
    /// `call_id` identifies both messages in the injected pair.
    pub call_id: String,
    /// `state_json` is canonical task-list state whose hash produces [`Self::call_id`].
    pub state_json: String,
    /// `assistant_msg` is the frozen assistant-role CK ToolCall message.
    pub assistant_msg: WireMessage,
    /// `tool_msg` is the frozen tool-role CK ToolResult message.
    pub tool_msg: WireMessage,
}

impl SyntheticTodo {
    /// `freeze_at` stores the tail message ID as the persisted frozen pair's anchor.
    pub fn freeze_at(self, anchor_mid: Option<String>) -> FrozenSyntheticTodoPair {
        FrozenSyntheticTodoPair {
            call_id: self.call_id,
            anchor_mid,
            assistant_msg: self.assistant_msg,
            tool_msg: self.tool_msg,
        }
    }

    /// Admission uses the longest serialized anchor to make the size check independent of the
    /// stored anchor.
    pub fn admitted(&self) -> bool {
        let longest_anchor = "\u{1}".repeat(crate::wire::MAX_MID_BYTES);
        memory_store::synthetic_todo_pair_within_bounds(
            &self.clone().freeze_at(Some(longest_anchor)),
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InjectionOutcome {
    /// `Keep` replays the currently frozen unit byte-for-byte.
    Keep,
    /// `Replace` freezes the new unit and replays its bytes thereafter.
    Replace(Box<SyntheticTodo>),
    /// `Clear` removes the frozen unit when the current task-list state produces no synthetic bytes.
    Clear,
    /// `None` indicates either invalid state or a no-op without a frozen unit.
    None,
}

/// `normalize_todo_state_json` produces the stable hash input from raw `todowrite` JSON.
///
/// `normalize_todo_state_json` accepts only JSON arrays of objects with string `content` and `status` fields.
/// `priority` defaults to `"medium"` when absent.
/// `normalize_todo_state_json` strips extra fields and emits `content`, `status`, and `priority` in that order.
/// `normalize_todo_state_json` rejects the entire state when any item is malformed.
pub fn normalize_todo_state_json(todos_json: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(todos_json).ok()?;
    let todos = value.as_array()?;
    let mut normalized = Vec::with_capacity(todos.len());
    for todo in todos {
        normalized.push(read_todo_item(todo)?);
    }
    serde_json::to_string(&normalized).ok()
}

/// Derives the stable synthetic call ID from normalized task-list JSON.
pub fn synthetic_call_id(state_json: &str) -> String {
    call_id_of_hash(&todo_state_hash(state_json))
}

fn call_id_of_hash(hash: &str) -> String {
    format!("{SYNTHETIC_CALL_ID_PREFIX}{hash:.16}")
}

/// Builds the assistant call and tool result for normalized task-list state.
///
/// Returns [`None`] for invalid, empty, or all-terminal states.
/// `completed` todos do not contribute to the title's active count.
/// `cancelled` todos contribute to the title's active count.
pub fn build_synthetic_todo_pair(state_json: &str) -> Option<SyntheticTodo> {
    let todos = parse_todo_state(state_json)?;
    if todos.is_empty() || todos.iter().all(|todo| is_terminal_status(&todo.status)) {
        return None;
    }

    let call_id = synthetic_call_id(state_json);
    let active_count = todos
        .iter()
        .filter(|todo| !is_title_done_status(&todo.status))
        .count();
    let output = serde_json::to_string_pretty(&todos).ok()?;
    let title = format!("{active_count} todos");
    let state = synthetic_state(todos.clone(), output, title);
    let input = serde_json::to_value(TodoInput {
        todos: todos.clone(),
    })
    .ok()?;
    let result_value = serde_json::to_value(state).ok()?;

    let assistant_msg = WireMessage::from_parts(
        "assistant",
        vec![WireBlock::bare(BlockKind::ToolCall {
            id: call_id.clone(),
            name: TODO_TOOL.to_string(),
            input,
            provider_executed: false,
        })],
        None,
        ProviderExtras::new(),
        HarnessMeta {
            synthetic: true,
            ..Default::default()
        },
    );
    let tool_msg = WireMessage::from_parts(
        "tool",
        vec![WireBlock::bare(BlockKind::ToolResult {
            id: call_id.clone(),
            tool_name: TODO_TOOL.to_string(),
            output: ToolOutput::bare(OutputKind::Json {
                value: result_value,
            }),
            provider_executed: false,
        })],
        None,
        ProviderExtras::new(),
        HarnessMeta {
            synthetic: true,
            ..Default::default()
        },
    );

    Some(SyntheticTodo {
        call_id,
        state_json: state_json.to_string(),
        assistant_msg,
        tool_msg,
    })
}

/// Returns whether `id` uses the reserved synthetic task-list prefix.
pub fn is_synthetic_todo_id(id: &str) -> bool {
    id.starts_with(SYNTHETIC_CALL_ID_PREFIX)
}

/// The array of a pass beside what the last pass saw of it.
#[derive(Clone, Copy)]
pub(crate) struct ArrayView<'a, 'm> {
    pub messages: &'a MessageProjection<'m>,
    pub live: &'a [&'a FlatBlock],
    /// The [`id_digest`] of the first message that the last pass saw, and the newest block.
    pub first_seen: Option<&'a str>,
    pub newest_seen: Option<&'a str>,
    /// The last message in the array that an earlier pass has stored.
    pub last_known: Option<&'a str>,
    /// The window begins with the end of a fold, which stood at every pass since.
    pub begins_behind_a_fold: bool,
}

impl ArrayView<'_, '_> {
    pub(crate) fn has(&self, mid: &str) -> bool {
        let mut live = self.messages.live_messages();
        live.any(|message| message.mid == mid)
    }

    /// [`Self::has`] of a message that is known by [`id_digest`].
    fn has_digest(&self, digest: &str) -> bool {
        let mut live = self.messages.live_messages();
        live.any(|message| id_digest(&message.mid) == digest)
    }

    /// Whether the end of the array was cut off behind [`Self::last_known`], with a prompt in its place, as an undo
    /// leaves it. Behind an undo of the very first turn nothing known is left, and the array is the next prompt alone.
    pub(crate) fn ends_in_a_new_prompt(&self) -> bool {
        let newest_seen = self.newest_seen.and_then(split_block_id);
        if newest_seen.is_none_or(|(mid, _)| self.has(mid)) {
            return false;
        }
        let mut behind = self.messages.live_messages();
        if let Some(last_known) = self.last_known {
            let _ = behind.by_ref().find(|message| message.mid == last_known);
        }
        // Pi's own rows, its compaction among them, show as messages of the user under an id of the reserved kind.
        let is_next_prompt = behind.next().is_some_and(|message| {
            let is_a_summary = message.ck.meta.summary || is_reserved_id(&message.mid);
            is_prompt(message) && !(is_a_summary && self.last_known.is_none())
        });
        is_next_prompt && (self.last_known.is_some() || behind.next().is_none())
    }

    /// Whether the user took back the turn of the list whose message stood at `place`.
    ///
    /// An undo cuts the end of the array off, from a prompt on, and the next prompt comes in its place. So the newest
    /// message is gone, and the prompt of the list's turn, and that of the turn behind it. What was known before ends
    /// with the message right ahead of that prompt, or further ahead where the undo went back more turns than this one:
    /// then that message is gone as well, and the first one of the array still stands. A compaction of the host takes
    /// the beginning of the array, and a context edit something between.
    ///
    /// An undo of the very first turn is all that can show it for a list without a place: a hook can come late, behind
    /// passes that did not see its call, so nobody knows of which turn it is.
    fn shows_an_undo(&self, place: Option<&TodoPlace>) -> bool {
        if !self.ends_in_a_new_prompt() {
            return false;
        }
        if self.last_known.is_none() {
            return true;
        }
        let Some(place) = place else {
            return false;
        };
        let first_stands = self.begins_behind_a_fold
            || (self.first_seen).is_some_and(|digest| self.has_digest(digest));
        // A prompt that a fold covers is not in a window that begins behind the fold, and stands all the same.
        let mut messages = self.messages.live_messages();
        let is_folded = self.begins_behind_a_fold
            && (messages.next()).is_some_and(|first| place.prompt_ordinal <= first.ordinal);
        let is_gone = |digest: &Option<String>| {
            digest
                .as_ref()
                .is_some_and(|digest| !self.has_digest(digest))
        };
        let next_stands = place.next_prompt.is_some() && !is_gone(&place.next_prompt);
        if is_folded || next_stands || !is_gone(&place.prompt) {
            return false;
        }
        place.ahead_of_prompt == self.last_known.map(id_digest)
            || first_stands && is_gone(&place.ahead_of_prompt)
    }
}

/// What the state of a session keeps of a message's id that is only compared.
pub(crate) fn id_digest(mid: &str) -> String {
    let mut digest = crate::wire::fingerprint(mid);
    digest.truncate(16);
    digest
}

pub(crate) fn is_prompt(message: &IngressMessage) -> bool {
    let is_result = |block: &WireBlock| matches!(block.kind(), BlockKind::ToolResult { .. });
    message.ck.role == "user" && !message.ck.content().iter().all(is_result)
}

/// Whether the stored list is an argument of a transient answer among `blocks`: a hook can hand it over ahead of the pass that
/// shows whose answer its call stands in. The call is known by its id. Where the state names the message, or nothing, it is
/// the one that wrote this very list.
pub(crate) fn stored_list_is_withheld(meta: &ModuleMeta, blocks: &[FlatBlock]) -> bool {
    let owner = meta.last_todo_state_owner_message_id.as_ref();
    let stored = || normalize_todo_state_json(meta.last_todo_state.as_deref()?);
    let wrote_it = |input| {
        let list = todo_state_from_input(input).map(bounded_todo_state);
        let hash = list.as_deref().map(todo_state_hash);
        list.is_some() && (list == stored() || hash == meta.last_todo_state_hash)
    };
    let mut calls = blocks
        .iter()
        .filter(|block| block.transient && meta.last_todo_state.is_some());
    calls.any(|block| match block.wire.kind() {
        BlockKind::ToolCall {
            id, name, input, ..
        } if is_injected_todo_tool(name) => {
            owner == Some(id) || owner.is_none_or(|owner| *owner == block.mid) && wrote_it(input)
        }
        _ => false,
    })
}

/// What a pass over the whole array says of the message that owns `last_todo_state`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TodoOwner {
    /// Nothing that is not known: the message is folded or stands, the state names none, or nobody can tell.
    Unchanged,
    /// The call that a hook has named stands in this message.
    In(String),
    /// The message is gone, no fold covers it, and nothing shows an undo: a compaction of the host or a context edit took
    /// it. The list stays, and no later undo can tell of its turn.
    Lost,
    /// The user has taken the message's turn back.
    Undone,
}

impl TodoOwner {
    /// `coverage` is the last number that a fold covers.
    pub(crate) fn of(meta: &ModuleMeta, view: ArrayView<'_, '_>, coverage: Option<u64>) -> Self {
        let Some(owner) = meta.last_todo_state_owner_message_id.as_deref() else {
            return Self::Unchanged;
        };
        if view.has(owner) {
            return Self::Unchanged;
        }
        // OpenCode's hook names the call and not its message. An id of a call can come again, in another tool's call and in
        // one that wrote another list, so the call has to have written this one.
        let has_the_id = |block: &&&FlatBlock| block.tool_call_id.as_deref() == Some(owner);
        let mut results_alone = 0;
        for block in view.live.iter().rev().filter(has_the_id) {
            match block.wire.kind() {
                BlockKind::ToolCall { name, input, .. } if is_injected_todo_tool(name) => {
                    let list = todo_state_from_input(input).map(bounded_todo_state);
                    if list.map(|list| todo_state_hash(&list)) == meta.last_todo_state_hash {
                        return Self::In(block.mid.clone());
                    }
                    results_alone -= 1;
                }
                BlockKind::ToolResult { tool_name, .. } if is_injected_todo_tool(tool_name) => {
                    results_alone += 1;
                }
                _ => {}
            }
        }
        // OpenCode's codec shows a call whose id stood before by its result alone, and that does not say what it wrote.
        if results_alone > 0 {
            return Self::Unchanged;
        }
        let place = meta.last_todo_state_place.as_ref();
        if place.is_some_and(|place| coverage.is_some_and(|end| place.ordinal <= end)) {
            Self::Unchanged
        } else if view.shows_an_undo(place) {
            Self::Undone
        } else {
            Self::Lost
        }
    }

    /// Writes the finding down. A list goes with its turn, or the agent would read it as its own open plan.
    pub fn note(self, meta: &mut ModuleMeta) {
        match self {
            Self::Unchanged => {}
            Self::In(mid) => meta.last_todo_state_owner_message_id = Some(mid),
            Self::Lost => {
                meta.last_todo_state_owner_message_id = None;
                meta.last_todo_state_place = None;
            }
            Self::Undone => {
                let list = (meta.last_todo_state.take())
                    .and_then(|state| normalize_todo_state_json(&state))
                    .map(|state| synthetic_call_id(&bounded_todo_state(state)));
                // The store masks the list and not its hash, and the pair can have been made ahead of that.
                let unmasked =
                    (meta.last_todo_state_hash.take()).map(|hash| call_id_of_hash(&hash));
                let shown_as = [list, unmasked];
                // The pair that shows the list goes too. It can show the one that stood ahead of it, and that one stays.
                meta.synthetic_todo = (meta.synthetic_todo.take())
                    .filter(|pair| !shown_as.iter().flatten().any(|id| *id == pair.call_id));
                meta.last_todo_state_owner_message_id = None;
                meta.last_todo_state_place = None;
            }
        }
    }
}

/// Notes where the message of the list stands and what stands around it. What a window that begins behind a fold does not
/// show of that stays as it was.
pub(crate) fn note_the_place_of_the_list(meta: &mut ModuleMeta, messages: &MessageProjection<'_>) {
    let Some(owner) = meta.last_todo_state_owner_message_id.as_deref() else {
        return;
    };
    // The newest prompt ahead of the list's message, and the message right ahead of that.
    let mut prompt: Option<(&IngressMessage, Option<&IngressMessage>)> = None;
    let mut last: Option<&IngressMessage> = None;
    let mut live = messages.live_messages();
    let Some(message) = live.by_ref().find(|message| {
        let is_here = message.mid == owner;
        if !is_here && is_prompt(message) {
            prompt = Some((*message, last));
        }
        last = Some(*message);
        is_here
    }) else {
        return;
    };
    let digest = |message: &IngressMessage| id_digest(&message.mid);
    let mut place = TodoPlace {
        mid: id_digest(owner),
        ordinal: message.ordinal,
        prompt: prompt.map(|(prompt, _)| digest(prompt)),
        prompt_ordinal: prompt.map_or(0, |(prompt, _)| prompt.ordinal),
        ahead_of_prompt: prompt.and_then(|(_, ahead)| ahead).map(digest),
        next_prompt: live.find(|message| is_prompt(message)).map(digest),
    };
    if let Some(known) = meta.last_todo_state_place.take()
        && known.mid == place.mid
        && place
            .prompt
            .as_ref()
            .is_none_or(|prompt| Some(prompt) == known.prompt.as_ref())
    {
        if place.prompt.is_none() {
            (place.prompt, place.prompt_ordinal) = (known.prompt, known.prompt_ordinal);
        }
        place.ahead_of_prompt = place.ahead_of_prompt.or(known.ahead_of_prompt);
    }
    meta.last_todo_state_place = Some(place);
}

/// Captures the newest visible valid `todowrite` state during a bust pass.
///
/// `last_todo_state` remains unchanged when no valid `todowrite` call is visible, preserving a previously captured state.
/// The capture helper records empty and all-terminal `todowrite` calls so the next transition can clear a frozen synthetic unit.
/// `todo_tool_present == None` means the tool is available.
pub fn capture_todo_state_on_bust(
    meta: &mut ModuleMeta,
    tail: &[SelItem],
    is_bust_pass: bool,
    todo_tool_present: Option<bool>,
) -> bool {
    if !is_bust_pass || todo_tool_present == Some(false) {
        return false;
    }
    let Some((owner_message_id, state_json)) = newest_bounded_todowrite_state_json(tail) else {
        return false;
    };
    meta.last_todo_state = Some(state_json.clone());
    meta.last_todo_state_owner_message_id = Some(owner_message_id);
    meta.last_todo_state_hash = Some(todo_state_hash(&state_json));
    true
}

fn newest_bounded_todowrite_state_json(tail: &[SelItem]) -> Option<(String, String)> {
    newest_todowrite_state_json(tail)
        .map(|(owner_message_id, state_json)| (owner_message_id, bounded_todo_state(state_json)))
}

/// A task list over its bound reads as the empty list.
fn bounded_todo_state(state_json: String) -> String {
    if memory_store::todo_state_within_bounds(&state_json) {
        state_json
    } else {
        "[]".to_string()
    }
}

/// Advances injection from persisted metadata without capturing visible calls.
///
/// On bust passes, a valid nonterminal `last_todo_state` can inject after its source call leaves `tail`.
/// A later bust captures visible state; defer passes replay the frozen unit without reading metadata.
/// On bust passes, `todo_tool_present == Some(false)` treats a frozen pair as empty.
pub fn advance_injection_from_meta(
    meta: &ModuleMeta,
    frozen: Option<&FrozenSyntheticTodoPair>,
    is_bust_pass: bool,
    todo_tool_present: Option<bool>,
) -> InjectionOutcome {
    advance_injection(
        meta.last_todo_state.as_deref(),
        frozen,
        is_bust_pass,
        todo_tool_present,
    )
}

/// Reports whether capture would change the frozen synthetic unit.
///
/// `todowrite` takes precedence over older state-sync metadata when the tool is available.
/// `advance_injection` returns pending only when `frozen` is present.
pub fn injection_pending_after_capture(
    meta: &ModuleMeta,
    tail: &[SelItem],
    frozen: Option<&FrozenSyntheticTodoPair>,
    todo_tool_present: Option<bool>,
) -> bool {
    if todo_tool_present == Some(false) {
        return frozen.is_some();
    }

    let visible_state = newest_bounded_todowrite_state_json(tail).map(|(_, state_json)| state_json);
    let persisted_state = visible_state.as_deref().or(meta.last_todo_state.as_deref());
    let Some(normalized) = persisted_state
        .and_then(normalize_todo_state_json)
        .map(bounded_todo_state)
    else {
        return false;
    };
    let Some(todos) = parse_todo_state(&normalized) else {
        return false;
    };
    let next_call_id = (!todos.is_empty()
        && !todos.iter().all(|todo| is_terminal_status(&todo.status)))
    .then(|| synthetic_call_id(&normalized));

    match (next_call_id.as_deref(), frozen) {
        (Some(call_id), Some(current)) => current.call_id != call_id,
        (Some(_), None) => {
            build_synthetic_todo_pair(&normalized).is_some_and(|next| next.admitted())
        }
        (None, Some(_)) => true,
        (None, None) => false,
    }
}

/// Captures visible task state, then advances the synthetic task-list transition.
///
/// Capture runs first so an initial `todowrite` call injects on the same bust pass.
pub fn advance_injection_after_capture(
    meta: &mut ModuleMeta,
    tail: &[SelItem],
    frozen: Option<&FrozenSyntheticTodoPair>,
    is_bust_pass: bool,
    todo_tool_present: Option<bool>,
) -> InjectionOutcome {
    capture_todo_state_on_bust(meta, tail, is_bust_pass, todo_tool_present);
    advance_injection_from_meta(meta, frozen, is_bust_pass, todo_tool_present)
}

/// Computes the synthetic task-list transition without mutating storage.
///
/// `advance_injection` treats `todo_tool_present == Some(false)` as an empty task list on bust passes.
/// `advance_injection` treats `todo_tool_present == None` as available.
pub fn advance_injection(
    persisted_state_json: Option<&str>,
    frozen: Option<&FrozenSyntheticTodoPair>,
    is_bust_pass: bool,
    todo_tool_present: Option<bool>,
) -> InjectionOutcome {
    if !is_bust_pass {
        return if frozen.is_some() {
            InjectionOutcome::Keep
        } else {
            InjectionOutcome::None
        };
    }

    let effective_state_json = if todo_tool_present == Some(false) {
        Some("[]")
    } else {
        persisted_state_json
    };
    let Some(state_json) = effective_state_json else {
        return InjectionOutcome::None;
    };
    let Some(normalized) = normalize_todo_state_json(state_json).map(bounded_todo_state) else {
        return InjectionOutcome::None;
    };
    let Some(next) = build_synthetic_todo_pair(&normalized) else {
        return if frozen.is_some() {
            InjectionOutcome::Clear
        } else {
            InjectionOutcome::None
        };
    };

    if frozen
        .map(|unit| unit.call_id.as_str() == next.call_id.as_str())
        .unwrap_or(false)
    {
        InjectionOutcome::Keep
    } else {
        InjectionOutcome::Replace(Box::new(next))
    }
}

fn synthetic_state(todos: Vec<TodoItem>, output: String, title: String) -> SyntheticState {
    SyntheticState {
        status: COMPLETED_STATUS,
        input: TodoInput {
            todos: todos.clone(),
        },
        output,
        title,
        metadata: TodoMetadata {
            todos,
            truncated: false,
        },
        time: SyntheticTime {
            start: SYNTHETIC_TIMESTAMP,
            end: SYNTHETIC_TIMESTAMP,
        },
    }
}

#[cfg(test)]
fn synthetic_result_state_value(state_json: &str) -> Option<Value> {
    let todos = parse_todo_state(state_json)?;
    if todos.is_empty() || todos.iter().all(|todo| is_terminal_status(&todo.status)) {
        return None;
    }
    let active_count = todos
        .iter()
        .filter(|todo| !is_title_done_status(&todo.status))
        .count();
    let output = serde_json::to_string_pretty(&todos).ok()?;
    let title = format!("{active_count} todos");
    serde_json::to_value(synthetic_state(todos, output, title)).ok()
}

fn parse_todo_state(state_json: &str) -> Option<Vec<TodoItem>> {
    if state_json.is_empty() {
        return None;
    }
    let value: serde_json::Value = serde_json::from_str(state_json).ok()?;
    let items = value.as_array()?;
    let mut todos = Vec::with_capacity(items.len());
    for item in items {
        if let Some(todo) = read_todo_item(item) {
            todos.push(todo);
        }
    }
    Some(todos)
}

fn read_todo_item(value: &serde_json::Value) -> Option<TodoItem> {
    let obj = value.as_object()?;
    let content = obj.get("content")?.as_str()?.to_string();
    let status = obj.get("status")?.as_str()?.to_string();
    let priority = match obj.get("priority") {
        None => DEFAULT_PRIORITY.to_string(),
        Some(serde_json::Value::String(priority)) => priority.clone(),
        Some(_) => return None,
    };
    Some(TodoItem {
        content,
        status,
        priority,
    })
}

fn is_terminal_status(status: &str) -> bool {
    TERMINAL_STATUSES.contains(&status)
}

fn is_title_done_status(status: &str) -> bool {
    TITLE_DONE_STATUSES.contains(&status)
}

fn newest_todowrite_state_json(tail: &[SelItem]) -> Option<(String, String)> {
    let mut latest: Option<(u64, usize, String, String)> = None;
    for (index, item) in tail.iter().enumerate() {
        let SelKind::ToolCall { name, input } = &item.kind else {
            continue;
        };
        if !is_injected_todo_tool(name) {
            continue;
        }
        let Some(state_json) = todo_state_from_input(input.as_ref()) else {
            continue;
        };
        let replace = latest
            .as_ref()
            .map(|(ordinal, seen_index, _, _)| {
                item.ordinal > *ordinal || (item.ordinal == *ordinal && index > *seen_index)
            })
            .unwrap_or(true);
        if replace {
            let owner_message_id = item
                .id
                .split_once('#')
                .map(|(mid, _)| mid.to_string())
                .unwrap_or_else(|| item.id.clone());
            latest = Some((item.ordinal, index, owner_message_id, state_json));
        }
    }
    latest.map(|(_, _, owner_message_id, state_json)| (owner_message_id, state_json))
}

fn todo_state_hash(state_json: &str) -> String {
    let digest = Sha256::digest(state_json.as_bytes());
    format!("{digest:x}")
}

fn todo_state_from_input(input: &serde_json::Value) -> Option<String> {
    let todos = input.get("todos").unwrap_or(input);
    let todos_json = serde_json::to_string(todos).ok()?;
    normalize_todo_state_json(&todos_json)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Debug, Deserialize)]
    struct GoldenFile {
        constants: GoldenConstants,
        cases: Vec<GoldenCase>,
    }

    #[derive(Debug, Deserialize)]
    struct GoldenConstants {
        synthetic_call_id_prefix: String,
        terminal_statuses: Vec<String>,
        title_done_statuses: Vec<String>,
        default_priority: String,
        tool_name: String,
        completed_status: String,
        synthetic_timestamp: i64,
    }

    #[derive(Debug, Deserialize)]
    struct GoldenCase {
        label: String,
        input_json: String,
        normalized: Option<String>,
        call_id: Option<String>,
        result_state_json: Option<String>,
    }

    fn load_golden() -> GoldenFile {
        let raw = include_str!("../testdata/injection-golden.json");
        serde_json::from_str(raw).expect("parse injection-golden.json")
    }

    fn active_state(label: &str) -> String {
        normalize_todo_state_json(&format!(
            r#"[{{"content":"{label}","status":"in_progress","priority":"high"}}]"#
        ))
        .expect("active state normalizes")
    }

    fn terminal_state() -> String {
        normalize_todo_state_json(
            r#"[
                {"content":"Done","status":"completed","priority":"high"},
                {"content":"Cancelled","status":"cancelled","priority":"low"}
            ]"#,
        )
        .expect("terminal state normalizes")
    }

    fn frozen_for(state_json: &str) -> FrozenSyntheticTodoPair {
        build_synthetic_todo_pair(state_json)
            .expect("state builds synthetic todo")
            .freeze_at(Some("anchor".to_string()))
    }

    fn todowrite_tail_item(id: &str, ordinal: u64, state_json: &str) -> SelItem<'static> {
        let todos: serde_json::Value = serde_json::from_str(state_json).expect("todo state JSON");
        SelItem {
            id: id.to_string(),
            ordinal,
            message_role: SelMessageRole::Assistant,
            kind: SelKind::ToolCall {
                name: TODO_TOOL.to_string(),
                input: std::borrow::Cow::Owned(serde_json::json!({ "todos": todos })),
            },
            provider_executed: false,
            byte_size: 0,
            token_count: None,
            arc_id: Some(id.to_string()),
        }
    }

    #[test]
    fn constants_match_ts_golden() {
        let constants = load_golden().constants;
        assert_eq!(constants.synthetic_call_id_prefix, SYNTHETIC_CALL_ID_PREFIX);
        assert_eq!(constants.terminal_statuses, TERMINAL_STATUSES);
        assert_eq!(constants.title_done_statuses, TITLE_DONE_STATUSES);
        assert_eq!(constants.default_priority, DEFAULT_PRIORITY);
        assert_eq!(constants.tool_name, TODO_TOOL);
        assert_eq!(constants.completed_status, COMPLETED_STATUS);
        assert_eq!(constants.synthetic_timestamp, SYNTHETIC_TIMESTAMP);
    }

    #[test]
    fn injection_golden_matches_ts_todo_view() {
        let golden = load_golden();
        assert!(!golden.cases.is_empty(), "empty injection golden");

        for case in golden.cases {
            let normalized = normalize_todo_state_json(&case.input_json);
            assert_eq!(normalized, case.normalized, "normalize: {}", case.label);

            if let Some(state_json) = normalized {
                assert_eq!(
                    Some(synthetic_call_id(&state_json)),
                    case.call_id,
                    "call id: {}",
                    case.label
                );
                let result_state = synthetic_result_state_value(&state_json);
                let expected_state = case
                    .result_state_json
                    .as_deref()
                    .map(|raw| serde_json::from_str::<Value>(raw).expect("golden result state"));
                assert_eq!(result_state, expected_state, "result state: {}", case.label);
                assert_eq!(
                    build_synthetic_todo_pair(&state_json).is_some(),
                    case.result_state_json.is_some(),
                    "CK pair build/no-build: {}",
                    case.label
                );
            } else {
                assert_eq!(case.call_id, None, "invalid state call id: {}", case.label);
                assert_eq!(
                    case.result_state_json, None,
                    "invalid result state: {}",
                    case.label
                );
            }
        }
    }

    #[test]
    fn defer_keeps_the_frozen_unit_and_bust_follows_the_persisted_state() {
        let old_state = active_state("old");
        let new_state = active_state("new");
        let terminal = terminal_state();
        let frozen = frozen_for(&old_state);

        // A defer pass never reads the persisted state, so a terminal or
        // changed state cannot clear or replace the frozen unit before a bust.
        for state in [&new_state, &terminal, &old_state] {
            assert_eq!(
                advance_injection(Some(state), Some(&frozen), false, None),
                InjectionOutcome::Keep,
                "defer must keep for {state}"
            );
        }

        let replaced = advance_injection(Some(&new_state), Some(&frozen), true, None);
        assert_eq!(
            replaced,
            advance_injection(Some(&new_state), Some(&frozen), true, None),
            "the transition is a pure function of its inputs"
        );
        let InjectionOutcome::Replace(todo) = replaced else {
            panic!("a changed state on a bust must replace");
        };
        assert_eq!(
            *todo,
            build_synthetic_todo_pair(&new_state).expect("new state builds")
        );
        assert_eq!(
            advance_injection(Some(&terminal), Some(&frozen), true, None),
            InjectionOutcome::Clear
        );
        assert_eq!(
            advance_injection(Some(&old_state), Some(&frozen), true, None),
            InjectionOutcome::Keep
        );
    }

    #[test]
    fn provisional_and_enabled_verdicts_capture_the_newest_visible_todowrite() {
        let older = active_state("older visible todo");
        let newest = active_state("newest visible todo");
        let tail = vec![
            todowrite_tail_item("m-old#0", 1, &older),
            todowrite_tail_item("m-new#0", 2, &newest),
        ];

        // Only `Some(false)` disables capture.
        for todo_tool_present in [None, Some(true)] {
            let mut meta = ModuleMeta::default();
            let outcome =
                advance_injection_after_capture(&mut meta, &tail, None, true, todo_tool_present);

            assert_eq!(
                meta.last_todo_state.as_deref(),
                Some(newest.as_str()),
                "{todo_tool_present:?}"
            );
            assert!(
                matches!(
                    outcome,
                    InjectionOutcome::Replace(todo)
                        if todo.state_json == newest && todo.call_id == synthetic_call_id(&newest)
                ),
                "{todo_tool_present:?}"
            );
        }
    }

    #[test]
    fn disabled_verdict_replays_until_bust_then_clears_without_recapture() {
        let persisted = active_state("persisted before disable");
        let visible = active_state("visible pre-disable call");
        let frozen = frozen_for(&persisted);
        let frozen_before = frozen.clone();
        let mut meta = ModuleMeta {
            last_todo_state: Some(persisted.clone()),
            ..Default::default()
        };
        let tail = vec![todowrite_tail_item("m-visible#0", 9, &visible)];

        assert_eq!(
            advance_injection_after_capture(&mut meta, &tail, Some(&frozen), false, Some(false)),
            InjectionOutcome::Keep
        );
        assert_eq!(
            frozen, frozen_before,
            "defer must keep the frozen pair byte-stable"
        );
        assert_eq!(meta.last_todo_state.as_deref(), Some(persisted.as_str()));
        assert!(injection_pending_after_capture(
            &meta,
            &tail,
            Some(&frozen),
            Some(false),
        ));

        assert_eq!(
            advance_injection_after_capture(&mut meta, &tail, Some(&frozen), true, Some(false)),
            InjectionOutcome::Clear
        );
        assert_eq!(
            meta.last_todo_state.as_deref(),
            Some(persisted.as_str()),
            "disabled capture must not overwrite metadata from the visible tail"
        );
        assert!(!injection_pending_after_capture(
            &meta,
            &tail,
            None,
            Some(false),
        ));
    }

    #[test]
    fn aged_out_todowrite_injects_from_module_meta() {
        let state = active_state("aged out but persisted");
        let mut meta = ModuleMeta {
            last_todo_state: Some(state.clone()),
            ..Default::default()
        };

        let outcome = advance_injection_after_capture(&mut meta, &[], None, true, None);

        assert_eq!(meta.last_todo_state.as_deref(), Some(state.as_str()));
        assert!(matches!(
            outcome,
            InjectionOutcome::Replace(todo) if todo.state_json == state
        ));
    }

    #[test]
    fn explicit_empty_todowrite_clears_terminal_state() {
        let active = active_state("will be cleared");
        let frozen = frozen_for(&active);
        let mut meta = ModuleMeta {
            last_todo_state: Some(active),
            ..Default::default()
        };
        let tail = vec![todowrite_tail_item("m-clear#0", 9, "[]")];

        let outcome = advance_injection_after_capture(&mut meta, &tail, Some(&frozen), true, None);

        assert_eq!(meta.last_todo_state.as_deref(), Some("[]"));
        assert_eq!(outcome, InjectionOutcome::Clear);
    }

    #[test]
    fn a_todo_state_over_its_bound_reads_as_an_empty_list_and_clears_the_frozen_pair() {
        let at = |bytes: usize| {
            let base = active_state("");
            let state = active_state(&"t".repeat(bytes - base.len()));
            assert_eq!(state.len(), bytes);
            state
        };
        let captured = at(memory_store::MAX_TODO_STATE_BYTES);
        let mut meta = ModuleMeta::default();
        let first = advance_injection_after_capture(
            &mut meta,
            &[todowrite_tail_item("m1#0", 1, &captured)],
            None,
            true,
            None,
        );
        let InjectionOutcome::Replace(todo) = first else {
            panic!("a state at its bound freezes a synthetic todo: {first:?}");
        };
        assert_eq!(meta.last_todo_state.as_deref(), Some(captured.as_str()));
        let frozen = (*todo).freeze_at(Some("m1".to_string()));

        let over = [todowrite_tail_item(
            "m2#0",
            2,
            &at(memory_store::MAX_TODO_STATE_BYTES + 1),
        )];
        assert!(injection_pending_after_capture(
            &meta,
            &over,
            Some(&frozen),
            None
        ));
        let outcome = advance_injection_after_capture(&mut meta, &over, Some(&frozen), true, None);
        assert_eq!(outcome, InjectionOutcome::Clear);
        assert_eq!(meta.last_todo_state.as_deref(), Some("[]"));
        assert_eq!(meta.last_todo_state_owner_message_id.as_deref(), Some("m2"));

        // A state at MAX_TODO_STATE_BYTES reads as an empty list when redaction expands it
        // beyond that limit.
        let secret = " password=hunter-two";
        let base = active_state(secret);
        let grows = active_state(&format!(
            "{}{secret}",
            "t".repeat(memory_store::MAX_TODO_STATE_BYTES - base.len())
        ));
        assert_eq!(grows.len(), memory_store::MAX_TODO_STATE_BYTES);
        let mut meta = ModuleMeta::default();
        let outcome = advance_injection_after_capture(
            &mut meta,
            &[todowrite_tail_item("m3#0", 3, &grows)],
            None,
            true,
            None,
        );
        assert_eq!(outcome, InjectionOutcome::None, "{outcome:?}");
        assert_eq!(meta.last_todo_state.as_deref(), Some("[]"));
    }

    #[test]
    fn a_captured_state_whose_redacted_form_passes_its_bound_reads_as_an_empty_list() {
        let secret = "password=abc next ";
        let base = active_state(secret);
        let state = active_state(&format!(
            "{secret}{}",
            "n".repeat(memory_store::MAX_TODO_STATE_BYTES - base.len())
        ));
        assert_eq!(state.len(), memory_store::MAX_TODO_STATE_BYTES);
        assert!(!memory_store::todo_state_within_bounds(&state));
        let mut meta = ModuleMeta::default();
        assert!(capture_todo_state_on_bust(
            &mut meta,
            &[todowrite_tail_item("m1#0", 1, &state)],
            true,
            None,
        ));
        assert_eq!(meta.last_todo_state.as_deref(), Some("[]"));
    }

    #[test]
    fn a_captured_state_over_its_raw_bound_reads_as_an_empty_list_whatever_its_redacted_form() {
        let scanner_limit = active_state(&"n".repeat(600 * 1024));
        assert!(scanner_limit.len() > memory_store::MAX_TODO_STATE_BYTES);
        assert!(!memory_store::todo_state_within_bounds(&scanner_limit));
        let mut meta = ModuleMeta::default();
        assert!(capture_todo_state_on_bust(
            &mut meta,
            &[todowrite_tail_item("m1#0", 1, &scanner_limit)],
            true,
            None,
        ));
        assert_eq!(meta.last_todo_state.as_deref(), Some("[]"));
    }

    #[test]
    fn a_synthetic_pair_over_its_bound_after_redaction_is_refused() {
        let secret = "password=abc next ";
        let state =
            active_state(&secret.repeat(
                (memory_store::MAX_TODO_STATE_BYTES - active_state("").len()) / secret.len(),
            ));
        assert!(state.len() <= memory_store::MAX_TODO_STATE_BYTES);
        let pair = frozen_for(&state);
        let raw = serde_json::to_vec(&pair).unwrap().len();
        assert!(raw <= memory_store::MAX_SYNTHETIC_TODO_PAIR_BYTES, "{raw}");
        assert!(
            !memory_store::synthetic_todo_pair_within_bounds(&pair),
            "{raw}"
        );
        assert!(memory_store::synthetic_todo_pair_within_bounds(
            &frozen_for(&active_state("plain"))
        ));
    }

    #[test]
    fn a_state_whose_pair_is_refused_leaves_no_injection_pending() {
        let secret = "password=abc next ";
        let state =
            active_state(&secret.repeat(
                (memory_store::MAX_TODO_STATE_BYTES - active_state("").len()) / secret.len(),
            ));
        assert!(!memory_store::synthetic_todo_pair_within_bounds(
            &frozen_for(&state)
        ));
        let meta = ModuleMeta {
            last_todo_state: Some(state.clone()),
            ..ModuleMeta::default()
        };
        assert!(
            !injection_pending_after_capture(&meta, &[], None, None),
            "a pair the store refuses is settled once cleared"
        );
        let tail = [todowrite_tail_item("m1#0", 1, &state)];
        assert!(!injection_pending_after_capture(&meta, &tail, None, None));

        let plain = active_state("plain");
        let meta = ModuleMeta {
            last_todo_state: Some(plain),
            ..ModuleMeta::default()
        };
        assert!(injection_pending_after_capture(&meta, &[], None, None));
    }

    #[test]
    fn a_persisted_state_that_normalizes_past_its_bound_clears_the_frozen_pair() {
        let entry = r#"{"content":"","status":""}"#;
        let raw = format!("[{}]", vec![entry; 150].join(","));
        assert!(raw.len() <= memory_store::MAX_TODO_STATE_BYTES);
        let normalized = normalize_todo_state_json(&raw).unwrap();
        assert!(normalized.len() > memory_store::MAX_TODO_STATE_BYTES);
        let frozen = frozen_for(&active_state("active"));
        assert_eq!(
            advance_injection(Some(&raw), Some(&frozen), true, None),
            InjectionOutcome::Clear
        );
        assert_eq!(
            advance_injection(Some(&raw), None, true, None),
            InjectionOutcome::None
        );
    }

    #[test]
    fn the_pending_gate_reads_a_persisted_state_over_its_bound_as_the_advance_does() {
        let entry = r#"{"content":"","status":""}"#;
        let raw = format!("[{}]", vec![entry; 150].join(","));
        assert!(raw.len() <= memory_store::MAX_TODO_STATE_BYTES);
        assert!(
            normalize_todo_state_json(&raw).unwrap().len() > memory_store::MAX_TODO_STATE_BYTES
        );
        let mut meta = ModuleMeta {
            last_todo_state: Some(raw.clone()),
            ..Default::default()
        };
        let frozen = frozen_for(&active_state("active"));

        assert!(
            injection_pending_after_capture(&meta, &[], Some(&frozen), None),
            "the frozen pair is still to clear"
        );
        assert_eq!(
            advance_injection_after_capture(&mut meta, &[], Some(&frozen), true, None),
            InjectionOutcome::Clear
        );
        assert!(
            !injection_pending_after_capture(&meta, &[], None, None),
            "a cleared over-bound state leaves no transition pending"
        );
        assert_eq!(
            advance_injection_after_capture(&mut meta, &[], None, true, None),
            InjectionOutcome::None
        );
    }

    #[test]
    fn defer_after_capture_replays_frozen_bytes() {
        let captured = active_state("captured before defer");
        let mut meta = ModuleMeta::default();
        let first = advance_injection_after_capture(
            &mut meta,
            &[todowrite_tail_item("m-first#0", 1, &captured)],
            None,
            true,
            None,
        );
        let InjectionOutcome::Replace(todo) = first else {
            panic!("first bust should freeze a synthetic todo");
        };
        let frozen = (*todo).clone().freeze_at(Some("m-first".to_string()));
        let frozen_before = frozen.clone();
        let defer_visible = active_state("visible only on defer");

        let outcome = advance_injection_after_capture(
            &mut meta,
            &[todowrite_tail_item("m-defer#0", 2, &defer_visible)],
            Some(&frozen),
            false,
            None,
        );

        assert_eq!(outcome, InjectionOutcome::Keep);
        assert_eq!(meta.last_todo_state.as_deref(), Some(captured.as_str()));
        assert_eq!(
            frozen, frozen_before,
            "defer must replay frozen bytes verbatim"
        );
    }

    #[test]
    fn empty_and_all_terminal_bust_clear_only_when_frozen() {
        let frozen = frozen_for(&active_state("active"));
        let empty = "[]";
        let terminal = terminal_state();

        assert_eq!(
            advance_injection(Some(empty), Some(&frozen), true, None),
            InjectionOutcome::Clear
        );
        assert_eq!(
            advance_injection(Some(empty), None, true, None),
            InjectionOutcome::None
        );
        assert_eq!(
            advance_injection(Some(&terminal), Some(&frozen), true, None),
            InjectionOutcome::Clear
        );
        assert_eq!(
            advance_injection(Some(&terminal), None, true, None),
            InjectionOutcome::None
        );
    }

    #[test]
    fn none_state_does_not_first_apply_until_next_bust() {
        let state = active_state("appears later");

        assert_eq!(
            advance_injection(None, None, true, None),
            InjectionOutcome::None
        );
        assert_eq!(
            advance_injection(Some(&state), None, false, None),
            InjectionOutcome::None
        );
        assert!(matches!(
            advance_injection(Some(&state), None, true, None),
            InjectionOutcome::Replace(todo) if todo.call_id == synthetic_call_id(&state)
        ));
    }

    #[test]
    fn pair_byte_determinism_golden() {
        let state = active_state("byte deterministic");
        let same = active_state("byte deterministic");
        let changed = active_state("byte changed");

        let first = build_synthetic_todo_pair(&state).expect("state builds");
        let second = build_synthetic_todo_pair(&same).expect("same state builds");
        let third = build_synthetic_todo_pair(&changed).expect("changed state builds");

        let first_bytes = (
            serde_json::to_vec(&first.assistant_msg).unwrap(),
            serde_json::to_vec(&first.tool_msg).unwrap(),
        );
        let second_bytes = (
            serde_json::to_vec(&second.assistant_msg).unwrap(),
            serde_json::to_vec(&second.tool_msg).unwrap(),
        );
        let third_bytes = (
            serde_json::to_vec(&third.assistant_msg).unwrap(),
            serde_json::to_vec(&third.tool_msg).unwrap(),
        );

        assert_eq!(first.call_id, second.call_id);
        assert_eq!(first_bytes, second_bytes);
        assert_ne!(first.call_id, third.call_id);
        assert_ne!(first_bytes, third_bytes);
        assert!(first.assistant_msg.meta.synthetic);
        assert!(first.tool_msg.meta.synthetic);
        assert!(matches!(
            first.assistant_msg.content().first().map(|block| block.kind()),
            Some(BlockKind::ToolCall { name, provider_executed: false, .. }) if name == TODO_TOOL
        ));
        assert!(matches!(
            first.tool_msg.content().first().map(|block| block.kind()),
            Some(BlockKind::ToolResult { tool_name, output, provider_executed: false, .. })
                if tool_name == TODO_TOOL && matches!(output.kind, OutputKind::Json { .. })
        ));
    }

    #[test]
    fn synthetic_id_detection_is_prefix_only() {
        assert!(is_synthetic_todo_id("synthetic_todo_0123456789abcdef"));
        assert!(!is_synthetic_todo_id("toolu_0123456789abcdef"));
    }
}
