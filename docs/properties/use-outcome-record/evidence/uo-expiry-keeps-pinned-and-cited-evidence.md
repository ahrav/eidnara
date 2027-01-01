# uo-expiry-keeps-pinned-and-cited-evidence

## Discovery trigger

Spec #1145 K2.

Record kind: existing behavior, reconstructed from the specification catalog and
re-verified at this branch tip.

## Evidence trail

References were first verified at the #1157 branch tip (the commit that adds
this file; its parent is `d85de937b`) and are re-verified at the #1162 branch
tip.

- Pin predicate: `crates/kernel/src/local_file.rs#EXPIRED_UNPINNED_SQL`. It
  counts two kinds of `capture_pins` alone, a MemoryReviewer's execution hold and
  its review hold
  (`crates/kernel/src/memory_reviewer_hold.rs#MEMORY_REVIEWER_EXECUTION_HOLD_KIND`,
  `crates/kernel/src/memory_reviewer_hold.rs#MEMORY_REVIEWER_REVIEW_HOLD_KIND`),
  as the query of the captures behind their last citation does
  (`crates/kernel/src/source_descriptor.rs#captures_past_their_last_citation`).
  A pin of any other kind keeps no row: `source_hold`, which a search
  projection takes over what it is built from
  (`crates/kernel/src/source_hold.rs#SOURCE_HOLD_KIND`), and `backup` need
  the artifact's file alone, which the collector keeps while an unreleased pin of any
  kind names evidence of its bytes (`crates/kernel/src/cas/gc.rs#is_pinned`).
- Citation predicate: `crates/kernel/src/slice/write.rs#EVIDENCE_CITED_SQL`.
- The use-outcome citation predicate keys liveness on the citing row's subject
  the same way (`crates/kernel/src/use_outcome.rs:178`).

- Guarantee under test: Capture expiry keeps evidence a live MemoryReviewer hold
  pins and evidence another live row cites, and no other hold keeps evidence past
  its deadline.
- Existing check:
  `harness_capture_expiry_keeps_held_and_cited_evidence_and_drains_in_pages`
  (`crates/daemon/tests/harness_sources.rs#harness_capture_expiry_keeps_held_and_cited_evidence_and_drains_in_pages`);
  `retiring_evidence_invalidates_uncited_evidence_and_refuses_cited_evidence`
  (`crates/kernel/tests/kernel_source_descriptors.rs:1895`);
  `a_capture_pinned_after_it_was_selected_for_expiry_is_kept`
  (`crates/kernel/src/local_file.rs#a_capture_pinned_after_it_was_selected_for_expiry_is_kept`);
  `a_harness_capture_pinned_after_it_was_selected_for_expiry_is_kept`
  (`crates/kernel/src/local_file.rs#a_harness_capture_pinned_after_it_was_selected_for_expiry_is_kept`);
  `a_message_past_its_30_days_ends_under_the_hold_of_a_search_projection`
  (`crates/daemon/tests/workspace_lifecycle/evidence.rs#a_message_past_its_30_days_ends_under_the_hold_of_a_search_projection`).
  Status: unaudited.

## Failure scenario

Evidence retired under a live citation would leave the citing row dangling.
Evidence that a search projection's hold kept would never end: each start of the
daemon takes a new hold, which can last as long as the evidence's own 30 days.

## Timing windows and dependencies

Between selection and the retiring commit.

## What a test must construct

The existing tests.

Required faults and enabling state: An expired capture cited by a live
observation; one pinned by a live MemoryReviewer hold; one that a live source
hold and a live backup's pin name.

## Investigation log

### Q: Gap G5

- Sources examined: the specification (#1145) open questions and the code cited above.
- Findings: Gap G5: every retention class a writer stores is a compiled
  constant? `harness_capture`, `curator_capture`, and `use_outcome_capture` are
  constants; `canonical` has no Rust constant (spec correction at #1154
  ticketing). Unresolved, needs an owner decision on a `canonical` constant
  (needs human input).
- Missing evidence: an owner decision or the named read.
- Conclusion: needs human input.
