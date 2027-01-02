//! The cut of an erased memory's texts out of what the store keeps of its project's sessions, open or ended.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::{Duration, Instant};

use rusqlite::{OptionalExtension, functions::Context, params, types::ValueRef};
use serde_json::{Value, json};
use storage::GuardedConn;

use crate::erased_words::{ERASED, ErasedWords};
use crate::memory_reviewer_jobs::close_reserved_jobs_of_identity_tx;
use crate::{
    Claim, HistorySummarizerDurableState, MemoryStore, MemoryStoreError, current_time_ms,
    next_row_version, refuse_serde,
};

/// The columns of a session's rows that can hold words of what was said, by their table: those of a text, and those of a
/// JSON text, with blanks between them. [`cut_session`] treats `cache_state`, `tags`, `primer_candidates`, the claims and
/// the packed rows by rules of their own. A note and the answer that told of it are the user's own and stay.
const SESSION_TEXTS: [(&str, &str, &str); 10] = [
    (
        "history_segments",
        "title content p2 p3 p4 start_date end_date episode_type",
        "",
    ),
    ("history_segment_events", "kind", "fields_json"),
    ("covered_system_messages", "content", ""),
    ("user_memory_candidates", "content", ""),
    (
        "history_summarizer_side_channel_outbox",
        "last_error",
        "payload_json",
    ),
    ("user_hints", "hint_text", ""),
    ("channel1_appends", "reminder_text", ""),
    ("temporal_marks", "marker_text", ""),
    ("wrapup_commands", "summary", ""),
    (
        "pass_trace",
        "last_reject_error",
        "first_divergence last_divergence scheduler_history scheduler_interesting_history",
    ),
];

/// The tool under which the ledger of answered commands keeps what an erase still owes. No tool of the daemon has this name,
/// and what ends the rows of a session's commands leaves these.
pub(crate) const OWED_TOOL: &str = "erase_cut";

/// The deadline of the waits behind an erase's commit, and whether to end between two of their steps.
pub type Until<'a> = (Instant, &'a dyn Fn() -> bool);

/// Longer than any pass works: a plugin waits five seconds for one.
const PASSES_END_WITHIN: Duration = Duration::from_secs(10);
/// Between two sessions, for a caller that waits for the store's one connection, and how many go by from one turn to the next.
const TURN: Duration = Duration::from_millis(3);
const SESSIONS_A_TURN: usize = 16;

/// What the erase of one decision owes, stored from ahead of its commit until it is done: the commit overwrites the one
/// other copy of the texts, and a daemon that ends behind it finds here what to look for. Its row stays behind that without a
/// text, and tells it from an erase of a release that searched no session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwedCut {
    /// The root of the sessions that were served the memory, or its [`crate::marked_root`] for the one person it is kept for.
    pub root: String,
    /// The capture queues of the same, as [`MemoryStore::abandon_captures_of_project`] takes them.
    pub queue: String,
    /// The object id of the decision, which is one revision of a memory.
    pub record: String,
    /// Its texts as a JSON array.
    pub texts: String,
}

/// The work that can still write what it read of the memories of its project: a pass, and what a pass left for behind it.
#[derive(Debug, Default)]
pub(crate) struct Passes(Vec<Weak<str>>);

impl MemoryStore {
    /// Called ahead of a pass's read of the memories of the project at `root`. The pass holds the answer until its last write.
    pub fn begin_pass(&self, root: &Path) -> Arc<str> {
        let pass: Arc<str> = root.to_string_lossy().into();
        let mut passes = self.passes();
        passes.0.retain(|pass| pass.strong_count() > 0);
        passes.0.push(Arc::downgrade(&pass));
        pass
    }

    fn passes(&self) -> MutexGuard<'_, Passes> {
        self.passes.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Waits until each pass over the project of `root` that began ahead of this call has ended. Answers `false` where `until`
    /// ends the wait.
    pub fn await_passes(&self, root: &str, (deadline, stopped): Until<'_>) -> bool {
        let deadline = deadline.min(Instant::now() + PASSES_END_WITHIN);
        let root = of_person(root).0;
        let is_of_project = |pass: &&Weak<str>| pass.upgrade().is_some_and(|at| *at == *root);
        let mut ahead: Vec<_> = self
            .passes()
            .0
            .iter()
            .filter(is_of_project)
            .cloned()
            .collect();
        loop {
            ahead.retain(|pass| pass.strong_count() > 0);
            if ahead.is_empty() || stopped() || Instant::now() >= deadline {
                return ahead.is_empty();
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Stores what the erase of some decisions will owe, in one write ahead of its commit.
    pub fn owe_cuts(&self, owed: &[OwedCut], deadline: Instant) -> Result<(), MemoryStoreError> {
        let owe = "INSERT OR REPLACE INTO facade_mutation_ledger VALUES (?1, ?2, ?3, ?4, ?5, ?6)";
        let now_ms = current_time_ms();
        self.write_owed(owed, deadline, |tx, owed| {
            let (root, queue, record) = (&owed.root, &owed.queue, &owed.record);
            let row = params![root, OWED_TOOL, queue, record, owed.texts, now_ms];
            tx.execute_cached(owe, row)
        })
    }

    /// One write for the rows of them all, and none for no row. A row that a write leaves as it was fails it.
    fn write_owed(
        &self,
        owed: &[OwedCut],
        deadline: Instant,
        write: impl Fn(&GuardedConn<'_>, &OwedCut) -> rusqlite::Result<usize>,
    ) -> Result<(), MemoryStoreError> {
        if owed.is_empty() {
            return Ok(());
        }
        let written = self.inner.with_conn_fenced_within(deadline, |tx| {
            owed.iter().try_for_each(|owed| one_row(write(tx, owed)?))
        });
        Ok(written?)
    }

    /// What is owed, the oldest first.
    pub fn owed_cuts(&self, deadline: Instant) -> Result<Vec<OwedCut>, MemoryStoreError> {
        let owed = "SELECT identity_scope, action, command_id, response_json
                      FROM facade_mutation_ledger WHERE tool = ?1 AND response_json <> '[]'
                     ORDER BY created_at_ms, command_id";
        let owed = self.inner.with_conn_within(deadline, |conn| {
            let mut owed = conn.prepare_cached(owed)?;
            let owed = owed.query_map([OWED_TOOL], |row| {
                Ok(OwedCut {
                    root: row.get(0)?,
                    queue: row.get(1)?,
                    record: row.get(2)?,
                    texts: row.get(3)?,
                })
            })?;
            owed.collect()
        })?;
        Ok(owed)
    }

    /// Whether an erase still owes the capture queue `queue` a search.
    pub fn owes_cut_to(&self, queue: &str) -> Result<bool, MemoryStoreError> {
        let owes = "SELECT EXISTS(SELECT 1 FROM facade_mutation_ledger WHERE tool = ?1 AND response_json <> '[]'
                       AND (action = ?2 OR substr(?2, 1, length(action) + 1) = action || ':'))";
        let owes = self
            .inner
            .with_conn(|conn| conn.query_row_cached(owes, [OWED_TOOL, queue], |row| row.get(0)))?;
        Ok(owes)
    }

    /// Takes the texts of `owed` from the store: once they are `cut`, or with the whole row where its erase was never committed.
    pub fn settle_cuts(
        &self,
        owed: &[OwedCut],
        cut: bool,
        deadline: Instant,
    ) -> Result<(), MemoryStoreError> {
        let settle = match cut {
            true => "UPDATE facade_mutation_ledger SET response_json = '[]'",
            false => "DELETE FROM facade_mutation_ledger",
        };
        let settle = format!(
            "{settle} WHERE identity_scope = ?1 AND tool = ?2 AND action = ?3 AND command_id = ?4"
        );
        self.write_owed(owed, deadline, |tx, owed| {
            let row = params![owed.root, OWED_TOOL, owed.queue, owed.record];
            self.mark_text_cleared();
            tx.execute_cached(&settle, row)
        })
    }

    /// How many ends of a text there were, where the pages of the stores were not written anew behind the last of them
    /// ([`Self::rewrite_pages`]), and `None` where they were: the decisions whose cut is made, and the messages that deletes cleared.
    pub fn pages_owed(&self, deadline: Instant) -> Result<Option<i64>, MemoryStoreError> {
        let counts = "SELECT coalesce(sum(CASE WHEN command_id <> '' THEN 1 WHEN action = 'freed' THEN created_at_ms END), 0),
                             coalesce(max(iif(command_id = '' AND action = 'pages', created_at_ms, NULL)), 0)
                        FROM facade_mutation_ledger WHERE tool = ?1 AND response_json = '[]'";
        let (ends, rewritten): (i64, i64) = self.inner.with_conn_within(deadline, |conn| {
            conn.query_row(counts, [OWED_TOOL], |row| Ok((row.get(0)?, row.get(1)?)))
        })?;
        Ok((ends != rewritten).then_some(ends))
    }

    /// Has the pages written anew for an erase of an earlier release, unless this was asked ever: behind that the files hold
    /// nothing of an earlier build's.
    pub fn owe_pages(&self, deadline: Instant) -> Result<(), MemoryStoreError> {
        let once = format!("{COUNT_FREED_SQL} WHERE FALSE");
        self.inner.with_conn_fenced_within(deadline, |tx| {
            tx.execute_cached(&once, [OWED_TOOL]).map(|_| ())
        })?;
        Ok(())
    }

    /// Notes that the pages of both stores were written anew behind the first `ends` of [`Self::pages_owed`].
    pub fn note_rewritten(&self, ends: i64, deadline: Instant) -> Result<(), MemoryStoreError> {
        let note =
            "INSERT OR REPLACE INTO facade_mutation_ledger VALUES ('', ?1, 'pages', '', '[]', ?2)";
        self.inner.with_conn_fenced_within(deadline, |tx| {
            one_row(tx.execute_cached(note, params![OWED_TOOL, ends])?)
        })?;
        Ok(())
    }

    /// [`storage::rewrite_pages`] of the store's file, and a truncation of the log behind it. Every other call waits meanwhile.
    pub fn rewrite_pages(&self, most: u64, deadline: Instant) -> Result<bool, MemoryStoreError> {
        let directory = self.log.parent().unwrap_or(&self.log);
        let is_rewritten = self.inner.with_conn_unfenced_within(deadline, |conn| {
            self.mark_text_cleared();
            conn.rewrite_pages(directory, most)
        })?;
        if is_rewritten {
            self.truncate_log(Some(deadline))?;
        }
        Ok(is_rewritten)
    }

    /// Whether the erase of one of the decisions `records` owed nothing: an earlier release made it, and searched no session.
    pub fn was_never_cut(
        &self,
        records: &[&str],
        deadline: Instant,
    ) -> Result<bool, MemoryStoreError> {
        let never = "SELECT EXISTS(SELECT 1 FROM json_each(?2) AS erased WHERE NOT EXISTS(
                       SELECT 1 FROM facade_mutation_ledger WHERE tool = ?1 AND command_id = erased.value))";
        let row = params![OWED_TOOL, serde_json::json!(records).to_string()];
        let never = (self.inner).with_conn_within(deadline, |conn| {
            conn.query_row(never, row, |row| row.get(0))
        })?;
        Ok(never)
    }

    /// The reader that `root` stands for. An earlier release stored the root as a route spelled it, so each name that leads
    /// there by now is one of the project's. They are resolved without the store's connection, since a file system can wait.
    fn reader_of(&self, root: &str, deadline: Instant) -> Result<Reader, MemoryStoreError> {
        let (root, person) = of_person(root);
        let names = "SELECT DISTINCT project_root FROM transform_session_roots WHERE instr(project_root, char(0)) = 0";
        let names = self.inner.with_conn_within(deadline, |conn| {
            let mut names = conn.prepare_cached(names)?;
            let names = names.query_map([], |row| row.get(0))?;
            names.collect::<rusqlite::Result<Vec<String>>>()
        })?;
        let leads_there =
            |name: &String| name == root || *crate::canonical_root(name) == *Path::new(root);
        let names = Vec::from_iter(names.into_iter().filter(leads_there));
        Ok([serde_json::json!(names).to_string(), person.to_owned()])
    }

    /// Cuts the `texts`, a JSON array, out of what is stored of each session of `root`, and ends what was begun of it with an
    /// older state: a run of the summarizer, and a window that the daemon holds. Answers `false` where `until` ended the work
    /// between two sessions. A session that fails keeps the others from nothing, and the call from its end.
    pub fn cut_sessions(
        &self,
        root: &str,
        texts: &str,
        until: Until<'_>,
    ) -> Result<bool, MemoryStoreError> {
        let erased = ErasedWords::new(texts).map_err(|_| unreadable("an erase's texts"))?;
        let (mut looked_at, mut failed) = (BTreeSet::new(), None);
        loop {
            let reader = self.reader_of(root, until.0)?;
            let sessions = format!("SELECT session_id, {HANDED_ON} {SESSIONS}");
            let sessions = self.inner.with_conn_within(until.0, |conn| {
                let mut sessions = conn.prepare_cached(&sessions)?;
                let row = |row: &rusqlite::Row<'_>| Ok((row.get(0)?, row.get(1)?));
                let sessions = sessions.query_map([&reader[0], &reader[1]], row)?;
                sessions.collect::<rusqlite::Result<BTreeSet<(String, Option<String>)>>>()
            })?;
            // A session that began meanwhile, or was handed the history of another, can have it from one that was not cut yet.
            let left = Vec::from_iter(sessions.difference(&looked_at).cloned());
            if left.is_empty() {
                return failed.map_or(Ok(true), Err);
            }
            for (at, one) in left.into_iter().enumerate() {
                if until.1() || Instant::now() >= until.0 {
                    return Ok(false);
                }
                let cut = (self.inner).with_conn_fenced_within(until.0, |tx| {
                    self.mark_text_cleared();
                    cut_session(tx, &one.0, &reader, texts, &erased)
                });
                failed = cut.err().map(MemoryStoreError::from).or(failed);
                looked_at.insert(one);
                if at % SESSIONS_A_TURN == 0 {
                    std::thread::sleep(TURN);
                }
            }
        }
    }
}

impl MemoryStore {
    /// Those of a session's `blocks` whose stored text an erase took. What is made of a later request that sends them again is
    /// not to have their words.
    pub fn erased_blocks(
        &self,
        session: &str,
        blocks: &[&str],
    ) -> Result<BTreeSet<String>, MemoryStoreError> {
        let blocks = json!(blocks).to_string();
        Ok(self.inner.with_conn(|conn| {
            // The length spares the read of each other text.
            let erased = "SELECT block_id FROM tags WHERE session_id = ?1 AND block_id IN (SELECT value FROM json_each(?2))
                             AND length(source_bytes) = length(?3) AND source_bytes = ?3";
            let mut erased = conn.prepare_cached(erased)?;
            let of = params![session, blocks, ERASED.as_bytes()];
            let erased = erased.query_map(of, |row| row.get(0))?;
            erased.collect()
        })?)
    }
}

/// Whose sessions are cut: a JSON array of the names that the store has for the project's root, and the person or nothing.
type Reader = [String; 2];

/// The root of a project and, for a [`crate::marked_root`], the person. Of a root alone the person is empty.
fn of_person(root: &str) -> (&str, &str) {
    root.split_once(crate::MARK).unwrap_or((root, ""))
}

/// The sessions of a [`Reader`]: each one of the project `?1` or, for the person `?2`, those that hold that person's mark, and
/// those without a mark whose first block was made for that person, as an earlier release and a handed-on history leave them.
const SESSIONS: &str = "FROM (SELECT DISTINCT session_id FROM transform_session_roots AS named
      WHERE project_root IN (SELECT value FROM json_each(?1)) AND (?2 = ''
         OR EXISTS(SELECT 1 FROM transform_session_roots AS own WHERE own.session_id = named.session_id
                      AND own.project_root IN (SELECT value || char(0) || ?2 FROM json_each(?1)))
         OR EXISTS(SELECT 1 FROM cache_state AS state WHERE state.session_id = named.session_id AND json_valid(meta)
                      AND meta ->> '$.project_memory_reader' = ?2))) AS theirs";

/// What tells a session that was handed the history of another from what it was ahead of that, which happens once.
const HANDED_ON: &str =
    "(SELECT iif(json_valid(meta), meta ->> '$.lineage_descent_disposition', NULL)
      FROM cache_state AS state WHERE state.session_id = theirs.session_id)";

fn unreadable(what: &str) -> MemoryStoreError {
    MemoryStoreError::Serde(format!("{what} could not be read"))
}

/// A row under no root that names no decision and holds its count in the place of its time.
const COUNT_FREED_SQL: &str =
    "INSERT INTO facade_mutation_ledger VALUES ('', ?1, 'freed', '', '[]', 1)
                                ON CONFLICT DO UPDATE SET created_at_ms = created_at_ms + 1";

/// Counts, in the write that clears them, texts of a deleted project that no decision's cut stands for.
pub(crate) fn count_freed(tx: &GuardedConn<'_>) -> rusqlite::Result<()> {
    one_row(tx.execute_cached(COUNT_FREED_SQL, [OWED_TOOL])?)
}

fn one_row(changed: usize) -> rusqlite::Result<()> {
    (changed == 1)
        .then_some(())
        .ok_or(rusqlite::Error::StatementChangedRows(changed))
}

/// Cuts the `texts`, which `erased` looks for, out of what is stored of one session, in one write. A session that is the
/// reader's no more, as one that was deleted and begun by another, is left.
fn cut_session(
    tx: &GuardedConn<'_>,
    session: &str,
    [names, person]: &Reader,
    texts: &str,
    erased: &ErasedWords,
) -> rusqlite::Result<()> {
    let is_theirs = format!("SELECT EXISTS(SELECT 1 {SESSIONS} WHERE session_id = ?3)");
    let of = params![names, person, session];
    let is_theirs = tx.query_row(&is_theirs, of, |row| row.get::<_, bool>(0));
    if !is_theirs? {
        return Ok(());
    }
    cut_state(tx, session, erased)?;
    cut_claims(tx, session, erased)?;
    for (table, plain, json) in SESSION_TEXTS {
        let plain = plain
            .split_whitespace()
            .map(|column| (column, "erased_cut"));
        let json = json
            .split_whitespace()
            .map(|column| (column, "erased_cut_json"));
        for (column, cut) in plain.chain(json) {
            let found = format!("{cut}(?2, {column})");
            // An archive is told from a summary by that word.
            let update = format!(
                "UPDATE {table} SET {column} = {found} WHERE session_id = ?1 AND {found} IS NOT NULL
                    AND ('{column}' <> 'episode_type' OR {column} <> 'archive')"
            );
            tx.execute_cached(&update, params![session, texts])?;
        }
    }
    // The harness holds the message and sends it again, and the mark tells which one it was: [`MemoryStore::erased_blocks`].
    let tags = "UPDATE tags SET source_bytes = ?3 WHERE session_id = ?1 AND erased_cut(?2, source_bytes) IS NOT NULL";
    tx.execute_cached(tags, params![session, texts, ERASED.as_bytes()])?;
    // The normalized question is made of the other, and the two are compared.
    let questions = "DELETE FROM primer_candidates WHERE session_id = ?1
        AND (erased_cut(?2, question) IS NOT NULL OR erased_cut(?2, normalized_question) IS NOT NULL)";
    tx.execute_cached(questions, params![session, texts])?;
    Ok(())
}

/// Cuts the session's state, and moves its version and its epoch, also where nothing is found: what was made of the state
/// ahead of the erase can hold the words, and each of its writes is refused by one of the two. The run of the summarizer that
/// stands in it ends as at a reset of the history, with the summary that waits for it.
fn cut_state(tx: &GuardedConn<'_>, session: &str, erased: &ErasedWords) -> rusqlite::Result<()> {
    let waiting = "DELETE FROM history_summarizer_pending_publications WHERE session_id = ?1";
    tx.execute_cached(waiting, [session])?;
    // What an earlier release kept beside its summaries, packed. Nothing reads it, and each maintenance pass takes some.
    let kept = "DELETE FROM chunk_transcripts WHERE session_id = ?1";
    tx.execute_cached(kept, [session])?;
    let state = "SELECT core_state, meta, row_version FROM cache_state WHERE session_id = ?1";
    let state = tx.query_row(state, [session], |row| {
        Ok((row.get(0)?, row.get(1)?, row.get(2)?))
    });
    let Some((core, meta, version)): Option<(String, String, i64)> = state.optional()? else {
        return Ok(());
    };
    // The error of a reader can quote what it read.
    let refused = || refuse_serde("a session's state could not be read".to_owned());
    let mut meta: Value = serde_json::from_str(&meta).map_err(|_| refused())?;
    let epoch = meta["revert_epoch"].as_u64().unwrap_or(0).checked_add(1);
    if !meta["history_summarizer"].is_null() {
        let run = meta["history_summarizer"].take();
        let run: HistorySummarizerDurableState =
            serde_json::from_value(run).map_err(|_| refused())?;
        if let Some(reservation) = &run.memory_reviewer_reservation {
            close_reserved_jobs_of_identity_tx(
                tx,
                &reservation.causal_identity,
                current_time_ms(),
            )?;
        }
        let ended = serde_json::to_value(run.cleared_of_in_flight_firing());
        meta["history_summarizer"] = ended.map_err(|_| refused())?;
    }
    meta["revert_epoch"] = epoch.ok_or_else(refused)?.into();
    erased.cut_value(&mut meta);
    let core = erased.cut_json(&core).unwrap_or(core);
    let next = i64::try_from(next_row_version(version)?).map_err(|_| refused())?;
    let write =
        "UPDATE cache_state SET core_state = ?2, meta = ?3, row_version = ?4 WHERE session_id = ?1";
    one_row(tx.execute_cached(write, params![session, core, meta.to_string(), next])?)
}

/// Cuts each summary's first part and the claims that were lifted from it. An anchor is a span of that part, so one that the
/// part has no more goes, and so does a claim whose key held a text: two keys that one marker stands for would end each other.
fn cut_claims(tx: &GuardedConn<'_>, session: &str, erased: &ErasedWords) -> rusqlite::Result<()> {
    let rows = "SELECT sequence, p1, claims FROM history_segments WHERE session_id = ?1";
    let mut rows = tx.prepare_cached(rows)?;
    let rows = rows.query_map([session], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
    let rows: Vec<(i64, Option<String>, String)> = rows.collect::<Result<_, _>>()?;
    for (sequence, p1, stored) in rows {
        let of = |text: &str| erased.cut(text);
        let cut = p1.as_deref().and_then(of);
        let as_read: Vec<Claim> = serde_json::from_str(&stored).unwrap_or_default();
        let (p1_is_cut, p1, mut claims) = (cut.is_some(), cut.or(p1), as_read.clone());
        claims.retain(|claim| of(&claim.key).is_none());
        for claim in &mut claims {
            claim.value = of(&claim.value).unwrap_or_else(|| claim.value.clone());
            let part = p1.as_deref().unwrap_or_default().trim();
            (claim.anchor).take_if(|anchor| of(anchor).is_some() || !part.contains(&**anchor));
        }
        // Claims that do not read are none, and go with the words in them.
        if !p1_is_cut && claims == as_read && of(&stored).is_none() {
            continue;
        }
        let claims = serde_json::to_string(&claims)
            .map_err(|_| refuse_serde("a claim could not be written".to_owned()))?;
        let write = "UPDATE history_segments SET p1 = ?3, claims = ?4 WHERE session_id = ?1 AND sequence = ?2";
        one_row(tx.execute_cached(write, params![session, sequence, p1, claims])?)?;
    }
    Ok(())
}

/// `erased_cut(texts, cell)` and `erased_cut_json`: the cell cut for the JSON array `texts`, whose matcher is kept until
/// another comes, and NULL where nothing is found.
pub(crate) fn erased_cut(
    is_json: bool,
) -> impl Fn(&Context<'_>) -> rusqlite::Result<Option<String>> {
    let last = Mutex::new(None::<(String, ErasedWords)>);
    move |context| {
        let (ValueRef::Text(cell) | ValueRef::Blob(cell)) = context.get_raw(1) else {
            return Ok(None);
        };
        let texts = context.get_raw(0).as_str()?;
        let mut last = last.lock().unwrap_or_else(PoisonError::into_inner);
        if last.as_ref().is_none_or(|(of, _)| of != texts) {
            let erased = ErasedWords::new(texts)
                .map_err(|_| refuse_serde("an erase's texts could not be read".to_owned()))?;
            *last = Some((texts.to_owned(), erased));
        }
        let Some((_, erased)) = last.as_ref() else {
            return Ok(None);
        };
        let cell = String::from_utf8_lossy(cell);
        Ok(match is_json {
            true => erased.cut_json(&cell),
            false => erased.cut(&cell),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::erased_words::ERASED;
    use crate::row_ends::{FamilyRows, RowHolds};
    use crate::{ModuleMeta, compress_bytes};
    use std::collections::BTreeSet;

    /// What the cut treats by a rule of its own.
    const BY_THEMSELVES: [&str; 9] = [
        "cache_state.core_state",
        "cache_state.meta",
        "history_segments.p1",
        "history_segments.claims",
        "primer_candidates.question",
        "primer_candidates.normalized_question",
        "tags.source_bytes",
        "history_summarizer_pending_publications.payload_deflate",
        "chunk_transcripts.transcript_deflate",
    ];

    fn searched() -> impl Iterator<Item = (&'static str, &'static str)> {
        SESSION_TEXTS.into_iter().flat_map(|(table, plain, json)| {
            let columns = plain.split_whitespace().chain(json.split_whitespace());
            columns.map(move |column| (table, column))
        })
    }

    const SAID: &str = "The staging deploy port is 4321.";
    const KEPT: &str = "The harbor light is green.";

    fn texts() -> String {
        serde_json::json!([SAID]).to_string()
    }

    fn owed(root: &str) -> OwedCut {
        OwedCut {
            root: root.to_owned(),
            queue: "project".to_owned(),
            record: "mem_1".to_owned(),
            texts: texts(),
        }
    }

    const NEVER: &dyn Fn() -> bool = &|| false;

    fn later() -> Instant {
        Instant::now() + Duration::from_secs(20)
    }

    fn run(store: &MemoryStore, statements: &str) {
        let run = store.with_fenced_conn_for_test(|tx| {
            for sql in statements.split(";\n") {
                tx.execute(sql, [])?;
            }
            Ok(())
        });
        run.unwrap();
    }

    /// A session under `/project` with a row in each table that the cut goes over, whose columns of words say `words`.
    fn lay(store: &MemoryStore, session: &str, words: &str) {
        let json = serde_json::json!({"units": [{"text": format!("They say: {words}")}]});
        let packed = compress_bytes(words.as_bytes()).unwrap();
        let packed: String = packed.iter().map(|byte| format!("{byte:02x}")).collect();
        run(store, &format!(
            "INSERT INTO cache_state VALUES ('{session}',5,'{json}','{json}',1);
             INSERT INTO transform_session_roots(session_id,project_root,observed_at) VALUES ('{session}','/project',1);
             INSERT INTO history_segments(session_id,sequence,start_message,end_message,title,content,p1,p2,p3,p4,start_date,end_date,episode_type)
               VALUES ('{session}',1,1,2,'{words}','{words}','{words}','{words}','{words}','{words}','{words}','{words}','{words}');
             INSERT INTO history_segment_events(session_id,kind,fields_json) VALUES ('{session}','{words}','{json}');
             INSERT INTO covered_system_messages VALUES ('{session}',1,'{words}',NULL);
             INSERT INTO primer_candidates(project_path,session_id,question,normalized_question)
               VALUES ('/project','{session}','{words}','{words}');
             INSERT INTO user_memory_candidates(content,session_id) VALUES ('{words}','{session}');
             INSERT INTO history_summarizer_side_channel_outbox(session_id,firing_seq,kind,source_start,source_end,item_index,payload_json,last_error,created_at_ms)
               VALUES ('{session}',1,'event',1,2,0,'{json}','{words}',1);
             INSERT INTO user_hints VALUES ('{session}','b1','{words}',1);
             INSERT INTO channel1_appends VALUES ('{session}','b1','{words}',1);
             INSERT INTO temporal_marks VALUES ('{session}','b1','{words}',1);
             INSERT INTO wrapup_commands VALUES ('{session}','c1','completed',1,'{words}',1);
             INSERT INTO pass_trace(session_id,last_received_at_ms,last_completed_at_ms,last_reject_error,first_divergence,last_divergence,scheduler_history,scheduler_interesting_history)
               VALUES ('{session}',1,1,'{words}','{json}','{json}','[{json}]','[{json}]');
             INSERT INTO tags(session_id,tag_number,block_id,kind,token_count,source_bytes)
               VALUES ('{session}',1,'b1','message',7,CAST('{words}' AS BLOB));
             INSERT INTO history_summarizer_pending_publications VALUES ('{session}',1,X'00',1);
             INSERT INTO chunk_transcripts(session_id,history_segment_seq,start_ordinal,end_ordinal,created_at_ms,transcript_deflate)
               VALUES ('{session}',1,1,2,1,X'{packed}');"
        ));
    }

    /// Each cell of `session` in the tables that hold words, by its table and column.
    fn cells(store: &MemoryStore, session: &str) -> Vec<(String, Option<String>)> {
        let by_themselves = BY_THEMSELVES.map(|column| column.split_once('.').unwrap());
        let by_themselves = by_themselves
            .into_iter()
            .filter(|(table, _)| ["history_segments", "tags"].contains(table));
        let state = ["core_state", "meta", "row_version"].map(|column| ("cache_state", column));
        let texts = searched().chain(by_themselves).chain(state);
        let read = store.with_conn_for_test(|conn| {
            let read = |(table, column)| {
                let sql = format!("SELECT CAST({column} AS TEXT) FROM {table} WHERE session_id=?1");
                let cell = conn.query_row(&sql, [session], |row| row.get(0))?;
                Ok((format!("{table}.{column}"), cell))
            };
            texts.map(read).collect::<rusqlite::Result<Vec<_>>>()
        });
        read.unwrap()
    }

    /// Every column of words loses the erased ones and keeps those around them, a tagged text goes whole with its count left,
    /// a packed row goes with its words, and the state has a new version and a new epoch. A session that holds other words keeps
    /// every byte of its columns, and one of another project all. Rejects a column left out of the cut, a cut of the JSON's
    /// bytes, and a state that an older write still fits.
    #[test]
    fn each_column_of_words_is_cut() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "erase-cut");
        lay(&store, "said", SAID);
        lay(&store, "kept", KEPT);
        lay(&store, "elsewhere", SAID);
        run(
            &store,
            "UPDATE transform_session_roots SET project_root='/elsewhere' WHERE session_id='elsewhere'",
        );
        let (kept, elsewhere) = (cells(&store, "kept"), cells(&store, "elsewhere"));
        assert!(
            store
                .cut_sessions("/project", &texts(), (later(), NEVER))
                .unwrap()
        );
        for (column, cell) in cells(&store, "said") {
            let cell = cell.unwrap();
            let json = r#"{"units":[{"text":"They say: [redacted:operator]."}]}"#;
            let expected = match &*column {
                "tags.source_bytes" => ERASED,
                "cache_state.row_version" => "6",
                "cache_state.meta" => {
                    r#"{"revert_epoch":1,"units":[{"text":"They say: [redacted:operator]."}]}"#
                }
                "history_segments.claims" => "[]",
                "pass_trace.scheduler_history" | "pass_trace.scheduler_interesting_history" => {
                    &format!("[{json}]")
                }
                _ if cell.starts_with('{') => json,
                _ => "[redacted:operator].",
            };
            assert_eq!(cell, expected, "{column}");
        }
        assert_eq!(cells(&store, "elsewhere"), elsewhere);
        // Its version and its epoch moved; its words did not.
        for ((column, cell), (_, before)) in cells(&store, "kept").into_iter().zip(kept) {
            let expected = match &*column {
                "cache_state.row_version" => Some("6".to_owned()),
                "cache_state.meta" => {
                    before.map(|meta| meta.replacen('{', r#"{"revert_epoch":1,"#, 1))
                }
                _ => before,
            };
            assert_eq!(cell, expected, "{column}");
        }
        let left = |table: &str| {
            let sql = format!(
                "SELECT group_concat(session_id) FROM (SELECT session_id FROM {table} ORDER BY 1)"
            );
            store
                .with_conn_for_test(|conn| conn.query_row(&sql, [], |row| row.get::<_, String>(0)))
                .unwrap()
        };
        for table in [
            "history_summarizer_pending_publications",
            "chunk_transcripts",
        ] {
            assert_eq!(left(table), "elsewhere", "{table}");
        }
        assert_eq!(left("primer_candidates"), "elsewhere,kept");
        let count = "SELECT token_count FROM tags WHERE session_id='said'";
        let count =
            store.with_conn_for_test(|conn| conn.query_row(count, [], |row| row.get::<_, i64>(0)));
        assert_eq!(count.unwrap(), 7);
    }

    /// A table with a session's rows that hold words, by the catalog of what each write family leaves, has each of its columns
    /// named here or in the cut. Rejects a new column or a new table of words that the cut passes by.
    #[test]
    fn no_column_of_a_sessions_words_is_passed_by() {
        // Ids, kinds, places and counts. The notes are the user's own, and the queue's texts go by their own step.
        let named = [
            "cache_state.session_id",
            "history_segments.session_id",
            "history_segments.start_message_id",
            "history_segments.end_message_id",
            "history_segment_events.session_id",
            "history_segment_events.harness",
            "covered_system_messages.session_id",
            "primer_candidates.project_path",
            "primer_candidates.harness",
            "primer_candidates.session_id",
            "primer_candidates.source_start_message_id",
            "primer_candidates.source_end_message_id",
            "user_memory_candidates.session_id",
            "history_summarizer_side_channel_outbox.session_id",
            "history_summarizer_side_channel_outbox.kind",
            "user_hints.session_id",
            "user_hints.block_id",
            "channel1_appends.session_id",
            "channel1_appends.block_id",
            "temporal_marks.session_id",
            "temporal_marks.block_id",
            "wrapup_commands.session_id",
            "wrapup_commands.command_id",
            "wrapup_commands.disposition",
            "pass_trace.session_id",
            "history_summarizer_pending_publications.session_id",
            "chunk_transcripts.session_id",
            "tags.session_id",
            "tags.block_id",
            "tags.kind",
        ];
        let whole = ["notes", "memory_capture_jobs"];
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "erase-cut");
        let mut tables = BTreeSet::new();
        for rows in crate::DurableWriteFamily::ALL
            .iter()
            .flat_map(|family| family.rows())
        {
            if let FamilyRows::All(table, RowHolds::Words, _)
            | FamilyRows::Kind(table, _, RowHolds::Words, _) = rows
            {
                tables.insert(*table);
            }
        }
        let mut columns = BTreeSet::new();
        for table in tables {
            let texts = "SELECT name FROM pragma_table_info(?1) WHERE upper(type) NOT LIKE '%INT%'";
            let texts = store.with_conn_for_test(|conn| {
                let mut texts = conn.prepare(texts)?;
                texts
                    .query_map([table], |row| row.get::<_, String>(0))?
                    .collect::<Result<Vec<_>, _>>()
            });
            let texts = texts.unwrap();
            if texts.iter().any(|name| name == "session_id") && !whole.contains(&table) {
                columns.extend(texts.into_iter().map(|name| format!("{table}.{name}")));
            }
        }
        let cut = searched().map(|(table, column)| format!("{table}.{column}"));
        let others = named.into_iter().chain(BY_THEMSELVES).map(str::to_owned);
        let known: BTreeSet<String> = cut.chain(others).collect();
        assert_eq!(columns, known);
    }

    /// The cut ends a summarizer's run, whose prompt can hold the words, so its publication finds no run to end. Rejects a cut
    /// that leaves the run to publish what it was shown.
    #[test]
    fn the_cut_ends_a_run_of_the_summarizer() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "erase-cut");
        let mut meta = ModuleMeta::default();
        meta.history_summarizer.state = crate::HistorySummarizerPhase::AwaitingProducer;
        meta.history_summarizer.firing_seq = 3;
        store
            .commit("open", None, &cache_stability::CoreState::empty(), &meta)
            .unwrap();
        run(
            &store,
            "INSERT INTO transform_session_roots(session_id,project_root,observed_at) VALUES ('open','/project',1)",
        );
        assert!(
            store
                .cut_sessions("/project", &texts(), (later(), NEVER))
                .unwrap()
        );
        let loaded = store.load("open").unwrap();
        let run = loaded.meta.history_summarizer;
        assert_eq!(
            (run.state, run.firing_seq),
            (crate::HistorySummarizerPhase::Idle, 3)
        );
        assert_eq!(loaded.row_version, Some(2));
    }

    /// The search goes over the sessions once more until no new one stands: here one that is made of an uncut one while the cut
    /// runs, and one that was cut already and is handed the history of another. One that is stopped answers that it is not
    /// done. Rejects one look at the list of sessions, and one that passes by what it has cut.
    #[test]
    fn a_session_that_begins_during_the_cut_is_cut_too() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "erase-cut");
        lay(&store, "first", SAID);
        let cut = |is_over: &dyn Fn() -> bool| {
            let cut = store.cut_sessions("/project", &texts(), (later(), is_over));
            cut.unwrap()
        };
        let says = |session: &str| format!("{:?}", cells(&store, session)).contains("4321");
        assert!(!cut(&|| true) && says("first"));
        let asked = std::cell::Cell::new(0);
        let is_over = || {
            asked.set(asked.get() + 1);
            if asked.get() == 1 {
                lay(&store, "later", SAID);
            }
            // Each later round finds a session of another project that began.
            let other = format!("other-{}", asked.get());
            lay(&store, &other, KEPT);
            let moved = "UPDATE transform_session_roots SET project_root='/other' WHERE session_id LIKE 'other-%'";
            run(&store, moved);
            false
        };
        assert!(cut(&is_over));
        assert_eq!(asked.get(), 2);
        assert!(!says("first") && !says("later"));
    }

    /// Of the passes over a project, those that began ahead of the call are waited for, also by a later call, and one that
    /// begins while it waits is not, nor one of another project. Rejects a wait for none, one for all, and one that forgets a
    /// pass that it gave up on.
    #[test]
    fn the_cut_waits_for_the_passes_ahead_of_it() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "erase-cut");
        let waits = |root: &str| {
            let soon = Instant::now() + Duration::from_millis(50);
            !store.await_passes(root, (soon, NEVER))
        };
        let [project, other] = ["/project", "/other"].map(Path::new);
        let _elsewhere = store.begin_pass(other);
        assert!(!waits("/project"));
        let ahead = store.begin_pass(project);
        assert!(waits("/project") && waits("/project\0person"));
        let ahead = std::cell::RefCell::new(Some(ahead));
        let behind = std::cell::RefCell::new(None);
        let ends = || {
            behind.replace(Some(store.begin_pass(project)));
            ahead.take();
            false
        };
        assert!(store.await_passes("/project", (later(), &ends)));
        assert!(behind.borrow().is_some() && waits("/project"));
    }

    /// The state's names stay what its reader knows, though an erased text is one of them, and its texts are cut. A session
    /// that another person began under the id since the list was read is left as it is, and one of an earlier release, with no
    /// mark, goes by the person that its first block was made for. Rejects a cut of every string of the state, one that goes
    /// by the id alone, and one that asks for the mark alone.
    #[test]
    fn a_state_still_loads_behind_the_cut_and_goes_by_its_reader() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "erase-cut");
        let unit = |text: &str| cache_stability::FrozenUnit {
            key: "idle".to_owned(),
            kind: "idle".to_owned(),
            frozen_payload: text.to_owned(),
            durability_class: cache_stability::DurabilityClass::Lineage,
            reset_rule: String::new(),
        };
        let mut core = cache_stability::CoreState::empty();
        core.frozen_units.push(unit("They are idle. Idle."));
        for (session, reader) in [
            ("hers", Some("alice")),
            ("his", Some("bob")),
            ("nobodys", None),
        ] {
            let meta = ModuleMeta {
                project_memory_reader: reader.map(str::to_owned),
                ..ModuleMeta::default()
            };
            store.commit(session, None, &core, &meta).unwrap();
            run(
                &store,
                &format!(
                    "INSERT INTO transform_session_roots(session_id,project_root,observed_at) VALUES ('{session}','/project',1)"
                ),
            );
        }
        let idle = serde_json::json!(["idle"]).to_string();
        assert!(
            store
                .cut_sessions("/project\0alice", &idle, (later(), NEVER))
                .unwrap()
        );
        let payload = |session: &str| {
            let core = store.load(session).unwrap().core;
            (
                core.frozen_units[0].key.clone(),
                core.frozen_units[0].frozen_payload.clone(),
            )
        };
        let cut = format!("They are idle. {ERASED}.");
        assert_eq!(payload("hers"), ("idle".to_owned(), cut));
        assert_eq!(payload("his").1, "They are idle. Idle.");
        assert_eq!(payload("nobodys").1, "They are idle. Idle.");
        let erased = ErasedWords::new(&idle).unwrap();
        let hers = [r#"["/project"]"#, "alice"].map(str::to_owned);
        let stale = store
            .inner
            .with_conn_fenced(|tx| cut_session(tx, "his", &hers, &idle, &erased));
        stale.unwrap();
        assert_eq!(payload("his").1, "They are idle. Idle.");
    }

    /// A session that an earlier release stored under another name of the project's directory is cut too, and one under a name
    /// that leads elsewhere is not. Rejects a search by the bytes of the name.
    #[test]
    fn a_session_under_another_name_of_the_root_is_cut() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "erase-cut");
        let root = crate::canonical_root(dir.path());
        for name in ["project", "other"] {
            std::fs::create_dir(root.join(name)).unwrap();
            std::os::unix::fs::symlink(root.join(name), root.join(format!("to-{name}"))).unwrap();
            lay(&store, name, SAID);
            let named = root.join(format!("to-{name}"));
            store
                .with_fenced_conn_for_test(|tx| {
                    let name_it =
                        "UPDATE transform_session_roots SET project_root=?1 WHERE session_id=?2";
                    tx.execute(name_it, [named.to_str().unwrap(), name])
                })
                .unwrap();
        }
        let project = root.join("project");
        let cut = store.cut_sessions(project.to_str().unwrap(), &texts(), (later(), NEVER));
        assert!(cut.unwrap());
        let holds = |session: &str| format!("{:?}", cells(&store, session)).contains("4321");
        assert!(!holds("project") && holds("other"));
    }

    /// A claim keeps an anchor only while the summary's part holds it, and one whose key is an erased text goes. Rejects a cut
    /// of the two columns apart.
    #[test]
    fn the_claims_follow_their_summary() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "erase-cut");
        let claim = |key: &str, value: &str, anchor: &str| Claim {
            key: key.to_owned(),
            value: value.to_owned(),
            ordinal: 1,
            anchor: Some(anchor.to_owned()),
        };
        let segment = crate::StoredHistorySegment {
            sequence: 1,
            start_message: 1,
            end_message: 2,
            p1: Some(format!("They say: {SAID} And: {KEPT}")),
            claims: vec![
                claim("staging.port", "4321", "deploy port is 4321"),
                claim("harbor.light", "green", "light is green"),
                claim("the staging deploy port is 4321", "yes", "light is green"),
            ],
            ..crate::StoredHistorySegment::default()
        };
        // The value of this one breaks off, and nothing else of its row holds the words.
        let broken_off = crate::StoredHistorySegment {
            sequence: 2,
            start_message: 3,
            end_message: 4,
            p1: Some(KEPT.to_owned()),
            claims: vec![claim(
                "staging",
                "The staging deploy port is",
                "light is green",
            )],
            ..crate::StoredHistorySegment::default()
        };
        store
            .append_history_segments("open", &[segment, broken_off])
            .unwrap();
        run(
            &store,
            "INSERT INTO transform_session_roots(session_id,project_root,observed_at) VALUES ('open','/project',1)",
        );
        assert!(
            store
                .cut_sessions("/project", &texts(), (later(), NEVER))
                .unwrap()
        );
        let mut segments = store.load_history_segments("open").unwrap();
        let broken_off = [claim("staging", ERASED, "light is green")];
        assert_eq!(segments.remove(1).claims, broken_off);
        let cut = segments.remove(0);
        assert_eq!(cut.p1, Some(format!("They say: {ERASED}. And: {KEPT}")));
        let unanchored = Claim {
            anchor: None,
            ..claim("staging.port", "4321", "")
        };
        assert_eq!(
            cut.claims,
            [unanchored, claim("harbor.light", "green", "light is green")]
        );
    }

    /// Behind each erase that cut, the pages of the stores are owed a rewrite, and behind a note of it none. A store that is too
    /// long for the caller is left as it is. A page that was freed with the words in it tells them until then. Rejects an
    /// erase that another one's rewrite stands for, and a rewrite that leaves a freed page.
    #[test]
    fn a_rewrite_leaves_no_freed_page_and_is_owed_by_the_next_erase() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "erase-cut");
        let file = || {
            let files = std::fs::read_dir(dir.path())
                .unwrap()
                .map(|entry| entry.unwrap().path());
            let files = files
                .filter(|path| path.is_file())
                .map(|path| std::fs::read(path).unwrap());
            files.flatten().collect::<Vec<u8>>()
        };
        let holds = || file().windows(6).any(|part| part == b"4321zq");
        let freed = "PRAGMA secure_delete=OFF; CREATE TABLE earlier(text); INSERT INTO earlier SELECT 'port 4321zq' || hex(zeroblob(2000))
                       FROM json_each('[1,2,3,4,5,6,7,8,9]'); DROP TABLE earlier; PRAGMA secure_delete=ON;";
        let freed = store
            .inner
            .with_conn_unfenced(|conn| conn.execute_batch(freed));
        freed.unwrap();
        store.truncate_write_ahead_log().unwrap();
        assert!(holds());
        assert_eq!(store.pages_owed(later()).unwrap(), None);
        for (record, cut) in [("one", 1), ("other", 2)] {
            let one = OwedCut {
                record: record.to_owned(),
                ..owed("/project")
            };
            store.owe_cuts(std::slice::from_ref(&one), later()).unwrap();
            assert_eq!(store.pages_owed(later()).unwrap(), None);
            store.settle_cuts(&[one], true, later()).unwrap();
            assert_eq!(store.pages_owed(later()).unwrap(), Some(cut));
            assert!(!store.rewrite_pages(4096, later()).unwrap());
            assert_eq!(holds(), cut == 1);
            assert!(store.rewrite_pages(u64::MAX, later()).unwrap());
            assert!(!holds());
            store.note_rewritten(cut, later()).unwrap();
            assert_eq!(store.pages_owed(later()).unwrap(), None);
        }
        assert_eq!(store.owed_cuts(later()).unwrap(), []);
    }

    /// What is owed stands until it is settled, in no session's answers, and behind another opening of the store. The delete
    /// of a session whose id spells the root leaves it. What was settled is still told from an erase that owed nothing, also
    /// beside one. Rejects a row that goes with the commands of that session, or with the settlement.
    #[test]
    fn what_an_erase_owes_outlasts_the_store() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "erase-cut");
        let (one, other) = (owed("/project"), owed("/other\0person"));
        // The older one is paid first, whatever its id.
        let one = OwedCut {
            record: "one".to_owned(),
            ..one
        };
        store.owe_cuts(std::slice::from_ref(&one), later()).unwrap();
        store
            .owe_cuts(std::slice::from_ref(&other), later())
            .unwrap();
        run(
            &store,
            "UPDATE facade_mutation_ledger SET created_at_ms=iif(command_id='one', 1, 2)",
        );
        drop(store);
        let store = MemoryStore::open_for_test(dir.path(), "erase-cut");
        assert_eq!(
            store.owed_cuts(later()).unwrap(),
            [one.clone(), other.clone()]
        );
        store.delete_session("/project", "/elsewhere").unwrap();
        assert!(store.owes_cut_to("project:person").unwrap());
        assert!(!store.owes_cut_to("projects").unwrap());
        store.settle_cuts(&[one], true, later()).unwrap();
        assert_eq!(
            store.owed_cuts(later()).unwrap(),
            std::slice::from_ref(&other)
        );
        let never_cut = |records: &[&str]| store.was_never_cut(records, later()).unwrap();
        assert!(!never_cut(&["one", &other.record]));
        assert!(never_cut(&["one", "another"]) && never_cut(&["another", "one"]));
    }
}
