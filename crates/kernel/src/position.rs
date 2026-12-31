//! Prototype of the outside seat h458 (explore, fields; statement O2.1): the store's position, as a database names a
//! replication position. It says which store, how far, and by which history.
//!
//! ```text
//! store   = the first 32 hexadecimal characters of SHA-256("eidnara.store.position.id.v0\0" ‖ incarnation id)
//! chain_0 = SHA-256("eidnara.store.position.chain.v0\0" ‖ incarnation id)
//! chain_i = SHA-256(chain_(i-1) ‖ commit_seq_i as 8 big-endian bytes ‖ the length of transaction_id_i as 8 ‖ it)
//! ```
//!
//! A commit's `transaction_id` is a digest of its producer, operation key and request digest, so two stores that
//! reach one commit sequence by two histories have two chains, where their ids and sequences are equal. The chain is
//! a function of `kernel_format_marker` and `commit_log` as they stand: nothing is added to the schema. What was
//! walked once is kept in memory, one value every [`STRIDE`] commits and the farthest one, so the position at the tip
//! reads only the commits behind the farthest value and the position at an older commit at most [`STRIDE`] of them.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, PoisonError};

use sha2::{Digest, Sha256};

use super::envelope::{PROJECT_SCOPES_SQL, Preview};
use super::{CommitReadIncarnation, KernelError, ProjectScope, map_sqlite};

const ID_TAG: &[u8] = b"eidnara.store.position.id.v0\0";
const CHAIN_TAG: &[u8] = b"eidnara.store.position.chain.v0\0";

/// The commits between two kept values of the chain.
const STRIDE: usize = 1024;

/// Which store, how far, and by which history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorePosition {
    /// A digest of the store's incarnation id, which a copy of the store's file carries along.
    pub store: String,
    /// The commit sequence the position stands at.
    pub seq: i64,
    /// The chain over every commit up to `seq`, in lower-case hexadecimal.
    pub chain: String,
}

/// What a position that a caller kept is to the store that stands now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeptPosition {
    /// The kept position lies on this store's history: the store is the same one, as it was or written further.
    Continues,
    /// This store is the kept one's and holds fewer commits than the kept position names.
    Behind,
    /// This store has the kept store's id and another history at the kept position.
    Diverged,
    /// This store has another id.
    OtherStore,
}

impl KeptPosition {
    /// The word of the answer.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Continues => "continues",
            Self::Behind => "behind",
            Self::Diverged => "diverged",
            Self::OtherStore => "other_store",
        }
    }
}

/// The chain's values that one history has been walked to: the start, one every [`STRIDE`] commits, and the farthest.
struct Walked {
    marks: Vec<(i64, [u8; 32])>,
    farthest: (i64, [u8; 32]),
    /// The commits walked behind the last mark.
    since_mark: usize,
}

/// One entry a history: a store's id with the open and the restore generation that read it. `commit_log` only grows
/// within one, so a value walked under one snapshot holds under every later one.
static WALKED: LazyLock<Mutex<HashMap<(String, CommitReadIncarnation), Walked>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn store_id(incarnation_id: &str) -> String {
    let digest = Sha256::new()
        .chain_update(ID_TAG)
        .chain_update(incarnation_id.as_bytes())
        .finalize();
    hex(&digest[..16])
}

fn step(previous: &[u8; 32], seq: i64, transaction_id: &str) -> [u8; 32] {
    Sha256::new()
        .chain_update(previous)
        .chain_update(seq.to_be_bytes())
        .chain_update((transaction_id.len() as u64).to_be_bytes())
        .chain_update(transaction_id.as_bytes())
        .finalize()
        .into()
}

impl Preview<'_> {
    fn incarnation_id(&self) -> Result<String, KernelError> {
        self.tx
            .query_row(
                "SELECT database_incarnation_id FROM kernel_format_marker WHERE singleton=1",
                [],
                |row| row.get(0),
            )
            .map_err(map_sqlite)
    }

    /// The chain over every commit of this snapshot at or before `through`, which is no lower than 0, and the last
    /// commit it covers. It reads on from the farthest kept value, or from the last kept value at or before
    /// `through` where the farthest lies past it.
    fn chain_through(
        &self,
        incarnation_id: &str,
        through: i64,
    ) -> Result<(i64, [u8; 32]), KernelError> {
        let mut histories = WALKED.lock().unwrap_or_else(PoisonError::into_inner);
        let walked = histories
            .entry((incarnation_id.to_owned(), self.incarnation))
            .or_insert_with(|| {
                let start: [u8; 32] = Sha256::new()
                    .chain_update(CHAIN_TAG)
                    .chain_update(incarnation_id.as_bytes())
                    .finalize()
                    .into();
                Walked {
                    marks: vec![(0, start)],
                    farthest: (0, start),
                    since_mark: 0,
                }
            });
        let extends = walked.farthest.0 <= through;
        let (mut seq, mut value) = if extends {
            walked.farthest
        } else {
            let behind = walked.marks.partition_point(|(mark, _)| *mark <= through);
            walked.marks[behind - 1]
        };
        let mut statement = self
            .tx
            .prepare_cached(
                "SELECT commit_seq,transaction_id FROM commit_log WHERE commit_seq>?1 AND commit_seq<=?2 ORDER BY commit_seq",
            )
            .map_err(map_sqlite)?;
        let mut rows = statement.query([seq, through]).map_err(map_sqlite)?;
        while let Some(row) = rows.next().map_err(map_sqlite)? {
            let next: i64 = row.get(0).map_err(map_sqlite)?;
            let transaction_id: String = row.get(1).map_err(map_sqlite)?;
            value = step(&value, next, &transaction_id);
            seq = next;
            if extends {
                walked.farthest = (seq, value);
                walked.since_mark += 1;
                if walked.since_mark == STRIDE {
                    walked.marks.push((seq, value));
                    walked.since_mark = 0;
                }
            }
        }
        Ok((seq, value))
    }

    fn tip(&self) -> Result<i64, KernelError> {
        self.tx
            .query_row(
                "SELECT COALESCE(MAX(commit_seq),0) FROM commit_log",
                [],
                |row| row.get(0),
            )
            .map_err(map_sqlite)
    }

    /// The store's position at this snapshot's tip.
    pub fn store_position(&self) -> Result<StorePosition, KernelError> {
        let incarnation_id = self.incarnation_id()?;
        let (seq, chain) = self.chain_through(&incarnation_id, self.tip()?)?;
        Ok(StorePosition {
            store: store_id(&incarnation_id),
            seq,
            chain: hex(&chain),
        })
    }

    /// What `kept`, a position that [`Preview::store_position`] gave at an earlier time or on another store, is to
    /// the store of this snapshot.
    pub fn kept_position(&self, kept: &StorePosition) -> Result<KeptPosition, KernelError> {
        let incarnation_id = self.incarnation_id()?;
        if store_id(&incarnation_id) != kept.store {
            return Ok(KeptPosition::OtherStore);
        }
        let tip = self.tip()?;
        if tip < kept.seq {
            return Ok(KeptPosition::Behind);
        }
        if kept.seq < 0 {
            return Ok(KeptPosition::Diverged);
        }
        let (seq, chain) = self.chain_through(&incarnation_id, kept.seq)?;
        Ok(if seq == kept.seq && hex(&chain) == kept.chain {
            KeptPosition::Continues
        } else {
            KeptPosition::Diverged
        })
    }
}

const PROJECT_TAG: &[u8] = b"eidnara.store.position.project.v0\0";

/// The scopes whose decisions a project's position counts for the reader of a [`ProjectScope`]: those that hold the
/// exact `project` term `?1` and no `entity` term, and those that hold it beside the exact `entity` term `?4`, the
/// reader's own, where it has one. A scope that names another principal's `entity` is no part of it, so a record that
/// is kept for another principal moves nothing that this reader is given.
static READER_SCOPES_SQL: LazyLock<String> = LazyLock::new(|| {
    format!(
        "{PROJECT_SCOPES_SQL} AND NOT EXISTS(
             SELECT 1 FROM scope_term other WHERE other.scope_id=scope_term.scope_id
               AND other.dimension='entity' AND NOT (other.operator='exact' AND other.exact_value IS ?4))"
    )
});

/// One project's own position in a store, as one reader is served the project: which store, how many commits changed
/// a decision that this reader is served, and the chain over those commits alone. Each step of the chain takes the
/// commit's place among those commits and its transaction id, and not the store's commit sequence, so no commit of
/// another project, none of a record that is kept for another principal, and none of the daemon's own moves the
/// count or the chain. Two positions that are equal say that no decision of the reader's was written between them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectPosition {
    /// A digest of the store's incarnation id.
    pub store: String,
    /// The commits that hold a change of a decision under one of the reader's scopes of the project.
    pub count: i64,
    /// The chain over those commits, in lower-case hexadecimal.
    pub chain: String,
}

/// The farthest that one project's chain has been walked: the count, the commit sequence it was walked through,
/// and the chain there.
type Farthest = (i64, i64, [u8; 32]);

/// The farthest value of each reader of a project of a history: the store's id with the open and the restore
/// generation that read it, and the project's digest with the reader's `entity` behind a zero byte.
type WalkedProjects = HashMap<(String, CommitReadIncarnation, String), Farthest>;

/// One entry a project of a history, as [`WALKED`] has one a history.
static WALKED_PROJECTS: LazyLock<Mutex<WalkedProjects>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn project_start(incarnation_id: &str, digest: &str) -> Farthest {
    let start = Sha256::new()
        .chain_update(PROJECT_TAG)
        .chain_update(incarnation_id.as_bytes())
        .chain_update(digest.as_bytes())
        .finalize();
    (0, 0, start.into())
}

impl Preview<'_> {
    /// Walks a project's chain on from `from` over the commits of this snapshot behind the one that `from` was walked
    /// through and at or before `tip`, and stops behind `through` commits of the project. From the start it goes by
    /// the project's decisions, and from a later commit by the commits, which are few behind a kept value.
    fn project_walk(
        &self,
        project: &ProjectScope,
        from: Farthest,
        tip: i64,
        through: i64,
    ) -> Result<Farthest, KernelError> {
        static BY_DECISIONS: LazyLock<String> = LazyLock::new(|| {
            let scopes = READER_SCOPES_SQL.as_str();
            format!(
                "SELECT DISTINCT c.commit_seq,c.transaction_id FROM decisions d
                 JOIN change_event e ON e.object_id=d.object_id
                 JOIN commit_log c ON c.commit_seq=e.commit_seq
                 WHERE d.scope_id IN ({scopes}) AND c.commit_seq>?2 AND c.commit_seq<=?3
                 ORDER BY c.commit_seq"
            )
        });
        static BY_COMMITS: LazyLock<String> = LazyLock::new(|| {
            let scopes = READER_SCOPES_SQL.as_str();
            format!(
                "SELECT c.commit_seq,c.transaction_id FROM commit_log c
                 WHERE c.commit_seq>?2 AND c.commit_seq<=?3 AND EXISTS(
                     SELECT 1 FROM change_event e JOIN decisions d ON d.object_id=e.object_id
                     WHERE e.commit_seq=c.commit_seq AND d.scope_id IN ({scopes}))
                 ORDER BY c.commit_seq"
            )
        });
        let sql = if from.1 == 0 {
            BY_DECISIONS.as_str()
        } else {
            BY_COMMITS.as_str()
        };
        let mut statement = self.tx.prepare_cached(sql).map_err(map_sqlite)?;
        let mut rows = statement
            .query(rusqlite::params![
                project.digest(),
                from.1,
                tip,
                project.entity()
            ])
            .map_err(map_sqlite)?;
        let (mut count, mut seq, mut value) = from;
        while count < through {
            let Some(row) = rows.next().map_err(map_sqlite)? else {
                break;
            };
            seq = row.get(0).map_err(map_sqlite)?;
            let transaction_id: String = row.get(1).map_err(map_sqlite)?;
            count += 1;
            value = step(&value, count, &transaction_id);
        }
        Ok((count, seq, value))
    }

    /// The project's own position at this snapshot's tip.
    pub fn project_position(&self, project: &ProjectScope) -> Result<ProjectPosition, KernelError> {
        let incarnation_id = self.incarnation_id()?;
        let tip = self.tip()?;
        let key = (
            incarnation_id.clone(),
            self.incarnation,
            format!("{}\0{}", project.digest(), project.entity().unwrap_or("")),
        );
        let mut walked = WALKED_PROJECTS
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        // A value that a later snapshot walked past this one's tip is not this snapshot's.
        let kept = walked
            .get(&key)
            .copied()
            .filter(|farthest| farthest.1 <= tip);
        let is_ahead = walked.contains_key(&key) && kept.is_none();
        let from = kept.unwrap_or_else(|| project_start(&incarnation_id, project.digest()));
        let (count, _, chain) = self.project_walk(project, from, tip, i64::MAX)?;
        if !is_ahead {
            walked.insert(key, (count, tip, chain));
        }
        Ok(ProjectPosition {
            store: store_id(&incarnation_id),
            count,
            chain: hex(&chain),
        })
    }

    /// What `kept`, a position that [`Preview::project_position`] gave of this project at an earlier time or on
    /// another store, is to the project in the store of this snapshot.
    pub fn kept_project_position(
        &self,
        project: &ProjectScope,
        kept: &ProjectPosition,
    ) -> Result<KeptPosition, KernelError> {
        let now = self.project_position(project)?;
        if now.store != kept.store {
            return Ok(KeptPosition::OtherStore);
        }
        if now.count < kept.count {
            return Ok(KeptPosition::Behind);
        }
        let (count, chain) = if now.count == kept.count {
            (now.count, now.chain)
        } else if kept.count < 0 {
            return Ok(KeptPosition::Diverged);
        } else {
            let incarnation_id = self.incarnation_id()?;
            let start = project_start(&incarnation_id, project.digest());
            let (count, _, chain) = self.project_walk(project, start, self.tip()?, kept.count)?;
            (count, hex(&chain))
        };
        Ok(if count == kept.count && chain == kept.chain {
            KeptPosition::Continues
        } else {
            KeptPosition::Diverged
        })
    }
}
