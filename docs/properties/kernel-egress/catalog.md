# Kernel egress

This part holds the record of proof obligation O9, no unauthorized provider
egress, as the Kernel owes it: whose references to a set of bytes govern what may
be done with them. It is of [#2163](https://github.com/ahrav/eidnara/issues/2163)
under the parent [#1324](https://github.com/ahrav/eidnara/issues/1324). The
daemon's gate, which turns the Kernel's verdict into a refused request, is
outside this part.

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
Exercised: yes - `crates/kernel/tests/kernel_proofs/obligations/o9_egress.rs` constructs each sensitivity by provider permission by destination by one to three references, in one holder, split over two in each order, and behind a reference that names none; `crates/daemon/tests/portable_gateway/bytes_in_common.rs` reads fifteen cells of a record on one data root and on a data root each
Guarantee: Among the references that one holder has to the same bytes, live or ended, the strictest governs each of them and that holder's next one; a reference that another holder has to the same bytes governs none of them and changes no answer about them; a reference whose holder cannot be read, and a secret that the scanner finds in bytes that stand stored, govern every reference to them, of every holder; and under the class that so governs, secret never leaves, sensitive and unknown never go remote, and a local-only reference pins the object local.
Check: `always` - for each holder and each destination, the verdict equals the policy's over that holder's own references and those with no readable holder, the class stored in each row of a holder is the strictest of them on both axes, a record is served no lower than the class that its own project has given the bytes it rests on, and an ingest of another holder leaves the holder's rows, answers and change log as they stood, but for a replay that finds a secret in the stored bytes; `always` because each answer about the bytes rests on it
Fault/timing angle: a stricter reference of another holder ahead of this one's and behind it; a reference that has ended ahead of the next; two holders' rows of one batch, whose descriptors stand only at its end; a row whose descriptor comes in a later commit than an ingest of its project; the replay of an ingest that an earlier build committed
Required faults and enabling state: two holders with live references to one digest under different classes; a reference that names no holder beside them; a retired, a deleted and an expired stricter reference; a payload that an earlier build stored and in which this build finds a secret; a row that an earlier build's fold left stricter than its holder declared; a publication that an earlier release cut short between its two commits; a record that cites a row which is not its project's
Confidence: high - [evidence](evidence/own-references-govern-egress-and-no-other-holders.md). Verified by the tests under Existing check, of which the two-holder ones fail on the build ahead of the rule
Existing check: `crates/kernel/tests/kernel_proofs/obligations/o9_egress.rs#o9_matrix_in_one_holder`, `crates/kernel/tests/kernel_proofs/obligations/o9_egress.rs#o9_matrix_split_over_two_holders`, `crates/kernel/tests/kernel_proofs/obligations/o9_egress.rs#o9_one_reference_with_no_holder_governs_both`, `crates/kernel/tests/kernel_proofs/obligations/o9_egress.rs#merging_a_reference_rewrites_every_live_row_of_its_holder_to_the_restrictive_class`; `crates/kernel/tests/kernel_cas.rs#a_holder_cannot_lower_its_own_class`, `crates/kernel/tests/kernel_cas.rs#another_holders_reference_changes_no_answer_and_writes_no_change`, `crates/kernel/tests/kernel_cas.rs#only_a_secret_found_in_stored_bytes_crosses_holders`, `crates/kernel/tests/kernel_cas.rs#old_rows_govern_their_own_workspaces_new_references`, `crates/kernel/tests/kernel_cas.rs#a_reference_with_no_readable_holder_is_read_by_every_project`, `crates/kernel/tests/kernel_cas.rs#a_damaged_class_governs_its_holders_next_reference_alone`; `crates/kernel/tests/kernel_evidence_holder.rs#a_batch_folds_its_own_rows_by_the_holders_its_writer_named`; `crates/kernel/tests/kernel_admission.rs#a_projects_class_restricts_what_its_record_rests_on_today`; `crates/daemon/tests/evidence_holder.rs#every_production_writer_leaves_a_row_whose_holder_is_read_back`, `crates/daemon/tests/evidence_holder.rs#a_row_cut_short_takes_its_projects_class_with_its_descriptor`; `crates/daemon/tests/kernel_routes/class_by_holder.rs#a_projects_class_hides_its_record_of_evidence_that_is_not_its_own`; `crates/daemon/tests/portable_gateway/bytes_in_common.rs#another_holders_reference_changes_no_answer_and_writes_no_change`; status unaudited
Impact: One project's `secret` hides another's own record of the same bytes with no word, or a project's laxer reference opens to a provider what the project barred
Open questions: None.
