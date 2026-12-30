//! The form of a file that holds one workspace's memory: JSON lines in UTF-8, each ended by one line feed, every object
//! with its members in the order given here. The first line names the form and its version, the last holds the number of
//! revisions and a digest, and one [`Revision`] stands between them for each revision, in the order of the commits that
//! created them. So the first line of a record holds its key, and a revision stands behind the one that it replaced.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// The first line: the word by which a reader knows the file, and a version, of which a reader refuses any other.
const HEAD: &str = "{\"form\":\"eidnara-workspace-memory\",\"version\":1}\n";

/// One revision of a record: a line of the file, and an element of `rows` in the answer to `kernel.project.export`. Decoding
/// holds no member to the words that stand beside it: the daemon's stores do, and a reader of a file has to.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Revision {
    pub object_id: String,
    /// The revision's second id, which a store holds unique beside the first.
    pub decision_id: String,
    /// The `object_id` of the revision that this one corrected; absent on a record's first line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replaces: Option<String>,
    /// From 0.
    pub revision: i64,
    /// The record's source id, equal on every line of one record.
    pub lineage: String,
    /// `assistant`, `model`, `memory_classifier` or `user`.
    pub source_kind: String,
    /// The revision's kind, which a correction can change.
    pub category: String,
    /// `normal` or `sensitive`: the class that a read serves this revision at. It can be lower than on the line of the
    /// revision before it.
    pub sensitivity: String,
    /// This text and the next, as the category, with what the daemon's scan finds masked: no copy of the stored bytes.
    pub summary: String,
    pub rationale: String,
    pub state: RevisionState,
    /// The term of the one person that the record is kept for; absent for a record of the workspace.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own: Option<String>,
    /// The term of the revision's stored author; absent where the store holds none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RevisionState {
    Live,
    /// A later line replaces it.
    Corrected,
    Retired,
}

/// The whole file of `revisions`. The digest in its last line is the SHA-256 over the bytes of every line before that one,
/// each with its line feed.
pub(crate) fn written(revisions: &[Revision]) -> String {
    let mut file = HEAD.to_owned();
    for revision in revisions {
        file += &serde_json::to_string(revision).expect("strings and numbers serialize");
        file.push('\n');
    }
    let (lines, digest) = (revisions.len(), Sha256::digest(&file));
    file += &format!("{{\"lines\":{lines},\"sha256\":\"{digest:x}\"}}\n");
    file
}
