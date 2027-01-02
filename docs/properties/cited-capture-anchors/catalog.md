# Cited capture anchors: catalog

<!-- line anchors: pinned -->

Method: `../METHOD.md`. The records come from the Property Catalog of the
evidence-cited memory capture specification
([#1130](https://github.com/ahrav/eidnara/issues/1130)), authored against
Eidnara `a0e3f2993`. The specification's long-form bundle is unavailable, so
the U1 ticket ([#1133](https://github.com/ahrav/eidnara/issues/1133))
reconstructs every record from the specification body and re-verifies every
reference against the branch that adds this part, based on `3a3b916b7`. U2
([#1134](https://github.com/ahrav/eidnara/issues/1134)), U3
([#1135](https://github.com/ahrav/eidnara/issues/1135)), and U4
([#1136](https://github.com/ahrav/eidnara/issues/1136)) re-verify every
reference at their own branches. A reference `path:line` names the first line of
the function, constant, or test it cites at the latest of those branches. #1308
re-verified every reference into `crates/daemon/src/config.rs` at its branch. #1878 set the lines of two references at its branch: the test of a receipt under another plan and the gate in `publish`.

## Scope

Surfaces with behavior at the branch tip:

1. S1, the Kernel anchor vocabulary and `reachable_from` resolution:
   `crates/kernel/src/anchor.rs` (`AnchorCondition::decode`),
   `crates/kernel/src/applicability/engine.rs`
   (`anchor_row_exceeds_bounds`, `AnchorCacheKey`), and
   `crates/kernel/src/applicability/resolve.rs` (`ResolutionLadder`).
2. S2, the Kernel decision insert with anchor and evidence parents, the
   sensitivity fold, and evidence retention:
   `crates/kernel/src/slice/write.rs` and `crates/kernel/src/local_file.rs`.
3. S3, memory-capture validation and publish:
   `crates/daemon/src/memory_capture.rs`,
   `crates/daemon/src/memory_capture/native.rs`,
   `crates/memory-store/src/memory_capture.rs`, and
   `crates/daemon/src/memory_capture/failures.rs`, which holds the
   failed-command recorder: its judgment of a command result under the
   capture commit gate and the fence a session delete raises over it.
4. S4, `messages` descriptor identity and lookup:
   `crates/daemon/src/harness_sources.rs` and
   `crates/daemon/src/source_capture.rs`.
5. S5, the bounded git open: `crates/daemon/src/git_sources.rs`, and the
   capture HEAD observation that uses it,
   `crates/daemon/src/memory_capture/head.rs` (`observe_head`), added by
   #1134.
6. N1, the typed anchor write: `crates/kernel/src/anchor_write.rs`
   (`Envelope::insert_anchor`, `validate_anchor`, `validate_anchor_row`),
   added by #1133.
7. N2, N3, N5, and N6, the anchor, citation, reasons, and counters on
   capture decisions. A capture decision is a `memory`-domain decision with
   source kind `assistant` and source id `memory_capture`; every record of
   this part that quantifies over a job's decisions means these. An approving
   commit also writes one statement record per user-attributed capture
   decision: object id `stm_` and decision id `dst_` with the capture
   decision's 32 hex digits, domain `user-statements`, no anchor, source kind
   `user`, source id `memory_capture_statement:` and the first 32 hex digits
   of the job id, admitted as explicit user text. The surfaces are `crates/daemon/src/memory_capture/cite.rs`
   (`Citation`, `locate`, `target`, `anchor_spec`), the publish closure in
   `crates/daemon/src/memory_capture.rs` (`publish_captured_memories`), and
   the capture-decision counters in `crates/daemon/src/source_capture.rs`
   (`record_capture_decisions`), added by #1135.
8. N4, the settlement record and the submit's bounded wait:
   `crates/daemon/src/source_capture/settlement.rs` (`Settlements`,
   `settle`), its writers in `crates/daemon/src/source_capture.rs`
   (`into_job`, `refuse_handoff`, `CaptureJob::end`, `ActiveSlot`), and the
   wait in `crates/daemon/src/memory_capture/native.rs`
   (`capture_settlements`), added by #1136.

## Status vocabulary

`Status:` uses METHOD's `active` for the 14 existing-behavior records and for
each new record a landed ticket made checkable. The remaining records use
`Status: proposed`, the value the specification assigns to a designed
obligation whose code does not exist yet. A proposed record names the ticket
that converts it to `active`, carries `Exercised: not yet` with the missing
code named, and states the intended reachability. Every existing check named in this part has status
`unaudited` in `existing-checks.md`.

## Reachability classes

- `default-production`: reached with the shipped configuration. Memory
  capture runs when `memory_enabled`, `auto_promote`, and
  `memory_auto_capture` are on (`crates/daemon/src/memory_capture.rs#capture_enabled`),
  and all three default to on (`crates/daemon/src/config.rs:304-304`, `:316`,
  `:307`; corrected by symbol from lines 200, 202, and 208).
- `explicit-config-only`: reached only when source capture is enabled, or,
  where a record says so, when `memory.statement_reading.enabled` is set
  (default off);
  `source_capture_enabled` defaults to off (`crates/daemon/src/config.rs:309`;
  corrected by symbol from line 203).
- `test-only`: no production caller at the branch tip. Nothing outside
  `crates/kernel` calls `evaluate_batch` or builds an `ApplicabilityRequest`.

## Index

| Slug | Type | Surface | Status | Semantics | Reachability |
| --- | --- | --- | --- | --- | --- |
| `p2-undecodable-or-oversized-anchor-row-is-uncertain` | safety | S1 | active | `always` | test-only |
| `p2-reachable-from-holds-on-ancestor-of-head` | safety | S1 | active | `always` | test-only |
| `p2-reachable-from-negative-needs-complete-evidence` | safety | S1 | active | `always` | test-only |
| `p2-anchor-verdict-cache-key-covers-row-head-and-boundary` | safety | S1 | active | `always` | test-only |
| `p2-decision-parents-must-be-live-at-insert` | safety | S2 | active | `always` | default-production |
| `p2-citing-decision-carries-at-least-its-evidence-class` | safety | S2 | active | `always` | default-production |
| `p2-cited-evidence-is-never-retired-or-swept` | safety | S2 | active | `always` | explicit-config-only |
| `p2-capture-commit-replays-by-job-key-and-frozen-digest` | safety | S3 | active | `always` | default-production |
| `p2-capture-quote-is-an-exact-substring-of-its-own-batch-source` | safety | S3 | active | `always` | default-production |
| `p2-capture-job-and-decision-identity-derive-from-the-source-tuple` | safety | S3 | active | `always` | default-production |
| `p2-capture-publish-and-session-delete-are-serialized` | safety | S3 | active | `always` | default-production |
| `p2-messages-descriptor-identity-is-per-block-and-evidence-id-is-the-receipt-key` | safety | S4 | active | `always` | explicit-config-only |
| `p2-deferred-source-units-publish-on-a-later-pass` | reachability | S4 | active | `sometimes` | explicit-config-only |
| `p2-git-open-is-isolated-and-allocation-bounded` | safety | S5 | active | `always` | default-production |
| `p2-new-anchor-row-decodes-on-write` | safety | N1 | active | `always` | default-production |
| `p2-new-anchor-and-registry-share-one-envelope` | safety | N1 | active | `always` | default-production |
| `p2-new-capture-anchor-identity-is-deterministic` | safety | N2 | active | `always` | default-production |
| `p2-new-head-observed-once-and-frozen` | safety | N2 | active | `always` | default-production |
| `p2-new-head-unavailable-keeps-decision-admitted` | safety | N2 | active | `always-or-unreached` | default-production |
| `p2-new-citation-is-alias-only` | safety | N3 | active | `always` | explicit-config-only |
| `p2-new-citation-block-target-rule` | safety | N3 | active | `always` | explicit-config-only |
| `p2-new-citation-folds-sensitivity-and-pins-evidence` | safety | N3 | active | `always` | explicit-config-only |
| `p2-new-settlement-wait-is-bounded-and-gate-free` | liveness | N4 | active | `always` | explicit-config-only |
| `p2-new-lookup-runs-only-after-settlement` | safety | N4 | active | `always` | explicit-config-only |
| `p2-new-miss-reason-matches-outcome` | safety | N5 | active | `always` | default-production |
| `p2-new-miss-counters-track-rationale` | safety | N5 | active | `always` | default-production |
| `p2-new-anchor-and-citation-add-no-authority` | safety | N6 | active | `always` | default-production |
| `p2-new-cited-decision-pair-observed` | reachability | N2 to N5 | active | `sometimes` | default-production |

Counts: 28 records; 14 existing-behavior records with `unaudited` existing
checks and 14 active new records (2 from U1, 2 from U2, 8 from U3, 2 from
U4). Semantics distribution: `always` 25, `always-or-unreached` 1,
`sometimes` 2, `reachable` 0, `unreachable` 0. Reachability among the 28
active records: 4 test-only, 16 default-production, 8 explicit-config-only. The specification's
5 test-only records shrink by one when U2 routes capture through the git
open; the N1 records become default-production when U3 writes capture
anchors.

## Records

### p2-undecodable-or-oversized-anchor-row-is-uncertain

Type: safety
Reachability: test-only - the engine is called only from `crates/kernel` tests; no production code builds an `ApplicabilityRequest`
Status: active
Exercised: yes - Kernel anchor and engine tests construct unknown kinds, missing values, conflicting columns, corrupt payloads, oversized payloads, and duplicate captures
Guarantee: An anchor row that `AnchorCondition::decode` refuses, or whose text columns and payload exceed `MAX_OBJECT_PAYLOAD_BYTES`, evaluates `Uncertain` and is never `Current`.
Check: `always` - for every candidate whose anchor row fails decode or exceeds the bound, the batch reports `Uncertain` for that candidate and every other candidate's verdict is unchanged; evaluated on every batch because rows come from storage
Fault/timing angle: none
Required faults and enabling state: an unknown `anchor_kind`; a git kind with an empty or uppercase oid; a row populating another kind's column; a payload above the bound; two captures of one commit
Confidence: high - [evidence](evidence/p2-undecodable-or-oversized-anchor-row-is-uncertain.md). Verified the bound check runs before decode at `crates/kernel/src/applicability/engine.rs:537` and that decode refuses each named shape at `crates/kernel/src/anchor.rs:273`
Existing check: `crates/kernel/tests/kernel_anchor.rs:252`, `:289`, `:304`; `crates/kernel/tests/kernel_applicability_engine.rs:241`, `:2108`, `:4143` (unaudited)
Impact: a malformed anchor that evaluated `Current` would inject a memory whose condition was never checked
Open questions: None.

### p2-reachable-from-holds-on-ancestor-of-head

Type: safety
Reachability: test-only - the resolution ladder runs only under the engine, which has no production caller
Status: active
Exercised: yes - `reachable_from_holds_on_descendants_and_fails_on_foreign_branches` builds a history with descendants and a foreign branch
Guarantee: A `reachable_from` anchor holds when its commit is an ancestor of or equal to HEAD, so a memory anchored at commit X stays `Current` through any number of descendant commits.
Check: `always` - for a readable repository and an unexhausted budget, `ResolutionLadder::evaluate(ReachableFrom { oid })` is `Holds` exactly when `oid` is an ancestor of or equal to HEAD in the fixture's graph
Fault/timing angle: none
Required faults and enabling state: a fixture with HEAD equal to the anchor, HEAD a descendant, HEAD on a foreign branch, a criss-cross merge, and a rebase merged through a second parent
Confidence: high - [evidence](evidence/p2-reachable-from-holds-on-ancestor-of-head.md). Read `resolve_commit` at `crates/kernel/src/applicability/resolve.rs:230`: a present anchor that is an ancestor-or-equal returns `Reachable` before any fallback rung
Existing check: `crates/kernel/tests/kernel_anchor_resolution.rs:44`, `:159`, `:557`; `crates/kernel/tests/kernel_applicability_engine.rs:806`; `crates/kernel/tests/kernel_anchor_write.rs:797` for a row `insert_anchor` wrote with no capture payload (unaudited)
Impact: a `reachable_from` anchor that failed after a descendant commit would turn every captured memory `Historical` after one commit, the U3 stop condition
Open questions: None.

### p2-reachable-from-negative-needs-complete-evidence

Type: safety
Reachability: test-only - as above
Status: active
Exercised: yes - the anchor-resolution tests construct absent objects, truncated windows, unreadable blobs, shallow boundaries, and budget exhaustion
Guarantee: `reachable_from` reports `DoesNotHold` only when the anchored commit is present, the ancestry test decided `false`, and the fallback window scan was complete with no match; every undecided step yields `Uncertain`.
Check: `always` - whenever the ladder returns `DoesNotHold { historical: false }` for a `ReachableFrom` condition, the anchor object was present, ancestry returned `Some(false)`, and `window_scan_complete` held
Fault/timing angle: budget exhaustion or interrupt during the ancestry walk or window scan
Required faults and enabling state: an absent anchor commit; a candidate window truncated at `CANDIDATE_WINDOW`; unreadable blobs; a shallow boundary; an exhausted `EvalBudget`
Confidence: high - [evidence](evidence/p2-reachable-from-negative-needs-complete-evidence.md). Read the `WindowMatch::None` guard in `resolve_commit` (`crates/kernel/src/applicability/resolve.rs:230`) and `window_scan_complete` at `:270`
Existing check: `crates/kernel/tests/kernel_anchor_resolution.rs:283`, `:325`, `:507`, `:601`, `:990`, `:1130`, `:1254`, `:1289`, `:1345`, `:1406`, `:1455` (unaudited)
Impact: a negative verdict on incomplete evidence would label a current memory `Historical` and drop it from injection
Open questions: None.

### p2-anchor-verdict-cache-key-covers-row-head-and-boundary

Type: safety
Reachability: test-only - as above
Status: active
Exercised: yes - the engine tests move HEAD, change the shallow boundary and sparse patterns, and share anchor ids across rows
Guarantee: A cached anchor verdict is reused only for a request whose checkout identity, anchor row fingerprint, HEAD, repository state, and patch-id algorithm all equal the cached entry's.
Check: `always` - for two evaluations that differ in exactly one `AnchorCacheKey` component (`checkout_identity`, `row_fingerprint`, `head`, `repository_state`, `patch_id_algorithm`), the second performs its own resolution; tightened by refinement R4 from "differ in a key component"
Fault/timing angle: HEAD or the shallow boundary moves between two batches
Required faults and enabling state: two batches across a HEAD move; a shallow-boundary change; two rows sharing an `anchor_id` but not a payload
Confidence: high - [evidence](evidence/p2-anchor-verdict-cache-key-covers-row-head-and-boundary.md). Read `AnchorCacheKey` at `crates/kernel/src/applicability/engine.rs:205`
Existing check: `crates/kernel/tests/kernel_applicability_engine.rs:148`, `:206`, `:518`, `:1029`, `:1064`, `:2621`, `:2659`, `:2881`, `:3080`, `:3434`, `:3676`, `:3943`, `:4024`, `:4095` (unaudited)
Impact: a stale cached `Holds` after a reset that dropped the anchored commit would keep a historical memory current
Open questions: None.

### p2-decision-parents-must-be-live-at-insert

Type: safety
Reachability: default-production - every memory-capture publish calls `insert_decision`, and since U3 ([#1135](https://github.com/ahrav/eidnara/issues/1135)) every capture decision of a job with a readable frozen HEAD names the job's anchor
Status: active
Exercised: yes - the domain and evidence clauses by Kernel slice tests; the anchor clause by `a_decision_inserted_before_its_anchor_is_not_found_and_the_commit_rolls_back` and, in production order, by every anchored capture publish (`captured_memories_cite_the_blocks_holding_their_quotes_and_anchor_at_head`)
Guarantee: `insert_decision` refuses with `NotFound` a decision whose domain, proposition, scope, anchor, or evidence parent is absent or invalidated in the envelope's transaction.
Check: `always` - every committed decision row names a live domain and, for each set parent column, a parent row live at the decision's `created_commit_seq`. The `anchor_id` clause was `always-or-unreached` under refinement R1 while no production input reached it; U3 inserts the job's anchor before its first decision, so the clause is `always` and the marker `sometimes(decision_insert_named_an_anchor_id)` fires on every anchored publish
Fault/timing angle: a parent retired in an earlier commit, or inserted later in the same envelope
Required faults and enabling state: a decision naming a missing domain; a decision naming an anchor inserted after it in one envelope
Confidence: high - [evidence](evidence/p2-decision-parents-must-be-live-at-insert.md). Read `crates/kernel/src/slice/write.rs#require_parents`
Existing check: `crates/kernel/tests/kernel_slice.rs:197`; `crates/kernel/tests/kernel_envelope.rs:669`; for anchors `crates/kernel/tests/kernel_anchor_write.rs:404` (unaudited)
Impact: a decision citing a missing anchor is refused `NotFound`, which fails the envelope and with it the whole capture job
Open questions: None.

### p2-citing-decision-carries-at-least-its-evidence-class

Type: safety
Reachability: default-production - the fold runs on every `insert_decision` and `insert_observation` that sets `evidence_id`, including review acceptance
Status: active
Exercised: yes - Kernel slice and review-acceptance tests cite `Sensitive` evidence from a `Normal` decision
Guarantee: A decision or observation whose row sets `evidence_id` stores the strictest of its asserted class, the class of the row that it replaces where a correction writes it, the live evidence's class and, where its scope names one project, each class that this project has given the same bytes, by references live and ended, with those of the rows whose project cannot be read.
Check: `always` - for every live decision with `evidence_id = e`, when the row was written: `rank(decision.sensitivity_class) >= rank(evidence_meta[e].sensitivity_class)`; where a correction wrote the row, `rank(decision.sensitivity_class)` was no lower than the rank of the class of the row that it replaced; and, where the decision's scope names one project, it was no lower than the rank of each class that this project had given the same bytes, by references live and ended that still named them, and of each class on a row of those bytes whose project cannot be read. A stored class is not rewritten when its evidence is tightened later. The tightening rewrites the class in `evidence_meta` alone; serving reads the class there, and so does the write of a row that cites the evidence (`crates/kernel/src/slice/write.rs#cited_class`).
Fault/timing angle: none
Required faults and enabling state: evidence stored `Sensitive` cited by a decision asserted `Normal`
Confidence: high - [evidence](evidence/p2-citing-decision-carries-at-least-its-evidence-class.md). Read `crates/kernel/src/slice/write.rs#cited_class` and, for a correction, `crates/kernel/src/slice/write.rs#correct_decision_inner` and `crates/kernel/src/slice/write.rs#correct_observation_inner`, which hand it the asserted class folded with the class of the row they replace
Existing check: `crates/kernel/tests/kernel_slice.rs#a_decision_citing_evidence_is_classified_no_lower_than_that_evidence`, `crates/kernel/tests/kernel_slice.rs#a_decision_serves_no_lower_than_its_cited_evidence_reads_today`; `crates/kernel/tests/kernel_review_acceptance.rs#an_accepted_decision_serves_no_lower_than_the_support_it_cites_reads_today`; for the class of the row that a correction replaces, on rows that cite no evidence, `crates/kernel/tests/kernel_slice.rs#a_correction_cannot_relabel_a_predecessor_below_its_class`; for the class that the scope's project gave the same bytes, at an insert and at a correction, `crates/kernel/tests/kernel_admission.rs#a_new_row_is_stored_at_the_class_that_its_project_gave_the_cited_bytes` (unaudited)
Impact: a decision classified below its evidence leaks the evidence's class through reads; for capture, the same fold would hide every row-cited memory from auto-inject (specification K4, OQ2-10)
Open questions: None.

### p2-cited-evidence-is-never-retired-or-swept

Type: safety
Reachability: explicit-config-only - `harness_capture` evidence exists only when source capture is enabled
Status: active
Exercised: partial - descriptor and local-file tests retire and sweep cited and uncited evidence, one with a citation that a row gains between the sweep's selection and its check of that row, and the stop-between-stores test deletes a session that holds both. The erase tests end a cited capture behind its session's deletion and behind its expiry, and keep the one of a session that stands and one that another memory cites. The tests of a maintenance pass end the capture of a corrected and of a retired memory, and keep the one that a live descriptor, a live decision's row or its event cites or that a memory review holds, also where the citation or the hold comes between the pass's read and its commit. Unexercised: a citation committed between a deletion's or an erase's listing and its commit, which the commit reads again; a capture that a live asserted edge alone cites
Guarantee: `retire_evidence` refuses, and `expire_harness_captures`, the maintenance pass that ends captures behind their last citation, `session.delete`, the erase of a record and the delete of a project's records keep, an evidence row that a live observation, decision, decision event, or asserted edge cites.
Check: `always` - no commit of a retirement, a sweep, a maintenance pass, a session deletion, or an erase ends an evidence row that is cited under `EVIDENCE_CITED_SQL` as that commit ends it
Fault/timing angle: a citation committed after the sweep selected the row for expiry, or after a deletion, an erase or a pass listed it
Required faults and enabling state: `harness_capture` evidence past `retain_until` with one live citing decision event; a MemoryReviewer hold added after selection; a deleted session one of whose captures a live decision cites; an erased record that cites a capture which a live row still cites; a corrected or retired memory whose capture a live row still cites or a memory review holds
Confidence: high - [evidence](evidence/p2-cited-evidence-is-never-retired-or-swept.md). Read `crates/kernel/src/slice/write.rs#EVIDENCE_CITED_SQL`, `crates/kernel/src/slice/write.rs#retire_evidence`, `crates/kernel/src/local_file.rs#expire_harness_captures`, and the deletion's `crates/daemon/src/harness_sources.rs#retire_uncited_evidence` and `crates/kernel/src/source_descriptor.rs#captures_without_live_descriptor`, and the erase's `crates/kernel/src/source_descriptor.rs#uncited_captures_of_decision`, and the maintenance pass's `crates/daemon/src/memory_reviewer/lifecycle.rs#end_uncited_captures` and `crates/kernel/src/source_descriptor.rs#captures_past_their_last_citation`
Existing check: `crates/kernel/tests/kernel_source_descriptors.rs#retiring_evidence_invalidates_uncited_evidence_and_refuses_cited_evidence`; `crates/daemon/tests/harness_sources.rs#harness_capture_expiry_keeps_held_and_cited_evidence_and_drains_in_pages`; `crates/kernel/src/local_file.rs#a_harness_capture_pinned_after_it_was_selected_for_expiry_is_kept`; `crates/kernel/src/local_file.rs#a_refused_harness_capture_rolls_back_alone_inside_its_page_commit`; `crates/kernel/src/local_file.rs#a_harness_capture_cited_after_it_was_selected_for_expiry_is_kept` for a citation behind the selection; `crates/daemon/src/source_capture_tests.rs#cited_capture_evidence_survives_expiry_and_refuses_retirement` and `crates/daemon/src/source_capture_tests.rs#a_capture_cited_ahead_of_its_expiry_is_still_read_behind_the_collector` for a capture citation event; `crates/daemon/src/source_capture_tests.rs#session_delete_retires_captured_sources_and_a_retry_recovers_a_stop_between_stores` for a deletion; `crates/daemon/tests/workspace_lifecycle/evidence.rs#a_capture_that_two_memories_cite_ends_with_the_second_erase` for an erase; `crates/daemon/tests/workspace_lifecycle/evidence.rs#a_projects_delete_ends_each_capture_that_only_its_records_cite` for a project's delete; `crates/daemon/tests/workspace_lifecycle/evidence.rs#a_capture_stays_while_a_session_a_memory_or_a_review_has_it` and `crates/daemon/tests/workspace_lifecycle/evidence.rs#a_message_that_is_held_or_cited_behind_the_passs_read_stays` and `crates/daemon/tests/workspace_lifecycle/evidence.rs#only_a_hold_that_stands_keeps_a_message` for a maintenance pass (unaudited)
Impact: retired evidence would break every citation that names it
Open questions: None.

### p2-capture-commit-replays-by-job-key-and-frozen-digest

Type: safety
Reachability: default-production - every native capture submit of an extraction whose output parses reaches `publish_captured_memories` for each source whose plan the store accepts, within the submit's commit budget
Status: active
Exercised: yes - `correction_supersedes_and_replay_or_duplicate_creates_no_extra_memory` replays a publish; the envelope test replays a receipt and changes its digest
Guarantee: The capture commit's operation key is the project's `memory_capture` key for the job id and its request digest is the SHA-256 of the frozen prepared plan, so a replay of the same plan returns the stored receipt with no new rows and a changed plan under the same key is `Conflict`.
Check: `always` - for every receipt of producer `memory_capture`, a second commit with the same key and digest is `replayed` and adds no row; one with a different digest returns `Conflict`. Production reaches the digest conflict when a committed source's queue row is pruned and the same message is queued and planned again with another extraction: the source is completed and no new row is written (`a_source_that_the_kernel_took_in_before_is_extracted_once_more_and_not_again`, `crates/daemon/src/memory_auto_delivery_tests.rs:13806`). Refinement R7 marked the conflict test-only before that path was handled
Fault/timing angle: the first commit's reply is lost and the job is retried
Required faults and enabling state: a publish retried after success; a frozen plan altered under the same key
Confidence: high - [evidence](evidence/p2-capture-commit-replays-by-job-key-and-frozen-digest.md). Read `publish_captured_memories` at `crates/daemon/src/memory_capture.rs#publish_captured_memories` and the frozen-plan read in `publish` at `crates/daemon/src/memory_capture.rs#publish`
Existing check: `crates/daemon/src/memory_capture.rs#correction_supersedes_and_replay_or_duplicate_creates_no_extra_memory`; `crates/kernel/tests/kernel_envelope.rs#receipt_replay_is_effect_free_and_digest_conflict_is_typed`; `crates/daemon/src/lib.rs#automatic_capture_commits_once_and_is_explicitly_retrievable` (unaudited)
Impact: a non-replaying retry would duplicate memories; a digest that omitted plan fields would let a changed plan replay the old receipt
Open questions: None.

### p2-capture-quote-is-an-exact-substring-of-its-own-batch-source

Type: safety
Reachability: default-production - every extraction output passes `parse_capture_batch`; the answer of a statement reading, issued only with `memory.statement_reading.enabled`, passes `reading::parse_reading`, which keeps only verbatim substrings of its one source, and each read statement then passes the same validation as an extractor's memory
Status: active
Exercised: yes - memory-capture unit tests and the native lease test submit malformed, foreign, and invented sources
Guarantee: A captured memory is accepted only when its `message_id` names a message of the batch and its quote is a nonempty substring of at most 2048 bytes of that same message's text; an unknown or duplicate source id refuses the whole batch, except that beside exactly one decision for each message of the batch the decisions whose string `message_id` names no message are left out unread.
Check: `always` - for every prepared memory, `source.text.contains(quote)` for the batch message whose id the memory's row names; a row is left out unread only when every batch message has exactly one row and the row's `message_id` is a string that names no batch message, and the whole batch is refused when any other row's `message_id` is absent, is no string, names no batch message, or repeats one
Fault/timing angle: none
Required faults and enabling state: a quote taken from another message of the batch; an invented `message_id`; a duplicate `message_id`; an empty quote; quotations of one user message that join into one statement
Confidence: high - [evidence](evidence/p2-capture-quote-is-an-exact-substring-of-its-own-batch-source.md). Read `parse_capture_batch` at `crates/daemon/src/memory_capture.rs#parse_capture_batch` and `validate_capture_memories` at `crates/daemon/src/memory_capture.rs#validate_capture_memories`; the prompt states the rule at `crates/daemon/src/memory_capture.rs#CAPTURE_SYSTEM_PROMPT` (offset corrected by refinement R8)
Existing check: `crates/daemon/src/memory_capture.rs#malformed_or_incomplete_answers_never_become_successful_empty_captures`, `crates/daemon/src/memory_capture.rs#a_bad_source_does_not_discard_another_sources_valid_facts`, `crates/daemon/src/memory_capture.rs#a_refused_source_does_not_consume_a_replacement_target_for_a_later_source`, `crates/daemon/src/memory_capture.rs#quotation_from_another_message_is_not_evidence`, `crates/daemon/src/memory_capture.rs#a_reply_answering_each_source_once_keeps_its_decisions_beside_invented_ids`, `crates/daemon/src/memory_capture.rs#sentences_quoted_one_by_one_after_a_colon_join_the_statement_they_follow`, `crates/daemon/src/memory_capture.rs#batches_are_refused_not_truncated_and_errors_do_not_echo_data`; `crates/daemon/src/lib.rs#automatic_capture_rejection_stays_pending_not_successful_empty_memory` (unaudited)
Impact: a quote from another message would cite evidence for a statement the source never made
Open questions: None.

### p2-capture-job-and-decision-identity-derive-from-the-source-tuple

Type: safety
Reachability: default-production - every enqueue and every publish
Status: active
Exercised: partial - store and daemon tests enqueue the same source twice, hash out-of-grammar ids, and publish batches; `a_stored_plan_ends_work_in_progress_and_conflicts_on_a_standing_statement` derives an ended revision's id from its seed, `the_two_rows_of_a_replaced_plan_keep_their_relation_under_new_ids` derives the id of a replaced plan's record under an import, and no test derives the id of an extraction decision or of a contested or settled revision from its seed
Guarantee: A capture job id is the SHA-256 of a domain tag, which tells a fragment with text beside it from any other source, and of `(project, harness, session_id, message_id, role, redacted text)` with length prefixes, and the object id of each decision a job's extraction writes is derived from `(job_id, memory index)`, so a retried job writes the same ids. A contested, settled, or ended statement's revision takes its id from the statement it supersedes and the contesting fact, the settling job, or the ending fact (`crates/daemon/src/memory_capture.rs#rewrite_statement`), so a retried commit writes the same revision. The record of the ended words of a plan that an approved newer plan replaced is no revision of the plan: its id is the plan's last id with the digits in the turned order (`crates/daemon/src/memory_capture.rs#id_beside`).
Check: `always` - for every capture job, `job_id == job_id(source, redacted_text)`, and for every capture decision its extraction writes, `object_id == "mem_" + sha256(job_id + ":" + index)[..32]`; for every revision a rewrite writes, `object_id == "mem_" + sha256(predecessor_id + ":" + kind + ":" + by)[..32]`, where `kind` and `by` are `contested` and the contesting fact's id, `settled` and the settling job's id, or `ended` and the ending fact's id; for the record of the ended words of a plan that an approved newer plan replaced, `object_id == "mem_" + reversed(plan_id[4..])`
Fault/timing angle: none
Required faults and enabling state: the same source enqueued twice; a fragment id outside the store grammar
Confidence: high - [evidence](evidence/p2-capture-job-and-decision-identity-derive-from-the-source-tuple.md). Read `job_id` at `crates/memory-store/src/memory_capture.rs#job_id`, the hashed fragment id in `native_capture_fragments` at `crates/daemon/src/memory_capture.rs#native_capture_fragments`, and the object id at `crates/daemon/src/memory_capture.rs#write_captured_memories`
Existing check: `crates/memory-store/src/memory_capture.rs#job_identity_derives_from_redacted_text_so_a_stored_digest_cannot_confirm_a_secret`; `crates/daemon/src/memory_capture.rs#native_capture_streams_utf8_fragments_without_reasoning_or_full_text_copy`, `crates/daemon/src/memory_capture.rs#a_source_id_outside_the_capture_grammar_is_hashed_not_poisonous`, `crates/daemon/src/memory_capture.rs#distinct_replacement_targets_survive_quotation_collapse_as_separate_memories`, `crates/daemon/src/memory_capture.rs#a_replacement_target_survives_quotation_collapse_whatever_the_output_order`, `crates/daemon/src/memory_capture.rs#correction_supersedes_and_replay_or_duplicate_creates_no_extra_memory`, `crates/daemon/src/memory_capture.rs#a_stored_plan_ends_work_in_progress_and_conflicts_on_a_standing_statement`; `crates/daemon/src/lib.rs#automatic_capture_commits_once_and_is_explicitly_retrievable`, `crates/daemon/src/lib.rs#transform_checkpoints_only_pi_delta_messages_and_never_twice` (unaudited)
Impact: unstable ids would duplicate memories on retry and break the deterministic anchor id U3 derives from the job id
Open questions: None.

### p2-capture-publish-and-session-delete-are-serialized

Type: safety
Reachability: default-production - every capture publish, checkpoint, and session delete takes `capture_commit_gate`, and so does every failed-command judgment, which runs under the source capture consent
Status: active
Exercised: partial - daemon tests race checkpoints and publishes against session delete, and hand a failed-command task off before a delete; `a_delete_fence_retires_the_session_s_entry_at_both_ends`, a unit test of the delete's fence over a memo and a gate of its own, observes the fence's two retirements and the gate after the fence is gone. Unexercised: the fence's last retirement and its gate release as one step with respect to a handoff, a failed-command task that starts its gate wait while the delete holds the gate and finds its entry gone, and the gate held through the recorder's commit itself and the memo update after it
Guarantee: Capture publication, capture checkpointing, source-capture publish, the failed-command recorder's judgment of one command result, and session deletion each hold `capture_commit_gate` for their whole store and Kernel write, so a deleted session's sources and failed-command facts land wholly before or wholly after the sweep. A deletion's hand-over of the artifacts that its pages name to the collector follows the release of the gate; it ends no row.
Check: `always` - no capture publish that was handed off before a completed delete of its session has a `commit_seq` after that delete's sweep committed, and a pass handed off after the delete publishes as before; a source publish compares the delete epoch its pass sampled with the daemon's under the gate and commits only when the two are equal, so a pass publishes nothing when a completed delete, of its session or of another, advanced the epoch between the sample and that comparison, also when the pass hands off after that delete, and a pass that samples after the delete publishes as before; observed by holding the gate from a test thread and asserting the competing operation has not committed (refinement R5 adds this gate-hold observation method); a failed-command task handed off before a delete that raises its fence, or while that delete holds the gate, commits nothing after it, also after a delete that ended between its two stores or was refused in the memory store's delete, a fact committed before the delete stays live, and a pass handed off after the delete writes as before; a delete that is refused, or whose read of the lineage fails, ahead of its fence retires no such task
Fault/timing angle: a checkpoint, a publish, or a failed-command task admitted before a delete that runs after it, also a delete that ends between its two stores
Required faults and enabling state: a session delete issued while a checkpoint, a publish, or a failed-command judgment waits on the gate or holds it; a failed-command task handed off while the delete holds the gate; a delete that stops between the Kernel step and the memory-store delete (`source_capture.stop_after_retirement`), then its retry
Confidence: high - [evidence](evidence/p2-capture-publish-and-session-delete-are-serialized.md). Read the gate in `publish` at `crates/daemon/src/memory_capture.rs#publish`, the delete path at `crates/daemon/src/lib.rs#handle_session_delete_value`, and `capture_after_response` at `crates/daemon/src/lib.rs#capture_after_response`, and the recorder's gate in `record` at `crates/daemon/src/memory_capture/failures.rs#record`
Existing check: `crates/daemon/src/lib.rs#a_checkpoint_that_loses_the_race_to_session_delete_requeues_nothing`, `crates/daemon/src/lib.rs#a_cancelled_session_delete_still_purges_in_memory_state`, `crates/daemon/src/lib.rs#explicit_capture_checkpoints_serialize_with_session_delete_off_the_worker`, `crates/daemon/src/lib.rs#session_delete_waits_for_the_capture_gate_off_the_runtime_worker`; `crates/daemon/src/lib.rs#native_capture_leases_expire_and_never_publish_stale_or_deleted_sources`; `crates/daemon/src/source_capture_tests.rs#a_delete_after_the_handoff_publishes_nothing_for_the_queued_window`; `crates/daemon/src/memory_auto_delivery_tests.rs#a_result_is_judged_under_the_capture_publication_gate`, `crates/daemon/src/memory_auto_delivery_tests.rs#a_failed_command_of_a_pi_request_is_recorded_and_a_deleted_session_writes_nothing`; `crates/daemon/src/session_delete_race_tests.rs#a_delete_that_another_projects_first_pass_overtakes_is_refused_and_takes_nothing_of_it`, `crates/daemon/src/session_delete_race_tests.rs#a_delete_whose_read_fails_takes_no_row_of_the_session`; `crates/daemon/src/memory_capture/failures.rs#a_delete_fence_retires_the_session_s_entry_at_both_ends` (unaudited)
Impact: an interleaving would leave a deleted session's memory or descriptor live, and would let a failed-command task that was handed off before the delete, or while the delete held the gate, commit a fact after the delete's fence retired the session's place in the memo; a failed-command fact committed before the delete stays live, and a pass handed off after the delete writes as before, which are the recorder's designed outcomes
Open questions: None.

### p2-messages-descriptor-identity-is-per-block-and-evidence-id-is-the-receipt-key

Type: safety
Reachability: explicit-config-only - `messages` descriptors are published only when source capture is enabled
Status: active
Exercised: yes - source-capture tests publish Pi windows; Kernel descriptor tests read by identity; the tests of equal bytes hold one text for two projects, a published claim or a capture beside a capture, and end the first by an erase, an expiry, or a session delete
Guarantee: Each text block of a captured message is one `messages` unit with identity `(project_id, harness, session_id, message_id, block_index)`, and its evidence id is `srcev:` followed by the unit's receipt key, which a capture job cannot recompute from the text.
Check: `always` - for every live `messages` descriptor, its identity has exactly those five fields and `detail.evidence_id == "srcev:" + unit.key`
Fault/timing angle: none
Required faults and enabling state: a Pi message with two text blocks; a re-published revision of one message
Confidence: high - [evidence](evidence/p2-messages-descriptor-identity-is-per-block-and-evidence-id-is-the-receipt-key.md). Read `SessionIdentity::message_unit` at `crates/daemon/src/harness_sources.rs:216` and `evidence_request` at `:1185`
Existing check: `crates/daemon/src/source_capture_tests.rs#a_pi_window_publishes_user_text_and_tool_results`, `crates/daemon/src/source_capture_tests.rs#pi_entry_identity_on_the_row_decides_capture_and_never_the_response`; `crates/kernel/tests/kernel_source_descriptors.rs:494`, `:2484`, `:2593`, `:2717`, `:2795`, `:2871`; `crates/daemon/tests/harness_sources.rs#mixed_sessions_create_pending_only_for_message_text`; `crates/daemon/tests/workspace_lifecycle/evidence.rs#an_erase_in_one_workspace_leaves_the_others_capture_of_equal_bytes`, `crates/daemon/tests/workspace_lifecycle/evidence.rs#an_expiry_in_one_workspace_leaves_the_others_capture_of_equal_bytes`, and `crates/daemon/tests/workspace_lifecycle/evidence.rs#a_session_delete_in_one_workspace_leaves_the_others_capture_of_equal_bytes` for equal bytes of two projects through each end (unaudited)
Impact: a descriptor keyed per message rather than per block, or an evidence id derived from text, would break the U3 citation join
Open questions: None.

### p2-deferred-source-units-publish-on-a-later-pass

Type: reachability
Reachability: explicit-config-only - source capture only
Status: active
Exercised: yes - the 33-unit window test and the starting-kernel test publish the deferred unit on a later pass
Guarantee: A unit the memo records as `Pending` can publish on a later pass that offers it again, so a completed publish can leave a unit deferred.
Check: `sometimes` - a campaign constructs a window whose memo holds a `Pending` entry and a later pass that publishes it; narrowed by refinement R6 to publication from the memo's `Pending` entry
Fault/timing angle: the Kernel is starting or the window exceeds one pass's unit bound
Required faults and enabling state: a 33-unit window; a Kernel still starting during the first pass
Confidence: high - [evidence](evidence/p2-deferred-source-units-publish-on-a-later-pass.md). Read `Disposition::Pending` at `crates/daemon/src/source_capture.rs:192`
Existing check: `crates/daemon/src/source_capture_tests.rs:204`, `:452`, `:488`, `:1098`, `:1259`; `crates/daemon/src/source_capture_tests.rs#a_completed_publish_with_a_deferred_unit_reports_descriptor_not_found` for the settlement witness (unaudited)
Impact: without the witness, U4's rule that settlement means job end rather than descriptor presence is untested
Open questions: None.

### p2-git-open-is-isolated-and-allocation-bounded

Type: safety
Reachability: default-production - every native capture submit of an extraction whose output parses opens the project root through `git_sources::open_with_slots` in `observe_head` (`crates/daemon/src/memory_capture/head.rs:32`), added by U2 ([#1134](https://github.com/ahrav/eidnara/issues/1134)); before U2 the only caller was `GitReconciler`, which only tests construct (relabelled per METHOD rule 4)
Status: active
Exercised: yes - git-source tests refuse selections and an oversized delta base; the head-observation tests open repositories through `open_with_slots`, refuse the roots the default sizing refuses, and exhaust the first slot count
Guarantee: The daemon's repository open skips installation, user, and system configuration, ignores replacement refs, and installs `max_object_bytes` as gix's allocation limit after the repository's own configuration.
Check: `always` - every repository the daemon opens through `git_sources::open` or `git_sources::open_with_slots` has `objects.ignore_replacements` set and the allocation limit equal to the bound; a packed delta whose base exceeds it is refused
Fault/timing angle: none
Required faults and enabling state: a delta-packed commit against an oversized base; a repository declaring an unsupported `extensions.objectFormat`
Confidence: high - [evidence](evidence/p2-git-open-is-isolated-and-allocation-bounded.md). Read `isolated_options` at `crates/daemon/src/git_sources.rs:131`, `open` at `:138`, `open_with_slots` at `:148`, and `file_object_kind` at `:205`
Existing check: `crates/daemon/tests/git_sources.rs:549`, `:827`; `crates/daemon/src/memory_capture/head.rs:416`, `:690` (unaudited)
Impact: an unisolated open would let repository or user configuration raise the bound or substitute objects
Open questions: None.

### p2-new-anchor-row-decodes-on-write

Type: safety
Reachability: default-production - every memory-capture publish of a job with a readable frozen HEAD that writes a fact from its extraction, a fact that supersedes a target included, calls `Envelope::insert_anchor` once, before the job's first such fact (`crates/daemon/src/memory_capture.rs#write_captured_memories`); a publish whose memories all skip as duplicates makes no call, whether it writes no decision or writes a settled or contested revision, and every contested, settled, or ended revision names the `anchor_id` of the row it supersedes, and the record of a replaced plan's ended words that of the plan's last row, which can be absent (`crates/daemon/src/memory_capture.rs#rewrite_statement`), added by U3 ([#1135](https://github.com/ahrav/eidnara/issues/1135))
Status: active
Exercised: yes - `every_anchor_kind_commits_a_row_the_engine_decodes_and_a_decision_can_reference` writes all seven kinds; `invalid_anchors_are_refused_as_invalid_input_with_a_typed_cause` refuses the required faults
Guarantee: Every `anchors` row committed through `insert_anchor` decodes with `AnchorCondition::decode`, holds values only in the columns its kind owns, carries a lowercase hex oid for git kinds, and fits within `MAX_OBJECT_PAYLOAD_BYTES`.
Check: `always` - after any commit that inserted an anchor, `validate_anchor_row(row)` is `Ok` for every stored row, which runs the engine's bound check and `AnchorCondition::decode` (and with it the unowned-column check); asserted at the end of each writing test because the writer is the only path that adds rows
Fault/timing angle: none
Required faults and enabling state: an uppercase oid, a 39-character oid, a captures payload above the bound, a non-half-open interval, an empty value, an unparseable range, duplicate captures, a capture naming another commit, a secret in a value or in any capture field including beside an absent `tree_oid` or `patch_id`, and a raw row with an unowned column
Confidence: high - [evidence](evidence/p2-new-anchor-row-decodes-on-write.md). Read `validate_anchor` at `crates/kernel/src/anchor_write.rs:297` and `insert_anchor_inner` at `:410`; the typed `AnchorValue` (`:36`) makes an unowned column unrepresentable, and the round trip at `:150` compares the decoded condition to the request
Existing check: `crates/kernel/tests/kernel_anchor_write.rs:311`, `:459`, `:684`, `:383` (unaudited)
Impact: a capture decision anchored to an undecodable row evaluates `Uncertain` forever and revalidation fails silently
Open questions:
- The specification asked whether the writer accepts a typed enum or a raw `AnchorRowSpec`; #1133 resolved it as the typed `AnchorValue` enum, with `validate_anchor_row` exposed for raw-row checks only.

### p2-new-anchor-and-registry-share-one-envelope

Type: safety
Reachability: default-production - as above
Status: active
Exercised: yes - `a_decision_failure_after_the_anchor_rolls_back_both` and `a_duplicate_anchor_id_is_a_conflict_within_and_across_commits` construct the required fault and the duplicate cases
Guarantee: An `anchors` row and its `object_registry` row are visible together or not at all, and a decision referencing the anchor is committed in the same or a later `commit_seq`.
Check: `always` - for every live `anchors` row there is an `object_registry` row of kind `anchor` with the same `object_id` and `created_commit_seq`, and every `decisions.anchor_id` names a row with `created_commit_seq <= decision.created_commit_seq`
Fault/timing angle: a refusal inside the same envelope after the anchor insert
Required faults and enabling state: `insert_decision` fails after `insert_anchor` succeeded inside one closure; a duplicate `anchor_id` within one envelope and across two commits
Confidence: high - [evidence](evidence/p2-new-anchor-and-registry-share-one-envelope.md). Read `insert_anchor_inner` at `crates/kernel/src/anchor_write.rs:410` and `Envelope::guarded` at `crates/kernel/src/envelope.rs#guarded`
Existing check: `crates/kernel/tests/kernel_anchor_write.rs:434`, `:732`, `:404`; `crates/daemon/tests/claim_sources.rs:1512` (unaudited)
Impact: an orphan anchor is unreachable and inflates the registry; a decision inserted before its anchor is refused `NotFound` and fails the job
Open questions: None.

### p2-new-capture-anchor-identity-is-deterministic

Type: safety
Reachability: default-production - every anchored capture publish
Status: active - activated by U3 ([#1135](https://github.com/ahrav/eidnara/issues/1135))
Exercised: partial - `one_job_and_plan_always_write_the_same_anchor_and_decision_rows` publishes one job and plan into two fresh Kernels; `a_retry_after_a_rolled_back_publish_writes_one_anchor_and_the_same_rows` refuses a publish after its anchor and first decision were written, then retries into the same Kernel; `a_replayed_publish_adds_no_rows_and_no_counts` replays a committed publish; no listed test checks that an ended revision of an anchored statement keeps its predecessor's `anchor_id`
Guarantee: The anchor id for a capture job is a pure function of `(job_id, head_oid)`, so a retry after a rolled-back commit produces identical bytes and converges on one row, and two jobs at one oid produce two rows.
Check: `always` - for every capture decision a job's extraction writes with `anchor_id = Some(a)`, `a == "anchor_" + sha256(job_id + ":" + oid)[..32]` for the job's frozen head, every capture decision the job's extraction writes names `a`, and exactly one live `anchors` row has that id; a contested, settled, or ended statement's revision names the `anchor_id` of the row it supersedes, and the record of a replaced plan's ended words that of the plan's last row (`crates/daemon/src/memory_capture.rs#rewrite_statement`); a retry rebuilds byte-identical anchor and decision rows, but for the `said_at_ms` of a decision's rationale, which a retry lacks behind a start of the daemon or a rolled-back end of the queued message, and but for the revision of a repeated statement, which such a retry can leave unwritten, and its citation events match in kind and evidence id while `recorded_at` is the retry's clock
Fault/timing angle: a retry after a rolled-back or lost commit
Required faults and enabling state: the same job and plan published into two fresh Kernels; a committed publish whose completion the store refuses, then a retry
Confidence: high - [evidence](evidence/p2-new-capture-anchor-identity-is-deterministic.md). Read `anchor_spec` at `crates/daemon/src/memory_capture/cite.rs#anchor_spec` and the lazy insert in `write_captured_memories` at `crates/daemon/src/memory_capture.rs#write_captured_memories`
Existing check: `crates/daemon/src/memory_capture.rs#one_job_and_plan_always_write_the_same_anchor_and_decision_rows`, `crates/daemon/src/memory_capture.rs#a_retry_after_a_rolled_back_publish_writes_one_anchor_and_the_same_rows`; `crates/daemon/src/source_capture_tests.rs#a_replayed_publish_adds_no_rows_and_no_counts`; `crates/daemon/src/source_capture_tests.rs#captured_memories_cite_the_blocks_holding_their_quotes_and_anchor_at_head` (one anchor per job); `crates/kernel/tests/kernel_anchor_write.rs:732` for the Kernel refusal of a second row (unaudited)
Impact: duplicate anchors per job, or `Conflict` on retry that permanently fails the job
Open questions:
- Whether anchors should be shared across jobs at one oid (needs human input; the model keeps per-job identity because `insert_anchor` refuses duplicates and no receipt covers a cross-job row).

### p2-new-head-observed-once-and-frozen

Type: safety
Reachability: default-production - every `memory.capture.submit` of an extraction whose output parses observes HEAD in `accept_native_output`; the submit of a statement reading, issued only with `memory.statement_reading.enabled`, observes no HEAD, freezes no plan, and publishes nothing (`crates/daemon/src/memory_capture/native.rs:1063`)
Status: active - activated by U2 ([#1134](https://github.com/ahrav/eidnara/issues/1134)); U3 ([#1135](https://github.com/ahrav/eidnara/issues/1135)) adds the anchor-equals-frozen-head clause
Exercised: partial - `a_submission_freezes_one_checkout_head_in_every_plan_and_a_retry_keeps_it` freezes one head in both jobs of a submission for five roots and keeps it across a later commit and a retry; the head-observation tests freeze loose, packed, delta-packed, and alternate HEAD commits and a HEAD that reaches its commit through branch aliases; `captured_memories_cite_the_blocks_holding_their_quotes_and_anchor_at_head` and `misses_carry_one_closed_reason_each_and_the_counters_follow_them` check each anchor's oid against the fixture HEAD, detached included; no listed test checks that an ended revision of an anchored statement keeps its predecessor's `anchor_id`
Guarantee: The checkout HEAD is read once per `memory.capture.submit` of an extraction whose output parses, before any plan of that submission is frozen, and the observation is part of the frozen `prepared_json`, so the receipt digest covers the anchor's value.
Check: `always` - every job frozen by one submission carries the identical `head`, equal to the commit the fixture's HEAD named at submit, and a retry publishes that frozen value; after U3, for every capture decision a job's extraction writes with an anchor, `anchors.reachable_from_oid == parse(prepared_json).head`; a contested, settled, or ended statement's revision keeps the anchor of the row it supersedes, whose oid is the head frozen for the job whose extraction wrote that statement
Fault/timing angle: a `git checkout` between the submit and its retry
Required faults and enabling state: a commit on the checked-out branch between the submit and the retry, with completion refused so the frozen plans stay in the store
Confidence: high - [evidence](evidence/p2-new-head-observed-once-and-frozen.md). Read `accept_native_output` (`crates/daemon/src/memory_capture/native.rs#accept_native_output`): one `observe_head` call precedes the loop that freezes each job's plan, and the receipt digest covers every frozen byte (`crates/daemon/src/memory_capture.rs#capture_intent`)
Existing check: `crates/daemon/src/lib.rs#a_submission_freezes_one_checkout_head_in_every_plan_and_a_retry_keeps_it`; `crates/daemon/src/memory_capture/head.rs#a_branch_head_and_a_detached_head_freeze_their_commit`, `crates/daemon/src/memory_capture/head.rs#a_head_through_a_branch_alias_freezes_the_aliased_commit`, `crates/daemon/src/memory_capture/head.rs#a_packed_head_commit_freezes_whole_or_as_a_delta_from_the_pack_files`, `crates/daemon/src/memory_capture/head.rs#a_head_commit_in_an_alternate_freezes_when_the_store_holds_more_indices_than_its_first_slots`; `crates/daemon/src/source_capture_tests.rs#captured_memories_cite_the_blocks_holding_their_quotes_and_anchor_at_head`, `crates/daemon/src/source_capture_tests.rs#misses_carry_one_closed_reason_each_and_the_counters_follow_them` (unaudited)
Impact: the anchor stops describing the revision at which the quote was observed, and the receipt no longer covers the anchor's value
Open questions: None.

### p2-new-head-unavailable-keeps-decision-admitted

Type: safety
Reachability: default-production - capture in an unborn, unreadable, unsupported-format, or non-repository root
Status: active - activated by U2 ([#1134](https://github.com/ahrav/eidnara/issues/1134)); completed by U3 ([#1135](https://github.com/ahrav/eidnara/issues/1135)) with the rationale reason, the counter, and the no-anchor clause
Exercised: yes - U2 freezes `head_unavailable` for unborn, plain, unsupported-format, missing, non-commit, and absent-object roots, roots with a cyclic alternates chain or an unlistable pack directory, a HEAD whose commit only another repository's pack holds, and a HEAD whose branch alias is cyclic or names an unborn branch; U3's `misses_carry_one_closed_reason_each_and_the_counters_follow_them` admits decisions at a plain and an unborn root with no anchor row and `anchor: "head_unavailable"`, and `a_plan_frozen_without_a_head_publishes_as_before` does so for a plan without `head`
Guarantee: When HEAD is unborn or unreadable, the object format is unsupported, or the root is not a repository, the decision is still admitted with `anchor_id = None` and rationale `anchor: "head_unavailable"`, and no `anchors` row is written for the job.
Check: `always-or-unreached` - the path runs only when the head observation is unavailable; whenever it runs, the committed decision has `anchor_id IS NULL`, the rationale carries the reason, and no anchor row names the job
Fault/timing angle: none
Required faults and enabling state: a root with no `.git`; an unborn branch; an `objectFormat` gix refuses
Confidence: medium - [evidence](evidence/p2-new-head-unavailable-keeps-decision-admitted.md). The owner decided on 2026-10-25 (OQ2-11) that a detached HEAD anchors at its commit, which removes detached HEAD from this path; `observe_head` (`crates/daemon/src/memory_capture/head.rs:32`) maps every other refusal to `HeadUnavailable`
Existing check: `crates/daemon/src/memory_capture/head.rs#a_head_through_a_branch_alias_freezes_the_aliased_commit`, `crates/daemon/src/memory_capture/head.rs#unborn_unsupported_non_commit_absent_and_non_repository_roots_are_unavailable`, `crates/daemon/src/memory_capture/head.rs#a_pack_index_of_another_repository_never_answers`; `crates/daemon/src/lib.rs#a_submission_freezes_one_checkout_head_in_every_plan_and_a_retry_keeps_it`, `crates/daemon/src/lib.rs#a_plan_frozen_without_a_head_publishes_as_before`; `crates/daemon/src/source_capture_tests.rs#misses_carry_one_closed_reason_each_and_the_counters_follow_them` (unaudited)
Impact: capture would stop in fresh checkouts
Open questions: None.

### p2-new-citation-is-alias-only

Type: safety
Reachability: explicit-config-only - citations exist only when source capture publishes `messages` descriptors
Status: active - activated by U3 ([#1135](https://github.com/ahrav/eidnara/issues/1135))
Exercised: yes - `captured_memories_cite_the_blocks_holding_their_quotes_and_anchor_at_head` compares every citation event with the descriptor of the job's own message; `an_invented_source_id_is_refused_before_any_citation_lookup` refuses an output naming a source outside the batch
Guarantee: Every citation a capture decision carries is the `detail.evidence_id` of a live `messages` descriptor whose identity is the job's `(project_id, harness, session_id, message_id)`, read inside the publish envelope; no byte of the model output reaches it.
Check: `always` - for every capture citation event, the evidence id equals the `detail.evidence_id` of a descriptor of the job's lineage tuple live at the decision's commit, and `PreparedCapture` (which denies unknown fields) has no evidence field
Fault/timing angle: none
Required faults and enabling state: model output naming a source outside the batch; a message published in another session with the same id
Confidence: high - [evidence](evidence/p2-new-citation-is-alias-only.md). Read `Citation::lookup` at `crates/daemon/src/memory_capture/cite.rs#lookup`, which derives each lineage from the job row alone (`crates/daemon/src/memory_capture/cite.rs#message_lineages`, which validates the shared identity fields and hashes their encoding once through the Kernel's `lineage_ids_varying_last_field`), and the call inside the publish envelope at `crates/daemon/src/memory_capture.rs#write_captured_memories`
Existing check: `crates/daemon/src/source_capture_tests.rs#captured_memories_cite_the_blocks_holding_their_quotes_and_anchor_at_head`, `crates/daemon/src/source_capture_tests.rs#an_invented_source_id_is_refused_before_any_citation_lookup` (unaudited)
Impact: a model-emitted id would let the extraction forge its own evidence link
Open questions: None.

### p2-new-citation-block-target-rule

Type: safety
Reachability: explicit-config-only - as above
Status: active - activated by U3 ([#1135](https://github.com/ahrav/eidnara/issues/1135)), restated for `block`, `span`, and `first` (ADR-P2-001)
Exercised: yes - the end-to-end test cites a one-block message (`block`), the third of four items (`block`, that block only), a quote across two items (`span`, two events ascending), a quote starting at a separator (`span` of the blocks on both sides), and a message whose first block source capture refused for a secret, so no block locates (`first`, the lowest live block); unit and property tests cover inner newlines, empty blocks, a stopped walk, and random quotes of fully located messages
Guarantee: A cited capture decision cites the located block holding the first occurrence of its quote (`block`), the run of located adjacent blocks the occurrence crosses, a separator it touches joining the blocks on both sides (`span`), or else the lowest live block (`first`), and records the rule, the ascending block indexes, and their evidence ids in its rationale.
Check: `always` - for every cited capture decision, `citation_block` is `block` or `span` exactly when the cited blocks' bytes joined with `\n` contain the quote's first occurrence, `first` cites the lowest live `block_index`, and `citation_blocks` and `citation_evidence` list the cited blocks in ascending order, parallel to the citation events
Fault/timing angle: none
Required faults and enabling state: a multi-block message with the quote in a later item; a quote across the `\n` join; a quote starting at a separator; a block source capture refused, so the redacted job text locates no block
Confidence: high - [evidence](evidence/p2-new-citation-block-target-rule.md). Read `locate` at `crates/daemon/src/memory_capture/cite.rs:198` and `target` at `:230`
Existing check: `crates/daemon/src/source_capture_tests.rs#captured_memories_cite_the_blocks_holding_their_quotes_and_anchor_at_head`; `crates/daemon/src/memory_capture/cite.rs#blocks_with_inner_newlines_are_located_in_order_and_the_walk_stops_at_a_miss`, `crates/daemon/src/memory_capture/cite.rs#a_quote_cites_its_block_the_run_it_spans_or_the_lowest_block`, `crates/daemon/src/memory_capture/cite.rs#every_block_of_a_joined_message_is_located_at_its_own_bytes`, `crates/daemon/src/memory_capture/cite.rs#a_quote_of_a_fully_located_message_cites_blocks_whose_join_holds_it` (unaudited)
Impact: revalidation reports a false mismatch for correctly captured memories
Open questions: None.

### p2-new-citation-folds-sensitivity-and-pins-evidence

Type: safety
Reachability: explicit-config-only - as above
Status: active - activated by U3 ([#1135](https://github.com/ahrav/eidnara/issues/1135)); under the decision-event placement the owner chose for OQ2-10 the guarantee is the evidence pin, and the decision's class is its own
Exercised: yes - `cited_capture_evidence_survives_expiry_and_refuses_retirement` sweeps past the retention deadline and attempts the retirement; a second test reads the cited bytes behind the sweep and the collector; the end-to-end test checks the cited decision keeps class `normal` and an empty `decisions.evidence_id`
Guarantee: The evidence a capture decision cites survives `expire_harness_captures` while the decision is live, retiring it while cited is refused, and the decision row's own class and `evidence_id` stay as an uncited decision's.
Check: `always` - for every live cited capture decision, each cited evidence row is live after every sweep, `retire_evidence` on it returns `Conflict`, `decisions.evidence_id IS NULL`, and `sensitivity_class` is the class the capture asserted
Fault/timing angle: a sweep running after the evidence's `retain_until`
Required faults and enabling state: cited evidence past `retain_until` with one live citing decision; a retirement attempt
Confidence: high - [evidence](evidence/p2-new-citation-folds-sensitivity-and-pins-evidence.md). `append_citations` (`crates/daemon/src/memory_capture/cite.rs:379`) writes decision events, which `EVIDENCE_CITED_SQL` counts (`crates/kernel/src/slice/write.rs:42`)
Existing check: `crates/daemon/src/source_capture_tests.rs#cited_capture_evidence_survives_expiry_and_refuses_retirement`; `crates/daemon/src/source_capture_tests.rs#a_capture_cited_ahead_of_its_expiry_is_still_read_behind_the_collector`; `crates/daemon/src/source_capture_tests.rs#captured_memories_cite_the_blocks_holding_their_quotes_and_anchor_at_head` (unaudited)
Impact: retired evidence breaks every citation
Open questions: None.

### p2-new-settlement-wait-is-bounded-and-gate-free

Type: liveness
Reachability: explicit-config-only - the wait runs only with source and memory consent on, for an output submit of an extraction, and for a job whose source id can join
Status: active - activated by U4 ([#1136](https://github.com/ahrav/eidnara/issues/1136))
Exercised: yes - `a_running_entry_waits_for_its_end_or_its_budget_deadline` releases a waiter exactly at `accepted_at + 5 s`; `on_the_paused_clock_the_wait_is_zero_when_settled_and_ends_exactly_at_the_deadline` holds a real submit pending at the deadline minus 1 ms and releases it exactly at the deadline on the paused tokio clock; `a_publish_past_its_budget_releases_the_submit_at_the_deadline` does so on the real clock; `a_submit_during_the_publish_waits_outside_the_gate_and_then_cites` takes the capture commit gate from the test while the submit waits
Guarantee: With source capture enabled, the submit path of an extraction whose output parses proceeds to publish within `accepted_at + 5 s` plus one blocking-pool scheduling slack, whatever the source job does, and never holds the capture commit gate while waiting.
Check: `always` - the wait returns within the bound measured from the record's `accepted_at`, the bound being `CAPTURE_BUDGET` (`crates/daemon/src/source_capture.rs:42`), which also seeds the job's `EvalBudget` from the same instant in `into_job` (`:731`); a submit observes every distinct job session's entry under one lock, and one publication slot means at most one of them is `Running`, so the waits end by that entry's deadline; the commit gate is acquired only after the waits return, in the blocking hop, and the job records its end after releasing the gate
Fault/timing angle: a source job that stalls past its budget
Required faults and enabling state: a parked source job under a paused tokio clock; a parked job with a real clock
Confidence: high - [evidence](evidence/p2-new-settlement-wait-is-bounded-and-gate-free.md). Read `settle` at `crates/daemon/src/source_capture/settlement.rs:272` and `capture_settlements` at `crates/daemon/src/memory_capture/native.rs#capture_settlements`
Existing check: `crates/daemon/src/source_capture/settlement.rs:340`; `crates/daemon/src/source_capture_tests.rs#on_the_paused_clock_the_wait_is_zero_when_settled_and_ends_exactly_at_the_deadline`, `crates/daemon/src/source_capture_tests.rs#a_submit_during_the_publish_waits_outside_the_gate_and_then_cites`, `crates/daemon/src/source_capture_tests.rs#a_publish_past_its_budget_releases_the_submit_at_the_deadline`; `crates/daemon/src/source_capture/settlement.rs:518` (sessions observed together), `:556` (shared waiter channel), `:586` (a waiter reads the write after its observation) (unaudited)
Impact: the native lease is consumed by waits, or the daemon deadlocks on the capture gate
Open questions: None.

### p2-new-lookup-runs-only-after-settlement

Type: safety
Reachability: explicit-config-only - as above
Status: active - activated by U4 ([#1136](https://github.com/ahrav/eidnara/issues/1136))
Exercised: yes - `a_submit_during_the_publish_waits_outside_the_gate_and_then_cites` counts zero publications that may run a lookup while the entry is `Running`, then cites after the job ends; `a_submit_on_another_session_waits_on_each_job_session_it_carries` waits on the parked session's entry for a job another session's submit carries; `a_completed_publish_with_a_deferred_unit_reports_descriptor_not_found` uses the deferred unit as the witness that settlement is job end
Guarantee: The citation lookup of a submitted job whose source id can name a stored message runs only after the settlement record of the job's own session is ended, refused, absent, or past its deadline; a prepared plan replayed by a later claim reads a running entry at once as `BudgetExpired`, so its empty lookup reports `publish_budget_expired`, never `descriptor_not_found`.
Check: `always` - at the instant the publish envelope opens for a job with a settlement key, the record for the job's `(project_id, harness, session_id)` is not running within its deadline; the submit handler awaits `capture_settlements` for the session of every such job before the blocking hop that opens the envelope, a job with a hashed id or, under OpenCode, an id that opens with `opencode-command-` has no key and waits for nothing, and a replayed prepared plan reads the record without waiting and treats a running entry as `BudgetExpired`
Fault/timing angle: a slow source job and a fast harness submit, including a submit on another session whose lease carries the job
Required faults and enabling state: a parked source job and a submit inside its window; a second session bound to the same project
Confidence: high - [evidence](evidence/p2-new-lookup-runs-only-after-settlement.md). Read the wait at `crates/daemon/src/memory_capture/native.rs:698`, before `kernel_routes::blocking`, and `settlement_key` at `crates/daemon/src/memory_capture/cite.rs:123`
Existing check: `crates/daemon/src/source_capture_tests.rs#a_submit_during_the_publish_waits_outside_the_gate_and_then_cites`, `crates/daemon/src/source_capture_tests.rs#a_submit_on_another_session_waits_on_each_job_session_it_carries`, `crates/daemon/src/source_capture_tests.rs#a_completed_publish_with_a_deferred_unit_reports_descriptor_not_found`, `crates/daemon/src/source_capture_tests.rs#a_command_lines_own_id_skips_the_wait_and_a_native_id_does_not` (a command's line waits for nothing, a native id in the same session waits); `crates/daemon/src/source_capture/settlement.rs:312`, `:461`, `:500`, `:598`, `:886`, `:895` (unaudited)
Impact: avoidable `descriptor_not_found` misses that hide a race as a missing source
Open questions: None.

### p2-new-miss-reason-matches-outcome

Type: safety
Reachability: default-production - every capture decision
Status: active - activated by U3 ([#1135](https://github.com/ahrav/eidnara/issues/1135)); completed by U4 ([#1136](https://github.com/ahrav/eidnara/issues/1136)) with the `publish_budget_expired` construction
Exercised: yes - `cited`, `source_capture_off`, `source_id_unjoinable`, `descriptor_not_found`, `anchored`, and `head_unavailable` since U3; U4 adds `publish_budget_expired` for a job past its budget and for a refused handoff, and `descriptor_not_found` for a completed publish that deferred the unit; a test of the order "expiry, then publish" gives `descriptor_not_found` for a capture that a sweep retired
Guarantee: Every capture decision carries exactly one `citation` value from `cited | source_capture_off | source_id_unjoinable | publish_budget_expired | descriptor_not_found` and one `anchor` value from `anchored | head_unavailable`, chosen by the specification's precedence.
Check: `always` - for every capture decision, `(no citation event) == (citation != "cited")` and `(anchor_id IS NULL) == (anchor == "head_unavailable")`; consent off gives `source_capture_off` with no lookup, an empty lookup for a hashed id or, under OpenCode, an id that opens with `opencode-command-` gives `source_id_unjoinable`, an empty lookup after a refused, deadlined, or still-running publish gives `publish_budget_expired`, and any other empty lookup gives `descriptor_not_found`
Fault/timing angle: a source publish refused or past its budget at submit time
Required faults and enabling state: source capture off; a hashed source id; the id of an OpenCode command's typed line; an unpublished message; a plain and an unborn root; a parked source job; a refused handoff; a 33-unit window
Confidence: high - [evidence](evidence/p2-new-miss-reason-matches-outcome.md). Read `Citation::lookup` at `crates/daemon/src/memory_capture/cite.rs:301`, `is_hashed_source_id` at `:136`, and `settle` at `crates/daemon/src/source_capture/settlement.rs:272`
Existing check: `crates/daemon/src/source_capture_tests.rs#captured_memories_cite_the_blocks_holding_their_quotes_and_anchor_at_head`, `crates/daemon/src/source_capture_tests.rs#misses_carry_one_closed_reason_each_and_the_counters_follow_them`, `crates/daemon/src/source_capture_tests.rs#a_publish_past_its_budget_releases_the_submit_at_the_deadline`, `crates/daemon/src/source_capture_tests.rs#a_queue_full_refusal_settles_at_once_and_hashed_ids_skip_the_wait`, `crates/daemon/src/source_capture_tests.rs#a_completed_publish_with_a_deferred_unit_reports_descriptor_not_found`, `crates/daemon/src/source_capture_tests.rs#a_command_lines_own_id_skips_the_wait_and_a_native_id_does_not`; `crates/daemon/src/source_capture_tests.rs#a_capture_that_expired_ahead_of_the_publish_is_not_cited`; `crates/daemon/src/memory_capture/cite.rs:544`; `crates/daemon/src/memory_capture.rs#a_source_id_outside_the_capture_grammar_is_hashed_not_poisonous`; `crates/daemon/src/source_capture/settlement.rs:312` (unaudited)
Impact: revalidation cannot tell "never captured" from "captured late" from "lookup failed"
Open questions: None.

### p2-new-miss-counters-track-rationale

Type: safety
Reachability: default-production - as above
Status: active - activated by U3 ([#1135](https://github.com/ahrav/eidnara/issues/1135))
Exercised: yes - the end-to-end and miss tests compare the seven citation and anchor counters with the committed decisions; `a_replayed_publish_adds_no_rows_and_no_counts` replays a committed publish; `a_statement_whose_approval_the_kernel_refuses_is_stored_for_explicit_search_and_counted` compares the eighth counter and the citation and anchor sums across a refused approving commit, the labeled commit, and its replay
Guarantee: Within one daemon process, each of the eight capture-decision counters equals the number of committed capture decisions carrying that reason since process start, and a rolled-back or replayed publish adds nothing. Seven count a citation or anchor reason the decision's rationale records; the eighth, `decisions_approval_refused`, counts the user-attributed capture decisions a labeled commit wrote after the Kernel's admission policy refused the plan's approving commit.
Check: `always` - after each publish settles, `counter[reason] == committed(reason)` in this process; the closure records the reasons, each commit attempt of one publish starts from an empty list, and `record_capture_decisions` adds them only after `commit_before` returns a receipt that was not replayed, so `committed <= counter <= attempted` holds under loss per METHOD effect accounting
Fault/timing angle: a publish that rolls back after its reasons were computed; a replayed receipt
Required faults and enabling state: a replayed publish; a refused commit
Confidence: high - [evidence](evidence/p2-new-miss-counters-track-rationale.md). Read `record_capture_decisions` at `crates/daemon/src/source_capture.rs:682` and its call in `CaptureWork::publish`
Existing check: `crates/daemon/src/source_capture_tests.rs#captured_memories_cite_the_blocks_holding_their_quotes_and_anchor_at_head`, `crates/daemon/src/source_capture_tests.rs#misses_carry_one_closed_reason_each_and_the_counters_follow_them`, `crates/daemon/src/source_capture_tests.rs#a_replayed_publish_adds_no_rows_and_no_counts`; `a_statement_whose_approval_the_kernel_refuses_is_stored_for_explicit_search_and_counted` and `a_refused_plan_counts_the_statements_it_writes_and_skips_an_approved_repeat` in `crates/daemon/src/memory_auto_delivery_tests.rs`; `crates/host-runtime/src/control.rs:2124` for the wire allowlist (unaudited)
Impact: operators tune the budget on numbers that count failures as misses
Open questions: None.

### p2-new-anchor-and-citation-add-no-authority

Type: safety
Reachability: default-production - as above
Status: active - activated by U3 ([#1135](https://github.com/ahrav/eidnara/issues/1135))
Exercised: partial - for proposals that carry no lifetime class, the end-to-end test admits three cited whole-sentence user quotations, one uncited whole-sentence quotation, and two cited fragments in one session and compares their admission rows and served visibility; a cited and an uncited whole-sentence quotation classed `request` or `status` remain to be constructed, and so do a cited and an uncited quotation of a message of several blocks, whose approval alone `a_stored_plan_keeps_the_links_of_plain_paragraphs_alone` and `a_correction_in_a_paragraph_of_its_own_replaces_the_rule_whatever_stands_beside_it` observe
Guarantee: A capture decision's admission record carries `ModelInference` and `AssistantInference`, and its maturity and served visibility depend on the writer's eligibility check (`crates/daemon/src/memory_capture.rs#write_captured_memories`, the predicate `user_attributed` names), whether it is a memory that quotes whole sentences of a user message or, for a source extracted on a route with `memory.statement_reading.enabled` (explicit-config-only; the extracting route decides whether a reading joins the plan, and the writer reads the judgement from the frozen plan), words that a statement reading judged to stand alone and that lie in text the user wrote, outside every code fence, tag block, and one-line markup element, which stand inside one plain-prose paragraph of the message or, judged to stand alone, on no quoted line of a message of one block (one run of non-blank lines with no code fence and no tag block, tag line, or one-line markup element, and no line that holds a line break beside its own ending), whose source is a user message held whole under its own id (`states_whole_message`), whose stored text is the label `User stated: ` and the quotation alone (`stores_the_quotation_alone`), and whose frozen speaker is the user, which holds only when every proposal of its source that quotes part of the quotation, as proposed, names the user (each quotation compared without its edge whitespace, with one `.` or `!` that directly follows an occurrence of a quotation ending in neither, at every occurrence in the message, against the quotations that name `other` or no speaker), and the sentence it was widened into holds, at every occurrence, no text a proposal that names `other` or no speaker quotes, so that a run of sentences joined from such quotations and sentences, with their closing marks and the whitespace between them, holds no such text either, and whose lifetime class is `lasting`, `unsettled`, `current_work`, or absent, and on whether the Kernel accepted its statement record and the `Approve` admission that rests on it, never on whether it has an anchor or a citation. The lifetime class can only withhold approval, and so can the speaker and the place: a quotation with speaker `other` or with none is never eligible, and neither is one that stands outside the plain-prose paragraphs of its message, unless a reading judged it to stand alone in a message of one block and it is on no quoted line. A decision eligible for approval that capture writes is admitted under `Approve` on its statement record; when the Kernel's admission policy refuses that record or the admission that rests on it, the same plan commits it under `Other`, served labeled. An end rewrite of live work in progress writes the ended statement's successor, admits it under `Other`, and retires the statement record, so it grants no approval.
Check: `always` - capture decisions with one `user_attributed` outcome and one approval outcome that differ only in citation or anchor presence have equal `source_class`, `taint_class`, `maturity`, `effective_maturity`, and `elevated_support`, and equal visibility on every surface
Fault/timing angle: none
Required faults and enabling state: one cited and one uncited job in one session
Confidence: high - [evidence](evidence/p2-new-anchor-and-citation-add-no-authority.md). Admission is `admit_capture` (`crates/daemon/src/kernel_routes/commit.rs#admit_capture`), called at `crates/daemon/src/memory_capture.rs#write_captured_memories` with the statement record the writer's eligibility check and statement-record gate there select; neither the anchor nor the citation event is an input to either
Existing check: `crates/daemon/src/source_capture_tests.rs#captured_memories_cite_the_blocks_holding_their_quotes_and_anchor_at_head` (unaudited)
Impact: a model could raise its own authority by quoting a captured message
Open questions: None.

### p2-new-cited-decision-pair-observed

Type: reachability
Reachability: default-production - campaign coverage
Status: active - activated by U3 ([#1135](https://github.com/ahrav/eidnara/issues/1135)); completed by U4 ([#1136](https://github.com/ahrav/eidnara/issues/1136)), which constructs the last state
Exercised: yes - an anchored and cited decision, and decisions for `source_capture_off`, `source_id_unjoinable`, `descriptor_not_found`, and `head_unavailable` since U3; U4 commits `publish_budget_expired` decisions
Guarantee: A test campaign produces at least one capture decision with both an anchor and a citation, and at least one decision for each miss reason, so every legal state is constructed.
Check: `sometimes` - states, not code points: a committed decision with an anchor and a citation, and one per miss reason
Fault/timing angle: none
Required faults and enabling state: a published message and a repository fixture with one commit; source capture off; a hashed id; a plain root; a parked source job past its budget
Confidence: high - [evidence](evidence/p2-new-cited-decision-pair-observed.md)
Existing check: `crates/daemon/src/source_capture_tests.rs#captured_memories_cite_the_blocks_holding_their_quotes_and_anchor_at_head`, `crates/daemon/src/source_capture_tests.rs#misses_carry_one_closed_reason_each_and_the_counters_follow_them`, `crates/daemon/src/source_capture_tests.rs#a_publish_past_its_budget_releases_the_submit_at_the_deadline`, `crates/daemon/src/source_capture_tests.rs#a_queue_full_refusal_settles_at_once_and_hashed_ids_skip_the_wait` (unaudited)
Impact: without these witnesses, the safety records above are vacuous
Open questions: None.

## Relationships

- `p2-new-anchor-row-decodes-on-write` keeps rows out of the uncertain path of
  `p2-undecodable-or-oversized-anchor-row-is-uncertain`: the writer runs the
  same bound check and decoder the engine runs.
- `p2-new-anchor-and-registry-share-one-envelope` and the anchor clause of
  `p2-decision-parents-must-be-live-at-insert` together order an anchor before
  every decision that names it.
- `p2-new-capture-anchor-identity-is-deterministic` depends on
  `p2-capture-job-and-decision-identity-derive-from-the-source-tuple` and
  `p2-capture-commit-replays-by-job-key-and-frozen-digest`.
- `p2-new-citation-folds-sensitivity-and-pins-evidence` reduces to
  `p2-cited-evidence-is-never-retired-or-swept` under event placement, and
  sidesteps `p2-citing-decision-carries-at-least-its-evidence-class`.
- `p2-new-citation-is-alias-only` depends on
  `p2-messages-descriptor-identity-is-per-block-and-evidence-id-is-the-receipt-key`
  and `p2-capture-quote-is-an-exact-substring-of-its-own-batch-source`.
- `p2-new-lookup-runs-only-after-settlement` uses
  `p2-deferred-source-units-publish-on-a-later-pass` as its witness that
  settlement differs from descriptor presence.
- `p2-new-head-unavailable-keeps-decision-admitted` relies on
  `p2-git-open-is-isolated-and-allocation-bounded` once U2 routes capture
  through that open.
