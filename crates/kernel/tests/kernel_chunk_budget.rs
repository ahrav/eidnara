#![cfg(feature = "test-support")]
//! What a chunk of the page read holds against its budget.
//!
//! `KernelStore::visible_chunk_as_of_in_scope` takes a budget so that a page read holds no more row text than its
//! caller can serve: the route `kernel.read` passes its 8 MiB of encoded rows and says that materializing every
//! decision of a project "would allocate gigabytes for rows the serialization budget can never carry". A decision's
//! kind is read beside each payload the chunk holds, and the ids and the lineage are read for every row; the store
//! takes a kind of 512 KiB as it takes a summary of 512 KiB, so a chunk that counted the payload alone would hold
//! every decision's kind. A decision's lineage is bounded at the commit (8 KiB), so the kind is the field these
//! tests weigh.

use kernel::{
    AdmissionEvent, AdmissionRequest, CommitIntent, DecisionPayload, DecisionSpec, Dimension,
    DomainSpec, EventKind, KernelStore, ScopeSpec, ScopeTermFilter, ScopeTermSpec, Sensitivity,
    SourceClass, Surface, TaintClass, VisibleChunk,
};

/// The rows and the budget of row text the route `kernel.read` asks of a page's first chunk
/// (`MAX_READ_ROWS + 1` and `MAX_READ_ROW_BYTES` in `crates/daemon/src/kernel_routes/read.rs`).
const PAGE_ROWS: usize = 8193;
const PAGE_BUDGET: u64 = 8 * 1024 * 1024;

/// The store's bound on one decision text field, and the portable contract's bound on a category.
const FIELD_BYTES: usize = 512 * 1024;

fn intent(key: &str) -> CommitIntent {
    CommitIntent {
        producer: "kernel-chunk-budget-test".to_string(),
        operation_key: key.to_string(),
        request_digest: "1".repeat(64),
        actor: "test".to_string(),
        cause: "proof".to_string(),
    }
}

/// A store with one project scope and `rows` decisions of that scope, `per_commit` to a commit, with `kind` as
/// its decision kind, its object id, a space and `summary` as its summary, and its object id and `-lineage-é` as
/// its `source_id`.
fn store_of(
    rows: usize,
    per_commit: usize,
    kind: &str,
    summary: &str,
) -> (tempfile::TempDir, KernelStore) {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    store
        .commit(intent("setup"), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "fixture-domain".to_string(),
                object_id: "domain-object".to_string(),
                name: "fixture".to_string(),
                source_kind: "fixture".to_string(),
                source_id: "domain".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            envelope.insert_scope(ScopeSpec {
                scope_id: "one".to_string(),
                object_id: "scope-object-one".to_string(),
                domain_id: "fixture-domain".to_string(),
                source_kind: "fixture".to_string(),
                source_id: "scope-one".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
                terms: vec![ScopeTermSpec {
                    dimension: "project".to_string(),
                    operator: "exact".to_string(),
                    exact_value: Some("one".to_string()),
                    ..ScopeTermSpec::default()
                }],
            })?;
            Ok(String::new())
        })
        .unwrap();
    for first in (0..rows).step_by(per_commit) {
        store
            .commit(intent(&format!("d-{first:04}")), |envelope| {
                for index in first..rows.min(first + per_commit) {
                    let object = format!("d-{index:04}");
                    envelope.insert_decision(DecisionSpec {
                        decision_id: format!("decision-{object}"),
                        object_id: object.clone(),
                        domain_id: "fixture-domain".to_string(),
                        proposition_id: None,
                        scope_id: Some("one".to_string()),
                        anchor_id: None,
                        evidence_id: None,
                        decision_kind: kind.to_string(),
                        payload: DecisionPayload {
                            summary: format!("{object} {summary}"),
                            rationale: String::new(),
                        },
                        source_kind: "fixture".to_string(),
                        source_id: format!("{object}-lineage-é"),
                        source_revision: 1,
                        sensitivity: Sensitivity::Normal,
                    })?;
                    envelope.record_admission(AdmissionRequest {
                        candidate_id: None,
                        subject_object_id: Some(object.clone()),
                        source_class: Some(SourceClass::TrustedLocalCode),
                        taint_class: Some(TaintClass::CurrentCode),
                        event: AdmissionEvent {
                            kind: EventKind::Other,
                            trigger_object_id: None,
                            approval_object_id: None,
                            evidence_id: None,
                            reason: "fixture".to_string(),
                        },
                    })?;
                }
                Ok(String::new())
            })
            .unwrap();
    }
    (directory, store)
}

/// The first chunk of the project's page as the route `kernel.read` asks for it.
fn first_chunk(store: &KernelStore) -> VisibleChunk {
    store
        .visible_chunk_as_of_in_scope(
            Surface::ExplicitSearch,
            store.tip().unwrap(),
            None,
            PAGE_ROWS,
            PAGE_BUDGET,
            Some(ScopeTermFilter {
                dimension: Dimension::Project,
                value: "one",
            }),
            None,
            None,
        )
        .unwrap()
}

/// The rows of a chunk, and the bytes of row text it holds: each row's ids, source kind and lineage, and each held
/// decision's kind and stored payload.
fn held(chunk: &VisibleChunk) -> (usize, usize) {
    let bytes = chunk
        .rows
        .iter()
        .map(|entry| {
            let object = &entry.row.object;
            let decision = entry
                .decision
                .as_ref()
                .and_then(|held| held.content.as_ref());
            object.object_id.len()
                + object.domain_id.len()
                + object.source_kind.len()
                + object.source_id.len()
                + decision.map_or(0, |content| {
                    content.decision_kind.len() + content.stored_payload.len()
                })
        })
        .sum();
    (chunk.rows.len(), bytes)
}

/// The control: where the weight of each decision is its payload, the chunk ends at the commit that passes its
/// budget, and holds no more row text than the budget and that one commit's row.
#[test]
fn a_chunk_of_heavy_payloads_holds_its_budget_and_one_commit() {
    // A payload under the page statement's inline bound of 64 KiB, which the chunk therefore holds.
    let summary = "s".repeat(60 * 1024);
    let rows = 3 * PAGE_BUDGET as usize / summary.len();
    let (_directory, store) = store_of(rows, 1, "architecture", &summary);
    let (served, bytes) = held(&first_chunk(&store));
    assert!(
        served < rows,
        "the chunk ends at its budget: {served} of {rows} rows"
    );
    // Each row holds 60 KiB of summary and under 256 bytes beside it, so the chunk reads on to its budget.
    assert!(
        served >= PAGE_BUDGET as usize / (summary.len() + 256),
        "{served} rows"
    );
    assert!(
        bytes <= PAGE_BUDGET as usize + 64 * 1024,
        "the chunk holds {bytes} bytes of row text under a budget of {PAGE_BUDGET}"
    );
}

/// The same weight in each decision's kind, a field the store bounds at 512 KiB as it bounds a summary: the chunk
/// holds no more row text than its budget and the one commit that passes it. A chunk that counts the payload
/// alone holds every decision's kind, three times the budget here, and more as the project grows, up to the chunk's row count.
#[test]
fn a_chunk_of_heavy_kinds_holds_its_budget_and_one_commit() {
    let kind = "k".repeat(FIELD_BYTES);
    let rows = 3 * PAGE_BUDGET as usize / FIELD_BYTES;
    let (_directory, store) = store_of(rows, 1, &kind, "light");
    let (served, bytes) = held(&first_chunk(&store));
    assert!(
        bytes <= PAGE_BUDGET as usize + FIELD_BYTES + 64 * 1024,
        "the chunk holds {bytes} bytes of row text in {served} rows under a budget of {PAGE_BUDGET}"
    );
    // Each row holds 512 KiB of kind and some 100 bytes beside it, so the 16th row's commit passes the budget and
    // ends the chunk.
    assert_eq!(served, 16);
}

/// The same kinds in one commit, which a chunk reads whole: the chunk serves every row of the commit and holds the
/// kinds and payloads that fit its budget, so the decisions past it are left for the caller to read by id as a
/// heavy payload's are. A chunk that held each decision whose payload fits would hold all 48 kinds, 24 MiB under a
/// budget of 8 MiB, since only a commit's boundary ends it.
#[test]
fn a_commit_of_heavy_kinds_holds_no_more_than_its_budget() {
    // Two bytes a character: a chunk that charged a kind by its characters would hold 31 of these kinds, 15.5 MiB
    // of kind text.
    let kind = "é".repeat(FIELD_BYTES / 2);
    let rows = 3 * PAGE_BUDGET as usize / FIELD_BYTES;
    let (_directory, store) = store_of(rows, rows, &kind, "light");
    let chunk = first_chunk(&store);
    let (served, bytes) = held(&chunk);
    let unheld = chunk
        .rows
        .iter()
        .filter(|entry| entry.decision.as_ref().unwrap().content.is_none())
        .count();
    // Each row's ids, source kind and lineage take under 64 bytes, which the budget does not hold back.
    assert!(
        bytes <= PAGE_BUDGET as usize + rows * 64,
        "the chunk holds {bytes} bytes of row text in {served} rows under a budget of {PAGE_BUDGET}"
    );
    // 15 kinds of 512 KiB and their payloads fit in 8 MiB; the 16th passes it.
    assert_eq!((served, unheld), (rows, rows - 15));
}

/// A row's count is its stored bytes, worked by hand: the object id `d-0000` (6), the kind `decision` (8), the domain
/// `fixture-domain` (14), the source kind `fixture` (7), the lineage `d-0000-lineage-é` (17 bytes in 16 characters),
/// the scope `one` (3), the decision's kind `ééééé` (10 bytes in five characters), and its stored payload
/// `{"summary":"d-0000 ü","rationale":""}` (38 bytes in 37 characters): 103. Each text has a length of its own, so
/// a count that leaves out a text, takes one twice in another's place, or counts characters (96) gives another
/// figure.
#[test]
fn a_rows_count_is_its_stored_bytes() {
    let (_directory, store) = store_of(1, 1, "ééééé", "ü");
    let chunk = first_chunk(&store);
    let counts: Vec<u64> = chunk.rows.iter().map(|entry| entry.text_bytes).collect();
    assert_eq!(counts, [103]);
}

/// The same count where the chunk leaves the payload in its row: the summary of 33 KiB of `ü` takes the stored
/// payload past the page statement's inline bound of 64 KiB, so the kind is counted without being held. The
/// payload is 36 bytes and the summary's 67,584, and the row's other texts the 65 bytes worked above: 67,685, and
/// 67,680 for a count of the kind's characters.
#[test]
fn an_unheld_rows_count_is_its_stored_bytes() {
    let (_directory, store) = store_of(1, 1, "ééééé", &"ü".repeat(33 * 1024));
    let chunk = first_chunk(&store);
    let entry = &chunk.rows[0];
    let held = entry.decision.as_ref().unwrap().content.is_some();
    assert_eq!(
        (chunk.rows.len(), held, entry.text_bytes),
        (1, false, 67_685)
    );
}
