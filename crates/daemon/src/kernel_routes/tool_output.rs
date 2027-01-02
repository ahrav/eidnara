//! `kernel.tool_output.search`: the search by words over what tools printed, which source capture stored of the bound project.
//!
//! It reads the live `raw_tool_spans` of the Kernel store and keeps no index and no copy of them.
//! `docs/host-wire-protocol.md` states the method and its answer in Section 7.25.

use std::cmp::Reverse;
use std::num::NonZeroUsize;

use kernel::applicability::EvalBudget;
use kernel::source_identity::OccurrenceClass;
use kernel::{
    ArtifactDestination, ArtifactEligibility, ArtifactHandle, KernelError, KernelStore,
    LiveDescriptor, ToolOutcome, ToolStatus,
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
use crate::harness_sources::HARNESS_CAPTURE_RETENTION_MS;
use crate::memory_tool::{Held, Question};
use crate::parallel_map::map_with;
use crate::served_text::served_or_none;
use crate::transform_unit::PassEntry;
use crate::transient::TransientTools;

/// The results that one search looks through, and their bytes, the newest first.
const MAX_RESULTS: usize = 4_096;
const MAX_TEXT_BYTES: u64 = 16 * 1024 * 1024;
const MAX_HITS: usize = 3;
/// Three pieces of a log fit into the tokens that the plugins give this part of an answer.
const PIECE_BYTES: usize = 900;
/// The live results of the project that one snapshot lists. Between two snapshots others get the reader.
const PAGE_ROWS: NonZeroUsize = NonZeroUsize::new(2_048).unwrap();
/// The results read at a time, in lanes. The lanes are those of a pass, which gets its turn behind so many.
const BATCH: usize = 128;
/// The plugins' tools whose answers show stored text again: a find of this search would stand as a newer one, and a memory
/// that was erased would come back from an old answer.
const OWN_TOOLS: [&str; 3] = ["eidnara_search", "eidnara_memory", "eidnara_note"];
pub(crate) const OPERATION: &str = "kernel.tool_output.search";
/// As for a search by words of the summaries.
const MAX_QUERY_BYTES: usize = 4_096;

/// One stored result of a tool.
struct Printed {
    at_ms: i64,
    created_commit_seq: i64,
    session_id: String,
    outcome: ToolOutcome,
    byte_length: u64,
    handle: ArtifactHandle,
}

impl Printed {
    /// `None` for a row without a record of its tool: no list of tools can be held to it. A time ahead of the clock is now.
    fn of(row: LiveDescriptor, now_ms: i64) -> Option<Self> {
        let session_id = identity_field(&row, "session_id")?.to_owned();
        Some(Self {
            at_ms: row.detail.revision.parse::<i64>().ok()?.min(now_ms),
            created_commit_seq: row.created_commit_seq,
            session_id,
            outcome: row.detail.outcome?,
            byte_length: row.byte_length,
            handle: ArtifactHandle {
                digest: row.detail.artifact_digest,
                evidence_id: row.detail.evidence_id,
            },
        })
    }

    /// What the tool printed, as this build gives it out. `None` where the file or the scan of it fails.
    fn text(&self, store: &KernelStore) -> Option<String> {
        let text = String::from_utf8(store.read_artifact(&self.handle).ok()?).ok()?;
        served_or_none(&text).map(|served| served.into_owned())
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
        // The look waits for a file system, so no thread of the runtime takes it.
        let Ok(Some(by_now)) = blocking(move || reads.word()).await else {
            return refused();
        };
        let mut listed = binding.config.transient_tools.clone();
        listed.add(&by_now);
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
            match search(store, budget, project, &query, &listed, crate::now_ms()) {
                Ok(found) => kernel_response(&KernelOutcome::Available, json!(found)),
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
    scope_id: &str,
    listed: &TransientTools,
    now_ms: i64,
) -> Result<(Vec<Printed>, usize), KernelError> {
    let oldest_ms = now_ms.saturating_sub(HARNESS_CAPTURE_RETENTION_MS);
    let (mut results, mut left_out) = (Vec::<Printed>::new(), 0);
    let mut after = Some(0);
    while let Some(behind) = after {
        let (_, (rows, next)) = store.preview_within_budget(budget, |preview| {
            let class = OccurrenceClass::RawToolSpans;
            preview.live_source_descriptors_in_scope(class, scope_id, behind, PAGE_ROWS)
        })?;
        results.extend(
            rows.into_iter()
                .filter_map(|row| Printed::of(row, now_ms))
                .filter(|one| {
                    let tool = &one.outcome.tool_name;
                    one.at_ms >= oldest_ms && !OWN_TOOLS.contains(&&**tool) && !listed.matches(tool)
                }),
        );
        results.sort_by_key(|one| Reverse((one.at_ms, one.created_commit_seq)));
        left_out += results.len().saturating_sub(MAX_RESULTS);
        results.truncate(MAX_RESULTS);
        after = next;
    }
    let mut bytes = 0;
    let fitting = results.iter().take_while(|one| {
        bytes += one.byte_length;
        bytes <= MAX_TEXT_BYTES
    });
    let fitting = fitting.count();
    left_out += results.len() - fitting;
    results.truncate(fitting);
    Ok((results, left_out))
}

/// What each of `results` has of `question`, in their order, read in lanes. One whose text cannot be had is left out.
fn looked_through(
    store: &KernelStore,
    budget: &EvalBudget,
    question: &Question,
    results: Vec<Printed>,
) -> Result<Vec<(Printed, Held)>, KernelError> {
    let mut looked_through = Vec::with_capacity(results.len());
    let mut results = results.into_iter().peekable();
    while results.peek().is_some() {
        if budget.is_exhausted() {
            return Err(KernelError::Deadline);
        }
        let read = map_with(
            results.by_ref().take(BATCH).collect(),
            |(), one: Printed| {
                let held = question.held_in_texts([&*one.text(store)?]);
                Some((one, held))
            },
        );
        looked_through.extend(read.into_iter().flatten());
    }
    Ok(looked_through)
}

/// Searches the results of `project` by the words of `query`, as the summaries are searched by them
/// ([`crate::memory_tool::search_history_segments_by_words`]), the newer of two equal ones first.
///
/// # Errors
///
/// [`KernelError::Deadline`] where `budget` ends first, and the errors of the list.
fn search(
    store: &KernelStore,
    budget: &EvalBudget,
    project: &ProjectBinding,
    query: &str,
    listed: &TransientTools,
    now_ms: i64,
) -> Result<Found, KernelError> {
    let question = Question::new(query);
    let (results, left_out) = newest(store, budget, &project.scope_id(), listed, now_ms)?;
    let oldest = results.last().filter(|_| left_out > 0);
    let mut found = Found {
        hits: Vec::new(),
        left_out: oldest.map(|_| left_out),
        since_ms: oldest.map(|one| one.at_ms),
    };
    let (weights, ranked) = question.ranked(looked_through(store, budget, &question, results)?);
    for (one, _) in ranked {
        if found.hits.len() == MAX_HITS {
            break;
        }
        // A later row of the same bytes can have made a secret of them. They go to the model that asks.
        let to = ArtifactDestination::ConfiguredModel;
        let facts = store.artifact_egress_facts_for(project.scope(), &one.handle, to);
        if facts.is_ok_and(|facts| facts.eligibility == ArtifactEligibility::Allowed)
            && let Some(text) = one.text(store)
        {
            found.hits.push(Hit {
                tool: one.outcome.tool_name,
                session_id: one.session_id,
                at_ms: one.at_ms,
                status: one.outcome.status,
                exit_code: one.outcome.exit_code,
                truncated: one.outcome.truncated,
                text: question.heaviest_piece(&text, &weights, PIECE_BYTES),
            });
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use kernel::{ProviderEgress, Sensitivity, TOOL_OUTCOME_VERSION, ToolStatus};

    use super::*;
    use crate::harness_sources::{
        Harness, Representation, SourcePublisher, SourceUnit, publish_batch,
    };
    use crate::source_capture::{CapturedSession, retire_session_pages};

    const NOW: i64 = 1_800_000_000_000;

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

        /// Publishes `(session, tool, at_ms, text)` in this order, a call each.
        fn print(&self, project: &ProjectBinding, results: &[(&str, &str, i64, &str)]) {
            self.print_as(Sensitivity::Sensitive, project, results);
        }

        fn print_as(
            &self,
            sensitivity: Sensitivity,
            project: &ProjectBinding,
            results: &[(&str, &str, i64, &str)],
        ) {
            let digest = project.digest();
            let intent = kernel::CommitIntent {
                producer: "test".to_owned(),
                operation_key: format!("{digest}:scope"),
                request_digest: kernel::source_identity::identity_digest(digest.as_bytes()),
                actor: "test".to_owned(),
                cause: "test".to_owned(),
            };
            let scope = |envelope: &mut kernel::Envelope<'_>| {
                let (mut ready, mut domains, mut refused) = (false, Default::default(), None);
                super::super::commit::ensure_domain(envelope, "harness-capture", &mut domains)?;
                let domains = &mut domains;
                super::super::commit::ensure_scope(
                    envelope,
                    project,
                    &mut ready,
                    domains,
                    &mut refused,
                )?;
                Ok(String::new())
            };
            self.store.commit(intent, scope).unwrap();
            let scope_id = project.scope_id();
            let publisher = SourcePublisher {
                kernel: &self.store,
                domain_id: "harness-capture",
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
                        ("harness", Harness::Pi.as_str().to_owned()),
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
                    outcome: Some(ToolOutcome {
                        version: TOOL_OUTCOME_VERSION,
                        status: ToolStatus::Completed,
                        tool_name: (*tool).to_owned(),
                        byte_length: text.len() as u64,
                        truncated: None,
                        exit_code: None,
                        exception_ref: None,
                    }),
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
            search(&self.store, &budget, project, query, &listed, NOW).unwrap()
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

        let session = CapturedSession {
            project_id: own.digest(),
            harness: Harness::Pi.as_str(),
            session_id: "newer",
        };
        let (rows, mut artifacts) = (NonZeroUsize::new(8).unwrap(), Default::default());
        retire_session_pages::<KernelError>(
            &stored.store,
            session,
            rows,
            8,
            &mut artifacts,
            &mut || Ok(()),
        )
        .unwrap();
        assert_eq!(stored.found(&own, ASKED, &[]), ["vault", "oldest"]);

        // A time ahead of the clock is now, and of equal times the one that was stored later is the newer.
        stored.print(&own, &[("ahead", "bash", NOW + 9, text)]);
        stored.print(&own, &[("now", "bash", NOW, text)]);
        let found = stored.search(&own, ASKED, &[]);
        let sessions = found.hits.iter().map(|hit| (&*hit.session_id, hit.at_ms));
        let newest = [("now", NOW), ("ahead", NOW), ("vault", NOW - 2)];
        assert!(sessions.eq(newest));
        assert_eq!(found.left_out, None, "the fourth was looked through");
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
    }

    /// 4,097 results, of which the oldest alone holds the value, and 257 of 64 KiB, of which it is the same.
    #[test]
    fn what_a_bound_leaves_out_is_counted_and_dated() {
        let text = "the harbor test failed with error code E-48213";
        let full = "x ".repeat(32 * 1024);
        for (bound, filler) in [(MAX_RESULTS, "a quiet day"), (256, &*full)] {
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

        // The same bytes came again and were classed as a secret, which governs each row of them.
        stored.print_as(
            Sensitivity::Secret,
            &project,
            &[("kept", "bash", NOW - 1, &kept)],
        );
        assert_eq!(stored.found(&project, ASKED, &[]), [""; 0]);

        // A stop ends the list, and behind a list the lanes, with no text read.
        let (store, scope_id) = (&stored.store, project.scope_id());
        let listed = |budget| newest(store, budget, &scope_id, TransientTools::none(), NOW);
        let stopped = EvalBudget::new(None, std::sync::Arc::new(true.into()));
        assert_eq!(listed(&stopped).err(), Some(KernelError::Deadline));
        let (results, _) = listed(&EvalBudget::unbounded()).unwrap();
        assert_eq!(results.len(), 3);
        let reads = store.verified_object_reads_for_test();
        let read = looked_through(store, &stopped, &Question::new(ASKED), results);
        assert_eq!(read.err(), Some(KernelError::Deadline));
        assert_eq!(store.verified_object_reads_for_test(), reads);
    }
}
