//! `chain_entries` under bounds the tests choose: each walk's hop bound with
//! short chains, the scope test of the head's walk and of a merge's
//! predecessors, the request's row total and the reply's byte cap with exact
//! counts, the method's promise at bounds scaled down from the route's, the
//! row total as the one bound of a walk, the caution's mapping, the memo of
//! what was walked: every lookup made through the fixture is answered with
//! no memo and with the fixture's, which lives across the test's lookups and
//! writes, and the two agree; and a lookup run as its handler runs it,
//! cancelled inside a long walk.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use kernel::{
    DecisionSpec, Disposition, Envelope, EventKind, KernelError, KernelStore, Preview,
    ScopeListSlot, SourceClass, SurfaceVisibility, TaintClass,
};
use rusqlite::config::DbConfig;
use serde_json::{Value, json};

use super::{Bounds, Caution, ChainEntry, caution, lookup};
use crate::dispatch::PreparedOutcome;
use crate::kernel_route_fixtures::{
    DOMAIN, admission, decision_spec_in_domain, ensure_domain, ensure_route_scope, intent,
    place_decision_under, project_scope_spec,
};
use crate::kernel_routes::ProjectBinding;
use crate::kernel_routes::chain_memo::{
    ChainMemo, MEMO_ENTRIES, MEMO_ID_BYTES, MEMO_SCOPES, ProjectMemo,
};
use crate::kernel_routes::project::ScopeFilter;

const PLENTY: usize = 1 << 20;

/// [`super::chain_entries`] as a route's first request runs it, with no lists
/// of scopes kept from an earlier one, for a request that does not ask for
/// `head_hidden`.
fn chain_entries(
    preview: &Preview<'_>,
    filter: &mut ScopeFilter,
    ids: &[String],
    bounds: Bounds,
    memo: Option<&ProjectMemo<'_>>,
) -> Result<Vec<ChainEntry>, KernelError> {
    super::chain_entries(
        preview,
        filter,
        &ScopeListSlot::default(),
        ids,
        bounds,
        memo,
        false,
    )
}

/// A store holding the scopes of two projects, `a` and `b`, and a memo of
/// what the lookups of the test have walked.
struct Fixture {
    dir: tempfile::TempDir,
    store: Arc<KernelStore>,
    project_a: PathBuf,
    project_b: PathBuf,
    scope_a: String,
    scope_b: String,
    memo: ChainMemo,
}

fn spec(object_id: &str, revision: i64, scope_id: &str) -> DecisionSpec {
    let mut spec = decision_spec_in_domain(object_id, scope_id, DOMAIN, "memory", object_id);
    spec.source_id = "lineage".to_string();
    spec.source_revision = revision;
    spec
}

/// The entry of a live head with no caution, `hops` corrections past the first id of its own chain.
fn resolved(
    first_id: &str,
    head_id: &str,
    head_first_id: &str,
    revision: i64,
    hops: usize,
) -> ChainEntry {
    ChainEntry::Resolved {
        first_id: first_id.to_string(),
        head_id: head_id.to_string(),
        head_first_id: head_first_id.to_string(),
        head_revision: revision,
        head_hops: hops,
        head_live: true,
        head_hidden: false,
        caution: None,
    }
}

impl Fixture {
    fn new() -> Self {
        Self::with_memo_of(MEMO_ENTRIES)
    }

    /// A fixture whose memo holds `capacity` facts of each kind.
    fn with_memo_of(capacity: usize) -> Self {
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
            store: Arc::new(store),
            project_a,
            project_b,
            scope_a: scopes.0,
            scope_b: scopes.1,
            memo: ChainMemo::new(capacity),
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

    /// Commits `work` under a key of its own and says whether the kernel took
    /// it.
    fn try_write(&self, work: impl FnOnce(&mut Envelope<'_>) -> Result<(), KernelError>) -> bool {
        let key = format!("try-{}", self.store.tip().unwrap());
        self.store
            .commit(intent(&key), |envelope| {
                work(envelope)?;
                Ok(String::new())
            })
            .is_ok()
    }

    fn insert(&self, object_id: &str, revision: i64, scope_id: &str) {
        self.write(object_id, |envelope| {
            envelope.insert_decision(spec(object_id, revision, scope_id))?;
            Ok(())
        });
    }

    /// Supersedes `replaced` with `object_id`, a fold when `object_id` is live.
    fn correct(&self, replaced: &str, object_id: &str, revision: i64, scope_id: &str) {
        self.across(&[replaced], object_id, scope_id, || {
            self.write(&format!("{replaced}->{object_id}"), |envelope| {
                envelope.correct_decision(replaced, spec(object_id, revision, scope_id))?;
                Ok(())
            });
        });
    }

    /// Runs `work`, which corrects or folds `sources` into `successor`, with each source's row under the successor's
    /// scope while the kernel writes, and moves each row back behind it; see [`place_decision_under`].
    fn across<T>(
        &self,
        sources: &[&str],
        successor: &str,
        scope_id: &str,
        work: impl FnOnce() -> T,
    ) -> T {
        let registry = self.registry();
        let stands = |id: &str| -> Option<String> {
            let scope = "SELECT scope_id FROM decisions WHERE object_id=?1";
            registry.query_row(scope, [id], |row| row.get(0)).ok()
        };
        let place = |id: &str, scope: &str| place_decision_under(&self.store, id, scope);
        let scope = stands(successor).unwrap_or_else(|| scope_id.to_string());
        let stood = sources
            .iter()
            .filter_map(|id| Some((*id, stands(id).filter(|stood| *stood != scope)?)))
            .collect::<Vec<_>>();
        stood.iter().for_each(|(id, _)| place(id, &scope));
        let done = work();
        stood.iter().for_each(|(id, scope)| place(id, scope));
        done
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
        self.lookup_on(&self.project_a, ids, bounds).0
    }

    /// The entries the route of `project` would answer, and the walks the
    /// memo replayed for them. The entries are computed with no memo and with
    /// the fixture's, in one snapshot, and must agree. The snapshot is the
    /// handler's: the limited reader's preview, with the memo taken inside it.
    fn lookup_on(&self, project: &Path, ids: &[&str], bounds: Bounds) -> (Vec<ChainEntry>, usize) {
        let ids: Vec<String> = ids.iter().map(|id| (*id).to_string()).collect();
        let binding = ProjectBinding::new(project);
        let deadline = Instant::now() + Duration::from_secs(5);
        let budget = kernel::applicability::EvalBudget::new(Some(deadline), Default::default());
        self.store
            .preview_within_budget(&budget, |preview| {
                let mut filter = ScopeFilter::new(&binding);
                let walked = chain_entries(preview, &mut filter, &ids, bounds, None)?;
                let memo = self.memo.of(&binding, preview);
                let mut filter = ScopeFilter::new(&binding);
                let replayed = chain_entries(preview, &mut filter, &ids, bounds, Some(&memo))?;
                assert_eq!(replayed, walked, "with the memo and without, for {ids:?}");
                Ok((walked, memo.replays()))
            })
            .unwrap()
            .1
    }

    /// Whether the memo holds, for a request on `project`'s route at the
    /// store's tip, a member ahead of `first_id` and the backward walk of
    /// `object_id`. It runs no lookup, so it learns nothing.
    fn holds(&self, project: &Path, first_id: &str, object_id: &str) -> (bool, bool) {
        let binding = ProjectBinding::new(project);
        self.store
            .preview(Instant::now() + Duration::from_secs(5), |preview| {
                let memo = self.memo.of(&binding, preview);
                Ok((
                    memo.ahead(first_id).is_some(),
                    memo.back(object_id).is_some(),
                ))
            })
            .unwrap()
            .1
    }

    /// The store's registry, for a test that writes what no kernel writer
    /// does.
    fn registry(&self) -> rusqlite::Connection {
        rusqlite::Connection::open(self.dir.path().join("kernel").join("kernel.sqlite")).unwrap()
    }

    /// The walks the memo replays for `ids` on project `a`'s route, under
    /// bounds no walk reaches.
    fn replays(&self, ids: &[&str]) -> usize {
        let bounds = Bounds {
            max_hops: PLENTY,
            rows: PLENTY,
            reply_bytes: PLENTY,
        };
        self.lookup_on(&self.project_a, ids, bounds).1
    }

    /// The rows the walk charges a request, up to 4,096: the least row total
    /// at which it answers, with no memo, as it does with rows to spare.
    fn charged(&self, project: &Path, ids: &[&str], max_hops: usize) -> usize {
        let ids: Vec<String> = ids.iter().map(|id| (*id).to_string()).collect();
        let binding = ProjectBinding::new(project);
        let bounds = Bounds { max_hops, ..LIFTED };
        self.store
            .preview(Instant::now() + Duration::from_secs(5), |preview| {
                let at = |rows| {
                    let mut filter = ScopeFilter::new(&binding);
                    chain_entries(preview, &mut filter, &ids, Bounds { rows, ..bounds }, None)
                };
                let whole = at(PLENTY)?;
                let totals: Vec<usize> = (0..4_096).collect();
                Ok(totals.partition_point(|rows| at(*rows).unwrap() != whole))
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
    let entry = resolved("c0", "c3", "c0", 4, 3);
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
        [
            resolved("c0", "s", "s", 9, 0),
            resolved("s", "s", "s", 9, 0)
        ]
    );
    assert_eq!(
        fixture.lookup(&["c0", "s"], 2, PLENTY),
        [ChainEntry::Unresolved, resolved("s", "s", "s", 9, 0)]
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
        merge(&fixture, &sources, &survivor, 2);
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
            resolved("u", "u", "u", 2, 0),
            resolved("u2", "u", "u", 2, 0)
        ]
    );
    // `u` reads its three predecessors' links and loads each for its scope
    // test: six rows. With five the last load runs out, and the total's hold
    // leaves `r`, whose walks read no row, `unresolved` too.
    assert_eq!(
        fixture.lookup(&["u", "r"], 4, 6),
        [resolved("u", "u", "u", 2, 0), resolved("r", "r", "r", 1, 0)]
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
    // A step stopped at the hop bound spends no row. Under one hop and two
    // rows `z0` spends one, the load of `z1`, and stops before `z2`; `z1`
    // spends the other on the load of `z2`, outside the project. A walk that
    // loaded `z2` for `z0` ahead of its hop check would leave `z1` no row.
    assert_eq!(
        fixture.lookup(&["z0", "z1"], 1, 2),
        [ChainEntry::Unresolved, ChainEntry::Absent]
    );
    // The same for each backward walk, under one hop. `y2` is its own head;
    // its own backward step reads the two rows linked to it, `y1` and the
    // later fold `ya`, and loads `y1`, and the step from `y1` reads `y0`'s
    // link and stops at the bound: four rows. `ya` loads `y2` forward and
    // reads no row back; the head's backward walk from `y2` reads the same
    // four: five rows. `y1` then loads `y2` forward, reads `y0`'s link and
    // loads `y0`, outside the project: three rows.
    assert_eq!(
        fixture.lookup(&["y2", "y1"], 1, 7),
        [ChainEntry::Unresolved, ChainEntry::Absent]
    );
    assert_eq!(
        fixture.lookup(&["ya", "y1"], 1, 8),
        [ChainEntry::Unresolved, ChainEntry::Absent]
    );
}

/// Another project's scope that does not load changes no entry and no charge of rows. `x`, `x0` and `never`,
/// named ahead of `c0`, fail their scope test and are charged no row, and `z0` of project `a` is charged one, its step
/// onto `z1` in the other project, and answers `absent`: with seven rows `c0` behind them has its six, and
/// with six it has one too few. The other project's scope is the one a route writes, damaged by a further
/// term whose stored set is no JSON, or in the unused `set_values` of its `exact` project term.
/// With `z0` asked first, its step onto `z1` is the lookup's first test of the other project's scope.
#[test]
fn a_foreign_scope_that_does_not_load_changes_no_entry_and_no_charge() {
    let damages = [
        "INSERT INTO scope_term(scope_id,ordinal,dimension,operator,set_values)
         VALUES(?1,7,'branch','set',CAST('not json' AS BLOB))",
        "UPDATE scope_term SET set_values=x'' WHERE scope_id=?1 AND dimension='project'",
    ];
    for damage in damages {
        let fixture = Fixture::new();
        let (a, b) = (&fixture.scope_a, &fixture.scope_b);
        fixture.insert("c0", 1, a);
        fixture.correct("c0", "c1", 2, a);
        fixture.correct("c1", "c2", 3, a);
        fixture.insert("x0", 1, b);
        fixture.correct("x0", "x", 2, b);
        fixture.insert("z0", 1, a);
        fixture.correct("z0", "z1", 2, b);
        let file = fixture.dir.path().join("kernel").join("kernel.sqlite");
        let changed = rusqlite::Connection::open(file)
            .unwrap()
            .execute(damage, [b])
            .unwrap();
        assert_eq!(changed, 1);
        assert!(matches!(
            fixture.store.scope_terms(b),
            Err(KernelError::CorruptCanonicalRow)
        ));
        let ids = ["x", "never", "x0", "z0", "c0"];
        let behind_four_absent = |last| {
            let mut entries = vec![ChainEntry::Absent; 4];
            entries.push(last);
            entries
        };
        assert_eq!(
            fixture.lookup(&ids, 4, 7),
            behind_four_absent(resolved("c0", "c2", "c0", 3, 2)),
            "{damage}"
        );
        assert_eq!(
            fixture.lookup(&ids, 4, 6),
            behind_four_absent(ChainEntry::Unresolved),
            "{damage}"
        );
        let from_z0 = |rows| fixture.lookup(&["z0", "c0"], 4, rows);
        assert_eq!(
            from_z0(7),
            [ChainEntry::Absent, resolved("c0", "c2", "c0", 3, 2)],
            "{damage}"
        );
        assert_eq!(
            from_z0(6),
            [ChainEntry::Absent, ChainEntry::Unresolved],
            "{damage}"
        );
    }
}

/// The lookup reads no registry row by the id of a key another project holds,
/// as for a key nobody wrote, where reading the row ahead of its scope's test
/// reads one. `own`, and `aside` under a further scope, are each read without
/// the memo and with it, and so is `gone`, whose successor `foreign-2` stays
/// unread. A project no scope names has an empty list, which reads no row.
#[test]
fn a_key_outside_the_project_is_answered_with_no_read_by_its_id() {
    let fixture = Fixture::new();
    let digest = ProjectBinding::new(&fixture.project_a).digest().to_string();
    fixture.write("further-scope", |envelope| {
        envelope.insert_scope(project_scope_spec("further", &digest))?;
        Ok(())
    });
    fixture.insert("own", 1, &fixture.scope_a);
    fixture.insert("aside", 1, "further");
    fixture.insert("foreign", 1, &fixture.scope_b);
    fixture.insert("gone", 1, &fixture.scope_a);
    fixture.correct("gone", "foreign-2", 2, &fixture.scope_b);
    let read_on = |project: &Path, id: &str| {
        KernelStore::take_supersession_row_reads_for_test();
        let entries = fixture.lookup_on(project, &[id], LIFTED).0;
        (entries, KernelStore::take_supersession_row_reads_for_test())
    };
    let read = |id: &str| read_on(&fixture.project_a, id);
    let absent = |reads| (vec![ChainEntry::Absent], reads);
    let serves = |id: &str| (vec![resolved(id, id, id, 1, 0)], 2);
    assert_eq!(read("own"), serves("own"));
    assert_eq!(read("aside"), serves("aside"));
    assert_eq!(read("foreign"), absent(0));
    assert_eq!(read("nobody"), absent(0));
    assert_eq!(read("gone"), absent(2));
    assert_eq!(read_on(fixture.dir.path(), "foreign"), absent(0));
}

/// By a count of the engine's steps, a request lists the scopes once, at its
/// first key that the project's own scope does not hold: with 20 further scopes
/// of other projects in the store, a request for three such keys takes on the
/// steps one for a single such key takes on, and a request for the project's
/// own key takes on none, which a lookup that lists for each key or ahead of
/// the own scope's seek fails. A key another project holds and a key nobody
/// wrote, each asked alone, differ by at most a step in each of the two stages.
#[test]
fn a_request_lists_the_scopes_once_and_only_for_a_key_outside_the_own_scope() {
    let fixture = Fixture::new();
    fixture.insert("own", 1, &fixture.scope_a);
    fixture.insert("foreign", 1, &fixture.scope_b);
    let binding = ProjectBinding::new(&fixture.project_a);
    let steps = |ids: &[&str]| {
        let ids: Vec<String> = ids.iter().map(|id| (*id).to_string()).collect();
        let deadline = Instant::now() + Duration::from_secs(5);
        let read = |preview: &mut Preview<'_>| {
            let request = |_: &Envelope<'_>| {
                chain_entries(preview, &mut ScopeFilter::new(&binding), &ids, LIFTED, None)
            };
            // The first run prepares the reader's statements.
            request(preview)?;
            preview.sqlite_steps_for_test(request)
        };
        fixture.store.preview(deadline, read).unwrap().1.0
    };
    let requests: [&[&str]; 4] = [
        &["own"],
        &["nobody"],
        &["foreign"],
        &["foreign", "nobody", "own", "never"],
    ];
    let few = requests.map(steps);
    fixture.write("other-scopes", |envelope| {
        for other in 0..20 {
            let digest = format!("{other:064x}");
            envelope.insert_scope(project_scope_spec(&format!("other-{other}"), &digest))?;
        }
        Ok(())
    });
    let many = requests.map(steps);
    let [own, nobody, foreign, together] = [0, 1, 2, 3].map(|at| many[at] - few[at]);
    assert_eq!(own, 0);
    assert!(nobody >= 20, "{nobody} steps");
    assert_eq!([foreign, together], [nobody, nobody]);
    assert!(few[2].abs_diff(few[1]) <= 2, "{few:?}");
    // A listing that fails, here at the last scope's set, is not run again.
    let damage = "UPDATE scope_term SET operator='set',set_values=x'' WHERE scope_id='other-19'";
    assert_eq!(fixture.registry().execute(damage, []), Ok(1));
    let [alone, together] = [requests[1], requests[3]].map(steps);
    assert!(together - alone < nobody, "{alone}, {together}");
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
    // At a tight total each walk runs in its turn. `n3` with one row loads
    // `w` forward, outside the project. `v3` under two hops loads `t`
    // forward, then reads `v2`'s link, loads `v2`, reads `v1`'s link, loads
    // `v1` and reads `v0`'s link, stopping at the bound: six rows, so `s`,
    // whose walks read none, resolves behind it. A walk run ahead of its turn
    // with its result held back spends a row these leave none for.
    fixture.insert("s", 1, a);
    assert_eq!(fixture.lookup(&["n3"], 2, 1), [ChainEntry::Absent]);
    assert_eq!(
        fixture.lookup(&["v3", "s"], 2, 6),
        [ChainEntry::Unresolved, resolved("s", "s", "s", 1, 0)]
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
    assert_eq!(
        fixture.lookup(&["t"], 4, 0),
        [resolved("t", "t", "t", 2, 0)]
    );
    fixture.insert("g", 1, scope);
    fixture.correct("g", "t", 2, scope);
    assert_eq!(
        fixture.lookup(&["t", "g"], 4, PLENTY),
        [resolved("t", "t", "t", 2, 0), resolved("g", "t", "t", 2, 0)]
    );
    assert_eq!(
        fixture.lookup(&["t"], 4, 1),
        [resolved("t", "t", "t", 2, 0)]
    );
    assert_eq!(fixture.lookup(&["t"], 4, 0), [ChainEntry::Unresolved]);
    // A total spent inside the backward read holds for the rest of the
    // request, also for `s`, whose walks read no row.
    fixture.insert("s", 1, scope);
    assert_eq!(
        fixture.lookup(&["t", "s"], 4, 1),
        [resolved("t", "t", "t", 2, 0), resolved("s", "s", "s", 1, 0)]
    );
    assert_eq!(
        fixture.lookup(&["t", "s"], 4, 0),
        [ChainEntry::Unresolved, ChainEntry::Unresolved]
    );
}

/// A survivor inserted and folded into by one commit is the successor that
/// alone corrected the folded record, as Section 7.12 rests the first id on
/// the creating commit: it takes that record's first id.
#[test]
fn a_fold_into_a_survivor_its_own_commit_inserts_takes_the_folded_first_id() {
    let fixture = Fixture::new();
    fixture.insert("g", 1, &fixture.scope_a);
    fixture.write("t+g->t", |envelope| {
        envelope.insert_decision(spec("t", 2, &fixture.scope_a))?;
        envelope.correct_decision("g", spec("t", 2, &fixture.scope_a))?;
        Ok(())
    });
    let entry = resolved("g", "t", "g", 2, 1);
    assert_eq!(
        fixture.lookup(&["t", "g"], 4, PLENTY),
        [entry.clone(), entry]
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
    let entry = resolved("c0", "c2", "c0", 3, 2);
    let single = resolved("s", "s", "s", 1, 0);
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
const S_ENTRY: &str = r#"{"state":"resolved","first_id":"s","head_id":"s","head_first_id":"s","head_revision":1,"head_hops":0,"head_live":true}"#;

/// The resolved entry of the id `e"\` plus a control character, as JSON
/// escapes it: its bytes are the encoded length, not the stored one.
const E_ENTRY: &str = r#"{"state":"resolved","first_id":"e\"\\\u0001","head_id":"e\"\\\u0001","head_first_id":"e\"\\\u0001","head_revision":1,"head_hops":0,"head_live":true}"#;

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
    let single = resolved("s", "s", "s", 1, 0);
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
    let entry = resolved(escaped, escaped, escaped, 1, 0);
    assert_eq!(
        fixture.lookup_within(&[escaped], bounds(E_ENTRY.len())),
        [entry]
    );
    assert_eq!(
        fixture.lookup_within(&[escaped], bounds(E_ENTRY.len() - 1)),
        [ChainEntry::Unresolved]
    );
}

/// A request that asks for `head_hidden` is charged the member's 19 bytes, and
/// one that does not ask is charged none and is told none: at the exact budget
/// of the entry without the member the second resolves, and the first needs
/// 19 bytes more. The fixture's decisions have no admission, so no surface
/// serves `s`, and the request that asks is told of no bound that such an id
/// meets. Rejects a lookup that says the member unasked or charges it to
/// a request that did not ask, and one that charges the asker nothing.
#[test]
fn the_member_is_said_and_charged_for_the_request_that_asks_alone() {
    let fixture = Fixture::new();
    fixture.insert("s", 1, &fixture.scope_a);
    let binding = ProjectBinding::new(&fixture.project_a);
    let entries = |reply_bytes, asked| {
        let (bounds, ids) = (
            Bounds {
                reply_bytes,
                ..LIFTED
            },
            ["s".to_string()],
        );
        let soon = Instant::now() + Duration::from_secs(5);
        let read = fixture.store.preview(soon, |preview| {
            let (mut filter, lists) = (ScopeFilter::new(&binding), ScopeListSlot::default());
            super::chain_entries(preview, &mut filter, &lists, &ids, bounds, None, asked)
        });
        read.unwrap().1
    };
    let plain = resolved("s", "s", "s", 1, 0);
    let mut said = plain.clone();
    if let ChainEntry::Resolved { head_hidden, .. } = &mut said {
        *head_hidden = true;
    }
    assert_eq!(entries(S_ENTRY.len(), false), [plain]);
    assert_eq!(entries(S_ENTRY.len() - 1, false), [ChainEntry::Unresolved]);
    assert_eq!(entries(S_ENTRY.len() + 18, true), [ChainEntry::Absent]);
    assert_eq!(entries(S_ENTRY.len() + 19, true), [said]);
}

/// The ends of a way that [`way_to`] writes: a surface serves the first alone.
const ENDS: [&str; 5] = ["served", "unadmitted", "retired", "foreign", "ring"];

/// The store's registry, for a write that its own keys and triggers refuse.
fn unchecked(fixture: &Fixture) -> rusqlite::Connection {
    let file = fixture.registry();
    for check in [
        DbConfig::SQLITE_DBCONFIG_ENABLE_FKEY,
        DbConfig::SQLITE_DBCONFIG_ENABLE_TRIGGER,
    ] {
        file.set_db_config(check, false).unwrap();
    }
    file
}

/// Leaves the link of the row of `id` in `table` as `to`, by hand: the kernel
/// writes a link once, as the id of a row.
fn link(fixture: &Fixture, table: &str, id: &str, to: Option<&[u8]>) {
    let set = format!("UPDATE {table} SET superseded_by=CAST(?1 AS TEXT) WHERE object_id=?2");
    let changed = unchecked(fixture).execute(&set, rusqlite::params![to, id]);
    assert_eq!(changed, Ok(1));
}

/// A store with the way `c0 -> c1 -> c2 -> c3`, whose `c3` no surface serves,
/// for want of an admission, or is retired, or stands in the other project, or
/// leads back to `c1` by a link written by hand.
fn way_to(end: &str) -> Fixture {
    let fixture = Fixture::new();
    let (a, b) = (&fixture.scope_a, &fixture.scope_b);
    fixture.insert("c0", 1, a);
    fixture.correct("c0", "c1", 2, a);
    fixture.correct("c1", "c2", 3, a);
    fixture.correct("c2", "c3", 4, if end == "foreign" { b } else { a });
    fixture.write(end, |envelope| {
        if end != "unadmitted" {
            let classes = (SourceClass::ExplicitUser, TaintClass::UserExplicit);
            envelope.record_admission(admission("c3", EventKind::Other, None, classes))?;
        }
        if end == "retired" {
            envelope.retire_decision("c3")?;
        }
        Ok(())
    });
    if end == "ring" {
        for table in ["object_registry", "decisions"] {
            link(&fixture, table, "c3", Some(b"c1"));
        }
    }
    fixture
}

/// What a request on project `a`'s route that asks for `head_hidden`, or does
/// not, is answered for `ids`, under a budget of five seconds as its handler
/// runs it.
fn answer(
    fixture: &Fixture,
    ids: &[&str],
    bounds: Bounds,
    asked: bool,
) -> Result<Vec<ChainEntry>, KernelError> {
    let binding = ProjectBinding::new(&fixture.project_a);
    let ids: Vec<String> = ids.iter().map(|id| (*id).to_string()).collect();
    let deadline = Instant::now() + Duration::from_secs(5);
    let budget = kernel::applicability::EvalBudget::new(Some(deadline), Default::default());
    let read = fixture.store.preview_within_budget(&budget, |preview| {
        let (mut filter, lists) = (ScopeFilter::new(&binding), ScopeListSlot::default());
        super::chain_entries(preview, &mut filter, &lists, &ids, bounds, None, asked)
    });
    read.map(|(_, entries)| entries)
}

/// A request that asks for `head_hidden` is told of damage on a way of
/// corrections where a surface serves the way's end, and of none that it is
/// not served. `c0` is asked with the link of one registry row of its way left
/// as no text, each of the four in turn. Where `c3` is served the lookup fails,
/// as it does in every case for a request that does not ask; else `c0` answers
/// as an id nobody wrote. The lookup fails too where the damage stops the read
/// that tells whether a surface serves `c3`. Rejects a lookup that fails on each
/// damaged row, one that answers a damaged record of the project's own as one
/// nobody wrote, and one that goes round a ring until its deadline.
#[test]
fn damage_on_a_way_is_told_where_the_project_is_served_its_end() {
    for end in ENDS {
        let fixture = way_to(end);
        for (id, next) in [
            ("c0", Some(&b"c1"[..])),
            ("c1", Some(b"c2")),
            ("c2", Some(b"c3")),
            ("c3", (end == "ring").then_some(b"c1")),
        ] {
            link(&fixture, "object_registry", id, Some(b"\xff"));
            let told = Err(KernelError::Io);
            let asked = match end {
                "served" => told.clone(),
                _ => Ok(vec![ChainEntry::Absent]),
            };
            // A walk that steps into the other project reads no row there.
            let unasked = match (end, id) {
                ("foreign", "c3") => Ok(vec![ChainEntry::Absent]),
                _ => told,
            };
            for (asks, expected) in [(true, asked), (false, unasked)] {
                let entries = answer(&fixture, &["c0"], LIFTED, asks);
                assert_eq!(entries, expected, "{end}, damaged at {id}, {asks}");
            }
            link(&fixture, "object_registry", id, next);
        }
    }
    let fixture = way_to("served");
    let unread = "UPDATE object_registry SET domain_id=CAST(x'ff' AS TEXT) WHERE object_id='c3'";
    assert_eq!(unchecked(&fixture).execute(unread, []), Ok(1));
    assert_eq!(
        answer(&fixture, &["c0"], LIFTED, true),
        Err(KernelError::Io)
    );
}

/// A request that asks for `head_hidden` is told of a bound where a surface
/// serves the end of the way, and of none that it is not served. `c0` is asked
/// with a hop bound that its way to `c3` passes, with a row total that the way
/// passes, with a reply that holds no entry, and behind itself, whose first
/// walk spends the total. Where `c3` is served each answers `unresolved`, as in
/// every case for a request that does not ask; else `c0` answers as an id nobody
/// wrote. Rejects a lookup that says `unresolved` of each id that meets a bound,
/// one that says so behind a spent total alone, and one that hides a bound that
/// a record of the project's own met.
#[test]
fn a_bound_on_a_way_is_told_where_the_project_is_served_its_end() {
    for end in ENDS {
        let fixture = way_to(end);
        let hops = Bounds {
            max_hops: 2,
            ..LIFTED
        };
        let rows = |rows| Bounds { rows, ..LIFTED };
        let reply = Bounds {
            reply_bytes: 1,
            ..LIFTED
        };
        for (case, before, bounds) in [
            ("hops", vec![], hops),
            ("rows", vec![], rows(2)),
            ("reply", vec![], reply),
            ("spent", vec!["c0"], rows(2)),
        ] {
            // The walks of a way with no end, or with its end in the other project, end ahead of the reply.
            if case == "reply" && matches!(end, "ring" | "foreign") {
                continue;
            }
            let ids = [before, vec!["c0"]].concat();
            for asks in [true, false] {
                let entries = answer(&fixture, &ids, bounds, asks).unwrap();
                let expected = match end {
                    "served" => ChainEntry::Unresolved,
                    _ if asks => ChainEntry::Absent,
                    _ => ChainEntry::Unresolved,
                };
                assert_eq!(entries.last(), Some(&expected), "{end}, {case}, {asks}");
            }
        }
    }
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
            [resolved(first_id, &head, "c0", revision, LINKS)],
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
        [resolved("s", "s", "s", 3, 0), ChainEntry::Unresolved]
    );
}

/// KR4: a cancelled lookup ends with its request, well short of its walk. `l0` walks `HOPS` links written by hand,
/// each a cached load of an object's row, in a lookup run as the handler runs it, as one unit of its request.
/// Cancelled a quarter into the walk, the lookup answers `unavailable` in under a twentieth of the whole walk's time
/// behind the cancel, and both readers serve again. A walk whose load is prepared anew at each hop runs each load
/// inside the progress handler's interval and walks on to its end. Each run takes a memo that has walked nothing, as
/// a daemon's has at its first lookup of a chain: the memo that walked `l0` once would answer it from a few rows.
#[tokio::test]
async fn a_lookup_cancelled_a_quarter_into_a_long_walk_ends_well_short_of_it() {
    const HOPS: usize = 40_000;
    let fixture = Fixture::new();
    let ids: Vec<String> = (0..=HOPS).map(|hop| format!("l{hop}")).collect();
    for chunk in ids.chunks(4_096) {
        fixture.write(&chunk[0], |envelope| {
            for id in chunk {
                envelope.insert_decision(spec(id, 1, &fixture.scope_a))?;
            }
            Ok(())
        });
    }
    let registry =
        rusqlite::Connection::open(fixture.dir.path().join("kernel").join("kernel.sqlite"))
            .unwrap();
    let linked = registry
        .execute(
            "UPDATE object_registry SET superseded_by='l'||(CAST(substr(object_id,2) AS INTEGER)+1)
              WHERE object_id GLOB 'l[0-9]*' AND CAST(substr(object_id,2) AS INTEGER)<?1",
            [i64::try_from(HOPS).unwrap()],
        )
        .unwrap();
    assert_eq!(linked, HOPS);
    drop(registry);
    let head = format!("l{HOPS}");
    let project = ProjectBinding::new(&fixture.project_a);
    let body = |outcome: PreparedOutcome| -> Value {
        let PreparedOutcome::Response(output) = outcome else {
            panic!("the lookup answers a kernel state");
        };
        serde_json::from_slice(&output).unwrap()
    };
    fn run<'a>(
        runner: &'a crate::transform_unit::DetachedRunner,
        store: &Arc<KernelStore>,
        project: &ProjectBinding,
        entered: Option<tokio::sync::oneshot::Sender<()>>,
    ) -> impl Future<Output = PreparedOutcome> + 'a {
        let (store, project) = (Arc::clone(store), project.clone());
        let memo = ChainMemo::new(MEMO_ENTRIES);
        super::read_unit(runner, move |budget| {
            if let Some(entered) = entered {
                let _ = entered.send(());
            }
            let (lists, ids) = (ScopeListSlot::default(), ["l0".to_string()]);
            lookup(&store, &project, &lists, &ids, false, &memo, budget)
        })
    }

    let started = Instant::now();
    let whole = body(run(&Default::default(), &fixture.store, &project, None).await);
    let walk = started.elapsed();
    assert_eq!(whole["chains"][0]["head_id"], json!(head), "{whole}");

    // The quarter is counted from the unit's start, so the cancel lands on a running walk and not on the unit's
    // check before its work.
    let runner = crate::transform_unit::DetachedRunner::default();
    let (entered, walking) = tokio::sync::oneshot::channel();
    let mut pending = std::pin::pin!(run(&runner, &fixture.store, &project, Some(entered)));
    tokio::select! {
        _ = &mut pending => panic!("the lookup answered before its walk began"),
        walking = walking => walking.unwrap(),
    }
    tokio::select! {
        _ = &mut pending => panic!("the lookup answered a quarter into its walk"),
        () = tokio::time::sleep(walk / 4) => {}
    }
    runner.cancel.cancel();
    let cancelled = Instant::now();
    let stopped = body(pending.await);
    let ran_on = cancelled.elapsed();
    assert!(
        fixture.store.readers_are_free_for_test(),
        "the cancelled lookup gave its reader back"
    );
    assert_eq!(
        stopped["state"],
        json!({"kind": "unavailable", "reason": "store_busy"})
    );
    assert!(
        ran_on * 20 < walk,
        "the cancelled walk ran on {ran_on:?}, the whole walk took {walk:?}"
    );
    for reader in 0..2 {
        assert_eq!(
            fixture.lookup(&[&head], PLENTY, PLENTY),
            [resolved(&head, &head, &head, 1, 0)],
            "reader {reader}"
        );
    }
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
    let ids: Vec<&str> = sources.iter().map(String::as_str).collect();
    fixture.across(&ids, survivor, &fixture.scope_a, || {
        fixture.write(&format!("{survivor}-merge"), |envelope| {
            for source in sources {
                envelope.correct_decision(source, spec(survivor, revision, &fixture.scope_a))?;
            }
            Ok(())
        });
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
/// id and, unless it is its own head, two for each from the head back to the
/// head's first id, so the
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
/// way included, and holds where the merge that made the id's first id and
/// the one that made the head's first id each merged few records (two here),
/// also where the latter lies off the id's way behind a fold; the rows of
/// later folds stand outside these counts. Joined inside it: `j0` is
/// corrected 507 times, `j507` and `jx` are merged into `k0`, and `k0` is
/// corrected 507 times, so `j0` stands 1,015 corrections from the head and
/// every id resolves. Joined past it: `q1015`, the head of the chain that
/// resolved from every member, and `qx` are merged into `r0`, which is
/// corrected 1,015 times. No id of the `q` chain resolves then, its first id
/// among them: `q<k>` walks `2,031 - k` hops forward, past the bound up to
/// `k = 1,006`, and from `k = 1,007` it would need `4,069 + k` rows, `2,035 +
/// k` for its forward and own backward walks and 2,034 for the head's, so its
/// walks stop at the total of 4,096 inside the head's backward walk; a merged
/// id walks 2,032 hops. A stop at the hop bound leaves `z` behind it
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
    let entry = resolved("p0", "p1024", "p0", revision, 1_024);
    for id in members("p", &[0, 1, 512, 1_016, 1_017, 1_023, 1_024]) {
        assert_eq!(lookup(&id), std::slice::from_ref(&entry), "{id}");
    }

    let revision = corrected_chain(&fixture, "m", 2, 1_024);
    let entry = resolved("m0", "m1024", "m0", revision, 1_024);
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
    let entry = resolved("q0", "q1015", "q0", revision, 1_015);
    for id in members("q", &[0, 1, 507, 1_014, 1_015]) {
        assert_eq!(lookup(&id), std::slice::from_ref(&entry), "{id}");
    }
    for id in ["qm0", "qm1"] {
        assert_eq!(
            lookup(id),
            [resolved(id, "q1015", "q0", revision, 1_015)],
            "{id}"
        );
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
        assert_eq!(
            lookup(&id),
            [resolved("j0", "k507", "k0", joined, 507)],
            "{id}"
        );
    }
    assert_eq!(lookup("jx"), [resolved("jx", "k507", "k0", joined, 507)]);
    for id in members("k", &[0, 254, 507]) {
        assert_eq!(
            lookup(&id),
            [resolved("k0", "k507", "k0", joined, 507)],
            "{id}"
        );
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
    let behind = resolved("z", "z", "z", 1, 0);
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
            [resolved(first_id, "r1015", "r0", revision, 1_015)],
            "{id} with the bounds lifted"
        );
    }
    for id in members("r", &[0, 1_014, 1_015]) {
        assert_eq!(
            lookup(&id),
            [resolved("r0", "r1015", "r0", revision, 1_015)],
            "{id}"
        );
    }
}

/// `resolved` with a head that is not live.
fn retired(
    first_id: &str,
    head_id: &str,
    head_first_id: &str,
    revision: i64,
    hops: usize,
) -> ChainEntry {
    ChainEntry::Resolved {
        first_id: first_id.to_string(),
        head_id: head_id.to_string(),
        head_first_id: head_first_id.to_string(),
        head_revision: revision,
        head_hops: hops,
        head_live: false,
        head_hidden: false,
        caution: None,
    }
}

const LIFTED: Bounds = Bounds {
    max_hops: PLENTY,
    rows: PLENTY,
    reply_bytes: PLENTY,
};

/// A chain walked once is replayed from the memo, and what happened to its
/// head since is found from there: a correction of the head the memo holds
/// leads to the new head, and a retirement shows in `head_live`. Each lookup
/// names the first id, the head and a member between, and the memo replays a
/// walk for each.
#[test]
fn a_head_corrected_or_retired_since_its_chain_was_walked_is_found() {
    let fixture = Fixture::new();
    three_links(&fixture);
    let ids = ["c0", "c3", "c1"];
    assert_eq!(
        fixture.replays(&["c0"]),
        0,
        "nothing is known before a walk"
    );
    assert_eq!(
        fixture.lookup(&ids, PLENTY, PLENTY),
        vec![resolved("c0", "c3", "c0", 4, 3); 3]
    );
    for id in ids {
        assert!(fixture.replays(&[id]) > 0, "{id} is replayed");
    }

    fixture.correct("c3", "c4", 5, &fixture.scope_a);
    for id in ids {
        assert!(fixture.replays(&[id]) > 0, "{id} walks on from c3");
    }
    assert_eq!(
        fixture.lookup(&ids, PLENTY, PLENTY),
        vec![resolved("c0", "c4", "c0", 5, 4); 3]
    );

    fixture.write("retire", |envelope| {
        envelope.retire_decision("c4")?;
        Ok(())
    });
    for id in ids {
        assert!(
            fixture.replays(&[id]) > 0,
            "{id} is replayed to the retired head"
        );
    }
    assert_eq!(
        fixture.lookup(&ids, PLENTY, PLENTY),
        vec![retired("c0", "c4", "c0", 5, 4); 3]
    );
}

/// A head corrected since it was looked up is replayed from the head the
/// memo knows, also where only heads are ever asked, as a Find asks: the new
/// head's backward walk steps onto the old head and takes its walk from
/// there. The row total is spent to the row: `c4` reads its one linked row,
/// steps onto `c3` for one row and is charged the six rows the walk from
/// `c3` reads, 8 in all, and with 7 it and the id behind it answer
/// `unresolved`.
#[test]
fn a_new_head_is_replayed_from_the_head_the_memo_knows() {
    let fixture = Fixture::new();
    three_links(&fixture);
    fixture.insert("z", 9, &fixture.scope_a);
    assert_eq!(
        fixture.lookup(&["c3"], PLENTY, PLENTY),
        [resolved("c0", "c3", "c0", 4, 3)]
    );
    fixture.correct("c3", "c4", 5, &fixture.scope_a);
    assert_eq!(
        fixture.lookup(&["c4", "z"], PLENTY, 7),
        [ChainEntry::Unresolved, ChainEntry::Unresolved]
    );
    let rows = |rows| Bounds { rows, ..LIFTED };
    assert_eq!(
        fixture.lookup_on(&fixture.project_a, &["c4", "z"], rows(8)),
        (
            vec![
                resolved("c0", "c4", "c0", 5, 4),
                resolved("z", "z", "z", 9, 0)
            ],
            1
        )
    );
}

/// A lookup that the memo replays to a head and that walks on over a link
/// added since spends the row total to the row. `c0` walks four hops to `c4`
/// and the head's backward walk reads eight rows, twelve in all: with eleven
/// it and the id behind it answer `unresolved`, with twelve both resolve, and
/// the memo replays the walk to `c3` and the walk back from `c3`.
#[test]
fn a_replay_that_walks_on_spends_the_rows_the_walk_spends() {
    let fixture = Fixture::new();
    three_links(&fixture);
    fixture.insert("z", 9, &fixture.scope_a);
    assert_eq!(
        fixture.lookup(&["c0"], PLENTY, PLENTY),
        [resolved("c0", "c3", "c0", 4, 3)]
    );
    fixture.correct("c3", "c4", 5, &fixture.scope_a);
    assert_eq!(
        fixture.lookup(&["c0", "z"], PLENTY, 11),
        [ChainEntry::Unresolved, ChainEntry::Unresolved]
    );
    let rows = |rows| Bounds { rows, ..LIFTED };
    assert_eq!(
        fixture.lookup_on(&fixture.project_a, &["c0", "z"], rows(12)),
        (
            vec![
                resolved("c0", "c4", "c0", 5, 4),
                resolved("z", "z", "z", 9, 0)
            ],
            2
        )
    );
}

/// A row folded into a live head after its backward walk was learned is
/// read and charged by the replay: `s1` reads its two linked rows and is
/// charged the one row of its remembered walk, three in all, where it read
/// two before the fold.
#[test]
fn a_fold_into_a_head_after_its_walk_was_learned_is_charged() {
    let fixture = Fixture::new();
    let scope = &fixture.scope_a;
    fixture.insert("s0", 1, scope);
    fixture.correct("s0", "s1", 2, scope);
    fixture.insert("t", 1, scope);
    fixture.insert("z", 9, scope);
    let entries = vec![
        resolved("s0", "s1", "s0", 2, 1),
        resolved("z", "z", "z", 9, 0),
    ];
    let rows = |rows| Bounds { rows, ..LIFTED };
    let ids = ["s1", "z"];
    assert_eq!(
        fixture.lookup_on(&fixture.project_a, &ids, rows(2)),
        (entries.clone(), 0)
    );
    fixture.correct("t", "s1", 2, scope);
    assert_eq!(
        fixture.lookup(&ids, PLENTY, 2),
        [ChainEntry::Unresolved, ChainEntry::Unresolved]
    );
    assert_eq!(
        fixture.lookup_on(&fixture.project_a, &ids, rows(3)),
        (entries, 1)
    );
}

/// A head the memo holds is folded into a survivor of another chain: the
/// lookup walks on into that chain and answers its head and that head's first
/// id, as a walk from the named id does.
#[test]
fn a_head_folded_into_another_chain_since_it_was_walked_leads_there() {
    let fixture = Fixture::new();
    let scope = &fixture.scope_a;
    three_links(&fixture);
    fixture.insert("s0", 5, scope);
    fixture.correct("s0", "s1", 6, scope);
    assert_eq!(
        fixture.lookup(&["c0", "c2", "s0"], PLENTY, PLENTY),
        [
            resolved("c0", "c3", "c0", 4, 3),
            resolved("c0", "c3", "c0", 4, 3),
            resolved("s0", "s1", "s0", 6, 1)
        ]
    );
    fixture.correct("c3", "s1", 6, scope);
    assert!(fixture.replays(&["c0"]) > 0);
    assert_eq!(
        fixture.lookup(&["c0", "c2", "c3", "s0"], PLENTY, PLENTY),
        [
            resolved("c0", "s1", "s0", 6, 1),
            resolved("c0", "s1", "s0", 6, 1),
            resolved("c0", "s1", "s0", 6, 1),
            resolved("s0", "s1", "s0", 6, 1)
        ]
    );
}

/// The memo holds a bounded number of facts and gives up the oldest learned,
/// whether or not it was replayed since: with room for two facts of each
/// kind, `x` and `y` are learned, `x` is replayed, and learning `z` gives up
/// `x`, not `y`; both are read as held first, so a read keeps no fact longer.
#[test]
fn the_memo_gives_up_its_oldest_learned_facts_at_its_capacity() {
    let fixture = Fixture::with_memo_of(2);
    let scope = &fixture.scope_a;
    for (label, revision) in [("x", 1), ("y", 3), ("z", 5)] {
        let (first, head) = (format!("{label}0"), format!("{label}1"));
        fixture.insert(&first, revision, scope);
        fixture.correct(&first, &head, revision + 1, scope);
    }
    let holds = |label: &str| {
        let (first, head) = (format!("{label}0"), format!("{label}1"));
        fixture.holds(&fixture.project_a, &first, &head)
    };
    assert_eq!(fixture.replays(&["x0"]), 0);
    assert_eq!(fixture.replays(&["y0"]), 0);
    assert_eq!([holds("x"), holds("y")], [(true, true); 2]);
    assert!(fixture.replays(&["x0"]) > 0, "x0 is replayed while held");
    assert_eq!(
        fixture.lookup(&["z0"], PLENTY, PLENTY),
        [resolved("z0", "z1", "z0", 6, 1)]
    );
    assert_eq!(
        [holds("x"), holds("y"), holds("z")],
        [(false, false), (true, true), (true, true)]
    );
    assert_eq!(fixture.replays(&["x0"]), 0, "x0 walks again");
    assert_eq!(
        fixture.lookup(&["x0", "y0", "z0"], PLENTY, PLENTY),
        [
            resolved("x0", "x1", "x0", 2, 1),
            resolved("y0", "y1", "y0", 4, 1),
            resolved("z0", "z1", "z0", 6, 1)
        ]
    );
}

/// A fact is kept under the project whose route walked it: project `b`'s
/// route holds nothing of a chain that project `a`'s route walked, and
/// answers `absent` for its ids as before.
#[test]
fn a_walk_of_one_project_is_not_replayed_on_another_projects_route() {
    let fixture = Fixture::new();
    three_links(&fixture);
    let ids = ["c0", "c3"];
    fixture.lookup(&ids, PLENTY, PLENTY);
    assert!(fixture.replays(&ids) > 0);
    assert_eq!(fixture.holds(&fixture.project_a, "c0", "c3"), (true, true));
    assert_eq!(
        fixture.holds(&fixture.project_b, "c0", "c3"),
        (false, false)
    );
    assert_eq!(
        fixture.lookup_on(&fixture.project_b, &ids, LIFTED),
        (vec![ChainEntry::Absent; 2], 0)
    );
}

/// A restore installs another history, and the memo gives up what it learned
/// under the one before: after a restore to a backup taken before a
/// correction, the memo holds neither fact of the abandoned history, the
/// lookup answers the restored chain's head and replays nothing, and it
/// learns again.
#[test]
fn a_restore_empties_the_memo() {
    let fixture = Fixture::new();
    three_links(&fixture);
    let backups = tempfile::tempdir().unwrap();
    std::fs::set_permissions(
        backups.path(),
        <std::fs::Permissions as std::os::unix::fs::PermissionsExt>::from_mode(0o700),
    )
    .unwrap();
    let backup = fixture
        .store
        .backup(kernel::BackupRequest {
            destination_directory: backups.path().to_path_buf(),
            deadline: Instant::now() + Duration::from_secs(30),
            capture_pin_expires_at: None,
        })
        .unwrap();
    fixture.correct("c3", "c4", 5, &fixture.scope_a);
    assert_eq!(
        fixture.lookup(&["c0", "c3"], PLENTY, PLENTY),
        vec![resolved("c0", "c4", "c0", 5, 4); 2]
    );
    assert_eq!(fixture.holds(&fixture.project_a, "c0", "c4"), (true, true));
    fixture.store.restore(&backup.destination_path).unwrap();
    assert_eq!(
        fixture.holds(&fixture.project_a, "c0", "c4"),
        (false, false)
    );
    assert_eq!(
        fixture.lookup_on(&fixture.project_a, &["c0"], LIFTED),
        (vec![resolved("c0", "c3", "c0", 4, 3)], 0)
    );
    assert!(fixture.replays(&["c0"]) > 0);
}

/// A request reads and learns facts only while the memo stands in the
/// history the request reads. A second store holds the same project with `c2`
/// as the head of `c0`'s chain, where the fixture's holds `c2` as an object of
/// its own. A request on the fixture's store takes the memo; a lookup on the
/// second store then moves the memo to that store's history and learns `c2`
/// ahead of `c0`. The first request replays nothing of it, answers `c1`, and
/// leaves none of its own walk in the memo: the second store's history holds
/// no backward walk of `c1` afterwards. Its handle reads neither fact of the
/// second history, and a member ahead it learns under `d0`, a first id that
/// history lacks, is not kept there. A handle taken for a preview of the
/// second store, whose tip is the fixture's, is no memo of a lookup on the
/// fixture's preview: that lookup walks, and learns nothing into its history.
#[test]
fn a_request_reads_and_learns_no_fact_under_another_history() {
    let fixture = Fixture::new();
    let other = tempfile::tempdir().unwrap();
    let second = KernelStore::open(other.path().join("kernel")).unwrap();
    let write = |store: &KernelStore,
                 key: &str,
                 work: &dyn Fn(&mut Envelope<'_>) -> Result<(), KernelError>| {
        store
            .commit(intent(key), |envelope| {
                work(envelope)?;
                Ok(String::new())
            })
            .unwrap();
    };
    let mut second_scope = String::new();
    second
        .commit(intent("scopes"), |envelope| {
            ensure_domain(envelope, DOMAIN)?;
            second_scope = ensure_route_scope(envelope, &fixture.project_a)?.1;
            Ok(String::new())
        })
        .unwrap();
    for (store, scope, chained) in [
        (&*fixture.store, &fixture.scope_a, false),
        (&second, &second_scope, true),
    ] {
        write(store, "c0", &|envelope| {
            envelope.insert_decision(spec("c0", 1, scope)).map(drop)
        });
        write(store, "c1", &|envelope| {
            envelope
                .correct_decision("c0", spec("c1", 2, scope))
                .map(drop)
        });
        write(store, "c2", &|envelope| {
            if chained {
                envelope
                    .correct_decision("c1", spec("c2", 3, scope))
                    .map(drop)
            } else {
                envelope.insert_decision(spec("c2", 3, scope)).map(drop)
            }
        });
    }
    let binding = ProjectBinding::new(&fixture.project_a);
    let ids = ["c0".to_string()];
    let deadline = Instant::now() + Duration::from_secs(5);
    let lookup = |memo: &ProjectMemo<'_>, preview: &Preview<'_>| {
        let mut filter = ScopeFilter::new(&binding);
        let entries = chain_entries(preview, &mut filter, &ids, LIFTED, Some(memo)).unwrap();
        (entries, memo.replays())
    };
    let on_second = || {
        second
            .preview(deadline, |preview| {
                Ok(lookup(&fixture.memo.of(&binding, preview), preview))
            })
            .unwrap()
            .1
    };
    let chained = vec![resolved("c0", "c2", "c0", 3, 2)];
    let first = fixture
        .store
        .preview(deadline, |preview| {
            let memo = fixture.memo.of(&binding, preview);
            assert_eq!(on_second(), (chained.clone(), 0));
            assert_eq!(
                on_second(),
                (chained.clone(), 2),
                "the second store's lookup is replayed"
            );
            assert!(memo.ahead("c0").is_none() && memo.back("c2").is_none());
            let lacking = super::Ahead {
                to: "d1".to_string(),
                hops: 1,
                known_at: 0,
                scopes: Vec::new(),
            };
            memo.learn_ahead("d0", lacking);
            Ok(lookup(&memo, preview))
        })
        .unwrap()
        .1;
    assert_eq!(first, (vec![resolved("c0", "c1", "c0", 2, 1)], 0));
    let held = second
        .preview(deadline, |preview| {
            let memo = fixture.memo.of(&binding, preview);
            Ok([
                memo.ahead("c0").is_some(),
                memo.back("c2").is_some(),
                memo.back("c1").is_some(),
            ])
        })
        .unwrap()
        .1;
    assert_eq!(
        held,
        [true, true, false],
        "the second history keeps its facts and gains none"
    );
    assert_eq!(second.tip().unwrap(), fixture.store.tip().unwrap());
    let crossed = second
        .preview(deadline, |other| {
            let memo = fixture.memo.of(&binding, other);
            let walk = |preview: &mut Preview<'_>| Ok(lookup(&memo, preview));
            let walked = fixture.store.preview(deadline, walk)?.1;
            let learned = memo.ahead("d0").is_some() || memo.back("c1").is_some();
            Ok((walked, learned))
        })
        .unwrap()
        .1;
    assert_eq!(
        crossed,
        ((vec![resolved("c0", "c1", "c0", 2, 1)], 0), false)
    );
}

/// What the memo keeps is bounded in bytes as well as in number: a fact
/// that would hold an id of more than `MEMO_ID_BYTES` bytes, or that rests on
/// more than `MEMO_SCOPES` scopes, is not kept, and its lookup is answered
/// all the same; a fact at each bound is kept. The first id and the head are
/// sized together and apart: a fact holds one as its key, the other as its
/// value. The member that `u2`'s lookup learns ahead of `u0` rests on the
/// scope of every member from `u0` on, though its forward walk steps onto
/// `u3` alone: once the scope of `u2`, or of `u1`, names another project, the
/// lookup of `u0` answers `absent` at three rows and `z` behind it resolves,
/// where a replay to `u3` would spend the three. It answers so too once the
/// terms of `u3`'s scope do not load: `u3` is read behind the scopes' test,
/// and once those of `u1`'s scope do not load while it names the other
/// project. Once that scope names the project again, it fails as the walk
/// does, at one row, at two, and at three, where a replay would fit.
#[test]
fn a_fact_past_the_memos_id_length_or_scope_count_is_not_kept() {
    let fixture = Fixture::new();
    for (label, id, to) in [("k", 0, 0), ("l", 1, 1), ("m", 0, 1), ("n", 1, 0)] {
        let (id, to, kept) = (MEMO_ID_BYTES + id, MEMO_ID_BYTES + to, id + to == 0);
        let first = format!("{label}{}", "0".repeat(id - 1));
        let head = format!("{label}{}", "1".repeat(to - 1));
        kernel::earlier_build_ids::admit(|| {
            fixture.insert(&first, 1, &fixture.scope_a);
            fixture.correct(&first, &head, 2, &fixture.scope_a);
        });
        assert_eq!(
            fixture.lookup(&[&first], PLENTY, PLENTY),
            [resolved(&first, &head, &first, 2, 1)]
        );
        assert_eq!(
            fixture.holds(&fixture.project_a, &first, &head),
            (kept, kept),
            "ids of {id} and {to} bytes"
        );
    }

    let digest = ProjectBinding::new(&fixture.project_a).digest().to_string();
    fixture.write("more-scopes", |envelope| {
        for index in 0..6 {
            envelope.insert_scope(project_scope_spec(&format!("scope-{index}"), &digest))?;
        }
        Ok(())
    });
    for (label, scopes, kept) in [("u", MEMO_SCOPES, true), ("v", MEMO_SCOPES + 2, false)] {
        let id = |index: usize| format!("{label}{index}");
        fixture.insert(&id(0), 1, "scope-0");
        for index in 1..scopes {
            let revision = index as i64 + 1;
            fixture.correct(
                &id(index - 1),
                &id(index),
                revision,
                &format!("scope-{index}"),
            );
        }
        let head = id(scopes - 1);
        assert_eq!(
            fixture.lookup(&[&id(2)], PLENTY, PLENTY),
            [resolved(&id(0), &head, &id(0), scopes as i64, scopes - 1)]
        );
        assert_eq!(
            fixture.holds(&fixture.project_a, &id(0), &head),
            (kept, kept),
            "{scopes} scopes"
        );
    }

    fixture.insert("z", 9, "scope-0");
    let outside = [ChainEntry::Absent, resolved("z", "z", "z", 9, 0)];
    let term = "UPDATE scope_term SET exact_value=?1 WHERE scope_id=?2";
    let other = ProjectBinding::new(&fixture.project_b).digest().to_string();
    for (away, home) in [("scope-2", "scope-1"), ("scope-1", "scope-2")] {
        let registry = fixture.registry();
        registry.execute(term, [other.as_str(), away]).unwrap();
        registry.execute(term, [digest.as_str(), home]).unwrap();
        assert_eq!(fixture.lookup(&["u0", "z"], PLENTY, 3), outside, "{away}");
    }
    let damage = "UPDATE scope_term SET set_values=IIF(scope_id=?1,x'00',NULL) WHERE scope_id>'s'";
    fixture.registry().execute(damage, ["scope-3"]).unwrap();
    assert_eq!(fixture.lookup(&["u0", "z"], PLENTY, PLENTY), outside);
    fixture.registry().execute(damage, ["scope-1"]).unwrap();
    // `u1`'s scope names the other project here, which settles `u0` though the scope does not load.
    assert_eq!(fixture.lookup(&["u0", "z"], PLENTY, PLENTY), outside);
    fixture
        .registry()
        .execute(term, [digest.as_str(), "scope-1"])
        .unwrap();
    let (binding, asked) = (ProjectBinding::new(&fixture.project_a), ["u0".to_string()]);
    let deadline = Instant::now() + Duration::from_secs(5);
    let read = |preview: &mut Preview<'_>| {
        let memo = fixture.memo.of(&binding, preview);
        Ok([1, 2, 3].map(|rows| {
            let (mut filter, bounds) = (ScopeFilter::new(&binding), Bounds { rows, ..LIFTED });
            chain_entries(preview, &mut filter, &asked, bounds, Some(&memo)).err()
        }))
    };
    let failed = fixture.store.preview(deadline, read).unwrap().1;
    assert_eq!(failed, [Some(KernelError::CorruptCanonicalRow); 3]);
}

/// The scopes a remembered walk tested are tested again in every request,
/// from the terms the request's snapshot holds. `f1` stands under a scope of
/// its own that names the project and is folded into `g`, so only the forward
/// walk from `f0` steps onto it; `d0` stands under the same scope, two links
/// behind `d2`, so the backward replay from `d2` does not read it. Once that
/// scope's term names another project, the lookups of `f0` and `d2` answer
/// `absent` and replay nothing, as a walk does.
#[test]
fn a_scope_that_no_longer_names_the_project_ends_a_replay() {
    let fixture = Fixture::new();
    let scope = &fixture.scope_a;
    let digest = |project: &Path| ProjectBinding::new(project).digest().to_string();
    fixture.write("own-scope", |envelope| {
        let own = project_scope_spec("scope-own", &digest(&fixture.project_a));
        envelope.insert_scope(own)?;
        Ok(())
    });
    fixture.insert("f0", 1, scope);
    fixture.correct("f0", "f1", 2, "scope-own");
    fixture.insert("g", 3, scope);
    fixture.correct("f1", "g", 3, scope);
    fixture.insert("d0", 1, "scope-own");
    fixture.correct("d0", "d1", 2, scope);
    fixture.correct("d1", "d2", 3, scope);
    let ids = ["f0", "d2"];
    assert_eq!(
        fixture.lookup(&ids, PLENTY, PLENTY),
        [
            resolved("f0", "g", "g", 3, 0),
            resolved("d0", "d2", "d0", 3, 2)
        ]
    );
    assert_eq!(fixture.replays(&ids), 2);
    let moved = fixture
        .registry()
        .execute(
            "UPDATE scope_term SET exact_value=?1 WHERE scope_id='scope-own'",
            [digest(&fixture.project_b)],
        )
        .unwrap();
    assert_eq!(moved, 1);
    assert_eq!(
        fixture.lookup_on(&fixture.project_a, &ids, LIFTED),
        (vec![ChainEntry::Absent; 2], 0)
    );
}

/// The member ahead of a first id is learned at its hops from that first id,
/// also from a lookup that names a member past it: `c1`'s lookup learns `c3`
/// three hops ahead of `c0`. The lookup of `c0` is then charged three rows
/// for the walk to `c3` and six for the head's walk back, nine in all, and
/// with eight it and the id behind it answer `unresolved`.
#[test]
fn a_member_ahead_is_learned_at_its_hops_from_the_first_id() {
    let fixture = Fixture::new();
    three_links(&fixture);
    fixture.insert("z", 9, &fixture.scope_a);
    assert_eq!(
        fixture.lookup(&["c1"], PLENTY, PLENTY),
        [resolved("c0", "c3", "c0", 4, 3)]
    );
    assert_eq!(
        fixture.lookup(&["c0", "z"], PLENTY, 8),
        [ChainEntry::Unresolved, ChainEntry::Unresolved]
    );
    let rows = |rows| Bounds { rows, ..LIFTED };
    assert_eq!(
        fixture.lookup_on(&fixture.project_a, &["c0", "z"], rows(9)),
        (
            vec![
                resolved("c0", "c3", "c0", 4, 3),
                resolved("z", "z", "z", 9, 0)
            ],
            2
        )
    );
}

/// The kernel's read of an object's predecessors hands the predecessors of
/// one read that share a scope one copy of it, so a wide merge holds its
/// scope once, and charges one row for each linked row, a later fold among
/// them.
#[test]
fn the_predecessors_of_one_read_share_their_scope() {
    let fixture = Fixture::new();
    let scope = &fixture.scope_a;
    let sources: Vec<String> = (0..3).map(|index| format!("m{index}")).collect();
    for source in &sources {
        fixture.insert(source, 1, scope);
    }
    merge(&fixture, &sources, "m", 2);
    fixture.insert("late", 1, scope);
    fixture.correct("late", "m", 2, scope);
    let (rows, predecessors) = fixture
        .store
        .preview(Instant::now() + Duration::from_secs(5), |preview| {
            let created = preview.supersession_row("m")?.unwrap().created_commit_seq;
            let mut rows = 10;
            let read = preview.supersession_predecessors("m", Some(created), &mut rows)?;
            Ok((rows, read))
        })
        .unwrap()
        .1;
    let kernel::SupersessionPredecessors::Read(predecessors) = predecessors else {
        panic!("ten rows cover four linked rows");
    };
    assert_eq!(rows, 6, "four linked rows are charged");
    let ids: Vec<&str> = predecessors
        .iter()
        .map(|predecessor| predecessor.object_id.as_str())
        .collect();
    assert_eq!(ids, ["m0", "m1", "m2"]);
    let shared = predecessors[0].scope_id.as_ref().unwrap();
    assert_eq!(&**shared, scope.as_str());
    for predecessor in &predecessors {
        let held = predecessor.scope_id.as_ref().unwrap();
        assert!(std::sync::Arc::ptr_eq(held, shared));
    }
}

/// The rows a replay reads are scope-tested as a walk tests them: the member
/// the memo holds ahead, and the predecessors of the object a backward replay
/// starts at. No kernel writer changes the scope a typed row names; here one
/// is changed by hand. `c1`, the head `c0`'s lookup is replayed to, and `d1`,
/// the predecessor `d2`'s backward walk steps onto first, are given project
/// `b`'s scope, and each lookup answers `absent` with the memo as without it.
/// So does the lookup of `m`, merged from `m0` and `m1`, once `m1` is given
/// that scope. A row a replay does not read is outside what the memo sees.
#[test]
fn a_replay_scope_tests_the_rows_it_reads() {
    let fixture = Fixture::new();
    let scope = &fixture.scope_a;
    fixture.insert("c0", 1, scope);
    fixture.correct("c0", "c1", 2, scope);
    fixture.insert("d0", 1, scope);
    fixture.correct("d0", "d1", 2, scope);
    fixture.correct("d1", "d2", 3, scope);
    assert_eq!(
        fixture.lookup(&["c0", "d2"], PLENTY, PLENTY),
        [
            resolved("c0", "c1", "c0", 2, 1),
            resolved("d0", "d2", "d0", 3, 2)
        ]
    );
    assert_eq!(fixture.replays(&["c0", "d2"]), 3);
    let moved = fixture
        .registry()
        .execute(
            "UPDATE decisions SET scope_id=?1 WHERE object_id IN ('c1','d1')",
            [&fixture.scope_b],
        )
        .unwrap();
    assert_eq!(moved, 2);
    assert_eq!(
        fixture.lookup_on(&fixture.project_a, &["c0", "d2"], LIFTED),
        (vec![ChainEntry::Absent; 2], 0)
    );
    let sources = ["m0".to_string(), "m1".to_string()];
    for source in &sources {
        fixture.insert(source, 1, scope);
    }
    merge(&fixture, &sources, "m", 2);
    assert_eq!([fixture.replays(&["m"]), fixture.replays(&["m"])], [0, 1]);
    let retag = "UPDATE decisions SET scope_id=?1 WHERE object_id='m1'";
    let registry = fixture.registry();
    registry.execute(retag, [&fixture.scope_b]).unwrap();
    let asked = fixture.lookup_on(&fixture.project_a, &["m"], LIFTED);
    assert_eq!(asked, (vec![ChainEntry::Absent], 0));
}

/// A backward walk asks the memo about the object it stands on through its
/// 64th hop and not at its 65th. With heads alone asked, as a Find asks, the
/// head 64 corrections past the one the memo knows is replayed; at 65 it walks.
#[test]
fn a_head_64_corrections_past_the_known_head_is_replayed_and_one_65_past_walks() {
    let fixture = Fixture::new();
    for (label, past, replays) in [("p", 64, 1), ("q", 65, 0)] {
        let id = |link: usize| format!("{label}{link}");
        let (known, scope) = (corrected_chain(&fixture, label, 0, 1), &fixture.scope_a);
        assert_eq!(fixture.replays(&[&id(1)]), 0);
        for link in 2..=past + 1 {
            fixture.correct(&id(link - 1), &id(link), known + link as i64, scope);
        }
        assert_eq!(fixture.replays(&[&id(past + 1)]), replays, "{past} past");
    }
}

/// A reader of an older snapshot does not take a member the memo learned
/// from a newer one. `c1` is folded into `s`, which is older than the fold,
/// while a reader holds the snapshot before it; a lookup at the tip then
/// learns `s` as the member ahead of `c0`. The older reader still holds `s`
/// but not the link into it, and answers `c1` as the head, with the memo as
/// without it.
#[test]
fn a_reader_of_an_older_snapshot_walks_past_what_a_newer_one_learned() {
    let fixture = Fixture::new();
    let scope = &fixture.scope_a;
    fixture.insert("c0", 1, scope);
    fixture.correct("c0", "c1", 2, scope);
    fixture.insert("s", 3, scope);
    let before = vec![resolved("c0", "c1", "c0", 2, 1)];
    assert_eq!(fixture.lookup(&["c0"], PLENTY, PLENTY), before);
    let ids = ["c0".to_string()];
    let binding = ProjectBinding::new(&fixture.project_a);
    let older = fixture
        .store
        .preview(Instant::now() + Duration::from_secs(5), |older| {
            fixture.correct("c1", "s", 3, scope);
            assert_eq!(
                fixture.lookup(&["c0"], PLENTY, PLENTY),
                [resolved("c0", "s", "s", 3, 0)]
            );
            assert!(
                fixture.replays(&["c0"]) > 0,
                "the tip's reader is replayed to s"
            );
            let memo = fixture.memo.of(&binding, older);
            let mut entries = Vec::new();
            for memo in [None, Some(&memo)] {
                let mut filter = ScopeFilter::new(&binding);
                entries.push(chain_entries(older, &mut filter, &ids, LIFTED, memo)?);
            }
            Ok(entries)
        })
        .unwrap()
        .1;
    assert_eq!(older, [before.clone(), before]);
}

/// One step of a random history: a write the kernel may refuse, or a lookup.
#[derive(Debug, Clone)]
enum Step {
    /// A new object, in project `b`'s scope where `foreign`.
    Insert {
        foreign: bool,
    },
    /// A correction of the first correctable object from the `of`-th newest on.
    Correct {
        of: usize,
        foreign: bool,
    },
    /// A fold of the `of`-th newest object into the `into`-th newest.
    Fold {
        of: usize,
        into: usize,
    },
    /// A merge of the two or three newest objects from `of` on into a new one.
    Merge {
        of: usize,
        sources: usize,
    },
    Retire {
        of: usize,
    },
    /// By hand, the scope `tag-<tag>` names project `b` where `away`, else `a`.
    Move {
        tag: usize,
        away: bool,
    },
    /// An admission event, one of the kernel's from `verify` on, for the
    /// `of`-th newest object: a live head is labeled, stale, disputed or hidden.
    Mark {
        of: usize,
        event: kernel::EventKind,
    },
    /// A lookup of the `ids`-th newest objects, counted round the written ones,
    /// an id never written for the twelfth, on project `b`'s route where
    /// `on_b`.
    Lookup {
        ids: Vec<usize>,
        max_hops: usize,
        rows: usize,
        on_b: bool,
    },
}

fn steps() -> impl proptest::strategy::Strategy<Value = Vec<Step>> {
    use proptest::prelude::*;
    let near = 0..6usize;
    let bound = |tight: std::ops::Range<usize>| prop_oneof![tight, Just(PLENTY)];
    let step = prop_oneof![
        2 => (0..8u8).prop_map(|roll| Step::Insert { foreign: roll == 0 }),
        6 => (near.clone(), 0..24u8)
            .prop_map(|(of, roll)| Step::Correct { of, foreign: roll == 0 }),
        2 => (near.clone(), near.clone()).prop_map(|(of, into)| Step::Fold { of, into }),
        1 => (near.clone(), 2..4usize).prop_map(|(of, sources)| Step::Merge { of, sources }),
        1 => (1..3usize, 0..8u8).prop_map(|(tag, roll)| Step::Move { tag, away: roll == 0 }),
        2 => (near.clone(), proptest::sample::select(&kernel::EventKind::ALL[7..]))
            .prop_map(|(of, event)| Step::Mark { of, event }),
        1 => near.prop_map(|of| Step::Retire { of }),
        10 => (
            proptest::collection::vec(0..12usize, 1..6),
            bound(0..7),
            bound(0..40),
            (0..12u8).prop_map(|roll| roll == 0)
        )
            .prop_map(|(ids, max_hops, rows, on_b)| Step::Lookup { ids, max_hops, rows, on_b }),
    ];
    proptest::collection::vec(step, 40..100)
}

/// The lookups of the random histories that walked with nothing replayed,
/// and those that replayed a fact of the memo.
static LOOKUPS: [AtomicUsize; 2] = [AtomicUsize::new(0), AtomicUsize::new(0)];

/// The random histories below hold at least 2,000 lookups, a third of them or
/// more replay a fact of the memo, and the test's output states both counts.
#[test]
fn with_the_memo_and_without_every_lookup_of_a_random_history_agrees() {
    every_lookup_of_a_random_history_agrees();
    let [walked, replayed] = [0, 1].map(|kind| LOOKUPS[kind].load(Ordering::Relaxed));
    println!("{replayed} lookups replayed a fact of the memo and {walked} walked");
    assert!(replayed + walked >= 2_000 && 3 * replayed >= replayed + walked);
}

proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig::with_cases(128))]

    /// Over random histories of inserts, corrections, folds, merges and
    /// retirements in two projects, every lookup answers the same with the
    /// memo, which lives across the whole history, as with none, under hop
    /// bounds and row totals small enough to decide entries, and with a memo
    /// that holds one, two or five facts of each kind, or the daemon's
    /// number. The comparison is the fixture's; a write the kernel refuses
    /// changes nothing. Project `a`'s objects stand under three scopes in
    /// turn, which the members of a chain and the sources of a merge
    /// interleave; two of them stop naming the project and name it again, and
    /// heads are labeled, stale, disputed and hidden, between lookups. Each
    /// lookup runs at the generated row total, at the rows the walk charges
    /// and at one row less, in an order that turns.
    fn every_lookup_of_a_random_history_agrees(
        steps in steps(),
        capacity in proptest::sample::select(vec![1, 2, 5, MEMO_ENTRIES]),
    ) {
        let fixture = Fixture::with_memo_of(capacity);
        let digest = |project: &Path| ProjectBinding::new(project).digest().to_string();
        fixture.write("tags", |envelope| {
            for tag in ["tag-1", "tag-2"] {
                envelope.insert_scope(project_scope_spec(tag, &digest(&fixture.project_a)))?;
            }
            Ok(())
        });
        fixture.insert("o0", 0, &fixture.scope_a);
        let mut ids = vec!["o0".to_string()];
        let nth = |ids: &[String], back: usize| ids.iter().rev().nth(back).cloned();
        for (revision, step) in (1..).zip(steps) {
            let local = [fixture.scope_a.as_str(), "tag-1", "tag-2"][revision as usize % 3];
            let scope = |foreign| if foreign { fixture.scope_b.as_str() } else { local };
            let fresh = format!("o{revision}");
            let written = match step {
                Step::Insert { foreign } => fixture
                    .try_write(|envelope| envelope.insert_decision(spec(&fresh, revision, scope(foreign))).map(drop)),
                Step::Correct { of, foreign } => (of..of + 6).filter_map(|back| nth(&ids, back)).any(|of| {
                    let correction = spec(&fresh, revision, scope(foreign));
                    fixture.across(&[&of], &fresh, scope(foreign), || {
                        fixture.try_write(|envelope| envelope.correct_decision(&of, correction).map(drop))
                    })
                }),
                Step::Fold { of, into } => {
                    if let (Some(of), Some(into)) = (nth(&ids, of), nth(&ids, into)) {
                        let fold = spec(&into, revision, scope(false));
                        fixture.across(&[&of], &into, scope(false), || {
                            fixture.try_write(|envelope| envelope.correct_decision(&of, fold).map(drop))
                        });
                    }
                    false
                }
                Step::Merge { of, sources } => {
                    let sources: Vec<String> = (of..of + sources).filter_map(|back| nth(&ids, back)).collect();
                    let from: Vec<&str> = sources.iter().map(String::as_str).collect();
                    fixture.across(&from, &fresh, scope(false), || {
                        fixture.try_write(|envelope| {
                            for source in &sources {
                                envelope.correct_decision(source, spec(&fresh, revision, scope(false)))?;
                            }
                            Ok(())
                        })
                    }) && !sources.is_empty()
                }
                Step::Retire { of } => {
                    if let Some(of) = nth(&ids, of) {
                        fixture.try_write(|envelope| envelope.retire_decision(&of).map(drop));
                    }
                    false
                }
                Step::Move { tag, away } => {
                    let project = if away { &fixture.project_b } else { &fixture.project_a };
                    let term = "UPDATE scope_term SET exact_value=?1 WHERE scope_id=?2";
                    fixture.registry().execute(term, [digest(project), format!("tag-{tag}")]).unwrap();
                    false
                }
                Step::Mark { of, event } => {
                    let classes = (kernel::SourceClass::TrustedLocalCode, kernel::TaintClass::CurrentCode);
                    let of = nth(&ids, of % ids.len()).unwrap();
                    let mark = crate::kernel_route_fixtures::admission(&of, event, None, classes);
                    fixture.try_write(|envelope| envelope.record_admission(mark).map(drop));
                    false
                }
                Step::Lookup { ids: asked, max_hops, rows, on_b } => {
                    let asked: Vec<String> = asked
                        .iter()
                        .map(|back| nth(&ids, *back % ids.len()).filter(|_| *back < 11))
                        .map(|id| id.unwrap_or_else(|| "never-written".to_string()))
                        .collect();
                    let asked: Vec<&str> = asked.iter().map(String::as_str).collect();
                    let project = if on_b { &fixture.project_b } else { &fixture.project_a };
                    let charged = fixture.charged(project, &asked, max_hops);
                    let mut totals = [rows, charged, charged.saturating_sub(1)];
                    totals.rotate_left(revision as usize % 3);
                    for (turn, rows) in totals.into_iter().enumerate() {
                        let bounds = Bounds { max_hops, rows, reply_bytes: PLENTY };
                        let replays = fixture.lookup_on(project, &asked, bounds).1;
                        if turn == 0 {
                            LOOKUPS[usize::from(replays > 0)].fetch_add(1, Ordering::Relaxed);
                        }
                    }
                    false
                }
            };
            if written {
                ids.push(fresh);
            }
        }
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
const FLAGGED_ENTRY: &str = r#"{"state":"resolved","first_id":"AKIAQ7RSTUVWXYZ23456","head_id":"AKIAQ7RSTUVWXYZ23456","head_first_id":"AKIAQ7RSTUVWXYZ23456","head_revision":1,"head_hops":0,"head_live":true,"caution":"disputed"}"#;

/// An id the redactor flags as a secret, which no commit route writes.
const FLAGGED: &str = "AKIAQ7RSTUVWXYZ23456";

/// Writes the rows of `s` again under `object_id`, by hand, since the kernel's
/// writers refuse an id the redactor flags.
fn copy_of_s(fixture: &Fixture, object_id: &str) {
    let db = rusqlite::Connection::open(fixture.dir.path().join("kernel").join("kernel.sqlite"))
        .unwrap();
    db.execute(
        "INSERT INTO object_registry(object_id,object_kind,domain_id,source_kind,source_id,
                source_revision,created_commit_seq,invalidated_commit_seq,superseded_by,
                sensitivity_class)
         SELECT ?1,object_kind,domain_id,source_kind,source_id,source_revision,
                created_commit_seq,invalidated_commit_seq,superseded_by,sensitivity_class
         FROM object_registry WHERE object_id='s'",
        [object_id],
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
        [object_id],
    )
    .unwrap();
}

/// The flagged head's rows are a copy of the rows of `s`, so its id is the one
/// difference between the two heads. The caution's bytes count against the
/// reply's byte cap as the entry's other bytes do: the entry fits a budget of
/// its encoded length and not one byte less.
#[test]
fn a_head_whose_id_the_redactor_flags_is_disputed() {
    let fixture = Fixture::new();
    fixture.insert("s", 1, &fixture.scope_a);
    copy_of_s(&fixture, FLAGGED);
    let disputed = ChainEntry::Resolved {
        first_id: FLAGGED.to_string(),
        head_id: FLAGGED.to_string(),
        head_first_id: FLAGGED.to_string(),
        head_revision: 1,
        head_hops: 0,
        head_live: true,
        head_hidden: false,
        caution: Some(Caution::Disputed),
    };
    assert_eq!(
        fixture.lookup(&["s", FLAGGED], 4, PLENTY),
        [resolved("s", "s", "s", 1, 0), disputed.clone()]
    );
    let bounds = |reply_bytes| Bounds {
        max_hops: 4,
        rows: PLENTY,
        reply_bytes,
    };
    assert_eq!(
        fixture.lookup_within(&[FLAGGED], bounds(FLAGGED_ENTRY.len())),
        [disputed]
    );
    assert_eq!(
        fixture.lookup_within(&[FLAGGED], bounds(FLAGGED_ENTRY.len() - 1)),
        [ChainEntry::Unresolved]
    );
}

/// A retired head carries no caution, also where the redactor flags its id:
/// the route's read of the surface by the head's id names no id the redactor
/// flags, and the head's guard for a head that
/// is not live comes ahead of that read, where without it the head would read
/// `disputed`. The flagged head is a copy of `s` once `s` is retired.
#[test]
fn a_retired_head_whose_id_the_redactor_flags_has_no_caution() {
    let fixture = Fixture::new();
    fixture.insert("s", 1, &fixture.scope_a);
    fixture.write("retire", |envelope| {
        envelope.retire_decision("s")?;
        Ok(())
    });
    copy_of_s(&fixture, FLAGGED);
    let retired = ChainEntry::Resolved {
        first_id: FLAGGED.to_string(),
        head_id: FLAGGED.to_string(),
        head_first_id: FLAGGED.to_string(),
        head_revision: 1,
        head_hops: 0,
        head_live: false,
        head_hidden: false,
        caution: None,
    };
    assert_eq!(fixture.lookup(&[FLAGGED], 4, PLENTY), [retired]);
}

/// The count is of links and not of revisions: a record written at revision 5 and corrected at revisions 40 and 41
/// stands two corrections past its first version, looked up by its first id and by its head.
#[test]
fn the_hops_of_a_head_count_its_links_and_not_its_revisions() {
    let fixture = Fixture::new();
    fixture.insert("h0", 5, &fixture.scope_a);
    fixture.correct("h0", "h1", 40, &fixture.scope_a);
    fixture.correct("h1", "h2", 41, &fixture.scope_a);
    let entry = resolved("h0", "h2", "h0", 41, 2);
    for id in ["h0", "h2"] {
        assert_eq!(
            fixture.lookup(&[id], 4, PLENTY),
            std::slice::from_ref(&entry),
            "{id}"
        );
    }
}
