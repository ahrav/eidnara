//! The cut of an erased memory's texts out of what the store keeps of its project's sessions, open or ended.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::{Duration, Instant};

use rusqlite::{OptionalExtension, functions::Context, params, types::ValueRef};
use storage::GuardedConn;

use crate::erased_words::{ERASED, ErasedWords};
use crate::memory_reviewer_jobs::close_reserved_jobs_of_identity_tx;
use crate::{MemoryStore, MemoryStoreError, ModuleMeta, current_time_ms, refuse_serde};

/// The columns of a session's rows that can hold words of what was said, by their table. A text of `tags` goes whole
/// instead, for [`ERASED`], and so do the rows of [`PACKED_TEXTS`]. A note and the answer that told of it are the user's own and stay.
pub(crate) const SESSION_TEXTS: [(&str, &[&str]); 12] = [
    ("cache_state", &["core_state", "meta"]),
    (
        "history_segments",
        &["title", "content", "p1", "p2", "p3", "p4", "claims"],
    ),
    ("history_segment_events", &["fields_json"]),
    ("covered_system_messages", &["content"]),
    ("primer_candidates", &["question", "normalized_question"]),
    ("user_memory_candidates", &["content"]),
    (
        "history_summarizer_side_channel_outbox",
        &["payload_json", "last_error"],
    ),
    ("user_hints", &["hint_text"]),
    ("channel1_appends", &["reminder_text"]),
    ("temporal_marks", &["marker_text"]),
    ("wrapup_commands", &["summary"]),
    (
        "pass_trace",
        &[
            "last_reject_error",
            "first_divergence",
            "last_divergence",
            "scheduler_history",
            "scheduler_interesting_history",
        ],
    ),
];

/// The tables whose rows hold such words packed: a summary that waits for its session, which the next firing makes anew,
/// and what an earlier release kept beside its summaries, which nothing reads.
pub(crate) const PACKED_TEXTS: [&str; 2] = [
    "history_summarizer_pending_publications",
    "chunk_transcripts",
];

/// The tool under which the ledger of answered commands keeps what an erase still owes. No tool of the daemon has this name.
const OWED_TOOL: &str = "erase_cut";

/// The deadline of the waits behind an erase's commit, and whether to end between two of their steps.
pub type Until<'a> = (Instant, &'a dyn Fn() -> bool);

/// Longer than any pass works: a plugin waits five seconds for one.
const PASSES_END_WITHIN: Duration = Duration::from_secs(10);

/// What the erase of one decision owes, stored from ahead of its commit until it is done: the commit overwrites the one
/// other copy of the texts, and a daemon that ends behind it finds here what to look for. Its row stays behind that without a
/// text.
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
    pub since_ms: i64,
}

/// The passes that can still write what they read of the memories: those that began behind the last cut, and ahead of it.
#[derive(Debug, Default)]
pub(crate) struct Passes {
    newest: Arc<()>,
    older: Vec<Weak<()>>,
}

impl MemoryStore {
    /// Called ahead of a pass's read of the memories. The pass holds the answer until its last write.
    pub fn begin_pass(&self) -> Arc<()> {
        Arc::clone(&self.passes().newest)
    }

    fn passes(&self) -> MutexGuard<'_, Passes> {
        self.passes.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Waits until each pass that began ahead of this call has ended. Answers `false` where `until` ends the wait.
    fn await_passes(&self, (deadline, stopped): Until<'_>) -> bool {
        let deadline = deadline.min(Instant::now() + PASSES_END_WITHIN);
        let mut passes = self.passes();
        let newest = std::mem::take(&mut passes.newest);
        passes.older.push(Arc::downgrade(&newest));
        drop((newest, passes));
        loop {
            let mut passes = self.passes();
            passes.older.retain(|pass| pass.strong_count() > 0);
            let have_ended = passes.older.is_empty();
            drop(passes);
            if have_ended || stopped() || Instant::now() >= deadline {
                return have_ended;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    pub fn owe_cuts(&self, owed: &[OwedCut], deadline: Instant) -> Result<(), MemoryStoreError> {
        let owe = "INSERT OR REPLACE INTO facade_mutation_ledger VALUES (?1, ?2, ?3, ?4, ?5, ?6)";
        self.write_owed(owed, deadline, |tx, owed| {
            let (root, queue, record) = (&owed.root, &owed.queue, &owed.record);
            let row = params![root, OWED_TOOL, queue, record, owed.texts, owed.since_ms];
            tx.execute_cached(owe, row)
        })
    }

    /// One write for the rows of them all, and none for no row.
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
            owed.iter().try_for_each(|owed| write(tx, owed).map(drop))
        });
        Ok(written?)
    }

    /// What is owed, the oldest first.
    pub fn owed_cuts(&self, deadline: Instant) -> Result<Vec<OwedCut>, MemoryStoreError> {
        let owed = "SELECT identity_scope, action, command_id, response_json, created_at_ms
                      FROM facade_mutation_ledger WHERE tool = ?1 AND response_json <> '[]'
                     ORDER BY created_at_ms, command_id";
        let owed = self.inner.with_conn_within(deadline, |conn| {
            let mut owed = conn.prepare_cached(owed)?;
            let owed = owed.query_map([OWED_TOOL], |row| {
                let (root, queue, record) = (row.get(0)?, row.get(1)?, row.get(2)?);
                let (texts, since_ms) = (row.get(3)?, row.get(4)?);
                Ok(OwedCut {
                    root,
                    queue,
                    record,
                    texts,
                    since_ms,
                })
            })?;
            owed.collect()
        })?;
        Ok(owed)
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
        let settled = self.write_owed(owed, deadline, |tx, owed| {
            let row = params![owed.root, OWED_TOOL, owed.queue, owed.record];
            tx.execute_cached(&settle, row)
        });
        self.mark_text_cleared();
        settled
    }

    /// Whether an earlier release erased one of the decisions `records`, which owed nothing, and a session of `root` stands that
    /// began by then. What it keeps of them cannot be looked for: the text is gone. A session without a dated message counts as
    /// one.
    pub fn was_never_cut(
        &self,
        root: &str,
        records: &[&str],
        erased_at_ms: i64,
        deadline: Instant,
    ) -> Result<bool, MemoryStoreError> {
        let never = "SELECT EXISTS(SELECT 1 FROM json_each(?2) AS erased WHERE NOT EXISTS(
                       SELECT 1 FROM facade_mutation_ledger WHERE tool = ?1 AND command_id = erased.value))
               AND EXISTS(SELECT 1 FROM transform_session_roots AS served WHERE project_root = ?3 AND ?4 >= COALESCE(
                       (SELECT MIN(created_at_ms) FROM tags WHERE tags.session_id = served.session_id), 0))";
        let records = serde_json::json!(records).to_string();
        let row = params![OWED_TOOL, records, root, erased_at_ms];
        let never = (self.inner).with_conn_within(deadline, |conn| {
            conn.query_row(never, row, |row| row.get(0))
        })?;
        Ok(never)
    }

    /// Cuts the `texts`, a JSON array, out of what is stored of each session of `root`. A pass that began ahead of this call can hold
    /// a text that it read ahead of the erase, so the cut waits for those. It ends each session's run of the summarizer, whose
    /// prompt can hold one. Answers `false` where a pass works on, or `until` ended the wait or the cut between two sessions.
    pub fn cut_sessions(
        &self,
        root: &str,
        texts: &str,
        until: Until<'_>,
    ) -> Result<bool, MemoryStoreError> {
        if !self.await_passes(until) {
            return Ok(false);
        }
        let sessions = || {
            let sessions = "SELECT session_id FROM transform_session_roots WHERE project_root = ?1";
            self.inner.with_conn_within(until.0, |conn| {
                let mut sessions = conn.prepare_cached(sessions)?;
                let sessions = sessions.query_map([root], |row| row.get::<_, String>(0))?;
                sessions.collect::<Result<BTreeSet<_>, _>>()
            })
        };
        let (mut cut, mut left) = (BTreeSet::new(), sessions()?);
        while let Some(session) = left.pop_first() {
            if until.1() {
                return Ok(false);
            }
            let was_cut = (self.inner)
                .with_conn_fenced_within(until.0, |tx| cut_session(tx, &session, texts));
            self.mark_text_cleared();
            was_cut?;
            cut.insert(session);
            // A session that began meanwhile can have its history from one that was not cut yet.
            if left.is_empty() {
                left = &sessions()? - &cut;
            }
        }
        Ok(true)
    }
}

/// Cuts the `texts` out of what is stored of one session, in one write. The state's next version has a write refused that
/// was made of the one before.
fn cut_session(tx: &GuardedConn<'_>, session: &str, texts: &str) -> rusqlite::Result<()> {
    let mut cut = end_run(tx, session)?;
    for (table, columns) in SESSION_TEXTS {
        for column in columns {
            let found = format!("erased_cut(?2, {column})");
            let update = format!(
                "UPDATE {table} SET {column} = {found} WHERE session_id = ?1 AND {found} IS NOT NULL"
            );
            cut += tx.execute_cached(&update, params![session, texts])?;
        }
    }
    // The harness holds the message and sends it again, and the mark tells which one it was: [`erased_blocks`].
    let tags = "UPDATE tags SET source_bytes = ?3
                 WHERE session_id = ?1 AND erased_cut(?2, source_bytes) IS NOT NULL";
    cut += tx.execute_cached(tags, params![session, texts, ERASED.as_bytes()])?;
    if cut > 0 {
        let next = "UPDATE cache_state SET row_version = row_version + 1 WHERE session_id = ?1";
        tx.execute_cached(next, [session])?;
    }
    Ok(())
}

/// The ids of the session's blocks whose text an erase took out of `tags`. What is made of a later request that sends them
/// again is not to have their words.
pub(crate) fn erased_blocks(
    conn: &GuardedConn<'_>,
    session: &str,
) -> rusqlite::Result<BTreeSet<String>> {
    // The length spares the read of each other text.
    let erased = "SELECT block_id FROM tags
                   WHERE session_id = ?1 AND length(source_bytes) = length(?2) AND source_bytes = ?2";
    let mut erased = conn.prepare_cached(erased)?;
    let erased = erased.query_map(params![session, ERASED.as_bytes()], |row| row.get(0))?;
    erased.collect()
}

/// Ends the summarizer's run of a session, as a reset of its history does, and takes its [`PACKED_TEXTS`].
fn end_run(tx: &GuardedConn<'_>, session: &str) -> rusqlite::Result<usize> {
    let mut ended = 0;
    for table in PACKED_TEXTS {
        let take = format!("DELETE FROM {table} WHERE session_id = ?1");
        ended += tx.execute_cached(&take, [session])?;
    }
    let at_work = "SELECT meta FROM cache_state WHERE session_id = ?1 AND json_valid(meta)
                      AND meta ->> '$.history_summarizer.state' <> 'idle'";
    let mut at_work = tx.prepare_cached(at_work)?;
    let at_work = at_work.query_row([session], |row| row.get(0));
    let Some(meta): Option<String> = at_work.optional()? else {
        return Ok(ended);
    };
    let refused = |error: serde_json::Error| refuse_serde(error.to_string());
    let mut meta: ModuleMeta = serde_json::from_str(&meta).map_err(refused)?;
    let run = &meta.history_summarizer;
    if let Some(reservation) = &run.memory_reviewer_reservation {
        close_reserved_jobs_of_identity_tx(tx, &reservation.causal_identity, current_time_ms())?;
    }
    meta.history_summarizer = run.cleared_of_in_flight_firing();
    let meta = serde_json::to_string(&meta).map_err(refused)?;
    let end = "UPDATE cache_state SET meta = ?2 WHERE session_id = ?1";
    Ok(ended + tx.execute_cached(end, params![session, meta])?)
}

/// `erased_cut(texts, cell)`: [`ErasedWords::cut`] of a cell for the JSON array `texts`, whose matcher is kept until another
/// comes. NULL where nothing is found.
pub(crate) fn erased_cut() -> impl Fn(&Context<'_>) -> rusqlite::Result<Option<String>> {
    let last = Mutex::new(None::<(String, ErasedWords)>);
    move |context| {
        let (ValueRef::Text(cell) | ValueRef::Blob(cell)) = context.get_raw(1) else {
            return Ok(None);
        };
        let texts = context.get_raw(0).as_str()?;
        let mut last = last.lock().unwrap_or_else(PoisonError::into_inner);
        if last.as_ref().is_none_or(|(of, _)| of != texts) {
            let erased =
                ErasedWords::new(texts).map_err(|error| refuse_serde(error.to_string()))?;
            *last = Some((texts.to_owned(), erased));
        }
        let erased = last.as_ref().map(|(_, erased)| erased);
        Ok(erased.and_then(|erased| erased.cut(&String::from_utf8_lossy(cell))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::row_ends::{FamilyRows, RowHolds};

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
            since_ms: 1,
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

    /// A session under `/project` with a row in each table of [`SESSION_TEXTS`], [`PACKED_TEXTS`] and `tags`, whose columns
    /// of words say `words`.
    fn lay(store: &MemoryStore, session: &str, words: &str) {
        let json = serde_json::json!({"units": [{"text": format!("They say: {words}")}]});
        run(store, &format!(
            "INSERT INTO cache_state VALUES ('{session}',5,'{json}','{json}',1);
             INSERT INTO transform_session_roots(session_id,project_root,observed_at) VALUES ('{session}','/project',1);
             INSERT INTO history_segments(session_id,sequence,start_message,end_message,title,content,p1,p2,p3,p4,claims)
               VALUES ('{session}',1,1,2,'{words}','{words}','{words}','{words}','{words}','{words}','{json}');
             INSERT INTO history_segment_events(session_id,kind,fields_json) VALUES ('{session}','event','{json}');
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
               VALUES ('{session}',1,1,2,1,X'00');"
        ));
    }

    /// Each cell of `session` in the tables that hold words, by its table and column.
    fn cells(store: &MemoryStore, session: &str) -> Vec<(String, Option<String>)> {
        let texts = SESSION_TEXTS
            .iter()
            .flat_map(|(table, columns)| columns.iter().map(move |column| (*table, *column)));
        let texts = texts.chain([("tags", "source_bytes"), ("cache_state", "row_version")]);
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
    /// the packed rows go, and the state has a new version. A session that holds other words keeps every byte of its columns,
    /// and so does one of another project. Rejects a column left out of the cut, and a cut of the JSON's bytes.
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
                "pass_trace.scheduler_history" | "pass_trace.scheduler_interesting_history" => {
                    &format!("[{json}]")
                }
                _ if cell.starts_with('{') => json,
                _ => "[redacted:operator].",
            };
            assert_eq!(cell, expected, "{column}");
        }
        assert_eq!(cells(&store, "elsewhere"), elsewhere);
        // Its packed rows went, so its version moved; its words did not.
        assert_eq!(
            cells(&store, "kept")[..kept.len() - 1],
            kept[..kept.len() - 1]
        );
        let left = |table: &str| {
            let sql = format!("SELECT group_concat(session_id) FROM {table}");
            store
                .with_conn_for_test(|conn| conn.query_row(&sql, [], |row| row.get::<_, String>(0)))
                .unwrap()
        };
        assert_eq!(PACKED_TEXTS.map(left), ["elsewhere", "elsewhere"]);
        let count = "SELECT token_count FROM tags WHERE session_id='said'";
        let count =
            store.with_conn_for_test(|conn| conn.query_row(count, [], |row| row.get::<_, i64>(0)));
        assert_eq!(count.unwrap(), 7);
    }

    /// A table with a session's rows that hold words, by the catalog of what each write family leaves, has each of its columns
    /// named here or in the cut. Rejects a new column or a new table of words that the cut passes by.
    #[test]
    fn no_column_of_a_sessions_words_is_passed_by() {
        // Ids, kinds, places, dates and counts. The notes are the user's own, and the queue's texts go by their own step.
        let named = [
            "cache_state.session_id",
            "history_segments.session_id",
            "history_segments.start_message_id",
            "history_segments.end_message_id",
            "history_segments.episode_type",
            "history_segments.start_date",
            "history_segments.end_date",
            "history_segment_events.session_id",
            "history_segment_events.kind",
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
            "tags.session_id",
            "tags.block_id",
            "tags.kind",
            "tags.source_bytes",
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
            if texts.iter().any(|name| name == "session_id")
                && !whole.contains(&table)
                && !PACKED_TEXTS.contains(&table)
            {
                columns.extend(texts.into_iter().map(|name| format!("{table}.{name}")));
            }
        }
        let cut = SESSION_TEXTS.iter().flat_map(|(table, columns)| {
            columns
                .iter()
                .map(move |column| format!("{table}.{column}"))
        });
        let known: BTreeSet<String> = cut.chain(named.map(str::to_owned)).collect();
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
    /// runs. One that is stopped answers that it is not done. Rejects one look at the list of sessions.
    #[test]
    fn a_session_that_begins_during_the_cut_is_cut_too() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "erase-cut");
        lay(&store, "first", SAID);
        assert!(
            !store
                .cut_sessions("/project", &texts(), (later(), &|| true))
                .unwrap()
        );
        assert!(
            cells(&store, "first")[0]
                .1
                .as_ref()
                .unwrap()
                .contains("4321")
        );
        let begun = std::cell::Cell::new(false);
        let is_over = || {
            if !begun.replace(true) {
                lay(&store, "later", SAID);
            }
            false
        };
        // The wait for the passes asks first, so a pass has to stand for the question to come behind the list.
        assert!(
            store
                .cut_sessions("/project", &texts(), (later(), &is_over))
                .unwrap()
        );
        assert!(begun.get());
        for session in ["first", "later"] {
            assert!(
                !format!("{:?}", cells(&store, session)).contains("4321"),
                "{session}"
            );
        }
    }

    /// Of the passes, those that began ahead of the cut are waited for, also by a later cut, and one that began behind it is
    /// not. Rejects a cut that waits for none, one that waits for all, and one that forgets a pass that it gave up on.
    #[test]
    fn the_cut_waits_for_the_passes_ahead_of_it() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "erase-cut");
        let soon = || Instant::now() + Duration::from_millis(50);
        let ahead = store.begin_pass();
        assert!(
            !store
                .cut_sessions("/project", &texts(), (soon(), NEVER))
                .unwrap()
        );
        let _behind = store.begin_pass();
        assert!(
            !store
                .cut_sessions("/project", &texts(), (soon(), NEVER))
                .unwrap(),
            "the first one still works"
        );
        drop(ahead);
        assert!(
            !store
                .cut_sessions("/project", &texts(), (soon(), NEVER))
                .unwrap(),
            "and now the second one does"
        );
    }

    /// What is owed stands until it is settled, in no session's answers, and behind another opening of the store.
    #[test]
    fn what_an_erase_owes_outlasts_the_store() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "erase-cut");
        let (one, other) = (
            owed("/project"),
            OwedCut {
                since_ms: 2,
                ..owed("/other\0person")
            },
        );
        let both = [other.clone(), one.clone()];
        store.owe_cuts(&both, later()).unwrap();
        drop(store);
        let store = MemoryStore::open_for_test(dir.path(), "erase-cut");
        assert_eq!(
            store.owed_cuts(later()).unwrap(),
            [one.clone(), other.clone()]
        );
        store.settle_cuts(&[one], true, later()).unwrap();
        assert_eq!(store.owed_cuts(later()).unwrap(), [other]);
    }
}
