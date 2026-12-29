//! `kernel.egress.decide`: whether an artifact may be handed to a provider,
//! decided from the owning object first (live, under the route's project scope,
//! citing the artifact), then from stored facts, the caller's own sensitivity
//! assertion, and how the owner is served. The decision is a value with no way
//! to dispatch, so a refusal is also proof that no request was made.

use context_core::canonical_json::is_lower_hex;
use host_runtime::RouteHandle;
use kernel::{
    ArtifactDestination, ArtifactEgressFacts, ArtifactEligibility, EligibilityDeniedReason,
    KernelError, KernelStore, Sensitivity, SurfaceVisibility,
};
use serde::Deserialize;
use serde_json::{Value, json};

use super::project::{ProjectBinding, ScopeFilter};
use super::{InvalidReason, KernelOutcome, blocking, kernel_response, state_only};
use crate::HandlerCore;
use crate::dispatch::PreparedOutcome;

const OPERATION: &str = "kernel.egress.decide";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EgressDecision {
    Allowed,
    Refused(RefusalReason),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalReason {
    /// The caller asserted a class laxer than the stored one.
    UnderDeclared,
    /// The owning object is the route's own but backs no `Allowed`: no surface
    /// serves it, or it cites the artifact by its events alone. For a local
    /// destination also each case of `not_held`.
    WrongScope,
    /// The owning object's served class bars the destination: secret for any
    /// destination, or above normal for a remote one.
    OwnerSensitive,
    /// The denial of the artifact's stored facts. `UnknownSensitive` is also the
    /// answer for a remote destination in each case of `not_held`, whatever the
    /// store holds of the digest.
    Eligibility(EligibilityDeniedReason),
}

impl RefusalReason {
    /// Every refusal word, so a wire test covers the spelling of each. The route
    /// gives all but `Tombstoned`: a purge leaves no live owner that cites the
    /// digest.
    pub const ALL: &'static [Self] = &[
        Self::UnderDeclared,
        Self::WrongScope,
        Self::OwnerSensitive,
        Self::Eligibility(EligibilityDeniedReason::UnknownSensitive),
        Self::Eligibility(EligibilityDeniedReason::SensitiveRemote),
        Self::Eligibility(EligibilityDeniedReason::ProviderRestricted),
        Self::Eligibility(EligibilityDeniedReason::Secret),
        Self::Eligibility(EligibilityDeniedReason::Tombstoned),
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::UnderDeclared => "under_declared",
            Self::WrongScope => "wrong_scope",
            Self::OwnerSensitive => "owner_sensitive",
            Self::Eligibility(EligibilityDeniedReason::UnknownSensitive) => "unknown_sensitive",
            Self::Eligibility(EligibilityDeniedReason::SensitiveRemote) => "sensitive_remote",
            Self::Eligibility(EligibilityDeniedReason::ProviderRestricted) => "provider_restricted",
            Self::Eligibility(EligibilityDeniedReason::Secret) => "secret",
            Self::Eligibility(EligibilityDeniedReason::Tombstoned) => "tombstoned",
        }
    }
}

impl EgressDecision {
    pub fn to_json(self) -> Value {
        match self {
            Self::Allowed => json!("allowed"),
            Self::Refused(reason) => json!({"refused": reason.as_str()}),
        }
    }
}

/// A secret never leaves, whatever the caller asserted; an assertion laxer
/// than the stored class is refused as under-declaration before the
/// destination-specific denial it would otherwise map to, so the caller
/// learns its assertion was wrong rather than only that the destination was.
/// `facts` are those of the route's project, and this judges its own owner
/// alone: live, under the route's project scope and citing the digest.
/// `owner_backs` says whether a surface serves it and its own row names the
/// evidence. `Allowed` does not judge the class the owner is served with, which
/// the caller does.
fn decide_egress(
    facts: &ArtifactEgressFacts,
    asserted: Sensitivity,
    owner_backs: bool,
) -> EgressDecision {
    if facts.eligibility == ArtifactEligibility::Denied(EligibilityDeniedReason::Secret) {
        return EgressDecision::Refused(RefusalReason::Eligibility(
            EligibilityDeniedReason::Secret,
        ));
    }
    if facts
        .stored_class
        .is_some_and(|(stored, _)| stored > asserted)
    {
        return EgressDecision::Refused(RefusalReason::UnderDeclared);
    }
    match facts.eligibility {
        ArtifactEligibility::Denied(reason) => {
            EgressDecision::Refused(RefusalReason::Eligibility(reason))
        }
        ArtifactEligibility::Allowed if !owner_backs => {
            EgressDecision::Refused(RefusalReason::WrongScope)
        }
        ArtifactEligibility::Allowed => EgressDecision::Allowed,
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EgressRequest {
    artifact_digest: String,
    destination: String,
    asserted_sensitivity: Sensitivity,
    owning_object_id: String,
}

fn parse_destination(value: &str) -> Option<ArtifactDestination> {
    match value {
        "local" => Some(ArtifactDestination::Local),
        "remote" => Some(ArtifactDestination::Remote),
        _ => None,
    }
}

/// The decision of a store that holds neither the artifact nor its owner. It
/// answers a route whose memory is off, and one that names an owner that is not
/// its own: unwritten, scoped elsewhere, not citing the artifact, or not live.
/// It answers too for an owner of its own whose citation is of another
/// project's evidence, where the project counts no live row of the bytes.
fn not_held(destination: ArtifactDestination) -> EgressDecision {
    EgressDecision::Refused(match destination {
        ArtifactDestination::Local => RefusalReason::WrongScope,
        ArtifactDestination::Remote | ArtifactDestination::ConfiguredModel => {
            RefusalReason::Eligibility(EligibilityDeniedReason::UnknownSensitive)
        }
    })
}

fn evaluate(
    store: &KernelStore,
    project: &ProjectBinding,
    request: &EgressRequest,
    destination: ArtifactDestination,
) -> Result<EgressDecision, KernelOutcome> {
    // The artifact's class and the owner's citation are read in one snapshot,
    // so an ingest that reclassifies the digest cannot land between them.
    let (candidate, cites_by_event) = store.egress_owner(
        project.scope(),
        &request.owning_object_id,
        &request.artifact_digest,
        destination,
    )?;
    // Only a live, unsuperseded owner vouches: a retired or replaced object's
    // registry row still carries its scope and citation. Without a citation any
    // own-project object id would authorize any digest.
    let owner = candidate.state.as_ref().filter(|state| {
        state.object.invalidated_commit_seq.is_none() && state.object.superseded_by.is_none()
    });
    let cites_directly = owner.is_some_and(|state| {
        state.artifact_digest.as_deref() == Some(request.artifact_digest.as_str())
    });
    let scope_id = owner.and_then(|state| state.scope_id.as_deref());
    // Scope is judged ahead of `facts`, so an owner that is not the route's own
    // answers alike whatever the project holds of the bytes, and ahead of
    // the citation too, and by the scope's `exact` project value where that
    // settles it: another project's owner whose scope does not load answers as
    // an id never written, whatever it cites. The route's own scope that does
    // not load is an error.
    let wait = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let (_, in_scope) = store.preview(wait, |preview| {
        ScopeFilter::new(project).matches_in(preview, scope_id)
    })?;
    let own = in_scope && (cites_directly || cites_by_event);
    if !own {
        return Ok(not_held(destination));
    }
    let facts = candidate.artifact.ok_or(KernelError::Io)?;
    // The owner cites live evidence, so the project reads a class of it unless
    // the evidence is another project's, as an earlier build let an owner cite.
    if facts.stored_class.is_none() {
        return Ok(not_held(destination));
    }
    // An owner that no surface serves backs no otherwise allowed decision:
    // `kernel.read` serves none of its rows. Nor does one that cites the bytes
    // by its events alone, as a captured memory does: it is told their class
    // where that refuses.
    let owner_served = candidate
        .served
        .is_some_and(|served| served.visibility != SurfaceVisibility::Hidden);
    let owner_backs = cites_directly && owner_served;
    let decision = decide_egress(&facts, request.asserted_sensitivity, owner_backs);
    // The owner is judged by the class the serving view gives it, as the
    // eligibility route judges a candidate: a normal artifact cited by an
    // owner admitted as sensitive does not go remote.
    let owner_barred = candidate.served.is_some_and(|served| {
        served.sensitivity == Sensitivity::Secret
            || (destination == ArtifactDestination::Remote
                && served.sensitivity != Sensitivity::Normal)
    });
    Ok(match decision {
        EgressDecision::Allowed if owner_barred => {
            EgressDecision::Refused(RefusalReason::OwnerSensitive)
        }
        decision => decision,
    })
}

impl HandlerCore {
    pub(crate) async fn handle_kernel_egress_decide(
        &self,
        channel: RouteHandle,
        request: Value,
    ) -> PreparedOutcome {
        let (scope, parsed) =
            match self.kernel_memory_request::<EgressRequest>(channel, request, OPERATION) {
                Ok(bound) => bound,
                Err(outcome) => return outcome,
            };
        let Some(destination) = parse_destination(&parsed.destination) else {
            return crate::invalid_params_error(format!(
                "{OPERATION} destination must be local or remote"
            ));
        };
        // With memory off the store is not read, so its check of the digest is made here.
        let Some(scope) = scope else {
            if !is_lower_hex(&parsed.artifact_digest, 64) {
                return state_only(KernelOutcome::invalid(InvalidReason::InvalidInput));
            }
            return kernel_response(
                &KernelOutcome::Available,
                json!({"decision": not_held(destination).to_json()}),
            );
        };
        let store = scope.store;
        let project = scope.project;
        let decision =
            match blocking(move || evaluate(&store, &project, &parsed, destination)).await {
                Ok(Ok(decision)) => decision,
                Ok(Err(outcome)) | Err(outcome) => return state_only(outcome),
            };
        kernel_response(
            &KernelOutcome::Available,
            json!({"decision": decision.to_json()}),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel::ProviderEgress;

    fn facts(
        eligibility: ArtifactEligibility,
        stored_class: Option<(Sensitivity, ProviderEgress)>,
    ) -> ArtifactEgressFacts {
        ArtifactEgressFacts {
            eligibility,
            stored_class,
        }
    }

    const REMOTE_OK: ArtifactEligibility = ArtifactEligibility::Allowed;

    #[test]
    fn a_secret_is_refused_before_anything_else_is_consulted() {
        let secret = facts(
            ArtifactEligibility::Denied(EligibilityDeniedReason::Secret),
            Some((Sensitivity::Secret, ProviderEgress::RemoteAllowed)),
        );
        for asserted in Sensitivity::ALL {
            for owner_backs in [true, false] {
                assert_eq!(
                    decide_egress(&secret, *asserted, owner_backs),
                    EgressDecision::Refused(RefusalReason::Eligibility(
                        EligibilityDeniedReason::Secret
                    ))
                );
            }
        }
    }

    #[test]
    fn under_declaration_is_refused_before_the_destination_denial() {
        let sensitive_remote = facts(
            ArtifactEligibility::Denied(EligibilityDeniedReason::SensitiveRemote),
            Some((Sensitivity::Sensitive, ProviderEgress::RemoteAllowed)),
        );
        assert_eq!(
            decide_egress(&sensitive_remote, Sensitivity::Normal, true),
            EgressDecision::Refused(RefusalReason::UnderDeclared)
        );
        assert_eq!(
            decide_egress(&sensitive_remote, Sensitivity::Sensitive, true),
            EgressDecision::Refused(RefusalReason::Eligibility(
                EligibilityDeniedReason::SensitiveRemote
            ))
        );
        // Locally the same artifact is eligible, but the assertion is still wrong.
        let sensitive_local = facts(
            REMOTE_OK,
            Some((Sensitivity::Sensitive, ProviderEgress::RemoteAllowed)),
        );
        assert_eq!(
            decide_egress(&sensitive_local, Sensitivity::Normal, true),
            EgressDecision::Refused(RefusalReason::UnderDeclared)
        );
        assert_eq!(
            decide_egress(&sensitive_local, Sensitivity::Sensitive, true),
            EgressDecision::Allowed
        );
        // Over-declaring is not under-declaring.
        let normal = facts(
            REMOTE_OK,
            Some((Sensitivity::Normal, ProviderEgress::RemoteAllowed)),
        );
        assert_eq!(
            decide_egress(&normal, Sensitivity::Sensitive, true),
            EgressDecision::Allowed
        );
    }

    #[test]
    fn eligibility_denials_precede_an_unserved_owner_which_precedes_allowed() {
        for reason in [
            EligibilityDeniedReason::UnknownSensitive,
            EligibilityDeniedReason::ProviderRestricted,
            EligibilityDeniedReason::Tombstoned,
        ] {
            let denied = facts(ArtifactEligibility::Denied(reason), None);
            for owner_backs in [true, false] {
                assert_eq!(
                    decide_egress(&denied, Sensitivity::Normal, owner_backs),
                    EgressDecision::Refused(RefusalReason::Eligibility(reason)),
                    "{reason:?}"
                );
            }
        }
        let normal = facts(
            REMOTE_OK,
            Some((Sensitivity::Normal, ProviderEgress::RemoteAllowed)),
        );
        assert_eq!(
            decide_egress(&normal, Sensitivity::Normal, false),
            EgressDecision::Refused(RefusalReason::WrongScope)
        );
        assert_eq!(
            decide_egress(&normal, Sensitivity::Normal, true),
            EgressDecision::Allowed
        );
    }

    #[test]
    fn wire_shape_is_allowed_or_a_snake_case_refusal() {
        assert_eq!(EgressDecision::Allowed.to_json(), json!("allowed"));
        let expected = [
            (RefusalReason::UnderDeclared, "under_declared"),
            (RefusalReason::WrongScope, "wrong_scope"),
            (RefusalReason::OwnerSensitive, "owner_sensitive"),
            (
                RefusalReason::Eligibility(EligibilityDeniedReason::UnknownSensitive),
                "unknown_sensitive",
            ),
            (
                RefusalReason::Eligibility(EligibilityDeniedReason::SensitiveRemote),
                "sensitive_remote",
            ),
            (
                RefusalReason::Eligibility(EligibilityDeniedReason::ProviderRestricted),
                "provider_restricted",
            ),
            (
                RefusalReason::Eligibility(EligibilityDeniedReason::Secret),
                "secret",
            ),
            (
                RefusalReason::Eligibility(EligibilityDeniedReason::Tombstoned),
                "tombstoned",
            ),
        ];
        assert_eq!(expected.len(), RefusalReason::ALL.len());
        for (reason, name) in expected {
            assert!(RefusalReason::ALL.contains(&reason), "{name}");
            assert_eq!(reason.as_str(), name);
            assert_eq!(
                EgressDecision::Refused(reason).to_json(),
                json!({"refused": name})
            );
        }
    }
}
