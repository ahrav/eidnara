//! A user often reports something by pasting it: a sentence of their own,
//! such as "The staging import stopped again after the schema change, this
//! is what the worker printed:", and under it the log, the payload, or the
//! command output. The extractor keeps durable project facts, so it returns
//! no memory for such a message or quotes one line of the block, and a later
//! session that searches for what the sentence names finds nothing to read.
//! Each fenced block of a user message that follows a paragraph of the
//! message therefore becomes one memory: the message's own text from that
//! paragraph through the block, or, for a block too long to store whole,
//! through the last of its lines that fits, so one search result holds the
//! user's words about the block and the pasted lines.
//!
//! Such a memory is kept for explicit search and reaches no automatic
//! surface. Its text is a stretch of a user message, and the block in it is
//! text the user passes on, so its label, [`LABEL`], names where the text
//! comes from and not who states it, and it carries [`Speaker::Other`] and
//! [`Lifetime::Status`]: it is admitted as labeled inference like any
//! quotation the extractor attributes to another source. Its category,
//! [`CATEGORY`], is none the extractor may name, none the `<project-memory>`
//! block renders, and none capture offers to a later extraction as an
//! existing memory.
//!
//! No model is asked about these memories. The message goes through the
//! ordinary extraction call for the extractor's own memories, and the
//! memories that call returns do not decide these, so nothing judges what
//! the copied text says: a request in the message not to keep it does not
//! stop them. The text is the redacted source text the capture job holds.
//! A stored memory is a fact of its project like any captured memory:
//! deleting its session leaves it, and it has no retention deadline.
//!
//! The blocks are found by a line grammar of this module's own, not by a
//! Markdown parser: a fence line counts only at the start of a line, and a
//! message with a line this grammar cannot place stores nothing. It stores
//! less than a Markdown reader would call a fenced block.

use crate::memory_capture::{
    CapturedMemory, Lifetime, Speaker, fence_opener, is_indented_code, is_list_item,
};

/// The category of a memory that holds a pasted block with the paragraph
/// before it.
pub(in crate::memory_capture) const CATEGORY: &str = "PASTED_TEXT";

/// The label a pasted block's stored text opens with. The attribution
/// labels of capture's other memories name a writer, and the paths that
/// approve, link, and replace statements read them; this label names the
/// message the text was taken from and matches none of them.
const LABEL: &str = "From a user message";

/// The line that stands for the lines left out of a block that was cut to
/// fit.
const OMISSION_MARK: &str = "…";

/// The memories one message's pasted blocks become. A report pastes one
/// block, or a few: a command and its output, a request and its response.
/// A message of many snippets, such as a review that quotes code under each
/// remark, stores four.
const MAX_PASTED_BLOCKS: usize = 4;

/// The bytes one field of a search result shows. The search tool renders a
/// memory's stored text and, after a line feed, its rationale as one field
/// cut at this length (`MAX_RENDER_FIELD_BYTES` of the search tool). The
/// stored text comes first, so one of at most this length, label included,
/// is shown whole through its closing fence, and what the field shows of
/// the rationale stands after the closed block.
const SEARCH_FIELD_BYTES: usize = 1024;

/// The bytes of a memory's text after its label.
const MAX_TEXT_BYTES: usize = SEARCH_FIELD_BYTES - LABEL.len() - ": ".len();

/// One line of a message: the offset of its first byte and its text
/// without its ending, a line feed and the carriage return before one.
struct SourceLine<'a> {
    start: usize,
    text: &'a str,
}

impl SourceLine<'_> {
    fn is_blank(&self) -> bool {
        self.text.trim().is_empty()
    }

    /// The offset after the line's last byte before its ending.
    fn end(&self) -> usize {
        self.start + self.text.len()
    }
}

/// The lines of `source`, or `None` when it holds a carriage return that no
/// line feed follows: such a byte ends a line for some readers of the text
/// and not for this one.
fn source_lines(source: &str) -> Option<Vec<SourceLine<'_>>> {
    let mut offset = 0;
    source
        .split_inclusive('\n')
        .map(|raw| {
            let start = offset;
            offset += raw.len();
            let text = raw
                .strip_suffix('\n')
                .map_or(raw, |line| line.strip_suffix('\r').unwrap_or(line));
            (!text.contains('\r')).then_some(SourceLine { start, text })
        })
        .collect()
}

/// The fence a line opens: the run of three or more backticks or tildes it
/// starts with, then any info string, which after a run of backticks holds
/// no backtick.
fn opens<'a>(line: &SourceLine<'a>) -> Option<&'a str> {
    let run = fence_opener(line.text)?;
    (!run.starts_with('`') || !line.text[run.len()..].contains('`')).then_some(run)
}

/// Whether `text` closes the block the run `opener` opened: it starts with
/// a run of the same character, at least as long, with only spaces and tabs
/// after it.
fn closes(text: &str, opener: &str) -> bool {
    fence_opener(text).is_some_and(|run| {
        run.as_bytes()[0] == opener.as_bytes()[0]
            && run.len() >= opener.len()
            && text[run.len()..]
                .bytes()
                .all(|byte| matches!(byte, b' ' | b'\t'))
    })
}

/// One memory for each paste of `source` that stores text, in message order, up to
/// [`MAX_PASTED_BLOCKS`] memories: a paste that stores nothing takes no place among them.
/// `source` is a whole message of the user as the capture queue holds it, which is redacted.
/// A paste is a fenced block ([`stored_text`]) or a run of machine output outside every block
/// ([`machine_runs`], [`stored_run`]).
///
/// A fenced block opens at a line that starts with a run of three or more
/// backticks or tildes and closes at the next line that starts with a run
/// of the same character, at least as long, with only spaces and tabs
/// after it. A fence line counts only at the start of its line, so it
/// stands in no list item, block quote, or indented code.
///
/// A message stores nothing when this grammar cannot place one of its
/// lines, wherever in the message the line stands:
///
/// - a block that never closes: where it ends is unknown;
/// - a carriage return that no line feed follows ([`source_lines`]);
/// - a line that whitespace opens and that, without that whitespace, would
///   be a fence line where it stands: outside every block, a line a run of
///   three backticks or tildes follows the whitespace of, and inside a
///   block, a line that would close the block. This grammar does not count
///   such a line and another reader may. Any other indented line of a
///   block is a line of the paste, such as the line of tildes and carets
///   under a line of a Python traceback, and so is such a line of a run of
///   machine output outside every block when it is indented as code and
///   holds carets and tildes alone, which no reader takes for a fence;
/// - a line outside every block whose first character after any whitespace
///   is `<`: a tag, a comment, or other markup, or a placeholder the
///   queue's redaction wrote where a secret began the line, such as
///   `<JWT_REDACTED>`. Tag lines delimit material the message passes on,
///   such as a skill's or a prompt template's text, where the sentence
///   above a fence is that material's and not the user's report of the
///   block, and this reader does not decide where such material ends.
pub(super) fn memories(source: &str) -> Vec<CapturedMemory> {
    let Some(lines) = source_lines(source) else {
        return Vec::new();
    };
    // The fenced blocks: the opening line's index, its run, and the closing line's index.
    let mut blocks: Vec<(usize, &str, usize)> = Vec::new();
    // The block that is open: its opening line and the run of that line.
    let mut open = None;
    // The lines outside every block that whitespace opens and a fence run follows.
    let mut fence_like = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let text = line.text.trim_start();
        let indented = text.len() < line.text.len();
        match open {
            Some((_, opener)) if indented && closes(text, opener) => return Vec::new(),
            Some((opening, opener)) if closes(line.text, opener) => {
                blocks.push((opening, opener, index));
                open = None;
            }
            Some(_) => {}
            None if indented && fence_opener(text).is_some() => fence_like.push(index),
            None if text.starts_with('<') => return Vec::new(),
            None => open = opens(line).map(|opener| (index, opener)),
        }
    }
    if open.is_some() {
        return Vec::new();
    }
    let runs = machine_runs(&lines, &blocks);
    // Such a line stores nothing for the message, as another reader may take it for a fence,
    // unless it is the line of carets and tildes under a printed line of a run, indented as
    // code, which no reader takes for one.
    if fence_like.iter().any(|&index| {
        let text = lines[index].text;
        !(runs
            .iter()
            .any(|&(first, last)| (first..=last).contains(&index))
            && is_indented_code(text)
            && is_caret_line(text))
    }) {
        return Vec::new();
    }
    let mut pastes: Vec<Paste<'_>> = blocks
        .iter()
        .map(|&(opening, opener, closing)| Paste::Fenced {
            opening,
            opener,
            closing,
        })
        .collect();
    pastes.extend(
        runs.into_iter()
            .map(|(first, last)| Paste::Run { first, last }),
    );
    pastes.sort_by_key(Paste::first);
    let mut memories = Vec::new();
    // The first line after the previous paste.
    let mut above = 0;
    for paste in pastes {
        if memories.len() == MAX_PASTED_BLOCKS {
            break;
        }
        let stored = match paste {
            Paste::Fenced {
                opening,
                opener,
                closing,
            } => stored_text(
                source,
                &lines[above..opening],
                &lines[opening + 1..closing],
                &lines[closing],
                opener,
            ),
            Paste::Run { first, last } => stored_run(
                source,
                &lines[above..first],
                &lines[first..=last],
                above == 0,
            ),
        };
        memories.extend(stored.map(|(quote, ending)| CapturedMemory {
            category: CATEGORY.into(),
            content: format!("{LABEL}: {quote}{ending}"),
            quote: quote.into(),
            replaces: None,
            also_replaces: Vec::new(),
            duplicate_of: None,
            contests: Vec::new(),
            lifetime: Some(Lifetime::Status),
            speaker: Some(Speaker::Other),
            stands_alone: false,
            lead: None,
        }));
        above = paste.last() + 1;
    }
    memories
}

/// One paste of a message, by the indexes of its lines.
#[derive(Clone, Copy)]
enum Paste<'a> {
    /// A fenced block: its opening fence line, that line's run, and its closing fence line.
    Fenced {
        opening: usize,
        opener: &'a str,
        closing: usize,
    },
    /// A run of machine output outside every block: its first and last lines.
    Run { first: usize, last: usize },
}

impl Paste<'_> {
    fn first(&self) -> usize {
        match *self {
            Paste::Fenced { opening, .. } => opening,
            Paste::Run { first, .. } => first,
        }
    }

    fn last(&self) -> usize {
        match *self {
            Paste::Fenced { closing, .. } => closing,
            Paste::Run { last, .. } => last,
        }
    }
}

/// A run's machine lines that store it: two, or one longer than [`LONE_LINE_CHARS`].
const RUN_MACHINE_LINES: usize = 2;

/// The characters a lone machine line holds beyond which it stores its run by itself.
const LONE_LINE_CHARS: usize = 80;

/// A log level as a program prints it.
const LEVEL: &str = "(TRACE|DEBUG|INFO|WARN|WARNING|ERROR|FATAL|CRITICAL)";

/// One set of line shapes, matched against the whole line as written.
fn compile(shapes: Vec<String>) -> regex::RegexSet {
    regex::RegexSet::new(shapes).expect("the machine-output shapes compile")
}

/// The prompts a program prints before what a person types: a shell's (with the user and the
/// host, a bare `$`, or PowerShell's), a debugger's (`(Pdb)`, `(gdb)`, `(lldb)`), and an
/// interpreter's (`>>>`). A line of one shows a typed command, not output.
fn prompt_shapes() -> &'static regex::RegexSet {
    static SET: std::sync::OnceLock<regex::RegexSet> = std::sync::OnceLock::new();
    SET.get_or_init(|| {
        compile(vec![
            r"^[\w.-]+@[\w.-]+(:\S*)?[$#] \S".into(),
            r"^\$ \S".into(),
            r"^PS [A-Za-z]:\\[^>]*> \S".into(),
            r"^\((Pdb|gdb|lldb)\) ".into(),
            r"^>>> \S".into(),
        ])
    })
}

/// The lines only a program writes: a Python traceback's header and frames, a Java exception
/// header and its cause, a Rust panic, a JavaScript or Java stack frame, a log level in
/// brackets, with a logger name, or after a timestamp, a `level=` field, a progress bar, and a
/// compiler's or npm's diagnostic with its file and line.
fn strong_shapes() -> &'static regex::RegexSet {
    static SET: std::sync::OnceLock<regex::RegexSet> = std::sync::OnceLock::new();
    SET.get_or_init(|| {
        compile(vec![
            r"^Traceback \(most recent call last\):".into(),
            r#"^\s+File ".+", line \d+"#.into(),
            r#"^Exception in thread ""#.into(),
            r"^Caused by: \S".into(),
            r"^thread '[^']*' panicked at ".into(),
            r"^\s+at \S.*(:\d+\)?|\(Native Method\)|\(Unknown Source\))$".into(),
            format!(r"^\[{LEVEL}\]"),
            format!(r"^{LEVEL}:[\w.]+:"),
            format!(r"^\[?\d{{4}}-\d{{2}}-\d{{2}}[T ][\d:.,]+Z?\]?\s+\[?{LEVEL}\b"),
            format!(r"^\[?\d{{2}}:\d{{2}}:\d{{2}}([.,]\d+)?\]?\s+\[?{LEVEL}\b"),
            r"^(\S+=\S+\s+)*(level|lvl|severity)=\w".into(),
            r"\d+(\.\d+)?(it/s|s/it)\]".into(),
            r"\d+%\|".into(),
            r"^[^\s:]+:\d+:\d+: (fatal )?(error|warning|note):".into(),
            r"^\s*--> [^\s:]+:\d+:\d+".into(),
            r"^npm (ERR!|WARN) ".into(),
        ])
    })
}

/// The lines a program prints that a person also writes, as a spec, a plan or a setting: an
/// exception's name and message, a bare `error:` or `warning:` line, a line that opens with a
/// timestamp, and a line of three or more `key=value` fields. Such a line counts toward a run
/// only beside a line of [`strong_shapes`] or a prompt with its output.
fn weak_shapes() -> &'static regex::RegexSet {
    static SET: std::sync::OnceLock<regex::RegexSet> = std::sync::OnceLock::new();
    SET.get_or_init(|| {
        compile(vec![
            r"^([A-Za-z_][\w.$]*)?(Error|Exception)(: .*)?$".into(),
            r"^(error|warning)(\[[A-Z]?\d+\])?: \S".into(),
            r"^\[?\d{4}-\d{2}-\d{2}[T ]\d{2}:\d{2}".into(),
            r"^\[?\d{2}:\d{2}:\d{2}([.,]\d+)?\]? \S".into(),
            r"^(\[?[\w.-]+\]?=\S+\s+){2,}[\w.-]+=\S+".into(),
        ])
    })
}

/// Whether `text`, a line as written, has a shape of printed output: a prompt, a strong shape
/// or a weak one.
fn is_machine_line(text: &str) -> bool {
    is_prompt_line(text) || strong_shapes().is_match(text) || weak_shapes().is_match(text)
}

/// Whether `text` opens with a prompt ([`prompt_shapes`]): the lines after it, to the next
/// blank line or the next sentence, are what the command printed.
fn is_prompt_line(text: &str) -> bool {
    prompt_shapes().is_match(text)
}

/// Whether `text` reads as a sentence: it opens with a capital letter and ends with `.`, `!` or
/// `?`. A line of a command's output after a prompt is seldom one, and a rule the user writes
/// after a transcript is.
fn is_sentence(text: &str) -> bool {
    let text = text.trim();
    text.chars().next().is_some_and(char::is_uppercase) && text.ends_with(['.', '!', '?'])
}

/// Whether `text` goes on a line above it that a program printed: it opens with whitespace,
/// as a traceback's source line does, or holds only carets and tildes, as the line under it.
fn continues_output(text: &str) -> bool {
    text.starts_with([' ', '\t']) || is_caret_line(text)
}

/// Whether `text` holds carets and tildes alone, with whitespace around them: the line a
/// traceback prints under the expression that failed.
fn is_caret_line(text: &str) -> bool {
    let marks = text.trim();
    !marks.is_empty() && marks.chars().all(|mark| matches!(mark, '^' | '~'))
}

/// Whether the lines of a run, `run`, show a program's output: one of them has a strong shape
/// ([`strong_shapes`]), or a prompt line is followed by a nonblank line that is no prompt, its
/// output. A blank line is not output, and a run of prompts alone is commands, typed or quoted.
/// A run of weak shapes alone may be a spec, a plan or a setting the user wrote.
fn shows_output(run: &[&str]) -> bool {
    run.iter().any(|text| strong_shapes().is_match(text))
        || run.iter().enumerate().any(|(index, text)| {
            is_prompt_line(text)
                && run[index + 1..]
                    .iter()
                    .any(|later| !later.trim().is_empty() && !is_prompt_line(later))
        })
}

/// The runs of machine output among the lines of a message outside every fenced block of
/// `blocks` (opening and closing indexes), by their first and last lines.
///
/// A run starts at a machine line ([`is_machine_line`]) and goes on through the lines after it
/// that are machine lines, that go on a printed line ([`continues_output`]), or that follow a
/// prompt line ([`is_prompt_line`]) in the same paragraph and are no sentence
/// ([`is_sentence`]), as the command's output is. A blank line joins the next paragraph to the
/// run only when that paragraph opens with a machine line. A run ends before the first other
/// line, a sentence the user writes after the output among them, and at a fence line. A run
/// stores text only when it shows a program's output ([`shows_output`]) and holds
/// [`RUN_MACHINE_LINES`] machine lines or one longer than [`LONE_LINE_CHARS`] characters, so
/// commands the user lists, a spec or a plan the user writes in printed shapes, and a single
/// line that only looks printed are left to ordinary capture.
fn machine_runs(lines: &[SourceLine<'_>], blocks: &[(usize, &str, usize)]) -> Vec<(usize, usize)> {
    let outside = |index: usize| {
        !blocks
            .iter()
            .any(|&(opening, _, closing)| (opening..=closing).contains(&index))
    };
    let mut runs = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        if !outside(index) || !is_machine_line(lines[index].text) {
            index += 1;
            continue;
        }
        let first = index;
        let mut last = index;
        let mut transcript = is_prompt_line(lines[index].text);
        let mut next = index + 1;
        while next < lines.len() && outside(next) {
            let line = &lines[next];
            if line.is_blank() {
                // A blank line joins only a paragraph that opens with a machine line.
                let Some(resumed) = (next..lines.len())
                    .take_while(|&later| outside(later))
                    .find(|&later| !lines[later].is_blank())
                else {
                    break;
                };
                if !is_machine_line(lines[resumed].text) {
                    break;
                }
                last = resumed;
                transcript = is_prompt_line(lines[resumed].text);
                next = resumed + 1;
                continue;
            }
            if is_machine_line(line.text) {
                transcript |= is_prompt_line(line.text);
            } else if !((transcript && !is_sentence(line.text)) || continues_output(line.text)) {
                break;
            }
            last = next;
            next += 1;
        }
        let run: Vec<&str> = lines[first..=last].iter().map(|line| line.text).collect();
        let machine: Vec<&str> = run
            .iter()
            .copied()
            .filter(|text| is_machine_line(text))
            .collect();
        if shows_output(&run)
            && (machine.len() >= RUN_MACHINE_LINES
                || machine
                    .iter()
                    .any(|text| text.chars().count() > LONE_LINE_CHARS))
        {
            runs.push((first, last));
        }
        index = last + 1;
    }
    runs
}

/// The start of the stretch a paste stores: the first word of the paragraph in `before`, the
/// lines between the previous paste and this one, that ends at its last nonblank line, with
/// blank lines between the two allowed. `None` when `before` holds no nonblank line, or when
/// that last line is no sentence of the user's about the paste: a list item, or a line whose
/// first character after any whitespace is `#` or `>` (a heading, a block quote).
fn paragraph_start(before: &[SourceLine<'_>]) -> Option<usize> {
    let last = before.iter().rposition(|line| !line.is_blank())?;
    let sentence = before[last].text;
    if is_list_item(sentence) || sentence.trim_start().starts_with(['#', '>']) {
        return None;
    }
    let paragraph = before[..last]
        .iter()
        .rposition(SourceLine::is_blank)
        .map_or(0, |blank| blank + 1);
    let first = &before[paragraph];
    Some(first.start + (first.text.len() - first.text.trim_start().len()))
}

/// The text a run of machine output stores: a contiguous stretch of `source` and the ending
/// that follows it in the stored text. `before` holds the lines between the previous paste and
/// the run, and `run` the run's lines; `opens_message` says no paste comes before it.
///
/// The stretch starts at the first word of the paragraph before the run, as a block's does
/// ([`paragraph_start`]); a run that opens the message, with only blank lines above it, starts
/// it itself, so a message that is a pasted log alone stores it. A run that follows another
/// paste with no sentence between, and one under a list item, a heading or a block quote,
/// stores nothing. A stretch of at most [`MAX_TEXT_BYTES`] runs through the run's last line
/// and has no ending. A longer one keeps its head: the paragraph and the run's lines through
/// the last one that fits whole beside the ending, a line of [`OMISSION_MARK`]. A run whose
/// first line does not fit that way stores nothing.
fn stored_run<'a>(
    source: &'a str,
    before: &[SourceLine<'_>],
    run: &[SourceLine<'_>],
    opens_message: bool,
) -> Option<(&'a str, String)> {
    let start = if before.iter().all(SourceLine::is_blank) {
        if !opens_message {
            return None;
        }
        run.first()?.start
    } else {
        paragraph_start(before)?
    };
    let last = run.last()?;
    let whole = last.start + last.text.trim_end().len();
    if whole - start <= MAX_TEXT_BYTES {
        return Some((&source[start..whole], String::new()));
    }
    let ending = format!("\n{OMISSION_MARK}");
    let room = (start + MAX_TEXT_BYTES).checked_sub(ending.len())?;
    let first_text = run.first()?.end();
    let end = run
        .iter()
        .rev()
        .map(SourceLine::end)
        .find(|&end| first_text <= end && end <= room)?;
    Some((&source[start..end], ending))
}

/// The text one block stores: a contiguous stretch of `source` and the
/// ending that follows it in the stored text. `before` holds the lines
/// between the previous block and this block's opening fence line, `body`
/// the lines between the block's fence lines, `closer` its closing fence
/// line, and `opener` the run of its opening fence line.
///
/// The stretch starts at the first word of the paragraph before the block:
/// the run of nonblank lines above the opening fence line, with blank lines
/// between the two allowed. A blank line holds nothing but whitespace. The
/// paragraph's last line is the user's sentence about the block, so a
/// block under a list item, or under a line whose first character after
/// any whitespace is `#` or `>` (a heading, a block quote), stores nothing,
/// and so does a block with no paragraph, as one that directly follows
/// another block, and one that holds no nonblank line.
///
/// A stretch of at most [`MAX_TEXT_BYTES`] runs through the closing fence
/// run and has no ending. A longer one keeps its head: the paragraph, the
/// opening fence line, and the block's lines, blank ones included, through
/// the last one that fits whole beside the ending, which is a line of
/// [`OMISSION_MARK`] and a closing fence, the opening line's run. The
/// ending is stored text and no text of the message: the stretch, which is
/// the memory's quotation and what a citation of it is looked up by, ends
/// at the last kept line. A block whose first nonblank line does not fit
/// that way stores nothing.
fn stored_text<'a>(
    source: &'a str,
    before: &[SourceLine<'_>],
    body: &[SourceLine<'_>],
    closer: &SourceLine<'_>,
    opener: &str,
) -> Option<(&'a str, String)> {
    let first_text = body.iter().find(|line| !line.is_blank())?.end();
    let start = paragraph_start(before)?;
    let whole = closer.start + closer.text.trim_end().len();
    if whole - start <= MAX_TEXT_BYTES {
        return Some((&source[start..whole], String::new()));
    }
    let ending = format!("\n{OMISSION_MARK}\n{opener}");
    let room = (start + MAX_TEXT_BYTES).checked_sub(ending.len())?;
    let end = body
        .iter()
        .rev()
        .map(SourceLine::end)
        .find(|&end| first_text <= end && end <= room)?;
    Some((&source[start..end], ending))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory_render::{MEMORY_CATEGORY_ORDER, is_positive_memory_category};

    /// The stored text of each memory of `source`, after its label.
    fn stored(source: &str) -> Vec<String> {
        memories(source)
            .into_iter()
            .map(|memory| {
                assert!(source.contains(&memory.quote), "{:?}", memory.quote);
                assert!(memory.content.len() <= SEARCH_FIELD_BYTES);
                assert_eq!(memory.category, "PASTED_TEXT");
                assert_eq!(memory.speaker, Some(Speaker::Other));
                assert_eq!(memory.lifetime, Some(Lifetime::Status));
                let text = memory
                    .content
                    .strip_prefix("From a user message: ")
                    .expect("the label");
                assert!(text.starts_with(&memory.quote));
                text.to_owned()
            })
            .collect()
    }

    #[test]
    fn the_category_is_none_capture_offers_or_a_block_renders() {
        // Capture offers a later extraction the memories of
        // `MEMORY_CATEGORY_ORDER` alone, and the block, the judging of
        // standing statements, and the memory reviewer's delivery read keep
        // the positive categories alone.
        assert!(!MEMORY_CATEGORY_ORDER.contains(&CATEGORY));
        assert!(!is_positive_memory_category(CATEGORY));
        // No path that reads a statement's attribution label reads this one.
        for writer in crate::memory_capture::STATEMENT_WRITERS {
            assert!(crate::memory_capture::after_label(&format!("{LABEL}: x"), writer).is_none());
        }
        assert_eq!(
            crate::memory_capture::unattributed("From a user message: x"),
            "From a user message: x"
        );
        // A stored text is one field of a search result, which the search
        // tool cuts at 1,024 bytes (`MAX_RENDER_FIELD_BYTES`; its test of a
        // stored pasted block renders one of that length whole).
        assert_eq!(SEARCH_FIELD_BYTES, 1024);
    }

    #[test]
    fn a_block_is_stored_with_the_paragraph_before_it() {
        let report = "The staging import stopped again after the schema change, this is what the worker printed:\n\n```\n14:02:11 loading batch 31 of 40\n14:02:12 row 8841: column \"region\" is null\n14:02:12 import stopped, 30 batches committed\n```";
        assert_eq!(stored(report), [report]);
        // The text after the block and the paragraphs above the one before
        // it are outside the stretch.
        let message = format!("Morning.\n\n{report}\n\nCan you look before the 3 pm sync?");
        assert_eq!(stored(&message), [report]);
        // A sentence that ends in a period introduces a block as well, and
        // an opening fence line may name what the block holds.
        let payload = "The billing provider changed its webhook body. A refund event looks like this now.\n```json\n{\"type\": \"refund.settled\", \"amount_minor\": 1250, \"currency\": \"EUR\"}\n```";
        assert_eq!(stored(payload), [payload]);
        // A message with carriage returns before its line feeds.
        let crlf = "The job printed this:\r\n```\r\nstep one\r\nstep two\r\n```  \r\nThanks.";
        assert_eq!(
            stored(crlf),
            ["The job printed this:\r\n```\r\nstep one\r\nstep two\r\n```"]
        );
    }

    #[test]
    fn a_block_without_a_sentence_of_its_own_stores_nothing() {
        // A block that opens the message and an empty block.
        for source in [
            "```\n$ make check\nok\n```\nThat is all green now.",
            "Output:\n```\n\n```",
        ] {
            assert_eq!(stored(source), [""; 0], "{source:?}");
        }
        // The second of two blocks under one paragraph follows a block.
        let source =
            "The request and what came back:\n```\nGET /v2/orders/77120\n```\n```\n410 Gone\n```";
        assert_eq!(
            stored(source),
            ["The request and what came back:\n```\nGET /v2/orders/77120\n```"]
        );
        // A block under a list item, a heading, or a block-quote line has
        // no sentence of the user's about it.
        // Whitespace before the line's first character changes none of
        // the three.
        for above in [
            "- the import log",
            "2. the import log",
            "## Import log",
            "> the import log",
            "  - the import log",
            "  ## Import log",
            "\t>>the import log",
        ] {
            let source = format!("{above}\n```\nexit status 2\n```");
            assert_eq!(stored(&source), [""; 0], "{above:?}");
        }
        // A list above the user's sentence leaves the block its sentence.
        let listed = "Done so far:\n- the import\n- the export\nThe export printed this:\n```\nexit status 2\n```";
        assert_eq!(stored(listed), [listed]);
    }

    #[test]
    fn a_fence_line_counts_only_at_the_start_of_a_line() {
        let report = "The job printed this:\n```\nexit status 2\n```";
        assert_eq!(stored(report), [report]);
        // A closing run may be longer than the opening one and spaces may
        // follow it; a line of the block that starts with the other fence
        // character, a shorter run, or a run with text after it is a line
        // of the block.
        let lines = "The job printed this:\n````\n```\n~~~~\n```` done\n`````   \nAfter.";
        assert_eq!(
            stored(lines),
            ["The job printed this:\n````\n```\n~~~~\n```` done\n`````"]
        );
        // A run of two characters opens nothing: were the struck-out word
        // an opening line, its block would never close.
        let short = "The flag changed:\n~~old~~ --fast\n```\nexit status 2\n```";
        assert_eq!(stored(short), [short]);
        // Tabs may follow a closing run as spaces may. The block ends at
        // that line, so the prose after it and the next block, under its
        // own sentence, are outside it.
        let tabbed = "The job printed this:\n```\nexit status 2\n```\t\nThat was the first run.\n\nThe second run printed this:\n```text\nexit status 3\n``` \t ";
        assert_eq!(
            stored(tabbed),
            [
                "The job printed this:\n```\nexit status 2\n```",
                "The second run printed this:\n```text\nexit status 3\n```",
            ]
        );
        // A bare fence line after that closing line opens a block of its
        // own, which never closes.
        let reopened =
            "The job printed this:\n```\nexit status 2\n```\t\nThat was the first run.\n```";
        assert_eq!(stored(reopened), [""; 0]);
        // Other whitespace after a run closes nothing: the line is a line
        // of the block, and without a later closing line the block never
        // closes.
        let feed = "The job printed this:\n```\nexit status 2\n```\u{c}";
        assert_eq!(stored(feed), [""; 0]);
        let closed = format!("{feed}\n```");
        assert_eq!(stored(&closed), [closed.as_str()]);
        // A tilde fence takes any info string; a backtick fence line with
        // a backtick after its run opens nothing, so its closing line
        // opens a block that never closes.
        let tilde = "The job printed this:\n~~~sh `make`\nexit status 2\n~~~";
        assert_eq!(stored(tilde), [tilde]);
        let backtick = "The job printed this:\n```sh `make`\nexit status 2\n```";
        assert_eq!(stored(backtick), [""; 0]);
    }

    #[test]
    fn a_message_with_a_line_the_grammar_cannot_place_stores_nothing() {
        let report = "The job printed this:\n```\nexit status 2\n```";
        for (what, message) in [
            (
                "a block that never closes",
                format!("{report}\n\nAnd then:\n```\nexit status 3"),
            ),
            (
                "a carriage return no line feed follows",
                format!("{report}\n\ndownloading 10%\rdownloading 90%"),
            ),
            (
                "a carriage return inside a block",
                "The job printed this:\n```\ndownloading 10%\r```\rdownloading 90%\n```".to_owned(),
            ),
            (
                "an indented opening fence line",
                format!("{report}\n\nAnd then:\n  ```\nexit status 3\n```"),
            ),
            (
                "an indented line inside a block that would close it",
                "The job printed this:\n```\nexit status 2\n   ```\nmore\n```".to_owned(),
            ),
            (
                "an indented longer run of tildes inside a tilde block",
                "The job printed this:\n~~~\nexit status 2\n\t~~~~~ \nmore\n~~~".to_owned(),
            ),
            (
                "a carriage return at the end, after the closing fence",
                format!("{report}\r"),
            ),
            (
                "a fence line after a tab",
                format!("{report}\n\nAnd then:\n\t~~~\nexit status 3\n~~~"),
            ),
            (
                "a fence line after a form feed",
                format!("{report}\n\nAnd then:\n\u{c}```\nexit status 3\n```"),
            ),
            ("a tag line", format!("<context>\n{report}\n</context>")),
            (
                "a closing tag line that stands alone",
                format!("{report}\n\n</notes>"),
            ),
            ("a comment", format!("<!-- draft -->\n{report}")),
            ("an indented line of markup", format!("{report}\n\n  <br>")),
            (
                "a placeholder redaction wrote where a secret began a line",
                format!("{report}\n\nThe token it used:\n<JWT_REDACTED>"),
            ),
        ] {
            assert_eq!(stored(&message), [""; 0], "{what}");
        }
        // Inside a block a line that starts with `<` is a line of the paste,
        // a redaction placeholder among them, and so is one later on a line
        // outside a block.
        let markup = "The template renders this for an empty cart:\n```html\n<!-- generated -->\n<section>\n</section>\n<REDACTED:token>\n```";
        assert_eq!(stored(markup), [markup]);
        let inline =
            "The job ran with token <JWT_REDACTED> and printed this:\n```\nexit status 2\n```";
        assert_eq!(stored(inline), [inline]);
        // An indented line of a block that could not close it is a line of
        // the paste: a run of the other fence character, a shorter run, a
        // run with text after it, and the line of tildes and carets under
        // a line of a Python traceback. The message's other block is
        // stored beside it.
        let traceback = "The handler for the order page fails:\n```\nTraceback (most recent call last):\n  File \"/app/main.py\", line 12, in handler\n    return data[\"user\"][\"id\"]\n           ~~~~~~~~~~~~^^^^^^\nKeyError: 'id'\n```";
        let nested = "The page's source holds this:\n````\n  ~~~\n  ```\n  ```` py\n````";
        assert_eq!(
            stored(&format!("{traceback}\n\n{nested}\n")),
            [traceback, nested]
        );
        // A message ends with a line feed or without one, and an empty
        // message holds no block.
        assert_eq!(stored(&format!("{report}\n")), [report]);
        assert_eq!(stored(""), [""; 0]);
        // A skill's text as a harness expands it into the user's message
        // stores nothing, and neither does the user's report beside it.
        let skill = "<skill name=\"release-notes\" location=\"/home/dev/.agent/skills/release-notes/SKILL.md\">\nCollect the merged titles first:\n```\ngit log --merges --format=%s v1.4.0..HEAD\n```\n</skill>";
        assert_eq!(stored(&format!("{skill}\n\n{report}")), [""; 0]);
    }

    #[test]
    fn a_line_of_whitespace_is_a_blank_line() {
        // A line of spaces and tabs ends the paragraph above it, may stand
        // between the paragraph and its block, and is no text of a block.
        let report = "The job printed this:\n  \n```\n\t\nexit status 2\n```";
        assert_eq!(stored(&format!("Morning.\n \t \n{report}")), [report]);
        assert_eq!(stored("Output:\n```\n  \n\t\n```"), [""; 0]);
        // Such a line is not the sentence above a block: the list item
        // above it is.
        let listed = "- the import log\n   \n```\nexit status 2\n```";
        assert_eq!(stored(listed), [""; 0]);
        // The stretch starts at the paragraph's first word, after the
        // whitespace its first line opens with.
        let indented = format!("  {report}");
        assert_eq!(stored(&indented), [report]);
        assert_eq!(memories(&indented)[0].quote, report);
    }

    #[test]
    fn each_block_takes_the_paragraph_directly_above_it() {
        let source = "Two things from the release check.\nFirst the size report:\n```\napp.js 412 kB\nvendor.js 1.9 MB\n```\nAnd the license scan:\n\n```\n2 packages without a license field\n```";
        assert_eq!(
            stored(source),
            [
                "Two things from the release check.\nFirst the size report:\n```\napp.js 412 kB\nvendor.js 1.9 MB\n```",
                "And the license scan:\n\n```\n2 packages without a license field\n```",
            ]
        );
    }

    #[test]
    fn a_message_stores_four_blocks_and_a_block_that_stores_nothing_takes_no_place() {
        let source: String = (1..=6)
            .map(|block| format!("Snippet {block}:\n```\nline of snippet {block}\n```\n"))
            .collect();
        let four = stored(&source);
        assert_eq!(four.len(), 4);
        assert_eq!(four[3], "Snippet 4:\n```\nline of snippet 4\n```");
        // The empty second block stores nothing, so the fifth block is the
        // fourth memory.
        let source = source.replacen("line of snippet 2", "", 1);
        let four = stored(&source);
        assert_eq!(four.len(), 4);
        assert_eq!(four[1], "Snippet 3:\n```\nline of snippet 3\n```");
        assert_eq!(four[3], "Snippet 5:\n```\nline of snippet 5\n```");
        // A message is read to its end: a line the grammar cannot place
        // after the fourth stored block still makes it store nothing.
        for tail in [
            "And one more:\n```\nnever closed",
            "</notes>",
            "  ```",
            "progress 10%\rprogress 90%",
        ] {
            assert_eq!(stored(&format!("{source}{tail}")), [""; 0], "{tail:?}");
        }
    }

    /// A report whose stretch is exactly `bytes` long: a sentence and a
    /// block of numbered lines under the fence `fence`, the last line
    /// padded.
    fn report_of(fence: &str, bytes: usize) -> String {
        let head = format!("The nightly export wrote this:\n{fence}text\n");
        let mut body = String::new();
        let mut row = 0;
        while head.len() + body.len() + fence.len() < bytes {
            body.push_str(&format!("exported shard {row:03} in 41 ms\n"));
            row += 1;
        }
        body.truncate(bytes - head.len() - fence.len() - 1);
        let report = format!("{head}{body}\n{fence}");
        assert_eq!(report.len(), bytes);
        report
    }

    #[test]
    fn a_report_that_fits_one_search_field_is_stored_whole_and_a_longer_one_keeps_its_head() {
        for fence in ["```", "~~~", "`````"] {
            let fits = report_of(fence, MAX_TEXT_BYTES);
            assert_eq!(stored(&fits), [fits.as_str()], "{fence}");
            let over = report_of(fence, MAX_TEXT_BYTES + 1);
            let stored = stored(&over);
            let [text] = stored.as_slice() else {
                panic!("{fence}: {stored:?}");
            };
            // The text ends with the mark on a line of its own and a
            // closing fence of the opening line's run, after whole lines
            // of the block.
            let head = text
                .strip_suffix(&format!("\n…\n{fence}"))
                .expect("the mark and the fence");
            assert!(over.starts_with(head), "{fence}");
            let rows: Vec<&str> = over.lines().skip(2).collect();
            let kept = head.lines().count() - 2;
            assert_eq!(head.lines().last(), Some(rows[kept - 1]), "{fence}");
            // The next line would not fit beside the ending.
            assert!(
                text.len() + 1 + rows[kept].len() > MAX_TEXT_BYTES,
                "{fence}"
            );
        }
    }

    #[test]
    fn a_cut_report_fills_the_field_to_its_last_byte_and_no_further() {
        for fence in ["```", "~~~~"] {
            let head = format!("The nightly export wrote this:\n{fence}\n");
            let ending = format!("\n…\n{fence}");
            let fits = MAX_TEXT_BYTES - head.len() - ending.len();
            let tail = "y".repeat(64);
            // The first line of the block ends at the last byte the head
            // may hold: the stored text is the label and 1,003 bytes.
            let exact = format!("{head}{}\n{tail}\n{fence}", "x".repeat(fits));
            let kept = format!("{head}{}{ending}", "x".repeat(fits));
            assert_eq!(kept.len(), 1003);
            assert_eq!(stored(&exact), [kept.as_str()], "{fence}");
            assert_eq!(memories(&exact)[0].content.len(), 1024, "{fence}");
            // One byte more and the line does not fit.
            let over = format!("{head}{}\n{tail}\n{fence}", "x".repeat(fits + 1));
            assert_eq!(stored(&over), [""; 0], "{fence}");
        }
    }

    #[test]
    fn a_kept_line_is_a_whole_line_of_the_block() {
        let long = "é".repeat(600);
        // The first line of the block does not fit beside the paragraph
        // and the ending, so nothing is stored: no line is cut.
        let source = format!("The response body, minified:\n```\n{long}{long}\n```");
        assert_eq!(stored(&source), [""; 0]);
        // A second line that does not fit leaves the first.
        let source = format!("The response body:\n```\n{{\n{long}{long}\n```");
        assert_eq!(stored(&source), ["The response body:\n```\n{\n…\n```"]);
        // Blank lines after the last kept line are lines of the block and
        // are kept while they fit; a line of spaces that does not fit is
        // kept in no part.
        let source = format!("The response body:\n```\n{{\n\n  \n{long}{long}\n```");
        assert_eq!(
            stored(&source),
            ["The response body:\n```\n{\n\n  \n…\n```"]
        );
        let source = format!(
            "The response body:\n```\n{{\n{}\n{long}\n```",
            " ".repeat(1100)
        );
        assert_eq!(stored(&source), ["The response body:\n```\n{\n…\n```"]);
        // Blank lines before a first line that does not fit are no head.
        let source = format!("The response body:\n```\n\n  \n{long}{long}\n```");
        assert_eq!(stored(&source), [""; 0]);
        // A line padded with spaces past the room does not fit, whatever
        // its text would take.
        let padded = format!(
            "The table:\n```\nname  size{}\n{long}{long}\n```",
            " ".repeat(1100)
        );
        assert_eq!(stored(&padded), [""; 0]);
        // A paragraph that leaves the block no line stores nothing: the
        // paragraph is kept whole or the report is not stored.
        let filler = "The run before this one was fine. ".repeat(30);
        let source = format!("{filler}\n```\nexit status 2\n{long}\n```");
        assert_eq!(stored(&source), [""; 0]);
    }

    /// A Python traceback, a JavaScript stack and a timestamped log, each pasted without a
    /// fence under a sentence of the user's.
    const TRACEBACK: &str = "Traceback (most recent call last):\n  File \"/srv/app/billing.py\", line 88, in settle\n    total = invoice.lines[0].amount\n            ~~~~~~~~~~~~~^^^\nIndexError: list index out of range";
    const NODE_STACK: &str = "TypeError: Cannot read properties of undefined (reading 'id')\n    at renderRow (/srv/web/src/table.js:41:18)\n    at Array.map (<anonymous>)\n    at renderTable (/srv/web/src/table.js:12:9)";
    const LOG: &str = "2024-05-02 03:10:01 INFO archive step started\n2024-05-02 03:10:04 ERROR permission denied on /srv/archive\n2024-05-02 03:10:04 INFO archive step stopped";

    #[test]
    fn an_unfenced_paste_is_stored_with_the_sentence_above_it() {
        for paste in [TRACEBACK, NODE_STACK, LOG] {
            let report = format!("The nightly settle job died again with this:\n{paste}");
            assert_eq!(stored(&report), [report.as_str()], "{paste:?}");
            // A blank line may stand between the sentence and the paste, and the sentences
            // after the paste and the paragraphs above the sentence are outside the stretch.
            let spaced = format!("Morning.\n\nThe job died with this:\n\n{paste}\n\nAny idea?");
            assert_eq!(
                stored(&spaced),
                [format!("The job died with this:\n\n{paste}")],
                "{paste:?}"
            );
        }
        // A shell prompt and what the command printed, to the blank line after it.
        let transcript = "The tests fail on a clean checkout:\ndev@box:~/shop$ cargo test -p cart\nrunning 3 tests\ntest totals ... FAILED\ntest result: FAILED. 2 passed; 1 failed\ndev@box:~/shop$ git status --short";
        assert_eq!(stored(&format!("{transcript}\n\nThoughts?")), [transcript]);
        // A debugger session and a run of key=value fields, as a structured logger prints.
        let debugger = "Stepping through the importer shows this:\n(Pdb) p row\n{'id': 7, 'region': None}\n(Pdb) n";
        assert_eq!(stored(debugger), [debugger]);
        let fields = "The worker's last lines:\nlevel=info ts=1714619401 msg=\"batch started\" batch=31\nlevel=error ts=1714619404 msg=\"null region\" row=8841";
        assert_eq!(stored(fields), [fields]);
        // A structured line may name the level after another field. A prose sentence that
        // mentions level= is not one, and is covered with the user-written negatives.
        let logfmt = "The worker's last lines:\nts=1714619401 level=info msg=start\nts=1714619404 level=error msg=fail";
        assert_eq!(stored(logfmt), [logfmt]);
        // A pasted log that is the whole message is stored alone.
        assert_eq!(stored(LOG), [LOG]);
        assert_eq!(stored(&format!("\n\n{LOG}\n")), [LOG]);
    }

    #[test]
    fn a_rule_written_after_a_paste_stays_out_of_its_row() {
        // The user's sentence right after the output ends the run, on the next line or after a
        // blank line, so the row holds the report and ordinary capture reads the rule.
        let report = format!("The settle job died with this:\n{TRACEBACK}");
        for rule in [
            "From now on, run the billing tests before every push.",
            "Always run the billing tests before you push.",
        ] {
            assert_eq!(
                stored(&format!("{report}\n{rule}")),
                [report.as_str()],
                "{rule}"
            );
            assert_eq!(
                stored(&format!("{report}\n\n{rule}")),
                [report.as_str()],
                "{rule}"
            );
        }
        // After a prompt, a sentence ends the command's output.
        let transcript = "The tests fail on a clean checkout:\n$ cargo test -p cart\nrunning 3 tests\ntest totals ... FAILED\n$ git status --short\n M src/cart.rs";
        assert_eq!(
            stored(&format!("{transcript}\nNever push while a test fails.")),
            [transcript]
        );
        // A blank line joins a later paragraph only when it opens with printed output.
        let two = format!("The settle job died with this:\n{LOG}\n\n{NODE_STACK}");
        assert_eq!(stored(&two), [two.as_str()]);
    }

    #[test]
    fn text_the_user_writes_is_no_paste() {
        for written in [
            // A numbered list of rules.
            "House rules for this repository:\n1. Run the formatter before each commit.\n2. Keep each pull request under 400 lines.\n3. Never push to main.",
            // A list of headings.
            "The plan:\n## Storage\n## Search\n## Delivery",
            // A code sample in prose.
            "Write the loader like this:\nfn load(path: &Path) -> Result<Config> {\n    let text = std::fs::read_to_string(path)?;\n    Ok(toml::from_str(&text)?)\n}",
            // A brief with a command in a sentence and a colon in a heading.
            "Act as the release manager for this project.\nYour first step: read CHANGELOG.md and list what is unreleased.\nThen run the release script and report what it printed.",
            // A sentence that sets two options.
            "Set retries=3 and timeout=30 in the client config.\nThen restart the worker.",
            // Commands the user lists as a rule, with the rule after them.
            "Before every commit, run these:\n$ cargo fmt --all\n$ cargo clippy --all-targets -- -D warnings",
            "Before every commit, run these:\n$ cargo fmt --all\n$ cargo clippy --all-targets -- -D warnings\nNever push if either fails.",
            // Settings in key=value form.
            "Use these defaults for every service from now on:\nretries=3 timeout=30s backoff=exponential\nmax_conns=64 pool=bounded log_level=info",
            // A dated plan.
            "Release plan, keep to it:\n2026-12-15 09:00 code freeze, no merges after this\n2026-12-16 14:00 tag v2.3 and publish the notes",
            // Error messages the user specifies.
            "Error messages must name the field:\nValueError: amount must be positive\nKeyError: missing field customer_id",
            // Interpreter and debugger commands written as instructions.
            "Test the parser like this:\n>>> parse('3 apples')\n>>> parse('')",
            "When you debug the settle step, do this:\n(Pdb) b settle\n(Pdb) c",
            // A blank line between two commands is not output.
            "Before every release, run both commands:\n$ cargo fmt\n\n$ cargo test",
            // A sentence that mentions a log field is not a structured record.
            "Always set level=info in release builds.\nNever set level=debug in production.",
            // Prose that names an error.
            "The checkout page shows an error when the cart is empty.\nError handling there should return the empty-cart view.",
        ] {
            assert_eq!(stored(written), [""; 0], "{written:?}");
        }
    }

    #[test]
    fn one_printed_line_is_stored_only_when_it_is_long() {
        // One short line that only looks printed is left to ordinary capture.
        let short = "The worker said:\n2024-05-02 03:10:04 ERROR permission denied";
        assert_eq!(stored(short), [""; 0]);
        // One long one is a paste.
        let long = format!(
            "The worker said:\n2024-05-02 03:10:04 ERROR permission denied on {}",
            "/srv/archive/2024/05/02/batch-0031/part".repeat(2)
        );
        assert!(long.lines().last().unwrap().chars().count() > LONE_LINE_CHARS);
        assert_eq!(stored(&long), [long.as_str()]);
    }

    #[test]
    fn fenced_and_unfenced_pastes_share_the_message_order_and_its_cap() {
        let fenced = "And the request it sent:\n```\nPOST /v2/settle\n```";
        let unfenced = format!("The settle job died with this:\n{TRACEBACK}");
        let message = format!("{unfenced}\n\n{fenced}");
        assert_eq!(stored(&message), [unfenced.as_str(), fenced]);
        let message = format!("{fenced}\n\n{unfenced}");
        assert_eq!(stored(&message), [fenced, unfenced.as_str()]);
        // A run straight after a block, with no sentence of its own, stores nothing.
        let after = format!("{fenced}\n{LOG}");
        assert_eq!(stored(&after), [fenced]);
        // Four pastes a message, whichever kind.
        let many: String = (1..=3)
            .map(|run| format!("Run {run} printed:\n{LOG}\n\nRequest {run}:\n```\nPOST /v2/settle/{run}\n```\n\n"))
            .collect();
        let four = stored(&many);
        assert_eq!(four.len(), 4);
        assert_eq!(four[3], "Request 2:\n```\nPOST /v2/settle/2\n```");
        // A run under a list item, a heading or a block quote has no sentence of the user's.
        for above in ["- the worker log", "## Worker log", "> the worker log"] {
            assert_eq!(stored(&format!("{above}\n{LOG}")), [""; 0], "{above:?}");
        }
        // A line the grammar cannot place still makes the message store nothing, and the line
        // of carets under a traceback's line is placed only inside the run, indented as code.
        assert_eq!(stored(&format!("{unfenced}\n\n</notes>")), [""; 0]);
        assert_eq!(
            stored(&format!("{unfenced}\n\nAnd then:\n    ~~~^^^")),
            [""; 0]
        );
        let shallow = unfenced.replace("            ~~~~", "  ~~~~");
        assert_eq!(stored(&shallow), [""; 0]);
    }

    #[test]
    fn a_long_unfenced_paste_keeps_its_head() {
        let lines: String = (0..200)
            .map(|row| {
                format!(
                    "2024-05-02 03:{:02}:{:02} INFO exported shard {row:03}\n",
                    row / 60,
                    row % 60
                )
            })
            .collect();
        let report = format!("The export printed this:\n{}", lines.trim_end());
        let stored = stored(&report);
        let [text] = stored.as_slice() else {
            panic!("{stored:?}");
        };
        let head = text.strip_suffix("\n…").expect("the mark");
        assert!(report.starts_with(head));
        assert!(text.len() <= MAX_TEXT_BYTES);
        // The next line would not fit beside the mark.
        let next = report[head.len() + 1..].lines().next().unwrap();
        assert!(head.len() + 1 + next.len() + "\n…".len() > MAX_TEXT_BYTES);
    }
}
