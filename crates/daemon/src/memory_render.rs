//! This module performs pure rendering for project-memory and session-history prompt surfaces.

use crate::canonical_memory::CanonicalMemory;
use crate::decay_render::{DecayRenderHistorySegment, TokenCount, render_decayed_counted};
use std::cmp::Ordering;

/// `<session-history>` is never omitted so the provider prompt-cache retains a stable breakpoint.
/// Omitting `<session-history>` would shift subsequent prompt bytes and invalidate the cache.
pub const M0_EMPTY_BODY: &str = "<session-history></session-history>";
/// `M1_PLACEHOLDER` keeps the m1 delta block non-empty when it has no new content.
/// The m1 block remains non-empty to preserve the provider prompt-cache breakpoint.
pub const M1_PLACEHOLDER: &str = "(no new content since last materialization)";
/// Default pre-pressure token budget for rendered session history.
pub const DEFAULT_HISTORY_BUDGET_TOKENS: f64 = 60_000.0;

fn escape_xml_content(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    push_escaped_xml_content(&mut out, s);
    out
}

/// Appends `s` with `&`, `<`, and `>` replaced by their XML entities.
fn push_escaped_xml_content(out: &mut String, s: &str) {
    let bytes = s.as_bytes();
    let mut copied = 0;
    for i in memchr::memchr3_iter(b'&', b'<', b'>', bytes) {
        // Every escaped byte is ASCII, so `i` and `i + 1` are char boundaries.
        out.push_str(&s[copied..i]);
        out.push_str(match bytes[i] {
            b'&' => "&amp;",
            b'<' => "&lt;",
            _ => "&gt;",
        });
        copied = i + 1;
    }
    out.push_str(&s[copied..]);
}

/// Appends `s` with `&`, `<`, `>`, and `"` replaced by their XML entities.
fn push_escaped_xml_attr(out: &mut String, s: &str) {
    let mut copied = 0;
    for (i, byte) in s.bytes().enumerate() {
        let entity = match byte {
            b'&' => "&amp;",
            b'<' => "&lt;",
            b'>' => "&gt;",
            b'"' => "&quot;",
            _ => continue,
        };
        // Every escaped byte is ASCII, so `i` and `i + 1` are char boundaries.
        out.push_str(&s[copied..i]);
        out.push_str(entity);
        copied = i + 1;
    }
    out.push_str(&s[copied..]);
}

/// `MEMORY_CATEGORY_ORDER` defines the canonical project-memory categories in render order.
pub(crate) const MEMORY_CATEGORY_ORDER: [&str; 5] = [
    "PROJECT_RULES",
    "ARCHITECTURE",
    "CONSTRAINTS",
    "CONFIG_VALUES",
    "NAMING",
];

pub(crate) const POSITIVE_MEMORY_CATEGORIES: [&str; 12] = [
    "PROJECT_RULES",
    "ARCHITECTURE",
    "CONSTRAINTS",
    "CONFIG_VALUES",
    "NAMING",
    "USER_DIRECTIVES",
    "USER_PREFERENCES",
    "CONFIG_DEFAULTS",
    "ARCHITECTURE_DECISIONS",
    "ENVIRONMENT",
    "WORKFLOW_RULES",
    "KNOWN_ISSUES",
];

pub(crate) fn is_positive_memory_category(category: &str) -> bool {
    POSITIVE_MEMORY_CATEGORIES.contains(&category)
}

pub(crate) const CURRENT_WORK_SECTION: &str = "CURRENT_WORK";

const CURRENT_WORK_NOTE: &str = "Work the user left open in earlier sessions, newest first, which no later statement of the user ended. It sets no standing rule and may be finished already: check the repository before resuming it.";

pub(crate) const UNREAD_DOCS_SECTION: &str = "CHANGED_DOCS";

const UNREAD_DOCS_NOTE: &str = "Documents committed after this project began. This memory holds none of their text. A line stays after the document is read. Open one before writing code it may govern.";

pub(crate) const NAMED_FILES_SECTION: &str = "NAMED_FILES";

const NAMED_FILES_NOTE: &str = "Files of this project that a message of the user named in an earlier session and the agent then read or named in a command it ran, most used first. Paths are relative to the project root, and each file existed when this block was composed. This memory holds none of their content: open a file for what it says. A line here ends with when the file last changed: its last commit's time or, marked on disk, its modification time, which a checkout also sets. A User stated line below that ends with a time in square brackets was recorded then, at or after the user made it. A statement made after a file's last change is newer than that file, and a file committed after a statement was recorded is newer than the statement in the lines changed since then.";

/// The element that says what the block leaves out for room: one line for
/// the user's statements and one for the work the user left open, each
/// present when the selection that made room for the element left out a
/// row of that kind.
pub(crate) const ALSO_IN_MEMORY_SECTION: &str = "ALSO_IN_MEMORY";

const ALSO_IN_MEMORY_NOTE: &str =
    "Entries this memory holds that the block leaves out for room. `eidnara_search` returns them.";

const MORE_STATEMENTS_LINE: &str = "further statements of the user";

const MORE_WORK_LINE: &str = "further work the user left open";

/// The rows of the [`ALSO_IN_MEMORY_SECTION`] element for a block that
/// left out `statements`, lasting rows, or `work`, rows of work in
/// progress. Each row stands for a kind of entry and names no stored
/// object.
pub(crate) fn also_in_memory_rows(statements: bool, work: bool) -> Vec<CanonicalMemory> {
    [
        (statements, "also:statements", MORE_STATEMENTS_LINE),
        (work, "also:work", MORE_WORK_LINE),
    ]
    .into_iter()
    .filter(|(left_out, _, _)| *left_out)
    .map(|(_, id, line)| CanonicalMemory {
        object_id: id.to_owned(),
        category: ALSO_IN_MEMORY_SECTION.to_owned(),
        content: line.to_owned(),
    })
    .collect()
}

pub(crate) fn renders_in_block(category: &str) -> bool {
    memory_category_rank(category).is_some()
}

/// Whether a rendered row of `category` delivers a stored object: every
/// rendered row outside [`ALSO_IN_MEMORY_SECTION`] and [`UNREAD_DOCS_SECTION`].
/// An unread-document line names a path, not a kernel object, so it is not
/// part of the served set a use-outcome record writes.
pub(crate) fn delivers_an_object(category: &str) -> bool {
    renders_in_block(category)
        && category != ALSO_IN_MEMORY_SECTION
        && category != UNREAD_DOCS_SECTION
}

/// Appends the opening tag of `category`. The tags of
/// [`CURRENT_WORK_SECTION`], [`NAMED_FILES_SECTION`], and
/// [`ALSO_IN_MEMORY_SECTION`] carry their notes.
pub(crate) fn push_category_open(out: &mut String, category: &str) {
    out.push('<');
    push_escaped_xml_attr(out, category);
    let note = match category {
        CURRENT_WORK_SECTION => Some(CURRENT_WORK_NOTE),
        NAMED_FILES_SECTION => Some(NAMED_FILES_NOTE),
        UNREAD_DOCS_SECTION => Some(UNREAD_DOCS_NOTE),
        ALSO_IN_MEMORY_SECTION => Some(ALSO_IN_MEMORY_NOTE),
        _ => None,
    };
    if let Some(note) = note {
        out.push_str(" note=\"");
        push_escaped_xml_attr(out, note);
        out.push('"');
    }
    out.push('>');
}

/// The sections that render before the facts, and the ones that render after them. Their rows
/// render, and enter the block's revision, in the order the caller supplies: the caller ranks
/// the files by use and the work by recency, and supplies the `ALSO_IN_MEMORY` lines in the
/// order of [`also_in_memory_rows`].
pub(crate) const SECTIONS_BEFORE_FACTS: &[&str] = &[UNREAD_DOCS_SECTION, NAMED_FILES_SECTION];
pub(crate) const SECTIONS_AFTER_FACTS: &[&str] = &[CURRENT_WORK_SECTION, ALSO_IN_MEMORY_SECTION];

pub(crate) fn keeps_supplied_order(category: &str) -> bool {
    SECTIONS_BEFORE_FACTS.contains(&category) || SECTIONS_AFTER_FACTS.contains(&category)
}

/// The rank the positive categories outside [`MEMORY_CATEGORY_ORDER`] share.
const OTHER_POSITIVE_RANK: usize = SECTIONS_BEFORE_FACTS.len() + MEMORY_CATEGORY_ORDER.len();

/// Sort rank of a category the block renders. The sections of [`SECTIONS_BEFORE_FACTS`] rank
/// first, in the list's order. A positive category ranks after them by its index in
/// [`MEMORY_CATEGORY_ORDER`], and the other positive categories share
/// [`OTHER_POSITIVE_RANK`]. The sections of [`SECTIONS_AFTER_FACTS`] rank last, in the list's
/// order. `None` marks a category the native surfaces drop.
///
/// [`MEMORY_CATEGORY_ORDER`] is a prefix of [`POSITIVE_MEMORY_CATEGORIES`], so one index serves
/// both lists.
fn memory_category_rank(category: &str) -> Option<usize> {
    let position = |list: &[&str]| list.iter().position(|listed| *listed == category);
    if let Some(before) = position(SECTIONS_BEFORE_FACTS) {
        return Some(before);
    }
    if let Some(after) = position(SECTIONS_AFTER_FACTS) {
        return Some(OTHER_POSITIVE_RANK + 1 + after);
    }
    let fact = position(&POSITIVE_MEMORY_CATEGORIES)?;
    Some(SECTIONS_BEFORE_FACTS.len() + fact.min(MEMORY_CATEGORY_ORDER.len()))
}

/// Ranked categories sort by rank, the rest by name after them, and ties by object id.
/// Rows of a section that [`keeps_supplied_order`] compare equal, so a stable sort preserves
/// their input order.
fn memory_render_order(
    (left_rank, left): &(usize, &CanonicalMemory),
    (right_rank, right): &(usize, &CanonicalMemory),
) -> Ordering {
    left_rank
        .cmp(right_rank)
        .then_with(|| {
            if *left_rank == OTHER_POSITIVE_RANK {
                left.category.cmp(&right.category)
            } else {
                Ordering::Equal
            }
        })
        .then_with(|| {
            if keeps_supplied_order(&left.category) {
                Ordering::Equal
            } else {
                left.object_id.cmp(&right.object_id)
            }
        })
}

/// Content cut to at most 64 KiB at a UTF-8 boundary.
fn memory_line_content(memory: &CanonicalMemory) -> &str {
    let mut end = memory.content.len().min(64 * 1024);
    while !memory.content.is_char_boundary(end) {
        end -= 1;
    }
    &memory.content[..end]
}

/// How a delivered line that stands for a stored object opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RowHandle {
    /// The object's id, the handle the memory tools take.
    #[default]
    ObjectId,
    /// The line's number in the block: the lines that stand for a stored
    /// object count from 1 in the order the block renders them. The number
    /// is no handle of the memory tools, and the block's note says how to
    /// reach an entry's id.
    Number,
}

/// Whether a line of `category` opens with a handle. A fact's line and a
/// line of work in progress stand for a stored object. A `NAMED_FILES` line
/// is the path and its use alone: its record is no memory the tools
/// address. An `ALSO_IN_MEMORY` line names a kind of entry.
pub(crate) fn line_carries_handle(category: &str) -> bool {
    category != NAMED_FILES_SECTION
        && category != ALSO_IN_MEMORY_SECTION
        && category != UNREAD_DOCS_SECTION
}

fn push_memory_line(out: &mut String, memory: &CanonicalMemory) {
    push_handled_line(out, memory, LineHandle::ObjectId);
}

/// The handle one rendered line opens with.
#[derive(Clone, Copy)]
enum LineHandle {
    ObjectId,
    Number(usize),
    /// The separator alone, the line a numbered row renders less its number.
    Separator,
}

fn push_handled_line(out: &mut String, memory: &CanonicalMemory, handle: LineHandle) {
    if line_carries_handle(&memory.category) {
        match handle {
            LineHandle::ObjectId => {
                // The object id is caller-supplied text; escaping it and folding line breaks keeps it from closing the block or forging a sibling element.
                for (i, piece) in memory.object_id.split(['\n', '\r']).enumerate() {
                    if i > 0 {
                        out.push(' ');
                    }
                    push_escaped_xml_content(out, piece);
                }
            }
            LineHandle::Number(number) => out.push_str(&number.to_string()),
            LineHandle::Separator => {}
        }
        out.push_str(": ");
    }
    // `<project-memory>` continuation lines must remain indented because m0 byte accounting and the prompt cache depend on its line structure.
    for (i, line) in memory_line_content(memory).split('\n').enumerate() {
        if i > 0 {
            out.push_str("\n  ");
        }
        push_escaped_xml_content(out, line);
    }
}

/// Renders one memory line, escaping XML content and truncating content to at
/// most 64 KiB without splitting a UTF-8 code point.
pub fn render_memory_line(memory: &CanonicalMemory) -> String {
    let mut line =
        String::with_capacity(memory.object_id.len() + memory_line_content(memory).len() + 8);
    push_memory_line(&mut line, memory);
    line
}

/// The line [`RowHandle::Number`] renders for `memory`, less its number: a
/// line that carries a handle opens with the separator alone. A trim charges
/// this text and, apart, the tokens of the number.
pub(crate) fn render_memory_line_without_number(memory: &CanonicalMemory) -> String {
    let mut line = String::with_capacity(memory_line_content(memory).len() + 8);
    push_handled_line(&mut line, memory, LineHandle::Separator);
    line
}

/// Renders the rows of the categories that rank: the `NAMED_FILES` rows first, in the supplied
/// order, the positive memories grouped in deterministic category and object-id order, then the
/// `CURRENT_WORK` rows, and the `ALSO_IN_MEMORY` lines as the last element, each in the supplied
/// order.
///
/// Native surfaces filter non-positive categories because callers can construct
/// [`CanonicalMemory`] directly and native surfaces lack a warning renderer.
/// Category names are escaped for XML attributes, while `wrapper` is interpolated as written, so callers must pass a valid element name.
/// Memory content is escaped by [`render_memory_line`].
#[cfg(test)]
pub fn render_memory_block(memories: &[CanonicalMemory], wrapper: &str) -> String {
    render_block(memories, wrapper, None, RowHandle::ObjectId)
}

/// `render_memory_block` of the rows other than `NAMED_FILES` lines, each
/// line that stands for a stored object opened by `handle`; the rows are read
/// in place.
pub(crate) fn render_memory_block_without_named_files(
    memories: &[CanonicalMemory],
    wrapper: &str,
    handle: RowHandle,
) -> String {
    render_block_of(memories, wrapper, None, handle, |memory| {
        memory.category != NAMED_FILES_SECTION && memory.category != UNREAD_DOCS_SECTION
    })
}

/// `render_block` uses the `render_memory_block` format and places a
/// supplied `note`, as written, on its own line before the closing tag, and
/// opens each line that carries a handle with `handle`.
fn render_block(
    memories: &[CanonicalMemory],
    wrapper: &str,
    note: Option<&str>,
    handle: RowHandle,
) -> String {
    render_block_of(memories, wrapper, note, handle, |_| true)
}

/// `render_block` of the rows `keep` admits, read in place.
fn render_block_of(
    memories: &[CanonicalMemory],
    wrapper: &str,
    note: Option<&str>,
    handle: RowHandle,
    keep: impl Fn(&CanonicalMemory) -> bool,
) -> String {
    let mut ordered = memories
        .iter()
        .filter(|memory| keep(memory))
        .filter_map(|memory| Some((memory_category_rank(&memory.category)?, memory)))
        .collect::<Vec<_>>();
    if ordered.is_empty() {
        return String::new();
    }
    ordered.sort_by(memory_render_order);
    // Unescaped bytes, with every row opening and closing its category; escapes can grow past it.
    // A line counts the handle it writes: its id, at most 20 digits of a number, or none.
    let handle_bytes = |memory: &CanonicalMemory| match handle {
        _ if !line_carries_handle(&memory.category) => 0,
        RowHandle::ObjectId => memory.object_id.len(),
        RowHandle::Number => 20,
    };
    let len_hint = ordered
        .iter()
        .map(|(_, memory)| {
            handle_bytes(memory) + memory_line_content(memory).len() + 2 * memory.category.len() + 9
        })
        .sum::<usize>()
        + 2 * wrapper.len()
        + 5
        + note.map_or(0, |note| note.len() + 1);
    let mut block = String::with_capacity(len_hint);
    block.push('<');
    block.push_str(wrapper);
    block.push('>');
    let mut open_category: Option<&str> = None;
    let mut numbered = 0usize;
    for (_, memory) in ordered {
        if open_category != Some(memory.category.as_str()) {
            if let Some(category) = open_category {
                block.push_str("\n</");
                push_escaped_xml_attr(&mut block, category);
                block.push('>');
            }
            open_category = Some(&memory.category);
            block.push('\n');
            push_category_open(&mut block, &memory.category);
        }
        block.push('\n');
        let line_handle = match handle {
            RowHandle::ObjectId => LineHandle::ObjectId,
            RowHandle::Number if line_carries_handle(&memory.category) => {
                numbered += 1;
                LineHandle::Number(numbered)
            }
            RowHandle::Number => LineHandle::Separator,
        };
        push_handled_line(&mut block, memory, line_handle);
    }
    if let Some(category) = open_category {
        block.push_str("\n</");
        push_escaped_xml_attr(&mut block, category);
        block.push('>');
    }
    if let Some(note) = note {
        block.push('\n');
        block.push_str(note);
    }
    block.push_str("\n</");
    block.push_str(wrapper);
    block.push('>');
    block
}

/// The sentence a delivered `<project-memory>` block ends with, on the line
/// before its closing tag.
pub(crate) const PROJECT_MEMORY_NOTE: &str = "The lines above are a partial record of this project's sessions: they hold what was said or recorded there, and conventions kept in the repository's files stay in those files.";

/// The note of a delivered block whose lines open with their numbers
/// ([`RowHandle::Number`]): [`PROJECT_MEMORY_NOTE`] and a sentence that says
/// a number is no memory id and where an entry's id is.
pub(crate) const NUMBERED_PROJECT_MEMORY_NOTE: &str = "The lines above are a partial record of this project's sessions: they hold what was said or recorded there, and conventions kept in the repository's files stay in those files. The number that opens a line counts the entries of this block and is no memory id: `eidnara_search` on an entry's words returns the entries that match with their ids, and an id written inside a line names another memory, such as one that contests it.";

/// The note a delivered block ends with under `handle`.
pub(crate) fn project_memory_note(handle: RowHandle) -> &'static str {
    match handle {
        RowHandle::ObjectId => PROJECT_MEMORY_NOTE,
        RowHandle::Number => NUMBERED_PROJECT_MEMORY_NOTE,
    }
}

/// The first line of a delivered block.
const DELIVERED_OPEN: &str = "<project-memory>\n";
const DELIVERED_CLOSE: &str = "</project-memory>";

/// The frame of a delivered block: its opening line, [`PROJECT_MEMORY_NOTE`],
/// and its closing tag. The budget charges these bytes for a block that
/// holds a row, and `render_delivered_memory_block` writes the rows'
/// elements after the opening line.
#[cfg(test)]
pub(crate) fn delivered_memory_frame() -> &'static str {
    delivered_memory_frame_for(RowHandle::ObjectId)
}

/// The frame of a delivered block under `handle`, with the note of
/// [`project_memory_note`].
pub(crate) fn delivered_memory_frame_for(handle: RowHandle) -> &'static str {
    static FRAMES: std::sync::LazyLock<[String; 2]> = std::sync::LazyLock::new(|| {
        [RowHandle::ObjectId, RowHandle::Number].map(|handle| {
            format!(
                "{DELIVERED_OPEN}{}\n{DELIVERED_CLOSE}",
                project_memory_note(handle)
            )
        })
    });
    match handle {
        RowHandle::ObjectId => &FRAMES[0],
        RowHandle::Number => &FRAMES[1],
    }
}

/// The `<project-memory>` block of a session's m0: the rows' elements as
/// `render_memory_block` writes them, then [`PROJECT_MEMORY_NOTE`] on the
/// line before the closing tag. The block is an empty string when it renders
/// no row.
#[cfg(test)]
pub fn render_delivered_memory_block(memories: &[CanonicalMemory]) -> String {
    render_delivered_memory_block_with(memories, RowHandle::ObjectId)
}

/// `render_delivered_memory_block` with each line that stands for a stored
/// object opened by `handle`, and the note of [`project_memory_note`].
pub fn render_delivered_memory_block_with(
    memories: &[CanonicalMemory],
    handle: RowHandle,
) -> String {
    render_block(
        memories,
        "project-memory",
        Some(project_memory_note(handle)),
        handle,
    )
}

/// The caller token-trims user memories; an empty set renders as an empty string.
pub fn render_user_profile_block(profile_lines: &[String], wrapper: &str) -> String {
    if profile_lines.is_empty() {
        return String::new();
    }
    let mut lines = Vec::with_capacity(profile_lines.len() + 2);
    lines.push(format!("<{wrapper}>"));
    for content in profile_lines {
        lines.push(format!("- {}", escape_xml_content(content)));
    }
    lines.push(format!("</{wrapper}>"));
    lines.join("\n")
}

/// The caller supplies system-role content deduplicated in first-ordinal order.
/// The renderer preserves system-role content byte-for-byte.
/// The renderer does not escape system-role content, preserving original prompt bytes in each entry.
pub fn render_covered_system_messages_block(messages: &[String]) -> String {
    if messages.is_empty() {
        return String::new();
    }
    let mut block = String::from("<covered-system-messages>");
    for content in messages {
        block.push_str("\n<covered-system-message>");
        block.push_str(content);
        block.push_str("</covered-system-message>");
    }
    block.push_str("\n</covered-system-messages>");
    block
}

/// `render_m0` receives blocks the caller has already chosen and token-budget-trimmed.
/// `render_m0` does not choose which rows or history history_segments fit the budget.
pub struct M0Inputs<'a> {
    /// Callers pass an empty string when no `<project-docs>` block exists.
    pub project_docs: &'a str,
    /// The caller token-trims user-profile memory.
    pub user_profile: &'a [String],
    /// The caller deduplicates system-role fragments by ordinal before passing them to `render_m0`.
    /// The caller orders system-role fragments by first appearance before passing them to `render_m0`.
    pub covered_system_messages: &'a [String],
    /// The caller supplies chronologically ordered, token-trimmed history; the renderer applies decay.
    pub history_segments: &'a [DecayRenderHistorySegment],
    /// `history_budget_tokens` is measured before applying the pressure multiplier.
    pub history_budget_tokens: f64,
    /// Values below 1 use an effective multiplier of 1; larger values tighten the effective budget and increase decay.
    /// `decay_pressure_multiplier` produces `effective_budget = history_budget_tokens / max(1, decay_pressure_multiplier)`.
    pub decay_pressure_multiplier: f64,
}

/// `render_m0` expects the caller to pre-trim each sub-block.
pub fn render_m0(inputs: &M0Inputs, estimate_tokens: impl Fn(&str) -> usize) -> String {
    render_m0_counted(inputs, &estimate_tokens).0
}

const SESSION_HISTORY_OPEN: &str = "<session-history>\n";
const SESSION_HISTORY_CLOSE: &str = "\n</session-history>";

/// [`render_m0`] with the count of its first `<session-history>` block under a counter that
/// [counts joins exactly](TokenCount::counts_joins_exactly), when that block is the rendered
/// history: no earlier section opens the tag and the body never closes it. The history body
/// opens with a `## ` heading, so the block counts as its opening line, the body, and its
/// closing line apart.
pub(crate) fn render_m0_counted(
    inputs: &M0Inputs,
    tokens: &impl TokenCount,
) -> (String, Option<usize>) {
    let mut sections: Vec<String> = Vec::new();
    if !inputs.project_docs.is_empty() {
        sections.push(inputs.project_docs.to_string());
    }
    let user_profile = render_user_profile_block(inputs.user_profile, "user-profile");
    if !user_profile.is_empty() {
        sections.push(user_profile);
    }
    let covered_systems = render_covered_system_messages_block(inputs.covered_system_messages);
    if !covered_systems.is_empty() {
        sections.push(covered_systems);
    }

    let effective_budget = inputs.history_budget_tokens / inputs.decay_pressure_multiplier.max(1.0);
    let (session_history, body_tokens) =
        render_decayed_counted(inputs.history_segments, effective_budget, tokens);
    let history = if session_history.is_empty() {
        M0_EMPTY_BODY.to_string()
    } else {
        format!("{SESSION_HISTORY_OPEN}{session_history}{SESSION_HISTORY_CLOSE}")
    };
    let history_len = history.len();
    sections.push(history);

    let m0 = sections.join("\n\n").trim().to_string();
    let first_block = memchr::memmem::find(m0.as_bytes(), b"<session-history>");
    let block_tokens = body_tokens
        .filter(|_| tokens.counts_joins_exactly() && !session_history.is_empty())
        .filter(|_| first_block == Some(m0.len() - history_len))
        .filter(|_| {
            memchr::memmem::find(session_history.as_bytes(), b"</session-history>").is_none()
        })
        .map(|body| {
            tokens.count(SESSION_HISTORY_OPEN) + body + tokens.count(SESSION_HISTORY_CLOSE)
        });
    (m0, block_tokens)
}

/// Wraps non-empty delta blocks in `<session-history-since>` in argument order.
///
/// Returns `placeholder` unchanged when every delta block is empty.
pub fn assemble_m1(
    memory_updates: &str,
    new_history_segments: &str,
    new_memories: &str,
    new_user_profile: &str,
    placeholder: &str,
) -> String {
    let mut blocks: Vec<&str> = Vec::with_capacity(4);
    for piece in [
        memory_updates,
        new_history_segments,
        new_memories,
        new_user_profile,
    ] {
        if !piece.is_empty() {
            blocks.push(piece);
        }
    }
    if blocks.is_empty() {
        return placeholder.to_string();
    }
    format!(
        "<session-history-since>\n{}\n</session-history-since>",
        blocks.join("\n")
    )
}

/// Renders non-empty history_segment input at tier 1 inside `<new-history_segments>`.
pub fn render_new_history_segments(
    history_segments: &[&crate::decay_render::DecayRenderHistorySegment],
) -> String {
    let bodies: Vec<String> = history_segments
        .iter()
        .map(|c| crate::decay_render::render_history_segment_at_tier(c, 1))
        .filter(|body| !body.is_empty())
        .collect();
    if bodies.is_empty() {
        return String::new();
    }
    format!(
        "<new-history_segments>\n{}\n</new-history_segments>",
        bodies.join("\n\n")
    )
}

/// The attribution that opens the content of a row holding the user's own
/// statement, as capture stores it.
const USER_STATED_PREFIX: &str = "User stated: ";

/// The token cap of the standing-rules slice, its framing included: one
/// eighth of the default 4,000-token block budget, the share the block gives
/// one listed file. A slice that would pass it drops whole rows from its end.
pub(crate) const STANDING_RULES_SLICE_CAP_TOKENS: usize = 500;

const STANDING_RULES_OPEN: &str = "<standing-rules note=\"The user's standing statements from the project memory above, repeated for this request.\">";
const STANDING_RULES_CLOSE: &str = "</standing-rules>";

/// The standing-rules slice of a block of `memories` (B20 experiment): the
/// rows that hold the user's own statement in a positive category, in the
/// block's render order, each rendered as its block line with no handle, so
/// contest and date text and indented continuation lines are kept as the
/// block writes them. Rows are taken whole while the slice, its framing
/// included, stays within [`STANDING_RULES_SLICE_CAP_TOKENS`] under
/// `estimate_tokens`; the first row that does not fit ends the slice. The
/// slice is an empty string when no row qualifies.
pub(crate) fn render_standing_rules_slice(
    memories: &[CanonicalMemory],
    estimate_tokens: impl Fn(&str) -> usize,
) -> String {
    let mut ordered = memories
        .iter()
        .filter(|memory| {
            is_positive_memory_category(&memory.category)
                && memory.content.starts_with(USER_STATED_PREFIX)
        })
        .filter_map(|memory| Some((memory_category_rank(&memory.category)?, memory)))
        .collect::<Vec<_>>();
    ordered.sort_by(memory_render_order);
    let frame = |lines: &[String]| {
        format!(
            "{STANDING_RULES_OPEN}\n{}\n{STANDING_RULES_CLOSE}",
            lines.join("\n")
        )
    };
    let mut lines: Vec<String> = Vec::new();
    for (_, memory) in ordered {
        let mut line = String::from("- ");
        for (i, piece) in memory_line_content(memory).split('\n').enumerate() {
            if i > 0 {
                line.push_str("\n  ");
            }
            push_escaped_xml_content(&mut line, piece);
        }
        lines.push(line);
        // The whole framed slice is charged, since an estimate of the
        // parts need not add up to the estimate of the text.
        if estimate_tokens(&frame(&lines[..])) > STANDING_RULES_SLICE_CAP_TOKENS {
            lines.pop();
            break;
        }
    }
    if lines.is_empty() {
        return String::new();
    }
    frame(&lines[..])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slice_row(id: &str, category: &str, content: &str) -> CanonicalMemory {
        CanonicalMemory {
            object_id: id.to_string(),
            category: category.to_string(),
            content: content.to_string(),
        }
    }

    #[test]
    fn the_standing_rules_slice_holds_the_users_statements_in_block_order() {
        let rows = [
            slice_row(
                "mem_b",
                "PROJECT_RULES",
                "User stated: Use pnpm for installs.",
            ),
            slice_row(
                "mem_w",
                CURRENT_WORK_SECTION,
                "User stated: Finish the upload retry.",
            ),
            slice_row(
                "mem_r",
                "PROJECT_RULES",
                "Assistant reported: The suite takes four minutes.",
            ),
            slice_row(
                "mem_a",
                "NAMING",
                "User stated: Name tests <unit>_test.\nContests mem_old (2026-03-01).",
            ),
            slice_row("mem_c", "CONSTRAINTS", "User stated: Never push to main."),
            slice_row("nfu_x", NAMED_FILES_SECTION, "docs/guide.md (used once)"),
        ];
        let slice = render_standing_rules_slice(&rows, |text| text.len() / 4);
        assert_eq!(
            slice,
            format!(
                "{STANDING_RULES_OPEN}\n- User stated: Use pnpm for installs.\n- User stated: Never push to main.\n- User stated: Name tests &lt;unit&gt;_test.\n  Contests mem_old (2026-03-01).\n{STANDING_RULES_CLOSE}"
            ),
            "block order (PROJECT_RULES, CONSTRAINTS, NAMING), the block's escaping and continuation indent, no handle"
        );
        for handle in ["mem_a:", "mem_b:", "mem_c:"] {
            assert!(
                !slice.contains(handle),
                "no row handle is repeated: {slice}"
            );
        }
    }

    #[test]
    fn the_standing_rules_slice_is_empty_without_a_user_statement() {
        let rows = [
            slice_row(
                "mem_w",
                CURRENT_WORK_SECTION,
                "User stated: Finish the upload retry.",
            ),
            slice_row(
                "mem_r",
                "PROJECT_RULES",
                "Assistant reported: The suite takes four minutes.",
            ),
        ];
        assert_eq!(
            render_standing_rules_slice(&rows, |text| text.len() / 4),
            ""
        );
        assert_eq!(render_standing_rules_slice(&[], |text| text.len() / 4), "");
    }

    /// Rows of equal length across the range of line sizes: the framed
    /// slice is within the cap under an estimator that charges the text as a
    /// whole, and the next row would have taken it past the cap.
    #[test]
    fn the_standing_rules_slice_stays_within_its_cap_near_the_boundary() {
        let tokens = |text: &str| text.len().div_ceil(4);
        for width in 1..60 {
            let rows: Vec<_> = (0..400)
                .map(|n| {
                    slice_row(
                        &format!("mem_{n:03}"),
                        "PROJECT_RULES",
                        &format!("User stated: {}.", "w".repeat(width)),
                    )
                })
                .collect();
            let slice = render_standing_rules_slice(&rows, tokens);
            assert!(
                tokens(&slice) <= STANDING_RULES_SLICE_CAP_TOKENS,
                "width {width}: {}",
                tokens(&slice)
            );
            let kept = slice.lines().filter(|line| line.starts_with("- ")).count();
            let one_more = format!(
                "{}\n- User stated: {}.\n{STANDING_RULES_CLOSE}",
                slice
                    .strip_suffix(&format!("\n{STANDING_RULES_CLOSE}"))
                    .unwrap(),
                "w".repeat(width)
            );
            assert!(
                kept == rows.len() || tokens(&one_more) > STANDING_RULES_SLICE_CAP_TOKENS,
                "width {width}: the slice stopped early at {kept} rows"
            );
        }
    }

    #[test]
    fn the_standing_rules_slice_drops_whole_rows_past_its_cap() {
        let rule = |n: usize| {
            slice_row(
                &format!("mem_{n:03}"),
                "PROJECT_RULES",
                &format!("User stated: Rule {n} {}.", "word ".repeat(20)),
            )
        };
        let rows: Vec<_> = (0..200).map(rule).collect();
        let tokens = |text: &str| text.len() / 4;
        let slice = render_standing_rules_slice(&rows, tokens);
        assert!(
            tokens(&slice) <= STANDING_RULES_SLICE_CAP_TOKENS,
            "{}",
            tokens(&slice)
        );
        let kept = slice.lines().filter(|line| line.starts_with("- ")).count();
        assert!(kept > 0 && kept < rows.len(), "{kept}");
        for line in slice.lines().filter(|line| line.starts_with("- ")) {
            assert!(line.ends_with('.'), "a row is never cut: {line}");
        }
        assert!(
            slice.contains("Rule 0 "),
            "the slice keeps the block's first rows"
        );
    }

    /// `render_memory_block` and `render_memory_line` as they read before the single-buffer
    /// rewrite: replace chains, a `Vec<String>` of lines, and a stable sort that scans the
    /// category order on every comparison.
    mod replace_chain {
        use super::super::{
            CanonicalMemory, MEMORY_CATEGORY_ORDER, Ordering, is_positive_memory_category,
        };

        fn escape_xml_attr(s: &str) -> String {
            s.replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
                .replace('"', "&quot;")
        }

        fn escape_xml_content(s: &str) -> String {
            s.replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
        }

        fn order(left: &CanonicalMemory, right: &CanonicalMemory) -> Ordering {
            let rank = |memory: &CanonicalMemory| {
                MEMORY_CATEGORY_ORDER
                    .iter()
                    .position(|category| *category == memory.category)
            };
            match (rank(left), rank(right)) {
                (Some(left_rank), Some(right_rank)) => left_rank
                    .cmp(&right_rank)
                    .then_with(|| left.object_id.cmp(&right.object_id)),
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                (None, None) => left
                    .category
                    .cmp(&right.category)
                    .then_with(|| left.object_id.cmp(&right.object_id)),
            }
        }

        pub(super) fn line(memory: &CanonicalMemory) -> String {
            let mut end = memory.content.len().min(64 * 1024);
            while !memory.content.is_char_boundary(end) {
                end -= 1;
            }
            let content = escape_xml_content(&memory.content[..end]).replace('\n', "\n  ");
            let object_id = escape_xml_content(&memory.object_id).replace(['\n', '\r'], " ");
            format!("{object_id}: {content}")
        }

        pub(super) fn block(memories: &[CanonicalMemory], wrapper: &str) -> String {
            let mut ordered = memories
                .iter()
                .filter(|memory| is_positive_memory_category(&memory.category))
                .collect::<Vec<_>>();
            if ordered.is_empty() {
                return String::new();
            }
            ordered.sort_by(|left, right| order(left, right));
            let mut lines = vec![format!("<{wrapper}>")];
            let mut open_category: Option<&str> = None;
            for memory in ordered {
                if open_category != Some(memory.category.as_str()) {
                    if let Some(category) = open_category {
                        lines.push(format!("</{}>", escape_xml_attr(category)));
                    }
                    open_category = Some(&memory.category);
                    lines.push(format!("<{}>", escape_xml_attr(&memory.category)));
                }
                lines.push(line(memory));
            }
            if let Some(category) = open_category {
                lines.push(format!("</{}>", escape_xml_attr(category)));
            }
            lines.push(format!("</{wrapper}>"));
            lines.join("\n")
        }
    }

    #[test]
    fn the_memory_block_matches_the_replace_chain_renderer() {
        let categories = [
            "NAMING",
            "PROJECT_RULES",
            "KNOWN_ISSUES",
            "CONFIG_VALUES",
            "REJECTED_APPROACH",
            "USER_DIRECTIVES",
            "ARCHITECTURE",
            "ENVIRONMENT",
            "CONSTRAINTS",
            "FUTURE_NEGATIVE_CATEGORY",
        ];
        let ids = [
            "mem_00000000000000000000000000000007",
            "mem_00000000000000000000000000000003",
            "mem_0000000000000000000000000000000a",
            "mem_",
            "",
            "id & <x>\nnext\r\nline",
            "\u{e9}t\u{e9}",
            "mem_00000000000000000000000000000003",
        ];
        let contents = [
            String::new(),
            "plain fact".to_owned(),
            "a & b < c > d\nsecond line\n\nfourth & <tag/>".to_owned(),
            "\n\n&&&<<<>>>\r\n".to_owned(),
            format!("{}\u{e9}after the cap", "x".repeat(64 * 1024 - 1)),
            "\u{65e5}\u{672c}\u{8a9e} & \u{1f642}\nline".repeat(9),
        ];
        let mut state = 0x9e37_79b9_7f4a_7c15_u64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state as usize
        };
        for round in 0..200 {
            let count = next() % 24;
            let memories: Vec<CanonicalMemory> = (0..count)
                .map(|_| CanonicalMemory {
                    object_id: ids[next() % ids.len()].to_owned(),
                    category: categories[next() % categories.len()].to_owned(),
                    content: contents[next() % contents.len()].clone(),
                })
                .collect();
            let reference = replace_chain::block(&memories, "project-memory");
            assert_eq!(
                render_memory_block(&memories, "project-memory"),
                reference,
                "round {round}"
            );
            let delivered = reference
                .strip_suffix("\n</project-memory>")
                .map(|rows| format!("{rows}\n{PROJECT_MEMORY_NOTE}\n</project-memory>"))
                .unwrap_or_default();
            assert_eq!(
                render_delivered_memory_block(&memories),
                delivered,
                "round {round}"
            );
            for memory in &memories {
                assert_eq!(render_memory_line(memory), replace_chain::line(memory));
            }
        }
    }

    /// The exact tokenizer as a counter that follows the join identity.
    struct Exact;

    impl TokenCount for Exact {
        fn count(&self, text: &str) -> usize {
            tokenizer::estimate_tokens(text)
        }

        fn counts_joins_exactly(&self) -> bool {
            true
        }
    }

    fn history_rows(rows: usize, date: &str) -> Vec<DecayRenderHistorySegment> {
        crate::test_support::synthetic_history::SyntheticHistory::mixed(rows)
            .rows()
            .iter()
            .enumerate()
            .map(|(n, stored)| {
                let mut row = DecayRenderHistorySegment::from(stored);
                row.title = match n % 5 {
                    0 => format!("{} ", row.title),
                    1 => format!("{}\u{3000}", row.title),
                    2 => format!("{}\n", row.title),
                    _ => row.title,
                };
                if n % 7 == 3 {
                    row.p1 = None;
                }
                row.start_date = Some(date.to_string());
                row.end_date = Some(date.to_string());
                row
            })
            .collect()
    }

    /// Under an exact counter the history block counts as its parts, and the bytes match the
    /// render that counts the extracted block. A block another section opens first, or a body
    /// that closes the tag, falls back to counting the extracted block.
    #[test]
    fn an_exact_counter_counts_the_history_block_from_its_body() {
        for (date, docs, counted) in [
            ("2026-06-08", "", true),
            (
                "2026-06-08",
                "<project-docs>\nno history here\n</project-docs>",
                true,
            ),
            (
                "2026-06-08",
                "<project-docs>\n<session-history>\n</project-docs>",
                false,
            ),
            ("</session-history>", "", false),
        ] {
            let rows = history_rows(600, date);
            for budget in [400.0, 4_000.0, 20_000.0, 60_000.0] {
                let inputs = M0Inputs {
                    project_docs: docs,
                    user_profile: &[],
                    covered_system_messages: &[],
                    history_segments: &rows,
                    history_budget_tokens: budget,
                    decay_pressure_multiplier: 1.0,
                };
                let (m0, block_tokens) = render_m0_counted(&inputs, &Exact);
                assert_eq!(m0, render_m0(&inputs, tokenizer::estimate_tokens));
                let block = crate::decay_render::m0_block(&m0, "session-history").unwrap();
                if counted {
                    assert_eq!(
                        block_tokens,
                        Some(tokenizer::estimate_tokens(block)),
                        "budget {budget}"
                    );
                } else {
                    assert_eq!(block_tokens, None, "{date} {docs} budget {budget}");
                }
            }
        }
    }

    #[test]
    fn an_exact_counter_counts_a_history_block_whose_body_ends_in_whitespace() {
        for tail in [" ", "\u{3000}", "\t", "  "] {
            let mut rows = history_rows(5, "2026-06-08");
            let newest = rows.last_mut().unwrap();
            newest.title = format!("Open question{tail}");
            newest.p1 = None;
            newest.content = String::new();
            let inputs = M0Inputs {
                project_docs: "",
                user_profile: &[],
                covered_system_messages: &[],
                history_segments: &rows,
                history_budget_tokens: 60_000.0,
                decay_pressure_multiplier: 1.0,
            };
            let (m0, block_tokens) = render_m0_counted(&inputs, &Exact);
            let block = crate::decay_render::m0_block(&m0, "session-history").unwrap();
            assert!(block.contains("Open question"));
            assert!(
                block
                    .trim_end_matches("\n</session-history>")
                    .ends_with(char::is_whitespace),
                "tail {tail:?}"
            );
            assert_eq!(
                block_tokens,
                Some(tokenizer::estimate_tokens(block)),
                "tail {tail:?}"
            );
        }
    }

    /// `CURRENT_WORK_SECTION` renders after every stored category, under
    /// its note, with its rows in the supplied order.
    #[test]
    fn the_current_work_section_renders_last_with_its_note_in_the_supplied_order() {
        let row = |object_id: &str, category: &str, content: &str| CanonicalMemory {
            object_id: object_id.to_string(),
            category: category.to_string(),
            content: content.to_string(),
        };
        let rows = [
            row("mem_2", CURRENT_WORK_SECTION, "newest request"),
            row("mem_9", "WORKFLOW_RULES", "a workflow rule"),
            row("mem_1", CURRENT_WORK_SECTION, "older request"),
            row("mem_5", "PROJECT_RULES", "a project rule"),
        ];
        assert_eq!(
            render_memory_block(&rows, "project-memory"),
            format!(
                "<project-memory>\n<PROJECT_RULES>\nmem_5: a project rule\n</PROJECT_RULES>\n\
                 <WORKFLOW_RULES>\nmem_9: a workflow rule\n</WORKFLOW_RULES>\n\
                 <CURRENT_WORK note=\"{CURRENT_WORK_NOTE}\">\nmem_2: newest request\nmem_1: older request\n\
                 </CURRENT_WORK>\n</project-memory>"
            )
        );
        assert!(renders_in_block(CURRENT_WORK_SECTION));
        assert!(!is_positive_memory_category(CURRENT_WORK_SECTION));
        assert!(!renders_in_block("WARNING"));
    }

    /// `NAMED_FILES_SECTION` renders before every stored category, under its
    /// note, with its rows in the supplied order. A row's line is its
    /// content alone: the record's id is no handle the memory tools take.
    #[test]
    fn the_named_files_section_renders_first_with_its_note_in_the_supplied_order() {
        let row = |object_id: &str, category: &str, content: &str| CanonicalMemory {
            object_id: object_id.to_string(),
            category: category.to_string(),
            content: content.to_string(),
        };
        let rows = [
            row("mem_5", "PROJECT_RULES", "a project rule"),
            row("nfu_9", NAMED_FILES_SECTION, "docs/guide.md (used most)"),
            row("mem_2", CURRENT_WORK_SECTION, "an open request"),
            row("nfu_1", NAMED_FILES_SECTION, "tools/check.sh (used less)"),
        ];
        let note = "Files of this project that a message of the user named in an earlier \
                    session and the agent then read or named in a command it ran, most used \
                    first. Paths are relative to the project root, and each file existed when \
                    this block was composed. This memory holds none of their content: open a \
                    file for what it says. A line here ends with when the file last changed: \
                    its last commit's time or, marked on disk, its modification time, which a \
                    checkout also sets. A User stated line below that ends with a time in \
                    square brackets was recorded then, at or after the user made it. A \
                    statement made after a file's last change is newer than that file, and a \
                    file committed after a statement was recorded is newer than the statement \
                    in the lines changed since then.";
        assert_eq!(
            render_memory_block(&rows, "project-memory"),
            format!(
                "<project-memory>\n<NAMED_FILES note=\"{note}\">\n\
                 docs/guide.md (used most)\ntools/check.sh (used less)\n</NAMED_FILES>\n\
                 <PROJECT_RULES>\nmem_5: a project rule\n</PROJECT_RULES>\n\
                 <CURRENT_WORK note=\"{CURRENT_WORK_NOTE}\">\nmem_2: an open request\n\
                 </CURRENT_WORK>\n</project-memory>"
            )
        );
        assert_eq!(
            render_memory_line(&rows[1]),
            "docs/guide.md (used most)",
            "the budget prices the line the block renders"
        );
        assert!(renders_in_block(NAMED_FILES_SECTION));
        assert!(!is_positive_memory_category(NAMED_FILES_SECTION));
        assert!(
            !NAMED_FILES_NOTE.contains(['<', '>', '&', '"']),
            "the note renders as written in its attribute"
        );
    }

    /// The delivered block holds the rows' elements, then the note on the
    /// line before the closing tag, and its bytes are the frame's and the
    /// elements'. The block rendered for the summarizer holds no note, and
    /// no rows render no block.
    #[test]
    fn the_delivered_block_ends_with_its_note_before_the_closing_tag() {
        let rows = [CanonicalMemory {
            object_id: "mem_5".to_string(),
            category: "PROJECT_RULES".to_string(),
            content: "a project rule".to_string(),
        }];
        let note = "The lines above are a partial record of this project's sessions: \
                    they hold what was said or recorded there, and conventions kept in the \
                    repository's files stay in those files.";
        let delivered = render_delivered_memory_block(&rows);
        assert_eq!(
            delivered,
            format!(
                "<project-memory>\n<PROJECT_RULES>\nmem_5: a project rule\n</PROJECT_RULES>\n\
                 {note}\n</project-memory>"
            )
        );
        let elements = "<PROJECT_RULES>\nmem_5: a project rule\n</PROJECT_RULES>\n";
        assert_eq!(
            delivered.replacen(elements, "", 1),
            delivered_memory_frame(),
            "the frame the budget charges is the frame the block renders"
        );
        // Two categories and work in progress: the note follows the last
        // element.
        let row = |object_id: &str, category: &str, content: &str| CanonicalMemory {
            object_id: object_id.to_string(),
            category: category.to_string(),
            content: content.to_string(),
        };
        let mixed = [
            row("mem_2", CURRENT_WORK_SECTION, "newest request"),
            row("mem_9", "WORKFLOW_RULES", "a workflow rule"),
            row("mem_5", "PROJECT_RULES", "a project rule"),
        ];
        assert_eq!(
            render_delivered_memory_block(&mixed),
            format!(
                "<project-memory>\n<PROJECT_RULES>\nmem_5: a project rule\n</PROJECT_RULES>\n\
                 <WORKFLOW_RULES>\nmem_9: a workflow rule\n</WORKFLOW_RULES>\n\
                 <CURRENT_WORK note=\"{CURRENT_WORK_NOTE}\">\nmem_2: newest request\n\
                 </CURRENT_WORK>\n{note}\n</project-memory>"
            )
        );
        // Work in progress alone: the block still ends with the note.
        assert_eq!(
            render_delivered_memory_block(&mixed[..1]),
            format!(
                "<project-memory>\n<CURRENT_WORK note=\"{CURRENT_WORK_NOTE}\">\n\
                 mem_2: newest request\n</CURRENT_WORK>\n{note}\n</project-memory>"
            )
        );
        assert!(!render_memory_block(&rows, "project-memory").contains(note));
        assert_eq!(render_delivered_memory_block(&[]), "");
        assert_eq!(
            render_delivered_memory_block(&[row("mem_7", "WARNING", "a warning")]),
            "",
            "rows of dropped categories render no block"
        );
        assert!(
            !PROJECT_MEMORY_NOTE.contains(['<', '>', '&', '\n']),
            "the note renders as written on one line"
        );
    }

    #[test]
    fn the_also_in_memory_element_renders_last_with_its_note_and_lines_without_ids() {
        let row = |object_id: &str, category: &str, content: &str| CanonicalMemory {
            object_id: object_id.to_string(),
            category: category.to_string(),
            content: content.to_string(),
        };
        let delivered = [
            row("mem_3", CURRENT_WORK_SECTION, "finish the importer"),
            row("mem_5", "PROJECT_RULES", "a project rule"),
            row("nfu_1", NAMED_FILES_SECTION, "docs/guide.md (used once)"),
        ];
        let before = format!(
            "<project-memory>\n<NAMED_FILES note=\"{NAMED_FILES_NOTE}\">\n\
             docs/guide.md (used once)\n</NAMED_FILES>\n\
             <PROJECT_RULES>\nmem_5: a project rule\n</PROJECT_RULES>\n\
             <CURRENT_WORK note=\"{CURRENT_WORK_NOTE}\">\nmem_3: finish the importer\n\
             </CURRENT_WORK>\n"
        );
        let note = "Entries this memory holds that the block leaves out for room. \
                    `eidnara_search` returns them.";
        for (statements, work, lines) in [
            (true, false, "further statements of the user\n"),
            (false, true, "further work the user left open\n"),
            (
                true,
                true,
                "further statements of the user\nfurther work the user left open\n",
            ),
        ] {
            let mut rows = also_in_memory_rows(statements, work);
            rows.extend(delivered.iter().cloned());
            assert_eq!(
                render_delivered_memory_block(&rows),
                format!(
                    "{before}<ALSO_IN_MEMORY note=\"{note}\">\n{lines}</ALSO_IN_MEMORY>\n\
                     {PROJECT_MEMORY_NOTE}\n</project-memory>"
                ),
                "statements {statements}, work {work}"
            );
            for row in &rows[..usize::from(statements) + usize::from(work)] {
                assert_eq!(render_memory_line(row), row.content, "a line holds no id");
                assert!(renders_in_block(&row.category) && !delivers_an_object(&row.category));
            }
        }
        let mut rows = also_in_memory_rows(false, true);
        rows.push(delivered[1].clone());
        assert_eq!(
            render_delivered_memory_block(&rows),
            format!(
                "<project-memory>\n<PROJECT_RULES>\nmem_5: a project rule\n</PROJECT_RULES>\n\
                 <ALSO_IN_MEMORY note=\"{note}\">\nfurther work the user left open\n\
                 </ALSO_IN_MEMORY>\n{PROJECT_MEMORY_NOTE}\n</project-memory>"
            ),
            "with no work in progress delivered, the element follows the facts"
        );
        assert!(also_in_memory_rows(false, false).is_empty());
        assert!(
            delivered
                .iter()
                .all(|row| delivers_an_object(&row.category))
        );
    }

    #[test]
    fn render_boundary_drops_non_positive_categories() {
        let memory = |category: &str, content: &str| CanonicalMemory {
            object_id: format!("mem_{}", "a".repeat(32)),
            category: category.to_string(),
            content: content.to_string(),
        };

        let mixed = [
            memory("PROJECT_RULES", "Keep this project fact."),
            memory("REJECTED_APPROACH", "Do not resurrect the shelved design."),
            memory(
                "FUTURE_NEGATIVE_CATEGORY",
                "Unknown categories stay silent.",
            ),
        ];
        let block = render_memory_block(&mixed, "project-memory");
        assert!(block.contains("Keep this project fact."));
        assert!(!block.contains("REJECTED_APPROACH"));
        assert!(!block.contains("Do not resurrect the shelved design."));
        assert!(!block.contains("FUTURE_NEGATIVE_CATEGORY"));
        assert!(!block.contains("Unknown categories stay silent."));

        let only_negative = [memory("REJECTED_APPROACH", "Shelved design.")];
        assert_eq!(render_memory_block(&only_negative, "project-memory"), "");
    }

    #[test]
    fn object_id_markup_and_line_breaks_cannot_forge_block_structure() {
        let memory = CanonicalMemory {
            object_id: "</PROJECT_RULES>\r\n<ARCHITECTURE>a & b</ARCHITECTURE>".to_string(),
            category: "PROJECT_RULES".to_string(),
            content: "Keep the public contract.".to_string(),
        };
        let line = render_memory_line(&memory);
        assert_eq!(
            line,
            "&lt;/PROJECT_RULES&gt;  &lt;ARCHITECTURE&gt;a &amp; b&lt;/ARCHITECTURE&gt;: Keep the public contract."
        );
        let block = render_memory_block(std::slice::from_ref(&memory), "project-memory");
        assert_eq!(
            block,
            format!(
                "<project-memory>\n<PROJECT_RULES>\n{line}\n</PROJECT_RULES>\n</project-memory>"
            )
        );
        assert_eq!(block.matches("<ARCHITECTURE>").count(), 0);
        assert_eq!(block.matches("</PROJECT_RULES>").count(), 1);
        assert_eq!(block.lines().count(), 5);
    }

    #[test]
    fn content_is_cut_at_the_char_boundary_before_the_64_kib_cap() {
        const CAP: usize = 64 * 1024;
        // The two-byte code point straddles the cap: its first byte is the
        // last byte inside the cap and its second byte is the first outside.
        let mut content = "a".repeat(CAP - 1);
        content.push('é');
        content.push_str("tail past the cap");
        assert!(!content.is_char_boundary(CAP));
        let memory = CanonicalMemory {
            object_id: "mem".to_string(),
            category: "PROJECT_RULES".to_string(),
            content,
        };
        let line = render_memory_line(&memory);
        let rendered = line
            .strip_prefix("mem: ")
            .expect("line carries the object id");
        assert_eq!(rendered.len(), CAP - 1);
        assert!(rendered.bytes().all(|byte| byte == b'a'));

        let exact = CanonicalMemory {
            object_id: "mem".to_string(),
            category: "PROJECT_RULES".to_string(),
            content: "b".repeat(CAP),
        };
        let exact_line = render_memory_line(&exact);
        assert_eq!(exact_line.len(), "mem: ".len() + CAP);
    }

    /// Reads one of the vocabulary arrays frozen from the TypeScript memory
    /// constants into `testdata/memory-category-vocabulary.json`.
    fn vocabulary_array(name: &str) -> Vec<String> {
        let fixture: serde_json::Value =
            serde_json::from_str(include_str!("../testdata/memory-category-vocabulary.json"))
                .expect("vocabulary fixture parses");
        fixture[name]
            .as_array()
            .unwrap_or_else(|| panic!("vocabulary fixture lacks {name}"))
            .iter()
            .map(|value| value.as_str().expect("category is a string").to_string())
            .collect()
    }

    #[test]
    fn positive_category_vocabulary_matches_the_frozen_typescript_arrays() {
        assert_eq!(
            vocabulary_array("CATEGORY_PRIORITY"),
            POSITIVE_MEMORY_CATEGORIES
        );

        // CATEGORY_PRIORITY only orders rows; writable taxonomies determine category validity.
        // The test gates decision kinds against writable taxonomies so newly writable positive categories fail instead of being dropped.
        for name in ["V2_MEMORY_CATEGORIES", "PROMOTABLE_CATEGORIES"] {
            let categories = vocabulary_array(name);
            assert!(!categories.is_empty(), "frozen {name} is empty");
            for category in categories {
                assert!(
                    is_positive_memory_category(&category),
                    "frozen {name} entry {category} is missing from POSITIVE_MEMORY_CATEGORIES"
                );
            }
        }
        assert!(!is_positive_memory_category("REJECTED_APPROACH"));
        assert!(!is_positive_memory_category("NOT_A_CATEGORY"));
    }

    #[test]
    fn render_order_is_a_prefix_of_the_positive_vocabulary() {
        // `memory_render_order` must keep `MEMORY_CATEGORY_ORDER` equal to the vocabulary prefix of `POSITIVE_MEMORY_CATEGORIES` so sorting and inclusion remain aligned.
        assert_eq!(
            MEMORY_CATEGORY_ORDER[..],
            POSITIVE_MEMORY_CATEGORIES[..MEMORY_CATEGORY_ORDER.len()]
        );
    }

    /// A numbered block opens each line that stands for a stored object with
    /// its number, counted from 1 in the order the block renders the lines,
    /// across categories and the work in progress. A `NAMED_FILES` line and
    /// an `ALSO_IN_MEMORY` line take no number, and the block ends with the
    /// note that says where an entry's id is. Under object ids the block is
    /// the block `render_delivered_memory_block` renders.
    #[test]
    fn a_numbered_block_counts_its_lines_that_stand_for_an_object() {
        let row = |object_id: &str, category: &str, content: &str| CanonicalMemory {
            object_id: object_id.to_string(),
            category: category.to_string(),
            content: content.to_string(),
        };
        let mut rows = vec![
            row("mem_2", CURRENT_WORK_SECTION, "newest request"),
            row("mem_9", "WORKFLOW_RULES", "a workflow rule"),
            row("nfu_1", NAMED_FILES_SECTION, "docs/guide.md (used once)"),
            row("mem_7", "PROJECT_RULES", "a later project rule"),
            row(
                "mem_5",
                "PROJECT_RULES",
                "a project rule\nwith a second line",
            ),
        ];
        rows.extend(also_in_memory_rows(true, false));
        let numbered = render_delivered_memory_block_with(&rows, RowHandle::Number);
        let by_id = render_delivered_memory_block(&rows);
        assert_eq!(
            render_delivered_memory_block_with(&rows, RowHandle::ObjectId),
            by_id
        );
        assert_eq!(
            numbered,
            by_id
                .replace("\nmem_5: ", "\n1: ")
                .replace("\nmem_7: ", "\n2: ")
                .replace("\nmem_9: ", "\n3: ")
                .replace("\nmem_2: ", "\n4: ")
                .replace(PROJECT_MEMORY_NOTE, NUMBERED_PROJECT_MEMORY_NOTE)
        );
        assert!(
            numbered.contains("\ndocs/guide.md (used once)\n"),
            "{numbered}"
        );
        assert!(
            numbered.contains(&format!("\n{MORE_STATEMENTS_LINE}\n")),
            "{numbered}"
        );
        assert!(!numbered.contains("mem_"), "{numbered}");
        assert!(numbered.ends_with(&format!(
            "\n{NUMBERED_PROJECT_MEMORY_NOTE}\n</project-memory>"
        )));
        assert_eq!(
            render_delivered_memory_block_with(&[], RowHandle::Number),
            ""
        );
    }

    /// A numbered block sizes its buffer by the handles it writes, not by
    /// the ids it leaves out: rows of long ids and short text ask for
    /// about the text, while the block of ids asks for the ids.
    #[test]
    fn a_numbered_block_reserves_no_room_for_ids_it_does_not_write() {
        let long_id = "m".repeat(64 * 1024);
        let rows: Vec<CanonicalMemory> = (0..8)
            .map(|n| CanonicalMemory {
                object_id: format!("{long_id}{n}"),
                category: "PROJECT_RULES".to_string(),
                content: format!("rule {n}"),
            })
            .collect();
        let numbered = render_delivered_memory_block_with(&rows, RowHandle::Number);
        let by_id = render_delivered_memory_block_with(&rows, RowHandle::ObjectId);
        assert!(!numbered.contains(&long_id));
        assert!(numbered.capacity() < 4 * 1024, "{}", numbered.capacity());
        assert!(by_id.capacity() >= 8 * long_id.len());
    }

    /// The numbered note is the delivered note and one sentence more, which
    /// names the tool that returns an entry's id and says that an id inside a
    /// line names another memory. The frame of each handle is its note
    /// between the block's tags.
    #[test]
    fn the_numbered_note_extends_the_delivered_note() {
        let added = NUMBERED_PROJECT_MEMORY_NOTE
            .strip_prefix(PROJECT_MEMORY_NOTE)
            .expect("the numbered note opens with the delivered note");
        assert_eq!(
            added,
            " The number that opens a line counts the entries of this block and is no memory id: \
             `eidnara_search` on an entry's words returns the entries that match with their ids, \
             and an id written inside a line names another memory, such as one that contests it."
        );
        assert!(!NUMBERED_PROJECT_MEMORY_NOTE.contains(['<', '>', '&', '\n']));
        for handle in [RowHandle::ObjectId, RowHandle::Number] {
            assert_eq!(
                delivered_memory_frame_for(handle),
                format!(
                    "<project-memory>\n{}\n</project-memory>",
                    project_memory_note(handle)
                )
            );
        }
        assert_eq!(
            delivered_memory_frame(),
            delivered_memory_frame_for(RowHandle::ObjectId)
        );
    }
}
