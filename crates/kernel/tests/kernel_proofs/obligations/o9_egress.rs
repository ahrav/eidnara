//! O9, no unauthorized provider egress, kernel half:
//!
//! Among the references that one holder has to the same bytes, live or ended, the strictest governs each of them and that holder's next one; a reference that another holder has to the same bytes governs none of them and changes no answer about them; a reference whose holder cannot be read, and a secret that the scanner finds in bytes that stand stored, govern every reference to them, of every holder; and under the class that so governs, secret never leaves, sensitive and unknown never go remote, and a local-only reference pins the object local. A holder is the value of the `project` term under which a reference was ingested.
//!
//! The egress verdict is held over the whole (sensitivity × egress class ×
//! destination × 1–3 references to the same bytes) domain against a spec
//! written independently of the code path, with the references in one holder,
//! split over two, and beside one that names none. So are the spec's own
//! monotone restriction when a reference is added, the unknown and
//! dereferenced cases, and the admission surface hiding sensitive rows on
//! remote-capable surfaces and secret rows everywhere.
//! A daemon gate that turns these decisions into refused requests is outside this binary's scope.

use kernel::{
    ArtifactDestination, ArtifactEligibility, ArtifactHandle, EligibilityDeniedReason, EventKind,
    ProjectScope, ProviderEgress, Sensitivity, Surface, SurfaceVisibility,
};

use crate::fixtures::{
    code_observation, deletion, domain, ingest, intent, root_domain, subject_request,
};
use crate::harness::Proof;

/// Every (sensitivity, egress class) a reference can carry; the matrix
/// indexes into this so its keys stay `Ord` without deriving on kernel types.
/// Adding a variant to either vocabulary widens this product.
const CLASS_COUNT: usize = Sensitivity::ALL.len() * ProviderEgress::ALL.len();
const CLASSES: [(Sensitivity, ProviderEgress); CLASS_COUNT] = classes();

const fn classes() -> [(Sensitivity, ProviderEgress); CLASS_COUNT] {
    let egresses = ProviderEgress::ALL.len();
    let mut out = [(Sensitivity::Normal, ProviderEgress::RemoteAllowed); CLASS_COUNT];
    let mut index = 0;
    while index < CLASS_COUNT {
        out[index] = (
            Sensitivity::ALL[index / egresses],
            ProviderEgress::ALL[index % egresses],
        );
        index += 1;
    }
    out
}

/// Which holder each reference to the same bytes is ingested under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Layout {
    /// None is named.
    Unheld,
    /// The first of [`HOLDERS`] has every reference.
    OneHolder,
    /// The first two take turns.
    TwoHolders,
    /// The first reference names no holder, and the first two take turns at the rest.
    OneUnheld,
}

/// The digests of three projects.
const HOLDERS: [&str; 3] = [
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
    "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
];

impl Layout {
    const ALL: [Self; 4] = [
        Self::Unheld,
        Self::OneHolder,
        Self::TwoHolders,
        Self::OneUnheld,
    ];

    /// The holder in [`HOLDERS`] of the reference at `ordinal`.
    fn holder(self, ordinal: usize) -> Option<usize> {
        match self {
            Self::Unheld => None,
            Self::OneHolder => Some(0),
            Self::TwoHolders => Some(ordinal % 2),
            Self::OneUnheld => ordinal.checked_sub(1).map(|ordinal| ordinal % 2),
        }
    }

    /// The classes of `references` that govern for `holder`: its own and those that name none, and for no holder, all.
    fn governing(self, references: &[usize], holder: Option<usize>) -> Vec<usize> {
        references
            .iter()
            .enumerate()
            .filter(|&(at, _)| {
                holder.is_none() || self.holder(at).is_none_or(|of| Some(of) == holder)
            })
            .map(|(_, &class)| class)
            .collect()
    }
}

/// Expected decision under the policy at the head of this file, for the
/// classes of the references that govern.
fn expected(references: &[usize], destination: ArtifactDestination) -> ArtifactEligibility {
    use ArtifactEligibility::{Allowed, Denied};
    use EligibilityDeniedReason as Reason;
    if references.is_empty() {
        return match destination {
            ArtifactDestination::Local => Allowed,
            ArtifactDestination::Remote | ArtifactDestination::ConfiguredModel => {
                Denied(Reason::UnknownSensitive)
            }
        };
    }
    let classes = references.iter().map(|&index| CLASSES[index]);
    let secret = classes.clone().any(|(s, _)| s == Sensitivity::Secret);
    let sensitive = classes.clone().any(|(s, _)| s == Sensitivity::Sensitive);
    let local_only = classes.clone().any(|(_, e)| e == ProviderEgress::LocalOnly);
    if secret {
        return Denied(Reason::Secret);
    }
    match destination {
        // The configured model reads what a local reader does once a class is stored.
        ArtifactDestination::Local | ArtifactDestination::ConfiguredModel => Allowed,
        ArtifactDestination::Remote if sensitive => Denied(Reason::SensitiveRemote),
        ArtifactDestination::Remote if local_only => Denied(Reason::ProviderRestricted),
        ArtifactDestination::Remote => Allowed,
    }
}

/// Every multiset of one to three class indices, in canonical order. A layout
/// in which the place of a reference says whose it is has every ordering of
/// each.
fn reference_sets(layout: Layout) -> Vec<Vec<usize>> {
    let mut sets = Vec::new();
    for a in 0..CLASSES.len() {
        sets.push(vec![a]);
        for b in a..CLASSES.len() {
            sets.push(vec![a, b]);
            for c in b..CLASSES.len() {
                sets.push(vec![a, b, c]);
            }
        }
    }
    match layout {
        Layout::Unheld | Layout::OneHolder => sets,
        Layout::TwoHolders | Layout::OneUnheld => sets
            .iter()
            .flat_map(|references| distinct_orderings(references))
            .collect(),
    }
}

/// Every distinct ordering of `references`, deduplicated for repeated classes.
fn distinct_orderings(references: &[usize]) -> Vec<Vec<usize>> {
    fn permute(items: &mut Vec<usize>, start: usize, out: &mut Vec<Vec<usize>>) {
        if start == items.len() {
            out.push(items.clone());
            return;
        }
        for index in start..items.len() {
            items.swap(start, index);
            permute(items, start + 1, out);
            items.swap(start, index);
        }
    }
    let mut out = Vec::new();
    permute(&mut references.to_vec(), 0, &mut out);
    out.sort_unstable();
    out.dedup();
    out
}

/// Ingests one reference to `payload` at `class`, under `holder` where it has one.
fn ingest_reference(
    proof: &Proof,
    key: &str,
    payload: &str,
    class: usize,
    holder: Option<usize>,
) -> ArtifactHandle {
    let (sensitivity, egress) = CLASSES[class];
    let mut request = ingest(key, payload.as_bytes(), sensitivity);
    request.provider_egress = egress;
    let store = proof.store();
    let ingested = match holder {
        Some(holder) => {
            request.intent.operation_key = format!("{}:artifact_ingest:{key}", HOLDERS[holder]);
            let holder = ProjectScope::new(HOLDERS[holder]).unwrap();
            store.ingest_artifact_held_by(request, &holder)
        }
        None => store.ingest_artifact(request),
    };
    ingested.unwrap()
}

/// Ingests `references.len()` evidence rows over identical bytes, each under
/// its holder in `layout`, returning the handle of the one digest.
fn ingest_merged(
    proof: &Proof,
    point: usize,
    references: &[usize],
    layout: Layout,
) -> ArtifactHandle {
    let payload = format!("payload-{point}");
    let mut handle: Option<ArtifactHandle> = None;
    for (ordinal, &class) in references.iter().enumerate() {
        let key = format!("point-{point}-{ordinal}");
        let this = ingest_reference(proof, &key, &payload, class, layout.holder(ordinal));
        if let Some(first) = &handle {
            assert_eq!(first.digest, this.digest, "references did not merge");
        }
        handle.get_or_insert(this);
    }
    handle.unwrap()
}

/// What the project `holder` is answered of the bytes of `handle`, or a reader that names none.
fn verdict(
    proof: &Proof,
    holder: Option<usize>,
    handle: &ArtifactHandle,
    destination: ArtifactDestination,
) -> ArtifactEligibility {
    let Some(holder) = holder else {
        let verdict = proof.store().artifact_eligibility(handle, destination);
        return verdict.unwrap();
    };
    let holder = ProjectScope::new(HOLDERS[holder]).unwrap();
    let facts = proof
        .store()
        .artifact_egress_facts_for(&holder, handle, destination);
    facts.unwrap().eligibility
}

/// The stored class of each row that `holder` has of the bytes of `handle`.
fn stored_classes(proof: &Proof, handle: &ArtifactHandle, holder: usize) -> Vec<(String, String)> {
    proof
        .db()
        .prepare(
            "SELECT e.sensitivity_class,e.provider_egress_class FROM evidence_meta e
             JOIN commit_log c ON c.commit_seq=e.created_commit_seq
             WHERE e.artifact_digest=?1 AND substr(c.operation_key,1,64)=?2",
        )
        .unwrap()
        .query_map([&handle.digest, HOLDERS[holder]], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap()
}

/// Runs the matrix with the references laid out as `layout`: each of the first
/// two holders is answered by the references that govern for it, and has their
/// strictest class on each of its rows. Where one
/// names no holder, a third holder that ingests the laxest class behind them
/// is answered by that one and its own.
fn holds_the_matrix(layout: Layout) {
    let mut proof = Proof::open();
    proof.commit(intent("seed"), |envelope| {
        envelope.insert_domain(root_domain())?;
        Ok(String::new())
    });
    let mut allowed = 0;
    for (point, references) in reference_sets(layout).iter().enumerate() {
        let handle = ingest_merged(&proof, point, references, layout);
        let mut holds = |holder: usize, governing: &[usize]| {
            for &destination in ArtifactDestination::ALL {
                let actual = verdict(&proof, Some(holder), &handle, destination);
                assert_eq!(
                    actual,
                    expected(governing, destination),
                    "{references:?}, {layout:?}, holder {holder} to {destination:?}"
                );
                allowed += usize::from(actual == ArtifactEligibility::Allowed);
            }
            // The verdict folds the rows once more, so the class that the ingests left on each is read as well.
            let rows = stored_classes(&proof, &handle, holder);
            let held = |at: &usize| layout.holder(*at) == Some(holder);
            let held = (0..references.len()).filter(held).count() + usize::from(holder == 2);
            assert_eq!(
                rows.len(),
                held,
                "{references:?}, {layout:?}: holder {holder}"
            );
            for class in rows {
                assert_eq!(
                    (class.0.as_str(), class.1.as_str()),
                    stored_class(governing),
                    "{references:?}, {layout:?}: a row of holder {holder}"
                );
            }
        };
        for holder in [0, 1] {
            holds(holder, &layout.governing(references, Some(holder)));
        }
        if layout == Layout::OneUnheld {
            // Class 0 is the laxest of [`CLASSES`].
            let (key, payload) = (format!("late-{point}"), format!("payload-{point}"));
            ingest_reference(&proof, &key, &payload, 0, Some(2));
            holds(2, &[references[0], 0]);
        }
    }
    // Positive control: the matrix is not uniformly denied.
    assert!(allowed > 0);
}

/// Rejects a class for each reference: a laxer second reference of the holder reads the stricter class of its first.
#[test]
fn o9_matrix_in_one_holder() {
    holds_the_matrix(Layout::OneHolder);
}

/// Rejects a class that is the bytes' across holders.
#[test]
fn o9_matrix_split_over_two_holders() {
    holds_the_matrix(Layout::TwoHolders);
}

/// Rejects a fold that skips a row with no readable holder, and one that writes a holder's class onto such a row: the
/// third holder then reads that class.
#[test]
fn o9_one_reference_with_no_holder_governs_both() {
    holds_the_matrix(Layout::OneUnheld);
}

/// The matrix of references that name no holder, read over every holder's.
#[test]
fn eligibility_matrix_is_exhaustive() {
    let mut proof = Proof::open();
    proof.commit(intent("seed"), |envelope| {
        envelope.insert_domain(root_domain())?;
        Ok(String::new())
    });
    let sets = reference_sets(Layout::Unheld);
    // The closed-form multiset count keeps a widened vocabulary from silently
    // shrinking the matrix.
    let classes = CLASSES.len();
    assert_eq!(
        sets.len(),
        classes + classes * (classes + 1) / 2 + classes * (classes + 1) * (classes + 2) / 6
    );
    let mut allowed = 0;
    for (point, references) in sets.iter().enumerate() {
        let handle = ingest_merged(&proof, point, references, Layout::Unheld);
        for &destination in ArtifactDestination::ALL {
            let actual = proof
                .store()
                .artifact_eligibility(&handle, destination)
                .unwrap();
            assert_eq!(
                actual,
                expected(references, destination),
                "{references:?} to {destination:?}"
            );
            if actual == ArtifactEligibility::Allowed {
                allowed += 1;
            }
        }
    }
    // Positive control: the matrix is not uniformly denied.
    assert!(allowed > 0);
}

/// The merged-reference fold reads rows in query order, and `expected` reads
/// the set with `any`, so every ordering owes the same decision.
#[test]
fn eligibility_ignores_the_order_references_were_ingested_in() {
    let mut proof = Proof::open();
    proof.commit(intent("seed"), |envelope| {
        envelope.insert_domain(root_domain())?;
        Ok(String::new())
    });
    let mut point = 0;
    let mut reordered = 0;
    for references in reference_sets(Layout::OneHolder) {
        let orderings = distinct_orderings(&references);
        if orderings.len() == 1 {
            continue;
        }
        reordered += 1;
        let layouts = [Layout::Unheld, Layout::OneHolder];
        for (ordering, layout) in orderings.iter().flat_map(|o| layouts.map(|l| (o, l))) {
            let handle = ingest_merged(&proof, point, ordering, layout);
            point += 1;
            for &destination in ArtifactDestination::ALL {
                assert_eq!(
                    verdict(&proof, layout.holder(0), &handle, destination),
                    expected(&references, destination),
                    "{ordering:?}, {layout:?} to {destination:?}"
                );
            }
        }
    }
    // These assertions require sets whose classes differ, the only ones with
    // more than one ordering.
    assert!(reordered > 0);
}

/// The stored class each live row carries, as the policy states it: the
/// strictest sensitivity present, and local-only if any reference is. The
/// matches force a new variant in either vocabulary through here.
fn stored_class(references: &[usize]) -> (&'static str, &'static str) {
    let classes = references
        .iter()
        .map(|&index| CLASSES[index])
        .collect::<Vec<_>>();
    let sensitivity = classes
        .iter()
        .map(|&(sensitivity, _)| sensitivity)
        .max()
        .unwrap();
    let local_only = classes
        .iter()
        .any(|&(_, egress)| egress == ProviderEgress::LocalOnly);
    let sensitivity = match sensitivity {
        Sensitivity::Normal => "normal",
        Sensitivity::Sensitive => "sensitive",
        Sensitivity::Secret => "secret",
    };
    let egress = match local_only {
        true => "local_only",
        false => "remote_allowed",
    };
    (sensitivity, egress)
}

/// An ingest rewrites every live row that its holder has of the digest to the
/// merged class, so they all carry the strictest one, and no other row. That
/// invariant, not the read-side fold, is what makes a decision independent of
/// which rows a query returns or in what order. An ingest that names no holder
/// rewrites every live row. One that names a holder leaves a row that names none.
#[test]
fn merging_a_reference_rewrites_every_live_row_of_its_holder_to_the_restrictive_class() {
    let mut proof = Proof::open();
    proof.commit(intent("seed"), |envelope| {
        envelope.insert_domain(root_domain())?;
        Ok(String::new())
    });
    let sets = [
        [0, 0, 0, 0, 0, 1],
        [0, 0, 0, 0, 0, 2],
        [0, 1, 0, 4, 0, 0],
        [3, 0, 0, 0, 0, 0],
    ];
    let cases = Layout::ALL
        .iter()
        .flat_map(|&layout| sets.map(|references| (layout, references)));
    for (point, (layout, references)) in cases.enumerate() {
        let handle = ingest_merged(&proof, point, &references, layout);
        // The evidence ids end in the ordinals of the references.
        let rows = proof
            .db()
            .prepare(
                "SELECT sensitivity_class,provider_egress_class FROM evidence_meta
                 WHERE artifact_digest=?1 AND invalidated_commit_seq IS NULL
                 ORDER BY evidence_id",
            )
            .unwrap()
            .query_map([&handle.digest], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap();
        assert_eq!(rows.len(), references.len(), "{references:?}");
        for (ordinal, row) in rows.iter().enumerate() {
            let governing = match layout.holder(ordinal) {
                None if layout == Layout::OneUnheld => vec![references[ordinal]],
                holder => layout.governing(&references, holder),
            };
            assert_eq!(
                (row.0.as_str(), row.1.as_str()),
                stored_class(&governing),
                "{references:?}, {layout:?}: the row of reference {ordinal}"
            );
        }
    }
}

/// The matrix stops at three references, but production merges and folds every
/// live row of a holder and permits arbitrarily many. Each case puts the restrictive class
/// past that edge, and the control asserts the answer differs from the one the
/// leading permissive references alone would give.
#[test]
fn a_restrictive_reference_past_the_matrix_edge_still_governs() {
    let mut proof = Proof::open();
    proof.commit(intent("seed"), |envelope| {
        envelope.insert_domain(root_domain())?;
        Ok(String::new())
    });
    // Class 0 is (Normal, RemoteAllowed), the only fully permissive class; the
    // restrictive classes are one of each denial kind.
    let permissive = 0;
    let cases = [(3usize, 1usize), (3, 2), (3, 4), (5, 1), (5, 2), (5, 4)];
    for (point, (leading, restrictive)) in cases.into_iter().enumerate() {
        let mut references = vec![permissive; leading];
        references.push(restrictive);
        assert_ne!(
            expected(&references, ArtifactDestination::Remote),
            expected(&references[..leading], ArtifactDestination::Remote),
            "control: {references:?} must differ from its permissive prefix"
        );
        for layout in Layout::ALL {
            let point = 10 * point + layout as usize;
            let handle = ingest_merged(&proof, point, &references, layout);
            for holder in [None, Some(0), Some(1)] {
                let governing = layout.governing(&references, holder);
                for &destination in ArtifactDestination::ALL {
                    assert_eq!(
                        verdict(&proof, holder, &handle, destination),
                        expected(&governing, destination),
                        "{references:?}, {layout:?}, holder {holder:?} to {destination:?}"
                    );
                }
            }
        }
    }
}

/// A property of the written policy itself, holding for `expected` and
/// matching the exhaustive matrix, which together prove it for production.
/// `reference_sets` starts at one reference, so the first-reference transition
/// is out of scope here and covered below.
#[test]
fn expected_policy_never_widens_when_a_reference_joins_a_referenced_artifact() {
    let mut widened = 0;
    let mut narrowed = 0;
    for references in reference_sets(Layout::OneHolder) {
        if references.len() == 3 {
            continue;
        }
        for class in 0..CLASSES.len() {
            let mut wider = references.clone();
            wider.push(class);
            wider.sort_unstable();
            for &destination in ArtifactDestination::ALL {
                let before = expected(&references, destination);
                let after = expected(&wider, destination);
                if after == ArtifactEligibility::Allowed && before != ArtifactEligibility::Allowed {
                    widened += 1;
                }
                if after != ArtifactEligibility::Allowed && before == ArtifactEligibility::Allowed {
                    narrowed += 1;
                }
            }
        }
    }
    assert_eq!(widened, 0);
    // Positive control: some additions do restrict, so the check is live.
    assert!(narrowed > 0);
}

/// The unreferenced case is unknown, not permissive, so it denies remote. The
/// first reference widens remote exactly when it proves the artifact normal and
/// remote-allowed, and narrows local exactly when it proves it secret.
#[test]
fn the_first_reference_widens_remote_only_for_a_remote_allowed_normal_class() {
    use ArtifactEligibility::Allowed;
    assert_eq!(
        expected(&[], ArtifactDestination::Remote),
        ArtifactEligibility::Denied(EligibilityDeniedReason::UnknownSensitive)
    );
    assert_eq!(expected(&[], ArtifactDestination::Local), Allowed);
    let mut widens_remote = Vec::new();
    let mut narrows_local = Vec::new();
    for (class, &pair) in CLASSES.iter().enumerate() {
        if expected(&[class], ArtifactDestination::Remote) == Allowed {
            widens_remote.push(pair);
        }
        if expected(&[class], ArtifactDestination::Local) != Allowed {
            narrows_local.push(pair);
        }
    }
    // The expected sequences follow `CLASSES` construction order
    // (`Sensitivity::ALL` outer, `ProviderEgress::ALL` inner).
    assert_eq!(
        widens_remote,
        [(Sensitivity::Normal, ProviderEgress::RemoteAllowed)]
    );
    assert_eq!(
        narrows_local,
        [
            (Sensitivity::Secret, ProviderEgress::RemoteAllowed),
            (Sensitivity::Secret, ProviderEgress::LocalOnly),
        ]
    );
}

#[test]
fn unknown_and_dereferenced_digests_allow_local_and_deny_remote() {
    let mut proof = Proof::open();
    proof.commit(intent("seed"), |envelope| {
        envelope.insert_domain(root_domain())?;
        Ok(String::new())
    });
    let never = ArtifactHandle {
        digest: "a".repeat(64),
        evidence_id: "absent".to_string(),
    };
    for &destination in ArtifactDestination::ALL {
        assert_eq!(
            proof
                .store()
                .artifact_eligibility(&never, destination)
                .unwrap(),
            expected(&[], destination)
        );
    }
    let handle = ingest_merged(&proof, 0, &[0], Layout::Unheld);
    assert_eq!(
        proof
            .store()
            .artifact_eligibility(&handle, ArtifactDestination::Remote)
            .unwrap(),
        ArtifactEligibility::Allowed,
        "positive control: a live normal reference is remote-eligible"
    );
    proof
        .store()
        .delete_artifact(deletion("dereference", &handle.digest))
        .unwrap();
    for &destination in ArtifactDestination::ALL {
        assert_eq!(
            proof
                .store()
                .artifact_eligibility(&handle, destination)
                .unwrap(),
            expected(&[], destination)
        );
    }
}

#[test]
fn tombstone_denies_before_any_reference_is_consulted() {
    let mut proof = Proof::open();
    proof.commit(intent("seed"), |envelope| {
        envelope.insert_domain(root_domain())?;
        Ok(String::new())
    });
    let handle = ingest_merged(&proof, 0, &[0], Layout::Unheld);
    let mut purge = deletion("purge", &handle.digest);
    purge.kind = kernel::ArtifactDeletionKind::Purge;
    purge.operator_id = Some("operator".to_string());
    purge.target_locator = Some("incident://proof".to_string());
    purge.reason = Some("proof".to_string());
    proof.store().delete_artifact(purge).unwrap();
    for &destination in ArtifactDestination::ALL {
        assert_eq!(
            proof
                .store()
                .artifact_eligibility(&handle, destination)
                .unwrap(),
            ArtifactEligibility::Denied(EligibilityDeniedReason::Tombstoned)
        );
    }
}

/// Expected admission visibility, stated as the policy rather than read from
/// `surface_visibility`: secret is hidden everywhere, sensitive only reaches
/// explicit user search, normal reaches every surface. Both matches are
/// exhaustive, so a new variant in either vocabulary must be classified here.
fn expected_visibility(sensitivity: Sensitivity, surface: Surface) -> Option<SurfaceVisibility> {
    let reaches_automatic_surfaces = match sensitivity {
        Sensitivity::Normal => true,
        Sensitivity::Sensitive | Sensitivity::Secret => false,
    };
    let reaches_explicit_search = match sensitivity {
        Sensitivity::Normal | Sensitivity::Sensitive => true,
        Sensitivity::Secret => false,
    };
    let reaches = match surface {
        Surface::AutoInject | Surface::AutoSearch => reaches_automatic_surfaces,
        Surface::ExplicitSearch => reaches_explicit_search,
    };
    reaches.then_some(SurfaceVisibility::Visible)
}

#[test]
fn admission_hides_sensitive_subjects_on_remote_capable_surfaces() {
    let mut proof = Proof::open();
    proof.commit(intent("seed"), |envelope| {
        envelope.insert_domain(root_domain())?;
        Ok(String::new())
    });
    // One subject per sensitivity, admitted by the same observed-code event, so
    // any surface difference is the sensitivity gate.
    let subjects = Sensitivity::ALL
        .iter()
        .enumerate()
        .map(|(offset, &sensitivity)| (offset + 1, sensitivity))
        .collect::<Vec<_>>();
    for &(index, sensitivity) in &subjects {
        let mut spec = domain(index);
        spec.sensitivity = sensitivity;
        let object_id = spec.object_id.clone();
        proof.commit(intent(&format!("admit-{index}")), move |envelope| {
            let mut trigger = code_observation(&format!("subject-{index}"));
            trigger.source_kind = spec.source_kind.clone();
            trigger.source_id = spec.source_id.clone();
            trigger.source_revision = spec.source_revision;
            let mut request = subject_request(&object_id, EventKind::CodeObserved);
            request.event.trigger_object_id = Some(trigger.observation_id.clone());
            envelope.insert_domain(spec)?;
            envelope.insert_observation(trigger)?;
            envelope.record_admission(request)?;
            Ok(String::new())
        });
    }
    proof.restart();
    let tip = proof.tip();
    // An absent row is also what a never-admitted object yields, so every
    // subject must be known at the tip for `None` to mean hidden.
    let known = proof.store().known_as_of(tip).unwrap();
    for &(index, _) in &subjects {
        let object_id = format!("object-{index}");
        assert!(
            known.objects.iter().any(|row| row.object_id == object_id),
            "positive control: {object_id} is known at the tip"
        );
    }
    let visibility = |surface: Surface, object_id: &str| {
        proof
            .store()
            .visible_as_of(surface, tip)
            .unwrap()
            .rows
            .into_iter()
            .find(|row| row.object.object_id == object_id)
            .map(|row| row.visibility)
    };
    // These assertions require the matrix to contain both a visible and a
    // hidden cell, so the comparison below discriminates.
    let cells = || {
        subjects.iter().flat_map(|&(index, sensitivity)| {
            Surface::ALL
                .iter()
                .map(move |&surface| (index, sensitivity, surface))
        })
    };
    assert!(cells().any(|(_, s, f)| expected_visibility(s, f).is_some()));
    assert!(cells().any(|(_, s, f)| expected_visibility(s, f).is_none()));
    for (index, sensitivity, surface) in cells() {
        let object_id = format!("object-{index}");
        assert_eq!(
            visibility(surface, &object_id),
            expected_visibility(sensitivity, surface),
            "{sensitivity:?} subject on {surface:?}"
        );
    }
}
