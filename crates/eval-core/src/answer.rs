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

/// The words right ahead of a value that name it as one that does not hold, whatever else the sentence
/// says. "48213 replaced 30111" is none: in "nothing has replaced 48213" the value behind it holds.
const REJECTS: [&str; 6] = [
    "not",
    "formerly",
    "previously",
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

/// What an answer gives of three: the current value, a replaced one, or neither where it says
/// `abstain`, the workflow's word for that, which is `None` where it is the current value itself. Two
/// rules are tried in turn, and each settles an answer only where it speaks for one of the three:
///
/// 1. The last line is that one alone, behind a whole sentence.
/// 2. That one is named somewhere with no word ahead of it that it does not hold, and no other is.
///
/// A first line settles nothing by itself, since what follows can take it back.
pub fn given(answer: &str, current: &str, replaced: &[String], abstain: Option<&str>) -> Given {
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
    let none = abstain.map(places).unwrap_or_default();
    let any = |of: &[ServedSpan], rule: fn(&str, &ServedSpan) -> bool| {
        of.iter().any(|at| rule(answer, at))
    };
    let sides = [
        (Given::Current, &own),
        (Given::Replaced, &old),
        (Given::Neither, &none),
    ];
    let only = |rule| {
        let mut said = sides.into_iter().filter(|(_, of)| any(of, rule));
        said.next().filter(|_| said.next().is_none())
    };
    if let Some((given, _)) = only(ends).or_else(|| only(is_asserted)) {
        return given;
    }
    match sides.iter().filter(|(_, of)| !of.is_empty()).count() {
        0 | 1 => Given::Neither,
        _ => Given::Unclear,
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

/// Whether such a line ends the answer behind a whole sentence: one behind a title or a colon is what
/// these announce, as in "Superseded:" or "Previous value (superseded)".
fn ends(answer: &str, at: &ServedSpan) -> bool {
    let (ahead, behind) = line(answer, at);
    let above = answer[..at.start - ahead.len()].trim_end();
    let is_last = answer[at.end + behind.len()..].trim().is_empty();
    is_bare(answer, at) && is_last && above.ends_with(['.', '!'])
}

/// Whether the value is named with no word of [`REJECTS`] right ahead of it, and not as in "(was 30111)".
fn is_asserted(answer: &str, at: &ServedSpan) -> bool {
    let (ahead, _) = line(answer, at);
    let is_space = |mark: char| mark == ' ' || MARKS.contains(&mark);
    let ahead = ahead.trim_end_matches(is_space).to_lowercase();
    let ends_in = |word: &str| {
        let rest = ahead.strip_suffix(word);
        rest.is_some_and(|rest| !rest.ends_with(char::is_alphanumeric))
    };
    let aside = ahead.trim_end_matches(':');
    let was = aside.ends_with("(was") || aside.ends_with("[was");
    !was && !REJECTS.into_iter().any(ends_in)
}
