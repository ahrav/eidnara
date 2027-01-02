# uo-served-rows-are-the-frozen-m0-rows-between-hard-folds

<!-- line anchors: pinned -->

## Dated note (2026-12-26, D83)

This is a primary replay property, not a claim that only a HARD can freeze
m0. A folding child can freeze at the first kept pass or at a nonempty
rebuild: behind a proved withdrawal, for another project, or for a block
stored without one. The delivery switch can remove the block. A
replay names the composition of the bytes actually frozen and served.
The historical test below uses a primary, not the child's first pass.

## Discovery trigger

Spec #1145 surface S1: the record writer (#1155) stores the ids of the frozen
composition, so the served rows between folds must be that composition.

Record kind: existing behavior, reconstructed from the specification catalog and
re-verified at this branch tip.

## Evidence trail

References are verified at the #1157 branch tip, the commit that carries this
revision.

- The additive engine composes m0 from the pinned read inside its HARD arm and
  assigns the composition at `crates/daemon/src/transform.rs:3143`.
- Soft and Defer passes keep the frozen m0 unit and the stored
  `meta.project_memory`; the response field `project_memory` is read from meta
  (`apply_additive_only` (`crates/daemon/src/transform.rs:2871`)).
- A folding pass of a route whose memory or automatic injection is off that defers while
  `crates/daemon/src/transform.rs#memory_disable_due` holds keeps both as well,
  and serves neither: its answer holds an m0 without memory and no
  `project_memory`
  (`crates/daemon/src/transform/memory_epoch.rs#a_pass_with_memory_off_that_defers_serves_no_memory`).
- A folding pass, a deferral or a SOFT, where the stored m0 may be another project's
  (`crates/daemon/src/transform.rs#m0_may_be_of_another_root`) keeps both as
  well. Its answer holds an m0 composed from its own read, and `project_memory`
  names that read
  (`crates/daemon/src/transform/deferred_notes.rs#a_deferred_answer_names_the_memory_read_of_the_m0_that_it_serves`).
  A use-outcome serve is written for those rows, also where the pass commits nothing. For another principal than the
  frozen unit was composed for, a commit takes the block out of it and clears the stored record
  (`crates/daemon/src/transform.rs#disown_foreign_memory`), and no such answer holds memory until a pass rebuilds m0.
- Each other pass still reads the Kernel (`project_memory_read`
  (`crates/daemon/src/lib.rs:5590`)), and one whose memory or automatic injection is off
  does not; the read feeds only the m1 revision
  signal, and a changed revision requests a HARD fold
  (`project_memory_revision_change_requests_a_hard_fold`
  (`crates/daemon/src/transform.rs:14092`)).
- Correction: the spec cited `transform.rs` line 13972, which at this tip lies inside
  the test
  `withheld_canonical_read_composes_no_block_and_differs_from_empty_memory`; the
  production sites are the composition assignments named above.

- Guarantee under test: Between two HARD folds of a session, the served
  `<project-memory>` rows are the composition frozen into session meta at the
  last HARD fold (m0), not the result of a later Kernel read. Of the two
  passes named above, the one with memory or automatic injection off serves no such row, and that of another
  root serves those of its own read.
- Existing check:
  `transform_composes_project_memory_from_canonical_rows_and_observes_absence`
  (`crates/daemon/tests/transform_canonical_memory.rs:46`) (third pass keeps
  `project_memory`); `project_memory_revision_change_requests_a_hard_fold`
  (`crates/daemon/src/transform.rs:14092`). Status: unaudited.

## Failure scenario

A pass after a disposition commit serves rows from the new read while meta still
names the old revision, so the record and the bytes disagree.

## Timing windows and dependencies

The window is between the HARD fold's memory-store commit and the next HARD
fold.

## What a test must construct

A HARD fold, a disposition commit that changes the visible rows, and a SOFT
pass; assert m0 bytes and `meta.project_memory` are unchanged, then force a HARD
fold and assert the new composition.

Required faults and enabling state: A session with a HARD fold over a Canonical
composition, then a Kernel commit that changes the visible rows, then a non-HARD
pass.

## Investigation log

### Q: Does any open question remain for this record?

- Sources examined: the specification catalog entry, the code and tests cited above.
- Findings: the cited code and tests agree with the guarantee at this tip.
- Missing evidence: none for the guarantee as stated.
- Conclusion: resolved with answer - no open question.
