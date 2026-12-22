//! The paged read held to the unpaged one, over random histories, and Find and Read through the gateway held to
//! the snapshot a Find searched. An outside seat's lane (h58, attack, review); it changes no production code.
//!
//! A history of the kernel's own writes (inserts, commits of several rows, corrections, folds, merges,
//! retirements, admission events, verifications, approvals that name an accepted decision record, observations,
//! rows of another project, of no scope and of another domain, rejected approaches with an expiry, and rows
//! heavy enough that a few pass a page's byte budget) is written into a store. Behind each write the test records
//! what the unpaged read of the project's explicit-search surface serves at the tip. At the end, for the
//! snapshots it recorded, it reads the same surface again in three ways and compares each with the record: the
//! unpaged read as of the snapshot, the kernel's chunks read to their end under small and large bounds in both
//! forms, and the pages `kernel.read` serves, each continued from the last row its body holds.
//!
//! The record is the reference: the unpaged read at the tip, one statement with no position, no chunk and no
//! page. A row the paged read leaves out, repeats or serves out of order, a chunk that leaves rows unread and
//! holds none to continue from, and a page whose body differs from the row the store was given fail the test.
//!
//! The module `through_the_gateway` answers the gateway's seam to the daemon in this process, from the functions
//! the routes `kernel.read` and `kernel.chain` call, with writes of the test's own between the gateway's calls,
//! and holds each Find and Read to the unpaged read; `through_the_gateway::find` states what it holds.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use kernel::applicability::EvalBudget;
use kernel::{
    AdmissionEvent, AdmissionRequest, Envelope, EventKind, KernelError, KernelStore,
    ObservationPayload, ObservationSpec, Sensitivity, ServingPosition, SourceClass, Surface,
    TaintClass, VisibleRow,
};
use serde_json::Value;

use super::{ReadCursor, encode_page, newest_page};
use crate::kernel_route_fixtures::{
    DOMAIN, MEMORY_DOMAIN, admission, decision_spec_in_domain, ensure_domain, ensure_route_scope,
    intent, project_scope_spec,
};
use crate::kernel_routes::project::{ProjectBinding, ScopeFilter, stored_terms};

const SURFACE: Surface = Surface::ExplicitSearch;

/// What the random histories reached, which the test's output states: the reads of the chunks, those that took
/// more than one chunk, those the kernel's rule read by a scope's commits, the reads of the pages, those that
/// took more than one page, the rows the records hold, the rows among them that carry the labeled mark, the
/// writes the kernel took, the approvals among them that name an accepted decision record, and the recorded
/// rows of the class `sensitive` and under the scope that names both projects.
static REACHED: [AtomicUsize; 11] = [const { AtomicUsize::new(0) }; 11];

fn reached(what: usize, count: usize) {
    REACHED[what].fetch_add(count, Ordering::Relaxed);
}

/// What a read serves of one row: its id, creating commit, revision, kind, domain, scope, class, and its mark on
/// the surface.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Served {
    object_id: String,
    created_commit_seq: i64,
    source_revision: i64,
    object_kind: String,
    domain_id: String,
    scope_id: Option<String>,
    sensitivity: String,
    visibility: String,
    labeled: bool,
}

impl Served {
    fn of(row: &VisibleRow) -> Self {
        Self {
            object_id: row.object.object_id.clone(),
            created_commit_seq: row.object.created_commit_seq,
            source_revision: row.object.source_revision,
            object_kind: row.object.object_kind.clone(),
            domain_id: row.object.domain_id.clone(),
            scope_id: row.scope_id.clone(),
            sensitivity: row.object.sensitivity.as_str().to_owned(),
            visibility: row.visibility.as_str().to_owned(),
            labeled: row.labeled,
        }
    }

    /// The row as a page's body holds it.
    fn of_body(row: &Value) -> Self {
        let text = |value: &Value| value.as_str().unwrap().to_owned();
        let object = &row["object"];
        Self {
            object_id: text(&object["object_id"]),
            created_commit_seq: object["created_commit_seq"].as_i64().unwrap(),
            source_revision: object["source_revision"].as_i64().unwrap(),
            object_kind: text(&object["object_kind"]),
            domain_id: text(&object["domain_id"]),
            scope_id: row["scope_id"].as_str().map(str::to_owned),
            sensitivity: text(&object["sensitivity"]),
            visibility: text(&row["visibility"]),
            labeled: row["labeled"].as_bool().unwrap(),
        }
    }
}

/// Serving order: the creating commit descending, then the object id ascending.
fn in_serving_order(rows: &mut [Served]) {
    rows.sort_by(|left, right| {
        right
            .created_commit_seq
            .cmp(&left.created_commit_seq)
            .then_with(|| left.object_id.cmp(&right.object_id))
    });
}

/// A store that holds two projects, `a` and `b`, and what the test wrote into it.
struct Fixture {
    _dir: tempfile::TempDir,
    store: KernelStore,
    binding: ProjectBinding,
    /// The scopes that name project `a`, the route's own first; the last names project `b` too.
    scopes_a: Vec<String>,
    scope_b: String,
    /// The kind, summary and rationale each decision was written with.
    written: HashMap<String, (String, String, String)>,
    /// The side each decision was written on, as [`Fixture::side`] gives it.
    sides: HashMap<String, u8>,
    /// The accepted decision records written so far.
    adrs: Vec<String>,
    commits: usize,
}

/// The text of a row's summary or rationale at one of four weights: a few words, the same words behind
/// characters that JSON escapes or that take more than one byte, about 20 KiB of words, or 250 to 500 KiB of a
/// control byte, which JSON writes in six bytes, so that three to five such rows pass a page's budget of 8 MiB.
fn text(weight: u8, salt: usize) -> String {
    match weight {
        0..=3 | 5 => format!("alpha bravo {salt}"),
        4 => format!("\"q\" \\ / \u{e9}\u{1f600}\u{2028}\u{7f}\t\n alpha bravo {salt}"),
        6 => format!("charlie {salt} ").repeat(2_000),
        _ => "\u{1}".repeat(250_000 + (salt % 6) * 50_000),
    }
}

impl Fixture {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let project_a: PathBuf = dir.path().join("a");
        let project_b = dir.path().join("b");
        std::fs::create_dir_all(&project_a).unwrap();
        std::fs::create_dir_all(&project_b).unwrap();
        let store = KernelStore::open(dir.path().join("kernel")).unwrap();
        let binding = ProjectBinding::new(&project_a);
        let mut scopes = (String::new(), String::new());
        store
            .commit(intent("scopes"), |envelope| {
                ensure_domain(envelope, DOMAIN)?;
                ensure_domain(envelope, MEMORY_DOMAIN)?;
                scopes.0 = ensure_route_scope(envelope, &project_a)?.1;
                scopes.1 = ensure_route_scope(envelope, &project_b)?.1;
                for tag in ["tag-1", "tag-2"] {
                    envelope.insert_scope(project_scope_spec(tag, binding.digest()))?;
                }
                // A scope whose project term is a set of both projects' digests names each of them.
                let mut both = project_scope_spec("tag-set", binding.digest());
                let other = ProjectBinding::new(&project_b);
                both.terms[0].operator = "set".to_owned();
                both.terms[0].exact_value = None;
                both.terms[0].set_values =
                    Some(vec![other.digest().to_owned(), binding.digest().to_owned()]);
                envelope.insert_scope(both)?;
                Ok(String::new())
            })
            .unwrap();
        Self {
            _dir: dir,
            store,
            binding,
            scopes_a: vec![
                scopes.0,
                "tag-1".to_owned(),
                "tag-2".to_owned(),
                "tag-set".to_owned(),
            ],
            scope_b: scopes.1,
            written: HashMap::new(),
            sides: HashMap::new(),
            adrs: Vec::new(),
            commits: 0,
        }
    }

    /// Commits `work` under a key of its own and says whether the kernel took it.
    fn try_write(
        &mut self,
        work: impl FnOnce(&mut Envelope<'_>) -> Result<(), KernelError>,
    ) -> bool {
        self.commits += 1;
        let key = format!("w-{}", self.commits);
        let took = self
            .store
            .commit(intent(&key), |envelope| {
                work(envelope)?;
                Ok(String::new())
            })
            .is_ok();
        reached(7, usize::from(took));
        took
    }

    /// The scope a roll names: one of project `a`'s three, project `b`'s, or none.
    fn scope(&self, roll: u8) -> Option<String> {
        let side = match roll % 10 {
            0..=5 => 0,
            6..=8 => 1,
            _ => 2,
        };
        self.scope_on(side, roll)
    }

    /// A scope on the side `side`: one of project `a`'s four, as `roll` names it, project `b`'s, or none.
    fn scope_on(&self, side: u8, roll: u8) -> Option<String> {
        match (side, roll % 6) {
            (0, 0..=2) => Some(self.scopes_a[0].clone()),
            (0, 3) => Some(self.scopes_a[1].clone()),
            (0, 4) => Some(self.scopes_a[2].clone()),
            (0, _) => Some(self.scopes_a[3].clone()),
            (1, _) => Some(self.scope_b.clone()),
            _ => None,
        }
    }

    /// The side the decision `object_id` was written on: 0 for project `a`, 1 for project `b`, 2 for no scope.
    /// The commit route admits a correction only between records of its route's project, so the history
    /// corrects, folds and merges within one side.
    fn side(&self, object_id: &str) -> u8 {
        self.sides[object_id]
    }

    /// The spec of the decision `object_id` at `revision`, and the text it is written with.
    fn spec(
        &mut self,
        object_id: &str,
        revision: i64,
        scope: Option<String>,
        domain: &str,
        weight: u8,
    ) -> kernel::DecisionSpec {
        let salt = revision as usize;
        // A row of weight 5 is a rejected approach whose summary names an expiry, past for the rows written
        // first and ahead for the later ones at the instant the finds are received; a row of weight 8 or 9 holds
        // a heavy kind beside its heavy summary.
        let (kind, summary) = match weight {
            5 => {
                let expires = 400_000 + salt * 12_000;
                let summary = format!(
                    "Trigger: alpha bravo {salt}\nRejected strategy: retry the step\nRejection reason: it \
                     loops\nExpires at: {expires}"
                );
                ("REJECTED_APPROACH".to_owned(), summary)
            }
            _ if weight > 7 => (text(weight, salt), text(weight, salt)),
            _ => ("DECISION".to_owned(), text(weight, salt)),
        };
        let rationale = text(weight / 2, salt + 1);
        let mut spec = decision_spec_in_domain(object_id, "unused", domain, &kind, &summary);
        spec.scope_id = scope;
        let side = match &spec.scope_id {
            None => 2,
            Some(scope) if *scope == self.scope_b => 1,
            Some(_) => 0,
        };
        self.sides.insert(object_id.to_owned(), side);
        // One row in ten is of the class `sensitive`, which the surface serves, and a few are `secret`, which
        // it hides, as it hides every successor of such a row.
        spec.sensitivity = match weight {
            3 => Sensitivity::Sensitive,
            2 if salt.is_multiple_of(4) => Sensitivity::Secret,
            _ => Sensitivity::Normal,
        };
        spec.payload.rationale = rationale.clone();
        spec.source_id = "lineage".to_owned();
        spec.source_revision = revision;
        self.written
            .insert(object_id.to_owned(), (kind, summary, rationale));
        spec
    }

    /// The spec of the observation `id` in `scope`, on `lineage` at `revision`: an admission that names it as
    /// its trigger takes it for its subject where both stand on one lineage at one revision.
    fn observation(
        &self,
        id: &str,
        scope: Option<String>,
        revision: i64,
        lineage: &str,
    ) -> ObservationSpec {
        ObservationSpec {
            observation_id: id.to_owned(),
            object_id: id.to_owned(),
            domain_id: MEMORY_DOMAIN.to_owned(),
            proposition_id: None,
            scope_id: scope,
            anchor_id: None,
            evidence_id: None,
            observation_kind: "code_present".to_owned(),
            payload: ObservationPayload {
                summary: "code present".to_owned(),
                classification: "code_present".to_owned(),
                detail: None,
            },
            observed_at: revision,
            dependencies: Vec::new(),
            source_kind: "repo".to_owned(),
            source_id: lineage.to_owned(),
            source_revision: revision,
            sensitivity: Sensitivity::Normal,
        }
    }

    /// What the unpaged read serves of project `a` as of `as_of`, in serving order.
    fn full(&self, as_of: i64) -> Vec<Served> {
        let term = self.binding.scope_term();
        let visible = self
            .store
            .visible_as_of_in_scope(SURFACE, as_of, None, Some(term))
            .unwrap();
        let mut filter = ScopeFilter::new(&self.binding);
        let mut terms = stored_terms(&self.store);
        let mut rows: Vec<Served> = visible
            .rows
            .iter()
            .filter(|row| filter.matches(row.scope_id.as_deref(), &mut terms).unwrap())
            .map(Served::of)
            .collect();
        in_serving_order(&mut rows);
        rows
    }

    /// What the kernel's chunks serve of project `a` as of `as_of`, read to their end with `min_rows` and
    /// `text_budget` for each chunk, in the order the chunks hold them. With `forced`, the read continues in that
    /// form from a position ahead of every row; with none, the first chunk chooses its form by the kernel's rule.
    fn chunks(
        &self,
        as_of: i64,
        min_rows: usize,
        text_budget: u64,
        forced: Option<bool>,
    ) -> Result<Vec<Served>, String> {
        let term = self.binding.scope_term();
        let own_scope = self.binding.scope_id();
        let mut filter = ScopeFilter::new(&self.binding);
        let mut terms = stored_terms(&self.store);
        let mut served = Vec::new();
        let mut position: Option<(i64, String)> = forced.map(|_| (i64::MAX, String::new()));
        let mut form = forced;
        let mut first = true;
        let mut read = 0;
        for _ in 0..100_000 {
            let after = position.as_ref().map(|(seq, id)| ServingPosition {
                created_commit_seq: *seq,
                object_id: id,
            });
            let chunk = self
                .store
                .visible_chunk_as_of_in_scope(
                    SURFACE,
                    as_of,
                    after,
                    min_rows,
                    text_budget,
                    Some(term),
                    form,
                    first.then_some(own_scope.as_str()),
                )
                .map_err(|error| format!("a chunk failed: {error:?}"))?;
            if first && forced.is_none() && chunk.scope_commits {
                reached(2, 1);
            }
            first = false;
            read += 1;
            form = Some(chunk.scope_commits);
            for entry in &chunk.rows {
                if filter
                    .matches(entry.row.scope_id.as_deref(), &mut terms)
                    .unwrap()
                {
                    served.push(Served::of(&entry.row));
                }
            }
            match chunk.rows.last() {
                Some(last) if !chunk.exhausted => {
                    let object = &last.row.object;
                    position = Some((object.created_commit_seq, object.object_id.clone()));
                }
                None if !chunk.exhausted => {
                    return Err("a chunk that is not exhausted holds no row".to_owned());
                }
                _ => {
                    reached(0, 1);
                    reached(1, usize::from(read > 1));
                    return Ok(served);
                }
            }
        }
        Err("the chunks do not end".to_owned())
    }

    /// What the pages of `kernel.read` serve of project `a`, each continued from the last row its body holds:
    /// the first at `as_of`, or at the tip with none, and each later one at the first page's snapshot, as the
    /// gateway's scan reads them. Beside the rows, the count of pages. A decision's kind and text are held to
    /// what the store was given.
    fn pages(&self, as_of: Option<i64>) -> Result<(Vec<Served>, usize), String> {
        let mut served = Vec::new();
        let mut before: Option<ReadCursor> = None;
        let mut pinned = as_of;
        for pages in 1..=10_000 {
            let page = newest_page(
                &self.store,
                &self.binding,
                SURFACE,
                pinned,
                before.take(),
                &EvalBudget::unbounded(),
            )
            .map_err(|error| format!("page {pages} failed: {error:?}"))?;
            pinned.get_or_insert(page.known_as_of);
            let body: Value = serde_json::from_slice(&encode_page(&page, false).unwrap())
                .map_err(|error| format!("page {pages} is no JSON: {error}"))?;
            let rows = body["rows"].as_array().unwrap();
            for row in rows {
                let row_served = Served::of_body(row);
                if row_served.object_kind == "decision" {
                    let decision = &row["decision"];
                    let held = (
                        decision["decision_kind"].as_str().unwrap_or_default(),
                        decision["payload"]["summary"].as_str().unwrap_or_default(),
                        decision["payload"]["rationale"]
                            .as_str()
                            .unwrap_or_default(),
                    );
                    let written = self.written.get(&row_served.object_id);
                    let same = written.is_some_and(|(kind, summary, rationale)| {
                        (kind.as_str(), summary.as_str(), rationale.as_str()) == held
                    });
                    if !same {
                        return Err(format!(
                            "page {pages} serves {} with another kind or text than it was written with",
                            row_served.object_id
                        ));
                    }
                }
                served.push(row_served);
            }
            if body["truncated"] != true {
                reached(3, 1);
                reached(4, usize::from(pages > 1));
                return Ok((served, pages));
            }
            let Some(last) = rows.last() else {
                return Err(format!("page {pages} is truncated and holds no row"));
            };
            before = Some(ReadCursor {
                created_commit_seq: last["object"]["created_commit_seq"].as_i64().unwrap(),
                object_id: last["object"]["object_id"].as_str().unwrap().to_owned(),
            });
        }
        Err("the pages do not end".to_owned())
    }
}

/// One step of a random history: a write the kernel may refuse.
#[derive(Debug, Clone)]
enum Step {
    /// A new decision in the scope and the domain the rolls name, admitted under the classes the last roll names.
    Insert {
        scope: u8,
        other_domain: bool,
        weight: u8,
        admit: u8,
    },
    /// Two to six new decisions in one commit, whose ids the rolls order.
    Batch {
        scope: u8,
        rolls: Vec<u8>,
    },
    /// An observation in the scope the roll names.
    Observe {
        scope: u8,
    },
    /// A correction of the first correctable decision from the `of`-th newest on.
    Correct {
        of: usize,
        scope: u8,
        weight: u8,
    },
    /// A fold of the `of`-th newest decision into the `into`-th newest.
    Fold {
        of: usize,
        into: usize,
    },
    /// A merge of two or three decisions from the `of`-th newest on into a new one.
    Merge {
        of: usize,
        sources: usize,
    },
    Retire {
        of: usize,
    },
    /// An admission event for the `of`-th newest decision.
    Mark {
        of: usize,
        event: EventKind,
    },
    /// An observation of current code that admits the `of`-th newest decision as verified.
    Verify {
        of: usize,
    },
    /// A new accepted decision record, which an approval can name.
    Adr {
        scope: u8,
    },
    /// An approval of the `of`-th newest decision that names one of the accepted decision records, so the
    /// decision's mark on the surface follows that record's state.
    Approve {
        of: usize,
        adr: usize,
    },
}

fn step() -> impl proptest::strategy::Strategy<Value = Step> + Clone {
    use proptest::prelude::*;
    let near = 0..8usize;
    prop_oneof![
        4 => (any::<u8>(), 0..6u8, 0..10u8, 0..3u8).prop_map(|(scope, domain, weight, admit)| {
            Step::Insert { scope, other_domain: domain == 0, weight, admit }
        }),
        2 => (any::<u8>(), proptest::collection::vec(any::<u8>(), 2..7))
            .prop_map(|(scope, rolls)| Step::Batch { scope, rolls }),
        1 => any::<u8>().prop_map(|scope| Step::Observe { scope }),
        5 => (near.clone(), any::<u8>(), 0..10u8)
            .prop_map(|(of, scope, weight)| Step::Correct { of, scope, weight }),
        2 => (near.clone(), near.clone()).prop_map(|(of, into)| Step::Fold { of, into }),
        1 => (near.clone(), 2..4usize).prop_map(|(of, sources)| Step::Merge { of, sources }),
        2 => near.clone().prop_map(|of| Step::Retire { of }),
        3 => (near.clone(), proptest::sample::select(&EventKind::ALL[7..]))
            .prop_map(|(of, event)| Step::Mark { of, event }),
        3 => near.clone().prop_map(|of| Step::Verify { of }),
        1 => any::<u8>().prop_map(|scope| Step::Adr { scope }),
        3 => (near, 0..8usize).prop_map(|(of, adr)| Step::Approve { of, adr }),
    ]
}

fn steps() -> impl proptest::strategy::Strategy<Value = Vec<Step>> {
    proptest::collection::vec(step(), 30..80)
}

/// A write to make between a Find's calls: a retirement, a correction or an admission event of one of the four
/// newest decisions, which the Find's results often hold, or a new decision.
fn step_between() -> impl proptest::strategy::Strategy<Value = Step> + Clone {
    use proptest::prelude::*;
    let near = 0..4usize;
    prop_oneof![
        3 => near.clone().prop_map(|of| Step::Retire { of }),
        3 => (near.clone(), any::<u8>()).prop_map(|(of, scope)| Step::Correct { of, scope, weight: 0 }),
        3 => (near, proptest::sample::select(&EventKind::ALL[7..]))
            .prop_map(|(of, event)| Step::Mark { of, event }),
        1 => any::<u8>().prop_map(|scope| Step::Insert { scope, other_domain: false, weight: 0, admit: 0 }),
    ]
}

impl Fixture {
    /// Writes `step` at `revision`, which names its new rows and orders their revisions. `ids` holds the
    /// decisions written so far, and `domains` each one's domain, which a successor keeps.
    fn apply(
        &mut self,
        step: Step,
        revision: i64,
        ids: &mut Vec<String>,
        domains: &mut HashMap<String, &'static str>,
    ) {
        let user = (SourceClass::ExplicitUser, TaintClass::UserExplicit);
        let model = (SourceClass::ModelInference, TaintClass::AssistantInference);
        let nth = |ids: &[String], back: usize| ids.iter().rev().nth(back).cloned();
        let fresh = format!("o{revision}");
        match step {
            Step::Insert {
                scope,
                other_domain,
                weight,
                admit,
            } => {
                let domain = if other_domain { DOMAIN } else { MEMORY_DOMAIN };
                let spec = self.spec(&fresh, revision, self.scope(scope), domain, weight);
                // Admitted as a user's statement, as a model's inference, or as current code that an
                // observation of the same commit shows, which the surface serves with no label.
                let observed = format!("{fresh}-observed");
                let mut observation = self.observation(&observed, None, revision, "lineage");
                observation.domain_id = domain.to_owned();
                let wrote = self.try_write(|envelope| {
                    envelope.insert_decision(spec)?;
                    let admitted = match admit {
                        0 => admission(&fresh, EventKind::Other, None, user),
                        1 => admission(&fresh, EventKind::Other, None, model),
                        _ => {
                            envelope.insert_observation(observation)?;
                            let code = (SourceClass::TrustedLocalCode, TaintClass::CurrentCode);
                            admission(&fresh, EventKind::CodeObserved, Some(&observed), code)
                        }
                    };
                    envelope.record_admission(admitted).map(drop)
                });
                if wrote {
                    domains.insert(fresh.clone(), domain);
                    ids.push(fresh);
                }
            }
            Step::Batch { scope, rolls } => {
                let named: Vec<String> = rolls
                    .iter()
                    .enumerate()
                    .map(|(place, roll)| format!("o{revision}-{roll:03}-{place}"))
                    .collect();
                let specs: Vec<kernel::DecisionSpec> = named
                    .iter()
                    .zip(&rolls)
                    .map(|(id, roll)| {
                        let scope = self.scope(scope.wrapping_add(*roll));
                        self.spec(id, revision, scope, MEMORY_DOMAIN, 0)
                    })
                    .collect();
                let wrote = self.try_write(|envelope| {
                    for spec in specs {
                        let id = spec.object_id.clone();
                        envelope.insert_decision(spec)?;
                        envelope.record_admission(admission(&id, EventKind::Other, None, user))?;
                    }
                    Ok(())
                });
                if wrote {
                    for id in named {
                        domains.insert(id.clone(), MEMORY_DOMAIN);
                        ids.push(id);
                    }
                }
            }
            Step::Observe { scope } => {
                let id = format!("obs{revision}");
                let lineage = format!("{id}-lineage");
                let spec = self.observation(&id, self.scope(scope), revision, &lineage);
                self.try_write(|envelope| {
                    envelope.insert_observation(spec)?;
                    let admitted = admission(&id, EventKind::Other, None, user);
                    envelope.record_admission(admitted).map(drop)
                });
            }
            Step::Correct { of, scope, weight } => {
                for back in of..of + 6 {
                    let Some(replaced) = nth(ids, back) else {
                        break;
                    };
                    let domain = domains[&replaced];
                    let side = self.side(&replaced);
                    let scope = self.scope_on(side, scope);
                    let spec = self.spec(&fresh, revision, scope, domain, weight);
                    let wrote = self.try_write(|envelope| {
                        envelope.correct_decision(&replaced, spec)?;
                        let admitted = admission(&fresh, EventKind::Other, None, user);
                        envelope.record_admission(admitted).map(drop)
                    });
                    if wrote {
                        domains.insert(fresh.clone(), domain);
                        ids.push(fresh);
                        break;
                    }
                }
            }
            Step::Fold { of, into } => {
                if let (Some(of), Some(into)) = (nth(ids, of), nth(ids, into))
                    && self.side(&of) == self.side(&into)
                {
                    let scope = self.scope_on(self.side(&of), 0);
                    let mut spec =
                        decision_spec_in_domain(&into, "unused", domains[&of], "DECISION", "fold");
                    spec.scope_id = scope;
                    spec.source_id = "lineage".to_owned();
                    spec.source_revision = revision;
                    self.try_write(|envelope| envelope.correct_decision(&of, spec).map(drop));
                }
            }
            Step::Merge { of, sources } => {
                let sources: Vec<String> = (of..of + sources)
                    .filter_map(|back| nth(ids, back))
                    .collect();
                let Some(domain) = sources.first().map(|source| domains[source]) else {
                    return;
                };
                let side = self.side(&sources[0]);
                if sources.iter().any(|source| self.side(source) != side) {
                    return;
                }
                let scope = self.scope_on(side, 0);
                let spec = self.spec(&fresh, revision, scope, domain, 0);
                let wrote = self.try_write(|envelope| {
                    for source in &sources {
                        envelope.correct_decision(source, spec.clone())?;
                    }
                    let admitted = admission(&fresh, EventKind::Other, None, user);
                    envelope.record_admission(admitted).map(drop)
                });
                if wrote {
                    domains.insert(fresh.clone(), domain);
                    ids.push(fresh);
                }
            }
            Step::Retire { of } => {
                if let Some(of) = nth(ids, of) {
                    self.try_write(|envelope| envelope.retire_decision(&of).map(drop));
                }
            }
            Step::Mark { of, event } => {
                if let Some(of) = nth(ids, of) {
                    let classes = (SourceClass::TrustedLocalCode, TaintClass::CurrentCode);
                    let mark = admission(&of, event, None, classes);
                    self.try_write(|envelope| envelope.record_admission(mark).map(drop));
                }
            }
            Step::Verify { of } => {
                if let Some(of) = nth(ids, of) {
                    let classes = (SourceClass::TrustedLocalCode, TaintClass::CurrentCode);
                    let observation = format!("{of}-observed-{revision}");
                    // A decision's id opens with the revision it was written at.
                    let digits = of[1..].split('-').next().unwrap_or_default();
                    let written_at = digits.parse().unwrap_or(revision);
                    let mut spec = self.observation(&observation, None, written_at, "lineage");
                    spec.domain_id = domains[&of].to_owned();
                    self.try_write(|envelope| {
                        envelope.insert_observation(spec)?;
                        let kind = EventKind::CodeObserved;
                        let verified = admission(&of, kind, Some(&observation), classes);
                        envelope.record_admission(verified).map(drop)
                    });
                }
            }
            Step::Adr { scope } => {
                let side = if scope % 4 == 0 { 1 } else { 0 };
                let scope = self.scope_on(side, scope);
                let mut spec = self.spec(&fresh, revision, scope, MEMORY_DOMAIN, 0);
                spec.decision_kind = "adr_accepted".to_owned();
                if let Some(written) = self.written.get_mut(&fresh) {
                    written.0 = "adr_accepted".to_owned();
                }
                let wrote = self.try_write(|envelope| {
                    envelope.insert_decision(spec)?;
                    let accepted = admission(&fresh, EventKind::AcceptedAdr, None, user);
                    envelope.record_admission(accepted).map(drop)
                });
                if wrote {
                    self.adrs.push(fresh.clone());
                    domains.insert(fresh.clone(), MEMORY_DOMAIN);
                    ids.push(fresh);
                }
            }
            Step::Approve { of, adr } => {
                if let (Some(of), false) = (nth(ids, of), self.adrs.is_empty()) {
                    let approval = self.adrs[adr % self.adrs.len()].clone();
                    let approved = AdmissionRequest {
                        candidate_id: None,
                        subject_object_id: Some(of),
                        source_class: Some(model.0),
                        taint_class: Some(model.1),
                        event: AdmissionEvent {
                            kind: EventKind::Approve,
                            trigger_object_id: None,
                            approval_object_id: Some(approval),
                            evidence_id: None,
                            reason: "approved".to_owned(),
                        },
                    };
                    if self.try_write(|envelope| envelope.record_admission(approved).map(drop)) {
                        reached(8, 1);
                    }
                }
            }
        }
    }
}

/// The random histories below reach each kind of read the test compares: reads of more than one chunk, reads
/// the kernel's rule takes by a scope's commits, reads of more than one page, and rows with the labeled mark.
/// The test's output states the counts.
#[test]
fn the_random_histories_reach_each_kind_of_read() {
    the_paged_read_serves_what_the_unpaged_read_serves();
    let counts = REACHED
        .each_ref()
        .map(|count| count.load(Ordering::Relaxed));
    println!(
        "chunk reads {}, of more than one chunk {}, by a scope's commits {}; page reads {}, of more than one \
         page {}; recorded rows {}, labeled {}; writes taken {}, approvals among them {}; recorded rows of \
         the class sensitive {}, under the scope of both projects {}",
        counts[0],
        counts[1],
        counts[2],
        counts[3],
        counts[4],
        counts[5],
        counts[6],
        counts[7],
        counts[8],
        counts[9],
        counts[10]
    );
    assert!(
        counts.iter().all(|count| *count > 0) && counts[6] < counts[5],
        "{counts:?}"
    );
}

proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig::with_cases(48))]

    /// Over random histories, the unpaged read as of each recorded snapshot, the kernel's chunks read to their
    /// end, and the pages of `kernel.read` each serve what the unpaged read served when that snapshot was the tip.
    fn the_paged_read_serves_what_the_unpaged_read_serves(
        steps in steps(),
        picks in proptest::collection::vec((0..1000usize, 0..6usize, 0..5usize, 0..3usize), 8..14),
    ) {
        use proptest::prelude::*;

        let mut fixture = Fixture::new();
        let (mut ids, mut domains) = (Vec::new(), HashMap::new());
        let mut recorded: Vec<(i64, Vec<Served>)> = Vec::new();
        for (revision, step) in (1..).zip(steps) {
            fixture.apply(step, revision, &mut ids, &mut domains);
            let tip = fixture.store.tip().unwrap();
            if recorded.last().is_none_or(|(as_of, _)| *as_of != tip) {
                let rows = fixture.full(tip);
                reached(5, rows.len());
                reached(6, rows.iter().filter(|row| row.labeled).count());
                let sensitive = |row: &&Served| row.sensitivity == "sensitive";
                reached(9, rows.iter().filter(sensitive).count());
                let both = |row: &&Served| row.scope_id.as_deref() == Some("tag-set");
                reached(10, rows.iter().filter(both).count());
                recorded.push((tip, rows));
            }
        }
        let tip = fixture.store.tip().unwrap();
        for (as_of, expected) in &recorded {
            prop_assert_eq!(
                &fixture.full(*as_of), expected,
                "the unpaged read as of {} at the tip {}", as_of, tip
            );
        }
        for (place, (pick, rows, budget, form)) in picks.into_iter().enumerate() {
            let (as_of, expected) = &recorded[pick % recorded.len()];
            let min_rows = [1, 2, 3, 5, 1024, 100_000][rows];
            let text_budget = [0u64, 64, 4096, 1 << 20, u64::MAX][budget];
            let forced = [None, Some(false), Some(true)][form];
            let chunks = fixture.chunks(*as_of, min_rows, text_budget, forced);
            prop_assert_eq!(
                chunks.as_ref(), Ok(expected),
                "the chunks as of {} at the tip {}, of {} rows and {} bytes, forced {:?}",
                as_of, tip, min_rows, text_budget, forced
            );
            // The pages hold the rows' text, so fewer snapshots are read through them: the tip's, read with no
            // snapshot named, and two picked ones.
            if place < 3 {
                let named = (place > 0).then_some(*as_of);
                let expected = if place > 0 { expected } else { &recorded.last().unwrap().1 };
                let pages = fixture.pages(named).map(|(rows, _)| rows);
                prop_assert_eq!(
                    pages.as_ref(), Ok(expected),
                    "the pages as of {:?} at the tip {}", named, tip
                );
            }
        }
    }
}

/// Find through the gateway over the same store: the gateway's seam to the daemon answered in this process by
/// the functions the routes `kernel.read` and `kernel.chain` call, with writes of the test's own between the
/// gateway's calls. The answer is held to the unpaged read of the snapshot the Find's first page was read at.
mod through_the_gateway {
    use std::path::Path;
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    use portable_contract::{
        BindBody, BindRequest, Coverage, FindBody, FindRequest, Freshness, Gap, RankEntry,
        ReadBody, ReadOutcome, ReadRequest, expired, rank,
    };
    use portable_gateway::{
        CallFailed, Daemon, Gateway, GatewayConfig, Received, Rows, Unreachable,
    };
    use serde_json::json;

    use super::super::{MAX_READ_ROW_BYTES, MAX_READ_ROWS, Page, RowSelection, read_visible_page};
    use super::*;
    use crate::kernel_routes::chain::{
        Bounds, ChainEntry, MAX_CHAIN_HOPS, MAX_CHAIN_REPLY_BYTES, MAX_CHAIN_ROWS, chain_entries,
    };
    use crate::kernel_routes::chain_memo::{ChainMemo, MEMO_ENTRIES};

    /// What the finds of the random histories reached: `complete`, `complete` with rows of the binding's memory
    /// past the scan bound, `partial` with `scan_bound`, `partial` with `read_interrupted`, finds of more than
    /// one page, finds with a write between their calls, results read back with their content, expired memories
    /// among the rows searched, and finds whose results' heads took more than one read.
    pub(super) static FINDS: [AtomicUsize; 9] = [const { AtomicUsize::new(0) }; 9];

    /// The store, what the test wrote, and the writes it makes between the gateway's calls.
    pub(super) struct World {
        pub(super) fixture: Fixture,
        pub(super) ids: Vec<String>,
        pub(super) domains: HashMap<String, &'static str>,
        pub(super) revision: i64,
        /// Each write with the number of the call it is made ahead of; the first page's read is call 0.
        pub(super) between: Vec<(usize, Step)>,
        calls: usize,
        /// The page reads among the calls that named no object id.
        pages: usize,
        /// The reads among the calls that named object ids: the reads of the results' heads.
        heads: usize,
        /// The chain lookups the gateway sent, and how many of them the last Find sent.
        lookups: usize,
        pub(super) find_lookups: usize,
        /// The first page's snapshot, and what the unpaged read serves at it.
        searched: Option<(i64, Vec<Served>)>,
        memo: ChainMemo,
    }

    impl World {
        pub(super) fn new(fixture: Fixture) -> Self {
            Self {
                fixture,
                ids: Vec::new(),
                domains: HashMap::new(),
                revision: 0,
                between: Vec::new(),
                calls: 0,
                pages: 0,
                heads: 0,
                lookups: 0,
                find_lookups: 0,
                searched: None,
                memo: ChainMemo::new(MEMO_ENTRIES),
            }
        }

        pub(super) fn write(&mut self, step: Step) {
            self.revision += 1;
            self.fixture
                .apply(step, self.revision, &mut self.ids, &mut self.domains);
        }

        /// Makes the writes that stand ahead of the next call.
        fn next_call(&mut self) {
            let call = self.calls;
            self.calls += 1;
            let due: Vec<Step> = self
                .between
                .iter()
                .filter(|(ahead_of, _)| *ahead_of == call)
                .map(|(_, step)| step.clone())
                .collect();
            for step in due {
                self.write(step);
            }
        }
    }

    /// The gateway's seam to the daemon, answered from the world's store.
    struct InProcess(Arc<Mutex<World>>);

    impl Daemon for InProcess {
        type Route = ();

        async fn open(&self, _: &Path, _: &str) -> Result<(), Unreachable> {
            Ok(())
        }

        async fn read(&self, _: &(), rows: Rows<'_>, _: Duration) -> Result<Vec<u8>, CallFailed> {
            let mut world = self.0.lock().unwrap();
            world.next_call();
            let budget = EvalBudget::unbounded();
            let (store, binding) = (&world.fixture.store, &world.fixture.binding);
            let page = match rows {
                Rows::Tip => newest_page(store, binding, SURFACE, None, None, &budget),
                Rows::Next(next) => {
                    let before = ReadCursor {
                        created_commit_seq: i64::try_from(next.created_commit_seq).unwrap(),
                        object_id: next.object_id.clone(),
                    };
                    let as_of = i64::try_from(next.as_of).unwrap();
                    newest_page(store, binding, SURFACE, Some(as_of), Some(before), &budget)
                }
                Rows::Objects { ids, as_of } => {
                    let ids: Vec<String> = ids.iter().map(|id| (*id).to_owned()).collect();
                    read_visible_page(
                        store,
                        binding,
                        SURFACE,
                        as_of.map(|as_of| i64::try_from(as_of).unwrap()),
                        RowSelection::Objects(&ids),
                        None,
                        (MAX_READ_ROWS, MAX_READ_ROW_BYTES),
                        true,
                        Some(&budget),
                    )
                    .map(Page::from)
                }
            }
            .map_err(|_| CallFailed::Answered)?;
            if matches!(rows, Rows::Objects { .. }) {
                world.heads += 1;
            } else {
                world.pages += 1;
                if world.searched.is_none() {
                    let served = world.fixture.full(page.known_as_of);
                    world.searched = Some((page.known_as_of, served));
                }
            }
            encode_page(&page, false).map_err(|_| CallFailed::Answered)
        }

        async fn chain(&self, _: &(), ids: &[&str], _: Duration) -> Result<Vec<u8>, CallFailed> {
            let mut world = self.0.lock().unwrap();
            world.next_call();
            world.lookups += 1;
            let entries = world.chains(ids, true).ok_or(CallFailed::Answered)?;
            let body = json!({"state": {"kind": "available"}, "chains": entries});
            Ok(serde_json::to_vec(&body).unwrap())
        }
    }

    impl World {
        /// The entries `kernel.chain` answers for `ids` at the tip, under the route's bounds, with the world's memo
        /// or with none.
        fn chains(&self, ids: &[&str], remembered: bool) -> Option<Vec<ChainEntry>> {
            let ids: Vec<String> = ids.iter().map(|id| (*id).to_owned()).collect();
            let bounds = Bounds {
                max_hops: MAX_CHAIN_HOPS,
                rows: MAX_CHAIN_ROWS,
                reply_bytes: MAX_CHAIN_REPLY_BYTES,
            };
            let binding = &self.fixture.binding;
            let mut filter = ScopeFilter::new(binding);
            let read =
                self.fixture
                    .store
                    .preview_within_budget(&EvalBudget::unbounded(), |preview| {
                        let memo = self.memo.of(binding, preview);
                        let memo = remembered.then_some(&memo);
                        chain_entries(preview, &mut filter, &ids, bounds, memo)
                    });
            read.ok().map(|(_, entries)| entries)
        }

        /// The key of the record `object_id` belongs to, the first id of its chain, read with no memo.
        fn key_of(&self, object_id: &str) -> String {
            match self.chains(&[object_id], false).as_deref() {
                Some([ChainEntry::Resolved { first_id, .. }]) => first_id.clone(),
                other => panic!("the chain of {object_id} is {other:?}"),
            }
        }

        /// The best `limit` records for `query` among the first `bound` rows of the binding's memory that the
        /// snapshot searched holds, less the expired ones, in rank order, by the contract crate's reference
        /// ranking over the unpaged read; the count of the binding's rows in that snapshot; and the count of
        /// the expired ones among the first `bound`.
        fn best(&self, query: &str, limit: usize, bound: usize) -> (Vec<Best>, usize, usize) {
            let (_, served) = self.searched.as_ref().expect("the find read a page");
            let memory: Vec<&Served> = served
                .iter()
                .filter(|row| row.object_kind == "decision" && row.domain_id == MEMORY_DOMAIN)
                .collect();
            let live: Vec<(&Served, String)> = memory
                .iter()
                .take(bound)
                .filter_map(|row| {
                    let (kind, summary, rationale) = &self.fixture.written[&row.object_id];
                    let live = !expired(kind, summary, RECEIVED_MS);
                    live.then(|| (*row, format!("{summary}\n{rationale}")))
                })
                .collect();
            let entries: Vec<RankEntry<'_>> = live
                .iter()
                .map(|(row, text)| RankEntry {
                    text,
                    recency: u64::try_from(row.created_commit_seq).unwrap(),
                    id: row.object_id.as_bytes(),
                })
                .collect();
            let ranked = rank(query, limit, &entries)
                .into_iter()
                .map(|place| {
                    let row = live[place].0;
                    Best {
                        key: self.key_of(&row.object_id),
                        revision: u64::try_from(row.source_revision).unwrap(),
                        labeled: row.labeled,
                        object_id: row.object_id.clone(),
                    }
                })
                .collect();
            let expired = memory.len().min(bound) - live.len();
            (ranked, memory.len(), expired)
        }
    }

    /// The wall time every Find of the test is received at, in milliseconds.
    const RECEIVED_MS: u64 = 1_000_000;

    /// The Reads of written and unwritten ids that answered as expected: `missing`, `changed`, `content`.
    pub(super) static READS: [AtomicUsize; 3] = [const { AtomicUsize::new(0) }; 3];

    /// What a Read of a key answers on a store that stands still: `missing`, `changed` with the current key and
    /// revision, or the content of the object named, at its revision.
    #[derive(Debug, Clone, PartialEq, Eq)]
    enum Expected {
        Missing,
        Changed(String, u64),
        Content(String, u64),
    }

    impl Expected {
        fn place(&self) -> usize {
            match self {
                Self::Missing => 0,
                Self::Changed(..) => 1,
                Self::Content(..) => 2,
            }
        }
    }

    fn expected_word(expected: &Expected) -> String {
        match expected {
            Expected::Missing => "missing".to_owned(),
            Expected::Changed(key, revision) => format!("changed to {key} at {revision}"),
            Expected::Content(object_id, revision) => {
                format!("the content of {object_id} at {revision}")
            }
        }
    }

    impl World {
        /// What a Read of `key` at `revision` answers at the tip, by the chain of `key`, read with no memo, and
        /// the unpaged read: `missing` for a key that leads to no record of the binding's memory that the surface
        /// serves, the content where the key is the head's current key at the head's revision, else `changed`.
        /// Beside it, the head's revision, or 0 where the key leads to none. With no `revision`, the head's own.
        fn read_of(&self, key: &str, revision: Option<u64>) -> (u64, Expected) {
            let entries = self.chains(&[key], false).unwrap_or_default();
            let Some(ChainEntry::Resolved {
                head_id,
                head_first_id,
                head_revision,
                head_live: true,
                ..
            }) = entries.into_iter().next()
            else {
                return (0, Expected::Missing);
            };
            let tip = self.fixture.store.tip().unwrap();
            let served = self.fixture.full(tip).into_iter().any(|row| {
                row.object_id == head_id
                    && row.object_kind == "decision"
                    && row.domain_id == MEMORY_DOMAIN
            });
            let current = u64::try_from(head_revision).unwrap();
            let expected = if !served {
                Expected::Missing
            } else if key == head_first_id && revision.unwrap_or(current) == current {
                Expected::Content(head_id, current)
            } else {
                Expected::Changed(head_first_id, current)
            };
            (current, expected)
        }
    }

    /// One of the best records of a snapshot: its key and revision, whether the surface serves it with a label,
    /// and the object that holds it.
    #[derive(Debug, Clone, PartialEq, Eq)]
    struct Best {
        key: String,
        revision: u64,
        labeled: bool,
        object_id: String,
    }

    /// Whether `part` holds entries of `whole` alone, in the order `whole` holds them.
    fn within<T: PartialEq>(part: &[T], whole: &[T]) -> bool {
        let mut rest = whole.iter();
        part.iter().all(|entry| rest.any(|held| held == entry))
    }

    /// The Reads with a write between their calls: those that answered as the state before the write gives, as
    /// the state after it alone gives, and `unavailable`.
    pub(super) static RACED: [AtomicUsize; 3] = [const { AtomicUsize::new(0) }; 3];

    impl World {
        /// Whether a Read's answer is what `expected` names: the outcome, the key and revision of `changed`,
        /// and for `content` the revision and the text the object was written with.
        fn gives(&self, body: &ReadBody, expected: &Expected) -> bool {
            match (body, expected) {
                (ReadBody::Answered(ReadOutcome::Missing), Expected::Missing) => true,
                (
                    ReadBody::Answered(ReadOutcome::Changed { key, revision }),
                    Expected::Changed(current, at),
                ) => key == current && revision == at,
                (
                    ReadBody::Answered(ReadOutcome::Content {
                        revision, content, ..
                    }),
                    Expected::Content(object_id, at),
                ) => {
                    let (kind, summary, rationale) = &self.fixture.written[object_id];
                    revision == at
                        && content.category == *kind
                        && content.summary == *summary
                        && content.rationale == *rationale
                }
                _ => false,
            }
        }
    }

    /// Answers one Read of `key`, at the revision its head stands at, through a gateway bound to the world's
    /// store, with `step` written ahead of the Read's call `ahead_of` (the read of its head is call 1, and a
    /// second lookup call 2), and holds the answer to the contract's rule for a record that moves while a Read
    /// works: it is what the state before the write gives, what the state after it gives, or `unavailable`.
    pub(super) fn read_between(
        shared: &Arc<Mutex<World>>,
        key: &str,
        ahead_of: usize,
        step: Step,
    ) -> Result<(), String> {
        let (revision, before) = {
            let mut world = shared.lock().unwrap();
            let (current, _) = world.read_of(key, None);
            let before = world.read_of(key, Some(current)).1;
            world.calls = 0;
            world.between = vec![(ahead_of, step)];
            (current, before)
        };
        let frozen = Instant::now();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let answer = runtime.block_on(async {
            let config = GatewayConfig::new("/nonexistent/connection.json");
            let mut gateway = Gateway::with_daemon(config, InProcess(Arc::clone(shared)))
                .with_clock(move || frozen);
            let bind = BindRequest {
                request_id: "b-1".to_owned(),
                versions: vec![1],
                workspace: "ws-scan".to_owned(),
                principal: "p-1".to_owned(),
                host_session: "s-1".to_owned(),
                sources: vec!["memory".to_owned()],
                operations: vec!["find".to_owned(), "read".to_owned()],
                directory: None,
                existing_project: false,
            };
            let BindBody::Bound { handle, .. } = gateway.bind(&bind).await.body else {
                return Err("the Bind was refused".to_owned());
            };
            let read = ReadRequest {
                request_id: "r-3".to_owned(),
                handle,
                source: "memory".to_owned(),
                key: key.to_owned(),
                revision,
                deadline_ms: 5_000,
            };
            Ok(gateway.read(&read, frozen).await)
        })?;
        let mut world = shared.lock().unwrap();
        world.between.clear();
        let after = world.read_of(key, Some(revision)).1;
        let unavailable = matches!(answer.body, ReadBody::Answered(ReadOutcome::Unavailable));
        let place = if world.gives(&answer.body, &before) {
            0
        } else if world.gives(&answer.body, &after) {
            1
        } else if unavailable {
            2
        } else {
            let got = match &answer.body {
                ReadBody::Answered(ReadOutcome::Content { revision, .. }) => {
                    format!("content at {revision}")
                }
                ReadBody::Answered(ReadOutcome::Changed { key, revision }) => {
                    format!("changed to {key} at {revision}")
                }
                ReadBody::Answered(ReadOutcome::Missing) => "missing".to_owned(),
                _ => "another outcome".to_owned(),
            };
            return Err(format!(
                "the Read of {key} at {revision} answers {got}; the state before the write gives {}, and the \
                 state after it {}",
                expected_word(&before),
                expected_word(&after)
            ));
        };
        RACED[place].fetch_add(1, Ordering::Relaxed);
        Ok(())
    }

    /// The queries of the random finds: the words the rows' texts hold, alone and together, numbers that some
    /// rows hold, a word none holds, and queries with no term.
    pub(super) const QUERIES: [&str; 12] = [
        "alpha",
        "bravo",
        "alpha bravo",
        "charlie",
        "alpha charlie",
        "bravo charlie alpha",
        "zulu",
        "",
        "alpha 12",
        "bravo 23 24",
        "charlie 31 alpha",
        "a",
    ];

    /// Answers one Find of `query` at `limit` through a gateway bound to the world's store, with `scan_bound`
    /// where one is given and the world's writes between its calls, and holds the answer to the unpaged read of
    /// the snapshot its first page was read at:
    ///
    /// - the results are entries of the best `limit` among the rows the scan bound lets it rank, in their order;
    /// - a `complete` answer holds the best `limit` of every row of the binding's memory in that snapshot;
    /// - with no write between the calls, the results are the whole best `limit` of the ranked rows, each with
    ///   a label exactly where the surface serves its row with one, the report is `complete` or `partial` with
    ///   `scan_bound`, and it is `complete` where no row lies past the bound;
    /// - where one read named the results' heads, which is then the Find's last call, each result stands at the
    ///   tip as the row that was ranked, at its revision, whatever was written between the calls;
    /// - where the world holds no write to make, a Read of each of the first three results answers the content
    ///   its row was written with, labeled as the result is, and Reads of three ids the history wrote and of one
    ///   it never wrote answer what the chain of each id and the unpaged read at the tip give.
    pub(super) fn find(
        shared: &Arc<Mutex<World>>,
        query: &str,
        limit: u32,
        scan_bound: Option<usize>,
    ) -> Result<(), String> {
        let tip_before = {
            let mut world = shared.lock().unwrap();
            (world.calls, world.pages, world.heads, world.searched) = (0, 0, 0, None);
            world.lookups = 0;
            world.fixture.store.tip().unwrap()
        };
        let frozen = Instant::now();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async {
            let config = GatewayConfig::new("/nonexistent/connection.json");
            let mut gateway = Gateway::with_daemon(config, InProcess(Arc::clone(shared)))
                .with_clock(move || frozen);
            if let Some(rows) = scan_bound {
                gateway = gateway.with_scan_bound(rows);
            }
            let bind = BindRequest {
                request_id: "b-1".to_owned(),
                versions: vec![1],
                workspace: "ws-scan".to_owned(),
                principal: "p-1".to_owned(),
                host_session: "s-1".to_owned(),
                sources: vec!["memory".to_owned()],
                operations: vec!["find".to_owned(), "read".to_owned()],
                directory: None,
                existing_project: false,
            };
            let BindBody::Bound { handle, .. } = gateway.bind(&bind).await.body else {
                return Err("the Bind was refused".to_owned());
            };
            let request = FindRequest {
                request_id: "f-1".to_owned(),
                handle: handle.clone(),
                query: query.to_owned(),
                sources: vec!["memory".to_owned()],
                limit,
                deadline_ms: 5_000,
                candidates: None,
            };
            let received = Received {
                at: frozen,
                unix_ms: RECEIVED_MS,
            };
            let answer = gateway.find(&request, received).await;
            let FindBody::Found { results, sources } = answer.body else {
                return Err("the Find was refused".to_owned());
            };
            let coverage = sources[0].coverage;
            let got: Vec<(String, u64)> = results
                .iter()
                .map(|result| (result.key.clone(), result.revision))
                .collect();
            let complete = Coverage::Complete {
                freshness: Freshness::Current,
            };
            let to_read: Vec<Best> = {
                let mut world = shared.lock().unwrap();
                world.find_lookups = world.lookups;
                if world.searched.is_none() {
                    // A query with no term reads no page.
                    let none = got.is_empty() && coverage == complete;
                    let told = format!("no page was read, and the answer is {coverage:?} with {got:?}");
                    return none.then_some(()).ok_or(told);
                }
                let wrote_between = world.fixture.store.tip().unwrap() != tip_before;
                let limit = usize::try_from(limit).unwrap();
                let bound = scan_bound.unwrap_or(usize::MAX);
                let (every, memory, _) = world.best(query, limit, usize::MAX);
                let (ranked, _, expired) = world.best(query, limit, bound);
                let pairs = |best: &[Best]| -> Vec<(String, u64)> {
                    best.iter()
                        .map(|best| (best.key.clone(), best.revision))
                        .collect()
                };
                let labels = results
                    .iter()
                    .zip(&ranked)
                    .all(|(result, best)| result.label.is_some() == best.labeled);
                let scan_bound_gap = matches!(
                    coverage,
                    Coverage::Partial { gap: Gap::ScanBound, .. }
                );
                let interrupted = matches!(
                    coverage,
                    Coverage::Partial { gap: Gap::ReadInterrupted, .. }
                );
                let quiet = got == pairs(&ranked)
                    && labels
                    && !interrupted
                    && (memory > bound || coverage == complete);
                // Where one read named the results' heads, it was the Find's last call, and no write follows it:
                // each result stands at the tip as the row that was ranked, at its revision.
                let tip_rows = world.fixture.full(world.fixture.store.tip().unwrap());
                let stands = |result: &(String, u64)| {
                    let ranked = ranked.iter().find(|best| (&best.key, best.revision) == (&result.0, result.1));
                    ranked.is_some_and(|best| {
                        tip_rows.iter().any(|row| {
                            row.object_id == best.object_id
                                && u64::try_from(row.source_revision) == Ok(best.revision)
                        })
                    })
                };
                let held = within(&got, &pairs(&ranked))
                    && (world.heads != 1 || got.iter().all(stands))
                    && (coverage != complete || got == pairs(&every))
                    && (coverage == complete || scan_bound_gap || interrupted)
                    && (!scan_bound_gap || memory > bound)
                    && (wrote_between || quiet);
                for (what, reached) in [
                    (0, coverage == complete),
                    (1, coverage == complete && memory > bound),
                    (2, scan_bound_gap),
                    (3, interrupted),
                    (4, world.pages > 1),
                    (5, wrote_between),
                    (7, expired > 0),
                    (8, world.heads > 1),
                ] {
                    FINDS[what].fetch_add(usize::from(reached), Ordering::Relaxed);
                }
                if !held {
                    return Err(format!(
                        "{coverage:?} with {results:?}; the best of the rows within the bound {ranked:?}, of \
                         every row {every:?}; {memory} rows of memory, bound {scan_bound:?}, wrote between \
                         {wrote_between}"
                    ));
                }
                let reads = if world.between.is_empty() { 3 } else { 0 };
                ranked.into_iter().take(reads).collect()
            };
            for (best, result) in to_read.iter().zip(&results) {
                let read = ReadRequest {
                    request_id: "r-1".to_owned(),
                    handle: handle.clone(),
                    source: "memory".to_owned(),
                    key: result.key.clone(),
                    revision: result.revision,
                    deadline_ms: 5_000,
                };
                let answer = gateway.read(&read, frozen).await;
                let world = shared.lock().unwrap();
                let (kind, summary, rationale) = &world.fixture.written[&best.object_id];
                let outcome = match &answer.body {
                    ReadBody::Answered(ReadOutcome::Content {
                        revision,
                        content,
                        provenance,
                    }) => {
                        let same = *revision == best.revision
                            && content.category == *kind
                            && content.summary == *summary
                            && content.rationale == *rationale
                            && provenance.label.is_some() == best.labeled;
                        if same { "content" } else { "another content" }
                    }
                    ReadBody::Answered(ReadOutcome::Changed { .. }) => "changed",
                    ReadBody::Answered(ReadOutcome::Missing) => "missing",
                    _ => "another outcome",
                };
                if outcome != "content" {
                    return Err(format!(
                        "the Read of the result {} at {}, the object {}, answers {outcome}",
                        result.key, result.revision, best.object_id
                    ));
                }
                FINDS[6].fetch_add(1, Ordering::Relaxed);
            }
            // Where the world holds no write to make, three Reads of ids the history wrote, and one of an id it
            // never wrote, are held to the chain of each id and the unpaged read at the tip.
            let asked: Vec<(String, u64, Expected)> = {
                let world = shared.lock().unwrap();
                let quiet = world.between.is_empty() && !world.ids.is_empty();
                let picks = if quiet { 4 } else { 0 };
                (0..picks)
                    .map(|pick| {
                        let place = (query.len() * 31 + got.len() * 7 + pick * 13) % world.ids.len();
                        let key = match pick {
                            3 => "never-written".to_owned(),
                            _ => world.ids[world.ids.len() - 1 - place].clone(),
                        };
                        let (current, _) = world.read_of(&key, None);
                        // The first asks at the head's revision, which reads the content where the key is
                        // the current one, and the others one ahead of it.
                        let revision = current + u64::from(pick > 0);
                        let expected = world.read_of(&key, Some(revision)).1;
                        (key, revision, expected)
                    })
                    .collect()
            };
            for (key, revision, expected) in asked {
                let read = ReadRequest {
                    request_id: "r-2".to_owned(),
                    handle: handle.clone(),
                    source: "memory".to_owned(),
                    key: key.clone(),
                    revision,
                    deadline_ms: 5_000,
                };
                let answer = gateway.read(&read, frozen).await;
                let world = shared.lock().unwrap();
                let same = world.gives(&answer.body, &expected);
                if !same {
                    let got = match &answer.body {
                        ReadBody::Answered(ReadOutcome::Content { revision, .. }) => {
                            format!("content at {revision}")
                        }
                        ReadBody::Answered(ReadOutcome::Changed { key, revision }) => {
                            format!("changed to {key} at {revision}")
                        }
                        ReadBody::Answered(ReadOutcome::Missing) => "missing".to_owned(),
                        _ => "another outcome".to_owned(),
                    };
                    return Err(format!(
                        "the Read of {key} at {revision} answers {got}, and the chain and the unpaged read give \
                         {}",
                        expected_word(&expected)
                    ));
                }
                READS[expected.place()].fetch_add(1, Ordering::Relaxed);
            }
            Ok(())
        })
    }
}

/// The random finds below reach each kind of answer the test holds: `complete`, `complete` with rows of the
/// binding's memory past the scan bound, `partial` with `scan_bound` and with `read_interrupted`, a scan of more
/// than one page, a write between the gateway's calls, a result read back, and an expired memory among the rows
/// searched. The test's output states the counts.
#[test]
fn the_random_finds_reach_each_kind_of_answer() {
    a_find_through_the_gateway_answers_from_the_snapshot_it_searched();
    let counts = through_the_gateway::FINDS
        .each_ref()
        .map(|count| count.load(Ordering::Relaxed));
    println!(
        "finds complete {}, complete with rows past the scan bound {}, partial with scan_bound {}, partial \
         with read_interrupted {}, of more than one page {}, with a write between their calls {}; results \
         read back {}; finds over an expired memory {}; finds whose heads took more than one read {}",
        counts[0],
        counts[1],
        counts[2],
        counts[3],
        counts[4],
        counts[5],
        counts[6],
        counts[7],
        counts[8]
    );
    assert!(counts[..8].iter().all(|count| *count > 0), "{counts:?}");
    let reads = through_the_gateway::READS
        .each_ref()
        .map(|count| count.load(Ordering::Relaxed));
    println!(
        "reads of written and unwritten ids answered missing {}, changed {}, content {}",
        reads[0], reads[1], reads[2]
    );
    assert!(reads.iter().all(|count| *count > 0), "{reads:?}");
    let raced = through_the_gateway::RACED
        .each_ref()
        .map(|count| count.load(Ordering::Relaxed));
    println!(
        "reads with a write between their calls answered as the state before it {}, as the state after it \
         alone {}, unavailable {}",
        raced[0], raced[1], raced[2]
    );
    assert!(raced[0] > 0 && raced[1] > 0, "{raced:?}");
}

proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig::with_cases(48))]

    /// Over random histories, four Finds through the gateway, the last with writes between its calls, each
    /// answer what `through_the_gateway::find` holds a Find to.
    fn a_find_through_the_gateway_answers_from_the_snapshot_it_searched(
        steps in steps(),
        between in proptest::collection::vec((1..3usize, step_between()), 1..5),
        picks in proptest::collection::vec((0..12usize, 1..7u32, 0..14usize), 4),
    ) {
        use proptest::prelude::*;

        let mut world = through_the_gateway::World::new(Fixture::new());
        for step in steps {
            world.write(step);
        }
        let shared = std::sync::Arc::new(std::sync::Mutex::new(world));
        let last = picks.len() - 1;
        for (place, (query, limit, bound)) in picks.into_iter().enumerate() {
            if place == last {
                shared.lock().unwrap().between.clone_from(&between);
            }
            let scan_bound = (bound > 0).then_some(bound);
            let query = through_the_gateway::QUERIES[query];
            let held = through_the_gateway::find(&shared, query, limit, scan_bound);
            prop_assert_eq!(
                held, Ok(()),
                "the find of {:?} at {} under {:?}, at place {}", query, limit, scan_bound, place
            );
        }
        // Reads of the three newest decisions, each with one of the writes between its calls.
        for (place, (ahead_of, step)) in between.into_iter().take(3).enumerate() {
            let key = shared.lock().unwrap().ids.iter().rev().nth(place).cloned();
            if let Some(key) = key {
                let held = through_the_gateway::read_between(&shared, &key, ahead_of, step);
                prop_assert_eq!(
                    held, Ok(()),
                    "the read of {} with a write ahead of its call {}", key, ahead_of
                );
            }
        }
    }
}

/// Thirty-two memories of one project, each corrected 6,000 times, one correction of each to a commit. The head
/// of such a chain costs a chain lookup 12,000 rows, so one lookup's 262,144 rows name the keys of 21 heads and
/// leave the rest `unresolved`, and a Find of all 32 names the others by further lookups. The Find through the
/// gateway answers the 32 keys `complete`, in more than one lookup, and under a scan bound of 40 rows and a limit
/// of 20 as `through_the_gateway::find` holds every Find.
#[test]
fn a_find_names_each_key_where_its_results_chains_pass_the_rows_of_one_lookup() {
    const RECORDS: usize = 32;
    const LINKS: i64 = 6_000;
    let user = (SourceClass::ExplicitUser, TaintClass::UserExplicit);
    let mut world = through_the_gateway::World::new(Fixture::new());
    let scope = world.fixture.scopes_a[0].clone();
    let mut heads: Vec<String> = Vec::new();
    for round in 0..=LINKS {
        let next: Vec<String> = (0..RECORDS)
            .map(|record| format!("c{record:02}-{round}"))
            .collect();
        let specs: Vec<kernel::DecisionSpec> = next
            .iter()
            .map(|id| {
                world
                    .fixture
                    .spec(id, round + 1, Some(scope.clone()), MEMORY_DOMAIN, 0)
            })
            .collect();
        let wrote = world.fixture.try_write(|envelope| {
            for (place, spec) in specs.into_iter().enumerate() {
                let id = spec.object_id.clone();
                match heads.get(place) {
                    Some(head) => envelope.correct_decision(head, spec).map(drop)?,
                    None => envelope.insert_decision(spec).map(drop)?,
                }
                envelope.record_admission(admission(&id, EventKind::Other, None, user))?;
            }
            Ok(())
        });
        assert!(wrote, "round {round}");
        heads = next;
    }
    world.ids.clone_from(&heads);
    let shared = std::sync::Arc::new(std::sync::Mutex::new(world));
    for (limit, scan_bound) in [(32, None), (20, None), (32, Some(40)), (20, Some(25))] {
        let held = through_the_gateway::find(&shared, "alpha", limit, scan_bound);
        assert_eq!(held, Ok(()), "the find at {limit} under {scan_bound:?}");
        let lookups = shared.lock().unwrap().find_lookups;
        assert!(
            limit < 32 || lookups > 1,
            "the find at {limit} sent {lookups} lookups"
        );
    }
}
