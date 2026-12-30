# Kernel egress

This part holds the record of proof obligation O9, no unauthorized provider
egress, as the Kernel owes it: whose references to a set of bytes govern what may
be done with them. It is of [#2163](https://github.com/ahrav/eidnara/issues/2163)
under the parent [#1324](https://github.com/ahrav/eidnara/issues/1324). The
daemon's gate, which turns the Kernel's verdict into a refused request, is
outside this part. The destinations of the record are the two that a route can
name, `local` and `remote`. The reviewer's configured model has a rule of its own,
under which it reads what is not `secret`, local-only bytes among it
(`crates/kernel/src/cas/mod.rs#ArtifactDestination`).

## Part artifacts

This part carries `catalog.md`, `evidence/`,
[existing-checks.md](existing-checks.md), [fault-map.md](fault-map.md) and
[portfolio-evaluation.md](portfolio-evaluation.md), as METHOD lists them.

## Reachability classes

| Class | Records |
| --- | --- |
| default-production | 1 |

## Index

| Record | Type | Check | Exercised | Status |
| --- | --- | --- | --- | --- |
| [`own-references-govern-egress-and-no-other-holders`](#own-references-govern-egress-and-no-other-holders) | safety | `always` | yes | active |

## Records

### own-references-govern-egress-and-no-other-holders

Type: safety
Reachability: default-production - each ingest of a route and of the reviewer names its holder and folds (`crates/kernel/src/cas/ingest.rs#fold_classes`), and so does the source publisher's where the unit's scope names one project; a publication under any other scope names none and folds every row; and `kernel.read`, `kernel.egress.decide` and `kernel.eligibility.batch` are routed in every daemon
Status: active
Exercised: yes - `crates/kernel/tests/kernel_proofs/obligations/o9_egress.rs` constructs each sensitivity by provider permission by `local` and `remote` by one to three references, in one holder, split over two in each order, and behind a reference that names none; `crates/daemon/tests/portable_gateway/bytes_in_common.rs` reads fifteen cells of a record on one data root and on a data root each
Guarantee: Among the references that one holder has to the same bytes, live or ended, the strictest governs each of them and that holder's next one; a reference that another holder has to the same bytes governs none of them and changes no answer about them; a reference whose holder cannot be read, and a secret that the scanner finds in bytes that stand stored, govern every reference to them, of every holder; and under the class that so governs, secret never leaves, sensitive and unknown never go remote, and a local-only reference pins the object local.
Check: `always` - for each holder and each destination that a route can name, the verdict about bytes that are not purged equals the policy's over that holder's live references and the live ones with no readable holder, and over the ended references of both that still name the bytes where it rests on one of the latter; for a holder with no such live reference it is the policy's for bytes that nobody holds; and of purged bytes it is the purge's for a holder with a reference that still names them and, where such a reference has no readable holder, for every holder; any other holder, one whose reference had its address overwritten among them, is answered as for bytes that nobody holds; the class stored in each row of a holder is the strictest of its own references that still name the bytes, live and ended, and of such references with no readable holder, on both axes; a record is served no lower than the class that its own project has given the bytes it rests on, which are those of the evidence that its row names, of its support and of the observation behind its latest admission or its source's; and an ingest of another holder leaves the holder's rows, answers and change log as they stood, but for a replay that finds a secret in the stored bytes; `always` because each answer about the bytes rests on it
Fault/timing angle: a stricter reference of another holder ahead of this one's and behind it; a reference that has ended ahead of the next; two holders' rows of one batch, whose descriptors stand only at its end; a row whose descriptor comes in a later commit than an ingest of its project; the replay of an ingest that an earlier build committed
Required faults and enabling state: two holders with live references to one digest under different classes; a reference that names no holder beside them; a retired, a deleted and an expired stricter reference; a payload that an earlier build stored and in which this build finds a secret; a row that an earlier build's fold left stricter than its holder declared; a publication that an earlier release cut short between its two commits; a record that cites a row which is not its project's
Confidence: high - [evidence](evidence/own-references-govern-egress-and-no-other-holders.md). Verified by the tests under Existing check, of which the two-holder ones fail at `2ceeaf9ec`, the head ahead of the rule, by the first checks of the change that carries this part
Existing check: `crates/kernel/tests/kernel_proofs/obligations/o9_egress.rs#o9_matrix_in_one_holder`, `crates/kernel/tests/kernel_proofs/obligations/o9_egress.rs#o9_matrix_split_over_two_holders`, `crates/kernel/tests/kernel_proofs/obligations/o9_egress.rs#o9_one_reference_with_no_holder_governs_both`, `crates/kernel/tests/kernel_proofs/obligations/o9_egress.rs#merging_a_reference_rewrites_every_live_row_of_its_holder_to_the_restrictive_class`; `crates/kernel/tests/kernel_cas.rs#a_holder_cannot_lower_its_own_class`, `crates/kernel/tests/kernel_cas.rs#another_holders_reference_changes_no_answer_and_writes_no_change`, `crates/kernel/tests/kernel_cas.rs#only_a_secret_found_in_stored_bytes_crosses_holders`, `crates/kernel/tests/kernel_cas.rs#old_rows_govern_their_own_workspaces_new_references`, `crates/kernel/tests/kernel_cas.rs#a_reference_with_no_readable_holder_is_read_by_every_project`, `crates/kernel/tests/kernel_cas.rs#a_damaged_class_governs_its_holders_next_reference_alone`, `crates/kernel/tests/kernel_cas.rs#an_ended_reference_governs_a_live_row_of_no_readable_holder`, `crates/kernel/tests/kernel_cas.rs#a_repeat_tightens_the_rows_it_is_asked_about`, `crates/kernel/tests/kernel_cas.rs#an_overwritten_reference_leaves_its_class_on_the_references_beside_it`; `crates/kernel/tests/kernel_evidence_holder.rs#a_batch_folds_its_own_rows_by_the_holders_its_writer_named`; `crates/kernel/tests/kernel_evidence_holder.rs#a_descriptor_folds_its_row_by_the_holder_that_the_commit_leaves`; `crates/kernel/tests/kernel_admission.rs#a_projects_class_restricts_what_its_record_rests_on_today`, `crates/kernel/tests/kernel_admission.rs#an_admission_records_the_class_that_its_project_gave_the_observed_bytes`; `crates/daemon/tests/evidence_holder.rs#every_production_writer_leaves_a_row_whose_holder_is_read_back`, `crates/daemon/tests/evidence_holder.rs#a_row_cut_short_takes_its_projects_class_with_its_descriptor`; `crates/daemon/tests/kernel_routes/class_by_holder.rs#a_projects_class_hides_its_record_of_evidence_that_is_not_its_own`, `crates/daemon/tests/kernel_routes/class_by_holder.rs#a_record_that_rests_on_another_projects_evidence_follows_its_class`, `crates/daemon/tests/kernel_routes/class_by_holder.rs#the_automatic_surface_keeps_a_rule_against_another_holders_reference_and_loses_it_to_its_own`, `crates/daemon/tests/kernel_routes/class_by_holder.rs#a_holder_cannot_lower_its_own_class`, `crates/daemon/tests/kernel_routes/class_by_holder.rs#an_ended_reference_governs_the_live_one`, `crates/daemon/tests/kernel_routes/class_by_holder.rs#a_kept_verdict_is_its_own_projects`; `crates/daemon/tests/portable_gateway/bytes_in_common.rs#another_holders_reference_changes_no_answer_and_writes_no_change`, `crates/daemon/tests/portable_gateway/class_in_workspace.rs#two_ids_and_two_directories_of_one_project_share_a_class`, `crates/daemon/tests/portable_gateway/class_in_workspace.rs#a_source_hides_by_its_own_memorys_class_alone`, `crates/daemon/tests/portable_gateway/class_in_workspace.rs#one_principals_secret_hides_anothers_record`, `crates/daemon/tests/portable_gateway/class_in_workspace.rs#a_class_that_an_earlier_build_left_hides_the_old_record_and_the_next`; status unaudited
Impact: One project's `secret` hides another's own record of the same bytes with no word, or a project's laxer reference opens to a provider what the project barred
Open questions: None.

## Relationship map

Grouped by shared mechanism. Dominance is a hypothesis, not proof.

- **The class that a project gave the bytes.**
  `crates/kernel/src/cas/ingest.rs#class_given_by` serves this record's reader
  and view, and the write of
  `p2-citing-decision-carries-at-least-its-evidence-class` in
  `../cited-capture-anchors/`. This record is upstream of that one, which
  stores what this fold returns.
- **Citers and holders.** `cited-evidence-visible-to-bound-project` in
  `../contradiction-report/dispute-evidence/` reads who cites evidence and not
  who holds it. Neither record implies the other.
