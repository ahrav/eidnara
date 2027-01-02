//! The answer line of a program or of a gateway, held to what its decoding keeps.

use portable_contract::{
    Answer, BindAnswer, BindBody, CaptureAnswer, CaptureBody, Coverage, EndAnswer, EndBody,
    EndOutcome, FindAnswer, FindBody, Gap, ReachAnswer, ReachBody, ReachOutcome, ReadAnswer,
    ReadBody, ReadOutcome, Refusal, Scope, UnsupportedReason, WriteAnswer, WriteBody,
    decode_answer, has_rules_of_2,
};
use serde::Serialize;
use serde::de::{Deserializer, MapAccess, Visitor};
use serde_json::Value;
use serde_json::value::RawValue;

use crate::case::source_name;

/// The answer `line` holds, which must encode back to the line's own JSON value. `whose` names in the error who wrote
/// the line, and the error names the first member or entry that the decoding does not keep by its path. The caller
/// names the party that failed.
pub(crate) fn decoded<A: Answer + Serialize + StandIn>(
    line: &[u8],
    whose: &str,
) -> Result<A, String> {
    compared(line, whose).map_err(|unkept| unkept.said)
}

/// Why [`compared`] fails a line.
pub(crate) struct Unkept {
    /// The error's text.
    pub(crate) said: String,
    /// The place that `said` names, and `None` where it names none, as for a line that does not decode.
    pub(crate) place: Option<String>,
}

/// [`decoded`], whose failure holds the place apart from the text.
pub(crate) fn compared<A: Answer + Serialize + StandIn>(
    line: &[u8],
    whose: &str,
) -> Result<A, Unkept> {
    let mut answer: A = decode_answer(line).ok_or_else(|| Unkept {
        said: format!("{whose} answer does not decode"),
        place: None,
    })?;
    let mut kept = serde_json::to_value(&answer);
    let encodes = kept.is_ok();
    if !encodes {
        answer.stand_in();
        kept = serde_json::to_value(&answer);
    }
    let kept = kept.unwrap_or_default();
    let version = kept["version"]
        .as_u64()
        .and_then(|it| u32::try_from(it).ok());
    let classed = version.is_some_and(has_rules_of_2);
    let place = (serde_json::from_slice(line).ok()).and_then(|line| dropped(line, &kept, classed));
    let equal = serde_json::from_slice::<Value>(line).is_ok_and(|read| read == kept);
    if encodes && equal && place.is_none() {
        return Ok(answer);
    }
    let place = place.map(|place| place.strip_prefix('.').unwrap_or(&place).to_owned());
    let first = (place.as_ref()).map_or_else(String::new, |place| format!(", first at `{place}`"));
    Err(Unkept {
        said: format!("{whose} answer holds what its decoding does not keep{first}"),
        place,
    })
}

/// A word that decodes to a fallback which is never encoded leaves its answer with no encoding. Puts a word that is
/// sent in the place of each one, so that the answer encodes to what its line does not hold there.
pub(crate) trait StandIn {
    fn stand_in(&mut self);
}

impl StandIn for BindAnswer {
    fn stand_in(&mut self) {
        match &mut self.body {
            BindBody::Refused { refusal, .. } => *refusal = Refusal::MalformedRequest,
            BindBody::Bound { unsupported, .. } => {
                for entry in unsupported {
                    if entry.reason == UnsupportedReason::Unrecognized {
                        entry.reason = UnsupportedReason::NeedsInference;
                    }
                }
            }
        }
    }
}

impl StandIn for FindAnswer {
    fn stand_in(&mut self) {
        match &mut self.body {
            FindBody::Refused { refusal } => *refusal = Refusal::MalformedRequest,
            FindBody::Found { results, sources } => {
                for provenance in results.iter_mut().filter_map(|it| it.provenance.as_mut()) {
                    if provenance.scope == Scope::Unrecognized {
                        provenance.scope = Scope::Workspace;
                    }
                }
                for report in sources {
                    if let Coverage::Partial { gap, .. } = &mut report.coverage
                        && *gap == Gap::Unrecognized
                    {
                        *gap = Gap::ScanBound;
                    }
                }
            }
        }
    }
}

impl StandIn for ReadAnswer {
    fn stand_in(&mut self) {
        match &mut self.body {
            ReadBody::Refused { refusal } => *refusal = Refusal::MalformedRequest,
            ReadBody::Answered(ReadOutcome::Content { provenance, .. }) => {
                provenance.scope = Scope::Workspace;
            }
            ReadBody::Answered(_) => {}
        }
    }
}

impl StandIn for ReachAnswer {
    fn stand_in(&mut self) {
        match &mut self.body {
            ReachBody::Refused { refusal } => *refusal = Refusal::MalformedRequest,
            ReachBody::Answered { outcome } => *outcome = ReachOutcome::Denied,
        }
    }
}

impl StandIn for EndAnswer {
    fn stand_in(&mut self) {
        match &mut self.body {
            EndBody::Refused { refusal } => *refusal = Refusal::MalformedRequest,
            EndBody::Answered { outcome } => *outcome = EndOutcome::Denied,
        }
    }
}

impl StandIn for WriteAnswer {
    fn stand_in(&mut self) {
        if let WriteBody::Refused { refusal } = &mut self.body {
            *refusal = Refusal::MalformedRequest;
        }
    }
}

impl StandIn for CaptureAnswer {
    fn stand_in(&mut self) {
        if let CaptureBody::Refused { refusal } = &mut self.body {
            *refusal = Refusal::MalformedRequest;
        }
    }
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

/// The first place of `line` that `kept`, what its decoding encodes to, does not hold: a [`member`] for each on the
/// way and `[place]` for each entry, and nothing where the value itself is another. `None` where `kept` holds all. A
/// capability has a retention class where the answer is `classed`, which one of version 2 is.
fn dropped(line: &RawValue, kept: &Value, classed: bool) -> Option<String> {
    let another = || Some(String::new());
    match kept {
        Value::Object(kept) => {
            let Some(members) = members(line) else {
                return another();
            };
            members.into_iter().find_map(|(name, value)| {
                let place =
                    (kept.get(&name)).map_or_else(another, |kept| dropped(value, kept, classed))?;
                Some(member(&name) + &place)
            })
        }
        Value::Array(kept) => {
            let Ok(entries) = serde_json::from_str::<Vec<&RawValue>>(line.get()) else {
                return another();
            };
            // A decoding leaves entries out of `capabilities`, of a capability's `operations` and of `unsupported` alone,
            // and moves none, so a list of the same length kept each.
            let whole = entries.len() == kept.len();
            let mut kept = kept.iter().peekable();
            entries.into_iter().enumerate().find_map(|(at, entry)| {
                let own = kept.next_if(|kept| {
                    whole || kept.is_object() && keeps(entry, kept, classed) || same(entry, kept)
                });
                let place = own.map_or_else(another, |kept| dropped(entry, kept, classed))?;
                Some(format!("[{at}]{place}"))
            })
        }
        kept => (!same(line, kept)).then(String::new),
    }
}

/// A member's step of a path: `.name`, and `["name"]` for a name that a path could not tell from its own signs, cut
/// behind 64 bytes, since a line sets a name no other bound.
fn member(name: &str) -> String {
    const LONGEST: usize = 64;
    let plain = |letter: char| letter.is_ascii_alphanumeric() || letter == '_';
    if !name.is_empty() && name.len() <= LONGEST && name.chars().all(plain) {
        return format!(".{name}");
    }
    let shown = &name[..name.floor_char_boundary(LONGEST)];
    if shown.len() == name.len() {
        return format!("[{shown:?}]");
    }
    format!("[{shown:?}... of {} bytes]", name.len())
}

/// Whether `line` is the scalar `kept`. `Value` reads an object that holds a private member of `serde_json` as the
/// value within it, so an object is told by its first sign.
fn same(line: &RawValue, kept: &Value) -> bool {
    !line.get().starts_with('{')
        && serde_json::from_str::<Value>(line.get()).is_ok_and(|value| value == *kept)
}

/// Whether the contract's decoding keeps `entry` as a capability: `source` a source name, `operations` a list, and,
/// where they stand, `candidates` `true` or `false` and, in a `classed` answer, `retention` a string.
fn is_capability(entry: &RawValue, classed: bool) -> bool {
    let members = members(entry).unwrap_or_default();
    let value =
        |name: &str| (members.iter()).find_map(|(member, value)| (member == name).then_some(value));
    let opens = |name: &str, with: &[char]| value(name).map(|value| value.get().starts_with(with));
    let source =
        value("source").and_then(|source| serde_json::from_str::<String>(source.get()).ok());
    source.is_some_and(|source| source_name(&source))
        && opens("operations", &['[']) == Some(true)
        && opens("candidates", &['t', 'f']) != Some(false)
        && (!classed || opens("retention", &['"']) != Some(false))
}

/// Whether the contract's decoding keeps `entry`, as `kept` where that is an entry of `unsupported`: its reason may be a
/// word that [`StandIn`] has put another in the place of, so it is held to be a string alone.
fn keeps(entry: &RawValue, kept: &Value, classed: bool) -> bool {
    let Some(operation) = kept.get("operation") else {
        return is_capability(entry, classed);
    };
    let members = members(entry).unwrap_or_default();
    let holds = |name: &str, is: &dyn Fn(&RawValue) -> bool| {
        members
            .iter()
            .any(|(member, value)| member == name && is(value))
    };
    holds("operation", &|value| same(value, operation))
        && holds("reason", &|value| value.get().starts_with('"'))
}

#[cfg(test)]
mod tests {
    use portable_contract::MAX_LINE_BYTES;

    use super::*;

    fn said<A: Answer + Serialize + StandIn>(line: &str) -> String {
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
        // Under version 2 the first is no capability; under version 1 its class is an unknown member.
        let classes = r#"{"source":"notes","operations":["find"],"retention":7},{"source":"memory","operations":[]},7"#;
        assert_eq!(said::<BindAnswer>(&bound(one, "}")), "kept");
        let lacks = r#"{"operation":"capture","reason":"needs_inference"}"#;
        let lacking = |entries: &str| {
            let line = bound(one, &format!(r#"}},"unsupported":[{entries}]"#));
            line.replace(r#""version":1"#, r#""version":2"#)
        };
        assert_eq!(said::<BindAnswer>(&lacking(lacks)), "kept");
        let long = "n".repeat(1 << 20);
        let cut = format!(r#"["{}"... of 1048576 bytes]"#, "n".repeat(64));
        // The bound itself: a plain name of 64 bytes stands whole, and one of 65 is cut behind its 64th.
        let whole = "n".repeat(64);
        let over = format!(r#"["{whole}"... of 65 bytes]"#);
        let wide = "\u{20ac}".repeat(30);
        let cut_wide = format!(r#"["{}"... of 90 bytes]"#, "\u{20ac}".repeat(21));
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
            (
                bound(
                    &format!(
                        r#"{{"source":"memory","operations":["find",7],"candidates":7}},{one}"#
                    ),
                    "}",
                ),
                "capabilities[0]",
            ),
            (
                bound(
                    &format!(r#"{{"operations":["read"],"source":"Memory"}},{one}"#),
                    "}",
                ),
                "capabilities[0]",
            ),
            (
                bound(classes, "}").replace(r#""version":1"#, r#""version":2"#),
                "capabilities[0]",
            ),
            (bound(classes, "}"), "capabilities[0].retention"),
            (bound(one, r#"},"..a\n":"\ud800""#), r#"["..a\n"]"#),
            (bound(one, r#"},"":1"#), r#"[""]"#),
            (bound(one, &format!(r#"}},"{wide}":1"#)), &cut_wide),
            (bound(one, r#","a[0].b":1}"#), r#"scope["a[0].b"]"#),
            (bound(one, &format!(r#"}},"{long}":1"#)), &cut),
            (bound(one, &format!(r#"}},"{whole}":1"#)), &whole),
            (bound(one, &format!(r#"}},"{whole}n":1"#)), &over),
            (
                r#"{"request_id":"b","refusal":"a_later_word"}"#.to_owned(),
                "refusal",
            ),
            (
                r#"{"request_id":"b","refusal":"already_bound","handle":"h"}"#.to_owned(),
                "handle",
            ),
            (
                lacking(&format!(
                    r#"{lacks},{{"operation":"edit","reason":"later"}}"#
                )),
                "unsupported[1].reason",
            ),
            (
                lacking(r#"{"operation":"edit","reason":"later"},7"#),
                "unsupported[0].reason",
            ),
            (
                lacking(&format!(
                    r#"{lacks},{{"operation":"infer","reason":"needs_inference"}}"#
                )),
                "unsupported[1]",
            ),
            (
                lacking(&format!(r#"{{"operation":"capture","reason":7}},{lacks}"#)),
                "unsupported[0]",
            ),
            (
                lacking(lacks).replace(r#""version":2"#, r#""version":1"#),
                "unsupported",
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
        let scoped = r#"{"request_id":"f","results":[{"source":"memory","key":"k","revision":1,"provenance":{"scope":"varied"}}],"sources":[]}"#;
        assert_eq!(
            said::<FindAnswer>(scoped),
            at("results[0].provenance.scope")
        );
        let content = r#"{"request_id":"r","outcome":"content","revision":1,"content":{"category":"c","summary":"s","rationale":""},"provenance":{"source_kind":"k","lineage":"l","scope":"varied"}}"#;
        assert_eq!(said::<ReadAnswer>(content), at("provenance.scope"));
        // A Read's refusal in a word of a later version has its place, as a Bind's and a Find's have theirs.
        let refused = r#"{"request_id":"r","refusal":"a_later_word"}"#;
        assert_eq!(said::<ReadAnswer>(refused), at("refusal"));
        assert_eq!(said::<ReachAnswer>(refused), at("refusal"));
        let reached = r#"{"request_id":"r","outcome":"a_later_word"}"#;
        assert_eq!(said::<ReachAnswer>(reached), at("outcome"));
        assert_eq!(said::<EndAnswer>(refused), at("refusal"));
        assert_eq!(said::<EndAnswer>(reached), at("outcome"));
        assert_eq!(said::<WriteAnswer>(refused), at("refusal"));
        let busy = r#"{"request_id":"r","refusal":"daemon_busy"}"#;
        assert_eq!(said::<WriteAnswer>(busy), at("refusal"));
        assert_eq!(said::<WriteAnswer>(reached), at("outcome"));
        assert_eq!(said::<CaptureAnswer>(refused), at("refusal"));
        assert_eq!(said::<CaptureAnswer>(busy), at("refusal"));
        assert_eq!(said::<CaptureAnswer>(reached), at("outcome"));
        // A `denied` holds its request id and its word: a member that told more would fail the step.
        let told = r#"{"request_id":"r","outcome":"denied","held":2}"#;
        assert_eq!(said::<CaptureAnswer>(told), at("held"));

        // An object that `Value` reads as the string within it is no string of the contract.
        let marker = r#"{"$serde_json::private::RawValue":"\"unavailable\""}"#;
        let read = format!(r#"{{"request_id":"r","outcome":{marker}}}"#);
        assert_eq!(said::<ReadAnswer>(&read), at("outcome"));
        let report = format!(r#"{{"source":"memory","outcome":{marker}}}"#);
        let find = found("", &[report]);
        assert_eq!(said::<FindAnswer>(&find), at("sources[0].outcome"));

        // The longest line has its place too, where the word that stands in is longer than the line's own.
        let text = |padding| format!(r#"{{"padding":"{padding}","request_id":"f","refusal":"x"}}"#);
        let line = text("p".repeat(MAX_LINE_BYTES - 1 - text(String::new()).len()));
        assert_eq!(said::<FindAnswer>(&line), at("padding"));
    }
}
