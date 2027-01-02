//! What the summaries of a session took, for each project and harness that they ran under, until the session is deleted
//! there. The daemon that counts says what a row of a count holds.

use std::collections::BTreeSet;
use std::time::Instant;

use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use storage::GuardedConn;

use crate::report::reportln;
use crate::{MemoryStore, MemoryStoreError, stored_row_serde_error};

/// The counts stand in `cache_state`, those of one [`SummaryScope`] in one row. The baseline has no table for them, and a
/// build that knows nothing of them reads each session's row as before. No session has such a key: the host refuses an
/// identity that holds a NUL.
const ROWS: &str = "eidnara\0summaries\0";

/// Whose summaries are counted together. None of the three holds a NUL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SummaryScope {
    pub project: String,
    pub harness: String,
    pub session: String,
}

impl SummaryScope {
    fn key(&self) -> String {
        format!("{ROWS}{}\0{}\0{}", self.session, self.project, self.harness)
    }
}

/// The keys that begin with `parts`, each part whole: from the first bound up to the second.
fn keys_of(parts: &[&str]) -> [String; 2] {
    let whole = format!("{ROWS}{}", parts.join("\0"));
    [format!("{whole}\0"), format!("{whole}\u{1}")]
}

/// What one daemon counted for a scope. No two counts of one session id have the same `since_ms`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SummaryCount<Row> {
    pub since_ms: i64,
    /// A number that the daemon drew at its start.
    pub daemon: u64,
    pub rows: Vec<Row>,
}

#[derive(Serialize, Deserialize)]
struct Counts<Row> {
    latest_ms: i64,
    counts: Vec<SummaryCount<Row>>,
}

impl MemoryStore {
    /// The counts of `scope`, the oldest first.
    pub fn summary_counts<Row: DeserializeOwned>(
        &self,
        scope: &SummaryScope,
    ) -> Result<Vec<SummaryCount<Row>>, MemoryStoreError> {
        let counts = self.inner.with_conn(|conn| held(conn, scope))?;
        let counts = counts.map(|counts| serde_json::from_slice::<Counts<Row>>(&counts));
        match counts.transpose() {
            Ok(counts) => Ok(counts.map_or_else(Vec::new, |counts| counts.counts)),
            Err(error) => Err(MemoryStoreError::Serde(error.to_string())),
        }
    }

    /// Puts what `change` makes of the counts of `scope` in their place, in one transaction; where it leaves none, the row
    /// stays as it is. `change` gets the earliest beginning that a new one can have: the first behind that of each count of
    /// the session id, under whatever project and harness, so a reader tells each by its beginning. Counts that cannot be
    /// read are said in the log and begun anew, since no later one could be kept beside them. The row names no activity, as
    /// that of the capture switch. It waits for another writer until `deadline`, and then ends with [`StoreError::Deadline`].
    ///
    /// [`StoreError::Deadline`]: storage::StoreError::Deadline
    pub fn change_summary_counts<Row: Serialize + DeserializeOwned, T>(
        &self,
        scope: &SummaryScope,
        deadline: Instant,
        change: impl FnOnce(&mut Vec<SummaryCount<Row>>, i64) -> T,
    ) -> Result<T, MemoryStoreError> {
        Ok(self.inner.with_conn_fenced_within(deadline, |tx| {
            let counts = held(tx, scope)?;
            let counts = counts.map(|counts| serde_json::from_slice::<Counts<Row>>(&counts));
            let mut counts = match counts.transpose() {
                Ok(counts) => counts.map_or_else(Vec::new, |counts| counts.counts),
                Err(error) => {
                    reportln!("memory-store: a session's counts of summaries begin anew: {error}");
                    Vec::new()
                }
            };
            // The cast makes a number of whatever a damaged row holds.
            let latest: Option<i64> = tx
                .prepare_cached(
                    "SELECT MAX(CAST(json_extract(iif(json_valid(meta), meta, '{}'), '$.latest_ms') AS INTEGER))
                       FROM cache_state WHERE session_id >= ?1 AND session_id < ?2",
                )?
                .query_row(keys_of(&[&scope.session]), |row| row.get(0))?;
            let changed = change(&mut counts, latest.map_or(0, |latest| latest + 1));
            if let Some(latest_ms) = counts.iter().map(|count| count.since_ms).max() {
                let counts = Counts { latest_ms, counts };
                let counts = serde_json::to_string(&counts).map_err(stored_row_serde_error)?;
                tx.prepare_cached(
                    "INSERT INTO cache_state (session_id, row_version, core_state, meta) VALUES (?1, 1, '{}', ?2)
                     ON CONFLICT(session_id) DO UPDATE SET row_version = row_version + 1, meta = excluded.meta",
                )?
                .execute(params![scope.key(), counts])?;
            }
            Ok(changed)
        })?)
    }
}

/// The row's bytes as they stand, so that one that is no text is counts that cannot be read, and no failure of the store.
fn held(conn: &GuardedConn<'_>, scope: &SummaryScope) -> rusqlite::Result<Option<Vec<u8>>> {
    conn.prepare_cached("SELECT CAST(meta AS BLOB) FROM cache_state WHERE session_id = ?1")?
        .query_row([scope.key()], |row| row.get(0))
        .optional()
}

/// Deletes the counts of `session` under each of `projects`, whatever the harness. Says how many rows there were.
pub(crate) fn delete_counts(
    tx: &GuardedConn<'_>,
    session: &str,
    projects: &BTreeSet<String>,
) -> rusqlite::Result<usize> {
    let mut deleted = 0;
    for project in projects {
        deleted += tx
            .prepare_cached("DELETE FROM cache_state WHERE session_id >= ?1 AND session_id < ?2")?
            .execute(keys_of(&[session, project]))?;
    }
    Ok(deleted)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CoreState, ModuleMeta};

    fn of(project: &str, harness: &str, session: &str) -> SummaryScope {
        SummaryScope {
            project: project.into(),
            harness: harness.into(),
            session: session.into(),
        }
    }

    fn soon() -> Instant {
        Instant::now() + std::time::Duration::from_secs(30)
    }

    /// Begins a count as early as one can begin.
    fn begin(counts: &mut Vec<SummaryCount<u64>>, since_ms: i64) {
        counts.push(SummaryCount {
            since_ms,
            daemon: 1,
            rows: vec![7],
        });
    }

    /// The deletion of a session ends its counts under each harness of the project that it is for, in the one
    /// transaction: where they cannot go, the session's own row stays too. The count of another project for the same id stands, and so do those of sessions whose ids begin or
    /// end alike. Fails for a range of keys that ends too late or too early, and for a deletion that leaves the counts to
    /// a second one, which a stop of the daemon can keep from coming.
    #[test]
    fn a_deleted_session_ends_its_counts_for_the_projects_of_the_deletion_alone() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "counts");
        let (core, meta) = (CoreState::empty(), ModuleMeta::default());
        for session in ["s", "without a count"] {
            store.commit(session, None, &core, &meta).unwrap();
        }
        let goes = [of("p", "pi", "s"), of("p", "opencode", "s")];
        let stays = [
            of("q", "pi", "s"),
            of("pp", "pi", "s"),
            of("p", "pi", "ss"),
            of("p", "pi", "s\u{1}"),
            of("p", "pi", "r"),
        ];
        for scope in goes.iter().chain(&stays) {
            store.change_summary_counts(scope, soon(), begin).unwrap();
        }
        let delete = |session: &str| {
            let (queues, projects) = (["p".to_owned()], BTreeSet::from(["p".to_owned()]));
            let asked = crate::memory_capture::AskedLineage {
                is_proven: true,
                is_marked: true,
            };
            store.delete_session_of(session, "/notes", &queues, asked, projects, 5)
        };
        let sql = |sql: &str| store.execute_tag_sql_for_test(sql).unwrap();
        sql("CREATE TRIGGER stays BEFORE DELETE ON cache_state WHEN json_extract(OLD.meta, '$.latest_ms') IS NOT NULL
             BEGIN SELECT RAISE(ABORT, 'the counts stay'); END");
        assert!(delete("s").is_err());
        assert!(store.has_cache_state("s").unwrap());
        sql("DROP TRIGGER stays");
        let rows = |session: &str| delete(session).unwrap().unwrap().rows;
        assert_eq!(rows("s"), rows("without a count") + 2);
        let stands = |scope: &SummaryScope| !store.summary_counts::<u64>(scope).unwrap().is_empty();
        assert!(!goes.iter().any(stands));
        assert!(stays.iter().all(stands));
        assert!(!store.has_cache_state("s").unwrap());
    }

    /// A count has a row of its own and no table, so a build of before opens the store and reads each session's row as it
    /// stood. It names no activity, by which an opening would check its clock.
    #[test]
    fn a_count_changes_no_row_of_a_session() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "counts");
        let (core, meta) = (CoreState::empty(), ModuleMeta::default());
        store.commit("s", None, &core, &meta).unwrap();
        let before = store.load("s").unwrap();
        let scope = of("p", "pi", "s");
        for _ in 0..2 {
            store.change_summary_counts(&scope, soon(), begin).unwrap();
        }
        drop(store);
        let store = MemoryStore::open_for_test(dir.path(), "counts");
        let counts = store.summary_counts::<u64>(&scope).unwrap();
        assert_eq!(
            counts
                .iter()
                .map(|count| count.since_ms)
                .collect::<Vec<_>>(),
            [0, 1]
        );
        let after = store.load("s").unwrap();
        assert_eq!(after.row_version, before.row_version);
        assert_eq!((after.core, after.meta), (before.core, before.meta));
        let active: i64 = store
            .with_conn_for_test(|conn| {
                let sql = "SELECT last_activity_at FROM cache_state WHERE session_id = ?1";
                conn.query_row(sql, [scope.key()], |row| row.get(0))
            })
            .unwrap();
        assert_eq!(active, 0);
    }
}
