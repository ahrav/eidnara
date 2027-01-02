//! The ids of one memory in the workspaces that hold it. A data root holds an id once, whatever the workspace, so a memory
//! that is read in under another workspace than the one that it was written from gets an id of its own there. That id opens
//! as the first one does, so each id tells which memory it is of, however often and wherever that one was copied.

use crate::identity::tagged_digest;

/// The domain tag of the digest that the end of a copy's id is taken from. Stores hold those ids, so it never changes.
const COPY_TAG: &[u8] = b"eidnara.import.copy.v1";

fn are_hex(digits: &str) -> bool {
    let is_hex = |byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f');
    digits.bytes().all(is_hex)
}

/// What opens each id of the memory that `id` is an id of, and what parts it from the end that says the workspace.
///
/// Of an id in the form that the memory tool and capture give, `mem_` or `dec_` and 32 hexadecimal digits, the first 24
/// digits open each one and nothing parts them: a copy's id has that form too. An id of another form opens each one whole,
/// and `~` and 16 digits stand behind it in a copy's.
pub fn stem_of(id: &str) -> (&str, &'static str) {
    let digits = (id.strip_prefix("mem_")).or_else(|| id.strip_prefix("dec_"));
    if digits.is_some_and(|digits| digits.len() == 32 && are_hex(digits)) {
        return (&id[..id.len() - 8], "");
    }
    match id.rsplit_once('~') {
        Some((first, end)) if !first.is_empty() && end.len() == 16 && are_hex(end) => (first, "~"),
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

/// Whether the two are ids of one memory.
pub(crate) fn are_of_one(id: &str, other: &str) -> bool {
    stem_of(id).0 == stem_of(other).0
}
