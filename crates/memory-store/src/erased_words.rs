//! The words of a memory that an operator erased, and how they are found in what a session keeps.

use std::collections::{BTreeSet, HashMap};

use serde_json::Value;

/// What stands in the place of words that an erase took, as in the memory's own row.
pub const ERASED: &str = "[redacted:operator]";

/// The character references that a stored prompt writes for a character of the text, behind their `&`.
const REFERENCES: [&str; 6] = ["lt;", "gt;", "quot;", "apos;", "#39;", "#34;"];

/// Where a word stands in a text. In a script that writes no blank between words each letter is a word, since nothing tells
/// where its words end.
struct Place {
    from: usize,
    until: usize,
    letters: usize,
    /// Something that is no letter or digit stands ahead of it, or nothing at all.
    is_apart: bool,
}

/// The words of `text`: what `number` says of each in lower case, and its place. With `escapes`, a backslash and the
/// character behind it stand between words, as in JSON that a text quotes.
fn words(
    text: &str,
    escapes: bool,
    mut number: impl FnMut(&str) -> usize,
) -> (Vec<usize>, Vec<Place>) {
    let (mut numbers, mut places) = (Vec::new(), Vec::<Place>::new());
    let (mut word, mut goes_on, mut is_apart) = (String::new(), false, true);
    let mut rest = text;
    while let Some(character) = rest.chars().next() {
        let ascii = rest.bytes().take_while(u8::is_ascii_alphanumeric).count();
        let from = text.len() - rest.len();
        let piece;
        (piece, rest) = rest.split_at(ascii.max(character.len_utf8()));
        if character.is_alphanumeric() {
            let lower = character.to_lowercase().next().unwrap_or(character);
            let is_spaced = ascii > 0 || lower.is_numeric() || lower.is_lowercase();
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
            place.until = from + piece.len();
            place.letters += ascii.max(1);
            if ascii > 0 {
                let begun = word.len();
                word.push_str(piece);
                word[begun..].make_ascii_lowercase();
            } else {
                word.extend(character.to_lowercase());
            }
            (goes_on, is_apart) = (is_spaced, false);
            continue;
        }
        (goes_on, is_apart) = (false, true);
        if character == '&' {
            while let Some(behind) = rest.strip_prefix("amp;") {
                rest = behind;
            }
            rest = (REFERENCES.iter())
                .find_map(|reference| rest.strip_prefix(reference))
                .unwrap_or(rest);
        } else if character == '\\' && escapes {
            rest = rest.strip_prefix(|_: char| true).unwrap_or(rest);
        }
    }
    if !word.is_empty() {
        numbers.push(number(&word));
    }
    (numbers, places)
}

/// A text from four words on is looked for inside a longer sentence. So is one with a word of this many letters, as a token
/// or a sentence in a script without blanks. Any other is ordinary words, which say something else beside other words.
const LONG_WORD: usize = 12;
/// How many words in a row of a longer text are enough: a quotation leaves some out at its ends, and a prompt cuts a line
/// short.
const ENOUGH_IN_A_ROW: usize = 8;

/// What is looked for of the texts of an erased memory, by its words alone: case, punctuation, line breaks and character
/// references do not tell two places apart.
pub struct ErasedWords {
    /// A number for each word of the texts.
    known: HashMap<String, usize>,
    /// The runs of words that are looked for, and whether one counts only where it stands alone between line breaks or
    /// punctuation.
    runs: HashMap<Box<[usize]>, bool>,
    /// How many words the runs have.
    lengths: BTreeSet<usize>,
}

impl ErasedWords {
    /// For the `texts` of a JSON array. One without a letter or a digit names nothing to look for.
    pub fn new(texts: &str) -> serde_json::Result<Self> {
        let texts: Vec<String> = serde_json::from_str(texts)?;
        let (mut known, mut runs) = (HashMap::new(), HashMap::<Box<[usize]>, bool>::new());
        for text in texts {
            let (numbers, places) = words(&text, false, |word| {
                let next = known.len();
                *known.entry(word.to_owned()).or_insert(next)
            });
            // Where each word begins that the text itself sets apart, and the end of the last.
            let apart = (0..places.len()).filter(|at| places[*at].is_apart);
            let apart: Vec<_> = apart.chain([places.len()]).collect();
            let is_long = |at: &[usize]| {
                let letters = places[at[0]..at[1]].iter().map(|word| word.letters);
                letters.sum::<usize>() >= LONG_WORD
            };
            let count = apart.len() - 1;
            let alone = count < 4 && !apart.windows(2).any(is_long);
            // Three in four, and never fewer than four, but for a text that has no more.
            let run = (count * 3).div_ceil(4).clamp(4, ENOUGH_IN_A_ROW);
            for at in apart.windows(run.min(count).max(1) + 1) {
                (runs.entry(numbers[at[0]..at[at.len() - 1]].into()))
                    .and_modify(|one| *one &= alone)
                    .or_insert(alone);
            }
        }
        let lengths = runs.keys().map(|run| run.len()).collect();
        Ok(Self {
            known,
            runs,
            lengths,
        })
    }

    /// `text` with [`ERASED`] in the place of what is found, `None` where nothing is. A JSON text is cut in each of its
    /// strings, and stays one.
    pub fn cut(&self, text: &str) -> Option<String> {
        if text.starts_with(['{', '['])
            && let Ok(mut value) = serde_json::from_str(text)
        {
            return self.cut_value(&mut value).then(|| value.to_string());
        }
        let mut places = self.places(text, false);
        if text.contains('\\') {
            places.extend(self.places(text, true));
        }
        places.sort_unstable();
        let (mut cut, mut kept) = (String::new(), 0);
        for (from, until) in places {
            if kept == 0 || from > kept {
                cut.extend([&text[kept..from], ERASED]);
            }
            kept = kept.max(until);
        }
        (kept > 0).then(|| cut + &text[kept..])
    }

    fn cut_value(&self, value: &mut Value) -> bool {
        match value {
            Value::String(text) => self.cut(text).map(|cut| *text = cut).is_some(),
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
        let number = |word: &str| self.known.get(word).copied().unwrap_or(usize::MAX);
        let (numbers, words) = words(text, escapes, number);
        let ends = |gap: &str| {
            gap.chars()
                .any(|one| one == '\n' || !one.is_whitespace() && one != ',')
        };
        let is_alone = |from: usize, end: usize| {
            (from == 0 || ends(&text[words[from - 1].until..words[from].from]))
                && (end == words.len() || ends(&text[words[end - 1].until..words[end].from]))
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
            let ends = self
                .lengths
                .range(..=until - from)
                .map(|length| from + length);
            let found = ends.filter(|end| {
                let alone = self.runs.get(&numbers[from..*end]);
                alone.is_some_and(|alone| !alone || is_alone(from, *end))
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
        ] {
            assert_eq!(cut(&texts, text).as_deref(), expected, "{text}");
        }
        assert_eq!(cut(&["", " .\n"], "Any text."), None);
    }

    /// Of six words five in a row are enough, and of a long text eight, so a quotation without its first word and a prompt's
    /// line that ends early are found. What is found side by side leaves one marker. Rejects a search for the whole text.
    #[test]
    fn a_part_of_a_long_text_is_enough() {
        let port = ["The staging deploy port is 4321."];
        let expected = Some("They say [redacted:operator] now.");
        assert_eq!(
            cut(&port, "They say staging deploy port is 4321 now.").as_deref(),
            expected
        );
        assert_eq!(cut(&port, "They say deploy port is 4321 now."), None);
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
        ] {
            assert_eq!(cut(&short, text).as_deref(), expected, "{text}");
        }
    }

    /// Rejects a cut of the JSON's own bytes, which would take the `n` of an escape for a letter and break the text.
    #[test]
    fn a_stored_json_text_stays_json() {
        let erased = ErasedWords::new(r#"["new port 4321 now"]"#).unwrap();
        let json = r#"{"new port 4321 now":1,"units":[{"text":"a\new port 4321 now","n":2.5},"A new\n\"port\" 4321 now!"]}"#;
        let cut = r#"{"new port 4321 now":1,"units":[{"n":2.5,"text":"a\new port 4321 now"},"A [redacted:operator]!"]}"#;
        let cut: Value = serde_json::from_str(cut).unwrap();
        let of = |json: &str| serde_json::from_str::<Value>(&erased.cut(json).unwrap());
        assert_eq!(of(json).unwrap(), cut);
        assert_eq!(erased.cut(r#"["a\new port 4321 now"]"#), None);
        assert_eq!(
            erased.cut("a new port 4321 now").as_deref(),
            Some("a [redacted:operator]")
        );
    }
}
