//! A setup refusal is a JSON object with exactly two string members: `type`, equal to `"refused"`, and
//! `reason`, one of the [`SetupRefusal`] literals. [`SetupRefusal`] serializes and decodes that body.

use std::fmt;

use serde::de::{self, MapAccess, Unexpected, Visitor};
use serde::ser::SerializeStruct;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The `type` member of every refusal body.
pub const REFUSED: &str = "refused";

const FIELDS: &[&str] = &["type", "reason"];

/// The `reason` member of a setup refusal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetupRefusal {
    /// The wire literal `connection_limit`.
    ConnectionLimit,
    /// The wire literal `transport_quarantined`.
    TransportQuarantined,
}

impl SetupRefusal {
    /// The `reason` literal on the wire.
    pub const fn reason(self) -> &'static str {
        match self {
            Self::ConnectionLimit => "connection_limit",
            Self::TransportQuarantined => "transport_quarantined",
        }
    }

    fn from_reason(reason: &str) -> Option<Self> {
        [Self::ConnectionLimit, Self::TransportQuarantined]
            .into_iter()
            .find(|refusal| refusal.reason() == reason)
    }
}

impl Serialize for SetupRefusal {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut body = serializer.serialize_struct("SetupRefusal", FIELDS.len())?;
        body.serialize_field("type", REFUSED)?;
        body.serialize_field("reason", self.reason())?;
        body.end()
    }
}

impl<'de> Deserialize<'de> for SetupRefusal {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(RefusalVisitor)
    }
}

struct RefusalVisitor;

impl<'de> Visitor<'de> for RefusalVisitor {
    type Value = SetupRefusal;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an object with string members `type` and `reason`")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<SetupRefusal, A::Error> {
        let mut kind: Option<String> = None;
        let mut reason: Option<String> = None;
        while let Some(key) = map.next_key::<String>()? {
            let (slot, name) = match key.as_str() {
                "type" => (&mut kind, "type"),
                "reason" => (&mut reason, "reason"),
                other => return Err(de::Error::unknown_field(other, FIELDS)),
            };
            if slot.is_some() {
                return Err(de::Error::duplicate_field(name));
            }
            *slot = Some(map.next_value::<String>()?);
        }
        let kind = kind.ok_or_else(|| de::Error::missing_field("type"))?;
        let reason = reason.ok_or_else(|| de::Error::missing_field("reason"))?;
        if kind != REFUSED {
            return Err(de::Error::invalid_value(Unexpected::Str(&kind), &REFUSED));
        }
        SetupRefusal::from_reason(&reason)
            .ok_or_else(|| de::Error::invalid_value(Unexpected::Str(&reason), &"a refusal reason"))
    }
}

#[cfg(test)]
mod tests {
    use super::SetupRefusal;

    #[test]
    fn each_refusal_serializes_to_its_literal_body() {
        assert_eq!(
            serde_json::to_vec(&SetupRefusal::ConnectionLimit).unwrap(),
            br#"{"type":"refused","reason":"connection_limit"}"#
        );
        assert_eq!(
            serde_json::to_vec(&SetupRefusal::TransportQuarantined).unwrap(),
            br#"{"type":"refused","reason":"transport_quarantined"}"#
        );
    }

    #[test]
    fn only_the_documented_object_decodes() {
        let decode = |body: &[u8]| serde_json::from_slice::<SetupRefusal>(body).ok();
        assert_eq!(
            decode(br#"{"type":"refused","reason":"connection_limit"}"#),
            Some(SetupRefusal::ConnectionLimit)
        );
        assert_eq!(
            decode(br#"{"reason":"transport_quarantined","type":"refused"}"#),
            Some(SetupRefusal::TransportQuarantined)
        );
        for rejected in [
            &br#"["refused","connection_limit"]"#[..],
            br#"{"type":"refused","reason":{"connection_limit":null}}"#,
            br#"{"type":"refused","reason":["connection_limit"]}"#,
            br#"{"type":"refused","reason":7}"#,
            br#"{"type":"refused","reason":"busy"}"#,
            br#"{"type":"grant","reason":"connection_limit"}"#,
            br#"{"type":"refused"}"#,
            br#"{"reason":"connection_limit"}"#,
            br#"{"type":"refused","reason":"connection_limit","extra":1}"#,
            br#"{"type":"refused","reason":"connection_limit","reason":"connection_limit"}"#,
            br#"{"type":"refused","type":"refused","reason":"connection_limit"}"#,
            br#""connection_limit""#,
            b"null",
        ] {
            assert_eq!(
                decode(rejected),
                None,
                "{}",
                String::from_utf8_lossy(rejected)
            );
        }
    }
}
