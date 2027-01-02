//! One judgement for every consumer of `kernel.eligibility.batch` verdicts: the precedence and the scope decision live here so the daemon route and later adapters cannot drift from each other, while consumers keep decoding, authorization, wire literals, and caching. The artifact egress route keeps its own refusal vocabulary and is not routed through this module.

use std::collections::{HashMap, HashSet};

use rusqlite::Transaction;

use crate::admission::{
    ArtifactFacts, EgressCandidate, EgressSnapshot, Surface, egress_candidates_tx,
};
use crate::cas::{ArtifactDestination, ArtifactEligibility, is_artifact_digest};
use crate::claim_facts::{
    ClaimFactBounds, ClaimFacts, ClaimFactsError, KnownServed, ServedFacts, WantedOccurrences,
    check_claim_bounds, load_claims_served_in_tx, load_rejected_approach_summary,
};
use crate::commit_read::CommitReadIncarnation;
use crate::scope::{
    CanonicalScope, Dimension, MatchOutcome, ScopeMatchContext, ScopeTermSpec, TermValue,
    UnknownGraph, load_scope_terms, scope_matches,
};
use crate::{KernelError, KernelStore, ObjectState, SurfaceVisibility};

/// One batch holds a reader for one registry read plus one verdict per candidate, so the count bounds how long a single call occupies the pool.
pub const MAX_ELIGIBILITY_CANDIDATES: usize = 1024;

/// Bounds the identity a consumer keys a cache entry by, whether or not the object exists, and is the longest object id a decision's commit admits; `applicability::MAX_OBJECT_ID_BYTES` bounds a different surface.
pub const MAX_ELIGIBILITY_OBJECT_ID_BYTES: usize = 512;

/// Verdict order is fixed: an object that is gone or replaced is reported as such before its revision, scope, or sensitivity is considered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EligibilityVerdict {
    Ok,
    Retracted,
    Superseded,
    Stale,
    WrongScope,
    /// Live, but no read surface serves it.
    Hidden,
    ProviderSensitive,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct EligibilityCandidate {
    pub object_id: String,
    pub source_revision: i64,
    pub artifact_digest: Option<String>,
}

impl EligibilityCandidate {
    /// Validates identity fields without acquiring a kernel reader.
    pub fn validate(&self) -> Result<(), KernelError> {
        Self::validate_fields(&self.object_id, self.artifact_digest.as_deref())
    }

    pub fn validate_fields(
        object_id: &str,
        artifact_digest: Option<&str>,
    ) -> Result<(), KernelError> {
        if object_id.is_empty() || object_id.len() > MAX_ELIGIBILITY_OBJECT_ID_BYTES {
            return Err(KernelError::InvalidInput);
        }
        if artifact_digest.is_some_and(|digest| !is_artifact_digest(digest)) {
            return Err(KernelError::InvalidInput);
        }
        Ok(())
    }
}

/// What precedes a project's digest in the id that a route gives the project's scope. The id of the scope of the rows
/// that one principal alone reads has `:` and the principal's `entity` term behind the digest. A scope's id is also its
/// row's object id.
pub const SCOPE_ID_PREFIX: &str = "project:";

/// The terms a stored scope must carry for its rows to serve one reader: the exact `project` value, and no `entity`
/// term but one the reader resolves, which a reader made by [`Self::with_entity`] alone does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectScope {
    context: ScopeMatchContext,
}

impl ProjectScope {
    /// `project_digest` is the lowercase SHA-256 hex a route stamps as the project term; anything else is refused so a malformed binding cannot silently judge every row `WrongScope`.
    pub fn new(project_digest: &str) -> Result<Self, KernelError> {
        if !is_artifact_digest(project_digest) {
            return Err(KernelError::InvalidInput);
        }
        Ok(Self {
            context: ScopeMatchContext::new().with_value(Dimension::Project, project_digest),
        })
    }

    /// The project that the stored `terms` name: the digest in their one exact `project` term. A principal's `entity` term beside it is not read.
    pub fn named_by(terms: &[ScopeTermSpec]) -> Option<Self> {
        let scope = CanonicalScope::from_term_specs(terms).ok()?;
        match scope.term(Dimension::Project)? {
            TermValue::Exact(digest) => Self::new(digest).ok(),
            _ => None,
        }
    }

    /// The scope of a reader that also resolves the `entity` dimension to `value`: it names the scopes the project alone names and those whose exact `entity` term is `value`.
    #[must_use = "returns a new scope; the receiver is consumed"]
    pub fn with_entity(mut self, value: &str) -> Self {
        self.context = self.context.with_value(Dimension::Entity, value);
        self
    }

    /// The `entity` value that the reader resolves, where [`Self::with_entity`] gave it one.
    pub(crate) fn entity(&self) -> Option<&str> {
        self.context.value(Dimension::Entity)
    }

    /// The id of the scope of the rows that the reader alone reads, where it resolves an `entity`.
    pub fn entity_scope_id(&self) -> Option<String> {
        let entity = self.entity()?;
        Some(format!("{SCOPE_ID_PREFIX}{}:{entity}", self.digest()))
    }

    /// Whether `scope_id`, an id of the form that a route gives a scope, is that of a scope the reader reads by. `None` for
    /// an id of another form, which tells nobody's.
    fn is_own_id(&self, scope_id: &str) -> Option<bool> {
        let key = scope_id.strip_prefix(SCOPE_ID_PREFIX)?;
        let (digest, entity) = match key.split_once(':') {
            Some((digest, entity)) => (digest, Some(entity)),
            None => (key, None),
        };
        is_artifact_digest(digest).then(|| {
            digest == self.digest() && entity.is_none_or(|entity| self.entity() == Some(entity))
        })
    }

    /// [`Self::names_project`] of the scope `scope_id` by what a load of its terms answered. Damage is told of the reader's
    /// own scopes, by their ids: one that does not load is an error, and so is one whose terms name neither the reader nor
    /// another project. A scope whose id a route gives another reader names nobody where it does not load, whatever failed
    /// but the deadline. An id of another form tells neither, so the load's error stands.
    pub fn names_loaded(
        &self,
        scope_id: &str,
        terms: Result<Option<Vec<ScopeTermSpec>>, KernelError>,
    ) -> Result<bool, KernelError> {
        match (self.is_own_id(scope_id), terms) {
            (Some(false), Err(error)) if error != KernelError::Deadline => Ok(false),
            (Some(true), Ok(Some(terms))) if !self.names_project(Some(&terms)) => {
                let named = Self::named_by(&terms);
                let is_another = named.is_some_and(|named| named.digest() != self.digest());
                (is_another.then_some(false)).ok_or(KernelError::CorruptCanonicalRow)
            }
            (_, terms) => Ok(self.names_project(terms?.as_deref())),
        }
    }

    /// The digest the scope was made from: the value of the project term it names.
    pub fn digest(&self) -> &str {
        self.context
            .value(Dimension::Project)
            .expect("a project scope holds its digest")
    }

    /// A row with no scope has no project and never serves, and neither does a scope with no `project` term: it constrains nothing, so it would match every project. `Uncertain` (a redacted term, a dimension with no value, a malformed scope) and a scope with no stored row both fail to match.
    pub fn names_project(&self, terms: Option<&[ScopeTermSpec]>) -> bool {
        terms.is_some_and(|terms| {
            CanonicalScope::from_term_specs(terms).is_ok_and(|scope| {
                scope.term(Dimension::Project).is_some()
                    && scope_matches(&scope, &self.context, &UnknownGraph) == MatchOutcome::Matches
            })
        })
    }
}

#[derive(Debug)]
pub struct EligibilityBatch {
    /// The snapshot every verdict was judged at. A `None` classification generation means a classification merge overlapped the read; such a batch is not a reusable grant and must not be cached.
    pub snapshot: EgressSnapshot,
    /// The database incarnation under which `verdicts` were judged.
    pub incarnation: CommitReadIncarnation,
    /// `verdicts[i]` judges `candidates[i]` of the call that produced the batch; the two are positionally aligned and equal in length.
    pub verdicts: Vec<EligibilityVerdict>,
}

/// One candidate's standing on one surface: the batch verdict plus the
/// visibility the serving view gives the object on that surface. A batch `Ok`
/// judged at the widest surface never permits a narrower surface by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SurfaceVerdict {
    pub verdict: EligibilityVerdict,
    pub visibility: SurfaceVisibility,
}

impl SurfaceVerdict {
    /// Whether the surface may present the candidate at all.
    pub fn permits(self) -> bool {
        self.verdict == EligibilityVerdict::Ok && self.visibility != SurfaceVisibility::Hidden
    }

    /// Whether a permitted presentation must carry its label.
    pub fn labeled(self) -> bool {
        self.permits() && self.visibility == SurfaceVisibility::Labeled
    }
}

/// [`EligibilityBatch`] for one surface: the same batch verdicts, each paired
/// with the visibility that surface gives the object in the same snapshot.
#[derive(Debug)]
pub struct SurfaceEligibilityBatch {
    /// As for [`EligibilityBatch::snapshot`]: a `None` classification
    /// generation is not a reusable grant and must not be cached.
    pub snapshot: EgressSnapshot,
    pub incarnation: CommitReadIncarnation,
    /// The surface the visibilities were judged for, echoed so a consumer
    /// cannot apply an `ExplicitSearch` batch to `AutoInject`.
    pub surface: Surface,
    /// `verdicts[i]` judges `candidates[i]`; duplicates and order are preserved.
    pub verdicts: Vec<SurfaceVerdict>,
}

/// A claim occurrence named by a projection row: its decision object, class, and representation. [`KernelStore::judge_surface_eligibility_with_selected_claims`] reads the object facts of a `required` occurrence for every batch verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SelectedOccurrence<'a> {
    pub object_id: &'a str,
    pub class: crate::source_identity::OccurrenceClass,
    pub representation: &'a str,
    pub required: bool,
}

#[derive(Default)]
struct Selection<'a> {
    wanted: WantedOccurrences<'a>,
    required: HashSet<&'a str>,
}

/// [`SurfaceEligibilityBatch`] read together with the canonical claim facts
/// of `object_ids`, so a caller can reclassify a projection row against the
/// occurrence inventory and causality the same snapshot holds.
#[derive(Debug)]
pub struct SurfaceEligibilityWithClaims {
    pub batch: SurfaceEligibilityBatch,
    /// One entry per requested object id with a registry row at the snapshot,
    /// in request order; the rest are `missing`.
    pub claims: Vec<ClaimFacts>,
    pub missing: Vec<String>,
}

impl SurfaceEligibilityBatch {
    pub fn is_reusable(&self) -> bool {
        self.snapshot.classification_generation.is_some()
    }
}

struct ScopeVerdicts<'a> {
    project: &'a ProjectScope,
    verdicts: HashMap<String, bool>,
}

impl ScopeVerdicts<'_> {
    fn matches(
        &mut self,
        tx: &Transaction<'_>,
        scope_id: Option<&str>,
    ) -> Result<bool, KernelError> {
        let Some(scope_id) = scope_id else {
            return Ok(false);
        };
        if let Some(verdict) = self.verdicts.get(scope_id) {
            return Ok(*verdict);
        }
        let terms = load_scope_terms(tx, scope_id);
        let verdict = self.project.names_loaded(scope_id, terms)?;
        self.verdicts.insert(scope_id.to_owned(), verdict);
        Ok(verdict)
    }
}

/// The sensitivity judged is the one the serving view folds onto the object from its admission history, since that is the class a read handed the caller; the registry class stands in when no admission decision serves the object. A secret object is refused for every destination and a non-normal object for a remote one, whether or not the candidate cites an artifact. An object no read serves, hidden by admission or never admitted, is refused as `Hidden`.
fn judge(
    candidate: &EligibilityCandidate,
    facts: &EgressCandidate,
    destination: ArtifactDestination,
    in_scope: bool,
) -> EligibilityVerdict {
    let Some(state) = &facts.state else {
        return EligibilityVerdict::Retracted;
    };
    if state.object.superseded_by.is_some() {
        return EligibilityVerdict::Superseded;
    }
    if state.object.invalidated_commit_seq.is_some() {
        return EligibilityVerdict::Retracted;
    }
    if state.object.source_revision != candidate.source_revision {
        return EligibilityVerdict::Stale;
    }
    if !in_scope {
        return EligibilityVerdict::WrongScope;
    }
    let sensitivity = facts
        .served
        .map_or(state.object.sensitivity, |served| served.sensitivity);
    if sensitivity.denies_destination(destination).is_some() {
        return EligibilityVerdict::ProviderSensitive;
    }
    if facts
        .served
        .is_none_or(|served| served.visibility == SurfaceVisibility::Hidden)
    {
        return EligibilityVerdict::Hidden;
    }
    if let Some(artifact) = &facts.artifact
        && artifact.eligibility != ArtifactEligibility::Allowed
    {
        return EligibilityVerdict::ProviderSensitive;
    }
    EligibilityVerdict::Ok
}

/// Judges every candidate against the registry state, served class, artifact facts, and scope terms visible in `tx` at `tip`.
/// The caller has checked the batch bounds and owns the transaction, so the same verdicts serve a reader snapshot and a writer holder alike.
pub(crate) fn judge_in_tx(
    tx: &Transaction<'_>,
    tip: i64,
    project: &ProjectScope,
    destination: ArtifactDestination,
    candidates: &[EligibilityCandidate],
) -> Result<Vec<EligibilityVerdict>, KernelError> {
    Ok(judge_surface_in_tx(
        tx,
        tip,
        project,
        destination,
        Surface::ExplicitSearch,
        candidates,
    )?
    .into_iter()
    .map(|verdict| verdict.verdict)
    .collect())
}

/// `judge_with_states_in_tx` returns the registry state used for each verdict so callers can reuse it for kind or change-token checks.
pub(crate) fn judge_with_states_in_tx(
    tx: &Transaction<'_>,
    tip: i64,
    project: &ProjectScope,
    destination: ArtifactDestination,
    candidates: &[EligibilityCandidate],
) -> Result<Vec<(EligibilityVerdict, Option<ObjectState>)>, KernelError> {
    let named: Vec<(&str, Option<&str>)> = candidates
        .iter()
        .map(|candidate| {
            (
                candidate.object_id.as_str(),
                candidate.artifact_digest.as_deref(),
            )
        })
        .collect();
    let facts = egress_candidates_tx(tx, tip, &named, destination, ArtifactFacts::Judged(project))?;
    let mut scopes = ScopeVerdicts {
        project,
        verdicts: HashMap::new(),
    };
    candidates
        .iter()
        .zip(facts)
        .map(|(candidate, facts)| {
            let scope_id = facts
                .state
                .as_ref()
                .and_then(|state| state.scope_id.as_deref());
            let in_scope = scopes.matches(tx, scope_id)?;
            Ok((judge(candidate, &facts, destination, in_scope), facts.state))
        })
        .collect()
}

/// The batch verdicts at the widest surface, each paired with the visibility
/// `surface` gives the object from the same serving read. An object no row
/// serves is `Hidden` on every surface whatever its batch verdict says. On
/// `ExplicitSearch` the visibility adds only the `Labeled` distinction, since
/// the batch verdict already reports `Hidden` there.
pub(crate) fn judge_surface_in_tx(
    tx: &Transaction<'_>,
    tip: i64,
    project: &ProjectScope,
    destination: ArtifactDestination,
    surface: Surface,
    candidates: &[EligibilityCandidate],
) -> Result<Vec<SurfaceVerdict>, KernelError> {
    judge_surface_served_in_tx(tx, tip, project, destination, surface, candidates)
        .map(|(verdicts, _)| verdicts)
}

/// Verdicts and serving facts use the same serving read; `None` denotes an unserved object.
fn judge_surface_served_in_tx<'c>(
    tx: &Transaction<'_>,
    tip: i64,
    project: &ProjectScope,
    destination: ArtifactDestination,
    surface: Surface,
    candidates: &'c [EligibilityCandidate],
) -> Result<(Vec<SurfaceVerdict>, KnownServed<'c>), KernelError> {
    let named: Vec<(&str, Option<&str>)> = candidates
        .iter()
        .map(|candidate| {
            (
                candidate.object_id.as_str(),
                candidate.artifact_digest.as_deref(),
            )
        })
        .collect();
    let facts = egress_candidates_tx(tx, tip, &named, destination, ArtifactFacts::Judged(project))?;
    let mut scopes = ScopeVerdicts {
        project,
        verdicts: HashMap::new(),
    };
    let mut verdicts = Vec::with_capacity(candidates.len());
    let mut served = HashMap::with_capacity(candidates.len());
    for (candidate, facts) in candidates.iter().zip(facts) {
        let scope_id = facts
            .state
            .as_ref()
            .and_then(|state| state.scope_id.as_deref());
        let in_scope = scopes.matches(tx, scope_id)?;
        verdicts.push(SurfaceVerdict {
            verdict: judge(candidate, &facts, destination, in_scope),
            visibility: facts.served.map_or(SurfaceVisibility::Hidden, |served| {
                served.visibility_on(surface)
            }),
        });
        served.insert(
            candidate.object_id.as_str(),
            facts.served.map(|class| ServedFacts {
                sensitivity: class.sensitivity,
                auto_inject: class.auto_inject,
                auto_search: class.auto_search,
                explicit_search: class.visibility,
            }),
        );
    }
    Ok((verdicts, served))
}

/// Runs before any reader is acquired; `egress_candidates_tx` repeats the digest check because it also serves callers that skip this gate.
pub(crate) fn check_bounds(candidates: &[EligibilityCandidate]) -> Result<(), KernelError> {
    if candidates.len() > MAX_ELIGIBILITY_CANDIDATES {
        return Err(KernelError::InvalidInput);
    }
    for candidate in candidates {
        candidate.validate()?;
    }
    Ok(())
}

impl KernelStore {
    /// Registry state, served class, artifact facts, and the scope terms each verdict depends on all come from one read snapshot at one tip; bounds are checked before any reader is taken, so an over-bound batch costs no query.
    pub fn judge_eligibility(
        &self,
        project: &ProjectScope,
        destination: ArtifactDestination,
        candidates: &[EligibilityCandidate],
    ) -> Result<EligibilityBatch, KernelError> {
        self.judge_eligibility_with(None, project, destination, candidates)
    }

    /// The wait for a pooled reader and the read itself stop at the budget's deadline or interrupt with `KernelError::Deadline`.
    pub fn judge_eligibility_within_budget(
        &self,
        project: &ProjectScope,
        destination: ArtifactDestination,
        candidates: &[EligibilityCandidate],
        budget: &crate::applicability::EvalBudget,
    ) -> Result<EligibilityBatch, KernelError> {
        self.judge_eligibility_with(
            Some(&budget.acquire_limit()),
            project,
            destination,
            candidates,
        )
    }

    /// [`Self::judge_eligibility`] plus the visibility `surface` gives each
    /// candidate, from the same snapshot, so a caller serving one surface can
    /// tell a candidate it may present from one the batch merely admits.
    pub fn judge_surface_eligibility(
        &self,
        project: &ProjectScope,
        destination: ArtifactDestination,
        surface: Surface,
        candidates: &[EligibilityCandidate],
    ) -> Result<SurfaceEligibilityBatch, KernelError> {
        self.judge_surface_eligibility_with(None, project, destination, surface, candidates)
    }

    /// [`Self::judge_surface_eligibility`] whose reader wait and read stop at
    /// the budget's deadline or interrupt with `KernelError::Deadline`.
    pub fn judge_surface_eligibility_within_budget(
        &self,
        project: &ProjectScope,
        destination: ArtifactDestination,
        surface: Surface,
        candidates: &[EligibilityCandidate],
        budget: &crate::applicability::EvalBudget,
    ) -> Result<SurfaceEligibilityBatch, KernelError> {
        self.judge_surface_eligibility_with(
            Some(&budget.acquire_limit()),
            project,
            destination,
            surface,
            candidates,
        )
    }

    fn judge_surface_eligibility_with(
        &self,
        limit: Option<&crate::open::AcquireLimit>,
        project: &ProjectScope,
        destination: ArtifactDestination,
        surface: Surface,
        candidates: &[EligibilityCandidate],
    ) -> Result<SurfaceEligibilityBatch, KernelError> {
        check_bounds(candidates)?;
        let read = |tx: &Transaction<'_>, tip: i64| {
            Ok((
                self.incarnation(),
                judge_surface_in_tx(tx, tip, project, destination, surface, candidates)?,
            ))
        };
        let (snapshot, (incarnation, verdicts)) = match limit {
            Some(limit) => self.egress_read_within(limit, read)?,
            None => self.egress_read(read)?,
        };
        Ok(SurfaceEligibilityBatch {
            snapshot,
            incarnation,
            surface,
            verdicts,
        })
    }

    /// [`Self::judge_surface_eligibility_within_budget`] plus
    /// [`Self::claim_facts_as_of`] for `object_ids` from the one snapshot the
    /// verdicts come from, so a final-use gate can deny a row whose occurrence
    /// the kernel no longer lists at the tip it judged. `classified_in` is the
    /// incarnation the candidates were classified against; a store of another
    /// incarnation refuses under the reader guard, so a restore between
    /// classification and this judgement cannot match displaced candidates to
    /// reused identifiers.
    ///
    /// # Errors
    ///
    /// The facts request errors before any read; `IncarnationMismatch` before
    /// any row is read; kernel errors as `ClaimFactsError::Kernel`.
    #[allow(clippy::too_many_arguments)] // Splitting the call would split the snapshot.
    pub fn judge_surface_eligibility_with_claims(
        &self,
        project: &ProjectScope,
        destination: ArtifactDestination,
        surface: Surface,
        candidates: &[EligibilityCandidate],
        object_ids: &[String],
        bounds: ClaimFactBounds,
        classified_in: CommitReadIncarnation,
        budget: &crate::applicability::EvalBudget,
    ) -> Result<SurfaceEligibilityWithClaims, ClaimFactsError> {
        self.judge_surface_with_claims(
            (project, destination, surface),
            candidates,
            object_ids,
            None,
            bounds,
            classified_in,
            budget,
        )
    }

    /// [`Self::judge_surface_eligibility_with_claims`] over the claim occurrences in `selected`. The facts read covers each selected object that a permitted candidate names or that a `required` occurrence names, and lists only the selected occurrences of that object. `claims` and `missing` follow the first-seen order of the selected objects.
    ///
    /// # Errors
    ///
    /// The refusals of [`Self::judge_surface_eligibility_with_claims`]; the facts bounds apply to every selected object.
    #[allow(clippy::too_many_arguments)] // Splitting the call would split the snapshot.
    pub fn judge_surface_eligibility_with_selected_claims(
        &self,
        project: &ProjectScope,
        destination: ArtifactDestination,
        surface: Surface,
        candidates: &[EligibilityCandidate],
        selected: &[SelectedOccurrence<'_>],
        bounds: ClaimFactBounds,
        classified_in: CommitReadIncarnation,
        budget: &crate::applicability::EvalBudget,
    ) -> Result<SurfaceEligibilityWithClaims, ClaimFactsError> {
        let mut object_ids = Vec::new();
        let mut selection = Selection::default();
        for occurrence in selected {
            let pairs = selection
                .wanted
                .entry(occurrence.object_id)
                .or_insert_with(|| {
                    object_ids.push(occurrence.object_id.to_owned());
                    Vec::new()
                });
            if !pairs.contains(&(occurrence.class, occurrence.representation)) {
                pairs.push((occurrence.class, occurrence.representation));
            }
            if occurrence.required {
                selection.required.insert(occurrence.object_id);
            }
        }
        self.judge_surface_with_claims(
            (project, destination, surface),
            candidates,
            &object_ids,
            Some(&selection),
            bounds,
            classified_in,
            budget,
        )
    }

    #[allow(clippy::too_many_arguments)] // Splitting the call would split the snapshot.
    fn judge_surface_with_claims(
        &self,
        (project, destination, surface): (&ProjectScope, ArtifactDestination, Surface),
        candidates: &[EligibilityCandidate],
        object_ids: &[String],
        selection: Option<&Selection<'_>>,
        bounds: ClaimFactBounds,
        classified_in: CommitReadIncarnation,
        budget: &crate::applicability::EvalBudget,
    ) -> Result<SurfaceEligibilityWithClaims, ClaimFactsError> {
        check_bounds(candidates)?;
        check_claim_bounds(object_ids, bounds)?;
        let limit = budget.acquire_limit();
        let read = |tx: &Transaction<'_>, tip: i64| {
            if classified_in != self.incarnation() {
                return Ok((
                    self.incarnation(),
                    Vec::new(),
                    Err(ClaimFactsError::IncarnationMismatch),
                ));
            }
            let (verdicts, served) =
                judge_surface_served_in_tx(tx, tip, project, destination, surface, candidates)?;
            let permitted: HashSet<&str> = candidates
                .iter()
                .zip(&verdicts)
                .filter(|(_, verdict)| verdict.permits())
                .map(|(candidate, _)| candidate.object_id.as_str())
                .collect();
            let read: Vec<String> = object_ids
                .iter()
                .filter(|id| {
                    selection.is_none_or(|selection| {
                        selection.required.contains(id.as_str()) || permitted.contains(id.as_str())
                    })
                })
                .cloned()
                .collect();
            let wanted = selection.map(|selection| &selection.wanted);
            let claims = load_claims_served_in_tx(tx, tip, &read, bounds, &limit, &served, wanted)
                .and_then(|(mut claims, missing)| {
                    for claim in &mut claims {
                        limit.check()?;
                        if permitted.contains(claim.object.object_id.as_str()) {
                            load_rejected_approach_summary(tx, claim)?;
                        }
                    }
                    Ok((claims, missing))
                });
            Ok((self.incarnation(), verdicts, claims))
        };
        let (snapshot, (incarnation, verdicts, claims)) = self.egress_read_within(&limit, read)?;
        let (claims, missing) = claims?;
        Ok(SurfaceEligibilityWithClaims {
            batch: SurfaceEligibilityBatch {
                snapshot,
                incarnation,
                surface,
                verdicts,
            },
            claims,
            missing,
        })
    }

    fn judge_eligibility_with(
        &self,
        limit: Option<&crate::open::AcquireLimit>,
        project: &ProjectScope,
        destination: ArtifactDestination,
        candidates: &[EligibilityCandidate],
    ) -> Result<EligibilityBatch, KernelError> {
        check_bounds(candidates)?;
        let read = |tx: &Transaction<'_>, tip: i64| {
            let incarnation = self.incarnation();
            Ok((
                incarnation,
                judge_in_tx(tx, tip, project, destination, candidates)?,
            ))
        };
        let (snapshot, (incarnation, verdicts)) = match limit {
            Some(limit) => self.egress_read_within(limit, read)?,
            None => self.egress_read(read)?,
        };
        Ok(EligibilityBatch {
            snapshot,
            incarnation,
            verdicts,
        })
    }
}

impl ProjectScope {
    /// [`Self::names_project`] of the scope `scope_id` as `envelope` holds it. Its `exact` project and `entity` terms are judged first, by the one column each uses: a stored value that reads as text, is not empty and is not this reader's answers `false` with nothing else of the scope read, and so does an `entity` value where the reader resolves none. A value the redactor rewrote is such a value, since a redacted term matches no reader for certain. No load of such a scope names the reader, because a scope names one only where each of its terms matches, so the answer stands also where the rest of the scope would not load. Any other scope is loaded whole, and [`Self::names_loaded`] says what that answers.
    pub fn names_stored(
        &self,
        envelope: &crate::Envelope<'_>,
        scope_id: &str,
    ) -> Result<bool, KernelError> {
        self.names_stored_in(envelope.tx, scope_id)
    }

    /// [`Self::names_stored`] inside `tx`.
    pub(crate) fn names_stored_in(
        &self,
        tx: &Transaction<'_>,
        scope_id: &str,
    ) -> Result<bool, KernelError> {
        let own = [Dimension::Project, Dimension::Entity]
            .map(|dimension| (dimension.as_str(), self.context.value(dimension)));
        let another = |dimension: String, value: String| {
            let own = own.iter().find(|(known, _)| *known == dimension);
            !value.is_empty() && own.is_some_and(|(_, own)| *own != Some(value.as_str()))
        };
        let mut exact = tx
            .prepare_cached(
                "SELECT dimension,exact_value FROM scope_term
                  WHERE scope_id=?1 AND dimension IN (?2,?3) AND operator='exact'",
            )
            .map_err(crate::map_sqlite)?;
        let mut values = exact
            .query([scope_id, own[0].0, own[1].0])
            .map_err(crate::map_sqlite)?;
        while let Some(row) = values.next().map_err(crate::map_sqlite)? {
            if let (Ok(dimension), Ok(value)) = (row.get(0), row.get(1))
                && another(dimension, value)
            {
                return Ok(false);
            }
        }
        self.names_loaded(scope_id, load_scope_terms(tx, scope_id))
    }
}

#[cfg(test)]
mod tests {
    use rusqlite::{Connection, ToSql};

    use super::ProjectScope;
    use crate::{KernelError, ScopeTermSpec};

    /// Who is told of a scope that does not load goes by its id: the readers whose own it is, and nobody else. The table is
    /// worked by hand for a reader of the project alone and for one principal of it. It rejects a build in which a damaged
    /// scope of the reader's own counts as another's, which would hide her memories behind a complete answer, one that
    /// tells her of another's damage, one that takes an id of no such form for anybody's, and one that takes the end of
    /// her deadline for damage.
    #[test]
    fn a_scope_that_does_not_load_is_told_to_the_readers_whose_own_it_is_by_its_id() {
        let (own, other) = ("a".repeat(64), "b".repeat(64));
        let project = ProjectScope::new(&own).unwrap();
        let hers = project.clone().with_entity("principal:hers");
        let id = |rest: &str| format!("project:{rest}");
        let exact = |dimension: &str, value: &str| ScopeTermSpec {
            dimension: dimension.to_string(),
            operator: "exact".to_string(),
            exact_value: Some(value.to_string()),
            ..ScopeTermSpec::default()
        };
        let of = |digest: &str| exact("project", digest);
        let entity = exact("entity", "principal:his");
        let damage = [KernelError::Io, KernelError::CorruptCanonicalRow];
        let told = damage.map(Err);
        let nobody = [Ok(false), Ok(false)];
        for (scope, by_project, by_her) in [
            (id(&own), &told, &told),
            (id(&format!("{own}:principal:hers")), &nobody, &told),
            (id(&format!("{own}:principal:his")), &nobody, &nobody),
            (id(&format!("{own}:")), &nobody, &nobody),
            (id(&other), &nobody, &nobody),
            (id(&format!("{other}:principal:hers")), &nobody, &nobody),
            (id("a"), &told, &told),
            (own.clone(), &told, &told),
            ("scope-of-nobody".to_string(), &told, &told),
        ] {
            for (reader, expected) in [(&project, by_project), (&hers, by_her)] {
                let named = damage.map(|e| reader.names_loaded(&scope, Err(e)));
                assert_eq!(&named, expected, "{scope}");
                let late = reader.names_loaded(&scope, Err(KernelError::Deadline));
                assert_eq!(late, Err(KernelError::Deadline), "{scope}");
            }
        }
        // Her project's own scope that loads: it names her project, or another one that a change of its terms gave it to, or
        // it is damaged.
        let corrupt = Err(KernelError::CorruptCanonicalRow);
        for (terms, expected) in [
            (vec![of(&own)], Ok(true)),
            (vec![of(&other)], Ok(false)),
            (vec![], corrupt),
            (vec![entity.clone()], corrupt),
            (vec![of(&own), entity], corrupt),
        ] {
            let named = project.names_loaded(&id(&own), Ok(Some(terms.clone())));
            assert_eq!(named, expected, "{terms:?}");
        }
        assert_eq!(project.names_loaded(&id(&own), Ok(None)), Ok(false));
    }

    /// [`ProjectScope::names_stored`] over stored scopes of one `exact` project term each. The kernel's tables
    /// are `STRICT` and refuse a blob where text belongs, which one changed bit of a stored row leaves all the
    /// same, so `scope_term` here is a plain table of the same columns, and `scopes` holds the one column the
    /// load reads.
    #[test]
    fn an_exact_project_term_is_judged_by_its_stored_text_value_alone() {
        let (own, other) = ("a".repeat(64), "b".repeat(64));
        let redacted = crate::envelope::OPERATOR_REDACTION_PLACEHOLDER;
        // The caller's digest with the high bit of its first byte set: no UTF-8.
        let mut damaged = own.clone().into_bytes();
        damaged[0] |= 0x80;
        let mut db = Connection::open_in_memory().unwrap();
        db.execute_batch(
            "CREATE TABLE scopes(scope_id);
             CREATE TABLE scope_term(scope_id,ordinal,dimension,operator,exact_value,set_values,
                 range_start,range_end,version_range,git_oid,git_start_oid,git_end_oid,payload);",
        )
        .unwrap();
        // The scope, its project value, how the value is stored, and the row's `set_values`, which an `exact`
        // term does not use: an empty blob there is no JSON, so the row does not load.
        let scopes: [(&str, &dyn ToSql, &str, &str); 10] = [
            ("own", &own, "?2", "NULL"),
            ("own-unused", &own, "?2", "x''"),
            ("own-as-blob", &own, "CAST(?2 AS BLOB)", "NULL"),
            ("own-not-utf8", &damaged, "CAST(?2 AS TEXT)", "NULL"),
            ("other", &other, "?2", "NULL"),
            ("other-unused", &other, "?2", "x''"),
            ("other-as-blob", &other, "CAST(?2 AS BLOB)", "NULL"),
            ("redacted", &redacted, "?2", "NULL"),
            ("redacted-unused", &redacted, "?2", "x''"),
            ("empty-unused", &"", "?2", "x''"),
        ];
        for (scope, value, stored, unused) in scopes {
            db.execute("INSERT INTO scopes VALUES(?1)", [scope])
                .unwrap();
            let insert = format!(
                "INSERT INTO scope_term(scope_id,ordinal,dimension,operator,exact_value,set_values)
                 VALUES(?1,0,'project','exact',{stored},{unused})"
            );
            db.execute(&insert, [&scope as &dyn ToSql, value]).unwrap();
        }
        let stored_as: String = db
            .query_row(
                "SELECT typeof(exact_value) FROM scope_term WHERE scope_id='own-not-utf8'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(stored_as, "text");
        // Her scope: the project's term, and an `entity` term with a damaged unused column.
        db.execute_batch(
            "INSERT INTO scopes VALUES('hers');
             INSERT INTO scope_term(scope_id,ordinal,dimension,operator,exact_value,set_values)
              SELECT 'hers',0,dimension,operator,exact_value,NULL FROM scope_term WHERE scope_id='own';
             INSERT INTO scope_term(scope_id,ordinal,dimension,operator,exact_value,set_values)
              VALUES('hers',1,'entity','exact','principal:hers',x'');",
        )
        .unwrap();
        let project = ProjectScope::new(&own).unwrap();
        let tx = db.transaction().unwrap();
        // Her `entity` value settles the scope for another principal and for a reader that names none. For her own
        // reader it settles nothing, and the damage shows.
        let reader = |name| project.clone().with_entity(name);
        for other in [project.clone(), reader("principal:his")] {
            let named = other.names_stored_in(&tx, "hers");
            assert!(matches!(named, Ok(false)), "{named:?}");
        }
        let named = reader("principal:hers").names_stored_in(&tx, "hers");
        assert!(
            matches!(named, Err(KernelError::CorruptCanonicalRow)),
            "{named:?}"
        );
        let names = |scope| project.names_stored_in(&tx, scope);
        assert!(matches!(names("own"), Ok(true)));
        // A value that reads and is not the caller's settles its scope with the unused column unread. A value
        // the redactor rewrote is one, whether its scope loads or not: no load of such a scope names the
        // project.
        for scope in ["other", "other-unused", "redacted", "redacted-unused"] {
            let named = names(scope);
            assert!(matches!(named, Ok(false)), "{scope}: {named:?}");
        }
        // The caller's own value and an empty one settle nothing, and the scope is loaded whole.
        for scope in ["own-unused", "empty-unused"] {
            let loaded = names(scope);
            assert!(
                matches!(loaded, Err(KernelError::CorruptCanonicalRow)),
                "{scope}: {loaded:?}"
            );
        }
        // A value that does not read as text settles nothing either. The caller's digest stored as a blob of
        // the same bytes, or as text that is no UTF-8, fails the typed read as it does today, where a
        // comparison of the stored bytes with the digest would answer `false` and hide the project's own rows.
        // Another project's digest stored as a blob fails the same read: the rule judges text alone.
        for scope in ["own-as-blob", "own-not-utf8", "other-as-blob"] {
            let loaded = names(scope);
            assert!(
                matches!(loaded, Err(KernelError::Io)),
                "{scope}: {loaded:?}"
            );
        }
    }
}
