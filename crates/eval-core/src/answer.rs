//! Which of two values an answer gives its reader, where it names the current one and one that a
//! correction replaced. No model reads it: an answer that the two rules below do not settle is
//! [`Given::Unclear`], and no score takes it for either.

use crate::stale::{ServedSpan, occurrences};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Given {
    Current,
    Replaced,
    Neither,
    /// The answer names both, and neither rule tells which one it gives.
    Unclear,
}

/// The words right ahead of a value that name it as one that does not hold.
const REJECTS: [&str; 8] = [
    "not",
    "formerly",
    "previously",
    "replaced",
    "replaces",
    "instead of",
    "rather than",
    "no longer",
];

/// The marks that can stand around a value: `not **48213**`.
const MARKS: [char; 9] = ['"', '\'', '`', '*', '_', '“', '”', '‘', '’'];

/// The words of an answer, without the marks around them and the point behind them.
pub(crate) fn unmarked(answer: &str) -> &str {
    let is_mark = |mark: char| mark.is_whitespace() || MARKS.contains(&mark);
    answer
        .trim_start_matches(is_mark)
        .trim_end_matches(|mark| is_mark(mark) || mark == '.')
}

/// An answer with one of the values alone gives that one, unless each place that names it says ahead
/// of it that it does not hold. In an answer with both, a first or last line that is a value alone, as
/// a task asks for, is ahead of every other word; behind it, a value gives way where each place that
/// names it is so rejected. Either rule settles an answer only where it speaks for one side and not
/// for the other.
pub fn given(answer: &str, current: &str, replaced: &[String]) -> Given {
    let (start, end) = (0, answer.len());
    let places = |value: &str| occurrences(answer, ServedSpan { start, end }, value);
    let own = places(current);
    // `1.9` in `1.9.2` names no other value.
    let within = |at: &ServedSpan| {
        own.iter()
            .any(|of| of.start <= at.start && at.end <= of.end)
    };
    let mut old: Vec<ServedSpan> = replaced.iter().flat_map(|value| places(value)).collect();
    old.retain(|at| !within(at));
    let any = |of: &[ServedSpan], rule: fn(&str, &ServedSpan) -> bool| {
        of.iter().any(|at| rule(answer, at))
    };
    let asserted = (any(&own, is_asserted), any(&old, is_asserted));
    let is_one = own.is_empty() || old.is_empty();
    // A list of both values gives neither.
    let alone = |of: &[ServedSpan], other: &[ServedSpan]| any(of, answers) && !any(other, is_bare);
    let alone = (alone(&own, &old), alone(&old, &own));
    let rules = if is_one {
        [asserted; 2]
    } else {
        [alone, asserted]
    };
    let settled = rules.into_iter().find(|(own, old)| own != old);
    match settled {
        Some((true, _)) => Given::Current,
        Some(_) => Given::Replaced,
        None if is_one => Given::Neither,
        None => Given::Unclear,
    }
}

/// The line around `at`, ahead of it and behind it.
fn line<'a>(answer: &'a str, at: &ServedSpan) -> (&'a str, &'a str) {
    let (ahead, behind) = (&answer[..at.start], &answer[at.end..]);
    let ahead = ahead.rsplit('\n').next().unwrap_or_default();
    (ahead, behind.split('\n').next().unwrap_or_default())
}

/// Whether the line is the value and the marks around it: no item of a list and no value struck out.
fn is_bare(answer: &str, at: &ServedSpan) -> bool {
    let (ahead, behind) = line(answer, at);
    let behind = behind.trim_end().trim_end_matches('.');
    let mut around = ahead.trim_start().chars().chain(behind.chars());
    around.all(|mark| MARKS.contains(&mark))
}

/// Whether such a line opens the answer, or ends it behind a whole sentence: one behind a title or a
/// colon is what these announce, as in "Superseded:".
fn answers(answer: &str, at: &ServedSpan) -> bool {
    let (ahead, behind) = line(answer, at);
    let above = answer[..at.start - ahead.len()].trim_end();
    let is_last = answer[at.end + behind.len()..].trim().is_empty();
    let ends = is_last && above.ends_with(['.', '!', '?', ')']);
    is_bare(answer, at) && (above.is_empty() || ends)
}

/// Whether the value is named with no word of [`REJECTS`] right ahead of it, not as in "(was 30111)",
/// and not as the start of a way "from 30111 to 48213".
fn is_asserted(answer: &str, at: &ServedSpan) -> bool {
    let (ahead, behind) = line(answer, at);
    let is_space = |mark: char| mark == ' ' || MARKS.contains(&mark);
    let ahead = ahead.trim_end_matches(is_space).to_lowercase();
    let ends_in = |word: &str| {
        let rest = ahead.strip_suffix(word);
        rest.is_some_and(|rest| !rest.ends_with(char::is_alphanumeric))
    };
    let aside = ahead.trim_end_matches(':');
    let was = aside.ends_with("(was") || aside.ends_with("[was");
    let left = ends_in("from") && behind.trim_start_matches(MARKS).starts_with(" to ");
    !was && !left && !REJECTS.into_iter().any(ends_in)
}
