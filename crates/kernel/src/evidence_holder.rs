//! Which project holds an evidence row, read from what its writer has stored with it.
//!
//! No column of the row names a project. The operation key of the row's commit does for a route and for the reviewer,
//! and the scope of the row's source descriptor does for the source publisher. A row that merely cites the evidence can
//! be another project's, and a route's caller chooses the producer and the row's own identities, so none is read.

use rusqlite::{OptionalExtension, Transaction, params};

use crate::cas::is_artifact_digest;
use crate::local_file::CAPTURE_ID_PREFIX;
use crate::scope::load_scope_terms;
use crate::source_descriptor::SOURCE_DESCRIPTOR_KIND;
use crate::{CachedSql, KernelError, KernelStore, ProjectScope, map_sqlite};

/// The project whose digest `key` opens with, in a route's operation key or in the reviewer's, which is its capture's
/// evidence id.
fn project_of_key(key: &str) -> Option<&str> {
    let key = key.strip_prefix(CAPTURE_ID_PREFIX).unwrap_or(key);
    let (digest, _) = key.split_once(':')?;
    is_artifact_digest(digest).then_some(digest)
}

/// [`KernelStore::evidence_holder`] in `tx`, whose own rows count too.
fn holder_in(tx: &Transaction<'_>, id: &str) -> Result<Option<String>, KernelError> {
    let key: Option<String> = tx
        .query_row_cached(
            "SELECT c.operation_key FROM evidence_meta e
             JOIN commit_log c ON c.commit_seq=e.created_commit_seq WHERE e.evidence_id=?1",
            [id],
            |row| row.get(0),
        )
        .optional()
        .map_err(map_sqlite)?;
    let Some(key) = key else {
        return Ok(None);
    };
    if let Some(project) = project_of_key(&key) {
        return Ok(Some(project.to_owned()));
    }
    // A retired descriptor counts: the row keeps its holder for as long as it stands.
    let mut statement = tx
        .prepare_cached(
            "SELECT DISTINCT c.operation_key,b.scope_id FROM observations b
             JOIN commit_log c ON c.commit_seq=b.created_commit_seq
             WHERE b.evidence_id=?1 AND b.observation_kind=?2",
        )
        .map_err(map_sqlite)?;
    let mut descriptors = statement
        .query(params![id, SOURCE_DESCRIPTOR_KIND])
        .map_err(map_sqlite)?;
    let mut holder = None;
    while let Some(row) = descriptors.next().map_err(map_sqlite)? {
        let key: String = row.get(0).map_err(map_sqlite)?;
        // A descriptor under such a key is a route's row, whatever its scope says.
        if project_of_key(&key).is_none() {
            let scope_id: Option<String> = row.get(1).map_err(map_sqlite)?;
            let terms = load_scope_terms(tx, &scope_id.unwrap_or_default())?;
            let project = terms.as_deref().and_then(ProjectScope::named_by);
            if project.is_none() || (holder.is_some() && holder != project) {
                return Ok(None);
            }
            holder = project;
        }
    }
    Ok(holder.map(|project| project.digest().to_owned()))
}

/// Refuses the commit in work, `tx`, where the evidence row that it wrote does not read back as `holder`'s.
pub(crate) fn check_holder(
    tx: &Transaction<'_>,
    evidence_id: &str,
    holder: Option<&ProjectScope>,
) -> Result<(), KernelError> {
    match holder.map(ProjectScope::digest) {
        Some(named) if holder_in(tx, evidence_id)?.as_deref() != Some(named) => {
            Err(KernelError::Conflict)
        }
        _ => Ok(()),
    }
}

impl KernelStore {
    /// The digest of the project that holds the evidence row `evidence_id`, live or retired, or `None` where it is not
    /// readable: no such row stands, its writer named no project, or its descriptors name none or two.
    ///
    /// # Errors
    ///
    /// The store's read errors, [`KernelError::CorruptCanonicalRow`] for a damaged scope among them.
    pub fn evidence_holder(&self, evidence_id: &str) -> Result<Option<String>, KernelError> {
        let (_, holder) = self.read_snapshot(0, |tx, _| holder_in(tx, evidence_id))?;
        Ok(holder)
    }
}
