//! `chain_entries` with short bounds: each walk's hop bound, the scope test of
//! the head's walk, and the request's row total.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use kernel::{DecisionSpec, Envelope, KernelError, KernelStore};

use super::{Bounds, ChainEntry, chain_entries};
use crate::kernel_route_fixtures::{
    DOMAIN, decision_spec_in_domain, ensure_domain, ensure_route_scope, intent,
};
use crate::kernel_routes::ProjectBinding;
use crate::kernel_routes::project::ScopeFilter;

const PLENTY: usize = 1 << 20;

/// A store holding the scopes of two projects, `a` and `b`.
struct Fixture {
    _dir: tempfile::TempDir,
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
            _dir: dir,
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
        let ids: Vec<String> = ids.iter().map(|id| (*id).to_string()).collect();
        let mut filter = ScopeFilter::new(&ProjectBinding::new(Path::new(&self.project_a)));
        let deadline = Instant::now() + Duration::from_secs(5);
        let bounds = Bounds { max_hops, rows };
        self.store
            .preview(deadline, |preview| {
                chain_entries(preview, &mut filter, &ids, bounds)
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
#[test]
fn the_heads_backward_walk_tests_each_member_it_steps_onto() {
    let fixture = Fixture::new();
    fixture.insert("p", 1, &fixture.scope_b);
    fixture.correct("p", "s", 2, &fixture.scope_a);
    fixture.insert("f", 1, &fixture.scope_a);
    fixture.correct("f", "s", 2, &fixture.scope_a);
    assert_eq!(
        fixture.lookup(&["f", "s", "p"], 4, PLENTY),
        [ChainEntry::Absent, ChainEntry::Absent, ChainEntry::Absent]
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
    fixture.insert("x", 1, &fixture.scope_b);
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
