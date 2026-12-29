# p6-document-republishes-only-on-digest-change-and-retires-on-missing

## Discovery trigger

The specification's Property Catalog ([#1169](https://github.com/ahrav/eidnara/issues/1169)), surface S5. Existing behavior at the branch tip; its existing checks are `unaudited`.

## Evidence trail

`crates/daemon/src/source_capture_tests.rs#a_configured_document_is_one_lineage_whose_edits_supersede_and_removal_retires`, `crates/daemon/src/source_capture_tests.rs#a_missing_document_retires_only_the_captures_own_lineage`, `crates/daemon/src/source_capture_tests.rs#a_renamed_document_retires_the_old_path_and_publishes_the_new`, `crates/daemon/src/source_capture_tests.rs#unreadable_documents_are_counted_and_retire_nothing`, and `crates/daemon/src/source_capture_tests.rs#every_stale_lineage_of_a_path_retires_before_the_current_one_publishes` cover each clause but the list's, which `crates/daemon/src/source_capture_tests.rs#a_document_taken_off_the_list_retires_with_its_evidence` and `crates/daemon/src/source_capture_tests.rs#a_failed_derivation_still_ends_a_document_off_the_list` cover since [#2363](https://github.com/ahrav/eidnara/issues/2363).

## Failure scenario

An unreadable document retires its descriptor and every decision citing it turns unverifiable.

## Timing windows and dependencies

A document edited or removed between passes.

## What a test must construct

Each document state across two passes.

## Investigation log

### Q: Do the cited references exist at the branch tip under the cited names?

- Sources examined: every `path:line` in the record, read at the branch that adds this part.
- Findings: Each cited line is the first line of the named test, function, or constant, or the named line inside it.
- Missing evidence: none.
- Conclusion: resolved with answer.
