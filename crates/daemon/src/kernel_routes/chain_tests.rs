//! `chain_entries` under bounds the tests choose: each walk's hop bound with
//! short chains, the scope test of the head's walk and of a merge's
//! predecessors, the request's row total and the reply's byte cap with exact
//! counts, the method's promise at bounds scaled down from the route's, the
//! row total as the one bound of a walk, and the caution's mapping; and the
//! walks' memo, held to the plain walk's entries.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use kernel::{
    DecisionSpec, Disposition, Envelope, KernelError, KernelStore, ScopeSpec, ScopeTermSpec,
    Sensitivity, SurfaceVisibility,
};

use super::{Bounds, Caution, ChainEntry, ChainMemo, MEMO_JUMPS, Recall, caution, chain_entries};
use crate::kernel_route_fixtures::{
    DOMAIN, decision_spec_in_domain, ensure_domain, ensure_route_scope, intent,
};
use crate::kernel_routes::ProjectBinding;
use crate::kernel_routes::project::ScopeFilter;

const PLENTY: usize = 1 << 20;

/// A store holding the scopes of two projects, `a` and `b`, and the memo a
/// route would keep for it.
struct Fixture {
    dir: tempfile::TempDir,
    store: KernelStore,
    project_a: PathBuf,
    project_b: PathBuf,
    scope_a: String,
    scope_b: String,
    memo: Mutex<ChainMemo>,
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
            project_b,
            scope_a: scopes.0,
            scope_b: scopes.1,
            memo: Mutex::default(),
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
        self.entries(&self.project_a, ids, bounds, false)
    }

    /// The entries the route of the project at `project` would answer under
    /// `bounds`: with the plain walk, or with the fixture's memo where
    /// `recalling`.
    fn entries(
        &self,
        project: &Path,
        ids: &[&str],
        bounds: Bounds,
        recalling: bool,
    ) -> Vec<ChainEntry> {
        let ids: Vec<String> = ids.iter().map(|id| (*id).to_string()).collect();
        let binding = ProjectBinding::new(project);
        let mut filter = ScopeFilter::new(&binding);
        let deadline = Instant::now() + Duration::from_secs(5);
        self.store
            .preview(deadline, |preview| {
                let incarnation = self.store.incarnation();
                let recall = recalling.then(|| Recall::of(&self.memo, incarnation, &binding));
                chain_entries(preview, &mut filter, &ids, bounds, recall.as_ref())
            })
            .unwrap()
            .1
    }

    /// The entries project `a`'s route would answer with the memo, under
    /// `max_hops` and `rows`.
    fn recalled(&self, ids: &[&str], max_hops: usize, rows: usize) -> Vec<ChainEntry> {
        let bounds = Bounds {
            max_hops,
            rows,
            reply_bytes: PLENTY,
        };
        self.entries(&self.project_a, ids, bounds, true)
    }

    /// How many jumps the memo holds and how many its walks have taken.
    fn held_and_taken(&self) -> (usize, usize) {
        self.memo.lock().unwrap().held_and_taken()
    }

    /// Closes the store and opens it again, as a start of the daemon does;
    /// with `saved`, over the files [`Fixture::saved`] copied. A store
    /// elsewhere stands in while the directory is closed.
    fn reopened(&mut self, saved: Option<&Path>) {
        let root = self.dir.path().join("kernel");
        let elsewhere = tempfile::tempdir().unwrap();
        self.store = KernelStore::open(elsewhere.path().join("kernel")).unwrap();
        if let Some(saved) = saved {
            std::fs::remove_dir_all(&root).unwrap();
            copy_directory(saved, &root);
        }
        self.store = KernelStore::open(&root).unwrap();
    }

    /// A copy of the store's files as they stand, taken while it is closed.
    fn saved(&mut self, name: &str) -> PathBuf {
        let root = self.dir.path().join("kernel");
        let copy = self.dir.path().join(name);
        let elsewhere = tempfile::tempdir().unwrap();
        self.store = KernelStore::open(elsewhere.path().join("kernel")).unwrap();
        copy_directory(&root, &copy);
        self.store = KernelStore::open(&root).unwrap();
        copy
    }

    /// A scope whose rows both projects may see: its `project` term is the set
    /// of the two digests.
    fn scope_of_both(&self) -> String {
        let digest = |project: &Path| ProjectBinding::new(project).digest().to_string();
        let scope_id = "scope-of-both".to_string();
        let spec = ScopeSpec {
            scope_id: scope_id.clone(),
            object_id: scope_id.clone(),
            domain_id: DOMAIN.to_string(),
            source_kind: "fixture".to_string(),
            source_id: scope_id.clone(),
            source_revision: 1,
            sensitivity: Sensitivity::Normal,
            terms: vec![ScopeTermSpec {
                dimension: "project".to_string(),
                operator: "set".to_string(),
                set_values: Some(vec![digest(&self.project_a), digest(&self.project_b)]),
                ..ScopeTermSpec::default()
            }],
        };
        self.write(&scope_id, |envelope| {
            envelope.insert_scope(spec)?;
            Ok(())
        });
        scope_id
    }
}

/// Copies the directory `from` to `to` with each directory's and file's mode,
/// which the store's open checks.
fn copy_directory(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    std::fs::set_permissions(to, std::fs::metadata(from).unwrap().permissions()).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_directory(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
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
/// Survivors `t0` to `t3`, each created from four predecessors of which the
/// one in its own slot is of another project, answer `absent` too, as do
/// their local predecessors: the head's backward walk tests each predecessor,
/// in whatever order the scan returns them. `u`, created from three local
/// predecessors, resolves after the `absent` entries.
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
    for slot in 0..4 {
        let survivor = format!("t{slot}");
        let sources: Vec<String> = (0..4).map(|index| format!("t{slot}s{index}")).collect();
        for (index, source) in sources.iter().enumerate() {
            let scope = if index == slot {
                &fixture.scope_b
            } else {
                &fixture.scope_a
            };
            fixture.insert(source, 1, scope);
        }
        fixture.write(&format!("merge-{slot}"), |envelope| {
            for source in &sources {
                envelope.correct_decision(source, spec(&survivor, 2, &fixture.scope_a))?;
            }
            Ok(())
        });
        let local = &sources[(slot + 1) % 4];
        assert_eq!(
            fixture.lookup(&[&survivor, local], 4, PLENTY),
            [ChainEntry::Absent, ChainEntry::Absent],
            "foreign predecessor in slot {slot}"
        );
    }
    for source in ["u1", "u2", "u3"] {
        fixture.insert(source, 1, &fixture.scope_a);
    }
    fixture.write("local-merge", |envelope| {
        for source in ["u1", "u2", "u3"] {
            envelope.correct_decision(source, spec("u", 2, &fixture.scope_a))?;
        }
        Ok(())
    });
    fixture.insert("r", 1, &fixture.scope_a);
    assert_eq!(
        fixture.lookup(&["t2", "u", "u2"], 4, PLENTY),
        [
            ChainEntry::Absent,
            resolved("u", "u", "u", 2),
            resolved("u2", "u", "u", 2)
        ]
    );
    // `u` reads its three predecessors' links and loads each for its scope
    // test: six rows. With five the last load runs out, and the total's hold
    // leaves `r`, whose walks read no row, `unresolved` too.
    assert_eq!(
        fixture.lookup(&["u", "r"], 4, 6),
        [resolved("u", "u", "u", 2), resolved("r", "r", "r", 1)]
    );
    assert_eq!(
        fixture.lookup(&["u", "r"], 4, 5),
        [ChainEntry::Unresolved, ChainEntry::Unresolved]
    );
}

/// Lookup returns `absent` for the named id when its walk reaches an
/// out-of-project member two hops away: forward from `z0`, backward from
/// `y2`, and on the head's own backward walk from `ya`, folded into `y2`
/// later, whose own backward walk reads no row.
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
    fixture.insert("ya", 1, a);
    fixture.correct("ya", "y2", 3, a);
    assert_eq!(
        fixture.lookup(&["z0", "y2", "ya"], 4, PLENTY),
        [ChainEntry::Absent, ChainEntry::Absent, ChainEntry::Absent]
    );
    // A walk takes no step it has no hop or no row left for, so `z0` never
    // reaches `z2` under a bound of one hop or a total of one row, which
    // the load of `z1` spends.
    assert_eq!(fixture.lookup(&["z0"], 1, PLENTY), [ChainEntry::Unresolved]);
    assert_eq!(fixture.lookup(&["z0"], 4, 1), [ChainEntry::Unresolved]);
    assert_eq!(fixture.lookup(&["z0"], 4, 2), [ChainEntry::Absent]);
}

/// Where two walks of one id would each stop, the first of them decides the
/// entry, in the order forward, the named id's own backward walk, the head's
/// backward walk. `n3` stands three links above `n0` and is corrected into
/// `w` of another project: under a bound of two hops its own backward walk
/// would pass the bound, and the forward walk steps outside first, so it
/// answers `absent`. `v3` stands three links above `v0` and is folded into
/// `t`, made from `tp` of another project: the head's backward walk would
/// step outside, and its own backward walk passes the bound first, so it
/// answers `unresolved`. With four hops each walk of `v3` runs to the head's,
/// which steps outside.
#[test]
fn the_first_walk_that_stops_decides_the_entry() {
    let fixture = Fixture::new();
    let (a, b) = (&fixture.scope_a, &fixture.scope_b);
    fixture.insert("n0", 1, a);
    fixture.correct("n0", "n1", 2, a);
    fixture.correct("n1", "n2", 3, a);
    fixture.correct("n2", "n3", 4, a);
    fixture.correct("n3", "w", 5, b);
    fixture.insert("tp", 1, b);
    fixture.correct("tp", "t", 9, a);
    fixture.insert("v0", 1, a);
    fixture.correct("v0", "v1", 2, a);
    fixture.correct("v1", "v2", 3, a);
    fixture.correct("v2", "v3", 4, a);
    fixture.correct("v3", "t", 9, a);
    assert_eq!(
        fixture.lookup(&["n3", "v3"], 2, PLENTY),
        [ChainEntry::Absent, ChainEntry::Unresolved]
    );
    assert_eq!(
        fixture.lookup(&["n3", "v3"], 4, PLENTY),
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
/// `absent`, also `x0`, whose walk would step onto `x` and spend a row. At the
/// total, `s` still resolves.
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
    let ids = ["c0", "x", "never", "x0", "c0", "s"];
    assert_eq!(
        fixture.lookup(&ids, 4, 12),
        [
            entry.clone(),
            ChainEntry::Absent,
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
            ChainEntry::Absent,
            ChainEntry::Unresolved,
            ChainEntry::Unresolved
        ]
    );
}

/// `S_ENTRY.len()` is the exact byte budget for one resolved `s` entry.
const S_ENTRY: &str = r#"{"state":"resolved","first_id":"s","head_id":"s","head_first_id":"s","head_revision":1,"head_live":true}"#;

/// The resolved entry of the id `e"\` plus a control character, as JSON
/// escapes it: its bytes are the encoded length, not the stored one.
const E_ENTRY: &str = r#"{"state":"resolved","first_id":"e\"\\\u0001","head_id":"e\"\\\u0001","head_first_id":"e\"\\\u0001","head_revision":1,"head_live":true}"#;

/// An entry that exceeds the remaining byte budget and all later project ids
/// return `unresolved`. An unwritten id before the cutoff returns `absent`,
/// and so do an unwritten and a foreign id after it. An id that JSON escapes
/// is charged its escaped length.
#[test]
fn past_the_reply_byte_cap_each_remaining_id_of_the_project_is_unresolved() {
    let fixture = Fixture::new();
    let long = "l".repeat(200);
    fixture.insert("s", 1, &fixture.scope_a);
    fixture.insert(&long, 1, &fixture.scope_a);
    fixture.insert("x", 1, &fixture.scope_b);
    let bounds = |reply_bytes| Bounds {
        max_hops: 4,
        rows: PLENTY,
        reply_bytes,
    };
    let single = resolved("s", "s", "s", 1);
    let ids = ["s", "never", "s", long.as_str(), "s", "x", "gone"];
    assert_eq!(
        fixture.lookup_within(&ids, bounds(2 * S_ENTRY.len())),
        [
            single.clone(),
            ChainEntry::Absent,
            single.clone(),
            ChainEntry::Unresolved,
            ChainEntry::Unresolved,
            ChainEntry::Absent,
            ChainEntry::Absent
        ]
    );
    assert_eq!(
        fixture.lookup_within(&ids, bounds(2 * S_ENTRY.len() - 1)),
        [
            single,
            ChainEntry::Absent,
            ChainEntry::Unresolved,
            ChainEntry::Unresolved,
            ChainEntry::Unresolved,
            ChainEntry::Absent,
            ChainEntry::Absent
        ]
    );
    assert_eq!(
        fixture.lookup_within(&[long.as_str(), "s"], bounds(S_ENTRY.len() + 10)),
        [ChainEntry::Unresolved, ChainEntry::Unresolved]
    );
    let escaped = "e\"\\\u{1}";
    fixture.insert(escaped, 1, &fixture.scope_a);
    let entry = resolved(escaped, escaped, escaped, 1);
    assert_eq!(
        fixture.lookup_within(&[escaped], bounds(E_ENTRY.len())),
        [entry]
    );
    assert_eq!(
        fixture.lookup_within(&[escaped], bounds(E_ENTRY.len() - 1)),
        [ChainEntry::Unresolved]
    );
}

/// The row total as a walk's one bound: `usize::MAX` hops stand for a walk
/// with no hop bound.
///
/// A history of the shapes the product's writers leave: `cm0` and `cm1`
/// merged into `c0`, `c0` corrected 1,030 times up to the head, and five rows
/// folded into the head by later commits. Each registry row a walk reads
/// before the total runs out is charged, so each id resolves at its hand
/// count of rows and answers `unresolved` with one row less. With `L` links
/// and `F` folds, the head's backward walk reads `F + 1` link rows and a load
/// at the head, a link row and a load at each of the `L - 1` members below
/// it, and two link rows and two loads at `c0`, whose two predecessors end
/// it: `2L + F + 4`. The head reads that alone; `c0` reads `L` loads forward
/// and four rows back before it; `cm0` reads `L + 1` loads forward and no row
/// back; a folded row reads one load forward and no row back.
#[test]
fn under_the_row_total_alone_each_id_of_a_long_chain_spends_its_hand_count_of_rows() {
    const LINKS: usize = 1_030;
    const FOLDS: usize = 5;
    let fixture = Fixture::new();
    let scope = &fixture.scope_a;
    let revision = corrected_chain(&fixture, "c", 2, LINKS);
    let head = format!("c{LINKS}");
    for fold in 0..FOLDS {
        let folded = format!("f{fold}");
        fixture.insert(&folded, 1, scope);
        fixture.correct(&folded, &head, revision, scope);
    }
    let back_from_head = 2 * LINKS + FOLDS + 4;
    for (id, first_id, rows) in [
        (head.as_str(), "c0", back_from_head),
        ("c0", "c0", LINKS + 4 + back_from_head),
        ("cm0", "cm0", LINKS + 1 + back_from_head),
        ("f0", "f0", 1 + back_from_head),
    ] {
        assert_eq!(
            fixture.lookup(&[id], usize::MAX, rows),
            [resolved(first_id, &head, "c0", revision)],
            "{id} at {rows} rows"
        );
        assert_eq!(
            fixture.lookup(&[id], usize::MAX, rows - 1),
            [ChainEntry::Unresolved],
            "{id} at {} rows",
            rows - 1
        );
    }
}

/// The row total as the one bound of a walk.
///
/// No writer of the Kernel links two rows in a ring: a link is written once,
/// when its row is invalidated, to a row that is live then, so no row is
/// linked to after it has a link of its own. The backward walk cannot meet a
/// ring on any store the schema admits, since it steps to a row invalidated at
/// the current row's creating commit and the registry holds each row's
/// creating commit below its invalidating one. A ring of two live rows
/// written past the Kernel's writers still ends the forward walk: each hop
/// spends a row, so the walk stops at the total. The hop bound stands one
/// above the total, so the rows run out first, and a walk that spent no rows
/// would stop at the hop bound without holding the rest of the request: `s`
/// behind the ring then resolves and the test fails, where it would otherwise
/// never end.
#[test]
fn under_the_row_total_alone_a_ring_of_links_written_by_hand_ends_the_walk() {
    let fixture = Fixture::new();
    let scope = &fixture.scope_a;
    fixture.insert("a", 1, scope);
    fixture.insert("b", 2, scope);
    fixture.insert("s", 3, scope);
    let registry =
        rusqlite::Connection::open(fixture.dir.path().join("kernel").join("kernel.sqlite"))
            .unwrap();
    for (row, link) in [("a", "b"), ("b", "a")] {
        let changed = registry
            .execute(
                "UPDATE object_registry SET superseded_by=?1 WHERE object_id=?2",
                [link, row],
            )
            .unwrap();
        assert_eq!(changed, 1);
    }
    drop(registry);
    assert_eq!(
        fixture.lookup(&["a", "s"], 10_001, 10_000),
        [ChainEntry::Unresolved, ChainEntry::Unresolved]
    );
    assert_eq!(
        fixture.lookup(&["s", "b"], 10_001, 10_000),
        [resolved("s", "s", "s", 3), ChainEntry::Unresolved]
    );
}

/// Writes `<label>0` and `links` corrections of it up to `<label><links>`;
/// with `merged` above zero, `<label>0` is made by merging `<label>m0` and
/// the others into it in one commit. Returns the head's revision.
fn corrected_chain(fixture: &Fixture, label: &str, merged: usize, links: usize) -> i64 {
    let scope = &fixture.scope_a;
    let first = format!("{label}0");
    if merged == 0 {
        fixture.insert(&first, 2, scope);
    } else {
        let sources: Vec<String> = (0..merged)
            .map(|source| format!("{label}m{source}"))
            .collect();
        for source in &sources {
            fixture.insert(source, 1, scope);
        }
        merge(fixture, &sources, &first, 2);
    }
    corrections(fixture, label, 2, links)
}

/// Merges `sources` into the new `survivor`, at `revision`, in one commit.
fn merge(fixture: &Fixture, sources: &[String], survivor: &str, revision: i64) {
    fixture.write(&format!("{survivor}-merge"), |envelope| {
        for source in sources {
            envelope.correct_decision(source, spec(survivor, revision, &fixture.scope_a))?;
        }
        Ok(())
    });
}

/// Corrects `<label>0`, which stands at `revision`, `links` times up to
/// `<label><links>`. Returns the head's revision.
fn corrections(fixture: &Fixture, label: &str, revision: i64, links: usize) -> i64 {
    for link in 1..=links {
        let (replaced, successor) = (format!("{label}{}", link - 1), format!("{label}{link}"));
        let revision = revision + link as i64;
        fixture.correct(&replaced, &successor, revision, &fixture.scope_a);
    }
    revision + links as i64
}

/// What the method promises inside its bounds, at bounds scaled down by 64
/// from the route's: 1,024 hops and 4,096 rows stand for 65,536 and 262,144,
/// and 1,015 corrections for the promise's 65,000. An id reads one row for
/// each correction forward to its head, two for each back to its own first
/// id and two for each from the head back to the head's first id, so the
/// member `k` links above the first id of a chain of `L` plain links reads
/// `3L + k` rows and the head `2L`; a first id made by merging `p` records
/// adds `2p` to each backward walk that reaches it, and a merged id walks
/// `L + 1` hops forward. At the scaled quarter, `L = 1,024`, a plain chain
/// resolves from every member, the costliest one below the head with one row
/// to spare; begun at a merge of two it loses the seven members below its
/// head (`3,072 + k + 8` passes 4,096 from `k = 1,017`), and a merged id stops
/// at the hop bound. At `L = 1,015` every member resolves, and so does each
/// merged id, one correction past the promise.
///
/// The promise counts the corrections on the way an id walks, merges on the
/// way included. Joined inside it: `j0` is corrected 507 times, `j507` and
/// `jx` are merged into `k0`, and `k0` is corrected 507 times, so `j0` stands
/// 1,015 corrections from the head and every id resolves. Joined past it:
/// `q1015`, the head of the chain that resolved from every member, and `qx`
/// are merged into `r0`, which is corrected 1,015 times. No id of the `q`
/// chain resolves then, its first id among them: `q<k>` walks `2,031 - k`
/// hops forward, past the bound up to `k = 1,006`, and from `k = 1,007` it
/// reads `4,069 + k` rows, past the total inside the head's backward walk; a
/// merged id walks 2,032 hops. A stop at the hop bound leaves `z` behind it
/// resolved and a spent total does not, and with both bounds lifted each of
/// these ids resolves, while the ids of the `r` chain resolve as those of
/// the `q` chain did.
#[test]
fn inside_the_promise_every_id_resolves_also_from_a_merge_and_past_it_not() {
    let fixture = Fixture::new();
    let lookup = |id: &str| fixture.lookup(&[id], 1_024, 4_096);
    let members = |label: &str, ks: &[usize]| -> Vec<String> {
        ks.iter().map(|k| format!("{label}{k}")).collect()
    };

    let revision = corrected_chain(&fixture, "p", 0, 1_024);
    let entry = resolved("p0", "p1024", "p0", revision);
    for id in members("p", &[0, 1, 512, 1_016, 1_017, 1_023, 1_024]) {
        assert_eq!(lookup(&id), std::slice::from_ref(&entry), "{id}");
    }

    let revision = corrected_chain(&fixture, "m", 2, 1_024);
    let entry = resolved("m0", "m1024", "m0", revision);
    for id in members("m", &[0, 1, 512, 1_016, 1_024]) {
        assert_eq!(lookup(&id), std::slice::from_ref(&entry), "{id}");
    }
    for id in members("m", &[1_017, 1_018, 1_019, 1_020, 1_021, 1_022, 1_023]) {
        assert_eq!(lookup(&id), [ChainEntry::Unresolved], "{id}");
    }
    for id in ["mm0", "mm1"] {
        assert_eq!(lookup(id), [ChainEntry::Unresolved], "{id}");
    }

    let revision = corrected_chain(&fixture, "q", 2, 1_015);
    let entry = resolved("q0", "q1015", "q0", revision);
    for id in members("q", &[0, 1, 507, 1_014, 1_015]) {
        assert_eq!(lookup(&id), std::slice::from_ref(&entry), "{id}");
    }
    for id in ["qm0", "qm1"] {
        assert_eq!(lookup(id), [resolved(id, "q1015", "q0", revision)], "{id}");
    }

    let joined = corrected_chain(&fixture, "j", 0, 507) + 1;
    fixture.insert("jx", 1, &fixture.scope_a);
    merge(
        &fixture,
        &["j507".to_string(), "jx".to_string()],
        "k0",
        joined,
    );
    let joined = corrections(&fixture, "k", joined, 507);
    for id in members("j", &[0, 1, 253, 507]) {
        assert_eq!(lookup(&id), [resolved("j0", "k507", "k0", joined)], "{id}");
    }
    assert_eq!(lookup("jx"), [resolved("jx", "k507", "k0", joined)]);
    for id in members("k", &[0, 254, 507]) {
        assert_eq!(lookup(&id), [resolved("k0", "k507", "k0", joined)], "{id}");
    }

    fixture.insert("qx", 1, &fixture.scope_a);
    fixture.insert("z", 1, &fixture.scope_a);
    merge(
        &fixture,
        &["q1015".to_string(), "qx".to_string()],
        "r0",
        revision + 1,
    );
    let revision = corrections(&fixture, "r", revision + 1, 1_015);
    let behind = resolved("z", "z", "z", 1);
    let spent_at = |id: &str| id.strip_prefix('q').and_then(|k| k.parse().ok()) >= Some(1_007);
    let mut past = members("q", &[0, 1, 507, 1_006, 1_007, 1_014, 1_015]);
    past.extend(["qm0".to_string(), "qm1".to_string()]);
    for id in past {
        let after = if spent_at(&id) {
            ChainEntry::Unresolved
        } else {
            behind.clone()
        };
        assert_eq!(
            fixture.lookup(&[id.as_str(), "z"], 1_024, 4_096),
            [ChainEntry::Unresolved, after],
            "{id}"
        );
        let first_id = if id.starts_with("qm") {
            id.as_str()
        } else {
            "q0"
        };
        assert_eq!(
            fixture.lookup(&[id.as_str()], usize::MAX, PLENTY),
            [resolved(first_id, "r1015", "r0", revision)],
            "{id} with the bounds lifted"
        );
    }
    for id in members("r", &[0, 1_014, 1_015]) {
        assert_eq!(
            lookup(&id),
            [resolved("r0", "r1015", "r0", revision)],
            "{id}"
        );
    }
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

/// The flagged head's resolved entry as JSON encodes it, its caution included:
/// `FLAGGED_ENTRY.len()` is the exact byte budget for it.
const FLAGGED_ENTRY: &str = r#"{"state":"resolved","first_id":"AKIAQ7RSTUVWXYZ23456","head_id":"AKIAQ7RSTUVWXYZ23456","head_first_id":"AKIAQ7RSTUVWXYZ23456","head_revision":1,"head_live":true,"caution":"disputed"}"#;

/// The flagged head's rows are a copy of the rows of `s`, so its id is the one
/// difference between the two heads. The caution's bytes count against the
/// reply's byte cap as the entry's other bytes do: the entry fits a budget of
/// its encoded length and not one byte less.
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
        [resolved("s", "s", "s", 1), disputed.clone()]
    );
    let bounds = |reply_bytes| Bounds {
        max_hops: 4,
        rows: PLENTY,
        reply_bytes,
    };
    assert_eq!(
        fixture.lookup_within(&[flagged], bounds(FLAGGED_ENTRY.len())),
        [disputed]
    );
    assert_eq!(
        fixture.lookup_within(&[flagged], bounds(FLAGGED_ENTRY.len() - 1)),
        [ChainEntry::Unresolved]
    );
}

/// A head not live, as a retirement leaves it.
fn retired(first_id: &str, head_id: &str, head_first_id: &str, revision: i64) -> ChainEntry {
    ChainEntry::Resolved {
        first_id: first_id.to_string(),
        head_id: head_id.to_string(),
        head_first_id: head_first_id.to_string(),
        head_revision: revision,
        head_live: false,
        caution: None,
    }
}

/// The memo against row totals and hop bounds worked by hand, on the chain
/// `c0 -> c1 -> c2 -> c3`. The plain walk charges the head six rows, a link
/// row and a load for each link, and the first id nine, a load for each link
/// forward and the head's six. A walk that takes a jump is charged the same:
/// each id resolves at its total and not one row under it, and a hop bound of
/// two stops the head's walk of three hops. A memo that charged a jump nothing
/// would resolve under the total, and one that counted a jump as no hop would
/// resolve under the bound. The two stops are held apart by `z`, asked behind
/// the head: a spent total leaves it `unresolved` and the hop bound does not,
/// with the memo as without it.
///
/// Then what a jump may not answer by itself. A correction `c3 -> c4` between
/// two lookups moves the head: the remembered walk from `c0` leads to `c3`,
/// which is loaded and has a link now. A fold of `g` into the live `c4` adds a
/// row that links to the walk's start, which the head's walk reads and is
/// charged each time: a memo that kept the start's own read would resolve one
/// row under the total. A retirement of `c4` is no link of the chain, and the
/// head reads as not live.
#[test]
fn a_walk_that_takes_a_jump_is_charged_and_stopped_as_the_plain_walk_is() {
    let fixture = Fixture::new();
    let scope = &fixture.scope_a;
    three_links(&fixture);
    let entry = resolved("c0", "c3", "c0", 4);
    for (id, rows) in [("c3", 6), ("c0", 9)] {
        assert_eq!(
            fixture.lookup(&[id], 8, rows),
            std::slice::from_ref(&entry),
            "{id}"
        );
        assert_eq!(
            fixture.lookup(&[id], 8, rows - 1),
            [ChainEntry::Unresolved],
            "{id}"
        );
    }
    assert_eq!(
        fixture.recalled(&["c3"], 8, 6),
        std::slice::from_ref(&entry)
    );
    assert_eq!(fixture.held_and_taken(), (1, 0), "the head's walk is held");
    assert_eq!(
        fixture.recalled(&["c3"], 8, 6),
        std::slice::from_ref(&entry)
    );
    assert_eq!(fixture.held_and_taken(), (1, 1), "and taken");
    fixture.insert("z", 9, scope);
    let behind = resolved("z", "z", "z", 9);
    for recalling in [false, true] {
        let entries = |max_hops, rows| {
            let bounds = Bounds {
                max_hops,
                rows,
                reply_bytes: PLENTY,
            };
            fixture.entries(&fixture.project_a, &["c3", "z"], bounds, recalling)
        };
        assert_eq!(
            entries(8, 5),
            [ChainEntry::Unresolved, ChainEntry::Unresolved],
            "a spent total holds the rest of the request"
        );
        assert_eq!(
            entries(2, PLENTY),
            [ChainEntry::Unresolved, behind.clone()],
            "a walk stopped at the hop bound holds nothing behind it"
        );
    }
    assert_eq!(
        fixture.held_and_taken(),
        (1, 1),
        "a stopped walk takes no jump"
    );
    assert_eq!(
        fixture.recalled(&["c3"], 3, PLENTY),
        std::slice::from_ref(&entry)
    );
    assert_eq!(fixture.held_and_taken(), (1, 2));
    assert_eq!(
        fixture.recalled(&["c0"], 8, 9),
        std::slice::from_ref(&entry)
    );
    assert_eq!(
        fixture.held_and_taken(),
        (2, 3),
        "the head's backward walk is taken behind the first id's hops forward, which are held"
    );
    assert_eq!(
        fixture.recalled(&["c0"], 8, 9),
        std::slice::from_ref(&entry)
    );
    assert_eq!(fixture.held_and_taken(), (2, 5), "forward and backward");
    assert_eq!(fixture.recalled(&["c0"], 8, 8), [ChainEntry::Unresolved]);
    assert_eq!(
        fixture.recalled(&["c0"], 2, PLENTY),
        [ChainEntry::Unresolved]
    );

    fixture.correct("c3", "c4", 5, scope);
    let moved = resolved("c0", "c4", "c0", 5);
    for (id, rows) in [("c4", 8), ("c0", 12), ("c3", 15)] {
        assert_eq!(
            fixture.lookup(&[id], 8, rows),
            std::slice::from_ref(&moved),
            "{id}"
        );
        assert_eq!(
            fixture.recalled(&[id], 8, rows),
            std::slice::from_ref(&moved),
            "{id}"
        );
        assert_eq!(
            fixture.recalled(&[id], 8, rows - 1),
            [ChainEntry::Unresolved],
            "{id}"
        );
    }

    fixture.insert("g", 1, scope);
    fixture.correct("g", "c4", 5, scope);
    for (id, rows) in [("c4", 9), ("g", 10), ("c0", 13)] {
        assert_eq!(fixture.lookup(&[id], 8, rows - 1), [ChainEntry::Unresolved]);
        assert_eq!(
            fixture.recalled(&[id], 8, rows - 1),
            [ChainEntry::Unresolved],
            "{id}"
        );
        let first_id = if id == "g" { "g" } else { "c0" };
        let folded = resolved(first_id, "c4", "c0", 5);
        assert_eq!(fixture.recalled(&[id], 8, rows), [folded], "{id}");
    }

    fixture.write("retire-c4", |envelope| {
        envelope.retire_decision("c4")?;
        Ok(())
    });
    let gone = retired("c0", "c4", "c0", 5);
    assert_eq!(
        fixture.lookup(&["c0", "c4"], 8, PLENTY),
        [gone.clone(), gone.clone()]
    );
    assert_eq!(
        fixture.recalled(&["c0", "c4"], 8, PLENTY),
        [gone.clone(), gone]
    );
}

/// A walk one project left is no jump for a project that may not see a record
/// it rests on. `p` is project `b`'s; `q`, the survivor `s` that the two are
/// merged into and its correction `s1` lie in a scope both projects may see.
/// Project `b` sees each of them, so `s1` resolves there and its walk is held.
/// Project `a` passes `s1` and `s`, and the merge behind `s` rests on `p`: its
/// walk answers `absent` with the memo as without it, and the held walk is
/// taken by project `b` alone. A memo that carried the walk across would
/// answer project `a` with `s` as the first id.
///
/// Nor does a project take another's walk where it may see every record of
/// it: `t0` and its correction `t1` lie in the scope of both, each project
/// walks `t1` once and holds its own walk, and each later lookup takes its own
/// project's. A memo keyed by the record alone would hold one walk of `t1`
/// and let project `a`'s first lookup take project `b`'s.
#[test]
fn a_held_walk_is_no_jump_for_a_project_that_may_not_see_what_it_rests_on() {
    let fixture = Fixture::new();
    let both = fixture.scope_of_both();
    fixture.insert("p", 1, &fixture.scope_b);
    fixture.insert("q", 1, &both);
    fixture.write("merge-s", |envelope| {
        for source in ["p", "q"] {
            envelope.correct_decision(source, spec("s", 2, &both))?;
        }
        Ok(())
    });
    fixture.correct("s", "s1", 3, &both);
    let bounds = || Bounds {
        max_hops: 4,
        rows: PLENTY,
        reply_bytes: PLENTY,
    };
    let (a, b) = (&fixture.project_a, &fixture.project_b);
    let seen = [resolved("s", "s1", "s", 3)];
    assert_eq!(fixture.entries(b, &["s1"], bounds(), false), seen);
    assert_eq!(fixture.entries(b, &["s1"], bounds(), true), seen);
    assert_eq!(fixture.held_and_taken(), (1, 0));
    assert_eq!(
        fixture.entries(a, &["s1", "s", "q"], bounds(), false),
        [ChainEntry::Absent, ChainEntry::Absent, ChainEntry::Absent],
        "project a passes s1, s and q, and each one's walks rest on p"
    );
    assert_eq!(
        fixture.entries(a, &["s1"], bounds(), true),
        [ChainEntry::Absent]
    );
    assert_eq!(fixture.held_and_taken(), (1, 0));
    assert_eq!(fixture.entries(b, &["s1"], bounds(), true), seen);
    assert_eq!(fixture.held_and_taken(), (1, 1));

    fixture.insert("t0", 5, &both);
    fixture.correct("t0", "t1", 6, &both);
    let shared = [resolved("t0", "t1", "t0", 6)];
    assert_eq!(fixture.entries(b, &["t1"], bounds(), true), shared);
    assert_eq!(fixture.held_and_taken(), (2, 1));
    assert_eq!(fixture.entries(a, &["t1"], bounds(), true), shared);
    assert_eq!(
        fixture.held_and_taken(),
        (3, 1),
        "project a walks t1 itself and holds its own walk"
    );
    assert_eq!(fixture.entries(a, &["t1"], bounds(), true), shared);
    assert_eq!(fixture.held_and_taken(), (3, 2));
}

/// A start of the daemon begins with an empty memo. The store is copied at
/// `c0 -> c1 -> c2 -> c3`, then `c3` is corrected into `c4` and the walks of
/// `c0` and `c4` are held. The store opened again over the copy holds no `c4`,
/// as a store does whose last commit did not survive its process, and `c3` is
/// corrected into `d4` there. The first lookup empties the memo, since the
/// store's incarnation is another, and `c0` leads to `d4`. A memo that kept
/// its walks would load `c4`, which the store never held, and answer `absent`.
#[test]
fn a_store_opened_again_starts_with_an_empty_memo() {
    let mut fixture = Fixture::new();
    let scope = fixture.scope_a.clone();
    three_links(&fixture);
    let copy = fixture.saved("kernel-at-c3");
    fixture.correct("c3", "c4", 5, &scope);
    let before = resolved("c0", "c4", "c0", 5);
    assert_eq!(
        fixture.recalled(&["c0", "c4"], 8, PLENTY),
        [before.clone(), before]
    );
    assert_eq!(fixture.held_and_taken().0, 2);

    fixture.reopened(Some(&copy));
    fixture.correct("c3", "d4", 5, &scope);
    let after = resolved("c0", "d4", "c0", 5);
    assert_eq!(
        fixture.recalled(&["c0", "c4"], 8, PLENTY),
        [after.clone(), ChainEntry::Absent]
    );
    assert_eq!(
        fixture.held_and_taken(),
        (2, 0),
        "the walks of c0 and d4 over the store opened again, and none taken"
    );
    assert_eq!(fixture.lookup(&["c0"], 8, PLENTY), [after]);
}

/// A record of a generated history: the revision and the scope it was written
/// with, and whether it is live.
#[derive(Clone)]
struct Written {
    id: String,
    revision: i64,
    scope: String,
    live: bool,
}

/// Draws of the xorshift family, so a seed names its history.
struct Draws(u64);

impl Draws {
    fn below(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % bound as u64) as usize
    }

    fn pick<'a, T>(&mut self, of: &'a [T]) -> &'a T {
        &of[self.below(of.len())]
    }
}

/// What the lookups of the generated histories reached, so the test fails
/// where a history stops reaching a case it stands for.
#[derive(Debug, Default)]
struct Reached {
    lookups: usize,
    /// Entries whose head is another object than the id asked.
    led_on: usize,
    /// Entries whose head is not live.
    not_live: usize,
    /// `absent` entries of an id the history wrote.
    refused: usize,
    unresolved: usize,
    /// Entries project `b`'s route resolved.
    resolved_for_b: usize,
    /// Jumps taken.
    taken: usize,
    starts: usize,
    /// Starts over an earlier copy of the store.
    returns: usize,
}

impl Reached {
    fn count(&mut self, ids: &[String], entries: &[ChainEntry], written: &[Written], for_b: bool) {
        self.lookups += 1;
        for (id, entry) in ids.iter().zip(entries) {
            match entry {
                ChainEntry::Resolved {
                    head_id, head_live, ..
                } => {
                    self.led_on += usize::from(head_id != id);
                    self.not_live += usize::from(!head_live);
                    self.resolved_for_b += usize::from(for_b);
                }
                ChainEntry::Absent => {
                    self.refused += usize::from(written.iter().any(|row| &row.id == id));
                }
                ChainEntry::Unresolved => self.unresolved += 1,
            }
        }
    }
}

impl Fixture {
    /// Whether the commit of `work` under `key` was admitted.
    fn wrote(
        &self,
        key: &str,
        work: impl FnOnce(&mut Envelope<'_>) -> Result<(), KernelError>,
    ) -> bool {
        self.store
            .commit(intent(key), |envelope| {
                work(envelope)?;
                Ok(String::new())
            })
            .is_ok()
    }

    /// Both routes' entries of `ids` under the bounds, with the memo and
    /// without: the two must be equal.
    fn held_to_the_plain_walk(
        &self,
        for_b: bool,
        ids: &[String],
        (max_hops, rows, reply_bytes): (usize, usize, usize),
        context: &str,
    ) -> Vec<ChainEntry> {
        let project = if for_b {
            &self.project_b
        } else {
            &self.project_a
        };
        let names: Vec<&str> = ids.iter().map(String::as_str).collect();
        let bounds = || Bounds {
            max_hops,
            rows,
            reply_bytes,
        };
        let plain = self.entries(project, &names, bounds(), false);
        let recalled = self.entries(project, &names, bounds(), true);
        assert_eq!(
            recalled,
            plain,
            "{context}: {ids:?} for project {} under {max_hops} hops, {rows} rows and {reply_bytes} bytes",
            if for_b { "b" } else { "a" }
        );
        plain
    }
}

/// One generated history of `steps` steps on a fresh store: records written
/// in project `a`'s scope, in project `b`'s and in a scope both may see;
/// corrections, some into another scope; folds into a live record; merges of
/// two or three; retirements; starts of the store, some over an earlier copy
/// of its files; and between them lookups by either project under hop bounds,
/// row totals and byte caps small and large. Each lookup's entries with the
/// memo are held to the plain walk's, and at the end each record's, asked
/// alone by each project.
fn generated_history(seed: u64, steps: usize, reached: &mut Reached) {
    let mut fixture = Fixture::new();
    let scopes = [
        fixture.scope_a.clone(),
        fixture.scope_b.clone(),
        fixture.scope_of_both(),
    ];
    let mut draws = Draws(seed);
    let mut written: Vec<Written> = Vec::new();
    let mut copy: Option<(PathBuf, Vec<Written>)> = None;
    for step in 0..steps {
        let key = format!("{seed:x}-{step}");
        let fresh = format!("r{step}");
        let live: Vec<usize> = (0..written.len()).filter(|&at| written[at].live).collect();
        let scope = match draws.below(20) {
            0..13 => scopes[0].clone(),
            13..16 => scopes[1].clone(),
            _ => scopes[2].clone(),
        };
        let revision = i64::try_from(step).unwrap() + 1;
        let row = |id: &str, scope: &str| Written {
            id: id.to_string(),
            revision,
            scope: scope.to_string(),
            live: true,
        };
        match draws.below(100) {
            0..18 => {
                if fixture.wrote(&key, |envelope| {
                    envelope.insert_decision(spec(&fresh, revision, &scope))?;
                    Ok(())
                }) {
                    written.push(row(&fresh, &scope));
                }
            }
            18..50 if !live.is_empty() => {
                let replaced = *draws.pick(&live);
                let scope = if draws.below(20) < 19 {
                    written[replaced].scope.clone()
                } else {
                    scope
                };
                if fixture.wrote(&key, |envelope| {
                    let successor = spec(&fresh, revision, &scope);
                    envelope.correct_decision(&written[replaced].id, successor)?;
                    Ok(())
                }) {
                    written[replaced].live = false;
                    written.push(row(&fresh, &scope));
                }
            }
            50..58 if live.len() > 1 => {
                let (folded, survivor) = (*draws.pick(&live), *draws.pick(&live));
                let into = written[survivor].clone();
                if folded != survivor
                    && fixture.wrote(&key, |envelope| {
                        let survivor = spec(&into.id, into.revision, &into.scope);
                        envelope.correct_decision(&written[folded].id, survivor)?;
                        Ok(())
                    })
                {
                    written[folded].live = false;
                }
            }
            58..65 if live.len() > 2 => {
                let mut merged: Vec<usize> = (0..2 + draws.below(2))
                    .map(|_| *draws.pick(&live))
                    .collect();
                merged.sort_unstable();
                merged.dedup();
                if merged.len() > 1
                    && fixture.wrote(&key, |envelope| {
                        for &source in &merged {
                            let survivor = spec(&fresh, revision, &scope);
                            envelope.correct_decision(&written[source].id, survivor)?;
                        }
                        Ok(())
                    })
                {
                    for source in merged {
                        written[source].live = false;
                    }
                    written.push(row(&fresh, &scope));
                }
            }
            65..70 if !live.is_empty() => {
                let retired = *draws.pick(&live);
                if fixture.wrote(&key, |envelope| {
                    envelope.retire_decision(&written[retired].id)?;
                    Ok(())
                }) {
                    written[retired].live = false;
                }
            }
            70..73 => {
                reached.taken += fixture.held_and_taken().1;
                reached.starts += 1;
                fixture.reopened(None);
            }
            73..76 => {
                reached.taken += fixture.held_and_taken().1;
                reached.starts += 1;
                match copy.take() {
                    Some((files, rows)) => {
                        fixture.reopened(Some(&files));
                        written = rows;
                        reached.returns += 1;
                    }
                    None => copy = Some((fixture.saved(&format!("copy-{step}")), written.clone())),
                }
            }
            _ if !written.is_empty() => {
                let ids: Vec<String> = (0..1 + draws.below(4))
                    .map(|_| match draws.below(8) {
                        0 => format!("never-{}", draws.below(4)),
                        _ => draws.pick(&written).id.clone(),
                    })
                    .collect();
                let for_b = draws.below(10) >= 7;
                let bounds = (
                    *draws.pick(&[1, 2, 3, 5, PLENTY, PLENTY]),
                    *draws.pick(&[0, 1, 2, 3, 5, 8, 13, PLENTY, PLENTY, PLENTY, PLENTY, PLENTY]),
                    *draws.pick(&[150, 400, PLENTY, PLENTY, PLENTY]),
                );
                let context = format!("seed {seed:#x}, step {step}");
                let entries = fixture.held_to_the_plain_walk(for_b, &ids, bounds, &context);
                reached.count(&ids, &entries, &written, for_b);
            }
            _ => {}
        }
    }
    for row in &written {
        for for_b in [false, true] {
            let ids = [row.id.clone()];
            let context = format!("seed {seed:#x}, at its end");
            let entries =
                fixture.held_to_the_plain_walk(for_b, &ids, (PLENTY, PLENTY, PLENTY), &context);
            reached.count(&ids, &entries, &written, for_b);
        }
    }
    reached.taken += fixture.held_and_taken().1;
}

/// The memo changes no entry: on generated histories every lookup answers with
/// the memo what the plain walk answers at the same state and under the same
/// bounds. The counts hold the histories to the cases they stand for: heads
/// that a correction, a fold or a merge moved; heads a retirement left not
/// live; ids a project may not resolve; walks a bound stopped; project `b`'s
/// own entries; starts, some of them over an earlier copy of the store; and
/// jumps taken.
#[test]
fn on_generated_histories_the_memo_answers_what_the_plain_walk_answers() {
    let mut reached = Reached::default();
    for seed in [
        0x9E37_79B9_7F4A_7C15,
        0xD1B5_4A32_D192_ED03,
        0x2545_F491_4F6C_DD1D,
    ] {
        generated_history(seed, 600, &mut reached);
    }
    let enough = reached.lookups >= 1_000
        && reached.led_on >= 200
        && reached.not_live >= 100
        && reached.refused >= 300
        && reached.unresolved >= 200
        && reached.resolved_for_b >= 30
        && reached.taken >= 300
        && reached.starts >= 50
        && reached.returns >= 10;
    assert!(enough, "{reached:?}");
}

/// The memo holds [`MEMO_JUMPS`] jumps and no more, and the one held first
/// leaves first. Sixteen records over the bound are each corrected once, and
/// each head's walk is held as it is asked. The memo then holds its bound: the
/// first sixteen heads' walks have left, so the first head is walked again and
/// the last head's walk is taken. A memo with no bound would hold every walk
/// and take the first head's.
#[test]
fn the_memo_holds_its_bound_of_jumps_and_the_first_held_leaves_first() {
    let fixture = Fixture::new();
    let scope = &fixture.scope_a;
    let records = MEMO_JUMPS + 16;
    fixture.write("first-versions", |envelope| {
        for record in 0..records {
            envelope.insert_decision(spec(&format!("e{record}"), 1, scope))?;
        }
        Ok(())
    });
    fixture.write("corrections", |envelope| {
        for record in 0..records {
            let head = spec(&format!("f{record}"), 2, scope);
            envelope.correct_decision(&format!("e{record}"), head)?;
        }
        Ok(())
    });
    let heads: Vec<String> = (0..records).map(|record| format!("f{record}")).collect();
    for asked in heads.chunks(64) {
        let asked: Vec<&str> = asked.iter().map(String::as_str).collect();
        let entries = fixture.recalled(&asked, 4, PLENTY);
        assert!(
            entries
                .iter()
                .all(|entry| matches!(entry, ChainEntry::Resolved { .. }))
        );
    }
    assert_eq!(fixture.held_and_taken(), (MEMO_JUMPS, 0));
    let last = records - 1;
    assert_eq!(
        fixture.recalled(&["f0", &format!("f{last}")], 4, PLENTY),
        [
            resolved("e0", "f0", "e0", 2),
            resolved(
                &format!("e{last}"),
                &format!("f{last}"),
                &format!("e{last}"),
                2
            )
        ]
    );
    assert_eq!(fixture.held_and_taken(), (MEMO_JUMPS, 1));
}
