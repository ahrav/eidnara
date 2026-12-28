# stagelc-restart-drops-the-only-page-level-replay-guard

## Discovery trigger

Having established that no staged state survives a restart, the follow-on
question from the task was whether resuming can double-apply a step that already
committed. That required finding what protects against a redriven final page, and
whether that protection is durable.

## Evidence trail

All lines read back at `HEAD` = `b5dc778e`;
`git diff --stat 76cd6f41 b5dc778e -- crates/daemon/` is empty.

The guard, and the fact that it is the only page-level one:

- `:9446-9461` — at the top of `handle_transform_page_value`, before staging, the
  handler consults `transforms.completed(&binding.session, &transform_id)`. On a
  match of `completed.generation == generation && page_complete &&
  completed.final_digest == page_digest` (`:9449-9451`) it returns
  `PreparedOutcome::Response(completed.result.clone())` (`:9453`) without
  re-running anything. On a digest mismatch it returns `digest_mismatch`
  (`:9455-9459`).
- `:1165-1170` — `TransformPageCoordinator::completed` looks up the session and
  filters on `completed.transform_id == transform_id`.
- `:1042-1047` — `CompletedTransformPage` is an in-memory struct holding a
  `PreparedOutput`.
- `:9558-9568` — where it is stored, after the terminal step returns.

Why it does not survive a restart:

- `:2947` — the coordinator is a plain `Mutex<TransformPageCoordinator>` field on
  `Handler`.
- `:1075-1085` — `Default` starts with an empty `sessions` map, so a fresh process
  has no `completed` slots.
- `:12097` — `shutdown` overwrites the coordinator with `Default`, discarding
  every slot.

There is no durable page-level dedup. Compare the state-import path, which does
have one:

- `:5678-5686` — `store.preflight_state_import(&parsed.session_id, &parsed.import_id)`
  returning `StateImportPreflight::Duplicate { imported }` short-circuits with
  `"duplicate": true`. That record lives in the store, so it survives a restart.
  The existing test `state_import_id_is_durable_and_wins_before_nonempty_check`
  (`:26967`) names the durability explicitly.
- Nothing analogous exists keyed on `transform_page_id`. The terminal step for
  pages is `handle_transform_unpaged_value` (`:9528-9536`), whose own durable
  protection is a cache-state compare-and-swap, not a request-identity record.

A second, restart-independent hole in the same guard:

- `:9537-9540` — `completed_result` is `Some(bytes)` only for
  `PreparedOutcome::Response`; both `PreparedOutcome::Error { .. }` and
  `PreparedOutcome::Streamed` yield `None`.
- `:9558` — the slot is therefore stored only on the `Some` branch. An errored or
  streamed final page leaves no guard at all, even with no restart involved.
- `:9549-9572` — and the `Applying` phase is released regardless (`:9554`), so the
  session returns to `Idle` and a redriven final page re-enters `stage` normally.

Inside one process, read at the change of #1891:

- `crates/daemon/src/lib.rs#handle_transform_page_value` asks for the completed
  record and, on a miss, stages the page under one guard of the page coordinator's
  mutex. A retry of the same final page on the same route therefore finds
  the first call applying and is refused `in_progress`, or finds it ended and is
  answered the retained response. While a newer series of the session is pending,
  the retry is refused and applies nothing; a page 0 also discards that series
  while it is still collecting.
- Before that change the look-up and the staging stood under two guards. A retry
  whose look-up ran while the first call applied, and whose staging ran after that
  call had ended, was staged as a new attempt. A series of one page ran a second
  pass; the final page of a longer series was refused `attempt_mismatch` in the
  place of its retained response. A page 0 of a longer series was acknowledged and
  opened a collection of the completed id, so the final page behind it ran a second
  pass; that page 0 is refused `digest_mismatch` now.
- What leaves no record, so that a one-page series or a longer one sent again from
  its first page is applied again: a response past the completed budget, one
  evicted for another session's or replaced by the response of a later series, an
  apply that ended in an error or a stream, or was abandoned before `finish_apply`
  (`crates/daemon/src/transform_unit.rs#PageApplyGuard`), a discard during
  or after the apply (the session's last route closes or is bound to another
  session, `session.delete`), and a restart.

Reachability, both sides per METHOD.md rule 4:

- Config default: none. Both the guard read (`:9446`) and the store (`:9558`) are
  on the unconditional paged-transform path, dispatched on field presence at
  `:7985-7986`.
- Shipped setup path: `packages/plugin/src/hooks/eidnara/module-wire.ts:1097` (source-catalog path, not present at HEAD)
  pages any body over `MODULE_PAGE_MAX_BYTES` = `512 * 1024`
  (`module-wire.ts:20`).
- Class: `default-production`.

## Failure scenario

A five-page series' final page arrives. `handle_transform_unpaged_value` runs and
commits its cache-state transition. Before the response reaches the caller, or
before the caller records success, the process restarts. The caller redrives the
final page against the fresh process.

The fresh process has no `completed` slot, so the guard at `:9446-9460` does not
fire. But note the redrive cannot succeed on its own: a lone final page arrives at
the `Idle` arm with `page_index == 4`, fails `page_index != 0` (`:1197`), and gets
`attempt_mismatch`. So the caller must re-send the whole series, and it is the
*re-sent series' final page* that reaches
`handle_transform_unpaged_value` a second time.

The cache-state CAS inside `handle_transform_unpaged_value` (`:8007-8615`) does not
reject that second call: a second pass runs, and it can commit, as it does where the
History Summarizer published the session's first segment in between. The
investigation log holds the evidence.

Applying METHOD.md's effect-accounting rule, the honest statement is per
identity. For one `(session, transform_page_id, generation)`:

- attempted final-page deliveries: 2 in the scenario above.
- acknowledged final-page responses: 0, because the first response was lost.
- committed cache-state transitions must be at least 0 and at most 2.

The per-identity count is the primary oracle. The aggregate bounds are a cheap
screen only, because in a one-to-one contract an aggregate over-count on one
identity can cancel an under-count on another.

## Timing windows and dependencies

The window is between the durable commit inside `handle_transform_unpaged_value`
and the caller observing the response. A restart inside that window loses the
acknowledgement and the guard simultaneously, which is what makes the two
failures coincide rather than being independent.

The streamed and errored variants at `:9537-9540` widen the exposure: for those
outcomes the guard is absent with no restart at all, so the window becomes simply
"the caller redrives after a non-`Response` outcome".

The confidence stays `medium` and the Status `active`: the second application is
shown inside one process, and no test takes the series across a restart.

## What a test must construct

1. Build handler H1 over a fixed store directory. Bind route 1 to session A.
2. Send a three-page series to completion. Capture the response and the resulting
   durable cache state, including its generation.
3. Assert `sessions["A"].completed.is_some()`, establishing the guard exists.
4. Redrive the final page against H1. Assert the response is byte-identical to
   the captured one and that the durable cache state did not change. This is the
   in-process arm, which
   `crates/daemon/src/lib.rs#a_completed_paged_pass_is_answered_again_on_its_own_route_alone`
   checks.
   `crates/daemon/src/lib.rs#a_retry_between_the_look_up_and_the_staging_of_a_one_page_pass_applies_nothing_twice`
   checks a retry that is held between its look-up and its staging while the
   first call applies: the retry has the coordinator's mutex there and is refused
   `in_progress`, a retry behind the first call's end is answered that call's
   bytes on the completing route and refused on another, and the pass trace
   counts one pass. With the look-up and the staging under two guards and the
   hook between them, the test fails: the retry is applied as a second pass. With
   the hook ahead of both it fails on the held retry's answer, the first call's
   bytes. It does not reject two guards that keep the hook under either of them
   or behind the staging.
5. Wait until the History Summarizer has published a segment, since a second pass
   over an unchanged session commits nothing. Drive `H1.shutdown()`. Build H2 over
   the same store. Re-send the whole series.
6. Per-identity oracle: assert the number of committed cache-state transitions
   for that `(session, transform_page_id, generation)` is exactly 1 across both
   processes, counted by the distinct `output_revision` values among the answers with
   `committed: true`, since a correct replay repeats both.
7. Separate arm for the non-`Response` hole: arrange for the terminal step to
   return `PreparedOutcome::Error`, then redrive the series in the *same* process
   and apply the same per-identity oracle on the stored state, since an error answer
   carries no `committed`. The `drive-fault` feature block at
   `:13229-13337` exists to inject handler faults and is the natural lever, though
   it is absent from a default build.

Step 4 is the control that proves the guard works when present; step 6 is the
finding.

## Investigation log

### Q: Does the cache-state CAS in `handle_transform_unpaged_value` reject a second application at the same generation?

- Sources examined: the call site (`:9528-9536`) and the method's declared range
  (`:8007-8615`), plus the scope map's description of the CAS as living at the end
  of `transform.rs`'s `apply_once` (`transform.rs:3222-5697`, described in
  `part-4-module/_lenses/scope-map-and-risk-ranking.md`). At #1891:
  `crates/daemon/src/transform.rs#apply_once`, a run of the test with its hook
  between the two guards, one-off runs, and the standing tests named below.
- Findings: the CAS compares the row version that the pass itself loaded
  (`crates/daemon/src/transform.rs#apply_once`), so a pass that starts behind an
  earlier one's commit expects that commit's version and is not rejected.
  With the test's hook between the two guards that stood before #1891, the retry of
  a one-page series was not rejected: the pass trace counted two passes, and the
  retry was answered another `output_revision`.
  `crates/daemon/src/lib.rs#handler_autonomous_cycle_fires_publishes_and_next_pass_folds_across_start_ordinals`
  sends one window twice, unpaged, and the History Summarizer publishes a segment
  between the two: the second pass is `HARD` and folds it, and a one-off run that
  read its answer found `committed: true`. Where no segment was published in
  between, the second pass answered `committed: false` in every one-off run, at 10
  to 96 percent of the context limit, as
  `crates/daemon/src/lib.rs#committing_and_no_write_passes_promote_under_a_charged_lease_and_a_restart_forgets`
  asserts for one repeated request. The row version alone does not tell the two
  apart, since the summarizer's own steps write the same row.
- Missing evidence: no standing test reads `committed: true` for the second pass;
  that reading is a one-off run. No run took a paged series across a restart.
- Conclusion: resolved, no. The CAS does not reject a second application at the
  same generation. A second pass runs and can commit, so without the page-level guard
  a series sent again can be a double-apply.

### Q: Is a paged transform ever answered with `PreparedOutcome::Streamed`?

- Sources examined: the match at `:9537-9540`, the `PreparedOutcome` variants as
  used across the handler, and `respond_transform` (`:13339-13441`) plus
  `settle_prepared_with` (`:12150-12205`), which is where the streamed arm is
  handled.
- Findings: the handler code explicitly enumerates `Streamed` at `:9539`, which
  means the author considered it possible on this path. Whether it actually occurs
  depends on the response-assembly logic in sub-part 4d.
- Missing evidence: the conditions under which `respond_transform` yields
  `Streamed`.
- Conclusion: unresolved, needs the 4d response-assembly finding. Recorded as an
  open question on the record. If `Streamed` is reachable here, the guard is
  absent on that path with no restart required, which would be a strictly cheaper
  reproduction than the restart scenario.
