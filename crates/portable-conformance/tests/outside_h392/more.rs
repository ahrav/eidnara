//! Four more changes that the contract does not weigh: the order of a Bind's lists, the order of a Find's sources under
//! version 1, a longer deadline, and a neighbour workspace whose own gateway is bound and finds while the case runs.

use portable_conformance::{
    BindCall, BindExpect, Case, CloseCall, FindCall, FindExpect, PutStatement, Step, StoreState,
    WorkspaceStatement,
};
use portable_contract::DEADLINE_MS;

use super::variant::{FRAME, framed};

/// The case with the `sources` and the `operations` of each Bind in the opposite order: both list what the host allows.
pub fn bind_order(case: &Case) -> Option<Case> {
    let mut case = case.clone();
    let mut changed = false;
    for step in &mut case.steps {
        if let Step::Bind(bind) = step {
            changed |= bind.sources.len() > 1 || bind.operations.len() > 1;
            bind.sources.reverse();
            bind.operations.reverse();
        }
    }
    changed.then_some(case)
}

/// The case with the sources of each Find, and the reports it expects, in the opposite order, where every Bind of the
/// case offers version 1 alone: version 2 breaks a tie of two results by the order of the Find's sources, version 1 by
/// no rule.
pub fn find_order(case: &Case) -> Option<Case> {
    let of_version_1 = |step: &Step| !matches!(step, Step::Bind(bind) if bind.versions != [1]);
    let mut case = case.clone();
    let mut changed = false;
    for step in &mut case.steps {
        if let Step::Find(find) = step {
            changed |= find.sources.len() > 1;
            find.sources.reverse();
            find.expect.sources.iter_mut().for_each(|it| it.reverse());
        }
    }
    (changed && case.steps.iter().all(of_version_1)).then_some(case)
}

/// The case with each deadline that lies within the contract's bounds at the longest of them.
pub fn longest_deadlines(case: &Case) -> Option<Case> {
    let (least, most) = DEADLINE_MS;
    let mut case = case.clone();
    let mut changed = false;
    let mut lengthen = |deadline_ms: &mut u32| {
        if (least..most).contains(deadline_ms) {
            *deadline_ms = most;
            changed = true;
        }
    };
    for step in &mut case.steps {
        match step {
            Step::Find(find) => lengthen(&mut find.deadline_ms),
            Step::Read(read) => lengthen(&mut read.deadline_ms),
            _ => {}
        }
    }
    changed.then_some(case)
}

/// The case with the neighbour workspace of `framed`, and a gateway of the neighbour's own that is bound behind the
/// case's first bound Bind, finds the neighbour's record once, and is closed behind the case's last step.
pub fn neighbour_bound(case: &Case) -> Option<Case> {
    let mut case = framed(case, false)?;
    let bound = |step: &Step| matches!(step, Step::Bind(bind) if matches!(bind.expect, BindExpect::Bound { .. }));
    let first = case.steps.iter().position(bound)?;
    let Step::Bind(first_bind) = &case.steps[first] else {
        return None;
    };
    let gateway = format!("{FRAME}-gateway");
    let bind = Step::Bind(BindCall {
        gateway: gateway.clone(),
        workspace: FRAME.into(),
        principal: "h392-neighbour".into(),
        host_session: "h392-session".into(),
        versions: first_bind.versions.clone(),
        sources: vec!["memory".into()],
        operations: vec!["find".into(), "read".into()],
        extra: serde_json::Map::new(),
        expect: serde_json::from_str(r#"{"bound": {}}"#).expect("a bound Bind"),
    });
    let find = Step::Find(FindCall {
        gateway: gateway.clone(),
        query: "zqxv".into(),
        sources: vec!["memory".into()],
        limit: 5,
        deadline_ms: 1000,
        candidates: None,
        handle_of: None,
        extra: serde_json::Map::new(),
        name: None,
        expect: FindExpect {
            count: Some(1),
            includes: vec![format!("{FRAME}-memory")],
            ..FindExpect::default()
        },
    });
    case.steps.splice(first + 1..first + 1, [bind, find]);
    case.steps.push(Step::Close(CloseCall { gateway }));
    Some(case)
}

/// Where a neighbour's twin of a record of the case is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TwinAt {
    /// Just ahead of the case's first put, which it copies: the neighbour's is the earlier of the two.
    Ahead,
    /// Right behind the case's first put.
    Behind,
    /// Just ahead of the case's last Find, as a copy of the last put ahead of it, where the store stands there.
    Late,
}

/// The case with the neighbour workspace and one record in it that holds the category, the texts, the writer and the
/// lineage of a record of the case.
pub fn twin(case: &Case, place: TwinAt) -> Option<Case> {
    let steps = &case.steps;
    let setup = (steps.iter()).position(|step| !matches!(step, Step::Workspace(_)))?;
    let put = |step: &Step| match step {
        Step::Put(put) => Some(put.clone()),
        _ => None,
    };
    let (at, copied) = if place == TwinAt::Late {
        let at = steps
            .iter()
            .rposition(|step| matches!(step, Step::Find(_)))?;
        let stands = steps[..at].iter().fold(true, |stands, step| match step {
            Step::Store(StoreState::Unavailable) => false,
            Step::Store(StoreState::Restarted) => true,
            _ => stands,
        });
        (
            at,
            steps[..at].iter().rev().find_map(put).filter(|_| stands)?,
        )
    } else {
        let first = steps.iter().position(|step| put(step).is_some())?;
        (
            first + usize::from(place == TwinAt::Behind),
            put(&steps[first])?,
        )
    };
    let declared = |step: &Step| matches!(step, Step::Workspace(stated) if stated.name == FRAME);
    if steps.iter().any(declared) {
        return None;
    }
    let workspace = Step::Workspace(WorkspaceStatement {
        name: FRAME.into(),
        directory: None,
        existing_project: false,
        unresolved: false,
        without_repository: false,
    });
    let twin = Step::Put(PutStatement {
        memory: format!("{FRAME}-memory"),
        workspace: FRAME.into(),
        author: None,
        own: false,
        ..copied
    });
    let mut case = case.clone();
    case.steps.insert(at, twin);
    case.steps.insert(setup, workspace);
    Some(case)
}
