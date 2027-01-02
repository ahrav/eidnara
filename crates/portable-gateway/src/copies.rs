//! The ids of one memory in the workspaces that hold it. A data root holds an id once, whatever the workspace, so a memory
//! that is read in under another workspace than the one that it was written from gets an id of its own there. That id opens
//! as the first one does, so each id tells which memory it is of, however often and wherever that one was copied.

use context_core::canonical_json::is_lower_hex;

use crate::identity::tagged_digest;

/// The domain tag of the digest that the end of a copy's id is taken from. Stores hold those ids, so it never changes.
const COPY_TAG: &[u8] = b"eidnara.import.copy.v1";

/// What opens each id of the memory that `id` is an id of, and what parts it from the end that says the workspace: the two
/// are equal for two ids of one memory.
///
/// Of an id in the form that the memory tool and capture give, `mem_` or `dec_` and 32 hexadecimal digits, the first 24
/// digits open each one and nothing parts them: a copy's id has that form too. An id of another form opens each one whole,
/// and `~` and 16 digits stand behind it in a copy's.
pub fn stem_of(id: &str) -> (&str, &'static str) {
    let digits = (id.strip_prefix("mem_")).or_else(|| id.strip_prefix("dec_"));
    if digits.is_some_and(|digits| is_lower_hex(digits, 32)) {
        return (&id[..id.len() - 8], "");
    }
    match id.rsplit_once('~') {
        Some((first, end)) if !first.is_empty() && is_lower_hex(end, 16) => (first, "~"),
        _ => (id, "~"),
    }
}

/// The id of a copy, in the workspace of the term `here`, of the memory that `id` is an id of.
pub(crate) fn copy_id(id: &str, here: &str) -> String {
    let (stem, mark) = stem_of(id);
    let digits = if mark.is_empty() { 8 } else { 16 };
    let digest = tagged_digest(COPY_TAG, &[here, stem]);
    format!("{stem}{mark}{}", &digest[..digits])
}

#[cfg(test)]
mod tests {
    use super::stem_of;

    /// Each id, and what opens the ids of its memory. The daemon's check of an import and a Read go by this rule, and stores
    /// hold ids that were made by it.
    ///
    /// Rejects a rule that takes an id of another form for one of Eidnara's own writers, one that takes each text behind a
    /// `~` for a workspace's digits, one that takes off two ends, and one that cuts a letter of two bytes.
    #[test]
    fn an_id_opens_as_each_other_id_of_its_memory_does() {
        let first = "0123456789abcdef01234567";
        let own = |kind: &str, end: &str| format!("{kind}_{first}{end}");
        for kind in ["mem", "dec"] {
            let id = own(kind, "89abcdef");
            assert_eq!(stem_of(&id), (own(kind, "").as_str(), ""));
        }
        let letters = format!("mem_{}\u{e9}1234567", "a".repeat(23));
        assert_eq!(letters.len(), 36);
        let others = [
            own("mem", ""),
            own("mem", "89ABCDEF"),
            own("mem", "89abcdeg"),
            own("mem", "89abcdef0"),
            own("obs", "89abcdef"),
            letters,
            "note".to_owned(),
            "note~draft".to_owned(),
            "note~0123456789abcde".to_owned(),
            "note~0123456789abcdef0".to_owned(),
            "note~0123456789ABCDEF".to_owned(),
            "~0123456789abcdef".to_owned(),
        ];
        for id in others {
            assert_eq!(stem_of(&id), (id.as_str(), "~"));
        }
        assert_eq!(stem_of("note~0123456789abcdef"), ("note", "~"));
        let twice = "note~0123456789abcdef~fedcba9876543210";
        assert_eq!(stem_of(twice), ("note~0123456789abcdef", "~"));
    }
}
