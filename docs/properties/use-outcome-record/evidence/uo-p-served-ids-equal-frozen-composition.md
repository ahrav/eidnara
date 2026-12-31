# uo-p-served-ids-equal-frozen-composition

<!-- line anchors: pinned -->

D83 adds a non-HARD freeze for a folding child's initial or rebuilt block.
It uses the same `crates/daemon/src/transform.rs#freeze_project_memory` and
commit gate. A serve uses the ids of that frozen composition, not the ids
of a later read. The numbered evidence below stays at its recorded heads.

A later change adds the `CHANGED_SINCE_STATED` element. Its lines name rules of
the block's own session that the store serves no more, and no line of it
delivers one: `crates/daemon/src/memory_render.rs#delivers_an_object` leaves
the element out, and `object_rows` with it.

## Discovery trigger

Spec #1145 C4.

Record kind: new obligation activated by #1155.

## Evidence trail

References are verified at the #1157 branch tip, the commit that carries this
revision, except the `canonical_memory.rs` and `transform.rs` lines of this
trail and the tests
`the_element_is_served_as_no_object_and_enters_the_revision` and
`the_lines_on_changed_rules_enter_the_revision_and_serve_no_object`: later changes added them,
the #1157 gate run covers neither, and the first and
those lines were read at `70f28772b`. That run held
`rows_past_the_memory_budget_are_neither_injected_nor_digested` with its
body of that tip, which predates the `ALSO_IN_MEMORY` element.

- Ids: the rendered rows of `CanonicalMemorySnapshot::new` that deliver a
  stored object, ascending
  (`served_ids` (`crates/daemon/src/canonical_memory.rs:105`)). The lines of
  the `ALSO_IN_MEMORY` element name a kind of entry and no stored object, and
  those of the `CHANGED_SINCE_STATED` element deliver none, so `object_rows`
  leaves both out.
- Freeze marker: every freeze site calls `freeze_project_memory`
  (`freeze_project_memory` (`crates/daemon/src/transform.rs:630`)), which
  assigns the composition and reports the freeze
  (`crates/daemon/src/transform.rs:3150`, `crates/daemon/src/transform.rs:4779`,
  `crates/daemon/src/transform.rs:4934`).

- Guarantee under test: The stored decision set equals, as a set, the object ids
  of the snapshot rows that deliver a stored object, which are the rendered
  rows outside the `ALSO_IN_MEMORY` and the `CHANGED_SINCE_STATED` element, of
  the composition the same fold persisted.
- Existing check:
  `a_hard_fold_records_its_frozen_composition_once_per_served_set`
  (`crates/daemon/src/use_outcome_writer_tests.rs:70`);
  `a_dispute_between_folds_records_the_next_served_set_without_it`
  (`crates/daemon/src/use_outcome_writer_tests.rs#a_dispute_between_folds_records_the_next_served_set_without_it`);
  `the_served_set_digest_names_the_rendered_ids_and_not_their_bytes`
  (`crates/daemon/src/canonical_memory.rs:1772`);
  `rows_past_the_memory_budget_are_neither_injected_nor_digested`
  (`crates/daemon/src/canonical_memory.rs:2173-2174`);
  `the_element_is_served_as_no_object_and_enters_the_revision`
  (`crates/daemon/src/canonical_memory.rs:2635`);
  `the_lines_on_changed_rules_enter_the_revision_and_serve_no_object`
  (`crates/daemon/src/canonical_memory.rs#the_lines_on_changed_rules_enter_the_revision_and_serve_no_object`);
  `a_fold_whose_boundary_read_fails_after_its_commit_records_its_serve`
  (`crates/daemon/src/use_outcome_writer_tests.rs#a_fold_whose_boundary_read_fails_after_its_commit_records_its_serve`);
  Kernel half:
  `duplicate_and_malformed_serves_are_refused_without_rows`
  (`crates/kernel/tests/kernel_use_outcome.rs:215`),
  `session_roles_round_trip_and_the_served_set_digest_is_order_free`
  (`crates/kernel/tests/kernel_use_outcome.rs:812`). Status: unaudited.

## Failure scenario

Ids drawn from a later read.

## Timing windows and dependencies

None.

## What a test must construct

#1155.

Required faults and enabling state: A read trimmed by the token budget; a CAS
retry.

## Investigation log

### Q: Does any open question remain for this record?

- Sources examined: the specification catalog entry, the code and tests cited above.
- Findings: the cited code and tests agree with the guarantee at the trees
  the Evidence trail names.
- Missing evidence: none for the guarantee as stated.
- Conclusion: resolved with answer - no open question.
