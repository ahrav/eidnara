//! Closed, loss-aware conversion between Pi `AgentMessage` rows and canonical wire messages.
//!
//! A row is `{"id": <plugin-assigned id>, "message": <AgentMessage>}`, and may carry the adapter's
//! `userTyped`, which marks its decoded blocks, and `typedLine`, which marks where the typed line at
//! the start of the first text block ends; neither changes a byte of them. The id is the persisted Pi
//! entry id for a host message and a reserved id for a synthetic entry. The role set is closed to
//! Pi 1.8.0's `AgentMessage` union less `system`, which Pi's `context` event omits; a row with any
//! other role makes [`derive_pi_window`] decline the window. Encoding reads the window's rows directly: a served message equal to its row's
//! decoded content replays the row's exact value, and an edited message updates the edited native
//! parts in place and removes deleted ones. The replay check compares served blocks with the
//! native fields the decoder reads, so only an edited message whose shape needs alignment decodes
//! its row. Encoding is a pure function of its inputs, so identical frozen messages re-encode to
//! identical rows.

use std::collections::{BTreeSet, HashMap};
use std::fmt;
use std::ops::Range;
use std::sync::Arc;

use serde_json::{Value, json};

use super::json::{media_kind, opaque_arc, set_string, set_value, string_field, synth_tool_id};
use crate::injection::SYNTHETIC_TIMESTAMP;
use crate::transient::UNNAMED_TOOL;
use crate::window_coverage::MAX_SAFE_INTEGER;
use crate::wire::{
    BlockKind, IngressMessage, MediaBlock, MediaKind, OpaqueBlock, OutputKind, ProviderExtras,
    ResultBlock, ResultBlockKind, ToolOutput, WireBlock, WireMessage,
};
use crate::wire::{HarnessMeta, MessageOrigin};

use super::sidecar::{
    BLOCK_IDENTITY_NAMESPACE, BlockMeta, MatchedBlockMetas, decoded_matches, equals_decoded_block,
    holds_float_zero, match_block_metas, stable_hash_prefix,
};
use super::sidecar::{DecodeSidecar, DecodedHarnessMessages, HarnessMessageMeta};

const HARNESS: &str = "pi";

/// Prefix of every reserved row id. Pi entry ids are lowercase hexadecimal, optionally
/// hyphenated, so no host id contains the `:` this prefix carries.
pub(crate) const PI_RESERVED_ID_PREFIX: &str = "eidnara:";

/// Text Pi 1.8.0 renders around a compaction summary (`COMPACTION_SUMMARY_PREFIX` and
/// `COMPACTION_SUMMARY_SUFFIX` in `core/messages.js`).
const COMPACTION_SUMMARY_PREFIX: &str = "The conversation history before this point was compacted into the following summary:\n\n<summary>\n";
const COMPACTION_SUMMARY_SUFFIX: &str = "\n</summary>";
/// Text Pi 1.8.0 renders around a branch summary (`BRANCH_SUMMARY_PREFIX` and
/// `BRANCH_SUMMARY_SUFFIX`).
const BRANCH_SUMMARY_PREFIX: &str =
    "The following is a summary of a branch that this conversation came back from:\n\n<summary>\n";
const BRANCH_SUMMARY_SUFFIX: &str = "</summary>";

/// The closed set of Pi 1.8.0 `AgentMessage` roles that Pi's `context` event carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PiRole {
    User,
    Assistant,
    ToolResult,
    BashExecution,
    Custom,
    BranchSummary,
    CompactionSummary,
}

impl PiRole {
    #[cfg(test)]
    pub(crate) const ALL: [Self; 7] = [
        Self::User,
        Self::Assistant,
        Self::ToolResult,
        Self::BashExecution,
        Self::Custom,
        Self::BranchSummary,
        Self::CompactionSummary,
    ];

    pub(crate) fn parse(role: &str) -> Option<Self> {
        Some(match role {
            "user" => Self::User,
            "assistant" => Self::Assistant,
            "toolResult" => Self::ToolResult,
            "bashExecution" => Self::BashExecution,
            "custom" => Self::Custom,
            "branchSummary" => Self::BranchSummary,
            "compactionSummary" => Self::CompactionSummary,
            _ => return None,
        })
    }

    pub(crate) const fn wire_id(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Assistant => "assistant",
            Self::ToolResult => "toolResult",
            Self::BashExecution => "bashExecution",
            Self::Custom => "custom",
            Self::BranchSummary => "branchSummary",
            Self::CompactionSummary => "compactionSummary",
        }
    }

    /// Roles the plugin builds from a non-message session entry; their rows carry reserved ids.
    pub(crate) const fn is_synthetic_entry(self) -> bool {
        matches!(
            self,
            Self::Custom | Self::BranchSummary | Self::CompactionSummary
        )
    }

    /// The canonical role Pi's `convertToLlm` gives the message.
    const fn wire_role(self) -> &'static str {
        match self {
            Self::Assistant => "assistant",
            Self::ToolResult => "tool",
            Self::User
            | Self::BashExecution
            | Self::Custom
            | Self::BranchSummary
            | Self::CompactionSummary => "user",
        }
    }
}

/// Why [`decode_pi_rows`] declined a window. Every reason refuses the whole pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PiDecline {
    /// The row is not an object with a non-empty string `id` and an object `message` whose
    /// `role` is a string.
    MalformedRow { index: usize },
    /// The row's role is outside the closed set.
    UnknownRole { index: usize, role: String },
    /// A host-message row carries a reserved id, or a synthetic-entry row carries a host id.
    IdSpace { index: usize, role: PiRole },
}

impl std::error::Error for PiDecline {}

impl fmt::Display for PiDecline {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MalformedRow { index } => write!(
                f,
                "pi native message {index} is not an {{id, message: {{role}}}} row"
            ),
            Self::UnknownRole { index, role } => write!(
                f,
                "pi native message {index} has role {role:?}, outside the roles a Pi context event carries"
            ),
            Self::IdSpace { index, role } => {
                let space = if role.is_synthetic_entry() {
                    "a reserved id"
                } else {
                    "a host entry id"
                };
                write!(
                    f,
                    "pi native message {index} ({}) must carry {space}",
                    role.wire_id()
                )
            }
        }
    }
}

/// Returns whether `id` is in the reserved id space.
pub(crate) fn is_reserved_id(id: &str) -> bool {
    id.starts_with(PI_RESERVED_ID_PREFIX)
}

/// Returns a row's id, the recipe key of a Pi native value.
pub(crate) fn row_id(row: &Value) -> Option<&str> {
    row.get("id").and_then(Value::as_str)
}

/// Whether `row` is a summary that Pi made itself, of a compaction or of a branch.
pub(super) fn is_own_summary(row: &Value) -> bool {
    let role = row.pointer("/message/role").and_then(Value::as_str);
    matches!(
        role.and_then(PiRole::parse),
        Some(PiRole::BranchSummary | PiRole::CompactionSummary)
    )
}

/// The files to which Pi saved the whole of the output of `message`: the one that its record names, shortened or not, or,
/// where it names none, as behind a timeout or an abort, each that a notice in its text names.
pub(crate) fn saved_copies(message: &Value) -> Vec<&str> {
    let mut members = ["/fullOutputPath", "/details/fullOutputPath"].into_iter();
    if let Some(path) = members.find_map(|member| message.pointer(member)?.as_str()) {
        return vec![path];
    }
    let parts = message.get("content").and_then(Value::as_array);
    let texts = (parts.into_iter().flatten()).filter_map(|part| part.get("text")?.as_str());
    let copies = texts.flat_map(str::lines).filter_map(noticed_copy);
    copies.collect()
}

/// The file that `line` names where it is Pi's notice: `[Showing ... Full output: <path>]` of its shell tool, or
/// `[Full output: <path> (read ...)]` of a server's tool or a script.
fn noticed_copy(line: &str) -> Option<&str> {
    let notice = line.strip_prefix('[')?.strip_suffix(']')?;
    let (_, path) = notice.split_once("Full output: ")?;
    Some(path.rsplit_once(" (read").map_or(path, |(path, _)| path))
}

/// Decodes a window of Pi rows, or declines it.
///
/// A message's ordinal is its window position, `index + 1`. Each decoded message's mid is its
/// row id. The sidecar retains each row through an `Arc` clone. [`encode_pi_rows`] decodes rows
/// one at a time with the same per-message decoder.
#[cfg(test)]
pub(crate) fn decode_pi_rows(rows: &[Arc<Value>]) -> Result<DecodedHarnessMessages, PiDecline> {
    decode_rows(rows)
}

/// Derives the CK window the Pi plugin encodes from the Pi rows of a native window, or declines
/// it. The derived messages carry no ordinal and no block identity, as the plugin sends them, and
/// a creation time is kept only when it is a JavaScript safe integer, as the plugin keeps it.
pub(crate) fn derive_pi_window(rows: &[Arc<Value>]) -> Result<Vec<IngressMessage>, PiDecline> {
    let mut messages = decode_rows(rows)?.messages;
    for message in &mut messages {
        message.ordinal = 0;
        let meta = &mut message.ck.meta;
        meta.ordinal = None;
        meta.created_at_ms = meta
            .created_at_ms
            .filter(|ms| (-MAX_SAFE_INTEGER..=MAX_SAFE_INTEGER).contains(ms));
    }
    Ok(messages)
}

fn decode_rows(rows: &[Arc<Value>]) -> Result<DecodedHarnessMessages, PiDecline> {
    let mut sidecar = DecodeSidecar::new(HARNESS);
    let mut decoded = Vec::with_capacity(rows.len());
    for (index, row) in rows.iter().enumerate() {
        let (mid, message, role) = classify_row(index, row)?;
        let ordinal = (index as u64).saturating_add(1);
        let (mut content, block_metas) = decode_content(message, role, ordinal);
        if role == PiRole::User {
            mark_given_files(row, &mut content);
        }
        // Capture offers a row's text as the user's only where the row carries no `userTyped`, so a value it refuses marks the row as `false` does.
        let mark = crate::harness_sources::pi_not_typed(row, role.wire_id());
        let not_typed = mark != Ok(false);
        content
            .iter_mut()
            .for_each(|block| block.not_typed = not_typed);
        for block in &mut content {
            block.is_added = role.is_synthetic_entry();
        }
        // A `typedLine` that capture refuses names no line, and neither does one that the first text block does not begin with.
        if let Ok(Some(line)) =
            mark.and_then(|marked| crate::harness_sources::pi_typed_line(row, marked))
            && let Some(first) = content
                .iter_mut()
                .find(|block| matches!(block.kind(), BlockKind::Text { .. }))
            && matches!(first.kind(), BlockKind::Text { text } if text.starts_with(line))
        {
            first.typed_line_bytes = line.len();
        }
        let origin = if role == PiRole::Assistant {
            pi_origin(message)
        } else {
            None
        };
        let ck = WireMessage::from_parts(
            role.wire_role(),
            content,
            origin,
            ProviderExtras::new(),
            HarnessMeta {
                harness_id: Some(mid.to_string()),
                ordinal: Some(ordinal),
                errored: role == PiRole::Assistant
                    && message.get("stopReason").and_then(Value::as_str) == Some("error"),
                created_at_ms: message.get("timestamp").and_then(Value::as_i64),
                ..Default::default()
            },
        );
        decoded.push(IngressMessage {
            mid: mid.to_string(),
            ordinal,
            ck,
        });
        sidecar.remember_message(
            mid.to_string(),
            HarnessMessageMeta {
                mid: mid.to_string(),
                ordinal,
                role: role.wire_id().to_string(),
                raw: Arc::clone(row),
                stable_key: None,
                blocks: block_metas,
                decoded: Vec::new(),
                folded_native_indices: Vec::new(),
            },
        );
    }
    Ok(DecodedHarnessMessages {
        messages: decoded,
        boundary: None,
        sidecar,
    })
}

/// Decodes one message's content blocks and their block metas.
fn decode_content(message: &Value, role: PiRole, ordinal: u64) -> (Vec<WireBlock>, Vec<BlockMeta>) {
    let mut content = Vec::new();
    let mut block_metas = Vec::new();
    match role {
        PiRole::User | PiRole::Custom => {
            decode_user_message(message, &mut content, &mut block_metas);
        }
        PiRole::Assistant => {
            decode_assistant_message(message, ordinal, &mut content, &mut block_metas);
        }
        PiRole::ToolResult => {
            decode_tool_result_message(message, &mut content, &mut block_metas);
        }
        PiRole::BashExecution => {
            if message.get("excludeFromContext").and_then(Value::as_bool) != Some(true) {
                let (text, output) = bash_execution(message);
                push_message_text(&mut content, &mut block_metas, text);
                content[0].shell_output = Some(Box::new(output));
            }
        }
        PiRole::BranchSummary => push_message_text(
            &mut content,
            &mut block_metas,
            [
                BRANCH_SUMMARY_PREFIX,
                message["summary"].as_str().unwrap_or_default(),
                BRANCH_SUMMARY_SUFFIX,
            ]
            .concat(),
        ),
        PiRole::CompactionSummary => push_message_text(
            &mut content,
            &mut block_metas,
            [
                COMPACTION_SUMMARY_PREFIX,
                message["summary"].as_str().unwrap_or_default(),
                COMPACTION_SUMMARY_SUFFIX,
            ]
            .concat(),
        ),
    }
    (content, block_metas)
}

fn classify_row(index: usize, row: &Value) -> Result<(&str, &Value, PiRole), PiDecline> {
    let malformed = || PiDecline::MalformedRow { index };
    // One pass over each object's entries finds its fields without a map search per field.
    let (mut id, mut message) = (None, None);
    for (key, value) in row.as_object().into_iter().flatten() {
        match key.as_str() {
            "id" => id = value.as_str(),
            "message" => message = Some(value),
            _ => {}
        }
    }
    let id = id.filter(|id| !id.is_empty()).ok_or_else(malformed)?;
    let message = message
        .filter(|message| message.is_object())
        .ok_or_else(malformed)?;
    let role_name = message
        .as_object()
        .into_iter()
        .flatten()
        .find_map(|(key, value)| (key == "role").then_some(value))
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    let role = PiRole::parse(role_name).ok_or_else(|| PiDecline::UnknownRole {
        index,
        role: role_name.to_string(),
    })?;
    if role.is_synthetic_entry() != is_reserved_id(id) {
        return Err(PiDecline::IdSpace { index, role });
    }
    Ok((id, message, role))
}

#[cfg(test)]
fn bash_execution_text(message: &Value) -> String {
    bash_execution(message).0
}

/// Pi 1.8.0 `bashExecutionToText`, with `bashTruncationNote` for a truncated result, and where in that text the output
/// stands. A command can hold the same words, so the place is counted from the pieces.
fn bash_execution(message: &Value) -> (String, Range<usize>) {
    let field = |key| message.get(key).and_then(Value::as_str);
    let command = field("command").unwrap_or_default();
    let output = field("output").filter(|output| !output.is_empty());
    let exit_code = message.get("exitCode").and_then(js_nonzero_integer_text);
    let status = if message.get("cancelled").and_then(Value::as_bool) == Some(true) {
        Some("\n\n(command cancelled)".to_string())
    } else {
        exit_code.map(|code| format!("\n\nCommand exited with code {code}"))
    };
    let saved = |key| field(key).filter(|value| !value.is_empty());
    let note = match (saved("fullOutputPath"), saved("fullOutputError")) {
        (Some(path), _) => [". Full output: ", path],
        (None, Some(error)) => [". Could not save the full output: ", error],
        (None, None) => ["", ""],
    };
    // The pieces borrow the row and the text is sized once, so a long output is copied once.
    let mut pieces = vec!["Ran `", command, "`\n"];
    pieces.extend(output.map(|_| "```\n"));
    let start: usize = pieces.iter().map(|piece| piece.len()).sum();
    let place = start..start + output.map_or(0, str::len);
    match output {
        Some(output) => pieces.extend([output, "\n```"]),
        None => pieces.push("(no output)"),
    }
    pieces.extend(status.as_deref());
    if message.get("truncated").and_then(Value::as_bool) == Some(true) {
        pieces.extend(["\n\n[Output truncated", note[0], note[1], "]"]);
    }
    (pieces.concat(), place)
}

/// Pi's `${exitCode}` uses JavaScript number formatting: JavaScript reads every JSON number as
/// an f64 and writes an integer in decimal notation when its absolute value is below `1e21` and
/// in exponent notation (`1e+21`) otherwise.
fn js_nonzero_integer_text(value: &Value) -> Option<String> {
    let number = value.as_f64()?;
    if !number.is_finite() || number.fract() != 0.0 || number == 0.0 {
        return None;
    }
    if number.abs() < 1e21 {
        return Some(format!("{number}"));
    }
    let exponent = format!("{number:e}");
    let (mantissa, exponent) = exponent.split_once('e')?;
    let sign = if exponent.starts_with('-') { "" } else { "+" };
    Some(format!("{mantissa}e{sign}{exponent}"))
}

/// Encodes canonical messages as Pi rows, reusing the window's rows matched by mid.
///
/// An untouched retained message replays its retained row `Arc`, as does any retained message named
/// in `mutation_exempt_mids`. An edited user, custom, or assistant message keeps its native parts and
/// updates the edited ones; an edited tool result rewrites its content. An edited message of a role
/// whose native shape has no content array becomes the `user` message Pi's `convertToLlm` would
/// build, under the same id. A message without a retained row is built in Pi's current shape; a
/// synthetic or unidentified one takes a reserved id derived from its encoded message, suffixed
/// with its occurrence when an equal message earlier in the output took that id. A retained
/// message whose content is empty after editing is omitted. `rows` is the window
/// [`derive_pi_window`] accepts; a repeated id retains its last row, and a window with a malformed
/// row retains no row. A message equal to its row's decoded content replays the row without
/// decoding it; an edited message whose blocks pair with its native parts without alignment
/// rewrites those parts directly, and any other edited message decodes its row and aligns it.
pub(crate) fn encode_pi_rows<'m>(
    messages: impl IntoIterator<Item = &'m WireMessage>,
    rows: &[Arc<Value>],
    mutation_exempt_mids: &[&str],
) -> Vec<Arc<Value>> {
    let retained = retained_rows(rows);
    let mut synthetic_ids = HashMap::<String, usize>::new();
    let messages = messages.into_iter();
    let mut encoded = Vec::with_capacity(messages.size_hint().0);
    encoded.extend(messages.filter_map(|message| {
        let retained = message
            .meta
            .harness_id
            .as_deref()
            .and_then(|mid| Some((mid, retained.get(mid)?)));
        match retained {
            Some((mid, &(index, _, _))) if mutation_exempt_mids.contains(&mid) => {
                Some(Arc::clone(&rows[index]))
            }
            Some((_, &(index, native, role))) => {
                if native_decodes_to(native, role, message.content()) {
                    return Some(Arc::clone(&rows[index]));
                }
                if let Some(row) = rewrite_single_block(message, &rows[index], native, role)
                    .or_else(|| rewrite_parts_in_place(message, &rows[index], native, role))
                {
                    return Some(Arc::new(row));
                }
                let ordinal = (index as u64).saturating_add(1);
                let (decoded, block_metas) = decode_content(native, role, ordinal);
                encode_with_meta(message, role, &rows[index], &block_metas, &decoded)
            }
            None => Some(Arc::new(encode_new_row(message, &mut synthetic_ids))),
        }
    }));
    encoded
}

/// The rows a decoded window retains, in window order.
#[cfg(test)]
pub(crate) fn retained_rows_of(decoded: &DecodedHarnessMessages) -> Vec<Arc<Value>> {
    decoded
        .sidecar
        .order
        .iter()
        .filter_map(|mid| decoded.sidecar.message_by_mid(mid))
        .map(|meta| Arc::clone(&meta.raw))
        .collect()
}

/// Rewrites a row whose served message is one block that differs from the row's
/// decoded content, for the shapes whose alignment needs no decoded blocks: a tool result, a
/// message whose native content is a string, and a message with one native part of a kind
/// [`native_decodes_to`] compares exactly. A tool result block pairs with the row's one decoded
/// block exactly when its id is the row's canonical call id, a single text block replaces
/// string content whole, and a lone block pairs with a lone part exactly when their kinds
/// match, so each rewrite is the one [`encode_with_meta`] makes.
/// Answers `None` for every other shape. The caller has established that the block differs.
fn rewrite_single_block(
    msg: &WireMessage,
    raw: &Value,
    native: &Value,
    role: PiRole,
) -> Option<Value> {
    let [block] = msg.content().as_slice() else {
        return None;
    };
    let message = match (role, block.kind()) {
        (PiRole::ToolResult, BlockKind::ToolResult { id, .. }) => {
            let native_id = native
                .get("toolCallId")
                .and_then(Value::as_str)
                .unwrap_or("tool");
            let mut message = clone_without(native, "content");
            update_tool_result_message(&mut message, msg, split_tool_id(native_id).0 == id);
            message
        }
        (PiRole::User | PiRole::Custom | PiRole::Assistant, BlockKind::Text { text })
            if native.get("content").is_some_and(Value::is_string) =>
        {
            let mut message = clone_without(native, "content");
            set_value(&mut message, "content", Value::String(text.clone()));
            message
        }
        (PiRole::User | PiRole::Custom | PiRole::Assistant, _) => {
            let [part] = native.get("content").and_then(Value::as_array)?.as_slice() else {
                return None;
            };
            let (kind, native_id) = single_part_meta(role, &NativeFields::of(part))?;
            // The block pairs with the part's meta exactly when their kinds match; a paired
            // block rewrites the part in place unless it is reasoning, and an unpaired block
            // replaces the part.
            let rewritten = if block_matches_meta_of(block, kind, native_id) {
                if matches!(
                    block.kind(),
                    BlockKind::Reasoning { .. } | BlockKind::RedactedReasoning { .. }
                ) {
                    part.clone()
                } else {
                    let mut rewritten = part_for_update(part, block);
                    update_content_part(&mut rewritten, block);
                    rewritten
                }
            } else {
                render_block_as_content_part(block)
            };
            let mut message = clone_without(native, "content");
            set_value(&mut message, "content", Value::Array(vec![rewritten]));
            message
        }
        _ => return None,
    };
    let mut row = row_shell(raw);
    set_value(&mut row, "message", message);
    Some(row)
}

/// Rewrites a user, custom, or assistant row whose served blocks pair one-to-one with its native
/// parts, when every part is of a kind [`part_decodes_to`] compares exactly and no block equals
/// the decoded content of a part other than its own. Then the alignment matches each block that
/// equals its own part and nothing else, and pairs each run of differing
/// blocks between matches with the parts at the same positions when every pair's kinds match,
/// so this rewrite keeps, rewrites, or replaces each part as [`encode_with_meta`] would. Answers
/// `None` for every other shape. The caller has established that some block differs.
fn rewrite_parts_in_place(
    msg: &WireMessage,
    raw: &Value,
    native: &Value,
    role: PiRole,
) -> Option<Value> {
    if !matches!(role, PiRole::User | PiRole::Custom | PiRole::Assistant) {
        return None;
    }
    let blocks = msg.content().as_slice();
    let parts = native.get("content").and_then(Value::as_array)?.as_slice();
    if parts.len() != blocks.len() || blocks.len() < 2 {
        return None;
    }
    let mut metas = Vec::with_capacity(parts.len());
    for part in parts {
        metas.push(single_part_meta(role, &NativeFields::of(part))?);
    }
    let mut equal = Vec::with_capacity(blocks.len());
    for (index, block) in blocks.iter().enumerate() {
        for (other, part) in parts.iter().enumerate() {
            if other != index && part_decodes_to(role, part, block) {
                return None;
            }
        }
        let same = part_decodes_to(role, &parts[index], block);
        // Alignment compares canonical text, which tells float zeros of opposite sign apart.
        if same && holds_float_zero(block) {
            return None;
        }
        equal.push(same);
    }
    // A run of differing blocks pairs with its parts only when every pair's kinds match.
    let mut paired = vec![false; blocks.len()];
    let mut start = 0;
    while start < blocks.len() {
        if equal[start] {
            start += 1;
            continue;
        }
        let end = (start..blocks.len())
            .find(|index| equal[*index])
            .unwrap_or(blocks.len());
        let run_pairs = (start..end).all(|index| {
            let (kind, native_id) = metas[index];
            block_matches_meta_of(&blocks[index], kind, native_id)
        });
        paired[start..end].fill(run_pairs);
        start = end;
    }
    let mut content = Vec::with_capacity(parts.len());
    for ((part, block), (same, paired)) in parts.iter().zip(blocks).zip(equal.iter().zip(&paired)) {
        if *same {
            content.push(part.clone());
        } else if *paired {
            if matches!(
                block.kind(),
                BlockKind::Reasoning { .. } | BlockKind::RedactedReasoning { .. }
            ) {
                content.push(part.clone());
            } else {
                let mut rewritten = part_for_update(part, block);
                update_content_part(&mut rewritten, block);
                content.push(rewritten);
            }
        }
    }
    content.extend(
        blocks
            .iter()
            .zip(equal.iter().zip(&paired))
            .filter(|(_, (same, paired))| !**same && !**paired)
            .map(|(block, _)| render_block_as_content_part(block)),
    );
    let mut message = clone_without(native, "content");
    set_value(&mut message, "content", Value::Array(content));
    let mut row = row_shell(raw);
    set_value(&mut row, "message", message);
    Some(row)
}

/// The meta kind and native id the decoder gives a lone native part, for the part kinds
/// [`native_decodes_to`] compares exactly; `None` for every other part.
fn single_part_meta<'a>(
    role: PiRole,
    fields: &NativeFields<'a>,
) -> Option<(&'static str, Option<&'a str>)> {
    match (role, NativeFields::str(fields.kind)?) {
        (_, "text") => Some(("text", None)),
        (PiRole::User | PiRole::Custom, "image") => Some(("image", None)),
        (PiRole::Assistant, "thinking") => Some((
            if NativeFields::flag(fields.redacted) {
                "redacted_reasoning"
            } else {
                "reasoning"
            },
            None,
        )),
        (PiRole::Assistant, "toolCall") => Some((
            "tool_call",
            Some(NativeFields::str(fields.id).or_else(|| NativeFields::str(fields.call_id))?),
        )),
        _ => None,
    }
}

/// [`block_matches_meta`] for a meta of `kind` whose native id is `native_id`.
fn block_matches_meta_of(block: &WireBlock, kind: &str, native_id: Option<&str>) -> bool {
    match block.kind() {
        BlockKind::Text { text } => {
            kind == "text"
                || (text.is_empty() && matches!(kind, "reasoning" | "redacted_reasoning"))
        }
        BlockKind::Reasoning { .. } => kind == "reasoning",
        BlockKind::RedactedReasoning { .. } => matches!(kind, "reasoning" | "redacted_reasoning"),
        BlockKind::ToolCall { id, .. } => {
            kind == "tool_call"
                && native_id.is_none_or(|native| split_tool_id(native).0 == id.as_str())
        }
        BlockKind::ToolResult { id, .. } => {
            kind == "tool_result"
                && native_id.is_none_or(|native| split_tool_id(native).0 == id.as_str())
        }
        BlockKind::Media(_) => kind == "image",
        BlockKind::Opaque(opaque) => kind == opaque.kind,
    }
}

/// Each row's window index, message, and role by id; empty when any row is malformed.
fn retained_rows(rows: &[Arc<Value>]) -> HashMap<&str, (usize, &Value, PiRole)> {
    let mut retained = HashMap::with_capacity(rows.len());
    for (index, row) in rows.iter().enumerate() {
        let Ok((id, message, role)) = classify_row(index, row) else {
            return HashMap::new();
        };
        retained.insert(id, (index, message, role));
    }
    retained
}

/// Whether `blocks` are exactly the blocks `decode_content` gives `message`, so the
/// encoder replays the row. Each check reads the native fields the decoder reads and compares
/// them in place. A role or part shape it does not compare answers `false`, and the caller
/// decodes the row and aligns it.
fn native_decodes_to(message: &Value, role: PiRole, blocks: &[WireBlock]) -> bool {
    match role {
        PiRole::User | PiRole::Custom => match content_of(message) {
            Some(Value::String(text)) => {
                matches!(blocks, [block] if is_text_block(block, text, None))
            }
            Some(Value::Array(parts)) => {
                parts.len() == blocks.len()
                    && parts
                        .iter()
                        .zip(blocks)
                        .all(|(part, block)| part_decodes_to(role, part, block))
            }
            _ => blocks.is_empty(),
        },
        PiRole::Assistant => match content_of(message).and_then(Value::as_array) {
            Some(parts) => {
                parts.len() == blocks.len()
                    && parts
                        .iter()
                        .zip(blocks)
                        .all(|(part, block)| part_decodes_to(role, part, block))
            }
            None => blocks.is_empty(),
        },
        PiRole::ToolResult => matches!(blocks, [block] if tool_result_decodes_to(message, block)),
        PiRole::BashExecution | PiRole::BranchSummary | PiRole::CompactionSummary => false,
    }
}

/// A native message's `content`, found by one pass over its entries.
fn content_of(message: &Value) -> Option<&Value> {
    message
        .as_object()?
        .iter()
        .find_map(|(key, value)| (key == "content").then_some(value))
}

/// The native fields the decoder reads, gathered in one pass over an object's entries, so each
/// is found without a separate map search.
#[derive(Default)]
struct NativeFields<'a> {
    kind: Option<&'a Value>,
    text: Option<&'a Value>,
    text_signature: Option<&'a Value>,
    thinking: Option<&'a Value>,
    thinking_signature: Option<&'a Value>,
    redacted: Option<&'a Value>,
    id: Option<&'a Value>,
    call_id: Option<&'a Value>,
    arguments: Option<&'a Value>,
    thought_signature: Option<&'a Value>,
    name: Option<&'a Value>,
    mime_type: Option<&'a Value>,
    mime: Option<&'a Value>,
    data: Option<&'a Value>,
    url: Option<&'a Value>,
    filename: Option<&'a Value>,
    tool_call_id: Option<&'a Value>,
    tool_name: Option<&'a Value>,
    is_error: Option<&'a Value>,
    content: Option<&'a Value>,
    /// The value is an object whose only fields are `type` and `text`.
    only_type_and_text: bool,
}

impl<'a> NativeFields<'a> {
    fn of(value: &'a Value) -> Self {
        let mut fields = Self {
            only_type_and_text: value.is_object(),
            ..Self::default()
        };
        for (key, field) in value.as_object().into_iter().flatten() {
            let slot = match key.as_str() {
                "type" => &mut fields.kind,
                "text" => &mut fields.text,
                "textSignature" => &mut fields.text_signature,
                "thinking" => &mut fields.thinking,
                "thinkingSignature" => &mut fields.thinking_signature,
                "redacted" => &mut fields.redacted,
                "id" => &mut fields.id,
                "callId" => &mut fields.call_id,
                "arguments" => &mut fields.arguments,
                "thoughtSignature" => &mut fields.thought_signature,
                "name" => &mut fields.name,
                "mimeType" => &mut fields.mime_type,
                "mime" => &mut fields.mime,
                "data" => &mut fields.data,
                "url" => &mut fields.url,
                "filename" => &mut fields.filename,
                "toolCallId" => &mut fields.tool_call_id,
                "toolName" => &mut fields.tool_name,
                "isError" => &mut fields.is_error,
                "content" => &mut fields.content,
                _ => {
                    fields.only_type_and_text = false;
                    continue;
                }
            };
            if !matches!(key.as_str(), "type" | "text") {
                fields.only_type_and_text = false;
            }
            *slot = Some(field);
        }
        fields
    }

    fn str(field: Option<&'a Value>) -> Option<&'a str> {
        field.and_then(Value::as_str)
    }

    fn flag(field: Option<&'a Value>) -> bool {
        field.and_then(Value::as_bool).unwrap_or(false)
    }
}

/// Whether `block` is exactly the block the decoder gives one native content part of a `role`
/// message; a part kind [`single_part_meta`] does not name answers `false`.
fn part_decodes_to(role: PiRole, part: &Value, block: &WireBlock) -> bool {
    match role {
        PiRole::Assistant => assistant_part_decodes_to(part, block),
        _ => {
            let fields = NativeFields::of(part);
            match NativeFields::str(fields.kind) {
                Some("text") => text_part_decodes_to(&fields, block),
                Some("image") => {
                    pi_extras_are(block, &[])
                        && matches!(block.kind(), BlockKind::Media(media)
                            if media_part_decodes_to(part, &fields, media))
                }
                _ => false,
            }
        }
    }
}

fn assistant_part_decodes_to(part: &Value, block: &WireBlock) -> bool {
    let fields = NativeFields::of(part);
    match NativeFields::str(fields.kind) {
        Some("text") => text_part_decodes_to(&fields, block),
        Some("thinking") => {
            if !pi_extras_are(block, &[]) {
                return false;
            }
            let thinking = NativeFields::str(fields.thinking);
            let signature = NativeFields::str(fields.thinking_signature);
            if NativeFields::flag(fields.redacted) {
                matches!(block.kind(), BlockKind::RedactedReasoning { data }
                    if data == signature.or(thinking).unwrap_or_default())
            } else {
                matches!(block.kind(), BlockKind::Reasoning { text, signature: decoded }
                    if text == thinking.unwrap_or_default() && decoded.as_deref() == signature)
            }
        }
        Some("toolCall") => tool_call_part_decodes_to(&fields, block),
        _ => false,
    }
}

fn text_part_decodes_to(fields: &NativeFields<'_>, block: &WireBlock) -> bool {
    is_text_block(
        block,
        NativeFields::str(fields.text).unwrap_or_default(),
        NativeFields::str(fields.text_signature),
    )
}

/// Whether `block` is a text block holding `text` whose Pi extras carry exactly
/// `signature` as `textSignature`.
fn is_text_block(block: &WireBlock, text: &str, signature: Option<&str>) -> bool {
    matches!(block.kind(), BlockKind::Text { text: decoded } if decoded == text)
        && match signature {
            Some(signature) => pi_extras_are(block, &[("textSignature", signature)]),
            None => pi_extras_are(block, &[]),
        }
}

fn tool_call_part_decodes_to(fields: &NativeFields<'_>, block: &WireBlock) -> bool {
    let BlockKind::ToolCall {
        id,
        name,
        input,
        provider_executed,
    } = block.kind()
    else {
        return false;
    };
    // A call without an id decodes to a synthesized one; the caller decodes it.
    let Some(native_id) =
        NativeFields::str(fields.id).or_else(|| NativeFields::str(fields.call_id))
    else {
        return false;
    };
    let (canonical_id, item_id) = split_tool_id(native_id);
    let input_matches = match fields.arguments {
        Some(arguments) => input == arguments,
        None => input.as_object().is_some_and(serde_json::Map::is_empty),
    };
    let mut extras = Vec::with_capacity(3);
    if let Some(signature) = NativeFields::str(fields.thought_signature) {
        extras.push(("thoughtSignature", signature));
    }
    if let Some(item_id) = item_id {
        extras.push(("itemId", item_id));
    }
    extras.push(("nativeToolCallId", native_id));
    !provider_executed
        && id == canonical_id
        && name == NativeFields::str(fields.name).unwrap_or("tool")
        && input_matches
        && pi_extras_are(block, &extras)
}

fn tool_result_decodes_to(message: &Value, block: &WireBlock) -> bool {
    let BlockKind::ToolResult {
        id,
        tool_name,
        output,
        provider_executed,
    } = block.kind()
    else {
        return false;
    };
    let fields = NativeFields::of(message);
    let native_id = NativeFields::str(fields.tool_call_id).unwrap_or("tool");
    let (canonical_id, item_id) = split_tool_id(native_id);
    let extras_match = match item_id {
        Some(item_id) => pi_extras_are(
            block,
            &[("itemId", item_id), ("nativeToolCallId", native_id)],
        ),
        None => pi_extras_are(block, &[]),
    };
    !provider_executed
        && id == canonical_id
        && tool_name == NativeFields::str(fields.tool_name).unwrap_or(UNNAMED_TOOL)
        && extras_match
        && output.provider_extras.is_empty()
        && tool_output_decodes_to(
            fields.content,
            NativeFields::flag(fields.is_error),
            &output.kind,
        )
}

/// Mirrors [`pi_tool_result_output`] exactly: equal answers `true` and every difference `false`.
fn tool_output_decodes_to(content: Option<&Value>, is_error: bool, output: &OutputKind) -> bool {
    let text_output = |text: &str| match output {
        OutputKind::Text { text: decoded } => !is_error && decoded == text,
        OutputKind::ErrorText { text: decoded } => is_error && decoded == text,
        _ => false,
    };
    let Some(parts) = content.and_then(Value::as_array) else {
        return text_output("");
    };
    if let [part] = parts.as_slice() {
        let fields = NativeFields::of(part);
        if fields.only_type_and_text && NativeFields::str(fields.kind) == Some("text") {
            return text_output(NativeFields::str(fields.text).unwrap_or_default());
        }
    }
    let blocks = match output {
        OutputKind::Content { blocks } if !is_error => blocks,
        OutputKind::ErrorContent { blocks } if is_error => blocks,
        _ => return false,
    };
    parts.len() == blocks.len()
        && parts.iter().zip(blocks).all(|(part, block)| {
            let fields = NativeFields::of(part);
            let kind_matches = match (NativeFields::str(fields.kind), &block.kind) {
                (Some("text"), ResultBlockKind::Text { text }) => {
                    text == NativeFields::str(fields.text).unwrap_or_default()
                }
                (Some("image" | "file"), ResultBlockKind::Media { media }) => {
                    media_part_decodes_to(part, &fields, media)
                }
                (Some("text" | "image" | "file"), _) => false,
                (kind, ResultBlockKind::Opaque { opaque }) => {
                    opaque.kind == kind.unwrap_or("unknown")
                        && opaque.raw == *part
                        && opaque.arc.is_none()
                        && is_pi_harness_source(&opaque.source)
                }
                _ => false,
            };
            kind_matches
                && block.provider_extras.len() == 1
                && block.provider_extras.get(HARNESS).is_some_and(|namespace| {
                    namespace.len() == 1 && namespace.get("rawResultPart") == Some(part)
                })
        })
}

/// Whether `source` is the `{"type": "harness", "harness": "pi"}` source of a Pi opaque block.
fn is_pi_harness_source(source: &Value) -> bool {
    source.as_object().is_some_and(|source| {
        source.len() == 2
            && source.get("type").and_then(Value::as_str) == Some("harness")
            && source.get("harness").and_then(Value::as_str) == Some(HARNESS)
    })
}

/// Mirrors [`pi_media_from_part`].
fn media_part_decodes_to(part: &Value, fields: &NativeFields<'_>, media: &MediaBlock) -> bool {
    let media_type = NativeFields::str(fields.mime_type)
        .or_else(|| NativeFields::str(fields.mime))
        .unwrap_or("application/octet-stream");
    let source_matches = |kind: &str, key: &str, value: &Value| {
        media.source.as_object().is_some_and(|source| {
            source.len() == 2
                && source.get("type").and_then(Value::as_str) == Some(kind)
                && source.get(key) == Some(value)
        })
    };
    let source = if let Some(data) = fields.data.filter(|data| data.is_string()) {
        source_matches("data_base64", "data", data)
    } else if let Some(url) = fields.url.filter(|url| url.is_string()) {
        source_matches("url", "url", url)
    } else {
        source_matches("opaque", "raw", part)
    };
    media.media_type == media_type
        && media.kind == media_kind(media_type)
        && media.filename.as_deref() == NativeFields::str(fields.filename)
        && source
}

/// Whether `block`'s extras outside the codec identity namespace are exactly a Pi namespace
/// holding `fields` as strings, or no namespace when `fields` is empty.
fn pi_extras_are(block: &WireBlock, fields: &[(&str, &str)]) -> bool {
    let mut namespaces = block
        .provider_extras
        .iter()
        .filter(|(namespace, _)| namespace.as_str() != BLOCK_IDENTITY_NAMESPACE);
    let Some((namespace, values)) = namespaces.next() else {
        return fields.is_empty();
    };
    !fields.is_empty()
        && namespaces.next().is_none()
        && namespace == HARNESS
        && values.len() == fields.len()
        && fields
            .iter()
            .all(|(key, expected)| values.get(*key).and_then(Value::as_str) == Some(*expected))
}

fn split_tool_id(native_id: &str) -> (&str, Option<&str>) {
    match native_id.split_once('|') {
        Some((call_id, item_id)) => (call_id, Some(item_id)),
        None => (native_id, None),
    }
}

fn decode_user_message(
    message: &Value,
    content: &mut Vec<WireBlock>,
    block_metas: &mut Vec<BlockMeta>,
) {
    match message.get("content") {
        Some(Value::String(text)) => push_message_text(content, block_metas, text.clone()),
        Some(Value::Array(parts)) => {
            for (part_index, part) in parts.iter().enumerate() {
                match part.get("type").and_then(Value::as_str) {
                    Some("text") => {
                        let text = string_field(part, "text").unwrap_or_default();
                        let block = block_with_pi_extras(
                            BlockKind::Text { text },
                            pi_extras_for_text(part),
                        );
                        push_block(content, block_metas, block, part_index, part, "text");
                    }
                    Some("image") => {
                        let block = WireBlock::bare(BlockKind::Media(pi_media_from_part(part)));
                        push_block(content, block_metas, block, part_index, part, "image");
                    }
                    Some(other) => {
                        let block = opaque_block(other, part.clone(), None);
                        push_block(content, block_metas, block, part_index, part, other);
                    }
                    None => {
                        let block = opaque_block("unknown", part.clone(), None);
                        push_block(content, block_metas, block, part_index, part, "unknown");
                    }
                }
            }
        }
        _ => {}
    }
}

/// How the block begins that Pi writes for a file by its absolute path, and the most bytes that Linux takes for one, with
/// the zero byte that ends it.
const OPENS_A_FILE: &str = "<file name=\"/";
const LONGEST_PATH: usize = 4_096;

/// Where in `text`, a user's message, what was read of the files stands that the user gave with it. Pi 1.10.0 writes one
/// block for each that is not empty ahead of what was typed (`pi @notes.md "question"`, `file-processor.js`): `<file name="PATH">`, its text
/// and a line `</file>`, or on the opening line a picture's hints, or none, and `</file>`. Nothing is escaped, so a path can
/// hold a break, a block ends at the first line that can end it, and what a file holds behind such a line counts as typed.
/// The place runs from behind the first opening to the closing of the last block that directly follows another, without the
/// breaks that Pi writes around a text. Where a picture's closing ends it, the break behind the first opening is part of it,
/// so that the text with its size in the place is read as such files again. Of a text that `goes_on` behind its end, a block
/// without a closing takes the rest,
/// where its opening ends or can still end.
pub(crate) fn given_files_place(text: &str, goes_on: bool) -> Option<Range<usize>> {
    let (mut at, mut first, mut place) = (0, None, None);
    while text[at..].starts_with(OPENS_A_FILE) {
        let block = &text[at..];
        let line = block
            .split('\n')
            .next()
            .filter(|line| line.ends_with("\">"));
        let opened = line.map(str::len).or_else(|| Some(block.find("\">")? + 2));
        let opened = opened.unwrap_or(block.len());
        if opened > OPENS_A_FILE.len() + LONGEST_PATH {
            break;
        }
        let inner = &block[opened..];
        let closing = match inner.starts_with('\n') {
            true => "\n</file>",
            false => "</file>",
        };
        let mut ends = inner.match_indices(closing).filter_map(|(ahead, _)| {
            let behind = ahead + closing.len();
            (inner[behind..].is_empty() || inner[behind..].starts_with('\n')).then_some(behind)
        });
        let (held, next) = match ends.next() {
            Some(end) => {
                let held = &inner[..end - "</file>".len()];
                (held.strip_suffix('\n').unwrap_or(held), end + 1)
            }
            None if goes_on => (inner, inner.len()),
            None => break,
        };
        let end = at + opened + held.len();
        let first = *first.get_or_insert(at + opened);
        let start = first
            + usize::from(
                [inner, &text[first..]]
                    .iter()
                    .all(|it| it.starts_with('\n')),
            );
        place = Some(start.min(end)..end);
        at = (at + opened + next).min(text.len());
    }
    place
}

/// [`given_files_place`] of `text`, the first text of `row`. The plugin knows more than the text shows, so where the row names
/// the place in its `givenFiles`, as two counts of bytes, that counts. Of a text that they do not fit, and behind any other
/// value, nothing is kept.
fn files_in(row: &Value, text: &str) -> Option<Range<usize>> {
    let Some(named) = row.get("givenFiles") else {
        return given_files_place(text, false);
    };
    let ends = <Vec<usize> as serde::Deserialize>::deserialize(named).ok();
    match ends.as_deref() {
        Some(&[start, end]) if text.get(start..end).is_some() => Some(start..end),
        _ => Some(0..text.len()),
    }
}

/// Marks what was read of the files that the user gave with the message of `row`: its place in the first text, and each
/// picture.
fn mark_given_files(row: &Value, content: &mut [WireBlock]) {
    let mut texts = content.iter().enumerate();
    let place = texts.find_map(|(at, block)| match block.kind() {
        BlockKind::Text { text } => Some((at, files_in(row, text))),
        _ => None,
    });
    if let Some((at, Some(place))) = place {
        let pictures = content
            .iter_mut()
            .filter(|block| matches!(block.kind(), BlockKind::Media(_)));
        pictures.for_each(|picture| picture.given_file = Some(Box::new(0..0)));
        content[at].given_file = Some(Box::new(place));
    }
}

/// `row`, a native row of the user's, with the size of what was read of the files given with it in its place, or `None`
/// where it holds none.
pub(crate) fn without_given_files(row: &Value) -> Option<Value> {
    let at = match row["message"]["content"].as_array() {
        Some(items) => {
            let first = items.iter().position(|item| item["type"] == "text")?;
            format!("/message/content/{first}/text")
        }
        None => "/message/content".to_owned(),
    };
    let text = row.pointer(&at)?.as_str()?;
    let cut = crate::wire::with_its_size(text, &files_in(row, text)?)?;
    let mut row = row.clone();
    *row.pointer_mut(&at)? = Value::String(cut);
    Some(row)
}

fn decode_assistant_message(
    message: &Value,
    ordinal: u64,
    content: &mut Vec<WireBlock>,
    block_metas: &mut Vec<BlockMeta>,
) {
    let Some(parts) = message.get("content").and_then(Value::as_array) else {
        return;
    };
    for (part_index, part) in parts.iter().enumerate() {
        match part.get("type").and_then(Value::as_str) {
            Some("text") => {
                let text = string_field(part, "text").unwrap_or_default();
                let block =
                    block_with_pi_extras(BlockKind::Text { text }, pi_extras_for_text(part));
                push_block(content, block_metas, block, part_index, part, "text");
            }
            Some("thinking") => {
                let redacted = part
                    .get("redacted")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                if redacted {
                    let data = string_field(part, "thinkingSignature")
                        .or_else(|| string_field(part, "thinking"))
                        .unwrap_or_default();
                    let block = WireBlock::bare(BlockKind::RedactedReasoning { data });
                    push_block(
                        content,
                        block_metas,
                        block,
                        part_index,
                        part,
                        "redacted_reasoning",
                    );
                } else {
                    let text = string_field(part, "thinking").unwrap_or_default();
                    let signature = string_field(part, "thinkingSignature");
                    let block = WireBlock::bare(BlockKind::Reasoning { text, signature });
                    push_block(content, block_metas, block, part_index, part, "reasoning");
                }
            }
            Some("toolCall") => {
                let input = part.get("arguments").cloned().unwrap_or_else(|| json!({}));
                let native_id = string_field(part, "id")
                    .or_else(|| string_field(part, "callId"))
                    .unwrap_or_else(|| {
                        synth_tool_id(ordinal, part_index, &tool_name(part), &input)
                    });
                let (canonical_id, item_id) = canonical_tool_id(&native_id);
                let extras = pi_extras_for_tool(part, item_id.as_deref(), &native_id);
                let block = WireBlock::with_provider_extras(
                    BlockKind::ToolCall {
                        id: canonical_id,
                        name: tool_name(part),
                        input,
                        provider_executed: false,
                    },
                    extras,
                );
                push_block(content, block_metas, block, part_index, part, "tool_call");
                if let Some(last) = block_metas.last_mut() {
                    last.native_id = Some(native_id);
                    last.item_id = item_id;
                }
            }
            Some(other) => {
                let block = opaque_block(other, part.clone(), opaque_arc(part));
                push_block(content, block_metas, block, part_index, part, other);
            }
            None => {
                let block = opaque_block("unknown", part.clone(), None);
                push_block(content, block_metas, block, part_index, part, "unknown");
            }
        }
    }
}

/// The name that `message`, a tool result, has of its own.
pub(crate) fn result_name(message: &Value) -> &str {
    message["toolName"].as_str().unwrap_or(UNNAMED_TOOL)
}

/// The tools that the tool of `message`, a tool result, called, each once, by Pi's record `nestedCalls`, as [`WireBlock::called_tools`] holds them: none without the record, and one empty name where it is not complete or cannot be read.
pub(crate) fn called_tools(message: &Value) -> BTreeSet<&str> {
    let Some(record) = message.get("nestedCalls") else {
        return BTreeSet::new();
    };
    let calls = record["calls"].as_array();
    let calls = calls.filter(|_| record["complete"] == true);
    calls
        .and_then(|calls| calls.iter().map(|call| call["name"].as_str()).collect())
        .unwrap_or_else(|| BTreeSet::from([""]))
}

fn decode_tool_result_message(
    message: &Value,
    content: &mut Vec<WireBlock>,
    block_metas: &mut Vec<BlockMeta>,
) {
    let native_id = string_field(message, "toolCallId").unwrap_or_else(|| "tool".to_string());
    let (canonical_id, item_id) = canonical_tool_id(&native_id);
    let tool_name = result_name(message).to_owned();
    let is_error = message
        .get("isError")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let output = pi_tool_result_output(message, is_error);
    let mut extras = ProviderExtras::new();
    if let Some(item_id) = item_id.as_deref() {
        insert_pi_extra(&mut extras, "itemId", Value::String(item_id.to_string()));
        insert_pi_extra(
            &mut extras,
            "nativeToolCallId",
            Value::String(native_id.clone()),
        );
    }
    let mut block = WireBlock::with_provider_extras(
        BlockKind::ToolResult {
            id: canonical_id,
            tool_name,
            output,
            provider_executed: false,
        },
        extras,
    );
    block.called_tools = called_tools(message).into_iter().map(Into::into).collect();
    push_block(content, block_metas, block, 0, &Value::Null, "tool_result");
    if let Some(last) = block_metas.last_mut() {
        last.native_id = Some(native_id);
        last.item_id = item_id;
    }
}

/// Pushes a text block decoded from the whole message rather than from one content part.
fn push_message_text(content: &mut Vec<WireBlock>, block_metas: &mut Vec<BlockMeta>, text: String) {
    let block = WireBlock::bare(BlockKind::Text { text });
    push_block(content, block_metas, block, 0, &Value::Null, "text");
}

fn push_block(
    content: &mut Vec<WireBlock>,
    block_metas: &mut Vec<BlockMeta>,
    block: WireBlock,
    native_index: usize,
    raw: &Value,
    kind: &str,
) {
    block_metas.push(BlockMeta {
        block_index: content.len(),
        kind: kind.to_string(),
        native_index: Some(native_index),
        native_id: string_field(raw, "id").or_else(|| string_field(raw, "toolCallId")),
        item_id: None,
    });
    content.push(block);
}

fn encode_with_meta(
    msg: &WireMessage,
    role: PiRole,
    raw: &Arc<Value>,
    block_metas: &[BlockMeta],
    decoded: &[WireBlock],
) -> Option<Arc<Value>> {
    // A row whose blocks equal its decoded blocks as values is the retained row, signs of float
    // zeros included, as an OpenCode envelope equal to its retained one is; the alignment below
    // keeps signed zeros apart for every row that differs.
    if replays_retained_row(msg, block_metas, decoded) {
        return Some(Arc::clone(raw));
    }
    let mut matched_metas = match_block_metas(
        msg.content(),
        block_metas,
        block_matches_meta,
        decoded,
        None,
    );
    matched_metas.pair_in_place_edits(msg.content(), block_metas, block_matches_meta);
    if msg.content().is_empty() {
        return None;
    }
    let native = raw.get("message")?;
    // The edited row copies only the native fields it keeps: every branch below writes the
    // message's `content` afresh.
    let message = match role {
        PiRole::ToolResult => {
            let matched = msg
                .content()
                .iter()
                .zip(&matched_metas.by_block)
                .find(|(block, _)| matches!(block.kind(), BlockKind::ToolResult { .. }))
                .map(|(_, matched)| matched.is_some())?;
            let mut message = clone_without(native, "content");
            update_tool_result_message(&mut message, msg, matched);
            message
        }
        PiRole::User | PiRole::Custom | PiRole::Assistant => {
            let mut message = clone_without(native, "content");
            update_pi_message_content(
                &mut message,
                native.get("content"),
                msg,
                &matched_metas,
                decoded,
            );
            message
        }
        PiRole::BashExecution | PiRole::BranchSummary | PiRole::CompactionSummary => {
            let timestamp = native.get("timestamp").cloned().unwrap_or(Value::from(0));
            json!({
                "role": "user",
                "content": msg.content().iter().map(render_block_as_content_part).collect::<Vec<_>>(),
                "timestamp": timestamp,
            })
        }
    };
    let mut row = row_shell(raw);
    set_value(&mut row, "message", message);
    Some(Arc::new(row))
}

/// The row a re-rendered message is set into: its id alone. The session entry's `type` and `parentId` and the adapter's `userTyped`, `typedLine`, `typedAt` and `givenFiles` travel on the request only, so a re-rendered row is the same bytes with or without them; a kept row is the row as submitted.
fn row_shell(raw: &Value) -> Value {
    let mut row = serde_json::Map::new();
    if let Some(id) = raw.get("id") {
        row.insert("id".to_owned(), id.clone());
    }
    Value::Object(row)
}

/// Clones `value` without its `key` field; a value that is not an object clones whole.
fn clone_without(value: &Value, key: &str) -> Value {
    match value.as_object() {
        Some(object) => Value::Object(
            object
                .iter()
                .filter(|(field, _)| field.as_str() != key)
                .map(|(field, value)| (field.clone(), value.clone()))
                .collect(),
        ),
        None => value.clone(),
    }
}

/// Copies a native part that [`update_content_part`] rewrites with `block`, without the field
/// the rewrite replaces whole.
fn part_for_update(part: &Value, block: &WireBlock) -> Value {
    match block.kind() {
        BlockKind::Text { .. } if part["type"] == "text" => clone_without(part, "text"),
        // A text that stands for reasoning takes its part's place and none of its words.
        BlockKind::Text { .. } => ["thinking", "thinkingSignature", "redacted"]
            .iter()
            .fold(clone_without(part, "text"), |part, key| {
                clone_without(&part, key)
            }),
        BlockKind::ToolCall { .. } => clone_without(part, "arguments"),
        BlockKind::Media(_) | BlockKind::Opaque(_) | BlockKind::ToolResult { .. } => Value::Null,
        BlockKind::Reasoning { .. } | BlockKind::RedactedReasoning { .. } => part.clone(),
    }
}

fn replays_retained_row(
    msg: &WireMessage,
    block_metas: &[BlockMeta],
    decoded: &[WireBlock],
) -> bool {
    msg.content().len() == block_metas.len()
        && msg
            .content()
            .iter()
            .zip(block_metas)
            .all(|(block, block_meta)| {
                block_matches_meta(block, block_meta)
                    && decoded
                        .get(block_meta.block_index)
                        .is_some_and(|decoded| equals_decoded_block(block, decoded))
            })
}

fn block_matches_meta(block: &WireBlock, meta: &BlockMeta) -> bool {
    block_matches_meta_of(block, &meta.kind, meta.native_id.as_deref())
}

fn update_pi_message_content(
    message: &mut Value,
    native_content: Option<&Value>,
    msg: &WireMessage,
    matched_metas: &MatchedBlockMetas<'_>,
    decoded: &[WireBlock],
) {
    if msg.content().len() == 1
        && native_content.is_some_and(Value::is_string)
        && let Some(block) = msg.content().first()
        && let BlockKind::Text { text } = block.kind()
    {
        set_value(message, "content", Value::String(text.clone()));
        return;
    }

    let native_parts: &[Value] = match native_content {
        Some(Value::Array(parts)) => parts,
        _ => &[],
    };
    let string_part;
    let native_parts = match native_content {
        Some(Value::String(text)) if !text.is_empty() => {
            string_part = [json!({ "type": "text", "text": text })];
            &string_part[..]
        }
        _ => native_parts,
    };
    if native_parts.is_empty() {
        // Blocks are placed in output order, so a block whose meta names part 0 rewrites the
        // part an earlier block pushed.
        let mut parts = Vec::new();
        for (block, block_meta) in msg.content().iter().zip(&matched_metas.by_block) {
            if let Some(part_index) = block_meta.and_then(|block_meta| block_meta.native_index)
                && let Some(part) = parts.get_mut(part_index)
            {
                if block_meta.is_some_and(|meta| decoded_matches(decoded, None, block, meta)) {
                    continue;
                }
                if !matches!(
                    block.kind(),
                    BlockKind::Reasoning { .. } | BlockKind::RedactedReasoning { .. }
                ) {
                    update_content_part(part, block);
                }
                continue;
            }
            parts.push(render_block_as_content_part(block));
        }
        parts = matched_metas.remove_unretained_native_parts(parts);
        set_value(message, "content", Value::Array(parts));
        return;
    }
    // Every meta names a native part, so each rewrite lands in place; a native part a block
    // rewrites copies only what the rewrite keeps.
    let mut rewrites: Vec<Option<&WireBlock>> = vec![None; native_parts.len()];
    let mut placed = Vec::with_capacity(msg.content().len());
    for (block, block_meta) in msg.content().iter().zip(&matched_metas.by_block) {
        let part_index = block_meta
            .and_then(|block_meta| block_meta.native_index)
            .filter(|part_index| *part_index < native_parts.len());
        if let Some(part_index) = part_index
            && !block_meta.is_some_and(|meta| decoded_matches(decoded, None, block, meta))
            && !matches!(
                block.kind(),
                BlockKind::Reasoning { .. } | BlockKind::RedactedReasoning { .. }
            )
        {
            rewrites[part_index] = Some(block);
        }
        placed.push(part_index.is_some());
    }
    let mut parts: Vec<Value> = native_parts
        .iter()
        .zip(&rewrites)
        .map(|(part, rewrite)| match rewrite {
            Some(block) => {
                let mut part = part_for_update(part, block);
                update_content_part(&mut part, block);
                part
            }
            None => part.clone(),
        })
        .collect();
    parts.extend(
        msg.content()
            .iter()
            .zip(placed)
            .filter(|(_, placed)| !placed)
            .map(|(block, _)| render_block_as_content_part(block)),
    );
    parts = matched_metas.remove_unretained_native_parts(parts);
    set_value(message, "content", Value::Array(parts));
}

fn update_tool_result_message(raw: &mut Value, msg: &WireMessage, preserve_existing_id: bool) {
    let Some(block) = msg
        .content()
        .iter()
        .find(|block| matches!(block.kind(), BlockKind::ToolResult { .. }))
    else {
        return;
    };
    if let BlockKind::ToolResult {
        id,
        tool_name,
        output,
        ..
    } = block.kind()
    {
        let existing = preserve_existing_id
            .then(|| string_field(raw, "toolCallId"))
            .flatten();
        set_string(raw, "role", "toolResult");
        set_string(
            raw,
            "toolCallId",
            &native_tool_id(id, &block.provider_extras, existing),
        );
        set_string(raw, "toolName", tool_name);
        let is_error = matches!(
            output.kind,
            OutputKind::ErrorText { .. }
                | OutputKind::ErrorJson { .. }
                | OutputKind::ErrorContent { .. }
                | OutputKind::ExecutionDenied { .. }
        );
        set_value(raw, "isError", Value::Bool(is_error));
        set_value(
            raw,
            "content",
            Value::Array(render_tool_result_content(output)),
        );
    }
}

fn update_content_part(part: &mut Value, block: &WireBlock) {
    match block.kind() {
        BlockKind::Text { text } => {
            set_string(part, "type", "text");
            set_string(part, "text", text);
            if let Some(sig) = block
                .provider_extras
                .get(HARNESS)
                .and_then(|ns| ns.get("textSignature"))
                .and_then(Value::as_str)
            {
                set_string(part, "textSignature", sig);
            }
        }
        BlockKind::Reasoning { text, signature } => {
            set_string(part, "type", "thinking");
            set_string(part, "thinking", text);
            if let Some(signature) = signature {
                set_string(part, "thinkingSignature", signature);
            }
        }
        BlockKind::RedactedReasoning { data } => {
            set_string(part, "type", "thinking");
            set_string(part, "thinking", "");
            set_string(part, "thinkingSignature", data);
            set_value(part, "redacted", Value::Bool(true));
        }
        BlockKind::ToolCall {
            id, name, input, ..
        } => {
            let existing = string_field(part, "id");
            set_string(part, "type", "toolCall");
            set_string(
                part,
                "id",
                &native_tool_id(id, &block.provider_extras, existing),
            );
            set_string(part, "name", name);
            set_value(part, "arguments", input.clone());
            if let Some(sig) = block
                .provider_extras
                .get(HARNESS)
                .and_then(|ns| ns.get("thoughtSignature"))
                .and_then(Value::as_str)
            {
                set_string(part, "thoughtSignature", sig);
            }
        }
        BlockKind::Media(media) => {
            *part = render_media_part(media);
        }
        BlockKind::Opaque(opaque) => {
            *part = opaque.raw.clone();
        }
        BlockKind::ToolResult { .. } => {
            *part = render_block_as_content_part(block);
        }
    }
}

fn encode_new_row(msg: &WireMessage, synthetic_ids: &mut HashMap<String, usize>) -> Value {
    let message = if msg.role == "tool" {
        let mut raw =
            json!({ "role": "toolResult", "content": [], "timestamp": SYNTHETIC_TIMESTAMP });
        update_tool_result_message(&mut raw, msg, false);
        raw
    } else {
        let content: Vec<Value> = msg
            .content()
            .iter()
            .map(render_block_as_content_part)
            .collect();
        if msg.role == "assistant" {
            let stop_reason = if content.iter().any(|part| part["type"] == "toolCall") {
                "toolUse"
            } else {
                "stop"
            };
            json!({
                "role": "assistant",
                "content": content,
                "api": msg.origin.as_ref().map(|o| o.api.as_str()).unwrap_or(""),
                "provider": msg.origin.as_ref().map(|o| o.provider.as_str()).unwrap_or(""),
                "model": msg.origin.as_ref().map(|o| o.model.as_str()).unwrap_or(""),
                "usage": {
                    "input": 0,
                    "output": 0,
                    "cacheRead": 0,
                    "cacheWrite": 0,
                    "totalTokens": 0,
                    "cost": { "input": 0, "output": 0, "cacheRead": 0, "cacheWrite": 0, "total": 0 },
                },
                "stopReason": stop_reason,
                "timestamp": SYNTHETIC_TIMESTAMP,
            })
        } else {
            json!({ "role": "user", "content": content, "timestamp": SYNTHETIC_TIMESTAMP })
        }
    };
    let id = msg
        .meta
        .harness_id
        .clone()
        .filter(|id| !msg.meta.synthetic && !id.is_empty())
        .unwrap_or_else(|| {
            let id = format!(
                "{PI_RESERVED_ID_PREFIX}synthetic:{}",
                stable_hash_prefix(&message, 24)
            );
            let occurrence = synthetic_ids.entry(id.clone()).or_default();
            *occurrence += 1;
            match *occurrence {
                1 => id,
                n => format!("{id}:{n}"),
            }
        });
    json!({ "id": id, "message": message })
}

fn render_block_as_content_part(block: &WireBlock) -> Value {
    match block.kind() {
        BlockKind::Text { text } => {
            let mut part = json!({ "type": "text", "text": text });
            if let Some(sig) = block
                .provider_extras
                .get(HARNESS)
                .and_then(|ns| ns.get("textSignature"))
                .and_then(Value::as_str)
            {
                set_string(&mut part, "textSignature", sig);
            }
            part
        }
        BlockKind::Reasoning { text, signature } => {
            let mut part = json!({ "type": "thinking", "thinking": text });
            if let Some(signature) = signature {
                set_string(&mut part, "thinkingSignature", signature);
            }
            part
        }
        BlockKind::RedactedReasoning { data } => {
            json!({ "type": "thinking", "thinking": "", "thinkingSignature": data, "redacted": true })
        }
        BlockKind::ToolCall {
            id, name, input, ..
        } => {
            let mut part = json!({
                "type": "toolCall",
                "id": native_tool_id(id, &block.provider_extras, None),
                "name": name,
                "arguments": input,
            });
            if let Some(sig) = block
                .provider_extras
                .get(HARNESS)
                .and_then(|ns| ns.get("thoughtSignature"))
                .and_then(Value::as_str)
            {
                set_string(&mut part, "thoughtSignature", sig);
            }
            part
        }
        BlockKind::ToolResult { output, .. } => json!({
            "type": "text",
            "text": output_text(output),
        }),
        BlockKind::Media(media) => render_media_part(media),
        BlockKind::Opaque(opaque) => opaque.raw.clone(),
    }
}

fn pi_origin(message: &Value) -> Option<MessageOrigin> {
    Some(MessageOrigin {
        api: string_field(message, "api")?,
        provider: string_field(message, "provider")?,
        model: string_field(message, "model")?,
    })
}

fn canonical_tool_id(native_id: &str) -> (String, Option<String>) {
    if let Some((call_id, item_id)) = native_id.split_once('|') {
        (call_id.to_string(), Some(item_id.to_string()))
    } else {
        (native_id.to_string(), None)
    }
}

fn native_tool_id(id: &str, extras: &ProviderExtras, existing: Option<String>) -> String {
    if let Some(existing) = existing
        && !existing.is_empty()
    {
        return existing;
    }
    if let Some(native) = extras
        .get(HARNESS)
        .and_then(|ns| ns.get("nativeToolCallId"))
        .and_then(Value::as_str)
    {
        return native.to_string();
    }
    if let Some(item_id) = extras
        .get(HARNESS)
        .and_then(|ns| ns.get("itemId"))
        .and_then(Value::as_str)
    {
        return format!("{id}|{item_id}");
    }
    id.to_string()
}

fn pi_extras_for_text(part: &Value) -> ProviderExtras {
    let mut extras = ProviderExtras::new();
    if let Some(signature) = string_field(part, "textSignature") {
        insert_pi_extra(&mut extras, "textSignature", Value::String(signature));
    }
    extras
}

fn pi_extras_for_tool(part: &Value, item_id: Option<&str>, native_id: &str) -> ProviderExtras {
    let mut extras = ProviderExtras::new();
    if let Some(signature) = string_field(part, "thoughtSignature") {
        insert_pi_extra(&mut extras, "thoughtSignature", Value::String(signature));
    }
    if let Some(item_id) = item_id {
        insert_pi_extra(&mut extras, "itemId", Value::String(item_id.to_string()));
    }
    insert_pi_extra(
        &mut extras,
        "nativeToolCallId",
        Value::String(native_id.to_string()),
    );
    extras
}

fn insert_pi_extra(extras: &mut ProviderExtras, key: &str, value: Value) {
    extras
        .entry(HARNESS.to_string())
        .or_default()
        .insert(key.to_string(), value);
}

fn block_with_pi_extras(kind: BlockKind, extras: ProviderExtras) -> WireBlock {
    if extras.is_empty() {
        WireBlock::bare(kind)
    } else {
        WireBlock::with_provider_extras(kind, extras)
    }
}

fn pi_tool_result_output(message: &Value, is_error: bool) -> ToolOutput {
    let Some(parts) = message.get("content").and_then(Value::as_array) else {
        return ToolOutput::bare(if is_error {
            OutputKind::ErrorText {
                text: String::new(),
            }
        } else {
            OutputKind::Text {
                text: String::new(),
            }
        });
    };

    if let [part] = parts.as_slice() {
        let only_plain_fields = part.as_object().is_some_and(|object| {
            object
                .keys()
                .all(|key| matches!(key.as_str(), "type" | "text"))
        });
        if only_plain_fields && part.get("type").and_then(Value::as_str) == Some("text") {
            let text = string_field(part, "text").unwrap_or_default();
            return ToolOutput::bare(if is_error {
                OutputKind::ErrorText { text }
            } else {
                OutputKind::Text { text }
            });
        }
    }

    let blocks = parts
        .iter()
        .map(|part| {
            let mut provider_extras = ProviderExtras::new();
            provider_extras
                .entry(HARNESS.to_string())
                .or_default()
                .insert("rawResultPart".to_string(), part.clone());
            let kind = match part.get("type").and_then(Value::as_str) {
                Some("text") => ResultBlockKind::Text {
                    text: string_field(part, "text").unwrap_or_default(),
                },
                Some("image" | "file") => ResultBlockKind::Media {
                    media: pi_media_from_part(part),
                },
                Some(other) => ResultBlockKind::Opaque {
                    opaque: OpaqueBlock {
                        source: json!({ "type": "harness", "harness": HARNESS }),
                        kind: other.to_string(),
                        raw: part.clone(),
                        arc: None,
                    },
                },
                None => ResultBlockKind::Opaque {
                    opaque: OpaqueBlock {
                        source: json!({ "type": "harness", "harness": HARNESS }),
                        kind: "unknown".to_string(),
                        raw: part.clone(),
                        arc: None,
                    },
                },
            };
            ResultBlock {
                kind,
                provider_extras,
            }
        })
        .collect();
    ToolOutput::bare(if is_error {
        OutputKind::ErrorContent { blocks }
    } else {
        OutputKind::Content { blocks }
    })
}

fn render_tool_result_content(output: &ToolOutput) -> Vec<Value> {
    match &output.kind {
        OutputKind::Text { text } | OutputKind::ErrorText { text } => {
            vec![json!({ "type": "text", "text": text })]
        }
        OutputKind::Json { value } | OutputKind::ErrorJson { value } => {
            vec![json!({ "type": "text", "text": value.to_string() })]
        }
        OutputKind::ExecutionDenied { reason } => vec![json!({
            "type": "text",
            "text": reason.clone().unwrap_or_else(|| "Execution denied".to_string())
        })],
        OutputKind::Content { blocks } | OutputKind::ErrorContent { blocks } => {
            blocks.iter().map(render_tool_result_block).collect()
        }
    }
}

fn render_tool_result_block(block: &ResultBlock) -> Value {
    let retained = block
        .provider_extras
        .get(HARNESS)
        .and_then(|namespace| namespace.get("rawResultPart"))
        .cloned();
    match &block.kind {
        ResultBlockKind::Text { text } => {
            let mut part = retained.unwrap_or_else(|| json!({ "type": "text" }));
            set_string(&mut part, "type", "text");
            set_string(&mut part, "text", text);
            part
        }
        ResultBlockKind::Media { media } => {
            let Some(mut retained) = retained else {
                return render_media_part(media);
            };
            if pi_media_from_part(&retained) == *media {
                return retained;
            }
            let fresh = render_media_part(media);
            let Some(retained_object) = retained.as_object_mut() else {
                return fresh;
            };
            for key in ["type", "mimeType", "mime", "filename", "data", "url"] {
                retained_object.remove(key);
            }
            if let Some(fresh_object) = fresh.as_object() {
                retained_object.extend(fresh_object.clone());
            }
            retained
        }
        ResultBlockKind::Opaque { opaque } => opaque.raw.clone(),
    }
}

fn output_text(output: &ToolOutput) -> String {
    match &output.kind {
        OutputKind::Text { text } | OutputKind::ErrorText { text } => text.clone(),
        OutputKind::Json { value } | OutputKind::ErrorJson { value } => value.to_string(),
        OutputKind::ExecutionDenied { reason } => reason
            .clone()
            .unwrap_or_else(|| "Execution denied".to_string()),
        OutputKind::Content { blocks } | OutputKind::ErrorContent { blocks } => blocks
            .iter()
            .filter_map(|block| match &block.kind {
                ResultBlockKind::Text { text } => Some(text.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

fn pi_media_from_part(part: &Value) -> MediaBlock {
    let media_type = string_field(part, "mimeType")
        .or_else(|| string_field(part, "mime"))
        .unwrap_or_else(|| "application/octet-stream".to_string());
    let source = if let Some(data) = string_field(part, "data") {
        json!({ "type": "data_base64", "data": data })
    } else if let Some(url) = string_field(part, "url") {
        json!({ "type": "url", "url": url })
    } else {
        json!({ "type": "opaque", "raw": part })
    };
    MediaBlock {
        kind: media_kind(&media_type),
        media_type,
        filename: string_field(part, "filename"),
        source,
    }
}

fn render_media_part(media: &MediaBlock) -> Value {
    let mut part = json!({ "type": "image", "mimeType": media.media_type });
    if media.kind != MediaKind::Image {
        set_string(&mut part, "type", "file");
    }
    if let Some(filename) = &media.filename {
        set_string(&mut part, "filename", filename);
    }
    if let Some(obj) = media.source.as_object() {
        match obj.get("type").and_then(Value::as_str) {
            Some("data_base64") => {
                if let Some(data) = obj.get("data").and_then(Value::as_str) {
                    set_string(&mut part, "data", data);
                }
            }
            Some("url") => {
                if let Some(url) = obj.get("url").and_then(Value::as_str) {
                    set_string(&mut part, "url", url);
                }
            }
            _ => {}
        }
    }
    part
}

fn opaque_block(kind: &str, raw: Value, arc: Option<Value>) -> WireBlock {
    super::json::opaque_block(HARNESS, kind, raw, arc)
}

fn tool_name(part: &Value) -> String {
    string_field(part, "name").unwrap_or_else(|| "tool".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Wraps bare messages in rows with host ids.
    fn rows(messages: &[Value]) -> Vec<Arc<Value>> {
        messages
            .iter()
            .enumerate()
            .map(|(index, message)| {
                Arc::new(json!({ "id": format!("{index:08x}"), "message": message }))
            })
            .collect()
    }

    fn decode(messages: &[Value]) -> DecodedHarnessMessages {
        decode_pi_rows(&rows(messages)).expect("closed-role window decodes")
    }

    /// Encodes and unwraps each row's message.
    fn encode(messages: &[WireMessage], decoded: &DecodedHarnessMessages) -> Vec<Value> {
        encode_pi_rows(messages, &retained_rows_of(decoded), &[])
            .into_iter()
            .map(|row| row["message"].clone())
            .collect()
    }

    /// Pi decode and encode take no block digest: a tool-heavy window with nested signed zeros
    /// replays its rows by pointer, an edited text block re-renders, and a 1,100-part message
    /// aligns on the greedy path, with the identity-digest count unchanged throughout.
    #[test]
    fn pi_decode_and_encode_take_no_block_digest_in_either_alignment_regime() {
        let assistant = |index: usize| {
            json!({
                "role": "assistant",
                "content": [
                    { "type": "thinking", "thinking": format!("plan {index}"), "thinkingSignature": format!("sig-{index}") },
                    { "type": "text", "text": format!("answer {index}") },
                    { "type": "toolCall", "id": format!("call-{index}"), "name": "read",
                      "arguments": { "offset": -0.0, "nested": [0.0, 1] } }
                ],
                "api": "anthropic-messages", "provider": "anthropic", "model": "m",
                "usage": {}, "stopReason": "toolUse", "timestamp": index
            })
        };
        let result = |index: usize| {
            json!({
                "role": "toolResult", "toolCallId": format!("call-{index}"), "toolName": "read",
                "content": [{ "type": "text", "text": format!("out {index}") }],
                "isError": false, "timestamp": index
            })
        };
        let window: Vec<Value> = (0..4)
            .flat_map(|index| [assistant(index), result(index)])
            .collect();
        let before = super::super::sidecar::codec_digests();
        let source = rows(&window);
        let decoded = decode_pi_rows(&source).unwrap();
        let encoded = encode_pi_rows(&cks(&decoded), &retained_rows_of(&decoded), &[]);
        assert!(
            encoded
                .iter()
                .zip(&source)
                .all(|(out, row)| Arc::ptr_eq(out, row))
        );

        let mut edited = cks(&decoded);
        let BlockKind::Text { text } = edited[2].content_mut()[1].kind_mut() else {
            panic!("the second assistant's second block is its text");
        };
        *text = "§1§ answer 1".to_string();
        // The third assistant's call flips its zero signs beside an edited text, so its row
        // differs from the native one and the call renders the served numbers.
        let BlockKind::Text { text } = edited[4].content_mut()[1].kind_mut() else {
            panic!("the third assistant's second block is its text");
        };
        *text = "§2§ answer 2".to_string();
        let BlockKind::ToolCall { input, .. } = edited[4].content_mut()[2].kind_mut() else {
            panic!("the third assistant's third block is its call");
        };
        *input = json!({ "offset": 0.0, "nested": [-0.0, 1] });
        let encoded = encode_pi_rows(&edited, &retained_rows_of(&decoded), &[]);
        assert_eq!(
            serde_json::to_string(&encoded[4]["message"]["content"][2]["arguments"]).unwrap(),
            r#"{"nested":[-0.0,1],"offset":0.0}"#
        );
        assert!(!Arc::ptr_eq(&encoded[2], &source[2]));
        assert_eq!(
            serde_json::to_string(&encoded[2]["message"]["content"][2]).unwrap(),
            serde_json::to_string(&window[2]["content"][2]).unwrap(),
            "the call holding signed zeros keeps its native bytes"
        );
        assert_eq!(
            *source[2],
            json!({ "id": "00000002", "message": window[2] })
        );

        let count = 1_100;
        assert!(count * count > super::super::sidecar::MAX_ALIGNMENT_CELLS);
        let parts: Vec<Value> = (0..count)
            .map(|index| json!({ "type": "text", "text": format!("part {index}") }))
            .collect();
        let wide = rows(&[json!({ "role": "user", "content": parts, "timestamp": 1 })]);
        let decoded = decode_pi_rows(&wide).unwrap();
        let mut served = cks(&decoded);
        served[0].content_mut().remove(500);
        let encoded = encode_pi_rows(&served, &retained_rows_of(&decoded), &[]);
        let content = encoded[0]["message"]["content"].as_array().unwrap();
        assert_eq!(content.len(), count - 1);
        assert_eq!(content[499]["text"], "part 499");
        assert_eq!(content[500]["text"], "part 501");
        assert_eq!(
            super::super::sidecar::codec_digests(),
            before,
            "no digest was taken"
        );
    }

    fn cks(decoded: &DecodedHarnessMessages) -> Vec<WireMessage> {
        decoded
            .messages
            .iter()
            .map(|message| message.ck.clone())
            .collect()
    }

    fn text_of(message: &WireMessage) -> Vec<String> {
        message
            .content()
            .iter()
            .map(|block| match block.kind() {
                BlockKind::Text { text } => text.clone(),
                other => panic!("expected text, got {other:?}"),
            })
            .collect()
    }

    /// One row per role of the closed set, with the canonical role and text Pi's `convertToLlm`
    /// gives it.
    fn closed_role_table() -> Vec<(Value, &'static str, Vec<String>)> {
        vec![
            (
                json!({ "id": "1a2b3c4d", "message": { "role": "user", "content": "hi", "timestamp": 1 } }),
                "user",
                vec!["hi".to_string()],
            ),
            (
                json!({ "id": "2b3c4d5e", "message": {
                    "role": "assistant",
                    "content": [{ "type": "text", "text": "hello" }],
                    "api": "anthropic-messages", "provider": "anthropic", "model": "m",
                    "usage": {}, "stopReason": "stop", "timestamp": 2
                } }),
                "assistant",
                vec!["hello".to_string()],
            ),
            (
                json!({ "id": "3c4d5e6f", "message": {
                    "role": "toolResult", "toolCallId": "call-1", "toolName": "read",
                    "content": [{ "type": "text", "text": "out" }], "isError": false, "timestamp": 3
                } }),
                "tool",
                Vec::new(),
            ),
            (
                json!({ "id": "4d5e6f70", "message": {
                    "role": "bashExecution", "command": "ls", "output": "a\nb", "exitCode": 2,
                    "cancelled": false, "truncated": true, "fullOutputPath": "/tmp/out",
                    "timestamp": 4
                } }),
                "user",
                vec!["Ran `ls`\n```\na\nb\n```\n\nCommand exited with code 2\n\n[Output truncated. Full output: /tmp/out]".to_string()],
            ),
            (
                json!({ "id": "eidnara:custom:5e6f7081", "message": {
                    "role": "custom", "customType": "note", "content": "custom text",
                    "display": true, "timestamp": 5
                } }),
                "user",
                vec!["custom text".to_string()],
            ),
            (
                json!({ "id": "eidnara:branchSummary:6f708192", "message": {
                    "role": "branchSummary", "summary": "branch", "fromId": "1a2b3c4d", "timestamp": 6
                } }),
                "user",
                vec![format!("{BRANCH_SUMMARY_PREFIX}branch{BRANCH_SUMMARY_SUFFIX}")],
            ),
            (
                json!({ "id": "eidnara:compactionSummary:708192a3", "message": {
                    "role": "compactionSummary", "summary": "folded", "tokensBefore": 10, "timestamp": 7
                } }),
                "user",
                vec![format!("{COMPACTION_SUMMARY_PREFIX}folded{COMPACTION_SUMMARY_SUFFIX}")],
            ),
        ]
    }

    #[test]
    fn parse_reads_back_every_closed_role_and_nothing_else() {
        for role in PiRole::ALL {
            assert_eq!(PiRole::parse(role.wire_id()), Some(role));
        }
        for other in ["system", "User", "tool", "", "toolresult"] {
            assert_eq!(PiRole::parse(other), None, "{other}");
        }
    }

    #[test]
    fn every_closed_role_decodes_to_its_canonical_role_and_round_trips() {
        let table = closed_role_table();
        assert_eq!(
            table
                .iter()
                .map(|(row, _, _)| row["message"]["role"].as_str().unwrap())
                .collect::<Vec<_>>(),
            PiRole::ALL.map(PiRole::wire_id),
            "the table covers the closed set in order"
        );
        let window: Vec<Arc<Value>> = table
            .iter()
            .map(|(row, _, _)| Arc::new(row.clone()))
            .collect();
        let decoded = decode_pi_rows(&window).unwrap();
        for ((row, wire_role, texts), message) in table.iter().zip(&decoded.messages) {
            assert_eq!(message.mid, row["id"].as_str().unwrap());
            assert_eq!(
                message.ck.meta.harness_id.as_deref(),
                Some(message.mid.as_str())
            );
            assert_eq!(message.ck.role, *wire_role, "{row}");
            if *wire_role != "tool" {
                assert_eq!(&text_of(&message.ck), texts, "{row}");
            }
        }
        let encoded = encode_pi_rows(&cks(&decoded), &retained_rows_of(&decoded), &[]);
        let expected: Vec<Arc<Value>> =
            table.into_iter().map(|(row, _, _)| Arc::new(row)).collect();
        assert_eq!(encoded, expected);
    }

    #[test]
    fn an_unknown_role_or_malformed_row_declines_the_window() {
        let mut window: Vec<Arc<Value>> = closed_role_table()
            .into_iter()
            .map(|(row, _, _)| Arc::new(row))
            .collect();
        window.push(Arc::new(
            json!({ "id": "8192a3b4", "message": { "role": "system", "content": "x" } }),
        ));
        assert_eq!(
            decode_pi_rows(&window),
            Err(PiDecline::UnknownRole {
                index: 7,
                role: "system".to_string()
            })
        );
        assert_eq!(
            derive_pi_window(&window),
            decode_pi_rows(&window).map(|decoded| decoded.messages)
        );
        for malformed in [
            json!({ "message": { "role": "user", "content": "x" } }),
            json!({ "id": "", "message": { "role": "user", "content": "x" } }),
            json!({ "id": "a", "message": "user" }),
            json!({ "id": "a", "message": { "content": "x" } }),
            json!({ "id": "a", "message": { "role": 7, "content": "x" } }),
            json!({ "info": { "id": "a", "role": "user" }, "parts": [] }),
        ] {
            assert_eq!(
                decode_pi_rows(&[Arc::new(malformed.clone())]),
                Err(PiDecline::MalformedRow { index: 0 }),
                "{malformed}"
            );
        }
    }

    #[test]
    fn reserved_ids_and_host_ids_stay_in_disjoint_spaces() {
        let host_with_reserved =
            json!({ "id": "eidnara:user:1", "message": { "role": "user", "content": "x" } });
        let synthetic_with_host = json!({ "id": "1a2b3c4d", "message": {
            "role": "compactionSummary", "summary": "s", "tokensBefore": 1, "timestamp": 1
        } });
        assert_eq!(
            decode_pi_rows(&[Arc::new(host_with_reserved)]),
            Err(PiDecline::IdSpace {
                index: 0,
                role: PiRole::User
            })
        );
        assert_eq!(
            decode_pi_rows(&[Arc::new(synthetic_with_host)]),
            Err(PiDecline::IdSpace {
                index: 0,
                role: PiRole::CompactionSummary
            })
        );

        let decoded = decode(&[json!({ "role": "user", "content": "host", "timestamp": 1 })]);
        let m0 = WireMessage::synthetic_user_text("<session-history>m0</session-history>");
        let m1 = WireMessage::synthetic_user_text("m1");
        let mut output = vec![m0.clone(), m1.clone()];
        output.extend(cks(&decoded));
        let first = encode_pi_rows(&output, &retained_rows_of(&decoded), &[]);
        let again = encode_pi_rows(&output, &retained_rows_of(&decoded), &[]);
        assert_eq!(first, again, "a re-encode yields the same rows and ids");
        let ids: Vec<&str> = first.iter().map(|row| row_id(row).unwrap()).collect();
        assert!(is_reserved_id(ids[0]) && is_reserved_id(ids[1]), "{ids:?}");
        assert_ne!(ids[0], ids[1]);
        assert_eq!(ids[2], "00000000");
        assert!(!is_reserved_id(ids[2]));

        let twice = encode_pi_rows(&[m1.clone(), m1.clone()], &retained_rows_of(&decoded), &[]);
        assert_eq!(row_id(&twice[0]), Some(ids[1]));
        assert_eq!(
            row_id(&twice[1]).map(str::to_owned),
            Some(format!("{}:2", ids[1]))
        );

        // A synthetic message's id follows its content, not a harness id it may carry.
        let mut labelled = m0;
        labelled.meta.harness_id = Some("1a2b3c4d".to_string());
        assert_eq!(
            row_id(&encode_pi_rows(&[labelled], &retained_rows_of(&decoded), &[])[0]),
            Some(ids[0])
        );
    }

    /// SB-E07 retired: a compaction after messages is a `compactionSummary` row whose id lives in
    /// the reserved space, so every message keeps its entry id and the window round-trips.
    #[test]
    fn a_compaction_summary_after_messages_round_trips_with_entry_ids() {
        let window = vec![
            Arc::new(
                json!({ "id": "eidnara:compactionSummary:c0ffee00", "message": {
                "role": "compactionSummary", "summary": "earlier", "tokensBefore": 100, "timestamp": 5
            } }),
            ),
            Arc::new(
                json!({ "id": "a1b2c3d4", "message": { "role": "user", "content": "kept", "timestamp": 6 } }),
            ),
            Arc::new(json!({ "id": "b2c3d4e5", "message": {
                "role": "assistant", "content": [{ "type": "text", "text": "after" }],
                "usage": {}, "stopReason": "stop", "timestamp": 7
            } })),
        ];
        let decoded = decode_pi_rows(&window).unwrap();
        assert!(decoded.boundary.is_none());
        assert_eq!(
            decoded
                .messages
                .iter()
                .map(|m| m.mid.as_str())
                .collect::<Vec<_>>(),
            ["eidnara:compactionSummary:c0ffee00", "a1b2c3d4", "b2c3d4e5"]
        );
        assert_eq!(
            decoded
                .messages
                .iter()
                .map(|m| m.ordinal)
                .collect::<Vec<_>>(),
            [1, 2, 3]
        );
        let encoded = encode_pi_rows(&cks(&decoded), &retained_rows_of(&decoded), &[]);
        assert_eq!(encoded, window);
    }

    #[test]
    fn an_edited_derived_text_role_becomes_the_user_message_pi_would_send() {
        let window = vec![Arc::new(json!({ "id": "a1b2c3d4", "message": {
            "role": "bashExecution", "command": "pwd", "output": "", "exitCode": 0,
            "cancelled": false, "truncated": false, "timestamp": 9
        } }))];
        let decoded = decode_pi_rows(&window).unwrap();
        let mut message = decoded.messages[0].ck.clone();
        assert_eq!(text_of(&message), ["Ran `pwd`\n(no output)"]);
        *message.content_mut()[0].kind_mut() = BlockKind::Text {
            text: "§4§ Ran `pwd`\n(no output)".to_string(),
        };
        assert_eq!(
            encode_pi_rows(&[message], &retained_rows_of(&decoded), &[]),
            [Arc::new(json!({ "id": "a1b2c3d4", "message": {
                "role": "user",
                "content": [{ "type": "text", "text": "§4§ Ran `pwd`\n(no output)" }],
                "timestamp": 9
            } }))]
        );
    }

    /// Where the output of a shell line stands, or what was read of a given file, is read by the daemon alone: no JSON carries
    /// it, no comparison sees it, and an edit takes it away.
    #[test]
    fn the_place_of_a_result_stays_in_the_decoded_block() {
        let decoded = decode(&[
            json!({ "role": "bashExecution", "command": "ls", "output": "ls", "exitCode": 0,
            "cancelled": false, "truncated": false, "timestamp": 1 }),
            json!({ "role": "user", "content": "<file name=\"/a\">\none\n</file>\ncount", "timestamp": 1 }),
        ]);
        for (message, mark, place) in [(0, "shell_output", 13..15), (1, "given_file", 17..20)] {
            let mut block = decoded.messages[message].ck.content()[0].clone();
            assert_eq!(block.result_place(), Some(&place), "{mark}");
            let mut json = serde_json::to_value(&block).unwrap();
            assert_eq!(
                json.as_object().unwrap().keys().collect::<Vec<_>>(),
                ["kind"]
            );
            json[mark] = json!(place);
            let read: WireBlock = serde_json::from_value(json).unwrap();
            assert_eq!((read.result_place(), &read), (None, &block), "{mark}");
            block.kind_mut();
            assert_eq!(block.result_place(), None, "{mark}");
        }
    }

    /// Of each text, as Pi 1.10.0 writes the files ahead of what was typed, what stands in the place is between the brackets
    /// here. The first line that is `</file>` alone ends a text file, and the line that opens a picture's block can end it. A `~`
    /// stands ahead of a text that goes on behind its end.
    #[test]
    fn the_place_of_given_files_ends_ahead_of_what_was_typed() {
        for marked in [
            "<file name=\"/a\">\n[one\ntwo\n]\n</file>\ncount",
            "<file name=\"/a\">\n[one\r\n</file>\r\ntwo\r]\n</file>\ncount",
            "<file name=\"/a\">[]\n</file>\ncount",
            "<file name=\"/a\">\n[one]\n</file>",
            "<file name=\"/a\">\n[one </file>]\n</file>\ncount </file>\n</file>",
            "<file name=\"/a\">\n[one]\n</file>\ntwo\n</file>\ncount",
            "<file name=\"/a\">\n[one\n</file>\n<file name=\"/b\">\ntwo]\n</file>\ncount",
            "<file name=\"/a\">\n[one]\n</file>\ncount\n<file name=\"/b\">\ntwo\n</file>",
            "<file name=\"/a\">\n[one]\n</file>\n<file name=\"/b\"> is\nmine",
            "<file name=\"/p\">[]</file>\ncount\n</file>",
            "<file name=\"/p\">[hint\nhint]</file>\ncount\n</file>",
            "<file name=\"/p\">[</file>\n<file name=\"/a\">\none]\n</file>\ncount",
            "<file name=\"/a\">[\none\n</file>\n<file name=\"/p\">]</file>\ncount",
            "<file name=\"/a\">\none </file> two",
            "<file name=\"/a\">",
            " <file name=\"/a\">\none\n</file>",
            "<file name=\"a\">\none\n</file>",
            "~<file name=\"/a\">\n[one </file> two]",
            "~<file name=\"/a\">\n[one]\n</file>\ncount",
            "~<file name=\"/a\">\n[one\n</file>\n<file name=\"/b\">\ntwo\n]",
            "~count",
            // A path can hold a break, and the end of an opening.
            "<file name=\"/a\nb\">\n[one </file>\ntwo]\n</file>\ncount",
            "<file name=\"/a\">b\">\n[one </file>\ntwo]\n</file>\ncount",
            "~<file name=\"/a\">\n[one\n<a href=\"x\">k</file>\ntwo]",
            "~<file name=\"/a\">[\none\n</file>\n<file name=\"/b]",
            "~<file name=\"/a\">\n[one\n</file>\n<file name=\"/b\nc\">\ntwo]",
            // No path is as long as what stands behind this beginning of an opening.
            &*format!(
                "~<file name=\"/a\">\n[one]\n</file>\n<file name=\"/b is mine{}",
                " and so on".repeat(500)
            ),
        ] {
            let (marked, goes_on) = (marked.trim_start_matches('~'), marked.starts_with('~'));
            let text = marked.replace(['[', ']'], "");
            let ends = marked.find('[').zip(marked.find(']'));
            let place = ends.map(|(from, to)| from..to - 1);
            assert_eq!(given_files_place(&text, goes_on), place, "{marked}");
            if let Some(place) = place.filter(|_| !goes_on) {
                let cut = crate::wire::with_its_size(&text, &place).unwrap();
                let again = given_files_place(&cut, false).map(|place| &cut[place.end..]);
                assert_eq!(again, Some(&text[place.end..]), "{cut}");
            }
        }
    }

    /// A text in the form of a given file is one in a message of the user's alone, and as its first text, which a picture can
    /// stand ahead of. The pictures are given with it, and none is where nothing closes the block. The native row is cut at
    /// the same place.
    #[test]
    fn only_a_users_message_holds_a_given_file() {
        let text = |text: &str| json!({ "type": "text", "text": text });
        let image = json!({ "type": "image", "data": "bWFkZQ==", "mimeType": "image/png" });
        let given = "<file name=\"/a\">\none\n</file>\ncount";
        let cut = "<file name=\"/a\">\n[output withheld; bytes=3]\n</file>\ncount";
        let unclosed = text("<file name=\"/a\">\none");
        for (role, content, kept) in [
            ("user", json!(given), Some(json!(cut))),
            ("user", json!([text(given)]), Some(json!([text(cut)]))),
            (
                "user",
                json!([image, text(given)]),
                Some(json!([image, text(cut)])),
            ),
            ("user", json!([unclosed, image]), None),
            ("user", json!([text("count"), text(given), image]), None),
            ("custom", json!([text(given)]), None),
        ] {
            let id = ["eidnara:custom:1", "1a2b3c4d"][usize::from(role == "user")];
            let row = json!({ "id": id, "message": { "role": role, "content": content } });
            for name in ["read", "rea*"] {
                let list = json!({ "retention": { "transient_tools": [name] } });
                let tools = crate::transient::TransientTools::read(Some(&list)).unwrap();
                let cut = tools.without_results(&row);
                let cut = cut.map(|mut row| row["message"]["content"].take());
                assert_eq!(cut, kept, "{name} {content}");
            }
            let decoded = decode_pi_rows(&[Arc::new(row)]).unwrap();
            let mut blocks = decoded.messages[0].ck.content().iter();
            assert!(
                blocks.all(|block| block.given_file.is_some() == kept.is_some()),
                "{content}"
            );
        }
    }

    /// Where the row names the place of the given files, that counts and not the text. Of a text that the named place does
    /// not fit, as one inside a character, or behind another value, nothing is kept. A message of another role holds no
    /// given file, whatever its row says.
    #[test]
    fn a_row_that_names_the_place_of_its_given_files_is_taken_at_its_word() {
        let text = "é<file name=\"/a\">\none\n</file>\ntwo\n</file>\ncount";
        let named = "é<file name=\"/a\">\n[output withheld; bytes=15]\n</file>\ncount";
        let whole = &*format!("[output withheld; bytes={}]", text.len());
        let list = json!({ "retention": { "transient_tools": ["read"] } });
        let tools = crate::transient::TransientTools::read(Some(&list)).unwrap();
        for (role, text, mark, kept) in [
            ("user", text, json!([19, 34]), Some(named)),
            ("user", text, json!([]), Some(whole)),
            ("user", text, json!([1, 34]), Some(whole)),
            ("user", text, json!([34, 19]), Some(whole)),
            ("user", text, json!([19, 999]), Some(whole)),
            ("user", text, json!([19]), Some(whole)),
            ("user", text, json!([19, 34.5]), Some(whole)),
            ("user", text, json!(null), Some(whole)),
            ("user", text, json!("19-34"), Some(whole)),
            ("custom", text, json!([19, 34]), None),
        ] {
            let id = ["eidnara:custom:1", "1a2b3c4d"][usize::from(role == "user")];
            let message = json!({ "role": role, "content": text });
            let row = json!({ "id": id, "givenFiles": mark, "message": message });
            let cut = tools.without_results(&row);
            let cut = cut.map(|mut row| row["message"]["content"].take());
            assert_eq!(cut, kept.map(|kept| json!(kept)), "{role} {mark}");
            let decoded = decode_pi_rows(&[Arc::new(row)]).unwrap();
            let block = &decoded.messages[0].ck.content()[0];
            let place = block.given_file.as_deref();
            let cut = place.map(|place| crate::wire::with_its_size(text, place).unwrap());
            assert_eq!(cut.as_deref(), kept, "{role} {mark}");
        }
    }

    #[test]
    fn an_excluded_bash_execution_carries_no_content_and_replays_its_row() {
        let window = vec![Arc::new(json!({ "id": "a1b2c3d4", "message": {
            "role": "bashExecution", "command": "secret", "output": "x", "exitCode": 0,
            "cancelled": false, "truncated": false, "excludeFromContext": true, "timestamp": 9
        } }))];
        let decoded = decode_pi_rows(&window).unwrap();
        assert!(decoded.messages[0].ck.content().is_empty());
        assert_eq!(
            encode_pi_rows(&cks(&decoded), &retained_rows_of(&decoded), &[]),
            window
        );
    }

    #[test]
    fn a_mutation_exempt_mid_replays_its_exact_row() {
        let decoded = decode(&[json!({ "role": "user", "content": "original", "timestamp": 1 })]);
        let mut message = decoded.messages[0].ck.clone();
        *message.content_mut()[0].kind_mut() = BlockKind::Text {
            text: "edited".to_string(),
        };
        assert_eq!(
            encode_pi_rows(
                std::slice::from_ref(&message),
                &retained_rows_of(&decoded),
                &["00000000"]
            )[0]["message"]["content"],
            "original"
        );
        assert_eq!(
            encode_pi_rows(&[message], &retained_rows_of(&decoded), &[])[0]["message"]["content"],
            "edited"
        );
    }

    /// The CK `decode_pi_rows` derives, as the Pi plugin sends it: ordinals removed.
    fn plugin_ck(decoded: &DecodedHarnessMessages) -> Vec<Value> {
        decoded
            .messages
            .iter()
            .map(|message| {
                let mut value = serde_json::to_value(message).unwrap();
                value.as_object_mut().unwrap().remove("ordinal");
                value["ck"]["meta"]
                    .as_object_mut()
                    .unwrap()
                    .remove("ordinal");
                value
            })
            .collect()
    }

    /// The Pi plugin's CK encoder reads the same fixture and must produce `expected`.
    #[test]
    fn the_pi_codec_parity_fixture_is_the_canonical_form_the_daemon_decodes() {
        let fixture: Value = serde_json::from_str(include_str!(
            "../../../../packages/pi-plugin/src/transform/__fixtures__/pi-codec-parity.json"
        ))
        .unwrap();
        let rows: Vec<Arc<Value>> = fixture["rows"]
            .as_array()
            .unwrap()
            .iter()
            .cloned()
            .map(Arc::new)
            .collect();
        let decoded = decode_pi_rows(&rows).unwrap();
        let derived = plugin_ck(&decoded);
        if std::env::var_os("EIDNARA_WRITE_PI_CODEC_PARITY").is_some() {
            let mut fixture = fixture.clone();
            fixture["expected"] = Value::Array(derived.clone());
            std::fs::write(
                concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/../../packages/pi-plugin/src/transform/__fixtures__/pi-codec-parity.json"
                ),
                format!("{}\n", serde_json::to_string_pretty(&fixture).unwrap()),
            )
            .unwrap();
            return;
        }
        assert_eq!(Value::Array(derived), fixture["expected"]);
        // The production derivation gives the same CK, its ordinal the only daemon field.
        let window: Vec<Value> = derive_pi_window(&rows)
            .unwrap()
            .into_iter()
            .map(|message| {
                assert_eq!((message.ordinal, message.ck.meta.ordinal), (0, None));
                let mut value = serde_json::to_value(message).unwrap();
                value.as_object_mut().unwrap().remove("ordinal");
                value
            })
            .collect();
        assert_eq!(Value::Array(window), fixture["expected"]);
    }

    /// Expected statuses follow JavaScript's `Number.isInteger(exitCode) && exitCode !== 0`
    /// predicate and `${exitCode}` formatting.
    #[test]
    fn a_bash_exit_code_reads_as_the_javascript_number_it_is() {
        for (literal, expected) in [
            ("255", Some("255")),
            ("-1", Some("-1")),
            ("9007199254740993", Some("9007199254740992")),
            ("10000000000000000000", Some("10000000000000000000")),
            ("18446744073709552000", Some("18446744073709552000")),
            ("1e21", Some("1e+21")),
            ("-1e21", Some("-1e+21")),
            ("1.5e22", Some("1.5e+22")),
            ("2.0", Some("2")),
            ("0", None),
            ("-0.0", None),
            ("2.5", None),
            ("null", None),
            ("\"2\"", None),
        ] {
            let message: Value =
                serde_json::from_str(&format!(r#"{{"command":"c","exitCode":{literal}}}"#))
                    .unwrap();
            let text = bash_execution_text(&message);
            let status = expected.map(|code| format!("\n\nCommand exited with code {code}"));
            assert_eq!(
                text,
                format!("Ran `c`\n(no output){}", status.unwrap_or_default()),
                "{literal}"
            );
        }
    }

    #[test]
    fn untouched_row_replays_the_exact_retained_value() {
        let window = vec![Arc::new(json!({
            "id": "a1b2c3d4",
            "vendorEnvelope": { "unknown": [1, 2, 3] },
            "message": {
                "role": "assistant",
                "content": [{
                    "type": "text",
                    "text": "unchanged",
                    "textSignature": "sig",
                    "vendorPart": { "keep": true }
                }],
                "timestamp": 12,
                "vendorMessage": "keep"
            }
        }))];
        let decoded = decode_pi_rows(&window).unwrap();
        let encoded = encode_pi_rows(&cks(&decoded), &retained_rows_of(&decoded), &[]);
        assert_eq!(encoded, window);
        assert!(Arc::ptr_eq(&encoded[0], &window[0]));
    }

    #[test]
    fn untouched_golden_rows_replay_by_pointer_and_edits_re_encode() {
        let golden: Value =
            serde_json::from_str(include_str!("../../testdata/codec/pi-golden.json")).unwrap();
        let rows: Vec<Arc<Value>> = golden["cases"][0]["rows"]
            .as_array()
            .unwrap()
            .iter()
            .cloned()
            .map(Arc::new)
            .collect();
        let decoded = decode_pi_rows(&rows).unwrap();
        let messages = cks(&decoded);

        let encoded = encode_pi_rows(&messages, &retained_rows_of(&decoded), &[]);
        assert_eq!(encoded, rows);
        assert!(
            encoded
                .iter()
                .zip(&rows)
                .all(|(encoded, row)| Arc::ptr_eq(encoded, row))
        );

        let mut edited = messages;
        let multi_block = edited
            .iter()
            .position(|message| message.content().len() > 1)
            .unwrap();
        let BlockKind::Text { text } = edited[multi_block]
            .content_mut()
            .iter_mut()
            .map(WireBlock::kind_mut)
            .find(|kind| matches!(kind, BlockKind::Text { .. }))
            .unwrap()
        else {
            unreachable!()
        };
        text.push_str(" (edited)");
        let tool_result = edited
            .iter()
            .position(|message| message.role == "tool")
            .unwrap();
        let BlockKind::ToolResult { output, .. } = edited[tool_result].content_mut()[0].kind_mut()
        else {
            unreachable!()
        };
        *output = ToolOutput::bare(OutputKind::Text {
            text: "reduced".to_string(),
        });
        let last_multi_block = edited
            .iter()
            .rposition(|message| message.content().len() > 1)
            .unwrap();
        edited[last_multi_block].content_mut().remove(0);

        let encoded = encode_pi_rows(&edited, &retained_rows_of(&decoded), &[]);
        assert_ne!(encoded[multi_block], rows[multi_block]);
        assert!(
            encoded[multi_block]["message"]["content"]
                .as_array()
                .unwrap()
                .iter()
                .any(|part| part["text"]
                    .as_str()
                    .is_some_and(|text| text.ends_with(" (edited)")))
        );
        assert_eq!(
            encoded[tool_result]["message"]["content"],
            json!([{ "type": "text", "text": "reduced" }])
        );
    }

    /// The typed line is read on the row's first text block, behind an image or in a bare string,
    /// and its length counts bytes. It is of the text the codec decoded, so a block whose text is
    /// replaced names no line and keeps the mark.
    #[test]
    fn the_typed_line_is_read_on_the_rows_first_text_block() {
        let decoded = |content: Value| {
            let row = json!({
                "id": "a1b2c3d4", "userTyped": false, "typedLine": "h\u{e4}lt",
                "message": { "role": "user", "content": content, "timestamp": 1 }
            });
            decode_pi_rows(&[Arc::new(row)]).unwrap().messages.remove(0)
        };
        let typed_line_bytes = |content: Value| -> Vec<usize> {
            let message = decoded(content);
            let content = message.ck.content();
            content.iter().map(|block| block.typed_line_bytes).collect()
        };
        let text = json!({ "type": "text", "text": "h\u{e4}lt\n\nset" });
        let image = json!({ "type": "image", "mimeType": "image/png", "data": "aW1n" });
        assert_eq!(typed_line_bytes(text["text"].clone()), [5]);
        assert_eq!(typed_line_bytes(json!([image, text, text])), [0, 5, 0]);
        let mut message = decoded(text["text"].clone()).ck;
        let block = &mut message.content_mut()[0];
        *block.kind_mut() = BlockKind::Text {
            text: "halte".into(),
        };
        assert_eq!((block.not_typed, block.typed_line_bytes), (true, 0));
    }

    /// A row the daemon re-renders carries its id and message alone, so a request whose rows carry their entry's `type` and `parentId`, and a user row the adapter's `userTyped` and `typedLine`, encodes the same rows as one whose rows do not; a row the daemon keeps is the row as submitted.
    #[test]
    fn re_rendered_rows_carry_no_entry_identity() {
        let golden: Value =
            serde_json::from_str(include_str!("../../testdata/codec/pi-golden.json")).unwrap();
        let bare: Vec<Arc<Value>> = golden["cases"][0]["rows"]
            .as_array()
            .unwrap()
            .iter()
            .cloned()
            .map(Arc::new)
            .collect();
        let typed: Vec<Arc<Value>> = bare
            .iter()
            .map(|row| {
                let mut row = (**row).clone();
                row["type"] = json!("message");
                row["parentId"] = json!("parent");
                if row["message"]["role"] == "user" {
                    row["userTyped"] = json!(false);
                    row["typedLine"] = json!("[redacted");
                }
                Arc::new(row)
            })
            .collect();
        let user = typed
            .iter()
            .position(|row| row.get("userTyped").is_some())
            .unwrap();
        let decoded = decode_pi_rows(&typed).unwrap();
        let mut user_blocks = decoded.messages[user].ck.content().iter();
        assert!(
            user_blocks.any(|block| block.typed_line_bytes == "[redacted".len()),
            "the user row's text begins with its typed line"
        );
        let edit = |rows: &[Arc<Value>], edit_user: bool| {
            let decoded = decode_pi_rows(rows).unwrap();
            let mut edited = cks(&decoded);
            let tool_result = edited
                .iter()
                .position(|message| message.role == "tool")
                .unwrap();
            let BlockKind::ToolResult { output, .. } =
                edited[tool_result].content_mut()[0].kind_mut()
            else {
                unreachable!()
            };
            *output = ToolOutput::bare(OutputKind::Text {
                text: "reduced".to_string(),
            });
            if edit_user {
                let BlockKind::Text { text } = edited[user]
                    .content_mut()
                    .iter_mut()
                    .map(WireBlock::kind_mut)
                    .find(|kind| matches!(kind, BlockKind::Text { .. }))
                    .unwrap()
                else {
                    unreachable!()
                };
                text.push_str(" (edited)");
            }
            let encoded = encode_pi_rows(&edited, &retained_rows_of(&decoded), &[]);
            (tool_result, encoded)
        };
        let (index, from_typed) = edit(&typed, false);
        let (_, from_bare) = edit(&bare, false);
        let keys: Vec<&String> = from_typed[index].as_object().unwrap().keys().collect();
        assert_eq!(keys, ["id", "message"]);
        assert_eq!(from_typed[index], from_bare[index]);
        assert_eq!(
            from_typed[user], typed[user],
            "a kept row is the submitted row"
        );
        let (_, from_typed) = edit(&typed, true);
        let (_, from_bare) = edit(&bare, true);
        let keys: Vec<&String> = from_typed[user].as_object().unwrap().keys().collect();
        assert_eq!(keys, ["id", "message"], "a re-rendered user row");
        assert_eq!(from_typed[user], from_bare[user]);
    }

    #[test]
    fn in_place_edits_keep_their_native_slot_and_extras() {
        let raw = vec![
            json!({
                "role": "user",
                "content": [
                    { "type": "text", "text": "caption" },
                    { "type": "image", "mimeType": "image/png", "data": "aW1n" }
                ],
                "timestamp": 1
            }),
            json!({
                "role": "assistant",
                "content": [
                    { "type": "thinking", "thinking": "plan", "thinkingSignature": "sig-think" },
                    {
                        "type": "text",
                        "text": "answer",
                        "textSignature": "sig-text",
                        "vendorPart": "keep"
                    },
                    { "type": "toolCall", "id": "call-1", "name": "read", "arguments": {} }
                ],
                "api": "anthropic-messages",
                "provider": "anthropic",
                "model": "m",
                "usage": {},
                "stopReason": "toolUse",
                "timestamp": 2
            }),
        ];
        let tag = |mut messages: Vec<WireMessage>| {
            for (message, block, number) in [(0, 0, 1), (1, 1, 2)] {
                let BlockKind::Text { text } = messages[message].content_mut()[block].kind_mut()
                else {
                    panic!("expected text");
                };
                *text = format!("§{number}§ {text}");
            }
            messages
        };
        let expected = vec![
            json!([
                { "type": "text", "text": "§1§ caption" },
                raw[0]["content"][1].clone()
            ]),
            json!([
                raw[1]["content"][0].clone(),
                {
                    "type": "text",
                    "text": "§2§ answer",
                    "textSignature": "sig-text",
                    "vendorPart": "keep"
                },
                raw[1]["content"][2].clone()
            ]),
        ];
        let content = |encoded: Vec<Value>| {
            encoded
                .into_iter()
                .map(|message| message["content"].clone())
                .collect::<Vec<_>>()
        };

        let decoded = decode(&raw);
        assert_eq!(content(encode(&tag(cks(&decoded)), &decoded)), expected);
    }

    #[test]
    fn split_pipe_tool_ids_decode_to_canonical_id_and_round_trip() {
        let raw = vec![json!({
            "role": "assistant",
            "content": [{
                "type": "toolCall",
                "id": "call-1|item-9",
                "name": "lookup",
                "arguments": { "q": "x" },
                "thoughtSignature": "sig"
            }],
            "api": "responses",
            "provider": "openai",
            "model": "gpt-test",
            "responseId": "resp-1",
            "usage": {},
            "stopReason": "toolUse",
            "timestamp": 7
        })];
        let decoded = decode(&raw);
        let block = &decoded.messages[0].ck.content()[0];
        assert!(matches!(block.kind(), BlockKind::ToolCall { id, .. } if id == "call-1"));
        assert_eq!(
            block.provider_extras[HARNESS]["itemId"],
            Value::String("item-9".to_string())
        );
        assert_eq!(encode(&[decoded.messages[0].ck.clone()], &decoded), raw);
    }

    #[test]
    fn adjacent_tool_deletion_matches_the_surviving_native_id() {
        let raw = vec![json!({
            "role": "assistant",
            "content": [
                { "type": "text", "text": "head" },
                { "type": "toolCall", "id": "call-a|item-a", "name": "first", "arguments": { "a": 1 } },
                { "type": "toolCall", "id": "call-b|item-b", "name": "second", "arguments": { "b": 2 } },
                { "type": "text", "text": "tail" }
            ],
            "api": "responses",
            "provider": "openai",
            "model": "gpt-test",
            "responseId": "resp-tools",
            "usage": {},
            "stopReason": "toolUse",
            "timestamp": 8
        })];
        let decoded = decode(&raw);
        let mut message = decoded.messages[0].ck.clone();
        message.content_mut().remove(1);

        let encoded = encode(&[message], &decoded);
        let content = encoded[0]["content"].as_array().unwrap();
        assert_eq!(content.len(), 3);
        assert_eq!(content[0], raw[0]["content"][0]);
        assert_eq!(content[1], raw[0]["content"][2]);
        assert_eq!(content[2], raw[0]["content"][3]);
    }

    #[test]
    fn leading_deletion_does_not_shift_the_next_block_onto_the_removed_slot() {
        let raw = vec![json!({
            "role": "assistant",
            "content": [
                { "type": "toolCall", "id": "call-a", "name": "first", "arguments": {} },
                { "type": "text", "text": "survivor", "textSignature": "sig-survivor" }
            ],
            "timestamp": 9
        })];
        let decoded = decode(&raw);
        let mut message = decoded.messages[0].ck.clone();
        message.content_mut().remove(0);

        let encoded = encode(&[message], &decoded);
        assert_eq!(encoded[0]["content"], json!([raw[0]["content"][1].clone()]));
    }

    /// The Pi row of `a_text_beside_stripped_thinking_and_a_removed_call_keeps_its_place` in the codec of OpenCode.
    #[test]
    fn a_text_beside_stripped_thinking_and_a_removed_call_keeps_its_place() {
        let call =
            |id: &str| json!({ "type": "toolCall", "id": id, "name": "read", "arguments": {} });
        let raw = vec![json!({ "role": "assistant", "timestamp": 9, "content": [
            { "type": "thinking", "thinking": "an old trace", "thinkingSignature": "signed" }, call("c1"),
            { "type": "text", "text": "I read on.", "thinking": 1, "thinkingSignature": 2, "redacted": false }, call("c2"),
        ] })];
        let decoded = decode(&raw);
        let mut message = decoded.messages[0].ck.clone();
        message.content_mut().remove(1);
        for (index, text) in [(0, ""), (1, "§3§ I read on.")] {
            *message.content_mut()[index].kind_mut() = BlockKind::Text { text: text.into() };
        }
        let texts = [
            json!({ "type": "text", "text": "" }),
            json!({ "type": "text", "text": "§3§ I read on.", "thinking": 1, "thinkingSignature": 2, "redacted": false }),
        ];
        assert_eq!(
            encode(&[message], &decoded)[0]["content"],
            json!([texts[0], texts[1], call("c2")])
        );
    }

    #[test]
    fn duplicate_kind_adjacency_removes_only_the_deleted_text() {
        let raw = vec![json!({
            "role": "assistant",
            "content": [
                { "type": "text", "text": "A", "vendorPart": "A" },
                {
                    "type": "text",
                    "text": "DELETE",
                    "textSignature": "sig-delete",
                    "vendorPart": "delete"
                },
                { "type": "text", "text": "SURVIVE", "vendorPart": "survive" }
            ],
            "timestamp": 10
        })];
        let decoded = decode(&raw);
        let mut message = decoded.messages[0].ck.clone();
        message.content_mut().remove(1);

        let encoded = encode(&[message], &decoded);
        assert_eq!(
            encoded[0]["content"],
            json!([
                { "type": "text", "text": "A", "vendorPart": "A" },
                { "type": "text", "text": "SURVIVE", "vendorPart": "survive" }
            ])
        );
    }

    /// An edited text block beside a deleted sibling has no native part its content or
    /// position names, so it renders as a fresh part carrying its own signature; the unedited
    /// neighbor keeps its native extras.
    #[test]
    fn an_edited_text_survivor_beside_a_deletion_renders_as_a_fresh_part() {
        let raw = vec![json!({
            "role": "assistant",
            "content": [
                { "type": "text", "text": "A", "vendorPart": "A" },
                {
                    "type": "text",
                    "text": "DELETE",
                    "textSignature": "sig-delete",
                    "vendorPart": "delete"
                },
                {
                    "type": "text",
                    "text": "SURVIVE",
                    "textSignature": "sig-survive",
                    "vendorPart": "survive"
                }
            ],
            "timestamp": 10
        })];
        let decoded = decode(&raw);
        let mut message = decoded.messages[0].ck.clone();
        message.content_mut().remove(1);
        let survivor = &mut message.content_mut()[1];
        *survivor.kind_mut() = BlockKind::Text {
            text: "§3§ SURVIVE".to_string(),
        };

        let encoded = encode(&[message], &decoded);
        assert_eq!(
            encoded[0]["content"],
            json!([
                { "type": "text", "text": "A", "vendorPart": "A" },
                {
                    "type": "text",
                    "text": "§3§ SURVIVE",
                    "textSignature": "sig-survive"
                }
            ])
        );
    }

    #[test]
    fn untouched_multi_text_tool_result_replays_raw_part_boundaries_and_extras() {
        let raw = vec![json!({
            "role": "toolResult",
            "toolCallId": "call-1",
            "toolName": "read",
            "isError": false,
            "content": [
                { "type": "text", "text": "a", "vendor": "keep" },
                { "type": "text", "text": "b" }
            ]
        })];
        let decoded = decode(&raw);
        let BlockKind::ToolResult { output, .. } = decoded.messages[0].ck.content()[0].kind()
        else {
            panic!("expected tool result");
        };
        assert!(matches!(output.kind, OutputKind::Content { .. }));
        assert_eq!(encode(&[decoded.messages[0].ck.clone()], &decoded), raw);
    }

    #[test]
    fn mixed_image_error_tool_result_preserves_polarity_and_part_extras_on_mutation() {
        let raw = vec![json!({
            "role": "toolResult",
            "toolCallId": "call-2",
            "toolName": "inspect",
            "isError": true,
            "content": [
                { "type": "text", "text": "failed", "vendor": "text-extra" },
                {
                    "type": "image",
                    "mimeType": "image/png",
                    "data": "aW1hZ2U=",
                    "vendor": "image-extra"
                }
            ]
        })];
        let decoded = decode(&raw);
        let mut message = decoded.messages[0].ck.clone();
        let block = &mut message.content_mut()[0];
        let BlockKind::ToolResult { output, .. } = block.kind_mut() else {
            panic!("expected tool result");
        };
        let OutputKind::ErrorContent { blocks } = &mut output.kind else {
            panic!("mixed native error must decode as ErrorContent");
        };
        let ResultBlockKind::Text { text } = &mut blocks[0].kind else {
            panic!("expected leading text result block");
        };
        *text = "tagged failed".to_string();
        let ResultBlockKind::Media { media } = &mut blocks[1].kind else {
            panic!("expected image result block");
        };
        media.filename = Some("failure.png".to_string());

        let encoded = encode(&[message], &decoded);
        assert_eq!(encoded[0]["isError"], true);
        assert_eq!(
            encoded[0]["content"],
            json!([
                { "type": "text", "text": "tagged failed", "vendor": "text-extra" },
                {
                    "type": "image",
                    "mimeType": "image/png",
                    "filename": "failure.png",
                    "data": "aW1hZ2U=",
                    "vendor": "image-extra"
                }
            ])
        );
    }

    #[test]
    fn mixed_opaque_error_tool_result_retains_opaque_part() {
        let raw = vec![json!({
            "role": "toolResult",
            "toolCallId": "call-opaque",
            "toolName": "inspect",
            "isError": true,
            "content": [
                { "type": "text", "text": "failed" },
                { "type": "vendor-detail", "code": 17, "vendor": { "keep": true } }
            ]
        })];
        let decoded = decode(&raw);
        let BlockKind::ToolResult { output, .. } = decoded.messages[0].ck.content()[0].kind()
        else {
            panic!("expected tool result");
        };
        let OutputKind::ErrorContent { blocks } = &output.kind else {
            panic!("mixed opaque error must decode as ErrorContent");
        };
        assert!(matches!(blocks[1].kind, ResultBlockKind::Opaque { .. }));
        assert_eq!(encode(&[decoded.messages[0].ck.clone()], &decoded), raw);

        let mut message = decoded.messages[0].ck.clone();
        let result = &mut message.content_mut()[0];
        let BlockKind::ToolResult { output, .. } = result.kind_mut() else {
            panic!("expected tool result");
        };
        let OutputKind::ErrorContent { blocks } = &mut output.kind else {
            panic!("expected ErrorContent");
        };
        let ResultBlockKind::Text { text } = &mut blocks[0].kind else {
            panic!("expected leading text block");
        };
        *text = "tagged failed".to_string();
        let encoded = encode(&[message], &decoded);
        assert_eq!(encoded[0]["isError"], true);
        assert_eq!(
            encoded[0]["content"],
            json!([
                { "type": "text", "text": "tagged failed" },
                { "type": "vendor-detail", "code": 17, "vendor": { "keep": true } }
            ])
        );
    }

    #[test]
    fn empty_error_tool_result_retains_empty_content_and_error_polarity() {
        let raw = vec![json!({
            "role": "toolResult",
            "toolCallId": "call-empty",
            "toolName": "inspect",
            "isError": true,
            "content": []
        })];
        let decoded = decode(&raw);
        let BlockKind::ToolResult { output, .. } = decoded.messages[0].ck.content()[0].kind()
        else {
            panic!("expected tool result");
        };
        assert!(matches!(
            output.kind,
            OutputKind::ErrorContent { ref blocks } if blocks.is_empty()
        ));
        assert_eq!(encode(&[decoded.messages[0].ck.clone()], &decoded), raw);
    }

    #[test]
    fn frozen_deletion_replay_is_byte_stable() {
        let raw = vec![json!({
            "role": "assistant",
            "content": [
                { "type": "toolCall", "id": "call-a", "name": "first", "arguments": {} },
                { "type": "toolCall", "id": "call-b", "name": "second", "arguments": {} }
            ],
            "timestamp": 11
        })];
        let decoded = decode(&raw);
        let mut message = decoded.messages[0].ck.clone();
        message.content_mut().remove(0);

        let first = encode(&[message.clone()], &decoded);
        let replay = encode(&[message], &decoded);
        assert_eq!(replay, first);
        assert_eq!(first[0]["content"], json!([raw[0]["content"][1].clone()]));
    }

    #[test]
    fn deleted_tool_result_does_not_replay_the_retained_raw_entry() {
        let raw = vec![json!({
            "role": "toolResult",
            "toolCallId": "call-a",
            "toolName": "first",
            "content": [{ "type": "text", "text": "done" }],
            "isError": false,
            "timestamp": 13
        })];
        let decoded = decode(&raw);
        let mut message = decoded.messages[0].ck.clone();
        message.content_mut().clear();

        assert!(encode(&[message], &decoded).is_empty());
    }

    /// Single edits of a served block: each changes a field the decoder writes or adds extras the
    /// decoder never emits.
    fn block_edits(block: &WireBlock) -> Vec<WireBlock> {
        let mut edits = Vec::new();
        let mut edit = |change: &dyn Fn(&mut WireBlock)| {
            let mut edited = block.clone();
            change(&mut edited);
            edits.push(edited);
        };
        edit(&|block| {
            block.provider_extras.entry("pi".into()).or_default();
        });
        edit(&|block| {
            block
                .provider_extras
                .entry("pi".into())
                .or_default()
                .insert("textSignature".into(), json!("other"));
        });
        edit(&|block| {
            block
                .provider_extras
                .entry("other".into())
                .or_default()
                .insert("k".into(), json!(1));
        });
        edit(&|block| block.provider_extras.clear());
        edit(&|block| match block.kind_mut() {
            BlockKind::Text { text } | BlockKind::Reasoning { text, .. } => text.insert(0, '§'),
            BlockKind::RedactedReasoning { data } => data.push('x'),
            BlockKind::ToolCall { id, .. } | BlockKind::ToolResult { id, .. } => id.push('x'),
            BlockKind::Media(media) => media.filename = Some("other.png".into()),
            BlockKind::Opaque(opaque) => opaque.raw = json!({ "type": "other" }),
        });
        edit(&|block| match block.kind_mut() {
            BlockKind::Reasoning { signature, .. } => *signature = None,
            BlockKind::ToolCall {
                provider_executed, ..
            }
            | BlockKind::ToolResult {
                provider_executed, ..
            } => *provider_executed = true,
            BlockKind::Media(media) => media.media_type = "image/gif".into(),
            other => {
                *other = BlockKind::Text {
                    text: "kind".into(),
                }
            }
        });
        edit(&|block| {
            if let BlockKind::ToolResult { output, .. } = block.kind_mut() {
                match &mut output.kind {
                    OutputKind::Content { blocks } | OutputKind::ErrorContent { blocks } => {
                        for result in blocks.iter_mut() {
                            result.provider_extras.clear();
                        }
                    }
                    other => *other = OutputKind::ErrorText { text: "e".into() },
                }
            }
        });
        edits
    }

    fn golden_rows() -> Vec<Arc<Value>> {
        let golden: Value =
            serde_json::from_str(include_str!("../../testdata/codec/pi-golden.json")).unwrap();
        let mut rows: Vec<Arc<Value>> = golden["cases"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|case| case["rows"].as_array().unwrap().iter().cloned())
            .chain(closed_role_table().into_iter().map(|(row, _, _)| row))
            .map(Arc::new)
            .collect();
        rows.push(Arc::new(json!({ "id": "3d4e5f60", "message": {
            "role": "toolResult", "toolCallId": "call-1|item-1", "toolName": "read",
            "content": [
                { "type": "text", "text": "a" },
                { "type": "image", "mimeType": "image/png", "data": "AAAA" },
                { "type": "resource", "uri": "file:///x" }
            ],
            "isError": true, "timestamp": 1
        } })));
        rows
    }

    #[test]
    fn the_replay_check_answers_as_decoding_and_comparing_would() {
        for (index, row) in golden_rows().iter().enumerate() {
            let classified = classify_row(index, row).unwrap();
            let (decoded, metas) = decode_content(classified.1, classified.2, 1);
            let exact = native_decodes_to(classified.1, classified.2, &decoded);
            // The check compares every role and part kind but these in place.
            let compared = !matches!(
                classified.2,
                PiRole::BashExecution | PiRole::BranchSummary | PiRole::CompactionSummary
            ) && !decoded
                .iter()
                .any(|block| matches!(block.kind(), BlockKind::Opaque(_)));
            if compared {
                assert!(exact, "row {index} replays its own decoded content: {row}");
            }
            for (block_index, block) in decoded.iter().enumerate() {
                for edited in block_edits(block) {
                    let mut blocks = decoded.clone();
                    blocks[block_index] = edited;
                    let message = WireMessage::from_parts(
                        "user",
                        blocks,
                        None,
                        ProviderExtras::new(),
                        HarnessMeta::default(),
                    );
                    let replays = replays_retained_row(&message, &metas, &decoded);
                    let checked = native_decodes_to(classified.1, classified.2, message.content());
                    assert!(
                        !checked || replays,
                        "row {index} block {block_index} replays an edit: {:?}",
                        message.content()[block_index]
                    );
                }
            }
        }
    }

    /// The encoding through the row's decoded blocks and the alignment, which every direct rewrite
    /// must reproduce.
    fn aligned(message: &WireMessage, row: &Arc<Value>) -> Option<Value> {
        let (_, native, role) = classify_row(0, row).unwrap();
        let (decoded, metas) = decode_content(native, role, 1);
        encode_with_meta(message, role, row, &metas, &decoded).map(|row| row.as_ref().clone())
    }

    #[test]
    fn direct_rewrites_match_the_aligned_encoding() {
        let rows = [
            json!({ "id": "00000001", "message": {
                "role": "toolResult", "toolCallId": "call-1|item-1", "toolName": "bash",
                "content": [{ "type": "text", "text": "out" }], "details": { "n": 1 },
                "isError": false, "timestamp": 1
            } }),
            json!({ "id": "00000002", "message": {
                "role": "user", "content": "question", "timestamp": 2
            } }),
            json!({ "id": "00000003", "message": {
                "role": "assistant",
                "content": [{ "type": "text", "text": "answer", "textSignature": "sig" }],
                "stopReason": "stop", "timestamp": 3
            } }),
            json!({ "id": "00000004", "message": {
                "role": "assistant",
                "content": [
                    { "type": "thinking", "thinking": "plan", "thinkingSignature": "ts" },
                    { "type": "text", "text": "doing it" },
                    { "type": "toolCall", "id": "call-2", "name": "read",
                      "arguments": { "path": "a" }, "thoughtSignature": "th" }
                ],
                "stopReason": "toolUse", "timestamp": 4
            } }),
            json!({ "id": "00000005", "message": {
                "role": "user",
                "content": [
                    { "type": "text", "text": "same" },
                    { "type": "text", "text": "same" }
                ],
                "timestamp": 5
            } }),
            json!({ "id": "eidnara:custom:00000006", "message": {
                "role": "custom", "customType": "note",
                "content": [{ "type": "image", "mimeType": "image/png", "data": "AAAA" }],
                "timestamp": 6
            } }),
        ]
        .map(Arc::new);
        let mut checked = 0;
        for row in &rows {
            let (_, native, role) = classify_row(0, row).unwrap();
            let (decoded, _) = decode_content(native, role, 1);
            let mut variants = Vec::new();
            for (index, block) in decoded.iter().enumerate() {
                for edited in block_edits(block) {
                    let mut blocks = decoded.clone();
                    blocks[index] = edited;
                    variants.push(blocks);
                }
                let mut tagged = decoded.clone();
                if let BlockKind::Text { text } = tagged[index].kind_mut() {
                    text.insert_str(0, "§1§ ");
                    variants.push(tagged);
                }
                // A block of another kind than its native part's decoded block.
                let mut reshaped = decoded.clone();
                reshaped[index] = match reshaped[index].kind() {
                    BlockKind::Reasoning { .. } => WireBlock::bare(BlockKind::Text {
                        text: "now text".into(),
                    }),
                    _ => WireBlock::bare(BlockKind::Reasoning {
                        text: "now reasoning".into(),
                        signature: None,
                    }),
                };
                variants.push(reshaped);
                // A call id the served block no longer shares with its native part, with no
                // native id in its extras, so the rewrite takes the served id.
                let mut renamed = decoded.clone();
                if let BlockKind::ToolCall { id, .. } | BlockKind::ToolResult { id, .. } =
                    renamed[index].kind_mut()
                {
                    id.push_str("-renamed");
                    renamed[index].provider_extras.clear();
                    variants.push(renamed);
                }
            }
            if decoded.len() > 1 {
                let mut swapped = decoded.clone();
                swapped.swap(0, 1);
                variants.push(swapped);
                let mut both = decoded.clone();
                for block in &mut both {
                    if let BlockKind::Text { text } = block.kind_mut() {
                        text.push('!');
                    }
                }
                variants.push(both);
            }
            for blocks in variants {
                let message = WireMessage::from_parts(
                    "user",
                    blocks,
                    None,
                    ProviderExtras::new(),
                    HarnessMeta {
                        harness_id: row_id(row).map(str::to_owned),
                        ..HarnessMeta::default()
                    },
                );
                let encoded = encode_pi_rows([&message], std::slice::from_ref(row), &[]);
                assert_eq!(
                    encoded.first().map(|row| row.as_ref().clone()),
                    aligned(&message, row),
                    "{row} with {:?}",
                    message.content()
                );
                checked += 1;
            }
        }
        assert!(checked > 40, "{checked}");
    }

    #[test]
    fn an_empty_pi_extras_namespace_is_an_edit_the_decoder_never_emits() {
        let row = Arc::new(json!({ "id": "00000001", "message": {
            "role": "user", "content": [{ "type": "text", "text": "hi" }], "timestamp": 1
        } }));
        let mut block = WireBlock::bare(BlockKind::Text { text: "hi".into() });
        block.provider_extras.entry("pi".into()).or_default();
        let message = WireMessage::from_parts(
            "user",
            vec![block],
            None,
            ProviderExtras::new(),
            HarnessMeta {
                harness_id: Some("00000001".into()),
                ..HarnessMeta::default()
            },
        );
        let encoded = encode_pi_rows([&message], std::slice::from_ref(&row), &[]);
        assert!(!Arc::ptr_eq(&encoded[0], &row));
        assert_eq!(Some(encoded[0].as_ref().clone()), aligned(&message, &row));
    }

    /// A truncated result names its saved output, or why Pi could not save it, as Pi 1.8.0's
    /// `bashTruncationNote` does; an untruncated result carries no note.
    #[test]
    fn a_truncated_bash_result_carries_the_note_pi_renders() {
        for (fields, note) in [
            (
                r#""truncated":true,"fullOutputPath":"/tmp/out""#,
                "\n\n[Output truncated. Full output: /tmp/out]",
            ),
            (
                r#""truncated":true,"fullOutputPath":"/tmp/out","fullOutputError":"disk full""#,
                "\n\n[Output truncated. Full output: /tmp/out]",
            ),
            (
                r#""truncated":true,"fullOutputError":"disk full""#,
                "\n\n[Output truncated. Could not save the full output: disk full]",
            ),
            (
                r#""truncated":true,"fullOutputPath":"","fullOutputError":"""#,
                "\n\n[Output truncated]",
            ),
            (r#""truncated":true"#, "\n\n[Output truncated]"),
            (r#""truncated":false,"fullOutputPath":"/tmp/out""#, ""),
        ] {
            let message: Value =
                serde_json::from_str(&format!(r#"{{"command":"c",{fields}}}"#)).unwrap();
            assert_eq!(
                bash_execution_text(&message),
                format!("Ran `c`\n(no output){note}"),
                "{fields}"
            );
        }
    }
}
