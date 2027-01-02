//! The revision that a write gives a memory.

use sha2::{Digest, Sha256};

use crate::redaction::redact_durable_text;

/// The largest revision that a memory can have, `2^53 - 1`: the portable contract's bound.
pub const MAX_REVISION: u64 = (1 << 53) - 1;

/// The revision of the write that stores `row`, above `previous`, the one that it follows or 0 where it follows none: one
/// of the next `2^43` numbers, or of the next 1,024th of those left up to [`MAX_REVISION`] where that is less.
///
/// A store that is put back from an earlier copy writes on from there. Were each revision the next number, a pair of a
/// key and a revision that a host saved of the lost time would come to name the text of a later write. So the number is
/// drawn from the object id of the row and from `texts`, what the write stores that the id does not name: two writes of a
/// record meet at one revision once in `2^43`, and a write made again behind the way back takes the revision that it had.
/// Nothing else goes in, so no record that a caller may not see shapes the number.
///
/// A reader can test a guess of `texts` by the number. So a secret in them goes in as the mask that the store keeps of it;
/// a caller that does not load the scan's rules gives no text, and a row's id that no other write takes.
///
/// At `previous` of [`MAX_REVISION`] and above there is no next revision, and the answer is above the bound.
pub fn next_revision(previous: u64, row: &str, texts: &[&str]) -> u64 {
    let mut digest = Sha256::new_with_prefix(b"eidnara.memory.revision.v1");
    let mut add = |part: &str| {
        digest.update((part.len() as u64).to_be_bytes());
        digest.update(part.as_bytes());
    };
    add(row);
    (texts.iter()).for_each(|text| add(&redact_durable_text(text).text));
    let drawn = digest.finalize().into_iter().take(8);
    let drawn = drawn.fold(0, |number, byte| number << 8 | u64::from(byte));
    let next = previous.saturating_add(1);
    next + drawn % (MAX_REVISION.saturating_sub(next) / 1024 + 1)
}

#[cfg(test)]
mod tests {
    use super::{MAX_REVISION, next_revision};

    /// Each row of the file is worked outside this crate: the digest with `sha256sum` over the domain's tag and each part
    /// behind its length in bytes, as eight big-endian bytes, and the number from its first eight bytes. The memory tool's
    /// twin of the function is held to the rows with no text.
    #[test]
    fn a_revision_is_drawn_from_the_row_and_its_texts() {
        let rows = include_str!("../tests/fixtures/memory-revisions.json");
        let rows: Vec<(u64, &str, Vec<&str>, u64)> = serde_json::from_str(rows).unwrap();
        for (previous, row, texts, revision) in rows {
            assert_eq!(next_revision(previous, row, &texts), revision, "{texts:?}");
        }
    }

    /// The number of a text with a secret is that of the text with its mask, so no guess of the secret can be tested by it.
    #[test]
    fn a_secret_goes_into_the_number_as_its_mask() {
        let stored = |value: &str| format!("The staging api_key: {value} is good until Friday.");
        let [secret, other] = [["Qd6Gj5", "Cc3Ly4"], ["Wm2Ks9", "Rt7Bn1"]].map(|it| it.concat());
        let numbers = [&*secret, &*other, "<REDACTED:api_key>"]
            .map(|value| next_revision(1, "mem_a", &[&stored(value)]));
        assert_eq!(numbers, [numbers[2]; 3]);
        assert_ne!(numbers[2], next_revision(1, "mem_a", &[&stored("none")]));
    }

    /// The portable gateway follows at most 1,024 corrections of a record. Each of as many takes a revision above the one
    /// ahead of it, and the last still has room for a draw as wide as `2^42`. Rejects a draw of a fixed width that runs
    /// into the bound, and one that can answer the number that it was given.
    #[test]
    fn as_many_corrections_as_a_walk_follows_stay_below_the_bound() {
        let mut revision = 1;
        for write in 0..1_024 {
            let next = next_revision(revision, &write.to_string(), &[]);
            assert!(next > revision);
            revision = next;
        }
        assert!((MAX_REVISION - revision) / 1_024 >= 1 << 42);
    }
}
