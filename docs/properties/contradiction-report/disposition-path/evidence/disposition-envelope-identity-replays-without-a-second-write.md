# disposition-envelope-identity-replays-without-a-second-write

Catalog record: [catalog.md](../catalog.md#disposition-envelope-identity-replays-without-a-second-write).
Authored at `3a3b916b7`, 2026-10-25; references re-verified at the PR A
tip of #1160 (code commit `6c4d445e3`), with PR A changes noted inline; those
into `commit.rs`, `envelope.rs` and `project.rs` set anew by #2062 at its own head.

## Discovery trigger

Lens: idempotency and replay. The command's identity is
`(sessionId, event, objectId)` at `3a3b916b7`; PR A appends the evidence
flags (`memoryMarkOperationId`, `memory-mark-command.ts:301-312`), so a
user repeating a command with the same evidence in one session hits the
replay path by design. In the current tree the user's command looks that
identity up and is then judged under a fresh one; the client's reissue, the
model's tool, and a line whose first commit has an unknown outcome replay.
P3 plans to join dispute events by `commit_seq`, which assumes one row set
per report.

## Evidence trail

- Key derivation: `operation_key = sha256(producer, actor, operationId)`
  (`shared/kernel-client/client.ts:319-325`); `request_digest = sha256(
  stable(operations, source_kind, asserted classes))` (`:307-316`). The
  daemon prefixes the key with the project, the route's principal where it names
  one, and `RECEIPT_FAMILY = "commit"`
  (`crates/daemon/src/kernel_routes/project.rs#operation_key`,
  `crates/daemon/src/kernel_routes/project.rs#into_intent`; `crates/daemon/src/kernel_routes/commit.rs#RECEIPT_FAMILY`).
- `commit_prepared_with_writer` opens the writer transaction, checks the
  fence, then `stored_receipt` (`crates/kernel/src/envelope.rs#commit_prepared_with_writer`):
  a `Some` returns the stored receipt without running the operation;
  `Conflict` when the digest differs (`crates/kernel/src/envelope.rs#stored_receipt`).
- `operation_receipts` is `UNIQUE(producer, operation_key)` with no-delete
  and identity-immutable triggers (`schema.rs:42`); `commit_log` has
  `idx_commit_operation UNIQUE(producer, operation_key)` (`:26`).
- The route maps a `Conflict` before entering the operation to
  `OperationKeyReused` (`commit.rs:1436`) and reports
  `invalid/operation_key_reused` (`commit.rs:537`).
- The replayed receipt's `result` is the original `CommitResult` JSON;
  the route re-derives `tokens` from `touched` with `known_as_of =
  receipt.commit_seq` and copies `dispositions` (`crates/daemon/src/kernel_routes/commit.rs#commit_response`), so a
  replay reports the original verdict even if the subject has since moved.
- Preview honors the same identity (`crates/daemon/src/kernel_routes/commit.rs#preview`).
- Exception behind an erase (issue #2062): the route's look-up answers
  `operation_key_reused` under every digest where `wrote_remediated_decision`
  (`crates/kernel/src/envelope.rs#wrote_remediated_decision`) finds an
  `operator_remediation` event, of a later commit, on a decision that the
  receipt's commit inserted or corrected another into. It is asked ahead of the
  digest and of any row that changes, in the look-up's own transaction: a commit's is the
  writer's, a preview's its snapshot. No other producer of the daemon asks it,
  so each still replays
  (`crates/kernel/tests/kernel_slice.rs#a_commit_of_a_daemon_producer_replays_behind_a_remediation`).
- Reissue: the client reissues a write once under the same identity after
  an ambiguous send (`client.ts:335-336`, `:511-515`), relying on this
  property.
- Tests: `kernel_routes.rs:4984-5090` (replay equal `dispositions` and
  `tokens`, counts unchanged; reused key refused; token abort drops the
  whole envelope), `:931`; TypeScript `:321`, `:332`.

## Failure scenario

A receipt lookup moved after the operation would double-write on a
reissue; P3's `served_sessions_for(decision) join events after
served_commit_seq` would count two disputes for one report. A digest that
omitted `source_kind` would let the same key replay a `"user"` commit for
an `"assistant"` request.

## Timing windows and dependencies

A lost response after a durable commit is the enabling window for the
reissue. Replay-after-move: a subject disposed by another identity between
the original commit and the replay; the replay still returns the original
`previous_disposition` and `disposition`.

## What a test must construct

- A disposition commit; a repeat with equal digest: `replayed: true`,
  equal `commit_seq`, byte-equal `dispositions`, unchanged counts.
- A repeat with a different digest: `invalid/operation_key_reused`,
  unchanged counts.
- A write, its record's erase, then a repeat with the equal digest, one with a
  different digest and a preview with the equal one: three equal answers
  `invalid/operation_key_reused`, unchanged tip and change events, while the
  write of a record that stands replays.
- A second identity moving the subject, then a replay of the first: the
  replay's `dispositions[0].disposition` differs from `stored_disposition`.
- Per-identity accounting: `COUNT(commit_log WHERE producer, operation_key)
  <= 1` across a workload with repeats.
- Coverage markers `disposition_identity_replayed`,
  `disposition_identity_reused`,
  `disposition_replayed_after_subject_moved`.

## Investigation log

No open questions.
