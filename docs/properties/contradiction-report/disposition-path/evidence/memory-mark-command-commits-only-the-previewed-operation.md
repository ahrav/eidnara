# memory-mark-command-commits-only-the-previewed-operation

Catalog record: [catalog.md](../catalog.md#memory-mark-command-commits-only-the-previewed-operation).
Authored at `3a3b916b7`, 2026-10-25; references re-verified at the PR A
tip of #1160 (code commit `6c4d445e3`), with PR A changes noted inline.

## Discovery trigger

Plan P4 KTD3: "`runMemoryMarkCommand` is already shared by both harnesses;
the tool action reuses the same client call." Lens: protocol contracts and
product context: this is the surface a user confirms through, and P4 will
add arguments to it. The record pins what the shared runner guarantees
today.

## Evidence trail

- One operation: `const operation: DispositionOperation = {op:
  "disposition", object_id, event}`, plus `evidence_id` and `evidence_ref`
  when the user gave them (PR A)
  (`packages/opencode-plugin/src/shared/memory-mark-command.ts#judgeMark`); both calls send `operations:
  [operation]` with the same `intent` object (same function, and
  `packages/opencode-plugin/src/shared/memory-mark-command.ts#commitMark`).
- Intent: `actor: input.actor`; `operationId: input.operationId`, which
  the callers derive with `memoryMarkOperationId(sessionId, args)` (PR A
  moved the derivation to the callers, in the current tree `packages/opencode-plugin/src/hooks/context/command-handler.ts#executeMemoryMark`,
  `packages/pi-plugin/src/commands/eidnara-memory-mark.ts#registerEidnaraMemoryMarkCommand`); `cause =
  commandLine(args)`, which appends the evidence flags
  (`packages/opencode-plugin/src/shared/memory-mark-command.ts#commandLine`);
  `sourceKind` defaults to `"user"` (`packages/opencode-plugin/src/shared/memory-mark-command.ts#judgeMark`).
- Way back (#2112): for `explicit_reject` and `quarantine` `judgeWayBack`
  sends one more preview, `[operation, mark_stale]`, under a key that nothing
  commits, once the mark's own preview denied nothing. Its verdicts decide the
  text of the question and of the reply alone: a denied `mark_stale` that leaves
  the memory rejected, contradicted or quarantined says that nothing takes the
  mark back, where the second verdict continues the first and the first starts
  from what the mark's own preview saw or, behind a receipt, from one of those
  three dispositions. In every other case the mark goes on
  as if there were no such preview
  (`packages/opencode-plugin/src/shared/memory-mark-command.ts#judgeWayBack`).
- `verdictFor` returns null unless `results.length == 1` and the single
  verdict's `object_id` and `event` equal the operation's, and a denial leaves
  the disposition as it was (`packages/opencode-plugin/src/shared/memory-mark-command.ts#verdictFor`).
- Preview branch: `refused/preview` on a non-available state;
  when `receipt` is present (replay) the preview judges nothing and
  confirmation is skipped; a null verdict is `refused/preview`
  with `invalid("internal")`; `denied` returns before any
  commit; confirmation only when `!args.confirmed`, and
  either `visibility_changes` or `readReach` answered, which it does where the
  session names a person and its read serves the memory as the project's (#2618,
  `packages/opencode-plugin/src/shared/memory-list.ts#projectMemoryReach`), or a lost commit of another
  line stands on the memory, asked once for one state of it; ahead of it a mark that cites no evidence, has no lost send of its
  own and would leave the disposition as it is returns `unchanged`
  (`packages/opencode-plugin/src/shared/memory-mark-command.ts#judgeMark`).
- `isCancelled` is checked before the commit
  (`packages/opencode-plugin/src/shared/memory-mark-command.ts#commitMark`).
- Commit branch, in the same function: non-available is `refused/commit`; a null
  verdict is `unavailable("outcome_unknown")` because a receipt exists;
  `denied` from the commit is reported as `denied`; otherwise `applied` with
  `commitSeq` and `replayed`.
- Actors in the current tree: `user:opencode` (`packages/opencode-plugin/src/hooks/context/command-handler.ts#MEMORY_MARK_ACTOR`),
  `user:pi` (`packages/pi-plugin/src/commands/eidnara-memory-mark.ts#PI_MEMORY_MARK_ACTOR`).
- Client: `targetIds` collects tokens for `supersede_decision` and
  `retire_decision` only (`packages/opencode-plugin/src/shared/kernel-client/client.ts#KernelClient`), so a disposition commit
  sends no tokens; `previewDispositions` sends `commitBody(.., true)`,
  which adds `preview: true` (`commitBody` and `previewOnce` of `packages/opencode-plugin/src/shared/kernel-client/client.ts#KernelClient`).
- Tests: the suite at `memory-mark-command.test.ts:488`, with the mismatched-
  verdict matrix at `:1543` and that of the advisory preview at `:1296`; PR A adds `:330` (both bodies carry the same
  operation with its evidence and `source_kind: "user"`), `:357`, and
  `:470`.

## Failure scenario

A refactor that rebuilds the operation for the commit (for example adding
`--yes` into the body) would change `request_digest` and hit
`operation_key_reused` on a retry, or commit an operation the preview did
not describe. A `verdictFor` that accepted the first verdict regardless of
`object_id` would let a daemon bug apply a disposition to one object while
reporting another. Treating a missing commit verdict as `refused` would
invite a retry under a fresh identity after a write that may have landed.

## Timing windows and dependencies

Preview and commit are two round trips with a confirmation dialog between
them, and a rejection or a quarantine has its advisory preview ahead of that
dialog; the session can end (`isCancelled`), the object can move, and the
daemon can restart. A replayed preview carries no verdict, so the
confirmation question is never asked for a recorded identity.

## What a test must construct

- A transport stub that captures every request body; assert
  `operations`, `intent`, and `source_kind` equal across the commit and the
  preview under the commit's operation key. Pick a request by that key and not
  by its place.
- Stubs returning zero, two, or mismatched verdicts in that preview and in the
  commit; assert the outcome kinds (`refused/preview/internal`,
  `refused/commit/outcome_unknown`).
- For `explicit_reject` and `quarantine`, a stub that spoils the preview of two
  operations alone; assert that the mark is asked about and applied once.
- A preview with `receipt` present; assert `confirm` not called and the
  commit sent.
- Coverage marker `command_received_mismatched_verdict`; correlate with
  `preview_then_commit_tip_moved` in one history for the moved-object
  branch.

## Investigation log

No open questions.
