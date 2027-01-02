# canonical-read-staleness-is-distinguishable-from-emptiness

## Discovery trigger

The N1 specification (issue 306) retires the claim-mirror read fence in the
transform, whose every failure branch returned `Ok(None)` and rendered as "no
claims" (`mirror-read-fence-relies-on-generation-advance`, now invalidated). The
replacement reader composes the project-memory block from canonical kernel rows,
and the specification requires that a read the daemon could not serve be a
distinguishable composition outcome, never an empty memory set. This record is
the replacement property named in that specification.

## Evidence trail

Verified at HEAD.

- `crates/daemon/src/canonical_memory.rs`: `CanonicalMemoryRead` has two
  variants, `Available(CanonicalMemorySnapshot)` and `Withheld(KernelOutcome)`
  (`:157-161`). `composition()` (`:165-176`) maps `Available` to
  `ProjectMemoryComposition::Canonical { known_as_of, truncated, revision }` and
  `Withheld` to `ProjectMemoryComposition::Withheld { state }` with
  `state = verdict.state_key()`. `revision()` (`:179-184`) is `None` when
  withheld. `rows()` (`:187-192`) returns the snapshot rows or an empty slice.
  Each is a single `match` with no default arm.
- `crates/daemon/src/canonical_memory.rs` (`read_project_memory` and
  `read_at_tip`): the store phase (`KernelOpenCoordinator::kernel_store`), the
  `tip` read, and the reads of the memory rows each return `Withheld` carrying a
  `KernelOutcome`. Outbox consumers maintain derived state, so their lag never
  withholds the read; the reader issues no lag query and marks a served read
  for its log report from the lag facts of the kernel health block the
  coordinator last published, while that block is fresh. A served read without
  fresh facts keeps its project's last served or lagging verdict in the report,
  and counts as served after a withheld read of that project or before any
  verdict for it. Only a served read constructs `Available`, and it does so
  through `crates/daemon/src/canonical_memory.rs#injectable_snapshot_with`, which filters to visible
  positive-category decisions, trims them to the memory budget, and hands the
  trimmed rows to `CanonicalMemorySnapshot::new` (`:52`), which digests exactly
  those rows once as the lines the renderer emits. The rows are listed or taken from a kept list
  (`crates/daemon/src/kernel_routes/kept_lists.rs#decisions`) for the memory domain,
  so only memory-domain decisions reach the row and byte caps and another
  domain's rows cannot crowd them out. The tip is read first and the rows are
  listed at it, so the rows a served read pins are the canonical
  rows at that commit, less those that read as erased where `crates/daemon/src/canonical_memory.rs#deliver` loads their texts, and with
  the class of their evidence as it stands. The withheld arm is reached only through store phase
  or read errors.
- `crates/daemon/src/kernel_routes/state.rs` (`KernelOutcome::state_key`):
  the recorded reason is the serialized `kind` tag joined with the serialized
  `reason` by `:`, read from the same wire object the TypeScript client derives
  its `stateKey` from, so the two cannot drift.
- `crates/memory-store/src/lib.rs#ProjectMemoryComposition`:
  `#[serde(tag = "kind")]` with variants `canonical` and `withheld`, so the two
  records differ on the wire and in the durable blob, not only in Rust.
- `crates/daemon/src/transform.rs#freeze_project_memory`: every HARD arm
  (compaction-off, compaction-on, and the re-cut arm) assigns
  `meta.project_memory = ctx.project_memory_composition()` through it next to the
  frozen m0 bytes, inside the same `TransformCommit`. The accessor
  (`crates/daemon/src/transform.rs#project_memory_composition`) maps a
  `None` context read to `None`, so a memory-disabled pass records no
  composition.
- `crates/daemon/src/transform.rs#compose_m0_for_context` and the additive path
  pass the rows of `ctx.project_memory_block()` to the renderer, so a
  withheld read renders no block because it has no rows, not because a
  separate flag suppresses it.
- `crates/daemon/src/lib.rs#project_memory_read`: the read is taken once per pass
  through it, which returns `None` when
  memory is disabled so the kernel store is not consulted, before the
  `run_transform` closure; every attempt of that pass clones the same value
  into its `ProducerContext`, so the m1 revision signal, m0, and additive m0
  compose from one snapshot. A history_summarizer firing the pass triggers receives the
  same pinned value through `HistorySummarizerPrepareContext` (`lib.rs:5104`). The
  wrapup route takes its own read through the same helper (`lib.rs:5244`).
- `crates/daemon/src/history_summarizer_chunk.rs:681-687`: the assembler gates the read
  on `memory_enabled` once, renders the block from that gated read's `rows()`,
  and (`:734`) records the same gated read's `composition()` on
  `AssembledHistorySummarizerFiring.project_memory`, so a withheld read renders no
  block and carries `Withheld { state }`, a served read with zero rows renders
  no block and carries `Canonical { .. }`, and a gated-off read carries `None`.
  `prepare_history_summarizer_fire` copies that record into the fired
  `HistorySummarizerDiagnostics.project_memory` (`lib.rs:5148`), which the transform
  response returns under `history_summarizer`; every not-fired diagnostics literal
  leaves it `None`. Summarization continues through a kernel outage while the
  diagnostics keep the reason.

## Failure scenario

The kernel store is still opening when the first transform pass of a session
arrives. The reader returns `Withheld(Unavailable { StoreStarting })`. m0
freezes without a `<project-memory>` block. If the composition record were
`Canonical { known_as_of: 0, truncated: false, .. }` or absent, a later
operator reading `session.status` or the response could not distinguish this
session from one whose project holds no injectable memory, and the m1 revision
signal would treat the two states as equal, so the block would never be
rematerialized when the store became ready.

## Timing windows and dependencies

- The window between the read (`lib.rs:7994`) and the commit is closed to the
  verdict: the read result is a value in the context, and a phase change after
  it cannot alter what the pass records.
- The property depends on the two-variant enum staying exhaustive; a third
  variant fails to compile at both `match` sites.
- The distinction reaches the m1 revision signal through
  `ProjectMemoryComposition::revision()` (`None` when withheld), so a served
  read with rows changes the external revision and forces the HARD that
  rematerializes m0
  (`crates/daemon/src/transform.rs#project_memory_revision_change_requests_a_hard_fold`
  pins this). The digest covers only
  the rows the block renders, so a change to a row the budget excludes, or a
  flip of the read cap's `truncated` flag, leaves the revision alone
  (`canonical_memory.rs` tests `rows_past_the_memory_budget_are_neither_injected_nor_digested`
  and `revision_changes_only_when_the_rendered_inputs_change`).

## What a test must construct

1. A `ProducerContext` whose `project_memory` is `Some(Withheld(verdict))` for
   each of `Stale`, `Abstained`, and `Unavailable`, plus one whose `project_memory`
   is `Available` with zero rows. Run one HARD pass each.
2. Assert the frozen m0 bytes contain no `<project-memory>` element in every
   case, and that `meta.project_memory` (and the response field) is
   `Withheld { state }` with the verdict's state key for the three withheld
   cases and `Canonical { .. }` for the empty case.
3. Assert the withheld record is not equal to the empty record.

`crates/daemon/src/transform.rs#withheld_canonical_read_composes_no_block_and_differs_from_empty_memory`
constructs exactly this at the injected-context seam;
`a_stalled_consumer_leaves_project_memory_served_from_current_canonical_rows`
(`tests/transform_canonical_memory.rs`) is the control for the served arm: it
withholds nothing, and it registers a consumer trailing the
published outbox by the position threshold, shows a gated `kernel.read` report
`stale` over that store, and shows the transform still serves the block from
the canonical rows at the tip, including a statement committed while the
consumer stays stalled.

For the history_summarizer, the same three steps run over `HistorySummarizerAssemblerConfig`
and the fired `HistorySummarizerDiagnostics`:
`a_withheld_memory_read_renders_no_block_and_records_its_verdict`
(`history_summarizer_chunk.rs:1369`) assembles withheld, empty, served, and gated-off
reads at the assembler seam;
`a_withheld_history_summarizer_memory_read_is_recorded_and_differs_from_an_empty_block`
(`lib.rs:28544`) fires the history_summarizer through the handler with the kernel store
still opening (`Withheld { state: "unavailable:store_starting" }`) and again
with an open, empty store (`Canonical { .. }`), and asserts the two records
differ while neither captured prompt carries the block; and
`history_summarizer_prompt_composes_project_memory_from_canonical_rows`
(`lib.rs:28420`) commits verified, quarantined, retired, superseded, and
other-project decisions to a real kernel store and checks the captured prompt
carries only the verified row, with the diagnostics pinning `known_as_of` to
the store tip.

## Investigation log

### Q: Does a withheld read on a defer or soft pass leave a stale record?

- Sources examined: the three `meta.project_memory` writers; `apply_once` and
  `apply_additive_only` plan arms.
- Findings: only HARD arms write the record, and the record describes the m0
  bytes frozen by that HARD. A defer pass with a withheld read leaves the
  previous HARD's record in place, which is the record of the bytes still
  served. The m1 revision signal of that pass hashes `None`, so the next
  eligible pass folds to a served m0 without the block and writes `Withheld`.
- Missing evidence: none.
- Conclusion: resolved with answer; the record always describes the stored m0.
  It describes the served bytes as well, except on two folding passes that store no other.
  One defers on a route whose memory is off while the m0 rebuild is owed
  (`crates/daemon/src/transform.rs#memory_disable_due`): that answer serves an
  m0 composed without memory and carries no record
  (`crates/daemon/src/transform/memory_epoch.rs#a_pass_with_memory_off_that_defers_serves_no_memory`).
  The other, a deferral or a SOFT, is one where the stored m0 may be another project's
  (`crates/daemon/src/transform.rs#m0_may_be_of_another_root`): that
  answer carries the record of its own read, which is not the stored one
  (`crates/daemon/src/transform/deferred_notes.rs#a_deferred_answer_names_the_memory_read_of_the_m0_that_it_serves`).
  With memory off it has no read and carries none. Nor does one whose principal is not the one that the stored m0 was composed
  for, or a later one until a pass rebuilds m0: a commit of the first stores that m0 without its block and clears the record
  (`crates/daemon/src/transform.rs#disown_foreign_memory`).

### Q: Is `Canonical { known_as_of: 0, .. }` reachable in production?

- Sources examined: `read_project_memory` (`canonical_memory.rs`), which reads
  the tip and lists the memory rows at it; `KernelStore::tip`
  (`crates/kernel/src/envelope.rs:569-575`, `COALESCE(MAX(commit_seq), 0)`).
- Findings: a kernel store with no commits reports `tip() == 0`, so a served
  read of an empty store records `Canonical { known_as_of: 0, truncated: false,
  .. }`. That is a truthful record of an empty canonical snapshot and is still
  distinct from every `Withheld` record by its serde tag.
- Missing evidence: none.
- Conclusion: resolved with answer; reachable, and correctly classified as
  served-empty.
