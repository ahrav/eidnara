//! What [`KernelStore::changed_since`] rests on: a commit that writes a column that the reads of a served list take
//! appends a change event, or it moves the classification generation.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use rusqlite::Connection;
use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
use sha2::{Digest, Sha256};

use super::CHANGED_SINCE_SQL;
use crate::source_identity::Occurrence;
use crate::*;

const PROJECT: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

/// A table and one of its columns, as SQLite's authorizer names what a statement reads.
type Column = (String, String);

/// Each column of the store with its values in the order of the rows.
type Standing = BTreeMap<Column, Vec<String>>;

struct Step {
    name: &'static str,
    before: Standing,
    after: Standing,
    /// The change events of the step's commits, as the table holds them.
    events: i64,
    changed: bool,
    generation_moved: bool,
}

impl Step {
    /// Whether one of `columns` differs behind the step.
    fn wrote<'a>(&self, columns: impl IntoIterator<Item = &'a Column>) -> bool {
        let mut columns = columns.into_iter();
        columns.any(|column| self.before.get(column) != self.after.get(column))
    }
}

/// A store whose readers note each column that their statements read, and the writes made to it.
struct History {
    root: tempfile::TempDir,
    store: KernelStore,
    read: Arc<Mutex<BTreeSet<Column>>>,
    steps: Vec<Step>,
}

fn intent(key: &str, payload: &[u8]) -> CommitIntent {
    CommitIntent {
        producer: "changed-since-test".to_string(),
        operation_key: key.to_string(),
        request_digest: format!("{:x}", Sha256::digest(payload)),
        actor: "test".to_string(),
        cause: "proof".to_string(),
    }
}

impl History {
    fn open() -> Self {
        let root = tempfile::tempdir().unwrap();
        let store = KernelStore::open(root.path()).unwrap();
        let read = Arc::new(Mutex::new(BTreeSet::new()));
        for reader in &store.readers {
            let read = Arc::clone(&read);
            let note = move |context: AuthContext<'_>| {
                if let AuthAction::Read {
                    table_name,
                    column_name,
                } = context.action
                {
                    let column = (table_name.to_string(), column_name.to_string());
                    read.lock().unwrap().insert(column);
                }
                Authorization::Allow
            };
            reader.lock().unwrap().authorizer(Some(note)).unwrap();
        }
        Self {
            root,
            store,
            read,
            steps: Vec::new(),
        }
    }

    fn connection(&self) -> Connection {
        Connection::open(self.root.path().join("kernel.sqlite")).unwrap()
    }

    fn standing(&self) -> Standing {
        let connection = self.connection();
        let texts = |sql: &str| -> Vec<String> {
            let mut statement = connection.prepare(sql).unwrap();
            let rows = statement.query_map([], |row| row.get(0));
            rows.unwrap().map(Result::unwrap).collect()
        };
        let mut standing = Standing::new();
        for table in texts("SELECT name FROM sqlite_master WHERE type='table'") {
            for column in texts(&format!("SELECT name FROM pragma_table_info('{table}')")) {
                let values = texts(&format!(
                    "SELECT quote(\"{column}\") FROM \"{table}\" NOT INDEXED"
                ));
                standing.insert((table.clone(), column), values);
            }
            let rows = texts(&format!("SELECT quote(COUNT(*)) FROM \"{table}\""));
            standing.insert((table, String::new()), rows);
        }
        standing
    }

    /// Makes `write`, and serves the domain on each surface behind it.
    fn step(&mut self, name: &'static str, write: impl FnOnce(&KernelStore)) {
        let (before, from) = (self.standing(), self.store.egress_snapshot().unwrap());
        write(&self.store);
        let to = self.store.egress_snapshot().unwrap();
        assert!(to.tip <= from.tip + 1, "{name}: one commit a step");
        let sql = "SELECT COUNT(*) FROM change_event WHERE commit_seq>?1 AND commit_seq<=?2";
        let events = self
            .connection()
            .query_row(sql, [from.tip, to.tip], |row| row.get(0))
            .unwrap();
        self.steps.push(Step {
            name,
            before,
            after: self.standing(),
            events,
            changed: self.store.changed_since(from.tip).unwrap().1,
            generation_moved: from.classification_generation != to.classification_generation,
        });
        for surface in [Surface::AutoInject, Surface::ExplicitSearch] {
            let scope = ScopeTermFilter {
                dimension: Dimension::Project,
                value: PROJECT,
            };
            let served = self.store.visible_domain_decisions_as_of_in_scope(
                surface,
                to.tip,
                "memory",
                Some(scope),
            );
            for row in served.unwrap().rows {
                if let Some(scope_id) = row.scope_id {
                    self.store.scope_terms(&scope_id).unwrap();
                }
            }
        }
    }

    fn commit(
        &mut self,
        name: &'static str,
        write: impl FnOnce(&mut Envelope<'_>) -> Result<(), KernelError>,
    ) {
        self.step(name, |store| {
            let commit = store.commit(intent(name, b""), |envelope| {
                write(envelope)?;
                Ok(String::new())
            });
            commit.unwrap_or_else(|error| panic!("{name}: {error:?}"));
        });
    }
}

fn text(value: &str) -> String {
    value.to_string()
}

fn domain(id: &str, revision: i64) -> DomainSpec {
    DomainSpec {
        domain_id: text(id),
        object_id: format!("{id}-object"),
        name: text(id),
        source_kind: text("fixture"),
        source_id: text("domain"),
        source_revision: revision,
        sensitivity: Sensitivity::Normal,
    }
}

/// The scope of the project.
fn scope() -> ScopeSpec {
    let term = ScopeTermSpec {
        dimension: text("project"),
        operator: text("exact"),
        exact_value: Some(text(PROJECT)),
        set_values: None,
        range_start: None,
        range_end: None,
        version_range: None,
        git_oid: None,
        git_start_oid: None,
        git_end_oid: None,
        payload: None,
    };
    ScopeSpec {
        scope_id: text("scope"),
        object_id: text("scope-object"),
        domain_id: text("memory"),
        source_kind: text("fixture"),
        source_id: text("scope"),
        source_revision: 1,
        sensitivity: Sensitivity::Normal,
        terms: vec![term],
    }
}

/// A decision of the project in the memory domain. `lineage` is what a replacement has in common with its predecessor.
fn decision(object: &str, lineage: &str, revision: i64, evidence: Option<&str>) -> DecisionSpec {
    DecisionSpec {
        decision_id: format!("{object}-id"),
        object_id: text(object),
        domain_id: text("memory"),
        proposition_id: None,
        scope_id: Some(text("scope")),
        anchor_id: None,
        evidence_id: evidence.map(text),
        decision_kind: text("architecture"),
        payload: DecisionPayload {
            summary: format!("Rule of {object}."),
            rationale: String::new(),
        },
        source_kind: text("repo"),
        source_id: text(lineage),
        source_revision: revision,
        sensitivity: Sensitivity::Normal,
    }
}

fn observation(object: &str, revision: i64) -> ObservationSpec {
    ObservationSpec {
        observation_id: format!("{object}-id"),
        object_id: text(object),
        domain_id: text("memory"),
        proposition_id: None,
        scope_id: Some(text("scope")),
        anchor_id: None,
        evidence_id: None,
        observation_kind: text("note"),
        payload: ObservationPayload {
            summary: text("seen"),
            classification: text("note"),
            detail: None,
        },
        observed_at: 1,
        dependencies: Vec::new(),
        source_kind: text("repo"),
        source_id: text("observation"),
        source_revision: revision,
        sensitivity: Sensitivity::Normal,
    }
}

fn admission(object: &str, kind: EventKind) -> AdmissionRequest {
    AdmissionRequest {
        candidate_id: None,
        subject_object_id: Some(text(object)),
        source_class: Some(SourceClass::ExplicitUser),
        taint_class: Some(TaintClass::UserExplicit),
        event: AdmissionEvent {
            kind,
            trigger_object_id: None,
            approval_object_id: None,
            evidence_id: None,
            reason: text("fixture"),
        },
    }
}

/// The admission of `object` as a model's rule that the decision `approval` approves.
fn approved(object: &str) -> AdmissionRequest {
    let mut request = admission(object, EventKind::Verify);
    request.source_class = Some(SourceClass::ModelInference);
    request.taint_class = Some(TaintClass::AssistantInference);
    request.event.approval_object_id = Some(text("approval"));
    request
}

/// The admission of `object` on the code of the project.
fn trusted(object: &str, kind: EventKind) -> AdmissionRequest {
    AdmissionRequest {
        source_class: Some(SourceClass::TrustedLocalCode),
        taint_class: Some(TaintClass::CurrentCode),
        ..admission(object, kind)
    }
}

/// The ingest of `body` as the evidence `id`; under the key of an earlier one it is that one's replay.
fn artifact(key: &str, id: &str, body: &[u8], sensitivity: Sensitivity) -> ArtifactIngestRequest {
    ArtifactIngestRequest {
        intent: intent(key, body),
        payload: body.to_vec(),
        evidence_id: text(id),
        object_id: format!("{id}-object"),
        object_kind: text("evidence"),
        domain_id: text("memory"),
        source_kind: text("fixture"),
        source_id: text(id),
        source_revision: 1,
        media_type: text("text/plain"),
        retention_class: text("project"),
        retain_until: None,
        asserted_sensitivity: sensitivity,
        provider_egress: ProviderEgress::RemoteAllowed,
        provenance: None,
    }
}

/// The writes of a store, one step each, in an order in which each of them has what it needs.
fn history() -> History {
    let mut history = History::open();
    let sha = |body: &[u8]| format!("{:x}", Sha256::digest(body));

    history.commit("insert_domain", |envelope| {
        envelope.insert_domain(domain("memory", 1))
    });
    history.commit("insert_domain again", |envelope| {
        let spare = DomainSpec {
            source_id: text("spare"),
            ..domain("spare", 1)
        };
        envelope.insert_domain(spare)
    });
    history.commit("correct_domain", |envelope| {
        let corrected = DomainSpec {
            source_id: text("spare"),
            ..domain("spare-next", 2)
        };
        envelope.correct_domain("spare-object", corrected)
    });
    history.commit("retire_domain", |envelope| {
        envelope.retire_domain("spare-next-object")
    });
    history.commit("insert_scope", |envelope| {
        envelope.insert_scope(scope()).map(drop)
    });
    history.commit("insert_anchor", |envelope| {
        let anchor = AnchorSpec {
            anchor_id: text("anchor"),
            object_id: text("anchor-object"),
            domain_id: text("memory"),
            source_kind: text("fixture"),
            source_id: text("anchor"),
            source_revision: 1,
            sensitivity: Sensitivity::Normal,
            value: AnchorValue::ConfigRevision {
                revision: text("1"),
            },
        };
        envelope.insert_anchor(anchor).map(drop)
    });

    history.step("ingest_artifact", |store| {
        let request = artifact("note", "note", b"a note", Sensitivity::Normal);
        store.ingest_artifact(request).unwrap();
    });
    history.commit("insert_decision", |envelope| {
        let mut approval = decision("approval", "approval", 1, None);
        approval.decision_kind = text("adr_accepted");
        envelope.insert_decision(approval).map(drop)
    });
    history.commit("record_admission", |envelope| {
        let accepted = admission("approval", EventKind::AcceptedAdr);
        envelope.record_admission(accepted).map(drop)
    });
    history.commit("insert_attributed_decision", |envelope| {
        let attribution = DecisionAttribution {
            author: Some(text("ana")),
            applies_to: None,
        };
        let rule = decision("rule", "rule", 1, Some("note"));
        envelope
            .insert_attributed_decision(rule, attribution)
            .map(drop)
    });
    history.commit("record_admission by an approval", |envelope| {
        envelope.record_admission(approved("rule")).map(drop)
    });
    history.commit("append_decision_event", |envelope| {
        let event = DecisionEventSpec {
            event_kind: text("memory_reviewer_support"),
            payload: DecisionEventPayload {
                summary: text("supported"),
            },
            evidence_id: Some(text("note")),
            recorded_at: 1,
        };
        envelope.append_decision_event("rule-id", event).map(drop)
    });
    history.commit("record_dispute_admission", |envelope| {
        let reporter = DisputeReporter {
            source_class: SourceClass::ExplicitUser,
            taint_class: TaintClass::UserExplicit,
            event_payload: None,
            project_digest: text(PROJECT),
            harness: text("pi"),
            session_id: text("session"),
        };
        let mut disputed = approved("rule");
        disputed.event.kind = EventKind::MarkDisputed;
        disputed.event.approval_object_id = None;
        envelope
            .record_dispute_admission(disputed, &reporter)
            .map(drop)
    });
    history.commit("correct_decision", |envelope| {
        let corrected = decision("rule-2", "rule", 2, Some("note"));
        envelope.correct_decision("rule", corrected).map(drop)
    });
    history.commit("supersede_decision", |envelope| {
        let successor = decision("rule-3", "rule", 3, Some("note"));
        envelope.supersede_decision("rule-2", successor).map(drop)
    });
    history.commit("insert_observation", |envelope| {
        envelope
            .insert_observation(observation("seen", 1))
            .map(drop)
    });
    history.commit("correct_observation", |envelope| {
        let corrected = observation("seen-2", 2);
        envelope.correct_observation("seen", corrected).map(drop)
    });
    history.commit("retire_observation", |envelope| {
        envelope.retire_observation("seen-2").map(drop)
    });
    history.commit("revoke_approval", |envelope| {
        envelope.revoke_approval("approval", "withdrawn").map(drop)
    });

    let (page, page_digest) = ("the text of a page", sha(b"the text of a page"));
    history.step("ingest_exact_artifact", |store| {
        let request = artifact("page", "page", page.as_bytes(), Sensitivity::Normal);
        store.ingest_exact_artifact(request).unwrap();
    });
    history.commit("publish_source_descriptor", |envelope| {
        let request = SourceDescriptorRequest {
            occurrence: Occurrence {
                class: "promoted_memory",
                identity: &[("decision_object_id", "rule-3")],
                revision: "1",
                representation: "summary",
                span: None,
            },
            source_policy: SourceDescriptorPolicy::Native,
            domain_id: "memory",
            scope_id: Some("scope"),
            evidence_id: "page",
            artifact_digest: &page_digest,
            buffer: page,
            sensitivity: Sensitivity::Normal,
            observed_at: 1,
            expected_head: None,
            outcome: None,
        };
        envelope.publish_source_descriptor(&request).unwrap();
        Ok(())
    });
    history.commit("record_claim_causality", |envelope| {
        let request = ClaimCausalityRequest {
            subject_object_id: "rule-3",
            subject_revision: 3,
            evidence: CausalEvidence::DirectObservation {
                acquisition_evidence_id: text("page"),
                artifact_digest: page_digest.clone(),
            },
            observed_at: 1,
        };
        envelope.record_claim_causality(&request).unwrap();
        Ok(())
    });
    let body = b"a file of the project";
    history.step("ingest_exact_artifact of a file", |store| {
        let mut request = artifact("file", "file", body, Sensitivity::Sensitive);
        request.source_kind = text("local_file");
        request.source_id = text("a.txt");
        request.retention_class = text(crate::cas::MEMORY_REVIEWER_CAPTURE_RETENTION_CLASS);
        request.retain_until = Some(crate::current_time_ms() + 600_000);
        request.provider_egress = ProviderEgress::LocalOnly;
        store.ingest_exact_artifact(request).unwrap();
    });
    history.commit("record_local_file_capture", |envelope| {
        envelope.record_local_file_capture(&LocalFileCaptureRequest {
            project_digest: PROJECT,
            relative_path: "a.txt",
            captured_at: 1,
            domain_id: "memory",
            scope_id: None,
            evidence_id: "file",
            artifact_digest: &sha(body),
            byte_length: body.len() as u64,
        })?;
        Ok(())
    });
    history.step(STAGE, |store| {
        let candidate = StagingCandidateSpec {
            extraction_run_id: text("run"),
            candidate_id: text("candidate"),
            extractor: text("fixture"),
            source_kind: text("repo"),
            source_id: text("candidate"),
            source_revision: 1,
            candidate_kind: text("domain"),
            payload: text("candidate"),
            provenance: Some(RepositoryProvenance {
                repository_id: text("repo"),
                revision: text("abc123"),
            }),
            recorded_at: crate::current_time_ms(),
            lease_expires_at: crate::current_time_ms() + 600_000,
        };
        store.stage_candidate(candidate).unwrap();
    });
    history.commit("insert_observation of code", |envelope| {
        let mut code = observation("code", 1);
        code.observation_kind = text("code_present");
        code.source_id = text("candidate");
        envelope.insert_observation(code).map(drop)
    });
    history.commit("admit_domain_candidate", |envelope| {
        let mut request = trusted("", EventKind::CodeObserved);
        request.subject_object_id = None;
        request.event.trigger_object_id = Some(text("code"));
        request.candidate_id = Some(text("candidate"));
        let admitted = AdmissionDomainSpec {
            domain_id: text("admitted"),
            object_id: text("admitted-object"),
            name: text("candidate"),
        };
        envelope.admit_domain_candidate(request, admitted).map(drop)
    });
    history.commit("supersede_domain", |envelope| {
        let successor = AdmissionDomainSpec {
            domain_id: text("admitted-next"),
            object_id: text("admitted-next-object"),
            name: text("next"),
        };
        let request = trusted("admitted-object", EventKind::Replace);
        envelope.supersede_domain(request, successor).map(drop)
    });

    history.step("a replayed ingest that tightens live evidence", |store| {
        let request = artifact("note", "note", b"a note", Sensitivity::Secret);
        store.ingest_artifact(request).unwrap();
    });
    for id in ["old", "twin"] {
        history.step(id, |store| {
            let request = artifact(id, id, b"a page of two rows", Sensitivity::Normal);
            store.ingest_artifact(request).unwrap();
        });
    }
    history.commit("retire_evidence", |envelope| {
        envelope.retire_evidence("old-object").map(drop)
    });
    history.step(FORGET, |store| {
        let commit = store.commit(intent(FORGET, b""), |envelope| {
            assert!(store.forget_artifact_address(envelope, "old-object")?);
            Ok(String::new())
        });
        commit.unwrap();
    });
    let gone = b"a deleted text";
    history.step("gone", |store| {
        let request = artifact("gone", "gone", gone, Sensitivity::Normal);
        store.ingest_artifact(request).unwrap();
    });
    let deletion = |key: &str, body: &[u8], kind| {
        let audit = (kind == ArtifactDeletionKind::Purge).then(|| text("made up"));
        ArtifactDeletionRequest {
            intent: intent(key, b""),
            identity: ArtifactDeletionIdentity::Digest(sha(body)),
            kind,
            operator_id: audit.clone(),
            target_locator: audit.clone(),
            reason: audit,
            deleted_at: 1,
        }
    };
    history.step("delete_artifact", |store| {
        let deletion = deletion("delete", gone, ArtifactDeletionKind::Delete);
        store.delete_artifact(deletion).unwrap();
    });
    history.step("purge_artifact", |store| {
        let deletion = deletion("purge", b"a page of two rows", ArtifactDeletionKind::Purge);
        store.delete_artifact(deletion).unwrap();
    });
    history.step(TIGHTEN_NO_LIVE, |store| {
        let request = artifact("gone", "gone", gone, Sensitivity::Secret);
        store.ingest_artifact(request).unwrap();
    });

    history.commit("insert_use_outcome", |envelope| {
        let served = ["rule-3"];
        let serve = UseOutcomeSpec {
            project_digest: text(PROJECT),
            harness: text("pi"),
            session_id: text("session"),
            served_set_digest: crate::served_set_digest(served),
            composition_revision: 1,
            served_commit_seq: envelope.commit_seq() - 1,
            session_role: SessionRole::Primary,
            recorded_at: crate::current_time_ms(),
            decision_object_ids: served.map(text).to_vec(),
        };
        envelope.insert_use_outcome(serve).map(drop)
    });
    history.commit("mark_use_outcomes_deleted", |envelope| {
        let marked = envelope.mark_use_outcomes_deleted(PROJECT, "pi", "session", 2)?;
        assert_eq!(marked, 1);
        Ok(())
    });
    history.commit("an empty commit", |_| Ok(()));

    history.commit("retire_decision", |envelope| {
        envelope.retire_decision("rule-3").map(drop)
    });
    history.commit("remediate_text", |envelope| {
        let object_id = text("rule-3");
        let target = RemediationTarget::DecisionPayload { object_id };
        envelope.remediate_text(target, "operator", 1)
    });
    history.commit("insert_decision again", |envelope| {
        envelope
            .insert_decision(decision("last", "last", 1, None))
            .map(drop)
    });
    history.commit("remediate_project", |envelope| {
        let project = ProjectScope::new(PROJECT)?;
        assert!(envelope.remediate_project(&project, None, "operator", 1)? > 0);
        Ok(())
    });
    history
}

const STAGE: &str = "stage_candidate";
const FORGET: &str = "forget_artifact_address";
const TIGHTEN_NO_LIVE: &str = "a replayed ingest that tightens evidence none of which is live";

/// The rule that a kept list of served rows is carried by, one commit a step, for the writes that these steps make. The
/// columns are the ones that SQLite reports for the statements that serve a domain, the check of its approvals and the
/// load of a scope's terms, so where they come to read another column, the writes of it in these steps are held to the
/// rule too. A read that names no column of a table is compared by its number of rows. The test rejects a write path that
/// pushes no change, and a range read that passes over one.
///
/// Two writes of a column that they read append no event and move the generation: one tightens the class of retired
/// evidence, and one overwrites a retired row's address. A staged candidate, a serve, its deletion and an empty commit
/// write nothing that they read.
///
/// Three writes that no step makes append no event. For two of them the test holds that no statement reads their columns:
/// a review hold moves `evidence_meta.retain_until`, and the end of an old staging run empties
/// `admission_decisions.candidate_id`. The third is of a column that the statements read: a forget overwrites the address
/// in `observations.observation_payload` of each source descriptor that cites its row, in the commit that overwrites the
/// row's own. That commit moves the generation, which the test holds of the forget that a step makes, so a kept list ends
/// on it all the same. In a build for tests alone, `insert_admission_observation_for_test` writes an observation with no
/// event of its own.
#[test]
fn a_commit_that_writes_what_the_serving_statements_read_appends_a_change_event() {
    let history = history();
    let mut read = history.read.lock().unwrap().clone();
    // The rows of a store, without the tip and the events that a kept list is asked by.
    let stored = &history.steps[0].before;
    let asked_by = ["commit_log", "change_event", "writer_fence"];
    read.retain(|column| stored.contains_key(column) && !asked_by.contains(&column.0.as_str()));

    // One column that the check of an approval alone reads, and one that the load of a scope's terms alone reads.
    for (table, column) in [
        ("evidence_meta", "invalidated_commit_seq"),
        ("scope_term", "version_range"),
    ] {
        assert!(read.contains(&(text(table), text(column))), "{column}");
    }
    for (table, column) in [
        ("evidence_meta", "retain_until"),
        ("admission_decisions", "candidate_id"),
    ] {
        assert!(!read.contains(&(text(table), text(column))), "{column}");
    }

    for step in &history.steps {
        let name = step.name;
        assert_eq!(step.changed, step.events > 0, "{name}");
        assert!(
            !step.wrote(&read) || step.changed || step.generation_moved,
            "{name}"
        );
    }
    let silent = history.steps.iter().filter(|step| !step.changed);
    let silent: Vec<(&str, bool, bool)> = silent
        .map(|step| (step.name, step.wrote(&read), step.generation_moved))
        .collect();
    assert_eq!(
        silent,
        [
            (STAGE, false, false),
            (FORGET, true, true),
            (TIGHTEN_NO_LIVE, true, true),
            ("insert_use_outcome", false, false),
            ("mark_use_outcomes_deleted", false, false),
            ("an empty commit", false, false),
        ]
    );
    // The statements read the payload that a forget overwrites where a descriptor cites its row, and behind the commit
    // of a forget the generation has moved.
    let payload = (text("observations"), text("observation_payload"));
    let forget = history.steps.iter().find(|step| step.name == FORGET);
    assert!(read.contains(&payload) && forget.unwrap().generation_moved);

    // Each table that the statements read is written in some step, so none is compared with itself alone.
    let tables: BTreeSet<&str> = read.iter().map(|(table, _)| table.as_str()).collect();
    for table in tables {
        let columns = read.iter().filter(|column| column.0 == table);
        let written = |step: &Step| step.wrote(columns.clone());
        assert!(history.steps.iter().any(written), "{table}");
    }
}

/// A change is told for the commits behind the first alone, and the look at them is a seek on the events' primary key.
#[test]
fn a_change_is_told_for_the_commits_behind_the_one_that_is_asked_of() {
    let mut history = History::open();
    history.commit("empty", |_| Ok(()));
    history.commit("change", |envelope| {
        envelope.insert_domain(domain("memory", 1))
    });
    history.commit("empty again", |_| Ok(()));
    let changed = |after| history.store.changed_since(after).unwrap();
    assert_eq!(
        [0, 1, 2, 3].map(|after| changed(after).1),
        [true, true, false, false]
    );
    assert_eq!(changed(1).0, history.store.egress_snapshot().unwrap());

    let connection = history.connection();
    let sql = format!("EXPLAIN QUERY PLAN {CHANGED_SINCE_SQL}");
    let mut plan = connection.prepare(&sql).unwrap();
    let steps = plan.query_map([1], |row| row.get::<_, String>("detail"));
    let steps: Vec<String> = steps.unwrap().map(Result::unwrap).collect();
    assert!(
        steps
            .iter()
            .any(|step| step.starts_with("SEARCH change_event")
                && step.contains(" sqlite_autoindex_change_event_1 (commit_seq>?)")),
        "{steps:?}"
    );
}

/// The tip and the answer are of one snapshot: a tip behind `after` is answered with the change that moved it, and a tip
/// at `after` without one. A look runs once for each step of SQLite's machine in it, and a change commits at that step, so
/// each place between two of its reads is met. It rejects a tip and a range that are read one after the other.
#[test]
fn the_tip_and_the_look_at_the_events_are_of_one_snapshot() {
    use std::sync::atomic::{AtomicI64, Ordering};
    let root = tempfile::tempdir().unwrap();
    let store = Arc::new(KernelStore::open(root.path()).unwrap());
    // The steps left until the change commits; below 0 it has been made.
    let left = Arc::new(AtomicI64::new(i64::MAX));
    let commits = Arc::new(AtomicI64::new(0));
    for reader in &store.readers {
        let writer = Arc::downgrade(&store);
        let (left, commits) = (Arc::clone(&left), Arc::clone(&commits));
        let step = move || {
            if left.fetch_sub(1, Ordering::SeqCst) == 0 {
                let store = writer.upgrade().unwrap();
                let id = format!("domain-{}", commits.fetch_add(1, Ordering::SeqCst));
                let commit = store.commit(intent(&id, b""), |envelope| {
                    envelope.insert_domain(domain(&id, 1))?;
                    Ok(String::new())
                });
                commit.unwrap();
            }
            false
        };
        let reader = reader.lock().unwrap();
        reader.progress_handler(1, Some(step)).unwrap();
    }
    let (mut moved, mut stood) = (0, 0);
    for place in 0.. {
        let after = store.tip().unwrap();
        left.store(place, Ordering::SeqCst);
        let (now, changed) = store.changed_since(after).unwrap();
        let made = left.swap(i64::MAX, Ordering::SeqCst) < 0;
        assert_eq!(store.tip().unwrap(), after + i64::from(made), "{place}");
        assert_eq!(changed, now.tip > after, "{place}: {after} to {}", now.tip);
        if !made {
            break;
        }
        if changed { moved += 1 } else { stood += 1 }
    }
    assert!(moved > 0 && stood > 0, "{moved} moved, {stood} stood");
}

/// A classification change that overlaps the look at the events leaves the answer without a generation, so that no list
/// is taken on it. It rejects a generation that is read with the tip alone.
#[test]
fn a_classification_change_inside_the_look_leaves_no_generation() {
    let root = tempfile::tempdir().unwrap();
    let store = Arc::new(KernelStore::open(root.path()).unwrap());
    let before = store.classification_generation().unwrap();
    // SQLite asks the authorizer as it prepares the statement of the events, so the change is made ahead of that read.
    for reader in &store.readers {
        let changing = Arc::downgrade(&store);
        let change = move |context: AuthContext<'_>| {
            if let AuthAction::Read { table_name, .. } = context.action
                && table_name == "change_event"
            {
                let changing = changing.upgrade().unwrap();
                let generation = &changing.classification_generation;
                generation.store(before + 2, std::sync::atomic::Ordering::SeqCst);
            }
            Authorization::Allow
        };
        reader.lock().unwrap().authorizer(Some(change)).unwrap();
    }
    let (now, changed) = store.changed_since(0).unwrap();
    assert_eq!((now.classification_generation, changed), (None, false));
    assert_eq!(store.classification_generation(), Some(before + 2));
}

/// A project's own class hides a rule that rests on the same bytes. Once the row that gave the class is forgotten, a fresh
/// read delivers the rule again, so no list that was read ahead of that commit stands: its commit appends no event and
/// moves the generation. A forget that is rolled back shows nothing.
#[test]
fn a_forgotten_address_that_shows_a_hidden_rule_moves_the_generation() {
    let mut history = History::open();
    history.commit("domain", |envelope| {
        envelope.insert_domain(domain("memory", 1))
    });
    history.commit("scope", |envelope| envelope.insert_scope(scope()).map(drop));
    let (store, body) = (Arc::new(history.store), b"made-up bytes of two rows");
    let unnamed = artifact("unnamed", "unnamed", body, Sensitivity::Normal);
    store.ingest_artifact(unnamed).unwrap();
    let commit = |key: &str, write: &dyn Fn(&mut Envelope<'_>) -> Result<(), KernelError>| {
        store.commit(intent(key, b""), |envelope| {
            write(envelope).map(|()| String::new())
        })
    };
    let rule = |envelope: &mut Envelope<'_>| {
        envelope.insert_decision(decision("rule", "rule", 1, Some("unnamed")))?;
        let adr = admission("rule", EventKind::AcceptedAdr);
        envelope.record_admission(adr).map(drop)
    };
    commit("rule", &rule).unwrap();
    let is_served = || {
        let (surface, tip) = (Surface::ExplicitSearch, store.tip().unwrap());
        let served = store.visible_domain_decisions_as_of_in_scope(surface, tip, "memory", None);
        !served.unwrap().rows.is_empty()
    };
    assert!(is_served());
    let mut own = artifact("own", "own", body, Sensitivity::Secret);
    own.intent.operation_key = format!("{PROJECT}:artifact_ingest:own");
    let project = ProjectScope::new(PROJECT).unwrap();
    store.ingest_artifact_held_by(own, &project).unwrap();
    commit("retire", &|envelope| {
        envelope.retire_evidence("own-object").map(drop)
    })
    .unwrap();
    assert!(!is_served());

    let (after, before) = (
        store.tip().unwrap(),
        store.classification_generation().unwrap(),
    );
    let forget = |envelope: &mut Envelope<'_>| {
        assert!(store.forget_artifact_address(envelope, "own-object")?);
        Ok(())
    };
    let undone = |envelope: &mut Envelope<'_>| forget(envelope).and(Err(KernelError::NotFound));
    assert_eq!(commit("undone", &undone), Err(KernelError::NotFound));
    assert!(!is_served());
    commit("forget", &forget).unwrap();
    assert!(is_served());
    let (now, changed) = store.changed_since(after).unwrap();
    assert!(!changed);
    assert!(
        now.classification_generation
            .is_some_and(|now| now > before)
    );
}
