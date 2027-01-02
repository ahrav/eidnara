//! `kernel.tool_output.search`: the search by words over what tools printed, which source capture stored of the bound project.
//!
//! It reads the live `raw_tool_spans` of the Kernel store and keeps no index and no copy of them.
//! `docs/host-wire-protocol.md` states the method and its answer in Section 7.25.

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashSet};
use std::num::NonZeroUsize;

use kernel::applicability::EvalBudget;
use kernel::source_identity::OccurrenceClass;
use kernel::{
    ArtifactDestination, ArtifactEligibility, ArtifactError, ArtifactErrorKind, ArtifactHandle,
    EgressCandidate, KernelError, KernelStore, LiveDescriptor, Sensitivity, SurfaceVisibility,
    ToolOutcome, ToolStatus, reads_within,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{
    InvalidReason, KernelOutcome, ProjectBinding, blocking, kernel_response, parse_request_body,
    read_unit, state_only,
};
use crate::HandlerCore;
use crate::dispatch::PreparedOutcome;
use crate::git_reconcile::identity_field;
use crate::harness_sources::{HARNESS_CAPTURE_RETENTION_MS, Harness};
use crate::memory_tool::{Question, Tally};
use crate::parallel_map::map_with;
use crate::served_text::{served, served_or_none};
use crate::transform_unit::PassEntry;
use crate::transient::TransientTools;

/// The results that one search looks through, and their bytes, the newest first.
const MAX_RESULTS: usize = 4_096;
const MAX_TEXT_BYTES: u64 = 16 * 1024 * 1024;
const MAX_HITS: usize = 3;
/// Three pieces of a log fit into the tokens that the plugins give this part of an answer.
const PIECE_BYTES: usize = 900;
/// The observations of the project that one snapshot looks at. Between two snapshots others get the reader.
const PAGE_ROWS: NonZeroUsize = NonZeroUsize::new(2_048).unwrap();
/// The results read at a time, in lanes. The lanes are those of a pass, which gets its turn behind so many.
const BATCH: usize = 128;
/// The plugins' tools whose answers show stored text again: a find of this search would stand as a newer one, and a memory
/// that was erased would come back from an old answer.
const OWN_TOOLS: [&str; 3] = ["eidnara_search", "eidnara_memory", "eidnara_note"];
/// The tool of Pi that runs a script, which can call any other.
const SCRIPT_TOOL: &str = "codemode";
/// The domain that source capture publishes into.
const CAPTURE_DOMAIN: &str = "harness-capture";
/// The model that asks gets what is found.
const TO: ArtifactDestination = ArtifactDestination::ConfiguredModel;
pub(crate) const OPERATION: &str = "kernel.tool_output.search";
/// As for a search by words of the summaries.
const MAX_QUERY_BYTES: usize = 4_096;

/// One stored result of a tool.
struct Printed {
    object_id: String,
    at_ms: i64,
    session_id: String,
    outcome: ToolOutcome,
    byte_length: u64,
    handle: ArtifactHandle,
    /// Whether a script of Pi's printed it.
    is_script: bool,
}

impl Printed {
    /// `None` for a row that source capture did not write of the project `digest`, for a secret one, and for one without a
    /// record of its tool: no list of tools can be held to it. Source capture stores each result whole, so a row that
    /// selects a part of an artifact is none of its. A time ahead of the clock is now.
    fn of(row: LiveDescriptor, digest: &str, now_ms: i64) -> Option<Self> {
        let is_captured = row.domain_id == CAPTURE_DOMAIN && row.detail.span.is_none();
        let is_secret = row.sensitivity == Sensitivity::Secret;
        if !is_captured || is_secret || identity_field(&row, "project_id")? != digest {
            return None;
        }
        let session_id = identity_field(&row, "session_id")?.to_owned();
        let is_pis = identity_field(&row, "harness")? == Harness::Pi.as_str();
        let outcome = row.detail.outcome?;
        Some(Self {
            object_id: row.object_id,
            at_ms: row.detail.revision.parse::<i64>().ok()?.min(now_ms),
            session_id,
            is_script: is_pis && outcome.tool_name == SCRIPT_TOOL,
            outcome,
            byte_length: row.byte_length,
            handle: ArtifactHandle {
                digest: row.detail.artifact_digest,
                evidence_id: row.detail.evidence_id,
            },
        })
    }

    /// Whether `listed` keeps it out. A stored result does not say which tools its own tool called, so while any is listed a
    /// script's is kept out whole.
    fn is_kept_out(&self, listed: &TransientTools) -> bool {
        listed.matches(&self.outcome.tool_name) || (self.is_script && !listed.is_empty())
    }

    /// What the tool printed, as this build gives it out. `None` where the reference has ended, the file is missing,
    /// damaged or cannot be read, or the scan fails.
    fn text(&self, store: &KernelStore) -> Result<Option<String>, ArtifactError> {
        let bytes = match store.read_artifact(&self.handle) {
            Ok(bytes) => bytes,
            // This kind stands for a reference that has ended and for a store that gives no answer. The length tells them apart.
            Err(error) if error.kind() == ArtifactErrorKind::ReferenceUnavailable => {
                let length = store.artifact_byte_length(&self.handle)?;
                return length.map_or(Ok(None), |_| Err(error));
            }
            Err(_) => return Ok(None),
        };
        let text = std::str::from_utf8(&bytes).ok().and_then(served_or_none);
        Ok(text.map(|text| text.into_owned()))
    }
}

#[derive(Serialize)]
struct Hit {
    tool: String,
    session_id: String,
    at_ms: i64,
    status: ToolStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    exit_code: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    truncated: Option<bool>,
    text: String,
}

impl Hit {
    /// A session's id is a stored text too, which a build gives out as its own scanner knows it. The Kernel reads no row
    /// whose tool has a name that the scanner would change.
    fn of(one: Printed, text: String) -> Self {
        Self {
            tool: one.outcome.tool_name,
            session_id: served(&one.session_id).into_owned(),
            at_ms: one.at_ms,
            status: one.outcome.status,
            exit_code: one.outcome.exit_code,
            truncated: one.outcome.truncated,
            text,
        }
    }
}

#[derive(Serialize)]
struct Found {
    hits: Vec<Hit>,
    /// Where a bound kept results out: how many, and the time of the oldest one that was looked through.
    #[serde(skip_serializing_if = "Option::is_none")]
    left_out: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    since_ms: Option<i64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SearchRequest {
    query: String,
}

impl HandlerCore {
    /// A route that names a person is refused, since capture stores none of her results and would show her another's. So is
    /// one that was opened without the user's own switch, or whose memory is off, and each where her file says no by now.
    pub(crate) async fn handle_kernel_tool_output_search(
        &self,
        entry: &PassEntry<'_>,
        request: Value,
    ) -> PreparedOutcome {
        let refused = || state_only(KernelOutcome::invalid(InvalidReason::AdmissionPolicy));
        let binding = match self.checked_binding(entry.route, &request, OPERATION) {
            Ok(binding) => binding,
            Err(outcome) => return outcome,
        };
        let is_open = binding.principal.is_none() && binding.memory_on();
        if !is_open || !binding.config.source_capture_by_user {
            return refused();
        }
        let reads = self.tool_output_reads.clone();
        let look = reads.clone();
        // The look waits for a file system, so no thread of the runtime takes it.
        let Ok(Some(by_now)) = blocking(move || look.word()).await else {
            return refused();
        };
        let at_open = binding.config.transient_tools.clone();
        let scope = match self.scope_of(entry.route, binding) {
            // The archive of a project is known with the store, which can have opened since the binding was read.
            Ok(scope) if scope.archived => return refused(),
            Ok(scope) => scope,
            Err(outcome) => return outcome,
        };
        let SearchRequest { query } = match parse_request_body(request, OPERATION) {
            Ok(body) => body,
            Err(outcome) => return outcome,
        };
        if query.trim().is_empty() || query.len() > MAX_QUERY_BYTES {
            return crate::invalid_params_error(format!(
                "invalid {OPERATION}: query takes 1 to {MAX_QUERY_BYTES} bytes and is not blank"
            ));
        }
        read_unit(entry.runner, move |budget| {
            let (store, project) = (&scope.store, &scope.project);
            let by_then = || reads.word();
            match search(
                store,
                budget,
                project,
                &query,
                (&at_open, by_now),
                by_then,
                crate::now_ms(),
            ) {
                Ok(Some(found)) => kernel_response(&KernelOutcome::Available, json!(found)),
                Ok(None) => state_only(KernelOutcome::invalid(InvalidReason::AdmissionPolicy)),
                Err(error) => state_only(KernelOutcome::from(error)),
            }
        })
        .await
    }
}

/// The newest results of `project` within the bounds, newest first, and how many more there are. A tool of `listed`, one
/// of [`OWN_TOOLS`] and a result past its retention count as none.
fn newest(
    store: &KernelStore,
    budget: &EvalBudget,
    project: &ProjectBinding,
    listed: &TransientTools,
    now_ms: i64,
) -> Result<(Vec<Printed>, usize), KernelError> {
    let (scope_id, digest) = (project.scope_id(), project.digest());
    let oldest_ms = now_ms.saturating_sub(HARNESS_CAPTURE_RETENTION_MS);
    let (mut results, mut left_out) = (Vec::<(usize, Printed)>::new(), 0);
    let mut stored = 0;
    let mut after = Some(0);
    while let Some(behind) = after {
        let (_, (rows, next)) = store.preview_within_budget(budget, |preview| {
            let class = OccurrenceClass::RawToolSpans;
            preview.live_source_descriptors_in_scope(class, &scope_id, behind, PAGE_ROWS)
        })?;
        for one in (rows.into_iter()).filter_map(|row| Printed::of(row, digest, now_ms)) {
            let is_own = OWN_TOOLS.contains(&&*one.outcome.tool_name);
            if one.at_ms >= oldest_ms && !is_own && !one.is_kept_out(listed) {
                stored += 1;
                results.push((stored, one));
            }
        }
        // Of equal times the one that was stored later is the newer.
        results.sort_by_key(|(stored, one)| Reverse((one.at_ms, *stored)));
        left_out += results.len().saturating_sub(MAX_RESULTS);
        results.truncate(MAX_RESULTS);
        after = next;
    }
    let mut bytes = 0;
    let fitting = results.iter().take_while(|(_, one)| {
        bytes += one.byte_length;
        bytes <= MAX_TEXT_BYTES
    });
    let fitting = fitting.count();
    left_out += results.len() - fitting;
    let results = results.into_iter().take(fitting).map(|(_, one)| one);
    Ok((results.collect(), left_out))
}

/// Ends with the deadline where `budget` has, and where a read of the store failed for another cause with that.
fn unread(budget: &EvalBudget) -> KernelError {
    if budget.is_exhausted() {
        KernelError::Deadline
    } else {
        KernelError::Io
    }
}

/// What `read` gives for each of `items`, in their order, a batch at a time. Each asks the store first, which answers none
/// behind `budget`.
fn in_lanes<T: Send, R: Send>(
    budget: &EvalBudget,
    items: Vec<T>,
    read: impl Fn(T) -> Result<Option<R>, ArtifactError> + Sync,
) -> Result<Vec<R>, KernelError> {
    let mut given = Vec::new();
    let mut items = items.into_iter().peekable();
    while items.peek().is_some() {
        let batch = map_with(items.by_ref().take(BATCH).collect(), |(), item| {
            reads_within(budget, || read(item)).map_err(|_| unread(budget))
        });
        for one in batch {
            given.extend(one?);
        }
    }
    Ok(given)
}

/// What `results` have of `question`, read in lanes. One that the model that asks may not get, or whose text cannot be
/// had, counts for nothing, so no weight tells of it.
fn looked_through<'q>(
    store: &KernelStore,
    budget: &EvalBudget,
    project: &ProjectBinding,
    question: &'q Question,
    results: Vec<Printed>,
) -> Result<Tally<'q, Printed>, KernelError> {
    let may_get = |handle: ArtifactHandle| {
        let facts = store.artifact_egress_facts_for(project.scope(), &handle, TO)?;
        let is_given = facts.eligibility == ArtifactEligibility::Allowed;
        Ok(is_given.then_some(handle.digest))
    };
    let held_by = |one: Printed| {
        let text = one.text(store)?;
        Ok(text.map(|text| (question.held_in_texts([&*text]), one)))
    };
    // Each digest once: the facts of one are read from every row that has it, and many results can be the same few words.
    let handles = results.iter().map(|one| one.handle.clone());
    let digests: BTreeMap<_, _> = handles.map(|one| (one.digest.clone(), one)).collect();
    let given = in_lanes(budget, digests.into_values().collect(), may_get)?;
    let given: HashSet<String> = given.into_iter().collect();
    let results = (results.into_iter()).filter(|one| given.contains(&one.handle.digest));
    let mut tally = Tally::of(question);
    for (held, one) in in_lanes(budget, results.collect(), held_by)? {
        tally.take(one, held);
    }
    Ok(tally)
}

/// Whether the model that asks may get `owner`, a live row and its artifact, by what the Kernel says of the two now.
fn may_go_out(owner: &EgressCandidate) -> bool {
    let is_allowed =
        (owner.artifact).is_some_and(|facts| facts.eligibility == ArtifactEligibility::Allowed);
    let is_hidden = (owner.served).is_some_and(|row| row.visibility == SurfaceVisibility::Hidden);
    is_allowed && !is_hidden
}

/// The first of `ranked` that still stand, with their texts. The session of one can have been deleted since the list, or its
/// bytes made a secret of: all are looked at once more, in one snapshot behind their texts, and one that stands no more
/// gives its place to the next.
fn last_look(
    store: &KernelStore,
    budget: &EvalBudget,
    project: &ProjectBinding,
    ranked: impl IntoIterator<Item = Printed>,
) -> Result<Vec<(Printed, String)>, KernelError> {
    let mut ranked = ranked.into_iter();
    let mut shown: Vec<(Printed, String)> = Vec::new();
    loop {
        while shown.len() < MAX_HITS
            && let Some(one) = ranked.next()
        {
            let text = reads_within(budget, || one.text(store)).map_err(|_| unread(budget))?;
            shown.extend(text.map(|text| (one, text)));
        }
        let owners = (shown.iter()).map(|(one, _)| (&*one.object_id, &*one.handle.digest));
        let owners: Vec<_> = owners.collect();
        let owners = reads_within(budget, || store.egress_owners(project.scope(), &owners, TO))?;
        let stands = |owner: Option<(EgressCandidate, bool)>| {
            owner.is_some_and(|(owner, _)| may_go_out(&owner))
        };
        let (before, mut stands) = (shown.len(), owners.into_iter().map(stands));
        shown.retain(|_| stands.next() == Some(true));
        if shown.len() == before {
            return Ok(shown);
        }
    }
}

/// Searches the results of `project` by the words of `query`, as the summaries are searched by them
/// ([`crate::memory_tool::search_history_segments_by_words`]), the newer of two equal ones first. A tool is listed by
/// `at_open`, or by `by_now`, the user's file. `by_then` asks the file again behind the walk: `None`, which is no lookup by
/// then, gives `None`, and another list than `by_now` another walk, since it decides which results count.
///
/// # Errors
///
/// [`KernelError::Deadline`] where `budget` ends ahead of the answer, [`KernelError::Io`] where the store gives none of a
/// result, and the errors of the list.
fn search(
    store: &KernelStore,
    budget: &EvalBudget,
    project: &ProjectBinding,
    query: &str,
    (at_open, mut by_now): (&TransientTools, TransientTools),
    by_then: impl Fn() -> Option<TransientTools>,
    now_ms: i64,
) -> Result<Option<Found>, KernelError> {
    let question = Question::new(query);
    let found = loop {
        let mut listed = at_open.clone();
        listed.add(&by_now);
        let (results, left_out) = newest(store, budget, project, &listed, now_ms)?;
        let oldest = results.last().filter(|_| left_out > 0);
        let since_ms = oldest.map(|one| one.at_ms);
        let tally = looked_through(store, budget, project, &question, results)?;
        let (weights, ranked) = tally.ranked();
        let Some(by_then) = by_then() else {
            break None;
        };
        if by_then != by_now {
            by_now = by_then;
            continue;
        }
        let ranked = ranked.into_iter().map(|(one, _)| one);
        let shown = last_look(store, budget, project, ranked)?;
        let hit = |(one, text): (Printed, String)| {
            Hit::of(one, question.heaviest_piece(&text, &weights, PIECE_BYTES))
        };
        break Some(Found {
            hits: shown.into_iter().map(hit).collect(),
            left_out: (left_out > 0).then_some(left_out),
            since_ms,
        });
    };
    if budget.is_exhausted() {
        return Err(KernelError::Deadline);
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use kernel::{ProviderEgress, TOOL_OUTCOME_VERSION};

    use super::*;
    use crate::harness_sources::{Representation, SourcePublisher, SourceUnit, publish_batch};
    use crate::source_capture::{CapturedSession, retire_session_pages};

    const NOW: i64 = 1_800_000_000_000;

    fn intent(key: &str) -> kernel::CommitIntent {
        kernel::CommitIntent {
            producer: "test".to_owned(),
            operation_key: key.to_owned(),
            request_digest: kernel::source_identity::identity_digest(key.as_bytes()),
            actor: "test".to_owned(),
            cause: "test".to_owned(),
        }
    }

    fn outcome(tool: &str, length: usize) -> ToolOutcome {
        ToolOutcome {
            version: TOOL_OUTCOME_VERSION,
            status: ToolStatus::Completed,
            tool_name: tool.to_owned(),
            byte_length: length as u64,
            truncated: None,
            exit_code: None,
            exception_ref: None,
        }
    }

    /// A store into which results of tools are published as source capture publishes them.
    struct Stored {
        store: KernelStore,
        dir: tempfile::TempDir,
    }

    impl Stored {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let store = KernelStore::open(dir.path().join("kernel")).unwrap();
            Self { store, dir }
        }

        fn project(&self, name: &str) -> ProjectBinding {
            let root = self.dir.path().join(name);
            std::fs::create_dir_all(&root).unwrap();
            ProjectBinding::new(Path::new(&root))
        }

        /// The scope of `project`, with `domain` beside it.
        fn scope_in(&self, project: &ProjectBinding, domain: &str) -> String {
            let digest = project.digest();
            let scope = |envelope: &mut kernel::Envelope<'_>| {
                let (mut ready, mut domains, mut refused) = (false, Default::default(), None);
                super::super::commit::ensure_domain(envelope, domain, &mut domains)?;
                let (domains, refused) = (&mut domains, &mut refused);
                super::super::commit::ensure_scope(
                    envelope, project, &mut ready, domains, refused,
                )?;
                Ok(String::new())
            };
            let key = format!("{digest}:scope:{domain}");
            self.store.commit(intent(&key), scope).unwrap();
            project.scope_id()
        }

        /// Publishes `buffer`, or its part `span`, as what `bash` printed in `session`: in `domain`, under the scope of
        /// `project` and with the project `digest` in its identity. All rows of one buffer cite one artifact.
        fn select(
            &self,
            (project, domain, digest, of_row): (&ProjectBinding, &str, &str, Sensitivity),
            session: &str,
            buffer: &str,
            span: Option<std::ops::Range<usize>>,
        ) -> String {
            self.scope_in(project, CAPTURE_DOMAIN);
            let scope_id = self.scope_in(project, domain);
            let of_buffer = kernel::source_identity::identity_digest(buffer.as_bytes());
            let retained = kernel::ArtifactIngestRequest {
                intent: intent(&format!("{scope_id}:{of_buffer}")),
                payload: buffer.as_bytes().to_vec(),
                evidence_id: format!("evidence-{of_buffer}"),
                object_id: format!("evidence-object-{of_buffer}"),
                object_kind: "evidence".to_owned(),
                domain_id: CAPTURE_DOMAIN.to_owned(),
                source_kind: "tool_output".to_owned(),
                source_id: of_buffer.clone(),
                source_revision: 1,
                media_type: "text/plain".to_owned(),
                retention_class: "canonical".to_owned(),
                retain_until: None,
                asserted_sensitivity: Sensitivity::Sensitive,
                provider_egress: ProviderEgress::LocalOnly,
                provenance: None,
            };
            let handle = self.store.ingest_exact_artifact(retained).unwrap();
            let at_ms = NOW.to_string();
            let identity = [
                ("project_id", digest),
                ("harness", "pi"),
                ("session_id", session),
                ("parent_message_id", "m"),
                ("tool_call_id", "selected"),
                ("result_revision", &*at_ms),
                ("block_index", "0"),
            ];
            let length = span.as_ref().map_or(buffer.len(), |span| span.len());
            let outcome = outcome("bash", length);
            let request = kernel::SourceDescriptorRequest {
                occurrence: kernel::source_identity::Occurrence {
                    class: OccurrenceClass::RawToolSpans.code(),
                    identity: &identity,
                    revision: &at_ms,
                    representation: Representation::ToolOutput.as_str(),
                    span: span.map(|span| kernel::source_identity::Span {
                        start: span.start as u64,
                        end: span.end as u64,
                    }),
                },
                source_policy: kernel::SourceDescriptorPolicy::Native,
                domain_id: domain,
                scope_id: Some(&scope_id),
                evidence_id: &handle.evidence_id,
                artifact_digest: &handle.digest,
                buffer,
                sensitivity: of_row,
                observed_at: NOW,
                expected_head: None,
                outcome: Some(&outcome),
            };
            let publish = |envelope: &mut kernel::Envelope<'_>| {
                let published = envelope.publish_source_descriptor(&request).unwrap();
                Ok(published.object_id)
            };
            let key = format!("{scope_id}:{domain}:{digest}:{session}");
            let receipt = self.store.commit(intent(&key), publish).unwrap();
            receipt.result
        }

        /// Publishes `(session, tool, at_ms, text)` in this order, a call each.
        fn print(&self, project: &ProjectBinding, results: &[(&str, &str, i64, &str)]) {
            self.print_as((Harness::Pi, Sensitivity::Sensitive), project, results);
        }

        fn print_as(
            &self,
            (harness, sensitivity): (Harness, Sensitivity),
            project: &ProjectBinding,
            results: &[(&str, &str, i64, &str)],
        ) {
            let (digest, scope_id) = (project.digest(), self.scope_in(project, CAPTURE_DOMAIN));
            let publisher = SourcePublisher {
                kernel: &self.store,
                domain_id: CAPTURE_DOMAIN,
                scope_id: Some(&scope_id),
                egress: ProviderEgress::LocalOnly,
                sensitivity,
            };
            let units: Vec<SourceUnit> = results
                .iter()
                .enumerate()
                .map(|(n, (session, tool, at_ms, text))| SourceUnit {
                    class: OccurrenceClass::RawToolSpans,
                    identity: vec![
                        ("project_id", digest.to_owned()),
                        ("harness", harness.as_str().to_owned()),
                        ("session_id", (*session).to_owned()),
                        ("parent_message_id", "m".to_owned()),
                        ("tool_call_id", format!("call-{at_ms}-{n}")),
                        ("result_revision", at_ms.to_string()),
                        ("block_index", "0".to_owned()),
                    ],
                    revision: at_ms.to_string(),
                    representation: Representation::ToolOutput,
                    text: (*text).to_owned(),
                    role: "toolResult".to_owned(),
                    not_typed: false,
                    outcome: Some(outcome(tool, text.len())),
                })
                .collect();
            let units: Vec<_> = units.iter().map(|unit| (&publisher, unit)).collect();
            for units in units.chunks(1_000) {
                publish_batch(&self.store, Vec::new(), units, NOW, None).unwrap();
            }
        }

        fn object(&self, digest: &str) -> PathBuf {
            let objects = self.dir.path().join("kernel/artifacts/objects");
            objects.join(&digest[..2]).join(&digest[2..])
        }

        /// Puts `text` in the place of `printed`, which is as long, as a build whose scanner knew no secret in it left it.
        fn printed_by_an_earlier_build(&self, printed: &str, text: &str) {
            let [was, is] = [printed, text]
                .map(|text| kernel::source_identity::identity_digest(text.as_bytes()));
            let (from, to) = (self.object(&was), self.object(&is));
            let (from_shard, to_shard) = (from.parent().unwrap(), to.parent().unwrap());
            std::fs::create_dir_all(to_shard).unwrap();
            std::fs::write(&to, text).unwrap();
            // The store opens no folder and no file that others can write.
            for (like, made) in [(from_shard, to_shard), (&from, &to)] {
                let mode = std::fs::metadata(like).unwrap().permissions();
                std::fs::set_permissions(made, mode).unwrap();
            }
            let db = rusqlite::Connection::open(self.store.db_path_for_test()).unwrap();
            for update in [
                "UPDATE evidence_meta SET artifact_digest=?2,
                     artifact_reference=replace(artifact_reference,substr(?1,1,2)||'/'||substr(?1,3),substr(?2,1,2)||'/'||substr(?2,3))
                 WHERE artifact_digest=?1",
                "UPDATE observations
                 SET observation_payload=CAST(replace(CAST(observation_payload AS TEXT),?1,?2) AS BLOB)
                 WHERE instr(CAST(observation_payload AS TEXT),?1)>0",
            ] {
                assert_eq!(db.execute(update, [&was, &is]).unwrap(), 1, "{update}");
            }
        }

        fn search(&self, project: &ProjectBinding, query: &str, listed: &[&str]) -> Found {
            let listed = serde_json::json!({ "retention": { "transient_tools": listed } });
            let listed = TransientTools::read(Some(&listed)).unwrap();
            let budget = EvalBudget::unbounded();
            let (none, by_then) = (TransientTools::none(), || Some(listed.clone()));
            let listed = (none, listed.clone());
            let found = search(&self.store, &budget, project, query, listed, by_then, NOW);
            found.unwrap().unwrap()
        }

        fn newest(&self, project: &ProjectBinding) -> (Vec<Printed>, usize) {
            let (budget, listed) = (EvalBudget::unbounded(), TransientTools::none());
            newest(&self.store, &budget, project, listed, NOW).unwrap()
        }

        /// Deletes what is stored of `session`.
        fn delete(&self, project: &ProjectBinding, session: &str) {
            let session = CapturedSession {
                project_id: project.digest(),
                harness: Harness::Pi.as_str(),
                session_id: session,
            };
            let (rows, mut artifacts) = (NonZeroUsize::new(8).unwrap(), Default::default());
            let mut go_on = || Ok(());
            let store = &self.store;
            retire_session_pages::<KernelError>(
                store,
                session,
                rows,
                8,
                &mut artifacts,
                &mut go_on,
            )
            .unwrap();
        }

        /// The session of each hit.
        fn found(&self, project: &ProjectBinding, query: &str, listed: &[&str]) -> Vec<String> {
            let hits = self.search(project, query, listed).hits;
            hits.into_iter().map(|hit| hit.session_id).collect()
        }
    }

    const ASKED: &str = "error code of the failed harbor test";

    /// The newer of two equal ones leads. What is left out is another project's, of a tool that is listed now, of the
    /// search itself, past its 30 days, or of a session that was deleted.
    #[test]
    fn a_search_finds_the_live_results_of_its_own_project_alone() {
        let stored = Stored::new();
        let (own, other) = (stored.project("own"), stored.project("other"));
        let text = "the harbor test failed with error code E-48213";
        let last_day = NOW - HARNESS_CAPTURE_RETENTION_MS;
        stored.print(&other, &[("foreign", "bash", NOW - 1, text)]);
        stored.print(
            &own,
            &[
                ("oldest", "read", last_day, text),
                ("expired", "bash", last_day - 1, text),
                ("newer", "bash", NOW - 3, text),
                ("vault", "vault_read", NOW - 2, text),
                ("search", "eidnara_search", NOW - 1, text),
                ("unasked", "bash", NOW - 1, "a quiet day"),
            ],
        );
        assert_eq!(stored.found(&own, ASKED, &["vault_*"]), ["newer", "oldest"]);
        assert_eq!(stored.found(&own, ASKED, &[]), ["vault", "newer", "oldest"]);
        assert_eq!(stored.found(&own, ASKED, &["bash", "vault_*"]), ["oldest"]);
        assert_eq!(stored.found(&other, ASKED, &[]), ["foreign"]);
        assert_eq!(stored.found(&stored.project("third"), ASKED, &[]), [""; 0]);

        let hit = &stored.search(&own, ASKED, &[]).hits[1];
        assert_eq!((hit.at_ms, &*hit.text), (NOW - 3, text));
        assert_eq!((&*hit.tool, hit.status), ("bash", ToolStatus::Completed));

        stored.delete(&own, "newer");
        assert_eq!(stored.found(&own, ASKED, &[]), ["vault", "oldest"]);

        // A time ahead of the clock is now, and of equal times the one that was stored later is the newer.
        stored.print(&own, &[("ahead", "bash", NOW + 9, text)]);
        stored.print(&own, &[("now", "bash", NOW, text)]);
        let found = stored.search(&own, ASKED, &[]);
        let sessions = found.hits.iter().map(|hit| (&*hit.session_id, hit.at_ms));
        let newest = [("now", NOW), ("ahead", NOW), ("vault", NOW - 2)];
        assert!(sessions.eq(newest));
        assert_eq!(found.left_out, None, "the fourth was looked through");

        // Of one commit the last one leads as well.
        let batch = ["1st", "2nd", "3rd", "4th"].map(|session| (session, "bash", NOW, text));
        stored.print(&own, &batch);
        assert_eq!(stored.found(&own, ASKED, &[]), ["4th", "3rd", "2nd"]);
        // A listed one takes no place from those behind it.
        assert_eq!(stored.found(&own, ASKED, &["bash"]), ["vault", "oldest"]);

        // A script can have called a tool that is listed, and its stored result does not say so.
        let script = [("script", "codemode", NOW, text)];
        stored.print(&own, &script);
        assert_eq!(stored.found(&own, ASKED, &[])[0], "script");
        assert_eq!(stored.found(&own, ASKED, &["vault_*"])[0], "4th");
        // OpenCode runs none, whatever a tool there is called.
        let opencode = (Harness::OpenCode, Sensitivity::Sensitive);
        stored.print_as(opencode, &own, &[("opencode", "codemode", NOW, text)]);
        assert_eq!(stored.found(&own, ASKED, &["vault_*"])[0], "opencode");
    }

    /// A publisher of another domain, another project's result under this one's scope, a part of a buffer, which source
    /// capture never selects and of which nothing could say that the rest tells no secret in it, and a row that is secret
    /// by itself. All rows of a buffer cite one artifact, so what has become of one is told by that row alone.
    #[test]
    fn a_hit_is_what_capture_stored_of_the_project_and_still_stands() {
        let stored = Stored::new();
        let (own, other) = (stored.project("own"), stored.project("other"));
        let text = "the harbor test failed with error code E-48213";
        let sensitive = Sensitivity::Sensitive;
        let of_capture = (&own, CAPTURE_DOMAIN, own.digest(), sensitive);
        let printed = |end: &str| format!("{text}{end}");
        for (publisher, session, span) in [
            ((&own, "another", own.digest(), sensitive), "domain", None),
            (
                (&own, CAPTURE_DOMAIN, other.digest(), sensitive),
                "foreign",
                None,
            ),
            (
                (&own, CAPTURE_DOMAIN, own.digest(), Sensitivity::Secret),
                "secret",
                None,
            ),
            (of_capture, "part", Some(4..text.len())),
        ] {
            stored.select(publisher, session, &printed(session), span);
            assert_eq!(stored.found(&own, ASKED, &[]), [""; 0], "{session}");
        }

        let sessions = ["1st", "2nd", "3rd", "4th", "5th"];
        let rows = sessions.map(|session| stored.select(of_capture, session, text, None));
        assert_eq!(stored.found(&own, ASKED, &[]), ["5th", "4th", "3rd"]);
        // Two of the first three stand no more behind the list, and give their places to the next.
        let (results, _) = stored.newest(&own);
        stored.delete(&own, "5th");
        let quarantine = |envelope: &mut kernel::Envelope<'_>| {
            let request = kernel::AdmissionRequest {
                candidate_id: None,
                subject_object_id: Some(rows[2].clone()),
                source_class: Some(kernel::SourceClass::TrustedToolResult),
                taint_class: Some(kernel::TaintClass::ToolUntrustedOutput),
                event: kernel::AdmissionEvent {
                    kind: kernel::EventKind::Quarantine,
                    trigger_object_id: None,
                    approval_object_id: None,
                    evidence_id: None,
                    reason: "test".to_owned(),
                },
            };
            envelope.record_admission(request)?;
            Ok(String::new())
        };
        stored
            .store
            .commit(intent("quarantine"), quarantine)
            .unwrap();
        let budget = EvalBudget::unbounded();
        let shown = last_look(&stored.store, &budget, &own, results).unwrap();
        let shown = shown.iter().map(|(one, _)| &*one.session_id);
        assert_eq!(shown.collect::<Vec<_>>(), ["4th", "2nd", "1st"]);

        // One that is longer than all that a search reads is counted, and nothing else can say how far it went back.
        let third = stored.project("third");
        let of_third = (&third, CAPTURE_DOMAIN, third.digest(), sensitive);
        stored.select(of_third, "long", &printed(&" ".repeat(16 << 20)), None);
        let found = stored.search(&third, ASKED, &[]);
        let said = (found.hits.len(), found.left_out, found.since_ms);
        assert_eq!(said, (0, Some(1), None));
    }

    /// The older of two results holds the one half of the words and the newer one the other half. Results that no model may
    /// get hold the newer one's half as well: with them in the weights, that half would weigh less.
    #[test]
    fn what_may_not_be_given_out_moves_no_weight() {
        let stored = Stored::new();
        let project = stored.project("own");
        let halves = [
            ("older", "bash", NOW - 2, "alpha bravo"),
            ("newer", "bash", NOW - 1, "carol delta"),
        ];
        stored.print(&project, &halves);
        let asked = "alpha bravo carol delta";
        assert_eq!(stored.found(&project, asked, &[]), ["newer", "older"]);
        let secret = ["1", "2", "3"].map(|n| format!("carol delta {n}"));
        let at = |at_ms: i64| {
            secret
                .each_ref()
                .map(|text| ("secret", "bash", at_ms, &**text))
        };
        // The bytes of a row that is none become a secret by a later one.
        stored.print(&project, &at(NOW));
        stored.print_as((Harness::Pi, Sensitivity::Secret), &project, &at(NOW - 3));
        assert_eq!(stored.found(&project, asked, &[]), ["newer", "older"]);
    }

    /// The user's file is asked once more behind the walk. What it lists by then takes no place from the results behind it,
    /// and a search that ends behind its deadline gives no answer but that.
    #[test]
    fn the_answer_goes_by_the_file_and_the_clock_as_they_stand_then() {
        let stored = Stored::new();
        let project = stored.project("own");
        let text = "the harbor test failed with error code E-48213";
        let results = [("read", 4), ("bash", 3), ("bash", 2), ("bash", 1)];
        stored.print(
            &project,
            &results.map(|(tool, ago)| (tool, tool, NOW - ago, text)),
        );
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let budget = EvalBudget::new(None, std::sync::Arc::clone(&stop));
        let ask = |by_then: &dyn Fn() -> Option<TransientTools>| {
            let listed = (TransientTools::none(), TransientTools::default());
            let found = search(
                &stored.store,
                &budget,
                &project,
                ASKED,
                listed,
                by_then,
                NOW,
            )?;
            let tools = found.map(|found| found.hits.into_iter().map(|hit| hit.tool).collect());
            Ok::<Option<Vec<String>>, KernelError>(tools)
        };
        let listed = serde_json::json!({ "retention": { "transient_tools": ["bash"] } });
        let listed = TransientTools::read(Some(&listed)).unwrap();
        let bash = ["bash"; 3].map(str::to_owned).to_vec();
        assert_eq!(ask(&|| Some(Default::default())), Ok(Some(bash)));
        let read = Ok(Some(vec!["read".to_owned()]));
        assert_eq!(ask(&|| Some(listed.clone())), read);
        assert_eq!(ask(&|| None), Ok(None));
        for answer in [None, Some(TransientTools::default())] {
            let late = || {
                stop.store(true, std::sync::atomic::Ordering::SeqCst);
                answer.clone()
            };
            assert_eq!(ask(&late), Err(KernelError::Deadline));
        }
    }

    /// The running build masks a secret that the one which stored the result did not know: no hit shows it, and it is no
    /// word that a search finds.
    #[test]
    fn a_secret_in_a_stored_result_is_masked_and_not_found() {
        let stored = Stored::new();
        let project = stored.project("own");
        let secret = ["lantern", "!kq7-9"].concat();
        let text = format!("the harbor test failed with GPG_PASSPHRASE={secret}");
        let harmless = "a quiet day ".repeat(text.len());
        let harmless = &harmless[..text.len()];
        stored.print(&project, &[("own", "bash", NOW - 1, harmless)]);
        stored.printed_by_an_earlier_build(harmless, &text);
        let found = stored.search(&project, ASKED, &[]).hits;
        assert!(
            found[0]
                .text
                .starts_with("the harbor test failed with GPG_PASSPHRASE=")
        );
        assert!(!found[0].text.contains("lantern"), "{}", found[0].text);
        assert_eq!(stored.found(&project, &secret, &[]), [""; 0]);

        // So can the id of a session.
        let (mut results, _) = stored.newest(&project);
        let mut one = results.remove(0);
        one.session_id = format!("GPG_PASSPHRASE={secret}");
        let shown = Hit::of(one, String::new()).session_id;
        assert!(
            shown.starts_with("GPG_PASSPHRASE=") && !shown.contains("lantern"),
            "{shown}"
        );
    }

    /// 4,097 results, of which the oldest alone holds the value, and 257 of 64 KiB, of which it is the same.
    #[test]
    fn what_a_bound_leaves_out_is_counted_and_dated() {
        let text = "the harbor test failed with error code E-48213";
        let full = "x ".repeat(32 * 1024);
        for (bound, filler) in [(4_096, "a quiet day"), (256, &*full)] {
            let stored = Stored::new();
            let project = stored.project("own");
            let results = |count: usize| -> Vec<(&str, &str, i64, &str)> {
                (1..=count as i64)
                    .map(|n| ("later", "bash", NOW - n, filler))
                    .collect()
            };
            stored.print(&project, &results(bound - 1));
            let oldest = NOW - bound as i64;
            stored.print(&project, &[("oldest", "bash", oldest, text)]);
            let found = stored.search(&project, ASKED, &[]);
            assert_eq!((found.hits.len(), found.left_out), (1, None), "{bound}");
            stored.print(&project, &[("later", "bash", NOW, filler)]);
            let found = stored.search(&project, ASKED, &[]);
            assert_eq!((found.hits.len(), found.left_out), (0, Some(1)), "{bound}");
            assert_eq!(found.since_ms, Some(oldest + 1), "{bound}");
        }
    }

    #[test]
    fn a_result_that_cannot_be_read_or_given_out_is_no_hit_and_a_stop_ends_the_search() {
        let stored = Stored::new();
        let project = stored.project("own");
        let text = "the harbor test failed with error code E-48213";
        let kept = format!("{text}!");
        let results = [
            ("lost", "bash", NOW - 1, text),
            ("kept", "bash", NOW - 2, &kept),
        ];
        stored.print(&project, &results);
        let digest = kernel::source_identity::identity_digest(text.as_bytes());
        std::fs::remove_file(stored.object(&digest)).unwrap();
        let found = stored.search(&project, ASKED, &[]);
        assert_eq!((&*found.hits[0].session_id, found.left_out), ("kept", None));

        // The same bytes came again and were classed as a secret, which governs each row of them, also behind a list.
        let (before, _) = stored.newest(&project);
        stored.print_as(
            (Harness::Pi, Sensitivity::Secret),
            &project,
            &[("kept", "bash", NOW - 1, &kept)],
        );
        assert_eq!(stored.found(&project, ASKED, &[]), [""; 0]);
        let shown = last_look(&stored.store, &EvalBudget::unbounded(), &project, before);
        assert_eq!(shown.unwrap().len(), 0);

        // A stop ends the list, and behind a list the lanes and the last look, with no text read.
        let store = &stored.store;
        let stopped = EvalBudget::new(None, std::sync::Arc::new(true.into()));
        let listed = newest(store, &stopped, &project, TransientTools::none(), NOW);
        assert_eq!(listed.err(), Some(KernelError::Deadline));
        let question = Question::new(ASKED);
        let read = |budget: &EvalBudget| {
            let listed = || stored.newest(&project).0;
            assert_eq!(listed().len(), 2);
            let read = looked_through(store, budget, &project, &question, listed());
            [
                read.err(),
                last_look(store, budget, &project, listed()).err(),
            ]
        };
        let reads = store.verified_object_reads_for_test();
        assert_eq!(read(&stopped), [Some(KernelError::Deadline); 2]);
        assert_eq!(store.verified_object_reads_for_test(), reads);

        // A store that gives no answer is no store without a hit.
        let unbounded = EvalBudget::unbounded();
        assert_eq!(read(&unbounded), [None; 2]);
        let db = rusqlite::Connection::open(store.db_path_for_test()).unwrap();
        db.execute_batch("DROP TABLE artifact_purge_tombstones")
            .unwrap();
        assert_eq!(read(&unbounded), [Some(KernelError::Io); 2]);
    }
}
