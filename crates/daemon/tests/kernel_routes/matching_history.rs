//! Matching pages against plain pages over stores with history: corrections, merges, folds, retirements,
//! cautions, hiding marks and more than one scope that names the project, read at the snapshot of each commit,
//! once while that commit is the tip and once more behind every later write.
//!
//! Section 7.13 of `docs/host-wire-protocol.md` states the equality these tests hold the route to: read at one
//! snapshot from the first page to the one that says `truncated: false`, the matching pages hold exactly the
//! plain pages' rows of that snapshot that are decision objects of the domain and whose summary, a line feed and
//! rationale hold a term of the query, as the same JSON values in the same order.

use super::*;

/// The ways the pages of a small store are asked for, beside [`ASKINGS`]: one row a page, two rows doubling, and
/// five rows, so a page's end falls inside a commit, at a hidden row and at a row another scope holds.
const SMALL_ASKINGS: [Asking; 4] = [
    Asking {
        first: Some(1),
        doubling: false,
    },
    Asking {
        first: Some(2),
        doubling: true,
    },
    Asking {
        first: Some(5),
        doubling: false,
    },
    Asking {
        first: None,
        doubling: false,
    },
];

/// A live decision the history can correct, merge, fold, retire or mark.
#[derive(Debug, Clone)]
struct Live {
    object_id: String,
    /// Its lineage, which a successor and a fold's survivor share with it.
    lineage: String,
    revision: i64,
    /// The scope it stands under; `None` for the route's own scope.
    scope: Option<String>,
    /// Whether the generator knows that the explicit-search surface serves it: a decision of the domain, admitted,
    /// not `secret`, and made from no row a mark was filed on.
    shown: bool,
}

/// How many writes of each kind the store took.
#[derive(Debug, Default)]
struct Taken {
    inserts: usize,
    store_inserts: usize,
    corrections: usize,
    merges: usize,
    folds: usize,
    retirements: usize,
    cautions: usize,
    hides: usize,
    store_corrections: usize,
    store_retirements: usize,
    store_cautions: usize,
    combined: usize,
    refused: usize,
}

/// A store whose history a generator writes, with the plain rows of each snapshot as they were read while the
/// snapshot's commit was the tip.
struct History {
    daemon: Daemon,
    rng: Lcg,
    /// The digest that names the project in a scope term.
    digest: String,
    /// Whether some texts are heavy: about 20 KiB of words, or 250 to 500 KiB of a control byte, which JSON writes
    /// in six bytes, so that a few such rows pass a page's byte budget.
    heavy: bool,
    /// The id of the route's own scope.
    own: String,
    /// The scopes that name the project beside the route's own: an exact term, a set term and a range term.
    naming: Vec<String>,
    /// Scopes the project's filter refuses: another project's, and one with no project term.
    foreign: Vec<String>,
    other: (RouteHandle, PathBuf),
    live: Vec<Live>,
    next: usize,
    taken: Taken,
    at_tip: Vec<(i64, Vec<Value>)>,
    /// The rows a mark was filed on, taken or not: of such a row, and of a row made from one, the generator does
    /// not know what the surface serves.
    marked: std::collections::HashSet<String>,
    /// The most live rows one check knew the surface to serve.
    known_most: std::cell::Cell<usize>,
    /// The most rows a check found on an automatic surface.
    automatic: std::cell::Cell<usize>,
}

/// A text of up to three of [`WORDS`] behind `lead`.
fn words(rng: &mut Lcg, lead: &str) -> String {
    let mut text = lead.to_owned();
    for _ in 0..rng.below(4) {
        text.push(' ');
        text.push_str(WORDS[rng.below(WORDS.len() as u64) as usize]);
    }
    text
}

/// A scope `scope_id` of the fixture domain with `terms`.
fn scope(scope_id: &str, terms: Vec<ScopeTermSpec>) -> ScopeSpec {
    ScopeSpec {
        terms,
        ..project_scope_spec(scope_id, "")
    }
}

/// A term of `dimension` with the exact value `value`.
fn exact(dimension: &str, value: &str) -> ScopeTermSpec {
    ScopeTermSpec {
        dimension: dimension.to_owned(),
        operator: "exact".to_owned(),
        exact_value: Some(value.to_owned()),
        ..ScopeTermSpec::default()
    }
}

impl History {
    /// A store with the project's own scope, three more scopes that name the project (by an exact term, by a set
    /// and by a range), a scope of another project, a scope whose project term names the project beside a branch
    /// term no route judges, a scope with no project term, another domain and another workspace's route. A
    /// `lone` store holds the project's own scope as the one scope whose project term can match the project, so
    /// its matching pages are walked through that scope's index.
    async fn start(seed: u64, lone: bool) -> Self {
        let (daemon, digest, own) = project_store().await;
        let store = daemon.store();
        let elsewhere = sha256_hex(b"another-project");
        store
            .commit(intent("history-scopes"), |envelope| {
                envelope.insert_domain(kernel::DomainSpec {
                    domain_id: "other-domain".to_owned(),
                    object_id: "other-domain-object".to_owned(),
                    name: "other".to_owned(),
                    source_kind: "fixture".to_owned(),
                    source_id: "other-domain".to_owned(),
                    source_revision: 1,
                    sensitivity: Sensitivity::Normal,
                })?;
                envelope
                    .insert_scope(scope("scope-elsewhere", vec![exact("project", &elsewhere)]))?;
                envelope.insert_scope(scope("scope-no-project", vec![exact("branch", "main")]))?;
                if lone {
                    return Ok(String::new());
                }
                envelope.insert_scope(scope("scope-alias", vec![exact("project", &digest)]))?;
                envelope.insert_scope(scope(
                    "scope-set",
                    vec![ScopeTermSpec {
                        dimension: "project".to_owned(),
                        operator: "set".to_owned(),
                        set_values: Some(vec![elsewhere.clone(), digest.clone()]),
                        ..ScopeTermSpec::default()
                    }],
                ))?;
                envelope.insert_scope(scope(
                    "scope-range",
                    vec![ScopeTermSpec {
                        dimension: "project".to_owned(),
                        operator: "range".to_owned(),
                        range_start: Some("0".to_owned()),
                        range_end: Some("g".to_owned()),
                        ..ScopeTermSpec::default()
                    }],
                ))?;
                envelope.insert_scope(scope(
                    "scope-branch",
                    vec![exact("project", &digest), exact("branch", "main")],
                ))?;
                Ok(String::new())
            })
            .unwrap();
        let other = daemon.bind_project("other-workspace").await;
        let mut history = Self {
            daemon,
            rng: Lcg(seed),
            naming: if lone {
                vec![own.clone()]
            } else {
                ["scope-alias", "scope-set", "scope-range"]
                    .map(str::to_owned)
                    .to_vec()
            },
            foreign: if lone {
                vec!["scope-elsewhere".to_owned(), "scope-no-project".to_owned()]
            } else {
                ["scope-elsewhere", "scope-branch", "scope-no-project"]
                    .map(str::to_owned)
                    .to_vec()
            },
            own,
            heavy: false,
            digest,
            other,
            live: vec![Live {
                object_id: "memory-first".to_owned(),
                lineage: "lineage-memory-first".to_owned(),
                revision: 1,
                scope: None,
                shown: true,
            }],
            next: 0,
            taken: Taken::default(),
            at_tip: Vec::new(),
            marked: std::collections::HashSet::new(),
            known_most: std::cell::Cell::new(0),
            automatic: std::cell::Cell::new(0),
        };
        history.record().await;
        history
    }

    /// Keeps the plain rows of the tip's snapshot as they read while it is the tip.
    async fn record(&mut self) {
        let tip = self.daemon.tip();
        if self.at_tip.last().is_some_and(|(seq, _)| *seq == tip) {
            return;
        }
        let (rows, read_tip) = plain_rows(&self.daemon, tip).await;
        assert_eq!(read_tip, tip);
        self.at_tip.push((tip, rows));
    }

    /// A fresh object id; its lead varies, so the ids of one commit stand in another order than they were written.
    fn fresh(&mut self) -> String {
        const LEADS: [&str; 6] = ["m-", "M-", "a.", "z_", "0", "m"];
        let lead = LEADS[self.rng.below(LEADS.len() as u64) as usize];
        self.next += 1;
        format!("{lead}{:05}", self.next)
    }
}

/// The lineages the generated decisions share, so that a merge and a fold find rows of one lineage.
const LINEAGES: [&str; 3] = ["lineage-a", "lineage-b", "lineage-c"];

impl History {
    /// A route write's spec for `id` of `lineage` at `revision`, its texts of [`WORDS`].
    fn route_spec(&mut self, id: &str, lineage: &str, revision: i64) -> Value {
        let summary = self.text(&format!("memory {id}"));
        let rationale = self.text("because");
        json!({
            "decision_id": format!("decision-{id}"),
            "object_id": id,
            "domain_id": DOMAIN,
            "decision_kind": "memory",
            "payload": {"summary": summary, "rationale": rationale},
            "source_id": lineage,
            "source_revision": revision,
        })
    }

    /// A store decision `id` of `domain_id` and `lineage` at `revision` under `scope_id`, its texts of [`WORDS`].
    fn store_spec(
        &mut self,
        id: &str,
        domain_id: &str,
        scope_id: Option<&str>,
        lineage: &str,
        revision: i64,
    ) -> DecisionSpec {
        let summary = self.text(&format!("memory {id}"));
        let rationale = self.text("because");
        let mut spec = decision(id, domain_id, scope_id.unwrap_or(""), &summary, &rationale);
        spec.scope_id = scope_id.map(str::to_owned);
        spec.source_id = lineage.to_owned();
        spec.source_revision = revision;
        spec
    }

    /// The next revision: one counter for every lineage, so a later row of a lineage is a later revision.
    fn revision(&mut self) -> i64 {
        self.next += 1;
        self.next as i64
    }

    /// Sends `operations` as one route commit, and answers whether the store took it.
    async fn route_commit(&mut self, operations: Vec<Value>) -> bool {
        self.next += 1;
        let key = format!("history-{}", self.next);
        let answer = self.daemon.commit(&key, operations, vec![]).await;
        let taken = state_of(&answer).0 == "available";
        if !taken {
            self.taken.refused += 1;
        }
        taken
    }

    /// A live row of the route's own scope, or of any scope where `any`, taken out of the live rows.
    fn take_live(&mut self, any: bool) -> Option<Live> {
        let fits: Vec<usize> = (0..self.live.len())
            .filter(|&index| any || self.live[index].scope.is_none())
            .collect();
        if fits.is_empty() {
            return None;
        }
        let index = fits[self.rng.below(fits.len() as u64) as usize];
        Some(self.live.swap_remove(index))
    }

    /// Inserts one to six decisions through the route, under its own scope.
    async fn insert(&mut self) {
        let mut rows = Vec::new();
        let mut operations = Vec::new();
        for _ in 0..1 + self.rng.below(6) {
            let id = self.fresh();
            let lineage = LINEAGES[self.rng.below(3) as usize];
            let revision = self.revision();
            let mut spec = self.route_spec(&id, lineage, revision);
            if self.rng.below(8) == 0 {
                spec["sensitivity"] = json!("sensitive");
            }
            operations.push(json!({"op": "insert_decision", "spec": spec}));
            rows.push(Live {
                object_id: id,
                lineage: lineage.to_owned(),
                revision,
                scope: None,
                shown: true,
            });
        }
        if self.route_commit(operations).await {
            self.taken.inserts += 1;
            self.live.extend(rows);
        }
    }
}

impl History {
    /// Corrects a live row of the route's own scope through the route: a successor of a new id takes its place.
    async fn correct(&mut self) {
        let Some(old) = self.take_live(false) else {
            return;
        };
        let id = self.fresh();
        let revision = self.revision();
        let spec = self.route_spec(&id, &old.lineage, revision);
        let operation =
            json!({"op": "supersede_decision", "replaced_object_id": old.object_id, "spec": spec});
        if self.route_commit(vec![operation]).await {
            self.taken.corrections += 1;
            let shown = self.known(&old);
            self.live.push(Live {
                object_id: id,
                revision,
                shown,
                ..old
            });
        } else {
            self.live.push(old);
        }
    }

    /// Merges two or three live rows of one lineage of the route's own scope into one new survivor, in one commit.
    async fn merge(&mut self) {
        let Some(first) = self.take_live(false) else {
            return;
        };
        let mut merged = vec![first];
        while merged.len() < 3 {
            let found = (0..self.live.len()).find(|&index| {
                self.live[index].scope.is_none() && self.live[index].lineage == merged[0].lineage
            });
            match found {
                Some(index) => merged.push(self.live.swap_remove(index)),
                None => break,
            }
        }
        if merged.len() < 2 {
            self.live.extend(merged);
            return;
        }
        let id = self.fresh();
        let revision = self.revision();
        let spec = self.route_spec(&id, &merged[0].lineage, revision);
        let operations = merged
            .iter()
            .map(|old| json!({"op": "supersede_decision", "replaced_object_id": old.object_id, "spec": spec}))
            .collect();
        if self.route_commit(operations).await {
            self.taken.merges += 1;
            let shown = merged.iter().all(|old| self.known(old));
            self.live.push(Live {
                object_id: id,
                revision,
                shown,
                ..merged.swap_remove(0)
            });
        } else {
            self.live.extend(merged);
        }
    }

    /// Folds a live row of the route's own scope into a live row of its lineage that an earlier commit wrote at a
    /// later revision: the survivor keeps its stored row, and no row is written.
    async fn fold(&mut self) {
        let Some(old) = self.take_live(false) else {
            return;
        };
        let survivor = self.live.iter().find(|row| {
            row.scope.is_none() && row.lineage == old.lineage && row.revision > old.revision
        });
        let Some(survivor) = survivor.cloned() else {
            self.live.push(old);
            return;
        };
        let spec = self.route_spec(&survivor.object_id, &survivor.lineage, survivor.revision);
        let operation =
            json!({"op": "supersede_decision", "replaced_object_id": old.object_id, "spec": spec});
        if self.route_commit(vec![operation]).await {
            self.taken.folds += 1;
            // What a fold of a marked row does to its survivor is the daemon's to say.
            if !self.known(&old) {
                self.marked.insert(survivor.object_id);
            }
        } else {
            self.live.push(old);
        }
    }

    /// Retires a live row of any scope that names the project, through the route.
    async fn retire(&mut self) {
        let Some(old) = self.take_live(true) else {
            return;
        };
        let operation = json!({"op": "retire_decision", "object_id": old.object_id});
        if self.route_commit(vec![operation]).await {
            self.taken.retirements += 1;
        } else {
            self.live.push(old);
        }
    }

    /// Files a disposition on a live row of any scope that names the project, through the route: a caution, which
    /// keeps the row served with its label, or a hiding mark. The row stays live in the store either way.
    async fn mark(&mut self) {
        const EVENTS: [&str; 5] = [
            "mark_stale",
            "mark_disputed",
            "explicit_reject",
            "contradict",
            "quarantine",
        ];
        if self.live.is_empty() {
            return;
        }
        let row = self.live[self.rng.below(self.live.len() as u64) as usize].clone();
        let event = self.rng.below(EVENTS.len() as u64) as usize;
        self.marked.insert(row.object_id.clone());
        if self
            .route_commit(vec![disposition(&row.object_id, EVENTS[event])])
            .await
        {
            if event < 2 {
                self.taken.cautions += 1;
            } else {
                self.taken.hides += 1;
            }
        }
    }
}

/// The surfaces a read names.
const SURFACES: [&str; 3] = ["explicit_search", "auto_search", "auto_inject"];

/// The classes a store write is admitted under: an assistant's inference, or the user's explicit word.
fn classes(roll: u64) -> (SourceClass, TaintClass) {
    if roll.is_multiple_of(2) {
        (SourceClass::ModelInference, TaintClass::AssistantInference)
    } else {
        (SourceClass::ExplicitUser, TaintClass::UserExplicit)
    }
}

impl History {
    /// A scope for a store write: mostly one that names the project, the route's own among them, else one the
    /// project's filter refuses, or none.
    fn store_scope(&mut self) -> Option<String> {
        match self.rng.below(12) {
            0..=5 => Some(self.naming[self.rng.below(self.naming.len() as u64) as usize].clone()),
            6 | 7 => Some(self.own.clone()),
            8..=10 => {
                Some(self.foreign[self.rng.below(self.foreign.len() as u64) as usize].clone())
            }
            _ => None,
        }
    }

    /// Whether the project's filter serves the rows of `scope`.
    fn names_project(&self, scope: Option<&String>) -> bool {
        scope.is_some_and(|scope| *scope == self.own || self.naming.contains(scope))
    }

    /// Inserts `least` to `most` decisions straight into the store in one commit, each under a scope of its own choice,
    /// of the domain or of another, of the class `normal` or `secret`, admitted or with no admission at all.
    fn store_insert(&mut self, least: u64, most: u64) {
        let mut specs = Vec::new();
        let mut rows = Vec::new();
        for _ in 0..least + self.rng.below(most + 1 - least) {
            let id = self.fresh();
            let scope = self.store_scope();
            let domain_id = if self.rng.below(5) == 0 {
                "other-domain"
            } else {
                DOMAIN
            };
            let lineage = format!("store-{domain_id}-{}", self.rng.below(2));
            let revision = self.revision();
            let mut spec = self.store_spec(&id, domain_id, scope.as_deref(), &lineage, revision);
            if self.rng.below(10) == 0 {
                spec.sensitivity = Sensitivity::Secret;
            }
            let admitted = self.rng.below(8) != 0;
            let shown =
                admitted && domain_id == DOMAIN && !matches!(spec.sensitivity, Sensitivity::Secret);
            specs.push((spec, admitted, self.rng.below(3), revision));
            if self.names_project(scope.as_ref()) {
                rows.push(Live {
                    object_id: id,
                    lineage,
                    revision,
                    scope,
                    shown,
                });
            }
        }
        self.next += 1;
        let written =
            self.daemon
                .store()
                .commit(intent(&format!("history-{}", self.next)), |envelope| {
                    for (spec, admitted, roll, revision) in specs {
                        let object_id = spec.object_id.clone();
                        let lineage = spec.source_id.clone();
                        envelope.insert_decision(spec)?;
                        if !admitted {
                            continue;
                        }
                        // One admission in three is of code the daemon observed, which the automatic surfaces serve.
                        let request = if roll == 2 {
                            let mut observation = code_observation(revision, &lineage);
                            observation.source_revision = revision;
                            envelope.insert_observation(observation)?;
                            admission(
                                &object_id,
                                EventKind::CodeObserved,
                                Some(&format!("observation-object-{revision}")),
                                (SourceClass::TrustedLocalCode, TaintClass::CurrentCode),
                            )
                        } else {
                            admission(&object_id, EventKind::Other, None, classes(roll))
                        };
                        envelope.record_admission(request)?;
                    }
                    Ok(String::new())
                });
        match written {
            Ok(_) => {
                self.taken.store_inserts += 1;
                self.live.extend(rows);
            }
            Err(_) => self.taken.refused += 1,
        }
    }

    /// A live row a store write made, taken out of the live rows.
    fn take_store_row(&mut self) -> Option<Live> {
        let fits: Vec<usize> = (0..self.live.len())
            .filter(|&index| self.live[index].scope.is_some())
            .collect();
        if fits.is_empty() {
            return None;
        }
        let index = fits[self.rng.below(fits.len() as u64) as usize];
        Some(self.live.swap_remove(index))
    }

    /// Corrects a store row straight in the store: its successor stands under a scope of its own choice, so a
    /// correction can move a memory to another scope that names the project, or out of the project.
    fn store_correct(&mut self) {
        let Some(old) = self.take_store_row() else {
            return;
        };
        let id = self.fresh();
        let scope = self.store_scope();
        let domain_id = if old.lineage.starts_with("store-other-domain") {
            "other-domain"
        } else {
            DOMAIN
        };
        let revision = self.revision();
        let spec = self.store_spec(&id, domain_id, scope.as_deref(), &old.lineage, revision);
        let roll = self.rng.below(2);
        self.next += 1;
        let written =
            self.daemon
                .store()
                .commit(intent(&format!("history-{}", self.next)), |envelope| {
                    envelope.supersede_decision(&old.object_id, spec)?;
                    envelope.record_admission(admission(
                        &id,
                        EventKind::Other,
                        None,
                        classes(roll),
                    ))?;
                    Ok(String::new())
                });
        match written {
            Ok(_) => {
                self.taken.store_corrections += 1;
                if self.names_project(scope.as_ref()) {
                    let shown = self.known(&old);
                    self.live.push(Live {
                        object_id: id,
                        revision,
                        scope,
                        shown,
                        ..old
                    });
                }
            }
            Err(_) => {
                self.taken.refused += 1;
                self.live.push(old);
            }
        }
    }
}

impl History {
    /// Retires a store row straight in the store.
    fn store_retire(&mut self) {
        let Some(old) = self.take_store_row() else {
            return;
        };
        self.next += 1;
        let written =
            self.daemon
                .store()
                .commit(intent(&format!("history-{}", self.next)), |envelope| {
                    envelope.retire_decision(&old.object_id)?;
                    Ok(String::new())
                });
        match written {
            Ok(_) => self.taken.store_retirements += 1,
            Err(_) => {
                self.taken.refused += 1;
                self.live.push(old);
            }
        }
    }

    /// Records an admission event on a live row straight in the store: a caution or a hiding mark.
    fn store_mark(&mut self) {
        const EVENTS: [EventKind; 3] = [
            EventKind::MarkStale,
            EventKind::ExplicitReject,
            EventKind::Quarantine,
        ];
        if self.live.is_empty() {
            return;
        }
        let row = self.live[self.rng.below(self.live.len() as u64) as usize].clone();
        let event = EVENTS[self.rng.below(EVENTS.len() as u64) as usize];
        self.marked.insert(row.object_id.clone());
        let roll = self.rng.below(2);
        self.next += 1;
        let written =
            self.daemon
                .store()
                .commit(intent(&format!("history-{}", self.next)), |envelope| {
                    envelope.record_admission(admission(
                        &row.object_id,
                        event,
                        None,
                        classes(roll),
                    ))?;
                    Ok(String::new())
                });
        match written {
            Ok(_) => self.taken.store_cautions += 1,
            Err(_) => self.taken.refused += 1,
        }
    }

    /// Another workspace's write between the project's commits, and an observation under a scope that names the
    /// project, each holding every word.
    async fn beside(&mut self) {
        let id = self.fresh();
        let text = every_word();
        if self.rng.below(2) == 0 {
            let key = format!("beside-{id}");
            let request = commit_request(
                &self.other.1,
                "session-b",
                &key,
                vec![write(&id, &text, &text)],
                vec![],
            );
            assert_state(
                &self.daemon.call(self.other.0, request).await,
                "available",
                None,
            );
        } else {
            let scope = self.naming[self.rng.below(self.naming.len() as u64) as usize].clone();
            let index = self.revision();
            self.daemon
                .store()
                .commit(intent(&format!("beside-{id}")), |envelope| {
                    let mut observation = code_observation(index, &format!("observed-{id}"));
                    observation.scope_id = Some(scope);
                    observation.payload.summary = text;
                    envelope.insert_observation(observation)?;
                    Ok(String::new())
                })
                .unwrap();
        }
    }

    /// One write of the history, of a kind the generator chooses.
    async fn step(&mut self) {
        match self.rng.below(20) {
            0..=3 => self.insert().await,
            4..=6 => self.store_insert(1, 5),
            7 | 8 => self.correct().await,
            9 => self.merge().await,
            10 => self.fold().await,
            11 | 12 => self.retire().await,
            13 | 14 => self.mark().await,
            15 => self.store_correct(),
            16 => self.store_retire(),
            17 => self.store_mark(),
            18 => self.beside().await,
            _ => self.combined().await,
        }
    }
}

/// A row's place in serving order and what the surface says of it, for a difference's report.
fn brief(row: &Value) -> String {
    format!(
        "{}@{}({},inv={},by={})",
        row["object"]["object_id"].as_str().unwrap_or("?"),
        row["object"]["created_commit_seq"],
        row["visibility"].as_str().unwrap_or("?"),
        row["object"]["invalidated_commit_seq"],
        row["object"]["superseded_by"],
    )
}

/// The rows of the matching pages of `query` at `as_of`, asked as `asking` says, each page sending the `next` of
/// the page before it as `before`; or what stopped the read: a page that is not `available`, one whose
/// `known_as_of`, `tip` or `next` is not what Section 7.13 gives, or pages that never end.
async fn matching_rows(
    daemon: &Daemon,
    query: &str,
    as_of: i64,
    tip: i64,
    asking: Asking,
) -> Result<Vec<Value>, String> {
    matching_rows_behind(daemon, "explicit_search", query, as_of, tip, asking, None).await
}

/// [`matching_rows`] of the pages of `surface` behind the position `first`.
async fn matching_rows_behind(
    daemon: &Daemon,
    surface: &str,
    query: &str,
    as_of: i64,
    tip: i64,
    asking: Asking,
    first: Option<Value>,
) -> Result<Vec<Value>, String> {
    let mut rows: Vec<Value> = Vec::new();
    let mut before: Option<Value> = first;
    let mut most = asking.first;
    for _ in 0..20_000 {
        let mut request = matching_request(&daemon.project, query, as_of, before.as_ref(), most);
        request["surface"] = json!(surface);
        let page = daemon.call(daemon.route, request).await;
        if state_of(&page).0 != "available" {
            return Err(format!(
                "the page behind {before:?} answers {}",
                page["state"]
            ));
        }
        // A tip below zero holds no page to a tip: a writer races the read.
        if page["known_as_of"] != json!(as_of) || (tip >= 0 && page["tip"] != json!(tip)) {
            return Err(format!(
                "the page behind {before:?} answers known_as_of {} and tip {}, not {as_of} and {tip}",
                page["known_as_of"], page["tip"]
            ));
        }
        let served = page["rows"].as_array().unwrap();
        if most.is_some_and(|most| served.len() > most) {
            return Err(format!(
                "a page of {} rows, asked for {most:?}",
                served.len()
            ));
        }
        rows.extend(served.iter().cloned());
        let truncated = page["truncated"].as_bool().unwrap();
        match (truncated, page.get("next")) {
            (false, None) => return Ok(rows),
            (true, Some(next)) => {
                let place = (
                    next["created_commit_seq"].as_i64().unwrap(),
                    next["object_id"].as_str().unwrap().to_owned(),
                );
                let stands = rows.last().map(position).is_none_or(|last| {
                    if place.1.is_empty() {
                        behind(&place, &last)
                    } else {
                        place == last
                    }
                });
                let moved = before.as_ref().is_none_or(|before| {
                    let before = (
                        before["created_commit_seq"].as_i64().unwrap(),
                        before["object_id"].as_str().unwrap().to_owned(),
                    );
                    behind(&place, &before)
                });
                if !stands || !moved {
                    return Err(format!(
                        "the page behind {before:?} answers the next {next}"
                    ));
                }
                before = Some(next.clone());
            }
            (truncated, next) => {
                return Err(format!(
                    "a page with truncated {truncated} and the next {next:?}"
                ));
            }
        }
        if asking.doubling {
            most = most.map(|most| (most * 2).min(8_192));
        }
    }
    Err("the pages never end".to_owned())
}

/// Where `got` differs from `expected`: the first place, with the rows around it on both sides.
fn difference(expected: &[Value], got: &[Value]) -> Option<String> {
    if expected == got {
        return None;
    }
    let at = (0..expected.len().max(got.len()))
        .find(|&index| expected.get(index) != got.get(index))
        .unwrap();
    let around = |rows: &[Value]| -> Vec<String> {
        rows.iter()
            .skip(at.saturating_sub(1))
            .take(3)
            .map(brief)
            .collect()
    };
    let same_place = expected.get(at).map(position) == got.get(at).map(position);
    let detail = if same_place {
        format!("\n    plain    {}\n    matching {}", expected[at], got[at])
    } else {
        String::new()
    };
    Some(format!(
        "{} rows against {}, first at {at}: the plain pages hold {:?}, the matching pages {:?}{detail}",
        expected.len(),
        got.len(),
        around(expected),
        around(got),
    ))
}

impl History {
    /// Holds the snapshot `as_of` to Section 7.13 and adds each difference to `differences`: the matching pages
    /// of each query, asked one way of `askings`, against the plain pages' rows that hold a term; and, with
    /// `recorded`, the plain pages against the plain pages read while the snapshot's commit was the tip.
    async fn check(
        &self,
        as_of: i64,
        recorded: Option<&[Value]>,
        askings: &[Asking],
        differences: &mut Vec<String>,
    ) {
        let (plain, tip) = plain_rows(&self.daemon, as_of).await;
        if let Some(found) = recorded.and_then(|recorded| difference(recorded, &plain)) {
            differences.push(format!(
                "snapshot {as_of} at tip {tip}: the plain pages against those read while it was the tip: {found}"
            ));
        }
        for (index, query) in QUERIES.iter().enumerate() {
            let asking = askings[(as_of as usize + index) % askings.len()];
            let expected = holding_a_term(&plain, query);
            let found = match matching_rows(&self.daemon, query, as_of, tip, asking).await {
                Ok(rows) => difference(&expected, &rows),
                Err(stopped) => Some(stopped),
            };
            if let Some(found) = found {
                differences.push(format!(
                    "snapshot {as_of} at tip {tip}, {query:?} asked {asking:?}: {found}"
                ));
            }
        }
        // One automatic surface a snapshot, for two of the queries: it serves the rows admitted as observed code.
        let surface = SURFACES[1 + (as_of as usize) % 2];
        let automatic = match plain_rows_behind(&self.daemon, surface, as_of, None).await {
            Ok(rows) => rows,
            Err(state) => {
                differences.push(format!(
                    "snapshot {as_of}: a plain page of {surface} answers {state}"
                ));
                return;
            }
        };
        self.automatic
            .set(self.automatic.get().max(automatic.len()));
        for query in [QUERIES[0], QUERIES[5]] {
            let asking = askings[as_of as usize % askings.len()];
            let expected = holding_a_term(&automatic, query);
            let rows =
                matching_rows_behind(&self.daemon, surface, query, as_of, tip, asking, None).await;
            let found = match rows {
                Ok(rows) => difference(&expected, &rows),
                Err(stopped) => Some(stopped),
            };
            if let Some(found) = found {
                differences.push(format!(
                    "snapshot {as_of} at tip {tip}, {surface}, {query:?} asked {asking:?}: {found}"
                ));
            }
        }
    }
}

/// Over five generated histories of 160 writes each, the matching pages of each query equal the plain pages' rows
/// that hold a term at the snapshot of every commit: read while that commit is the tip, and read again behind
/// every later write, where the plain pages also equal the plain pages read at the tip. A snapshot ahead of the
/// tip answers a matching read as it answers a plain one. Two stores hold the project's own scope alone, which the
/// walk reads by its index; two hold three more scopes that name the project; and one holds 520 more, past the
/// scopes a read lists.
#[tokio::test]
async fn matching_pages_equal_the_plain_pages_at_each_snapshot_of_a_history() {
    let mut differences = Vec::new();
    for seed in [86, 1_483, 7, 2_026, 520] {
        let mut history = History::start(seed, seed % 2 == 1).await;
        if seed == 520 {
            history.crowd(520);
        }
        for _ in 0..160 {
            history.step().await;
            history.record().await;
            let tip = history.daemon.tip();
            let (_, rows) = &history.at_tip[history.at_tip.len() - 1];
            let apart = history.against_the_writes(rows);
            differences.extend(
                apart
                    .into_iter()
                    .map(|found| format!("seed {seed}, at the tip {tip}: {found}")),
            );
            history
                .check(tip, None, &SMALL_ASKINGS, &mut differences)
                .await;
        }
        assert_eq!(history.walks_by_scope(), seed % 2 == 1, "seed {seed}");
        let taken = &history.taken;
        eprintln!(
            "seed {seed}: {taken:?}, {} snapshots, up to {} rows on an automatic surface, up to {} live rows known served",
            history.at_tip.len(),
            history.automatic.get(),
            history.known_most.get()
        );
        assert!(
            history.automatic.get() > 0 && history.known_most.get() > 20,
            "seed {seed}"
        );
        for reached in [
            taken.inserts,
            taken.store_inserts,
            taken.corrections,
            taken.merges,
            taken.folds,
            taken.retirements,
            taken.cautions,
            taken.hides,
            taken.store_corrections,
            taken.store_retirements,
            taken.store_cautions,
            taken.combined,
        ] {
            assert!(reached > 0, "seed {seed}: {taken:?}");
        }
        let tip = history.daemon.tip();
        for as_of in 1..history.at_tip[0].0 {
            history
                .check(as_of, None, &SMALL_ASKINGS, &mut differences)
                .await;
        }
        for (as_of, recorded) in &history.at_tip {
            history
                .check(*as_of, Some(recorded), &SMALL_ASKINGS, &mut differences)
                .await;
        }
        let ahead = history.daemon.read("explicit_search", Some(tip + 1)).await;
        let request = matching_request(&history.daemon.project, QUERIES[0], tip + 1, None, None);
        let matching = history.daemon.call(history.daemon.route, request).await;
        if ahead["state"] != matching["state"] {
            differences.push(format!(
                "a snapshot ahead of the tip answers a plain read {} and a matching read {}",
                ahead["state"], matching["state"]
            ));
        }
        history.daemon.handler.shutdown().await.unwrap();
    }
    assert!(
        differences.is_empty(),
        "{} differences, the first of them:\n{}",
        differences.len(),
        differences[..differences.len().min(12)].join("\n")
    );
}

impl History {
    /// Whether the store's matching walk at the tip reads one scope's decisions through the scope index, the form
    /// the kernel takes where exactly one scope's project term can match the project.
    fn walks_by_scope(&self) -> bool {
        let store = self.daemon.store();
        let found = store
            .matching_decisions_within_budget(
                store.tip().unwrap(),
                None,
                kernel::ScopeTermFilter {
                    dimension: kernel::Dimension::Project,
                    value: &self.digest,
                },
                &kernel::ProjectScope::new(&self.digest).unwrap(),
                Some(&self.own),
                kernel::WalkBounds {
                    decisions: usize::MAX,
                    payload_bytes: u64::MAX,
                    largest_payload: u64::MAX,
                },
                &mut |_| false,
                &kernel::applicability::EvalBudget::unbounded(),
            )
            .unwrap();
        found.by_scope
    }
}

/// Object ids of shapes a caller can send: characters JSON escapes, control characters, a NUL, text that reads as
/// a JSON number, word or container, white space at an end, and characters outside ASCII.
const ODD_IDS: [&str; 26] = [
    "nul\u{0}tail",
    "nul\u{0}other",
    "tab\tid",
    "line\nfeed",
    "quote\"id",
    "back\\slash",
    "\u{e9}-accent",
    "e\u{301}-combining",
    "\u{1f980}",
    " lead-space",
    "trail-space ",
    "a/b",
    "%",
    "_",
    "'",
    "\u{feff}bom",
    "\u{200b}zwsp",
    "\u{7f}del",
    "\u{1}soh",
    "UPPER",
    "upper",
    "1e3",
    "0x10",
    "true",
    "null",
    "[1]",
];

/// A store whose rows have ids of [`ODD_IDS`], written through the route and straight into the store, serves on
/// its matching pages each row its plain pages serve.
#[tokio::test]
async fn rows_of_odd_ids_are_on_the_matching_pages_where_they_are_on_the_plain_pages() {
    let (daemon, _, own) = project_store().await;
    let mut written = Vec::new();
    for (index, id) in ODD_IDS.iter().enumerate() {
        let answer = daemon
            .commit(
                &format!("odd-{index}"),
                vec![write(id, "an odd id \u{e9}t\u{e9}", "because")],
                vec![],
            )
            .await;
        if state_of(&answer).0 == "available" {
            written.push((*id).to_owned());
        } else {
            eprintln!("the route refuses the id {id:?}: {}", answer["state"]);
        }
        let id = format!("s{id}");
        let stored = daemon
            .store()
            .commit(intent(&format!("odd-store-{index}")), |envelope| {
                envelope.insert_decision(decision(
                    &id,
                    DOMAIN,
                    &own,
                    "an odd id \u{e9}t\u{e9}",
                    "",
                ))?;
                envelope.record_admission(admission(
                    &id,
                    EventKind::Other,
                    None,
                    (SourceClass::ExplicitUser, TaintClass::UserExplicit),
                ))?;
                Ok(String::new())
            });
        match stored {
            Ok(_) => written.push(id),
            Err(error) => eprintln!("the store refuses the id {id:?}: {error:?}"),
        }
    }
    let as_of = daemon.tip();
    let (plain, tip) = plain_rows(&daemon, as_of).await;
    let expected = holding_a_term(&plain, QUERIES[0]);
    let served: Vec<&str> = expected
        .iter()
        .map(|row| row["object"]["object_id"].as_str().unwrap())
        .collect();
    for id in &written {
        assert!(
            served.contains(&id.as_str()),
            "the plain pages hold no row {id:?}"
        );
    }
    let mut differences = Vec::new();
    for asking in SMALL_ASKINGS {
        let found = match matching_rows(&daemon, QUERIES[0], as_of, tip, asking).await {
            Ok(rows) => difference(&expected, &rows),
            Err(stopped) => Some(stopped),
        };
        differences.extend(found.map(|found| format!("asked {asking:?}: {found}")));
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
    daemon.handler.shutdown().await.unwrap();
}

/// Over two generated histories of more decisions under the project's scopes than one walk tests, the matching
/// pages of each query, asked the three ways a pager of large pages asks, equal the plain pages' rows that hold a
/// term, at snapshots spread over the history and read behind every later write. Each round is one commit of 30
/// to 90 new decisions and six writes of the history beside it, so a walk's bound and a page's end fall among
/// corrections, merges, folds, retirements, cautions, hiding marks, rows of another domain and rows of scopes the
/// project's filter refuses. One store holds the project's own scope alone, which the walk reads by its index.
#[tokio::test]
async fn matching_pages_equal_the_plain_pages_past_a_walks_bound_over_a_history() {
    let mut differences = Vec::new();
    for (seed, lone) in [(11, false), (12, true)] {
        let mut history = History::start(seed, lone).await;
        for round in 0..600 {
            history.store_insert(30, 90);
            for _ in 0..6 {
                history.step().await;
            }
            if round % 40 == 39 || round > 596 {
                history.record().await;
            }
        }
        assert_eq!(history.walks_by_scope(), lone, "seed {seed}");
        let (_, plain) = &history.at_tip[history.at_tip.len() - 1];
        let tested = plain
            .iter()
            .filter(|row| row["object"]["object_kind"] == "decision")
            .count();
        eprintln!(
            "seed {seed}: {:?}, {} snapshots, {tested} served decisions at the tip",
            history.taken,
            history.at_tip.len()
        );
        assert!(tested > 2 * 8_192, "seed {seed}: {tested}");
        for (as_of, recorded) in &history.at_tip {
            history
                .check(*as_of, Some(recorded), &ASKINGS, &mut differences)
                .await;
        }
        history.daemon.handler.shutdown().await.unwrap();
    }
    assert!(
        differences.is_empty(),
        "{} differences, the first of them:\n{}",
        differences.len(),
        differences[..differences.len().min(12)].join("\n")
    );
}

/// The rows of the plain pages of `surface` at `as_of` behind the position `first`, or the state of a page that is
/// not `available`.
async fn plain_rows_behind(
    daemon: &Daemon,
    surface: &str,
    as_of: i64,
    first: Option<Value>,
) -> Result<Vec<Value>, Value> {
    let mut rows: Vec<Value> = Vec::new();
    let mut before = first;
    loop {
        let mut request = read_request(&daemon.project, SESSION, surface, Some(as_of));
        if let Some(before) = &before {
            request["before"] = before.clone();
        }
        let page = daemon.call(daemon.route, request).await;
        if state_of(&page).0 != "available" {
            return Err(page["state"].clone());
        }
        rows.extend(page["rows"].as_array().unwrap().iter().cloned());
        if page["truncated"] == false {
            return Ok(rows);
        }
        let (created_commit_seq, object_id) = position(rows.last().unwrap());
        before = Some(json!({"created_commit_seq": created_commit_seq, "object_id": object_id}));
    }
}

/// A matching read answers as the plain read does at a snapshot no store holds and behind a position no page
/// answered: a snapshot ahead of the tip, at zero and below it; and positions of a commit ahead of the snapshot,
/// of no commit, between two rows of a commit, at a row's id and behind the last id of a commit. Where the plain
/// read serves pages, the matching pages behind the same position hold their rows that hold a term.
#[tokio::test]
async fn a_matching_read_at_any_snapshot_and_behind_any_position_answers_as_the_plain_read_does() {
    let mut differences = Vec::new();
    for (seed, lone) in [(5, false), (6, true)] {
        let mut history = History::start(seed, lone).await;
        for _ in 0..80 {
            history.step().await;
        }
        let daemon = &history.daemon;
        let tip = daemon.tip();
        let (plain, _) = plain_rows(daemon, tip).await;
        let ids: Vec<String> = plain.iter().map(|row| position(row).1).collect();
        for as_of in [tip + 1, tip + 1_000, i64::MAX, 0, -1, i64::MIN] {
            let plain = daemon.read("explicit_search", Some(as_of)).await;
            let request = matching_request(&daemon.project, QUERIES[0], as_of, None, None);
            let matching = daemon.call(daemon.route, request).await;
            let rows = holding_a_term(plain["rows"].as_array().unwrap_or(&Vec::new()), QUERIES[0]);
            if plain["state"] != matching["state"]
                || matching["rows"].as_array().unwrap_or(&Vec::new()) != &rows
            {
                differences.push(format!(
                    "seed {seed}, the snapshot {as_of} at tip {tip}: a plain read answers {} and a matching read {}",
                    plain["state"], matching["state"]
                ));
            }
        }
        let mut rng = Lcg(seed);
        for round in 0..240 {
            let as_of = if rng.below(3) == 0 {
                1 + rng.below(tip as u64) as i64
            } else {
                tip
            };
            let commit = match rng.below(10) {
                0 => i64::MAX,
                1 => i64::MIN,
                2 => 0,
                3 => -1,
                4 => as_of + 1 + rng.below(3) as i64,
                _ => 1 + rng.below(as_of as u64) as i64,
            };
            let id = &ids[rng.below(ids.len() as u64) as usize];
            let object_id = match rng.below(7) {
                0 => String::new(),
                1 | 2 => id.clone(),
                3 => format!("{id}0"),
                4 => id[..id.len() - 1].to_owned(),
                5 => "\u{10ffff}".to_owned(),
                _ => ["M", "a", "m", "z", "0"][rng.below(5) as usize].to_owned(),
            };
            let before = json!({"created_commit_seq": commit, "object_id": object_id});
            let query = QUERIES[round % QUERIES.len()];
            let asking = SMALL_ASKINGS[round % SMALL_ASKINGS.len()];
            let surface = SURFACES[round % SURFACES.len()];
            let found = match plain_rows_behind(daemon, surface, as_of, Some(before.clone())).await
            {
                Ok(plain) => {
                    let expected = holding_a_term(&plain, query);
                    let first = Some(before.clone());
                    match matching_rows_behind(daemon, surface, query, as_of, tip, asking, first)
                        .await
                    {
                        Ok(rows) => difference(&expected, &rows),
                        Err(stopped) => Some(stopped),
                    }
                }
                Err(state) => {
                    let mut request =
                        matching_request(&daemon.project, query, as_of, Some(&before), None);
                    request["surface"] = json!(surface);
                    let matching = daemon.call(daemon.route, request).await;
                    (matching["state"] != state).then(|| {
                        format!(
                            "a plain read answers {state} and a matching read {}",
                            matching["state"]
                        )
                    })
                }
            };
            differences.extend(found.map(|found| {
                format!("seed {seed}, snapshot {as_of}, behind {before}, {query:?} asked {asking:?}: {found}")
            }));
        }
        history.daemon.handler.shutdown().await.unwrap();
    }
    assert!(
        differences.is_empty(),
        "{} differences, the first of them:\n{}",
        differences.len(),
        differences[..differences.len().min(12)].join("\n")
    );
}

impl History {
    /// Adds `count` scopes that name the project by an exact term, so the store holds more scopes whose project
    /// term can match the project than a read lists (512), and the walk asks the scope terms' statement about
    /// each scope it meets.
    fn crowd(&mut self, count: usize) {
        let scopes: Vec<String> = (0..count)
            .map(|index| format!("scope-crowd-{index:04}"))
            .collect();
        self.daemon
            .store()
            .commit(intent("history-crowd"), |envelope| {
                for scope_id in &scopes {
                    envelope.insert_scope(scope(scope_id, vec![exact("project", &self.digest)]))?;
                }
                Ok(String::new())
            })
            .unwrap();
        self.naming.extend(scopes);
    }
}

impl History {
    /// A text of [`WORDS`] behind `lead`, and in a heavy history, one time in six, behind about 20 KiB of words,
    /// or, one time in six, behind 250 to 500 KiB of a control byte.
    fn text(&mut self, lead: &str) -> String {
        let text = words(&mut self.rng, lead);
        if !self.heavy {
            return text;
        }
        match self.rng.below(12) {
            0 | 1 => format!("{} {text}", "filler words ".repeat(1_600)),
            2 | 3 => {
                let bytes = 250 * 1024 + self.rng.below(250 * 1024) as usize;
                format!("{} {text}", "\u{1}".repeat(bytes))
            }
            _ => text,
        }
    }
}

/// Over two histories whose texts are heavy one time in three, so that a page's payload sizes and its encoded
/// bytes cut it among corrected, retired and hidden rows, the matching pages of each query equal the plain pages'
/// rows that hold a term at every ninth snapshot, read behind every later write.
#[tokio::test]
async fn matching_pages_equal_the_plain_pages_where_heavy_rows_cut_the_pages_of_a_history() {
    const HEAVY_ASKINGS: [Asking; 3] = [
        Asking {
            first: None,
            doubling: false,
        },
        Asking {
            first: Some(2),
            doubling: true,
        },
        Asking {
            first: Some(5),
            doubling: false,
        },
    ];
    let mut differences = Vec::new();
    for (seed, lone) in [(21, false), (22, true)] {
        let mut history = History::start(seed, lone).await;
        history.heavy = true;
        for _ in 0..110 {
            history.step().await;
            history.record().await;
        }
        eprintln!(
            "seed {seed}: {:?}, {} snapshots",
            history.taken,
            history.at_tip.len()
        );
        let mut cut_pages = 0;
        for (as_of, recorded) in history.at_tip.iter().rev().step_by(9) {
            let request = read_request(
                &history.daemon.project,
                SESSION,
                "explicit_search",
                Some(*as_of),
            );
            let first = history.daemon.call(history.daemon.route, request).await;
            if first["truncated"] == true {
                cut_pages += 1;
            }
            history
                .check(*as_of, Some(recorded), &HEAVY_ASKINGS, &mut differences)
                .await;
        }
        assert!(
            cut_pages > 0,
            "seed {seed}: no snapshot's plain rows take two pages"
        );
        history.daemon.handler.shutdown().await.unwrap();
    }
    assert!(
        differences.is_empty(),
        "{} differences, the first of them:\n{}",
        differences.len(),
        differences[..differences.len().min(12)].join("\n")
    );
}

impl History {
    /// One commit of several kinds of write. Through the route: two inserts, a correction of a live row, a
    /// retirement of another and a hiding mark on a third. Or straight in the store: a new decision admitted and
    /// marked in the commit that writes it, so its two admission events share a commit, and two more events on a
    /// live row.
    async fn combined(&mut self) {
        if self.rng.below(2) == 0 {
            let mut operations = Vec::new();
            let mut rows = Vec::new();
            for _ in 0..2 {
                let id = self.fresh();
                let lineage = LINEAGES[self.rng.below(3) as usize];
                let revision = self.revision();
                let spec = self.route_spec(&id, lineage, revision);
                operations.push(json!({"op": "insert_decision", "spec": spec}));
                rows.push(Live {
                    object_id: id,
                    lineage: lineage.to_owned(),
                    revision,
                    scope: None,
                    shown: true,
                });
            }
            let corrected = self.take_live(false);
            if let Some(old) = &corrected {
                let id = self.fresh();
                let revision = self.revision();
                let spec = self.route_spec(&id, &old.lineage, revision);
                operations.push(
                    json!({"op": "supersede_decision", "replaced_object_id": old.object_id, "spec": spec}),
                );
                rows.push(Live {
                    object_id: id,
                    revision,
                    shown: self.known(old),
                    ..old.clone()
                });
            }
            let retired = self.take_live(true);
            if let Some(old) = &retired {
                operations.push(json!({"op": "retire_decision", "object_id": old.object_id}));
            }
            if let Some(row) = self.live.first() {
                operations.push(disposition(&row.object_id, "explicit_reject"));
                self.marked.insert(row.object_id.clone());
            }
            if self.route_commit(operations).await {
                self.taken.combined += 1;
                self.live.extend(rows);
            } else {
                self.live.extend(corrected);
                self.live.extend(retired);
            }
            return;
        }
        const EVENTS: [EventKind; 3] = [
            EventKind::MarkStale,
            EventKind::ExplicitReject,
            EventKind::Quarantine,
        ];
        let id = self.fresh();
        let scope = self.naming[self.rng.below(self.naming.len() as u64) as usize].clone();
        let lineage = format!("store-{DOMAIN}-{}", self.rng.below(2));
        let revision = self.revision();
        let spec = self.store_spec(&id, DOMAIN, Some(&scope), &lineage, revision);
        let first = EVENTS[self.rng.below(3) as usize];
        let second = EVENTS[self.rng.below(3) as usize];
        let marked = (!self.live.is_empty()).then(|| {
            self.live[self.rng.below(self.live.len() as u64) as usize]
                .object_id
                .clone()
        });
        let roll = self.rng.below(2);
        self.marked.extend(marked.clone());
        self.next += 1;
        let written =
            self.daemon
                .store()
                .commit(intent(&format!("history-{}", self.next)), |envelope| {
                    envelope.insert_decision(spec)?;
                    envelope.record_admission(admission(
                        &id,
                        EventKind::Other,
                        None,
                        classes(roll),
                    ))?;
                    envelope.record_admission(admission(&id, first, None, classes(roll)))?;
                    if let Some(marked) = &marked {
                        envelope.record_admission(admission(
                            marked,
                            second,
                            None,
                            classes(roll),
                        ))?;
                        envelope.record_admission(admission(
                            marked,
                            first,
                            None,
                            classes(roll + 1),
                        ))?;
                    }
                    Ok(String::new())
                });
        match written {
            Ok(_) => {
                self.taken.combined += 1;
                self.live.push(Live {
                    object_id: id,
                    lineage,
                    revision,
                    scope: Some(scope),
                    shown: false,
                });
            }
            Err(_) => self.taken.refused += 1,
        }
    }
}

/// While a writer commits new rows, retirements, hiding marks and cautions of rows the snapshots hold, three
/// readers page snapshots that were read before the race: the matching pages of each query hold the rows of the
/// plain pages read then that hold a term, and the plain pages hold those rows, whichever commits land between
/// the reads of one page and between two pages. The test counts the reads that a commit landed inside.
#[tokio::test]
async fn matching_pages_of_a_snapshot_stay_equal_while_writes_land_inside_a_read() {
    for (seed, lone) in [(31, false), (32, true)] {
        let mut history = History::start(seed, lone).await;
        for _ in 0..120 {
            history.step().await;
            history.record().await;
        }
        let daemon = &history.daemon;
        let snapshots = &history.at_tip;
        let served: Vec<String> = snapshots[snapshots.len() - 1]
            .1
            .iter()
            .filter(|row| row["object"]["domain_id"] == DOMAIN)
            .map(|row| position(row).1)
            .collect();
        let writer = async {
            let mut rng = Lcg(seed + 100);
            let mut taken = 0;
            for index in 0..240 {
                let row = &served[rng.below(served.len() as u64) as usize];
                let operation = match rng.below(5) {
                    0 | 1 => write(&format!("race-{index:04}"), &every_word(), "raced"),
                    2 => json!({"op": "retire_decision", "object_id": row}),
                    3 => disposition(row, "explicit_reject"),
                    _ => disposition(row, "mark_stale"),
                };
                let answer = daemon
                    .commit(&format!("race-{index}"), vec![operation], vec![])
                    .await;
                taken += usize::from(state_of(&answer).0 == "available");
            }
            taken
        };
        let reader = |salt: u64| async move {
            let mut rng = Lcg(salt);
            let mut differences = Vec::new();
            let mut raced = 0;
            for round in 0..60 {
                let (as_of, recorded) = &snapshots[rng.below(snapshots.len() as u64) as usize];
                let query = QUERIES[round % QUERIES.len()];
                let asking = SMALL_ASKINGS[round % SMALL_ASKINGS.len()];
                let expected = holding_a_term(recorded, query);
                let before = daemon.tip();
                let found = match matching_rows(daemon, query, *as_of, -1, asking).await {
                    Ok(rows) => difference(&expected, &rows),
                    Err(stopped) => Some(stopped),
                };
                raced += usize::from(daemon.tip() > before);
                differences.extend(found.map(|found| {
                    format!(
                        "snapshot {as_of}, {query:?} asked {asking:?}, a writer racing: {found}"
                    )
                }));
                let found = match plain_rows_behind(daemon, SURFACES[0], *as_of, None).await {
                    Ok(rows) => difference(recorded, &rows),
                    Err(state) => Some(format!("a plain page answers {state}")),
                };
                differences.extend(found.map(|found| {
                    format!("snapshot {as_of}, the plain pages, a writer racing: {found}")
                }));
            }
            (differences, raced)
        };
        let (taken, first, second, third) = tokio::join!(writer, reader(1), reader(2), reader(3));
        let raced = first.1 + second.1 + third.1;
        eprintln!(
            "seed {seed}: {taken} raced writes taken, {raced} of 180 matching reads had a commit land inside"
        );
        assert!(
            taken > 60 && raced > 20,
            "seed {seed}: {taken} writes, {raced} reads"
        );
        let differences = [first.0, second.0, third.0].concat();
        assert!(
            differences.is_empty(),
            "seed {seed}: {} differences, the first of them:\n{}",
            differences.len(),
            differences[..differences.len().min(12)].join("\n")
        );
        history.daemon.handler.shutdown().await.unwrap();
    }
}

impl History {
    /// Whether the generator knows that the surface serves `row`: it wrote the row as one the surface serves, and
    /// filed no mark on it.
    fn known(&self, row: &Live) -> bool {
        row.shown && !self.marked.contains(&row.object_id)
    }

    /// Holds the plain rows of the tip to what the generator wrote, which stands apart from both reads: every
    /// decision of the domain they hold is a live row of a scope that names the project, so none is a row the
    /// history retired, corrected, folded away or wrote under a scope the project's filter refuses; and they
    /// hold every live row the generator knows the surface serves.
    fn against_the_writes(&self, plain: &[Value]) -> Vec<String> {
        let served: std::collections::HashSet<String> = plain
            .iter()
            .filter(|row| {
                row["object"]["object_kind"] == "decision" && row["object"]["domain_id"] == DOMAIN
            })
            .map(|row| position(row).1)
            .collect();
        let live: std::collections::HashSet<&str> =
            self.live.iter().map(|row| row.object_id.as_str()).collect();
        let mut found = Vec::new();
        for id in &served {
            if !live.contains(id.as_str()) {
                found.push(format!(
                    "the plain pages serve {id}, which is no live row of the project"
                ));
            }
        }
        let known = self.live.iter().filter(|row| self.known(row)).count();
        self.known_most.set(self.known_most.get().max(known));
        for row in &self.live {
            if self.known(row) && !served.contains(&row.object_id) {
                found.push(format!(
                    "the plain pages hold no row {}, a live row of the lineage {} under {:?}",
                    row.object_id, row.lineage, row.scope
                ));
            }
        }
        found
    }
}
