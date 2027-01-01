//! A prototype of the outside seat h520 (explore, fields): a connection key that can be narrowed.
//!
//! The connection key is a bearer capability that grants every operation and permits any identity (protocol §2).
//! A narrowed key is derived from it and a caveat, as a signing key of AWS Signature Version 4 is derived from the
//! secret and a date, a region and a service, and as a macaroon is narrowed by a chain of keyed digests: the holder of
//! a narrowed key proves it as any client proves the key, names its caveats in its hello, and cannot compute the key
//! of a wider scope. The host derives the same key from its own and holds every control request of that connection
//! to the caveats.

use std::{ffi::OsStr, fmt, os::unix::ffi::OsStrExt};

use hmac::{Hmac, Mac};
use serde::Deserialize;
use sha2::Sha256;

use crate::{connection_file::KEY_LEN, handler::RouteIdentity};

/// The words that begin the input of each derivation, so a narrowed key is the digest of no other message.
pub const SCOPED_KEY_DOMAIN: &[u8] = b"eidnara-scoped-key-v1\0";

/// A hello names at most this many caveats.
pub const MAX_CAVEATS: usize = 8;

/// A caveat holds at most this many bytes; the hello that names the caveats holds at most `MAX_AUTH_MESSAGE_LEN`.
pub const MAX_CAVEAT_LEN: usize = 2 * 1024;

/// The terminal code of a control request that a narrowed connection may not make.
pub const CODE_SCOPE_DENIED: &str = "scope_denied";

/// The key that the holder of `key` derives for `caveat`: `HMAC-SHA256(key, domain || caveat)`.
pub fn narrowed_key(key: &[u8], caveat: &str) -> [u8; KEY_LEN] {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC takes a key of any length");
    mac.update(SCOPED_KEY_DOMAIN);
    mac.update(caveat.as_bytes());
    mac.finalize().into_bytes().into()
}

/// One caveat as its text states it. A member that is absent restricts nothing.
#[derive(Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Caveat {
    /// The one `target.module_id` that a route may name: a key narrowed for a project's memory opens no route of
    /// the model or the embedding component.
    #[serde(default)]
    module: Option<String>,
    /// The one `identity.project_root` that a route may name, byte for byte.
    #[serde(default)]
    project_root: Option<String>,
    /// The one `identity.harness` that a route may name.
    #[serde(default)]
    harness: Option<String>,
    /// The one `identity.principal` that a route may name; `null` says that a route names none.
    #[serde(default, deserialize_with = "stated")]
    principal: Option<Option<String>>,
}

fn stated<'de, D>(deserializer: D) -> Result<Option<Option<String>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Option::<String>::deserialize(deserializer).map(Some)
}

impl Caveat {
    fn admits(&self, module_id: &str, identity: &RouteIdentity) -> bool {
        let module = (self.module.as_ref()).is_none_or(|module| module == module_id);
        let root = self.project_root.as_ref().is_none_or(|root| {
            identity.project_root.as_os_str() == OsStr::from_bytes(root.as_bytes())
        });
        let harness = (self.harness.as_ref()).is_none_or(|harness| *harness == identity.harness);
        let principal = (self.principal.as_ref()).is_none_or(|named| *named == identity.principal);
        module && root && harness && principal
    }
}

/// The caveats of a narrowed connection. A connection that proved the host's own key has none.
#[derive(Clone, PartialEq, Eq)]
pub struct Scope(Vec<Caveat>);

// The caveats name a directory and a principal, which stay out of error and panic output.
impl fmt::Debug for Scope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Scope")
            .field("caveats", &self.0.len())
            .finish()
    }
}

/// Why a hello's caveats give no scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeError {
    TooMany,
    TooLong,
    Malformed,
}

impl Scope {
    /// The key and the scope of a hello that names `caveats` to a host whose key is `key`: `None` for a hello that
    /// names none, which proves `key` itself.
    pub fn of_hello(
        key: &[u8],
        caveats: &[String],
    ) -> Result<Option<([u8; KEY_LEN], Self)>, ScopeError> {
        if caveats.is_empty() {
            return Ok(None);
        }
        if caveats.len() > MAX_CAVEATS {
            return Err(ScopeError::TooMany);
        }
        let mut narrowed = Vec::with_capacity(caveats.len());
        let mut derived = [0u8; KEY_LEN];
        let mut from: &[u8] = key;
        for caveat in caveats {
            if caveat.len() > MAX_CAVEAT_LEN {
                return Err(ScopeError::TooLong);
            }
            // A caveat is an object: the derived reader would take a list for one, member by member.
            if !caveat.starts_with('{') {
                return Err(ScopeError::Malformed);
            }
            narrowed.push(serde_json::from_str(caveat).map_err(|_| ScopeError::Malformed)?);
            derived = narrowed_key(from, caveat);
            from = &derived;
        }
        Ok(Some((derived, Self(narrowed))))
    }

    /// Whether every caveat admits a route of the module `module_id` under `identity`.
    pub fn admits_route(&self, module_id: &str, identity: &RouteIdentity) -> bool {
        self.0
            .iter()
            .all(|caveat| caveat.admits(module_id, identity))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity(root: &str, harness: &str, principal: Option<&str>) -> RouteIdentity {
        RouteIdentity {
            project_root: root.into(),
            harness: harness.to_owned(),
            session: "s".to_owned(),
            principal: principal.map(str::to_owned),
            consumer_module_id: None,
            consumer_launch_nonce: None,
            consumer_capabilities: Vec::new(),
            admission_facts: None,
            credential_fingerprints: Default::default(),
            provider_addresses: Default::default(),
        }
    }

    /// The two digests are `openssl dgst -sha256 -mac HMAC -macopt hexkey:<key>` over the domain and the caveat, the
    /// second one keyed by the first: the chain of a hello that names two caveats.
    #[test]
    fn a_narrowed_key_is_the_keyed_digest_of_the_domain_and_the_caveat() {
        let hex = |digest: [u8; KEY_LEN]| {
            digest.iter().fold(String::new(), |mut text, byte| {
                use std::fmt::Write;
                let _ = write!(text, "{byte:02x}");
                text
            })
        };
        let key = [7u8; KEY_LEN];
        assert_eq!(
            hex(narrowed_key(&key, "{}")),
            "faa1bf77e09eb68a96413c4f719e7d4e0f4f461d23e0e132a5237942850a5c41"
        );
        let caveats = ["{}".to_owned(), r#"{"harness":"cli"}"#.to_owned()];
        let (derived, _) = Scope::of_hello(&key, &caveats).unwrap().unwrap();
        assert_eq!(
            hex(derived),
            "c2e373b51728a9e471cb7badb3af5c18530a44c8a53acfbc57f51f03d60f5ac0"
        );
    }

    #[test]
    fn a_route_is_admitted_only_where_every_caveat_admits_it() {
        let scope = |caveats: &[&str]| {
            let caveats: Vec<String> = caveats.iter().map(|&text| text.to_owned()).collect();
            Scope::of_hello(&[7u8; KEY_LEN], &caveats)
                .unwrap()
                .unwrap()
                .1
        };
        let one = scope(&[r#"{"project_root":"/a","harness":"cli","principal":"alice"}"#]);
        assert!(one.admits_route("context", &identity("/a", "cli", Some("alice"))));
        assert!(!one.admits_route("context", &identity("/a/", "cli", Some("alice"))));
        assert!(!one.admits_route("context", &identity("/b", "cli", Some("alice"))));
        assert!(!one.admits_route("context", &identity("/a", "pi", Some("alice"))));
        assert!(!one.admits_route("context", &identity("/a", "cli", Some("bob"))));
        assert!(!one.admits_route("context", &identity("/a", "cli", None)));

        let nobody = scope(&[r#"{"principal":null}"#]);
        assert!(nobody.admits_route("context", &identity("/x", "pi", None)));
        assert!(!nobody.admits_route("context", &identity("/x", "pi", Some("alice"))));

        let memory = scope(&[r#"{"module":"context"}"#]);
        assert!(memory.admits_route("context", &identity("/x", "pi", None)));
        assert!(!memory.admits_route("model_execution", &identity("/x", "pi", None)));
        assert!(!memory.admits_route("local_embeddings", &identity("/x", "pi", None)));

        // A second caveat narrows and never widens.
        let two = scope(&[r#"{"project_root":"/a"}"#, r#"{"project_root":"/b"}"#]);
        assert!(!two.admits_route("context", &identity("/a", "cli", None)));
        assert!(!two.admits_route("context", &identity("/b", "cli", None)));
    }

    #[test]
    fn a_hello_whose_caveats_do_not_read_gives_no_scope() {
        let of = |caveats: Vec<String>| Scope::of_hello(&[7u8; KEY_LEN], &caveats);
        assert_eq!(of(Vec::new()), Ok(None));
        assert_eq!(
            of(vec!["{}".to_owned(); MAX_CAVEATS + 1]),
            Err(ScopeError::TooMany)
        );
        assert_eq!(
            of(vec![" ".repeat(MAX_CAVEAT_LEN + 1)]),
            Err(ScopeError::TooLong)
        );
        for text in [
            "",
            "[]",
            r#"{"project":"/a"}"#,
            r#"{"harness":1}"#,
            r#"{"harness":"a","harness":"b"}"#,
        ] {
            assert_eq!(
                of(vec![text.to_owned()]),
                Err(ScopeError::Malformed),
                "{text}"
            );
        }
    }
}
