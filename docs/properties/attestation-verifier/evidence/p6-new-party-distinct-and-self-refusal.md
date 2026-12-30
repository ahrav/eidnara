# p6-new-party-distinct-and-self-refusal

## Discovery trigger

The specification's Property Catalog ([#1169](https://github.com/ahrav/eidnara/issues/1169)), surface N6. An obligation with two halves: the `self_source` half, checkable since [#1171](https://github.com/ahrav/eidnara/issues/1171), and the plugin-route half with the model-client clause, which [#1172](https://github.com/ahrav/eidnara/issues/1172) converts.

## Evidence trail

`self_source` half: `class_of` (`crates/daemon/src/attestation_verifier/classify.rs:316`) reads the registry row, decision row, and latest own admission through the standing read (`:321`), returns `NotInput` for a decision not live or whose latest own admission is not `Active` (`:331`), and then returns `Unverifiable::SelfSource` when `source_kind` is `VERIFIER_SOURCE_KIND` (`:337`), before the served-class read, the anchor read (`:353`), and the citation reads (`:411`). The standing read reports the row-level evidence's liveness, and `citations` refuses an answer of `Unknown`, so a `verifier` decision whose row-level evidence has no row at the sequence still classifies `self_source`: `row_level_evidence_with_no_row_at_the_sequence_refuses_after_the_membership_and_anchor_checks` (`crates/daemon/tests/attestation_verifier_classify.rs:1217`). A `verifier` decision marked `Stale` is outside the input set. The test `a_verifier_decision_is_self_source_before_any_anchor_or_citation_read` (`crates/daemon/tests/attestation_verifier_classify.rs:590`) writes a `verifier` decision and two assistant decisions that cite one document, corrupts the `verifier` decision's anchor and one assistant decision's anchor so `validate_anchor_row` refuses them, and overwrites the cited descriptor's payload so the descriptor read refuses it. The assistant decisions fail with `CorruptCanonicalRow`, one at the anchor read and one at the citation read, as positive controls that both reads would fail; the `verifier` decision classifies `self_source`; and a second `verifier` decision marked `Stale` classifies `NotInput`.

Plugin-route half: `derive_classes` (`crates/daemon/src/kernel_routes/commit.rs#derive_classes`) has no `verifier` entry, and `resolve_classes` (`crates/daemon/src/kernel_routes/commit.rs#resolve_classes`) answers `invalid_input` for a `source_kind` outside the table before any transaction runs. `a_plugin_route_cannot_write_as_the_verifier_or_assert_trusted_local_code` (`crates/daemon/tests/kernel_routes.rs#a_plugin_route_cannot_write_as_the_verifier_or_assert_trusted_local_code`) submits a decision, an observation, and a `mark_stale` under `source_kind = "verifier"`, each refused as `invalid_input`, and asserts `trusted_local_code`, `current_code`, and `current_config` under `assistant`, each refused as `class_over_declared`; the write counts and the tip are unchanged. No other daemon route has a source-kind table: `kernel.artifact.ingest.begin` takes a free `source_kind` for an evidence object (`crates/daemon/src/kernel_routes/ingest.rs:144`), which cannot be a decision, and refuses `verifier` and the daemon's other reserved kinds as `invalid_input`, and `validate_trigger` admits only an `observation` object with an `observations` row as a trigger.

Write-set half: `attest` (`crates/daemon/src/attestation_verifier/attest.rs:145`) returns `Skipped(NotVerifiable)` before any commit for a classification other than `Verifiable`. `a_match_commits_the_attestation_with_every_companion_row` (`crates/daemon/tests/attestation_verifier_attest.rs:431`) classifies the committed attestation `self_source` and calls `attest` on it with the tip unchanged.

Model-client clause: `no_model_client_is_reachable_from_the_verifier_module` (`crates/daemon/tests/attestation_verifier_attest.rs:1246`) lists `src/attestation_verifier.rs` and every `.rs` file under `src/attestation_verifier/` at run time and scans each: every `crate::` path must start with an allowlisted model-free module or function (`confined_path`, `git_reconcile::identity_field`, `git_sources`, `project_docs`, `memory_capture::cite::digest_bytes`, `now_ms`), and no model-client module or network crate name (`memory_reviewer`, `memory_classifier`, `history_summarizer`, `embedding_dispatch`, `embedding_supervisor`, `hyper`, `reqwest`, `tokio`, `bedrock`) may appear. A positive control shows the scanner flags a source naming one, and every allowlisted path is used, so the allowlist is not vacuous. The scan checks direct references; the modules on the allowlist import no model client.

## Failure scenario

The verifier attests its own attestation: a `verifier` decision classified verifiable would let a later pass write an attestation of an attestation.

## Timing windows and dependencies

None for the `self_source` half: the check reads one registry column from the standing read.

## What a test must construct

A store holding a `verifier` decision whose anchor and cited descriptor the reads refuse, and a `verifier` decision marked `Stale`; a plugin write under `verifier`; a committed attestation passed to `attest`.

## Investigation log

### Q: Do the cited references exist at the branch tip under the cited names?

- Sources examined: every `path:line` in the record, read at the #1174 branch tip.
- Findings: Each cited line is the first line of the named test, function, or constant, or the named line inside it.
- Missing evidence: none.
- Conclusion: resolved with answer.

### Q: Does anything beyond the plugin route reserve `verifier`?

- Sources examined: OQ6-15 as resolved in the #1172 ticket; every `source_kind` field the daemon's routes deserialize (`crates/daemon/src/kernel_routes/commit.rs`, `crates/daemon/src/kernel_routes/ingest.rs`).
- Findings: The plugin route's closed table is the reservation for decisions, observations and dispositions; no other route has a source-kind table, and artifact ingest refuses `verifier` by a check of its own. Within the limit that the next answer gives, a plugin can still move an attestation off `Active` under its own source kind through a `disposition` operation with `mark_stale`, `mark_disputed`, `explicit_reject`, `contradict`, or `quarantine`, or retire it through `retire_decision` (gap G4), which the ticket documents in #1174; none raises its maturity.
- Missing evidence: none.
- Conclusion: resolved with answer.

### Q: Can a plugin act on an attestation?

- Sources examined: `record_disposition` (`crates/daemon/src/kernel_routes/commit.rs#record_disposition`) and the `RetireDecision` arm (`crates/daemon/src/kernel_routes/commit.rs:1455`), read at the #1174 branch and again with [#2135](https://github.com/ahrav/eidnara/issues/2135); gap G4.
- Findings: Both reach a live decision in the route's project scope through the scope filter and compare no `source_kind`, so a plugin can move an attestation to `Stale` or retire it under its own source kind. Either removes the attestation from `AutoInject`; neither raises its maturity or writes under `verifier`. From a route that names a principal, an attestation that stands under the project alone takes the person's own mark, and refuses the retirement and any other mark (`crates/daemon/tests/principal_records.rs#an_agent_on_a_named_route_changes_no_record_that_the_daemon_wrote_for_the_project`). `docs/memory-reviewer-operations.md` section 9.7 documents the exposure.
- Missing evidence: that test lays down a row of an attestation's source kind, classes and hashed lineage, and no test submits either operation on an attestation that the verifier wrote.
- Conclusion: resolved with answer: yes. Closing the exposure is a repository-owner decision (OQ6-15, needs human input).
