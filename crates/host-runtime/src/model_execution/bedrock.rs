//! How the user's Pi reaches Bedrock, where their environment says so: the address it calls, and
//! whether it speaks HTTP/1.1 there.
//!
//! The plugin settles both from the environment that the harness was started with, the address by
//! the order of the AWS SDK in Pi. One child gets them: a Pi that calls Bedrock. They are no part
//! of a credential claim or of the selection on disk.
//!
//! An address can hold a password, or a key in its path. So [`BedrockEndpoint`] prints its scheme,
//! host and port alone, and a status holds no more.

use std::collections::BTreeMap;
use std::ffi::OsString;

use serde::{Deserialize, Serialize};

/// The variable that the AWS SDK in Pi asks ahead of every other source of the address.
pub const ENDPOINT_VARIABLE: &str = "AWS_ENDPOINT_URL_BEDROCK_RUNTIME";

/// The variable that has Pi speak HTTP/1.1 to Bedrock, where it is `1`.
pub const FORCE_HTTP1_VARIABLE: &str = "AWS_BEDROCK_FORCE_HTTP1";

/// The most bytes of an address.
pub const MAX_ENDPOINT_BYTES: usize = 4 * 1024;

/// The member of the component's health metrics that holds [`BedrockEndpoint::shown`].
pub const BEDROCK_ENDPOINT_KEY: &str = "bedrock_endpoint";

/// What a status says of an address that has no plain form to show.
pub const NOT_SHOWN: &str = "not_shown";

/// The member `bedrock` of both start envelopes.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BedrockSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub endpoint: Option<BedrockEndpoint>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub force_http1: bool,
}

impl BedrockSettings {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// The variables that a Pi child which calls Bedrock gets.
    pub(super) fn child_env(&self) -> Vec<(OsString, OsString)> {
        let mut variables = Vec::new();
        if let Some(BedrockEndpoint(address)) = &self.endpoint {
            variables.push((ENDPOINT_VARIABLE.into(), address.into()));
        }
        if self.force_http1 {
            variables.push((FORCE_HTTP1_VARIABLE.into(), "1".into()));
        }
        variables
    }
}

/// The member `provider_addresses` of both start envelopes: for each harness, the address that the user's own
/// harness sends a provider's calls to, by the provider's name in that harness. Only the address is taken, and
/// nothing else of the provider's entry. They are no part of a credential claim or of the selection on disk.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProviderAddresses {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub opencode: BTreeMap<String, BedrockEndpoint>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub pi: BTreeMap<String, BedrockEndpoint>,
}

impl ProviderAddresses {
    pub fn is_empty(&self) -> bool {
        self.opencode.is_empty() && self.pi.is_empty()
    }
}

/// An address as the user wrote it. Pi judges it: one that Pi cannot use fails the daemon's call
/// as it fails theirs, and no call goes to the public address in its place.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct BedrockEndpoint(String);

impl TryFrom<String> for BedrockEndpoint {
    type Error = &'static str;

    fn try_from(address: String) -> Result<Self, Self::Error> {
        if address.is_empty() || address.len() > MAX_ENDPOINT_BYTES {
            return Err("bedrock endpoint is empty or oversized");
        }
        if address.chars().any(char::is_control) {
            return Err("bedrock endpoint holds a control character");
        }
        Ok(Self(address))
    }
}

impl From<BedrockEndpoint> for String {
    fn from(endpoint: BedrockEndpoint) -> Self {
        endpoint.0
    }
}

impl std::fmt::Debug for BedrockEndpoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BedrockEndpoint")
            .field(&self.shown())
            .finish()
    }
}

impl BedrockEndpoint {
    /// Scheme, host and port, or [`NOT_SHOWN`].
    pub fn shown(&self) -> String {
        plain_form(&self.0).unwrap_or_else(|| NOT_SHOWN.to_owned())
    }
}

/// Scheme, host and port of an `http` or `https` address, or `None` where they cannot be told apart
/// from the rest for certain.
fn plain_form(address: &str) -> Option<String> {
    let (scheme, rest) = address.split_once("://")?;
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let end = rest.find(['/', '\\', '?', '#']).unwrap_or(rest.len());
    let (authority, behind) = rest.split_at(end);
    // A password can hold one of those signs, and then its first half stands where a host would.
    if behind.contains('@') {
        return None;
    }
    let host = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    let (name, port) = match host.rsplit_once(':') {
        Some((name, port)) if !host.ends_with(']') => (name, port),
        _ => (host, ""),
    };
    let bracketed = name
        .strip_prefix('[')
        .and_then(|name| name.strip_suffix(']'));
    let plain = match bracketed {
        Some(ip) => ip
            .chars()
            .all(|sign| sign.is_ascii_hexdigit() || ":.".contains(sign)),
        None => name
            .chars()
            .all(|sign| sign.is_ascii_alphanumeric() || ".-_".contains(sign)),
    };
    // Where the host was forgotten, a user and their password stand here, so a port is digits.
    let numbered = port.len() <= 5 && port.bytes().all(|sign| sign.is_ascii_digit());
    if bracketed.unwrap_or(name).is_empty() || !plain || !numbered {
        return None;
    }
    let colon = if port.is_empty() { "" } else { ":" };
    Some(format!(
        "{scheme}://{}{colon}{port}",
        name.to_ascii_lowercase()
    ))
}

/// `value` as a status answer may hold it: what [`BedrockEndpoint::shown`] gives, or `None` of
/// anything else.
pub fn sanitize(value: &serde_json::Value) -> Option<serde_json::Value> {
    let shown = value.as_str()?;
    (shown == NOT_SHOWN || plain_form(shown).as_deref() == Some(shown)).then(|| value.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn endpoint(address: &str) -> BedrockEndpoint {
        BedrockEndpoint::try_from(address.to_owned()).unwrap()
    }

    #[test]
    fn a_child_gets_the_address_whole_and_a_reader_scheme_host_and_port() {
        for (address, shown) in [
            ("https://gw.corp", "https://gw.corp"),
            (
                "HTTPS://user:hunter-two@GW.corp:8443/hunter/v1?key=hunter#hunter",
                "https://gw.corp:8443",
            ),
            ("http://[::1]:8080/hunter", "http://[::1]:8080"),
            ("http://[FE80::1]", "http://[fe80::1]"),
            ("https://gw.corp:/v1", "https://gw.corp"),
            ("https://gw.corp\\hunter", "https://gw.corp"),
            // The host and the port of these are pieces of a user part.
            ("https://hunter:two/three@gw.corp", NOT_SHOWN),
            ("https://hunter?two@gw.corp", NOT_SHOWN),
            ("https://hunter two", NOT_SHOWN),
            // The host was forgotten behind these.
            ("https://hunter:two", NOT_SHOWN),
            ("https://hunter:two:3", NOT_SHOWN),
            ("https://gw.corp:123456", NOT_SHOWN),
            ("https://[hunter]:443", NOT_SHOWN),
            ("https://[]", NOT_SHOWN),
            ("https:///hunter@gw.corp", NOT_SHOWN),
            ("https://", NOT_SHOWN),
            ("socks5://hunter", NOT_SHOWN),
            ("hunter:two@gw.corp", NOT_SHOWN),
        ] {
            let endpoint = endpoint(address);
            assert_eq!(endpoint.shown(), shown, "{address}");
            assert_eq!(
                format!("{endpoint:?}"),
                format!("BedrockEndpoint({shown:?})")
            );
            let settings = BedrockSettings {
                endpoint: Some(endpoint),
                force_http1: false,
            };
            let expected = (OsString::from(ENDPOINT_VARIABLE), OsString::from(address));
            assert_eq!(settings.child_env(), vec![expected]);
            let told = serde_json::json!(shown);
            assert_eq!(sanitize(&told), Some(told.clone()));
        }
    }

    #[test]
    fn http1_goes_to_a_child_with_an_address_or_without() {
        let settings = |json: &str| serde_json::from_str::<BedrockSettings>(json).unwrap();
        let http1 = settings(r#"{"force_http1":true}"#);
        let expected = (OsString::from(FORCE_HTTP1_VARIABLE), OsString::from("1"));
        assert_eq!(http1.child_env(), vec![expected]);
        assert!(!http1.is_empty());
        let both = settings(r#"{"endpoint":"https://gw.corp","force_http1":true}"#);
        assert_eq!(both.child_env().len(), 2);
        let none = settings("{}");
        assert!(none.is_empty() && none.child_env().is_empty());
        assert_eq!(serde_json::to_string(&none).unwrap(), "{}");
    }

    #[test]
    fn a_status_holds_no_other_form_of_an_address() {
        for value in [
            serde_json::json!("https://user:hunter-two@gw.corp"),
            serde_json::json!("https://gw.corp/hunter"),
            serde_json::json!("https://hunter:two"),
            serde_json::json!("hunter"),
            serde_json::json!(["https://gw.corp"]),
            serde_json::Value::Null,
        ] {
            assert_eq!(sanitize(&value), None, "{value}");
        }
    }

    #[test]
    fn a_sender_that_breaks_the_bounds_is_refused() {
        let longest = "x".repeat(MAX_ENDPOINT_BYTES);
        assert!(BedrockEndpoint::try_from(longest.clone()).is_ok());
        for address in [
            "",
            "https://gw\0.corp",
            "https://gw.corp\r",
            &(longest + "x"),
        ] {
            let json = serde_json::json!(address);
            assert!(serde_json::from_value::<BedrockEndpoint>(json).is_err());
        }
    }
}
