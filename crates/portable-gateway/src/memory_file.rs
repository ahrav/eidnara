//! The form of a file that holds one workspace's memory: JSON lines in UTF-8, each ended by one line feed, every object
//! with its members in the order given here. The first line names the form, its version and the term of the workspace that
//! the file was written from, the last holds the number of revisions and a digest, and one [`Revision`] stands between them
//! for each revision, in the order of the commits that created them. So the first line of a record holds its key, and a
//! revision stands behind the one that it replaced.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::export::{EXPORT_BOUNDS, MOST_BYTES};

/// The first line around its term: the word by which a reader knows the file, and a version, the one that a reader takes.
const HEAD: [&str; 2] = [
    "{\"form\":\"eidnara-workspace-memory\",\"version\":1,\"workspace\":\"",
    "\"}\n",
];

/// The source kinds that the daemon's `kernel.commit` takes (`derive_classes` in its `kernel_routes/commit.rs`), which are
/// those that it exports.
const SOURCE_KINDS: [&str; 4] = ["assistant", "model", "memory_classifier", "user"];

/// One revision of a record: a line of the file, and an element of `rows` in the answer to `kernel.project.export`. Decoding
/// holds no member to the words that stand beside it: the daemon's stores do, and `read` does for a file.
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

/// A member that is a string where it stands: a `null` in the place of a person's term or of an id is no absent member.
fn present<'de, D: serde::Deserializer<'de>>(member: D) -> Result<Option<String>, D::Error> {
    String::deserialize(member).map(Some)
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RevisionState {
    Live,
    /// A later line replaces it.
    Corrected,
    Retired,
}

/// The whole file of `revisions` of the workspace that the [`shared_scope`](crate::identity::shared_scope) `workspace`
/// names. The digest in its last line is the SHA-256 over the bytes of every line before that one, each with its line feed.
pub(crate) fn written(workspace: &str, revisions: &[Revision]) -> String {
    let mut file = HEAD.join(workspace);
    for revision in revisions {
        file += &serde_json::to_string(revision).expect("strings and numbers serialize");
        file.push('\n');
    }
    let last = last_line(revisions.len(), &file);
    file + &last
}

/// The last line of a file of `lines` revisions whose every line ahead of it stands in `ahead`.
fn last_line(lines: usize, ahead: &str) -> String {
    let digest = Sha256::digest(ahead);
    format!("{{\"lines\":{lines},\"sha256\":\"{digest:x}\"}}\n")
}

/// The list that stands at the place of an export whose memory is more than one file holds, written last: the state
/// that the files are of, as the daemon's pages named it, and the SHA-256 of each file in their order, the first
/// beside the list under its name with `.1` behind it. One line of JSON with its members in the order given here.
pub(crate) fn listed(snapshot: &str, files: &[String]) -> String {
    let text = |value: serde_json::Value| value.to_string();
    let (snapshot, count, files) = (text(snapshot.into()), files.len(), text(files.into()));
    format!(
        "{{\"form\":\"eidnara-workspace-memory-files\",\"version\":1,\"snapshot\":{snapshot},\"count\":{count},\"files\":{files}}}\n"
    )
}

/// The digests of the files that `list` names, where it is a whole list as [`listed`] writes one.
pub(crate) fn list_of(list: &[u8]) -> Option<Vec<String>> {
    #[derive(Deserialize)]
    struct List {
        snapshot: String,
        files: Vec<String>,
    }
    let List { snapshot, files } = serde_json::from_slice(list).ok()?;
    (listed(&snapshot, &files).as_bytes() == list).then_some(files)
}

/// Why a file gives no revisions, in the operator's words: bytes of it are gone, further or changed since an export wrote
/// it, or it is longer than any that an export writes; or its first line names another form or version or no workspace, or a
/// line behind that one is none that an export writes.
const NOT_WHOLE: &str = "the file is not whole";
pub(crate) const ANOTHER_FORM: &str = "the file is of another form";

/// Whether `term` is `kind` and the 64 lower-case hexadecimal digits of a digest.
pub(crate) fn is_term(term: &str, kind: &str) -> bool {
    let is_hex = |byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f');
    (term.strip_prefix(kind)).is_some_and(|digest| digest.len() == 64 && digest.bytes().all(is_hex))
}

/// The term of the workspace that the whole file `file` was written from, and its revisions in the file's order.
pub(crate) fn read(file: &[u8]) -> Result<(&str, Vec<Revision>), &'static str> {
    if !file.starts_with(HEAD[0].as_bytes()) {
        let is_cut = HEAD[0].as_bytes().starts_with(file);
        return Err(if is_cut { NOT_WHOLE } else { ANOTHER_FORM });
    }
    let whole = || {
        let is_short = file.len() as u64 <= MOST_BYTES;
        let file = std::str::from_utf8(file).ok().filter(|_| is_short)?;
        let last = file.strip_suffix('\n')?.rfind('\n')? + 1;
        let (ahead, last) = file.split_at(last);
        let (workspace, lines) = ahead[HEAD[0].len()..].split_once(HEAD[1])?;
        let lines = lines.split_terminator('\n');
        let count = lines.clone().take(EXPORT_BOUNDS[0] + 1).count();
        let is_whole = count <= EXPORT_BOUNDS[0] && last == last_line(count, ahead);
        is_whole.then_some((workspace, lines))
    };
    let (workspace, lines) = whole().ok_or(NOT_WHOLE)?;
    let revisions: Result<Vec<Revision>, _> = lines.map(serde_json::from_str).collect();
    match revisions {
        // The decoder takes a member that is `null`, members in another order and an array in an object's place too.
        Ok(revisions)
            if is_term(workspace, "project:")
                && are_records(&revisions)
                && written(workspace, &revisions).as_bytes() == file =>
        {
            Ok((workspace, revisions))
        }
        _ => Err(ANOTHER_FORM),
    }
}

/// Whether `row` holds the words that [`Revision`] gives its members, a category, a lineage and ids that are not blank,
/// a revision from 0 and a term in the place of each person.
pub(crate) fn is_line(row: &Revision) -> bool {
    let ids = [&row.object_id, &row.decision_id];
    let words = [&row.lineage, &row.category];
    row.revision >= 0
        && SOURCE_KINDS.contains(&row.source_kind.as_str())
        && ["normal", "sensitive"].contains(&row.sensitivity.as_str())
        && ids.iter().chain(&words).all(|word| !word.trim().is_empty())
        && (row.own.iter().chain(&row.author)).all(|term| is_term(term, "principal:"))
}

/// Whether each of `revisions` is a line as [`is_line`] says, with ids that no other holds, and each corrected one alone
/// is replaced, once, by a later line of the same record.
pub(crate) fn are_records(revisions: &[Revision]) -> bool {
    let (mut keys, mut second_ids) = (HashSet::new(), HashSet::new());
    let mut corrected: HashMap<&str, &Revision> = HashMap::new();
    let fits = revisions.iter().all(|row| {
        let follows = row.replaces.as_deref().is_none_or(|before| {
            corrected.remove(before).is_some_and(|before| {
                before.revision < row.revision
                    && (&before.lineage, &before.source_kind, &before.own)
                        == (&row.lineage, &row.source_kind, &row.own)
            })
        });
        if row.state == RevisionState::Corrected {
            corrected.insert(&row.object_id, row);
        }
        follows
            && is_line(row)
            && keys.insert(&row.object_id)
            && second_ids.insert(&row.decision_id)
    });
    fits && corrected.is_empty()
}
