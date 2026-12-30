//! Which project holds an evidence row, read from what its writer has stored with it.
//!
//! No column of the row names a project. The operation key of the row's commit does for a route and for the reviewer,
//! and the scope of the row's source descriptor does for the source publisher. A row that merely cites the evidence can
//! be another project's, and a route's caller chooses the producer and the row's own identities, so none is read.

use rusqlite::{OptionalExtension, Transaction, params};

use crate::cas::is_artifact_digest;
use crate::local_file::CAPTURE_ID_PREFIX;
use crate::scope::load_scope_terms;
use crate::source_descriptor::{SOURCE_DESCRIPTOR_KIND, stored_detail};
use crate::{CachedSql, Envelope, KernelError, KernelStore, ProjectScope, map_sqlite};

// policy-digest:serving-start
/// The digest of the project that `key` opens with, as a route's operation key does.
fn project_of_key(key: &str) -> Option<&str> {
    let (digest, _) = key.split_once(':')?;
    is_artifact_digest(digest).then_some(digest)
}

/// [`project_of_key`] of the commit that wrote an evidence row. The reviewer's key is its capture's evidence id, whose
/// digest stands behind a prefix.
fn project_of_writer(key: &str) -> Option<&str> {
    project_of_key(key.strip_prefix(CAPTURE_ID_PREFIX).unwrap_or(key))
}

/// Whether `project` is the one that the operation key `key` of an evidence row's commit names, or `None` where it names
/// none.
pub(crate) fn key_names(key: &str, project: &ProjectScope) -> Option<bool> {
    project_of_writer(key).map(|named| named == project.digest())
}

/// [`KernelStore::evidence_holder`] in `tx`, whose own rows count too.
pub(crate) fn holder_in(tx: &Transaction<'_>, id: &str) -> Result<Option<String>, KernelError> {
    // The registry holds the row's commit as well; a row whose two copies differ is damaged and names nobody.
    let row: Option<(String, i64)> = tx
        .query_row_cached(
            "SELECT c.operation_key,e.created_commit_seq FROM evidence_meta e
             JOIN commit_log c ON c.commit_seq=e.created_commit_seq
             JOIN object_registry o USING(object_id,created_commit_seq) WHERE e.evidence_id=?1",
            [id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(map_sqlite)?;
    let Some((key, created)) = row else {
        return Ok(None);
    };
    if let Some(project) = project_of_writer(&key) {
        return Ok(Some(project.to_owned()));
    }
    // The publisher describes a row in the row's own commit, and behind it only where it retained the row alone. A
    // descriptor that was retired since counts.
    let retained_alone = key.starts_with("source-evidence:");
    let mut statement = tx
        .prepare_cached(
            "SELECT c.operation_key,b.scope_id,b.object_id,b.observation_payload FROM observations b
             LEFT JOIN commit_log c ON c.commit_seq=b.created_commit_seq
             WHERE b.evidence_id=?1 AND b.observation_kind=?2 AND (?3 OR b.created_commit_seq=?4)",
        )
        .map_err(map_sqlite)?;
    let mut descriptors = statement
        .query(params![id, SOURCE_DESCRIPTOR_KIND, retained_alone, created])
        .map_err(map_sqlite)?;
    let mut holder = None;
    while let Some(row) = descriptors.next().map_err(map_sqlite)? {
        // A descriptor whose commit is gone can have named another holder.
        let Some(key) = row.get::<_, Option<String>>(0).map_err(map_sqlite)? else {
            return Ok(None);
        };
        // A descriptor under such a key is a route's row, whatever its scope says.
        if project_of_key(&key).is_none() {
            let object_id: String = row.get(2).map_err(map_sqlite)?;
            let detail = stored_detail(&row.get::<_, Vec<u8>>(3).map_err(map_sqlite)?)?;
            if detail.evidence_id != id || !detail.is_consistent_with(&object_id) {
                return Err(KernelError::CorruptCanonicalRow);
            }
            let terms = match row.get::<_, Option<String>>(1).map_err(map_sqlite)? {
                Some(scope_id) => load_scope_terms(tx, &scope_id)?,
                None => None,
            };
            let project = terms.as_deref().and_then(ProjectScope::named_by);
            let project = project.map(|project| project.digest().to_owned());
            if project.is_none() || (holder.is_some() && holder != project) {
                return Ok(None);
            }
            holder = project;
        }
    }
    Ok(holder)
}

/// Whether `project` holds the evidence row `id`, live or retired, or `None` where the holder is not readable, as for a
/// row never written. So is it for a row or a descriptor that [`holder_in`] refuses as
/// [`KernelError::CorruptCanonicalRow`]: another project's damaged row fails this project's read only where the damage
/// fails a statement or a column's type.
pub(crate) fn holds(
    tx: &Transaction<'_>,
    id: &str,
    project: &ProjectScope,
) -> Result<Option<bool>, KernelError> {
    match holder_in(tx, id) {
        Ok(holder) => Ok(holder.map(|holder| holder == project.digest())),
        Err(KernelError::CorruptCanonicalRow) => Ok(None),
        Err(error) => Err(error),
    }
}

// policy-digest:serving-end

/// Whether the evidence row `id` is another project's than `project`'s. A row whose holder is not readable is nobody's
/// elsewhere, since the store can hide it from no project it may belong to.
pub(crate) fn held_elsewhere(
    tx: &Transaction<'_>,
    id: &str,
    project: &ProjectScope,
) -> Result<bool, KernelError> {
    Ok(holds(tx, id, project)? == Some(false))
}

/// Refuses the commit in work, `tx`, where the evidence row that it wrote does not read back as `holder`'s.
pub(crate) fn check_holder(
    tx: &Transaction<'_>,
    evidence_id: &str,
    holder: Option<&ProjectScope>,
) -> Result<(), KernelError> {
    let Some(holder) = holder else {
        return Ok(());
    };
    match holder_in(tx, evidence_id)? {
        Some(read) if read == holder.digest() => Ok(()),
        _ => Err(KernelError::Conflict),
    }
}

impl Envelope<'_> {
    /// Whether another project than `project` holds the evidence row `evidence_id`, live or retired. It is `false`
    /// where the holder is not readable ([`KernelStore::evidence_holder`]), as for an id never written, and where that
    /// read answers [`KernelError::CorruptCanonicalRow`]. Its other errors are returned.
    pub fn evidence_held_elsewhere(
        &self,
        evidence_id: &str,
        project: &ProjectScope,
    ) -> Result<bool, KernelError> {
        held_elsewhere(self.tx, evidence_id, project)
    }
}

impl KernelStore {
    /// The digest of the project that holds the evidence row `evidence_id`, live or retired, or `None` where it is not
    /// readable: no such row stands, its registry names another commit, or its commit's key names no project and the source descriptors that its writer
    /// wrote for it do not all name one and the same. A descriptor with no scope, or whose scope names no single exact
    /// project, makes the row not readable, also beside others that agree. For a row that was retained alone the answer
    /// is that of the descriptors which stand at the read.
    ///
    /// # Errors
    ///
    /// The store's read errors, and [`KernelError::CorruptCanonicalRow`] for a descriptor whose detail names other
    /// evidence or for scope terms that do not load.
    pub fn evidence_holder(&self, evidence_id: &str) -> Result<Option<String>, KernelError> {
        let (_, holder) = self.read_snapshot(0, |tx, _| holder_in(tx, evidence_id))?;
        Ok(holder)
    }
}
