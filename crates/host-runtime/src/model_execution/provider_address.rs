//! Where a caller's harness sends the calls of a provider, as `identity.provider_addresses` of a `route.open` states it:
//! [`NOT_MOVED`], or an address. `docs/host-wire-protocol.md` has the form in Section 7.1.
//!
//! An address can hold a key in its path, so no error and no log holds one, and a status shows no more than its scheme,
//! host and port.

use serde_json::{Map, Value};

use super::backend::Harness;
use super::bedrock::{NOT_SHOWN, plain_form};
use super::source_claim::PROFILE_PROVIDER;
use super::subprocess::EnvSnapshot;

/// The entry of a provider that the harness calls at the provider's own address, or does not call, since its configuration
/// only switches it off or the user has no credential for it. Of Bedrock it says that the harness's own configuration names
/// no other address than its environment does.
pub const NOT_MOVED: &str = "not_moved";

/// The member of the component's health metrics that holds, for each harness, [`shown`] of what the host keeps.
pub const PROVIDER_ADDRESSES_KEY: &str = "provider_addresses";

/// The most bytes of an address.
pub const MAX_ADDRESS_BYTES: usize = 4 * 1024;

/// Whether `value` is an entry that a caller may state for `provider`. Bedrock's calls go where the start envelope says, so
/// its entry holds no address. What stands in brackets is held to its characters alone.
pub fn is_entry(provider: &str, value: &str) -> bool {
    EnvSnapshot::SUPPORTED_PROVIDERS.contains(&provider)
        && (value == NOT_MOVED || (provider != PROFILE_PROVIDER && is_address(value)))
}

/// What a status says of an entry: [`NOT_MOVED`], or scheme, host and port of an address, or [`NOT_SHOWN`].
pub fn shown(entry: &str) -> String {
    if entry == NOT_MOVED {
        return entry.to_owned();
    }
    plain_form(entry).unwrap_or_else(|| NOT_SHOWN.to_owned())
}

/// `metrics` as a status answer may hold them: what [`shown`] gives for a provider of a harness, and nothing else of it.
/// `None` where nothing is left.
pub fn sanitize(metrics: &Value) -> Option<Value> {
    let is_shown = |provider: &str, text: &str| {
        (text == NOT_SHOWN && provider != PROFILE_PROVIDER)
            || (is_entry(provider, text) && shown(text) == text)
    };
    let mut harnesses = Map::new();
    for harness in [Harness::OpenCode, Harness::Pi].map(Harness::as_str) {
        let kept = EnvSnapshot::SUPPORTED_PROVIDERS
            .iter()
            .filter_map(|provider| {
                let text = metrics.get(harness)?.get(provider)?.as_str()?;
                is_shown(provider, text).then(|| ((*provider).to_owned(), text.into()))
            });
        let kept: Map<String, Value> = kept.collect();
        if !kept.is_empty() {
            harnesses.insert(harness.to_owned(), kept.into());
        }
    }
    (!harnesses.is_empty()).then(|| harnesses.into())
}

fn is_address(value: &str) -> bool {
    let plain = |sign: u8| matches!(sign, 0x21..=0x7e) && !b"@?#\\".contains(&sign);
    if value.len() > MAX_ADDRESS_BYTES || !value.bytes().all(plain) {
        return false;
    }
    let Some(rest) = value
        .strip_prefix("http://")
        .or_else(|| value.strip_prefix("https://"))
    else {
        return false;
    };
    let authority = rest
        .split_once('/')
        .map_or(rest, |(authority, _)| authority);
    let (is_host, behind) = match authority.strip_prefix('[') {
        Some(bracketed) => {
            let Some((ip, behind)) = bracketed.split_once(']') else {
                return false;
            };
            let sign = |sign| matches!(sign, b'0'..=b'9' | b'a'..=b'f' | b':' | b'.');
            (!ip.is_empty() && ip.bytes().all(sign), behind)
        }
        None => {
            let (name, behind) = authority.split_at(authority.find(':').unwrap_or(authority.len()));
            let sign = |sign| matches!(sign, b'0'..=b'9' | b'a'..=b'z' | b'.' | b'-' | b'_');
            (!name.is_empty() && name.bytes().all(sign), behind)
        }
    };
    is_host && (behind.is_empty() || behind.strip_prefix(':').is_some_and(is_port))
}

/// 1 to 65,535 in digits, the first not `0`. `parse` alone would take a sign and leading zeros.
fn is_port(port: &str) -> bool {
    matches!(port.as_bytes(), [b'1'..=b'9', rest @ ..] if rest.iter().all(u8::is_ascii_digit))
        && port.parse::<u16>().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The TypeScript client reads the same file, so both sides take and refuse the same entries.
    #[test]
    fn the_form_of_an_entry_is_that_of_the_shared_vectors() {
        let vectors: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/provider-address-vectors.json"
        ))
        .expect("the vectors are JSON");
        for (list, taken) in [("taken", true), ("refused", false)] {
            let rows = vectors[list].as_array().expect("a list of entries");
            assert!(rows.len() > 10, "{list}");
            for row in rows {
                let (provider, value) = (row["provider"].as_str(), row["value"].as_str());
                let fill = "x".repeat(row["filled_with_x"].as_u64().unwrap_or(0) as usize);
                let value = value.expect("a value").to_owned() + &fill;
                assert_eq!(
                    is_entry(provider.expect("a provider"), &value),
                    taken,
                    "{list}: {row}"
                );
            }
        }
    }
}
