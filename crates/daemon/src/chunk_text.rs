//! Shared text processing for boundary summaries and history_summarizer chunks.
//!
//! Helpers operate only on strings and JSON values. Commit hashes preserve first
//! appearance order, role labels use compact display forms, and normalization
//! collapses Unicode whitespace without changing non-whitespace characters.

use std::collections::HashMap;
use std::sync::OnceLock;

use context_core::redaction::{
    MAX_REDACTABLE_BYTES, SECRET_PLACEHOLDER, find_windowed_durable_text, redact_durable_text,
};
use regex::Regex;
use serde_json::Value;

use crate::plain_address::{plain_address, plain_end};

pub(crate) const MAX_COMMITS_PER_BLOCK: usize = 5;
pub(crate) const SYSTEM_DIRECTIVE_PREFIX: &str = "[SYSTEM DIRECTIVE: EIDNARA";
pub(crate) const OMO_INTERNAL_INITIATOR_MARKER: &str = "<!-- OMO_INTERNAL_INITIATOR -->";

#[derive(Debug, Clone)]
pub(crate) struct CompactedText {
    pub(crate) text: String,
    pub(crate) commit_hashes: Vec<String>,
}

/// Extracts up to [`MAX_COMMITS_PER_BLOCK`] unique commit hashes from assistant text.
///
/// Hashes preserve first appearance order and are normalized to lowercase. Text is
/// compacted only when it contains both a recognized commit verb and at least one
/// hash; other roles retain their original text.
pub(crate) fn compact_text_for_summary(text: String, role: &str) -> CompactedText {
    let commit_hashes = if role == "assistant" {
        extract_commit_hashes(&text)
    } else {
        Vec::new()
    };
    if commit_hashes.is_empty() || !commit_verb_regex().is_match(&text) {
        return CompactedText {
            text,
            commit_hashes,
        };
    }
    let compacted = {
        let without_hashes = commit_hash_extract_regex().replace_all(&text, "");
        let without_hashes = empty_parens_regex().replace_all(&without_hashes, "");
        let without_hashes = space_before_comma_regex().replace_all(&without_hashes, ",");
        let without_hashes = repeated_comma_regex().replace_all(&without_hashes, ", ");
        let without_hashes = repeated_space_regex().replace_all(&without_hashes, " ");
        let without_hashes = space_before_punct_regex().replace_all(&without_hashes, "$1");
        let trimmed = without_hashes.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    };
    CompactedText {
        text: compacted.unwrap_or(text),
        commit_hashes,
    }
}

/// Appends unseen hashes from `next` in order, capped at [`MAX_COMMITS_PER_BLOCK`].
pub(crate) fn merge_commit_hashes(existing: &[String], next: &[String]) -> Vec<String> {
    if next.is_empty() {
        return existing.to_vec();
    }
    let mut merged = existing.to_vec();
    for hash in next {
        if merged.len() >= MAX_COMMITS_PER_BLOCK {
            break;
        }
        if merged.contains(hash) {
            continue;
        }
        merged.push(hash.clone());
    }
    merged
}

fn extract_commit_hashes(text: &str) -> Vec<String> {
    let mut hashes = Vec::new();
    for capture in commit_hash_extract_regex().captures_iter(text) {
        let Some(hash) = capture.get(1).map(|value| value.as_str().to_lowercase()) else {
            continue;
        };
        if hashes.contains(&hash) {
            continue;
        }
        hashes.push(hash);
        if hashes.len() >= MAX_COMMITS_PER_BLOCK {
            break;
        }
    }
    hashes
}

/// Renders one chunk block as an ordinal range, role, optional commit list, and parts.
///
/// `parts` retain input order and are separated by ` / `. The ordinal range is
/// inclusive and is not reordered when `start_ordinal` exceeds `end_ordinal`.
pub fn format_block_line(
    role: &str,
    start_ordinal: u64,
    end_ordinal: u64,
    commit_hashes: &[String],
    parts: &[String],
) -> String {
    let range = if start_ordinal == end_ordinal {
        format!("[{start_ordinal}]")
    } else {
        format!("[{start_ordinal}-{end_ordinal}]")
    };
    let commit_suffix = if commit_hashes.is_empty() {
        String::new()
    } else {
        format!(" commits: {}", commit_hashes.join(", "))
    };
    format!("{} {}:{} {}", range, role, commit_suffix, parts.join(" / "))
}

/// Extracts and redacts the first recognized display argument from a JSON object.
///
/// The value is redacted whole. A path shows its last 60 Unicode scalar values behind `…` if
/// it is longer, since the end names the file, and a pattern or a query its first 60 ahead of
/// `…`. Symbol-like keys are shown whole. Each ends at a web address that can hold a key
/// ([`plain_end`]). A path in which the scan finds something is not shown:
/// a file's name can hold signs at which the scan ends a value, and the rest of the value would
/// stand at the end of the path.
/// Non-objects return `None`.
pub(crate) fn extract_key_arg(input: &Value) -> Option<String> {
    match crate::tool_vocabulary::display_arg(input)? {
        crate::tool_vocabulary::DisplayArg::Path(value) => {
            let is_clean = redact_durable_text(value).detections.is_empty();
            is_clean.then(|| end_of_path(&shown_text(value)))
        }
        crate::tool_vocabulary::DisplayArg::Text(value) => {
            Some(truncate_arg(&shown_text(value), MAX_ARG))
        }
        crate::tool_vocabulary::DisplayArg::Symbol(value) => Some(shown_text(value)),
    }
}

/// `text` up to a web address that can hold a key ([`plain_end`]), with a mark for each secret that
/// the scan finds in that, and one mark for all of it where a scan fails or the text is longer than
/// one reads.
pub(crate) fn shown_text(text: &str) -> String {
    if text.len() > MAX_REDACTABLE_BYTES {
        return SECRET_PLACEHOLDER.to_owned();
    }
    let end = plain_end(text);
    let Some(mut shown) = marked_start(text, end) else {
        return SECRET_PLACEHOLDER.to_owned();
    };
    if end < text.len() {
        shown.push('…');
    }
    shown
}

/// The first `end` bytes of `text` with a mark for each secret in them. The scan reads them by
/// themselves and as the start of `text`, since a secret can go on behind `end`, and what stands
/// there can tell it. `None` where a scan fails.
fn marked_start(text: &str, end: usize) -> Option<String> {
    let start = &text[..end];
    let mut found = find_windowed_durable_text(text).ok()?;
    if end < text.len() {
        let alone = find_windowed_durable_text(start).ok()?;
        found = found.within(0..end).join(alone);
    }
    Some(found.mark(start).ok()?.text)
}

/// The start of the command line of a shell call or of the address of a fetched page, on one
/// line. The address shows no query and no fragment, and a command ends at one that has more than
/// a host and a path ([`crate::plain_address`]).
pub(crate) fn extract_command(input: &Value) -> Option<String> {
    let shown = match crate::tool_vocabulary::command_line(input) {
        Some(command) => shown_command(command)?,
        None => plain_address(crate::tool_vocabulary::page_address(input)?)?,
    };
    Some(truncate_arg(&normalize_text(&shown), 140))
}

/// `command` up to its first `<<`, since the text of a heredoc can be a secret without a name or a
/// form, or up to a web address that can hold a key, with a mark for each secret that the scan finds.
/// The scan reads the continued lines joined, for a value that goes on behind the end of a line. It
/// knows some values by the end of their line alone, and where those stand in the joined text is not
/// known. So a command with continued lines is not shown where the scan finds anything in it as it was
/// typed. The text ends at a line that a shell may not join. `None` also for a command that is longer
/// than a scan reads, and where one fails.
fn shown_command(command: &str) -> Option<String> {
    if command.len() > MAX_REDACTABLE_BYTES {
        return None;
    }
    let (joined, surely) = join_continued_lines(command);
    if joined != command && !redact_durable_text(command).detections.is_empty() {
        return None;
    }
    let heredoc = joined.find("<<").unwrap_or(joined.len());
    // An address is judged as the whole word, which a `<<` can stand in.
    let plain = plain_end(&joined).min(surely);
    let end = plain.min(heredoc);
    let shown = marked_start(&joined, end)?;
    let behind = if end == joined.len() {
        ""
    } else if plain <= heredoc {
        "…"
    } else {
        "<<…"
    };
    Some(shown + behind)
}

/// `command` with each line joined to the next that ends in a backslash, since the scan for secrets
/// takes the end of a line for the end of a value, and how much of that a shell surely reads so. A
/// shell keeps the backslash inside of single quotes, ends a comment with its line, and takes a
/// backslash ahead of a carriage return for that one alone. Which quotes are open is not read here: one
/// anywhere ahead counts.
fn join_continued_lines(command: &str) -> (String, usize) {
    let mut joined = String::with_capacity(command.len());
    let mut surely = None;
    let (mut has_quote, mut has_comment) = (false, false);
    for line in command.split_inclusive('\n') {
        let text = line.trim_end_matches(['\r', '\n']);
        let backslashes = text.len() - text.trim_end_matches('\\').len();
        let is_continued = text.len() < line.len() && backslashes % 2 == 1;
        joined.push_str(if is_continued {
            &text[..text.len() - 1]
        } else {
            line
        });
        let mut words = text.split([' ', '\t', ';', '&', '|', '(', ')', '<', '>', '`']);
        has_quote |= text.contains('\'');
        has_comment |= words.any(|word| word.starts_with('#'));
        if !is_continued {
            has_comment = false;
        } else if has_quote || has_comment || line.ends_with("\r\n") {
            surely = surely.or(Some(joined.len()));
        }
    }
    let surely = surely.unwrap_or(joined.len());
    (joined, surely)
}

/// The characters that a summary shows of a longer path, pattern, or query.
const MAX_ARG: usize = 60;

fn end_of_path(value: &str) -> String {
    let count = value.chars().count();
    if count <= MAX_ARG {
        return value.to_string();
    }
    let end = value.chars().skip(count - MAX_ARG);
    std::iter::once('…').chain(end).collect()
}

fn truncate_arg(value: &str, max_len: usize) -> String {
    if value.chars().count() <= max_len {
        return value.to_string();
    }
    let mut out = value.chars().take(max_len).collect::<String>();
    out.push('…');
    out
}

pub(crate) fn clean_user_text(text: &str) -> String {
    clean_user_text_cow(text).trim().to_string()
}

/// `text` cleaned as [`clean_user_text`] cleans it, in three pieces: what stands ahead of `range`, in it and behind it. The
/// reminders are those of the whole text, so one that reaches over an end of `range` goes from each. An initiator's comment goes where
/// one piece holds it.
pub(crate) fn clean_user_text_around(text: &str, range: std::ops::Range<usize>) -> [String; 3] {
    let reminders = reminder_ranges(text);
    [0..range.start, range.clone(), range.end..text.len()].map(|piece| {
        let (mut kept, mut from) = (String::new(), piece.start);
        for reminder in &reminders {
            kept.push_str(&text[from..reminder.start.clamp(from, piece.end)]);
            from = reminder.end.clamp(from, piece.end);
        }
        kept.push_str(&text[from..piece.end]);
        let kept = kept.replace(OMO_INTERNAL_INITIATOR_MARKER, "");
        kept.trim().to_owned()
    })
}

/// What it drops, [`presented_prose`] skips; the two change together.
pub(crate) fn clean_user_text_cow(text: &str) -> std::borrow::Cow<'_, str> {
    let without_reminders = replaced_reminders(text, "");
    if without_reminders.contains(OMO_INTERNAL_INITIATOR_MARKER) {
        std::borrow::Cow::Owned(without_reminders.replace(OMO_INTERNAL_INITIATOR_MARKER, ""))
    } else {
        without_reminders
    }
}

pub(crate) fn is_system_directive(text: &str) -> bool {
    text.trim_start().starts_with(SYSTEM_DIRECTIVE_PREFIX)
}

/// Collapses runs of Unicode whitespace to single ASCII spaces and trims both ends.
pub(crate) fn normalize_text(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    for word in text.split_whitespace() {
        if !output.is_empty() {
            output.push(' ');
        }
        output.push_str(word);
    }
    output
}

/// Maps assistant and user roles to `A` and `U`; other roles use an uppercase initial.
///
/// Empty roles map to `M`.
pub(crate) fn compact_role(role: &str) -> String {
    match role {
        "assistant" => "A".to_string(),
        "user" => "U".to_string(),
        _ => role
            .chars()
            .next()
            .map(|ch| ch.to_uppercase().collect::<String>())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "M".to_string()),
    }
}

/// Where the reminders of `text` stand, in order: from an opening tag to the tag that closes it, with the reminders inside.
/// One without a closing tag of its own ends at the next closing tag there is, and without any it is none.
fn reminder_ranges(text: &str) -> Vec<std::ops::Range<usize>> {
    let tags: Vec<regex::Match<'_>> = system_reminder_tag_regex().find_iter(text).collect();
    let closes = |at: usize| tags[at].as_str().starts_with("</");
    let mut own_close = vec![None; tags.len()];
    let mut open = Vec::new();
    for at in 0..tags.len() {
        if !closes(at) {
            open.push(at);
        } else if let Some(opened) = open.pop() {
            own_close[opened] = Some(at);
        }
    }
    let mut ranges = Vec::new();
    let mut at = 0;
    while at < tags.len() {
        if !closes(at) {
            let Some(close) = own_close[at].or_else(|| (at..tags.len()).find(|&at| closes(at)))
            else {
                break;
            };
            ranges.push(tags[at].start()..tags[close].end());
            at = close;
        }
        at += 1;
    }
    ranges
}

/// `text` with `fill` in the place of each byte of its reminders ([`reminder_ranges`]).
pub(crate) fn replaced_reminders<'a>(text: &'a str, fill: &str) -> std::borrow::Cow<'a, str> {
    let ranges = reminder_ranges(text);
    if ranges.is_empty() {
        return text.into();
    }
    let mut replaced = String::with_capacity(text.len());
    let mut from = 0;
    for reminder in ranges {
        replaced.push_str(&text[from..reminder.start]);
        replaced.push_str(&fill.repeat(reminder.len()));
        from = reminder.end;
    }
    replaced.push_str(&text[from..]);
    replaced.into()
}

fn commit_hash_extract_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)`?\b([0-9a-f]{7,12})\b`?").unwrap())
}

fn commit_verb_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)\b(?:commit(?:ted|ting|s)?|cherry-?pick(?:ed|ing|s)?|merge[ds]?|merging|rebas(?:e|ed|es|ing))\b",
        )
        .unwrap()
    })
}

fn empty_parens_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\(\s*\)").unwrap())
}

fn space_before_comma_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\s+,").unwrap())
}

fn repeated_comma_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r",\s*,+").unwrap())
}

fn repeated_space_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\s{2,}").unwrap())
}

fn space_before_punct_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\s+([,.;:])").unwrap())
}

fn system_reminder_tag_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)</?system-reminder>").unwrap())
}

/// The same tag in ASCII case alone, as the plugin's `removeInjectedBlocks` reads it: Unicode case
/// would take `ſ` for `s`, and the two would find different blocks.
fn injected_reminder_tag_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i-u)</?system-reminder>").unwrap())
}

fn blank_line_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\r?\n[ \t]*\r?\n").unwrap())
}

/// Whether `block`, a text block whose native text is `text`, holds text someone typed to the
/// assistant. Two forms of text are left out, for every harness: the text the Pi codec gives a
/// bash execution, which holds a command and its output and which memory capture leaves out
/// for `pi`, and text that opens with a marker the transform reads as injected by a plugin. A
/// block that the OpenCode codec decoded from a part with a marker kind, or from one that an editor
/// attached, is left out as well.
pub(crate) fn is_typed_text(block: &crate::wire::WireBlock, text: &str) -> bool {
    let metadata = opencode_metadata(block);
    !crate::memory_capture::is_pi_bash_execution_text(text)
        && !crate::transform::is_system_injected_text(text)
        && !has_marker_kind(metadata)
        && !is_editor_attachment(metadata)
}

/// Whether `block` was decoded from an OpenCode part that an editor attached.
pub(crate) fn is_attached_by_an_editor(block: &crate::wire::WireBlock) -> bool {
    is_editor_attachment(opencode_metadata(block))
}

/// The `metadata` of the OpenCode part that `block` was decoded from. The codec copies it into the
/// `opencode` namespace of the block and leaves the part's `synthetic` flag out, so a part that is
/// marked `synthetic` alone reads as typed here; the codec's mark
/// ([`crate::wire::WireBlock::not_typed`]) keeps such a part out of the lift evidence.
pub(crate) fn opencode_metadata(block: &crate::wire::WireBlock) -> Option<&Value> {
    block
        .provider_extras
        .get(crate::codec::opencode::HARNESS)
        .and_then(|namespace| namespace.get("metadata"))
}

/// Whether an OpenCode part's `metadata` holds the plugin's record that an editor attached the part,
/// a file or a selection: `true` under `eidnara-attachment`.
pub(crate) fn is_editor_attachment(metadata: Option<&Value>) -> bool {
    metadata
        .and_then(|metadata| metadata.get("eidnara-attachment"))
        .and_then(Value::as_bool)
        == Some(true)
}

/// Whether an OpenCode part's `metadata` holds that record, or `"unsure"` in its place: the plugin's word that an editor sent the
/// part with a first line that an attachment and a typed text can both have. It takes no text from the user's words.
pub(crate) fn can_be_an_attachment(metadata: Option<&Value>) -> bool {
    is_editor_attachment(metadata)
        || metadata.is_some_and(|metadata| metadata["eidnara-attachment"] == "unsure")
}

/// Whether an OpenCode part's `metadata` says a plugin wrote the part: `marker.kind` with a value
/// other than null, the plugin's `hasPluginMarker`.
pub(crate) fn has_marker_kind(metadata: Option<&Value>) -> bool {
    metadata
        .and_then(|metadata| metadata.get("marker"))
        .and_then(|marker| marker.as_object())
        .and_then(|marker| marker.get("kind"))
        .is_some_and(|kind| !kind.is_null())
}

/// Whether `text` holds a block that a plugin put into a user's message, by the rule of the
/// OpenCode plugin's `removeInjectedBlocks`: a marker counts where it opens a line, and a reminder
/// only where it is closed as well, so a sentence that quotes a marker is no block.
pub(crate) fn holds_injected_block(text: &str) -> bool {
    if text.contains(OMO_INTERNAL_INITIATOR_MARKER) {
        return true;
    }
    // An unclosed reminder ends the search for reminders, so the first one decides.
    let mut first_reminder_closes = None;
    let mut line_start = 0;
    text.split('\n').any(|line| {
        let opening = line.trim_start_matches([' ', '\t']);
        let start = line_start + line.len() - opening.len();
        line_start += line.len() + 1;
        crate::transform::opens_with_injection_marker(opening)
            || (opens_reminder(opening)
                && *first_reminder_closes.get_or_insert_with(|| reminder_closes(&text[start..])))
    })
}

/// Whether `text` opens with a reminder's tag, in any ASCII case.
fn opens_reminder(text: &str) -> bool {
    const TAG: &str = "<system-reminder>";
    text.get(..TAG.len())
        .is_some_and(|tag| tag.eq_ignore_ascii_case(TAG))
}

/// Whether the reminder that opens `text` is closed, the reminders inside it included.
fn reminder_closes(text: &str) -> bool {
    let mut depth = 0_i64;
    injected_reminder_tag_regex().find_iter(text).any(|tag| {
        depth += if tag.as_str().starts_with("</") {
            -1
        } else {
            1
        };
        depth == 0
    })
}

/// What opens a directive of any plugin.
const DIRECTIVE_MARKER: &str = "[SYSTEM DIRECTIVE:";

/// What the user pasted whole, as byte ranges: the lines from a code fence to the line that closes it, and from a tag alone
/// on its line to its own closing tag alone on one. A text that leaves a fence open has none: a plugin can have put its
/// block behind that fence, with a fence of its own, and nothing tells whose is whose. The user's prose
/// ([`crate::memory_capture::Prose::user_prose`]) leaves out more. There a doubt takes words from the user, and here it
/// would give them a plugin's.
fn pasted_ranges(text: &str) -> Vec<(usize, usize)> {
    use crate::memory_capture::{fence_opener, indentation, tag_name};
    let mut lines: Vec<(usize, &str)> = Vec::new();
    let mut own_close: HashMap<usize, usize> = HashMap::new();
    let mut open: HashMap<&str, Vec<usize>> = HashMap::new();
    let mut start = 0;
    for line in text.split('\n') {
        match tag_name(line) {
            Some((name, false)) => open.entry(name).or_default().push(lines.len()),
            Some((name, true)) => {
                if let Some(opened) = open.get_mut(name).and_then(Vec::pop) {
                    own_close.insert(opened, lines.len());
                }
            }
            None => {}
        }
        lines.push((start, line));
        start += line.len() + 1;
    }
    let mut ranges = Vec::new();
    let mut at = 0;
    while let Some(&(first, opening)) = lines.get(at) {
        let mut close = own_close.get(&at).copied();
        if let Some(fence) = fence_opener(opening.trim()) {
            // A run that is indented as code is text of the fence.
            let code_from = indentation(opening) + 4;
            let closes = |&(_, line): &(usize, &str)| {
                let run = line.trim();
                run.starts_with(fence)
                    && fence_opener(run) == Some(run)
                    && indentation(line) < code_from
            };
            let Some(behind) = lines[at + 1..].iter().position(closes) else {
                return Vec::new();
            };
            close = Some(at + 1 + behind);
        }
        if let Some(close) = close {
            ranges.push((first, lines[close].0 + lines[close].1.len()));
            at = close;
        }
        at += 1;
    }
    ranges
}

/// Where a plugin's notices and directives stand in `text`, in order, by the rule of the OpenCode plugin's
/// `removeInjectedBlocks`: from a marker that opens a line to the next blank line, and of a directive also the lists
/// behind one. The initiator's comment is none, and the words beside it are the user's. Nor is a marker in what the user
/// pasted whole ([`pasted_ranges`]): a log can hold such a line, and the words behind the paste are the user's.
fn injected_notice_ranges(text: &str) -> Vec<std::ops::Range<usize>> {
    // The plugin takes the reminders out first. White space in their place keeps each byte where it is.
    let text = replaced_reminders(text, " ");
    let pastes = pasted_ranges(&text);
    let mut ranges: Vec<std::ops::Range<usize>> = Vec::new();
    // What is pasted inside of a notice found before is the notice's.
    let in_users_paste = |at: usize, ranges: &[std::ops::Range<usize>]| {
        let next = pastes.partition_point(|&(_, last)| last <= at);
        pastes.get(next).is_some_and(|&(first, _)| {
            first <= at && ranges.last().is_none_or(|notice| notice.end <= first)
        })
    };
    // Whether the last range ends by a directive's rule. Asked once for each range, so a long one is not read anew for
    // each directive in it.
    let mut is_directive = false;
    let mut line_start = 0;
    for line in text.split('\n') {
        let opening = line.trim_start_matches([' ', '\t']);
        let start = line_start + line.len() - opening.len();
        line_start += line.len() + 1;
        if !crate::transform::opens_with_injection_marker(opening)
            || opening.starts_with(OMO_INTERNAL_INITIATOR_MARKER)
            || in_users_paste(start, &ranges)
        {
            continue;
        }
        let opens_directive = opening.starts_with(DIRECTIVE_MARKER);
        match ranges.last_mut().filter(|notice| start < notice.end) {
            // The plugin takes the directives out first, so one inside of a notice takes its list along.
            Some(notice) if opens_directive && !is_directive => {
                notice.end = notice_end(&text, start);
                is_directive = true;
            }
            Some(_) => {}
            None => {
                ranges.push(start..notice_end(&text, start));
                is_directive = opens_directive;
            }
        }
    }
    ranges
}

/// White space, and the byte order mark, which an editor on Windows leaves ahead of a file's first line.
fn is_blank(ch: char) -> bool {
    ch.is_whitespace() || ch == '\u{FEFF}'
}

/// Where the notice that opens at `start` ends.
fn notice_end(text: &str, start: usize) -> usize {
    let is_directive = text[start..].starts_with(DIRECTIVE_MARKER);
    let mut from = start;
    if is_directive {
        let Some(close) = text[start..].find(']') else {
            return text.len();
        };
        from += close;
    }
    while let Some(blank) = blank_line_regex().find_at(text, from) {
        let behind = text[blank.end()..].trim_start_matches(is_blank);
        if !is_directive || !opens_list_item(behind) {
            return blank.start();
        }
        from = text.len() - behind.len();
    }
    text.len()
}

/// Whether `text` opens with the mark of a list item, which stands alone: bold text and a command's flag open with the same
/// signs.
fn opens_list_item(text: &str) -> bool {
    text.strip_prefix(['-', '*'])
        .is_some_and(|item| item.is_empty() || item.starts_with([' ', '\t', '\r', '\n']))
}

/// `text` without the whole reminders in it, for the model that reads an older message again; `None` where nothing goes.
/// A reminder is one whose opening tag begins a line and whose closing tag ends one. No other text of a plugin goes, since
/// nothing tells where it ends and the user's begins.
///
/// In doubt all of it stays: a reminder costs tokens, and a word that goes can be the user's. So a text that can hold a
/// paste is left alone: one with a code fence, with a line that opens like a tag, with a first line in square brackets, as
/// an editor's file has, or with tags of reminders that do not come in plain pairs. Nor is one read that is too long for
/// the store, which bounds what is laid out here.
pub(crate) fn without_whole_reminders(text: &str) -> Option<String> {
    const TAGS: [&str; 2] = ["<system-reminder>", "</system-reminder>"];
    // Asked first, for nearly each text holds none.
    if !text.contains(TAGS[0]) || text.len() > memory_store::MAX_DURABLE_TEXT_BYTES {
        return None;
    }
    let opens_like_a_tag = |line: &str| {
        let line = line.trim_matches(is_blank);
        line.starts_with('<') && !line.starts_with(TAGS[0]) && line != TAGS[1]
    };
    let heading = text.trim_start_matches(is_blank).lines().next();
    let heading = heading.unwrap_or_default().trim_matches(is_blank);
    let tags: Vec<regex::Match<'_>> = injected_reminder_tag_regex().find_iter(text).collect();
    if text.contains("```")
        || text.contains("~~~")
        || text.lines().any(opens_like_a_tag)
        || (heading.starts_with('[') && heading.ends_with(']'))
        || tags.len() % 2 == 1
        || (tags.iter().enumerate()).any(|(at, tag)| tag.as_str() != TAGS[at % 2])
    {
        return None;
    }
    let mut kept = String::with_capacity(text.len());
    let mut from = 0;
    for pair in tags.chunks(2) {
        let ahead = &text[from..pair[0].start()];
        let behind = text[pair[1].end()..].trim_start_matches([' ', '\t', '\r']);
        if (ahead.is_empty() || ahead.ends_with('\n'))
            && (behind.is_empty() || behind.starts_with('\n'))
        {
            kept.push_str(ahead);
            from = text.len() - behind.strip_prefix('\n').unwrap_or(behind).len();
        }
    }
    if from == 0 {
        return None;
    }
    kept.push_str(&text[from..]);
    // The blank lines around a reminder go with it, and each other line keeps its own blanks.
    let Some(first) = kept.find(|ch: char| !ch.is_whitespace()) else {
        return Some(String::new());
    };
    let start = kept[..first].rfind('\n').map_or(0, |at| at + 1);
    let last = kept.trim_end().len();
    let end = kept[last..].find('\n').map_or(kept.len(), |at| last + at);
    Some(kept[start..end].trim_end_matches('\r').to_owned())
}

fn is_user_written(text: &str) -> bool {
    !is_system_directive(text) && !system_reminder_tag_regex().is_match(text)
}

/// The typed text of a block past which it has no range. The layout asks for scratch by the line
/// and the paragraph, about 50 MiB for a block at the bound, and a fold parses at most four blocks
/// at once.
const MAX_USER_PROSE_BYTES: usize = 1024 * 1024;

/// A part of a message's presented text and, for a typed one, its native text and where in that the typed bytes stand.
pub(crate) type Part<T> = (String, Option<(T, std::ops::Range<usize>)>);

/// The byte ranges the user's words take in the text the chunk builder presents for a message:
/// the parts joined by `" / "`, each as `escape_native` leaves it. A part is its text and, for
/// a block of typed text, the native text its ranges are read from ([`presented_prose`]) and where in
/// it the typed bytes stand: the whole text, or its start as far as the typed line where an adapter
/// marks the block, which is judged as if nothing stood behind it. They begin behind a file that Pi
/// puts ahead of them where the presented text has a mark in the file, which `native` lacks: the
/// native text is then laid along the end of the part, where the two are the same. A message with another role
/// than `user`, or with a reserved id, has no such range. The id is read so of every harness: in doubt a text has none.
pub(crate) fn user_text_ranges(
    role: &str,
    mid: &str,
    parts: &[Part<impl AsRef<str>>],
) -> Vec<std::ops::Range<usize>> {
    if role != "user" || crate::codec::pi::is_reserved_id(mid) {
        return Vec::new();
    }
    let mut ranges = Vec::new();
    let mut start = 0;
    for (text, source) in parts {
        let escaped = crate::history_summarizer_chunk::escape_native(text);
        let shown = escaped.as_deref().unwrap_or(text);
        let end = start + shown.len();
        // Typed whole, the part's text is this block already cleaned and normalized.
        if let Some((native, typed)) = source
            .as_ref()
            .map(|(native, typed)| (native.as_ref(), typed.clone()))
            && let typed_bytes = typed.end
            && typed_bytes <= MAX_USER_PROSE_BYTES
            && (if typed_bytes == native.len() {
                is_user_written(text)
            } else {
                is_user_written(&normalize_text(&clean_user_text_cow(
                    &native[..typed_bytes],
                )))
            })
        {
            let plain = normalize_text(&clean_user_text_cow(native));
            let plain = crate::history_summarizer_chunk::escape_native(&plain).unwrap_or(plain);
            // A typed line stands ahead of such a mark, where the two are the same as well.
            let line = normalize_text(&clean_user_text_cow(&native[..typed.end]));
            let line = crate::history_summarizer_chunk::escape_native(&line).unwrap_or(line);
            let is_ahead = typed.end < native.len() && shown.starts_with(&line);
            if typed.start > 0 || plain == shown || is_ahead {
                let from = [start, end.saturating_sub(plain.len())][usize::from(typed.start > 0)];
                ranges.extend(presented_prose(native, typed, from..from + plain.len()));
            }
        }
        start = end + " / ".len();
    }
    ranges
}

/// Where the user's prose in the `typed` bytes of `native`, read from its first byte on
/// ([`crate::memory_capture::Prose::user_prose`]) stands in `part`, the presented bytes that
/// [`clean_user_text`], [`normalize_text`] and the marker escape leave of `native`. One pass drops
/// what they drop, a marker as it stands once the reminders are out. What a plugin's notice holds is counted and in no
/// range ([`injected_notice_ranges`]).
/// Were its count of the bytes another than theirs, the text would have no range.
fn presented_prose(
    native: &str,
    typed: std::ops::Range<usize>,
    part: std::ops::Range<usize>,
) -> Vec<std::ops::Range<usize>> {
    use crate::history_summarizer_chunk::{ALIAS_CLOSE, ALIAS_ESCAPE, ALIAS_OPEN};
    let prose = crate::memory_capture::Prose::of(&native[..typed.end]);
    let mut prose = prose.user_prose().peekable();
    let mut notices = injected_notice_ranges(&native[..typed.end])
        .into_iter()
        .peekable();
    let mut reminders = reminder_ranges(native).into_iter().peekable();
    let text = replaced_reminders(native, "");
    let mut ranges: Vec<std::ops::Range<usize>> = Vec::new();
    let (mut end, mut spaced, mut kept_from) = (part.start, false, 0);
    let (mut text_at, mut marker_to) = (0, 0);
    for (at, ch) in native.char_indices() {
        if let Some(reminder) = reminders.next_if(|reminder| reminder.start == at) {
            kept_from = reminder.end;
        }
        if at < kept_from {
            continue;
        }
        if text_at >= marker_to && text[text_at..].starts_with(OMO_INTERNAL_INITIATOR_MARKER) {
            marker_to = text_at + OMO_INTERNAL_INITIATOR_MARKER.len();
        }
        text_at += ch.len_utf8();
        if text_at <= marker_to {
            continue;
        }
        if ch.is_whitespace() {
            spaced = end > part.start;
            continue;
        }
        let (before, start) = (end, end + usize::from(std::mem::take(&mut spaced)));
        let width = match ch {
            ALIAS_OPEN | ALIAS_CLOSE => ALIAS_ESCAPE.len(),
            _ => ch.len_utf8(),
        };
        end = start + width;
        while prose.next_if(|&(_, last)| last <= at).is_some() {}
        while notices.next_if(|notice| notice.end <= at).is_some() {}
        let is_noticed = notices.peek().is_some_and(|notice| notice.start <= at);
        if !is_noticed && at >= typed.start && prose.peek().is_some_and(|&(first, _)| first <= at) {
            match ranges.last_mut().filter(|range| range.end == before) {
                Some(range) => range.end = end,
                None => ranges.push(start..end),
            }
        }
    }
    if end == part.end { ranges } else { Vec::new() }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::{
        MAX_COMMITS_PER_BLOCK, OMO_INTERNAL_INITIATOR_MARKER, clean_user_text,
        holds_injected_block, injected_notice_ranges, is_user_written, merge_commit_hashes,
        normalize_text, replaced_reminders, user_text_ranges,
    };
    use crate::history_summarizer_chunk::escape_native;

    #[test]
    fn an_older_message_loses_a_whole_reminder_and_nothing_else() {
        const REMINDER: &str = "<system-reminder>x</system-reminder>";
        for whole in [
            "Use tabs.",
            // No other text of a plugin goes.
            "[SYSTEM DIRECTIVE: OH-MY-OPENCODE - TODO]\nGo on.\n\nUse tabs.",
            "[EDIT ERROR - IMMEDIATE ACTION REQUIRED]\nAgain.\n\nUse tabs.",
            "Unstable background agent appears idle too. Use tabs.",
            "Go on.\n<!-- OMO_INTERNAL_INITIATOR -->",
            // A reminder that somebody writes about.
            "What do <system-reminder> and </system-reminder> do?",
            &*format!("{REMINDER} is what I see."),
            &*format!("I see {REMINDER}"),
            &*format!("  {REMINDER}\nUse tabs."),
            // A fence, closed or not, and a line that opens like a tag, wherever it stands.
            &*format!("{REMINDER}\n\n```\nx\n```\nUse tabs."),
            &*format!("{REMINDER}\n\n- ```\nUse tabs."),
            &*format!("{REMINDER}\n\n~~~\nUse tabs."),
            &*format!("{REMINDER}\n<log>\nport 4321\n</log>\nUse tabs."),
            &*format!("{REMINDER}\n\n  <build-step />\nUse tabs."),
            &*format!("{REMINDER}\n\n<a title=\"x > y\">\nUse tabs."),
            &*format!("{REMINDER}\n\n<system-reminder source=\"fixture\">\nUse tabs."),
            "<log>\n<system-reminder>\n</log>\nUse tabs.\n<log>\n</system-reminder>\n</log>",
            // A byte order mark hides neither of the two, and the name of a file from neither side.
            &*format!("\u{FEFF}[/work/notes.txt]\n\n{REMINDER}\nRead these notes."),
            &*format!("[/work/notes.txt]\u{FEFF}\n\n{REMINDER}\nRead these notes."),
            &*format!("{REMINDER}\n\u{FEFF}<notes>\nUse tabs.\n\u{FEFF}</notes>"),
            // The tags do not come in plain pairs.
            &*format!("<system-reminder> is what I see.\n\n{REMINDER}"),
            &*format!("{REMINDER}\n\nWhat does </system-reminder> do?"),
            &*format!("<system-reminder>\na\n{REMINDER}\nb\n</system-reminder>\nUse tabs."),
            "<system-reminder>\na <SYSTEM-REMINDER> b\n</system-reminder>\nUse tabs.",
            "<SYSTEM-REMINDER>\na\n</SYSTEM-REMINDER>\n<system-reminder>",
            // Only their count says so, and only their order.
            &*format!("{REMINDER}\n\n<system-reminder>\nUse tabs."),
            "<system-reminder>\n<system-reminder>\na\n</system-reminder>\n</system-reminder>\nUse tabs.",
            // An editor names its file so, whatever stands in the name.
            &*format!("[/repo/[CI] Output.log]\n\n{REMINDER}\nPort 4321."),
        ] {
            assert_eq!(super::without_whole_reminders(whole), None, "{whole}");
        }
        for (text, later) in [
            (&*format!("{REMINDER}\n\nUse tabs."), "Use tabs."),
            (&*format!("Use tabs.\r\n\r\n{REMINDER}\r\n"), "Use tabs."),
            (
                &*format!("Use tabs.\n{REMINDER} \r\nGo on."),
                "Use tabs.\nGo on.",
            ),
            (
                "Use tabs.\n\n<system-reminder>\na\n\nb\n</system-reminder>",
                "Use tabs.",
            ),
            (
                &*format!("{REMINDER}\n{REMINDER}\n\nUse tabs."),
                "Use tabs.",
            ),
            // Each line that stays has the blanks that it had.
            (
                &*format!("\n    if ready:  \n        run()  \n \n{REMINDER}"),
                "    if ready:  \n        run()  ",
            ),
            // Only the first of the two begins a line.
            (
                &*format!("{REMINDER}\n\nI see <system-reminder>\nUse tabs.\n</system-reminder>"),
                "I see <system-reminder>\nUse tabs.\n</system-reminder>",
            ),
            (REMINDER, ""),
        ] {
            let cut = super::without_whole_reminders(text);
            assert_eq!(cut.as_deref(), Some(later), "{text}");
        }
        // Too long by its reminder alone.
        let words = "word ".repeat(memory_store::MAX_DURABLE_TEXT_BYTES / 5 + 1);
        let long = format!("<system-reminder>{words}</system-reminder>\n\nUse tabs.");
        assert_eq!(super::without_whole_reminders(&long), None);
    }

    /// The plugin's test of `removeInjectedBlocks` reads its own copy of the fixture.
    #[test]
    fn a_block_is_found_exactly_where_the_plugin_takes_one_out() {
        let read = |text| serde_json::from_str::<serde_json::Value>(text).unwrap();
        let fixture = read(include_str!("../tests/fixtures/injected-blocks.json"));
        // Parsed, as the plugin's test compares them, so both tests refuse the same edits.
        let plugin = read(include_str!(
            "../../../packages/opencode-plugin/src/shared/__fixtures__/injected-blocks.json"
        ));
        assert_eq!(fixture, plugin);
        for case in fixture["cases"].as_array().unwrap() {
            assert_eq!(
                holds_injected_block(case["text"].as_str().unwrap()),
                case["kept"] != case["text"],
                "{}",
                case["name"]
            );
        }
    }

    /// Reminders and white space aside, the ranges are what the plugin takes out, but of a text with the initiator's
    /// comment.
    #[test]
    fn a_notice_ends_where_the_plugin_ends_it() {
        let fixture: serde_json::Value =
            serde_json::from_str(include_str!("../tests/fixtures/injected-blocks.json")).unwrap();
        let words = |text: &str| -> Vec<String> {
            let text = replaced_reminders(text, " ");
            text.split_whitespace().map(String::from).collect()
        };
        let mut notices = 0;
        for case in fixture["cases"].as_array().unwrap() {
            let text = case["text"].as_str().unwrap();
            if text.contains(OMO_INTERNAL_INITIATOR_MARKER) {
                continue;
            }
            let ranges = injected_notice_ranges(text);
            notices += ranges.len();
            let mut kept = text.to_owned();
            for range in ranges.into_iter().rev() {
                kept.replace_range(range, "\n");
            }
            assert_eq!(
                words(&kept),
                words(case["kept"].as_str().unwrap()),
                "{}",
                case["name"]
            );
        }
        assert!(notices > 4);
    }

    fn hashes(prefix: &str, count: usize) -> Vec<String> {
        (0..count).map(|i| format!("{prefix}{i}")).collect()
    }

    #[test]
    fn merge_commit_hashes_caps_at_max_without_truncating_existing() {
        // (existing.len(), new hashes, expected merged vector)
        let cases: [(usize, Vec<&str>, Vec<&str>); 10] = [
            (4, vec![], vec!["e0", "e1", "e2", "e3"]),
            (4, vec!["n0"], vec!["e0", "e1", "e2", "e3", "n0"]),
            (4, vec!["n0", "n1"], vec!["e0", "e1", "e2", "e3", "n0"]),
            (4, vec!["e0", "n0"], vec!["e0", "e1", "e2", "e3", "n0"]),
            (5, vec![], vec!["e0", "e1", "e2", "e3", "e4"]),
            (5, vec!["n0"], vec!["e0", "e1", "e2", "e3", "e4"]),
            (5, vec!["e0", "n0"], vec!["e0", "e1", "e2", "e3", "e4"]),
            (6, vec![], vec!["e0", "e1", "e2", "e3", "e4", "e5"]),
            (6, vec!["n0"], vec!["e0", "e1", "e2", "e3", "e4", "e5"]),
            (
                6,
                vec!["e5", "n0"],
                vec!["e0", "e1", "e2", "e3", "e4", "e5"],
            ),
        ];
        for (existing_len, next, expected) in cases {
            let existing = hashes("e", existing_len);
            let next: Vec<String> = next.into_iter().map(str::to_string).collect();
            let merged = merge_commit_hashes(&existing, &next);
            assert_eq!(merged, expected, "existing={existing_len} next={next:?}");
            if existing_len <= MAX_COMMITS_PER_BLOCK {
                assert!(merged.len() <= MAX_COMMITS_PER_BLOCK);
            }
        }
    }

    /// The presented text each range of a user message's second part holds, behind an attachment.
    fn user_words(native: &str) -> Vec<String> {
        let text = normalize_text(&clean_user_text(native));
        let presented = escape_native(&text).unwrap_or_else(|| text.clone());
        let presented = format!("file / {presented}");
        let part = (text, Some((native, 0..native.len())));
        user_text_ranges("user", "m", &[("file".into(), None), part])
            .into_iter()
            .map(|range| presented[range].to_owned())
            .collect()
    }

    /// Each shape that withholds words the user typed, beside a control the layout reads as
    /// prose. A fence or an opening tag line that nothing closes and an unreadable line withhold
    /// the rest of the block as well.
    #[test]
    fn the_users_words_are_the_prose_outside_the_layouts_filled_runs() {
        let cases: [(&str, &[&str]); 44] = [
            ("Lift it.\n```\nlift\n```\nGo on.", &["Lift it.", "Go on."]),
            ("Lift it.\n```\nlift\nGo on.", &["Lift it."]),
            ("Lift `it`.\nGo on.", &["Lift `it`. Go on."]),
            ("Lift it.\n<n>\nlift\n</n>\nGo on.", &["Lift it.", "Go on."]),
            ("Lift it.\nlift\n</n>\nGo on.", &["Lift it. lift", "Go on."]),
            ("Lift it.\n<n>\nlift\nGo on.", &["Lift it."]),
            ("Lift it.\nn >\nlift\nGo on.", &["Lift it. n > lift Go on."]),
            ("Lift it.\n<n>lift</n>\nGo on.", &["Lift it.", "Go on."]),
            (
                "Lift it.\nSo <n>lift</n>\nGo on.",
                &["Lift it. So <n>lift</n> Go on."],
            ),
            ("Lift it.\nli\rft\nGo on.", &["Lift it."]),
            ("Lift it.\nlift\r\nGo on.", &["Lift it. lift Go on."]),
            // A line of other text whose later `<` opens a pair keeps the text ahead of it.
            (
                "Lift it, see <n a>\ny\n</n>\nGo on.",
                &["Lift it, see", "Go on."],
            ),
            // A pair runs to the last line that closes its name, so words between two pairs of
            // one name lie inside it.
            ("<n>\ny\n</n>\nLift it.\n<n>\ny\n</n>\nGo on.", &["Go on."]),
            // A reminder the cleaning removes is a tag pair to the layout, or an opening tag
            // line that nothing closes.
            (
                "Lift it.\n<system-reminder>\ny\n</system-reminder>\nlift\n<system-reminder>\ny\n</system-reminder>\nGo on.",
                &["Lift it.", "Go on."],
            ),
            (
                "Lift it.\n<system-reminder>\ny</system-reminder>\nGo on.",
                &["Lift it."],
            ),
            // A reminder goes with those inside of it, in one line or in many, and the words beside it are the user's.
            (
                "<system-reminder>a <system-reminder>b</system-reminder> lift it</system-reminder>\nUse tabs.",
                &["Use tabs."],
            ),
            (
                "Go on.\n<system-reminder>\na\n<System-Reminder>\nb\n</System-Reminder>\nlift it\n</system-reminder>\nUse tabs.",
                &["Go on. Use tabs."],
            ),
            // One inside that nothing closes ends the reminder at the first closing tag, and a closing tag too many
            // leaves nothing to the user.
            (
                "<system-reminder>a <system-reminder> b</system-reminder>\nUse tabs.",
                &["Use tabs."],
            ),
            (
                "<system-reminder>a</system-reminder> lift it</system-reminder>\nUse tabs.",
                &[],
            ),
            // A statement rule of capture withholds none of these: a list item, a lead-in line
            // and the line behind it, part of a sentence.
            ("Do this:\n- lift it", &["Do this: - lift it"]),
            // The ranges hold through what cleaning drops, white space of more than one byte, and
            // the escaped brackets.
            (
                "\u{3000}\u{ab}a\u{bb}<system-reminder>x <!-- OMO_INTERNAL_INITIATOR --></system-reminder>b\u{3000}\n<n>\ny\n</n>\n c ",
                &["\"a\"b", "c"],
            ),
            (
                "a <!-- OMO_INTERNAL_INITIATOR -->b\n```\ny\n```\nc",
                &["a b", "c"],
            ),
            // A notice that a plugin put behind the user's words, up to the blank line that ends it, and a directive with
            // its list.
            (
                "Go on.\n\n[task CALL FAILED] lift it\nwith its body\n\nUse tabs.",
                &["Go on.", "Use tabs."],
            ),
            (
                "Go on.\r\n \t[Category+Skill Reminder] lift it\r\n \t\r\nUse tabs.",
                &["Go on.", "Use tabs."],
            ),
            (
                "Go on.\n[SYSTEM DIRECTIVE: X]\n\n- lift it\n\nUse tabs.",
                &["Go on.", "Use tabs."],
            ),
            ("Go on.\n[SYSTEM DIRECTIVE: lift it", &["Go on."]),
            // Bold text behind a directive is no list of it.
            (
                "Go on.\n[SYSTEM DIRECTIVE: X]\n\n* lift it\n\n**Lift it** now.",
                &["Go on.", "**Lift it** now."],
            ),
            // A marker in what the user pasted opens no notice, and one behind the paste does.
            (
                "See:\n```\n[task CALL FAILED] retry\n```\nLift it.",
                &["See:", "Lift it."],
            ),
            (
                "<log>\n[SYSTEM DIRECTIVE: X]\n</log>\n\n- Lift it.",
                &["- Lift it."],
            ),
            (
                "<log>\n<log>\n[task CALL FAILED] a\n</log>\n[task CALL FAILED] b\n</log>\nLift it.",
                &["Lift it."],
            ),
            // One that a plugin pasted does all the same: in a notice, in one behind another of its form, and behind a
            // blank line of its fence.
            (
                "[Category+Skill Reminder] y\n```\n[SYSTEM DIRECTIVE: X]\n```\n\n- lift it",
                &[],
            ),
            (
                "Fix it.\n[task CALL FAILED] y\n<n>\na\n</n>\n\n[task CALL FAILED] y\n<n>\nb\n</n>\nlift it",
                &["Fix it."],
            ),
            (
                "Fix it.\n[task CALL FAILED] y\n```\na\n\n[Category+Skill Reminder] y\n```\nlift it",
                &["Fix it."],
            ),
            // Nor is it hidden by what the user left open or named in a sentence, or by a reminder's fence.
            (
                "What does <n> do?\n[task CALL FAILED] y\n<n>\na\n</n>\nlift it",
                &["What does"],
            ),
            (
                "Fix it.\n<system-reminder>The file:\n```\nx\n</system-reminder>\n[task CALL FAILED] y\n```\na\n```\nlift it",
                &["Fix it."],
            ),
            (
                "See:\n```\nlog\n\n[task CALL FAILED] y\n```\na\n```\nlift it",
                &["See:"],
            ),
            (
                "See:\n<n>\nlog\n\n[task CALL FAILED] y\n<n>\na\n</n>\nlift it",
                &["See:"],
            ),
            (
                "```\nlog\n```\n[task CALL FAILED] lift it\n\nUse tabs.",
                &["Use tabs."],
            ),
            // The initiator's comment is no notice: the words beside it are the user's here.
            (
                "Go on.\n<!-- OMO_INTERNAL_INITIATOR --> Lift it.",
                &["Go on. Lift it."],
            ),
            // Of a sentence that quotes a marker nothing is left out, and a notice inside of a reminder goes with it.
            (
                "When you see [task CALL FAILED in the log, lift it.",
                &["When you see [task CALL FAILED in the log, lift it."],
            ),
            (
                "<system-reminder>\n[Category+Skill Reminder] y\n</system-reminder>\nLift it.",
                &["Lift it."],
            ),
            (
                "<system-reminder>x\n[Category+Skill Reminder] y</system-reminder>\nLift it.",
                &["Lift it."],
            ),
            (
                "<system-reminder>x</system-reminder>\n[task CALL FAILED] lift it\n\nUse tabs.",
                &["Use tabs."],
            ),
            // A removed reminder joins the halves of a marker, which the cleaning then removes.
            (
                "a <!-- OMO_INTERNAL<system-reminder>x</system-reminder>_INITIATOR --> b",
                &["a b"],
            ),
        ];
        for (native, expected) in cases {
            assert_eq!(user_words(native), expected, "{native:?}");
        }
        // Of three equal words the ranges name the two the user wrote as prose.
        let native = "lift\n<n>\nlift\n</n>\nlift";
        let part = (
            "lift <n> lift </n> lift".to_owned(),
            Some((native, 0..native.len())),
        );
        assert_eq!(user_text_ranges("user", "m", &[part]), [0..4, 19..23]);
        // A presented text of another length than the pass counts has no range.
        // Nor has one that ends as its native text does, as the size that stands for a withheld answer can.
        let as_long = "x".repeat(24) + "27]";
        for (shown, native) in [
            ("lift it", "lift"),
            ("[answer withheld; bytes=2]", "2]"),
            ("[answer withheld; bytes=27]", &as_long),
        ] {
            let part = (shown.to_owned(), Some((native, 0..native.len())));
            assert!(user_text_ranges("user", "m", &[part]).is_empty());
        }
    }

    /// Behind a typed line the count of the presented bytes goes on over all the cleaning drops and
    /// escapes, and no word there is in a range.
    #[test]
    fn a_typed_line_keeps_its_range_ahead_of_text_the_cleaning_changes() {
        for (typed, behind, expected) in [
            (
                "Lift it.",
                "\n\n<system-reminder>x</system-reminder> lift",
                0..8,
            ),
            ("Lift it.", "<!-- OMO_INTERNAL_INITIATOR --> lift", 0..8),
            // A reminder the line itself closes is cleaned from it ahead of the judgment.
            (
                "Lift it.\n<system-reminder>\nx\n</system-reminder>",
                "\n\nlift",
                0..8,
            ),
            ("Lift \u{ab}it\u{bb}", "\n\n\u{ab}lift\u{bb}", 0..9),
        ] {
            let native = format!("{typed}{behind}");
            let text = normalize_text(&clean_user_text(&native));
            let part = (text, Some((&*native, 0..typed.len())));
            assert_eq!(
                user_text_ranges("user", "m", &[part]),
                vec![expected],
                "{native:?}"
            );
        }
    }

    /// The layout's scratch grows with the lines of a block, so a block over the bound is not
    /// parsed, and a lift typed in it retires nothing. The bound counts what was typed, so a typed
    /// line keeps its range ahead of a longer text.
    #[test]
    fn a_block_over_the_native_text_bound_has_no_range() {
        let lift = |bytes: usize| format!("Lift it.{}", "\n".repeat(bytes - "Lift it.".len()));
        let parses = || crate::memory_capture::PROSE_PARSES.with(std::cell::Cell::get);
        let before = parses();
        assert_eq!(user_words(&lift(1024 * 1024)), ["Lift it."]);
        assert!(user_words(&lift(1024 * 1024 + 1)).is_empty());
        assert_eq!(parses() - before, 1);
        let over = lift(1024 * 1024 + 1);
        let part = ("Lift it.".to_owned(), Some((&*over, 0.."Lift it.".len())));
        assert_eq!(user_text_ranges("user", "m", &[part]), vec![0..8]);
        let (long, parsed) = (lift(1024 * 1024 + 2), parses());
        let part = ("Lift it.".to_owned(), Some((&*long, 0..1024 * 1024 + 1)));
        assert!(user_text_ranges("user", "m", &[part]).is_empty());
        assert_eq!(parses(), parsed);
    }

    proptest! {
        /// The ranges of a message built from known pieces hold every word of its prose in order
        /// and none of a filled run, whatever white space, reminders and brackets stand between.
        #[test]
        fn the_ranges_hold_each_word_of_the_prose_and_no_other(
            pieces in proptest::collection::vec((0usize..8, 0usize..4), 0..24),
        ) {
            let (mut native, mut prose) = (String::new(), String::new());
            for (at, (piece, space)) in pieces.into_iter().enumerate() {
                let space = ["", " ", "\u{3000}\t", "\n \n"][space];
                native.push_str(space);
                native.push_str(&match piece {
                    0 => format!("```\nset{at}\n```"),
                    1 => format!("<n{at}>\nset{at}\n</n{at}>"),
                    2 => format!("<n>set{at}</n>"),
                    3 => format!("<system-reminder>set{at}</system-reminder>"),
                    4 => format!("\u{ab}said{at}\u{bb}"),
                    6 => format!("\n[Category+Skill Reminder] set{at}\n"),
                    7 => format!("```\n[task CALL FAILED] set{at}\n```"),
                    _ => format!("said{at} \u{e9}<!-- OMO_INTERNAL_INITIATOR -->"),
                });
                native.push('\n');
                match piece {
                    4 => prose.push_str(&format!("\"said{at}\" ")),
                    5 => prose.push_str(&format!("said{at} \u{e9} ")),
                    _ => {}
                }
            }
            prop_assert_eq!(user_words(&native).join(" "), prose.trim_end(), "{:?}", native);
        }
    }

    #[test]
    fn system_reminders_are_removed_whatever_the_tag_case_and_body() {
        for text in [
            "a<system-reminder>x</system-reminder>b",
            "a<SYSTEM-REMINDER>x\n\ny</System-Reminder>b",
            "a<\u{17f}y\u{17f}tem-reminder>x</system-reminder>b",
            "a<system-reminder></system-reminder>b",
            "a<system-reminder>\u{1F600} <system-reminder></system-reminder>b",
            "a<system-reminder>x <SYSTEM-REMINDER>y</SYSTEM-REMINDER> z</system-reminder>b",
            "a<system-reminder><system-reminder>x</system-reminder><system-reminder>y</system-reminder></system-reminder>b",
        ] {
            assert_eq!(clean_user_text(text), "ab", "{text:?}");
        }
        assert_eq!(
            clean_user_text("a<system-reminder>unterminated b"),
            "a<system-reminder>unterminated b"
        );
    }

    /// Each opening tag looks once for its closing tag, whether it has one of its own or not.
    #[test]
    fn many_reminders_that_nothing_closes_are_read_in_one_pass() {
        let unclosed = "<system-reminder><system-reminder></system-reminder>".repeat(20_000);
        let started = std::time::Instant::now();
        assert_eq!(clean_user_text(&format!("a{unclosed}b")), "ab");
        assert!(started.elapsed() < std::time::Duration::from_secs(5));
    }

    #[test]
    fn text_that_keeps_a_reminder_tag_through_cleaning_is_not_user_written() {
        let written = |text: &str| is_user_written(&clean_user_text(text));
        for text in [
            "<system-reminder>x</system-reminder>y</system-reminder>",
            "a<SYSTEM-REMINDER>unterminated b",
            "a</\u{17f}ystem-reminder>b",
            "[SYSTEM DIRECTIVE: EIDNARA] a",
        ] {
            assert!(!written(text), "{text:?}");
        }
        for text in [
            "a<system-reminder>x</system-reminder>b",
            "a<system-reminder><system-reminder>x</system-reminder>y</system-reminder>b",
            "a < b </ c>",
            "<system-reminders>",
        ] {
            assert!(written(text), "{text:?}");
        }
    }
}
