//! The answer line of a program or of a gateway, held to what its decoding keeps.

use portable_contract::{Answer, Gap, decode_answer};
use serde::Serialize;
use serde::de::{Deserializer, MapAccess, Visitor};
use serde_json::Value;
use serde_json::value::RawValue;

/// The answer `line` holds, which must encode back to the line's own JSON value. `whose` names in the error who wrote
/// the line, and the error names the first member or entry that the decoding does not keep by its path. The caller
/// names the party that failed.
pub(crate) fn decoded<A: Answer + Serialize>(line: &[u8], whose: &str) -> Result<A, String> {
    let answer: A = decode_answer(line).ok_or_else(|| format!("{whose} answer does not decode"))?;
    let read = || serde_json::from_slice::<&RawValue>(line);
    let kept = serde_json::to_value(&answer)
        .or_else(|_| serde_json::to_value(decode_answer::<A>(sent("", read()?, 3).as_bytes())))
        .map_err(|cause| format!("{whose} answer does not encode: {cause}"))?;
    if serde_json::from_slice::<Value>(line).is_ok_and(|read| read == kept) {
        return Ok(answer);
    }
    let place = (read().ok())
        .and_then(|line| dropped(line, &kept))
        .filter(|place| !place.is_empty())
        .map(|place| format!(", first at `{}`", place.strip_prefix('.').unwrap_or(&place)))
        .unwrap_or_default();
    Err(format!(
        "{whose} answer holds what its decoding does not keep{place}"
    ))
}

/// The text of `line`, the value of the member `name`, with a word that is sent in the place of each one that decodes
/// to a fallback which is never encoded. An answer with such a word encodes to nothing, and the text's does. It looks
/// `depth` values deep, where such words stand, so a line's own nesting sets no bound of its own.
fn sent(name: &str, line: &RawValue, depth: u32) -> String {
    let unknown = || matches!(serde_json::from_str(line.get()), Ok(Gap::Unrecognized));
    let word = match name {
        "refusal" => "malformed_request",
        "gap" if unknown() => "scan_bound",
        "scope" => "workspace",
        _ if depth == 0 => return line.get().to_owned(),
        _ => {
            if let Some(members) = members(line) {
                let member = |(name, value): (String, _)| {
                    format!("{}:{}", Value::from(&*name), sent(&name, value, depth - 1))
                };
                let members: Vec<_> = members.into_iter().map(member).collect();
                return format!("{{{}}}", members.join(","));
            }
            let Ok(entries) = serde_json::from_str::<Vec<&RawValue>>(line.get()) else {
                return line.get().to_owned();
            };
            let entries: Vec<_> = (entries.into_iter())
                .map(|entry| sent("", entry, depth - 1))
                .collect();
            return format!("[{}]", entries.join(","));
        }
    };
    format!("\"{word}\"")
}

/// The members of a JSON object in the order of its text, each value as it stands there, so that a value which a JSON
/// reader refuses, such as `1e400`, has its place too. `None` for a value that is no object.
fn members(line: &RawValue) -> Option<Vec<(String, &RawValue)>> {
    struct Members;
    impl<'de> Visitor<'de> for Members {
        type Value = Vec<(String, &'de RawValue)>;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("an object")
        }

        fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
            let mut members = Vec::new();
            while let Some(member) = map.next_entry()? {
                members.push(member);
            }
            Ok(members)
        }
    }
    serde_json::Deserializer::from_str(line.get())
        .deserialize_map(Members)
        .ok()
}

/// The first place of `line` that `kept`, what its decoding encodes to, does not hold: `.name` for each member on the
/// way and `[place]` for each entry, and nothing where the value itself is another. `None` where `kept` holds all.
fn dropped(line: &RawValue, kept: &Value) -> Option<String> {
    let another = || Some(String::new());
    match kept {
        Value::Object(kept) => {
            let Some(members) = members(line) else {
                return another();
            };
            members.into_iter().find_map(|(name, value)| {
                let place = (kept.get(&name)).map_or_else(another, |kept| dropped(value, kept))?;
                Some(format!(".{}{place}", name.escape_debug()))
            })
        }
        Value::Array(kept) => {
            let Ok(entries) = serde_json::from_str::<Vec<&RawValue>>(line.get()) else {
                return another();
            };
            // A decoding leaves entries out and moves none, so a list of the same length kept each.
            let whole = entries.len() == kept.len();
            let mut kept = kept.iter().peekable();
            entries.into_iter().enumerate().find_map(|(at, entry)| {
                let own = kept.next_if(|kept| whole || holds(entry, kept));
                let place = own.map_or_else(another, |kept| dropped(entry, kept))?;
                Some(format!("[{at}]{place}"))
            })
        }
        kept => (!holds(line, kept)).then(String::new),
    }
}

/// Whether `line` holds the whole of `kept`, whatever it holds besides.
fn holds(line: &RawValue, kept: &Value) -> bool {
    match kept {
        Value::Object(kept) => members(line).is_some_and(|members| {
            (kept.iter()).all(|(name, kept)| {
                (members.iter()).any(|(member, value)| member == name && holds(value, kept))
            })
        }),
        Value::Array(kept) => {
            serde_json::from_str::<Vec<&RawValue>>(line.get()).is_ok_and(|entries| {
                let mut entries = entries.into_iter();
                (kept.iter()).all(|kept| entries.any(|entry| holds(entry, kept)))
            })
        }
        kept => serde_json::from_str::<Value>(line.get()).is_ok_and(|value| value == *kept),
    }
}

#[cfg(test)]
mod tests {
    use portable_contract::{BindAnswer, FindAnswer, ReadAnswer};

    use super::*;

    fn said<A: Answer + Serialize>(line: &str) -> String {
        match decoded::<A>(line.as_bytes(), "its") {
            Ok(_) => "kept".to_owned(),
            Err(said) => said,
        }
    }

    #[test]
    fn the_first_place_that_a_decoding_drops_is_named_in_the_order_of_the_line() {
        let bound = |capabilities: &str, more: &str| {
            format!(
                r#"{{"request_id":"b","version":1,"handle":"h","capabilities":[{capabilities}],"scope":{{"workspace":"w","principal":"p"{more}}}"#
            )
        };
        let at = |place: &str| {
            format!("its answer holds what its decoding does not keep, first at `{place}`")
        };
        let one = r#"{"source":"memory","operations":["find"]}"#;
        assert_eq!(said::<BindAnswer>(&bound(one, "}")), "kept");
        for (line, place) in [
            (
                bound(
                    &format!(r#"{one},{{"source":"notes"}},{{"source":"notes","operations":[]}}"#),
                    "}",
                ),
                "capabilities[1]",
            ),
            (
                bound(
                    &format!(r#"{one},7,{{"source":"notes","operations":[],"more":1}}"#),
                    "}",
                ),
                "capabilities[1]",
            ),
            (
                bound(
                    r#"{"source":"memory","operations":["varied","find","read"]},7"#,
                    "}",
                ),
                "capabilities[0].operations[0]",
            ),
            (bound(one, r#"},"z":1,"a":1"#), "z"),
            (bound(one, r#","more":1e400}"#), "scope.more"),
            (bound(one, r#"},"..a\n":"\ud800""#), r"..a\n"),
            (
                r#"{"request_id":"b","refusal":"a_later_word"}"#.to_owned(),
                "refusal",
            ),
            (
                r#"{"request_id":"b","refusal":"already_bound","handle":"h"}"#.to_owned(),
                "handle",
            ),
        ] {
            assert_eq!(said::<BindAnswer>(&line), at(place), "{line}");
        }
        let partial = |gap: &str| {
            format!(
                r#"{{"source":"notes","outcome":"partial","gap":"{gap}","freshness":"current"}}"#
            )
        };
        let found = |more: &str, sources: &[String]| {
            format!(
                r#"{{"request_id":"f"{more},"results":[],"sources":[{}]}}"#,
                sources.join(",")
            )
        };
        let deep = format!(r#","deep":{}{}"#, "[".repeat(100_000), "]".repeat(100_000));
        let gaps = [partial("deadline"), partial("varied")];
        for (line, place) in [
            (
                found(
                    "",
                    &[r#"{"source":"memory","outcome":"sampled"}"#.to_owned()],
                ),
                "sources[0].outcome",
            ),
            (found("", &gaps), "sources[1].gap"),
            (found(&deep, &gaps), "deep"),
            (
                r#"{"request_id":"f","refusal":"daemon_busy"}"#.to_owned(),
                "refusal",
            ),
            (
                r#"{"request_id":"f","more":1,"refusal":"varied"}"#.to_owned(),
                "more",
            ),
        ] {
            assert_eq!(said::<FindAnswer>(&line), at(place));
        }
        let content = r#"{"request_id":"r","outcome":"content","revision":1,"content":{"category":"c","summary":"s","rationale":""},"provenance":{"source_kind":"k","lineage":"l","scope":"varied"}}"#;
        assert_eq!(said::<ReadAnswer>(content), at("provenance.scope"));
    }
}
