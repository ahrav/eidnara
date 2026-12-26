# uo-p-last-transform-at-monotone-per-committing-pass

## Discovery trigger

Spec #1145 C11.

Record kind: new obligation activated by #1156.

## Evidence trail

References were first verified at the #1157 branch tip (the commit that adds
this file; its parent is `d85de937b`) and are re-verified at the #1162 branch
tip; those into `crates/daemon/src/lib.rs` are verified at the tree of #1718.

- Hook: `crates/daemon/src/lib.rs:10769` in the settle step, after any rerun,
  when the final response committed, the pass has memory on, by its route and by
  the member it carries, and no serve took the touch (`touch_wanted`,
  `crates/daemon/src/lib.rs#touch_wanted`). The touch runs once the
  response is built, after the pass's breadcrumbs
  (`after_pass`, `crates/daemon/src/lib.rs#after_pass`; `AfterPass::run`,
  `crates/daemon/src/lib.rs:3733`), with a Kernel wait of its own, in an
  after-pass job when a slot is free and on the pass's own thread when none
  is. A pass that
  handed its serve to a tracked job sets `touch_delegated`
  (`crates/daemon/src/lib.rs:10500`) and the job touches after its serve
  attempt, whatever the serve answered,
  (`touch_after_serve` (`crates/daemon/src/use_outcome_writer.rs:390`)).
- Update: `crates/kernel/src/use_outcome.rs:45-49` selects the live records with
  a null or earlier value (the `LIVE_SESSION_WHERE` and `last_transform_at`
  predicates at lines 45-46). A session with none takes no writer, because the
  check above skips it; the update itself holds only the writer.
- Outcomes: the match in `touch_session`
  (`crates/daemon/src/use_outcome_writer.rs:362-372`) counts
  `transform_touched` for an updated row and maps a Kernel error through
  `skipped_touch` (`crates/daemon/src/use_outcome_writer.rs:411`) to
  `transform_skipped_deadline` or `transform_skipped_unavailable`.

- Guarantee under test: `last_transform_at` never decreases on a session's
  serving record, and only a pass whose response committed updates it.
- Existing check: `last_transform_at_moves_forward_only_on_committing_passes`
  (`crates/daemon/src/use_outcome_lifecycle_tests.rs:234`);
  `a_held_writer_skips_the_update_and_the_next_committing_pass_catches_up`
  (`crates/daemon/src/use_outcome_lifecycle_tests.rs:321`);
  `a_committing_pass_with_a_current_record_takes_no_writer`
  (`crates/daemon/src/use_outcome_lifecycle_tests.rs:369`) (the daemon's
  idle-session skip: a current record keeps the pass off a held writer);
  `a_spent_pass_budget_skips_the_touch`
  (`crates/daemon/src/use_outcome_lifecycle_tests.rs:424`) (the writer function
  under a spent `PassWriteBudget`, not a pass);
  `a_serve_deadline_leaves_the_touch_its_own_kernel_wait`
  (`crates/daemon/src/use_outcome_lifecycle_tests.rs:453`);
  `a_serve_that_spends_its_wait_leaves_the_touch_a_budget_of_its_own`
  (`crates/daemon/src/use_outcome_lifecycle_tests.rs:492`) (a tracked serve
  spends its wait on a held writer and its touch still lands);
  `a_touch_waiting_on_the_writer_runs_after_the_pass_breadcrumbs_land`
  (`crates/daemon/src/use_outcome_lifecycle_tests.rs:559`); Kernel half:
  `last_transform_at_advances_live_records_without_a_commit`
  (`crates/kernel/tests/kernel_use_outcome.rs:1119`),
  `a_held_writer_bounds_the_advance_and_an_idle_session_skips_it`
  (`crates/kernel/tests/kernel_use_outcome.rs:1204`),
  `an_outside_file_lock_bounds_the_advance_at_begin`
  (`crates/kernel/tests/kernel_use_outcome.rs:1245`),
  `the_staleness_check_answers_for_null_or_earlier_values_and_writes_nothing`
  (`crates/kernel/tests/kernel_use_outcome.rs:1825`),
  `the_advance_takes_no_pooled_reader`
  (`crates/kernel/tests/kernel_use_outcome.rs:1857`). Status: unaudited.

## Failure scenario

An earlier clock lowering the value.

## Timing windows and dependencies

None.

## What a test must construct

The tests above.

Required faults and enabling state: A committing then a non-committing pass; a
Kernel unavailable at the write.

## Investigation log

### Q: OQ3-6 resolved at #1156 ticketing

- Sources examined: the specification (#1145) open questions and the code cited above.
- Findings: OQ3-6 resolved at #1156 ticketing: a fenced, receipt-free monotone
  update.
- Missing evidence: none beyond what the question names.
- Conclusion: resolved with answer - see the question text.

### Q: What bounds the touch's Kernel wait, and does the serve write share it?

- Sources examined: the specification (#1145) open questions and the code cited above.
- Findings: The pass budget is the 250 ms Kernel wait the pass spends across the
  touch's staleness read and its write (`PassWriteBudget`); the daemon carries no
  other pass deadline. The touch bounds its connection waits, its begin, and its
  statements by that budget. A pass that handed its serve to a tracked job
  makes no touch of its own: the job touches after its serve attempt, whatever
  the serve answered, under a budget of
  the same size, so the serving pass's record carries that pass's time. A serve
  refused for want of a write slot leaves the pass its own touch and its full
  budget (`a_serve_deadline_leaves_the_touch_its_own_kernel_wait`), and a
  tracked serve that spends its wait on a held writer still touches under the
  job's own budget
  (`a_serve_that_spends_its_wait_leaves_the_touch_a_budget_of_its_own`).
- Missing evidence: none beyond what the question names.
- Conclusion: resolved with answer - see the question text.

### Q: Cost

- Sources examined: the specification (#1145) open questions and the code cited above.
- Findings: Cost: every committing pass of a session with a stale live record
  (a value null or before the pass's time; the staleness read skips the writer
  otherwise) makes one fenced commit. Since T96 it runs after the pass's
  breadcrumbs, in the after-pass job off the reply path, or on the pass's own
  thread when no slot is free. Before T96 it ran on a scoped thread beside the
  response build, so its
  device flush overlaps the memory-store flush of the pass trace. Measured on
  this host (release build, one session with one record, paired runs of 240
  committing passes): with a fixed 1 ms flush on tmpfs the committing pass p50
  is 4.86 ms against 5.90 ms for the touch made before the response build; on
  XFS over EBS NVMe it is 8.68 to 8.95 ms against 9.99 to 10.17 ms. A coarser
  stale predicate would skip most of these commits and changes the
  per-committing-pass rule (needs human input).
- Missing evidence: an owner decision or the named read.
- Conclusion: needs human input.

### Q: Does a pass that commits and then fails its boundary read advance `last_transform_at`?

- Sources examined: the specification (#1145) open questions and the code cited above.
- Findings: Yes. The pass answers an error before the settle step, so the pass
  thread makes no touch, but it hands off its serve first and the job's touch
  advances the record with that pass's time, because the pass committed
  (`a_fold_whose_boundary_read_fails_after_its_commit_records_its_serve`
  asserts `last_transform_at` equals the serve's `recorded_at`). When every
  write slot is taken, `UseOutcomeWrites::job` answers `None`, the serve counts
  `deadline`, and the error path returns before the settle step, so no touch
  runs and no lifecycle name counts the skip; the next committing pass catches
  up, as after a touch skipped on a held writer. A committed boundary-failure
  pass that froze no composition hands off no serve and returns before the
  settle step, so it makes no touch either, with the same catch-up.
- Missing evidence: none beyond what the question names.
- Conclusion: resolved with answer - see the question text.

### Q: Does a committing pass that lands while an earlier serve job still waits leave its time unrecorded?

- Sources examined: `record_use_outcome` and `use_outcomes_to_touch` (`crates/daemon/src/lib.rs`), `touch_after_serve` (`crates/daemon/src/use_outcome_writer.rs`).
- Findings: Until the next committing pass, yes. The later pass's staleness
  check finds no record while the serve job waits on the writer, so it touches
  nothing; the job then inserts the record and advances it to its own pass's
  `recorded_at`. The next committing pass advances it again. The window is the
  serve job's wait, at most its `WRITE_BUDGET`.
- Missing evidence: an owner decision on whether the attribution must name the
  later pass without a further pass; a reconciliation would need the job to
  learn the latest committed pass time, or the per-session writes serialized.
- Conclusion: needs human input.

### Q: A session rebound to a route with memory disabled keeps its records untouched by those passes, because such a route takes no Kernel read (C2)

- Sources examined: the specification (#1145) open questions and the code cited above.
- Findings: A session rebound to a route with memory disabled keeps its records
  untouched by those passes, because such a route takes no Kernel read (C2). A
  pass that carries `memory_enabled` as `false` leaves them untouched for the same
  reason.
- Missing evidence: none beyond what the question names.
- Conclusion: resolved with answer - see the question text.

### Q: A pass with an earlier clock selects no record, because the update filters on a stored value before `now`; the trigger never sees a decrease, and the pass ignores any write failure (C11)

- Sources examined: the specification (#1145) open questions and the code cited above.
- Findings: A pass with an earlier clock selects no record, because the update
  filters on a stored value before `now`; the trigger never sees a decrease, and
  the pass ignores any write failure (C11).
- Missing evidence: none beyond what the question names.
- Conclusion: resolved with answer - see the question text.
