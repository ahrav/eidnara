//! `kernel.project.export`: every revision of the memories that the route reads and a hand-over to another data root carries,
//! in one page, and how many of its records it leaves out, by the reason. `kernel.project.export_page` answers the same
//! in pages of one state, and `host.project.export_page` such pages of every person's memories too, on no route.
//!
//! `docs/host-wire-protocol.md` states the three, what a record is and each reason in Sections 7.23, 7.25 and 7.26.

use std::collections::{BTreeMap, HashMap};
use std::pin::Pin;

use host_runtime::{BlockingWorkFailed, CancelSignal, ProjectPage};
use kernel::applicability::EvalBudget;
use kernel::{
    ACCEPTED_OBJECT_ID_PREFIX, Dimension, Disposition, Envelope, KernelError, ProjectRevision,
    ProjectScope, ProjectScopes, Sensitivity, Surface, SurfaceVisibility, is_clean_identity,
};
use portable_gateway::{EXPORT_BOUNDS, LeftOut, Revision, RevisionState};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use super::commit::derive_classes;
use super::project::principal_term;
use super::read::{MAX_READ_ROW_BYTES, MAX_READ_ROWS, shown_texts};
use super::{InvalidReason, KernelOutcome, STORE_JOBS, kernel_response, read_unit, state_only};
use crate::HandlerCore;
use crate::attestation_verifier::attest::Identity;
use crate::canonical_memory::MEMORY_DOMAIN_ID;
use crate::dispatch::{PreparedOutcome, measure_serialize};
use crate::memory_capture::is_failure_lineage;
use crate::transform_unit::{PassEntry, UnitOutcome, UnitRunner};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ExportRequest {}

// The operator's line for a page that does not fit names the bounds.
const _: () =
    assert!(EXPORT_BOUNDS[0] == MAX_READ_ROWS && EXPORT_BOUNDS[1] << 20 == MAX_READ_ROW_BYTES);

/// The body of `kernel.project.export_page`: the object id of the carried row behind which the page begins and the
/// `snapshot` of the answer that held it, or two empty strings for the first page.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PageRequest {
    after: String,
    snapshot: String,
}

/// The count that a record which is left out goes to.
type Reason = fn(&mut LeftOut) -> &mut u64;

/// The places in `revisions` of each record's rows, oldest first. A row goes behind the one that the commit which created
/// it replaced, where that is one alone, as `kernel.chain` steps back; a merge starts a record. `revisions` are in the
/// order of their commits, and a store holds no row that the commit which created it replaced, so the row behind stands
/// ahead.
fn records(revisions: &[ProjectRevision]) -> Vec<Vec<usize>> {
    let ids = revisions.iter().map(|row| row.object.object_id.as_str());
    let places: HashMap<&str, usize> = ids.enumerate().map(|(at, id)| (id, at)).collect();
    let mut replaced = vec![Vec::new(); revisions.len()];
    for (at, row) in revisions.iter().enumerate() {
        let successor = row.object.superseded_by.as_deref();
        if let Some(&next) = successor.and_then(|id| places.get(id))
            && row.object.invalidated_commit_seq == Some(revisions[next].object.created_commit_seq)
        {
            replaced[next].push(at);
        }
    }
    let mut records: Vec<Vec<usize>> = Vec::new();
    let mut record_of: Vec<usize> = Vec::with_capacity(revisions.len());
    for (at, replaced) in replaced.iter().enumerate() {
        let record = match replaced[..] {
            [before] => record_of[before],
            _ => {
                records.push(Vec::new());
                records.len() - 1
            }
        };
        records[record].push(at);
        record_of.push(record);
    }
    records
}

/// Whether a route's `kernel.commit` takes no row like `row`, for its source kind, its lineage or the id of an acceptance.
fn is_daemon_written(row: &ProjectRevision) -> bool {
    let object = &row.object;
    derive_classes(&object.source_kind).is_none()
        || object.object_id.starts_with(ACCEPTED_OBJECT_ID_PREFIX)
        || is_failure_lineage(&object.source_id)
}

/// The class that a read serves each revision of `record` at, oldest first, or why the record is left out. An admission or
/// evidence that was reclassified can hold the class above the row's own. A record is hidden whole by a revision of the
/// class `secret`, by one that no read ever served, and by an id in which the running build's scan finds a secret, since a
/// line holds its ids as they are stored.
fn judge(
    envelope: &Envelope<'_>,
    record: &[&ProjectRevision],
) -> Result<Result<Vec<Sensitivity>, Reason>, KernelError> {
    let last = &record[record.len() - 1].object;
    if record.iter().any(|row| row.erased) {
        return Ok(Err(|out| &mut out.erased));
    }
    if last.superseded_by.is_some() {
        return Ok(Err(|out| &mut out.joined));
    }
    if record.iter().any(|row| is_daemon_written(row)) {
        return Ok(Err(|out| &mut out.daemon_written));
    }
    let mut classes = Vec::with_capacity(record.len());
    let mut is_last_hidden = true;
    for ProjectRevision {
        object,
        decision_id,
        ..
    } in record
    {
        let ids = [&object.object_id, decision_id, &object.source_id];
        let is_clean = ids.into_iter().all(|id| is_clean_identity(id));
        let served = envelope.last_served_row(object)?;
        let Some(served) = served.filter(|_| is_clean) else {
            return Ok(Err(|out| &mut out.hidden));
        };
        is_last_hidden = served.visibility(Surface::ExplicitSearch) == SurfaceVisibility::Hidden;
        classes.push(served.object.sensitivity);
    }
    if is_last_hidden || classes.contains(&Sensitivity::Secret) {
        return Ok(Err(|out| &mut out.hidden));
    }
    // An admission of an earlier policy revision reads as a dispute, as the caution of `kernel.chain` does.
    let disposition = match envelope.subject_admission(&last.object_id) {
        Ok(own) => own.map(|(own, _)| own.disposition),
        Err(KernelError::AdmissionPolicy) => Some(Disposition::Disputed),
        Err(error) => return Err(error),
    };
    Ok(match disposition {
        Some(Disposition::Active | Disposition::Superseded) => Ok(classes),
        Some(Disposition::Disputed) => Err(|out| &mut out.disputed),
        Some(Disposition::Stale) => Err(|out| &mut out.stale),
        Some(Disposition::Rejected | Disposition::Contradicted | Disposition::Quarantined)
        | None => Err(|out| &mut out.hidden),
    })
}

/// The `entity` term of the scope `scope_id`, `None` for the project's own. A scope with a term of another kind is none
/// that the daemon writes, and its rows would be handed over as if everyone of the project read them.
fn own_term(envelope: &Envelope<'_>, scope_id: &str) -> Result<Option<String>, KernelError> {
    let terms = envelope.scope_terms(scope_id)?;
    let mut own = None;
    for term in terms.ok_or(KernelError::NotFound)? {
        let is = |dimension: Dimension| term.dimension == dimension.as_str();
        match term.exact_value {
            Some(_) if is(Dimension::Project) => {}
            Some(value) if is(Dimension::Entity) && own.is_none() => own = Some(value),
            _ => return Err(KernelError::CorruptCanonicalRow),
        }
    }
    Ok(own)
}

/// The members of an answer of the records under `scopes`. With no `page` it is the whole answer of
/// `kernel.project.export`: the carried revisions in the order of their commits, each text as a page of `kernel.read`
/// serves it, and the count of the records left out; or `over`, the bound of a page that the revisions pass. With
/// `page` it is the first page, or the one that `after` and `snapshot` name: the revisions up to the bounds of such a
/// page, `next`, the count, `archive` and `snapshot`, a digest of all that was judged. Every page judges all of them,
/// and [`KernelError::Conflict`] refuses one of another `snapshot`. No text of a record that is left out is read, and
/// none behind the bound. `budget` is asked ahead of each text, which can take a scan for secrets.
fn carried(
    envelope: &Envelope<'_>,
    scopes: ProjectScopes<'_>,
    budget: &EvalBudget,
    page: Option<(String, String)>,
    archive: &Value,
) -> Result<Value, KernelError> {
    let whole = page.is_none();
    let mut revisions = envelope.project_revisions(scopes, MEMORY_DOMAIN_ID)?;
    // The verifier's attestation of a memory is a copy of its summary and no record.
    revisions.retain(|row| Identity::of_attestation(&row.object.object_id).is_none());
    let mut left_out = LeftOut::default();
    // By the place in `revisions`: the class, and the place of the revision before it.
    let mut chosen = BTreeMap::new();
    for record in records(&revisions) {
        let rows: Vec<&ProjectRevision> = record.iter().map(|&at| &revisions[at]).collect();
        match judge(envelope, &rows)? {
            Ok(classes) => {
                for (nth, class) in classes.into_iter().enumerate() {
                    let before = nth.checked_sub(1).map(|before| record[before]);
                    chosen.insert(record[nth], (class, before));
                }
                if whole && chosen.len() > MAX_READ_ROWS {
                    return Ok(json!({"over": "rows", "archive": archive}));
                }
            }
            Err(reason) => *reason(&mut left_out) += 1,
        }
    }
    // The state is the project's own: the store's tip and the numbers of its commits move with every project's writes.
    let mut judged = Sha256::new();
    for (&at, &(class, before)) in &chosen {
        let (row, class) = (&revisions[at].object, class.as_str());
        let ended = (row.invalidated_commit_seq.is_some(), &row.superseded_by);
        let before = before.map(|before| &revisions[before].object.object_id);
        let row = serde_json::to_vec(&(&row.object_id, ended, class, before));
        judged.update(row.map_err(|_| KernelError::Fault)?);
    }
    let counted = serde_json::to_vec(&(&left_out, archive));
    judged.update(counted.map_err(|_| KernelError::Fault)?);
    let snapshot = format!("{:x}", judged.finalize());
    let first = match page.filter(|(_, asked)| !asked.is_empty()) {
        Some((_, asked)) if asked != snapshot => return Err(KernelError::Conflict),
        Some((after, _)) => {
            let is_after = |at: &&usize| revisions[**at].object.object_id == after;
            chosen.keys().find(is_after).ok_or(KernelError::NotFound)? + 1
        }
        None => 0,
    };
    let mut rows: Vec<Revision> = Vec::new();
    // Each row brings a comma or a bracket along, and the first both brackets.
    let (mut bytes, mut is_cut) = (1, false);
    let mut rest = chosen.range(first..);
    for (&at, &(class, before)) in rest.by_ref().take(MAX_READ_ROWS) {
        if budget.is_exhausted() {
            return Err(KernelError::Deadline);
        }
        let ProjectRevision {
            object,
            decision_id,
            scope_id,
            ..
        } = revisions[at].clone();
        let content = envelope.decision_content(&object.object_id)?;
        let (category, [summary, rationale], author) =
            shown_texts(&content).ok_or(KernelError::CorruptCanonicalRow)?;
        let row = Revision {
            object_id: object.object_id,
            decision_id,
            replaces: before.map(|before| revisions[before].object.object_id.clone()),
            revision: object.source_revision,
            lineage: object.source_id,
            source_kind: object.source_kind,
            category,
            sensitivity: class.as_str().to_owned(),
            summary,
            rationale,
            state: match (object.invalidated_commit_seq, object.superseded_by) {
                (None, _) => RevisionState::Live,
                (_, Some(_)) => RevisionState::Corrected,
                (_, None) => RevisionState::Retired,
            },
            own: own_term(envelope, &scope_id)?,
            author: author.map(|name| principal_term(&name)),
        };
        // Today's method fails on a row that cannot be measured. On a page such a row stands first on one whose encoding
        // fails, and any other first row is served alone.
        bytes += 1 + match measure_serialize(&row) {
            Err(_) if whole => return Err(KernelError::Fault),
            weight => weight.unwrap_or(MAX_READ_ROW_BYTES),
        };
        is_cut = bytes > MAX_READ_ROW_BYTES && (whole || !rows.is_empty());
        if is_cut {
            break;
        }
        rows.push(row);
        // A page that is full asks for no further text.
        if !whole && bytes >= MAX_READ_ROW_BYTES {
            break;
        }
    }
    let goes_on = is_cut || rest.next().is_some();
    if whole {
        return Ok(match goes_on {
            true => json!({"over": "bytes", "archive": archive}),
            false => json!({"rows": rows, "left_out": left_out, "archive": archive}),
        });
    }
    let mut answer = json!({"left_out": left_out, "archive": archive, "snapshot": snapshot});
    if goes_on {
        answer["next"] = json!(rows[rows.len() - 1].object_id);
    }
    answer["rows"] = json!(rows);
    Ok(answer)
}

impl HandlerCore {
    /// It asks nothing of the memory switch, since an archive turns it off, nor of the project's state, which it answers.
    /// `paged` says that the method is `kernel.project.export_page`.
    pub(crate) async fn handle_kernel_project_export(
        &self,
        entry: &PassEntry<'_>,
        request: Value,
        paged: bool,
    ) -> PreparedOutcome {
        let named = request["project_root"].clone();
        let (scope, page) = if paged {
            match self.kernel_request(entry.route, request, "kernel.project.export_page") {
                Ok((scope, PageRequest { after, snapshot })) => (scope, Some((after, snapshot))),
                Err(outcome) => return outcome,
            }
        } else {
            match self.kernel_request(entry.route, request, "kernel.project.export") {
                Ok((scope, ExportRequest {})) => (scope, None),
                Err(outcome) => return outcome,
            }
        };
        if (page.as_ref()).is_some_and(|(after, of)| after.is_empty() != of.is_empty()) {
            return crate::invalid_params_error("`after` and `snapshot` are empty together");
        }
        // As for `kernel.project.show`: the caller says whose memories the file holds by the root that it named.
        if scope.project.root().to_str() != named.as_str() {
            return state_only(KernelOutcome::invalid(InvalidReason::ProjectMismatch));
        }
        read_unit(entry.runner, move |budget| {
            let scopes = scope.project.scopes_read();
            let read = scope.store.preview_within_budget(budget, |preview| {
                let archive = super::archive::state_in(preview, scope.project.digest())?;
                carried(preview, ProjectScopes::Of(&scopes), budget, page, &archive)
            });
            answered(read.map(|(_, answer)| answer))
        })
        .await
    }

    /// The answer to `host.project.export_page`: the page of `kernel.project.export_page`, over the records of the
    /// project that every person keeps for herself too. `None` where it has no encoding.
    pub(crate) async fn whole_export_page(
        &self,
        page: ProjectPage,
        cancel: CancelSignal,
    ) -> Option<Vec<u8>> {
        let outcome = match self.kernel.kernel_store() {
            Err(state) => state_only(state),
            Ok(store) => {
                let read = move |budget: &EvalBudget| {
                    let asked = Some((page.after, page.snapshot));
                    let read = ProjectScope::new(&page.project).and_then(|project| {
                        store.preview_within_budget(budget, |preview| {
                            let archive = super::archive::state_in(preview, &page.project)?;
                            carried(
                                preview,
                                ProjectScopes::All(&project),
                                budget,
                                asked,
                                &archive,
                            )
                        })
                    });
                    answered(read.map(|(_, answer)| answer))
                };
                read_unit(&OfNoRoute(cancel), read).await
            }
        };
        let PreparedOutcome::Response(output) = outcome else {
            return None;
        };
        let mut body = Vec::new();
        output.measure().ok()?.write_to(&mut body).ok()?;
        Some(body)
    }
}

fn answered(read: Result<Value, KernelError>) -> PreparedOutcome {
    match read {
        Ok(answer) => kernel_response(&KernelOutcome::Available, answer),
        Err(error) => state_only(KernelOutcome::from(error)),
    }
}

/// The runner of a read that stands on no route: its unit is a job of the store's, for which a stop of the daemon
/// waits.
struct OfNoRoute(CancelSignal);

impl UnitRunner for OfNoRoute {
    fn run_unit(
        &self,
        work: Box<dyn FnOnce() -> UnitOutcome + Send>,
    ) -> Pin<Box<dyn Future<Output = Result<UnitOutcome, BlockingWorkFailed>> + Send + 'static>>
    {
        let unit = STORE_JOBS.spawn_blocking(move || host_runtime::redact_panics(work));
        Box::pin(async move { unit.await.map_err(|_| BlockingWorkFailed::Panicked) })
    }

    fn cancel_signal(&self) -> CancelSignal {
        self.0.clone()
    }
}
