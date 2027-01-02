# Use-outcome record

<!-- line anchors: pinned -->

This part catalogs the use-outcome record of the adaptive-discovery plan P3,
specified by [#1145](https://github.com/ahrav/eidnara/issues/1145) and landed
by tickets [#1154](https://github.com/ahrav/eidnara/issues/1154) (U1, the
Kernel tables, reads, and sweep), [#1155](https://github.com/ahrav/eidnara/issues/1155)
(U2, the daemon writer), [#1156](https://github.com/ahrav/eidnara/issues/1156)
(U3, the lifecycle columns), and [#1157](https://github.com/ahrav/eidnara/issues/1157)
(U4, the observational read). It carries the 34 records of the
specification's Property Catalog: 20 existing-behavior records (`uo-*`) and
14 new obligations (`uo-p-*`). #1154 lands the part and activates six
obligations; #1155 activates five; #1156 activates two; #1157 activates the last; every obligation is active.

## Evidence boundary

The specification authored its records at `a0e3f2993` and condensed the
evidence inline because no part directory existed; this part reconstructs
the records and their evidence from that catalog. Every `file:line` here was
re-verified against the #1157 branch tip, the commit that carries this
revision of the directory. A specification reference that moved or
pointed at a test rather than production code is corrected in the record's
evidence file. `Exercised` cites tests that run in the #1157 PR's recorded
gate run, and the passages on a route whose memory is off are of #1810. The
session-delete checks that name the maintenance pass are of #2285 and outside
that run, as are those that other later changes added. The
definitions in `canonical_memory.rs` are cited by name and resolve in the
current tree. The line numbers into `crates/kernel/src/open.rs` are those of
`1a18b44f8`. The tests that
`existing-checks.md` names as added by later changes are outside the #1157
gate run, and that run held
`rows_past_the_memory_budget_are_neither_injected_nor_digested` with its
body of that tip, which predates the `ALSO_IN_MEMORY` element. A check that is
cited by the name of its definition can be later than that run, or have grown
since, as those of a delete's waiting messages (#2340): that run is no evidence
for it.

Every existing check is `unaudited` (see `existing-checks.md`). Adequacy
verdicts belong to `/testing:invariant-test-review`.

Evidence files are condensed where the cited code and tests carry the
evidence; several are below METHOD's 60-line target. The specification's
working files were not durable, so nothing beyond the verified trail was
available to restore.

## Scope

Surfaces (from the specification): S1 the composition (the Kernel read on
auto-inject, the injectable snapshot, the revision digest, the three freeze
sites); S2 the `memory.enabled` gate and the route-frozen config; S3
admission disposition events, surface visibility, and the nullable commit
sequence; S4 the capture sweeps and the live-retention index; S5
`session.delete` ordering, route teardown, and pass timestamps; S6 the Kernel
single-baseline open and the activation gate; S7 the sensitivity and egress
rule; S8 `review.*` reads and `host.status` conventions. #1154 adds S9: the
`use_outcomes` and `use_outcome_decisions` tables, the admission citing
column, the envelope insert, the two reads, and the expiry sweep.

## Reachability classes

Labels are per record, with the evidence in each record's `Confidence` line
and evidence file. Two engines are production: `DaemonConfig::default` has
an empty model chain, so the default deployment runs the additive engine
under native authority, and `eidnara_folds` (compaction on and a configured
model chain) runs the folding engine, as `serves_edits` does since #2431 for the
user tier's `compaction.edits`. A record whose behavior differs by
engine names both in its `Confidence` line (bias B1).

| Class | Records |
| --- | --- |
| default-production | 29 |
| explicit-config-only | 4 |
| test-only | 1 |

Check semantics: 31 `always`, 1 `always-or-unreached`, 2 `always(!X)`. No record pairs `always(!X)` with a `sometimes(X)` marker.

## Index

| Record | Kind | Type | Check | Reachability | Exercised | Status |
| --- | --- | --- | --- | --- | --- | --- |
| [`uo-served-rows-are-the-frozen-m0-rows-between-hard-folds`](#uo-served-rows-are-the-frozen-m0-rows-between-hard-folds) | existing | safety | `always` | default-production | partial | active |
| [`uo-composition-revision-digests-exactly-the-rendered-rows`](#uo-composition-revision-digests-exactly-the-rendered-rows) | existing | safety | `always` | default-production | yes | active |
| [`uo-composition-freeze-persists-at-every-hard-fold-site`](#uo-composition-freeze-persists-at-every-hard-fold-site) | existing | safety | `always` | default-production | partial | active |
| [`uo-subagent-pass-serves-no-composition-under-eidnara-folds`](#uo-subagent-pass-serves-no-composition-under-eidnara-folds) | existing | safety | `always-or-unreached` | explicit-config-only | partial | invalidated |
| [`uo-known-as-of-is-the-tip-bound-read-sequence`](#uo-known-as-of-is-the-tip-bound-read-sequence) | existing | safety | `always` | default-production | partial | active |
| [`uo-memory-disabled-route-takes-no-canonical-read`](#uo-memory-disabled-route-takes-no-canonical-read) | existing | safety | `always` | explicit-config-only | yes | active |
| [`uo-consent-gate-source-is-the-route-frozen-config`](#uo-consent-gate-source-is-the-route-frozen-config) | existing | safety | `always` | default-production | partial | active |
| [`uo-disputed-decision-is-hidden-on-auto-inject-and-labeled-on-explicit-search`](#uo-disputed-decision-is-hidden-on-auto-inject-and-labeled-on-explicit-search) | existing | safety | `always` | default-production | partial | active |
| [`uo-admission-reads-require-a-non-null-commit-seq`](#uo-admission-reads-require-a-non-null-commit-seq) | existing | safety | `always` | test-only | yes | active |
| [`uo-disposition-events-append-rows-and-newest-by-commit-seq-wins`](#uo-disposition-events-append-rows-and-newest-by-commit-seq-wins) | existing | safety | `always` | default-production | yes | active |
| [`uo-capture-expiry-retires-at-most-a-page-per-call-under-reserved-receipts`](#uo-capture-expiry-retires-at-most-a-page-per-call-under-reserved-receipts) | existing | safety | `always` | default-production | yes | active |
| [`uo-expiry-keeps-pinned-and-cited-evidence`](#uo-expiry-keeps-pinned-and-cited-evidence) | existing | safety | `always` | default-production | yes | active |
| [`uo-session-delete-retires-kernel-sources-before-memory-rows-under-the-capture-gate`](#uo-session-delete-retires-kernel-sources-before-memory-rows-under-the-capture-gate) | existing | safety | `always` | default-production | partial | active |
| [`uo-route-teardown-purges-process-state-but-deletes-no-durable-row`](#uo-route-teardown-purges-process-state-but-deletes-no-durable-row) | existing | safety | `always` | default-production | partial | active |
| [`uo-per-session-pass-timestamps-die-with-the-session`](#uo-per-session-pass-timestamps-die-with-the-session) | existing | safety | `always` | default-production | yes | active |
| [`uo-kernel-opens-only-at-the-compiled-baseline-identity`](#uo-kernel-opens-only-at-the-compiled-baseline-identity) | existing | safety | `always` | default-production | yes | active |
| [`uo-activation-gate-closes-on-kernel-baseline-or-incarnation-change`](#uo-activation-gate-closes-on-kernel-baseline-or-incarnation-change) | existing | safety | `always` | explicit-config-only | yes | active |
| [`uo-sensitive-class-denies-remote-and-unknown-egress-is-local-only`](#uo-sensitive-class-denies-remote-and-unknown-egress-is-local-only) | existing | safety | `always` | default-production | yes | active |
| [`uo-status-counters-are-closed-vocabulary-exact-integers-with-unavailable-not-zero`](#uo-status-counters-are-closed-vocabulary-exact-integers-with-unavailable-not-zero) | existing | safety | `always` | default-production | yes | active |
| [`uo-review-reads-authorize-by-bearer-and-project-binding-not-owner`](#uo-review-reads-authorize-by-bearer-and-project-binding-not-owner) | existing | safety | `always` | default-production | yes | active |
| [`uo-p-baseline-rotation-refuses-previous-family-untouched`](#uo-p-baseline-rotation-refuses-previous-family-untouched) | new (#1154) | safety | `always` | default-production | yes | active |
| [`uo-p-served-set-and-identity-never-rewritten`](#uo-p-served-set-and-identity-never-rewritten) | new (#1154) | safety | `always` | default-production | yes | active |
| [`uo-p-classification-sensitive-local-only-no-remote-egress`](#uo-p-classification-sensitive-local-only-no-remote-egress) | new (#1154) | safety | `always` | default-production | yes | active |
| [`uo-p-disputed-after-serve-from-committed-events-only`](#uo-p-disputed-after-serve-from-committed-events-only) | new (#1154) | safety | `always` | default-production | yes | active |
| [`uo-p-sweep-retires-only-expired-uncited-rows`](#uo-p-sweep-retires-only-expired-uncited-rows) | new (#1154) | safety | `always` | default-production | yes | active |
| [`uo-p-record-survives-session-delete`](#uo-p-record-survives-session-delete) | new (#1154) | safety | `always` | default-production | yes | active |
| [`uo-p-served-set-once-per-session-revision`](#uo-p-served-set-once-per-session-revision) | new (#1155) | safety | `always` | default-production | yes | active |
| [`uo-p-served-ids-equal-frozen-composition`](#uo-p-served-ids-equal-frozen-composition) | new (#1155) | safety | `always` | default-production | yes | active |
| [`uo-p-no-row-when-memory-disabled`](#uo-p-no-row-when-memory-disabled) | new (#1155) | safety | `always(!X)` | explicit-config-only | yes | active |
| [`uo-p-no-row-for-withheld-composition`](#uo-p-no-row-for-withheld-composition) | new (#1155) | safety | `always(!X)` | default-production | partial | active |
| [`uo-p-producer-matches-request-subagent-flag`](#uo-p-producer-matches-request-subagent-flag) | new (#1155) | safety | `always` | default-production | yes | active |
| [`uo-p-deleted-at-iff-session-delete-kernel-step`](#uo-p-deleted-at-iff-session-delete-kernel-step) | new (#1156) | safety | `always` | default-production | yes | active |
| [`uo-p-last-transform-at-monotone-per-committing-pass`](#uo-p-last-transform-at-monotone-per-committing-pass) | new (#1156) | safety | `always` | default-production | yes | active |
| [`uo-p-counts-exact-and-unavailable-not-zero`](#uo-p-counts-exact-and-unavailable-not-zero) | new (#1157) | safety | `always` | default-production | partial | active |

## Records

### uo-served-rows-are-the-frozen-m0-rows-between-hard-folds

Type: safety
Reachability: default-production
Status: active
Exercised: partial - the canonical-memory integration test runs a third,
non-HARD pass and observes the same `project_memory`; no test asserts m0 byte
equality across a disposition commit between folds; the memory-off deferral and
the deferral and the SOFT of a second root are driven at the transform
Guarantee: An ordinary primary replay of an eligible frozen m0 serves its
frozen composition, not the result of a later Kernel read. A folding pass of a
route whose memory is off that defers while the m0 rebuild is owed serves no row
of it. A folding pass that keeps the stored m0, a deferral or a SOFT, serves the
rows of its own read, if its memory is on and that m0 may be another project's, and
no row while m0 owes its rebuild to a changed principal.
Check: `always` - when the pass replays m0 rather than freezing or removing
it, the served bytes and `meta.project_memory` must agree with that frozen
unit, except on two answers of the folding path of a primary. Where
`crates/daemon/src/transform.rs#memory_disable_due` holds, the answer serves an
m0 composed without memory and carries no `project_memory`. Where
`crates/daemon/src/transform.rs#m0_may_be_of_another_root` holds, it serves an m0
composed from the pass's own read, and the response's `project_memory` names
that read; with memory off that m0 holds no memory and the member is absent, as
for a changed principal until a pass rebuilds m0. On both, the composed m0 is not
stored, and neither is the composition it names.
The rows of the second get a use-outcome serve of their own, also where the pass
commits nothing (`crates/daemon/src/use_outcome_writer_tests.rs#an_m0_composed_for_the_answer_of_a_second_root_records_its_served_set`).
Creating or rebuilding a folding subagent's block is not a replay
or a HARD.
Fault/timing angle: A disposition commit that lands between a HARD fold and the
next pass.
Required faults and enabling state: A session with a HARD fold over a Canonical
composition, then a Kernel commit that changes the visible rows, then a non-HARD
pass.
Confidence: high -
[evidence](evidence/uo-served-rows-are-the-frozen-m0-rows-between-hard-folds.md).
The primary HARD arms freeze m0 in `crates/daemon/src/transform.rs#apply_additive_only`
and `crates/daemon/src/transform.rs#apply_once`; a read can request a HARD
rather than change m0 during replay. The child freeze is a separate branch.
Existing check:
`crates/daemon/tests/transform_canonical_memory.rs#transform_composes_project_memory_from_canonical_rows_and_observes_absence`
(third pass keeps `project_memory`);
`crates/daemon/src/transform.rs#project_memory_revision_change_requests_a_hard_fold`;
`crates/daemon/src/transform/memory_epoch.rs#a_pass_with_memory_off_that_defers_serves_no_memory`
(the answer holds no memory while the stored unit and composition stay);
`crates/daemon/src/transform/deferred_notes.rs#a_deferred_pass_serves_a_route_no_frozen_m0_of_another_project_root`
(a second root, by the schedule and held back by a revert or a failed lineage
anchor: the answer holds that root's document, and its rule in the two that are
held back, and nothing of the first's, while the stored unit and composition
stay);
`crates/daemon/src/transform/deferred_notes.rs#a_deferred_answer_names_the_memory_read_of_the_m0_that_it_serves`.
Status: unaudited.
Impact: A record keyed by a later read would name findings the session never
received.
Open questions: None.

### uo-composition-revision-digests-exactly-the-rendered-rows

Type: safety
Reachability: default-production - the numbered-handle clause is reached
through `RowHandle::Number` in a snapshot or a binding whose
`memory_numbered_block` holds, both built in tests
Status: active
Exercised: yes - ten unit tests in `canonical_memory.rs` vary each rendered
input and each non-input
Guarantee: The composition revision is a digest over the rendered rows, which
are those the token-budget trim kept and behind them the lines of the
`CHANGED_SINCE_STATED` element, in the digest's own order: the `NAMED_FILES` rows in
the supplied order, each line up to its last-change clause, the
positive-category rows sorted by object id across their categories, rows of
one id in category order, then the `CURRENT_WORK` rows in the supplied
order, then the lines of the `ALSO_IN_MEMORY` element and those of the
`CHANGED_SINCE_STATED` element, each in the supplied order. The block groups the positive-category rows by category, and the
digest does not. The last-change clause of a `NAMED_FILES` line reads the
work tree when the block is composed and is no input of the digest. Under
the numbered handle (`RowHandle::Number`, which a Pi or OpenCode session takes
when `memory_numbered_block` holds; this build's `NUMBERED_BLOCK` leaves it
false) the digest also takes a handle tag after its seed when the snapshot
holds a row, and each numbered row's id and its line without the number as
two fields, so the same rows give one revision under object ids and another
numbered; under object ids the inputs are the ones above.
Check: `always` - two snapshots with equal ordered digest inputs and one
handle have equal revisions, the same rows under the two handles have two,
and a change to any rendered row outside a last-change clause, or
to the order of the `NAMED_FILES` or the `CURRENT_WORK` rows, or to which
lines the `ALSO_IN_MEMORY` or the `CHANGED_SINCE_STATED` element holds and
their order, changes it; a
row the block does not render and a last-change clause contribute no byte to
it, and how the supplied-order sections interleave in the input, and
which of two rows of one id in two categories the input holds first, change
nothing; two rows of one id in one category enter in the input's order.
Fault/timing angle: none
Required faults and enabling state: Snapshots that differ only in rows the
renderer drops, bytes past the render cap, rows past the memory budget, the
order of the `CURRENT_WORK` rows, the presence and order of the
`NAMED_FILES` rows, the last-change clause of a `NAMED_FILES` line, the
input order of two rows of one id in two categories, or the presence,
wording, and order of the `ALSO_IN_MEMORY` and the `CHANGED_SINCE_STATED`
lines.
Confidence: high -
[evidence](evidence/uo-composition-revision-digests-exactly-the-rendered-rows.md).
read at `crates/daemon/src/canonical_memory.rs#with_row_handle`; the revision is a
`DefaultHasher` `u64`, which is why #1154 keys the record by a separate
served-set digest.
Existing check: `revision_changes_only_when_the_rendered_inputs_change`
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
(`crates/daemon/src/canonical_memory.rs#the_lines_on_changed_rules_enter_the_revision_and_serve_no_object`). Status: unaudited.
Impact: A spurious revision change can request an unnecessary HARD fold. If
the project, session, harness, role, and served IDs are unchanged and an
earlier serve wrote its receipt, the serve replays that receipt instead of
inserting another record. A last-change clause inside the digest would fold
a session's m0 at each edit of a listed file.
Open questions:
- The `DefaultHasher` output is unspecified across toolchain releases; #1154
  resolves OQ3-12 by keying the record on `served_set_digest` and storing the
  revision as an informational column.

### uo-composition-freeze-persists-at-every-hard-fold-site

Type: safety
Reachability: default-production
Status: active
Exercised: partial - the additive site and the folding fold record serves
through the handler tests, the pressure refold persists the pinned read's
composition and reports its freeze, and a handled Kernel failure injected after
the Memory Store commit leaves the composition and response equal to a
fault-free run (R13); a crash and restart between the two stores is not
constructed
Guarantee: Every `Hard` or `MigrateHard` pass assigns the pinned read's
composition at one of three HARD sites, made durable by the pass's memory-store
commit. A folding subagent can also freeze a nonempty block on the first
pass the store keeps or when it must rebuild its block, without a HARD.
Check: `always` - a committed freeze stores the composition of its pinned
read. A committed replay is not a new freeze; a discarded attempt hands off
no serve.
Fault/timing angle: A CAS conflict that discards an attempt after the
assignment; a crash after the memory-store commit.
Required faults and enabling state: A HARD fold on each engine, a pressure
refold on the folding engine, and a CAS conflict inside one pass.
Confidence: high -
[evidence](evidence/uo-composition-freeze-persists-at-every-hard-fold-site.md).
`crates/daemon/src/transform.rs#freeze_project_memory` is called by
`crates/daemon/src/transform.rs#apply_additive_only` at its HARD site and by
`crates/daemon/src/transform.rs#apply_once` at the fold, the pressure refold,
and the separate folding-subagent block creation and rebuild site.
Only the additive site is
reachable while the session's applied fold authority is native. A session adopts
Eidnara's by `eidnara_folds` or, since #2431, `serves_edits`, and keeps it behind
a refused or blocked bind.
Existing check:
`crates/daemon/src/transform.rs#canonical_memory_composes_the_project_memory_block_and_pins_the_snapshot`;
`transform_composes_project_memory_from_canonical_rows_and_observes_absence`
(`crates/daemon/tests/transform_canonical_memory.rs#transform_composes_project_memory_from_canonical_rows_and_observes_absence`);
`a_failed_write_changes_nothing_the_harness_receives_and_a_later_fold_repairs_it`
(`crates/daemon/src/use_outcome_writer_tests.rs:282`);
`crates/daemon/src/transform.rs#a_pressure_refold_reports_its_frozen_composition`.
Status: unaudited.
Impact: A site that skipped the assignment would leave the writer (#1155) with
no composition to record.
Open questions:
- Gap G1: does a CAS-discarded attempt leave a use-outcome serve? Owner #1155
  (AC7); the writer runs only after the attempt's memory-store commit succeeded,
  and `a_discarded_attempt_leaves_no_serve_and_the_retry_records_one` asserts
  that a discarded attempt writes none: the attempt hook, which runs before the
  attempt's CAS, observes no write slot held and no write counted.

### uo-subagent-pass-serves-no-composition-under-eidnara-folds

Type: safety
Reachability: explicit-config-only
Status: invalidated
Exercised: partial - the role witness checks the first kept pass of a folding
subagent with a nonempty block: a non-HARD answer, canonical composition and
one record. A withdrawal witness checks the rebuilt bytes, not the writer's
handoff count on replay.
Guarantee: The no-composition claim is retired by D83. A folding subagent still
plans only `Soft` or `Defer` and enters no HARD arm. The first pass the store
keeps, including after a reset, can freeze a nonempty project-memory block.
Where a read that reached each memory lacks a rule of the stored block, or the
session moved to another project, the pass rebuilds from its own read or
removes the block when none remains. An empty block freezes and
records nothing. Disabling memory or automatic delivery removes the block
and composition when the pass sees the change.
Check: `always-or-unreached` - check that a committed freeze with an available
snapshot at a nonzero sequence is eligible for a `subagent` serve. An
unchanged replay does not initiate another serve. The additive engine can
still enter a HARD arm for a subagent.
Fault/timing angle: A first kept pass, then a read proving a withdrawal.
Required faults and enabling state: Start under folding authority with a
nonempty read and then on a separate start with no deliverable rows. Withdraw
an included rule, repeat without a withdrawal, and exercise native authority
and automatic delivery off.
Confidence: medium -
[evidence](evidence/uo-subagent-pass-serves-no-composition-under-eidnara-folds.md).
`crates/daemon/src/transform.rs#apply_once` freezes outside the HARD arms at
initial creation or rebuild. `crates/daemon/src/transform.rs#subagent_block_stands`
checks the project and the inventory. Recording depends on the writer outcome, not just on rendering.
Existing check:
`crates/daemon/src/use_outcome_writer_tests.rs#the_session_role_follows_the_pass_subagent_flag_on_each_engine`.
Status: unaudited.
Impact: A folding subagent's use-outcome row would be attributed to the wrong
engine under the old claim.
Open questions: Does a replay test observe writer handoff directly, not only
row counts after deduplication?
The historical native-authority routing exception is recorded in the
[evidence](evidence/uo-subagent-pass-serves-no-composition-under-eidnara-folds.md).

### uo-known-as-of-is-the-tip-bound-read-sequence

Type: safety
Reachability: default-production
Status: active
Exercised: partial - the integration test asserts `known_as_of` equals the tip
at the read of a store at rest, and at the read behind a served pass, whose
record can move the tip, that it is no older than the tip ahead of that pass.
`crates/daemon/src/kernel_routes/kept_lists.rs#a_list_kept_behind_a_change_answers_no_pass_that_captured_ahead_of_it`
and
`crates/daemon/src/kernel_routes/kept_lists.rs#a_change_that_commits_while_a_pass_asks_leaves_the_pass_its_own_commit`
bind the read of the rows to an earlier tip behind a later commit (R8), below
the composition
Guarantee: The composition's `known_as_of` is the Kernel tip captured before the
rows are taken, and the rows are those of that tip: of a read bound at it, or of
a kept list that no change event separates from it.
Check: `always` - `known_as_of` equals the captured tip, and every admission
event at or below it is reflected in the rows, but for two things that are read as they stand by then: a row
that reads as erased is left out, and a row whose cited evidence has a stricter class is hidden by it.
Fault/timing angle: A commit that lands between the tip capture and the
visible-row read.
Required faults and enabling state: A Canonical read with a concurrent Kernel
commit.
Confidence: high -
[evidence](evidence/uo-known-as-of-is-the-tip-bound-read-sequence.md).
`read_at_tip` (`crates/daemon/src/canonical_memory.rs#read_at_tip`) captures the
tip and asks for the rows at it
(`crates/daemon/src/kernel_routes/kept_lists.rs#decisions`), and `deliver`
(`crates/daemon/src/canonical_memory.rs#deliver`) sets `known_as_of` to it.
Existing check:
`transform_composes_project_memory_from_canonical_rows_and_observes_absence`
(`crates/daemon/tests/transform_canonical_memory.rs#transform_composes_project_memory_from_canonical_rows_and_observes_absence`) (assertions
`crates/daemon/tests/transform_canonical_memory.rs:161` and
`crates/daemon/tests/transform_canonical_memory.rs:201-204`). Status: unaudited.
Impact: `served_commit_seq` (C5) would name a sequence the served rows did not
reflect, and the strict-greater dispute join would miscount.
Open questions:
- Gap G3: commit sequences are allocated by `INTEGER PRIMARY KEY AUTOINCREMENT`
  on `commit_log`, so they are strictly increasing and the tip is their maximum;
  no test names that property for this catalog. Conclusion: resolved by the
  schema (`commit_log` DDL in `crates/kernel/src/schema.rs`); no new record.

### uo-memory-disabled-route-takes-no-canonical-read

Type: safety
Reachability: explicit-config-only
Status: active
Exercised: yes - the integration test binds a route with memory disabled and
asserts no block and no `project_memory` field
Guarantee: A route bound with `memory.enabled` off takes no Kernel read, so the
pass has no composition.
Check: `always` - a pass on such a route issues no canonical read and stores no
composition.
Fault/timing angle: none
Required faults and enabling state: A route bound with `/memory/enabled: false`.
Confidence: high -
[evidence](evidence/uo-memory-disabled-route-takes-no-canonical-read.md).
`project_memory_read` wraps the read in `cfg.memory_enabled.then(...)`
(`project_memory_read` (`crates/daemon/src/lib.rs#project_memory_read`)).
Existing check: `a_memory_disabled_pass_takes_no_canonical_read`
(`crates/daemon/tests/transform_canonical_memory.rs#a_memory_disabled_pass_takes_no_canonical_read`). Status: unaudited.
Impact: A disabled route that still read and recorded would breach the consent
rule (C2).
Open questions: None.

### uo-consent-gate-source-is-the-route-frozen-config

Type: safety
Reachability: default-production
Status: active
Exercised: partial - a pass under a disabled frozen config records nothing; a
pass that carries `memory_enabled` as `false` on a route whose memory is on
composes and reads nothing; a wrapup under a live config that differs from the
binding records no serve; a real config reload is not constructed (R14 seam)
Guarantee: A pass reads `memory.enabled` from the config frozen at `route.open`,
as off where its project was archived as the pass took its binding, and a pass that
carries `memory_enabled` as `false` composes no project memory
and reads no record, as on a route whose memory is off; the wrapup fire reads
the live effective config.
Check: `always` - the consent value a pass uses is on exactly when its binding's
frozen config has memory on, its project was not archived as the pass took the
binding, and the pass does not carry `memory_enabled` as `false`, whatever the live
config says.
Fault/timing angle: A config reload between bind and a later pass or wrapup.
Required faults and enabling state: A route bound with memory on, then a reload
that turns it off (and the reverse), then a pass and a wrapup; a route bound with
memory on, then a pass that carries `memory_enabled` as `false`; a route bound with
memory on, then an archive of its project and a pass, then the restore and a pass.
Confidence: medium -
[evidence](evidence/uo-consent-gate-source-is-the-route-frozen-config.md). bind
freezes `effective_config` into the binding
(`crates/daemon/src/lib.rs#bind_session`);
a pass joins the member into its own copy of that binding
(`crates/daemon/src/lib.rs#handle_transform_typed`); wrapup reads the live config (`prepare_wrapup_fire`
(`crates/daemon/src/lib.rs#prepare_wrapup_fire`)). R14 applied: the config seam is
`SessionBinding.config` versus `effective_config` at the two call sites.
Existing check:
`history_summarizer_diagnostics_omit_project_memory_when_memory_is_disabled_or_not_fired`
(`crates/daemon/src/lib.rs#history_summarizer_diagnostics_omit_project_memory_when_memory_is_disabled_or_not_fired`); `only_an_available_composition_is_recorded`
(`crates/daemon/src/use_outcome_writer_tests.rs:181`);
`a_wrapup_under_a_config_that_differs_from_the_binding_records_no_serve`
(`crates/daemon/src/use_outcome_writer_tests.rs#a_wrapup_under_a_config_that_differs_from_the_binding_records_no_serve`);
`a_pass_that_carries_memory_off_composes_reads_and_hands_off_nothing`
(`crates/daemon/src/memory_off_tests.rs#a_pass_that_carries_memory_off_composes_reads_and_hands_off_nothing`).
Status: unaudited.
Impact: The record could be written under a consent value the route never had.
Open questions:
- Lead L5: the pass and the wrapup read consent from different sources. Owner:
  daemon owner (needs human input).
- Gap G4: the summarizer reattach path reads `memory_enabled` from the live
  effective config
  (`crates/daemon/src/lib.rs#maybe_spawn_reattach`), a third consent source beside the frozen
  binding and the live wrapup config; a recovering pass that carries
  `memory_enabled` as `false` turns memory off there in its copy of that load, which
  `a_pass_that_carries_memory_off_settles_the_reserved_firing_it_recovers`
  (`crates/daemon/src/lib.rs#a_pass_that_carries_memory_off_settles_the_reserved_firing_it_recovers`)
  checks; the fire path states the frozen-config rule in its own comment
  (`crates/daemon/src/lib.rs#prepare_history_summarizer_fire`). Recorded, not fixed; whether the reattach
  should follow the frozen config is an owner decision (needs human input).

### uo-disputed-decision-is-hidden-on-auto-inject-and-labeled-on-explicit-search

Type: safety
Reachability: default-production
Status: active
Exercised: partial - the unit matrix proves the auto-inject cell; the
integration tests check auto-search and compare ids only
Guarantee: A decision whose newest disposition is `disputed` is hidden on
`auto_inject` and `auto_search` and served labeled on `explicit_search`.
Check: `always` - for every disputed subject, the auto-inject read omits it and
the explicit-search read labels it.
Fault/timing angle: none
Required faults and enabling state: A decision admitted, then a committed
`mark_disputed` on it.
Confidence: high -
[evidence](evidence/uo-disputed-decision-is-hidden-on-auto-inject-and-labeled-on-explicit-search.md).
`visibility_row` maps `Disputed` to `ExplicitLabeled` (`visibility_row`
(`crates/kernel/src/admission.rs:5309`)); `surface_visibility` hides it on every
surface but explicit search (`crates/kernel/src/admission.rs:5018`).
Existing check: `visibility_matrix_and_sensitivity_ceiling_are_total`
(`crates/kernel/src/admission.rs:5904`);
`every_non_active_disposition_has_the_contracted_surface_row`
(`crates/kernel/tests/kernel_admission.rs:2890`);
`dispositions_and_sensitivity_only_reduce_visibility`
(`crates/kernel/tests/kernel_admission.rs:2735`). Status: unaudited.
Impact: If a disputed decision were auto-injected, the strict-greater dispute
join (C12) would miss disputes the session saw before the serve.
Open questions: None.

### uo-admission-reads-require-a-non-null-commit-seq

Type: safety
Reachability: test-only
Status: active
Exercised: yes - a direct SQL update nulls `commit_seq` and the explicit-search
read omits the row
Guarantee: Every admission read counts only rows whose `commit_seq` is not null.
Check: `always` - a row with a null `commit_seq` never decides visibility,
latest disposition, or the dispute flag.
Fault/timing angle: none
Required faults and enabling state: A row whose `commit_seq` is nulled by direct
SQL.
Confidence: high -
[evidence](evidence/uo-admission-reads-require-a-non-null-commit-seq.md). the
predicates filter `commit_seq IS NOT NULL`
(`crates/kernel/src/admission.rs:752`); the production writer binds the envelope
sequence at `crates/kernel/src/admission.rs:1914`. The use-outcome dispute join
and citation predicate filter the same way
(`crates/kernel/src/use_outcome.rs:180`).
Existing check:
`malformed_stored_policy_and_sensitivity_fail_closed_without_read_error`
(`crates/kernel/tests/kernel_admission.rs:2935`);
`disputed_after_serve_counts_only_later_committed_disputes_on_the_same_lineage`
(`crates/kernel/tests/kernel_use_outcome.rs:401`). Status: unaudited.
Impact: A null row counted as a dispute would report harm with no committed
event.
Open questions: None.

### uo-disposition-events-append-rows-and-newest-by-commit-seq-wins

Type: safety
Reachability: default-production
Status: active
Exercised: yes - two dispositions in one commit exercise the id tie-break
Guarantee: Disposition events append admission rows; the newest committed row by
(`commit_seq`, `admission_decision_id`) decides the subject's disposition.
Check: `always` - both latest-decision formulations select the same row for
every subject.
Fault/timing angle: Two disposition events in one commit.
Required faults and enabling state: A `mark_stale` and a `mark_disputed`
committed together.
Confidence: high -
[evidence](evidence/uo-disposition-events-append-rows-and-newest-by-commit-seq-wins.md).
`LATEST_SUBJECT_DECISION_PREDICATE` (`crates/kernel/src/admission.rs:752`) and
its single-row seek.
Existing check: `both_latest_decision_formulations_choose_the_same_row`
(`crates/kernel/tests/kernel_admission.rs:2252`);
`an_event_that_names_a_disposition_keeps_its_own_outcome`
(`crates/kernel/src/admission.rs:6234`). Status: unaudited.
Impact: The dispute join counts event existence (C12), so this record bounds
what a reader sees, not the join.
Open questions:
- A decision disputed then re-approved still counts as disputed after serve:
  event existence counts (resolved at #1154 ticketing).

### uo-capture-expiry-retires-at-most-a-page-per-call-under-reserved-receipts

Type: safety
Reachability: default-production
Status: active
Exercised: yes - 65 harness captures drain as one page and a remainder; unit
tests cover receipts and rechecks
Guarantee: The capture expiry sweeps retire at most 64 captures per call, oldest
deadline first, each under a reserved-producer receipt keyed by cutoff and id
and rechecked under the writer.
Check: `always` - one call retires at most one page; a backlog of N that no
MemoryReviewer hold, refusal or standing receipt of that cutoff touches drains in
ceil(N / 64) calls.
Fault/timing angle: A MemoryReviewer hold taken after selection; a replayed
receipt.
Required faults and enabling state: More than 64 expired captures; a
MemoryReviewer hold acquired between selection and commit.
Confidence: high -
[evidence](evidence/uo-capture-expiry-retires-at-most-a-page-per-call-under-reserved-receipts.md).
`crates/kernel/src/local_file.rs:26`, `expire_captures`
(`crates/kernel/src/local_file.rs:250`), `expiry_intent`
(`crates/kernel/src/local_file.rs:433`), `still_expired`
(`crates/kernel/src/local_file.rs:476`).
Existing check:
`harness_capture_evidence_expires_at_its_deadline_and_replay_never_renews_it`
(`crates/daemon/tests/harness_sources.rs:3655`);
`harness_capture_expiry_keeps_held_and_cited_evidence_and_drains_in_pages`
(`crates/daemon/tests/harness_sources.rs:3799`);
`a_replayed_expiry_receipt_is_not_counted_as_a_retirement`
(`crates/kernel/src/local_file.rs:737`);
`a_capture_that_a_review_holds_after_its_selection_is_kept_by_the_sweep`
(`crates/kernel/src/local_file.rs#a_capture_that_a_review_holds_after_its_selection_is_kept_by_the_sweep`).
Status: unaudited.
Impact: The use-outcome sweep (#1154) reuses this loop shape; a defect here
would recur there.
Open questions: None.

### uo-expiry-keeps-pinned-and-cited-evidence

Type: safety
Reachability: default-production
Status: active
Exercised: yes - the harness drain test holds captures for a review, under a
source hold and a backup's pin, and cites one; the descriptor test refuses cited
evidence
Guarantee: Capture expiry keeps evidence a live MemoryReviewer hold pins and
evidence another live row cites, and no other hold keeps evidence past its
deadline.
Check: `always` - after any sweep, no retired evidence row had a live
MemoryReviewer hold or a live citation at its retiring commit, and each capture
of the page that the sweep selected which is due, uncited and under no live
MemoryReviewer hold at its recheck under the writer is retired, whatever other
pin names it, but for one whose retirement the store refused or whose receipt at
that cutoff stood already. The check speaks of the selected page alone: a
capture that comes due, or whose hold ends, behind the selection waits for a
later sweep, and a short result shows nothing of what the store still holds.
Fault/timing angle: A citation or MemoryReviewer hold that appears after
selection.
Required faults and enabling state: An expired capture cited by a live
observation; one pinned by a live MemoryReviewer hold; one that a live source
hold and a live backup's pin name.
Confidence: high -
[evidence](evidence/uo-expiry-keeps-pinned-and-cited-evidence.md).
`crates/kernel/src/local_file.rs#EXPIRED_UNPINNED_SQL`;
`crates/kernel/src/slice/write.rs#EVIDENCE_CITED_SQL`.
Existing check:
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
Impact: The use-outcome cited-row exception mirrors this liveness idiom; a
defect here predicts one there.
Open questions:
- Gap G5: every retention class a writer stores is a compiled constant?
  `harness_capture`, `curator_capture`, and `use_outcome_capture` are constants;
  `canonical` has no Rust constant (spec correction at #1154 ticketing).
  Unresolved, needs an owner decision on a `canonical` constant (needs human
  input).

### uo-session-delete-retires-kernel-sources-before-memory-rows-under-the-capture-gate

Type: safety
Reachability: default-production
Status: active
Exercised: partial - eight source-capture tests cover the order, a Kernel that
is starting, a stop between the stores and between two pages, a failed and a
slow hand-over, a hand-in of another session during a hand-over, the size of a
page, and the session's waiting messages at a refusal, at a stop between the
stores, at a refused later page, at a failed first write and at a failed sweep,
three of them with the evidence of the session's captures; two delivery tests
cover an answer that was out and a memory that was committed already; two race
tests cover another project's first pass at the gate and behind the Kernel step,
and another person's first pass at the gate and ahead of the Memory Store's
delete with no Kernel, and two more a delete that another delete overtook; two
cover what the write ahead of the Kernel step spares, at a refusal for another
person's pass and at a stop between the stores; one
lays a proof with no stored row behind it, one a live use-outcome record, and one
a lineage read that fails at the gate and in the Memory Store's delete; the
use-outcome step runs in the same Kernel step. Four more reach what the
maintenance pass asks for again: the state that a stop between a page's commit
and the hand-over leaves, laid with no stop of a process; a capture under a live
twin, a pin and a reservation; a consumer that lags; and a hold that a rebuild
ends. Unexercised: a waiting message where a page's commit or a later inventory
read fails transiently, and one behind a daemon that was killed inside the
delete and started again; a hand-over behind a lock of another process, and a
panic: under the gate it makes no hand-over, and behind the gated block the
hand-over is made already
Guarantee: `session.delete` holds the capture commit gate, ends the session's
waiting messages in the Memory Store ahead of whatever the Kernel step commits
first, with one exception: where the route names a person and the proof carried
into the deletion did not establish an accepted transform of theirs on the
route's root, that write ends only the messages of the route's own project and
person and those of that project that name nobody, and the others that the
deletion takes go with the Memory Store rows. It then retires the session's Kernel sources in pages, each source with its
evidence where no other live row cites it, then the uncited evidence of sources
that ended earlier, then marks the use-outcome records, then deletes the Memory
Store rows. A Kernel that is not Ready and an inventory read that fails, each
ahead of the first page and of the mark, return before the Memory Store is
touched; a page commit, a later inventory read or a mark that fails does so
behind the write that ended the waiting messages, with every other row of the
session in place; and where that write itself fails, nothing is retired. Each
artifact's hand-over to the collector comes behind the release of the gate and
ahead of the answer, on the way that completes and on each early return, and not
in a panic; it is best effort and changes no answer. What a hand-over left, and
what never had one, the maintenance pass looks at again. It asks the collector
for the file where no live evidence names it, and the collector decides on pins,
reservations and consumers.
Check: `always` - after `ok` the Kernel step and the memory delete both ran in
that order, and evidence that a live or a retired descriptor of the session
names was retired unless, as its page's commit or the last inventory read it, a
live row outside the session's sources cited it; after `kernel_unavailable` the
session's memory rows are in place, those of its waiting messages untouched where
the refusal came ahead of the first page and of the mark, and else ended with no
text and no prepared answer, under the same exception. After a stop between the stores no session is handed
a message that the write ahead of the Kernel step ended, no answer
that was out stores anything of such a message, one that it spared can still be
handed out and stored, and another session's own
messages wait as before. A delete whose lineage check did not prove the root, or
proved it with no cache row of the session in the store, or whose proof another
deletion of the session has followed, answers `session_unresolved` where another
project's first pass for the session id has committed meanwhile and the session
has no lineage on the route's root. A delete on a route that names a person whose
mark the lineage check had not seen on that root, or saw under the same two
conditions, answers it where another person's first pass has marked the session,
on whatever root, and no mark of the person's own is on any. Ahead of the Kernel step nothing has changed
then. Behind it the refused delete writes nothing in the Memory Store: the step's
own earlier write has ended the waiting messages that it took, with the scan rows of their
text and prepared answers, the sources are retired and the use-outcome records
marked. A repeat on that route is refused ahead of either step for as long as the
session has lineage on another root and none on the route's own, or, where the
route names a person, holds marks and none of that person's on any root.
Evidence whose descriptor's commit failed has none and stays until its retention
ends. In one open store
whose pass has read the commit that ended an artifact, with no other file
waiting, no writer in the way and its shard readable, the first pass behind the
end of the last live evidence, pin, reservation and consumer lag takes its file.
A pass asks for up to 128 files.
Fault/timing angle: A stop between the stores or between two pages, then a
retry; a Kernel that is starting. A stop between a page's commit and the
hand-over leaves the artifacts to the maintenance pass,
since a retry lists no retired evidence. A capture of another session that
waits for the gate while the deletion hands over. A pass that commits lineage of
the session id, which takes no gate, while the deletion waits for the gate or
between its two stores.
Required faults and enabling state: A session with captured sources, a tool call
of it that ran again, and one capture that a live memory cites; the
`stop_after_retirement` hook. For the waiting messages: a typed one, one with a
prepared answer, one behind a failed reading, one that a claim holds, one whose
memory the Kernel has committed, one of another session of the project and
harness, and a refused update and a refused sweep of the queue. For the lineage:
a first pass of another project, and one of another person, that commits while
the delete waits for the gate or between its two stores. For the hand-over: a
registered consumer that has
passed the descriptors, an unlink that is refused, slowed or held
(`ArtifactStorageStep::Unlink`), and a bound route of another session. For the
pass: a page committed with no hand-over, a consumer that lags, a search
projection's hold that a rebuild ends, a pin and a lease that the time of a
pass ends, a fence that another opener raised, and a shard that cannot be read.
Confidence: high -
[evidence](evidence/uo-session-delete-retires-kernel-sources-before-memory-rows-under-the-capture-gate.md).
handler `handle_session_delete_value` (`crates/daemon/src/lib.rs#handle_session_delete_value`); gate
`capture_commit_gate`, taken there; Kernel step `retire_captured_sources`
(`crates/daemon/src/lib.rs#retire_captured_sources`), one page of it
`crates/daemon/src/source_capture.rs#retire_page`; the memory
delete follows it in the same handler. The hand-over is
`crates/daemon/src/source_capture.rs#hand_over`, which the drop of
`crates/daemon/src/lib.rs#ArtifactHandOver` makes where the gated block ends.
The pass asks again by `crates/kernel/src/cas/gc.rs#reclaim_ended`.
Existing check:
`session_delete_retires_captured_sources_and_a_retry_recovers_a_stop_between_stores`
(`crates/daemon/src/source_capture_tests.rs#session_delete_retires_captured_sources_and_a_retry_recovers_a_stop_between_stores`);
`a_delete_that_ends_between_the_stores_hands_out_no_waiting_message_of_its_session`
(`crates/daemon/src/source_capture_tests.rs#a_delete_that_ends_between_the_stores_hands_out_no_waiting_message_of_its_session`);
`session_delete_with_the_kernel_starting_deletes_nothing`
(`crates/daemon/src/source_capture_tests.rs#session_delete_with_the_kernel_starting_deletes_nothing`);
`session_delete_retires_only_its_own_captures_and_recovers_a_stop_between_pages`
(`crates/daemon/src/source_capture_tests.rs#session_delete_retires_only_its_own_captures_and_recovers_a_stop_between_pages`);
`a_failed_or_a_slow_hand_over_fails_nothing_of_a_session_delete`
(`crates/daemon/src/source_capture_tests.rs#a_failed_or_a_slow_hand_over_fails_nothing_of_a_session_delete`);
`a_hand_in_of_another_session_is_answered_while_a_session_delete_hands_over`
(`crates/daemon/src/source_capture_tests.rs#a_hand_in_of_another_session_is_answered_while_a_session_delete_hands_over`);
`a_session_delete_ends_at_most_128_descriptors_in_one_commit`
(`crates/daemon/src/source_capture_tests.rs#a_session_delete_ends_at_most_128_descriptors_in_one_commit`);
`session_retirement_crosses_inventory_snapshots_and_stops_at_its_page_bound`
(`crates/daemon/src/source_capture_tests.rs#session_retirement_crosses_inventory_snapshots_and_stops_at_its_page_bound`);
`session_retirement_pages_are_keyed_by_session_and_ids`
(`crates/daemon/src/source_capture_tests.rs#session_retirement_pages_are_keyed_by_session_and_ids`);
`session_delete_waits_for_the_capture_gate_off_the_runtime_worker`
(`crates/daemon/src/lib.rs#session_delete_waits_for_the_capture_gate_off_the_runtime_worker`);
`a_delete_step_with_an_unknown_outcome_converges_on_retry`
(`crates/daemon/src/use_outcome_lifecycle_tests.rs#a_delete_step_with_an_unknown_outcome_converges_on_retry`),
whose record is not marked where its waiting message cannot be ended;
`a_delete_whose_sweep_fails_has_ended_what_waited_and_takes_new_messages`
(`crates/daemon/src/source_capture_tests.rs#a_delete_whose_sweep_fails_has_ended_what_waited_and_takes_new_messages`);
`a_memory_committed_ahead_of_a_cut_delete_stays_and_its_source_is_abandoned`
(`crates/daemon/src/memory_auto_delivery_tests.rs#a_memory_committed_ahead_of_a_cut_delete_stays_and_its_source_is_abandoned`);
`an_answer_that_comes_behind_a_cut_delete_stores_nothing_of_the_session`
(`crates/daemon/src/memory_auto_delivery_tests.rs#an_answer_that_comes_behind_a_cut_delete_stores_nothing_of_the_session`);
`gateways_and_integrations_are_served_behind_a_moment_with_no_new_thread`
(`crates/daemon/tests/portable_gateway_thread_shortage.rs#gateways_and_integrations_are_served_behind_a_moment_with_no_new_thread`),
whose waiting messages stand behind a listing that did not start;
`a_delete_that_another_projects_first_pass_overtakes_is_refused_and_takes_nothing_of_it`
(`crates/daemon/src/session_delete_race_tests.rs#a_delete_that_another_projects_first_pass_overtakes_is_refused_and_takes_nothing_of_it`);
`a_delete_that_another_persons_first_pass_overtakes_is_refused_and_takes_nothing_of_it`
(`crates/daemon/src/session_delete_race_tests.rs#a_delete_that_another_persons_first_pass_overtakes_is_refused_and_takes_nothing_of_it`);
`a_delete_let_in_by_a_session_that_is_gone_takes_nothing_of_the_next_persons`
(`crates/daemon/src/session_delete_race_tests.rs#a_delete_let_in_by_a_session_that_is_gone_takes_nothing_of_the_next_persons`);
`a_proof_with_nothing_stored_behind_it_takes_nothing_of_another_projects_session`
(`crates/daemon/src/session_delete_race_tests.rs#a_proof_with_nothing_stored_behind_it_takes_nothing_of_another_projects_session`);
`a_delete_refused_behind_the_kernel_step_has_marked_the_use_outcome_records`
(`crates/daemon/src/session_delete_race_tests.rs#a_delete_refused_behind_the_kernel_step_has_marked_the_use_outcome_records`);
`a_delete_refused_for_another_persons_pass_ends_the_routes_own_messages_alone`
(`crates/daemon/src/session_delete_race_tests.rs#a_delete_refused_for_another_persons_pass_ends_the_routes_own_messages_alone`);
`a_cut_delete_leaves_other_queues_messages_without_her_mark_on_its_root`
(`crates/daemon/src/session_delete_race_tests.rs#a_cut_delete_leaves_other_queues_messages_without_her_mark_on_its_root`);
`a_delete_whose_read_fails_takes_no_row_of_the_session`
(`crates/daemon/src/session_delete_race_tests.rs#a_delete_whose_read_fails_takes_no_row_of_the_session`);
`a_delete_that_nothing_overtakes_is_answered_by_the_lineage_rule_alone`
(`crates/daemon/src/session_delete_race_tests.rs#a_delete_that_nothing_overtakes_is_answered_by_the_lineage_rule_alone`);
`a_deletion_is_refused_by_another_root_or_another_persons_mark_alone`
(`crates/memory-store/src/memory_capture.rs#a_deletion_is_refused_by_another_root_or_another_persons_mark_alone`);
`a_deletion_let_in_ahead_of_another_one_takes_no_message_of_a_session_begun_between_them`
(`crates/daemon/src/lib.rs#a_deletion_let_in_ahead_of_another_one_takes_no_message_of_a_session_begun_between_them`);
`a_delete_marks_the_records_before_the_memory_rows_go_and_a_retry_keeps_the_first_time`
(`crates/daemon/src/use_outcome_lifecycle_tests.rs:41`);
`a_pass_takes_the_files_that_a_stopped_delete_left`
(`crates/daemon/src/source_capture_tests.rs#a_pass_takes_the_files_that_a_stopped_delete_left`);
`a_pass_leaves_what_the_collector_keeps_until_it_lets_go`
(`crates/daemon/src/source_capture_tests.rs#a_pass_leaves_what_the_collector_keeps_until_it_lets_go`);
`a_pass_asks_for_one_page_and_reads_on_from_where_it_stood`
(`crates/daemon/src/source_capture_tests.rs#a_pass_asks_for_one_page_and_reads_on_from_where_it_stood`);
`a_restarted_walk_goes_down_a_page_a_pass_to_the_first_commit`
(`crates/daemon/src/source_capture_tests.rs#a_restarted_walk_goes_down_a_page_a_pass_to_the_first_commit`);
`no_file_is_lost_among_more_kept_ones_than_the_store_remembers`
(`crates/daemon/src/source_capture_tests.rs#no_file_is_lost_among_more_kept_ones_than_the_store_remembers`);
`one_text_of_several_deleted_sessions_is_asked_for_once`
(`crates/daemon/src/source_capture_tests.rs#one_text_of_several_deleted_sessions_is_asked_for_once`);
`a_file_that_cannot_be_looked_at_waits_for_the_repair`
(`crates/daemon/src/source_capture_tests.rs#a_file_that_cannot_be_looked_at_waits_for_the_repair`);
`a_shutdown_ends_a_pass_between_two_files`
(`crates/daemon/src/source_capture_tests.rs#a_shutdown_ends_a_pass_between_two_files`);
`the_ended_files_count_against_the_rows_of_a_pass`
(`crates/daemon/src/source_capture_tests.rs#the_ended_files_count_against_the_rows_of_a_pass`);
`an_older_delete_is_reached_beside_a_newer_one_ahead_of_each_pass`
(`crates/daemon/src/source_capture_tests.rs#an_older_delete_is_reached_beside_a_newer_one_ahead_of_each_pass`);
`a_walk_starts_anew_behind_a_restore`
(`crates/daemon/src/source_capture_tests.rs#a_walk_starts_anew_behind_a_restore`);
`a_pass_of_a_store_that_lost_its_fence_takes_no_file`
(`crates/daemon/src/source_capture_tests.rs#a_pass_of_a_store_that_lost_its_fence_takes_no_file`);
`a_pass_behind_the_claim_consumers_step_takes_a_deleted_sessions_file`
(`crates/daemon/tests/workspace_lifecycle/evidence.rs#a_pass_behind_the_claim_consumers_step_takes_a_deleted_sessions_file`);
`a_rebuild_behind_a_session_delete_holds_nothing_of_its_text`,
`a_deleted_sessions_object_stands_under_the_hold_of_a_current_projection` and
`a_pass_behind_a_rebuild_takes_a_deleted_sessions_file`
(`crates/daemon/tests/workspace_lifecycle/evidence.rs`), beside a search
projection. Status: unaudited.
Impact: #1156 places the `deleted_at` write in this Kernel step; a reordering
would let the record miss the delete.
Open questions: None.

### uo-route-teardown-purges-process-state-but-deletes-no-durable-row

Type: safety
Reachability: default-production
Status: active
Exercised: partial - teardown tests check process state and a retained
checkpoint; a teardown after a HARD fold leaves the use-outcome record live and
the memory rows intact; no test asserts zero durable rows deleted in every table
of both stores
Guarantee: Route teardown purges process-local session state and deletes no
durable row in either store.
Check: `always` - after `route_gone`, every durable row of the session in both
stores is unchanged.
Fault/timing angle: A teardown after a HARD fold.
Required faults and enabling state: A route closed without `session.delete`
after a HARD fold.
Confidence: high -
[evidence](evidence/uo-route-teardown-purges-process-state-but-deletes-no-durable-row.md).
`unbind_route` (`crates/daemon/src/lib.rs#unbind_route`) calls `purge_session_state`
(`crates/daemon/src/lib.rs#purge_session_state`), which clears in-memory maps only.
Existing check: `route_teardown_keeps_an_admitted_checkpoint_alive`
(`crates/daemon/src/lib.rs#route_teardown_keeps_an_admitted_checkpoint_alive`);
`route_teardown_releases_the_staged_upload_while_the_session_stays_bound`
(`crates/daemon/tests/kernel_routes.rs:3867`);
`a_route_torn_down_after_a_hard_fold_leaves_its_records_live`
(`crates/daemon/src/use_outcome_lifecycle_tests.rs:215`). Status: unaudited.
Impact: A teardown that wrote `deleted_at` would mark a live session deleted
(AC10).
Open questions: None.

### uo-per-session-pass-timestamps-die-with-the-session

Type: safety
Reachability: default-production
Status: active
Exercised: yes - the Memory Store delete test seeds every session table and
asserts each is swept, but for the marks that the delete leaves in
`memory_capture_jobs`; the Kernel copy `last_transform_at` survives the delete
Guarantee: The per-session pass timestamp `last_committed_pass_at_ms` lives on
Memory Store session meta and is deleted with the session.
Check: `always` - after `delete_session`, no row of the session remains in any
session-keyed table but a mark of the delete in `memory_capture_jobs`, which holds
the session's id, a queue's key and the time and no pass timestamp.
Fault/timing angle: none
Required faults and enabling state: A session with committed passes, then
`session.delete`.
Confidence: high -
[evidence](evidence/uo-per-session-pass-timestamps-die-with-the-session.md).
The timestamps live in `crates/memory-store/src/lib.rs#ModuleMeta`.
`crates/daemon/src/transform.rs#apply_additive_only` and
`crates/daemon/src/transform.rs#apply_once` set the last committed pass time;
`crates/memory-store/src/lib.rs#delete_session` removes the session row.
Existing check:
`delete_session_sweeps_every_session_table_once_and_scopes_notes`
(`crates/memory-store/src/lib.rs:22548`);
`a_delete_marks_the_records_before_the_memory_rows_go_and_a_retry_keeps_the_first_time`
(`crates/daemon/src/use_outcome_lifecycle_tests.rs:41`). Status: unaudited.
Impact: The use-outcome `last_transform_at` column (#1156) is the Kernel-side
copy that survives the delete.
Open questions: None.

### uo-kernel-opens-only-at-the-compiled-baseline-identity

Type: safety
Reachability: default-production
Status: active
Exercised: yes - the mismatch test covers epoch, user version, digest, and an
extra object; #1154 adds a family at the previous baseline
Guarantee: A Kernel family opens only when its header, marker, live digest, and
object inventory equal the compiled baseline; any other family is refused
untouched.
Check: `always` - an open of a family with any differing term returns
`IdentityMismatch` and leaves the main file and `-wal` byte-identical.
Fault/timing angle: none
Required faults and enabling state: A family at another baseline, with a valid
marker naming that baseline.
Confidence: high -
[evidence](evidence/uo-kernel-opens-only-at-the-compiled-baseline-identity.md).
`classify_existing_family` (`crates/kernel/src/open.rs:1421`);
`classify_open_kernel` (`crates/kernel/src/open.rs:1538`). Disposition B:
re-verified against the Batch K1 digest as #1162 extends it
`7a3a869af2d00c1767c0e578ef065b4241255920c2510d0063f8d28361d26b03`.
Existing check: `every_conclusive_kernel_mismatch_is_refused_and_left_untouched`
(`crates/kernel/tests/kernel_open.rs:183`);
`a_family_created_under_the_previous_baseline_is_refused_untouched`
(`crates/kernel/tests/kernel_open.rs:582`);
`kernel_schema_digest_is_pinned_to_the_frozen_v1_shape`
(`crates/kernel/tests/kernel_schema.rs:600`);
`kernel_schema_object_inventory_is_pinned_by_kind_and_name`
(`crates/kernel/tests/kernel_schema.rs:1901`). Status: unaudited.
Impact: A silent in-place change would run the new code over rows the old schema
shaped.
Open questions: None.

### uo-activation-gate-closes-on-kernel-baseline-or-incarnation-change

Type: safety
Reachability: explicit-config-only
Status: active
Exercised: yes - activation unit tests vary each identity term
Guarantee: The MemoryReviewer activation gate closes when the record's
`kernel_baseline_digest` or `kernel_incarnation` differs from the live value.
Check: `always` - a record naming another Kernel digest or incarnation evaluates
`Closed::IdentityMismatch`.
Fault/timing angle: none
Required faults and enabling state: An activation record written before the
rotation.
Confidence: high -
[evidence](evidence/uo-activation-gate-closes-on-kernel-baseline-or-incarnation-change.md).
`identity_terms` (`crates/daemon/src/memory_reviewer/activation.rs:174`);
`evaluate` (`crates/daemon/src/memory_reviewer/activation.rs:219`). Disposition
B: the live digest is `kernel::kernel_baseline_digest()`, which this rotation
changes.
Existing check: `the_gate_opens_only_for_a_matching_attested_owner_only_record`
(`crates/daemon/src/memory_reviewer/activation.rs:448`);
`the_acceptance_gate_opens_only_for_an_owner_only_record_of_the_live_pair`
(`crates/daemon/src/memory_reviewer/activation.rs:385`). Status: unaudited.
Impact: A gate that stayed open across the rotation would send work under an
approval for another deployment.
Open questions: None.

### uo-sensitive-class-denies-remote-and-unknown-egress-is-local-only

Type: safety
Reachability: default-production
Status: active
Exercised: yes - CAS and eligibility tests cover the class matrix; a unit test
reads unknown stored classes back restrictive
Guarantee: The class rule denies Remote for `sensitive`, and an unrecognized
stored egress class reads as `local_only`.
Check: `always` - `Sensitivity::Sensitive.denies_destination(Remote)` is
`SensitiveRemote`, and any stored egress text other than `remote_allowed` is
`LocalOnly`.
Fault/timing angle: none
Required faults and enabling state: A sensitive row presented to the rule; an
out-of-vocabulary egress string by SQL.
Confidence: high -
[evidence](evidence/uo-sensitive-class-denies-remote-and-unknown-egress-is-local-only.md).
`denies_destination` (`crates/kernel/src/envelope.rs:71`);
`crates/kernel/src/cas/mod.rs:108`.
Existing check: `eligibility_matrix_includes_secret_unknown_and_tombstone`
(`crates/kernel/tests/kernel_cas.rs:452`);
`egress_facts_carry_the_eligibility_verdict_and_the_stored_class`
(`crates/kernel/tests/kernel_cas.rs:545`);
`unrecognized_stored_classes_read_back_restrictive`
(`crates/kernel/src/cas/mod.rs:814`);
`a_serve_creates_no_registry_or_evidence_row_and_its_class_denies_remote`
(`crates/kernel/tests/kernel_use_outcome.rs:382`). Status: unaudited.
Impact: A use-outcome row presented to egress would leave the host.
Open questions: None.

### uo-status-counters-are-closed-vocabulary-exact-integers-with-unavailable-not-zero

Type: safety
Reachability: default-production
Status: active
Exercised: yes - the daemon report test and two CLI tests
Guarantee: `host.status` blocks carry closed-name counters, and the CLI renders
the MemoryReviewer counters unavailable unless the block state is ready, through
an exact-integer decoder bounded at 2^53.
Check: `always` - a counter is rendered as an integer only when the block is
ready and the value is an exact integer in [0, 2^53].
Fault/timing angle: A non-ready block with counters present.
Required faults and enabling state: A `memory_reviewer` block in a non-ready
state with zero counters.
Confidence: medium -
[evidence](evidence/uo-status-counters-are-closed-vocabulary-exact-integers-with-unavailable-not-zero.md).
`packages/cli/src/commands/review-wire.ts:379`;
`packages/cli/src/commands/review-wire.ts:434`;
`packages/opencode-plugin/src/shared/host-client/exact-json.ts:11`. Lead L4: the
`source_capture` block has no state flag
(`crates/daemon/src/source_capture.rs:695`).
Existing check: `the_capture_report_reaches_host_status_field_for_field`
(`crates/daemon/src/source_capture_tests.rs:897`);
`packages/cli/src/commands/review.test.ts:901`;
`packages/cli/src/commands/review.test.ts:952`. Status: unaudited.
Impact: A zero read as "no harm observed" when the store was not ready.
Open questions:
- Gap G6: does the status surface name no identifiers? The `source_capture` and
  `memory_reviewer` blocks carry closed counter names only; owner #1157 (AC19)
  proves it for the use-outcome read.

### uo-review-reads-authorize-by-bearer-and-project-binding-not-owner

Type: safety
Reachability: default-production
Status: active
Exercised: yes - the wire tests list and read under MODULE authority and compare
an observational route; `review.use_outcome` answers an observational route the
same counts
Guarantee: `review.*` reads authorize by the connection bearer key and the
route's project binding; the wire has no owner principal, and an observational
`cli` route reads the same answers as another route under the same memory switch.
Check: `always` - two routes bound to one project under one memory switch answer
the same bytes for the same `review.list`, `review.read` or `review.use_outcome`,
whatever their harness; `review.candidates` asks for an equal
`contradiction_candidates.enabled` as well.
Fault/timing angle: none
Required faults and enabling state: An observational route and an ordinary route
bound to one project.
Confidence: high -
[evidence](evidence/uo-review-reads-authorize-by-bearer-and-project-binding-not-owner.md).
`kernel_route_scope` (`crates/daemon/src/kernel_routes/mod.rs:441`);
`bind_review` (`crates/daemon/src/memory_reviewer/wire.rs#bind_review`);
`crates/daemon/src/lib.rs#is_observational`.
Existing check:
`review_operations_are_disabled_without_module_authority_and_list_and_read_receipts_under_it`
(`crates/daemon/tests/memory_reviewer_wire.rs:15`);
`an_observational_route_reads_the_same_outcomes_as_an_ordinary_route`
(`crates/daemon/tests/memory_reviewer_wire.rs:260`);
`review_use_outcome_counts_serves_and_later_disputes_of_one_decision`
(`crates/daemon/tests/memory_reviewer_wire.rs:686`). Status: unaudited.
Impact: A per-owner read would contradict K5; the #1157 read follows the bearer
rule.
Open questions:
- Lead L3: the spec's "owner-only" read has no wire principal; restated in C17.

### uo-p-baseline-rotation-refuses-previous-family-untouched

Type: safety
Reachability: default-production
Status: active
Exercised: yes - a fixture family at the previous baseline digest with a valid
marker is opened by this binary
Guarantee: A Kernel family at the previous baseline opens as `IdentityMismatch`
with its main file and `-wal` byte-identical; a new family contains both
use-outcome tables and its digest equals the pinned literal.
Check: `always` - the previous-family open returns `IdentityMismatch` with equal
bytes before and after, and the compiled digest equals the pinned literal;
checked on every run of the Kernel tests.
Fault/timing angle: none
Required faults and enabling state: A fixture database at the `a0e3f2993` digest
(`13437d62f69c77d1f5bdad72195473d1f409c2647efecdcac660554e5c1db07b`) opened by
this binary.
Confidence: high -
[evidence](evidence/uo-p-baseline-rotation-refuses-previous-family-untouched.md).
the fixture `crates/kernel/tests/fixtures/prior_kernel_baseline.sql` is the
previous `sqlite_schema` text verbatim; the test asserts its digest before the
open (`crates/kernel/tests/kernel_open.rs:594`).
Existing check:
`a_family_created_under_the_previous_baseline_is_refused_untouched`
(`crates/kernel/tests/kernel_open.rs:582`);
`kernel_schema_digest_is_pinned_to_the_frozen_v1_shape`
(`crates/kernel/tests/kernel_schema.rs:600`);
`kernel_schema_object_inventory_is_pinned_by_kind_and_name`
(`crates/kernel/tests/kernel_schema.rs:1901`);
`kernel_schema_has_one_ordered_full_shape`
(`crates/kernel/tests/kernel_schema.rs:152`). Status: unaudited.
Impact: A silent in-place schema change, or an unreviewed rotation.
Open questions: None.

### uo-p-served-set-and-identity-never-rewritten

Type: safety
Reachability: default-production
Status: active
Exercised: yes - direct SQL attempts every forbidden transition on both tables
Guarantee: After commit, the identity columns, `served_commit_seq`,
`session_role`, `recorded_at`, the classification columns, `decision_count`,
`session_seq`, the session rows, and the decision rows never change; `deleted_at`
is set once, `last_transform_at` never decreases, retirement is set once, no row
is deleted, a record is served at a commit before the one that records it, and an
admission citation names a recorded serve when its row is written, never
changes, keeps its subject and commit sequence, and its row is never deleted.
Check: `always` - every forbidden update or delete aborts under a named trigger,
`INSERT OR REPLACE` aborts through the delete trigger on every table including
`admission_decisions`, a decision row inserted once `decision_count` rows exist,
once a later commit exists, or naming another `session_seq` or
`served_commit_seq` than its record aborts (so a Kernel-written set is sealed at
its commit, and any record's set is sealed by the next commit), a record naming
another session's `session_seq` fails its foreign key, a row with
`served_commit_seq >= created_commit_seq` or `decision_count < 0` fails its
CHECK, a decision row naming a registry object of another kind or one that was
absent or retired at `served_commit_seq` aborts, and an admission row naming an
unrecorded serve fails its foreign key.
Fault/timing angle: A raw insert after the recording commit while that commit
is still the newest.
Required faults and enabling state: Direct SQL for each forbidden transition,
including REPLACE and a post-commit decision-row append.
Confidence: high -
[evidence](evidence/uo-p-served-set-and-identity-never-rewritten.md). triggers
in the `use_outcomes` and `use_outcome_decisions` components
(`crates/kernel/src/schema.rs:194`); the `admission_decisions_citation_no_delete`
trigger (`crates/kernel/src/schema.rs:164`); `recursive_triggers` is on for
every Kernel connection.
Existing check: `use_outcome_identity_and_served_set_are_never_rewritten`
(`crates/kernel/tests/kernel_schema.rs:2212`);
`use_outcome_classification_and_identity_shapes_are_checked`
(`crates/kernel/tests/kernel_schema.rs:2429`);
`an_admission_citation_names_a_recorded_use_outcome_and_never_changes`
(`crates/kernel/tests/kernel_schema.rs:2568`). Status: unaudited.
Impact: History rewriting defeats the witness the record exists to be.
Open questions:
- OQ3-10: a session that continues after its delete reuses its identity at an
  equal composition; resolved at #1155 ticketing as an accepted loss (gap G2).

### uo-p-classification-sensitive-local-only-no-remote-egress

Type: safety
Reachability: default-production
Status: active
Exercised: yes - CHECK refusals by SQL and a serve that creates no registry or
evidence row
Guarantee: Every serving record carries `sensitive`, `local_only`, and
`use_outcome_capture`, every session row carries `sensitive` and `local_only`,
the DDL refuses any other value, and no serve creates a
registry object, evidence row, change event, or outbox entry.
Check: `always` - inserts with `normal`, `secret`, `remote_allowed`, or
`canonical` fail the CHECK; a serve leaves the registry, evidence, change-event,
and outbox counts unchanged; the class rule denies Remote for `sensitive`.
Fault/timing angle: none
Required faults and enabling state: Inserts with `normal` and `remote_allowed`;
a serve through the envelope.
Confidence: high -
[evidence](evidence/uo-p-classification-sensitive-local-only-no-remote-egress.md).
CHECKs in the `use_outcomes` DDL (`crates/kernel/src/schema.rs:194`); the insert
names the classes as literals in its `INSERT` statement
(`crates/kernel/src/use_outcome.rs:345-352`).
Existing check: `use_outcome_classification_and_identity_shapes_are_checked`
(`crates/kernel/tests/kernel_schema.rs:2429`);
`a_serve_creates_no_registry_or_evidence_row_and_its_class_denies_remote`
(`crates/kernel/tests/kernel_use_outcome.rs:382`). Status: unaudited.
Impact: A stop condition of the plan: a Remote-eligible serving record.
Open questions:
- Backup classification: the backup scan reads every table with a
  `sensitivity_class` column, so a Kernel holding a serving record classifies as
  at least `sensitive`. Conclusion: resolved by the scan in
  `crates/kernel/src/backup.rs`; no new record.

### uo-p-disputed-after-serve-from-committed-events-only

Type: safety
Reachability: default-production
Status: active
Exercised: yes - one serve and nine admission rows cover every case of the rule
Guarantee: For a serve at `served_commit_seq = n`, `disputed_after_serve` is
true exactly when a committed `mark_disputed` or `contradict` on the served
object and its registry lineage has a commit sequence greater than n.
Check: `always` - an event at n + k sets the flag; an event at or before n, a
`mark_stale`, a null-commit row, another lineage, or no event does not; two
events in one commit set it once.
Fault/timing angle: Two qualifying events in one commit.
Required faults and enabling state: A serve at n; dispositions at n + k, at n,
and before n; a null row and another lineage by SQL.
Confidence: high -
[evidence](evidence/uo-p-disputed-after-serve-from-committed-events-only.md).
the join is `crates/kernel/src/use_outcome.rs:198-236`, using the admission
lineage text through `crates/kernel/src/admission.rs:987`.
Existing check:
`disputed_after_serve_counts_only_later_committed_disputes_on_the_same_lineage`
(`crates/kernel/tests/kernel_use_outcome.rs:401`);
`disputed_after_serve_is_judged_against_each_serve`
(`crates/kernel/tests/kernel_use_outcome.rs:827`). Status: unaudited.
Impact: A prior dispute or a stale mark counted as harm after the serve.
Open questions:
- A decision disputed then re-approved still counts: event existence counts
  (resolved at #1154 ticketing).

### uo-p-sweep-retires-only-expired-uncited-rows

Type: safety
Reachability: default-production
Status: active
Exercised: yes - expiry, backlog drain, cited and uncited records, and a
citation committed after selection
Guarantee: The expiry sweep retires a record only when `retain_until` is before
the cutoff and no committed admission row with a live subject cites it, at most
64 per call in one commit keyed by a digest of the page, each under its own
reserved receipt keyed by cutoff and id, rechecked inside that commit; a page
that retires nothing commits nothing; the Kernel maintenance slice calls it once
per pass whenever the Kernel is Ready.
Check: `always` - after a sweep at t, every record it retired had `retain_until
< t` and no live citation at its commit; a backlog of N uncited records drains
in ceil(N / 64) calls (R10); a page another sweep committed at the same cutoff
replays, retires nothing, and reports the cited rows its scan read; a record
kept by a citation at a cutoff retires at that cutoff once uncited; one
maintenance pass with the Kernel Ready runs one sweep (AC16, a bound in passes
rather than an unbounded eventually).
Fault/timing angle: A citation committed between selection and the retiring
commit.
Required faults and enabling state: An expired record; an expired cited record;
70 expired records; a citation inserted after selection.
Confidence: high -
[evidence](evidence/uo-p-sweep-retires-only-expired-uncited-rows.md).
`expire_use_outcomes` (`crates/kernel/src/use_outcome.rs:687`); predicate
`crates/kernel/src/use_outcome.rs:180`; recheck `retire_due_use_outcome`
(`crates/kernel/src/use_outcome.rs:824`); receipt
`crates/kernel/src/local_file.rs:438`.
Existing check: `expiry_retires_an_expired_record_under_a_reserved_receipt`
(`crates/kernel/tests/kernel_use_outcome.rs:569`);
`an_expiry_backlog_drains_one_page_per_call`
(`crates/kernel/tests/kernel_use_outcome.rs:631`);
`an_expired_record_cited_by_a_live_report_is_retained`
(`crates/kernel/tests/kernel_use_outcome.rs:701`);
`a_record_cited_after_selection_is_kept`
(`crates/kernel/src/use_outcome.rs:971`);
`a_page_another_sweep_committed_at_the_same_cutoff_replays`
(`crates/kernel/src/use_outcome.rs:999`);
`a_record_retired_after_selection_at_another_cutoff_is_skipped`
(`crates/kernel/src/use_outcome.rs:1062`);
`a_record_kept_at_a_cutoff_retires_at_that_cutoff_once_uncited`
(`crates/kernel/src/use_outcome.rs:1083`);
`the_cited_count_covers_the_rows_read_before_the_page_fills`
(`crates/kernel/tests/kernel_use_outcome.rs:957`);
`the_sweep_and_the_reads_use_their_indexes`
(`crates/kernel/src/use_outcome.rs:1100`);
`the_maintenance_slice_expires_use_outcomes_with_the_activation_gate_closed`
(`crates/daemon/src/memory_reviewer/lifecycle.rs:870`);
`a_cancelled_slice_stops_before_the_use_outcome_sweep`
(`crates/daemon/src/memory_reviewer/lifecycle.rs:969`);
`a_cited_use_outcome_kept_by_the_sweep_is_not_progress`
(`crates/daemon/src/memory_reviewer/lifecycle.rs:900`). Status: unaudited.
Impact: A report loses the record it cites, or records never age out.
Open questions:
- OQ3-8 resolved at #1154 ticketing: "live" means the citing row's subject
  object is unretired. Until P4 U3 writes the column, no production row cites a
  record.

### uo-p-record-survives-session-delete

Type: safety
Reachability: default-production
Status: active
Exercised: yes - the Kernel arm (no delete of either table succeeds, a retired
record stays readable) and the `session.delete` arm (every record and decision
row read before the delete reads the same after `ok`, across a stop between the
stores and a retry; the tests run no serve beside the delete)
Guarantee: After `session.delete` answers `ok`, every serving record and
decision row of the session that was readable before it is readable after it,
with the same ids. A serve whose write lands beside the delete may add a record,
for a served set the session has no record of, and removes none (OQ3-10).
Check: `always` - the record ids and decision ids of the session read before
any delete path are a subset of those read after it, and every record read
before keeps its decision ids.
Fault/timing angle: A delete with the Kernel unavailable at step 1 and a retry.
Required faults and enabling state: A session with records, then a delete
(Kernel arm: direct SQL deletes).
Confidence: high - [evidence](evidence/uo-p-record-survives-session-delete.md).
the delete triggers and the retained read hold the Kernel arm (`served_set`
(`crates/kernel/src/use_outcome.rs:536`)); the `session.delete` step only sets
`deleted_at` (`mark_use_outcomes_deleted`
(`crates/kernel/src/use_outcome.rs:426`)).
Existing check: `use_outcome_identity_and_served_set_are_never_rewritten`
(`crates/kernel/tests/kernel_schema.rs:2212`);
`disputed_after_serve_counts_only_later_committed_disputes_on_the_same_lineage`
(`crates/kernel/tests/kernel_use_outcome.rs:401`) (a retired record stays
readable);
`a_delete_marks_the_records_before_the_memory_rows_go_and_a_retry_keeps_the_first_time`
(`crates/daemon/src/use_outcome_lifecycle_tests.rs:41`);
`a_delete_with_nothing_live_commits_nothing_and_an_unready_kernel_converges_on_retry`
(`crates/daemon/src/use_outcome_lifecycle_tests.rs:90`). Status: unaudited.
Impact: The record dies at the event it witnesses (KTD1).
Open questions:
- A serve write takes no capture gate, so a pass that committed before the
  delete can insert its record while the delete runs or after its Kernel step
  (OQ3-10); the count after the delete can then exceed the count before. The
  guarantee is preservation of the rows read before, and the cited tests
  construct no concurrent serve.

### uo-p-served-set-once-per-session-revision

Type: safety
Reachability: default-production
Status: active
Exercised: yes - the handler records one serve per served set across folds,
replays an equal set, and records one serve across a CAS retry
Guarantee: For one (project digest, harness, session, served-set digest), at
most one serve commit exists; a later fold at an equal digest under the same
harness and session role, at any `known_as_of`, replays and writes nothing,
while another harness or role at that key conflicts.
Check: `always` - commit-log rows under the serve key number 0 or 1, and a
replayed fold leaves the count unchanged.
Fault/timing angle: A CAS conflict that re-runs the attempt within one pass.
Required faults and enabling state: Two HARD folds with no Kernel change
between; a CAS retry.
Confidence: high -
[evidence](evidence/uo-p-served-set-once-per-session-revision.md). the writer
keys its commit by the project binding, `use-outcome`, the session, and the
served-set digest (`crates/daemon/src/use_outcome_writer.rs:464-467`); the
Kernel holds one record per identity tuple.
Existing check: `a_hard_fold_records_its_frozen_composition_once_per_served_set`
(`crates/daemon/src/use_outcome_writer_tests.rs:70`);
`an_equal_digest_replays_and_another_harness_or_role_conflicts`
(`crates/daemon/src/use_outcome_writer_tests.rs:131`);
`an_equal_served_set_at_a_later_known_as_of_replays`
(`crates/daemon/src/use_outcome_writer_tests.rs#an_equal_served_set_at_a_later_known_as_of_replays`);
`a_discarded_attempt_leaves_no_serve_and_the_retry_records_one`
(`crates/daemon/src/use_outcome_writer_tests.rs:343`);
`crates/daemon/src/use_outcome_writer_tests.rs#the_real_failure_paths_count_their_outcomes_and_bound_the_wait`;
`crates/daemon/src/use_outcome_writer_tests.rs#a_recorded_served_set_replays_while_another_writer_holds_the_writer`;
`every_kernel_error_maps_to_a_closed_outcome`
(`crates/daemon/src/use_outcome_writer_tests.rs#every_kernel_error_maps_to_a_closed_outcome`);
`an_emergency_pass_that_reruns_records_one_serve`
(`crates/daemon/src/use_outcome_writer_tests.rs#an_emergency_pass_that_reruns_records_one_serve`);
`a_pass_that_reruns_hands_its_serve_to_the_kernel_once`
(`crates/daemon/src/use_outcome_writer_tests.rs#a_pass_that_reruns_hands_its_serve_to_the_kernel_once`);
`a_hard_fold_answers_while_another_writer_holds_the_kernel_writer`
(`crates/daemon/src/use_outcome_writer_tests.rs#a_hard_fold_answers_while_another_writer_holds_the_kernel_writer`);
`a_fold_past_the_writes_in_flight_counts_a_deadline_and_a_later_fold_repairs_it`
(`crates/daemon/src/use_outcome_writer_tests.rs#a_fold_past_the_writes_in_flight_counts_a_deadline_and_a_later_fold_repairs_it`);
Kernel half:
`duplicate_and_malformed_serves_are_refused_without_rows`
(`crates/kernel/tests/kernel_use_outcome.rs:215`),
`a_repeated_serve_intent_replays_and_a_rebound_key_conflicts`
(`crates/kernel/tests/kernel_use_outcome.rs:791`). Status: unaudited.
Impact: Duplicates inflate served counts and P7 removal sets.
Open questions:
- Receipts last for the database incarnation and serving records for the
  retention window, so a fold at a served set whose record expired replays with
  no live record; recorded as a gap beside G2 (needs human input).
- The receipt key omits the harness while the record identity carries it, so one
  session id served under two harnesses at one served set is a lasting conflict;
  the design takes session ids as unique within a project (needs human input).
- A deadline, an unready Kernel, or a lost fence leaves the serve for a later
  write at its digest: a later HARD fold that another input requests over the
  same served set, such as context pressure. A pass hands its serve over once,
  as it ends, that of the block in its answer: a rerun does not retry it. The pass
  hands the write to a tracked blocking job and answers while the job waits for
  the Kernel writer; when every write slot is taken, the write is counted
  `deadline` and repaired the same way. A session whose composition never folds
  HARD again at that set stays unrecorded. A conflict and a refusal are not
  repaired by a later fold.
- Does the detached write stand as the resolution of OQ3-5, which resolved the
  write as inline within the pass's remaining budget? Commit `6d15ee29c` moved
  it to the tracked blocking job with its own 250 ms writer wait, which is the
  budget AC6 then names, and the measured wait the ticket asked for is recorded
  by `the_real_failure_paths_count_their_outcomes_and_bound_the_wait` (needs
  human input).

### uo-p-served-ids-equal-frozen-composition

Type: safety
Reachability: default-production
Status: active
Exercised: yes - the recorded ids equal the ids of the stored objects the
fold's snapshot renders, before and after a composition change and a
dispute, and the record a CAS retry writes names the retry's persisted
composition; two snapshot unit tests show the lines of the `ALSO_IN_MEMORY`
and of the `CHANGED_SINCE_STATED` element add no id
Guarantee: The stored decision set equals, as a set, the object ids of the
snapshot rows that deliver a stored object, which are the rendered rows
outside the `ALSO_IN_MEMORY` and the `CHANGED_SINCE_STATED` element, of the
composition the same fold persisted, or of the m0 that the same pass composed for its answer alone
(`crates/daemon/src/transform.rs#m0_may_be_of_another_root`).
Check: `always` - for every committed serve, the stored ids equal the ids
of the stored objects the frozen snapshot of that attempt renders.
Fault/timing angle: A CAS retry; a composition change between passes.
Required faults and enabling state: A read trimmed by the token budget; a CAS
retry.
Confidence: high -
[evidence](evidence/uo-p-served-ids-equal-frozen-composition.md). the ids and
digest come from the pinned snapshot the same fold froze (`served_ids`
(`crates/daemon/src/canonical_memory.rs#served_ids`), `served_set_digest`
(`crates/daemon/src/canonical_memory.rs#served_set_digest`)), and the Kernel refuses ids that
disagree with the digest.
Existing check: `a_hard_fold_records_its_frozen_composition_once_per_served_set`
(`crates/daemon/src/use_outcome_writer_tests.rs:70`);
`a_dispute_between_folds_records_the_next_served_set_without_it`
(`crates/daemon/src/use_outcome_writer_tests.rs#a_dispute_between_folds_records_the_next_served_set_without_it`);
`the_served_set_digest_names_the_rendered_ids_and_not_their_bytes`
(`crates/daemon/src/canonical_memory.rs#the_served_set_digest_names_the_rendered_ids_and_not_their_bytes`);
`rows_past_the_memory_budget_are_neither_injected_nor_digested`
(`crates/daemon/src/canonical_memory.rs#rows_past_the_memory_budget_are_neither_injected_nor_digested`);
`the_element_is_served_as_no_object_and_enters_the_revision`
(`crates/daemon/src/canonical_memory.rs#the_element_is_served_as_no_object_and_enters_the_revision`);
`the_lines_on_changed_rules_enter_the_revision_and_serve_no_object`
(`crates/daemon/src/canonical_memory.rs#the_lines_on_changed_rules_enter_the_revision_and_serve_no_object`);
`a_fold_whose_boundary_read_fails_after_its_commit_records_its_serve`
(`crates/daemon/src/use_outcome_writer_tests.rs#a_fold_whose_boundary_read_fails_after_its_commit_records_its_serve`);
Kernel half:
`duplicate_and_malformed_serves_are_refused_without_rows`
(`crates/kernel/tests/kernel_use_outcome.rs:215`),
`session_roles_round_trip_and_the_served_set_digest_is_order_free`
(`crates/kernel/tests/kernel_use_outcome.rs:812`). Status: unaudited.
Impact: The record names findings the session never saw.
Open questions: None.

### uo-p-no-row-when-memory-disabled

Type: safety
Reachability: explicit-config-only
Status: active
Exercised: yes - a route bound with memory disabled folds HARD and attempts no
write
Guarantee: A route bound with `memory.enabled` off produces no serving record on
any pass.
Check: `always(!X)` - X is "a record exists for a session whose binding had
memory disabled"; a forbidden state with no dedicated detection point.
Fault/timing angle: none
Required faults and enabling state: A route bound with `/memory/enabled: false`,
then HARD folds on both engines.
Confidence: high - [evidence](evidence/uo-p-no-row-when-memory-disabled.md). a
disabled route takes no read, so `env.project_memory` is `None` and
`record_use_outcome` (`crates/daemon/src/lib.rs#record_use_outcome`) returns before any write.
Existing check: `only_an_available_composition_is_recorded`
(`crates/daemon/src/use_outcome_writer_tests.rs:181`). Status: unaudited.
Impact: Consent violation (R5).
Open questions: None.

### uo-p-no-row-for-withheld-composition

Type: safety
Reachability: default-production
Status: active
Exercised: partial - a withheld read attempts no write, the first Available
read after it records once, and an empty Available composition records a serve
with no decision rows; the withheld arm runs with the Kernel unopened for the
whole pass and the Available read's rows are seeded after it, so a Kernel that is
Starting at the read and Ready at the write, and a withheld then Available read
of equal rows, are not constructed
Guarantee: A fold that persists a withheld composition writes no serving record;
an Available snapshot with zero rows at a tip of at least one commit attempts a
record with zero decision rows, which exists once the write lands as `written`
or as `replayed` against a live record; a receipt that outlives its expired
record replays with no live row (the open question under
`uo-p-served-set-once-per-session-revision`). At tip 0 (a Kernel with no commit) the
composition names no commit, `served_commit_seq` has no row to reference, and
the writer records nothing; the Kernel refuses `served_commit_seq = 0` as
`InvalidInput`.
Check: `always(!X)` - X is "a record whose fold persisted a withheld
composition". The positive arm is exercised, not guaranteed: an Available
zero-row composition whose write lands against a live or absent record leaves
a record whose `served_set` read answers zero decision ids, while a `deadline`, `kernel_unavailable`, or lost
fence leaves no record until a later HARD fold at the same served set writes or
replays it (`uo-p-served-set-once-per-session-revision`).
Fault/timing angle: A Kernel Ready for the write but starting at the read.
Required faults and enabling state: A Kernel starting or a refused tip or
visible-row read at read time, then a HARD fold.
Confidence: high - [evidence](evidence/uo-p-no-row-for-withheld-composition.md).
the writer acts only on `CanonicalMemoryRead::Available` (`record_use_outcome`
(`crates/daemon/src/lib.rs#record_use_outcome`)).
Existing check: `only_an_available_composition_is_recorded`
(`crates/daemon/src/use_outcome_writer_tests.rs:181`);
`a_withheld_read_then_an_available_read_of_the_same_rows_records_once`
(`crates/daemon/src/use_outcome_writer_tests.rs#a_withheld_read_then_an_available_read_of_the_same_rows_records_once`);
`the_real_failure_paths_count_their_outcomes_and_bound_the_wait`
(`crates/daemon/src/use_outcome_writer_tests.rs#the_real_failure_paths_count_their_outcomes_and_bound_the_wait`);
Kernel half:
`served_set_answers_records_and_distinguishes_no_record_from_an_empty_serve`
(`crates/kernel/tests/kernel_use_outcome.rs:164`). Status: unaudited.
Impact: A record claiming a serve that did not render.
Open questions:
- OQ3-11 resolved at #1155 ticketing: an empty Canonical composition writes a
  record with zero decision rows.
- Tip 0, raised in #1176 review: `UseOutcomeSpec::validated_retain_until`
  (`crates/kernel/src/use_outcome.rs:274-275`)
  requires `1 <= served_commit_seq < created_commit_seq` and the column
  references `commit_log`, so a serve at tip 0 is not recordable. The first
  commit of any kind ends that state. Resolved for this catalog by the carve-out
  in the guarantee; a genesis sentinel would be a #1155 decision.

### uo-p-producer-matches-request-subagent-flag

Type: safety
Reachability: default-production
Status: active
Exercised: yes - one `subagent` serve is asserted on each engine, with a
nonempty block on the first kept folding pass; primaries record `primary`
on both.
Guarantee: The stored `session_role` is `subagent` exactly when the writing
pass's effective subagent flag was true.
Check: `always` - the stored role equals the flag of the pass that wrote the
serve.
Fault/timing angle: none
Required faults and enabling state: A child on each engine with a committed
freeze of an available composition; a primary on each engine.
Confidence: high -
[evidence](evidence/uo-p-producer-matches-request-subagent-flag.md). The role
comes from the pass's `is_subagent`. The folding child can record at a
committed initial or rebuilt block freeze without a HARD; the additive
child takes the HARD path.
Existing check:
`crates/daemon/src/use_outcome_writer_tests.rs#the_session_role_follows_the_pass_subagent_flag_on_each_engine`;
Kernel half:
`session_roles_round_trip_and_the_served_set_digest_is_order_free`
(`crates/kernel/tests/kernel_use_outcome.rs:812`). Status: unaudited.
Impact: Harm attributed to the wrong session kind.
Open questions:
- OQ3-9 resolved at #1154 ticketing: the column is `session_role`.

### uo-p-deleted-at-iff-session-delete-kernel-step

Type: safety
Reachability: default-production
Status: active
Exercised: yes - a delete marks the records before the memory delete; a stop
between the stores, an unknown commit outcome, and a Kernel that is not Ready
each converge on one repeat that keeps the first timestamp; a second delete
marks records written after the first; a route teardown leaves the records live
Guarantee: `deleted_at` is set on a record exactly when a `session.delete` for
the session committed a Kernel step that selected it as live, before the
memory-store delete; a record expiry retired before that step keeps its state,
a serve published after it stays live until a later delete (OQ3-10), and route
teardown leaves it null.
Check: `always` - after `ok` every record the Kernel step selected as live has
`deleted_at` set and the memory rows are gone; a record expiry retired before
the delete keeps its state with `deleted_at` null, and a serve whose job lands
after the step is live until the next delete (OQ3-10); after teardown it is
null; after
`kernel_unavailable` the memory rows are in place, those of the session's waiting
messages untouched when the Kernel was not Ready and ended once the write ahead
of the step's first commit had committed, and `deleted_at` is null when the Kernel was not Ready and set
when the step's commit ran and its answer was an error; one repeat with the
Kernel Ready completes `ok` and keeps the first timestamp (R9).
Fault/timing angle: A stop between the stores, then a retry.
Required faults and enabling state: A delete with the Kernel available; one with
it starting; a route close without delete.
Confidence: high -
[evidence](evidence/uo-p-deleted-at-iff-session-delete-kernel-step.md). the step
runs inside the capture gate after the descriptor retirement and before the
memory delete (`delete_kernel_step` (`crates/daemon/src/lib.rs#delete_kernel_step`)); the
envelope selects the session's live records under the writer
(`mark_use_outcomes_deleted` (`crates/kernel/src/use_outcome.rs:426`)), and the
set-once trigger refuses a changed value (`crates/kernel/src/schema.rs:194`).
Existing check:
`a_delete_marks_the_records_before_the_memory_rows_go_and_a_retry_keeps_the_first_time`
(`crates/daemon/src/use_outcome_lifecycle_tests.rs:41`);
`a_delete_with_nothing_live_commits_nothing_and_an_unready_kernel_converges_on_retry`
(`crates/daemon/src/use_outcome_lifecycle_tests.rs:90`);
`a_delete_step_with_an_unknown_outcome_converges_on_retry`
(`crates/daemon/src/use_outcome_lifecycle_tests.rs:144`);
`a_second_delete_marks_records_written_after_the_first`
(`crates/daemon/src/use_outcome_lifecycle_tests.rs:184`);
`a_route_torn_down_after_a_hard_fold_leaves_its_records_live`
(`crates/daemon/src/use_outcome_lifecycle_tests.rs:215`);
`a_session_id_that_reads_as_a_secret_still_deletes`
(`crates/daemon/src/use_outcome_lifecycle_tests.rs:614`); Kernel half:
`a_session_delete_marks_each_live_record_once`
(`crates/kernel/tests/kernel_use_outcome.rs:1064`). Status: unaudited.
Impact: A deleted session reads as live, or a live one as deleted.
Open questions:
- A record written after the delete commits, by a pass on a route still bound to
  the session (OQ3-10), stays live until a later delete marks it; each delete
  selects the live records afresh under its own attempt key. This includes a
  pass answered before the delete whose serve job committed after it: the serve
  write is deferred to a tracked job that takes no capture gate, so a
  `session.delete` answered `ok` can be followed by a live record of that pass.
  The accepted loss (gap G2) covers both the continued session and this
  deferred write.
- A fold after a delete over a composition the deleted record already holds
  replays that record, so the continued session gains no live record for it
  until its composition changes (needs human input).
- A conflict or invalid input in the step answers `source_retirement_failed` and
  counts no lifecycle name; the closed names cover the marked, nothing-live, and
  unavailable outcomes only.
- The step marks every live record of the session in one `UPDATE` under one
  commit with no row bound or deadline (`mark_session_deleted`,
  `crates/daemon/src/use_outcome_writer.rs:320-352`), so it holds the writer
  and the delete's blocking worker for a time that grows with the session's
  live records; the captured-source retirement before it pages. Whether a
  session can accumulate enough live records to need paging is an owner
  decision (needs human input).

### uo-p-last-transform-at-monotone-per-committing-pass

Type: safety
Reachability: default-production
Status: active
Exercised: yes - a committing pass advances the value, a non-committing pass and
a pass whose clock reads before the stored value leave it, a Kernel unavailable
or a held writer skips it with the pass `ok`, and the next committing pass
catches up; the spent-budget arm is checked at the writer function with a
spent `PassWriteBudget`, not through a pass
Guarantee: `last_transform_at` never decreases on a session's serving record,
and only a pass whose response committed updates it.
Check: `always` - after every pass the value is at least the old value, and
unchanged when the pass did not commit.
Fault/timing angle: Two passes with skewed clocks.
Required faults and enabling state: A committing then a non-committing pass; a
Kernel unavailable at the write.
Confidence: high -
[evidence](evidence/uo-p-last-transform-at-monotone-per-committing-pass.md). the
committed pass whose memory is on, by its route and by the member it carries,
and whose serve did not take the touch makes it once its response is built
(`after_pass`, `AfterPass::run`): after
the pass's breadcrumbs it checks the session's live records and updates them
with a Kernel wait of its own (`touch_after_serve`), in an after-pass job when
a slot is free and on the pass's own thread when none is; a pass that handed its
serve to a tracked job leaves the touch to that job, which checks and updates
after its serve attempt, whatever that serve answered, with a Kernel wait of its
own (`touch_after_serve`
(`crates/daemon/src/use_outcome_writer.rs:392`)); the Kernel update moves
only live records whose value is null or earlier, in one fenced transaction
with no commit that holds only the writer (`advance_use_outcome_last_transform`
(`crates/kernel/src/use_outcome.rs:633`)).
Existing check: `last_transform_at_moves_forward_only_on_committing_passes`
(`crates/daemon/src/use_outcome_lifecycle_tests.rs:234`);
`a_held_writer_skips_the_update_and_the_next_committing_pass_catches_up`
(`crates/daemon/src/use_outcome_lifecycle_tests.rs:321`);
`a_committing_pass_with_a_current_record_takes_no_writer`
(`crates/daemon/src/use_outcome_lifecycle_tests.rs:369`);
`a_spent_pass_budget_skips_the_touch`
(`crates/daemon/src/use_outcome_lifecycle_tests.rs:424`);
`a_serve_deadline_leaves_the_touch_its_own_kernel_wait`
(`crates/daemon/src/use_outcome_lifecycle_tests.rs:453`);
`a_serve_that_spends_its_wait_leaves_the_touch_a_budget_of_its_own`
(`crates/daemon/src/use_outcome_lifecycle_tests.rs:492`);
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
Impact: A wrong last-activity attribution.
Open questions:
- OQ3-6 resolved at #1156 ticketing: a fenced, receipt-free monotone update.
- The pass budget is the 250 ms Kernel wait the pass spends across the touch's
  staleness read and its write (`PassWriteBudget`); the daemon carries no other
  pass deadline. The touch bounds its connection waits, its begin, and its
  statements by that budget. A pass that handed its serve to a tracked job
  makes no touch of its own: the job touches after its serve attempt, whatever
  the serve answered, under a budget of
  the same size, so the serving pass's record carries that pass's time and the
  response waits on neither write.
- Cost: every committing pass of a session with a stale live record (a value
  null or before the pass's time; the staleness read skips the writer
  otherwise) makes one fenced
  commit, on a scoped thread beside the response build, so its device flush
  overlaps the memory-store flush of the pass trace. Measured on this host
  (release build, one session with one record, paired runs of 240 committing
  passes): with a fixed 1 ms flush on tmpfs the committing pass p50 is 4.86 ms
  against 5.90 ms for the touch made before the response build; on XFS over
  EBS NVMe it is 8.68 to 8.95 ms against 9.99 to 10.17 ms. A coarser stale
  predicate would skip most of these commits and changes the
  per-committing-pass rule (needs human input).
- A pass that commits and then fails its boundary read answers an error before
  the settle step; it hands off its serve, and the job's touch advances the
  record with that pass's time, because the pass committed
  (`a_fold_whose_boundary_read_fails_after_its_commit_records_its_serve`).
  When every write slot is taken, the serve counts `deadline`, no job runs, and
  the error path makes no touch of its own, so the record keeps its earlier
  value until the next committing pass; no lifecycle name counts that skip. A
  committed boundary-failure pass that froze no composition hands off no serve
  and makes no touch either, with the same catch-up on the next committing
  pass.
- A committing pass that lands while an earlier pass's serve job still waits
  for the writer finds no record at its staleness check and touches nothing;
  the job then advances the record to its own pass's time, and the later
  pass's time is recorded by the next committing pass. This is the convergence
  a skipped touch already has; whether the attribution must name that later
  pass without a further pass is an owner decision (needs human input).
- The advance updates every stale live record of the session in one statement
  under the pass budget (`crates/kernel/src/use_outcome.rs:45-49`); a row set
  the budget cannot cover is interrupted and rolled back whole, and each later
  committing pass repeats the attempt, so a session with enough stale records
  never catches up. Paging the update, or one activity timestamp per session,
  would bound it; the row count a session can reach is an owner decision
  (needs human input).
- A session rebound to a route with memory disabled keeps its records untouched
  by those passes, because such a route takes no Kernel read (C2); a pass that
  carries `memory_enabled` as `false` leaves them untouched for the same reason.
- A pass with an earlier clock selects no record, because the update filters on
  a stored value before `now`; the trigger never sees a decrease, and the pass
  ignores any write failure (C11).

### uo-p-counts-exact-and-unavailable-not-zero

Type: safety
Reachability: default-production
Status: active
Exercised: partial - the routed read answers (2, 1) for two serves with a
contradiction between them, skips a retired serve, answers (0, 0) for a decision
never served, and answers an unready Kernel with its state and no count; the
Kernel read answers `Deadline` under a held reader pool; the CLI accepts 2^53,
refuses 2^53 + 1, and renders every other answer unavailable; a route whose
memory is off answers (0, 0) for a served decision, with and without an open
Kernel. The route's answer
for a read that fails while the Kernel is Ready has no daemon test.
Guarantee: On a route whose memory is on, served and disputed-after-serve
counts per decision are exact unsigned integers at one Kernel snapshot; a
Kernel that is not Ready answers its `unavailable` kernel state with no integer
on the wire, which the CLI renders as `unavailable`. On a route whose memory is
off the counts are 0, whatever the Kernel's state.
Check: `always` - on a route whose memory is on, k unretired records of which j
have a later dispute answer (k, j), and an unready Kernel answers no integer; a
route whose memory is off answers (0, 0) for a decision with a record; the client accepts 2^53 and refuses
2^53 + 1.
Fault/timing angle: none
Required faults and enabling state: A Kernel starting; one decision served to
two sessions with one later dispute; a served decision asked for on a route whose
memory is off.
Confidence: high -
[evidence](evidence/uo-p-counts-exact-and-unavailable-not-zero.md). one
statement counts the by-decision rows at one snapshot (`served_counts_for`
(`crates/kernel/src/use_outcome.rs:661`)); the handler answers counts or the
kernel state (`crates/daemon/src/memory_reviewer/wire.rs#handle_review_use_outcome`); the client
decodes each count with `exactCount` and renders any other answer unavailable
(`packages/cli/src/commands/review-wire.ts:344`).
Existing check:
`review_use_outcome_counts_serves_and_later_disputes_of_one_decision`
(`crates/daemon/tests/memory_reviewer_wire.rs:686`);
`review_use_outcome_answers_an_unready_kernel_with_its_state_and_no_count`
(`crates/daemon/src/use_outcome_lifecycle_tests.rs:643`);
`packages/cli/src/commands/review-wire.contract.test.ts:111`;
`packages/cli/src/commands/review-wire.contract.test.ts:141`;
`packages/cli/src/commands/review-wire.contract.test.ts:153`;
`packages/cli/src/commands/review.test.ts:781`;
`packages/cli/src/commands/review.test.ts:822-861`;
`packages/cli/src/commands/review.test.ts:863`; Kernel half:
`disputed_after_serve_is_judged_against_each_serve`
(`crates/kernel/tests/kernel_use_outcome.rs:827`) and
`disputed_after_serve_counts_only_later_committed_disputes_on_the_same_lineage`
(`crates/kernel/tests/kernel_use_outcome.rs:401`); the read bound:
`a_held_reader_pool_bounds_the_count_read`
(`crates/kernel/tests/kernel_use_outcome.rs:1802`) and
`review_use_outcome_reads_the_kernel_under_a_bounded_budget`
(`crates/daemon/tests/memory_reviewer_wire.rs:795`); the route whose memory is
off:
`crates/daemon/src/memory_off_tests.rs#a_route_whose_memory_is_off_hands_out_and_stores_nothing`.
Status: unaudited.
Impact: A zero misread as "no harm observed".
Open questions:
- OQ3-2 and OQ3-15 resolved at #1157 ticketing: a `review.use_outcome` method
  answering the Kernel state outcome when unready.
- `served_sessions` counts unretired serving records, one per (harness,
  session, served set), so a session served the decision at two served sets
  counts twice; the name follows the ticket.
- The counts cover the bound project only; another project's serves of the same
  decision are not counted.
- A failed read after the Kernel is Ready answers the kernel state its failure
  maps to. The read runs under a 5 s budget; a held reader pool stops the
  Kernel read with `Deadline` (`a_held_reader_pool_bounds_the_count_read`),
  which maps to `unavailable`/`store_busy`; no daemon test drives that
  state answer. AC19 (no identifier in logs or `host.status`) holds by
  inspection: the handler logs nothing and adds no status field.

## Relationship map

- Write path: `uo-composition-freeze-persists-at-every-hard-fold-site` and
  `uo-served-rows-are-the-frozen-m0-rows-between-hard-folds` supply the ids
  that `uo-p-served-ids-equal-frozen-composition` and
  `uo-p-served-set-once-per-session-revision` record; consent comes from
  `uo-memory-disabled-route-takes-no-canonical-read` and
  `uo-consent-gate-source-is-the-route-frozen-config`, which
  `uo-p-no-row-when-memory-disabled` and `uo-p-no-row-for-withheld-composition`
  depend on.
- Dispute join: `uo-known-as-of-is-the-tip-bound-read-sequence`,
  `uo-disputed-decision-is-hidden-on-auto-inject-and-labeled-on-explicit-search`,
  `uo-admission-reads-require-a-non-null-commit-seq`, and
  `uo-disposition-events-append-rows-and-newest-by-commit-seq-wins` are the
  conditions `uo-p-disputed-after-serve-from-committed-events-only` rests on.
- Retention: `uo-capture-expiry-retires-at-most-a-page-per-call-under-reserved-receipts`
  and `uo-expiry-keeps-pinned-and-cited-evidence` are the loop and liveness
  idiom `uo-p-sweep-retires-only-expired-uncited-rows` reuses.
- Lifecycle: `uo-session-delete-retires-kernel-sources-before-memory-rows-under-the-capture-gate`,
  `uo-route-teardown-purges-process-state-but-deletes-no-durable-row`, and
  `uo-per-session-pass-timestamps-die-with-the-session` bound
  `uo-p-deleted-at-iff-session-delete-kernel-step`,
  `uo-p-last-transform-at-monotone-per-committing-pass`, and
  `uo-p-record-survives-session-delete`; `uo-p-served-set-and-identity-never-rewritten`
  is the trigger floor under all three.
- Baseline and egress: `uo-kernel-opens-only-at-the-compiled-baseline-identity`
  and `uo-activation-gate-closes-on-kernel-baseline-or-incarnation-change`
  (disposition B) bound `uo-p-baseline-rotation-refuses-previous-family-untouched`;
  `uo-sensitive-class-denies-remote-and-unknown-egress-is-local-only` bounds
  `uo-p-classification-sensitive-local-only-no-remote-egress`.
- Observability: `uo-status-counters-are-closed-vocabulary-exact-integers-with-unavailable-not-zero`
  and `uo-review-reads-authorize-by-bearer-and-project-binding-not-owner`
  bound `uo-p-counts-exact-and-unavailable-not-zero`.
