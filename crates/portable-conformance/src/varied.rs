//! An answer line as a later build of version 1 may send it, behind the lines a client discards.
//!
//! Answers are open, and a provider of release 1 sends none of what a client must pass over, so a client that the
//! release's lines alone have tested has never met a member it does not know. TLS keeps its extension points in
//! use by sending reserved values that every peer must ignore (RFC 8701); [`varied`] does the same for a far end.

use serde_json::{Value, json};

/// Lines a client discards: a refusal under no request id, one under an id no request holds, an object that is no
/// answer, a list, bytes that are no UTF-8, text that is no JSON and an empty line.
const DISCARDED: &[u8] = b"{\"refusal\":\"malformed_request\"}\n{\"request_id\":\"varied\",\"refusal\":\"malformed_request\"}\n{}\n[]\n\xff\nvaried\n\n";

/// The opening of a varied line: a member no client reads, with a value a JSON library may refuse, which is a
/// lone surrogate, a number past every width and a name that stands twice.
const UNREAD: &[u8] = b" {\"varied_unread\"\t:\t[\"\\ud800\",1e400,{\"a\":1,\"a\":2}]\t,";

/// Gives each object two members that release 1 does not define, ahead of its own and behind them, each word
/// that is its own fallback an unknown spelling, and the capabilities and their operations entries a client drops.
fn vary(value: &mut Value) {
    let Value::Object(members) = value else {
        return value.as_array_mut().into_iter().flatten().for_each(vary);
    };
    for (name, member) in members.iter_mut() {
        let own_fallback = matches!(
            (name.as_str(), member.as_str()),
            ("outcome", Some("unavailable"))
                | ("freshness", Some("stale"))
                | ("label", Some("disputed"))
        );
        if own_fallback {
            *member = json!("varied_word");
        }
        match member.as_array_mut() {
            Some(entries) if name == "capabilities" || name == "operations" => {
                entries.extend([json!("varied_word"), json!(7), json!({"source": "varied"})]);
            }
            _ => {}
        }
        vary(member);
    }
    let decoy = json!({"request_id": "varied", "refusal": "varied", "outcome": "content"});
    members.insert("aa_varied".to_owned(), decoy.clone());
    members.insert("zz_varied".to_owned(), decoy);
}

/// The lines a later build of version 1 may send where a build of release 1 sends `line`, which a client reads as
/// it reads `line`: the keys in another order, white space between the tokens, each second letter and digit of a
/// string as its escape, members and words it does not know, and ahead of them lines it discards. A line that
/// holds no object stays as it is.
pub(crate) fn varied(line: &[u8]) -> Vec<u8> {
    let Ok(mut answer @ Value::Object(_)) = serde_json::from_slice::<Value>(line) else {
        return line.to_vec();
    };
    vary(&mut answer);
    let spaced = serde_json::to_vec_pretty(&answer).expect("a value of JSON is written");
    let mut lines = [DISCARDED, UNREAD].concat();
    // `escape` counts the bytes still to come of an escape that the line already holds, which stay as they are.
    let (mut quoted, mut escape) = (false, 0);
    // The opening brace is `UNREAD`'s, and the line feeds between the tokens become carriage returns.
    for (at, &byte) in spaced.iter().enumerate().skip(1) {
        let escaped = escape > 0;
        escape = match byte {
            _ if escaped => escape - 1,
            b'\\' if spaced.get(at + 1) == Some(&b'u') => 5,
            b'\\' => 1,
            _ => 0,
        };
        quoted ^= byte == b'"' && !escaped;
        if byte == b'\n' {
            lines.push(b'\r');
        } else if quoted && !escaped && at % 2 == 0 && byte.is_ascii_alphanumeric() {
            lines.extend(format!("\\u{byte:04X}").bytes());
        } else {
            lines.push(byte);
        }
    }
    lines.extend(b" \r\n");
    lines
}

#[cfg(test)]
mod tests {
    use portable_contract::{ReadAnswer, decode_answer};
    use serde_json::json;

    use super::varied;

    /// The varied line reads as the line it varies also where a string holds escapes of its own: a backslash
    /// ahead of letters and digits, a quote, a control character and characters beyond ASCII. A pass that
    /// writes the escape of a letter inside an escape, or that loses its count behind an escaped backslash,
    /// fails it.
    #[test]
    fn a_varied_line_reads_as_its_line_where_its_strings_hold_escapes() {
        let text = "a\\u0041 \\n \"q\" \u{1} \u{7f} \u{e9} \u{1F600} 9\\";
        let answer = json!({"request_id": text, "outcome": "changed", "key": text, "revision": 7});
        let line = answer.to_string();
        let lines = varied(line.as_bytes());
        let mut ahead = lines.split(|&byte| byte == b'\n').rev();
        let last = ahead.nth(1).expect("the varied line stands last");
        let read = |line: &[u8]| decode_answer::<ReadAnswer>(line).expect("an answer of Read");
        assert_eq!(read(last), read(line.as_bytes()));
        assert!(last.windows(2).filter(|pair| pair == b"\\u").count() > 20);
        assert!(ahead.all(|discarded| {
            decode_answer::<ReadAnswer>(discarded)
                .is_none_or(|answer| answer.request_id.as_deref() != Some(text))
        }));
    }
}
