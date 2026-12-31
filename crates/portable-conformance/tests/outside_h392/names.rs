//! Every place of a case that holds a name of one role.

use portable_conformance::{BindExpect, Case, FindExpect, ReadExpect, Step, WriteExpect};

use super::{Role, each, keys};

pub(super) fn find_expect(expect: &mut FindExpect, role: Role, apply: &mut dyn FnMut(&mut String)) {
    match role {
        Role::Memory => {
            each(&mut expect.includes, apply);
            each(&mut expect.excludes, apply);
            each(&mut expect.all_or_none, apply);
            keys(&mut expect.labels, apply);
            for (first, second) in &mut expect.before {
                apply(first);
                apply(second);
            }
        }
        Role::Alias => {
            for report in expect.sources.iter_mut().flatten() {
                apply(&mut report.source);
            }
        }
        Role::Call => {
            expect.equal_to.iter_mut().for_each(&mut *apply);
            expect.prefix_of.iter_mut().for_each(&mut *apply);
        }
        _ => {}
    }
}

pub(super) fn read_expect(expect: &mut ReadExpect, role: Role, apply: &mut dyn FnMut(&mut String)) {
    match role {
        Role::Memory => expect.memory.iter_mut().for_each(apply),
        Role::Call => expect.equal_to.iter_mut().for_each(apply),
        _ => {}
    }
}

pub(super) fn write_expect(
    expect: &mut WriteExpect,
    role: Role,
    apply: &mut dyn FnMut(&mut String),
) {
    match (expect, role) {
        (WriteExpect::Written { memory } | WriteExpect::Changed { memory }, Role::Memory) => {
            apply(memory);
        }
        (WriteExpect::Missing { equal_to }, Role::Call) => equal_to.iter_mut().for_each(apply),
        _ => {}
    }
}

/// The gateway of a call and the gateway whose handle it sends, for the role of gateways.
pub(super) fn gateways(
    gateway: &mut String,
    handle_of: Option<&mut Option<String>>,
    role: Role,
    apply: &mut dyn FnMut(&mut String),
) {
    if role == Role::Gateway {
        apply(gateway);
        handle_of.into_iter().flatten().for_each(apply);
    }
}

/// Hands each name of the role to `apply`, in the order of the steps.
pub fn visit(case: &mut Case, role: Role, apply: &mut dyn FnMut(&mut String)) {
    for step in &mut case.steps {
        match step {
            Step::Workspace(stated) => match role {
                Role::Workspace => apply(&mut stated.name),
                Role::Directory => stated.directory.iter_mut().for_each(&mut *apply),
                _ => {}
            },
            Step::Put(put) => match role {
                Role::Memory => apply(&mut put.memory),
                Role::Workspace => apply(&mut put.workspace),
                Role::Principal => put.author.iter_mut().for_each(&mut *apply),
                _ => {}
            },
            Step::Correct(stated) if role == Role::Memory => apply(&mut stated.memory),
            Step::Retire(stated) if role == Role::Memory => apply(&mut stated.memory),
            Step::Erase(stated) if role == Role::Memory => apply(&mut stated.memory),
            Step::Caution(stated) if role == Role::Memory => apply(&mut stated.memory),
            Step::Hide(stated) if role == Role::Memory => apply(&mut stated.memory),
            Step::Delete(stated) if role == Role::Workspace => apply(&mut stated.workspace),
            Step::Bind(bind) => {
                gateways(&mut bind.gateway, None, role, apply);
                match role {
                    Role::Workspace => apply(&mut bind.workspace),
                    Role::Principal => apply(&mut bind.principal),
                    Role::HostSession => apply(&mut bind.host_session),
                    Role::Alias => {
                        each(&mut bind.sources, apply);
                        if let BindExpect::Bound { retention, .. } = &mut bind.expect {
                            keys(retention, apply);
                        }
                    }
                    _ => {}
                }
            }
            other => super::calls::visit(other, role, apply),
        }
    }
}
