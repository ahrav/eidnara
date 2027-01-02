//! The kernel's occurrence encoder is compared with the golden identifiers the
//! construction fixtures carry, and descriptors publish through a real store
//! with an independent ledger of identities, revisions, and bytes.

#![cfg(feature = "test-support")]

use std::collections::BTreeMap;
use std::path::Path;

use kernel::source_identity::{
    HARNESSES, Occurrence, OccurrenceClass, OccurrenceRefusal, Span, encode, payload_id, select,
    validate_span,
};
use kernel::{
    ArtifactIngestRequest, CommitIntent, DomainSpec, KernelError, KernelStore, ProviderEgress,
    RemediationTarget, RepositoryProvenance, SOURCE_DESCRIPTOR_KIND, Sensitivity,
    SourceDescriptorDetail, SourceDescriptorError, SourceDescriptorRequest, descriptor_object_id,
};
use serde_json::Value;
use sha2::{Digest, Sha256};

const DOMAIN: &str = "domain";
const SCOPE: &str = "project:a";
const CONSUMER: &str = "probe";

fn fixture(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/search-projection")
        .join(name);
    serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap()
}

fn record_span(record: &Value) -> Option<Span> {
    let span = record.get("span")?.as_array()?;
    Some(Span {
        start: span.first()?.as_u64()?,
        end: span.get(1)?.as_u64()?,
    })
}

/// Encodes a fixture record the way a producer would, reporting the fixture's
/// refusal name for the shapes the fixture format can express and the kernel
/// encoder cannot see (a payload that is not a string, a span that is not two
/// unsigned integers).
/// `(occurrence_id, lineage_id, payload_id)` for a fixture record.
fn encode_record(record: &Value) -> Result<(String, String, String), &'static str> {
    // Identity values that are not strings are dropped, so the encoder
    // reports them as missing fields; a class the encoder does not know is
    // still refused first.
    let identity: Vec<(String, String)> = record["identity"]
        .as_object()
        .map(|identity| {
            identity
                .iter()
                .filter_map(|(name, value)| Some((name.clone(), value.as_str()?.to_owned())))
                .collect()
        })
        .unwrap_or_default();
    let identity: Vec<(&str, &str)> = identity
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();
    let occurrence = Occurrence {
        class: record["class"].as_str().unwrap_or(""),
        identity: &identity,
        revision: record["revision"].as_str().unwrap_or(""),
        representation: record["representation"].as_str().unwrap_or(""),
        span: None,
    };
    let payload = record["payload"].as_str().ok_or("payload_not_string")?;
    let span = match record.get("span") {
        None | Some(Value::Null) => None,
        Some(span) => {
            let bounds = span.as_array().ok_or("malformed_span")?;
            if bounds.len() != 2 || !bounds.iter().all(Value::is_u64) {
                return Err("malformed_span");
            }
            record_span(record)
        }
    };
    let encoded =
        encode(&Occurrence { span, ..occurrence }, payload).map_err(OccurrenceRefusal::name)?;
    Ok((
        encoded.occurrence_id,
        encoded.lineage_id,
        payload_id(select(encoded.span, payload)),
    ))
}

#[test]
fn the_kernel_encoder_matches_golden_identifiers_and_string_payload_refusals() {
    let fixtures = fixture("source-identity-fixtures.json");
    let contracts = fixture("construction-contracts.json");
    assert_eq!(
        contracts["tuple_encoding"]["version_byte"]
            .as_u64()
            .unwrap(),
        u64::from(kernel::source_identity::OCCURRENCE_ENCODING_VERSION)
    );
    for class in OccurrenceClass::ALL {
        let spec = &contracts["classes"][class.code()];
        let fields: Vec<&str> = spec["identity_fields"]
            .as_array()
            .unwrap()
            .iter()
            .map(|field| field.as_str().unwrap())
            .collect();
        assert_eq!(
            class.identity_fields(),
            fields.as_slice(),
            "{}",
            class.code()
        );
        let representations: Vec<&str> = spec["representations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|field| field.as_str().unwrap())
            .collect();
        assert_eq!(class.representations(), representations.as_slice());
    }
    let matrix = fixture("witness-matrix.json");
    let harnesses: Vec<&str> = matrix["harnesses"]
        .as_array()
        .unwrap()
        .iter()
        .map(|harness| harness.as_str().unwrap())
        .collect();
    assert_eq!(HARNESSES.as_slice(), harnesses.as_slice());

    let mut encoded: BTreeMap<String, (String, String, String)> = BTreeMap::new();
    for record in fixtures["records"].as_array().unwrap() {
        let id = record["id"].as_str().unwrap();
        let (occurrence_id, lineage_id, payload_id) =
            encode_record(record).unwrap_or_else(|refusal| panic!("{id} refused: {refusal}"));
        assert_eq!(occurrence_id, record["expected_occurrence_id"], "{id}");
        assert_eq!(lineage_id, record["expected_lineage_id"], "{id}");
        assert_eq!(payload_id, record["expected_payload_id"], "{id}");
        encoded.insert(id.to_owned(), (occurrence_id, lineage_id, payload_id));
    }
    let expectations = &fixtures["expectations"];
    for pair in expectations["distinct_occurrences"].as_array().unwrap() {
        let (a, b) = (pair[0].as_str().unwrap(), pair[1].as_str().unwrap());
        assert_ne!(encoded[a].0, encoded[b].0, "{a}/{b}");
    }
    for pair in expectations["equal_occurrences"].as_array().unwrap() {
        let (a, b) = (pair[0].as_str().unwrap(), pair[1].as_str().unwrap());
        assert_eq!(encoded[a], encoded[b], "{a}/{b} are one occurrence");
    }
    for pair in expectations["equal_lineages"].as_array().unwrap() {
        let (a, b) = (pair[0].as_str().unwrap(), pair[1].as_str().unwrap());
        assert_eq!(encoded[a].1, encoded[b].1, "{a}/{b} lineage");
    }
    for pair in expectations["distinct_lineages"].as_array().unwrap() {
        let (a, b) = (pair[0].as_str().unwrap(), pair[1].as_str().unwrap());
        assert_ne!(encoded[a].1, encoded[b].1, "{a}/{b} lineage");
    }
    let occurrence_ids: std::collections::BTreeSet<&str> =
        encoded.values().map(|ids| ids.0.as_str()).collect();
    for ids in encoded.values() {
        assert!(
            !occurrence_ids.contains(ids.1.as_str()),
            "a lineage id equals an occurrence id"
        );
    }
    for pair in expectations["equal_payloads"].as_array().unwrap() {
        let (a, b) = (pair[0].as_str().unwrap(), pair[1].as_str().unwrap());
        assert_eq!(encoded[a].2, encoded[b].2, "{a}/{b}");
    }
    let precedence: Vec<&str> = fixtures["refusal_precedence"]
        .as_array()
        .unwrap()
        .iter()
        .map(|name| name.as_str().unwrap())
        .collect();
    let kernel_names: Vec<&str> = OccurrenceRefusal::ALL.iter().map(|r| r.name()).collect();
    // The fixture format has one refusal the kernel encoder never sees: a
    // payload that is not a string is a shape a typed request cannot express.
    let expected: Vec<&str> = precedence
        .iter()
        .copied()
        .filter(|name| *name != "payload_not_string")
        .collect();
    assert_eq!(kernel_names, expected);
    for record in fixtures["invalid_records"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|record| record["payload"].is_string())
    {
        let id = record["id"].as_str().unwrap();
        let expected = record["expected_refusal"].as_str().unwrap();
        match encode_record(record) {
            Ok(_) => panic!("{id} was accepted; expected {expected}"),
            Err(refusal) => assert_eq!(refusal, expected, "{id}"),
        }
    }
}

fn intent(key: &str) -> CommitIntent {
    CommitIntent {
        producer: "kernel-source-descriptor-test".to_string(),
        operation_key: key.to_string(),
        request_digest: format!("{:x}", Sha256::digest(key.as_bytes())),
        actor: "test".to_string(),
        cause: "proof".to_string(),
    }
}

struct Fixture {
    root: tempfile::TempDir,
    store: KernelStore,
}

#[derive(Debug)]
enum Published {
    Committed {
        outcome: kernel::SourceDescriptorOutcome,
        seq: i64,
    },
    Replayed {
        object_id: String,
        seq: i64,
    },
    Refused(SourceDescriptorError),
}

impl Fixture {
    fn open() -> Self {
        let root = tempfile::tempdir().unwrap();
        let store = KernelStore::open(root.path()).unwrap();
        store
            .commit(intent("seed"), |envelope| {
                envelope.insert_domain(DomainSpec {
                    domain_id: DOMAIN.to_string(),
                    object_id: "domain-object".to_string(),
                    name: "fixture".to_string(),
                    source_kind: "fixture".to_string(),
                    source_id: DOMAIN.to_string(),
                    source_revision: 1,
                    sensitivity: Sensitivity::Normal,
                })?;
                envelope.insert_scope(kernel::ScopeSpec {
                    scope_id: SCOPE.to_string(),
                    object_id: SCOPE.to_string(),
                    source_id: SCOPE.to_string(),
                    domain_id: DOMAIN.to_string(),
                    source_kind: "kernel_route".to_string(),
                    source_revision: 1,
                    sensitivity: Sensitivity::Normal,
                    terms: vec![kernel::ScopeTermSpec {
                        dimension: kernel::Dimension::Project.as_str().to_string(),
                        operator: "exact".to_string(),
                        exact_value: Some("a".repeat(64)),
                        ..kernel::ScopeTermSpec::default()
                    }],
                })?;
                envelope.register_outbox_consumer(CONSUMER, 1)?;
                Ok(String::new())
            })
            .unwrap();
        Self { root, store }
    }

    /// The change kinds and replaced objects the commit `seq` published to the
    /// outbox, in ordinal order, with every payload byte checked against
    /// `forbidden` text.
    fn outbox_changes(&self, seq: i64, forbidden: &[&str]) -> Vec<(String, Option<String>)> {
        let page = self
            .store
            .read_complete_commits(
                &kernel::CommitReadRequest {
                    consumer_id: CONSUMER.to_string(),
                    incarnation: self.store.capture_commit_read_target().unwrap().incarnation,
                    after_commit: seq - 1,
                    through_commit: seq,
                },
                kernel::CommitPageBounds {
                    max_commits: 1.try_into().unwrap(),
                    max_rows: 64.try_into().unwrap(),
                    max_payload_bytes: (1 << 20).try_into().unwrap(),
                },
            )
            .unwrap();
        assert_eq!(page.commits.len(), 1);
        page.commits[0]
            .rows
            .iter()
            .map(|row| {
                let text = String::from_utf8(row.payload.clone()).unwrap();
                for needle in forbidden {
                    assert!(!text.contains(needle), "outbox payload carries {needle:?}");
                }
                let payload: Value = serde_json::from_str(&text).unwrap();
                (
                    payload["change_kind"].as_str().unwrap().to_owned(),
                    payload["replaced_object_id"].as_str().map(str::to_owned),
                )
            })
            .collect()
    }

    /// Retains `text` exactly and returns `(evidence_id, digest)`.
    fn retain(&self, key: &str, text: &str) -> (String, String) {
        let handle = self
            .store
            .ingest_exact_artifact(ArtifactIngestRequest {
                intent: intent(&format!("artifact-{key}")),
                payload: text.as_bytes().to_vec(),
                evidence_id: format!("evidence-{key}"),
                object_id: format!("evidence-object-{key}"),
                object_kind: "evidence".to_string(),
                domain_id: DOMAIN.to_string(),
                source_kind: "tool_output".to_string(),
                source_id: format!("native/{key}"),
                source_revision: 1,
                media_type: "text/plain".to_string(),
                retention_class: "canonical".to_string(),
                retain_until: None,
                asserted_sensitivity: Sensitivity::Normal,
                provider_egress: ProviderEgress::RemoteAllowed,
                provenance: Some(RepositoryProvenance {
                    repository_id: "repo".to_string(),
                    revision: "abc123".to_string(),
                }),
            })
            .unwrap();
        (handle.evidence_id, handle.digest)
    }

    fn publish(
        &self,
        key: &str,
        request: &SourceDescriptorRequest<'_>,
    ) -> Result<(kernel::SourceDescriptorOutcome, i64, bool), SourceDescriptorError> {
        match self.publish_outcome(key, request) {
            Published::Committed { outcome, seq } => Ok((outcome, seq, false)),
            Published::Replayed { object_id, seq } => Ok((
                kernel::SourceDescriptorOutcome {
                    object_id,
                    occurrence_id: String::new(),
                    lineage_id: String::new(),
                    payload_id: String::new(),
                    replaced_object_id: None,
                },
                seq,
                true,
            )),
            Published::Refused(error) => Err(error),
        }
    }

    /// Runs one publication commit and reports which of the three things
    /// happened. A replayed intent never runs the operation, so the only
    /// evidence of the earlier publication is the receipt.
    fn publish_outcome(&self, key: &str, request: &SourceDescriptorRequest<'_>) -> Published {
        let mut outcome = None;
        let receipt = self.store.commit(intent(key), |envelope| {
            let published = envelope.publish_source_descriptor(request);
            let result = match &published {
                Ok(published) => Ok(published.object_id.clone()),
                Err(SourceDescriptorError::Kernel(error)) => Err(*error),
                Err(_) => Err(KernelError::InvalidInput),
            };
            outcome = Some(published);
            result
        });
        match (outcome, receipt) {
            (Some(Ok(outcome)), Ok(receipt)) => {
                assert!(!receipt.replayed);
                Published::Committed {
                    outcome,
                    seq: receipt.commit_seq,
                }
            }
            (None, Ok(receipt)) => {
                assert!(receipt.replayed, "the operation ran but left no outcome");
                Published::Replayed {
                    object_id: receipt.result,
                    seq: receipt.commit_seq,
                }
            }
            (Some(Err(error)), Err(_)) => Published::Refused(error),
            (outcome, receipt) => panic!("inconsistent publication: {outcome:?} {receipt:?}"),
        }
    }

    fn detail(&self, object_id: &str) -> Option<SourceDescriptorDetail> {
        let snapshot = self.store.slice_as_of(self.store.tip().unwrap()).unwrap();
        snapshot
            .observations
            .iter()
            .find(|row| row.object_id == object_id)
            .map(|row| {
                assert_eq!(row.observation_kind, SOURCE_DESCRIPTOR_KIND);
                serde_json::from_str(row.payload.detail.as_deref().unwrap()).unwrap()
            })
    }

    fn live(&self, object_id: &str) -> Option<bool> {
        let (_, states) = self.store.object_states(&[object_id.to_string()]).unwrap();
        states[0]
            .as_ref()
            .map(|state| state.object.invalidated_commit_seq.is_none())
    }

    fn publish_batch(
        &self,
        key: &str,
        requests: &[SourceDescriptorRequest<'_>],
    ) -> Result<Vec<kernel::SourceDescriptorOutcome>, SourceDescriptorError> {
        let mut outcome = None;
        let receipt = self.store.commit(intent(key), |envelope| {
            let published = envelope.publish_source_descriptors(requests);
            let result = match &published {
                Ok(_) => Ok(String::new()),
                Err(SourceDescriptorError::Kernel(error)) => Err(*error),
                Err(_) => Err(KernelError::InvalidInput),
            };
            outcome = Some(published);
            result
        });
        let outcome = outcome.expect("the operation ran");
        assert_eq!(outcome.is_ok(), receipt.is_ok());
        outcome
    }

    fn descriptor_object_ids_at_tip(&self) -> Vec<String> {
        let snapshot = self.store.slice_as_of(self.store.tip().unwrap()).unwrap();
        snapshot
            .observations
            .iter()
            .filter(|row| row.observation_kind == SOURCE_DESCRIPTOR_KIND)
            .map(|row| row.object_id.clone())
            .collect()
    }
}

fn message<'a>(identity: &'a [(&'a str, &'a str)], revision: &'a str) -> Occurrence<'a> {
    Occurrence {
        class: "messages",
        identity,
        revision,
        representation: "text",
        span: None,
    }
}

const MSG_A: &[(&str, &str)] = &[
    ("project_id", "proj-a"),
    ("harness", "opencode"),
    ("session_id", "sess-01"),
    ("message_id", "msg-001"),
    ("block_index", "0"),
];
const MSG_B: &[(&str, &str)] = &[
    ("project_id", "proj-a"),
    ("harness", "opencode"),
    ("session_id", "sess-01"),
    ("message_id", "msg-002"),
    ("block_index", "0"),
];
const TOOL: &[(&str, &str)] = &[
    ("project_id", "proj-a"),
    ("harness", "pi"),
    ("session_id", "sess-01"),
    ("parent_message_id", "msg-002"),
    ("tool_call_id", "call-9"),
    ("result_revision", "1"),
    ("block_index", "0"),
];

fn request<'a>(
    occurrence: Occurrence<'a>,
    evidence: &'a (String, String),
    buffer: &'a str,
) -> SourceDescriptorRequest<'a> {
    SourceDescriptorRequest {
        occurrence,
        source_policy: kernel::SourceDescriptorPolicy::Native,
        domain_id: DOMAIN,
        scope_id: Some(SCOPE),
        evidence_id: &evidence.0,
        artifact_digest: &evidence.1,
        buffer,
        sensitivity: Sensitivity::Normal,
        observed_at: 1,
        expected_head: None,
        outcome: None,
    }
}

#[test]
fn descriptors_match_an_independent_ledger_and_identical_text_stays_distinct() {
    let fixture = Fixture::open();
    let text = "Deploy failed";
    let evidence = fixture.retain("shared", text);
    let tool_text = "error: line 1\r\nwarning: naïve 日本語 🎉\r\n";
    let tool_evidence = fixture.retain("tool", tool_text);
    let span = Some(Span { start: 0, end: 13 });

    // The ledger: what the test expects each publication to produce, computed
    // from the fixture's own inputs.
    let expected_a = encode(&message(MSG_A, "1"), text).unwrap();
    let expected_b = encode(&message(MSG_B, "1"), text).unwrap();
    let expected_tool = encode(
        &Occurrence {
            class: "raw_tool_spans",
            identity: TOOL,
            revision: "1",
            representation: "tool_output",
            span,
        },
        tool_text,
    )
    .unwrap();
    assert_ne!(expected_a.occurrence_id, expected_b.occurrence_id);
    assert_eq!(payload_id(text.as_bytes()), evidence.1);

    let (a, seq_a, _) = fixture
        .publish("a", &request(message(MSG_A, "1"), &evidence, text))
        .unwrap();
    let (b, _, _) = fixture
        .publish("b", &request(message(MSG_B, "1"), &evidence, text))
        .unwrap();
    let tool_request = SourceDescriptorRequest {
        occurrence: Occurrence {
            class: "raw_tool_spans",
            identity: TOOL,
            revision: "1",
            representation: "tool_output",
            span,
        },
        ..request(message(MSG_A, "1"), &tool_evidence, tool_text)
    };
    let (tool, _, _) = fixture.publish("tool", &tool_request).unwrap();

    assert_eq!(a.occurrence_id, expected_a.occurrence_id);
    assert_eq!(b.occurrence_id, expected_b.occurrence_id);
    assert_eq!(tool.occurrence_id, expected_tool.occurrence_id);
    assert_eq!(a.payload_id, b.payload_id, "equal text shares a payload id");
    assert_eq!(a.payload_id, evidence.1);
    assert_eq!(tool.payload_id, payload_id(b"error: line 1"));
    assert_ne!(
        tool.payload_id, tool_evidence.1,
        "a span selects part of the artifact"
    );
    assert_eq!(
        a.object_id,
        descriptor_object_id(&expected_a.lineage_id, "1")
    );
    assert!(a.replaced_object_id.is_none());

    for (outcome, occurrence, evidence, span, buffer) in [
        (&a, message(MSG_A, "1"), &evidence, None, text),
        (&b, message(MSG_B, "1"), &evidence, None, text),
        (
            &tool,
            tool_request.occurrence.clone(),
            &tool_evidence,
            Some((0u64, 13u64)),
            tool_text,
        ),
    ] {
        let detail = fixture.detail(&outcome.object_id).unwrap();
        assert_eq!(detail.occurrence_id, outcome.occurrence_id);
        assert_eq!(
            serde_json::to_value(&detail).unwrap()["occurrence_tuple"],
            serde_json::json!(encode(&occurrence, buffer).unwrap().tuple),
            "the stored descriptor retains the exact occurrence encoding"
        );
        assert_eq!(detail.lineage_id, outcome.lineage_id);
        assert_eq!(detail.payload_id, outcome.payload_id);
        assert_eq!(detail.artifact_digest, evidence.1);
        assert_eq!(detail.evidence_id, evidence.0);
        assert_eq!(detail.class, occurrence.class);
        assert_eq!(detail.revision, occurrence.revision);
        assert_eq!(detail.representation, occurrence.representation);
        assert_eq!(detail.span, span);
        let identity: Vec<(String, String)> = occurrence
            .identity
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect();
        assert_eq!(detail.identity, identity);
        assert_eq!(fixture.live(&outcome.object_id), Some(true));
    }
    // The commit that published `a` carries one observation insert whose
    // payload names identifiers, never the text.
    assert_eq!(
        fixture.outbox_changes(seq_a, &[text]),
        vec![("observation_insert".to_string(), None)]
    );
    let _ = fixture.root.path();
}

#[test]
fn representations_and_spans_of_one_source_are_separate_lineages() {
    let fixture = Fixture::open();
    let claim_text = "Use SQLite WAL for the projection.";
    let claim = fixture.retain("claim", claim_text);
    let tool_text = "error: line 1\r\nwarning: naïve 日本語 🎉\r\n";
    let tool = fixture.retain("tool", tool_text);
    let claim_identity: &[(&str, &str)] = &[("object_id", "obj-77")];
    let claim_occurrence = |representation: &'static str| Occurrence {
        class: "canonical_claims",
        identity: claim_identity,
        revision: "3",
        representation,
        span: None,
    };
    let tool_occurrence = |span: Option<Span>| Occurrence {
        class: "raw_tool_spans",
        identity: TOOL,
        revision: "1",
        representation: "tool_output",
        span,
    };
    let published: Vec<kernel::SourceDescriptorOutcome> = [
        (
            "summary",
            claim_occurrence("decision_summary"),
            &claim,
            claim_text,
        ),
        (
            "rationale",
            claim_occurrence("rationale"),
            &claim,
            claim_text,
        ),
        ("whole", tool_occurrence(None), &tool, tool_text),
        (
            "first",
            tool_occurrence(Some(Span { start: 0, end: 13 })),
            &tool,
            tool_text,
        ),
        (
            "second",
            tool_occurrence(Some(Span { start: 15, end: 40 })),
            &tool,
            tool_text,
        ),
    ]
    .into_iter()
    .map(|(key, occurrence, evidence, buffer)| {
        let (outcome, _, _) = fixture
            .publish(key, &request(occurrence, evidence, buffer))
            .unwrap();
        outcome
    })
    .collect();
    for outcome in &published {
        assert!(
            outcome.replaced_object_id.is_none(),
            "{}",
            outcome.object_id
        );
        assert_eq!(fixture.live(&outcome.object_id), Some(true));
    }
    let lineages: std::collections::BTreeSet<&str> =
        published.iter().map(|o| o.lineage_id.as_str()).collect();
    assert_eq!(lineages.len(), published.len(), "every lineage is distinct");
    assert_eq!(
        published[0].payload_id, published[1].payload_id,
        "same bytes"
    );
    assert_ne!(published[3].payload_id, published[4].payload_id);
    // A span covering the whole buffer is the whole-block selection: it lands
    // in the same lineage as "whole", so at the same revision it does not
    // advance, and at the next revision it supersedes "whole".
    let whole_span = Some(Span {
        start: 0,
        end: tool_text.len() as u64,
    });
    let error = fixture
        .publish(
            "whole-as-span",
            &request(tool_occurrence(whole_span), &tool, tool_text),
        )
        .unwrap_err();
    assert_eq!(error, SourceDescriptorError::RevisionNotAdvanced);
    let (advanced, _, _) = fixture
        .publish(
            "whole-as-span-2",
            &request(
                Occurrence {
                    revision: "2",
                    ..tool_occurrence(whole_span)
                },
                &tool,
                tool_text,
            ),
        )
        .unwrap();
    assert_eq!(advanced.lineage_id, published[2].lineage_id);
    assert_eq!(
        advanced.replaced_object_id.as_deref(),
        Some(published[2].object_id.as_str())
    );
    let detail = fixture.detail(&advanced.object_id).unwrap();
    assert_eq!(detail.span, None, "the stored span is the whole block");
    assert_eq!(
        fixture.live(&published[3].object_id),
        Some(true),
        "narrower spans untouched"
    );
    assert_eq!(fixture.live(&published[4].object_id), Some(true));
}

#[test]
fn concurrent_successors_serialize_into_one_chain() {
    let fixture = Fixture::open();
    let base = fixture.retain("base", "base text");
    let (first, _, _) = fixture
        .publish("base", &request(message(MSG_A, "1"), &base, "base text"))
        .unwrap();
    let store = std::sync::Arc::new(fixture.store);
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
    let handles: Vec<_> = ["2", "3"]
        .into_iter()
        .map(|revision| {
            let store = std::sync::Arc::clone(&store);
            let barrier = std::sync::Arc::clone(&barrier);
            let text = format!("revision {revision}");
            std::thread::spawn(move || {
                let handle = store
                    .ingest_exact_artifact(ArtifactIngestRequest {
                        intent: intent(&format!("artifact-rev-{revision}")),
                        payload: text.as_bytes().to_vec(),
                        evidence_id: format!("evidence-rev-{revision}"),
                        object_id: format!("evidence-object-rev-{revision}"),
                        object_kind: "evidence".to_string(),
                        domain_id: DOMAIN.to_string(),
                        source_kind: "tool_output".to_string(),
                        source_id: format!("native/rev-{revision}"),
                        source_revision: 1,
                        media_type: "text/plain".to_string(),
                        retention_class: "canonical".to_string(),
                        retain_until: None,
                        asserted_sensitivity: Sensitivity::Normal,
                        provider_egress: ProviderEgress::RemoteAllowed,
                        provenance: Some(RepositoryProvenance {
                            repository_id: "repo".to_string(),
                            revision: "abc123".to_string(),
                        }),
                    })
                    .unwrap();
                let evidence = (handle.evidence_id, handle.digest);
                barrier.wait();
                let request = request(message(MSG_A, revision), &evidence, &text);
                let mut outcome = None;
                let receipt = store.commit(intent(&format!("rev-{revision}")), |envelope| {
                    let published = envelope.publish_source_descriptor(&request);
                    let result = published
                        .as_ref()
                        .map(|published| published.object_id.clone())
                        .map_err(|_| KernelError::InvalidInput);
                    outcome = Some(published);
                    result
                });
                (
                    revision,
                    outcome.unwrap(),
                    receipt.map(|receipt| receipt.commit_seq),
                )
            })
        })
        .collect();
    let results: Vec<_> = handles
        .into_iter()
        .map(|handle| handle.join().unwrap())
        .collect();
    // Both may succeed (2 then 3) or the lower may lose (3 then 2); either
    // way the chain has exactly one live head and the loser changed nothing.
    let successes: Vec<_> = results.iter().filter(|(_, o, _)| o.is_ok()).collect();
    let failures: Vec<_> = results.iter().filter(|(_, o, _)| o.is_err()).collect();
    assert!(!successes.is_empty());
    for (revision, outcome, _) in &failures {
        assert_eq!(*revision, "2", "only the lower revision can lose");
        assert_eq!(
            *outcome.as_ref().unwrap_err(),
            SourceDescriptorError::RevisionNotAdvanced
        );
    }
    let mut seqs: Vec<i64> = successes
        .iter()
        .map(|(_, _, seq)| *seq.as_ref().unwrap())
        .collect();
    seqs.sort_unstable();
    seqs.dedup();
    assert_eq!(seqs.len(), successes.len(), "distinct commits");
    let head = successes
        .iter()
        .max_by_key(|(revision, _, _)| revision.parse::<i64>().unwrap())
        .unwrap();
    let head_id = head.1.as_ref().unwrap().object_id.clone();
    let lineage = &head.1.as_ref().unwrap().lineage_id;
    let (_, states) = store
        .object_states(&[
            first.object_id.clone(),
            descriptor_object_id(lineage, "2"),
            descriptor_object_id(lineage, "3"),
        ])
        .unwrap();
    let live: Vec<&str> = states
        .iter()
        .flatten()
        .filter(|state| state.object.invalidated_commit_seq.is_none())
        .map(|state| state.object.object_id.as_str())
        .collect();
    assert_eq!(live, [head_id.as_str()], "exactly one live head");
    // Every superseded row names its successor, forming one chain to the head.
    let mut cursor = first.object_id.clone();
    let mut hops = 0;
    while cursor != head_id {
        let (_, state) = store.object_states(&[cursor.clone()]).unwrap();
        cursor = state[0]
            .as_ref()
            .unwrap()
            .object
            .superseded_by
            .clone()
            .expect("a superseded row names its successor");
        hops += 1;
        assert!(hops <= 2);
    }
}

#[test]
fn a_successor_invalidates_exactly_its_predecessor_in_one_commit_and_replays_from_its_receipt() {
    let fixture = Fixture::open();
    let v1 = fixture.retain("v1", "first text");
    let v2 = fixture.retain("v2", "second text");
    let (first, _, _) = fixture
        .publish("rev-1", &request(message(MSG_A, "1"), &v1, "first text"))
        .unwrap();
    let other_evidence = fixture.retain("other", "other lineage");
    let (other, _, _) = fixture
        .publish(
            "other",
            &request(message(MSG_B, "1"), &other_evidence, "other lineage"),
        )
        .unwrap();

    let (second, seq, replayed) = fixture
        .publish("rev-2", &request(message(MSG_A, "2"), &v2, "second text"))
        .unwrap();
    assert!(!replayed);
    assert_eq!(
        second.replaced_object_id.as_deref(),
        Some(first.object_id.as_str())
    );
    assert_eq!(second.lineage_id, first.lineage_id);
    assert_ne!(second.occurrence_id, first.occurrence_id);
    assert_eq!(fixture.live(&first.object_id), Some(false));
    assert_eq!(fixture.live(&second.object_id), Some(true));
    assert_eq!(
        fixture.live(&other.object_id),
        Some(true),
        "another lineage is untouched"
    );
    // Both transitions happened in the one commit.
    let (_, states) = fixture
        .store
        .object_states(&[first.object_id.clone(), second.object_id.clone()])
        .unwrap();
    assert_eq!(
        states[0].as_ref().unwrap().object.invalidated_commit_seq,
        Some(seq)
    );
    assert_eq!(
        states[0].as_ref().unwrap().object.superseded_by.as_deref(),
        Some(second.object_id.as_str())
    );
    assert_eq!(states[1].as_ref().unwrap().object.created_commit_seq, seq);
    assert_eq!(
        fixture.outbox_changes(seq, &["second text", "first text"]),
        vec![(
            "observation_correct".to_string(),
            Some(first.object_id.clone())
        )]
    );

    // A lost response replays the receipt: same object, no new revision.
    let (again, again_seq, replayed) = fixture
        .publish("rev-2", &request(message(MSG_A, "2"), &v2, "second text"))
        .unwrap();
    assert!(replayed);
    assert_eq!(again.object_id, second.object_id);
    assert_eq!(again_seq, seq);
    assert_eq!(fixture.store.tip().unwrap(), seq);

    // A revision that does not advance is refused and changes nothing.
    for stale in ["2", "1", "0"] {
        let error = fixture
            .publish(
                &format!("stale-{stale}"),
                &request(message(MSG_A, stale), &v2, "second text"),
            )
            .unwrap_err();
        assert_eq!(error, SourceDescriptorError::RevisionNotAdvanced, "{stale}");
    }
    assert_eq!(fixture.store.tip().unwrap(), seq);
    assert_eq!(fixture.live(&second.object_id), Some(true));

    // Another domain cannot take over the lineage.
    fixture
        .store
        .commit(intent("other-domain"), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "other-domain".to_string(),
                object_id: "other-domain-object".to_string(),
                name: "other".to_string(),
                source_kind: "fixture".to_string(),
                source_id: "other-domain".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            Ok(String::new())
        })
        .unwrap();
    let error = fixture
        .publish(
            "foreign-domain",
            &SourceDescriptorRequest {
                domain_id: "other-domain",
                ..request(message(MSG_A, "9"), &v2, "second text")
            },
        )
        .unwrap_err();
    assert_eq!(error, SourceDescriptorError::DomainMismatch);
    let seq = fixture.store.tip().unwrap();

    // A crash before the descriptor commit publishes nothing and keeps the predecessor.
    let v3 = fixture.retain("v3", "third text");
    let before_fault = fixture.store.tip().unwrap();
    let request_v3 = request(message(MSG_A, "3"), &v3, "third text");
    let error = fixture
        .store
        .commit_with_fault_after_events_for_test(intent("rev-3"), |envelope| {
            envelope
                .publish_source_descriptor(&request_v3)
                .map(|outcome| outcome.object_id)
                .map_err(|_| KernelError::InvalidInput)
        })
        .unwrap_err();
    assert_eq!(error, KernelError::Fault);
    assert_eq!(fixture.store.tip().unwrap(), before_fault);
    assert_eq!(fixture.live(&second.object_id), Some(true));
    assert_eq!(
        fixture.live(&descriptor_object_id(&second.lineage_id, "3")),
        None
    );

    // After reopening, the canonical view still shows the atomic transition.
    let Fixture { root, store } = fixture;
    drop(store);
    let reopened = KernelStore::open(root.path()).unwrap();
    let snapshot = reopened.slice_as_of(seq).unwrap();
    let live: Vec<&str> = snapshot
        .observations
        .iter()
        .filter(|row| row.observation_kind == SOURCE_DESCRIPTOR_KIND)
        .map(|row| row.object_id.as_str())
        .collect();
    assert!(live.contains(&second.object_id.as_str()));
    assert!(!live.contains(&first.object_id.as_str()));
    assert!(live.contains(&other.object_id.as_str()));
}

#[test]
fn malformed_requests_fail_closed_before_any_row_is_written() {
    let fixture = Fixture::open();
    let evidence = fixture.retain("text", "some text");
    let other = fixture.retain("other", "other text");
    let unicode = fixture.retain("unicode", "日本");

    let cases: Vec<(&str, SourceDescriptorRequest<'_>, SourceDescriptorError)> = vec![
        (
            "missing identity",
            request(message(&MSG_A[..4], "1"), &evidence, "some text"),
            SourceDescriptorError::Occurrence(OccurrenceRefusal::MissingIdentityField),
        ),
        (
            "unknown class",
            SourceDescriptorRequest {
                occurrence: Occurrence {
                    class: "user_memories",
                    ..message(MSG_A, "1")
                },
                ..request(message(MSG_A, "1"), &evidence, "some text")
            },
            SourceDescriptorError::Occurrence(OccurrenceRefusal::UnknownClass),
        ),
        (
            "wrong scope",
            SourceDescriptorRequest {
                scope_id: Some("project:missing"),
                ..request(message(MSG_A, "1"), &evidence, "some text")
            },
            SourceDescriptorError::Kernel(KernelError::NotFound),
        ),
        (
            "artifact mismatch",
            SourceDescriptorRequest {
                artifact_digest: &other.1,
                ..request(message(MSG_A, "1"), &evidence, "some text")
            },
            SourceDescriptorError::ArtifactMismatch,
        ),
        (
            "buffer mismatch",
            request(message(MSG_A, "1"), &evidence, "some other text"),
            SourceDescriptorError::BufferMismatch,
        ),
        (
            "missing evidence",
            SourceDescriptorRequest {
                evidence_id: "evidence-nowhere",
                ..request(message(MSG_A, "1"), &evidence, "some text")
            },
            SourceDescriptorError::EvidenceMissing,
        ),
        (
            "span past the end",
            SourceDescriptorRequest {
                occurrence: Occurrence {
                    span: Some(Span { start: 0, end: 99 }),
                    ..message(MSG_A, "1")
                },
                ..request(message(MSG_A, "1"), &evidence, "some text")
            },
            SourceDescriptorError::Occurrence(OccurrenceRefusal::SpanOutOfRange),
        ),
        (
            "invalid span precedes missing evidence",
            SourceDescriptorRequest {
                evidence_id: "missing-evidence",
                occurrence: Occurrence {
                    span: Some(Span { start: 0, end: 99 }),
                    ..message(MSG_A, "1")
                },
                ..request(message(MSG_A, "1"), &evidence, "some text")
            },
            SourceDescriptorError::Occurrence(OccurrenceRefusal::SpanOutOfRange),
        ),
        (
            "reversed span",
            SourceDescriptorRequest {
                occurrence: Occurrence {
                    span: Some(Span { start: 5, end: 2 }),
                    ..message(MSG_A, "1")
                },
                ..request(message(MSG_A, "1"), &evidence, "some text")
            },
            SourceDescriptorError::Occurrence(OccurrenceRefusal::SpanReversed),
        ),
        (
            "non-decimal revision",
            request(message(MSG_A, "v1"), &evidence, "some text"),
            SourceDescriptorError::Occurrence(OccurrenceRefusal::MalformedRevision),
        ),
    ];
    for (name, case, expected) in cases {
        let error = fixture.publish(name, &case).unwrap_err();
        assert_eq!(error, expected, "{name}");
    }
    // A redacting-lane artifact is not exact evidence.
    let redacting = fixture
        .store
        .ingest_artifact(ArtifactIngestRequest {
            intent: intent("artifact-redacting"),
            payload: b"prefix sk-ant-api03-abcdefghijklmnopqrstuvwxyzABCDEFGH12345678 suffix"
                .to_vec(),
            evidence_id: "evidence-redacting".to_string(),
            object_id: "evidence-object-redacting".to_string(),
            object_kind: "evidence".to_string(),
            domain_id: DOMAIN.to_string(),
            source_kind: "tool_output".to_string(),
            source_id: "native/redacting".to_string(),
            source_revision: 1,
            media_type: "text/plain".to_string(),
            retention_class: "canonical".to_string(),
            retain_until: None,
            asserted_sensitivity: Sensitivity::Normal,
            provider_egress: ProviderEgress::RemoteAllowed,
            provenance: Some(RepositoryProvenance {
                repository_id: "repo".to_string(),
                revision: "abc123".to_string(),
            }),
        })
        .unwrap();
    let redacted_bytes = fixture.store.read_artifact(&redacting).unwrap();
    let redacted_text = String::from_utf8(redacted_bytes).unwrap();
    let redacting_evidence = (redacting.evidence_id.clone(), redacting.digest.clone());
    let error = fixture
        .publish(
            "redacting-evidence",
            &request(message(MSG_A, "1"), &redacting_evidence, &redacted_text),
        )
        .unwrap_err();
    assert_eq!(error, SourceDescriptorError::EvidenceNotExact);
    // An identity value the redactor would rewrite is refused, so the stored
    // detail is always the bytes that were hashed.
    let secret_identity: &[(&str, &str)] = &[
        ("project_id", "proj-a"),
        ("harness", "opencode"),
        ("session_id", "sess-01"),
        (
            "message_id",
            "sk-ant-api03-abcdefghijklmnopqrstuvwxyzABCDEFGH12345678",
        ),
        ("block_index", "0"),
    ];
    let error = fixture
        .publish(
            "secret-identity",
            &request(message(secret_identity, "1"), &evidence, "some text"),
        )
        .unwrap_err();
    assert_eq!(error, SourceDescriptorError::ContentRefused);
    // A repeated identity field is not a field of the class.
    let duplicated: &[(&str, &str)] = &[
        ("project_id", "proj-a"),
        ("harness", "opencode"),
        ("session_id", "sess-01"),
        ("message_id", "msg-001"),
        ("block_index", "0"),
        ("block_index", "1"),
    ];
    let error = fixture
        .publish(
            "duplicate-field",
            &request(message(duplicated, "1"), &evidence, "some text"),
        )
        .unwrap_err();
    assert_eq!(
        error,
        SourceDescriptorError::Occurrence(OccurrenceRefusal::UnknownIdentityField)
    );
    let tip = fixture.store.tip().unwrap();

    // A span inside a multibyte character is refused against the real buffer.
    let error = fixture
        .publish(
            "misaligned",
            &SourceDescriptorRequest {
                occurrence: Occurrence {
                    class: "raw_tool_spans",
                    identity: TOOL,
                    revision: "1",
                    representation: "tool_output",
                    span: Some(Span { start: 0, end: 2 }),
                },
                ..request(message(MSG_A, "1"), &unicode, "日本")
            },
        )
        .unwrap_err();
    assert_eq!(
        error,
        SourceDescriptorError::Occurrence(OccurrenceRefusal::SpanNotUtf8Aligned)
    );
    assert_eq!(
        fixture.store.tip().unwrap(),
        tip,
        "a refusal commits nothing"
    );
    let snapshot = fixture.store.slice_as_of(tip).unwrap();
    assert!(
        snapshot
            .observations
            .iter()
            .all(|row| row.observation_kind != SOURCE_DESCRIPTOR_KIND)
    );
}

#[test]
fn every_request_in_a_batch_proves_its_buffer_against_the_artifact() {
    let fixture = Fixture::open();
    let text = "some text";
    let evidence = fixture.retain("text", text);
    // The second request reuses `evidence` but supplies `forged`: the span
    // fits `forged` but exceeds the retained artifact, and `forged` has a
    // different digest.
    let forged = "some text that runs on";
    let requests = [
        request(message(MSG_A, "1"), &evidence, text),
        SourceDescriptorRequest {
            occurrence: Occurrence {
                class: "raw_tool_spans",
                identity: TOOL,
                revision: "1",
                representation: "tool_output",
                span: Some(Span { start: 10, end: 14 }),
            },
            ..request(message(MSG_B, "1"), &evidence, forged)
        },
    ];
    let tip = fixture.store.tip().unwrap();
    let error = fixture.publish_batch("forged", &requests).unwrap_err();
    assert_eq!(error, SourceDescriptorError::BufferMismatch);
    assert_eq!(fixture.store.tip().unwrap(), tip);
    assert!(fixture.descriptor_object_ids_at_tip().is_empty());
}

#[test]
fn a_swallowed_refusal_still_fails_the_commit() {
    let fixture = Fixture::open();
    let evidence = fixture.retain("text", "some text");
    let good = request(message(MSG_A, "1"), &evidence, "some text");
    let bad = SourceDescriptorRequest {
        occurrence: Occurrence {
            class: "user_memories",
            ..message(MSG_B, "1")
        },
        ..request(message(MSG_B, "1"), &evidence, "some text")
    };
    let tip = fixture.store.tip().unwrap();
    // The closure discards the refusal and asks to commit anyway.
    let receipt = fixture.store.commit(intent("swallowed"), |envelope| {
        let _ = envelope.publish_source_descriptors(&[good.clone(), bad.clone()]);
        Ok(String::new())
    });
    assert!(
        receipt.is_err(),
        "a refused batch must not commit: {receipt:?}"
    );
    assert_eq!(fixture.store.tip().unwrap(), tip);
    assert!(fixture.descriptor_object_ids_at_tip().is_empty());
    // The commit rejects a refusal raised before any row is written.
    let receipt = fixture.store.commit(intent("swallowed-first"), |envelope| {
        let _ = envelope.publish_source_descriptor(&bad);
        Ok(String::new())
    });
    assert!(receipt.is_err());
    assert_eq!(fixture.store.tip().unwrap(), tip);
}

#[test]
fn retirement_preserves_domain_ownership_without_reusing_old_revision_ids() {
    let fixture = Fixture::open();
    let v1 = fixture.retain("v1", "first text");
    let v2 = fixture.retain("v2", "second text");
    let v3 = fixture.retain("v3", "third text");
    fixture
        .publish("rev-1", &request(message(MSG_A, "1"), &v1, "first text"))
        .unwrap();
    let (third, _, _) = fixture
        .publish("rev-3", &request(message(MSG_A, "3"), &v3, "third text"))
        .unwrap();
    fixture
        .store
        .commit(intent("retire-3"), |envelope| {
            envelope.retire_observation(&third.object_id)?;
            envelope.insert_domain(DomainSpec {
                domain_id: "other-domain".to_string(),
                object_id: "other-domain-object".to_string(),
                name: "other".to_string(),
                source_kind: "fixture".to_string(),
                source_id: "other-domain".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            Ok(String::new())
        })
        .unwrap();
    let tip = fixture.store.tip().unwrap();
    let foreign = SourceDescriptorRequest {
        domain_id: "other-domain",
        ..request(message(MSG_A, "4"), &v3, "third text")
    };
    assert_eq!(
        fixture.publish("foreign-after-retirement", &foreign).err(),
        Some(SourceDescriptorError::DomainMismatch)
    );
    assert_eq!(fixture.store.tip().unwrap(), tip);
    assert!(fixture.descriptor_object_ids_at_tip().is_empty());
    // With no live head, revision 2 starts a fresh chain.
    let (second, _, _) = fixture
        .publish("rev-2", &request(message(MSG_A, "2"), &v2, "second text"))
        .unwrap();
    assert!(second.replaced_object_id.is_none());
    // Revision 3 advances the live head but its object id is already taken
    // by the retired row: that is a registry conflict, not a stale revision.
    let error = fixture
        .publish(
            "rev-3-again",
            &request(message(MSG_A, "3"), &v3, "third text"),
        )
        .unwrap_err();
    assert_eq!(error, SourceDescriptorError::Kernel(KernelError::Conflict));
    assert_eq!(fixture.live(&second.object_id), Some(true));
    // A revision that does not advance is still named as such.
    let error = fixture
        .publish(
            "rev-2-again",
            &request(message(MSG_A, "2"), &v2, "second text"),
        )
        .unwrap_err();
    assert_eq!(error, SourceDescriptorError::RevisionNotAdvanced);
}

#[test]
fn a_lineage_id_never_replaces_native_identity() {
    let fixture = Fixture::open();
    let evidence = fixture.retain("text", "some text");
    let (first, _, _) = fixture
        .publish(
            "first",
            &request(message(MSG_A, "1"), &evidence, "some text"),
        )
        .unwrap();
    // Corrupt the stored detail so the lineage id names a row whose native
    // identity differs: the next revision must refuse rather than fold the
    // two lineages together.
    let connection = rusqlite::Connection::open_with_flags(
        fixture.root.path().join("kernel.sqlite"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE,
    )
    .unwrap();
    let payload: Vec<u8> = connection
        .query_row(
            "SELECT observation_payload FROM observations WHERE object_id=?1",
            [&first.object_id],
            |row| row.get(0),
        )
        .unwrap();
    let mut stored: Value = serde_json::from_slice(&payload).unwrap();
    let mut detail: SourceDescriptorDetail =
        serde_json::from_str(stored["detail"].as_str().unwrap()).unwrap();
    detail.identity[3].1 = "msg-999".to_string();
    stored["detail"] = Value::String(serde_json::to_string(&detail).unwrap());
    connection
        .execute(
            "UPDATE observations SET observation_payload=?1 WHERE object_id=?2",
            rusqlite::params![serde_json::to_vec(&stored).unwrap(), first.object_id],
        )
        .unwrap();
    let tip = fixture.store.tip().unwrap();
    let error = fixture
        .publish(
            "second",
            &request(message(MSG_A, "2"), &evidence, "some text"),
        )
        .unwrap_err();
    assert_eq!(error, SourceDescriptorError::LineageCollision);
    assert_eq!(fixture.store.tip().unwrap(), tip);
    assert_eq!(fixture.live(&first.object_id), Some(true));
}

#[test]
fn duplicate_lineages_are_refused_explicitly_within_one_commit() {
    for separate_calls in [false, true] {
        let fixture = Fixture::open();
        let text = "some text";
        let evidence = fixture.retain("text", text);
        let first = request(message(MSG_A, "1"), &evidence, text);
        let second = request(
            Occurrence {
                span: Some(Span {
                    start: 0,
                    end: text.len() as u64,
                }),
                ..message(MSG_A, "2")
            },
            &evidence,
            text,
        );
        let tip = fixture.store.tip().unwrap();
        let receipt = fixture
            .store
            .commit(intent("duplicate-lineage"), |envelope| {
                let error = if separate_calls {
                    envelope.publish_source_descriptor(&first).unwrap();
                    envelope.publish_source_descriptor(&second).unwrap_err()
                } else {
                    envelope
                        .publish_source_descriptors(&[first, second])
                        .unwrap_err()
                };
                assert_eq!(
                    error.to_string(),
                    "descriptor lineage is published twice in one commit"
                );
                Ok(String::new())
            });
        assert!(
            receipt.is_err(),
            "discarding the refusal cannot commit partial work"
        );
        assert_eq!(fixture.store.tip().unwrap(), tip);
        assert!(fixture.descriptor_object_ids_at_tip().is_empty());
    }
}

#[test]
fn descriptor_bound_covers_all_calls_in_the_envelope() {
    let max = kernel::MAX_DESCRIPTORS_PER_COMMIT;
    for chunk_size in [1, max] {
        let fixture = Fixture::open();
        let text = "some text";
        let evidence = fixture.retain("text", text);
        let ids: Vec<String> = (0..=max).map(|i| format!("claim-{i}")).collect();
        let identities: Vec<_> = ids.iter().map(|id| [("object_id", id.as_str())]).collect();
        let requests: Vec<_> = identities
            .iter()
            .map(|identity| {
                request(
                    Occurrence {
                        class: "canonical_claims",
                        identity,
                        revision: "1",
                        representation: "decision_summary",
                        span: None,
                    },
                    &evidence,
                    text,
                )
            })
            .collect();
        assert_eq!(
            fixture.publish_batch("oversized", &requests).err(),
            Some(SourceDescriptorError::BatchTooLarge)
        );
        let tip = fixture.store.tip().unwrap();
        let receipt = fixture
            .store
            .commit(intent("cumulative-bound"), |envelope| {
                for batch in requests[..max].chunks(chunk_size) {
                    envelope.publish_source_descriptors(batch).unwrap();
                }
                assert_eq!(
                    envelope.publish_source_descriptor(&requests[max]).err(),
                    Some(SourceDescriptorError::BatchTooLarge)
                );
                Ok(String::new())
            });
        assert!(receipt.is_err());
        assert_eq!(fixture.store.tip().unwrap(), tip);
        assert!(fixture.descriptor_object_ids_at_tip().is_empty());
        assert_eq!(
            fixture
                .publish_batch("at-bound", &requests[..max])
                .unwrap()
                .len(),
            max
        );
        fixture.publish("fresh-envelope", &requests[max]).unwrap();
        assert_eq!(fixture.descriptor_object_ids_at_tip().len(), max + 1);
    }
}

#[test]
fn an_occurrence_id_never_aliases_unequal_tuple_bytes() {
    for retired in [false, true] {
        let fixture = Fixture::open();
        let text = "some text";
        let evidence = fixture.retain("text", text);
        let (first, _, _) = fixture
            .publish("first", &request(message(MSG_A, "1"), &evidence, text))
            .unwrap();
        if retired {
            fixture
                .store
                .commit(intent("retire"), |envelope| {
                    envelope.retire_observation(&first.object_id)?;
                    Ok(String::new())
                })
                .unwrap();
        }
        let a = encode(&message(MSG_A, "1"), text).unwrap();
        let b = encode(&message(MSG_B, "1"), text).unwrap();
        assert_ne!(a.tuple, b.tuple);
        assert_ne!(a.lineage_id, b.lineage_id);
        let connection = rusqlite::Connection::open_with_flags(
            fixture.root.path().join("kernel.sqlite"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE,
        )
        .unwrap();
        let (observation_id, payload): (String, Vec<u8>) = connection
            .query_row(
                "SELECT observation_id,observation_payload FROM observations WHERE object_id=?1",
                [&first.object_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(observation_id, format!("srcocc:{}", first.occurrence_id));
        let mut stored: Value = serde_json::from_slice(&payload).unwrap();
        let mut detail: Value = serde_json::from_str(stored["detail"].as_str().unwrap()).unwrap();
        detail["occurrence_id"] = serde_json::json!(b.occurrence_id);
        detail["occurrence_tuple"] = serde_json::json!(a.tuple);
        stored["detail"] = Value::String(serde_json::to_string(&detail).unwrap());
        connection.execute(
            "UPDATE observations SET observation_id=?1,observation_payload=?2 WHERE object_id=?3",
            rusqlite::params![format!("srcocc:{}", b.occurrence_id), serde_json::to_vec(&stored).unwrap(), first.object_id],
        ).unwrap();
        let tip = fixture.store.tip().unwrap();
        let result = fixture.publish("colliding", &request(message(MSG_B, "1"), &evidence, text));
        assert_eq!(
            result.err().map(|error| error.to_string()),
            Some("descriptor occurrence id names a different stored tuple".to_string())
        );
        assert_eq!(fixture.store.tip().unwrap(), tip);
        assert_eq!(fixture.live(&first.object_id), Some(!retired));
        assert_eq!(
            fixture.live(&descriptor_object_id(&b.lineage_id, "1")),
            None
        );
    }
}

#[test]
fn public_encoder_canonicalizes_whole_buffer_selection() {
    for buffer in ["aé", ""] {
        let whole = message(MSG_A, "1");
        let explicit = Occurrence {
            span: Some(Span {
                start: 0,
                end: buffer.len() as u64,
            }),
            ..whole.clone()
        };
        validate_span(explicit.span, buffer).unwrap();
        assert_eq!(
            encode(&explicit, buffer).unwrap(),
            encode(&whole, buffer).unwrap()
        );
    }
    let buffer = "aéb";
    let whole = message(MSG_A, "1");
    let part = Occurrence {
        span: Some(Span { start: 0, end: 3 }),
        ..whole.clone()
    };
    assert_ne!(
        encode(&part, buffer).unwrap().occurrence_id,
        encode(&whole, buffer).unwrap().occurrence_id
    );
    for (span, expected) in [
        (Span { start: 3, end: 1 }, OccurrenceRefusal::SpanReversed),
        (Span { start: 0, end: 5 }, OccurrenceRefusal::SpanOutOfRange),
        (
            Span { start: 0, end: 2 },
            OccurrenceRefusal::SpanNotUtf8Aligned,
        ),
    ] {
        let invalid = Occurrence {
            span: Some(span),
            ..whole.clone()
        };
        assert_eq!(encode(&invalid, buffer).err(), Some(expected));
        let invalid_class = Occurrence {
            class: "unknown",
            ..invalid
        };
        assert_eq!(
            encode(&invalid_class, buffer).err(),
            Some(OccurrenceRefusal::UnknownClass)
        );
    }
}

#[test]
fn generic_observation_writes_cannot_mint_or_replace_descriptors() {
    let fixture = Fixture::open();
    let text = "some text";
    let evidence = fixture.retain("text", text);
    let (descriptor, _, _) = fixture
        .publish("typed", &request(message(MSG_A, "1"), &evidence, text))
        .unwrap();
    let generic = kernel::ObservationSpec {
        observation_id: "generic".to_string(),
        object_id: "generic".to_string(),
        domain_id: DOMAIN.to_string(),
        proposition_id: None,
        scope_id: None,
        anchor_id: None,
        evidence_id: None,
        observation_kind: "probe".to_string(),
        payload: kernel::ObservationPayload {
            summary: "probe".to_string(),
            classification: "probe".to_string(),
            detail: None,
        },
        observed_at: 1,
        dependencies: Vec::new(),
        source_kind: "messages".to_string(),
        source_id: descriptor.lineage_id.clone(),
        source_revision: 1,
        sensitivity: Sensitivity::Normal,
    };
    fixture
        .store
        .commit(intent("generic"), |envelope| {
            envelope.insert_observation(generic.clone())?;
            Ok(String::new())
        })
        .unwrap();
    let tip = fixture.store.tip().unwrap();
    for (i, (predecessor, kind, reserved_observation_id, reserved_object_id)) in [
        (None, SOURCE_DESCRIPTOR_KIND, false, false),
        (Some("generic"), SOURCE_DESCRIPTOR_KIND, false, false),
        (Some(descriptor.object_id.as_str()), "probe", false, false),
        (None, "probe", true, false),
        (Some("generic"), "probe", true, false),
        (None, "probe", false, true),
        (Some("generic"), "probe", false, true),
    ]
    .into_iter()
    .enumerate()
    {
        let forged = kernel::ObservationSpec {
            observation_id: if reserved_observation_id {
                format!("srcocc:{i}")
            } else {
                format!("forged-{i}")
            },
            object_id: if reserved_object_id {
                format!("srcdesc:{i}")
            } else {
                format!("forged-{i}")
            },
            observation_kind: kind.to_string(),
            source_revision: 2,
            ..generic.clone()
        };
        let forged_id = forged.object_id.clone();
        let receipt = fixture
            .store
            .commit(intent(&format!("forge-{i}")), |envelope| {
                let result = match predecessor {
                    None => envelope.insert_observation(forged),
                    Some(id) => envelope.correct_observation(id, forged),
                };
                assert_eq!(result.err(), Some(KernelError::InvalidInput));
                Ok(String::new())
            });
        assert_eq!(receipt.err(), Some(KernelError::InvalidInput));
        assert_eq!(fixture.store.tip().unwrap(), tip);
        assert_eq!(fixture.live(&descriptor.object_id), Some(true));
        assert_eq!(fixture.live("generic"), Some(true));
        assert_eq!(fixture.live(&forged_id), None);
    }
}

#[test]
fn lineage_collision_checks_include_other_source_classes() {
    for retired in [false, true] {
        let fixture = Fixture::open();
        let text = "some text";
        let evidence = fixture.retain("text", text);
        let (original, _, _) = fixture
            .publish("first", &request(message(MSG_A, "1"), &evidence, text))
            .unwrap();
        if retired {
            fixture
                .store
                .commit(intent("retire"), |envelope| {
                    envelope.retire_observation(&original.object_id)?;
                    Ok(String::new())
                })
                .unwrap();
        }
        let incoming = Occurrence {
            class: "canonical_claims",
            identity: &[("object_id", "claim-7")],
            revision: "2",
            representation: "decision_summary",
            span: None,
        };
        let encoded = encode(&incoming, text).unwrap();
        let alias_id = descriptor_object_id(&encoded.lineage_id, "1");
        let mut connection = rusqlite::Connection::open_with_flags(
            fixture.root.path().join("kernel.sqlite"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE,
        )
        .unwrap();
        let tx = connection.transaction().unwrap();
        tx.execute(
            "INSERT INTO object_registry SELECT ?1,object_kind,domain_id,source_kind,?2,
             source_revision,created_commit_seq,invalidated_commit_seq,superseded_by,sensitivity_class
             FROM object_registry WHERE object_id=?3",
            rusqlite::params![alias_id, encoded.lineage_id, original.object_id],
        ).unwrap();
        tx.execute(
            "INSERT INTO observations SELECT ?1,?1,proposition_id,scope_id,anchor_id,evidence_id,
             observation_kind,observation_payload,observed_at,created_commit_seq,
             invalidated_commit_seq,superseded_by,sensitivity_class
             FROM observations WHERE object_id=?2",
            rusqlite::params![alias_id, original.object_id],
        )
        .unwrap();
        tx.commit().unwrap();
        let tip = fixture.store.tip().unwrap();
        let result = fixture.publish("collision", &request(incoming, &evidence, text));
        assert_eq!(result.err(), Some(SourceDescriptorError::LineageCollision));
        assert_eq!(fixture.store.tip().unwrap(), tip);
        assert_eq!(fixture.live(&alias_id), Some(!retired));
        assert_eq!(
            fixture.live(&descriptor_object_id(&encoded.lineage_id, "2")),
            None
        );
    }
}

#[test]
fn git_descriptors_require_source_policy_provenance() {
    let fixture = Fixture::open();
    let text = "commit message";
    let evidence = fixture.retain("git", text);
    let occurrence = Occurrence {
        class: "git_commits",
        identity: &[
            ("repository_id", "repo-1"),
            ("object_format", "sha1"),
            ("oid", "0123456789abcdef0123456789abcdef01234567"),
        ],
        revision: "1",
        representation: "commit_message",
        span: None,
    };
    let encoded = encode(&occurrence, text).unwrap();
    let base = request(occurrence, &evidence, text);
    let tip = fixture.store.tip().unwrap();
    let result = fixture.publish("missing-policy", &base);
    assert_eq!(
        result.err().map(|error| error.to_string()),
        Some("descriptor source policy is missing or invalid".to_string())
    );
    assert_eq!(fixture.store.tip().unwrap(), tip);
    assert!(fixture.descriptor_object_ids_at_tip().is_empty());
    for version in [
        String::new(),
        "control\ncharacter".to_string(),
        "x".repeat(kernel::source_identity::MAX_IDENTITY_VALUE_BYTES + 1),
        "sk-ant-api03-abcdefghijklmnopqrstuvwxyzABCDEFGH12345678".to_string(),
    ] {
        let invalid = SourceDescriptorRequest {
            source_policy: kernel::SourceDescriptorPolicy::Git { version },
            ..base.clone()
        };
        assert_eq!(
            fixture.publish("invalid-policy", &invalid).err(),
            Some(SourceDescriptorError::SourcePolicyRefused)
        );
        assert_eq!(fixture.store.tip().unwrap(), tip);
    }
    let policy = kernel::SourceDescriptorPolicy::Git {
        version: "test-git-policy-v1".to_string(),
    };
    let valid = SourceDescriptorRequest {
        source_policy: policy.clone(),
        ..base
    };
    let (outcome, _, _) = fixture.publish("valid-policy", &valid).unwrap();
    assert_eq!(outcome.occurrence_id, encoded.occurrence_id);
    assert_eq!(outcome.lineage_id, encoded.lineage_id);
    let detail = fixture.detail(&outcome.object_id).unwrap();
    assert_eq!(detail.source_policy, policy);
    assert_eq!(detail.occurrence_tuple, encoded.tuple);
    let wrong_class = SourceDescriptorRequest {
        source_policy: policy,
        ..request(message(MSG_A, "1"), &evidence, text)
    };
    assert_eq!(
        fixture.publish("non-git-policy", &wrong_class).err(),
        Some(SourceDescriptorError::SourcePolicyRefused)
    );
}

#[test]
fn every_object_writer_preserves_descriptor_registry_ownership() {
    let mut failures = Vec::new();
    for kind in ["domain", "scope", "decision", "co-published-decision"] {
        let fixture = Fixture::open();
        let text = "some text";
        let evidence = fixture.retain("text", text);
        let encoded = encode(&message(MSG_A, "1"), text).unwrap();
        let reserved_id = descriptor_object_id(&encoded.lineage_id, "1");
        let tip = fixture.store.tip().unwrap();
        let receipt = fixture.store.commit(intent(kind), |envelope| {
            if kind == "co-published-decision" {
                envelope
                    .publish_source_descriptor(&request(message(MSG_A, "2"), &evidence, text))
                    .unwrap();
            }
            match kind {
                "domain" => envelope.insert_domain(DomainSpec {
                    domain_id: "foreign-domain".to_string(),
                    object_id: reserved_id.clone(),
                    name: "foreign".to_string(),
                    source_kind: "fixture".to_string(),
                    source_id: encoded.lineage_id.clone(),
                    source_revision: 1,
                    sensitivity: Sensitivity::Normal,
                })?,
                "scope" => {
                    envelope.insert_scope(kernel::ScopeSpec {
                        scope_id: "foreign-scope".to_string(),
                        object_id: reserved_id.clone(),
                        domain_id: DOMAIN.to_string(),
                        source_kind: "fixture".to_string(),
                        source_id: encoded.lineage_id.clone(),
                        source_revision: 1,
                        sensitivity: Sensitivity::Normal,
                        terms: vec![kernel::ScopeTermSpec {
                            dimension: kernel::Dimension::Project.as_str().to_string(),
                            operator: "exact".to_string(),
                            exact_value: Some("b".repeat(64)),
                            ..kernel::ScopeTermSpec::default()
                        }],
                    })?;
                }
                _ => {
                    envelope.insert_decision(kernel::DecisionSpec {
                        decision_id: "foreign-decision".to_string(),
                        object_id: reserved_id.clone(),
                        domain_id: DOMAIN.to_string(),
                        proposition_id: None,
                        scope_id: None,
                        anchor_id: None,
                        evidence_id: None,
                        decision_kind: "probe".to_string(),
                        payload: kernel::DecisionPayload {
                            summary: "probe".to_string(),
                            rationale: "probe".to_string(),
                        },
                        source_kind: "messages".to_string(),
                        source_id: encoded.lineage_id.clone(),
                        source_revision: 1,
                        sensitivity: Sensitivity::Normal,
                    })?;
                }
            }
            Ok(String::new())
        });
        let error = receipt.err();
        if error != Some(KernelError::InvalidInput) {
            failures.push((kind, error));
            continue;
        }
        assert_eq!(fixture.store.tip().unwrap(), tip);
        assert_eq!(fixture.live(&reserved_id), None);
        assert!(fixture.descriptor_object_ids_at_tip().is_empty());
        let (published, _, _) = fixture
            .publish("valid", &request(message(MSG_A, "1"), &evidence, text))
            .unwrap();
        assert_eq!(published.object_id, reserved_id);
        assert_eq!(fixture.live(&reserved_id), Some(true));
    }
    assert!(
        failures.is_empty(),
        "reserved descriptor IDs must be refused: {failures:?}"
    );
}

#[test]
fn name_only_remediation_changes_no_descriptor_input() {
    let fixture = Fixture::open();
    let evidence = fixture.retain("text", "some text");
    let (before, _, _) = fixture
        .publish(
            "first",
            &request(message(MSG_A, "1"), &evidence, "some text"),
        )
        .unwrap();
    let detail_before = fixture.detail(&before.object_id).unwrap();
    fixture
        .store
        .commit(intent("remediate"), |envelope| {
            envelope.remediate_text(
                RemediationTarget::CanonicalDomainName {
                    object_id: "domain-object".to_string(),
                },
                "operator",
                5,
            )?;
            Ok(String::new())
        })
        .unwrap();
    let detail_after = fixture.detail(&before.object_id).unwrap();
    assert_eq!(detail_after, detail_before);
    assert_eq!(fixture.live(&before.object_id), Some(true));
    // Re-deriving the identity from the same inputs yields the same ids: the
    // domain name is not an input.
    let again = encode(&message(MSG_A, "1"), "some text").unwrap();
    assert_eq!(again.occurrence_id, before.occurrence_id);
    assert_eq!(again.lineage_id, before.lineage_id);
}

/// Retained evidence no descriptor names can be retired by its evidence object, which also lets the artifact leave the live inventory; evidence a live descriptor cites is refused and the commit rolls back; a non-evidence object is not an evidence target.
#[test]
fn retiring_evidence_invalidates_uncited_evidence_and_refuses_cited_evidence() {
    let fixture = Fixture::open();
    let orphan = fixture.retain("orphan", "text nobody published");
    let cited = fixture.retain("cited", "text a descriptor names");
    let (descriptor, _, _) = fixture
        .publish(
            "cited",
            &request(message(MSG_A, "1"), &cited, "text a descriptor names"),
        )
        .unwrap();
    let tip = fixture.store.tip().unwrap();

    // The orphan's evidence object is retired: the registry row is invalidated and the outbox names the change.
    let receipt = fixture
        .store
        .commit(intent("retire-orphan"), |envelope| {
            let outcome = envelope.retire_evidence("evidence-object-orphan")?;
            assert_eq!(outcome.object_kind, "evidence");
            Ok(outcome.object_id)
        })
        .unwrap();
    assert_eq!(receipt.result, "evidence-object-orphan");
    let (_, states) = fixture
        .store
        .object_states(&["evidence-object-orphan".to_string()])
        .unwrap();
    let state = states[0].as_ref().unwrap();
    assert_eq!(
        state.object.invalidated_commit_seq,
        Some(receipt.commit_seq)
    );
    assert_eq!(
        fixture.outbox_changes(receipt.commit_seq, &["text nobody published"]),
        vec![("evidence_retire".to_string(), None)]
    );
    // A descriptor can no longer cite the retired evidence.
    assert_eq!(
        fixture
            .publish(
                "late",
                &request(message(MSG_B, "1"), &orphan, "text nobody published"),
            )
            .unwrap_err(),
        SourceDescriptorError::EvidenceMissing
    );
    // A second retirement finds no live evidence object.
    assert_eq!(
        fixture
            .store
            .commit(intent("retire-orphan-again"), |envelope| {
                envelope.retire_evidence("evidence-object-orphan")?;
                Ok(String::new())
            })
            .unwrap_err(),
        KernelError::NotFound
    );

    // Evidence a live descriptor cites stays live: the retirement conflicts and the commit rolls back.
    let tip_before_conflict = fixture.store.tip().unwrap();
    assert_eq!(
        fixture
            .store
            .commit(intent("retire-cited"), |envelope| {
                envelope.retire_evidence("evidence-object-cited")?;
                Ok(String::new())
            })
            .unwrap_err(),
        KernelError::Conflict
    );
    assert_eq!(fixture.store.tip().unwrap(), tip_before_conflict);
    assert_eq!(fixture.live(&descriptor.object_id), Some(true));
    let (_, states) = fixture
        .store
        .object_states(&["evidence-object-cited".to_string()])
        .unwrap();
    assert_eq!(
        states[0].as_ref().unwrap().object.invalidated_commit_seq,
        None
    );

    // A descriptor object is not evidence.
    assert_eq!(
        fixture
            .store
            .commit(intent("retire-descriptor-as-evidence"), |envelope| {
                envelope.retire_evidence(&descriptor.object_id)?;
                Ok(String::new())
            })
            .unwrap_err(),
        KernelError::NotFound
    );
    assert_eq!(fixture.store.tip().unwrap(), tip + 1);
}

const DOC: &[(&str, &str)] = &[
    ("project_id", "proj-a"),
    ("repository_id", "repo-0"),
    ("relative_path", "ARCHITECTURE.md"),
];

fn document(revision: &str) -> Occurrence<'_> {
    Occurrence {
        class: "repository_documents",
        identity: DOC,
        revision,
        representation: "text",
        span: None,
    }
}

/// A `repository_documents` revision must exceed every revision its lineage ever held, retired rows included, and commits only while the lineage's historical head equals the caller's expected head (F10). The head is per lineage and readable through `source_lineage_head`; messages keep the live-predecessor rule and name no head. Coverage witness `retired_lineage_republished`: the lineage is retired at head 3, then republished at 4.
#[test]
fn repository_document_revisions_exceed_the_historical_head_including_retired_rows() {
    let fixture = Fixture::open();
    let texts = ["# v1\n", "# v2\n", "# v3\n", "# v4\n"];
    let evidence: Vec<(String, String)> = texts
        .iter()
        .enumerate()
        .map(|(index, text)| fixture.retain(&format!("doc-{index}"), text))
        .collect();
    let publish = |key: &str, revision: &'static str, expected_head, index: usize| {
        fixture.publish(
            key,
            &SourceDescriptorRequest {
                expected_head,
                ..request(document(revision), &evidence[index], texts[index])
            },
        )
    };

    assert_eq!(
        publish("doc-first-claims-a-head", "1", Some(0), 0).err(),
        Some(SourceDescriptorError::HeadMismatch),
        "an empty lineage has no head"
    );
    let (first, _, _) = publish("doc-1", "1", None, 0).unwrap();
    let (second, _, _) = publish("doc-2", "2", Some(1), 1).unwrap();
    assert_eq!(
        second.replaced_object_id.as_deref(),
        Some(first.object_id.as_str())
    );
    let (third, _, _) = publish("doc-3", "3", Some(2), 2).unwrap();
    fixture
        .store
        .commit(intent("doc-retire-3"), |envelope| {
            envelope.retire_observation(&third.object_id)?;
            Ok(String::new())
        })
        .unwrap();
    // The lineage is retired with a historical head of 3.
    assert!(fixture.descriptor_object_ids_at_tip().is_empty());
    assert_eq!(fixture.live(&third.object_id), Some(false));
    let tip = fixture.store.tip().unwrap();

    assert_eq!(
        publish("doc-2-after-retire", "2", Some(3), 1).err(),
        Some(SourceDescriptorError::RevisionNotAdvanced),
        "a revision below the retired head is refused"
    );
    assert_eq!(
        publish("doc-2-stale-head", "2", Some(1), 1).err(),
        Some(SourceDescriptorError::RevisionNotAdvanced),
        "a stale revision is refused as stale whatever head it names"
    );
    assert_eq!(
        publish("doc-3-at-head", "3", Some(3), 2).err(),
        Some(SourceDescriptorError::RevisionNotAdvanced),
        "a revision equal to the retired head is refused"
    );
    assert_eq!(
        publish("doc-0", "0", Some(3), 0).err(),
        Some(SourceDescriptorError::RevisionNotAdvanced)
    );
    assert_eq!(
        publish("doc-4-stale-head", "4", Some(2), 3).err(),
        Some(SourceDescriptorError::HeadMismatch),
        "a stale observation refuses even an advancing revision"
    );
    assert_eq!(
        fixture.store.tip().unwrap(),
        tip,
        "every refusal committed nothing"
    );

    // The lineage's own domain decides before its head: another domain is refused as such.
    fixture
        .store
        .commit(intent("doc-other-domain"), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "other-domain".to_string(),
                object_id: "other-domain-object".to_string(),
                name: "other".to_string(),
                source_kind: "fixture".to_string(),
                source_id: "other-domain".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            Ok(String::new())
        })
        .unwrap();
    let tip = fixture.store.tip().unwrap();
    assert_eq!(
        fixture
            .publish(
                "doc-2-foreign",
                &SourceDescriptorRequest {
                    domain_id: "other-domain",
                    expected_head: Some(2),
                    ..request(document("2"), &evidence[1], texts[1])
                },
            )
            .err(),
        Some(SourceDescriptorError::DomainMismatch)
    );
    assert_eq!(fixture.store.tip().unwrap(), tip);

    // A fresh observation of the head publishes above it.
    let lineage = encode(&document("4"), texts[3]).unwrap().lineage_id;
    assert_eq!(
        fixture.store.source_lineage_head(&lineage).unwrap(),
        Some(3)
    );
    let (fourth, _, _) = publish("doc-4", "4", Some(3), 3).unwrap();
    assert_eq!(
        fixture.store.source_lineage_head(&lineage).unwrap(),
        Some(4)
    );
    let (_, previewed) = fixture
        .store
        .preview(
            std::time::Instant::now() + std::time::Duration::from_secs(5),
            |preview| preview.source_lineage_head(&lineage),
        )
        .unwrap();
    assert_eq!(previewed, Some(4), "a preview reads the same head");
    assert!(fourth.replaced_object_id.is_none());
    assert_eq!(fixture.live(&fourth.object_id), Some(true));
    assert_eq!(
        fixture.descriptor_object_ids_at_tip(),
        vec![fourth.object_id]
    );

    // Another path is its own lineage with its own head.
    const OTHER_DOC: &[(&str, &str)] = &[
        ("project_id", "proj-a"),
        ("repository_id", "repo-0"),
        ("relative_path", "STRUCTURE.md"),
    ];
    let other = |revision| Occurrence {
        identity: OTHER_DOC,
        ..document(revision)
    };
    assert_eq!(
        fixture
            .publish(
                "structure-claims-a-head",
                &SourceDescriptorRequest {
                    expected_head: Some(4),
                    ..request(other("1"), &evidence[0], texts[0])
                },
            )
            .err(),
        Some(SourceDescriptorError::HeadMismatch)
    );
    fixture
        .publish("structure-1", &request(other("1"), &evidence[0], texts[0]))
        .unwrap();

    // Two producers read head 1 and both propose 2: the second is refused as stale, and a fresh read of the head publishes 3.
    let structure = encode(&other("2"), texts[1]).unwrap().lineage_id;
    let observed = fixture.store.source_lineage_head(&structure).unwrap();
    assert_eq!(observed, Some(1));
    fixture
        .publish(
            "structure-2-first",
            &SourceDescriptorRequest {
                expected_head: observed,
                ..request(other("2"), &evidence[1], texts[1])
            },
        )
        .unwrap();
    let tip = fixture.store.tip().unwrap();
    assert_eq!(
        fixture
            .publish(
                "structure-2-second",
                &SourceDescriptorRequest {
                    expected_head: observed,
                    ..request(other("2"), &evidence[2], texts[2])
                },
            )
            .err(),
        Some(SourceDescriptorError::RevisionNotAdvanced)
    );
    assert_eq!(fixture.store.tip().unwrap(), tip);
    let fresh = fixture.store.source_lineage_head(&structure).unwrap();
    assert_eq!(fresh, Some(2));
    fixture
        .publish(
            "structure-3",
            &SourceDescriptorRequest {
                expected_head: fresh,
                ..request(other("3"), &evidence[2], texts[2])
            },
        )
        .unwrap();

    // An empty lineage starts at 1: revision 0 is refused there too.
    const NEW_DOC: &[(&str, &str)] = &[
        ("project_id", "proj-a"),
        ("repository_id", "repo-0"),
        ("relative_path", "docs/NEW.md"),
    ];
    let fresh_path = |revision| Occurrence {
        identity: NEW_DOC,
        ..document(revision)
    };
    let tip = fixture.store.tip().unwrap();
    assert_eq!(
        fixture
            .publish("new-0", &request(fresh_path("0"), &evidence[0], texts[0]))
            .err(),
        Some(SourceDescriptorError::RevisionNotAdvanced)
    );
    assert_eq!(fixture.store.tip().unwrap(), tip);
    fixture
        .publish("new-1", &request(fresh_path("1"), &evidence[0], texts[0]))
        .unwrap();

    // Other classes name no head.
    let message_evidence = fixture.retain("msg-head", "message text");
    assert_eq!(
        fixture
            .publish(
                "message-with-head",
                &SourceDescriptorRequest {
                    expected_head: Some(1),
                    ..request(message(MSG_A, "1"), &message_evidence, "message text")
                },
            )
            .err(),
        Some(SourceDescriptorError::Kernel(KernelError::InvalidInput))
    );
}

fn tool_outcome(byte_length: u64) -> kernel::ToolOutcome {
    kernel::ToolOutcome {
        version: kernel::TOOL_OUTCOME_VERSION,
        status: kernel::ToolStatus::Completed,
        tool_name: "bash".to_string(),
        byte_length,
        truncated: Some(false),
        exit_code: Some(1),
        exception_ref: None,
    }
}

/// D7: a `raw_tool_spans` descriptor stores its outcome record beside the identity, and the record leaves the occurrence encoding unchanged; a record of exactly 1 KiB is accepted. A record on another class, one describing other bytes than its span selects, one of another version, one whose tool name the redactor would rewrite, one of 1 KiB plus one byte, and one whose status disagrees with the representation are refused and write nothing.
#[test]
fn a_tool_descriptor_stores_a_validated_outcome_record() {
    let fixture = Fixture::open();
    let tool_text = "error: line 1\nwarning: two\n";
    let evidence = fixture.retain("tool", tool_text);
    let span = Some(Span { start: 0, end: 13 });
    let tool = |revision| Occurrence {
        class: "raw_tool_spans",
        identity: TOOL,
        revision,
        representation: "tool_output",
        span,
    };
    let recorded = tool_outcome(13);
    let (published, _, _) = fixture
        .publish(
            "tool",
            &SourceDescriptorRequest {
                outcome: Some(&recorded),
                ..request(tool("1"), &evidence, tool_text)
            },
        )
        .unwrap();
    let detail = fixture.detail(&published.object_id).unwrap();
    assert_eq!(detail.outcome.as_ref(), Some(&recorded));
    assert_eq!(
        detail.occurrence_tuple,
        encode(&tool("1"), tool_text).unwrap().tuple,
        "the record is not part of the identity"
    );

    let message_text = "hello";
    let message_evidence = fixture.retain("message", message_text);
    let whole = tool_outcome(tool_text.len() as u64);
    let mut versioned = tool_outcome(13);
    versioned.version = 2;
    let mut secret = tool_outcome(13);
    secret.tool_name = "sk-ant-api03-abcdefghijklmnopqrstuvwxyzABCDEFGH12345678".to_string();
    // A record of exactly 1 KiB is the largest accepted; one byte more is refused. Both names stay within the identity value bound.
    let sized = |exception_bytes: usize| {
        let mut outcome = tool_outcome(13);
        outcome.tool_name = "t".repeat(512);
        outcome.exception_ref = Some("E".repeat(exception_bytes));
        outcome
    };
    let fill = 1024 - sized(0).encode().len();
    assert!(fill <= 512);
    let largest = sized(fill);
    assert_eq!(largest.encode().len(), 1024);
    fixture
        .publish(
            "largest",
            &SourceDescriptorRequest {
                outcome: Some(&largest),
                ..request(tool("2"), &evidence, tool_text)
            },
        )
        .unwrap();
    let oversized = sized(fill + 1);
    let mut disagreeing = tool_outcome(13);
    disagreeing.status = kernel::ToolStatus::Error;
    let tip = fixture.store.tip().unwrap();
    for (label, refused) in [
        (
            "a record on a message",
            SourceDescriptorRequest {
                outcome: Some(&recorded),
                ..request(message(MSG_B, "1"), &message_evidence, message_text)
            },
        ),
        (
            "a byte length of the whole buffer, not the span",
            SourceDescriptorRequest {
                outcome: Some(&whole),
                ..request(tool("3"), &evidence, tool_text)
            },
        ),
        (
            "another version",
            SourceDescriptorRequest {
                outcome: Some(&versioned),
                ..request(tool("3"), &evidence, tool_text)
            },
        ),
        (
            "a secret tool name",
            SourceDescriptorRequest {
                outcome: Some(&secret),
                ..request(tool("3"), &evidence, tool_text)
            },
        ),
        (
            "a record over 1 KiB",
            SourceDescriptorRequest {
                outcome: Some(&oversized),
                ..request(tool("3"), &evidence, tool_text)
            },
        ),
        (
            "an error status on a tool output",
            SourceDescriptorRequest {
                outcome: Some(&disagreeing),
                ..request(tool("3"), &evidence, tool_text)
            },
        ),
    ] {
        assert!(
            matches!(
                fixture.publish(label, &refused),
                Err(SourceDescriptorError::OutcomeRefused)
            ),
            "{label}"
        );
    }
    assert_eq!(
        fixture.store.tip().unwrap(),
        tip,
        "a refusal writes nothing"
    );
}

/// The historical head and the retired-lineage fallback compare revisions as integers: `srcdesc:<lineage>:10` sorts before `srcdesc:<lineage>:9` as text, so a head read in object id order would report 9. A lineage retired at 10 refuses 9 and 10 and republishes at 11, and the head reader serves every class's lineage.
#[test]
fn lineage_heads_compare_revisions_as_integers_across_digit_boundaries() {
    let fixture = Fixture::open();
    let text = "# v\n";
    let evidence = fixture.retain("doc-digits", text);
    let revisions: Vec<String> = (1..=12).map(|revision| revision.to_string()).collect();
    let publish = |key: &str, revision: usize, expected_head: Option<i64>| {
        fixture.publish(
            key,
            &SourceDescriptorRequest {
                expected_head,
                ..request(document(&revisions[revision - 1]), &evidence, text)
            },
        )
    };

    let mut tenth = None;
    for revision in 1..=10 {
        let head = (revision > 1).then(|| i64::try_from(revision - 1).unwrap());
        let (outcome, _, _) = publish(&format!("doc-digits-{revision}"), revision, head).unwrap();
        tenth = Some(outcome.object_id);
    }
    let tenth = tenth.unwrap();
    let lineage = encode(&document("1"), text).unwrap().lineage_id;
    assert_eq!(
        fixture.store.source_lineage_head(&lineage).unwrap(),
        Some(10)
    );

    fixture
        .store
        .commit(intent("doc-digits-retire-10"), |envelope| {
            envelope.retire_observation(&tenth)?;
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(fixture.live(&tenth), Some(false));
    assert_eq!(
        fixture.store.source_lineage_head(&lineage).unwrap(),
        Some(10)
    );
    let tip = fixture.store.tip().unwrap();
    for revision in [9, 10] {
        assert_eq!(
            publish(&format!("doc-digits-stale-{revision}"), revision, Some(10)).err(),
            Some(SourceDescriptorError::RevisionNotAdvanced),
            "revision {revision} is at or below the retired head"
        );
    }
    assert_eq!(
        publish("doc-digits-11-stale-head", 11, Some(9)).err(),
        Some(SourceDescriptorError::HeadMismatch)
    );
    assert_eq!(
        fixture.store.tip().unwrap(),
        tip,
        "every refusal committed nothing"
    );

    let (eleventh, _, _) = publish("doc-digits-11", 11, Some(10)).unwrap();
    assert!(eleventh.replaced_object_id.is_none());
    assert_eq!(
        fixture.store.source_lineage_head(&lineage).unwrap(),
        Some(11)
    );
    let (twelfth, _, _) = publish("doc-digits-12", 12, Some(11)).unwrap();
    assert_eq!(
        twelfth.replaced_object_id.as_deref(),
        Some(eleventh.object_id.as_str())
    );

    // A message lineage reports its own head; a message keeps the live-predecessor rule.
    let message_evidence = fixture.retain("msg-digits", "message text");
    for revision in [9, 10] {
        fixture
            .publish(
                &format!("msg-digits-{revision}"),
                &request(
                    message(MSG_A, &revisions[revision - 1]),
                    &message_evidence,
                    "message text",
                ),
            )
            .unwrap();
    }
    let message_lineage = encode(&message(MSG_A, "1"), "message text")
        .unwrap()
        .lineage_id;
    assert_eq!(
        fixture.store.source_lineage_head(&message_lineage).unwrap(),
        Some(10)
    );
    assert_eq!(
        fixture
            .publish(
                "msg-digits-9-again",
                &request(
                    message(MSG_A, &revisions[8]),
                    &message_evidence,
                    "message text"
                ),
            )
            .err(),
        Some(SourceDescriptorError::RevisionNotAdvanced)
    );
}

/// The `call-other` fixture embeds a wanted `tool_call_id` pair in `parent_message_id` to exercise field-specific identity matching.
#[test]
fn a_writer_reads_the_live_descriptors_of_some_identity_values() {
    let fixture = Fixture::open();
    let text = "output";
    let evidence = fixture.retain("tool", text);
    let call =
        |tool_call_id: &'static str, parent: &'static str| -> Vec<(&'static str, &'static str)> {
            TOOL.iter()
                .map(|&(name, value)| {
                    (
                        name,
                        match name {
                            "tool_call_id" => tool_call_id,
                            "parent_message_id" => parent,
                            _ => value,
                        },
                    )
                })
                .collect()
        };
    let mut wanted = Vec::new();
    for (tool_call_id, parent) in [
        ("call \"q\\ 9", "msg-002"),
        ("call-b", "msg-002"),
        ("call-c", "msg-002"),
        ("call \"]\\", "msg-002"),
        ("\u{547c}\u{3073}\u{51fa}\u{3057}-\u{e9}", "msg-002"),
        ("call-other", "[\"tool_call_id\",\"call-b\"]"),
    ] {
        let identity = call(tool_call_id, parent);
        let (published, _, _) = fixture
            .publish(
                tool_call_id,
                &request(
                    Occurrence {
                        class: "raw_tool_spans",
                        identity: &identity,
                        revision: "1",
                        representation: "tool_output",
                        span: None,
                    },
                    &evidence,
                    text,
                ),
            )
            .unwrap();
        if tool_call_id != "call-other" {
            wanted.push(published.object_id);
        }
    }
    wanted.sort();
    let values = [
        "call \"q\\ 9",
        "call-b",
        "call-c",
        "call \"]\\",
        "\u{547c}\u{3073}\u{51fa}\u{3057}-\u{e9}",
    ];
    let one = std::num::NonZeroUsize::new(1).unwrap();
    fixture
        .store
        .commit(intent("read"), |envelope| {
            let read = |envelope: &kernel::Envelope<'_>| -> Result<Vec<String>, KernelError> {
                let mut found = Vec::new();
                let mut after = None;
                loop {
                    let page = envelope.live_source_descriptors_with(
                        OccurrenceClass::RawToolSpans,
                        "tool_call_id",
                        &values,
                        after.as_deref(),
                        one,
                    )?;
                    found.extend(page.rows.into_iter().map(|row| row.object_id));
                    match page.next {
                        Some(next) => after = Some(next),
                        None => return Ok(found),
                    }
                }
            };
            assert_eq!(
                read(envelope)?,
                wanted,
                "every matching row, in object id order"
            );
            envelope.retire_observation(&wanted[0])?;
            assert_eq!(
                read(envelope)?,
                wanted[1..],
                "the commit's own retirement is seen"
            );
            assert_eq!(
                envelope
                    .live_source_descriptors_with(
                        OccurrenceClass::RawToolSpans,
                        "not_an_identity_field",
                        &values,
                        None,
                        one,
                    )
                    .map(|page| page.rows.len()),
                Err(KernelError::InvalidInput)
            );
            Ok(String::new())
        })
        .unwrap();
}

/// In the order of the writes and not of the object ids. What is left out is a row of another scope or of none, of another class, and one that was retired, and the last two take a place in the page that looks at them: the scope has six observations, of which the second was retired and the last is a message.
#[test]
fn a_scopes_live_descriptors_of_one_class_are_paged_in_the_order_of_their_writes() {
    let fixture = Fixture::open();
    let other = |envelope: &mut kernel::Envelope<'_>| {
        envelope.insert_scope(kernel::ScopeSpec {
            scope_id: "project:other".to_string(),
            object_id: "project:other".to_string(),
            source_id: "project:other".to_string(),
            domain_id: DOMAIN.to_string(),
            source_kind: "kernel_route".to_string(),
            source_revision: 1,
            sensitivity: Sensitivity::Normal,
            terms: vec![],
        })?;
        Ok(String::new())
    };
    fixture.store.commit(intent("other"), other).unwrap();
    let evidence = fixture.retain("tool", "output");
    let publish = |call: &'static str, scope_id: Option<&str>| {
        let mut identity = TOOL.to_vec();
        identity[4].1 = call;
        let occurrence = Occurrence {
            class: "raw_tool_spans",
            representation: "tool_output",
            ..message(&identity, "1")
        };
        let wanted = SourceDescriptorRequest {
            scope_id,
            ..request(occurrence, &evidence, "output")
        };
        fixture.publish(call, &wanted).unwrap().0.object_id
    };
    let mut wanted: Vec<String> = ["a", "b", "c", "d", "e"]
        .map(|call| publish(call, Some(SCOPE)))
        .to_vec();
    publish("elsewhere", Some("project:other"));
    publish("nowhere", None);
    fixture
        .publish(
            "message",
            &request(message(MSG_A, "1"), &evidence, "output"),
        )
        .unwrap();
    assert!(
        !wanted.is_sorted(),
        "the ids stand in another order than the writes: {wanted:?}"
    );
    let retire = |envelope: &mut kernel::Envelope<'_>| {
        envelope.retire_observation(&wanted[1])?;
        Ok(String::new())
    };
    fixture.store.commit(intent("retire"), retire).unwrap();
    wanted.remove(1);
    for (rows, pages) in [
        (1, &[1, 0, 1, 1, 1, 0, 0][..]),
        (3, &[2, 2, 0]),
        (4, &[3, 1, 0]),
        (9, &[4, 0]),
    ] {
        let (mut found, mut after, mut read) = (Vec::new(), Some(0), Vec::new());
        while let Some(behind) = after {
            let wait = std::time::Instant::now() + std::time::Duration::from_secs(60);
            let (_, (page, next)) = fixture
                .store
                .preview(wait, |preview| {
                    let rows = std::num::NonZeroUsize::new(rows).unwrap();
                    preview.live_source_descriptors_in_scope(
                        OccurrenceClass::RawToolSpans,
                        SCOPE,
                        behind,
                        rows,
                    )
                })
                .unwrap();
            read.push(page.len());
            found.extend(page.into_iter().map(|row| row.object_id));
            after = next;
        }
        assert_eq!((&found, &*read), (&wanted, pages), "{rows} rows a page");
    }
}

/// Every one- and two-character value over JSON's structural and escaped characters, plus longer values built from them, is found by the narrowed read, and only in its own field. Each value has two decoys: one whose `parent_message_id` spells the value's `["tool_call_id", value]` pair, and one whose `session_id` holds the value itself.
#[test]
fn a_narrowed_read_finds_every_escaped_value_in_its_own_field() {
    let fixture = Fixture::open();
    let text = "output";
    let evidence = fixture.retain("tool", text);
    let alphabet = ["\"", "\\", "[", "]", ",", "a", "\u{e9}"];
    let mut values: Vec<String> = alphabet.iter().map(|one| (*one).to_owned()).collect();
    for first in alphabet {
        for second in alphabet {
            values.push(format!("{first}{second}"));
        }
    }
    values.extend(
        [
            "\"]",
            "\\\"]",
            "\\\\\"]",
            "\",\"",
            "[\"tool_call_id\",\"x\"]",
            "\\u0022",
            "\u{2028}\u{2029}",
        ]
        .map(str::to_owned),
    );
    let mut seen = std::collections::HashSet::new();
    values.retain(|value| seen.insert(value.clone()));
    let identity = |tool_call_id: &str, session: &str, parent: &str| -> Vec<(String, String)> {
        TOOL.iter()
            .map(|&(name, value)| {
                let value = match name {
                    "tool_call_id" => tool_call_id,
                    "session_id" => session,
                    "parent_message_id" => parent,
                    _ => value,
                };
                (name.to_owned(), value.to_owned())
            })
            .collect()
    };
    let mut wanted = Vec::new();
    for (index, value) in values.iter().enumerate() {
        let pair = serde_json::to_string(&("tool_call_id", value)).unwrap();
        for (key, fields, keep) in [
            (
                format!("value-{index}"),
                identity(value, "sess-01", "msg-002"),
                true,
            ),
            (
                format!("pair-{index}"),
                identity(&format!("decoy-pair-{index}"), "sess-01", &pair),
                false,
            ),
            (
                format!("field-{index}"),
                identity(&format!("decoy-field-{index}"), value, "msg-002"),
                false,
            ),
        ] {
            let fields: Vec<(&str, &str)> = fields
                .iter()
                .map(|(name, value)| (name.as_str(), value.as_str()))
                .collect();
            let (published, _, _) = fixture
                .publish(
                    &key,
                    &request(
                        Occurrence {
                            class: "raw_tool_spans",
                            identity: &fields,
                            revision: "1",
                            representation: "tool_output",
                            span: None,
                        },
                        &evidence,
                        text,
                    ),
                )
                .unwrap();
            if keep {
                wanted.push(published.object_id);
            }
        }
    }
    wanted.sort();
    let wanted_values: Vec<&str> = values.iter().map(String::as_str).collect();
    let seven = std::num::NonZeroUsize::new(7).unwrap();
    fixture
        .store
        .commit(intent("read-escaped"), |envelope| {
            let read = |values: &[&str]| -> Result<Vec<kernel::LiveDescriptor>, KernelError> {
                let mut found = Vec::new();
                let mut after = None;
                loop {
                    let page = envelope.live_source_descriptors_with(
                        OccurrenceClass::RawToolSpans,
                        "tool_call_id",
                        values,
                        after.as_deref(),
                        seven,
                    )?;
                    found.extend(page.rows);
                    match page.next {
                        Some(next) => after = Some(next),
                        None => return Ok(found),
                    }
                }
            };
            let found: Vec<String> = read(&wanted_values)?
                .into_iter()
                .map(|row| row.object_id)
                .collect();
            assert_eq!(found, wanted, "every value, and no decoy");
            for value in &values {
                let rows = read(&[value.as_str()])?;
                assert_eq!(rows.len(), 1, "{value:?} alone");
                assert_eq!(rows[0].detail.identity[4].1, *value);
            }
            Ok(String::new())
        })
        .unwrap();
}

/// A candidate whose cited evidence is invalidated stays out of its narrowed page, and paging past it reaches the later matches: the first page holds no row while `next` names a later page.
#[test]
fn a_narrowed_read_applies_evidence_liveness_to_its_candidates() {
    let fixture = Fixture::open();
    let calls = ["call-a", "call-b", "call-c"];
    let mut published = Vec::new();
    for call in calls {
        let text = format!("output of {call}");
        let evidence = fixture.retain(call, &text);
        let identity: Vec<(&str, &str)> = TOOL
            .iter()
            .map(|&(name, value)| (name, if name == "tool_call_id" { call } else { value }))
            .collect();
        let (outcome, _, _) = fixture
            .publish(
                call,
                &request(
                    Occurrence {
                        class: "raw_tool_spans",
                        identity: &identity,
                        revision: "1",
                        representation: "tool_output",
                        span: None,
                    },
                    &evidence,
                    &text,
                ),
            )
            .unwrap();
        published.push((outcome.object_id, evidence.0));
    }
    published.sort();
    rusqlite::Connection::open_with_flags(
        fixture.root.path().join("kernel.sqlite"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE,
    )
    .unwrap()
    .execute(
        "UPDATE evidence_meta SET invalidated_commit_seq=(SELECT MAX(commit_seq) FROM commit_log)
         WHERE evidence_id=?1",
        [&published[0].1],
    )
    .unwrap();
    let one = std::num::NonZeroUsize::new(1).unwrap();
    fixture
        .store
        .commit(intent("read-evidence"), |envelope| {
            let first = envelope.live_source_descriptors_with(
                OccurrenceClass::RawToolSpans,
                "tool_call_id",
                &calls,
                None,
                one,
            )?;
            assert!(
                first.rows.is_empty(),
                "the dead evidence's descriptor stays out"
            );
            assert_eq!(first.next.as_deref(), Some(published[0].0.as_str()));
            let mut found = Vec::new();
            let mut after = first.next;
            while let Some(cursor) = after {
                let page = envelope.live_source_descriptors_with(
                    OccurrenceClass::RawToolSpans,
                    "tool_call_id",
                    &calls,
                    Some(&cursor),
                    one,
                )?;
                found.extend(page.rows.into_iter().map(|row| row.object_id));
                after = page.next;
            }
            assert_eq!(found, [published[1].0.clone(), published[2].0.clone()]);
            Ok(String::new())
        })
        .unwrap();
}

/// The page bound counts examined live descriptors, including those filtered out, so callers can pause between bounded scans.
#[test]
fn a_narrowed_page_examines_at_most_its_bound() {
    let fixture = Fixture::open();
    let text = "output";
    let evidence = fixture.retain("tool", text);
    let mut matching = None;
    for call in [
        "call-other-1",
        "call-other-2",
        "call-other-3",
        "call-wanted",
    ] {
        let identity: Vec<(&str, &str)> = TOOL
            .iter()
            .map(|&(name, value)| (name, if name == "tool_call_id" { call } else { value }))
            .collect();
        let (published, _, _) = fixture
            .publish(
                call,
                &request(
                    Occurrence {
                        class: "raw_tool_spans",
                        identity: &identity,
                        revision: "1",
                        representation: "tool_output",
                        span: None,
                    },
                    &evidence,
                    text,
                ),
            )
            .unwrap();
        if call == "call-wanted" {
            matching = Some(published.object_id);
        }
    }
    let one = std::num::NonZeroUsize::new(1).unwrap();
    fixture
        .store
        .commit(intent("read-bounded"), |envelope| {
            let mut pages = 0;
            let mut found = Vec::new();
            let mut after: Option<String> = None;
            loop {
                let page = envelope.live_source_descriptors_with(
                    OccurrenceClass::RawToolSpans,
                    "tool_call_id",
                    &["call-wanted"],
                    after.as_deref(),
                    one,
                )?;
                pages += 1;
                assert!(page.rows.len() <= 1);
                found.extend(page.rows.into_iter().map(|row| row.object_id));
                match page.next {
                    Some(next) => after = Some(next),
                    None => break,
                }
            }
            assert_eq!(pages, 4, "one page per examined descriptor");
            assert_eq!(found, [matching.clone().unwrap()]);
            let none = envelope.live_source_descriptors_with(
                OccurrenceClass::RawToolSpans,
                "tool_call_id",
                &[],
                None,
                one,
            )?;
            assert!(none.rows.is_empty());
            assert_eq!(none.next, None, "an empty value set examines no descriptor");
            Ok(String::new())
        })
        .unwrap();
}

/// One value reads exactly its descriptors: a row whose identity holds the value's text in another field, or inside a longer value, is not a match, and the result equals the read a two-value set takes. Paging by one row walks the matches in object id order, the commit's own retirement is seen, and a value no descriptor holds reads no rows.
#[test]
fn a_writer_reads_one_identity_value_past_its_decoys() {
    let fixture = Fixture::open();
    let text = "output";
    let evidence = fixture.retain("tool", text);
    let tool =
        |parent: &'static str, tool_call_id: &'static str| -> Vec<(&'static str, &'static str)> {
            TOOL.iter()
                .map(|&(name, value)| match name {
                    "parent_message_id" => (name, parent),
                    "tool_call_id" => (name, tool_call_id),
                    _ => (name, value),
                })
                .collect()
        };
    let mut wanted = Vec::new();
    for (key, parent, tool_call_id) in [
        ("b-1", "msg-1", "call-b"),
        ("b-2", "msg-2", "call-b"),
        ("longer", "msg-3", "call-bb"),
        ("parent", "call-b", "call-x"),
        ("other", "msg-4", "call-c"),
    ] {
        let identity = tool(parent, tool_call_id);
        let (published, _, _) = fixture
            .publish(
                key,
                &request(
                    Occurrence {
                        class: "raw_tool_spans",
                        identity: &identity,
                        revision: "1",
                        representation: "tool_output",
                        span: None,
                    },
                    &evidence,
                    text,
                ),
            )
            .unwrap();
        if tool_call_id == "call-b" {
            wanted.push(published.object_id);
        }
    }
    wanted.sort();
    let one = std::num::NonZeroUsize::new(1).unwrap();
    let read =
        |envelope: &kernel::Envelope<'_>, values: &[&str]| -> Result<Vec<String>, KernelError> {
            let mut found = Vec::new();
            let mut after = None;
            loop {
                let page = envelope.live_source_descriptors_with(
                    OccurrenceClass::RawToolSpans,
                    "tool_call_id",
                    values,
                    after.as_deref(),
                    one,
                )?;
                found.extend(page.rows.into_iter().map(|row| row.object_id));
                match page.next {
                    Some(next) => after = Some(next),
                    None => return Ok(found),
                }
            }
        };
    fixture
        .store
        .commit(intent("read-one"), |envelope| {
            assert_eq!(
                read(envelope, &["call-b"])?,
                wanted,
                "exactly the matching rows"
            );
            assert_eq!(
                read(envelope, &["call-b", "call-none"])?,
                wanted,
                "a two-value set agrees"
            );
            envelope.retire_observation(&wanted[0])?;
            assert_eq!(
                read(envelope, &["call-b"])?,
                wanted[1..],
                "the commit's own retirement is seen"
            );
            assert!(
                read(envelope, &["call-none"])?.is_empty(),
                "a value no descriptor holds reads no rows"
            );
            Ok(String::new())
        })
        .unwrap();
}

/// The lineage read: `live_source_descriptor_of_lineage` returns the one live revision of exactly the named lineage among neighboring lineages of the class, the revision that supersedes it, and `None` once the commit retires it or for a lineage with no descriptor; `live_source_descriptors_of_lineages` returns the same row for each lineage it names, in input order, a repeated lineage included, and refuses a corrupt row as the single read does; `live_source_descriptor_digest_of_lineage` returns the checked row's evidence digest, `None` where the checked read returns `None`, and the stored digest of a row the checks refuse; and both single reads refuse a lineage range holding two live rows.
#[test]
fn a_writer_reads_the_live_revision_of_one_lineage() {
    let fixture = Fixture::open();
    let text = "output";
    let evidence = fixture.retain("tool", text);
    let call = |tool_call_id: &'static str| -> Vec<(&'static str, &'static str)> {
        TOOL.iter()
            .map(|&(name, value)| {
                (
                    name,
                    if name == "tool_call_id" {
                        tool_call_id
                    } else {
                        value
                    },
                )
            })
            .collect()
    };
    let mut published = BTreeMap::new();
    for tool_call_id in ["call-a", "call-b", "call-c"] {
        let identity = call(tool_call_id);
        let (descriptor, _, _) = fixture
            .publish(
                tool_call_id,
                &request(
                    Occurrence {
                        class: "raw_tool_spans",
                        identity: &identity,
                        revision: "1",
                        representation: "tool_output",
                        span: None,
                    },
                    &evidence,
                    text,
                ),
            )
            .unwrap();
        published.insert(tool_call_id, descriptor);
    }
    let lineage = |tool_call_id: &str| published[tool_call_id].lineage_id.clone();
    let unknown = "0".repeat(64);
    let lineages = vec![
        lineage("call-c"),
        unknown.clone(),
        lineage("call-a"),
        lineage("call-b"),
    ];
    let one_by_one = |envelope: &kernel::Envelope<'_>| -> Result<Vec<_>, kernel::KernelError> {
        lineages
            .iter()
            .map(|id| envelope.live_source_descriptor_of_lineage(OccurrenceClass::RawToolSpans, id))
            .collect()
    };
    fixture
        .store
        .commit(intent("read lineage"), |envelope| {
            let batch = envelope
                .live_source_descriptors_of_lineages(OccurrenceClass::RawToolSpans, &lineages)?;
            assert_eq!(batch, one_by_one(envelope)?);
            assert_eq!(batch.iter().filter(|row| row.is_some()).count(), 3);
            let repeated = envelope.live_source_descriptors_of_lineages(
                OccurrenceClass::RawToolSpans,
                &[lineage("call-a"), lineage("call-a")],
            )?;
            assert!(repeated[0].is_some());
            assert_eq!(
                repeated[0], repeated[1],
                "a repeated lineage reads its row twice"
            );
            assert_eq!(
                envelope.live_source_descriptors_of_lineages(OccurrenceClass::RawToolSpans, &[])?,
                Vec::new()
            );
            assert_eq!(
                envelope.live_source_descriptors_of_lineages(
                    OccurrenceClass::RepositoryDocuments,
                    &lineages
                )?,
                vec![None; 4],
                "the batch read is per class"
            );
            for tool_call_id in ["call-a", "call-b", "call-c"] {
                let row = envelope
                    .live_source_descriptor_of_lineage(
                        OccurrenceClass::RawToolSpans,
                        &lineage(tool_call_id),
                    )?
                    .expect("a live revision");
                assert_eq!(row.object_id, published[tool_call_id].object_id);
                assert_eq!(row.detail.lineage_id, lineage(tool_call_id));
            }
            assert_eq!(
                envelope
                    .live_source_descriptor_of_lineage(OccurrenceClass::RawToolSpans, &unknown)?,
                None
            );
            assert_eq!(
                envelope.live_source_descriptor_of_lineage(
                    OccurrenceClass::RepositoryDocuments,
                    &lineage("call-b")
                )?,
                None,
                "the read is per class"
            );
            envelope.retire_observation(&published["call-b"].object_id)?;
            assert_eq!(
                envelope.live_source_descriptor_of_lineage(
                    OccurrenceClass::RawToolSpans,
                    &lineage("call-b")
                )?,
                None,
                "the commit's own retirement is seen"
            );
            assert!(
                envelope
                    .live_source_descriptor_of_lineage(
                        OccurrenceClass::RawToolSpans,
                        &lineage("call-c")
                    )?
                    .is_some(),
                "a neighbor's retirement leaves the lineage live"
            );
            let batch = envelope
                .live_source_descriptors_of_lineages(OccurrenceClass::RawToolSpans, &lineages)?;
            assert_eq!(batch, one_by_one(envelope)?);
            assert_eq!(batch[3], None, "the batch sees the commit's own retirement");
            Ok(String::new())
        })
        .unwrap();
    let identity = call("call-a");
    let (second, _, _) = fixture
        .publish(
            "call-a-2",
            &request(
                Occurrence {
                    class: "raw_tool_spans",
                    identity: &identity,
                    revision: "2",
                    representation: "tool_output",
                    span: None,
                },
                &evidence,
                text,
            ),
        )
        .unwrap();
    let (_, row) = fixture
        .store
        .preview(
            std::time::Instant::now() + std::time::Duration::from_secs(5),
            |preview| {
                preview.live_source_descriptor_of_lineage(
                    OccurrenceClass::RawToolSpans,
                    &lineage("call-a"),
                )
            },
        )
        .unwrap();
    assert_eq!(
        row.map(|row| row.object_id),
        Some(second.object_id.clone()),
        "a superseding revision is the live one"
    );
    let connection = rusqlite::Connection::open_with_flags(
        fixture.root.path().join("kernel.sqlite"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE,
    )
    .unwrap();
    let payload: Vec<u8> = connection
        .query_row(
            "SELECT observation_payload FROM observations WHERE object_id=?1",
            [&published["call-c"].object_id],
            |row| row.get(0),
        )
        .unwrap();
    let mut stored: Value = serde_json::from_slice(&payload).unwrap();
    let mut detail: SourceDescriptorDetail =
        serde_json::from_str(stored["detail"].as_str().unwrap()).unwrap();
    detail.evidence_id = "other-evidence".to_string();
    stored["detail"] = Value::String(serde_json::to_string(&detail).unwrap());
    connection
        .execute(
            "UPDATE observations SET observation_payload=?1 WHERE object_id=?2",
            rusqlite::params![
                serde_json::to_vec(&stored).unwrap(),
                published["call-c"].object_id
            ],
        )
        .unwrap();
    drop(connection);
    fixture
        .store
        .commit(intent("read corrupt lineage"), |envelope| {
            assert_eq!(
                envelope.live_source_descriptor_of_lineage(
                    OccurrenceClass::RawToolSpans,
                    &lineage("call-c")
                ),
                Err(kernel::KernelError::CorruptCanonicalRow)
            );
            assert_eq!(
                envelope
                    .live_source_descriptors_of_lineages(OccurrenceClass::RawToolSpans, &lineages),
                Err(kernel::KernelError::CorruptCanonicalRow)
            );
            assert!(
                envelope.live_source_descriptors_of_lineages(
                    OccurrenceClass::RawToolSpans,
                    &[lineage("call-a")]
                )?[0]
                    .is_some(),
                "a corrupt neighbor leaves another lineage readable"
            );
            Ok(String::new())
        })
        .unwrap();
    // The digest read names the evidence digest of the row the checked read returns, `None` where
    // it returns `None`, and the stored evidence digest of a row the checks refuse.
    let target = fixture.store.capture_commit_read_target().unwrap();
    fixture
        .store
        .read_at(
            target,
            &kernel::applicability::EvalBudget::unbounded(),
            |snapshot| {
                for id in &lineages {
                    let digest = snapshot.live_source_descriptor_digest_of_lineage(
                        OccurrenceClass::RawToolSpans,
                        id,
                    )?;
                    match snapshot
                        .live_source_descriptor_of_lineage(OccurrenceClass::RawToolSpans, id)
                    {
                        Ok(row) => {
                            assert_eq!(digest, row.map(|row| row.detail.artifact_digest), "{id}");
                        }
                        Err(error) => {
                            assert_eq!(error, kernel::KernelError::CorruptCanonicalRow);
                            assert_eq!(*id, lineage("call-c"));
                            assert_eq!(digest, Some(evidence.1.clone()));
                        }
                    }
                }
                assert_eq!(
                    snapshot.live_source_descriptor_digest_of_lineage(
                        OccurrenceClass::RepositoryDocuments,
                        &lineage("call-a")
                    )?,
                    None,
                    "the digest read is per class"
                );
                Ok::<_, kernel::ClaimFactsError>(())
            },
        )
        .unwrap();
    // A second live row in call-a's lineage range, sorting before the live revision, so a read that
    // kept the last of two rows would return that revision: both reads refuse the range.
    let connection = rusqlite::Connection::open(fixture.root.path().join("kernel.sqlite")).unwrap();
    let copy = kernel::descriptor_object_id(&lineage("call-a"), "0");
    connection
        .execute(
            "INSERT INTO object_registry(object_id,object_kind,domain_id,source_kind,source_id,
               source_revision,created_commit_seq,invalidated_commit_seq,superseded_by,
               sensitivity_class)
             SELECT ?2,object_kind,domain_id,source_kind,source_id,source_revision,
               created_commit_seq,invalidated_commit_seq,superseded_by,sensitivity_class
             FROM object_registry WHERE object_id=?1",
            [&second.object_id, &copy],
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO observations(observation_id,object_id,proposition_id,scope_id,anchor_id,
               evidence_id,observation_kind,observation_payload,observed_at,created_commit_seq,
               invalidated_commit_seq,superseded_by,sensitivity_class)
             SELECT observation_id||'x',?2,proposition_id,scope_id,anchor_id,evidence_id,
               observation_kind,observation_payload,observed_at,created_commit_seq,
               invalidated_commit_seq,superseded_by,sensitivity_class
             FROM observations WHERE object_id=?1",
            [&second.object_id, &copy],
        )
        .unwrap();
    drop(connection);
    let target = fixture.store.capture_commit_read_target().unwrap();
    fixture
        .store
        .read_at(
            target,
            &kernel::applicability::EvalBudget::unbounded(),
            |snapshot| {
                let class = OccurrenceClass::RawToolSpans;
                assert_eq!(
                    snapshot.live_source_descriptor_digest_of_lineage(class, &lineage("call-a")),
                    Err(kernel::KernelError::CorruptCanonicalRow)
                );
                assert_eq!(
                    snapshot.live_source_descriptor_of_lineage(class, &lineage("call-a")),
                    Err(kernel::KernelError::CorruptCanonicalRow)
                );
                Ok::<_, kernel::ClaimFactsError>(())
            },
        )
        .unwrap();
}

/// The evidence liveness read answers every requested position: a repeated id
/// answers at each of its positions, an id that only resembles a stored id
/// (a prefix, or one holding JSON escapes) answers `Unknown`, an empty request
/// answers an empty list, and a full batch keeps request order.
#[test]
fn evidence_liveness_answers_each_requested_position() {
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use kernel::EvidenceLiveness::{Live, Retired, Unknown};
    use kernel::MAX_EVIDENCE_LIVENESS_IDS;
    use kernel::applicability::EvalBudget;

    let fixture = Fixture::open();
    let (retired, _) = fixture.retain("retired", "retired text");
    let (live, _) = fixture.retain("live", "live text");
    rusqlite::Connection::open_with_flags(
        fixture.root.path().join("kernel.sqlite"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE,
    )
    .unwrap()
    .execute(
        "UPDATE evidence_meta SET invalidated_commit_seq=(SELECT MAX(commit_seq) FROM commit_log)
         WHERE evidence_id=?1",
        [&retired],
    )
    .unwrap();
    let target = fixture.store.capture_commit_read_target().unwrap();
    let budget = EvalBudget::new(
        Some(Instant::now() + Duration::from_secs(60)),
        Arc::default(),
    );
    let read = |ids: &[&str]| {
        fixture
            .store
            .evidence_liveness_at_within_budget(ids, target, &budget)
            .unwrap()
    };
    assert_eq!(read(&[]), []);
    let prefix = &live[..live.len() - 1];
    let escaped = format!("{live}\"\\\u{1}\u{e9}");
    assert_eq!(
        read(&[
            &live, &retired, prefix, &live, &escaped, &retired, "", &live
        ]),
        [
            Live, Retired, Unknown, Live, Unknown, Retired, Unknown, Live
        ]
    );
    let mut full = vec!["evidence-never"; MAX_EVIDENCE_LIVENESS_IDS];
    full[0] = &retired;
    full[MAX_EVIDENCE_LIVENESS_IDS - 1] = &live;
    let answered = read(&full);
    assert_eq!(answered.len(), MAX_EVIDENCE_LIVENESS_IDS);
    assert_eq!(answered[0], Retired);
    assert_eq!(answered[MAX_EVIDENCE_LIVENESS_IDS - 1], Live);
    assert!(
        answered[1..MAX_EVIDENCE_LIVENESS_IDS - 1]
            .iter()
            .all(|liveness| *liveness == Unknown)
    );
}

/// The evidence-keyed read returns the live descriptor of the requested class citing an evidence
/// id at the requested sequence: the first in object id order when equal texts share the
/// evidence, the next one after a retirement, `Retired` once none of the class is live or the
/// evidence is invalidated, and `Uncited` for evidence the class never cited, a `messages`
/// descriptor included. It applies the page read's row checks and honors the budget.
#[test]
fn the_evidence_keyed_read_returns_the_live_document_descriptor_citing_the_evidence() {
    use std::sync::Arc;

    use kernel::CitingDescriptor::{Live, Retired, Uncited};
    use kernel::applicability::EvalBudget;

    let fixture = Fixture::open();
    let budget = EvalBudget::unbounded();
    let read = |class, evidence_id: &str, at| {
        fixture
            .store
            .source_descriptor_citing_evidence(class, evidence_id, at, &budget)
    };
    let live_id = |found: Result<kernel::CitingDescriptor, KernelError>| match found.unwrap() {
        Live(row) => row.object_id,
        other => panic!("expected a live descriptor, found {other:?}"),
    };
    let docs = OccurrenceClass::RepositoryDocuments;
    let text = "# Architecture\n";
    let evidence = fixture.retain("doc", text);
    let structure: &[(&str, &str)] = &[
        ("project_id", "proj-a"),
        ("repository_id", "repo-0"),
        ("relative_path", "STRUCTURE.md"),
    ];
    let (architecture, first, _) = fixture
        .publish("doc-architecture", &request(document("1"), &evidence, text))
        .unwrap();
    assert_eq!(
        read(docs, &evidence.0, first - 1),
        Ok(Uncited),
        "a descriptor created after the sequence has not cited the evidence by it"
    );
    let found = read(docs, &evidence.0, first).unwrap();
    let Live(row) = &found else {
        panic!("expected a live descriptor, found {found:?}")
    };
    assert_eq!(row.object_id, architecture.object_id);
    assert_eq!(row.detail.evidence_id, evidence.0);
    assert_eq!(row.detail.artifact_digest, evidence.1);
    assert_eq!(row.byte_length, text.len() as u64);
    assert!(
        row.detail
            .identity
            .contains(&("relative_path".to_string(), "ARCHITECTURE.md".to_string()))
    );
    let (structure, second, _) = fixture
        .publish(
            "doc-structure",
            &request(
                Occurrence {
                    identity: structure,
                    ..document("1")
                },
                &evidence,
                text,
            ),
        )
        .unwrap();
    let (low, high) = if architecture.object_id < structure.object_id {
        (architecture.object_id.clone(), structure.object_id.clone())
    } else {
        (structure.object_id.clone(), architecture.object_id.clone())
    };
    assert_eq!(live_id(read(docs, &evidence.0, second)), low);
    let retire = |key: &str, object_id: &str| {
        fixture
            .store
            .commit(intent(key), |envelope| {
                envelope.retire_observation(object_id)?;
                Ok(String::new())
            })
            .unwrap()
            .commit_seq
    };
    let third = retire("retire-low", &low);
    assert_eq!(live_id(read(docs, &evidence.0, third)), high);
    let fourth = retire("retire-high", &high);
    assert_eq!(read(docs, &evidence.0, fourth), Ok(Retired));
    assert_eq!(
        live_id(read(docs, &evidence.0, first)),
        architecture.object_id,
        "an earlier sequence still reads its live descriptor"
    );

    let message_text = "Deploy failed";
    let message_evidence = fixture.retain("message", message_text);
    let (message, at, _) = fixture
        .publish(
            "message",
            &request(message(MSG_A, "1"), &message_evidence, message_text),
        )
        .unwrap();
    assert_eq!(
        read(docs, &message_evidence.0, at),
        Ok(Uncited),
        "a messages descriptor is outside the documents class"
    );
    assert_eq!(
        live_id(read(OccurrenceClass::Messages, &message_evidence.0, at)),
        message.object_id
    );
    assert_eq!(read(docs, "evidence-never", at), Ok(Uncited));

    let config_text = "[package]\n";
    let config_evidence = fixture.retain("config", config_text);
    let config_identity: &[(&str, &str)] = &[
        ("project_id", "proj-a"),
        ("repository_id", "repo-0"),
        ("relative_path", "Cargo.toml"),
    ];
    let (config, published, _) = fixture
        .publish(
            "config",
            &request(
                Occurrence {
                    identity: config_identity,
                    ..document("1")
                },
                &config_evidence,
                config_text,
            ),
        )
        .unwrap();
    let connection = rusqlite::Connection::open_with_flags(
        fixture.root.path().join("kernel.sqlite"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE,
    )
    .unwrap();
    let invalidated = fixture.store.tip().unwrap() + 1;
    fixture
        .store
        .commit(intent("later"), |_| Ok(String::new()))
        .unwrap();
    connection
        .execute(
            "UPDATE evidence_meta SET invalidated_commit_seq=?1 WHERE evidence_id=?2",
            rusqlite::params![invalidated, config_evidence.0],
        )
        .unwrap();
    assert_eq!(read(docs, &config_evidence.0, invalidated), Ok(Retired));
    assert_eq!(
        live_id(read(docs, &config_evidence.0, published)),
        config.object_id
    );

    let tip = fixture.store.tip().unwrap();
    assert_eq!(
        read(docs, &message_evidence.0, tip + 1),
        Err(KernelError::FutureSnapshot)
    );
    assert_eq!(
        read(docs, &message_evidence.0, -1),
        Err(KernelError::InvalidInput)
    );
    let cancelled = EvalBudget::new(None, Arc::new(true.into()));
    assert_eq!(
        fixture.store.source_descriptor_citing_evidence(
            OccurrenceClass::Messages,
            &message_evidence.0,
            tip,
            &cancelled
        ),
        Err(KernelError::Deadline)
    );

    let payload: Vec<u8> = connection
        .query_row(
            "SELECT observation_payload FROM observations WHERE object_id=?1",
            [&message.object_id],
            |row| row.get(0),
        )
        .unwrap();
    let mut stored: Value = serde_json::from_slice(&payload).unwrap();
    let mut detail: SourceDescriptorDetail =
        serde_json::from_str(stored["detail"].as_str().unwrap()).unwrap();
    detail.class = "repository_documents".to_string();
    stored["detail"] = Value::String(serde_json::to_string(&detail).unwrap());
    connection
        .execute(
            "UPDATE observations SET observation_payload=?1 WHERE object_id=?2",
            rusqlite::params![serde_json::to_vec(&stored).unwrap(), message.object_id],
        )
        .unwrap();
    assert_eq!(
        read(OccurrenceClass::Messages, &message_evidence.0, tip),
        Err(KernelError::CorruptCanonicalRow),
        "a stored class other than the requested one is refused"
    );
}

/// A newer revision of a cited lineage supersedes the cited revision: evidence the new revision
/// also cites resolves to it, and evidence it no longer cites reads `Retired`.
#[test]
fn the_evidence_keyed_read_follows_document_supersession() {
    use kernel::CitingDescriptor::{Live, Retired};
    use kernel::applicability::EvalBudget;

    let budget = EvalBudget::unbounded();
    let docs = OccurrenceClass::RepositoryDocuments;
    for same_evidence in [false, true] {
        let fixture = Fixture::open();
        let text = "# First\n";
        let first = fixture.retain("first", text);
        fixture
            .publish("first", &request(document("1"), &first, text))
            .unwrap();
        let next_text = if same_evidence { text } else { "# Second\n" };
        let next = if same_evidence {
            first.clone()
        } else {
            fixture.retain("second", next_text)
        };
        let (successor, at, _) = fixture
            .publish(
                "second",
                &SourceDescriptorRequest {
                    expected_head: Some(1),
                    ..request(document("2"), &next, next_text)
                },
            )
            .unwrap();
        let found = fixture
            .store
            .source_descriptor_citing_evidence(docs, &first.0, at, &budget)
            .unwrap();
        if same_evidence {
            let Live(row) = found else {
                panic!("expected the successor, found {found:?}")
            };
            assert_eq!(row.object_id, successor.object_id);
            assert_eq!(row.detail.revision, "2");
        } else {
            assert_eq!(found, Retired);
        }
    }
}

/// The listing by which a session's deletion finds its evidence, and the read of a digest's live evidence that an erase makes. The harness captures left without a live descriptor are those alone whose retired descriptor names the session and whose evidence is of the harness capture class and live, and the live evidence of a digest leaves an ended row out. It rejects a listing that takes evidence of another class, of another session or beside a live descriptor along.
#[test]
fn a_sessions_captures_without_a_live_descriptor_are_listed_and_ended_evidence_is_not() {
    let fixture = Fixture::open();
    let mut digest = String::new();
    let shared = "text of two captures";
    for (key, text, identity, class) in [
        (
            "ended",
            shared,
            MSG_A,
            kernel::HARNESS_CAPTURE_RETENTION_CLASS,
        ),
        (
            "current",
            shared,
            MSG_B,
            kernel::HARNESS_CAPTURE_RETENTION_CLASS,
        ),
        ("canonical", "text of record", MSG_A, "canonical"),
    ] {
        let handle = fixture.store.ingest_exact_artifact(ArtifactIngestRequest {
            intent: intent(&format!("artifact-{key}")),
            payload: text.as_bytes().to_vec(),
            evidence_id: format!("evidence-{key}"),
            object_id: format!("evidence-object-{key}"),
            object_kind: "evidence".to_string(),
            domain_id: DOMAIN.to_string(),
            source_kind: "tool_output".to_string(),
            source_id: format!("native/{key}"),
            source_revision: 1,
            media_type: "text/plain".to_string(),
            retention_class: class.to_string(),
            retain_until: Some(4_000_000_000_000),
            asserted_sensitivity: Sensitivity::Normal,
            provider_egress: ProviderEgress::RemoteAllowed,
            provenance: None,
        });
        let handle = handle.unwrap();
        let evidence = (handle.evidence_id, handle.digest);
        let revision = if key == "canonical" { "2" } else { "1" };
        let wanted = request(message(identity, revision), &evidence, text);
        let (descriptor, _, _) = fixture.publish(key, &wanted).unwrap();
        if key != "current" {
            let retire = |envelope: &mut kernel::Envelope<'_>| {
                envelope.retire_observation(&descriptor.object_id)?;
                Ok(String::new())
            };
            let retired = intent(&format!("retire-{key}"));
            fixture.store.commit(retired, retire).unwrap();
        }
        if text == shared {
            digest = evidence.1;
        }
    }
    let read = |session: [&str; 3]| {
        let wait = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let read = fixture.store.preview(wait, |preview| {
            let page = std::num::NonZeroUsize::new(8).unwrap();
            let listed = preview.captures_without_live_descriptor(&session, page)?;
            Ok((listed, preview.live_evidence_of(&digest)?))
        });
        read.unwrap().1
    };
    let session = [MSG_A[0].1, MSG_A[1].1, MSG_A[2].1];
    let (listed, mut live) = read(session);
    assert_eq!(
        listed,
        [("evidence-object-ended".to_string(), digest.clone())]
    );
    live.sort();
    assert_eq!(live, ["evidence-object-current", "evidence-object-ended"]);
    assert_eq!(read([session[0], session[1], "another"]).0, []);

    let retire = |envelope: &mut kernel::Envelope<'_>| {
        envelope.retire_evidence("evidence-object-ended")?;
        Ok(String::new())
    };
    fixture.store.commit(intent("retire"), retire).unwrap();
    let left = (Vec::new(), vec!["evidence-object-current".to_string()]);
    assert_eq!(read(session), left);
}

/// `retire_evidence` takes objects of the kind `evidence` alone, and an ingest stores a row under any kind. It rejects a
/// standing that calls such a row retirable, which fails the whole commit that then retires it.
#[test]
fn evidence_whose_object_is_of_another_kind_is_not_retirable() {
    let fixture = Fixture::open();
    let (_, digest) = fixture.retain("plain", "text of an evidence object");
    let filed = fixture
        .store
        .ingest_exact_artifact(ArtifactIngestRequest {
            intent: intent("artifact-filed"),
            payload: b"text of a document".to_vec(),
            evidence_id: "evidence-filed".to_string(),
            object_id: "document-filed".to_string(),
            object_kind: "document".to_string(),
            domain_id: DOMAIN.to_string(),
            source_kind: "tool_output".to_string(),
            source_id: "native/filed".to_string(),
            source_revision: 1,
            media_type: "text/plain".to_string(),
            retention_class: kernel::HARNESS_CAPTURE_RETENTION_CLASS.to_string(),
            retain_until: Some(i64::MAX),
            asserted_sensitivity: Sensitivity::Normal,
            provider_egress: ProviderEgress::RemoteAllowed,
            provenance: None,
        })
        .unwrap();
    let standing = |object: &str| {
        let wait = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let read = fixture
            .store
            .preview(wait, |preview| preview.evidence_standing(object));
        read.unwrap()
            .1
            .map(|standing| (standing.artifact_digest, standing.retirable))
    };
    assert_eq!(standing("evidence-object-plain"), Some((digest, true)));
    assert_eq!(standing("document-filed"), Some((filed.digest, false)));
    let refused = fixture.store.commit(intent("retire-filed"), |envelope| {
        envelope.retire_evidence("document-filed")?;
        Ok(String::new())
    });
    assert_eq!(refused.unwrap_err(), KernelError::NotFound);
}
