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
/// it reads `line`: the keys in another order, white space between the tokens, members and words it does not
/// know, and ahead of them lines it discards. A line that holds no object stays as it is.
pub(crate) fn varied(line: &[u8]) -> Vec<u8> {
    let Ok(mut answer @ Value::Object(_)) = serde_json::from_slice::<Value>(line) else {
        return line.to_vec();
    };
    vary(&mut answer);
    let spaced = serde_json::to_vec_pretty(&answer).expect("a value of JSON is written");
    // The line feeds between the tokens become carriage returns, and the opening brace is `UNREAD`'s.
    let on_one_line = spaced
        .iter()
        .skip(1)
        .map(|&byte| if byte == b'\n' { b'\r' } else { byte });
    let mut lines = [DISCARDED, UNREAD].concat();
    lines.extend(on_one_line);
    lines.extend(b" \r\n");
    lines
}
