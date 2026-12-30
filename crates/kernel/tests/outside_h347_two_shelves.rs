//! Seat h347's measurement, kept on its own branch and in no tree that a ticket lands: what one matching walk
//! (`KernelStore::matching_decisions_within_budget`) costs a reader of one workspace as the rows of other workspaces
//! in the same store grow, for three readers: one that names no principal, one whose principal holds no record of its
//! own, and one whose principal holds records of its own, which the walk reads beside the workspace's.
//!
//! Run it as `H347_OTHERS=100000 cargo test --release --locked -p kernel --test outside_h347_two_shelves -- --ignored
//! --nocapture`. It prints one line a reader and a size; it asserts only that the three readers are handed the
//! decisions they may read.

#![cfg(feature = "test-support")]

use std::time::Instant;

use kernel::applicability::EvalBudget;
use kernel::{
    CommitIntent, DecisionPayload, DecisionSpec, Dimension, DomainSpec, KernelStore, ProjectScope,
    ScopeListSlot, ScopeSpec, ScopeTermFilter, ScopeTermSpec, Sensitivity, WalkBounds,
};

const DOMAIN: &str = "memory";
/// The workspace under measurement, and the `entity` terms of its two principals.
const WORKSPACE: &str = "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd";
const OWNER_TERM: &str =
    "principal:1111111111111111111111111111111111111111111111111111111111111111";
const PLAIN_TERM: &str =
    "principal:2222222222222222222222222222222222222222222222222222222222222222";

fn env(name: &str, default: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

fn intent(key: String) -> CommitIntent {
    CommitIntent {
        producer: "h347".to_string(),
        operation_key: key,
        request_digest: "0".repeat(64),
        actor: "h347".to_string(),
        cause: "measurement".to_string(),
    }
}

fn scope(scope_id: &str, project: &str, entity: Option<&str>) -> ScopeSpec {
    let term = |dimension: &str, value: &str| ScopeTermSpec {
        dimension: dimension.to_string(),
        operator: "exact".to_string(),
        exact_value: Some(value.to_string()),
        ..ScopeTermSpec::default()
    };
    let mut terms = vec![term("project", project)];
    terms.extend(entity.map(|value| term("entity", value)));
    ScopeSpec {
        scope_id: scope_id.to_string(),
        object_id: scope_id.to_string(),
        domain_id: DOMAIN.to_string(),
        source_kind: "kernel_route".to_string(),
        source_id: scope_id.to_string(),
        source_revision: 1,
        sensitivity: Sensitivity::Normal,
        terms,
    }
}

fn decision(id: &str, scope_id: &str, summary: String) -> DecisionSpec {
    DecisionSpec {
        decision_id: format!("dec_{id}"),
        object_id: format!("mem_{id}"),
        domain_id: DOMAIN.to_string(),
        proposition_id: None,
        scope_id: Some(scope_id.to_string()),
        anchor_id: None,
        evidence_id: None,
        decision_kind: "FACT".to_string(),
        payload: DecisionPayload {
            summary,
            rationale: String::new(),
        },
        source_kind: "assistant".to_string(),
        source_id: "eidnara_memory".to_string(),
        source_revision: 1,
        sensitivity: Sensitivity::Normal,
    }
}

/// About 200 bytes of text that holds `word` once.
fn text(word: &str, n: usize) -> String {
    format!(
        "{word} record {n}: the build runs its checks before a push, the notes of the week stand in the tracker, \
         and the release is cut from the default branch once the required jobs have passed on its head commit"
    )
}

fn workspace_scope() -> String {
    format!("project:{WORKSPACE}")
}

/// A store of `others` decisions spread over `scopes` other workspaces, `shared` decisions of the workspace and `own`
/// of its owner principal, written in commits of `batch` decisions with the workspace's and the owner's spread evenly
/// among the others'.
fn build(
    root: &std::path::Path,
    others: usize,
    scopes: usize,
    shared: usize,
    own: usize,
    batch: usize,
) -> KernelStore {
    let store = KernelStore::open(root).unwrap();
    let other_scope = |n: usize| format!("project:{:064x}", n + 1);
    store
        .commit(intent("domain".to_string()), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: DOMAIN.to_string(),
                object_id: "domain-memory".to_string(),
                name: "memory".to_string(),
                source_kind: "kernel_route".to_string(),
                source_id: DOMAIN.to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            // The workspace's scope stands once a shared record was written, and each owner's once it wrote one.
            if shared > 0 {
                envelope.insert_scope(scope(&workspace_scope(), WORKSPACE, None))?;
            }
            for owner in 0..if own > 0 { owners() } else { 0 } {
                envelope.insert_scope(scope(
                    &owner_scope_of(owner),
                    WORKSPACE,
                    Some(&owner_term(owner)),
                ))?;
            }
            Ok(String::new())
        })
        .unwrap();
    for chunk in (0..scopes).collect::<Vec<_>>().chunks(200) {
        store
            .commit(intent(format!("scopes-{}", chunk[0])), |envelope| {
                for n in chunk {
                    let id = other_scope(*n);
                    envelope.insert_scope(scope(&id, &id["project:".len()..], None))?;
                }
                Ok(String::new())
            })
            .unwrap();
    }
    // The rows in the order written: the workspace's rows stand at even distances among the others', and the owner's
    // at even distances among the workspace's.
    let total = others + shared + own;
    let special = shared + own;
    let stride = others.checked_div(special).unwrap_or(0);
    let mut kinds: Vec<u8> = Vec::with_capacity(total);
    let mut owned = 0;
    for k in 0..special {
        kinds.extend(std::iter::repeat_n(b'o', stride));
        let is_own = owned < own && k >= (owned * special + special / 2) / own.max(1);
        owned += usize::from(is_own);
        kinds.push(if is_own { b'p' } else { b's' });
    }
    kinds.extend(std::iter::repeat_n(b'o', total - kinds.len()));
    let mut written = (0usize, 0usize, 0usize);
    let mut pending: Vec<DecisionSpec> = Vec::new();
    for (n, kind) in kinds.iter().enumerate() {
        let spec = match kind {
            b'p' => {
                written.2 += 1;
                decision(
                    &format!("own{n:09}"),
                    &owner_scope_of((written.2 - 1) % owners()),
                    text("needle", n),
                )
            }
            b's' => {
                written.1 += 1;
                decision(
                    &format!("shared{n:09}"),
                    &workspace_scope(),
                    text("needle", n),
                )
            }
            _ => {
                written.0 += 1;
                let scope_id = other_scope(written.0 % scopes.max(1));
                decision(&format!("other{n:09}"), &scope_id, text("needle", n))
            }
        };
        pending.push(spec);
        if pending.len() == batch || n + 1 == total {
            let rows = std::mem::take(&mut pending);
            store
                .commit(intent(format!("rows-{n}")), |envelope| {
                    for row in rows {
                        envelope.insert_decision(row)?;
                    }
                    Ok(String::new())
                })
                .unwrap();
        }
    }
    assert_eq!(written, (others, shared, own));
    store
}

/// One walk of the whole of what `reader` may read at the tip, page by page as the daemon asks: the candidates, the
/// pages and whether each page read by its scopes.
fn walk(store: &KernelStore, reader: &ProjectScope) -> (usize, usize, bool) {
    let tip = store.tip().unwrap();
    let lists = ScopeListSlot::default();
    let mut after: Option<(i64, String)> = None;
    let (mut candidates, mut pages, mut by_scope) = (0, 0, true);
    loop {
        let mut keeps =
            |_: &str, payload: &[u8]| memchr::memmem::find(payload, b"needle").is_some();
        let found = store
            .matching_decisions_within_budget(
                tip,
                after
                    .as_ref()
                    .map(|(created_commit_seq, object_id)| kernel::ServingPosition {
                        created_commit_seq: *created_commit_seq,
                        object_id,
                    }),
                ScopeTermFilter {
                    dimension: Dimension::Project,
                    value: WORKSPACE,
                },
                reader,
                Some(&workspace_scope()),
                &lists,
                WalkBounds {
                    decisions: 8_192,
                    payload_bytes: 64 * 1024 * 1024,
                    largest_payload: 16 * 1024 * 1024,
                },
                &mut keeps,
                &EvalBudget::unbounded(),
            )
            .unwrap();
        candidates += found.candidates.len();
        pages += 1;
        by_scope &= found.by_scope;
        match found.cut {
            Some(commit) => after = Some((commit, String::new())),
            None => return (candidates, pages, by_scope),
        }
    }
}

#[test]
#[ignore = "a measurement: run it by name with --ignored --nocapture"]
fn what_a_walk_costs_each_reader_as_the_other_workspaces_grow() {
    let others = env("H347_OTHERS", 10_000);
    let scopes = env("H347_SCOPES", 100);
    let shared = env("H347_SHARED", 200);
    let own = env("H347_OWN", 1);
    let batch = env("H347_BATCH", 1);
    let reps = env("H347_REPS", 15);
    // A store kept under `H347_ROOT` is built once and read by each later run, so two builds read the same rows.
    let kept = std::env::var_os("H347_ROOT").map(std::path::PathBuf::from);
    let scratch = tempfile::tempdir().unwrap();
    let root = kept.as_deref().unwrap_or(scratch.path());
    let began = Instant::now();
    let store = if root.join("h347-built").exists() {
        KernelStore::open(root).unwrap()
    } else {
        std::fs::create_dir_all(root).unwrap();
        let store = build(root, others, scopes, shared, own, batch);
        std::fs::write(root.join("h347-built"), b"").unwrap();
        store
    };
    let built = began.elapsed();
    let workspace = || ProjectScope::new(WORKSPACE).unwrap();
    let readers = [
        ("no-principal", workspace(), shared),
        (
            "principal-without-own",
            workspace().with_entity(PLAIN_TERM),
            shared,
        ),
        (
            "principal-with-own",
            workspace().with_entity(OWNER_TERM),
            shared + own.div_ceil(owners()),
        ),
    ];
    println!(
        "H347 store others={others} scopes={scopes} shared={shared} own={own} batch={batch} tip={} built_ms={}",
        store.tip().unwrap(),
        built.as_millis()
    );
    for (name, reader, expected) in &readers {
        let mut micros: Vec<u128> = Vec::new();
        let mut shape = (0, 0, false);
        for _ in 0..reps {
            let began = Instant::now();
            shape = walk(&store, reader);
            micros.push(began.elapsed().as_micros());
        }
        assert_eq!(
            shape.0, *expected,
            "{name} is handed the decisions it may read"
        );
        micros.sort_unstable();
        println!(
            "H347 walk reader={name} others={others} candidates={} pages={} by_scope={} reps={reps} \
             min_us={} median_us={} max_us={}",
            shape.0,
            shape.1,
            shape.2,
            micros[0],
            micros[micros.len() / 2],
            micros[micros.len() - 1]
        );
    }
}

/// The principals of the workspace that hold records of their own, `H347_OWNERS` of them: the first is the reader
/// `principal-with-own`, and the records are dealt to them in turn.
fn owners() -> usize {
    env("H347_OWNERS", 1).max(1)
}

fn owner_term(owner: usize) -> String {
    if owner == 0 {
        OWNER_TERM.to_string()
    } else {
        format!("principal:{owner:064x}")
    }
}

fn owner_scope_of(owner: usize) -> String {
    format!("project:{WORKSPACE}:{}", owner_term(owner))
}
