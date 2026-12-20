//! `chain_entries` with short bounds: each walk's hop bound, the scope test of
//! the head's walk, and the request's row total; and the caution's mapping.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use kernel::{DecisionSpec, Disposition, Envelope, KernelError, KernelStore, SurfaceVisibility};

use super::{Bounds, Caution, ChainEntry, caution, chain_entries};
use crate::kernel_route_fixtures::{
    DOMAIN, decision_spec_in_domain, ensure_domain, ensure_route_scope, intent,
};
use crate::kernel_routes::ProjectBinding;

const PLENTY: usize = 1 << 20;

/// A store holding the scopes of two projects, `a` and `b`.
struct Fixture {
    dir: tempfile::TempDir,
    store: KernelStore,
    project_a: PathBuf,
    scope_a: String,
    scope_b: String,
}

fn spec(object_id: &str, revision: i64, scope_id: &str) -> DecisionSpec {
    let mut spec = decision_spec_in_domain(object_id, scope_id, DOMAIN, "memory", object_id);
    spec.source_id = "lineage".to_string();
    spec.source_revision = revision;
    spec
}

fn resolved(first_id: &str, head_id: &str, head_first_id: &str, revision: i64) -> ChainEntry {
    ChainEntry::Resolved {
        first_id: first_id.to_string(),
        head_id: head_id.to_string(),
        head_first_id: head_first_id.to_string(),
        head_revision: revision,
        head_live: true,
        caution: None,
    }
}

impl Fixture {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let project_a = dir.path().join("a");
        let project_b = dir.path().join("b");
        std::fs::create_dir_all(&project_a).unwrap();
        std::fs::create_dir_all(&project_b).unwrap();
        let store = KernelStore::open(dir.path().join("kernel")).unwrap();
        let mut scopes = (String::new(), String::new());
        store
            .commit(intent("scopes"), |envelope| {
                ensure_domain(envelope, DOMAIN)?;
                scopes.0 = ensure_route_scope(envelope, &project_a)?.1;
                scopes.1 = ensure_route_scope(envelope, &project_b)?.1;
                Ok(String::new())
            })
            .unwrap();
        Self {
            dir,
            store,
            project_a,
            scope_a: scopes.0,
            scope_b: scopes.1,
        }
    }

    fn write(&self, key: &str, work: impl FnOnce(&mut Envelope<'_>) -> Result<(), KernelError>) {
        self.store
            .commit(intent(key), |envelope| {
                work(envelope)?;
                Ok(String::new())
            })
            .unwrap();
    }

    fn insert(&self, object_id: &str, revision: i64, scope_id: &str) {
        self.write(object_id, |envelope| {
            envelope.insert_decision(spec(object_id, revision, scope_id))?;
            Ok(())
        });
    }

    /// Supersedes `replaced` with `object_id`, a fold when `object_id` is live.
    fn correct(&self, replaced: &str, object_id: &str, revision: i64, scope_id: &str) {
        self.write(&format!("{replaced}->{object_id}"), |envelope| {
            envelope.correct_decision(replaced, spec(object_id, revision, scope_id))?;
            Ok(())
        });
    }

    /// The entries project `a`'s route would answer under `max_hops` and `rows`.
    fn lookup(&self, ids: &[&str], max_hops: usize, rows: usize) -> Vec<ChainEntry> {
        self.lookup_within(
            ids,
            Bounds {
                max_hops,
                rows,
                reply_bytes: PLENTY,
            },
        )
    }

    fn lookup_within(&self, ids: &[&str], bounds: Bounds) -> Vec<ChainEntry> {
        let ids: Vec<String> = ids.iter().map(|id| (*id).to_string()).collect();
        let project = ProjectBinding::new(Path::new(&self.project_a));
        let deadline = Instant::now() + Duration::from_secs(5);
        self.store
            .preview(deadline, |preview| {
                chain_entries(preview, &project, &ids, bounds)
            })
            .unwrap()
            .1
    }
}

/// The chain `c0 -> c1 -> c2 -> c3`, at revisions 1 to 4.
fn three_links(fixture: &Fixture) {
    let scope = &fixture.scope_a;
    fixture.insert("c0", 1, scope);
    fixture.correct("c0", "c1", 2, scope);
    fixture.correct("c1", "c2", 3, scope);
    fixture.correct("c2", "c3", 4, scope);
}

/// Three links resolve under a bound of three and stop under two, for the
/// named id's backward walk alone (`c3`, its own head) and for the head's
/// backward walk alone (`c2`: one hop forward, two back, three from the head).
#[test]
fn each_backward_walk_resolves_at_its_hop_bound_and_stops_one_hop_past_it() {
    let fixture = Fixture::new();
    three_links(&fixture);
    let entry = resolved("c0", "c3", "c0", 4);
    assert_eq!(
        fixture.lookup(&["c3", "c2"], 3, PLENTY),
        [entry.clone(), entry]
    );
    assert_eq!(
        fixture.lookup(&["c3", "c2"], 2, PLENTY),
        [ChainEntry::Unresolved, ChainEntry::Unresolved]
    );
}

/// `c0` walks three hops forward to `s`, a survivor written on its own, whose
/// first id is itself: the forward walk alone meets the bound.
#[test]
fn the_forward_walk_resolves_at_its_hop_bound_and_stops_one_hop_past_it() {
    let fixture = Fixture::new();
    let scope = &fixture.scope_a;
    fixture.insert("c0", 1, scope);
    fixture.correct("c0", "c1", 2, scope);
    fixture.correct("c1", "c2", 3, scope);
    fixture.insert("s", 9, scope);
    fixture.correct("c2", "s", 9, scope);
    assert_eq!(
        fixture.lookup(&["c0", "s"], 3, PLENTY),
        [resolved("c0", "s", "s", 9), resolved("s", "s", "s", 9)]
    );
    assert_eq!(
        fixture.lookup(&["c0", "s"], 2, PLENTY),
        [ChainEntry::Unresolved, resolved("s", "s", "s", 9)]
    );
}

/// A survivor whose one creating predecessor belongs to another project
/// answers `absent`, also for an id folded into it later, whose own walks
/// stay in the project: the head's backward walk tests what it steps onto.
/// A survivor `t` created from one predecessor of each project answers
/// `absent` too: the head's backward walk reaches an out-of-project
/// predecessor. Lookup still resolves `r` after the five `absent` entries.
#[test]
fn the_heads_backward_walk_tests_each_member_it_steps_onto() {
    let fixture = Fixture::new();
    fixture.insert("p", 1, &fixture.scope_b);
    fixture.correct("p", "s", 2, &fixture.scope_a);
    fixture.insert("f", 1, &fixture.scope_a);
    fixture.correct("f", "s", 2, &fixture.scope_a);
    fixture.insert("m", 1, &fixture.scope_a);
    fixture.insert("q", 1, &fixture.scope_b);
    fixture.write("merge", |envelope| {
        envelope.correct_decision("m", spec("t", 2, &fixture.scope_a))?;
        envelope.correct_decision("q", spec("t", 2, &fixture.scope_a))?;
        Ok(())
    });
    fixture.insert("r", 1, &fixture.scope_a);
    assert_eq!(
        fixture.lookup(&["f", "s", "p", "t", "m", "r"], 4, PLENTY),
        [
            ChainEntry::Absent,
            ChainEntry::Absent,
            ChainEntry::Absent,
            ChainEntry::Absent,
            ChainEntry::Absent,
            resolved("r", "r", "r", 1)
        ]
    );
}

/// Lookup returns `absent` for the named id when its walk reaches an
/// out-of-project member two hops away: forward from `z0`, backward from
/// `y2`.
#[test]
fn a_member_outside_the_project_past_the_first_hop_answers_absent() {
    let fixture = Fixture::new();
    let (a, b) = (&fixture.scope_a, &fixture.scope_b);
    fixture.insert("z0", 1, a);
    fixture.correct("z0", "z1", 2, a);
    fixture.correct("z1", "z2", 3, b);
    fixture.insert("y0", 1, b);
    fixture.correct("y0", "y1", 2, a);
    fixture.correct("y1", "y2", 3, a);
    assert_eq!(
        fixture.lookup(&["z0", "y2"], 4, PLENTY),
        [ChainEntry::Absent, ChainEntry::Absent]
    );
}

/// A fold into a survivor written on its own leaves the survivor its own
/// first id, and the folded row's link is read, and counted, on each backward
/// step from the survivor.
#[test]
fn a_fold_into_a_plain_survivor_keeps_its_first_id_and_counts_its_row() {
    let fixture = Fixture::new();
    let scope = &fixture.scope_a;
    fixture.insert("t", 2, scope);
    assert_eq!(fixture.lookup(&["t"], 4, 0), [resolved("t", "t", "t", 2)]);
    fixture.insert("g", 1, scope);
    fixture.correct("g", "t", 2, scope);
    assert_eq!(
        fixture.lookup(&["t", "g"], 4, PLENTY),
        [resolved("t", "t", "t", 2), resolved("g", "t", "t", 2)]
    );
    assert_eq!(fixture.lookup(&["t"], 4, 1), [resolved("t", "t", "t", 2)]);
    assert_eq!(fixture.lookup(&["t"], 4, 0), [ChainEntry::Unresolved]);
    // A total spent inside the backward read holds for the rest of the
    // request, also for `s`, whose walks read no row.
    fixture.insert("s", 1, scope);
    assert_eq!(
        fixture.lookup(&["t", "s"], 4, 1),
        [resolved("t", "t", "t", 2), resolved("s", "s", "s", 1)]
    );
    assert_eq!(
        fixture.lookup(&["t", "s"], 4, 0),
        [ChainEntry::Unresolved, ChainEntry::Unresolved]
    );
}

/// `c0` of `c0 -> c1 -> c2` reads six rows: two forward loads, none back
/// from `c0`, and from `c2` back a link row and a load for each of two hops.
/// Past the total each later id of the project answers `unresolved`, also `s`,
/// whose walks read no row, and a foreign or unwritten id still answers
/// `absent`. At the total, `s` still resolves.
#[test]
fn past_the_row_total_each_remaining_id_of_the_project_is_unresolved() {
    let fixture = Fixture::new();
    let scope = &fixture.scope_a;
    fixture.insert("c0", 1, scope);
    fixture.correct("c0", "c1", 2, scope);
    fixture.correct("c1", "c2", 3, scope);
    fixture.insert("s", 1, scope);
    fixture.insert("x0", 1, &fixture.scope_b);
    fixture.correct("x0", "x", 2, &fixture.scope_b);
    let entry = resolved("c0", "c2", "c0", 3);
    let single = resolved("s", "s", "s", 1);
    let ids = ["c0", "x", "never", "c0", "s"];
    assert_eq!(
        fixture.lookup(&ids, 4, 12),
        [
            entry.clone(),
            ChainEntry::Absent,
            ChainEntry::Absent,
            entry.clone(),
            single
        ]
    );
    assert_eq!(
        fixture.lookup(&ids, 4, 6),
        [
            entry,
            ChainEntry::Absent,
            ChainEntry::Absent,
            ChainEntry::Unresolved,
            ChainEntry::Unresolved
        ]
    );
    assert_eq!(
        fixture.lookup(&ids, 4, 5),
        [
            ChainEntry::Unresolved,
            ChainEntry::Absent,
            ChainEntry::Absent,
            ChainEntry::Unresolved,
            ChainEntry::Unresolved
        ]
    );
}

/// `S_ENTRY.len()` is the exact byte budget for one resolved `s` entry.
const S_ENTRY: &str = r#"{"state":"resolved","first_id":"s","head_id":"s","head_first_id":"s","head_revision":1,"head_live":true}"#;

/// An entry that exceeds the remaining byte budget and all later project ids
/// return `unresolved`. An unwritten id before the cutoff returns `absent`.
#[test]
fn past_the_reply_byte_cap_each_remaining_id_of_the_project_is_unresolved() {
    let fixture = Fixture::new();
    let long = "l".repeat(200);
    fixture.insert("s", 1, &fixture.scope_a);
    fixture.insert(&long, 1, &fixture.scope_a);
    let bounds = |reply_bytes| Bounds {
        max_hops: 4,
        rows: PLENTY,
        reply_bytes,
    };
    let single = resolved("s", "s", "s", 1);
    let ids = ["s", "never", "s", long.as_str(), "s"];
    assert_eq!(
        fixture.lookup_within(&ids, bounds(2 * S_ENTRY.len())),
        [
            single.clone(),
            ChainEntry::Absent,
            single.clone(),
            ChainEntry::Unresolved,
            ChainEntry::Unresolved
        ]
    );
    assert_eq!(
        fixture.lookup_within(&ids, bounds(2 * S_ENTRY.len() - 1)),
        [
            single,
            ChainEntry::Absent,
            ChainEntry::Unresolved,
            ChainEntry::Unresolved,
            ChainEntry::Unresolved
        ]
    );
    assert_eq!(
        fixture.lookup_within(&[long.as_str(), "s"], bounds(S_ENTRY.len() + 10)),
        [ChainEntry::Unresolved, ChainEntry::Unresolved]
    );
}

/// The caution for each surface verdict and each own disposition, the table
/// worked by hand from the ticket's mapping: a head served with a label is
/// `disputed` where it is disputed, `outdated` where it is stale and
/// `inferred` otherwise, also with no own admission; a head served with no
/// label, or hidden, has none. It reaches the cells no route builds, such as a
/// labeled head that is superseded or a hidden one that is disputed.
#[test]
fn the_caution_follows_the_surface_verdict_then_the_own_disposition() {
    let labeled = [
        ("active", Some(Caution::Inferred)),
        ("stale", Some(Caution::Outdated)),
        ("disputed", Some(Caution::Disputed)),
        ("superseded", Some(Caution::Inferred)),
        ("rejected", Some(Caution::Inferred)),
        ("contradicted", Some(Caution::Inferred)),
        ("quarantined", Some(Caution::Inferred)),
    ];
    assert_eq!(
        labeled.len(),
        Disposition::ALL.len(),
        "one row per disposition"
    );
    for &disposition in Disposition::ALL {
        let word = disposition.as_str();
        let (_, expected) = labeled
            .iter()
            .find(|(row, _)| *row == word)
            .unwrap_or_else(|| panic!("the table has no row for {word}"));
        assert_eq!(
            caution(SurfaceVisibility::Labeled, Some(disposition)),
            *expected,
            "labeled, {word}"
        );
        for served in [SurfaceVisibility::Visible, SurfaceVisibility::Hidden] {
            assert_eq!(
                caution(served, Some(disposition)),
                None,
                "{served:?}, {word}"
            );
        }
    }
    assert_eq!(
        caution(SurfaceVisibility::Labeled, None),
        Some(Caution::Inferred)
    );
    assert_eq!(caution(SurfaceVisibility::Visible, None), None);
    assert_eq!(caution(SurfaceVisibility::Hidden, None), None);
    assert_eq!(SurfaceVisibility::ALL.len(), 3);
    let words: Vec<String> = [Caution::Inferred, Caution::Outdated, Caution::Disputed]
        .iter()
        .map(|word| serde_json::to_string(word).unwrap())
        .collect();
    assert_eq!(words, [r#""inferred""#, r#""outdated""#, r#""disputed""#]);
}

/// The flagged head's rows are a copy of the rows of `s`, so its id is the one
/// difference between the two heads.
#[test]
fn a_head_whose_id_the_redactor_flags_is_disputed() {
    let fixture = Fixture::new();
    fixture.insert("s", 1, &fixture.scope_a);
    let flagged = "AKIAQ7RSTUVWXYZ23456";
    let db = rusqlite::Connection::open(fixture.dir.path().join("kernel").join("kernel.sqlite"))
        .unwrap();
    db.execute(
        "INSERT INTO object_registry(object_id,object_kind,domain_id,source_kind,source_id,
                source_revision,created_commit_seq,invalidated_commit_seq,superseded_by,
                sensitivity_class)
         SELECT ?1,object_kind,domain_id,source_kind,source_id,source_revision,
                created_commit_seq,invalidated_commit_seq,superseded_by,sensitivity_class
         FROM object_registry WHERE object_id='s'",
        [flagged],
    )
    .unwrap();
    db.execute(
        "INSERT INTO decisions(decision_id,object_id,proposition_id,scope_id,anchor_id,
                evidence_id,decision_kind,decision_payload,created_commit_seq,
                invalidated_commit_seq,superseded_by,sensitivity_class)
         SELECT ?1,?1,proposition_id,scope_id,anchor_id,evidence_id,decision_kind,
                decision_payload,created_commit_seq,invalidated_commit_seq,superseded_by,
                sensitivity_class
         FROM decisions WHERE object_id='s'",
        [flagged],
    )
    .unwrap();
    let disputed = ChainEntry::Resolved {
        first_id: flagged.to_string(),
        head_id: flagged.to_string(),
        head_first_id: flagged.to_string(),
        head_revision: 1,
        head_live: true,
        caution: Some(Caution::Disputed),
    };
    assert_eq!(
        fixture.lookup(&["s", flagged], 4, PLENTY),
        [resolved("s", "s", "s", 1), disputed]
    );
}
