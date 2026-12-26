//! The wire word of `docs/host-wire-protocol.md`, Section 1: the lowercase hexadecimal SHA-256 of that document's bytes.

use std::sync::LazyLock;

use serde::{Deserialize, Deserializer};
use sha2::{Digest, Sha256};

static OWN: LazyLock<String> = LazyLock::new(|| {
    crate::instance::hex(&Sha256::digest(include_bytes!(
        "../../../docs/host-wire-protocol.md"
    )))
});

/// This build's wire word. It is derived from the document at compile time, so nobody keeps it.
pub fn wire_digest() -> &'static str {
    &OWN
}

/// Whether a host that publishes `word` speaks this build's wire. A host with no word is another build's.
pub fn is_own_wire(word: Option<&str>) -> bool {
    word == Some(wire_digest())
}

/// Reads a published `wire_digest`. A member of any other form is no word and fails nothing.
pub(crate) fn published<'de, D: Deserializer<'de>>(member: D) -> Result<Option<String>, D::Error> {
    let word = match serde_json::Value::deserialize(member)? {
        serde_json::Value::String(word) => Some(word),
        _ => None,
    };
    Ok(word.filter(|word| crate::lifecycle::is_canonical_payload_digest(word)))
}

#[cfg(test)]
mod tests {
    use std::io::Write as _;
    use std::process::{Command, Stdio};

    use super::{is_own_wire, wire_digest};

    /// The digest as coreutils computes it, so the expected word does not come from the code under test.
    fn sha256sum(bytes: &[u8]) -> String {
        let mut child = Command::new("sha256sum")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("sha256sum starts");
        child
            .stdin
            .take()
            .expect("standard input")
            .write_all(bytes)
            .expect("sha256sum reads");
        let output = child.wait_with_output().expect("sha256sum ends");
        String::from_utf8(output.stdout).expect("hexadecimal")[..64].to_owned()
    }

    #[test]
    fn the_wire_word_is_the_digest_of_the_wire_document_and_one_byte_changes_it() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/host-wire-protocol.md"
        );
        let mut document = std::fs::read(path).expect("the wire document");
        assert_eq!(wire_digest(), sha256sum(&document));
        *document.last_mut().expect("a byte") ^= 1;
        let other = sha256sum(&document);
        assert_ne!(wire_digest(), other);
        assert!(is_own_wire(Some(wire_digest())));
        for foreign in [None, Some(other.as_str()), Some("")] {
            assert!(!is_own_wire(foreign), "{foreign:?}");
        }
        assert!(!is_own_wire(Some(&wire_digest().to_uppercase())));
    }
}
