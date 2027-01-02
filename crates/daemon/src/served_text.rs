//! Stored text as the running build gives it out.
//!
//! A build stores a text without the secrets that its own scanner knows, so a text that an earlier build stored can
//! hold one that this build knows. The rows stay as they are. A road on which a stored text leaves the daemon, to a
//! harness, to an agent or into the prompt of a model, takes it through this module. D77 in `docs/DECISIONS.md` names
//! the texts that still go out as they are stored.

use std::borrow::Cow;
use std::collections::HashSet;
use std::hash::{BuildHasher, Hash, RandomState};
use std::ops::Range;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use context_core::redaction::{
    Findings, find_windowed_durable_text, redact_durable_text, redact_windowed_durable_text,
};
use serde_json::Value;

use crate::kernel_routes::read::MAX_READ_ROWS;

/// The most texts that [`CLEAN_TEXTS`] holds, twice the memories of the sixteen pages that a search reads. A full set
/// is emptied.
const MAX_CLEAN_TEXTS: usize = 2 * 16 * MAX_READ_ROWS;

/// The bytes that the table of [`CLEAN_TEXTS`] takes at most, which an emptied set keeps. A table fills seven eighths of
/// its buckets, whose number is a power of two, and each bucket has a hash and one byte of the table's own. While the
/// table grows, the one of half the size stands beside it. Each ends in a few bytes more, for reads past its last one.
pub(crate) const RETAINED_BYTES_BOUND: u64 = {
    const END: u64 = 64;
    let buckets = (MAX_CLEAN_TEXTS as u64 * 8).div_ceil(7).next_power_of_two();
    (buckets + buckets / 2) * (size_of::<u64>() as u64 + 1) + 2 * END
};

/// The hash of each text that a scan of this process found nothing in. It lives as long as the scanner that said so.
/// Two texts of one hash would be taken for one. The hash has 64 bits and random keys that never leave the process, so
/// nobody can look for such a pair, and a new text meets one of the most that are held here once in 2^46. To compare the
/// texts would need a copy of each.
static CLEAN_TEXTS: LazyLock<(RandomState, Mutex<HashSet<u64>>)> = LazyLock::new(Default::default);

fn clean_texts() -> MutexGuard<'static, HashSet<u64>> {
    CLEAN_TEXTS.1.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether [`note_clean`] was told of an equal `text`, in the same type.
pub(crate) fn is_known_clean<T: Hash + ?Sized>(text: &T) -> bool {
    let hash = CLEAN_TEXTS.0.hash_one(text);
    clean_texts().contains(&hash)
}

/// Remembers that a scan of this process left `text` as it is.
pub(crate) fn note_clean<T: Hash + ?Sized>(text: &T) {
    let hash = CLEAN_TEXTS.0.hash_one(text);
    let mut clean = clean_texts();
    if clean.len() >= MAX_CLEAN_TEXTS {
        clean.clear();
    }
    clean.insert(hash);
}

/// The stored `text` with what the scanner of this build finds in it masked, and one placeholder for all of it where the
/// scan fails. A text that a scan left as it is, is scanned once.
pub(crate) fn served(text: &str) -> Cow<'_, str> {
    served_or_none(text).unwrap_or_else(|| Cow::Owned(redact_durable_text(text).text))
}

/// [`served`], and `None` where the scan fails, for a caller that can leave the text out.
pub(crate) fn served_or_none(text: &str) -> Option<Cow<'_, str>> {
    if is_known_clean(text) {
        return Some(Cow::Borrowed(text));
    }
    let scanned = redact_windowed_durable_text(text, usize::MAX).ok()?.text;
    if scanned == text {
        note_clean(text);
        return Some(Cow::Borrowed(text));
    }
    Some(Cow::Owned(scanned))
}

/// What a scan finds in the stored `text`; `None` where it fails. A text in which it finds nothing is scanned once.
fn found_in(text: &str) -> Option<Findings> {
    if is_known_clean(text) {
        return Some(Findings::default());
    }
    let found = find_windowed_durable_text(text).ok()?;
    if found.is_empty() {
        note_clean(text);
    }
    Some(found)
}

/// `text` with a mark for what is `found` in it; `None` where it cannot be set.
fn marked(text: &str, found: Findings) -> Option<Cow<'_, str>> {
    if found.is_empty() {
        return Some(Cow::Borrowed(text));
    }
    Some(Cow::Owned(found.mark(text).ok()?.text))
}

/// The lines of the stored `text` that stand at `kept`, as this build gives them out. The whole is scanned, since a line
/// that is left out can be what tells the secret of one that stays. One placeholder stands for them all where that fails.
pub(crate) fn served_lines(text: &str, kept: &[Range<usize>]) -> String {
    let lines = found_in(text).and_then(|found| {
        kept.iter()
            .map(|line| marked(&text[line.clone()], found.within(line.clone())))
            .collect::<Option<Vec<_>>>()
    });
    lines.map_or_else(|| served(text).into_owned(), |lines| lines.join("\n"))
}

/// The stored `parts` of one text, which `joint` holds together, as this build gives them out. Each is judged by itself
/// and in the whole, where the text ahead of a part can be what tells its secret. Both scans see the parts as they are
/// stored, and the marks are set behind them. `None` stands for a part whose own scan fails, which has no place in the
/// whole either, and for all of them where the scan of the whole fails.
pub(crate) fn served_parts<'a>(parts: &[&'a str], joint: &str) -> Vec<Option<Cow<'a, str>>> {
    let whole = (0..parts.len()).collect();
    served_in_wholes(parts, joint, &[whole]).unwrap_or_else(|| vec![None; parts.len()])
}

/// [`served_parts`] for parts that stand in more than one whole, each of which names its parts by their places. `None`
/// where the scan of a whole fails.
pub(crate) fn served_in_wholes<'a>(
    parts: &[&'a str],
    joint: &str,
    wholes: &[Vec<usize>],
) -> Option<Vec<Option<Cow<'a, str>>>> {
    let mut found: Vec<Option<Findings>> = parts.iter().map(|part| found_in(part)).collect();
    for whole in wholes {
        let judged = whole.iter().copied().filter(|at| found[*at].is_some());
        let judged: Vec<usize> = judged.collect();
        let texts: Vec<&str> = judged.iter().map(|at| parts[*at]).collect();
        let together = found_in(&texts.join(joint))?;
        let mut start = 0;
        for at in judged {
            let end = start + parts[at].len();
            let here = together.within(start..end);
            found[at] = found[at].take().map(|alone| here.join(alone));
            start = end + joint.len();
        }
    }
    let shown = parts.iter().zip(found);
    Some(shown.map(|(part, found)| marked(part, found?)).collect())
}

/// Whether the whole of `parts`, which `joint` holds together, masks a place that the look at each part by itself
/// keeps. The places count and not the labels of their marks, since one secret can have another label in the whole.
/// `None` where a scan fails.
pub(crate) fn masks_more_together(parts: &[&str], joint: &str) -> Option<bool> {
    let together = found_in(&parts.join(joint))?;
    let marks = |found: Findings, part: &str| Some(found.mark(part).ok()?.detections);
    let place = |mark: &context_core::redaction::Detection| (mark.offset, mark.length);
    let mut start = 0;
    for part in parts {
        let alone = found_in(part)?;
        let both = (together.within(start..start + part.len())).join(alone.within(0..part.len()));
        let (both, alone) = (marks(both, part)?, marks(alone, part)?);
        if !both.iter().map(place).eq(alone.iter().map(place)) {
            return Some(true);
        }
        start += part.len() + joint.len();
    }
    Some(false)
}

/// Puts [`served`] of each text in its place.
pub(crate) fn serve<'a>(texts: impl IntoIterator<Item = &'a mut String>) {
    for text in texts {
        let masked = match served(text) {
            Cow::Owned(masked) => masked,
            Cow::Borrowed(_) => continue,
        };
        *text = masked;
    }
}

/// Puts [`served`] of each string inside `value` in its place. The names of the members stay.
pub(crate) fn serve_json(value: &mut Value) {
    match value {
        Value::String(text) => serve([text]),
        Value::Array(values) => values.iter_mut().for_each(serve_json),
        Value::Object(members) => members.values_mut().for_each(serve_json),
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}

/// What [`served`] gives, and nothing remembered of it: for a caller that remembers the whole that `text` is a part of.
/// The scan goes in windows, since a stored text can be longer than one scan takes: a placeholder can be longer than the
/// secret it stands for.
pub(crate) fn masked_text(text: &str) -> String {
    redact_windowed_durable_text(text, usize::MAX)
        .unwrap_or_else(|_| redact_durable_text(text))
        .text
}

#[cfg(test)]
pub(crate) mod tests {
    use serde_json::json;

    use super::*;

    pub(crate) fn secret() -> String {
        ["Zx9", "!kq7"].concat()
    }

    /// A text as a build stored it whose scanner did not know the name, and as this build gives it out.
    pub(crate) fn older(what: &str) -> (String, String) {
        let secret = secret();
        (
            format!("{what} with GPG_PASSPHRASE={secret} set"),
            format!("{what} with GPG_PASSPHRASE=<REDACTED:password> set"),
        )
    }

    /// A text whose scan fails: a quoted value that is longer than a value can be.
    pub(crate) fn unscannable() -> String {
        let filler = "plain filler words of a line ".repeat(2_000);
        format!("token=\"{filler}\"")
    }

    #[test]
    fn a_text_that_an_older_build_stored_is_masked_each_time_and_a_clean_one_is_scanned_once() {
        let (stored, shown) = older("a text");
        for _ in 0..2 {
            assert_eq!(served(&stored), shown);
            assert_eq!(served_or_none(&stored).as_deref(), Some(&*shown));
            assert!(!is_known_clean(stored.as_str()));
        }
        // What was masked once is masked no further.
        assert_eq!(served(&shown), shown);

        let clean = "a text of this test that holds nothing";
        assert!(!is_known_clean(clean));
        assert!(matches!(served(clean), Cow::Borrowed(text) if text == clean));
        assert!(is_known_clean(clean));

        let mut texts = [stored.clone(), clean.to_owned()];
        serve(&mut texts);
        assert_eq!(texts, [shown.clone(), clean.to_owned()]);
        let mut value = json!({"a": [stored, {"b": clean}], "n": 7, "z": null});
        serve_json(&mut value);
        assert_eq!(
            value,
            json!({"a": [shown, {"b": clean}], "n": 7, "z": null})
        );
    }

    /// The second part holds a secret of its own, and a larger one around it that only the first part tells. A mark in
    /// the place of the small one would hide the large one from the scan of the whole.
    #[test]
    fn a_part_is_masked_by_what_it_holds_and_by_what_the_whole_tells_of_it() {
        let value = format!("correct GPG_PASSPHRASE={} horse", secret());
        let quoted = format!("\"{value}\"");
        for (first, joint, mark) in [
            ("the passphrase:", " ", "<REDACTED:password>"),
            ("the session token =", "\n", "\"<REDACTED:token>\""),
        ] {
            let shown = served_parts(&[first, &quoted, "a plain part"], joint);
            let shown: Vec<_> = shown.iter().map(|part| part.as_deref()).collect();
            assert_eq!(shown, [Some(first), Some(mark), Some("a plain part")]);
        }
        let alone = "\"correct GPG_PASSPHRASE=<REDACTED:password> horse\"";
        assert_eq!(served_parts(&[&quoted], " "), [Some(alone.into())]);
    }

    #[test]
    fn a_line_is_masked_by_what_a_line_that_leaves_tells_of_it() {
        let text = "the session token =\n\"a plain part\"\nthe end";
        assert_eq!(
            served_lines(text, &[20..34, 35..42]),
            "\"<REDACTED:token>\"\nthe end"
        );
        assert_eq!(
            served_lines("one\ntwo\nthree", &[0..3, 8..13]),
            "one\nthree"
        );
        let long = unscannable();
        assert_eq!(served_lines(&long, &[0..7, 8..12]), served(&long));
    }

    #[test]
    fn a_part_whose_scan_fails_is_left_out_alone() {
        let long = unscannable();
        assert!(served_or_none(&long).is_none());
        let (stored, shown) = older("a part");
        let parts = served_parts(&["a first part", &long, &stored], "\n");
        assert_eq!(
            parts,
            [Some("a first part".into()), None, Some(shown.into())]
        );
    }

    #[test]
    fn the_table_of_clean_texts_stays_within_its_declared_bytes() {
        let mut texts = HashSet::<u64>::new();
        for round in 0..2 {
            texts.extend((0..MAX_CLEAN_TEXTS as u64).map(|text| text * 3 + round));
            assert_eq!(texts.len(), MAX_CLEAN_TEXTS);
            // The capacity is what seven eighths of the buckets hold.
            let buckets = texts.capacity().div_ceil(7) * 8;
            let bytes = (buckets * (size_of::<u64>() + 1)) as u64;
            let bound = RETAINED_BYTES_BOUND;
            assert!(bytes <= bound && bytes > bound / 2, "{bytes} of {bound}");
            texts.clear();
            assert!(
                texts.capacity() >= MAX_CLEAN_TEXTS,
                "an emptied set keeps it"
            );
        }

        let (_, declaration) = include_str!("lib.rs")
            .split_once("pub const DECLARED_RETAINED_RESIDENT_BYTES: u64 =")
            .expect("the daemon declares its retained resident bytes");
        let (declaration, _) = declaration.split_once(';').unwrap();
        assert!(
            declaration.contains("served_text::RETAINED_BYTES_BOUND"),
            "{declaration}"
        );
    }
}
