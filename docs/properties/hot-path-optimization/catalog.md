# Hot-path optimization preservation supplement

## Rebase status, 2026-09-13

Relocation source anchors describe the implementation rebased onto
`e451a2b4`. Parent PR #523
merged at `2d408c11`, and its branch was deleted. The final PR targets main.
The [rebased receipt](existing-checks.md#rebased-working-tree-verification-2026-09-13)
separates focused checks from the historical `d6060f79` runs. The rebased daemon
has two known deadline failures. The full-workspace run also has an additional
timing-sensitive embedding failure; it is not green. Final Bun and focused
checks pass, as do the final all-target build, formatting, and workspace clippy.

## Scope and provenance

This supplement supplies reusable `/property-discovery-and-catalog` input for
a specification. It does not authorize implementation or create tickets.

### Historical discovery baseline, 2026-09-10

- The system is `eidnara`.
- The baseline is `913234433ae36a80a6e22c6aac14c7f9aab74386`.
- This is a working-tree supplement against that source baseline, not an
  artifact contained in the baseline commit.
- The source verification date is 2026-09-10.
- The supplied audit identifies five separate prior read-only discovery
  surfaces. Their summaries are retained under `_lenses/`; they are not test
  evidence or additional independent corroboration.
- The supplied scope includes that audit and in-repository code, documents,
  tests, and history. External plans and incident reports were not supplied.
  The owner approved this five-area scope on 2026-09-10 and confirmed that no
  additional external plan or incident evidence needs to govern it. This does
  not assert that no external documents exist.
- The task reports five prior independent evaluations of relevant existing
  catalogs. Those evaluations are not a fresh evaluation of this supplement.
  The separate review, local dispositions, and independent recheck are recorded
  in [portfolio-evaluation.md](portfolio-evaluation.md). Applying corrections
  is not another independent evaluation.
- The discovery audit imports no earlier exercise claims and runs no tests,
  campaigns, benchmarks, or query-plan experiments. Dated implementation
  sections are separate evidence, not a rewrite of that audit.

The records constrain preservation across selection pushdown, execution
placement, callback batching, history-budget calculation, and prepared-field
ownership changes. They do not claim an optimization exists or is faster.
Generic lifecycle, fencing, snapshot, redaction, and tokenizer obligations
remain in their canonical catalogs below.

The five-area specification is
[Spec: behavior-preserving hot-path optimization][spec-five-area].
Its approval covers this catalog's K, E, S, H, and R groups, not additional
concurrent supplements. [The publication receipt][receipt] records exact-body
verification and the local artifact boundary. That specification is closed
and superseded by [Spec: Hot-path latency (HP1)][spec-hp1], which names this
catalog and its [`latency-audit`](latency-audit/catalog.md) area as the
authority for its constraints.

## Implementation evidence, 2026-09-13

The E1-E3 records include [#438](https://github.com/ahrav/eidnara/issues/438)
evidence first collected over `f2c8eab0`, above base `96709d0e`, and retained
in `d6060f79`. Relocation anchors now refer to the rebased working tree.
Their evidence files retain the 2026-09-10 discovery baseline under explicit
historical headings with pinned source links. The [focused execution receipt](existing-checks.md#transform-unit-execution-receipt-2026-09-13)
records focused passes separately from the workspace runs that failed on the
two known baseline deadlines and the passing Bun repository gate. The two
deadline tests also pass individually, but the full workspace remains failed. These
updates do not claim a full pass, a measured speedup, or global E1 coverage.

## Reachability and boundaries

| Records | Class | Evidence and limit |
| --- | --- | --- |
| K1-K4 | default-production | [The transform read][pass-read] uses [the reader][memory-read]; [memory is enabled by default][memory-default]. Pressure requires a large valid input, not a feature flag. |
| E1-E3 | default-production | [General routed dispatch][dispatch] and [route close][close] are production paths. This label covers their existing lifecycle only. |
| S1-S2 | default-production | [Read callbacks][read-callback] and [fenced writes][write-callback] serve [ordinary memory-store operations][prepared-execute]. |
| H1-H4 | default-production | [HARD composition][hard-compose] reaches [the history renderer][history-render] and [wrapped retry][outer-retry]. Pressure requires workload construction. |
| R1-R3 | default-production | [Core preparation][core-prep] and [transaction preparation][transaction-prep] use [prepared fields][prepare-field] on durable writes. |

At the historical discovery baseline, transform-worker topology was unresolved.
The [dated E1 evidence](evidence/route-cleanup-waits-for-request-owned-physical-work.md#implementation-evidence-2026-09-13)
resolves it for transform units: the host joins them through
`RequestCtx::run_blocking`. Four daemon-wide unit permits are acquired before
snapshot `begin` and submission on both unit-backed lanes, and released before
Emergency95 awaits. Unpaged typed acceptance follows the permit; paged staging
accepts earlier and keeps that admission behavior. Read preflight remains before
the permit. Request-owned
charges travel with the pass. The kernel-route blocking helper remains outside
this seam.

History records cover HARD/refold rendering. Ordinary SOFT keeps existing m0
in the store but can replace m1 and other rendered units; pressure refold can rematerialize
m0. Pure Defer/SoftPlus replays the m0 of its retained prefix unchanged, except
on a folding route in two cases: its memory or automatic injection is off while the m0 rebuild is owed
(`crates/daemon/src/transform.rs#memory_disable_due`), or the stored m0
may be another project's
(`crates/daemon/src/transform.rs#m0_may_be_of_another_root`), as on a SOFT too. With automatic injection alone
off the answer of the first case serves the retained m0 without its memory block, where
`crates/daemon/src/transform.rs#m0_cut_of_memory` can cut it: it holds the system messages that the answer leaves
to it, and neither it nor m1 opens a memory block or a profile then. Every other such answer
serves an m0 composed for it, and the retained prefix stays stored,
but for the memory block that a changed principal takes out of it
(`crates/daemon/src/transform.rs#disown_foreign_memory`). Each such
pass composes again, and with memory injected it also walks the decisions of the
project under its own 250 ms budget where a summary stands; a SOFT that extends
coverage has made that walk once already. This lasts until a fold makes an m0 that
is proved. An m0 with no inventory that can be read asks for that fold at the next pass,
and one whose root row was lost waits for a fold of another cause; with two roots
recorded, a turned path or a root whose name is not UTF-8 no fold ends it. The
[core transitions][soft-core] and [daemon SOFT inputs][soft-inputs] establish
these distinct boundaries. The tokenizer catalog's blanket test-only label is stale:
[daemon/Cargo.toml:21-32][tokenizer-dependency] declares a normal dependency.
This supplement does not edit that catalog or import its reachability labels.

## Fixed reference identity

K1 and H1 use commit `913234433ae36a80a6e22c6aac14c7f9aab74386` as the
semantic reference, not the candidate implementation. K1 freezes
[read_visible][read-visible], [admission selection/folding][admission-reference],
and [canonical conversion][conversion-reference], including their ordering and
caps.
H1 freezes [history rendering][history-render], [wrapped retry][outer-retry],
[tokenization][tokenizer-reference], and [cache behavior][cache-reference].
The JSON bodies and SHA expectations in [render-golden.json][render-json],
[render-tight-golden.json][tight-json], [decay-store-shape.json][shape-json], and
[decay-store-differential.json][differential-json] have that exact source commit.
Their recorded provenance is retained, not regenerated from the candidate.

Choosing a test-only adapter or separate reference executable is packaging
work for `/testing:test-strategy`, not an unresolved acceptance rule. A copied
candidate helper cannot serve as the independent oracle. Corrupt excluded-row
error behavior was an owner gate before selection pushdown; the owner approved
suppression for rows outside the read's domain during #443. M1 and M5 below name the supplied optimization surfaces
(selection and prepared-field allocation), not tickets or prompt units.

## Index

| ID | Record | Type | Check |
| --- | --- | --- | --- |
| K1 | [canonical-memory-result-preserves-current-selection-pipeline][k1] | safety | always |
| K2 | [canonical-memory-irrelevant-candidates-do-not-consume-caps][k2] | safety | always |
| K3 | [canonical-memory-selection-pressure-is-exercised][k3] | reachability | sometimes |
| K4 | [canonical-memory-byte-pressure-is-exercised][k4] | reachability | sometimes |
| E1 | [route-cleanup-waits-for-request-owned-physical-work][e1] | safety | always |
| E2 | [request-work-accounting-covers-retained-resources][e2] | safety | always |
| E3 | [request-close-overlaps-live-work][e3] | reachability | sometimes |
| S1 | [guarded-callbacks-enforce-current-authority][s1] | safety | always |
| S2 | [callback-batching-preserves-observation-boundaries][s2] | safety | always |
| H1 | [history-budget-selection-preserves-reference-bytes][h1] | safety | always |
| H2 | [history-budget-boundaries-remain-distinct][h2] | safety | always |
| H3 | [history-budget-pressure-paths-are-exercised][h3] | reachability | sometimes |
| H4 | [history-outer-retry-pressure-is-exercised][h4] | reachability | sometimes |
| R1 | [prepared-field-output-and-audit-policy-agree][r1] | safety | always |
| R2 | [preparation-refusal-does-not-append-audit-state][r2] | safety | always |
| R3 | [redaction-audit-does-not-depend-on-retained-payload][r3] | safety | always |

The distribution is eleven `always` checks and five `sometimes` checks.
There is no new liveness claim with an invented deadline. A route-close budget
can defer cleanup until work stops, and forced shutdown can end in fatal
refusal; neither is proof that arbitrary work terminates.

## Canonical read

### canonical-memory-result-preserves-current-selection-pipeline

Type: safety
Reachability: default-production
Status: active
Exercised: partial - #443 pushes the domain/kind selection into the served
query and judges each distinct approval once.
`crates/kernel/tests/kernel_canonical_read.rs`
`the_domain_selection_equals_the_filtered_full_read` compares the pushed-down
read with the full read filtered in Rust, on both surfaces, over approved
dependents and other-domain rows; the `kernel_admission` approval, revocation,
and lineage tests pass unchanged on the batched approval judgment. No
comparison against the fixed baseline commit's rendered bytes runs yet. Two
review-time differentials (the previous per-row approval query beside the
batched one, and every served read shape before and after the history fold
moved into Rust) are not committed, so the repository cannot reproduce their
results; they are recorded as unresolved below, not as evidence.
`admission::tests::history_fold_ranks_rows_as_the_served_sql_does`,
`the_latest_own_row_at_a_shared_commit_is_the_greater_identifier`,
`the_served_fold_judges_own_history_consistency_as_the_authority_sql_does`, and
`a_surface_aware_read_omits_only_hidden_rows` pin the fold to the SQL it
replaced, and `the_served_fold_is_under_the_serving_digest` keeps the fold
under the policy digest.
`the_domain_selection_folds_the_evidence_class_of_a_decision_kind_artifact`
covers an artifact ingested with `object_kind` `decision`, whose class lives
on `evidence_meta`.
A pass can take the list of a domain's visible decisions that an earlier pass
read, before the session filter and the caps
(`crates/daemon/src/kernel_routes/kept_lists.rs#decisions`), for the `memory`
domain's rows and for the two reads that find the project's beginning for the
unread documents. The
recorded files and the block-order judgements are read at each pass. The tests
compare the delivered memories, in their order, behind a new row, a withdrawal,
a retirement, a revoked approval, a serve record, a restore and a classification
change with the rows that each left and with a read that takes no kept list.
Behind a restart the test compares the delivered texts with two fixed ones and
checks that no list answered
(`crates/daemon/src/block_order_tests.rs#a_pass_behind_no_change_takes_the_kept_list_and_a_change_ends_it`,
`crates/daemon/src/block_order_tests.rs#a_serve_record_ends_no_kept_list_and_a_served_fact_ends_it_under_any_name`,
`crates/daemon/src/block_order_tests.rs#a_kept_list_answers_for_no_other_history_of_the_store`,
`crates/daemon/src/block_order_tests.rs#a_classification_change_ends_a_kept_list_at_an_unmoved_tip`),
and hold two readers of a project and two projects apart
(`crates/daemon/src/block_order_tests.rs#a_list_read_for_one_principal_answers_no_other_reader_of_the_project`,
`crates/daemon/src/block_order_tests.rs#a_list_read_for_one_project_answers_no_other_project`).
A pass that captured its commit ahead of a change gets the rows of that commit
(`crates/daemon/src/kernel_routes/kept_lists.rs#a_list_kept_behind_a_change_answers_no_pass_that_captured_ahead_of_it`,
`crates/daemon/src/kernel_routes/kept_lists.rs#a_change_that_commits_while_a_pass_asks_leaves_the_pass_its_own_commit`),
with the class of their evidence as it stands
(`crates/daemon/src/kernel_routes/kept_lists.rs#evidence_tightened_behind_the_captured_commit_ends_the_list`).
A list answers for no other store and no other history at one commit number
(`crates/daemon/src/kernel_routes/kept_lists.rs#a_list_answers_for_no_other_store_at_the_same_tip`,
`crates/daemon/src/kernel_routes/kept_lists.rs#a_read_behind_a_restore_keeps_no_list_under_the_old_history`),
and none answers in a process that lost the writer's fence
(`crates/daemon/src/kernel_routes/kept_lists.rs#a_list_of_a_handle_that_lost_the_fence_answers_nobody`).
The rule by which a list outlives a commit is held by
`crates/kernel/src/changed_since_tests.rs#a_commit_that_writes_what_the_serving_statements_read_appends_a_change_event`.
Guarantee: Selection optimization preserves the canonical memory result for
the same valid store state, requested snapshot, project, and budget, also
where a pass takes a kept list. The
pass's read also selects the `named-files` domain: its rows enter the
selected rows, the served ids, and the revision as the `NAMED_FILES` element,
so the comparison with the fixed baseline, which holds no such element and no
closing sentence, runs on a store that holds no record of that domain and
compares the selected rows under one frame charge; the delivered block's
closing sentence and its charge are pinned by the renderer's and the packer's
tests. The pass's read also selects the `block-order` domain. A judgement of
that domain is no selected row and no served id, and the revision hashes
none of its bytes; it places the lasting row it marks `episode` behind the
other lasting rows in the order the budget admits them, which is also the
order of the snapshot's lasting rows. The fixed baseline admits the lasting
rows newest first, so the comparison with the fixed baseline runs on a
store that holds no record of that domain, and a store that holds
judgements is outside this record's comparison. On such a store an
`episode` judgement the read returns can move its row behind other lasting
rows of the snapshot, and under a budget that leaves a lasting row out it
can change which rows a read admits, and with them the rendered bytes and
the revision
(`the_budget_admits_unmarked_standing_and_episode_rows_in_that_order`
asserts the delivered ids under a tight and an unbounded budget, and
`a_row_marked_episode_is_admitted_after_the_other_lasting_rows` the
delivered statements under a tight budget and the rendered block of an
unbounded read before and after judgements are written). A session that
injects memory and whose own read changes that way observes a changed
revision, which requests a HARD fold; the block is composed anew on the
pass that materializes, and a pass deferred for a reconciliation serves the
frozen block until then.
Check: `always` - With every registered outbox consumer inside the serving
thresholds, where the fixed baseline's lag gate and the current reader agree,
compare the ordered selected rows, rendered memory bytes, revision, truncation
flag, known-as-of value, and available/withheld outcome with the
[fixed baseline pipeline](#fixed-reference-identity) on a store that holds
no record of the `named-files` or the `block-order` domain; every evaluated
result must agree. The oracle must not reuse candidate selection helpers. The
fixed baseline has no principal and lists no unread document, so that
comparison is of a route that names none and a project without such a document.
A pass answered from a kept list must equal a pass that reads anew for the same
reader at the same commit, with or without either.
Fault/timing angle: A commit, sensitivity change, or scope change crosses the
read boundary while query filtering or materialization changes.
Required faults and enabling state: Construct admission and lineage histories,
uncertain scopes, tie-ordered rows, excluded categories, and payload pressure;
hold the baseline and candidate to the same governing snapshot. Answer a pass
from a kept list at an unmoved tip, behind a serve record, and behind an empty
commit. Ask for the same list behind a change event, a classification change, a
restore and the loss of the writer's fence, and for another reader: each must
read anew.
Confidence: high - [Evidence](evidence/canonical-memory-result-preserves-current-selection-pipeline.md).
The read, selection, trimming, and pass-level pinning are source-verified.
Existing check: [Canonical checks](existing-checks.md#canonical-read) cover
composition and budgets; their status is unaudited.
Impact: Memory bytes, revision-driven materialization, or withholding can drift.
Open questions:

- Resolved (#1208, owner decision): outbox
  consumer lag no longer withholds the memory read, so the fixed baseline,
  which withholds on consumer lag, is compared only with every registered
  consumer inside the serving thresholds.
- Resolved (#443, owner decision): a corrupt row outside the `memory`,
  `named-files`, and `block-order` domains no longer withholds the memory
  read, because the
  pushed-down queries never read it; reads that serve that row still decode
  it and fail on it. A failed or corrupt read of a selected domain
  (`memory`, `named-files`, or `block-order`), one the Kernel returns an
  error for, withholds the composition. A `block-order` decision that
  carries another source kind than the judging's, which a caller could
  store before the domain was reserved, names no judgement, and the
  composition stays available
  (`a_row_of_another_writer_in_the_domain_names_no_mark`). A
  `named-files` decision that the Kernel decodes and that is no record of
  the recorder (another source kind, source id, or decision kind, or a
  rationale without `session` and `used_ms`) is left out of the `NAMED_FILES`
  element, and the composition stays available
  (`the_element_lists_only_rows_of_the_recorders_source_kind`,
  `a_row_with_the_recorders_fields_and_another_rationale_is_no_record`).
- Unresolved, needs a committed reproducible check: the #443 review-time
  differentials (per-row versus batched approval judgment over the kernel and
  daemon suites' served reads; every selection shape, surface, scope filter,
  and snapshot over two frozen corpora before and after the Rust history fold)
  reported zero differences, but neither runs from the repository or leaves a
  durable CI artifact. Their results do not count toward this record's status.

### canonical-memory-irrelevant-candidates-do-not-consume-caps

Type: safety
Reachability: default-production
Status: active
Exercised: partial - the domain/kind predicate runs in SQL before the row and
payload caps (`ServedSelection::DomainDecisions` in
`crates/kernel/src/admission.rs`), and the row- and byte-pressure tests in
`crates/kernel/tests/kernel_canonical_read.rs` show other-domain rows leave
the domain read's rows unchanged. No paired-store comparison runs.
Guarantee: Rows rejected by the existing pre-cap selection cannot displace
eligible memory decisions or independently set canonical truncation.
Check: `always` - With relevant rows, scope/admission facts, and freshness held
equal, vary valid other-domain, non-decision, hidden, and out-of-project rows;
selected IDs, order, content, revision, and truncation must remain equal.
Rows of the `named-files` domain are selected by the pass and are no noise:
they enter the selected rows, the served ids, and the revision, and their
charge of up to an eighth of the budget can displace lasting facts. The
pass's work on them runs in this order. It reads the project's records of the
domain at the pass's tip: the Kernel query has no row limit and returns every
served decision of the domain that its scope prefilter keeps, the daemon drops
each of them whose scope does not name the project and each that stands under
another scope than the reader's own, the route's principal's or, on a route
that names none, the project's, and then keeps the newest
8,192 within the read's payload budget
and parses the rationale of each kept row the recorder wrote. A session writes
one record for each path it records and the recorder retires none, so this
read grows with the project's sessions, and past 8,192 records the older uses
leave the session counts that order the lines. It looks for a regular file at
the paths of the first 32 recorded files. It samples up to eight of those that
exist: each one's status and, for a file of at most 256 KiB, its bytes and
one byte more and its status again, a second time when the two statuses or
the byte count disagree, of which it hashes at most 256 KiB. When a sample
holds a blob and the history reader's queue admits the pass's job, the
pass waits up to half a second in all for that one thread, its
`NAMED_FILES` and `CHANGED_DOCS` asks sharing one deadline, which, for a job it
takes up before the pass stops waiting, starts a worker thread that reads
the repository's HEAD and work tree and walks up to 256 parents of each
file whose answer is not kept for that HEAD; a full queue costs no wait
and no read, and a root whose worker is parked in a blocking read, or a
daemon with four such workers, gets no worker and no commit time. When at
least one sample gives a line and the read serves a statement of the user,
the pass reads the commit times of those statements in one statement. The
budget then trims the lines: it charges a line up to its last-change
clause and then one fixed clause, and admits the longest leading run that
fits the element's share. The sampling, the wait, and the time query
therefore run before the trim. The last-change clause of a `NAMED_FILES`
line is outside the revision. The time that ends a statement is part of
the statement's line, of its charge, and of the revision. A paired-store
comparison that holds named-file rows therefore holds equal the commit
log's times of the served statements, and either holds equal the listed
files' bytes and modification times, the repository's HEAD and history,
and the history reader's answer within the wait, or compares each
`NAMED_FILES` line up to its last-change clause.
Rows of the `block-order` domain are selected by the pass as well and are no
noise: they set the order in which the budget admits the lasting rows. The
pass reads the project's judgements at its tip as it reads the named-file
records: the Kernel query has no row limit and returns every served decision
of the domain that its scope prefilter keeps, the daemon drops each of them
whose scope does not name the project, and then keeps the newest 8,192 (by
descending commit, then ascending id) within the read's payload budget and
parses the rationale of each kept row that carries the judging's source
kind. A read that these bounds cut short loses the older judgements and
leaves the composition's truncation flag as the reads of the facts and the
named files set it; a read that fails withholds the composition. A lasting
memory gets at most one judgement and the judging retires none, so this read
grows with the judgements written, those of replaced memories included, and
past 8,192 rows of
the domain the older ones leave the read: their memories take the place of
unjudged rows, among the rows that are not marked `episode`. A row of the
domain whose scope names the project and that carries another source kind,
which a caller could store before the domain was reserved, counts against
the same row and byte bounds before its source kind is read. A paired-store comparison that includes the order
of the lasting rows, or runs under a budget that leaves a lasting row out,
therefore holds every row of the domain equal.
Compare snapshot metadata to each store's own pinned tip, not across tips.
Fault/timing angle: An early SQL limit or changed predicate admits noise into
the bounded set or removes candidates the baseline keeps.
Required faults and enabling state: Seed unrelated rows ahead of relevant rows
in both lexical and serving rank, including enough rows or bytes for pressure.
Positive-category and Labeled filters remain after caps; they are not noise
eligible for this equivalence.
Confidence: high - [Evidence](evidence/canonical-memory-irrelevant-candidates-do-not-consume-caps.md).
The pre-cap domain/kind and scope predicates are source-verified.
Existing check: [Canonical checks](existing-checks.md#canonical-read) include
generic row and byte caps; canonical noise pressure remains unaudited.
Impact: Busy unrelated domains can erase usable project memory.
Open questions:

- How will paired fixtures isolate unrelated rows from shared lineage and
  sensitivity facts? The fixture must not change legitimate authorization.

### canonical-memory-selection-pressure-is-exercised

Type: reachability
Reachability: default-production
Status: active
Exercised: partial -
`the_domain_selection_reaches_a_target_past_the_row_cap_of_the_unfiltered_order`
seeds 8,300 newer other-domain decisions under 8 MiB of payload, asserts the
memory target ranks past 8,192 in the unfiltered serving order, and reads it
through the kernel's domain selection. The daemon's 8,192-row cap is not
driven by this witness.
Guarantee: A preservation campaign constructs row pressure independently of
byte pressure to distinguish pre-cap filtering from premature row limiting.
Check: `sometimes` - More than 8192 admitted visible candidates place an
eligible memory target beyond rank 8192 in unfiltered serving order
(`created_commit_seq DESC, object_id ASC`), but within the eligible cap; the
unfiltered payload total stays below 8 MiB, so bytes cannot mask row pressure.
This asserts seeded preconditions, not the candidate's output or truncation.
Fault/timing angle: Small fixtures conceal cap-order regressions.
Required faults and enabling state: Record counts, serving rank, small stored
payload lengths, and eligibility independently. Excluded rows precede the target.
K4 separately requires byte pressure; neither marker substitutes for the other.
Confidence: high - [Evidence](evidence/canonical-memory-selection-pressure-is-exercised.md).
The 8192-row cap and payload-prefix cutoff are source-verified.
Existing check: [Generic cap tests](existing-checks.md#canonical-read) exist;
their status is unaudited and no new witness is carried from them.
Impact: A green comparison may never challenge the optimization's boundary.
Open questions: None.

### canonical-memory-byte-pressure-is-exercised

Type: reachability
Reachability: default-production
Status: active
Exercised: partial -
`the_domain_selection_reads_no_row_of_another_domains_payload_pressure` seeds
140 newer other-domain decisions holding more than 8 MiB of stored payload,
under 8,192 rows, ahead of the memory target, and returns only memory rows
from the kernel's domain selection. The daemon's payload-prefix cut is not
driven by this witness.
Guarantee: A preservation campaign constructs byte pressure independently of
row pressure to distinguish pre-cap filtering from premature payload limiting.
Check: `sometimes` - At most 8192 admitted visible candidates place excluded
decision payloads totaling more than 8 MiB before an eligible target in serving
order, while the relevant retained prefix including the target fits 8 MiB;
independent seed measurements establish this without requiring output truncation.
Fault/timing angle: Small payloads conceal incorrect byte-limit placement.
Required faults and enabling state: Use valid other-domain decisions with
bounded fields; measure stored `decision_payload` BLOB bytes, not summary
characters or the full serialized response. The row count cannot exceed its
cap. Record response JSON bytes separately if checking serialization limits.
Confidence: high - [Evidence](evidence/canonical-memory-byte-pressure-is-exercised.md).
The payload-size query, prefix cutoff, and separate row cap are verified.
Existing check: [Generic byte-cap test](existing-checks.md#canonical-read) checks
a nonempty truncated newest prefix; its status is unaudited.
Impact: Row-only pressure can leave a byte-limiting regression unchallenged.
Open questions: None.

## Execution lifecycle

### route-cleanup-waits-for-request-owned-physical-work

Type: safety
Reachability: default-production
Status: active
Exercised: partial - the
[cancel and route-close tests](evidence/route-cleanup-waits-for-request-owned-physical-work.md#request-work-join-evidence)
hold a request's blocking work on its thread, cancel or close, and see no
terminal, no route-gone, and no charge release until the work is released, then
one of each. Detached work remains joined by route close and host shutdown.
Paused-time tests observe dispatch abort before releasing a completion token;
fallback then emits one `cancelled` terminal. Held tokens past both close
windows hand the route to a deferred close, which keeps the fatal latch clear
and runs route-gone once the tokens drop. A real held-worker test checks that
forced shutdown with held work retains the handler and instance lock until
release. The panic and stderr tests cover
redaction, internal-error settlement, and charge release on unwind. Work the
daemon submits through `kernel_routes::blocking` runs through none of this; the
daemon's own shutdown waits for it on the process tracker `STORE_JOBS`.
The [real-transform host tests](evidence/route-cleanup-waits-for-request-owned-physical-work.md#implementation-evidence-2026-09-13)
add post-commit request-cancel, route-close, and panic coverage. They check
retained bindings, unit permits, exact ingress-pool return, scratch reacquisition,
and server Error publication. Explicit client cancel does not decode the
server's error code. The historical `d6060f79` results and final eleven-test
group are separate receipts; neither makes the full workspace green.
Guarantee: The callback completion gate precedes route cleanup and reuse, and
blocking work a request runs through its context is inside that gate: joined by
the request's cancel arm and by route close, with its panics redacted.
Check: `always` - At route-gone entry and cleanup-gated reuse, an independent
ledger contains no live request-owned work that can access that route's state;
an unquiesced post-abort timeout hands the route to a deferred close that runs
route-gone only after the work stops, and forced shutdown keeps the fatal path.
Work registered before the cancel arm completes its request-ledger drain
finishes before a cancelled terminal. Later submissions may outlive that
terminal but remain joined by route close and host shutdown. If cancellation
wins and the generation remains viable through output admission, one cancelled
terminal is queued after the request drain. Logical settlement does not
prove peer observation: retired generations and failed delivery preserve
`outcome_unknown`, and unquiesced work defers its route's terminals and
route-gone until it stops.
Fault/timing angle: Cancellation or outer-future drop precedes actual worker
completion, including a worker that has not observed abort.
Required faults and enabling state: Hold request work at an observable live
barrier, start route or generation close, and independently observe completion,
route-gone, and reuse. Classify durable outcomes through existing CAS/receipts.
Confidence: medium - [Evidence](evidence/route-cleanup-waits-for-request-owned-physical-work.md).
The handler completion fence, the request ledger the cancel arm waits on, the
physical-work and observer tracker tokens, and the route drain's fallback settlement
are source-verified and exercised for work submitted through
`RequestCtx::run_blocking`. `kernel.read` and `kernel.chain` run their store
work as one unit through the request's unit runner, so it is in these ledgers.
The daemon's `kernel_routes::blocking` still submits blocking work at 24 call
sites in 11 files on the tree of pull request #1376, outside these ledgers and outside the
redaction guard. Some run in background tasks no handler awaits; for the ones
a request handler awaits, the `always` check does not hold on that tree; see the open
question.
Existing check: [Lifecycle checks](existing-checks.md#execution-lifecycle) cover
settlement and cleanup cases; their status is unaudited. For `kernel.read` and
`kernel.chain`, that table's two rows on `crates/daemon/tests/kernel_read_lifetime.rs`
cancel each read while every pooled reader is held and check that its work ended
before its one terminal, an error the host's cancel arm sends as `cancelled`, and
that each route submits its work as one unit (unaudited).
Impact: Cleanup can race live work or permit stale work to affect reused state.
Open questions:

- What owns and joins any proposed off-worker transform work? The host does:
  `RequestCtx::run_blocking` enters the work in request, route, and host
  ledgers, and the daemon keeps no per-route drain of its own. (answered)
- May work exceed the close budget or commit before cancellation settles? The
  owner explicitly approves both on 2026-09-13. Route close defers route-gone
  until unquiesced work stops; fatal shutdown remains the outcome on forced
  shutdown and past `MAX_DEFERRED_WORK`. Started work can delay process exit. Full-cap
  paged and slow-disk durations are unmeasured. Later Emergency95 units may skip
  on cancellation, with derived state recomputed or superseded. (answered)
- `kernel_routes::blocking`
  (`crates/daemon/src/kernel_routes/mod.rs#blocking`)
  spawns on the process tracker `STORE_JOBS`, which the daemon's shutdown waits
  for. Request cancel and route close do not join it: an aborted handler drops
  its result unread, so
  route-gone can run while a worker of one of its call sites that a request
  handler awaits is still live, and its panics reach the default hook.
  `kernel.read` and `kernel.chain` no longer call it. Does it move onto
  `RequestCtx::run_blocking` for the other call sites, or is a path that request
  cancel and route close leave unjoined accepted for them? (needs human input)

### request-work-accounting-covers-retained-resources

Type: safety
Reachability: default-production
Status: active
Exercised: partial - The [unit and meter tests](evidence/request-work-accounting-covers-retained-resources.md#implementation-evidence-2026-09-13)
check retained scratch, exact pool reacquisition, four-unit admission, paged
staging release, stale apply identity, and cancellation between Emergency95
units. Real-host tests observe ingress availability equal to the baseline minus
the held body charge at the post-commit gate, then exactly the baseline after
cancel publication, route-gone, and panic. Scratch remains held while the unit
is live. Every retained-output schedule is not measured.
Guarantee: Execution-placement optimization retains each resource charge until
the resource covered by that charge is released or explicitly transferred.
Check: `always` - For each resource class `c`, assert
`observed_live_units[c] <= reserved_units[c] <= configured_capacity[c]` using
the [implementation resource ledger](evidence/request-work-accounting-covers-retained-resources.md#implementation-evidence-2026-09-13);
each reservation returns once or transfers ownership without double release.
Pending permits cover settlement; physical-work and byte charges cover their
own lifetimes, so equality between these counters is not required.
Fault/timing angle: Cancellation drops a waiter while work or its result still
retains input, decoded bytes, staging bytes, or a task slot.
Required faults and enabling state: Exercise normal completion, refusal,
cancelled waiting, queued work, and retry ownership transfer with live payloads.
Confidence: high - [Evidence](evidence/request-work-accounting-covers-retained-resources.md).
Separate host permits, transform unit permits, transferred scratch, shared
page guards, and environment ownership of rerun results are source-verified.
Existing check: [Accounting checks](existing-checks.md#execution-lifecycle)
exercise caps and reservation release; their status is unaudited.
Impact: Early release undercounts work; missed release strands capacity.
Open questions: None for the transform-unit ownership choice. Four permits
cover submitted physical units; existing decode charges travel in `PassIntake`
and `PassEnv._held`; `PassContinuation.env` is its last field and retains those
charges behind pending pass and action values. This resolves ownership,
not a new whole-paged-request footprint bound or exhaustive allocation coverage.

### request-close-overlaps-live-work

Type: reachability
Reachability: default-production
Status: active
Exercised: yes - [Real-host tests](evidence/request-close-overlaps-live-work.md#implementation-evidence-2026-09-13)
hold a post-commit transform unit, initiate route close or request cancel, and
observe the host cancellation signal before releasing physical work.
Guarantee: A lifecycle-preservation campaign initiates close during a live
current callback and extends this witness to physical work if execution moves.
Check: `sometimes` - For the same route identity, observe work start, then close
initiation before the held work's completion signal; the predicate does not
require premature cleanup, a stale write, or a duplicate terminal.
Fault/timing angle: A close after all work finishes cannot expose ownership loss.
Required faults and enabling state: Use a live-work barrier and separate close
and completion observations; include cancellation and route retirement schedules.
Confidence: medium - [Evidence](evidence/request-close-overlaps-live-work.md).
The production runner and test-only gate distinguish unit entry, committed
store state, waiter abort, and physical completion.
Existing check: [Lifecycle checks](existing-checks.md#execution-lifecycle) are
unaudited; the dated evidence adds actual daemon-handler overlap checks.
Impact: Completion-gate checks can pass without any vulnerable overlap.
Open questions: None for the tested topology. Gate entry and release, the host
cancel signal, and independent joins supply distinct observations. Generation
retirement and full-cap slow-storage schedules remain coverage gaps.

## Guarded store

### guarded-callbacks-enforce-current-authority

Type: safety
Reachability: default-production
Status: active
Exercised: partial - The [storage denial matrix and statement-reuse
probe](evidence/guarded-callbacks-enforce-current-authority.md#mode-gate-evidence)
run in `cargo test -p storage`: a warm fenced statement is not re-prepared
across two callbacks; a foreign `CREATE TABLE` forces a re-prepare, and a
temp-shadow statement cached before it is refused afterwards; a statement
prepared under the unrestricted mode is refused in a guarded callback once the
cache is flushed; the flush also runs when a maintenance callback panics, so a
temp-shadow statement cached before that callback's main DDL is refused
afterwards; a panicking read or fenced callback returns the connection to
the unrestricted mode and rolls its partial write back; and baseline text with
a pragma write, `ATTACH`, `BEGIN`, `SAVEPOINT`, fence-row insert, or
format-marker delete is refused by the store connection's gate. With the
snapshot keyed on the schema and data versions, a rename through a second
connection is observed by the next callback even when the schema version is
written back, a maintenance-left temp shadow is still refused, a panicking
maintenance callback still discards the snapshot and re-arms the pin, a
rescan under an unchanged schema version flushes the cached statements and
reloads the parsed schema, a
second connection cannot leave WAL while the store is open, and the
durability pin runs once per connection until the maintenance path re-arms it. No baseline-versus-candidate trace over interleaved facade
callers runs.
Guarantee: Cached statements and reduced callback setup preserve each call's
current read/write, schema, fencing, and applicable facade authority.
Check: `always` - Across identical authority-transition traces, baseline and
candidate agree on accepted results, refusals, durable effects, and restored
connection state; facade effects use the current caller/domain/route scope on
the executing thread, while nonfacade calls may legitimately have no scope.
Fault/timing angle: Maintenance, temp shadows, rename, stale statements, errors,
or panic separate authorization from execution.
Required faults and enabling state: Alternate maintenance/read/fenced calls,
reuse SQL after authority changes, and interleave facade callers while the
connection is contended; inspect effects after failure and after unwind.
Confidence: high - [Evidence](evidence/guarded-callbacks-enforce-current-authority.md).
Callback installation, release, shadow checks, and facade scope sites are read.
Existing check: [Guarded-store checks](existing-checks.md#guarded-store) are
unaudited and cover cached statements, shadows, and restoration.
Impact: Setup elision can authorize stale privileges or target shadow objects.
Open questions: None.

### callback-batching-preserves-observation-boundaries

Type: safety
Reachability: default-production
Status: active
Exercised: partial - The mode-gated authorizer introduces no batching; the
[snapshot, freshness, and rollback checks](evidence/callback-batching-preserves-observation-boundaries.md#mode-gate-evidence)
pass unchanged against it. No batched-versus-baseline observation trace runs.
Guarantee: Callback batching preserves existing snapshot freshness and atomic
write boundaries rather than merging unrelated operations into one snapshot.
Check: `always` - Under the same ordered writer schedule, reads within an
existing read callback retain one snapshot, a later independent callback sees
intervening committed data, and each existing fenced operation commits or rolls
back its original effect set without absorbing a neighboring operation.
Fault/timing angle: An external commit or callback error falls between operations
that an optimization tries to combine.
Required faults and enabling state: Commit through a second connection between
reads, then between callbacks; fail one fenced operation beside a successful
independent operation and compare values and durable effect sets.
Confidence: high - [Evidence](evidence/callback-batching-preserves-observation-boundaries.md).
Deferred read snapshots, immediate fenced writes, and the freshness test are read.
Existing check: [Snapshot and rollback checks](existing-checks.md#guarded-store)
are unaudited.
Impact: A batching optimization can serve stale decisions or enlarge rollback.
Open questions:

- Which reads belong to one logical observation in the proposed batching plan?
  Existing independent boundaries cannot be silently removed. (needs human input)

## History rendering

### history-budget-selection-preserves-reference-bytes

Type: safety
Reachability: default-production
Status: active
Exercised: not yet - No candidate renderer is compared with a frozen reference.
Guarantee: History-budget optimization selects exactly the baseline's final
history bytes for fixed ordered inputs, budget, and estimator semantics.
Check: `always` - Compare final UTF-8 bytes with the [fixed baseline](#fixed-reference-identity)
oldest-first reference and its JSON/SHA goldens, using the actual tokenizer
for reference decisions and final cost; cache-backed counts must equal direct
counts for the exact joined text at each observed comparison.
Fault/timing angle: Estimates, cached fragments, or batched demotions choose a
different stopping point at a join seam or equal-tier representation.
Required faults and enabling state: Use Unicode, escaped headings, empty tiers,
legacy rows, equal adjacent tier bodies, and tier-5 removal in input order.
Internal estimates and batched steps are allowed if final bytes agree.
Confidence: high - [Evidence](evidence/history-budget-selection-preserves-reference-bytes.md).
The loop, join separator, real-tokenizer goldens, and cache adapter are verified.
Existing check: [History checks](existing-checks.md#history-render) compare
reference bytes and counts; their status is unaudited.
Impact: Different surviving history changes prompt content and frozen bytes.
Open questions: None.

### history-budget-boundaries-remain-distinct

Type: safety
Reachability: default-production
Status: active
Exercised: not yet - No inner/outer boundary comparison runs.
Guarantee: Optimization preserves the distinct inner body guard, outer wrapped
history retry policy, and frozen replay boundary.
Check: `always` - With the actual estimator and representable history_segment/guard
sizes, finite positive inner budgets produce bodies whose cost fits; direct-API
nonpositive budgets disable that guard. Outer results match the reference's
wrapped-slice 105% threshold and at-most-three rerenders, even if still over
budget. Ordinary SOFT preserves m0 but may replace m1/rendered units; pressure
refold may rematerialize m0. Pure Defer/SoftPlus preserves the retained prefix
in the store, and serves its m0 unless an m0 rebuild is owed for memory or its automatic
injection that is off (`crates/daemon/src/transform.rs#memory_disable_due`) or the
stored m0 may be another project's, which holds for a SOFT as well. Then it cuts the
memory block out of the stored m0 or composes one, on each such pass.
These checks do not impose a whole-prompt token limit.
Fault/timing angle: A shared budget helper conflates body, wrapper, request
validation, or replay semantics.
Required faults and enabling state: Use positive, zero, and negative direct-API
budgets; use wrapper-dominated small budgets, ordinary SOFT with changed m1,
pressure refold, and pure Defer/SoftPlus after HARD. H4 supplies outer pressure.
Confidence: high - [Evidence](evidence/history-budget-boundaries-remain-distinct.md).
The inner guard and bounded outer retry are source-verified separately.
Existing check: [History checks](existing-checks.md#history-render) are
unaudited; a complete outer-boundary comparison is not identified.
Impact: Valid direct calls can change behavior or replay can be recomputed.
Open questions:

- Will request validation remain separate from the direct renderer contract?
  No broader handling of nonfinite inputs is specified here. (needs human input)

### history-budget-pressure-paths-are-exercised

Type: reachability
Reachability: default-production
Status: active
Exercised: not yet - No independent multi-demotion witness is recorded.
Guarantee: A history-preservation campaign supplies input for which the baseline
oldest-first guard needs more than one demotion.
Check: `sometimes` - The independent reference's initial joined body and body
after its first legal demotion both exceed the positive budget, and another
demotion remains possible; this witnesses pressure without demanding a defect
or requiring the optimized renderer to execute separate iterations.
Fault/timing angle: Generous budgets or single-step fixtures hide stopping errors.
Required faults and enabling state: Construct ordered, demotable history_segments
and record actual whole-body costs before candidate execution.
Confidence: high - [Evidence](evidence/history-budget-pressure-paths-are-exercised.md).
The oldest-first loop and the limitations of existing pressure markers are read.
Existing check: [Tight history goldens](existing-checks.md#history-render) are
unaudited and do not supply this campaign's independent witness.
Impact: A parity suite may never test the optimization's repeated-pressure case.
Open questions:

- Which fixtures independently certify multiple reference demotions with the
  production estimator, including repeated equal-tier bytes?

### history-outer-retry-pressure-is-exercised

Type: reachability
Reachability: default-production
Status: active
Exercised: not yet - No independent wrapped-retry witness is recorded.
Guarantee: A history-preservation campaign reaches the outer wrapped-slice retry
condition independently of the inner body-demotion witness.
Check: `sometimes` - With finite positive budget `B`, the baseline's initial
wrapped history slice has actual token cost greater than `1.05 * B`, so its
reference retry predicate is true; this witnesses setup, not a return failure.
Fault/timing angle: Inner body fit can hide wrapper-driven rerender pressure.
Required faults and enabling state: Record the initial reference slice and
cost. The boundary matrix also includes three-attempt exhaustion, zero-budget
bypass, and threshold equality; an empty history with budget 0.5 retains the
nonempty wrapper at every attempt and is a source-derived exhaustion constructor.
Confidence: high - [Evidence](evidence/history-outer-retry-pressure-is-exercised.md).
The wrapper placeholder and three-attempt retry limit are source-verified.
Existing check: [Outer retry guard](existing-checks.md#history-render) is
unaudited; no independent outer-pressure campaign marker is identified.
Impact: Optimizing inner selection can leave the outer retry contract untested.
Open questions: None.

## Redaction ownership

### prepared-field-output-and-audit-policy-agree

Type: safety
Reachability: default-production
Status: active
Exercised: not yet - No six-policy comparison runs.
Guarantee: Prepared-field ownership changes preserve output and audit policy
across Content, NewIdentity, and ExistingIdentity in both scan layers.
Check: `always` - For each policy/layer pair, compare output or refusal and
normalized scan metadata with the baseline: Content substitutes, ExistingIdentity
preserves input with preserve actions, and detected NewIdentity refuses before
append; an applied clean NewIdentity records a zero-finding `field_scans` row
and owner copies, but no `scan_detections` row.
Fault/timing angle: Moving or draining redacted text drops detections, changes
identity bytes, or assigns the wrong persisted action.
Required faults and enabling state: Cover clean and detected input in Durable
and Transaction layers, with field IDs and multiple owners recorded independently.
Confidence: high - [Evidence](evidence/prepared-field-output-and-audit-policy-agree.md).
The policy dispatch, output choice, and receipt writer are source-verified.
Existing check: [Redaction checks](existing-checks.md#redaction-ownership) cover
preserve/substitute actions; their status is unaudited.
Impact: Stored values and audit claims can disagree despite successful writes.
Open questions:

- Which detector fixtures exercise every supported layer distinction without
  deriving expected metadata from the candidate preparation code?

### preparation-refusal-does-not-append-audit-state

Type: safety
Reachability: default-production
Status: active
Exercised: not yet - No preparation-state before/after comparison runs.
Guarantee: A refused field preparation appends no scan and leaves durable effects
and audit rows uncommitted when the enclosing write fails.
Check: `always` - Snapshot prepared scans before each call; on detected
NewIdentity or input/output bound refusal, the scan sequence is unchanged, and
an aborted enclosing write leaves its durable effect/audit projection unchanged.
Successful earlier preparations may remain in memory but must not be committed
as a side effect of the refusal.
Fault/timing angle: A move-first refactor appends metadata before validation.
Required faults and enabling state: Test input above 512 KiB, replacement growth
beyond 512 KiB, and secret NewIdentity after an earlier successful preparation.
Confidence: high - [Evidence](evidence/preparation-refusal-does-not-append-audit-state.md).
Both size checks and the identity refusal precede scan append in the source.
Existing check: [Bound and rollback checks](existing-checks.md#redaction-ownership)
are unaudited; in-memory no-append coverage is not established.
Impact: Refused inputs can leave misleading audit receipts or partial effects.
Open questions:

- How will the test observe scan append separately from durable rollback?

### redaction-audit-does-not-depend-on-retained-payload

Type: safety
Reachability: default-production
Status: active
Exercised: not yet - No metadata-only ownership comparison runs.
Guarantee: Equivalent prepared detections, policies, and owner relationships
yield the same audit projection independently of retained redacted text.
Check: `always` - Hold prepared detections, field IDs, policies, owners, and
detector revision/digest equal; normalized persisted audit projections must
agree whether redacted text is retained or discarded, with unchanged effect
association and commit/rollback. The existing privacy contract separately keeps
a unique long synthetic sentinel out of substituted content and payload-free
audit columns; preserved identity values are exempt.
Fault/timing angle: Ownership transfer accidentally consumes metadata or changes
the audit/effect transaction boundary.
Required faults and enabling state: Use multiple fields/owners, JSON-observed
scans, successful writes, and refusal/rollback; normalize only generated audit
IDs and timestamps while preserving their graph relationships.
Confidence: high - [Evidence](evidence/redaction-audit-does-not-depend-on-retained-payload.md).
Audit persistence reads metadata, and JSON scans already retain empty text.
Existing check: [Receipt checks](existing-checks.md#redaction-ownership) are
unaudited; metadata-only differential coverage is not identified.
Impact: Allocation reduction can silently detach receipts from stored effects.
Open questions:

- Which allocation measurement will establish the performance benefit
  separately from functional parity? (needs human input)

## Relationships and retained canonical obligations

- K1 preserves selection and metadata; K2 isolates pre-cap irrelevance; K3 and
  K4 require separate row and byte witnesses. They retain
  [canonical-read-staleness-is-distinguishable-from-emptiness][canonical-old]
  rather than redefining freshness or availability.
- E1 and E2 constrain work relocation, while E3 witnesses overlap. They retain
  [no-task-outlives-the-generation-it-serves][host-old],
  [a-retired-generation-emits-nothing-and-mutates-nothing][retired-old], and
  [req-a-an-admitted-routed-request-emits-at-most-one-terminal-frame][terminal-old].
  Best-effort cancellation and unknown outcomes remain normative. Existing
  fenced CAS and per-operation reconciliation apply; neither a new epoch
  mechanism nor exactly one durable effect per transform is prescribed.
- S1 constrains authorization reuse and S2 constrains batching. They retain
  [read-callbacks-cannot-write][read-old],
  [callback-scope-is-restored-after-unwind][scope-old],
  [protected-transactions-pin-fence-durability][durability-old], and
  [fenced-write-is-atomic][atomic-old]. S2 uses the existing snapshot contract,
  not a requirement to wrap unrelated observations in one transaction.
- H1 and H2 constrain selection and boundaries; H3 supplies inner pressure and
  H4 independently supplies outer retry pressure.
  They retain [defer-pass-replays-frozen-bytes-verbatim][replay-old],
  [frozen-unit-order-is-preserved][order-old], and
  [tokenizer-encoding-matches-the-independent-oracle][tokenizer-old]. No global
  BPE monotonicity, byte-sum conservation, or timestamp-sorting law is assumed.
- R1-R3 refine ownership preservation without duplicating Group H's
  [durable-identity-decision-is-made-inside-the-write-transaction][identity-old],
  [preserved-identity-name-does-not-exempt-its-value][value-old], and
  [refused-durable-write-leaves-no-row-and-no-receipt][refusal-old]. The retained
  allocation is already redacted. Removing it is not itself a security fix,
  and String object identity is not a semantic contract.

These relationships identify shared mechanisms, not proven dominance.

## Per-record handoff

Every active record goes to `/testing:test-strategy` for its form and oracle.
The following notes define the evidence to request, not implementation tickets.

| Record | Handoff focus |
| --- | --- |
| [K1][k1] | Package the fixed baseline and resolve the excluded-row error owner gate before M1. |
| [K2][k2] | Build paired valid stores without changing shared authority facts. |
| [K3][k3] | Certify row count/rank with small payloads so bytes cannot mask it. |
| [K4][k4] | Certify stored-payload pressure with at most 8192 candidates. |
| [E1][e1] | Name the physical-work owner and completion-to-cleanup observations. |
| [E2][e2] | Define a ledger per existing resource class and ownership transfer. |
| [E3][e3] | Construct start/close/completion ordering with explicit barriers. |
| [S1][s1] | Compare effects across authority changes, maintenance, and unwind. |
| [S2][s2] | Preserve independent freshness and each original atomic boundary. |
| [H1][h1] | Package the fixed reference independently and add tokenizer seam cases. |
| [H2][h2] | Separate direct API, wrapped retry, request validation, and replay. |
| [H3][h3] | Record multi-demotion pressure from the reference, not the candidate. |
| [H4][h4] | Record wrapped-slice pressure and cover the outer boundary matrix. |
| [R1][r1] | Cover the six policies and normalize audit identity without losing links. |
| [R2][r2] | Observe in-memory append refusal and durable rollback separately. |
| [R3][r3] | Compare metadata/effect graphs; measure allocation savings separately. |

Timing schedules for E1-E3 and S1-S2 may need
`/testing:deterministic-simulation-testing` after seam selection. Existing test
adequacy goes to `/testing:invariant-test-review`; production guards go to
`/low-level-systems:defensive-assertions-and-invariant-guards`. An independent
review disposition is recorded in [the portfolio](portfolio-evaluation.md).
The independent recheck and five-area scope confirmation are complete. Explicit
implementation design and measurement gates remain open; issue 351 preserves
them without creating implementation tickets.

[k1]: #canonical-memory-result-preserves-current-selection-pipeline
[k2]: #canonical-memory-irrelevant-candidates-do-not-consume-caps
[k3]: #canonical-memory-selection-pressure-is-exercised
[k4]: #canonical-memory-byte-pressure-is-exercised
[e1]: #route-cleanup-waits-for-request-owned-physical-work
[e2]: #request-work-accounting-covers-retained-resources
[e3]: #request-close-overlaps-live-work
[s1]: #guarded-callbacks-enforce-current-authority
[s2]: #callback-batching-preserves-observation-boundaries
[h1]: #history-budget-selection-preserves-reference-bytes
[h2]: #history-budget-boundaries-remain-distinct
[h3]: #history-budget-pressure-paths-are-exercised
[h4]: #history-outer-retry-pressure-is-exercised
[r1]: #prepared-field-output-and-audit-policy-agree
[r2]: #preparation-refusal-does-not-append-audit-state
[r3]: #redaction-audit-does-not-depend-on-retained-payload
[pass-read]: ../../../crates/daemon/src/lib.rs#project_memory_read
[memory-read]: ../../../crates/daemon/src/canonical_memory.rs#read_at_tip
[memory-default]: ../../../crates/daemon/src/config.rs#L312
[dispatch]: ../../../crates/host-runtime/src/dispatch.rs#L910-L1270
[close]: ../../../crates/host-runtime/src/dispatch.rs#L1466-L1522
[read-callback]: ../../../crates/storage/src/lib.rs#L355
[write-callback]: ../../../crates/storage/src/lib.rs#L448
[prepared-execute]: ../../../crates/memory-store/src/lib.rs#L3954
[hard-compose]: ../../../crates/daemon/src/transform.rs#compose_m0_for_context
[history-render]: ../../../crates/daemon/src/decay_render.rs#L296-L338
[core-prep]: ../../../crates/memory-store/src/lib.rs#prepare_core_state_for_write
[transaction-prep]: ../../../crates/memory-store/src/lib.rs#prepare_transaction_core_state_for_write
[prepare-field]: ../../../crates/memory-store/src/lib.rs#prepare_field
[tokenizer-dependency]: ../../../crates/daemon/Cargo.toml#L36
[read-visible]: https://github.com/ahrav/eidnara/blob/9132344/crates/daemon/src/kernel_routes/read.rs#L159-L248
[conversion-reference]: https://github.com/ahrav/eidnara/blob/9132344/crates/daemon/src/canonical_memory.rs#L184-L212
[admission-reference]: https://github.com/ahrav/eidnara/blob/9132344/crates/kernel/src/admission.rs#L3087-L3279
[outer-retry]: ../../../crates/daemon/src/m0_compose.rs#render_m0_with_decay_pressure_retry
[tokenizer-reference]: ../../../crates/tokenizer/src/lib.rs#L123-L155
[cache-reference]: ../../../crates/daemon/src/token_cache.rs#L165-L180
[soft-core]: ../../../crates/cache-stability/src/lib.rs#L221-L287
[soft-inputs]: ../../../crates/daemon/src/transform.rs#apply_once
[render-json]: ../../../crates/daemon/testdata/render-golden.json
[tight-json]: ../../../crates/daemon/testdata/render-tight-golden.json
[shape-json]: ../../../crates/daemon/testdata/decay-store-shape.json
[differential-json]: ../../../crates/daemon/testdata/decay-store-differential.json
[canonical-old]: ../daemon/transform/catalog.md#canonical-read-staleness-is-distinguishable-from-emptiness
[host-old]: ../host-runtime/catalog.md#no-task-outlives-the-generation-it-serves
[retired-old]: ../host-runtime/catalog.md#a-retired-generation-emits-nothing-and-mutates-nothing
[terminal-old]: ../host-runtime/catalog.md#req-a-an-admitted-routed-request-emits-at-most-one-terminal-frame
[read-old]: ../shared-primitives/catalog.md#read-callbacks-cannot-write
[scope-old]: ../shared-primitives/catalog.md#callback-scope-is-restored-after-unwind
[durability-old]: ../shared-primitives/catalog.md#protected-transactions-pin-fence-durability
[atomic-old]: ../shared-primitives/catalog.md#fenced-write-is-atomic
[replay-old]: ../shared-primitives/catalog.md#defer-pass-replays-frozen-bytes-verbatim
[order-old]: ../shared-primitives/catalog.md#frozen-unit-order-is-preserved
[tokenizer-old]: ../tokenizer/catalog.md#tokenizer-encoding-matches-the-independent-oracle
[identity-old]: ../memory-store/catalog.md#durable-identity-decision-is-made-inside-the-write-transaction
[value-old]: ../memory-store/catalog.md#preserved-identity-name-does-not-exempt-its-value
[refusal-old]: ../memory-store/catalog.md#refused-durable-write-leaves-no-row-and-no-receipt
[spec-five-area]: https://github.com/ahrav/eidnara/issues/351
[spec-hp1]: https://github.com/ahrav/eidnara/issues/350
[receipt]: specification-publication-receipt.md
