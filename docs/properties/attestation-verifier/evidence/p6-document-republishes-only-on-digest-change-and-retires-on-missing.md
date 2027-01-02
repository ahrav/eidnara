# p6-document-republishes-only-on-digest-change-and-retires-on-missing

## Discovery trigger

The specification's Property Catalog ([#1169](https://github.com/ahrav/eidnara/issues/1169)), surface S5. Existing behavior at the branch tip; its existing checks are `unaudited`.

## Evidence trail

`crates/daemon/src/source_capture_tests.rs#a_configured_document_is_one_lineage_whose_edits_supersede_and_removal_retires`, `crates/daemon/src/source_capture_tests.rs#a_missing_document_retires_only_the_captures_own_lineage`, `crates/daemon/src/source_capture_tests.rs#a_renamed_document_retires_the_old_path_and_publishes_the_new`, `crates/daemon/src/source_capture_tests.rs#unreadable_documents_are_counted_and_retire_nothing`, and `crates/daemon/src/source_capture_tests.rs#every_stale_lineage_of_a_path_retires_before_the_current_one_publishes` cover each clause but two. That a stale row retires first is shown for one lineage by a worker's panic between the two steps, in `crates/daemon/src/source_capture_tests.rs#a_crash_between_retire_and_publish_leaves_no_live_row_and_the_next_pass_publishes`; the test of several lineages shows that each ends, and not the order. The list's clause, `crates/daemon/src/source_capture_tests.rs#a_document_taken_off_the_list_retires_with_its_evidence`, `crates/daemon/src/source_capture_tests.rs#an_emptied_list_retires_every_captured_document` and `crates/daemon/src/source_capture_tests.rs#a_failed_derivation_still_ends_a_document_off_the_list` cover since [#2363](https://github.com/ahrav/eidnara/issues/2363). The maintenance pass's clause, `crates/daemon/src/source_capture_tests.rs#a_maintenance_pass_ends_a_document_off_the_list_in_every_project`, `crates/daemon/src/source_capture_tests.rs#only_a_list_that_the_user_wrote_ends_a_document_in_a_maintenance_pass`, `crates/daemon/src/source_capture_tests.rs#a_list_that_grows_ahead_of_an_end_keeps_the_copy`, `crates/daemon/src/source_capture_tests.rs#a_row_that_ended_since_the_pass_chose_it_is_left`, `crates/daemon/src/source_capture_tests.rs#a_restore_behind_the_choice_of_a_row_leaves_the_restored_history`, `crates/daemon/src/source_capture_tests.rs#a_walk_goes_on_behind_the_page_it_stopped_at`, `crates/daemon/src/source_capture_tests.rs#a_row_that_fails_its_checks_holds_no_other_copy_back` and `crates/daemon/src/source_capture_tests.rs#the_maintenance_loop_ends_documents_off_the_list_and_idles_behind_it` cover since [#1324](https://github.com/ahrav/eidnara/issues/1324).

## Failure scenario

An unreadable document retires its descriptor and every decision citing it turns unverifiable.

## Timing windows and dependencies

A document edited or removed between passes, or its path taken off the list ahead of a pass that composes its prompt block anew. The maintenance pass reads the list again ahead of each retirement and waits at most 250 ms for the store's writer behind that read; a list that changes between the two is met by the next pass alone.

## What a test must construct

Each document state across two passes.

## Investigation log

### Q: Do the cited references exist at the branch tip under the cited names?

- Sources examined: every `path:line` in the record, read at the branch that adds this part.
- Findings: Each cited line is the first line of the named test, function, or constant, or the named line inside it.
- Missing evidence: none.
- Conclusion: resolved with answer.
