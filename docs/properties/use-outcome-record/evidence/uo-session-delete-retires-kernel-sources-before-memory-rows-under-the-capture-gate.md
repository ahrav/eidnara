# uo-session-delete-retires-kernel-sources-before-memory-rows-under-the-capture-gate

## Discovery trigger

Spec #1145 C10 and D5.

Record kind: existing behavior, reconstructed from the specification catalog and
re-verified at this branch tip.

## Evidence trail

References are verified at the #1157 branch tip, the commit that carries this
revision, but for those by a definition's name, which later changes added and
which resolve in the current tree.

- Handler and step order: `handle_session_delete_value`
  (`crates/daemon/src/lib.rs#handle_session_delete_value`).
- Test hook `stop_after_retirement`, a field of
  `crates/daemon/src/source_capture.rs#SourceCapture`.
- Correction: the spec's `lib.rs:25158, 25911` were test functions that moved by
  31 lines.

- Guarantee under test: `session.delete` holds the capture commit gate, ends the
  session's waiting messages in the Memory Store ahead of whatever the Kernel
  step commits first, with the exception that the entry of #2455 names, retires
  the session's Kernel sources in pages with the
  evidence that no other live row cites, marks the use-outcome records, then
  deletes the Memory Store rows. What fails ahead of the first page and of the
  mark returns before the Memory Store is touched; a page commit, a later
  inventory read or a use-outcome mark that fails does so behind the write that
  ended the waiting messages, with the session's other rows in place. Where that
  write itself fails, the answer is `store_write_failed`, with nothing retired by
  this call. The hand-over
  of the artifacts to the collector, behind the release of the gate and ahead
  of the answer, is best effort.
- Since [#2285](https://github.com/ahrav/eidnara/issues/2285) the daemon's
  maintenance pass looks again at each artifact that a page ended and whose file
  stands, and asks the collector for it where no live evidence names it
  (`crates/daemon/src/memory_reviewer/lifecycle.rs#kernel_slice`,
  `crates/kernel/src/cas/gc.rs#reclaim_ended`). It finds the pages in the
  commit log by their producer and the kind of their operation key, down to the
  first commit, one page of the log and at most 128 artifacts a pass
  (`crates/daemon/src/source_capture_tests.rs#a_restarted_walk_goes_down_a_page_a_pass_to_the_first_commit`,
  `crates/daemon/src/source_capture_tests.rs#a_pass_asks_for_one_page_and_reads_on_from_where_it_stood`).
  The collector's checks decide as they do for a hand-over.
- Since [#2026](https://github.com/ahrav/eidnara/issues/2026) a page's commit
  retires the descriptors first and then the evidence they name, where no other
  live row cites it (`crates/daemon/src/source_capture.rs#retire_page`). Pages
  behind them retire the uncited captures whose descriptors ended earlier, as
  behind a tool call that ran again, which
  `crates/kernel/src/source_descriptor.rs#captures_without_live_descriptor`
  lists. The artifacts that the pages name, those of a failed page too, go to
  the collector (`crates/kernel/src/cas/gc.rs#reclaim_artifact`) by
  `crates/daemon/src/source_capture.rs#hand_over`, whose answer
  changes nothing of what the delete answers. The drop of
  `crates/daemon/src/lib.rs#ArtifactHandOver` makes the hand-overs once the
  deletion has let go of the gate, on each way out of it but a panic: under the
  gate a capture of any other session would wait for two write transactions and
  an unlink for each artifact. Now a capture that commits to the Kernel waits
  for the writer, which one hand-over holds at a time.
  The retirement that named the artifacts has ended its listing thread. That of
  another deletion can run beside a hand-over and holds one of the two pooled
  readers while it waits for a page to be taken; a hand-over that finds no
  reader within its wait ends the hand-overs of its call.
- Since [#2340](https://github.com/ahrav/eidnara/issues/2340) the step makes one
  write of the Memory Store ahead of its first commit:
  `crates/daemon/src/source_capture.rs#retire_session_pages` calls it ahead of
  each page and `crates/daemon/src/lib.rs#delete_kernel_step` ahead of the mark,
  also where the session has neither a source nor a live record, and the first
  call alone writes. It is
  `crates/memory-store/src/memory_capture.rs#abandon_captures_of_session`: each
  message of the session that the deletion takes and that waits to become a memory
  ends, with its text and its prepared answer cleared. Both this write and the
  Memory Store's delete choose their rows by
  `crates/memory-store/src/memory_capture.rs#captures_of_deletion`, which since
  [#2488](https://github.com/ahrav/eidnara/issues/2488) leaves, where the route
  names a person, what another person queued in the route's own project. The daemon's list of deleted sessions stands in
  memory alone. The mark that the store keeps of a delete
  (`crates/memory-store/src/memory_capture.rs#lay_marks`) holds the session's id
  and the time, and keeps out behind a restart what is offered again and bears a
  time at or ahead of it. It comes with the Memory Store's own delete and touches
  no message that waits already. Without the write, a daemon that starts again behind a delete
  that was cut between the stores reads those messages and stores memories of
  them.
- Since [#2455](https://github.com/ahrav/eidnara/issues/2455) the delete asks the
  stored lineage rows again under the gate, ahead of its fence and of either
  step, and once more in the Memory Store's own transaction
  (`crates/memory-store/src/memory_capture.rs#refuses_deletion`). A pass takes no
  gate, so another project's or another person's first pass for the session id
  can commit between the two. The lineage check's proof of the root lifts the first
  refusal alone, and a person's mark that it saw lifts the second alone, each where
  the store held a cache row of the session then and no other deletion of it has
  ended since. A delete that these rows refuse behind the Kernel step answers
  `session_unresolved` and writes nothing itself: the step's own earlier write has
  ended the waiting messages that it took, with the scan rows of their text and
  prepared
  answers, the sources are retired and the use-outcome records marked. A repeat on
  the route is refused ahead of either step while the other lineage or mark stands.
  Where the route names a person and the proof carried into the deletion did not
  establish an accepted transform of theirs on the route's root, another person's
  first pass can still have the deletion refused. The write ahead of the Kernel
  step then ends only the messages of the route's own project and person and those
  of that project that name nobody. The others that the deletion takes go in the
  Memory Store's delete: until it commits they can be handed out, and where it is
  refused or does not commit they can still publish a memory.
- Existing check:
  `crates/daemon/src/source_capture_tests.rs#a_delete_that_ends_between_the_stores_hands_out_no_waiting_message_of_its_session`;
  `crates/daemon/src/source_capture_tests.rs#session_delete_retires_captured_sources_and_a_retry_recovers_a_stop_between_stores`;
  `crates/daemon/src/source_capture_tests.rs#a_delete_whose_sweep_fails_has_ended_what_waited_and_takes_new_messages`;
  `crates/daemon/src/memory_auto_delivery_tests.rs#a_memory_committed_ahead_of_a_cut_delete_stays_and_its_source_is_abandoned`;
  `crates/daemon/src/memory_auto_delivery_tests.rs#an_answer_that_comes_behind_a_cut_delete_stores_nothing_of_the_session`;
  `crates/daemon/src/use_outcome_lifecycle_tests.rs#a_delete_step_with_an_unknown_outcome_converges_on_retry`;
  `crates/daemon/tests/portable_gateway_thread_shortage.rs#gateways_and_integrations_are_served_behind_a_moment_with_no_new_thread`;
  `crates/daemon/src/session_delete_race_tests.rs#a_delete_that_another_projects_first_pass_overtakes_is_refused_and_takes_nothing_of_it`;
  `crates/daemon/src/session_delete_race_tests.rs#a_delete_that_another_persons_first_pass_overtakes_is_refused_and_takes_nothing_of_it`;
  `crates/daemon/src/session_delete_race_tests.rs#a_delete_let_in_by_a_session_that_is_gone_takes_nothing_of_the_next_persons`;
  `crates/daemon/src/session_delete_race_tests.rs#a_proof_with_nothing_stored_behind_it_takes_nothing_of_another_projects_session`;
  `crates/daemon/src/session_delete_race_tests.rs#a_delete_refused_behind_the_kernel_step_has_marked_the_use_outcome_records`;
  `crates/daemon/src/session_delete_race_tests.rs#a_delete_refused_for_another_persons_pass_ends_the_routes_own_messages_alone`;
  `crates/daemon/src/session_delete_race_tests.rs#a_cut_delete_leaves_other_queues_messages_only_where_it_can_still_be_refused`;
  `crates/daemon/src/session_delete_race_tests.rs#a_delete_whose_read_fails_takes_no_row_of_the_session`;
  `crates/daemon/src/session_delete_race_tests.rs#a_delete_that_nothing_overtakes_is_served_as_before`;
  `crates/memory-store/src/memory_capture.rs#a_deletion_is_refused_by_another_root_or_another_persons_mark_alone`;
  `crates/memory-store/src/memory_capture.rs#a_deletion_counts_a_persons_own_rows_and_those_of_nobody_and_no_other_persons`;
  `crates/memory-store/src/memory_capture.rs#a_deletion_takes_the_records_of_refusals_from_another_persons_queue_and_no_message_of_his`;
  `crates/daemon/src/principal_capture_tests.rs#a_delete_of_hers_leaves_what_he_typed_in_the_session_that_is_hers`;
  `crates/daemon/src/lib.rs#a_deletion_let_in_ahead_of_another_one_takes_no_message_of_a_session_begun_between_them`;
  `crates/daemon/src/source_capture_tests.rs#session_delete_with_the_kernel_starting_deletes_nothing`;
  `crates/daemon/src/source_capture_tests.rs#session_delete_retires_only_its_own_captures_and_recovers_a_stop_between_pages`;
  `crates/daemon/src/source_capture_tests.rs#a_failed_or_a_slow_hand_over_fails_nothing_of_a_session_delete`;
  `crates/daemon/src/source_capture_tests.rs#a_hand_in_of_another_session_is_answered_while_a_session_delete_hands_over`;
  `crates/daemon/src/source_capture_tests.rs#a_session_delete_ends_at_most_128_descriptors_in_one_commit`;
  `crates/daemon/src/source_capture_tests.rs#session_retirement_crosses_inventory_snapshots_and_stops_at_its_page_bound`;
  `crates/daemon/src/source_capture_tests.rs#session_retirement_pages_are_keyed_by_session_and_ids`;
  `crates/daemon/src/source_capture_tests.rs#a_pass_takes_the_files_that_a_stopped_delete_left`;
  `crates/daemon/src/source_capture_tests.rs#a_pass_leaves_what_the_collector_keeps_until_it_lets_go`;
  `crates/daemon/tests/workspace_lifecycle/evidence.rs#a_pass_behind_the_claim_consumers_step_takes_a_deleted_sessions_file`;
  `crates/daemon/tests/workspace_lifecycle/evidence.rs#a_pass_behind_a_rebuild_takes_a_deleted_sessions_file`;
  `session_delete_waits_for_the_capture_gate_off_the_runtime_worker`
  (`crates/daemon/src/lib.rs#session_delete_waits_for_the_capture_gate_off_the_runtime_worker`);
  `a_delete_marks_the_records_before_the_memory_rows_go_and_a_retry_keeps_the_first_time`
  (`crates/daemon/src/use_outcome_lifecycle_tests.rs:41`). Status: unaudited.

## Failure scenario

A memory delete before the Kernel step would leave a later retry with no session
to mark. A delete that retired descriptors alone would leave the text of the
session's captures readable by evidence id until their retention ends, up to 30
days later. A delete that ended the waiting messages with the Memory Store's rows
alone would leave them, behind a stop between the stores, to a later claim of
another session of the project and harness.

## Timing windows and dependencies

Between the lineage check and the read under the gate, and between that read and
the memory delete, where a pass can commit lineage of the session id. Between the
Kernel step and the memory delete; between two pages; between a
page's commit and the hand-over, where a stop of the daemon
leaves the artifacts to the maintenance pass, which looks at them again from the
first pass that holds the Kernel. What no pass gets goes in the collector's own
run, behind the later of its grace of 14 days, from the retirement and from the
end of a pin, and the capture's retention deadline.

## What a test must construct

The existing stop-between-stores test, whose session holds a tool call that ran
again and a capture that a live memory cites, and the stop-between-pages test
beside the same session id under another project and another harness. For the
waiting messages: a typed one, one with a prepared answer, one behind a failed
reading, one that a claim holds, one whose memory the Kernel has committed, one of
another session of the project and harness, and a refused update and a refused
sweep of the queue. For the lineage: a first pass of another project where the
session has none on the route's root, and one of another person where the route's
person has no mark, each while the delete waits for the gate and ahead of the
memory delete.

Required faults and enabling state: A session with captured sources; the
`stop_after_retirement` hook; the held capture gate and the
`before_session_sweep` hook, which runs with no Kernel too; a registered consumer
that has passed the descriptors, without which no artifact leaves.

## Investigation log

### Q: Does any open question remain for this record?

- Sources examined: the specification catalog entry, the code and tests cited above.
- Findings: the cited code and tests agree with the guarantee at this tip.
- Missing evidence: none for the guarantee as stated.
- Conclusion: resolved with answer - no open question.

### Q: What does the record rest on since the deletion ends the captures too?

- Sources examined: `crates/daemon/src/source_capture.rs#retire_session_pages`
  and the two session-delete tests of `crates/daemon/src/source_capture_tests.rs`
  that the trail names, at the branch of #2026.
- Findings: the tests read each capture by its evidence id behind a stop between
  the stores, behind a stop between two pages, and behind a deletion. The
  stop-between-stores test looks for the objects too, at the stop, behind the
  deletion and behind a retirement one of whose pages is refused.
  `crates/daemon/src/source_capture_tests.rs#a_failed_or_a_slow_hand_over_fails_nothing_of_a_session_delete`
  refuses one unlink, and the delete answers `ok` with one object left; it lets
  one unlink take a hand-over's whole wait, and the delete makes no further one.
  `crates/daemon/tests/workspace_lifecycle/evidence.rs#a_rebuild_behind_a_session_delete_holds_nothing_of_its_text`
  finds the evidence refused behind the deletion and a rebuild of the search
  projection. The projection's source hold, which it keeps while it is selected,
  has kept the object at the deletion, as
  `crates/daemon/tests/workspace_lifecycle/evidence.rs#a_deleted_sessions_object_stands_under_the_hold_of_a_current_projection`
  shows; a copy of the data home taken behind the collector's run, past the
  capture's deadline, holds no byte of the text.
  `crates/daemon/src/source_capture_tests.rs#session_retirement_crosses_inventory_snapshots_and_stops_at_its_page_bound`
  takes more pages than one snapshot lists in one call.
- Missing evidence: a hand-over that waited out a lock of another process,
  which ends the hand-overs of its call as any that took its whole wait, is by
  reading. The state behind a stop of the daemon between a page's commit and the
  hand-over is laid by
  `crates/daemon/src/source_capture_tests.rs#a_pass_takes_the_files_that_a_stopped_delete_left`:
  the pages are committed and the named artifacts dropped, and no process is
  stopped.
- Conclusion: resolved with answer.

### Q: What becomes of the session's waiting messages where the delete ends partway?

- Sources examined: `crates/daemon/src/lib.rs#delete_bound_session`,
  `crates/daemon/src/source_capture.rs#retire_session_pages`, and the six tests
  named here, at the branch of #2340.
- Findings:
  `crates/daemon/src/source_capture_tests.rs#a_delete_that_ends_between_the_stores_hands_out_no_waiting_message_of_its_session`
  finds them untouched while the Kernel is starting, and ended with no text and
  no prepared answer at a stop between the stores, where another session of the
  project is handed its own message alone; the repeat answers `ok` and counts
  none twice.
  `crates/daemon/src/source_capture_tests.rs#session_delete_retires_captured_sources_and_a_retry_recovers_a_stop_between_stores`
  finds two ended behind a refused later page, and both whole, none counted and
  nothing retired where the write reaches one of them alone; it also finds what runs ahead of a page run ahead of one of
  captures alone.
  `crates/daemon/src/use_outcome_lifecycle_tests.rs#a_delete_step_with_an_unknown_outcome_converges_on_retry`
  finds the record unmarked where the message cannot be ended, and the message
  ended where the mark's answer is an error, in a session without a captured
  source.
  `crates/daemon/src/source_capture_tests.rs#a_delete_whose_sweep_fails_has_ended_what_waited_and_takes_new_messages`
  finds one ended and counted once where the sweep fails, and a new message of the
  session taken.
  `crates/daemon/src/memory_auto_delivery_tests.rs#a_memory_committed_ahead_of_a_cut_delete_stays_and_its_source_is_abandoned`
  finds a memory that the Kernel had committed still served, and its source
  abandoned.
  `crates/daemon/src/memory_auto_delivery_tests.rs#an_answer_that_comes_behind_a_cut_delete_stores_nothing_of_the_session`
  finds nothing of the deleted session stored from an answer that was out over the
  stop, and the claiming session's own memory stored.
- Missing evidence: a waiting message where a page's commit or a later inventory
  read fails transiently; a daemon killed inside the delete and started again; that
  the restarted daemon reads the rows as the running one does is by reading.
- Conclusion: resolved with answer.

### Q: Where does the hand-over stand?

- Sources examined: `crates/daemon/src/lib.rs#ArtifactHandOver`, its place in
  `crates/daemon/src/lib.rs#delete_bound_session`, and
  `crates/daemon/src/source_capture.rs#hand_over`.
- Findings: the set of artifacts is the first local of the deletion's blocking
  work, ahead of the gate's lock. It is dropped where the gated block ends, and
  by an early return behind the gate's release. So a hand-in of another session
  waits at the gate for the pages and not for the hand-overs.
  `crates/daemon/src/source_capture_tests.rs#a_hand_in_of_another_session_is_answered_while_a_session_delete_hands_over`
  holds one unlink and reads that hand-in's answer.
- Missing evidence: a panic, in which the drop hands nothing over, has no
  test. No test reads the line that counts the failed hand-overs, so that it
  holds numbers alone is by reading.
- Conclusion: resolved with answer.
