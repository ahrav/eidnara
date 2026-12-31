//! One variant of a case: the case with one change that the contract does not weigh.

use std::collections::HashMap;

use portable_conformance::{Case, PutStatement, Step, StoreState, WorkspaceStatement};

use super::names::visit;
use super::order::swapped;
use super::{Change, NAMED_SOURCES, Naming, Role};

/// The neighbour workspace's name, and the lineage of its record.
pub const FRAME: &str = "h392-frame";

/// The names of the role in the order of their first use.
fn distinct(case: &Case, role: Role) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    visit(&mut case.clone(), role, &mut |name| {
        if !seen.contains(name) {
            seen.push(name.clone());
        }
    });
    seen
}

/// The source names that a `reach` of the case maps.
fn aliases(case: &Case) -> Vec<&String> {
    let reaches = case.steps.iter().filter_map(|step| match step {
        Step::Reach(reach) => Some(&reach.sources),
        _ => None,
    });
    (reaches.flatten().map(|entry| &entry.source))
        .filter(|source| !NAMED_SOURCES.contains(&source.as_str()))
        .collect()
}

fn letter(role: Role) -> char {
    match role {
        Role::Workspace => 'w',
        Role::Memory => 'm',
        Role::Gateway => 'g',
        Role::Principal => 'p',
        Role::HostSession => 's',
        Role::Directory => 'd',
        Role::Call => 'c',
        Role::Alias => 'a',
        Role::WriteId => 'x',
    }
}

/// Whether the name has the form of a source name with room for the suffix: a renaming keeps a name's form, since the
/// contract weighs the form of an alias and not its bytes.
fn well_formed(name: &str) -> bool {
    let plain = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_';
    (1..=59).contains(&name.len()) && name.bytes().all(plain)
}

fn renamed(case: &Case, role: Role, naming: Naming) -> Option<Case> {
    let mut names = distinct(case, role);
    if role == Role::Alias {
        let mapped = aliases(case);
        names.retain(|name| mapped.contains(&name) && well_formed(name));
    }
    let count = names.len();
    let to = |(at, name): (usize, String)| {
        let new = match naming {
            Naming::Suffix if role == Role::Alias => format!("{name}_h392"),
            Naming::Suffix => format!("{name}-h392"),
            Naming::Reversed => format!("{}{:02}", letter(role), count - 1 - at),
            Naming::Nested => letter(role).to_string().repeat(at + 1),
        };
        (name, new)
    };
    let new: HashMap<String, String> = names.into_iter().enumerate().map(to).collect();
    let mut case = case.clone();
    visit(&mut case, role, &mut |name| {
        if let Some(new) = new.get(name.as_str()) {
            name.clone_from(new);
        }
    });
    (count > 0).then_some(case)
}

/// The case with a workspace that no step binds and one record in it: written ahead of every other record, or, `late`,
/// just ahead of the last Find, where the store stands there.
pub fn framed(case: &Case, late: bool) -> Option<Case> {
    let steps = &case.steps;
    let declared = |step: &Step| matches!(step, Step::Workspace(stated) if stated.name == FRAME);
    let setup = (steps.iter()).position(|step| !matches!(step, Step::Workspace(_)))?;
    let mut at = setup;
    if late {
        at = steps
            .iter()
            .rposition(|step| matches!(step, Step::Find(_)))?;
        let stands = steps[..at].iter().fold(true, |stands, step| match step {
            Step::Store(StoreState::Unavailable) => false,
            Step::Store(StoreState::Restarted) => true,
            _ => stands,
        });
        if !stands {
            return None;
        }
    }
    if steps.iter().any(declared) {
        return None;
    }
    let category = steps.iter().find_map(|step| match step {
        Step::Put(put) => Some(put.category.clone()),
        _ => None,
    });
    let put = Step::Put(PutStatement {
        memory: format!("{FRAME}-memory"),
        workspace: FRAME.into(),
        category: category.unwrap_or_else(|| "DECISION".into()),
        summary: "zqxv a neighbour's record".into(),
        rationale: "zqxv of a workspace that no step of the case binds".into(),
        writer: "assistant".into(),
        lineage: FRAME.into(),
        author: None,
        own: false,
    });
    let workspace = Step::Workspace(WorkspaceStatement {
        name: FRAME.into(),
        directory: None,
        existing_project: false,
        unresolved: false,
        without_repository: false,
    });
    let mut case = case.clone();
    case.steps.insert(at, put);
    case.steps.insert(setup, workspace);
    Some(case)
}

/// The case with the ASCII letters of each query in upper case, where that changes a query.
fn shouted(case: &Case) -> Option<Case> {
    let mut case = case.clone();
    let mut changed = false;
    for step in &mut case.steps {
        if let Step::Find(find) = step {
            let upper = find.query.to_ascii_uppercase();
            changed |= upper != find.query;
            find.query = upper;
        }
    }
    changed.then_some(case)
}

/// The variant of the case under this change, or none where the change finds nothing in the case to change.
pub fn variant(case: &Case, change: Change) -> Option<Case> {
    match change {
        Change::Control => {
            let text = serde_json::to_string_pretty(case).expect("a case encodes");
            Some(serde_json::from_str(&text).expect("a case decodes"))
        }
        Change::Rename(role, naming) => renamed(case, role, naming),
        Change::FrameEarly => framed(case, false),
        Change::FrameLate => framed(case, true),
        Change::QueryCase => shouted(case),
        Change::Swap(nth) => swapped(case, nth),
        Change::SecondBinding(nth) => super::second::second_binding(case, nth, false),
        Change::SecondSession(nth) => super::second::second_binding(case, nth, true),
        Change::BindOrder => super::more::bind_order(case),
        Change::FindOrder => super::more::find_order(case),
        Change::Deadlines => super::more::longest_deadlines(case),
        Change::FrameBound => super::more::neighbour_bound(case),
        Change::TwinEarly => super::more::twin(case, super::more::TwinAt::Behind),
        Change::TwinAhead => super::more::twin(case, super::more::TwinAt::Ahead),
        Change::TwinLate => super::more::twin(case, super::more::TwinAt::Late),
        Change::QuerySpaces => super::text::query_spaces(case),
        Change::QueryRepeat => super::text::query_repeat(case),
        Change::QueryWords => super::text::query_words(case),
        Change::TextCase => super::text::text_case(case),
        Change::StutterSame => super::again::stuttered(case, false),
        Change::StutterEqual => super::again::stuttered(case, true),
        Change::Rebind(nth) => super::noop::rebound(case, nth),
        Change::Restart(nth) => super::noop::restarted(case, nth),
    }
}
