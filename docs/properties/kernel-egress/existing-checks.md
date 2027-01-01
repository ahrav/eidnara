# Kernel egress: existing checks

Base: the #2163 branch at `c838345745`. Every check below is `unaudited`:
source inspection establishes its presence and its assertions, not adequacy.
Adequacy verdicts belong to `/testing:invariant-test-review`. All serve the one
record, `own-references-govern-egress-and-no-other-holders`.

## Checks that the record names

| Check | Asserted behavior | Status |
| --- | --- | --- |
| `crates/kernel/tests/kernel_proofs/obligations/o9_egress.rs#o9_matrix_in_one_holder` | Each sensitivity by provider permission by destination by one to three references of one holder: the verdict and the stored classes equal the written policy over the holder's references. | unaudited |
| `crates/kernel/tests/kernel_proofs/obligations/o9_egress.rs#o9_matrix_split_over_two_holders` | The same matrix with the references taking turns over two holders: each holder's verdict and rows follow its own references alone. | unaudited |
| `crates/kernel/tests/kernel_proofs/obligations/o9_egress.rs#o9_one_reference_with_no_holder_governs_both` | A first reference that names no holder governs both holders, and no holder's ingest writes its class onto that row, so a third holder does not read it. | unaudited |
| `crates/kernel/tests/kernel_proofs/obligations/o9_egress.rs#merging_a_reference_rewrites_every_live_row_of_its_holder_to_the_restrictive_class` | An ingest writes the merged class onto every live row of its holder and onto no other; one that names no holder rewrites every live row. | unaudited |
| `crates/kernel/tests/kernel_cas.rs#a_holder_cannot_lower_its_own_class` | A project's `secret` or local-only class stands behind a laxer reference, another principal's, a replay, a retirement, a deletion, an expiry and a reopen, and the next reference is born under it. | unaudited |
| `crates/kernel/tests/kernel_cas.rs#another_holders_reference_changes_no_answer_and_writes_no_change` | Another project's stricter reference writes no `classify` change of this project's rows and moves none of its answers, also behind its retirement; the project's own stricter reference is the control. | unaudited |
| `crates/kernel/tests/kernel_cas.rs#only_a_secret_found_in_stored_bytes_crosses_holders` | A secret found in one project's ingest stays that project's; a replay that finds one in bytes that stand stored makes every row of the digest `secret` beside the row's own permission, and a repeat writes nothing. | unaudited |
| `crates/kernel/tests/kernel_cas.rs#old_rows_govern_their_own_workspaces_new_references` | A row that an earlier build's fold left stricter keeps its class and governs its project's next reference; another project's rows are untouched. | unaudited |
| `crates/kernel/tests/kernel_cas.rs#a_reference_with_no_readable_holder_is_read_by_every_project` | A live row that names no holder keeps its class for each project, its purge is told to each, and no project's ingest writes onto it. | unaudited |
| `crates/kernel/tests/kernel_cas.rs#a_damaged_class_governs_its_holders_next_reference_alone` | A class that is no text enters no fold of another project and fails none; its holder's next reference takes it as the strictest. | unaudited |
| `crates/kernel/tests/kernel_cas.rs#an_ended_reference_governs_a_live_row_of_no_readable_holder` | A project's ended stricter reference governs what it reads where the one live row names no holder; another project reads the row's own class. | unaudited |
| `crates/kernel/tests/kernel_cas.rs#a_repeat_tightens_the_rows_it_is_asked_about` | A stricter repeat is refused where the row is another project's; sent with no holder it tightens every row, and its receipt answers for the rows it tightened. | unaudited |
| `crates/kernel/tests/kernel_cas.rs#an_overwritten_reference_leaves_its_class_on_the_references_beside_it` | What a reference gave the project's other references stays with them once its address is overwritten, on either axis. | unaudited |
| `crates/kernel/tests/kernel_evidence_holder.rs#a_batch_folds_its_own_rows_by_the_holders_its_writer_named` | Two rows of one project in a batch share the strictest class, whichever comes first, and another project's row between them shares it with neither. | unaudited |
| `crates/kernel/tests/kernel_evidence_holder.rs#a_descriptor_folds_its_row_by_the_holder_that_the_commit_leaves` | A described row takes its project's class at the commit's end and nothing of another project's new row; a row that two projects' descriptors name keeps its class. | unaudited |
| `crates/kernel/tests/kernel_admission.rs#a_projects_class_restricts_what_its_record_rests_on_today` | A record's citation, its admitting observation and its source's restrict it by the class that its own project gave the bytes; another project's record on the same bytes is served. | unaudited |
| `crates/kernel/tests/kernel_admission.rs#an_admission_records_the_class_that_its_project_gave_the_observed_bytes` | An admission by an observation stores the class that the subject's project gave the observed bytes, and not another project's. | unaudited |
| `crates/daemon/tests/evidence_holder.rs#every_production_writer_leaves_a_row_whose_holder_is_read_back` | Each production writer names a holder that the store reads back, and a second project's earlier reference keeps its class behind each. | unaudited |
| `crates/daemon/tests/evidence_holder.rs#a_row_cut_short_takes_its_projects_class_with_its_descriptor` | A row that an earlier release left without its descriptor takes the class that its project gave the bytes once the next pass describes it. | unaudited |
| `crates/daemon/tests/kernel_routes/class_by_holder.rs#a_projects_class_hides_its_record_of_evidence_that_is_not_its_own` | A project's `secret` hides its record that rests on another project's row or on one with no holder, by its own row, its support and its admitting observation. | unaudited |
| `crates/daemon/tests/kernel_routes/class_by_holder.rs#a_record_that_rests_on_another_projects_evidence_follows_its_class` | A record that an earlier build let rest on another project's evidence follows that evidence's class, also when the other project tightens it later. | unaudited |
| `crates/daemon/tests/kernel_routes/class_by_holder.rs#the_automatic_surface_keeps_a_rule_against_another_holders_reference_and_loses_it_to_its_own` | An automatically served memory stays served under another project's stricter reference and leaves under its own project's. | unaudited |
| `crates/daemon/tests/kernel_routes/class_by_holder.rs#a_holder_cannot_lower_its_own_class` | On the routes, one principal's reference governs the project's other principals, and the class stands behind a laxer reference, a retirement and an erase; a kept batch verdict is not served again. | unaudited |
| `crates/daemon/tests/kernel_routes/class_by_holder.rs#an_ended_reference_governs_the_live_one` | On the routes, an ended stricter reference governs the project's live one on each axis. | unaudited |
| `crates/daemon/tests/kernel_routes/class_by_holder.rs#a_kept_verdict_is_its_own_projects` | A verdict that the batch keeps for one project is not served to another for the same candidate and digest. | unaudited |
| `crates/daemon/tests/portable_gateway/bytes_in_common.rs#another_holders_reference_changes_no_answer_and_writes_no_change` | Fifteen cells of a record, of which three are served in no state, and each Find and Read, on one data root equal those on a data root each, whatever the other workspace declares or does with its record; the control is held to a written table, and no `classify` change is written. | unaudited |
| `crates/daemon/tests/portable_gateway/class_in_workspace.rs#two_ids_and_two_directories_of_one_project_share_a_class` | Two workspace ids and two directories of one project share one class. | unaudited |
| `crates/daemon/tests/portable_gateway/class_in_workspace.rs#a_source_hides_by_its_own_memorys_class_alone` | Of two memories under one binding that hold the same bytes, each source hides by its own memory's class. | unaudited |
| `crates/daemon/tests/portable_gateway/class_in_workspace.rs#one_principals_secret_hides_anothers_record` | One principal's `secret` hides another principal's record of the same bytes in one workspace. | unaudited |
| `crates/daemon/tests/portable_gateway/class_in_workspace.rs#a_class_that_an_earlier_build_left_hides_the_old_record_and_the_next` | A class that an earlier build put onto a workspace's rows hides the old record and the workspace's next one on those bytes. | unaudited |

## Checks found by a search at this head that the record does not name

| Check | Asserted behavior | Status |
| --- | --- | --- |
| `crates/kernel/tests/kernel_proofs/obligations/o9_egress.rs#eligibility_matrix_is_exhaustive` | The matrix over references that name no holder, read over every holder's rows. | unaudited |
| `crates/kernel/tests/kernel_proofs/obligations/o9_egress.rs#eligibility_ignores_the_order_references_were_ingested_in` | Every ordering of a set of references owes the same decision. | unaudited |
| `crates/kernel/tests/kernel_proofs/obligations/o9_egress.rs#a_restrictive_reference_past_the_matrix_edge_still_governs` | A restrictive class behind more than three references of a holder still governs. | unaudited |
| `crates/kernel/tests/kernel_proofs/obligations/o9_egress.rs#expected_policy_never_widens_when_a_reference_joins_a_referenced_artifact` | The written policy itself never widens when a reference is added; it holds for the oracle, not for the store. | unaudited |
| `crates/kernel/tests/kernel_cas.rs#a_projects_own_rows_fold_to_the_strictest_on_each_axis` | The reader folds the project's own rows to the strictest on each axis, whichever the store lists first, and adds nothing of another project's. | unaudited |
| `crates/kernel/tests/kernel_cas.rs#a_project_whose_references_are_all_ended_reads_no_live_reference` | A project whose every reference has ended reads what it reads of bytes nobody holds, whatever another project's live reference says. | unaudited |
| `crates/kernel/tests/kernel_cas.rs#a_damaged_class_is_the_strictest_to_its_holder_and_nothing_to_another` | At the reader, a class that is no text is the strictest to its holder, live or behind a purge, and nothing to another. | unaudited |
| `crates/kernel/tests/kernel_cas.rs#a_tightening_asserted_while_no_reference_is_live_governs_the_next_one` | A class asserted while no reference is live governs the next reference; no holder is named. | unaudited |
| `crates/kernel/tests/kernel_cas.rs#a_classification_tightening_reaches_the_outbox_for_every_row_it_changes` | A tightening writes a change for every row it changes; no holder is named. | unaudited |
| `crates/kernel/tests/kernel_eligibility.rs#each_candidates_facts_and_verdict_are_those_of_its_digests_rows` | The batch's facts over every holder's rows and its verdict for one project, over two holders of one digest, a row with no holder and purged digests, each cell written by hand. | unaudited |
| `crates/kernel/tests/kernel_evidence_holder.rs#a_damaged_row_or_descriptor_names_no_holder` | A row or a descriptor whose two stored copies differ names no holder. | unaudited |
| `crates/kernel/tests/kernel_evidence_holder.rs#a_descriptor_whose_commit_is_missing_names_nobody` | A row beside a descriptor whose commit is gone is nobody's. | unaudited |
| `crates/kernel/tests/kernel_admission.rs#a_new_row_is_stored_at_the_class_that_its_project_gave_the_cited_bytes` | A decision and an observation that cite evidence of no readable holder are stored at the class that their scope's project gave the bytes, at an insert and at a correction. | unaudited |
| `crates/kernel/tests/kernel_admission.rs#an_approval_over_evidence_tightened_since_grants_nothing` | An approval that cites evidence of no readable holder supports neither a served record nor a new admission once its own project, or one of the set that its scope names, made the bytes `sensitive` or `secret`, and an approval that names such an approval loses its support with it; another project's class of them changes neither. The cases by project came with #2606, behind the base above. | unaudited |
| `crates/daemon/tests/portable_gateway/bytes_in_common.rs#two_projects_on_one_data_root_are_held_against_a_data_root_each` | About bytes that the other workspace alone holds, in each class and behind a purge, no answer differs from a data root each. | unaudited |
| `crates/daemon/tests/portable_gateway/class_in_workspace.rs#a_record_on_another_workspaces_evidence_follows_its_class` | Through a version 2 gateway, a record laid on another workspace's evidence is hidden once that workspace makes the bytes `secret`. | unaudited |
| `crates/daemon/tests/portable_gateway/class_in_workspace.rs#a_captured_memory_is_served_beside_its_messages_secret_bytes` | A captured memory's citation of its message does not hide it where the message's bytes are `secret`. | unaudited |
| `crates/daemon/tests/workspace_lifecycle/claims.rs#an_erase_takes_the_class_of_a_records_own_text_where_no_other_evidence_has_it` | An erase ends the class of a record's own text with its address, unless other evidence of the project names the bytes. | unaudited |
| `crates/daemon/tests/workspace_lifecycle/claims.rs#the_class_of_a_text_stays_with_its_last_record` | Of two records of one text, the class stays while one of them stands. | unaudited |
| `crates/daemon/tests/workspace_lifecycle/claims.rs#a_pending_erase_keeps_the_class_until_the_overwrite` | The class stands until the overwrite and no longer, whatever the erase has answered. | unaudited |
| `crates/daemon/tests/workspace_lifecycle/claims.rs#a_delete_takes_the_class_of_the_projects_own_texts` | The delete of a project's memory ends the class as the erase of its one record does. | unaudited |
| `crates/kernel/tests/kernel_proofs/obligations/o9_egress.rs#unknown_and_dereferenced_digests_allow_local_and_deny_remote`, `crates/kernel/tests/kernel_proofs/obligations/o9_egress.rs#the_first_reference_widens_remote_only_for_a_remote_allowed_normal_class`, `crates/kernel/tests/kernel_proofs/obligations/o9_egress.rs#tombstone_denies_before_any_reference_is_consulted` | The policy under the class: bytes with no reference, the first reference, and purged bytes. | unaudited |
| `crates/kernel/tests/kernel_cas.rs#tombstoned_is_told_to_a_project_that_held_the_bytes_alone`, `crates/kernel/tests/kernel_cas.rs#a_purge_is_told_to_no_project_whose_address_was_overwritten`, `crates/kernel/tests/kernel_cas.rs#a_purge_is_told_by_no_reference_whose_address_was_overwritten` | A purge is told to a project that held the bytes, by a reference that still names them, and to no other. | unaudited |
| `crates/daemon/tests/kernel_routes/asking_project.rs#bytes_the_project_does_not_hold_are_bytes_nobody_holds`, `crates/daemon/tests/claim_sources.rs#bytes_the_project_does_not_hold_are_bytes_nobody_holds`, `crates/daemon/tests/memory_reviewer_broker.rs#bytes_the_project_does_not_hold_are_bytes_nobody_holds` | Bytes that another project alone holds are answered as bytes that nobody holds, on the routes, for a claim's row and for a reviewer's run. | unaudited |
| `crates/kernel/tests/kernel_evidence_holder.rs#a_held_ingest_the_store_cannot_read_back_commits_nothing`, `crates/kernel/tests/kernel_evidence_holder.rs#only_a_writers_own_words_name_a_holder` | Who a holder is: an ingest whose holder the store cannot read back commits nothing, and a holder is read from the writer's own key or descriptor alone. | unaudited |
| `crates/kernel/src/admission.rs#policy_revision_matches_policy_content` | A digest pins the source sections that hold the fold, the holder's read and the view; `crates/kernel/src/cas/read.rs#egress_facts_tx` lies outside them. | unaudited |

## Production guards

None found as an assertion: `crates/kernel/src/cas/ingest.rs#fold_classes`,
`crates/kernel/src/cas/read.rs#egress_facts_tx` and
`crates/kernel/src/admission.rs#fold_given` hold no `assert!` and no
`debug_assert!`. Four refusals in the code path carry the rule, each
`unaudited`: the fold plans a write only for a row that is looser than the
class it is owed; the macro `crates/kernel/src/cas/ingest.rs#labels` reads a
label that is none of the policy's as the strictest;
`crates/kernel/src/evidence_holder.rs#check_holder` refuses a commit whose row
does not read back as its holder's; and
`crates/kernel/src/cas/ingest.rs#merge_replayed_classification_inner` refuses a
repeat whose row another project holds.

## Empty categories

- Property-based, fuzz or model-checked tests over holders and classes: none
  found. The matrix of `o9_egress.rs` is exhaustive over its stated domain and
  stops at three references.
- A check that races two holders' ingests of one digest: none found.
- A check that reads the rows' classes behind a refused or interrupted write of
  the fold: none found. `crates/kernel/tests/cas_fault_injection.rs` names no
  holder. Unit tests of `crates/kernel/src/cas/ingest.rs` refuse the `classify`
  statement, of ingests that name no holder, and read no class behind it.
  `crates/kernel/src/cas/ingest.rs#a_statement_of_the_ingest_keeps_the_class_of_the_engines_error`
  asserts the kind of the error, and the cause and the count of refused intent
  commits.
  `crates/kernel/src/cas/ingest.rs#a_corrupt_page_at_a_reservation_or_its_removal_replaces_the_writer`
  asserts the kind, the health member as it stood, the writer's replacement,
  the same ingest stored when it is sent again, and no reservation left or
  owed.
  `crates/kernel/src/cas/ingest.rs#a_replays_classification_commit_refused_for_a_failed_write_is_not_retriable`
  asserts the kind and that the refusal is not retriable. The tests that
  refuse a held write, in the row of a refused write of `fault-map.md`, read
  no class.
- A TypeScript check of the rule by holder: none found. The plugin's fake
  Kernel holds no artifact and answers no egress question.

## Suspiciously quiet areas

- A scope that names a set of projects: the serving view is checked for a
  record of two projects, but the fold at a write takes a project from an
  exact scope alone, and no check stores a row under a set and reads the class
  it was stored at.
