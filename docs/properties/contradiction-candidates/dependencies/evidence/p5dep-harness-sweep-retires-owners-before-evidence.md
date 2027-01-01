# p5dep-harness-sweep-retires-owners-before-evidence

HEAD `3a3b916b7`. Surface S6.

## Discovery trigger

Plan R4: a P5 sweep "drops rows ... whose descriptor is retired". P4 C6/C7:
`dispute` requires live evidence; a retired descriptor's evidence makes the
confirm `not_found`. The comment over `evidence_meta` in
`crates/kernel/src/schema.rs#COMPONENTS`: `harness_capture`
rows carry a finite `retain_until` (30 days) and "each has a Kernel
maintenance sweep that retires its expired, unpinned rows, owners first and
evidence second, and keeps evidence another live row cites." Since #2507 the
comment names the rows that no MemoryReviewer hold pins, in the place of the
unpinned ones. Lenses:
lifecycle transitions; data integrity; C12; L1.

## Evidence trail

- `crates/kernel/src/cas/mod.rs:154` `HARNESS_CAPTURE_RETENTION_CLASS =
  "harness_capture"`.
- `crates/daemon/src/harness_sources.rs:641-643`
  `HARNESS_CAPTURE_RETENTION_MS = CAPTURE_REPLAY_RETENTION_MS` (30 days,
  `crates/memory-store/src/memory_capture.rs:36`); `:1099-1106` doc: captured
  message text and tool results are `harness_capture` evidence owned for that
  long from `observed_at`; the deadline is set only when the evidence row is
  first created, so a replay keeps the first deadline.
- `crates/kernel/src/local_file.rs:26` `MAX_EXPIRED_CAPTURES_PER_CALL = 64`.
- `local_file.rs:28-43` `CaptureExpiry { retired, retained }`.
- `local_file.rs:46-70` `ExpiringClass`; `HARNESS_CAPTURES { retention_class:
  "harness_capture", owner_kind: SOURCE_DESCRIPTOR_KIND, producer:
  "harness-capture-expiry", cause: "harness capture retention expired",
  captures_per_commit: 64 }`. `SOURCE_DESCRIPTOR_KIND = "source_descriptor"`
  (`crates/kernel/src/source_descriptor.rs:30`).
- `crates/kernel/src/local_file.rs#expire_harness_captures` doc and body.
- `crates/kernel/src/local_file.rs#expire_captures`: candidates under a reader; per page under the writer: first capture via
  `retire_expired_capture` (recheck or `Conflict`), later captures via
  `still_expired` (skip if a MemoryReviewer hold pins it) then `retire_capture` and a reserved
  receipt; outcome handling: replayed receipt -> drop first;
  Ok -> drain page; `NotFound|Conflict|InvalidInput` -> remove the refused
  index and loop; other errors propagate.
- `crates/kernel/src/local_file.rs#retire_expired_capture`;
  `crates/kernel/src/local_file.rs#still_expired` (reads
  `EXPIRED_UNPINNED_SQL`); `crates/kernel/src/local_file.rs#retire_capture`: `for observation in live_capture_observations(owner_kind,
  evidence_id) { retire_capture_observation }` then `if cited_elsewhere {
  "retained" } else { retire_evidence; "retired" }`.
- `crates/kernel/src/local_file.rs#EXPIRED_UNPINNED_SQL`: class match, live,
  `retain_until <= now`, no live unexpired MemoryReviewer hold. A pin of any
  other kind, a `source_hold` or a `backup` among them, keeps no row since #2507.
- `crates/kernel/src/local_file.rs#expired_captures` and its SQL: live evidence
  object, and either a live owner observation exists or the evidence is not
  cited; `ORDER BY e.retain_until, e.evidence_id LIMIT 64`.
- `crates/kernel/src/slice/write.rs:582-590` `retire_capture_observation` ->
  `retire_slice_object(.., "observation", "observations")` (`:640-679`):
  `invalidate(tx, commit_seq, table, id)` and `object.invalidated_commit_seq
  = Some(commit_seq)`.
- Caller: `crates/daemon/src/memory_reviewer/lifecycle.rs:313-338`
  `kernel_slice`: `expire_local_file_captures` then
  `expire_harness_captures`, each guarded by `cancelled()`; `:363-435`
  `sweep_and_sample`; `:441-497` `run` loop with `SAMPLE_INTERVAL` 30 s and
  `SAMPLE_RETRY_INTERVAL` 5 s when a pass advanced (`:16-18`); spawned at
  `crates/daemon/src/lib.rs:4004-4013` once the store is installed, with the
  Kernel joining "only while it is ready" (`:4003`).
- Tests: `crates/kernel/src/local_file.rs#a_harness_capture_pinned_after_it_was_selected_for_expiry_is_kept`;
  `crates/kernel/src/local_file.rs#a_refused_harness_capture_rolls_back_alone_inside_its_page_commit`;
  `crates/kernel/src/local_file.rs#a_caller_cannot_seat_a_receipt_the_expiry_would_replay` and
  `crates/kernel/src/local_file.rs#a_replayed_expiry_receipt_is_not_counted_as_a_retirement`,
  receipt tests;
  `crates/kernel/src/local_file.rs#expiry_candidate_cost_does_not_grow_with_retired_history`;
  `crates/daemon/src/memory_reviewer/lifecycle.rs#the_maintenance_slice_expires_harness_captures_and_reports_progress`.

## Failure scenario

Evidence retired before its descriptors: `retire_evidence` would refuse
`Conflict` because the descriptors still cite it (`write.rs:619-621`), so the
order is enforced by the Kernel, not only by the sweep's sequence. If the
sweep skipped descriptors and retired only evidence, descriptors would cite
retired evidence; `kernel.read` of the `harness-capture` domain would show
live descriptors whose text is gone. For P5: a candidate row keyed on the
descriptor sees `invalidated_commit_seq` set after the sweep; one keyed on
the evidence sees it set unless the evidence is cited elsewhere (next
record).

## Timing windows and dependencies

Candidate selection under a reader, retirement under the writer; a
MemoryReviewer hold or citation added in between is seen by the writer recheck. Pages of 64; the
loop interval decides latency to retirement: with `pending_ahead` expired
captures ahead of a given one in the sweep's order, and while no hold changes and
none of them is refused, retirement takes
`floor(pending_ahead / 64) + 1` advancing passes at about 5 s each.

## What a test must construct

- Publish descriptors through `SourcePublisher`/`publish_batch` with an
  `observed_at` 30 days in the past (or call `expire_harness_captures(now)`
  with `now` advanced); assert descriptor and evidence
  `invalidated_commit_seq` equal the sweep commit.
- 65 expired captures; assert one call retires 64 and the next retires 1.
- One capture that a MemoryReviewer hold pins between selection and recheck
  (existing).

## Investigation log

### Q: L1. Should the bounded retirement latency be its own liveness record?

- Sources examined: `lifecycle.rs:16-18`, `:488-496` (interval choice),
  `local_file.rs:26`.
- Findings: the bound is expressible (pages of 64, 5 s retry while
  advancing, 30 s otherwise) and would need a fault-free window with the
  loop running against a real Kernel. No test measures it.
- Missing evidence: whether P5 depends on retirement latency (it depends on
  the eventual state, not the latency, as far as the plan says).
- Conclusion: needs human input; kept as an open question on this record.
