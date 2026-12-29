//! How many terms of a query a stored decision payload holds, read from the stored bytes where they decide it. The
//! payloads the bytes do not decide are left to the caller's decode, so the answer never differs from the decode's.

use std::ops::Range;

use memchr::memmem;
use portable_contract::ascii_lowering_suffices;

use crate::json_string::canonical_string_end;

/// What stands ahead of each of the two tokens in the text that the kernel writes for a decision payload.
pub(super) const SUMMARY: &[u8] = b"{\"summary\":";
pub(super) const RATIONALE: &[u8] = b",\"rationale\":";
/// What stands ahead of the names that a decision's attribution adds behind them, where it has them.
pub(super) const AUTHOR: &[u8] = b",\"author\":";
pub(super) const APPLIES_TO: &[u8] = b",\"applies_to\":";

/// Where the string tokens stand in the text that the kernel writes for a decision payload: the summary and the
/// rationale, and the author and the one principal it applies to, where it names them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Tokens {
    pub(super) summary: Range<usize>,
    pub(super) rationale: Range<usize>,
    pub(super) author: Option<Range<usize>>,
    pub(super) applies_to: Option<Range<usize>>,
}

/// The string tokens of a payload that is the text the kernel writes for a decision payload: the two texts in stored
/// order, and behind them the author and the one principal it applies to, where it names them, each string in
/// `serde_json`'s encoding. Any other text is
/// `None`. A page serves these tokens as they are stored, so the encoding is held to `serde_json`'s own bytes; the
/// term test needs no more than that each escape stands for a character no term holds.
pub(super) fn canonical_tokens(payload: &str) -> Option<Tokens> {
    let payload = payload.as_bytes();
    if !payload.starts_with(SUMMARY) {
        return None;
    }
    let summary = SUMMARY.len()..canonical_string_end(payload, SUMMARY.len())?;
    if !payload[summary.end..].starts_with(RATIONALE) {
        return None;
    }
    let start = summary.end + RATIONALE.len();
    let rationale = start..canonical_string_end(payload, start)?;
    let mut end = rationale.end;
    let mut named = [None, None];
    for (name, token) in [AUTHOR, APPLIES_TO].into_iter().zip(&mut named) {
        if payload[end..].starts_with(name) {
            let start = end + name.len();
            end = canonical_string_end(payload, start)?;
            *token = Some(start..end);
        }
    }
    let [author, applies_to] = named;
    (payload[end..] == *b"}").then_some(Tokens {
        summary,
        rationale,
        author,
        applies_to,
    })
}

/// The terms of a query, held for a search of stored bytes.
pub(super) struct PayloadTerms {
    /// A searcher for each term of ASCII.
    ascii: Vec<memmem::Finder<'static>>,
    /// Whether every term is ASCII.
    all_ascii: bool,
}

impl PayloadTerms {
    /// The terms of `query`, as [`portable_contract::query_terms`] reads them.
    pub(super) fn new(query: &str) -> Self {
        let terms = portable_contract::query_terms(query);
        let ascii: Vec<_> = (terms.iter())
            .filter(|term| term.is_ascii())
            .map(|term| memmem::Finder::new(term.as_bytes()).into_owned())
            .collect();
        Self {
            all_ascii: ascii.len() == terms.len(),
            ascii,
        }
    }

    /// What `TermMatcher::matched` answers for the payload's summary, a line feed and its rationale, or `most` where
    /// that is more, beside the end of the rationale's token, where the stored bytes decide it; `None` where they do not,
    /// and the caller decodes the payload.
    /// With `most` at 1 the search ends at the first term found.
    ///
    /// The bytes decide it for a payload in the form [`canonical_tokens`] reads for whose two texts lowering `A` to `Z`
    /// alone suffices ([`ascii_lowering_suffices`]). In such a payload every escape stands for a quote, a backslash or a
    /// control byte, none of which a term holds, since a term is letters, digits and `_`. `scratch` takes the two
    /// texts with a line feed between them and one in the place of each escape, and `A` to `Z` lowered, so it holds
    /// a term of ASCII exactly where the lowered text does; a term outside ASCII stands in no text of ASCII.
    pub(super) fn count(
        &self,
        payload: &[u8],
        most: usize,
        scratch: &mut Vec<u8>,
    ) -> Option<(usize, usize)> {
        let text = std::str::from_utf8(payload).ok()?;
        let Tokens {
            summary, rationale, ..
        } = canonical_tokens(text)?;
        if !ascii_lowering_suffices(self.all_ascii, &text[..rationale.end]) {
            return None;
        }
        scratch.clear();
        push_text(scratch, &payload[summary.start + 1..summary.end - 1]);
        scratch.push(b'\n');
        push_text(scratch, &payload[rationale.start + 1..rationale.end - 1]);
        scratch.make_ascii_lowercase();
        let found = |term: &&memmem::Finder<'_>| term.find(scratch).is_some();
        let count = self.ascii.iter().filter(found).take(most).count();
        Some((count, rationale.end))
    }
}

/// Appends the text of a canonical string token's content to `out`, with a line feed in the place of each
/// character the token escapes: `serde_json` writes an escape as two bytes, or as the six of `\u00xx`.
fn push_text(out: &mut Vec<u8>, mut content: &[u8]) {
    while let Some(at) = memchr::memchr(b'\\', content) {
        out.extend_from_slice(&content[..at]);
        out.push(b'\n');
        let escape = if content[at + 1] == b'u' { 6 } else { 2 };
        content = &content[at + escape..];
    }
    out.extend_from_slice(content);
}

#[cfg(test)]
mod tests {
    use kernel::DecisionPayload;
    use portable_contract::query_terms;
    use proptest::prelude::Strategy as _;

    use super::PayloadTerms;

    /// The payload the kernel stores for the two texts.
    fn stored(summary: &str, rationale: &str) -> Vec<u8> {
        serde_json::to_vec(&DecisionPayload {
            summary: summary.to_owned(),
            rationale: rationale.to_owned(),
        })
        .unwrap()
    }

    /// The answer the rule defines: how many of the query's terms the decoded texts, joined by a line feed and lowered
    /// whole, contain. `None` for a payload that does not decode.
    fn decoded(query: &str, payload: &[u8]) -> Option<usize> {
        let DecisionPayload { summary, rationale } = serde_json::from_slice(payload).ok()?;
        let lowered = format!("{summary}\n{rationale}").to_lowercase();
        let held = |term: &&String| lowered.contains(term.as_str());
        Some(query_terms(query).iter().filter(held).count())
    }

    fn counted(query: &str, payload: &[u8]) -> Option<usize> {
        let answered = PayloadTerms::new(query).count(payload, usize::MAX, &mut Vec::new());
        answered.map(|(count, _)| count)
    }

    /// The stored bytes answer for the payloads the kernel writes, so a search that always left them to the decode
    /// fails here. The cases share one buffer, so a search that kept what an earlier payload left in it fails too.
    #[test]
    fn the_stored_bytes_answer_for_payloads_the_kernel_writes() {
        let mut scratch = Vec::new();
        for (query, summary, rationale, expected) in [
            ("needle", "A NEEDLE here", "none", 1),
            ("needle", "nothing", "a Needle", 1),
            ("absent thread", "a Needle", "and a THREAD", 1),
            // A term counts once, in whichever text it stands.
            (
                "needle thread",
                "a needle, a needle",
                "a thread, a needle",
                2,
            ),
            // A term never reaches from the end of the summary into the rationale.
            ("needle", "the nee", "dle", 0),
            // The letter of an escape is no letter of the text: `\n` before `eedle`, `\t` before `hread`.
            ("needle", "a\needle", "", 0),
            ("thread", "", "a\thread", 0),
            ("u0001 0001 001b 1b", "a\u{1}b", "", 0),
            // An escape parts the letters on its two sides, whatever its length.
            ("needle", "nee\ndle", "nee\"dle nee\\dle nee\u{1}dle", 0),
            // What stands behind an escape of either length is text again, and so is what stands before one.
            ("ab", "\u{1}ab\u{1}", "", 1),
            ("quotes", "a \"needle\" in \\quotes\\", "", 1),
            // A text outside ASCII holds a term of ASCII in its runs of ASCII alone.
            (
                "needle",
                "CAFÉ \u{2014} a Needle\u{2019}s eye",
                "Σίσυφος",
                1,
            ),
            ("cafe", "CAFÉ \u{2014}", "", 0),
            ("ss", "Straße", "", 0),
            // A text of ASCII holds no term that has a character outside it.
            ("café cafe", "a CAFE", "", 1),
            ("café", "a CAFE", "", 0),
            ("needle", "", "", 0),
            // A query is searched for by its terms, which are lowered.
            ("NEEDLE Thread", "a needle", "", 1),
        ] {
            let payload = stored(summary, rationale);
            let case = format!("{query:?} in {summary:?} and {rationale:?}");
            assert_eq!(decoded(query, &payload), Some(expected), "{case}");
            let answered = PayloadTerms::new(query).count(&payload, usize::MAX, &mut scratch);
            assert_eq!(answered.map(|(count, _)| count), Some(expected), "{case}");
        }
        // The names of an attribution are stepped over, whatever they hold, and are no text of the payload.
        let named = r#","author":"thread \"q\"","applies_to":"thread"}"#;
        for behind in [
            named,
            r#","author":"thread"}"#,
            r#","applies_to":"thread"}"#,
            ",\"author\":\"thread \u{130}\"}",
        ] {
            let mut payload = stored("a needle", "none");
            payload.pop();
            payload.extend_from_slice(behind.as_bytes());
            assert_eq!(decoded("needle thread", &payload), Some(1), "{behind}");
            assert_eq!(counted("needle thread", &payload), Some(1), "{behind}");
        }
    }

    /// The stored bytes give no answer where lowering decides more than they show: a text with one of the two
    /// characters that lower into ASCII, in the summary or in the rationale, and a term outside ASCII against a text
    /// outside ASCII, alone or beside a term of ASCII. A search of the bytes alone answers zero for each of the six;
    /// so does one that asks the rule of the summary alone, for the two with the rationale, and one that takes a
    /// query for ASCII by one of its terms, for the last.
    #[test]
    fn the_stored_bytes_give_no_answer_where_lowering_decides() {
        for (query, summary, rationale) in [
            ("kelvin", "300 \u{212A}elvin", ""),
            ("taxi", "TAX\u{130}", ""),
            ("café", "CAFÉ", ""),
            ("kelvin", "", "300 \u{212A}elvin"),
            ("taxi", "none", "TAX\u{130}"),
            ("thread café", "CAFÉ", ""),
        ] {
            let payload = stored(summary, rationale);
            let case = format!("{query:?} in {summary:?} and {rationale:?}");
            assert_eq!(decoded(query, &payload), Some(1), "{case}");
            assert_eq!(counted(query, &payload), None, "{case}");
        }
    }

    /// A payload in another form than the kernel's is left to the decode, whether it decodes or not: what holds of a
    /// payload that does not decode is the caller's to say.
    #[test]
    fn a_payload_in_another_form_is_left_to_the_decode() {
        for other in [
            &b"{\"rationale\":\"needle\",\"summary\":\"needle\"}"[..],
            b"{ \"summary\":\"needle\",\"rationale\":\"\"}",
            b"{\"summary\":\"needle\",\"rationale\":\"\"} ",
            b"{\"summary\":\"needle\",\"rationale\":\"\",\"more\":1}",
            b"{\"summary\":\"needle\",\"rationale\":\"\",\"author\":1}",
            b"{\"summary\":\"needle\",\"rationale\":\"\",\"applies_to\":\"a\",\"author\":\"a\"}",
            b"{\"summary\":\"needle\",\"rationale\":\"\",\"author\":\"a\",\"author\":\"a\"}",
            b"{\"summary\":\"\\u006eeedle\",\"rationale\":\"\"}",
            b"{\"summary\":\"needle\\/\",\"rationale\":\"\"}",
            b"{\"summary\":\"needle\x01\",\"rationale\":\"\"}",
            b"{\"summary\":\"needle\xff\",\"rationale\":\"\"}",
            b"{\"summary\":\"needle\",\"rationale\":\"",
            b"",
        ] {
            assert_eq!(counted("needle", other), None, "{}", other.escape_ascii());
        }
    }

    /// Text of pieces that meet the rule's edges: letter cases, characters a payload escapes beside the letters an
    /// escape is written with, and characters whose lowering changes their bytes, their count or by their place.
    fn text() -> impl proptest::strategy::Strategy<Value = String> {
        let piece = proptest::sample::select(vec![
            "needle", "Needle", "NEEDLE", "nee", "dle", "n", "t", "u", "b", "f", "r", "x_y", "_",
            "42", "0041", "u0041", "i", "I", "k", "K", "ss", " ", " ", "\n", "\t", "\r", "\"",
            "\\", "\u{1}", "\u{1f}", "\u{7f}", "/", "é", "É", "Σ", "σ", "ς", "\u{130}", "\u{212A}",
            "ı", "\u{307}", "ß", "ẞ", "ǅ", "\u{2014}", "\u{2019}", "😀",
        ]);
        let piece = proptest::prop_oneof![
            8 => piece.prop_map(str::to_owned),
            1 => proptest::prelude::any::<char>().prop_map(String::from),
        ];
        proptest::collection::vec(piece, 0..12).prop_map(|pieces| pieces.concat())
    }

    proptest::proptest! {
        /// For the payload the kernel writes for any two texts, an answer of the stored bytes is the decoded text's
        /// count, or `most` where that is less. A text of ASCII is always answered for.
        #[test]
        fn an_answer_of_the_stored_bytes_is_the_decoded_texts(
            query in text(),
            summary in text(),
            rationale in text(),
            author in text(),
            most in 1_usize..6,
        ) {
            let mut payload = stored(&summary, &rationale);
            payload.pop();
            let author = serde_json::json!(author);
            payload.extend_from_slice(format!(r#","author":{author}}}"#).as_bytes());
            let terms = PayloadTerms::new(&query);
            let answered = terms.count(&payload, most, &mut Vec::new());
            let answered = answered.map(|(count, _)| count);
            let expected = decoded(&query, &payload).map(|count| count.min(most));
            proptest::prop_assert!(
                answered == expected
                    || (answered.is_none() && !(summary.is_ascii() && rationale.is_ascii())),
                "{query:?}: {answered:?} for {expected:?}"
            );
        }

        /// For any bytes built of the payload's own syntax, an answer of the stored bytes is that of a payload that
        /// decodes. The two members' names and marks stand in place, so that many of the payloads have the form the
        /// bytes answer for.
        #[test]
        fn an_answer_for_any_bytes_is_that_of_a_payload_that_decodes(
            texts in proptest::array::uniform2(proptest::collection::vec(
                proptest::prop_oneof![
                    12 => proptest::sample::select(vec![
                        "needle", "Needle", "nee", "dle", "\\n", "\\\"", "\\\\", "\\u0001", "\\u0041", "\\u00e9",
                        "\\/", "\\", "\"", "\",\"rationale\":\"", "}", " ", "\u{1}", "é", "\u{212A}",
                    ]).prop_map(|part| part.as_bytes().to_vec()),
                    1 => proptest::prelude::any::<u8>().prop_map(|byte| vec![byte]),
                ],
                0..5,
            )),
        ) {
            let [summary, rationale] = texts.map(|parts| parts.concat());
            let payload = [&b"{\"summary\":\""[..], &summary, b"\",\"rationale\":\"", &rationale, b"\"}"].concat();
            for query in ["needle", "eedle", "u0001 0041"] {
                if let Some(answered) = counted(query, &payload) {
                    proptest::prop_assert_eq!(Some(answered), decoded(query, &payload));
                }
            }
        }
    }
}
