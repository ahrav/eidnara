# p5dep-domain-decision-read-matches-domain-and-kind-in-sql

HEAD `3a3b916b7`; the `admission.rs`, `read.rs`, `canonical_memory.rs`,
`memory_capture.rs`, and `kernel_canonical_read.rs` references are
re-verified at the #1209 branch tip. Surface S2.

## Discovery trigger

Plan R2 names `visible_domain_decisions_as_of_in_scope(Surface::ExplicitSearch,
tip, "memory", Some(ScopeTermFilter {..}))` as the candidate-set read. The
doc comment at `crates/kernel/src/admission.rs:3406-3408` claims the domain
and kind are matched in SQL "before any row is read, so rows of other domains
are neither decoded nor counted against a caller's bounds, and a corrupt row
outside the domain never fails this read." Lens: protocol contracts; C4.

## Evidence trail

- `admission.rs:3409-3423`: the public method passes
  `ServedSelection::DomainDecisions(domain_id)` to `visible_selected_as_of`.
- `admission.rs:3900-3916` `ServedSelection` variants: `All`, `Page(i64)`
  (the chunk read's statement, bound as `:created_at_or_before`),
  `Named(&str)` (JSON array bound as `:ids`), `DomainDecisions(&str)` (bound
  as `:domain_id`). "Each variant is its own prepared statement, so its
  predicate is one the planner can serve from an index."
- `admission.rs:4013-4037` `ids_predicate`: for `DomainDecisions`,
  `"o.domain_id=:domain_id AND o.object_kind='decision' AND"`, prepended to
  the `WHERE` clause at `:4114`.
- `admission.rs:4032-4046`: for `DomainDecisions` the joins omit
  `observations` and use `dec.scope_id` / `dec.evidence_id` directly, so the
  statement reads only decision rows.
- `admission.rs:4249-4257`: four `LazyLock<String>` statement texts, one per
  shape, so `prepare_cached` reuses them.
- `admission.rs:3443-3465` `visible_selected_as_of`: reads in one
  snapshot through `read_snapshot_with`, filters `Hidden`, sorts by `object_id`.
- Daemon re-check: `crates/daemon/src/kernel_routes/read.rs:110-117`
  `RowSelection::keeps` re-checks `object_kind == "decision" && domain_id ==
  domain_id` on each returned row ("Applied in the kernel query as well;
  `keeps` re-checks each returned row", `:104`).
- Tests: `crates/kernel/tests/kernel_canonical_read.rs:228`
  `the_domain_selection_equals_the_filtered_full_read`; `:432`
  `the_domain_selection_reads_no_row_of_another_domains_payload_pressure`;
  `:404` `the_domain_selection_reaches_a_target_past_the_row_cap_of_the_unfiltered_order`;
  in-module `admission.rs:7368-7376` reads `"memory"` after a reopen.

## Failure scenario

If the domain predicate were applied in Rust after decoding, a corrupt row in
the `harness-capture` domain (where P5's own descriptors live) would fail the
`memory` read with `CorruptCanonicalRow`, and the P5 pass would do work
proportional to the whole store rather than the domain. If the kind predicate
were dropped, scope and observation rows of the `memory` domain would enter
the candidate set and the P5 summary lookup would fail on them.

## Timing windows and dependencies

Single read snapshot; the tip is captured with the rows. No lock beyond the
reader.

## What a test must construct

- Decisions in `memory` and in another domain at one snapshot; assert set
  equality between the domain read and the filtered full read (existing).
- A row in the other domain with an undecodable payload or a missing registry
  row; assert the `memory` domain read is `Ok` (existing test does this
  through payload pressure; a corruption variant would strengthen it).
- A `memory`-domain observation and scope object; assert they are absent from
  the domain read.

## Investigation log

### Q: Is there any production caller besides `kernel.read` consumers?

- Sources examined: grep for `visible_domain_decisions_as_of_in_scope`
  across `crates/`.
- Findings: two non-test callers.
  `crates/daemon/src/kernel_routes/read.rs:524`, in `read_visible_page`, is
  reached through `read_visible_within` from `crates/daemon/src/memory_capture.rs:4113-4120` and
  through `read_visible` from tests. `crates/daemon/src/kernel_routes/read.rs:415`,
  in `domain_decisions_in_serving_order`, is reached from
  `canonical_memory.rs:334`. The `kernel.read` route reaches neither.
- Missing evidence: none.
- Conclusion: resolved; P5 would be the second direct caller.
