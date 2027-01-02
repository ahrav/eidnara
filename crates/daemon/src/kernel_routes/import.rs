//! `kernel.project.import`: one order of an operator's import of a file that an export wrote. The daemon compares the
//! order's lines with what the bound project holds, and stores each line that is missing there as one commit, under the
//! name that the order's map gives the line's author.
//!
//! `docs/host-wire-protocol.md` states the method in Section 7.26.

use std::collections::HashSet;

use kernel::KernelError;
use portable_gateway::{Applied, ImportOrder, Unlike};
use serde_json::{Value, json};

use super::commit::{MAX_OPERATOR_ID_BYTES, commit_ordered};
use super::{
    InvalidReason, KernelOutcome, READ_BUDGET_HORIZON, kernel_response, parse_request_body,
    state_only, write_unit,
};
use crate::HandlerCore;
use crate::dispatch::PreparedOutcome;
use crate::request_budget::RequestBudget;
use crate::transform_unit::PassEntry;

const METHOD: &str = "kernel.project.import";

/// The most bytes of a person's name, as of a Bind's `identity.principal`, which takes no NUL either.
const NAME_BYTES: usize = 256;

impl HandlerCore {
    /// An order is an operator's, as an erase of the project is: it names the root in its resolved form, and a route whose
    /// memory is off takes it as it takes a commit. Its route names no principal, so the order's map alone names a person.
    /// The comparison and each commit are steps of their own: a write of another route between two of them is met as a
    /// commit of this route meets it.
    pub(crate) async fn handle_kernel_project_import(
        &self,
        entry: &PassEntry<'_>,
        request: Value,
    ) -> PreparedOutcome {
        let named = request["project_root"].clone();
        let session = request["session_id"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let invalid = |reason| state_only(KernelOutcome::invalid(reason));
        let binding = match self.checked_binding(entry.route, &request, METHOD) {
            Ok(binding) => binding,
            Err(outcome) => return outcome,
        };
        if !(binding.memory_on() || binding.is_observational()) {
            return invalid(InvalidReason::AdmissionPolicy);
        }
        let scope = match self.scope_of(entry.route, binding) {
            Ok(scope) => scope,
            Err(outcome) => return outcome,
        };
        let order: ImportOrder = match parse_request_body(request, METHOD) {
            Ok(order) => order,
            Err(outcome) => return outcome,
        };
        // As each commit of a line was: no write of a memory stands beside a transient result that waits for its answer.
        if self.transient_result_waits(entry.route).await {
            return invalid(InvalidReason::UnsupportedRetention);
        }
        let by = &order.operator_id;
        let is_operators = !by.trim().is_empty()
            && by.len() <= MAX_OPERATOR_ID_BYTES
            && kernel::is_clean_identity(by);
        // A route opens under a name in which the scan finds a secret, and its commit stores no row: the order takes none.
        let is_name = |name: &String| {
            (1..=NAME_BYTES).contains(&name.len())
                && !name.contains('\0')
                && kernel::is_clean_identity(name)
        };
        if scope.project.principal().is_some()
            || !is_operators
            || !order.people.values().all(is_name)
        {
            return invalid(InvalidReason::InvalidInput);
        }
        if scope.project.root().to_str() != named.as_str() {
            return invalid(InvalidReason::ProjectMismatch);
        }
        if scope.archived {
            let refused = Some(Unlike {
                reason: "archived".to_owned(),
                lines: Vec::new(),
            });
            let applied = Applied {
                refused,
                ..Applied::default()
            };
            return kernel_response(&KernelOutcome::Available, json!(applied));
        }
        let horizon = READ_BUDGET_HORIZON;
        let Ok(budget) = RequestBudget::derive(
            entry.runner.cancel_signal(),
            Some(horizon.as_secs() * 1_000),
            Some(horizon),
        ) else {
            return state_only(KernelOutcome::from(KernelError::Deadline));
        };
        let shared = budget.shared().clone();
        let write = write_unit(entry.runner, move || {
            let (store, project) = (&scope.store, &scope.project);
            let stands = |ids: &HashSet<&str>| {
                let read = |preview: &mut kernel::Preview<'_>| {
                    super::export::standing(preview, project, ids, shared.eval())
                };
                let read = store.preview_within_budget(shared.eval(), read);
                read.map(|(_, stands)| stands)
            };
            // The daemon's log names the operator with each commit.
            let commit = |writer: Option<&str>, mut members: Value| {
                members["intent"]["actor"] = json!(order.operator_id);
                let (project, by) = (
                    project.clone().read_by(writer),
                    (&*scope.harness, &*session),
                );
                commit_ordered(store, project, by, members, &shared)
            };
            match order.apply(stands, commit) {
                Ok(applied) => kernel_response(&KernelOutcome::Available, json!(applied)),
                Err(error) => state_only(KernelOutcome::from(error)),
            }
        });
        budget
            .shared()
            .bridge(write)
            .await
            .unwrap_or_else(state_only)
    }
}
