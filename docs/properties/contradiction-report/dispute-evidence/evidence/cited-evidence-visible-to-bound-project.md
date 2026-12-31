# cited-evidence-visible-to-bound-project

## Discovery trigger

Plan P4 rule A3 requires a cited `evidence_id` to be "visible to the
caller's project scope". At `3a3b916b7` evidence objects carried no scope
and the route's only scope mechanism answered `NotFound` for every
evidence object (record `evidence-objects-carry-no-scope-and-fail-scoped-lookup`
in [`../../disposition-path/catalog.md`](../../disposition-path/catalog.md)).
The specification recommended visibility through a scoped citer
([`../open-questions.md`](../open-questions.md) Q1); PR A implements that
definition.

## Evidence trail

- `Envelope::evidence_cited_in` offers its predicate the scope ids of the
  live decisions, observations, and asserted edges whose `evidence_id` is
  the row, and of the live decisions whose events cite it, each distinct
  scope at most once, and stops at the first scope the predicate accepts
  (`crates/kernel/src/envelope.rs#evidence_cited_in`).
- The SQL is a `UNION ALL` of four selects, each filtering
  `invalidated_commit_seq IS NULL` on the citer (the decision for the
  event branch) and `scope_id IS NOT NULL`, read in storage order. After the first refused scope the walk reruns
  the query with that scope excluded (`scope_id IS NOT ?2`), so its rows
  stay inside SQLite; later refused scopes are skipped as their rows
  arrive.
- `require_visible_evidence` passes `ScopeFilter::matches` for the bound
  project as the predicate and answers `NotFound` when no offered scope
  passes (`crates/daemon/src/kernel_routes/commit.rs:749-764`).
  `ScopeFilter` is the same algebra `kernel.read` serves rows with
  (`commit.rs:677-681`).
- Every refusal case (unknown, retired, uncited, unscoped-only,
  cited by other projects' rows alone) answers the one name `not_found`, as
  an unknown id does
  (`crates/daemon/src/kernel_routes/commit.rs#require_visible_evidence`). The
  check reads the citers and not the holder, so a live citation of another
  project's evidence that an earlier build took lets a dispute name it.
- The walk offers every citing scope until one passes, so neither the
  order scope ids sort in nor the order citers were written in decides the
  answer; the seeded model test checks this over interleaved citers
  (`crates/kernel/tests/kernel_slice.rs:2428`).
- `apply` runs an envelope's operations in order in one transaction
  (`crates/daemon/src/kernel_routes/commit.rs#apply`), so a citer inserted earlier in the envelope is
  visible to the dispute's read.
- Decision events reach the citing set through the review acceptance
  path: `append_decision_citations`
  (`crates/kernel/src/slice/write.rs:251`) is called only by `admit` in
  `crates/kernel/src/review_acceptance.rs:1093`, which runs for the create
  and revise settlements (`:1004`, `:1074`) reached from
  `accept_review_proposal` in
  `crates/daemon/src/memory_reviewer/settlement.rs:1128`. The support list
  is sorted and deduplicated first (`review_acceptance.rs:628-629`).
  Portfolio gap G4; read, not changed.

## Failure scenario

Project P's client learns evidence id E from project Q and files a
dispute in P citing E. If the route accepted any live id, the dispute
would attach Q's evidence to P's finding, and the answer (`available`
versus `not_found`) would reveal that E exists.

## Timing windows and dependencies

- The only citer of E in P is retired between the client's read and the
  commit. The read runs inside the writer transaction, as in
  `cited-evidence-live-at-dispute-commit`, so the commit sees the
  retirement.
- The scope verdict depends on stored scope terms read through
  `envelope.scope_terms` inside the same transaction (`commit.rs:755-757`).
- The sequential form (preview answers `available`, the only project
  citer retires, the commit answers `not_found` with nothing written) is
  constructed by
  `a_dispute_previewed_while_its_evidence_was_visible_is_judged_again_at_commit`
  (`crates/daemon/tests/kernel_routes.rs:6424`).

## What a test must construct

- Two projects bound in one store; evidence cited only by the other
  project's decision: `not_found`, nothing written. Constructed in
  `a_dispute_citing_unusable_evidence_is_not_found_and_writes_nothing`
  (`crates/daemon/tests/kernel_routes.rs:5803`) with `bind_project("project-b")`.
- Evidence cited only by an unscoped decision, and evidence nothing cites:
  `not_found`. Constructed in the same test.
- Evidence cited by a decision of the bound project: lands. Constructed by
  `project_evidence` in `kernel_routes.rs:5725`.
- Kernel read: an unscoped citer and a retired citer offer no scope; an
  observation and a decision event (through a live decision) offer theirs;
  each scope is offered once and the walk stops at the first accepted one.
  Constructed by
  `evidence_cited_in_offers_each_live_citing_scope_once_and_stops_at_the_first_accepted`
  (`crates/kernel/tests/kernel_slice.rs:2336`). The same answers over
  seeded interleavings of all three citer kinds, live and retired, for
  every accepted scope set: constructed by
  `evidence_cited_in_matches_the_citation_model_under_seeded_citers`
  (`:2252`).
- Evidence cited by the bound project and by a foreign scope that sorts
  first: lands; evidence cited by two foreign decisions written before
  the bound project's decision: lands; evidence cited only by the foreign
  scope: `not_found`.
  Constructed by
  `a_dispute_judges_every_citer_and_both_evidence_fields_together`
  (`kernel_routes.rs:6293`).
- An `insert_decision` citing uncited evidence earlier in the dispute's
  envelope: lands; the same dispute alone: `not_found`. Constructed by
  `crates/daemon/tests/kernel_routes.rs#an_insert_citing_evidence_makes_it_citable_later_in_the_same_commit`.
- Not constructed: an asserted-edge citer. The `asserted_edges` branch of
  the SQL (`crates/kernel/src/envelope.rs#evidence_cited_in`) is read, not
  exercised, and no Rust code under `crates/` writes `asserted_edges`, so
  the arm has no production writer either.

## Investigation log

### Q: Is evidence cited only by unscoped rows ever citable?

- Sources examined: the SQL filter `scope_id IS NOT NULL`
  (`crates/kernel/src/envelope.rs#evidence_cited_in`); the route test's unscoped case.
- Findings: no; it answers `not_found`.
- Missing evidence: an owner decision on whether that is intended.
- Conclusion: needs human input.

### Q: Which callers append decision-event citations (G4)?

- Sources examined: `git grep append_decision_citations` at the PR A tip.
- Findings: one definition (`write.rs:251`, `pub(crate)`) and one caller
  (`review_acceptance.rs:1093`); the public single-event append
  (`write.rs:219`) has callers only in tests.
- Missing evidence: none for the inventory.
- Conclusion: resolved with answer: review acceptance is the only
  production path that creates decision-event citers.

### Q: Can a client make evidence citable through the route's own inserts (portfolio G1)?

- Sources examined: the `evidence_id` fields of `insert_decision` and
  `insert_observation` (`crates/daemon/src/kernel_routes/commit.rs`);
  `crates/kernel/src/slice/write.rs#require_parents`; the two tests named
  below.
- Findings: yes, for evidence that its project holds and for evidence whose
  row names no readable holder. An insert that cites evidence
  another project holds answers as one that cites an id never written, and
  so does one that cites evidence which live scoped rows cite, none of
  which the route reads
  (`crates/daemon/src/kernel_routes/commit.rs#hide_citations_outside`;
  `crates/daemon/tests/kernel_routes/asking_project.rs#a_record_cites_a_reference_of_its_own_holder_alone`). Any other live id
  the inserts accept. The test
  `an_insert_citing_evidence_makes_it_citable_later_in_the_same_commit`
  refuses a dispute citing uncited live
  evidence with `not_found`, then lands one envelope holding an
  `insert_decision` citing that evidence and the dispute, with the id on
  the row. Under the resolved OQ4-3 definition, evidence is citable once
  this project cites it, in the same envelope included.
- Missing evidence: an owner decision on whether visibility means
  "already cited by this project" or "citable by this project".
- Conclusion: needs human input.

### Q: Is the citing-row read bounded?

- Sources examined: `Envelope::evidence_cited_in`
  (`crates/kernel/src/envelope.rs#evidence_cited_in`); the citing tables' indexes in
  `crates/kernel/src/schema.rs`; [`../open-questions.md`](../open-questions.md)
  Q1, which recommends a bounded scan.
- Findings: at `511cd6d73` a sorted `UNION` read every live scoped row
  citing the id inside the writer transaction. The walk now stops at the
  first scope the filter accepts, so an accepted dispute whose project
  citer is read first reads one citing row however many rows cite the id.
  A refused dispute, and one whose project citer follows refused citers,
  still visit every live citer: decisions, observations, decision events,
  and asserted edges index `evidence_id` alone, so each citer costs a
  table seek to read its scope and liveness. Rows under the first refused
  scope are skipped inside SQLite.
- Missing evidence: an owner decision on an index over
  `(evidence_id, scope_id)` for live rows, which would bound the walk by
  the number of distinct citing scopes.
- Conclusion: resolved with answer: the walk stops at the first accepted
  scope and a refusal is linear in live citers; a tighter bound is a
  Kernel schema decision. (needs human input)
