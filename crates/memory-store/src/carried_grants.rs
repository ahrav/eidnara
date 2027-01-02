//! A memory server of this machine can show a session the memory of another workspace. What the agent and its tools say
//! from that answer on carries the server's grant, by the mark at the head of the answer's `request_id`. While the grant
//! stands nothing changes. Once it stands no more, each reader of the session's summaries is given a summary that carries it
//! without the agent's part: what the user typed there stays. The stored summary stays as it is, so a grant that stands
//! again gives it back.

use std::collections::BTreeSet;
use std::sync::{Arc, PoisonError, RwLock};

use rusqlite::{OptionalExtension as _, params};
use serde::{Deserialize, Serialize};
use storage::GuardedConn;

use crate::{Claim, MemoryStore, MemoryStoreError, StoredHistorySegment};

/// A grant that a session carries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CarriedGrant {
    pub mark: String,
    /// The ordinal of the first message that carries it. 0 where the session was started with it: then what stands in the
    /// user's place carries it too, since another agent wrote that.
    pub since: u64,
}

/// The marks of the grants that stand, as the daemon's routes say it.
pub type StandingGrants = Arc<RwLock<BTreeSet<String>>>;

/// The key under which a summary keeps, among its claims, what the user typed in its range.
pub const TYPED_KEY: &str = "eidnara:typed";

/// The title of a summary whose agent's part is withheld.
pub const WITHHELD_TITLE: &str = "What the user said; the agent's part is withheld, since its access to another workspace has ended or has not begun again";

/// What a reader is given in the place of a session's note that the agent wrote behind such an answer.
pub const WITHHELD_NOTE: &str = "The text of this note is withheld, since the agent's access to another workspace has ended or has not begun again.";

const NO_WORDS: &str = "No words of the user's are stored for this part.";
/// The bytes of the user's words in the shorter tiers.
const SHORT_BYTES: usize = 200;

impl MemoryStore {
    /// The store with `standing` for the grants that stand. Without it none does.
    pub fn going_by(mut self, standing: StandingGrants) -> Self {
        self.standing_grants = standing;
        self
    }

    /// The first message from which on one of `grants` that stands no more is carried.
    pub fn ended_since(&self, grants: &[CarriedGrant]) -> Option<u64> {
        let standing = (self.standing_grants.read()).unwrap_or_else(PoisonError::into_inner);
        let ended = grants.iter().filter(|it| !standing.contains(&it.mark));
        ended.map(|it| it.since).min()
    }

    /// The grants that `session_id` carries.
    pub fn carried_grants(&self, session_id: &str) -> Result<Vec<CarriedGrant>, MemoryStoreError> {
        Ok((self.inner).with_conn(|conn| carried_grants_tx(conn, session_id))?)
    }

    /// `content` of a note as a reader is given it, by what its `manifest_json` holds ([`carried_marks`]).
    pub(crate) fn shown_note(&self, content: String, manifest_json: Option<&str>) -> String {
        let marks: Vec<String> = manifest_json
            .and_then(|marks| serde_json::from_str(marks).ok())
            .unwrap_or_default();
        let standing = (self.standing_grants.read()).unwrap_or_else(PoisonError::into_inner);
        match marks.iter().all(|mark| standing.contains(mark)) {
            true => content,
            false => WITHHELD_NOTE.to_owned(),
        }
    }

    pub(crate) fn ended_since_tx(
        &self,
        conn: &GuardedConn<'_>,
        session_id: &str,
    ) -> rusqlite::Result<Option<u64>> {
        Ok(self.ended_since(&carried_grants_tx(conn, session_id)?))
    }
}

/// The SQL of the marks that the session `$session` carries, as the `manifest_json` of a note that it writes now holds
/// them: a list of texts, or `NULL` where it carries none. A conditional note holds another form there, and its session
/// carries no grant.
macro_rules! carried_marks {
    ($session:literal) => {
        concat!(
            "(SELECT nullif(json_group_array(value->>'$.mark'),'[]') FROM cache_state,json_each(meta,'$.grants')
               WHERE cache_state.session_id=",
            $session,
            ")"
        )
    };
}
pub(crate) use carried_marks;

fn carried_grants_tx(
    conn: &GuardedConn<'_>,
    session_id: &str,
) -> rusqlite::Result<Vec<CarriedGrant>> {
    let held: Option<Option<String>> = conn
        .prepare_cached(
            "SELECT meta->'$.grants' FROM cache_state WHERE session_id = ?1 AND instr(meta, '\"grants\"') > 0",
        )?
        .query_row(params![session_id], |row| row.get(0))
        .optional()?;
    let grants = held.flatten().map(|held| serde_json::from_str(&held));
    let refused = |error| {
        rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(error))
    };
    Ok(grants.transpose().map_err(refused)?.unwrap_or_default())
}

/// The words of the user that `claims` hold, taken out of them.
fn take_typed(claims: &mut Vec<Claim>) -> Option<String> {
    let at = claims.iter().position(|claim| claim.key == TYPED_KEY)?;
    Some(claims.remove(at).value).filter(|words| !words.is_empty())
}

/// What a reader is given in the place of a summary's text: the title, the text and the shorter text.
pub(crate) fn withheld_texts(mut claims: Vec<Claim>) -> [String; 3] {
    let words = take_typed(&mut claims).unwrap_or_else(|| NO_WORDS.to_owned());
    let short = words[..words.floor_char_boundary(SHORT_BYTES)].to_owned();
    [WITHHELD_TITLE.to_owned(), words, short]
}

impl StoredHistorySegment {
    /// The summary as a reader is given it where the agent's part is withheld from the message `ended_since` on. A row that
    /// holds no text stays without one.
    pub(crate) fn shown(mut self, ended_since: Option<u64>) -> Self {
        let mut claims = std::mem::take(&mut self.claims);
        if ended_since.is_none_or(|since| self.end_message < since as i64) {
            take_typed(&mut claims);
            return Self { claims, ..self };
        }
        let is_tiered = self.p1.as_deref().is_some_and(|p1| !p1.is_empty());
        if !is_tiered && self.content.is_empty() {
            return self;
        }
        let [title, words, short] = withheld_texts(claims);
        self.title = title;
        if is_tiered {
            self.p1 = Some(words.clone());
            self.p2 = Some(words.clone());
            self.p3 = Some(short.clone());
            self.p4 = Some(short);
        }
        if !self.content.is_empty() {
            self.content = words;
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ModuleMeta;

    const SAID: &str = "the agent told of the eastern pier";
    const TYPED: &str = "write the report";

    fn row(
        sequence: i64,
        start: i64,
        end: i64,
        text: &str,
        typed: Option<&str>,
    ) -> StoredHistorySegment {
        let claim = |key: &str, value: &str| Claim {
            key: key.to_owned(),
            value: value.to_owned(),
            ordinal: start,
            anchor: None,
        };
        let typed = typed.map(|typed| claim(TYPED_KEY, typed));
        let text = Some(text.to_owned());
        StoredHistorySegment {
            sequence,
            start_message: start,
            end_message: end,
            start_message_id: format!("m{start}#0"),
            end_message_id: format!("m{end}#0"),
            title: "a title".to_owned(),
            content: text.clone().unwrap(),
            p1: text.clone(),
            p2: text.clone(),
            p3: text.clone(),
            p4: text,
            claims: [claim("pier.side", "east")]
                .into_iter()
                .chain(typed)
                .collect(),
            importance: 50,
            ..Default::default()
        }
    }

    /// Each reader of the summaries gives those that a grant reaches without the agent's part once it stands no more, and
    /// whole while it stands, also behind it. The one that ends ahead of the grant stays whole, and the key of the
    /// person's words is given to no reader. The expected texts are written out. A reader that is left out of the rule, one
    /// that goes by where a summary starts, and a rule that is asked once and kept fail.
    #[test]
    fn each_reader_gives_a_summary_by_the_grant_that_it_carries() {
        let dir = tempfile::tempdir().unwrap();
        let descriptor = MemoryStore::test_descriptor(dir.path(), "carried-grants");
        let store = MemoryStore::open(&descriptor).unwrap();
        let rows = [
            row(1, 1, 3, "ahead of it", None),
            row(2, 4, 9, SAID, Some(TYPED)),
            row(3, 10, 12, SAID, None),
        ];
        store.append_history_segments("ses", &rows).unwrap();
        let meta = ModuleMeta {
            grants: vec![
                CarriedGrant {
                    mark: "one".to_owned(),
                    since: 5,
                },
                CarriedGrant {
                    mark: "two".to_owned(),
                    since: 11,
                },
            ],
            ..ModuleMeta::default()
        };
        store
            .commit("ses", None, &crate::CoreState::empty(), &meta)
            .unwrap();

        let all = |row: StoredHistorySegment| {
            let claims = row.claims.iter().map(|claim| claim.key.clone());
            let texts = [
                Some(row.title),
                Some(row.content),
                row.p1,
                row.p2,
                row.p3,
                row.p4,
            ];
            (texts.into_iter().flatten().chain(claims))
                .collect::<Vec<_>>()
                .join("|")
        };
        let found = |row: crate::StoredHistorySegmentSearchRow| {
            let texts = [
                Some(row.title),
                Some(row.content),
                row.p1,
                row.p2,
                row.p3,
                row.p4,
            ];
            texts.into_iter().flatten().collect::<Vec<_>>().join("|")
        };
        let read = || -> Vec<(&str, Vec<String>)> {
            let fold = store
                .load_history_segment_fold("ses", None, 9, |_| 9)
                .unwrap();
            let above = store.load_history_segments_above("ses", 0, 9).unwrap();
            let newest = store
                .load_history_summarizer_assembly_snapshot("ses", 9)
                .unwrap();
            let at = (1..=3).map(|at| store.history_segment_at("ses", at).unwrap().unwrap());
            let mut candidates = store.load_history_segment_candidates("ses", 9).unwrap();
            let mut searched = store.history_segments_newest_first("ses", None).unwrap();
            let status = store
                .load_session_status_snapshot("ses", Some((0, 9)))
                .unwrap();
            let page = status.history_segment_page;
            candidates.reverse();
            searched.reverse();
            let whole = |rows: Vec<_>| rows.into_iter().map(all).collect();
            let looked = |rows: Vec<_>| rows.into_iter().map(found).collect();
            vec![
                ("all", whole(store.load_history_segments("ses").unwrap())),
                ("a fold", whole(fold.history_segments)),
                ("above", whole(above.history_segments)),
                ("the summarizer", whole(newest.newest_history_segments)),
                ("one", looked(at.collect())),
                ("candidates", looked(candidates)),
                ("a search", looked(searched)),
                ("the status", whole(page.unwrap().history_segments)),
            ]
        };
        for (standing, withheld) in [
            (&["one", "two"][..], [false, false]),
            (&["one"], [false, true]),
            (&["two"], [true, true]),
            (&[], [true, true]),
            (&["one", "two", "three"], [false, false]),
        ] {
            *store.standing_grants.write().unwrap() =
                standing.iter().map(|mark| (*mark).to_owned()).collect();
            for (reader, rows) in read() {
                let case = format!("{standing:?}, {reader}: {rows:#?}");
                assert!(
                    rows[0].contains("a title") && rows[0].contains("ahead of it"),
                    "{case}"
                );
                for (row, (is_withheld, words)) in rows[1..]
                    .iter()
                    .zip(withheld.into_iter().zip([TYPED, "No words of the user's"]))
                {
                    assert_eq!(row.contains(SAID), !is_withheld, "{case}");
                    assert_eq!(
                        row.contains("its access to another workspace"),
                        is_withheld,
                        "{case}"
                    );
                    assert_eq!(row.contains(words), is_withheld, "{case}");
                    assert!(!row.contains(TYPED_KEY), "{case}");
                    assert!(!(is_withheld && row.contains("pier.side")), "{case}");
                }
            }
        }
    }
}
