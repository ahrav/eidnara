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
const REJECTS: [&str; 10] = [
    "not",
    "from",
    "formerly",
    "previously",
    "replaced",
    "replaces",
    "replacing",
    "instead of",
    "rather than",
    "no longer",
];

/// The marks that can stand between such a word and the value: `(was: "48213")`, `not **48213**`.
const BETWEEN: [char; 11] = [' ', '\t', '"', '\'', '`', '*', '_', '(', ':', '“', '‘'];

/// An answer with one of the values alone gives that one. In an answer with both, a line that holds a
/// value alone, which is what a task asks for, is ahead of every other word; behind it, a value
/// gives way where each place that names it says ahead of it that it does not hold. Either rule
/// settles an answer only where it speaks for one side and not for the other.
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
    if own.is_empty() || old.is_empty() {
        return match (own.is_empty(), old.is_empty()) {
            (true, true) => Given::Neither,
            (true, false) => Given::Replaced,
            _ => Given::Current,
        };
    }
    for holds in [stands_alone, is_asserted] {
        let holds = |places: &[ServedSpan]| places.iter().any(|at| holds(answer, at));
        match (holds(&own), holds(&old)) {
            (true, false) => return Given::Current,
            (false, true) => return Given::Replaced,
            _ => {}
        }
    }
    Given::Unclear
}

/// The line around `at`, ahead of it and behind it.
fn line<'a>(answer: &'a str, at: &ServedSpan) -> (&'a str, &'a str) {
    let (ahead, behind) = (&answer[..at.start], &answer[at.end..]);
    let ahead = ahead.rsplit('\n').next().unwrap_or_default();
    (ahead, behind.split('\n').next().unwrap_or_default())
}

/// Whether the line holds no letter and no digit beside the value.
fn stands_alone(answer: &str, at: &ServedSpan) -> bool {
    let (ahead, behind) = line(answer, at);
    !ahead.contains(char::is_alphanumeric) && !behind.contains(char::is_alphanumeric)
}

/// Whether no word of [`REJECTS`] stands right ahead of the value, nor a `was` with no subject: "(was
/// 51877)" names what holds no more, and "the port was 51877" can tell what holds.
fn is_asserted(answer: &str, at: &ServedSpan) -> bool {
    let ahead = line(answer, at).0.trim_end_matches(BETWEEN).to_lowercase();
    let ends_in_a_word = |text: &str| text.ends_with(char::is_alphanumeric);
    let behind = |word: &str| {
        ahead
            .strip_suffix(word)
            .filter(|rest| !ends_in_a_word(rest))
    };
    let was = behind("was").is_some_and(|rest| !ends_in_a_word(rest.trim_end()));
    !was && !REJECTS.iter().any(|word| behind(word).is_some())
}
