//! Prototype of the outside seat h79: the count of a query's terms in a stored decision payload, read from the
//! stored bytes where they decide it. A search engine runs a cheap test over the bytes it holds before it pays
//! for the exact one; here the cheap test is exact for the payloads it answers, and the others take the walk's
//! own decode.

use memchr::memmem;

use crate::json_string::canonical_string_end;

/// The terms from which [`portable_contract::TermMatcher`] reads a text once through its automaton, which lowers
/// no text of ASCII: such a query takes the decode.
const AUTOMATON_TERMS: usize = 40;

/// The UTF-8 bytes of the two characters outside ASCII whose lowering holds an ASCII letter: `İ` (U+0130) lowers
/// to `i` and a combining dot, and the Kelvin sign (U+212A) to `k`. A text that holds one can hold a term of
/// ASCII where its bytes do not.
const LOWERS_INTO_ASCII: [&[u8]; 2] = [&[0xC4, 0xB0], &[0xE2, 0x84, 0xAA]];

/// The terms of a query, held for a search of stored bytes.
pub(crate) struct StoredTerms {
    /// A searcher for each term of ASCII alone.
    ascii: Vec<memmem::Finder<'static>>,
    /// Whether a term holds a character outside ASCII.
    wide: bool,
    /// Whether the query holds [`AUTOMATON_TERMS`] terms or more.
    many: bool,
    lowers_into_ascii: [memmem::Finder<'static>; 2],
}

impl StoredTerms {
    /// The terms of `query`, as [`portable_contract::query_terms`] reads them.
    pub(crate) fn new(query: &str) -> Self {
        let terms = portable_contract::query_terms(query);
        let ascii = terms
            .iter()
            .filter(|term| term.is_ascii())
            .map(|term| memmem::Finder::new(term.as_bytes()).into_owned())
            .collect();
        Self {
            ascii,
            wide: terms.iter().any(|term| !term.is_ascii()),
            many: terms.len() >= AUTOMATON_TERMS,
            lowers_into_ascii: LOWERS_INTO_ASCII.map(memmem::Finder::new),
        }
    }

    /// What `TermMatcher::matched` answers for the payload's summary, a line feed and its rationale, where the
    /// stored bytes decide it; `None` where they do not, and the caller decodes the payload.
    ///
    /// The bytes decide it for a payload in the form the kernel writes, which [`canonical_string_end`] reads: the
    /// two fields in stored order, each string as `serde_json` encodes it. Such a payload decodes, and in its
    /// tokens every escape stands for a quote, a backslash or a control byte, none of which a term holds, since
    /// a term is letters, digits and `_`. `scratch` takes the two texts with a line feed between them and one
    /// for each escape, and `A` to `Z` lowered, so it holds a term of ASCII exactly where the lowered text does:
    ///
    /// - a text of ASCII alone lowers to those bytes, and holds no term that has a character outside ASCII;
    /// - any other text lowers character by character, and outside the two of [`LOWERS_INTO_ASCII`] a character
    ///   outside ASCII lowers to characters outside ASCII, whatever their count, so the runs of ASCII in the
    ///   lowered text are the lowered runs of ASCII in the text. Such a text is answered only where every term
    ///   is ASCII and it holds neither of the two.
    ///
    /// A payload in another form, one that is not UTF-8, and a query of [`AUTOMATON_TERMS`] terms or more answer
    /// `None`.
    pub(crate) fn count(&self, payload: &[u8], scratch: &mut Vec<u8>) -> Option<usize> {
        const SUMMARY: &[u8] = b"{\"summary\":";
        const RATIONALE: &[u8] = b",\"rationale\":";
        if self.many || !payload.starts_with(SUMMARY) {
            return None;
        }
        let summary_end = canonical_string_end(payload, SUMMARY.len())?;
        if !payload[summary_end..].starts_with(RATIONALE) {
            return None;
        }
        let rationale_start = summary_end + RATIONALE.len();
        let rationale_end = canonical_string_end(payload, rationale_start)?;
        if payload[rationale_end..] != *b"}" {
            return None;
        }
        if !payload.is_ascii()
            && (self.wide
                || std::str::from_utf8(payload).is_err()
                || (self.lowers_into_ascii.iter()).any(|special| special.find(payload).is_some()))
        {
            return None;
        }
        scratch.clear();
        push_text(scratch, &payload[SUMMARY.len() + 1..summary_end - 1]);
        scratch.push(b'\n');
        push_text(scratch, &payload[rationale_start + 1..rationale_end - 1]);
        scratch.make_ascii_lowercase();
        Some(
            (self.ascii.iter())
                .filter(|term| term.find(scratch).is_some())
                .count(),
        )
    }
}

/// Appends the text of a canonical string token's content to `out`, with a line feed in the place of each
/// character the token escapes: `serde_json` writes an escape as two bytes, or as the six of `\u00xx`.
fn push_text(out: &mut Vec<u8>, mut content: &[u8]) {
    while let Some(at) = memchr::memchr(b'\\', content) {
        out.extend_from_slice(&content[..at]);
        out.push(b'\n');
        let escape = if content.get(at + 1) == Some(&b'u') {
            6
        } else {
            2
        };
        content = content.get(at + escape..).unwrap_or_default();
    }
    out.extend_from_slice(content);
}

#[cfg(test)]
mod tests {
    use proptest::prelude::Strategy as _;

    use super::{AUTOMATON_TERMS, StoredTerms};

    /// The payload the kernel stores for the two texts.
    fn stored(summary: &str, rationale: &str) -> Vec<u8> {
        serde_json::to_vec(&kernel::DecisionPayload {
            summary: summary.to_string(),
            rationale: rationale.to_string(),
        })
        .unwrap()
    }

    /// The count the rule defines, which the walk's own test takes through the matcher: how many of the query's
    /// terms the decoded texts, with a line feed between them and lowered whole, contain.
    fn decoded_count(query: &str, payload: &[u8]) -> Option<usize> {
        let kernel::DecisionPayload { summary, rationale } =
            serde_json::from_slice(payload).ok()?;
        let lowered = format!("{summary}\n{rationale}").to_lowercase();
        let terms = portable_contract::query_terms(query);
        Some(
            (terms.iter())
                .filter(|term| lowered.contains(term.as_str()))
                .count(),
        )
    }

    fn count(query: &str, payload: &[u8]) -> Option<usize> {
        StoredTerms::new(query).count(payload, &mut Vec::new())
    }

    /// The stored bytes answer for the payloads the kernel writes, so a search that always left the count to the
    /// decode would fail here: text of ASCII in either letter case, with the characters `serde_json` escapes
    /// beside a term's letters, and text outside ASCII under a query of ASCII terms.
    #[test]
    fn the_stored_bytes_answer_the_matchers_count_for_payloads_the_kernel_writes() {
        let cases: [(&str, &str, &str, usize); 9] = [
            ("needle", "A NEEDLE here", "none", 1),
            ("needle thread", "a Needle", "and a THREAD", 2),
            // A term never reaches across the end of the summary into the rationale.
            ("needle", "the nee", "dle", 0),
            // The letter of an escape is no letter of the text: `\n` before `eedle`, `\t` before `hread`.
            ("needle thread", "a\needle", "a\thread", 0),
            ("needle", "a \"needle\" in \\quotes\\", "", 1),
            ("u0001 0001", "a\u{1}b", "", 0),
            // A text outside ASCII holds a term of ASCII in its runs of ASCII alone.
            ("needle caf", "CAFÉ — a Needle’s eye", "Σίσυφος", 2),
            ("ss", "Straße", "STRASSE", 1),
            ("needle", "", "", 0),
        ];
        for (query, summary, rationale, expected) in cases {
            let payload = stored(summary, rationale);
            assert_eq!(
                decoded_count(query, &payload),
                Some(expected),
                "{query:?} {summary:?}"
            );
            assert_eq!(
                count(query, &payload),
                Some(expected),
                "{query:?} {summary:?}"
            );
        }
    }

    /// Where lowering decides more than the bytes show, the stored bytes give no answer: a text with one of the
    /// two characters that lower into ASCII, a term outside ASCII against a text outside ASCII, and a query of
    /// as many terms as the matcher's automaton takes. The first two cases are counts a search of the bytes
    /// would get wrong.
    #[test]
    fn the_stored_bytes_give_no_answer_where_lowering_decides() {
        let kelvin = stored("300 \u{212A}elvin", "");
        assert_eq!(decoded_count("kelvin", &kelvin), Some(1));
        assert_eq!(count("kelvin", &kelvin), None);
        let dotted = stored("\u{130}stanbul", "");
        assert_eq!(decoded_count("stanbul i", &dotted), Some(1));
        assert_eq!(count("stanbul i", &dotted), None);
        let upper = stored("CAFÉ", "");
        assert_eq!(decoded_count("café", &upper), Some(1));
        assert_eq!(count("café", &upper), None);
        // A text of ASCII holds no term that has a character outside it.
        assert_eq!(count("café cafe", &stored("a CAFE", "")), Some(1));
        let many: Vec<String> = (0..AUTOMATON_TERMS)
            .map(|term| format!("t{term:02}"))
            .collect();
        assert_eq!(count(&many.join(" "), &stored("t00 t01", "")), None);
        assert_eq!(count(&many[1..].join(" "), &stored("t00 t01", "")), Some(1));
    }

    /// A payload in another form than the kernel's, whether it decodes or not, is left to the decode: the test
    /// of a payload that does not decode is the walk's, which holds it.
    #[test]
    fn a_payload_in_another_form_is_left_to_the_decode() {
        let others: [&[u8]; 9] = [
            b"{\"rationale\":\"needle\",\"summary\":\"needle\"}",
            b"{ \"summary\":\"needle\",\"rationale\":\"\"}",
            b"{\"summary\":\"needle\",\"rationale\":\"\"} ",
            b"{\"summary\":\"needle\",\"rationale\":\"\",\"more\":1}",
            b"{\"summary\":\"\\u006eeedle\",\"rationale\":\"\"}",
            b"{\"summary\":\"needle\\/\",\"rationale\":\"\"}",
            b"{\"summary\":\"needle\x01\",\"rationale\":\"\"}",
            b"{\"summary\":\"needle\xff\",\"rationale\":\"\"}",
            b"{\"summary\":\"needle\",\"rationale\":\"",
        ];
        for payload in others {
            assert_eq!(
                count("needle", payload),
                None,
                "{}",
                String::from_utf8_lossy(payload)
            );
        }
    }

    /// The ground of the search of a text outside ASCII: outside `İ` and the Kelvin sign, no character outside
    /// ASCII lowers into ASCII, alone or inside a word, where `str::to_lowercase` reads a sigma by its place.
    /// The table is the toolchain's, so a release of Unicode that adds such a character fails this test.
    #[test]
    fn two_characters_outside_ascii_lower_into_ascii_and_no_other() {
        for code in 0x80..=u32::from(char::MAX) {
            let Some(character) = char::from_u32(code) else {
                continue;
            };
            let lowers_into_ascii = character.to_lowercase().any(|lowered| lowered.is_ascii());
            assert_eq!(
                lowers_into_ascii,
                matches!(character, '\u{130}' | '\u{212A}'),
                "U+{code:04X}"
            );
            if !lowers_into_ascii {
                let lowered = format!("A{character}B{character}").to_lowercase();
                let ascii: String = lowered.chars().filter(char::is_ascii).collect();
                assert_eq!(ascii, "ab", "U+{code:04X}");
            }
        }
    }

    /// Pieces of text that meet the rule's edges: letter cases, the escaped characters beside letters an escape
    /// is written with, and characters whose lowering changes their bytes, their count or their place's reading.
    fn pieces() -> impl proptest::strategy::Strategy<Value = String> {
        let chosen = proptest::sample::select(vec![
            "needle", "Needle", "NEEDLE", "nee", "dle", "n", "t", "u", "b", "f", "r", "x_y", "_",
            "42", "0041", "u0041", "i", "I", "k", "K", "ss", " ", " ", "\n", "\t", "\r", "\"",
            "\\", "\u{1}", "\u{1f}", "\u{7f}", "/", "é", "É", "Σ", "σ", "ς", "\u{130}", "\u{212A}",
            "ı", "\u{307}", "ß", "ẞ", "ǅ", "—", "’", "😀",
        ]);
        proptest::collection::vec(
            proptest::prop_oneof![
                8 => chosen.prop_map(str::to_string),
                1 => proptest::prelude::any::<char>().prop_map(String::from),
            ],
            0..12,
        )
        .prop_map(|pieces| pieces.concat())
    }

    proptest::proptest! {
        /// For any query and any two texts, the stored bytes of the payload the kernel writes answer the count
        /// of the walk's own test or nothing.
        #[test]
        fn an_answer_of_the_stored_bytes_is_the_count_of_the_decoded_text(
            query in pieces(),
            summary in pieces(),
            rationale in pieces(),
        ) {
            let payload = stored(&summary, &rationale);
            let expected = decoded_count(&query, &payload);
            let answered = count(&query, &payload);
            proptest::prop_assert!(answered.is_none() || answered == expected, "{answered:?} for {expected:?}");
            // A text of ASCII is always answered, so the property holds it to the count.
            if payload.is_ascii() {
                proptest::prop_assert_eq!(answered, expected);
            }
        }

        /// For any bytes built of the payload's own syntax, an answer of the stored bytes is the count of a
        /// payload that decodes.
        #[test]
        fn an_answer_for_any_bytes_is_the_count_of_a_payload_that_decodes(
            parts in proptest::collection::vec(
                proptest::prop_oneof![
                    proptest::sample::select(vec![
                        "{\"summary\":", ",\"rationale\":", "}", "{", "\"", "\"needle\"", "\"\"", "\\n", "\\\"",
                        "\\\\", "\\u0001", "\\u0041", "\\u00e9", "\\/", "needle", "Needle", " ", ",", ":",
                        "\u{1}", "é", "\u{212A}",
                    ]).prop_map(|part| part.as_bytes().to_vec()),
                    proptest::prelude::any::<u8>().prop_map(|byte| vec![byte]),
                ],
                0..10,
            ),
        ) {
            let payload = parts.concat();
            if let Some(answered) = count("needle", &payload) {
                proptest::prop_assert_eq!(decoded_count("needle", &payload), Some(answered));
            }
        }
    }
}
