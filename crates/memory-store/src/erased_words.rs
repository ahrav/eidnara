//! The words of a memory that an operator erased, and how they are found in what a session keeps.

use std::collections::{BTreeSet, HashMap};

use context_core::redaction::{
    blanked_redaction_tokens, contains_redaction_token, redact_durable_text,
};
use serde_json::Value;
use sha2::{Digest as _, Sha256};
use unicode_normalization::{UnicodeNormalization as _, char::is_combining_mark};

use crate::MAX_DURABLE_TEXT_BYTES;

/// What stands in the place of words that an erase took, as in the memory's own row.
pub const ERASED: &str = "[redacted:operator]";

/// Where a word stands in a text, and how many letters and digits it has.
struct Place {
    from: usize,
    until: usize,
    letters: usize,
    /// Something that is no letter or digit stands ahead of it, or nothing at all.
    is_apart: bool,
}

/// Whether `letter` is of a script that writes no blank between words, as Chinese, Japanese or Thai. Each of its letters is a
/// word here, since nothing tells where its words end.
fn is_unspaced(letter: char) -> bool {
    matches!(
        u32::from(letter),
        0x0E00..=0x109F | 0x1780..=0x17FF | 0x3040..=0x30FF | 0x3400..=0x9FFF | 0xF900..=0xFAFF | 0x20000..=0x3FFFF
    )
}

/// The words of `text`: what `number` says of each, and its place. Two words are one where they differ by case or by the
/// Unicode form of an accent. A marker that the secret scanner wrote is no word. With `escapes`, the text is read as the
/// inside of a JSON string.
fn words(text: &str, escapes: bool, mut of: impl FnMut(&str) -> usize) -> (Vec<usize>, Vec<Place>) {
    // Two spellings of one letter can have its accents in another order.
    let mut number = |word: &str| match word.is_ascii() {
        true => of(word),
        false => of(&word.nfd().collect::<String>()),
    };
    let (mut numbers, mut places) = (Vec::new(), Vec::<Place>::new());
    let (mut word, mut goes_on, mut is_apart) = (String::new(), false, true);
    let unmarked = blanked_redaction_tokens(text);
    let mut rest = &*unmarked;
    while let Some((character, behind)) = read(rest, escapes) {
        let from = text.len() - rest.len();
        if let Some(place) = places.last_mut().filter(|_| !is_apart)
            && is_combining_mark(character)
        {
            word.push(character);
            rest = behind;
            place.until = text.len() - rest.len();
            continue;
        }
        let ascii = rest.bytes().take_while(u8::is_ascii_alphanumeric).count();
        rest = if ascii > 0 { &rest[ascii..] } else { behind };
        if !character.is_alphanumeric() {
            (goes_on, is_apart) = (false, true);
            continue;
        }
        let is_spaced = !is_unspaced(character);
        if !(goes_on && is_spaced) {
            if !word.is_empty() {
                numbers.push(number(&word));
                word.clear();
            }
            places.push(Place {
                from,
                until: from,
                letters: 0,
                is_apart,
            });
        }
        let place = places.last_mut().expect("a word was begun");
        place.until = text.len() - rest.len();
        place.letters += ascii.max(1);
        if ascii > 0 {
            let begun = word.len();
            word.push_str(&unmarked[from..from + ascii]);
            word[begun..].make_ascii_lowercase();
        } else {
            for lower in character.to_lowercase() {
                match lower {
                    'ς' => word.push('σ'),
                    'ß' => word.push_str("ss"),
                    lower => word.push(lower),
                }
            }
        }
        (goes_on, is_apart) = (is_spaced, false);
    }
    if !word.is_empty() {
        numbers.push(number(&word));
    }
    (numbers, places)
}

/// The first character of `text` and what stands behind it. A character reference is the character that it names, also one
/// whose `&` was written as a reference again. With `escapes`, so is an escape of JSON.
fn read(text: &str, escapes: bool) -> Option<(char, &str)> {
    let first = text.chars().next()?;
    let behind = &text[first.len_utf8()..];
    if first == '&' {
        let mut named = behind;
        while let Some(rest) = named.strip_prefix("amp;") {
            named = rest;
        }
        return Some(reference(named).unwrap_or(('&', named)));
    }
    if first == '\\' && escapes {
        // A character past the first 65,536 is written as a pair.
        for length in [12, 6] {
            let escape = text.get(..length).filter(|it| it.starts_with("\\u"));
            let read = escape.and_then(|it| serde_json::from_str(&format!("\"{it}\"")).ok());
            let read: String = read.unwrap_or_default();
            if let (Some(one), 1) = (read.chars().next(), read.chars().count()) {
                return Some((one, &text[length..]));
            }
        }
        if let Some(rest) = behind.strip_prefix(['"', '\\', '/', 'b', 'f', 'n', 'r', 't']) {
            return Some(('\n', rest));
        }
    }
    Some((first, behind))
}

/// The character of the reference whose `&` stands ahead of `text`, and what stands behind its `;`.
fn reference(text: &str) -> Option<(char, &str)> {
    let end = text.bytes().take(9).position(|byte| byte == b';')?;
    let (name, behind) = (&text[..end], &text[end + 1..]);
    let named = match name.strip_prefix('#') {
        Some(code) => match code.strip_prefix(['x', 'X']) {
            Some(code) => char::from_u32(u32::from_str_radix(code, 16).ok()?)?,
            None => char::from_u32(code.parse().ok()?)?,
        },
        None => match name {
            "lt" => '<',
            "gt" => '>',
            "quot" => '"',
            "apos" => '\'',
            "nbsp" => '\u{a0}',
            _ => return None,
        },
    };
    Some((named, behind))
}

/// A text from four words on is looked for inside a longer sentence. So is one with a word of this many letters and digits,
/// as a token or a sentence in a script without blanks. Any other is ordinary words, which say something else beside other
/// words.
const LONG_WORD: usize = 12;
/// How many words in a row of a longer text are enough: a quotation leaves some out at its ends, and a prompt cuts a line
/// short.
const ENOUGH_IN_A_ROW: usize = 8;
/// The same for a script without blanks, in letters.
const ENOUGH_LETTERS: usize = 24;

/// Where a run of words counts as a place of the text that it is of.
struct Counts {
    /// Only where it stands alone between line breaks or punctuation.
    alone: bool,
    /// Only where what it stands in breaks off behind it, at its end or within one of these words, which stand there in the
    /// texts. The run lacks the last words of a short text, and where others stand in their place, as another number, it is
    /// another statement. A run that is whole by itself has none.
    broken_off: Option<Vec<usize>>,
}

/// What stands ahead of the digest of a word in a [`sealed`] text.
const SEAL: &str = "sealedword";

fn digest(word: &str) -> String {
    format!("{:x}", Sha256::digest(word))
}

/// `text` with the digest of each word in the place of a secret that the scanner of today finds in it. So the words can be
/// looked for, and the store keeps none of them.
pub fn sealed(text: &str) -> String {
    let (mut sealed, mut kept) = (String::new(), 0);
    for secret in redact_durable_text(text).detections {
        let until = secret.offset + secret.length;
        sealed += &text[kept..secret.offset];
        words(&text[secret.offset..until], false, |word| {
            sealed.extend([" ", SEAL, &digest(word), " "]);
            0
        });
        kept = until;
    }
    sealed + &text[kept..]
}

/// What is looked for of the texts of an erased memory, by its words alone: case, punctuation, line breaks and character
/// references do not tell two places apart.
pub struct ErasedWords {
    /// A number for each word of the texts, and for a [`sealed`] one by its digest.
    known: HashMap<String, usize>,
    /// The words by their numbers.
    spelled: Vec<String>,
    is_sealed: bool,
    runs: HashMap<Box<[usize]>, Counts>,
    /// How many words the runs have.
    lengths: BTreeSet<usize>,
}

impl ErasedWords {
    /// For the `texts` of a JSON array. One without a letter or a digit names nothing to look for, and neither does one of
    /// fewer than four words beside a marker of the secret scanner: the label of a secret is everybody's.
    pub fn new(texts: &str) -> serde_json::Result<Self> {
        let texts: Vec<String> = serde_json::from_str(texts)?;
        let (mut known, mut runs) = (HashMap::new(), HashMap::<Box<[usize]>, Counts>::new());
        let (mut spelled, mut is_sealed) = (Vec::new(), false);
        for text in texts {
            let (numbers, places) = words(&text, false, |word| {
                let sealed = word.strip_prefix(SEAL).filter(|digest| digest.len() == 64);
                is_sealed |= sealed.is_some();
                *known
                    .entry(sealed.unwrap_or(word).to_owned())
                    .or_insert_with(|| {
                        spelled.push(word.to_owned());
                        spelled.len() - 1
                    })
            });
            // Where each word begins that the text itself sets apart, and the end of the last.
            let apart = (0..places.len()).filter(|at| places[*at].is_apart);
            let apart: Vec<_> = apart.chain([places.len()]).collect();
            let is_long = |at: &[usize]| {
                let letters = places[at[0]..at[1]].iter().map(|word| word.letters);
                letters.sum::<usize>() >= LONG_WORD
            };
            let count = apart.len() - 1;
            if count < 4 && contains_redaction_token(&text) {
                continue;
            }
            let alone = count < 4 && !apart.windows(2).any(is_long);
            // Three in four, and never fewer than four, but for a text that has no more.
            let run = (count * 3).div_ceil(4).clamp(4, ENOUGH_IN_A_ROW);
            let least = run.min(count).max(1);
            // Of a short text each longer run as well, so that the cut leaves no word of it behind.
            let most = if run < ENOUGH_IN_A_ROW { count } else { least };
            let found = (least..=most).flat_map(|run| apart.windows(run + 1));
            for at in found {
                let (from, until) = (at[0], at[at.len() - 1]);
                let behind = numbers.get(until).filter(|_| run < ENOUGH_IN_A_ROW);
                for run in numbers[from..until].windows(ENOUGH_LETTERS.min(until - from)) {
                    let counts = runs.entry(run.into()).or_insert(Counts {
                        alone,
                        broken_off: Some(Vec::new()),
                    });
                    counts.alone &= alone;
                    match behind {
                        Some(next) => counts.broken_off.iter_mut().for_each(|it| it.push(*next)),
                        None => counts.broken_off = None,
                    }
                }
            }
        }
        let lengths = runs.keys().map(|run| run.len()).collect();
        Ok(Self {
            known,
            spelled,
            is_sealed,
            runs,
            lengths,
        })
    }

    /// What of these tells another memory that quotes one of the texts, and that none of `but` says: eight words in a row or
    /// a whole shorter text, and not the few ordinary words that two memories say by chance.
    pub fn quoted(mut self, but: &[String]) -> Self {
        self.runs.retain(|run, counts| {
            let is_enough = counts.broken_off.is_none() || run.len() >= ENOUGH_IN_A_ROW;
            counts.broken_off = None;
            is_enough && !counts.alone
        });
        for text in but {
            let number = |word: &str| self.known.get(word).copied().unwrap_or(usize::MAX);
            let (numbers, _) = words(text, false, number);
            (self.runs).retain(|run, _| !numbers.windows(run.len()).any(|at| *at == **run));
        }
        self
    }

    /// `text` with [`ERASED`] in the place of what is found, `None` where nothing is. Where the store has no room for the
    /// markers, the words go without one.
    pub fn cut(&self, text: &str) -> Option<String> {
        let mut places = self.places(text, false);
        if text.contains('\\') {
            places.extend(self.places(text, true));
        }
        places.sort_unstable();
        let cut_for = |marker: &str| {
            let (mut cut, mut kept) = (String::new(), 0);
            for (from, until) in &places {
                if kept == 0 || *from > kept {
                    cut.extend([&text[kept..*from], marker]);
                }
                kept = kept.max(*until);
            }
            cut + &text[kept..]
        };
        if places.is_empty() {
            return None;
        }
        let cut = cut_for(ERASED);
        let fits = cut.len() <= text.len().max(MAX_DURABLE_TEXT_BYTES);
        Some(if fits { cut } else { cut_for("") })
    }

    /// The JSON text `json` with each of its strings [`Self::cut`], and one that is a JSON text itself in the same way. A string
    /// without a blank is a name, as an id, a key or a state, and stays: what reads the row would not know another. One in a
    /// script without blanks is a text.
    pub fn cut_json(&self, json: &str) -> Option<String> {
        let Ok(mut value) = serde_json::from_str(json) else {
            return self.cut(json);
        };
        self.cut_value(&mut value).then(|| value.to_string())
    }

    /// [`Self::cut_json`] of a value. Answers whether anything was found.
    pub fn cut_value(&self, value: &mut Value) -> bool {
        let is_of_a_name = |letter: char| !letter.is_whitespace() && !is_unspaced(letter);
        match value {
            Value::String(name) if name.chars().all(is_of_a_name) => false,
            Value::String(text) => self.cut_json(text).map(|cut| *text = cut).is_some(),
            Value::Array(items) => {
                (items.iter_mut()).fold(false, |cut, item| self.cut_value(item) | cut)
            }
            Value::Object(members) => {
                (members.values_mut()).fold(false, |cut, member| self.cut_value(member) | cut)
            }
            _ => false,
        }
    }

    /// Where the runs stand in `text`.
    fn places(&self, text: &str, escapes: bool) -> Vec<(usize, usize)> {
        let number = |word: &str| {
            let known = self.known.get(word);
            let sealed = || self.known.get(&digest(word));
            let known = known.or_else(|| self.is_sealed.then(sealed).flatten());
            known.copied().unwrap_or(usize::MAX)
        };
        let (numbers, words) = words(text, escapes, number);
        let breaks_line = |one: char| {
            matches!(
                one,
                '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}'
            )
        };
        let ends = |mut gap: &str| {
            while let Some((one, behind)) = read(gap, escapes) {
                if breaks_line(one) || !one.is_whitespace() && one != ',' {
                    return true;
                }
                gap = behind;
            }
            false
        };
        let is_alone = |from: usize, end: usize| {
            (from == 0 || ends(&text[words[from - 1].until..words[from].from]))
                && (end == words.len() || ends(&text[words[end - 1].until..words[end].from]))
        };
        let is_cut_short =
            |at: usize| text[at..].starts_with(['…', '⋯']) || text[at..].starts_with("...");
        // At its end, or within a word that stands behind it in the texts.
        let breaks_off = |end: usize, behind: &[usize]| {
            let rest = &text[words[end - 1].until..];
            let is_begun = |next: &Place| {
                let begun = self::words(&text[next.from..next.until], escapes, |begun| {
                    let goes_on = |next: &&usize| self.spelled[**next].starts_with(begun);
                    behind.iter().filter(goes_on).count()
                });
                is_cut_short(next.until) && begun.0 != [0]
            };
            rest.trim().is_empty()
                || is_cut_short(text.len() - rest.trim_start().len())
                || words.get(end).is_some_and(is_begun)
        };
        let (mut places, mut until) = (Vec::new(), 0);
        for from in 0..words.len() {
            // The end of the words from here on that the texts know.
            until = until.max(from);
            while numbers
                .get(until)
                .is_some_and(|number| *number != usize::MAX)
            {
                until += 1;
            }
            let found = self
                .lengths
                .range(..=until - from)
                .map(|length| from + length)
                .filter(|end| {
                    let counts = self.runs.get(&numbers[from..*end]);
                    counts.is_some_and(|counts| {
                        (!counts.alone || is_alone(from, *end))
                            && (counts.broken_off.as_ref())
                                .is_none_or(|behind| breaks_off(*end, behind))
                    })
                });
            places.extend(found.map(|end| (words[from].from, words[end - 1].until)));
        }
        places
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cut(texts: &[&str], text: &str) -> Option<String> {
        let texts = serde_json::to_string(texts).unwrap();
        ErasedWords::new(&texts).unwrap().cut(text)
    }

    /// The expected texts are written by hand. Rejects a comparison of the bytes, one that takes a part of a longer word, and
    /// one that takes the references of a prompt for words.
    #[test]
    fn a_text_is_found_by_its_words() {
        let texts = [
            "Use <port> 4321 daily.",
            "hunter2-correct-horse-battery",
            "暂存环境的部署端口是四三二一",
            "Ärger im Büro bei Öl",
            "große Straße ist zu",
            "Kai la\u{327}\u{301}g ein Schiff",
            "𠀋𠀌𠀍",
        ];
        for (text, expected) in [
            ("Use <port> 4321 daily.", Some("[redacted:operator].")),
            (
                "He said: USE\n  port, 4321 daily, twice.",
                Some("He said: [redacted:operator], twice."),
            ),
            (
                "- use &lt;port&gt; 4321 daily. Go.",
                Some("- [redacted:operator]. Go."),
            ),
            (
                "use &amp;lt;port&#39; 4321 daily",
                Some("[redacted:operator]"),
            ),
            ("use port 4321 dailyish", None),
            ("reuse port 4321 daily", None),
            (
                "log in with hunter2 correct horse battery now",
                Some("log in with [redacted:operator] now"),
            ),
            (
                "我说暂存环境的部署端口是四三二一吧",
                Some("我说[redacted:operator]吧"),
            ),
            (
                "viel ÄRGER im büro bei öl",
                Some("viel [redacted:operator]"),
            ),
            (
                r#"{"said":"Use\nport\t4321 daily"}"#,
                Some(r#"{"said":"[redacted:operator]"}"#),
            ),
            ("", None),
            // References and escapes of other spellings, and a text whose own backslash is no escape.
            (
                "use&#32;port&nbsp;4321&amp;#x20;daily",
                Some("[redacted:operator]"),
            ),
            (
                r"cut at Use \u003cport\u003e 4321\tdaily",
                Some("cut at [redacted:operator]"),
            ),
            (r"use port 4321 d\aily", None),
            // The accents as letters of their own, and the sharp s in capitals.
            (
                "viel A\u{308}rger im Bu\u{308}ro bei O\u{308}l",
                Some("viel [redacted:operator]"),
            ),
            ("DIE GROSSE STRASSE IST ZU", Some("DIE [redacted:operator]")),
            // Two accents on one letter, in either order.
            (
                "am Kai la\u{301}\u{327}g ein Schiff",
                Some("am [redacted:operator]"),
            ),
            (
                "am Kai la\u{327}\u{301}g ein Schiff",
                Some("am [redacted:operator]"),
            ),
            // A letter past the first 65,536 is two escapes of JSON.
            (
                r#"{"said":"\ud840\udc0b\ud840\udc0c\ud840\udc0d"}"#,
                Some(r#"{"said":"[redacted:operator]"}"#),
            ),
        ] {
            assert_eq!(cut(&texts, text).as_deref(), expected, "{text}");
        }
        assert_eq!(cut(&["", " .\n"], "Any text."), None);
        // A script with blanks and no case: no part of a longer word.
        let hebrew = ["הפורט של השרת הוא"];
        assert_eq!(cut(&hebrew, "שהפורט של השרת הוא"), None);
        assert_eq!(
            cut(&hebrew, "כי הפורט של השרת הוא כאן").as_deref(),
            Some("כי [redacted:operator] כאן")
        );
    }

    /// The scanner's markers stand in many texts, and their labels say nothing of one memory. Rejects a search for a label,
    /// and one that a marker between two words throws off.
    #[test]
    fn a_marker_of_the_secret_scanner_is_no_word() {
        for text in ["<REDACTED:password>", "Password: <REDACTED:password>"] {
            assert_eq!(cut(&[text], &format!("He set it. {text}.")), None, "{text}");
        }
        let masked = ["The box opens with <REDACTED:password> on Mondays."];
        let found = cut(
            &masked,
            "So: the box opens with <REDACTED:token> on Mondays, he said.",
        );
        assert_eq!(found.as_deref(), Some("So: [redacted:operator], he said."));
    }

    /// What an erase stores to look for holds none of a secret that the scanner finds, and the secret is found with the words
    /// beside it all the same, also by itself. Rejects a stored text with the secret in it, a search that leaves the secret
    /// behind the words of its sentence, and one that takes another secret for it.
    #[test]
    fn a_secret_is_looked_for_by_its_digest() {
        let secret = ["AKIA", "Q7RSTUVW", "XYZ23456"].concat();
        let said = format!("The staging key is {secret} for now.");
        let sealed = sealed(&said);
        assert!(!sealed.contains("Q7RSTUVW") && sealed.starts_with("The staging key is "));
        let found = cut(
            &[&sealed],
            &format!("They say: the staging key is {secret}, for now!"),
        );
        assert_eq!(found.as_deref(), Some("They say: [redacted:operator]!"));
        let other = ["AKIA", "Z7RSTUVW", "XYZ23456"].concat();
        let another = format!("They say: the staging key is {other} for now.");
        assert_eq!(cut(&[&sealed], &another), None);
        let label = super::sealed(&format!("Key: {secret}"));
        let found = cut(&[&label], &format!("I set key={secret} there"));
        assert_eq!(found.as_deref(), Some("I set [redacted:operator] there"));
        assert_eq!(super::sealed("No secret."), "No secret.");
    }

    /// Of six words five in a row are enough, and of a long text eight, so a quotation without its first word and a prompt's
    /// line that ends early are found. Where other words stand in the place of a short text's last ones, it is another
    /// statement. What is found side by side leaves one marker. Rejects a search for the whole text, and one that takes the
    /// statement that replaced it.
    #[test]
    fn a_part_of_a_long_text_is_enough() {
        let port = ["The staging deploy port is 4321."];
        let expected = Some("They say [redacted:operator] now.");
        assert_eq!(
            cut(&port, "They say staging deploy port is 4321 now.").as_deref(),
            expected
        );
        assert_eq!(cut(&port, "They say deploy port is 4321 now."), None);
        for another in ["9876.", "9876...", "9876…"] {
            let another = format!("The staging deploy port is {another}");
            assert_eq!(cut(&port, &another), None, "{another}");
        }
        for (text, expected) in [
            ("The staging deploy port is", "[redacted:operator]"),
            (
                "The staging deploy port is… (cut)",
                "[redacted:operator]… (cut)",
            ),
            (
                "The staging deploy port is 43...",
                "[redacted:operator] 43...",
            ),
        ] {
            assert_eq!(cut(&port, text).as_deref(), Some(expected), "{text}");
        }
        // Each bound from its two sides: twelve letters or digits, eight words in a row, and 24 letters without a blank.
        assert_eq!(cut(&["12345678901"], "It is 12345678901 now."), None);
        assert!(cut(&["123456789012"], "It is 123456789012 now.").is_some());
        let han = "暂存环境的部署端口是四三二一生产环境的部署端口是五六七八";
        let part = |letters: usize| han.chars().skip(2).take(letters).collect::<String>();
        assert_eq!(cut(&[han], &format!("他说{}吧", part(23))), None);
        assert!(cut(&[han], &format!("他说{}吧", part(24))).is_some());
        let long = ["one two three four five six seven eight nine ten eleven twelve"];
        let expected = Some("x [redacted:operator] elev…");
        assert_eq!(
            cut(
                &long,
                "x two three four five six seven eight nine ten elev…"
            )
            .as_deref(),
            expected
        );
        assert_eq!(cut(&long, "x two three four five six seven eight y"), None);
        assert_eq!(
            cut(&["Use tabs, never spaces."], "Use tabs, never mix them."),
            None
        );
    }

    /// Two memories can both be headed "Use tabs." or begin alike, and neither quotes the other. A token is no such chance, and
    /// neither are eight words in a row. Rejects a memory that is taken for a quote by a heading or by the beginning of a short
    /// text, and one that is taken by words which the correction of its source still says.
    #[test]
    fn a_memory_quotes_another_by_eight_words_or_a_whole_short_text() {
        let long = "The nightly copy of the ledger goes to the harbor bucket in Oslo at noon.";
        let nine = "We ship the build on each Monday at noon.";
        let texts = [
            "Use tabs.",
            "hunter2-correct-horse-battery",
            "Ship it on Monday at noon.",
            long,
            nine,
        ];
        let texts = serde_json::to_string(&texts).unwrap();
        let but =
            ["The nightly copy of the ledger goes to the harbor bucket in Bergen.".to_owned()];
        for (text, is_quote, is_still_one) in [
            ("Use tabs.", false, false),
            ("Log in with hunter2-correct-horse-battery.", true, true),
            ("Noted: ship it on Monday at noon.", true, true),
            ("Noted: ship it on Monday at dawn.", false, false),
            ("Noted: ship it on Monday at", false, false),
            (
                "They say we ship the build on each Monday at ten.",
                true,
                true,
            ),
            (
                "They say the nightly copy of the ledger goes to Rome.",
                true,
                false,
            ),
            ("It goes to the harbor bucket in Oslo at noon.", true, true),
            ("It goes to the harbor bucket at noon.", false, false),
        ] {
            let words = || ErasedWords::new(&texts).unwrap();
            let is_in = |words: ErasedWords| words.cut(text).is_some();
            assert_eq!(is_in(words().quoted(&[])), is_quote, "{text}");
            assert_eq!(is_in(words().quoted(&but)), is_still_one, "{text}");
        }
    }

    /// Up to three ordinary words are found where nothing but punctuation or a line break stands beside them. Rejects a
    /// search for them inside a sentence about something else.
    #[test]
    fn a_short_text_is_found_where_it_stands_alone() {
        let short = ["Use tabs."];
        for (text, expected) in [
            ("Use tabs.", Some("[redacted:operator].")),
            (
                "mem_1: User stated: use tabs.",
                Some("mem_1: User stated: [redacted:operator]."),
            ),
            (
                "Rules:\nuse tabs\nno semicolons",
                Some("Rules:\n[redacted:operator]\nno semicolons"),
            ),
            (
                "The user said \"use tabs\" twice",
                Some("The user said \"[redacted:operator]\" twice"),
            ),
            ("Use tabs to switch between panes.", None),
            ("They use tabs.", None),
            ("Use tabs, then save.", None),
            ("Please&nbsp;use tabs.", None),
            ("Done&#10;use tabs.", Some("Done&#10;[redacted:operator].")),
            (
                "Rules:\rUse tabs\rNext",
                Some("Rules:\r[redacted:operator]\rNext"),
            ),
        ] {
            assert_eq!(cut(&short, text).as_deref(), expected, "{text}");
        }
    }

    /// Rejects a cut of the JSON's own bytes, which would take the `n` of an escape for a letter and break the text, and one
    /// of its names.
    #[test]
    fn a_stored_json_text_stays_json() {
        let erased = ErasedWords::new(r#"["new port 4321 now"]"#).unwrap();
        let json = r#"{"new port 4321 now":1,"units":[{"text":"a\new port 4321 now","n":2.5},"A new\n\"port\" 4321 now!"]}"#;
        let cut = r#"{"new port 4321 now":1,"units":[{"n":2.5,"text":"a\new port 4321 now"},"A [redacted:operator]!"]}"#;
        let cut: Value = serde_json::from_str(cut).unwrap();
        let of = |json: &str| serde_json::from_str::<Value>(&erased.cut_json(json).unwrap());
        assert_eq!(of(json).unwrap(), cut);
        assert_eq!(erased.cut_json(r#"["a\new port 4321 now"]"#), None);
        let named = ErasedWords::new(r#"["idle"]"#).unwrap();
        let state = r#"{"state":"idle","text":"Idle. Go."}"#;
        let cut = r#"{"state":"idle","text":"[redacted:operator]. Go."}"#;
        assert_eq!(named.cut_json(state).as_deref(), Some(cut));
        // A JSON text within one, whose names stay too, and a name with a letter of another script.
        let named = ErasedWords::new(r#"["lines","café"]"#).unwrap();
        let state =
            r#"{"inventory":"{\"lines\":[1],\"text\":\"Two lines: lines.\"}","owner":"café"}"#;
        let cut = r#"{"inventory":"{\"lines\":[1],\"text\":\"Two lines: [redacted:operator].\"}","owner":"café"}"#;
        assert_eq!(named.cut_json(state).as_deref(), Some(cut));
        assert_eq!(
            erased.cut("a new port 4321 now").as_deref(),
            Some("a [redacted:operator]")
        );
    }

    /// Rejects a cut that leaves a text which no write of the store accepts.
    #[test]
    fn a_cut_text_still_fits_the_store() {
        let erased = ErasedWords::new(r#"["Go"]"#).unwrap();
        let full = "Go.\n".repeat(MAX_DURABLE_TEXT_BYTES / 4);
        assert_eq!(
            erased.cut(&full),
            Some(".\n".repeat(MAX_DURABLE_TEXT_BYTES / 4))
        );
    }
}
