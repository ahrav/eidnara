//! The form of a file that holds one workspace's memory: JSON lines in UTF-8, each ended by one line feed, every object
//! with its members in the order given here. The first line names the form and its version, the last holds the number of
//! revisions and a digest, and one [`Revision`] stands between them for each revision, in the order of the commits that
//! created them. So the first line of a record holds its key, and a revision stands behind the one that it replaced.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::export::EXPORT_BOUNDS;
use crate::seed::present;

/// The first line: the word by which a reader knows the file, and a version, of which a reader refuses any other.
const HEAD: &str = "{\"form\":\"eidnara-workspace-memory\",\"version\":1}\n";

const SOURCE_KINDS: [&str; 4] = ["assistant", "model", "memory_classifier", "user"];
const CLASSES: [&str; 2] = ["normal", "sensitive"];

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
    #[serde(deserialize_with = "present")]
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
    #[serde(deserialize_with = "present")]
    pub own: Option<String>,
    /// The term of the revision's stored author; absent where the store holds none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "present")]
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
    file += &last_line(&file);
    file
}

/// The last line of a file whose lines before it are `ahead`, the first among them.
fn last_line(ahead: &str) -> String {
    let (lines, digest) = (ahead.lines().count() - 1, Sha256::digest(ahead));
    format!("{{\"lines\":{lines},\"sha256\":\"{digest:x}\"}}\n")
}

/// The most bytes of a file that a reader takes: the lines have the bytes of the page that an export reads, and the first
/// and the last line come beside them.
pub const MOST_BYTES: usize = (EXPORT_BOUNDS[1] + 1) << 20;

const NOT_WHOLE: &str = "the file is not whole";
const OTHER_FORM: &str = "the file is of another form";

/// The revisions of `file`, or in the operator's words why it is no file that [`written`] gives. No line between the first
/// and the last is read ahead of the last one's digest.
pub(crate) fn revisions(file: &[u8]) -> Result<Vec<Revision>, &'static str> {
    if !file.starts_with(HEAD.as_bytes()) {
        return Err(OTHER_FORM);
    }
    if file.len() > MOST_BYTES {
        return Err(NOT_WHOLE);
    }
    let file = std::str::from_utf8(file).map_err(|_| NOT_WHOLE)?;
    let before_last = file.strip_suffix('\n').and_then(|file| file.rfind('\n'));
    let (ahead, last) = file.split_at(before_last.ok_or(NOT_WHOLE)? + 1);
    if last != last_line(ahead) {
        return Err(NOT_WHOLE);
    }
    let lines = ahead[HEAD.len()..].lines().map(serde_json::from_str);
    let revisions: Vec<Revision> = lines.collect::<Result<_, _>>().map_err(|_| OTHER_FORM)?;
    if are_records(&revisions) {
        Ok(revisions)
    } else {
        Err(OTHER_FORM)
    }
}

/// Whether every word is one that the form knows, no id stands on two lines, and one later line of the same record, kept
/// for the same person, replaces each corrected line and no other. That line has a higher revision, not always the next one,
/// and the lineage and the source kind of the one that it replaces.
fn are_records(revisions: &[Revision]) -> bool {
    let mut corrected: HashMap<&str, &Revision> = HashMap::new();
    let mut seen = HashSet::new();
    for line in revisions {
        let follows = line.replaces.as_deref().is_none_or(|id| {
            corrected.remove(id).is_some_and(|before| {
                before.revision < line.revision
                    && (&before.lineage, &before.source_kind, &before.own)
                        == (&line.lineage, &line.source_kind, &line.own)
            })
        });
        let is_known = SOURCE_KINDS.contains(&line.source_kind.as_str())
            && CLASSES.contains(&line.sensitivity.as_str());
        if !is_known || !follows || !seen.insert(&line.object_id) {
            return false;
        }
        if line.state == RevisionState::Corrected {
            corrected.insert(&line.object_id, line);
        }
    }
    corrected.is_empty()
}
