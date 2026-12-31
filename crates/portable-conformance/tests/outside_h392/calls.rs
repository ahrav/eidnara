//! The names that the calls behind a Bind hold: `reach`, `end`, `write`, `capture`, Find, Read and the close.

use portable_conformance::{Step, WriteCallForm, WriteStep};

use super::names::{find_expect, gateways, read_expect, write_expect};
use super::{Role, each, key_name};

/// Hands each name of the role in this step to `apply`. A statement and a Bind are the caller's.
pub fn visit(step: &mut Step, role: Role, apply: &mut dyn FnMut(&mut String)) {
    match step {
        Step::Reach(reach) => {
            gateways(&mut reach.gateway, Some(&mut reach.handle_of), role, apply);
            for entry in &mut reach.sources {
                match role {
                    Role::Alias => apply(&mut entry.source),
                    Role::Workspace => apply(&mut entry.workspace),
                    _ => {}
                }
            }
        }
        Step::End(end) => {
            gateways(&mut end.gateway, Some(&mut end.handle_of), role, apply);
            if role == Role::Alias {
                end.source.iter_mut().for_each(apply);
            }
        }
        Step::Write(WriteStep::Call(write)) => {
            gateways(&mut write.gateway, Some(&mut write.handle_of), role, apply);
            match role {
                Role::Alias => apply(&mut write.source),
                Role::WriteId => apply(&mut write.write_id),
                Role::Call => write.name.iter_mut().for_each(&mut *apply),
                Role::Memory => match &mut write.form {
                    WriteCallForm::Correct { key, .. } | WriteCallForm::Retire { key } => {
                        key_name(key, apply);
                    }
                    WriteCallForm::Put(_) => {}
                },
                _ => {}
            }
            write_expect(&mut write.expect, role, apply);
        }
        Step::Write(WriteStep::Again(again)) => {
            gateways(&mut again.gateway, None, role, apply);
            if role == Role::Call {
                apply(&mut again.again);
            }
            write_expect(&mut again.expect, role, apply);
        }
        Step::Capture(capture) => {
            gateways(
                &mut capture.gateway,
                Some(&mut capture.handle_of),
                role,
                apply,
            );
        }
        Step::Find(find) => {
            gateways(&mut find.gateway, Some(&mut find.handle_of), role, apply);
            match role {
                Role::Alias => each(&mut find.sources, apply),
                Role::Call => find.name.iter_mut().for_each(&mut *apply),
                _ => {}
            }
            find_expect(&mut find.expect, role, apply);
        }
        Step::Read(read) => {
            gateways(&mut read.gateway, Some(&mut read.handle_of), role, apply);
            match role {
                Role::Alias => apply(&mut read.source),
                Role::Call => read.name.iter_mut().for_each(&mut *apply),
                Role::Memory => key_name(&mut read.key, apply),
                _ => {}
            }
            read_expect(&mut read.expect, role, apply);
        }
        Step::Close(close) => gateways(&mut close.gateway, None, role, apply),
        _ => {}
    }
}
