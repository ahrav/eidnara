//! Outside seat h392 (explore, fields; the source's statement O4.4): variants of a case file, each with one change that
//! the contract does not weigh, and the comparison of a run of such variants with a run of the files as they stand. The
//! idea is a compiler tester's, equivalence modulo inputs: a renaming of a file's own names, a swap of two neighbouring
//! steps that are independent, a neighbour workspace with records of its own, a step that changes nothing (a call sent
//! once more, a gateway bound again, a restart), the order of a list, and the bytes of a query or of a text that the
//! rules of terms and of matching pass over. A variant's result must equal its original's on the same provider. The
//! measuring tests that use this module do nothing unless the environment names a directory for their records, and no
//! gate and no lane runs them; `outside_h392_lane.rs` is the prototype of a lane and runs with the crate's tests.

use std::collections::BTreeMap;

use portable_conformance::KeyRef;

mod again;
mod calls;
mod drive;
mod lane;
mod more;
mod names;
mod noop;
mod order;
mod places;
mod rounds;
mod second;
mod text;
mod variant;

#[allow(unused_imports)]
pub use drive::{directory_of_the_environment, measure, var};
#[allow(unused_imports)]
pub use lane::{shared_cases, turned};
#[allow(unused_imports)]
pub use variant::variant;

/// The host revision that every run of this module names.
pub const HOST_REVISION: &str = "outside-h392";

/// A kind of name that a case file chooses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// The workspace's name, which the suite sends as part of the workspace id.
    Workspace,
    /// The memory's name, which no provider sees.
    Memory,
    /// The gateway's name, the label under which a provider keeps one gateway.
    Gateway,
    /// A Bind's `principal` and a put's `author`.
    Principal,
    /// A Bind's `host_session`.
    HostSession,
    /// A workspace's `directory`, one path component under the provider's root.
    Directory,
    /// A call's name, by which a later call compares its answer or sends the call again.
    Call,
    /// An alias that a `reach` of the case maps, under version 2.
    Alias,
    /// A `write`'s `write_id`.
    WriteId,
}

/// How a renaming chooses the new names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Naming {
    /// Each name with `-h392` behind it (`_h392` for an alias), so the names keep their order in bytes.
    Suffix,
    /// The names of the role in the order of their first use, numbered downward, so their order in bytes turns.
    Reversed,
    /// The names of the role in the order of their first use as one letter once, twice and so on, so that each is the
    /// opening of the next.
    Nested,
}

/// One change of a case that the contract does not weigh.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// The case written anew with nothing changed: the control.
    Control,
    Rename(Role, Naming),
    /// One more workspace that no step binds, with one record, written ahead of every other record.
    FrameEarly,
    /// The same record, written just ahead of the case's last Find.
    FrameLate,
    /// Each query with its ASCII letters in upper case.
    QueryCase,
    /// The lists of each Bind in the opposite order.
    BindOrder,
    /// The sources of each Find in the opposite order, under version 1.
    FindOrder,
    /// Each deadline within the contract's bounds at the longest.
    Deadlines,
    /// The neighbour workspace with a gateway of its own, bound and finding while the case runs.
    FrameBound,
    /// The neighbour workspace with a record of the bytes of the case's first put, written behind it.
    TwinEarly,
    /// The same, written just ahead of that put.
    TwinAhead,
    /// The same of the case's last put, written just ahead of the last Find.
    TwinLate,
    /// A space ahead of each plain query and behind it, and two between its words.
    QuerySpaces,
    /// The first word of each plain query once more behind its last.
    QueryRepeat,
    /// The words of each plain query in the opposite order.
    QueryWords,
    /// The ASCII letters of each record's texts in upper case.
    TextCase,
    /// Each Find and Read sent once more, under its own expectation.
    StutterSame,
    /// Each Find and Read sent once more, held to the first answer.
    StutterEqual,
    /// The gateway of the n-th Find or Read closed and bound again ahead of it.
    Rebind(usize),
    /// The store restarted ahead of the n-th Find or Read.
    Restart(usize),
    /// A second gateway bound as the gateway of the n-th Find or Read is, under the same host session, sent the call too.
    SecondBinding(usize),
    /// The same, under a host session of the second gateway's own.
    SecondSession(usize),
    /// The swap of the n-th pair of neighbouring independent steps, counted from 0.
    Swap(usize),
}

impl Change {
    pub fn label(self) -> String {
        match self {
            Self::Control => "control".into(),
            Self::Rename(role, naming) => {
                let role = format!("{role:?}").to_lowercase();
                let naming = format!("{naming:?}").to_lowercase();
                format!("rename-{role}-{naming}")
            }
            Self::FrameEarly => "frame-early".into(),
            Self::FrameLate => "frame-late".into(),
            Self::QueryCase => "query-case".into(),
            Self::Swap(n) => format!("swap-{n:02}"),
            Self::SecondBinding(n) => format!("second-binding-{n:02}"),
            Self::SecondSession(n) => format!("second-session-{n:02}"),
            Self::BindOrder => "bind-order".into(),
            Self::FindOrder => "find-order".into(),
            Self::Deadlines => "deadlines".into(),
            Self::FrameBound => "frame-bound".into(),
            Self::TwinEarly => "twin-early".into(),
            Self::TwinLate => "twin-late".into(),
            Self::TwinAhead => "twin-ahead".into(),
            Self::QuerySpaces => "query-spaces".into(),
            Self::QueryRepeat => "query-repeat".into(),
            Self::QueryWords => "query-words".into(),
            Self::TextCase => "text-case".into(),
            Self::StutterSame => "stutter-same".into(),
            Self::StutterEqual => "stutter-equal".into(),
            Self::Rebind(n) => format!("rebind-{n:02}"),
            Self::Restart(n) => format!("restart-{n:02}"),
        }
    }
}

/// The source names that are no alias: the contract's two and the two of this crate's scripted provider.
const NAMED_SOURCES: [&str; 4] = ["memory", "host_records", "derived", "cautioned"];

fn key_name(key: &mut KeyRef, apply: &mut dyn FnMut(&mut String)) {
    match key {
        KeyRef::First(name) | KeyRef::Latest(name) | KeyRef::Ahead(name) => apply(name),
        KeyRef::Unwritten => {}
    }
}

fn each(names: &mut [String], apply: &mut dyn FnMut(&mut String)) {
    names.iter_mut().for_each(apply);
}

fn keys<V>(map: &mut BTreeMap<String, V>, apply: &mut dyn FnMut(&mut String)) {
    let renamed = std::mem::take(map).into_iter().map(|(mut name, value)| {
        apply(&mut name);
        (name, value)
    });
    *map = renamed.collect();
}
