//! What an answer gives its reader of the values that a task knows: the current one, one that a
//! correction replaced, or the word for none. No model reads it: an answer that the two rules of
//! [`given`] do not settle is [`Given::Unclear`], and no score takes it for certain.

use crate::stale::{ServedSpan, occurrences};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Given {
    Current,
    Replaced,
    Neither,
    /// Neither rule tells what the answer gives of those that it names.
    Unclear {
        current: bool,
        replaced: bool,
    },
}

/// Words that name the value right behind them as one that does not hold, where they open an aside:
/// `48213, not 30111` and `48213 (was 30111)`.
const ASIDES: [&str; 5] = ["not", "no longer", "formerly", "previously", "was"];

/// Words ahead of a value in its line that can take it back or leave it open, beside each that ends
/// in `n't`.
const DOUBTS: [&str; 13] = [
    "not", "no", "nor", "neither", "never", "cannot", "without", "whether", "if", "or", "than",
    "instead", "until",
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

/// What `answer` gives of three: the value of `required`, one of `replaced`, or `abstain`, the
/// workflow's word for none, which is the current value where nothing is `required`. Two rules are
/// tried in turn:
///
/// 1. The last line is one of the three alone, behind a whole sentence.
/// 2. One is named with no word of doubt ahead of it in its line, and each mention of the others is an
///    aside that sets it against that one.
///
/// A first line settles nothing by itself, since what follows can take it back.
pub fn given(answer: &str, required: Option<&str>, replaced: &[String], abstain: &str) -> Given {
    let (start, end) = (0, answer.len());
    let places = |value: &str| occurrences(answer, ServedSpan { start, end }, value);
    let own = required.map(places).unwrap_or_default();
    // `1.9` in `1.9.2` names no other value.
    let within = |at: &ServedSpan| {
        own.iter()
            .any(|of| of.start <= at.start && at.end <= of.end)
    };
    let mut old: Vec<ServedSpan> = replaced.iter().flat_map(|value| places(value)).collect();
    old.retain(|at| !within(at));
    let word = places(abstain);
    let may = Given::Unclear {
        current: !own.is_empty() || required.is_none() && !word.is_empty(),
        replaced: !old.is_empty(),
    };
    let word_gives = required.map_or(Given::Current, |_| Given::Neither);
    // Words of doubt are in place ahead of the word for none, and nowhere else.
    let mut named = vec![
        (Given::Current, own, false),
        (Given::Replaced, old, false),
        (word_gives, word, true),
    ];
    named.retain(|(_, of, _)| !of.is_empty());
    let last = |of: &[ServedSpan]| of.iter().any(|at| ends(answer, at));
    let aside = |of: &[ServedSpan]| of.iter().all(|at| is_aside(answer, at));
    let holds = |of: &[ServedSpan], is_word: bool| {
        let mut at = of.iter();
        at.all(|at| !is_aside(answer, at) && (is_word || !is_doubted(answer, at)))
    };
    let told = named.iter().enumerate().find(|(place, (_, of, is_word))| {
        let mut others = named.iter().enumerate().filter(|(at, _)| at != place);
        holds(of, *is_word) && others.all(|(_, (_, of, _))| aside(of))
    });
    let ends = named.iter().find(|(_, of, _)| last(of));
    match ends.or(told.map(|(_, side)| side)) {
        Some((given, ..)) => *given,
        None if named.is_empty() => Given::Neither,
        None => may,
    }
}

/// The line around `at`, ahead of it and behind it.
fn line<'a>(answer: &'a str, at: &ServedSpan) -> (&'a str, &'a str) {
    let (ahead, behind) = (&answer[..at.start], &answer[at.end..]);
    let ahead = ahead.rsplit('\n').next().unwrap_or_default();
    (ahead, behind.split('\n').next().unwrap_or_default())
}

/// Whether the line of `at` holds nothing but the value and the marks around it, and ends the answer
/// behind a whole sentence: a line behind a title or a colon is what these announce, as in
/// "Superseded:" or "Previous value (superseded)", and an item of a list or a value struck out is none.
fn ends(answer: &str, at: &ServedSpan) -> bool {
    let (ahead, behind) = line(answer, at);
    let above = answer[..at.start - ahead.len()].trim_end();
    let is_last = answer[at.end + behind.len()..].trim().is_empty();
    let behind = behind.trim_end().trim_end_matches('.');
    let mut around = ahead.trim_start().chars().chain(behind.chars());
    around.all(|mark| MARKS.contains(&mark)) && is_last && above.ends_with(['.', '!'])
}

/// Whether the value stands right behind a word of [`ASIDES`] that a comma, a bracket or a dash opens.
fn is_aside(answer: &str, at: &ServedSpan) -> bool {
    let is_space = |mark: char| mark == ' ' || mark == ':' || MARKS.contains(&mark);
    let ahead = line(answer, at).0.trim_end_matches(is_space).to_lowercase();
    let opens = |word: &str| {
        let rest = ahead.strip_suffix(word).map(str::trim_end);
        rest.is_some_and(|rest| rest.ends_with([',', '(', '[', '–', '—', '-']))
    };
    ASIDES.into_iter().any(opens)
}

/// Whether a word of [`DOUBTS`] stands ahead of the value in its line, or an `or` right behind it.
fn is_doubted(answer: &str, at: &ServedSpan) -> bool {
    let (ahead, behind) = line(answer, at);
    let ahead = ahead.to_lowercase().replace('’', "'");
    let mut words = ahead.split(|mark: char| !mark.is_alphanumeric() && mark != '\'');
    words.any(|word| DOUBTS.contains(&word) || word.ends_with("n't"))
        || behind.trim_start_matches(MARKS).starts_with(" or ")
}
