# uo-composition-revision-digests-exactly-the-rendered-rows

## Discovery trigger

Spec #1145 C3 and OQ3-12: the revision was the proposed identity component.

Record kind: existing behavior, reconstructed from the specification catalog and
re-verified at the trees the Evidence trail names.

## Evidence trail

A later change adds the `CHANGED_SINCE_STATED` element, whose lines tell what
became of rules that the block's own session stated. They are charged to the
budget ahead of the trim and enter its rows behind it
(`crates/daemon/src/canonical_memory.rs#telling`), which computes the revision
over the rows with them, and `crates/daemon/src/memory_render.rs#SECTIONS_AFTER_FACTS`
places them ahead of the `ALSO_IN_MEMORY` lines, the last of the digest's order. The passages on that element were read
at the change that adds them, and the numbered evidence stays at its heads.

References are verified at the #1157 branch tip, the commit that carries this
revision, except the last six of the ten unit tests named under Existing check and the
references into `canonical_memory.rs`: later changes added those tests, the
#1157 gate run covers none of them, and the definitions in that file are cited
by name and resolve in the current tree. That run held
`rows_past_the_memory_budget_are_neither_injected_nor_digested` with its
body of that tip, which predates the `ALSO_IN_MEMORY` element.

- `CanonicalMemorySnapshot::new` (through `with_row_handle` with object
  ids) seeds the hasher with `eidnara-project-memory-revision-v1` and hashes
  category plus rendered line per rendered row; under the numbered handle it
  hashes `row-handle:number` after the seed when the snapshot holds a row
  and, for a row whose line carries a handle, the id and the line without
  the number as two fields
  (`crates/daemon/src/canonical_memory.rs#with_row_handle`, read at the numbered
  block's own head, not at the gate run above; regressions
  `a_block_of_ids_keeps_the_revision_of_its_literal_fields`
  (`crates/daemon/src/canonical_memory.rs#a_block_of_ids_keeps_the_revision_of_its_literal_fields`),
  `a_numbered_revision_tells_an_id_from_the_text_after_it`
  (`crates/daemon/src/canonical_memory.rs#a_numbered_revision_tells_an_id_from_the_text_after_it`),
  `each_input_of_a_numbered_revision_moves_it`
  (`crates/daemon/src/canonical_memory.rs#each_input_of_a_numbered_revision_moves_it`) and
  `a_numbered_read_serves_the_same_objects_under_another_revision`
  (`crates/daemon/src/canonical_memory.rs#a_numbered_read_serves_the_same_objects_under_another_revision`)), in the digest's own order: the `NAMED_FILES` rows in the
  supplied order, each line up to its last-change clause
  (`named_files::revised_part`), the positive-category rows in object-id
  order across their categories, rows of one id in category order, then the
  `CURRENT_WORK` rows, the lines of the `CHANGED_SINCE_STATED` element, and those of
  the `ALSO_IN_MEMORY` element, each in the supplied order (`crates/daemon/src/canonical_memory.rs#with_row_handle`).
- The rows other than those of the `CHANGED_SINCE_STATED` element come from the
  injectable snapshot, trimmed to the memory budget before rendering (`injectable_snapshot_with`
  (`crates/daemon/src/canonical_memory.rs#injectable_snapshot_with`)).
- The spec cited the `fn` lines of the first four tests named under Existing
  check, and the production code was not cited. The fifth covers the order
  of the `CURRENT_WORK` rows, the sixth the `NAMED_FILES` rows and how
  the two sections interleave, the seventh the last-change clause, the
  eighth two rows of one id, and the ninth the lines of the `ALSO_IN_MEMORY`
  element, which enter the revision and name no served object.

- Guarantee under test: The composition revision is a digest over the
  rendered rows, which are those the token-budget trim kept and the
  lines of the `CHANGED_SINCE_STATED` element, in the digest's own order: the
  `NAMED_FILES` rows in the supplied order, each line up to its last-change
  clause, the positive-category rows sorted by object id across their
  categories, rows of one id in category order, then the `CURRENT_WORK` rows
  in the supplied order, then the lines of the `CHANGED_SINCE_STATED` element and
  those of the `ALSO_IN_MEMORY` element, each in the supplied order. The last-change clause of a `NAMED_FILES` line reads
  the work tree when the block is composed and is no input of the digest.
- Existing check: `revision_changes_only_when_the_rendered_inputs_change`
  (`crates/daemon/src/canonical_memory.rs#revision_changes_only_when_the_rendered_inputs_change`);
  `rows_the_renderer_drops_do_not_move_the_revision`
  (`crates/daemon/src/canonical_memory.rs#rows_the_renderer_drops_do_not_move_the_revision`);
  `bytes_past_the_render_cap_do_not_move_the_revision`
  (`crates/daemon/src/canonical_memory.rs#bytes_past_the_render_cap_do_not_move_the_revision`);
  `rows_past_the_memory_budget_are_neither_injected_nor_digested`
  (`crates/daemon/src/canonical_memory.rs#rows_past_the_memory_budget_are_neither_injected_nor_digested`);
  `the_revision_reads_the_current_work_section_in_the_supplied_order`
  (`crates/daemon/src/canonical_memory.rs#the_revision_reads_the_current_work_section_in_the_supplied_order`);
  `the_revision_reads_the_named_files_in_the_supplied_order`
  (`crates/daemon/src/canonical_memory.rs#the_revision_reads_the_named_files_in_the_supplied_order`);
  `the_revision_leaves_out_a_named_files_last_change`
  (`crates/daemon/src/canonical_memory.rs#the_revision_leaves_out_a_named_files_last_change`);
  `rows_of_one_id_enter_the_revision_in_category_order`
  (`crates/daemon/src/canonical_memory.rs#rows_of_one_id_enter_the_revision_in_category_order`);
  `the_element_is_served_as_no_object_and_enters_the_revision`
  (`crates/daemon/src/canonical_memory.rs#the_element_is_served_as_no_object_and_enters_the_revision`);
  `the_lines_on_changed_rules_enter_the_revision_and_serve_no_object`
  (`crates/daemon/src/canonical_memory.rs#the_lines_on_changed_rules_enter_the_revision_and_serve_no_object`),
  which holds the other rows still under both handles. Status: unaudited.

## Failure scenario

A renderer change that drops a row without changing the digest inputs would
leave the revision equal while the bytes differ. The last-change clause of a
`NAMED_FILES` line is such a difference by design: two blocks that differ in
it alone share a revision, and a session keeps the block its last
composition rendered.

## Timing windows and dependencies

None.

## What a test must construct

The ten unit tests already construct each input class.

Required faults and enabling state: Snapshots that differ only in rows the
renderer drops, bytes past the render cap, rows past the memory budget, the
order of the `CURRENT_WORK` rows, the presence and order of the
`NAMED_FILES` rows, the last-change clause of a `NAMED_FILES` line, the
input order of two rows of one id in two categories, or the presence,
wording, and order of the `ALSO_IN_MEMORY` and the `CHANGED_SINCE_STATED`
lines.

## Investigation log

### Q: Is a composition revision from `DefaultHasher` stable across toolchain releases?

- Sources examined: the specification (#1145) open questions and the code cited above.
- Findings: The `DefaultHasher` output is unspecified across toolchain releases;
  #1154 resolves OQ3-12 by keying the record on `served_set_digest` and storing
  the revision as an informational column.
- Missing evidence: none beyond what the question names.
- Conclusion: resolved with answer - see the question text.
