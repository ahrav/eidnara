# uo-subagent-pass-serves-no-composition-under-eidnara-folds

<!-- line anchors: pinned -->

## Dated note (2026-12-26, D83)

The no-composition property below is historical. A folding subagent still
plans Soft or Defer only. The first pass the store keeps can freeze a
nonempty `<project-memory>` block without a HARD, also after a reset. A read
that reached each memory and lacks a stored rule rebuilds the block and freezes
any remaining nonempty composition; a withheld read, or one that its caps cut
short, shows no withdrawal. A pass of another project rebuilds it as well.
A committed freeze with an available snapshot at a nonzero sequence can
record a `subagent` serve. An empty block does not freeze or record, and a
pass that sees delivery disabled removes the block and composition.
An unchanged replay is not a new freeze.

Keep a child's first pass with a deliverable rule, inspect both the block
and the canonical composition, and verify the committed `subagent` row.
The current check is
`crates/daemon/src/use_outcome_writer_tests.rs#the_session_role_follows_the_pass_subagent_flag_on_each_engine`.
It covers both engines and primary controls. A row count cannot prove that
no duplicate write was attempted; test replay handoff separately.

## Discovery trigger (historical)

Spec #1145 K12 and lead L1.

Record kind: existing behavior, reconstructed from the specification catalog and
re-verified at this branch tip.

## Evidence trail

References are verified at the #1157 branch tip, the commit that carries this
revision.

- Folding plan rule: `crates/daemon/src/transform.rs:4264` sets `Defer` when the
  scheduler defers and `Soft` otherwise.
- Subagent stepping: `crates/daemon/src/transform.rs:4503`.
- Routing: `crates/daemon/src/transform.rs:3384`.
- Correction: the spec cited `transform.rs` line 27022, now inside the test
  `terse_text_compression_gates_subagents_reasoning_and_protected_tail`.

- Guarantee under test: Under `eidnara_folds`, a subagent pass plans `Soft` or
  `Defer`, enters no HARD arm, and is served no new composition; under native
  authority the additive engine applies no subagent plan rule.
- Existing check:
  `a_subagent_pass_under_native_authority_reports_native_authority`
  (`crates/daemon/src/fold_authority_handler_tests.rs:143`);
  `subagent_first_active_render_commits_tagged_bytes_before_replay`
  (`crates/daemon/src/transform.rs:23883`);
  `the_session_role_follows_the_pass_subagent_flag_on_each_engine`
  (`crates/daemon/src/use_outcome_writer_tests.rs:420`). Status: unaudited.

## Failure scenario

A subagent pass under `eidnara_folds` that entered a HARD arm would freeze and
serve a composition the folding contract says it never receives.

## Timing windows and dependencies

None.

## What the historical test constructed

Before D83, a subagent request on a route with `eidnara_folds` asserted no
`<project-memory>` block and no composition; the #1155 writer test then asserts
no row.

Required faults and enabling state: A route with `eidnara_folds` (compaction on,
a model chain) and a subagent request; the same request under native authority.

## Investigation log

### Q: OQ3-13

- Sources examined: the specification (#1145) open questions and the code cited above.
- Findings: OQ3-13: is the additive engine's subagent serve intended? Owner:
  product owner with #1142 (needs human input).
- Missing evidence: an owner decision or the named read.
- Conclusion: needs human input.

### Q: Correction

- Sources examined: the specification (#1145) open questions and the code cited above.
- Findings: Correction: a native subagent lineage switch routes to `apply_once`
  and answers a passthrough (`crates/daemon/src/transform.rs:3384`), so "no
  subagent rule applies under native authority" holds for the plan, not for
  routing.
- Missing evidence: none beyond what the question names.
- Conclusion: resolved with answer - see the question text.
