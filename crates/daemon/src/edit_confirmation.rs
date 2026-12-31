//! Prototype (outside seat h406, campaign eid-1; no part of a tree that lands): what the daemon knows of
//! whether the answer it gave last was applied.
//!
//! A `transform` answer names its output by `output_revision`. The request that follows can name the output
//! that its sender applied: `applied_output_revision` (this prototype's member, sent whenever the sender has
//! applied an answer of the session) and `previous_output_revision` (the tip's member, sent only while the
//! sender still holds that output for a recipe to keep from). The ledger holds the revision issued last for
//! each session against the revisions the next request names, and counts. It serves nothing and changes no
//! pass: a request is answered as it is without it.

use std::collections::HashMap;

use serde_json::{Value, json};

/// Sessions the ledger holds at most; one more empties it, since the counts are a diagnostic of live sessions.
const SESSION_CAPACITY: usize = 4_096;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Issued {
    revision: String,
    boundary_id: String,
    /// The answer named another rendered boundary than the answer before it: history advanced, or went back.
    moved: bool,
}

#[derive(Debug, Default, Clone)]
struct Session {
    issued: Option<Issued>,
    /// Transformed `ok` answers.
    answers: u64,
    /// Of them, those whose rendered boundary is another than the answer before named.
    boundary_moves: u64,
    /// Answers that a later served request of the session followed.
    followed: u64,
    /// Of the followed: the request named the answer in `applied_output_revision`.
    confirmed: u64,
    /// Of the followed: the request named another revision in `applied_output_revision`.
    named_another: u64,
    /// Of the followed: the request carried no `applied_output_revision`.
    named_none: u64,
    /// Of the followed: the request named the answer in `previous_output_revision`.
    named_by_previous: u64,
    /// Of the followed answers that moved the boundary: confirmed, and not.
    moves_confirmed: u64,
    moves_unconfirmed: u64,
    /// Of the followed answers that moved the boundary: named in `previous_output_revision`.
    moves_named_by_previous: u64,
}

/// What one served request says of the answer before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// No answer of this daemon stands before the request.
    First,
    Confirmed,
    NamedAnother,
    NamedNone,
}

impl Verdict {
    fn as_str(self) -> &'static str {
        match self {
            Self::First => "first",
            Self::Confirmed => "confirmed",
            Self::NamedAnother => "named_another",
            Self::NamedNone => "named_none",
        }
    }
}

#[derive(Debug, Default)]
pub(crate) struct Ledger {
    sessions: HashMap<String, Session>,
}

impl Ledger {
    /// Records a served request and the answer it gets, and returns the line the daemon logs for it.
    pub(crate) fn observe(
        &mut self,
        session_id: &str,
        applied_named: Option<&str>,
        previous_named: Option<&str>,
        issued_revision: &str,
        boundary_id: &str,
        action: &str,
    ) -> String {
        if !self.sessions.contains_key(session_id) && self.sessions.len() >= SESSION_CAPACITY {
            self.sessions.clear();
        }
        let session = self.sessions.entry(session_id.to_owned()).or_default();
        let before = session.issued.take();
        let verdict = match &before {
            None => Verdict::First,
            Some(before) => {
                session.followed += 1;
                let by_previous = previous_named == Some(before.revision.as_str());
                if by_previous {
                    session.named_by_previous += 1;
                }
                let verdict = match applied_named {
                    Some(named) if named == before.revision => Verdict::Confirmed,
                    Some(_) => Verdict::NamedAnother,
                    None => Verdict::NamedNone,
                };
                match verdict {
                    Verdict::Confirmed => session.confirmed += 1,
                    Verdict::NamedAnother => session.named_another += 1,
                    _ => session.named_none += 1,
                }
                if before.moved {
                    if verdict == Verdict::Confirmed {
                        session.moves_confirmed += 1;
                    } else {
                        session.moves_unconfirmed += 1;
                    }
                    if by_previous {
                        session.moves_named_by_previous += 1;
                    }
                }
                verdict
            }
        };
        let boundary_before = before
            .as_ref()
            .map_or("", |before| before.boundary_id.as_str());
        let moved = boundary_id != boundary_before;
        session.answers += 1;
        if moved {
            session.boundary_moves += 1;
        }
        let line = format!(
            "eidnara-edit-confirmation session={} answer={} action={} issued={} boundary={} moved={} before={} \
             before_moved={} applied_named={} previous_named={} verdict={}",
            word(session_id),
            session.answers,
            word(action),
            word(issued_revision),
            word(boundary_id),
            moved,
            word(
                before
                    .as_ref()
                    .map_or("", |before| before.revision.as_str())
            ),
            before.as_ref().is_some_and(|before| before.moved),
            word(applied_named.unwrap_or("")),
            word(previous_named.unwrap_or("")),
            verdict.as_str(),
        );
        session.issued = Some(Issued {
            revision: issued_revision.to_owned(),
            boundary_id: boundary_id.to_owned(),
            moved,
        });
        line
    }

    /// The session's counts for `session.status`; `None` where this daemon has answered no pass of it.
    pub(crate) fn status(&self, session_id: &str) -> Option<Value> {
        let session = self.sessions.get(session_id)?;
        Some(json!({
            "answers": session.answers,
            "boundary_moves": session.boundary_moves,
            "followed": session.followed,
            "confirmed": session.confirmed,
            "named_another": session.named_another,
            "named_none": session.named_none,
            "named_by_previous": session.named_by_previous,
            "moves_confirmed": session.moves_confirmed,
            "moves_unconfirmed": session.moves_unconfirmed,
            "moves_named_by_previous": session.moves_named_by_previous,
            "last_issued": session.issued.as_ref().map(|issued| issued.revision.as_str()),
            "last_issued_moved": session.issued.as_ref().map(|issued| issued.moved),
        }))
    }
}

/// A log field's value: `-` for none, and no white space.
fn word(value: &str) -> String {
    if value.is_empty() {
        return "-".to_owned();
    }
    value
        .chars()
        .map(|character| {
            if character.is_whitespace() {
                '_'
            } else {
                character
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Worked by hand: three answers, of which the second moves the boundary and is followed by a request
    /// that names the first answer, as a sender does that did not apply the second.
    #[test]
    fn an_answer_that_moved_the_boundary_and_was_not_named_counts_as_an_unconfirmed_move() {
        let mut ledger = Ledger::default();
        ledger.observe("s", None, None, "r1", "", "HARD");
        ledger.observe("s", Some("r1"), Some("r1"), "r2", "m32#0", "HARD");
        let line = ledger.observe("s", Some("r1"), None, "r3", "m32#0", "SOFT");
        assert!(line.ends_with("verdict=named_another"), "{line}");
        let status = ledger.status("s").expect("the session's counts");
        assert_eq!(status["answers"], 3);
        assert_eq!(status["boundary_moves"], 1);
        assert_eq!(status["followed"], 2);
        assert_eq!(status["confirmed"], 1);
        assert_eq!(status["named_another"], 1);
        assert_eq!(status["named_by_previous"], 1);
        assert_eq!(status["moves_confirmed"], 0);
        assert_eq!(status["moves_unconfirmed"], 1);
        assert_eq!(ledger.status("other"), None);
    }
}
