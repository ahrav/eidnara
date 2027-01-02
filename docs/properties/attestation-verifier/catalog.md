# Attestation verifier: catalog

Method: `../METHOD.md`. The records come from the Property Catalog of the
deterministic attestation verifier specification
([#1169](https://github.com/ahrav/eidnara/issues/1169)), authored against
Eidnara `3a3b916b7`. The specification's working bundle is not durable
(specification N4), so the U1 ticket
([#1170](https://github.com/ahrav/eidnara/issues/1170)) reconstructs the 23
existing-behavior records and the 18 proposed obligations from the
specification body, applies the portfolio evaluation's accepted refinements
and four reference corrections, and re-verifies every reference against the
#1170 branch, based on `84743e366`. A reference `path:line` names the first
line of the function, constant, or test it cites, or the named line inside it.
Each later ticket (#1171 to #1174) converts the records its change makes
checkable and re-verifies every reference at its branch; #1171 re-verified
every reference into the files it changed at its branch, and #1172 and
#1173 did the same at theirs. #1174 converts the last proposed record,
applies the remaining queued portfolio items, and re-verifies every
reference in the part at its branch tip.

This ticket set amends the specification's proposed obligations in four
ways. The reason set has no `range_outside_blob` and no `filter_unavailable`
(OQ6-16 and OQ6-8 as decided). A claim carries no range. The admission
oracle follows the write-set ticket
([#1172](https://github.com/ahrav/eidnara/issues/1172)): an attestation's
first admission yields `Outcome::Admit` at effective maturity `Verified`, so
the oracle is effective maturity `Verified` with disposition `Active`, never
the outcome. The `MarkStale` reason names the cited sha256 and the git blob
id at the path where #1172 AC8 and #1169 D6 say "both digests": a mismatch
the header size decides reads no bytes, so no observed content digest exists.

## Scope

Existing surfaces, read at the branch tip:

1. S1, Kernel admission for witness events: `crates/kernel/src/admission.rs`
   (`evaluate_admission`, `record_admission`, `validate_trigger`,
   `validate_provenance`, `automatic_ceiling`, `event_effect`).
2. S2, decision lineage and dispositions: `crates/kernel/src/admission.rs`
   (`supersede_decision`, `refuse_barred_lineage`),
   `crates/kernel/src/slice/write.rs` (`validate_successor`,
   `retire_evidence`), and `crates/kernel/src/cas/deletion.rs`
   (`delete_artifact`).
3. S3, applicability payload and cheap checks:
   `crates/kernel/src/applicability/checks.rs`.
4. S4, the isolated bounded git open and the Kernel checkout open:
   `crates/daemon/src/git_sources.rs` and
   `crates/kernel/src/applicability/checkout.rs` (`open_isolated`).
5. S5, `repository_documents` publication:
   `crates/daemon/src/source_capture.rs` and
   `crates/daemon/src/project_docs.rs`.
6. S6, plugin route class derivation:
   `crates/daemon/src/kernel_routes/commit.rs` (`derive_classes`).
7. S7, claim causality: `crates/kernel/src/claim_causality.rs`.

New behavior: N1 verifiability; N2 verdict; N3 attestation; N4 witness; N5
stale path; N6 party; N7 bounded pass; N8 applicability. #1170 lands N2
in `crates/daemon/src/attestation_verifier.rs`: the `Claim`, `Observed`,
`Verdict`, and `Reason` domain, the pure `verdict` and `header_verdict`
functions, and the `verify` driver over `git_sources::open_with_slots`.
#1171 lands N1 in `crates/daemon/src/attestation_verifier/classify.rs`:
`classify`, the closed `Unverifiable` reasons, the `DocumentKind` path rule,
and the `VerifierInput` a write set consumes, over two Kernel reads, the
evidence-keyed descriptor read in `crates/kernel/src/source_descriptor.rs`
and the anchor-condition read in `crates/kernel/src/anchor_write.rs`, which
it runs with its standing and linked-evidence reads in one
`KernelStore::read_at` transaction (`crates/kernel/src/snapshot_read.rs`).
#1172 lands N3 to N5 and the write-set half of N6 in
`crates/daemon/src/attestation_verifier/attest.rs`: the deterministic
`Identity`, the `Match` envelope built by `WriteSet`, the `Mismatch` stale
path, and `attest`, which returns one `Outcome` per decision; the `verify`
driver's `Evaluation` gains the blob id the path resolved to, and
`crates/kernel/src/anchor_write.rs` gains the envelope's anchor-condition read
the recheck uses, `crates/kernel/src/slice/read.rs` the envelope's decision-row
and linked-evidence reads, and `crates/kernel/src/claim_facts.rs` the
snapshot's served-facts read. The plugin-route half of N6 is the existing
`derive_classes` and `resolve_classes` guard in
`crates/daemon/src/kernel_routes/commit.rs`, covered by the route test at
`crates/daemon/tests/kernel_routes.rs:6781`, and the route's refusal of row
ids under the verifier's prefixes, covered at `:6837`. #1173 lands
N7: the bounded pass with its process-local cursor, budgets, retry
bookkeeping, and counters in
`crates/daemon/src/attestation_verifier/bounded_pass.rs`, behind the
user-only `verifier.enabled` key, over the Kernel page read
`scope_decisions_after_within_budget` in `crates/kernel/src/slice/read.rs`,
and the per-data-home task that paces it in `crates/daemon/src/verifier_task.rs`,
outside the verifier module so that module stays free of the async runtime.
#1174 lands N8: the applicability step in
`crates/daemon/src/attestation_verifier/applicability.rs`, which reads an
attestation's witness detail and its lineage's live document descriptor and
marks the attestation `Stale` when the digests differ, run by the pass after
verification from a second process-local cursor, over Kernel reads made in one
`read_at` transaction per page: the registry source page
`SnapshotRead::scope_source_decisions_after` in `crates/kernel/src/slice/read.rs`,
the standing read `SnapshotRead::decision_standing`, the witness read
`SnapshotRead::observation_for_object`, and the lineage-keyed descriptor reads
`SnapshotRead::live_source_descriptor_digest_of_lineage` and
`SnapshotRead::live_source_descriptor_of_lineage` in
`crates/kernel/src/source_descriptor.rs`.

## Status vocabulary

`Status:` uses METHOD's `active` for every record: the 23 existing-behavior
records, the two N2 records #1170 made checkable, the two N1 records #1171
made checkable, the nine N3 to N6 records #1172 made checkable, the four N7
records #1173 made checkable, and the N8 record #1174 made checkable. Each
converted record names the ticket that converted it. Every existing check
named in this part has status `unaudited` in `existing-checks.md`.

## Reachability classes

- `default-production`: reached with the shipped configuration, through plugin
  routes, memory capture, or every admission.
- `explicit-config-only`: reached only when source capture or the verifier
  is enabled; `source_capture_enabled` defaults to off
  (`crates/daemon/src/config.rs:368`), and the user-only `verifier_enabled`
  defaults to off (`crates/daemon/src/config.rs:371`). The bounded pass calls
  `verify`, `classify`, and `attest` only for a project whose flag is on
  (`crates/daemon/src/attestation_verifier/bounded_pass.rs:379`).
- `test-only`: no production caller at the branch tip. Each record states its
  own evidence: no production caller of the applicability engine,
  `read_selection`, or `delete_artifact`, and no production caller that
  reaches the guarded branch through the verifier's write set, the one
  production emitter of `CodeObserved` and caller of
  `record_claim_causality`.

## Index

| Slug | Type | Surface | Status | Semantics | Reachability |
| --- | --- | --- | --- | --- | --- |
| `p6-degraded-witness-event-denies-without-error` | safety | S1 | active | `always` | explicit-config-only |
| `p6-witness-cannot-lift-an-inference-class-subject` | safety | S1 | active | `always` | test-only |
| `p6-trigger-must-match-subject-source-triple` | safety | S1 | active | `always` | explicit-config-only |
| `p6-trigger-sensitivity-composes-into-admission` | safety | S1 | active | `always` | explicit-config-only |
| `p6-validated-witness-under-trusted-classes-promotes` | reachability | S1 | active | `sometimes` | explicit-config-only |
| `p6-object-subject-provenance-passes-trusted-classes` | safety | S1 | active | `always` | default-production |
| `p6-policy-digest-pins-admission-policy` | safety | S1 | active | `always` | default-production |
| `p6-successor-keeps-identity-and-advances-revision` | safety | S2 | active | `always` | default-production |
| `p6-replaced-decision-is-invalidated-and-unserved` | safety | S2 | active | `always` | default-production |
| `p6-barred-lineage-refuses-supersession` | safety | S2 | active | `always` | default-production |
| `p6-mark-stale-withdraws-support-and-is-terminal-in-place` | safety | S2 | active | `always` | default-production |
| `p6-object-applicability-payload-fails-closed` | safety | S3 | active | `always` | test-only |
| `p6-failed-cheap-check-is-stale-and-handed-to-repair` | safety | S3 | active | `always` | test-only |
| `p6-blob-read-is-header-gated-before-decode` | safety | S4 | active | `always` | test-only |
| `p6-document-descriptor-identity-digest-and-revision` | safety | S5 | active | `always` | explicit-config-only |
| `p6-document-republishes-only-on-digest-change-and-retires-on-missing` | safety | S5 | active | `always` | explicit-config-only |
| `p6-plugin-source-kind-table-is-closed-and-classes-never-raised` | safety | S6 | active | `always` | default-production |
| `p6-plugin-cannot-replace-a-foreign-source-decision` | safety | S2, S6 | active | `always` | default-production |
| `p6-derived-reinjection-parents-live-at-write-and-existed-at-read` | safety | S7 | active | `always` | explicit-config-only |
| `p6-direct-observation-requires-exact-evidence-digest` | safety | S7 | active | `always` | test-only |
| `p6-document-evidence-cited-by-fk-serves-no-wider-than-explicit-search` | safety | S5, S1 | active | `always` | explicit-config-only |
| `p6-artifact-deletion-invalidates-cited-evidence-without-the-citation-guard` | safety | S2 | active | `always` | test-only |
| `p6-kernel-checkout-open-has-no-allocation-limit-and-honors-replacements` | safety | S4 | active | `always` | test-only |
| `p6-new-verifiability-pure-function-of-snapshot` | safety | N1 | active | `always` | explicit-config-only |
| `p6-new-verifier-input-anchor-and-document-citation` | safety | N1 | active | `always` | explicit-config-only |
| `p6-new-attestation-identity-unique-per-decision-oid` | safety | N3 | active | `always` | explicit-config-only |
| `p6-new-attestation-classes-and-cited-fields` | safety | N3 | active | `always` | explicit-config-only |
| `p6-new-attestation-sibling-model-stays-candidate` | safety | N3 | active | `always` | explicit-config-only |
| `p6-new-attestation-verified-only-via-witness` | safety | N4 | active | `always` | explicit-config-only |
| `p6-new-witness-evidence-id-equals-attestation` | safety | N4 | active | `always` | explicit-config-only |
| `p6-new-witness-degradation-never-silent` | safety | N4 | active | `always` | explicit-config-only |
| `p6-new-attestation-write-set-one-outcome` | safety | N3 | active | `always` | explicit-config-only |
| `p6-new-mismatch-stale-unavailable-silent` | safety | N5 | active | `always` | explicit-config-only |
| `p6-new-party-distinct-and-self-refusal` | safety | N6 | active | `always` | default-production |
| `p6-new-flag-off-nothing-runs` | safety | N7 | active | `unreachable` | default-production |
| `p6-new-pass-bounds-and-accounting` | safety | N7 | active | `always` | explicit-config-only |
| `p6-new-cursor-never-skips-unresolved` | safety | N7 | active | `always` | explicit-config-only |
| `p6-new-pass-progress-under-transient-unavailable` | liveness | N7 | active | `always` | explicit-config-only |
| `p6-new-attestation-stale-on-byte-change` | safety | N8 | active | `always-or-unreached` | explicit-config-only |
| `p6-new-verdict-deterministic` | safety | N2 | active | `always` | explicit-config-only |
| `p6-new-blob-read-bounded-at-oid` | safety | N2 | active | `always` | explicit-config-only |

Counts: 41 records, all active; 23 existing-behavior records with
`unaudited` existing checks, and 18 records #1170 to #1174 convert to
active. Semantics distribution: `always` 38, `sometimes` 1,
`always-or-unreached` 1, `unreachable` 1, `reachable` 0. Types: 39 safety, 1
reachability, 1 liveness. Reachability: 7 test-only, 10 default-production,
24 explicit-config-only. The specification
labelled
`p6-artifact-deletion-invalidates-cited-evidence-without-the-citation-guard`
`default-production`; `delete_artifact` has no production caller at the
branch tip, so this part labels it `test-only`.

## Records

### p6-degraded-witness-event-denies-without-error

Type: safety
Reachability: explicit-config-only - the verifier write set's admission (`crates/daemon/src/attestation_verifier/attest.rs:455`) submits `CodeObserved` or `ConfigObserved` with its witness as trigger from the bounded pass (`crates/daemon/src/attestation_verifier/bounded_pass.rs:781`), which runs only while the user-only `verifier.enabled` is on; it defaults to off (`crates/daemon/src/config.rs:371`; corrected by symbol from line 201, which is inside `default_stage1_model`). The other daemon emitter, `observe_code` (`crates/daemon/src/lib.rs#observe_code`), sits inside the module the `test-support` or `direct-host-fixture` feature gates at `crates/daemon/src/lib.rs#kernel_route_fixtures`
Status: active
Exercised: yes - Kernel admission tests submit witness events with an unvalidated, foreign, other-revision, and invalidated trigger; the verifier write-set test rewrites its witness's kind at insert and the admission returns below `Verified` with no error
Guarantee: A `CodeObserved` or `ConfigObserved` event whose trigger id is well-formed but fails validation is evaluated as `Other` and admitted with outcome `Deny` and no error; a malformed trigger id is refused by `identity` before validation.
Check: `always` - for every witness event whose well-formed trigger fails `validate_trigger`, the recorded admission has outcome `deny`, the subject's effective maturity is unchanged, and the commit returns `Ok`; scoped to well-formed ids by refinement R3
Fault/timing angle: none
Required faults and enabling state: F1: a trigger absent, from another source, of the other kind, invalidated, at another revision, or with retired backing evidence
Confidence: high - [evidence](evidence/p6-degraded-witness-event-denies-without-error.md). Read `validate_trigger` (`crates/kernel/src/admission.rs#validate_trigger`), which returns `Ok(None)` for every failed lookup, and the call at `crates/kernel/src/admission.rs:1774` whose `None` evaluates `EventKind::Other` at `:1814`; `event_effect` (`crates/kernel/src/admission.rs#event_effect`) maps `Other` to `Deny`
Existing check: `crates/kernel/tests/kernel_admission.rs:648`, `:677`, `:1323`, `:1339`; `crates/daemon/tests/attestation_verifier_attest.rs:854` (unaudited)
Impact: a writer that reads success as promotion would count a `Candidate` row as verified; #1172 asserts maturity itself (`p6-new-witness-degradation-never-silent`)
Open questions: None.

### p6-witness-cannot-lift-an-inference-class-subject

Type: safety
Reachability: test-only - the daemon emitters of `CodeObserved` are `observe_code` (`crates/daemon/src/lib.rs#observe_code`), inside the module the `test-support` or `direct-host-fixture` feature gates at `crates/daemon/src/lib.rs#kernel_route_fixtures`, and the verifier write set (`crates/daemon/src/attestation_verifier/attest.rs:455`), which submits it only on its own subject under `(TrustedLocalCode, CurrentCode|CurrentConfig)`, so no production caller submits a witness event on an inference-class subject
Status: active
Exercised: yes - admission unit tests evaluate every legal source and taint pair against its ceiling
Guarantee: A subject admitted under `(ModelInference, AssistantInference)` has an automatic ceiling of `Candidate`: a witness event that raises support above that ceiling requires valid approval, and an admission whose classes differ from the subject's prior admission is refused.
Check: `always` - for every admission of a subject with a prior admission the classes equal the prior's, and for every subject under an inference taint a witness event that raises effective maturity above `Candidate` carries valid approval
Fault/timing angle: none
Required faults and enabling state: a model-class decision followed by a `CodeObserved` event with a valid trigger; a second admission of that subject under trusted classes
Confidence: high - [evidence](evidence/p6-witness-cannot-lift-an-inference-class-subject.md). Read `automatic_ceiling` (`crates/kernel/src/admission.rs#automatic_ceiling`), which maps every inference taint to `Candidate`, and the prior-class refusal at `crates/kernel/src/admission.rs:401` in `evaluate_admission` (`:396-402`)
Existing check: `crates/kernel/src/admission.rs:5903`, `:5681` (unaudited)
Impact: a model-proposed decision promoted in place would reach auto-inject without a distinct party
Open questions: None.

### p6-trigger-must-match-subject-source-triple

Type: safety
Reachability: explicit-config-only - the verifier write set's admission (`crates/daemon/src/attestation_verifier/attest.rs:455`) submits `CodeObserved` or `ConfigObserved` with its witness as trigger from the bounded pass (`crates/daemon/src/attestation_verifier/bounded_pass.rs:781`), which runs only while the user-only `verifier.enabled` is on; it defaults to off (`crates/daemon/src/config.rs:371`; corrected by symbol from line 201, which is inside `default_stage1_model`). The other daemon emitter, `observe_code` (`crates/daemon/src/lib.rs#observe_code`), sits inside the module the `test-support` or `direct-host-fixture` feature gates at `crates/daemon/src/lib.rs#kernel_route_fixtures`
Status: active
Exercised: yes - Kernel admission tests submit triggers from another source, at another revision, of the other kind, invalidated, and with retired evidence; a verifier fixture admits one attestation identity's subject through another identity's witness and it stays at `Candidate`
Guarantee: Under trusted classes whose ceiling admits `Verified`, a witness event promotes only when its trigger observation is live, of the event's kind, carries the subject's exact `(source_kind, source_id, source_revision)`, and has live backing evidence when it cites any.
Check: `always` - every admission row with a witness kind and outcome `admit` or `promote` names a trigger observation that, at the admission's commit, was live, of kind `code_present` or `config_present` matching the event, had the subject's source triple, and had live or absent backing evidence; the trusted-class precondition is refinement R4
Fault/timing angle: the trigger or its evidence invalidated in an earlier commit or earlier in the same envelope
Required faults and enabling state: F1
Confidence: high - [evidence](evidence/p6-trigger-must-match-subject-source-triple.md). Read the lookup predicate in `validate_trigger` (`crates/kernel/src/admission.rs#validate_trigger`); it compares the source triple and liveness and never compares evidence ids
Existing check: `crates/kernel/tests/kernel_admission.rs:677`, `:1292`, `:1323`, `:1339`, `:4211`; `crates/daemon/tests/attestation_verifier_attest.rs:1132` (unaudited)
Impact: one observation could validate every attestation's trigger if the triple were shared (D1)
Open questions:
- Does `validate_trigger` compare the observation's evidence with anything on the subject? - resolved with answer: evidence equality is the verifier's own check (`p6-new-witness-evidence-id-equals-attestation`).

### p6-trigger-sensitivity-composes-into-admission

Type: safety
Reachability: explicit-config-only - the verifier write set's admission (`crates/daemon/src/attestation_verifier/attest.rs:455`) submits `CodeObserved` or `ConfigObserved` with its witness as trigger from the bounded pass (`crates/daemon/src/attestation_verifier/bounded_pass.rs:781`), which runs only while the user-only `verifier.enabled` is on; it defaults to off (`crates/daemon/src/config.rs:371`; corrected by symbol from line 201, which is inside `default_stage1_model`). The other daemon emitter, `observe_code` (`crates/daemon/src/lib.rs#observe_code`), sits inside the module the `test-support` or `direct-host-fixture` feature gates at `crates/daemon/src/lib.rs#kernel_route_fixtures`
Status: active
Exercised: yes - Kernel admission tests admit objects through triggers of a stricter class and through triggers backed by stricter evidence
Guarantee: An object admitted through a validated trigger serves at least as restrictively as the trigger observation and the trigger's backing evidence.
Check: `always` - for every admission with a validated trigger, the served sensitivity of the subject is at least the restrictive fold of the observation's class and its backing evidence's class
Fault/timing angle: none
Required faults and enabling state: F14: a `Sensitive` evidence row behind the trigger observation
Confidence: high - [evidence](evidence/p6-trigger-sensitivity-composes-into-admission.md). Read the class fold in `validate_trigger` (`crates/kernel/src/admission.rs#validate_trigger`) and its use as `candidate_sensitivity` in `record_admission` (`crates/kernel/src/admission.rs#record_admission`) after the call at `crates/kernel/src/admission.rs:1774`
Existing check: `crates/kernel/tests/kernel_admission.rs:4150`, `:6378` (unaudited)
Impact: a witness citing `Sensitive` document evidence hides the attestation on `AutoInject` (K7), which is why D5 keeps the witness's evidence in its payload
Open questions: None.

### p6-validated-witness-under-trusted-classes-promotes

Type: reachability
Reachability: explicit-config-only - the verifier write set's admission (`crates/daemon/src/attestation_verifier/attest.rs:455`) submits `CodeObserved` or `ConfigObserved` with its witness as trigger from the bounded pass (`crates/daemon/src/attestation_verifier/bounded_pass.rs:781`), which runs only while the user-only `verifier.enabled` is on; it defaults to off (`crates/daemon/src/config.rs:371`; corrected by symbol from line 201, which is inside `default_stage1_model`). The other daemon emitter, `observe_code` (`crates/daemon/src/lib.rs#observe_code`), sits inside the module the `test-support` or `direct-host-fixture` feature gates at `crates/daemon/src/lib.rs#kernel_route_fixtures`
Status: active
Exercised: yes - the `observe_code` fixture and the route tests that build a verified decision through the sibling `code_observation` fixture; the verifier write set admits an attestation at `Verified` through its `code_present` witness
Guarantee: A fixture campaign constructs at least one subject under `(TrustedLocalCode, CurrentCode)` that a validated `CodeObserved` trigger promotes to `Verified`, the positive witness the S1 `always` records depend on.
Check: `sometimes` - a coverage floor for fixtures, reworded by refinement R7: at least one committed admission with event `code_observed`, a validated non-null trigger, outcome `admit` or `promote`, effective maturity `verified`, and disposition `active`; a subject's first admission records `admit` (`crates/kernel/src/admission.rs:385`)
Fault/timing angle: none
Required faults and enabling state: a trusted-class subject and a matching `code_present` observation in one envelope
Confidence: high - [evidence](evidence/p6-validated-witness-under-trusted-classes-promotes.md). Read `observe_code` (`crates/daemon/src/lib.rs#observe_code`) and the route test at `crates/daemon/tests/kernel_routes.rs:1878`, whose observation comes from `code_observation` (`:890`), a sibling fixture in the test file (reference correction 3)
Existing check: `crates/daemon/src/lib.rs#observe_code` fixture; `crates/daemon/tests/kernel_routes.rs:1878`, `:5123` through `code_observation` at `:890`; `crates/daemon/tests/attestation_verifier_attest.rs:431` (unaudited)
Impact: without the positive witness the S1 `always` records pass vacuously
Open questions: None.

### p6-object-subject-provenance-passes-trusted-classes

Type: safety
Reachability: default-production - `record_admission` runs `validate_provenance` on every admission
Status: active
Exercised: partial - object-subject admissions under `(TrustedLocalCode, CurrentCode)` in `crates/daemon/tests/kernel_routes.rs:1878`, `:5123`, the `observe_code` fixture (`crates/daemon/src/lib.rs#observe_code`), and the verifier write set (`crates/daemon/tests/attestation_verifier_attest.rs:431`) pass `validate_provenance` with `None` provenance, and the verifier's configuration test (`crates/daemon/tests/attestation_verifier_attest.rs:1092`) passes it under `(TrustedLocalCode, CurrentConfig)`; no test covers the other legal class pairs
Guarantee: `validate_provenance` refuses `TrustedLocalCode` only for `unclassified` provenance, which only staging candidates carry, so an object subject with no provenance passes under trusted classes (N2, OQ6-2).
Check: `always` - for every admission of a subject whose provenance kind is `None`, `validate_provenance` returns `Ok` for every legal class pair
Fault/timing angle: none
Required faults and enabling state: an object subject with no provenance under `(TrustedLocalCode, CurrentCode)`
Confidence: high - [evidence](evidence/p6-object-subject-provenance-passes-trusted-classes.md). Read `validate_provenance` (`crates/kernel/src/admission.rs#validate_provenance`) and its call at `crates/kernel/src/admission.rs:1734`
Existing check: `crates/daemon/tests/kernel_routes.rs:1878`, `:5123`; `crates/daemon/tests/attestation_verifier_attest.rs:431` (unaudited)
Impact: a refusal here would make every attestation admission fail with `AdmissionPolicy`
Open questions: None.

### p6-policy-digest-pins-admission-policy

Type: safety
Reachability: default-production - every admission and every served read evaluate under `POLICY_REVISION`
Status: active
Exercised: yes - the digest tests hash the evaluator and serving source regions
Guarantee: The admission evaluator and the serving fold are pinned by a content digest under `POLICY_REVISION`, so a change to either fails the digest test until the recorded digest is taken again; whether the revision moves is a separate decision, made when a served row or an admission outcome changes.
Check: `always` - `policy_revision_matches_policy_content` and `the_served_fold_is_under_the_serving_digest` pass at every commit, and a newer stored revision fails closed
Fault/timing angle: none
Required faults and enabling state: an edit inside a `policy-digest` region
Confidence: high - [evidence](evidence/p6-policy-digest-pins-admission-policy.md). Read the digest tests at `crates/kernel/src/admission.rs:6913` and `:6861` and `POLICY_REVISION` at `:20`
Existing check: `crates/kernel/src/admission.rs:6913`, `:6861`; `crates/kernel/tests/kernel_admission.rs:3371` (unaudited)
Impact: an unpinned evaluator change could grant a class upgrade, the plan's first stop condition
Open questions: None.

### p6-successor-keeps-identity-and-advances-revision

Type: safety
Reachability: default-production - plugin `kernel.commit` replacements and memory capture call `supersede_decision`
Status: active
Exercised: yes - Kernel slice tests correct and replace across domains and without a revision bump
Guarantee: A successor keeps its predecessor's `domain_id`, `source_kind`, and `source_id` and has a larger `source_revision`; a mismatch is `InvalidInput` and an unbumped revision is `Conflict`, once the replacement passes the commit's field checks, its bounds among them (`InvalidInput`), and the route's admission policy (`AdmissionPolicy`); the `kernel.commit` route checks the revision before it calls the Kernel.
Check: `always` - for every successor row, its domain and source pair equal the predecessor's and its revision is greater
Fault/timing angle: none
Required faults and enabling state: a replacement under another domain or source; a replacement at the same revision
Confidence: high - [evidence](evidence/p6-successor-keeps-identity-and-advances-revision.md). Read `validate_successor` (`crates/kernel/src/slice/write.rs:1290`)
Existing check: `crates/kernel/tests/kernel_slice.rs:1179`; the unbumped case inside `crates/kernel/tests/kernel_slice.rs:607` at `:704` to `:712` (unaudited)
Impact: succession is unavailable across parties, so the verifier writes a sibling (K8)
Open questions: None.

### p6-replaced-decision-is-invalidated-and-unserved

Type: safety
Reachability: default-production - plugin `kernel.commit` replacements and memory capture call `supersede_decision`
Status: active
Exercised: partial - `crates/kernel/tests/kernel_slice.rs:1272` exercises decision replacement, folding, and registry liveness; `crates/kernel/tests/kernel_admission.rs:393` exercises admission-history retention for a replaced domain; no cited test reads a replaced decision's admission history
Guarantee: A replaced decision is invalidated at the replacement's commit and no longer served, while its admission history stays readable.
Check: `always` - after a committed replacement the predecessor's registry row is invalidated and no serving read returns it
Fault/timing angle: none
Required faults and enabling state: a live predecessor replaced, and a merge folded into a survivor
Confidence: high - [evidence](evidence/p6-replaced-decision-is-invalidated-and-unserved.md). Read `supersede_decision` (`crates/kernel/src/admission.rs#supersede_decision`)
Existing check: `crates/kernel/tests/kernel_slice.rs:1272`; `crates/kernel/tests/kernel_admission.rs:393` (unaudited)
Impact: a served predecessor would show both the model decision and its replacement on automatic surfaces
Open questions: None.

### p6-barred-lineage-refuses-supersession

Type: safety
Reachability: default-production - plugin `kernel.commit` replacements and memory capture call `supersede_decision`
Status: active
Exercised: yes - a slice test supersedes a quarantined predecessor
Guarantee: A lineage whose latest admission disposition is `Quarantined`, `Rejected`, or `Contradicted` cannot be corrected, replaced, or used as a fold survivor.
Check: `always` - every committed supersession names a predecessor and survivor whose latest disposition is outside the barred set
Fault/timing angle: none
Required faults and enabling state: a quarantined predecessor; a barred survivor
Confidence: high - [evidence](evidence/p6-barred-lineage-refuses-supersession.md). Read `refuse_barred_lineage` (`crates/kernel/src/admission.rs#refuse_barred_lineage`)
Existing check: `crates/kernel/tests/kernel_slice.rs:1363` (unaudited)
Impact: it bounds which model decisions a later supersession can touch
Open questions: None.

### p6-mark-stale-withdraws-support-and-is-terminal-in-place

Type: safety
Reachability: default-production - plugin routes submit `MarkStale` with the shipped configuration
Status: active
Exercised: yes - admission unit and route tests apply `MarkStale` and read the disposition; the verifier's stale path applies it under the model decision's stored classes, and its applicability step applies it under an attestation's stored `(TrustedLocalCode, CurrentCode)` classes, after which the next pass leaves the `Stale` attestation unwritten
Guarantee: `MarkStale` sets disposition `Stale` in place with outcome `Deny`; a later event that names no disposition keeps `Stale`. After `MarkStale`, a validated `CodeObserved` returns `Outcome::Promote` when the subject's automatic ceiling admits `Verified` or approval is valid, and `Outcome::Deny` otherwise, while the disposition stays `Stale`; `Outcome` alone is never the oracle.
Check: `always` - after a committed `MarkStale`, every later admission of the subject that names no disposition leaves the disposition `stale`; clause added by refinement R2
Fault/timing angle: a witness event after `MarkStale` in the same or a later envelope
Required faults and enabling state: `MarkStale` followed by a validated `CodeObserved` on the same subject
Confidence: medium - [evidence](evidence/p6-mark-stale-withdraws-support-and-is-terminal-in-place.md). Read `event_effect` (`crates/kernel/src/admission.rs#event_effect`): `MarkStale` maps to `(current, Some(Stale), Deny)` and `CodeObserved` to `(Verified, None, Promote)`, and a `None` disposition keeps the prior one. The effective-maturity and visibility halves of R2 are not traced here
Existing check: `crates/kernel/src/admission.rs:6398`; `crates/kernel/tests/kernel_admission.rs:1047`, `:2735`; `crates/daemon/tests/kernel_routes.rs:4421`; `crates/daemon/tests/attestation_verifier_attest.rs:597`; `crates/daemon/tests/attestation_verifier_bounded_pass.rs:1633` (unaudited)
Impact: a writer that reads `Promote` as success after `MarkStale` would count a stale row as verified
Open questions:
- After `MarkStale`, does a validated `CodeObserved` leave effective maturity and visibility unchanged? - unresolved, needs a Kernel test that applies `MarkStale` then a validated `CodeObserved` and reads effective maturity and visibility.

### p6-object-applicability-payload-fails-closed

Type: safety
Reachability: test-only - the applicability engine has no production caller; no production code builds an `ApplicabilityCandidate`
Status: active
Exercised: yes - engine tests construct unreadable, oversized, unknown-kind, and unknown-field payloads
Guarantee: An applicability payload that cannot be read, exceeds its bound, or carries an unknown field is `Uncertain`, never `Current`; an unknown check kind degrades that check only.
Check: `always` - every candidate whose payload is unreadable, oversized, or carries an unknown field reports `Uncertain`
Fault/timing angle: none
Required faults and enabling state: corrupt, oversized, and unknown-field payloads; an unknown check kind
Confidence: high - [evidence](evidence/p6-object-applicability-payload-fails-closed.md). Read the cited engine tests at the branch tip
Existing check: `crates/kernel/tests/kernel_applicability_engine.rs:626`, `:703`, `:1832`, `:2703` (unaudited)
Impact: a payload-schema change for OQ6-4 alternative 1 must keep this property
Open questions: None.

### p6-failed-cheap-check-is-stale-and-handed-to-repair

Type: safety
Reachability: test-only - the applicability engine has no production caller; no production code builds an `ApplicabilityCandidate`
Status: active
Exercised: yes - engine and read-repair tests fail a cheap check and read the repair commit
Guarantee: A failed `FileExists` or `ConfigKey` check reports `Stale`, and read repair appends the observation, the event, and the job in one commit.
Check: `always` - every failed cheap check yields `Stale` and a repair commit holding all three rows
Fault/timing angle: none
Required faults and enabling state: a missing file; a missing config key
Confidence: high - [evidence](evidence/p6-failed-cheap-check-is-stale-and-handed-to-repair.md). Read the `FileExists` arm at `crates/kernel/src/applicability/checks.rs:285` and the `ConfigKey` arm at `:296` (reference correction 2: the specification's arm ranges were two lines off)
Existing check: `crates/kernel/tests/kernel_applicability_engine.rs:283`; `crates/kernel/tests/kernel_read_repair.rs:141` (unaudited)
Impact: a failed check that did not stale its decision would leave a moved file's finding served
Open questions:
- Does attestation staleness use this path? - resolved with answer: no; OQ6-4 chose the push model ([#1174](https://github.com/ahrav/eidnara/issues/1174)), whose applicability step writes `MarkStale` from a descriptor comparison (`p6-new-attestation-stale-on-byte-change`); a digest check kind in this engine is a handoff to #657.

### p6-blob-read-is-header-gated-before-decode

Type: safety
Reachability: test-only - `read_selection` has no production caller; `GitReconciler` is constructed only by tests
Status: active
Exercised: partial - the git-source tests refuse oversized headers and an oversized delta base for commits; no test observes that no object was decoded before the header pass ended
Guarantee: `read_selection` judges every selected object's header against the per-object and total bounds before decoding any object, charges the decoded bytes again, and refuses bytes that do not hash to the id.
Check: `always` - for every selection the header pass refused, no `find_object` call ran; for every accepted object, its decoded bytes hash to its id
Fault/timing angle: none
Required faults and enabling state: F4: a header over the bound; a header under the bound with an over-budget delta base; bytes that do not hash to the id
Confidence: high - [evidence](evidence/p6-blob-read-is-header-gated-before-decode.md). Read the header loop at `crates/daemon/src/git_sources.rs:603` and the decode loop at `:617` in `read_selection` (`:551`)
Existing check: none direct; `p2-git-open-is-isolated-and-allocation-bounded` covers the open, and `crates/daemon/tests/git_sources.rs:549`, `:827` cover the refusals (unaudited)
Impact: a decode before the gate would let one object allocate past the bound
Open questions:
- Does the U1 verifier follow the same order? - resolved with answer: covered for the verifier by `p6-new-blob-read-bounded-at-oid`.

### p6-document-descriptor-identity-digest-and-revision

Type: safety
Reachability: explicit-config-only - source capture publishes documents only when `source_capture_enabled` is on, and it defaults to off (`crates/daemon/src/config.rs:368`)
Status: active
Exercised: yes - source-capture and descriptor tests publish, edit, and re-read documents
Guarantee: A `repository_documents` descriptor is identified by `(project_id, repository_id, relative_path)`, carries the sha256 of the document's bytes as `artifact_digest`, and takes the lineage head plus one as its revision; source capture reads at most 256 KiB and publishes at most 64 KiB of text.
Check: `always` - every live document descriptor's digest equals the sha256 of its retained bytes, its revision exceeds every earlier revision of its lineage, and its text is at most `MAX_SOURCE_UNIT_BYTES`; both caps stated by refinement R1
Fault/timing angle: none
Required faults and enabling state: a document edited between passes; a document between 64 KiB and 256 KiB
Confidence: high - [evidence](evidence/p6-document-descriptor-identity-digest-and-revision.md). Read the document step in `crates/daemon/src/source_capture.rs#plan_document` (the unit cap and the digest comparison), `crates/daemon/src/project_docs.rs#MAX_PROJECT_DOC_BYTES`, and `MAX_SOURCE_UNIT_BYTES` (`crates/daemon/src/harness_sources.rs:691`, equal to `MAX_CAPTURE_SOURCE_BYTES` at `crates/memory-store/src/memory_capture.rs:19`)
Existing check: `crates/daemon/src/project_docs.rs#sha256_hex_is_the_kernel_payload_id`; `crates/kernel/tests/kernel_source_descriptors.rs:1180`, `:2007`, and `:3339` for the evidence-keyed read, which applies the page read's row checks to the descriptor it returns; `crates/daemon/src/source_capture_tests.rs#a_configured_document_is_one_lineage_whose_edits_supersede_and_removal_retires` (unaudited)
Impact: the verifier's claim is this descriptor's path, digest, and byte length (D2); a wrong digest would make every verdict meaningless
Open questions: None.

### p6-document-republishes-only-on-digest-change-and-retires-on-missing

Type: safety
Reachability: explicit-config-only - source capture publishes documents only when `source_capture_enabled` is on, and it defaults to off (`crates/daemon/src/config.rs:368`)
Status: active
Exercised: yes - source-capture tests edit, remove, rename, and fail to read documents, and take their paths off the list
Guarantee: Source capture publishes a document only where its lineage has no live capture-owned revision or its digest differs from that revision's, retires the capture's own lineage when the file is missing or a composing pass's list does not hold its path, retires stale lineages of a path first, and retires nothing when a read fails; the maintenance pass retires the capture's own lineages of every project at a path that the list which the user wrote does not hold, each at the revision and in the history that it read, and nothing where the user's file tells no list.
Check: `always` - a publication either has no live capture-owned predecessor or changes that predecessor's digest; retirement of the current repository lineage follows a read that found the file missing or a pass, composing or of the maintenance, whose list does not hold the path, retirement of another repository identity's lineage follows a read that settles the path or such a pass, and an unreadable read retires nothing
Fault/timing angle: a document edited or removed between passes, or its path taken off the list
Required faults and enabling state: an unchanged document; a removed document; a renamed document; an unreadable document; a captured document whose file stays and whose path the list of a newly composed prompt block leaves out, by a shorter list and by an empty one; such a row of an earlier repository identity in a pass whose derivation fails; such rows of several projects, one of a checkout that is gone, in a maintenance pass with the switches off, and a user's file that is absent, unreadable or refused, that names no list, or that holds a key twice or one the schema does not hold; a row that a session ended or replaced, and a store that was restored, between the pass's read and its end; a row that fails the Kernel's checks
Confidence: high - [evidence](evidence/p6-document-republishes-only-on-digest-change-and-retires-on-missing.md). Read the cited tests at the branch tip
Existing check: in `crates/daemon/src/source_capture_tests.rs`, `a_configured_document_is_one_lineage_whose_edits_supersede_and_removal_retires`, `a_missing_document_retires_only_the_captures_own_lineage`, `a_renamed_document_retires_the_old_path_and_publishes_the_new`, `unreadable_documents_are_counted_and_retire_nothing`, `every_stale_lineage_of_a_path_retires_before_the_current_one_publishes` for the end of each stale row, and `a_crash_between_retire_and_publish_leaves_no_live_row_and_the_next_pass_publishes` for one stale row that ends first; `crates/daemon/src/source_capture_tests.rs#a_document_taken_off_the_list_retires_with_its_evidence`, `crates/daemon/src/source_capture_tests.rs#an_emptied_list_retires_every_captured_document` and `crates/daemon/src/source_capture_tests.rs#a_failed_derivation_still_ends_a_document_off_the_list` for a path off the list; `crates/daemon/src/source_capture_tests.rs#a_maintenance_pass_ends_a_document_off_the_list_in_every_project`, `crates/daemon/src/source_capture_tests.rs#only_a_list_that_the_user_wrote_ends_a_document_in_a_maintenance_pass`, `crates/daemon/src/source_capture_tests.rs#a_row_that_ended_since_the_pass_chose_it_is_left`, `crates/daemon/src/source_capture_tests.rs#a_restore_behind_the_choice_of_a_row_leaves_the_restored_history` and `crates/daemon/src/source_capture_tests.rs#a_row_that_fails_its_checks_holds_no_other_copy_back` for the maintenance pass (unaudited)
Impact: a retired descriptor makes a decision unverifiable (`descriptor_retired`)
Open questions: None.

### p6-plugin-source-kind-table-is-closed-and-classes-never-raised

Type: safety
Reachability: default-production - every plugin `kernel.commit` derives its classes here
Status: active
Exercised: yes - route tests declare classes above the derived ones, including `trusted_local_code`, `current_code`, and `current_config` under `assistant`, and submit a decision, an observation, and a `mark_stale` under `source_kind = "verifier"`
Guarantee: A plugin route derives `(source_class, taint_class)` from a closed `source_kind` table (`assistant`, `model`, `memory_classifier`, `user`), refuses every other kind, and lowers but never raises the derived classes.
Check: `always` - `derive_classes(k)` is `None` for every `k` outside the table, including `verifier`, and every committed plugin row's classes are at or below the derived pair
Fault/timing angle: none
Required faults and enabling state: a plugin write naming `verifier` or asserting `trusted_local_code`
Confidence: high - [evidence](evidence/p6-plugin-source-kind-table-is-closed-and-classes-never-raised.md). Read `derive_classes` (`crates/daemon/src/kernel_routes/commit.rs#derive_classes`)
Existing check: `crates/daemon/src/kernel_routes/commit.rs#a_plugin_write_is_capped_at_inference_classes`; `crates/daemon/tests/kernel_routes.rs#a_plugin_route_cannot_declare_a_class_above_the_derived_one`, `crates/daemon/tests/kernel_routes.rs#a_plugin_route_cannot_write_as_the_verifier_or_assert_trusted_local_code` (unaudited)
Impact: a plugin able to write `verifier` rows could certify model output (C6)
Open questions: None.

### p6-plugin-cannot-replace-a-foreign-source-decision

Type: safety
Reachability: default-production - plugin replacements go through `supersede_decision`
Status: active
Exercised: partial - `crates/daemon/tests/principal_records.rs#an_agent_on_a_named_route_rewrites_no_row_of_the_project_but_the_tools` submits one under another `source_kind` from a route that names a principal, which refuses it as `admission_policy` ahead of the Kernel's comparison, with no write; no test reaches that comparison with another `source_kind`
Guarantee: A plugin replacement carries the route's `source_kind`, so replacing a decision of another source kind fails `validate_successor` with `InvalidInput` where no check ahead of it refuses the replacement, as the admission policy does on a route that names a principal for a decision that stands under the project alone and is of another lineage than the memory tool's; a fold compares the stored survivor's; and a direct `Replace` or `Correct` admission event is refused.
Check: `always` - every committed plugin replacement names a predecessor with the route's `source_kind` and `source_id`
Fault/timing angle: none
Required faults and enabling state: a plugin replacement of a `verifier` decision
Confidence: high - [evidence](evidence/p6-plugin-cannot-replace-a-foreign-source-decision.md). Read the plugin replacement at `crates/daemon/src/kernel_routes/commit.rs:1279`, `validate_successor` (`crates/kernel/src/slice/write.rs#validate_successor`), and `refuse_succession_events` (`crates/kernel/src/admission.rs#refuse_succession_events`)
Existing check: none
Impact: an attestation replaced by a plugin would change party; retirement and `MarkStale` remain open to plugins, but for a route that names a principal, where, of the two, an attestation of the project takes the person's own mark alone (OQ6-15, gap G4, recorded on `p6-new-party-distinct-and-self-refusal`)
Open questions: None.

### p6-derived-reinjection-parents-live-at-write-and-existed-at-read

Type: safety
Reachability: explicit-config-only - the one production caller of `record_claim_causality` is the verifier write set (`crates/daemon/src/attestation_verifier/attest.rs:474`), which submits `DerivedReinjection` from the bounded pass (`crates/daemon/src/attestation_verifier/bounded_pass.rs:781`) only while `verifier.enabled` is on (`crates/daemon/src/config.rs:371`)
Status: active
Exercised: yes - claim-causality tests record derived reinjections over live and mismatched parents, and retire a parent after the write to show the derivation survives (`crates/kernel/tests/kernel_claim_causality.rs:315`); the verifier write set records one naming the model decision at its revision
Guarantee: A `DerivedReinjection` record is written only when every named parent is live at the named revision. A later read requires each parent row to have existed at the requested snapshot with the named revision, so a later retirement or supersession keeps `DerivedReinjection`; a missing historical parent row or a revision mismatch yields `Unknown(ParentUnavailable)` (`parents_existed`, `crates/kernel/src/claim_causality.rs:719`).
Check: `always` - every committed derived-reinjection record names parents live at its commit, and its detail, operation, and parent list agree with the registry
Fault/timing angle: the parent superseded between selection and commit
Required faults and enabling state: F2: a parent retired or superseded before the write
Confidence: high - [evidence](evidence/p6-derived-reinjection-parents-live-at-write-and-existed-at-read.md). Read `record_claim_causality` (`crates/kernel/src/claim_causality.rs:218`) and `MAX_DERIVATION_PARENTS` (`:38`; reference correction 1: the specification cited `:36`)
Existing check: `crates/kernel/tests/kernel_claim_causality.rs:229`, `:710`; `crates/daemon/tests/attestation_verifier_attest.rs:431` (unaudited)
Impact: the attestation's link to the model decision (D4) depends on it
Open questions: None.

### p6-direct-observation-requires-exact-evidence-digest

Type: safety
Reachability: test-only - the one production caller of `record_claim_causality`, the verifier write set (`crates/daemon/src/attestation_verifier/attest.rs:474`), submits `DerivedReinjection` only, so no production caller submits `DirectObservation`
Status: active
Exercised: yes - claim-causality tests record direct observations over exact, mismatched, and forged evidence
Guarantee: A `DirectObservation` record requires live, exactly retained evidence whose digest matches the recorded one; copied strings and forged records grant nothing.
Check: `always` - every committed direct-observation record names live evidence with the recorded digest
Fault/timing angle: none
Required faults and enabling state: F3: evidence invalidated; a digest that differs
Confidence: high - [evidence](evidence/p6-direct-observation-requires-exact-evidence-digest.md). Read the cited tests at the branch tip
Existing check: `crates/kernel/tests/kernel_claim_causality.rs:42`, `:364` (unaudited)
Impact: explains why D4 chooses `DerivedReinjection` (OQ6-12)
Open questions: None.

### p6-document-evidence-cited-by-fk-serves-no-wider-than-explicit-search

Type: safety
Reachability: explicit-config-only - document evidence exists only when source capture is on, and it defaults to off (`crates/daemon/src/config.rs:368`)
Status: active
Exercised: partial - the row-level fold is exercised by slice tests, the publisher's class by a source-capture test, and a model decision citing document evidence by its row serves `Sensitive` in a verifier test; no test promotes through a trigger citing document evidence
Guarantee: Every `repository_documents` evidence row is stored at least `Sensitive`, and a decision or observation citing it by foreign key, or an admission whose validated trigger cites it, serves at least `Sensitive`, hidden on `AutoInject` and `AutoSearch`.
Check: `always` - every row citing document evidence through `evidence_id`, and every subject promoted through a trigger citing it, has `AutoInject` and `AutoSearch` visibility `Hidden`
Fault/timing angle: none
Required faults and enabling state: F14: document evidence cited through the row FK, the observation FK, or the admission event
Confidence: high - [evidence](evidence/p6-document-evidence-cited-by-fk-serves-no-wider-than-explicit-search.md). Read the publisher's class in `crates/daemon/src/source_capture.rs#publish`, the trigger fold in `validate_trigger` (`crates/kernel/src/admission.rs#validate_trigger`), and `surface_visibility` (`crates/kernel/src/admission.rs#surface_visibility`)
Existing check: `crates/daemon/src/source_capture_tests.rs#a_configured_document_is_one_lineage_whose_edits_supersede_and_removal_retires`; `crates/kernel/tests/kernel_slice.rs:1630`, `:1703`; `crates/daemon/tests/attestation_verifier_attest.rs:572`; none for the trigger fold (unaudited)
Impact: an attestation citing the evidence by FK would be `Verified` and never auto-injected (K7); D5 places the citation on a decision event
Open questions: None.

### p6-artifact-deletion-invalidates-cited-evidence-without-the-citation-guard

Type: safety
Reachability: test-only - `delete_artifact` has no production caller in the daemon; its callers are tests and the eval-runner example (`crates/daemon/examples/eval_runner/fault.rs:817`), which corrects the specification's `default-production` label
Status: active
Exercised: partial - `crates/kernel/tests/kernel_slice.rs:2424` deletes cited artifact evidence and asserts the evidence is invalidated while its citing decision stays live; no test follows the deletion with a witness admission
Guarantee: `retire_evidence` refuses a cited evidence row with `Conflict`, while `delete_artifact` invalidates every live evidence row of a digest with no citation predicate, so a trigger backed by that evidence then fails validation.
Check: `always` - after `delete_artifact` on a digest a live decision cites, the evidence row is invalidated while the citing decision stays live; recorded as present behavior
Fault/timing angle: a deletion between the verifier's read and its commit
Required faults and enabling state: F3: `delete_artifact` on a cited digest
Confidence: high - [evidence](evidence/p6-artifact-deletion-invalidates-cited-evidence-without-the-citation-guard.md). Read the citation check in `retire_evidence` (`crates/kernel/src/slice/write.rs:598`, `Conflict` at `:620`) and the `UPDATE evidence_meta` in `delete_artifact` (`crates/kernel/src/cas/deletion.rs:242`, update at `:409`)
Existing check: `crates/kernel/tests/kernel_slice.rs:2424` (unaudited)
Impact: the pin on cited evidence holds for the expiry sweep only; an attestation's witness can lose its backing evidence (gap G2)
Open questions:
- Should `delete_artifact` honor the citation guard? (needs human input)

### p6-kernel-checkout-open-has-no-allocation-limit-and-honors-replacements

Type: safety
Reachability: test-only - this label covers the Kernel opener and the verifier clauses: the applicability engine has no production caller, no production code builds an `ApplicabilityCandidate`, and `read_selection` has no production caller; `attestation_verifier::verify` runs from the bounded pass (`crates/daemon/src/attestation_verifier/bounded_pass.rs:748-749`) only while `verifier.enabled` is on. The shared daemon opener is default-production through `memory_capture::head::observe_head` (`crates/daemon/src/memory_capture/head.rs:32`), called after native capture output parses (`crates/daemon/src/memory_capture/native.rs:1466`), as `p2-git-open-is-isolated-and-allocation-bounded` records
Status: active
Exercised: partial - the daemon opener's allocation limit is exercised by delta-base tests; no test reads a delta base or a replacement ref through the Kernel opener
Guarantee: The Kernel checkout open is `Options::isolated()` with command configuration stripped, no `gitoxide.objects.allocLimit`, and replacement refs left to the repository's configuration; under gix 0.87.1 `refs/replace` loads only when the repository sets `core.useReplaceRefs = false`, so an entry alone substitutes nothing. `git_sources::open` and `git_sources::open_with_slots` install the limit after the repository's configuration and ignore replacements.
Check: `always` - the verifier opens repositories only through `git_sources::open_with_slots` and, after a store lookup exhausts the index slots, `git_sources::open`; it reads its own packs and loose objects under the same limit; and a delta-packed blob whose base exceeds the limit is refused before allocation
Fault/timing angle: none
Required faults and enabling state: F4: an over-budget delta base; a `refs/replace` entry with `core.useReplaceRefs = false`
Confidence: high - [evidence](evidence/p6-kernel-checkout-open-has-no-allocation-limit-and-honors-replacements.md). Read `open_isolated` (`crates/kernel/src/applicability/checkout.rs:639`) and `isolated_options` and `open_with_slots` (`crates/daemon/src/git_sources.rs:131`, `:148`); no `allocLimit` or `ignore_replacements` appears under `crates/kernel/src`
Existing check: `crates/daemon/tests/git_sources.rs:549`, `:827`, and `crates/daemon/tests/attestation_verifier.rs:594`, `:505`, `:1146`, `:1240` for the daemon opener; none for the Kernel opener (unaudited)
Impact: a verifier on the Kernel opener would inflate a delta chain without a bound and could read a replaced object (C4)
Open questions:
- Which opener does the U1 driver use? - resolved with answer; this resolves the open question the portfolio evaluation tied to G3.

### p6-new-verifiability-pure-function-of-snapshot

Type: safety
Reachability: explicit-config-only - the bounded pass calls `classify` (`crates/daemon/src/attestation_verifier/bounded_pass.rs:710`) only for a project whose user-only `verifier.enabled` is on (`crates/daemon/src/attestation_verifier/bounded_pass.rs:379`); it defaults to off (`crates/daemon/src/config.rs:371`)
Status: active - converted by [#1171](https://github.com/ahrav/eidnara/issues/1171)
Exercised: partial - a fixture store classifies four decisions twice at one commit sequence around a worktree edit, a HEAD move to an orphan commit from which the anchor oid is unreachable, and later Kernel changes that retire a cited descriptor, invalidate an anchor, and delete cited evidence cited at event and at row level, each changing one decision's classification at the tip; a target of another incarnation is refused, and `read_at` refuses it before its closure runs; `classify` under a cancelled budget returns `Deadline` (`crates/daemon/tests/attestation_verifier_classify.rs:862`), and the deadline branch of the shared `AcquireLimit` is exercised through `claim_standing_at_within_budget` (`crates/kernel/tests/kernel_claim_standing.rs:205`); no test runs `classify` under a deadline-bounded budget, and no test starts a restore while a classification holds its reader
Guarantee: The `Class` of a classification that completes is a function of the Kernel snapshot at one commit sequence, the bound roots the caller passes, and the verifier's identity; every read runs at that sequence in one Kernel reader transaction, the result carries it, and the classifier reads no worktree, clock, or network and opens no repository; the budget's deadline and interrupt decide only whether the reads complete.
Check: `always` - two classifications of one decision at one `CommitReadTarget` with equal bound roots that both complete are equal, the result carries that target, and a store that is not the target's incarnation under the transaction's reader guard or after the transaction is refused with `IncarnationMismatch`
Fault/timing angle: a worktree edit, a HEAD move, or a Kernel commit between two classifications at one sequence; a restore before or after the classification's reader transaction
Required faults and enabling state: F8 at the classification step, and later commits that retire the cited descriptor, invalidate the anchor, and delete the cited evidence, so the tip classifications differ (F3)
Confidence: high - [evidence](evidence/p6-new-verifiability-pure-function-of-snapshot.md). Read `classify` (`crates/daemon/src/attestation_verifier/classify.rs:295`), which runs `class_of` (`:316`) in one `read_at` transaction (`:302`) and compares the incarnation again after it at `:308-309`; `class_of` reads `decision_standing` (`:321`), which carries the row-level evidence's liveness, `served_facts` (`:340`, `crates/kernel/src/claim_facts.rs#served_facts`), whose absent row is `NotInput`, `anchor_condition` (`:352-353`), the linked evidence in `citations` (`:410-411`), and `source_descriptors_citing_evidence` (`:373`) through the transaction's `SnapshotRead`, each at `target.through_commit`; `read_at` compares the incarnation under its reader guard at `crates/kernel/src/snapshot_read.rs:44`; `read_as_of` polls the budget's `AcquireLimit` before the first read (`crates/kernel/src/snapshot_read.rs:58`), and `AcquireLimit::should_stop` (`crates/kernel/src/open.rs#should_stop`) reads `Instant::now()` when the limit carries a deadline, so the budget decides whether the reads complete; the evidence file lists every poll site
Existing check: `crates/daemon/tests/attestation_verifier_classify.rs:950`, `:872`, `:805`, `:713`; `crates/kernel/tests/kernel_snapshot_read.rs:276`, `:198`, `:143` (unaudited)
Impact: a classification that read HEAD or the clock would change between a pass's selection and its write set, so the write set's recheck at the classification's target would compare against another snapshot
Open questions:
- Is a restore between two of the classifier's reads detected? - resolved with answer: yes; every read runs in one `read_at` transaction, which compares the incarnation under its reader guard before the first read, and a restore holds every reader guard, so none lands between two reads; `classify` compares the incarnation again after the transaction, so a refusal raised before the guarded comparison still reports a completed restore. `a_target_of_another_incarnation_is_refused` and `read_at_refuses_before_and_after_its_closure_runs` check the refusal.

### p6-new-verifier-input-anchor-and-document-citation

Type: safety
Reachability: explicit-config-only - the bounded pass calls `classify` (`crates/daemon/src/attestation_verifier/bounded_pass.rs:710`) only for a project whose user-only `verifier.enabled` is on (`crates/daemon/src/attestation_verifier/bounded_pass.rs:379`); it defaults to off (`crates/daemon/src/config.rs:371`)
Status: active - converted by [#1171](https://github.com/ahrav/eidnara/issues/1171)
Exercised: yes - a fixture store in the memory-capture shape constructs every reason, a verifiable decision citing a `messages` and a `repository_documents` descriptor, and decisions outside the input set
Guarantee: A decision is verifier input only when live, `Active`, with a live `reachable_from` anchor and a row- or event-level citation resolving to a live `repository_documents` descriptor with a digest; otherwise it carries exactly one reason from {`no_anchor`, `anchor_not_git`, `no_citation`, `citation_not_document`, `evidence_retired`, `descriptor_retired`, `digest_missing`, `self_source`}, or, when not live or not `Active` or when the serving view serves no row for it, no reason. A classification that returns an error, `InvalidDocumentPath` or a Kernel refusal, carries no class and counts under no reason. The resolved claim carries the descriptor's path and digest, the evidence row's byte length, and the anchor's oid, and no range, and binds the first bound root whose repository identity equals the descriptor's, or `repository_unbound` when none does.
Check: `always` - `verifiable XOR exactly one reason` for every live `Active` decision whose classification succeeds; a decision citing only `messages` evidence is never verifiable; a verifiable claim's root is the first bound root with the descriptor's repository identity, else `repository_unbound`
Fault/timing angle: an anchor, evidence row, or descriptor invalidated before the classification's sequence (F3)
Required faults and enabling state: a `messages`-only citation, no anchor, an `Exact`, a `ReachableBetween`, and a non-git anchor, a deleted evidence artifact, a retired descriptor, a descriptor without a digest, no citation, two reasons on one decision in citation order, a path outside the document path rule cited before a valid document, a row-level document citation, a deleted row-level citation, and event citations at the cap, one past the cap, and one past the cap with the row's own evidence among them
Confidence: high - [evidence](evidence/p6-new-verifier-input-anchor-and-document-citation.md). Read `class_of` (`crates/daemon/src/attestation_verifier/classify.rs:316`): the `Active` filter at `:331`, then the self-source check at `:337`, the served-row read at `:340-342`, the anchor match after `:352-353`, the citation list from `citations` (`:410-411`), which reads the row-level `evidence_id` first and then at most `MAX_EVENT_CITATIONS` (`:54`, 32) event-level citations, the one descriptor statement over the cited rows (`:373`), and the loop through `resolve` (`:453`), which returns at the first live document descriptor with a digest and a path inside the document path rule, otherwise `InvalidDocumentPath` when a cited live document descriptor with a digest has a path outside the rule, and otherwise the first cited row's reason; and the Kernel reads `source_descriptor_citing_evidence` (`crates/kernel/src/source_descriptor.rs:1230`), whose statement `SnapshotRead::source_descriptors_citing_evidence` (`:1300`) runs, and `anchor_condition_as_of` (`crates/kernel/src/anchor_write.rs:469`), whose read `SnapshotRead::anchor_condition` (`:488`) runs
Existing check: `crates/daemon/tests/attestation_verifier_classify.rs:355`, `:572`, `:667`, `:747`, `:805`, `:872`, `:1080`; `crates/kernel/tests/kernel_source_descriptors.rs:3339`, `:3533`; `crates/kernel/tests/kernel_anchor_write.rs:869`; `crates/daemon/tests/attestation_verifier_classify.rs:1165`, `:1217`; `crates/kernel/tests/kernel_snapshot_read.rs:198`, `:143` (unaudited)
Impact: falsifier: a `messages`-citing decision classified verifiable
Open questions:
- Is `ReachableBetween.start_oid` a legal input? - resolved with answer: no; the #1171 ticket records OQ6-10 as decided, `ReachableBetween` is `anchor_not_git` because no producer emits it.
- Which reason names a decision whose cited document descriptor was superseded by a revision citing other evidence? - resolved with answer: `descriptor_retired`; the evidence-keyed read finds descriptors of the class that cited the evidence, none live at the sequence. The reason covers a cited revision that is no longer live, including one whose lineage has a newer live revision, because C8 requires a live descriptor citing the cited evidence.
- Should `descriptor_retired` stay the reason when a newer revision of the cited lineage is live, given the ticket defines it as "a document lineage with no live revision"? This includes a revert: the new revision has the cited digest but a new evidence id, because the evidence id hashes the occurrence and its revision, so the evidence-keyed read does not reach it. (needs human input)
- Which citations does the classification inspect? - resolved with answer: the row-level `evidence_id` and at most `MAX_EVENT_CITATIONS` event-level citations drawn from the newest `LINKED_EVENT_WINDOW` × (`MAX_EVENT_CITATIONS` + 1) decision events; a decision whose only document citation lies past either bound classifies `no_citation` or `citation_not_document`, and the reasons name the inspected citations.
- Which descriptor resolves when several live document descriptors cite one evidence row? - resolved with answer: the first in object id order; equal texts share one evidence row, so the digest and byte length agree.
- Which bound roots does the pass map a repository identity to? - resolved with answer: a document's path is relative to the root of the project that captured it, so the pass binds a root's derived identity only when the root is its repository's top level, together with the project digest that source capture publishes before the repository has a derivable identity, or the project digest alone when the repository has no derivable identity (`crates/daemon/src/attestation_verifier/bounded_pass.rs:485`); a root nested inside a repository binds no identity, and its documents' decisions resolve to `repository_unbound`, K-bounded, rather than to a tree path the document does not name. A project's decisions resolve only against the project's own bound roots, at the first root in bound-root order whose identity the document names, because publication derives the identity from the publishing project's root; a document whose repository is bound only under another project classifies `repository_unbound` there, K-bounded. The pass derives a project's root identities when the project's turn comes (`:436`). A root whose identity is the project digest alone, because its repository had no commit when the pass derived it, is derived again on the pass after one of the project's decisions classifies `repository_unbound` (`:465`), so a publication under the `git:` identity of the repository's later first commit binds within the decision's K attempts. A derivation the pass deadline cuts short passes over the project for that pass, so no decision of it is counted or attempted; a root whose repository is unreadable, or whose walk spends its own share, binds no repository for that pass and is derived again next pass, while the project's other roots proceed and the decisions under it classify `repository_unbound`, K-bounded.

### p6-new-attestation-identity-unique-per-decision-oid

Type: safety
Reachability: explicit-config-only - the bounded pass calls `attest` (`crates/daemon/src/attestation_verifier/bounded_pass.rs:781`) only for a project whose user-only `verifier.enabled` is on (`crates/daemon/src/attestation_verifier/bounded_pass.rs:379`); it defaults to off (`crates/daemon/src/config.rs:371`)
Status: active - converted by [#1172](https://github.com/ahrav/eidnara/issues/1172)
Exercised: yes - a fixture store commits an attestation, replays its key, conflicts the key under another request digest and the opposite verdict's key for the same decision and oid, admits a second identity's subject through the first identity's witness, which stays below `Verified`, refuses the write set as `refused(conflict)` on every retry when a row already occupies the attestation's object id, and pins the request digest's tagged, length-prefixed layout
Guarantee: Every attestation id, its decision id, its witness observation and object ids, and its `source_id` are fixed hashes of `(model object id, oid)` under the prefixes `verattest:`, `verattestdec:`, `verwitness:`, and `verwitnessobj:`, outside the Kernel's reserved descriptor, causality, and local-file namespaces; `source_kind` is `verifier` and `source_revision` is 1; the operation key is `(verifier, attest:<model object id>:<oid>)`, so at most one attestation exists per pair. The Kernel derives the causality record's ids from the attestation's object id.
Check: `always` - live verifier decisions grouped by `(model object id, oid)` count at most one; a repeat of the key replays its receipt, the key under another request digest is `Conflict`, and a recorded opposite-verdict key for the pair is `Conflict`
Fault/timing angle: a retry after a crash or a replayed pass; a changed claim at the same oid
Required faults and enabling state: F10: the operation key replayed with the same and with a different verdict
Confidence: high - [evidence](evidence/p6-new-attestation-identity-unique-per-decision-oid.md). Read `Identity::of` (`crates/daemon/src/attestation_verifier/attest.rs:66`), `intent` (`:732`), whose request digest is a tagged, length-prefixed sha256 (`REQUEST_DIGEST_FORMAT`, `:786`) over the frozen claim, the compared evidence, the blob, and the verdict, and `run` (`:585`), which refuses a recorded opposite key at `:597` before any write
Existing check: `crates/daemon/tests/attestation_verifier_attest.rs:895`, `:938`, `:1132`, `:2290`, `:2326` (unaudited)
Impact: falsifier: an id containing pass time or randomness, or two live attestations for one pair
Open questions:
- Can a retired attestation's pair be attested again? - resolved with answer: no; the registry keeps the retired ids, and OQ6-7 accepts that re-attesting a pair after retirement is out of scope.

### p6-new-attestation-classes-and-cited-fields

Type: safety
Reachability: explicit-config-only - the bounded pass calls `attest` (`crates/daemon/src/attestation_verifier/bounded_pass.rs:781`) only for a project whose user-only `verifier.enabled` is on (`crates/daemon/src/attestation_verifier/bounded_pass.rs:379`); it defaults to off (`crates/daemon/src/config.rs:371`)
Status: active - converted by [#1172](https://github.com/ahrav/eidnara/issues/1172)
Exercised: partial - a fixture store with an anchored model decision citing a `Sensitive` document descriptor by a decision event, one citing it by its row, one admitted under a `Personal` taint that the Kernel serves `Sensitive` over a `Normal` registry class, and one citing a `config.toml` descriptor commits attestations and reads their rows, admissions, citation events, and served standing; the `config.toml` attestation is admitted `ConfigObserved` under `(TrustedLocalCode, CurrentConfig)` on a `config_present` witness; a model decision with a scope and a `SECURITY` decision kind commits an attestation whose decision kind, scope, and summary equal the model decision's row; a write set handed to `WriteSet::commit` with another decision kind, summary, rationale, witness summary or classification, or citation summary passes `WriteSet::check` and is `invalid_write_set` with nothing written; the committed rationale names the producer, the model object, the oid, the path, and the digest, and the committed detail names the descriptor's lineage and revision
Guarantee: The attestation's classes are exactly `(TrustedLocalCode, CurrentCode|CurrentConfig)` by document kind; it carries the model decision's `anchor_id`, scope, domain, and kind and the sensitivity the Kernel serves the model decision at, copies the summary, names the oid and digest in its rationale, carries `evidence_id: None`, and cites the compared evidence through exactly one decision event of kind `verifier_citation`.
Check: `always` - `anchor_id` equals the model decision's, the one citation event's evidence equals the resolved and compared evidence, the decision row and the witness admission cite no evidence, and the classes are in the allowed pairs
Fault/timing angle: none
Required faults and enabling state: F14: the compared evidence is `Sensitive`; F15: a prose document classified `CurrentCode`
Confidence: high - [evidence](evidence/p6-new-attestation-classes-and-cited-fields.md). Read `attest_match` (`crates/daemon/src/attestation_verifier/attest.rs:163`), which reads the model decision's row in its envelope, and `WriteSet::from_row` (`:249`), which builds the decision, witness, and citation specs for it and for `WriteSet::new` (`:224`), and the writes at `:452` and `:500`; the admission at `:455` takes the classes from `DocumentKind::taint_class` and its event from `DocumentKind::event_kind` (`crates/daemon/src/attestation_verifier/classify.rs:505`); `WriteSet::check` (`crates/daemon/src/attestation_verifier/attest.rs:343`) requires the model decision's anchor, domain, and served sensitivity before the commit, and `WriteSet::write` rereads the served sensitivity in the envelope (`:445`); `WriteSet::commit` (`:398`) compares a caller's set, timestamps aside, with the set `WriteSet::at_tip` (`:423`) rebuilds from the model decision's row at the committed tip (`:415`), so the decision kind, summary, rationale, and payload text it commits are the ones `attest` derives; `classify` takes it from the Kernel's serving view through `served_facts` (`crates/daemon/src/attestation_verifier/classify.rs:340-342`)
Existing check: `crates/daemon/tests/attestation_verifier_attest.rs:431`, `:572`, `:1092`, `:1410`, `:1445`, `:1859`, `:1938`, `:2255` (unaudited)
Impact: falsifier: no citation event, or a different evidence row, at `Verified`
Open questions:
- Is a configuration document's attestation exercised? - resolved with answer: yes; `a_match_on_a_configuration_document_commits_under_current_config` commits a `config.toml` attestation and reads `(TrustedLocalCode, CurrentConfig)`, `ConfigObserved`, `config_present`, `admit`, `verified`, and `active`.
- Does the attestation follow a later tightening of the model decision's served class? - needs human input: `WriteSet::from_row` copies the served sensitivity at commit (`crates/daemon/src/attestation_verifier/attest.rs:300`), `evidence_id` is `None` on both rows by OQ6-6, and no fold reads the causality parent, so a later admission on the model decision that raises its served class to `Sensitive` leaves the committed attestation at `Normal`; a repeated `attest` for the pair replays the receipt (`intent` names no class) and #1172's OQ6-7 treats an existing attestation as terminal, so the drift is a property of the committed copy rather than of replay. Whether a later pass retires or reclassifies such an attestation is undecided.

### p6-new-attestation-sibling-model-stays-candidate

Type: safety
Reachability: explicit-config-only - the bounded pass calls `attest` (`crates/daemon/src/attestation_verifier/bounded_pass.rs:781`) only for a project whose user-only `verifier.enabled` is on (`crates/daemon/src/attestation_verifier/bounded_pass.rs:379`); it defaults to off (`crates/daemon/src/config.rs:371`)
Status: active - converted by [#1172](https://github.com/ahrav/eidnara/issues/1172)
Exercised: yes - after a match the fixture compares the model decision's registry row and own admission with their values before the write, and reads the attestation's causality class; a superseded, retired, quarantined, or stale model decision, a retired anchor, a retired descriptor, and a deleted evidence row abort the set as `changed`; a superseded or retired model decision aborts a `Mismatch` as `changed`, a classification at a sequence before the model decision's creating commit is `changed` on both verdicts, a classification naming another live anchor of the same oid is `changed` on both verdicts, a classification whose claim names a path, digest, or byte length other than the cited descriptor's, or a descriptor revision other than the live one's, is `changed` on both verdicts, and a classification citing a live document the model decision never cited is `changed` on both verdicts, while a row-level citation older than `MAX_EVENT_CITATIONS + 1` newer event citations still attests and still goes stale; a second model decision classified at the same sequence still commits after the first one's attestation
Guarantee: The attestation is a new lineage linked by a `DerivedReinjection` record naming the model decision at its revision; the model decision stays live at its own maturity and classes, `Candidate` for a model-inferred decision, and receives no `Replace`, `Correct`, or promoting event; a model decision superseded, retired, or re-disposed after the classification aborts the set.
Check: `always` - after a match the model decision's registry row and own admission are unchanged, and the attestation is live with a causality record naming `(model object id, model revision)`; after a change to the model decision between the classification and the commit, no verifier row exists
Fault/timing angle: the model decision, its anchor, its descriptor, or its evidence row changed between the classification and the commit; an unrelated attestation committed in that window
Required faults and enabling state: F2, F3
Confidence: high - [evidence](evidence/p6-new-attestation-sibling-model-stays-candidate.md). Read `recheck` (`crates/daemon/src/attestation_verifier/attest.rs:634`), which compares the store's incarnation (`:643`), the model decision's registry row and latest admission, its row's `anchor_id` with the classification's (`:676`), its anchor (`:680`) at the sequence the envelope extends, and its descriptor lineage (`:690`), whose live read requires the cited evidence row live and whose revision, path, digest, and byte length must be the classification's, and the model decision's own citations (`:709`), its row-level citation first and then the newest `MAX_EVENT_CITATIONS` events, which must include the compared evidence, all read in the envelope's transaction, and the causality write at `:474`
Existing check: `crates/daemon/tests/attestation_verifier_attest.rs:431`, `:965`, `:1067`, `:1553`, `:1596`, `:1624`, `:1775`, `:1827`, `:1996`, `:2025`, `:2073`, `:2127`, `:2198`; `crates/kernel/tests/kernel_slice.rs:2726`, `:2771`; `crates/kernel/tests/kernel_anchor_write.rs:971` (unaudited)
Impact: falsifier: a `Replace` on the model decision, or an attestation without causality
Open questions:
- What does the causality read report after the model decision is superseded? - resolved with answer: `DerivedReinjection` naming `(model object id, model revision)` while the attestation keeps `Verified`; `parents_existed` (`crates/kernel/src/claim_causality.rs:719`) checks only that the parent row existed at the requested snapshot with the named revision, and supersession leaves that row and revision in place. OQ6-12 expected `Unknown(ParentUnavailable)`, which the Kernel reports only for a missing historical parent row or a revision mismatch; no test reads it.
- Does the verifier require `Candidate` maturity before it attests? - resolved with answer: no; `classify` admits a live decision whose latest own admission is `Active` (`crates/daemon/src/attestation_verifier/classify.rs:331-333`) at any maturity, and the fixture's check is that the model decision's registry row and own admission are unchanged after the match, so a decision already above `Candidate` keeps that maturity. The guarantee names the maturity the verifier's model-inferred input carries, and the invariant under test is that the verifier changes none.

### p6-new-attestation-verified-only-via-witness

Type: safety
Reachability: explicit-config-only - the bounded pass calls `attest` (`crates/daemon/src/attestation_verifier/bounded_pass.rs:781`) only for a project whose user-only `verifier.enabled` is on (`crates/daemon/src/attestation_verifier/bounded_pass.rs:379`); it defaults to off (`crates/daemon/src/config.rs:371`)
Status: active - converted by [#1172](https://github.com/ahrav/eidnara/issues/1172)
Exercised: yes - a committed attestation's own admission is a `CodeObserved` event whose trigger is its witness; a witness whose kind a storage fault rewrites at insert leaves the admission below `Verified` and the set aborts; a second identity's subject admitted through the first identity's witness stays at `Candidate`
Guarantee: An attestation reaches `Verified` only through a `CodeObserved` or `ConfigObserved` event validated against an observation with the attestation's source triple; no model-class decision changes maturity through the verifier.
Check: `always` - every `Verified` attestation has a witness admission row with a non-null trigger naming its own witness, and model maturities are unchanged across a write set
Fault/timing angle: none
Required faults and enabling state: F1: a trigger of another kind; a trigger carrying another attestation's source triple
Confidence: high - [evidence](evidence/p6-new-attestation-verified-only-via-witness.md). Read the admission request at `crates/daemon/src/attestation_verifier/attest.rs:455`, the attestation's initial and only promoting admission (the applicability step can later add one `MarkStale` through `record_stale`), whose trigger is the witness inserted at `:453`; the Kernel's trigger lookup compares the source triple (`crates/kernel/src/admission.rs:2875`)
Existing check: `crates/daemon/tests/attestation_verifier_attest.rs:431`, `:854`, `:1132` (unaudited)
Impact: falsifier: `Verified` from insert alone
Open questions: None.

### p6-new-witness-evidence-id-equals-attestation

Type: safety
Reachability: explicit-config-only - the bounded pass calls `attest` (`crates/daemon/src/attestation_verifier/bounded_pass.rs:781`) only for a project whose user-only `verifier.enabled` is on (`crates/daemon/src/attestation_verifier/bounded_pass.rs:379`); it defaults to off (`crates/daemon/src/config.rs:371`)
Status: active - converted by [#1172](https://github.com/ahrav/eidnara/issues/1172)
Exercised: yes - mutated write sets with a witness at another revision, another source id, a detail naming other evidence, a detail at another `witness_version`, another blob id, a detail naming another commit oid or artifact digest, a citation naming other evidence, the other witness kind, another sensitivity or domain on either row, no anchor, an attestation object, decision, or source id or a witness observation or object id other than the pair's `Identity`, and a row-level `evidence_id` on either row are each refused before the commit with nothing written; a `Match` or `Mismatch` without a blob id is `invalid_write_set`
Guarantee: Before the write, the observation detail's evidence id, the citation event's evidence id, and the compared evidence row are equal, the detail is at `WITNESS_DETAIL_VERSION` and names the write set's blob id and the claim's commit oid, digest, path, descriptor, lineage, and descriptor revision, the citation is a `verifier_citation` event, the observation's source triple equals the attestation's under `verifier` at revision 1, every id is the `Identity` of the model decision and the claim's oid, both rows carry the model decision's domain and served sensitivity and one scope and the attestation its anchor, the observation kind matches the document kind, and neither row cites evidence by its own `evidence_id`.
Check: `always` - `WriteSet::check` holds for every write set `attest` or `WriteSet::commit` writes, and a write set that fails it returns `invalid_write_set` before any write
Fault/timing angle: none
Required faults and enabling state: F1, F3: a detail or citation naming another live evidence row
Confidence: high - [evidence](evidence/p6-new-witness-evidence-id-equals-attestation.md). Read `WriteSet::check` (`crates/daemon/src/attestation_verifier/attest.rs:343`), called in the `attest_match` envelope before any write (`:180`) and first in `WriteSet::commit` (`:398`), and `recheck` (`:634`), which also requires the cited descriptor to still cite the compared evidence
Existing check: `crates/daemon/tests/attestation_verifier_attest.rs:749`, `:685`, `:1480` (unaudited)
Impact: falsifier: a `Verified` attestation citing E whose witness detail names E'
Open questions: None.

### p6-new-witness-degradation-never-silent

Type: safety
Reachability: explicit-config-only - the bounded pass calls `attest` (`crates/daemon/src/attestation_verifier/bounded_pass.rs:781`) only for a project whose user-only `verifier.enabled` is on (`crates/daemon/src/attestation_verifier/bounded_pass.rs:379`); it defaults to off (`crates/daemon/src/config.rs:371`)
Status: active - converted by [#1172](https://github.com/ahrav/eidnara/issues/1172)
Exercised: yes - a storage fault rewrites the witness's observation kind as the Kernel inserts it, so its trigger fails validation and the admission returns below `Verified`; the envelope rolls back, the call returns `witness_degraded`, and no verifier row exists; the committed path's admission is `admit` at `verified` and `active`
Guarantee: The envelope aborts unless the returned admission has effective maturity `Verified` and disposition `Active`; the first admission of a subject yields `Outcome::Admit`, so the outcome is not the oracle, and a degraded (`Other`) event never commits and returns `witness_degraded`.
Check: `always` - a committed attestation's own admission has effective maturity `verified` and disposition `active`, and every other returned admission rolls the envelope back with `witness_degraded`; oracle amended by the write-set ticket
Fault/timing angle: the witness changed between its insert and the admission in one envelope
Required faults and enabling state: F1: a witness whose trigger fails validation inside the envelope
Confidence: high - [evidence](evidence/p6-new-witness-degradation-never-silent.md). Read the assertion at `crates/daemon/src/attestation_verifier/attest.rs:468` after the admission at `:455`, whose failure stops the envelope through `run` (`:585`)
Existing check: `crates/daemon/tests/attestation_verifier_attest.rs:854`, `:431` (unaudited)
Impact: falsifier: a committed attestation at `Candidate`
Open questions:
- Should repeated degradation stop the task? - resolved with answer: no; OQ6-11 as the owner confirmed it in #1173: the pass retries a degraded witness at most K = 3 passes, then counts `witness_degraded_skipped`, and the task continues (`crates/daemon/src/attestation_verifier/bounded_pass.rs:786`).

### p6-new-attestation-write-set-one-outcome

Type: safety
Reachability: explicit-config-only - the bounded pass calls `attest` (`crates/daemon/src/attestation_verifier/bounded_pass.rs:781`) only for a project whose user-only `verifier.enabled` is on (`crates/daemon/src/attestation_verifier/bounded_pass.rs:379`); it defaults to off (`crates/daemon/src/config.rs:371`)
Status: active - converted by [#1172](https://github.com/ahrav/eidnara/issues/1172)
Exercised: partial - a storage fault refuses the citation event, the last write after the witness admission and the causality record, and the fixture finds no attestation, observation, causality, citation, or admission row and the model decision unchanged; after a commit, a clean close, and a fresh open every companion row exists and the key replays its receipt at the same commit; a write set built at a sequence before the model decision existed, and a classification whose target precedes the model decision's creating commit, are `changed`; no test terminates the process after the commit
Guarantee: Attestation, causality record, citation event, witness observation, witness admission, and receipt commit in one transaction or none, and each call returns one `Outcome`.
Check: `always` - a live attestation always has all five companions and its receipt, before and after a reopen
Fault/timing angle: a fault after the admission inside the envelope; a restart after the commit
Required faults and enabling state: F11: a fault-injected rollback after the admission, constructed; a process termination after the commit followed by a fresh open, not yet constructed (a clean close and fresh open shows durability across an open only)
Confidence: high - [evidence](evidence/p6-new-attestation-write-set-one-outcome.md). Read `WriteSet::write`'s order, insert at `crates/daemon/src/attestation_verifier/attest.rs:452` through the citation at `:500`, all inside one `commit_within_budget` call in `run` (`:585`)
Existing check: `crates/daemon/tests/attestation_verifier_attest.rs:1178`, `:727`, `:1827`, `:1733` (unaudited)
Impact: falsifier: an attestation at `Candidate` with no observation after a crash
Open questions:
- Does the reopen model a crash? - resolved with answer: partly; the test records a fresh open after close. A live store holds its data home's writer lock, so an abandoned store (`std::mem::forget`) makes the second open fail with "held by another writer"; the test closes the store and opens it again, which shows the commit is durable across a fresh open and does not kill the process mid-write.

### p6-new-mismatch-stale-unavailable-silent

Type: safety
Reachability: explicit-config-only - the bounded pass calls `attest` (`crates/daemon/src/attestation_verifier/bounded_pass.rs:781`) only for a project whose user-only `verifier.enabled` is on (`crates/daemon/src/attestation_verifier/bounded_pass.rs:379`); it defaults to off (`crates/daemon/src/config.rs:371`)
Status: active - converted by [#1172](https://github.com/ahrav/eidnara/issues/1172)
Exercised: yes - a fixture whose commit holds other bytes than the cited document drives a `Mismatch` through the write set, and a decision admitted under a `Personal` taint goes stale under that pair; a second run classifies the stale decision outside the input and the old classification replays; a decision already `Stale` at the commit is skipped; a decision quarantined after its classification is `changed` with no `MarkStale`; `Unavailable` verdicts with and without a blob id write nothing
Guarantee: On `Mismatch` exactly one `MarkStale` is written on the model decision under its latest admission's classes, with `evidence_id: None` and a reason naming the oid, the cited sha256 digest, and the git blob id observed at the path, keyed `(verifier, stale:<model object id>:<oid>)`, and nothing else; a decision already `Stale` is skipped before any write; on `Unavailable` no Kernel write occurs.
Check: `always` - after `StaleCommitted` the model decision is `Stale` with one new admission row and no verifier object exists for `(decision, oid)`; `Replayed`, `Conflict`, `Skipped(AlreadyStale)`, and `Changed` add no row; after `Unavailable` the tip is unchanged
Fault/timing angle: the model decision marked `Stale` between the classification and the commit
Required faults and enabling state: a commit holding other bytes at the cited path; `Unavailable` verdicts with and without a blob id: the fixture supplies `RepositoryUnbound`, `PathAbsent` (F6), and `OverBudget` (F4), and no F5 verdict; `attest` treats every `Unavailable` reason alike
Confidence: high - [evidence](evidence/p6-new-mismatch-stale-unavailable-silent.md). Read `attest` (`crates/daemon/src/attestation_verifier/attest.rs:145`), which returns `skipped(unavailable)` for every `Unavailable` verdict before any commit, and `mark_stale` (`:507`), whose `record_stale` (`:540`) skips at `:548` and records the one admission at `:551`
Existing check: `crates/daemon/tests/attestation_verifier_attest.rs:597`, `:660`, `:685`, `:1596`, `:2226` (unaudited)
Impact: falsifier: an attestation on `Mismatch`, or `MarkStale` on `Unavailable`, or a `Mismatch` write set that marks the attestation
Open questions:
- Which two digests does the reason name? - resolved with answer: the cited sha256 and the git blob id at the path, where #1172 AC8 and #1169 D6 say "the oid and both digests"; the driver reports no content digest for a mismatch the header size decides, so the blob id is the observed value the reason carries, recorded as an amendment in the preamble.

### p6-new-party-distinct-and-self-refusal

Type: safety
Reachability: default-production - the plugin-route half: `kernel.commit` refuses `verifier` on every request; the model-client clause covers the code the bounded pass runs while `verifier.enabled` is on; the `self_source` half is test-only, since the pass's page read excludes `verifier` decisions (`crates/kernel/src/slice/read.rs:899`) before any classification
Status: active - the `self_source` half since [#1171](https://github.com/ahrav/eidnara/issues/1171), the plugin-route half and the model-client clause by [#1172](https://github.com/ahrav/eidnara/issues/1172)
Exercised: yes - the plugin route refuses `source_kind = "verifier"` as `invalid_input` for a decision, an observation, and a `mark_stale`, refuses a decision, successor, or observation whose row id is under one of the verifier's id prefixes as `invalid_input`, and refuses `trusted_local_code`, `current_code`, and `current_config` asserted under `assistant` as `class_over_declared`, with no write; a fixture store classifies a committed attestation `self_source` and `attest` returns `skipped(not_verifiable)` with no commit; a source scan of every `.rs` file under `src/attestation_verifier/` and `src/attestation_verifier.rs`, listed at test time, finds no model-client module or network crate, with a positive control
Guarantee: `verifier` is outside the plugin table and no plugin row occupies an id under the verifier's prefixes; every live `Active` `source_kind == "verifier"` decision is classified `self_source`, and every other `verifier` decision is outside the input set, so the write set is never entered for one; the verifier module names no model client.
Check: `always` - `derive_classes("verifier")` is `None` and the route answers `invalid_input`, as it does for a row id under `ID_PREFIXES`; live `Active` attestations are `self_source` on the next pass, and other attestations are `NotInput`; every `crate::` path the verifier sources name is in a closed allowlist of model-free modules
Fault/timing angle: none
Required faults and enabling state: a store holding an attestation; a plugin write under `verifier`
Confidence: high - [evidence](evidence/p6-new-party-distinct-and-self-refusal.md). Read the `self_source` check at `crates/daemon/src/attestation_verifier/classify.rs:337`, after the standing read (`:321`) and its `Active` filter (`:331`) and before the anchor read (`:352-353`); `Operation::names_verifier_ids` (`crates/daemon/src/kernel_routes/commit.rs#names_verifier_ids`), which refuses a row id under `ID_PREFIXES` (`crates/daemon/src/attestation_verifier/attest.rs:776`) before any transaction runs; `derive_classes` (`crates/daemon/src/kernel_routes/commit.rs#derive_classes`) through `resolve_classes` (`crates/daemon/src/kernel_routes/commit.rs#resolve_classes`); `attest` (`crates/daemon/src/attestation_verifier/attest.rs:145`) returns before any commit for a classification that is not verifiable
Existing check: `crates/daemon/tests/attestation_verifier_classify.rs:590`, `:1217`; `crates/daemon/tests/kernel_routes.rs#a_plugin_route_cannot_write_as_the_verifier_or_assert_trusted_local_code`, `crates/daemon/tests/kernel_routes.rs#a_plugin_route_cannot_write_rows_under_the_verifier_id_prefixes`; `crates/daemon/tests/attestation_verifier_attest.rs:431`, `crates/daemon/tests/attestation_verifier_attest.rs:1246` (unaudited)
Impact: falsifier: the verifier attests its own attestation
Open questions:
- Does anything beyond the plugin route reserve `verifier`? - resolved with answer: the closed table is the commit route's alone; `kernel.artifact.ingest.begin` takes a free `source_kind` (`crates/daemon/src/kernel_routes/ingest.rs:144`) for an evidence object, which cannot be a decision or a witness trigger, but refuses `verifier` and the daemon's other reserved kinds as `invalid_input`. A plugin can still `mark_stale` or retire an attestation through `kernel.commit` under its own source kind (OQ6-15), within the limit that the next answer gives.
- Can a plugin act on an attestation? - resolved with answer: yes, gap G4; a plugin's `mark_stale` disposition (`crates/daemon/src/kernel_routes/commit.rs#record_disposition`) and `retire_decision` operation (`crates/daemon/src/kernel_routes/commit.rs:1376`) reach a live attestation in its project scope, so either removes an attestation from `AutoInject`, and neither raises it; from a route that names a principal, the retirement, and a mark that is not the person's own, are refused on one that stands under the project alone ([#2135](https://github.com/ahrav/eidnara/issues/2135), `crates/daemon/tests/principal_records.rs#an_agent_on_a_named_route_changes_no_record_that_the_daemon_wrote_for_the_project`); the exposure is recorded in `docs/memory-reviewer-operations.md` section 9.7 and stays open (needs human input).

### p6-new-flag-off-nothing-runs

Type: safety
Reachability: default-production - the daemon spawns the verifier task for every data home whose store opens (`crates/daemon/src/lib.rs:4678`), and with the shipped configuration its flag is off
Status: active - converted by [#1173](https://github.com/ahrav/eidnara/issues/1173)
Exercised: yes - a pass with the flag off over N + 2 verifiable decisions records no poll and no counter and writes no verifier row, with a positive control that opens the repository N times once the flag is on; a reload to false stops the next pass before any poll; the task runs no pass body while the flag is off; the Rust tier merge and both plugin loaders read the shared fixture, whose project-tier rows never change the effective value and draw one warning each
Guarantee: With `verifier.enabled` false, the default, no pass body runs, no repository opens, and no `verifier` row is written; the flag is read for every bound project at the start of every pass, so a reload to false stops the next pass; a project-tier value is dropped with the user-only warning.
Check: `unreachable` for the pass body, a code location that must not execute while the flag is false; `always(!X)` for the store: `COUNT(object_registry WHERE source_kind='verifier') = 0` in a default store; a project-tier value never changes the effective flag
Fault/timing angle: a reload between two passes
Required faults and enabling state: F12: flag absent, reload true to false, a project-tier flag
Confidence: high - [evidence](evidence/p6-new-flag-off-nothing-runs.md). Read `Verifier::pass` (`crates/daemon/src/attestation_verifier/bounded_pass.rs:351`), whose flag filter (`:379`) precedes every repository identity derivation, Kernel read, and `verify` call; `ConfigKey::VerifierEnabled`, user-only and privileged, and its default (`crates/daemon/src/config.rs:371`)
Existing check: `crates/daemon/tests/attestation_verifier_bounded_pass.rs:442`, `:825`, `:1336`; `crates/daemon/src/config.rs#verifier_parity`, `crates/daemon/src/config.rs#the_pass_reader_follows_the_user_tier_and_drops_a_project_tier_value`, `crates/daemon/src/config.rs#the_pass_reader_reads_the_user_tier_alone`, `crates/daemon/src/config.rs#a_grant_of_the_json_counts_for_nothing_beside_a_jsonc_that_cannot_be_looked_up`; `packages/opencode-plugin/src/config/index.test.ts:2276`; `packages/pi-plugin/src/config/index.test.ts:1479`; `packages/opencode-plugin/src/config/project-security.test.ts:174` (unaudited)
Impact: falsifier: a pass before the flag is read, or a verifier row in a default store
Open questions: None.

### p6-new-pass-bounds-and-accounting

Type: safety
Reachability: explicit-config-only - the pass body runs only for a project whose user-only `verifier.enabled` is on (`crates/daemon/src/attestation_verifier/bounded_pass.rs:379`)
Status: active - converted by [#1173](https://github.com/ahrav/eidnara/issues/1173)
Exercised: yes - N + 2 verifiable 200 KiB decisions take two passes, N then 2, reading N × 200 KiB in the first; 3N `path_absent` decisions in one project leave another project's decision attested in the first pass; a fault-injected rollback after the admission and a key another writer committed first; each test checks the bucket sum at every pass end; N + 1 republished attestations take two passes of the applicability step, N then 1; one `Active` attestation on a full first page and N on the second leave N evaluated in one pass
Guarantee: A pass computes at most N = 8 verdicts, reads at most N × 256 KiB of blob content, and evaluates at most N attestations for applicability from at most N pages per project, polls its deadline before each decision, each applicability page, each object read, and each commit, puts each considered decision in exactly one verdict or unverifiable bucket, and increments effect counters only after the commit returns.
Check: `always` - per project per pass `verdicts <= N`, `bytes_read <= N × 256 KiB`, and applicability evaluations `<= N`; at every pass end `sum(verdict buckets) + sum(unverifiable buckets) == considered` and `attestation_committed <= match`; after a rollback `match = 1`, `attestation_committed = 0`, `commit_refused_<reason> = 1`; after a replayed key `attestation_replayed = 1` with one attestation
Fault/timing angle: a commit refused after the verdict; another writer committing the same key between the skip check and the commit
Required faults and enabling state: F7 between decisions; F10: a replayed key; F11: a fault-injected rollback; F13: more than N candidates and a starving two-project pattern
Confidence: high - [evidence](evidence/p6-new-pass-bounds-and-accounting.md). Read `ProjectRun::decisions` (`crates/daemon/src/attestation_verifier/bounded_pass.rs:545`), whose budget stop is at `:626`, `ProjectRun::decision` (`:691`), which counts a verdict after `verify` (`:748-749`) and polls before the commit (`:778`), and `ProjectRun::outcome` (`:786`), which names the effect counter after `attest` (`:781`) returns
Existing check: `crates/daemon/tests/attestation_verifier_bounded_pass.rs:486`, `:601`, `:553`, `:1001`, `:1030`, `:2698`, `:1915`, `:1969-1969`, `:2228`, `:3137`, `:3307`, `:3572`; `crates/kernel/src/slice/read.rs:974` (unaudited)
Impact: falsifier: a pass looping to exhaustion, double counting, or an effect counted before commit
Open questions:
- `Evaluation::bytes_read` counts blob content only; commit and tree payloads and delta materialization are excluded. Does the #1173 pass budget cover blob content or all decoded-object work? - resolved with answer: blob content, as the ticket's budgets name; commit and tree decoding are bounded by the allocation limit per object, the path cap per claim, and N and the deadline per pass.

### p6-new-cursor-never-skips-unresolved

Type: safety
Reachability: explicit-config-only - the pass body runs only for a project whose user-only `verifier.enabled` is on (`crates/daemon/src/attestation_verifier/bounded_pass.rs:379`)
Status: active - converted by [#1173](https://github.com/ahrav/eidnara/issues/1173)
Exercised: yes - a deadline after k = 3 decisions leaves 3 verdicts and the cursor at the third; a deadline during a blob read leaves the decision unresolved and unwritten until the next pass; a transient head holds the cursor K passes while the decisions behind it resolve once; a fresh verifier over a reopened store writes nothing and counts the attested and `Stale` decisions under the skip buckets; a drained project records the sequence just past its target as its floor, and verifies the decisions committed at the floor's sequence, behind another project's, and during the project's own pass after its target capture, while a transient decision committed past the floor holds the cursor until it resolves
Guarantee: The cursor, a `(created_commit_seq, object_id)` pair in the page read's order, passes a decision only when it and every decision before it are resolved (attested, stale, unverifiable, outside the input, terminal `Unavailable`, or K attempts); a decision resolved behind an unresolved one is not read again; revisiting an attested or `Stale` decision writes nothing, including after a restart; a project's page starts at its recorded floor only when every non-`verifier` decision of the scope live at the target that recorded the floor is resolved.
Check: `always` - every non-`verifier` decision of the scope live at the pass's target and at or below the cursor, and every one live at the target that recorded the project's floor, has a terminal outcome, and a rescan of attested or `Stale` decisions leaves the tip unchanged
Fault/timing angle: a deadline between decisions or during a read; a restart between passes
Required faults and enabling state: F7, F13, a restart
Confidence: high - [evidence](evidence/p6-new-cursor-never-skips-unresolved.md). Read `ProjectRun::decisions` (`crates/daemon/src/attestation_verifier/bounded_pass.rs:545`), which moves the cursor only over a resolved prefix (`:618`), `retry` (`:646`), the skips before any claim verification read (`:604-604`, `:683`, the latter only for a registry row under the `verifier` source kind), the terminal set keyed by the decision, the claim's path, and its oid (`:769`), and the page read `scope_decisions_after_within_budget` (`crates/kernel/src/slice/read.rs:899`)
Existing check: `crates/daemon/tests/attestation_verifier_bounded_pass.rs:553`, `:745`, `:785`, `:1001`, `:1364`, `:1401`, `:2407`, `:2510`, `:2619`, `:2729`, `:2831`, `:3189`, `:3600`; `crates/kernel/tests/kernel_scope_decisions.rs:66`; `crates/kernel/src/slice/read.rs:1042` (unaudited)
Impact: falsifier: a `deadline` decision passed and never revisited, or a second `MarkStale`
Open questions:
- What are N and K? - resolved with answer: N = 8 and K = 3 ([#1173](https://github.com/ahrav/eidnara/issues/1173), OQ6-10).

### p6-new-pass-progress-under-transient-unavailable

Type: liveness
Reachability: explicit-config-only - the pass body runs only for a project whose user-only `verifier.enabled` is on (`crates/daemon/src/attestation_verifier/bounded_pass.rs:379`)
Status: active - converted by [#1173](https://github.com/ahrav/eidnara/issues/1173)
Exercised: yes - an unbound head decision reaches `unavailable_skipped` on its third pass and the cursor passes it; a decision whose witness degrades every pass reaches `witness_degraded_skipped` on its third pass while a decision behind it is attested
Guarantee: While passes run at the retry interval, a head decision whose outcome is transient reaches a terminal outcome within K = 3 passes.
Check: `always` - every head decision whose attempts end in any mix of a transient `Unavailable` reason, a deadline (at classification, during a read, or at the commit), a Kernel refusal of the classification or the commit, a changed decision, or a degraded witness has a terminal outcome recorded within K = 3 attempts in total, the K-th counting `witness_degraded_skipped` when its witness degraded and `unavailable_skipped` otherwise; a classification read that finds a new store incarnation spends no attempt, because the next pass resets the project's state, a refusal of the attestation-state read, the commit-target read, or the decision page read stops the project or the pass without spending an attempt, and an invalid write set resolves the decision at once; paired with `sometimes(head_decision_transient_unavailable)` as precondition coverage
Fault/timing angle: passes at the retry interval while the head's reason persists
Required faults and enabling state: F13: a permanently transient head decision
Confidence: high - [evidence](evidence/p6-new-pass-progress-under-transient-unavailable.md). Read `retry` (`crates/daemon/src/attestation_verifier/bounded_pass.rs:646`), called for a degraded witness and, through `transient` (`:661`), for every transient verdict, deadline, refusal, and `changed` outcome, with `MAX_ATTEMPTS` (`:102`); attempts are keyed by `(created_commit_seq, object_id)`, and a visit while the resolved prefix holds (`:592-593`) or a recorded floor (`:637-638`) drops those behind it
Existing check: `crates/daemon/tests/attestation_verifier_bounded_pass.rs:745`, `:908`, `:972`, `:1117`, `:1151`, `:1182`, `:1207`, `:1247`, `:1280`, `:2407`, `:2461`, `:2759`, `:2874` (unaudited)
Impact: falsifier: a head decision consuming every pass
Open questions:
- Can one page read outlast a whole pass? - resolved with answer: only for a page walk of about 50 million decision rows on the measurement host (0.19 us per index row, warm cache); a scope with fewer than 32 live decisions walks every decision row committed after its cursor on its first pass after a restart, so the bound is the store's decision count. Past it the page read meets the deadline every pass, the project reads no decision, and the projects after it in the pass's rotation wait for a pass that starts with them; this record's guarantee assumes a store below that size.

### p6-new-attestation-stale-on-byte-change

Type: safety
Reachability: explicit-config-only - the applicability step runs inside the pass, which runs only for a project whose user-only `verifier.enabled` is on (`crates/daemon/src/attestation_verifier/bounded_pass.rs:379`), and a republished document needs source capture, off by default (`crates/daemon/src/config.rs:368`)
Status: active - converted by [#1174](https://github.com/ahrav/eidnara/issues/1174)
Exercised: yes - after a `Match`, a pass over the unchanged document counts the attestation current; a republish at descriptor revision 2 with other bytes makes the next pass write one `MarkStale` on the attestation under the classes of its stored admission with no evidence and a reason naming both digests and the revision, and a later pass writes nothing; a republish with equal bytes, a retired descriptor, a witness detail rewritten to an undecodable value, and a witness detail at another `witness_version` write nothing; an attestation retired between the page and its commit is `changed` with no `MarkStale` (F2); a second call under the same key replays its receipt (F10); N + 1 republished attestations take two passes, N then 1, and a deadline at the commit leaves the cut-off attestation first for the next pass, and a budget cancelled at the commit counts `commit_refused_deadline` with no mark; a pass that evaluates N attestations resumes after the N-th; a revision published from the commit poll is `changed`, and a plugin `MarkStale` from the commit poll leaves its one mark; a refused witness read, and a standing read one attestation row refuses, count `applicability_unavailable` with the pass healthy and the step continues; the first and last rows in page order whose standing reads refuse are resolved with the row between them evaluated; the N bound holds across the pages of a pass; an `Active` attestation behind more than N pages of `Stale` verifier decisions is reached in a later cycle, since each cycle pages through the commit its first pass captured; the step runs after a decisions step that reached N verdicts; a deadline at the page poll fails the pass with no count; a stale mark the Kernel rolls back counts its refusal and a later pass marks; `evaluate` reads at the target's commit; a descriptor retired before the mark commits is `changed`; an attestation retired within a cycle is passed over; a cycle over two projects' republished documents marks each of one project's attestations once and none of the other's; a live descriptor whose evidence digest is the witnessed one counts current, and one with another digest whose row the checks refuse counts unavailable with no mark; a restore between a page's reads and its marks counts one `commit_refused_changed`, fails the pass, and writes no mark, and the next pass marks both attestations; a mark refused as changed with the incarnation unchanged leaves the next attestation of the page marked in the same pass, and with every mark rolled back one pass attempts and counts the mark of each republished attestation of the page; both lineage reads refuse a range with two live rows
Guarantee: When a pass evaluates a live `Active` attestation whose witnessed lineage has a live `repository_documents` descriptor with an `artifact_digest` other than the witnessed one and the stale mark's commit succeeds, the pass commits exactly one `MarkStale` on the attestation under the classes of its latest admission, with `evidence_id: None`, a reason naming both digests and the descriptor revision, and the key `(verifier, applicability:<attestation object id>:<descriptor revision>)`; an equal digest, a lineage with no live descriptor, and an undecodable witness detail write nothing, and the model decision is never written.
Check: `always-or-unreached` - whenever `mark_republished` returns `StaleCommitted`, the attestation is `Stale` with one `MarkStale` row for that revision; a deadline cut, a refused page read, a standing read refused for a store-wide reason, or a restore stops the pass or the project with no mark and the attestation evaluated again in a later pass or cycle, and any other refused read or commit resolves its attestation, counted under its field, with no mark, except that a commit refused with `Io` has an unknown outcome and may leave its one mark, while the step goes on to the next row; the `Republished` arm is unreached while the flag is off or source capture publishes no revision with another digest, which is the documented limitation
Fault/timing angle: the attestation retired, re-disposed, or superseded, or the lineage republished again, between the applicability read and the commit; a restore after the page's read transaction; a replayed key after an unknown commit outcome
Required faults and enabling state: source capture republishing the cited document's lineage with a different digest after the attestation; F2: the attestation retired between the page and the commit; F7: a deadline and a budget cancellation at the stale mark's commit poll and at the page poll; F10: the stale mark's key replayed; F13: more than N republished attestations; a store restore at the stale mark's commit poll
Confidence: high - [evidence](evidence/p6-new-attestation-stale-on-byte-change.md). Read `evaluate_in` (`crates/daemon/src/attestation_verifier/applicability.rs:72`), which decodes the witness detail, settles an evidence digest equal to the witnessed one as current through `SnapshotRead::live_source_descriptor_digest_of_lineage` (`crates/kernel/src/source_descriptor.rs:1268`), and reads another through the checked `SnapshotRead::live_source_descriptor_of_lineage` (`:1252`); `mark_republished` (`crates/daemon/src/attestation_verifier/applicability.rs:116`), its key (`:128`), its envelope recheck of the attestation's liveness and live descriptor revision (`:169`), and `record_stale` (`:172`; `crates/daemon/src/attestation_verifier/attest.rs:540`), which checks the disposition; and the step `ProjectRun::applicability` (`crates/daemon/src/attestation_verifier/bounded_pass.rs:821`), its cycle commit (`:824-826`), page bound (`:828`), page transaction (`:834`), N bound (`:992`), and cycle end (`:861`), `read_page` (`:972`), and `ProjectRun::applicable` (`:881`), which resolves a refused read (`:893`), polls before the commit (`:895`), and stops the project when a restore turned a mark `Changed` (`:906-911`)
Existing check: `crates/daemon/tests/attestation_verifier_bounded_pass.rs:1633`, `:1706`, `:1799`, `:1840`, `:1915`, `:1969-1969`, `:2032`, `:2063`, `:2091-2092`, `:2139`, `:2187`, `:2228`, `:2898`, `:2923`, `:2953`, `:2998`, `:3050`, `:3093`, `:3137`, `:3249`, `:3307`, `:3382`, `:3447`, `:3514`; `crates/kernel/tests/kernel_scope_decisions.rs:151`; `crates/kernel/src/slice/read.rs:1001`; `crates/kernel/tests/kernel_source_descriptors.rs:2965` (unaudited)
Impact: falsifier: a new descriptor revision published with another digest, and the attestation still `Active` after `mark_republished` returns `StaleCommitted`; or a second `MarkStale` for one revision
Open questions:
- Which mechanism carries applicability? - resolved with answer: OQ6-4 alternative 3, the push model inside the pass ([#1174](https://github.com/ahrav/eidnara/issues/1174)); alternative 1, a digest check kind in the applicability engine, is a handoff to #657.
- Should a retired descriptor or a disabled source capture stale an attestation? - resolved with answer: no; only a live descriptor with another digest stales it, because absence also follows from disabled capture ([#1174](https://github.com/ahrav/eidnara/issues/1174), trigger scope). The limitation is documented in `docs/memory-reviewer-operations.md` section 9.5.

### p6-new-verdict-deterministic

Type: safety
Reachability: explicit-config-only - the bounded pass calls `verify` (`crates/daemon/src/attestation_verifier/bounded_pass.rs:748-749`) only for a project whose user-only `verifier.enabled` is on (`crates/daemon/src/attestation_verifier/bounded_pass.rs:379`); it defaults to off (`crates/daemon/src/config.rs:371`)
Status: active - converted by [#1170](https://github.com/ahrav/eidnara/issues/1170)
Exercised: yes - bare fixtures without a worktree drive every verdict and every reason except `repository_unbound`, which `verify` never produces since it takes a resolved root and which only an `Observed` double reaches; a non-bare root shows a worktree edit and a staged index leave the verdict unchanged; one test repeats claims across a worktree edit, a HEAD move, and a repack
Guarantee: The verdict is a function of object-store contents, the claim's path, digest, byte length, and oid, and the budgets; `Match` asserts only that the sha256 of the bytes git stores for the path in the commit's tree equals the digest, up to line-ending normalization.
Check: `always` - equal claims against equal object-store contents give equal verdicts, except when either evaluation returns a transient reason (`deadline`, `object_unreadable`, `repository_unopenable`, or `repository_unbound`, which environmental failures such as descriptor exhaustion can produce) or `over_budget` from the allocation limit; for an `Observed::Content` admitted by the header gate, `Match` holds iff the header size equals the claimed length and the raw digest equals the claim, or the exact-length normalized digest equals it; the verdict function takes no repository handle and no clock
Fault/timing angle: a worktree edit, a HEAD move, or a repack between two evaluations of one claim
Required faults and enabling state: F8: worktree edit, HEAD move, repack, excluding allocation-limit refusals; F9: an LF blob with a CRLF-form digest, and the reverse
Confidence: high - [evidence](evidence/p6-new-verdict-deterministic.md). Read `verdict` (`crates/daemon/src/attestation_verifier.rs:329`), `Digests::of` (`:245`), and `lookup` (`:538`), which `verify` (`:381`) calls: the driver reads the commit, trees, header, and blob by object id and passes the observation to `verdict`, which decides every verdict
Existing check: `crates/daemon/tests/attestation_verifier.rs:724`, `:202`, `:212`, `:276`, `:505`, `:805`, `:879`, `:951`, `:970`, `:1071` (unaudited)
Impact: a verdict that depended on worktree state would mark a correct finding stale after an unrelated edit
Open questions:
- How are line endings normalized? - resolved with answer.
- Does the length shortcut hold as AC3 words it, a header size different from the claimed length being `Mismatch` with zero bytes read? AC1 requires a CRLF-form claim of a different length to `Match`, so the implementation reads the blob whenever a line-ending form can reach the claimed length, a deviation from AC3's literal wording. (needs human input)
- Is `over_budget` from the allocation limit terminal? It depends on how the pack stores the commit, a tree on the path, or the blob, and a repack can change it, so F8's repack clause excludes it. - resolved with answer: terminal, as the #1173 ticket's Reasons list sets; the pass keeps it per decision, path, and oid for the process lifetime (`crates/daemon/src/attestation_verifier/bounded_pass.rs:769`), so a repack that would change a delta-case `over_budget` is read again only after a restart.

### p6-new-blob-read-bounded-at-oid

Type: safety
Reachability: explicit-config-only - the bounded pass calls `verify` (`crates/daemon/src/attestation_verifier/bounded_pass.rs:748-749`) only for a project whose user-only `verifier.enabled` is on (`crates/daemon/src/attestation_verifier/bounded_pass.rs:379`); it defaults to off (`crates/daemon/src/config.rs:371`)
Status: active - converted by [#1170](https://github.com/ahrav/eidnara/issues/1170)
Exercised: yes - the per-claim clauses over bare fixtures; the per-pass budget by `each_pass_verifies_at_most_n_per_project_and_no_project_starves` (`crates/daemon/tests/attestation_verifier_bounded_pass.rs:486`), which reads N × 200 KiB in a pass over N + 2 verifiable decisions
Guarantee: The driver checks the blob's header against the 256 KiB per-blob budget before reading any content, reads at most one blob per claim, opens through the daemon opener with the budget as allocation limit, polls the deadline before the open and before each object read, and opens no worktree path.
Check: `always` - every claim's `bytes_read <= MAX_BLOB_BYTES`; every claim's poll trace is `Open`, `Commit`, one `Tree` per path component, `Header`, then at most one `Blob`, and ends at the first passed poll, each poll preceding its read; an over-budget header yields `Unavailable(over_budget)` with `bytes_read == 0` and no blob poll; a passed deadline yields `Unavailable(deadline(stage))` with `bytes_read == 0`; a missing object, a failed full decode, kind, or hash check, or an id whose every holding own pack revisits an entry in its delta walk, names a base outside the pack, or does not decode, and which has no valid loose copy, yields `object_unreadable(class)`, an absent entry `path_absent`, and a gitlink or symlink at or above the path or a tree at the final component `not_a_blob(kind)`; no verification writes to the repository; per project per pass `bytes_read <= MAX_VERDICTS × MAX_BLOB_BYTES`, since the pass stops a project at N verdicts or that many bytes (`crates/daemon/src/attestation_verifier/bounded_pass.rs:626`)
Fault/timing angle: the deadline crossing between object reads
Required faults and enabling state: F4: header over budget, an over-budget delta base, bytes that do not hash to the id; F5: missing and corrupt commit, tree, and blob, including a valid prefix with a malformed remainder and a self-referencing ref-delta; F6: absent path, gitlink, symlink, tree, a path beneath a gitlink; F7: deadline before the open and before the header poll
Confidence: high - [evidence](evidence/p6-new-blob-read-bounded-at-oid.md). Read `lookup` (`crates/daemon/src/attestation_verifier.rs:538`), `Objects::read` (`:485`), `Objects::blob_header` (`:468`), and `header_verdict` (`:313`); `MAX_BLOB_BYTES` (`:37`) is both the header budget and the allocation limit of the store, the own packs, and the loose store, and `OwnPacks::decode` (`crates/daemon/src/git_sources.rs:329`) bounds each ref-delta walk through `entry_header` (`:445`) before it decodes the object
Existing check: `crates/daemon/tests/attestation_verifier.rs:541`, `:594`, `:678`, `:704`, `:366`, `:324`, `:485`, `:212`, `:253`, `:475`, `:505`, `:651`, `:1012`, `:1037`, `:782`, `:1115`, `:1146`, `:1197`, `:1224`, `:1240`, `:1269`, `:1307`, `:1358`, `:1378` (unaudited)
Impact: an unbounded read would let one claim allocate a delta chain or read a large blob inside the pass
Open questions:
- Does the allocation limit admit a blob of exactly 256 KiB? - resolved with answer.
- Which reason does a commit or tree above the allocation limit take? - resolved with answer: `over_budget`; a tree above 256 KiB is covered loose and packed, and no verifier test covers an oversized commit or either object on an oversized delta base.

## Relationships

- `p6-new-verdict-deterministic` and `p6-new-blob-read-bounded-at-oid` rest on
  `p6-kernel-checkout-open-has-no-allocation-limit-and-honors-replacements`:
  the driver uses the daemon opener, which installs the allocation limit and
  ignores replacements, and header-gates its one blob read, the blob-only
  analogue of the order `p6-blob-read-is-header-gated-before-decode` records
  for `read_selection`; its commit, tree, and blob reads decode from the
  repository's own packs after the bounded delta-chain walk, or read from its
  loose store, under the allocation limit, and any other object reads through
  the object store (`try_find_header` for the blob header, `find_object` for
  content) under the same limit.
- `p6-new-verifier-input-anchor-and-document-citation` builds the claim from
  the descriptor `p6-document-descriptor-identity-digest-and-revision`
  describes, read by evidence id, and `p6-new-verifiability-pure-function-of-snapshot`
  fixes the snapshot whose facts the write set (#1172) compares with the
  envelope's current state; `attest` reads the model decision's row in its
  envelope, and `WriteSet::new` reads it at that snapshot's sequence.
- `p6-new-verdict-deterministic` consumes the claim
  `p6-document-descriptor-identity-digest-and-revision` describes: path,
  digest, and byte length of a document descriptor, plus the anchor's oid.
- `p6-new-attestation-verified-only-via-witness` and
  `p6-new-witness-degradation-never-silent` depend on
  `p6-trigger-must-match-subject-source-triple`,
  `p6-degraded-witness-event-denies-without-error`, and the positive witness
  `p6-validated-witness-under-trusted-classes-promotes`.
- `p6-new-attestation-sibling-model-stays-candidate` follows from
  `p6-witness-cannot-lift-an-inference-class-subject` and
  `p6-successor-keeps-identity-and-advances-revision`, and uses
  `p6-derived-reinjection-parents-live-at-write-and-existed-at-read` for the
  link.
- `p6-new-attestation-classes-and-cited-fields` avoids the fold
  `p6-document-evidence-cited-by-fk-serves-no-wider-than-explicit-search`
  and `p6-trigger-sensitivity-composes-into-admission` describe, by citing
  through a decision event.
- `p6-new-mismatch-stale-unavailable-silent` uses
  `p6-mark-stale-withdraws-support-and-is-terminal-in-place`.
- `p6-new-party-distinct-and-self-refusal` depends on
  `p6-plugin-source-kind-table-is-closed-and-classes-never-raised` and
  `p6-plugin-cannot-replace-a-foreign-source-decision`.
- `p6-new-attestation-stale-on-byte-change` rests on
  `p6-document-republishes-only-on-digest-change-and-retires-on-missing`
  for the live descriptor's digest, and marks an attestation `Stale` only on
  a digest other than the witnessed one, since a recreated document can
  publish a new revision with the witnessed bytes. It reads the lineage and
  digest the witness detail of `p6-new-witness-evidence-id-equals-attestation`
  records, and writes the `MarkStale`
  `p6-mark-stale-withdraws-support-and-is-terminal-in-place` describes. It
  runs in the pass under
  `p6-new-pass-bounds-and-accounting`'s N. The applicability engine of
  `p6-object-applicability-payload-fails-closed` and
  `p6-failed-cheap-check-is-stale-and-handed-to-repair` is a separate path;
  a digest check kind there is the #657 handoff.
